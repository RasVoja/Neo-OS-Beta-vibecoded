//! Step 1531: Ogg Opus (RFC 7845). The decoder is opuscule (Jojo, 2026,
//! MPL-2.0), a safe Rust translation of the Opus reference decoder (RFC
//! 6716, RFC 8251) in its whole-number form, vendored in `user/vendor/`.
//! Opus always plays at 48 kHz.
//!
//! Inspired by: Opus (Jean-Marc Valin, Koen Vos, Timothy Terriberry,
//! IETF, 2012).

use crate::full::Frame;
use crate::input::{Info, Source};
use crate::maths;
use crate::ogg::{Pages, PACKET};
use opuscule::{Channels, Decoder, SampleRate};

/// The longest packet's sound: 120 ms.
const MOST: usize = 5760;
/// What is decoded before a place that was jumped to (80 ms).
const BEFORE: u64 = 3840;

pub struct Opus {
    pages: Pages,
    packet: [u8; PACKET],
    dec: Option<Decoder>,
    pcm: [i16; 2 * MOST],
    /// Samples cut from the start; the header's gain in 1/65536.
    skip: u64,
    gain: i64,
    first: u64,
    total: u64,
    out: Place,
}

/// Which part of the decoded samples is heard, by the music's own count.
#[derive(Clone, Copy, Default)]
pub(crate) struct Place {
    pub have: usize,
    pub gone: usize,
    /// The count after what is in the buffer; None until a page says it.
    pub at: Option<u64>,
    /// Nothing before this count is heard.
    pub from: u64,
}

impl Place {
    /// `n` new samples; `end` is the page's word on where they end.
    pub(crate) fn came(&mut self, n: usize, end: Option<i64>, total: u64) {
        (self.have, self.gone) = (n, 0);
        let start = match (self.at, end) {
            (Some(a), _) => a,
            // Now it is known: these end where the page does.
            (None, Some(e)) => (e.max(0) as u64).saturating_sub(n as u64),
            (None, None) => {
                self.have = 0;
                return;
            }
        };
        self.at = Some(start + n as u64);
        if self.from > start {
            self.gone = ((self.from - start) as usize).min(n);
        }
        if total > 0 && start + n as u64 > total {
            self.have = total.saturating_sub(start) as usize;
        }
    }
}

impl Default for Opus {
    fn default() -> Self {
        Opus::new()
    }
}

impl Opus {
    pub const fn new() -> Opus {
        Opus {
            pages: Pages::new(),
            packet: [0; PACKET],
            dec: None,
            pcm: [0; 2 * MOST],
            skip: 0,
            gain: 65_536,
            first: 0,
            total: 0,
            out: Place { have: 0, gone: 0, at: None, from: 0 },
        }
    }

    pub fn open(&mut self, s: &mut dyn Source, len: u64) -> Option<Info> {
        self.dec = None;
        if !self.pages.open(s, len) {
            return None;
        }
        let n = self.pages.packet(s, &mut self.packet)?.len;
        let h = &self.packet[..n];
        // Mapping family 0: mono or stereo; the others are surround.
        if n < 19 || &h[..8] != b"OpusHead" || h[8] >> 4 != 0 || h[18] != 0 || !matches!(h[9], 1 | 2) {
            return None;
        }
        let channels = h[9] as u32;
        self.skip = u16::from_le_bytes([h[10], h[11]]) as u64;
        let g = i16::from_le_bytes([h[16], h[17]]);
        self.gain = if g == 0 { 65_536 } else { (maths::db(g as f64 / 256.0) * 65_536.0) as i64 };
        // The tags end their page; the music starts on the next one.
        self.pages.packet(s, &mut self.packet)?;
        self.first = self.pages.feed.place();
        self.total = self.pages.end(s);
        self.pages.go(self.first);
        self.dec = Some(Decoder::new(SampleRate::Hz48000, Channels::Stereo));
        self.out = Place { have: 0, gone: 0, at: Some(0), from: self.skip };
        Some(Info { rate: 48_000, channels, bits: 16, total: self.total.saturating_sub(self.skip) })
    }

    pub fn frames(&mut self, s: &mut dyn Source, out: &mut [Frame]) -> usize {
        let mut n = 0;
        while n < out.len() {
            if self.out.gone >= self.out.have {
                let Some(p) = self.pages.packet(s, &mut self.packet) else { break };
                let Some(d) = self.dec.as_mut() else { break };
                let got = d.decode(Some(&self.packet[..p.len]), &mut self.pcm, false).unwrap_or(0);
                self.out.came(got, p.granule, self.total);
                continue;
            }
            let (l, r) = (self.pcm[2 * self.out.gone] as i64, self.pcm[2 * self.out.gone + 1] as i64);
            let loud = |v: i64| (v * self.gain).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            out[n] = [loud(l), loud(r)];
            self.out.gone += 1;
            n += 1;
        }
        n
    }

    pub fn seek(&mut self, s: &mut dyn Source, want: u64) {
        let want = want + self.skip;
        let there = self.pages.seek(s, self.first, want.saturating_sub(BEFORE));
        self.dec = Some(Decoder::new(SampleRate::Hz48000, Channels::Stereo));
        self.out = Place { have: 0, gone: 0, at: if there { None } else { Some(0) }, from: want };
    }
}
