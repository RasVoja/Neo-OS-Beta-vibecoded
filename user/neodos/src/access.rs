//! Accessibility, first slices (steps 150 to 154): one place, `ACCESS`
//! (Neo › Accessibility), for the high-contrast look (150), the keyboard
//! alone with a focus ring (151), sticky keys (152), a larger pointer and
//! calm motion (153), all kept together in `ENVARC:access` and put back at
//! every start (154). Step 159, first slice: `ACCESS CAPTIONS` shows every
//! sound Neo plays as words on the desk.
//!
//! Round 8 (23 December 2026): step 155 `ACCESS SCALE 100..300`, the whole
//! interface larger (the desk drawn bigger, pixel for pixel, as far as the
//! screen allows); step 156 `ACCESS READER ON`, the reader line: what is
//! under the pointer, named large at the top of the desk (the first piece
//! of the screen reader); step 157 `ACCESS TEXT 1|2|3`, the text of Neo
//! DOS and of the reader line larger, apart from the scale; step 158
//! `ACCESS LARGE ON`, the large profile: all of it in one switch (scale
//! as big as the screen allows up to 200 %, pointer 2x, text 2x, the focus
//! ring), and OFF puts back what was before.
//!
//! Inspired by: Easy Access (Mac System 6, 1988), Windows 95 Accessibility
//! Options (StickyKeys, High Contrast, 1995), WCAG 2.0 (W3C, 2008; contrast
//! of at least 7 to 1 for AAA), GNOME's Universal Access (2000s), the
//! `prefers-reduced-motion` setting (macOS 10.12 and the web, 2016 to 2017).

use crate::{effects, look_number, setenv, tr, var_value};
use neo_rt::println;

/// The words kept in ENVARC:access: "pointer=2 sticky focus".
struct Access {
    pointer: u64,
    sticky: bool,
    focus: bool,
    /// Step 159: every sound also shown on the desk as words.
    captions: bool,
    /// Step 155: the interface scale in percent.
    scale: u64,
    /// Step 156: the reader line.
    reader: bool,
    /// Step 157: the text size (1 to 3).
    text: u64,
    /// Step 158: the large profile is on.
    large: bool,
    /// Step 1501: high contrast is black on white, not white on black.
    light: bool,
    /// Step 1502: the pointer, 0 as the look has it, 1 black with a white
    /// edge, 2 white with a black edge.
    ink: u64,
    /// Step 1503: the lens's colours turned over.
    invert: bool,
    /// Step 1507: colours for the eye, 0 off, 1 protan, 2 deutan, 3
    /// tritan, 4 grey; and whether pictures change too.
    colours: u64,
    whole: bool,
    /// Step 1507: the readable font.
    readable: bool,
    /// Step 1508: the on-screen keyboard, at the top, and how long the
    /// pointer rests on a key to type it (ms, 0 only by a click).
    osk: bool,
    top: bool,
    dwell: u64,
}

/// The words of ENVARC:access, whole and short. A variable holds 64
/// letters, so with many of them on the short ones are saved.
const WORDS: [(&str, &str); 18] = [
    ("pointer=", "p="),
    ("sticky", "st"),
    ("focus", "fo"),
    ("captions", "ca"),
    ("scale=", "s="),
    ("reader", "re"),
    ("text=", "t="),
    ("large", "la"),
    ("light", "li"),
    ("black", "bl"),
    ("white", "wh"),
    ("invert", "in"),
    ("colours=", "c="),
    ("screen", "sc"),
    ("readable", "rf"),
    ("keyboard", "kb"),
    ("top", "tp"),
    ("dwell=", "d="),
];

