//! Programs: code running in user mode, each in its own address space.
//!
//! A process here is one thread plus an address space plus a table of
//! capabilities. The program can only reach the kernel through system calls
//! (see syscall.rs); touching kernel memory or running a privileged
//! instruction stops the program, and the rest of the system carries on.
//!
//! Capabilities (the Gate idea): a program can use a port only through a
//! handle in its own table, and each handle carries rights (send, receive).
//! A handle can also stand for a range of I/O ports, so that a driver can
//! run in user mode and reach exactly its own device and nothing else.
//! A program starts with the handles its creator gives it. It gets new
//! ones only by receiving a reply port in a message, or by looking a name
//! up, which itself needs the `lookup` permission.

use crate::arch::paging::{AddressSpace, USER_START};
use crate::ipc::Port;
use crate::mem::{frame, PAGE_SIZE};
use crate::sched;
use crate::sync::SpinLock;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicI64, AtomicU64, Ordering};

#[cfg(target_arch = "x86_64")]
pub const CODE_BASE: u64 = USER_START;
pub const STACK_TOP: u64 = USER_START + 0x1000_0000;
/// 256 KiB (64 KiB until round 19, 128 KiB until round 125, when Neo DOS
/// began to be built for size and its frames grew): Neo DOS makes its Neo BASIC machine,
/// 57 KB, on the stack the first time BASIC runs (it is no longer data in
/// BOOT:, Zen check), and a deep command then still has room.
const STACK_PAGES: u64 = 64;
/// Device memory is mapped here, 1 GiB above the code, in a 1 GiB window.
const DEVICE_BASE: u64 = USER_START + 0x4000_0000;
const DEVICE_END: u64 = DEVICE_BASE + 0x4000_0000;

pub const RIGHT_SEND: u8 = 1;
pub const RIGHT_RECV: u8 = 2;

/// What a handle gives access to.
#[derive(Clone)]
#[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
pub enum Cap {
    /// A message port, with send and/or receive rights.
    Port { port: Arc<Port>, rights: u8 },
    /// A range of x86 I/O ports, for a driver that runs in user mode
    /// (x86_64 only; ARM devices are reached through memory instead).
    Io { base: u16, len: u16 },
    /// A volume (the boot image or the disk): may list it and open its
    /// files.
    Dir(Volume),
    /// One read-only file: read it, or start it as a program.
    File { name: &'static str, data: FileData },
    /// The console's keyboard: may read what is typed.
    Console,
    /// An interrupt line (0-15), for a driver in user mode to wait on.
    Irq(u8),
    /// May add bytes to what the console reads, as a keyboard driver does.
    Typing,
    /// May move the pointer (mouse) and press its buttons, as a mouse
    /// driver does.
    Pointer,
    /// A range of device memory (a framebuffer, say) that the program may
    /// map into its address space. `wc`: a framebuffer, mapped
    /// write-combining where the CPU has it (x86_64 PAT, step 125).
    Mem { phys: u64, pages: u64, wc: bool },
    /// The Bluetooth adapter's packets, and the keys and movement of what
    /// is paired (step 627).
    Radio,
    /// May say which port keyboard bytes go to (the window in focus), as
    /// the display service does.
    KeyFocus,
    /// Memory shared between programs (a window's pixels, say): one
    /// program makes it, passes the handle in a message, and both map it.
    Shared(Arc<Shared>),
}

/// RAM shared between programs. It goes back to the frame allocator when
/// the last handle to it and the last mapping of it are gone.
pub struct Shared {
    pub phys: u64,
    pub pages: u64,
}

/// Pages programs have unmapped (call 30), for the boot log and tests.
pub static UNMAPPED_PAGES: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// The largest shared block a program may make: 80 MiB, so a Word file of
/// 64 MB with its pictures fits in one (step 1660; 16 MiB before).
pub const MAX_SHARED_PAGES: u64 = 20480;

impl Shared {
    /// Makes a block of `pages` zeroed, physically contiguous pages.
    pub fn new(pages: u64) -> Option<Arc<Shared>> {
        if pages == 0 || pages > MAX_SHARED_PAGES {
            return None;
        }
        let phys = Self::frames(pages)?;
        // RAM is identity mapped for the kernel.
        unsafe { core::ptr::write_bytes(phys as *mut u8, 0, (pages * PAGE_SIZE) as usize) };
        Some(Arc::new(Shared { phys, pages }))
    }
}

/// Step 1481: blocks of 2 MiB and more get large pages. Off until `TUNE`
/// measured that they help on this PC.
pub static LARGE_PAGES: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Pages in a large page.
const LARGE: u64 = 512;

impl Shared {
    /// `pages` frames in a row, from a 2 MiB edge when large pages are on.
    fn frames(pages: u64) -> Option<u64> {
        use crate::mem::frame;
        if pages >= LARGE && LARGE_PAGES.load(core::sync::atomic::Ordering::Relaxed) {
            if let Some(all) = frame::alloc_contiguous((pages + LARGE - 1) as usize) {
                let at = all.next_multiple_of(LARGE * PAGE_SIZE);
                let end = all + (pages + LARGE - 1) * PAGE_SIZE;
                // What is before and after goes back.
                let before = (all..at).step_by(PAGE_SIZE as usize);
                let after = (at + pages * PAGE_SIZE..end).step_by(PAGE_SIZE as usize);
                before.chain(after).for_each(frame::free);
                return Some(at);
            }
        }
        frame::alloc_contiguous(pages as usize)
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        for i in 0..self.pages {
            crate::mem::frame::free(self.phys + i * PAGE_SIZE);
        }
    }
}

/// The volumes a directory handle can stand for, named as in Neo DOS.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Volume {
    /// `BOOT:`, the boot image in memory.
    Boot,
    /// `DH0:`, the first disk.
    Disk,
    /// `RAM:`, the scratch disk in memory (memvol).
    Ram,
    /// `RAD:`, the kept disk in memory (memvol).
    Rad,
    /// Holds a volume's place when it is not there (DH0: with no disk).
    Absent,
    /// `USB0:`, `USB1:` or `DH1:` (mounts.rs): a stick or a foreign partition.
    Mounted(u8),
}

