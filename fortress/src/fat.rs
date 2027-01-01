//! FAT12, FAT16 and FAT32, read and write (step 527), with long file
//! names (VFAT), on any partition from blockdev.rs.
//!
//! This is the file system of almost every USB stick under 32 GB, of SD
//! cards and of the EFI system partition, so a file Neo writes here opens
//! on Windows, macOS, Linux, phones and TVs.
//!
//! - Reading: the boot sector's BIOS Parameter Block says where the FATs,
//!   the root directory and the clusters are; a file is its cluster chain.
//! - Writing: a file written again gets new clusters (the old chain is
//!   freed after the new one is in place), a new name gets long-name
//!   entries and a unique 8.3 short name (`RECORD~1.QOI`), directories in
//!   the path are made as needed. Both FATs are written. On FAT32 the free
//!   count in FSInfo is marked unknown, so Windows counts again.
//! - The order of writes keeps a pulled-out stick consistent as far as
//!   FAT allows: data first, then the FAT chain, then the directory entry.
//!
//! Inspired by: MS-DOS FAT (1977 to 1996), VFAT long names (Windows 95,
//! 1995), the Amiga's CrossDOS (1989), which read PC disks on an Amiga.

use crate::blockdev::Part;
use alloc::string::String;
use alloc::vec::Vec;

/// Whether a 512-byte boot sector looks like FAT's.
pub fn looks_like_fat(b: &[u8]) -> bool {
    if b.len() < 512 || b[510] != 0x55 || b[511] != 0xAA {
        return false;
    }
    let bps = u16::from_le_bytes([b[11], b[12]]);
    let spc = b[13];
    let reserved = u16::from_le_bytes([b[14], b[15]]);
    let fats = b[16];
    matches!(bps, 512 | 1024 | 2048 | 4096) && spc.is_power_of_two() && reserved > 0 && matches!(fats, 1 | 2)
}

/// One file or directory found.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub cluster: u32,
    pub size: u32,
    /// Seconds since 1970.
    pub mtime: u64,
    /// Where its short entry is (byte offset in the directory), and how
    /// many long-name entries come before it.
    at: usize,
    lfn: usize,
    short: [u8; 11],
}

/// A directory: the root of FAT12/16 (a fixed area) or a cluster chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dir {
    FixedRoot,
    Chain(u32),
}

pub struct Fat {
    p: Part,
    pub bits: u32,
    cluster_bytes: u64,
    fat_start: u64,
    fat_bytes: u64,
    fats: u32,
    root_start: u64,
    root_entries: u32,
    root_cluster: u32,
    data_start: u64,
    pub clusters: u32,
    fsinfo: Option<u64>,
    fsinfo_marked: bool,
    next_free: u32,
    free: Option<u32>,
    pub label: String,
}

const EOC: u32 = 0x0FFF_FFF8;

fn le16(b: &[u8], i: usize) -> u32 {
    u16::from_le_bytes([b[i], b[i + 1]]) as u32
}
fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// FAT date and time to seconds since 1970.
pub fn fat_time(date: u32, time: u32) -> u64 {
    if date == 0 {
        return 0;
    }
    crate::clock::to_unix(
        1980 + (date >> 9) as i64,
        ((date >> 5) & 15).max(1) as i64,
        (date & 31).max(1) as i64,
        (time >> 11) as i64,
        ((time >> 5) & 63) as i64,
        ((time & 31) * 2) as i64,
    )
}

/// Now, as a FAT (date, time).
pub fn fat_now() -> (u16, u16) {
    let (y, mo, d, h, mi, s) = crate::clock::from_unix(crate::clock::unix_seconds());
    let y = y.clamp(1980, 2107);
    (((y - 1980) << 9 | mo << 5 | d) as u16, (h << 11 | mi << 5 | s / 2) as u16)
}

/// Text from UTF-16 (invalid units become '?').
pub fn from_utf16(units: &[u16]) -> String {
    char::decode_utf16(units.iter().copied()).map(|r| r.unwrap_or('?')).collect()
}

/// Case-blind comparison for file names (ASCII and the common letters).
pub fn same_name(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}

