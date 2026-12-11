//! `IOSTAT` (step 303): what every disk did since the start.
//!
//! Each disk driver counts here, at the lowest level, the requests it sent
//! and the bytes they moved, and how long they took (microseconds from the
//! processor's time stamp counter; 0 on ARM until it has a timer in
//! microseconds). `IOSTAT` in Neo DOS lists it per disk, with the speed it
//! saw, the path the data takes (NVMe: a queue per processor, PRP lists,
//! bounce pages; virtio: eight sectors a request; USB: Bulk-Only commands
//! of up to 64 KiB), the NVMe queues and the cache of step 341.
//!
//! Inspired by: `iostat` (Unix System V, 1980s; sysstat on Linux, 1999),
//! the Amiga's DiskSpeed (1989) and the Windows Resource Monitor's disk
//! page (Windows Vista, 2007).

use alloc::string::String;
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

/// The kinds of disk that count.
#[derive(Clone, Copy)]
pub enum Kind {
    Virtio = 0,
    Ram = 1,
    Nvme = 2,
    Usb = 3,
    Sata = 4,
}

const KINDS: usize = 5;
const NAMES: [&str; KINDS] = ["virtio disk", "memory disk", "NVMe", "USB sticks", "SATA"];
const PATHS: [&str; KINDS] = [
    "virtio queue, 8 sectors a request",
    "copies in memory",
    "a queue per processor, PRP lists, bounce pages",
    "Bulk-Only commands, up to 64 KiB each",
    "AHCI, one command slot, 64 KiB a command",
];

/// reads, writes, bytes read, bytes written, microseconds reading, writing.
static COUNT: [[AtomicU64; 6]; KINDS] = {
    const Z: AtomicU64 = AtomicU64::new(0);
    const ROW: [AtomicU64; 6] = [Z, Z, Z, Z, Z, Z];
    [ROW, ROW, ROW, ROW, ROW]
};

/// Batches (step 299): calls, entries, bytes, microseconds.
static BATCH: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

/// One `io_batch` call of `entries` requests that moved `bytes`.
pub fn batch(entries: u64, bytes: u64, since: u64) {
    BATCH[0].fetch_add(1, Ordering::Relaxed);
    BATCH[1].fetch_add(entries, Ordering::Relaxed);
    BATCH[2].fetch_add(bytes, Ordering::Relaxed);
    BATCH[3].fetch_add(now().saturating_sub(since), Ordering::Relaxed);
}

/// Microseconds since the start, for timing a request (0 where there is
/// no such clock yet).
pub fn now() -> u64 {
    #[cfg(target_arch = "x86_64")]
    return crate::arch::boot_us().unwrap_or(0);
    #[cfg(not(target_arch = "x86_64"))]
    0
}

/// One request done: `bytes` moved, started at `since` (from `now`).
pub fn record(kind: Kind, write: bool, bytes: usize, since: u64) {
    let row = &COUNT[kind as usize];
    let w = write as usize;
    row[w].fetch_add(1, Ordering::Relaxed);
    row[2 + w].fetch_add(bytes as u64, Ordering::Relaxed);
    row[4 + w].fetch_add(now().saturating_sub(since), Ordering::Relaxed);
}

fn bytes_text(b: u64) -> String {
    if b >= 10 << 20 {
        alloc::format!("{} MiB", b >> 20)
    } else {
        alloc::format!("{} KiB", b.div_ceil(1024))
    }
}

/// MB/s from bytes and microseconds (bytes per microsecond is MB/s).
fn speed(bytes: u64, us: u64) -> String {
    if us == 0 || bytes == 0 {
        String::from("-")
    } else {
        let tenths = bytes * 10 / us;
        alloc::format!("{}.{} MB/s", tenths / 10, tenths % 10)
    }
}

/// The text `IOSTAT` shows.
pub fn listing() -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{:<12} {:>8} {:>10} {:>11}   {:>8} {:>10} {:>11}",
        "Disk", "reads", "read", "speed", "writes", "written", "speed"
    );
    let mut any = false;
    for k in 0..KINDS {
        let row = &COUNT[k];
        let v: [u64; 6] = core::array::from_fn(|i| row[i].load(Ordering::Relaxed));
        if v[0] == 0 && v[1] == 0 {
            continue;
        }
        any = true;
        let _ = writeln!(
            s,
            "{:<12} {:>8} {:>10} {:>11}   {:>8} {:>10} {:>11}",
            NAMES[k],
            v[0],
            bytes_text(v[2]),
            speed(v[2], v[4]),
            v[1],
            bytes_text(v[3]),
            speed(v[3], v[5])
        );
        let _ = writeln!(s, "  path: {}", PATHS[k]);
    }
    if !any {
        s.push_str("No disk was read or written yet.\n");
    }
    #[cfg(target_arch = "x86_64")]
    {
        let q = crate::nvme::queues();
        if !q.is_empty() {
            let list: alloc::vec::Vec<String> = q.iter().map(|n| alloc::format!("{}", n)).collect();
            let _ = writeln!(
                s,
                "NVMe queues: {} (one per processor), commands each: {}; up to {} KiB a command.",
                q.len(),
                list.join(" "),
                crate::nvme::max_transfer() / 1024
            );
        }
        for line in crate::nvme::namespace_lines() {
            let _ = writeln!(s, "{}", line);
        }
    }
    let calls = BATCH[0].load(Ordering::Relaxed);
    if calls > 0 {
        let _ = writeln!(
            s,
            "I/O batches (step 299): {} call{} carried {} requests, {}.",
            calls,
            if calls == 1 { "" } else { "s" },
            BATCH[1].load(Ordering::Relaxed),
            bytes_text(BATCH[2].load(Ordering::Relaxed))
        );
    }
    let (n, max, hits, misses) = crate::blockdev::cache_stats();
    let pct = (hits * 100).checked_div(hits + misses).unwrap_or(0);
    let _ = writeln!(
        s,
        "Cache: {} of {} pieces of 4 KiB, {} % of reads found in it ({} of {}).",
        n,
        max,
        pct,
        hits,
        hits + misses
    );
    #[cfg(not(target_arch = "x86_64"))]
    s.push_str("Times on ARM come with its microsecond timer (AMD64 first).\n");
    s
}