/// The bytes of an open file: in the boot image, or read from the disk.
#[derive(Clone)]
pub enum FileData {
    Static(&'static [u8]),
    Owned(Arc<[u8]>),
    /// Packed in BOOT: its whole name and the bytes; unpacked when it is
    /// first read, so a list of files with their sizes unpacks nothing.
    Packed(&'static str, &'static [u8]),
    /// A long file, read as it is asked for (step 1749).
    Far(Arc<crate::blockdev::Far>),
}

impl FileData {
    pub fn bytes(&self) -> &[u8] {
        match self {
            FileData::Static(b) => b,
            FileData::Owned(b) => b,
            FileData::Packed(name, b) => crate::bootfs::later(name, b),
            // Only a part at a time: nothing that needs all of it at once
            // (a program, a picture of the desk) is that long.
            FileData::Far(_) => &[],
        }
    }

    pub fn long(&self) -> usize {
        match self {
            FileData::Packed(_, b) => crate::bootfs::long(b),
            FileData::Far(f) => f.size as usize,
            _ => self.bytes().len(),
        }
    }
}

/// What kind of thing a handle stands for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Port,
    Io,
    Dir,
    File,
    Console,
    Irq,
    Typing,
    Pointer,
    Mem,
    Shared,
    KeyFocus,
    Radio,
}

impl Cap {
    pub fn new(port: Arc<Port>, rights: u8) -> Self {
        Cap::Port { port, rights }
    }

    #[cfg(target_arch = "x86_64")]
    pub fn io(base: u16, len: u16) -> Self {
        Cap::Io { base, len }
    }
}

pub struct Process {
    space: Option<AddressSpace>,
    /// Where the program starts.
    entry: u64,
    handles: Vec<Option<Cap>>,
    /// May look ports up by name.
    pub may_lookup: bool,
    /// Where the next device memory mapping goes.
    device_next: u64,
    /// Programs this one started.
    children: Vec<u64>,
    /// What this program has mapped of device and shared memory: where,
    /// how many pages, and the shared block it keeps alive.
    mapped: Vec<(u64, u64, Option<Arc<Shared>>)>,
    /// Ranges given back with `unmap`, used again before `device_next`.
    free_ranges: Vec<(u64, u64)>,
}

