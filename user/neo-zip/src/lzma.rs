//! LZMA, unpacking only (round 104): the programs in BOOT: take a fifth
//! less room than with deflate. Raw streams with lc 3, lp 0 and pb 2, whose
//! unpacked length is known; the output buffer is the dictionary.
//!
//! Written from the LZMA specification (Igor Pavlov, public domain, 2015).

/// What went wrong: the stream is damaged or shorter than it says.
#[derive(Debug, PartialEq, Eq)]
pub struct Damaged;

const HALF: u16 = 1024;
const STATES: usize = 12;

struct Range<'a> {
    input: &'a [u8],
    at: usize,
    range: u32,
    code: u32,
}

impl Range<'_> {
    fn byte(&mut self) -> u32 {
        let b = self.input.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        b as u32
    }

    #[inline(always)]
    fn even(&mut self) {
        if self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | self.byte();
        }
    }

    #[inline(always)]
    fn bit(&mut self, p: &mut u16) -> usize {
        let bound = (self.range >> 11) * *p as u32;
        let one = self.code >= bound;
        if one {
            self.range -= bound;
            self.code -= bound;
            *p -= *p >> 5;
        } else {
            self.range = bound;
            *p += (2048 - *p) >> 5;
        }
        self.even();
        one as usize
    }

    fn plain(&mut self, bits: u32) -> usize {
        let mut v = 0;
        for _ in 0..bits {
            self.range >>= 1;
            let one = self.code >= self.range;
            if one {
                self.code -= self.range;
            }
            v = v << 1 | one as usize;
            self.even();
        }
        v
    }

    /// `bits` bits, the highest first.
    fn tree(&mut self, p: &mut [u16], bits: u32) -> usize {
        let mut m = 1;
        for _ in 0..bits {
            m = m << 1 | self.bit(&mut p[m]);
        }
        m - (1 << bits)
    }

    /// The lowest first.
    fn back(&mut self, p: &mut [u16], bits: u32) -> usize {
        let (mut m, mut v) = (1, 0);
        for k in 0..bits {
            let b = self.bit(&mut p[m]);
            m = m << 1 | b;
            v |= b << k;
        }
        v
    }
}

#[repr(C)]
struct Length {
    choice: [u16; 2],
    low: [[u16; 8]; 4],
    mid: [[u16; 8]; 4],
    high: [u16; 256],
}

impl Length {
    const fn new() -> Length {
        Length { choice: [HALF; 2], low: [[HALF; 8]; 4], mid: [[HALF; 8]; 4], high: [HALF; 256] }
    }

    fn get(&mut self, r: &mut Range, place: usize) -> usize {
        if r.bit(&mut self.choice[0]) == 0 {
            2 + r.tree(&mut self.low[place], 3)
        } else if r.bit(&mut self.choice[1]) == 0 {
            10 + r.tree(&mut self.mid[place], 3)
        } else {
            18 + r.tree(&mut self.high, 8)
        }
    }
}

/// The chances learnt so far: about 14 KiB, so it lives in memory the
/// caller gives.
#[repr(C)]
pub struct Model {
    literal: [[u16; 0x400]; 8],
    is_match: [[u16; 4]; 16],
    is_rep: [u16; STATES],
    rep0: [u16; STATES],
    rep1: [u16; STATES],
    rep2: [u16; STATES],
    rep0_long: [[u16; 4]; STATES],
    slot: [[u16; 64]; 4],
    special: [u16; 128],
    align: [u16; 16],
    length: Length,
    rep_length: Length,
}

/// 16-bit words that a `Model` takes.
pub const ROOM: usize = core::mem::size_of::<Model>() / 2;

impl Model {
    /// A new model in the caller's memory, so that it is never on a stack.
    pub fn within(room: &mut [u16; ROOM]) -> &mut Model {
        room.fill(HALF);
        // Safe: a Model is nothing but u16 (repr C, no gaps) and exactly
        // this long.
        unsafe { &mut *room.as_mut_ptr().cast::<Model>() }
    }

    pub const fn new() -> Model {
        Model {
            literal: [[HALF; 0x400]; 8],
            is_match: [[HALF; 4]; 16],
            is_rep: [HALF; STATES],
            rep0: [HALF; STATES],
            rep1: [HALF; STATES],
            rep2: [HALF; STATES],
            rep0_long: [[HALF; 4]; STATES],
            slot: [[HALF; 64]; 4],
            special: [HALF; 128],
            align: [HALF; 16],
            length: Length::new(),
            rep_length: Length::new(),
        }
    }
}

impl Default for Model {
    fn default() -> Self {
        Model::new()
    }
}

