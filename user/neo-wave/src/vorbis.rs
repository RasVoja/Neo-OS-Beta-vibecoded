//! Step 1531: Ogg Vorbis, decoded natively, from the format's own
//! description (Vorbis I, Xiph.Org): mono and stereo, floor 1 (every
//! encoder since 2000 writes it), residues 0 to 2, blocks up to 8192.
//! It asks for no memory: the books of the file go into a fixed room.
//!
//! End user: every .ogg plays. Power user: `SOUNDBOX <file.ogg>`.
//!
//! Inspired by: Vorbis (Christopher Montgomery, Xiph.Org, 2000),
//! stb_vorbis (Sean Barrett, 2007) as the proof that it can be small.

use crate::full::Frame;
use crate::input::{Info, Source};
use crate::maths;
use crate::ogg::{Pages, PACKET};
use crate::opus::Place;

const HALF: usize = 4096;
/// Room for the file's books, in 32-bit words.
const ROOM: usize = 128 * 1024;
const BOOKS: usize = 256;
const FLOORS: usize = 16;
const RESIDUES: usize = 16;
const MAPPINGS: usize = 16;
/// Codes up to this length are found in one look.
const FAST: u32 = 9;
const NONE: u32 = u32::MAX;

/// A codebook: where its parts lie in the room.
#[derive(Clone, Copy)]
struct Book {
    dims: u32,
    entries: u32,
    /// `1 << FAST` words: entry << 8 | length, or `NONE`.
    fast: u32,
    /// Longer codes, sorted: (code from its first bit at the top, entry
    /// << 8 | length).
    long: u32,
    nlong: u32,
    /// The vectors: 0 none, 1 the lattice, 2 every one written out.
    kind: u8,
    sum: bool,
    values: u32,
    nvalues: u32,
}
const BOOK: Book = Book { dims: 0, entries: 0, fast: 0, long: 0, nlong: 0, kind: 0, sum: false, values: 0, nvalues: 0 };

#[derive(Clone, Copy)]
struct Floor {
    parts: usize,
    class: [u8; 32],
    dims: [u8; 16],
    subs: [u8; 16],
    master: [u8; 16],
    books: [[i16; 8]; 16],
    mult: u32,
    n: usize,
    x: [u16; 65],
    order: [u8; 65],
    near: [(u8, u8); 65],
}
const FLOOR: Floor = Floor {
    parts: 0,
    class: [0; 32],
    dims: [0; 16],
    subs: [0; 16],
    master: [0; 16],
    books: [[-1; 8]; 16],
    mult: 1,
    n: 0,
    x: [0; 65],
    order: [0; 65],
    near: [(0, 0); 65],
};

#[derive(Clone, Copy)]
struct Residue {
    kind: u8,
    begin: u32,
    end: u32,
    size: u32,
    classes: u32,
    book: u8,
    books: [[i16; 8]; 64],
}
const RESIDUE: Residue = Residue { kind: 0, begin: 0, end: 0, size: 1, classes: 1, book: 0, books: [[-1; 8]; 64] };

#[derive(Clone, Copy)]
struct Mapping {
    steps: usize,
    pairs: [(u8, u8); 4],
    mux: [u8; 2],
    floor: [u8; 16],
    residue: [u8; 16],
}
const MAPPING: Mapping = Mapping { steps: 0, pairs: [(0, 0); 4], mux: [0; 2], floor: [0; 16], residue: [0; 16] };

/// Bits of a packet, the lowest first.
struct Bits<'a> {
    b: &'a [u8],
    at: usize,
    hold: u64,
    n: u32,
    /// Asked for more than there is.
    over: bool,
}

