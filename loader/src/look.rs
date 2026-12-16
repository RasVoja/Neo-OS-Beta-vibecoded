//! The start menu in the Neo look (step 806): the same list as the
//! classic menu of step 757, drawn on the screen in Neo's colours instead
//! of the firmware's text. A night-blue backdrop, Dijana's logo (variant
//! C of assets/logo/, the one the boot screen shows), the system's name,
//! a rounded panel with the entries in English and in Serbian, a blue bar
//! with Dijana's red scarf dot on the chosen entry, and the count as a
//! filling bar instead of numbers alone.
//!
//! It draws straight into the frame buffer the firmware set up, in the
//! mode it is in (Fortress sets Full HD later), and opens the graphics
//! protocol without taking it from the firmware's own text console, so
//! the classic menu can still take over at any moment (key C or K).
//!
//! Inspired by: rEFInd (Roderick W. Smith, UEFI, 2012), the Haiku boot
//! menu (BeOS successor, 2009), Apple's Startup Manager (Option key,
//! Intel Macs, 2006), GRUB's graphical themes (gfxmenu, GRUB 2, 2009),
//! AmigaOS Early Startup Control (Commodore, Amiga, 1990) and the Plymouth
//! boot splash (Linux, 2008).

use crate::{Entry, MENU_SECONDS};
use uefi::boot::{self, OpenProtocolAttributes, OpenProtocolParams};
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::console::text::{Key, ScanCode};

#[path = "../../user/neo-gfx/src/font.rs"]
mod font;

#[path = "../../fortress/src/logo64.rs"]
mod logo;

/// The backdrop, top and bottom of the gradient (the logo's own night blue).
const SKY_TOP: u32 = 0x060B17;
const SKY_BOTTOM: u32 = 0x12294F;
/// The panel behind the entries and its platinum edge.
const PANEL: u32 = 0x0D1830;
const EDGE: u32 = 0x8A94A3;
/// The letters: the name, an entry, the Serbian line, the hints.
const WHITE: u32 = 0xFBF7EF;
const SOFT: u32 = 0xB8C0CC;
const DIM: u32 = 0x7C8796;
/// The bar on the chosen entry (the logo's blue), Dijana's scarf, the
/// default's mark (her coat).
const BLUE: u32 = 0x3D8BFF;
const SCARF: u32 = 0xC62828;
const COAT: u32 = 0xD4924A;
/// The empty part of the count's bar.
const TRACK: u32 = 0x1C2C4C;

/// What happened in the menu.
pub enum Outcome {
    /// The entry with this number was chosen.
    Chosen(usize),
    /// C or K: switch to the other look, on the same entry (any key has
    /// stopped the count by then).
    Switch(usize),
}

/// The frame buffer: where it is and how a pixel is packed.
struct Fb {
    base: *mut u8,
    pitch: usize,
    w: usize,
    h: usize,
    shifts: (u8, u8, u8),
}

