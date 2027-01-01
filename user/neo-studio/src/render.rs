//! The sound of a song: voices, a filter and an echo per track, volume,
//! pan and the master. Made piece by piece, so a song of any length needs
//! no more memory than this.

use crate::{Note, Song, NONE, TRACKS};

/// Voices at once.
const VOICES: usize = 32;
/// The echo's longest delay in samples.
const ECHO: usize = 24_000;

/// What to play.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Play {
    /// The song from this bar to its end.
    Song(usize),
    /// Bar `bar` over and over, `track` with this pattern in it.
    Loop { bar: usize, track: usize, pattern: u8 },
}

#[derive(Clone, Copy)]
struct Voice {
    track: u8,
    sound: u8,
    key: u8,
    /// Samples since the start; `hold` is where the note is let go.
    k: u32,
    hold: u32,
    hz: f32,
    amp: f32,
    phase: f32,
    phase2: f32,
    env: f32,
    low: f32,
    band: f32,
    prev: f32,
    noise: u32,
    on: bool,
}

impl Voice {
    const OFF: Voice = Voice {
        track: 0,
        sound: 0,
        key: 0,
        k: 0,
        hold: 0,
        hz: 0.0,
        amp: 0.0,
        phase: 0.0,
        phase2: 0.0,
        env: 0.0,
        low: 0.0,
        band: 0.0,
        prev: 0.0,
        noise: 1,
        on: false,
    };
}

pub struct Render {
    rate: f32,
    play: Play,
    /// Samples made, and the step that starts next (from the beginning).
    pos: u64,
    step: u64,
    voices: [Voice; VOICES],
    echo: [f32; ECHO],
    echo_at: usize,
    /// The low-pass filter's two stages for each track.
    filter: [[f32; 2]; TRACKS],
    /// Samples left for the last sounds, once the song has ended.
    tail: Option<u32>,
    /// The loudest sample of each track since `levels`.
    peak: [f32; TRACKS],
}

/// A sine, near enough (Bhaskara), of a phase in 0..1.
fn sine(p: f32) -> f32 {
    let p = p - (p as i32) as f32;
    let (x, s) = if p < 0.5 { (p * 2.0, 1.0) } else { (p * 2.0 - 1.0, -1.0) };
    let y = x * (1.0 - x);
    s * 16.0 * y / (5.0 - 4.0 * y)
}

fn saw(p: f32) -> f32 {
    2.0 * p - 1.0
}

/// Moves `p` on by `f`, inside 0..1.
fn turn(p: &mut f32, f: f32) -> f32 {
    *p += f;
    if *p >= 1.0 {
        *p -= (*p as i32) as f32;
    }
    *p
}

fn hiss(x: &mut u32) -> f32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x as i32 as f32 / 2_147_483_648.0
}

/// A key's frequency.
pub fn hz(key: u8) -> f32 {
    const OCTAVE: [f32; 12] = [
        8.175_799, 8.661_957, 9.177_024, 9.722_718, 10.300_861, 10.913_382, 11.562_326, 12.249_857, 12.978_272, 13.75,
        14.567_618, 15.433_853,
    ];
    OCTAVE[key as usize % 12] * (1u32 << (key / 12)) as f32
}

/// Loud sounds bend instead of breaking: straight up to 0.7, never over 1.
fn soft(x: f32) -> f32 {
    let a = if x < 0.0 { -x } else { x };
    if a <= 0.7 {
        return x;
    }
    let over = (a - 0.7) / 0.3;
    let y = 0.7 + 0.3 * over / (1.0 + over);
    if x < 0.0 {
        -y
    } else {
        y
    }
}

impl Render {
    pub const NEW: Render = Render {
        rate: 24_000.0,
        play: Play::Song(0),
        pos: 0,
        step: 0,
        voices: [Voice::OFF; VOICES],
        echo: [0.0; ECHO],
        echo_at: 0,
        filter: [[0.0; 2]; TRACKS],
        tail: None,
        peak: [0.0; TRACKS],
    };

    pub fn start(&mut self, play: Play, rate: u32) {
        self.rate = rate as f32;
        self.play = play;
        (self.pos, self.step, self.echo_at, self.tail) = (0, 0, 0, None);
        self.voices.fill(Voice::OFF);
        self.echo.fill(0.0);
        self.filter = [[0.0; 2]; TRACKS];
        self.peak = [0.0; TRACKS];
    }

    /// Goes on with something else at the next step (the loop's pattern
    /// changed), without a break.
    pub fn change(&mut self, play: Play) {
        self.play = play;
    }

