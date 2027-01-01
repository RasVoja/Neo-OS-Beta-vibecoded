//! neo-rt: what a Fortress program needs to run.
//!
//! - `_start`, which aligns the stack and calls the program's `neo_main`;
//! - safe wrappers for every system call (numbers as in fortress/src/syscall.rs);
//! - `print!` / `println!` through the kernel's print call;
//! - a panic handler that prints the message and exits with code -1.
//!
//! With the `genode` feature the same program runs as a Genode component
//! instead (decision 0001): every system call goes to one C function,
//! `neo_genode_call`, which the component in `genode/` implements with
//! Genode's services, and there is no `_start` (Genode starts the
//! component, which calls `neo_genode_main`).
//!
//! A program looks like this:
//!
//! ```ignore
//! #![no_std]
//! #![no_main]
//! use neo_rt::println;
//!
//! #[no_mangle]
//! fn neo_main() -> i64 {
//!     println!("Hello!");
//!     0
//! }
//! ```

#![no_std]

pub mod lang;

#[cfg(not(feature = "genode"))]
use core::arch::{asm, global_asm};
use core::fmt;

pub type Handle = u64;

pub const ERR_BASE: u64 = u64::MAX - 0xFF;
pub const ERR_UNKNOWN_CALL: u64 = ERR_BASE;
pub const ERR_BAD_POINTER: u64 = ERR_BASE + 1;
pub const ERR_NOT_FOUND: u64 = ERR_BASE + 2;
pub const ERR_BAD_HANDLE: u64 = ERR_BASE + 3;
pub const ERR_DENIED: u64 = ERR_BASE + 4;
/// The disk has no room for the file, or the file is too large.
pub const ERR_FULL: u64 = ERR_BASE + 5;
/// The disk or stick itself failed.
pub const ERR_DISK: u64 = ERR_BASE + 6;
pub const NO_HANDLE: Handle = u64::MAX;

/// Why a system call failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    UnknownCall,
    BadPointer,
    NotFound,
    BadHandle,
    Denied,
    Other(u64),
}

fn check(r: u64) -> Result<u64, Error> {
    match r {
        ERR_UNKNOWN_CALL => Err(Error::UnknownCall),
        ERR_BAD_POINTER => Err(Error::BadPointer),
        ERR_NOT_FOUND => Err(Error::NotFound),
        ERR_BAD_HANDLE => Err(Error::BadHandle),
        ERR_DENIED => Err(Error::Denied),
        r if r >= ERR_BASE => Err(Error::Other(r)),
        r => Ok(r),
    }
}

#[cfg(feature = "genode")]
extern "C" {
    fn neo_genode_call(n: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64;
}

#[cfg(feature = "genode")]
#[inline(always)]
unsafe fn syscall(n: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
    neo_genode_call(n, a0, a1, a2, a3)
}

#[cfg(all(target_arch = "x86_64", not(feature = "genode")))]
#[inline(always)]
unsafe fn syscall(n: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
    let r: u64;
    asm!(
        "syscall",
        inlateout("rax") n => r,
        inlateout("rdi") a0 => _,
        inlateout("rsi") a1 => _,
        inlateout("rdx") a2 => _,
        inlateout("r10") a3 => _,
        lateout("rcx") _, lateout("r11") _, lateout("r8") _, lateout("r9") _,
        options(nostack)
    );
    r
}

#[cfg(all(target_arch = "aarch64", not(feature = "genode")))]
#[inline(always)]
unsafe fn syscall(n: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
    let r: u64;
    asm!(
        "svc #0",
        in("x8") n,
        inlateout("x0") a0 => r,
        in("x1") a1,
        in("x2") a2,
        in("x3") a3,
        options(nostack)
    );
    r
}

/// Ends the program.
pub fn exit(code: i64) -> ! {
    unsafe { syscall(0, code as u64, 0, 0, 0) };
    loop {}
}

pub fn print(s: &str) -> Result<u64, Error> {
    check(unsafe { syscall(1, s.as_ptr() as u64, s.len() as u64, 0, 0) })
}

/// Looks a port up by name; needs the lookup permission.
pub fn find_port(name: &str) -> Result<Handle, Error> {
    check(unsafe { syscall(2, name.as_ptr() as u64, name.len() as u64, 0, 0) })
}

pub fn send(h: Handle, tag: u64, a0: u64, a1: u64) -> Result<(), Error> {
    check(unsafe { syscall(3, h, tag, a0, a1) }).map(|_| ())
}

pub fn sleep(ticks: u64) {
    unsafe { syscall(4, ticks, 0, 0, 0) };
}

/// A received message.
#[derive(Debug, Clone, Copy)]
pub struct Message {
    pub tag: u64,
    pub a0: u64,
    pub a1: u64,
    pub sender: u64,
    /// Where to send the answer, if the sender wants one.
    pub reply: Option<Handle>,
    /// A handle that came with the message (shared memory, say).
    pub handle: Option<Handle>,
}

pub fn recv(h: Handle) -> Result<Message, Error> {
    recv_with(h, 0)
}

/// Like `recv`, but returns `None` at once when no message is waiting.
pub fn try_recv(h: Handle) -> Result<Option<Message>, Error> {
    match recv_with(h, 1) {
        Ok(m) => Ok(Some(m)),
        Err(Error::NotFound) => Ok(None),
        Err(e) => Err(e),
    }
}

fn recv_with(h: Handle, poll: u64) -> Result<Message, Error> {
    let mut buf = [0u64; 6];
    check(unsafe { syscall(5, h, buf.as_mut_ptr() as u64, poll, 0) })?;
    let handle = |w: u64| (w != NO_HANDLE).then_some(w);
    Ok(Message { tag: buf[0], a0: buf[1], a1: buf[2], sender: buf[3], reply: handle(buf[4]), handle: handle(buf[5]) })
}

/// Sends a request and waits for the answer's first word.
pub fn call(h: Handle, tag: u64, a0: u64, a1: u64) -> Result<u64, Error> {
    check(unsafe { syscall(6, h, tag, a0, a1) })
}

pub fn close(h: Handle) -> Result<(), Error> {
    check(unsafe { syscall(7, h, 0, 0, 0) }).map(|_| ())
}

/// Writes a byte to an I/O port range (x86_64 only) the program was given (an I/O handle).
pub fn io_out(h: Handle, offset: u16, val: u8) -> Result<(), Error> {
    check(unsafe { syscall(8, h, offset as u64, val as u64, 0) }).map(|_| ())
}

/// Reads a byte from an I/O port range the program was given.
pub fn io_in(h: Handle, offset: u16) -> Result<u8, Error> {
    check(unsafe { syscall(9, h, offset as u64, 0, 0) }).map(|v| v as u8)
}

/// 16-bit port access; the two bytes must both be inside the range.
pub fn io_out16(h: Handle, offset: u16, val: u16) -> Result<(), Error> {
    check(unsafe { syscall(8, h, offset as u64, val as u64, 2) }).map(|_| ())
}

pub fn io_in16(h: Handle, offset: u16) -> Result<u16, Error> {
    check(unsafe { syscall(9, h, offset as u64, 0, 2) }).map(|v| v as u16)
}

/// Maps the device memory behind `mem` into this program; returns its
/// address.
pub fn map_device(mem: Handle) -> Result<*mut u8, Error> {
    check(unsafe { syscall(19, mem, 0, 0, 0) }).map(|a| a as *mut u8)
}

/// Takes a mapping that `map_device` made out of this program again (call
/// 30); shared memory is freed once nobody has it mapped. Returns the pages.
pub fn unmap(at: *const u8) -> Result<u64, Error> {
    check(unsafe { syscall(30, at as u64, 0, 0, 0) })
}

/// Opens a file of the boot image through a directory handle.
pub fn open(dir: Handle, name: &str) -> Result<Handle, Error> {
    check(unsafe { syscall(10, dir, name.as_ptr() as u64, name.len() as u64, 0) })
}

/// Reads from `offset` into `buf`; returns how many bytes were read.
pub fn read(file: Handle, buf: &mut [u8], offset: u64) -> Result<usize, Error> {
    check(unsafe { syscall(11, file, buf.as_mut_ptr() as u64, buf.len() as u64, offset) }).map(|n| n as usize)
}

/// One request of an I/O batch (step 299), 32 bytes as the kernel reads it.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct IoEntry {
    /// 0 nothing, `IO_READ` or `IO_SIZE`.
    pub op: u32,
    pub handle: u32,
    pub offset: u64,
    pub buf: u64,
    pub len: u32,
    /// Filled in: bytes read or the size, or negative: -1 bad handle, -2
    /// bad pointer, -3 unknown op.
    pub result: i32,
}

pub const IO_READ: u32 = 1;
pub const IO_SIZE: u32 = 2;

impl IoEntry {
    /// Read up to `buf.len()` bytes of `file` from `offset` into `buf`.
    pub fn read(file: Handle, buf: &mut [u8], offset: u64) -> IoEntry {
        IoEntry {
            op: IO_READ,
            handle: file as u32,
            offset,
            buf: buf.as_mut_ptr() as u64,
            len: buf.len().min(u32::MAX as usize) as u32,
            result: 0,
        }
    }
    /// The size of `file`.
    pub fn size(file: Handle) -> IoEntry {
        IoEntry { op: IO_SIZE, handle: file as u32, ..Default::default() }
    }
}

