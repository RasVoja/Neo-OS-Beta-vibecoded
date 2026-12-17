//! A disk on an NVMe controller (PCI class 01/08/02), the kind of disk a
//! modern PC has.
//!
//! Like the virtio disk it is a bootstrap driver in the kernel. Since step
//! 298 it has one I/O queue pair for each processor (as many as the
//! controller gives), each with its own lock and its own 64 KiB of pages
//! named by a PRP list, so cores do not wait for each other and one
//! command moves up to 64 KiB (or the controller's MDTS). Completions are
//! found by polling; MSI-X per queue and DMA straight into programs'
//! memory through the IOMMU are the rest of 298 to 303. It takes the first
//! namespace, if its sectors are 512 bytes. Since step 301 the other
//! namespaces of the controller (Identify, active namespace list) are
//! disks of their own, read only, that `MOUNT` lists and can mount as
//! `NVME2`, `NVME3`...; every request is counted for `IOSTAT` (step 303).
//!
//! Inspired by: NVMe's queue pairs (2011), Linux blk-mq (2013), io_uring
//! (2019), and BeOS's one-thread-per-job design (1995).
//!
//! A PC's NVMe disk usually holds someone's own system, so the driver
//! reads it but never writes to it unless sector 0 holds a ustar header,
//! that is, unless it is a disk made for Neo (diskfs.rs keeps files in a
//! ustar archive).

use crate::mem::{frame, PAGE_SIZE};
use crate::pci;
use crate::sync::SpinLock;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};

pub const SECTOR: usize = 512;
/// Entries in each queue (a page holds 64 submission entries).
const DEPTH: usize = 16;

// Controller registers.
const CAP: usize = 0x00;
const CC: usize = 0x14;
const CSTS: usize = 0x1C;
const AQA: usize = 0x24;
const ASQ: usize = 0x28;
const ACQ: usize = 0x30;
const DOORBELLS: usize = 0x1000;
const CC_ENABLE: u32 = 1;
/// 64-byte submission entries, 16-byte completion entries, 4 KiB pages.
const CC_SETTINGS: u32 = (6 << 16) | (4 << 20);
const CSTS_READY: u32 = 1;

// Commands.
const ADMIN_CREATE_SQ: u32 = 0x01;
const ADMIN_CREATE_CQ: u32 = 0x05;
const ADMIN_IDENTIFY: u32 = 0x06;
/// Get Log Page; page 2 is SMART / Health Information (step 763).
const ADMIN_GET_LOG: u32 = 0x02;
const IO_WRITE: u32 = 0x01;
const IO_READ: u32 = 0x02;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Command {
    /// Opcode in the low byte, the command's number in the high half.
    dw0: u32,
    nsid: u32,
    _reserved: [u32; 2],
    metadata: u64,
    prp1: u64,
    prp2: u64,
    dw10: u32,
    dw11: u32,
    dw12: u32,
    dw13: u32,
    dw14: u32,
    dw15: u32,
}

/// A queue pair: where the entries are and how far we have got.
struct Queue {
    sq: u64,
    cq: u64,
    sq_tail: usize,
    cq_head: usize,
    /// The phase the next completion has when it is new.
    phase: u32,
    /// The doorbells' offsets in the register block.
    sq_bell: usize,
    cq_bell: usize,
    depth: usize,
}

/// One I/O queue pair with its own pages for the data (step 298: one
/// for each processor, so cores do not wait for each other).
struct IoQueue {
    q: Queue,
    /// Pages the data moves through, and the PRP list that names them.
    bounce: [u64; BOUNCE_PAGES],
    prp_list: u64,
    next_id: u32,
    /// Commands this queue carried, for the log and tests.
    commands: u64,
}

pub struct Nvme {
    regs: usize,
    io: alloc::vec::Vec<SpinLock<IoQueue>>,
    pub sectors: u64,
    pub read_only: bool,
    /// Was an empty disk, taken for DH0:.
    pub blank: bool,
    /// Most sectors one command moves (the controller's MDTS, at most 64 KiB).
    max_sectors: usize,
    /// Every active namespace (step 301): its id, sectors and sector size.
    namespaces: alloc::vec::Vec<(u32, u64, u32)>,
    /// The admin queue, kept for the health log (step 763), with a page
    /// for the answer.
    admin: SpinLock<Option<(Queue, u32, u64)>>,
    /// The model name from Identify Controller (bytes 24 to 63).
    model: [u8; 40],
}

