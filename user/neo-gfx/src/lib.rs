//! Drawing for Neo programs: a `Canvas` over 32-bit pixels (0xRRGGBB) with
//! rectangles, discs, rings, lines, text in the Neo 8x16 font and
//! palette sprites (Dijana's frames, in `dijana`), all kept inside a clip
//! rectangle; and `Window`, which opens a window through the display
//! service and hands its events to the program.
//!
//! The display service draws the desk with the same canvas, over the
//! framebuffer; a program draws over the memory it shares with the service.

#![no_std]

pub use neo_look::{colours, contrast};
pub mod ctxmenu;
pub mod datatypes;
pub mod dijana;
pub mod dijana_roots;
pub mod font;
pub mod font_readable;
pub mod font_system;
pub mod gadgets;
pub mod icons;
pub use neo_font::names;
pub mod kit;
pub mod residents;
pub mod smooth;
pub mod theme;
pub mod thumb;

use core::cell::Cell;
use neo_rt::{Error, Handle};

/// x, y, width, height.
pub type Rect = (i32, i32, i32, i32);

/// Pixels to draw on: `w` x `h`, row after row.
pub struct Canvas {
    px: Cell<*mut u32>,
    /// Pixels from one row to the next: `w`, or more for a part of a
    /// larger picture (a room in a window, step 1739).
    stride: i32,
    pub w: i32,
    pub h: i32,
    /// Drawing only touches this rectangle: x0, y0, x1, y1 (exclusive).
    clip: Cell<(i32, i32, i32, i32)>,
    /// What `clear_clip` gives back: all of it, or as much as a room has
    /// now.
    whole: Cell<(i32, i32)>,
}

impl Canvas {
    /// A canvas over `w` x `h` pixels at `px`.
    ///
    /// # Safety
    /// `px` must point to at least `w * h` writable pixels that stay valid
    /// as long as the canvas.
    pub unsafe fn new(px: *mut u32, w: i32, h: i32) -> Canvas {
        Canvas { px: Cell::new(px), stride: w, w, h, clip: Cell::new((0, 0, w, h)), whole: Cell::new((w, h)) }
    }

    /// A part of this canvas, `w` x `h` from (x, y), as one of its own.
    /// It must not outlive the picture (programs keep theirs for life).
    pub fn part(&self, (x, y, w, h): Rect) -> Canvas {
        let (x, y) = (x.clamp(0, self.w), y.clamp(0, self.h));
        let (w, h) = (w.clamp(0, self.w - x), h.clamp(0, self.h - y));
        // Safe: inside this canvas' own block.
        let px = unsafe { self.px.get().add((y * self.stride + x) as usize) };
        Canvas { px: Cell::new(px), stride: self.stride, w, h, clip: Cell::new((0, 0, w, h)), whole: Cell::new((w, h)) }
    }

    /// The clip rectangle as x0, y0, x1, y1.
    pub fn clip(&self) -> (i32, i32, i32, i32) {
        self.clip.get()
    }

    /// Limits drawing to a rectangle (inside the canvas).
    pub fn set_clip(&self, (x, y, w, h): Rect) {
        let (mw, mh) = self.whole.get();
        self.clip.set((x.max(0), y.max(0), (x + w).min(mw), (y + h).min(mh)));
    }

    /// Lets drawing reach the whole canvas again.
    pub fn clear_clip(&self) {
        let (w, h) = self.whole.get();
        self.clip.set((0, 0, w, h));
    }

