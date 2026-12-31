//! Sound, the first slice (step 146): an Intel High Definition Audio
//! controller (PCI class 04/03), the sound most PCs have, the Threadripper's
//! WRX80 board too.
//!
//! Like the NVMe disk it is a bootstrap driver in the kernel, and it works
//! in the simplest way: verbs go to the codecs through the command ring
//! (CORB) and answers come back through the response ring (RIRB), both by
//! polling; one output stream plays a buffer from memory in a loop and is
//! stopped after the sound's time. It finds the way out in each codec by
//! itself: an output pin (line out, speaker or headphones, in that order)
//! and the converter (DAC) behind it, through mixers and selectors.
//!
//! Later (Sonic Weapon, docs/MUSIC.md): interrupts, many streams, the mixer
//! in a user-mode service, ALSA in the Linux box, then PipeWire.
//! Inspired by: AHI (Amiga, 1996), ALSA (Linux, 1998), the Intel HD Audio
//! specification (2004).

use crate::mem::{frame, PAGE_SIZE};
use crate::pci;
use crate::sync::SpinLock;
use alloc::string::String;
use core::fmt::Write;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};

// Controller registers (HD Audio specification 1.0a, section 3.3).
const GCAP: usize = 0x00;
const GCTL: usize = 0x08;
const STATESTS: usize = 0x0E;
const CORBLBASE: usize = 0x40;
const CORBUBASE: usize = 0x44;
const CORBWP: usize = 0x48;
const CORBRP: usize = 0x4A;
const CORBCTL: usize = 0x4C;
const CORBSIZE: usize = 0x4E;
const RIRBLBASE: usize = 0x50;
const RIRBUBASE: usize = 0x54;
const RIRBWP: usize = 0x58;
const RINTCNT: usize = 0x5A;
const RIRBCTL: usize = 0x5C;
const RIRBSIZE: usize = 0x5E;
/// The stream descriptors start here, input streams first.
const SD_BASE: usize = 0x80;
const SD_SIZE: usize = 0x20;
// A stream descriptor's registers.
const SD_CTL: usize = 0x00;
const SD_STS: usize = 0x03;
/// Where in the buffer the chip reads now (bytes).
const SD_LPIB: usize = 0x04;
const SD_CBL: usize = 0x08;
const SD_LVI: usize = 0x0C;
const SD_FMT: usize = 0x12;
const SD_BDPL: usize = 0x18;
const SD_BDPU: usize = 0x1C;

// Verbs (section 7.3).
const GET_PARAMETER: u32 = 0xF00;
const GET_CONNECTION_LIST: u32 = 0xF02;
const SET_CONNECTION_SELECT: u32 = 0x701;
const SET_POWER_STATE: u32 = 0x705;
const SET_STREAM_CHANNEL: u32 = 0x706;
const SET_PIN_CONTROL: u32 = 0x707;
const SET_EAPD: u32 = 0x70C;
const GET_CONFIG_DEFAULT: u32 = 0xF1C;
/// The 4-bit verbs, with a 16-bit payload.
const SET_FORMAT: u32 = 0x2;
const SET_AMP: u32 = 0x3;
// Parameters.
const P_VENDOR: u32 = 0x00;
const P_NODES: u32 = 0x04;
const P_GROUP_TYPE: u32 = 0x05;
const P_WIDGET_CAPS: u32 = 0x09;
const P_PIN_CAPS: u32 = 0x0C;
const P_CONNECTIONS: u32 = 0x0E;
const P_OUT_AMP: u32 = 0x12;
const P_IN_AMP: u32 = 0x0D;
/// The rates and sample sizes a converter takes (section 7.3.4.7).
const P_PCM: u32 = 0x0A;
const GET_PIN_SENSE: u32 = 0xF09;
// Digital (HDMI and DisplayPort) verbs.
const SET_DIGI_CONVERT_1: u32 = 0x70D;
const SET_CVT_CHAN_COUNT: u32 = 0x72D;
const SET_HDMI_DIP_INDEX: u32 = 0x730;
const SET_HDMI_DIP_DATA: u32 = 0x731;
const SET_HDMI_DIP_XMIT: u32 = 0x732;
const SET_DEVICE_SEL: u32 = 0x735;
/// Intel's vendor verbs: bit 0 shows the 2nd and 3rd pins and converters.
const INTEL_GET_VENDOR: u32 = 0xF81;
const INTEL_SET_VENDOR: u32 = 0x781;
/// A pin's kind for HDMI or DisplayPort, with a monitor seen behind it
/// (5) or not (6), after the analog kinds 0 to 2.
const KIND_HDMI: u32 = 5;

// Widget types (bits 20 to 23 of the widget capabilities).
const W_OUTPUT: u32 = 0;
const W_INPUT: u32 = 1;
const W_MIXER: u32 = 2;
const W_SELECTOR: u32 = 3;
const W_PIN: u32 = 4;

/// The highest rate the Studio profile plays at for now (step 331): one
/// second of it, 24 bits in 32-bit containers, fits the buffer; 192 kHz
/// comes with the ring of buffers that refills (later in Sonic Weapon).
const STUDIO_MAX_RATE: usize = 96_000;
/// The sound buffer: one second at the highest rate, 8 bytes a frame (two
/// 32-bit samples), in whole pages.
const BUFFER_PAGES: usize = (STUDIO_MAX_RATE * 8).div_ceil(PAGE_SIZE as usize);

/// The two profiles of Sonic Weapon (step 331, docs/MUSIC.md M8).
/// Everyday: 48 kHz, 16 bits, what every codec plays. Studio: the best
/// mode the converters share, found by asking them.
#[derive(Clone, Copy, PartialEq)]
pub enum Profile {
    Everyday,
    Studio,
}

/// A stream format: rate, bits per sample (16, 20 or 24) and the format
/// word the controller and the converter take.
#[derive(Clone, Copy)]
struct Mode {
    rate: usize,
    bits: u32,
}

impl Mode {
    const EVERYDAY: Mode = Mode { rate: 48_000, bits: 16 };

    /// The format word (section 3.7.1): base 48 kHz, its multiple, bits,
    /// two channels.
    fn word(self) -> u16 {
        let mult: u16 = match self.rate {
            192_000 => 3,
            96_000 | 88_200 => 1,
            _ => 0,
        };
        // Bit 14: the 44.1 kHz family (step 1530).
        let base: u16 = u16::from(self.rate % 44_100 == 0);
        let bits: u16 = match self.bits {
            24 => 3,
            20 => 2,
            _ => 1,
        };
        base << 14 | mult << 11 | bits << 4 | 1
    }

    /// Bytes a frame: two 16-bit samples, or two 32-bit containers.
    fn frame_bytes(self) -> usize {
        if self.bits > 16 {
            8
        } else {
            4
        }
    }
}

/// The best mode a set of PCM capabilities allows (rates in bits 0 to 11,
/// sizes in bits 16 to 20), up to `max_rate`.
fn best_mode(pcm: u32, max_rate: usize) -> Mode {
    let rate = [(10, 192_000), (8, 96_000), (6, 48_000)]
        .iter()
        .find(|&&(bit, r)| pcm & 1 << bit != 0 && r <= max_rate)
        .map_or(48_000, |&(_, r)| r);
    let bits = [(19, 24), (18, 20), (17, 16)].iter().find(|&&(bit, _)| pcm & 1 << bit != 0).map_or(16, |&(_, b)| b);
    Mode { rate, bits }
}
/// Step 1530: the mode for music at `rate` with `bits`: the file's own
/// when the converters play it, else 48 kHz.
fn music_mode(pcm: u32, rate: u32, bits: u32) -> Mode {
    let has = |bit: u32| pcm & 1 << bit != 0;
    let own = [(5, 44_100), (6, 48_000), (7, 88_200), (8, 96_000)].iter().any(|&(b, r)| r == rate && has(b));
    let rate = if own { rate as usize } else { 48_000 };
    Mode { rate, bits: if bits > 16 && has(19) { 24 } else { 16 } }
}

/// The stream number the output stream and the converter share.
const STREAM: u32 = 1;
/// The stream number of a recording (step 889).
const IN_STREAM: u32 = 2;
/// The recording's ring: 1.36 seconds of 48 kHz, 16-bit stereo.
const IN_PAGES: usize = 64;
pub const IN_BYTES: usize = IN_PAGES * PAGE_SIZE as usize;

/// A way in (step 889): the converter first, the pin last.
#[derive(Clone, Copy)]
struct WayIn {
    codec: u32,
    nodes: [u8; 6],
    select: [u8; 6],
    len: usize,
    /// The pin's kind: 0x8 line in, 0xA microphone; and where it sits
    /// (the low bits of its location: 1 the back, 2 the front).
    kind: u32,
    place: u32,
}

/// The way out found in one codec: the converter and the nodes from it to
/// the pin, pin first.
#[derive(Clone, Copy)]
struct Path {
    codec: u32,
    nodes: [u8; 6],
    /// Which connection each node takes to the next one (the pin's to the
    /// node behind it, and so on).
    select: [u8; 6],
    len: usize,
    /// The pin's kind: 0 line out, 1 speaker, 2 headphones, 5 HDMI or
    /// DisplayPort with a monitor, 6 the same with none seen (step 1274).
    kind: u32,
}

pub struct Hda {
    regs: usize,
    corb: u64,
    rirb: u64,
    corb_entries: usize,
    rirb_entries: usize,
    rirb_read: usize,
    /// The first output stream descriptor.
    out_sd: usize,
    /// The buffer descriptor list and the sound buffer.
    bdl: u64,
    buffer: u64,
    pci_id: u32,
    codecs: [u32; 4],
    codec_count: usize,
    /// The codecs the controller saw after its reset (STATESTS), one bit
    /// each.
    present: u16,
    /// Every way out found, the best first: line out (rear green), speaker,
    /// headphones (front). All of them play at once, so the sound comes
    /// out wherever the speakers or headphones are plugged in.
    paths: [Option<Path>; 4],
    /// The ways in, the input streams the controller has, and the ring a
    /// recording fills (kept once it was needed).
    ins: [Option<WayIn>; 4],
    in_streams: usize,
    in_bdl: u64,
    in_ring: u64,
    /// What every converter on a way out can play (the PCM capabilities
    /// they share), step 331.
    pcm: u32,
    profile: Profile,
    /// The mode while music plays (step 1530).
    music: Option<Mode>,
}

