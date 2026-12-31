//! SBC, the sound codec every Bluetooth headphone knows (step 628): the
//! encoder, in whole numbers, as the A2DP specification's appendix B
//! describes it. 8 subbands, 16 blocks, loudness, joint stereo where it
//! saves bits: 128 frames of sound become 119 bytes at the usual quality.

/// The prototype filter for 8 subbands (A2DP, table 12.8), its first half
/// without signs, in units of 10^-11; the second half mirrors it.
const HALF: [i64; 41] = [
    0,
    15657540,
    34325643,
    55462020,
    82391951,
    113992507,
    147640169,
    178371725,
    201182542,
    210371989,
    199454554,
    161656283,
    90215450,
    -17880536,
    -164973098,
    -349717454,
    -565949473,
    -802941163,
    -1045844430,
    -1274723350,
    -1465252630,
    -1590456030,
    -1622084710,
    -1531841060,
    -1293718060,
    -885757540,
    -292408442,
    491578024,
    1464040760,
    2610987520,
    3907513810,
    5318730320,
    6799894310,
    8298475780,
    9757539180,
    11119668900,
    12326454800,
    13326441500,
    14075350500,
    14538984700,
    14695506800,
];

/// The filter as the split uses it, times 2^20: every other group of 16
/// has its sign turned, which stands for the cosine's longer period.
const FILTER: [i32; 80] = {
    let mut t = [0i32; 80];
    let mut i = 0;
    while i < 80 {
        let v = HALF[if i <= 40 { i } else { 80 - i }] * (1 << 20);
        let v = if (i / 16) % 2 == 1 { -v } else { v };
        t[i] = ((if v < 0 { v - 50_000_000_000 } else { v + 50_000_000_000 }) / 100_000_000_000) as i32;
        i += 1;
    }
    t
};

/// cos(k pi / 16) times 2^14, for k from 0 to 8.
const COS: [i32; 9] = [16384, 16069, 15137, 13623, 11585, 9102, 6270, 3196, 0];

fn cos(k: i32) -> i32 {
    let k = k.rem_euclid(32);
    let k = if k > 16 { 32 - k } else { k };
    if k <= 8 {
        COS[k as usize]
    } else {
        -COS[16 - k as usize]
    }
}

const BANDS: usize = 8;
const BLOCKS: usize = 16;
/// Frames of sound in one frame of SBC.
pub const FRAMES: usize = BANDS * BLOCKS;
/// The longest frame: 4 bytes, 9 of scales, 16 times the pool.
pub const LONGEST: usize = 4 + 8 + 1 + 2 * 250;

pub struct Encoder {
    /// 48 000 a second, not 44 100.
    fast: bool,
    pub pool: u8,
    /// The last 80 samples of each side, newest first.
    past: [[i32; 80]; 2],
}

/// Writes bits, the highest first.
struct Bits<'a> {
    out: &'a mut [u8],
    at: usize,
}

impl Bits<'_> {
    fn put(&mut self, v: u32, n: u32) {
        for k in (0..n).rev() {
            if v >> k & 1 != 0 {
                self.out[self.at / 8] |= 0x80 >> (self.at % 8);
            }
            self.at += 1;
        }
    }
}

/// How long a frame is for a pool (joint stereo, 8 bands, 16 blocks).
pub fn length(pool: u8) -> usize {
    4 + 8 + (8 + 16 * pool as usize).div_ceil(8)
}

type Split = [[i32; BANDS]; BLOCKS];

/// The scale of a band: 2^(f + 1) holds its loudest sample (which has 4
/// more bits here).
fn scale(s: &Split, band: usize) -> u32 {
    let top = s.iter().map(|b| b[band].unsigned_abs()).max().unwrap_or(0) >> 4;
    (32 - top.leading_zeros()).saturating_sub(1).min(15)
}

impl Encoder {
    pub const fn new(rate: u32, pool: u8) -> Encoder {
        Encoder { fast: rate == 48_000, pool, past: [[0; 80]; 2] }
    }

