//! Round 11 (24 December 2026): screen savers for every look (step 283),
//! the Dot look's light strip on the Bar (step 574), trust colours on the
//! title bars (step 359) and the Gramophone's Concert mode (step 313).
//!
//! The savers: Stars (a field flying towards you), Boing (the checkered
//! ball bouncing on a grid floor) and Clock (big digits that wander so no
//! picture burns in). They start after the minutes set with
//! `SAVER <minutes>`, end on the first move or key. Ја волим Србију keeps
//! its own Kolo. All our own drawings.
//!
//! Inspired by: Amiga Blanker commodities (1990s), the Boing Ball demo
//! (Amiga, 1984), After Dark's idea of a saver for everyone (1989), the
//! Nothing Phone's Glyph lights (2022), Qubes OS window colours (2012),
//! the 3DO CD player's light show (1993).

use super::{pal, sin1000, Screen};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};

/// Which saver: 0 none, 1 Stars, 2 Boing, 3 Clock, 4 Glance (step 1310).
pub static KIND: AtomicU64 = AtomicU64::new(0);
/// Rest before it starts, in milliseconds (10 minutes until set).
pub static AFTER_MS: AtomicI32 = AtomicI32::new(10 * 60 * 1000);
static IDLE_MS: AtomicI32 = AtomicI32::new(0);
static RUN_MS: AtomicI32 = AtomicI32::new(0);
/// `SAVER TEST`: show it now, until the next move.
static TEST: AtomicBool = AtomicBool::new(false);
/// The notifications seen by the last move or key (the glance screen
/// shows how many came after).
static SEEN: AtomicU64 = AtomicU64::new(0);

pub const STARS: u64 = 1;
pub const BOING: u64 = 2;
pub const CLOCK: u64 = 3;
pub const GLANCE: u64 = 4;

/// The saver has just started (once per start; the blank event).
static STARTED: AtomicBool = AtomicBool::new(false);
pub fn started() -> bool {
    STARTED.swap(false, Ordering::Relaxed)
}

pub fn showing() -> bool {
    let kind = KIND.load(Ordering::Relaxed);
    if kind == 0 || super::srbija::kolo_showing() {
        return false;
    }
    TEST.load(Ordering::Relaxed) || IDLE_MS.load(Ordering::Relaxed) >= AFTER_MS.load(Ordering::Relaxed)
}

pub fn test() {
    TEST.store(true, Ordering::Relaxed);
    RUN_MS.store(0, Ordering::Relaxed);
}

/// A move or a key: true when a saver was on (the desk is drawn again).
pub fn activity() -> bool {
    // `SAVER TEST` itself makes Neo DOS write a line: the first second of
    // a test does not end it.
    if TEST.load(Ordering::Relaxed) && RUN_MS.load(Ordering::Relaxed) < 1000 {
        return false;
    }
    let was = showing();
    SEEN.store(super::notes::count(), Ordering::Relaxed);
    IDLE_MS.store(0, Ordering::Relaxed);
    RUN_MS.store(0, Ordering::Relaxed);
    TEST.store(false, Ordering::Relaxed);
    was
}

/// Time passes; true when the saver needs a new picture (every 50 ms).
pub fn tick(ms: i32) -> bool {
    let idle = IDLE_MS.load(Ordering::Relaxed);
    IDLE_MS.store(idle.saturating_add(ms), Ordering::Relaxed);
    if !showing() {
        return false;
    }
    let before = RUN_MS.fetch_add(ms, Ordering::Relaxed);
    if before == 0 {
        STARTED.store(true, Ordering::Relaxed);
    }
    before / 50 != (before + ms) / 50
}

pub fn draw(s: &Screen, w: i32, h: i32, (hh, mm): (i32, i32)) {
    if !showing() {
        return;
    }
    let t = RUN_MS.load(Ordering::Relaxed);
    match KIND.load(Ordering::Relaxed) {
        STARS => stars(s, w, h, t),
        BOING => boing(s, w, h, t),
        CLOCK => clock(s, w, h, t, hh, mm),
        // The glance screen keeps quiet: no line at the bottom.
        GLANCE => return glance(s, w, h, t, hh, mm),
        _ => {}
    }
    let note = "Pomeri miš ili kucni taster · Move the mouse or press a key";
    s.text(w / 2 - note.chars().count() as i32 * 4, h - 24, note, 1, 0x707070);
}

