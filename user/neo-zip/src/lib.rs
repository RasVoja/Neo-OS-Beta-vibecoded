//! neo-zip.library (alias xadmaster.library): ZIP archives for Neo
//! (step 772, docs/MORPHOS.md M21).
//!
//! - Reads the central directory: names (UTF-8 or the old IBM PC code
//!   page, shown as is), sizes, method, CRC-32, time.
//! - Unpacks stored (0) and deflate (8) members, checking CRC-32.
//! - Writes new archives with stored members (no compression yet), which
//!   every unzipper, Windows Explorer included, opens.
//!
//! No allocation: the caller gives the buffers. Inspired by: xadmaster
//! .library (Amiga, 1998), Ambient's archives as folders (MorphOS),
//! PKZIP (Phil Katz, 1989), the APPNOTE format.

#![cfg_attr(not(test), no_std)]

pub mod deflate;
pub mod inflate;
pub mod lzma;
#[cfg(test)]
mod slow;

pub const NAME: &str = "neo-zip.library";
pub const ALIAS: &str = "xadmaster.library";
pub const VERSION: &str = "0.1";

/// CRC-32 (IEEE, the one ZIP and PNG use).
pub fn crc32(data: &[u8]) -> u32 {
    crc32_update(0, data)
}

/// Eight tables for eight bytes at a time (step 1479): the first one is the
/// usual byte table, each next one moves a byte further.
static CRC: [[u32; 256]; 8] = {
    let mut t = [[0u32; 256]; 8];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut n = 1;
    while n < 8 {
        let mut i = 0;
        while i < 256 {
            let c = t[n - 1][i];
            t[n][i] = t[0][(c & 0xFF) as usize] ^ (c >> 8);
            i += 1;
        }
        n += 1;
    }
    t
};

/// Goes on with a CRC-32 over more data.
pub fn crc32_update(crc: u32, data: &[u8]) -> u32 {
    let mut c = !crc;
    let mut eights = data.chunks_exact(8);
    for b in &mut eights {
        let lo = c ^ u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        c = CRC[7][(lo & 0xFF) as usize]
            ^ CRC[6][(lo >> 8 & 0xFF) as usize]
            ^ CRC[5][(lo >> 16 & 0xFF) as usize]
            ^ CRC[4][(lo >> 24) as usize]
            ^ CRC[3][b[4] as usize]
            ^ CRC[2][b[5] as usize]
            ^ CRC[1][b[6] as usize]
            ^ CRC[0][b[7] as usize];
    }
    for &b in eights.remainder() {
        c = CRC[0][((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes([*b.get(at)?, *b.get(at + 1)?, *b.get(at + 2)?, *b.get(at + 3)?]))
}

/// One member of an archive.
#[derive(Clone, Copy, Debug)]
pub struct Entry<'a> {
    pub name: &'a [u8],
    pub method: u16,
    pub crc: u32,
    pub packed: u32,
    pub size: u32,
    /// MS-DOS date and time.
    pub dos_date: u16,
    pub dos_time: u16,
    /// Where its local header starts.
    local: u32,
}

impl Entry<'_> {
    pub fn is_dir(&self) -> bool {
        self.name.ends_with(b"/")
    }
    /// (year, month, day, hour, minute).
    pub fn time(&self) -> (u16, u8, u8, u8, u8) {
        (
            1980 + (self.dos_date >> 9),
            (self.dos_date >> 5 & 15) as u8,
            (self.dos_date & 31) as u8,
            (self.dos_time >> 11) as u8,
            (self.dos_time >> 5 & 63) as u8,
        )
    }
}

/// Why an archive could not be read or a member unpacked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotZip,
    Broken,
    /// A method other than stored or deflate (or encryption, ZIP64).
    Unsupported,
    TooBig,
    Crc,
}

/// An archive in memory.
pub struct Archive<'a> {
    data: &'a [u8],
    dir: usize,
    pub count: usize,
}