impl Fb {
    fn pack(&self, rgb: u32) -> u32 {
        let (r, g, b) = ((rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF);
        (r << self.shifts.0) | (g << self.shifts.1) | (b << self.shifts.2)
    }

    fn span(&self, x0: usize, x1: usize, y: usize, rgb: u32) {
        if y >= self.h {
            return;
        }
        let v = self.pack(rgb);
        let row = unsafe { self.base.add(y * self.pitch) } as *mut u32;
        for x in x0.min(self.w)..x1.min(self.w) {
            unsafe { row.add(x).write_volatile(v) };
        }
    }

    fn rect(&self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        for yy in y..y + h {
            self.span(x, x + w, yy, rgb);
        }
    }

    /// A filled rectangle with round corners of radius `r`.
    fn round(&self, x: usize, y: usize, w: usize, h: usize, r: usize, rgb: u32) {
        let r = r.min(w / 2).min(h / 2);
        for yy in 0..h {
            // Rows from the nearer edge; in the corners, the circle's width.
            let e = yy.min(h - 1 - yy);
            let inset = if e < r {
                let dy = 2 * (r - e) - 1;
                r - isqrt((4 * r * r).saturating_sub(dy * dy) / 4)
            } else {
                0
            };
            self.span(x + inset, x + w - inset, y + yy, rgb);
        }
    }

    /// `text` at (x, y), each font pixel `s` x `s`, the backdrop left as it is.
    fn text(&self, x: usize, y: usize, text: &str, s: usize, rgb: u32) {
        for (n, ch) in text.chars().enumerate() {
            let Some(g) = glyph(ch) else { continue };
            let x0 = x + n * 8 * s;
            for (dy, bits) in g.iter().enumerate() {
                for dx in 0..8 {
                    if bits & (0x80 >> dx) != 0 {
                        for sy in 0..s {
                            self.span(x0 + dx * s, x0 + dx * s + s, y + dy * s + sy, rgb);
                        }
                    }
                }
            }
        }
    }

    /// Dijana's logo, each pixel `s` x `s`.
    fn logo(&self, x: usize, y: usize, s: usize) {
        for py in 0..logo::H {
            for px in 0..logo::W {
                let i = logo::PIXELS[py * logo::W + px] as usize;
                if i != 0 {
                    self.rect(x + px * s, y + py * s, s, s, logo::PALETTE[i]);
                }
            }
        }
    }
}

fn isqrt(n: usize) -> usize {
    let mut x = 0;
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    x
}

/// The glyph of a letter (printable ASCII at its own place, the rest looked up).
fn glyph(ch: char) -> Option<&'static [u8; 16]> {
    let i = match ch {
        ' '..='~' => ch as usize - 0x20,
        _ => font::CHARS.chars().position(|c| c == ch)?,
    };
    font::GLYPHS.get(i)
}

