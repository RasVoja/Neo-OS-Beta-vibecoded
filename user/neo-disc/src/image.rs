//! Reading disc images of any size (steps 869 and 870): which format a
//! file is (ISO, raw BIN or IMG, MDF, Nero NRG), where its 2048-byte
//! sectors are, the volume's name, the files in a folder, and what kind
//! of disc it holds (data, DVD-Video with its titles and chapters,
//! Blu-ray, UDF only). Nothing here breaks or skips copy protection: a
//! protected disc is named as such and left alone.
//!
//! Inspired by: isoinfo (cdrtools, 1990s), dvd+rw-mediainfo and lsdvd
//! (Linux, 2000s), Daemon Tools' image formats (Windows, 2000).

use crate::iso::SECTOR;

/// Where a file's bytes come from: a handle on a disk, or memory.
pub trait Source {
    fn read_at(&mut self, at: u64, buf: &mut [u8]) -> usize;
    fn size(&self) -> u64;
}

impl Source for &[u8] {
    fn read_at(&mut self, at: u64, buf: &mut [u8]) -> usize {
        let at = at.min(self.len() as u64) as usize;
        let n = buf.len().min(self.len() - at);
        buf[..n].copy_from_slice(&self[at..at + n]);
        n
    }
    fn size(&self) -> u64 {
        self.len() as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 2048-byte sectors: .iso, most .img.
    Iso,
    /// 2352-byte raw sectors, mode 1 (data at 16) or mode 2 form 1 (at 24).
    Raw2352 { data: u16 },
    /// 2336-byte sectors (mode 2 without the sync and header).
    Raw2336,
    /// Nero NRG: the sectors after a header.
    Nrg,
    /// Only UDF (no ISO 9660): most Blu-ray and some DVD images.
    UdfOnly,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Iso => "ISO 9660 (2048)",
            Kind::Raw2352 { data: 16 } => "raw 2352, mode 1 (BIN/IMG/MDF)",
            Kind::Raw2352 { .. } => "raw 2352, mode 2 form 1 (BIN/IMG/MDF)",
            Kind::Raw2336 => "raw 2336, mode 2",
            Kind::Nrg => "Nero NRG",
            Kind::UdfOnly => "UDF",
        }
    }
}

/// How to reach 2048-byte sector `n` of the image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub kind: Kind,
    /// Bytes before sector 0 (Nero NRG).
    pub start: u64,
    /// Bytes per sector in the file.
    pub step: u64,
    /// Where the 2048 data bytes sit inside a file sector.
    pub data: u64,
}

impl Layout {
    pub fn at(&self, sector: u64) -> u64 {
        self.start + sector * self.step + self.data
    }

    /// How many 2048-byte sectors the image holds.
    pub fn sectors(&self, file: u64) -> u64 {
        file.saturating_sub(self.start) / self.step
    }

    pub fn read_sector(&self, src: &mut dyn Source, n: u64, buf: &mut [u8; SECTOR]) -> bool {
        src.read_at(self.at(n), buf) == SECTOR
    }
}

fn is_nrg(src: &mut dyn Source) -> bool {
    let size = src.size();
    if size < 12 {
        return false;
    }
    let mut t = [0u8; 12];
    src.read_at(size - 12, &mut t);
    &t[0..4] == b"NER5" || &t[4..8] == b"NERO"
}

/// Finds the layout by looking for the ISO 9660 volume descriptor
/// (`CD001` at sector 16) in each known form.
pub fn detect(src: &mut dyn Source) -> Option<Layout> {
    let nrg = is_nrg(src);
    let starts: &[u64] = if nrg { &[0, 307_200, 150 * 2048, 150 * 2352] } else { &[0] };
    let forms = [
        (Kind::Iso, 2048u64, 0u64),
        (Kind::Raw2352 { data: 16 }, 2352, 16),
        (Kind::Raw2352 { data: 24 }, 2352, 24),
        (Kind::Raw2336, 2336, 8),
    ];
    let mut buf = [0u8; 8];
    for &start in starts {
        for &(kind, step, data) in &forms {
            let l = Layout { kind: if nrg { Kind::Nrg } else { kind }, start, step, data };
            if src.read_at(l.at(16), &mut buf) == 8 && &buf[1..6] == b"CD001" {
                return Some(l);
            }
        }
    }
    // UDF only: a Volume Recognition Sequence (BEA01, NSR02/NSR03) from 32 KiB.
    for k in 16..24u64 {
        if src.read_at(k * 2048, &mut buf) == 8 && (&buf[1..6] == b"NSR02" || &buf[1..6] == b"NSR03") {
            return Some(Layout { kind: Kind::UdfOnly, start: 0, step: 2048, data: 0 });
        }
    }
    None
}