    pub fn get(&self, x: i32, y: i32) -> u32 {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            // Inside the canvas, checked above.
            unsafe { self.px.get().add((y * self.stride + x) as usize).read_volatile() }
        } else {
            0
        }
    }

    pub fn put(&self, x: i32, y: i32, c: u32) {
        let (x0, y0, x1, y1) = self.clip.get();
        if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
            // Inside the clip, which is inside the canvas.
            unsafe { self.px.get().add((y * self.stride + x) as usize).write_volatile(c) };
        }
    }

    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        // Steps 1500 and 1501: the high-contrast look reaches every program.
        self.paint(x, y, w, h, contrast::fill(c, w, h));
        if let Some(edge) = contrast::outline(c, w, h) {
            self.frame(x, y, w, h, edge);
        }
    }

    /// `rect` with the colour as it is, in every contrast: a sample of a
    /// colour, a picture.
    pub fn paint(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x0, y0, x1, y1) = self.clip.get();
        let (xa, xb) = (x.max(x0), (x + w).min(x1));
        if xb <= xa {
            return;
        }
        for yy in y.max(y0)..(y + h).min(y1) {
            if xb - xa < 16 {
                for xx in xa..xb {
                    // Inside the clip, which is inside the canvas.
                    unsafe { self.px.get().add((yy * self.stride + xx) as usize).write_volatile(c) };
                }
                continue;
            }
            // The same for a longer row: by the widest path (step 1478).
            let row = unsafe {
                core::slice::from_raw_parts_mut(self.px.get().add((yy * self.stride + xa) as usize), (xb - xa) as usize)
            };
            neo_fast::fill(row, c);
        }
    }

    /// Multiplies each channel of the pixels in a rectangle (inside the
    /// clip) by its 256ths: shadows and dimmed windows (step 1478).
    pub fn tint(&self, (x, y, w, h): Rect, rgb: (u32, u32, u32)) {
        let (x0, y0, x1, y1) = self.clip.get();
        let (xa, xb) = (x.max(x0), (x + w).min(x1));
        if xb <= xa {
            return;
        }
        for yy in y.max(y0)..(y + h).min(y1) {
            // Inside the clip, which is inside the canvas.
            let row = unsafe {
                core::slice::from_raw_parts_mut(self.px.get().add((yy * self.stride + xa) as usize), (xb - xa) as usize)
            };
            neo_fast::tint(row, rgb);
        }
    }

    /// Changes every pixel of a rectangle (inside the clip) by `f`; the
    /// same colour many times in a row is worked out once (step 1665).
    pub fn each(&self, (x, y, w, h): Rect, f: impl Fn(u32) -> u32) {
        let (x0, y0, x1, y1) = self.clip.get();
        let (xa, xb) = (x.max(x0), (x + w).min(x1));
        if xb <= xa {
            return;
        }
        let mut last = (0xFFFFFF, f(0xFFFFFF));
        for yy in y.max(y0)..(y + h).min(y1) {
            // Inside the clip, which is inside the canvas.
            let row = unsafe {
                core::slice::from_raw_parts_mut(self.px.get().add((yy * self.stride + xa) as usize), (xb - xa) as usize)
            };
            for p in row {
                if *p != last.0 {
                    last = (*p, f(*p));
                }
                *p = last.1;
            }
        }
    }

    /// Copies a picture of `sw` x `sh` pixels (rows `stride` pixels apart)
    /// with its top left corner at `(x, y)`, inside the clip, a row at a
    /// time. The compositor uses it for a window's own picture (step 127).
    ///
    /// # Safety
    /// `src` must point to at least `stride * sh` readable pixels.
    pub unsafe fn blit(&self, x: i32, y: i32, src: *const u32, sw: i32, sh: i32, stride: i32) {
        let (x0, y0, x1, y1) = self.clip.get();
        let (xa, xb) = (x.max(x0), (x + sw).min(x1));
        if xb <= xa {
            return;
        }
        for yy in y.max(y0)..(y + sh).min(y1) {
            let from = src.add(((yy - y) * stride + (xa - x)) as usize);
            let to = self.px.get().add((yy * self.stride + xa) as usize);
            core::ptr::copy_nonoverlapping(from, to, (xb - xa) as usize);
        }
    }

    /// Draws a picture of `sw` x `sh` pixels (rows `stride` apart) scaled to
    /// `dw` x `dh` at `(x, y)`, nearest pixel, inside the clip: a program's
    /// own screen made larger (step 128), or a window sliding into the Bar
    /// made smaller (step 129).
    ///
    /// # Safety
    /// `src` must point to at least `stride * sh` readable pixels.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn blit_scaled(&self, (x, y, dw, dh): Rect, src: *const u32, sw: i32, sh: i32, stride: i32) {
        if dw <= 0 || dh <= 0 || sw <= 0 || sh <= 0 {
            return;
        }
        let (x0, y0, x1, y1) = self.clip.get();
        for yy in y.max(y0)..(y + dh).min(y1) {
            let sy = ((yy - y) as i64 * sh as i64 / dh as i64) as i32;
            let row = src.add((sy * stride) as usize);
            for xx in x.max(x0)..(x + dw).min(x1) {
                let sx = ((xx - x) as i64 * sw as i64 / dw as i64) as i32;
                self.px.get().add((yy * self.stride + xx) as usize).write(row.add(sx as usize).read());
            }
        }
    }

    /// A one-pixel outline.
    pub fn frame(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let c = contrast::ink(c);
        self.paint(x, y, w, 1, c);
        self.paint(x, y + h - 1, w, 1, c);
        self.paint(x, y, 1, h, c);
        self.paint(x + w - 1, y, 1, h, c);
    }

    pub fn disc(&self, cx: i32, cy: i32, r: i32, c: u32) {
        let c = contrast::ink(c);
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r {
                    self.put(cx + x, cy + y, c);
                }
            }
        }
    }

    /// A circle two pixels wide.
    pub fn ring(&self, cx: i32, cy: i32, r: i32, c: u32) {
        let c = contrast::ink(c);
        for y in -r..=r {
            for x in -r..=r {
                let d = x * x + y * y;
                if d <= r * r && d > (r - 2) * (r - 2) {
                    self.put(cx + x, cy + y, c);
                }
            }
        }
    }

    /// A line `thick` pixels wide (Bresenham, stamped with small squares).
    pub fn line(&self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32) {
        let c = contrast::ink(c);
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.paint(x - thick / 2, y - thick / 2, thick, thick, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Indexed pixels (`w` wide, row after row; index 0 is transparent)
    /// through `palette`, each one drawn as a `scale` x `scale` square.
    /// Dijana's frames are drawn this way.
    pub fn sprite(&self, x: i32, y: i32, pixels: &[u8], w: i32, palette: &[u32], scale: i32) {
        for (i, &p) in pixels.iter().enumerate() {
            if p != 0 {
                let (col, row) = (i as i32 % w, i as i32 / w);
                let c = palette.get(p as usize).copied().unwrap_or(0);
                self.paint(x + col * scale, y + row * scale, scale, scale, c);
            }
        }
    }

    /// Text in the 8x16 font, `scale` times as large; returns where the
    /// next character would go. Characters the font lacks leave a gap.
    /// With `set_system_font(true)` the heavy "Neo System" font is used.
    pub fn text(&self, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32 {
        self.letters(smooth(), x, y, s, scale, c)
    }

    /// Words that stand alone (a button, a menu row, a title): in the
    /// system's font with its own widths (step 1683), where `text` keeps
    /// columns of 8 pixels. `label_width` says how long it is.
    pub fn label(&self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        self.letters(label_font(), x, y, s, 1, c)
    }

    /// Words in a font of the caller's, `None` the 8x16 one.
    pub fn letters(&self, smooth: Option<&Smooth>, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32 {
        let c = contrast::ink(c);
        let mut x4 = x * 4;
        for ch in s.chars() {
            if let Some(l) = smooth.and_then(|f| (f.letter)(ch, scale, (x4 & 3) as u8)) {
                self.ink((x4 >> 2) + l.x, y + LINE * scale - l.y, l.w, l.ink, c);
                x4 += l.wide;
                continue;
            }
            let x = (x4 + 3) >> 2;
            if let Some(i) = font::CHARS.chars().position(|f| f == ch) {
                for (row, bits) in letter(i).iter().enumerate() {
                    for col in 0..8 {
                        if bits >> (7 - col) & 1 != 0 {
                            self.paint(x + col * scale, y + row as i32 * scale, scale, scale, c);
                        }
                    }
                }
            }
            x4 = (x + 8 * scale) * 4;
        }
        (x4 + 3) >> 2
    }

    /// Colours a picture of greys, `w` to a row: 0 leaves what is there,
    /// 255 is the colour itself.
    pub fn ink(&self, x: i32, y: i32, w: i32, ink: &[u8], c: u32) {
        let (x0, y0, x1, y1) = self.clip.get();
        if w <= 0 || x >= x1 || x + w <= x0 {
            return;
        }
        let (r, g, b) = (c >> 16 & 255, c >> 8 & 255, c & 255);
        for (k, row) in ink.chunks(w as usize).enumerate() {
            let yy = y + k as i32;
            if !(y0..y1).contains(&yy) {
                continue;
            }
            for (k, &a) in row.iter().enumerate() {
                let xx = x + k as i32;
                if a == 0 || !(x0..x1).contains(&xx) {
                    continue;
                }
                let a = a as u32 + (a as u32 >> 7);
                let old = self.get(xx, yy);
                let mix = |new: u32, old: u32| (new * a + old * (256 - a)) >> 8;
                self.put(xx, yy, mix(r, old >> 16 & 255) << 16 | mix(g, old >> 8 & 255) << 8 | mix(b, old & 255));
            }
        }
    }
}

/// The row of the 8x16 font that letters stand on.
const LINE: i32 = 13;

/// A smooth letter (step 1683): how far the next one is, in quarters of a
/// pixel, and its picture from the line it stands on.
pub struct Letter {
    pub wide: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub ink: &'static [u8],
}

/// Who draws the smooth letters: a font, the scale, and where in a pixel
/// the letter begins (quarters). `None`: no such letter, the 8x16 one
/// stands there.
pub struct Smooth {
    pub wide: fn(char, i32) -> Option<i32>,
    pub letter: fn(char, i32, u8) -> Option<Letter>,
}

static SMOOTH: core::sync::atomic::AtomicPtr<Smooth> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());

/// `Canvas::text` draws with this font from now on, or with the 8x16 one.
pub fn set_smooth(font: Option<&'static Smooth>) {
    let p = font.map_or(core::ptr::null_mut(), |f| f as *const Smooth as *mut Smooth);
    SMOOTH.store(p, core::sync::atomic::Ordering::Relaxed);
}

static TOLD_SMOOTH: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static LABEL: core::sync::atomic::AtomicPtr<Smooth> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
static ON_SMOOTH: core::sync::atomic::AtomicPtr<()> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());

/// `Canvas::label` draws with this font from now on, or as `text` does.
pub fn set_label(font: Option<&'static Smooth>) {
    let p = font.map_or(core::ptr::null_mut(), |f| f as *const Smooth as *mut Smooth);
    LABEL.store(p, core::sync::atomic::Ordering::Relaxed);
}

/// The font of `Canvas::label`; `smooth()` when it has none of its own.
fn label_font() -> Option<&'static Smooth> {
    label_only().or_else(smooth)
}

