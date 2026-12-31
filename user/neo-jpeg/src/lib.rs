//! neo-jpeg.library (alias jpeg.datatype): JPEG pictures for Neo (step
//! 739, docs/ROADMAP-1.0.md, *Camera in 1.0*).
//!
//! - Baseline JPEG (huffman, 8-bit), grey or YCbCr with 4:4:4, 4:2:2,
//!   4:2:0 and 4:1:1 sampling, restart markers: what cameras, phones,
//!   the web and MJPEG webcam frames (step 738) send.
//! - Decoded one row of MCUs at a time into a band the caller gives
//!   (`width x 16` pixels), so a big photo needs no big buffer; the
//!   caller makes a thumbnail or writes QOI from each band.
//! - `QoiWriter` writes the bands as a QOI picture (what `GRAB` saves and
//!   the desk shows).
//! - Progressive and 12-bit JPEG, arithmetic coding and CMYK are refused
//!   with a clear word (they come later).
//!
//! No allocation, no unsafe. Inspired by: jpeg.datatype (AmigaOS 3.0,
//! 1992), the IJG libjpeg (Independent JPEG Group, 1991), ITU-T T.81
//! (1992); Serbian angle: the photos of a Serbian school trip open the
//! same in Album as anywhere else.

#![cfg_attr(not(test), no_std)]

pub mod enc;
pub mod qoi;

pub const NAME: &str = "neo-jpeg.library";
pub const ALIAS: &str = "jpeg.datatype";
pub const VERSION: &str = "0.1";

/// Widest picture: the band is `MAX_W * 16` pixels.
pub const MAX_W: usize = 8192;
pub const MAX_H: usize = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotJpeg,
    Progressive,
    Arithmetic,
    Precision,
    TooBig,
    Components,
    Damaged(&'static str),
}

impl Error {
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Error::NotJpeg => ("nije JPEG", "not a JPEG"),
            Error::Progressive => ("progresivni JPEG (dolazi kasnije)", "a progressive JPEG (comes later)"),
            Error::Arithmetic => ("aritmetičko kodiranje (dolazi kasnije)", "arithmetic coding (comes later)"),
            Error::Precision => ("12-bitni JPEG (dolazi kasnije)", "a 12-bit JPEG (comes later)"),
            Error::TooBig => ("veća od 8192 x 8192", "larger than 8192 x 8192"),
            Error::Components => ("CMYK ili neobične boje (dolazi kasnije)", "CMYK or unusual colours (comes later)"),
            Error::Damaged(_) => ("oštećen fajl", "a damaged file"),
        }
    }
}

/// What the header says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub width: usize,
    pub height: usize,
    pub components: usize,
    pub progressive: bool,
    /// Luma sampling (h, v): (1, 1) is 4:4:4, (2, 2) 4:2:0.
    pub sampling: (u8, u8),
}

const ZIGZAG: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21,
    28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54,
    47, 55, 62, 63,
];

#[derive(Clone, Copy)]
struct Huff {
    /// For each length 1..=16: the largest code (-1 if none) and where its values start.
    maxcode: [i32; 18],
    valptr: [i32; 17],
    mincode: [i32; 17],
    vals: [u8; 256],
    /// Fast path: the first 9 bits -> (length, value), length 0 = slow path.
    fast: [(u8, u8); 512],
    present: bool,
}

const EMPTY_HUFF: Huff =
    Huff { maxcode: [-1; 18], valptr: [0; 17], mincode: [0; 17], vals: [0; 256], fast: [(0, 0); 512], present: false };

