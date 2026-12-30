//! Markers and regions of Wave (step 867, the *Markers and regions* row of
//! docs/MUSIC.md M10): a marker is a named place in the sound, a region a
//! named stretch. They are kept in the WAV file the way other editors keep
//! them: a `cue ` chunk with the places and a `LIST`/`adtl` chunk with a
//! `labl` (the name) for each and an `ltxt` (the length) for regions, so
//! Audacity, Sound Forge, WaveLab and Reaper read them too.
//!
//! Inspired by: the Sound Forge regions list (Sonic Foundry, Windows,
//! 1990s), WaveLab markers (Steinberg, Windows, 1995), the cue chunk of
//! the RIFF WAVE format (Microsoft and IBM, 1991).

/// At most this many markers and regions in one sound.
pub const MAX_MARKS: usize = 16;
/// Names are cut to this many bytes.
pub const NAME_LEN: usize = 16;

#[derive(Clone, Copy)]
pub struct Mark {
    /// The place, in samples of the working form.
    pub at: u32,
    /// 0 for a marker, the length in samples for a region.
    pub len: u32,
    name: [u8; NAME_LEN],
    name_len: u8,
}

impl Mark {
    pub const EMPTY: Mark = Mark { at: 0, len: 0, name: [0; NAME_LEN], name_len: 0 };

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("?")
    }

    pub fn is_region(&self) -> bool {
        self.len > 0
    }

    pub fn end(&self) -> u32 {
        self.at + self.len
    }
}

/// Why a marker is not added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkProblem {
    Full,
    BadName,
    Outside,
}