fn parse(text: &str) -> Access {
    let mut a = Access {
        pointer: 1,
        sticky: false,
        focus: false,
        captions: false,
        scale: 100,
        reader: false,
        text: 1,
        large: false,
        light: false,
        ink: 0,
        invert: false,
        colours: 0,
        whole: false,
        readable: false,
        osk: false,
        top: false,
        dwell: 0,
    };
    for w in text.split_whitespace() {
        let (word, n) = w.split_once('=').unwrap_or((w, ""));
        let n = n.parse::<u64>();
        let Some(k) = WORDS.iter().position(|(long, short)| {
            long.trim_end_matches('=').eq_ignore_ascii_case(word)
                || short.trim_end_matches('=').eq_ignore_ascii_case(word)
        }) else {
            continue;
        };
        match k {
            0 => a.pointer = n.unwrap_or(1).clamp(1, 3),
            1 => a.sticky = true,
            2 => a.focus = true,
            3 => a.captions = true,
            4 => a.scale = n.unwrap_or(100).clamp(100, 300),
            5 => a.reader = true,
            6 => a.text = n.unwrap_or(1).clamp(1, 3),
            7 => a.large = true,
            8 => a.light = true,
            9 => a.ink = 1,
            10 => a.ink = 2,
            11 => a.invert = true,
            12 => a.colours = n.unwrap_or(0).min(4),
            13 => a.whole = true,
            14 => a.readable = true,
            15 => a.osk = true,
            16 => a.top = true,
            _ => a.dwell = n.unwrap_or(0).min(5_000),
        }
    }
    a
}

fn now() -> Access {
    parse(var_value(b"access").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or(""))
}

/// Puts the settings to work: the keyboard drivers (sticky keys) and the
/// desk (pointer size, focus ring). Called when ENVARC:access is loaded
/// at start and after every change.
pub fn apply(text: &str) {
    let a = parse(text);
    let _ = neo_rt::keyboard_layout(crate::KEYBOARD, if a.sticky { neo_rt::STICKY_ON } else { neo_rt::STICKY_OFF });
    neo_rt::tell_desk(neo_rt::ACCESS, a.pointer, a.focus as u64);
    // Round 8: scale, reader line, text size (steps 155 to 157).
    if SCALE_NOW.swap(a.scale, core::sync::atomic::Ordering::Relaxed) != a.scale {
        neo_rt::tell_desk(neo_rt::ACCESS_MORE, 1, a.scale);
    }
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 2, a.reader as u64);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 3, a.text);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 4, !a.light as u64);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 5, a.ink);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 6, a.invert as u64);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 7, a.colours | (a.whole as u64) << 8);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 8, a.readable as u64);
    neo_rt::tell_desk(neo_rt::ACCESS_MORE, 9, a.osk as u64 | (a.top as u64) << 1 | a.dwell << 8);
    // The text of Neo DOS's window (the terminal reads ESC # n), only when
    // it changes, so the serial console sees nothing new otherwise.
    if TEXT_NOW.swap(a.text, core::sync::atomic::Ordering::Relaxed) != a.text {
        neo_rt::print!("\x1b#{}", a.text);
    }
}

/// The scale the desk was last told (100 at start).
static SCALE_NOW: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(100);
/// The text size the terminal was last told (1 at start).
static TEXT_NOW: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(1);

fn save(a: &Access) {
    let line = |short: bool| {
        let mut line = neo_rt::lang::Txt::new();
        line.push("save access");
        let words = [
            (true, a.pointer),
            (a.sticky, 0),
            (a.focus, 0),
            (a.captions, 0),
            (a.scale != 100, a.scale),
            (a.reader, 0),
            (a.text != 1, a.text),
            (a.large, 0),
            (a.light, 0),
            (a.ink == 1, 0),
            (a.ink == 2, 0),
            (a.invert, 0),
            (a.colours != 0, a.colours),
            (a.whole, 0),
            (a.readable, 0),
            (a.osk, 0),
            (a.top, 0),
            (a.dwell != 0, a.dwell),
        ];
        for ((on, n), (long, brief)) in words.into_iter().zip(WORDS) {
            if on {
                line.push(" ");
                line.push(if short { brief } else { long });
                if long.ends_with('=') {
                    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{n}"));
                }
            }
        }
        line
    };
    let whole = line(false);
    let fits = whole.as_str().len() <= "save access ".len() + crate::VAR_TEXT;
    setenv(if fits { whole } else { line(true) }.as_str());
}

fn on_off(b: bool) -> neo_rt::lang::Txt {
    if b {
        tr("uključeno", "on")
    } else {
        tr("isključeno", "off")
    }
}