    /// The sample where step `k` begins.
    fn begin(&self, song: &Song, k: u64) -> u64 {
        let one = self.rate as u64 * 15;
        let tempo = song.tempo.clamp(40, 300) as u64;
        let late = if k % 2 == 1 { one * song.swing.min(60) as u64 / 200 } else { 0 };
        (k * one + late) / tempo
    }

    /// Bar and step (from 0) of step `k`.
    fn place(&self, song: &Song, k: u64) -> (usize, u8) {
        let steps = song.steps() as u64;
        let bar = (k / steps) as usize;
        let bar = match self.play {
            Play::Song(from) => from + bar,
            Play::Loop { bar, .. } => bar,
        };
        (bar, (k % steps) as u8)
    }

    /// The bar and step heard after `ms` milliseconds.
    pub fn place_at(&self, song: &Song, ms: u64) -> (usize, u8) {
        self.place(song, ms * song.tempo.clamp(40, 300) as u64 / 15_000)
    }

    /// How loud each track was since the last call, 0 to 100.
    pub fn levels(&mut self) -> [u8; TRACKS] {
        let p = self.peak;
        self.peak = [0.0; TRACKS];
        p.map(|v| (v * 100.0).min(100.0) as u8)
    }

    fn note(&mut self, song: &Song, track: usize, n: &Note) {
        let sound = song.tracks[track].sound;
        // A free voice, else the oldest one.
        let at = self
            .voices
            .iter()
            .position(|v| !v.on)
            .unwrap_or_else(|| (0..VOICES).max_by_key(|&k| self.voices[k].k).unwrap_or(0));
        let step = self.begin(song, 2) / 2;
        let vel = n.vel as f32 / 127.0;
        self.voices[at] = Voice {
            track: track as u8,
            sound,
            key: n.key,
            // Let go a little early, so two notes on one key are two.
            hold: (step * n.len as u64 * 15 / 16) as u32,
            hz: hz(n.key),
            amp: vel,
            env: 1.0,
            noise: 0x9E37_79B9 ^ (self.step as u32 * 31 + n.key as u32) | 1,
            on: true,
            ..Voice::OFF
        };
    }

