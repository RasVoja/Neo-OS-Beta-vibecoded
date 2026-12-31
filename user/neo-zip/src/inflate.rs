//! DEFLATE (RFC 1951) decoding: stored, fixed and dynamic Huffman blocks.
//! No allocation: the caller gives the output buffer, which is also the
//! window for back references.

/// Why inflating stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The data ended in the middle.
    Short,
    /// A code, length or distance that cannot be.
    Bad,
    /// The output buffer is full.
    Full,
}

/// Bits from a 64-bit store, filled eight bytes at a time (step 1479).
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    bit: u64,
    bits: u32,
}

impl Bits<'_> {
    /// Fills the store to at least 56 bits, or with all there is.
    #[inline(always)]
    fn refill(&mut self) {
        if let Some(b) = self.data.get(self.at..self.at + 8) {
            let v = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
            self.bit |= v << self.bits;
            let n = (63 - self.bits) / 8;
            self.at += n as usize;
            self.bits += n * 8;
            // Only whole bytes that were counted stay in the store.
            self.bit &= (1u64 << self.bits) - 1;
        } else {
            while self.bits <= 48 && self.at < self.data.len() {
                self.bit |= (self.data[self.at] as u64) << self.bits;
                self.at += 1;
                self.bits += 8;
            }
        }
    }
    #[inline(always)]
    fn take(&mut self, n: u32) -> Result<u32, Error> {
        if self.bits < n {
            self.refill();
            if self.bits < n {
                return Err(Error::Short);
            }
        }
        let v = self.bit & ((1u64 << n) - 1);
        self.bit >>= n;
        self.bits -= n;
        Ok(v as u32)
    }
    /// To a byte's edge, with the whole bytes in the store given back.
    fn byte_align(&mut self) {
        self.at -= (self.bits / 8) as usize;
        self.bit = 0;
        self.bits = 0;
    }
}

/// Codes up to this long come from the table in one look.
const FAST: u32 = 9;

