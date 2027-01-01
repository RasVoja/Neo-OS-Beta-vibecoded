//! A song as plain text (`.neosong`): read and written by hand too.
//!
//! ```text
//! neosong 1
//! tempo 140
//! meter 9/8
//! key D hijaz
//! swing 0
//! master 80
//! track drums ritam8 volume=80 pan=0 echo=0 tone=100
//! pattern A 0:1:0:110 4:1:1:90
//! order ABAB----
//! points 0=40 6=100
//! ```
//! A note is step:length:key:loudness.

use crate::*;
use core::fmt::Write;

const TRACK_WORDS: [&str; TRACKS] = [
    "drums", "bass", "melody", "chords", "t5", "t6", "t7", "t8", "t9", "t10", "t11", "t12", "t13", "t14", "t15", "t16",
];

/// Text into a buffer; what does not fit is an error.
pub(crate) struct Out<'a> {
    pub b: &'a mut [u8],
    pub n: usize,
}

impl Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.n + s.len();
        self.b.get_mut(self.n..end).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
        self.n = end;
        Ok(())
    }
}

/// Writes the song; None when `out` is too small.
pub fn write(song: &Song, out: &mut [u8]) -> Option<usize> {
    let mut o = Out { b: out, n: 0 };
    lines(song, &mut o).ok()?;
    Some(o.n)
}

fn lines(song: &Song, o: &mut Out) -> core::fmt::Result {
    writeln!(o, "neosong 1\ntempo {}\nmeter {}", song.tempo, METERS[song.meter as usize % METERS.len()].name)?;
    let scale = SCALES[song.scale as usize % SCALES.len()].0;
    writeln!(o, "key {} {}\nswing {}\nmaster {}", KEYS[song.root as usize % 12], scale, song.swing, song.master)?;
    if song.count() > MAIN {
        writeln!(o, "tracks {}", song.count())?;
    }
    for (t, word) in song.tracks.iter().zip(TRACK_WORDS).take(song.count()) {
        let sound = SOUNDS[t.sound as usize % SOUNDS.len()].0;
        write!(o, "\ntrack {} {} volume={} pan={} echo={} tone={}", word, sound, t.volume, t.pan, t.echo, t.tone)?;
        writeln!(o, "{}{}", if t.mute { " mute" } else { "" }, if t.solo { " solo" } else { "" })?;
        for (k, p) in t.patterns.iter().enumerate().filter(|(_, p)| !p.notes().is_empty()) {
            write!(o, "pattern {}", (b'A' + k as u8) as char)?;
            for n in p.notes() {
                write!(o, " {}:{}:{}:{}", n.at, n.len, n.key, n.vel)?;
            }
            writeln!(o)?;
        }
        if let Some(last) = t.order.iter().rposition(|&p| p != NONE) {
            write!(o, "order ")?;
            for &p in &t.order[..=last] {
                o.write_char(if p == NONE { '-' } else { (b'A' + p) as char })?;
            }
            writeln!(o)?;
        }
        if t.points.iter().any(|&p| p != NONE) {
            write!(o, "points")?;
            for (b, p) in t.points.iter().enumerate().filter(|(_, &p)| p != NONE) {
                write!(o, " {}={}", b, p)?;
            }
            writeln!(o)?;
        }
    }
    Ok(())
}

/// Reads a song into `song`; the number of the line it does not
/// understand otherwise (0: not a song at all).
pub fn read(text: &str, song: &mut Song) -> Result<(), usize> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if lines.next().map(str::trim) != Some("neosong 1") {
        return Err(0);
    }
    song.reset();
    let mut track = 0;
    for (k, l) in lines.enumerate() {
        let l = l.trim();
        if !l.is_empty() && !l.starts_with('#') {
            line(l, song, &mut track).ok_or(k + 2)?;
        }
    }
    Ok(())
}

fn up_to<T: core::str::FromStr + PartialOrd>(t: &str, a: T, b: T) -> Option<T> {
    t.parse().ok().filter(|v| *v >= a && *v <= b)
}

/// `volume=80 pan=-20 mute` of a track.
fn options<'a>(t: &mut Track, words: impl Iterator<Item = &'a str>) -> Option<()> {
    for w in words {
        match w.split_once('=') {
            Some(("volume", v)) => t.volume = up_to(v, 0, 100)?,
            Some(("pan", v)) => t.pan = up_to(v, -50, 50)?,
            Some(("echo", v)) => t.echo = up_to(v, 0, 100)?,
            Some(("tone", v)) => t.tone = up_to(v, 0, 100)?,
            None if w == "mute" => t.mute = true,
            None if w == "unmute" => t.mute = false,
            None if w == "solo" => t.solo = true,
            None if w == "unsolo" => t.solo = false,
            _ => return None,
        }
    }
    Some(())
}