impl<'a> Bits<'a> {
    fn new(b: &'a [u8]) -> Bits<'a> {
        Bits { b, at: 0, hold: 0, n: 0, over: false }
    }

    fn fill(&mut self) {
        while self.n <= 56 {
            let Some(&v) = self.b.get(self.at) else { return };
            self.hold |= (v as u64) << self.n;
            self.at += 1;
            self.n += 8;
        }
    }

    fn take(&mut self, n: u32) -> u32 {
        if self.n < n {
            self.fill();
            if self.n < n {
                self.over = true;
                (self.hold, self.n) = (0, 0);
                return 0;
            }
        }
        let v = (self.hold & ((1u64 << n) - 1)) as u32;
        self.hold >>= n;
        self.n -= n;
        v
    }

    fn one(&mut self) -> bool {
        self.take(1) != 0
    }
}

pub struct Vorbis {
    pages: Pages,
    packet: [u8; PACKET],
    room: [u32; ROOM],
    used: usize,
    books: [Book; BOOKS],
    floors: [Floor; FLOORS],
    residues: [Residue; RESIDUES],
    maps: [Mapping; MAPPINGS],
    modes: [(bool, u8); 64],
    nmodes: usize,
    channels: usize,
    /// The two block sizes, and the size of the last block.
    size: [usize; 2],
    before: usize,
    fresh: bool,
    /// The dB steps of floor 1.
    steps: [f32; 256],
    /// For each size: the turns of the transform and the window's half.
    turn: [[(f32, f32); HALF / 2]; 2],
    slope: [[f32; HALF]; 2],
    spec: [[f32; HALF]; 2],
    /// The second half of the last block, for the overlap.
    tail: [[f32; HALF]; 2],
    fft: [(f32, f32); HALF / 2],
    pcm: [[f32; HALF]; 2],
    first: u64,
    total: u64,
    out: Place,
}

fn ilog(v: u32) -> u32 {
    32 - v.leading_zeros()
}

/// Vorbis's own way of writing a float.
fn float(v: u32) -> f32 {
    let mut m = (v & 0x1F_FFFF) as f64;
    let mut e = (v >> 21 & 0x3FF) as i32 - 788;
    while e > 0 && m != 0.0 {
        m *= 2.0;
        e -= 1;
    }
    while e < 0 && m != 0.0 {
        m *= 0.5;
        e += 1;
    }
    (if v >> 31 != 0 { -m } else { m }) as f32
}

impl Default for Vorbis {
    fn default() -> Self {
        Vorbis::new()
    }
}

impl Vorbis {
    pub const fn new() -> Vorbis {
        Vorbis {
            pages: Pages::new(),
            packet: [0; PACKET],
            room: [0; ROOM],
            used: 0,
            books: [BOOK; BOOKS],
            floors: [FLOOR; FLOORS],
            residues: [RESIDUE; RESIDUES],
            maps: [MAPPING; MAPPINGS],
            modes: [(false, 0); 64],
            nmodes: 0,
            channels: 0,
            size: [0; 2],
            before: 0,
            fresh: true,
            steps: [0.0; 256],
            turn: [[(0.0, 0.0); HALF / 2]; 2],
            slope: [[0.0; HALF]; 2],
            spec: [[0.0; HALF]; 2],
            tail: [[0.0; HALF]; 2],
            fft: [(0.0, 0.0); HALF / 2],
            pcm: [[0.0; HALF]; 2],
            first: 0,
            total: 0,
            out: Place { have: 0, gone: 0, at: None, from: 0 },
        }
    }

    pub fn open(&mut self, s: &mut dyn Source, len: u64) -> Option<Info> {
        self.channels = 0;
        if !self.pages.open(s, len) {
            return None;
        }
        let n = self.pages.packet(s, &mut self.packet)?.len;
        let h = &self.packet[..n];
        if n < 30 || &h[..7] != b"\x01vorbis" || h[7..11] != [0; 4] {
            return None;
        }
        let (channels, rate) = (h[11] as usize, u32::from_le_bytes([h[12], h[13], h[14], h[15]]));
        let size = [1usize << (h[28] & 15), 1 << (h[28] >> 4)];
        if !matches!(channels, 1 | 2) || rate == 0 || size[0] < 64 || size[0] > size[1] || size[1] > 2 * HALF {
            return None;
        }
        // The names and the like, then the setup.
        self.pages.packet(s, &mut self.packet)?;
        let n = self.pages.packet(s, &mut self.packet)?.len;
        if n < 8 || &self.packet[..7] != b"\x05vorbis" {
            return None;
        }
        self.size = size;
        self.setup(n, channels)?;
        self.tables();
        self.first = self.pages.feed.place();
        self.total = self.pages.end(s);
        self.pages.go(self.first);
        self.channels = channels;
        self.fresh = true;
        self.out = Place { have: 0, gone: 0, at: Some(0), from: 0 };
        Some(Info { rate, channels: channels as u32, bits: 16, total: self.total })
    }

    fn keep(&mut self, n: usize) -> Option<usize> {
        let at = self.used;
        (at + n <= ROOM).then(|| {
            self.used += n;
            at
        })
    }

    /// The setup packet, `n` bytes in `packet`.
    fn setup(&mut self, n: usize, channels: usize) -> Option<()> {
        self.used = 0;
        // Read from the packet while the rest is written.
        // Safe: nothing in the setup touches `packet`.
        let b: &[u8] = unsafe { core::slice::from_raw_parts(self.packet.as_ptr(), n) };
        self.setup_from(&b[7..], channels)
    }