/// Sends up to 64 requests in one call (step 299, in the manner of
/// io_uring); each entry's `result` is filled in.
pub fn io_batch(entries: &mut [IoEntry]) -> Result<usize, Error> {
    check(unsafe { syscall(48, entries.as_mut_ptr() as u64, entries.len() as u64, 0, 0) }).map(|n| n as usize)
}

/// Name of file number `index` in the directory, written into `buf`;
/// returns the full name length (the name may have been cut), or NotFound
/// past the last file.
pub fn list(dir: Handle, index: u64, buf: &mut [u8]) -> Result<usize, Error> {
    check(unsafe { syscall(12, dir, index, buf.as_mut_ptr() as u64, buf.len() as u64) }).map(|n| n as usize)
}

/// Writes the file `name` on the disk behind `dir` (replacing an earlier
/// one): `buf` holds the name and then the contents.
pub fn put(dir: Handle, buf: &[u8], name_len: usize) -> Result<usize, Error> {
    check(unsafe { syscall(40, dir, buf.as_ptr() as u64, buf.len() as u64, name_len as u64) }).map(|n| n as usize)
}

/// Deletes the file `name` on the disk behind `dir`.
pub fn remove(dir: Handle, name: &str) -> Result<(), Error> {
    check(unsafe { syscall(41, dir, name.as_ptr() as u64, name.len() as u64, 0) }).map(|_| ())
}

/// When the file `name` was written, in seconds since 1970 (0 when the
/// volume keeps no dates).
pub fn file_time(dir: Handle, name: &str) -> Result<u64, Error> {
    check(unsafe { syscall(46, dir, name.as_ptr() as u64, name.len() as u64, 0) })
}

/// Whether the volume behind `dir` can be written, and its free bytes.
pub fn volume_status(dir: Handle) -> Result<(bool, u64), Error> {
    check(unsafe { syscall(42, dir, 0, 0, 0) }).map(|r| (r & 1 == 1, r >> 1))
}

/// Whether a volume lives only in memory and is gone at restart (BOOT:,
/// and DH0: on a PC with no Neo disk yet).
pub fn volume_in_memory(dir: Handle) -> bool {
    matches!(check(unsafe { syscall(42, dir, 1, 0, 0) }), Ok(1))
}

/// How many bytes RAM: or RAD: holds now (they grow with their files).
pub fn volume_used(dir: Handle) -> Result<u64, Error> {
    check(unsafe { syscall(42, dir, 2, 0, 0) })
}

/// The screen's width, height and bytes per line, asked through the
/// handle of its memory.
pub fn screen_mode(fb: Handle) -> Result<(u64, u64, u64), Error> {
    let mut v = [0u64; 3];
    check(unsafe { syscall(44, fb, v.as_mut_ptr() as u64, 0, 0) })?;
    Ok((v[0], v[1], v[2]))
}

/// The wall clock: seconds since 1 January 1970 (UTC).
pub fn clock() -> u64 {
    unsafe { syscall(45, 0, 0, 0, 0) }
}

/// Starts the program in `file`, giving it a copy of `pass` (or nothing,
/// with NO_HANDLE) as its handle 0. Returns its id.
pub fn spawn(file: Handle, pass: Handle) -> Result<u64, Error> {
    check(unsafe { syscall(13, file, pass, 0, 0) })
}

/// The same for a program that gets `pass` and nothing else, ever: it may
/// not look up ports either (step 1667, the document filters).
pub fn spawn_alone(file: Handle, pass: Handle) -> Result<u64, Error> {
    check(unsafe { syscall(13, file, pass, 1, 0) })
}

/// Waits at most `ticks` for a program this one started; None when it
/// still runs (or is not ours).
pub fn wait_for(id: u64, ticks: u64) -> Option<i64> {
    let r = unsafe { syscall(14, id, ticks.max(1), 0, 0) };
    (r != ERR_NOT_FOUND && r != ERR_DENIED).then_some(r as i64)
}

/// Exit code the kernel reports for a program it had to stop.
pub const STOPPED_CODE: i64 = -255;

/// Waits for a program this one started; returns its exit code.
pub fn wait(id: u64) -> Result<i64, Error> {
    // Exit codes can be negative, so they overlap the error range; the
    // kernel only fails here for an id that is not ours.
    let r = unsafe { syscall(14, id, 0, 0, 0) };
    if r == ERR_NOT_FOUND {
        Err(Error::NotFound)
    } else {
        Ok(r as i64)
    }
}

pub fn file_size(file: Handle) -> Result<u64, Error> {
    check(unsafe { syscall(15, file, 0, 0, 0) })
}

/// Waits until something is typed on the console (needs the console
/// handle) and reads it: at least one byte.
pub fn read_input(console: Handle, buf: &mut [u8]) -> Result<usize, Error> {
    check(unsafe { syscall(16, console, buf.as_mut_ptr() as u64, buf.len() as u64, 0) }).map(|n| n as usize)
}

/// The same without waiting: 0 when nothing was typed.
pub fn input_waiting(console: Handle, buf: &mut [u8]) -> Result<usize, Error> {
    check(unsafe { syscall(16, console, buf.as_mut_ptr() as u64, buf.len() as u64, 1) }).map(|n| n as usize)
}

/// Reads the kernel's log (its boot messages and what came after), from
/// `offset`; needs the console handle. Returns 0 at the end.
pub fn read_log(console: Handle, buf: &mut [u8], offset: u64) -> Result<usize, Error> {
    check(unsafe { syscall(27, console, buf.as_mut_ptr() as u64, buf.len() as u64, offset) }).map(|n| n as usize)
}

/// What the machine has right now, as text, one device a line:
/// `HW_USB` or `HW_PCI`. Needs the console handle. Copies what fits in
/// `buf`; returns the full length.
pub fn hardware(console: Handle, which: u64, buf: &mut [u8]) -> Result<usize, Error> {
    check(unsafe { syscall(28, console, buf.as_mut_ptr() as u64, buf.len() as u64, which) }).map(|n| n as usize)
}
pub const HW_USB: u64 = 0;

/// Asks Neo DOS to end, as if ENDCLI were typed; the system then shuts
/// down. Needs the key focus handle (the display service has it).
pub fn shut_down(focus: Handle) -> Result<(), Error> {
    check(unsafe { syscall(43, focus, 0, 0, 0) }).map(|_| ())
}

/// As `shut_down`, but the machine starts again afterwards (the Neo
/// menu's Restart, step 138).
pub fn restart(focus: Handle) -> Result<(), Error> {
    check(unsafe { syscall(43, focus, 1, 0, 0) }).map(|_| ())
}

/// As `restart`, but always through the firmware (BIOS/UEFI), never the
/// warm jump that keeps memory: the Neo menu's "Restart (BIOS)" and
/// Neo DOS `RESTART FULL`.
pub fn restart_full(focus: Handle) -> Result<(), Error> {
    check(unsafe { syscall(43, focus, 2, 0, 0) }).map(|_| ())
}

/// How busy the machine is: timer ticks since boot and how many found it
/// idle, ticks a second, usable RAM and free RAM in 4 KiB frames, threads.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Stats {
    pub ticks: u64,
    pub idle_ticks: u64,
    pub hz: u64,
    pub ram_frames: u64,
    pub free_frames: u64,
    pub threads: u64,
}

