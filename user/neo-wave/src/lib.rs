//! `neo-wave.library` (steps 867, 871 and 872): the core of Wave (Talas),
//! Gramophone's Edit mode, as a library any Neo program can use.
//!
//! - WAV in and out (PCM 8, 16, 24 and 32 bits, mono or stereo, any rate),
//!   read into one working form: 16-bit mono at [`RATE`].
//! - Edits on that form: cut, keep, silence, fades, gain, normalise,
//!   reverse, echo, trim silence, with cuts snapped to zero crossings.
//! - What a view needs: peaks per column, the peak and the loudness in dB.
//! - Two synths made from nothing (no samples, no trademarks): *Ritam 8*,
//!   a drum machine in the manner of the 1980 classics, and *Kiselina 3*,
//!   a bass line with accent and slide (working names, step 871).
//! - The sounds of the `SAMPLES:` pack, all made by these synths, so the
//!   pack is CC0 (step 872).
//!
//! Inspired by: Audacity (Dominic Mazzoni and Roger Dannenberg, 2000),
//! Sound Forge (Sonic Foundry, Windows, 1993), Cool Edit (Syntrillium,
//! Windows, 1996), AudioMaster (Aegis, Amiga, 1987); Roland TR-808 (1980)
//! and TB-303 (1981) as sounds to approach, Open303 (Robin Schmidt, 2009).
//! The library needs no allocator.
#![cfg_attr(not(test), no_std)]

pub mod cuts;
pub mod flac;
pub mod full;
pub mod input;
pub mod live;
pub mod marks;
pub mod maths;
pub mod mp3;
pub mod ogg;
pub mod opus;
pub mod tags;
pub mod vorbis;

/// The rate of the working form: 24 kHz, the same as the kernel's clips
/// (hardware call 40), so a second of sound is one call.
pub const RATE: u32 = 24_000;

/// What a WAV file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub channels: u16,
    pub rate: u32,
    pub bits: u16,
    /// Where the samples start in the file and how many bytes they take.
    pub data: usize,
    pub data_len: usize,
}

impl Format {
    pub fn frame_bytes(&self) -> usize {
        self.channels as usize * (self.bits as usize / 8)
    }

    /// The length in milliseconds.
    pub fn ms(&self) -> u64 {
        let f = self.frame_bytes().max(1) as u64;
        (self.data_len as u64 / f) * 1000 / self.rate.max(1) as u64
    }
}

/// Why a file is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NotWav,
    NotPcm,
    Bits,
    NoData,
}

impl Problem {
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            Problem::NotWav => ("nije WAV fajl (RIFF/WAVE)", "not a WAV file (RIFF/WAVE)"),
            Problem::NotPcm => ("WAV nije PCM (kompresovan)", "the WAV is not PCM (compressed)"),
            Problem::Bits => ("WAV ima neobičan broj bita", "the WAV has an unusual number of bits"),
            Problem::NoData => ("WAV nema podatke", "the WAV has no data"),
        }
    }
}

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// Reads a WAV header from the first bytes of a file (the chunks up to
/// `data`; 4 KB is enough for every ordinary file).
pub fn parse(head: &[u8], file_len: usize) -> Result<Format, Problem> {
    if head.len() < 12 || &head[0..4] != b"RIFF" || &head[8..12] != b"WAVE" {
        return Err(Problem::NotWav);
    }
    let mut at = 12;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    while at + 8 <= head.len() {
        let id = &head[at..at + 4];
        let size = le32(head, at + 4) as usize;
        let body = at + 8;
        if id == b"fmt " && body + 16 <= head.len() {
            fmt = Some((le16(head, body), le16(head, body + 2), le32(head, body + 4), le16(head, body + 14)));
        } else if id == b"data" {
            let (tag, channels, rate, bits) = fmt.ok_or(Problem::NotWav)?;
            // 1 = PCM, 0xFFFE = extensible (PCM inside for our purposes).
            if tag != 1 && tag != 0xFFFE {
                return Err(Problem::NotPcm);
            }
            if !matches!(bits, 8 | 16 | 24 | 32) || channels == 0 || rate == 0 {
                return Err(Problem::Bits);
            }
            let len = size.min(file_len.saturating_sub(body));
            if len == 0 {
                return Err(Problem::NoData);
            }
            return Ok(Format { channels, rate, bits, data: body, data_len: len });
        }
        at = body + size + (size & 1);
    }
    Err(if fmt.is_some() { Problem::NoData } else { Problem::NotWav })
}

