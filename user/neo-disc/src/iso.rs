//! Writing an ISO 9660 image with Joliet names (step 869, *images both
//! ways*): a folder becomes a disc image any PC, Mac or burner reads.
//! The ISO 9660 tree has short upper-case names (level 2, for old
//! systems), the Joliet tree the real names (up to 64 letters, Cyrillic
//! and č ć š ž đ included), both pointing at the same file data.
//!
//! Inspired by: mkisofs (Jörg Schilling, 1990s), genisoimage and
//! xorriso (Linux, 2000s), Toast (Astarte and Roxio, Mac, 1990s).

pub const SECTOR: usize = 2048;
pub const MAX_FILES: usize = 128;
pub const MAX_DIRS: usize = 32;
const NAME: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsoProblem {
    TooManyFiles,
    TooManyFolders,
    NameTooLong,
    TooDeep,
    PathTable,
    TooBig,
}

impl IsoProblem {
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            IsoProblem::TooManyFiles => ("najviše 128 fajlova u jednoj slici", "128 files at most in one image"),
            IsoProblem::TooManyFolders => ("najviše 32 fascikle u jednoj slici", "32 folders at most in one image"),
            IsoProblem::NameTooLong => ("ime duže od 64 slova", "a name longer than 64 letters"),
            IsoProblem::TooDeep => ("fascikle dublje od 8 nivoa", "folders deeper than 8 levels"),
            IsoProblem::PathTable => ("previše fascikli za tabelu putanja", "too many folders for the path table"),
            IsoProblem::TooBig => ("slika je veća od mesta za nju", "the image is bigger than the room for it"),
        }
    }
}

#[derive(Clone, Copy)]
struct Dir {
    parent: usize,
    level: u8,
    name: [u8; NAME],
    nlen: usize,
    /// Place in the path table order (1-based), extents and sizes.
    num: usize,
    iso_at: u32,
    iso_size: u32,
    jol_at: u32,
    jol_size: u32,
}

#[derive(Clone, Copy)]
struct File {
    dir: usize,
    name: [u8; NAME],
    nlen: usize,
    size: u32,
    at: u32,
}

pub struct Builder {
    dirs: [Dir; MAX_DIRS],
    nd: usize,
    files: [File; MAX_FILES],
    nf: usize,
    total: u32,
    label: [u8; 32],
    llen: usize,
    /// Seconds since 1970, for the dates in the image.
    time: u64,
}

const EMPTY_DIR: Dir =
    Dir { parent: 0, level: 0, name: [0; NAME], nlen: 0, num: 1, iso_at: 0, iso_size: 0, jol_at: 0, jol_size: 0 };
const EMPTY_FILE: File = File { dir: 0, name: [0; NAME], nlen: 0, size: 0, at: 0 };

/// One letter of an ISO 9660 name: A-Z, 0-9 and `_` (d-characters).
fn d_char(c: char) -> u8 {
    match c {
        'a'..='z' => c as u8 - 32,
        'A'..='Z' | '0'..='9' | '_' => c as u8,
        'č' | 'ć' | 'Č' | 'Ć' => b'C',
        'š' | 'Š' => b'S',
        'ž' | 'Ž' => b'Z',
        'đ' | 'Đ' => b'D',
        _ => b'_',
    }
}

/// The ISO 9660 identifier of a name: `NAME.EXT;1` for files (at most
/// 30 letters with the dot), `NAME` for folders.
fn iso_id(name: &str, file: bool, out: &mut [u8; 40]) -> usize {
    let (base, ext) = match (file, name.rfind('.')) {
        (true, Some(k)) if k > 0 => (&name[..k], &name[k + 1..]),
        _ => (name, ""),
    };
    let mut n = 0;
    let room = if file { 30 - ext.len().min(8) - 1 } else { 31 };
    for c in base.chars() {
        if n == room {
            break;
        }
        out[n] = d_char(c);
        n += 1;
    }
    if file {
        out[n] = b'.';
        n += 1;
        for c in ext.chars().take(8) {
            out[n] = d_char(c);
            n += 1;
        }
        out[n] = b';';
        out[n + 1] = b'1';
        n += 2;
    }
    n
}

