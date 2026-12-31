//! Step 1530: music at the file's own rate. The kernel's music queue
//! hands stereo frames (32 bits a side, whatever the file had at the
//! top) to the card; when the card cannot play the file's rate, `Rate`
//! changes it with a windowed sinc in whole numbers, and when it can, the
//! frames pass untouched, bit for bit.
//!
//! End user: nothing to do. Power user: the display of Hi Fi Sound Box
//! says both rates.
//!
//! Inspired by: libsamplerate (Erik de Castro Lopo, 2002), foobar2000's
//! output modes (Peter Pawłowski, Windows, 2002).

use crate::sinc::{HALF, NEAR};

pub type Frame = [i32; 2];
const TAPS: usize = 32;

/// One change of rate, frame by frame.
pub struct Rate {
    from: u32,
    to: u32,
    hist: [Frame; TAPS],
    /// The oldest frame in `hist`.
    at: usize,
    /// Where between two frames the next one falls, in `to`-ths.
    acc: u32,
}

impl Rate {
    pub const fn new(from: u32, to: u32) -> Rate {
        Rate { from, to, hist: [[0; 2]; TAPS], at: 0, acc: 0 }
    }

    pub fn is(&self, from: u32, to: u32) -> bool {
        self.from == from && self.to == to
    }

    /// The next frame at the new rate; `next` gives the frames of the old
    /// one and `None` at the end of what there is.
    pub fn frame(&mut self, mut next: impl FnMut() -> Option<Frame>) -> Option<Frame> {
        if self.from == self.to {
            return next();
        }
        self.acc += self.from;
        while self.acc >= self.to {
            let f = match next() {
                Some(f) => f,
                None => {
                    // Asked again later from the same place.
                    self.acc -= self.from.min(self.acc);
                    return None;
                }
            };
            self.acc -= self.to;
            self.hist[self.at] = f;
            self.at = (self.at + 1) % TAPS;
        }
        let place = self.acc as u64 * 32 * 256 / self.to as u64;
        let (p, f) = ((place / 256) as usize, (place % 256) as i32);
        let t = if self.from as u64 * 10 > self.to as u64 * 15 { &HALF } else { &NEAR };
        let (a, b) = (&t[p], &t[p + 1]);
        let mut sum = [0i64; 2];
        for k in 0..TAPS {
            let c = (a[k] * 256 + (b[k] - a[k]) * f) as i64;
            let h = self.hist[(self.at + k) % TAPS];
            sum[0] += h[0] as i64 * c;
            sum[1] += h[1] as i64 * c;
        }
        Some(sum.map(|s| (s >> 23).clamp(i32::MIN as i64, i32::MAX as i64) as i32))
    }
}

/// A frame for a 16-bit card, rounded; a 16-bit file comes out as it was.
pub fn to16(v: i32) -> i16 {
    (v.saturating_add(0x8000) >> 16) as i16
}

/// A frame for a 24-bit card, at the top of 32 bits.
pub fn to24(v: i32) -> i32 {
    v.saturating_add(0x80) & !0xFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn sine(hz: f64, rate: u32, n: usize) -> Vec<Frame> {
        (0..n)
            .map(|i| {
                let v = (i as f64 * hz * 2.0 * std::f64::consts::PI / rate as f64).sin();
                [(v * 1.0e9) as i32, (-v * 1.0e9) as i32]
            })
            .collect()
    }

    /// Amplitude of `hz` in the left side, and all the rest.
    fn split(s: &[Frame], hz: f64, rate: u32) -> (f64, f64) {
        let (mut a, mut b) = (0.0, 0.0);
        let w = hz * 2.0 * std::f64::consts::PI / rate as f64;
        for (i, f) in s.iter().enumerate() {
            a += f[0] as f64 * (i as f64 * w).sin();
            b += f[0] as f64 * (i as f64 * w).cos();
        }
        let n = s.len() as f64 / 2.0;
        (a, b) = (a / n, b / n);
        let rest: f64 = s
            .iter()
            .enumerate()
            .map(|(i, f)| (f[0] as f64 - a * (i as f64 * w).sin() - b * (i as f64 * w).cos()).powi(2))
            .sum();
        ((a * a + b * b).sqrt(), (rest / s.len() as f64).sqrt())
    }

    fn change(from: u32, to: u32, hz: f64) -> (f64, f64) {
        let s = sine(hz, from, from as usize / 2);
        let mut it = s.into_iter();
        let mut r = Rate::new(from, to);
        let mut out = Vec::new();
        while let Some(f) = r.frame(|| it.next()) {
            out.push(f);
        }
        assert!((out.len() as i64 - to as i64 / 2).abs() <= 2, "{}", out.len());
        // Whole periods only: 1000 Hz steps over a tenth of a second.
        let part = &out[2000..2000 + to as usize / 10];
        split(part, hz, to)
    }

    #[test]
    fn clean_and_as_loud() {
        for (from, to) in [(44_100, 48_000), (48_000, 44_100), (96_000, 48_000), (96_000, 44_100), (24_000, 48_000)] {
            let (level, rest) = change(from, to, 1000.0);
            assert!((level / 1.0e9 - 1.0).abs() < 0.01, "{from} {to} {level}");
            assert!(rest / level < 0.001, "{from} {to} {}", rest / level);
        }
        let (level, _) = change(44_100, 48_000, 15_000.0);
        assert!(level / 1.0e9 > 0.9, "{level}");
    }

    #[test]
    fn what_does_not_fit_is_left_out() {
        // 30 kHz of a 96 kHz file must not come back as 18 kHz.
        let (level, rest) = change(96_000, 48_000, 30_000.0);
        assert!(level + rest < 1.0e7, "{level} {rest}");
    }

    #[test]
    fn same_rate_is_untouched() {
        let mut n = 0;
        let mut r = Rate::new(44_100, 44_100);
        while let Some(f) = r.frame(|| {
            n += 1;
            (n < 100).then_some([n * 65_537, -n])
        }) {
            assert_eq!(f, [n * 65_537, -n]);
        }
        for v in [-32768i32, -1, 0, 1, 32767] {
            assert_eq!(to16(v << 16) as i32, v);
        }
        assert_eq!(to16(i32::MAX), 32767);
        assert_eq!(to24(0x1234_5600), 0x1234_5600);
    }
}
