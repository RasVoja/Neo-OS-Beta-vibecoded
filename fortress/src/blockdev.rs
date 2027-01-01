//! Disks as bytes, with a cache (step 341), and their partitions (step 344).
//!
//! Every disk Neo reads goes through here: the first disk (`DH0:`, virtio
//! or NVMe) and USB sticks (step 526). A file system asks for bytes at an
//! offset; this module turns that into whole blocks, keeps the 4 KiB
//! pieces it read in a cache (sized at start from free memory: 1/64 of
//! it, between 1 and 64 MiB), reads ahead (up to 64 KiB when the next
//! pieces are not cached yet), and groups a write into one call to the
//! disk. Writes go through to the disk at once (write-through), so pulling
//! a stick out loses nothing that was said to be written.
//!
//! `partitions` reads an MBR or GPT partition table and tells what file
//! system each partition holds (or the whole disk, for a stick formatted
//! without a table).
//!
//! Inspired by: the Amiga's `AddBuffers` (AmigaOS 1.x, 1985), the Unix
//! buffer cache (1970s), Linux readahead (2002), and the GUID Partition
//! Table (UEFI, 2000s).

use crate::sync::SpinLock;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// A disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dev {
    /// The first disk (virtio or NVMe), 512-byte sectors.
    Dh0,
    /// A USB stick, by the id it keeps while it is plugged in.
    #[cfg(target_arch = "x86_64")]
    Usb(u64),
    /// The PC's NVMe disk when DH0: is not on it (it holds another
    /// system): read only, for MOUNT and DH1:.
    #[cfg(target_arch = "x86_64")]
    Nvme,
    /// Another namespace of the NVMe controller (step 301): a disk of its
    /// own, read only.
    #[cfg(target_arch = "x86_64")]
    NvmeNs(u32),
    /// A SATA disk on an AHCI controller (step 684), by its number: read
    /// only, like the NVMe disk.
    #[cfg(target_arch = "x86_64")]
    Sata(u8),
    /// Another NVMe drive (a DATA disk), by its number in `DISKS`: read
    /// only, for DH2:.
    #[cfg(target_arch = "x86_64")]
    NvmeDrive(u8),
}

const PIECE: usize = 4096;
/// Pieces read at once when the next ones are not in the cache: 16 unless
/// `TUNE` measured something better for this disk (step 1480).
pub static AHEAD: AtomicUsize = AtomicUsize::new(PLAIN_AHEAD);
pub const PLAIN_AHEAD: usize = 16;
/// Most pieces in one read (1 MiB).
const MOST: usize = 256;

pub static HITS: AtomicU64 = AtomicU64::new(0);
pub static MISSES: AtomicU64 = AtomicU64::new(0);
/// Time of the last long read (16 pieces), in microseconds: the disk's speed.
pub static AHEAD_US: AtomicU64 = AtomicU64::new(0);

struct Cache {
    /// (disk, piece number) -> (bytes, last used).
    pieces: BTreeMap<(Dev, u64), (alloc::boxed::Box<[u8; PIECE]>, u64)>,
    /// When each piece was last used -> which one, so the oldest is found at
    /// once (step 1480; before, every new piece looked through them all).
    order: BTreeMap<u64, (Dev, u64)>,
    clock: u64,
    max: usize,
}

static CACHE: SpinLock<Option<Cache>> = SpinLock::new(None);

/// How many pieces the cache holds at most, from free memory.
fn cache_max() -> usize {
    let free = crate::mem::frame::free_frames() as u64 * 4096;
    ((free / 64).clamp(1 << 20, 64 << 20) / PIECE as u64) as usize
}

fn with_cache<R>(f: impl FnOnce(&mut Cache) -> R) -> R {
    let mut c = CACHE.lock();
    let c =
        c.get_or_insert_with(|| Cache { pieces: BTreeMap::new(), order: BTreeMap::new(), clock: 0, max: cache_max() });
    f(c)
}