/// The Joliet identifier: the name in UCS-2, big-endian (`;1` on files).
fn jol_id(name: &str, file: bool, out: &mut [u8; 140]) -> usize {
    let mut n = 0;
    for c in name.chars().take(64) {
        let u = c as u32;
        let u = if u > 0xFFFF || c == '*' || c == '/' || c == ':' || c == ';' || c == '?' || c == '\\' {
            b'_' as u32
        } else {
            u
        };
        out[n] = (u >> 8) as u8;
        out[n + 1] = u as u8;
        n += 2;
    }
    if file {
        out[n..n + 4].copy_from_slice(&[0, b';', 0, b'1']);
        n += 4;
    }
    n
}

fn both16(b: &mut [u8], v: u16) {
    b[0..2].copy_from_slice(&v.to_le_bytes());
    b[2..4].copy_from_slice(&v.to_be_bytes());
}

fn both32(b: &mut [u8], v: u32) {
    b[0..4].copy_from_slice(&v.to_le_bytes());
    b[4..8].copy_from_slice(&v.to_be_bytes());
}

/// Days since 1970 to a date (proleptic Gregorian).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Seconds since 1970 to year, month, day, hour, minute, second.
pub fn date(t: u64) -> (i64, u32, u32, u32, u32, u32) {
    let (y, m, d) = civil((t / 86_400) as i64);
    let s = t % 86_400;
    (y, m, d, (s / 3600) as u32, (s / 60 % 60) as u32, (s % 60) as u32)
}

impl Builder {
    pub fn new(label: &str, time: u64) -> Builder {
        let mut b = Builder {
            dirs: [EMPTY_DIR; MAX_DIRS],
            nd: 1,
            files: [EMPTY_FILE; MAX_FILES],
            nf: 0,
            total: 0,
            label: [b' '; 32],
            llen: 0,
            time,
        };
        for c in label.chars().take(32) {
            b.label[b.llen] = d_char(c);
            b.llen += 1;
        }
        b
    }

    pub fn files(&self) -> usize {
        self.nf
    }

    pub fn folders(&self) -> usize {
        self.nd - 1
    }

    /// Adds a file, its folders made on the way (`music/side a/x.wav`).
    pub fn add(&mut self, path: &str, size: u32) -> Result<usize, IsoProblem> {
        if self.nf == MAX_FILES {
            return Err(IsoProblem::TooManyFiles);
        }
        let mut dir = 0;
        let mut parts = path.split('/').filter(|p| !p.is_empty()).peekable();
        let mut level = 1u8;
        while let Some(p) = parts.next() {
            if p.len() > NAME {
                return Err(IsoProblem::NameTooLong);
            }
            if parts.peek().is_none() {
                let mut f = EMPTY_FILE;
                f.dir = dir;
                f.name[..p.len()].copy_from_slice(p.as_bytes());
                f.nlen = p.len();
                f.size = size;
                self.files[self.nf] = f;
                self.nf += 1;
                return Ok(self.nf - 1);
            }
            level += 1;
            if level > 8 {
                return Err(IsoProblem::TooDeep);
            }
            dir = match (1..self.nd).find(|&k| {
                let d = &self.dirs[k];
                d.parent == dir && &d.name[..d.nlen] == p.as_bytes()
            }) {
                Some(k) => k,
                None => {
                    if self.nd == MAX_DIRS {
                        return Err(IsoProblem::TooManyFolders);
                    }
                    let mut d = EMPTY_DIR;
                    d.parent = dir;
                    d.level = level;
                    d.name[..p.len()].copy_from_slice(p.as_bytes());
                    d.nlen = p.len();
                    self.dirs[self.nd] = d;
                    self.nd += 1;
                    self.nd - 1
                }
            };
        }
        Err(IsoProblem::NameTooLong)
    }

    fn dname(&self, k: usize) -> &str {
        core::str::from_utf8(&self.dirs[k].name[..self.dirs[k].nlen]).unwrap_or("_")
    }

    fn fname(&self, k: usize) -> &str {
        core::str::from_utf8(&self.files[k].name[..self.files[k].nlen]).unwrap_or("_")
    }

    /// The order of the path table: by level, then the parent's number,
    /// then the ISO name.
    fn order(&self) -> ([usize; MAX_DIRS], usize) {
        let mut ord = [0usize; MAX_DIRS];
        let mut n = 1;
        let mut num = [0usize; MAX_DIRS];
        num[0] = 1;
        for level in 2..=8u8 {
            let start = n;
            for k in 1..self.nd {
                if self.dirs[k].level == level {
                    ord[n] = k;
                    n += 1;
                }
            }
            let slice = &mut ord[start..n];
            // A small insertion sort by (parent number, ISO name).
            for i in 1..slice.len() {
                let mut j = i;
                while j > 0 && self.before(slice[j], slice[j - 1], &num) {
                    slice.swap(j, j - 1);
                    j -= 1;
                }
            }
            for (i, &k) in ord[start..n].iter().enumerate() {
                num[k] = start + i + 1;
            }
        }
        (ord, n)
    }

