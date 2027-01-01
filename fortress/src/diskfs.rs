//! The disk's file system: a ustar archive, the same format as the boot
//! image, read from the disk sector by sector instead of from memory, and
//! now also written.
//!
//! New files are appended before the end of the archive; a file written
//! again is appended again and the latest copy wins; a deleted file is
//! an empty entry with mode 0, which hides the earlier copies. Nothing is
//! ever rewritten in place, so the archive stays one that `tar` reads (it
//! lists every copy, but extracts them in order, so the last one wins
//! there too), and a crash can lose at most the file being written: its
//! data goes first, the end marker next, and the header that makes it
//! visible last.
//!
//! Only the headers are read to list the disk; a file's bytes are read
//! when it is opened, so the disk can be much larger than memory.
//!
//! The native file system's first steps (339 and 340, docs/FILESYSTEM.md)
//! grow on this one, which is already copy-on-write (nothing is rewritten
//! in place) and keeps its intent order (data, end, header):
//! - every file written now carries a CRC-32 of its bytes in the header's
//!   group name field (`neo-crc32:xxxxxxxx`, which `tar` shows as the
//!   group and otherwise ignores); reading checks it, and `FSCHECK` checks
//!   every file on the disk (step 339);
//! - the headers are read once and kept as an index (a B-tree by name,
//!   Rust's `BTreeMap`), made again only after a write, so opening a file
//!   no longer reads every header on the disk (step 340).
//! Inspired by: ZFS block checksums (2005), btrfs (2009), Amiga SFS's
//! B-tree directories (1998), PFS3 (1990s).

use crate::bootfs::{c_field, checksum_ok, octal};
use crate::sync::SpinLock;
use crate::virtio_blk::{self, SECTOR};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// DH0:'s sectors through the cache (step 341).
fn dh0_read(sector: u64, buf: &mut [u8]) -> Result<(), &'static str> {
    crate::blockdev::read_bytes(crate::blockdev::Dev::Dh0, sector * SECTOR as u64, buf)
}

fn dh0_write(sector: u64, buf: &[u8]) -> Result<(), &'static str> {
    crate::blockdev::write_bytes(crate::blockdev::Dev::Dh0, sector * SECTOR as u64, buf)
}

/// CRC-32 (IEEE 802.3, the one zip and PNG use), eight bytes at a time
/// (step 1479: about sixteen times the bit by bit one of before).
pub fn crc32(data: &[u8]) -> u32 {
    neo_zip::crc32(data)
}

/// The mark in the group name field that holds a file's CRC-32.
const CRC_MARK: &[u8] = b"neo-crc32:";
#[allow(dead_code)]
pub struct Entry {
    pub name: String,
    /// First sector of the file's bytes.
    pub sector: u64,
    pub size: u64,
    /// Seconds since 1970 when the file was written (0 if unknown).
    pub mtime: u64,
}

/// Most bytes in one file written to the disk.
/// (64 MB since step 1749: six minutes of music as a WAV; 16 MB before).
pub const MAX_FILE: usize = 64 * 1024 * 1024 - 4096;
/// A longer one is read as it is asked for, and its checksum only by
/// `FSCHECK`.
const WHOLE: u64 = 16 * 1024 * 1024;
/// Longest file name (the ustar name field).
pub const MAX_NAME: usize = 100;

/// One header found on the disk.
struct Raw {
    name: String,
    sector: u64,
    size: u64,
    mtime: u64,
    /// Mode 0 and no bytes: the file of this name was deleted.
    deleted: bool,
    /// The CRC-32 of its bytes, for files written since step 339.
    crc: Option<u32>,
}

/// The headers read last time, by name (the latest copy of each, deleted
/// ones too, as their mark hides older copies), how many headers there
/// were in all, and where the next one goes. Cleared by every write.
struct Index {
    latest: BTreeMap<String, Raw>,
    headers: usize,
    end: u64,
}
static INDEX: SpinLock<Option<Index>> = SpinLock::new(None);
/// How often the headers were read from the disk, for the self-test.
static SCANS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Reads the CRC-32 out of a header's group name field.
fn crc_of(h: &[u8]) -> Option<u32> {
    let g = c_field(&h[297..329]);
    let hex = g.strip_prefix(CRC_MARK)?;
    u32::from_str_radix(core::str::from_utf8(hex).ok()?, 16).ok()
}

