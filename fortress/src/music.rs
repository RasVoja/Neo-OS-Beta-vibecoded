//! Step 1530: the music queue. A program (Hi Fi Sound Box) hands over
//! stereo frames at the file's own rate, 32 bits a side; they wait here,
//! up to a second, and the card takes them as it needs them, without a
//! gap between pieces. USB sound takes them in its feed, under the desk's
//! sounds; on HD Audio the thread that also plays the quiet bed (step
//! 1471) fills the ring. The card is asked to play the file's rate, and
//! only when it cannot is the rate changed (`neo_sound::stream`).
//!
//! - *Exact* (bit-perfect): nothing is mixed in; at the same rate every
//!   bit of the file reaches the card.
//! - The answer says what the card really plays and how much waits, so
//!   the player's clock follows the card.
//!
//! End user: music sounds as it was recorded, from the first to the last
//! second. Power user: hardware call 60, `SOUNDBOX QUALITY`.
//!
//! Inspired by: AHI (Martin Blom, Amiga, 1996), foobar2000's exclusive
//! output (Peter Pawłowski, Windows, 2002).

use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use neo_sound::stream::{Frame, Rate};

pub struct Music {
    queue: VecDeque<Frame>,
    pub rate: u32,
    pub bits: u32,
    pub exact: bool,
    way: Rate,
    /// A desk sound over the music (24 kHz, mono) and where it is.
    over: Vec<i16>,
    over_at: u32,
    over_acc: u32,
}

pub static MUSIC: SpinLock<Option<Music>> = SpinLock::new(None);
/// The USB card plays it (otherwise the sound chip).
static ON_USB: AtomicBool = AtomicBool::new(false);
/// The timer tick after which a queue nobody fills is given up.
static UNTIL: AtomicU64 = AtomicU64::new(0);
const HOLD: u64 = 150;
/// After this long without a new piece the rest is a tail.
const LATE: u64 = 15;
/// What the card plays now and what is already in it (milliseconds).
static CARD_RATE: AtomicU32 = AtomicU32::new(0);
static CARD_BITS: AtomicU32 = AtomicU32::new(0);
static IN_CARD: AtomicU32 = AtomicU32::new(0);
/// The most that waits, in frames (a second at 96 kHz).
const MOST: usize = 96_000;

fn ticks() -> u64 {
    crate::sched::TICKS.load(Ordering::Relaxed)
}

/// Music is there for the USB card (true) or the sound chip (false).
pub fn on(usb: bool) -> bool {
    ON_USB.load(Ordering::Relaxed) == usb && ticks() < UNTIL.load(Ordering::Relaxed) && MUSIC.lock().is_some()
}

/// The card's side says what it plays and holds.
pub fn card(rate: u32, bits: u32, ms: u32) {
    CARD_RATE.store(rate, Ordering::Relaxed);
    CARD_BITS.store(bits, Ordering::Relaxed);
    IN_CARD.store(ms, Ordering::Relaxed);
}

impl Music {
    pub fn waits(&self) -> bool {
        !self.queue.is_empty()
    }

    /// A piece came a moment ago, so another is likely on its way.
    pub fn soon(&self) -> bool {
        ticks() <= UNTIL.load(Ordering::Relaxed) - HOLD + LATE
    }

    /// Whether `frames` at the card's `rate` can be taken whole: a piece
    /// that is still on its way is waited for, a tail is not.
    pub fn ready(&self, frames: usize, rate: u32) -> bool {
        let need = (frames as u64 * self.rate as u64).div_ceil(rate as u64) as usize + 1;
        self.queue.len() >= need || self.waits() && !self.soon()
    }

    /// The next frame at the card's `rate`.
    pub fn frame(&mut self, rate: u32) -> Option<Frame> {
        if !self.way.is(self.rate, rate) {
            self.way = Rate::new(self.rate, rate);
        }
        let q = &mut self.queue;
        let f = self.way.frame(|| q.pop_front())?;
        if self.over.is_empty() {
            return Some(f);
        }
        let v = self.over.get(self.over_at as usize).copied().unwrap_or(0) as i32;
        self.over_acc += crate::hda::CLIP_RATE as u32;
        self.over_at += self.over_acc / rate;
        self.over_acc %= rate;
        if self.over_at as usize >= self.over.len() {
            self.over.clear();
        }
        Some(f.map(|s| s.saturating_add(v << 16)))
    }
}