    fn before(&self, a: usize, b: usize, num: &[usize; MAX_DIRS]) -> bool {
        let (pa, pb) = (num[self.dirs[a].parent], num[self.dirs[b].parent]);
        if pa != pb {
            return pa < pb;
        }
        let (mut x, mut y) = ([0u8; 40], [0u8; 40]);
        let (nx, ny) = (iso_id(self.dname(a), false, &mut x), iso_id(self.dname(b), false, &mut y));
        x[..nx] < y[..ny]
    }

    /// The children of folder `d`, sorted by their ISO or Joliet name:
    /// (is a folder, index).
    fn children(&self, d: usize, joliet: bool, out: &mut [(bool, usize); MAX_FILES + MAX_DIRS]) -> usize {
        let mut n = 0;
        for k in 1..self.nd {
            if self.dirs[k].parent == d {
                out[n] = (true, k);
                n += 1;
            }
        }
        for k in 0..self.nf {
            if self.files[k].dir == d {
                out[n] = (false, k);
                n += 1;
            }
        }
        let key = |e: (bool, usize), buf: &mut [u8; 140]| -> usize {
            let name = if e.0 { self.dname(e.1) } else { self.fname(e.1) };
            if joliet {
                jol_id(name, !e.0, buf)
            } else {
                let mut b = [0u8; 40];
                let l = iso_id(name, !e.0, &mut b);
                buf[..l].copy_from_slice(&b[..l]);
                l
            }
        };
        for i in 1..n {
            let mut j = i;
            loop {
                if j == 0 {
                    break;
                }
                let (mut a, mut b) = ([0u8; 140], [0u8; 140]);
                let (la, lb) = (key(out[j], &mut a), key(out[j - 1], &mut b));
                if a[..la] < b[..lb] {
                    out.swap(j, j - 1);
                    j -= 1;
                } else {
                    break;
                }
            }
        }
        n
    }

    fn id_len(&self, e: (bool, usize), joliet: bool) -> usize {
        let name = if e.0 { self.dname(e.1) } else { self.fname(e.1) };
        if joliet {
            jol_id(name, !e.0, &mut [0; 140])
        } else {
            iso_id(name, !e.0, &mut [0; 40])
        }
    }

    /// Bytes of folder `d`'s records, with no record across a sector.
    fn dir_size(&self, d: usize, joliet: bool) -> u32 {
        let mut kids = [(false, 0); MAX_FILES + MAX_DIRS];
        let n = self.children(d, joliet, &mut kids);
        let mut at = 34 * 2;
        for &e in &kids[..n] {
            let l = 33 + self.id_len(e, joliet);
            let l = l + (l & 1);
            if at % SECTOR + l > SECTOR {
                at = (at / SECTOR + 1) * SECTOR;
            }
            at += l;
        }
        at.div_ceil(SECTOR) as u32 * SECTOR as u32
    }

    fn path_table_len(&self, joliet: bool) -> usize {
        let mut n = 10;
        for k in 1..self.nd {
            let l = if joliet {
                jol_id(self.dname(k), false, &mut [0; 140])
            } else {
                iso_id(self.dname(k), false, &mut [0; 40])
            };
            n += 8 + l + (l & 1);
        }
        n
    }

    /// Places everything; returns the size of the image in bytes. File
    /// `k`'s data then goes at [`Builder::file_offset`].
    pub fn plan(&mut self) -> Result<usize, IsoProblem> {
        if self.path_table_len(true) > SECTOR {
            return Err(IsoProblem::PathTable);
        }
        let (ord, n) = self.order();
        for (i, &k) in ord[..n].iter().enumerate() {
            self.dirs[k].num = i + 1;
        }
        // 0-15 system area, 16 PVD, 17 Joliet, 18 end, 19-22 path tables.
        let mut at = 23u32;
        for &k in &ord[..n] {
            let s = self.dir_size(k, false);
            self.dirs[k].iso_at = at;
            self.dirs[k].iso_size = s;
            at += s / SECTOR as u32;
        }
        for &k in &ord[..n] {
            let s = self.dir_size(k, true);
            self.dirs[k].jol_at = at;
            self.dirs[k].jol_size = s;
            at += s / SECTOR as u32;
        }
        for f in self.files[..self.nf].iter_mut() {
            f.at = at;
            at += (f.size as usize).div_ceil(SECTOR).max(1) as u32;
        }
        self.total = at;
        Ok(at as usize * SECTOR)
    }

