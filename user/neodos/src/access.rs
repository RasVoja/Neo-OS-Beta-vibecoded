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
}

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
    };
    for w in text.split_whitespace() {
        if let Some(n) = w.strip_prefix("pointer=") {
            a.pointer = n.parse::<u64>().unwrap_or(1).clamp(1, 3);
        } else if w.eq_ignore_ascii_case("sticky") {
            a.sticky = true;
        } else if w.eq_ignore_ascii_case("focus") {
            a.focus = true;
        } else if w.eq_ignore_ascii_case("captions") {
            a.captions = true;
        } else if let Some(n) = w.strip_prefix("scale=") {
            a.scale = n.parse::<u64>().unwrap_or(100).clamp(100, 300);
        } else if w.eq_ignore_ascii_case("reader") {
            a.reader = true;
        } else if let Some(n) = w.strip_prefix("text=") {
            a.text = n.parse::<u64>().unwrap_or(1).clamp(1, 3);
        } else if w.eq_ignore_ascii_case("large") {
            a.large = true;
        } else if w.eq_ignore_ascii_case("light") {
            a.light = true;
        } else if w.eq_ignore_ascii_case("black") {
            a.ink = 1;
        } else if w.eq_ignore_ascii_case("white") {
            a.ink = 2;
        } else if w.eq_ignore_ascii_case("invert") {
            a.invert = true;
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
    let mut line = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save access pointer={}", a.pointer));
    if a.sticky {
        line.push(" sticky");
    }
    if a.focus {
        line.push(" focus");
    }
    if a.captions {
        line.push(" captions");
    }
    if a.scale != 100 {
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!(" scale={}", a.scale));
    }
    if a.reader {
        line.push(" reader");
    }
    if a.text != 1 {
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!(" text={}", a.text));
    }
    if a.large {
        line.push(" large");
    }
    if a.light {
        line.push(" light");
    }
    line.push(["", " black", " white"][a.ink.min(2) as usize]);
    if a.invert {
        line.push(" invert");
    }
    setenv(line.as_str());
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
                "ACCESS KEYS: sve što se radi samo tastaturom. Sve se čuva u ENVARC:access i vraća pri startu.",
                "ACCESS KEYS: everything the keyboard alone can do. Everything is kept in ENVARC:access and comes back at start."
            )
        );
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
        println!("ACCESS [CONTRAST|MOTION|POINTER|STICKY|FOCUS|CAPTIONS|SCALE|READER|TEXT|LARGE <value>|KEYS]");
        return;
    }
    save(&a);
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