/// The labels' own font, when there is one.
pub fn label_only() -> Option<&'static Smooth> {
    if readable_font() || system_font() {
        return None;
    }
    // Safe: only `set_label` stores here, and it takes a `'static`.
    unsafe { LABEL.load(core::sync::atomic::Ordering::Relaxed).as_ref() }
}

/// How wide `Canvas::label` draws words.
pub fn label_width(s: &str) -> i32 {
    width_in(label_font(), s, 1)
}

/// What `smooth::parse` found, as the desk tells it: 0 off, else the font
/// and the points.
pub const fn smooth_word(font: u64, size: u64) -> u64 {
    if font == 0 {
        0
    } else {
        font | size << 4
    }
}

/// Sets a function that runs when the desk says which smooth letters to
/// use (step 1683; `smooth_word`), the first time as the program's first window opens.
pub fn on_smooth(f: fn(u64)) {
    ON_SMOOTH.store(f as *mut (), core::sync::atomic::Ordering::Relaxed);
}

/// The smooth font, when letters are drawn with it now: the readable font
/// (step 1507) and Neo System (step 1012) go before it.
pub fn smooth() -> Option<&'static Smooth> {
    if readable_font() || system_font() {
        return None;
    }
    // Safe: only `set_smooth` stores here, and it takes a `'static`.
    unsafe { SMOOTH.load(core::sync::atomic::Ordering::Relaxed).as_ref() }
}

