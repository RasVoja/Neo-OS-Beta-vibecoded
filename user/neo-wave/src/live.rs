//! Effects that are heard while the sound plays (step 1744): up to four of
//! them one after another, each with one knob from 0 to 100. The same code
//! plays the preview and writes the file, so what you hear is what you get.
//!
//! End user: pick *Less hiss* or *Echo*, turn the knob while it plays.
//! Power user: a chain is a line of text, `hiss 40, bass 70, loud 30`.
//!
//! Whole numbers in the loop; `f64` only when a knob turns. The filters are
//! the usual second-order ones of Robert Bristow-Johnson's public cookbook
//! (1990s); the room is four combs and two all-passes after Manfred
//! Schroeder (1962).

use crate::maths::{cos, db, sin};

pub type Frame = [i32; 2];

/// The groups of the panel, by what the user wants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    Clean,
    Loudness,
    Shape,
    Space,
    Fun,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fx {
    Hiss,
    Hum,
    Rumble,
    Gate,
    Louder,
    Even,
    Bass,
    Voice,
    Treble,
    Phone,
    Echo,
    Room,
    Wide,
    Mono,
    Robot,
    Tape,
}

pub const ALL: [Fx; 16] = [
    Fx::Hiss,
    Fx::Hum,
    Fx::Rumble,
    Fx::Gate,
    Fx::Louder,
    Fx::Even,
    Fx::Bass,
    Fx::Voice,
    Fx::Treble,
    Fx::Phone,
    Fx::Echo,
    Fx::Room,
    Fx::Wide,
    Fx::Mono,
    Fx::Robot,
    Fx::Tape,
];

impl Fx {
    /// Its word in a chain, its name in Serbian and English, its group and
    /// where the knob stands at first.
    pub fn about(self) -> (&'static str, (&'static str, &'static str), Job, u8) {
        match self {
            Fx::Hiss => ("hiss", ("Manje šuma trake", "Less tape hiss"), Job::Clean, 50),
            Fx::Hum => ("hum", ("Bez zujanja 50 Hz", "No 50 Hz hum"), Job::Clean, 60),
            Fx::Rumble => ("rumble", ("Bez tutnjave", "No rumble"), Job::Clean, 40),
            Fx::Gate => ("gate", ("Tišina u pauzama", "Quiet pauses"), Job::Clean, 30),
            Fx::Louder => ("louder", ("Glasnije, bez pucanja", "Louder, no clipping"), Job::Loudness, 50),
            Fx::Even => ("even", ("Ujednačena jačina", "Even loudness"), Job::Loudness, 50),
            Fx::Bass => ("bass", ("Bas", "Bass"), Job::Shape, 65),
            Fx::Voice => ("voice", ("Jasniji govor", "Clearer voice"), Job::Shape, 60),
            Fx::Treble => ("treble", ("Visoki tonovi", "Treble"), Job::Shape, 65),
            Fx::Phone => ("phone", ("Kao telefon", "As a telephone"), Job::Shape, 70),
            Fx::Echo => ("echo", ("Odjek", "Echo"), Job::Space, 40),
            Fx::Room => ("room", ("Prostorija", "A room"), Job::Space, 40),
            Fx::Wide => ("wide", ("Širi stereo", "Wider stereo"), Job::Space, 40),
            Fx::Mono => ("mono", ("U jedan kanal", "To one channel"), Job::Space, 100),
            Fx::Robot => ("robot", ("Robot", "Robot"), Job::Fun, 40),
            Fx::Tape => ("tape", ("Stara kaseta", "An old cassette"), Job::Fun, 50),
        }
    }
    pub fn parse(w: &str) -> Option<Fx> {
        ALL.iter().copied().find(|f| f.about().0.eq_ignore_ascii_case(w))
    }
}

/// The most effects in a row.
pub const ROW: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chain {
    pub fx: [(Fx, u8); ROW],
    pub n: u8,
}

