//! Neo awards on the desk (step 1379, docs/ACHIEVEMENTS.md): the quiet
//! card of a new award, and Dijana saying its line.
//!
//! The card is the award's own icon (its tier the frame), its name and
//! its short line, in the top right corner under the notifications, for
//! four seconds; a click on it and Dijana says the line (again with each
//! click). Neo DOS decides whether a card shows at all (the switch
//! *Off / Quiet / Full*, at most one an hour in Quiet, none in Focus or
//! *Do not disturb*), so the desk only draws what it is told (desk tag
//! TROPHY). The Prefs › User and profiles hub shows the switch.
//!
//! Inspired by: the achievement pop-up of the Xbox 360 (Microsoft, 2005),
//! kept small and silent; Ringhio notifications (AmigaOS 4.1, 2008).

use core::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use neo_trophy::{Award, DAY_ONE};

/// The switch as Neo DOS last told it: 0 off, 1 quiet, 2 full.
pub static MODE: AtomicU64 = AtomicU64::new(1);
/// The award on the card: its place in DAY_ONE + 1, or 0.
static CARD: AtomicU64 = AtomicU64::new(0);
static CARD_MS: AtomicI32 = AtomicI32::new(0);

pub fn card() -> Option<&'static Award> {
    match CARD.load(Ordering::Relaxed) {
        0 => None,
        k if CARD_MS.load(Ordering::Relaxed) > 0 => DAY_ONE.get(k as usize - 1),
        _ => None,
    }
}

/// The card of DAY_ONE[k], now.
pub fn show(k: u64) -> bool {
    if (k as usize) < DAY_ONE.len() {
        CARD.store(k + 1, Ordering::Relaxed);
        CARD_MS.store(neo_trophy::CARD_MS, Ordering::Relaxed);
        true
    } else {
        false
    }
}

/// Time passes; true when the card just went away (draw again).
pub fn tick(ms: i32) -> bool {
    let left = CARD_MS.load(Ordering::Relaxed);
    if left <= 0 {
        return false;
    }
    CARD_MS.store(left - ms, Ordering::Relaxed);
    left - ms <= 0
}

/// The award's line for Dijana, if `k` is one.
pub fn line(k: u64) -> Option<(&'static str, &'static str)> {
    DAY_ONE.get(k as usize).map(|a| a.line)
}

/// The icons drawn on the desk's screen.
pub struct ScreenPen<'a>(pub &'a neo_gfx::Canvas);
impl neo_trophy::Pen for ScreenPen<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.0.rect(x, y, w, h, c);
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        self.0.disc(cx, cy, r, c);
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: i32, c: u32) {
        self.0.line(x0, y0, x1, y1, t, c);
    }
}