    fn setup_from(&mut self, b: &[u8], channels: usize) -> Option<()> {
        let mut b = Bits::new(b);
        let nbooks = b.take(8) as usize + 1;
        for k in 0..nbooks {
            self.books[k] = self.book(&mut b)?;
        }
        for _ in 0..b.take(6) + 1 {
            b.take(16);
        }
        let good = |v: u32| (v as usize) < nbooks;
        let nfloors = b.take(6) as usize + 1;
        if nfloors > FLOORS {
            return None;
        }
        for k in 0..nfloors {
            if b.take(16) != 1 {
                return None;
            }
            let mut f = FLOOR;
            f.parts = b.take(5) as usize;
            let mut classes = 0;
            for p in 0..f.parts {
                f.class[p] = b.take(4) as u8;
                classes = classes.max(f.class[p] as usize + 1);
            }
            for c in 0..classes {
                f.dims[c] = b.take(3) as u8 + 1;
                f.subs[c] = b.take(2) as u8;
                if f.subs[c] > 0 {
                    let m = b.take(8);
                    f.master[c] = good(m).then_some(m as u8)?;
                }
                for j in 0..1 << f.subs[c] {
                    let v = b.take(8);
                    f.books[c][j] = if v == 0 { -1 } else { good(v - 1).then_some(v as i16 - 1)? };
                }
            }
            f.mult = b.take(2) + 1;
            let bits = b.take(4);
            (f.x[0], f.x[1], f.n) = (0, (1u32 << bits).min(65_535) as u16, 2);
            for p in 0..f.parts {
                for _ in 0..f.dims[f.class[p] as usize] {
                    if f.n >= 65 {
                        return None;
                    }
                    f.x[f.n] = b.take(bits) as u16;
                    f.n += 1;
                }
            }
            for i in 0..f.n {
                f.order[i] = i as u8;
            }
            let x = f.x;
            f.order[..f.n].sort_unstable_by_key(|&i| x[i as usize]);
            for i in 2..f.n {
                let (mut lo, mut hi) = (0usize, 1usize);
                for j in 0..i {
                    if x[j] < x[i] && x[j] > x[lo] {
                        lo = j;
                    }
                    if x[j] > x[i] && x[j] < x[hi] {
                        hi = j;
                    }
                }
                f.near[i] = (lo as u8, hi as u8);
            }
            self.floors[k] = f;
        }
        let nres = b.take(6) as usize + 1;
        if nres > RESIDUES {
            return None;
        }
        for k in 0..nres {
            let mut r = RESIDUE;
            r.kind = b.take(16).min(9) as u8;
            r.begin = b.take(24);
            r.end = b.take(24);
            r.size = b.take(24) + 1;
            r.classes = b.take(6) + 1;
            let cb = b.take(8);
            if r.kind > 2 || !good(cb) || self.books[cb as usize].dims == 0 {
                return None;
            }
            r.book = cb as u8;
            let mut which = [0u32; 64];
            for w in which[..r.classes as usize].iter_mut() {
                let low = b.take(3);
                *w = low | if b.one() { b.take(5) << 3 } else { 0 };
            }
            for c in 0..r.classes as usize {
                for j in 0..8 {
                    if which[c] >> j & 1 != 0 {
                        let v = b.take(8);
                        if !good(v) || self.books[v as usize].kind == 0 {
                            return None;
                        }
                        r.books[c][j] = v as i16;
                    }
                }
            }
            self.residues[k] = r;
        }
        let nmaps = b.take(6) as usize + 1;
        if nmaps > MAPPINGS {
            return None;
        }
        for k in 0..nmaps {
            if b.take(16) != 0 {
                return None;
            }
            let mut m = MAPPING;
            let subs = if b.one() { b.take(4) as usize + 1 } else { 1 };
            if b.one() {
                m.steps = b.take(8) as usize + 1;
                let w = ilog(channels as u32 - 1);
                if m.steps > m.pairs.len() {
                    return None;
                }
                for p in m.pairs[..m.steps].iter_mut() {
                    *p = (b.take(w) as u8, b.take(w) as u8);
                    if p.0 == p.1 || p.0 as usize >= channels || p.1 as usize >= channels {
                        return None;
                    }
                }
            }
            if b.take(2) != 0 {
                return None;
            }
            if subs > 1 {
                for c in 0..channels {
                    m.mux[c] = b.take(4) as u8;
                    if m.mux[c] as usize >= subs {
                        return None;
                    }
                }
            }
            for j in 0..subs {
                b.take(8);
                (m.floor[j], m.residue[j]) = (b.take(8) as u8, b.take(8) as u8);
                if m.floor[j] as usize >= nfloors || m.residue[j] as usize >= nres {
                    return None;
                }
            }
            self.maps[k] = m;
        }
        self.nmodes = b.take(6) as usize + 1;
        for k in 0..self.nmodes {
            let big = b.one();
            let zero = b.take(32);
            let m = b.take(8);
            if zero != 0 || m as usize >= nmaps {
                return None;
            }
            self.modes[k] = (big, m as u8);
        }
        (b.one() && !b.over).then_some(())
    }

