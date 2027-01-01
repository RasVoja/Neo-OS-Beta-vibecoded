//! Standard MIDI files (1988): a song out to any other music program, and
//! a tune from one into patterns.

use crate::*;

/// Ticks in a quarter note; a sixteenth is a fourth of it.
const QUARTER: u32 = 480;
/// General MIDI drums for the eight voices.
const GM_DRUMS: [u8; 8] = [36, 38, 39, 42, 46, 45, 37, 56];
/// General MIDI programs for the sounds.
const GM_PROGRAMS: [u8; 8] = [0, 38, 39, 80, 73, 21, 48, 25];

struct Out<'a> {
    b: &'a mut [u8],
    n: usize,
    /// The tick of the last event.
    tick: u32,
}

impl Out<'_> {
    fn put(&mut self, bytes: &[u8]) -> Option<()> {
        self.b.get_mut(self.n..self.n + bytes.len())?.copy_from_slice(bytes);
        self.n += bytes.len();
        Some(())
    }

    fn event(&mut self, tick: u32, bytes: &[u8]) -> Option<()> {
        let d = tick - self.tick;
        self.tick = tick;
        for shift in [21, 14, 7] {
            if d >> shift > 0 {
                self.put(&[(d >> shift) as u8 & 0x7F | 0x80])?;
            }
        }
        self.put(&[d as u8 & 0x7F])?;
        self.put(bytes)
    }

    fn chunk(&mut self, f: impl FnOnce(&mut Self) -> Option<()>) -> Option<()> {
        self.put(b"MTrk\0\0\0\0")?;
        let from = self.n;
        self.tick = 0;
        f(self)?;
        let end = self.tick;
        self.event(end, &[0xFF, 0x2F, 0])?;
        let len = (self.n - from) as u32;
        self.b[from - 4..from].copy_from_slice(&len.to_be_bytes());
        Some(())
    }
}

/// Writes the arrangement as a file of kind 1 (a track each); None when
/// `out` is too small. Swing, sounds, volume and place go along.
pub fn write(song: &Song, out: &mut [u8]) -> Option<usize> {
    let mut o = Out { b: out, n: 0, tick: 0 };
    o.put(b"MThd\0\0\0\x06\0\x01")?;
    o.put(&(1 + song.count() as u16).to_be_bytes())?;
    o.put(&(QUARTER as u16).to_be_bytes())?;
    let steps = song.steps() as usize;
    o.chunk(|o| {
        let us = 60_000_000 / song.tempo.max(1) as u32;
        o.event(0, &[0xFF, 0x51, 3, (us >> 16) as u8, (us >> 8) as u8, us as u8])?;
        let (a, b) = METERS[song.meter as usize % METERS.len()].name.split_once('/')?;
        let below = if b == "8" { 3 } else { 2 };
        o.event(0, &[0xFF, 0x58, 4, a.parse().ok()?, below, 24, 8])
    })?;
    for (t, track) in song.tracks.iter().enumerate().take(song.count()) {
        // Channel 10 is the drums'.
        let drums = track.sound == 0;
        let ch = if drums || t == DRUMS {
            9
        } else if t == 9 {
            0
        } else {
            t as u8
        };
        o.chunk(|o| {
            let more = [b'T', b'r', b'a', b'c', b'k', b' ', b'0' + (t as u8 + 1) / 10, b'0' + (t as u8 + 1) % 10];
            let name = TRACK_NAMES.get(t).map_or(&more[..], |n| n.1.as_bytes());
            o.event(0, &[0xFF, 3, name.len() as u8])?;
            o.put(name)?;
            if !drums {
                o.event(0, &[0xC0 | ch, GM_PROGRAMS[track.sound as usize % 8]])?;
            }
            o.event(0, &[0xB0 | ch, 7, (track.volume.min(100) as u16 * 127 / 100) as u8])?;
            o.event(0, &[0xB0 | ch, 10, (64 + track.pan.clamp(-50, 50) as i32 * 63 / 50) as u8])?;
            // What sounds now: the key and the step it ends on.
            let mut held = [(0u8, 0usize); 64];
            let mut n = 0;
            for step in 0..(song.bars() + 1) * steps + 1 {
                let late = if step % 2 == 1 { song.swing as u32 * QUARTER / 4 / 200 } else { 0 };
                let tick = step as u32 * QUARTER / 4 + late;
                let mut k = 0;
                while k < n {
                    if held[k].1 <= step {
                        o.event(tick, &[0x80 | ch, held[k].0, 0])?;
                        n -= 1;
                        held[k] = held[n];
                    } else {
                        k += 1;
                    }
                }
                let p = track.order.get(step / steps).copied().unwrap_or(NONE);
                let Some(p) = track.patterns.get(p as usize) else { continue };
                for note in p.notes().iter().filter(|x| x.at as usize == step % steps) {
                    let key = if drums { GM_DRUMS[note.key as usize % 8] } else { note.key };
                    if n < held.len() {
                        // The same key again (from the bar before): it ends first.
                        if let Some(k) = held[..n].iter().position(|h| h.0 == key) {
                            o.event(tick, &[0x80 | ch, key, 0])?;
                            n -= 1;
                            held[k] = held[n];
                        }
                        o.event(tick, &[0x90 | ch, key, note.vel])?;
                        held[n] = (key, step + note.len as usize);
                        n += 1;
                    }
                }
            }
            Some(())
        })?;
    }
    Some(o.n)
}

