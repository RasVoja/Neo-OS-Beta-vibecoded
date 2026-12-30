//! The lock screen, step 768 (docs/MORPHOS.md, M17): Win+Shift+L or Neo
//! DOS `LOCK` covers the desk; Win+L stays the look switch (the owner's
//! choice, 16 December 2026). While it is locked every key comes here and
//! to nobody else, not to the window in focus and not to the console, so
//! the PIN typed is seen by no program. The display service is told what
//! to draw: locked, how many characters are typed (dots), a wrong PIN,
//! open again. The PIN itself never leaves the kernel: Neo DOS hands over
//! only its SHA-256 (with the words `neo-lock:` in front), kept in
//! `ENVARC:lockpin` and given back at every start. With no PIN set, Enter
//! opens the desk again (a privacy curtain). After five wrong tries the
//! lock waits 30 seconds before it listens again.
//!
//! Inspired by: the MorphOS screen blanker lock (MorphOS 2.x, 2009, to be
//! checked), xlock (X11, 1988), Windows Win+L (Windows XP, 2001).

use crate::sync::SpinLock as Mutex;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Timer ticks per second (the same on x86_64 and AArch64).
const HZ: u64 = 100;

/// Locked now.
static LOCKED: AtomicBool = AtomicBool::new(false);
/// The SHA-256 of `neo-lock:<PIN>`, if a PIN is set.
static HASH: Mutex<Option<[u8; 32]>> = Mutex::new(None);
/// What is typed so far (never shown, never sent anywhere).
static TYPED: Mutex<Vec<u8>> = Mutex::new(Vec::new());
/// Wrong tries since the last good one.
static WRONG: AtomicU64 = AtomicU64::new(0);
/// The tick before which keys are not listened to (after five wrong tries).
static WAIT_UNTIL: AtomicU64 = AtomicU64::new(0);
/// Times the desk was opened again, for tests.
pub static OPENED: AtomicU64 = AtomicU64::new(0);

/// The code of the lock's messages to the display service (`DESK_KEY`
/// with a0 = this): a1 = 0 open, 1 locked, 2 | count << 8 typing,
/// 3 | tries << 8 a wrong PIN, 4 | seconds << 8 waiting.
pub const LOCK_CODE: u64 = 0x1A;

fn tell(a1: u64) {
    crate::input::desk_message(LOCK_CODE, a1);
}

pub fn locked() -> bool {
    LOCKED.load(Ordering::Relaxed)
}

/// Locks the desk (Win+Shift+L, `LOCK`).
pub fn lock() {
    TYPED.lock().clear();
    if !LOCKED.swap(true, Ordering::Relaxed) {
        crate::kprintln!("Lock: the desk is locked (Win+Shift+L).");
    }
    tell(1);
}

fn open() {
    TYPED.lock().clear();
    WRONG.store(0, Ordering::Relaxed);
    LOCKED.store(false, Ordering::Relaxed);
    OPENED.fetch_add(1, Ordering::Relaxed);
    crate::kprintln!("Lock: the desk is open again.");
    tell(0);
}

/// The PIN's sum as the lock keeps it.
pub fn sum(pin: &[u8]) -> [u8; 32] {
    let mut v = Vec::from(&b"neo-lock:"[..]);
    v.extend_from_slice(pin);
    crate::syscheck::sha256(&v)
}

/// A key while locked: digits and letters gather, Backspace takes one
/// back, Esc clears, Enter checks.
pub fn key(b: u8) {
    let now = crate::sched::TICKS.load(Ordering::Relaxed);
    let until = WAIT_UNTIL.load(Ordering::Relaxed);
    if now < until {
        tell(4 | (until - now).div_ceil(HZ) << 8);
        return;
    }
    match b {
        b'\r' | b'\n' => {
            let typed = core::mem::take(&mut *TYPED.lock());
            let good = match *HASH.lock() {
                None => true,
                Some(h) => sum(&typed) == h,
            };
            if good {
                open();
            } else {
                let n = WRONG.fetch_add(1, Ordering::Relaxed) + 1;
                crate::kprintln!("Lock: wrong PIN ({} {}).", n, if n == 1 { "try" } else { "tries" });
                if n % 5 == 0 {
                    WAIT_UNTIL.store(now + 30 * HZ, Ordering::Relaxed);
                }
                tell(3 | n << 8);
            }
        }
        0x08 | 0x7F => {
            let mut t = TYPED.lock();
            t.pop();
            tell(2 | (t.len() as u64) << 8);
        }
        0x1B => {
            TYPED.lock().clear();
            tell(2);
        }
        0x20..=0x7E => {
            let mut t = TYPED.lock();
            if t.len() < 32 {
                t.push(b);
            }
            tell(2 | (t.len() as u64) << 8);
        }
        _ => {}
    }
}

/// HW 43, Neo DOS `LOCK`: `now` locks, `pin <64 hex>` sets the PIN's sum,
/// `pin off` takes it away, `state` says how it stands.
pub fn run(args: &str) -> alloc::string::String {
    let mut w = args.split_whitespace();
    match w.next().unwrap_or("state") {
        "now" => {
            lock();
            alloc::string::String::from("locked\n")
        }
        "pin" => match w.next() {
            Some("off") => {
                *HASH.lock() = None;
                alloc::string::String::from("pin off\n")
            }
            Some(h) if h.len() == 64 => {
                let mut s = [0u8; 32];
                for (i, b) in s.iter_mut().enumerate() {
                    match u8::from_str_radix(&h[2 * i..2 * i + 2], 16) {
                        Ok(v) => *b = v,
                        Err(_) => return alloc::string::String::from("error the PIN's sum is not hex\n"),
                    }
                }
                *HASH.lock() = Some(s);
                alloc::string::String::from("pin set\n")
            }
            _ => alloc::string::String::from("error pin <sum> or pin off\n"),
        },
        _ => alloc::format!(
            "{} {} {}\n",
            if locked() { "locked" } else { "open" },
            if HASH.lock().is_some() { "pin" } else { "nopin" },
            WRONG.load(Ordering::Relaxed)
        ),
    }
}