/// Makes an empty FAT32 file system on `p` (step 686, the Installer's new
/// EFI partition): 4 KiB clusters, two FATs, FSInfo and a backup boot
/// sector, the root folder in cluster 2. Writes only inside `p`.
pub fn format32(p: Part, label: &[u8; 11], serial: u32) -> Result<(), &'static str> {
    let total = p.len / 512;
    let spc: u64 = 8;
    let reserved: u64 = 32;
    // The FAT's size (Microsoft's FAT32 formula).
    let fat = (total - reserved).div_ceil((256 * spc + 2) / 2);
    let clusters = (total - reserved - 2 * fat) / spc;
    if !(65525..0x0FFF_FFF5).contains(&clusters) {
        return Err("the partition's size does not fit FAT32");
    }
    // Zeros over the reserved sectors, both FATs and the root cluster.
    let span = (reserved + 2 * fat + spc) * 512;
    let zeros = alloc::vec![0u8; 64 * 1024];
    let mut at = 0;
    while at < span {
        let n = (span - at).min(zeros.len() as u64) as usize;
        p.write(at, &zeros[..n])?;
        at += n as u64;
    }
    let mut b = [0u8; 512];
    b[0..3].copy_from_slice(&[0xEB, 0x58, 0x90]);
    b[3..11].copy_from_slice(b"NEOBOING");
    b[11..13].copy_from_slice(&512u16.to_le_bytes());
    b[13] = spc as u8;
    b[14..16].copy_from_slice(&(reserved as u16).to_le_bytes());
    b[16] = 2;
    b[21] = 0xF8;
    b[24..26].copy_from_slice(&63u16.to_le_bytes());
    b[26..28].copy_from_slice(&255u16.to_le_bytes());
    b[28..32].copy_from_slice(&((p.start / 512) as u32).to_le_bytes());
    b[32..36].copy_from_slice(&(total as u32).to_le_bytes());
    b[36..40].copy_from_slice(&(fat as u32).to_le_bytes());
    b[44..48].copy_from_slice(&2u32.to_le_bytes());
    b[48..50].copy_from_slice(&1u16.to_le_bytes());
    b[50..52].copy_from_slice(&6u16.to_le_bytes());
    b[64] = 0x80;
    b[66] = 0x29;
    b[67..71].copy_from_slice(&serial.to_le_bytes());
    b[71..82].copy_from_slice(label);
    b[82..90].copy_from_slice(b"FAT32   ");
    b[510] = 0x55;
    b[511] = 0xAA;
    let mut info = [0u8; 512];
    info[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes());
    info[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes());
    info[488..492].copy_from_slice(&((clusters - 1) as u32).to_le_bytes());
    info[492..496].copy_from_slice(&3u32.to_le_bytes());
    info[508..512].copy_from_slice(&0xAA55_0000u32.to_le_bytes());
    for base in [0u64, 6] {
        p.write(base * 512, &b)?;
        p.write((base + 1) * 512, &info)?;
    }
    // FAT entries 0 and 1, and cluster 2 (the root folder) ends its chain.
    let mut first = [0u8; 12];
    first[0..4].copy_from_slice(&0x0FFF_FFF8u32.to_le_bytes());
    first[4..8].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
    first[8..12].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
    p.write(reserved * 512, &first)?;
    p.write((reserved + fat) * 512, &first)?;
    // The volume label as the root folder's first entry.
    let mut l = [0u8; 32];
    l[..11].copy_from_slice(label);
    l[11] = 0x08;
    p.write((reserved + 2 * fat) * 512, &l)?;
    Ok(())
}