impl Cache {
    fn get(&mut self, key: (Dev, u64)) -> Option<&[u8; PIECE]> {
        self.clock += 1;
        let now = self.clock;
        let order = &mut self.order;
        self.pieces.get_mut(&key).map(|(b, used)| {
            order.remove(used);
            order.insert(now, key);
            *used = now;
            &**b
        })
    }
    fn put(&mut self, key: (Dev, u64), data: &[u8]) {
        self.clock += 1;
        if let Some((_, used)) = self.pieces.get(&key) {
            self.order.remove(used);
        } else if self.pieces.len() >= self.max {
            // Drop the one used longest ago.
            if let Some((_, old)) = self.order.pop_first() {
                self.pieces.remove(&old);
            }
        }
        let mut b = alloc::boxed::Box::new([0u8; PIECE]);
        b[..data.len()].copy_from_slice(data);
        self.pieces.insert(key, (b, self.clock));
        self.order.insert(self.clock, key);
    }
}

/// Forgets what the cache holds of `dev` (it went away or changed).
pub fn forget(dev: Dev) {
    with_cache(|c| {
        c.pieces.retain(|k, _| k.0 != dev);
        c.order.retain(|_, k| k.0 != dev);
    });
}

/// The cache: (pieces held, most pieces, hits, misses).
pub fn cache_stats() -> (usize, usize, u64, u64) {
    let (n, max) = with_cache(|c| (c.pieces.len(), c.max));
    (n, max, HITS.load(Ordering::Relaxed), MISSES.load(Ordering::Relaxed))
}

/// Bytes per block and blocks of `dev`.
pub fn geometry(dev: Dev) -> Result<(u32, u64), &'static str> {
    match dev {
        Dev::Dh0 => Ok((512, crate::virtio_blk::sectors().ok_or("no disk")?)),
        #[cfg(target_arch = "x86_64")]
        Dev::Usb(id) => {
            let i = crate::usbstore::find(id).ok_or("the stick was pulled out")?;
            let (_, _, blocks, block, _, _) = crate::usbstore::info(i).ok_or("the stick was pulled out")?;
            Ok((block, blocks))
        }
        #[cfg(target_arch = "x86_64")]
        Dev::Nvme => Ok((512, crate::nvme::sectors().ok_or("no NVMe disk")?)),
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeNs(n) => Ok((512, crate::nvme::ns_sectors(n).ok_or("no such namespace")?)),
        #[cfg(target_arch = "x86_64")]
        Dev::Sata(i) => Ok((512, crate::ahci::sectors(i as usize).ok_or("no such SATA disk")?)),
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeDrive(n) => Ok((512, crate::nvme::drive_sectors(n).ok_or("no such NVMe drive")?)),
    }
}

pub fn writable(dev: Dev) -> bool {
    match dev {
        Dev::Dh0 => crate::virtio_blk::writable(),
        #[cfg(target_arch = "x86_64")]
        Dev::Usb(id) => crate::usbstore::find(id).and_then(crate::usbstore::info).is_some_and(|i| !i.4),
        #[cfg(target_arch = "x86_64")]
        Dev::Nvme | Dev::NvmeNs(_) | Dev::Sata(_) | Dev::NvmeDrive(_) => false,
    }
}

fn raw_read(dev: Dev, block: u64, buf: &mut [u8]) -> Result<(), &'static str> {
    match dev {
        // The whole transfer in one call (step 1480): an NVMe disk then works
        // on several pieces at once.
        Dev::Dh0 => crate::virtio_blk::read(block, buf),
        #[cfg(target_arch = "x86_64")]
        Dev::Usb(id) => crate::usbstore::read(crate::usbstore::find(id).ok_or("the stick was pulled out")?, block, buf),
        #[cfg(target_arch = "x86_64")]
        Dev::Nvme => crate::nvme::read(block, buf).unwrap_or(Err("no NVMe disk")),
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeNs(n) => crate::nvme::read_ns(n, block, buf),
        #[cfg(target_arch = "x86_64")]
        Dev::Sata(i) => crate::ahci::read(i as usize, block, buf),
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeDrive(n) => crate::nvme::read_drive(n, block, buf),
    }
}