impl Process {
    /// The port behind `handle`, if the handle exists and has `right`.
    pub fn port(&self, handle: u64, right: u8) -> Option<Arc<Port>> {
        match self.handles.get(handle as usize) {
            Some(Some(Cap::Port { port, rights })) if rights & right == right => Some(port.clone()),
            _ => None,
        }
    }

    /// The ports of others this program may only send to (for the display
    /// service: the windows' event ports).
    pub fn send_ports(&self) -> Vec<Arc<Port>> {
        let mut out: Vec<Arc<Port>> = Vec::new();
        for c in self.handles.iter().flatten() {
            if let Cap::Port { port, rights } = c {
                if *rights == RIGHT_SEND && !out.iter().any(|p| Arc::ptr_eq(p, port)) {
                    out.push(port.clone());
                }
            }
        }
        out
    }

    /// What `handle` is, if it exists.
    pub fn kind(&self, handle: u64) -> Option<Kind> {
        match self.handles.get(handle as usize)? {
            Some(Cap::Port { .. }) => Some(Kind::Port),
            Some(Cap::Io { .. }) => Some(Kind::Io),
            Some(Cap::Dir(_)) => Some(Kind::Dir),
            Some(Cap::File { .. }) => Some(Kind::File),
            Some(Cap::Console) => Some(Kind::Console),
            Some(Cap::Irq(_)) => Some(Kind::Irq),
            Some(Cap::Typing) => Some(Kind::Typing),
            Some(Cap::Pointer) => Some(Kind::Pointer),
            Some(Cap::Mem { .. }) => Some(Kind::Mem),
            Some(Cap::Shared(_)) => Some(Kind::Shared),
            Some(Cap::KeyFocus) => Some(Kind::KeyFocus),
            Some(Cap::Radio) => Some(Kind::Radio),
            None => None,
        }
    }

    /// The file behind `handle`, if it is a file handle.
    pub fn file(&self, handle: u64) -> Option<(&'static str, FileData)> {
        match self.handles.get(handle as usize) {
            Some(Some(Cap::File { name, data })) => Some((name, data.clone())),
            _ => None,
        }
    }

    /// The volume behind `handle`, if it is a directory handle.
    pub fn volume(&self, handle: u64) -> Option<Volume> {
        match self.handles.get(handle as usize) {
            Some(Some(Cap::Dir(v))) => Some(*v),
            _ => None,
        }
    }

    /// The interrupt line behind `handle`, if it is an interrupt handle.
    pub fn irq_line(&self, handle: u64) -> Option<usize> {
        match self.handles.get(handle as usize) {
            Some(Some(Cap::Irq(line))) => Some(*line as usize),
            _ => None,
        }
    }

