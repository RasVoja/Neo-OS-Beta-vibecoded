//! neo-3dsound.library (alias 3dsound.library): sound at a place (step
//! 797, docs/TASK-3D.md; moved to the end of 1.0 by the owner on 24
//! December 2026, and its first part coded with Arena 22's sound).
//!
//! A sound has a **place**; the listener has a place and a way they face.
//! From that the library works out, for each ear:
//!
//! - **distance**: farther is quieter (the inverse distance rule that
//!   OpenAL uses), with no change inside a near circle;
//! - **left and right**: equal power panning, so a sound moving across
//!   keeps the same loudness;
//! - **on headphones**, a simple head model: the far ear hears the sound
//!   a little later (up to 0.6 ms, the time across a head), a little
//!   quieter and duller (the head's shadow takes the highs); a sound
//!   behind you is duller still. This is a model, not a measured HRTF;
//!   measured HRTF sets (SOFA files) come with step 839;
//! - **on speakers**: panning and distance only, a little narrower.
//!
//! The **mixer** holds up to `VOICES` sounds at once. The program renders
//! the next part of the mix (up to `MAX_FRAMES`, 0.9 s) whenever a new
//! sound starts and hands it to the system in one piece (Neo DOS's
//! `hardware` call 49: stereo, it replaces what was playing and does not
//! wait); the tails of the older sounds are in it, so nothing is cut off.
//!
//! The sounds of Neo games are made here from a few lines of numbers
//! (square, triangle, noise, a sweep and a fall), so they cost no disk
//! space and sound the same on every computer.
//!
//! No allocation, no floating point. Library-shaped (option C): a static
//! crate now, `LIBS:neo-3dsound.library` on `neo-ahi.library` after
//! Genode.
//!
//! Inspired by: SonicFinder (Apple Macintosh, 1989), Aureal A3D (PC,
//! 1997), OpenAL and OpenAL Soft (1999, 2006; LGPL, read, not copied),
//! the sound chips of the 8-bit computers, Paula (Amiga, 1985).
//!
//! Copyright (C) 2026 The Neo OS Authors. GPL-3.0-or-later.

#![no_std]

pub const VERSION: &str = "0.1";

/// Samples a second, the same as Neo's sound clips (`neo-wave`).
pub const RATE: u32 = 24_000;
/// The most frames sent at once (0.9 s; the system's buffer holds 1 s).
pub const MAX_FRAMES: usize = RATE as usize * 9 / 10;
/// Sounds at once.
pub const VOICES: usize = 16;
/// The far ear's delay at most, in samples (0.625 ms at 24 kHz).
pub const ITD_MAX: usize = 15;

/// Where sound goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    Off,
    Speakers,
    Headphones,
}

impl Out {
    pub fn parse(w: &str) -> Option<Out> {
        let w = w.as_bytes();
        let is = |a: &str| w.eq_ignore_ascii_case(a.as_bytes());
        if is("off") || is("isklj") || is("iskljuceno") || is("ugaseno") {
            Some(Out::Off)
        } else if is("speakers") || is("zvucnici") || is("on") || is("ukljuceno") {
            Some(Out::Speakers)
        } else if is("headphones") || is("slusalice") {
            Some(Out::Headphones)
        } else {
            None
        }
    }
    /// The word kept in `ENVARC:gamesound`.
    pub fn word(self) -> &'static str {
        match self {
            Out::Off => "off",
            Out::Speakers => "speakers",
            Out::Headphones => "headphones",
        }
    }
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Out::Off => ("isključen", "off"),
            Out::Speakers => ("zvučnici", "speakers"),
            Out::Headphones => ("slušalice", "headphones"),
        }
    }
}

/// A place: `x` and `y` on the floor, `z` up, in the program's units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Place {
    pub const fn new(x: i32, y: i32, z: i32) -> Place {
        Place { x, y, z }
    }
}

/// The sounds of Neo games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Your shot: a quick falling zap.
    Zap,
    /// A drone's shot: lower and slower.
    EnemyZap,
    /// Something hit: a short low knock.
    Thud,
    /// Something broke: glass and metal.
    Crash,
    /// A drone went down: a soft low boom.
    Boom,
    /// You were hit: a buzz that wobbles.
    Hurt,
    /// A round won: four notes up.
    Win,
    /// An award: two bright notes (A, then E, like Neo's chime).
    Award,
}

