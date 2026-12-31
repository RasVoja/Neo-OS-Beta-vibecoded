//! Bluetooth on the Bar (step 628): a small button with `BT`, only while
//! there is an adapter. Grey when switched off, the look's accent while
//! something is connected, amber when a telephone asks whether Neo takes
//! its file. A click opens the Bluetooth window.
//!
//! The kernel tells the state with the desk's beat, once a second
//! (`HW_HANGS`, `beat`): the answer's second letter.
//!
//! End user: click it. Power user: `BLUETOOTH`, `BLUETOOTH YES|NO`.
//!
//! Inspired by: the Bluetooth menu of Mac OS X (10.2, 2002), Blueman's
//! tray icon (2008).

use super::*;

/// 0 no adapter, 1 off, 2 on, 3 something is connected, 4 a file is asked.
static STATE: AtomicU64 = AtomicU64::new(0);
pub const WIDTH: i32 = 38;

/// The new state; true if the Bar must be drawn again.
pub fn heard(v: u64) -> bool {
    STATE.swap(v, Ordering::Relaxed) != v
}

pub fn asked() -> bool {
    STATE.load(Ordering::Relaxed) == 4
}

/// Left of the Quick panel's button.
pub fn at() -> Option<Rect> {
    let (x, y, ..) = quick_box_at();
    (STATE.load(Ordering::Relaxed) != 0).then_some((x - WIDTH, y, WIDTH - 8, 24))
}

pub fn draw(s: &Screen) {
    let Some((x, y, w, h)) = at() else { return };
    let (page, ink) = match STATE.load(Ordering::Relaxed) {
        1 => (pal().page, pal().muted),
        3 => (pal().page, pal().accent),
        4 => (pal().amber, 0x0020_1408),
        _ => (pal().page, pal().ink),
    };
    soft_box(s, (x, y, w, h), page, if asked() { ink } else { pal().line }, BAR_R);
    s.text(x + (w - 16) / 2, y + 4, "BT", 1, ink);
}
