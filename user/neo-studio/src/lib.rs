//! `neo-studio.library`: Production in Hi Fi Sound Box as a small DAW
//! (steps 885, 886 and 888, first parts).
//!
//! A song has four tracks (drums, bass, melody, chords). Each has 16
//! patterns (A to P) of one bar, and a row of bars that says which pattern
//! plays where. Notes sit on sixteenths; the metre may be one of the
//! Balkans' uneven ones and the scale one of theirs.
//!
//! Inspired by: FL Studio (Image-Line, Windows, 1997), LMMS (2004),
//! OctaMED (Amiga, 1990s).
//! The library needs no allocator.
#![cfg_attr(not(test), no_std)]

pub mod midi;
pub mod render;
pub mod text;

/// Tracks at most (step 1751); a song begins with the first `MAIN`.
pub const TRACKS: usize = 16;
pub const MAIN: usize = 4;
pub const PATTERNS: usize = 16;
pub const BARS: usize = 64;
/// Notes in one pattern.
pub const NOTES: usize = 48;
/// No pattern in a bar, no automation point.
pub const NONE: u8 = 255;

pub const DRUMS: usize = 0;
pub const BASS: usize = 1;
pub const MELODY: usize = 2;
pub const CHORDS: usize = 3;

/// Serbian and English.
pub type Pair = (&'static str, &'static str);

/// The first four; the others are *Track 5* and on.
pub const TRACK_NAMES: [Pair; MAIN] =
    [("Bubnjevi", "Drums"), ("Bas", "Bass"), ("Melodija", "Melody"), ("Akordi", "Chords")];

/// The word in a file and the name of each sound; 0 is the drum machine.
pub const SOUNDS: [(&str, Pair); 8] = [
    ("ritam8", ("Ritam 8", "Ritam 8")),
    ("kiselina3", ("Kiselina 3", "Kiselina 3")),
    ("sub", ("Duboki bas", "Deep bass")),
    ("square", ("Kvadratni ton", "Square lead")),
    ("frula", ("Frula", "Frula (flute)")),
    ("harmonika", ("Harmonika", "Accordion")),
    ("strings", ("Gudači", "Strings")),
    ("tambura", ("Tambura", "Tambura")),
];

/// Rows of the drum track: kick at 0.
pub const DRUM_NAMES: [Pair; 8] = [
    ("Bas bubanj", "Kick"),
    ("Doboš", "Snare"),
    ("Pljesak", "Clap"),
    ("Hi-hat", "Hat"),
    ("Otvoren", "Open hat"),
    ("Tom", "Tom"),
    ("Obod", "Rim"),
    ("Zvono", "Bell"),
];

/// A metre: its name, sixteenths in a bar, where its groups begin.
pub struct Meter {
    pub name: &'static str,
    pub steps: u8,
    pub groups: &'static [u8],
}

pub const METERS: [Meter; 6] = [
    Meter { name: "4/4", steps: 16, groups: &[0, 4, 8, 12] },
    Meter { name: "2/4", steps: 8, groups: &[0, 4] },
    Meter { name: "3/4", steps: 12, groups: &[0, 4, 8] },
    // 3+2+2, 2+2+2+3 and 2+2+3+2+2 eighths.
    Meter { name: "7/8", steps: 14, groups: &[0, 6, 10] },
    Meter { name: "9/8", steps: 18, groups: &[0, 4, 8, 12] },
    Meter { name: "11/8", steps: 22, groups: &[0, 4, 8, 14, 18] },
];

/// Word, name, semitones above the root as bits.
pub const SCALES: [(&str, Pair, u16); 8] = [
    ("all", ("svi tonovi", "every note"), 0xFFF),
    ("major", ("dur", "major"), bits(&[0, 2, 4, 5, 7, 9, 11])),
    ("minor", ("mol", "minor"), bits(&[0, 2, 3, 5, 7, 8, 10])),
    ("harmonic", ("harmonski mol", "harmonic minor"), bits(&[0, 2, 3, 5, 7, 8, 11])),
    ("hijaz", ("hidžaz (frigijski dominantni)", "hijaz (Phrygian dominant)"), bits(&[0, 1, 4, 5, 7, 8, 10])),
    ("gypsy", ("balkanski mol", "Balkan minor"), bits(&[0, 2, 3, 6, 7, 8, 11])),
    ("dorian", ("dorski", "Dorian"), bits(&[0, 2, 3, 5, 7, 9, 10])),
    ("penta", ("pentatonika", "pentatonic"), bits(&[0, 3, 5, 7, 10])),
];

const fn bits(semis: &[u8]) -> u16 {
    let (mut m, mut k) = (0, 0);
    while k < semis.len() {
        m |= 1 << semis[k];
        k += 1;
    }
    m
}