    /// The eight bands of the next eight samples.
    fn split(&mut self, side: usize, new: impl Fn(usize) -> i16) -> [i32; BANDS] {
        let x = &mut self.past[side];
        x.copy_within(0..72, 8);
        for (k, slot) in x[..8].iter_mut().rev().enumerate() {
            *slot = new(k) as i32;
        }
        let mut y = [0i64; 16];
        for (i, y) in y.iter_mut().enumerate() {
            *y = (0..5).map(|k| i + 16 * k).map(|n| FILTER[n] as i64 * x[n] as i64).sum();
        }
        let mut s = [0i32; BANDS];
        for (i, s) in s.iter_mut().enumerate() {
            let sum: i64 = y.iter().enumerate().map(|(k, y)| cos((2 * i as i32 + 1) * (k as i32 - 4)) as i64 * y).sum();
            // From 2^20 and 2^14 down to 2^4.
            *s = ((sum + (1 << 29)) >> 30) as i32;
        }
        s
    }

    /// One frame from 128 stereo samples (left and right in turn). Returns
    /// how long it is.
    pub fn frame(&mut self, sound: &[i16; 2 * FRAMES], out: &mut [u8]) -> usize {
        let n = length(self.pool);
        if out.len() < n {
            return 0;
        }
        let mut s: [Split; 2] = [[[0; BANDS]; BLOCKS]; 2];
        for (c, s) in s.iter_mut().enumerate() {
            for (b, s) in s.iter_mut().enumerate() {
                *s = self.split(c, |k| sound[2 * (b * 8 + k) + c]);
            }
        }
        let mut scales = [[0u32; BANDS]; 2];
        let mut joint = 0u8;
        for band in 0..BANDS {
            let (l, r) = (scale(&s[0], band), scale(&s[1], band));
            (scales[0][band], scales[1][band]) = (l, r);
            // Sum and difference, where they are quieter (never the last).
            if band == BANDS - 1 {
                continue;
            }
            let mut m: [Split; 2] = [[[0; BANDS]; BLOCKS]; 2];
            for b in 0..BLOCKS {
                let (l, r) = (s[0][b][band], s[1][b][band]);
                (m[0][b][band], m[1][b][band]) = ((l + r) >> 1, (l - r) >> 1);
            }
            let (a, d) = (scale(&m[0], band), scale(&m[1], band));
            if a + d < l + r {
                joint |= 0x80 >> band;
                (scales[0][band], scales[1][band]) = (a, d);
                for b in 0..BLOCKS {
                    (s[0][b][band], s[1][b][band]) = (m[0][b][band], m[1][b][band]);
                }
            }
        }
        let bits = self.share(&scales);
        out[..n].fill(0);
        out[0] = 0x9C;
        // The rate, 16 blocks, joint stereo, loudness, 8 bands.
        out[1] = if self.fast { 0xC0 } else { 0x80 } | 0x30 | 0x0C | 0x01;
        out[2] = self.pool;
        let mut w = Bits { out, at: 32 };
        w.put(joint as u32, 8);
        scales.iter().flatten().for_each(|&f| w.put(f, 4));
        for b in 0..BLOCKS {
            for c in 0..2 {
                for band in 0..BANDS {
                    let n = bits[c][band];
                    if n == 0 {
                        continue;
                    }
                    let levels = (1i64 << n) - 1;
                    // (s / 2^(f+1) + 1) * levels / 2.
                    let f = scales[c][band] + 1 + 4;
                    let v = ((s[c][b][band] as i64 + (1 << f)) * levels) >> (f + 1);
                    w.put(v.clamp(0, levels - 1) as u32, n);
                }
            }
        }
        let mut crc = 0x0Fu8;
        for &b in out[1..3].iter().chain(&out[4..13]) {
            crc ^= b;
            for _ in 0..8 {
                crc = crc << 1 ^ if crc & 0x80 != 0 { 0x1D } else { 0 };
            }
        }
        out[3] = crc;
        n
    }

