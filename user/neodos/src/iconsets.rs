//! A set of icons for every look (step 1437, docs/ICON-SETS): the base
//! set's shapes in each look's palette and style. `ICONS SETS` lists
//! them, `ICONS SET <set>|LOOK` picks one (ENVARC:iconset, LOOK lets the
//! icons follow the look again); the desk and the Drawer draw with it.

use crate::{setenv, tr, var_value};
use neo_gfx::icons::{self, LookSet, Style};
use neo_rt::lang::Txt;
use neo_rt::println;

/// The look number now (ENVARC:look), 0 Neo Silver when unset.
pub(crate) fn look_now() -> u64 {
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
    apply_env_more(name, text);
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
    if is("sets") || is("setovi") {
        list();
    } else if is("list") || is("spisak") {
        icon_list();
    } else if is("mix") || is("mesaj") || is("mešaj") {
        mix(rest);
    } else if is("take") || is("uzmi") {
        take_cmd(rest);
    } else if is("size") || is("velicina") || is("veličina") {
        size(rest);
    } else if is("label") || is("natpis") {
        label(rest);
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
        for k in 0..icons::SET.len() {
            let icon = icons::icon_in(s, k);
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
    // A look's own icons name looks that exist, and icons that do.
    for (word, k, _) in icons::OWN.iter() {
        if icons::set_by_word(word).is_none() || *k >= icons::SET.len() {
            println!("  {} / {} (WRONG)", word, k);
            ok = false;
        }
    }
    println!(
        "  {} {}",
        icons::OWN.len(),
        tr("ikona po izgledu, svoje u setu svog izgleda", "icons of a look's own, each in its look's set")
    );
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

// ------------------------------------------------------------- round 86

/// A set by the desk's code: 0 none, k + 1 set k, MINE_CODE my set.
fn by_code(code: u64) -> Option<&'static LookSet> {
    match code {
        0 => None,
        MINE_CODE => mine(),
        k => icons::LOOK_SETS.get(k as usize - 1),
    }
}

/// The code of a set word (`mine` for my set), as the desk knows it.
fn code_of(word: &str) -> Option<u64> {
    let w = word.trim();
    if w.eq_ignore_ascii_case("mine") || w.eq_ignore_ascii_case("moj") {
        return mine_parts().map(|_| MINE_CODE);
    }
    icons::set_by_word(w).map(|k| k as u64 + 1)
}

/// "key=set,key=set" pairs of ENVARC:iconmix (groups) and iconpick
/// (icons): calls `f` with the key and the set's code.
fn pairs(var: &[u8], f: impl FnMut(&str, u64)) {
    if let Some(t) = var_value(var).and_then(|t| core::str::from_utf8(t).ok()) {
        pairs_in(t, f);
    }
}

fn pairs_in(t: &str, mut f: impl FnMut(&str, u64)) {
    for part in t.split(',') {
        if let Some((k, v)) = part.split_once('=') {
            if let Some(code) = code_of(v) {
                f(k.trim(), code);
            }
        }
    }
}

/// The set icon `k` is drawn in (step 1437 and 1438): a set taken for
/// this icon (ICONS TAKE), else the set of its group (ICONS MIX), else the
/// set in use.
pub fn for_icon(k: usize) -> &'static LookSet {
    let mut code = 0;
    pairs(b"iconmix", |g, c| {
        if icons::group_by_word(g) == Some(icons::group_of(k)) {
            code = c;
        }
    });
    pairs(b"iconpick", |i, c| {
        if icons::icon_by_word(i) == Some(k) {
            code = c;
        }
    });
    by_code(code).unwrap_or_else(current)
}

/// Writes `pairs` (key, word) back into `var` ("off" when none).
fn keep_pairs(var: &str, list: &[(Txt, Txt)]) -> bool {
    let mut line = Txt::new();
    line.push("save ");
    line.push(var);
    line.push(" ");
    if list.is_empty() {
        line.push("off");
    }
    for (n, (k, v)) in list.iter().enumerate() {
        if n > 0 {
            line.push(",");
        }
        line.push(k.as_str());
        line.push("=");
        line.push(v.as_str());
    }
    // A variable holds 64 letters: say so rather than cut it.
    if line.as_str().len() - 6 - var.len() > 64 {
        println!(
            "{}",
            tr(
                "Previše izbora za jednu promenljivu (64 slova); prvo ukloni neki (OFF).",
                "Too many choices for one variable (64 letters); take one away first (OFF)."
            )
        );
        return false;
    }
    setenv(line.as_str());
    true
}

/// Reads `var`'s pairs as text, without the one keyed `drop`.
fn read_pairs(var: &[u8], drop: &str, same: impl Fn(&str, &str) -> bool) -> ([(Txt, Txt); 8], usize) {
    let mut out: [(Txt, Txt); 8] = core::array::from_fn(|_| (Txt::new(), Txt::new()));
    let mut n = 0;
    if let Some(t) = var_value(var).and_then(|t| core::str::from_utf8(t).ok()) {
        for part in t.split(',') {
            if let Some((k, v)) = part.split_once('=') {
                if n < out.len() && !same(k.trim(), drop) && code_of(v).is_some() {
                    out[n].0.push(k.trim());
                    out[n].1.push(v.trim());
                    n += 1;
                }
            }
        }
    }
    (out, n)
}

fn set_name(code: u64) -> &'static str {
    by_code(code).map_or("-", |s| if crate::dos_lang() >= 2 { s.sr } else { s.en })
}

