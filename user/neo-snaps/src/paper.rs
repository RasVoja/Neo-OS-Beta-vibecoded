//! A sheet of paper in a photo: found by its light, pulled straight from
//! its four corners, its shadows taken out (the notebook camera, 742).
//!
//! Inspired by: CamScanner (2011), Office Lens (Microsoft, 2014), the
//! document mode of school visualisers.

/// The small picture the sheet is looked for in.
pub const SMALL_W: usize = 160;
pub const SMALL_H: usize = 160;

/// Room for the search, too much for a stack.
pub struct Work {
    light: [u8; SMALL_W * SMALL_H],
    mark: [u8; SMALL_W * SMALL_H],
    line: [u16; SMALL_W * SMALL_H],
}

impl Work {
    pub const fn new() -> Work {
        Work { light: [0; SMALL_W * SMALL_H], mark: [0; SMALL_W * SMALL_H], line: [0; SMALL_W * SMALL_H] }
    }
}

impl Default for Work {
    fn default() -> Self {
        Work::new()
    }
}

/// Left top, right top, right bottom, left bottom.
pub type Corners = [(i32, i32); 4];

fn light(p: u32) -> u32 {
    ((p >> 16 & 255) * 77 + (p >> 8 & 255) * 150 + (p & 255) * 29) >> 8
}

/// The largest bright area's corners, in the picture's own pixels; None
/// when nothing looks like a sheet.
pub fn find(px: &[u32], w: usize, h: usize, k: &mut Work) -> Option<Corners> {
    let step = w.div_ceil(SMALL_W).max(h.div_ceil(SMALL_H)).max(1);
    let (sw, sh) = (w / step, h / step);
    if sw < 8 || sh < 8 || px.len() < w * h {
        return None;
    }
    let mut hist = [0u32; 256];
    for y in 0..sh {
        for x in 0..sw {
            let (mut sum, mut n) = (0, 0);
            for dy in (0..step).step_by(step.div_ceil(4)) {
                for dx in (0..step).step_by(step.div_ceil(4)) {
                    sum += light(px[(y * step + dy) * w + x * step + dx]);
                    n += 1;
                }
            }
            let v = (sum / n) as u8;
            k.light[y * sw + x] = v;
            hist[v as usize] += 1;
        }
    }
    // The border between dark and light that splits best (Otsu, 1979).
    let total = (sw * sh) as u64;
    let all: u64 = hist.iter().enumerate().map(|(v, &n)| v as u64 * n as u64).sum();
    let (mut below, mut sum, mut best, mut cut) = (0u64, 0u64, 0u64, 0usize);
    for (v, &n) in hist.iter().enumerate() {
        below += n as u64;
        sum += v as u64 * n as u64;
        if below == 0 || below == total {
            continue;
        }
        let (a, b) = (sum * 256 / below, (all - sum) * 256 / (total - below));
        let d = b.abs_diff(a);
        let score = below * (total - below) / 256 * (d * d / 256);
        if score > best {
            (best, cut) = (score, v);
        }
    }
    if best == 0 {
        return None;
    }
    // The largest area above it.
    let n = sw * sh;
    for i in 0..n {
        k.mark[i] = (k.light[i] as usize > cut) as u8;
    }
    let mut found: Option<(usize, [(i32, i32); 4])> = None;
    for start in 0..n {
        if k.mark[start] != 1 {
            continue;
        }
        let (mut head, mut tail) = (0, 1);
        k.line[0] = start as u16;
        k.mark[start] = 2;
        let at = |i: usize| ((i % sw) as i32, (i / sw) as i32);
        let mut c = [at(start); 4];
        while head < tail {
            let i = k.line[head] as usize;
            head += 1;
            let (x, y) = at(i);
            // The farthest towards each corner.
            for (q, (a, b)) in c.iter_mut().zip([(-1, -1), (1, -1), (1, 1), (-1, 1)]) {
                if a * x + b * y > a * q.0 + b * q.1 {
                    *q = (x, y);
                }
            }
            let near = [(x > 0, -1), (x + 1 < sw as i32, 1), (y > 0, -(sw as isize)), (y + 1 < sh as i32, sw as isize)];
            for (there, d) in near {
                let j = i.wrapping_add_signed(d);
                if there && k.mark[j] == 1 {
                    k.mark[j] = 2;
                    k.line[tail] = j as u16;
                    tail += 1;
                }
            }
        }
        if found.is_none_or(|f| tail > f.0) {
            found = Some((tail, c));
        }
    }
    let (size, c) = found?;
    // A tenth of the picture at least, and four corners apart.
    let apart = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() + (a.1 - b.1).abs() > sw as i32 / 6;
    if size * 10 < n || !(apart(c[0], c[1]) && apart(c[1], c[2]) && apart(c[2], c[3]) && apart(c[3], c[0])) {
        return None;
    }
    let s = step as i32;
    // The outer edge of the corner's own square.
    let out = [(0, 0), (s - 1, 0), (s - 1, s - 1), (0, s - 1)];
    Some(core::array::from_fn(|i| (c[i].0 * s + out[i].0, c[i].1 * s + out[i].1)))
}