pub fn stats() -> Result<Stats, Error> {
    let mut v = [0u64; 6];
    check(unsafe { syscall(29, v.as_mut_ptr() as u64, 0, 0, 0) })?;
    Ok(Stats { ticks: v[0], idle_ticks: v[1], hz: v[2], ram_frames: v[3], free_frames: v[4], threads: v[5] })
}
pub const HW_PCI: u64 = 1;
/// The processors: how many run, and the jobs each has done (step 124).
pub const HW_CPU: u64 = 2;
/// The tasks (threads): number, name, state, program or kernel (step 133).
pub const HW_TASKS: u64 = 3;
/// The system's release, build and kernel version, for VER (step 137).
pub const HW_VERSION: u64 = 4;
/// The Grim Reaper report on the last program the system stopped, one
/// `field value` a line: name, reason, at, detail, guru, stopped. Empty
/// when none was stopped. Inspired by: the Grim Reaper (AmigaOS 4.0, 2006).
pub const HW_LAST_STOP: u64 = 5;
/// The CPU profile: FPU/vector and MMU features and fallbacks (step 495).
pub const HW_PROFILE: u64 = 6;
/// The graphics card's memory as the PCI bus shows it, and the screen's
/// share of it (step 442): `id=vvvv:dddd aperture=<bytes> screen=<bytes>
/// mode=<w>x<h>`.
pub const HW_VIDEO: u64 = 7;
/// Sound (step 146): the HD Audio controller, its codecs and the way out.
pub const HW_SOUND: u64 = 8;
/// Sound (step 146): plays Neo's chime and says what happened.
pub const HW_CHIME: u64 = 9;
/// The Ja volim Srbiju sounds (step 595): the frula phrase, a knock on
/// wood, the truba stab.
pub const HW_FRULA: u64 = 10;
pub const HW_KNOCK: u64 = 11;
pub const HW_TRUBA: u64 = 12;
/// BENCH on every processor (step 419): "cores=N one=X all=Y", millions
/// of integer operations a second.
pub const HW_BENCH_CORES: u64 = 13;
/// BENCH STANDARD (step 423): sysbench's cpu test (primes to 10000) on one
/// and on every processor, "cores=N one=X all=Y" in events a second x 100.
pub const HW_BENCH_PRIMES: u64 = 14;
/// Neo RTG's card board (step 333): a `record key=value` line, then words.
pub const HW_GFX: u64 = 15;
/// The modes and fallbacks (step 334).
pub const HW_GFX_MODES: u64 = 16;
/// Sonic Weapon's profiles (step 331): Studio, the best mode; Everyday,
/// 48 kHz and 16 bits.
pub const HW_SOUND_STUDIO: u64 = 17;
pub const HW_SOUND_EVERYDAY: u64 = 18;
/// FSCHECK (step 339): every file on DH0: against its CRC-32.
pub const HW_FSCHECK: u64 = 19;
/// The network (step 625): NET, and NET PING to the gateway.
pub const HW_NET: u64 = 20;
pub const HW_NET_PING: u64 = 21;
/// MOUNT (step 344): disks, partitions, file systems and the volumes.
pub const HW_MOUNT_LIST: u64 = 22;
/// MOUNT <vol> <disk> <partition>; the words go in the buffer, ended by 0.
pub const HW_MOUNT: u64 = 23;
/// DISMOUNT <vol>; the word goes in the buffer, ended by 0.
pub const HW_DISMOUNT: u64 = 24;
/// GFX EDID (step 336, part 2): the monitor's EDID over an Arc card's cable.
pub const HW_GFX_EDID: u64 = 25;
/// IOSTAT (step 303): what every disk did, its speed and path, the NVMe
/// queues and namespaces (step 301), the cache.
pub const HW_IOSTAT: u64 = 26;
/// MEM NUMA (step 300): the NUMA nodes from the ACPI SRAT and SLIT.
pub const HW_NUMA: u64 = 27;
/// SYSCHECK (step 342): BOOT: checked against its SHA-256 list.
pub const HW_SYSCHECK: u64 = 28;
/// The last stop's report for the desk's Grim Reaper window (step 490);
/// the same text as `HW_LAST_STOP`, and the kernel logs that it was shown.
pub const HW_REAPER_WINDOW: u64 = 29;
/// GFX MODE (steps 333 to 336): the mode now (measured on an Intel Arc)
/// and the plan for 1920 x 1080 at the monitor's fastest refresh.
pub const HW_GFX_MODE: u64 = 30;
/// `which` for `hardware`: the Secure Boot chain of trust, link by link
/// (step 657).
pub const HW_SECUREBOOT: u64 = 31;
/// `which` for `hardware`: BREAK, PAUSE or RESUME a task, words in the
/// buffer ("break 7"), steps 206 and 207.
pub const HW_TASK_ACT: u64 = 32;
/// `which` for `hardware`: the processor's temperature, its limit and the
/// last hour (step 208), first line `record temp=<tenths> crit= hour=`.
pub const HW_SENSORS: u64 = 33;
/// The disk map for the Installer and dual boot (steps 230, 231 and 673):
/// `disk`, `part` and `esp` records, one a line; nothing is written.
pub const HW_DISKMAP: u64 = 34;
/// `which` for `hardware`: the Installer's writing part (steps 674 to 681).
/// The buffer holds `do <disk> <first byte> <bytes> <EFI partition>`,
/// `undo <disk>` or `check`, ended by a NUL; after `do` the Windows script
/// may follow, ended by two NULs. The answer: lines of text, or `error ...`.
pub const HW_INSTALL: u64 = 35;
/// `which` for `hardware`: the firmware's boot list (step 682): `uefi
/// secure=<on|off|?> next=<####|->`, then `entry <####> <place> <on|off>
/// <name>\t<file>` lines; `none` when not started by UEFI.
pub const HW_UEFI_LIST: u64 = 36;
/// `which` for `hardware`: BootNext set to the Windows Boot Manager (step
/// 683): `next <####>` or `error ...`. A full restart follows. With
/// `first neo` or `first windows` in the buffer that entry goes first in
/// the boot order instead: `first <####>`.
pub const HW_BOOT_WINDOWS: u64 = 37;
/// `which` for `hardware`: Neo's chime on the left side only, then the
/// right (step 868, `SOUND TEST LEFT` and `SOUND TEST RIGHT`).
pub const HW_SOUND_LEFT: u64 = 38;
pub const HW_SOUND_RIGHT: u64 = 39;
/// `which` for `hardware`: a program's stereo mix (step 797,
/// `neo-3dsound`): 16-bit frames, left then right, 24 kHz, 0.9 s at most;
/// it replaces what was playing and the call returns at once. Any handle
/// of the program will do (a game has its pass handle).
pub const HW_GAME_MIX: u64 = 49;

/// Plays a program's stereo mix (`HW_GAME_MIX`): `frames` interleaved
/// left, right. The answer (text) is written over them afterwards.
pub fn play_mix(any: Handle, frames: &mut [i16]) -> Result<usize, Error> {
    check(unsafe { syscall(28, any, frames.as_mut_ptr() as u64, (frames.len() * 2) as u64, HW_GAME_MIX) })
        .map(|n| n as usize)
}

/// `which` for `hardware`: the music queue (step 1530). Four words of 32
/// bits: what (0 frames follow, 1 stop and forget, 2 only ask), the rate,
/// the bits (bit 8: exact, nothing mixed in), how many frames; then the
/// frames, left and right, 32 bits each. The answer in the same place:
/// 0 no card or 1 with the card's bits from bit 8, the card's rate, the
/// milliseconds that wait, the frames taken.
pub const HW_MUSIC: u64 = 60;
/// A webcam's pictures (step 738): `list`, `start <n>`, `take`, `read <byte>`,
/// `stop`, as words in the buffer.
pub const HW_CAMERA: u64 = 61;
/// Bluetooth (step 627): `l` the service's state, `q <words>` words for it;
/// the service itself sends and reads packets (see `usbblue.rs`).
pub const HW_BLUETOOTH: u64 = 62;
/// GFX FLIP (step 1260): a try of picture flips on an Intel Arc card, as
/// records (`fortress/src/xe.rs`).
pub const HW_GFX_FLIP: u64 = 63;

/// `which` for `hardware`: a moment (step 1468, `neo-sound.library`): 16-bit
/// mono samples at 24 kHz, one second at most, mixed into whatever plays
/// and never louder than it; the call returns at once. Any handle of the
/// program will do. While a game has the sound the moment is left out.
pub const HW_MOMENT: u64 = 53;

/// Plays a moment (`HW_MOMENT`) over the music; the answer (text) is
/// written over the samples afterwards.
pub fn play_moment(any: Handle, samples: &mut [i16]) -> Result<usize, Error> {
    check(unsafe { syscall(28, any, samples.as_mut_ptr() as u64, (samples.len() * 2) as u64, HW_MOMENT) })
        .map(|n| n as usize)
}

/// `which` for `hardware`: the quiet bed of sound (step 1471): `rain 30`
/// (a bed of `neo_sound::bed` and its volume), `off`, or nothing to ask;
/// the answer is one line, `Ambient: rain 30 % (<where it plays>).`
pub const HW_AMBIENT: u64 = 54;

/// `which` for `hardware`: one TCP connection (step 1346). The buffer's
/// first byte says what: `O` open (`host port`), `S` send (two bytes of
/// length, the data), `R` read (the answer: a byte, 1 more may come, 2 the
/// end, 3 no connection, then the data), `C` close.
pub const HW_TCP: u64 = 55;
/// Sound coming in (step 889). The word in the buffer, ended by 0: `list`
/// (a line for each input), `start <n>` (`ok <rate>` or `error …`), `read`
/// (the samples that came, 16-bit stereo, as bytes; 0 when none), `lost`
/// (how many frames nobody read in time), `stop`. A recording that is not
/// read for three seconds stops by itself.
pub const HW_SOUND_IN: u64 = 56;

/// The screen grab and recorder (call 47, steps 520 to 522); only the
/// console's program may use it. `GRAB_PICTURE` takes one picture (`plan`
/// 1: on the disk), `GRAB_RECORD` starts a take (`plan` = fps | seconds << 8
/// | disk << 24), `GRAB_STOP` ends it, `GRAB_STATUS` tells: frames | take
/// << 32 | fps << 40 | why it ended << 48 (1 volume full, 2 no screen) |
/// running << 63.
pub fn grab(console: Handle, op: u64, plan: u64) -> Result<u64, Error> {
    check(unsafe { syscall(47, console, op, plan, 0) })
}
pub const GRAB_PICTURE: u64 = 0;
/// The desk's menu (its key focus handle): as Win+Shift+P (`plan` 0) or
/// Win+Shift+R (`plan` 1), after the menu has closed.
pub const GRAB_FROM_MENU: u64 = 7;
pub const GRAB_RECORD: u64 = 1;
pub const GRAB_STOP: u64 = 2;
pub const GRAB_STATUS: u64 = 3;
/// Milliseconds from the take's first picture to its last.
pub const GRAB_ELAPSED: u64 = 4;

/// Gives a program an AmigaOS-style version string, `$VER: name 0.6
/// (29.11.2026)`, that `VER <program>` in Neo DOS finds inside the file.
/// Call `neo_rt::keep_version!()` once in `neo_main` so the linker keeps it.
#[macro_export]
macro_rules! version {
    ($text:literal) => {
        #[used]
        static NEO_VERSION: &str = concat!("$VER: ", $text, "\0");
    };
}

/// Keeps the string from `version!` in the program (see there).
#[macro_export]
macro_rules! keep_version {
    () => {
        let _ = core::hint::black_box(NEO_VERSION.len());
    };
}

/// Waits until the interrupt line behind `irq` fires; returns how many
/// times it fired since the last wait. Fails when the kernel takes the
/// line back.
pub fn irq_wait(irq: Handle) -> Result<u64, Error> {
    check(unsafe { syscall(17, irq, 0, 0, 0) })
}