/// Registers for the controller at `regs`, before the queues exist.
fn wait_ready(regs: usize, ready: bool, units_of_500ms: u64) -> Result<(), &'static str> {
    let csts = |regs: usize| unsafe { read_volatile((regs + CSTS) as *const u32) };
    // About 500 ms per unit: the timer is not running everywhere this runs,
    // so count reads (each takes about a microsecond or more).
    for _ in 0..units_of_500ms.max(1) * 500_000 {
        if (csts(regs) & CSTS_READY != 0) == ready {
            return Ok(());
        }
        core::hint::spin_loop();
    }
    Err("the controller did not answer")
}

fn zeroed_page() -> Result<u64, &'static str> {
    let p = frame::alloc().ok_or("no memory for the queues")?;
    unsafe { (p as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
    Ok(p)
}

impl Queue {
    fn new(id: usize, stride: usize, depth: usize) -> Result<Queue, &'static str> {
        Ok(Queue {
            sq: zeroed_page()?,
            cq: zeroed_page()?,
            sq_tail: 0,
            cq_head: 0,
            phase: 1,
            sq_bell: DOORBELLS + (2 * id) * stride,
            cq_bell: DOORBELLS + (2 * id + 1) * stride,
            depth,
        })
    }
}

/// Pages of data per command: 64 KiB.
const BOUNCE_PAGES: usize = 16;
/// Most I/O queues asked for.
const MAX_QUEUES: usize = 64;

/// Sends one command on queue `q` and waits for its completion; returns
/// the completion's first word (Set Features answers there).
fn run(regs: usize, q: &mut Queue, next_id: &mut u32, mut cmd: Command) -> Result<u32, &'static str> {
    *next_id = next_id.wrapping_add(1);
    cmd.dw0 = cmd.dw0 & 0xFF | (*next_id & 0xFFFF) << 16;
    unsafe { write_volatile((q.sq as *mut Command).add(q.sq_tail), cmd) };
    q.sq_tail = (q.sq_tail + 1) % q.depth;
    fence(Ordering::SeqCst);
    unsafe { write_volatile((regs + q.sq_bell) as *mut u32, q.sq_tail as u32) };
    // Poll for the completion entry: its phase bit flips when it is new.
    let entry = unsafe { (q.cq as *const [u32; 4]).add(q.cq_head) };
    let mut spins = 0u64;
    let dw3 = loop {
        let dw3 = unsafe { read_volatile(&(*entry)[3]) };
        if dw3 >> 16 & 1 == q.phase {
            break dw3;
        }
        spins += 1;
        if spins > 200_000_000 {
            return Err("the disk did not answer");
        }
        core::hint::spin_loop();
    };
    let dw0 = unsafe { read_volatile(&(*entry)[0]) };
    q.cq_head += 1;
    if q.cq_head == q.depth {
        q.cq_head = 0;
        q.phase ^= 1;
    }
    fence(Ordering::SeqCst);
    unsafe { write_volatile((regs + q.cq_bell) as *mut u32, q.cq_head as u32) };
    // Status: bits 31:17 (code in the low 8 of them, then the type).
    if dw3 >> 17 != 0 {
        return Err("the disk reported an error");
    }
    Ok(dw0)
}

impl Nvme {
    fn init(f: pci::Function) -> Result<Nvme, &'static str> {
        // Memory space and bus mastering (the controller reads and writes
        // our memory).
        f.enable(0x6);
        let bar = f.mem_bar(0).ok_or("no register block")?;
        let regs = pci::map(bar)?;
        let cap = unsafe { read_volatile((regs + CAP) as *const u64) };
        let timeout = (cap >> 24) & 0xFF;
        let stride = 4usize << ((cap >> 32) & 0xF);
        if cap >> 37 & 1 == 0 {
            return Err("the controller does not speak the NVM command set");
        }
        if 4096 < 1usize << (12 + ((cap >> 48) & 0xF)) {
            return Err("the controller needs larger pages");
        }