/// One change without a window: a line of the file (`tempo 150`), or a
/// track's word and then its line or options (`bass pattern A 0:4:40:100`,
/// `bass volume=50 mute`). A pattern, order or points given anew takes the
/// old one's place. False (and nothing changed) when it is not understood.
pub fn set(l: &str, song: &mut Song) -> bool {
    let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
    let mut n = TRACK_WORDS.iter().position(|t| *t == word).unwrap_or(TRACKS);
    // What may change, kept: a whole song is too large for the stack.
    let head = (song.tempo, song.meter, song.root, song.scale, song.swing, song.master, song.count);
    let k = n % TRACKS;
    let old = song.tracks[k];
    let ok = if n == TRACKS {
        word != "track" && !["pattern", "order", "points"].contains(&word) && line(l, song, &mut 0).is_some()
    } else {
        // A change to a track that was not there makes it.
        song.count = song.count.max(n as u8 + 1);
        let t = &mut song.tracks[n];
        let mut words = rest.split_whitespace();
        match words.next() {
            Some("pattern") => {
                if let Some(p) = words.next().and_then(letter) {
                    t.patterns[p as usize].clear();
                }
                line(rest, song, &mut n).is_some()
            }
            Some("order") => {
                t.order = [NONE; BARS];
                line(rest, song, &mut n).is_some()
            }
            Some("points") => {
                t.points = [NONE; BARS];
                words.next().is_none() || line(rest, song, &mut n).is_some()
            }
            Some(w) => match SOUNDS.iter().position(|s| s.0 == w) {
                Some(k) if sounds_on(k, n) => {
                    t.sound = k as u8;
                    options(t, words).is_some()
                }
                Some(_) => false,
                None => options(t, rest.split_whitespace()).is_some(),
            },
            None => false,
        }
    };
    if !ok {
        (song.tempo, song.meter, song.root, song.scale, song.swing, song.master, song.count) = head;
        song.tracks[k] = old;
    }
    ok
}

/// The first track is the drums, the next three have keys, the others
/// either.
fn sounds_on(sound: usize, track: usize) -> bool {
    track >= MAIN || (sound == 0) == (track == DRUMS)
}

fn line(l: &str, song: &mut Song, track: &mut usize) -> Option<()> {
    let (word, rest) = l.split_once(' ')?;
    let rest = rest.trim();
    let mut words = rest.split_whitespace();
    let t = &mut song.tracks[*track];
    match word {
        "tempo" => song.tempo = up_to(rest, 40, 300)?,
        "meter" => song.meter = METERS.iter().position(|m| m.name == rest)? as u8,
        "key" => {
            song.root = key(words.next()?)?;
            song.scale = scale(words.next()?)?;
        }
        "swing" => song.swing = up_to(rest, 0, 60)?,
        "master" => song.master = up_to(rest, 0, 100)?,
        "tracks" => song.count = up_to(rest, MAIN as u8, TRACKS as u8)?,
        "track" => {
            let w = words.next()?;
            *track = TRACK_WORDS.iter().position(|t| *t == w)?;
            song.count = song.count.max(*track as u8 + 1);
            let t = &mut song.tracks[*track];
            let w = words.next()?;
            t.sound = SOUNDS.iter().position(|s| s.0 == w)? as u8;
            if !sounds_on(t.sound as usize, *track) {
                return None;
            }
            options(t, words)?;
        }
        "pattern" => {
            let drums = t.sound == 0;
            let w = words.next()?;
            let p = t.patterns.get_mut(letter(w)? as usize)?;
            for w in words {
                let mut n = w.split(':');
                let mut next = |most: u8| up_to::<u8>(n.next()?, 0, most);
                let note = Note { at: next(21)?, len: next(22)?, key: next(127)?, vel: next(127)? };
                if drums && note.key as usize >= DRUM_NAMES.len() || !p.put(note) {
                    return None;
                }
            }
        }
        "order" => {
            for (b, c) in rest.bytes().enumerate() {
                let p = if c == b'-' { NONE } else { letter(core::str::from_utf8(&[c]).ok()?)? };
                *t.order.get_mut(b)? = p;
            }
        }
        "points" => {
            for w in words {
                let (b, v) = w.split_once('=')?;
                *t.points.get_mut(b.parse::<usize>().ok()?)? = up_to(v, 0, 100)?;
            }
        }
        _ => return None,
    }
    Some(())
}