impl Sfx {
    pub const ALL: [Sfx; 8] =
        [Sfx::Zap, Sfx::EnemyZap, Sfx::Thud, Sfx::Crash, Sfx::Boom, Sfx::Hurt, Sfx::Win, Sfx::Award];

    /// How long, in samples.
    pub const fn samples(self) -> usize {
        let ms = match self {
            Sfx::Zap => 120,
            Sfx::EnemyZap => 150,
            Sfx::Thud => 110,
            Sfx::Crash => 380,
            Sfx::Boom => 620,
            Sfx::Hurt => 220,
            Sfx::Win => 480,
            Sfx::Award => 320,
        };
        RATE as usize * ms / 1000
    }

    pub fn word(self) -> &'static str {
        match self {
            Sfx::Zap => "zap",
            Sfx::EnemyZap => "enemyzap",
            Sfx::Thud => "thud",
            Sfx::Crash => "crash",
            Sfx::Boom => "boom",
            Sfx::Hurt => "hurt",
            Sfx::Win => "win",
            Sfx::Award => "award",
        }
    }

    pub fn parse(w: &str) -> Option<Sfx> {
        Sfx::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(w))
    }
}

/// A turn is 65536; a triangle wave from -1024 to 1024.
const fn tri(ph: u32) -> i32 {
    let p = (ph & 0xFFFF) as i32;
    if p < 32768 {
        p / 16 - 1024
    } else {
        3072 - p / 16
    }
}

const fn square(ph: u32) -> i32 {
    if ph & 0x8000 == 0 {
        1024
    } else {
        -1024
    }
}

/// Phase step for `hz`, in 1/65536 of a turn a sample.
const fn step(hz: u32) -> u32 {
    hz * 65536 / RATE
}

/// One sound playing.
#[derive(Clone, Copy, Debug)]
struct Voice {
    sfx: Sfx,
    at: Place,
    /// Samples played so far.
    age: usize,
    ph: u32,
    rng: u32,
    lp: i32,
}

impl Voice {
    /// The next sample of the sound alone, about -8000 to 8000.
    fn next(&mut self) -> i32 {
        let n = self.sfx.samples();
        let i = self.age;
        self.age += 1;
        if i >= n {
            return 0;
        }
        // How far into the sound, 0 to 1024; the fall to silence.
        let t = (i * 1024 / n) as i32;
        let fall = 1024 - t;
        // Ten samples of fade in, so no sound clicks.
        let rise = (i as i32 * 100).min(1024);
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let noise = (self.rng & 0x7FF) as i32 - 1024;
        let v = match self.sfx {
            Sfx::Zap => {
                self.ph = self.ph.wrapping_add(step(1500 - (1100 * t as u32) / 1024));
                square(self.ph) * fall / 1024 * 5
            }
            Sfx::EnemyZap => {
                self.ph = self.ph.wrapping_add(step(720 - (460 * t as u32) / 1024));
                (square(self.ph) + tri(self.ph)) / 2 * fall / 1024 * 5
            }
            Sfx::Thud => {
                self.ph = self.ph.wrapping_add(step(130 - (70 * t as u32) / 1024));
                let n = if i < 240 { noise / 2 } else { 0 };
                (tri(self.ph) + n) * fall / 1024 * 7
            }
            Sfx::Crash => {
                // Noise, a little dulled, falling fast.
                self.lp += (noise - self.lp) * 3 / 4;
                self.lp * fall / 1024 * fall / 1024 * 7
            }
            Sfx::Boom => {
                self.lp += (noise - self.lp) / 6;
                self.ph = self.ph.wrapping_add(step(55));
                (self.lp * 3 + tri(self.ph)) * fall / 1024 * fall / 1024 * 3
            }
            Sfx::Hurt => {
                let wob = if (i / 600) % 2 == 0 { 180 } else { 150 };
                self.ph = self.ph.wrapping_add(step(wob));
                square(self.ph) * fall / 1024 * 4
            }
            Sfx::Win => {
                // C, E, G, then the high C.
                const NOTES: [u32; 4] = [523, 659, 784, 1047];
                let k = (i * 4 / n).min(3);
                self.ph = self.ph.wrapping_add(step(NOTES[k]));
                let inside = (i % (n / 4)) as i32 * 1024 / (n / 4) as i32;
                tri(self.ph) * (1024 - inside / 2) / 1024 * 6
            }
            Sfx::Award => {
                let hz = if i < n / 2 { 880 } else { 1319 };
                self.ph = self.ph.wrapping_add(step(hz));
                let inside = (i % (n / 2)) as i32 * 1024 / (n / 2) as i32;
                tri(self.ph) * (1024 - inside * 3 / 4) / 1024 * 6
            }
        };
        v * rise / 1024
    }