/// The pointer's colour in words (step 1502).
fn ink(k: u64) -> neo_rt::lang::Txt {
    match k {
        1 => tr("crn sa belom ivicom", "black with a white edge"),
        2 => tr("beo sa crnom ivicom", "white with a black edge"),
        _ => tr("kako izgled kaže", "as the look has it"),
    }
}

/// The colours of step 1507 in words.
fn eye(a: &Access) -> neo_rt::lang::Txt {
    let mut t = match a.colours {
        1 => tr("protan (crvena slabija)", "protan (red is weaker)"),
        2 => tr("deutan (zelena slabija)", "deutan (green is weaker)"),
        3 => tr("tritan (plava slabija)", "tritan (blue is weaker)"),
        4 => tr("nijanse sive", "shades of grey"),
        _ => return on_off(false),
    };
    t.push(
        if a.whole { tr(", ceo ekran", ", the whole screen") } else { tr(", samo programi", ", programs only") }
            .as_str(),
    );
    t
}

/// `ZOOM INVERT` (step 1503): the lens's colours turned over, or back.
pub fn invert() -> bool {
    let mut a = now();
    a.invert = !a.invert;
    save(&a);
    a.invert
}

fn yes(w: &str) -> Option<bool> {
    if ["on", "da", "yes", "1", "ukljuci"].iter().any(|x| x.eq_ignore_ascii_case(w)) {
        Some(true)
    } else if ["off", "ne", "no", "0", "iskljuci"].iter().any(|x| x.eq_ignore_ascii_case(w)) {
        Some(false)
    } else {
        None
    }
}

/// `OSK [ON|OFF|TOGGLE|TOP|BOTTOM|DWELL <ms>|OFF]` / `EKRANTASTATURA`
/// (step 1508): the on-screen keyboard.
pub fn osk(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    let is = |list: &[&str]| list.iter().any(|x| x.eq_ignore_ascii_case(what));
    let mut a = now();
    if is(&["toggle", "promeni"]) {
        a.osk = !a.osk;
    } else if is(&["top", "gore"]) {
        a.top = true;
    } else if is(&["bottom", "dole"]) {
        a.top = false;
    } else if is(&["dwell", "zadrzi", "zadrži"]) {
        a.dwell = match value.parse::<u64>() {
            Ok(n @ 300..=5_000) => n,
            _ if yes(value) == Some(false) => 0,
            _ => {
                println!(
                    "OSK DWELL 300..5000 | OFF ({})",
                    tr("milisekunde, npr. 900", "milliseconds, for example 900")
                );
                return;
            }
        };
    } else if let Some(on) = yes(what) {
        a.osk = on;
    } else {
        println!(
            "{} {}, {}, {}",
            tr("Tastatura na ekranu:", "On-screen keyboard:"),
            on_off(a.osk),
            if a.top { tr("gore", "at the top") } else { tr("dole", "at the bottom") },
            if a.dwell == 0 { tr("na klik", "by a click") } else { tr("zadržavanjem", "by resting on a key") }
        );
        println!("  OSK ON | OFF | TOP | BOTTOM | DWELL 900 | DWELL OFF");
        println!(
            "  {}",
            tr(
                "Kuca u program ispred, po rasporedu sa Trake. Shift, Ctrl, Alt i Win važe za sledeći taster.",
                "Types into the program in front, in the Bar's layout. Shift, Ctrl, Alt and Win hold for the next key."
            )
        );
        return;
    }
    save(&a);
}

