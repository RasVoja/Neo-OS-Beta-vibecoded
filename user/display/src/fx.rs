//! Eye candy (steps 425 to 428, docs/EYE-CANDY.md): the effect engine,
//! the profiles Off, Calm, Full and Custom, the graphics class, and the
//! timing every animation of the desk goes through.
//!
//! Neo Zen rules (Z1 to Z7 in EYE-CANDY.md) are kept here in numbers:
//! Calm animations last at most 200 ms and Full at most 350 ms (Z1);
//! *reduced motion* makes every movement instant in every profile (Z4);
//! Off is a true off (Z6).
//!
//! Inspired by: KWin effects and Alt+Shift+F12 (KDE 4.0, 2008), MUI
//! settings per program (Amiga, 1993), the Mac OS X timing curves (2001).

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// The profiles, in the order `EFFECTS` and ENVARC: name them.
pub const OFF: u64 = 0;
pub const CALM: u64 = 1;
pub const FULL: u64 = 2;
pub const CUSTOM: u64 = 3;

static PROFILE: AtomicU64 = AtomicU64::new(CALM);
/// The profile before Win+Shift+F12 switched everything off.
static BEFORE_OFF: AtomicU64 = AtomicU64::new(CALM);
static REDUCED: AtomicBool = AtomicBool::new(false);
/// Animation speed in percent: 50 is twice as slow, 200 twice as fast.
static SPEED: AtomicU64 = AtomicU64::new(100);
/// Animations run, and how many were skipped by Off or reduced motion:
/// the kernel's tests read them through the display's exit code.
pub static RUN: AtomicU64 = AtomicU64::new(0);
pub static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// The graphics class (step 427): 0 while the processor draws on the
/// framebuffer the firmware set up, which is every PC until Neo RTG has a
/// driver for its card (steps 333 and on). Classes 1 to 3 come with it.
pub fn class() -> u64 {
    0
}

/// The profile that is drawn: Full is not offered on class 0, where Calm
/// is the top (EYE-CANDY.md section 3).
pub fn profile() -> u64 {
    match PROFILE.load(Ordering::Relaxed) {
        FULL if class() == 0 => CALM,
        p => p,
    }
}

pub fn chosen() -> u64 {
    PROFILE.load(Ordering::Relaxed)
}

pub fn reduced() -> bool {
    REDUCED.load(Ordering::Relaxed)
}

pub fn speed() -> u64 {
    SPEED.load(Ordering::Relaxed)
}

/// A setting from Neo DOS (`EFFECTS`, SETENV effects): the profile in the
/// low 4 bits, reduced motion in bit 4, the speed in percent from bit 8.
pub fn set(word: u64) {
    let p = (word & 0xF).min(CUSTOM);
    PROFILE.store(p, Ordering::Relaxed);
    if p != OFF {
        BEFORE_OFF.store(p, Ordering::Relaxed);
    }
    REDUCED.store(word & 0x10 != 0, Ordering::Relaxed);
    let s = (word >> 8) & 0xFFF;
    SPEED.store(if s == 0 { 100 } else { s.clamp(50, 200) }, Ordering::Relaxed);
}

/// Win+Shift+F12 and View › Effects: everything off, or back to what it
/// was. Returns whether effects are on now.
pub fn toggle() -> bool {
    if PROFILE.load(Ordering::Relaxed) == OFF {
        PROFILE.store(BEFORE_OFF.load(Ordering::Relaxed), Ordering::Relaxed);
        true
    } else {
        BEFORE_OFF.store(PROFILE.load(Ordering::Relaxed), Ordering::Relaxed);
        PROFILE.store(OFF, Ordering::Relaxed);
        false
    }
}

/// How long an animation that is `base` ms at normal speed lasts now:
/// 0 when Off or with reduced motion (it is then instant), never longer
/// than the profile's limit (rule Z1), scaled by the speed.
pub fn duration(base: u32) -> u32 {
    if profile() == OFF || reduced() {
        return 0;
    }
    let limit = if profile() == FULL { 350 } else { 200 };
    (base.min(limit) as u64 * 100 / speed()) as u32
}

