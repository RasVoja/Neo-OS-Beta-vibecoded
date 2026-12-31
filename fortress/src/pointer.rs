//! The pointer (mouse or tablet): where it is on the screen and which
//! buttons are down.
//!
//! Drivers report movement: relative (a PS/2 mouse, through the driver's
//! pointer capability) or absolute (a virtio tablet). The kernel keeps the
//! position inside the screen and tells the display service, which draws
//! the arrow, with a message on its control port: tag `MOVED`, first
//! argument x, second y plus the buttons times 65536 (bit 0 left, bit 1
//! right, bit 2 middle). If the
//! service is behind, a move is dropped rather than waited for; the next
//! one carries the new position anyway.

use crate::display::{desk, HEIGHT, WIDTH};
use crate::ipc::{Message, Port};
use crate::sync::SpinLock;
use alloc::sync::Arc;
use core::sync::atomic::{AtomicU64, Ordering};

/// The message tag the display service gets.
pub const MOVED: u64 = 3;

// The mouse the user's way (step 1506): settings that count for a mouse
// on the desk; a game that holds the mouse has its own.
// Inspired by: Input Preferences (Amiga Workbench 1.0, 1985), the Mouse
// control panel (Mac System 1, 1984).
/// The speed 1..=10 (5: a pixel for a count).
static SPEED: AtomicU64 = AtomicU64::new(5);
static ACCEL: AtomicU64 = AtomicU64::new(0);
static LEFT_HANDED: AtomicU64 = AtomicU64::new(0);
/// Lines for one step of the wheel (3 is usual), and the wheel turned over.
static WHEEL_LINES: AtomicU64 = AtomicU64::new(3);
static NATURAL: AtomicU64 = AtomicU64::new(0);
/// A key that slows the pointer while held: 0 none, 1 Shift, 2 Ctrl, 4 Alt.
static SLOW_KEY: AtomicU64 = AtomicU64::new(0);
/// The buttons held with the keyboard (step 1505).
static KEY_BUTTONS: AtomicU64 = AtomicU64::new(0);

/// One setting (`KEY_SET` in neo-rt, 6 and up).
pub fn set(what: u64, value: u64) -> bool {
    match what {
        6 => SPEED.store(value.clamp(1, 10), Ordering::Relaxed),
        7 => ACCEL.store((value != 0) as u64, Ordering::Relaxed),
        8 => LEFT_HANDED.store((value != 0) as u64, Ordering::Relaxed),
        9 => WHEEL_LINES.store(value.clamp(1, 20), Ordering::Relaxed),
        10 => SLOW_KEY.store(value & 7, Ordering::Relaxed),
        11 => NATURAL.store((value != 0) as u64, Ordering::Relaxed),
        _ => return false,
    }
    true
}

fn held_keys() -> u64 {
    #[cfg(target_arch = "x86_64")]
    return crate::reset::modifiers();
    #[cfg(not(target_arch = "x86_64"))]
    0
}

/// The left and the right button changed over for the left hand.
fn hand(b: u64) -> u64 {
    if LEFT_HANDED.load(Ordering::Relaxed) == 0 {
        return b;
    }
    b & !3 | (b & 1) << 1 | (b >> 1) & 1
}

/// A movement at the user's speed; what is left of a pixel waits for the
/// next one.
fn at_speed(dx: i64, dy: i64) -> (i64, i64) {
    const SIXTEENTHS: [i64; 10] = [4, 6, 8, 12, 16, 22, 28, 36, 48, 64];
    let (speed, accel) = (SPEED.load(Ordering::Relaxed), ACCEL.load(Ordering::Relaxed));
    let key = SLOW_KEY.load(Ordering::Relaxed);
    let slow = key != 0 && held_keys() & key != 0;
    if speed == 5 && accel == 0 && !slow {
        return (dx, dy);
    }
    let mut f = SIXTEENTHS[speed as usize - 1] * 16;
    if accel != 0 {
        // Up to twice as far for a quick movement.
        f += f * (dx.abs() + dy.abs() - 6).clamp(0, 24) / 24;
    }
    if slow {
        f /= 4;
    }
    static LEFT: SpinLock<(i64, i64)> = SpinLock::new((0, 0));
    let mut left = LEFT.lock();
    let (x, y) = (left.0 + dx * f, left.1 + dy * f);
    *left = (x % 256, y % 256);
    (x / 256, y / 256)
}

/// The keyboard moves the pointer (mouse keys, step 1505).
pub fn nudge(dx: i64, dy: i64) {
    let buttons = KEY_BUTTONS.load(Ordering::Relaxed);
    if crate::input::held_mouse(dx, dy, buttons) {
        return;
    }
    update(|s| {
        s.x += dx;
        s.y += dy;
    });
}

/// The buttons held with the keyboard change.
pub fn key_buttons(b: u64) {
    if KEY_BUTTONS.swap(b, Ordering::Relaxed) != b && !crate::input::held_mouse(0, 0, b) {
        update(|s| s.buttons = b & 7);
    }
}

struct State {
    x: i64,
    y: i64,
    buttons: u64,
    sink: Option<Arc<Port>>,
}

static STATE: SpinLock<State> =
    SpinLock::new(State { x: WIDTH as i64 / 2, y: HEIGHT as i64 / 2, buttons: 0, sink: None });

/// Pointer reports so far (for the boot log and tests).
pub static MOVES: AtomicU64 = AtomicU64::new(0);

