//! USB webcams, step 738: the USB Video Class (1.0 to 1.5).
//!
//! A camera says which pictures it can send (MJPEG or YUY2, sizes, how
//! many a second); a program asks for one of them, the USB thread agrees
//! on it with the camera (probe and commit), picks the streaming
//! interface's setting whose packets are large enough, and queues
//! isochronous IN transfers. Every packet has a small header that says
//! which picture it belongs to; the whole pictures wait here for the
//! program, only the newest one.
//!
//! The camera sends only while a program takes its pictures: three
//! seconds after the last one was asked for the stream stops and the
//! camera's own light goes out, also when that program ended. The desk
//! shows a dot meanwhile (`on`).
//!
//! Not yet: cameras that stream over bulk endpoints, H.264, the settings
//! (light, focus, zoom), packets over 4 KiB (some USB 3 settings).
//!
//! Inspired by: uvcvideo (Laurent Pinchart, Linux, 2005), the USB Video
//! Class 1.0 (2003) and 1.1 (2005) specifications.

use crate::mem::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use crate::xhci::{Controller, ProducerRing, Trb};
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

const TRB_ISOCH: u32 = 5;
const TRB_CONFIGURE_ENDPOINT: u32 = 12;
const TRB_STOP_ENDPOINT: u32 = 15;
const TRB_BEI: u32 = 1 << 9;
const IOC: u32 = 1 << 5;
const SIA: u32 = 1 << 31;
const COMPLETION_SHORT: u32 = 13;
/// Transfers waiting for packets (the ring's page holds 255).
const AHEAD: usize = 240;
/// A picture is never larger than this (2560 x 1600 in YUY2).
const MOST: usize = 8 << 20;
/// Timer ticks (10 ms) without a question before the camera stops.
const FORGOTTEN: u64 = 300;

/// A picture the camera can send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    format: u8,
    frame: u8,
    w: u16,
    h: u16,
    mjpeg: bool,
    /// Time from picture to picture, in 100 ns.
    interval: u32,
}

impl Mode {
    fn fps(&self) -> u32 {
        (10_000_000 + self.interval / 2) / self.interval.max(1)
    }
}

/// A setting of the streaming interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Alt {
    alt: u8,
    ep: u8,
    /// Bytes a packet, and packets a burst.
    maxp: u32,
    burst: u32,
    mult: u32,
    /// Bytes in one service interval.
    per: u32,
    interval: u8,
}

/// What the configuration says about a camera.
#[derive(Default, Clone)]
pub struct Found {
    /// The UVC version (0x0100, 0x0110, 0x0150).
    version: u16,
    stream: Option<u8>,
    modes: Vec<Mode>,
    alts: Vec<Alt>,
    /// The descriptors being read: 1 control, 2 streaming, 0 neither;
    /// the setting's number; the format's index and whether it is known.
    within: u8,
    alt: u8,
    format: Option<(u8, bool)>,
}

