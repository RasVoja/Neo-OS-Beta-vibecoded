//! exFAT, read and write (step 527): the file system of USB sticks and SD
//! cards of 64 GB and more, and of files over 4 GB.
//!
//! - The boot sector says where the FAT, the cluster heap and the root
//!   directory are. The root holds the allocation bitmap (one bit a
//!   cluster), the up-case table (for names compared without case) and
//!   the label.
//! - A file is a set of directory entries: File (0x85), Stream extension
//!   (0xC0) with its size and first cluster, and File name (0xC1) entries
//!   of 15 UTF-16 units each, all under one checksum. Its clusters are
//!   one run ("no FAT chain") or a chain in the FAT.
//! - Writing takes one run of free clusters from the bitmap when it can
//!   (no FAT chain then, as Windows does), otherwise a chain; the name
//!   hash uses the up-case table. A file written again gets a new entry
//!   set after the old one is marked unused and its clusters freed.
//!
//! Inspired by: exFAT (Microsoft, 2006; open specification 2019), and the
//! Amiga's CrossDOS (1989).

use crate::blockdev::Part;
use crate::fat::{from_utf16, same_name};
use alloc::string::String;
use alloc::vec::Vec;

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn le64(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap_or([0; 8]))
}

/// Where a file's bytes are.
#[derive(Clone, Copy, Debug)]
struct Stream {
    first: u32,
    /// Bytes allocated (DataLength) and valid (ValidDataLength).
    len: u64,
    valid: u64,
    contiguous: bool,
}

#[derive(Clone, Debug)]
struct Entry {
    name: String,
    dir: bool,
    stream: Stream,
    mtime: u64,
    /// Byte offset of the File entry in its directory, and entries in the set.
    at: usize,
    count: usize,
}

pub struct Exfat {
    p: Part,
    fat_start: u64,
    heap_start: u64,
    cluster_bytes: u64,
    pub clusters: u32,
    root: Stream,
    bitmap: Vec<u8>,
    bitmap_stream: Stream,
    upcase: Vec<u16>,
    pub label: String,
    next_free: u32,
}

/// exFAT timestamp (DOS date and time in one word) to seconds since 1970.
fn ex_time(t: u32) -> u64 {
    crate::fat::fat_time(t >> 16, t & 0xFFFF)
}

fn ex_now() -> u32 {
    let (d, t) = crate::fat::fat_now();
    (d as u32) << 16 | t as u32
}