fn reg8(regs: usize, off: usize) -> u8 {
    unsafe { read_volatile((regs + off) as *const u8) }
}
fn reg16(regs: usize, off: usize) -> u16 {
    unsafe { read_volatile((regs + off) as *const u16) }
}
fn reg32(regs: usize, off: usize) -> u32 {
    unsafe { read_volatile((regs + off) as *const u32) }
}
fn set8(regs: usize, off: usize, v: u8) {
    unsafe { write_volatile((regs + off) as *mut u8, v) }
}
fn set16(regs: usize, off: usize, v: u16) {
    unsafe { write_volatile((regs + off) as *mut u16, v) }
}
fn set32(regs: usize, off: usize, v: u32) {
    unsafe { write_volatile((regs + off) as *mut u32, v) }
}

/// Waits until `done` holds, `us` microseconds at most. Each round waits a
/// real microsecond (port 0x80), so the time holds on fast processors too:
/// counting bare spins waited far too little on the Threadripper, and the
/// codecs had not said they were there yet (S-154 test, "no codec
/// answered").
fn wait(us: u64, mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..us.max(1) {
        if done() {
            return true;
        }
        crate::arch::delay_us(1);
    }
    done()
}

/// Writes a cache line out to RAM, for a controller that does not look into
/// the processor's caches (no snoop).
fn flush_line(addr: u64) {
    unsafe { core::arch::asm!("clflush [{}]", in(reg) addr, options(nostack)) };
    fence(Ordering::SeqCst);
}

/// What Linux does for these chipsets before using the controller: AMD and
/// ATI need snooping switched on in their own register (0x42), Intel's
/// traffic class select (0x44) cleared and "no snoop" (0x78 bit 11) off.
fn chipset_setup(f: &pci::Function) {
    let vendor = f.id & 0xFFFF;
    if vendor == 0x1022 || vendor == 0x1002 {
        let v = f.read(0x40);
        let b = (v >> 16 & 0xFF) & !0x07 | 0x02;
        f.write(0x40, v & !(0xFF << 16) | b << 16);
    } else if vendor == 0x8086 {
        let v = f.read(0x44);
        f.write(0x44, v & !0x07);
        let d = f.read(0x78);
        f.write(0x78, d & !(1 << 11));
    }
}

fn zeroed_pages(n: usize) -> Result<u64, &'static str> {
    let p = if n == 1 { frame::alloc() } else { frame::alloc_contiguous(n) }.ok_or("no memory for sound")?;
    unsafe { (p as *mut u8).write_bytes(0, n * PAGE_SIZE as usize) };
    Ok(p)
}