    fn done(&self) -> bool {
        self.age >= self.sfx.samples()
    }
}

/// A quarter of a sine, 0 to 90 degrees in 16 steps, in 1/1024.
const QSIN: [i32; 17] = [0, 100, 200, 297, 392, 483, 569, 650, 724, 792, 851, 903, 946, 980, 1004, 1019, 1024];

/// sin of `a` quarter turns in 1/1024 (`a` 0 to 1024).
fn qsin(a: i32) -> i32 {
    let a = a.clamp(0, 1024);
    let k = (a / 64) as usize;
    let f = a % 64;
    if k >= 16 {
        return 1024;
    }
    QSIN[k] + (QSIN[k + 1] - QSIN[k]) * f / 64
}

fn isqrt(v: u64) -> u64 {
    if v == 0 {
        return 0;
    }
    let mut x = v;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + v / x) / 2;
    }
    x
}

/// What each ear gets from one sound: loudness in 1/1024, the delay in
/// samples and how much the far ear is dulled (1024 none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ears {
    pub left: i32,
    pub right: i32,
    /// Positive: the left ear hears it later; negative: the right.
    pub delay: i32,
    pub dull: i32,
}

/// The mixer and the listener.
pub struct Mixer {
    voices: [Option<Voice>; VOICES],
    pub listener: Place,
    /// The way the listener faces, as a vector on the floor.
    pub facing: (i32, i32),
    pub out: Out,
    /// 0 to 100.
    pub volume: u8,
    /// Inside this distance nothing gets quieter.
    pub near: i32,
    seed: u32,
}

impl Mixer {
    pub fn new(out: Out, volume: u8) -> Mixer {
        Mixer {
            voices: [None; VOICES],
            listener: Place::default(),
            facing: (0, -1),
            out,
            volume: volume.min(100),
            near: 256,
            seed: 0x2126_0001,
        }
    }

    /// What the ears get from a sound at `at`.
    pub fn ears(&self, at: Place) -> Ears {
        let (dx, dy, dz) = (at.x - self.listener.x, at.y - self.listener.y, at.z - self.listener.z);
        let d = isqrt((dx as i64 * dx as i64 + dy as i64 * dy as i64 + dz as i64 * dz as i64) as u64) as i32;
        let (fx, fy) = self.facing;
        let flen = (isqrt((fx as i64 * fx as i64 + fy as i64 * fy as i64) as u64) as i32).max(1);
        // Right is the facing turned a quarter clockwise (screen y down).
        let right = (dx as i64 * -fy as i64 + dy as i64 * fx as i64) / flen as i64;
        let ahead = (dx as i64 * fx as i64 + dy as i64 * fy as i64) / flen as i64;
        // -1024 full left to 1024 full right.
        let mut pan = if d == 0 { 0 } else { (right * 1024 / d.max(1) as i64) as i32 }.clamp(-1024, 1024);
        let gain = if d <= self.near { 1024 } else { self.near * 1024 / d };
        let vol = self.volume as i32 * 1024 / 100;
        let mut dull = 1024;
        let mut delay = 0;
        match self.out {
            Out::Off => return Ears { left: 0, right: 0, delay: 0, dull: 1024 },
            Out::Speakers => pan = pan * 3 / 4,
            Out::Headphones => {
                delay = pan * ITD_MAX as i32 / 1024;
                dull = 1024 - pan.abs() * 5 / 8;
                if ahead < 0 && d > 0 {
                    dull = dull * 3 / 4;
                }
            }
        }
        // Equal power: the angle from full left (0) to full right (1024).
        let a = (pan + 1024) / 2;
        let mut l = qsin(1024 - a);
        let mut r = qsin(a);
        if self.out == Out::Headphones {
            // The head's shadow: the far ear a little quieter still.
            if pan > 0 {
                l = l * (1024 - pan / 4) / 1024;
            } else {
                r = r * (1024 + pan / 4) / 1024;
            }
        }
        let g = gain * vol / 1024;
        Ears { left: l * g / 1024, right: r * g / 1024, delay, dull }
    }