impl Huff {
    fn build(counts: &[u8; 16], vals: &[u8]) -> Result<Huff, Error> {
        let mut h = EMPTY_HUFF;
        h.vals[..vals.len()].copy_from_slice(vals);
        let mut code = 0i32;
        let mut k = 0i32;
        for len in 1..=16 {
            let n = counts[len - 1] as i32;
            h.valptr[len] = k;
            h.mincode[len] = code;
            if n > 0 {
                // The fast table for short codes.
                if len <= 9 {
                    for i in 0..n {
                        let c = (code + i) << (9 - len);
                        for f in 0..(1 << (9 - len)) {
                            h.fast[(c + f) as usize] = (len as u8, vals[(k + i) as usize]);
                        }
                    }
                }
                code += n;
                k += n;
                h.maxcode[len] = code - 1;
            } else {
                h.maxcode[len] = -1;
            }
            if code > (1 << len) {
                return Err(Error::Damaged("huffman table"));
            }
            code <<= 1;
        }
        h.maxcode[17] = i32::MAX;
        h.present = true;
        Ok(h)
    }
}

#[derive(Clone, Copy, Default)]
struct Comp {
    id: u8,
    h: usize,
    v: usize,
    tq: usize,
    td: usize,
    ta: usize,
    pred: i32,
}

/// Reads entropy-coded bits, skipping the stuffed zero after 0xFF.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    acc: u32,
    n: u32,
    /// A marker was met: no more data bytes until it is handled.
    marker: bool,
    /// Zero bytes put in past the end of the file (no marker met): the
    /// file was cut short, and the picture is refused, never shown
    /// half-read.
    past: u32,
}

impl<'a> Bits<'a> {
    fn fill(&mut self) {
        while self.n <= 24 {
            let mut b = 0u32;
            if !self.marker && self.at >= self.data.len() {
                self.past += 1;
            }
            if !self.marker && self.at < self.data.len() {
                let x = self.data[self.at];
                if x == 0xFF {
                    match self.data.get(self.at + 1) {
                        Some(0) => {
                            b = 0xFF;
                            self.at += 2;
                        }
                        _ => self.marker = true,
                    }
                } else {
                    b = x as u32;
                    self.at += 1;
                }
            }
            self.acc |= b << (24 - self.n);
            self.n += 8;
        }
    }
    fn bits(&mut self, k: u32) -> u32 {
        if k == 0 {
            return 0;
        }
        self.fill();
        let v = self.acc >> (32 - k);
        self.acc <<= k;
        self.n -= k;
        v
    }
    fn decode(&mut self, h: &Huff) -> Result<u8, Error> {
        self.fill();
        let (len, val) = h.fast[(self.acc >> 23) as usize];
        if len > 0 {
            self.acc <<= len;
            self.n -= len as u32;
            return Ok(val);
        }
        let mut code = 0i32;
        for len in 1..=16 {
            code = (code << 1) | self.bits(1) as i32;
            if code <= h.maxcode[len] {
                let i = h.valptr[len] + code - h.mincode[len];
                return Ok(h.vals[(i as usize) & 255]);
            }
        }
        Err(Error::Damaged("huffman code"))
    }
    /// At a restart marker: drop the bits left and step over RSTn.
    fn restart(&mut self) {
        self.acc = 0;
        self.n = 0;
        self.marker = false;
        while self.at + 1 < self.data.len() {
            if self.data[self.at] == 0xFF && (0xD0..=0xD7).contains(&self.data[self.at + 1]) {
                self.at += 2;
                return;
            }
            self.at += 1;
        }
    }
}

fn extend(v: u32, s: u32) -> i32 {
    if s == 0 {
        0
    } else if v < (1 << (s - 1)) {
        v as i32 - (1 << s) + 1
    } else {
        v as i32
    }
}