/// Turns the samples of a file, piece by piece, into the working form:
/// channels mixed to mono, the rate brought to [`RATE`] by straight
/// lines between frames.
pub struct Reader {
    pub format: Format,
    /// Where the next output sample falls, in input frames × RATE.
    phase: u64,
    frame: u64,
    prev: i32,
}

impl Reader {
    pub fn new(format: Format) -> Reader {
        Reader { format, phase: 0, frame: 0, prev: 0 }
    }

    fn sample(&self, b: &[u8]) -> i32 {
        match self.format.bits {
            8 => (b[0] as i32 - 128) << 8,
            16 => i16::from_le_bytes([b[0], b[1]]) as i32,
            24 => (i32::from_le_bytes([0, b[0], b[1], b[2]])) >> 16,
            _ => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) >> 16,
        }
    }

    /// Takes whole frames from `bytes` and writes samples into `out`;
    /// returns (bytes used, samples written). Stops when `out` is full.
    pub fn push(&mut self, bytes: &[u8], out: &mut [i16]) -> (usize, usize) {
        let fb = self.format.frame_bytes();
        let step = self.format.bits as usize / 8;
        let ch = self.format.channels as i32;
        let rate_in = self.format.rate as u64;
        let mut used = 0;
        let mut n = 0;
        while used + fb <= bytes.len() {
            let f = &bytes[used..used + fb];
            let mut sum = 0;
            for c in 0..ch as usize {
                sum += self.sample(&f[c * step..]);
            }
            let cur = sum / ch;
            // Output samples that fall between the previous frame and this one.
            let here = self.frame * RATE as u64;
            while self.phase <= here {
                if n == out.len() {
                    return (used, n);
                }
                let back = here - self.phase;
                let v = if back == 0 || self.frame == 0 {
                    cur
                } else {
                    let t = (back * 256 / RATE as u64) as i32;
                    cur + (self.prev - cur) * t / 256
                };
                out[n] = v.clamp(-32768, 32767) as i16;
                n += 1;
                self.phase += rate_in;
            }
            self.prev = cur;
            self.frame += 1;
            used += fb;
        }
        (used, n)
    }
}

/// A WAV header for `samples` samples of the working form.
pub fn header(samples: usize) -> [u8; 44] {
    let data = (samples * 2) as u32;
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36 + data).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes());
    h[22..24].copy_from_slice(&1u16.to_le_bytes());
    h[24..28].copy_from_slice(&RATE.to_le_bytes());
    h[28..32].copy_from_slice(&(RATE * 2).to_le_bytes());
    h[32..34].copy_from_slice(&2u16.to_le_bytes());
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data.to_le_bytes());
    h
}

/// Milliseconds to samples of the working form.
pub fn at(ms: u64) -> usize {
    (ms * RATE as u64 / 1000) as usize
}

/// Samples to milliseconds.
pub fn ms(samples: usize) -> u64 {
    samples as u64 * 1000 / RATE as u64
}

/// The nearest place within 5 ms where the wave crosses zero, so a cut
/// does not click (Sound Forge's snap to zero crossing).
pub fn snap(s: &[i16], i: usize) -> usize {
    let i = i.min(s.len());
    if i == 0 || i >= s.len() {
        return i;
    }
    let reach = at(5);
    for d in 0..reach {
        for j in [i.saturating_sub(d), i + d] {
            if j > 0 && j < s.len() && (s[j - 1] <= 0) != (s[j] <= 0) {
                return j;
            }
        }
    }
    i
}

