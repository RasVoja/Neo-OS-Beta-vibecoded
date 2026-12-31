//! The quiet bed of sound (step 1471): rain, the sea, a café, a kafana at
//! night, a radio between stations. Made sample by sample from noise and a
//! few soft tones, so it never repeats and needs no recording; whole
//! numbers only, so Fortress can mix it under everything that plays.
//!
//! Inspired by: Calm Technology (Mark Weiser and John Seely Brown, Xerox
//! PARC, 1995), environments records (Irv Teibel, 1969).

use crate::{sine, RATE};

/// The beds: word, Serbian word, names.
pub const BEDS: [(&str, &str, &str, &str); 5] = [
    ("rain", "kisa", "Kiša", "Rain"),
    ("sea", "more", "More", "The sea"),
    ("cafe", "kafe", "Kafe", "A café"),
    ("kafana", "kafana", "Kafana noću", "A kafana at night"),
    ("radio", "radio", "Radio između stanica", "A radio between stations"),
];

/// A bed peaks here at most, at full volume.
pub const PEAK: i32 = 4000;

/// The number of a bed, by either word.
pub fn bed_number(word: &str) -> Option<usize> {
    let w = word.trim();
    BEDS.iter().position(|b| w.eq_ignore_ascii_case(b.0) || w.eq_ignore_ascii_case(b.1))
}

/// The bed that goes with a look (its number): a kafana for Ja volim
/// Srbiju, a radio for the old machines, the sea for Roots, else rain.
pub fn bed_of_look(look: &str) -> usize {
    let is = |words: &[&str]| words.iter().any(|w| look.trim().eq_ignore_ascii_case(w));
    if is(&["srbija"]) {
        3
    } else if is(&["spectrum", "ice", "ice8", "retro", "turbo"]) {
        4
    } else if is(&["roots", "kidsoft"]) {
        1
    } else if is(&["office", "office2000", "pressdesk"]) {
        2
    } else {
        0
    }
}

/// A tone that dies away: phase and step (65 536ths of a turn), loudness.
#[derive(Clone, Copy, Default)]
struct Ping {
    at: u32,
    step: u32,
    loud: i32,
    /// How fast it dies: 1/2^fall of it every 16 samples.
    fall: u32,
}

impl Ping {
    fn new(hz: u32, loud: i32, fall: u32) -> Ping {
        Ping { at: 0, step: hz * 65_536 / RATE as u32, loud: loud * 256, fall }
    }

    fn next(&mut self, t: u32) -> i32 {
        if self.loud == 0 {
            return 0;
        }
        self.at = self.at.wrapping_add(self.step) & 0xFFFF;
        if t.is_multiple_of(16) {
            self.loud -= (self.loud >> self.fall).max(1);
        }
        sine(self.at * 1000 / 65_536) * (self.loud / 256) / 1000
    }
}

/// One bed that runs.
#[derive(Clone, Copy)]
pub struct Bed {
    kind: usize,
    /// 0 to 100.
    pub volume: u8,
    seed: u32,
    t: u32,
    low: i32,
    lower: i32,
    lowest: i32,
    /// Three voices of the murmur: loudness now, where it goes.
    talk: [(i32, i32); 3],
    band: [(i32, i32); 3],
    pings: [Ping; 3],
    whistle: u32,
    whistle_hz: i32,
    /// Fades in over the first two seconds.
    fade: i32,
}

impl Bed {
    pub fn new(kind: usize, volume: u8) -> Bed {
        Bed {
            kind: kind.min(BEDS.len() - 1),
            volume: volume.min(100),
            seed: 0x1234_5679 ^ (kind as u32) << 8,
            t: 0,
            low: 0,
            lower: 0,
            lowest: 0,
            talk: [(0, 0); 3],
            band: [(0, 0); 3],
            pings: [Ping::default(); 3],
            whistle: 0,
            whistle_hz: 900,
            fade: 0,
        }
    }