/// How wide `Canvas::text` draws a line.
pub fn text_width(s: &str, scale: i32) -> i32 {
    width_in(smooth(), s, scale)
}

pub fn width_in(font: Option<&Smooth>, s: &str, scale: i32) -> i32 {
    let Some(f) = font else { return s.chars().count() as i32 * 8 * scale };
    let wide = s.chars().fold(0, |x, ch| match (f.wide)(ch, scale) {
        Some(w) => x + w,
        None => (((x + 3) >> 2) + 8 * scale) * 4,
    });
    (wide + 3) >> 2
}

/// As much of a line as fits in `room` pixels.
pub fn text_fit(s: &str, scale: i32, room: i32) -> &str {
    let Some(f) = smooth() else {
        return s.char_indices().nth((room / (8 * scale)).max(0) as usize).map_or(s, |(i, _)| &s[..i]);
    };
    let (mut x, mut end) = (0, s.len());
    for (i, ch) in s.char_indices() {
        x = (f.wide)(ch, scale).map_or((((x + 3) >> 2) + 8 * scale) * 4, |w| x + w);
        if (x + 3) >> 2 > room {
            end = i;
            break;
        }
    }
    &s[..end]
}

/// How `Canvas::glyph` draws a letter: its height in pixels (its width is
/// half of it), heavier, leaning.
#[derive(Clone, Copy)]
pub struct Pen {
    pub size: i32,
    pub bold: bool,
    pub italic: bool,
}

impl Canvas {
    /// One letter of the 8x16 font at any height (step 1433, Quill's
    /// printed page): bold is a second stroke beside the first (never
    /// closing the gap to the next one), italics
    /// lean by a fifth, and edges are smoothed with what is under them.
    /// Returns where the next letter would go.
    pub fn glyph(&self, x: i32, y: i32, ch: char, pen: Pen, c: u32) -> i32 {
        let next = x + pen.size / 2;
        let (clip_x, clip_y, clip_w, clip_h) = self.clip();
        if next + 8 < clip_x || x > clip_x + clip_w || y + pen.size < clip_y || y > clip_y + clip_h {
            return next;
        }
        let Some(i) = font::CHARS.chars().position(|f| f == ch) else { return next };
        let c = contrast::ink(c);
        let bits = letter(i);
        let on = |col: i32, row: i32| {
            (0..8).contains(&col) && (0..16).contains(&row) && bits[row as usize] >> (7 - col) & 1 != 0
        };
        if pen.size == 16 && !pen.italic {
            for row in 0..16 {
                for col in 0..9 {
                    if on(col, row) || pen.bold && on(col - 1, row) && !on(col + 1, row) {
                        self.paint(x + col, y + row, 1, 1, c);
                    }
                }
            }
            return next;
        }
        // Four by four samples a pixel, in 1/64ths of the font's pixels.
        let step = 64 * 16 / pen.size;
        let lean = if pen.italic { pen.size / 5 + 1 } else { 0 };
        for dy in 0..pen.size {
            for dx in -1..pen.size / 2 + lean + 2 {
                let mut hits = 0;
                for sub in 0..16 {
                    let v = dy * step + (sub / 4 * 2 + 1) * step / 8;
                    let shift = if pen.italic { (16 * 64 - v) / 5 - 64 } else { 0 };
                    let u = dx * step + (sub % 4 * 2 + 1) * step / 8 - shift;
                    let (col, row) = (u.div_euclid(64), v / 64);
                    // Bold does not close the gap to the next stroke (an m
                    // stays an m); it takes half of it.
                    let gap = on(col + 1, row) && u.rem_euclid(64) >= 32;
                    if on(col, row) || pen.bold && !gap && on(col - 1, row) {
                        hits += 1;
                    }
                }
                if hits == 16 {
                    self.paint(x + dx, y + dy, 1, 1, c);
                } else if hits > 0 {
                    let under = self.get(x + dx, y + dy);
                    let part = |s: u32| ((c >> s & 0xFF) * hits + (under >> s & 0xFF) * (16 - hits)) / 16 << s;
                    self.paint(x + dx, y + dy, 1, 1, part(16) | part(8) | part(0));
                }
            }
        }
        next
    }
}

/// The rows of letter `i` of `font::CHARS` in the font chosen now. The
/// readable font (step 1507) has no Cyrillic; those stay as they are.
fn letter(i: usize) -> [u8; 16] {
    if readable_font() && i < font_readable::GLYPHS.len() {
        font_readable::GLYPHS[i]
    } else if system_font() {
        font_system::GLYPHS[i]
    } else if BENCH.load(core::sync::atomic::Ordering::Relaxed) {
        // Every stroke two pixels wide, where that closes no gap.
        font::GLYPHS[i].map(|g| g | g >> 1 & !(g << 1))
    } else {
        font::GLYPHS[i]
    }
}