/// Takes samples `a..b` out; returns the new length.
pub fn cut(s: &mut [i16], len: usize, a: usize, b: usize) -> usize {
    let (a, b) = (a.min(len), b.min(len));
    if a >= b {
        return len;
    }
    s.copy_within(b..len, a);
    len - (b - a)
}

/// Keeps only `a..b`; returns the new length.
pub fn keep(s: &mut [i16], len: usize, a: usize, b: usize) -> usize {
    let (a, b) = (a.min(len), b.min(len));
    if a >= b {
        return len;
    }
    s.copy_within(a..b, 0);
    b - a
}

pub fn silence(s: &mut [i16], a: usize, b: usize) {
    let b = b.min(s.len());
    for v in &mut s[a.min(b)..b] {
        *v = 0;
    }
}

/// The shape of a fade (Sound Forge and Cool Edit drew three).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    Linear,
    /// Slow at first, quick at the end (sounds even to the ear).
    Log,
    /// S: soft at both ends.
    S,
}

impl Curve {
    pub fn parse(w: &str) -> Option<Curve> {
        let is = |a: &str| w.eq_ignore_ascii_case(a);
        if is("linear") || is("lin") || is("linearno") {
            Some(Curve::Linear)
        } else if is("log") || is("logaritamski") {
            Some(Curve::Log)
        } else if is("s") {
            Some(Curve::S)
        } else {
            None
        }
    }

    /// The gain at `t` of 1024, in 1/1024ths.
    fn gain(self, t: i32) -> i32 {
        match self {
            Curve::Linear => t,
            Curve::Log => t * t / 1024,
            Curve::S => {
                // 3t² − 2t³, in 1/1024ths.
                let t2 = t * t / 1024;
                (3 * t2 - 2 * t2 * t / 1024).clamp(0, 1024)
            }
        }
    }
}

/// Fades `a..b` in (from silence) or out (to silence).
pub fn fade(s: &mut [i16], a: usize, b: usize, out: bool, curve: Curve) {
    let b = b.min(s.len());
    let a = a.min(b);
    let n = (b - a).max(1) as i64;
    for (k, v) in s[a..b].iter_mut().enumerate() {
        let t = (k as i64 * 1024 / n) as i32;
        let t = if out { 1024 - t } else { t };
        *v = (*v as i32 * curve.gain(t) / 1024) as i16;
    }
}

/// Changes the loudness by `percent` (100 = the same).
pub fn gain(s: &mut [i16], percent: u32) {
    for v in s.iter_mut() {
        *v = (*v as i64 * percent as i64 / 100).clamp(-32768, 32767) as i16;
    }
}

/// The highest absolute sample.
pub fn peak(s: &[i16]) -> u32 {
    s.iter().map(|&v| (v as i32).unsigned_abs()).max().unwrap_or(0)
}

/// Brings the peak to 97 % (about −0.3 dB); returns the gain in percent.
pub fn normalize(s: &mut [i16]) -> u32 {
    let p = peak(s);
    if p == 0 {
        return 100;
    }
    let percent = 31_784 * 100 / p;
    gain(s, percent);
    percent
}

pub fn reverse(s: &mut [i16]) {
    s.reverse();
}

/// Adds an echo `delay` samples later at `percent` loudness (feeds back
/// once more at the square of it).
pub fn echo(s: &mut [i16], delay: usize, percent: u32) {
    if delay == 0 {
        return;
    }
    for i in delay..s.len() {
        let v = s[i] as i32 + s[i - delay] as i32 * percent as i32 / 100;
        s[i] = v.clamp(-32768, 32767) as i16;
    }
}

/// Where the sound starts and ends, above `floor` (silence at the ends
/// left out, Sound Forge's *Trim silence*).
pub fn sound_span(s: &[i16], floor: u16) -> (usize, usize) {
    let loud = |v: &i16| (*v as i32).unsigned_abs() > floor as u32;
    let a = s.iter().position(loud).unwrap_or(0);
    let b = s.iter().rposition(loud).map_or(a, |p| p + 1);
    (a, b)
}

