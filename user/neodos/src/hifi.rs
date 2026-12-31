//! Step 1530: what Hi Fi Sound Box plays through: the kernel's music
//! queue (hardware call 60), stereo at the file's own rate and depth.
//!
//! - *Full* (the usual): as it was recorded; the volume and the desk's
//!   sounds are mixed in, and the rate changes only when the card does
//!   not have the file's own.
//! - *Exact*: bit for bit; no volume, no desk sounds, no quiet bed.
//! - *Save*: 24 kHz mono, for old PCs and long battery days.
//!
//! End user: Q in Hi Fi Sound Box, or Prefs › Sound › Music quality.
//! Power user: `SOUNDBOX QUALITY FULL|SAVE|EXACT`, ENVARC:soundquality,
//! `SOUND$("rate")` in Neo BASIC.
//!
//! Inspired by: foobar2000's output modes (Peter Pawłowski, Windows,
//! 2002), AHI's modes (Martin Blom, Amiga, 1996).

use crate::{tr, KEYBOARD};
use core::fmt::Write;
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_wave::full::{self, Down, Frame};

pub const FULL: u8 = 0;
pub const SAVE: u8 = 1;
pub const EXACT: u8 = 2;
const WORDS: [&str; 3] = ["full", "save", "exact"];

pub fn quality() -> u8 {
    let t = crate::var_text("soundquality").unwrap_or("").trim();
    WORDS.iter().position(|w| t.eq_ignore_ascii_case(w)).unwrap_or(0) as u8
}

pub fn name(q: u8) -> Txt {
    match q {
        SAVE => tr("štedljiv: 24 kHz mono", "saving: 24 kHz mono"),
        EXACT => tr("tačan: bit po bit, bez jačine", "exact: bit for bit, no volume"),
        _ => tr("pun: kao u fajlu", "full: as in the file"),
    }
}

/// What the card said last.
#[derive(Clone, Copy, Default)]
pub struct Card {
    pub there: bool,
    pub rate: u32,
    pub bits: u32,
    /// Milliseconds that still wait to be heard.
    pub waits: u32,
    took: usize,
}

/// Frames in one piece.
pub const PIECE: usize = 2048;
#[repr(align(8))]
struct Buf([u8; 16 + 8 * PIECE]);
static mut BUF: Buf = Buf([0; 16 + 8 * PIECE]);
static mut FRAMES: [Frame; PIECE] = [[0; 2]; PIECE];

/// Where a decoder writes its next piece.
pub fn room() -> &'static mut [Frame; PIECE] {
    // Safe: one command at a time; the buffers are the window's.
    unsafe { &mut *core::ptr::addr_of_mut!(FRAMES) }
}

fn call(what: u32, rate: u32, how: u32, frames: &[Frame]) -> Card {
    // Safe: as in `room`.
    let b = unsafe { &mut (*core::ptr::addr_of_mut!(BUF)).0 };
    for (k, v) in [what, rate, how, frames.len() as u32].iter().enumerate() {
        b[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    for (o, f) in b[16..].chunks_exact_mut(8).zip(frames) {
        o[..4].copy_from_slice(&f[0].to_le_bytes());
        o[4..].copy_from_slice(&f[1].to_le_bytes());
    }
    let n = 16 + 8 * frames.len();
    if neo_rt::hardware(KEYBOARD, neo_rt::HW_MUSIC, &mut b[..n]).unwrap_or(0) < 16 {
        return Card::default();
    }
    let v = |k: usize| u32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]]);
    Card { there: v(0) & 1 != 0, bits: v(0) >> 8, rate: v(1), waits: v(2), took: v(3) as usize }
}

/// The card now, without playing anything.
pub fn ask() -> Card {
    call(2, 0, 0, &[])
}

/// One stream on its way to the card.
pub struct Out {
    /// The piece in `FRAMES`: its frames, how many went, its rate.
    have: usize,
    gone: usize,
    rate: u32,
    bits: u32,
    exact: bool,
    pub card: Card,
    pub levels: [u32; 2],
    /// What the file is, for the display.
    pub file: (u32, u32),
    down: Down,
    /// Heard frames that were already counted into milliseconds.
    rest: u64,
}

