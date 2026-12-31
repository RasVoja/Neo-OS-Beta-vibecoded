//! USB Bluetooth adapters, step 627: only the pipe. Commands go out on
//! endpoint 0, events come in on the interrupt endpoint, data both ways on
//! the bulk pair (the USB transport of Bluetooth's HCI, Core 5.4, volume 4,
//! part B). Everything Bluetooth itself (looking, pairing, keys, reports)
//! is the program `bin/bluetooth` in user mode, which reaches this through
//! `hardware` call 62 with a handle of its own; if it breaks, the kernel
//! and the other mice and keyboards do not notice.
//!
//! Inspired by: btusb (Marcel Holtmann, Linux, 2005).

use crate::mem::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use crate::usb::{control, TRB_CONFIGURE_ENDPOINT, TRB_RESET_ENDPOINT, TRB_SET_DEQUEUE};
use crate::xhci::{Controller, ProducerRing, Trb, COMPLETION_SUCCESS};
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const TRB_NORMAL: u32 = 1;
const IOC: u32 = 1 << 5;
const ISP: u32 = 1 << 2;
const COMPLETION_SHORT: u32 = 13;
/// Packets kept for the program; a slow one loses the oldest. A telephone
/// may send a file in packets of 27 bytes, 150 of them at a time.
const WAITING: usize = 1024;

/// The endpoints of the adapter's first interface, while the descriptors
/// are read: (address, packet size, interval).
#[derive(Default)]
pub struct Found {
    ours: bool,
    done: bool,
    events: Option<(u8, u16, u8)>,
    data_in: Option<(u8, u16, u8)>,
    data_out: Option<(u8, u16, u8)>,
}