/// The two volume descriptors that matter.
pub struct Volume {
    pub layout: Layout,
    /// The primary descriptor's root and the Joliet one's, if any.
    pub root: (u32, u32),
    pub joliet: Option<(u32, u32)>,
    pub label: [u8; 32],
    pub label_len: usize,
    pub blocks: u32,
    pub udf_too: bool,
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl Volume {
    pub fn label(&self) -> &str {
        core::str::from_utf8(&self.label[..self.label_len]).unwrap_or("?")
    }

    pub fn open(src: &mut dyn Source, layout: Layout) -> Option<Volume> {
        if layout.kind == Kind::UdfOnly {
            return None;
        }
        let mut s = [0u8; SECTOR];
        let mut v =
            Volume { layout, root: (0, 0), joliet: None, label: [0; 32], label_len: 0, blocks: 0, udf_too: false };
        let mut found = false;
        for n in 16..32u64 {
            if !layout.read_sector(src, n, &mut s) || &s[1..6] != b"CD001" {
                break;
            }
            match s[0] {
                1 => {
                    v.root = (le32(&s, 156 + 2), le32(&s, 156 + 10));
                    v.blocks = le32(&s, 80);
                    let l = &s[40..72];
                    let end = l.iter().rposition(|&c| c != b' ' && c != 0).map(|k| k + 1).unwrap_or(0);
                    v.label[..end].copy_from_slice(&l[..end]);
                    v.label_len = end;
                    found = true;
                }
                2 if &s[88..90] == b"%/" => v.joliet = Some((le32(&s, 156 + 2), le32(&s, 156 + 10))),
                255 => break,
                _ => {}
            }
        }
        // A UDF bridge (DVD-Video and most DVDs): NSR02/NSR03 after the ISO descriptors.
        for n in 16..40u64 {
            if layout.read_sector(src, n, &mut s) && (&s[1..6] == b"NSR02" || &s[1..6] == b"NSR03") {
                v.udf_too = true;
                break;
            }
        }
        found.then_some(v)
    }
}

/// One file or folder in a directory.
#[derive(Clone, Copy)]
pub struct Entry {
    pub name: [u8; 128],
    pub name_len: usize,
    pub at: u32,
    pub size: u32,
    pub dir: bool,
}

impl Entry {
    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("?")
    }
}

/// Calls `each` for every entry of the folder at `(extent, size)`;
/// `joliet` names are UCS-2 and turned into UTF-8; the `;1` is dropped.
pub fn list(src: &mut dyn Source, l: &Layout, dir: (u32, u32), joliet: bool, each: &mut dyn FnMut(&Entry) -> bool) {
    let mut s = [0u8; SECTOR];
    let sectors = (dir.1 as usize).div_ceil(SECTOR).min(64);
    for k in 0..sectors {
        if !l.read_sector(src, dir.0 as u64 + k as u64, &mut s) {
            return;
        }
        let mut at = 0;
        while at + 34 <= SECTOR {
            let len = s[at] as usize;
            // A record is at least 34 bytes (Generalka, step 765, found
            // shorter ones crash the name slice).
            if len < 34 || at + len > SECTOR {
                break;
            }
            let id_len = s[at + 32] as usize;
            let id = &s[at + 33..(at + 33 + id_len).min(at + len)];
            if !(id.len() == 1 && (id[0] == 0 || id[0] == 1)) {
                let mut e = Entry {
                    name: [0; 128],
                    name_len: 0,
                    at: le32(&s, at + 2),
                    size: le32(&s, at + 10),
                    dir: s[at + 25] & 2 != 0,
                };
                if joliet {
                    let mut i = 0;
                    while i + 1 < id.len() {
                        let u = u16::from_be_bytes([id[i], id[i + 1]]) as u32;
                        let c = char::from_u32(u).unwrap_or('_');
                        let mut tmp = [0u8; 4];
                        let t = c.encode_utf8(&mut tmp);
                        if e.name_len + t.len() <= e.name.len() {
                            e.name[e.name_len..e.name_len + t.len()].copy_from_slice(t.as_bytes());
                            e.name_len += t.len();
                        }
                        i += 2;
                    }
                } else {
                    let n = id.len().min(e.name.len());
                    e.name[..n].copy_from_slice(&id[..n]);
                    e.name_len = n;
                }
                if let Some(k) = e.name().rfind(";1").filter(|&k| k + 2 == e.name_len) {
                    e.name_len = k;
                }
                if !e.dir && e.name_len > 0 && e.name[e.name_len - 1] == b'.' {
                    e.name_len -= 1;
                }
                if !each(&e) {
                    return;
                }
            }
            at += len;
        }
    }
}

