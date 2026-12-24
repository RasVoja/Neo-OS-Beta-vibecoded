//! The looks of round 8 (23 December 2026): `CLASH` for the Spectrum look
//! (step 308) and `ICE STIPPLE` for the ICE Look (step 267, THEMES.md Q3).
//! The looks themselves (Ambient, AmigaOS 4, Workbench, AROS, Gold
//! Cabinet, GEOS, Spectrum, SymbOS, Grey Office 2000) live in
//! neo-look.library and are chosen as every look: View › Choose a look,
//! Win+L, `SETENV SAVE look spectrum`, `LOOKMENU`.
//!
//! Inspired by: the ZX Spectrum's attribute clash and tape loading border
//! (Sinclair Research, 1982 and 1986), QL colour stipples (Sinclair, 1984).

use crate::{setenv, tr, var_value};
use neo_rt::println;

/// CLASH: three seconds of loading stripes on the border, and a few cells
/// of colour clash on the paper. In other looks it says how to see it.
pub fn clash() {
    let look = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).map_or(0, crate::look_number);
    neo_rt::tell_desk(neo_rt::LOOK_FX, 1, 0);
    println!("LOAD \"\"");
    if look == neo_look::number("spectrum") {
        println!(
            "{}",
            tr(
                "Program: NEO. Pruge na ivici tri sekunde, i malo sudara boja: dve boje u svakom polju 8 x 8.",
                "Program: NEO. Stripes on the border for three seconds, and some colour clash: two colours to each 8 x 8 cell."
            )
        );
    } else {
        println!(
            "{}",
            tr(
                "CLASH se vidi u izgledu Spectrum: SETENV SAVE look spectrum (ili Win+L).",
                "CLASH shows in the Spectrum look: SETENV SAVE look spectrum (or Win+L)."
            )
        );
    }
}

/// ICE STIPPLE ON|OFF: a fine two-colour pattern on the ICE desk.
pub fn ice(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("stipple") && !what.eq_ignore_ascii_case("sara") {
        let on = var_value(b"icestipple").is_some_and(|t| t.eq_ignore_ascii_case(b"on"));
        println!(
            "{} {}",
            tr("ICE šara na stolu:", "ICE stipple on the desk:"),
            if on { tr("uključena", "on") } else { tr("isključena", "off") }
        );
        println!("ICE STIPPLE ON|OFF");
        return;
    }
    let on = value.eq_ignore_ascii_case("on") || value.eq_ignore_ascii_case("da");
    setenv(if on { "save icestipple on" } else { "save icestipple off" });
    println!(
        "{}",
        if on {
            tr(
                "ICE šara: dve boje u sitnom šahu, kao na QL-u.",
                "ICE stipple: two colours in a fine check, as on the QL.",
            )
        } else {
            tr("ICE šara isključena: miran crni sto.", "ICE stipple off: a calm black desk.")
        }
    );
}