impl Found {
    /// One descriptor of the configuration, in order.
    pub fn descriptor(&mut self, d: &[u8]) {
        let u16_at = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]);
        match d[1] {
            4 if d.len() >= 9 => {
                self.within = if d[5] == 0x0E { d[6] } else { 0 };
                self.alt = d[3];
                if self.within == 2 {
                    // Only the first streaming interface of a camera.
                    if self.stream.is_some_and(|s| s != d[2]) {
                        self.within = 0;
                    } else {
                        self.stream = Some(d[2]);
                    }
                }
            }
            0x24 if self.within == 1 && d.len() >= 5 && d[2] == 1 => self.version = u16_at(3),
            0x24 if self.within == 2 => match d[2] {
                // An uncompressed format, by its GUID; then its frames.
                4 if d.len() >= 21 => self.format = (&d[5..9] == b"YUY2").then_some((d[3], false)),
                6 if d.len() >= 5 => self.format = Some((d[3], true)),
                5 | 7 if d.len() >= 26 => {
                    let Some((format, mjpeg)) = self.format.filter(|f| f.1 == (d[2] == 7)) else { return };
                    let (w, h) = (u16_at(5), u16_at(7));
                    // The quickest up to 30 a second, else the camera's own.
                    let steps = d[25] as usize;
                    let mut interval = u32_at(21);
                    let listed = (0..steps).filter(|k| 30 + 4 * k <= d.len()).map(|k| u32_at(26 + 4 * k));
                    if let Some(best) = listed.filter(|&v| v >= 333_000).min() {
                        interval = best;
                    }
                    if w > 0 && h > 0 && interval > 0 && (w as usize * h as usize * 2) <= MOST {
                        self.modes.push(Mode { format, frame: d[3], w, h, mjpeg, interval });
                    }
                }
                // Any other format (H.264, NV12): its frames are not for us.
                0x10.. | 0x0A | 0x0C => self.format = None,
                _ => {}
            },
            5 if self.within == 2 && d.len() >= 7 && d[2] & 0x80 != 0 && d[3] & 3 == 1 => {
                let size = u16_at(4);
                let (maxp, burst) = ((size & 0x7FF) as u32, (size >> 11 & 3) as u32 + 1);
                self.alts.push(Alt {
                    alt: self.alt,
                    ep: d[2],
                    maxp,
                    burst,
                    mult: 0,
                    per: maxp * burst,
                    interval: d[6],
                });
            }
            // SuperSpeed: the burst and the bytes an interval.
            0x30 if self.within == 2 && d.len() >= 6 => {
                if let Some(a) = self.alts.last_mut().filter(|a| a.alt == self.alt) {
                    (a.burst, a.mult) = (d[2] as u32 + 1, (d[3] & 3) as u32);
                    a.per = u16_at(4) as u32;
                }
            }
            _ => {}
        }
    }

    pub fn is_camera(&self) -> bool {
        self.stream.is_some()
    }

    /// The setting for payloads of `need` bytes: the smallest that is
    /// enough, else the largest that this driver can take.
    fn setting(&self, need: u32) -> Option<Alt> {
        let fits = |a: &&Alt| a.per > 0 && a.per as u64 <= PAGE_SIZE;
        let enough = self.alts.iter().filter(fits).filter(|a| a.per >= need).min_by_key(|a| a.per);
        enough.or_else(|| self.alts.iter().filter(fits).max_by_key(|a| a.per)).copied()
    }
}

/// Endpoint 0's ring, which a webcam's picture and microphone share.
pub type Ring0 = Arc<SpinLock<ProducerRing>>;

/// A camera that is plugged in.
struct Camera {
    ctl: usize,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: Found,
    ring0: Ring0,
    buf: u64,
    path: String,
    vendor: u32,
}

// The ring and buffer belong to the device; access goes through the lock.
unsafe impl Send for Camera {}

static CAMERAS: SpinLock<Vec<Camera>> = SpinLock::new(Vec::new());

/// The pictures on their way.
struct Stream {
    ctl: usize,
    slot: u32,
    dci: u32,
    alt: Alt,
    iface: u8,
    mode: Mode,
    ring: ProducerRing,
    /// A page for each transfer, then the ring's page.
    pages: Vec<u64>,
    waits: VecDeque<(u64, usize)>,
    next: usize,
    parts: Parts,
}

unsafe impl Send for Stream {}

static STREAM: SpinLock<Option<Stream>> = SpinLock::new(None);

/// Whole pictures out of packets.
struct Parts {
    mode: Mode,
    /// The picture being put together; whether it is still good.
    now: Vec<u8>,
    good: bool,
    /// The header's picture bit of the last packet.
    bit: Option<u8>,
    /// The newest whole one, and its number (0: none yet).
    done: Vec<u8>,
    seq: u32,
    /// The one a program is reading.
    held: Vec<u8>,
    held_seq: u32,
    broken: u32,
}

impl Parts {
    fn new(mode: Mode) -> Parts {
        // A JPEG of a camera is far smaller than its pixels.
        let room = mode.w as usize * mode.h as usize * if mode.mjpeg { 1 } else { 2 };
        let new = || Vec::with_capacity(room.max(64 * 1024));
        Parts { mode, now: new(), good: true, bit: None, done: new(), seq: 0, held: new(), held_seq: 0, broken: 0 }
    }

    /// One packet: its header (length, flags, …), then a piece of the
    /// picture.
    fn packet(&mut self, p: &[u8]) {
        let Some(&head) = p.first().filter(|&&h| h >= 2 && h as usize <= p.len()) else { return };
        let flags = p[1];
        if self.bit.is_some_and(|b| b != flags & 1) {
            // Another picture begins: the last one ends here.
            self.finish();
        }
        self.bit = Some(flags & 1);
        // Bit 6: the camera had trouble with this picture.
        self.good &= flags & 0x40 == 0;
        let piece = &p[head as usize..];
        if self.now.len() + piece.len() <= self.now.capacity() {
            self.now.extend_from_slice(piece);
        } else {
            self.good = false;
        }
        // Bit 1: the end of the picture.
        if flags & 2 != 0 {
            self.finish();
            self.bit = Some(flags & 1);
        }
    }

