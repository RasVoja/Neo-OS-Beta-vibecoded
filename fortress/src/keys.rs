//! Keys for every hand (step 1505): keys that count only when held a
//! while (slow keys), a second press right after the first left out
//! (bounce keys), the pointer moved by the numeric keypad (mouse keys),
//! and a held key typed again and again (the wait and the speed are the
//! user's).
//!
//! A USB keyboard only says which keys are down, so every key of it comes
//! through here; the repeat is made here too. A PS/2 keyboard repeats by
//! itself and is translated by its own service; it comes here only when
//! one of the settings is on (`active`). The reset keys and a game that
//! holds the keyboard hear every key at once, before all this.
//!
//! Inspired by: Easy Access (Apple, System 6, 1988), AccessDOS (IBM and
//! the Trace Center, 1990s), FilterKeys and MouseKeys (Windows 95, 1995).

use crate::sched::{self, TICKS};
use crate::sync::SpinLock;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Milliseconds a key is held before it counts (0: at once).
static SLOW: AtomicU64 = AtomicU64::new(0);
/// Milliseconds after a key is let go in which it does not count again.
static BOUNCE: AtomicU64 = AtomicU64::new(0);
static MOUSE_KEYS: AtomicBool = AtomicBool::new(false);
/// The wait before a held key repeats (0: never), in milliseconds, and how
/// many times a second it does then.
static DELAY: AtomicU64 = AtomicU64::new(DELAY_USUAL);
static RATE: AtomicU64 = AtomicU64::new(RATE_USUAL);
const DELAY_USUAL: u64 = 400;
const RATE_USUAL: u64 = 30;
const HZ: u64 = crate::arch::HZ as u64;
/// A timer tick in milliseconds.
const TICK_MS: u64 = 1000 / HZ;

/// Shift, Ctrl, Alt, Win and Caps Lock: they count at once and never
/// repeat.
const MODIFIERS: [u16; 9] = [29, 42, 54, 56, 58, 97, 100, 125, 126];

struct Repeat {
    code: u16,
    bytes: [u8; 4],
    n: usize,
    modifiers: u64,
    next: u64,
}

#[derive(Default)]
struct State {
    keys: neo_keys::Keys,
    /// The keys that count as down now.
    down: Vec<u16>,
    /// Slow keys: pressed, not yet long enough (since which tick).
    waiting: Option<(u16, u64)>,
    /// Bounce keys: when each key was let go lately.
    let_go: Vec<(u16, u64)>,
    repeat: Option<Repeat>,
    /// Mouse keys: the directions held (keypad codes) and since when.
    moving: Vec<u16>,
    since: u64,
}

static STATE: SpinLock<Option<State>> = SpinLock::new(None);
/// The thread that watches the time while a key is held.
static TIMER: AtomicU64 = AtomicU64::new(0);

/// What a key typed: bytes and the modifiers held.
type Typed = ([u8; 4], usize, u64);

fn ticks(ms: u64) -> u64 {
    ms.div_ceil(TICK_MS)
}

fn now() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

/// Whether a PS/2 keyboard needs this too.
pub fn active() -> bool {
    SLOW.load(Ordering::Relaxed) != 0
        || BOUNCE.load(Ordering::Relaxed) != 0
        || MOUSE_KEYS.load(Ordering::Relaxed)
        || DELAY.load(Ordering::Relaxed) != DELAY_USUAL
        || RATE.load(Ordering::Relaxed) != RATE_USUAL
}

/// One setting from Neo DOS (`KEY_SET` in neo-rt): false for one unknown.
pub fn set(what: u64, value: u64) -> bool {
    match what {
        1 => SLOW.store(value.min(2000), Ordering::Relaxed),
        2 => BOUNCE.store(value.min(2000), Ordering::Relaxed),
        3 => {
            MOUSE_KEYS.store(value != 0, Ordering::Relaxed);
            crate::pointer::key_buttons(0);
        }
        4 => DELAY.store(value.min(2000), Ordering::Relaxed),
        5 => RATE.store(value.clamp(1, 50), Ordering::Relaxed),
        _ => return crate::pointer::set(what, value),
    }
    // A key held while a setting changes starts anew.
    if let Some(s) = STATE.lock().as_mut() {
        s.waiting = None;
        s.repeat = None;
        s.moving.clear();
    }
    true
}

/// A keyboard was pulled out: nothing of it stays down.
pub fn pulled_out() {
    *STATE.lock() = None;
    crate::pointer::key_buttons(0);
}

/// A key went down or up on a keyboard (codes as in neo-keys).
pub fn event(code: u16, down: bool) {
    let typed = {
        let mut guard = STATE.lock();
        let s = guard.get_or_insert_with(State::default);
        s.event(code, down)
    };
    send(typed);
    let id = TIMER.load(Ordering::Relaxed);
    if down && id != 0 {
        sched::unpark(id);
    }
}

fn send(typed: Option<Typed>) {
    if let Some((bytes, n, modifiers)) = typed {
        for &b in &bytes[..n] {
            crate::input::push_key(b, modifiers);
        }
    }
}