/// The 8x8 inverse DCT in fixed point (13 fraction bits), rows then
/// columns, then level shift and clamp.
fn idct(coef: &[i32; 64], out: &mut [u8; 64]) {
    // cos((2x+1) u pi / 16) * c(u), times 8192.
    const C: [[i32; 8]; 8] = {
        let mut t = [[0i32; 8]; 8];
        // Precomputed with exact values (no floating point in const fn on
        // older compilers): rows u, columns x.
        let v: [[i32; 8]; 8] = [
            [5793, 5793, 5793, 5793, 5793, 5793, 5793, 5793],
            [8035, 6811, 4551, 1598, -1598, -4551, -6811, -8035],
            [7568, 3135, -3135, -7568, -7568, -3135, 3135, 7568],
            [6811, -1598, -8035, -4551, 4551, 8035, 1598, -6811],
            [5793, -5793, -5793, 5793, 5793, -5793, -5793, 5793],
            [4551, -8035, 1598, 6811, -6811, -1598, 8035, -4551],
            [3135, -7568, 7568, -3135, -3135, 7568, -7568, 3135],
            [1598, -4551, 6811, -8035, 8035, -6811, 4551, -1598],
        ];
        let mut u = 0;
        while u < 8 {
            let mut x = 0;
            while x < 8 {
                t[u][x] = v[u][x];
                x += 1;
            }
            u += 1;
        }
        t
    };
    // One line of eight: rows u and 7 - x differ only in the sign of the
    // odd part, so half the products do for both ends (step 1479).
    let line = |c: [i64; 8]| -> [i64; 8] {
        let mut o = [0i64; 8];
        for x in 0..4 {
            let (mut even, mut odd) = (0i64, 0i64);
            for u in 0..4 {
                even += c[2 * u] * C[2 * u][x] as i64;
                odd += c[2 * u + 1] * C[2 * u + 1][x] as i64;
            }
            o[x] = even + odd;
            o[7 - x] = even - odd;
        }
        o
    };
    let mut tmp = [0i32; 64];
    // Rows below this one are all zero.
    let mut rows = 0;
    for y in 0..8 {
        let row = &coef[y * 8..y * 8 + 8];
        if row[1..].iter().all(|&c| c == 0) {
            if row[0] != 0 {
                tmp[y * 8..y * 8 + 8].fill((row[0] * C[0][0]) >> 11);
                rows = y + 1;
            }
            continue;
        }
        rows = y + 1;
        let o = line(core::array::from_fn(|u| row[u] as i64));
        for x in 0..8 {
            tmp[y * 8 + x] = (o[x] >> 11) as i32;
        }
    }
    let end = |s: i64| {
        // 2^17 times the sample: 13 fraction bits, 4 from the halves.
        let p = ((s >> 14) + 4) >> 3;
        (p + 128).clamp(0, 255) as u8
    };
    if rows <= 1 {
        // Only the first row: every column is flat.
        for x in 0..8 {
            let v = end(tmp[x] as i64 * C[0][0] as i64);
            for y in 0..8 {
                out[y * 8 + x] = v;
            }
        }
        return;
    }
    for x in 0..8 {
        let o = line(core::array::from_fn(|v| tmp[v * 8 + x] as i64));
        for y in 0..8 {
            out[y * 8 + x] = end(o[y]);
        }
    }
}

fn be16(d: &[u8], at: usize) -> Result<usize, Error> {
    match d.get(at..at + 2) {
        Some(b) => Ok(((b[0] as usize) << 8) | b[1] as usize),
        None => Err(Error::Damaged("cut short")),
    }
}

/// The header only: size, colours, kind.
pub fn info(data: &[u8]) -> Result<Info, Error> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return Err(Error::NotJpeg);
    }
    let mut at = 2;
    loop {
        while at < data.len() && data[at] == 0xFF && data.get(at + 1) == Some(&0xFF) {
            at += 1;
        }
        if at + 4 > data.len() || data[at] != 0xFF {
            return Err(Error::Damaged("no frame header"));
        }
        let m = data[at + 1];
        let len = be16(data, at + 2)?;
        match m {
            0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC9 | 0xCA => {
                let s = data.get(at + 4..at + 2 + len).ok_or(Error::Damaged("frame header"))?;
                if s.len() < 6 {
                    return Err(Error::Damaged("frame header"));
                }
                let n = s[5] as usize;
                let sampling = s.get(7).map_or((1, 1), |b| (b >> 4, b & 15));
                return Ok(Info {
                    width: ((s[3] as usize) << 8) | s[4] as usize,
                    height: ((s[1] as usize) << 8) | s[2] as usize,
                    components: n,
                    progressive: m == 0xC2 || m == 0xCA,
                    sampling,
                });
            }
            0xD9 | 0xDA => return Err(Error::Damaged("no frame header")),
            _ => at += 2 + len,
        }
    }
}

