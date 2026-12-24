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
//! possible), recording, volume from Neo, 5.1 and 7.1, SuperSpeed audio.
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

const TRB_ISOCH: u32 = 5;
const TRB_CONFIGURE_ENDPOINT: u32 = 12;
const IOC: u32 = 1 << 5;
const SIA: u32 = 1 << 31;
/// Bytes kept for each TRB's samples (8 in a page).
const SLOT: u64 = 512;
const SLOTS: u64 = 256;
/// TRBs queued ahead (the ring holds 255).
const IN_FLIGHT: usize = 200;
/// The rate Neo asks for.
const RATE: u32 = 48_000;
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
    pub pcm: bool,
}

/// What `usb::setup` reads from the configuration for this driver.
#[derive(Debug, Default)]
pub struct Found {
    pub ac_iface: u8,
    pub clocks: Vec<u8>,
    pub features: Vec<u8>,
    pub alts: Vec<Alt>,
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
                    0x06 => self.features.push(d[3]),
                    _ => {}
                },
                Some((_, alt, 2, proto)) if alt > 0 => {
                    let Some(a) = self.alts.last_mut() else { return };
                    match (d[2], proto == 0x20) {
                        (1, false) if d.len() >= 7 => a.pcm = u16::from_le_bytes([d[5], d[6]]) == 1,
                        (1, true) if d.len() >= 11 => {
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
                            } else {
                                for k in 0..freqs {
                                    a.has_48k |= f(k) == RATE;
                                    a.has_44k |= f(k) == 44_100;
                                }
                            }
                        }
                        (2, true) if d.len() >= 6 && d[3] == 1 => {
                            a.subslot = d[4];
                            a.bits = d[5];
                            a.has_48k = true;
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
            _ => {}
        }
    }

    /// Whether any setting plays out (an isochronous OUT endpoint); a
    /// webcam's microphone has IN endpoints only.
    pub fn plays(&self) -> bool {
        self.alts.iter().any(|a| a.ep != 0)
    }

    /// The setting to play on: PCM with an OUT endpoint, stereo first,
    /// then 16, 24, 32 bits, at 48 kHz (44.1 kHz if that is all).
    pub fn best(&self) -> Option<Alt> {
        let ok = |a: &&Alt| a.pcm && a.ep != 0 && matches!(a.subslot, 2..=4) && (a.has_48k || a.has_44k);
        let score = |a: &Alt| (if a.channels == 2 { 0 } else { 10 }) + a.subslot as u32 + if a.has_48k { 0 } else { 5 };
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
    /// Samples waiting (mono, at `rate`) and the side each plays on.
    queue: VecDeque<(i16, u8)>,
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
/// What the last attempt to start a card said, for SOUND.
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
    // SET_INTERFACE: the streaming setting.
    control(c, ring0, (0x01, 11, a.alt as u16, a.iface as u16, 0))?;
    let rate = if a.has_48k { RATE } else { 44_100 };
    let put = |v: u32| unsafe { (buf as *mut u32).write_volatile(v) };
    // The rate: UAC 2 asks every clock source (SET_CUR, sampling frequency
    // control 1); UAC 1 sets it on the endpoint (3 bytes).
    if a.uac2 {
        for &clock in &found.clocks {
            put(rate);
            let _ = control(c, ring0, (0x21, 1, 0x0100, (clock as u16) << 8 | found.ac_iface as u16, 4));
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
        return Err("the endpoint's packets are too small for 48 kHz stereo");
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
    if let Some(old) = PLAYER.lock().replace(p) {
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
    PLAYER.lock().is_some()
}

/// The card was pulled out: its memory goes back.
pub fn forget(ctl: usize, slots: &[u32]) {
    let mut p = PLAYER.lock();
    if p.as_ref().is_some_and(|p| p.ctl == ctl && slots.contains(&p.slot)) {
        if let Some(old) = p.take() {
            free(old);
        }
    }
}

/// An event of the card's endpoint (true: it was ours).
pub fn event(ctl: usize, slot: u32, dci: u32, ev: &Trb) -> bool {
    let mut g = PLAYER.lock();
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
}

/// Queues TRBs while there are samples and room (the USB thread calls it
/// after each round of events, and `play` after adding samples).
pub fn feed(c: &mut Controller) {
    let mut g = PLAYER.lock();
    let Some(p) = g.as_mut().filter(|p| p.ctl == c.id) else { return };
    // Lost interrupts must not stop the sound: what is older than the
    // ring's length is done for sure.
    if p.marks.is_empty() {
        p.done = p.pushed;
    }
    let frame_bytes = p.alt.channels as usize * p.alt.subslot as usize;
    let mut rang = false;
    while ((p.pushed - p.done) as usize) < IN_FLIGHT && !p.queue.is_empty() {
        p.acc += p.rate as u64 * p.interval_us as u64;
        let frames = (p.acc / 1_000_000) as usize;
        p.acc %= 1_000_000;
        let k = p.pushed % SLOTS;
        let at = p.pages[(k * SLOT / PAGE_SIZE) as usize] + k * SLOT % PAGE_SIZE;
        let out = unsafe { core::slice::from_raw_parts_mut(at as *mut u8, SLOT as usize) };
        for f in 0..frames {
            let (s, side) = p.queue.pop_front().unwrap_or((0, 0));
            for ch in 0..p.alt.channels as usize {
                let on = match side {
                    1 => ch % 2 == 0,
                    2 => ch % 2 == 1,
                    _ => true,
                };
                let v = if on { s as i32 } else { 0 };
                let o = f * frame_bytes + ch * p.alt.subslot as usize;
                let wide = (v << 16).to_le_bytes();
                match p.alt.subslot {
                    2 => out[o..o + 2].copy_from_slice(&(v as i16).to_le_bytes()),
                    3 => out[o..o + 3].copy_from_slice(&wide[1..4]),
                    _ => out[o..o + 4].copy_from_slice(&wide),
                }
            }
        }
        let last = p.queue.is_empty();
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
    if rang {
        c.doorbell(p.slot, p.dci);
    }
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
            p.queue.push_back(((a + (b - a) * frac / 1024) as i16, side));
        }
    }
    crate::xhci::with_id(ctl, feed);
    // Wait while more than half a second is queued (as long as the clip at most).
    let limit = clip.len() as u64 * 100 / rate.max(1) as u64 + 50;
    for _ in 0..limit {
        let waiting = PLAYER.lock().as_ref().map_or(0, |p| p.queue.len() as u32 / (p.rate / 1000).max(1));
        if waiting < 500 {
            break;
        }
        crate::sched::sleep(1);
    }
    let card = PLAYER.lock().as_ref().map(|p| (p.path.clone(), p.vendor)).unwrap_or_default();
    alloc::format!(
        "Played a clip on USB sound (port {}, {:04x}:{:04x}): {} samples, {} ms.\n",
        card.0,
        card.1 >> 16,
        card.1 & 0xFFFF,
        clip.len(),
        clip.len() as u64 * 1000 / rate.max(1) as u64
    )
}

/// SOUND's lines about the USB card.
pub fn listing() -> String {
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
        ),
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