    pub fn kind(&self) -> usize {
        self.kind
    }

    fn random(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    /// True about once in `ms` milliseconds.
    fn now_and_then(&mut self, ms: u32) -> bool {
        self.random() % (ms * (RATE as u32 / 1000)) == 0
    }

    fn ping(&mut self, hz: u32, loud: i32, fall: u32) {
        let k = (self.t % 3) as usize;
        self.pings[k] = Ping::new(hz, loud, fall);
    }

    /// People talking far away: noise through three ringing bands (where
    /// vowels are), each as loud as a syllable that comes and goes.
    fn murmur(&mut self, noise: i32) -> i32 {
        // 2 r cos(w) and r^2 in 1/4096, for 280, 560 and 1100 Hz.
        const RING: [(i32, i32); 3] = [(8089, 4015), (7980, 3975), (7600, 3920)];
        if self.t.is_multiple_of(480) {
            for k in 0..3 {
                if self.random().is_multiple_of(7) {
                    let r = self.random();
                    self.talk[k].1 = if r.is_multiple_of(3) { 60 } else { 200 + (r >> 8) as i32 % 800 };
                }
            }
        }
        let mut sum = 0;
        for (k, (a, b)) in RING.iter().enumerate() {
            if self.t.is_multiple_of(16) {
                let d = self.talk[k].1 - self.talk[k].0;
                self.talk[k].0 += d / 32 + d.signum();
            }
            let (y1, y2) = self.band[k];
            let y = ((y1 as i64 * *a as i64 - y2 as i64 * *b as i64) / 4096) as i32 + noise / 220;
            let y = y.clamp(-60_000, 60_000);
            self.band[k] = (y, y1);
            sum += y / [9, 6, 3][k] * self.talk[k].0 / 1000;
        }
        sum
    }

    /// The next sample, 24 000 a second.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> i16 {
        self.t = self.t.wrapping_add(1);
        let t = self.t;
        let noise = (self.random() >> 16) as i32 - 32_768;
        self.low += (noise - self.low) >> 1;
        self.lower += (noise - self.lower) >> 4;
        self.lowest += (noise - self.lowest) >> 7;
        let v = match self.kind {
            0 => {
                // Rain: bright noise, and drops near the window.
                if self.now_and_then(130) {
                    let r = self.random();
                    self.ping(1400 + r % 2600, 300 + (r >> 12) as i32 % 700, 3);
                }
                (self.low - self.lower) / 24 + self.lower / 20
            }
            1 => {
                // The sea: a wave every eleven seconds, a smaller one between.
                let wave = |s: u32| (1000 + sine(t / (s * RATE as u32 / 1000) % 1000)) / 2;
                let big = wave(11) * wave(11) / 1000;
                let small = wave(7);
                let foam = (self.low - self.lower) / 40 * big / 1000;
                foam + self.lower / 7 * (120 + big * 6 / 10 + small / 4) / 1000 + self.lowest / 12
            }
            2 | 3 => {
                let people = self.murmur(noise);
                if self.now_and_then(if self.kind == 2 { 2600 } else { 3800 }) {
                    // A cup on its saucer, or two glasses.
                    let r = self.random();
                    self.ping(2300 + r % 1500, 250 + (r >> 12) as i32 % 350, 5);
                }
                if self.kind == 3 && t.is_multiple_of(RATE as u32 / 4) && !self.random().is_multiple_of(3) {
                    // A tambura two rooms away: hijaz on D.
                    const HIJAZ: [u32; 8] = [294, 311, 370, 392, 440, 466, 523, 587];
                    let r = self.random();
                    self.ping(HIJAZ[(r % 8) as usize], 420, 6);
                }
                people * if self.kind == 3 { 5 } else { 4 } / 4 + self.lowest / 16
            }
            _ => {
                // Between stations: hiss that swells, a whistle that wanders,
                // a far beep of data.
                if t.is_multiple_of(240) {
                    self.whistle_hz = (self.whistle_hz + (self.random() % 41) as i32 - 20).clamp(500, 2200);
                }
                self.whistle = self.whistle.wrapping_add(self.whistle_hz as u32 * 65_536 / RATE as u32) & 0xFFFF;
                let tone = sine(self.whistle * 1000 / 65_536) * 260 / 1000;
                if self.now_and_then(900) {
                    let r = self.random();
                    self.ping(if r.is_multiple_of(2) { 1200 } else { 2400 }, 260, 4);
                }
                let swell = 600 + sine(t / (6 * RATE as u32 / 1000) % 1000) * 2 / 5;
                (self.low - self.lower) / 22 * swell / 1000 + tone
            }
        };
        let mut sum = v;
        for p in self.pings.iter_mut() {
            sum += p.next(t);
        }
        if self.fade < 2 * RATE as i32 {
            self.fade += 1;
        }
        let sum = sum.clamp(-PEAK, PEAK) * (self.fade / 48) / 1000;
        (sum * self.volume as i32 / 100) as i16
    }
}