/// Runs `f` on the index, reading the headers first if it is not there.
fn with_index<T>(f: impl FnOnce(&Index) -> T) -> Result<T, &'static str> {
    // The disk is read with the lock let go, so no one waits on it.
    if INDEX.lock().is_none() {
        let (raw, end) = scan()?;
        let headers = raw.len();
        let mut latest = BTreeMap::new();
        for r in raw {
            latest.insert(r.name.clone(), r);
        }
        let mut index = INDEX.lock();
        if index.is_none() {
            *index = Some(Index { latest, headers, end });
        }
    }
    let index = INDEX.lock();
    match index.as_ref() {
        Some(ix) => Ok(f(ix)),
        // Forgotten again in between by a write: read the headers once more.
        None => {
            drop(index);
            with_index(f)
        }
    }
}

/// Forgets the index (after a write, or when the disk changed).
pub fn forget_index() {
    *INDEX.lock() = None;
}
/// Reads all headers; also returns the sector where the next one goes.
fn scan() -> Result<(Vec<Raw>, u64), &'static str> {
    SCANS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    let total = virtio_blk::sectors().ok_or("no disk")?;
    let mut out = Vec::new();
    let mut h = [0u8; SECTOR];
    let mut at = 0u64;
    while at < total {
        dh0_read(at, &mut h)?;
        if h.iter().all(|&b| b == 0) {
            break; // end of archive
        }
        if !checksum_ok(&h) {
            return Err("bad header checksum");
        }
        let size = octal(&h[124..136]).ok_or("bad size field")?;
        let body = at + 1;
        let body_sectors = size.div_ceil(SECTOR as u64);
        if body + body_sectors > total {
            return Err("file runs past the end of the disk");
        }
        if h[156] == b'0' || h[156] == 0 {
            let prefix = c_field(&h[345..500]);
            let base = c_field(&h[0..100]);
            let mut name = String::new();
            for part in [prefix, if prefix.is_empty() { &[][..] } else { b"/" }, base] {
                name.push_str(core::str::from_utf8(part).map_err(|_| "file name is not UTF-8")?);
            }
            let name = name.strip_prefix("./").map(String::from).unwrap_or(name);
            let deleted = size == 0 && octal(&h[100..108]) == Some(0);
            let crc = crc_of(&h);
            out.push(Raw { name, sector: body, size, mtime: octal(&h[136..148]).unwrap_or(0), deleted, crc });
        }
        at = body + body_sectors;
    }
    Ok((out, at))
}

/// The files on the disk: the latest copy of each, without deleted ones,
/// in the order their latest copies were written.
pub fn list() -> Result<Vec<Entry>, &'static str> {
    with_index(|ix| {
        let mut live: Vec<&Raw> = ix.latest.values().filter(|r| !r.deleted).collect();
        // In the order their latest copies were written, as before.
        live.sort_by_key(|r| r.sector);
        live.into_iter()
            .map(|r| Entry { name: r.name.clone(), sector: r.sector, size: r.size, mtime: r.mtime })
            .collect()
    })
}

/// Reads `entry`'s bytes and checks them against its CRC-32, if it has one.
fn read_raw(sector: u64, size: u64, crc: Option<u32>) -> Result<Vec<u8>, &'static str> {
    let mut data = alloc::vec![0u8; (size as usize).next_multiple_of(SECTOR)];
    // The whole file is asked for at once, so the disk reads it in the
    // largest pieces it takes (step 1480; before, 4 KiB at a time).
    dh0_read(sector, &mut data)?;
    data.truncate(size as usize);
    if crc.is_some_and(|c| c != crc32(&data)) {
        return Err("the file is damaged (its checksum does not match)");
    }
    Ok(data)
}

/// Reads a whole file from the disk.
pub fn read_file(name: &str) -> Result<Vec<u8>, &'static str> {
    let (sector, size, crc) =
        with_index(|ix| ix.latest.get(name).filter(|r| !r.deleted).map(|r| (r.sector, r.size, r.crc)))?
            .ok_or("no such file")?;
    read_raw(sector, size, crc)
}

