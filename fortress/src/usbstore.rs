//! USB sticks and disks (step 526): USB mass storage, Bulk-Only Transport,
//! with SCSI commands, on the xHCI driver.
//!
//! When usb.rs finds an interface of class 08 (mass storage), subclass 06
//! (SCSI) and protocol 50 (Bulk-Only), it keeps the two bulk endpoints.
//! Here they are added to the device's slot (Configure Endpoint) and the
//! stick is asked what it is (INQUIRY), waited for (TEST UNIT READY), and
//! measured (READ CAPACITY). Every command then goes the Bulk-Only way: a
//! 31-byte Command Block Wrapper on the OUT endpoint, the data, and a
//! 13-byte Command Status Wrapper on the IN endpoint. A stalled endpoint
//! is reset and cleared (CLEAR_FEATURE ENDPOINT_HALT) and the status read
//! again, as the specification asks.
//!
//! The data goes through 16 pages of the stick's own (64 KiB a command),
//! one transfer descriptor of chained TRBs. A stick plugged in while Neo
//! runs is set up by the USB thread; one pulled out is forgotten with its
//! memory, and its volume (`USB0:`) goes away.
//!
//! UAS (USB Attached SCSI, step 1407): a disk or stick that offers it is
//! driven over its four pipes (command, status, data in, data out). On
//! USB 3 the status and data pipes use one stream each (the controller's
//! stream context array), on USB 2 the device says "ready" on the status
//! pipe before the data moves. If UAS does not work, a device that also
//! speaks Bulk-Only falls back to it; `neo.uas=off` on the start line
//! turns UAS off.
//!
//! Inspired by: the Amiga's `DF0:` that appears when a disk goes in
//! (AmigaOS, 1985), Linux usb-storage (2000), and the USB Mass Storage
//! Class Bulk-Only Transport specification (1999).

use crate::mem::{frame, PAGE_SIZE};
use crate::sync::SpinLock;
use crate::usb::{Device, Kind};
use crate::xhci::{Controller, ProducerRing, Trb, COMPLETION_SUCCESS};
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};

const TRB_NORMAL: u32 = 1;
const TRB_CONFIGURE_ENDPOINT: u32 = 12;
const TRB_RESET_ENDPOINT: u32 = 14;
const TRB_STOP_ENDPOINT: u32 = 15;
const TRB_SET_DEQUEUE: u32 = 16;
const TRB_TRANSFER_DONE: u32 = 32;
const COMPLETION_SHORT: u32 = 13;
const COMPLETION_STALL: u32 = 6;
const ISP: u32 = 1 << 2;
const CHAIN: u32 = 1 << 4;
const IOC: u32 = 1 << 5;

/// Pages for the data of one command: 64 KiB.
const DATA_PAGES: usize = 16;
pub const MAX_BYTES: usize = DATA_PAGES * PAGE_SIZE as usize;

/// Commands sent to sticks and bytes moved, for the log and tests.
pub static COMMANDS: AtomicU64 = AtomicU64::new(0);
pub static BYTES_READ: AtomicU64 = AtomicU64::new(0);
pub static BYTES_WRITTEN: AtomicU64 = AtomicU64::new(0);
/// UAS turned off on the start line (`neo.uas=off`, step 1407).
pub static UAS_OFF: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Sticks driven over UAS, and UAS starts that fell back to Bulk-Only.
pub static UAS_STICKS: AtomicU64 = AtomicU64::new(0);
pub static UAS_FELL_BACK: AtomicU64 = AtomicU64::new(0);
/// Sticks set up since boot, and ones that went away.
pub static ATTACHED: AtomicU64 = AtomicU64::new(0);
/// Bumped whenever a stick comes or goes, so mounts know to look again.
pub static GENERATION: AtomicU64 = AtomicU64::new(0);

/// One USB stick or disk.
pub struct Stick {
    ctl: usize,
    slot: u32,
    /// The port path ("3" or "3.2"), for the listing.
    pub path: String,
    /// Vendor and product from INQUIRY ("SanDisk Cruzer Blade").
    pub name: String,
    iface: u8,
    in_addr: u8,
    out_addr: u8,
    in_dci: u32,
    out_dci: u32,
    in_size: u16,
    out_size: u16,
    in_ring: ProducerRing,
    out_ring: ProducerRing,
    control: ProducerRing,
    /// CBW and CSW buffer, and the data pages.
    cmd: u64,
    data: [u64; DATA_PAGES],
    /// Every page it owns (rings, input context, buffers), freed when it goes.
    pages: Vec<u64>,
    tag: u32,
    /// Bytes per block (512 on almost every stick) and blocks.
    pub block: u32,
    pub blocks: u64,
    /// The stick's write-protect switch (MODE SENSE).
    pub read_only: bool,
    /// A number that stays with it while it is plugged in.
    pub id: u64,
    /// UAS pipes (step 1407); None for Bulk-Only.
    uas: Option<Uas>,
}

/// The two UAS pipes besides data (the data pipes are in_* and out_*).
struct Uas {
    cmd_dci: u32,
    status_dci: u32,
    cmd_ring: ProducerRing,
    status_ring: ProducerRing,
    /// USB 3: status and data go on stream 1.
    streams: bool,
}

/// A transfer queued on a ring, waited for later (UAS has three at once).
struct Td {
    dci: u32,
    at: Vec<u64>,
    sizes: Vec<usize>,
    /// Bytes moved, once it is done.
    done: Option<usize>,
}