impl<'a> Archive<'a> {
    /// Finds the end of central directory record and checks it.
    pub fn open(data: &'a [u8]) -> Result<Archive<'a>, Error> {
        if data.len() < 22 {
            return Err(Error::NotZip);
        }
        let lowest = data.len().saturating_sub(22 + 65_535);
        let end = (lowest..=data.len() - 22).rev().find(|&i| data[i..i + 4] == *b"PK\x05\x06").ok_or(Error::NotZip)?;
        let count = u16_at(data, end + 10).ok_or(Error::Broken)? as usize;
        let dir = u32_at(data, end + 16).ok_or(Error::Broken)? as usize;
        if dir == 0xFFFF_FFFF || count == 0xFFFF {
            return Err(Error::Unsupported);
        }
        if dir > end {
            return Err(Error::Broken);
        }
        Ok(Archive { data, dir, count })
    }

    /// The members, in order.
    pub fn entries(&self) -> Entries<'a> {
        Entries { data: self.data, at: self.dir, left: self.count }
    }

    /// The member called `name` (case does not matter).
    pub fn find(&self, name: &str) -> Option<Entry<'a>> {
        self.entries().find(|e| e.name.eq_ignore_ascii_case(name.as_bytes()))
    }

    /// Unpacks a member into `out`; returns its size.
    pub fn unpack(&self, e: &Entry, out: &mut [u8]) -> Result<usize, Error> {
        let at = e.local as usize;
        if self.data.get(at..at + 4) != Some(b"PK\x03\x04") {
            return Err(Error::Broken);
        }
        let flags = u16_at(self.data, at + 6).ok_or(Error::Broken)?;
        if flags & 1 != 0 {
            return Err(Error::Unsupported);
        }
        let name_len = u16_at(self.data, at + 26).ok_or(Error::Broken)? as usize;
        let extra = u16_at(self.data, at + 28).ok_or(Error::Broken)? as usize;
        let start = at + 30 + name_len + extra;
        let packed = self.data.get(start..start + e.packed as usize).ok_or(Error::Broken)?;
        let size = e.size as usize;
        if size > out.len() {
            return Err(Error::TooBig);
        }
        let n = match e.method {
            0 => {
                if packed.len() != size {
                    return Err(Error::Broken);
                }
                out[..size].copy_from_slice(packed);
                size
            }
            8 => inflate::inflate(packed, &mut out[..size]).map_err(|_| Error::Broken)?,
            _ => return Err(Error::Unsupported),
        };
        if n != size {
            return Err(Error::Broken);
        }
        if crc32(&out[..n]) != e.crc {
            return Err(Error::Crc);
        }
        Ok(n)
    }
}

pub struct Entries<'a> {
    data: &'a [u8],
    at: usize,
    left: usize,
}

impl<'a> Iterator for Entries<'a> {
    type Item = Entry<'a>;
    fn next(&mut self) -> Option<Entry<'a>> {
        if self.left == 0 {
            return None;
        }
        let d = self.data;
        let at = self.at;
        if d.get(at..at + 4)? != b"PK\x01\x02" {
            self.left = 0;
            return None;
        }
        let name_len = u16_at(d, at + 28)? as usize;
        let extra = u16_at(d, at + 30)? as usize;
        let comment = u16_at(d, at + 32)? as usize;
        let e = Entry {
            method: u16_at(d, at + 10)?,
            dos_time: u16_at(d, at + 12)?,
            dos_date: u16_at(d, at + 14)?,
            crc: u32_at(d, at + 16)?,
            packed: u32_at(d, at + 20)?,
            size: u32_at(d, at + 24)?,
            local: u32_at(d, at + 42)?,
            name: d.get(at + 46..at + 46 + name_len)?,
        };
        self.at = at + 46 + name_len + extra + comment;
        self.left -= 1;
        Some(e)
    }
}

/// Writes a new archive of stored members into a buffer.
pub struct Writer<'a> {
    out: &'a mut [u8],
    pub len: usize,
    /// (local header offset, name start in `out`, name length, crc, size, date, time) per member.
    members: [(u32, u32, u16, u32, u32, u16, u16); 128],
    /// Per member: method (0 stored, 8 deflate) and the packed size.
    packed: [(u16, u32); 128],
    pub count: usize,
}