/// The lowest and highest sample in each of `cols` columns.
pub fn peaks(s: &[i16], out: &mut [(i16, i16)]) {
    let cols = out.len().max(1);
    for (c, o) in out.iter_mut().enumerate() {
        let a = s.len() * c / cols;
        let b = (s.len() * (c + 1) / cols).max(a + 1).min(s.len());
        let part = if a < b { &s[a..b] } else { &[][..] };
        *o = (part.iter().copied().min().unwrap_or(0), part.iter().copied().max().unwrap_or(0));
    }
}

/// log2 of a positive number, near enough for a meter (± 0.01).
fn log2(x: f32) -> f32 {
    let bits = x.to_bits();
    let e = ((bits >> 23) & 0xFF) as i32 - 127;
    let m = f32::from_bits((bits & 0x007F_FFFF) | 0x3F80_0000);
    // A second-order fit of log2 on [1, 2) (error about 0.005).
    let p = (-0.344_848_43 * m + 2.024_665_8) * m - 1.674_877_6;
    e as f32 + p
}

/// A level in dB below full scale, in tenths (−60.0 dB is −600).
pub fn db_tenths(level: f32) -> i32 {
    if level <= 0.0 {
        return -999;
    }
    let db = 20.0 * core::f32::consts::LOG10_2 * log2(level / 32768.0);
    (db * 10.0) as i32
}

/// The loudness as RMS (root mean square).
pub fn rms(s: &[i16]) -> f32 {
    if s.is_empty() {
        return 0.0;
    }
    let sum: f64 = s.iter().map(|&v| (v as f64) * (v as f64)).sum();
    let mean = (sum / s.len() as f64) as f32;
    // Square root by Newton's steps.
    let mut r = mean.max(1.0);
    for _ in 0..30 {
        r = 0.5 * (r + mean / r);
    }
    r
}

// ---- Synths (step 871) -------------------------------------------------

/// A sine, near enough (Bhaskara's formula on a phase of 0..1).
fn sine(phase: f32) -> f32 {
    let p = phase - (phase as i32) as f32;
    let (x, sign) = if p < 0.5 { (p * 2.0, 1.0) } else { ((p - 0.5) * 2.0, -1.0) };
    // sin(πx) for x in 0..1.
    let y = 16.0 * x * (1.0 - x) / (5.0 - 4.0 * x * (1.0 - x));
    sign * y
}

/// Noise from a xorshift, −1..1.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as i32) as f32 / 2_147_483_648.0
    }
}

/// e^(−t / tau) step by step: the factor for one sample.
fn decay(ms: f32) -> f32 {
    // 1 − 1/(ms × rate/1000), good enough for envelopes.
    1.0 - 1.0 / (ms * RATE as f32 / 1000.0).max(1.0)
}

/// The voices of Ritam 8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    Kick,
    Snare,
    Clap,
    HatClosed,
    HatOpen,
    Tom,
    Rim,
    Cowbell,
}

impl Drum {
    pub const ALL: [Drum; 8] =
        [Drum::Kick, Drum::Snare, Drum::Clap, Drum::HatClosed, Drum::HatOpen, Drum::Tom, Drum::Rim, Drum::Cowbell];

    /// Word in a pattern, Serbian and English name.
    pub fn names(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Drum::Kick => ("kick", "bas bubanj", "kick"),
            Drum::Snare => ("snare", "doboš", "snare"),
            Drum::Clap => ("clap", "pljesak", "clap"),
            Drum::HatClosed => ("hat", "zatvoren hi-hat", "closed hat"),
            Drum::HatOpen => ("open", "otvoren hi-hat", "open hat"),
            Drum::Tom => ("tom", "tom", "tom"),
            Drum::Rim => ("rim", "obod", "rim shot"),
            Drum::Cowbell => ("bell", "kravlje zvono", "cowbell"),
        }
    }

    pub fn parse(w: &str) -> Option<Drum> {
        Drum::ALL.iter().copied().find(|d| d.names().0.eq_ignore_ascii_case(w))
    }

    /// How long one hit sounds, in samples.
    pub fn len(self) -> usize {
        at(match self {
            Drum::Kick => 450,
            Drum::Snare => 220,
            Drum::Clap => 250,
            Drum::HatClosed => 60,
            Drum::HatOpen => 300,
            Drum::Tom => 350,
            Drum::Rim => 40,
            Drum::Cowbell => 300,
        })
    }
}