/// A long file to read piece by piece (step 1749); None for a short one.
pub fn far(name: &str) -> Option<crate::blockdev::Far> {
    let found = with_index(|ix| ix.latest.get(name).filter(|r| !r.deleted).map(|r| (r.sector, r.size)));
    let (sector, size) = found.ok()??;
    if size <= WHOLE {
        return None;
    }
    let p = crate::blockdev::Part { dev: crate::blockdev::Dev::Dh0, start: 0, len: u64::MAX };
    let mut f = crate::blockdev::Far::new(p, size);
    f.add(Some(sector * SECTOR as u64), size);
    Some(f)
}

/// FSCHECK (step 339): every file's bytes read and checked against its
/// CRC-32. Returns (files checked with a CRC, files without one, damaged
/// names, old copies the disk still holds).
pub fn check() -> Result<(usize, usize, Vec<String>, usize), &'static str> {
    let files: Vec<(String, u64, u64, Option<u32>)> = with_index(|ix| {
        ix.latest.values().filter(|r| !r.deleted).map(|r| (r.name.clone(), r.sector, r.size, r.crc)).collect()
    })?;
    let old = with_index(|ix| ix.headers - ix.latest.len())?;
    let (mut good, mut plain, mut bad) = (0, 0, Vec::new());
    for (name, sector, size, crc) in files {
        match read_raw(sector, size, crc) {
            Ok(_) if crc.is_some() => good += 1,
            Ok(_) => plain += 1,
            Err(_) => bad.push(name),
        }
    }
    Ok((good, plain, bad, old))
}

/// What `FSCHECK` says (kernel call 28, `which` 19).
pub fn check_text() -> String {
    use core::fmt::Write;
    let mut t = String::new();
    if virtio_blk::sectors().is_none() {
        t.push_str("FSCHECK: no Neo disk (DH0: is in memory or absent).\n");
        return t;
    }
    match check() {
        Ok((good, plain, bad, old)) => {
            let _ = writeln!(t, "FSCHECK DH0: {} files checked against their CRC-32, all whole.", good);
            if !bad.is_empty() {
                t.clear();
                let _ = writeln!(t, "FSCHECK DH0: {} of {} files are damaged:", bad.len(), good + bad.len());
                for name in &bad {
                    let _ = writeln!(t, "  {}", name);
                }
            }
            if plain > 0 {
                let _ = writeln!(
                    t,
                    "{} older files have no checksum yet (written before step 339); the next write gives them one.",
                    plain
                );
            }
            let _ = writeln!(t, "{} old copies are kept (nothing is written over; the tidy-up pass comes later).", old);
        }
        Err(e) => {
            let _ = writeln!(t, "FSCHECK: the disk could not be read: {}.", e);
        }
    }
    t
}

/// How often the disk's headers were read (the index is kept between).
pub fn scans() -> u64 {
    SCANS.load(core::sync::atomic::Ordering::Relaxed)
}

/// Bytes of the disk that are still free for new files.
pub fn free_bytes() -> Result<u64, &'static str> {
    let total = virtio_blk::sectors().ok_or("no disk")?;
    let end = with_index(|ix| ix.end)?;
    // A header and the end marker are needed besides the data.
    Ok(total.saturating_sub(end + 3) * SECTOR as u64)
}

/// Bytes of the disk its files take now (with their headers and the end
/// marker): `free_bytes` and this add up to the whole disk or partition.
pub fn used_bytes() -> Result<u64, &'static str> {
    let total = virtio_blk::sectors().ok_or("no disk")?;
    let end = with_index(|ix| ix.end)?;
    Ok((end + 3).min(total) * SECTOR as u64)
}

