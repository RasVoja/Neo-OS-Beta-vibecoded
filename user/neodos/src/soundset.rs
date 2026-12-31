//! SOUNDSET (SR ZVUCI, step 609): a set of system sounds for every look.
//! Each set plays the same six moments (start, open, close, error, mail,
//! done) in its own voice: Neo Silver's soft chime, ICE's QL beeps, Roots'
//! marimba, Ja volim Srbiju's frula, Retro's square chip tones, Brass
//! Works' low horn. `SOUNDSET AUTO` follows the look; `SOUNDSET OFF` is
//! quiet (the default, so nothing beeps until you pick). Kept in
//! ENVARC:soundset. The sounds are made here, 24 kHz mono, and go out
//! through kernel call 40 like BEEP.
//!
//! End user: Neo menu › Look › Sounds, or `SOUNDSET AUTO`. Power user:
//! `SOUNDSET PLAY <moment> [<set>]` to hear one, `SOUNDSET <set>` to pin a
//! set whatever the look.
//!
//! Inspired by: the Windows sound schemes (Windows 3.1, 1992), the Amiga's
//! AHI (1996), Mac OS sound sets (Mac OS 8, 1997).

use crate::{setenv, tr, var_text};
use neo_rt::println;

/// A voice: how a note sounds.
#[derive(Clone, Copy)]
enum Voice {
    /// A sine with a soft fall (chime, marimba, frula).
    Sine,
    /// A square at a quarter of full scale (QL, chip tunes).
    Square,
    /// A triangle (horn, low and round).
    Triangle,
}