    /// One sample of voice `v`.
    fn voice(rate: f32, v: &mut Voice) -> f32 {
        let fall = |ms: f32| 1.0 - 1.0 / (ms * rate / 1000.0);
        let t = v.k as f32 / rate;
        let held = v.k < v.hold;
        v.k += 1;
        if v.sound == 0 {
            // The voices of Ritam 8 (`neo-wave.library`), sample by sample.
            let (out, gone) = match v.key {
                0 => {
                    let f = 50.0 + 100.0 * (1.0 - t * 12.0).max(0.0);
                    v.env *= fall(160.0);
                    (sine(turn(&mut v.phase, f / rate)) * v.env, 0.45)
                }
                1 => {
                    let n = hiss(&mut v.noise);
                    let high = n - v.prev;
                    v.prev = n;
                    v.env *= fall(60.0);
                    ((0.45 * sine(turn(&mut v.phase, 185.0 / rate)) + 0.4 * high) * v.env, 0.22)
                }
                2 => {
                    let ms = t * 1000.0;
                    let burst = if ms < 30.0 { 1.0 - (ms % 10.0) / 10.0 } else { 1.0 };
                    if ms >= 30.0 {
                        v.env *= fall(70.0);
                    }
                    let n = hiss(&mut v.noise);
                    v.low += 0.35 * (n - v.low);
                    ((n - v.low) * burst * v.env, 0.25)
                }
                3 | 4 => {
                    v.env *= fall(if v.key == 3 { 15.0 } else { 110.0 });
                    let n = hiss(&mut v.noise);
                    let high = n - v.prev;
                    v.prev = n;
                    (0.3 * high * v.env, if v.key == 3 { 0.06 } else { 0.3 })
                }
                5 => {
                    let f = 110.0 + 60.0 * (1.0 - t * 6.0).max(0.0);
                    v.env *= fall(120.0);
                    (sine(turn(&mut v.phase, f / rate)) * v.env, 0.35)
                }
                6 => {
                    v.env *= fall(8.0);
                    (sine(turn(&mut v.phase, 1700.0 / rate)) * v.env, 0.04)
                }
                _ => {
                    v.env *= fall(80.0);
                    let sq = |p: f32| if p < 0.5 { 0.3 } else { -0.3 };
                    let a = sq(turn(&mut v.phase, 540.0 / rate));
                    ((a + sq(turn(&mut v.phase2, 800.0 / rate))) * v.env, 0.3)
                }
            };
            v.on = t < gone;
            return out * v.amp * 0.8;
        }
        // Tones: how fast they come and go, in milliseconds.
        let (rise, gone) = match v.sound {
            4 => (35.0, 60.0),
            5 => (20.0, 50.0),
            6 => (120.0, 250.0),
            _ => (3.0, 25.0),
        };
        // `prev` is the level here: up while held, down after.
        if held {
            v.prev = (v.prev + 1000.0 / (rise * rate)).min(1.0);
        } else {
            v.prev -= 1000.0 / (gone * rate);
            if v.prev <= 0.0 {
                v.on = false;
                return 0.0;
            }
        }
        let f = v.hz / rate;
        // A low-pass filter whose edge may move.
        let pass = |v: &mut Voice, x: f32, edge: f32, q: f32| {
            let c = (edge / rate * core::f32::consts::TAU).min(0.9);
            v.low += c * v.band;
            let high = x - v.low - q * v.band;
            v.band += c * high;
            v.low
        };
        let out = match v.sound {
            1 => {
                v.env *= fall(160.0);
                let x = saw(turn(&mut v.phase, f));
                0.8 * pass(v, x, 200.0 + 2400.0 * v.env * v.amp, 0.3)
            }
            2 => {
                let p = turn(&mut v.phase, f);
                0.8 * sine(p) + 0.15 * sine(2.0 * p)
            }
            3 => {
                v.env = (v.env * fall(500.0)).max(0.3);
                let x = if turn(&mut v.phase, f) < 0.5 { 0.6 } else { -0.6 };
                pass(v, x, 3500.0, 1.0) * v.env
            }
            4 => {
                // Breath, and a vibrato that comes after a moment.
                let wave = sine(turn(&mut v.phase2, 5.2 / rate)) * 0.006 * (t * 3.0 - 0.6).clamp(0.0, 1.0);
                let p = turn(&mut v.phase, f * (1.0 + wave));
                let breath = hiss(&mut v.noise) * (0.03 + 0.15 * (1.0 - t * 14.0).max(0.0));
                0.6 * sine(p) + 0.14 * sine(2.0 * p) + 0.05 * sine(3.0 * p) + pass(v, breath, 2500.0, 1.0)
            }
            5 => {
                // Two reeds a little apart.
                let a = saw(turn(&mut v.phase, f));
                let b = turn(&mut v.phase2, f * 1.006);
                let x = 0.3 * a + if b < 0.4 { 0.25 } else { -0.17 };
                pass(v, x, 2600.0, 0.9)
            }
            6 => {
                let a = saw(turn(&mut v.phase, f * 0.996));
                let b = saw(turn(&mut v.phase2, f * 1.004));
                pass(v, 0.3 * (a + b), 1800.0, 1.0)
            }
            _ => {
                // A plucked string; a long note is picked again and again.
                let every = (rate * 0.09) as u32;
                if v.k.is_multiple_of(every) && held && v.k + every / 2 < v.hold {
                    v.env = 0.8;
                }
                v.env *= fall(170.0);
                let x = saw(turn(&mut v.phase, f)) + 0.4 * saw(turn(&mut v.phase2, f * 2.003));
                0.5 * pass(v, x, 500.0 + 3500.0 * v.env, 0.7) * v.env
            }
        };
        out * v.amp * v.prev * 0.5
    }

