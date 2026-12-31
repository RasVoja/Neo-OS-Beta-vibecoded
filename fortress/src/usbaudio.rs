//! USB sound, step 689: the USB Audio Class (1.0 and 2.0) playing out.
//!
//! Boards like ASRock's TRX40 and WRX80 Creator wire their back jacks to a
//! Realtek ALC1220-VB behind a USB bridge, not to HD Audio, so the HD
//! Audio controller there has no codec (the owner's S-154 to S-171 tests).
//! This driver finds the audio streaming interface with an isochronous OUT
//! endpoint, picks stereo PCM (16, 24 or 32 bits a sample), sets 48 kHz
//! (on the endpoint for UAC 1, on the clock source for UAC 2), unmutes the
//! feature units, and then feeds isochronous transfers from the USB
//! thread: one TRB for each service interval (1 ms at full speed, 125 µs
//! at high speed), up to `IN_FLIGHT` queued ahead, an interrupt every
//! eighth. The clips the HD Audio path plays (the chime, SOUND TEST LEFT
//! and RIGHT, the frula, Talas's clips) play here when HD Audio has no
//! codec.
//!
//! Not yet: the feedback endpoint of asynchronous devices (the device's
//! clock and ours drift apart a little; a click every few minutes is
//! possible), volume from Neo, 5.1 and 7.1, SuperSpeed audio.
//!
//! Recording (step 889, Sonic Catcher): the settings with an isochronous
//! IN endpoint, one TRB a service interval, each with its own event (the
//! device says how much came); the USB thread hands the samples to
//! `soundin`.
//!
//! Inspired by: AHI (Martin Blom, Amiga, 1996), the Linux snd-usb-audio
//! driver (2000s), the USB Audio Class 1.0 (1998) and 2.0 (2006)
//! specifications.

use crate::mem::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use crate::xhci::{Controller, ProducerRing, Trb};
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};

const TRB_ISOCH: u32 = 5;
const TRB_CONFIGURE_ENDPOINT: u32 = 12;
const TRB_STOP_ENDPOINT: u32 = 15;
const IOC: u32 = 1 << 5;
const COMPLETION_SHORT: u32 = 13;
const SIA: u32 = 1 << 31;
/// Bytes kept for each TRB's samples (8 in a page).
const SLOT: u64 = 512;
const SLOTS: u64 = 256;
/// TRBs queued ahead (the ring holds 255).
const IN_FLIGHT: usize = 200;
/// The rate Neo asks for.
const RATE: u32 = 48_000;
/// The rates music comes in (step 1530), the bits of `Alt::rates`.
const RATES: [u32; 4] = [44_100, 48_000, 88_200, 96_000];

/// What the music that plays asks for: its rate and bits (0: nothing).
static WANT_RATE: AtomicU32 = AtomicU32::new(0);
static WANT_BITS: AtomicU32 = AtomicU32::new(0);
/// A rate the card refused: it is not asked again.
static REFUSED: AtomicU8 = AtomicU8::new(0);

fn rate_bit(rate: u32) -> u8 {
    RATES.iter().position(|&r| r == rate).map_or(0, |k| 1 << k)
}

/// The most that waits to be played (30 s).
const MAX_QUEUED: usize = 30 * RATE as usize;

/// One alternate setting of an audio streaming interface that plays out.
#[derive(Clone, Copy, Debug, Default)]
pub struct Alt {
    pub iface: u8,
    pub alt: u8,
    pub uac2: bool,
    pub channels: u8,
    /// Bytes a sample takes (2, 3 or 4) and the bits it holds.
    pub subslot: u8,
    pub bits: u8,
    pub ep: u8,
    pub maxp: u16,
    pub b_interval: u8,
    /// UAC 1: 48 kHz is in the list (or the range); UAC 2 asks the clock.
    pub has_48k: bool,
    pub has_44k: bool,
    /// Every rate it plays, a bit for each of `RATES` (step 1530); UAC 2
    /// tells it once its clock was asked.
    pub rates: u8,
    pub pcm: bool,
    /// The input terminal this setting feeds (AS General's bTerminalLink).
    pub link: u8,
    /// The IN endpoint of a setting that records (step 889).
    pub ep_in: u8,
}

/// Where a setting's sound comes out (step 1389), as bits: the line out
/// or speakers at the back, the headphones (the front jack), digital
/// (S/PDIF, HDMI through the bridge).
pub const OUT_LINE: u8 = 1;
pub const OUT_FRONT: u8 = 2;
pub const OUT_DIGITAL: u8 = 4;

/// The owner's choice (step 1389): 0 automatic, then the `OUT_*` bit
/// asked for; 8 is HDMI, which is the graphics card's (step 1274).
static PREF: AtomicU8 = AtomicU8::new(0);
pub const PREF_HDMI: u8 = 8;
/// Set when the choice changed and the card should move to another
/// setting; the USB thread does it (it owns endpoint 0).
static SWITCH: AtomicBool = AtomicBool::new(false);

/// The kind of an output terminal's wTerminalType.
fn out_kind(t: u16) -> u8 {
    match t {
        // Headphones; a head-mounted display's audio.
        0x0302 | 0x0303 => OUT_FRONT,
        // Speaker, desktop, room, communication speakers, low frequency;
        // analog connector, line connector.
        0x0301 | 0x0304..=0x0307 | 0x0601 | 0x0603 => OUT_LINE,
        // Digital audio interface, S/PDIF, IEEE 1394, legacy audio.
        0x0602 | 0x0605..=0x0607 => OUT_DIGITAL,
        _ => 0,
    }
}

/// One jack to record from (step 889).
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub alt: Alt,
    pub term: u8,
    /// The input terminal's wTerminalType.
    pub kind: u16,
    /// The selector unit on the way, and the pin (from 1) it must take.
    pub pick: Option<(u8, u8)>,
}

/// What `usb::setup` reads from the configuration for this driver.
#[derive(Debug, Default)]
pub struct Found {
    pub ac_iface: u8,
    pub clocks: Vec<u8>,
    pub features: Vec<u8>,
    pub alts: Vec<Alt>,
    /// Output terminals: id, wTerminalType, source (step 1389).
    pub outs: Vec<(u8, u16, u8)>,
    /// Units between: id and up to four sources (feature, selector, mixer,
    /// processing), so an output terminal leads back to its input terminal.
    pub units: Vec<(u8, [u8; 4])>,
    /// Input terminals (id, wTerminalType) and the selector units.
    pub terms: Vec<(u8, u16)>,
    pub selectors: Vec<u8>,
    /// Parsing state: the interface being read.
    cur: Option<(u8, u8, u8, u8)>,
}

