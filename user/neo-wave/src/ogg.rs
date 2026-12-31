//! Step 1531: Ogg, the box Vorbis and Opus come in (RFC 3533): pages of
//! packets, each page saying where in the music it ends.

use crate::input::{Feed, Source};

/// The longest packet that is kept (Vorbis's setup is the longest).
pub const PACKET: usize = 32 * 1024;

pub struct Pages {
    pub feed: Feed,
    pub len: u64,
    serial: u32,
    lace: [u8; 255],
    nlace: usize,
    next: usize,
    /// Where the page's music ends (-1: no packet ends in it).
    granule: i64,
}

/// A page's header.
#[derive(Clone, Copy)]
struct Page {
    serial: u32,
    granule: i64,
    continued: bool,
    /// Where it starts.
    from: u64,
}

/// A packet: its bytes (at most `PACKET` are kept) and, when it is the
/// last one ending in its page, where the music then is.
pub struct Packet {
    pub len: usize,
    pub granule: Option<i64>,
}

impl Default for Pages {
    fn default() -> Self {
        Pages::new()
    }
}

/// What an Ogg file holds: true for Opus, false for Vorbis, with its
/// rate, channels and length; quick, for a list of files.
pub fn look(p: &mut Pages, s: &mut dyn Source, len: u64) -> Option<(bool, crate::input::Info)> {
    if !p.open(s, len) {
        return None;
    }
    // Past the page's head and its lacing: the first packet.
    let mut h = [0u8; 27];
    if !p.feed.fill(s, &mut h) {
        return None;
    }
    let to = p.feed.place() + h[26] as u64;
    p.feed.go(to);
    if !p.feed.fill(s, &mut h[..19]) {
        return None;
    }
    let opus = &h[..8] == b"OpusHead";
    let (channels, rate, skip) = if opus {
        (h[9], 48_000, u16::from_le_bytes([h[10], h[11]]) as u64)
    } else if &h[..7] == b"\x01vorbis" {
        (h[11], u32::from_le_bytes([h[12], h[13], h[14], h[15]]), 0)
    } else {
        return None;
    };
    let total = p.end(s).saturating_sub(skip);
    Some((opus, crate::input::Info { rate, channels: channels as u32, bits: 16, total }))
}

impl Pages {
    pub const fn new() -> Pages {
        Pages { feed: Feed::new(), len: 0, serial: 0, lace: [0; 255], nlace: 0, next: 0, granule: -1 }
    }

    /// Another file of `len` bytes: its first page chooses the stream.
    pub fn open(&mut self, s: &mut dyn Source, len: u64) -> bool {
        self.feed.forget();
        self.len = len;
        (self.nlace, self.next) = (0, 0);
        let Some(p) = self.page(s, 4096.min(len)) else { return false };
        self.serial = p.serial;
        self.feed.go(p.from);
        (self.nlace, self.next) = (0, 0);
        true
    }

    /// The next page of any stream that starts before byte `before`; the
    /// feed then stands at its first packet.
    fn page(&mut self, s: &mut dyn Source, before: u64) -> Option<Page> {
        loop {
            let from = self.feed.place();
            if from >= before {
                return None;
            }
            if self.feed.byte(s)? != b'O' {
                continue;
            }
            let mut h = [0u8; 26];
            if self.feed.fill(s, &mut h[..4]) && &h[..4] == b"ggS\0" && self.feed.fill(s, &mut h[4..]) {
                let v = |k: usize| u32::from_le_bytes([h[k], h[k + 1], h[k + 2], h[k + 3]]);
                self.nlace = h[25] as usize;
                self.next = 0;
                self.granule = v(5) as i64 | (v(9) as i64) << 32;
                let n = self.nlace;
                if self.feed.fill(s, &mut self.lace[..n]) {
                    return Some(Page { serial: v(13), granule: self.granule, continued: h[4] & 1 != 0, from });
                }
            }
            self.feed.go(from + 1);
        }
    }

    fn body(&self) -> u64 {
        self.lace[self.next..self.nlace].iter().map(|&b| b as u64).sum()
    }

    /// The next page of our stream; a packet begun on a page that was not
    /// read is stepped over when `fresh`.
    fn ours(&mut self, s: &mut dyn Source, fresh: bool) -> Option<Page> {
        loop {
            let p = self.page(s, self.len)?;
            if p.serial != self.serial {
                let to = self.feed.place() + self.body();
                self.feed.go(to);
                (self.nlace, self.next) = (0, 0);
                continue;
            }
            if fresh && p.continued {
                while self.next < self.nlace {
                    let l = self.lace[self.next];
                    self.feed.go(self.feed.place() + l as u64);
                    self.next += 1;
                    if l < 255 {
                        break;
                    }
                }
            }
            return Some(p);
        }
    }

    /// The next packet of our stream into `out`.
    pub fn packet(&mut self, s: &mut dyn Source, out: &mut [u8; PACKET]) -> Option<Packet> {
        let mut n = 0;
        let mut begun = false;
        loop {
            if self.next >= self.nlace {
                self.ours(s, !begun)?;
                continue;
            }
            let l = self.lace[self.next] as usize;
            self.next += 1;
            begun = true;
            let keep = l.min(PACKET - n);
            if !self.feed.fill(s, &mut out[n..n + keep]) {
                return None;
            }
            if keep < l {
                self.feed.go(self.feed.place() + (l - keep) as u64);
            }
            n += keep;
            if l < 255 {
                // Does another packet end in this page?
                let last = self.lace[self.next..self.nlace].iter().all(|&b| b == 255);
                return Some(Packet { len: n, granule: (last && self.granule >= 0).then_some(self.granule) });
            }
        }
    }

    /// Where the music ends: the last page's place.
    pub fn end(&mut self, s: &mut dyn Source) -> u64 {
        let back = self.feed.place();
        let mut last = 0;
        for tail in [64 * 1024, 1024 * 1024] {
            self.feed.go(self.len.saturating_sub(tail));
            while let Some(p) = self.page(s, self.len) {
                if p.serial == self.serial && p.granule > 0 {
                    last = p.granule as u64;
                }
                let to = self.feed.place() + self.body();
                self.feed.go(to);
            }
            if last > 0 {
                break;
            }
        }
        self.go(back);
        last
    }

    pub fn go(&mut self, to: u64) {
        self.feed.go(to);
        (self.nlace, self.next) = (0, 0);
    }

    /// Goes to the last page that ends at or before `want`, by halving;
    /// false: there is none, the music starts at byte `first`.
    pub fn seek(&mut self, s: &mut dyn Source, first: u64, want: u64) -> bool {
        let (mut low, mut high) = (first, self.len);
        let mut found = None;
        while high > low {
            let mid = if high - low < 16 * 1024 { low } else { low + (high - low) / 2 };
            self.go(mid);
            // The first page of ours after the middle that says a place.
            let mut p = None;
            while let Some(q) = self.page(s, high) {
                if q.serial == self.serial && q.granule >= 0 {
                    p = Some(q);
                    break;
                }
                let to = self.feed.place() + self.body();
                self.feed.go(to);
            }
            match p {
                Some(p) if p.granule as u64 <= want => {
                    found = Some(p.from);
                    low = self.feed.place() + self.body();
                }
                _ if mid == low => break,
                _ => high = mid,
            }
        }
        self.go(found.unwrap_or(first));
        found.is_some()
    }
}
