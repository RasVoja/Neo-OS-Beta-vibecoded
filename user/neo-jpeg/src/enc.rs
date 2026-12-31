//! Writing JPEG (step 740): baseline, 8 bits, 4:2:0, whole numbers only,
//! with the standard's own Huffman tables, so no pass over the picture is
//! needed first. For the camera's photos and films, and any program that
//! gives pixels.
//!
//! Written from ITU-T T.81 (1992): the tables of annex K, the coding of
//! annex F.

use crate::ZIGZAG;

/// The four Huffman tables of T.81 K.3 as a DHT segment's body: (class and
/// number, 16 counts, values). Cameras that send MJPEG leave them out.
#[rustfmt::skip]
pub const STANDARD: [u8; 416] = [
    0, 0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2,
    3, 4, 5, 6, 7, 8, 9, 10, 11, 1, 0, 3, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 0,
    2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 125, 1, 2, 3, 0, 4,
    17, 5, 18, 33, 49, 65, 6, 19, 81, 97, 7, 34, 113, 20, 50, 129, 145, 161, 8, 35,
    66, 177, 193, 21, 82, 209, 240, 36, 51, 98, 114, 130, 9, 10, 22, 23, 24, 25, 26, 37,
    38, 39, 40, 41, 42, 52, 53, 54, 55, 56, 57, 58, 67, 68, 69, 70, 71, 72, 73, 74,
    83, 84, 85, 86, 87, 88, 89, 90, 99, 100, 101, 102, 103, 104, 105, 106, 115, 116, 117, 118,
    119, 120, 121, 122, 131, 132, 133, 134, 135, 136, 137, 138, 146, 147, 148, 149, 150, 151, 152, 153,
    154, 162, 163, 164, 165, 166, 167, 168, 169, 170, 178, 179, 180, 181, 182, 183, 184, 185, 186, 194,
    195, 196, 197, 198, 199, 200, 201, 202, 210, 211, 212, 213, 214, 215, 216, 217, 218, 225, 226, 227,
    228, 229, 230, 231, 232, 233, 234, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 17, 0, 2,
    1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 119, 0, 1, 2, 3, 17, 4,
    5, 33, 49, 6, 18, 65, 81, 7, 97, 113, 19, 34, 50, 129, 8, 20, 66, 145, 161, 177,
    193, 9, 35, 51, 82, 240, 21, 98, 114, 209, 10, 22, 36, 52, 225, 37, 241, 23, 24, 25,
    26, 38, 39, 40, 41, 42, 53, 54, 55, 56, 57, 58, 67, 68, 69, 70, 71, 72, 73, 74,
    83, 84, 85, 86, 87, 88, 89, 90, 99, 100, 101, 102, 103, 104, 105, 106, 115, 116, 117, 118,
    119, 120, 121, 122, 130, 131, 132, 133, 134, 135, 136, 137, 138, 146, 147, 148, 149, 150, 151, 152,
    153, 154, 162, 163, 164, 165, 166, 167, 168, 169, 170, 178, 179, 180, 181, 182, 183, 184, 185, 186,
    194, 195, 196, 197, 198, 199, 200, 201, 202, 210, 211, 212, 213, 214, 215, 216, 217, 218, 226, 227,
    228, 229, 230, 231, 232, 233, 234, 242, 243, 244, 245, 246, 247, 248, 249, 250,
];

/// T.81 K.1 and K.2, in the usual order (left to right, top to bottom).
#[rustfmt::skip]
const LUMA: [u8; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55,
    14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92,
    49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];
#[rustfmt::skip]
const CHROMA: [u8; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99,
    24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

/// cos(k pi / 16) / 2 in 1/4096, k 1 to 7; the first row of the transform
/// has 1 / (2 sqrt 2).
const COS: [i32; 8] = [1448, 2009, 1892, 1703, 1448, 1138, 784, 400];

/// The transform's rows: `ROWS[u][x]`.
const ROWS: [[i32; 8]; 8] = {
    let mut m = [[0; 8]; 8];
    let mut u = 0;
    while u < 8 {
        let mut x = 0;
        while x < 8 {
            // cos((2x + 1) u pi / 16), folded into the first quarter.
            let k = (2 * x + 1) * u % 32;
            let k = if k > 16 { 32 - k } else { k };
            m[u][x] = match (u, k) {
                (0, _) => COS[0],
                (_, 0) => 2048,
                (_, 8) => 0,
                (_, 1..=7) => COS[k],
                (_, 16) => -2048,
                _ => -COS[16 - k],
            };
            x += 1;
        }
        u += 1;
    }
    m
};

fn transform(b: &mut [i32; 64]) {
    let mut t = [0i32; 64];
    // Rows, kept with 3 more bits, then columns.
    for y in 0..8 {
        let r: [i32; 8] = core::array::from_fn(|x| b[8 * y + x]);
        for u in 0..8 {
            let s: i32 = (0..8).map(|x| r[x] * ROWS[u][x]).sum();
            t[8 * y + u] = (s + 256) >> 9;
        }
    }
    for u in 0..8 {
        let c: [i32; 8] = core::array::from_fn(|y| t[8 * y + u]);
        for v in 0..8 {
            let s: i32 = (0..8).map(|y| c[y] * ROWS[v][y]).sum();
            b[8 * v + u] = (s + (1 << 14)) >> 15;
        }
    }
}

struct Bits<'a> {
    out: &'a mut [u8],
    at: usize,
    hold: u32,
    n: u32,
}

