//! `RAM:` and `RAD:`, volumes in memory (docs/RAD.md, level 1).
//!
//! Both grow and shrink with their files and take the room from free RAM
//! (the owner, 30.11.2026). `RAM:` is the user's scratch disk; `RAD:` is
//! kept for the system, documents and settings. Every file carries a CRC-32:
//! a file whose bytes changed under it is not handed out, and the message
//! says why. Level 1 keeps both in the kernel's heap, so together they are
//! held to a part of it; keeping `RAD:` across a restart Neo starts itself
//! is level 3 (radkeep.rs).
//!
//! Inspired by: RAM: and the recoverable RAD: (Amiga, 1985 and 1987).

use crate::sync::SpinLock;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

struct Entry {
    name: String,
    data: Arc<[u8]>,
    crc: u32,
    mtime: u64,
}

static VOLUMES: [SpinLock<Vec<Entry>>; 2] = [SpinLock::new(Vec::new()), SpinLock::new(Vec::new())];

/// Index 0 is `RAM:`, 1 is `RAD:`.
pub const RAM: usize = 0;
pub const RAD: usize = 1;

/// Most either volume may hold in level 1 (the kernel's heap is 256 MiB).
const CAP_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FILES: usize = 512;

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

pub fn used(v: usize) -> u64 {
    VOLUMES[v].lock().iter().map(|e| e.data.len() as u64).sum()
}

/// How large the volume may grow now: `RAM:` up to a quarter of free
/// memory, `RAD:` up to an eighth of all of it, and neither past CAP_BYTES.
pub fn limit(v: usize) -> u64 {
    let page = crate::mem::PAGE_SIZE;
    let free = crate::mem::frame::free_frames() as u64 * page;
    let all = crate::mem::frame::usable_frames() as u64 * page;
    let share = if v == RAM { free / 4 } else { (all / 8).min(free / 2) };
    (used(v) + share).min(CAP_BYTES)
}

pub fn free_bytes(v: usize) -> u64 {
    limit(v).saturating_sub(used(v))
}

fn check(name: &str) -> Result<(), &'static str> {
    if name.is_empty() || name.len() > 200 || name.starts_with('/') || name.contains("//") {
        return Err("bad name");
    }
    Ok(())
}

pub fn read_file(v: usize, name: &str) -> Result<Arc<[u8]>, &'static str> {
    let files = VOLUMES[v].lock();
    let e = files.iter().find(|e| e.name == name).ok_or("no such file")?;
    if crc32(&e.data) != e.crc {
        crate::kprintln!("{}: {} is damaged (checksum), so it is not read.", name_of(v), name);
        return Err("damaged");
    }
    Ok(e.data.clone())
}

pub fn write_file(v: usize, name: &str, data: &[u8]) -> Result<(), &'static str> {
    check(name)?;
    let old = VOLUMES[v].lock().iter().find(|e| e.name == name).map(|e| e.data.len() as u64).unwrap_or(0);
    if data.len() as u64 > free_bytes(v) + old {
        return Err("the disk is full");
    }
    let entry = Entry {
        name: String::from(name),
        data: Arc::from(data),
        crc: crc32(data),
        mtime: crate::clock::unix_seconds(),
    };
    let mut files = VOLUMES[v].lock();
    let n = files.len();
    match files.iter_mut().find(|e| e.name == name) {
        Some(e) => *e = entry,
        None if n >= MAX_FILES => return Err("the disk is full"),
        None => files.push(entry),
    }
    Ok(())
}

/// A file kept over a restart (radkeep, level 3), with its own time.
pub fn put_kept(v: usize, name: &str, data: &[u8], mtime: u64) -> Result<(), &'static str> {
    write_file(v, name, data)?;
    if let Some(e) = VOLUMES[v].lock().iter_mut().find(|e| e.name == name) {
        e.mtime = mtime;
    }
    Ok(())
}

/// Each file's name, bytes, checksum and time, without waiting for the
/// lock (for the restart path). False if the volume was busy.
pub fn try_each(v: usize, mut f: impl FnMut(&str, &[u8], u32, u64)) -> bool {
    let Some(files) = VOLUMES[v].try_lock() else { return false };
    for e in files.iter() {
        f(&e.name, &e.data, e.crc, e.mtime);
    }
    true
}

pub fn delete_file(v: usize, name: &str) -> Result<(), &'static str> {
    let mut files = VOLUMES[v].lock();
    let i = files.iter().position(|e| e.name == name).ok_or("no such file")?;
    files.remove(i);
    Ok(())
}

pub fn name_at(v: usize, index: usize) -> Option<String> {
    VOLUMES[v].lock().get(index).map(|e| e.name.clone())
}

pub fn mtime(v: usize, name: &str) -> Option<u64> {
    VOLUMES[v].lock().iter().find(|e| e.name == name).map(|e| e.mtime)
}

pub fn name_of(v: usize) -> &'static str {
    if v == RAM {
        "RAM:"
    } else {
        "RAD:"
    }
}

/// Self-test: write, read back, a damaged file refused, delete, room given
/// back.
pub fn self_test() -> (bool, alloc::string::String) {
    let before = used(RAM);
    let mut ok = write_file(RAM, "selftest.txt", b"Neo RAM: 42").is_ok();
    ok &= read_file(RAM, "selftest.txt").map(|d| &d[..] == b"Neo RAM: 42").unwrap_or(false);
    ok &= used(RAM) == before + 11;
    // Spoil the checksum: the file must not be handed out.
    if let Some(e) = VOLUMES[RAM].lock().iter_mut().find(|e| e.name == "selftest.txt") {
        e.crc ^= 1;
    }
    let refused = read_file(RAM, "selftest.txt") == Err("damaged");
    ok &= refused;
    ok &= delete_file(RAM, "selftest.txt").is_ok() && used(RAM) == before;
    ok &= write_file(RAD, "", b"x").is_err();
    let say = |b: bool| if b { "" } else { "NOT " };
    (
        ok,
        alloc::format!(
            "wrote and read 11 bytes, a damaged file {}refused, room back; RAM: may grow to {} MiB, RAD: to {} MiB",
            say(refused),
            limit(RAM) >> 20,
            limit(RAD) >> 20
        ),
    )
}