    /// The next sound, left and right. Less than asked at the song's end.
    pub fn make(&mut self, song: &Song, out: &mut [[i16; 2]]) -> usize {
        let steps = song.steps() as u64;
        let end = match self.play {
            Play::Song(from) => song.bars().saturating_sub(from) as u64 * steps,
            Play::Loop { .. } => u64::MAX,
        };
        let mut next = self.begin(song, self.step);
        let end_at = if end == u64::MAX { end } else { self.begin(song, end) };
        let delay = (self.begin(song, 6) / 2).clamp(1, ECHO as u64) as usize;
        // Loudness, left and right of each track, looked at every 64th sample.
        let mut gain = [[0.0f32; 2]; TRACKS];
        let master = song.master.min(100) as f32 / 80.0;
        for (made, frame) in out.iter_mut().enumerate() {
            if self.pos >= end_at && self.tail.is_none() {
                self.tail = Some((self.rate * 1.5) as u32);
            }
            if let Some(left) = self.tail.as_mut() {
                if *left == 0 {
                    return made;
                }
                *left -= 1;
            }
            while self.pos >= next && self.step < end {
                let (bar, at) = self.place(song, self.step);
                for t in 0..song.count() {
                    let p = match self.play {
                        Play::Loop { track, pattern, .. } if track == t => pattern,
                        _ => song.tracks[t].order.get(bar).copied().unwrap_or(NONE),
                    };
                    let Some(p) = song.tracks[t].patterns.get(p as usize) else { continue };
                    for n in p.notes().iter().filter(|n| n.at == at) {
                        self.note(song, t, n);
                    }
                }
                self.step += 1;
                next = self.begin(song, self.step);
            }
            if made % 64 == 0 {
                let whole = self.begin(song, steps * 2) / 2;
                let part = (self.pos % whole.max(1)) as f32 / whole.max(1) as f32;
                let (bar, _) = self.place(song, self.step.saturating_sub(1));
                for (t, g) in gain.iter_mut().enumerate() {
                    let tr = &song.tracks[t];
                    let drive = if matches!(self.play, Play::Loop { .. }) { 1.0 } else { tr.drive(bar, part) };
                    let v = if song.heard(t) { tr.volume.min(100) as f32 / 100.0 * drive } else { 0.0 };
                    let side = tr.pan.clamp(-50, 50) as f32 / 50.0;
                    *g = [v * (1.0 - side).min(1.0), v * (1.0 + side).min(1.0)];
                }
            }
            let mut bus = [0.0f32; TRACKS];
            for v in self.voices.iter_mut().filter(|v| v.on) {
                bus[v.track as usize % TRACKS] += Render::voice(self.rate, v);
            }
            let (mut l, mut r, mut send) = (0.0, 0.0, 0.0);
            for t in 0..song.count() {
                let tr = &song.tracks[t];
                let mut x = bus[t];
                if x == 0.0 && tr.tone >= 100 {
                    continue;
                }
                if tr.tone < 100 {
                    // From 150 Hz up, twice.
                    let c = tr.tone as f32 / 100.0;
                    let c = ((150.0 + 9000.0 * c * c) / self.rate * core::f32::consts::TAU).min(0.95);
                    let f = &mut self.filter[t];
                    f[0] += c * (x - f[0]);
                    f[1] += c * (f[0] - f[1]);
                    x = f[1];
                }
                let [gl, gr] = gain[t];
                l += x * gl;
                r += x * gr;
                send += x * gl.max(gr) * tr.echo.min(100) as f32 / 100.0;
                let a = if x < 0.0 { -x } else { x } * gl.max(gr);
                if a > self.peak[t] {
                    self.peak[t] = a;
                }
            }
            let back = self.echo[(self.echo_at + ECHO - delay) % ECHO];
            self.echo[self.echo_at] = send + back * 0.45;
            self.echo_at = (self.echo_at + 1) % ECHO;
            *frame = [l + back, r + back].map(|x| (soft(x * master) * 32_000.0) as i16);
            self.pos += 1;
        }
        out.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BASS, DRUMS, MELODY};

    fn all(song: &Song, play: Play, rate: u32, most: usize) -> Vec<[i16; 2]> {
        let mut r = Box::new(Render::NEW);
        r.start(play, rate);
        let mut v = Vec::new();
        let mut b = [[0i16; 2]; 777];
        while v.len() < most {
            let n = r.make(song, &mut b);
            v.extend_from_slice(&b[..n]);
            if n < b.len() {
                break;
            }
        }
        v
    }

    fn peak(v: &[[i16; 2]], side: usize) -> i32 {
        v.iter().map(|f| (f[side] as i32).abs()).max().unwrap_or(0)
    }

    #[test]
    fn the_demo_plays_to_its_end() {
        let mut s = Song::fresh();
        s.demo();
        let v = all(&s, Play::Song(0), 24_000, usize::MAX);
        let want = s.ms() * 24 + 36_000;
        assert!((v.len() as i64 - want as i64).abs() < 100, "{} {}", v.len(), want);
        let p = peak(&v, 0);
        assert!((9_000..32_001).contains(&p), "{p}");
        // The last quarter of a second is quiet: nothing is cut off.
        assert!(peak(&v[v.len() - 6_000..], 0) < 700, "{}", peak(&v[v.len() - 6_000..], 0));
        // In pieces or whole, the same length at another rate.
        let w = all(&s, Play::Song(4), 48_000, usize::MAX);
        assert!((w.len() as i64 - (s.ms() / 2 * 48 + 72_000) as i64).abs() < 100);
    }