fn mix(a: u32, b: u32, t: usize, of: usize) -> u32 {
    let ch = |sh: u32| {
        let (x, y) = (((a >> sh) & 0xFF) as usize, ((b >> sh) & 0xFF) as usize);
        ((x * (of - t) + y * t) / of.max(1)) as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// The screen the firmware shows now, if it can be drawn on directly.
fn frame_buffer() -> Option<Fb> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>().ok()?;
    // Not exclusive: the firmware's text console keeps the screen too, so
    // the classic menu still works after this one.
    let mut gop = unsafe {
        boot::open_protocol::<GraphicsOutput>(
            OpenProtocolParams { handle, agent: boot::image_handle(), controller: None },
            OpenProtocolAttributes::GetProtocol,
        )
    }
    .ok()?;
    let info = gop.current_mode_info();
    let shifts = match info.pixel_format() {
        PixelFormat::Bgr => (16, 8, 0),
        PixelFormat::Rgb => (0, 8, 16),
        _ => return None,
    };
    let (w, h) = info.resolution();
    if w < 640 || h < 480 {
        return None;
    }
    let mut fb = gop.frame_buffer();
    Some(Fb { base: fb.as_mut_ptr(), pitch: info.stride() * 4, w, h, shifts })
}

/// Whether the Neo look can be drawn here (a frame buffer of 640 x 480 or more).
pub fn available() -> bool {
    frame_buffer().is_some()
}

/// Where everything goes, from the screen's size.
struct Layout {
    /// 2 on Full HD and up, 1 below 900 lines.
    u: usize,
    panel_x: usize,
    panel_y: usize,
    panel_w: usize,
    row_h: usize,
    bar_y: usize,
}

/// The height of the logo, the name and the line under it, with the gaps.
fn header(u: usize) -> usize {
    64 * (u + 1) + 16 * u + 32 * u + 4 * u + 16 * u + 28 * u
}

fn layout(fb: &Fb, n: usize) -> Layout {
    let u = if fb.h >= 900 && fb.w >= 1280 { 2 } else { 1 };
    let row_h = 34 * u;
    let panel_w = (720 * u).min(fb.w - 16);
    let panel_h = n * row_h + 16 * u;
    let top = header(u);
    let total = top + panel_h + 72 * u;
    let y0 = fb.h.saturating_sub(total) / 2;
    Layout { u, panel_x: (fb.w - panel_w) / 2, panel_y: y0 + top, panel_w, row_h, bar_y: y0 + top + panel_h + 20 * u }
}

/// The whole screen but the rows and the count.
fn backdrop(fb: &Fb, l: &Layout, n: usize) {
    for y in 0..fb.h {
        fb.span(0, fb.w, y, mix(SKY_TOP, SKY_BOTTOM, y, fb.h));
    }
    let u = l.u;
    let y0 = l.panel_y - header(u);
    fb.logo((fb.w - 64 * (u + 1)) / 2, y0, u + 1);
    let name = "Neo Boing Platinum OS";
    let ny = y0 + 64 * (u + 1) + 16 * u;
    fb.text((fb.w - name.len() * 16 * u) / 2, ny, name, 2 * u, WHITE);
    let sub = "start menu \u{b7} meni za start";
    fb.text((fb.w - sub.chars().count() * 8 * u) / 2, ny + 32 * u + 4 * u, sub, u, SOFT);
    // The panel: a platinum edge, then the panel itself.
    let ph = n * l.row_h + 16 * u;
    fb.round(l.panel_x, l.panel_y, l.panel_w, ph, 14 * u, EDGE);
    fb.round(l.panel_x + u, l.panel_y + u, l.panel_w - 2 * u, ph - 2 * u, 13 * u, PANEL);
    // The keys, in English and in Serbian.
    let keys = [
        ("Up, Down: choose \u{b7} Enter: start \u{b7} 1-9: at once \u{b7} C: classic menu", SOFT),
        ("Gore, Dole: biraj \u{b7} Enter: pokreni \u{b7} 1-9: odmah \u{b7} K: klasi\u{10d}an meni", DIM),
    ];
    for (i, (t, c)) in keys.iter().enumerate() {
        fb.text((fb.w - t.chars().count() * 8 * u) / 2, l.bar_y + 32 * u + i * 20 * u, t, u, *c);
    }
}

/// One entry row, chosen or not.
fn row(fb: &Fb, l: &Layout, i: usize, e: &Entry, chosen: bool, default: bool) {
    let u = l.u;
    let (x, y) = (l.panel_x + 8 * u, l.panel_y + 8 * u + i * l.row_h);
    let w = l.panel_w - 16 * u;
    fb.rect(x, y, w, l.row_h, PANEL);
    if chosen {
        fb.round(x, y + u, w, l.row_h - 2 * u, 10 * u, BLUE);
        // Dijana's scarf: a red dot before the chosen entry.
        fb.round(x + 8 * u, y + l.row_h / 2 - 4 * u, 8 * u, 8 * u, 4 * u, SCARF);
    }
    // The number: the key that starts this entry at once.
    let nx = x + 24 * u;
    fb.round(nx, y + 7 * u, 20 * u, 20 * u, 6 * u, if chosen { WHITE } else { TRACK });
    let mut d = [0u8; 4];
    let digit = char::from_digit((i + 1) as u32, 10).unwrap_or('?').encode_utf8(&mut d);
    fb.text(nx + 6 * u, y + 9 * u, digit, u, if chosen { BLUE } else { SOFT });
    let tx = nx + 32 * u;
    fb.text(tx, y + 3 * u, e.label, u, if chosen { WHITE } else { 0xE6EAF0 });
    fb.text(tx, y + 18 * u, e.sr, u, if chosen { 0xE3ECFF } else { DIM });
    if default {
        let tag = "default \u{b7} podrazumevano";
        let tw = tag.chars().count() * 8 * u;
        fb.text(x + w - tw - 12 * u, y + 10 * u, tag, u, if chosen { WHITE } else { COAT });
    }
}

/// The count: a bar that empties as the seconds pass, and the words.
fn count(fb: &Fb, l: &Layout, left: u32, stopped: bool) {
    let u = l.u;
    let (x, w) = (l.panel_x, l.panel_w);
    // The backdrop is a gradient: paint the strip in its colours again.
    for y in l.bar_y - 2 * u..l.bar_y + 27 * u {
        fb.span(x, x + w, y, mix(SKY_TOP, SKY_BOTTOM, y, fb.h));
    }
    if stopped {
        let t = "Count stopped \u{b7} Odbrojavanje stalo";
        fb.text((fb.w - t.chars().count() * 8 * u) / 2, l.bar_y + 2 * u, t, u, SOFT);
        return;
    }
    let bw = w / 2;
    let bx = x + (w - bw) / 2;
    fb.round(bx, l.bar_y, bw, 6 * u, 3 * u, TRACK);
    let full = MENU_SECONDS * 20;
    let on = bw * left as usize / full as usize;
    if on >= 6 * u {
        fb.round(bx, l.bar_y, on, 6 * u, 3 * u, BLUE);
        fb.round(bx + on - 6 * u, l.bar_y, 6 * u, 6 * u, 3 * u, SCARF);
    }
    let mut t = alloc::string::String::new();
    let secs = left.div_ceil(20);
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("Starts in {} s \u{b7} Kre\u{107}e za {} s", secs, secs));
    fb.text((fb.w - t.chars().count() * 8 * u) / 2, l.bar_y + 10 * u, &t, u, SOFT);
}