impl Bits<'_> {
    fn byte(&mut self, b: u8) {
        if let Some(o) = self.out.get_mut(self.at) {
            *o = b;
        }
        self.at += 1;
    }

    fn bytes(&mut self, b: &[u8]) {
        b.iter().for_each(|&x| self.byte(x));
    }

    fn put(&mut self, code: u32, len: u32) {
        self.hold = self.hold << len | code;
        self.n += len;
        while self.n >= 8 {
            self.n -= 8;
            let b = (self.hold >> self.n) as u8;
            self.byte(b);
            if b == 0xFF {
                self.byte(0);
            }
        }
    }
}

/// (code, length) for each value of the standard table of `class` (0 DC,
/// 1 AC) and number `t`.
fn codes(class: u8, t: u8) -> [(u16, u8); 256] {
    let mut out = [(0u16, 0u8); 256];
    let mut s = &STANDARD[..];
    while s.len() >= 17 {
        let n: usize = s[1..17].iter().map(|&c| c as usize).sum();
        if s[0] == class << 4 | t {
            let (mut code, mut k) = (0u16, 17);
            for len in 1..=16u8 {
                for _ in 0..s[len as usize] {
                    out[s[k] as usize] = (code, len);
                    code += 1;
                    k += 1;
                }
                code <<= 1;
            }
        }
        s = &s[17 + n..];
    }
    out
}

fn block(
    b: &mut [i32; 64],
    q: &[i32; 64],
    before: &mut i32,
    dc: &[(u16, u8); 256],
    ac: &[(u16, u8); 256],
    o: &mut Bits,
) {
    transform(b);
    let v: [i32; 64] = core::array::from_fn(|k| {
        let (x, q) = (b[ZIGZAG[k] as usize], q[ZIGZAG[k] as usize]);
        (x.abs() + q / 2) / q * x.signum()
    });
    let mut value = |x: i32, table: &[(u16, u8); 256], zeros: usize| {
        let size = 32 - x.unsigned_abs().leading_zeros();
        let (code, len) = table[zeros << 4 | size as usize];
        o.put(code as u32, len as u32);
        if size > 0 {
            o.put((if x < 0 { x - 1 } else { x }) as u32 & ((1 << size) - 1), size);
        }
    };
    value(v[0] - *before, dc, 0);
    *before = v[0];
    let last = (1..64).rev().find(|&k| v[k] != 0).unwrap_or(0);
    let mut zeros = 0;
    for &x in &v[1..=last] {
        if x == 0 {
            zeros += 1;
            continue;
        }
        while zeros > 15 {
            let (code, len) = ac[0xF0];
            o.put(code as u32, len as u32);
            zeros -= 16;
        }
        let size = 32 - x.unsigned_abs().leading_zeros();
        let (code, len) = ac[zeros << 4 | size as usize];
        o.put(code as u32, len as u32);
        o.put((if x < 0 { x - 1 } else { x }) as u32 & ((1 << size) - 1), size);
        zeros = 0;
    }
    if last < 63 {
        let (code, len) = ac[0];
        o.put(code as u32, len as u32);
    }
}