/// Decodes `data` band by band. `band` must hold `width * 16` pixels
/// (0xRRGGBB); `on_band(y, rows, pixels)` gets each band (`rows` lines of
/// `width`), top to bottom. Returns the header's facts.
pub fn decode(data: &[u8], band: &mut [u32], mut on_band: impl FnMut(usize, usize, &[u32])) -> Result<Info, Error> {
    let head = info(data)?;
    if head.progressive {
        return Err(Error::Progressive);
    }
    let mut qt = [[0u16; 64]; 4];
    let mut dc = [EMPTY_HUFF; 4];
    let mut ac = [EMPTY_HUFF; 4];
    // A camera's MJPEG leaves the standard's tables out (step 738);
    // a file's own take their place.
    {
        let mut s = &enc::STANDARD[..];
        while s.len() >= 17 {
            let mut counts = [0u8; 16];
            counts.copy_from_slice(&s[1..17]);
            let total: usize = counts.iter().map(|&c| c as usize).sum();
            let table = Huff::build(&counts, &s[17..17 + total])?;
            let to = if s[0] >> 4 == 0 { &mut dc } else { &mut ac };
            to[(s[0] & 15) as usize] = table;
            s = &s[17 + total..];
        }
    }
    let mut comps = [Comp::default(); 3];
    let mut ncomp = 0usize;
    let (mut w, mut h) = (0usize, 0usize);
    let mut restart = 0usize;
    let mut at = 2;
    loop {
        while at + 1 < data.len() && data[at] == 0xFF && data[at + 1] == 0xFF {
            at += 1;
        }
        if at + 4 > data.len() || data[at] != 0xFF {
            return Err(Error::Damaged("marker"));
        }
        let m = data[at + 1];
        let len = be16(data, at + 2)?;
        let seg = data.get(at + 4..at + 2 + len).ok_or(Error::Damaged("segment"))?;
        match m {
            0xDB => {
                let mut s = seg;
                while !s.is_empty() {
                    let (p, t) = ((s[0] >> 4) as usize, (s[0] & 15) as usize);
                    if p > 1 {
                        return Err(Error::Damaged("quantisation table"));
                    }
                    if t > 3 {
                        return Err(Error::Damaged("quantisation table"));
                    }
                    let size = if p == 0 { 64 } else { 128 };
                    let body = s.get(1..1 + size).ok_or(Error::Damaged("quantisation table"))?;
                    for i in 0..64 {
                        qt[t][ZIGZAG[i] as usize] =
                            if p == 0 { body[i] as u16 } else { ((body[2 * i] as u16) << 8) | body[2 * i + 1] as u16 };
                    }
                    s = &s[1 + size..];
                }
            }
            0xC4 => {
                let mut s = seg;
                while s.len() >= 17 {
                    let (class, t) = ((s[0] >> 4) as usize, (s[0] & 15) as usize);
                    let mut counts = [0u8; 16];
                    counts.copy_from_slice(&s[1..17]);
                    let total: usize = counts.iter().map(|&c| c as usize).sum();
                    if t > 3 || total > 256 {
                        return Err(Error::Damaged("huffman table"));
                    }
                    let vals = s.get(17..17 + total).ok_or(Error::Damaged("huffman table"))?;
                    let table = Huff::build(&counts, vals)?;
                    if class == 0 {
                        dc[t] = table;
                    } else {
                        ac[t] = table;
                    }
                    s = &s[17 + total..];
                }
            }
            0xDD => restart = be16(data, at + 4)?,
            0xC0 | 0xC1 => {
                if seg.len() < 6 {
                    return Err(Error::Damaged("frame header"));
                }
                if seg[0] != 8 {
                    return Err(Error::Precision);
                }
                h = be16(seg, 1)?;
                w = be16(seg, 3)?;
                ncomp = seg[5] as usize;
                if ncomp != 1 && ncomp != 3 {
                    return Err(Error::Components);
                }
                if w == 0 || h == 0 || w > MAX_W || h > MAX_H {
                    return Err(Error::TooBig);
                }
                for (i, c) in comps.iter_mut().take(ncomp).enumerate() {
                    let b = seg.get(6 + 3 * i..9 + 3 * i).ok_or(Error::Damaged("frame header"))?;
                    *c = Comp {
                        id: b[0],
                        h: (b[1] >> 4) as usize,
                        v: (b[1] & 15) as usize,
                        tq: (b[2] & 3) as usize,
                        ..Comp::default()
                    };
                    if !(1..=4).contains(&c.h) || !(1..=4).contains(&c.v) {
                        return Err(Error::Damaged("sampling"));
                    }
                }
            }
            0xC2 | 0xCA => return Err(Error::Progressive),
            0xC3 | 0xC5..=0xC7 | 0xCB | 0xCD..=0xCF => return Err(Error::Damaged("lossless or hierarchical JPEG")),
            0xC9 => return Err(Error::Arithmetic),
            0xDA => {
                if ncomp == 0 {
                    return Err(Error::Damaged("no frame header"));
                }
                let n = *seg.first().ok_or(Error::Damaged("scan header"))? as usize;
                for i in 0..n {
                    let b = seg.get(1 + 2 * i..3 + 2 * i).ok_or(Error::Damaged("scan header"))?;
                    let (id, t) = (b[0], b[1]);
                    if let Some(c) = comps.iter_mut().take(ncomp).find(|c| c.id == id) {
                        c.td = (t >> 4) as usize & 3;
                        c.ta = (t & 15) as usize & 3;
                    }
                }
                at += 2 + len;
                let info = Info {
                    width: w,
                    height: h,
                    components: ncomp,
                    progressive: false,
                    sampling: (comps[0].h as u8, comps[0].v as u8),
                };
                scan(&data[at..], &comps[..ncomp], &qt, &dc, &ac, restart, w, h, band, &mut on_band)?;
                return Ok(info);
            }
            0xD9 => return Err(Error::Damaged("no picture")),
            _ => {}
        }
        at += 2 + len;
    }
}

