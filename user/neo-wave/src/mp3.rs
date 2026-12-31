//! MP3 in Gramophone (owner, 2026-12-27: "Kada se očekuje MP3?"): the
//! frames of an MP3 file decoded and mixed to the working form, 16-bit
//! mono at [`RATE`](crate::RATE), so they play through the same sound card
//! call as WAV.
//!
//! - [`probe`] reads the start of a file: the ID3v2 tag skipped, the first
//!   frame's rate, channels and bitrate, the length from the Xing or Info
//!   frame count (VBR) or from the size and bitrate (CBR).
//! - [`Stream`] takes the file's bytes a piece at a time and gives back
//!   working-form samples; a jump (5 seconds, the kept place) is a byte
//!   offset from [`Head::offset_at`], and the decoder finds the next frame.
//!
//! The decoder is nanomp3-core (Robert B. Langer, 2025, MIT or Apache-2.0),
//! a safe Rust port of minimp3 (lieff, 2017, CC0), vendored in
//! `user/vendor/`. MP3's patents have expired (2017).
//!
//! Inspired by: Winamp (Nullsoft, 1997), AmigaAMP (Thomas Wenzel, Amiga,
//! 1999), mpega.library (Stéphane Tavenard, Amiga, 1998).

use crate::{Format, Reader, RATE};
use nanomp3_core::{Decoder, MAX_SAMPLES_PER_FRAME};

/// What the start of an MP3 file says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    pub rate: u32,
    pub channels: u16,
    /// Kilobits a second of the first frame (the average for VBR).
    pub kbps: u32,
    /// Where the first frame starts (after an ID3v2 tag).
    pub start: usize,
    /// The bytes of sound, from `start` to the end (an ID3v1 tag left out).
    pub len: usize,
    /// The length in milliseconds.
    pub ms: u64,
}

impl Head {
    /// The byte where `ms` falls, from the file's start (bitrate times
    /// time; the decoder finds the next frame from there).
    pub fn offset_at(&self, ms: u64) -> usize {
        let b = ms * self.kbps as u64 / 8;
        self.start + (b as usize).min(self.len)
    }
}

/// Whether a file name looks like MP3.
pub fn is_mp3(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("mp3"))
}

/// The length of an ID3v2 tag at the start, 0 without one.
pub fn id3_len(b: &[u8]) -> usize {
    if b.len() < 10 || &b[..3] != b"ID3" {
        return 0;
    }
    let size = b[6..10].iter().fold(0usize, |a, &x| a << 7 | (x & 0x7F) as usize);
    10 + size + if b[5] & 0x10 != 0 { 10 } else { 0 }
}

/// One frame header: (rate, channels, kbps, frame bytes, samples a frame,
/// MPEG-1).
fn header(h: &[u8]) -> Option<(u32, u16, u32, usize, u32, bool)> {
    if h.len() < 4 || h[0] != 0xFF || h[1] & 0xE0 != 0xE0 {
        return None;
    }
    let version = h[1] >> 3 & 3; // 3 MPEG-1, 2 MPEG-2, 0 MPEG-2.5
    let layer = h[1] >> 1 & 3; // 1 is Layer III
    if version == 1 || layer != 1 {
        return None;
    }
    let mpeg1 = version == 3;
    const KBPS1: [u32; 15] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
    const KBPS2: [u32; 15] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];
    let bi = (h[2] >> 4) as usize;
    let si = (h[2] >> 2 & 3) as usize;
    if bi == 0 || bi == 15 || si == 3 {
        return None;
    }
    let kbps = if mpeg1 { KBPS1[bi] } else { KBPS2[bi] };
    let base = [44_100, 48_000, 32_000][si];
    let rate = match version {
        3 => base,
        2 => base / 2,
        _ => base / 4,
    };
    let channels = if h[3] >> 6 == 3 { 1 } else { 2 };
    let samples = if mpeg1 { 1152 } else { 576 };
    let pad = (h[2] >> 1 & 1) as usize;
    let bytes = (samples as usize / 8) * kbps as usize * 1000 / rate as usize + pad;
    Some((rate, channels, kbps, bytes, samples, mpeg1))
}

