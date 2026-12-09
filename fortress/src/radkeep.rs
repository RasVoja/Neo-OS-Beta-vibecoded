//! `RAD:` across a restart Neo starts itself (docs/RAD.md, level 3).
//!
//! Just before Neo restarts the PC, the files of `RAD:` are written to a
//! window of RAM that lies at the same place on every boot of the same PC:
//! the top of the RAM below 1 GiB, minus 32 MiB left for the boot loader's
//! own data. A header with a mark, a length and a CRC-32 finds them again.
//! At the next boot the window is set aside before anything else takes
//! memory, the files go back into `RAD:` (each with its own checksum
//! checked), and the mark is wiped, so a later power cycle never brings back
//! old files. Between restarts the window is ordinary free memory: only the
//! part the files need is taken, and only at the restart.
//!
//! A plain PC does not promise that RAM survives a reset; the firmware
//! decides. So the checksum decides too: a damaged copy is not used, and
//! the boot log says so.
//!
//! Inspired by: the recoverable RAM disk RAD: (Amiga, AmigaOS 1.3, 1988).

use crate::memvol;
use crate::pvh;
use alloc::string::String;
use core::sync::atomic::{AtomicU64, Ordering};

const MAGIC: u64 = u64::from_le_bytes(*b"NEORAD3\0");
const VERSION: u32 = 1;
/// Header: mark, version, files, payload length, payload CRC, spare.
const HEADER: u64 = 32;
/// Per file: name length (u16), spare (u16), data length (u32), mtime
/// (u64), data CRC (u32), then the name and the data.
const ENTRY: usize = 20;
/// Most the window holds (as much as `RAD:` may hold).
pub const SIZE: u64 = 64 << 20;
/// Room left above the window for what a boot loader puts at the top of RAM.
const GAP: u64 = 32 << 20;
const MIB2: u64 = 2 << 20;

/// Start of the window (0 = this PC has no room for one).
static AT: AtomicU64 = AtomicU64::new(0);
/// Bytes set aside at boot because they hold a copy (0 = none).
static HELD: AtomicU64 = AtomicU64::new(0);

/// Where the window lies: the same address on every boot of this PC.
pub fn place(info: &pvh::BootInfo) -> Option<u64> {
    let mut best = None;
    for e in info.memory_map().iter().filter(|e| e.kind == pvh::E820_RAM) {
        let end = (e.addr + e.size).min(crate::mem::frame::BOOT_MAPPED);
        let Some(at) = end.checked_sub(GAP + SIZE).map(|a| a & !(MIB2 - 1)) else { continue };
        if at >= e.addr.max(16 << 20) {
            best = best.max(Some(at));
        }
    }
    best
}

fn header(at: u64) -> [u64; 4] {
    // Identity mapped below 1 GiB, already at the first boot steps.
    unsafe { core::ptr::read_volatile(at as *const [u64; 4]) }
}

/// At boot, before the frame allocator hands anything out: sets the window
/// and, if it holds a copy, takes its frames. Returns a line for the log.
pub fn at_boot(info: &pvh::BootInfo, fa: &mut crate::mem::frame::FrameAllocator) -> Option<&'static str> {
    let Some(at) = place(info) else {
        return Some("RAD: this PC has no memory window to keep RAD: over a restart, so RAD: starts empty.");
    };
    AT.store(at, Ordering::Relaxed);
    let h = header(at);
    let (version, len) = (h[1] as u32, h[2]);
    if h[0] != MAGIC {
        // Always a line, so BOOTLOG RAD says something after every start
        // (S-154 test: "0 lines" told the owner nothing).
        return Some(
            "RAD: nothing came back: a cold start, or this PC clears its memory on a restart (ECC memory and \
             many firmwares do). RAD: starts empty.",
        );
    }
    if version != VERSION || len > SIZE - HEADER {
        return Some("RAD: a copy from before the restart has an unknown form, so it is not used.");
    }
    if !fa.claim(at, at + HEADER + len) {
        return Some("RAD: the copy from before the restart lies under the boot loader's data, so it is not used.");
    }
    HELD.store(HEADER + len, Ordering::Relaxed);
    None
}

fn word<const N: usize>(b: &[u8], at: usize) -> [u8; N] {
    b[at..at + N].try_into().unwrap()
}