#[allow(clippy::too_many_arguments)]
fn scan(
    data: &[u8],
    comps: &[Comp],
    qt: &[[u16; 64]; 4],
    dc: &[Huff; 4],
    ac: &[Huff; 4],
    restart: usize,
    w: usize,
    h: usize,
    band: &mut [u32],
    on_band: &mut impl FnMut(usize, usize, &[u32]),
) -> Result<(), Error> {
    let mut comps = [comps[0], *comps.get(1).unwrap_or(&comps[0]), *comps.get(2).unwrap_or(&comps[0])];
    let n = if comps[1].id == comps[0].id { 1 } else { 3 };
    let hmax = comps[..n].iter().map(|c| c.h).max().unwrap_or(1);
    let vmax = comps[..n].iter().map(|c| c.v).max().unwrap_or(1);
    if n == 1 {
        // One component: the MCU is one block, whatever the header says.
        comps[0].h = 1;
        comps[0].v = 1;
    }
    let (hm, vm) = if n == 1 { (1, 1) } else { (hmax, vmax) };
    let (mw, mh) = (8 * hm, 8 * vm);
    if band.len() < w * mh {
        return Err(Error::TooBig);
    }
    for c in comps[..n].iter() {
        if !dc[c.td].present || !ac[c.ta].present {
            return Err(Error::Damaged("a missing huffman table"));
        }
    }
    let (mcux, mcuy) = (w.div_ceil(mw), h.div_ceil(mh));
    // For each component: the two samples and the second one's share under
    // each pixel of an MCU row.
    let mut spread = [[(0u8, 0u8, 0i32); 32]; 3];
    for (s, c) in spread.iter_mut().zip(&comps[..n]) {
        let last = 8 * c.h as i32 - 1;
        for (x, o) in s.iter_mut().take(mw).enumerate() {
            let px = ((2 * x as i32 + 1) * c.h as i32 * 256) / (2 * hm as i32) - 128;
            *o = ((px >> 8).clamp(0, last) as u8, ((px >> 8) + 1).clamp(0, last) as u8, px & 255);
        }
    }
    let mut bits = Bits { data, at: 0, acc: 0, n: 0, marker: false, past: 0 };
    // One MCU's samples per component: up to 4x4 blocks of 64.
    let mut samples = [[0u8; 64 * 16]; 3];
    let mut count = 0usize;
    for my in 0..mcuy {
        for mx in 0..mcux {
            if restart > 0 && count > 0 && count % restart == 0 {
                bits.restart();
                for c in comps.iter_mut() {
                    c.pred = 0;
                }
            }
            count += 1;
            for (ci, c) in comps[..n].iter_mut().enumerate() {
                for by in 0..c.v {
                    for bx in 0..c.h {
                        let mut coef = [0i32; 64];
                        let t = bits.decode(&dc[c.td])? as u32;
                        if t > 16 {
                            return Err(Error::Damaged("dc"));
                        }
                        let diff = extend(bits.bits(t), t);
                        c.pred += diff;
                        coef[0] = c.pred * qt[c.tq][0] as i32;
                        let mut k = 1;
                        while k < 64 {
                            let rs = bits.decode(&ac[c.ta])?;
                            let (r, s) = ((rs >> 4) as usize, (rs & 15) as u32);
                            if s == 0 {
                                if r != 15 {
                                    break;
                                }
                                k += 16;
                                continue;
                            }
                            k += r;
                            if k > 63 {
                                return Err(Error::Damaged("ac"));
                            }
                            let z = ZIGZAG[k] as usize;
                            coef[z] = extend(bits.bits(s), s) * qt[c.tq][z] as i32;
                            k += 1;
                        }
                        let mut px = [0u8; 64];
                        idct(&coef, &mut px);
                        let stride = 8 * c.h;
                        for y in 0..8 {
                            let row = (by * 8 + y) * stride + bx * 8;
                            samples[ci][row..row + 8].copy_from_slice(&px[y * 8..y * 8 + 8]);
                        }
                    }
                }
            }
            // Colours into the band: a row of the MCU at a time, luma as it
            // is, chroma sampled less spread between its samples (bilinear,
            // inside the MCU), close to libjpeg's "fancy upsampling".
            let x0 = mx * mw;
            let across = mw.min(w - x0);
            for y in 0..mh {
                let mut line = [[0i16; 32]; 3];
                for ci in 0..n {
                    let c = &comps[ci];
                    let less = if ci == 0 { 0 } else { 128 };
                    if c.h == hm && c.v == vm {
                        let from = &samples[ci][y * 8 * c.h..][..across];
                        for (o, &s) in line[ci].iter_mut().zip(from) {
                            *o = s as i16 - less;
                        }
                        continue;
                    }
                    let (cw, ch) = (8 * c.h, 8 * c.v);
                    let py = ((2 * y as i32 + 1) * c.v as i32 * 256) / (2 * vm as i32) - 128;
                    let row = |yy: i32| &samples[ci][yy.clamp(0, ch as i32 - 1) as usize * cw..][..cw];
                    let (top, bottom, fy) = (row(py >> 8), row((py >> 8) + 1), py & 255);
                    for (o, &(a, b, fx)) in line[ci][..across].iter_mut().zip(&spread[ci]) {
                        let (a, b) = (a as usize, b as usize);
                        let t = top[a] as i32 * (256 - fx) + top[b] as i32 * fx;
                        let u = bottom[a] as i32 * (256 - fx) + bottom[b] as i32 * fx;
                        *o = ((t * (256 - fy) + u * fy + (1 << 15)) >> 16) as i16 - less;
                    }
                }
                let out = &mut band[y * w + x0..][..across];
                if n == 1 {
                    for (o, &l) in out.iter_mut().zip(&line[0]) {
                        *o = l as u32 * 0x01_0101;
                    }
                } else {
                    neo_fast::colour(out, &line[0], &line[1], &line[2]);
                }
            }
        }
        let y0 = my * mh;
        let rows = mh.min(h - y0);
        if bits.past > 0 {
            return Err(Error::Damaged("cut short"));
        }
        on_band(y0, rows, &band[..rows * w]);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