impl Hda {
    fn init(f: pci::Function, tries: u32) -> Result<Hda, &'static str> {
        // Memory and bus mastering; snooping on, so the controller's DMA
        // sees what the processor wrote (AMD's controller on the WRX80
        // needs it switched on, as Linux does).
        f.enable(0x6);
        chipset_setup(&f);
        let bar = f.mem_bar(0).ok_or("no register block")?;
        let regs = pci::map(bar)?;
        // The rings stop before the reset, as the specification asks.
        set8(regs, CORBCTL, 0);
        set8(regs, RIRBCTL, 0);
        wait(1_000, || reg8(regs, CORBCTL) & 2 == 0 && reg8(regs, RIRBCTL) & 2 == 0);
        // Into reset and out of it again, so every codec starts fresh.
        set16(regs, STATESTS, 0x7FFF);
        set32(regs, GCTL, reg32(regs, GCTL) & !1);
        if !wait(100_000, || reg32(regs, GCTL) & 1 == 0) {
            return Err("the controller did not enter reset");
        }
        // At least 100 us in reset (the specification), more on a retry.
        crate::arch::delay_us(200 * tries as u64);
        set32(regs, GCTL, reg32(regs, GCTL) | 1);
        if !wait(100_000, || reg32(regs, GCTL) & 1 == 1) {
            return Err("the controller did not leave reset");
        }
        // Codecs say they are there within 521 us after the reset; Linux
        // waits a millisecond, then some more for slow ones.
        crate::arch::delay_us(1_000 * tries as u64);
        wait(100_000, || reg16(regs, STATESTS) & 0x7FFF != 0);
        crate::arch::delay_us(1_000);
        let present = reg16(regs, STATESTS) & 0x7FFF;
        let gcap = reg16(regs, GCAP);
        let inputs = (gcap >> 8 & 0xF) as usize;
        let outputs = (gcap >> 12 & 0xF) as usize;
        if outputs == 0 {
            return Err("no output stream");
        }
        let mut hda = Hda {
            regs,
            corb: zeroed_pages(1)?,
            rirb: zeroed_pages(1)?,
            corb_entries: 0,
            rirb_entries: 0,
            rirb_read: 0,
            out_sd: SD_BASE + inputs * SD_SIZE,
            bdl: zeroed_pages(1)?,
            buffer: zeroed_pages(BUFFER_PAGES)?,
            pci_id: f.id,
            codecs: [0; 4],
            codec_count: 0,
            present,
            paths: [None; 4],
            ins: [None; 4],
            in_streams: inputs,
            in_bdl: 0,
            in_ring: 0,
            pcm: u32::MAX,
            profile: Profile::Everyday,
            music: None,
        };
        hda.start_rings()?;
        // The codecs the controller saw; if it saw none (some boards clear
        // the bits), the first four addresses are asked anyway.
        let ask = if present != 0 { present } else { 0x000F };
        for cad in 0..15u32 {
            if ask & (1 << cad) == 0 || hda.codec_count == hda.codecs.len() {
                continue;
            }
            let Some(vendor) = hda.verb(cad, 0, GET_PARAMETER, P_VENDOR) else { continue };
            if vendor == 0 || vendor == 0xFFFF_FFFF {
                continue;
            }
            hda.codecs[hda.codec_count] = vendor;
            hda.codec_count += 1;
            if vendor >> 16 == 0x8086 {
                hda.intel_all_pins(cad, vendor);
            }
            hda.find_paths(cad);
            if inputs != 0 {
                hda.find_ins(cad);
            }
        }
        if hda.codec_count == 0 {
            return Err(if present == 0 {
                "no codec answered (none reported after the reset)"
            } else {
                "no codec answered"
            });
        }
        for p in hda.paths.into_iter().flatten() {
            // What the converter takes; a converter that says nothing
            // leaves it to its function group (node 1 on most codecs).
            let dac = p.nodes[p.len - 1] as u32;
            let mut pcm = hda.param(p.codec, dac, P_PCM);
            if pcm == 0 {
                pcm = hda.param(p.codec, 1, P_PCM);
            }
            if pcm == 0 {
                pcm = 1 << 6 | 1 << 17;
            }
            hda.pcm &= pcm;
            hda.open_path(p);
        }
        if hda.pcm == u32::MAX {
            hda.pcm = 1 << 6 | 1 << 17;
        }
        Ok(hda)
    }

    /// Whether a way out to analog speakers or headphones was found.
    fn has_out(&self) -> bool {
        self.paths[0].is_some()
    }

    /// The command and response rings, 256 entries each where the
    /// controller has them (otherwise 16 or 2).
    fn start_rings(&mut self) -> Result<(), &'static str> {
        let r = self.regs;
        set8(r, CORBCTL, 0);
        set8(r, RIRBCTL, 0);
        wait(10_000, || reg8(r, CORBCTL) & 2 == 0 && reg8(r, RIRBCTL) & 2 == 0);
        let pick = |caps: u8| -> (u8, usize) {
            if caps & 0x40 != 0 {
                (2, 256)
            } else if caps & 0x20 != 0 {
                (1, 16)
            } else {
                (0, 2)
            }
        };
        let (corb_code, corb_n) = pick(reg8(r, CORBSIZE));
        let (rirb_code, rirb_n) = pick(reg8(r, RIRBSIZE));
        set8(r, CORBSIZE, reg8(r, CORBSIZE) & !3 | corb_code);
        set8(r, RIRBSIZE, reg8(r, RIRBSIZE) & !3 | rirb_code);
        self.corb_entries = corb_n;
        self.rirb_entries = rirb_n;
        set32(r, CORBLBASE, self.corb as u32);
        set32(r, CORBUBASE, (self.corb >> 32) as u32);
        set32(r, RIRBLBASE, self.rirb as u32);
        set32(r, RIRBUBASE, (self.rirb >> 32) as u32);
        // The read pointer is reset by setting bit 15 and clearing it.
        set16(r, CORBRP, 1 << 15);
        wait(10_000, || reg16(r, CORBRP) & 1 << 15 != 0);
        set16(r, CORBRP, 0);
        wait(10_000, || reg16(r, CORBRP) & 1 << 15 == 0);
        set16(r, CORBWP, 0);
        set16(r, RIRBWP, 1 << 15);
        set16(r, RINTCNT, 0xFF);
        self.rirb_read = 0;
        set8(r, CORBCTL, 2);
        set8(r, RIRBCTL, 2);
        if !wait(10_000, || reg8(r, CORBCTL) & 2 != 0) {
            return Err("the command ring did not start");
        }
        Ok(())
    }

    /// Sends one verb to node `nid` of codec `cad` and waits for its answer.
    /// `verb` is a 12-bit verb with an 8-bit payload, or a 4-bit one with a
    /// 16-bit payload.
    fn verb(&mut self, cad: u32, nid: u32, verb: u32, payload: u32) -> Option<u32> {
        let word = if verb <= 0xF {
            cad << 28 | nid << 20 | verb << 16 | payload & 0xFFFF
        } else {
            cad << 28 | nid << 20 | verb << 8 | payload & 0xFF
        };
        let r = self.regs;
        let wp = (reg16(r, CORBWP) as usize & 0xFF) + 1;
        let wp = wp % self.corb_entries.max(1);
        let slot = unsafe { (self.corb as *mut u32).add(wp) };
        unsafe { write_volatile(slot, word) };
        flush_line(slot as u64);
        set16(r, CORBWP, wp as u16);
        // The answer is in when the response ring's write pointer moves.
        // Every response that came is read: an unsolicited one (a jack
        // plugged in) is passed over, and the pointer can never get out of
        // step.
        let n = self.rirb_entries.max(1);
        for _ in 0..50_000 {
            let now = reg16(r, RIRBWP) as usize & 0xFF;
            if now == self.rirb_read {
                crate::arch::delay_us(1);
                continue;
            }
            let mut answer = None;
            while self.rirb_read != now {
                self.rirb_read = (self.rirb_read + 1) % n;
                let at = unsafe { (self.rirb as *const u32).add(2 * self.rirb_read) };
                flush_line(at as u64);
                // Each response is 8 bytes: the answer, then which codec
                // sent it (bits 0-3) and whether it was unsolicited (bit 4).
                let (value, ext) = unsafe { (read_volatile(at), read_volatile(at.add(1))) };
                if ext & 0x10 == 0 && ext & 0xF == cad {
                    answer = Some(value);
                }
            }
            set8(r, 0x5D, 0x05); // RIRBSTS: response and overrun seen
            if answer.is_some() {
                return answer;
            }
        }
        None
    }

    fn param(&mut self, cad: u32, nid: u32, p: u32) -> u32 {
        self.verb(cad, nid, GET_PARAMETER, p).unwrap_or(0)
    }

    /// The nodes that node `nid` takes its sound from, in order.
    fn connections(&mut self, cad: u32, nid: u32, out: &mut [u8; 16]) -> usize {
        let len = self.param(cad, nid, P_CONNECTIONS);
        let long = len & 0x80 != 0;
        let n = (len & 0x7F) as usize;
        let per = if long { 2 } else { 4 };
        let mut got = 0;
        let mut i = 0;
        while i < n && got < out.len() {
            let word = self.verb(cad, nid, GET_CONNECTION_LIST, i as u32).unwrap_or(0);
            for k in 0..per {
                if i + k >= n || got >= out.len() {
                    break;
                }
                let e = if long { word >> (16 * k) & 0xFFFF } else { word >> (8 * k) & 0xFF };
                // A range (bit 15 or 7) is rare on output paths: taken as one.
                out[got] = (e & 0x7F) as u8;
                got += 1;
            }
            i += per;
        }
        got
    }

    fn widget_type(&mut self, cad: u32, nid: u32) -> u32 {
        self.param(cad, nid, P_WIDGET_CAPS) >> 20 & 0xF
    }

    /// Finds every analog output pin of codec `cad` with a converter
    /// behind it and adds them to the controller's ways out, best first.
    fn find_paths(&mut self, cad: u32) {
        let nodes = self.param(cad, 0, P_NODES);
        let (first, count) = (nodes >> 16 & 0xFF, nodes & 0xFF);
        for g in first..first + count {
            if self.param(cad, g, P_GROUP_TYPE) & 0xFF != 1 {
                continue; // not the audio function group
            }
            let _ = self.verb(cad, g, SET_POWER_STATE, 0);
            let widgets = self.param(cad, g, P_NODES);
            let (wfirst, wcount) = (widgets >> 16 & 0xFF, widgets & 0xFF);
            for nid in wfirst..wfirst + wcount {
                if self.widget_type(cad, nid) != W_PIN {
                    continue;
                }
                if self.param(cad, nid, P_PIN_CAPS) & 0x10 == 0 {
                    continue; // cannot send sound out
                }
                let config = self.verb(cad, nid, GET_CONFIG_DEFAULT, 0).unwrap_or(0);
                let caps = self.param(cad, nid, P_PIN_CAPS);
                let mut kind = config >> 20 & 0xF;
                // Connectivity 1: nothing is connected to this pin.
                if config >> 30 == 1 {
                    continue;
                }
                // Step 1274: an HDMI or DisplayPort pin (caps bits 7, 24);
                // a monitor seen behind it sorts it first among them.
                let digital = caps & (1 << 7 | 1 << 24) != 0;
                if digital && !crate::hdmiaudio::allowed() {
                    continue; // HDMI sound is off for now (owner, 2026-12-27)
                }
                if digital && matches!(kind, 4 | 5 | 6) {
                    let seen = self.verb(cad, nid, GET_PIN_SENSE, 0).unwrap_or(0) & 1 << 31 != 0;
                    kind = if seen { KIND_HDMI } else { KIND_HDMI + 1 };
                } else if kind > 2 {
                    continue;
                }
                let mut path = Path { codec: cad, nodes: [0; 6], select: [0; 6], len: 1, kind };
                path.nodes[0] = nid as u8;
                if self.walk(&mut path) {
                    self.add_path(path);
                }
            }
        }
    }

    /// Finds the microphone and line-in pins of codec `cad` that a
    /// converter can listen to (step 889).
    fn find_ins(&mut self, cad: u32) {
        let nodes = self.param(cad, 0, P_NODES);
        let (first, count) = (nodes >> 16 & 0xFF, nodes & 0xFF);
        for g in first..first + count {
            if self.param(cad, g, P_GROUP_TYPE) & 0xFF != 1 {
                continue;
            }
            let widgets = self.param(cad, g, P_NODES);
            let (wfirst, wcount) = (widgets >> 16 & 0xFF, widgets & 0xFF);
            for pin in wfirst..wfirst + wcount {
                // A pin that can take sound in (caps bit 5).
                if self.widget_type(cad, pin) != W_PIN || self.param(cad, pin, P_PIN_CAPS) & 0x20 == 0 {
                    continue;
                }
                let config = self.verb(cad, pin, GET_CONFIG_DEFAULT, 0).unwrap_or(0);
                let (kind, place) = (config >> 20 & 0xF, config >> 24 & 0xF);
                if config >> 30 == 1 || !matches!(kind, 0x8 | 0xA) {
                    continue;
                }
                for adc in wfirst..wfirst + wcount {
                    // An analog input converter (caps bit 9 is digital).
                    let caps = self.param(cad, adc, P_WIDGET_CAPS);
                    if caps >> 20 & 0xF != W_INPUT || caps & 1 << 9 != 0 {
                        continue;
                    }
                    let mut way = WayIn { codec: cad, nodes: [0; 6], select: [0; 6], len: 1, kind, place };
                    way.nodes[0] = adc as u8;
                    if self.walk_in(&mut way, pin as u8) {
                        if let Some(free) = self.ins.iter_mut().find(|w| w.is_none()) {
                            *free = Some(way);
                        }
                        break;
                    }
                }
            }
        }
    }

    /// Follows connections from the way's last node to `pin`.
    fn walk_in(&mut self, way: &mut WayIn, pin: u8) -> bool {
        if way.len == way.nodes.len() {
            return false;
        }
        let mut list = [0u8; 16];
        let n = self.connections(way.codec, way.nodes[way.len - 1] as u32, &mut list);
        for (k, &next) in list[..n].iter().enumerate() {
            if next != pin
                && (!matches!(self.widget_type(way.codec, next as u32), W_MIXER | W_SELECTOR)
                    || way.nodes[..way.len].contains(&next))
            {
                continue;
            }
            way.select[way.len - 1] = k as u8;
            way.nodes[way.len] = next;
            way.len += 1;
            if next == pin || self.walk_in(way, pin) {
                return true;
            }
            way.len -= 1;
        }
        false
    }

    /// Opens a way in: power, connections, amplifiers at 0 dB (20 dB more
    /// for a microphone, where the pin has it), the other inputs of a
    /// mixer quiet, the microphone's supply on.
    fn open_in(&mut self, w: WayIn) {
        let cad = w.codec;
        for i in 0..w.len {
            let nid = w.nodes[i] as u32;
            let _ = self.verb(cad, nid, SET_POWER_STATE, 0);
            let caps = self.param(cad, nid, P_IN_AMP);
            let (zero, steps) = (caps & 0x7F, caps >> 8 & 0x7F);
            if i + 1 == w.len {
                let boost = if w.kind == 0xA { (zero + 2).min(steps) } else { zero };
                let _ = self.verb(cad, nid, SET_AMP, 0x7000 | boost);
                continue;
            }
            let _ = self.verb(cad, nid, SET_CONNECTION_SELECT, w.select[i] as u32);
            if self.widget_type(cad, nid) == W_MIXER {
                let mut list = [0u8; 16];
                for k in 0..self.connections(cad, nid, &mut list) as u32 {
                    let _ = self.verb(cad, nid, SET_AMP, 0x7000 | k << 8 | 0x80);
                }
            }
            let _ = self.verb(cad, nid, SET_AMP, 0x7000 | (w.select[i] as u32) << 8 | zero);
            // One amplifier for all inputs answers to index 0.
            if self.widget_type(cad, nid) == W_INPUT {
                let _ = self.verb(cad, nid, SET_AMP, 0x7000 | zero);
            }
            // An output amplifier on the way (caps bit 2), if there is one.
            if self.param(cad, nid, P_WIDGET_CAPS) & 1 << 2 != 0 {
                let out = self.param(cad, nid, P_OUT_AMP) & 0x7F;
                let _ = self.verb(cad, nid, SET_AMP, 0xB000 | out);
            }
        }
        let pin = w.nodes[w.len - 1] as u32;
        // The supply a microphone needs: 80 %, or 50 %, as the pin can.
        let vref = self.param(cad, pin, P_PIN_CAPS) >> 8 & 0xFF;
        let supply = match w.kind {
            0xA if vref & 1 << 4 != 0 => 4,
            0xA if vref & 1 << 1 != 0 => 1,
            _ => 0,
        };
        let _ = self.verb(cad, pin, SET_PIN_CONTROL, 0x20 | supply);
        let adc = w.nodes[0] as u32;
        let _ = self.verb(cad, adc, SET_FORMAT, Mode::EVERYDAY.word() as u32);
        let _ = self.verb(cad, adc, SET_STREAM_CHANNEL, IN_STREAM << 4);
    }

    /// Starts the first input stream into the ring; its registers and the
    /// ring's address.
    fn start_in(&mut self, k: usize) -> Result<(usize, u64), &'static str> {
        let way = self.ins.get(k).copied().flatten().ok_or("no such input")?;
        if self.in_streams == 0 {
            return Err("the controller has no input stream");
        }
        if self.in_ring == 0 {
            self.in_bdl = zeroed_pages(1)?;
            self.in_ring = zeroed_pages(IN_PAGES)?;
        }
        self.open_in(way);
        let sd = self.regs + SD_BASE;
        stop_stream(sd, 0);
        set8(sd, SD_CTL, 1);
        wait(10_000, || reg8(sd, SD_CTL) & 1 == 1);
        set8(sd, SD_CTL, 0);
        wait(10_000, || reg8(sd, SD_CTL) & 1 == 0);
        let half = (IN_BYTES / 2) as u32;
        unsafe {
            let bdl = self.in_bdl as *mut u32;
            for k in 0..2u32 {
                let at = self.in_ring + (k * half) as u64;
                bdl.add(4 * k as usize).write_volatile(at as u32);
                bdl.add(4 * k as usize + 1).write_volatile((at >> 32) as u32);
                bdl.add(4 * k as usize + 2).write_volatile(half);
                bdl.add(4 * k as usize + 3).write_volatile(0);
            }
        }
        fence(Ordering::SeqCst);
        set32(sd, SD_BDPL, self.in_bdl as u32);
        set32(sd, SD_BDPU, (self.in_bdl >> 32) as u32);
        set32(sd, SD_CBL, IN_BYTES as u32);
        set16(sd, SD_LVI, 1);
        set16(sd, SD_FMT, Mode::EVERYDAY.word());
        set8(sd, SD_STS, 0x1C);
        set8(sd, SD_CTL + 2, (IN_STREAM << 4) as u8);
        set8(sd, SD_CTL, 2);
        Ok((sd, self.in_ring))
    }

    /// Keeps `p` among the ways out, sorted by kind; the last is dropped
    /// when all four places are taken by better ones.
    fn add_path(&mut self, p: Path) {
        let mut at = self.paths.iter().position(|q| q.is_none_or(|q| p.kind < q.kind)).unwrap_or(self.paths.len());
        if at == self.paths.len() {
            return;
        }
        let mut carry = Some(p);
        while at < self.paths.len() && carry.is_some() {
            carry = core::mem::replace(&mut self.paths[at], carry);
            at += 1;
        }
    }

    /// Follows connections from the path's last node to a converter.
    fn walk(&mut self, path: &mut Path) -> bool {
        let last = path.nodes[path.len - 1] as u32;
        if path.len > 1 && self.widget_type(path.codec, last) == W_OUTPUT {
            return true;
        }
        if path.len == path.nodes.len() {
            return false;
        }
        let mut list = [0u8; 16];
        let n = self.connections(path.codec, last, &mut list);
        for (k, &next) in list[..n].iter().enumerate() {
            let t = self.widget_type(path.codec, next as u32);
            if !matches!(t, W_OUTPUT | W_MIXER | W_SELECTOR) || path.nodes[..path.len].contains(&next) {
                continue;
            }
            path.select[path.len - 1] = k as u8;
            path.nodes[path.len] = next;
            path.len += 1;
            if self.walk(path) {
                return true;
            }
            path.len -= 1;
        }
        false
    }

    /// Powers the path, picks its connections, opens its amplifiers at
    /// their 0 dB step, turns the pin's output (and its external amplifier)
    /// on, and sets the converter to the stream's format.
    fn open_path(&mut self, p: Path) {
        let cad = p.codec;
        for i in 0..p.len {
            let nid = p.nodes[i] as u32;
            let _ = self.verb(cad, nid, SET_POWER_STATE, 0);
            if i + 1 < p.len {
                let _ = self.verb(cad, nid, SET_CONNECTION_SELECT, p.select[i] as u32);
            }
            // Output amplifier, both sides, at its 0 dB step, not muted.
            let caps = self.param(cad, nid, P_OUT_AMP);
            let gain = caps & 0x7F;
            let _ = self.verb(cad, nid, SET_AMP, 0xB000 | gain);
            // Input amplifier of the input the path takes (mixers, pins).
            if i + 1 < p.len {
                let _ = self.verb(cad, nid, SET_AMP, 0x7000 | (p.select[i] as u32) << 8 | gain);
            }
        }
        let pin = p.nodes[0] as u32;
        let headphones = if p.kind == 2 { 0x80 } else { 0 };
        let _ = self.verb(cad, pin, SET_PIN_CONTROL, 0x40 | headphones);
        if self.param(cad, pin, P_PIN_CAPS) & 1 << 16 != 0 {
            let _ = self.verb(cad, pin, SET_EAPD, 0x02);
        }
        let dac = p.nodes[p.len - 1] as u32;
        let _ = self.verb(cad, dac, SET_FORMAT, self.mode().word() as u32);
        let _ = self.verb(cad, dac, SET_STREAM_CHANNEL, STREAM << 4);
        if p.kind >= KIND_HDMI {
            self.open_digital(cad, pin, dac);
        }
    }

    /// Step 1274: Intel's HDMI codecs hide their 2nd and 3rd pins and
    /// converters until the vendor verb shows them (as Linux's
    /// intel_haswell_enable_all_pins). The verb lives on node 2 from Ice
    /// Lake on (Battlemage is 0x281e), 0x0b on Gemini Lake, 8 before.
    fn intel_all_pins(&mut self, cad: u32, vendor: u32) {
        let model = vendor & 0xFFFF;
        let nid = match model {
            0x280d => 0x0b,
            m if m >= 0x280f => 0x02,
            _ => 0x08,
        };
        if let Some(v) = self.verb(cad, nid, INTEL_GET_VENDOR, 0) {
            if v != 0xFFFF_FFFF && v & 1 == 0 {
                let _ = self.verb(cad, nid, INTEL_SET_VENDOR, (v | 1) & 0xFF);
            }
        }
    }

    /// An HDMI or DisplayPort way out: the converter's digital output on,
    /// two channels, the pin's first device, and an audio InfoFrame that
    /// says "two channels, the rest from the stream" (CEA-861).
    fn open_digital(&mut self, cad: u32, pin: u32, dac: u32) {
        let _ = self.verb(cad, dac, SET_CVT_CHAN_COUNT, 1);
        let _ = self.verb(cad, dac, SET_DIGI_CONVERT_1, 0x01);
        let _ = self.verb(cad, pin, SET_DEVICE_SEL, 0);
        let frame = audio_infoframe();
        let _ = self.verb(cad, pin, SET_HDMI_DIP_INDEX, 0);
        for b in frame {
            let _ = self.verb(cad, pin, SET_HDMI_DIP_DATA, b as u32);
        }
        // Send it with every frame (best effort), as Linux does.
        let _ = self.verb(cad, pin, SET_HDMI_DIP_XMIT, 0xC0);
    }

    /// Plays `ms` milliseconds of what is in the buffer (it loops), then
    /// stops. Needs the timer (it sleeps), so only from a program's call.
    fn play(&mut self, ms: u64) -> Result<(), &'static str> {
        self.start()?;
        crate::sched::sleep(ms.div_ceil(10));
        stop_stream(self.regs, self.out_sd);
        Ok(())
    }

    /// Starts the stream on what is in the buffer and returns at once (it
    /// loops until `stop_stream`).
    fn start(&mut self) -> Result<(), &'static str> {
        BED_RUNS.store(false, Ordering::Relaxed);
        // A game's mix that was still due to stop is replaced by this.
        STOP_AT.store(0, Ordering::Relaxed);
        if !self.has_out() {
            return Err("no way out to a speaker");
        }
        let r = self.regs;
        let sd = self.out_sd;
        let mode = self.mode();
        // One second at the mode's rate (the buffer holds that much).
        let bytes = (mode.rate * mode.frame_bytes()) as u32;
        // Stream reset, then out of it.
        set8(r, sd + SD_CTL, 0);
        wait(10_000, || reg8(r, sd + SD_CTL) & 2 == 0);
        set8(r, sd + SD_CTL, 1);
        wait(10_000, || reg8(r, sd + SD_CTL) & 1 == 1);
        set8(r, sd + SD_CTL, 0);
        wait(10_000, || reg8(r, sd + SD_CTL) & 1 == 0);
        // Two buffer descriptors, each half of the buffer.
        let half = bytes / 2;
        unsafe {
            let bdl = self.bdl as *mut u32;
            for k in 0..2u32 {
                let at = self.buffer + (k * half) as u64;
                bdl.add(4 * k as usize).write_volatile(at as u32);
                bdl.add(4 * k as usize + 1).write_volatile((at >> 32) as u32);
                bdl.add(4 * k as usize + 2).write_volatile(half);
                bdl.add(4 * k as usize + 3).write_volatile(0);
            }
        }
        fence(Ordering::SeqCst);
        set32(r, sd + SD_BDPL, self.bdl as u32);
        set32(r, sd + SD_BDPU, (self.bdl >> 32) as u32);
        set32(r, sd + SD_CBL, bytes);
        set16(r, sd + SD_LVI, 1);
        set16(r, sd + SD_FMT, mode.word());
        set8(r, sd + SD_STS, 0x1C);
        // The stream number in bits 20 to 23 of the control register.
        set8(r, sd + SD_CTL + 2, (STREAM << 4) as u8);
        set8(r, sd + SD_CTL, 2);
        Ok(())
    }

    /// Step 797: writes interleaved stereo frames (left, right) at
    /// `CLIP_RATE` into the sound buffer, stretched to the mode's rate,
    /// silence after them; returns the milliseconds.
    fn render_stereo(&mut self, frames_in: &[i16]) -> usize {
        let mode = self.mode();
        let rate = mode.rate;
        let wide = mode.frame_bytes() == 8;
        let n = frames_in.len() / 2;
        let used = (n * rate / CLIP_RATE).min(rate);
        for i in 0..rate {
            let (l, r): (i32, i32) = if i >= used || n == 0 {
                (0, 0)
            } else {
                let pos = i * CLIP_RATE * 256 / rate;
                let (a, f) = (pos / 256, (pos % 256) as i32);
                let a0 = a.min(n - 1);
                let a1 = (a + 1).min(n - 1);
                let mix = |ch: usize| {
                    let s0 = frames_in[2 * a0 + ch] as i32;
                    let s1 = frames_in[2 * a1 + ch] as i32;
                    s0 + (s1 - s0) * f / 256
                };
                (mix(0), mix(1))
            };
            // Same layout as `render`; checked by BUFFER_PAGES.
            unsafe {
                if wide {
                    let out = self.buffer as *mut i32;
                    out.add(2 * i).write(l << 16);
                    out.add(2 * i + 1).write(r << 16);
                } else {
                    let out = self.buffer as *mut i16;
                    out.add(2 * i).write(l as i16);
                    out.add(2 * i + 1).write(r as i16);
                }
            }
        }
        fence(Ordering::SeqCst);
        used * 1000 / rate
    }

    /// Fills the buffer with Neo's chime: two soft notes, a fifth apart
    /// (A 440 Hz, then E 660 Hz), a triangle wave that fades in and out so
    /// it does not click; silence after.
    /// Writes `tune` into the sound buffer (one second at most), silence
    /// after it.
    fn render(&mut self, tune: Tune) {
        let mode = self.mode();
        let rate = mode.rate;
        let frames = rate;
        let notes = tune.notes();
        let mut starts = [0usize; 16];
        let mut at = 0;
        for (k, n) in notes.iter().enumerate() {
            starts[k] = at;
            at += rate * n.ms as usize / 1000;
        }
        let end = at.min(frames);
        let mut k = 0;
        let wide = mode.frame_bytes() == 8;
        // Step 868: one side only for the channel test (0 both, 1 left,
        // 2 right).
        let side = SIDE.load(Ordering::Relaxed);
        for i in 0..frames {
            let v = if i >= end {
                0
            } else {
                while k + 1 < notes.len() && i >= starts[k + 1] {
                    k += 1;
                }
                let n = notes[k];
                let len = rate * n.ms as usize / 1000;
                sample(n, i - starts[k], len, rate)
            };
            // The buffer holds BUFFER_PAGES pages; one second at `rate` in
            // this mode fits (STUDIO_MAX_RATE, 8 bytes a frame).
            unsafe {
                if wide {
                    // 20 and 24 bits sit at the top of a 32-bit container.
                    let out = self.buffer as *mut i32;
                    let w = (v as i32) << 16;
                    out.add(2 * i).write(if side != 2 { w } else { 0 });
                    out.add(2 * i + 1).write(if side != 1 { w } else { 0 });
                } else {
                    let out = self.buffer as *mut i16;
                    out.add(2 * i).write(if side != 2 { v as i16 } else { 0 });
                    out.add(2 * i + 1).write(if side != 1 { v as i16 } else { 0 });
                }
            }
        }
        fence(Ordering::SeqCst);
    }

    /// Step 867: writes a clip of 16-bit mono samples at `CLIP_RATE` into
    /// the sound buffer, stretched to the mode's rate by straight lines
    /// between samples (no clicks from steps), silence after it.
    fn render_pcm(&mut self, clip: &[i16]) -> usize {
        let mode = self.mode();
        let rate = mode.rate;
        let wide = mode.frame_bytes() == 8;
        let frames = rate;
        let used = (clip.len() * rate / CLIP_RATE).min(frames);
        for i in 0..frames {
            let v: i32 = if i >= used || clip.is_empty() {
                0
            } else {
                // Position in the clip in 1/256ths of a sample.
                let pos = i * CLIP_RATE * 256 / rate;
                let (a, f) = (pos / 256, (pos % 256) as i32);
                let s0 = clip[a.min(clip.len() - 1)] as i32;
                let s1 = clip[(a + 1).min(clip.len() - 1)] as i32;
                s0 + (s1 - s0) * f / 256
            };
            // Same layout as `render`; checked by BUFFER_PAGES.
            unsafe {
                if wide {
                    let out = self.buffer as *mut i32;
                    out.add(2 * i).write(v << 16);
                    out.add(2 * i + 1).write(v << 16);
                } else {
                    let out = self.buffer as *mut i16;
                    out.add(2 * i).write(v as i16);
                    out.add(2 * i + 1).write(v as i16);
                }
            }
        }
        fence(Ordering::SeqCst);
        used * 1000 / rate
    }

    /// One frame of the buffer, 32 bits a side.
    fn put_frame(&mut self, i: usize, [l, r]: [i32; 2]) {
        use neo_sound::stream::{to16, to24};
        // Same layout as `render`; `i` is below the mode's rate.
        unsafe {
            if self.mode().frame_bytes() == 8 {
                let out = self.buffer as *mut i32;
                out.add(2 * i).write_volatile(to24(l));
                out.add(2 * i + 1).write_volatile(to24(r));
            } else {
                let out = self.buffer as *mut i16;
                out.add(2 * i).write_volatile(to16(l));
                out.add(2 * i + 1).write_volatile(to16(r));
            }
        }
    }

    /// The mode the profile plays in now.
    fn mode(&self) -> Mode {
        match (self.music, self.profile) {
            (Some(m), _) => m,
            (_, Profile::Everyday) => Mode::EVERYDAY,
            (_, Profile::Studio) => best_mode(self.pcm, STUDIO_MAX_RATE),
        }
    }

    /// Step 1530: the converters go to the music's mode, or back. Digital
    /// ways out (HDMI) stay as they are.
    fn set_music(&mut self, want: Option<Mode>) {
        let digital = self.paths.iter().flatten().any(|p| p.kind >= KIND_HDMI);
        let want = want.filter(|_| !digital);
        let same = |a: Option<Mode>, b: Option<Mode>| a.map(|m| m.word()) == b.map(|m| m.word());
        if same(self.music, want) {
            return;
        }
        let old = self.mode().word();
        self.music = want;
        let word = self.mode().word();
        if word == old {
            return;
        }
        if self.has_out() {
            stop_stream(self.regs, self.out_sd);
        }
        BED_RUNS.store(false, Ordering::Relaxed);
        for p in self.paths.into_iter().flatten() {
            let dac = p.nodes[p.len - 1] as u32;
            let _ = self.verb(p.codec, dac, SET_FORMAT, word as u32);
        }
    }

    /// A new profile: every way out is set up again in its mode.
    fn set_profile(&mut self, profile: Profile) {
        self.profile = profile;
        for p in self.paths.into_iter().flatten() {
            self.open_path(p);
        }
    }

    /// Whether something is plugged into the pin (jack sensing), if the
    /// pin can tell.
    fn plugged(&mut self, p: &Path) -> Option<bool> {
        let pin = p.nodes[0] as u32;
        if self.param(p.codec, pin, P_PIN_CAPS) & 1 << 2 == 0 {
            return None;
        }
        self.verb(p.codec, pin, GET_PIN_SENSE, 0).map(|v| v & 1 << 31 != 0)
    }

    fn describe(&mut self, out: &mut String) {
        let _ = write!(out, "Sound: HD Audio controller {:04x}:{:04x}", self.pci_id & 0xFFFF, self.pci_id >> 16);
        for &v in &self.codecs[..self.codec_count] {
            let _ = write!(out, ", codec {:04x}:{:04x} ({})", v >> 16, v & 0xFFFF, codec_name(v));
        }
        let _ = writeln!(out, " (codec mask {:#06x}).", self.present);
        if !self.has_out() {
            let _ = writeln!(out, "Sound out: no output pin with a converter found.");
        }
        for p in self.paths.into_iter().flatten() {
            let kind = match p.kind {
                0 => "line out (rear green)",
                1 => "speaker",
                2 => "headphones (front)",
                KIND_HDMI => "HDMI or DisplayPort (the monitor)",
                _ => "HDMI or DisplayPort (no monitor seen)",
            };
            let _ = write!(out, "Sound out: {} (codec {}, pin {:#x})", kind, p.codec, p.nodes[0]);
            for &n in &p.nodes[1..p.len] {
                let _ = write!(out, " <- {:#x}", n);
            }
            let m = self.mode();
            let jack = match self.plugged(&p) {
                Some(true) => ", plugged in",
                Some(false) => ", nothing plugged in",
                None => "",
            };
            let _ = writeln!(out, " (converter), {} kHz, {} bits, stereo{}.", m.rate / 1000, m.bits, jack);
        }
        let best = best_mode(self.pcm, 192_000);
        let studio = best_mode(self.pcm, STUDIO_MAX_RATE);
        let _ = writeln!(
            out,
            "Sound mode: {} (SOUND STUDIO or SOUND EVERYDAY); the best the converters share: {} kHz, {} bits; Studio plays {} kHz, {} bits.",
            if self.profile == Profile::Studio { "Studio" } else { "Everyday, 48 kHz, 16 bits" },
            best.rate / 1000,
            best.bits,
            studio.rate / 1000,
            studio.bits
        );
    }
}

