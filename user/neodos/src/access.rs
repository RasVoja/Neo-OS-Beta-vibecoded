//! Accessibility, first slices (steps 150 to 154): one place, `ACCESS`
//! (Neo › Accessibility), for the high-contrast look (150), the keyboard
//! alone with a focus ring (151), sticky keys (152), a larger pointer and
//! calm motion (153), all kept together in `ENVARC:access` and put back at
//! every start (154). Step 159, first slice: `ACCESS CAPTIONS` shows every
//! sound Neo plays as words on the desk.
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
}

fn parse(text: &str) -> Access {
    let mut a = Access { pointer: 1, sticky: false, focus: false, captions: false };
    for w in text.split_whitespace() {
        if let Some(n) = w.strip_prefix("pointer=") {
            a.pointer = n.parse::<u64>().unwrap_or(1).clamp(1, 3);
        } else if w.eq_ignore_ascii_case("sticky") {
            a.sticky = true;
        } else if w.eq_ignore_ascii_case("focus") {
            a.focus = true;
        } else if w.eq_ignore_ascii_case("captions") {
            a.captions = true;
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
}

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
    setenv(line.as_str());
}

fn on_off(b: bool) -> neo_rt::lang::Txt {
    if b {
        tr("uključeno", "on")
    } else {
        tr("isključeno", "off")
    }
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
            "  {:<24} {}   ACCESS CONTRAST ON|OFF",
            tr("Visok kontrast", "High contrast").as_str(),
            on_off(look_number(look) == crate::CONTRAST_LOOK)
        );
        println!(
            "  {:<24} {}   ACCESS MOTION OFF|ON",
            tr("Smanjeno kretanje", "Reduced motion").as_str(),
            on_off(reduced)
        );
        println!("  {:<24} {}x   ACCESS POINTER 1|2|3", tr("Veličina pokazivača", "Pointer size").as_str(), a.pointer);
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
        let keys: [(&str, &str, &str); 10] = [
            ("Win", "otvara Neo meni", "opens the Neo menu"),
            ("Win+Tab", "sledeći prozor", "the next window"),
            ("Win+H", "skloni prozor u Traku", "hides the window into the Bar"),
            ("Win+W", "zatvori prozor", "closes the window"),
            ("Win+F", "prozor preko celog ekrana", "the window full screen"),
            ("Win+L", "sledeći izgled", "the next look"),
            ("Win+E", "efekti isključeni i nazad", "effects off and back"),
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
        let Some(on) = yes(value) else {
            println!("ACCESS CONTRAST ON|OFF");
            return;
        };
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
                println!("ACCESS POINTER 1|2|3");
                return;
            }
        }
        println!("{} {}x", tr("Pokazivač:", "Pointer:"), a.pointer);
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
    } else {
        println!("ACCESS [CONTRAST|MOTION|POINTER|STICKY|FOCUS|CAPTIONS <value>|KEYS]");
        return;
    }
    save(&a);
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