/// Adds one hit of `drum` at `pos`, `accent` louder.
pub fn hit(s: &mut [i16], pos: usize, drum: Drum, accent: bool) {
    hit_at(s, pos, drum, if accent { 0.75 } else { 0.55 });
}

/// One hit at `vol` (0..1).
fn hit_at(s: &mut [i16], pos: usize, drum: Drum, vol: f32) {
    let rate = RATE as f32;
    let mut noise = Noise(0x9E37_79B9 ^ pos as u32 | 1);
    let mut phase = 0.0f32;
    let mut phase2 = 0.0f32;
    let mut env = 1.0f32;
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    let n = drum.len();
    for k in 0..n {
        let i = pos + k;
        if i >= s.len() {
            break;
        }
        let t = k as f32 / rate;
        let v = match drum {
            Drum::Kick => {
                // A sine falling from 150 Hz to 50 Hz: the long boom.
                let f = 50.0 + 100.0 * (1.0 - t * 12.0).max(0.0);
                phase += f / rate;
                env *= decay(160.0);
                sine(phase) * env
            }
            Drum::Snare => {
                phase += 185.0 / rate;
                env *= decay(60.0);
                let n = noise.next();
                // A high-pass of the noise for the snares' rattle.
                let hp = n - prev;
                prev = n;
                (0.45 * sine(phase) + 0.4 * hp) * env
            }
            Drum::Clap => {
                // Three quick bursts, then a tail.
                let ms = t * 1000.0;
                let burst = if ms < 30.0 { 1.0 - (ms % 10.0) / 10.0 } else { 1.0 };
                if ms >= 30.0 {
                    env *= decay(70.0);
                }
                let nz = noise.next();
                lp += 0.35 * (nz - lp);
                (nz - lp) * burst * env
            }
            Drum::HatClosed | Drum::HatOpen => {
                env *= decay(if drum == Drum::HatClosed { 15.0 } else { 110.0 });
                let nz = noise.next();
                let hp = nz - prev;
                prev = nz;
                0.3 * hp * env
            }
            Drum::Tom => {
                let f = 110.0 + 60.0 * (1.0 - t * 6.0).max(0.0);
                phase += f / rate;
                env *= decay(120.0);
                sine(phase) * env
            }
            Drum::Rim => {
                phase += 1700.0 / rate;
                env *= decay(8.0);
                sine(phase) * env
            }
            Drum::Cowbell => {
                // Two square waves a sixth apart, as the classic one.
                phase += 540.0 / rate;
                phase2 += 800.0 / rate;
                env *= decay(80.0);
                let sq = |p: f32| if p - ((p as i32) as f32) < 0.5 { 1.0 } else { -1.0 };
                0.3 * (sq(phase) + sq(phase2)) * env
            }
        };
        let add = (v * vol * 32767.0) as i32;
        s[i] = (s[i] as i32 + add).clamp(-32768, 32767) as i16;
    }
}

/// Samples in one step (a sixteenth note) at `tempo` beats a minute.
pub fn step_len(tempo: u32) -> usize {
    (RATE as u64 * 60 / tempo.clamp(40, 300) as u64 / 4) as usize
}

/// Plays a pattern of one voice into `s` from `start`: `x` a hit, `X` an
/// accented hit, anything else a rest. Returns the samples it covers.
pub fn pattern(s: &mut [i16], start: usize, drum: Drum, steps: &str, tempo: u32) -> usize {
    let step = step_len(tempo);
    for (k, c) in steps.bytes().enumerate() {
        if c == b'x' || c == b'X' {
            // Softer than a single hit: a pattern is mixed with others.
            hit_at(s, start + k * step, drum, if c == b'X' { 0.45 } else { 0.32 });
        }
    }
    steps.len() * step
}

