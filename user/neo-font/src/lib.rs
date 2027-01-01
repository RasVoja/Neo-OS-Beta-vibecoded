//! neo-font.library (Amiga alias `diskfont.library`), step 631 first part
//! (docs/ROADMAP-1.0.md, base fonts): reads TrueType and OpenType font
//! files (DejaVu, Liberation and any other): the table directory, the
//! names (family, style, version, licence), the number of glyphs and the
//! character map (cmap formats 4 and 12), and says whether a font carries
//! every letter of Serbian Latin and Cyrillic (č ć đ š ž, ђ ћ џ љ њ ј and
//! the rest), so Neo never shows a box instead of a letter.
//!
//! `draw` makes the letters: widths, outlines and grey pictures (step
//! 1602), for Quill's page and its PDF. The desk itself still
//! uses its bitmap font.
//!
//! No allocation: the font file is a byte slice the caller gives.
//!
//! Inspired by: diskfont.library and FONTS: (AmigaOS, 1985; outline fonts
//! in 2.0, 1990), TrueType (Apple, 1991), fontconfig's coverage checks
//! (Keith Packard, 2000s).
#![no_std]

#[cfg(test)]
mod tests;

pub mod draw;
pub mod names;
pub mod screen;
pub mod shape;

pub const ALIAS: &str = "diskfont.library";
pub const VERSION: &str = "0.3";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NotFont,
    Short,
    NoCmap,
}

impl Error {
    pub fn text(self) -> &'static str {
        match self {
            Error::NotFont => "not a TrueType or OpenType font",
            Error::Short => "the font file is cut short",
            Error::NoCmap => "the font has no Unicode character map",
        }
    }
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*b.get(at)?, *b.get(at + 1)?, *b.get(at + 2)?, *b.get(at + 3)?]))
}

/// A font file read in place.
#[derive(Clone, Copy)]
pub struct Font<'a> {
    data: &'a [u8],
    tables: usize,
    cmap: &'a [u8],
    pub glyphs: u16,
    pub outlines: &'static str,
}

