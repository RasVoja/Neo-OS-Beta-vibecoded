//! The kernel's text on the screen.
//!
//! On a real PC there is no serial line to read, so when the machine ends
//! in a black screen nobody can tell where the boot stopped. This draws the
//! kernel's log (everything `kprintln!` prints) on the boot loader's
//! framebuffer, from the moment the page tables are up until the display
//! service takes the screen over; a panic or a CPU exception brings it back,
//! so the last words stay readable. Above the log is the boot screen's
//! head: the name, a short line under it and the colours of the desk's
//! look (steps 445 and 446, `bootline.rs`). The log is 8 x 16 letters in
//! the look's colours; when its part of the screen is full it is cleared
//! and filled again from the top, so the newest lines are always the ones
//! to read.
//!
//! The framebuffer may sit high in the address space (a 64-bit BAR of a
//! graphics card), so it is mapped with `map_device_wc`, write-combining.

#[cfg(target_arch = "x86_64")]
#[path = "../../user/neo-gfx/src/font.rs"]
mod font;

#[cfg(target_arch = "x86_64")]
#[path = "../../user/neo-gfx/src/dijana.rs"]
#[allow(dead_code)]
mod dijana;

#[cfg(target_arch = "x86_64")]
mod real {
    use core::sync::atomic::{AtomicBool, Ordering};

    use super::{dijana, font};

    const CELL_W: u64 = 8;
    const CELL_H: u64 = 16;

    /// The boot screen's colours for one look (steps 445 and 446), from
    /// the display service's palettes, so the boot already looks like
    /// the desk that follows it.
    struct Style {
        /// The backdrop behind the name: top and bottom of a gradient.
        top: u32,
        bottom: u32,
        /// The name, the line under it, and the log's letters and paper.
        title: u32,
        line: u32,
        text: u32,
        paper: u32,
        /// A band behind the name (the ICE Look's green strip), or 0.
        strip: u32,
        /// Thin lines under the head, top to bottom (0 = none).
        rules: [u32; 3],
    }

    const STYLES: [Style; 4] = [
        // Neo Silver: the desk's teal gradient, a silver line.
        Style {
            top: 0x5A8086,
            bottom: 0x1C3236,
            title: 0xFFFFFF,
            line: 0xD8E4E2,
            text: 0xFFFFFF,
            paper: 0x14262A,
            strip: 0,
            rules: [0x9AA19C, 0, 0],
        },
        // ICE Look: QL MODE 4, black paper, green strip, red border.
        Style {
            top: 0x000000,
            bottom: 0x000000,
            title: 0x000000,
            line: 0xFFFFFF,
            text: 0xFFFFFF,
            paper: 0x000000,
            strip: 0x00B000,
            rules: [0xD00000, 0, 0],
        },
        // Roots: wood to vinyl black, gold name, the three thin stripes.
        Style {
            top: 0x3A2616,
            bottom: 0x141414,
            title: 0xF2B705,
            line: 0xF4E9D2,
            text: 0xF4E9D2,
            paper: 0x141414,
            strip: 0,
            rules: [0xC8102E, 0xF2B705, 0x1E8C3A],
        },
        // Ја волим Србију (step 594): walnut to the green of Šumadija,
        // cream name, the red and white woven rules.
        Style {
            top: 0x5A3A22,
            bottom: 0x2E4A1E,
            title: 0xF4ECDC,
            line: 0xF4ECDC,
            text: 0xF4ECDC,
            paper: 0x2A1C12,
            strip: 0,
            rules: [0xC8102E, 0xF4ECDC, 0xC8102E],
        },
    ];

    /// The head (name and line) is this tall, when the screen is at
    /// least 480 rows; the log goes below it.
    const HEAD_H: u64 = 112;

    struct Screen {
        base: u64,
        width: u64,
        height: u64,
        pitch: u64,
        col: u64,
        row: u64,
        /// Where the log starts (below the head), in pixels.
        top: u64,
        look: u8,
        line: &'static str,
        /// Dijana's words beside her picture.
        hello: &'static str,
    }

    static mut SCREEN: Option<Screen> = None;
    static ON: AtomicBool = AtomicBool::new(false);

