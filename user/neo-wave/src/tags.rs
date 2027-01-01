//! What a music file says about itself (step 1533, the first part): the
//! title, who plays, the album, the kind, the year, the number on the
//! disc, and where its cover is.
//!
//! - ID3v2.2, 2.3 and 2.4 and ID3v1 (MP3),
//! - Vorbis comments and pictures in FLAC,
//! - comments in Ogg Vorbis and Opus,
//! - `LIST INFO` in WAV.
//!
//! Eight-bit text goes through the program's own function, so old letters
//! (Windows-1250, 1251) come out right.
//!
//! Inspired by: TagLib (Scott Wheeler, KDE, 2002), written from the
//! formats' own public descriptions, not from its code.

use crate::input::Source;

/// Bytes of one text at most.
pub const LONG: usize = 64;

/// A short text.
#[derive(Clone, Copy)]
pub struct Text {
    b: [u8; LONG],
    n: u8,
}

impl Text {
    pub const NONE: Text = Text { b: [0; LONG], n: 0 };
    pub fn get(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n as usize]).unwrap_or("")
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    /// Keeps `s`, cut at a letter when it is longer.
    pub fn set(&mut self, s: &str) {
        self.n = 0;
        for c in s.trim_matches(|c: char| c == '\0' || c.is_whitespace()).chars() {
            if c == '\0' {
                break;
            }
            self.push(if c < ' ' || c == '|' { ' ' } else { c });
        }
    }
    fn push(&mut self, c: char) {
        let mut u = [0; 4];
        let u = c.encode_utf8(&mut u).as_bytes();
        let n = self.n as usize;
        if n + u.len() <= LONG {
            self.b[n..n + u.len()].copy_from_slice(u);
            self.n += u.len() as u8;
        }
    }
}

/// A picture in the file: from which byte and how many; JPEG or PNG by
/// its own first bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cover {
    pub at: u64,
    pub len: u32,
}

#[derive(Clone, Copy)]
pub struct Tags {
    pub title: Text,
    pub artist: Text,
    pub album: Text,
    pub genre: Text,
    pub year: u16,
    pub track: u16,
    pub cover: Option<Cover>,
}

impl Tags {
    pub const NONE: Tags = Tags {
        title: Text::NONE,
        artist: Text::NONE,
        album: Text::NONE,
        genre: Text::NONE,
        year: 0,
        track: 0,
        cover: None,
    };
    pub fn is_empty(&self) -> bool {
        self.title.is_empty() && self.artist.is_empty() && self.album.is_empty() && self.cover.is_none()
    }

    /// One thing by its Vorbis name.
    fn named(&mut self, key: &str, v: &str) {
        let is = |k: &str| key.eq_ignore_ascii_case(k);
        let first = |t: &mut Text| {
            if t.is_empty() {
                t.set(v);
            }
        };
        if is("TITLE") {
            first(&mut self.title);
        } else if is("ARTIST") || is("PERFORMER") {
            first(&mut self.artist);
        } else if is("ALBUM") {
            first(&mut self.album);
        } else if is("GENRE") {
            first(&mut self.genre);
        } else if is("DATE") || is("YEAR") {
            self.year = number(v);
        } else if is("TRACKNUMBER") {
            self.track = number(v);
        }
    }
}

/// The number a text begins with (`3/12`, `1987-05-01`).
fn number(v: &str) -> u16 {
    let v = v.trim();
    let n = v.bytes().take_while(u8::is_ascii_digit).count();
    v[..n].parse().unwrap_or(0)
}

/// Turns eight-bit text into UTF-8: how many bytes it wrote, 0 when it
/// does not know; then the text is taken as Latin-1.
pub type Old = fn(&[u8], &mut [u8]) -> usize;

fn old_text(raw: &[u8], old: Old, t: &mut Text) {
    let raw = &raw[..raw.iter().position(|&b| b == 0).unwrap_or(raw.len())];
    if let Ok(s) = core::str::from_utf8(raw) {
        return t.set(s);
    }
    let mut out = [0u8; 4 * LONG];
    let n = old(&raw[..raw.len().min(LONG)], &mut out).min(out.len());
    match core::str::from_utf8(&out[..n]) {
        Ok(s) if n > 0 => t.set(s),
        _ => {
            *t = Text::NONE;
            for &b in raw {
                t.push(b as char);
            }
        }
    }
}