/// "Neo Bench" (step 1684): the 8x16 font as the Amiga's screens wrote,
/// with strokes two pixels wide.
static BENCH: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub fn set_bench(on: bool) {
    BENCH.store(on, core::sync::atomic::Ordering::Relaxed);
}

/// `ACCESS FONT READABLE` (step 1507): Atkinson Hyperlegible Mono.
static READABLE_FONT: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub fn set_readable_font(on: bool) {
    READABLE_FONT.store(on, core::sync::atomic::Ordering::Relaxed);
}
pub fn readable_font() -> bool {
    READABLE_FONT.load(core::sync::atomic::Ordering::Relaxed)
}

/// What the desk says about the look (`EVENT_LOOK`): the contrast, and
/// from step 1507 `a1`: the kind of colours in the low byte, then a bit
/// for the readable font, and a bit for smooth letters (step 1683).
/// Returns true when something changed.
fn take_look(a0: u64, a1: u64) -> bool {
    let smooth = a1 >> 9 & 0xFFF;
    let turned = TOLD_SMOOTH.swap(smooth, core::sync::atomic::Ordering::Relaxed) != smooth;
    if turned {
        let f = ON_SMOOTH.load(core::sync::atomic::Ordering::Relaxed);
        if !f.is_null() {
            // Safe: only `on_smooth` stores here, and it takes a `fn(u64)`.
            let f = unsafe { core::mem::transmute::<*mut (), fn(u64)>(f) };
            f(smooth);
        }
    }
    let (font, kind) = (a1 >> 8 & 1 != 0, a1 as u8);
    if contrast::mode() == a0 as u8 && colours::kind() == kind && readable_font() == font {
        return turned;
    }
    contrast::set(a0 as u8);
    colours::set(kind);
    set_readable_font(font);
    true
}

/// Whether `Screen::text` draws in "Neo System", the heavy 8x16 font of
/// the First Desk look (step 1012), instead of the everyday one.
static SYSTEM_FONT: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Choose "Neo System" (true) or the everyday 8x16 font (false) for this
/// program's text.
pub fn set_system_font(on: bool) {
    SYSTEM_FONT.store(on, core::sync::atomic::Ordering::Relaxed);
}

/// Whether "Neo System" is the font now.
pub fn system_font() -> bool {
    SYSTEM_FONT.load(core::sync::atomic::Ordering::Relaxed)
}

/// The modifier keys held with the last key the window got
/// (`neo_keys::SHIFT`, `CTRL`, `ALT`, `NEO` bits).
static MODIFIERS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Shift, Ctrl, Alt and Neo as they were for the last `Event::Key` or
/// turn of the wheel.
pub fn modifiers() -> u64 {
    MODIFIERS.load(core::sync::atomic::Ordering::Relaxed)
}

/// What a window's program hears about.
pub enum Event {
    /// A click at x, y inside the window, with the buttons just pressed.
    Click {
        x: i32,
        y: i32,
        buttons: u64,
    },
    /// A key typed while the window has the focus.
    Key(u8),
    /// The display service is stopping.
    Quit,
    /// The mouse wheel over the window: steps, positive away from the user.
    Wheel(i64),
    /// The wheel as lines (smooth scrolling, E20): the desk sends a line
    /// or a few a frame, positive up.
    WheelLines(i64),
    /// The window's inside got a new size (step 139): width, height.
    Resize(i32, i32),
    /// The left button let go after a press in the window; only for a
    /// window that asked with `want_release` (617).
    Release {
        x: i32,
        y: i32,
    },
    /// The pointer moved over the window with no button held, or left it
    /// (-1, -1); only for a window that asked with `want_moves` (1681).
    Move {
        x: i32,
        y: i32,
    },
    /// The colour picked with `pick_colour`.
    Colour(u32),
    /// While the window holds the mouse (`hold`, step 1632): how it moved
    /// and the buttons held; a key's code (neo-keys) and whether it is
    /// down; the hold is over (Win, another window, `hold(false)`).
    Mouse {
        dx: i32,
        dy: i32,
        buttons: u64,
    },
    Held {
        code: u16,
        down: bool,
    },
    HoldEnded,
    /// The desk's contrast changed (step 1500): draw again.
    Look,
}

/// Windows this program asked for since it started (Neo DOS: did a
/// command open its own window?).
static OPENED: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// How many windows this program has asked for.
pub fn windows_opened() -> usize {
    OPENED.load(core::sync::atomic::Ordering::Relaxed)
}

/// A window of this program's own, opened through the display service.
pub struct Window {
    pub canvas: Canvas,
    display: core::cell::Cell<Handle>,
    events: Handle,
    /// To open it again when the desk was started again (round 101): the
    /// pixels' handle, the title, the size shown and the largest one.
    shared: Handle,
    title: u64,
    size: core::cell::Cell<(i32, i32)>,
    max: (i32, i32),
    /// `WINDOW_SECOND` for a card beside the program's window, else 0.
    second: u64,
    releases: core::cell::Cell<bool>,
    /// A room in a frame (step 1739): where it stands in the frame's
    /// window, and whether it still has to hear how large it is.
    room: Option<&'static Around>,
    place: core::cell::Cell<(i32, i32)>,
    size_due: core::cell::Cell<bool>,
    /// It follows its size; a fixed room stands in the middle.
    follows: bool,
}