/// `ICONS MIX [<group> <set>|OFF]` (SR `IKONE MEŠAJ`): one group of icons
/// from another set, drives from one, files from another (Prefs › Look ›
/// Icons › Advanced). ENVARC:iconmix.
fn mix(rest: &str) {
    let mut w = rest.split_whitespace();
    let (g, v) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if g.is_empty() || g.eq_ignore_ascii_case("off") && v.is_empty() {
        if g.eq_ignore_ascii_case("off") {
            setenv("save iconmix off");
            println!(
                "{}",
                tr("Mešanje setova isključeno: sve ikone iz jednog seta.", "Mixing sets off: all icons from one set.")
            );
            return;
        }
        println!("{}", tr("Grupe ikona i njihov set:", "Icon groups and their set:"));
        for (k, gr) in icons::GROUPS.iter().enumerate() {
            let mut code = 0;
            pairs(b"iconmix", |g, c| {
                if icons::group_by_word(g) == Some(k) {
                    code = c;
                }
            });
            println!(
                "  {:<8} {:<22} {}",
                gr.0,
                if crate::dos_lang() >= 2 { gr.1 } else { gr.2 },
                if code == 0 { tr("(set u upotrebi)", "(the set in use)") } else { txt(set_name(code)) }.as_str()
            );
        }
        println!("ICONS MIX <drives|drawers|files|system> <set>|OFF");
        return;
    }
    let Some(gk) = icons::group_by_word(g) else {
        println!("{} {}", tr("Nema grupe ikona", "No icon group called"), g);
        println!("ICONS MIX <drives|drawers|files|system> <set>|OFF");
        return;
    };
    let word = icons::GROUPS[gk].0;
    let (mut list, mut n) = read_pairs(b"iconmix", word, |a, b| {
        icons::group_by_word(a).is_some() && icons::group_by_word(a) == icons::group_by_word(b)
    });
    let off = v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("look");
    if !off {
        let Some(code) = code_of(v) else {
            println!("{} {}", tr("Nema seta ikona", "No icon set called"), v);
            return;
        };
        if n < list.len() {
            list[n] = (txt(word), txt(by_code(code).map_or(v, |s| s.word)));
            n += 1;
        }
    }
    if keep_pairs("iconmix", &list[..n]) {
        let gname = if crate::dos_lang() >= 2 { icons::GROUPS[gk].1 } else { icons::GROUPS[gk].2 };
        if off {
            println!("{} {}", tr("Iz seta u upotrebi:", "From the set in use:"), gname);
        } else {
            println!("{} {} {}", gname, tr("iz seta", "from the set"), set_name(code_of(v).unwrap_or(0)));
        }
    }
}

/// `ICONS TAKE <icon> <set>|OFF` (SR `IKONE UZMI`; step 1438: "take the
/// same icon from another set"): one icon drawn in another set.
/// ENVARC:iconpick.
pub fn take(k: usize, code: u64) -> bool {
    let mut key = Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut key, format_args!("{}", k));
    let (mut list, mut n) = read_pairs(b"iconpick", key.as_str(), |a, b| {
        icons::icon_by_word(a).is_some() && icons::icon_by_word(a) == icons::icon_by_word(b)
    });
    if let Some(s) = (code != 0).then(|| by_code(code)).flatten() {
        if n < list.len() {
            list[n] = (key, txt(s.word));
            n += 1;
        }
    }
    keep_pairs("iconpick", &list[..n])
}

fn take_cmd(rest: &str) {
    let mut w = rest.split_whitespace();
    let (i, v) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if i.eq_ignore_ascii_case("off") {
        setenv("save iconpick off");
        println!("{}", tr("Sve ikone opet iz svog seta.", "Every icon from its own set again."));
        return;
    }
    let Some(k) = icons::icon_by_word(i).filter(|_| !v.is_empty()) else {
        println!(
            "ICONS TAKE <{}> <set>|OFF  ({})",
            tr("ikona", "icon"),
            tr("ICONS LIST pokazuje ikone", "ICONS LIST shows the icons").as_str()
        );
        return;
    };
    let icon = &icons::SET[k];
    let name = if crate::dos_lang() >= 2 { icon.sr } else { icon.en };
    if v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("look") {
        if take(k, 0) {
            println!("{} {}", name, tr("opet iz svog seta.", "from its own set again."));
        }
        return;
    }
    let Some(code) = code_of(v) else {
        println!("{} {}", tr("Nema seta ikona", "No icon set called"), v);
        return;
    };
    if take(k, code) {
        println!("{} {} {}", name, tr("iz seta", "from the set"), set_name(code));
    }
}