/// A star field: each star has a fixed direction and comes closer.
fn stars(s: &Screen, w: i32, h: i32, t: i32) {
    s.rect(0, 0, w, h, 0x000008);
    let (cx, cy) = (w / 2, h / 2);
    for k in 0..160i32 {
        let a = (k * 137) % 360;
        // Distance grows with time, each star starting at its own point.
        let d = ((t / 8 + k * 97) % 1000) as i64;
        let r = (d * d / 1000) as i32 * (w / 2) / 1000;
        let x = cx + r * sin1000(a) / 1000;
        let y = cy + r * sin1000(a + 90) / 1000;
        let b = (d * 255 / 1000) as u32;
        let c = b << 16 | b << 8 | b;
        let size = 1 + (d / 400) as i32;
        s.rect(x, y, size, size, c);
    }
}

/// The checkered ball bouncing over a purple grid, its stripes turning.
fn boing(s: &Screen, w: i32, h: i32, t: i32) {
    s.rect(0, 0, w, h, 0xA8A8A8);
    let floor = h * 3 / 4;
    for x in (0..w).step_by(32) {
        s.rect(x, 0, 1, floor, 0x9020A0);
    }
    for y in (0..floor).step_by(32) {
        s.rect(0, y, w, 1, 0x9020A0);
    }
    let r = h / 7;
    // Across and back, and up and down on a bounce curve.
    let span = (w - 2 * r).max(1);
    let p = (t / 6) % (2 * span);
    let x = r + if p < span { p } else { 2 * span - p };
    let phase = (t / 4) % 180;
    let y = floor - r - (floor - 2 * r - 8) * sin1000(phase) / 1000;
    // The floor in perspective, and the ball's flat shadow on it.
    for k in 0..=16 {
        let fx = k * w / 16;
        s.line(fx, floor, w / 2 + (fx - w / 2) * 2, h, 1, 0x9020A0);
    }
    for k in 1..5 {
        s.rect(0, floor + k * k * (h - floor) / 25, w, 1, 0x9020A0);
    }
    let shadow = r * (floor - y) / floor.max(1) / 2;
    for dy in -(r / 5)..=(r / 5) {
        let half = (r - shadow) * (1000 - (dy * dy * 1000 / ((r / 5).max(1) * (r / 5).max(1)))) / 1000;
        s.rect(x + r / 4 - half, floor + r / 5 + dy, 2 * half.max(0), 1, 0x787878);
    }
    let turn = t / 30;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy > r * r {
                continue;
            }
            let band = ((dx + turn) * 8 / r).rem_euclid(2) ^ ((dy * 8 / r) + 8).rem_euclid(2);
            s.put(x + dx, y + dy, if band == 0 { pal().accent } else { 0xF8F8F8 });
        }
    }
}

/// Big digits that drift slowly around the screen.
fn clock(s: &Screen, w: i32, h: i32, t: i32, hh: i32, mm: i32) {
    s.rect(0, 0, w, h, 0x000000);
    let text = [b'0' + (hh / 10) as u8, b'0' + (hh % 10) as u8, b':', b'0' + (mm / 10) as u8, b'0' + (mm % 10) as u8];
    let text = core::str::from_utf8(&text).unwrap_or("--:--");
    let scale = (w / 160).max(3);
    let tw = 5 * 8 * scale;
    let th = 16 * scale;
    let x = (t / 40) % (2 * (w - tw).max(1));
    let y = (t / 55) % (2 * (h - th - 40).max(1));
    let x = if x > w - tw { 2 * (w - tw) - x } else { x };
    let y = if y > h - th - 40 { 2 * (h - th - 40) - y } else { y };
    s.text(x, y, text, scale, pal().accent);
}

/// Step 1310, the glance screen: dark, with the time, the date and the
/// waiting notes in dim grey, moved a few pixels every minute so an OLED
/// screen keeps no picture.
/// Inspired by: Glance screen (Nokia Lumia, 2013), Always On Display
/// (Samsung, 2016).
fn glance(s: &Screen, w: i32, h: i32, t: i32, hh: i32, mm: i32) {
    s.rect(0, 0, w, h, 0x000000);
    let text = [b'0' + (hh / 10) as u8, b'0' + (hh % 10) as u8, b':', b'0' + (mm / 10) as u8, b'0' + (mm % 10) as u8];
    let text = core::str::from_utf8(&text).unwrap_or("--:--");
    let scale = (w / 200).max(3);
    let step = t / 60_000;
    let (dx, dy) = ((step % 7 - 3) * 6, (step / 7 % 5 - 2) * 6);
    let (cx, cy) = (w / 2 + dx, h / 3 + dy);
    s.text(cx - 5 * 4 * scale, cy, text, scale, 0x5A5A5A);
    let (sr, en) = super::glance_date();
    let day = super::lang::pick_one(sr, en);
    let day = day.as_str();
    s.text(cx - day.chars().count() as i32 * 4, cy + 16 * scale + 12, day, 1, 0x464646);
    let waiting = super::notes::count().saturating_sub(SEEN.load(Ordering::Relaxed));
    if waiting > 0 {
        let mut b = super::lang::Txt::new();
        let word = super::lang::pick_one("Novih obaveštenja:", "New notifications:");
        let _ = core::fmt::Write::write_fmt(&mut b, format_args!("{} {}", word.as_str(), waiting));
        s.text(cx - b.as_str().chars().count() as i32 * 4, cy + 16 * scale + 34, b.as_str(), 1, 0x3C3C3C);
    }
}