impl Fat {
    pub fn mount(p: Part) -> Result<Fat, &'static str> {
        let b = p.read_vec(0, 512)?;
        if !looks_like_fat(&b) {
            return Err("not a FAT file system");
        }
        let bps = le16(&b, 11) as u64;
        let spc = b[13] as u64;
        let reserved = le16(&b, 14) as u64;
        let fats = b[16] as u32;
        let root_entries = le16(&b, 17);
        let total16 = le16(&b, 19) as u64;
        let fat16 = le16(&b, 22) as u64;
        let total32 = le32(&b, 32) as u64;
        let fat32 = le32(&b, 36) as u64;
        let fat_sectors = if fat16 != 0 { fat16 } else { fat32 };
        let total = if total16 != 0 { total16 } else { total32 };
        let root_sectors = (root_entries as u64 * 32).div_ceil(bps);
        let data_sector = reserved + fats as u64 * fat_sectors + root_sectors;
        if fat_sectors == 0 || total <= data_sector {
            return Err("damaged FAT boot sector");
        }
        let clusters = ((total - data_sector) / spc) as u32;
        let bits = if clusters < 4085 {
            12
        } else if clusters < 65525 {
            16
        } else {
            32
        };
        let (root_cluster, fsinfo, label_at) = if bits == 32 {
            let fsinfo = le16(&b, 48) as u64;
            (le32(&b, 44), (fsinfo != 0 && fsinfo != 0xFFFF).then_some(fsinfo * bps), 71)
        } else {
            (0, None, 43)
        };
        let label = String::from(core::str::from_utf8(&b[label_at..label_at + 11]).unwrap_or("").trim());
        let mut fat = Fat {
            p,
            bits,
            cluster_bytes: bps * spc,
            fat_start: reserved * bps,
            fat_bytes: fat_sectors * bps,
            fats,
            root_start: (reserved + fats as u64 * fat_sectors) * bps,
            root_entries,
            root_cluster,
            data_start: data_sector * bps,
            clusters,
            fsinfo,
            fsinfo_marked: false,
            next_free: 2,
            free: None,
            label,
        };
        // The volume label in the root directory wins over the boot sector's.
        if let Ok(raw) = fat.dir_bytes(fat.root()) {
            for e in raw.chunks(32) {
                if e[0] == 0 {
                    break;
                }
                if e[0] != 0xE5 && e[11] & 0x08 != 0 && e[11] != 0x0F {
                    fat.label = String::from(core::str::from_utf8(&e[..11]).unwrap_or("").trim());
                }
            }
        }
        if fat.label == "NO NAME" {
            fat.label.clear();
        }
        Ok(fat)
    }

    fn root(&self) -> Dir {
        if self.bits == 32 {
            Dir::Chain(self.root_cluster)
        } else {
            Dir::FixedRoot
        }
    }

    fn cluster_at(&self, c: u32) -> u64 {
        self.data_start + (c as u64 - 2) * self.cluster_bytes
    }

    /// The FAT entry of cluster `c`.
    fn get(&self, c: u32) -> Result<u32, &'static str> {
        match self.bits {
            12 => {
                let at = self.fat_start + c as u64 * 3 / 2;
                let mut b = [0u8; 2];
                self.p.read(at, &mut b)?;
                let v = u16::from_le_bytes(b) as u32;
                Ok(if c & 1 == 1 { v >> 4 } else { v & 0xFFF })
            }
            16 => {
                let mut b = [0u8; 2];
                self.p.read(self.fat_start + c as u64 * 2, &mut b)?;
                Ok(u16::from_le_bytes(b) as u32)
            }
            _ => {
                let mut b = [0u8; 4];
                self.p.read(self.fat_start + c as u64 * 4, &mut b)?;
                Ok(u32::from_le_bytes(b) & 0x0FFF_FFFF)
            }
        }
    }

    fn is_end(&self, v: u32) -> bool {
        match self.bits {
            12 => v >= 0xFF8,
            16 => v >= 0xFFF8,
            _ => v >= EOC,
        }
    }

    /// Sets the FAT entry of cluster `c` in every FAT copy.
    fn set(&mut self, c: u32, v: u32) -> Result<(), &'static str> {
        for k in 0..self.fats as u64 {
            let base = self.fat_start + k * self.fat_bytes;
            match self.bits {
                12 => {
                    let at = base + c as u64 * 3 / 2;
                    let mut b = [0u8; 2];
                    self.p.read(at, &mut b)?;
                    let old = u16::from_le_bytes(b);
                    let v = (v & 0xFFF) as u16;
                    let new = if c & 1 == 1 { (old & 0x000F) | v << 4 } else { (old & 0xF000) | v };
                    self.p.write(at, &new.to_le_bytes())?;
                }
                16 => self.p.write(base + c as u64 * 2, &(v as u16).to_le_bytes())?,
                _ => {
                    let at = base + c as u64 * 4;
                    let mut b = [0u8; 4];
                    self.p.read(at, &mut b)?;
                    let keep = u32::from_le_bytes(b) & 0xF000_0000;
                    self.p.write(at, &(keep | (v & 0x0FFF_FFFF)).to_le_bytes())?;
                }
            }
        }
        Ok(())
    }

    /// Sets many FAT entries at once: on FAT16 and FAT32 the entries that
    /// sit close together are written as one piece of each FAT copy (a
    /// 300 KB file on 512-byte clusters is 600 entries, and one write
    /// each would take a USB stick seconds).
    fn set_many(&mut self, mut changes: Vec<(u32, u32)>) -> Result<(), &'static str> {
        if self.bits == 12 {
            for (c, v) in changes {
                self.set(c, v)?;
            }
            return Ok(());
        }
        changes.sort_unstable();
        let size = (self.bits / 8) as u64;
        let mut i = 0;
        while i < changes.len() {
            let mut j = i + 1;
            while j < changes.len() && (changes[j].0 - changes[i].0) as u64 * size < 64 * 1024 {
                j += 1;
            }
            let (first, last) = (changes[i].0 as u64, changes[j - 1].0 as u64);
            let len = ((last - first + 1) * size) as usize;
            for k in 0..self.fats as u64 {
                let at = self.fat_start + k * self.fat_bytes + first * size;
                let mut b = self.p.read_vec(at, len)?;
                for &(c, v) in &changes[i..j] {
                    let o = ((c as u64 - first) * size) as usize;
                    if self.bits == 16 {
                        b[o..o + 2].copy_from_slice(&(v as u16).to_le_bytes());
                    } else {
                        let keep = le32(&b, o) & 0xF000_0000;
                        b[o..o + 4].copy_from_slice(&(keep | (v & 0x0FFF_FFFF)).to_le_bytes());
                    }
                }
                self.p.write(at, &b)?;
            }
            i = j;
        }
        Ok(())
    }

    fn end_mark(&self) -> u32 {
        match self.bits {
            12 => 0xFFF,
            16 => 0xFFFF,
            _ => 0x0FFF_FFFF,
        }
    }

    /// The clusters of a chain starting at `c`.
    fn chain(&self, mut c: u32) -> Result<Vec<u32>, &'static str> {
        let mut out = Vec::new();
        while c >= 2 && c < self.clusters + 2 {
            out.push(c);
            if out.len() > self.clusters as usize {
                return Err("a cluster chain loops");
            }
            let next = self.get(c)?;
            if self.is_end(next) {
                break;
            }
            c = next;
        }
        Ok(out)
    }

    /// The raw bytes of a directory.
    fn dir_bytes(&self, d: Dir) -> Result<Vec<u8>, &'static str> {
        match d {
            Dir::FixedRoot => self.p.read_vec(self.root_start, self.root_entries as usize * 32),
            Dir::Chain(c) => {
                let mut out = Vec::new();
                for c in self.chain(c)? {
                    out.extend_from_slice(&self.p.read_vec(self.cluster_at(c), self.cluster_bytes as usize)?);
                }
                Ok(out)
            }
        }
    }

    /// Where byte `at` of directory `d` is on the partition.
    fn dir_place(&self, d: Dir, at: usize) -> Result<u64, &'static str> {
        match d {
            Dir::FixedRoot => Ok(self.root_start + at as u64),
            Dir::Chain(c) => {
                let chain = self.chain(c)?;
                let k = at / self.cluster_bytes as usize;
                let c = *chain.get(k).ok_or("past the end of a directory")?;
                Ok(self.cluster_at(c) + (at % self.cluster_bytes as usize) as u64)
            }
        }
    }

    /// The entries of a directory, with their long names.
    fn entries(&self, d: Dir) -> Result<Vec<Entry>, &'static str> {
        let raw = self.dir_bytes(d)?;
        let mut out = Vec::new();
        let mut long: Vec<u16> = Vec::new();
        let mut lfn = 0;
        for (i, e) in raw.chunks(32).enumerate() {
            if e[0] == 0 {
                break;
            }
            if e[0] == 0xE5 {
                long.clear();
                lfn = 0;
                continue;
            }
            if e[11] == 0x0F {
                if e[0] & 0x40 != 0 {
                    long.clear();
                    lfn = 0;
                }
                let mut part = Vec::new();
                for k in (1..11).step_by(2).chain((14..26).step_by(2)).chain((28..32).step_by(2)) {
                    part.push(u16::from_le_bytes([e[k], e[k + 1]]));
                }
                // Pieces come last first: put this one in front.
                let mut joined = part;
                joined.extend_from_slice(&long);
                long = joined;
                lfn += 1;
                continue;
            }
            if e[11] & 0x08 != 0 {
                long.clear();
                lfn = 0;
                continue; // the volume label
            }
            let mut short = [0u8; 11];
            short.copy_from_slice(&e[..11]);
            let name = if !long.is_empty() {
                let end = long.iter().position(|&u| u == 0 || u == 0xFFFF).unwrap_or(long.len());
                from_utf16(&long[..end])
            } else {
                let base = core::str::from_utf8(&e[..8]).unwrap_or("?").trim_end();
                let ext = core::str::from_utf8(&e[8..11]).unwrap_or("").trim_end();
                // Windows NT keeps lower case 8.3 names in byte 12.
                let base = if e[12] & 0x08 != 0 { base.to_lowercase() } else { String::from(base) };
                let ext = if e[12] & 0x10 != 0 { ext.to_lowercase() } else { String::from(ext) };
                let mut n = base;
                if n.starts_with('\u{5}') {
                    n.replace_range(0..1, "\u{E5}");
                }
                if !ext.is_empty() {
                    n.push('.');
                    n.push_str(&ext);
                }
                n
            };
            let cluster = le16(e, 26) | if self.bits == 32 { le16(e, 20) << 16 } else { 0 };
            if name != "." && name != ".." {
                out.push(Entry {
                    name,
                    dir: e[11] & 0x10 != 0,
                    cluster,
                    size: le32(e, 28),
                    mtime: fat_time(le16(e, 24), le16(e, 22)),
                    at: i * 32,
                    lfn,
                    short,
                });
            }
            long.clear();
            lfn = 0;
        }
        Ok(out)
    }

    /// Every file under the root (directories end in "/"), at most `max`.
    pub fn list(&self, max: usize) -> Result<Vec<(String, u64, u64)>, &'static str> {
        let mut out = Vec::new();
        let mut todo = alloc::vec![(String::new(), self.root(), 0)];
        while let Some((prefix, d, depth)) = todo.pop() {
            let mut subdirs = Vec::new();
            for e in self.entries(d)? {
                if out.len() >= max {
                    return Ok(out);
                }
                let path = alloc::format!("{}{}", prefix, e.name);
                if e.dir {
                    out.push((alloc::format!("{}/", path), 0, e.mtime));
                    if depth < 16 && e.cluster >= 2 {
                        subdirs.push((alloc::format!("{}/", path), Dir::Chain(e.cluster), depth + 1));
                    }
                } else {
                    out.push((path, e.size as u64, e.mtime));
                }
            }
            todo.extend(subdirs.into_iter().rev());
        }
        Ok(out)
    }

    /// The directory a path's parent names, and the entry, if there is one.
    fn find(&self, path: &str) -> Result<(Dir, Option<Entry>), &'static str> {
        let mut d = self.root();
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let Some((last, dirs)) = parts.split_last() else { return Err("no name") };
        for part in dirs {
            let e =
                self.entries(d)?.into_iter().find(|e| e.dir && same_name(&e.name, part)).ok_or("no such directory")?;
            d = if e.cluster == 0 { self.root() } else { Dir::Chain(e.cluster) };
        }
        let e = self.entries(d)?.into_iter().find(|e| same_name(&e.name, last));
        Ok((d, e))
    }

    pub fn read_file(&self, path: &str, max: usize) -> Result<Vec<u8>, &'static str> {
        let (_, e) = self.find(path)?;
        let e = e.filter(|e| !e.dir).ok_or("no such file")?;
        if e.size as usize > max {
            return Err("file too large");
        }
        let mut out = Vec::with_capacity(e.size as usize);
        let mut left = e.size as usize;
        let chain = self.chain(e.cluster)?;
        // Runs of clusters next to each other are read in one go.
        let mut i = 0;
        while left > 0 && i < chain.len() {
            let mut j = i + 1;
            while j < chain.len() && chain[j] == chain[j - 1] + 1 && (j - i) * (self.cluster_bytes as usize) < left {
                j += 1;
            }
            let n = ((j - i) * self.cluster_bytes as usize).min(left);
            out.extend_from_slice(&self.p.read_vec(self.cluster_at(chain[i]), n)?);
            left -= n;
            i = j;
        }
        if left > 0 {
            return Err("the file's chain is shorter than its size");
        }
        Ok(out)
    }

    /// A file longer than `least` to read piece by piece (step 1749).
    pub fn far(&self, path: &str, least: u64) -> Option<crate::blockdev::Far> {
        let e = self.find(path).ok()?.1.filter(|e| !e.dir && e.size as u64 > least)?;
        let mut f = crate::blockdev::Far::new(self.p, e.size as u64);
        for c in self.chain(e.cluster).ok()? {
            f.add(Some(self.p.start + self.cluster_at(c)), self.cluster_bytes as u64);
        }
        f.whole().ok()
    }

    pub fn mtime(&self, path: &str) -> Option<u64> {
        self.find(path).ok()?.1.map(|e| e.mtime)
    }

    /// Free clusters (counted once, then kept up to date).
    pub fn free_clusters(&mut self) -> Result<u32, &'static str> {
        if let Some(f) = self.free {
            return Ok(f);
        }
        let mut free = 0;
        if self.bits == 32 {
            // Read the FAT in large pieces: on a 32 GB stick it is 4 MB.
            let total = (self.clusters as u64 + 2) * 4;
            let mut at = 0u64;
            while at < total {
                let n = (total - at).min(64 * 1024) as usize;
                let b = self.p.read_vec(self.fat_start + at, n)?;
                for (k, e) in b.chunks(4).enumerate() {
                    let c = (at / 4) as usize + k;
                    if c >= 2 && le32(e, 0) & 0x0FFF_FFFF == 0 {
                        free += 1;
                    }
                }
                at += n as u64;
            }
        } else {
            for c in 2..self.clusters + 2 {
                if self.get(c)? == 0 {
                    free += 1;
                }
            }
        }
        self.free = Some(free);
        Ok(free)
    }

    pub fn free_bytes(&mut self) -> u64 {
        self.free_clusters().unwrap_or(0) as u64 * self.cluster_bytes
    }

    /// Takes `n` free clusters (runs next to each other when it can),
    /// chained and ended; returns them in order.
    fn allocate(&mut self, n: usize) -> Result<Vec<u32>, &'static str> {
        if n == 0 {
            return Ok(Vec::new());
        }
        if (self.free_clusters()? as usize) < n {
            return Err("the disk is full");
        }
        let mut got = Vec::with_capacity(n);
        let total = self.clusters + 2;
        let mut c = self.next_free.clamp(2, total - 1);
        let mut looked = 0;
        while got.len() < n && looked < self.clusters {
            // FAT16 and FAT32: a piece of the FAT at a time.
            if self.bits != 12 {
                let size = (self.bits / 8) as u64;
                let count = (4096 / size as u32).min(total - c);
                let b = self.p.read_vec(self.fat_start + c as u64 * size, (count as u64 * size) as usize)?;
                for k in 0..count {
                    let v =
                        if size == 2 { le16(&b, (2 * k) as usize) } else { le32(&b, (4 * k) as usize) & 0x0FFF_FFFF };
                    if v == 0 && got.len() < n {
                        got.push(c + k);
                    }
                }
                looked += count;
                c = if c + count >= total { 2 } else { c + count };
                continue;
            }
            if self.get(c)? == 0 {
                got.push(c);
            }
            c = if c + 1 >= total { 2 } else { c + 1 };
            looked += 1;
        }
        if got.len() < n {
            return Err("the disk is full");
        }
        let end = self.end_mark();
        let links = (0..n).map(|k| (got[k], if k + 1 < n { got[k + 1] } else { end })).collect();
        self.set_many(links)?;
        self.next_free = c;
        self.free = self.free.map(|f| f - n as u32);
        self.mark_fsinfo()?;
        Ok(got)
    }

    fn free_chain(&mut self, first: u32) -> Result<(), &'static str> {
        if first < 2 {
            return Ok(());
        }
        let chain = self.chain(first)?;
        self.set_many(chain.iter().map(|&c| (c, 0)).collect())?;
        self.free = self.free.map(|f| f + chain.len() as u32);
        self.mark_fsinfo()
    }

    /// FAT32 keeps a free count in FSInfo: mark it unknown once, so other
    /// systems count again instead of trusting a stale number.
    fn mark_fsinfo(&mut self) -> Result<(), &'static str> {
        if let (Some(at), false) = (self.fsinfo, self.fsinfo_marked) {
            let mut b = [0u8; 4];
            self.p.read(at, &mut b)?;
            if &b == b"RRaA" {
                self.p.write(at + 488, &[0xFF; 8])?;
            }
            self.fsinfo_marked = true;
        }
        Ok(())
    }

    /// Writes `data` to clusters `chain`, runs in one go.
    fn write_clusters(&self, chain: &[u32], data: &[u8]) -> Result<(), &'static str> {
        let cb = self.cluster_bytes as usize;
        let mut i = 0;
        while i < chain.len() {
            let mut j = i + 1;
            while j < chain.len() && chain[j] == chain[j - 1] + 1 && (j - i) * cb < 64 * 1024 {
                j += 1;
            }
            let from = i * cb;
            let to = (j * cb).min(data.len());
            if from < to {
                let mut piece = data[from..to].to_vec();
                // The last cluster is padded with zeros.
                piece.resize((j - i) * cb, 0);
                self.p.write(self.cluster_at(chain[i]), &piece)?;
            }
            i = j;
        }
        Ok(())
    }

    /// The 8.3 name for `name`, unique among `taken`.
    fn short_name(name: &str, taken: &[[u8; 11]]) -> ([u8; 11], bool) {
        let clean = |s: &str| -> Vec<u8> {
            s.chars()
                .filter(|c| !matches!(c, ' ' | '.'))
                .map(|c| {
                    let c = c.to_ascii_uppercase();
                    if c.is_ascii_alphanumeric() || "$%'-_@~`!(){}^#&".contains(c) {
                        c as u8
                    } else {
                        b'_'
                    }
                })
                .collect()
        };
        let (base, ext) = match name.rfind('.') {
            Some(i) if i > 0 => (&name[..i], &name[i + 1..]),
            _ => (name, ""),
        };
        let (b, e) = (clean(base), clean(ext));
        let mut short = [b' '; 11];
        let exact = !b.is_empty()
            && b.len() <= 8
            && e.len() <= 3
            && name.chars().all(|c| c.is_ascii() && !c.is_ascii_lowercase())
            && name.matches('.').count() <= 1
            && !name.contains(' ');
        for (k, &c) in e.iter().take(3).enumerate() {
            short[8 + k] = c;
        }
        if exact {
            short[..b.len()].copy_from_slice(&b);
            if !taken.contains(&short) {
                return (short, false);
            }
        }
        for n in 1..1_000_000u32 {
            let tail = alloc::format!("~{}", n);
            let keep = (8 - tail.len()).min(b.len().max(1));
            let mut s = short;
            s[..8].fill(b' ');
            for (k, &c) in b.iter().take(keep).enumerate() {
                s[k] = c;
            }
            if b.is_empty() {
                s[0] = b'_';
            }
            let at = keep.max(1);
            s[at..at + tail.len()].copy_from_slice(tail.as_bytes());
            if !taken.contains(&s) {
                return (s, true);
            }
        }
        (short, true)
    }

    fn checksum(short: &[u8; 11]) -> u8 {
        short.iter().fold(0u8, |sum, &b| (sum >> 1 | (sum & 1) << 7).wrapping_add(b))
    }

    /// Finds `n` free entries in a row in directory `d`, growing it by a
    /// cluster when it is full (not the fixed root of FAT12/16).
    fn free_slots(&mut self, d: Dir, n: usize) -> Result<usize, &'static str> {
        let raw = self.dir_bytes(d)?;
        let mut run = 0;
        for (i, e) in raw.chunks(32).enumerate() {
            if e[0] == 0 || e[0] == 0xE5 {
                run += 1;
                if run == n {
                    return Ok((i + 1 - n) * 32);
                }
            } else {
                run = 0;
            }
        }
        let Dir::Chain(first) = d else { return Err("the root directory is full") };
        let last = *self.chain(first)?.last().ok_or("empty directory")?;
        let new = self.allocate(1)?[0];
        self.p.write(self.cluster_at(new), &alloc::vec![0u8; self.cluster_bytes as usize])?;
        self.set(last, new)?;
        Ok((raw.len() / 32 - run) * 32)
    }

    /// Writes the entries for `name` (long-name pieces and the short entry)
    /// into directory `d`.
    fn add_entry(&mut self, d: Dir, name: &str, attr: u8, cluster: u32, size: u32) -> Result<(), &'static str> {
        if name.is_empty() || name.len() > 255 || name.contains(['\\', ':', '*', '?', '"', '<', '>', '|']) {
            return Err("this name cannot be used on a FAT disk");
        }
        let taken: Vec<[u8; 11]> = self.entries(d)?.iter().map(|e| e.short).collect();
        let (short, needs_long) = Self::short_name(name, &taken);
        let units: Vec<u16> = name.encode_utf16().collect();
        let pieces = if needs_long { units.len().div_ceil(13) } else { 0 };
        let at = self.free_slots(d, pieces + 1)?;
        let mut bytes = alloc::vec![0u8; (pieces + 1) * 32];
        let sum = Self::checksum(&short);
        for k in 0..pieces {
            let order = (pieces - k) as u8; // the last piece comes first
            let e = &mut bytes[k * 32..k * 32 + 32];
            e[0] = order | if k == 0 { 0x40 } else { 0 };
            e[11] = 0x0F;
            e[13] = sum;
            let start = (order as usize - 1) * 13;
            let places = (1..11).step_by(2).chain((14..26).step_by(2)).chain((28..32).step_by(2));
            for (j, p) in places.enumerate() {
                let u = match units.get(start + j) {
                    Some(&u) => u,
                    None if start + j == units.len() => 0,
                    None => 0xFFFF,
                };
                e[p..p + 2].copy_from_slice(&u.to_le_bytes());
            }
        }
        let (date, time) = fat_now();
        let e = &mut bytes[pieces * 32..];
        e[..11].copy_from_slice(&short);
        e[11] = attr;
        e[14..16].copy_from_slice(&time.to_le_bytes());
        e[16..18].copy_from_slice(&date.to_le_bytes());
        e[18..20].copy_from_slice(&date.to_le_bytes());
        e[20..22].copy_from_slice(&((cluster >> 16) as u16).to_le_bytes());
        e[22..24].copy_from_slice(&time.to_le_bytes());
        e[24..26].copy_from_slice(&date.to_le_bytes());
        e[26..28].copy_from_slice(&(cluster as u16).to_le_bytes());
        e[28..32].copy_from_slice(&size.to_le_bytes());
        // Entry by entry: they may sit in two clusters.
        for (k, piece) in bytes.chunks(32).enumerate() {
            let place = self.dir_place(d, at + k * 32)?;
            self.p.write(place, piece)?;
        }
        Ok(())
    }

    /// Marks an entry and its long-name pieces deleted.
    fn remove_entry(&mut self, d: Dir, e: &Entry) -> Result<(), &'static str> {
        for k in 0..=e.lfn {
            let place = self.dir_place(d, e.at - k * 32)?;
            self.p.write(place, &[0xE5])?;
        }
        Ok(())
    }

    /// The directory at `path` ("a/b"), made if it is not there.
    fn make_dirs(&mut self, parts: &[&str]) -> Result<Dir, &'static str> {
        let mut d = self.root();
        for part in parts {
            let found = self.entries(d)?.into_iter().find(|e| same_name(&e.name, part));
            d = match found {
                Some(e) if e.dir => {
                    if e.cluster == 0 {
                        self.root()
                    } else {
                        Dir::Chain(e.cluster)
                    }
                }
                Some(_) => return Err("a file has that directory's name"),
                None => {
                    let c = self.allocate(1)?[0];
                    let mut z = alloc::vec![0u8; self.cluster_bytes as usize];
                    let parent = match d {
                        Dir::Chain(p) if p != self.root_cluster => p,
                        _ => 0,
                    };
                    let (date, time) = fat_now();
                    for (k, (name, cl)) in [(b".          ", c), (b"..         ", parent)].iter().enumerate() {
                        let e = &mut z[k * 32..k * 32 + 32];
                        e[..11].copy_from_slice(&name[..]);
                        e[11] = 0x10;
                        e[20..22].copy_from_slice(&((cl >> 16) as u16).to_le_bytes());
                        e[22..24].copy_from_slice(&time.to_le_bytes());
                        e[24..26].copy_from_slice(&date.to_le_bytes());
                        e[26..28].copy_from_slice(&(*cl as u16).to_le_bytes());
                    }
                    self.p.write(self.cluster_at(c), &z)?;
                    self.add_entry(d, part, 0x10, c, 0)?;
                    Dir::Chain(c)
                }
            };
        }
        Ok(d)
    }

    pub fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), &'static str> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let Some((name, dirs)) = parts.split_last() else { return Err("no name") };
        if data.len() > u32::MAX as usize {
            return Err("file too large");
        }
        let d = self.make_dirs(dirs)?;
        let old = self.entries(d)?.into_iter().find(|e| same_name(&e.name, name));
        if old.as_ref().is_some_and(|e| e.dir) {
            return Err("a directory has that name");
        }
        // The data first, in new clusters.
        let n = data.len().div_ceil(self.cluster_bytes as usize);
        let chain = self.allocate(n)?;
        self.write_clusters(&chain, data)?;
        let first = chain.first().copied().unwrap_or(0);
        match old {
            Some(e) => {
                // Point the entry at the new chain, then free the old one.
                let place = self.dir_place(d, e.at)?;
                let (date, time) = fat_now();
                let mut b = self.p.read_vec(place, 32)?;
                b[20..22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
                b[22..24].copy_from_slice(&time.to_le_bytes());
                b[24..26].copy_from_slice(&date.to_le_bytes());
                b[26..28].copy_from_slice(&(first as u16).to_le_bytes());
                b[28..32].copy_from_slice(&(data.len() as u32).to_le_bytes());
                b[11] |= 0x20; // archive
                self.p.write(place, &b)?;
                self.free_chain(e.cluster)
            }
            None => self.add_entry(d, name, 0x20, first, data.len() as u32),
        }
    }

    pub fn delete_file(&mut self, path: &str) -> Result<(), &'static str> {
        let (d, e) = self.find(path)?;
        let e = e.ok_or("no such file")?;
        if e.dir {
            let inside = self.entries(Dir::Chain(e.cluster))?;
            if !inside.is_empty() {
                return Err("the directory is not empty");
            }
        }
        self.remove_entry(d, &e)?;
        self.free_chain(e.cluster)
    }
}