    /// The kernel half of the work: map the framebuffer, draw the boot
    /// screen, show the log so far and keep showing new lines.
    ///
    /// The framebuffer is mapped write-combining (PAT entry 1, step 125):
    /// on a real PC the firmware's MTRRs leave it uncached, so each pixel
    /// was a trip of its own across the PCI Express link and a full
    /// 1920 x 1080 screen took a large part of a second (step 444).
    pub fn init(look: u8, line: &'static str, hello: &'static str) {
        let Some(fb) = crate::pvh::boot_framebuffer() else { return };
        if fb.kind != 1 || fb.bpp != 32 || fb.width < 320 || fb.height < 200 || fb.pitch < fb.width * 4 {
            return;
        }
        let size = fb.pitch as u64 * fb.height as u64;
        let Ok(base) = crate::arch::paging::map_device_wc(fb.addr, size) else {
            crate::kprintln!("Screen text: the framebuffer at {:#x} cannot be mapped.", fb.addr);
            return;
        };
        let top = if fb.height >= 480 && fb.width >= 640 { HEAD_H } else { 0 };
        // Safe: one core, before the display service and any other thread.
        unsafe {
            *core::ptr::addr_of_mut!(SCREEN) = Some(Screen {
                base,
                width: fb.width as u64,
                height: fb.height as u64,
                pitch: fb.pitch as u64,
                col: 0,
                row: 0,
                top,
                look: look.min(3),
                line,
                hello,
            })
        };
        head();
        clear_in();
        replay(0);
        ON.store(true, Ordering::Relaxed);
        crate::kprintln!(
            "Screen text: the log is drawn on the boot screen {}x{} (framebuffer at {:#x}, write-combining).",
            fb.width,
            fb.height,
            fb.addr
        );
    }

    /// The look or the line changed (read from `ENVARC:` once the disk is
    /// there): the head is drawn again and the log shown again under it.
    pub fn restyle(look: u8, line: &'static str, hello: &'static str) {
        let Some(s) = screen() else { return };
        if s.look == look.min(3) && s.line == line && s.hello == hello {
            return;
        }
        let was = ON.swap(false, Ordering::Relaxed);
        s.look = look.min(3);
        s.line = line;
        s.hello = hello;
        head();
        clear_in();
        replay(3000);
        ON.store(was, Ordering::Relaxed);
    }