/// An ID3v2 text: a byte for its letters, then the text.
fn id3_text(b: &[u8], old: Old, t: &mut Text) {
    let Some((&how, mut b)) = b.split_first() else { return };
    match how {
        1 | 2 => {
            let mut big = how == 2;
            if b.len() >= 2 && (b[..2] == [0xFF, 0xFE] || b[..2] == [0xFE, 0xFF]) {
                big = b[0] == 0xFE;
                b = &b[2..];
            }
            *t = Text::NONE;
            let units = b
                .chunks_exact(2)
                .map(|c| if big { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) })
                .take_while(|&u| u != 0);
            for c in core::char::decode_utf16(units) {
                t.push(c.unwrap_or('?'));
            }
        }
        _ => old_text(b, old, t),
    }
}

fn be(b: &[u8]) -> usize {
    b.iter().fold(0, |n, &x| n << 8 | x as usize)
}
fn le(b: &[u8]) -> usize {
    b.iter().rev().fold(0, |n, &x| n << 8 | x as usize)
}
fn soft(b: &[u8]) -> usize {
    b.iter().fold(0, |n, &x| n << 7 | (x & 0x7F) as usize)
}

/// Bytes of a text frame that are looked at.
const PART: usize = 512;

fn id3v2(s: &mut dyn Source, old: Old, t: &mut Tags) {
    let mut h = [0u8; 10];
    if s.read(0, &mut h) < 10 || &h[..3] != b"ID3" {
        return;
    }
    let v = h[3];
    let end = 10 + soft(&h[6..10]) as u64;
    let mut at = 10u64;
    if h[5] & 0x40 != 0 && v >= 3 {
        let mut x = [0u8; 4];
        s.read(at, &mut x);
        at += if v == 4 { soft(&x) as u64 } else { be(&x) as u64 + 4 };
    }
    let head = if v == 2 { 6 } else { 10 };
    let mut b = [0u8; PART];
    // A damaged tag ends the walk, not the program.
    for _ in 0..200 {
        let mut f = [0u8; 10];
        if at + head as u64 >= end || s.read(at, &mut f[..head]) < head || f[0] == 0 {
            return;
        }
        let (name, len) = match v {
            2 => (&f[..3], be(&f[3..6])),
            4 => (&f[..4], soft(&f[4..8])),
            _ => (&f[..4], be(&f[4..8])),
        };
        at += head as u64;
        if len == 0 || at + len as u64 > end {
            return;
        }
        let got = s.read(at, &mut b[..len.min(PART)]);
        let b = &b[..got];
        let mut x = Text::NONE;
        match name {
            b"TIT2" | b"TT2" => id3_text(b, old, &mut t.title),
            b"TPE1" | b"TP1" => id3_text(b, old, &mut t.artist),
            b"TALB" | b"TAL" => id3_text(b, old, &mut t.album),
            b"TCON" | b"TCO" => {
                id3_text(b, old, &mut t.genre);
                // "(17)" is a number in ID3v1's list.
                if let Some(k) = t.genre.get().strip_prefix('(').and_then(|g| g.split(')').next()) {
                    let g = GENRES.get(number(k) as usize).copied().unwrap_or("");
                    t.genre.set(g);
                }
            }
            b"TYER" | b"TDRC" | b"TYE" => {
                id3_text(b, old, &mut x);
                t.year = number(x.get());
            }
            b"TRCK" | b"TRK" => {
                id3_text(b, old, &mut x);
                t.track = number(x.get());
            }
            b"APIC" | b"PIC" if t.cover.is_none() && got > 16 => {
                // Letters, the kind as text, what it shows, words, the picture.
                let after = if v == 2 { 4 } else { 1 + b[1..].iter().position(|&c| c == 0).unwrap_or(0) + 1 };
                let words = (after + 1).min(got);
                let skip = if b[0] == 1 || b[0] == 2 {
                    b[words..].chunks_exact(2).position(|c| c == [0, 0]).map(|k| 2 * k + 2)
                } else {
                    b[words..].iter().position(|&c| c == 0).map(|k| k + 1)
                };
                if let Some(k) = skip {
                    let k = words + k;
                    t.cover = Some(Cover { at: at + k as u64, len: len.saturating_sub(k) as u32 });
                }
            }
            _ => {}
        }
        at += len as u64;
    }
}

