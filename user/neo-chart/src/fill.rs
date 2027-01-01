//! Shapes filled with soft edges, in pictures of `0xRRGGBB`.

/// Rows of a pixel counted one by one.
const SUB: i32 = 4;

/// Fills a closed shape; its corners are in 1/16 of a pixel. Shapes that
/// turn inward are good, ones that cross themselves are filled by turns.
pub fn area(px: &mut [u32], (w, h): (i32, i32), at: &[(i32, i32)], colour: u32) {
    if at.len() < 3 || px.len() < (w * h) as usize {
        return;
    }
    let lo = at.iter().map(|p| p.1).min().unwrap_or(0).max(0) >> 4;
    let hi = (at.iter().map(|p| p.1).max().unwrap_or(0) >> 4).min(h - 1);
    for y in lo..=hi {
        // How much of each pixel is covered, 64 for all of it.
        let mut row = [0i16; 2048];
        let wide = (w as usize).min(row.len());
        for s in 0..SUB {
            let yy = y * 16 + s * 16 / SUB + 16 / SUB / 2;
            let mut xs = [0i32; 64];
            let mut n = 0;
            for k in 0..at.len() {
                let (a, b) = (at[k], at[(k + 1) % at.len()]);
                if (a.1 <= yy) != (b.1 <= yy) && n < xs.len() {
                    xs[n] = a.0 + ((yy - a.1) as i64 * (b.0 - a.0) as i64 / (b.1 - a.1) as i64) as i32;
                    n += 1;
                }
            }
            xs[..n].sort_unstable();
            for p in xs[..n].chunks_exact(2) {
                let (a, b) = (p[0].clamp(0, wide as i32 * 16), p[1].clamp(0, wide as i32 * 16));
                let (pa, pb) = ((a >> 4) as usize, (b >> 4) as usize);
                if pa == pb {
                    if pa < wide {
                        row[pa] += (b - a) as i16;
                    }
                    continue;
                }
                row[pa] += 16 - (a & 15) as i16;
                row[pa + 1..pb].iter_mut().for_each(|v| *v += 16);
                if pb < wide {
                    row[pb] += (b & 15) as i16;
                }
            }
        }
        let line = &mut px[(y * w) as usize..][..wide];
        for (p, v) in line.iter_mut().zip(&row).filter(|x| *x.1 > 0) {
            *p = mix(*p, colour, *v as u32);
        }
    }
}

/// `k` of 64 of the second colour over the first.
pub fn mix(a: u32, b: u32, k: u32) -> u32 {
    let k = k.min(64);
    [16, 8, 0].iter().fold(0, |c, s| c | ((a >> s & 255) * (64 - k) + (b >> s & 255) * k + 32) / 64 << s)
}