/// A line on the first serial port only (COM1, 0x3F8), so a log or the
/// tests see the menu that is drawn: the firmware's text console would
/// write over the picture. A port that never gets ready is left alone.
fn serial(line: &str) {
    for b in line.bytes().chain(*b"\r\n") {
        let mut tries = 0u32;
        loop {
            let lsr: u8;
            unsafe { core::arch::asm!("in al, dx", out("al") lsr, in("dx") 0x3FDu16, options(nomem, nostack)) };
            if lsr & 0x20 != 0 {
                break;
            }
            tries += 1;
            if tries > 100_000 || lsr == 0xFF {
                return;
            }
        }
        unsafe { core::arch::asm!("out dx, al", in("dx") 0x3F8u16, in("al") b, options(nomem, nostack)) };
    }
}

/// The menu in the Neo look. `None` when the screen cannot be drawn on
/// (the caller shows the classic menu). Same keys as the classic menu,
/// plus C or K for the classic one.
pub fn menu(list: &[Entry], first: usize, sel: usize, stopped: bool) -> Option<Outcome> {
    let fb = frame_buffer()?;
    let n = list.len();
    let l = layout(&fb, n);
    uefi::system::with_stdout(|o| {
        let _ = o.enable_cursor(false);
    });
    backdrop(&fb, &l, n);
    serial("Neo loader: start menu (izbor pri startu), Neo look");
    for (i, e) in list.iter().enumerate() {
        let mut t = alloc::string::String::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("  {}  {} \u{b7} {}", i + 1, e.label, e.sr));
        serial(&t);
    }
    let mut sel = sel;
    for (i, e) in list.iter().enumerate() {
        row(&fb, &l, i, e, i == sel, i == first);
    }
    let mut left = MENU_SECONDS * 20;
    let mut stopped = stopped;
    count(&fb, &l, left, stopped);
    loop {
        if !stopped && left == 0 {
            return Some(Outcome::Chosen(first));
        }
        let key = uefi::system::with_stdin(|i| i.read_key());
        let mut moved = None;
        match key {
            Ok(Some(Key::Printable(c))) => match char::from(c) {
                '\r' | '\n' => return Some(Outcome::Chosen(sel)),
                d @ '1'..='9' if (d as usize - '1' as usize) < n => {
                    return Some(Outcome::Chosen(d as usize - '1' as usize))
                }
                'c' | 'C' | 'k' | 'K' => return Some(Outcome::Switch(sel)),
                _ => {}
            },
            Ok(Some(Key::Special(ScanCode::UP))) => moved = Some(if sel == 0 { n - 1 } else { sel - 1 }),
            Ok(Some(Key::Special(ScanCode::DOWN))) => moved = Some((sel + 1) % n),
            Ok(Some(Key::Special(ScanCode::HOME | ScanCode::PAGE_UP))) => moved = Some(0),
            Ok(Some(Key::Special(ScanCode::END | ScanCode::PAGE_DOWN))) => moved = Some(n - 1),
            _ => {}
        }
        if matches!(key, Ok(Some(_))) && !stopped {
            stopped = true;
            count(&fb, &l, left, stopped);
            serial("Neo loader: Count stopped: choose with Up, Down and Enter.");
        }
        if let Some(m) = moved {
            row(&fb, &l, sel, &list[sel], false, sel == first);
            sel = m;
            row(&fb, &l, sel, &list[sel], true, sel == first);
        }
        boot::stall(50_000);
        if !stopped {
            left -= 1;
            if left % 4 == 0 {
                count(&fb, &l, left, stopped);
            }
        }
    }
}