/// Queues `len` bytes over `pages` on `ring` as one transfer descriptor.
fn queue_td(ring: &mut ProducerRing, dci: u32, pages: &[u64], len: usize, packet: usize) -> Td {
    let page = PAGE_SIZE as usize;
    let (mut at, mut sizes) = (Vec::new(), Vec::new());
    let mut left = len;
    for &p in pages {
        if left == 0 {
            break;
        }
        let n = left.min(page - (p as usize % page));
        left -= n;
        let td_size = left.div_ceil(packet.max(8)).min(31) as u32;
        let flags = if left > 0 { CHAIN | ISP } else { IOC | ISP };
        at.push(ring.push(Trb { param: p, status: n as u32 | td_size << 17, control: TRB_NORMAL << 10 | flags }));
        sizes.push(n);
    }
    Td { dci, at, sizes, done: None }
}

// The rings and pages belong to the driver; access goes through the lock.
unsafe impl Send for Stick {}

static STICKS: SpinLock<Vec<Stick>> = SpinLock::new(Vec::new());
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn zeroed_page() -> Option<u64> {
    let p = frame::alloc()?;
    unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
    Some(p)
}

/// The xHCI endpoint context index of endpoint address `a`.
fn dci(a: u8) -> u32 {
    (a & 0xF) as u32 * 2 + if a & 0x80 != 0 { 1 } else { 0 }
}

/// Sets up every stick among `devices` (just enumerated on controller `c`).
pub fn attach(c: &mut Controller, devices: &mut [Device]) {
    for d in devices.iter_mut().filter(|d| d.error.is_none() && d.kind == Kind::Storage) {
        let Some(eps) = d.storage.take() else { continue };
        match start(c, d, eps) {
            Ok(s) => {
                d.storage_how = if s.uas.is_some() { "UAS" } else { "Bulk-Only" };
                crate::kprintln!(
                    "  USB port {}: stick \"{}\", {} blocks of {} bytes ({}){}{}",
                    s.path,
                    s.name,
                    s.blocks,
                    s.block,
                    size_text(s.blocks * s.block as u64),
                    if s.read_only { ", write-protected" } else { "" },
                    s.transport()
                );
                STICKS.lock().push(s);
                ATTACHED.fetch_add(1, Ordering::Relaxed);
                GENERATION.fetch_add(1, Ordering::Relaxed);
            }
            Err(e) => crate::kprintln!("  USB port {}: stick not ready: {}", d.path, e),
        }
    }
}

/// "15.5 GB", "256 MB".
pub fn size_text(bytes: u64) -> String {
    let mb = bytes / 1_000_000;
    if mb >= 1000 {
        alloc::format!("{}.{} GB", mb / 1000, mb % 1000 / 100)
    } else {
        alloc::format!("{} MB", mb)
    }
}

/// One endpoint for Configure Endpoint: its index, max packet, type (2
/// bulk OUT, 6 bulk IN), where its transfers start (a ring with the cycle
/// bit, or a stream context array) and MaxPStreams (0 for none).
type EpCfg = (u32, u16, u32, u64, u32);

/// Configure Endpoint for the endpoints in `eps`, dropping the ones in
/// `drop` (a mask of endpoint indexes).
fn configure(
    c: &mut Controller,
    slot: u32,
    slot_ctx: [u32; 3],
    input: u64,
    eps: &[EpCfg],
    drop: u32,
) -> Result<(), &'static str> {
    let cs = c.ctx_size;
    let last = eps.iter().map(|e| e.0).max().unwrap_or(1);
    unsafe {
        (input as *mut u8).write_bytes(0, PAGE_SIZE as usize);
        let w = |ctx: u64, dword: u64, v: u32| ((input + ctx * cs + 4 * dword) as *mut u32).write_volatile(v);
        let add = eps.iter().fold(1u32, |m, e| m | 1 << e.0);
        w(0, 0, drop & !add & !3);
        w(0, 1, add);
        w(1, 0, slot_ctx[0] & !(0x1F << 27) | last.max(slot_ctx[0] >> 27) << 27);
        w(1, 1, slot_ctx[1]);
        w(1, 2, slot_ctx[2]);
        for &(dci, size, kind, deq, streams) in eps {
            let ep = 1 + dci as u64;
            // Streams: MaxPStreams and a linear stream array (LSA).
            w(ep, 0, if streams > 0 { streams << 10 | 1 << 15 } else { 0 });
            // 3 retries, the type, max packet size, no burst.
            w(ep, 1, 3 << 1 | kind << 3 | (size.max(8) as u32) << 16);
            w(ep, 2, deq as u32);
            w(ep, 3, (deq >> 32) as u32);
            w(ep, 4, 3072); // average TRB length, as the spec suggests for bulk
        }
    }
    match c.command(Trb { param: input, status: 0, control: TRB_CONFIGURE_ENDPOINT << 10 | slot << 24 }) {
        Some(ev) if ev.code() == COMPLETION_SUCCESS => Ok(()),
        Some(_) => Err("Configure Endpoint failed"),
        None => Err("no answer to Configure Endpoint"),
    }
}