impl<'a> Font<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Font<'a>, Error> {
        let tag = be32(data, 0).ok_or(Error::NotFont)?;
        let outlines = match tag {
            0x0001_0000 | 0x7472_7565 => "TrueType",
            0x4F54_544F => "OpenType (CFF)",
            _ => return Err(Error::NotFont),
        };
        let tables = be16(data, 4).ok_or(Error::Short)? as usize;
        let mut f = Font { data, tables, cmap: &[], glyphs: 0, outlines };
        if 12 + 16 * tables > data.len() {
            return Err(Error::Short);
        }
        f.glyphs = f.table(b"maxp").and_then(|m| be16(m, 4)).unwrap_or(0);
        let cmap = f.table(b"cmap").ok_or(Error::NoCmap)?;
        // The best Unicode subtable: format 12 (all planes), else 4.
        let n = be16(cmap, 2).ok_or(Error::Short)? as usize;
        let mut best: Option<(u16, &[u8])> = None;
        for i in 0..n {
            let rec = 4 + 8 * i;
            let (pid, eid) = (be16(cmap, rec).ok_or(Error::Short)?, be16(cmap, rec + 2).ok_or(Error::Short)?);
            let off = be32(cmap, rec + 4).ok_or(Error::Short)? as usize;
            let unicode = pid == 0 || (pid == 3 && (eid == 1 || eid == 10));
            let Some(sub) = cmap.get(off..) else { continue };
            let Some(format) = be16(sub, 0) else { continue };
            if unicode && (format == 4 || format == 12) && best.is_none_or(|(f, _)| format > f) {
                best = Some((format, sub));
            }
        }
        f.cmap = best.ok_or(Error::NoCmap)?.1;
        Ok(f)
    }

    /// A table by its tag.
    pub fn table(&self, tag: &[u8; 4]) -> Option<&'a [u8]> {
        for i in 0..self.tables {
            let rec = 12 + 16 * i;
            if self.data.get(rec..rec + 4)? == tag {
                let off = be32(self.data, rec + 8)? as usize;
                let len = be32(self.data, rec + 12)? as usize;
                return self.data.get(off..off + len);
            }
        }
        None
    }

    /// The glyph for a character (0: none, the box).
    pub fn glyph(&self, c: char) -> u16 {
        let c = c as u32;
        let s = self.cmap;
        match be16(s, 0) {
            Some(4) => {
                if c > 0xFFFF {
                    return 0;
                }
                let segs = be16(s, 6).unwrap_or(0) as usize / 2;
                let ends = 14;
                let starts = ends + 2 * segs + 2;
                let deltas = starts + 2 * segs;
                let ranges = deltas + 2 * segs;
                for k in 0..segs {
                    let end = be16(s, ends + 2 * k).unwrap_or(0) as u32;
                    if c > end {
                        continue;
                    }
                    let start = be16(s, starts + 2 * k).unwrap_or(0) as u32;
                    if c < start {
                        return 0;
                    }
                    let delta = be16(s, deltas + 2 * k).unwrap_or(0);
                    let ro = be16(s, ranges + 2 * k).unwrap_or(0) as usize;
                    if ro == 0 {
                        return (c as u16).wrapping_add(delta);
                    }
                    let at = ranges + 2 * k + ro + 2 * (c - start) as usize;
                    let g = be16(s, at).unwrap_or(0);
                    return if g == 0 { 0 } else { g.wrapping_add(delta) };
                }
                0
            }
            Some(12) => {
                let groups = be32(s, 12).unwrap_or(0) as usize;
                for k in 0..groups {
                    let g = 16 + 12 * k;
                    let (a, b, first) =
                        (be32(s, g).unwrap_or(0), be32(s, g + 4).unwrap_or(0), be32(s, g + 8).unwrap_or(0));
                    if (a..=b).contains(&c) {
                        return (first + c - a) as u16;
                    }
                }
                0
            }
            _ => 0,
        }
    }

    /// Name `id` (1 family, 2 style, 5 version, 13 licence) into `out`, from
    /// the Windows Unicode (UTF-16) or the Mac Roman record.
    pub fn name<'b>(&self, id: u16, out: &'b mut [u8]) -> &'b str {
        let Some(t) = self.table(b"name") else { return "" };
        let count = be16(t, 2).unwrap_or(0) as usize;
        let strings = be16(t, 4).unwrap_or(0) as usize;
        let mut found: Option<(u16, usize, usize)> = None;
        for i in 0..count {
            let r = 6 + 12 * i;
            let (pid, eid, nid) = (be16(t, r).unwrap_or(9), be16(t, r + 2).unwrap_or(9), be16(t, r + 6).unwrap_or(0));
            if nid != id {
                continue;
            }
            let (len, off) = (be16(t, r + 8).unwrap_or(0) as usize, be16(t, r + 10).unwrap_or(0) as usize);
            if pid == 3 && eid == 1 {
                found = Some((3, strings + off, len));
                break;
            }
            if pid == 1 && eid == 0 && found.is_none() {
                found = Some((1, strings + off, len));
            }
        }
        let Some((pid, at, len)) = found else { return "" };
        let Some(raw) = t.get(at..at + len) else { return "" };
        let mut n = 0;
        let mut push = |c: char, out: &mut [u8]| {
            let mut b = [0u8; 4];
            let s = c.encode_utf8(&mut b);
            if n + s.len() <= out.len() {
                out[n..n + s.len()].copy_from_slice(s.as_bytes());
                n += s.len();
            }
        };
        if pid == 3 {
            let units = raw.chunks(2).map(|p| u16::from_be_bytes([p[0], *p.get(1).unwrap_or(&0)]));
            for c in char::decode_utf16(units) {
                push(c.unwrap_or('?'), out);
            }
        } else {
            for &b in raw {
                push(if b.is_ascii() { b as char } else { '?' }, out);
            }
        }
        core::str::from_utf8(&out[..n]).unwrap_or("")
    }
}

/// Every letter Serbian needs, both scripts, both cases, and the marks
/// of print („ “ ’ – …).
pub const SERBIAN: &str = "ABCČĆDĐEFGHIJKLMNOPRSŠTUVZŽabcčćdđefghijklmnoprsštuvzž\
АБВГДЂЕЖЗИЈКЛЉМНЊОПРСТЋУФХЦЧЏШабвгдђежзијклљмнњопрстћуфхцчџш„“’–…";

/// The Serbian letters the font lacks, into `out`; how many there are.
pub fn missing_serbian(f: &Font, out: &mut [char; 16]) -> usize {
    let mut n = 0;
    for c in SERBIAN.chars() {
        if f.glyph(c) == 0 {
            if n < out.len() {
                out[n] = c;
            }
            n += 1;
        }
    }
    n
}