    fn finish(&mut self) {
        let whole = if self.mode.mjpeg {
            self.now.starts_with(&[0xFF, 0xD8])
        } else {
            self.now.len() == self.mode.w as usize * self.mode.h as usize * 2
        };
        if self.good && whole {
            core::mem::swap(&mut self.now, &mut self.done);
            self.seq += 1;
        } else if !self.now.is_empty() {
            self.broken += 1;
        }
        self.now.clear();
        self.good = true;
    }
}

/// What a program asked for: 0 nothing, `STOP`, or a mode (from 1).
static ASKED: AtomicU32 = AtomicU32::new(0);
const STOP: u32 = u32::MAX;
static ANSWER: SpinLock<Option<Result<Mode, &'static str>>> = SpinLock::new(None);
static ON: AtomicBool = AtomicBool::new(false);
/// When a program last asked for a picture (timer ticks).
static LOOKED: AtomicU64 = AtomicU64::new(0);

fn now() -> u64 {
    crate::sched::TICKS.load(Ordering::Relaxed)
}

/// Whether a camera is sending pictures.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// `usb::setup` found a camera.
#[allow(clippy::too_many_arguments)]
pub fn keep(
    ctl: usize,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: Found,
    ring0: Ring0,
    path: &str,
    vendor: u32,
    buf: u64,
) {
    crate::kprintln!("  USB port {}: a camera, {} picture sizes (CAMERA lists them)", path, found.modes.len());
    CAMERAS.lock().push(Camera { ctl, slot, slot_ctx, speed, found, ring0, buf, path: String::from(path), vendor });
}

/// Devices that were pulled out.
pub fn forget(ctl: usize, slots: &[u32]) {
    CAMERAS.lock().retain(|k| !(k.ctl == ctl && slots.contains(&k.slot)));
    let mut g = STREAM.lock();
    if g.as_ref().is_some_and(|s| s.ctl == ctl && slots.contains(&s.slot)) {
        if let Some(s) = g.take() {
            s.pages.iter().copied().for_each(frame::free);
        }
        ON.store(false, Ordering::Relaxed);
    }
}

/// An event of the camera's endpoint (true: it was ours).
pub fn event(ctl: usize, slot: u32, dci: u32, ev: &Trb) -> bool {
    let mut g = STREAM.lock();
    let Some(s) = g.as_mut().filter(|s| s.ctl == ctl && s.slot == slot && s.dci == dci) else { return false };
    let Some(at) = s.waits.iter().position(|w| w.0 == ev.param) else { return true };
    if at > 0 {
        // Intervals the controller skipped: a hole in the picture.
        s.parts.good = false;
        s.waits.drain(..at);
    }
    let Some((_, page)) = s.waits.pop_front() else { return true };
    let got = (s.alt.per as usize).saturating_sub((ev.status & 0xFF_FFFF) as usize);
    if matches!(ev.code(), crate::xhci::COMPLETION_SUCCESS | COMPLETION_SHORT) {
        let bytes = unsafe { core::slice::from_raw_parts(s.pages[page] as *const u8, got) };
        s.parts.packet(bytes);
    } else {
        s.parts.good = false;
    }
    true
}