static SOUND: SpinLock<Option<Hda>> = SpinLock::new(None);
/// Set while a sound plays: the controller is out of `SOUND` then, since
/// playing sleeps and a spin lock must not be held across a sleep.
static PLAYING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Why there is no sound, when a controller was found but did not work.
static TROUBLE: SpinLock<Option<&'static str>> = SpinLock::new(None);
/// One line for each other controller: not used, or why not usable.
static OTHERS: SpinLock<String> = SpinLock::new(String::new());

/// Looks for an HD Audio controller and sets up the first one that
/// answers. Returns None without one, otherwise the boot log's line.
pub fn init() -> Option<String> {
    let funcs = pci::find_all(|f| f.class >> 8 == 0x0403);
    if funcs.is_empty() {
        return None;
    }
    // Every controller is tried (a PC often has two: the board's analog
    // one and the graphics card's HDMI one), and the one with a way out to
    // analog speakers or headphones wins. A controller whose codecs did not
    // answer is tried once more with longer waits, as Linux does for AMD.
    let mut error = "no usable HD Audio controller";
    let mut chosen: Option<Hda> = None;
    let mut others = String::new();
    for f in funcs {
        let id = f.id;
        // HDMI sound is off for now (owner, 2026-12-27): the graphics
        // card's own HD Audio controller is not touched at all.
        if !crate::hdmiaudio::allowed() && on_graphics_card(&f) {
            let _ = writeln!(
                others,
                "Sound: controller {:04x}:{:04x} is the graphics card's HDMI sound, off for now.",
                id & 0xFFFF,
                id >> 16
            );
            continue;
        }
        let got = Hda::init(f, 1).or_else(|_| Hda::init(f, 5));
        match got {
            Ok(h) => {
                if chosen.as_ref().is_none_or(|c| !c.has_out() && h.has_out()) {
                    if let Some(old) = chosen.replace(h) {
                        let _ = writeln!(
                            others,
                            "Sound: also controller {:04x}:{:04x} ({} codec(s), not used).",
                            old.pci_id & 0xFFFF,
                            old.pci_id >> 16,
                            old.codec_count
                        );
                    }
                } else {
                    let _ = writeln!(
                        others,
                        "Sound: also controller {:04x}:{:04x} ({} codec(s), not used).",
                        h.pci_id & 0xFFFF,
                        h.pci_id >> 16,
                        h.codec_count
                    );
                }
            }
            Err(e) => {
                error = e;
                let _ = writeln!(others, "Sound: controller {:04x}:{:04x} not usable: {}.", id & 0xFFFF, id >> 16, e);
            }
        }
    }
    *OTHERS.lock() = others.clone();
    match chosen {
        Some(mut h) => {
            let mut text = String::new();
            h.describe(&mut text);
            text += &others;
            *SOUND.lock() = Some(h);
            Some(text)
        }
        None => {
            *TROUBLE.lock() = Some(error);
            Some(alloc::format!("Sound: HD Audio controller found but not usable: {}.\n{}", error, others))
        }
    }
}

