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

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    bit: u32,
    bits: u32,
}

impl Bits<'_> {
    fn need(&mut self, n: u32) -> Result<(), Error> {
        while self.bits < n {
            let b = *self.data.get(self.at).ok_or(Error::Short)?;
            self.at += 1;
            self.bit |= (b as u32) << self.bits;
            self.bits += 8;
        }
        Ok(())
    }
    fn take(&mut self, n: u32) -> Result<u32, Error> {
        if n == 0 {
            return Ok(0);
        }
        self.need(n)?;
        let v = self.bit & ((1u32 << n) - 1);
        self.bit >>= n;
        self.bits -= n;
        Ok(v)
    }
    fn byte_align(&mut self) {
        let drop = self.bits % 8;
        self.bit >>= drop;
        self.bits -= drop;
    }
}

/// A canonical Huffman table: counts per length and symbols in order.
struct Huffman {
    count: [u16; 16],
    symbol: [u16; 288],
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Huffman, Error> {
        let mut h = Huffman { count: [0; 16], symbol: [0; 288] };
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
        for len in 1..15 {
            offs[len + 1] = offs[len] + h.count[len];
        }
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 {
                h.symbol[offs[l as usize] as usize] = sym as u16;
                offs[l as usize] += 1;
            }
        }
        Ok(h)
    }

    fn decode(&self, b: &mut Bits) -> Result<u16, Error> {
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
                for _ in 0..len {
                    let byte = b.take(8)? as u8;
                    *out.get_mut(n).ok_or(Error::Full)? = byte;
                    n += 1;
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
            for k in 0..len {
                out[n + k] = out[n + k - back];
            }
            n += len;
        }
    }
}