fn start(c: &mut Controller, d: &Device, mut eps: crate::usb::StorageEps) -> Result<Stick, &'static str> {
    let mut drop = 0;
    match eps.uas.filter(|_| !UAS_OFF.load(Ordering::Relaxed)) {
        Some(u) => match start_uas(c, d, (eps.speed, eps.slot_ctx), u, eps.ring) {
            Ok(s) => {
                UAS_STICKS.fetch_add(1, Ordering::Relaxed);
                return Ok(s);
            }
            Err((e, ring)) => {
                eps.ring = ring;
                if !eps.bot {
                    return Err(e);
                }
                crate::kprintln!("  USB port {}: UAS did not work ({}); Bulk-Only instead", d.path, e);
                UAS_FELL_BACK.fetch_add(1, Ordering::Relaxed);
                // Back to the Bulk-Only alternate setting (0).
                let buf = zeroed_page().ok_or("no memory")?;
                let _ = crate::usb::control(c, &mut eps.ring, d.slot, (0x01, 11, 0, u.iface as u16, 0), buf);
                frame::free(buf);
                drop = 1 << dci(u.command.0) | 1 << dci(u.status.0) | 1 << dci(u.data_in.0) | 1 << dci(u.data_out.0);
            }
        },
        None if !eps.bot => return Err("it speaks only UAS, which is turned off (neo.uas=off)"),
        None => {}
    }
    let eps = eps;
    let mut pages = Vec::new();
    let mut page = || -> Result<u64, &'static str> {
        let p = zeroed_page().ok_or("no memory")?;
        pages.push(p);
        Ok(p)
    };
    let input = page()?;
    let cmd = page()?;
    let mut data = [0u64; DATA_PAGES];
    for p in data.iter_mut() {
        *p = page()?;
    }
    let in_ring = ProducerRing::new().ok_or("no memory")?;
    let out_ring = ProducerRing::new().ok_or("no memory")?;
    pages.push(in_ring.base);
    pages.push(out_ring.base);
    let (in_addr, in_size) = eps.bulk_in;
    let (out_addr, out_size) = eps.bulk_out;
    let (in_dci, out_dci) = (dci(in_addr), dci(out_addr));
    let fail = |pages: &Vec<u64>, e| {
        pages.iter().copied().for_each(frame::free);
        Err(e)
    };
    let list = [(in_dci, in_size, 6, in_ring.base | 1, 0), (out_dci, out_size, 2, out_ring.base | 1, 0)];
    if let Err(e) = configure(c, d.slot, eps.slot_ctx, input, &list, drop) {
        return fail(&pages, e);
    }
    let mut s = Stick {
        ctl: c.id,
        slot: d.slot,
        path: d.path.clone(),
        name: String::new(),
        iface: eps.iface,
        in_addr,
        out_addr,
        in_dci,
        out_dci,
        in_size,
        out_size,
        in_ring,
        out_ring,
        control: eps.ring,
        cmd,
        data,
        pages,
        tag: 1,
        block: 512,
        blocks: 0,
        read_only: false,
        id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
        uas: None,
    };
    if let Err(e) = s.identify(c) {
        let pages = core::mem::take(&mut s.pages);
        return fail(&pages, e);
    }
    Ok(s)
}

/// Step 1407: sets a UAS device up: its alternate setting, the four pipes
/// (with one stream on the status and data pipes on USB 3, when the
/// controller and the device both have streams), then INQUIRY and the rest
/// over UAS. On failure the control ring is handed back for Bulk-Only.
fn start_uas(
    c: &mut Controller,
    d: &Device,
    (speed, slot_ctx): (u32, [u32; 3]),
    u: crate::usb::UasEps,
    control: ProducerRing,
) -> Result<Stick, (&'static str, ProducerRing)> {
    let mut pages = Vec::new();
    let give_back = |pages: &mut Vec<u64>, e: &'static str, control: ProducerRing| {
        pages.iter().copied().for_each(frame::free);
        Err((e, control))
    };
    let alloc_page = |pages: &mut Vec<u64>| -> Option<u64> {
        let p = zeroed_page()?;
        pages.push(p);
        Some(p)
    };
    let (Some(input), Some(cmd)) = (alloc_page(&mut pages), alloc_page(&mut pages)) else {
        return give_back(&mut pages, "no memory", control);
    };
    let mut data = [0u64; DATA_PAGES];
    for p in data.iter_mut() {
        match alloc_page(&mut pages) {
            Some(x) => *p = x,
            None => return give_back(&mut pages, "no memory", control),
        }
    }
    let rings: Option<[ProducerRing; 4]> =
        (|| Some([ProducerRing::new()?, ProducerRing::new()?, ProducerRing::new()?, ProducerRing::new()?]))();
    let Some([cmd_ring, status_ring, in_ring, out_ring]) = rings else {
        return give_back(&mut pages, "no memory", control);
    };
    for r in [&cmd_ring, &status_ring, &in_ring, &out_ring] {
        pages.push(r.base);
    }
    // USB 3 needs streams for UAS; one stream (1) is enough for one
    // command at a time. MaxPStreams 1 is an array of four entries.
    let streams = speed >= 4 && u.streams > 0;
    if streams && c.max_psa == 0 {
        return give_back(&mut pages, "the controller has no streams", control);
    }
    let deq = |ring: &ProducerRing, pages: &mut Vec<u64>| -> Option<u64> {
        if !streams {
            return Some(ring.base | 1);
        }
        let arr = zeroed_page()?;
        pages.push(arr);
        // Stream 1: the ring, its cycle bit, type 1 (a primary ring).
        unsafe { ((arr + 16) as *mut u64).write_volatile(ring.base | 1 | 1 << 1) };
        Some(arr)
    };
    let (Some(st_deq), Some(in_deq), Some(out_deq)) =
        (deq(&status_ring, &mut pages), deq(&in_ring, &mut pages), deq(&out_ring, &mut pages))
    else {
        return give_back(&mut pages, "no memory", control);
    };
    let ps = if streams { 1 } else { 0 };
    let list = [
        (dci(u.command.0), u.command.1, 2, cmd_ring.base | 1, 0),
        (dci(u.status.0), u.status.1, 6, st_deq, ps),
        (dci(u.data_in.0), u.data_in.1, 6, in_deq, ps),
        (dci(u.data_out.0), u.data_out.1, 2, out_deq, ps),
    ];
    if let Err(e) = configure(c, d.slot, slot_ctx, input, &list, 0) {
        return give_back(&mut pages, e, control);
    }
    let mut s = Stick {
        ctl: c.id,
        slot: d.slot,
        path: d.path.clone(),
        name: String::new(),
        iface: u.iface,
        in_addr: u.data_in.0,
        out_addr: u.data_out.0,
        in_dci: dci(u.data_in.0),
        out_dci: dci(u.data_out.0),
        in_size: u.data_in.1,
        out_size: u.data_out.1,
        in_ring,
        out_ring,
        control,
        cmd,
        data,
        pages,
        tag: 1,
        block: 512,
        blocks: 0,
        read_only: false,
        id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
        uas: Some(Uas { cmd_dci: dci(u.command.0), status_dci: dci(u.status.0), cmd_ring, status_ring, streams }),
    };
    // SET_INTERFACE to the UAS setting (most devices have Bulk-Only as 0).
    if u.alt != 0 {
        let buf = s.cmd + 128;
        if crate::usb::control(c, &mut s.control, s.slot, (0x01, 11, u.alt as u16, u.iface as u16, 0), buf).is_err() {
            let Stick { mut pages, control, .. } = s;
            return give_back(&mut pages, "SET_INTERFACE to UAS refused", control);
        }
    }
    if let Err(e) = s.identify(c) {
        let Stick { mut pages, control, .. } = s;
        return give_back(&mut pages, e, control);
    }
    Ok(s)
}