fn raw_write(dev: Dev, block: u64, buf: &[u8]) -> Result<(), &'static str> {
    match dev {
        Dev::Dh0 => crate::virtio_blk::write(block, buf),
        #[cfg(target_arch = "x86_64")]
        Dev::Usb(id) => {
            crate::usbstore::write(crate::usbstore::find(id).ok_or("the stick was pulled out")?, block, buf)
        }
        // The PC's own disk is written only by the Installer (steps 674
        // to 680), and only where its plan says: the partition tables, the
        // new Neo partition and the EFI partition.
        #[cfg(target_arch = "x86_64")]
        Dev::Nvme | Dev::Sata(_) => {
            if !allowed(dev, block * 512, block * 512 + buf.len() as u64) {
                return Err("the disk is read-only");
            }
            match dev {
                Dev::Sata(i) => crate::ahci::write_any(i as usize, block, buf),
                _ => crate::nvme::write_any(block, buf),
            }
        }
        #[cfg(target_arch = "x86_64")]
        Dev::NvmeNs(_) | Dev::NvmeDrive(_) => Err("the disk is read-only"),
    }
}

/// Byte ranges of the PC's own disk the Installer may write while it works
/// (empty otherwise: the disk is read only).
static INSTALL_ALLOW: SpinLock<Vec<(Dev, u64, u64)>> = SpinLock::new(Vec::new());

/// Opens these byte ranges of one of the PC's disks (NVMe or SATA) for the
/// Installer; an empty list closes them again.
pub fn install_allow(dev: Dev, ranges: &[(u64, u64)]) {
    let mut a = INSTALL_ALLOW.lock();
    a.clear();
    a.extend(ranges.iter().map(|&(s, e)| (dev, s, e)));
}

#[cfg(target_arch = "x86_64")]
fn allowed(dev: Dev, a: u64, b: u64) -> bool {
    INSTALL_ALLOW.lock().iter().any(|&(d, s, e)| d == dev && s <= a && b <= e)
}

fn micros() -> u64 {
    #[cfg(target_arch = "x86_64")]
    return crate::arch::boot_us().unwrap_or(0);
    #[cfg(not(target_arch = "x86_64"))]
    0
}

/// Reads pieces `first..first+n` from the disk into the cache (the last
/// piece of a disk may be short: zeros after the end).
fn fill(dev: Dev, first: u64, n: usize) -> Result<(), &'static str> {
    let (bs, blocks) = geometry(dev)?;
    let bs = bs as u64;
    let start = first * PIECE as u64 / bs;
    if start >= blocks {
        return Err("past the end of the disk");
    }
    let want = (n * PIECE) as u64 / bs;
    let count = want.min(blocks - start).max(1);
    let mut buf = alloc::vec![0u8; (count * bs) as usize];
    let t0 = micros();
    raw_read(dev, start, &mut buf)?;
    if n == PLAIN_AHEAD {
        AHEAD_US.store(micros().saturating_sub(t0).max(1), Ordering::Relaxed);
    }
    with_cache(|c| {
        for (i, piece) in buf.chunks(PIECE).enumerate() {
            c.put((dev, first + i as u64), piece);
        }
    });
    Ok(())
}

/// Reads `buf.len()` bytes at byte `offset` of `dev`, through the cache.
pub fn read_bytes(dev: Dev, offset: u64, buf: &mut [u8]) -> Result<(), &'static str> {
    let mut done = 0;
    while done < buf.len() {
        let at = offset + done as u64;
        let piece = at / PIECE as u64;
        let within = (at % PIECE as u64) as usize;
        let n = (PIECE - within).min(buf.len() - done);
        let hit = with_cache(|c| {
            c.get((dev, piece)).map(|p| buf[done..done + n].copy_from_slice(&p[within..within + n])).is_some()
        });
        if hit {
            HITS.fetch_add(1, Ordering::Relaxed);
            done += n;
            continue;
        }
        MISSES.fetch_add(1, Ordering::Relaxed);
        // Read ahead while the following pieces are not cached (and the
        // reader wants them, up to 1 MiB, or AHEAD pieces).
        let wanted = (buf.len() - done + within).div_ceil(PIECE);
        let most = AHEAD.load(Ordering::Relaxed).max(wanted).clamp(1, MOST);
        let mut k = 1;
        while k < most && with_cache(|c| !c.pieces.contains_key(&(dev, piece + k as u64))) {
            k += 1;
        }
        fill(dev, piece, k)?;
    }
    Ok(())
}