/// A frame around every window the program opens (step 1739, a part of
/// 1753): rooms of one window instead of windows of their own. The room's
/// window draws in `inside`; what happens around it goes to `event`, which
/// gives back what the room should get (places still the frame's).
pub struct Around {
    pub win: Window,
    pub inside: Cell<Rect>,
    pub event: fn(Event) -> Option<Event>,
    /// Gets a turn when nothing waits.
    pub idle: fn(),
}

static AROUND: core::sync::atomic::AtomicPtr<Around> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());

/// From now on the program's windows are rooms of `a`, or windows again.
pub fn set_around(a: Option<&'static Around>) {
    let p = a.map_or(core::ptr::null_mut(), |a| a as *const Around as *mut Around);
    AROUND.store(p, core::sync::atomic::Ordering::Relaxed);
}

/// What runs when a window has no event waiting (a lesson's card).
static IDLE: core::sync::atomic::AtomicPtr<()> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());

/// Sets a function that gets a turn whenever a window of this program is
/// asked for events and has none (step 1434), or none again.
pub fn set_idle(f: Option<fn()>) {
    let p = f.map_or(core::ptr::null_mut(), |f| f as *mut ());
    IDLE.store(p, core::sync::atomic::Ordering::Relaxed);
}

/// What runs when the desk was started again (Neo DOS: its settings).
static DESK_BACK: core::sync::atomic::AtomicPtr<()> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());

/// Sets a function that runs after a window of this program went back on a
/// desk that was started again (round 101).
pub fn on_desk_back(f: fn()) {
    DESK_BACK.store(f as *mut (), core::sync::atomic::Ordering::Relaxed);
}

impl Window {
    /// Opens a `w` x `h` window titled `title` (up to 8 bytes are shown).
    /// The program must be allowed to look ports up.
    pub fn open(title: &str, w: i32, h: i32) -> Result<Window, Error> {
        Window::open_sized(title, w, h, w, h)
    }

    /// Opens a card: a second, small window beside the program's own.
    pub fn open_second(title: &str, w: i32, h: i32) -> Result<Window, Error> {
        Window::open_as(title, (w, h), (w, h), neo_rt::WINDOW_SECOND)
    }

    /// Opens a window that shows `w` x `h` at first but can follow its
    /// size up to `max_w` x `max_h` (step 139): the canvas is that large,
    /// and after `Event::Resize` the program draws again and calls
    /// `drawn_at` with the size it drew.
    pub fn open_sized(title: &str, w: i32, h: i32, max_w: i32, max_h: i32) -> Result<Window, Error> {
        Window::open_as(title, (w, h), (max_w, max_h), 0)
    }

    fn open_as(title: &str, (w, h): (i32, i32), (max_w, max_h): (i32, i32), second: u64) -> Result<Window, Error> {
        // Safe: only `set_around` stores here, and it takes a `&'static`.
        let around = unsafe { AROUND.load(core::sync::atomic::Ordering::Relaxed).as_ref() };
        if let Some(a) = around.filter(|_| second == 0) {
            return Ok(Window::room(a, (w, h), (max_w, max_h)));
        }
        OPENED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        let display = neo_rt::find_port("display")?;
        let (max_w, max_h) = (max_w.max(w), max_h.max(h));
        let pages = ((max_w * max_h * 4) as u64).div_ceil(4096);
        let shared = neo_rt::share(pages)?;
        let px = neo_rt::map_device(shared)? as *mut u32;
        // The block holds max_w x max_h pixels and stays mapped for the program's life.
        let canvas = unsafe { Canvas::new(px, max_w, max_h) };
        let mut t = [0u8; 8];
        let n = title.len().min(8);
        t[..n].copy_from_slice(&title.as_bytes()[..n]);
        let events = neo_rt::new_port(16)?;
        let win = Window {
            canvas,
            display: core::cell::Cell::new(display),
            events,
            shared,
            title: u64::from_le_bytes(t),
            size: core::cell::Cell::new((w, h)),
            max: (max_w, max_h),
            second,
            releases: core::cell::Cell::new(false),
            room: None,
            place: core::cell::Cell::new((0, 0)),
            size_due: core::cell::Cell::new(false),
            follows: (max_w, max_h) != (w, h),
        };
        win.show_at_desk()?;
        // The desk answers with its contrast first, so the first picture is
        // already in it (step 1500); a desk that says nothing is not waited
        // for long.
        for _ in 0..12 {
            match neo_rt::try_recv(win.events)? {
                Some(m) if m.tag == neo_rt::EVENT_LOOK => {
                    take_look(m.a0, m.a1);
                    break;
                }
                // The desk has no room for it, or it is too large.
                Some(m) if m.tag == neo_rt::EVENT_QUIT => return Err(Error::Denied),
                Some(_) => {}
                None => neo_rt::sleep(1),
            }
        }
        Ok(win)
    }