/// Applies a report; one that changes nothing is not passed on.
fn update(f: impl FnOnce(&mut State)) {
    let mut s = STATE.lock();
    let before = (s.x, s.y, s.buttons);
    f(&mut s);
    let (dw, dh) = desk();
    s.x = s.x.clamp(0, dw as i64 - 1);
    s.y = s.y.clamp(0, dh as i64 - 1);
    if (s.x, s.y, s.buttons) == before {
        return;
    }
    MOVES.fetch_add(1, Ordering::Relaxed);
    if let Some(port) = &s.sink {
        port.try_send(Message::new(MOVED, [s.x as u64, s.y as u64 | s.buttons << 16, 0]));
    }
}

/// The pointer goes to a place of the desk's choice: into the window of a
/// game that takes the mouse, so the first click after the game does not
/// land in another window.
pub fn place(x: i64, y: i64) {
    let (dw, dh) = desk();
    let mut s = STATE.lock();
    s.x = x.clamp(0, dw as i64 - 1);
    s.y = y.clamp(0, dh as i64 - 1);
}

/// Where the pointer is, said again (a game let the mouse go, step 1632):
/// the 1 at the end tells the desk so.
pub fn again() {
    let mut s = STATE.lock();
    s.buttons = 0;
    if let Some(port) = &s.sink {
        port.try_send(Message::new(MOVED, [s.x as u64, s.y as u64, 1]));
    }
}

/// A relative move (screen pixels; y grows downwards).
pub fn moved(dx: i64, dy: i64, buttons: u64) {
    if crate::input::held_mouse(dx, dy, buttons) {
        return;
    }
    let (dx, dy) = at_speed(dx, dy);
    let buttons = hand(buttons) | KEY_BUTTONS.load(Ordering::Relaxed);
    update(|s| {
        s.x += dx;
        s.y += dy;
        s.buttons = buttons & 7;
    });
}

/// An absolute position, given in `0..range` on both axes.
#[cfg_attr(not(target_arch = "aarch64"), allow(dead_code))]
pub fn absolute(x: Option<u64>, y: Option<u64>, buttons: u64, range: u64) {
    // For a game that holds it, a tablet moves by how far it went.
    static LAST: SpinLock<Option<(i64, i64)>> = SpinLock::new(None);
    let now = {
        let mut last = LAST.lock();
        let was = last.unwrap_or((
            (x.unwrap_or(0) * desk().0 / range.max(1)) as i64,
            (y.unwrap_or(0) * desk().1 / range.max(1)) as i64,
        ));
        let to = (
            x.map_or(was.0, |x| (x * desk().0 / range.max(1)) as i64),
            y.map_or(was.1, |y| (y * desk().1 / range.max(1)) as i64),
        );
        *last = Some(to);
        (to.0 - was.0, to.1 - was.1)
    };
    if crate::input::held_mouse(now.0, now.1, buttons) {
        return;
    }
    update(|s| {
        if let Some(x) = x {
            s.x = (x * desk().0 / range.max(1)) as i64;
        }
        if let Some(y) = y {
            s.y = (y * desk().1 / range.max(1)) as i64;
        }
        s.buttons = (hand(buttons) | KEY_BUTTONS.load(Ordering::Relaxed)) & 7;
    });
}

/// Wheel steps so far (positive: away from the user).
pub static WHEEL: core::sync::atomic::AtomicI64 = core::sync::atomic::AtomicI64::new(0);
/// The tag of a wheel message to the display service (`POINTER_WHEEL` in
/// neo-rt); a0 is the steps, a1 the modifier keys held (step 1601: Ctrl
/// with the wheel is the zoom).
pub const WHEELED: u64 = 13;

/// The wheel turned by `steps`: the display service passes it on to the
/// window under the pointer (Neo DOS scrolls back).
pub fn wheel(steps: i64) {
    if steps == 0 {
        return;
    }
    WHEEL.fetch_add(steps, Ordering::Relaxed);
    let held = held_keys();
    let steps = if held & 2 != 0 { steps } else { lines(steps) };
    if steps == 0 {
        return;
    }
    if let Some(port) = &STATE.lock().sink {
        // Ctrl with the wheel is the zoom (step 1601); the keys held are
        // known only where the PS/2 and USB keyboards are.
        port.try_send(Message::new(WHEELED, [steps as u64, held, 0]));
    }
}

/// The wheel at the user's lines a step: programs count three lines for
/// one, so it is steps times lines / 3, the rest kept for the next turn.
fn lines(steps: i64) -> i64 {
    let steps = if NATURAL.load(Ordering::Relaxed) != 0 { -steps } else { steps };
    let lines = WHEEL_LINES.load(Ordering::Relaxed) as i64;
    if lines == 3 {
        return steps;
    }
    static LEFT: SpinLock<i64> = SpinLock::new(0);
    let mut left = LEFT.lock();
    if (*left < 0) != (steps < 0) {
        *left = 0;
    }
    let all = *left + steps * lines;
    *left = all % 3;
    all / 3
}

/// Where the pointer is and its buttons.
pub fn position() -> (i64, i64, u64) {
    let s = STATE.lock();
    (s.x, s.y, s.buttons)
}

/// Where moves go (the display service's port), or nowhere.
pub fn set_sink(port: Option<Arc<Port>>) {
    let mut s = STATE.lock();
    s.sink = port;
    if let Some(p) = &s.sink {
        p.try_send(Message::new(MOVED, [s.x as u64, s.y as u64 | s.buttons << 16, 0]));
    }
}