impl<'a> Writer<'a> {
    pub fn new(out: &'a mut [u8]) -> Writer<'a> {
        Writer { out, len: 0, members: [(0, 0, 0, 0, 0, 0, 0); 128], packed: [(0, 0); 128], count: 0 }
    }

    fn put(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let end = self.len + bytes.len();
        self.out.get_mut(self.len..end).ok_or(Error::TooBig)?.copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }

    /// Adds one file stored as it is; `date`/`time` in MS-DOS form.
    pub fn add(&mut self, name: &str, data: &[u8], date: u16, time: u16) -> Result<(), Error> {
        self.add_as(name, data, date, time, false)
    }

    /// Adds one file packed with deflate when that makes it smaller
    /// (step 772, second part), else stored.
    pub fn add_packed(&mut self, name: &str, data: &[u8], date: u16, time: u16) -> Result<(), Error> {
        self.add_as(name, data, date, time, true)
    }

    fn add_as(&mut self, name: &str, data: &[u8], date: u16, time: u16, pack: bool) -> Result<(), Error> {
        if self.count == self.members.len() || name.len() > 255 {
            return Err(Error::TooBig);
        }
        let crc = crc32(data);
        let local = self.len as u32;
        let size = data.len() as u32;
        // Flag bit 11: the name is UTF-8.
        let mut h = [0u8; 30];
        h[..4].copy_from_slice(b"PK\x03\x04");
        h[4] = 20;
        h[6..8].copy_from_slice(&0x0800u16.to_le_bytes());
        h[10..12].copy_from_slice(&time.to_le_bytes());
        h[12..14].copy_from_slice(&date.to_le_bytes());
        h[14..18].copy_from_slice(&crc.to_le_bytes());
        h[18..22].copy_from_slice(&size.to_le_bytes());
        h[22..26].copy_from_slice(&size.to_le_bytes());
        h[26..28].copy_from_slice(&(name.len() as u16).to_le_bytes());
        self.put(&h)?;
        let name_at = self.len as u32;
        self.put(name.as_bytes())?;
        let mut method = 0u16;
        let mut csize = size;
        if pack && data.len() > 64 {
            let room = (self.out.len() - self.len).min(data.len());
            if let Some(n) = deflate::compress(data, &mut self.out[self.len..self.len + room]) {
                if n < data.len() {
                    method = 8;
                    csize = n as u32;
                    self.len += n;
                }
            }
        }
        if method == 0 {
            self.put(data)?;
        } else {
            // The local header says deflate and the packed size.
            let l = local as usize;
            self.out[l + 8..l + 10].copy_from_slice(&8u16.to_le_bytes());
            self.out[l + 18..l + 22].copy_from_slice(&csize.to_le_bytes());
        }
        self.packed[self.count] = (method, csize);
        self.members[self.count] = (local, name_at, name.len() as u16, crc, size, date, time);
        self.count += 1;
        Ok(())
    }

    /// Writes the central directory; returns the archive's length.
    pub fn finish(mut self) -> Result<usize, Error> {
        let dir = self.len as u32;
        for k in 0..self.count {
            let (local, name_at, name_len, crc, size, date, time) = self.members[k];
            let mut h = [0u8; 46];
            h[..4].copy_from_slice(b"PK\x01\x02");
            h[4] = 20;
            h[6] = 20;
            h[8..10].copy_from_slice(&0x0800u16.to_le_bytes());
            h[12..14].copy_from_slice(&time.to_le_bytes());
            h[14..16].copy_from_slice(&date.to_le_bytes());
            let (method, csize) = self.packed[k];
            h[10..12].copy_from_slice(&method.to_le_bytes());
            h[16..20].copy_from_slice(&crc.to_le_bytes());
            h[20..24].copy_from_slice(&csize.to_le_bytes());
            h[24..28].copy_from_slice(&size.to_le_bytes());
            h[28..30].copy_from_slice(&name_len.to_le_bytes());
            h[42..46].copy_from_slice(&local.to_le_bytes());
            self.put(&h)?;
            let mut name = [0u8; 255];
            let (s, l) = (name_at as usize, name_len as usize);
            name[..l].copy_from_slice(&self.out[s..s + l]);
            self.put(&name[..l])?;
        }
        let size = self.len as u32 - dir;
        let mut e = [0u8; 22];
        e[..4].copy_from_slice(b"PK\x05\x06");
        e[8..10].copy_from_slice(&(self.count as u16).to_le_bytes());
        e[10..12].copy_from_slice(&(self.count as u16).to_le_bytes());
        e[12..16].copy_from_slice(&size.to_le_bytes());
        e[16..20].copy_from_slice(&dir.to_le_bytes());
        self.put(&e)?;
        Ok(self.len)
    }
}

/// MS-DOS date and time from a Unix time (UTC).
pub fn dos_time(unix: u64) -> (u16, u16) {
    let days = unix / 86_400;
    let secs = unix % 86_400;
    // Civil from days (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let y = (y.clamp(1980, 2107) - 1980) as u16;
    let date = y << 9 | (m as u16) << 5 | d as u16;
    let time = ((secs / 3600) as u16) << 11 | ((secs / 60 % 60) as u16) << 5 | (secs % 60 / 2) as u16;
    (date, time)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way it was before step 1479, a bit at a time.
    fn crc_slow(data: &[u8]) -> u32 {
        !data.iter().fold(!0u32, |c, &b| {
            (0..8).fold(c ^ b as u32, |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })
        })
    }