/// The number of pattern `A` to `P`.
pub fn letter(w: &str) -> Option<u8> {
    match w.as_bytes() {
        [c] => Some(c.to_ascii_uppercase().wrapping_sub(b'A')).filter(|&k| (k as usize) < PATTERNS),
        _ => None,
    }
}

/// `D`, `f#`, `Eb`; Serbian H is B.
pub fn key(w: &str) -> Option<u8> {
    let flat = w.len() == 2 && w.ends_with('b');
    let w = if flat { &w[..1] } else { w };
    let w = if w.eq_ignore_ascii_case("h") { "B" } else { w };
    let k = KEYS.iter().position(|k| k.eq_ignore_ascii_case(w))? as u8;
    Some(if flat { (k + 11) % 12 } else { k })
}

pub fn scale(w: &str) -> Option<u8> {
    let w = match w {
        w if w.eq_ignore_ascii_case("dur") => "major",
        w if w.eq_ignore_ascii_case("mol") => "minor",
        w if w.eq_ignore_ascii_case("hidžaz") || w.eq_ignore_ascii_case("hidzaz") => "hijaz",
        w if w.eq_ignore_ascii_case("sve") => "all",
        w => w,
    };
    SCALES.iter().position(|s| s.0.eq_ignore_ascii_case(w)).map(|k| k as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_comes_back_the_same() {
        let mut s = Song::fresh();
        s.demo();
        s.swing = 30;
        s.tracks[BASS].mute = true;
        s.tracks[CHORDS].order[3] = NONE;
        s.count = 9;
        s.tracks[8].sound = 0;
        s.tracks[8].patterns[2].put(Note { at: 1, len: 1, key: 7, vel: 80 });
        s.tracks[8].order[1] = 2;
        let mut b = vec![0; 20_000];
        let n = write(&s, &mut b).unwrap();
        let text = core::str::from_utf8(&b[..n]).unwrap();
        assert!(
            text.contains("tracks 9\n") && text.contains("meter 9/8\nkey D hijaz") && text.contains("order ----ABAB"),
            "{text}"
        );
        let mut back = Song::fresh();
        assert_eq!(read(text, &mut back), Ok(()));
        assert!(back == s);
        assert_eq!(write(&s, &mut [0; 100]), None);
        // As Windows writes it.
        assert_eq!(read(&text.replace('\n', "\r\n"), &mut back), Ok(()));
        assert!(back == s);
    }

    #[test]
    fn one_change() {
        let mut s = Song::fresh();
        for ok in [
            "tempo 150",
            "bass pattern B 0:4:40:100",
            "bass order BB",
            "bass acid volume=50 mute",
            "bass unmute pan=-9",
            "melody points 0=5",
            "melody points",
        ] {
            let ok = ok.replace("acid", SOUNDS[1].0);
            assert!(set(&ok, &mut s), "{ok}");
        }
        assert_eq!((s.tempo, s.bars(), s.tracks[BASS].volume, s.tracks[BASS].pan), (150, 2, 50, -9));
        assert!(set("t6 pattern A 0:4:60:90", &mut s) && s.count() == 6 && !set("tracks 17", &mut s));
        assert!(!s.tracks[BASS].mute && s.tracks[MELODY].points[0] == NONE);
        let before = s.clone();
        for bad in ["", "bass", "order AA", "drums sub", "bass pattern B 0:4:40", "bass ritam8", "tempo 9", "x y"] {
            assert!(!set(bad, &mut s) && s == before, "{bad}");
        }
    }

    #[test]
    fn mistakes_have_a_line() {
        let mut s = Song::fresh();
        assert_eq!(read("hello", &mut s), Err(0));
        for (t, l) in [
            ("tempo 20", 2),
            ("tempo 100\nmeter 5/4", 3),
            ("track drums sub", 2),
            ("track bass sub loud=3", 2),
            ("track drums ritam8\npattern A 0:1:9:100", 3),
            ("pattern Q 0:1:1:100", 2),
            ("pattern A 0:1:1", 2),
            ("points 64=1", 2),
        ] {
            assert_eq!(read(&format!("neosong 1\n{t}\n"), &mut s), Err(l), "{t}");
        }
        assert_eq!((key("Eb"), key("h"), key("f#"), key("x")), (Some(3), Some(11), Some(6), None));
        assert_eq!((key("Cb"), scale("mol"), letter("p"), letter("q")), (Some(11), Some(2), Some(15), None));
    }
}