/// Room for a tune while it is sorted into patterns.
pub struct Sheet {
    bars: [[Pattern; BARS]; TRACKS],
    open: [(u8, u8, u32, u8); 64],
}

impl Sheet {
    pub const NEW: Sheet = Sheet { bars: [[Pattern::EMPTY; BARS]; TRACKS], open: [(0, 0, 0, 0); 64] };
}

/// What a file gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Took {
    pub notes: u32,
    /// Notes in parts there is no track for, past the last bar, or in bars
    /// that are too full or too many.
    pub left: u32,
}

/// What an event is; the times are ticks.
enum Event {
    On { source: u8, key: u8, vel: u8 },
    Off { source: u8, key: u8 },
    Tempo(u32),
    Meter(u8, u8),
}

/// Calls `f` for each event; None when the bytes are not a MIDI file.
/// A source is a channel of a track (the first 16 tracks).
fn events(b: &[u8], mut f: impl FnMut(u32, Event)) -> Option<u32> {
    if b.get(..4)? != b"MThd" {
        return None;
    }
    let quarter = u16::from_be_bytes([*b.get(12)?, *b.get(13)?]) as u32;
    // Film time (frames a second) is not music time.
    if quarter == 0 || quarter & 0x8000 != 0 {
        return None;
    }
    let mut at = 8 + u32::from_be_bytes(b.get(4..8)?.try_into().ok()?) as usize;
    let mut track = 0usize;
    while let Some(head) = b.get(at..at + 8) {
        let len = u32::from_be_bytes(head[4..8].try_into().ok()?) as usize;
        let body = &b[at + 8..b.len().min((at + 8).saturating_add(len))];
        at = (at + 8).saturating_add(len);
        if &head[..4] != b"MTrk" {
            continue;
        }
        chunk(body, track.min(15) as u8, &mut f);
        track += 1;
    }
    (track > 0).then_some(quarter)
}

/// The events of one track, as far as they make sense.
fn chunk(b: &[u8], track: u8, f: &mut impl FnMut(u32, Event)) -> Option<()> {
    let (mut k, mut tick, mut status) = (0usize, 0u32, 0u8);
    let number = |k: &mut usize| -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..4 {
            let c = *b.get(*k)?;
            *k += 1;
            v = v << 7 | (c & 0x7F) as u32;
            if c < 0x80 {
                return Some(v);
            }
        }
        None
    };
    while k < b.len() {
        tick = tick.saturating_add(number(&mut k)?);
        let c = *b.get(k)?;
        if c >= 0x80 {
            status = c;
            k += 1;
        }
        let ch = status & 15;
        // Drums stay drums; the rest are told apart by track and channel.
        let source = if ch == 9 { 255 } else { track << 4 | ch };
        match status >> 4 {
            8 | 9 => {
                let (key, vel) = (*b.get(k)? & 127, *b.get(k + 1)? & 127);
                k += 2;
                f(
                    tick,
                    if status >> 4 == 9 && vel > 0 {
                        Event::On { source, key, vel }
                    } else {
                        Event::Off { source, key }
                    },
                );
            }
            10 | 11 | 14 => k += 2,
            12 | 13 => k += 1,
            _ => {
                let kind = if status == 0xFF {
                    k += 1;
                    *b.get(k - 1)?
                } else if status == 0xF0 || status == 0xF7 {
                    0
                } else {
                    return None;
                };
                let len = number(&mut k)? as usize;
                let data = b.get(k..k.checked_add(len)?)?;
                k += len;
                match (kind, data) {
                    (0x51, [a, b, c, ..]) => f(tick, Event::Tempo((*a as u32) << 16 | (*b as u32) << 8 | *c as u32)),
                    (0x58, [a, b, ..]) => f(tick, Event::Meter(*a, *b)),
                    _ => {}
                }
                status = 0;
            }
        }
    }
    Some(())
}