impl Exfat {
    pub fn mount(p: Part) -> Result<Exfat, &'static str> {
        let b = p.read_vec(0, 512)?;
        if &b[3..11] != b"EXFAT   " {
            return Err("not exFAT");
        }
        let bps = 1u64 << b[108].min(12);
        let cluster_bytes = bps << b[109].min(25 - b[108].min(12));
        let fat_start = le32(&b, 80) as u64 * bps;
        let heap_start = le32(&b, 88) as u64 * bps;
        let clusters = le32(&b, 92);
        let root_first = le32(&b, 96);
        let mut x = Exfat {
            p,
            fat_start,
            heap_start,
            cluster_bytes,
            clusters,
            root: Stream { first: root_first, len: 0, valid: 0, contiguous: false },
            bitmap: Vec::new(),
            bitmap_stream: Stream { first: 0, len: 0, valid: 0, contiguous: true },
            upcase: Vec::new(),
            label: String::new(),
            next_free: 2,
        };
        let n = x.chain(root_first)?.len() as u64;
        x.root.len = n * cluster_bytes;
        x.root.valid = x.root.len;
        let raw = x.stream_bytes(&x.root, usize::MAX)?;
        let mut upcase = None;
        for e in raw.chunks(32) {
            match e[0] {
                0x81 => {
                    let s = Stream { first: le32(e, 20), len: le64(e, 24), valid: le64(e, 24), contiguous: true };
                    x.bitmap_stream = s;
                }
                0x82 => {
                    upcase = Some(Stream { first: le32(e, 20), len: le64(e, 24), valid: le64(e, 24), contiguous: true })
                }
                0x83 => {
                    let n = (e[1] as usize).min(11);
                    let units: Vec<u16> = (0..n).map(|k| le16(e, 2 + 2 * k)).collect();
                    x.label = from_utf16(&units);
                }
                0 => break,
                _ => {}
            }
        }
        if x.bitmap_stream.first < 2 {
            return Err("exFAT without an allocation bitmap");
        }
        x.bitmap = x.stream_bytes(&x.bitmap_stream, usize::MAX)?;
        // The up-case table: runs of "no change" are stored as FFFF, count.
        x.upcase = (0..=0xFFFFu32).map(|u| u as u16).collect();
        if let Some(s) = upcase {
            let t = x.stream_bytes(&s, 256 * 1024)?;
            let mut u = 0usize;
            let mut k = 0;
            while k + 1 < t.len() && u < 0x10000 {
                let v = le16(&t, k);
                if v == 0xFFFF && k + 3 < t.len() {
                    u += le16(&t, k + 2) as usize;
                    k += 4;
                } else {
                    x.upcase[u] = v;
                    u += 1;
                    k += 2;
                }
            }
        }
        Ok(x)
    }

    fn cluster_at(&self, c: u32) -> u64 {
        self.heap_start + (c as u64 - 2) * self.cluster_bytes
    }

    fn fat_get(&self, c: u32) -> Result<u32, &'static str> {
        let mut b = [0u8; 4];
        self.p.read(self.fat_start + c as u64 * 4, &mut b)?;
        Ok(u32::from_le_bytes(b))
    }

    fn fat_set(&self, c: u32, v: u32) -> Result<(), &'static str> {
        self.p.write(self.fat_start + c as u64 * 4, &v.to_le_bytes())
    }

    fn chain(&self, mut c: u32) -> Result<Vec<u32>, &'static str> {
        let mut out = Vec::new();
        while c >= 2 && c < self.clusters + 2 {
            out.push(c);
            if out.len() > self.clusters as usize {
                return Err("a cluster chain loops");
            }
            c = self.fat_get(c)?;
        }
        Ok(out)
    }

    /// The clusters of a stream, in order.
    fn clusters_of(&self, s: &Stream) -> Result<Vec<u32>, &'static str> {
        if s.first < 2 || s.len == 0 {
            return Ok(Vec::new());
        }
        let n = s.len.div_ceil(self.cluster_bytes) as u32;
        if s.contiguous {
            Ok((s.first..s.first + n).collect())
        } else {
            let mut c = self.chain(s.first)?;
            c.truncate(n as usize);
            Ok(c)
        }
    }

    /// A stream's bytes (its valid part), at most `max`.
    fn stream_bytes(&self, s: &Stream, max: usize) -> Result<Vec<u8>, &'static str> {
        let want = s.valid.min(s.len) as usize;
        if want > max && max != usize::MAX {
            return Err("file too large");
        }
        let clusters = self.clusters_of(s)?;
        let cb = self.cluster_bytes as usize;
        let mut out = Vec::with_capacity(want);
        let mut i = 0;
        while out.len() < want && i < clusters.len() {
            let mut j = i + 1;
            while j < clusters.len() && clusters[j] == clusters[j - 1] + 1 && (j - i) * cb < want - out.len() {
                j += 1;
            }
            let n = ((j - i) * cb).min(want - out.len());
            out.extend_from_slice(&self.p.read_vec(self.cluster_at(clusters[i]), n)?);
            i = j;
        }
        out.resize(s.len.min(want as u64) as usize, 0);
        Ok(out)
    }

    fn entries(&self, dir: &Stream) -> Result<Vec<Entry>, &'static str> {
        let raw = self.stream_bytes(dir, usize::MAX)?;
        let mut out = Vec::new();
        let mut i = 0;
        while i + 32 <= raw.len() {
            let e = &raw[i..i + 32];
            if e[0] == 0 {
                break;
            }
            if e[0] != 0x85 {
                i += 32;
                continue;
            }
            let count = e[1] as usize;
            if count < 2 || i + 32 * (count + 1) > raw.len() {
                i += 32;
                continue;
            }
            let set = &raw[i..i + 32 * (count + 1)];
            let st = &set[32..64];
            if st[0] != 0xC0 {
                i += 32;
                continue;
            }
            let name_len = st[3] as usize;
            let mut units = Vec::new();
            for k in 2..=count {
                let n = &set[32 * k..32 * k + 32];
                if n[0] != 0xC1 {
                    break;
                }
                for j in 0..15 {
                    units.push(le16(n, 2 + 2 * j));
                }
            }
            units.truncate(name_len);
            out.push(Entry {
                name: from_utf16(&units),
                dir: le16(e, 4) & 0x10 != 0,
                stream: Stream {
                    first: le32(st, 20),
                    len: le64(st, 24),
                    valid: le64(st, 8),
                    contiguous: st[1] & 2 != 0,
                },
                mtime: ex_time(le32(e, 12)),
                at: i,
                count: count + 1,
            });
            i += 32 * (count + 1);
        }
        Ok(out)
    }

    pub fn list(&self, max: usize) -> Result<Vec<(String, u64, u64)>, &'static str> {
        let mut out = Vec::new();
        let mut todo = alloc::vec![(String::new(), self.root, 0)];
        while let Some((prefix, d, depth)) = todo.pop() {
            let mut subdirs = Vec::new();
            for e in self.entries(&d)? {
                if out.len() >= max {
                    return Ok(out);
                }
                let path = alloc::format!("{}{}", prefix, e.name);
                if e.dir {
                    out.push((alloc::format!("{}/", path), 0, e.mtime));
                    if depth < 16 {
                        subdirs.push((alloc::format!("{}/", path), e.stream, depth + 1));
                    }
                } else {
                    out.push((path, e.stream.valid, e.mtime));
                }
            }
            todo.extend(subdirs.into_iter().rev());
        }
        Ok(out)
    }

    /// The parent directory of `path` (its stream and, for a subdirectory,
    /// where its own entry is), and the entry named last, if any.
    fn find(&self, path: &str) -> Result<(Stream, Option<Entry>), &'static str> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let Some((last, dirs)) = parts.split_last() else { return Err("no name") };
        let mut d = self.root;
        for part in dirs {
            let e =
                self.entries(&d)?.into_iter().find(|e| e.dir && same_name(&e.name, part)).ok_or("no such directory")?;
            d = e.stream;
        }
        let e = self.entries(&d)?.into_iter().find(|e| same_name(&e.name, last));
        Ok((d, e))
    }

    pub fn read_file(&self, path: &str, max: usize) -> Result<Vec<u8>, &'static str> {
        let (_, e) = self.find(path)?;
        let e = e.filter(|e| !e.dir).ok_or("no such file")?;
        self.stream_bytes(&e.stream, max)
    }

    /// A file longer than `least` to read piece by piece (step 1749).
    pub fn far(&self, path: &str, least: u64) -> Option<crate::blockdev::Far> {
        let s = self.find(path).ok()?.1.filter(|e| !e.dir && e.stream.len > least)?.stream;
        // Only what was written: the rest is not the file's yet.
        let mut f = crate::blockdev::Far::new(self.p, s.valid.min(s.len));
        for c in self.clusters_of(&s).ok()? {
            f.add(Some(self.p.start + self.cluster_at(c)), self.cluster_bytes);
        }
        f.whole().ok()
    }

    pub fn mtime(&self, path: &str) -> Option<u64> {
        self.find(path).ok()?.1.map(|e| e.mtime)
    }

    fn used(&self, c: u32) -> bool {
        let k = (c - 2) as usize;
        self.bitmap.get(k / 8).is_some_and(|b| b >> (k % 8) & 1 != 0)
    }

    pub fn free_bytes(&self) -> u64 {
        let used: u64 = self.bitmap.iter().map(|b| b.count_ones() as u64).sum();
        (self.clusters as u64).saturating_sub(used) * self.cluster_bytes
    }

    /// Marks clusters used or free in the bitmap, on the disk too.
    fn mark(&mut self, clusters: &[u32], on: bool) -> Result<(), &'static str> {
        let mut touched: Vec<usize> = Vec::new();
        for &c in clusters {
            let k = (c - 2) as usize;
            if let Some(b) = self.bitmap.get_mut(k / 8) {
                if on {
                    *b |= 1 << (k % 8);
                } else {
                    *b &= !(1 << (k % 8));
                }
                touched.push(k / 8);
            }
        }
        touched.sort_unstable();
        touched.dedup();
        // The bitmap's bytes are in a run of clusters (always contiguous).
        let base = self.cluster_at(self.bitmap_stream.first);
        let mut i = 0;
        while i < touched.len() {
            let mut j = i + 1;
            while j < touched.len() && touched[j] < touched[i] + 512 {
                j += 1;
            }
            let (from, to) = (touched[i], touched[j - 1] + 1);
            self.p.write(base + from as u64, &self.bitmap[from..to])?;
            i = j;
        }
        Ok(())
    }

    /// Takes `n` clusters: one run if there is one, else any free ones
    /// chained in the FAT. Returns them and whether they are one run.
    fn allocate(&mut self, n: usize) -> Result<(Vec<u32>, bool), &'static str> {
        if n == 0 {
            return Ok((Vec::new(), true));
        }
        let total = self.clusters + 2;
        let mut run_start = 2;
        let mut run = 0;
        let mut c = 2;
        while c < total {
            if self.used(c) {
                run = 0;
                run_start = c + 1;
            } else {
                run += 1;
                if run == n {
                    let got: Vec<u32> = (run_start..run_start + n as u32).collect();
                    self.mark(&got, true)?;
                    return Ok((got, true));
                }
            }
            c += 1;
        }
        let mut got = Vec::new();
        let mut c = self.next_free.max(2);
        for _ in 0..self.clusters {
            if !self.used(c) {
                got.push(c);
                if got.len() == n {
                    break;
                }
            }
            c = if c + 1 >= total { 2 } else { c + 1 };
        }
        if got.len() < n {
            return Err("the disk is full");
        }
        for k in 0..n {
            self.fat_set(got[k], if k + 1 < n { got[k + 1] } else { 0xFFFF_FFFF })?;
        }
        self.mark(&got, true)?;
        self.next_free = c;
        Ok((got, false))
    }

    fn name_hash(&self, units: &[u16]) -> u16 {
        let mut h: u16 = 0;
        for &u in units {
            let u = self.upcase[u as usize];
            for b in u.to_le_bytes() {
                h = (if h & 1 != 0 { 0x8000 } else { 0 }) + (h >> 1) + b as u16;
            }
        }
        h
    }

    fn set_checksum(set: &[u8]) -> u16 {
        let mut c: u16 = 0;
        for (i, &b) in set.iter().enumerate() {
            if i == 2 || i == 3 {
                continue;
            }
            c = (if c & 1 != 0 { 0x8000 } else { 0 }) + (c >> 1) + b as u16;
        }
        c
    }

    /// Where byte `at` of directory `d` is on the partition.
    fn dir_place(&self, d: &Stream, at: usize) -> Result<u64, &'static str> {
        let clusters = self.clusters_of(d)?;
        let c = *clusters.get(at / self.cluster_bytes as usize).ok_or("past the end of a directory")?;
        Ok(self.cluster_at(c) + (at % self.cluster_bytes as usize) as u64)
    }

    fn write_dir(&self, d: &Stream, at: usize, bytes: &[u8]) -> Result<(), &'static str> {
        for (k, e) in bytes.chunks(32).enumerate() {
            self.p.write(self.dir_place(d, at + 32 * k)?, e)?;
        }
        Ok(())
    }

    /// `n` free entries in a row in directory `d`; the root grows by a
    /// cluster when it is full.
    fn free_slots(&mut self, d: &mut Stream, n: usize) -> Result<usize, &'static str> {
        let raw = self.stream_bytes(d, usize::MAX)?;
        let mut run = 0;
        for (i, e) in raw.chunks(32).enumerate() {
            if e[0] & 0x80 == 0 {
                run += 1;
                if run == n {
                    return Ok((i + 1 - n) * 32);
                }
            } else {
                run = 0;
            }
        }
        if d.first != self.root.first {
            return Err("the directory is full");
        }
        let last = *self.chain(d.first)?.last().ok_or("empty directory")?;
        let (new, _) = self.allocate(1)?;
        self.p.write(self.cluster_at(new[0]), &alloc::vec![0u8; self.cluster_bytes as usize])?;
        self.fat_set(new[0], 0xFFFF_FFFF)?;
        self.fat_set(last, new[0])?;
        d.len += self.cluster_bytes;
        d.valid = d.len;
        self.root = *d;
        Ok((raw.len() / 32 - run) * 32)
    }

    /// Writes a new entry set for `name` into directory `d`.
    fn add_set(&mut self, d: &mut Stream, name: &str, dir: bool, s: Stream) -> Result<(), &'static str> {
        let units: Vec<u16> = name.encode_utf16().collect();
        if units.is_empty() || units.len() > 255 || name.contains(['\\', ':', '*', '?', '"', '<', '>', '|']) {
            return Err("this name cannot be used on an exFAT disk");
        }
        let names = units.len().div_ceil(15);
        let count = 2 + names;
        let mut set = alloc::vec![0u8; 32 * count];
        let now = ex_now();
        set[0] = 0x85;
        set[1] = (count - 1) as u8;
        set[4..6].copy_from_slice(&(if dir { 0x10u16 } else { 0x20 }).to_le_bytes());
        for at in [8, 12, 16] {
            set[at..at + 4].copy_from_slice(&now.to_le_bytes());
        }
        let st = &mut set[32..64];
        st[0] = 0xC0;
        st[1] = 1 | if s.contiguous { 2 } else { 0 };
        st[3] = units.len() as u8;
        st[4..6].copy_from_slice(&self.name_hash(&units).to_le_bytes());
        st[8..16].copy_from_slice(&s.valid.to_le_bytes());
        st[20..24].copy_from_slice(&s.first.to_le_bytes());
        st[24..32].copy_from_slice(&s.len.to_le_bytes());
        for k in 0..names {
            let e = &mut set[64 + 32 * k..96 + 32 * k];
            e[0] = 0xC1;
            for j in 0..15 {
                let u = units.get(15 * k + j).copied().unwrap_or(0);
                e[2 + 2 * j..4 + 2 * j].copy_from_slice(&u.to_le_bytes());
            }
        }
        let sum = Self::set_checksum(&set);
        set[2..4].copy_from_slice(&sum.to_le_bytes());
        let at = self.free_slots(d, count)?;
        // The File entry goes last: until then the set is not in use.
        self.write_dir(d, at + 32, &set[32..])?;
        self.write_dir(d, at, &set[..32])
    }

    /// The directory at `parts`, made if it is not there; returns its stream.
    fn make_dirs(&mut self, parts: &[&str]) -> Result<Stream, &'static str> {
        let mut d = self.root;
        for part in parts {
            let found = self.entries(&d)?.into_iter().find(|e| same_name(&e.name, part));
            d = match found {
                Some(e) if e.dir => e.stream,
                Some(_) => return Err("a file has that directory's name"),
                None => {
                    let (c, _) = self.allocate(1)?;
                    self.p.write(self.cluster_at(c[0]), &alloc::vec![0u8; self.cluster_bytes as usize])?;
                    let s =
                        Stream { first: c[0], len: self.cluster_bytes, valid: self.cluster_bytes, contiguous: true };
                    self.add_set(&mut d, part, true, s)?;
                    s
                }
            };
        }
        Ok(d)
    }

    fn remove(&mut self, d: &Stream, e: &Entry) -> Result<(), &'static str> {
        // The File entry first: then the set is no longer in use.
        for k in 0..e.count {
            let place = self.dir_place(d, e.at + 32 * k)?;
            let mut b = [0u8; 1];
            self.p.read(place, &mut b)?;
            self.p.write(place, &[b[0] & 0x7F])?;
        }
        let clusters = self.clusters_of(&e.stream)?;
        self.mark(&clusters, false)
    }

    pub fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), &'static str> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let Some((name, dirs)) = parts.split_last() else { return Err("no name") };
        let mut d = self.make_dirs(dirs)?;
        let old = self.entries(&d)?.into_iter().find(|e| same_name(&e.name, name));
        if old.as_ref().is_some_and(|e| e.dir) {
            return Err("a directory has that name");
        }
        let n = data.len().div_ceil(self.cluster_bytes as usize);
        let (clusters, contiguous) = self.allocate(n)?;
        let cb = self.cluster_bytes as usize;
        let mut i = 0;
        while i < clusters.len() {
            let mut j = i + 1;
            while j < clusters.len() && clusters[j] == clusters[j - 1] + 1 && (j - i) * cb < 64 * 1024 {
                j += 1;
            }
            let mut piece = data[i * cb..(j * cb).min(data.len())].to_vec();
            piece.resize((j - i) * cb, 0);
            self.p.write(self.cluster_at(clusters[i]), &piece)?;
            i = j;
        }
        if let Some(e) = old {
            self.remove(&d, &e)?;
        }
        let first = clusters.first().copied().unwrap_or(0);
        let len = data.len() as u64;
        self.add_set(&mut d, name, false, Stream { first, len, valid: len, contiguous: contiguous || n == 0 })
    }

    pub fn delete_file(&mut self, path: &str) -> Result<(), &'static str> {
        let (d, e) = self.find(path)?;
        let e = e.ok_or("no such file")?;
        if e.dir && !self.entries(&e.stream)?.is_empty() {
            return Err("the directory is not empty");
        }
        self.remove(&d, &e)
    }
}
