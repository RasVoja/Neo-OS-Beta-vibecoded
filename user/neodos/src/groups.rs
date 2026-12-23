//! `INSTALL GROUPS` (step 878): the Installer's screen *What to install*.
//! Groups of programs with their sizes, and three ways to choose: *Standard*
//! (what a weak PC needs), *Everything*, or *My choice*. The choice is
//! kept in `ENVARC:installgroups`, the install plan shows it, and the
//! install guide asks it. Today Neo's own programs are all in *Basics*;
//! the other groups are packages that come with the Treasury as a shelf
//! (step 879) and the Linux box, so their sizes are the planned ones.
//!
//! Inspired by: the NixOS installer's choice of package sets (NixOS,
//! 2003/2006), the Debian tasksel screen (Debian, 2000s, to be checked),
//! the Starter Pack groups (step 244).

use crate::{setenv, tr, var_text};
use neo_rt::{print, println};

/// (word, Serbian, English, planned size in MB, in Standard, what is in it:
/// Serbian, English).
pub(crate) const GROUPS: [(&str, &str, &str, u32, bool, &str, &str); 8] = [
    (
        "basics",
        "Osnovno",
        "Basics",
        40,
        true,
        "Neo DOS, radni sto, Quill, Kalkulator, Fioka, Domar",
        "Neo DOS, the desk, Quill, Calculator, Drawer, Caretaker",
    ),
    ("office", "Kancelarija", "Office", 450, false, "LibreOffice paket, Pretvori u", "LibreOffice package, Convert to"),
    (
        "classroom",
        "Učionica",
        "Classroom",
        300,
        false,
        "Kiwix, GCompris, kamera za školu",
        "Kiwix, GCompris, the camera for school",
    ),
    (
        "creative",
        "Kreativno",
        "Creative",
        900,
        false,
        "NeoPhoto (GIMP), Inkscape, NeoFilm (Kdenlive)",
        "NeoPhoto (GIMP), Inkscape, NeoFilm (Kdenlive)",
    ),
    (
        "games",
        "Igre",
        "Games",
        600,
        false,
        "otvorene igre, OpenXcom sa tvojim podacima",
        "open games, OpenXcom with your own data",
    ),
    (
        "retro",
        "Retro i Arkada",
        "Retro and Arcade",
        350,
        true,
        "Arkada, MAME, Amiga i Atari kutije",
        "Arcade, MAME, Amiga and Atari boxes",
    ),
    (
        "music",
        "Muzika",
        "Music",
        700,
        false,
        "Gramofon, Talas, Produkcija (LMMS, Ardour)",
        "Gramophone, Wave, Production (LMMS, Ardour)",
    ),
    ("develop", "Razvoj", "Develop", 800, false, "Neo BASIC, SDK, Rust, QEMU kutija", "Neo BASIC, SDK, Rust, QEMU box"),
];

pub(crate) fn chosen() -> &'static str {
    // "lite" was the old word (before 23 December 2026: one OS, no Lite).
    match var_text("installgroups") {
        Some(c) if c.eq_ignore_ascii_case("lite") => "standard",
        Some(c) => c,
        None => "standard",
    }
}

/// The standard choice: the groups marked for it (once called Lite).
fn standard(choice: &str) -> bool {
    ["standard", "standardno", "lite", "lajt"].iter().any(|w| choice.eq_ignore_ascii_case(w))
}

pub(crate) fn is_in(choice: &str, k: usize) -> bool {
    let g = &GROUPS[k];
    if choice.eq_ignore_ascii_case("all") || choice.eq_ignore_ascii_case("sve") {
        return true;
    }
    if standard(choice) {
        return g.4;
    }
    // My choice: basics always, then the words given (comma separated).
    k == 0 || choice.split(',').any(|w| w.trim().eq_ignore_ascii_case(g.0))
}

/// The chosen groups in one line, for the install plan.
pub fn plan_line() -> neo_rt::lang::Txt {
    let c = chosen();
    let mut t = neo_rt::lang::Txt::new();
    let mut mb = 0;
    for (k, g) in GROUPS.iter().enumerate() {
        if is_in(c, k) {
            if !t.as_str().is_empty() {
                t.push(", ");
            }
            t.push(tr(g.1, g.2).as_str());
            mb += g.3;
        }
    }
    let mut n = [0u8; 20];
    t.push(" (~");
    t.push(crate::number_text(mb as u64, &mut n));
    t.push(" MB)");
    t
}

pub fn command(arg: &str) {
    let arg = arg.trim();
    if !arg.is_empty() {
        let word = if arg.eq_ignore_ascii_case("sve") || arg.eq_ignore_ascii_case("everything") {
            "all"
        } else if standard(arg) {
            "standard"
        } else {
            arg
        };
        let mine = !(word.eq_ignore_ascii_case("all") || standard(word));
        if mine && word.split(',').any(|w| !GROUPS.iter().any(|g| g.0.eq_ignore_ascii_case(w.trim()))) {
            println!(
                "INSTALL GROUPS: {}",
                tr(
                    "STANDARD, ALL ili grupe sa zarezom (npr. office,music).",
                    "STANDARD, ALL or groups with commas (e.g. office,music)."
                )
            );
            return;
        }
        let mut line = neo_rt::lang::Txt::new();
        line.push("SAVE installgroups ");
        line.push(word);
        setenv(line.as_str());
    }
    let c = chosen();
    println!("{}", tr("Šta da instaliram (INSTALL GROUPS):", "What to install (INSTALL GROUPS):"));
    let mut total = 0;
    for (k, g) in GROUPS.iter().enumerate() {
        let on = is_in(c, k);
        if on {
            total += g.3;
        }
        let name = if crate::dos_lang() >= 2 { g.1 } else { g.2 };
        let pad = 18usize.saturating_sub(name.chars().count());
        print!("  [{}] {:<10} {}", if on { "x" } else { " " }, g.0, tr(g.1, g.2));
        println!("{:pad$} {:>4} MB  {}", "", g.3, tr(g.5, g.6), pad = pad);
    }
    let how = if c.eq_ignore_ascii_case("all") {
        tr("Sve", "Everything")
    } else if standard(c) {
        tr("Standardno", "Standard")
    } else {
        tr("Moj izbor", "My choice")
    };
    println!("{} {}, ~{} MB.", tr("Izbor:", "Choice:"), how, total);
    println!(
        "{}",
        tr(
            "INSTALL GROUPS STANDARD | ALL | office,music...  Danas su Neo programi u grupi Osnovno; ostale grupe stižu sa Riznicom (korak 879), veličine su planirane.",
            "INSTALL GROUPS STANDARD | ALL | office,music...  Today Neo's programs are in Basics; the other groups come with the Treasury (step 879), the sizes are planned ones."
        )
    );
}
