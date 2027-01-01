//! Where the room *Edit* takes its sound from (step 1749): one or more
//! files, one after another. A WAV is read from the disk as it is needed;
//! the packed kinds (MP3, FLAC, OGG, Opus) are unpacked into memory, a bit
//! at a time, while the window has nothing else to do. So a two-hour tape
//! opens at once.

use crate::deck::{self, Kind, Tape};
use crate::gramwin::{format_of, handle_of, mp3_of};
use crate::production::Big;
use neo_rt::lang::Txt;
use neo_rt::Handle;
use neo_wave::full::{self, Frame};

/// Frames in one step of the picture of the wave, and steps in a large one.
pub const STEP: u64 = 256;
pub const MANY: u64 = 64;
const BLOCK: usize = 64 << 20;
/// At most 1.5 GB unpacked: two and a half hours of a disc's sound.
const BLOCKS: usize = 24;
/// Files at most, the joined ones too: a long take of the Catcher is a row
/// of files.
pub const PARTS: usize = 24;

/// The lowest and highest of both sides.
pub type Peak = (i16, i16);

pub struct Part {
    pub path: Txt,
    kind: Kind,
    file: Handle,
    format: Option<neo_wave::Format>,
    /// Unpacked sound: 4 bytes a frame, or 8 when the file has more than
    /// 16 bits.
    mem: [Option<Big>; BLOCKS],
    wide: bool,
    pub rate: u32,
    pub bits: u32,
    pub mono: bool,
    /// Its own frames, and how many are unpacked and looked at.
    pub own: u64,
    pub done: u64,
    /// Its place and length at the sound's own rate.
    from: u64,
    pub len: u64,
    peaks: Option<Big>,
    /// The decoder is at `done` and it is ours (`gramwin::turns`).
    tape: Option<Tape>,
    off: usize,
    end: usize,
    at: u64,
    turn: u32,
}

impl Drop for Part {
    fn drop(&mut self) {
        let _ = neo_rt::close(self.file);
    }
}

fn at16(b: &[u8], k: usize) -> i16 {
    i16::from_le_bytes([b[2 * k], b[2 * k + 1]])
}

/// Room for what is read, and for what is turned into another rate.
static mut RAW: [u8; 32768] = [0; 32768];
static mut TMP: [Frame; 4096] = [[0; 2]; 4096];
static mut NEXT: [Frame; 2048] = [[0; 2]; 2048];

impl Part {
    pub fn open(path: &str) -> Option<Part> {
        let mut kind = deck::kind_of(path)?;
        let mut p = Txt::new();
        p.push(path);
        let mut part = Part {
            path: p,
            kind,
            file: handle_of(path)?,
            format: None,
            mem: [const { None }; BLOCKS],
            wide: false,
            rate: 0,
            bits: 16,
            mono: false,
            own: 0,
            done: 0,
            from: 0,
            len: 0,
            peaks: None,
            tape: None,
            off: 0,
            end: 0,
            at: u64::MAX,
            turn: 0,
        };
        match kind {
            Kind::Wav => {
                let (fm, h) = format_of(path)?;
                let _ = neo_rt::close(h);
                let size = neo_rt::file_size(part.file).unwrap_or(0) as usize;
                let n = fm.data_len.min(size.saturating_sub(fm.data)) / fm.frame_bytes().max(1);
                (part.rate, part.bits, part.own) = (fm.rate, fm.bits as u32, n as u64);
                part.mono = fm.channels == 1;
                part.format = Some(fm);
            }
            Kind::Mp3 => {
                let (m, h) = mp3_of(path)?;
                let _ = neo_rt::close(h);
                (part.rate, part.own) = (m.rate, (m.ms + 60) * m.rate as u64 / 1000);
                part.mono = m.channels == 1;
                (part.off, part.end) = (m.start, m.start + m.len);
            }
            _ => {
                let mut i = Default::default();
                if let Some((k, info)) = deck::look(kind, part.file, |_, _| {}) {
                    (kind, i) = (k, info);
                }
                part.kind = kind;
                (part.rate, part.bits, part.own) = (i.rate, i.bits.max(16), i.total);
                part.mono = i.channels == 1;
                part.wide = i.bits > 16;
            }
        }
        if part.rate == 0 || part.own == 0 {
            return None;
        }
        let steps = (part.own / STEP + 2) as usize;
        part.peaks = Some(Big::new(4 * (steps + steps / MANY as usize + 2))?);
        (part.from, part.len) = (0, part.own);
        Some(part)
    }