    pub fn file_offset(&self, k: usize) -> usize {
        self.files[k].at as usize * SECTOR
    }

    pub fn file_size(&self, k: usize) -> usize {
        self.files[k].size as usize
    }

    fn date7(&self) -> [u8; 7] {
        let (y, mo, d, h, mi, s) = date(self.time);
        [(y - 1900).clamp(0, 255) as u8, mo as u8, d as u8, h as u8, mi as u8, s as u8, 0]
    }

    fn date17(&self) -> [u8; 17] {
        let (y, mo, d, h, mi, s) = date(self.time);
        let mut o = [b'0'; 17];
        let mut put = |at: usize, v: u32, w: usize| {
            let mut v = v;
            for i in (0..w).rev() {
                o[at + i] = b'0' + (v % 10) as u8;
                v /= 10;
            }
        };
        put(0, y.clamp(0, 9999) as u32, 4);
        put(4, mo, 2);
        put(6, d, 2);
        put(8, h, 2);
        put(10, mi, 2);
        put(12, s, 2);
        o[16] = 0;
        o
    }

    /// One directory record into `out`; returns its length.
    fn record(&self, out: &mut [u8], at: u32, size: u32, dir: bool, id: &[u8]) -> usize {
        let l = 33 + id.len();
        let l = l + (l & 1);
        out[..l].fill(0);
        out[0] = l as u8;
        both32(&mut out[2..10], at);
        both32(&mut out[10..18], size);
        out[18..25].copy_from_slice(&self.date7());
        out[25] = if dir { 2 } else { 0 };
        both16(&mut out[28..32], 1);
        out[32] = id.len() as u8;
        out[33..33 + id.len()].copy_from_slice(id);
        l
    }

    fn descriptor(&self, out: &mut [u8], joliet: bool) {
        out[..SECTOR].fill(0);
        out[0] = if joliet { 2 } else { 1 };
        out[1..6].copy_from_slice(b"CD001");
        out[6] = 1;
        out[8..40].fill(b' ');
        out[8..12].copy_from_slice(b"NEO ");
        out[40..72].fill(b' ');
        if joliet {
            out[40..72].fill(0);
            for (i, &c) in self.label[..self.llen.min(16)].iter().enumerate() {
                out[40 + 2 * i + 1] = c;
            }
            for i in self.llen.min(16)..16 {
                out[40 + 2 * i + 1] = b' ';
            }
            out[88..91].copy_from_slice(b"%/E");
        } else {
            out[40..40 + self.llen].copy_from_slice(&self.label[..self.llen]);
        }
        both32(&mut out[80..88], self.total);
        both16(&mut out[120..124], 1);
        both16(&mut out[124..128], 1);
        both16(&mut out[128..132], SECTOR as u16);
        let pt = self.path_table_len(joliet) as u32;
        both32(&mut out[132..140], pt);
        let (l, m) = if joliet { (21u32, 22u32) } else { (19, 20) };
        out[140..144].copy_from_slice(&l.to_le_bytes());
        out[148..152].copy_from_slice(&m.to_be_bytes());
        let root = &self.dirs[0];
        let (a, s) = if joliet { (root.jol_at, root.jol_size) } else { (root.iso_at, root.iso_size) };
        self.record(&mut out[156..190], a, s, true, &[0]);
        for r in [190..318, 318..446, 446..574, 574..702, 702..739, 739..776, 776..813] {
            out[r].fill(if joliet { 0 } else { b' ' });
        }
        if joliet {
            for r in [190..318, 318..446, 446..574, 574..702, 702..739, 739..776, 776..813] {
                let mut i = r.start;
                while i + 1 < r.end {
                    out[i + 1] = b' ';
                    i += 2;
                }
            }
        }
        let app = b"NEO BOING PLATINUM OS DISC IMAGE";
        if joliet {
            for (i, &c) in app.iter().enumerate() {
                out[574 + 2 * i] = 0;
                out[574 + 2 * i + 1] = c;
            }
        } else {
            out[574..574 + app.len()].copy_from_slice(app);
        }
        let d = self.date17();
        out[813..830].copy_from_slice(&d);
        out[830..847].copy_from_slice(&d);
        out[847..863].fill(b'0');
        out[863] = 0;
        out[864..880].fill(b'0');
        out[880] = 0;
        out[881] = 1;
    }