/// Writes the `w` x `h` picture whose pixels (0xRRGGBB) `px` gives as a
/// JPEG of `quality` 1 to 100; its length, None when `out` is too small.
pub fn encode(
    w: usize,
    h: usize,
    quality: i32,
    mut px: impl FnMut(usize, usize) -> u32,
    out: &mut [u8],
) -> Option<usize> {
    if w == 0 || h == 0 || w > crate::MAX_W || h > crate::MAX_H {
        return None;
    }
    let quality = quality.clamp(1, 100);
    let scale = if quality < 50 { 5000 / quality } else { 200 - 2 * quality };
    let table =
        |t: &[u8; 64]| -> [i32; 64] { core::array::from_fn(|i| ((t[i] as i32 * scale + 50) / 100).clamp(1, 255)) };
    let (ql, qc) = (table(&LUMA), table(&CHROMA));
    let (dcl, acl, dcc, acc) = (codes(0, 0), codes(1, 0), codes(0, 1), codes(1, 1));
    let mut o = Bits { out, at: 0, hold: 0, n: 0 };
    o.bytes(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 16]);
    o.bytes(b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    for (n, q) in [&ql, &qc].iter().enumerate() {
        o.bytes(&[0xFF, 0xDB, 0, 67, n as u8]);
        ZIGZAG.iter().for_each(|&z| o.byte(q[z as usize] as u8));
    }
    let two = |v: usize| [(v >> 8) as u8, v as u8];
    o.bytes(&[0xFF, 0xC0, 0, 17, 8]);
    o.bytes(&two(h));
    o.bytes(&two(w));
    o.bytes(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1, 0xFF, 0xC4]);
    o.bytes(&two(STANDARD.len() + 2));
    o.bytes(&STANDARD);
    o.bytes(&[0xFF, 0xDA, 0, 12, 3, 1, 0, 2, 0x11, 3, 0x11, 0, 63, 0]);
    let mut before = [0i32; 3];
    for my in (0..h).step_by(16) {
        for mx in (0..w).step_by(16) {
            let (mut y, mut cb, mut cr) = ([[0i32; 64]; 4], [0i32; 64], [0i32; 64]);
            for dy in 0..16 {
                for dx in 0..16 {
                    let p = px((mx + dx).min(w - 1), (my + dy).min(h - 1));
                    let (r, g, b) = ((p >> 16 & 255) as i32, (p >> 8 & 255) as i32, (p & 255) as i32);
                    let k = (dy / 8 * 2 + dx / 8, dy % 8 * 8 + dx % 8);
                    y[k.0][k.1] = ((19595 * r + 38470 * g + 7471 * b + 32768) >> 16) - 128;
                    let c = dy / 2 * 8 + dx / 2;
                    cb[c] += -11059 * r - 21709 * g + 32768 * b;
                    cr[c] += 32768 * r - 27439 * g - 5329 * b;
                }
            }
            for c in cb.iter_mut().chain(cr.iter_mut()) {
                *c = (*c + (1 << 17)) >> 18;
            }
            for b in y.iter_mut() {
                block(b, &ql, &mut before[0], &dcl, &acl, &mut o);
            }
            block(&mut cb, &qc, &mut before[1], &dcc, &acc, &mut o);
            block(&mut cr, &qc, &mut before[2], &dcc, &acc, &mut o);
        }
        if o.at > o.out.len() {
            return None;
        }
    }
    o.put(0x7F, 7);
    o.bytes(&[0xFF, 0xD9]);
    (o.at <= o.out.len()).then_some(o.at)
}

/// Copies a camera's JPEG so that any program reads it: with the standard
/// Huffman tables when it has none. The new length.
pub fn whole(jpeg: &[u8], out: &mut [u8]) -> Option<usize> {
    let mut at = 2;
    while at + 4 <= jpeg.len() && jpeg[at] == 0xFF {
        match jpeg[at + 1] {
            0xC4 => {
                out.get_mut(..jpeg.len())?.copy_from_slice(jpeg);
                return Some(jpeg.len());
            }
            0xDA => {
                let n = STANDARD.len() + 4;
                let o = out.get_mut(..jpeg.len() + n)?;
                o[..at].copy_from_slice(&jpeg[..at]);
                o[at..at + 4].copy_from_slice(&[0xFF, 0xC4, ((n - 2) >> 8) as u8, (n - 2) as u8]);
                o[at + 4..at + n].copy_from_slice(&STANDARD);
                o[at + n..].copy_from_slice(&jpeg[at..]);
                return Some(jpeg.len() + n);
            }
            _ => at += 2 + (jpeg[at + 2] as usize) * 256 + jpeg[at + 3] as usize,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::vec;

    fn back(j: &[u8]) -> (usize, usize, vec::Vec<u32>) {
        let i = crate::info(j).unwrap();
        let mut band = vec![0u32; i.width * 16];
        let mut all = vec![0u32; i.width * i.height];
        crate::decode(j, &mut band, |y, n, b| {
            all[y * i.width..(y + n) * i.width].copy_from_slice(&b[..n * i.width]);
        })
        .unwrap();
        (i.width, i.height, all)
    }

    #[test]
    fn there_and_back() {
        // A soft picture of an odd size: colours that change slowly.
        let (w, h) = (85, 47);
        let px = |x: usize, y: usize| ((x * 3) as u32) << 16 | ((y * 5) as u32) << 8 | (200 - x as u32);
        let mut out = vec![0u8; 100_000];
        let n = encode(w, h, 92, px, &mut out).unwrap();
        let (gw, gh, got) = back(&out[..n]);
        assert_eq!((gw, gh), (w, h));
        let mut worst = 0;
        for y in 0..h {
            for x in 0..w {
                let (a, b) = (px(x, y), got[y * w + x]);
                for s in [0, 8, 16] {
                    worst = worst.max(((a >> s & 255) as i32 - (b >> s & 255) as i32).abs());
                }
            }
        }
        assert!(worst <= 12, "{worst}");
        assert!(n < w * h, "{n}");
        assert_eq!(encode(w, h, 92, px, &mut out[..500]), None);
        std::fs::write("/tmp/enc.jpg", &out[..n]).ok();
    }

    #[test]
    fn a_camera_s_picture_without_tables() {
        let j = include_bytes!("../../../scripts/webcam/view-1.jpg");
        let mut out = vec![0u8; j.len() + 1000];
        let n = whole(j, &mut out).unwrap();
        assert_eq!(n, j.len() + 420);
        // Both read the same, the tables added or not.
        assert_eq!(back(j), back(&out[..n]));
        assert_eq!(whole(&out[..n].to_vec(), &mut out), Some(n));
    }
}