impl Found {
    /// Feeds one descriptor (`d` starts at its length byte).
    pub fn descriptor(&mut self, d: &[u8]) {
        if d.len() < 3 {
            return;
        }
        match d[1] {
            4 if d.len() >= 9 => {
                // number, alternate, subclass, protocol; class 01 only.
                self.cur = (d[5] == 1).then_some((d[2], d[3], d[6], d[7]));
                if let Some((n, alt, 2, proto)) = self.cur {
                    if alt > 0 {
                        self.alts.push(Alt { iface: n, alt, uac2: proto == 0x20, ..Alt::default() });
                    }
                }
                if let Some((n, _, 1, _)) = self.cur {
                    self.ac_iface = n;
                }
            }
            0x24 => match self.cur {
                // Audio control: clock sources (UAC 2) and feature units.
                Some((_, _, 1, proto)) if d.len() >= 4 => match d[2] {
                    0x0A if proto == 0x20 => self.clocks.push(d[3]),
                    0x06 => {
                        self.features.push(d[3]);
                        if d.len() >= 5 {
                            self.units.push((d[3], [d[4], 0, 0, 0]));
                        }
                    }
                    0x02 if d.len() >= 8 => self.terms.push((d[3], u16::from_le_bytes([d[4], d[5]]))),
                    // Output terminal: id, type, (assoc,) source in byte 7.
                    0x03 if d.len() >= 8 => self.outs.push((d[3], u16::from_le_bytes([d[4], d[5]]), d[7])),
                    // Mixer (4) and selector (5): a count, then the sources.
                    0x04 | 0x05 if d.len() >= 6 => {
                        let n = (d[4] as usize).min(4).min(d.len() - 5);
                        let mut src = [0u8; 4];
                        src[..n].copy_from_slice(&d[5..5 + n]);
                        self.units.push((d[3], src));
                        if d[2] == 5 {
                            self.selectors.push(d[3]);
                        }
                    }
                    // Processing (UAC 1: 7, UAC 2: 8) and extension units.
                    0x07 | 0x08 if d.len() >= 8 => {
                        let n = (d[6] as usize).min(4).min(d.len().saturating_sub(7));
                        let mut src = [0u8; 4];
                        src[..n].copy_from_slice(&d[7..7 + n]);
                        self.units.push((d[3], src));
                    }
                    _ => {}
                },
                Some((_, alt, 2, proto)) if alt > 0 => {
                    let Some(a) = self.alts.last_mut() else { return };
                    match (d[2], proto == 0x20) {
                        (1, false) if d.len() >= 7 => {
                            a.link = d[3];
                            a.pcm = u16::from_le_bytes([d[5], d[6]]) == 1;
                        }
                        (1, true) if d.len() >= 11 => {
                            a.link = d[3];
                            a.pcm = d[5] == 1 && d[6] & 1 != 0;
                            a.channels = d[10];
                        }
                        (2, false) if d.len() >= 8 && d[3] == 1 => {
                            a.channels = d[4];
                            a.subslot = d[5];
                            a.bits = d[6];
                            let freqs = d[7] as usize;
                            let f = |k: usize| -> u32 {
                                let at = 8 + 3 * k;
                                if at + 3 > d.len() {
                                    return 0;
                                }
                                u32::from_le_bytes([d[at], d[at + 1], d[at + 2], 0])
                            };
                            if freqs == 0 {
                                let (lo, hi) = (f(0), f(1));
                                a.has_48k = lo <= RATE && RATE <= hi;
                                a.has_44k = lo <= 44_100 && 44_100 <= hi;
                                for r in RATES.into_iter().filter(|&r| lo <= r && r <= hi) {
                                    a.rates |= rate_bit(r);
                                }
                            } else {
                                for k in 0..freqs {
                                    a.has_48k |= f(k) == RATE;
                                    a.has_44k |= f(k) == 44_100;
                                    a.rates |= rate_bit(f(k));
                                }
                            }
                        }
                        (2, true) if d.len() >= 6 && d[3] == 1 => {
                            a.subslot = d[4];
                            a.bits = d[5];
                            a.has_48k = true;
                            a.rates = rate_bit(RATE);
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            // An isochronous OUT endpoint (bits 0-1 = 1, direction OUT).
            5 if d.len() >= 7 && d[3] & 3 == 1 && d[2] & 0x80 == 0 => {
                if let (Some((_, alt, 2, _)), Some(a)) = (self.cur, self.alts.last_mut()) {
                    if alt == a.alt && a.ep == 0 {
                        a.ep = d[2];
                        a.maxp = u16::from_le_bytes([d[4], d[5]]);
                        a.b_interval = d[6];
                    }
                }
            }
            // An isochronous IN endpoint that brings samples: not the
            // feedback (usage 1) of a setting that plays.
            5 if d.len() >= 7 && d[3] & 3 == 1 && d[2] & 0x80 != 0 && d[3] >> 4 & 3 != 1 => {
                if let (Some((_, alt, 2, _)), Some(a)) = (self.cur, self.alts.last_mut()) {
                    if alt == a.alt && a.ep == 0 && a.ep_in == 0 {
                        a.ep_in = d[2];
                        a.maxp = u16::from_le_bytes([d[4], d[5]]);
                        a.b_interval = d[6];
                    }
                }
            }
            _ => {}
        }
    }

    /// The inputs (step 889): for each jack a setting records from, the
    /// best setting. A jack is found by following the setting's output
    /// terminal back to an input terminal that is not USB itself.
    pub fn inputs(&self) -> Vec<Input> {
        let mut all: Vec<Input> = Vec::new();
        let good = |a: &&Alt| {
            a.pcm
                && a.ep_in != 0
                && a.ep == 0
                && matches!(a.subslot, 2..=4)
                && a.channels != 0
                && (a.has_48k || a.has_44k)
        };
        let score =
            |a: &Alt| (if a.has_48k { 0 } else { 20 }) + (a.channels as u32).abs_diff(2) * 4 + (a.subslot as u32 - 2);
        for a in self.alts.iter().filter(good) {
            // (unit, the selector passed and its pin), a few deep at most.
            let first = self.outs.iter().find(|o| o.0 == a.link).map_or(0, |o| o.2);
            let mut todo = alloc::vec![(first, None)];
            let mut steps = 0;
            while let Some((id, pick)) = todo.pop() {
                steps += 1;
                if steps > 24 || id == 0 {
                    continue;
                }
                if let Some(&(term, kind)) = self.terms.iter().find(|t| t.0 == id) {
                    if kind >> 8 == 1 {
                        continue; // what the PC itself plays
                    }
                    let new = Input { alt: *a, term, kind, pick };
                    match all.iter_mut().find(|i| i.term == term) {
                        Some(old) if score(a) < score(&old.alt) => *old = new,
                        Some(_) => {}
                        None => all.push(new),
                    }
                    continue;
                }
                if let Some((_, srcs)) = self.units.iter().find(|u| u.0 == id) {
                    let selector = self.selectors.contains(&id);
                    for (k, &s) in srcs.iter().enumerate().rev().filter(|x| *x.1 != 0) {
                        todo.push((s, if selector { Some((id, k as u8 + 1)) } else { pick }));
                    }
                }
            }
        }
        all
    }

    /// Whether any setting plays out (an isochronous OUT endpoint); a
    /// webcam's microphone has IN endpoints only.
    pub fn plays(&self) -> bool {
        self.alts.iter().any(|a| a.ep != 0)
    }

    /// Where a setting's sound comes out (`OUT_*` bits): every output
    /// terminal that leads back, through the units, to the input terminal
    /// the setting feeds. 0 when the descriptors do not say.
    pub fn outputs(&self, a: &Alt) -> u8 {
        let mut bits = 0;
        for &(_, kind, src) in &self.outs {
            // Back from the terminal, a few units deep at most.
            let mut todo = [src, 0, 0, 0, 0, 0, 0, 0];
            let mut n = 1;
            let mut steps = 0;
            while n > 0 && steps < 16 {
                steps += 1;
                n -= 1;
                let id = todo[n];
                if id == a.link && id != 0 {
                    bits |= out_kind(kind);
                    break;
                }
                if let Some((_, srcs)) = self.units.iter().find(|u| u.0 == id) {
                    for &s in srcs.iter().filter(|&&s| s != 0) {
                        if n < todo.len() {
                            todo[n] = s;
                            n += 1;
                        }
                    }
                }
            }
        }
        bits
    }

    /// The setting to play on: PCM with an OUT endpoint, stereo first,
    /// then 16, 24, 32 bits, at 48 kHz (44.1 kHz if that is all). With an
    /// output chosen (step 1389), the settings that reach it come first.
    pub fn best(&self) -> Option<Alt> {
        let ok = |a: &&Alt| a.pcm && a.ep != 0 && matches!(a.subslot, 2..=4) && (a.has_48k || a.has_44k);
        let pref = PREF.load(Ordering::Relaxed) & (OUT_LINE | OUT_FRONT | OUT_DIGITAL);
        let deep = WANT_BITS.load(Ordering::Relaxed) > 16;
        let score = |a: &Alt| {
            let miss = pref != 0 && self.outputs(a) & pref == 0;
            (if miss { 100 } else { 0 })
                + (if a.channels == 2 { 0 } else { 10 })
                + (if deep && a.bits < 24 { 4 } else { 0 })
                + a.subslot as u32
                + if a.has_48k { 0 } else { 5 }
        };
        self.alts.iter().filter(ok).min_by_key(|a| score(a)).copied()
    }
}

/// The card being played on.
struct Player {
    ctl: usize,
    slot: u32,
    dci: u32,
    ring: ProducerRing,
    /// The pages of the sample slots, then the input context.
    pages: Vec<u64>,
    alt: Alt,
    rate: u32,
    /// Microseconds between two TRBs.
    interval_us: u32,
    /// Frames owed to the next TRBs, in millionths (44.1 kHz needs it).
    acc: u64,
    /// Frames waiting (left, right, at `rate`).
    queue: VecDeque<(i16, i16)>,
    pushed: u64,
    done: u64,
    /// TRBs with IOC: (address, how many TRBs were pushed with it).
    marks: VecDeque<(u64, u64)>,
    path: String,
    vendor: u32,
    played_ms: u64,
}

// The ring and pages belong to the driver; access goes through the lock.
unsafe impl Send for Player {}

static PLAYER: SpinLock<Option<Player>> = SpinLock::new(None);

/// Step 628: Bluetooth headphones play. They take the card's place in
/// `PLAYER` as a card without a controller (`EAR`), so every sound finds
/// them the way it finds the card; the card waits here meanwhile.
static PARKED: SpinLock<Option<Player>> = SpinLock::new(None);
const EAR: usize = usize::MAX;
/// The rate of the headphones that are connected; 0: none.
static EAR_RATE: AtomicU32 = AtomicU32::new(0);
/// They play. Changes only while `PLAYER` and `PARKED` are both locked.
static EAR_ON: AtomicBool = AtomicBool::new(false);
/// What is in the air and in the headphones, for the picture of a film:
/// 40 ms are sent ahead, headphones with SBC keep about 150 (a guess that
/// fits most of them; not measured on a real pair).
const EAR_MS: u32 = 190;

/// The USB card's player, wherever it is now.
fn real<T>(f: impl FnOnce(&mut Option<Player>) -> T) -> T {
    loop {
        let on = EAR_ON.load(Ordering::Acquire);
        let mut g = if on { PARKED.lock() } else { PLAYER.lock() };
        if on == EAR_ON.load(Ordering::Acquire) {
            return f(&mut g);
        }
    }
}

/// Whether sound goes to Bluetooth headphones.
pub fn on_headphones() -> bool {
    EAR_ON.load(Ordering::Acquire)
}

/// Step 628: headphones came (their rate) or went (0). Sound moves to
/// them by itself, and back to where it was.
pub fn headphones(rate: u32) {
    EAR_RATE.store(rate, Ordering::Release);
    to_headphones(rate != 0);
}

fn to_headphones(on: bool) {
    let rate = EAR_RATE.load(Ordering::Acquire);
    let on = on && rate != 0;
    let mut p = PLAYER.lock();
    let mut parked = PARKED.lock();
    if on == EAR_ON.load(Ordering::Acquire) {
        return;
    }
    if on {
        *parked = p.take();
        if let Some(c) = parked.as_mut() {
            c.queue.clear();
        }
        *p = Some(Player {
            ctl: EAR,
            slot: 0,
            dci: 0,
            ring: ProducerRing::none(),
            pages: Vec::new(),
            alt: Alt { channels: 2, bits: 16, subslot: 2, pcm: true, ..Alt::default() },
            rate,
            interval_us: 0,
            acc: 0,
            queue: VecDeque::new(),
            pushed: 0,
            done: 0,
            marks: VecDeque::new(),
            path: String::from("Bluetooth"),
            vendor: 0,
            played_ms: 0,
        });
    } else {
        *p = parked.take();
    }
    EAR_ON.store(on, Ordering::Release);
    drop(parked);
    drop(p);
    crate::kprintln!("Sound: plays on {}.", if on { "the Bluetooth headphones" } else { "the sound card again" });
}

/// Whether something waits to be heard in the headphones.
pub fn ear_waits() -> bool {
    // One lock at a time: `feed` takes them the other way round.
    let bed = crate::hda::BED.lock().is_some();
    let music = crate::music::on(true) && crate::music::MUSIC.lock().as_ref().is_some_and(|m| m.waits());
    let queue = PLAYER.lock().as_ref().is_some_and(|p| !p.queue.is_empty());
    on_headphones() && (bed || music || queue)
}

/// The next frames for the headphones, 16 bits, left and right; the bytes
/// written, 0 when nothing plays.
pub fn ear_pull(out: &mut [u8]) -> usize {
    if !ear_waits() {
        return 0;
    }
    let mut g = PLAYER.lock();
    let mut bed = crate::hda::BED.lock();
    let here = crate::music::on(true);
    let mut music = crate::music::MUSIC.lock();
    let mut music = music.as_mut().filter(|_| here);
    let exact = music.as_ref().is_some_and(|m| m.exact && m.waits());
    let Some(p) = g.as_mut().filter(|p| p.ctl == EAR) else { return 0 };
    let n = out.len() / 4;
    for f in out.chunks_exact_mut(4) {
        for (o, v) in f.chunks_exact_mut(2).zip(next_frame(p, &mut bed, &mut music, exact)) {
            o.copy_from_slice(&neo_sound::stream::to16(v).to_le_bytes());
        }
    }
    p.played_ms += n as u64 * 1_000_000 / p.rate.max(1) as u64;
    if music.is_some() {
        crate::music::card(p.rate, 16, EAR_MS);
    }
    4 * n
}

/// One frame of everything that plays, for the card or the headphones.
fn next_frame(
    p: &mut Player,
    bed: &mut Option<crate::hda::BedAt>,
    music: &mut Option<&mut crate::music::Music>,
    exact: bool,
) -> [i32; 2] {
    let (l, r) = p.queue.pop_front().unwrap_or((0, 0));
    let mut both = [(l as i32) << 16, (r as i32) << 16];
    if let Some(b) = bed.as_mut().filter(|_| !exact) {
        let v = (b.frame(p.rate) as i32) << 16;
        both = both.map(|s| s.saturating_add(v));
    }
    // Step 1530: the music under the desk's sounds; exact: alone.
    if let Some([l, r]) = music.as_mut().and_then(|m| m.frame(p.rate)) {
        both = if exact { [l, r] } else { [both[0].saturating_add(l), both[1].saturating_add(r)] };
    }
    both
}

/// Something was queued for the card `ctl`: it goes out at once.
fn go(ctl: usize) {
    if ctl == EAR {
        if crate::usbblue::silent() {
            // The program that feeds them has stopped.
            headphones(0);
        }
        crate::irq::fire(crate::irq::BLUETOOTH);
    } else {
        crate::xhci::with_id(ctl, feed);
    }
}

/// What plays now, for the messages.
pub fn way() -> &'static str {
    if on_headphones() {
        "Bluetooth headphones"
    } else {
        "USB sound"
    }
}

/// USB microphones that play nothing (a webcam's), step 889.
static MICS: SpinLock<Vec<Kept>> = SpinLock::new(Vec::new());

/// `usb::setup` hands over a device that only records.
#[allow(clippy::too_many_arguments)]
pub fn keep_mic(
    ctl: usize,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: Found,
    ring0: crate::usbvideo::Ring0,
    path: &str,
    vendor: u32,
    buf: u64,
) {
    MICS.lock().push(Kept { ctl, slot, slot_ctx, speed, found, ring0, path: String::from(path), vendor, buf });
}

/// What it takes to move the card to another setting later (step 1389):
/// its endpoint 0 ring and buffer (pages its device owns) and what the
/// configuration said.
struct Kept {
    ctl: usize,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: Found,
    ring0: crate::usbvideo::Ring0,
    path: String,
    vendor: u32,
    buf: u64,
}

// The ring and buffer belong to the device; access goes through the lock.
unsafe impl Send for Kept {}

static KEPT: SpinLock<Option<Kept>> = SpinLock::new(None);

/// `usb::setup` hands over what `start` used, once the card plays.
#[allow(clippy::too_many_arguments)]
pub fn keep(
    ctl: usize,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: Found,
    ring0: crate::usbvideo::Ring0,
    path: &str,
    vendor: u32,
    buf: u64,
) {
    *KEPT.lock() = Some(Kept { ctl, slot, slot_ctx, speed, found, ring0, path: String::from(path), vendor, buf });
}

/// Whether the chosen output is one of the USB card's (line out, the
/// front jack, its digital out): sound then goes to USB even when the
/// graphics card's HDMI could play it (step 1389).
pub fn wants_usb() -> bool {
    on_headphones() || matches!(PREF.load(Ordering::Relaxed), OUT_LINE | OUT_FRONT | OUT_DIGITAL)
}

/// The output chosen (step 1389): `auto`, `line`, `front`, `hdmi`; the
/// card moves to the setting that reaches it, if it has one. Returns
/// what happened, as text, for SOUND OUT.
pub fn set_output(word: &str) -> String {
    // `=line`: the choice kept from last time; it does not take the sound
    // from headphones that came before it was read.
    let (word, kept) = word.trim().strip_prefix('=').map_or((word, false), |w| (w, true));
    let w = word.trim();
    // Step 628: headphones, or away from them.
    if w == "bluetooth" {
        if EAR_RATE.load(Ordering::Acquire) == 0 {
            return String::from("error no bluetooth headphones are connected\n");
        }
        to_headphones(true);
    } else if !w.is_empty() && !kept {
        to_headphones(false);
    }
    let pref = match w {
        "bluetooth" => PREF.load(Ordering::Relaxed),
        "line" => OUT_LINE,
        "front" => OUT_FRONT,
        "digital" => OUT_DIGITAL,
        "hdmi" if !crate::hdmiaudio::allowed() => {
            return String::from("error hdmi sound is off for now; line out plays\n");
        }
        "hdmi" => PREF_HDMI,
        "auto" | "" => 0,
        _ => return String::from("error words: auto, line, front, hdmi, bluetooth\n"),
    };
    if !w.is_empty() {
        PREF.store(pref, Ordering::Relaxed);
    }
    let pref = PREF.load(Ordering::Relaxed);
    let mut out = String::new();
    // Step 1274: the HDMI codec of the graphics card, asked before the
    // USB card's locks are taken.
    let hdmi = crate::hda::hdmi_ready();
    if hdmi {
        out += "hdmi ready\n";
    }
    let kept = KEPT.lock();
    if EAR_RATE.load(Ordering::Acquire) != 0 {
        out += "bluetooth ready\n";
    }
    let now = real(|g| g.as_ref().map(|p| (p.alt.iface, p.alt.alt)));
    match kept.as_ref() {
        Some(k) => {
            for a in k.found.alts.iter().filter(|a| a.ep != 0 && a.pcm) {
                let o = k.found.outputs(a);
                out += &alloc::format!(
                    "setting {}.{} {}{}{}{}\n",
                    a.iface,
                    a.alt,
                    if o & OUT_LINE != 0 { "line " } else { "" },
                    if o & OUT_FRONT != 0 { "front " } else { "" },
                    if o & OUT_DIGITAL != 0 { "digital " } else { "" },
                    if now == Some((a.iface, a.alt)) { "playing" } else { "" }
                );
            }
            let want = k.found.best().map(|a| (a.iface, a.alt));
            if pref == PREF_HDMI {
                if !hdmi {
                    out += "hdmi not yet\n";
                }
            } else if want.is_some() && want != now {
                SWITCH.store(true, Ordering::Relaxed);
                out += "moving\n";
            }
        }
        None => out += "no usb card\n",
    }
    out += &alloc::format!(
        "chosen {}\n",
        match pref {
            _ if on_headphones() => "bluetooth",
            OUT_LINE => "line",
            OUT_FRONT => "front",
            OUT_DIGITAL => "digital",
            PREF_HDMI => "hdmi",
            _ => "auto",
        }
    );
    out
}

/// The USB thread's part of SOUND OUT: stops the playing endpoint, sets
/// the old interface back to its quiet setting, drops the endpoint, and
/// starts again on the setting that reaches the chosen output.
pub fn switch_if_asked(c: &mut Controller) {
    if !SWITCH.load(Ordering::Relaxed) && !ASKS.load(Ordering::Relaxed) {
        return;
    }
    let mut kept = KEPT.lock();
    let Some(k) = kept.as_mut().filter(|k| k.ctl == c.id) else { return };
    if ASKS.swap(false, Ordering::Relaxed) {
        // Step 1530: the rates of a UAC 2 card's clock, asked once.
        clock_rates(c, k);
        if should_move(k) {
            SWITCH.store(true, Ordering::Relaxed);
        }
        if !SWITCH.load(Ordering::Relaxed) {
            return;
        }
    }
    let old = real(|g| g.take());
    if let Some(p) = old {
        // Stop Endpoint, so the controller lets go of the sample pages.
        let _ = c.command(Trb { param: 0, status: 0, control: TRB_STOP_ENDPOINT << 10 | p.dci << 16 | p.slot << 24 });
        let _ = crate::usb::control(c, &mut k.ring0.lock(), k.slot, (0x01, 11, 0, p.alt.iface as u16, 0), k.buf);
        // Configure Endpoint with only the drop flag of the old endpoint.
        if let Some(input) = zeroed_page() {
            unsafe {
                let w = |dword: u64, v: u32| ((input + 4 * dword) as *mut u32).write_volatile(v);
                w(0, 1 << p.dci);
                w(1, 1);
                let cs = c.ctx_size;
                let slot = (input + cs) as *mut u32;
                slot.write_volatile(k.slot_ctx[0] | 31 << 27);
                slot.add(1).write_volatile(k.slot_ctx[1]);
                slot.add(2).write_volatile(k.slot_ctx[2]);
            }
            let _ = c.command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | k.slot << 24 });
            frame::free(input);
        }
        free(p);
    }
    let path = k.path.clone();
    let mut got = start(c, &mut k.ring0.lock(), k.slot, k.slot_ctx, k.speed, &k.found, &path, k.vendor, k.buf);
    if let Err(e) = got {
        // The music's rate was refused: back to the usual one, for good.
        let asked = WANT_RATE.load(Ordering::Relaxed);
        if rate_bit(asked) != 0 && REFUSED.fetch_or(rate_bit(asked), Ordering::Relaxed) & rate_bit(asked) == 0 {
            crate::kprintln!("  USB port {}: {} Hz refused: {}", path, asked, e);
            got = start(c, &mut k.ring0.lock(), k.slot, k.slot_ctx, k.speed, &k.found, &path, k.vendor, k.buf);
        }
    }
    SWITCH.store(false, Ordering::Relaxed);
    match got {
        Ok(said) => crate::kprintln!("  USB port {}: output moved: {}", path, said),
        Err(e) => {
            crate::kprintln!("  USB port {}: output not moved: {}", path, e);
            trouble(&path, e);
        }
    }
}

/// UAC 2: the ranges of the clock sources (GET RANGE), into the settings'
/// `rates`. A card that does not answer keeps 48 kHz.
fn clock_rates(c: &mut Controller, k: &mut Kept) {
    if !k.found.alts.iter().any(|a| a.uac2) || ASKED_CLOCK.swap(k.slot + 1, Ordering::Relaxed) == k.slot + 1 {
        return;
    }
    let mut rates = 0;
    for &clock in &k.found.clocks {
        unsafe { (k.buf as *mut u8).write_bytes(0, 256) };
        let setup = (0xA1, 2, 0x0100, (clock as u16) << 8 | k.found.ac_iface as u16, 2 + 12 * 16);
        let Ok(n) = crate::usb::control(c, &mut k.ring0.lock(), k.slot, setup, k.buf) else { continue };
        let b = unsafe { core::slice::from_raw_parts(k.buf as *const u8, n.min(2 + 12 * 16)) };
        rates |= range_rates(b);
    }
    for a in k.found.alts.iter_mut().filter(|a| a.uac2) {
        a.rates |= rates;
    }
}

/// The rates of `RATES` in a GET RANGE answer: a count, then for each
/// range the lowest, the highest and the step.
fn range_rates(b: &[u8]) -> u8 {
    let mut bits = 0;
    for r in b.get(2..).unwrap_or(&[]).chunks_exact(12) {
        let v = |k: usize| u32::from_le_bytes([r[k], r[k + 1], r[k + 2], r[k + 3]]);
        for rate in RATES.into_iter().filter(|&x| v(0) != 0 && v(0) <= x && x <= v(4)) {
            if v(8) <= 1 || (rate - v(0)) % v(8) == 0 {
                bits |= rate_bit(rate);
            }
        }
    }
    bits
}

/// The slot whose clock was asked, and one.
static ASKED_CLOCK: AtomicU32 = AtomicU32::new(0);

static NOTE: SpinLock<Option<String>> = SpinLock::new(None);

fn zeroed_page() -> Option<u64> {
    let p = frame::alloc()?;
    unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
    Some(p)
}

/// Sets the card up (called from `usb::setup`, endpoint 0 ready, the
/// configuration set). `buf` is a page the caller owns.
#[allow(clippy::too_many_arguments)]
pub fn start(
    c: &mut Controller,
    ring0: &mut ProducerRing,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: &Found,
    path: &str,
    vendor: u32,
    buf: u64,
) -> Result<String, &'static str> {
    let a = found.best().ok_or("no stereo PCM output setting this driver knows")?;
    if speed >= 4 {
        return Err("SuperSpeed audio comes later");
    }
    let control = |c: &mut Controller, r: &mut ProducerRing, setup| crate::usb::control(c, r, slot, setup, buf);
    let put = |v: u32| unsafe { (buf as *mut u32).write_volatile(v) };
    // Step 1530: music at its own rate, when the card has it.
    let asked = WANT_RATE.load(Ordering::Relaxed);
    let own = asked != 0 && a.rates & rate_bit(asked) & !REFUSED.load(Ordering::Relaxed) != 0;
    let rate = if own {
        asked
    } else if a.has_48k {
        RATE
    } else {
        44_100
    };
    if own && a.uac2 {
        // The clock turns while the streaming interface rests.
        for &clock in &found.clocks {
            put(rate);
            let _ = control(c, ring0, (0x21, 1, 0x0100, (clock as u16) << 8 | found.ac_iface as u16, 4));
        }
    }
    // SET_INTERFACE: the streaming setting.
    control(c, ring0, (0x01, 11, a.alt as u16, a.iface as u16, 0))?;
    // The rate: UAC 2 asks every clock source (SET_CUR, sampling frequency
    // control 1); UAC 1 sets it on the endpoint (3 bytes).
    if a.uac2 {
        for &clock in &found.clocks {
            put(rate);
            let _ = control(c, ring0, (0x21, 1, 0x0100, (clock as u16) << 8 | found.ac_iface as u16, 4));
        }
        // Does a clock really run at it? (Asked only for music.)
        if own {
            let runs = found.clocks.iter().any(|&clock| {
                put(0);
                control(c, ring0, (0xA1, 1, 0x0100, (clock as u16) << 8 | found.ac_iface as u16, 4)).is_ok()
                    && unsafe { (buf as *const u32).read_volatile() } == rate
            });
            if !runs {
                return Err("the card's clock did not take the music's rate");
            }
        }
    } else {
        put(rate);
        let _ = control(c, ring0, (0x22, 1, 0x0100, a.ep as u16, 3));
    }
    // Unmute (control 1) and 0 dB (control 2) on every feature unit, the
    // master channel and the first two; a unit that refuses is skipped.
    for &unit in &found.features {
        for ch in 0..3u16 {
            let index = (unit as u16) << 8 | found.ac_iface as u16;
            put(0);
            let _ = control(c, ring0, (0x21, 1, 0x0100 | ch, index, 1));
            put(0);
            let _ = control(c, ring0, (0x21, 1, 0x0200 | ch, index, 2));
        }
    }
    // The isochronous OUT endpoint (Configure Endpoint).
    let dci = (a.ep & 0xF) as u32 * 2;
    let interval = match speed {
        3 => (a.b_interval.clamp(1, 16) - 1) as u32,
        // Full speed: bInterval is 2^(n-1) frames of 1 ms = 8 x 125 µs.
        _ => (a.b_interval.clamp(1, 16) - 1) as u32 + 3,
    };
    let interval_us = 125u32 << interval;
    let maxp = (a.maxp & 0x7FF) as u32;
    let burst = (a.maxp >> 11 & 3) as u32;
    let frame_bytes = a.channels as u32 * a.subslot as u32;
    let per_trb = (rate as u64 * interval_us as u64).div_ceil(1_000_000) as u32 * frame_bytes;
    if per_trb > maxp * (burst + 1) || per_trb as u64 > SLOT {
        return Err("the endpoint's packets are too small for this rate in stereo");
    }
    let ring = ProducerRing::new().ok_or("no memory")?;
    let mut pages = Vec::new();
    for _ in 0..(SLOTS * SLOT / PAGE_SIZE) + 1 {
        match zeroed_page() {
            Some(p) => pages.push(p),
            None => {
                pages.iter().copied().for_each(frame::free);
                frame::free(ring.base);
                return Err("no memory");
            }
        }
    }
    let input = *pages.last().unwrap_or(&0);
    let cs = c.ctx_size;
    unsafe {
        (input as *mut u8).write_bytes(0, PAGE_SIZE as usize);
        let w = |ctx: u64, dword: u64, v: u32| ((input + ctx * cs + 4 * dword) as *mut u32).write_volatile(v);
        w(0, 1, 1 | 1 << dci);
        w(1, 0, slot_ctx[0] | 31 << 27);
        w(1, 1, slot_ctx[1]);
        w(1, 2, slot_ctx[2]);
        let ep = 1 + dci as u64;
        w(ep, 0, interval << 16);
        // No retries for isochronous; type 1 = Isoch OUT; packet size and burst.
        w(ep, 1, 1 << 3 | burst << 8 | maxp << 16);
        w(ep, 2, ring.base as u32 | 1);
        w(ep, 3, (ring.base >> 32) as u32);
        w(ep, 4, per_trb | (maxp * (burst + 1)) << 16);
    }
    let ok = c
        .command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | slot << 24 })
        .is_some_and(|ev| ev.code() == crate::xhci::COMPLETION_SUCCESS);
    if !ok {
        pages.iter().copied().for_each(frame::free);
        frame::free(ring.base);
        return Err("Configure Endpoint failed");
    }
    pages.pop();
    frame::free(input);
    pages.push(ring.base);
    let said = alloc::format!(
        "USB sound ready: UAC {}, {} channels, {} bits, {} Hz, every {} us, endpoint {:#04x}",
        if a.uac2 { 2 } else { 1 },
        a.channels,
        a.bits,
        rate,
        interval_us,
        a.ep
    );
    let p = Player {
        ctl: c.id,
        slot,
        dci,
        ring,
        pages,
        alt: a,
        rate,
        interval_us,
        acc: 0,
        queue: VecDeque::new(),
        pushed: 0,
        done: 0,
        marks: VecDeque::new(),
        path: String::from(path),
        vendor,
        played_ms: 0,
    };
    if let Some(old) = real(|g| g.replace(p)) {
        free(old);
    }
    *NOTE.lock() = Some(said.clone());
    Ok(said)
}

