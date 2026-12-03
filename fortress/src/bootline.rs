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
    // ICE 8 (step 149) starts on the ICE boot screen too.
    if ["ice", "ql", "icelook", "ice4", "mode4", "ice8", "ql8", "mode8"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
        1
    } else if ["roots", "rasta", "reggae"].iter().any(|w| t.eq_ignore_ascii_case(w)) {
        2
    } else {
        0
    }
}

/// Serbian when a `lang` setting starts with `sr` (sr, srb, srpski).
pub fn serbian_from(text: &str) -> bool {
    // sr, and since step 372 cyr or ср for Serbian in Cyrillic (the boot
    // screen's lines stay in Latin for now).
    let t = text.trim();
    t.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("sr")) || t.eq_ignore_ascii_case("cyr") || t.starts_with("ср")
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

/// Dijana's words on the boot screen (step 447), English and Serbian:
/// short, calm, never a warning, and different in each look. A guest
/// resident brings a picture and words of its own (the Snake of the
/// Crystal look and of Roots, `running-snake-djnick`, once its files and
/// DJ Nick's written OK arrive); none of those lines are used here.
/// Inspired by: Clippy turned around (Microsoft Office 97): she speaks
/// once and keeps quiet.
const HELLO_SILVER: [(&str, &str); 5] = [
    ("Dijana: Hi! I am setting up your desk, just a moment.", "Dijana: Zdravo! Spremam ti sto, samo trenutak."),
    ("Dijana: Sniffing out your disks, keys and mice...", "Dijana: Njuškam diskove, tastere i miševe..."),
    (
        "Dijana: The coffee is not poured yet and we are almost there.",
        "Dijana: Kafa još nije sipana, a skoro smo gotovi.",
    ),
    ("Dijana: Good to see you again!", "Dijana: Drago mi je što smo opet zajedno!"),
    ("Dijana: Tail up, ears up, the desk is coming.", "Dijana: Rep gore, uši gore, sto stiže."),
];
const HELLO_ICE: [(&str, &str); 3] = [
    ("Dijana: Starting like it is 1984, only faster.", "Dijana: Palim se kao 1984, samo brže."),
    ("Dijana: Black paper, green strip, the ink is ready.", "Dijana: Crni papir, zelena traka, mastilo je spremno."),
    ("Dijana: Microdrives? No need, this is quicker.", "Dijana: Mikrodrajvovi? Nema potrebe, ovo je brže."),
];
const HELLO_ROOTS: [(&str, &str); 3] = [
    (
        "Dijana: Easy now, the desk warms up like an old valve amp.",
        "Dijana: Polako, sto se greje kao staro lampaško pojačalo.",
    ),
    ("Dijana: Bass first, then the desk.", "Dijana: Prvo bas, pa sto."),
    ("Dijana: No rush, the good things come on the off-beat.", "Dijana: Bez žurbe, dobre stvari stižu na kontru."),
];

/// Dijana's words for this start in this look, picked by the clock (a
/// different turn than the line under the name).
pub fn hello(seconds: u64, look: u8, serbian: bool) -> &'static str {
    let list: &[(&str, &str)] = match look {
        1 => &HELLO_ICE,
        2 => &HELLO_ROOTS,
        _ => &HELLO_SILVER,
    };
    let (en, sr) = list[(seconds / 7 % list.len() as u64) as usize];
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