impl Chain {
    pub const NONE: Chain = Chain { fx: [(Fx::Hiss, 0); ROW], n: 0 };
    pub fn all(&self) -> &[(Fx, u8)] {
        &self.fx[..self.n as usize]
    }
    pub fn add(&mut self, f: Fx, v: u8) -> bool {
        if let Some(x) = self.fx[..self.n as usize].iter_mut().find(|x| x.0 == f) {
            x.1 = v.min(100);
            return true;
        }
        if self.n as usize == ROW {
            return false;
        }
        self.fx[self.n as usize] = (f, v.min(100));
        self.n += 1;
        true
    }
    pub fn take_off(&mut self, k: usize) {
        if k < self.n as usize {
            self.fx.copy_within(k + 1..self.n as usize, k);
            self.n -= 1;
        }
    }
    /// `hiss 40, bass 70`; None when a word is no effect.
    pub fn parse(t: &str) -> Option<Chain> {
        let mut c = Chain::NONE;
        for p in t.split(',').filter(|p| !p.trim().is_empty()) {
            let mut w = p.split_whitespace();
            let f = Fx::parse(w.next()?)?;
            let v = match w.next() {
                Some(v) => v.parse::<u8>().ok().filter(|v| *v <= 100)?,
                None => f.about().3,
            };
            if !c.add(f, v) {
                return None;
            }
        }
        Some(c)
    }
}

impl core::fmt::Display for Chain {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        for (k, (x, v)) in self.all().iter().enumerate() {
            write!(f, "{}{} {}", if k > 0 { ", " } else { "" }, x.about().0, v)?;
        }
        Ok(())
    }
}

/// A second-order filter, its numbers times 2^28.
#[derive(Clone, Copy)]
struct Biquad {
    k: [i64; 5],
    /// x1 x2 y1 y2 of both sides; the y with 8 more bits.
    z: [[i64; 4]; 2],
}

const ONE: f64 = (1u64 << 28) as f64;

impl Biquad {
    const NONE: Biquad = Biquad { k: [1 << 28, 0, 0, 0, 0], z: [[0; 4]; 2] };