impl Stick {
    /// How it is driven, for the log and `USB`: "" for Bulk-Only.
    pub fn transport(&self) -> &'static str {
        match &self.uas {
            Some(u) if u.streams => ", over UAS (USB 3 streams)",
            Some(_) => ", over UAS",
            None => "",
        }
    }

    /// INQUIRY, TEST UNIT READY until it is, READ CAPACITY, MODE SENSE.
    fn identify(&mut self, c: &mut Controller) -> Result<(), &'static str> {
        let mut cb = [0u8; 16];
        cb[0] = 0x12; // INQUIRY
        cb[4] = 36;
        let n = self.command(c, &cb[..6], true, 36)?;
        if n >= 32 {
            let d = self.data_bytes(36).to_vec();
            let text = |b: &[u8]| String::from(core::str::from_utf8(b).unwrap_or("?").trim());
            let (vendor, product) = (text(&d[8..16]), text(&d[16..32]));
            self.name = if vendor.is_empty() { product } else { alloc::format!("{} {}", vendor, product) };
        }
        // A stick may need a moment after it is plugged in (a card reader
        // with no card answers "not ready" for good).
        let mut ready = false;
        for _ in 0..30 {
            if self.command(c, &[0u8; 6], false, 0).is_ok() {
                ready = true;
                break;
            }
            let mut sense = [0u8; 6];
            sense[0] = 0x03; // REQUEST SENSE
            sense[4] = 18;
            let _ = self.command(c, &sense, true, 18);
            crate::arch::delay_us(100_000);
        }
        if !ready {
            return Err("not ready (no medium?)");
        }
        let mut cap = [0u8; 10];
        cap[0] = 0x25; // READ CAPACITY(10)
        self.command(c, &cap, true, 8)?;
        let d: [u8; 8] = self.data_bytes(8).try_into().unwrap_or([0; 8]);
        let last = u32::from_be_bytes([d[0], d[1], d[2], d[3]]);
        self.block = u32::from_be_bytes([d[4], d[5], d[6], d[7]]);
        self.blocks = last as u64 + 1;
        if last == u32::MAX {
            // Larger than 2 TiB: READ CAPACITY(16).
            let mut cap = [0u8; 16];
            cap[0] = 0x9E;
            cap[1] = 0x10;
            cap[13] = 32;
            self.command(c, &cap, true, 32)?;
            let d: [u8; 12] = self.data_bytes(12).try_into().unwrap_or([0; 12]);
            self.blocks = u64::from_be_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]]) + 1;
            self.block = u32::from_be_bytes([d[8], d[9], d[10], d[11]]);
        }
        if !matches!(self.block, 512 | 1024 | 2048 | 4096) {
            return Err("unusual block size");
        }
        // MODE SENSE(6), all pages, the header only: bit 7 of byte 2 is the
        // write-protect switch. Some sticks refuse it; they are writable.
        let mut sense = [0u8; 6];
        sense[0] = 0x1A;
        sense[2] = 0x3F;
        sense[4] = 4;
        if self.command(c, &sense, true, 4).is_ok() {
            self.read_only = self.data_bytes(4)[2] & 0x80 != 0;
        }
        Ok(())
    }

    fn data_bytes(&self, n: usize) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.data[0] as *const u8, n.min(PAGE_SIZE as usize)) }
    }

    /// One SCSI command with `len` bytes of data in the data pages (IN if
    /// `into`), over UAS or Bulk-Only. Returns the bytes moved.
    fn command(&mut self, c: &mut Controller, cb: &[u8], into: bool, len: usize) -> Result<usize, &'static str> {
        COMMANDS.fetch_add(1, Ordering::Relaxed);
        if self.uas.is_some() {
            return self.uas_command(c, cb, into, len);
        }
        self.bot_command(c, cb, into, len)
    }

    /// Step 1407: one UAS command. The status read (and on USB 3 the data
    /// transfer, on stream 1) is queued first, then the 32-byte command IU;
    /// on USB 2 the device answers READ READY or WRITE READY on the status
    /// pipe, the data moves, and the sense IU follows.
    fn uas_command(&mut self, c: &mut Controller, cb: &[u8], into: bool, len: usize) -> Result<usize, &'static str> {
        let tag: u16 = 1;
        let mut iu = [0u8; 32];
        iu[0] = 0x01; // COMMAND IU
        iu[2..4].copy_from_slice(&tag.to_be_bytes());
        iu[16..16 + cb.len().min(16)].copy_from_slice(&cb[..cb.len().min(16)]);
        unsafe {
            core::ptr::copy_nonoverlapping(iu.as_ptr(), self.cmd as *mut u8, 32);
            ((self.cmd + 256) as *mut u8).write_bytes(0, 128);
        }
        let Some(u) = self.uas.as_mut() else { return Err("not UAS") };
        let streams = u.streams;
        let stream = if streams { 1u32 << 16 } else { 0 };
        let (cmd_dci, status_dci) = (u.cmd_dci, u.status_dci);
        let status_at = self.cmd + 256;
        let mut tds = Vec::new();
        tds.push(queue_td(&mut u.status_ring, status_dci, &[status_at], 96, 64));
        c.doorbell(self.slot, status_dci | stream);
        let data = self.data;
        let (data_dci, packet) =
            if into { (self.in_dci, self.in_size as usize) } else { (self.out_dci, self.out_size as usize) };
        let mut data_queued = false;
        if streams && len > 0 {
            let ring = if into { &mut self.in_ring } else { &mut self.out_ring };
            tds.push(queue_td(ring, data_dci, &data, len, packet));
            c.doorbell(self.slot, data_dci | stream);
            data_queued = true;
        }
        let Some(u) = self.uas.as_mut() else { return Err("not UAS") };
        tds.push(queue_td(&mut u.cmd_ring, cmd_dci, &[self.cmd], 32, 64));
        c.doorbell(self.slot, cmd_dci);
        if let Err(e) = self.wait_tds(c, &mut tds) {
            self.uas_recover(c);
            return Err(e);
        }
        let mut moved = tds.iter().find(|t| t.dci == data_dci && data_queued).and_then(|t| t.done).unwrap_or(0);
        let iu_id = unsafe { (status_at as *const u8).read_volatile() };
        if matches!(iu_id, 6 | 7) {
            // USB 2: READ READY or WRITE READY; now the data, and the sense
            // IU after it.
            unsafe { (status_at as *mut u8).write_bytes(0, 128) };
            let Some(u) = self.uas.as_mut() else { return Err("not UAS") };
            let mut tds = Vec::new();
            tds.push(queue_td(&mut u.status_ring, status_dci, &[status_at], 96, 64));
            c.doorbell(self.slot, status_dci);
            let ring = if into { &mut self.in_ring } else { &mut self.out_ring };
            tds.push(queue_td(ring, data_dci, &data, len, packet));
            c.doorbell(self.slot, data_dci);
            if let Err(e) = self.wait_tds(c, &mut tds) {
                self.uas_recover(c);
                return Err(e);
            }
            moved = tds[1].done.unwrap_or(0);
        }
        let sense = unsafe { core::slice::from_raw_parts(status_at as *const u8, 16) };
        match sense[0] {
            // SENSE IU: byte 6 is the SCSI status (0 good).
            3 if sense[6] == 0 => Ok(moved),
            3 => Err("the stick said the command failed"),
            4 => Err("the stick answered with a response IU (command not taken)"),
            _ => {
                self.uas_recover(c);
                Err("no status from the stick (UAS)")
            }
        }
    }

    /// Waits for every transfer in `tds` (in any order).
    fn wait_tds(&mut self, c: &mut Controller, tds: &mut [Td]) -> Result<(), &'static str> {
        let slot = self.slot;
        let dcis: Vec<u32> = tds.iter().map(|t| t.dci).collect();
        let ours = |ev: &Trb| {
            ev.kind() == TRB_TRANSFER_DONE && ev.control >> 24 == slot && dcis.contains(&((ev.control >> 16) & 0x1F))
        };
        let mut misses = 0;
        while tds.iter().any(|t| t.done.is_none()) {
            let Some(ev) = c.wait_event(ours) else {
                misses += 1;
                if misses >= 20 {
                    return Err("the stick did not answer");
                }
                continue;
            };
            let Some(t) = tds.iter_mut().find(|t| t.done.is_none() && t.at.contains(&ev.param)) else { continue };
            let k = t.at.iter().position(|&a| a == ev.param).unwrap_or(0);
            let last = *t.at.last().unwrap_or(&0);
            let before: usize = t.sizes[..k].iter().sum();
            let residual = (ev.status & 0xFF_FFFF) as usize;
            match ev.code() {
                COMPLETION_SUCCESS if ev.param == last => t.done = Some(before + t.sizes[k] - residual.min(t.sizes[k])),
                COMPLETION_SUCCESS => {}
                COMPLETION_SHORT => {
                    t.done = Some(before + t.sizes[k] - residual.min(t.sizes[k]));
                    if ev.param != last {
                        let _ = c.wait_event(|e| ours(e) && e.param == last);
                    }
                }
                COMPLETION_STALL => return Err("stall"),
                _ => return Err("USB transfer error"),
            }
        }
        Ok(())
    }

    /// After a UAS error: every pipe stopped, reset when halted, its ring
    /// moved past what was queued (stream 1 on USB 3), and its halt cleared
    /// on the device's side.
    fn uas_recover(&mut self, c: &mut Controller) {
        let Some(u) = self.uas.as_ref() else { return };
        let streams = u.streams;
        let pipes = [
            (u.cmd_dci, u.cmd_ring.enqueue(), false),
            (u.status_dci, u.status_ring.enqueue(), streams),
            (self.in_dci, self.in_ring.enqueue(), streams),
            (self.out_dci, self.out_ring.enqueue(), streams),
        ];
        for (dci, next, on_stream) in pipes {
            let ctl = dci << 16 | self.slot << 24;
            let _ = c.command(Trb { param: 0, status: 0, control: TRB_STOP_ENDPOINT << 10 | ctl });
            let _ = c.command(Trb { param: 0, status: 0, control: TRB_RESET_ENDPOINT << 10 | ctl });
            let (param, status) = if on_stream { (next | 1 << 1, 1u32 << 16) } else { (next, 0) };
            let _ = c.command(Trb { param, status, control: TRB_SET_DEQUEUE << 10 | ctl });
        }
        let buf = self.cmd + 128;
        for addr in [self.in_addr, self.out_addr] {
            let _ = crate::usb::control(c, &mut self.control, self.slot, (0x02, 1, 0, addr as u16, 0), buf);
        }
    }

    /// One Bulk-Only command: CBW, `len` bytes of data in the data pages
    /// (IN if `into`), CSW. Returns the bytes moved.
    fn bot_command(&mut self, c: &mut Controller, cb: &[u8], into: bool, len: usize) -> Result<usize, &'static str> {
        let tag = self.tag;
        self.tag = self.tag.wrapping_add(1);
        let mut cbw = [0u8; 31];
        cbw[0..4].copy_from_slice(b"USBC");
        cbw[4..8].copy_from_slice(&tag.to_le_bytes());
        cbw[8..12].copy_from_slice(&(len as u32).to_le_bytes());
        cbw[12] = if into { 0x80 } else { 0 };
        cbw[13] = 0; // LUN 0
        cbw[14] = cb.len() as u8;
        cbw[15..15 + cb.len()].copy_from_slice(cb);
        unsafe { core::ptr::copy_nonoverlapping(cbw.as_ptr(), self.cmd as *mut u8, 31) };
        if let Err(e) = self.bulk(c, false, &[self.cmd], 31) {
            self.reset_recovery(c);
            return Err(e);
        }
        let mut moved = 0;
        if len > 0 {
            let data = self.data;
            match self.bulk(c, into, &data, len) {
                Ok(n) => moved = n,
                // A stall in the data stage: clear it, the status still comes.
                Err("stall") => self.clear_halt(c, into),
                Err(e) => {
                    self.reset_recovery(c);
                    return Err(e);
                }
            }
        }
        // The status: 13 bytes after the CBW in the same page.
        let csw_at = self.cmd + 64;
        let mut csw = self.bulk(c, true, &[csw_at], 13);
        if csw == Err("stall") {
            self.clear_halt(c, true);
            csw = self.bulk(c, true, &[csw_at], 13);
        }
        if csw.is_err() {
            self.reset_recovery(c);
            return Err("no status from the stick");
        }
        let s = unsafe { core::slice::from_raw_parts(csw_at as *const u8, 13) };
        if &s[0..4] != b"USBS" || u32::from_le_bytes([s[4], s[5], s[6], s[7]]) != tag {
            self.reset_recovery(c);
            return Err("the stick's status did not match");
        }
        match s[12] {
            0 => Ok(moved),
            1 => Err("the stick said the command failed"),
            _ => {
                self.reset_recovery(c);
                Err("phase error")
            }
        }
    }

    /// Moves `len` bytes over the bulk IN or OUT endpoint, through the pages
    /// in `pages` (4 KiB each), as one transfer descriptor.
    fn bulk(&mut self, c: &mut Controller, into: bool, pages: &[u64], len: usize) -> Result<usize, &'static str> {
        let (ring, dci, packet) = if into {
            (&mut self.in_ring, self.in_dci, self.in_size.max(8) as usize)
        } else {
            (&mut self.out_ring, self.out_dci, self.out_size.max(8) as usize)
        };
        let page = PAGE_SIZE as usize;
        let mut at = alloc::vec::Vec::new();
        let mut left = len;
        let mut sizes = alloc::vec::Vec::new();
        for &p in pages {
            if left == 0 {
                break;
            }
            let n = left.min(page);
            left -= n;
            // TD Size: packets still to come after this TRB (at most 31).
            let td_size = left.div_ceil(packet).min(31) as u32;
            let flags = if left > 0 { CHAIN | ISP } else { IOC | ISP };
            at.push(ring.push(Trb { param: p, status: n as u32 | td_size << 17, control: TRB_NORMAL << 10 | flags }));
            sizes.push(n);
        }
        let last = *at.last().ok_or("nothing to move")?;
        c.doorbell(self.slot, dci);
        let slot = self.slot;
        let ours =
            |ev: &Trb| ev.kind() == TRB_TRANSFER_DONE && ev.control >> 24 == slot && (ev.control >> 16) & 0x1F == dci;
        // A slow stick may take a few seconds to write 64 KiB.
        for _ in 0..20 {
            let Some(ev) = c.wait_event(ours) else { continue };
            let Some(k) = at.iter().position(|&a| a == ev.param) else { continue };
            let before: usize = sizes[..k].iter().sum();
            let residual = (ev.status & 0xFF_FFFF) as usize;
            return match ev.code() {
                COMPLETION_SUCCESS if ev.param == last => Ok(len - residual.min(sizes[k])),
                COMPLETION_SUCCESS => continue,
                COMPLETION_SHORT => {
                    if ev.param != last {
                        // The rest of the TD is skipped; its last TRB may
                        // still report.
                        let _ = c.wait_event(|e| ours(e) && e.param == last);
                    }
                    Ok(before + sizes[k] - residual.min(sizes[k]))
                }
                COMPLETION_STALL => {
                    self.after_halt(c, into);
                    Err("stall")
                }
                _ => {
                    self.after_halt(c, into);
                    Err("USB transfer error")
                }
            };
        }
        Err("the stick did not answer")
    }

    /// After a stall or error the controller halted the endpoint: reset it
    /// and move its ring past the failed transfer.
    fn after_halt(&mut self, c: &mut Controller, into: bool) {
        let (dci, next) =
            if into { (self.in_dci, self.in_ring.enqueue()) } else { (self.out_dci, self.out_ring.enqueue()) };
        let _ = c.command(Trb { param: 0, status: 0, control: TRB_RESET_ENDPOINT << 10 | dci << 16 | self.slot << 24 });
        let _ = c.command(Trb { param: next, status: 0, control: TRB_SET_DEQUEUE << 10 | dci << 16 | self.slot << 24 });
    }

    /// CLEAR_FEATURE(ENDPOINT_HALT) on the stick's side of the endpoint.
    fn clear_halt(&mut self, c: &mut Controller, into: bool) {
        let addr = if into { self.in_addr } else { self.out_addr };
        let buf = self.cmd + 128;
        let _ = crate::usb::control(c, &mut self.control, self.slot, (0x02, 1, 0, addr as u16, 0), buf);
    }

    /// Bulk-Only reset recovery: the class reset, then both endpoints cleared.
    fn reset_recovery(&mut self, c: &mut Controller) {
        let buf = self.cmd + 128;
        let _ = crate::usb::control(c, &mut self.control, self.slot, (0x21, 0xFF, 0, self.iface as u16, 0), buf);
        self.after_halt(c, true);
        self.after_halt(c, false);
        self.clear_halt(c, true);
        self.clear_halt(c, false);
    }

    /// READ(10) or WRITE(10) of `count` blocks at `lba` (count * block
    /// fits the data pages).
    fn rw(&mut self, c: &mut Controller, lba: u64, count: u32, write: bool) -> Result<(), &'static str> {
        let len = count as usize * self.block as usize;
        let mut cb = [0u8; 16];
        let n = if lba + count as u64 > u32::MAX as u64 {
            cb[0] = if write { 0x8A } else { 0x88 }; // READ(16), WRITE(16)
            cb[2..10].copy_from_slice(&lba.to_be_bytes());
            cb[10..14].copy_from_slice(&count.to_be_bytes());
            16
        } else {
            cb[0] = if write { 0x2A } else { 0x28 };
            cb[2..6].copy_from_slice(&(lba as u32).to_be_bytes());
            cb[7..9].copy_from_slice(&(count as u16).to_be_bytes());
            10
        };
        let moved = match self.command(c, &cb[..n], !write, len) {
            // The same blocks once more: a lost answer is not a lost file.
            Err(e) if e != "the stick said the command failed" => {
                crate::kprintln!("USB: {} at block {}, tried again", e, lba);
                self.command(c, &cb[..n], !write, len)?
            }
            r => r?,
        };
        if moved != len {
            return Err("the stick moved fewer bytes");
        }
        Ok(())
    }
}