fn free(p: Player) {
    p.pages.iter().copied().for_each(frame::free);
}

/// A card is ready to play.
pub fn ready() -> bool {
    PLAYER.lock().is_some() || SWITCH.load(Ordering::Relaxed)
}

/// The card was pulled out: its memory goes back.
pub fn forget(ctl: usize, slots: &[u32]) {
    let mut k = KEPT.lock();
    if k.as_ref().is_some_and(|k| k.ctl == ctl && slots.contains(&k.slot)) {
        *k = None;
    }
    drop(k);
    let gone = |k: &Kept| k.ctl == ctl && slots.contains(&k.slot);
    MICS.lock().retain(|k| !gone(k));
    let mut r = RECORDER.lock();
    if r.as_ref().is_some_and(|r| r.ctl == ctl && slots.contains(&r.slot)) {
        if let Some(old) = r.take() {
            old.pages.iter().copied().for_each(frame::free);
            crate::soundin::gone();
        }
    }
    drop(r);
    let old = real(|g| match g {
        Some(p) if p.ctl == ctl && slots.contains(&p.slot) => g.take(),
        _ => None,
    });
    if let Some(old) = old {
        free(old);
    }
}

/// An event of the card's endpoint (true: it was ours).
pub fn event(ctl: usize, slot: u32, dci: u32, ev: &Trb) -> bool {
    if recorded(ctl, slot, dci, ev) {
        return true;
    }
    real(|g| {
        let Some(p) = g.as_mut().filter(|p| p.ctl == ctl && p.slot == slot && p.dci == dci) else { return false };
        while let Some(&(at, count)) = p.marks.front() {
            if count > p.pushed {
                break;
            }
            p.marks.pop_front();
            if at == ev.param {
                p.done = count;
                break;
            }
        }
        true
    })
}