// ------------------------------------------------- the Dot light strip

/// The light strip on the Bar (step 574): `GLYPH ON` lights a thin line of
/// dots along the top of the Bar that pulses when something happens (a
/// note, a sound, a finished job), like the lights on the back of a phone.
pub static STRIP: AtomicBool = AtomicBool::new(false);
/// Milliseconds the strip still glows after an event.
static GLOW_MS: AtomicI32 = AtomicI32::new(0);

pub fn pulse() {
    if STRIP.load(Ordering::Relaxed) {
        GLOW_MS.store(1500, Ordering::Relaxed);
    }
}

/// True when the strip changed and must be drawn again.
pub fn strip_tick(ms: i32) -> bool {
    let g = GLOW_MS.load(Ordering::Relaxed);
    if g <= 0 {
        return false;
    }
    GLOW_MS.store((g - ms).max(0), Ordering::Relaxed);
    true
}

/// The dots across the Bar's top edge at `y`.
pub fn strip(s: &Screen, w: i32, y: i32) {
    if !STRIP.load(Ordering::Relaxed) {
        return;
    }
    let g = GLOW_MS.load(Ordering::Relaxed);
    let base = pal().line;
    for x in (6..w - 6).step_by(6) {
        let lit = g > 0 && ((x / 6 + g / 60) % 5 != 0);
        s.rect(x, y, 3, 2, if lit { pal().accent } else { base });
    }
}

// ------------------------------------------------------ trust colours

/// Trust colours (step 359): a stripe on the left of every title bar
/// that tells whose the window is: blue for the system, green for your
/// own programs, orange for the Linux box and programs from outside.
pub static TRUST: AtomicBool = AtomicBool::new(false);

pub fn trust_colour(kind: u8) -> u32 {
    match kind {
        0 => 0x2A6AD8,
        1 => 0x2AA84A,
        _ => 0xE08A1E,
    }
}

// ------------------------------------------------------ Concert mode

/// The Gramophone's Concert mode (step 313): while music plays the whole
/// screen becomes a light show in the look's colours; any move ends it.
pub static CONCERT: AtomicBool = AtomicBool::new(false);

pub fn concert_showing() -> bool {
    CONCERT.load(Ordering::Relaxed) && super::anim::music()
}

pub fn concert(s: &Screen, w: i32, h: i32) {
    if !concert_showing() {
        return;
    }
    let t = RUN_MS.load(Ordering::Relaxed) + IDLE_MS.load(Ordering::Relaxed);
    s.rect(0, 0, w, h, 0x05050A);
    let accent = pal().accent;
    let (cx, cy) = (w / 2, h / 2);
    // Rays from the middle that turn, and rings that pulse.
    for k in 0..24 {
        let a = t / 20 + k * 15;
        let r = h / 3 + (sin1000(t / 5 + k * 40) * h / 10) / 1000;
        let x = cx + r * sin1000(a) / 1000;
        let y = cy + r * sin1000(a + 90) / 1000;
        s.line(cx, cy, x, y, 2, if k % 2 == 0 { accent } else { pal().amber });
    }
    for k in 1..5 {
        let r = (k * h / 10 + (t / 10) % (h / 10)).min(h / 2);
        for a in (0..360).step_by(6) {
            s.put(cx + r * sin1000(a) / 1000, cy + r * sin1000(a + 90) / 1000, 0xFFFFFF);
        }
    }
    let note = "Koncert · Concert";
    s.text(cx - note.chars().count() as i32 * 8, 24, note, 2, 0xFFFFFF);
}

/// Concert mode ends on a move (until the next song).
pub fn concert_activity() -> bool {
    let was = concert_showing();
    if was {
        CONCERT.store(false, Ordering::Relaxed);
    }
    was
}

/// The time the Concert needs drawing (with the saver clock).
pub fn concert_tick(ms: i32) -> bool {
    if !concert_showing() {
        return false;
    }
    let before = RUN_MS.fetch_add(ms, Ordering::Relaxed);
    before / 50 != (before + ms) / 50
}