    #[test]
    fn notes_are_in_tune_and_on_time() {
        assert!((hz(69) - 440.0).abs() < 0.01 && (hz(60) - 261.63).abs() < 0.01);
        for sound in 1..8 {
            let mut s = Song::fresh();
            s.tracks[MELODY].sound = sound;
            s.tracks[MELODY].patterns[0].put(Note { at: 4, len: 12, key: 69, vel: 100 });
            s.tracks[MELODY].order[0] = 0;
            let v = all(&s, Play::Song(0), 24_000, usize::MAX);
            // 120 a minute: step 4 is half a second.
            assert_eq!(peak(&v[..12_000], 0), 0, "sound {sound}");
            let part = &v[16_000..28_000];
            assert!(peak(part, 0) > 1_500, "sound {sound}: {}", peak(part, 0));
            // The period by the best match with itself, near 440 Hz.
            let best = (45..66)
                .max_by_key(|&d| (0..10_000).map(|k| part[k][0] as i64 * part[k + d][0] as i64).sum::<i64>())
                .unwrap();
            assert!((54..=55).contains(&best), "sound {sound}: period {best}");
        }
    }

    #[test]
    fn the_mixer_mixes() {
        let mut s = Song::fresh();
        s.tracks[BASS].patterns[0].put(Note { at: 0, len: 16, key: 45, vel: 100 });
        s.tracks[BASS].order[..4].fill(0);
        s.tracks[BASS].sound = 2;
        let full = peak(&all(&s, Play::Song(0), 24_000, 48_000), 0);
        s.tracks[BASS].pan = 50;
        let v = all(&s, Play::Song(0), 24_000, 48_000);
        assert_eq!(peak(&v, 0), 0);
        assert!((peak(&v, 1) - full).abs() < 50);
        s.tracks[BASS].pan = 0;
        s.tracks[BASS].volume = 40;
        let half = peak(&all(&s, Play::Song(0), 24_000, 48_000), 0);
        assert!((half * 2 - full).abs() < full / 20, "{half} {full}");
        s.tracks[DRUMS].solo = true;
        assert_eq!(peak(&all(&s, Play::Song(0), 24_000, 48_000), 0), 0);
        s.tracks[DRUMS].solo = false;
        // Automation from silence to full over four bars.
        (s.tracks[BASS].points[0], s.tracks[BASS].points[3]) = (0, 100);
        let v = all(&s, Play::Song(0), 24_000, usize::MAX);
        let (a, b, c) = (peak(&v[..12_000], 0), peak(&v[60_000..90_000], 0), peak(&v[150_000..180_000], 0));
        assert!(a < b / 2 && b < c && (c - half).abs() < half / 10, "{a} {b} {c} {half}");
        // The tone takes the highs away.
        let mut s = Song::fresh();
        s.tracks[DRUMS].patterns[0].put(Note { at: 0, len: 1, key: 3, vel: 127 });
        s.tracks[DRUMS].order[0] = 0;
        let open = peak(&all(&s, Play::Song(0), 24_000, 24_000), 0);
        s.tracks[DRUMS].tone = 10;
        assert!(peak(&all(&s, Play::Song(0), 24_000, 24_000), 0) < open / 4);
        // The echo comes three sixteenths later.
        s.tracks[DRUMS].tone = 100;
        assert_eq!(peak(&all(&s, Play::Song(0), 24_000, 24_000)[6_000..], 0), 0);
        s.tracks[DRUMS].echo = 60;
        let v = all(&s, Play::Song(0), 24_000, 24_000);
        assert_eq!(peak(&v[2_000..8_990], 0), 0);
        assert!(peak(&v[8_990..10_000], 0) > open / 3);
    }

    #[test]
    fn a_loop_goes_on_and_a_loud_song_does_not_break() {
        let mut s = Song::fresh();
        s.demo();
        let v = all(&s, Play::Loop { bar: 0, track: MELODY, pattern: 1 }, 24_000, 400_000);
        assert!(v.len() >= 400_000 && peak(&v[380_000..], 0) > 3_000);
        for t in s.tracks.iter_mut() {
            t.volume = 100;
        }
        s.master = 100;
        let v = all(&s, Play::Song(4), 24_000, 100_000);
        assert!(peak(&v, 0) <= 32_000);
        let mut r = Box::new(Render::NEW);
        r.start(Play::Song(2), 24_000);
        assert_eq!(r.place_at(&s, 0), (2, 0));
        assert_eq!(r.place_at(&s, 18 * 15_000 / 140 + 1), (3, 0));
    }
}