/// The voice of Ritam 8 nearest to a General MIDI drum.
fn drum(key: u8) -> u8 {
    match key {
        35 | 36 => 0,
        38 | 40 => 1,
        39 => 2,
        42 | 44 | 69 | 70 => 3,
        46 | 49 | 51 | 52 | 55 | 57 | 59 => 4,
        41 | 43 | 45 | 47 | 48 | 50 | 60..=68 => 5,
        53 | 54 | 56 | 80 | 81 => 7,
        _ => 6,
    }
}

/// Reads a MIDI file into `song` (its sounds and mixer stay): the drums,
/// the lowest part as bass, the fullest one as chords, the busiest of the
/// rest as melody. Notes go to the nearest sixteenth.
pub fn read(b: &[u8], song: &mut Song, sheet: &mut Sheet) -> Option<Took> {
    // First look: who plays what.
    let mut count = [0u32; 256];
    let mut sum = [0u32; 256];
    let mut now = [0i32; 256];
    let mut most = [0i32; 256];
    let (mut tempo, mut meter) = (None, None);
    let quarter = events(b, |_, e| match e {
        Event::On { source, key, .. } => {
            let s = source as usize;
            count[s] += 1;
            sum[s] += key as u32;
            now[s] += 1;
            most[s] = most[s].max(now[s]);
        }
        Event::Off { source, .. } => now[source as usize] = (now[source as usize] - 1).max(0),
        Event::Tempo(us) => tempo = tempo.or(60_000_000u32.checked_div(us)),
        Event::Meter(a, b) => meter = meter.or(Some((a, b))),
    })?;
    let mut role = [None; TRACKS];
    role[DRUMS] = Some(255usize);
    let free = |role: &[Option<usize>; TRACKS], s: &usize| count[*s] > 0 && !role.contains(&Some(*s));
    role[BASS] = (0..255)
        .filter(|s| free(&role, s) && sum[*s] / count[*s] < 52 && most[*s] < 3)
        .min_by_key(|&s| sum[s] / count[s]);
    role[CHORDS] = (0..255).filter(|s| free(&role, s) && most[*s] >= 3).max_by_key(|&s| (most[s], count[s]));
    role[MELODY] = (0..255).filter(|s| free(&role, s)).max_by_key(|&s| count[s]);
    // The others have tracks of their own, the busiest first.
    song.count = MAIN as u8;
    for t in MAIN..TRACKS {
        role[t] = (0..255).filter(|s| free(&role, s)).max_by_key(|&s| count[s]);
        if role[t].is_some() {
            song.count = t as u8 + 1;
        }
    }

    song.tempo = tempo.unwrap_or(120).clamp(40, 300) as u16;
    song.meter = METERS
        .iter()
        .position(|m| {
            m.name.split_once('/').is_some_and(|(a, b)| {
                meter.is_some_and(|(x, y)| a.parse() == Ok(x) && b.parse() == Ok(1u32 << y.min(6)))
            })
        })
        .unwrap_or(0) as u8;
    song.scale = 0;
    song.swing = 0;
    let steps = song.steps() as u32;
    for bars in sheet.bars.iter_mut() {
        bars.fill(Pattern::EMPTY);
    }
    let mut took = Took::default();
    let mut n = 0;
    let (bars, open) = (&mut sheet.bars, &mut sheet.open);
    let mut place = |(source, key, from, vel): (u8, u8, u32, u8), to: u32| {
        // The nearest sixteenth.
        let near = |t: u32| ((t as u64 * 8 + quarter as u64) / (2 * quarter as u64)) as u32;
        let track = role.iter().position(|r| *r == Some(source as usize));
        let (at, end) = (near(from), near(to));
        let ok = track.is_some_and(|t| {
            let Some(p) = bars[t].get_mut((at / steps) as usize) else { return false };
            let (key, len) = if t == DRUMS { (drum(key), 1) } else { (key, end.saturating_sub(at).clamp(1, 22)) };
            p.put(Note { at: (at % steps) as u8, len: len as u8, key, vel })
        });
        if ok {
            took.notes += 1;
        } else {
            took.left += 1;
        }
    };
    events(b, |tick, e| match e {
        Event::On { source, key, vel } => {
            if let Some(k) = open[..n].iter().position(|o| (o.0, o.1) == (source, key)) {
                place(open[k], tick);
                open[k] = (source, key, tick, vel);
            } else if n < open.len() {
                open[n] = (source, key, tick, vel);
                n += 1;
            } else {
                place((source, key, tick, vel), tick);
            }
        }
        Event::Off { source, key } => {
            if let Some(k) = open[..n].iter().position(|o| (o.0, o.1) == (source, key)) {
                place(open[k], tick);
                n -= 1;
                open[k] = open[n];
            }
        }
        _ => {}
    });
    for o in &open[..n] {
        place(*o, o.2);
    }
    // Bars that are the same share a pattern.
    for (t, bars) in song.tracks.iter_mut().zip(sheet.bars.iter()) {
        t.patterns = [Pattern::EMPTY; PATTERNS];
        t.order = [NONE; BARS];
        t.points = [NONE; BARS];
        let mut used = 0;
        for (b, p) in bars.iter().enumerate().filter(|(_, p)| !p.notes().is_empty()) {
            let k = t.patterns[..used].iter().position(|q| q == p).unwrap_or(used);
            if k == PATTERNS {
                took.left += p.notes().len() as u32;
                took.notes -= p.notes().len() as u32;
                continue;
            }
            t.patterns[k] = *p;
            used = used.max(k + 1);
            t.order[b] = k as u8;
        }
    }
    Some(took)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(s: &Song, t: usize) -> Vec<(usize, Note)> {
        let mut v = Vec::new();
        for b in 0..s.bars() {
            if let Some(p) = s.tracks[t].patterns.get(s.tracks[t].order[b] as usize) {
                v.extend(p.notes().iter().map(|n| (b, *n)));
            }
        }
        v
    }

    #[test]
    fn out_and_in_again() {
        let mut s = Song::fresh();
        s.demo();
        let mut b = vec![0; 60_000];
        let n = write(&s, &mut b).unwrap();
        let mut back = Song::fresh();
        let mut sheet = Box::new(Sheet::NEW);
        let took = read(&b[..n], &mut back, &mut sheet).unwrap();
        assert_eq!((took.left, back.tempo, back.meter), (0, 140, 4));
        for t in 0..TRACKS {
            assert_eq!(heard(&back, t), heard(&s, t), "track {t}");
        }
        assert_eq!(back.tracks[DRUMS].order[..8], s.tracks[DRUMS].order[..8]);
        assert_eq!(write(&s, &mut b[..200]), None);
        // Swing goes out and comes back as straight sixteenths.
        s.swing = 60;
        let n = write(&s, &mut b).unwrap();
        read(&b[..n], &mut back, &mut sheet).unwrap();
        assert_eq!(heard(&back, MELODY), heard(&s, MELODY));
    }

    #[test]
    fn a_file_of_kind_0_with_running_status() {
        let mut f = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk\0\0\0\0".to_vec();
        // 96 ticks a quarter: a sixteenth is 24. C4 a quarter, then E4 (a
        // little late) an eighth, loudness 0 as the end.
        f.extend([0, 0x90, 60, 100, 96, 60, 0, 2, 64, 90, 48, 64, 0, 0, 0xFF, 0x2F, 0]);
        let mut s = Song::fresh();
        let took = read(&f, &mut s, &mut Box::new(Sheet::NEW)).unwrap();
        assert_eq!(took.notes, 0, "the length says there is nothing");
        let len = (f.len() - 22) as u8;
        f[21] = len;
        let took = read(&f, &mut s, &mut Box::new(Sheet::NEW)).unwrap();
        assert_eq!(took, Took { notes: 2, left: 0 });
        assert_eq!(
            heard(&s, MELODY),
            [(0, Note { at: 0, len: 4, key: 60, vel: 100 }), (0, Note { at: 4, len: 2, key: 64, vel: 90 })]
        );
        assert_eq!((s.tempo, s.meter), (120, 0));
    }

    #[test]
    fn broken_files_do_no_harm() {
        let mut s = Song::fresh();
        s.demo();
        let mut b = vec![0; 60_000];
        let n = write(&s, &mut b).unwrap();
        let mut sheet = Box::new(Sheet::NEW);
        assert_eq!(read(b"RIFF1234WAVE", &mut s, &mut sheet), None);
        let mut x = 12345u32;
        for k in 0..3_000 {
            let mut c = b[..n].to_vec();
            for _ in 0..1 + k % 6 {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                c[x as usize % n] = (x >> 11) as u8;
            }
            c.truncate(n - x as usize % (n / 2));
            let _ = read(&c, &mut s, &mut sheet);
        }
    }
}
