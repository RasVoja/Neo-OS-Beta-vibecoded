//! Kernel console: formatted text to whatever early output the arch provides.
//!
//! Everything the kernel prints is also kept in a log in memory (the last
//! 64 KiB), which Neo DOS shows with BOOTLOG: on a real PC there is no
//! serial line to read the boot messages from, only the screen.

use core::fmt::{self, Write};
use core::sync::atomic::{AtomicUsize, Ordering};

pub struct Console;

const LOG_SIZE: usize = 64 * 1024;
static mut LOG: [u8; LOG_SIZE] = [0; LOG_SIZE];
/// Bytes ever written to the log; the last `LOG_SIZE` are kept.
static LOG_TOTAL: AtomicUsize = AtomicUsize::new(0);

fn log(b: u8) {
    // One writer at a time (the PRINTING flag below): the byte goes in
    // first, then the count says it is there, so the serial pump on
    // another processor or in the timer never reads a byte not yet written.
    let n = LOG_TOTAL.load(Ordering::Relaxed);
    unsafe { (*core::ptr::addr_of_mut!(LOG))[n % LOG_SIZE] = b };
    LOG_TOTAL.store(n + 1, Ordering::Release);
}

/// Copies the log, from `offset` bytes after its oldest kept byte, into
/// `out`; returns how many bytes were copied (0 at the end).
pub fn read_log(offset: usize, out: &mut [u8]) -> usize {
    let total = LOG_TOTAL.load(Ordering::Acquire);
    let first = total.saturating_sub(LOG_SIZE);
    let n = (total - first).saturating_sub(offset).min(out.len());
    for (i, o) in out[..n].iter_mut().enumerate() {
        *o = unsafe { (*core::ptr::addr_of!(LOG))[(first + offset + i) % LOG_SIZE] };
    }
    n
}

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            #[cfg(not(target_arch = "x86_64"))]
            {
                if b == b'\n' {
                    crate::arch::putc(b'\r');
                }
                crate::arch::putc(b);
            }
            log(b);
            crate::fbcon::put(b);
        }
        #[cfg(target_arch = "x86_64")]
        pump(false);
        Ok(())
    }
}

// The serial line on a PC (step 444). It used to take every byte in turn
// and wait for the one before it to leave: at 115200 baud that is about
// 87 microseconds a byte, most of a second for the boot log of a big PC,
// on a line that nobody may be reading. Now the log in memory is the
// queue: what the port takes at once goes out, the rest when the port
// has room again (the next line printed, the timer, or `flush` before
// the machine stops, restarts or leaves QEMU). Nothing is lost unless the
// line falls more than the log's 64 KiB behind.
#[cfg(target_arch = "x86_64")]
static SERIAL_SENT: AtomicUsize = AtomicUsize::new(0);
/// The '\r' before the '\n' at `SERIAL_SENT` already went out.
#[cfg(target_arch = "x86_64")]
static SERIAL_CR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
#[cfg(target_arch = "x86_64")]
static SERIAL_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Sends what the serial port takes of the log not yet sent. With `wait`
/// it sends everything, waiting for the port (a port that never gets
/// ready is given up on after a while).
#[cfg(target_arch = "x86_64")]
pub fn pump(wait: bool) {
    let mut spins = 0u32;
    while SERIAL_BUSY.swap(true, Ordering::Acquire) {
        // Someone else is sending; without `wait` they will send ours too.
        if !wait || spins > 2_000_000 {
            if wait {
                break;
            }
            return;
        }
        spins += 1;
        core::hint::spin_loop();
    }
    let mut idle = 0u32;
    loop {
        let total = LOG_TOTAL.load(Ordering::Acquire);
        let mut sent = SERIAL_SENT.load(Ordering::Relaxed).max(total.saturating_sub(LOG_SIZE));
        if sent >= total {
            break;
        }
        let room = crate::arch::serial_room();
        if room == 0 {
            if !wait || idle > 2_000_000 {
                break;
            }
            idle += 1;
            core::hint::spin_loop();
            continue;
        }
        idle = 0;
        let mut cr = SERIAL_CR.load(Ordering::Relaxed);
        let mut n = 0;
        while n < room && sent < total {
            let b = unsafe { (*core::ptr::addr_of!(LOG))[sent % LOG_SIZE] };
            if b == b'\n' && !cr {
                crate::arch::serial_put(b'\r');
                cr = true;
            } else {
                crate::arch::serial_put(b);
                cr = false;
                sent += 1;
            }
            n += 1;
        }
        SERIAL_CR.store(cr, Ordering::Relaxed);
        SERIAL_SENT.store(sent, Ordering::Relaxed);
    }
    SERIAL_BUSY.store(false, Ordering::Release);
}

/// Everything printed so far goes out on the serial line before this
/// returns: before the machine stops, restarts or leaves QEMU.
pub fn flush() {
    #[cfg(target_arch = "x86_64")]
    pump(true);
}

/// Set while a thread prints a line, so two threads (the USB thread and the
/// start-up code) do not mix their lines. A thread that cannot get it after
/// a while (the holder was stopped by a fault, or this is a fault handler)
/// prints anyway: a mixed line beats a silent screen.
static PRINTING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    let mut spins = 0u32;
    while PRINTING.swap(true, Ordering::Acquire) {
        spins += 1;
        if spins > 200_000 {
            let _ = Console.write_fmt(args);
            return;
        }
        core::hint::spin_loop();
    }
    let _ = Console.write_fmt(args);
    PRINTING.store(false, Ordering::Release);
}

#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => { $crate::console::_print(format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! kprintln {
    () => { $crate::kprint!("\n") };
    ($($arg:tt)*) => {{ $crate::console::_print(format_args!("{}\n", format_args!($($arg)*))); }};
}

/// Where programs' console output is copied, if a terminal window shows it.
static TEE: crate::sync::SpinLock<Option<alloc::sync::Arc<crate::ipc::Port>>> = crate::sync::SpinLock::new(None);

/// The tag of a piece of console text sent to the terminal: `TEXT + n`
/// for n bytes (1-16) packed little-endian in the two arguments.
pub const TEXT: u64 = 0x40;

/// Copies what programs print to `port` from now on, or stops with None.
pub fn set_tee(port: Option<alloc::sync::Arc<crate::ipc::Port>>) {
    *TEE.lock() = port;
}

/// Passes printed bytes on to the terminal, 16 at a time. When the
/// terminal falls behind, the program printing gives it the processor a
/// few hundred times before a piece is lost (UX review B5: a long `PREFS`
/// and then `DIR` lost the end of the listing and the prompt in the Neo
/// DOS window, while the serial line had it all). The terminal and the
/// desk never wait on themselves.
pub fn tee(bytes: &[u8]) {
    let Some(port) = TEE.lock().clone() else { return };
    let may_wait = !matches!(crate::sched::current_name(), "terminal" | "display");
    for chunk in bytes.chunks(16) {
        let mut w = [0u8; 16];
        w[..chunk.len()].copy_from_slice(chunk);
        let (a, b) = (
            u64::from_le_bytes(w[..8].try_into().unwrap_or([0; 8])),
            u64::from_le_bytes(w[8..].try_into().unwrap_or([0; 8])),
        );
        let mut tries = 0;
        while !port.try_send(crate::ipc::Message::new(TEXT + chunk.len() as u64, [a, b, 0])) {
            if !may_wait || tries >= TEE_TRIES {
                break;
            }
            tries += 1;
            crate::sched::yield_now();
        }
    }
}

/// How many times a program printing yields to a terminal that is behind.
const TEE_TRIES: u32 = 400;
