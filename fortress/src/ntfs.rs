//! NTFS, read only (steps 343 and 344): files from a Windows partition.
//!
//! The boot sector says where the Master File Table is. Every file is a
//! record there (1 KiB, with "fixups" that must be put back before it is
//! read); its name is in a $FILE_NAME attribute and its bytes in $DATA,
//! either inside the record (small files) or as runs of clusters. A
//! directory keeps its children in an index ($I30): the start inside the
//! record ($INDEX_ROOT), the rest in 4 KiB INDX blocks ($INDEX_ALLOCATION),
//! with $BITMAP telling which blocks are in use. Large or fragmented files
//! may have their $DATA in other records, named by an $ATTRIBUTE_LIST.
//!
//! Nothing is ever written: Windows may be hibernated (Fast Startup), and
//! writing then would damage it. Compressed and encrypted files are
//! refused with a reason. Writing comes through the Linux driver domain
//! (ntfs3) later (docs/FILESYSTEM.md).
//!
//! Inspired by: NTFS (Windows NT 3.1, 1993), Linux ntfs3 (2021), and the
//! Amiga's habit of reading every disk it was given (CrossDOS, 1989).

use crate::blockdev::Part;
use crate::fat::{from_utf16, same_name};
use alloc::string::String;
use alloc::vec::Vec;

fn le16(b: &[u8], i: usize) -> usize {
    u16::from_le_bytes([b[i], b[i + 1]]) as usize
}
fn le32(b: &[u8], i: usize) -> usize {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize
}
fn le64(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap_or([0; 8]))
}

/// A run of clusters: (first cluster, how many); None as first is sparse.
type Run = (Option<u64>, u64);

pub struct Ntfs {
    p: Part,
    cluster: u64,
    record: usize,
    index_block: usize,
    /// The MFT's own runs, to find record n.
    mft_runs: Vec<Run>,
    pub label: String,
}

const ROOT: u64 = 5;
const MAX_LIST: usize = 2000;

/// What a file's record says.
struct Record {
    bytes: Vec<u8>,
}

/// NTFS time (100 ns since 1601) to seconds since 1970.
fn nt_time(t: u64) -> u64 {
    (t / 10_000_000).saturating_sub(11_644_473_600)
}

/// Decodes a run list starting at `b[at..]`.
fn runs(b: &[u8], mut at: usize) -> Vec<Run> {
    let mut out = Vec::new();
    let mut lcn: i64 = 0;
    while at < b.len() && b[at] != 0 {
        let h = b[at];
        let (len_size, off_size) = ((h & 15) as usize, (h >> 4) as usize);
        at += 1;
        if at + len_size + off_size > b.len() || len_size == 0 || len_size > 8 || off_size > 8 {
            break;
        }
        let mut len = 0u64;
        for k in 0..len_size {
            len |= (b[at + k] as u64) << (8 * k);
        }
        at += len_size;
        if off_size == 0 {
            out.push((None, len));
        } else {
            let mut off = 0i64;
            for k in 0..off_size {
                off |= (b[at + k] as i64) << (8 * k);
            }
            // Sign-extend.
            let shift = 64 - 8 * off_size as u32;
            off = (off << shift) >> shift;
            lcn += off;
            out.push((Some(lcn as u64), len));
        }
        at += off_size;
    }
    out
}

impl Ntfs {
    pub fn mount(p: Part) -> Result<Ntfs, &'static str> {
        let b = p.read_vec(0, 512)?;
        if &b[3..11] != b"NTFS    " {
            return Err("not NTFS");
        }
        let bps = le16(&b, 11) as u64;
        let spc = b[13] as u64;
        // Above 128 the field is a negative power of two.
        let spc = if spc > 128 { 1u64 << (256 - spc) } else { spc };
        let cluster = bps * spc;
        let size = |v: u8| if (v as i8) < 0 { 1usize << (-(v as i8)) as u32 } else { v as usize * cluster as usize };
        let record = size(b[64]);
        let index_block = size(b[68]);
        if !(512..=65536).contains(&record) || cluster == 0 {
            return Err("damaged NTFS boot sector");
        }
        let mft_lcn = le64(&b, 48);
        let mut n =
            Ntfs { p, cluster, record, index_block, mft_runs: alloc::vec![(Some(mft_lcn), 1)], label: String::new() };
        // Record 0 is the MFT itself: its $DATA runs say where the rest is.
        let r0 = n.record_at(mft_lcn * cluster)?;
        let (runs0, _) = n.data_runs(&r0, 0x80, &[])?.ok_or("the MFT has no data")?;
        n.mft_runs = runs0;
        // Record 3 is $Volume: its $VOLUME_NAME (0x60).
        if let Ok(r3) = n.record(3) {
            if let Some(v) = n.resident(&r3, 0x60, &[]) {
                let units: Vec<u16> =
                    v.chunks(2).filter(|c| c.len() == 2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                n.label = from_utf16(&units);
            }
        }
        Ok(n)
    }

