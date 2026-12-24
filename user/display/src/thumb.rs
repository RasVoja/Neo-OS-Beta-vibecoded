//! Step 1236, first part: after Win+Shift+P (or View › Screen picture ›
//! Take a picture now) a small picture of the screen stays in the corner
//! for six seconds with *To stick* and *Send to…*; left alone, the picture
//! simply stays where GRAB TO put it. *Mark* (crop, arrow, box, blur, text)
//! comes with the Neo Kit window (617 to 619).
//!
//! End user: the picture is there to see, one click puts it on the stick.
//! Power user: `GRAB TO`, `SENDTO`, the file's name in the corner.
//!
//! Inspired by: the screenshot thumbnail (Apple, macOS Mojave, 2018) and
//! Snip and Sketch (Microsoft, Windows 10, 2018).

use super::{lang, pal, Rect, Screen};
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};

pub const TW: i32 = 192;
pub const TH: i32 = 108;
const SHOW_FOR: i32 = 6_000;

static SHOW_MS: AtomicI32 = AtomicI32::new(0);
static WANT: AtomicBool = AtomicBool::new(false);
static mut PIXELS: [u32; (TW * TH) as usize] = [0; (TW * TH) as usize];
static mut PATH: [u8; 40] = [0; 40];
static mut PATH_LEN: usize = 0;

/// A picture was taken: `to` 0 TEMP:, 1 DH0:, 2 USB0:; `n` its number.
pub fn start(to: u64, n: u64) {
    let place: &[u8] = match to {
        2 => b"USB0:t/grab-",
        1 => b"DH0:t/grab-",
        _ => b"TEMP:grab-",
    };
    let digits = [b'0' + (n / 100 % 10) as u8, b'0' + (n / 10 % 10) as u8, b'0' + (n % 10) as u8];
    // Only the display's one thread uses these.
    unsafe {
        let p = &mut *core::ptr::addr_of_mut!(PATH);
        let mut k = 0;
        for b in place.iter().chain(digits.iter()).chain(b".bmp".iter()) {
            p[k] = *b;
            k += 1;
        }
        PATH_LEN = k;
    }
    WANT.store(true, Ordering::Relaxed);
    SHOW_MS.store(SHOW_FOR, Ordering::Relaxed);
}

pub fn path() -> &'static str {
    unsafe {
        let p = &*core::ptr::addr_of!(PATH);
        core::str::from_utf8(&p[..PATH_LEN]).unwrap_or("")
    }
}

pub fn showing() -> bool {
    SHOW_MS.load(Ordering::Relaxed) > 0
}

pub fn hide() {
    SHOW_MS.store(0, Ordering::Relaxed);
}

/// Time passes; true when the corner must be drawn again (it went away).
pub fn tick(ms: i32) -> bool {
    let left = SHOW_MS.load(Ordering::Relaxed);
    if left <= 0 {
        return false;
    }
    SHOW_MS.store(left - ms, Ordering::Relaxed);
    left - ms <= 0
}

/// Takes the small picture from the screen as it is now (before the
/// corner itself is drawn), once per picture.
pub fn capture(s: &Screen, w: i32, h: i32) {
    if !WANT.swap(false, Ordering::Relaxed) {
        return;
    }
    let px = unsafe { &mut *core::ptr::addr_of_mut!(PIXELS) };
    for y in 0..TH {
        for x in 0..TW {
            px[(y * TW + x) as usize] = s.get(x * w / TW, y * h / TH);
        }
    }
}

/// Where the corner is: on the right, above Dijana's bubble.
pub fn at(desk_w: i32, desk_h: i32) -> Rect {
    (desk_w - TW - 28, desk_h - 41 - TH - 44 - 84, TW + 16, TH + 44)
}

/// The two buttons, relative to the screen: 0 To stick, 1 Send to.
pub fn button_at(desk_w: i32, desk_h: i32, k: usize) -> Rect {
    let (x, y, w, h) = at(desk_w, desk_h);
    let bw = (w - 24) / 2;
    (x + 8 + k as i32 * (bw + 8), y + h - 28, bw, 20)
}

pub fn draw(s: &Screen, desk_w: i32, desk_h: i32) {
    if !showing() {
        return;
    }
    let (x, y, w, h) = at(desk_w, desk_h);
    s.rect(x + 3, y + 3, w, h, super::mix(pal().wall_bottom, 0, 1, 2));
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    let px = unsafe { &*core::ptr::addr_of!(PIXELS) };
    for ty in 0..TH {
        for tx in 0..TW {
            s.put(x + 8 + tx, y + 8 + ty, px[(ty * TW + tx) as usize]);
        }
    }
    s.frame(x + 7, y + 7, TW + 2, TH + 2, pal().line);
    for (k, words) in [("Na stik", "To stick"), ("Pošalji…", "Send to…")].iter().enumerate() {
        let (bx, by, bw, bh) = button_at(desk_w, desk_h, k);
        s.rect(bx, by, bw, bh, pal().window);
        s.frame(bx, by, bw, bh, pal().line);
        let t = lang::pick_one(words.0, words.1);
        let tw = t.as_str().chars().count() as i32 * 8;
        s.text(bx + (bw - tw) / 2, by + 2, t.as_str(), 1, pal().ink);
    }
}

/// A click: Some(0 or 1) on a button, Some(2) elsewhere in the corner.
pub fn click(desk_w: i32, desk_h: i32, (px, py): (i32, i32)) -> Option<usize> {
    if !showing() {
        return None;
    }
    let inside = |(x, y, w, h): Rect| (x..x + w).contains(&px) && (y..y + h).contains(&py);
    if inside(button_at(desk_w, desk_h, 0)) {
        return Some(0);
    }
    if inside(button_at(desk_w, desk_h, 1)) {
        return Some(1);
    }
    inside(at(desk_w, desk_h)).then_some(2)
}