    /// Who gets how many bits (A2DP, 12.6.3.2, both sides together).
    fn share(&self, scales: &[[u32; BANDS]; 2]) -> [[u32; BANDS]; 2] {
        // The same at 44.1 and 48 kHz.
        const LESS: [i32; BANDS] = [-4, 0, 0, 0, 0, 0, 1, 2];
        let mut need = [[0i32; BANDS]; 2];
        for c in 0..2 {
            for b in 0..BANDS {
                let f = scales[c][b] as i32;
                let l = f - LESS[b];
                need[c][b] = match (f, l) {
                    (0, _) => -5,
                    (_, 1..) => l / 2,
                    _ => l,
                };
            }
        }
        let pool = self.pool as i32;
        let most = need.iter().flatten().copied().max().unwrap_or(0);
        let (mut count, mut slice, mut cut) = (0, 0, most + 1);
        loop {
            cut -= 1;
            count += slice;
            slice = 0;
            for &n in need.iter().flatten() {
                if n > cut + 1 && n < cut + 16 {
                    slice += 1;
                } else if n == cut + 1 {
                    slice += 2;
                }
            }
            if count + slice >= pool {
                break;
            }
        }
        if count + slice == pool {
            count += slice;
            cut -= 1;
        }
        let mut bits = need.map(|c| c.map(|n| if n < cut + 2 { 0 } else { (n - cut).min(16) as u32 }));
        // What is left goes from the lowest band up, left before right.
        for b in 0..BANDS {
            for c in 0..2 {
                if count >= pool {
                    break;
                }
                if (2..16).contains(&bits[c][b]) {
                    bits[c][b] += 1;
                    count += 1;
                } else if need[c][b] == cut + 1 && pool > count + 1 {
                    bits[c][b] = 2;
                    count += 2;
                }
            }
        }
        for b in 0..BANDS {
            for side in bits.iter_mut() {
                if count < pool && side[b] < 16 {
                    side[b] += 1;
                    count += 1;
                }
            }
        }
        bits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Two tones and a sweep through the encoder and ffmpeg's decoder.
    #[test]
    fn sound_comes_back() {
        if Command::new("ffmpeg").arg("-version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("neo-sbc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for rate in [44_100, 48_000] {
            let n = FRAMES * 400;
            let tone = |hz: f64, i: usize| (i as f64 * hz * std::f64::consts::TAU / rate as f64).sin();
            let sound: Vec<i16> = (0..n)
                .flat_map(|i| {
                    let both = 6000.0 * tone(440.0, i);
                    [both + 5000.0 * tone(1000.0, i), both + 3000.0 * tone(6300.0, i)]
                })
                .map(|v| v as i16)
                .collect();
            let mut e = Encoder::new(rate, 53);
            let mut all = Vec::new();
            for f in sound.chunks_exact(2 * FRAMES) {
                let mut out = [0; LONGEST];
                let n = e.frame(f.try_into().unwrap(), &mut out);
                assert_eq!(n, 119);
                all.extend(&out[..n]);
            }
            let (a, b) = (dir.join("a.sbc"), dir.join("b.raw"));
            std::fs::write(&a, &all).unwrap();
            let run = Command::new("ffmpeg")
                .args(["-loglevel", "error", "-y", "-i"])
                .arg(&a)
                .args(["-f", "s16le"])
                .arg(&b)
                .output()
                .unwrap();
            assert!(run.stderr.is_empty(), "{}", String::from_utf8_lossy(&run.stderr));
            let back: Vec<i16> =
                std::fs::read(&b).unwrap().chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            // Both filters together hold the sound back by 73 samples.
            let best = (60..90)
                .map(|late| {
                    let pairs = (4000..2 * n - 400).map(|i| (sound[i] as f64, back[i + 2 * late] as f64));
                    let (s, e) = pairs.fold((0.0, 0.0), |a, (x, y)| (a.0 + x * x, a.1 + (x - y) * (x - y)));
                    (10.0 * (s / e.max(1.0)).log10(), late)
                })
                .fold((-99.0, 0), |a, b| if b.0 > a.0 { b } else { a });
            println!("{rate}: {best:?}");
            assert!(best.0 > 35.0, "{rate}: {best:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