/// Puts the files kept over the restart back into `RAD:`, wipes the mark
/// and gives the window back. Returns the line for the log.
pub fn restore() -> Option<String> {
    let held = HELD.swap(0, Ordering::Relaxed);
    if held == 0 {
        return None;
    }
    let at = AT.load(Ordering::Relaxed);
    let h = header(at);
    let (files, len, crc) = ((h[1] >> 32) as usize, h[2], h[3] as u32);
    let payload = unsafe { core::slice::from_raw_parts((at + HEADER) as *const u8, len as usize) };
    let line = if memvol::crc32(payload) != crc {
        String::from("RAD: the copy kept over the restart is damaged (checksum), so RAD: starts empty.")
    } else {
        let (mut back, mut bytes, mut damaged, mut i) = (0, 0usize, 0, 0usize);
        for _ in 0..files {
            if i + ENTRY > payload.len() {
                damaged += 1;
                break;
            }
            let name_len = u16::from_le_bytes(word(payload, i)) as usize;
            let data_len = u32::from_le_bytes(word(payload, i + 4)) as usize;
            let mtime = u64::from_le_bytes(word(payload, i + 8));
            let file_crc = u32::from_le_bytes(word(payload, i + 16));
            let start = i + ENTRY;
            if start + name_len + data_len > payload.len() {
                damaged += 1;
                break;
            }
            let name = core::str::from_utf8(&payload[start..start + name_len]).unwrap_or("");
            let data = &payload[start + name_len..start + name_len + data_len];
            if memvol::crc32(data) == file_crc && memvol::put_kept(memvol::RAD, name, data, mtime).is_ok() {
                back += 1;
                bytes += data_len;
            } else {
                damaged += 1;
            }
            i = start + name_len + data_len;
        }
        let mut s = alloc::format!(
            "RAD: came back after the restart: {} file{}, {} bytes.",
            back,
            if back == 1 { "" } else { "s" },
            bytes
        );
        if damaged > 0 {
            s += &alloc::format!(" {} damaged file{} left out.", damaged, if damaged == 1 { " was" } else { "s were" });
        }
        s
    };
    // Forget the copy: a later power cycle that keeps memory must not bring
    // these files back once more.
    unsafe { core::ptr::write_volatile(at as *mut u64, 0) };
    crate::mem::frame::FRAMES_ALLOC.lock().release(at, at + held);
    Some(line)
}

/// Just before Neo restarts the PC: writes `RAD:` into the window. Never
/// waits for a lock (a restart must not hang), and says what it did.
pub fn keep() {
    let at = AT.load(Ordering::Relaxed);
    if at == 0 {
        return;
    }
    // What fits, in the order the files were written.
    let (mut need, mut files, mut all) = (HEADER, 0u64, 0u64);
    let listed = memvol::try_each(memvol::RAD, |name, data, _, _| {
        all += 1;
        let n = (ENTRY + name.len() + data.len()) as u64;
        if need + n <= SIZE && files + 1 == all {
            need += n;
            files += 1;
        }
    });
    if !listed {
        crate::kprintln!("RAD: busy at the restart, so it is not kept.");
        return;
    }
    let Some(mut fa) = crate::mem::frame::FRAMES_ALLOC.try_lock() else {
        crate::kprintln!("RAD: memory busy at the restart, so RAD: is not kept.");
        return;
    };
    if files == 0 {
        // Nothing to keep; wipe an old mark if its page is free memory.
        if fa.claim(at, at + crate::mem::PAGE_SIZE) {
            unsafe { core::ptr::write_volatile(at as *mut u64, 0) };
        }
        return;
    }
    if !fa.claim(at, at + need) {
        crate::kprintln!("RAD: the memory set aside for it is in use, so RAD: is not kept over this restart.");
        return;
    }
    drop(fa);
    let base = at + HEADER;
    let (mut i, mut done, mut bytes) = (0u64, 0u64, 0u64);
    memvol::try_each(memvol::RAD, |name, data, crc, mtime| {
        if done == files {
            return;
        }
        let mut e = [0u8; ENTRY];
        e[0..2].copy_from_slice(&(name.len() as u16).to_le_bytes());
        e[4..8].copy_from_slice(&(data.len() as u32).to_le_bytes());
        e[8..16].copy_from_slice(&mtime.to_le_bytes());
        e[16..20].copy_from_slice(&crc.to_le_bytes());
        unsafe {
            let p = (base + i) as *mut u8;
            core::ptr::copy_nonoverlapping(e.as_ptr(), p, ENTRY);
            core::ptr::copy_nonoverlapping(name.as_ptr(), p.add(ENTRY), name.len());
            core::ptr::copy_nonoverlapping(data.as_ptr(), p.add(ENTRY + name.len()), data.len());
        }
        i += (ENTRY + name.len() + data.len()) as u64;
        done += 1;
        bytes += data.len() as u64;
    });
    let payload = unsafe { core::slice::from_raw_parts(base as *const u8, i as usize) };
    let crc = memvol::crc32(payload);
    unsafe {
        let h = at as *mut u64;
        core::ptr::write_volatile(h.add(1), VERSION as u64 | (done << 32));
        core::ptr::write_volatile(h.add(2), i);
        core::ptr::write_volatile(h.add(3), crc as u64);
        core::ptr::write_volatile(h, MAGIC);
        // Out of the caches into RAM before the reset.
        core::arch::asm!("wbinvd", options(nostack));
    }
    let left = all - done;
    crate::kprintln!(
        "RAD: kept {} file{} ({} bytes) for the restart{}.",
        done,
        if done == 1 { "" } else { "s" },
        bytes,
        if left > 0 { alloc::format!("; {} did not fit", left) } else { String::new() }
    );
}