/// A ustar header for a regular file.
pub(crate) fn header(name: &str, size: u64, mode: u64, crc: Option<u32>) -> [u8; SECTOR] {
    let mut h = [0u8; SECTOR];
    h[..name.len()].copy_from_slice(name.as_bytes());
    if let Some(c) = crc {
        // The group name (32 bytes): "neo-crc32:" and eight hex digits.
        let mut g = [0u8; 18];
        g[..10].copy_from_slice(CRC_MARK);
        for (i, d) in g[10..].iter_mut().enumerate() {
            *d = b"0123456789abcdef"[(c >> (28 - 4 * i) & 0xF) as usize];
        }
        h[297..315].copy_from_slice(&g);
    }
    let put = |h: &mut [u8; SECTOR], at: usize, len: usize, v: u64| {
        // Octal digits, zero padded, ending in a NUL.
        let mut v = v;
        for i in (0..len - 1).rev() {
            h[at + i] = b'0' + (v & 7) as u8;
            v >>= 3;
        }
    };
    put(&mut h, 100, 8, mode);
    put(&mut h, 108, 8, 0); // uid
    put(&mut h, 116, 8, 0); // gid
    put(&mut h, 124, 12, size);
    put(&mut h, 136, 12, crate::clock::unix_seconds()); // modification time, from the machine's clock
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    // The checksum counts its own field as spaces; it is written as six
    // octal digits, a NUL and a space.
    let sum: u64 = h.iter().enumerate().map(|(i, &b)| if (148..156).contains(&i) { 32 } else { b as u64 }).sum();
    put(&mut h, 148, 7, sum);
    h[155] = b' ';
    h
}

/// Only one writer at a time (reading the headers and appending must not
/// interleave).
static WRITER: SpinLock<()> = SpinLock::new(());

fn check_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty() || name.len() > MAX_NAME {
        return Err("bad file name length");
    }
    if name.starts_with('/') || name.ends_with('/') || name.contains("//") || name.contains('\0') {
        return Err("bad file name");
    }
    if name.split('/').any(|p| p == "." || p == "..") {
        return Err("bad file name");
    }
    Ok(())
}

/// Appends `data` to the disk as `name`; an earlier file of that name is
/// hidden by it. The programs in `bin/` are kept: they cannot be replaced.
pub fn write_file(name: &str, data: &[u8]) -> Result<(), &'static str> {
    check_name(name)?;
    if name.starts_with("bin/") {
        return Err("bin/ is kept as it is");
    }
    if data.len() > MAX_FILE {
        return Err("file too large");
    }
    append(name, data, 0o644)
}

/// Deletes a file: appends the mark that hides it.
pub fn delete_file(name: &str) -> Result<(), &'static str> {
    check_name(name)?;
    if name.starts_with("bin/") {
        return Err("bin/ is kept as it is");
    }
    if !with_index(|ix| ix.latest.get(name).is_some_and(|r| !r.deleted))? {
        return Err("no such file");
    }
    append(name, &[], 0)
}

fn append(name: &str, data: &[u8], mode: u64) -> Result<(), &'static str> {
    if !virtio_blk::writable() {
        return Err("the disk is read-only");
    }
    let _only_one = WRITER.lock();
    let total = virtio_blk::sectors().ok_or("no disk")?;
    let end = with_index(|ix| ix.end)?;
    // Whatever happens next, the headers are read again afterwards.
    forget_index();
    let body = data.len().div_ceil(SECTOR) as u64;
    // The header, the data, and a sector of zeros to end the archive.
    if end + 1 + body + 1 > total {
        return Err("the disk is full");
    }
    // 1. The data. 2. The new end of the archive (a zero sector, and a
    // second one when there is room, as tar likes). 3. The header, which
    // makes the file exist.
    let mut at = end + 1;
    for chunk in data.chunks(8 * SECTOR) {
        let mut padded = [0u8; 8 * SECTOR];
        padded[..chunk.len()].copy_from_slice(chunk);
        dh0_write(at, &padded[..chunk.len().next_multiple_of(SECTOR)])?;
        at += chunk.len().div_ceil(SECTOR) as u64;
    }
    let zeros = [0u8; 2 * SECTOR];
    let marker = if at + 2 <= total { 2 } else { 1 };
    dh0_write(at, &zeros[..marker * SECTOR])?;
    let crc = (mode != 0).then(|| crc32(data));
    dh0_write(end, &header(name, data.len() as u64, mode, crc))?;
    forget_index();
    Ok(())
}