/// Whether an HD Audio controller sits on a graphics card: function 0 of
/// its slot is a display device (Intel Arc, AMD and NVIDIA cards all put
/// their HDMI sound there).
fn on_graphics_card(f: &pci::Function) -> bool {
    pci::find(|g| g.bus == f.bus && g.dev == f.dev && g.func == 0 && g.class >> 16 == 0x03).is_some()
}

/// The audio InfoFrame (CEA-861 type 0x84, version 1, 10 bytes): two
/// channels, coding and rate from the stream header; its checksum makes
/// the bytes add up to 0.
pub fn audio_infoframe() -> [u8; 14] {
    let mut f = [0u8; 14];
    f[0] = 0x84;
    f[1] = 0x01;
    f[2] = 0x0A;
    f[4] = 0x01; // CC: two channels
    let sum = f.iter().fold(0u8, |a, &b| a.wrapping_add(b));
    f[3] = 0u8.wrapping_sub(sum);
    f
}

/// Step 1274: whether the HD Audio controller in use plays to an HDMI or
/// DisplayPort monitor (its best way out is a digital pin).
pub fn hdmi_ready() -> bool {
    SOUND.lock().as_ref().is_some_and(|h| h.paths[0].is_some_and(|p| p.kind >= KIND_HDMI))
}