    /// Maps the device memory behind `handle` into this program; returns
    /// where. Each call maps it again at a new address.
    pub fn map_device(&mut self, handle: u64) -> Option<u64> {
        let (phys, pages, shared, wc) = match self.handles.get(handle as usize).cloned() {
            Some(Some(Cap::Mem { phys, pages, wc })) => (phys, pages, None, wc),
            Some(Some(Cap::Shared(sh))) => (sh.phys, sh.pages, Some(sh), false),
            _ => return None,
        };
        // Large pages (step 1481) need a 2 MiB edge with no small pages
        // under it; small ones take the places that had small ones first.
        const EDGE: u64 = LARGE * PAGE_SIZE;
        let large = shared.is_some()
            && pages >= LARGE
            && phys % EDGE == 0
            && LARGE_PAGES.load(core::sync::atomic::Ordering::Relaxed);
        let space = self.space.as_mut()?;
        let fits = |space: &AddressSpace, at: u64| {
            at % EDGE == 0 && (0..pages / LARGE).all(|k| space.large_fits(at + k * EDGE))
        };
        // A range given back earlier, if one is large enough; else new.
        let room = |r: &(u64, u64)| r.1 >= pages;
        let ranges = &self.free_ranges;
        let reuse = if large {
            ranges.iter().position(|r| room(r) && fits(space, r.0))
        } else {
            let small = ranges.iter().position(|r| room(r) && !fits(space, r.0));
            small.or_else(|| ranges.iter().position(room))
        };
        let at = match reuse {
            Some(i) => self.free_ranges[i].0,
            None if large => self.device_next.next_multiple_of(EDGE),
            None => self.device_next,
        };
        if reuse.is_none() && at + pages * PAGE_SIZE > DEVICE_END {
            return None;
        }
        let big = if large { pages / LARGE * LARGE } else { 0 };
        for i in (0..big).step_by(LARGE as usize) {
            space.map_user_shared_2m(at + i * PAGE_SIZE, phys + i * PAGE_SIZE);
        }
        for i in big..pages {
            let (v, f) = (at + i * PAGE_SIZE, phys + i * PAGE_SIZE);
            if shared.is_some() {
                space.map_user_shared_4k(v, f);
            } else if wc {
                space.map_user_framebuffer_4k(v, f);
            } else {
                space.map_user_device_4k(v, f);
            }
        }
        // A mapping keeps shared memory alive even if the handle is closed.
        self.mapped.push((at, pages, shared));
        match reuse {
            Some(i) => {
                let (start, n) = self.free_ranges[i];
                if n > pages {
                    self.free_ranges[i] = (start + pages * PAGE_SIZE, n - pages);
                } else {
                    self.free_ranges.swap_remove(i);
                }
            }
            None => self.device_next = at + (pages + 1) * PAGE_SIZE, // one page apart
        }
        Some(at)
    }

    /// Takes the mapping that starts at `at` out of the program (call 30):
    /// a window's pixels once the window is closed, say. Shared memory is
    /// freed when nobody keeps it any more. Returns the pages unmapped.
    pub fn unmap(&mut self, at: u64) -> Option<u64> {
        let i = self.mapped.iter().position(|m| m.0 == at)?;
        let (at, pages, shared) = self.mapped.swap_remove(i);
        let space = self.space.as_mut()?;
        for p in 0..pages {
            space.unmap_user_4k(at + p * PAGE_SIZE);
        }
        drop(shared);
        self.free_ranges.push((at, pages));
        UNMAPPED_PAGES.fetch_add(pages, core::sync::atomic::Ordering::Relaxed);
        Some(pages)
    }

    /// The size of the shared memory behind `handle`, in bytes.
    pub fn shared_bytes(&self, handle: u64) -> Option<u64> {
        match self.handles.get(handle as usize) {
            Some(Some(Cap::Shared(sh))) => Some(sh.pages * PAGE_SIZE),
            _ => None,
        }
    }

    /// A copy of the capability behind `handle`, to hand to a new program.
    pub fn cap(&self, handle: u64) -> Option<Cap> {
        self.handles.get(handle as usize)?.clone()
    }

    /// Remembers a program this one started, so that it may wait for it.
    pub fn add_child(&mut self, id: u64) {
        self.children.push(id);
    }

    pub fn is_child(&self, id: u64) -> bool {
        self.children.contains(&id)
    }

    /// The I/O port at `offset` inside the range behind `handle`.
    #[cfg(target_arch = "x86_64")]
    pub fn io_port(&self, handle: u64, offset: u64) -> Option<u16> {
        match self.handles.get(handle as usize) {
            Some(Some(Cap::Io { base, len })) if offset < *len as u64 => Some(base + offset as u16),
            _ => None,
        }
    }

    /// Adds a capability; returns its handle (reusing a free slot).
    pub fn grant(&mut self, cap: Cap) -> u64 {
        if let Some(i) = self.handles.iter().position(|h| h.is_none()) {
            self.handles[i] = Some(cap);
            i as u64
        } else {
            self.handles.push(Some(cap));
            (self.handles.len() - 1) as u64
        }
    }

    pub fn close(&mut self, handle: u64) -> bool {
        match self.handles.get_mut(handle as usize) {
            Some(slot @ Some(_)) => {
                *slot = None;
                true
            }
            _ => false,
        }
    }