/// Runs `f` on stick `i` and its controller. The USB thread may hold the
/// controller for a moment (a device being plugged in): wait for it.
fn with_stick<R>(i: usize, mut f: impl FnMut(&mut Stick, &mut Controller) -> R) -> Result<R, &'static str> {
    for _ in 0..200 {
        let mut sticks = STICKS.lock();
        let s = sticks.get_mut(i).ok_or("no such stick")?;
        let ctl = s.ctl;
        if let Some(r) = crate::xhci::with_id(ctl, |c| f(s, c)) {
            return Ok(r);
        }
        drop(sticks);
        crate::arch::delay_us(5_000);
    }
    Err("the USB controller is busy")
}

/// Reads whole blocks from stick `i` starting at block `lba`.
pub fn read(i: usize, lba: u64, buf: &mut [u8]) -> Result<(), &'static str> {
    let t = crate::iostat::now();
    let mut done = 0;
    while done < buf.len() {
        let r = with_stick(i, |s, c| {
            let block = s.block as usize;
            let n = (buf.len() - done).min(MAX_BYTES) / block * block;
            if n == 0 {
                return Err("not a whole block");
            }
            s.rw(c, lba + (done / block) as u64, (n / block) as u32, false)?;
            let mut copied = 0;
            for &p in &s.data {
                if copied == n {
                    break;
                }
                let k = (n - copied).min(PAGE_SIZE as usize);
                unsafe { core::ptr::copy_nonoverlapping(p as *const u8, buf[done + copied..].as_mut_ptr(), k) };
                copied += k;
            }
            Ok(n)
        })??;
        BYTES_READ.fetch_add(r as u64, Ordering::Relaxed);
        done += r;
    }
    crate::iostat::record(crate::iostat::Kind::Usb, false, buf.len(), t);
    Ok(())
}

