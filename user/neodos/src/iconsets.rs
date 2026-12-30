//! A set of icons for every look (step 1437, docs/ICON-SETS): the base
//! set's shapes in each look's palette and style. `ICONS SETS` lists
//! them, `ICONS SET <set>|LOOK` picks one (ENVARC:iconset, LOOK lets the
//! icons follow the look again); the desk and the Drawer draw with it.

use crate::{setenv, tr, var_value};
use neo_gfx::icons::{self, LookSet, Style};
use neo_rt::lang::Txt;
use neo_rt::println;

/// The look number now (ENVARC:look), 0 Neo Silver when unset.
fn look_now() -> u64 {
    var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).map_or(0, neo_look::number)
}

/// The chosen set: `Some(k)` from ENVARC:iconset, `None` when the icons
/// follow the look.
fn chosen() -> Option<usize> {
    let t = var_value(b"iconset").and_then(|t| core::str::from_utf8(t).ok())?;
    if t.trim().eq_ignore_ascii_case("look") {
        return None;
    }
    icons::set_by_word(t)
}

/// The set the Drawer and the desk draw with now.
pub fn current() -> &'static LookSet {
    match chosen() {
        Some(k) => &icons::LOOK_SETS[k],
        None => icons::set_for_look(look_now()),
    }
}

fn style_name(s: Style) -> Txt {
    match s {
        Style::Gradient => tr("prelaz", "gradient"),
        Style::Flat => tr("ravno", "flat"),
        Style::Pixel => tr("pikseli", "pixel"),
        Style::Neon => tr("neon", "neon"),
    }
}

/// The desk's number for a set: 0 follow the look, k + 1 set k.
fn desk_code(k: Option<usize>) -> u64 {
    k.map_or(0, |k| k as u64 + 1)
}

/// ENVARC:iconset at start and after SETENV: tell the desk.
pub fn apply_env(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("iconset") {
        let k = if text.trim().eq_ignore_ascii_case("look") { None } else { icons::set_by_word(text) };
        neo_rt::tell_desk(neo_rt::LOOK_FX, 13, desk_code(k));
    }
}

/// `ICONS SETS` (also LIST, SR SETOVI, SPISAK): the 33 sets, which look
/// each is made for, its style, and the one in use.
fn list() {
    let now = current() as *const LookSet;
    let follow = chosen().is_none();
    println!(
        "{}",
        tr(
            "Setovi ikona (korak 1437): svaki izgled ima svoj; ista 34 oblika, svoja paleta i stil.",
            "Icon sets (step 1437): every look has its own; the same 34 shapes, its own palette and style."
        )
    );
    for (k, s) in icons::LOOK_SETS.iter().enumerate() {
        let look = neo_look::by_number(k as u64);
        println!(
            "  {:>2} {:<12} {:<22} {:<9} {}{}",
            k,
            s.word,
            if crate::dos_lang() >= 2 { s.sr } else { s.en },
            style_name(s.style).as_str(),
            look.name,
            if core::ptr::eq(s, now) { tr("  <- sada", "  <- now") } else { Txt::new() }.as_str()
        );
    }
    println!(
        "{}",
        if follow {
            tr(
                "Ikone prate izgled. ICONS SET <reč> bira drugi set, ICONS SET LOOK vraća praćenje.",
                "The icons follow the look. ICONS SET <word> picks another set, ICONS SET LOOK follows again.",
            )
        } else {
            tr(
                "Set je izabran ručno. ICONS SET LOOK: ikone opet prate izgled.",
                "The set was picked by hand. ICONS SET LOOK: the icons follow the look again.",
            )
        }
    );
}

/// `ICONS SET <set>|LOOK` (SR `IKONE POSTAVI`): keeps the choice in
/// ENVARC:iconset; the desk redraws at once.
fn set(word: &str) {
    let w = word.trim();
    if w.eq_ignore_ascii_case("look") || w.eq_ignore_ascii_case("izgled") || w.eq_ignore_ascii_case("prati") {
        setenv("save iconset look");
        println!(
            "{} {}",
            tr("Ikone prate izgled:", "The icons follow the look:"),
            if crate::dos_lang() >= 2 {
                icons::set_for_look(look_now()).sr
            } else {
                icons::set_for_look(look_now()).en
            }
        );
        return;
    }
    let Some(k) = icons::set_by_word(w) else {
        println!("{} {}", tr("Nema seta ikona", "No icon set called"), w);
        println!("{}", tr("ICONS SETS pokazuje sve.", "ICONS SETS shows them all."));
        return;
    };
    let s = &icons::LOOK_SETS[k];
    let mut line = Txt::new();
    line.push("save iconset ");
    line.push(s.word);
    setenv(line.as_str());
    println!(
        "{} {} ({})",
        tr("Set ikona:", "Icon set:"),
        if crate::dos_lang() >= 2 { s.sr } else { s.en },
        style_name(s.style)
    );
}

/// The ICONS subcommands; false when `arg` is none of them (the plain
/// ICONS check runs then).
pub fn command(arg: &str) -> bool {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let rest = arg.trim()[first.len()..].trim();
    let is = |a: &str| first.eq_ignore_ascii_case(a);
    if is("sets") || is("list") || is("setovi") || is("spisak") {
        list();
    } else if is("set") || is("postavi") {
        if rest.is_empty() {
            list();
        } else {
            set(rest);
        }
    } else {
        return false;
    }
    true
}

/// Part of the ICONS check: every look's set draws every icon, each
/// keeping at least a fifth of the square at 48 px and some at 16 px, and
/// the pixel sets have only whole pixels.
pub fn check(buf: &mut [u32]) -> bool {
    let mut ok = true;
    let mut drawn = 0;
    for s in icons::LOOK_SETS.iter() {
        for icon in icons::SET.iter() {
            let big = icons::render_set(icon, 48, s, buf);
            let whole = s.style != Style::Pixel || buf[..48 * 48].iter().all(|p| p >> 24 == 0 || p >> 24 == 255);
            let small = icons::render_set(icon, 16, s, buf);
            let good = big * 100 / (48 * 48) >= 20 && small > 0 && whole;
            ok &= good;
            drawn += 2;
            if !good {
                println!("  {} / {} (WRONG)", s.en, icon.en);
            }
        }
    }
    println!(
        "  {} {} {} {} {}",
        icons::LOOK_SETS.len(),
        tr("setova izgleda, svaki crta svih", "look sets, each draws all"),
        icons::SET.len(),
        tr("ikona:", "icons:"),
        drawn
    );
    ok
}