/// Finds `name` (any case) in a folder.
pub fn find(src: &mut dyn Source, l: &Layout, dir: (u32, u32), joliet: bool, name: &str) -> Option<Entry> {
    let mut hit = None;
    list(src, l, dir, joliet, &mut |e| {
        if e.name().eq_ignore_ascii_case(name) {
            hit = Some(*e);
            return false;
        }
        true
    });
    hit
}

/// What kind of disc an image holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    Data,
    /// DVD-Video: titles, and the chapters of the longest title.
    DvdVideo {
        titles: u16,
        chapters: u16,
    },
    /// Blu-ray (BDMV), with an AACS folder or not.
    BluRay {
        aacs: bool,
    },
    /// Video CD or Super Video CD.
    Vcd,
    /// AVCHD from a camera (BDMV on a DVD or card).
    Avchd,
}

/// Looks at the root folder for VIDEO_TS, BDMV, AACS, MPEGAV and the like.
pub fn content(src: &mut dyn Source, v: &Volume) -> Content {
    let l = v.layout;
    let (root, j) = match v.joliet {
        Some(r) => (r, true),
        None => (v.root, false),
    };
    if let Some(vts) = find(src, &l, root, j, "VIDEO_TS").filter(|e| e.dir) {
        let mut titles = 0u16;
        let mut chapters = 0u16;
        if let Some(ifo) = find(src, &l, (vts.at, vts.size), j, "VIDEO_TS.IFO") {
            let mut s = [0u8; SECTOR];
            if l.read_sector(src, ifo.at as u64, &mut s) && &s[0..12] == b"DVDVIDEO-VMG" {
                // TT_SRPT: the title table, its sector at 0xC4 (big-endian).
                let tt = u32::from_be_bytes([s[0xC4], s[0xC5], s[0xC6], s[0xC7]]);
                if tt > 0 && l.read_sector(src, ifo.at as u64 + tt as u64, &mut s) {
                    titles = u16::from_be_bytes([s[0], s[1]]).min(99);
                    for t in 0..titles as usize {
                        let at = 8 + 12 * t;
                        if at + 4 <= SECTOR {
                            chapters = chapters.max(u16::from_be_bytes([s[at + 2], s[at + 3]]));
                        }
                    }
                }
            }
        }
        return Content::DvdVideo { titles, chapters };
    }
    if let Some(bd) = find(src, &l, root, j, "BDMV").filter(|e| e.dir) {
        let aacs = find(src, &l, root, j, "AACS").is_some();
        if find(src, &l, (bd.at, bd.size), j, "STREAM").is_some() && !aacs && v.blocks < 2_300_000 {
            return Content::Avchd;
        }
        return Content::BluRay { aacs };
    }
    if find(src, &l, root, j, "MPEGAV").is_some() || find(src, &l, root, j, "MPEG2").is_some() {
        return Content::Vcd;
    }
    Content::Data
}

/// Reads a CUE sheet: the BIN file's name and the track's mode.
pub fn cue(text: &str) -> Option<(&str, &str)> {
    let mut file = None;
    let mut mode = None;
    for line in text.lines() {
        let t = line.trim();
        if t.len() > 5 && t[..5].eq_ignore_ascii_case("FILE ") && file.is_none() {
            let rest = &t[5..];
            file = Some(if let Some(r) = rest.strip_prefix('"') {
                &r[..r.find('"').unwrap_or(r.len())]
            } else {
                rest.split_whitespace().next().unwrap_or("")
            });
        } else if t.len() > 6 && t[..6].eq_ignore_ascii_case("TRACK ") && mode.is_none() {
            mode = t.split_whitespace().nth(2);
        }
    }
    Some((file?, mode.unwrap_or("MODE1/2048")))
}