/// Waits until either of two interrupts has fired (a driver for a device
/// with two lines, like the PC's keyboard controller).
pub fn irq_wait_either(irq: Handle, other: Handle) -> Result<u64, Error> {
    check(unsafe { syscall(17, irq, other + 1, 0, 0) })
}

/// Moves the pointer by `dx`, `dy` screen pixels (y grows downwards) with
/// `buttons` down (bit 0 left, 1 right, 2 middle); needs a pointer handle.
pub fn pointer_move(pointer: Handle, dx: i64, dy: i64, buttons: u64) -> Result<(), Error> {
    check(unsafe { syscall(20, pointer, dx as u64, dy as u64, buttons) }).map(|_| ())
}

/// Makes `pages` pages of zeroed memory to share with another program;
/// map it with `map_device` and pass it with `send_handle`.
pub fn share(pages: u64) -> Result<Handle, Error> {
    check(unsafe { syscall(21, pages, 0, 0, 0) })
}

/// Sends a message that carries a copy of `handle`; the receiver finds it
/// in `Message::handle`.
pub fn send_handle(port: Handle, tag: u64, a0: u64, handle: Handle) -> Result<(), Error> {
    check(unsafe { syscall(22, port, tag, a0, handle) }).map(|_| ())
}

/// Makes a new message port with room for `capacity` messages (1-64);
/// the handle has both rights. Pass it with `send_handle` to let another
/// program send to it.
pub fn new_port(capacity: u64) -> Result<Handle, Error> {
    check(unsafe { syscall(23, capacity, 0, 0, 0) })
}

/// Like `send`, but never waits: returns false if the port was full and
/// the message was dropped.
pub fn try_send(h: Handle, tag: u64, a0: u64, a1: u64) -> Result<bool, Error> {
    check(unsafe { syscall(24, h, tag, a0, a1) }).map(|r| r == 0)
}

/// The display service's protocol. `WINDOW_OPEN` carries the window's
/// pixels as shared memory (width x height 32-bit pixels, 0xRRGGBB), with
/// `a0` = width << 16 | height and the title's first 8 bytes packed in a
/// second message `WINDOW_TITLE` before it. `WINDOW_DRAWN` asks for the
/// window to be shown again after the program drew into it. A program has
/// one window (and one card, `WINDOW_SECOND`); the display knows it by the
/// sender.
pub const WINDOW_TITLE: u64 = 4;
pub const WINDOW_OPEN: u64 = 5;
pub const WINDOW_DRAWN: u64 = 6;
/// Before `WINDOW_OPEN`: the handle that comes with it is a port where the
/// window's events go (the service may only send to it).
pub const WINDOW_EVENTS: u64 = 7;
/// The program closes its window.
pub const WINDOW_CLOSE: u64 = 8;
/// Added to the five window tags above: the message is about the program's
/// second window (step 1434: a lesson's card beside the program). A
/// program has one window and at most one such card.
pub const WINDOW_SECOND: u64 = 1 << 32;
/// An event for a window: a click in it. `a0` is x << 16 | y inside the
/// window's pixels, `a1` the buttons just pressed (bit 0 left, 1 right).
pub const EVENT_CLICK: u64 = 16;
/// An event for a window: the display service is stopping; the program
/// should end.
pub const EVENT_QUIT: u64 = 17;
/// An event for a window: a key typed while it has the focus; `a0` is the
/// byte.
pub const EVENT_KEY: u64 = 18;
/// The wheel turned over the window: `a0` is the steps as an i64
/// (positive: scroll up). `a1` from bit 8: the modifier keys held, only
/// with Ctrl (step 1601).
pub const EVENT_WHEEL: u64 = 20;
/// `a1` of `EVENT_WHEEL` when `a0` is lines, not wheel steps: the desk's
/// smooth scrolling (E20) sends a line or a few a frame.
pub const WHEEL_IN_LINES: u64 = 1;
/// The window's inside got a new size (step 139): a0 is width << 16 |
/// height. A program that can draw at any size draws again at it.
pub const EVENT_RESIZE: u64 = 19;

/// An event for a window: the left button was let go after a press inside
/// it (617, drags): `a0` is x << 16 | y, each with 0x4000 added, so a point
/// left of or above the window stays readable.
pub const EVENT_RELEASE: u64 = 21;
/// An event for a window that asked with `WINDOW_PICK` (619, K39): `a0` is
/// the colour under the pointer, 0xRRGGBB, at the next click anywhere.
pub const EVENT_COLOUR: u64 = 22;
/// Display service to a window's program, first after `WINDOW_OPEN` and
/// when it changes (step 1500): a0 the contrast, 0 as drawn, 1 black on
/// white, 2 white on black; a1 (step 1507) the colours for the eye in the
/// low byte (0 when the whole screen is filtered) and 0x100 the readable
/// font.
pub const EVENT_LOOK: u64 = 23;
/// Events for a window that holds the mouse and the keys (`WINDOW_HOLD`,
/// step 1632): `a0` = dx | dy << 32 (as i32), `a1` the buttons held (bit 0
/// left, 1 right, 2 middle), or `HOLD_ENDED` when the hold is over.
pub const EVENT_MOUSE: u64 = 24;
/// The same: a key's code (neo-keys) in `a0`, `a1` 1 down, 0 up.
pub const EVENT_HELD: u64 = 25;
/// From the kernel (round 101): the desk ended and was started again; the
/// window library opens the window anew, with the same picture.
pub const EVENT_DESK: u64 = 26;
pub const HOLD_ENDED: u64 = 1 << 32;
/// The pointer moved with no button held, for a window that asked with
/// `WINDOW_MOVES`: `a0` as in `EVENT_RELEASE`; outside the window once, as
/// -1, -1 (step 1681).
pub const EVENT_MOVE: u64 = 27;
/// To the display: the sender's window wants `EVENT_MOVE` (`a0` 1) or not
/// any more (0). One window at a time, the last that asked.
pub const WINDOW_MOVES: u64 = 60;
/// To the display: the sender's window, if it is in focus, holds the mouse
/// and the keys (`a0` 1) or lets them go (0). The desk's own keys (Win and
/// its shortcuts) and a new focus end it too.
pub const WINDOW_HOLD: u64 = 57;
/// To the display: the sender's window takes the whole screen (`a0` 1), at
/// its real size and with the title's row only, or is as it was (0). It
/// hears the new size as `EVENT_RESIZE` (step 1665).
pub const WINDOW_FULL: u64 = 59;
/// To the display: the next click anywhere gives its colour to the
/// window of the sender instead of clicking.
pub const WINDOW_PICK: u64 = 56;

/// Sends what the keyboards type to `port` (a window's event port), or back
/// to the console with `None`. Needs the key focus handle the display
/// service gets.
pub fn focus_keys(focus: Handle, port: Option<Handle>) -> Result<(), Error> {
    check(unsafe { syscall(25, focus, port.unwrap_or(NO_HANDLE), 0, 0) }).map(|_| ())
}

/// The window in focus holds the mouse and the keys, or lets them go
/// (step 1632; the display service's call).
pub fn hold_keys(focus: Handle, port: Handle, on: bool) -> Result<(), Error> {
    check(unsafe { syscall(25, focus, port, if on { 1 } else { 2 }, 0) }).map(|_| ())
}
/// Holds them, and puts the pointer at a place (in the screen's pixels),
/// where it shows again after the hold.
pub fn hold_keys_at(focus: Handle, port: Handle, x: u16, y: u16) -> Result<(), Error> {
    check(unsafe { syscall(25, focus, port, 1 | (x as u64) << 16 | (y as u64) << 32, 0) }).map(|_| ())
}

/// The keyboard layout (0 US, 1 Serbian Latin, 2 Serbian Cyrillic), shared
/// by the keyboard drivers and the Bar. `op` is 0 or 1 to set it,
/// `LAYOUT_CYRILLIC` to set 2, `LAYOUT_SWITCH` to go to the next one,
/// `LAYOUT_ASK` to only read it; returns the layout after. Needs a typing or
/// a key focus handle. `layout_set(n)` is the op that sets layout `n`.
pub fn keyboard_layout(h: Handle, op: u64) -> Result<u64, Error> {
    check(unsafe { syscall(26, h, op, 0, 0) })
}
pub const LAYOUT_SWITCH: u64 = 2;
pub const LAYOUT_ASK: u64 = 3;
/// Sticky keys (step 152): off, on, and the layout with sticky keys in
/// bit 8 (for keyboard drivers).
pub const STICKY_OFF: u64 = 5;
pub const STICKY_ON: u64 = 6;
pub const LAYOUT_ASK_STICKY: u64 = 7;
pub const LAYOUT_CYRILLIC: u64 = 4;
/// Steps 1505 and 1506: one setting of the keys or the mouse (Neo DOS's
/// console handle). Times in milliseconds.
pub fn key_set(h: Handle, what: u64, value: u64) -> Result<(), Error> {
    check(unsafe { syscall(26, h, what << 32 | value & 0xFFFF_FFFF, 0, 0) }).map(|_| ())
}
pub const KEYS_SLOW: u64 = 1;
pub const KEYS_BOUNCE: u64 = 2;
pub const KEYS_MOUSE: u64 = 3;
pub const KEYS_DELAY: u64 = 4;
pub const KEYS_RATE: u64 = 5;
pub const MOUSE_SPEED: u64 = 6;
pub const MOUSE_ACCEL: u64 = 7;
pub const MOUSE_LEFT: u64 = 8;
pub const MOUSE_LINES: u64 = 9;
/// 0 none, 1 Shift, 2 Ctrl, 4 Alt.
pub const MOUSE_SLOW_KEY: u64 = 10;
pub const MOUSE_NATURAL: u64 = 11;
pub fn layout_set(n: u64) -> u64 {
    if n == 2 {
        LAYOUT_CYRILLIC
    } else {
        n & 1
    }
}
/// The display service hears about a new layout with this tag; a0 is it,
/// a1 is 1 when the user switched it (Alt+Shift, the Bar's switch).
pub const LAYOUT_CHANGED: u64 = 9;