/// A desk sound (24 kHz, mono) over the music, for the sound chip, whose
/// one buffer the music fills. False: no music plays there, or it is to
/// stay exact (then the desk is quiet: the answer is still true).
pub fn over(clip: &[i16]) -> bool {
    if !on(false) {
        return false;
    }
    let mut g = MUSIC.lock();
    let Some(m) = g.as_mut().filter(|m| m.waits()) else { return false };
    if !m.exact {
        m.over = Vec::from(clip);
        (m.over_at, m.over_acc) = (0, 0);
    }
    true
}

/// Hardware call 60. In: what (0 frames, 1 stop and forget, 2 ask), the
/// rate, bits | exact << 8, how many frames; then the frames, left and
/// right, 32 bits each. Out: 0 no card or bits << 8 | 1, the card's rate,
/// milliseconds that wait, frames taken.
pub fn call(b: &mut [u8]) -> usize {
    if b.len() < 16 {
        return 0;
    }
    let word = |b: &[u8], k: usize| u32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]]);
    let (what, rate, how, n) = (word(b, 0), word(b, 1), word(b, 2), word(b, 3) as usize);
    let mut took = 0;
    let usb = crate::hda::music_on_usb();
    if what == 1 {
        if let Some(m) = MUSIC.lock().as_mut() {
            m.queue.clear();
            m.over.clear();
        }
        if usb == Some(false) {
            crate::hda::hush();
        }
        IN_CARD.store(0, Ordering::Relaxed);
    }
    if let (0, Some(usb), 8_000..=192_000) = (what, usb, rate) {
        let bits = how & 0xFF;
        ON_USB.store(usb, Ordering::Relaxed);
        UNTIL.store(ticks() + HOLD, Ordering::Relaxed);
        let mut g = MUSIC.lock();
        let m = g.get_or_insert_with(|| Music {
            queue: VecDeque::with_capacity(MOST),
            rate,
            bits,
            exact: false,
            way: Rate::new(rate, rate),
            over: Vec::new(),
            over_at: 0,
            over_acc: 0,
        });
        m.exact = how >> 8 & 1 != 0;
        // Another rate waits until the last frames of the old one are out.
        if m.rate == rate || m.queue.is_empty() {
            (m.rate, m.bits) = (rate, bits);
            let room = MOST.min(rate as usize) - m.queue.len().min(MOST.min(rate as usize));
            took = n.min(room).min((b.len() - 16) / 8);
            for f in b[16..16 + 8 * took].chunks_exact(8) {
                m.queue.push_back([
                    i32::from_le_bytes([f[0], f[1], f[2], f[3]]),
                    i32::from_le_bytes([f[4], f[5], f[6], f[7]]),
                ]);
            }
        }
        drop(g);
        if usb {
            crate::usbaudio::want(rate, bits);
            crate::usbaudio::wake();
        } else {
            crate::hda::keep_ring();
        }
    }
    let waiting = MUSIC.lock().as_ref().map_or(0, |m| m.queue.len() as u64 * 1000 / m.rate as u64) as u32;
    let state = if usb.is_some() { CARD_BITS.load(Ordering::Relaxed) << 8 | 1 } else { 0 };
    let out = [state, CARD_RATE.load(Ordering::Relaxed), waiting + IN_CARD.load(Ordering::Relaxed), took as u32];
    for (k, v) in out.iter().enumerate() {
        b[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    16
}

/// Nobody filled the queue for a while: its memory goes back.
pub fn tidy() {
    if ticks() >= UNTIL.load(Ordering::Relaxed) {
        let old = MUSIC.lock().take();
        drop(old);
        IN_CARD.store(0, Ordering::Relaxed);
    }
}