/// Ease out (cubic): fast at the start, gentle at the end, so the window
/// you act on answers at once. `t` and the result run from 0 to 1000.
pub fn ease_out(t: i32) -> i32 {
    let u = 1000 - t.clamp(0, 1000);
    // 1 - u^3, with u in thousandths.
    1000 - (u as i64 * u as i64 * u as i64 / 1_000_000) as i32
}

/// One animation's clock: milliseconds gone of its whole length.
#[derive(Clone, Copy)]
pub struct Timeline {
    pub gone: u32,
    pub total: u32,
}

impl Timeline {
    /// A new animation `base` ms long at normal speed; counted for tests.
    pub fn new(base: u32) -> Timeline {
        let total = duration(base);
        if total == 0 {
            SKIPPED.fetch_add(1, Ordering::Relaxed);
        } else {
            RUN.fetch_add(1, Ordering::Relaxed);
        }
        Timeline { gone: 0, total }
    }

    /// How far along, eased, 0 to 1000.
    pub fn at(&self) -> i32 {
        if self.total == 0 {
            return 1000;
        }
        ease_out((self.gone.min(self.total) * 1000 / self.total) as i32)
    }

    /// `ms` later; true when the animation is over.
    pub fn step(&mut self, ms: u32) -> bool {
        self.gone = self.gone.saturating_add(ms);
        self.gone >= self.total
    }

    pub fn done(&self) -> bool {
        self.gone >= self.total
    }
}

/// `a` to `b`, `t` thousandths of the way.
pub fn mix(a: i32, b: i32, t: i32) -> i32 {
    a + (b - a) * t / 1000
}

/// Shake to find (E27, step 428): moving the mouse quickly left and right
/// makes the pointer big for a moment, so it is found on a large screen.
/// Inspired by: OS X 10.11 El Capitan (2015), KWin Shake Cursor (Plasma 6).
pub struct Shake {
    last_x: i32,
    /// The way the pointer goes (-1, 0, 1) and how far it went that way.
    dir: i32,
    run: i32,
    /// Turns of direction within the last half second.
    flips: u32,
    window_ms: i32,
    /// How long the pointer stays big.
    grow_ms: i32,
}

/// Times the pointer is drawn larger while it is found.
pub static ARROW_SCALE: AtomicU64 = AtomicU64::new(1);
/// Shakes seen, for tests and the log.
pub static SHAKES: AtomicU64 = AtomicU64::new(0);

impl Shake {
    pub const fn new() -> Shake {
        Shake { last_x: 0, dir: 0, run: 0, flips: 0, window_ms: 0, grow_ms: 0 }
    }

    /// The pointer's place `ms` after the last call; the arrow's scale.
    pub fn feed(&mut self, x: i32, ms: i32) -> u64 {
        let dx = x - self.last_x;
        self.last_x = x;
        self.window_ms -= ms;
        if self.window_ms <= 0 {
            self.flips = 0;
        }
        if dx.abs() >= 2 {
            let d = dx.signum();
            if d != self.dir {
                if self.run >= 24 {
                    self.flips += 1;
                    self.window_ms = 500;
                }
                self.run = 0;
                self.dir = d;
            }
            self.run += dx.abs();
        }
        if self.flips >= 4 && profile() != OFF {
            self.flips = 0;
            self.grow_ms = 1000;
            SHAKES.fetch_add(1, Ordering::Relaxed);
        }
        self.grow_ms = (self.grow_ms - ms).max(0);
        let scale = match self.grow_ms {
            0 => 1,
            1..=250 => 2,
            _ => 3,
        };
        ARROW_SCALE.store(scale, Ordering::Relaxed);
        scale
    }
}

/// Where a window dragged to the left or right edge lands (E10, step
/// 428), or the top for the whole desk: 1 left, 2 right, 3 top.
pub fn snap_side(px: i32, py: i32, desk_w: i32, top: i32) -> u8 {
    if px <= 3 {
        1
    } else if px >= desk_w - 4 {
        2
    } else if py <= top + 1 {
        3
    } else {
        0
    }
}