/// What a program tells the kernel (`hardware` call 54): `rain 30`, `off`.
pub fn parse(line: &str) -> Option<Option<(usize, u8)>> {
    let mut w = line.split_whitespace();
    let word = w.next()?;
    if word.eq_ignore_ascii_case("off") {
        return Some(None);
    }
    let k = bed_number(word)?;
    let v = w.next().map_or(Some(30), |v| v.parse::<u8>().ok())?;
    Some(Some((k, v.min(100))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn run(kind: usize, seconds: usize) -> Vec<i16> {
        let mut b = Bed::new(kind, 100);
        (0..seconds * RATE).map(|_| b.next()).collect()
    }

    fn rms(v: &[i16]) -> f64 {
        (v.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
    }

    #[test]
    fn beds_are_calm_and_never_silent() {
        for (k, bed) in BEDS.iter().enumerate() {
            let s = run(k, 24);
            assert!(s.iter().all(|&v| (v as i32).abs() <= PEAK), "{}", bed.0);
            for (i, part) in s[2 * RATE..].chunks(RATE).enumerate() {
                let r = rms(part);
                assert!((15.0..1800.0).contains(&r), "{} second {}: {}", bed.0, i, r);
            }
            let mean = s.iter().map(|&v| v as i64).sum::<i64>() / s.len() as i64;
            assert!(mean.abs() < 60, "{} leans {}", bed.0, mean);
        }
    }

    #[test]
    fn a_bed_starts_softly_and_does_not_repeat() {
        let s = run(0, 6);
        assert!(rms(&s[..RATE / 20]) < rms(&s[4 * RATE..5 * RATE]) / 4.0);
        assert_ne!(s[3 * RATE..4 * RATE], s[4 * RATE..5 * RATE]);
    }

    /// `cargo test -p neo-sound listen -- --ignored`: raw samples in /tmp to
    /// listen to (24 kHz, 16-bit, mono).
    #[test]
    #[ignore]
    fn listen() {
        for (k, bed) in BEDS.iter().enumerate() {
            let s = run(k, 20);
            std::println!("{}: rms {:.0}, peak {}", bed.0, rms(&s), s.iter().map(|v| v.unsigned_abs()).max().unwrap());
            let raw: Vec<u8> = s.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(std::format!("/tmp/bed-{}.raw", bed.0), raw).unwrap();
        }
    }

    #[test]
    fn volume_and_words() {
        let mut quiet = Bed::new(1, 0);
        assert!((0..3 * RATE).all(|_| quiet.next() == 0));
        assert_eq!(parse("rain 30"), Some(Some((0, 30))));
        assert_eq!(parse("MORE"), Some(Some((1, 30))));
        assert_eq!(parse("off"), Some(None));
        assert_eq!(parse("rain x"), None);
        assert_eq!(parse("snow"), None);
        assert_eq!(bed_of_look("srbija"), 3);
    }
}