/// The USB thread's part, after each round of events: starts and stops
/// what was asked for, and gives the camera room for the packets to come.
pub fn work(c: &mut Controller) {
    let asked = ASKED.load(Ordering::Acquire);
    let forgotten = on() && now().saturating_sub(LOOKED.load(Ordering::Relaxed)) > FORGOTTEN;
    if asked == STOP || forgotten {
        let ours = STREAM.lock().as_ref().map(|s| s.ctl == c.id);
        if ours == Some(true) {
            end(c);
        }
        if asked == STOP && ours != Some(false) {
            ASKED.store(0, Ordering::Release);
        }
    } else if asked != 0 {
        let running = STREAM.lock().as_ref().map(|s| s.ctl);
        if running == Some(c.id) {
            end(c);
        }
        if running.is_none_or(|r| r == c.id) {
            let mut n = asked as usize - 1;
            let mut cams = CAMERAS.lock();
            let at = cams.iter().position(|k| {
                let here = n < k.found.modes.len();
                if !here {
                    n -= k.found.modes.len();
                }
                here
            });
            match at.map(|i| &mut cams[i]) {
                Some(k) if k.ctl != c.id => {}
                Some(k) => {
                    ASKED.store(0, Ordering::Release);
                    let mode = k.found.modes[n];
                    let said = begin(c, k, mode);
                    *ANSWER.lock() = Some(said);
                }
                None => {
                    ASKED.store(0, Ordering::Release);
                    *ANSWER.lock() = Some(Err("no such camera or size"));
                }
            }
        }
    }
    let mut g = STREAM.lock();
    let Some(s) = g.as_mut().filter(|s| s.ctl == c.id) else { return };
    // Packets a transfer has, in bursts (TBC and TLBPC of the xHCI rules).
    let a = s.alt;
    let packets = a.per.div_ceil(a.maxp).max(1);
    let bursts = packets.div_ceil(a.burst);
    let last = packets - (bursts - 1) * a.burst;
    let shape = (bursts - 1).min(3) << 7 | (last - 1) << 16;
    let mut rang = false;
    while s.waits.len() < AHEAD {
        let k = s.next % AHEAD;
        // Each has its event, every eighth wakes the processor.
        let quiet = if s.next % 8 == 7 { 0 } else { TRB_BEI };
        let at =
            s.ring.push(Trb { param: s.pages[k], status: a.per, control: TRB_ISOCH << 10 | SIA | IOC | quiet | shape });
        s.waits.push_back((at, k));
        s.next += 1;
        rang = true;
    }
    if rang {
        c.doorbell(s.slot, s.dci);
    }
}

/// Agrees on `mode` with the camera and opens its endpoint.
fn begin(c: &mut Controller, k: &mut Camera, mode: Mode) -> Result<Mode, &'static str> {
    let iface = k.found.stream.ok_or("not a camera")?;
    let (slot, buf) = (k.slot, k.buf);
    let mut ring0 = k.ring0.lock();
    // The size of the probe block by the class's version.
    let len: u16 = match k.found.version {
        0..=0x010F => 26,
        0x0110..=0x014F => 34,
        _ => 48,
    };
    let put = |at: u64, b: &[u8]| {
        for (n, &x) in b.iter().enumerate() {
            unsafe { ((buf + at) as *mut u8).add(n).write_volatile(x) };
        }
    };
    let ask = |interval: u32| {
        unsafe { (buf as *mut u8).write_bytes(0, 64) };
        // Keep the interval; the format, the frame, the interval.
        put(0, &[1, 0, mode.format, mode.frame]);
        put(4, &interval.to_le_bytes());
    };
    ask(mode.interval);
    crate::usb::control(c, &mut ring0, slot, (0x21, 0x01, 0x0100, iface as u16, len), buf)
        .map_err(|_| "the camera refused that size")?;
    crate::usb::control(c, &mut ring0, slot, (0xA1, 0x81, 0x0100, iface as u16, len), buf)
        .map_err(|_| "the camera did not say how it will send")?;
    // Its own words back: that is what is agreed on.
    let need = unsafe { ((buf + 22) as *const u32).read_unaligned() };
    crate::usb::control(c, &mut ring0, slot, (0x21, 0x01, 0x0200, iface as u16, len), buf)
        .map_err(|_| "the camera did not take the agreement")?;
    let a = k.found.setting(need).ok_or("the camera sends in a way this driver does not know (bulk)")?;
    crate::usb::control(c, &mut ring0, slot, (0x01, 11, a.alt as u16, iface as u16, 0), buf)?;
    let dci = (a.ep & 0xF) as u32 * 2 + 1;
    // The interval as a power of 125 us.
    let interval = (a.interval.clamp(1, 16) - 1) as u32 + if k.speed >= 3 { 0 } else { 3 };
    let ring = ProducerRing::new().ok_or("no memory")?;
    let mut pages = Vec::new();
    for _ in 0..AHEAD + 1 {
        match frame::alloc() {
            Some(p) => {
                unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
                pages.push(p);
            }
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
        w(ep, 0, interval << 16 | a.mult << 8);
        // No retries for isochronous; type 5 = Isoch IN; burst and size.
        w(ep, 1, 5 << 3 | (a.burst - 1) << 8 | a.maxp << 16);
        w(ep, 2, ring.base as u32 | 1);
        w(ep, 3, (ring.base >> 32) as u32);
        w(ep, 4, a.per | a.per << 16);
    }
    let ok = c
        .command(Trb { param: context, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | slot << 24 })
        .is_some_and(|ev| ev.code() == crate::xhci::COMPLETION_SUCCESS);
    frame::free(context);
    if !ok {
        pages.iter().copied().for_each(frame::free);
        let _ = crate::usb::control(c, &mut ring0, slot, (0x01, 11, 0, iface as u16, 0), buf);
        return Err("the USB controller has no room for the camera's stream");
    }
    *STREAM.lock() = Some(Stream {
        ctl: k.ctl,
        slot,
        dci,
        alt: a,
        iface,
        mode,
        ring,
        pages,
        waits: VecDeque::new(),
        next: 0,
        parts: Parts::new(mode),
    });
    LOOKED.store(now(), Ordering::Relaxed);
    ON.store(true, Ordering::Relaxed);
    Ok(mode)
}