    /// Puts the fixups back in a multi-sector block (a record or INDX).
    fn fixup(b: &mut [u8], magic: &[u8; 4]) -> Result<(), &'static str> {
        if &b[0..4] != magic {
            return Err("damaged NTFS record");
        }
        let at = le16(b, 4);
        let count = le16(b, 6);
        if count == 0 || at + 2 * count > b.len() {
            return Err("damaged NTFS record");
        }
        let check = [b[at], b[at + 1]];
        for k in 1..count {
            let end = k * 512 - 2;
            if end + 2 > b.len() {
                break;
            }
            if b[end..end + 2] != check {
                return Err("torn NTFS record");
            }
            b[end] = b[at + 2 * k];
            b[end + 1] = b[at + 2 * k + 1];
        }
        Ok(())
    }

    fn record_at(&self, offset: u64) -> Result<Record, &'static str> {
        let mut bytes = self.p.read_vec(offset, self.record)?;
        Self::fixup(&mut bytes, b"FILE")?;
        Ok(Record { bytes })
    }

    /// File record number `n`.
    fn record(&self, n: u64) -> Result<Record, &'static str> {
        let at = n * self.record as u64;
        let mut vcn_bytes = 0u64;
        for &(lcn, len) in &self.mft_runs {
            let run_bytes = len * self.cluster;
            if at < vcn_bytes + run_bytes {
                let lcn = lcn.ok_or("sparse MFT")?;
                return self.record_at(lcn * self.cluster + (at - vcn_bytes));
            }
            vcn_bytes += run_bytes;
        }
        Err("no such MFT record")
    }

    /// The attributes of a record: (type, name, offset of the attribute).
    fn attributes(r: &Record) -> Vec<(u32, Vec<u16>, usize)> {
        let b = &r.bytes;
        let mut out = Vec::new();
        let mut at = le16(b, 20);
        while at + 16 <= b.len() {
            let t = le32(b, at) as u32;
            if t == 0xFFFF_FFFF {
                break;
            }
            let len = le32(b, at + 4);
            if len < 16 || at + len > b.len() {
                break;
            }
            let name_len = b[at + 9] as usize;
            let name_at = at + le16(b, at + 10);
            let name: Vec<u16> = (0..name_len)
                .filter_map(|k| (name_at + 2 * k + 2 <= b.len()).then(|| le16(b, name_at + 2 * k) as u16))
                .collect();
            out.push((t, name, at));
            at += len;
        }
        out
    }

    /// The value of a resident attribute of type `t` named `name`.
    fn resident(&self, r: &Record, t: u32, name: &[u16]) -> Option<Vec<u8>> {
        let b = &r.bytes;
        Self::attributes(r).into_iter().find(|(k, n, at)| *k == t && n == name && b[at + 8] == 0).map(|(_, _, at)| {
            let len = le32(b, at + 16);
            let off = le16(b, at + 20);
            b[(at + off).min(b.len())..(at + off + len).min(b.len())].to_vec()
        })
    }

    /// A non-resident attribute's runs and real size; or resident bytes
    /// as a single "run" of None (returned through `data_or_runs`).
    fn data_runs(&self, r: &Record, t: u32, name: &[u16]) -> Result<Option<(Vec<Run>, u64)>, &'static str> {
        let b = &r.bytes;
        let mut found: Vec<(u64, Vec<Run>, u64)> = Vec::new();
        for (k, n, at) in Self::attributes(r) {
            if k != t || n != name || b[at + 8] == 0 {
                continue;
            }
            let flags = le16(b, at + 12);
            if flags & 0x0001 != 0 {
                return Err("the file is compressed (NTFS compression is not read yet)");
            }
            if flags & 0x4000 != 0 {
                return Err("the file is encrypted");
            }
            let start_vcn = le64(b, at + 16);
            let size = le64(b, at + 48);
            found.push((start_vcn, runs(b, at + le16(b, at + 32)), size));
        }
        if found.is_empty() {
            return Ok(None);
        }
        found.sort_by_key(|f| f.0);
        let size = found[0].2;
        Ok(Some((found.into_iter().flat_map(|f| f.1).collect(), size)))
    }

    /// Reads `size` bytes through runs.
    fn read_runs(&self, rs: &[Run], size: u64) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::with_capacity(size as usize);
        for &(lcn, len) in rs {
            if out.len() as u64 >= size {
                break;
            }
            let n = (len * self.cluster).min(size - out.len() as u64) as usize;
            match lcn {
                Some(l) => out.extend_from_slice(&self.p.read_vec(l * self.cluster, n)?),
                None => out.resize(out.len() + n, 0),
            }
        }
        if (out.len() as u64) < size {
            return Err("the file's runs are shorter than its size");
        }
        Ok(out)
    }

    /// The unnamed $DATA of record `n`, at most `max` bytes.
    fn file_data(&self, n: u64, max: usize) -> Result<Vec<u8>, &'static str> {
        let r = self.record(n)?;
        if let Some(v) = self.resident(&r, 0x80, &[]) {
            return Ok(v);
        }
        let (all, size) = self.file_runs(n)?;
        if size as usize > max {
            return Err("file too large");
        }
        self.read_runs(&all, size)
    }

    /// A file longer than `least` to read piece by piece (step 1749).
    pub fn far(&self, path: &str, least: u64) -> Option<crate::blockdev::Far> {
        let n = self.lookup(path).ok().filter(|l| !l.1)?.0;
        if self.resident(&self.record(n).ok()?, 0x80, &[]).is_some() {
            return None;
        }
        let (all, size) = self.file_runs(n).ok().filter(|f| f.1 > least)?;
        let mut f = crate::blockdev::Far::new(self.p, size);
        for (lcn, len) in all {
            f.add(lcn.map(|l| self.p.start + l * self.cluster), len * self.cluster);
        }
        f.whole().ok()
    }

    /// Where the unnamed $DATA of record `n` lies and how long it is. Looks
    /// in the records an $ATTRIBUTE_LIST names when the base record has
    /// none.
    fn file_runs(&self, n: u64) -> Result<(Vec<Run>, u64), &'static str> {
        let r = self.record(n)?;
        let mut all: Vec<Run> = Vec::new();
        let mut size = None;
        if let Some((rs, s)) = self.data_runs(&r, 0x80, &[])? {
            all = rs;
            size = Some(s);
        }
        if size.is_none() {
            // $ATTRIBUTE_LIST (0x20): entries (type, length, ..., record).
            let list = match self.resident(&r, 0x20, &[]) {
                Some(l) => l,
                None => match self.data_runs(&r, 0x20, &[])? {
                    Some((rs, s)) => self.read_runs(&rs, s.min(1 << 20))?,
                    None => return Err("the file has no data"),
                },
            };
            let mut at = 0;
            let mut parts: Vec<(u64, Vec<Run>, u64)> = Vec::new();
            while at + 26 <= list.len() {
                let t = le32(&list, at) as u32;
                let len = le16(&list, at + 4);
                if len == 0 {
                    break;
                }
                if t == 0x80 && list[at + 6] == 0 {
                    let rec = le64(&list, at + 16) & 0xFFFF_FFFF_FFFF;
                    let ext = self.record(rec)?;
                    for (k, nm, a) in Self::attributes(&ext) {
                        if k == 0x80 && nm.is_empty() && ext.bytes[a + 8] != 0 {
                            let b = &ext.bytes;
                            parts.push((le64(b, a + 16), runs(b, a + le16(b, a + 32)), le64(b, a + 48)));
                        }
                    }
                }
                at += len;
            }
            parts.sort_by_key(|p| p.0);
            parts.dedup_by_key(|p| p.0);
            size = parts.iter().find(|p| p.0 == 0).map(|p| p.2);
            all = parts.into_iter().flat_map(|p| p.1).collect();
        }
        Ok((all, size.ok_or("the file has no data")?))
    }

    /// The children of directory record `n`: (name, record, is a directory).
    fn children(&self, n: u64) -> Result<Vec<(String, u64, bool)>, &'static str> {
        let r = self.record(n)?;
        let i30: Vec<u16> = "$I30".encode_utf16().collect();
        let mut out = Vec::new();
        let mut take = |entries: &[u8]| {
            let mut at = 0;
            while at + 16 <= entries.len() {
                let len = le16(entries, at + 8);
                let key_len = le16(entries, at + 10);
                let flags = le16(entries, at + 12);
                if flags & 2 != 0 || len == 0 {
                    break;
                }
                if key_len >= 66 && at + 16 + key_len <= entries.len() {
                    let k = &entries[at + 16..at + 16 + key_len];
                    let name_len = k[64] as usize;
                    let space = k[65];
                    // Namespace 2 is the DOS 8.3 twin of a long name.
                    if space != 2 && 66 + 2 * name_len <= k.len() {
                        let units: Vec<u16> = (0..name_len).map(|j| le16(k, 66 + 2 * j) as u16).collect();
                        let file = le64(entries, at) & 0xFFFF_FFFF_FFFF;
                        let dir = le32(k, 56) & 0x1000_0000 != 0;
                        out.push((from_utf16(&units), file, dir));
                    }
                }
                at += len;
            }
        };
        if let Some(root) = self.resident(&r, 0x90, &i30) {
            if root.len() >= 32 {
                let first = 16 + le32(&root, 16);
                let end = (16 + le32(&root, 20)).min(root.len());
                if first < end {
                    take(&root[first..end]);
                }
            }
        }
        if let Some((rs, size)) = self.data_runs(&r, 0xA0, &i30)? {
            let bitmap = self.resident(&r, 0xB0, &i30).unwrap_or_default();
            let blocks = (size as usize / self.index_block).min(4096);
            let all = self.read_runs(&rs, (blocks * self.index_block) as u64)?;
            for k in 0..blocks {
                if !bitmap.is_empty() && bitmap.get(k / 8).is_none_or(|b| b >> (k % 8) & 1 == 0) {
                    continue;
                }
                let mut blk = all[k * self.index_block..(k + 1) * self.index_block].to_vec();
                if Self::fixup(&mut blk, b"INDX").is_err() {
                    continue;
                }
                let first = 24 + le32(&blk, 24);
                let end = (24 + le32(&blk, 28)).min(blk.len());
                if first < end {
                    take(&blk[first..end]);
                }
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.dedup_by(|a, b| a.1 == b.1);
        Ok(out)
    }

    /// The names in one directory (directories end in "/"), for COMEOVER
    /// WINDOWS (step 1353): a Windows disk's whole listing stops at
    /// MAX_LIST long before `Users/<name>/Documents/`.
    pub fn list_dir(&self, path: &str) -> Result<Vec<String>, &'static str> {
        let (n, dir) = self.lookup(path)?;
        if !dir {
            return Err("not a directory");
        }
        Ok(self
            .children(n)?
            .into_iter()
            .filter(|c| !c.0.starts_with('$') && c.0 != ".")
            .map(|(name, _, d)| if d { alloc::format!("{}/", name) } else { name })
            .collect())
    }

    fn lookup(&self, path: &str) -> Result<(u64, bool), &'static str> {
        let mut n = ROOT;
        let mut dir = true;
        for part in path.split('/').filter(|s| !s.is_empty()) {
            if !dir {
                return Err("no such directory");
            }
            let c = self.children(n)?.into_iter().find(|c| same_name(&c.0, part)).ok_or("no such file")?;
            n = c.1;
            dir = c.2;
        }
        Ok((n, dir))
    }

    /// Files under the root, at most MAX_LIST (a Windows disk has hundreds
    /// of thousands; any path can still be read by its name). Directories
    /// end in "/"; system files ($MFT ...) are left out.
    pub fn list(&self) -> Result<Vec<(String, u64, u64)>, &'static str> {
        let mut out = Vec::new();
        let mut todo = alloc::collections::VecDeque::new();
        todo.push_back((String::new(), ROOT, 0));
        while let Some((prefix, n, depth)) = todo.pop_front() {
            for (name, rec, dir) in self.children(n)? {
                if out.len() >= MAX_LIST {
                    return Ok(out);
                }
                if name.starts_with('$') || name == "." {
                    continue;
                }
                let path = alloc::format!("{}{}", prefix, name);
                if dir {
                    out.push((alloc::format!("{}/", path), 0, 0));
                    if depth < 3 {
                        todo.push_back((alloc::format!("{}/", path), rec, depth + 1));
                    }
                } else {
                    out.push((path, 0, 0));
                }
            }
        }
        Ok(out)
    }

    pub fn read_file(&self, path: &str, max: usize) -> Result<Vec<u8>, &'static str> {
        let (n, dir) = self.lookup(path)?;
        if dir {
            return Err("that is a directory");
        }
        self.file_data(n, max)
    }

    pub fn mtime(&self, path: &str) -> Option<u64> {
        let (n, _) = self.lookup(path).ok()?;
        let r = self.record(n).ok()?;
        let si = self.resident(&r, 0x10, &[])?;
        (si.len() >= 16).then(|| nt_time(le64(&si, 8)))
    }

    /// Free bytes: the $Bitmap file (record 6), one bit a cluster.
    pub fn free_bytes(&self) -> u64 {
        let Ok(bits) = self.file_data(6, 64 << 20) else { return 0 };
        let total = self.p.len / self.cluster;
        let used: u64 = bits.iter().map(|b| b.count_ones() as u64).sum();
        total.saturating_sub(used) * self.cluster
    }
}
