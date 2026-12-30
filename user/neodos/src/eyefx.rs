//! Round 44: eye effects the processor draws, without a 3D driver
//! (docs/EYE-CANDY.md section 9b, steps 432 and 433, the (a) part).
//!
//! - `NIGHT [ON|OFF|1|2|3]` (SR `NOCNO`): the night light, warmer colours
//!   on the whole screen (E30). Off until you turn it on.
//! - `ZOOM [ON|OFF|2|3]` (SR `LUPA`): a lens beside the pointer shows the
//!   place under it two or three times larger (E29).
//! - `CRT [ON|OFF]`: the Neo DOS window as a Galaksija screen, scan lines
//!   and a soft green glow (E33).
//!
//! Each is kept in ENVARC (`nightlight`, `zoom`, `crt`) and comes back at
//! start. The shadows with alpha (E13) and the dimmed windows behind (E9)
//! come with `EFFECTS CALM` and `EFFECTS FULL`.
//!
//! End user: View › Effects and these three words. Power user: they are
//! plain settings (`SETENV SAVE nightlight 2`), sent to the desk with tag
//! EYE_FX; the desk changes only the copy to the screen (night, zoom) or
//! the one window (CRT), so nothing else costs more.
//!
//! Inspired by: f.lux (2009), KDE Night Color (Plasma 5.11, 2017), Zoom in
//! Universal Access (Mac OS X 10.2, 2002), the Galaksija (Voja Antonić,
//! Yugoslavia, 1983).

use crate::{setenv, tr};
use neo_rt::lang::Txt;
use neo_rt::println;

/// One of the three: its ENVARC name, its tag number, the words for off
/// and its levels.
struct Fx {
    env: &'static str,
    which: u64,
    max: u64,
    on: u64,
}

const NIGHT: Fx = Fx { env: "nightlight", which: 1, max: 3, on: 2 };
const ZOOM: Fx = Fx { env: "zoom", which: 2, max: 3, on: 2 };
const CRT: Fx = Fx { env: "crt", which: 3, max: 1, on: 1 };

/// A word as a level: OFF 0, ON the usual one, a digit up to the most.
fn level(fx: &Fx, w: &str) -> Option<u64> {
    let w = w.trim();
    if ["off", "isk", "iskljuci", "0"].iter().any(|o| w.eq_ignore_ascii_case(o)) {
        return Some(0);
    }
    if ["on", "uk", "ukljuci"].iter().any(|o| w.eq_ignore_ascii_case(o)) {
        return Some(fx.on);
    }
    w.parse::<u64>().ok().filter(|n| (1..=fx.max).contains(n)).map(|n| if fx.which == 2 { n.max(2) } else { n })
}

fn now(fx: &Fx) -> u64 {
    crate::var_text(fx.env).and_then(|t| level(fx, t)).unwrap_or(0)
}

fn say(fx: &Fx, n: u64) {
    let (sr, en) = match (fx.which, n) {
        (1, 0) => ("Noćno svetlo: isključeno.", "Night light: off."),
        (1, 1) => ("Noćno svetlo: blago.", "Night light: soft."),
        (1, 2) => ("Noćno svetlo: toplo.", "Night light: warm."),
        (1, _) => ("Noćno svetlo: najtoplije.", "Night light: warmest."),
        (2, 0) => ("Lupa: isključena.", "Zoom: off."),
        (2, 2) => ("Lupa: dva puta veće, pored strelice.", "Zoom: twice as large, beside the pointer."),
        (2, _) => ("Lupa: tri puta veće, pored strelice.", "Zoom: three times as large, beside the pointer."),
        (_, 0) => ("CRT: Neo DOS je opet običan prozor.", "CRT: Neo DOS is a plain window again."),
        _ => (
            "CRT: Neo DOS kao ekran Galaksije (linije i zeleni sjaj).",
            "CRT: Neo DOS as a Galaksija screen (lines and a green glow).",
        ),
    };
    println!("{}", tr(sr, en));
}

fn command(fx: &Fx, arg: &str) {
    let arg = arg.trim();
    if arg.is_empty() {
        say(fx, now(fx));
        let hint = match fx.which {
            1 => tr("NOCNO ON|OFF|1|2|3", "NIGHT ON|OFF|1|2|3"),
            2 => tr("LUPA ON|OFF|2|3", "ZOOM ON|OFF|2|3"),
            _ => tr("CRT ON|OFF", "CRT ON|OFF"),
        };
        println!("{}", hint.as_str());
        return;
    }
    let Some(n) = level(fx, arg) else {
        println!("{}", tr("Ne razumem; probaj ON, OFF ili broj.", "Not understood; try ON, OFF or a number."));
        return;
    };
    let mut line = Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save {} {}", fx.env, n));
    setenv(line.as_str());
    say(fx, n);
}

pub fn night(arg: &str) {
    command(&NIGHT, arg);
}
pub fn zoom(arg: &str) {
    command(&ZOOM, arg);
}
pub fn crt(arg: &str) {
    command(&CRT, arg);
}

/// A kept setting reaches the desk (at start and after SETENV).
pub fn apply_env(name: &str, text: &str) {
    for fx in [&NIGHT, &ZOOM, &CRT] {
        if name.eq_ignore_ascii_case(fx.env) {
            neo_rt::tell_desk(neo_rt::EYE_FX, fx.which, level(fx, text).unwrap_or(0));
        }
    }
}