    #[test]
    fn crc_same_as_the_slow_one() {
        let d: std::vec::Vec<u8> = (0..300u32).map(|i| (i * i * 31 >> 3) as u8).collect();
        for n in 0..300 {
            assert_eq!(crc32(&d[..n]), crc_slow(&d[..n]));
            assert_eq!(crc32_update(crc32(&d[..n / 3]), &d[n / 3..n]), crc_slow(&d[..n]));
        }
    }

    fn sample_text() -> std::vec::Vec<u8> {
        let mut t = std::string::String::new();
        for i in 0..20_000u32 {
            t.push_str(["Neo ", "kutija ", "Dijana ", "stalak\n", "Чачак "][(i * i % 1237 % 5) as usize]);
            t.push_str(&std::format!("{} ", i * 7919 % 10_007));
        }
        t.into_bytes()
    }

    /// `cargo test --release -p neo-zip -- --ignored --nocapture speed`
    #[test]
    #[ignore]
    fn speed() {
        let text = sample_text();
        let mut packed = std::vec![0u8; text.len()];
        let mut out = std::vec![0u8; text.len()];
        let run = |name: &str, f: &mut dyn FnMut()| {
            let t = std::time::Instant::now();
            let mut n = 0;
            while t.elapsed().as_millis() < 300 {
                f();
                n += 1;
            }
            std::println!("{name}: {:.0} MB/s", (n * text.len()) as f64 / t.elapsed().as_secs_f64() / 1e6);
        };
        let n = deflate::compress(&text, &mut packed).unwrap();
        run("pack", &mut || {
            deflate::compress(std::hint::black_box(&text), &mut packed);
        });
        let packed = packed[..n].to_vec();
        run("unpack", &mut || {
            inflate::inflate(std::hint::black_box(&packed), &mut out).unwrap();
        });
        run("unpack before 1479", &mut || {
            slow::inflate(std::hint::black_box(&packed), &mut out).unwrap();
        });
        run("crc", &mut || {
            std::hint::black_box(crc32(std::hint::black_box(&text)));
        });
        run("crc before 1479", &mut || {
            std::hint::black_box(crc_slow(std::hint::black_box(&text)));
        });
    }