    /// A room: as large as it asks for and in the middle of what is free,
    /// or all of it when it can follow its size.
    fn room(a: &'static Around, (w, h): (i32, i32), (max_w, max_h): (i32, i32)) -> Window {
        let sized = (max_w, max_h) != (w, h);
        let (x, y, iw, ih) = a.inside.get();
        let most = if sized { (a.win.canvas.w - x, a.win.canvas.h - y) } else { (w, h) };
        let win = Window {
            canvas: a.win.canvas.part((x, y, most.0, most.1)),
            display: core::cell::Cell::new(a.win.display.get()),
            events: a.win.events,
            shared: a.win.shared,
            title: a.win.title,
            size: core::cell::Cell::new(if sized { (iw, ih) } else { (w, h) }),
            max: most,
            second: 0,
            releases: core::cell::Cell::new(false),
            room: Some(a),
            place: core::cell::Cell::new((x, y)),
            size_due: core::cell::Cell::new(sized),
            follows: sized,
        };
        win.settle_in(a);
        win
    }

    /// Puts a room where its frame has it now.
    fn settle_in(&self, a: &Around) {
        let (x, y, iw, ih) = a.inside.get();
        let at =
            if !self.follows { (x + (iw - self.max.0).max(0) / 2, y + (ih - self.max.1).max(0) / 2) } else { (x, y) };
        self.place.set(at);
        self.canvas.px.set(a.win.canvas.part((at.0, at.1, 1, 1)).px.get());
        if self.follows {
            self.size.set((iw, ih));
        }
        self.canvas.whole.set((iw.min(self.canvas.w), ih.min(self.canvas.h)));
        self.canvas.clear_clip();
    }

    /// An event of the frame's window, as the room has it.
    fn for_room(&self, a: &Around, e: Event) -> Option<Event> {
        let e = (a.event)(e)?;
        let (x0, y0) = self.place.get();
        Some(match e {
            Event::Click { x, y, buttons } => {
                let (x, y) = (x - x0, y - y0);
                if x < 0 || y < 0 || x >= self.canvas.w || y >= self.canvas.h {
                    return None;
                }
                Event::Click { x, y, buttons }
            }
            Event::Release { x, y } if self.releases.get() => Event::Release { x: x - x0, y: y - y0 },
            Event::Release { .. } => return None,
            Event::Move { x, y } => Event::Move { x: x - x0, y: y - y0 },
            Event::Resize(..) => {
                self.settle_in(a);
                if !self.follows {
                    Event::Look
                } else {
                    let (_, _, w, h) = a.inside.get();
                    Event::Resize(w, h)
                }
            }
            // The frame may have moved its room (a narrower rail).
            Event::Look => {
                let was = (self.place.get(), self.size.get());
                self.settle_in(a);
                if self.follows && was != (self.place.get(), self.size.get()) {
                    let (w, h) = self.size.get();
                    Event::Resize(w, h)
                } else {
                    Event::Look
                }
            }
            e => e,
        })
    }

    /// How large the window is now.
    pub fn size(&self) -> (i32, i32) {
        self.size.get()
    }

    /// Tells the desk about the window: its title, where its events go, its
    /// pixels.
    fn show_at_desk(&self) -> Result<(), Error> {
        let (display, (w, h), (max_w, max_h)) = (self.display.get(), self.size.get(), self.max);
        neo_rt::send(display, neo_rt::WINDOW_TITLE | self.second, self.title, 0)?;
        neo_rt::send_handle(display, neo_rt::WINDOW_EVENTS | self.second, 0, self.events)?;
        let block = if (max_w, max_h) == (w, h) { 0 } else { (max_w as u64) << 48 | (max_h as u64) << 32 };
        neo_rt::send_handle(
            display,
            neo_rt::WINDOW_OPEN | self.second,
            block | (w as u64) << 16 | h as u64,
            self.shared,
        )?;
        Ok(())
    }

    /// The desk ended and was started again (round 101): the window goes
    /// back on it, the program notices only that it should draw.
    fn back_on_desk(&self) -> Result<(), Error> {
        let old = self.display.replace(neo_rt::find_port("display")?);
        let _ = neo_rt::close(old);
        self.show_at_desk()?;
        self.drawn()?;
        let f = DESK_BACK.load(core::sync::atomic::Ordering::Relaxed);
        if self.second == 0 && !f.is_null() {
            // Safe: only `on_desk_back` stores here, and it takes a `fn()`.
            unsafe { core::mem::transmute::<*mut (), fn()>(f)() };
        }
        Ok(())
    }

    /// Asks the display service to show what was drawn.
    pub fn drawn(&self) -> Result<(), Error> {
        if let Some(a) = self.room {
            return a.win.drawn();
        }
        neo_rt::send(self.display.get(), neo_rt::WINDOW_DRAWN | self.second, 0, 0)
    }

    /// Shows what was drawn, now `w` x `h` (after `Event::Resize`).
    pub fn drawn_at(&self, w: i32, h: i32) -> Result<(), Error> {
        self.size.set((w.max(1), h.max(1)));
        if let Some(a) = self.room {
            return a.win.drawn();
        }
        neo_rt::send(
            self.display.get(),
            neo_rt::WINDOW_DRAWN | self.second,
            (w.max(1) as u64) << 16 | h.max(1) as u64,
            0,
        )
    }