impl Found {
    pub fn descriptor(&mut self, d: &[u8]) {
        match d {
            [_, 4, _, alt, _, class, sub, proto, ..] => {
                // The second interface with the same class is for sound.
                self.done |= self.data_out.is_some();
                self.ours = !self.done && *alt == 0 && (*class, *sub, *proto) == (0xE0, 1, 1);
            }
            [_, 5, address, kind, lo, hi, interval, ..] if self.ours => {
                let ep = Some((*address, u16::from_le_bytes([*lo, *hi]) & 0x7FF, *interval));
                match (kind & 3, address & 0x80 != 0) {
                    (3, true) => self.events = ep,
                    (2, true) => self.data_in = ep,
                    (2, false) => self.data_out = ep,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn is_adapter(&self) -> bool {
        self.events.is_some() && self.data_in.is_some() && self.data_out.is_some()
    }
}

/// An endpoint that brings packets in, one USB packet a transfer (so that
/// a message that ends with a full packet is not waited on), and the
/// message being put together.
struct Pipe {
    dci: u32,
    size: u32,
    ring: ProducerRing,
    page: u64,
    halted: bool,
    message: Vec<u8>,
}

struct Adapter {
    ctl: usize,
    slot: u32,
    ring0: ProducerRing,
    buf: u64,
    events: Pipe,
    data: Pipe,
    out: ProducerRing,
    out_dci: u32,
    out_page: u64,
    /// Events come in on the data pipe too (Intel's loader does that until
    /// its firmware runs).
    loader: bool,
}

// The rings belong to the driver; access goes through the lock.
unsafe impl Send for Adapter {}

static ADAPTER: SpinLock<Option<Adapter>> = SpinLock::new(None);
/// For the program: a letter, then bytes. `e` an event, `d` data, `n` a new
/// adapter (vendor, product), `g` it is gone, `a` words from the user.
static QUEUE: SpinLock<VecDeque<Vec<u8>>> = SpinLock::new(VecDeque::new());
/// What the program last told about itself, for whoever asks.
static STATE: SpinLock<String> = SpinLock::new(String::new());
/// The desk runs: the program may be started.
static DESK: AtomicBool = AtomicBool::new(false);
/// When the program last asked for packets (0: never).
static READ_AT: AtomicU64 = AtomicU64::new(0);

fn now() -> u64 {
    crate::sched::TICKS.load(Ordering::Relaxed)
}

fn tell(letter: u8, bytes: &[u8]) {
    let mut m = Vec::with_capacity(1 + bytes.len());
    m.push(letter);
    m.extend_from_slice(bytes);
    {
        let mut q = QUEUE.lock();
        if q.len() >= WAITING {
            q.pop_front();
        }
        q.push_back(m);
    }
    crate::irq::fire(crate::irq::BLUETOOTH);
}

/// The desk starts; and so does the program, if there is an adapter.
pub fn desk_starts() {
    DESK.store(true, Ordering::Release);
    if ADAPTER.lock().is_some() {
        start_program();
    }
}

/// Whether the program has not asked for anything for five seconds.
pub fn silent() -> bool {
    now().saturating_sub(READ_AT.load(Ordering::Relaxed)) > 500
}

fn start_program() {
    use crate::process::{Cap, Volume};
    let Some(file) = crate::bootfs::image().and_then(|f| f.find("bin/bluetooth")) else { return };
    crate::irq::claim(crate::irq::BLUETOOTH);
    crate::usbaudio::headphones(0);
    READ_AT.store(now().max(1), Ordering::Relaxed);
    let disk = if crate::virtio_blk::sectors().is_some() { Volume::Disk } else { Volume::Absent };
    let caps = alloc::vec![Cap::Radio, Cap::Dir(disk), Cap::Dir(Volume::Boot)];
    if let Err(e) = crate::process::spawn_elf("bluetooth", file, caps, false) {
        crate::kprintln!("Bluetooth service refused: {}", e);
    }
}

/// `usb::setup` found an adapter: opens its endpoints.
#[allow(clippy::too_many_arguments)]
pub fn keep(
    c: &mut Controller,
    slot: u32,
    slot_ctx: [u32; 3],
    speed: u32,
    found: &Found,
    ring0: ProducerRing,
    path: &str,
    vendor: u32,
    buf: u64,
) -> Result<(), &'static str> {
    if ADAPTER.lock().is_some() {
        return Err("another Bluetooth adapter is in use");
    }
    let (Some(ev), Some(di), Some(dout)) = (found.events, found.data_in, found.data_out) else {
        return Err("not an adapter");
    };
    let mut pages = Vec::new();
    for _ in 0..7 {
        match frame::alloc() {
            Some(p) => {
                unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
                pages.push(p);
            }
            None => {
                pages.into_iter().for_each(frame::free);
                return Err("no memory");
            }
        }
    }
    // Three rings, two pages of packets in, one out, one for the contexts.
    let context = pages[6];
    let ring = |p: u64| ProducerRing::at(p);
    let dci = |address: u8| (address & 0xF) as u32 * 2 + (address >> 7) as u32;
    let kinds = [(ev, 7u32, pages[0]), (di, 6, pages[1]), (dout, 2, pages[2])];
    let most = kinds.iter().map(|k| dci(k.0 .0)).max().unwrap_or(1);
    let cs = c.ctx_size;
    unsafe {
        let w = |ctx: u64, dword: u64, v: u32| ((context + ctx * cs + 4 * dword) as *mut u32).write_volatile(v);
        w(0, 1, kinds.iter().fold(1, |m, k| m | 1 << dci(k.0 .0)));
        w(1, 0, slot_ctx[0] | most << 27);
        w(1, 1, slot_ctx[1]);
        w(1, 2, slot_ctx[2]);
        for ((address, size, interval), kind, ring) in kinds {
            let ep = 1 + dci(address) as u64;
            let size = size.max(1) as u32;
            if kind == 7 {
                w(ep, 0, crate::usb::interval(speed, interval) << 16);
            }
            w(ep, 1, 3 << 1 | kind << 3 | size << 16);
            w(ep, 2, ring as u32 | 1);
            w(ep, 3, (ring >> 32) as u32);
            w(ep, 4, size | if kind == 7 { size << 16 } else { 0 });
        }
    }
    let ok = c
        .command(Trb { param: context, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | slot << 24 })
        .is_some_and(|ev| ev.code() == COMPLETION_SUCCESS);
    pages.pop();
    frame::free(context);
    if !ok {
        pages.into_iter().for_each(frame::free);
        return Err("its endpoints could not be opened");
    }
    let pipe = |e: (u8, u16, u8), r: u64, page: u64| Pipe {
        dci: dci(e.0),
        size: e.1.clamp(1, 1024) as u32,
        ring: ring(r),
        page,
        halted: false,
        message: Vec::new(),
    };
    let mut a = Adapter {
        ctl: c.id,
        slot,
        ring0,
        buf,
        events: pipe(ev, pages[0], pages[3]),
        data: pipe(di, pages[1], pages[4]),
        out: ring(pages[2]),
        out_dci: dci(dout.0),
        out_page: pages[5],
        loader: false,
    };
    a.events.fill(c, slot);
    a.data.fill(c, slot);
    *ADAPTER.lock() = Some(a);
    crate::kprintln!("  USB port {}: Bluetooth (BLUETOOTH shows what is near)", path);
    tell(b'n', &vendor.to_be_bytes());
    if DESK.load(Ordering::Acquire) && READ_AT.load(Ordering::Relaxed) == 0 {
        start_program();
    }
    Ok(())
}

impl Pipe {
    /// Gives the endpoint all its buffers.
    fn fill(&mut self, c: &Controller, slot: u32) {
        for k in 0..(PAGE_SIZE / self.size as u64).min(16) {
            self.queue(self.page + k * self.size as u64);
        }
        c.doorbell(slot, self.dci);
    }

    fn queue(&mut self, buffer: u64) {
        self.ring.push(Trb { param: buffer, status: self.size, control: TRB_NORMAL << 10 | IOC | ISP });
    }

    /// Adds a packet; true when the message is whole. An event says its
    /// length in its second byte, data in the third and fourth.
    fn add(&mut self, piece: &[u8], event: bool) -> bool {
        self.message.extend_from_slice(piece);
        let m = &self.message;
        let whole = match (event, m.len()) {
            (true, 0..=1) | (false, 0..=3) => return false,
            (true, _) => 2 + m[1] as usize,
            (false, _) => 4 + u16::from_le_bytes([m[2], m[3]]) as usize,
        };
        if m.len() > whole || whole > 4096 {
            // Out of step: begin anew with the next one.
            self.message.clear();
            return false;
        }
        m.len() == whole
    }
}

/// Devices that were pulled out.
pub fn forget(ctl: usize, slots: &[u32]) {
    let mut g = ADAPTER.lock();
    if g.as_ref().is_some_and(|a| a.ctl == ctl && slots.contains(&a.slot)) {
        if let Some(a) = g.take() {
            for p in [a.events.ring.base, a.events.page, a.data.ring.base, a.data.page, a.out.base, a.out_page] {
                frame::free(p);
            }
        }
        drop(g);
        QUEUE.lock().clear();
        crate::usbaudio::headphones(0);
        tell(b'g', &[]);
    }
}

/// An event of the adapter's endpoints (true: it was ours).
pub fn event(ctl: usize, slot: u32, dci: u32, ev: &Trb) -> bool {
    let mut g = ADAPTER.lock();
    let Some(a) = g.as_mut().filter(|a| a.ctl == ctl && a.slot == slot) else { return false };
    let (p, event) = match dci {
        d if d == a.events.dci => (&mut a.events, true),
        d if d == a.data.dci => (&mut a.data, a.loader),
        // Something sent that nobody waits for any more.
        _ => return true,
    };
    if !matches!(ev.code(), COMPLETION_SUCCESS | COMPLETION_SHORT) {
        p.halted = matches!(ev.code(), 3 | 4 | 6);
        return true;
    }
    let trb = unsafe { (ev.param as *const Trb).read_volatile() };
    let got = p.size.saturating_sub(ev.status & 0xFF_FFFF) as usize;
    if trb.param < p.page || trb.param >= p.page + PAGE_SIZE {
        return true;
    }
    let bytes = unsafe { core::slice::from_raw_parts(trb.param as *const u8, got) };
    if p.add(bytes, event) {
        let m = core::mem::take(&mut p.message);
        tell(if event { b'e' } else { b'd' }, &m);
    }
    p.queue(trb.param);
    RANG.store(true, Ordering::Relaxed);
    true
}

/// Buffers were given back and the controller has not been told.
static RANG: AtomicBool = AtomicBool::new(false);

/// The USB thread's part, after each round of events.
pub fn work(c: &mut Controller) {
    let mut g = ADAPTER.lock();
    let Some(a) = g.as_mut().filter(|a| a.ctl == c.id) else { return };
    let rang = RANG.swap(false, Ordering::Relaxed);
    for p in [&mut a.events, &mut a.data] {
        if p.halted {
            // A transaction error halted it: reset it and start its ring
            // again where the driver stands.
            p.halted = false;
            p.message.clear();
            let to = p.dci << 16 | a.slot << 24;
            let _ = c.command(Trb { param: 0, status: 0, control: TRB_RESET_ENDPOINT << 10 | to });
            let _ = c.command(Trb { param: p.ring.enqueue(), status: 0, control: TRB_SET_DEQUEUE << 10 | to });
            p.fill(c, a.slot);
        } else if rang {
            c.doorbell(a.slot, p.dci);
        }
    }
}

/// For the Bar: 0 no adapter, 1 off, 2 on, 3 something is connected, 4 a
/// file waits for the person's yes.
pub fn for_the_bar() -> u8 {
    if ADAPTER.lock().is_none() {
        return 0;
    }
    let s = STATE.lock();
    if s.lines().any(|l| l.starts_with("file in ") && l.contains(" ask ")) {
        4
    } else if s.contains(" paired on ") {
        3
    } else if s.starts_with("adapter off") {
        1
    } else {
        2
    }
}

/// Sends a command or data; the program waits until it is on its way.
fn send(data: bool, bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > PAGE_SIZE as usize {
        return false;
    }
    for _ in 0..200 {
        let Some(ctl) = ADAPTER.lock().as_ref().map(|a| a.ctl) else { return false };
        // The controller first, the adapter second: as the USB thread does.
        let done = crate::xhci::with_id(ctl, |c| {
            let mut g = ADAPTER.lock();
            let Some(a) = g.as_mut() else { return false };
            let page = if data { a.out_page } else { a.buf };
            unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), page as *mut u8, bytes.len()) };
            if !data {
                let setup = (0x20, 0, 0, 0, bytes.len() as u16);
                return control(c, &mut a.ring0, a.slot, setup, page).is_ok();
            }
            let at = a.out.push(Trb { param: page, status: bytes.len() as u32, control: TRB_NORMAL << 10 | IOC });
            c.doorbell(a.slot, a.out_dci);
            c.wait_event(|ev| ev.kind() == crate::usb::TRB_TRANSFER_DONE && ev.param == at)
                .is_some_and(|ev| ev.code() == COMPLETION_SUCCESS)
        });
        match done {
            Some(ok) => return ok,
            // Another device is being set up on it.
            None => crate::sched::sleep(1),
        }
    }
    false
}