/// A canonical Huffman table: counts per length and symbols in order, and
/// for the short codes a table by the next nine bits (length in the top
/// four bits, 0 = a longer code).
struct Huffman {
    count: [u16; 16],
    symbol: [u16; 288],
    fast: [u16; 1 << FAST],
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Huffman, Error> {
        let mut h = Huffman { count: [0; 16], symbol: [0; 288], fast: [0; 1 << FAST] };
        for &l in lengths {
            h.count[l as usize] += 1;
        }
        h.count[0] = 0;
        let mut left: i32 = 1;
        for len in 1..16 {
            left <<= 1;
            left -= h.count[len] as i32;
            if left < 0 {
                return Err(Error::Bad);
            }
        }
        let mut offs = [0u16; 16];
        let mut next = [0u16; 16];
        for len in 1..15 {
            offs[len + 1] = offs[len] + h.count[len];
            next[len + 1] = (next[len] + h.count[len]) << 1;
        }
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 {
                h.symbol[offs[l as usize] as usize] = sym as u16;
                offs[l as usize] += 1;
                let code = next[l as usize];
                next[l as usize] += 1;
                if l as u32 <= FAST {
                    // The code comes most significant bit first.
                    let mut k = (code.reverse_bits() >> (16 - l)) as usize;
                    while k < 1 << FAST {
                        h.fast[k] = (l as u16) << 12 | sym as u16;
                        k += 1 << l;
                    }
                }
            }
        }
        Ok(h)
    }

    #[inline(always)]
    fn decode(&self, b: &mut Bits) -> Result<u16, Error> {
        if b.bits < 15 {
            b.refill();
        }
        let e = self.fast[(b.bit & ((1 << FAST) - 1)) as usize];
        let l = (e >> 12) as u32;
        if l > 0 && l <= b.bits {
            b.bit >>= l;
            b.bits -= l;
            return Ok(e & 0xFFF);
        }
        self.long(b)
    }

    /// A code longer than the table, or the end of the data.
    #[cold]
    fn long(&self, b: &mut Bits) -> Result<u16, Error> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= b.take(1)? as i32;
            let count = self.count[len] as i32;
            if code - count < first {
                return Ok(self.symbol[(index + (code - first)) as usize]);
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err(Error::Bad)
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

/// Inflates `data` into `out`; returns how many bytes were written.
pub fn inflate(data: &[u8], out: &mut [u8]) -> Result<usize, Error> {
    let mut b = Bits { data, at: 0, bit: 0, bits: 0 };
    let mut n = 0;
    loop {
        let last = b.take(1)?;
        match b.take(2)? {
            0 => {
                b.byte_align();
                let len = b.take(16)? as usize;
                let nlen = b.take(16)? as usize;
                if len != !nlen & 0xFFFF {
                    return Err(Error::Bad);
                }
                // The four bytes just read may have filled the store again.
                b.byte_align();
                let have = len.min(data.len() - b.at);
                if have > out.len() - n {
                    return Err(Error::Full);
                }
                out[n..n + have].copy_from_slice(&data[b.at..b.at + have]);
                b.at += have;
                n += have;
                if have < len {
                    return Err(Error::Short);
                }
            }
            1 => {
                let mut l = [0u8; 288];
                l[..144].fill(8);
                l[144..256].fill(9);
                l[256..280].fill(7);
                l[280..].fill(8);
                let lit = Huffman::new(&l)?;
                let dist = Huffman::new(&[5u8; 30])?;
                n = codes(&mut b, &lit, &dist, out, n)?;
            }
            2 => {
                let hlit = b.take(5)? as usize + 257;
                let hdist = b.take(5)? as usize + 1;
                let hclen = b.take(4)? as usize + 4;
                const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                let mut cl = [0u8; 19];
                for &o in ORDER.iter().take(hclen) {
                    cl[o] = b.take(3)? as u8;
                }
                let clh = Huffman::new(&cl)?;
                let mut lens = [0u8; 320];
                let mut i = 0;
                while i < hlit + hdist {
                    let sym = clh.decode(&mut b)?;
                    let (value, times) = match sym {
                        0..=15 => (sym as u8, 1),
                        16 => {
                            if i == 0 {
                                return Err(Error::Bad);
                            }
                            (lens[i - 1], 3 + b.take(2)? as usize)
                        }
                        17 => (0, 3 + b.take(3)? as usize),
                        _ => (0, 11 + b.take(7)? as usize),
                    };
                    if i + times > hlit + hdist {
                        return Err(Error::Bad);
                    }
                    lens[i..i + times].fill(value);
                    i += times;
                }
                if hlit > 286 || hdist > 30 || lens[256] == 0 {
                    return Err(Error::Bad);
                }
                let lit = Huffman::new(&lens[..hlit])?;
                let dist = Huffman::new(&lens[hlit..hlit + hdist])?;
                n = codes(&mut b, &lit, &dist, out, n)?;
            }
            _ => return Err(Error::Bad),
        }
        if last == 1 {
            return Ok(n);
        }
    }
}

fn codes(b: &mut Bits, lit: &Huffman, dist: &Huffman, out: &mut [u8], mut n: usize) -> Result<usize, Error> {
    loop {
        let sym = lit.decode(b)? as usize;
        if sym < 256 {
            *out.get_mut(n).ok_or(Error::Full)? = sym as u8;
            n += 1;
        } else if sym == 256 {
            return Ok(n);
        } else {
            let s = sym - 257;
            if s >= 29 {
                return Err(Error::Bad);
            }
            let len = LEN_BASE[s] as usize + b.take(LEN_EXTRA[s] as u32)? as usize;
            let d = dist.decode(b)? as usize;
            if d >= 30 {
                return Err(Error::Bad);
            }
            let back = DIST_BASE[d] as usize + b.take(DIST_EXTRA[d] as u32)? as usize;
            if back > n {
                return Err(Error::Bad);
            }
            if n + len > out.len() {
                return Err(Error::Full);
            }
            if back >= len {
                out.copy_within(n - back..n - back + len, n);
            } else if back == 1 {
                let v = out[n - 1];
                out[n..n + len].fill(v);
            } else {
                for k in n..n + len {
                    out[k] = out[k - back];
                }
            }
            n += len;
        }
    }
}