    /// One codebook of the setup.
    fn book(&mut self, b: &mut Bits) -> Option<Book> {
        if b.take(24) != 0x564342 {
            return None;
        }
        let mut k = BOOK;
        k.dims = b.take(16);
        k.entries = b.take(24);
        // The lengths, four in a word, in the room's free end.
        let words = (k.entries as usize).div_ceil(4);
        if self.used + words + (1 << FAST) > ROOM {
            return None;
        }
        let lens = ROOM - words;
        self.room[lens..].fill(0);
        let set = |room: &mut [u32], i: usize, l: u32| room[lens + i / 4] |= l << (i % 4 * 8);
        if b.one() {
            // In order of length.
            let (mut at, mut l) = (0usize, b.take(5) + 1);
            while at < k.entries as usize {
                let n = b.take(ilog(k.entries - at as u32)) as usize;
                if at + n > k.entries as usize || l > 32 || b.over {
                    return None;
                }
                for i in at..at + n {
                    set(&mut self.room, i, l);
                }
                at += n;
                l += 1;
            }
        } else {
            let sparse = b.one();
            for i in 0..k.entries as usize {
                if !sparse || b.one() {
                    let l = b.take(5) + 1;
                    set(&mut self.room, i, l);
                }
            }
        }
        if b.over {
            return None;
        }
        self.codes(&mut k, lens)?;
        let kind = b.take(4);
        match kind {
            0 => return Some(k),
            1 | 2 => {}
            _ => return None,
        }
        let (low, delta) = (float(b.take(32)), float(b.take(32)));
        let bits = b.take(4) + 1;
        k.sum = b.one();
        k.kind = kind as u8;
        k.nvalues = if kind == 1 {
            // The largest whole number whose power stays within.
            let mut v = 1u32;
            let fits = |v: u32| {
                let mut p = 1u64;
                for _ in 0..k.dims {
                    p *= v as u64;
                    if p > k.entries as u64 {
                        return false;
                    }
                }
                true
            };
            if k.dims == 0 {
                return None;
            }
            while fits(v + 1) {
                v += 1;
            }
            v
        } else {
            k.entries.checked_mul(k.dims)?
        };
        if k.nvalues as usize > ROOM {
            return None;
        }
        k.values = self.keep(k.nvalues as usize)? as u32;
        for i in 0..k.nvalues as usize {
            let v = b.take(bits) as f32 * delta + low;
            self.room[k.values as usize + i] = v.to_bits();
        }
        (!b.over).then_some(k)
    }

    /// Gives every entry its code, the lowest free one of its length.
    fn codes(&mut self, k: &mut Book, lens: usize) -> Option<()> {
        k.fast = self.keep(1 << FAST)? as u32;
        let fast = k.fast as usize;
        self.room[fast..fast + (1 << FAST)].fill(NONE);
        let len_of = |room: &[u32], i: usize| room[lens + i / 4] >> (i % 4 * 8) & 0xFF;
        let used = (0..k.entries as usize).filter(|&i| len_of(&self.room, i) > 0).count();
        k.nlong = (0..k.entries as usize).filter(|&i| len_of(&self.room, i) > FAST).count() as u32;
        if self.used + 2 * k.nlong as usize > lens {
            return None;
        }
        k.long = self.keep(2 * k.nlong as usize)? as u32;
        // free[l]: the next code of length l, its first bit at the top.
        let mut free = [0u32; 33];
        let (mut first, mut long) = (true, k.long as usize);
        for i in 0..k.entries as usize {
            let l = len_of(&self.room, i);
            if l == 0 {
                continue;
            }
            let code;
            if first {
                first = false;
                code = 0u32;
                for j in 1..=l {
                    free[j as usize] = 1u32 << (32 - j);
                }
            } else {
                let mut z = l;
                while z > 0 && free[z as usize] == 0 {
                    z -= 1;
                }
                if z == 0 {
                    return None;
                }
                code = free[z as usize];
                free[z as usize] = 0;
                for y in z + 1..=l {
                    free[y as usize] = code.wrapping_add(1u32 << (32 - y));
                }
            }
            let word = (i as u32) << 8 | l;
            if l <= FAST {
                let low = code.reverse_bits() as usize;
                let mut at = low;
                while at < 1 << FAST {
                    self.room[fast + at] = word;
                    at += 1 << l;
                }
            } else {
                self.room[long] = code;
                self.room[long + 1] = word;
                long += 2;
            }
        }
        // A book of one entry says it in one bit, whichever it is.
        if used == 1 {
            let w = self.room[fast..fast + (1 << FAST)].iter().copied().find(|&w| w != NONE).unwrap_or(NONE);
            self.room[fast..fast + (1 << FAST)].fill(w);
        }
        let pairs = k.nlong as usize;
        let (_, rest) = self.room.split_at_mut(k.long as usize);
        let (pairs, _) = rest[..2 * pairs].as_chunks_mut::<2>();
        pairs.sort_unstable_by_key(|p| p[0]);
        Some(())
    }

