//! Step 1530: a file's sound as it is: stereo frames at its own rate, 32
//! bits a side (16 and 24-bit samples sit at the top), for the card's
//! music queue. Mono plays in both ears; of more than two channels the
//! first two are taken.
//!
//! Inspired by: AHI's high-quality modes (Martin Blom, Amiga, 1996).

use crate::{Format, RATE};

pub type Frame = [i32; 2];

/// Frames of a WAV's samples: (bytes used, frames written).
pub fn wav(fm: &Format, bytes: &[u8], out: &mut [Frame]) -> (usize, usize) {
    let (fb, step) = (fm.frame_bytes().max(1), fm.bits as usize / 8);
    let one = |b: &[u8]| match fm.bits {
        8 => (b[0] as i32 - 128) << 24,
        16 => i32::from_le_bytes([0, 0, b[0], b[1]]),
        24 => i32::from_le_bytes([0, b[0], b[1], b[2]]),
        _ => i32::from_le_bytes([b[0], b[1], b[2], b[3]]),
    };
    let mut n = 0;
    for (f, o) in bytes.chunks_exact(fb).zip(out.iter_mut()) {
        let l = one(f);
        *o = [l, if fm.channels > 1 { one(&f[step..]) } else { l }];
        n += 1;
    }
    (n * fb, n)
}

/// 16-bit samples of `channels` as frames.
pub fn from16(pcm: &[i16], channels: usize, out: &mut [Frame]) -> usize {
    let mut n = 0;
    for (f, o) in pcm.chunks_exact(channels.max(1)).zip(out.iter_mut()) {
        let l = (f[0] as i32) << 16;
        *o = [l, if channels > 1 { (f[1] as i32) << 16 } else { l }];
        n += 1;
    }
    n
}

/// The music's volume, 0 to 100; 100 leaves every bit as it is.
pub fn loud(frames: &mut [Frame], percent: u32) {
    if percent >= 100 {
        return;
    }
    for v in frames.iter_mut().flatten() {
        *v = (*v as i64 * percent as i64 / 100) as i32;
    }
}

/// The loudest of each side, 0 to 100.
pub fn levels(frames: &[Frame]) -> [u32; 2] {
    let mut top = [0u32; 2];
    for f in frames {
        top = [top[0].max(f[0].unsigned_abs()), top[1].max(f[1].unsigned_abs())];
    }
    top.map(|t| ((t >> 16) * 100 / 32768).min(100))
}

/// A quieter copy for the eyes and for *Save*: frames down to the working
/// form, 24 kHz in the middle, each sample the mean of what it covers.
#[derive(Clone, Copy, Default)]
pub struct Down {
    acc: u32,
    sum: i64,
    n: i64,
}

impl Down {
    pub const fn new() -> Down {
        Down { acc: 0, sum: 0, n: 0 }
    }

    pub fn push(&mut self, f: Frame, rate: u32, mut give: impl FnMut(i16)) {
        let mid = (f[0] as i64 + f[1] as i64) / 2;
        self.sum += mid;
        self.n += 1;
        self.acc += RATE;
        while self.acc >= rate.max(1) {
            self.acc -= rate.max(1);
            give(((if self.n > 0 { self.sum / self.n } else { mid }) >> 16) as i16);
            (self.sum, self.n) = (0, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fm(channels: u16, bits: u16) -> Format {
        Format { channels, rate: 44_100, bits, data: 0, data_len: 0 }
    }

    #[test]
    fn every_bit_is_kept() {
        let mut out = [[0; 2]; 4];
        assert_eq!(wav(&fm(2, 16), &[1, 2, 3, 0x84, 9], &mut out), (4, 1));
        assert_eq!(out[0], [0x0201_0000, 0x8403_0000u32 as i32]);
        assert_eq!(wav(&fm(2, 24), &[1, 2, 3, 4, 5, 6], &mut out), (6, 1));
        assert_eq!(out[0], [0x0302_0100, 0x0605_0400]);
        assert_eq!(wav(&fm(1, 16), &[1, 2, 3, 4], &mut out), (4, 2));
        assert_eq!(out[1], [0x0403_0000, 0x0403_0000]);
        assert_eq!(wav(&fm(6, 8), &[255, 0, 1, 1, 1, 1], &mut out), (6, 1));
        assert_eq!(out[0], [127 << 24, -128 << 24]);
        assert_eq!(from16(&[1, -2, 3], 2, &mut out), 1);
        assert_eq!(out[0], [65536, -131072]);
        loud(&mut out, 100);
        assert_eq!(out[0], [65536, -131072]);
        loud(&mut out, 50);
        assert_eq!(out[0], [32768, -65536]);
        assert_eq!(levels(&[[i32::MIN, 0], [0, i32::MAX / 2]]), [100, 49]);
    }

    #[test]
    fn down_gives_24_khz() {
        for rate in [8_000u32, 24_000, 44_100, 96_000] {
            let (mut d, mut n) = (Down::default(), 0);
            for _ in 0..rate {
                d.push([1000 << 16; 2], rate, |v| {
                    assert_eq!(v, 1000, "{rate}");
                    n += 1;
                });
            }
            assert_eq!(n, RATE);
        }
    }
}