/// Queues TRBs while there are samples and room (the USB thread calls it
/// after each round of events, and `play` after adding samples).
pub fn feed(c: &mut Controller) {
    let mut g = PLAYER.lock();
    // Step 1471: the quiet bed plays under everything, and keeps the
    // stream going when nothing else waits.
    let mut bed = crate::hda::BED.lock();
    // Not while the card is still to move to the music's rate.
    let here = crate::music::on(true) && !ASKS.load(Ordering::Relaxed);
    let mut music = crate::music::MUSIC.lock();
    let mut music = music.as_mut().filter(|_| here);
    let exact = music.as_ref().is_some_and(|m| m.exact && m.waits());
    let Some(p) = g.as_mut().filter(|p| p.ctl == c.id) else { return };
    // Lost interrupts must not stop the sound: what is older than the
    // ring's length is done for sure.
    if p.marks.is_empty() {
        p.done = p.pushed;
    }
    let frame_bytes = p.alt.channels as usize * p.alt.subslot as usize;
    let mut rang = false;
    while ((p.pushed - p.done) as usize) < IN_FLIGHT
        && (bed.is_some() || !p.queue.is_empty() || music.as_ref().is_some_and(|m| m.waits()))
    {
        let frames = ((p.acc + p.rate as u64 * p.interval_us as u64) / 1_000_000) as usize;
        // The next piece of music is on its way: nothing goes out half
        // empty while the card still has something to play.
        if let Some(m) = music.as_ref().filter(|m| !m.ready(frames, p.rate)) {
            let holds = (p.pushed - p.done) * p.interval_us as u64 / 1000;
            if holds > 30 || m.waits() && bed.is_none() && p.queue.is_empty() {
                break;
            }
        }
        p.acc += p.rate as u64 * p.interval_us as u64;
        p.acc %= 1_000_000;
        let k = p.pushed % SLOTS;
        let at = p.pages[(k * SLOT / PAGE_SIZE) as usize] + k * SLOT % PAGE_SIZE;
        let out = unsafe { core::slice::from_raw_parts_mut(at as *mut u8, SLOT as usize) };
        for f in 0..frames {
            let both = next_frame(p, &mut bed, &mut music, exact);
            for ch in 0..p.alt.channels as usize {
                let v = both[ch % 2];
                let o = f * frame_bytes + ch * p.alt.subslot as usize;
                match p.alt.subslot {
                    2 => out[o..o + 2].copy_from_slice(&neo_sound::stream::to16(v).to_le_bytes()),
                    3 => out[o..o + 3].copy_from_slice(&neo_sound::stream::to24(v).to_le_bytes()[1..4]),
                    _ => out[o..o + 4].copy_from_slice(&v.to_le_bytes()),
                }
            }
        }
        let last = p.queue.is_empty() && bed.is_none() && !music.as_ref().is_some_and(|m| m.waits());
        let ioc = p.pushed % 8 == 7 || last;
        let bytes = (frames * frame_bytes) as u32;
        let trb =
            p.ring.push(Trb { param: at, status: bytes, control: TRB_ISOCH << 10 | SIA | if ioc { IOC } else { 0 } });
        p.pushed += 1;
        p.played_ms += p.interval_us as u64;
        if ioc {
            p.marks.push_back((trb, p.pushed));
        }
        rang = true;
    }
    if music.is_some() {
        let ms = (p.pushed - p.done) * p.interval_us as u64 / 1000;
        crate::music::card(p.rate, p.alt.bits as u32, ms as u32);
    }
    if rang {
        c.doorbell(p.slot, p.dci);
    }
}