        // Stop it, give it the admin queue, start it.
        unsafe {
            write_volatile((regs + CC) as *mut u32, 0);
        }
        wait_ready(regs, false, timeout)?;
        let mut admin = Queue::new(0, stride, DEPTH)?;
        unsafe {
            write_volatile((regs + AQA) as *mut u32, ((DEPTH as u32 - 1) << 16) | (DEPTH as u32 - 1));
            write_volatile((regs + ASQ) as *mut u64, admin.sq);
            write_volatile((regs + ACQ) as *mut u64, admin.cq);
            write_volatile((regs + CC) as *mut u32, CC_SETTINGS | CC_ENABLE);
        }
        wait_ready(regs, true, timeout)?;
        let mut id = 0u32;
        let page = zeroed_page()?;

        // The controller: the largest transfer (MDTS, in pages of 4 KiB).
        let identify = Command { dw0: ADMIN_IDENTIFY, prp1: page, dw10: 1, ..Default::default() };
        run(regs, &mut admin, &mut id, identify)?;
        let mdts = unsafe { read_volatile((page as *const u8).add(77)) };
        let mut model = [0u8; 40];
        for (k, b) in model.iter_mut().enumerate() {
            *b = unsafe { read_volatile((page as *const u8).add(24 + k)) };
        }
        let max_pages = if mdts == 0 { BOUNCE_PAGES } else { (1usize << mdts).min(BOUNCE_PAGES) };

        // A queue pair for each processor (step 298), as many as the
        // controller gives (Set Features, Number of Queues).
        let cpus = crate::acpi::apic_ids().len().clamp(1, MAX_QUEUES);
        let want = (cpus as u32 - 1) | (cpus as u32 - 1) << 16;
        let given = run(regs, &mut admin, &mut id, Command { dw0: 0x09, dw10: 0x07, dw11: want, ..Default::default() })
            .map(|dw0| ((dw0 & 0xFFFF).min(dw0 >> 16) + 1) as usize)
            .unwrap_or(1);
        let queues = cpus.min(given).max(1);
        let mut io = alloc::vec::Vec::new();
        for k in 1..=queues {
            let q = Queue::new(k, stride, DEPTH)?;
            // Completion queue first, then the submission queue that
            // reports to it.
            let cq = Command {
                dw0: ADMIN_CREATE_CQ,
                prp1: q.cq,
                dw10: ((DEPTH as u32 - 1) << 16) | k as u32,
                dw11: 1,
                ..Default::default()
            };
            let sq = Command {
                dw0: ADMIN_CREATE_SQ,
                prp1: q.sq,
                dw10: ((DEPTH as u32 - 1) << 16) | k as u32,
                dw11: (k as u32) << 16 | 1,
                ..Default::default()
            };
            if run(regs, &mut admin, &mut id, cq).and_then(|_| run(regs, &mut admin, &mut id, sq)).is_err() {
                if io.is_empty() {
                    return Err("the I/O queue was refused");
                }
                break;
            }
            let mut bounce = [0u64; BOUNCE_PAGES];
            for b in bounce.iter_mut() {
                *b = zeroed_page()?;
            }
            let prp_list = zeroed_page()?;
            io.push(SpinLock::new(IoQueue { q, bounce, prp_list, next_id: 0, commands: 0 }));
        }
        let mut d = Nvme {
            regs,
            io,
            sectors: 0,
            read_only: true,
            blank: false,
            max_sectors: max_pages * PAGE_SIZE as usize / SECTOR,
            namespaces: alloc::vec::Vec::new(),
            admin: SpinLock::new(None),
            model,
        };