/// Writes whole blocks to stick `i` starting at block `lba`.
pub fn write(i: usize, lba: u64, buf: &[u8]) -> Result<(), &'static str> {
    let t = crate::iostat::now();
    let mut done = 0;
    while done < buf.len() {
        let r = with_stick(i, |s, c| {
            if s.read_only {
                return Err("the stick is write-protected");
            }
            let block = s.block as usize;
            let n = (buf.len() - done).min(MAX_BYTES) / block * block;
            if n == 0 {
                return Err("not a whole block");
            }
            let mut copied = 0;
            for &p in &s.data {
                if copied == n {
                    break;
                }
                let k = (n - copied).min(PAGE_SIZE as usize);
                unsafe { core::ptr::copy_nonoverlapping(buf[done + copied..].as_ptr(), p as *mut u8, k) };
                copied += k;
            }
            s.rw(c, lba + (done / block) as u64, (n / block) as u32, true)?;
            Ok(n)
        })??;
        BYTES_WRITTEN.fetch_add(r as u64, Ordering::Relaxed);
        done += r;
    }
    crate::iostat::record(crate::iostat::Kind::Usb, true, buf.len(), t);
    Ok(())
}

/// Asks the stick to put what it holds in its cache onto the flash
/// (SYNCHRONIZE CACHE); many sticks have no cache and say so.
pub fn flush(i: usize) {
    let _ = with_stick(i, |s, c| {
        let mut cb = [0u8; 10];
        cb[0] = 0x35;
        s.command(c, &cb, false, 0)
    });
}