/// A note name (C2, D#3, Eb1) to its frequency in Hz; `-` is a rest.
pub fn note_hz(name: &str) -> Option<f32> {
    let b = name.as_bytes();
    let base = match b.first()?.to_ascii_uppercase() {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' | b'H' => 11,
        _ => return None,
    };
    let (shift, rest) = match b.get(1) {
        Some(b'#') => (1, &name[2..]),
        Some(b'b') => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    let octave: i32 = rest.parse().ok()?;
    let semis = (octave + 1) * 12 + base + shift - 69;
    // 440 × 2^(semis/12) by halving and doubling.
    let mut f = 440.0f32;
    let mut k = semis;
    while k >= 12 {
        f *= 2.0;
        k -= 12;
    }
    while k < 0 {
        f *= 0.5;
        k += 12;
    }
    for _ in 0..k {
        f *= 1.059_463_1;
    }
    Some(f)
}

/// Kiselina 3: a bass line. `notes` are names or `-`, one per step;
/// `accent` and `slide` are strings of `x` and `.` over the same steps.
/// A saw through a resonant low-pass filter whose envelope opens on each
/// note; slide glides the pitch into the next note.
pub fn bassline(s: &mut [i16], start: usize, notes: &str, accent: &str, slide: &str, tempo: u32) -> usize {
    let step = step_len(tempo);
    let rate = RATE as f32;
    let (mut phase, mut f, mut env, mut amp) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    // The filter's two stages (a state-variable filter).
    let (mut low, mut band) = (0.0f32, 0.0f32);
    let flags = |t: &str, k: usize| t.as_bytes().get(k).is_some_and(|&c| c == b'x' || c == b'X');
    let mut count = 0;
    for (k, word) in notes.split_whitespace().enumerate() {
        count = k + 1;
        let target = note_hz(word);
        let acc = flags(accent, k);
        let sl = k > 0 && flags(slide, k - 1);
        if let Some(t) = target {
            if !sl || f == 0.0 {
                f = t;
                env = if acc { 1.0 } else { 0.7 };
            }
            amp = if acc { 0.8 } else { 0.55 };
        }
        for j in 0..step {
            let i = start + k * step + j;
            if i >= s.len() {
                return count * step;
            }
            if let (Some(t), true) = (target, sl) {
                // Glide over the first 60 ms of the step.
                f += (t - f) * 0.004;
            }
            let gate = target.is_some() && (j < step * 3 / 4 || flags(slide, k));
            if !gate {
                amp *= 0.995;
            }
            env *= decay(if acc { 90.0 } else { 160.0 });
            phase += f / rate;
            let saw = 2.0 * (phase - (phase as i32) as f32) - 1.0;
            // Cut-off from 200 Hz up to ~2.6 kHz with the envelope.
            let cut = (200.0 + 2400.0 * env) / rate * core::f32::consts::TAU;
            let cut = cut.min(0.9);
            let q = if acc { 0.18 } else { 0.3 };
            low += cut * band;
            let high = saw - low - q * band;
            band += cut * high;
            let v = low * amp;
            s[i] = (s[i] as i32 + (v * 12000.0) as i32).clamp(-32768, 32767) as i16;
        }
    }
    count * step
}

/// One row of a tracker pattern (step 254, first part): a lead note, a
/// bass note and the drums, written as `C-4 C-2 ks` or `--- --- h`.
/// Notes use `-` in place of `#` padding (`C-4` is C4, `C#4` is C sharp);
/// drums are letters: `k` kick, `s` snare, `c` clap, `h` closed hat, `o`
/// open hat, `t` tom, `r` rim, `b` cowbell. Returns the lead and bass
/// note names (without the `-` padding) and the drums as bits of
/// [`Drum::ALL`]. A line starting with `;` or `#` is a comment: `None`.
pub fn tracker_row(line: &str) -> Option<([u8; 4], [u8; 4], u8)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
        return None;
    }
    let mut w = line.split_whitespace();
    let note = |t: Option<&str>| {
        let mut out = [0u8; 4];
        if let Some(t) = t {
            if !t.starts_with("--") {
                let mut k = 0;
                for &c in t.as_bytes() {
                    if c != b'-' && k < 4 {
                        out[k] = c;
                        k += 1;
                    }
                }
            }
        }
        out
    };
    let lead = note(w.next());
    let bass = note(w.next());
    let mut drums = 0u8;
    for c in w.next().unwrap_or("").bytes() {
        let k = match c.to_ascii_lowercase() {
            b'k' => 0,
            b's' => 1,
            b'c' => 2,
            b'h' => 3,
            b'o' => 4,
            b't' => 5,
            b'r' => 6,
            b'b' => 7,
            _ => continue,
        };
        drums |= 1 << k;
    }
    Some((lead, bass, drums))
}