/// Stops the endpoint, sets the interface back to the quiet setting (the
/// camera's light goes out) and gives the memory back.
fn end(c: &mut Controller) {
    let Some(s) = STREAM.lock().take() else { return };
    ON.store(false, Ordering::Relaxed);
    let _ = c.command(Trb { param: 0, status: 0, control: TRB_STOP_ENDPOINT << 10 | s.dci << 16 | s.slot << 24 });
    let mut cams = CAMERAS.lock();
    if let Some(k) = cams.iter_mut().find(|k| k.ctl == s.ctl && k.slot == s.slot) {
        let _ = crate::usb::control(c, &mut k.ring0.lock(), k.slot, (0x01, 11, 0, s.iface as u16, 0), k.buf);
        if let Some(input) = frame::alloc() {
            unsafe {
                (input as *mut u8).write_bytes(0, PAGE_SIZE as usize);
                let w = |dword: u64, v: u32| ((input + 4 * dword) as *mut u32).write_volatile(v);
                w(0, 1 << s.dci);
                w(1, 1);
                let slot = (input + c.ctx_size) as *mut u32;
                slot.write_volatile(k.slot_ctx[0] | 31 << 27);
                slot.add(1).write_volatile(k.slot_ctx[1]);
                slot.add(2).write_volatile(k.slot_ctx[2]);
            }
            let _ = c.command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | k.slot << 24 });
            frame::free(input);
        }
    }
    s.pages.iter().copied().for_each(frame::free);
}

/// The cameras and what each can send, a line each: `camera <port>
/// <vendor:product>`, then `<n> <w>x<h> mjpeg|yuy2 <fps>`.
fn list() -> String {
    use core::fmt::Write;
    let mut t = String::new();
    let mut n = 0;
    for k in CAMERAS.lock().iter() {
        let _ = writeln!(t, "camera {} {:04x}:{:04x}", k.path, k.vendor >> 16, k.vendor & 0xFFFF);
        for m in &k.found.modes {
            let _ = writeln!(t, "{} {}x{} {} {}", n, m.w, m.h, if m.mjpeg { "mjpeg" } else { "yuy2" }, m.fps());
            n += 1;
        }
    }
    t
}

fn start(k: usize) -> Result<Mode, &'static str> {
    if CAMERAS.lock().is_empty() {
        return Err("there is no camera");
    }
    LOOKED.store(now(), Ordering::Relaxed);
    ANSWER.lock().take();
    ASKED.store(k as u32 + 1, Ordering::Release);
    for _ in 0..300 {
        crate::sched::sleep(1);
        if let Some(said) = ANSWER.lock().take() {
            return said;
        }
    }
    ASKED.store(0, Ordering::Release);
    Err("the camera did not answer")
}

/// The newest picture, held for reading: `<seq> <w> <h> mjpeg|yuy2 <bytes>
/// <broken>`, or `none`.
fn take() -> String {
    LOOKED.store(now(), Ordering::Relaxed);
    let mut g = STREAM.lock();
    let Some(s) = g.as_mut() else { return String::from("off") };
    let p = &mut s.parts;
    if p.seq == p.held_seq {
        return alloc::format!("none {}", p.broken);
    }
    core::mem::swap(&mut p.done, &mut p.held);
    p.held_seq = p.seq;
    let m = s.mode;
    let kind = if m.mjpeg { "mjpeg" } else { "yuy2" };
    alloc::format!("{} {} {} {} {} {}", p.held_seq, m.w, m.h, kind, p.held.len(), p.broken)
}

