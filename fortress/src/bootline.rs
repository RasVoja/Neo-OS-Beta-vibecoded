//! The boot screen's look and its line (steps 445 and 446).
//!
//! While the system starts, the screen shows the name *Neo Boing
//! Platinum OS* with one short line under it (a slogan, docs/THEME-KIT.md
//! section 3) on a backdrop in the colours of the look the desk will
//! have: Neo Silver, the ICE Look or Roots. The look and the language
//! come from the disk's `ENVARC:` (`SETENV SAVE look ice`, `SETENV SAVE
//! lang sr`) or from the kernel command line (`neo.look=roots`,
//! `neo.lang=sr`). Nothing waits for it: it is drawn between the other
//! steps of the boot, in a few milliseconds.
//!
//! Inspired by: the AmigaOS Kickstart and Workbench version lines (1985),
//! the Windows 95 start-up screen (1995), Mac OS 8 "Welcome to Mac OS"
//! (1997), `fortune` (Unix, 1979).

/// The looks, as the display service numbers them: 0 Neo Silver, 1 ICE
/// Look, 2 Roots.
pub const LOOK_NAMES: [&str; 3] = ["Neo Silver", "ICE Look", "Roots"];

/// The look a `look` setting names (the same words Neo DOS takes).
pub fn look_from(text: &str) -> u8 {
    let t = text.trim();
    if ["ice", "ql", "icelook"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
        1
    } else if ["roots", "rasta", "reggae"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
        2
    } else {
        0
    }
}

/// Serbian when a `lang` setting starts with `sr` (sr, srb, srpski).
pub fn serbian_from(text: &str) -> bool {
    text.trim().get(..2).is_some_and(|p| p.eq_ignore_ascii_case("sr"))
}

/// The lines, English and Serbian: the leitmotiv, the Retrofuture lines
/// and Neo Zen (docs/FEATURES.md section 6, RETROFUTURE.md, NEO-ZEN.md).
const LINES: [(&str, &str); 6] = [
    (
        "Ease of look, ease of feel, ease of work, and real fun.",
        "Lako za oko, lako za ruku, lako za rad, i prava zabava.",
    ),
    ("Retrograde to the Future.", "Napred u prošlost."),
    ("Upgraded Nostalgia.", "Nadograđena nostalgija."),
    ("Rewind. Evolve. Fast-Forward.", "Premotaj. Razvij. Ubrzaj."),
    ("Neo Zen: less waiting, more making.", "Neo Zen: manje čekanja, više stvaranja."),
    ("Timeless, yet ahead of time.", "Bezvremeno, a ipak ispred vremena."),
];

/// The Roots look's own line (its `ONELOVE` egg, docs/RASTA-THEME.md).
const ROOTS_LINE: (&str, &str) = ("One love. Neo is for everyone.", "Jedna ljubav. Neo je za svakoga.");

/// The line for this start: one of the lines, picked by the clock (as
/// HAIKU and KOAN do), or the look's own line now and then. `seconds` 0
/// (no clock) gives the leitmotiv.
pub fn pick(seconds: u64, look: u8, serbian: bool) -> &'static str {
    let count = LINES.len() as u64 + u64::from(look == 2);
    let i = (seconds % count) as usize;
    let (en, sr) = if i < LINES.len() { LINES[i] } else { ROOTS_LINE };
    if serbian {
        sr
    } else {
        en
    }
}

/// The same line in letters the serial log and the kernel's text screen
/// show (ASCII): č, ć, š, ž, đ written as c, c, s, z, dj.
pub fn ascii(line: &str) -> alloc::string::String {
    let mut s = alloc::string::String::new();
    for c in line.chars() {
        match c {
            'č' | 'ć' => s.push('c'),
            'Č' | 'Ć' => s.push('C'),
            'š' => s.push('s'),
            'Š' => s.push('S'),
            'ž' => s.push('z'),
            'Ž' => s.push('Z'),
            'đ' => s.push_str("dj"),
            'Đ' => s.push_str("Dj"),
            c if c.is_ascii() => s.push(c),
            _ => s.push('?'),
        }
    }
    s
}