/// The size of the straight sheet: as long as its longer sides, at most
/// `most` pixels in all.
pub fn size(c: &Corners, most: usize) -> (usize, usize) {
    let far = |a: (i32, i32), b: (i32, i32)| {
        let (x, y) = ((a.0 - b.0) as u64 as i64, (a.1 - b.1) as i64);
        ((x * x + y * y) as u64).isqrt() as usize
    };
    let (mut w, mut h) = (far(c[0], c[1]).max(far(c[3], c[2])).max(16), far(c[0], c[3]).max(far(c[1], c[2])).max(16));
    while w * h > most {
        (w, h) = (w * 15 / 16, h * 15 / 16);
    }
    (w, h)
}

/// The sheet between corners `c` of the `w` x `h` picture, straight, into
/// `out` (`ow` x `oh`).
pub fn flatten(px: &[u32], (w, h): (usize, usize), c: &Corners, out: &mut [u32], (ow, oh): (usize, usize)) {
    // The square to four corners (Heckbert, 1989).
    let p = |i: usize| (c[i].0 as f64, c[i].1 as f64);
    let ((x0, y0), (x1, y1), (x2, y2), (x3, y3)) = (p(0), p(1), p(2), p(3));
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let (dx1, dx2, dy1, dy2) = (x1 - x2, x3 - x2, y1 - y2, y3 - y2);
    let den = dx1 * dy2 - dx2 * dy1;
    let (g, i) = if den == 0.0 { (0.0, 0.0) } else { ((sx * dy2 - dx2 * sy) / den, (dx1 * sy - sx * dy1) / den) };
    let m = [[x1 - x0 + g * x1, x3 - x0 + i * x3, x0], [y1 - y0 + g * y1, y3 - y0 + i * y3, y0], [g, i, 1.0]];
    // In whole numbers from here: 1 is 2^24 below, the places have 2^8 more.
    let (kw, kh) = ((ow - 1).max(1) as f64, (oh - 1).max(1) as f64);
    let one = (1u64 << 24) as f64;
    let k: [[i64; 3]; 3] = core::array::from_fn(|r| {
        let more = if r < 2 { one * 256.0 } else { one };
        [(m[r][0] / kw * more) as i64, (m[r][1] / kh * more) as i64, (m[r][2] * more) as i64]
    });
    let (lx, ly) = ((w as i64 - 1) << 8, (h as i64 - 1) << 8);
    for (y, row) in out.chunks_exact_mut(ow).take(oh).enumerate() {
        let mut n: [i64; 3] = core::array::from_fn(|r| k[r][1] * y as i64 + k[r][2]);
        for o in row.iter_mut() {
            let d = n[2].max(1);
            let (x, y) = ((n[0] / d).clamp(0, lx), (n[1] / d).clamp(0, ly));
            let (xi, yi, fx, fy) = ((x >> 8) as usize, (y >> 8) as usize, (x & 255) as u32, (y & 255) as u32);
            let (xn, yn) = ((xi + 1).min(w - 1), (yi + 1).min(h - 1));
            let four = [px[yi * w + xi], px[yi * w + xn], px[yn * w + xi], px[yn * w + xn]];
            let weight = [(256 - fx) * (256 - fy), fx * (256 - fy), (256 - fx) * fy, fx * fy];
            let one = |s: u32| (0..4).map(|q| (four[q] >> s & 255) * weight[q]).sum::<u32>() >> 16;
            *o = one(16) << 16 | one(8) << 8 | one(0);
            for r in 0..3 {
                n[r] += k[r][0];
            }
        }
    }
}