/// Asks the display service for one of Dijana's tips after an error, as
/// the specification (8c) says: she speaks up by herself only at first
/// start, after an error and when called. `a0` is one of the `TIP_` kinds.
pub const DIJANA_TIP: u64 = 10;
/// A Win key combination for the desk (step 130), from the kernel to the
/// display service: `a0` is the key (Tab, h, w, f, m or n, as typed with
/// the Win key held). It never reaches the window in focus.
pub const DESK_KEY: u64 = 11;
/// The tag of a new look for the display service (step 149): a0 is 0 for
/// Neo Silver, 1 for the ICE Look.
pub const LOOK: u64 = 12;

/// Tells the display service which look to draw, if it runs; never waits.
pub fn set_look(look: u64) {
    if let Ok(display) = find_port("display") {
        let _ = try_send(display, LOOK, look, 0);
        let _ = close(display);
    }
}

/// The tag of the desk's language (step 372): a0 is 0 for Serbian and
/// English side by side, 1 English, 2 Serbian Latin, 3 Serbian Cyrillic.
pub const LANGUAGE: u64 = 15;

/// Tells the display service which language to draw, if it runs; never
/// waits.
pub fn set_language(lang: u64) {
    if let Ok(display) = find_port("display") {
        let _ = try_send(display, LANGUAGE, lang, 0);
        let _ = close(display);
    }
}

/// The tag that turns the desk's menu bar at the top on (a0 1) or off
/// (a0 0), step 614: Neo DOS sends it for `SETENV menubar on|off`.
pub const MENUBAR: u64 = 21;

/// The tag for a setting of the look Ја волим Србију (steps 592 and 593):
/// a0 0 the feast (a1 0 piglet, 1 lamb, 2 gibanica and proja), a0 1 Čika
/// Bre (a1 1 shown, 0 hidden).
pub const SRBIJA_OPTION: u64 = 22;

/// Sends a setting of the look Ја волим Србију to the desk; never waits.
pub fn set_srbija_option(which: u64, value: u64) {
    if let Ok(display) = find_port("display") {
        let _ = try_send(display, SRBIJA_OPTION, which, value);
        let _ = close(display);
    }
}

/// The tag of the effects profile (step 426): a0 the profile (0 Off, 1
/// Calm, 2 Full, 3 Custom) with *reduced motion* in bit 8, a1 the Custom
/// extras (1 click ripple, 2 copper title bars, 4 Boing idle, 8 Dijana
/// reacts).
pub const EFFECTS: u64 = 24;

/// Sends the effects profile to the desk; never waits.
pub fn set_effects(profile: u64, extras: u64) {
    if let Ok(display) = find_port("display") {
        let _ = try_send(display, EFFECTS, profile, extras);
        let _ = close(display);
    }
}

/// Tells the display service to show the menu bar or not; never waits.
pub fn set_menubar(on: bool) {
    if let Ok(display) = find_port("display") {
        let _ = try_send(display, MENUBAR, on as u64, 0);
        let _ = close(display);
    }
}

/// The tag that starts the first-steps tour (step 142) on the desk: the
/// Welcome window comes to the front with its first page.
pub const TOUR: u64 = 14;
/// TOUR's a1, bit 0: *Do not show again* is saved in ENVARC:tour.
pub const TOUR_HIDDEN: u64 = 1;
/// TOUR's a1, bit 1: only the saved state for the box; the tour is not
/// opened.
pub const TOUR_STATE_ONLY: u64 = 2;
/// TOUR's a1, bit 2: the Welcome window does not open at the start
/// (`TOUR WELCOME OFF`, ENVARC:welcome; the owner's S-178 test).
pub const TOUR_WELCOME_HIDDEN: u64 = 4;

/// BENCH's results for the *Neo SysInfo* window (step 422): a0 the
/// processors, a1 four marks (times 1000, 16 bits each) against the
/// references QEMU, Pi 5, Zen 2, Intel.
pub const SYSINFO: u64 = 23;

/// DH0:'s use for the Meter (step 443): a0 MiB in use, a1 MiB in all.
pub const DISK_USE: u64 = 25;

/// Tells the desk's Meter how full DH0: is; never waits.
pub fn show_disk_use(used_mib: u64, all_mib: u64) -> bool {
    match find_port("display") {
        Ok(display) => {
            let sent = try_send(display, DISK_USE, used_mib, all_mib).is_ok();
            let _ = close(display);
            sent
        }
        Err(_) => false,
    }
}

/// The Grim Reaper window on the desk (step 490): a program Neo DOS ran
/// was stopped; the desk reads the report itself. a0: 1 for the Classic
/// style (step 494).
pub const GRIM_REAPER: u64 = 26;

/// Opens the Grim Reaper window on the desk; never waits. False with no desk.
pub fn show_reaper(classic: bool) -> bool {
    match find_port("display") {
        Ok(display) => {
            let sent = try_send(display, GRIM_REAPER, classic as u64, 0).is_ok();
            let _ = close(display);
            sent
        }
        Err(_) => false,
    }
}

/// Shows *Neo SysInfo* on the desk with BENCH's marks; never waits.
pub fn show_sysinfo(cores: u64, marks: [u64; 4]) -> bool {
    let packed = marks.iter().enumerate().fold(0u64, |p, (i, m)| p | (*m).min(0xFFFF) << (16 * i));
    match find_port("display") {
        Ok(display) => {
            let sent = try_send(display, SYSINFO, cores, packed).is_ok();
            let _ = close(display);
            sent
        }
        Err(_) => false,
    }
}

/// Starts the first-steps tour on the desk, if the display service runs;
/// never waits. Returns whether the desk got it.
pub fn start_tour() -> bool {
    match find_port("display") {
        Ok(display) => {
            let sent = try_send(display, TOUR, 0, 0).is_ok();
            let _ = close(display);
            sent
        }
        Err(_) => false,
    }
}
pub const TIP_UNKNOWN_COMMAND: u64 = 1;
pub const TIP_NO_FILE: u64 = 2;
pub const TIP_PROGRAM_STOPPED: u64 = 3;
pub const TIP_PROGRAM_FAILED: u64 = 4;
/// The desk was started again (step 1638).
pub const TIP_DESK_BACK: u64 = 5;
/// `a0` of the display service's QUIT when the system is shutting down:
/// Dijana says good night and curls up before the desk goes.
pub const QUIT_GOOD_NIGHT: u64 = 1;

/// Sends one of Dijana's tips to the display service, if there is one and
/// the program may look ports up; never waits.
pub fn dijana_tip(kind: u64) {
    if let Ok(display) = find_port("display") {
        let _ = try_send(display, DIJANA_TIP, kind, 0);
        let _ = close(display);
    }
}

/// The tag of the pointer messages the display service gets: `a0` is x,
/// `a1` is y plus the buttons times 65536.
pub const POINTER_MOVED: u64 = 3;
/// The mouse wheel turned: `a0` is the steps as an i64 (positive: away
/// from the user, scroll up). The display service passes it on to the
/// window under the pointer as `EVENT_WHEEL`.
pub const POINTER_WHEEL: u64 = 13;

/// Adds one byte straight to what the console reads, even while a window
/// has the keyboard focus (a terminal passing on what is typed in it).
pub fn type_to_console(typing: Handle, b: u8) -> Result<(), Error> {
    check(unsafe { syscall(18, typing, b as u64, 1, 0) }).map(|_| ())
}

/// Adds one byte to what the console reads (needs a typing handle); while
/// a window has the keyboard focus, it goes to that window instead.
pub fn type_byte(typing: Handle, b: u8) -> Result<(), Error> {
    type_key(typing, b, 0)
}

/// Types a byte with the modifier keys held (`neo_keys::SHIFT | CTRL |
/// ALT | NEO`); the window in focus gets them with the byte.
pub fn type_key(typing: Handle, b: u8, modifiers: u64) -> Result<(), Error> {
    check(unsafe { syscall(18, typing, b as u64 | (modifiers & 0xF) << 8, 0, 0) }).map(|_| ())
}

/// Tells the kernel a key went down or up (key codes as in neo-keys), so
/// the reset keys (Shift+Alt+Alt, Ctrl+Alt+Del, Shift+Shift+Esc) work on
/// a PS/2 keyboard as they do on USB.
/// Returns true when the kernel also types it (step 1505: slow keys, mouse
/// keys and the like are on), so the driver must not.
pub fn key_event(typing: Handle, code: u16, down: bool) -> Result<bool, Error> {
    check(unsafe { syscall(18, typing, code as u64 | (down as u64) << 16, 2, 0) }).map(|n| n == 1)
}

/// The console service's protocol: tag `CONSOLE_TEXT | len << 8` carries up
/// to 16 bytes of text packed little-endian in a0/a1; `CONSOLE_QUIT` stops it.
pub const CONSOLE_TEXT: u64 = 1;
pub const CONSOLE_QUIT: u64 = 2;