/// A codec's maker and model in words, for the ones PCs have most.
fn codec_name(vendor: u32) -> &'static str {
    match vendor >> 16 {
        0x10EC => match vendor & 0xFFFF {
            0x1220 => "Realtek ALC1220",
            0x0897 => "Realtek ALC897",
            0x0887 => "Realtek ALC887",
            0x0892 => "Realtek ALC892",
            0x1150 => "Realtek ALC1150",
            0x4080 => "Realtek ALC4080",
            _ => "Realtek",
        },
        0x8086 => "Intel HDMI",
        0x1002 => "AMD HDMI",
        0x10DE => "NVIDIA HDMI",
        0x14F1 => "Conexant",
        0x111D | 0x8384 => "IDT/Sigmatel",
        0x1106 => "VIA",
        0x1AF4 => "QEMU",
        _ => "unknown",
    }
}

/// What `SOUND` in Neo DOS shows.
pub fn listing() -> String {
    let mut text = String::new();
    match SOUND.lock().as_mut() {
        Some(h) => h.describe(&mut text),
        None if PLAYING.load(Ordering::Relaxed) => {
            let _ = writeln!(text, "Sound: playing just now.");
        }
        None => match *TROUBLE.lock() {
            Some(e) => {
                let _ = writeln!(text, "Sound: the HD Audio controller is not usable: {}.", e);
            }
            None => {
                let _ = writeln!(
                    text,
                    "Sound: no HD Audio controller found (USB sound: SOUND shows a USB card when there is one)."
                );
            }
        },
    }
    text += &OTHERS.lock();
    #[cfg(target_arch = "x86_64")]
    {
        text += &crate::hdmiaudio::state();
        text += &crate::usbaudio::listing();
        text += &crate::soundin::listing();
        let usb = crate::usb::AUDIO_SEEN.load(Ordering::Relaxed);
        if usb != 0 && SOUND.lock().as_ref().is_none_or(|h| !h.has_out()) && !crate::usbaudio::ready() {
            let _ = writeln!(
                text,
                "Sound: this PC's sound chip is on USB ({:04x}:{:04x}, USB Audio Class), as on ASRock's TRX40 and WRX80 Creator boards: \
                 the HD Audio controller has no codec behind it. Neo's USB sound driver (step 689) could not start it; the line above says why.",
                usb >> 16,
                usb & 0xFFFF
            );
        }
    }
    text
}

/// How a note sounds: a soft triangle (the chime, the frula), a square
/// with its octave (the truba), or a falling thump (a knock on wood).
#[derive(Clone, Copy, PartialEq)]
enum Wave {
    Triangle,
    Brass,
    Knock,
    Rest,
}

/// One note: its pitch (Hz), length (ms) and wave.
#[derive(Clone, Copy)]
struct Note {
    hz: u32,
    ms: u32,
    wave: Wave,
}

const fn n(hz: u32, ms: u32, wave: Wave) -> Note {
    Note { hz, ms, wave }
}

const CHIME: [Note; 2] = [n(440, 300, Wave::Triangle), n(660, 300, Wave::Triangle)];
/// D E F# A F# E D, quick, as a frula plays in a kolo.
const FRULA: [Note; 7] = [
    n(1175, 110, Wave::Triangle),
    n(1319, 110, Wave::Triangle),
    n(1480, 110, Wave::Triangle),
    n(1760, 220, Wave::Triangle),
    n(1480, 110, Wave::Triangle),
    n(1319, 110, Wave::Triangle),
    n(1175, 180, Wave::Triangle),
];
const KNOCK: [Note; 3] = [n(140, 70, Wave::Knock), n(0, 110, Wave::Rest), n(140, 70, Wave::Knock)];
const TRUBA: [Note; 3] = [n(392, 90, Wave::Brass), n(0, 30, Wave::Rest), n(587, 260, Wave::Brass)];

/// The sounds the kernel can play (step 595 adds the Ja volim Srbiju
/// ones). All are our own, made here from notes, no recordings.
#[derive(Clone, Copy)]
pub enum Tune {
    /// Neo's chime: A, then E.
    Chime,
    /// A frula phrase (a shepherd's flute) for the start of the look.
    Frula,
    /// Two knocks on wood, for a notification.
    Knock,
    /// A short brass stab (truba), for an error.
    Truba,
}

impl Tune {
    fn notes(self) -> &'static [Note] {
        match self {
            Tune::Chime => &CHIME,
            Tune::Frula => &FRULA,
            Tune::Knock => &KNOCK,
            Tune::Truba => &TRUBA,
        }
    }

    /// What Neo DOS says when it played.
    fn said(self) -> &'static str {
        match self {
            Tune::Chime => "Played Neo's chime: A, then E (0.6 s).\n",
            Tune::Frula => "Played the frula: D, E, F#, A, F#, E, D (0.95 s).\n",
            Tune::Knock => "Played a knock on wood, twice (0.25 s).\n",
            Tune::Truba => "Played the truba: G, then D (0.38 s).\n",
        }
    }
}

/// A tune as 16-bit mono samples at `rate` (for USB sound, step 689).
#[cfg(target_arch = "x86_64")]
fn tune_pcm(tune: Tune, rate: usize) -> alloc::vec::Vec<i16> {
    let mut out = alloc::vec::Vec::new();
    for &n in tune.notes() {
        let len = rate * n.ms as usize / 1000;
        for i in 0..len {
            out.push(sample(n, i, len, rate).clamp(-32768, 32767) as i16);
        }
    }
    out
}

/// Sample `i` of a note `len` samples long.
fn sample(note: Note, i: usize, len: usize, rate: usize) -> i64 {
    if note.wave == Wave::Rest || note.hz == 0 {
        return 0;
    }
    let phase = (i * note.hz as usize) % rate;
    let tri = |p: usize| if p < rate / 2 { p as i64 * 4 - rate as i64 } else { 3 * rate as i64 - p as i64 * 4 };
    // Fade in and out over 10 ms, so no note clicks.
    let edge = rate / 100;
    let env = i.min(len - i).min(edge) as i64;
    let v = match note.wave {
        Wave::Triangle => tri(phase) * 8000 / rate as i64,
        Wave::Brass => {
            let sq = |p: usize| if p < rate / 2 { 5000 } else { -5000 };
            let octave = (i * note.hz as usize * 2) % rate;
            (sq(phase) + sq(octave) / 2 + tri(phase) * 2000 / rate as i64) * 2 / 3
        }
        Wave::Knock => {
            // The pitch and the loudness fall fast: wood, not a drum.
            let left = (len - i) as i64;
            let p = (i * note.hz as usize * (len + len - i) / len) % rate;
            tri(p) * 12_000 / rate as i64 * left / len as i64
        }
        Wave::Rest => 0,
    };
    v * env / edge as i64
}

/// Sets the profile (step 331, `SOUND STUDIO` or `SOUND EVERYDAY`);
/// returns what it plays in now.
pub fn set_profile(profile: Profile) -> String {
    if PLAYING.load(Ordering::Relaxed) {
        return String::from("Sound: busy playing.\n");
    }
    match SOUND.lock().as_mut() {
        Some(h) => {
            h.set_profile(profile);
            let m = h.mode();
            let name = if profile == Profile::Studio { "Studio" } else { "Everyday" };
            alloc::format!("Sound profile: {}, {} kHz, {} bits, stereo.\n", name, m.rate / 1000, m.bits)
        }
        None => String::from("Sound: nothing to play on (SOUND tells why).\n"),
    }
}

/// Which side the next sound plays on: 0 both, 1 left, 2 right (step
/// 868, `SOUND TEST LEFT` and `SOUND TEST RIGHT`).
static SIDE: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

/// Plays Neo's chime on one side only (step 868, the channel test in
/// Settings › Sound › Cards): `left` true for the left speaker. Returns
/// what happened, as text.
/// Inspired by: speaker-test (ALSA, Linux), the Sound control panel's
/// Test button (Windows 95, 1995).
pub fn chime_side(left: bool) -> String {
    SIDE.store(if left { 1 } else { 2 }, Ordering::Relaxed);
    let said = play(Tune::Chime);
    SIDE.store(0, Ordering::Relaxed);
    if said.starts_with("Played") {
        alloc::format!(
            "Played Neo's chime on the {} side only: A, then E (0.6 s).\n",
            if left { "left" } else { "right" }
        )
    } else {
        said
    }
}

/// Plays Neo's chime (`SOUND TEST`); returns what happened, as text.
pub fn chime() -> String {
    play(Tune::Chime)
}

/// The game has the sound (the owner, 25 December 2026: Arena 22's sound
/// first): until this timer tick no desk sound, tune or clip plays, so
/// a game's mix is never refused as busy or cut by a click.
static GAME_UNTIL: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Ticks (10 ms) the game keeps the sound after its last mix: 1.5 s.
const GAME_HOLD: u64 = 150;

/// True while a game's mix played in the last 1.5 s.
pub fn game_has_sound() -> bool {
    crate::sched::TICKS.load(Ordering::Relaxed) < GAME_UNTIL.load(Ordering::Relaxed)
}

const GAME_FIRST: &str = "Sound: a game has the sound now; desk sounds wait (step 797).\n";