/// Takes the shadows out: the paper white, the ink dark.
pub fn whiten(px: &mut [u32], w: usize, h: usize, work: &mut Work) {
    // How light the paper is in each part of the sheet: a light pixel of
    // each square, then softened with its neighbours.
    let cell = w.max(h).div_ceil(40).max(8);
    let (cw, ch) = (w.div_ceil(cell).min(SMALL_W), h.div_ceil(cell).min(SMALL_H));
    for cy in 0..ch {
        for cx in 0..cw {
            let mut hist = [0u16; 64];
            let mut n = 0;
            for y in (cy * cell..((cy + 1) * cell).min(h)).step_by(2) {
                for x in (cx * cell..((cx + 1) * cell).min(w)).step_by(2) {
                    hist[light(px[y * w + x]) as usize / 4] += 1;
                    n += 1;
                }
            }
            let (mut left, mut v) = (n / 5, 63);
            while v > 0 && hist[v] <= left {
                left -= hist[v];
                v -= 1;
            }
            work.light[cy * cw + cx] = (v * 4 + 2) as u8;
        }
    }
    for cy in 0..ch {
        for cx in 0..cw {
            // A square full of ink: as light as the lightest beside it.
            let mut top = 0u32;
            let (mut sum, mut n) = (0u32, 0u32);
            for y in cy.saturating_sub(1)..(cy + 2).min(ch) {
                for x in cx.saturating_sub(1)..(cx + 2).min(cw) {
                    let v = work.light[y * cw + x] as u32;
                    (top, sum, n) = (top.max(v), sum + v, n + 1);
                }
            }
            work.mark[cy * cw + cx] = ((top + sum / n) / 2).max(40) as u8;
        }
    }
    for y in 0..h {
        for x in 0..w {
            // Between the middles of four squares.
            let at = |v: usize, most: usize| {
                let t = (v * 256 / cell).saturating_sub(128);
                (((t >> 8).min(most - 1), ((t >> 8) + 1).min(most - 1)), (t & 255) as u32)
            };
            let (((x0, x1), fx), ((y0, y1), fy)) = (at(x, cw), at(y, ch));
            let m = |x: usize, y: usize| work.mark[y * cw + x] as u32;
            let top = m(x0, y0) * (256 - fx) + m(x1, y0) * fx;
            let low = m(x0, y1) * (256 - fx) + m(x1, y1) * fx;
            let paper = ((top * (256 - fy) + low * fy) >> 16).max(1);
            let p = &mut px[y * w + x];
            let one = |s: u32| {
                // As light as the paper: white; half as light and below: dark.
                let v = ((*p >> s & 255) * 256 / paper) as i32;
                ((v - 90) * 255 / (232 - 90)).clamp(0, 255) as u32
            };
            *p = one(16) << 16 | one(8) << 8 | one(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::{boxed::Box, vec};

    /// A grey table with a tilted sheet on it, a shadow over its right
    /// side and a black square in its middle.
    fn table() -> (std::vec::Vec<u32>, usize, usize, Corners) {
        let (w, h) = (640usize, 480usize);
        let c: Corners = [(150, 60), (470, 100), (520, 430), (110, 390)];
        let inside = |x: i32, y: i32| {
            (0..4).all(|i| {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                (b.0 - a.0) as i64 * (y - a.1) as i64 - (b.1 - a.1) as i64 * (x - a.0) as i64 >= 0
            })
        };
        let mut px = vec![0x404448u32; w * h];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                if inside(x, y) {
                    let mut l = 235 - (x - 110) as u32 / 5;
                    if (290..340).contains(&x) && (220..270).contains(&y) {
                        l /= 5;
                    }
                    px[y as usize * w + x as usize] = l << 16 | l << 8 | l;
                }
            }
        }
        (px, w, h, c)
    }

    #[test]
    fn finds_flattens_and_whitens() {
        let (px, w, h, want) = table();
        let mut k = Box::new(Work::new());
        let c = find(&px, w, h, &mut k).unwrap();
        for (a, b) in c.iter().zip(want) {
            assert!((a.0 - b.0).abs() <= 8 && (a.1 - b.1).abs() <= 8, "{c:?}");
        }
        let (ow, oh) = size(&want, 1_000_000);
        assert!((410..=414).contains(&ow) && (330..=336).contains(&oh), "{ow} {oh}");
        let mut out = vec![0u32; ow * oh];
        flatten(&px, (w, h), &want, &mut out, (ow, oh));
        // The corners of the sheet are paper, not table.
        for (x, y) in [(6, 6), (ow - 7, 6), (ow - 7, oh - 7), (6, oh - 7)] {
            assert!(light(out[y * ow + x]) > 140, "{x} {y}");
        }
        whiten(&mut out, ow, oh, &mut k);
        let share = out.iter().filter(|&&p| light(p) > 240).count() * 100 / out.len();
        let ink = out.iter().filter(|&&p| light(p) < 30).count() * 1000 / out.len();
        assert!(share >= 94, "{share}");
        assert!((12..=25).contains(&ink), "{ink}");
    }

    #[test]
    fn an_even_picture_has_no_sheet() {
        let px = vec![0x808080u32; 320 * 240];
        assert_eq!(find(&px, 320, 240, &mut Box::new(Work::new())), None);
    }
}
