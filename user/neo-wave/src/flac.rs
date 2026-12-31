//! Step 1531: FLAC, decoded natively, from the format's own description
//! (RFC 9639): 4 to 24 bits, any rate, mono and stereo (of more channels
//! the first two play), every sample exactly as it was recorded.
//!
//! - `open` reads the start: the stream's facts, the seek table and the
//!   cue sheet (a whole disc in one file has its tracks in it).
//! - `frames` gives stereo frames, 32 bits a side, as `full` does.
//! - `seek` goes to a sample: the seek table first, then halving.
//!
//! End user: every .flac plays. Power user: `SOUNDBOX <file.flac>`.
//!
//! Inspired by: FLAC (Josh Coalson, 2001; Xiph.Org).

use crate::full::Frame;
use crate::input::{Feed, Info, Source};

/// The longest block this decoder takes (the format's subset ends at
/// 16 384 samples).
const BLOCK: usize = 16_384;
/// Tracks of a cue sheet and points of a seek table that are kept.
pub const CUES: usize = 99;
const POINTS: usize = 256;

pub struct Flac {
    feed: Feed,
    info: Info,
    /// Where the first frame starts, and the file's length.
    first: u64,
    len: u64,
    /// Samples a block (the first block of a file with fixed ones).
    block: u32,
    points: [(u64, u64); POINTS],
    npoints: usize,
    /// The cue sheet's tracks: number and first sample.
    pub cues: [(u8, u64); CUES],
    pub ncues: usize,
    side: [[i32; BLOCK]; 2],
    have: usize,
    gone: usize,
    /// The first sample of the block in `side`.
    at: u64,
    /// Bits not yet used, at the top.
    hold: u64,
    nhold: u32,
    crc: u16,
}

type Got<T> = Result<T, Stop>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// The file ended.
    End,
    /// Not what it should be: the next frame is looked for.
    Bad,
}

impl Default for Flac {
    fn default() -> Self {
        Flac::new()
    }
}