    /// The next event, if one is waiting.
    pub fn poll(&self) -> Result<Option<Event>, Error> {
        if let Some(a) = self.room {
            if self.size_due.replace(false) {
                let (_, _, w, h) = a.inside.get();
                return Ok(Some(Event::Resize(w, h)));
            }
            while let Some(e) = a.win.poll()? {
                if let Some(e) = self.for_room(a, e) {
                    return Ok(Some(e));
                }
            }
            (a.idle)();
            return Ok(None);
        }
        loop {
            let Some(m) = neo_rt::try_recv(self.events)? else {
                let idle = IDLE.load(core::sync::atomic::Ordering::Relaxed);
                if self.second == 0 && !idle.is_null() {
                    // Safe: only `set_idle` stores here, and it takes a `fn()`.
                    unsafe { core::mem::transmute::<*mut (), fn()>(idle)() };
                }
                return Ok(None);
            };
            return Ok(Some(match m.tag {
                neo_rt::EVENT_CLICK => {
                    Event::Click { x: (m.a0 >> 16) as i32, y: (m.a0 & 0xFFFF) as i32, buttons: m.a1 }
                }
                neo_rt::EVENT_KEY => {
                    MODIFIERS.store(m.a1, core::sync::atomic::Ordering::Relaxed);
                    // Alt with a digit or W is for a program with rooms (step
                    // 1739); another would write the digit.
                    let rooms = !AROUND.load(core::sync::atomic::Ordering::Relaxed).is_null();
                    if m.a1 & 7 == 4 && matches!(m.a0 as u8, b'1'..=b'9' | 0x17) && !rooms {
                        continue;
                    }
                    Event::Key(m.a0 as u8)
                }
                neo_rt::EVENT_QUIT => Event::Quit,
                neo_rt::EVENT_DESK => {
                    self.back_on_desk()?;
                    Event::Look
                }
                neo_rt::EVENT_RELEASE if self.releases.get() => {
                    Event::Release { x: (m.a0 >> 16) as i32 - 0x4000, y: (m.a0 & 0xFFFF) as i32 - 0x4000 }
                }
                neo_rt::EVENT_MOVE => {
                    Event::Move { x: (m.a0 >> 16) as i32 - 0x4000, y: (m.a0 & 0xFFFF) as i32 - 0x4000 }
                }
                neo_rt::EVENT_COLOUR => Event::Colour(m.a0 as u32),
                neo_rt::EVENT_MOUSE if m.a1 & neo_rt::HOLD_ENDED != 0 => Event::HoldEnded,
                neo_rt::EVENT_MOUSE => {
                    Event::Mouse { dx: m.a0 as u32 as i32, dy: (m.a0 >> 32) as u32 as i32, buttons: m.a1 & 7 }
                }
                neo_rt::EVENT_HELD => Event::Held { code: m.a0 as u16, down: m.a1 != 0 },
                neo_rt::EVENT_LOOK => {
                    if !take_look(m.a0, m.a1) {
                        continue;
                    }
                    Event::Look
                }
                neo_rt::EVENT_WHEEL => {
                    MODIFIERS.store(m.a1 >> 8, core::sync::atomic::Ordering::Relaxed);
                    if m.a1 & 0xFF == neo_rt::WHEEL_IN_LINES {
                        Event::WheelLines(m.a0 as i64)
                    } else {
                        Event::Wheel(m.a0 as i64)
                    }
                }
                neo_rt::EVENT_RESIZE => Event::Resize((m.a0 >> 16) as i32 & 0xFFFF, m.a0 as i32 & 0xFFFF),
                _ => continue,
            }));
        }
    }

    /// From now on the window also hears when the left button is let go.
    pub fn want_release(&self) {
        self.releases.set(true);
    }

    /// The window holds the mouse and hears keys go down and up (`true`,
    /// while it is in focus), or gives the pointer back (step 1632).
    pub fn hold(&self, on: bool) -> Result<(), Error> {
        neo_rt::send(self.display.get(), neo_rt::WINDOW_HOLD | self.second, on as u64, 0)
    }

    /// From now on (`true`) the window hears where the pointer goes over it
    /// (`Event::Move`), or not any more (step 1681).
    pub fn want_moves(&self, on: bool) -> Result<(), Error> {
        neo_rt::send(self.display.get(), neo_rt::WINDOW_MOVES | self.second, on as u64, 0)
    }

    /// The window takes the whole screen, or is a window again (step 1665);
    /// `Event::Resize` says how large it is now.
    pub fn full(&self, on: bool) -> Result<(), Error> {
        neo_rt::send(self.display.get(), neo_rt::WINDOW_FULL | self.second, on as u64, 0)
    }

    /// The next click anywhere on the desk gives its colour
    /// (`Event::Colour`) and does nothing else.
    pub fn pick_colour(&self) -> Result<(), Error> {
        neo_rt::send(self.display.get(), neo_rt::WINDOW_PICK | self.second, 0, 0)
    }

    /// Takes the window off the screen.
    pub fn close(&self) -> Result<(), Error> {
        if self.room.is_some() {
            return Ok(());
        }
        neo_rt::send(self.display.get(), neo_rt::WINDOW_CLOSE | self.second, 0, 0)
    }
}