pub const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// `at` and `len` in sixteenths, `key` as in MIDI (60 is C4), on the drum
/// track the voice 0 to 7; `vel` 1 to 127.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub at: u8,
    pub len: u8,
    pub key: u8,
    pub vel: u8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pattern {
    notes: [Note; NOTES],
    n: u8,
}

impl Pattern {
    pub const EMPTY: Pattern = Pattern { notes: [Note { at: 0, len: 0, key: 0, vel: 0 }; NOTES], n: 0 };

    pub fn notes(&self) -> &[Note] {
        &self.notes[..self.n as usize]
    }

    /// The note that sounds on `key` at step `at`.
    pub fn find(&self, at: u8, key: u8) -> Option<usize> {
        self.notes().iter().position(|n| n.key == key && n.at <= at && at < n.at + n.len)
    }

    /// Puts a note in its place; what it covers on its key goes away. False
    /// when the pattern is full.
    pub fn put(&mut self, new: Note) -> bool {
        let new = Note { len: new.len.max(1), vel: new.vel.clamp(1, 127), ..new };
        let end = new.at.saturating_add(new.len);
        let mut k = 0;
        while k < self.n as usize {
            let o = self.notes[k];
            if o.key == new.key && o.at < end && new.at < o.at + o.len {
                if o.at < new.at {
                    // An earlier one ends where this begins.
                    self.notes[k].len = new.at - o.at;
                } else {
                    self.remove(k);
                    continue;
                }
            }
            k += 1;
        }
        let n = self.n as usize;
        if n == NOTES {
            return false;
        }
        let k = self.notes().iter().position(|o| (o.at, o.key) > (new.at, new.key)).unwrap_or(n);
        self.notes.copy_within(k..n, k + 1);
        self.notes[k] = new;
        self.n += 1;
        true
    }

    pub fn remove(&mut self, k: usize) {
        let n = self.n as usize;
        if k < n {
            self.notes.copy_within(k + 1..n, k);
            self.n -= 1;
            // Two patterns with the same notes are equal.
            self.notes[n - 1] = Note::default();
        }
    }