    pub fn name(&self) -> &str {
        self.path.as_str().rsplit(['/', ':']).next().unwrap_or("")
    }

    fn size(&self) -> usize {
        if self.wide {
            8
        } else {
            4
        }
    }

    /// Frames of the file itself, from `at`.
    fn raw(&self, at: u64, out: &mut [Frame]) -> usize {
        let want = (self.own.saturating_sub(at)).min(out.len() as u64) as usize;
        let mut n = 0;
        if let Some(fm) = &self.format {
            // Safe: one window at a time.
            let raw = unsafe { &mut *core::ptr::addr_of_mut!(RAW) };
            let fb = fm.frame_bytes().max(1);
            while n < want {
                let b = ((want - n) * fb).min(raw.len() / fb * fb);
                let off = fm.data as u64 + (at + n as u64) * fb as u64;
                let got = neo_rt::read(self.file, &mut raw[..b], off).unwrap_or(0);
                let (_, k) = full::wav(fm, &raw[..got - got % fb], &mut out[n..want]);
                if k == 0 {
                    break;
                }
                n += k;
            }
            return n;
        }
        let want = want.min(self.done.saturating_sub(at) as usize);
        let size = self.size();
        while n < want {
            let b = (at as usize + n) * size;
            let Some(m) = self.mem[(b / BLOCK).min(BLOCKS - 1)].as_ref() else { break };
            let from = b % BLOCK;
            let k = (want - n).min((BLOCK - from) / size);
            let b = &m.0[from..from + k * size];
            for (o, b) in out[n..n + k].iter_mut().zip(b.chunks_exact(size)) {
                *o = if size == 4 {
                    [(at16(b, 0) as i32) << 16, (at16(b, 1) as i32) << 16]
                } else {
                    [i32::from_le_bytes([b[0], b[1], b[2], b[3]]), i32::from_le_bytes([b[4], b[5], b[6], b[7]])]
                };
            }
            n += k;
        }
        n
    }

    /// Frames at `rate`, from its `at`.
    pub fn read(&self, rate: u32, at: u64, out: &mut [Frame]) -> usize {
        if rate == self.rate {
            return self.raw(at, out);
        }
        // Safe: one window at a time; `raw` uses another room.
        let tmp = unsafe { &mut *core::ptr::addr_of_mut!(TMP) };
        let (mine, want) = (self.rate as u64, rate as u64);
        let mut n = 0;
        while n < out.len() {
            let first = (at + n as u64) * mine / want;
            let k = ((tmp.len() as u64 - 2) * want / mine).min((out.len() - n) as u64).max(1);
            let need = (((at + n as u64 + k) * mine / want + 2 - first) as usize).min(tmp.len());
            let got = self.raw(first, &mut tmp[..need]);
            if got == 0 {
                break;
            }
            for j in 0..k {
                let t = (at + n as u64 + j) * mine;
                let i = (t / want - first) as usize;
                if i >= got {
                    return n + j as usize;
                }
                let part = (t % want) as i64;
                let (a, b) = (tmp[i], tmp[(i + 1).min(got - 1)]);
                out[n + j as usize] =
                    [0, 1].map(|s| (a[s] as i64 + (b[s] as i64 - a[s] as i64) * part / want as i64) as i32);
            }
            n += k as usize;
        }
        n
    }

    /// Looks at `f`, which starts at `done`.
    fn look(&mut self, f: &[Frame]) {
        let steps = (self.own / STEP + 2) as usize;
        let Some(p) = self.peaks.as_mut() else { return };
        for (k, v) in f.iter().enumerate() {
            let at = ((self.done + k as u64) / STEP) as usize;
            let (lo, hi) = ((v[0].min(v[1]) >> 16) as i16, (v[0].max(v[1]) >> 16) as i16);
            for at in [at, steps + at / MANY as usize] {
                let b = &mut p.0[4 * at..4 * at + 4];
                let (l, h) = (at16(b, 0).min(lo), at16(b, 1).max(hi));
                b[..2].copy_from_slice(&l.to_le_bytes());
                b[2..].copy_from_slice(&h.to_le_bytes());
            }
        }
        self.done += f.len() as u64;
    }