/// Writes `data` at byte `offset` of `dev`: whole blocks in one call to
/// the disk, the partial ones at the edges read first; the cache keeps the
/// new bytes.
pub fn write_bytes(dev: Dev, offset: u64, data: &[u8]) -> Result<(), &'static str> {
    if data.is_empty() {
        return Ok(());
    }
    let (bs, blocks) = geometry(dev)?;
    let bs = bs as u64;
    let a = offset / bs * bs;
    let b = (offset + data.len() as u64).div_ceil(bs) * bs;
    if b / bs > blocks {
        return Err("past the end of the disk");
    }
    let mut buf = alloc::vec![0u8; (b - a) as usize];
    if a != offset {
        read_bytes(dev, a, &mut buf[..bs as usize])?;
    }
    if b != offset + data.len() as u64 && (b - a > bs || a == offset) {
        let len = buf.len();
        read_bytes(dev, b - bs, &mut buf[len - bs as usize..])?;
    }
    let skip = (offset - a) as usize;
    buf[skip..skip + data.len()].copy_from_slice(data);
    raw_write(dev, a / bs, &buf)?;
    // Keep the cache in step: pieces it holds get the new bytes.
    with_cache(|c| {
        let first = a / PIECE as u64;
        let last = (b - 1) / PIECE as u64;
        for piece in first..=last {
            if let Some((p, _)) = c.pieces.get_mut(&(dev, piece)) {
                let p_start = piece * PIECE as u64;
                let from = p_start.max(a);
                let to = (p_start + PIECE as u64).min(b);
                p[(from - p_start) as usize..(to - p_start) as usize]
                    .copy_from_slice(&buf[(from - a) as usize..(to - a) as usize]);
            }
        }
    });
    Ok(())
}

/// `TUNE TEST DISK` (step 1480): MB/s of `total` bytes read from `dev`,
/// past the cache, `pieces` at a time, spread over the disk.
pub fn time_reads(dev: Dev, pieces: usize, total: usize) -> Result<u64, &'static str> {
    let (bs, blocks) = geometry(dev)?;
    let len = pieces * PIECE;
    let mut buf = alloc::vec![0u8; len];
    let step = (len / bs as usize) as u64;
    let places = (blocks / step).max(1);
    let n = (total / len).max(1) as u64;
    let t0 = micros();
    for k in 0..n {
        // In runs of eight, as a file lies, then somewhere else.
        let at = (k / 8 * 7919 * 8 + k % 8) % places;
        raw_read(dev, at * step, &mut buf)?;
    }
    Ok(n * len as u64 / micros().saturating_sub(t0).max(1))
}

/// A partition (or a whole disk): bytes `start..start+len` of `dev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub dev: Dev,
    pub start: u64,
    pub len: u64,
}

impl Part {
    pub fn read(&self, offset: u64, buf: &mut [u8]) -> Result<(), &'static str> {
        if offset + buf.len() as u64 > self.len {
            return Err("past the end of the partition");
        }
        read_bytes(self.dev, self.start + offset, buf)
    }
    pub fn write(&self, offset: u64, data: &[u8]) -> Result<(), &'static str> {
        if offset + data.len() as u64 > self.len {
            return Err("past the end of the partition");
        }
        write_bytes(self.dev, self.start + offset, data)
    }
    pub fn read_vec(&self, offset: u64, len: usize) -> Result<Vec<u8>, &'static str> {
        let mut v = alloc::vec![0u8; len];
        self.read(offset, &mut v)?;
        Ok(v)
    }
}

/// A long file that is read piece by piece, as a program asks for it
/// (step 1749): where its bytes lie on the device. `None` is a hole of
/// zeros. Opening a two-hour tape costs no memory this way.
pub struct Far {
    dev: Dev,
    /// Where in the file a run starts, where on the device, how long.
    runs: Vec<(u64, Option<u64>, u64)>,
    pub size: u64,
}