/// Reads the start of an MP3 file (`head`, 4 KiB or more is enough) of
/// `file_len` bytes. `tail` is its last 128 bytes, for an ID3v1 tag.
pub fn probe(head: &[u8], file_len: usize, tail: &[u8]) -> Option<Head> {
    let tag = id3_len(head);
    // The first frame header within the first part read (after the tag).
    let from = tag.min(head.len());
    let at = (from..head.len().saturating_sub(4)).find(|&i| {
        header(&head[i..]).is_some_and(|(_, _, _, n, _, _)| {
            // The next frame must follow, unless the part read ends first.
            i + n + 2 > head.len() || head[i + n] == 0xFF && head[i + n + 1] & 0xE0 == 0xE0
        })
    });
    let (start, (rate, channels, kbps, _, samples, mpeg1)) = match at {
        Some(i) => (i, header(&head[i..])?),
        // A tag bigger than what was read: the frame comes after it.
        None if tag >= head.len() => return None,
        None => return None,
    };
    let v1 = if tail.len() >= 128 && &tail[tail.len() - 128..tail.len() - 125] == b"TAG" { 128 } else { 0 };
    let len = file_len.saturating_sub(start + v1);
    // Xing or Info (VBR): the frame count after the side information.
    let side = match (mpeg1, channels) {
        (true, 2) => 32,
        (true, _) => 17,
        (false, 2) => 17,
        _ => 9,
    };
    let x = start + 4 + side;
    let mut ms = len as u64 * 8 / kbps.max(1) as u64;
    let mut avg = kbps;
    if x + 12 <= head.len() && (&head[x..x + 4] == b"Xing" || &head[x..x + 4] == b"Info") && head[x + 7] & 1 != 0 {
        let frames = u32::from_be_bytes([head[x + 8], head[x + 9], head[x + 10], head[x + 11]]) as u64;
        if frames > 0 {
            ms = frames * samples as u64 * 1000 / rate as u64;
            avg = (len as u64 * 8 / ms.max(1)) as u32;
        }
    }
    Some(Head { rate, channels, kbps: avg.max(8), start, len, ms })
}

/// Turns MP3 bytes into working-form samples, a piece at a time. Big (the
/// decoder's state is about 20 KiB): keep one in a `static`.
pub struct Stream {
    dec: Decoder,
    pcm: [i16; MAX_SAMPLES_PER_FRAME],
    /// The last frame's samples as WAV bytes, and how far the mixer got.
    bytes: [u8; 2 * MAX_SAMPLES_PER_FRAME],
    have: usize,
    used: usize,
    reader: Option<Reader>,
    /// The loudest sample of what came out since the last ask (0..32767).
    pub peak: u32,
}

impl Default for Stream {
    fn default() -> Self {
        Stream::new()
    }
}

impl Stream {
    pub const fn new() -> Stream {
        Stream {
            dec: Decoder::new(),
            pcm: [0; MAX_SAMPLES_PER_FRAME],
            bytes: [0; 2 * MAX_SAMPLES_PER_FRAME],
            have: 0,
            used: 0,
            reader: None,
            peak: 0,
        }
    }

    /// From the start of a track, or after a jump: the decoder forgets
    /// the bit reservoir and finds the next frame by itself.
    pub fn reset(&mut self) {
        self.dec = Decoder::new();
        self.have = 0;
        self.used = 0;
        self.reader = None;
        self.peak = 0;
    }

    /// Decodes from `mp3` into `out` (working form). `last` says the file
    /// ends with these bytes; otherwise a few frames are kept back, since
    /// a frame is only trusted once the next one is seen. Returns (bytes
    /// of `mp3` used, samples written).
    pub fn push(&mut self, mp3: &[u8], out: &mut [i16], last: bool) -> (usize, usize) {
        let (mut used, mut n) = (0, 0);
        loop {
            // First what is left of the last frame.
            if self.used < self.have {
                if let Some(r) = self.reader.as_mut() {
                    let (u, k) = r.push(&self.bytes[self.used..self.have], &mut out[n..]);
                    self.used += u;
                    for v in &out[n..n + k] {
                        self.peak = self.peak.max(v.unsigned_abs() as u32);
                    }
                    n += k;
                    if n == out.len() {
                        return (used, n);
                    }
                    if u == 0 {
                        self.used = self.have;
                    }
                    continue;
                }
                self.used = self.have;
            }
            match self.next(&mp3[used..], last) {
                Next::More(k) => used += k,
                Next::Out => return (if last { mp3.len() } else { used }, n),
                Next::Hungry => return (used, n),
            }
        }
    }