/// ACCESS [CONTRAST|MOTION|POINTER|STICKY|FOCUS <value>|KEYS].
pub fn access(arg: &str) {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let value = w.next().unwrap_or("");
    let mut a = now();
    let is = |name: &str, sr: &str| what.eq_ignore_ascii_case(name) || what.eq_ignore_ascii_case(sr);
    if what.is_empty() {
        let look = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("silver");
        let effects_now = var_value(b"effects").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("calm");
        let reduced = effects_now.split_whitespace().any(|w| w.eq_ignore_ascii_case("reduced"));
        println!("{}", tr("Pristupačnost (ACCESS):", "Accessibility (ACCESS):"));
        println!(
            "  {:<24} {}   ACCESS CONTRAST DARK|LIGHT|OFF",
            tr("Visok kontrast", "High contrast").as_str(),
            match (look_number(look) == crate::CONTRAST_LOOK, a.light) {
                (false, _) => on_off(false),
                (true, false) => tr("belo na crnom", "white on black"),
                (true, true) => tr("crno na belom", "black on white"),
            }
        );
        println!(
            "  {:<24} {}   ACCESS MOTION OFF|ON",
            tr("Smanjeno kretanje", "Reduced motion").as_str(),
            on_off(reduced)
        );
        println!("  {:<24} {}x   ACCESS POINTER 1|2|3", tr("Veličina pokazivača", "Pointer size").as_str(), a.pointer);
        println!(
            "  {:<24} {}   ACCESS POINTER BLACK|WHITE|LOOK",
            tr("Boja pokazivača", "Pointer colour").as_str(),
            ink(a.ink)
        );
        println!(
            "  {:<24} {}   ACCESS COLOURS DEUTAN [SCREEN]",
            tr("Boje za tvoje oko", "Colours for your eye").as_str(),
            eye(&a)
        );
        println!(
            "  {:<24} {}   ACCESS FONT READABLE|USUAL",
            tr("Čitljiviji font", "Readable font").as_str(),
            on_off(a.readable)
        );
        println!(
            "  {:<24} {}   ACCESS STICKY ON|OFF",
            tr("Lepljivi tasteri", "Sticky keys").as_str(),
            on_off(a.sticky)
        );
        println!("  {:<24} {}   ACCESS FOCUS ON|OFF", tr("Okvir fokusa", "Focus ring").as_str(), on_off(a.focus));
        println!(
            "  {:<24} {}   ACCESS CAPTIONS ON|OFF",
            tr("Zvuci i na ekranu", "Sounds shown on screen").as_str(),
            on_off(a.captions)
        );
        println!("  {:<24} {} %   ACCESS SCALE 100..300", tr("Uvećanje", "Scale").as_str(), a.scale);
        println!("  {:<24} {}   ACCESS READER ON|OFF", tr("Linija čitača", "Reader line").as_str(), on_off(a.reader));
        println!("  {:<24} {}x   ACCESS TEXT 1|2|3", tr("Veličina teksta", "Text size").as_str(), a.text);
        println!("  {:<24} {}   ACCESS LARGE ON|OFF", tr("Krupan profil", "Large profile").as_str(), on_off(a.large));
        println!(
            "{}",
            tr(
                "ACCESS SLOW, BOUNCE, MOUSEKEYS, KEYREPEAT, MOUSE, HANDS: tasteri i miš po tvojoj ruci.\nACCESS KEYS: sve što se radi samo tastaturom. Sve se čuva u ENVARC:access i vraća pri startu.",
                "ACCESS SLOW, BOUNCE, MOUSEKEYS, KEYREPEAT, MOUSE, HANDS: keys and the mouse for your hand.\nACCESS KEYS: everything the keyboard alone can do. Everything is kept in ENVARC:access and comes back at start."
            )
        );
        return;
    }
    // Step 1505: slow, bounce and mouse keys, kept with the mouse's settings.
    if crate::hands::access(what, value) {
        return;
    }
    if is("keys", "tasteri") {
        println!("{}", tr("Samo tastatura (korak 151):", "The keyboard alone (step 151):"));
        let keys: [(&str, &str, &str); 11] = [
            ("Win", "otvara Neo meni", "opens the Neo menu"),
            ("Win+Tab", "svi prozori odjednom (Alt+Tab: sledeći)", "all windows at a glance (Alt+Tab: the next)"),
            ("Win+H", "skloni prozor u Traku", "hides the window into the Bar"),
            ("Win+W", "zatvori prozor", "closes the window"),
            ("Win+F", "prozor preko celog ekrana", "the window full screen"),
            ("Win+L", "sledeći izgled", "the next look"),
            ("Win+E", "efekti isključeni i nazad", "effects off and back"),
            ("Win+plus", "lupa, veća (Win+minus manja, Win+Esc gasi)", "magnifier, more (Win+minus less, Win+Esc off)"),
            ("Shift+F10", "meni desnog klika", "the right-click menu"),
            ("Alt+Shift", "raspored tastature", "the keyboard layout"),
            ("Shift+Alt+Alt", "topli restart", "the warm restart"),
        ];
        for (k, sr, en) in keys {
            println!("  {:<14} {}", k, tr(sr, en));
        }
        println!(
            "{}",
            tr(
                "Sa lepljivim tasterima (ACCESS STICKY ON) Win, Shift, Ctrl i Alt se pritisnu jednom pa drže za sledeći taster; dva puta pušta.",
                "With sticky keys (ACCESS STICKY ON) Win, Shift, Ctrl and Alt are pressed once and held for the next key; twice lets go."
            )
        );
        return;
    }
    if is("contrast", "kontrast") {
        // Step 1501: white on black is what ON means.
        let light = ["light", "svetli", "svetlo"].iter().any(|x| x.eq_ignore_ascii_case(value));
        let dark = ["dark", "tamni", "tamno"].iter().any(|x| x.eq_ignore_ascii_case(value));
        let Some(on) = yes(if light || dark { "on" } else { value }) else {
            println!("ACCESS CONTRAST DARK|LIGHT|OFF");
            return;
        };
        if on && a.light != light {
            a.light = light;
            save(&a);
        }
        // The look before high contrast comes back with OFF.
        if on {
            let before = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("silver");
            if look_number(before) != crate::CONTRAST_LOOK {
                let mut l = neo_rt::lang::Txt::new();
                l.push("save lookbefore ");
                l.push(before);
                setenv(l.as_str());
            }
            setenv("save look contrast");
        } else {
            let before = var_value(b"lookbefore").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("silver");
            let mut l = neo_rt::lang::Txt::new();
            l.push("save look ");
            l.push(if look_number(before) == crate::CONTRAST_LOOK { "silver" } else { before });
            setenv(l.as_str());
        }
        return;
    }
    if is("motion", "kretanje") {
        // MOTION OFF is *reduced motion* on (EFFECTS REDUCED ON).
        let Some(on) = yes(value) else {
            println!("ACCESS MOTION OFF|ON");
            return;
        };
        effects(if on { "reduced off" } else { "reduced on" });
        return;
    }
    if is("pointer", "pokazivac") {
        match value.parse::<u64>() {
            Ok(n @ 1..=3) => a.pointer = n,
            _ => {
                let word = |list: &[&str]| list.iter().any(|x| x.eq_ignore_ascii_case(value));
                a.ink = if word(&["black", "crni", "crno"]) {
                    1
                } else if word(&["white", "beli", "belo"]) {
                    2
                } else if word(&["look", "izgled"]) {
                    0
                } else {
                    println!("ACCESS POINTER 1|2|3|BLACK|WHITE|LOOK");
                    return;
                };
            }
        }
        println!("{} {}x, {}", tr("Pokazivač:", "Pointer:"), a.pointer, ink(a.ink));
    } else if is("colours", "boje") || is("colors", "boja") {
        // Step 1507. The second word says how far: programs or the screen.
        let kinds: [&[&str]; 5] = [
            &["off", "iskljuci", "ne", "0"],
            &["protan", "red", "crvena"],
            &["deutan", "green", "zelena"],
            &["tritan", "blue", "plava"],
            &["grey", "gray", "siva", "sivo"],
        ];
        let same = ["same", "isto"].iter().any(|x| x.eq_ignore_ascii_case(value)).then_some(a.colours as usize);
        let Some(k) = same.or_else(|| kinds.iter().position(|l| l.iter().any(|x| x.eq_ignore_ascii_case(value))))
        else {
            println!("ACCESS COLOURS PROTAN|DEUTAN|TRITAN|GREY [SCREEN|PROGRAMS] | OFF");
            println!(
                "  {}",
                tr(
                    "PROTAN: crvena slabija. DEUTAN: zelena slabija (najčešće). TRITAN: plava slabija.",
                    "PROTAN: red is weaker. DEUTAN: green is weaker (the most common). TRITAN: blue is weaker."
                )
            );
            println!(
                "  {}",
                tr(
                    "PROGRAMS menja dugmad, lampice i grafikone; SCREEN menja i slike i filmove.",
                    "PROGRAMS changes buttons, lamps and charts; SCREEN changes pictures and films too."
                )
            );
            return;
        };
        a.colours = k as u64;
        // With no second word the reach stays as it was (grey: the screen).
        match w.next() {
            Some(x) if ["screen", "ekran", "all", "sve"].iter().any(|y| y.eq_ignore_ascii_case(x)) => a.whole = true,
            Some(x) if ["programs", "programi"].iter().any(|y| y.eq_ignore_ascii_case(x)) => a.whole = false,
            _ if k == 4 => a.whole = true,
            _ => {}
        }
        println!("{} {}", tr("Boje:", "Colours:"), eye(&a));
    } else if is("font", "slova") {
        let word = |l: &[&str]| l.iter().any(|x| x.eq_ignore_ascii_case(value));
        a.readable = if word(&["readable", "citljiv", "čitljiv", "on", "da"]) {
            true
        } else if word(&["usual", "obican", "običan", "off", "ne"]) {
            false
        } else {
            println!("ACCESS FONT READABLE|USUAL");
            return;
        };
        println!(
            "{} {}",
            tr("Font:", "Font:"),
            if a.readable {
                tr(
                    "Atkinson Hyperlegible (ćirilica ostaje u običnom fontu)",
                    "Atkinson Hyperlegible (Cyrillic stays in the usual font)",
                )
            } else {
                tr("običan", "the usual one")
            }
        );
    } else if is("sticky", "lepljivi") {
        let Some(on) = yes(value) else {
            println!("ACCESS STICKY ON|OFF");
            return;
        };
        a.sticky = on;
        println!("{} {}", tr("Lepljivi tasteri:", "Sticky keys:"), on_off(on));
    } else if is("focus", "fokus") {
        let Some(on) = yes(value) else {
            println!("ACCESS FOCUS ON|OFF");
            return;
        };
        a.focus = on;
        println!("{} {}", tr("Okvir fokusa:", "Focus ring:"), on_off(on));
    } else if is("captions", "titlovi") {
        let Some(on) = yes(value) else {
            println!("ACCESS CAPTIONS ON|OFF");
            return;
        };
        a.captions = on;
        println!(
            "{} {}",
            tr("Zvuci i na ekranu (obaveštenje na radnom stolu):", "Sounds shown on screen (a note on the desk):"),
            on_off(on)
        );
    } else if is("scale", "uvecanje") {
        match value.trim_end_matches('%').parse::<u64>() {
            Ok(n @ 100..=300) => a.scale = n,
            _ => {
                println!("ACCESS SCALE 100..300 ({})", tr("procenat, npr. 150", "percent, for example 150").as_str());
                return;
            }
        }
        println!(
            "{} {} % {}",
            tr("Uvećanje:", "Scale:"),
            a.scale,
            tr(
                "(koliko ekran dozvoljava: sto ostaje bar 800 x 600)",
                "(as far as the screen allows: the desk stays at least 800 x 600)"
            )
        );
    } else if is("reader", "citac") {
        let Some(on) = yes(value) else {
            println!("ACCESS READER ON|OFF");
            return;
        };
        a.reader = on;
        println!(
            "{} {}",
            tr(
                "Linija čitača (šta je pod pokazivačem, krupno gore):",
                "Reader line (what is under the pointer, large at the top):"
            ),
            on_off(on)
        );
    } else if is("text", "tekst") {
        match value.parse::<u64>() {
            Ok(n @ 1..=3) => a.text = n,
            _ => {
                println!("ACCESS TEXT 1|2|3");
                return;
            }
        }
        println!("{} {}x", tr("Veličina teksta:", "Text size:"), a.text);
    } else if is("large", "krupno") {
        let Some(on) = yes(value) else {
            println!("ACCESS LARGE ON|OFF");
            return;
        };
        if on && !a.large {
            // What was before is kept, so OFF can put it back.
            let mut l = neo_rt::lang::Txt::new();
            let look = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("silver");
            let contrast = look_number(look) == crate::CONTRAST_LOOK;
            let _ = core::fmt::Write::write_fmt(
                &mut l,
                format_args!(
                    "save accessbefore {} {} {} {} {}",
                    a.scale, a.pointer, a.text, a.focus as u8, contrast as u8
                ),
            );
            setenv(l.as_str());
            // Step 1501: the strong contrast comes with it, white on black.
            if !contrast {
                access("contrast dark");
                a.light = false;
            }
            (a.scale, a.pointer, a.text, a.focus, a.large) = (200, 2, 2, true, true);
        } else if !on && a.large {
            let before = var_value(b"accessbefore").and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("100 1 1 0 1");
            let mut n = before.split_whitespace().map(|v| v.parse::<u64>().unwrap_or(0));
            a.scale = n.next().unwrap_or(100).clamp(100, 300);
            a.pointer = n.next().unwrap_or(1).clamp(1, 3);
            a.text = n.next().unwrap_or(1).clamp(1, 3);
            a.focus = n.next().unwrap_or(0) == 1;
            if n.next() == Some(0) {
                access("contrast off");
            }
            a.large = false;
        }
        println!(
            "{} {}",
            tr(
                "Krupan profil (uvećanje, belo na crnom, pokazivač 2x, tekst 2x, okvir fokusa):",
                "Large profile (scale, white on black, pointer 2x, text 2x, focus ring):"
            ),
            on_off(on)
        );
    } else {
        println!("ACCESS [CONTRAST|MOTION|POINTER|COLOURS|FONT|STICKY|FOCUS|CAPTIONS|SCALE|READER|TEXT|LARGE|SLOW|BOUNCE|MOUSEKEYS <value>|KEYS]");
        return;
    }
    save(&a);
}