/// Step 1530: music at `rate` with `bits` begins: the USB thread moves
/// the card to it, if it plays that and does not already (not while
/// something records: the two may share one clock).
pub fn want(rate: u32, bits: u32) {
    if on_headphones() {
        return;
    }
    WANT_BITS.store(bits, Ordering::Relaxed);
    if WANT_RATE.swap(rate, Ordering::Relaxed) == rate {
        return;
    }
    ASKS.store(true, Ordering::Relaxed);
}

/// Music asked for a rate: the USB thread looks.
static ASKS: AtomicBool = AtomicBool::new(false);

/// Whether the card should move for the music: it plays the rate (or has
/// a setting with more bits) and does not play so already.
fn should_move(k: &Kept) -> bool {
    let Some((playing, alt)) = real(|g| g.as_ref().map(|p| (p.rate, p.alt))) else { return false };
    let bit = rate_bit(WANT_RATE.load(Ordering::Relaxed)) & !REFUSED.load(Ordering::Relaxed);
    k.found.best().is_some_and(|b| {
        let own = b.rates & bit != 0;
        let then = if own { WANT_RATE.load(Ordering::Relaxed) } else { RATE };
        (b.iface, b.alt) != (alt.iface, alt.alt) || then != playing && (own || b.has_48k)
    }) && RECORDER.lock().is_none()
}