    /// Starts a sound; false when sound is off. When every voice is busy
    /// the oldest one gives way.
    pub fn play(&mut self, sfx: Sfx, at: Place) -> bool {
        if self.out == Out::Off || self.volume == 0 {
            return false;
        }
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let v = Voice { sfx, at, age: 0, ph: 0, rng: self.seed | 1, lp: 0 };
        let slot = match self.voices.iter().position(|v| v.is_none()) {
            Some(k) => k,
            None => {
                let mut old = 0;
                for (k, w) in self.voices.iter().enumerate() {
                    if w.map_or(0, |w| w.age) > self.voices[old].map_or(0, |w| w.age) {
                        old = k;
                    }
                }
                old
            }
        };
        self.voices[slot] = Some(v);
        true
    }

    /// Sounds still playing.
    pub fn active(&self) -> usize {
        self.voices.iter().flatten().filter(|v| !v.done()).count()
    }

    /// Moves time on by `frames` samples (the program's clock).
    pub fn advance(&mut self, frames: usize) {
        for slot in self.voices.iter_mut() {
            if let Some(v) = slot {
                v.age += frames;
                if v.done() {
                    *slot = None;
                }
            }
        }
    }

    /// Writes the mix from now on into `out` (left, right, left, ...),
    /// until every sound has ended or `out` is full; returns the frames
    /// written. Time does not move (that is `advance`).
    pub fn render(&self, out: &mut [i16]) -> usize {
        let frames = (out.len() / 2).min(MAX_FRAMES);
        let mut need = 0;
        for v in self.voices.iter().flatten() {
            need = need.max(v.sfx.samples().saturating_sub(v.age) + ITD_MAX);
        }
        let frames = frames.min(need);
        out[..2 * frames].fill(0);
        for v in self.voices.iter().flatten() {
            let mut v = *v;
            if v.done() {
                continue;
            }
            // Catch the voice's sound up to where it is (its noise and
            // phase follow from the start).
            let skip = v.age;
            v.age = 0;
            for _ in 0..skip {
                v.next();
            }
            let e = self.ears(v.at);
            let (dl, dr) = if e.delay > 0 { (e.delay as usize, 0) } else { (0, (-e.delay) as usize) };
            let mut lp = 0i32;
            for i in 0..frames {
                if v.done() {
                    break;
                }
                let s = v.next();
                // The far ear's dull copy (one-pole low-pass).
                lp += (s - lp) * e.dull / 1024;
                let (sl, sr) = if e.delay > 0 {
                    (lp, s)
                } else if e.delay < 0 {
                    (s, lp)
                } else {
                    (s, s)
                };
                if i + dl < frames {
                    let o = &mut out[2 * (i + dl)];
                    *o = o.saturating_add((sl * e.left / 1024).clamp(-32767, 32767) as i16);
                }
                if i + dr < frames {
                    let o = &mut out[2 * (i + dr) + 1];
                    *o = o.saturating_add((sr * e.right / 1024).clamp(-32767, 32767) as i16);
                }
            }
        }
        frames
    }
}