    pub fn root(&self) -> u64 {
        self.space.as_ref().unwrap().root()
    }

    pub fn space(&self) -> &AddressSpace {
        self.space.as_ref().unwrap()
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Some(space) = self.space.take() {
            space.destroy_user();
        }
    }
}

/// Builds an address space holding a copy of `image` (read-only, at
/// CODE_BASE) and an empty stack below STACK_TOP.
#[cfg(target_arch = "x86_64")]
fn load(image: &[u8]) -> Process {
    let mut space = AddressSpace::new_user();
    let pages = (image.len() as u64).div_ceil(PAGE_SIZE).max(1);
    for i in 0..pages {
        let f = frame::alloc().expect("out of memory loading a program");
        let dst = f as *mut u8; // physical memory is identity mapped
        unsafe { dst.write_bytes(0, PAGE_SIZE as usize) };
        let from = (i * PAGE_SIZE) as usize;
        let n = (image.len() - from).min(PAGE_SIZE as usize);
        unsafe { core::ptr::copy_nonoverlapping(image.as_ptr().add(from), dst, n) };
        space.map_user_4k(CODE_BASE + i * PAGE_SIZE, f, false);
    }
    map_stack(&mut space);
    Process {
        space: Some(space),
        entry: CODE_BASE,
        handles: Vec::new(),
        may_lookup: false,
        mapped: Vec::new(),
        free_ranges: Vec::new(),
        device_next: DEVICE_BASE,
        children: Vec::new(),
    }
}

fn map_stack(space: &mut AddressSpace) {
    for i in 1..=STACK_PAGES {
        let f = frame::alloc().expect("out of memory for a program stack");
        unsafe { (f as *mut u8).write_bytes(0, PAGE_SIZE as usize) };
        space.map_user_4k(STACK_TOP - i * PAGE_SIZE, f, true);
    }
}

/// Builds an address space from an ELF executable. Each segment must lie in
/// the user part below the stack, start on its own page and not overlap
/// another; the entry point must be in an executable segment.
fn load_elf(file: &[u8]) -> Result<Process, &'static str> {
    use crate::arch::paging::is_user;
    use crate::elf::{self, PF_W, PF_X};

    let img = elf::parse(file)?;
    let below_stack = STACK_TOP - STACK_PAGES * PAGE_SIZE;
    let mut spans: Vec<(u64, u64)> = Vec::new();
    for s in &img.segments {
        let end = s.vaddr + s.mem_size;
        if !is_user(s.vaddr) || end > below_stack {
            return Err("segment outside the program's part of memory");
        }
        if s.vaddr % PAGE_SIZE != 0 {
            return Err("segment does not start on a page");
        }
        let span = (s.vaddr, end.next_multiple_of(PAGE_SIZE));
        if spans.iter().any(|&(a, b)| span.0 < b && a < span.1) {
            return Err("segments overlap");
        }
        spans.push(span);
    }
    let entry_ok =
        img.segments.iter().any(|s| s.flags & PF_X != 0 && (s.vaddr..s.vaddr + s.mem_size).contains(&img.entry));
    if !entry_ok {
        return Err("entry point is not in executable code");
    }

    let mut space = AddressSpace::new_user();
    for s in &img.segments {
        let pages = s.mem_size.div_ceil(PAGE_SIZE);
        for i in 0..pages {
            let Some(f) = frame::alloc() else {
                space.destroy_user();
                return Err("out of memory");
            };
            let dst = f as *mut u8; // physical memory is identity mapped
            unsafe { dst.write_bytes(0, PAGE_SIZE as usize) };
            let page_off = i * PAGE_SIZE;
            if page_off < s.file_size {
                let n = (s.file_size - page_off).min(PAGE_SIZE) as usize;
                let src = &file[(s.offset + page_off) as usize..][..n];
                unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), dst, n) };
            }
            space.map_user_4k(s.vaddr + page_off, f, s.flags & PF_W != 0);
        }
    }
    map_stack(&mut space);
    Ok(Process {
        space: Some(space),
        entry: img.entry,
        handles: Vec::new(),
        may_lookup: false,
        mapped: Vec::new(),
        free_ranges: Vec::new(),
        device_next: DEVICE_BASE,
        children: Vec::new(),
    })
}