    fn path_table(&self, out: &mut [u8], joliet: bool, big: bool) {
        out[..SECTOR].fill(0);
        let (ord, n) = self.order();
        let mut at = 0;
        for &k in &ord[..n] {
            let d = &self.dirs[k];
            let mut id = [0u8; 140];
            let l = if k == 0 {
                1
            } else if joliet {
                jol_id(self.dname(k), false, &mut id)
            } else {
                let mut b = [0u8; 40];
                let l = iso_id(self.dname(k), false, &mut b);
                id[..l].copy_from_slice(&b[..l]);
                l
            };
            out[at] = l as u8;
            let ext = if joliet { d.jol_at } else { d.iso_at };
            let parent = if k == 0 { 1 } else { self.dirs[d.parent].num as u16 };
            if big {
                out[at + 2..at + 6].copy_from_slice(&ext.to_be_bytes());
                out[at + 6..at + 8].copy_from_slice(&parent.to_be_bytes());
            } else {
                out[at + 2..at + 6].copy_from_slice(&ext.to_le_bytes());
                out[at + 6..at + 8].copy_from_slice(&parent.to_le_bytes());
            }
            out[at + 8..at + 8 + l].copy_from_slice(&id[..l]);
            at += 8 + l + (l & 1);
        }
    }

    fn directory(&self, out: &mut [u8], d: usize, joliet: bool) {
        let me = &self.dirs[d];
        let (base, size) = if joliet { (me.jol_at, me.jol_size) } else { (me.iso_at, me.iso_size) };
        let out = &mut out[base as usize * SECTOR..(base + size / SECTOR as u32) as usize * SECTOR];
        out.fill(0);
        let p = &self.dirs[me.parent];
        let (pa, ps) = if joliet { (p.jol_at, p.jol_size) } else { (p.iso_at, p.iso_size) };
        let mut at = self.record(&mut out[0..], base, size, true, &[0]);
        at += self.record(&mut out[at..], pa, ps, true, &[1]);
        let mut kids = [(false, 0); MAX_FILES + MAX_DIRS];
        let n = self.children(d, joliet, &mut kids);
        for &(is_dir, k) in &kids[..n] {
            let name = if is_dir { self.dname(k) } else { self.fname(k) };
            let mut id = [0u8; 140];
            let l = if joliet {
                jol_id(name, !is_dir, &mut id)
            } else {
                let mut b = [0u8; 40];
                let l = iso_id(name, !is_dir, &mut b);
                id[..l].copy_from_slice(&b[..l]);
                l
            };
            let rl = 33 + l + ((33 + l) & 1);
            if at % SECTOR + rl > SECTOR {
                at = (at / SECTOR + 1) * SECTOR;
            }
            let (a, s) = if is_dir {
                let c = &self.dirs[k];
                if joliet {
                    (c.jol_at, c.jol_size)
                } else {
                    (c.iso_at, c.iso_size)
                }
            } else {
                (self.files[k].at, self.files[k].size)
            };
            at += self.record(&mut out[at..], a, s, is_dir, &id[..l]);
        }
    }

    /// Writes everything but the file data (sectors up to the first
    /// file) into `out`, which must hold the whole image.
    pub fn write(&self, out: &mut [u8]) -> Result<(), IsoProblem> {
        let need = self.total as usize * SECTOR;
        if out.len() < need {
            return Err(IsoProblem::TooBig);
        }
        out[..23 * SECTOR].fill(0);
        self.descriptor(&mut out[16 * SECTOR..], false);
        self.descriptor(&mut out[17 * SECTOR..], true);
        let end = &mut out[18 * SECTOR..19 * SECTOR];
        end[0] = 255;
        end[1..6].copy_from_slice(b"CD001");
        end[6] = 1;
        self.path_table(&mut out[19 * SECTOR..], false, false);
        self.path_table(&mut out[20 * SECTOR..], false, true);
        self.path_table(&mut out[21 * SECTOR..], true, false);
        self.path_table(&mut out[22 * SECTOR..], true, true);
        for k in 0..self.nd {
            self.directory(out, k, false);
            self.directory(out, k, true);
        }
        // The tail of each file's last sector is zero.
        for f in &self.files[..self.nf] {
            let a = f.at as usize * SECTOR;
            let e = a + (f.size as usize).div_ceil(SECTOR).max(1) * SECTOR;
            out[a + f.size as usize..e].fill(0);
        }
        Ok(())
    }
}