    /// The next entry of book `k`; None past the end.
    fn entry(&self, b: &mut Bits, k: &Book) -> Option<u32> {
        b.fill();
        let w = self.room[k.fast as usize + (b.hold & ((1 << FAST) - 1)) as usize];
        let w = if w != NONE {
            w
        } else {
            if k.nlong == 0 {
                b.over = true;
                return None;
            }
            let top = (b.hold as u32).reverse_bits();
            let list = &self.room[k.long as usize..(k.long + 2 * k.nlong) as usize];
            let (mut lo, mut hi) = (0usize, k.nlong as usize);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if list[2 * mid] <= top {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let l = list[2 * lo + 1] & 0xFF;
            if (top ^ list[2 * lo]) >> (32 - l) != 0 {
                b.over = true;
                return None;
            }
            list[2 * lo + 1]
        };
        let l = w & 0xFF;
        if b.n < l {
            b.over = true;
            return None;
        }
        b.hold >>= l;
        b.n -= l;
        Some(w >> 8)
    }

    /// Turns, windows and steps for this file's block sizes.
    fn tables(&mut self) {
        use core::f64::consts::PI;
        for z in 0..2 {
            let n = self.size[z];
            for k in 0..n / 4 {
                let a = 2.0 * PI * (k as f64 + 0.125) / n as f64;
                self.turn[z][k] = (-maths::cos(a) as f32, -maths::sin(a) as f32);
            }
            for k in 0..n / 2 {
                let x = maths::sin((k as f64 + 0.5) / n as f64 * PI);
                self.slope[z][k] = maths::sin(PI / 2.0 * x * x) as f32;
            }
        }
        // 140/256 of a decibel a step, the last one full.
        for (k, v) in self.steps.iter_mut().enumerate() {
            *v = maths::db((k as f64 - 255.0) * 140.0 / 256.0) as f32;
        }
    }

    /// Floor 1 of one channel: the heights, or None when it is silent.
    fn heights(&self, b: &mut Bits, f: &Floor, y: &mut [i32; 65]) -> bool {
        if !b.one() {
            return false;
        }
        let range = [256, 128, 86, 64][f.mult as usize - 1];
        let w = ilog(range - 1);
        (y[0], y[1]) = (b.take(w) as i32, b.take(w) as i32);
        let mut at = 2;
        for p in 0..f.parts {
            let c = f.class[p] as usize;
            let (dims, bits) = (f.dims[c] as usize, f.subs[c] as u32);
            let mut sub = 0;
            if bits > 0 {
                match self.entry(b, &self.books[f.master[c] as usize]) {
                    Some(v) => sub = v,
                    None => return false,
                }
            }
            for j in 0..dims {
                let k = f.books[c][(sub & ((1 << bits) - 1)) as usize];
                sub >>= bits;
                y[at + j] = if k >= 0 {
                    match self.entry(b, &self.books[k as usize]) {
                        Some(v) => v as i32,
                        None => return false,
                    }
                } else {
                    0
                };
            }
            at += dims;
        }
        !b.over
    }

    /// The curve of floor 1 over the spectrum of channel `ch`.
    fn curve(&mut self, f: &Floor, y: &mut [i32; 65], ch: usize, half: usize) {
        let range = [256, 128, 86, 64][f.mult as usize - 1];
        let mut on = [false; 65];
        (on[0], on[1]) = (true, true);
        for i in 2..f.n {
            let (lo, hi) = (f.near[i].0 as usize, f.near[i].1 as usize);
            let (x0, x1, x) = (f.x[lo] as i32, f.x[hi] as i32, f.x[i] as i32);
            let (dy, dx) = (y[hi] - y[lo], (x1 - x0).max(1));
            let off = dy.abs() * (x - x0) / dx;
            let guess = if dy < 0 { y[lo] - off } else { y[lo] + off };
            let v = y[i];
            let (up, down) = (range - guess, guess);
            if v == 0 {
                y[i] = guess;
                continue;
            }
            let room = 2 * up.min(down);
            y[i] = if v >= room {
                if up > down {
                    v - down + guess
                } else {
                    guess - v + up - 1
                }
            } else if v & 1 != 0 {
                guess - (v + 1) / 2
            } else {
                guess + v / 2
            };
            (on[lo], on[hi], on[i]) = (true, true, true);
        }
        let mult = f.mult as i32;
        let spec = &mut self.spec[ch][..half];
        let (mut x0, mut y0) = (0usize, y[f.order[0] as usize] * mult);
        for &i in &f.order[1..f.n] {
            let i = i as usize;
            if !on[i] {
                continue;
            }
            let (x1, y1) = (f.x[i] as usize, y[i] * mult);
            // The line from one point to the next, in whole numbers.
            let (dy, dx) = (y1 - y0, (x1 - x0).max(1) as i32);
            let base = dy / dx;
            let more = dy.abs() - base.abs() * dx;
            let (mut e, mut yy) = (0, y0);
            for (k, v) in spec[x0.min(half)..x1.min(half)].iter_mut().enumerate() {
                if k > 0 {
                    e += more;
                    yy += base;
                    if e >= dx {
                        e -= dx;
                        yy += if dy < 0 { -1 } else { 1 };
                    }
                }
                *v *= self.steps[yy.clamp(0, 255) as usize];
            }
            (x0, y0) = (x1, y1);
        }
        let end = self.steps[y0.clamp(0, 255) as usize];
        for v in spec[x0.min(half)..].iter_mut() {
            *v *= end;
        }
    }

    /// Adds book `k`'s vector for `e` into the spectrum, one value for each
    /// call of `put`.
    fn vector(&self, k: &Book, e: u32, mut put: impl FnMut(usize, f32)) {
        let (mut last, mut div) = (0.0f32, 1u32);
        for j in 0..k.dims {
            let at = if k.kind == 1 { e / div % k.nvalues } else { e * k.dims + j };
            let v = f32::from_bits(self.room[(k.values + at) as usize]) + last;
            if k.sum {
                last = v;
            }
            put(j as usize, v);
            if k.kind == 1 {
                div = div.saturating_mul(k.nvalues);
            }
        }
    }

    /// The residue of the channels in `who`.
    fn residue(&mut self, b: &mut Bits, r: &Residue, who: &[usize], quiet: [bool; 2], half: usize) {
        // Kind 2 is all channels as one, sample by sample in turn.
        let woven = r.kind == 2;
        let ways = if woven { 1 } else { who.len() };
        let limit = if woven { half * who.len() } else { half } as u32;
        let (begin, end) = (r.begin.min(limit), r.end.min(limit));
        if end <= begin || woven && who.iter().all(|&c| quiet[c]) {
            return;
        }
        let parts = (end - begin) / r.size;
        let cb = self.books[r.book as usize];
        let mut classes = [[0u8; 16]; 2];
        for pass in 0..8 {
            let mut p = 0;
            while p < parts {
                // The classes of the next few partitions come before the
                // first pass; they are kept for the others.
                let group = (cb.dims).min(16);
                if pass == 0 {
                    for w in 0..ways {
                        if !woven && quiet[who[w]] {
                            continue;
                        }
                        let Some(mut v) = self.entry(b, &cb) else { return };
                        for g in (0..cb.dims).rev() {
                            if g < 16 {
                                classes[w][g as usize] = (v % r.classes) as u8;
                            }
                            v /= r.classes;
                        }
                        for g in 0..group {
                            self.class_set(w, p + g, classes[w][g as usize]);
                        }
                    }
                }
                for g in 0..group {
                    if p + g >= parts {
                        break;
                    }
                    for w in 0..ways {
                        if !woven && quiet[who[w]] {
                            continue;
                        }
                        let k = r.books[self.class(w, p + g) as usize][pass];
                        if k < 0 {
                            continue;
                        }
                        let k = self.books[k as usize];
                        let from = (begin + (p + g) * r.size) as usize;
                        let size = r.size as usize;
                        let dims = k.dims.max(1) as usize;
                        let turns = size / dims;
                        for t in 0..turns {
                            let Some(e) = self.entry(b, &k) else { return };
                            // The spectrum is written while the book is read.
                            let mut got = [0.0f32; 32];
                            if dims <= 32 {
                                self.vector(&k, e, |j, v| got[j] = v);
                            }
                            for (j, v) in got[..dims.min(32)].iter().enumerate() {
                                let at = if r.kind == 0 { from + t + j * turns } else { from + t * dims + j };
                                if woven {
                                    let c = who[at % who.len()];
                                    self.spec[c][at / who.len()] += v;
                                } else {
                                    self.spec[who[w]][at] += v;
                                }
                            }
                        }
                    }
                }
                p += group;
            }
        }
    }

    /// The partitions' classes, a byte each, in the transform's work
    /// place (free while the residue is read): 4096 for each channel.
    fn class_set(&mut self, w: usize, p: u32, v: u8) {
        if let Some(t) = self.fft.get_mut(w * HALF / 4 + p as usize) {
            t.0 = f32::from_bits(v as u32);
        }
    }

    fn class(&self, w: usize, p: u32) -> u8 {
        self.fft.get(w * HALF / 4 + p as usize).map_or(0, |t| t.0.to_bits() as u8)
    }

    /// The inverse transform of channel `ch`: `half` values of `spec` give
    /// the middle of the block, `half` samples, into `spec`'s place; the
    /// first and last quarters are mirrored from them.
    /// Inspired by: the N/4-point FFT way (Duhamel, Mahieux, Petit, 1991).
    fn transform(&mut self, ch: usize, z: usize) {
        let n = self.size[z];
        let (n2, n4, n8) = (n / 2, n / 4, n / 8);
        let bits = n4.trailing_zeros();
        let turn = &self.turn[z];
        let x = &mut self.spec[ch];
        for k in 0..n4 {
            let (re, im) = (x[n2 - 1 - 2 * k], x[2 * k]);
            let (c, s) = turn[k];
            self.fft[(k as u32).reverse_bits() as usize >> (32 - bits)] = (re * c - im * s, re * s + im * c);
        }
        // Radix 2, each stage twice as wide.
        let mut width = 1;
        while width < n4 {
            let mut w = (1.0f32, 0.0f32);
            // cos and sin of one step of this stage, from exact values.
            let a = core::f64::consts::PI / width as f64;
            let (dc, ds) = (maths::cos(a) as f32, maths::sin(a) as f32);
            for j in 0..width {
                if j % 16 == 0 && j > 0 {
                    // Exact again, so the error does not grow.
                    let a = a * j as f64;
                    w = (maths::cos(a) as f32, maths::sin(a) as f32);
                }
                let mut i = j;
                while i < n4 {
                    let (p, q) = (self.fft[i], self.fft[i + width]);
                    let t = (q.0 * w.0 - q.1 * w.1, q.0 * w.1 + q.1 * w.0);
                    self.fft[i] = (p.0 + t.0, p.1 + t.1);
                    self.fft[i + width] = (p.0 - t.0, p.1 - t.1);
                    i += 2 * width;
                }
                w = (w.0 * dc - w.1 * ds, w.0 * ds + w.1 * dc);
            }
            width *= 2;
        }
        for k in 0..n8 {
            let (a, b) = (n8 - 1 - k, n8 + k);
            let (za, zb) = (self.fft[a], self.fft[b]);
            let ((ca, sa), (cb, sb)) = (turn[a], turn[b]);
            let (r0, i1) = (za.1 * sa - za.0 * ca, za.1 * ca + za.0 * sa);
            let (r1, i0) = (zb.1 * sb - zb.0 * cb, zb.1 * cb + zb.0 * sb);
            (x[2 * a], x[2 * a + 1]) = (-r0, -i0);
            (x[2 * b], x[2 * b + 1]) = (-r1, -i1);
        }
    }

    /// The next block into `pcm`; samples ready, None at the end.
    fn block(&mut self, s: &mut dyn Source) -> Option<(usize, Option<i64>)> {
        let p = self.pages.packet(s, &mut self.packet)?;
        // As in `setup`: read from the packet while the rest is written.
        // Safe: nothing below touches `packet`.
        let bytes: &[u8] = unsafe { core::slice::from_raw_parts(self.packet.as_ptr(), p.len) };
        let mut b = Bits::new(bytes);
        if b.one() {
            return Some((0, p.granule));
        }
        let mode = b.take(ilog(self.nmodes as u32 - 1)) as usize;
        if mode >= self.nmodes || b.over {
            return Some((0, p.granule));
        }
        let (big, map) = self.modes[mode];
        let z = big as usize;
        let half = self.size[z] / 2;
        if big {
            // Whether the neighbours are long; it follows from the sizes.
            b.take(2);
        }
        let m = self.maps[map as usize];
        let mut y = [[0i32; 65]; 2];
        let mut quiet = [true; 2];
        for ch in 0..self.channels {
            let f = self.floors[m.floor[m.mux[ch] as usize] as usize];
            quiet[ch] = !self.heights(&mut b, &f, &mut y[ch]);
            self.spec[ch][..half].fill(0.0);
        }
        let silent = quiet;
        // A pair is read whole when one of it is heard.
        for &(a, c) in &m.pairs[..m.steps] {
            if !quiet[a as usize] || !quiet[c as usize] {
                (quiet[a as usize], quiet[c as usize]) = (false, false);
            }
        }
        for sub in 0..16u8 {
            let mut who = [0usize; 2];
            let mut n = 0;
            for ch in 0..self.channels {
                if m.mux[ch] == sub {
                    who[n] = ch;
                    n += 1;
                }
            }
            if n > 0 {
                let r = self.residues[m.residue[sub as usize] as usize];
                self.residue(&mut b, &r, &who[..n], quiet, half);
            }
        }
        for &(a, c) in m.pairs[..m.steps].iter().rev() {
            for k in 0..half {
                let (mag, ang) = (self.spec[a as usize][k], self.spec[c as usize][k]);
                let (l, r) = match (mag > 0.0, ang > 0.0) {
                    (true, true) => (mag, mag - ang),
                    (true, false) => (mag + ang, mag),
                    (false, true) => (mag, mag + ang),
                    (false, false) => (mag - ang, mag),
                };
                (self.spec[a as usize][k], self.spec[c as usize][k]) = (l, r);
            }
        }
        for ch in 0..self.channels {
            if silent[ch] {
                self.spec[ch][..half].fill(0.0);
            } else {
                let f = self.floors[m.floor[m.mux[ch] as usize] as usize];
                self.curve(&f, &mut y[ch], ch, half);
                self.transform(ch, z);
            }
        }
        let n = if self.fresh { 0 } else { (self.before + self.size[z]) / 4 };
        self.overlap(z, half);
        self.fresh = false;
        self.before = self.size[z];
        Some((n, p.granule))
    }

    /// The last block's end and this one's start become sound; this one's
    /// end waits for the next.
    fn overlap(&mut self, z: usize, half: usize) {
        let (n0, n1) = (self.before, self.size[z]);
        // The slope between two blocks is that of the shorter.
        let slope = &self.slope[(n0.min(n1) == self.size[1]) as usize];
        let short = n0.min(n1) / 2;
        for ch in 0..self.channels {
            let x = &self.spec[ch];
            // Sample k of the block's first half, from the middle part.
            let q = half / 2;
            let start = |k: usize| if k < q { -x[q - 1 - k] } else { x[k - q] };
            if !self.fresh {
                let total = (n0 + n1) / 4;
                // The old block goes on flat, then falls; ours rises.
                let flat = n0 / 4 - short / 2;
                let lead = (n1 / 4).saturating_sub(short / 2);
                for k in 0..total {
                    let old = if k < n0 / 2 { self.tail[ch][k] } else { 0.0 };
                    let v = if k < flat {
                        old
                    } else if k < flat + short {
                        let j = k - flat;
                        old * slope[short - 1 - j] + start(lead + j) * slope[j]
                    } else {
                        start(lead + k - flat)
                    };
                    self.pcm[ch][k] = v;
                }
            }
            // The second half: the middle part's second half, then its
            // mirror.
            for k in 0..half {
                self.tail[ch][k] = if k < q { x[q + k] } else { x[half - 1 - (k - q)] };
            }
        }
    }

    pub fn frames(&mut self, s: &mut dyn Source, out: &mut [Frame]) -> usize {
        let mut n = 0;
        while n < out.len() && self.channels > 0 {
            if self.out.gone >= self.out.have {
                let Some((got, end)) = self.block(s) else { break };
                self.out.came(got, end, self.total);
                continue;
            }
            let one = |ch: usize| (self.pcm[ch][self.out.gone] as f64 * 2_147_483_648.0) as i32;
            let l = one(0);
            out[n] = [l, if self.channels > 1 { one(1) } else { l }];
            self.out.gone += 1;
            n += 1;
        }
        n
    }

    pub fn seek(&mut self, s: &mut dyn Source, want: u64) {
        let there = self.pages.seek(s, self.first, want.saturating_sub(1));
        self.fresh = true;
        self.out = Place { have: 0, gone: 0, at: if there { None } else { Some(0) }, from: want };
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::opus::Opus;
    use std::boxed::Box;
    use std::vec::Vec;

    #[test]
    fn transform_is_the_formula() {
        let mut v = Box::new(Vorbis::new());
        v.size = [64, 256];
        v.tables();
        for z in 0..2 {
            let n = v.size[z];
            let x: Vec<f32> = (0..n / 2).map(|k| ((k * 37 + 11) % 19) as f32 - 9.0).collect();
            v.spec[0][..n / 2].copy_from_slice(&x);
            v.transform(0, z);
            for i in 0..n / 2 {
                let t = (i + n / 4) as f64;
                let want: f64 = x
                    .iter()
                    .enumerate()
                    .map(|(k, &a)| {
                        let w = 2.0 * std::f64::consts::PI / n as f64;
                        a as f64 * (w * (t + 0.5 + n as f64 / 4.0) * (k as f64 + 0.5)).cos()
                    })
                    .sum();
                assert!((v.spec[0][i] as f64 - want).abs() < 1e-2, "{n} {i} {} {want}", v.spec[0][i]);
            }
        }
    }

    /// Ogg files made with ffmpeg next to what ffmpeg makes of them (WAV),
    /// when they are in /tmp/ov: (name, may be so far from it).
    fn near(got: &[Frame], want: &[Frame], name: &str) {
        let mut sum = 0f64;
        let mut top = 0f64;
        for (g, w) in got.iter().zip(want) {
            for c in 0..2 {
                let d = (g[c] as f64 - w[c] as f64) / 65536.0;
                sum += d * d;
                top = top.max(d.abs());
            }
        }
        let rms = (sum / got.len().max(1) as f64 / 2.0).sqrt();
        std::eprintln!("{name}: {} frames, rms {rms:.2}, most {top:.1}", got.len());
        // Opus here is the fixed-point decoder, ffmpeg's is the float one:
        // at low bit rates the two part by a few 16-bit steps, by design.
        let far = if name.contains(".opus") { 8.0 } else { 1.5 };
        assert!(rms < far, "{name}: rms {rms}, most {top}");
    }

    #[test]
    fn real_files_if_there() {
        let Ok(dir) = std::fs::read_dir("/tmp/ov") else { return };
        let (mut v, mut o) = (Box::new(Vorbis::new()), Box::new(Opus::new()));
        for e in dir.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "ogg" || x == "opus")) {
            let name = std::format!("{:?}", e.path());
            let b = std::fs::read(e.path()).unwrap();
            let w = std::fs::read(e.path().with_extension("wav")).unwrap();
            let fm = crate::parse(&w[..4096.min(w.len())], w.len()).unwrap();
            let mut want = std::vec![[0; 2]; fm.data_len / fm.frame_bytes()];
            crate::full::wav(&fm, &w[fm.data..fm.data + fm.data_len], &mut want);
            let mut s = &b[..];
            let is_vorbis = name.contains(".ogg");
            let i = if is_vorbis { v.open(&mut s, b.len() as u64) } else { o.open(&mut s, b.len() as u64) }.unwrap();
            assert_eq!(i.rate, fm.rate, "{name}");
            let quick = crate::ogg::look(&mut Pages::new(), &mut s, b.len() as u64).unwrap();
            assert_eq!(quick, (!is_vorbis, i), "{name}");
            let mut frames = |s: &mut dyn Source, out: &mut [Frame]| {
                if is_vorbis {
                    v.frames(s, out)
                } else {
                    o.frames(s, out)
                }
            };
            let mut got = std::vec![[0; 2]; want.len() + 9000];
            let n = frames(&mut s, &mut got);
            assert_eq!(n, want.len(), "{name}");
            assert_eq!(n as u64, i.total, "{name}");
            near(&got[..n], &want, &name);
            for at in [0, 777, n / 3, n * 9 / 10] {
                if is_vorbis {
                    v.seek(&mut s, at as u64);
                } else {
                    o.seek(&mut s, at as u64);
                }
                let mut part = std::vec![[0; 2]; 3000.min(n - at)];
                let k = if is_vorbis { v.frames(&mut s, &mut part) } else { o.frames(&mut s, &mut part) };
                assert_eq!(k, part.len(), "{name} at {at}");
                near(&part, &want[at..at + k], &std::format!("{name} at {at}"));
            }
        }
    }
}