fn id3v1(s: &mut dyn Source, len: u64, old: Old, t: &mut Tags) {
    let mut b = [0u8; 128];
    if len < 128 || s.read(len - 128, &mut b) < 128 || &b[..3] != b"TAG" {
        return;
    }
    for (x, r) in [(&mut t.title, 3..33), (&mut t.artist, 33..63), (&mut t.album, 63..93)] {
        if x.is_empty() {
            old_text(&b[r], old, x);
        }
    }
    if t.year == 0 {
        t.year = core::str::from_utf8(&b[93..97]).map_or(0, number);
    }
    if t.track == 0 && b[125] == 0 {
        t.track = b[126] as u16;
    }
    if t.genre.is_empty() {
        t.genre.set(GENRES.get(b[127] as usize).copied().unwrap_or(""));
    }
}

/// ID3v1's list, as far as it goes before Winamp's additions.
const GENRES: [&str; 80] = [
    "Blues",
    "Classic Rock",
    "Country",
    "Dance",
    "Disco",
    "Funk",
    "Grunge",
    "Hip-Hop",
    "Jazz",
    "Metal",
    "New Age",
    "Oldies",
    "Other",
    "Pop",
    "R&B",
    "Rap",
    "Reggae",
    "Rock",
    "Techno",
    "Industrial",
    "Alternative",
    "Ska",
    "Death Metal",
    "Pranks",
    "Soundtrack",
    "Euro-Techno",
    "Ambient",
    "Trip-Hop",
    "Vocal",
    "Jazz+Funk",
    "Fusion",
    "Trance",
    "Classical",
    "Instrumental",
    "Acid",
    "House",
    "Game",
    "Sound Clip",
    "Gospel",
    "Noise",
    "AlternRock",
    "Bass",
    "Soul",
    "Punk",
    "Space",
    "Meditative",
    "Instrumental Pop",
    "Instrumental Rock",
    "Ethnic",
    "Gothic",
    "Darkwave",
    "Techno-Industrial",
    "Electronic",
    "Pop-Folk",
    "Eurodance",
    "Dream",
    "Southern Rock",
    "Comedy",
    "Cult",
    "Gangsta",
    "Top 40",
    "Christian Rap",
    "Pop/Funk",
    "Jungle",
    "Native American",
    "Cabaret",
    "New Wave",
    "Psychadelic",
    "Rave",
    "Showtunes",
    "Trailer",
    "Lo-Fi",
    "Tribal",
    "Acid Punk",
    "Acid Jazz",
    "Polka",
    "Retro",
    "Musical",
    "Rock & Roll",
    "Hard Rock",
];

/// Vorbis comments: whose program, how many, then `NAME=value`.
fn comments(s: &mut dyn Source, mut at: u64, end: u64, t: &mut Tags) {
    let mut w = [0u8; 4];
    let mut long = |s: &mut dyn Source, at: u64| (s.read(at, &mut w) == 4).then(|| le(&w) as u64);
    let Some(k) = long(s, at) else { return };
    at += 4 + k;
    let Some(n) = long(s, at) else { return };
    at += 4;
    let mut b = [0u8; PART];
    for _ in 0..n.min(200) {
        let Some(k) = long(s, at) else { return };
        at += 4;
        if at + k > end {
            return;
        }
        let got = s.read(at, &mut b[..(k as usize).min(PART)]);
        let text = match core::str::from_utf8(&b[..got]) {
            Ok(x) => x,
            Err(e) => core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
        };
        if let Some((key, v)) = text.split_once('=') {
            t.named(key, v);
        }
        at += k;
    }
}

fn flac(s: &mut dyn Source, t: &mut Tags) {
    let mut h = [0u8; 10];
    s.read(0, &mut h);
    let mut at = if &h[..3] == b"ID3" { 10 + soft(&h[6..10]) as u64 } else { 0 };
    let mut b = [0u8; 4];
    if s.read(at, &mut b) < 4 || &b != b"fLaC" {
        return;
    }
    at += 4;
    for _ in 0..200 {
        if s.read(at, &mut b) < 4 {
            return;
        }
        let (last, kind, len) = (b[0] & 0x80 != 0, b[0] & 0x7F, be(&b[1..]) as u64);
        at += 4;
        match kind {
            4 => comments(s, at, at + len, t),
            6 if t.cover.is_none() => {
                let mut c = [0u8; 4];
                let mut to = at + 4;
                for add in [0, 16] {
                    s.read(to, &mut c);
                    to += 4 + be(&c) as u64 + add;
                }
                if s.read(to, &mut c) == 4 && to + 4 + be(&c) as u64 <= at + len {
                    t.cover = Some(Cover { at: to + 4, len: be(&c) as u32 });
                }
            }
            _ => {}
        }
        at += len;
        if last {
            return;
        }
    }
}