/// The size of the desk now, in percent.
pub fn scale_now() -> u64 {
    now().scale as u64
}

/// `SCALE [100|125|150|175|200]` / `VELICINA` (step 1396): the size of
/// the whole desk, the Bar, menus, windows and text, in one word. The
/// same setting as `ACCESS SCALE` (kept in ENVARC:access as scale=), so
/// either one changes it. At 125, 150 and 175 % the desk is mixed pixel
/// by pixel, so text keeps even strokes; at 200 % every pixel is doubled.
pub fn scale(arg: &str) {
    let value = arg.split_whitespace().next().unwrap_or("");
    if value.is_empty() {
        let a = now();
        println!("{} {} %", tr("Veličina radnog stola:", "Size of the desk:"), a.scale);
        println!(
            "  {}",
            tr(
                "SCALE 100 | 125 | 150 | 175 | 200  (Podešavanja › Ekran i napajanje › Veličina)",
                "SCALE 100 | 125 | 150 | 175 | 200  (Settings › Screen and power › Size)"
            )
            .as_str()
        );
        println!(
            "  {}",
            tr(
                "Na 1920 x 1080: 125 % daje sto 1536 x 864, 150 % daje 1280 x 720; sto ostaje bar 800 x 600.",
                "On 1920 x 1080: 125 % gives a desk of 1536 x 864, 150 % one of 1280 x 720; the desk stays at least 800 x 600."
            )
            .as_str()
        );
        return;
    }
    let n = value.trim_end_matches('%');
    if !matches!(n, "100" | "125" | "150" | "175" | "200") {
        println!("SCALE 100 | 125 | 150 | 175 | 200");
        return;
    }
    let mut l = neo_rt::lang::Txt::new();
    l.push("scale ");
    l.push(n);
    access(l.as_str());
}

/// Step 159: when ACCESS CAPTIONS is on, a sound Neo plays is also shown on
/// the desk as words, for people who cannot hear it (or have the sound
/// off). Inspired by: ShowSounds (Windows 95 Accessibility Options, 1995)
/// and the screen flash for the alert sound (Mac OS X 10.2, 2002).
pub fn caption(sr: &str, en: &str) {
    if now().captions {
        let mut t = neo_rt::lang::Txt::new();
        t.push("(( )) ");
        t.push(tr(sr, en).as_str());
        let _ = neo_rt::notify(t.as_str(), 0);
    }
}

/// Whether sounds are shown as words (`ACCESS CAPTIONS`).
pub fn captions_on() -> bool {
    now().captions
}