/// The test for `GAMESOUND TEST`: a zap on the left, one in front and one
/// on the right, 0.25 s apart; returns the frames written.
pub fn demo(out: Out, volume: u8, buf: &mut [i16]) -> usize {
    let frames = (buf.len() / 2).min(MAX_FRAMES).min(RATE as usize * 9 / 10);
    buf[..2 * frames].fill(0);
    let gap = RATE as usize / 4;
    let mut tmp = [0i16; 2 * (RATE as usize / 4 + ITD_MAX)];
    for (k, x) in [-300, 0, 300].into_iter().enumerate() {
        let mut one = Mixer::new(out, volume);
        one.play(Sfx::Zap, Place::new(x, -120, 0));
        let n = one.render(&mut tmp);
        let at = k * gap;
        for i in 0..n {
            if at + i < frames {
                buf[2 * (at + i)] = buf[2 * (at + i)].saturating_add(tmp[2 * i]);
                buf[2 * (at + i) + 1] = buf[2 * (at + i) + 1].saturating_add(tmp[2 * i + 1]);
            }
        }
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    fn energy(buf: &[i16], ch: usize, a: usize, b: usize) -> i64 {
        (a..b).map(|i| (buf[2 * i + ch] as i64).abs()).sum()
    }

    #[test]
    fn left_is_left_and_right_is_right() {
        for out in [Out::Speakers, Out::Headphones] {
            let m = Mixer::new(out, 100);
            let l = m.ears(Place::new(-1000, 0, 0));
            let r = m.ears(Place::new(1000, 0, 0));
            let c = m.ears(Place::new(0, -1000, 0));
            assert!(l.left > 2 * l.right, "{out:?} left {l:?}");
            assert!(r.right > 2 * r.left, "{out:?} right {r:?}");
            assert!((c.left - c.right).abs() < 20, "{out:?} front {c:?}");
        }
    }

    #[test]
    fn farther_is_quieter_and_power_stays_across() {
        let m = Mixer::new(Out::Speakers, 100);
        let near = m.ears(Place::new(0, -200, 0));
        let far = m.ears(Place::new(0, -2000, 0));
        assert!(far.left * 5 < near.left);
        // Equal power: l² + r² about the same from left to right.
        let p = |e: Ears| e.left * e.left + e.right * e.right;
        let a = p(m.ears(Place::new(-180, -180, 0)));
        let b = p(m.ears(Place::new(0, -256, 0)));
        assert!((a - b).abs() * 10 < b, "{a} {b}");
    }

    #[test]
    fn headphones_delay_the_far_ear() {
        let m = Mixer::new(Out::Headphones, 100);
        let r = m.ears(Place::new(1000, 0, 0));
        assert_eq!(r.delay, ITD_MAX as i32, "the left ear hears it later");
        assert!(r.dull < 1024);
        let s = Mixer::new(Out::Speakers, 100).ears(Place::new(1000, 0, 0));
        assert_eq!((s.delay, s.dull), (0, 1024), "speakers: no head model");
    }

    #[test]
    fn the_mix_holds_every_sound_and_stops_when_they_end() {
        let mut m = Mixer::new(Out::Speakers, 80);
        assert!(m.play(Sfx::Boom, Place::new(-500, -300, 0)));
        assert!(m.play(Sfx::Zap, Place::new(500, -300, 0)));
        assert_eq!(m.active(), 2);
        let mut buf = [0i16; 2 * MAX_FRAMES];
        let n = m.render(&mut buf);
        assert_eq!(n, Sfx::Boom.samples() + ITD_MAX);
        assert!(energy(&buf, 0, 0, n) > 0 && energy(&buf, 1, 0, n) > 0);
        // The same mix every time.
        let mut again = [0i16; 2 * MAX_FRAMES];
        m.render(&mut again);
        assert!(buf[..2 * n] == again[..2 * n]);
        // After the zap's time the zap is gone and the boom goes on where
        // it was.
        m.advance(Sfx::Zap.samples());
        assert_eq!(m.active(), 1);
        let n2 = m.render(&mut again);
        assert_eq!(n2, Sfx::Boom.samples() - Sfx::Zap.samples() + ITD_MAX);
        assert_eq!(again[200], buf[2 * Sfx::Zap.samples() + 200], "the boom's left side continues");
        m.advance(MAX_FRAMES);
        assert_eq!(m.active(), 0);
        assert_eq!(m.render(&mut again), 0);
    }

    #[test]
    fn off_is_silent_and_every_sound_is_heard() {
        let mut m = Mixer::new(Out::Off, 100);
        assert!(!m.play(Sfx::Zap, Place::default()));
        for s in Sfx::ALL {
            let mut m = Mixer::new(Out::Speakers, 100);
            m.play(s, Place::new(0, -100, 0));
            let mut buf = [0i16; 2 * MAX_FRAMES];
            let n = m.render(&mut buf);
            let peak = buf[..2 * n].iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 1500, "{s:?} peak {peak}");
            assert_eq!(Sfx::parse(s.word()), Some(s));
        }
        assert_eq!(Out::parse("slusalice"), Some(Out::Headphones));
        assert_eq!(Out::parse("OFF"), Some(Out::Off));
    }

    #[test]
    fn the_demo_goes_left_then_right() {
        let mut buf = [0i16; 2 * MAX_FRAMES];
        let n = demo(Out::Speakers, 100, &mut buf);
        let q = RATE as usize / 4;
        assert!(energy(&buf, 0, 0, q) > 2 * energy(&buf, 1, 0, q));
        assert!(energy(&buf, 1, 2 * q, 3 * q) > 2 * energy(&buf, 0, 2 * q, 3 * q));
        assert!(n >= 3 * q);
    }
}