/// Plays `clip` (mono, `rate` Hz) on `side` (0 both, 1 left, 2 right):
/// queues it and returns at once if less than half a second waits,
/// otherwise when it does. Returns what happened, as text.
pub fn play(clip: &[i16], rate: u32, side: u8) -> String {
    let ctl;
    {
        let mut g = PLAYER.lock();
        let Some(p) = g.as_mut() else { return String::from("Sound: nothing to play on (SOUND tells why).\n") };
        ctl = p.ctl;
        // Linear steps from `rate` to the card's rate.
        let n = clip.len() as u64 * p.rate as u64 / rate.max(1) as u64;
        for i in 0..n {
            if p.queue.len() >= MAX_QUEUED {
                break;
            }
            let pos = i * rate as u64 * 1024 / p.rate as u64;
            let (k, frac) = ((pos / 1024) as usize, (pos % 1024) as i32);
            let a = clip.get(k).copied().unwrap_or(0) as i32;
            let b = clip.get(k + 1).copied().unwrap_or(a as i16) as i32;
            let v = (a + (b - a) * frac / 1024) as i16;
            p.queue.push_back(match side {
                1 => (v, 0),
                2 => (0, v),
                _ => (v, v),
            });
        }
    }
    go(ctl);
    // Wait while more than half a second is queued (as long as the clip at most).
    let limit = clip.len() as u64 * 100 / rate.max(1) as u64 + 50;
    for _ in 0..limit {
        let waiting = PLAYER.lock().as_ref().map_or(0, |p| p.queue.len() as u32 / (p.rate / 1000).max(1));
        if waiting < 500 {
            break;
        }
        crate::sched::sleep(1);
    }
    let ms = clip.len() as u64 * 1000 / rate.max(1) as u64;
    if ctl == EAR {
        return alloc::format!("Played a clip on Bluetooth headphones: {} samples, {} ms.\n", clip.len(), ms);
    }
    let card = PLAYER.lock().as_ref().map(|p| (p.path.clone(), p.vendor)).unwrap_or_default();
    alloc::format!(
        "Played a clip on USB sound (port {}, {:04x}:{:04x}): {} samples, {} ms.\n",
        card.0,
        card.1 >> 16,
        card.1 & 0xFFFF,
        clip.len(),
        ms
    )
}

/// Step 797: interleaved stereo frames (left, right) at `rate`; they
/// replace whatever still waits, and the call returns at once.
pub fn play_stereo(frames: &[i16], rate: u32) -> String {
    let ctl;
    let n_in = frames.len() / 2;
    {
        let mut g = PLAYER.lock();
        let Some(p) = g.as_mut() else { return String::from("Sound: nothing to play on (SOUND tells why).\n") };
        ctl = p.ctl;
        p.queue.clear();
        let n = n_in as u64 * p.rate as u64 / rate.max(1) as u64;
        for i in 0..n {
            if p.queue.len() >= MAX_QUEUED {
                break;
            }
            let pos = i * rate as u64 * 1024 / p.rate as u64;
            let (k, frac) = ((pos / 1024) as usize, (pos % 1024) as i32);
            let at =
                |k: usize, ch: usize| frames.get(2 * k.min(n_in.saturating_sub(1)) + ch).copied().unwrap_or(0) as i32;
            let l = at(k, 0) + (at(k + 1, 0) - at(k, 0)) * frac / 1024;
            let r = at(k, 1) + (at(k + 1, 1) - at(k, 1)) * frac / 1024;
            p.queue.push_back((l as i16, r as i16));
        }
    }
    go(ctl);
    alloc::format!(
        "Playing a stereo mix on {}: {} frames, {} ms.\n",
        way(),
        n_in,
        n_in as u64 * 1000 / rate.max(1) as u64
    )
}

/// Step 1468: a moment (mono, `rate` Hz) over the frames that wait, never
/// louder than they are; what is longer than them follows. Returns at
/// once.
pub fn mix(clip: &[i16], rate: u32) -> String {
    let ctl;
    let over;
    {
        let mut g = PLAYER.lock();
        let Some(p) = g.as_mut() else { return String::from("Sound: nothing to play on (SOUND tells why).\n") };
        ctl = p.ctl;
        let n = (clip.len() as u64 * p.rate as u64 / rate.max(1) as u64) as usize;
        over = n.min(p.queue.len());
        let loud = |v: i16| (v as i32).abs();
        let music = p.queue.iter().take(over).map(|f| loud(f.0).max(loud(f.1))).max().unwrap_or(0);
        let keep = neo_sound::keep(music, clip.iter().map(|v| loud(*v)).max().unwrap_or(0));
        for i in 0..n {
            let pos = i as u64 * rate as u64 * 1024 / p.rate as u64;
            let (k, frac) = ((pos / 1024) as usize, (pos % 1024) as i32);
            let a = clip.get(k).copied().unwrap_or(0) as i32;
            let b = clip.get(k + 1).copied().unwrap_or(a as i16) as i32;
            let v = ((a + (b - a) * frac / 1024) * keep / 1024) as i16;
            match p.queue.get_mut(i) {
                Some(f) => *f = (f.0.saturating_add(v), f.1.saturating_add(v)),
                None => p.queue.push_back((v, v)),
            }
        }
    }
    go(ctl);
    alloc::format!("Played a moment on {}: {} samples, {} frames over the music.\n", way(), clip.len(), over)
}

/// Starts the stream for the quiet bed (step 1471), when a card is there.
pub fn wake() -> bool {
    let Some(ctl) = PLAYER.lock().as_ref().map(|p| p.ctl) else { return false };
    go(ctl);
    true
}

/// SOUND's lines about the USB card.
pub fn listing() -> String {
    if on_headphones() {
        let g = PLAYER.lock();
        let (rate, ms) = g.as_ref().map_or((0, 0), |p| (p.rate, p.played_ms / 1000));
        return alloc::format!(
            "Sound: Bluetooth headphones, SBC, 2 channels, {} Hz; {} ms played so far (step 628).\n",
            rate,
            ms
        );
    }
    // KEPT before PLAYER, as SOUND OUT takes them.
    let alt = PLAYER.lock().as_ref().map(|p| p.alt);
    let outs = alt.and_then(|a| KEPT.lock().as_ref().map(|k| k.found.outputs(&a))).unwrap_or(0);
    let g = PLAYER.lock();
    match g.as_ref() {
        Some(p) => alloc::format!(
            "Sound: USB card on port {} ({:04x}:{:04x}), UAC {}, {} channels, {} bits, {} Hz; {} ms played so far (step 689).\n",
            p.path,
            p.vendor >> 16,
            p.vendor & 0xFFFF,
            if p.alt.uac2 { 2 } else { 1 },
            p.alt.channels,
            p.alt.bits,
            p.rate,
            p.played_ms / 1000
        ) + &{
            let o = outs;
            if o == 0 {
                String::new()
            } else {
                alloc::format!(
                    "Sound: it plays on{}{}{} (SOUND OUT chooses, step 1389).\n",
                    if o & OUT_LINE != 0 { " the line out" } else { "" },
                    if o & OUT_FRONT != 0 { " the headphones" } else { "" },
                    if o & OUT_DIGITAL != 0 { " digital" } else { "" }
                )
            }
        },
        None => match NOTE.lock().as_ref() {
            Some(n) => alloc::format!("Sound: USB card not started: {}.\n", n),
            None => String::new(),
        },
    }
}