const fn crc16_table() -> [u16; 256] {
    let mut t = [0u16; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = (i as u16) << 8;
        let mut k = 0;
        while k < 8 {
            c = if c & 0x8000 != 0 { c << 1 ^ 0x8005 } else { c << 1 };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}
static CRC16: [u16; 256] = crc16_table();

fn crc8(b: &[u8]) -> u8 {
    b.iter().fold(0, |c, x| (0..8).fold(c ^ x, |c, _| if c & 0x80 != 0 { c << 1 ^ 7 } else { c << 1 }))
}

/// A frame's header.
#[derive(Clone, Copy, Debug)]
struct Head {
    size: usize,
    rate: u32,
    /// The channel assignment, 0 to 10.
    kind: u8,
    bits: u32,
    /// The first sample of the block.
    at: u64,
}

impl Flac {
    pub const fn new() -> Flac {
        Flac {
            feed: Feed::new(),
            info: Info { rate: 0, channels: 0, bits: 0, total: 0 },
            first: 0,
            len: 0,
            block: 0,
            points: [(0, 0); POINTS],
            npoints: 0,
            cues: [(0, 0); CUES],
            ncues: 0,
            side: [[0; BLOCK]; 2],
            have: 0,
            gone: 0,
            at: 0,
            hold: 0,
            nhold: 0,
            crc: 0,
        }
    }

    /// Reads the start of a file of `len` bytes.
    pub fn open(&mut self, s: &mut dyn Source, len: u64) -> Option<Info> {
        self.feed.forget();
        (self.len, self.npoints, self.ncues, self.have, self.gone) = (len, 0, 0, 0, 0);
        self.info = Info::default();
        let mut b = [0u8; 40];
        // An ID3v2 tag before it is passed over.
        let mut from = 0;
        if s.read(0, &mut b[..10]) == 10 {
            from = crate::mp3::id3_len(&b[..10]) as u64;
        }
        self.feed.go(from);
        if !self.feed.fill(s, &mut b[..4]) || &b[..4] != b"fLaC" {
            return None;
        }
        loop {
            if !self.feed.fill(s, &mut b[..4]) {
                return None;
            }
            let (last, kind) = (b[0] & 0x80 != 0, b[0] & 0x7F);
            let size = u32::from_be_bytes([0, b[1], b[2], b[3]]) as u64;
            let end = self.feed.place() + size;
            match kind {
                0 if size >= 34 && self.feed.fill(s, &mut b[..34]) => {
                    let w = u64::from_be_bytes([b[10], b[11], b[12], b[13], b[14], b[15], b[16], b[17]]);
                    self.block = u16::from_be_bytes([b[0], b[1]]) as u32;
                    self.info = Info {
                        rate: (w >> 44) as u32,
                        channels: (w >> 41 & 7) as u32 + 1,
                        bits: (w >> 36 & 31) as u32 + 1,
                        total: w & 0xF_FFFF_FFFF,
                    };
                }
                3 => {
                    // Every point, or one of many, so the whole file is covered.
                    let n = (size / 18) as usize;
                    let step = n.div_ceil(POINTS).max(1);
                    for k in 0..n {
                        if !self.feed.fill(s, &mut b[..18]) {
                            return None;
                        }
                        let v = |k: usize| b[k..k + 8].iter().fold(0u64, |a, &x| a << 8 | x as u64);
                        if k % step == 0 && v(0) != u64::MAX && self.npoints < POINTS {
                            self.points[self.npoints] = (v(0), v(8));
                            self.npoints += 1;
                        }
                    }
                }
                5 if size >= 396 => {
                    self.feed.go(self.feed.place() + 128 + 8 + 1 + 258);
                    let tracks = self.feed.byte(s)?;
                    for _ in 0..tracks {
                        if !self.feed.fill(s, &mut b[..36]) {
                            return None;
                        }
                        let from = b[..8].iter().fold(0u64, |a, &x| a << 8 | x as u64);
                        // An index of 01 is where the track is heard from.
                        let mut start = from;
                        for _ in 0..b[35] {
                            let mut i = [0u8; 12];
                            if !self.feed.fill(s, &mut i) {
                                return None;
                            }
                            if i[8] == 1 {
                                start = from + i[..8].iter().fold(0u64, |a, &x| a << 8 | x as u64);
                            }
                        }
                        // The lead-out (170, 255) is no track; data tracks have bit 7.
                        if !matches!(b[8], 170 | 255) && b[21] & 0x80 == 0 && self.ncues < CUES {
                            self.cues[self.ncues] = (b[8], start);
                            self.ncues += 1;
                        }
                    }
                }
                _ => {}
            }
            self.feed.go(end);
            if last {
                break;
            }
        }
        self.first = self.feed.place();
        (self.info.rate != 0 && self.info.bits >= 4 && self.info.bits <= 24).then_some(self.info)
    }

    fn bits(&mut self, s: &mut dyn Source, n: u32) -> Got<u32> {
        if n == 0 {
            return Ok(0);
        }
        while self.nhold < n {
            let b = self.feed.byte(s).ok_or(Stop::End)?;
            self.crc = self.crc << 8 ^ CRC16[(self.crc >> 8) as usize ^ b as usize];
            self.hold |= (b as u64) << (56 - self.nhold);
            self.nhold += 8;
        }
        let v = (self.hold >> (64 - n)) as u32;
        self.hold <<= n;
        self.nhold -= n;
        Ok(v)
    }

    fn signed(&mut self, s: &mut dyn Source, n: u32) -> Got<i32> {
        if n == 0 {
            return Ok(0);
        }
        Ok((self.bits(s, n)? as i32) << (32 - n) >> (32 - n))
    }

    /// Zeros before the next one.
    fn unary(&mut self, s: &mut dyn Source) -> Got<u32> {
        let mut n = 0;
        loop {
            if self.nhold == 0 {
                let b = self.bits(s, 8)?;
                self.hold = (b as u64) << 56;
                self.nhold = 8;
            }
            let z = self.hold.leading_zeros().min(self.nhold);
            n += z;
            self.nhold -= z;
            self.hold = if z >= 64 { 0 } else { self.hold << z };
            if self.nhold > 0 {
                self.hold <<= 1;
                self.nhold -= 1;
                return Ok(n);
            }
            if n > 1 << 20 {
                return Err(Stop::Bad);
            }
        }
    }

    /// The next frame's header, looked for byte by byte.
    fn head(&mut self, s: &mut dyn Source) -> Got<Head> {
        loop {
            let from = self.feed.place();
            if from >= self.len {
                return Err(Stop::End);
            }
            if self.feed.byte(s).ok_or(Stop::End)? != 0xFF {
                continue;
            }
            match self.head_at(s) {
                Ok(h) => {
                    // The CRC of the frame begins at its first byte.
                    let to = self.feed.place();
                    self.feed.go(from);
                    (self.crc, self.nhold, self.hold) = (0, 0, 0);
                    for _ in from..to {
                        self.bits(s, 8)?;
                    }
                    return Ok(h);
                }
                Err(Stop::End) => return Err(Stop::End),
                Err(Stop::Bad) => self.feed.go(from + 1),
            }
        }
    }

    /// The rest of a header after its first byte; Bad when it is none.
    fn head_at(&mut self, s: &mut dyn Source) -> Got<Head> {
        let mut h = [0u8; 16];
        h[0] = 0xFF;
        let mut n = 1;
        let next = |f: &mut Feed, s: &mut dyn Source, h: &mut [u8; 16], n: &mut usize| -> Got<u8> {
            let b = f.byte(s).ok_or(Stop::End)?;
            h[*n] = b;
            *n += 1;
            Ok(b)
        };
        let b1 = next(&mut self.feed, s, &mut h, &mut n)?;
        if b1 & 0xFE != 0xF8 {
            return Err(Stop::Bad);
        }
        let b2 = next(&mut self.feed, s, &mut h, &mut n)?;
        let b3 = next(&mut self.feed, s, &mut h, &mut n)?;
        let (sz, rt, kind, bt) = (b2 >> 4, b2 & 15, b3 >> 4, b3 >> 1 & 7);
        if sz == 0 || rt == 15 || kind > 10 || bt == 3 || b3 & 1 != 0 {
            return Err(Stop::Bad);
        }
        // The number, written as a long UTF-8.
        let first = next(&mut self.feed, s, &mut h, &mut n)?;
        let more = first.leading_ones();
        if more == 1 || more == 8 {
            return Err(Stop::Bad);
        }
        let mut number = (first as u64) & (0x7Fu64 >> more);
        for _ in 1..more {
            let b = next(&mut self.feed, s, &mut h, &mut n)?;
            if b & 0xC0 != 0x80 {
                return Err(Stop::Bad);
            }
            number = number << 6 | (b & 0x3F) as u64;
        }
        let mut word = |f: &mut Feed, s: &mut dyn Source, bytes: usize| -> Got<u32> {
            let mut v = 0;
            for _ in 0..bytes {
                v = v << 8 | next(f, s, &mut h, &mut n)? as u32;
            }
            Ok(v)
        };
        let size = match sz {
            1 => 192,
            2..=5 => 576 << (sz - 2),
            6 => word(&mut self.feed, s, 1)? + 1,
            7 => word(&mut self.feed, s, 2)? + 1,
            _ => 256 << (sz - 8),
        } as usize;
        let rate = match rt {
            0 => self.info.rate,
            12 => word(&mut self.feed, s, 1)? * 1000,
            13 => word(&mut self.feed, s, 2)?,
            14 => word(&mut self.feed, s, 2)? * 10,
            k => [88_200, 176_400, 192_000, 8_000, 16_000, 22_050, 24_000, 32_000, 44_100, 48_000, 96_000]
                [k as usize - 1],
        };
        let bits = [self.info.bits, 8, 12, 0, 16, 20, 24, 32][bt as usize];
        let crc = self.feed.byte(s).ok_or(Stop::End)?;
        if crc8(&h[..n]) != crc || size > BLOCK || bits > 24 {
            return Err(Stop::Bad);
        }
        let at = if b1 & 1 != 0 { number } else { number * self.block.max(1) as u64 };
        Ok(Head { size, rate, kind, bits, at })
    }

    /// The next block into `side`.
    fn block(&mut self, s: &mut dyn Source) -> Got<()> {
        loop {
            let h = self.head(s)?;
            let again = self.feed.place();
            match self.body(s, &h) {
                Ok(()) => {
                    (self.have, self.gone, self.at) = (h.size, 0, h.at);
                    return Ok(());
                }
                Err(Stop::End) => return Err(Stop::End),
                Err(Stop::Bad) => self.feed.go(again),
            }
        }
    }

    fn body(&mut self, s: &mut dyn Source, h: &Head) -> Got<()> {
        let _ = h.rate;
        let channels = if h.kind < 8 { h.kind as usize + 1 } else { 2 };
        for ch in 0..channels {
            // The side channel has one bit more.
            let wide = matches!((h.kind, ch), (8, 1) | (9, 0) | (10, 1)) as u32;
            // Channels past the second are read over the second's place
            // only after it was used: they go to a place that is left.
            let to = if ch < 2 { ch } else { 1 };
            if ch >= 2 {
                // Kept: the second channel must survive the others.
                self.skip(s, h.size, h.bits)?;
                continue;
            }
            self.subframe(s, to, h.size, h.bits + wide)?;
        }
        // The rest of the last byte, then the frame's CRC.
        let odd = self.nhold % 8;
        self.bits(s, odd)?;
        let want = self.crc;
        let got = self.bits(s, 16)?;
        if got as u16 != want {
            return Err(Stop::Bad);
        }
        let [l, r] = &mut self.side;
        let up = 32 - h.bits;
        for (l, r) in l[..h.size].iter_mut().zip(r[..h.size].iter_mut()) {
            let (a, b) = (*l, *r);
            let (x, y) = match h.kind {
                0 => (a, a),
                8 => (a, a.wrapping_sub(b)),
                9 => (a.wrapping_add(b), b),
                10 => {
                    let m = a.wrapping_mul(2) | b & 1;
                    (m.wrapping_add(b) >> 1, m.wrapping_sub(b) >> 1)
                }
                _ => (a, b),
            };
            (*l, *r) = (x << up, y << up);
        }
        Ok(())
    }

    /// A channel nobody hears: read, not kept. Its samples are needed only
    /// as far as the bits go, so the residual is stepped over.
    fn skip(&mut self, s: &mut dyn Source, size: usize, bits: u32) -> Got<()> {
        let (kind, bits) = self.start(s, bits)?;
        match kind {
            0 => {
                self.signed(s, bits)?;
            }
            1 => {
                for _ in 0..size {
                    self.signed(s, bits)?;
                }
            }
            _ => {
                let order = if kind >= 32 { kind - 31 } else { kind - 8 } as usize;
                for _ in 0..order {
                    self.signed(s, bits)?;
                }
                if kind >= 32 {
                    let p = self.bits(s, 4)? + 1;
                    self.bits(s, 5)?;
                    for _ in 0..order {
                        self.bits(s, p)?;
                    }
                }
                self.residual(s, None, order, size)?;
            }
        }
        Ok(())
    }

    /// A subframe's first byte: its kind (0 constant, 1 as is, 8 to 12
    /// fixed, 32 and up LPC) and the bits a sample really has.
    fn start(&mut self, s: &mut dyn Source, bits: u32) -> Got<(u32, u32)> {
        let b = self.bits(s, 8)?;
        let kind = b >> 1 & 63;
        if b & 0x80 != 0 || !matches!(kind, 0 | 1 | 8..=12 | 32..=63) {
            return Err(Stop::Bad);
        }
        let mut left = bits;
        if b & 1 != 0 {
            let waste = self.unary(s)? + 1;
            left = bits.checked_sub(waste).filter(|&l| l > 0).ok_or(Stop::Bad)?;
        }
        Ok((kind, left))
    }

    fn subframe(&mut self, s: &mut dyn Source, ch: usize, size: usize, full: u32) -> Got<()> {
        let (kind, bits) = self.start(s, full)?;
        match kind {
            0 => {
                let v = self.signed(s, bits)?;
                self.side[ch][..size].fill(v);
            }
            1 => {
                for k in 0..size {
                    self.side[ch][k] = self.signed(s, bits)?;
                }
            }
            8..=12 => {
                let order = kind as usize - 8;
                if order > size {
                    return Err(Stop::Bad);
                }
                for k in 0..order {
                    self.side[ch][k] = self.signed(s, bits)?;
                }
                self.residual(s, Some(ch), order, size)?;
                let x = &mut self.side[ch];
                for k in order..size {
                    let p = |n: usize| x[k - n];
                    let guess = match order {
                        0 => 0,
                        1 => p(1),
                        2 => p(1).wrapping_mul(2).wrapping_sub(p(2)),
                        3 => p(1).wrapping_sub(p(2)).wrapping_mul(3).wrapping_add(p(3)),
                        _ => p(1)
                            .wrapping_add(p(3))
                            .wrapping_mul(4)
                            .wrapping_sub(p(2).wrapping_mul(6))
                            .wrapping_sub(p(4)),
                    };
                    x[k] = x[k].wrapping_add(guess);
                }
            }
            _ => {
                let order = kind as usize - 31;
                if order > size {
                    return Err(Stop::Bad);
                }
                for k in 0..order {
                    self.side[ch][k] = self.signed(s, bits)?;
                }
                let p = self.bits(s, 4)? + 1;
                let shift = self.signed(s, 5)?;
                if p == 16 || shift < 0 {
                    return Err(Stop::Bad);
                }
                let mut c = [0i64; 32];
                for v in c[..order].iter_mut() {
                    *v = self.signed(s, p)? as i64;
                }
                self.residual(s, Some(ch), order, size)?;
                let x = &mut self.side[ch];
                for k in order..size {
                    let sum: i64 =
                        c[..order].iter().zip(x[k - order..k].iter().rev()).map(|(c, x)| c * *x as i64).sum();
                    x[k] = x[k].wrapping_add((sum >> shift) as i32);
                }
            }
        }
        if bits < full {
            let up = full - bits;
            self.side[ch][..size].iter_mut().for_each(|v| *v <<= up);
        }
        Ok(())
    }

    /// The differences, Rice coded, after the first `order` samples.
    fn residual(&mut self, s: &mut dyn Source, ch: Option<usize>, order: usize, size: usize) -> Got<()> {
        let method = self.bits(s, 2)?;
        if method > 1 {
            return Err(Stop::Bad);
        }
        let (wide, escape) = if method == 0 { (4, 15) } else { (5, 31) };
        let parts = 1usize << self.bits(s, 4)?;
        let each = size / parts;
        if each * parts != size || each < order {
            return Err(Stop::Bad);
        }
        let mut k = order;
        for part in 0..parts {
            let end = (part + 1) * each;
            let rice = self.bits(s, wide)?;
            if rice == escape {
                let n = self.bits(s, 5)?;
                while k < end {
                    let v = self.signed(s, n)?;
                    if let Some(ch) = ch {
                        self.side[ch][k] = v;
                    }
                    k += 1;
                }
                continue;
            }
            while k < end {
                let high = self.unary(s)?;
                let v = high.wrapping_shl(rice) | self.bits(s, rice)?;
                if let Some(ch) = ch {
                    self.side[ch][k] = (v >> 1) as i32 ^ -((v & 1) as i32);
                }
                k += 1;
            }
        }
        Ok(())
    }

    /// The next stereo frames; 0 at the end.
    pub fn frames(&mut self, s: &mut dyn Source, out: &mut [Frame]) -> usize {
        let mut n = 0;
        while n < out.len() {
            if self.gone >= self.have && self.block(s).is_err() {
                break;
            }
            let take = (self.have - self.gone).min(out.len() - n);
            for (k, o) in out[n..n + take].iter_mut().enumerate() {
                *o = [self.side[0][self.gone + k], self.side[1][self.gone + k]];
            }
            self.gone += take;
            n += take;
        }
        n
    }

    /// To sample `want`, exactly.
    pub fn seek(&mut self, s: &mut dyn Source, want: u64) {
        (self.have, self.gone) = (0, 0);
        let (mut low, mut high) = ((0u64, self.first), self.len);
        for &(sample, at) in &self.points[..self.npoints] {
            if sample <= want {
                low = low.max((sample, self.first + at));
            } else {
                high = high.min(self.first + at);
            }
        }
        // Halving: the first frame after the middle says where it is.
        while high > low.1 + 32 * 1024 {
            let mid = low.1 + (high - low.1) / 2;
            self.feed.go(mid);
            match self.head(s) {
                Ok(h) if h.at <= want => {
                    let next = (h.at, self.feed.place().saturating_sub(16));
                    if next.1 <= low.1 {
                        break;
                    }
                    low = (h.at, mid);
                }
                _ => high = mid,
            }
        }
        self.feed.go(low.1);
        while self.block(s).is_ok() {
            if self.at + self.have as u64 > want {
                self.gone = want.saturating_sub(self.at) as usize;
                return;
            }
        }
        (self.have, self.gone) = (0, 0);
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::boxed::Box;
    use std::vec::Vec;

    fn all(f: &mut Flac, s: &mut dyn Source) -> Vec<Frame> {
        let mut out = Vec::new();
        let mut b = [[0; 2]; 700];
        loop {
            let n = f.frames(s, &mut b);
            out.extend_from_slice(&b[..n]);
            if n == 0 {
                return out;
            }
        }
    }

    /// Files made with ffmpeg next to their WAVs, when they are in /tmp/fl.
    #[test]
    fn real_files_if_there() {
        let Ok(dir) = std::fs::read_dir("/tmp/fl") else { return };
        let mut f = Box::new(Flac::new());
        for e in dir.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "flac")) {
            let b = std::fs::read(e.path()).unwrap();
            let w = std::fs::read(e.path().with_extension("wav")).unwrap();
            let fm = crate::parse(&w[..4096.min(w.len())], w.len()).unwrap();
            let mut want = std::vec![[0; 2]; fm.data_len / fm.frame_bytes()];
            crate::full::wav(&fm, &w[fm.data..fm.data + fm.data_len], &mut want);
            let mut s = &b[..];
            let i = f.open(&mut s, b.len() as u64).unwrap();
            assert_eq!((i.rate, i.total), (fm.rate, want.len() as u64), "{:?}", e.path());
            let got = all(&mut f, &mut s);
            assert_eq!(got.len(), want.len(), "{:?}", e.path());
            assert!(got == want, "{:?}", e.path());
            for at in [1u64, 5000, i.total / 3, i.total * 9 / 10, i.total - 1] {
                f.seek(&mut s, at);
                let mut o = [[0; 2]; 1];
                assert_eq!(f.frames(&mut s, &mut o), 1);
                assert_eq!(o[0], want[at as usize], "{:?} {at}", e.path());
            }
            // Damage in the middle costs a block or two, nothing more.
            let mut bad = b.clone();
            let m = bad.len() / 2;
            bad[m..m + 40].fill(0x5A);
            let mut s = &bad[..];
            f.open(&mut s, bad.len() as u64).unwrap();
            assert!(all(&mut f, &mut s).len() + 40_000 > want.len());
        }
    }

    #[test]
    fn junk_is_no_flac() {
        let mut f = Box::new(Flac::new());
        let b = [0x5Au8; 3000];
        assert_eq!(f.open(&mut &b[..], 3000), None);
        assert_eq!(f.open(&mut &b[..0], 0), None);
    }
}