impl MarkProblem {
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            MarkProblem::Full => ("najviše 16 markera i regiona", "16 markers and regions at most"),
            MarkProblem::BadName => (
                "ime: slova, brojevi, - i _, bez razmaka, do 16 znakova",
                "a name: letters, digits, - and _, no spaces, up to 16 characters",
            ),
            MarkProblem::Outside => ("mesto je van zvuka", "the place is outside the sound"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Marks {
    list: [Mark; MAX_MARKS],
    n: usize,
}

impl Default for Marks {
    fn default() -> Self {
        Self::new()
    }
}

fn good_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_LEN
        && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        && !name.as_bytes()[0].is_ascii_digit()
}

impl Marks {
    pub const fn new() -> Marks {
        Marks { list: [Mark::EMPTY; MAX_MARKS], n: 0 }
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    pub fn clear(&mut self) {
        self.n = 0;
    }

    /// Markers and regions in the order of their places.
    pub fn iter(&self) -> impl Iterator<Item = &Mark> {
        self.list[..self.n].iter()
    }

    pub fn find(&self, name: &str) -> Option<&Mark> {
        self.list[..self.n].iter().find(|m| m.name().eq_ignore_ascii_case(name))
    }

    /// Adds (or moves, when the name is already there) a marker
    /// (`len` 0) or a region inside a sound of `total` samples.
    pub fn add(&mut self, name: &str, at: u32, len: u32, total: u32) -> Result<(), MarkProblem> {
        if !good_name(name) {
            return Err(MarkProblem::BadName);
        }
        if at > total || at + len > total {
            return Err(MarkProblem::Outside);
        }
        self.remove(name);
        if self.n == MAX_MARKS {
            return Err(MarkProblem::Full);
        }
        let mut m = Mark { at, len, name: [0; NAME_LEN], name_len: name.len() as u8 };
        m.name[..name.len()].copy_from_slice(name.as_bytes());
        // Kept sorted by place, so lists and files read in order.
        let k = self.list[..self.n].iter().position(|o| o.at > at).unwrap_or(self.n);
        self.list.copy_within(k..self.n, k + 1);
        self.list[k] = m;
        self.n += 1;
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> bool {
        match self.list[..self.n].iter().position(|m| m.name().eq_ignore_ascii_case(name)) {
            Some(k) => {
                self.list.copy_within(k + 1..self.n, k);
                self.n -= 1;
                true
            }
            None => false,
        }
    }

    fn retain(&mut self, mut keep: impl FnMut(&mut Mark) -> bool) {
        let mut w = 0;
        for r in 0..self.n {
            let mut m = self.list[r];
            if keep(&mut m) {
                self.list[w] = m;
                w += 1;
            }
        }
        self.n = w;
    }

    /// After `a..b` was cut out: places after it move back, markers in it
    /// go, regions that held it get shorter.
    pub fn cut(&mut self, a: u32, b: u32) {
        let gone = b - a;
        self.retain(|m| {
            let (s, e) = (m.at, m.end());
            if m.len == 0 {
                if s >= a && s < b {
                    return false;
                }
                if s >= b {
                    m.at -= gone;
                }
                return true;
            }
            let ns = if s >= b { s - gone } else { s.min(a) };
            let ne = if e >= b {
                e - gone
            } else if e > a {
                a
            } else {
                e
            };
            m.at = ns;
            m.len = ne.saturating_sub(ns);
            m.len > 0
        });
    }

    /// After only `a..b` was kept.
    pub fn keep(&mut self, a: u32, b: u32) {
        self.retain(|m| {
            let s = m.at.max(a);
            let e = m.end().min(b);
            if m.len == 0 {
                if m.at < a || m.at > b {
                    return false;
                }
                m.at -= a;
                return true;
            }
            if e <= s {
                return false;
            }
            m.at = s - a;
            m.len = e - s;
            true
        });
    }

    /// After the sound of `total` samples was turned around.
    pub fn reverse(&mut self, total: u32) {
        for m in self.list[..self.n].iter_mut() {
            m.at = total.saturating_sub(m.end());
        }
        self.list[..self.n].reverse();
    }

    /// The `cue ` and `LIST`/`adtl` chunks for these marks, written into
    /// `out`; returns how many bytes (0 when there are no marks).
    pub fn chunks(&self, out: &mut [u8]) -> usize {
        if self.n == 0 || out.len() < self.chunks_len() {
            return 0;
        }
        let mut at = 0;
        let put = |out: &mut [u8], at: &mut usize, b: &[u8]| {
            out[*at..*at + b.len()].copy_from_slice(b);
            *at += b.len();
        };
        put(out, &mut at, b"cue ");
        put(out, &mut at, &(4 + 24 * self.n as u32).to_le_bytes());
        put(out, &mut at, &(self.n as u32).to_le_bytes());
        for (k, m) in self.iter().enumerate() {
            put(out, &mut at, &(k as u32 + 1).to_le_bytes());
            put(out, &mut at, &m.at.to_le_bytes());
            put(out, &mut at, b"data");
            put(out, &mut at, &0u32.to_le_bytes());
            put(out, &mut at, &0u32.to_le_bytes());
            put(out, &mut at, &m.at.to_le_bytes());
        }
        let list_start = at;
        put(out, &mut at, b"LIST");
        put(out, &mut at, &0u32.to_le_bytes());
        put(out, &mut at, b"adtl");
        for (k, m) in self.iter().enumerate() {
            let text = m.name().as_bytes();
            let size = 4 + text.len() as u32 + 1;
            put(out, &mut at, b"labl");
            put(out, &mut at, &size.to_le_bytes());
            put(out, &mut at, &(k as u32 + 1).to_le_bytes());
            put(out, &mut at, text);
            put(out, &mut at, &[0]);
            if size & 1 == 1 {
                put(out, &mut at, &[0]);
            }
            if m.is_region() {
                put(out, &mut at, b"ltxt");
                put(out, &mut at, &20u32.to_le_bytes());
                put(out, &mut at, &(k as u32 + 1).to_le_bytes());
                put(out, &mut at, &m.len.to_le_bytes());
                put(out, &mut at, b"rgn ");
                put(out, &mut at, &[0u8; 8]);
            }
        }
        let list_len = (at - list_start - 8) as u32;
        out[list_start + 4..list_start + 8].copy_from_slice(&list_len.to_le_bytes());
        at
    }

    /// How many bytes [`Marks::chunks`] writes.
    pub fn chunks_len(&self) -> usize {
        if self.n == 0 {
            return 0;
        }
        let mut n = 12 + 24 * self.n + 12;
        for m in self.iter() {
            let size = 4 + m.name().len() + 1;
            n += 8 + size + (size & 1);
            if m.is_region() {
                n += 28;
            }
        }
        n
    }

    /// Reads `cue ` and `LIST`/`adtl` chunks from the bytes of a WAV
    /// after its data. `scale` turns the file's sample places into the
    /// working form's (its rate against 24 kHz, as `num / den`).
    pub fn read(&mut self, bytes: &[u8], num: u32, den: u32, total: u32) {
        self.clear();
        let le32 = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let conv = |v: u32| ((v as u64 * num as u64) / den.max(1) as u64) as u32;
        let mut ids = [(0u32, 0u32, 0u32); MAX_MARKS];
        let mut nid = 0;
        let mut names = [(0u32, 0usize, 0usize); MAX_MARKS];
        let mut nname = 0;
        let mut lens = [(0u32, 0u32); MAX_MARKS];
        let mut nlen = 0;
        let mut at = 0;
        while at + 8 <= bytes.len() {
            let id = &bytes[at..at + 4];
            let size = le32(at + 4) as usize;
            let body = at + 8;
            let end = (body + size).min(bytes.len());
            if id == b"cue " && body + 4 <= end {
                let count = le32(body) as usize;
                for k in 0..count.min(MAX_MARKS) {
                    let p = body + 4 + 24 * k;
                    if p + 24 > end {
                        break;
                    }
                    ids[nid] = (le32(p), le32(p + 20), 0);
                    nid += 1;
                }
            } else if id == b"LIST" && body + 4 <= end && &bytes[body..body + 4] == b"adtl" {
                let mut s = body + 4;
                while s + 8 <= end {
                    let sid = &bytes[s..s + 4];
                    let ssize = le32(s + 4) as usize;
                    let sb = s + 8;
                    if sb + ssize > end {
                        break;
                    }
                    if sid == b"labl" && ssize >= 4 && nname < MAX_MARKS {
                        let text = &bytes[sb + 4..sb + ssize];
                        let text_len = text.iter().position(|&c| c == 0).unwrap_or(text.len());
                        names[nname] = (le32(sb), sb + 4, text_len);
                        nname += 1;
                    } else if sid == b"ltxt" && ssize >= 8 && nlen < MAX_MARKS {
                        lens[nlen] = (le32(sb), le32(sb + 4));
                        nlen += 1;
                    }
                    s = sb + ssize + (ssize & 1);
                }
            }
            at = body + size + (size & 1);
        }
        for &(cid, place, _) in &ids[..nid] {
            let mut buf = [0u8; 24];
            let name = match names[..nname].iter().find(|n| n.0 == cid) {
                Some(&(_, p, l)) => {
                    let mut t = &bytes[p..p + l];
                    while core::str::from_utf8(t).is_err() && !t.is_empty() {
                        t = &t[..t.len() - 1];
                    }
                    let t = core::str::from_utf8(t).unwrap_or("");
                    // Spaces become `_`, so a name read from another
                    // editor can be typed.
                    let mut k = 0;
                    for c in t.chars().take(NAME_LEN) {
                        let c = if c == ' ' { '_' } else { c };
                        let mut tmp = [0u8; 4];
                        let s = c.encode_utf8(&mut tmp);
                        if k + s.len() > NAME_LEN {
                            break;
                        }
                        buf[k..k + s.len()].copy_from_slice(s.as_bytes());
                        k += s.len();
                    }
                    k
                }
                None => 0,
            };
            let mut auto = [0u8; 8];
            let name = if name > 0 && good_name(core::str::from_utf8(&buf[..name]).unwrap_or("")) {
                core::str::from_utf8(&buf[..name]).unwrap_or("")
            } else {
                // A nameless marker gets m1, m2, ...
                let n = self.n + 1;
                auto[0] = b'm';
                let mut k = 1;
                if n >= 10 {
                    auto[k] = b'0' + (n / 10) as u8;
                    k += 1;
                }
                auto[k] = b'0' + (n % 10) as u8;
                core::str::from_utf8(&auto[..k + 1]).unwrap_or("m")
            };
            let len = lens[..nlen].iter().find(|l| l.0 == cid).map(|l| conv(l.1)).unwrap_or(0);
            let p = conv(place).min(total);
            let _ = self.add(name, p, len.min(total - p), total);
        }
    }
}

/// A WAV header for `samples` of the working form with `extra` bytes of
/// chunks (markers) after the data.
pub fn header_with(samples: usize, extra: usize) -> [u8; 44] {
    let mut h = crate::header(samples);
    let data = (samples * 2) as u32;
    let pad = data & 1;
    h[4..8].copy_from_slice(&(36 + data + pad + extra as u32).to_le_bytes());
    h
}