/// Sends text to the console service through a send handle.
pub fn console_write(h: Handle, s: &str) -> Result<(), Error> {
    for chunk in s.as_bytes().chunks(16) {
        let mut buf = [0u8; 16];
        buf[..chunk.len()].copy_from_slice(chunk);
        let a0 = u64::from_le_bytes(buf[..8].try_into().unwrap());
        let a1 = u64::from_le_bytes(buf[8..].try_into().unwrap());
        send(h, CONSOLE_TEXT | (chunk.len() as u64) << 8, a0, a1)?;
    }
    Ok(())
}

/// A `fmt::Write` that goes to the console service.
pub struct ConsoleClient(pub Handle);

impl fmt::Write for ConsoleClient {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if s.is_empty() {
            return Ok(());
        }
        console_write(self.0, s).map_err(|_| fmt::Error)
    }
}

pub struct Console;

/// Where `print!` also copies its text while a capture runs (Neo DOS
/// `TEE`, step 776): the buffer, its size and how much is used.
static mut CAPTURE: (*mut u8, usize, usize) = (core::ptr::null_mut(), 0, 0);

/// Starts copying everything printed into `buf` (what does not fit is
/// left out). One capture at a time.
pub fn capture_start(buf: &mut [u8]) {
    unsafe { CAPTURE = (buf.as_mut_ptr(), buf.len(), 0) };
}

/// Ends the capture; returns how many bytes were copied.
pub fn capture_end() -> usize {
    unsafe { QUIET = false };
    unsafe { core::mem::replace(&mut *core::ptr::addr_of_mut!(CAPTURE), (core::ptr::null_mut(), 0, 0)).2 }
}

/// While a quiet capture runs, `print!` writes only into the buffer, not
/// on the screen (Neo DOS `>`, `>>`, `NIL:` and `|`, step 274).
static mut QUIET: bool = false;

/// Like `capture_start`, but nothing reaches the screen until
/// `capture_end`.
pub fn capture_quiet(buf: &mut [u8]) {
    capture_start(buf);
    unsafe { QUIET = true };
}

impl fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        // The kernel refuses an empty text, and one refused piece ends the
        // whole line: "{}." with an empty argument lost its full stop.
        if s.is_empty() {
            return Ok(());
        }
        // Safe: programs print from one thread; the buffer outlives the
        // capture (capture_end is called before it goes).
        unsafe {
            let c = &mut *core::ptr::addr_of_mut!(CAPTURE);
            if !c.0.is_null() {
                let n = s.len().min(c.1 - c.2);
                core::ptr::copy_nonoverlapping(s.as_ptr(), c.0.add(c.2), n);
                c.2 += n;
            }
            if QUIET {
                return Ok(());
            }
        }
        print(s).map(|_| ()).map_err(|_| fmt::Error)
    }
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    let _ = fmt::Write::write_fmt(&mut Console, args);
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::_print(format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => {{ $crate::_print(format_args!($($arg)*)); $crate::print!("\n"); }};
}

// The kernel starts a program with the stack pointer at the top of its
// stack; align it the way the ABI expects before calling Rust.
#[cfg(all(target_arch = "x86_64", not(feature = "genode")))]
global_asm!(
    ".pushsection .text._start, \"ax\"",
    ".global _start",
    "_start:",
    "    and rsp, -16",
    "    xor ebp, ebp",
    "    call {start}",
    "    ud2",
    ".popsection",
    start = sym rust_start,
);

#[cfg(all(target_arch = "aarch64", not(feature = "genode")))]
global_asm!(
    ".pushsection .text._start, \"ax\"",
    ".global _start",
    "_start:",
    "    mov x9, sp",
    "    and sp, x9, #-16",
    "    mov x29, #0",
    "    mov x30, #0",
    "    bl {start}",
    "    brk #1",
    ".popsection",
    start = sym rust_start,
);

/// A colour of the theme file (step 224) for the desk: a0 the key's
/// number (`neo_gfx::theme::COLOUR_KEYS`), a1 0xRRGGBB.
pub const THEME_COLOUR: u64 = 27;
/// Puts the theme the colours came in for into use, live (step 224): a0
/// the border width, a1 1 for the bevel.
pub const THEME_APPLY: u64 = 28;
/// A piece of a notification's text (step 227): a0 and a1 hold 16 bytes
/// (little-endian, 0 after the end).
pub const NOTIFY_TEXT: u64 = 29;
/// Shows the notification whose text came in NOTIFY_TEXT pieces (step
/// 227): a0 the kind (0 information, 1 done, 2 warning), a1 0. With a0
/// `NOTIFY_LIST` the desk shows the list of the last ones instead.
pub const NOTIFY_SHOW: u64 = 30;
pub const NOTIFY_LIST: u64 = 99;
/// Opens *Help for the whole system* on the desk (step 366): a0 the
/// topic's number + 1, or 0 for the list.
pub const HELP_TOPICS: u64 = 31;
/// The tag of the first-start tutorial's *Coming from* choice (step 367):
/// a0 0 none, 1 Windows, 2 Mac, 3 Amiga, 4 Linux.
pub const COMING_FROM: u64 = 32;
/// Opens the Caretaker on the desk (steps 207 to 209): a0 1 the tasks,
/// 2 the temperature.
pub const CARETAKER: u64 = 33;
/// Iconifies a program window (step 228): a0 0 the newest program window
/// that is not Neo DOS's, 1 brings every icon back.
pub const ICONIFY: u64 = 34;
/// Accessibility for the desk (steps 151 and 153): a0 the pointer size
/// (1, 2 or 3 times), a1 bit 0 the focus ring around the window in focus.
pub const ACCESS: u64 = 35;
/// The goodbye screens on shutting down (step 875): a0 0 off, 1 on, 2
/// show "Dijana is sad to see you go" for two seconds now, 3 show "Good
/// night" (GOODBYE TEST).
pub const GOODBYE: u64 = 36;
/// The time zone for the Bar's clock (the S-172 test: the Bar showed UTC
/// while DATE knew the zone): a0 the seconds to add to UTC, as an i64.
pub const CLOCK_OFFSET: u64 = 37;
/// The Quick panel by the clock (step 991): a0 0 toggles it, 1 opens, 2
/// closes.
pub const QUICK_PANEL: u64 = 38;
/// The three pages of the desk (step 993): a0 how many pages (1 or 3), a1
/// the page shown (0 Work, 1 Favourites, 2 Play).
pub const DESK_PAGES: u64 = 39;
/// The Clock tile's face (step 996): a0 0 digital, 1 analogue.
pub const CLOCK_FACE: u64 = 40;
/// Effects of the looks (round 8, 23 December 2026): a0 1 the Spectrum's
/// loading stripes and attribute clash for three seconds (`CLASH`, step
/// 308), 2 the ICE stipple on the desk, a1 1 on or 0 off (step 267); 12
/// Bright Pane's dark panels, a1 1 on or 0 off (step 1358). The mini
/// player (step 1347): 22 what plays (`mini_state`, 0 closed), 23 the
/// name, seven bytes a piece with the piece's number on top, 24 a1 1 on
/// or 0 off.
pub const LOOK_FX: u64 = 41;