        // Namespace 1: its size and sector size.
        unsafe { (page as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
        let identify = Command { dw0: ADMIN_IDENTIFY, nsid: 1, prp1: page, dw10: 0, ..Default::default() };
        run(regs, &mut admin, &mut id, identify)?;
        let ns = page as *const u8;
        let size = unsafe { read_volatile(ns as *const u64) };
        let format = unsafe { read_volatile(ns.add(26)) } & 0xF;
        let lbaf = unsafe { read_volatile(ns.add(128 + 4 * format as usize) as *const u32) };
        let sector_bits = (lbaf >> 16) & 0xFF;
        // Every active namespace (step 301): the list (CNS 2), then each
        // one's size and sector size.
        unsafe { (page as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
        let list = Command { dw0: ADMIN_IDENTIFY, nsid: 0, prp1: page, dw10: 2, ..Default::default() };
        let mut ids = alloc::vec::Vec::new();
        if run(regs, &mut admin, &mut id, list).is_ok() {
            for k in 0..64 {
                let n = unsafe { read_volatile((page as *const u32).add(k)) };
                if n == 0 {
                    break;
                }
                ids.push(n);
            }
        }
        if ids.is_empty() {
            ids.push(1);
        }
        for nsid in ids {
            if nsid == 1 {
                d.namespaces.push((1, size, 1 << sector_bits));
                continue;
            }
            unsafe { (page as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
            let ask = Command { dw0: ADMIN_IDENTIFY, nsid, prp1: page, dw10: 0, ..Default::default() };
            if run(regs, &mut admin, &mut id, ask).is_ok() {
                let ns = page as *const u8;
                let n_size = unsafe { read_volatile(ns as *const u64) };
                let f = unsafe { read_volatile(ns.add(26)) } & 0xF;
                let lbaf = unsafe { read_volatile(ns.add(128 + 4 * f as usize) as *const u32) };
                d.namespaces.push((nsid, n_size, 1 << ((lbaf >> 16) & 0xFF)));
            }
        }
        frame::free(page);
        if sector_bits != 9 {
            return Err("only disks with 512-byte sectors are supported");
        }
        if size == 0 {
            return Err("the disk is empty");
        }
        d.sectors = size;
        // Writable only if it is a disk made for Neo: a ustar header in
        // sector 0.
        let mut first = [0u8; SECTOR];
        d.transfer(0, Some(&mut first), None)?;
        d.read_only = &first[257..262] != b"ustar";
        // A blank disk (the first MiB all zeros, so no partition table, no
        // file system, nothing of anyone's) is an empty Neo archive: it is
        // used as DH0: and written. Anything else stays read-only.
        if d.read_only && size >= 131_072 && first.iter().all(|&b| b == 0) {
            let mut chunk = alloc::vec![0u8; 1 << 20];
            d.transfer(0, Some(&mut chunk), None)?;
            if chunk.iter().all(|&b| b == 0) {
                d.read_only = false;
                d.blank = true;
            }
        }
        *d.admin.lock() = Some((admin, id, page));
        Ok(d)
    }

    /// The SMART / Health Information log (512 bytes), read now.
    fn health(&self) -> Result<[u8; 512], &'static str> {
        let mut guard = self.admin.lock();
        let (admin, id, page) = guard.as_mut().ok_or("no admin queue")?;
        unsafe { (*page as *mut u8).write_bytes(0, 512) };
        // 128 dwords of page 2, for the whole controller.
        let cmd =
            Command { dw0: ADMIN_GET_LOG, nsid: 0xFFFF_FFFF, prp1: *page, dw10: (127 << 16) | 2, ..Default::default() };
        run(self.regs, admin, id, cmd)?;
        let mut log = [0u8; 512];
        unsafe { core::ptr::copy_nonoverlapping(*page as *const u8, log.as_mut_ptr(), 512) };
        Ok(log)
    }

    /// One command's worth on queue `io`: up to `max_sectors` sectors
    /// through its bounce pages.
    fn piece(&self, io: &mut IoQueue, nsid: u32, sector: u64, count: usize, write: bool) -> Result<(), &'static str> {
        let pages = (count * SECTOR).div_ceil(PAGE_SIZE as usize);
        let prp2 = match pages {
            0 | 1 => 0,
            2 => io.bounce[1],
            _ => {
                for k in 1..pages {
                    unsafe { (io.prp_list as *mut u64).add(k - 1).write_volatile(io.bounce[k]) };
                }
                io.prp_list
            }
        };
        let cmd = Command {
            dw0: if write { IO_WRITE } else { IO_READ },
            nsid,
            prp1: io.bounce[0],
            prp2,
            dw10: sector as u32,
            dw11: (sector >> 32) as u32,
            dw12: count as u32 - 1,
            ..Default::default()
        };
        io.commands += 1;
        run(self.regs, &mut io.q, &mut io.next_id, cmd).map(|_| ())
    }

    fn transfer(&self, sector: u64, output: Option<&mut [u8]>, input: Option<&[u8]>) -> Result<(), &'static str> {
        let t = crate::iostat::now();
        let len = output.as_ref().map(|b| b.len()).or(input.map(|b| b.len())).unwrap_or(0);
        let r = self.transfer_ns(1, self.sectors, sector, output, input);
        crate::iostat::record(crate::iostat::Kind::Nvme, input.is_some(), len, t);
        r
    }

    fn transfer_ns(
        &self,
        nsid: u32,
        sectors: u64,
        sector: u64,
        mut output: Option<&mut [u8]>,
        input: Option<&[u8]>,
    ) -> Result<(), &'static str> {
        let len = output.as_ref().map(|b| b.len()).or(input.map(|b| b.len())).unwrap_or(0);
        if len == 0 || len % SECTOR != 0 {
            return Err("a transfer is a whole number of sectors");
        }
        if sector + (len / SECTOR) as u64 > sectors && sectors != 0 {
            return Err("beyond the end of the disk");
        }
        // This processor's queue (step 298).
        let mut io = self.io[crate::arch::cpu() % self.io.len()].lock();
        let page = PAGE_SIZE as usize;
        let mut done = 0;
        while done < len {
            let n = (len - done).min(self.max_sectors * SECTOR);
            let at = sector + (done / SECTOR) as u64;
            if let Some(data) = input {
                for (k, chunk) in data[done..done + n].chunks(page).enumerate() {
                    // Safe: the bounce pages are this queue's, a page each.
                    unsafe { core::ptr::copy_nonoverlapping(chunk.as_ptr(), io.bounce[k] as *mut u8, chunk.len()) };
                }
                self.piece(&mut io, nsid, at, n / SECTOR, true)?;
            } else {
                self.piece(&mut io, nsid, at, n / SECTOR, false)?;
                if let Some(buf) = output.as_deref_mut() {
                    for (k, chunk) in buf[done..done + n].chunks_mut(page).enumerate() {
                        unsafe {
                            core::ptr::copy_nonoverlapping(io.bounce[k] as *const u8, chunk.as_mut_ptr(), chunk.len())
                        };
                    }
                }
            }
            done += n;
        }
        Ok(())
    }

    pub fn read(&self, sector: u64, buf: &mut [u8]) -> Result<(), &'static str> {
        self.transfer(sector, Some(buf), None)
    }