    fn screen() -> Option<&'static mut Screen> {
        // Safe: only the one core writes the log, and only when it has the console.
        unsafe { (*core::ptr::addr_of_mut!(SCREEN)).as_mut() }
    }

    fn style(s: &Screen) -> &'static Style {
        &STYLES[s.look as usize]
    }

    /// Pushes the gathered writes out to the screen.
    fn flush() {
        unsafe { core::arch::asm!("sfence", options(nostack, preserves_flags)) };
    }

    fn put_pixel(s: &Screen, x: u64, y: u64, color: u32) {
        let p = (s.base + y * s.pitch + x * 4) as *mut u32;
        unsafe { p.write_volatile(color) };
    }

    /// Rows `y0..y1` in one colour, written 8 bytes at a time.
    fn fill_rows(s: &Screen, y0: u64, y1: u64, color: u32) {
        let pair = (color as u64) << 32 | color as u64;
        for y in y0..y1.min(s.height) {
            let row = s.base + y * s.pitch;
            for x in 0..s.width / 2 {
                unsafe { ((row + x * 8) as *mut u64).write_volatile(pair) };
            }
            if s.width % 2 == 1 {
                put_pixel(s, s.width - 1, y, color);
            }
        }
    }

    fn mix(a: u32, b: u32, num: u64, den: u64) -> u32 {
        let ch = |shift: u32| {
            let (x, y) = ((a >> shift) & 0xFF, (b >> shift) & 0xFF);
            ((x as u64 * (den - num) + y as u64 * num) / den.max(1)) as u32
        };
        ch(16) << 16 | ch(8) << 8 | ch(0)
    }

    /// The head: the backdrop of the look, *Neo Boing Platinum OS* in
    /// letters twice the size, the line under it, and the look's rules.
    fn head() {
        let Some(s) = screen() else { return };
        if s.top == 0 {
            return;
        }
        let st = style(s);
        let h = s.top - 8;
        for y in 0..h {
            fill_rows(s, y, y + 1, mix(st.top, st.bottom, y, h));
        }
        if st.strip != 0 {
            fill_rows(s, 16, 56, st.strip);
        }
        let name = "Neo Boing Platinum OS";
        let x = s.width.saturating_sub(name.len() as u64 * 16) / 2;
        text(s, x, 20, name, 2, st.title);
        let len = s.line.chars().count() as u64;
        let x = s.width.saturating_sub(len * CELL_W) / 2;
        text(s, x, 68, s.line, 1, st.line);
        // Dijana, the mascot and logo, at the left, twice her size, with
        // her words beside her (step 447).
        if s.width >= 800 {
            sprite(s, 24, 4, 2);
            text(s, 24 + 2 * dijana::W as u64 + 16, 86, s.hello, 1, st.line);
        }
        let mut y = h;
        for rule in st.rules {
            if rule != 0 {
                fill_rows(s, y, y + 3, rule);
                y += 3;
            }
        }
        fill_rows(s, y, s.top, st.paper);
        flush();
    }

    /// Dijana's first idle frame at (`x`, `y`), each pixel `scale` x
    /// `scale`, in her own colours; the backdrop shows where she is not.
    fn sprite(s: &Screen, x: u64, y: u64, scale: u64) {
        let (w, h) = (dijana::W as u64, dijana::H as u64);
        for py in 0..h {
            for px in 0..w {
                let i = dijana::FRAMES[0][(py * w + px) as usize] as usize;
                if i == 0 {
                    continue;
                }
                let color = dijana::PALETTE[i];
                for sy in 0..scale {
                    for sx in 0..scale {
                        let (ax, ay) = (x + px * scale + sx, y + py * scale + sy);
                        if ax < s.width && ay < s.height {
                            put_pixel(s, ax, ay, color);
                        }
                    }
                }
            }
        }
    }

    /// `line` at (`x`, `y`) in `color`, each font pixel `scale` x `scale`;
    /// the backdrop shows between the letters.
    fn text(s: &Screen, x: u64, y: u64, line: &str, scale: u64, color: u32) {
        for (n, ch) in line.chars().enumerate() {
            let Some(g) = glyph_of(ch) else { continue };
            let x0 = x + n as u64 * CELL_W * scale;
            for (dy, bits) in g.iter().enumerate() {
                for dx in 0..8u64 {
                    if bits & (0x80 >> dx) == 0 {
                        continue;
                    }
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let (px, py) = (x0 + dx * scale + sx, y + dy as u64 * scale + sy);
                            if px < s.width && py < s.height {
                                put_pixel(s, px, py, color);
                            }
                        }
                    }
                }
            }
        }
    }

    /// The glyph of a letter: printable ASCII is at its own place in the
    /// font (it starts with the space), the rest is looked up.
    fn glyph_of(ch: char) -> Option<&'static [u8; 16]> {
        let i = match ch {
            ' '..='~' => ch as usize - 0x20,
            _ => font::CHARS.chars().position(|c| c == ch)?,
        };
        font::GLYPHS.get(i)
    }

    /// The last `bytes` of the log (all of it for 0), drawn.
    fn replay(bytes: usize) {
        let mut chunk = [0u8; 256];
        let mut offset = 0;
        // Find where the log ends, then start `bytes` before that.
        if bytes > 0 {
            let mut total = 0;
            loop {
                let n = crate::console::read_log(total, &mut chunk);
                if n == 0 {
                    break;
                }
                total += n;
            }
            offset = total.saturating_sub(bytes);
        }
        loop {
            let n = crate::console::read_log(offset, &mut chunk);
            if n == 0 {
                break;
            }
            for &b in &chunk[..n] {
                draw(b);
            }
            offset += n;
        }
        flush();
    }

    fn draw(b: u8) {
        let Some(s) = screen() else { return };
        match b {
            b'\r' => {}
            b'\n' => {
                newline(s);
                flush();
            }
            0x20..=0x7E => {
                if (s.col + 1) * CELL_W > s.width {
                    newline(s);
                }
                glyph(s, b as char);
                s.col += 1;
            }
            _ => {}
        }
    }

    fn newline(s: &mut Screen) {
        s.col = 0;
        s.row += 1;
        if s.top + (s.row + 1) * CELL_H > s.height {
            clear_in();
        }
    }

    /// Clears the log's part of the screen (below the head) and starts
    /// again at its top.
    fn clear_in() {
        let Some(s) = screen() else { return };
        fill_rows(s, s.top, s.height, style(s).paper);
        s.col = 0;
        s.row = 0;
    }

    fn glyph(s: &Screen, ch: char) {
        let Some(g) = glyph_of(ch) else { return };
        let st = style(s);
        let (x0, y0) = (s.col * CELL_W, s.top + s.row * CELL_H);
        for (dy, bits) in g.iter().enumerate() {
            for dx in 0..8 {
                let on = bits & (0x80 >> dx) != 0;
                put_pixel(s, x0 + dx as u64, y0 + dy as u64, if on { st.text } else { st.paper });
            }
        }
    }

    /// One byte of kernel text.
    pub fn put(b: u8) {
        if ON.load(Ordering::Relaxed) {
            draw(b);
        }
    }

    /// The display service takes the screen: stop drawing text.
    pub fn stop() {
        ON.store(false, Ordering::Relaxed);
    }

    /// A panic or exception: take the screen back, clear it and show the end of the log.
    pub fn resume() {
        if screen().is_none() {
            return;
        }
        ON.store(false, Ordering::Relaxed);
        head();
        clear_in();
        replay(3000);
        ON.store(true, Ordering::Relaxed);
    }
}

#[cfg(target_arch = "x86_64")]
pub use real::{init, put, restyle, resume, stop};

#[cfg(not(target_arch = "x86_64"))]
#[allow(dead_code)]
pub fn init(_look: u8, _line: &'static str, _hello: &'static str) {}
#[cfg(not(target_arch = "x86_64"))]
#[allow(dead_code)]
pub fn restyle(_look: u8, _line: &'static str, _hello: &'static str) {}
#[cfg(not(target_arch = "x86_64"))]
pub fn put(_b: u8) {}
#[cfg(not(target_arch = "x86_64"))]
pub fn resume() {}
#[cfg(not(target_arch = "x86_64"))]
pub fn stop() {}
