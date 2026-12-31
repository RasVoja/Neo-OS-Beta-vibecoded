//! The mini player on the Bar (step 1347): previous, play or pause, next,
//! the sound as eight small bars in the look's colours and, on a wide
//! desk, the track's name gliding by. It shows while Hi Fi Sound Box is
//! open, also when its window is on the Bar. Neo DOS says what plays
//! (`LOOK_FX` 22 and 23) and whether the player is wanted (24); the
//! buttons go back as keys to the Sound Box window.
//!
//! End user: Prefs › Menus › *Mini player on the Bar*. Power user:
//! `SOUNDBOX MINI ON|OFF` (SR `SOUNDBOX MINI DA|NE`).
//!
//! Inspired by: Winamp's windowshade mode (Nullsoft, Windows, 1998),
//! Ditty in the Deskbar (Sente, Haiku, 2026).

use super::*;

pub static ON: AtomicBool = AtomicBool::new(true);
/// `neo_rt::mini_state`: 0 the Sound Box is closed.
static STATE: AtomicU64 = AtomicU64::new(0);
/// The name, seven bytes a piece.
const PIECES: usize = 8;
static NAME: [AtomicU64; PIECES] = [const { AtomicU64::new(0) }; PIECES];
/// How far the name has glided, in states heard.
static GLIDE: AtomicU64 = AtomicU64::new(0);

const BTN: i32 = 20;
const BARS: i32 = 8;
/// The letters of the name shown at once.
const LETTERS: usize = 16;

pub fn state(v: u64) {
    STATE.store(v, Ordering::Relaxed);
    GLIDE.fetch_add(1, Ordering::Relaxed);
}

pub fn name(v: u64) {
    let k = (v >> 56) as usize;
    if k == 0 {
        NAME.iter().for_each(|p| p.store(0, Ordering::Relaxed));
        GLIDE.store(0, Ordering::Relaxed);
    }
    if let Some(p) = NAME.get(k) {
        p.store(v & 0x00FF_FFFF_FFFF_FFFF, Ordering::Relaxed);
    }
}

fn wide() -> bool {
    desk_w() >= 1100
}

/// Left of the Quick panel's button; None while there is nothing to show.
pub fn at() -> Option<Rect> {
    if !ON.load(Ordering::Relaxed) || STATE.load(Ordering::Relaxed) == 0 {
        return None;
    }
    let w = 3 * BTN + BARS * 4 + 8 + if wide() { LETTERS as i32 * 8 + 8 } else { 0 };
    let (mut qx, qy, ..) = quick_box_at();
    // Bluetooth stands between (step 628).
    if let Some(b) = bluebar::at() {
        qx = b.0;
    }
    Some((qx - 8 - w, qy, w, 24))
}

/// The Sound Box's window, if it is open.
pub fn window(windows: &[Option<Window>]) -> Option<usize> {
    windows.iter().position(|w| w.is_some_and(|w| w.content.is_some() && w.title.starts_with(b"SoundBox")))
}

/// What is under `p`: a key for the Sound Box, or 0 for its window.
pub fn hit((px, py): (i32, i32)) -> Option<u8> {
    let (x, y, w, h) = at()?;
    if !(x..x + w).contains(&px) || !(y..y + h).contains(&py) {
        return None;
    }
    Some(match (px - x - 2).max(0) / BTN {
        0 => b'p',
        1 => b' ',
        2 => b'n',
        _ => 0,
    })
}