    pub fn write(&self, sector: u64, buf: &[u8]) -> Result<(), &'static str> {
        if self.read_only {
            return Err("the disk is read-only");
        }
        self.transfer(sector, None, Some(buf))
    }
}

/// The disk in use, set up once and then shared (each queue has its own lock).
static DISK: SpinLock<Option<&'static Nvme>> = SpinLock::new(None);

/// Looks for NVMe disks and sets them up; returns the size in sectors of
/// the one used: a Neo disk first, then a blank one, otherwise the first
/// disk, read-only.
pub fn init() -> Option<Result<u64, &'static str>> {
    let funcs = pci::find_all(|f| f.class >> 8 == 0x0108 && f.class & 0xFF == 0x02);
    if funcs.is_empty() {
        return None;
    }
    let mut best: Option<(u8, Nvme)> = None;
    let mut error = "no usable NVMe disk";
    for f in funcs {
        match Nvme::init(f) {
            Ok(d) => {
                let rank = if d.read_only {
                    0
                } else if d.blank {
                    1
                } else {
                    2
                };
                if best.as_ref().is_none_or(|(r, _)| rank > *r) {
                    best = Some((rank, d));
                }
            }
            Err(e) => error = e,
        }
    }
    Some(match best {
        Some((_, d)) => {
            let sectors = d.sectors;
            *DISK.lock() = Some(alloc::boxed::Box::leak(alloc::boxed::Box::new(d)));
            Ok(sectors)
        }
        None => Err(error),
    })
}

pub fn blank() -> bool {
    disk().is_some_and(|d| d.blank)
}

fn disk() -> Option<&'static Nvme> {
    *DISK.lock()
}

pub fn read(sector: u64, buf: &mut [u8]) -> Option<Result<(), &'static str>> {
    disk().map(|d| d.read(sector, buf))
}

pub fn write(sector: u64, buf: &[u8]) -> Option<Result<(), &'static str>> {
    disk().map(|d| d.write(sector, buf))
}

/// Writes even when the disk holds another system: only for the
/// Installer's allowed ranges (blockdev) and the Neo partition that DH0:
/// is on (`neo.root`, step 677). Callers check the range.
pub fn write_any(sector: u64, buf: &[u8]) -> Result<(), &'static str> {
    disk().ok_or("no NVMe disk")?.transfer(sector, None, Some(buf))
}