    /// The next frame of the file into `pcm`.
    fn next(&mut self, rest: &[u8], last: bool) -> Next {
        if rest.is_empty() || !last && rest.len() < 4096 {
            return Next::Hungry;
        }
        let (took, got) = self.dec.decode(rest, &mut self.pcm);
        if took == 0 {
            // Nothing more can be found in what is here.
            return Next::Out;
        }
        let Ok(info) = got else { return Next::More(took) };
        let ch = info.channels.num() as usize;
        let count = info.samples_produced * ch;
        if count == 0 {
            return Next::More(took);
        }
        let fm = Format { channels: ch as u16, rate: info.sample_rate, bits: 16, data: 0, data_len: usize::MAX / 2 };
        if self.reader.as_ref().is_none_or(|r| r.format.channels != fm.channels || r.format.rate != fm.rate) {
            self.reader = Some(Reader::new(fm));
        }
        for (k, v) in self.pcm[..count].iter().enumerate() {
            self.bytes[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
        }
        self.have = 2 * count;
        self.used = 0;
        Next::More(took)
    }

    /// Step 1530: as `push`, but the frames as they are in the file:
    /// stereo, at `rate`. Stops where the rate changes.
    pub fn frames(&mut self, mp3: &[u8], out: &mut [[i32; 2]], last: bool) -> (usize, usize) {
        let (mut used, mut n) = (0, 0);
        let mut rate = 0;
        loop {
            if self.used < self.have {
                let Some(fm) = self.reader.as_ref().map(|r| r.format) else { return (used, n) };
                if rate != 0 && fm.rate != rate {
                    return (used, n);
                }
                rate = fm.rate;
                let (u, k) = crate::full::wav(&fm, &self.bytes[self.used..self.have], &mut out[n..]);
                self.used = if u == 0 && n < out.len() { self.have } else { self.used + u };
                n += k;
                if n == out.len() {
                    return (used, n);
                }
                continue;
            }
            match self.next(&mp3[used..], last) {
                Next::More(k) => used += k,
                Next::Out => return (if last { mp3.len() } else { used }, n),
                Next::Hungry => return (used, n),
            }
        }
    }

    /// The rate of the last frame, 0 before the first.
    pub fn rate(&self) -> u32 {
        self.reader.as_ref().map_or(0, |r| r.format.rate)
    }
}

/// What came of asking the decoder for one frame.
enum Next {
    /// So many bytes went; a frame may be there.
    More(usize),
    Out,
    Hungry,
}

/// How many working-form samples a second of sound is (for callers that
/// size their buffers).
pub const PER_SECOND: usize = RATE as usize;

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::boxed::Box;
    use std::vec;

    #[test]
    fn header_and_probe() {
        // 128 kbps, 44.1 kHz, joint stereo, no padding: 417 bytes a frame.
        let mut f = [0u8; 2000];
        for k in 0..4 {
            let at = k * 417;
            f[at..at + 4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x44]);
        }
        let h = probe(&f, 417 * 100, &[0; 128]).unwrap();
        assert_eq!((h.rate, h.channels, h.kbps, h.start), (44_100, 2, 128, 0));
        assert_eq!(h.ms, 417 * 100 * 8 / 128);
        assert_eq!(h.offset_at(1000), 16_000);
        let mut t = [0u8; 20];
        t[..3].copy_from_slice(b"ID3");
        t[9] = 5;
        assert_eq!(id3_len(&t), 15);
        assert!(is_mp3("DH0:Music/a.MP3"));
        assert!(!is_mp3("DH0:Music/a.wav"));
    }

    #[test]
    fn real_file_if_there() {
        // A 3-second 440 Hz tone made with ffmpeg, when one is at /tmp/t.mp3.
        let Ok(b) = std::fs::read("/tmp/t.mp3") else { return };
        let h = probe(&b[..4096.min(b.len())], b.len(), &b[b.len() - 128..]).unwrap();
        assert_eq!((h.rate, h.channels), (44_100, 2));
        assert!((2900..3200).contains(&h.ms), "{}", h.ms);
        let mut s = Box::new(Stream::new());
        let mut out = vec![0i16; 6000];
        let (mut at, mut total) = (h.start, 0usize);
        while at < b.len() {
            let end = (at + 16384).min(b.len());
            let (u, n) = s.push(&b[at..end], &mut out, end == b.len());
            total += n;
            at += u;
            if u == 0 && n == 0 {
                break;
            }
        }
        assert!((70_000..76_000).contains(&total), "{}", total);
        assert!(s.peak > 2_000, "{}", s.peak);
    }

    #[test]
    fn silence_decodes() {
        // Junk in, nothing out, and nothing stuck.
        let mut s = Stream::new();
        let mut out = [0i16; 6000];
        let junk = [0x55u8; 9000];
        let (used, n) = s.push(&junk, &mut out, true);
        assert_eq!((used, n), (9000, 0));
    }
}
