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

/// What ENVARC:iconset says.
enum Choice {
    /// Follow the look (unset or LOOK).
    Look,
    /// One of the 33 sets.
    Set(usize),
    /// My set from the icon editor (step 1438).
    Mine,
}

fn choice() -> Choice {
    let Some(t) = var_value(b"iconset").and_then(|t| core::str::from_utf8(t).ok()) else {
        return Choice::Look;
    };
    let t = t.trim();
    if t.eq_ignore_ascii_case("mine") {
        return if mine().is_some() { Choice::Mine } else { Choice::Look };
    }
    icons::set_by_word(t).map_or(Choice::Look, Choice::Set)
}

/// The chosen set: `Some(k)` from ENVARC:iconset, `None` when the icons
/// follow the look (or use my set).
fn chosen() -> Option<usize> {
    match choice() {
        Choice::Set(k) => Some(k),
        _ => None,
    }
}

/// Eight colours from `text` ("RRGGBB,RRGGBB,...") into `out`.
fn eight(text: &[u8], out: &mut [u32]) -> bool {
    let mut n = 0;
    for part in text.split(|&b| b == b',') {
        let Some(v) = core::str::from_utf8(part).ok().and_then(|p| u32::from_str_radix(p.trim(), 16).ok()) else {
            return false;
        };
        if n < out.len() {
            out[n] = v & 0xFF_FFFF;
        }
        n += 1;
    }
    n == out.len()
}

/// My set (step 1438), kept in three variables because one holds at
/// most 64 letters: ENVARC:iconbase (the set it started from), iconmine
/// (colours 0 to 7) and iconmine2 (8 to 15).
static mut MINE: LookSet =
    LookSet { word: "mine", sr: "Moj set", en: "My set", style: Style::Gradient, palette: icons::PALETTE };

fn mine_parts() -> Option<(usize, [u32; 16])> {
    let base = var_value(b"iconbase").and_then(|t| core::str::from_utf8(t).ok()).and_then(icons::set_by_word)?;
    let mut pal = [0u32; 16];
    (eight(var_value(b"iconmine")?, &mut pal[..8]) && eight(var_value(b"iconmine2")?, &mut pal[8..]))
        .then_some((base, pal))
}

fn mine() -> Option<&'static LookSet> {
    let (base, pal) = mine_parts()?;
    // Only Neo DOS's one thread touches it.
    let m = unsafe { &mut *core::ptr::addr_of_mut!(MINE) };
    m.style = icons::LOOK_SETS[base].style;
    m.palette = pal;
    Some(m)
}

/// Where the icon editor starts: my set if there is one, otherwise the
/// set in use; its base set's number and its colours.
pub fn start_palette() -> (usize, [u32; 16]) {
    if let Some(parts) = mine_parts() {
        return parts;
    }
    let k = chosen().unwrap_or_else(|| (look_now() as usize).min(icons::LOOK_SETS.len() - 1));
    (k, icons::LOOK_SETS[k].palette)
}

/// The icon editor's S: keeps my set and puts it in use.
pub fn save_mine(base: usize, pal: &[u32; 16]) {
    for (name, part) in [("iconmine", &pal[..8]), ("iconmine2", &pal[8..])] {
        let mut line = Txt::new();
        line.push("save ");
        line.push(name);
        line.push(" ");
        for (k, c) in part.iter().enumerate() {
            let mut hex = [0u8; 7];
            // neo_look::hex gives "#RRGGBB"; the variable keeps it bare.
            line.push(&neo_look::hex(*c, &mut hex)[1..]);
            if k + 1 < part.len() {
                line.push(",");
            }
        }
        setenv(line.as_str());
    }
    let mut line = Txt::new();
    line.push("save iconbase ");
    line.push(icons::LOOK_SETS[base].word);
    setenv(line.as_str());
    setenv("save iconset mine");
}

/// The set the Drawer and the desk draw with now.
pub fn current() -> &'static LookSet {
    match choice() {
        Choice::Set(k) => &icons::LOOK_SETS[k],
        Choice::Mine => mine().unwrap_or(&icons::LOOK_SETS[0]),
        Choice::Look => icons::set_for_look(look_now()),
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
        let code = if text.trim().eq_ignore_ascii_case("mine") {
            MINE_CODE
        } else if text.trim().eq_ignore_ascii_case("look") {
            0
        } else {
            desk_code(icons::set_by_word(text))
        };
        neo_rt::tell_desk(neo_rt::LOOK_FX, 13, code);
    }
    // My set's colours go to the desk one by one: place << 24 | colour
    // (LOOK_FX 14), its base set as LOOK_FX 15.
    for (var, from) in [("iconmine", 0u64), ("iconmine2", 8)] {
        let mut pal = [0u32; 8];
        if name.eq_ignore_ascii_case(var) && eight(text.trim().as_bytes(), &mut pal) {
            for (k, c) in pal.iter().enumerate() {
                neo_rt::tell_desk(neo_rt::LOOK_FX, 14, (from + k as u64) << 24 | *c as u64);
            }
        }
    }
    if name.eq_ignore_ascii_case("iconbase") {
        if let Some(k) = icons::set_by_word(text) {
            neo_rt::tell_desk(neo_rt::LOOK_FX, 15, k as u64);
        }
    }
}

/// The desk's code for my set.
pub const MINE_CODE: u64 = 100;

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
    if w.eq_ignore_ascii_case("mine") || w.eq_ignore_ascii_case("moj") {
        if mine_parts().is_none() {
            println!(
                "{}",
                tr(
                    "Još nemaš svoj set: ICONS EDIT ga pravi (S čuva).",
                    "No set of your own yet: ICONS EDIT makes one (S keeps it)."
                )
            );
        } else {
            setenv("save iconset mine");
            println!("{}", tr("Set ikona: moj set", "Icon set: my set"));
        }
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
    } else if is("edit") || is("uredi") {
        crate::iconedit::open(rest);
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