/// The I/O queues (one per processor) and the commands each carried.
pub fn queues() -> alloc::vec::Vec<u64> {
    disk().map_or(alloc::vec::Vec::new(), |d| d.io.iter().map(|q| q.lock().commands).collect())
}

/// Most bytes one command moves.
pub fn max_transfer() -> usize {
    disk().map_or(0, |d| d.max_sectors * SECTOR)
}

pub fn writable() -> bool {
    disk().is_some_and(|d| !d.read_only)
}

pub fn sectors() -> Option<u64> {
    disk().map(|d| d.sectors)
}

/// The other namespaces (step 301) that Neo can read: 512-byte sectors.
pub fn extra_namespaces() -> alloc::vec::Vec<u32> {
    disk().map_or(alloc::vec::Vec::new(), |d| {
        d.namespaces.iter().filter(|n| n.0 != 1 && n.2 == SECTOR as u32 && n.1 > 0).map(|n| n.0).collect()
    })
}

/// Sectors of namespace `nsid`.
pub fn ns_sectors(nsid: u32) -> Option<u64> {
    disk().and_then(|d| d.namespaces.iter().find(|n| n.0 == nsid).map(|n| n.1))
}

/// Reads from namespace `nsid` (read only: another namespace is never
/// written until the protected volumes of step 342 use them).
pub fn read_ns(nsid: u32, sector: u64, buf: &mut [u8]) -> Result<(), &'static str> {
    let d = disk().ok_or("no NVMe disk")?;
    let n = d.namespaces.iter().find(|n| n.0 == nsid).ok_or("no such namespace")?;
    if n.2 != SECTOR as u32 {
        return Err("only namespaces with 512-byte sectors are read so far");
    }
    let t = crate::iostat::now();
    let r = d.transfer_ns(nsid, n.1, sector, Some(buf), None);
    crate::iostat::record(crate::iostat::Kind::Nvme, false, buf.len(), t);
    r
}

/// One line per namespace, for IOSTAT and MOUNT.
pub fn namespace_lines() -> alloc::vec::Vec<alloc::string::String> {
    disk().map_or(alloc::vec::Vec::new(), |d| {
        d.namespaces
            .iter()
            .map(|&(id, n, bs)| {
                let mib = n * bs as u64 >> 20;
                let what = if id == 1 {
                    "the disk Neo reads first"
                } else if bs == SECTOR as u32 {
                    "a disk of its own, read only"
                } else {
                    "sectors other than 512 bytes: later"
                };
                alloc::format!("NVMe namespace {}: {} MiB, {}-byte sectors, {}.", id, mib, bs, what)
            })
            .collect()
    })
}

/// DISKHEALTH (step 763): the NVMe disk's own health log, as lines
/// `key=value` for Neo DOS: model, warning bits, temperature (°C), spare
/// and its threshold (%), life used (%), data read and written (GB),
/// power cycles, hours, unsafe shutdowns, media errors.
pub fn health_text() -> alloc::string::String {
    let Some(d) = disk() else { return alloc::string::String::from("none\n") };
    let model = core::str::from_utf8(&d.model).unwrap_or("?").trim();
    let log = match d.health() {
        Ok(l) => l,
        Err(e) => return alloc::format!("model={}\nerror={}\n", model, e),
    };
    let u128_at = |at: usize| {
        let mut b = [0u8; 16];
        b.copy_from_slice(&log[at..at + 16]);
        u128::from_le_bytes(b)
    };
    let kelvin = u16::from_le_bytes([log[1], log[2]]) as i32;
    // Data units are 1000 sectors of 512 bytes.
    let gb = |units: u128| units * 512_000 / 1_000_000_000;
    alloc::format!(
        "model={}\nwarning={}\ntemp={}\nspare={}\nspare_min={}\nused={}\nread_gb={}\nwritten_gb={}\ncycles={}\nhours={}\nunsafe={}\nmedia_errors={}\n",
        model,
        log[0],
        if kelvin > 0 { kelvin - 273 } else { 0 },
        log[3],
        log[4],
        log[5],
        gb(u128_at(32)),
        gb(u128_at(48)),
        u128_at(112),
        u128_at(128),
        u128_at(144),
        u128_at(160)
    )
}