/// `hardware` call 61: `list`, `start <n>`, `take`, `read <byte>`, `stop`.
pub fn call(b: &mut [u8]) -> usize {
    let end = b.iter().take(32).position(|&c| c == 0).unwrap_or(b.len().min(32));
    let mut words = [0u8; 32];
    words[..end].copy_from_slice(&b[..end]);
    let ask = core::str::from_utf8(&words[..end]).unwrap_or("");
    let number = |word: &str| ask.strip_prefix(word).and_then(|n| n.trim().parse::<usize>().ok());
    if let Some(at) = number("read ") {
        let g = STREAM.lock();
        let Some(s) = g.as_ref() else { return 0 };
        let from = s.parts.held.get(at..).unwrap_or(&[]);
        let n = from.len().min(b.len());
        b[..n].copy_from_slice(&from[..n]);
        return n;
    }
    let said = match ask {
        "list" => list(),
        "take" => take(),
        "stop" => {
            ASKED.store(STOP, Ordering::Release);
            // Until the USB thread did it, so that a start right after
            // it is not taken for the same.
            for _ in 0..100 {
                if ASKED.load(Ordering::Acquire) != STOP {
                    break;
                }
                crate::sched::sleep(1);
            }
            String::from("ok")
        }
        _ => match number("start ") {
            Some(k) => match start(k) {
                Ok(m) => alloc::format!("ok {} {} {}", m.w, m.h, m.fps()),
                Err(e) => alloc::format!("error {}", e),
            },
            None => String::from("error words: list, start <n>, take, read <byte>, stop"),
        },
    };
    let n = said.len().min(b.len());
    b[..n].copy_from_slice(&said.as_bytes()[..n]);
    n
}

/// A camera as descriptors, then two pictures as packets: one whole, one
/// with a hole.
pub fn self_test() -> bool {
    let mut f = Found::default();
    let mut frame_desc = [0u8; 34];
    frame_desc[..9].copy_from_slice(&[34, 0x24, 7, 1, 0, 0x80, 2, 0xE0, 1]);
    frame_desc[21..25].copy_from_slice(&666_666u32.to_le_bytes());
    frame_desc[25] = 2;
    frame_desc[26..30].copy_from_slice(&333_333u32.to_le_bytes());
    frame_desc[30..34].copy_from_slice(&166_666u32.to_le_bytes());
    for d in [
        &[9, 4, 0, 0, 1, 0x0E, 1, 0, 0][..],
        &[13, 0x24, 1, 0x10, 1, 0, 0, 0, 0, 0, 0, 1, 1],
        &[9, 4, 1, 0, 0, 0x0E, 2, 0, 0],
        &[11, 0x24, 6, 1, 1, 1, 1, 0, 0, 0, 0],
        &frame_desc,
        &[9, 4, 1, 1, 1, 0x0E, 2, 0, 0],
        &[7, 5, 0x81, 5, 0x00, 0x02, 1],
        &[9, 4, 1, 2, 1, 0x0E, 2, 0, 0],
        &[7, 5, 0x81, 5, 0x00, 0x14, 1],
    ] {
        f.descriptor(d);
    }
    let mode = Mode { format: 1, frame: 1, w: 640, h: 480, mjpeg: true, interval: 333_333 };
    let read = f.modes == [mode] && mode.fps() == 30 && f.version == 0x0110;
    // 0x1400: 1024 bytes, three a time.
    let settings = f.setting(500).is_some_and(|a| a.alt == 1 && a.per == 512)
        && f.setting(3000).is_some_and(|a| a.alt == 2 && a.per == 3072);
    let mut p = Parts::new(mode);
    p.packet(&[2, 0, 0xFF, 0xD8, 1]);
    p.packet(&[2, 2, 2, 0xFF, 0xD9]);
    let one = p.seq == 1 && p.done == [0xFF, 0xD8, 1, 2, 0xFF, 0xD9];
    // The second lost its start; the third has no end mark of its own.
    p.packet(&[2, 1, 7, 7]);
    p.packet(&[2, 0, 0xFF, 0xD8, 3]);
    p.packet(&[2, 1, 0xFF]);
    read && settings && one && p.seq == 2 && p.broken == 1 && p.done == [0xFF, 0xD8, 3]
}