/// Why a USB card could not start, for SOUND.
pub fn trouble(path: &str, e: &str) {
    *NOTE.lock() = Some(alloc::format!("port {}: {}", path, e));
}

/// The endpoint a recording comes from (step 889).
struct Recorder {
    ctl: usize,
    slot: u32,
    dci: u32,
    ring: ProducerRing,
    /// One page a TRB's samples, then the ring's page.
    pages: Vec<u64>,
    alt: Alt,
    per_trb: u32,
    /// TRBs on their way: (address, which page).
    waits: VecDeque<(u64, usize)>,
    next: usize,
    /// When something last came (timer ticks).
    last: u64,
}

// The ring and pages belong to the driver; access goes through the lock.
unsafe impl Send for Recorder {}

static RECORDER: SpinLock<Option<Recorder>> = SpinLock::new(None);
/// What a program asked the USB thread for: 0 nothing, `STOP`, or an input
/// (from 1); and what came of it.
static ASKED: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
const STOP: u32 = u32::MAX;
static ANSWER: SpinLock<Option<Result<u32, &'static str>>> = SpinLock::new(None);
/// TRBs waiting for samples; the ring's page holds 255.
const REC_AHEAD: usize = 200;
const TRB_ISOCH_BEI: u32 = 1 << 9;

/// The USB inputs: the card's, then the microphones': (wTerminalType, the
/// port, whether it is the sound card).
pub fn inputs() -> Vec<(u16, String, bool)> {
    let mut all = Vec::new();
    if let Some(k) = KEPT.lock().as_ref() {
        all.extend(k.found.inputs().iter().map(|i| (i.kind, k.path.clone(), true)));
    }
    for k in MICS.lock().iter() {
        all.extend(k.found.inputs().iter().map(|i| (i.kind, k.path.clone(), false)));
    }
    all
}

/// Starts recording from USB input `k`; the rate. The USB thread does the
/// work (endpoint 0 is its own).
pub fn record(k: usize) -> Result<u32, &'static str> {
    // A recording that is just stopping goes first.
    for _ in 0..100 {
        if ASKED.load(Ordering::Acquire) == 0 {
            break;
        }
        crate::sched::sleep(1);
    }
    ANSWER.lock().take();
    ASKED.store(k as u32 + 1, Ordering::Release);
    for _ in 0..300 {
        crate::sched::sleep(1);
        if let Some(said) = ANSWER.lock().take() {
            return said;
        }
    }
    ASKED.store(0, Ordering::Release);
    Err("the USB device did not answer")
}

pub fn stop_recording() {
    ASKED.store(STOP, Ordering::Release);
}

/// The USB thread's part: starts or stops what was asked for, and gives
/// the device room for the samples to come.
pub fn record_if_asked(c: &mut Controller) {
    let asked = ASKED.load(Ordering::Acquire);
    if asked != 0 {
        // KEPT before MICS, as `inputs` counts them.
        let mut kept = KEPT.lock();
        let mut mics = MICS.lock();
        let mut all = kept.iter_mut().chain(mics.iter_mut());
        if asked == STOP {
            let on = RECORDER.lock().as_ref().map(|r| (r.ctl, r.slot));
            match on {
                Some((ctl, slot)) if ctl == c.id => {
                    if let Some(k) = all.find(|k| k.ctl == ctl && k.slot == slot) {
                        end_recording(c, k);
                    }
                    ASKED.store(0, Ordering::Release);
                }
                Some(_) => {}
                None => ASKED.store(0, Ordering::Release),
            }
        } else {
            let mut n = asked as usize - 1;
            let mut found = None;
            for k in all {
                let ins = k.found.inputs();
                if n < ins.len() {
                    found = Some((k, ins[n]));
                    break;
                }
                n -= ins.len();
            }
            match found {
                Some((k, _)) if k.ctl != c.id => {}
                Some((k, input)) => {
                    ASKED.store(0, Ordering::Release);
                    end_recording(c, k);
                    let said = begin_recording(c, k, input);
                    *ANSWER.lock() = Some(said);
                }
                None => {
                    ASKED.store(0, Ordering::Release);
                    *ANSWER.lock() = Some(Err("no such input"));
                }
            }
        }
    }
    let mut g = RECORDER.lock();
    let Some(r) = g.as_mut().filter(|r| r.ctl == c.id) else { return };
    let mut rang = false;
    while r.waits.len() < REC_AHEAD {
        let k = r.next % (r.pages.len() - 1);
        // Every interval has its event (how much came), but only each
        // eighth wakes the processor.
        let quiet = if r.next % 8 == 7 { 0 } else { TRB_ISOCH_BEI };
        let burst = (r.alt.maxp >> 11 & 3) as u32;
        let at = r.ring.push(Trb {
            param: r.pages[k],
            status: r.per_trb,
            control: TRB_ISOCH << 10 | SIA | IOC | quiet | burst << 16,
        });
        r.waits.push_back((at, k));
        r.next += 1;
        rang = true;
    }
    if rang {
        c.doorbell(r.slot, r.dci);
    }
}

fn begin_recording(c: &mut Controller, k: &mut Kept, input: Input) -> Result<u32, &'static str> {
    let a = input.alt;
    if k.speed >= 4 {
        return Err("SuperSpeed audio comes later");
    }
    if RECORDER.lock().is_some() {
        return Err("the other USB input has not stopped yet");
    }
    let rate = if a.has_48k { RATE } else { 44_100 };
    let (slot, buf, ac) = (k.slot, k.buf, k.found.ac_iface as u16);
    let put = |v: u32| unsafe { (buf as *mut u32).write_volatile(v) };
    crate::usb::control(c, &mut k.ring0.lock(), slot, (0x01, 11, a.alt as u16, a.iface as u16, 0), buf)?;
    if a.uac2 {
        for n in 0..k.found.clocks.len() {
            put(rate);
            let index = (k.found.clocks[n] as u16) << 8 | ac;
            let _ = crate::usb::control(c, &mut k.ring0.lock(), slot, (0x21, 1, 0x0100, index, 4), buf);
        }
    } else {
        put(rate);
        let _ = crate::usb::control(c, &mut k.ring0.lock(), slot, (0x22, 1, 0x0100, a.ep_in as u16, 3), buf);
    }
    if let Some((unit, pin)) = input.pick {
        put(pin as u32);
        let value = if a.uac2 { 0x0100 } else { 0 };
        let _ = crate::usb::control(c, &mut k.ring0.lock(), slot, (0x21, 1, value, (unit as u16) << 8 | ac, 1), buf);
    }
    // Unmuted, at 0 dB, as the way out is (a refusal is skipped).
    for n in 0..k.found.features.len() {
        let index = (k.found.features[n] as u16) << 8 | ac;
        for ch in 0..3u16 {
            for (value, len) in [(0x0100, 1), (0x0200, 2)] {
                put(0);
                let _ = crate::usb::control(c, &mut k.ring0.lock(), slot, (0x21, 1, value | ch, index, len), buf);
            }
        }
    }
    let dci = (a.ep_in & 0xF) as u32 * 2 + 1;
    let interval = (a.b_interval.clamp(1, 16) - 1) as u32 + if k.speed == 3 { 0 } else { 3 };
    let maxp = (a.maxp & 0x7FF) as u32;
    let burst = (a.maxp >> 11 & 3) as u32;
    let per_trb = maxp * (burst + 1);
    if per_trb == 0 || per_trb as u64 > PAGE_SIZE {
        return Err("the input's packets have a size this driver does not know");
    }
    let ring = ProducerRing::new().ok_or("no memory")?;
    let mut pages = Vec::new();
    // The samples' pages, then the ring's, then one for the input context.
    for _ in 0..REC_AHEAD + 8 {
        match zeroed_page() {
            Some(p) => pages.push(p),
            None => {
                pages.iter().copied().for_each(frame::free);
                frame::free(ring.base);
                return Err("no memory");
            }
        }
    }
    let context = pages.pop().unwrap_or(0);
    pages.push(ring.base);
    let cs = c.ctx_size;
    unsafe {
        let w = |ctx: u64, dword: u64, v: u32| ((context + ctx * cs + 4 * dword) as *mut u32).write_volatile(v);
        w(0, 1, 1 | 1 << dci);
        w(1, 0, k.slot_ctx[0] | 31 << 27);
        w(1, 1, k.slot_ctx[1]);
        w(1, 2, k.slot_ctx[2]);
        let ep = 1 + dci as u64;
        w(ep, 0, interval << 16);
        // No retries for isochronous; type 5 = Isoch IN; burst and size.
        w(ep, 1, 5 << 3 | burst << 8 | maxp << 16);
        w(ep, 2, ring.base as u32 | 1);
        w(ep, 3, (ring.base >> 32) as u32);
        w(ep, 4, per_trb | per_trb << 16);
    }
    let ok = c
        .command(Trb { param: context, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | slot << 24 })
        .is_some_and(|ev| ev.code() == crate::xhci::COMPLETION_SUCCESS);
    frame::free(context);
    if !ok {
        pages.iter().copied().for_each(frame::free);
        return Err("the USB controller refused the input's endpoint");
    }
    let last = crate::sched::TICKS.load(Ordering::Relaxed);
    *RECORDER.lock() =
        Some(Recorder { ctl: k.ctl, slot, dci, ring, pages, alt: a, per_trb, waits: VecDeque::new(), next: 0, last });
    Ok(rate)
}