/// The text of a note that [`tracker_row`] gave back.
pub fn row_note(n: &[u8; 4]) -> &str {
    let k = n.iter().position(|&c| c == 0).unwrap_or(4);
    core::str::from_utf8(&n[..k]).unwrap_or("")
}

/// A lead voice for the tracker: a soft square wave that fades over the
/// step, mixed into `s` at `start` for `len` samples.
pub fn lead_note(s: &mut [i16], start: usize, len: usize, hz: f32) {
    let rate = RATE as f32;
    let mut phase = 0.0f32;
    let mut amp = 0.35f32;
    let fall = decay(220.0);
    for j in 0..len {
        let i = start + j;
        if i >= s.len() {
            return;
        }
        phase += hz / rate;
        let frac = phase - (phase as i32) as f32;
        let sq = if frac < 0.5 { 1.0 } else { -1.0 };
        amp *= fall;
        s[i] = (s[i] as i32 + (sq * amp * 9000.0) as i32).clamp(-32768, 32767) as i16;
    }
}

/// The sounds of the SAMPLES: pack (step 872), all made here, so they are
/// CC0: (file name, Serbian, English).
pub const PACK: [(&str, &str, &str); 12] = [
    ("ritam8-kick.wav", "Ritam 8 bas bubanj", "Ritam 8 kick"),
    ("ritam8-snare.wav", "Ritam 8 doboš", "Ritam 8 snare"),
    ("ritam8-clap.wav", "Ritam 8 pljesak", "Ritam 8 clap"),
    ("ritam8-hat.wav", "Ritam 8 zatvoren hi-hat", "Ritam 8 closed hat"),
    ("ritam8-open.wav", "Ritam 8 otvoren hi-hat", "Ritam 8 open hat"),
    ("ritam8-tom.wav", "Ritam 8 tom", "Ritam 8 tom"),
    ("ritam8-rim.wav", "Ritam 8 obod", "Ritam 8 rim shot"),
    ("ritam8-bell.wav", "Ritam 8 kravlje zvono", "Ritam 8 cowbell"),
    ("kiselina3-c2.wav", "Kiselina 3 bas C2", "Kiselina 3 bass C2"),
    ("dub-sirena.wav", "dub sirena", "dub siren"),
    ("rap-ritam-90.wav", "rap ritam 90 BPM (2 takta)", "rap beat 90 BPM (2 bars)"),
    ("rege-ritam-75.wav", "rege ritam 75 BPM (one drop, 2 takta)", "reggae beat 75 BPM (one drop, 2 bars)"),
];