    pub fn clear(&mut self) {
        *self = Pattern::EMPTY;
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Track {
    pub sound: u8,
    /// 0 to 100.
    pub volume: u8,
    /// -50 left, 50 right.
    pub pan: i8,
    pub mute: bool,
    pub solo: bool,
    /// How much goes to the echo, 0 to 100.
    pub echo: u8,
    /// The low-pass filter, 100 open.
    pub tone: u8,
    pub patterns: [Pattern; PATTERNS],
    /// The pattern of each bar.
    pub order: [u8; BARS],
    /// The volume's points at the start of a bar (0 to 100), with straight
    /// lines between them.
    pub points: [u8; BARS],
}

impl Track {
    pub const NEW: Track = Track {
        sound: 0,
        volume: 80,
        pan: 0,
        mute: false,
        solo: false,
        echo: 0,
        tone: 100,
        patterns: [Pattern::EMPTY; PATTERNS],
        order: [NONE; BARS],
        points: [NONE; BARS],
    };

    /// The automation at `bar` and `part` (0 to 1) of it, 0 to 1.
    pub fn drive(&self, bar: usize, part: f32) -> f32 {
        let point = |b: usize| self.points[b] != NONE;
        let bar = bar.min(BARS - 1);
        let before = (0..=bar).rev().find(|&b| point(b));
        let after = (bar + 1..BARS).find(|&b| point(b));
        let v = |b: usize| self.points[b] as f32 / 100.0;
        match (before, after) {
            (None, None) => 1.0,
            (Some(a), None) => v(a),
            (None, Some(b)) => v(b),
            (Some(a), Some(b)) => v(a) + (v(b) - v(a)) * ((bar - a) as f32 + part) / (b - a) as f32,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Song {
    /// Beats a minute (quarter notes), 40 to 300.
    pub tempo: u16,
    pub meter: u8,
    pub root: u8,
    pub scale: u8,
    /// How late every second sixteenth is, 0 to 60.
    pub swing: u8,
    /// 0 to 100.
    pub master: u8,
    /// How many tracks the song has, 4 to 16.
    pub count: u8,
    pub tracks: [Track; TRACKS],
}

impl Song {
    /// All zeros, for a static that `reset` fills: nothing in the program's
    /// file.
    pub const BLANK: Song = Song {
        tempo: 0,
        meter: 0,
        root: 0,
        scale: 0,
        swing: 0,
        master: 0,
        count: 0,
        tracks: [Track { volume: 0, tone: 0, order: [0; BARS], points: [0; BARS], ..Track::NEW }; TRACKS],
    };

    /// A new song, made in place: a whole one is too large for the stack.
    pub fn reset(&mut self) {
        (self.tempo, self.meter, self.root, self.scale) = (120, 0, 2, 0);
        (self.swing, self.master, self.count) = (0, 80, MAIN as u8);
        for (k, t) in self.tracks.iter_mut().enumerate() {
            t.clone_from(&Track::NEW);
            t.sound = [0, 1, 4, 5].get(k).copied().unwrap_or(2 + (k % 6) as u8);
        }
        self.tracks[CHORDS].volume = 60;
    }

    /// Whether the track has drum voices instead of keys.
    pub fn drums(&self, t: usize) -> bool {
        self.tracks[t].sound == 0
    }
    pub fn count(&self) -> usize {
        (self.count as usize).clamp(MAIN, TRACKS)
    }

    pub fn steps(&self) -> u8 {
        METERS[self.meter as usize % METERS.len()].steps
    }

    /// Bars up to the last one with a pattern.
    pub fn bars(&self) -> usize {
        self.tracks.iter().filter_map(|t| t.order.iter().rposition(|&p| p != NONE)).max().map_or(0, |b| b + 1)
    }

    /// Whether `key` belongs to the song's scale.
    pub fn fits(&self, key: u8) -> bool {
        let mask = SCALES[self.scale as usize % SCALES.len()].2;
        mask >> ((key as u16 + 12 - self.root as u16 % 12) % 12) & 1 == 1
    }

    /// The nearest key of the scale, the lower of two.
    pub fn snap(&self, key: u8) -> u8 {
        (0..12u8)
            .flat_map(|d| [key.saturating_sub(d), key.saturating_add(d)])
            .find(|&k| self.fits(k))
            .unwrap_or(key)
            .min(127)
    }

    /// Whether the track is heard: solo tracks silence the others.
    pub fn heard(&self, track: usize) -> bool {
        let solo = self.tracks.iter().any(|t| t.solo);
        !self.tracks[track].mute && (!solo || self.tracks[track].solo)
    }

    /// How long the song plays, in milliseconds.
    pub fn ms(&self) -> u64 {
        self.bars() as u64 * self.steps() as u64 * 15_000 / self.tempo.max(1) as u64
    }

    /// A song to begin with: a čoček in 9/8, D hijaz.
    pub fn demo(&mut self) {
        self.reset();
        (self.tempo, self.meter, self.root, self.scale) = (140, 4, 2, 4);
        let mut put = |t: usize, p: usize, notes: &[(u8, u8, u8, u8)]| {
            for &(at, len, key, vel) in notes {
                self.tracks[t].patterns[p].put(Note { at, len, key, vel });
            }
        };
        put(DRUMS, 0, &[(0, 1, 0, 110), (4, 1, 1, 90), (8, 1, 0, 100), (12, 1, 1, 100), (16, 1, 1, 80)]);
        put(DRUMS, 0, &[(2, 1, 3, 70), (6, 1, 3, 70), (10, 1, 3, 70), (14, 1, 3, 70), (15, 1, 6, 60)]);
        put(
            DRUMS,
            1,
            &[(0, 1, 0, 110), (4, 1, 1, 90), (8, 1, 0, 100), (12, 1, 5, 100), (14, 1, 5, 90), (16, 1, 1, 100)],
        );
        put(BASS, 0, &[(0, 3, 38, 110), (4, 3, 38, 90), (8, 3, 45, 90), (12, 5, 38, 100)]);
        put(BASS, 1, &[(0, 3, 43, 110), (4, 3, 43, 90), (8, 3, 39, 90), (12, 5, 38, 100)]);
        put(
            MELODY,
            0,
            &[(0, 2, 69, 100), (2, 2, 70, 90), (4, 4, 69, 100), (8, 2, 67, 90), (10, 2, 66, 90), (12, 6, 69, 110)],
        );
        put(MELODY, 1, &[(0, 2, 74, 100), (2, 2, 72, 90), (4, 2, 70, 90), (6, 2, 69, 90), (8, 2, 67, 90)]);
        put(MELODY, 1, &[(10, 2, 66, 90), (12, 2, 63, 90), (14, 4, 62, 110)]);
        for key in [50, 54, 57] {
            put(CHORDS, 0, &[(2, 2, key, 80), (6, 2, key, 80), (10, 2, key, 80), (14, 3, key, 90)]);
        }
        for key in [51, 55, 58] {
            put(CHORDS, 1, &[(2, 2, key, 80), (6, 2, key, 80), (10, 2, key, 80)]);
        }
        for key in [50, 54, 57] {
            put(CHORDS, 1, &[(14, 3, key, 90)]);
        }
        for b in 0..8 {
            let odd = (b % 2) as u8;
            self.tracks[DRUMS].order[b] = (b % 4 == 3) as u8;
            self.tracks[BASS].order[b] = odd;
            if b >= 2 {
                self.tracks[MELODY].order[b] = odd;
            }
            if b >= 4 {
                self.tracks[CHORDS].order[b] = odd;
            }
        }
        self.tracks[MELODY].echo = 30;
        self.tracks[CHORDS].pan = -15;
        self.tracks[MELODY].pan = 15;
        self.tracks[CHORDS].points[4] = 40;
        self.tracks[CHORDS].points[6] = 100;
    }
}

/// `D#4` into `out`; how many letters.
pub fn key_name(key: u8, out: &mut [u8; 5]) -> &str {
    let name = KEYS[key as usize % 12].as_bytes();
    out[..name.len()].copy_from_slice(name);
    let mut n = name.len();
    let oct = key as i32 / 12 - 1;
    if oct < 0 {
        out[n] = b'-';
        n += 1;
    }
    out[n] = b'0' + oct.unsigned_abs() as u8;
    core::str::from_utf8(&out[..n + 1]).unwrap_or("")
}

#[cfg(test)]
impl Song {
    pub(crate) fn fresh() -> Song {
        let mut s = Song::BLANK;
        s.reset();
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_keep_their_order_and_never_overlap() {
        let mut p = Pattern::EMPTY;
        assert!(p.put(Note { at: 4, len: 4, key: 60, vel: 100 }));
        assert!(p.put(Note { at: 0, len: 8, key: 62, vel: 100 }));
        assert!(p.put(Note { at: 6, len: 4, key: 60, vel: 90 }));
        assert_eq!(
            p.notes().iter().map(|n| (n.at, n.len, n.key)).collect::<Vec<_>>(),
            [(0, 8, 62), (4, 2, 60), (6, 4, 60)]
        );
        assert!(p.put(Note { at: 3, len: 9, key: 60, vel: 90 }));
        assert_eq!(p.notes().len(), 2);
        assert_eq!(p.find(11, 60), Some(1));
        assert_eq!(p.find(12, 60), None);
        p.remove(1);
        p.remove(0);
        assert_eq!(p, Pattern::EMPTY);
        for k in 0..NOTES as u8 {
            assert!(p.put(Note { at: k % 16, len: 1, key: 40 + k / 16, vel: 1 }));
        }
        assert!(!p.put(Note { at: 0, len: 1, key: 90, vel: 1 }));
    }

    #[test]
    fn scales_help() {
        let mut s = Song::fresh();
        (s.root, s.scale) = (2, 4); // D hijaz: D Eb F# G A Bb C
        let keys: Vec<u8> = (60..72).filter(|&k| s.fits(k)).collect();
        assert_eq!(keys, [60, 62, 63, 66, 67, 69, 70]);
        assert_eq!(s.snap(61), 60);
        assert_eq!(s.snap(64), 63);
        assert_eq!(s.snap(69), 69);
        let mut b = [0; 5];
        assert_eq!(key_name(60, &mut b), "C4");
        assert_eq!(key_name(39, &mut b), "D#2");
        assert_eq!(key_name(0, &mut b), "C-1");
    }

    #[test]
    fn automation_is_a_line() {
        let mut t = Track::NEW;
        assert_eq!(t.drive(3, 0.5), 1.0);
        t.points[2] = 0;
        t.points[6] = 100;
        assert_eq!(t.drive(0, 0.0), 0.0);
        assert_eq!(t.drive(4, 0.0), 0.5);
        assert_eq!(t.drive(4, 0.5), 0.625);
        assert_eq!(t.drive(9, 0.0), 1.0);
    }

    #[test]
    fn metres_and_demo() {
        for m in &METERS {
            assert!(m.groups.iter().all(|&g| g < m.steps && g % 2 == 0));
            let (a, b) = m.name.split_once('/').unwrap();
            assert_eq!(a.parse::<u32>().unwrap() * 16 / b.parse::<u32>().unwrap(), m.steps as u32);
        }
        let mut s = Song::fresh();
        s.demo();
        assert_eq!((s.bars(), s.steps()), (8, 18));
        for t in &s.tracks[BASS..MAIN] {
            for p in &t.patterns {
                assert!(p.notes().iter().all(|n| s.fits(n.key) && n.at + n.len <= 18), "{:?}", p.notes());
            }
        }
        s.tracks[1].solo = true;
        assert!(s.heard(1) && !s.heard(0));
    }
}