/// Starts a program from a raw machine-code image with the given
/// capabilities as handles 0, 1, 2... Returns its thread id.
#[cfg(target_arch = "x86_64")]
pub fn spawn(name: &'static str, image: &[u8], caps: Vec<Cap>, may_lookup: bool) -> u64 {
    start(name, load(image), caps, may_lookup)
}

/// Starts a program from an ELF executable. Returns its thread id, or why
/// the file was refused.
pub fn spawn_elf(name: &'static str, file: &[u8], caps: Vec<Cap>, may_lookup: bool) -> Result<u64, &'static str> {
    Ok(start(name, load_elf(file)?, caps, may_lookup))
}

fn start(name: &'static str, mut p: Process, caps: Vec<Cap>, may_lookup: bool) -> u64 {
    for c in caps {
        p.grant(c);
    }
    p.may_lookup = may_lookup;
    sched::spawn_process(name, p, user_entry)
}

/// First code of a program thread: drops to user mode.
fn user_entry() {
    let entry = sched::with_current_process(|p| p.entry).expect("program thread without a program");
    crate::arch::enter_user(entry, STACK_TOP)
}

/// How programs ended, for diagnostics and the self-test.
pub static STOPPED: AtomicU64 = AtomicU64::new(0);
pub static LAST_EXIT: AtomicI64 = AtomicI64::new(i64::MIN);

/// The exit code reported for a program the kernel had to stop.
pub const STOPPED_CODE: i64 = -255;

/// How recent programs ended: (thread id, exit code), the last 64.
static EXITS: SpinLock<VecDeque<(u64, i64)>> = SpinLock::new(VecDeque::new());

fn record_exit(code: i64) {
    if sched::current_name() == crate::display::NAME {
        crate::display::note_windows();
    }
    let mut exits = EXITS.lock();
    if exits.len() == 64 {
        exits.pop_front();
    }
    exits.push_back((sched::current_id(), code));
}

/// The exit code of program `id`, if it has ended (lately).
pub fn ended(id: u64) -> Option<i64> {
    EXITS.lock().iter().find(|e| e.0 == id).map(|e| e.1)
}

/// Waits until program `id` has ended; returns its exit code.
pub fn wait(id: u64) -> i64 {
    loop {
        if let Some(&(_, code)) = EXITS.lock().iter().find(|e| e.0 == id) {
            return code;
        }
        sched::sleep(1);
    }
}

/// The same for `ticks` at most; None when it still runs then.
pub fn wait_for(id: u64, ticks: u64) -> Option<i64> {
    for _ in 0..ticks.max(1) {
        if let Some(&(_, code)) = EXITS.lock().iter().find(|e| e.0 == id) {
            return Some(code);
        }
        sched::sleep(1);
    }
    None
}

/// A program asked to end.
pub fn exit(code: i64) -> ! {
    LAST_EXIT.store(code, Ordering::Relaxed);
    record_exit(code);
    sched::exit()
}

/// BREAK n ended this program (step 206): like Ctrl+C on the Amiga, which
/// sent a break signal and the program ended with "***Break". The exit code
/// is 20, the AmigaDOS RETURN_FAIL.
pub fn end_by_break() -> ! {
    crate::kprintln!("Program {} ended by BREAK.", sched::current_name());
    exit(20)
}

/// The last program the kernel had to stop, for the Grim Reaper report in
/// Neo DOS (`GURU`): name, reason, where, detail, the Guru Meditation
/// number and how many programs were stopped since start.
/// Inspired by: Guru Meditation (AmigaOS 1.x, 1985) and the Grim Reaper
/// crash requester (AmigaOS 4.0, 2006).
#[derive(Clone, Copy)]
struct LastStop {
    name: &'static str,
    reason: &'static str,
    pc: u64,
    detail: u64,
    code: u64,
}

static LAST_STOP: SpinLock<Option<LastStop>> = SpinLock::new(None);

/// The registers and the return addresses of the last stopped program
/// (step 491), set by the exception handler just before `stop`. Names
/// of the registers in the order they are kept.
pub const REG_NAMES: [&str; 18] = [
    "rax", "rbx", "rcx", "rdx", "rsi", "rdi", "rbp", "rsp", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15",
    "rip", "rflags",
];
static LAST_REGS: SpinLock<Option<([u64; 18], [u64; 8], usize)>> = SpinLock::new(None);

/// Keeps the registers of the program that is about to be stopped, and
/// walks its stack by the frame pointers (rbp) for up to eight return
/// addresses, reading only memory that is the program's own.
pub fn note_registers(regs: [u64; 18]) {
    let mut trace = [0u64; 8];
    let mut n = 0;
    let mut fp = regs[6];
    while n < trace.len() && fp != 0 && fp % 8 == 0 {
        let ok = sched::with_current_process(|p| p.space().user_range_ok(fp, 16, false)).unwrap_or(false);
        if !ok {
            break;
        }
        // Checked above: mapped and the program's own, in the address
        // space that is active now.
        let (next, ret) = unsafe { (*(fp as *const u64), *((fp + 8) as *const u64)) };
        if ret == 0 {
            break;
        }
        trace[n] = ret;
        n += 1;
        if next <= fp {
            break;
        }
        fp = next;
    }
    *LAST_REGS.lock() = Some((regs, trace, n));
}

/// The Guru Meditation number of a program that was stopped: what went
/// wrong (the CPU exception, or the exception class on ARM) and the low
/// half of the address it happened at. Bit 31 of the first half stays
/// clear: on the Amiga a set bit 31 meant a dead end, and a stopped
/// program is not one, the system carries on.
pub fn guru_number(code: u64, pc: u64) -> (u32, u32) {
    ((code & 0x7fff_ffff) as u32, pc as u32)
}

/// The Grim Reaper report on the last stopped program, one field a line:
/// `name`, `reason`, `at`, `detail`, `guru`, `stopped` (how many since
/// start). Empty when no program was stopped.
pub fn last_stop_text() -> alloc::string::String {
    let Some(s) = *LAST_STOP.lock() else {
        return alloc::string::String::new();
    };
    let (a, b) = guru_number(s.code, s.pc);
    let mut text = alloc::format!(
        "name {}\nreason {}\nat {:#x}\ndetail {:#x}\nguru {:08X}.{:08X}\nstopped {}\n",
        s.name,
        s.reason,
        s.pc,
        s.detail,
        a,
        b,
        STOPPED.load(Ordering::Relaxed)
    );
    // Step 491: the registers, two lines of nine, and the return
    // addresses found by the frame pointers.
    if let Some((regs, trace, n)) = *LAST_REGS.lock() {
        use core::fmt::Write;
        for half in 0..2 {
            text.push_str("regs");
            for k in half * 9..half * 9 + 9 {
                let _ = write!(text, " {}={:x}", REG_NAMES[k], regs[k]);
            }
            text.push('\n');
        }
        text.push_str("trace");
        if n == 0 {
            text.push_str(" none (no frame pointers)");
        }
        for r in &trace[..n] {
            let _ = write!(text, " {:#x}", r);
        }
        text.push('\n');
    }
    text
}

/// A program did something it may not: report it and end that program only.
/// `code` says what happened (the CPU exception number on x86_64, the
/// exception class on AArch64), `pc` is where it happened, `detail` the
/// faulting address or error code.
pub fn stop(reason: &'static str, code: u64, pc: u64, detail: u64) -> ! {
    let name = sched::current_name();
    crate::kprintln!("Program {} stopped: {} at {:#x} ({:#x})", name, reason, pc, detail);
    let (a, b) = guru_number(code, pc);
    crate::kprintln!("  Grim Reaper: Guru Meditation #{:08X}.{:08X}; the system carries on.", a, b);
    *LAST_STOP.lock() = Some(LastStop { name, reason, pc, detail, code });
    #[cfg(not(target_arch = "x86_64"))]
    {
        *LAST_REGS.lock() = None;
    }
    STOPPED.fetch_add(1, Ordering::Relaxed);
    record_exit(STOPPED_CODE);
    sched::exit()
}