impl State {
    fn event(&mut self, code: u16, down: bool) -> Option<Typed> {
        if MOUSE_KEYS.load(Ordering::Relaxed) && self.mouse_key(code, down) {
            return None;
        }
        if MODIFIERS.contains(&code) {
            self.repeat = None;
            return self.feed(code, down);
        }
        let t = now();
        if !down {
            if self.waiting.is_some_and(|w| w.0 == code) {
                self.waiting = None;
            }
            if self.repeat.as_ref().is_some_and(|r| r.code == code) {
                self.repeat = None;
            }
            let Some(k) = self.down.iter().position(|&c| c == code) else { return None };
            self.down.swap_remove(k);
            self.let_go.retain(|l| l.0 != code && t - l.1 < 4 * HZ);
            self.let_go.push((code, t));
            return self.feed(code, false);
        }
        // A PS/2 keyboard says a held key again: the repeat is made here.
        if self.down.contains(&code) || self.waiting.is_some_and(|w| w.0 == code) {
            return None;
        }
        let bounce = BOUNCE.load(Ordering::Relaxed);
        if bounce != 0 && self.let_go.iter().any(|l| l.0 == code && t - l.1 < ticks(bounce)) {
            return None;
        }
        if SLOW.load(Ordering::Relaxed) != 0 {
            self.waiting = Some((code, t));
            return None;
        }
        self.press(code)
    }

    /// The key counts now.
    fn press(&mut self, code: u16) -> Option<Typed> {
        self.down.push(code);
        let typed = self.feed(code, true);
        self.repeat = None;
        let delay = DELAY.load(Ordering::Relaxed);
        if let Some((bytes, n, modifiers)) = typed {
            // What repeats: letters, arrows, Backspace, Delete, Page Up;
            // not Enter, Esc, Ctrl and Win shortcuts, and not Delete while
            // Ctrl and Alt are held for a restart.
            let plain = n > 1 || bytes[0] >= 0x20 || bytes[0] == 8;
            if delay != 0 && plain && modifiers & (neo_keys::CTRL | neo_keys::ALT | neo_keys::NEO) == 0 {
                self.repeat = Some(Repeat { code, bytes, n, modifiers, next: now() + ticks(delay) });
            }
        }
        typed
    }

    /// Through neo-keys, as every keyboard driver does.
    fn feed(&mut self, code: u16, down: bool) -> Option<Typed> {
        let layout = crate::input::layout();
        self.keys.layout = neo_keys::Layout::from_number(layout);
        self.keys.sticky = crate::input::sticky();
        let mut out = [0; 4];
        let n = self.keys.key_bytes(code, down, &mut out);
        if self.keys.layout.number() != layout {
            crate::input::user_layout(self.keys.layout.number());
        }
        (n > 0).then(|| (out, n, self.keys.modifiers()))
    }

    /// The keypad with mouse keys on: 1 to 9 move, 5 clicks, + clicks
    /// twice, - is the right button, 0 holds the left one, the point lets
    /// go. False for a key that is not of the keypad.
    fn mouse_key(&mut self, code: u16, down: bool) -> bool {
        use crate::pointer::{key_buttons, nudge};
        match code {
            71..=73 | 75 | 77 | 79..=81 => {
                self.moving.retain(|&c| c != code);
                if down {
                    if self.moving.is_empty() {
                        self.since = now();
                    }
                    self.moving.push(code);
                    let (dx, dy) = way(code);
                    nudge(dx, dy);
                }
            }
            76 => key_buttons(down as u64),
            74 => key_buttons((down as u64) << 1),
            78 if down => {
                for b in [1, 0, 1, 0] {
                    key_buttons(b);
                }
            }
            82 if down => key_buttons(1),
            83 if down => key_buttons(0),
            78 | 82 | 83 => {}
            _ => return false,
        }
        true
    }

    /// One tick with something held: what it types now.
    fn tick(&mut self) -> Option<Typed> {
        let t = now();
        if let Some((code, since)) = self.waiting {
            if t - since >= ticks(SLOW.load(Ordering::Relaxed)) {
                self.waiting = None;
                return self.press(code);
            }
        }
        if !self.moving.is_empty() {
            // A tap is one pixel; held longer it goes faster, up to ten
            // pixels a tick.
            let held = t - self.since;
            let step = if held < HZ / 4 { 0 } else { (1 + (held - HZ / 4) / 12).min(10) as i64 };
            let (dx, dy) = self.moving.iter().map(|&c| way(c)).fold((0, 0), |a, w| (a.0 + w.0, a.1 + w.1));
            if step > 0 {
                crate::pointer::nudge(dx.signum() * step, dy.signum() * step);
            }
        }
        let r = self.repeat.as_mut()?;
        if t < r.next {
            return None;
        }
        r.next = t + (HZ / RATE.load(Ordering::Relaxed)).max(1);
        Some((r.bytes, r.n, r.modifiers))
    }

    fn busy(&self) -> bool {
        self.waiting.is_some() || self.repeat.is_some() || !self.moving.is_empty()
    }
}

/// Where a keypad key points.
fn way(code: u16) -> (i64, i64) {
    match code {
        71 => (-1, -1),
        72 => (0, -1),
        73 => (1, -1),
        75 => (-1, 0),
        77 => (1, 0),
        79 => (-1, 1),
        80 => (0, 1),
        _ => (1, 1),
    }
}

/// The thread: asleep while no key is held.
pub fn thread() {
    TIMER.store(sched::current_id(), Ordering::Relaxed);
    loop {
        let (busy, typed) = {
            let mut guard = STATE.lock();
            match guard.as_mut() {
                Some(s) => (s.busy(), s.tick()),
                None => (false, None),
            }
        };
        send(typed);
        if busy {
            sched::sleep(1);
        } else {
            sched::park();
        }
    }
}