impl Far {
    pub fn new(p: Part, size: u64) -> Far {
        Far { dev: p.dev, runs: Vec::new(), size }
    }
    /// The next run, `at` counted from the start of the device.
    pub fn add(&mut self, at: Option<u64>, len: u64) {
        let from = self.runs.last().map_or(0, |r| r.0 + r.2);
        if let (Some(r), Some(a)) = (self.runs.last_mut(), at) {
            if r.1.is_some_and(|b| b + r.2 == a) {
                r.2 += len;
                return;
            }
        }
        self.runs.push((from, at, len));
    }
    /// Whether the runs hold the whole file.
    pub fn whole(self) -> Result<Far, &'static str> {
        if self.runs.last().map_or(0, |r| r.0 + r.2) < self.size {
            return Err("the file's runs are shorter than its size");
        }
        Ok(self)
    }
    /// Fills `buf` from byte `at`; how many bytes there were.
    pub fn read(&self, at: u64, buf: &mut [u8]) -> Result<usize, &'static str> {
        let n = (buf.len() as u64).min(self.size.saturating_sub(at)) as usize;
        let mut k = self.runs.partition_point(|r| r.0 + r.2 <= at);
        let mut done = 0;
        while done < n {
            let &(from, on, len) = self.runs.get(k).ok_or("past the end of the file")?;
            let off = at + done as u64 - from;
            let part = ((len - off) as usize).min(n - done);
            match on {
                Some(b) => read_bytes(self.dev, b + off, &mut buf[done..done + part])?,
                None => buf[done..done + part].fill(0),
            }
            done += part;
            k += 1;
        }
        Ok(n)
    }
}

/// What a partition holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fs {
    Fat,
    Exfat,
    Ntfs,
    Ext,
    Btrfs,
    Iso9660,
    Apfs,
    HfsPlus,
    /// A Neo disk (the tar log of DH0:).
    Neo,
    Swap,
    Unknown,
}

impl Fs {
    pub fn name(self) -> &'static str {
        match self {
            Fs::Fat => "FAT",
            Fs::Exfat => "exFAT",
            Fs::Ntfs => "NTFS",
            Fs::Ext => "ext2/3/4",
            Fs::Btrfs => "btrfs",
            Fs::Iso9660 => "ISO 9660",
            Fs::Apfs => "APFS",
            Fs::HfsPlus => "HFS+",
            Fs::Neo => "Neo disk",
            Fs::Swap => "Linux swap",
            Fs::Unknown => "unknown",
        }
    }
    /// Whether Neo has a handler for it (step 343).
    pub fn handled(self) -> bool {
        matches!(self, Fs::Fat | Fs::Exfat | Fs::Ntfs)
    }
}

/// Looks at the first bytes of a partition and names its file system.
pub fn identify(p: &Part) -> Fs {
    let mut b = [0u8; 4096];
    if p.len < 4096 || p.read(0, &mut b).is_err() {
        return Fs::Unknown;
    }
    if &b[3..11] == b"EXFAT   " {
        return Fs::Exfat;
    }
    if &b[3..11] == b"NTFS    " {
        return Fs::Ntfs;
    }
    if &b[257..262] == b"ustar" {
        return Fs::Neo;
    }
    if &b[4086..4096] == b"SWAPSPACE2" {
        return Fs::Swap;
    }
    if &b[32..36] == b"NXSB" {
        return Fs::Apfs;
    }
    if &b[1024..1026] == b"H+" || &b[1024..1026] == b"HX" {
        return Fs::HfsPlus;
    }
    if u16::from_le_bytes([b[1024 + 56], b[1024 + 57]]) == 0xEF53 {
        return Fs::Ext;
    }
    if crate::fat::looks_like_fat(&b[..512]) {
        return Fs::Fat;
    }
    let mut more = [0u8; 8];
    if p.len > 0x10048 && p.read(0x10040, &mut more).is_ok() && &more == b"_BHRfS_M" {
        return Fs::Btrfs;
    }
    let mut cd = [0u8; 6];
    if p.len > 32774 && p.read(32769, &mut cd[..5]).is_ok() && &cd[..5] == b"CD001" {
        return Fs::Iso9660;
    }
    Fs::Unknown
}

/// One partition found on a disk.
#[derive(Clone, Debug)]
pub struct Found {
    /// 1, 2, ... in the table's order (0: the whole disk, no table).
    pub number: u32,
    pub part: Part,
    pub fs: Fs,
    /// The table's name for it ("Microsoft basic data", "EFI system", ...).
    pub kind: String,
}