/// `LOOK_FX` 22: open, playing, and eight bars of 0 to 15.
pub fn mini_state(playing: bool, bars: &[u8; 8]) -> u64 {
    let mut v = 1 | (playing as u64) << 1;
    for (k, b) in bars.iter().enumerate() {
        v |= ((*b).min(15) as u64) << (8 + 4 * k);
    }
    v
}
/// One row of your own pointer (step 371): a0 the row (0 to 18), a1 two
/// bits a cell for its 12 cells (0 clear, 1 the edge, 2 the body); a0 99
/// brings the drawn arrow back, a0 98 puts your own pointer on.
pub const POINTER_ROW: u64 = 42;
/// The pointer follows the look (step 370): a0 1 on, 0 always white with
/// a black edge.
pub const POINTER_THEME: u64 = 43;
/// More accessibility for the desk (steps 155 to 158): a0 1 the scale in
/// percent (a1: 100 to 300), 2 the reader line on (a1 1) or off, 3 the
/// text size of window titles and the reader line (a1: 1 to 3), 4 the
/// high-contrast look white on black (a1 1) or black on white (0), 5 the
/// pointer (a1 0 as the look has it, 1 black with a white edge, 2 white
/// with a black one), 6 colours inverted in the zoom lens (a1 1), 7 the
/// colours for the eye (step 1507; a1 0 off, 1 protan, 2 deutan, 3 tritan,
/// 4 grey, and 0x100 for pictures too), 8 the readable font (a1 1), 9 the
/// on-screen keyboard (step 1508; a1 1 on, 2 at the top, from bit 8 the
/// dwell in ms).
pub const ACCESS_MORE: u64 = 44;
/// The Time Traveller's picture runs across the desk (step 365): a0 1 the
/// car drives forward (a backup), 2 the machine travels back (a restore).
pub const TIMETRIP_SHOW: u64 = 45;
/// Help: *This page did not help* was pressed (step 369); the desk only
/// says thanks, Neo DOS keeps the note. a0 the topic.
pub const HELP_NOT_HELPED: u64 = 46;
/// The resident on the Bar (steps 620 to 624): a0 0 Dijana, 1 the
/// Mangalica piglet, 2 the Cat, 3 the Chimpanzee, 4 none (the logo
/// follows: the NB monogram).
pub const RESIDENT: u64 = 47;
/// The look's animated corner (steps 600 to 608): a0 0 off, 1 on, 2 the
/// scene a1 (0 the look's own, 1 Yugonostalgia, 2 the spit and the Kolo,
/// 3 Roots, 4 Brass Works, 5 Retrofuture, 6 the Platinum Ball, 7 QL, 8
/// the other looks).
pub const ANIM: u64 = 48;
/// Round 11 on the desk: a0 1 the screen saver (a1 0 off, 1 Stars, 2
/// Boing, 3 Clock), 2 its wait in seconds, 3 show it now, 4 the light strip
/// on the Bar (a1 1 on), 5 trust colours on the title bars (a1 1 on), 6
/// Concert mode (a1 1 on), 7 a pulse of the light strip.
pub const DESK_MORE: u64 = 49;
/// The menus and the Prefs window (steps 1375 to 1377, 789): a0 0 opens
/// the Prefs window (a1 0 its icons, 1 + k hub k, 9 Menus); a0 1 groups
/// flat (a1 1), 2 expert items, 3 command names, 4 shortcuts, 5 submenus
/// on hover, 6 favourites on top (a1 0 to 5), 7 the hidden groups (a1 a
/// mask, bit k = group k).
pub const MENU_PREFS: u64 = 50;
/// Neo awards (step 1379): a0 0 the switch (a1 0 off, 1 quiet, 2 full);
/// 1 the card of built-in award a1 (`neo_trophy::DAY_ONE[a1]`); 2 Dijana
/// says that award's line.
pub const TROPHY: u64 = 51;
/// The desk is told the game sound (step 797, `GAMESOUND`): a0 0 off, 1
/// speakers, 2 headphones; a1 the volume, 0 to 100. Prefs shows them.
pub const GAMESOUND: u64 = 52;
/// Eye effects the processor draws (round 44, EYE-CANDY 9b): a0 1 the
/// night light (a1 0 off, 1 to 3 warmer), 2 the magnifier (a1 0 off, 15
/// to 80 tenths; plus 0x100 the whole screen), 3 the Neo DOS window as a Galaksija CRT (a1 1 on, 0 off).
pub const EYE_FX: u64 = 53;
/// Snap and layouts (step 1420, `WINDOW SNAP`): a0 1 the left half, 2 the
/// right half, 3 the whole desk, 4 back to where it was, 5 to 8 the
/// quarters (top left, top right, bottom left, bottom right) for the
/// window in front; 10 two side by side, 11 three columns, 12 one large
/// and two small, 13 four quarters for the windows in front.
/// 20 opens the view of all windows (step 1421), 21 closes it.
pub const SNAP: u64 = 54;
/// The thin status strip along the top of the desk (step 1424, `LIGHTS`):
/// a0 0 off, 1 cyan (working), 2 green (done), 3 amber (waiting for you).
/// A click on it types `lights` into Neo DOS, which says why.
pub const STATUS_LIGHT: u64 = 55;

/// A picture for the desk (step 1563, `DESKPIC`): the handle shares its
/// pixels, 0xRRGGBB, a0 `w << 16 | h`, plus 1 << 32 to show it whole.
/// Without a handle the look's own background comes back.
pub const DESK_PICTURE: u64 = 58;

/// Sends `tag` with `a0` and `a1` to the desk, waiting for room; false
/// with no desk.
pub fn tell_desk(tag: u64, a0: u64, a1: u64) -> bool {
    match find_port("display") {
        Ok(display) => {
            let sent = send(display, tag, a0, a1).is_ok();
            let _ = close(display);
            sent
        }
        Err(_) => false,
    }
}

/// Puts a notification on the desk (step 227): up to 96 bytes of text and
/// its kind. False with no desk.
pub fn notify(text: &str, kind: u64) -> bool {
    let Ok(display) = find_port("display") else { return false };
    let mut b = text.as_bytes();
    let mut cut = b.len().min(96);
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    b = &b[..cut];
    let mut ok = true;
    for piece in b.chunks(16) {
        let mut w = [0u8; 16];
        w[..piece.len()].copy_from_slice(piece);
        let a0 = u64::from_le_bytes(w[..8].try_into().unwrap_or([0; 8]));
        let a1 = u64::from_le_bytes(w[8..].try_into().unwrap_or([0; 8]));
        ok &= send(display, NOTIFY_TEXT, a0, a1).is_ok();
    }
    ok &= send(display, NOTIFY_SHOW, kind, 0).is_ok();
    let _ = close(display);
    ok
}

/// Help for the whole system (step 366): every topic has four ways in,
/// the same in Neo DOS (`HELP <topic>`) and on the desk (Help › Help for
/// the whole system). Inspired by: AmigaGuide (1992), Mac OS Balloon Help
/// and Apple Guide (1991, 1995), Windows' "Do it for me" (1995).
pub mod help {
    /// A topic: its key word, its name, what to read (Learn it), the
    /// command that does it (Do it), the page of the tour that shows it
    /// (Watch it, 0 for none), and where to find it (Open it).
    pub struct Topic {
        pub key: &'static str,
        pub name: (&'static str, &'static str),
        pub learn: (&'static str, &'static str),
        pub do_it: &'static str,
        pub watch: u64,
        pub open: (&'static str, &'static str),
    }

    pub const TOPICS: [Topic; 10] = [
        Topic {
            key: "windows",
            name: ("Prozori", "Windows"),
            learn: (
                "Prozor se pomera za naslov, a veličina menja za ivicu. Dupli klik na naslov: ceo ekran.",
                "Drag a window by its title; its edge changes the size. Double-click the title: full screen.",
            ),
            do_it: "tour",
            watch: 1,
            open: ("Traka menija > Prozor", "Menu bar > Window"),
        },
        Topic {
            key: "looks",
            name: ("Izgled i teme", "Looks and themes"),
            learn: (
                "27 izgleda, Centrala tema i Vremeplov u meniju Prikaz; ANIM ugao i RESIDENT stanar. Win+L menja izgled.",
                "27 looks, Theme Central and the time machine in View; the ANIM corner and RESIDENT. Win+L switches looks.",
            ),
            do_it: "theme",
            watch: 4,
            open: ("Prikaz > Izaberi izgled...", "View > Choose a look..."),
        },
        Topic {
            key: "neodos",
            name: ("Neo DOS", "Neo DOS"),
            learn: (
                "Komandna linija kao na Amigi. HELP daje sve komande, strelice vraćaju stare redove.",
                "The command line, as on the Amiga. HELP lists every command; arrows bring back old lines.",
            ),
            do_it: "help",
            watch: 3,
            open: ("Neo meni > Neo DOS", "Neo menu > Neo DOS"),
        },
        Topic {
            key: "disks",
            name: ("Diskovi i stikovi", "Disks and sticks"),
            learn: (
                "USB stik je USB0:. MOUNT pokazuje diskove, DISMOUNT pre vađenja stika.",
                "A USB stick is USB0:. MOUNT lists the disks; DISMOUNT before you pull a stick out.",
            ),
            do_it: "mount",
            watch: 0,
            open: ("Neo > Diskovi i stikovi", "Neo > Disks and sticks"),
        },
        Topic {
            key: "network",
            name: ("Mreža", "Network"),
            learn: (
                "NET pokazuje mrežne kartice i adresu, NET PING proverava vezu.",
                "NET shows the network chips and the address; NET PING checks the line.",
            ),
            do_it: "net",
            watch: 0,
            open: ("Neo > Mreža", "Neo > Network"),
        },
        Topic {
            key: "screen",
            name: ("Ekran i grafička kartica", "Screen and card"),
            learn: (
                "GFX pokazuje grafičku karticu i monitor, GFX MODE mod i osvežavanje, GFX MODES sve modove.",
                "GFX shows the card and monitor, GFX MODE the mode and refresh, GFX MODES every mode.",
            ),
            do_it: "gfx mode",
            watch: 0,
            open: ("Prikaz > Ekran i grafička kartica", "View > Screen and card"),
        },
        Topic {
            key: "pictures",
            name: ("Slike i sličice", "Pictures and thumbnails"),
            learn: (
                "GRAB snima ekran (QOI). THUMB pravi sličicu i čuva je u kešu sličica.",
                "GRAB saves the screen (QOI). THUMB makes a thumbnail and keeps it in the cache.",
            ),
            do_it: "thumb",
            watch: 0,
            open: ("Pomoć > Sličice", "Help > Thumbnails"),
        },
        Topic {
            key: "notes",
            name: ("Obaveštenja", "Notifications"),
            learn: (
                "Programi javljaju šta su uradili u uglu ekrana. NOTIFY <tekst> pravi jedno.",
                "Programs say what they did in a corner of the screen. NOTIFY <text> makes one.",
            ),
            do_it: "notify",
            watch: 0,
            open: ("Neo > Obaveštenja", "Neo > Notifications"),
        },
        Topic {
            key: "speed",
            name: ("Brzina i merenje", "Speed and the Meter"),
            learn: (
                "BENCH meri brzinu i otvara SysInfo. Merač na Traci pokazuje CPU, RAM, VRAM i disk.",
                "BENCH measures speed and opens SysInfo. The Meter on the Bar shows CPU, RAM, VRAM and disk.",
            ),
            do_it: "bench",
            watch: 0,
            open: ("Neo > Neo SysInfo", "Neo > Neo SysInfo"),
        },
        Topic {
            key: "crash",
            name: ("Kad program padne", "When a program crashes"),
            learn: (
                "Kosač kaže šta je stalo i nudi Nastavi, Restartuj, Detalji. GURU SAVE čuva izveštaj.",
                "The Grim Reaper says what stopped and offers Continue, Restart, Details. GURU SAVE keeps a report.",
            ),
            do_it: "guru",
            watch: 0,
            open: ("Pomoć > Poslednji pad (GURU)", "Help > Last crash (GURU)"),
        },
    ];