/// Makes sound `k` of [`PACK`] into `s` (cleared first); returns its length.
pub fn make_pack(k: usize, s: &mut [i16]) -> usize {
    for v in s.iter_mut() {
        *v = 0;
    }
    match k {
        0..=7 => {
            let d = Drum::ALL[k];
            hit(s, 0, d, true);
            d.len().min(s.len())
        }
        8 => bassline(s, 0, "C2 C2", "x.", "..", 120),
        9 => {
            // A siren that sweeps up and down twice, as on dub sound systems.
            let n = at(2000).min(s.len());
            let mut phase = 0.0f32;
            for (i, v) in s[..n].iter_mut().enumerate() {
                let t = i as f32 / RATE as f32;
                let lfo = t * 2.0 - (t * 2.0) as i32 as f32;
                let f = 500.0 + 700.0 * if lfo < 0.5 { lfo * 2.0 } else { 2.0 - lfo * 2.0 };
                phase += f / RATE as f32;
                let sq = if phase - ((phase as i32) as f32) < 0.5 { 0.5 } else { -0.5 };
                *v = (sq * 18000.0) as i16;
            }
            n
        }
        10 => {
            let bar = "X.....x...x.....";
            let mut n = 0;
            for b in 0..2 {
                let at = b * 16 * step_len(90);
                pattern(s, at, Drum::Kick, bar, 90);
                pattern(s, at, Drum::Snare, "....X.......X...", 90);
                n = at + pattern(s, at, Drum::HatClosed, "x.x.x.x.x.x.x.xx", 90);
            }
            n.min(s.len())
        }
        _ => {
            // One drop: kick and rim together on the third beat.
            let mut n = 0;
            for b in 0..2 {
                let at = b * 16 * step_len(75);
                pattern(s, at, Drum::Kick, "........X.......", 75);
                pattern(s, at, Drum::Rim, "........X.......", 75);
                n = at + pattern(s, at, Drum::HatClosed, "..x...x...x...x.", 75);
            }
            n.min(s.len())
        }
    }
}

#[cfg(test)]
mod generalka {
    /// Generalka (step 765): damaged WAV headers and marker chunks never
    /// panic the readers.
    #[test]
    fn fuzz_never_panics() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut base = std::vec::Vec::from(super::header(1000));
        base.resize(44 + 2000, 0);
        let mut marks = super::marks::Marks::default();
        let _ = marks.add("a", 10, 20, 1000);
        let mut chunks = [0u8; 2000];
        let n = marks.chunks(&mut chunks);
        base.extend_from_slice(&chunks[..n]);
        for _ in 0..20_000 {
            let mut d = base.clone();
            for _ in 0..1 + next() % 6 {
                let at = next() as usize % d.len();
                d[at] = next() as u8;
            }
            let cut = next() as usize % d.len();
            let _ = super::parse(&d[..cut.max(1)], d.len());
            let mut m = super::marks::Marks::default();
            m.read(&d[44..cut.max(44)], 1, 1, 1000);
        }
    }

    /// Step 254: tracker rows read the lead, the bass and the drums.
    #[test]
    fn tracker_rows() {
        let (l, b, d) = super::tracker_row("C-4 D#2 ksh").unwrap();
        assert_eq!(super::row_note(&l), "C4");
        assert_eq!(super::row_note(&b), "D#2");
        assert_eq!(d, 0b1011);
        let (l, b, d) = super::tracker_row("--- ---").unwrap();
        assert_eq!((super::row_note(&l), super::row_note(&b), d), ("", "", 0));
        assert!(super::tracker_row("; a comment").is_none());
        assert!(super::note_hz(super::row_note(&super::tracker_row("A-4 --- .").unwrap().0)).is_some());
        let mut s = [0i16; 2400];
        super::lead_note(&mut s, 0, 2400, 440.0);
        assert!(super::peak(&s) > 1000);
    }

    /// Regression test for the clippy fix (exact LOG10_2 in place of
    /// 0.301_03): full scale is 0 dB, half scale about -6.0 dB.
    #[test]
    fn db_tenths_scale() {
        assert_eq!(super::db_tenths(32768.0), 0);
        let half = super::db_tenths(16384.0);
        assert!((-61..=-59).contains(&half), "half scale gave {half}");
        assert_eq!(super::db_tenths(0.0), -999);
    }
}