/// The second packet of an Ogg file without its page headers, as far as
/// `PACKET` bytes; longer ones hold a picture at the end.
struct Packet<'a> {
    b: &'a [u8],
}
impl Source for Packet<'_> {
    fn read(&mut self, at: u64, buf: &mut [u8]) -> usize {
        self.b.read(at, buf)
    }
}
const PACKET: usize = 6000;

fn ogg(s: &mut dyn Source, t: &mut Tags) {
    let mut all = [0u8; PACKET];
    let (mut n, mut at, mut packet) = (0, 0u64, 0);
    'pages: for _ in 0..8 {
        let mut h = [0u8; 27];
        let mut lace = [0u8; 255];
        if s.read(at, &mut h) < 27 || &h[..4] != b"OggS" {
            break;
        }
        let m = h[26] as usize;
        s.read(at + 27, &mut lace[..m]);
        at += 27 + m as u64;
        for &l in &lace[..m] {
            let l = l as usize;
            if packet == 1 {
                let k = l.min(PACKET - n);
                n += s.read(at, &mut all[n..n + k]);
                if k < l {
                    break 'pages;
                }
            }
            at += l as u64;
            if l < 255 {
                packet += 1;
                if packet == 2 {
                    break 'pages;
                }
            }
        }
    }
    let b = &all[..n];
    let from = if b.starts_with(b"\x03vorbis") {
        7
    } else if b.starts_with(b"OpusTags") {
        8
    } else {
        return;
    };
    comments(&mut Packet { b }, from, u64::MAX, t);
}

fn riff(s: &mut dyn Source, old: Old, t: &mut Tags) {
    let mut h = [0u8; 12];
    if s.read(0, &mut h) < 12 || &h[..4] != b"RIFF" {
        return;
    }
    let mut at = 12u64;
    for _ in 0..64 {
        let mut c = [0u8; 12];
        if s.read(at, &mut c) < 8 {
            return;
        }
        let len = le(&c[4..8]) as u64;
        if &c[..4] == b"LIST" && &c[8..12] == b"INFO" {
            let (mut p, end) = (at + 12, at + 8 + len);
            while p + 8 <= end {
                let mut i = [0u8; 8];
                let mut b = [0u8; 128];
                if s.read(p, &mut i) < 8 {
                    return;
                }
                let k = le(&i[4..8]);
                let got = s.read(p + 8, &mut b[..k.min(128)]);
                let mut x = Text::NONE;
                old_text(&b[..got], old, &mut x);
                match &i[..4] {
                    b"INAM" => t.title = x,
                    b"IART" => t.artist = x,
                    b"IPRD" => t.album = x,
                    b"IGNR" => t.genre = x,
                    b"ICRD" => t.year = number(x.get()),
                    b"ITRK" => t.track = number(x.get()),
                    _ => {}
                }
                p += 8 + (k + (k & 1)) as u64;
            }
        }
        at += 8 + len + (len & 1);
    }
}

/// The length of a FLAC file from its first block, without a decoder.
pub fn flac_ms(s: &mut dyn Source) -> u64 {
    let mut h = [0u8; 10];
    s.read(0, &mut h);
    let at = if &h[..3] == b"ID3" { 10 + soft(&h[6..10]) as u64 } else { 0 };
    let mut b = [0u8; 42];
    if s.read(at, &mut b) < 42 || &b[..4] != b"fLaC" || b[4] & 0x7F != 0 {
        return 0;
    }
    let rate = be(&b[18..21]) as u64 >> 4;
    let total = ((b[21] & 15) as u64) << 32 | be(&b[22..26]) as u64;
    total * 1000 / rate.max(1)
}