/// A player's button on headphones or a keyboard (step 628), by its usage
/// on HID's consumer page: for the Sound Box, or NeoFilm when that is in
/// front or alone.
pub fn button(windows: &[Option<Window>], front: Option<usize>, usage: u64) {
    let film = |w: &Window| w.content.is_some() && w.title.starts_with(b"NeoFilm");
    let is_film = |i: usize| windows[i].is_some_and(|w| film(&w));
    let at = match (front.filter(|&i| is_film(i)), window(windows)) {
        (Some(i), _) => Some(i),
        (None, Some(i)) => Some(i),
        _ => (0..windows.len()).find(|&i| is_film(i)),
    };
    let Some(i) = at else { return };
    let playing = STATE.load(Ordering::Relaxed) & 2 != 0;
    let b = match usage {
        0xCD => b' ',
        // Play and pause apart: only the one that changes something. A
        // film does not say whether it plays.
        0xB0 if is_film(i) || !playing => b' ',
        0xB1 | 0xB7 if is_film(i) || playing => b' ',
        0xB5 if !is_film(i) => b'n',
        0xB6 if !is_film(i) => b'p',
        _ => return,
    };
    if let Some(port) = windows[i].and_then(|w| w.content).and_then(|c| c.events) {
        let _ = neo_rt::try_send(port, neo_rt::EVENT_KEY, b as u64, 0);
    }
}

/// Tells the Sound Box a key.
pub fn key(windows: &[Option<Window>], b: u8) {
    let port = window(windows).and_then(|i| windows[i]).and_then(|w| w.content).and_then(|c| c.events);
    if let Some(port) = port {
        let _ = neo_rt::try_send(port, neo_rt::EVENT_KEY, b as u64, 0);
    }
}

/// A triangle five wide, pointing right (or left), at `(x, y)`.
fn arrow(s: &Screen, (x, y): (i32, i32), right: bool, c: u32) {
    for k in 0..5 {
        let col = if right { x + k } else { x + 4 - k };
        s.rect(col, y + k, 1, 10 - 2 * k, c);
    }
}

pub fn draw(s: &Screen, windows: &[Option<Window>]) {
    if window(windows).is_none() {
        // Closed, or stopped before it could say so.
        STATE.store(0, Ordering::Relaxed);
    }
    let Some((x, y, w, h)) = at() else { return };
    let v = STATE.load(Ordering::Relaxed);
    let playing = v & 2 != 0;
    s.rect(x, y, w, h, pal().page);
    s.frame(x, y, w, h, pal().line);
    let ink = pal().ink;
    let (bx, by) = (x + 2, y + 7);
    s.rect(bx + 5, by, 2, 10, ink);
    arrow(s, (bx + 8, by), false, ink);
    if playing {
        s.rect(bx + BTN + 6, by, 3, 10, pal().accent);
        s.rect(bx + BTN + 11, by, 3, 10, pal().accent);
    } else {
        arrow(s, (bx + BTN + 7, by), true, ink);
    }
    arrow(s, (bx + 2 * BTN + 6, by), true, ink);
    s.rect(bx + 2 * BTN + 12, by, 2, 10, ink);
    let vx = bx + 3 * BTN + 2;
    for k in 0..BARS {
        let tall = if playing { (v >> (8 + 4 * k) & 15) as i32 + 1 } else { 1 };
        let c = if tall > 12 { pal().amber } else { pal().accent };
        s.rect(vx + 4 * k, y + h - 4 - tall, 3, tall, c);
    }
    if !wide() {
        return;
    }
    let mut b = [0u8; PIECES * 7];
    for (k, p) in NAME.iter().enumerate() {
        b[7 * k..7 * k + 7].copy_from_slice(&p.load(Ordering::Relaxed).to_le_bytes()[..7]);
    }
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    let text = match core::str::from_utf8(&b[..n]) {
        Ok(t) => t,
        Err(e) => core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
    };
    // A long name glides to its end, waits there and starts again; with
    // motion off, or while nothing plays, it stands still.
    let long = text.chars().count().saturating_sub(LETTERS);
    let step = if playing && effects::motion() { GLIDE.load(Ordering::Relaxed) as usize / 3 % (long + 12) } else { 0 };
    let from = step.saturating_sub(6).min(long);
    let mut t = lang::Txt::new();
    for c in text.chars().skip(from).take(LETTERS) {
        t.push(c.encode_utf8(&mut [0u8; 4]));
    }
    s.text(vx + BARS * 4 + 6, y + 4, t.as_str(), 1, ink);
}