impl Out {
    pub const fn new() -> Out {
        Out {
            have: 0,
            gone: 0,
            rate: 0,
            bits: 0,
            exact: false,
            card: Card { there: true, rate: 0, bits: 0, waits: 0, took: 0 },
            levels: [0; 2],
            file: (0, 0),
            down: Down::new(),
            rest: 0,
        }
    }

    /// Silence at once; what waited is forgotten.
    pub fn clear(&mut self) {
        let there = self.card.there;
        self.card = call(1, 0, 0, &[]);
        self.card.there |= there;
        (self.have, self.gone, self.rest, self.levels) = (0, 0, 0, [0; 2]);
        self.down = Down::new();
    }

    pub fn empty(&self) -> bool {
        self.gone >= self.have
    }

    /// The first `n` frames of `room()` are the next piece, `from` is the
    /// track's millisecond where it starts.
    pub fn load(&mut self, n: usize, rate: u32, bits: u32, volume: u32, from: u64) {
        let q = quality();
        let f = room();
        self.file = (rate, bits);
        self.levels = full::levels(&f[..n]);
        eyes_at(from);
        let mut mono = 0;
        for k in 0..n {
            let v = f[k];
            self.down.push(v, rate, |s| {
                eyes(s);
                // Never ahead of what was read, as the files kept here
                // are 24 kHz and faster; a slower one goes as it is.
                if q == SAVE && mono <= k {
                    f[mono] = [(s as i32) << 16; 2];
                    mono += 1;
                }
            });
        }
        let save = q == SAVE && rate >= neo_wave::RATE;
        (self.rate, self.bits, self.have) = if save { (neo_wave::RATE, 16, mono) } else { (rate, bits, n) };
        self.exact = q == EXACT;
        self.gone = 0;
        if !self.exact {
            full::loud(&mut f[..self.have], volume);
        }
    }

    /// Sends what is left of the piece; the milliseconds that went.
    pub fn send(&mut self) -> u64 {
        let f = &room()[self.gone..self.have];
        self.card = call(0, self.rate, self.bits | (self.exact as u32) << 8, f);
        // Without a card the time runs by the clock alone.
        let took = if self.card.there { self.card.took.min(f.len()) } else { f.len() };
        self.gone += took;
        self.rest += took as u64 * 1000;
        let ms = self.rest / self.rate.max(1) as u64;
        self.rest %= self.rate.max(1) as u64;
        ms
    }

    /// "44.1 kHz, 16 bit; the card plays 48 kHz".
    pub fn line(&self) -> Txt {
        let mut t = Txt::new();
        if self.file.0 == 0 {
            return t;
        }
        khz(&mut t, self.file.0);
        let _ = write!(t, ", {} {}; ", self.file.1, tr("bita", "bit").as_str());
        if quality() == SAVE {
            t.push(tr("štednja: 24 kHz mono", "saving: 24 kHz mono").as_str());
            return t;
        }
        let same = self.exact && self.card.rate == self.file.0 && self.card.bits >= self.file.1;
        t.push(
            if same { tr("kartica bit po bit ", "bit for bit at ") } else { tr("kartica svira ", "the card plays ") }
                .as_str(),
        );
        khz(&mut t, self.card.rate);
        t
    }
}

/// "44.1 kHz" (SR "44,1 kHz").
pub fn khz(t: &mut Txt, rate: u32) {
    let _ = write!(t, "{}", rate / 1000);
    let tenth = rate % 1000 / 100;
    if tenth > 0 {
        let _ = write!(t, "{}{}", if crate::dos_lang() >= 2 { ',' } else { '.' }, tenth);
    }
    t.push(" kHz");
}

// ------------------------------------------------------- for the eyes

