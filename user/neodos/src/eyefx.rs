//! Round 44: eye effects the processor draws, without a 3D driver
//! (docs/EYE-CANDY.md section 9b, steps 432 and 433, the (a) part).
//!
//! - `NIGHT [ON|OFF|1|2|3]` (SR `NOCNO`): the night light, warmer colours
//!   on the whole screen (E30). Off until you turn it on.
//! - `ZOOM [ON|OFF|1.5..8] [LENS|FULL] [INVERT]` (SR `LUPA`, step 1503):
//!   a lens beside the pointer shows the place under it larger (E29), or
//!   the whole screen is larger and follows the pointer and the window in
//!   focus. Win+plus, Win+minus and Win+Esc do the same until the restart.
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
const ZOOM: Fx = Fx { env: "zoom", which: 2, max: 8, on: 20 };
const CRT: Fx = Fx { env: "crt", which: 3, max: 1, on: 1 };

/// A word as a level: OFF 0, ON the usual one, a digit up to the most.
fn level(fx: &Fx, w: &str) -> Option<u64> {
    if fx.which == 2 {
        return zoom_level(0, w).map(|(z, _)| z);
    }
    let w = w.trim();
    if ["off", "isk", "iskljuci", "0"].iter().any(|o| w.eq_ignore_ascii_case(o)) {
        return Some(0);
    }
    if ["on", "uk", "ukljuci"].iter().any(|o| w.eq_ignore_ascii_case(o)) {
        return Some(fx.on);
    }
    w.parse::<u64>().ok().filter(|n| (1..=fx.max).contains(n))
}

/// The whole screen, not a lens (EYE_FX 2).
const WHOLE: u64 = 0x100;

/// ZOOM's words over what it was: tenths, plus WHOLE; and whether INVERT
/// was asked. The smallest is 1.5, the largest 8.
fn zoom_level(was: u64, words: &str) -> Option<(u64, bool)> {
    let (mut z, mut whole, mut invert) = (was & 0xFF, was & WHOLE, false);
    let is = |w: &str, list: &[&str]| list.iter().any(|o| w.eq_ignore_ascii_case(o));
    for w in words.split_whitespace() {
        if is(w, &["off", "isk", "iskljuci", "0"]) {
            z = 0;
        } else if is(w, &["on", "uk", "ukljuci"]) {
            z = if z == 0 { ZOOM.on } else { z };
        } else if is(w, &["lens", "sociva", "sočiva"]) {
            (whole, z) = (0, if z == 0 { ZOOM.on } else { z });
        } else if is(w, &["full", "ceo", "ekran"]) {
            (whole, z) = (WHOLE, if z == 0 { ZOOM.on } else { z });
        } else if is(w, &["invert", "obrni"]) {
            invert = true;
        } else {
            // 2, 1.5 or 1,5.
            let (a, b) = w.split_once(['.', ',']).unwrap_or((w, "0"));
            let n = a.parse::<u64>().ok()?.checked_mul(10)?.checked_add(b.parse::<u64>().ok().filter(|b| *b < 10)?)?;
            z = Some(n).filter(|n| (15..=ZOOM.max * 10).contains(n))?;
        }
    }
    Some((z | whole, invert))
}

/// `ZOOM` with its words (step 1503).
fn zoom_command(arg: &str) {
    let was = now(&ZOOM);
    if arg.trim().is_empty() {
        say_zoom(was);
        println!(
            "{}",
            tr(
                "LUPA ON|OFF|1.5..8 [LENS|FULL] [INVERT]; Win i plus, minus, Esc.",
                "ZOOM ON|OFF|1.5..8 [LENS|FULL] [INVERT]; Win and plus, minus, Esc."
            )
        );
        return;
    }
    let Some((n, invert)) = zoom_level(was, arg) else {
        println!("{}", tr("Ne razumem; probaj ON, OFF ili 1.5 do 8.", "Not understood; try ON, OFF or 1.5 to 8."));
        return;
    };
    if invert {
        let on = crate::access::invert();
        println!(
            "{}",
            if on {
                tr("Lupa: boje u sočivu su obrnute.", "Zoom: the lens's colours are turned over.")
            } else {
                tr("Lupa: boje u sočivu su obične.", "Zoom: the lens's colours are as they are.")
            }
        );
    }
    let mut line = Txt::new();
    let _ = match n & 0xFF {
        0 => core::fmt::Write::write_fmt(&mut line, format_args!("save zoom off")),
        z => core::fmt::Write::write_fmt(
            &mut line,
            format_args!("save zoom {}.{}{}", z / 10, z % 10, if n & WHOLE != 0 { " full" } else { "" }),
        ),
    };
    setenv(line.as_str());
    say_zoom(n);
}

fn say_zoom(n: u64) {
    let z = n & 0xFF;
    if z == 0 {
        println!("{}", tr("Lupa: isključena.", "Zoom: off."));
        return;
    }
    println!(
        "{} {}.{}x, {}",
        tr("Lupa:", "Zoom:"),
        z / 10,
        z % 10,
        if n & WHOLE != 0 {
            tr("ceo ekran, prati pokazivač.", "the whole screen, following the pointer.")
        } else {
            tr("pored pokazivača.", "beside the pointer.")
        }
    );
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
    zoom_command(arg);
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