/// Plays `tune`; returns what happened, as text.
pub fn play(tune: Tune) -> String {
    if game_has_sound() {
        return String::from(GAME_FIRST);
    }
    if SIDE.load(Ordering::Relaxed) == 0 && crate::music::on(false) {
        let pcm = tune_pcm(tune, CLIP_RATE);
        if crate::music::over(&pcm) {
            crate::sched::sleep((pcm.len() * 100 / CLIP_RATE) as u64);
            return String::from(tune.said());
        }
    }
    if PLAYING.swap(true, Ordering::Acquire) {
        return String::from("Sound: busy playing.\n");
    }
    let taken = SOUND.lock().take();
    #[cfg(target_arch = "x86_64")]
    if usb_first(&taken) {
        // Step 689: the sound chip is on USB.
        if let Some(h) = taken {
            *SOUND.lock() = Some(h);
        }
        let pcm = tune_pcm(tune, CLIP_RATE);
        let said = crate::usbaudio::play(&pcm, CLIP_RATE as u32, SIDE.load(Ordering::Relaxed));
        PLAYING.store(false, Ordering::Release);
        return if said.starts_with("Played") {
            alloc::format!("{} ({})\n", tune.said().trim_end(), crate::usbaudio::way())
        } else {
            said
        };
    }
    let Some(mut h) = taken else {
        PLAYING.store(false, Ordering::Release);
        return String::from("Sound: nothing to play on (SOUND tells why).\n");
    };
    h.render(tune);
    let ms = tune.notes().iter().map(|n| n.ms as u64).sum::<u64>() + 100;
    let said = match h.play(ms) {
        Ok(()) => String::from(tune.said()),
        Err(e) => alloc::format!("Sound: could not play: {}.\n", e),
    };
    *SOUND.lock() = Some(h);
    // Step 1389: when HDMI fails, the USB card (line out, front jack)
    // plays it instead.
    #[cfg(target_arch = "x86_64")]
    if said.starts_with("Sound: could not") && crate::usbaudio::ready() {
        let pcm = tune_pcm(tune, CLIP_RATE);
        let usb = crate::usbaudio::play(&pcm, CLIP_RATE as u32, SIDE.load(Ordering::Relaxed));
        PLAYING.store(false, Ordering::Release);
        return alloc::format!("{}{} (USB sound, HDMI failed)\n", said, usb.trim_end());
    }
    PLAYING.store(false, Ordering::Release);
    said
}

/// Whether the USB card plays this sound: there is no HD Audio way out,
/// or the chosen output is one of the USB card's (step 1389).
#[cfg(target_arch = "x86_64")]
fn usb_first(taken: &Option<Hda>) -> bool {
    crate::usbaudio::ready() && (taken.as_ref().is_none_or(|h| !h.has_out()) || crate::usbaudio::wants_usb())
}

/// Runs `f` on the card; waits while a clip plays (it holds the card).
fn with_card<T>(f: impl FnOnce(&mut Hda) -> T) -> Option<T> {
    for _ in 0..150 {
        let mut g = SOUND.lock();
        if let Some(h) = g.as_mut() {
            return Some(f(h));
        }
        drop(g);
        if !PLAYING.load(Ordering::Relaxed) {
            return None;
        }
        crate::sched::sleep(1);
    }
    None
}

/// The inputs of the card (step 889): microphone or line, where the jack
/// is (1 the back, 2 the front), whether something is plugged in.
pub fn inputs() -> alloc::vec::Vec<(bool, u32, Option<bool>)> {
    with_card(|h| {
        let ins = h.ins;
        ins.into_iter()
            .flatten()
            .map(|w| {
                let pin = w.nodes[w.len - 1] as u32;
                let seen = if h.param(w.codec, pin, P_PIN_CAPS) & 1 << 2 == 0 {
                    None
                } else {
                    h.verb(w.codec, pin, GET_PIN_SENSE, 0).map(|v| v & 1 << 31 != 0)
                };
                (w.kind == 0xA, w.place, seen)
            })
            .collect()
    })
    .unwrap_or_default()
}

/// Starts recording from input `k`: the stream's registers and the ring.
pub fn start_input(k: usize) -> Result<(usize, u64), &'static str> {
    with_card(|h| h.start_in(k)).unwrap_or(Err("the sound card is busy playing"))
}

/// Where in the ring the card writes now, in bytes.
pub fn input_at(sd: usize) -> usize {
    reg32(sd, SD_LPIB) as usize % IN_BYTES
}

/// Stops the recording's stream (also from the timer, so without waiting).
pub fn stop_input(sd: usize) {
    set8(sd, SD_CTL, 0);
}

/// Stops an output stream (from a program's call or the timer).
fn stop_stream(r: usize, sd: usize) {
    set8(r, sd + SD_CTL, 0);
    wait(10_000, || reg8(r, sd + SD_CTL) & 2 == 0);
}

/// Step 797: the stream a game started without waiting, and the timer
/// tick at which it stops (0: none).
static RUN_REGS: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static RUN_SD: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static STOP_AT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Called by the timer: stops the game's sound once it has played.
pub fn tick(now: u64) {
    crate::soundin::tick(now);
    let at = STOP_AT.load(Ordering::Relaxed);
    if at != 0 && now >= at && STOP_AT.compare_exchange(at, 0, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
        let r = RUN_REGS.load(Ordering::Relaxed);
        if r != 0 {
            set8(r, RUN_SD.load(Ordering::Relaxed) + SD_CTL, 0);
        }
    }
}

/// Step 797 (`neo-3dsound`): plays interleaved stereo frames (16 bits,
/// left then right, 24 kHz, 0.9 s at most) and returns at once; a new
/// call replaces what is playing, so a game sends its whole mix from now
/// on every time a sound starts. Returns what happened, as text.
/// Inspired by: Paula's four DMA channels (Amiga, 1985), DirectSound's
/// secondary buffers (Windows 95, 1995).
pub fn play_stereo(frames: &[i16]) -> String {
    let frames = &frames[..frames.len().min(2 * CLIP_RATE * 9 / 10) & !1];
    GAME_UNTIL.store(crate::sched::TICKS.load(Ordering::Relaxed) + GAME_HOLD, Ordering::Relaxed);
    if PLAYING.swap(true, Ordering::Acquire) {
        // A desk sound still plays: on USB the game's mix replaces what
        // waits in the queue (the queue has its own lock), so the game
        // goes first; the sound chip is busy until the sound ends.
        #[cfg(target_arch = "x86_64")]
        if crate::usbaudio::ready() && (crate::usbaudio::wants_usb() || SOUND.lock().is_none()) {
            return crate::usbaudio::play_stereo(frames, CLIP_RATE as u32);
        }
        return String::from("Sound: busy playing.\n");
    }
    let taken = SOUND.lock().take();
    if usb_first(&taken) {
        if let Some(h) = taken {
            *SOUND.lock() = Some(h);
        }
        let said = crate::usbaudio::play_stereo(frames, CLIP_RATE as u32);
        PLAYING.store(false, Ordering::Release);
        return said;
    }
    let Some(mut h) = taken else {
        PLAYING.store(false, Ordering::Release);
        return String::from("Sound: nothing to play on (SOUND tells why).\n");
    };
    // The old mix stops, the new one starts from its beginning.
    STOP_AT.store(0, Ordering::Relaxed);
    if h.has_out() {
        stop_stream(h.regs, h.out_sd);
    }
    let ms = h.render_stereo(frames) as u64;
    let said = match h.start() {
        Ok(()) => {
            RUN_REGS.store(h.regs, Ordering::Relaxed);
            RUN_SD.store(h.out_sd, Ordering::Relaxed);
            let now = crate::sched::TICKS.load(Ordering::Relaxed);
            STOP_AT.store(now + (ms + 30).div_ceil(10) + 1, Ordering::Relaxed);
            alloc::format!("Playing a stereo mix: {} frames, {} ms.\n", frames.len() / 2, ms)
        }
        Err(e) => alloc::format!("Sound: could not play: {}.\n", e),
    };
    *SOUND.lock() = Some(h);
    PLAYING.store(false, Ordering::Release);
    said
}

/// Step 1468: a moment that came while the sound chip was playing a
/// clip, and the timer tick after which it is too late for it; the next
/// clip (a piece of music) takes it along.
static MOMENT: SpinLock<Option<(alloc::vec::Vec<i16>, u64)>> = SpinLock::new(None);
/// A moment may wait this long (ticks of 10 ms).
const MOMENT_WAIT: u64 = 100;

/// Step 1468 (`neo-sound.library`): plays a moment (24 kHz, mono, one
/// second at most) over what plays now and returns at once: on USB into
/// the frames that wait, on the sound chip with the next piece of music,
/// or on its own when nothing plays. A game's mix goes first (step 797).
/// Inspired by: AHI's mixing (Amiga, 1996).
pub fn play_moment(clip: alloc::vec::Vec<i16>) -> String {
    if game_has_sound() {
        return String::from(GAME_FIRST);
    }
    let n = clip.len();
    if crate::music::over(&clip) {
        return alloc::format!("Played a moment over the music: {} samples.\n", n);
    }
    let later = |clip| {
        *MOMENT.lock() = Some((clip, crate::sched::TICKS.load(Ordering::Relaxed) + MOMENT_WAIT));
        alloc::format!("A moment goes with the next piece of music: {} samples.\n", n)
    };
    if PLAYING.swap(true, Ordering::Acquire) {
        #[cfg(target_arch = "x86_64")]
        if crate::usbaudio::ready() && (crate::usbaudio::wants_usb() || SOUND.lock().is_none()) {
            return crate::usbaudio::mix(&clip, CLIP_RATE as u32);
        }
        return later(clip);
    }
    let taken = SOUND.lock().take();
    if usb_first(&taken) {
        if let Some(h) = taken {
            *SOUND.lock() = Some(h);
        }
        let said = crate::usbaudio::mix(&clip, CLIP_RATE as u32);
        PLAYING.store(false, Ordering::Release);
        return said;
    }
    let Some(mut h) = taken else {
        PLAYING.store(false, Ordering::Release);
        return String::from("Sound: nothing to play on (SOUND tells why).\n");
    };
    STOP_AT.store(0, Ordering::Relaxed);
    if h.has_out() {
        stop_stream(h.regs, h.out_sd);
    }
    let ms = h.render_pcm(&clip) as u64;
    let said = match h.start() {
        Ok(()) => {
            RUN_REGS.store(h.regs, Ordering::Relaxed);
            RUN_SD.store(h.out_sd, Ordering::Relaxed);
            let now = crate::sched::TICKS.load(Ordering::Relaxed);
            STOP_AT.store(now + (ms + 30).div_ceil(10) + 1, Ordering::Relaxed);
            alloc::format!("Played a moment: {} samples, {} ms.\n", n, ms)
        }
        Err(e) => alloc::format!("Sound: could not play: {}.\n", e),
    };
    *SOUND.lock() = Some(h);
    PLAYING.store(false, Ordering::Release);
    said
}