    /// The topic for a key word (or its name's start), any case.
    pub fn find(word: &str) -> Option<usize> {
        let w = word.trim();
        if w.is_empty() {
            return None;
        }
        TOPICS.iter().position(|t| {
            t.key.eq_ignore_ascii_case(w)
                || (w.len() >= 3
                    && (t.name.1.len() >= w.len() && t.name.1.as_bytes()[..w.len()].eq_ignore_ascii_case(w.as_bytes())
                        || t.name.0.len() >= w.len()
                            && t.name.0.as_bytes()[..w.len()].eq_ignore_ascii_case(w.as_bytes())))
        })
    }
}

/// `CALC`'s arithmetic, shared by Neo DOS and the Neo program on Genode
/// (decision 0001): whole numbers with + - * / and brackets.
pub mod calc {
    /// Reads whole numbers with + - * / and brackets, left to right with the
    /// usual precedence. None on a mistake or a division by zero.
    pub struct Calc<'a> {
        text: &'a [u8],
        at: usize,
    }

    impl Calc<'_> {
        pub fn peek(&mut self) -> Option<u8> {
            while self.text.get(self.at) == Some(&b' ') {
                self.at += 1;
            }
            self.text.get(self.at).copied()
        }

        pub fn sum(&mut self) -> Option<i64> {
            let mut v = self.product()?;
            while let Some(op @ (b'+' | b'-')) = self.peek() {
                self.at += 1;
                let r = self.product()?;
                v = if op == b'+' { v.checked_add(r)? } else { v.checked_sub(r)? };
            }
            Some(v)
        }

        fn product(&mut self) -> Option<i64> {
            let mut v = self.atom()?;
            while let Some(op @ (b'*' | b'/')) = self.peek() {
                self.at += 1;
                let r = self.atom()?;
                v = if op == b'*' { v.checked_mul(r)? } else { v.checked_div(r)? };
            }
            Some(v)
        }

        fn atom(&mut self) -> Option<i64> {
            match self.peek()? {
                b'-' => {
                    self.at += 1;
                    self.atom()?.checked_neg()
                }
                b'(' => {
                    self.at += 1;
                    let v = self.sum()?;
                    (self.peek()? == b')').then(|| self.at += 1)?;
                    Some(v)
                }
                b'0'..=b'9' => {
                    let mut v: i64 = 0;
                    while let Some(d @ b'0'..=b'9') = self.text.get(self.at).copied() {
                        v = v.checked_mul(10)?.checked_add((d - b'0') as i64)?;
                        self.at += 1;
                    }
                    Some(v)
                }
                _ => None,
            }
        }
    }

    /// The value of `text`, or None when it is empty, wrong or overflows.
    pub fn eval(text: &str) -> Option<i64> {
        let mut c = Calc { text: text.as_bytes(), at: 0 };
        let v = c.sum()?;
        (!text.trim().is_empty() && c.peek().is_none()).then_some(v)
    }
}

/// The joke dictionary of the look *Ја волим Србију* (steps 596 and 597),
/// shared by Neo DOS (`RECNIK`) and the desk's Rečnik window.
pub mod recnik {
    /// How many of our own words there are.
    pub const COUNT: usize = 8;
    /// The joke dictionary (step 596, docs/SRBIJA-THEME.md): our own words,
    /// accepted by the owner on 3.12.2026, in Serbian Latin (the Cyrillic is
    /// made from it) with the English meaning. Nothing copied from other
    /// dictionaries. Inspired by: Serbian folk humour and wordplay.
    pub const WORDS: [(&str, &str, &str); COUNT] = [
        (
            "polakorizacija",
            "Optimizacija posle koje ništa nije brže, ali su svi mirniji.",
            "An optimisation after which nothing is faster, but everyone feels calmer.",
        ),
        (
            "šajkačenje",
            "Kad računar radi sporo, ali dostojanstveno.",
            "When the computer works slowly, but with dignity.",
        ),
        (
            "kafeinstalacija",
            "Instalacija koja traje tačno jednu tursku kafu.",
            "An installation that lasts exactly one Turkish coffee.",
        ),
        (
            "slava-režim",
            "Režim spavanja u kome računar ne radi ništa, samo dočekuje goste.",
            "A sleep mode in which the computer does nothing but welcome guests.",
        ),
        (
            "ražnjoteka",
            "Fascikla sa slikama sa svake porodične slave od 2003.",
            "The folder that holds the photos of every family celebration since 2003.",
        ),
        (
            "podbrekivanje",
            "Dodavanje „bre” na kraj rečenice, da poruka o grešci zvuči ubedljivo.",
            "Adding bre to the end of a sentence so that the error message sounds convincing.",
        ),
        (
            "komšibut",
            "Pokretanje toliko glasno da komšija zna da si budan.",
            "A start-up so loud that the neighbour knows you are awake.",
        ),
        ("prasebajt", "Memorija koju zauzimaju slike pečenja.", "Memory taken up by pictures of roast."),
    ];

    /// The day's word among ours: the same all day, another tomorrow
    /// (Neo DOS counts the user's words too, the desk only ours).
    pub fn of_day(unix_seconds: u64) -> usize {
        ((unix_seconds / 86_400) % COUNT as u64) as usize
    }
}

extern "Rust" {
    fn neo_main() -> i64;
}

#[cfg(not(feature = "genode"))]
extern "C" fn rust_start() -> ! {
    exit(unsafe { neo_main() })
}

/// On Genode the component calls this; it returns the program's exit code.
#[cfg(feature = "genode")]
#[no_mangle]
pub extern "C" fn neo_genode_main() -> i64 {
    unsafe { neo_main() }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    match info.location() {
        Some(l) => println!("panic: {} ({}:{})", info.message(), l.file(), l.line()),
        None => println!("panic: {}", info.message()),
    }
    exit(-1)
}

/// DISKHEALTH (step 763): the NVMe health log as `key=value` lines.
pub const HW_DISK_HEALTH: u64 = 41;
/// NTP, ROUTE, TRACE, DNS (step 250): the words go in the buffer, ended by 0.
pub const HW_NET_TOOLS: u64 = 42;
/// LOCK (step 768): `now`, `pin <sha-256 hex>`, `pin off`, `state`.
pub const HW_LOCK: u64 = 43;
/// The clipboard (step 771): `set\n<text>`, `add\n<text>`, `get`.
pub const HW_CLIP: u64 = 44;
/// PRINTERS (step 708): the USB printers, `path|vid:pid|protocol|Device ID`
/// a line each.
pub const HW_PRINTERS: u64 = 45;
/// ENERGY (step 579): `rapl <source> <microjoules> <ticks>` or `none <why>`.
pub const HW_ENERGY: u64 = 46;
/// HW 47 (step 1353): "<USB0|USB1|DH1> <dir/>", the names in one
/// directory of a mounted volume, one a line.
pub const HW_LIST_UNDER: u64 = 47;
/// HW 48 (step 1389): SOUND OUT. "auto", "line", "front", "hdmi" or ""
/// (only asks); lines "setting <iface>.<alt> <outputs> [playing]", then
/// "moving", "hdmi not yet" or "no usb card", then "chosen <word>".
pub const HW_SOUND_OUT: u64 = 48;
/// HW 50 (step 1395): DISKS. "" lists every NVMe drive, one line
/// `drive=<n> model=<..> mib=<..> use=<dh0|read|seen> queues=<..> max_kib=<..>`
/// (and `refused=<why>`); "speed" adds `speed_one=<MB/s> us=<..> ok=<..>`
/// and `speed_many=...`, 32 MiB read one command at a time, then several.
pub const HW_DISKS: u64 = 50;
/// HW 51 (step 1407): USB SPEED. One line a stick:
/// `stick=<n> how=<UAS|UAS3|BOT> mib=<..> ms=<..> mbs=<MB/s> name=<..>`
/// (UAS3 is UAS with USB 3 streams), up to 16 MiB read from its start.
pub const HW_USB_SPEED: u64 = 51;
/// `which` for `hardware`: IMAGE WRITE (step 763). The buffer holds
/// `w <stick> <block>`, a newline and whole blocks (read back and compared
/// by the kernel), or `f <stick>` at the end; the answer `ok ...` or
/// `error ...`; `error mounted` means DISMOUNT first.
pub const HW_IMAGE_WRITE: u64 = 52;
/// `which` for `hardware`: the volumes mounted now (S-184, the desk's
/// disk icons), one a line: `USB0 FAT32 "LABEL"`, `DH1 NTFS "Windows" ro`.
pub const HW_VOLUMES: u64 = 58;
/// `which` for `hardware`: HANGS (S-184 freeze finder), the last record of
/// a stuck lock or a desk that stopped drawing, or `none`. The desk sends
/// `beat` in the buffer once a second.
pub const HW_HANGS: u64 = 59;
/// `which` for `hardware`: TUNE (steps 1477, 1480, 1481). The buffer holds
/// nothing, `test disk`, `test cores` or `set ahead=.. flight=.. large=..
/// near=..`; the answer is lines of `name=value` (fortress/src/tune.rs).
pub const HW_TUNE: u64 = 57;