/// `ICONS SIZE [16..96]` (SR `IKONE VELIČINA`): the size of the desk's
/// icons (Prefs › Look › Icons, the slider). ENVARC:iconsize.
fn size(rest: &str) {
    let now =
        var_value(b"iconsize").and_then(|t| core::str::from_utf8(t).ok()).and_then(|t| t.trim().parse::<i32>().ok());
    // NEXT (the View menu's item): 48, 64, 96, 16, 24, 32 and round.
    let next = rest.trim().eq_ignore_ascii_case("next") || rest.trim().eq_ignore_ascii_case("sledeca");
    let steps = [16, 24, 32, 48, 64, 96];
    let cycled = next.then(|| {
        let at = steps.iter().position(|&s| s >= now.unwrap_or(48)).unwrap_or(3);
        steps[(at + 1) % steps.len()]
    });
    let Some(n) = cycled.or_else(|| rest.trim().parse::<i32>().ok()) else {
        println!("{} {} px. ICONS SIZE <16..96>", tr("Ikone na stolu:", "Desk icons:"), now.unwrap_or(48));
        return;
    };
    let n = n.clamp(16, icons::MAX_SIZE);
    let mut line = Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save iconsize {}", n));
    setenv(line.as_str());
    println!("{} {} px", tr("Ikone na stolu:", "Desk icons:"), n);
}

const LABELS: [[&str; 2]; 3] = [["halo", "oreol"], ["box", "kutija"], ["plain", "slova"]];
/// The names under the icons (step 1685), ENVARC:iconlabel: how (halo,
/// box, letters alone), the halo's strength and the lines, 1 to 3.
pub fn labels() -> [u64; 3] {
    let mut v = [0, 2, 2];
    let text = crate::looks::now_text(b"iconlabel");
    for (k, w) in text.split_whitespace().enumerate().take(3) {
        v[k] = match k {
            0 => LABELS.iter().position(|l| l[0].eq_ignore_ascii_case(w)).unwrap_or(0) as u64,
            _ => w.parse::<u64>().unwrap_or(2).clamp(1, 3),
        };
    }
    v
}
/// `ICONS LABEL [HALO|BOX|PLAIN] [STRENGTH 1..3] [LINES 1..3]` (SR `IKONE
/// NATPIS OREOL|KUTIJA|SLOVA`, `JACINA`, `REDOVA`).
fn label(rest: &str) {
    let mut v = labels();
    let mut w = rest.split_whitespace();
    let mut good = true;
    while let Some(a) = w.next() {
        let is = |l: &[&str]| l.iter().any(|x| x.eq_ignore_ascii_case(a));
        let at = match LABELS.iter().position(|l| is(l)) {
            Some(k) => {
                v[0] = k as u64;
                continue;
            }
            _ if is(&["strength", "jacina", "jačina"]) => 1,
            _ if is(&["lines", "redova"]) => 2,
            _ => 0,
        };
        match w.next().and_then(|n| n.parse::<u64>().ok()).filter(|n| at > 0 && (1..=3).contains(n)) {
            Some(n) => v[at] = n,
            None => good = false,
        }
    }
    if !good {
        println!("ICONS LABEL HALO|BOX|PLAIN, STRENGTH 1..3, LINES 1..3");
        return crate::scripts::set_rc(10);
    }
    if !rest.is_empty() {
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} {} {}", LABELS[v[0] as usize][0], v[1], v[2]));
        crate::looks::keep("iconlabel", t.as_str());
    }
    let how = [("oreol", "halo"), ("kutija", "box"), ("samo slova", "letters alone")][v[0] as usize];
    println!(
        "{} {}, {} {}, {} {}",
        tr("Natpisi ikona:", "Icons' names:"),
        tr(how.0, how.1),
        tr("jačina", "strength"),
        v[1],
        tr("redova do", "lines up to"),
        v[2]
    );
}