/// What the file of `len` bytes says about itself.
pub fn read(s: &mut dyn Source, len: u64, old: Old) -> Tags {
    let mut t = Tags::NONE;
    let mut h = [0u8; 4];
    s.read(0, &mut h);
    match &h {
        b"RIFF" => riff(s, old, &mut t),
        b"OggS" => ogg(s, &mut t),
        b"fLaC" => flac(s, &mut t),
        _ => {
            id3v2(s, old, &mut t);
            flac(s, &mut t);
            id3v1(s, len, old, &mut t);
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::vec::Vec;

    fn none(_: &[u8], _: &mut [u8]) -> usize {
        0
    }
    fn of(b: &[u8]) -> Tags {
        let mut s = b;
        read(&mut s, b.len() as u64, none)
    }
    fn frame(name: &[u8], body: &[u8]) -> Vec<u8> {
        let mut f = name.to_vec();
        f.extend((body.len() as u32).to_be_bytes());
        f.extend([0, 0]);
        f.extend(body);
        f
    }

    #[test]
    fn id3() {
        let mut b = Vec::new();
        b.extend(frame(b"TIT2", "\u{3}Đorđe".as_bytes()));
        let mut u = std::vec![1u8, 0xFF, 0xFE];
        u.extend("Ђорђе Б".encode_utf16().flat_map(|x| x.to_le_bytes()));
        b.extend(frame(b"TPE1", &u));
        b.extend(frame(b"TCON", b"\0(17)"));
        b.extend(frame(b"TYER", b"\x001987-05"));
        b.extend(frame(b"TRCK", b"\x003/12"));
        b.extend(frame(b"APIC", b"\0image/jpeg\0\x03front\0\xFF\xD8\xFFdata"));
        let mut all = b"ID3\x03\0\0".to_vec();
        let n = b.len();
        all.extend([(n >> 21) as u8 & 127, (n >> 14) as u8 & 127, (n >> 7) as u8 & 127, n as u8 & 127]);
        all.extend(&b);
        let t = of(&all);
        assert_eq!((t.title.get(), t.artist.get(), t.genre.get()), ("Đorđe", "Ђорђе Б", "Rock"));
        assert_eq!((t.year, t.track), (1987, 3));
        let c = t.cover.unwrap();
        assert_eq!(&all[c.at as usize..][..c.len as usize], b"\xFF\xD8\xFFdata");
        // Cut anywhere it still ends.
        for k in 0..all.len() {
            of(&all[..k]);
        }
    }

    #[test]
    fn id3_v1_and_old_letters() {
        fn old(r: &[u8], o: &mut [u8]) -> usize {
            assert_eq!(r, b"\xE8a\xE8ak");
            let s = "čačak";
            o[..s.len()].copy_from_slice(s.as_bytes());
            s.len()
        }
        let mut b = std::vec![0u8; 128];
        b[..8].copy_from_slice(b"TAG\xE8a\xE8ak");
        b[126] = 7;
        b[127] = 8;
        let mut s = &b[..];
        let t = read(&mut s, 128, old);
        assert_eq!((t.title.get(), t.track, t.genre.get()), ("čačak", 7, "Jazz"));
    }

    fn vorbis() -> Vec<u8> {
        let mut c = Vec::new();
        for (k, x) in ["Neo", "TITLE=Kolo", "artist=Trubači", "Date=2001"].iter().enumerate() {
            c.extend((x.len() as u32).to_le_bytes());
            c.extend(x.as_bytes());
            if k == 0 {
                c.extend(3u32.to_le_bytes());
            }
        }
        c
    }

    #[test]
    fn flac_and_ogg() {
        let c = vorbis();
        let mut f = b"fLaC\x04".to_vec();
        f.extend(&(c.len() as u32).to_be_bytes()[1..]);
        f.extend(&c);
        let mut p = Vec::new();
        p.extend(3u32.to_be_bytes());
        p.extend(9u32.to_be_bytes());
        p.extend(b"image/png");
        p.extend([0; 20]);
        p.extend(4u32.to_be_bytes());
        p.extend(b"\x89PNG");
        f.push(0x86);
        f.extend(&(p.len() as u32).to_be_bytes()[1..]);
        f.extend(&p);
        let t = of(&f);
        assert_eq!((t.title.get(), t.artist.get(), t.year), ("Kolo", "Trubači", 2001));
        let k = t.cover.unwrap();
        assert_eq!(&f[k.at as usize..][..k.len as usize], b"\x89PNG");

        let mut o = Vec::new();
        for body in [b"OpusHead".to_vec(), [b"OpusTags".to_vec(), vorbis()].concat()] {
            o.extend(b"OggS");
            o.extend([0; 22]);
            o.push(1);
            o.push(body.len() as u8);
            o.extend(body);
        }
        assert_eq!(of(&o).title.get(), "Kolo");
    }
}
