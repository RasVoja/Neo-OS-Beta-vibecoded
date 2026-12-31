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
use neo_sound::SETS;

const MOMENTS: [(&str, &str, &str); 6] = [
    ("start", "Početak", "Start"),
    ("open", "Otvaranje", "Open"),
    ("close", "Zatvaranje", "Close"),
    ("error", "Greška", "Error"),
    ("mail", "Pošta", "Mail"),
    ("done", "Gotovo", "Done"),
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

fn play_one(set: usize, moment: usize) {
    let s = &SETS[set];
    crate::access::caption("Zvuk: sistemski zvuk", "Sound: a system sound");
    crate::soundfont::play_notes(s.voice, s.fall, s.moments[moment]);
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