    #[test]
    fn crc_known() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn reads_python_zip() {
        let data = include_bytes!("../tests/sample.zip");
        let a = Archive::open(data).unwrap();
        let names: std::vec::Vec<_> =
            a.entries().map(|e| std::string::String::from_utf8_lossy(e.name).into_owned()).collect();
        assert_eq!(names, ["readme.txt", "dir/", "dir/pesma.txt", "stored.bin", "big.txt"]);
        let mut out = [0u8; 70_000];
        for e in a.entries().filter(|e| !e.is_dir()) {
            let n = a.unpack(&e, &mut out).unwrap();
            assert_eq!(n, e.size as usize);
        }
        let e = a.find("dir/pesma.txt").unwrap();
        let n = a.unpack(&e, &mut out).unwrap();
        assert_eq!(&out[..n], "Čačak, Ђорђе\n".as_bytes());
    }

    #[test]
    fn writes_and_reads_back() {
        let mut buf = [0u8; 4096];
        let mut w = Writer::new(&mut buf);
        let (d, t) = dos_time(1_797_000_000);
        w.add("a.txt", b"hello", d, t).unwrap();
        w.add("b/c.txt", "šta".as_bytes(), d, t).unwrap();
        let len = w.finish().unwrap();
        let a = Archive::open(&buf[..len]).unwrap();
        assert_eq!(a.count, 2);
        let e = a.find("B/C.TXT").unwrap();
        let mut out = [0u8; 16];
        let n = a.unpack(&e, &mut out).unwrap();
        assert_eq!(&out[..n], "šta".as_bytes());
        assert_eq!(e.time().0, 2026);
    }

    #[test]
    fn deflate_round_trip() {
        let text = "Čačak, Ђорђе, Kragujevac. ".repeat(300);
        let mut rng = 7u32;
        let noise: std::vec::Vec<u8> = (0..5000)
            .map(|_| {
                rng = rng.wrapping_mul(1_103_515_245).wrapping_add(12345);
                (rng >> 16) as u8
            })
            .collect();
        let mut buf = std::vec![0u8; 64 * 1024];
        let mut w = Writer::new(&mut buf);
        let (d, t) = dos_time(1_797_000_000);
        w.add_packed("tekst.txt", text.as_bytes(), d, t).unwrap();
        w.add_packed("noise.bin", &noise, d, t).unwrap();
        w.add_packed("small.txt", b"hi", d, t).unwrap();
        let len = w.finish().unwrap();
        assert!(len < text.len() / 4 + noise.len() + 400, "len {}", len);
        let a = Archive::open(&buf[..len]).unwrap();
        let mut out = std::vec![0u8; 16_000];
        let e = a.find("tekst.txt").unwrap();
        assert_eq!(e.method, 8);
        let n = a.unpack(&e, &mut out).unwrap();
        assert_eq!(&out[..n], text.as_bytes());
        let e = a.find("noise.bin").unwrap();
        let n = a.unpack(&e, &mut out).unwrap();
        assert_eq!(&out[..n], &noise[..]);
        std::fs::write(std::env::temp_dir().join("neo-deflate-test.zip"), &buf[..len]).unwrap();
    }

    /// Generalka (step 765): random and damaged archives never panic.
    #[test]
    fn fuzz_never_panics() {
        let base = include_bytes!("../tests/sample.zip");
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut out = std::vec![0u8; 70_000];
        for round in 0..3000 {
            let mut data = base.to_vec();
            let flips = 1 + next() % 8;
            for _ in 0..flips {
                let at = (next() as usize) % data.len();
                data[at] = next() as u8;
            }
            if round % 5 == 0 {
                data.truncate((next() as usize) % data.len());
            }
            if let Ok(a) = Archive::open(&data) {
                for e in a.entries().take(50) {
                    let _ = a.unpack(&e, &mut out);
                }
            }
            let mut raw = std::vec![0u8; (next() % 600) as usize];
            raw.iter_mut().for_each(|b| *b = next() as u8);
            let mut out2 = std::vec![0u8; out.len()];
            out.fill(0);
            let (a, b) = (inflate::inflate(&raw, &mut out), slow::inflate(&raw, &mut out2));
            assert_eq!((a.is_ok(), a.ok()), (b.is_ok(), b.ok()));
            if a.is_ok() {
                assert_eq!(out, out2);
            }
        }
    }
}