/// How many sticks are plugged in.
pub fn count() -> usize {
    STICKS.lock().len()
}

/// Stick `i`: (id, name, blocks, block size, write-protected, port).
pub fn info(i: usize) -> Option<(u64, String, u64, u32, bool, String)> {
    STICKS.lock().get(i).map(|s| (s.id, s.name.clone(), s.blocks, s.block, s.read_only, s.path.clone()))
}

/// The place of the stick with this id, if it is still plugged in.
pub fn find(id: u64) -> Option<usize> {
    STICKS.lock().iter().position(|s| s.id == id)
}

/// Sticks on controller `ctl` whose slots are going away: forgotten; their
/// pages are returned for the caller to free once the slots are disabled.
pub fn forget(ctl: usize, slots: &[u32]) -> Vec<u64> {
    let mut pages = Vec::new();
    let mut sticks = STICKS.lock();
    let before = sticks.len();
    sticks.retain_mut(|s| {
        let gone = s.ctl == ctl && slots.contains(&s.slot);
        if gone {
            pages.append(&mut s.pages);
        }
        !gone
    });
    if sticks.len() != before {
        GENERATION.fetch_add(1, Ordering::Relaxed);
        crate::kprintln!("USB stick pulled out.");
    }
    pages
}

/// `USB SPEED` (HW 51, step 1407): every stick read for up to 16 MiB from
/// its start, 64 KiB a command; one line a stick:
/// `stick=<n> how=<UAS|UAS3|BOT> mib=<read> ms=<..> mbs=<MB/s> name=<..>`.
pub fn speed_text() -> String {
    let mut t = String::new();
    let mut buf = alloc::vec![0u8; MAX_BYTES];
    for i in 0..count() {
        let Some((_, name, blocks, block, _, _)) = info(i) else { continue };
        let how = with_stick(i, |s, _| match &s.uas {
            Some(u) if u.streams => "UAS3",
            Some(_) => "UAS",
            None => "BOT",
        })
        .unwrap_or("BOT");
        let total = (16u64 << 20).min(blocks * block as u64) / MAX_BYTES as u64 * MAX_BYTES as u64;
        let start = crate::arch::boot_ms().unwrap_or(0);
        let mut read_ok = 0u64;
        let mut lba = 0u64;
        while read_ok < total {
            if read(i, lba, &mut buf).is_err() {
                break;
            }
            read_ok += MAX_BYTES as u64;
            lba += (MAX_BYTES / block as usize) as u64;
        }
        let ms = crate::arch::boot_ms().unwrap_or(0).saturating_sub(start).max(1);
        let _ = core::fmt::Write::write_fmt(
            &mut t,
            format_args!(
                "stick={} how={} mib={} ms={} mbs={} name={}\n",
                i,
                how,
                read_ok >> 20,
                ms,
                read_ok / 1000 / ms,
                name
            ),
        );
    }
    t
}