/// Names for a few GPT type GUIDs (first 4 bytes, little-endian) and MBR types.
fn gpt_kind(t: &[u8]) -> &'static str {
    match u32::from_le_bytes([t[0], t[1], t[2], t[3]]) {
        0xC12A7328 => "EFI system",
        0xE3C9E316 => "Microsoft reserved",
        0xEBD0A0A2 => "Microsoft basic data",
        0xDE94BBA4 => "Windows recovery",
        0x0FC63DAF => "Linux data",
        0x0657FD6D => "Linux swap",
        0x4F68BCE3 => "Linux root (x86-64)",
        0x7C3457EF => "Apple APFS",
        0x48465300 => "Apple HFS+",
        // Neo's own partition (step 674): B0C8A6E2-6E65-4F00-8A1B-4E424F534C54.
        0xB0C8A6E2 => "Neo",
        _ => "other",
    }
}

fn mbr_kind(t: u8) -> &'static str {
    match t {
        0x01 | 0x04 | 0x06 | 0x0B | 0x0C | 0x0E => "FAT",
        0x07 => "NTFS or exFAT",
        0x83 => "Linux",
        0x82 => "Linux swap",
        0xEF => "EFI system",
        0x27 => "Windows recovery",
        _ => "other",
    }
}

/// The partitions of `dev`: from its GPT or MBR, or the whole disk when
/// it has neither (a "superfloppy" stick).
pub fn partitions(dev: Dev) -> Result<Vec<Found>, &'static str> {
    let (bs, blocks) = geometry(dev)?;
    let bs = bs as u64;
    let whole = Part { dev, start: 0, len: blocks * bs };
    let mut mbr = [0u8; 512];
    read_bytes(dev, 0, &mut mbr)?;
    let mut out = Vec::new();
    let signed = mbr[510] == 0x55 && mbr[511] == 0xAA;
    // A FAT or exFAT boot sector at block 0 also ends in 55 AA: no table.
    let fs0 = identify(&whole);
    if !signed || matches!(fs0, Fs::Fat | Fs::Exfat | Fs::Ntfs | Fs::Neo) {
        out.push(Found { number: 0, part: whole, fs: fs0, kind: String::from("whole disk") });
        return Ok(out);
    }
    let entries: Vec<&[u8]> = (0..4).map(|i| &mbr[446 + 16 * i..462 + 16 * i]).collect();
    if entries.iter().any(|e| e[4] == 0xEE) {
        let mut h = [0u8; 92];
        read_bytes(dev, bs, &mut h)?;
        if &h[0..8] != b"EFI PART" {
            return Err("GPT header missing");
        }
        let lba = u64::from_le_bytes(h[72..80].try_into().unwrap_or([0; 8]));
        let count = u32::from_le_bytes(h[80..84].try_into().unwrap_or([0; 4])).min(256);
        let size = u32::from_le_bytes(h[84..88].try_into().unwrap_or([0; 4])) as usize;
        if !(128..=512).contains(&size) {
            return Err("odd GPT entry size");
        }
        let mut table = alloc::vec![0u8; count as usize * size];
        read_bytes(dev, lba * bs, &mut table)?;
        for (i, e) in table.chunks(size).enumerate() {
            if e[..16].iter().all(|&b| b == 0) {
                continue;
            }
            let first = u64::from_le_bytes(e[32..40].try_into().unwrap_or([0; 8]));
            let last = u64::from_le_bytes(e[40..48].try_into().unwrap_or([0; 8]));
            if last < first || last >= blocks {
                continue;
            }
            let part = Part { dev, start: first * bs, len: (last - first + 1) * bs };
            out.push(Found { number: i as u32 + 1, part, fs: identify(&part), kind: String::from(gpt_kind(e)) });
        }
        return Ok(out);
    }
    for (i, e) in entries.iter().enumerate() {
        let t = e[4];
        let first = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as u64;
        let n = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as u64;
        if t == 0 || n == 0 || first + n > blocks {
            continue;
        }
        if matches!(t, 0x05 | 0x0F | 0x85) {
            out.push(Found {
                number: i as u32 + 1,
                part: Part { dev, start: first * bs, len: n * bs },
                fs: Fs::Unknown,
                kind: String::from("extended (not read yet)"),
            });
            continue;
        }
        let part = Part { dev, start: first * bs, len: n * bs };
        out.push(Found { number: i as u32 + 1, part, fs: identify(&part), kind: String::from(mbr_kind(t)) });
    }
    Ok(out)
}