/// `hardware` call 62. The first byte says what is asked.
///
/// The program with the radio: `r <ticks>` the next message, `c` and `d`
/// send a command or data, `b <0|1>` the loader's way of sending events,
/// `s` its state as text, `k <code> <down>` a key, `m <x> <y> <buttons>
/// <wheel>` movement, `u <usage>` a player's button, `h <rate>` headphones came or went, `w` whether sound
/// waits for them, `p <frames>` the next frames of it. Everybody else: `l` the state, `q` words for the
/// program.
pub fn call(b: &mut [u8], radio: bool) -> usize {
    let Some((&what, rest)) = b.split_first() else { return 0 };
    let word =
        |k: usize| u16::from_le_bytes([rest.get(k).copied().unwrap_or(0), rest.get(k + 1).copied().unwrap_or(0)]);
    // Sizes of what is sent come first: the buffer may be larger.
    let sized = || rest.get(2..2 + word(0) as usize).unwrap_or(&[]);
    match (what, radio) {
        (b'r', true) => {
            let ticks = word(0) as u64;
            READ_AT.store(now().max(1), Ordering::Relaxed);
            let mut m = QUEUE.lock().pop_front();
            if m.is_none() && ticks > 0 {
                crate::irq::wait_for(&[crate::irq::BLUETOOTH], ticks);
                m = QUEUE.lock().pop_front();
            }
            let m = m.unwrap_or_default();
            let n = m.len().min(b.len());
            b[..n].copy_from_slice(&m[..n]);
            n
        }
        (b'c' | b'd', true) => {
            let m = Vec::from(sized());
            send(what == b'd', &m) as usize
        }
        (b'b', true) => {
            if let Some(a) = ADAPTER.lock().as_mut() {
                a.loader = rest.first() == Some(&1);
                a.data.message.clear();
            }
            1
        }
        (b's', true) => {
            *STATE.lock() = String::from_utf8_lossy(sized()).into_owned();
            1
        }
        (b'k', true) => {
            let (code, down) = (word(0), word(2) != 0);
            crate::reset::key(code, down);
            crate::keys::event(code, down);
            1
        }
        // A player's button on headphones or a keyboard: the desk's.
        (b'u', true) => {
            crate::input::desk_message(crate::input::MEDIA, word(0) as u64);
            1
        }
        (b'm', true) => {
            let (x, y, wheel) = (word(0) as i16 as i64, word(2) as i16 as i64, word(6) as i16 as i64);
            crate::pointer::moved(x, y, (word(4) & 0x1F) as u64);
            crate::pointer::wheel(wheel);
            1
        }
        // Step 628: headphones play at this rate; 0, they are gone.
        (b'h', true) => {
            crate::usbaudio::headphones(word(0) as u32);
            1
        }
        (b'w', true) => crate::usbaudio::ear_waits() as usize,
        (b'p', true) => {
            let n = (4 * word(0) as usize).min(b.len()).min(4096);
            crate::usbaudio::ear_pull(&mut b[..n])
        }
        (b'l', false) => {
            let here = ADAPTER.lock().is_some();
            let s = STATE.lock();
            let t = if here && !s.is_empty() {
                s.as_str()
            } else if here {
                "adapter starting"
            } else {
                "adapter absent"
            };
            let n = t.len().min(b.len());
            b[..n].copy_from_slice(&t.as_bytes()[..n]);
            n
        }
        (b'q', false) => {
            if ADAPTER.lock().is_none() {
                return 0;
            }
            let end = rest.iter().take(300).position(|&c| c == 0).unwrap_or(rest.len().min(300));
            tell(b'a', &rest[..end]);
            // Five seconds without a question: it has stopped.
            if DESK.load(Ordering::Acquire) && silent() {
                start_program();
            }
            1
        }
        _ => 0,
    }
}
