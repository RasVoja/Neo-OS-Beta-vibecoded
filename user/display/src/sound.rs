//! The desk's moments (steps 1468 and 1473): a window that opens, closes,
//! goes to the Bar, comes back or lies along an edge, a menu, a note and
//! the timer sound in the sound font in use, and the clicks you feel
//! (the end of a slider, a window at an edge, a wheel step, a long press,
//! a look tried on). Neo DOS says which font, how loud and whether the
//! clicks are on (`LOOK_FX` 19), and sends the synth notes of a font of
//! your own (`LOOK_FX` 20); without that word the desk is quiet.
//!
//! End user: Prefs › Sound › *Sound font* and *Clicks you feel*. Power
//! user: `SOUNDFONT USE`, `SOUNDFONT VOLUME`, `CLICKS ON|OFF`.
//!
//! Inspired by: SonicFinder (William Gaver, Apple, 1989), the iPod click
//! wheel (Apple, 2001).

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use neo_sound::{Desk, Voice, MAX_SAMPLES, MOMENTS, RATE};

static TOLD: AtomicU64 = AtomicU64::new(0);
/// The notes of a font of your own: moment by moment, eight each, packed
/// (`neo_sound::pack_note`); 0 for none.
static OWN: [AtomicU64; MOMENTS.len() * 8] = [const { AtomicU64::new(0) }; MOMENTS.len() * 8];
/// Step 1471 (`LOOK_FX` 21): the bed (0 off, 1 to 5, 6 follows the look),
/// its volume from bit 8, the state as sound in bit 16.
pub static AMBIENT: AtomicU64 = AtomicU64::new(30 << 8);
/// The last click, in timer ticks: a fast wheel is one soft purr.
static LAST: AtomicU32 = AtomicU32::new(0);

/// One second at most goes to the system in one call.
static mut BUF: [i16; MAX_SAMPLES] = [0; MAX_SAMPLES];

/// `LOOK_FX` 19: what Neo DOS says about sound; the own notes follow.
pub fn set(v: u64) {
    TOLD.store(v, Ordering::Relaxed);
    OWN.iter().for_each(|n| n.store(0, Ordering::Relaxed));
}

/// `LOOK_FX` 20: one note of a font of your own.
pub fn note(v: u64) {
    let (m, place, ..) = neo_sound::unpack_note(v);
    OWN[m * 8 + place].store(v, Ordering::Relaxed);
}

/// For Prefs: 0 no font, 1 the look's, 2 your own, 3 another one.
pub fn font_on() -> u64 {
    Desk::unpack(TOLD.load(Ordering::Relaxed)).kind as u64
}

pub fn clicks_on() -> u64 {
    Desk::unpack(TOLD.load(Ordering::Relaxed)).clicks as u64
}

pub fn volume() -> u64 {
    Desk::unpack(TOLD.load(Ordering::Relaxed)).sound.volume as u64
}

pub fn set_volume(v: u64) {
    let mut d = Desk::unpack(TOLD.load(Ordering::Relaxed));
    d.sound.volume = v.min(100) as u8;
    TOLD.store(d.pack(), Ordering::Relaxed);
}

fn buf() -> &'static mut [i16; MAX_SAMPLES] {
    // The desk is one thread; the buffer lives for one call.
    unsafe { &mut *core::ptr::addr_of_mut!(BUF) }
}

/// Something happened on the desk: its moment, when a font is in use.
pub fn moment(word: &str) {
    let d = Desk::unpack(TOLD.load(Ordering::Relaxed));
    let (Some(font), Some(m)) = (d.sound.font, neo_sound::moment_number(word)) else { return };
    let mut notes = [(0u32, 0u32); 8];
    let mut n = 0;
    let mut voice = Voice::Sine;
    for k in 0..8 {
        let v = OWN[m * 8 + k].load(Ordering::Relaxed);
        if v == 0 {
            break;
        }
        let (_, _, w, hz, ms) = neo_sound::unpack_note(v);
        voice = w;
        notes[n] = (hz, ms);
        n += 1;
    }
    let b = buf();
    let got = if n > 0 { neo_sound::render(voice, 2, &notes[..n], b) } else { neo_sound::render_moment(font, m, b) }
        .min(RATE);
    neo_sound::level(&mut b[..got], d.sound.volume);
    let _ = neo_rt::play_moment(super::FOCUS, &mut b[..got]);
}

/// A click you feel (step 1473); `soft` as in `neo_sound::render_click`.
pub fn click(soft: u32) {
    let d = Desk::unpack(TOLD.load(Ordering::Relaxed));
    if !d.clicks {
        return;
    }
    let now = super::ticks();
    if now.wrapping_sub(LAST.swap(now, Ordering::Relaxed)) < 3 {
        return;
    }
    let b = buf();
    let n = neo_sound::render_click(soft, b);
    neo_sound::level(&mut b[..n], d.sound.volume);
    let _ = neo_rt::play_moment(super::FOCUS, &mut b[..n]);
}

/// The slider in Prefs: shown at once, Neo DOS then keeps it.
pub fn ambient_volume(v: u64) {
    let now = AMBIENT.load(Ordering::Relaxed);
    AMBIENT.store(now & !0xFF00 | v.min(100) << 8, Ordering::Relaxed);
}