    fn set(&mut self, b: [f64; 3], a: [f64; 3]) {
        let q = |v: f64| (v / a[0] * ONE) as i64;
        self.k = [q(b[0]), q(b[1]), q(b[2]), q(a[1]), q(a[2])];
    }
    fn angle(hz: f64, rate: u32) -> (f64, f64) {
        let w = 2.0 * core::f64::consts::PI * hz.min(rate as f64 * 0.45) / rate as f64;
        (sin(w), cos(w))
    }
    fn low(&mut self, hz: f64, rate: u32) {
        let (s, c) = Biquad::angle(hz, rate);
        let al = s / 1.414;
        self.set([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    fn high(&mut self, hz: f64, rate: u32) {
        let (s, c) = Biquad::angle(hz, rate);
        let al = s / 1.414;
        self.set([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    fn notch(&mut self, hz: f64, q: f64, rate: u32) {
        let (s, c) = Biquad::angle(hz, rate);
        let al = s / (2.0 * q);
        self.set([1.0, -2.0 * c, 1.0], [1.0 + al, -2.0 * c, 1.0 - al]);
    }
    /// A hill or a valley of `gain` dB around `hz`.
    fn peak(&mut self, hz: f64, q: f64, gain: f64, rate: u32) {
        let (s, c) = Biquad::angle(hz, rate);
        let (al, a) = (s / (2.0 * q), db(gain / 2.0));
        self.set([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]);
    }
    /// Everything under (`bass`) or over `hz` by `gain` dB.
    fn shelf(&mut self, bass: bool, hz: f64, gain: f64, rate: u32) {
        let (s, c) = Biquad::angle(hz, rate);
        let a = db(gain / 2.0);
        let r = 2.0 * db(gain / 4.0) * s / 1.414;
        let c = if bass { c } else { -c };
        let (p, m) = (a + 1.0, a - 1.0);
        let t = if bass { 1.0 } else { -1.0 };
        self.set(
            [a * (p - m * c + r), t * 2.0 * a * (m - p * c), a * (p - m * c - r)],
            [p + m * c + r, t * -2.0 * (m + p * c), p + m * c - r],
        );
    }

    fn go(&mut self, side: usize, v: i32) -> i32 {
        let z = &mut self.z[side];
        let (k, x) = (&self.k, (v as i64) << 4);
        let y =
            (k[0] * (x >> 4) + k[1] * (z[0] >> 4) + k[2] * (z[1] >> 4) - k[3] * (z[2] >> 4) - k[4] * (z[3] >> 4)) >> 24;
        *z = [x, z[0], y, z[2]];
        clamp(y >> 4)
    }
}

fn clamp(v: i64) -> i32 {
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// A soft ceiling: over 7/8 of full it bends, and never goes past full.
fn soft(v: i64) -> i32 {
    const FULL: i64 = i32::MAX as i64;
    const KNEE: i64 = FULL / 8 * 7;
    let a = v.abs();
    if a <= KNEE {
        return v as i32;
    }
    let over = a - KNEE;
    let room = FULL - KNEE;
    // over * room / (over + room) goes to room and never past it.
    let y = KNEE + (over as i128 * room as i128 / (over + room) as i128) as i64;
    (if v < 0 { -y } else { y }) as i32
}

/// The longest echo, in frames (half a second at 96 kHz).
const TAPE: usize = 48_000;
/// The room's combs and all-passes, in frames at 44.1 kHz.
const COMBS: [usize; 4] = [1557, 1617, 1491, 1422];
const PASSES: [usize; 2] = [225, 556];
const WALLS: usize = 2 * 1620 * 4;

/// The effects at work; one of them is enough for a program.
pub struct Live {
    chain: Chain,
    rate: u32,
    f: [[Biquad; 3]; ROW],
    env: [i64; ROW],
    gain: [i64; ROW],
    turn: u32,
    at: usize,
    tape: [[i16; 2]; TAPE],
    walls: [i32; WALLS],
    damp: [i32; 4],
    /// How loud the last piece was before and after, for the panel.
    pub levels: [u32; 2],
}

impl Live {
    pub const fn new() -> Live {
        Live {
            chain: Chain::NONE,
            rate: 0,
            f: [[Biquad::NONE; 3]; ROW],
            env: [0; ROW],
            gain: [1 << 16; ROW],
            turn: 0,
            at: 0,
            tape: [[0; 2]; TAPE],
            walls: [0; WALLS],
            damp: [0; 4],
            levels: [0; 2],
        }
    }

    /// Forgets what sounded: no echo of another place.
    pub fn quiet(&mut self) {
        for f in self.f.iter_mut().flatten() {
            f.z = [[0; 4]; 2];
        }
        self.env = [0; ROW];
        self.gain = [1 << 16; ROW];
        self.tape.fill([0; 2]);
        self.walls.fill(0);
        self.damp = [0; 4];
        self.at = 0;
    }

    fn tune(&mut self, chain: &Chain, rate: u32) {
        if *chain == self.chain && rate == self.rate {
            return;
        }
        // A knob that turns keeps what sounds; another effect does not.
        let same = chain.n == self.chain.n && chain.all().iter().zip(self.chain.all()).all(|(a, b)| a.0 == b.0);
        if !same || rate != self.rate {
            self.quiet();
        }
        (self.chain, self.rate) = (*chain, rate);
        for (k, &(fx, v)) in chain.all().iter().enumerate() {
            let f = &mut self.f[k];
            let v = v as f64;
            match fx {
                // From 15 kHz down to 4 kHz, and the air above it lower.
                Fx::Hiss => {
                    f[0].shelf(false, 9_000.0 - v * 50.0, -v * 0.24, rate);
                    f[1].low(15_000.0 - v * 80.0, rate);
                }
                Fx::Hum => {
                    for (j, x) in f.iter_mut().enumerate() {
                        x.notch(50.0 * (j as f64 * 1.0 + 1.0), 30.0 - v * 0.26, rate);
                    }
                }
                Fx::Rumble => f[0].high(20.0 + v * 1.6, rate),
                Fx::Bass => f[0].shelf(true, 160.0, (v - 50.0) * 0.3, rate),
                Fx::Treble => f[0].shelf(false, 5_000.0, (v - 50.0) * 0.3, rate),
                Fx::Voice => {
                    f[0].high(80.0, rate);
                    f[1].peak(280.0, 1.0, -v * 0.05, rate);
                    f[2].peak(3_200.0, 0.9, v * 0.09, rate);
                }
                Fx::Phone => {
                    f[0].high(200.0 + v * 2.5, rate);
                    f[1].low(8_000.0 - v * 52.0, rate);
                    f[2].peak(1_600.0, 1.2, v * 0.08, rate);
                }
                Fx::Tape => {
                    f[0].high(30.0 + v * 0.7, rate);
                    f[1].low(15_000.0 - v * 90.0, rate);
                }
                _ => {}
            }
        }
    }

    /// Plays the chain over `s`, at `rate` frames a second.
    pub fn run(&mut self, chain: &Chain, rate: u32, s: &mut [Frame]) {
        let rate = rate.max(8_000);
        self.tune(chain, rate);
        self.levels[0] = top(s);
        for k in 0..chain.n as usize {
            let (fx, v) = chain.fx[k];
            self.one(k, fx, v as i64, s);
        }
        self.levels[1] = top(s);
    }

    fn one(&mut self, k: usize, fx: Fx, v: i64, s: &mut [Frame]) {
        let filters = match fx {
            Fx::Hiss | Fx::Tape => 2,
            Fx::Hum | Fx::Voice | Fx::Phone => 3,
            Fx::Rumble | Fx::Bass | Fx::Treble => 1,
            _ => 0,
        };
        for f in &mut self.f[k][..filters] {
            for x in s.iter_mut() {
                *x = [f.go(0, x[0]), f.go(1, x[1])];
            }
        }
        let rate = self.rate as usize;
        // How fast the loudness is followed: 5 ms up, 250 ms down.
        let (up, down) = ((rate / 200).max(1) as i64, (rate / 4).max(1) as i64);
        match fx {
            Fx::Louder => {
                // 1x to 8x.
                let g = 1000 + 70 * v;
                for x in s.iter_mut() {
                    *x = x.map(|a| soft(a as i64 * g / 1000));
                }
            }
            Fx::Gate | Fx::Even => {
                let floor = (1i64 << 31) * (v + 2) / 2000;
                for x in s.iter_mut() {
                    let a = (x[0] as i64).abs().max((x[1] as i64).abs());
                    let e = &mut self.env[k];
                    *e += (a - *e) / if a > *e { up } else { down };
                    let want = if fx == Fx::Gate {
                        if *e > floor {
                            1 << 16
                        } else {
                            // Down to a fiftieth, not to nothing.
                            1 << 10
                        }
                    } else {
                        // Towards a quarter of full; pauses are not raised.
                        let aim = 1i64 << 29;
                        if *e < 1 << 23 {
                            1 << 16
                        } else {
                            let w = ((aim << 16) / *e).clamp(1 << 13, 1 << 19);
                            (1 << 16) + (w - (1 << 16)) * v / 100
                        }
                    };
                    let g = &mut self.gain[k];
                    *g += (want - *g) / if want > *g && fx == Fx::Gate { up } else { down / 4 + 1 };
                    *x = x.map(|a| soft(a as i64 * *g >> 16));
                }
            }
            Fx::Echo => {
                // 0.12 to 0.5 s, and as loud as the knob says.
                let len = (rate * (120 + 4 * v as usize) / 1000).clamp(1, TAPE);
                let back = 20 + v * 4 / 10;
                for x in s.iter_mut() {
                    self.at %= len;
                    let t = &mut self.tape[self.at];
                    for side in 0..2 {
                        let y = x[side] as i64 + ((t[side] as i64) << 16) * back / 100;
                        x[side] = soft(y);
                        t[side] = (x[side] >> 16) as i16;
                    }
                    self.at += 1;
                }
            }
            Fx::Room => {
                let wet = 10 + v / 2;
                let back = 700 + v * 2;
                for x in s.iter_mut() {
                    self.at = self.at.wrapping_add(1);
                    let dry = (x[0] as i64 + x[1] as i64) / 16;
                    let mut sum = 0i64;
                    let mut base = 0;
                    for (j, len) in COMBS.iter().enumerate() {
                        let p = &mut self.walls[base + self.at % len];
                        let y = *p;
                        // A wall takes the high tones first.
                        self.damp[j] = ((self.damp[j] as i64 * 3 + y as i64 * 7) / 10) as i32;
                        *p = clamp(dry + self.damp[j] as i64 * back / 1000);
                        sum += if j % 2 == 0 { y as i64 } else { -(y as i64) };
                        base += 1620;
                    }
                    for len in PASSES {
                        let p = &mut self.walls[base + self.at % len];
                        let y = *p as i64;
                        let inn = clamp(sum + y / 2);
                        *p = inn;
                        sum = y - inn as i64 / 2;
                        base += 1620;
                    }
                    let w = sum * wet / 25;
                    *x = [soft(x[0] as i64 + w), soft(x[1] as i64 + w * 7 / 8)];
                }
            }
            Fx::Wide | Fx::Mono => {
                // The sides apart from the middle, more or less of them.
                let g = if fx == Fx::Wide { 100 + v * 3 / 2 } else { 100 - v };
                for x in s.iter_mut() {
                    let (m, d) = ((x[0] as i64 + x[1] as i64) / 2, (x[0] as i64 - x[1] as i64) / 2);
                    *x = [soft(m + d * g / 100), soft(m - d * g / 100)];
                }
            }
            Fx::Robot => {
                // Every tone times one of 30 to 130 Hz, a triangle.
                let step = ((30 + v as u64) << 32) / self.rate as u64;
                for x in s.iter_mut() {
                    self.turn = self.turn.wrapping_add(step as u32);
                    let t = (self.turn >> 15) as i64;
                    let w = (if t < 1 << 16 { t } else { (1 << 17) - t }) - (1 << 15);
                    *x = x.map(|a| clamp(a as i64 * w >> 14));
                }
            }
            Fx::Tape => {
                // A little noise of its own, and a bend at the top.
                let mut r = self.turn | 1;
                for x in s.iter_mut() {
                    *x = x.map(|a| {
                        r ^= r << 13;
                        r ^= r >> 17;
                        r ^= r << 5;
                        soft(a as i64 * 5 / 4 + (r as i32 >> 10) as i64 * v / 25)
                    });
                }
                self.turn = r;
            }
            _ => {}
        }
    }
}

/// The loudest sample, 0 to 1000.
fn top(s: &[Frame]) -> u32 {
    let m = s.iter().flatten().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    (m as u64 * 1000 >> 31) as u32
}

/// How loud a sound is to the ear, as broadcasters measure it (ITU-R
/// BS.1770, near enough to set a podcast): a lift over 1.7 kHz, nothing
/// under 38 Hz, then the energy of pieces of 0.4 s.
pub struct Loud {
    f: [Biquad; 2],
    sum: u64,
    n: u32,
    block: u32,
}

impl Loud {
    pub fn new(rate: u32) -> Loud {
        let mut f = [Biquad::NONE; 2];
        f[0].shelf(false, 1_681.0, 4.0, rate);
        f[1].high(38.0, rate);
        Loud { f, sum: 0, n: 0, block: (rate * 2 / 5).max(1) }
    }
    /// Hears `s`; `give` gets the energy of each piece that is complete
    /// (both sides together, full scale is 2^32).
    pub fn push(&mut self, s: &[Frame], give: &mut dyn FnMut(u64)) {
        for x in s {
            for side in 0..2 {
                let a = self.f[0].go(side, x[side] / 2);
                let y = (self.f[1].go(side, a) >> 7) as i64;
                self.sum += (y * y) as u64 >> 2;
            }
            self.n += 1;
            if self.n == self.block {
                // y is 2^23 for full scale.
                give((self.sum / self.n as u64) >> 12);
                (self.sum, self.n) = (0, 0);
            }
        }
    }
    /// The energy that counts: quiet pieces (under -70) and those 10 under
    /// the rest are left out.
    pub fn whole(pieces: &[u64]) -> u64 {
        // -70 LUFS of 2^32.
        let mean = |least: u64| {
            let (mut s, mut n) = (0u64, 0u64);
            for &p in pieces.iter().filter(|p| **p > least) {
                s += p;
                n += 1;
            }
            s / n.max(1)
        };
        mean(mean(503) / 10)
    }
    /// What to multiply by, in thousandths, to get to `lufs` (-16 for a
    /// podcast, -23 for the radio).
    pub fn gain(energy: u64, lufs: f64) -> u32 {
        // LUFS = -0.691 + 10 log of the energy.
        let a = db(lufs + 0.691);
        let want = (a * a * 4_294_967_296.0) as u64;
        isqrt((want as u128 * 1_000_000 / energy.max(1) as u128) as u64) as u32
    }
}

fn isqrt(v: u64) -> u64 {
    let (mut lo, mut hi) = (0u64, 1 << 32);
    while lo + 1 < hi {
        let m = (lo + hi) / 2;
        if m * m <= v {
            lo = m;
        } else {
            hi = m;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::{boxed::Box, string::ToString, vec::Vec};

    const RATE: u32 = 48_000;
    fn live() -> Box<Live> {
        Box::new(Live::new())
    }
    fn tone(hz: f64, loud: f64, n: usize) -> Vec<Frame> {
        (0..n)
            .map(|k| {
                let v = (k as f64 * hz * 6.2831853 / RATE as f64).sin() * loud * 2147483647.0;
                [v as i32; 2]
            })
            .collect()
    }
    /// The loudest of the second half, when a filter has settled.
    fn after(chain: &str, mut s: Vec<Frame>) -> f64 {
        let c = Chain::parse(chain).unwrap();
        let mut l = live();
        for p in s.chunks_mut(700) {
            l.run(&c, RATE, p);
        }
        let n = s.len() / 2;
        s[n..].iter().map(|f| (f[0] as f64 / 2147483648.0).abs()).fold(0.0, f64::max)
    }

    #[test]
    fn filters_do_what_they_say() {
        assert!(after("hum 60", tone(50.0, 0.3, 96_000)) < 0.03);
        assert!(after("hum 60", tone(1000.0, 0.3, 48_000)) > 0.28);
        assert!(after("hiss 80", tone(12_000.0, 0.3, 48_000)) < 0.08);
        assert!(after("hiss 80", tone(500.0, 0.3, 48_000)) > 0.27);
        assert!(after("rumble 50", tone(20.0, 0.3, 96_000)) < 0.05);
        assert!(after("bass 100", tone(40.0, 0.1, 96_000)) > 0.4);
        assert!(after("bass 50", tone(40.0, 0.1, 96_000)) < 0.11);
        assert!(after("treble 0", tone(15_000.0, 0.4, 48_000)) < 0.1);
        assert!(after("phone 70", tone(60.0, 0.4, 96_000)) < 0.05);
    }

    #[test]
    fn loudness() {
        assert!(after("louder 100", tone(440.0, 0.9, 20_000)) <= 1.0);
        assert!(after("louder 50", tone(440.0, 0.1, 20_000)) > 0.44);
        assert!(after("gate 50", tone(440.0, 0.01, 96_000)) < 0.002);
        assert!(after("gate 30", tone(440.0, 0.3, 96_000)) > 0.29);
        let (quiet, loud) = (after("even 80", tone(440.0, 0.05, 192_000)), after("even 80", tone(440.0, 0.9, 192_000)));
        assert!(loud / quiet < 4.0 && quiet > 0.15, "{quiet} {loud}");
    }

    #[test]
    fn echo_and_room_ring_and_end() {
        for (c, most) in [("echo 50", 12), ("room 100", 12)] {
            let c = Chain::parse(c).unwrap();
            let mut l = live();
            let mut s = tone(440.0, 0.8, 4800);
            l.run(&c, RATE, &mut s);
            let mut rang = 0;
            for sec in 0..most {
                let mut z = std::vec![[0; 2]; RATE as usize];
                l.run(&c, RATE, &mut z);
                if sec == 0 {
                    rang = l.levels[1];
                }
            }
            assert!(rang > 20 && l.levels[1] < 5, "{rang} {}", l.levels[1]);
        }
    }

    #[test]
    fn chain_text() {
        let c = Chain::parse("hiss 40, BASS 70,echo").unwrap();
        assert_eq!(c.to_string(), "hiss 40, bass 70, echo 40");
        assert_eq!(Chain::parse(&c.to_string()), Some(c));
        assert!(Chain::parse("nothing 3").is_none() && Chain::parse("bass 200").is_none());
        assert!(Chain::parse("bass, treble, echo, room, robot").is_none());
        // Nothing breaks at the ends of the knob or at a strange rate.
        for f in ALL {
            for v in [0, 100] {
                let mut l = live();
                let mut c = Chain::NONE;
                c.add(f, v);
                for r in [8_000, 44_100, 192_000] {
                    l.run(&c, r, &mut tone(900.0, 1.0, 3000));
                }
            }
        }
    }

    /// A tone of 1 kHz on both sides at -20 dB is -20 LUFS (about).
    #[test]
    fn loudness_as_on_the_radio() {
        let mut l = Loud::new(48_000);
        let mut pieces = Vec::new();
        for k in 0..60 {
            let s: Vec<Frame> = (0..4800)
                .map(|i| {
                    let t = (k * 4800 + i) as f64 / 48_000.0;
                    [((t * 6283.185).sin() * 214_748_364.0) as i32; 2]
                })
                .collect();
            l.push(&s, &mut |e| pieces.push(e));
        }
        let e = Loud::whole(&pieces);
        let g = Loud::gain(e, -16.0);
        // 4 dB up is 1.585 times.
        assert!((1480..1690).contains(&g), "{g}");
    }
}
