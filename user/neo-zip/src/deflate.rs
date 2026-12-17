//! Deflate writer (RFC 1951), step 772 second part: LZ77 with a small hash
//! table (one candidate per 3-byte hash, no allocation) and the fixed
//! Huffman codes, in one final block. Simple and fast; zip, 7-Zip and
//! Windows' Explorer read it. Returns None when the output does not fit
//! (the caller then stores the file as it is).

struct Bits<'a> {
    out: &'a mut [u8],
    len: usize,
    acc: u32,
    n: u32,
    full: bool,
}

impl Bits<'_> {
    /// `k` bits of `v`, least significant first.
    fn put(&mut self, v: u32, k: u32) {
        self.acc |= v << self.n;
        self.n += k;
        while self.n >= 8 {
            if self.len < self.out.len() {
                self.out[self.len] = self.acc as u8;
                self.len += 1;
            } else {
                self.full = true;
            }
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// A Huffman code of `k` bits, most significant first.
    fn code(&mut self, c: u32, k: u32) {
        let mut r = 0;
        for i in 0..k {
            r |= ((c >> i) & 1) << (k - 1 - i);
        }
        self.put(r, k);
    }
    fn flush(&mut self) {
        if self.n > 0 {
            self.put(0, 8 - self.n);
        }
    }
}

fn literal(b: &mut Bits, v: u32) {
    match v {
        0..=143 => b.code(0x30 + v, 8),
        144..=255 => b.code(0x190 + v - 144, 9),
        256..=279 => b.code(v - 256, 7),
        _ => b.code(0xC0 + v - 280, 8),
    }
}

const LEN_BASE: [u16; 29] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] =
    [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

fn matched(b: &mut Bits, len: usize, dist: usize) {
    let li = LEN_BASE.iter().rposition(|&x| x as usize <= len).unwrap_or(0);
    literal(b, 257 + li as u32);
    b.put((len - LEN_BASE[li] as usize) as u32, LEN_EXTRA[li] as u32);
    let di = DIST_BASE.iter().rposition(|&x| x as usize <= dist).unwrap_or(0);
    b.code(di as u32, 5);
    b.put((dist - DIST_BASE[di] as usize) as u32, DIST_EXTRA[di] as u32);
}

const HASH: usize = 2048;

/// Compresses `data` into `out`; the deflate stream's length, or None if
/// it does not fit.
pub fn compress(data: &[u8], out: &mut [u8]) -> Option<usize> {
    let mut b = Bits { out, len: 0, acc: 0, n: 0, full: false };
    // BFINAL = 1, BTYPE = 01 (fixed Huffman).
    b.put(1, 1);
    b.put(1, 2);
    let mut head = [u32::MAX; HASH];
    let hash = |i: usize| -> usize {
        let v = (data[i] as u32) << 16 | (data[i + 1] as u32) << 8 | data[i + 2] as u32;
        (v.wrapping_mul(2_654_435_761) >> 21) as usize % HASH
    };
    let mut i = 0;
    while i < data.len() {
        if b.full {
            return None;
        }
        if i + 3 <= data.len() {
            let h = hash(i);
            let cand = head[h];
            head[h] = i as u32;
            if cand != u32::MAX {
                let c = cand as usize;
                let dist = i - c;
                if dist > 0 && dist <= 32_768 {
                    let mut len = 0;
                    while len < 258 && i + len < data.len() && data[c + len] == data[i + len] {
                        len += 1;
                    }
                    if len >= 3 {
                        matched(&mut b, len, dist);
                        // Keep the table fresh inside the match too.
                        for k in i + 1..(i + len).min(data.len().saturating_sub(2)) {
                            head[hash(k)] = k as u32;
                        }
                        i += len;
                        continue;
                    }
                }
            }
        }
        literal(&mut b, data[i] as u32);
        i += 1;
    }
    literal(&mut b, 256);
    b.flush();
    (!b.full).then_some(b.len)
}