/// The moment that waits, into this piece of music; what does not fit
/// waits for the next one.
fn take_moment(music: &mut [i16]) {
    let mut g = MOMENT.lock();
    let Some((mut clip, late)) = g.take() else { return };
    let now = crate::sched::TICKS.load(Ordering::Relaxed);
    if now > late {
        return;
    }
    let used = neo_sound::mix_mono(music, &clip);
    if used < clip.len() {
        clip.drain(..used);
        *g = Some((clip, now + MOMENT_WAIT));
    }
}

/// Step 1471: the quiet bed of sound (rain, the sea, a café…), made here
/// sample by sample. On USB sound it lies under everything; on the sound
/// chip it plays when nothing else does.
/// Inspired by: Calm Technology (Weiser and Brown, Xerox PARC, 1995).
pub static BED: SpinLock<Option<BedAt>> = SpinLock::new(None);
/// The stream that runs on the sound chip is the bed's.
static BED_RUNS: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The thread that keeps the sound chip's buffer filled is there.
static BED_THREAD: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// A bed (24 kHz) read at the card's rate.
pub struct BedAt {
    bed: neo_sound::bed::Bed,
    now: i16,
    next: i16,
    acc: u32,
}

impl BedAt {
    pub fn frame(&mut self, rate: u32) -> i16 {
        self.acc += CLIP_RATE as u32;
        while self.acc >= rate {
            self.acc -= rate;
            self.now = self.next;
            self.next = self.bed.next();
        }
        (self.now as i32 + (self.next as i32 - self.now as i32) * (self.acc * 256 / rate) as i32 / 256) as i16
    }
}

/// `rain 30`, `off` or nothing (what plays now); returns it as text.
pub fn ambient(line: &str) -> String {
    use neo_sound::bed::{parse, Bed, BEDS};
    if !line.trim().is_empty() {
        let Some(want) = parse(line) else {
            return String::from("Ambient: rain, sea, cafe, kafana or radio and a volume, or off.\n");
        };
        {
            let mut g = BED.lock();
            match (want, g.as_mut()) {
                (None, _) => *g = None,
                // The same bed only gets louder or quieter.
                (Some((k, v)), Some(b)) if b.bed.kind() == k => b.bed.volume = v,
                (Some((k, v)), _) => *g = Some(BedAt { bed: Bed::new(k, v), now: 0, next: 0, acc: 0 }),
            }
        }
        if want.is_some() {
            #[cfg(target_arch = "x86_64")]
            crate::usbaudio::wake();
            keep_ring();
        }
    }
    let way = {
        #[cfg(target_arch = "x86_64")]
        let usb = crate::usbaudio::ready();
        #[cfg(not(target_arch = "x86_64"))]
        let usb = false;
        #[cfg(target_arch = "x86_64")]
        let blue = crate::usbaudio::on_headphones();
        #[cfg(not(target_arch = "x86_64"))]
        let blue = false;
        if blue {
            "Bluetooth headphones, under the music"
        } else if usb {
            "USB sound, under the music"
        } else if SOUND.lock().is_some() || PLAYING.load(Ordering::Relaxed) {
            "sound chip, while nothing else plays"
        } else {
            "no sound card"
        }
    };
    match BED.lock().as_ref() {
        Some(b) => alloc::format!("Ambient: {} {} % ({}).\n", BEDS[b.bed.kind()].0, b.bed.volume, way),
        None => String::from("Ambient: off.\n"),
    }
}

/// Starts the thread that keeps the sound chip's ring filled.
pub fn keep_ring() {
    if !BED_THREAD.swap(true, Ordering::AcqRel) {
        crate::sched::spawn("ambient", ring_thread);
    }
}

/// Step 1530: where music goes: `Some(true)` the USB card, `Some(false)`
/// the sound chip, None nowhere.
pub fn music_on_usb() -> Option<bool> {
    let usb = crate::usbaudio::ready();
    // While a clip plays, the chip is in the player's hands.
    let chip = PLAYING.load(Ordering::Relaxed) || SOUND.lock().as_ref().is_some_and(|h| h.has_out());
    if usb && (!chip || crate::usbaudio::wants_usb()) {
        return Some(true);
    }
    chip.then_some(false)
}

/// Music stopped by its player: the ring goes quiet at once.
pub fn hush() {
    if let Some(h) = SOUND.lock().as_mut() {
        if h.music.is_some() && BED_RUNS.swap(false, Ordering::Relaxed) {
            stop_stream(h.regs, h.out_sd);
        }
    }
}

/// Keeps a third of a second of the music (step 1530) or the quiet bed
/// ahead in the sound chip's buffer, which goes round; steps aside for
/// every other sound.
fn ring_thread() {
    let mut at = 0usize;
    // After the last frame of music.
    let mut tail = 0usize;
    loop {
        let busy = BED.lock().is_some() || crate::music::on(false) || BED_RUNS.load(Ordering::Relaxed);
        crate::sched::sleep(if busy { 5 } else { 10 });
        crate::music::tidy();
        let usb = crate::usbaudio::ready();
        if PLAYING.load(Ordering::Acquire) || STOP_AT.load(Ordering::Relaxed) != 0 || game_has_sound() {
            continue;
        }
        let music = crate::music::on(false);
        let mut g = SOUND.lock();
        let Some(h) = g.as_mut() else { continue };
        let mut bed = BED.lock();
        let bed_here = bed.is_some() && !usb;
        if !(music || bed_here) || !h.has_out() {
            if BED_RUNS.swap(false, Ordering::Relaxed) {
                stop_stream(h.regs, h.out_sd);
            }
            h.set_music(None);
            continue;
        }
        let want =
            if music { crate::music::MUSIC.lock().as_ref().map(|m| music_mode(h.pcm, m.rate, m.bits)) } else { None };
        h.set_music(want);
        let mode = h.mode();
        let rate = mode.rate;
        let ahead = rate / 3;
        if !BED_RUNS.load(Ordering::Relaxed) {
            // Nothing to start for yet.
            if !bed_here && !crate::music::MUSIC.lock().as_ref().is_some_and(|m| m.waits()) {
                continue;
            }
            h.render_pcm(&[]);
            if h.start().is_err() {
                continue;
            }
            BED_RUNS.store(true, Ordering::Relaxed);
            at = rate / 50;
            tail = at;
        }
        let read = reg32(h.regs, h.out_sd + SD_LPIB) as usize / mode.frame_bytes() % rate;
        // How far ahead the filled part goes; more than the aim by a lot
        // means that the chip has passed it.
        let mut filled = (at + rate - read) % rate;
        if filled > ahead + rate / 4 {
            at = (read + rate / 50) % rate;
            filled = rate / 50;
        }
        let mut m = crate::music::MUSIC.lock();
        let mut m = m.as_mut().filter(|_| music);
        for k in filled..ahead {
            // The next piece is on its way: no silence while there is
            // time (a twentieth of a second).
            if k > rate / 20 && m.as_ref().is_some_and(|m| m.soon() && !m.waits()) {
                break;
            }
            let f = m.as_mut().and_then(|m| m.frame(rate as u32));
            if f.is_some() {
                tail = (at + 1) % rate;
            }
            let mut f = f.unwrap_or([0; 2]);
            if let Some(b) = bed.as_mut().filter(|_| bed_here && !m.as_ref().is_some_and(|m| m.exact)) {
                let v = (b.frame(rate as u32) as i32) << 16;
                f = f.map(|s| s.saturating_add(v));
            }
            h.put_frame(at, f);
            at = (at + 1) % rate;
        }
        if m.is_some() {
            // From where the chip reads to the last frame of music.
            let left = (tail + rate - read) % rate;
            let left = if left > ahead + rate / 4 { 0 } else { left };
            crate::music::card(rate as u32, mode.bits, (left * 1000 / rate) as u32);
        }
        fence(Ordering::SeqCst);
    }
}

/// The rate of the clips programs hand over (step 867, Talas): 24 kHz,
/// 16-bit mono; one call carries up to one second.
pub const CLIP_RATE: usize = 24_000;

/// Step 867: plays a clip of 16-bit mono samples at 24 kHz (one second at
/// most) that a program handed over; returns what happened, as text.
/// Inspired by: Amiga audio.device (1985), the Sound Blaster's DMA play
/// (1989).
pub fn play_clip(clip: &[i16]) -> String {
    let clip = &clip[..clip.len().min(CLIP_RATE)];
    if game_has_sound() {
        return String::from(GAME_FIRST);
    }
    if crate::music::over(clip) {
        let ms = clip.len() * 1000 / CLIP_RATE;
        crate::sched::sleep(ms as u64 / 10);
        return alloc::format!("Played a clip over the music: {} samples, {} ms.\n", clip.len(), ms);
    }
    if PLAYING.swap(true, Ordering::Acquire) {
        return String::from("Sound: busy playing.\n");
    }
    let taken = SOUND.lock().take();
    #[cfg(target_arch = "x86_64")]
    if usb_first(&taken) {
        if let Some(h) = taken {
            *SOUND.lock() = Some(h);
        }
        let said = crate::usbaudio::play(clip, CLIP_RATE as u32, SIDE.load(Ordering::Relaxed));
        PLAYING.store(false, Ordering::Release);
        return said;
    }
    let Some(mut h) = taken else {
        PLAYING.store(false, Ordering::Release);
        return String::from("Sound: nothing to play on (SOUND tells why).\n");
    };
    let mut with = alloc::vec::Vec::new();
    let clip = if MOMENT.lock().is_some() {
        with.extend_from_slice(clip);
        take_moment(&mut with);
        &with[..]
    } else {
        clip
    };
    let ms = h.render_pcm(clip) as u64;
    let said = match h.play(ms + 30) {
        Ok(()) => alloc::format!("Played a clip: {} samples, {} ms.\n", clip.len(), ms),
        Err(e) => alloc::format!("Sound: could not play: {}.\n", e),
    };
    *SOUND.lock() = Some(h);
    #[cfg(target_arch = "x86_64")]
    if said.starts_with("Sound: could not") && crate::usbaudio::ready() {
        let usb = crate::usbaudio::play(clip, CLIP_RATE as u32, SIDE.load(Ordering::Relaxed));
        PLAYING.store(false, Ordering::Release);
        return alloc::format!("{}{}", said, usb);
    }
    PLAYING.store(false, Ordering::Release);
    said
}