/// `ICONS LIST` (SR `IKONE SPISAK`): the 60 icons by group, with their
/// numbers, and the set each is drawn in now.
fn icon_list() {
    println!(
        "{} {} {}",
        tr("Osnovni set ikona (korak 1436):", "The base set of icons (step 1436):"),
        icons::SET.len(),
        tr("ikona u četiri grupe.", "icons in four groups.")
    );
    for (g, gr) in icons::GROUPS.iter().enumerate() {
        let mut line = Txt::new();
        line.push("  ");
        line.push(if crate::dos_lang() >= 2 { gr.1 } else { gr.2 });
        line.push(":");
        println!("{}", line.as_str());
        let mut row = Txt::new();
        let mut on_row = 0;
        for (k, icon) in icons::SET.iter().enumerate().filter(|(k, _)| icons::group_of(*k) == g) {
            let set = for_icon(k);
            let own = icons::has_own(set, k);
            let _ = core::fmt::Write::write_fmt(
                &mut row,
                format_args!(
                    "    {:>2} {}{}",
                    k,
                    if crate::dos_lang() >= 2 { icon.sr } else { icon.en },
                    if own { "*" } else { "" }
                ),
            );
            on_row += 1;
            if on_row == 4 {
                println!("{}", row.as_str());
                row = Txt::new();
                on_row = 0;
            }
        }
        if on_row > 0 {
            println!("{}", row.as_str());
        }
    }
    println!(
        "{}",
        tr(
            "* = ovaj izgled je crta na svoj način. ICONS TAKE <broj> <set>, ICONS MIX <grupa> <set>, ICONS SIZE <px>.",
            "* = this look draws it its own way. ICONS TAKE <number> <set>, ICONS MIX <group> <set>, ICONS SIZE <px>."
        )
    );
}

/// `THEME RESET [ICONS|LOOK|ALL]` (SR `TEMA VRATI`; step 1438, *Back to
/// factory*): the icons follow the look again, no mixing, no icon taken,
/// 48 px; LOOK puts Neo Silver back; ALL both. My set stays kept (ICONS
/// SET MINE brings it back).
pub fn theme_reset(rest: &str) {
    let w = rest.trim();
    let icons_too = w.is_empty()
        || w.eq_ignore_ascii_case("icons")
        || w.eq_ignore_ascii_case("ikone")
        || w.eq_ignore_ascii_case("all")
        || w.eq_ignore_ascii_case("sve");
    let look_too = w.eq_ignore_ascii_case("look")
        || w.eq_ignore_ascii_case("izgled")
        || w.eq_ignore_ascii_case("all")
        || w.eq_ignore_ascii_case("sve");
    if !icons_too && !look_too {
        println!("THEME RESET [ICONS|LOOK|ALL]");
        return;
    }
    if icons_too {
        for line in
            ["save iconset look", "save iconmix off", "save iconpick off", "save iconsize 48", "save iconlabel halo"]
        {
            setenv(line);
        }
        println!(
            "{}",
            tr(
                "Ikone fabrički: prate izgled, 48 px, bez mešanja. Moj set ostaje sačuvan (ICONS SET MINE).",
                "Icons back to factory: they follow the look, 48 px, no mixing. My set stays kept (ICONS SET MINE)."
            )
        );
    }
    if look_too {
        setenv("save look silver");
        for line in ["save sysfont look", "save iconfont look", "save docfont look", "save dosfont look"] {
            setenv(line);
        }
        println!("{}", tr("Izgled fabrički: Neo Srebro.", "Look back to factory: Neo Silver."));
    }
}

/// ENVARC:iconmix, iconpick and iconsize to the desk (LOOK_FX 16, 18 and
/// 17): first "forget all", then each pair, group or icon << 8 | code.
pub fn apply_env_more(name: &str, text: &str) {
    if name.eq_ignore_ascii_case("iconlabel") {
        let v = labels();
        neo_rt::tell_desk(neo_rt::LOOK_FX, 25, v[0] | v[1] << 4 | v[2] << 8);
        return;
    }
    if name.eq_ignore_ascii_case("iconsize") {
        let n = text.trim().parse::<u64>().unwrap_or(48).clamp(16, icons::MAX_SIZE as u64);
        neo_rt::tell_desk(neo_rt::LOOK_FX, 17, n);
        return;
    }
    let fx = if name.eq_ignore_ascii_case("iconmix") {
        16
    } else if name.eq_ignore_ascii_case("iconpick") {
        18
    } else {
        return;
    };
    neo_rt::tell_desk(neo_rt::LOOK_FX, fx, FORGET);
    pairs_in(text, |key, code| {
        let k = if fx == 16 { icons::group_by_word(key) } else { icons::icon_by_word(key) };
        if let Some(k) = k {
            neo_rt::tell_desk(neo_rt::LOOK_FX, fx, (k as u64) << 8 | code);
        }
    });
    neo_rt::tell_desk(neo_rt::LOOK_FX, fx, DONE);
}

/// LOOK_FX 16 and 18: forget all, and redraw now.
pub const FORGET: u64 = 0xFFFF;
pub const DONE: u64 = 0xFFFE;

fn txt(s: &str) -> Txt {
    let mut t = Txt::new();
    t.push(s);
    t
}