/// Unpacks `input` until `out` is full. `m` must be new.
pub fn unlzma(input: &[u8], out: &mut [u8], m: &mut Model) -> Result<(), Damaged> {
    if input.len() < 5 || input[0] != 0 {
        return Err(Damaged);
    }
    let code = u32::from_be_bytes([input[1], input[2], input[3], input[4]]);
    let mut r = Range { input, at: 5, range: u32::MAX, code };
    let (mut state, mut reps) = (0usize, [0usize; 4]);
    let mut n = 0;
    while n < out.len() {
        // Read past the end: the zeros that come then mean nothing.
        if r.at > input.len() + 8 {
            return Err(Damaged);
        }
        let place = n & 3;
        if r.bit(&mut m.is_match[state & 15][place]) == 0 {
            let before = if n > 0 { out[n - 1] } else { 0 };
            let p = &mut m.literal[(before >> 5) as usize & 7];
            let mut s = 1usize;
            if state >= 7 {
                // Beside the byte that the last match would have given.
                let mut near = *out.get(n.wrapping_sub(reps[0] + 1)).ok_or(Damaged)? as usize;
                while s < 0x100 {
                    let nb = near >> 7 & 1;
                    near <<= 1;
                    let b = r.bit(&mut p[((1 + nb) << 8 | s) & 0x3FF]);
                    s = s << 1 | b;
                    if nb != b {
                        break;
                    }
                }
            }
            while s < 0x100 {
                s = s << 1 | r.bit(&mut p[s & 0x3FF]);
            }
            out[n] = s as u8;
            n += 1;
            state = match state {
                0..=3 => 0,
                4..=9 => state - 3,
                _ => state - 6,
            };
            continue;
        }
        let len = if r.bit(&mut m.is_rep[state]) == 0 {
            // A new distance.
            reps.copy_within(0..3, 1);
            let len = m.length.get(&mut r, place);
            state = if state < 7 { 7 } else { 10 };
            let slot = r.tree(&mut m.slot[(len - 2).min(3)], 6);
            reps[0] = if slot < 4 {
                slot
            } else {
                let bits = (slot >> 1) as u32 - 1;
                let base = (2 | slot & 1) << bits;
                if slot < 14 {
                    base + r.back(&mut m.special[base - slot..], bits)
                } else {
                    base + (r.plain(bits - 4) << 4) + r.back(&mut m.align, 4)
                }
            };
            len
        } else {
            if r.bit(&mut m.rep0[state]) == 0 {
                if r.bit(&mut m.rep0_long[state][place]) == 0 {
                    // One byte from the last distance.
                    out[n] = *out.get(n.wrapping_sub(reps[0] + 1)).ok_or(Damaged)?;
                    n += 1;
                    state = if state < 7 { 9 } else { 11 };
                    continue;
                }
            } else {
                let k = if r.bit(&mut m.rep1[state]) == 0 { 1 } else { 2 + r.bit(&mut m.rep2[state]) };
                let d = reps[k];
                reps.copy_within(0..k, 1);
                reps[0] = d;
            }
            state = if state < 7 { 8 } else { 11 };
            m.rep_length.get(&mut r, place)
        };
        let back = reps[0] + 1;
        if back > n || len > out.len() - n {
            return Err(Damaged);
        }
        if back >= len {
            out.copy_within(n - back..n - back + len, n);
        } else {
            for k in n..n + len {
                out[k] = out[k - back];
            }
        }
        n += len;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::{boxed::Box, vec};

    // python3: lzma.compress(data, FORMAT_RAW, filters=[LZMA1, preset 9]).
    const PACKED: &[u8] = include_bytes!("../tests/words.lzma");
    const WORDS: &[u8] = include_bytes!("../tests/words.txt");

    #[test]
    fn unpacks() {
        let mut out = vec![0u8; WORDS.len()];
        assert_eq!(unlzma(PACKED, &mut out, Model::within(&mut Box::new([0; ROOM]))), Ok(()));
        assert!(out == WORDS);
    }

    #[test]
    fn damage_is_an_error_not_a_crash() {
        let mut out = vec![0u8; WORDS.len()];
        assert_eq!(unlzma(&PACKED[..PACKED.len() / 2], &mut out, &mut Box::new(Model::new())), Err(Damaged));
        for k in (1..PACKED.len()).step_by(37) {
            let mut b = PACKED.to_vec();
            b[k] ^= 0x55;
            let _ = unlzma(&b, &mut out, &mut Box::new(Model::new()));
        }
        assert_eq!(unlzma(&[], &mut out, &mut Box::new(Model::new())), Err(Damaged));
    }

    #[test]
    fn a_real_program_if_there() {
        let (Ok(p), Ok(d)) = (std::fs::read("/tmp/big.lzma"), std::fs::read("/tmp/big")) else { return };
        let mut out = vec![0u8; d.len()];
        let t = std::time::Instant::now();
        assert_eq!(unlzma(&p, &mut out, &mut Box::new(Model::new())), Ok(()));
        std::eprintln!("{} bytes in {:?}", d.len(), t.elapsed());
        assert!(out == d);
    }
}