    pub fn ready(&self) -> bool {
        self.done >= self.own
    }

    /// One more piece is unpacked and looked at; false when all is done.
    pub fn work(&mut self) -> bool {
        if self.ready() {
            return false;
        }
        // Safe: one window at a time.
        let next = unsafe { &mut *core::ptr::addr_of_mut!(NEXT) };
        if self.format.is_some() {
            let n = self.raw(self.done, next);
            if n == 0 {
                // The file is shorter than it says.
                self.done = self.own;
                return false;
            }
            self.look(&next[..n]);
            return true;
        }
        if self.at != self.done || self.turn != crate::gramwin::turns() {
            // Something else played meanwhile: from the start again, and
            // what is there already is passed by.
            self.at = 0;
            self.tape = None;
            if self.kind == Kind::Mp3 {
                let Some((m, h)) = mp3_of(self.path.as_str()) else {
                    self.done = self.own;
                    return false;
                };
                let _ = neo_rt::close(h);
                self.off = m.start;
                crate::gramwin::mp3_stream().reset();
            }
            self.turn = crate::gramwin::take_turn();
        }
        let n = if self.kind == Kind::Mp3 { self.mp3(next) } else { self.packed(next) };
        if n == 0 {
            self.done = self.own;
            return false;
        }
        let skip = (self.done - self.at).min(n as u64) as usize;
        self.at += n as u64;
        let n = n.min(skip + (self.own - self.done) as usize);
        if n > skip && !self.keep(&next[skip..n]) {
            // No memory for more: the sound ends here.
            self.done = self.own;
            return false;
        }
        !self.ready()
    }

    fn packed(&mut self, out: &mut [Frame]) -> usize {
        if self.tape.is_none() {
            self.tape = Tape::open(self.kind, self.file, 0, 0);
        }
        self.tape.as_mut().map_or(0, |t| t.frames(self.file, out))
    }

    fn mp3(&mut self, out: &mut [Frame]) -> usize {
        // Safe: one window at a time.
        let raw = unsafe { &mut *core::ptr::addr_of_mut!(RAW) };
        let st = crate::gramwin::mp3_stream();
        while self.off < self.end {
            let want = (self.end - self.off).min(16384);
            let got = neo_rt::read(self.file, &mut raw[..want], self.off as u64).unwrap_or(0);
            if got == 0 {
                break;
            }
            let (used, n) = st.frames(&raw[..got], out, self.off + got >= self.end);
            self.off += if used == 0 && n == 0 { got } else { used };
            if n > 0 {
                return n;
            }
        }
        0
    }

    fn keep(&mut self, f: &[Frame]) -> bool {
        let size = self.size();
        for (k, v) in f.iter().enumerate() {
            let b = (self.done as usize + k) * size;
            if b / BLOCK >= BLOCKS {
                return false;
            }
            let m = &mut self.mem[b / BLOCK];
            if m.is_none() {
                *m = Big::new(BLOCK);
            }
            let Some(m) = m.as_mut() else { return false };
            let o = &mut m.0[b % BLOCK..b % BLOCK + size];
            if size == 4 {
                o[..2].copy_from_slice(&((v[0] >> 16) as i16).to_le_bytes());
                o[2..].copy_from_slice(&((v[1] >> 16) as i16).to_le_bytes());
            } else {
                o[..4].copy_from_slice(&v[0].to_le_bytes());
                o[4..].copy_from_slice(&v[1].to_le_bytes());
            }
        }
        self.look(f);
        true
    }

    /// The lowest and highest from `a` to `b` (its own frames); None where
    /// nobody has looked yet.
    fn peak(&self, a: u64, b: u64) -> Option<Peak> {
        let p = &self.peaks.as_ref()?.0;
        let steps = self.own / STEP + 2;
        if a >= self.done {
            return None;
        }
        let (mut k, end) = (a / STEP, (b.min(self.done).max(a + 1) - 1) / STEP);
        let mut r = (0i16, 0i16);
        while k <= end {
            let (at, by) = if k % MANY == 0 && k + MANY <= end { (steps + k / MANY, MANY) } else { (k, 1) };
            let b = &p[4 * at as usize..4 * at as usize + 4];
            r = (r.0.min(at16(b, 0)), r.1.max(at16(b, 1)));
            k += by;
        }
        Some(r)
    }
}

