//! neo-png.library (alias png.datatype): PNG pictures, read row by row
//! (step 1607). Every colour type and depth of the format, without
//! interlacing; what is see-through is shown on white. No allocation: the
//! caller gives the memory.
//!
//! Inspired by: libpng (1995), stb_image (Sean Barrett, 2006), Amiga
//! datatypes (1992).

#![cfg_attr(not(test), no_std)]

pub const NAME: &str = "neo-png.library";
pub const VERSION: &str = "0.1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotPng,
    /// Adam7: rows come in seven passes. Not read yet.
    Interlaced,
    Damaged,
    /// The memory given is too small (`need` says how much).
    TooBig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Info {
    pub width: usize,
    pub height: usize,
    depth: usize,
    color: u8,
    interlaced: bool,
}

const SIGN: [u8; 8] = [0x89, b'P', b'N', b'G', 13, 10, 26, 10];

fn be32(b: &[u8], at: usize) -> Option<usize> {
    let b = b.get(at..at + 4)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

/// The picture's size, from its first 33 bytes.
pub fn info(d: &[u8]) -> Result<Info, Error> {
    if !d.starts_with(&SIGN) || d.get(12..16) != Some(b"IHDR") || d.len() < 29 {
        return Err(Error::NotPng);
    }
    let (width, height) = (be32(d, 16).unwrap_or(0), be32(d, 20).unwrap_or(0));
    let i = Info { width, height, depth: d[24] as usize, color: d[25], interlaced: d[28] != 0 };
    let good = match i.color {
        0 => matches!(i.depth, 1 | 2 | 4 | 8 | 16),
        3 => matches!(i.depth, 1 | 2 | 4 | 8),
        2 | 4 | 6 => matches!(i.depth, 8 | 16),
        _ => false,
    };
    if !good || width == 0 || height == 0 || width > 1 << 15 || height > 1 << 15 {
        return Err(Error::Damaged);
    }
    Ok(i)
}

impl Info {
    fn channels(&self) -> usize {
        match self.color {
            2 => 3,
            4 => 2,
            6 => 4,
            _ => 1,
        }
    }
    fn stride(&self) -> usize {
        (self.width * self.channels() * self.depth).div_ceil(8)
    }
    /// How much memory `decode` needs for a file of `len` bytes.
    pub fn need(&self, len: usize) -> usize {
        len + (self.stride() + 1) * self.height
    }
}

/// Calls `f` with each chunk's name and data.
fn chunks<'a>(d: &'a [u8], f: &mut dyn FnMut(&[u8], &'a [u8])) {
    let mut at = 8;
    while let (Some(n), Some(name)) = (be32(d, at), d.get(at + 4..at + 8)) {
        let end = (at + 8).saturating_add(n).min(d.len());
        f(name, &d[at + 8..end]);
        at = end.saturating_add(4);
    }
}

/// Reads the picture; `f` gets each row from the top, a pixel 0xRRGGBB
/// over white. `row` is at least as long as the picture is wide.
pub fn decode(d: &[u8], room: &mut [u8], row: &mut [u32], f: &mut dyn FnMut(usize, &[u32])) -> Result<Info, Error> {
    let i = info(d)?;
    if i.interlaced {
        return Err(Error::Interlaced);
    }
    if room.len() < i.need(d.len()) || row.len() < i.width {
        return Err(Error::TooBig);
    }
    let (packed, raw) = room.split_at_mut(d.len());
    let (mut n, mut palette, mut clear): (usize, &[u8], &[u8]) = (0, &[], &[]);
    chunks(d, &mut |name, c| match name {
        b"IDAT" => {
            packed[n..n + c.len()].copy_from_slice(c);
            n += c.len();
        }
        b"PLTE" => palette = c,
        b"tRNS" => clear = c,
        _ => {}
    });
    // The two bytes of zlib's head before the deflated rows.
    let packed = packed[..n].get(2..).ok_or(Error::Damaged)?;
    let stride = i.stride();
    let raw = &mut raw[..(stride + 1) * i.height];
    // A cut file still shows the rows it has.
    let have = match neo_zip::inflate::inflate(packed, raw) {
        Ok(n) => n / (stride + 1),
        Err(_) => return Err(Error::Damaged),
    };
    let step = (i.channels() * i.depth).div_ceil(8);
    for y in 0..have.min(i.height) {
        let (above, now) = raw.split_at_mut(y * (stride + 1));
        let up: &[u8] = if y > 0 { &above[(y - 1) * (stride + 1) + 1..] } else { &[] };
        let filter = now[0];
        let now = &mut now[1..1 + stride];
        unfilter(filter, now, up, step)?;
        for (x, p) in row[..i.width].iter_mut().enumerate() {
            *p = pixel(&i, now, x, palette, clear);
        }
        f(y, &row[..i.width]);
    }
    Ok(i)
}

fn unfilter(filter: u8, now: &mut [u8], up: &[u8], step: usize) -> Result<(), Error> {
    let above = |k: usize| up.get(k).copied().unwrap_or(0);
    for k in 0..now.len() {
        let left = if k >= step { now[k - step] } else { 0 };
        let add = match filter {
            0 => return Ok(()),
            1 => left,
            2 => above(k),
            3 => ((left as u16 + above(k) as u16) / 2) as u8,
            4 => {
                let (a, b) = (left as i32, above(k) as i32);
                let c = if k >= step { above(k - step) as i32 } else { 0 };
                let p = a + b - c;
                let (da, db, dc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
                if da <= db && da <= dc {
                    a as u8
                } else if db <= dc {
                    b as u8
                } else {
                    c as u8
                }
            }
            _ => return Err(Error::Damaged),
        };
        now[k] = now[k].wrapping_add(add);
    }
    Ok(())
}

fn pixel(i: &Info, row: &[u8], x: usize, palette: &[u8], clear: &[u8]) -> u32 {
    let n = i.channels();
    // One channel's value as stored (its upper byte for 16 bits).
    let at = |c: usize| match i.depth {
        8 => row[x * n + c] as u32,
        16 => row[(x * n + c) * 2] as u32,
        d => (row[x * d / 8] >> (8 - d - x * d % 8)) as u32 & ((1 << d) - 1),
    };
    let grey = |v: u32| if i.depth < 8 { v * 255 / ((1 << i.depth) - 1) } else { v };
    // The one colour a picture without alpha may have see-through.
    let key = |c: usize| clear.get(c * 2 + usize::from(i.depth < 16)).map(|v| *v as u32);
    let (r, g, b, a) = match i.color {
        0 => {
            let v = at(0);
            let a = if clear.len() >= 2 && key(0) == Some(v) { 0 } else { 255 };
            (grey(v), grey(v), grey(v), a)
        }
        2 => {
            let (r, g, b) = (at(0), at(1), at(2));
            let a =
                if clear.len() >= 6 && key(0) == Some(r) && key(1) == Some(g) && key(2) == Some(b) { 0 } else { 255 };
            (r, g, b, a)
        }
        3 => {
            let v = at(0) as usize;
            let p = |c: usize| palette.get(v * 3 + c).copied().unwrap_or(0) as u32;
            (p(0), p(1), p(2), clear.get(v).copied().unwrap_or(255) as u32)
        }
        4 => (at(0), at(0), at(0), at(1)),
        _ => (at(0), at(1), at(2), at(3)),
    };
    let on = |v: u32| (v * a + 255 * (255 - a) + 127) / 255;
    on(r) << 16 | on(g) << 8 | on(b)
}

#[cfg(test)]
mod tests;