/// The last second and a half at 24 kHz mono, by its place in the track:
/// what the visualisers look at.
const EYES: usize = 36_000;
static mut RING: [i16; EYES] = [0; EYES];
/// The sample (from the track's start) that comes next.
static mut NEXT: u64 = 0;
static mut WINDOW: [i16; 512] = [0; 512];

fn eyes_at(ms: u64) {
    let want = ms * 24;
    // Safe: as in `room`.
    unsafe {
        // Pieces follow each other; only a jump sets the place anew.
        if NEXT.abs_diff(want) > 1200 {
            NEXT = want;
            (*core::ptr::addr_of_mut!(RING)).fill(0);
        }
    }
}

fn eyes(s: i16) {
    // Safe: as in `room`; the index is below the ring's length.
    unsafe {
        (*core::ptr::addr_of_mut!(RING))[(NEXT % EYES as u64) as usize] = s;
        NEXT += 1;
    }
}

/// The 512 samples heard at `ms` of the track.
pub fn heard(ms: u64) -> &'static [i16] {
    // Safe: as in `room`.
    unsafe {
        let (ring, w) = (&*core::ptr::addr_of!(RING), &mut *core::ptr::addr_of_mut!(WINDOW));
        let to = (ms * 24).min(NEXT);
        if to + (EYES as u64) < NEXT + 512 || to < 512 {
            return &[];
        }
        for (k, o) in w.iter_mut().enumerate() {
            *o = ring[((to - 512 + k as u64) % EYES as u64) as usize];
        }
        w
    }
}

// ------------------------------------------------------------ the words

/// `SOUNDBOX QUALITY [FULL|SAVE|EXACT]` (SR `KVALITET PUN|STEDNJA|TACAN`).
pub fn command(arg: &str) {
    let is = |w: &[&str]| w.iter().any(|w| arg.eq_ignore_ascii_case(w));
    let q = match () {
        _ if is(&["full", "pun", "puni"]) => FULL,
        _ if is(&["save", "stednja", "štednja", "stedljiv"]) => SAVE,
        _ if is(&["exact", "tacan", "tačan", "bitperfect"]) => EXACT,
        _ => {
            println!("{} {}", tr("Kvalitet muzike:", "Music quality:"), name(quality()).as_str());
            let c = ask();
            if c.there && c.rate != 0 {
                let mut t = Txt::new();
                khz(&mut t, c.rate);
                println!(
                    "{} {}, {} {}.",
                    tr("Kartica je svirala muziku na", "The card last played music at"),
                    t.as_str(),
                    c.bits,
                    tr("bita", "bit")
                );
            } else if !c.there {
                println!(
                    "{}",
                    tr("Zvučne kartice nema (SOUND kaže zašto).", "There is no sound card (SOUND tells why).")
                );
            }
            println!("SOUNDBOX QUALITY FULL|SAVE|EXACT");
            return;
        }
    };
    choose(q);
    println!("{} {}", tr("Kvalitet muzike:", "Music quality:"), name(q).as_str());
}

pub fn choose(q: u8) {
    crate::looks::keep("soundquality", WORDS[q.min(2) as usize]);
}

/// SETENV and the start: Prefs shows the choice.
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("soundquality") {
        let q = WORDS.iter().position(|w| text.trim().eq_ignore_ascii_case(w)).unwrap_or(0);
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 23, q as u64);
    }
}

/// `SOUND$("rate")` and the others in Neo BASIC.
pub fn basic(word: &str, out: &mut Txt) {
    let c = ask();
    let _ = match () {
        _ if word.eq_ignore_ascii_case("rate") => write!(out, "{}", if c.there { c.rate } else { 0 }),
        _ if word.eq_ignore_ascii_case("bits") => write!(out, "{}", if c.there { c.bits } else { 0 }),
        _ if word.eq_ignore_ascii_case("quality") => write!(out, "{}", WORDS[quality() as usize]),
        _ if word.eq_ignore_ascii_case("card") => write!(out, "{}", if c.there { "yes" } else { "no" }),
        _ => Ok(()),
    };
}