/// A set: its word, Serbian and English names, voice, and the notes of the
/// six moments in hertz and milliseconds (0 Hz is a rest).
struct Set {
    word: &'static str,
    sr: &'static str,
    en: &'static str,
    voice: Voice,
    /// How fast a note fades: 0 holds, 3 falls quickly (marimba).
    fall: u32,
    moments: [&'static [(u32, u32)]; 6],
}

const MOMENTS: [(&str, &str, &str); 6] = [
    ("start", "Početak", "Start"),
    ("open", "Otvaranje", "Open"),
    ("close", "Zatvaranje", "Close"),
    ("error", "Greška", "Error"),
    ("mail", "Pošta", "Mail"),
    ("done", "Gotovo", "Done"),
];

const SETS: [Set; 6] = [
    Set {
        word: "silver",
        sr: "Neo srebro: tiho zvonce",
        en: "Neo Silver: a soft chime",
        voice: Voice::Sine,
        fall: 2,
        moments: [
            &[(659, 120), (880, 120), (1319, 260)],
            &[(880, 70), (1175, 90)],
            &[(1175, 70), (880, 90)],
            &[(330, 160), (0, 40), (311, 220)],
            &[(1319, 90), (0, 30), (1319, 90), (1760, 160)],
            &[(880, 90), (1109, 90), (1319, 200)],
        ],
    },
    Set {
        word: "ql",
        sr: "ICE: bipovi QL-a",
        en: "ICE: the QL's beeps",
        voice: Voice::Square,
        fall: 0,
        moments: [
            &[(1000, 80), (0, 30), (1500, 120)],
            &[(1200, 50)],
            &[(800, 50)],
            &[(200, 250)],
            &[(1500, 60), (0, 40), (1500, 60)],
            &[(1000, 60), (1500, 60), (2000, 80)],
        ],
    },
    Set {
        word: "roots",
        sr: "Roots: marimba",
        en: "Roots: marimba",
        voice: Voice::Sine,
        fall: 3,
        moments: [
            &[(392, 150), (494, 150), (587, 150), (784, 300)],
            &[(587, 110), (784, 140)],
            &[(784, 110), (587, 140)],
            &[(294, 180), (277, 260)],
            &[(784, 120), (988, 120), (784, 200)],
            &[(587, 120), (740, 120), (880, 240)],
        ],
    },
    Set {
        word: "frula",
        sr: "Ja volim Srbiju: frula",
        en: "Ja volim Srbiju: the frula",
        voice: Voice::Sine,
        fall: 1,
        moments: [
            &[(587, 160), (659, 120), (740, 120), (880, 320)],
            &[(880, 80), (988, 120)],
            &[(988, 80), (880, 120)],
            &[(440, 200), (415, 280)],
            &[(988, 100), (880, 100), (988, 180)],
            &[(740, 100), (880, 100), (1175, 260)],
        ],
    },
    Set {
        word: "chip",
        sr: "Retro: čip melodije",
        en: "Retro: chip tunes",
        voice: Voice::Square,
        fall: 1,
        moments: [
            &[(523, 70), (659, 70), (784, 70), (1047, 160)],
            &[(784, 40), (1047, 60)],
            &[(1047, 40), (784, 60)],
            &[(196, 90), (0, 30), (147, 200)],
            &[(1568, 50), (0, 20), (1568, 50), (2093, 90)],
            &[(784, 60), (988, 60), (1175, 60), (1568, 140)],
        ],
    },
    Set {
        word: "brass",
        sr: "Brass Works: duboki rog",
        en: "Brass Works: a low horn",
        voice: Voice::Triangle,
        fall: 0,
        moments: [
            &[(147, 220), (196, 220), (294, 400)],
            &[(220, 120), (294, 160)],
            &[(294, 120), (220, 160)],
            &[(98, 380)],
            &[(294, 140), (0, 40), (294, 140), (392, 240)],
            &[(196, 140), (247, 140), (294, 300)],
        ],
    },
];

/// The set a look plays with `SOUNDSET AUTO` (by the look's word).
fn for_look(look: &str) -> usize {
    match look {
        "ice" | "ice8" | "spectrum" | "turbo" => 1,
        "roots" | "gold" | "ambient" | "lilac" => 2,
        "srbija" => 3,
        "retro" | "workbench" | "aros" | "os4" | "geos" | "symbos" | "gem" | "mint" | "nightcat" => 4,
        "pressdesk" | "office2000" => 5,
        _ => 0,
    }
}

fn set_number(w: &str) -> Option<usize> {
    SETS.iter().position(|s| s.word.eq_ignore_ascii_case(w))
}

fn moment_number(w: &str) -> Option<usize> {
    MOMENTS.iter().position(|m| m.0.eq_ignore_ascii_case(w) || m.1.eq_ignore_ascii_case(w))
}

/// The set on now: None when quiet.
fn current() -> Option<usize> {
    let now = var_text("soundset").unwrap_or("off").trim();
    if now.eq_ignore_ascii_case("off") || now.is_empty() {
        return None;
    }
    if now.eq_ignore_ascii_case("auto") {
        return Some(for_look(var_text("look").unwrap_or("silver").trim()));
    }
    set_number(now)
}

static mut CLIP: [u8; 2 * 24 * 1200] = [0; 2 * 24 * 1200];

/// A rough sine from a phase in thousandths of a turn (no floats needed).
pub(crate) fn sine(p: u32) -> i32 {
    // Bhaskara's approximation on a half turn, mirrored for the other half.
    let h = p % 500;
    let q = (h * (500 - h)) as i64;
    let v = 16 * q * 1000 / (1_250_000 - 4 * q).max(1);
    if p % 1000 < 500 {
        v as i32
    } else {
        -(v as i32)
    }
}

/// Makes the notes into the clip; returns the bytes made.
fn render(set: &Set, notes: &[(u32, u32)]) -> usize {
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
    let mut at = 0usize;
    for &(hz, ms) in notes {
        let n = (24 * ms as usize).min(clip.len() / 2 - at);
        for k in 0..n {
            let v = if hz == 0 {
                0
            } else {
                // Phase in thousandths of a turn.
                let p = ((k as u64 * hz as u64 * 1000 / 24_000) % 1000) as u32;
                let wave = match set.voice {
                    Voice::Sine => sine(p),
                    Voice::Square => {
                        if p < 500 {
                            700
                        } else {
                            -700
                        }
                    }
                    Voice::Triangle => {
                        if p < 500 {
                            p as i32 * 4 - 1000
                        } else {
                            3000 - p as i32 * 4
                        }
                    }
                };
                // 5 ms edges, and the set's fall over the note.
                let edge = (k.min(n - k) as i32 * 1000 / 120).min(1000);
                let left = 1000 - (k as i32 * 1000 / n.max(1) as i32) * set.fall as i32 / 4;
                wave * 6 * edge / 1000 * left / 1000
            };
            let v = v.clamp(-8000, 8000) as i16;
            clip[2 * (at + k)..2 * (at + k) + 2].copy_from_slice(&v.to_le_bytes());
        }
        at += n;
    }
    2 * at
}

/// One of a set's six moments, as it always sounded (the sound fonts
/// of step 1466 keep these).
pub(crate) fn play_legacy(set: usize, moment: usize) {
    play_one(set.min(SETS.len() - 1), moment.min(5));
}

fn play_one(set: usize, moment: usize) {
    let s = &SETS[set];
    crate::access::caption("Zvuk: sistemski zvuk", "Sound: a system sound");
    let bytes = render(s, s.moments[moment]);
    let clip = unsafe { &mut *core::ptr::addr_of_mut!(CLIP) };
    let _ = neo_rt::hardware(crate::KEYBOARD, 40, &mut clip[..bytes]);
}

/// A moment happened (an error in Neo DOS, a job done): its sound, when a
/// set is on. Quiet with `SOUNDSET OFF`.
pub fn moment(word: &str) {
    if let (Some(set), Some(m)) = (current(), moment_number(word)) {
        play_one(set, m);
    }
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    if first.eq_ignore_ascii_case("play") || first.eq_ignore_ascii_case("pusti") {
        let m = w.next().and_then(moment_number).unwrap_or(0);
        let set = w.next().and_then(set_number).or_else(current).unwrap_or(0);
        println!(
            "{} {} · {}",
            tr("Pušta:", "Playing:"),
            tr(MOMENTS[m].1, MOMENTS[m].2),
            tr(SETS[set].sr, SETS[set].en)
        );
        play_one(set, m);
        return;
    }
    let pick = if first.eq_ignore_ascii_case("off") || first.eq_ignore_ascii_case("auto") {
        Some(first)
    } else {
        set_number(first).map(|i| SETS[i].word)
    };
    if let Some(word) = pick {
        let mut lower = [0u8; 8];
        let n = word.len().min(8);
        lower[..n].copy_from_slice(&word.as_bytes()[..n]);
        lower[..n].make_ascii_lowercase();
        let mut line = neo_rt::lang::Txt::new();
        line.push("save soundset ");
        line.push(core::str::from_utf8(&lower[..n]).unwrap_or("off"));
        setenv(line.as_str());
        match current() {
            Some(s) => {
                println!("{} {}", tr("Zvuci:", "Sounds:"), tr(SETS[s].sr, SETS[s].en));
                play_one(s, 0);
            }
            None => println!("{}", tr("Zvuci: tiho.", "Sounds: quiet.")),
        }
        return;
    }
    let now = var_text("soundset").unwrap_or("off");
    println!("{} {}", tr("Zvučni setovi (sada", "Sound sets (now"), now.trim());
    println!("  {}", tr("AUTO prati izgled, OFF tiho)", "AUTO follows the look, OFF quiet)"));
    let on = current();
    for (k, s) in SETS.iter().enumerate() {
        println!("  {} {:<7} {}", if on == Some(k) { '*' } else { ' ' }, s.word, tr(s.sr, s.en));
    }
    print_moments();
    println!("SOUNDSET AUTO|OFF|<{}>, SOUNDSET PLAY <{}> [<set>]", tr("set", "set"), tr("trenutak", "moment"));
}

fn print_moments() {
    let mut line = neo_rt::lang::Txt::new();
    line.push(tr("  Trenuci: ", "  Moments: ").as_str());
    for (k, m) in MOMENTS.iter().enumerate() {
        if k > 0 {
            line.push(", ");
        }
        line.push(m.0);
    }
    println!("{}", line.as_str());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sine_stays_in_range() {
        for p in 0..1000 {
            assert!(sine(p).abs() <= 1000);
        }
        assert!(sine(250) > 990);
    }
}