/// Stops the endpoint, sets its interface back to the quiet setting and
/// lets the controller drop it; the pages go back.
fn end_recording(c: &mut Controller, k: &mut Kept) {
    let old = {
        let mut g = RECORDER.lock();
        if g.as_ref().is_some_and(|r| r.ctl == k.ctl && r.slot == k.slot) {
            g.take()
        } else {
            None
        }
    };
    let Some(r) = old else { return };
    let _ = c.command(Trb { param: 0, status: 0, control: TRB_STOP_ENDPOINT << 10 | r.dci << 16 | r.slot << 24 });
    let _ = crate::usb::control(c, &mut k.ring0.lock(), k.slot, (0x01, 11, 0, r.alt.iface as u16, 0), k.buf);
    if let Some(input) = zeroed_page() {
        unsafe {
            let w = |dword: u64, v: u32| ((input + 4 * dword) as *mut u32).write_volatile(v);
            w(0, 1 << r.dci);
            w(1, 1);
            let slot = (input + c.ctx_size) as *mut u32;
            slot.write_volatile(k.slot_ctx[0] | 31 << 27);
            slot.add(1).write_volatile(k.slot_ctx[1]);
            slot.add(2).write_volatile(k.slot_ctx[2]);
        }
        let _ = c.command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | k.slot << 24 });
        frame::free(input);
    }
    r.pages.iter().copied().for_each(frame::free);
}

/// A TRB of the recording is done: its samples go to `soundin`.
fn recorded(ctl: usize, slot: u32, dci: u32, ev: &Trb) -> bool {
    let mut g = RECORDER.lock();
    let Some(r) = g.as_mut().filter(|r| r.ctl == ctl && r.slot == slot && r.dci == dci) else { return false };
    let Some(at) = r.waits.iter().position(|w| w.0 == ev.param) else { return true };
    // Intervals the controller skipped have no event of their own.
    r.waits.drain(..at);
    let Some((_, page)) = r.waits.pop_front() else { return true };
    r.last = crate::sched::TICKS.load(Ordering::Relaxed);
    let got = (r.per_trb as usize).saturating_sub((ev.status & 0xFF_FFFF) as usize);
    if matches!(ev.code(), crate::xhci::COMPLETION_SUCCESS | COMPLETION_SHORT) {
        let bytes = unsafe { core::slice::from_raw_parts(r.pages[page] as *const u8, got) };
        crate::soundin::came(&r.alt, bytes);
    }
    true
}

/// Whether the recording's device went quiet (nothing for a second).
pub fn record_stalled(now: u64) -> bool {
    RECORDER.lock().as_ref().is_some_and(|r| now.saturating_sub(r.last) > 100)
}

/// A frame of `a`'s samples as 16-bit left and right (one channel is both).
pub fn frame16(a: &Alt, f: &[u8]) -> [i16; 2] {
    let s = a.subslot as usize;
    let one = |ch: usize| i16::from_le_bytes([f[(ch + 1) * s - 2], f[(ch + 1) * s - 1]]);
    [one(0), one((a.channels as usize - 1).min(1))]
}

/// Step 1389: a board's sound the way the Realtek USB bridges describe it
/// (two streaming interfaces, one to the back's line out through a feature
/// unit, one to the front's headphones), as descriptors; each setting must
/// lead to its own jack, and the choice must pick it.
pub fn self_test() -> bool {
    // Step 1530: 44.1 to 48 as two ranges of one rate, 96 as a third.
    let mut range = [0u8; 38];
    range[0] = 3;
    for (k, r) in [44_100u32, 48_000, 96_000].iter().enumerate() {
        range[2 + 12 * k..6 + 12 * k].copy_from_slice(&r.to_le_bytes());
        range[6 + 12 * k..10 + 12 * k].copy_from_slice(&r.to_le_bytes());
    }
    let ranges = range_rates(&range) == 0b1011;
    let mut f = Found::default();
    let descs: [&[u8]; 14] = [
        &[9, 4, 0, 0, 0, 1, 1, 0x20, 0],
        &[8, 0x24, 0x0A, 9, 3, 7, 0, 0],
        &[17, 0x24, 2, 1, 1, 1, 0, 9, 2, 3, 0, 0, 0, 0, 0, 0, 0],
        &[17, 0x24, 2, 2, 1, 1, 0, 9, 2, 3, 0, 0, 0, 0, 0, 0, 0],
        &[14, 0x24, 6, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        &[14, 0x24, 6, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        &[12, 0x24, 3, 5, 3, 6, 0, 3, 9, 0, 0, 0],
        &[12, 0x24, 3, 6, 2, 3, 0, 4, 9, 0, 0, 0],
        &[9, 4, 1, 1, 1, 1, 2, 0x20, 0],
        &[16, 0x24, 1, 1, 0, 1, 1, 0, 0, 0, 2, 3, 0, 0, 0, 0],
        &[7, 5, 0x01, 5, 0xC8, 0, 1],
        &[9, 4, 2, 1, 1, 1, 2, 0x20, 0],
        &[16, 0x24, 1, 2, 0, 1, 1, 0, 0, 0, 2, 3, 0, 0, 0, 0],
        &[7, 5, 0x02, 5, 0xC8, 0, 1],
    ];
    for d in descs {
        f.descriptor(d);
    }
    // The format type descriptors: 3 bytes a sample, 24 bits.
    for a in f.alts.iter_mut() {
        a.subslot = 3;
        a.bits = 24;
        a.has_48k = true;
    }
    let (back, front) = (f.alts.first().copied().unwrap_or_default(), f.alts.get(1).copied().unwrap_or_default());
    let mut ok = ranges && f.outputs(&back) == OUT_LINE && f.outputs(&front) == OUT_FRONT;
    let before = PREF.load(Ordering::Relaxed);
    PREF.store(OUT_FRONT, Ordering::Relaxed);
    ok &= f.best().is_some_and(|a| a.iface == 2);
    PREF.store(OUT_LINE, Ordering::Relaxed);
    ok &= f.best().is_some_and(|a| a.iface == 1);
    PREF.store(before, Ordering::Relaxed);
    // Recording: a line in (10) and a microphone (11) on one selector
    // (12), one setting with an IN endpoint; a feedback endpoint is not one.
    let descs: [&[u8]; 9] = [
        &[9, 4, 0, 0, 0, 1, 1, 0x20, 0],
        &[17, 0x24, 2, 10, 3, 6, 0, 9, 2, 3, 0, 0, 0, 0, 0, 0, 0],
        &[17, 0x24, 2, 11, 1, 2, 0, 9, 2, 3, 0, 0, 0, 0, 0, 0, 0],
        &[8, 0x24, 5, 12, 2, 10, 11, 0],
        &[12, 0x24, 3, 13, 1, 1, 0, 12, 9, 0, 0, 0],
        &[9, 4, 3, 1, 1, 1, 2, 0x20, 0],
        &[16, 0x24, 1, 13, 0, 1, 1, 0, 0, 0, 2, 3, 0, 0, 0, 0],
        &[6, 0x24, 2, 1, 3, 24],
        &[7, 5, 0x83, 5, 0x38, 1, 4],
    ];
    let mut f = Found::default();
    descs.iter().for_each(|d| f.descriptor(d));
    let ins = f.inputs();
    ok &= !f.plays()
        && ins.len() == 2
        && ins[0].kind == 0x0603
        && ins[0].pick == Some((12, 1))
        && ins[1].kind == 0x0201
        && ins[1].pick == Some((12, 2))
        && ins[0].alt.ep_in == 0x83;
    ok && ins.first().is_some_and(|i| frame16(&i.alt, &[9, 1, 2, 9, 3, 4]) == [0x0201, 0x0403])
}