/// The files of a sound, one after another, at one rate. They stand in a
/// block of their own: a row of 24 is too large for the program's stack.
pub struct Src {
    room: Option<Big>,
    n: usize,
    pub rate: u32,
}

impl Drop for Src {
    fn drop(&mut self) {
        self.clear();
    }
}

impl Src {
    pub const fn new() -> Src {
        Src { room: None, n: 0, rate: 0 }
    }
    pub fn clear(&mut self) {
        let (p, n) = (self.at(), core::mem::take(&mut self.n));
        // Safe: the first `n` were written by `add`, each is dropped once.
        (0..n).for_each(|k| unsafe { p.add(k).drop_in_place() });
        (self.room, self.rate) = (None, 0);
    }
    fn at(&self) -> *mut Part {
        self.room.as_ref().map_or(core::ptr::null_mut(), |b| b.0.as_ptr() as *mut Part)
    }
    fn all(&self) -> &[Part] {
        match self.n {
            0 => &[],
            // Safe: a block begins at a page, and `n` parts are in it.
            n => unsafe { core::slice::from_raw_parts(self.at(), n) },
        }
    }
    pub fn first(&mut self) -> Option<&mut Part> {
        let p = self.at();
        // Safe: as in `all`.
        (self.n > 0).then(|| unsafe { &mut *p })
    }
    pub fn iter(&self) -> impl Iterator<Item = &Part> {
        self.all().iter()
    }
    pub fn len(&self) -> u64 {
        self.iter().map(|p| p.len).sum()
    }
    /// Adds a file at the end: where it starts and how long it is.
    pub fn add(&mut self, mut p: Part) -> Option<(u64, u64)> {
        if self.n == PARTS {
            return None;
        }
        if self.room.is_none() {
            self.room = Some(Big::new(PARTS * core::mem::size_of::<Part>())?);
        }
        if self.n == 0 {
            self.rate = p.rate;
        }
        p.from = self.len();
        p.len = p.own * self.rate as u64 / p.rate as u64;
        let at = (p.from, p.len);
        // Safe: there is room for `PARTS`, and this place is empty.
        unsafe { self.at().add(self.n).write(p) };
        self.n += 1;
        Some(at)
    }
    pub fn read(&self, at: u64, out: &mut [Frame]) -> usize {
        let mut n = 0;
        for p in self.iter() {
            let t = at + n as u64;
            if n < out.len() && t >= p.from && t < p.from + p.len {
                let k = ((p.from + p.len - t).min((out.len() - n) as u64)) as usize;
                let got = p.read(self.rate, t - p.from, &mut out[n..n + k]);
                out[n + got..n + k].fill([0; 2]);
                n += k;
            }
        }
        n
    }
    pub fn peak(&self, a: u64, b: u64) -> Option<Peak> {
        let mut r: Option<Peak> = None;
        for p in self.iter().filter(|p| a < p.from + p.len && b > p.from) {
            let own =
                |t: u64| t.clamp(p.from, p.from + p.len).saturating_sub(p.from) * p.rate as u64 / self.rate as u64;
            let q = p.peak(own(a), own(b))?;
            r = Some(r.map_or(q, |r| (r.0.min(q.0), r.1.max(q.1))));
        }
        r
    }
    /// One more piece of work; false when everything is ready.
    pub fn work(&mut self) -> bool {
        let p = self.at();
        // Safe: as in `all`, and nobody else looks now.
        (0..self.n).any(|k| unsafe { &mut *p.add(k) }.work())
    }
    /// How much is ready, of 100.
    pub fn ready(&self) -> u32 {
        let (d, n) = self.iter().fold((0, 0), |s, p| (s.0 + p.done, s.1 + p.own));
        (d * 100 / n.max(1)) as u32
    }
    /// What a saved file should be: bits a sample, and one side or two.
    pub fn kind(&self) -> (u32, bool) {
        let bits = self.iter().map(|p| p.bits).max().unwrap_or(16);
        (if bits > 16 { 24 } else { 16 }, self.iter().all(|p| p.mono))
    }
}
