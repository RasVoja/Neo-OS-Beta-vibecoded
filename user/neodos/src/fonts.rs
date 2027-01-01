//! FONTS / FONTOVI (step 631, first part): what a TrueType or OpenType
//! font is and whether it carries every Serbian letter, Latin and
//! Cyrillic, read with neo-font.library (alias diskfont.library).
//! `FONTS <file.ttf>`; `FONTS LIST` names the families and their faces,
//! `FONTS CHECK` what is missing (step 1686). `FONTS SET` chooses the font
//! of the system, the icons' names, documents and Neo DOS (step 1684).
//!
//! End user: Programs › *Fonts*, a window with every font written in
//! itself, plain, bold, italic and both. Power user: the commands, and
//! `Name-Bold.ttf`, `Name-Italic.ttf` put beside `Name.ttf` in DH0:Fonts/.
//!
//! Inspired by: FONTS: and diskfont.library (AmigaOS, 1985), fontconfig's
//! fc-query (2000s), Key Caps (Macintosh, 1984).

use crate::ctxrun::{row, Ctx, Row};
use crate::quillfont;
use crate::{tr, Shell};
use core::fmt::Write;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{smooth, Canvas, Event, Window};
use neo_page::sheet::Face;
use neo_rt::lang::Txt;
use neo_rt::println;

pub fn command(shell: &Shell, arg: &str) {
    let file = arg.trim();
    if file.is_empty() {
        return window(shell, None);
    }
    let is = |a: &str, b: &str| file.eq_ignore_ascii_case(a) || file.eq_ignore_ascii_case(b);
    if is("list", "spisak") || is("list family", "list families") || is("check", "provera") {
        return list(shell, is("check", "provera"));
    }
    let first = file.split(' ').next().unwrap_or("");
    let rest = file[first.len()..].trim();
    let word = |list: &[&str]| list.iter().any(|w| first.eq_ignore_ascii_case(w));
    if word(&["system", "sistem"]) {
        return set(file);
    } else if word(&["set", "postavi"]) {
        return set(rest);
    } else if word(&["text", "tekst"]) {
        return text_size(rest);
    }
    if file.split(' ').next().is_some_and(|w| ["shape", "slog"].iter().any(|s| w.eq_ignore_ascii_case(s))) {
        return shape(shell, file.split_once(' ').map_or("", |r| r.1));
    }
    if let Some((what, rest)) = file.split_once(' ') {
        let is = |a: &str, b: &str| what.eq_ignore_ascii_case(a) || what.eq_ignore_ascii_case(b);
        let rest = rest.trim().trim_matches('"');
        if is("view", "vidi") {
            return window(shell, Some(rest));
        } else if is("install", "instaliraj") {
            return say(install(shell, rest));
        } else if is("star", "zvezda") {
            return star(shell, rest);
        }
    }
    let Some(buf) = crate::printing::block(1, 4 << 20) else {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    };
    let Some(n) = shell.read_all(file, buf) else {
        crate::no_file(file);
        return;
    };
    // FONTS: keeps the bigger fonts packed as raw deflate (`.z`, step
    // 1398) so BOOT: stays small; they are unpacked here, as TESTER does.
    let mut data: &[u8] = &buf[..n];
    if file.len() > 2 && file[file.len() - 2..].eq_ignore_ascii_case(".z") {
        let Some(out) = crate::printing::block(2, 4 << 20) else {
            println!("{}", tr("Nema memorije.", "No memory."));
            return;
        };
        match neo_zip::inflate::inflate(&buf[..n], out) {
            Ok(k) => data = &out[..k],
            Err(_) => {
                println!("FONTS: {}: {}", file, tr("ne mogu da ga raspakujem", "cannot unpack it"));
                return;
            }
        }
    }
    let n = data.len();
    let f = match neo_font::Font::parse(data) {
        Ok(f) => f,
        Err(e) => {
            println!("FONTS: {}: {}", file, e.text());
            return;
        }
    };
    let (mut a, mut b, mut c) = ([0u8; 96], [0u8; 64], [0u8; 96]);
    println!(
        "{}: {} {}, {}, {} {}, {} KB",
        file,
        f.name(1, &mut a),
        f.name(2, &mut b),
        f.outlines,
        f.glyphs,
        tr("znakova", "glyphs"),
        n / 1024
    );
    let v = f.name(5, &mut c);
    if !v.is_empty() {
        println!("  {}", v);
    }
    let mut miss = ['\0'; 16];
    let k = neo_font::missing_serbian(&f, &mut miss);
    if k == 0 {
        println!(
            "  {}",
            tr("Ima sva srpska slova, latinicu i ćirilicu.", "Has every Serbian letter, Latin and Cyrillic.")
        );
    } else {
        let mut t = neo_rt::lang::Txt::new();
        for ch in &miss[..k.min(16)] {
            let mut e = [0u8; 4];
            t.push(ch.encode_utf8(&mut e));
            t.push(" ");
        }
        println!("  {} {} {}", tr("Nedostaje", "Missing"), k, tr("srpskih slova:", "Serbian letters:"));
        println!("  {}", t.as_str());
    }
}

fn say(t: Txt) {
    println!("{}", t.as_str());
}

/// A font into `DH0:Fonts/` (step 1688); what to say about it.
fn install(shell: &Shell, file: &str) -> Txt {
    let name = file.rsplit(['/', ':']).next().unwrap_or(file);
    let ttf = name.rsplit_once('.').is_some_and(|x| x.1.eq_ignore_ascii_case("ttf"));
    let mut to = Txt::new();
    to.push("DH0:Fonts/");
    to.push(name);
    if !ttf || name.len() > 44 {
        return tr(
            "Instaliraju se .ttf fontovi, imena do 44 znaka.",
            "Fonts to install are .ttf, names up to 44 letters.",
        );
    }
    if !quillfont::ready(shell) {
        return tr("Nema memorije.", "No memory.");
    }
    // Only a font Quill can draw goes in.
    let good = quillfont::peek(shell, file).map(|_| quillfont::unpeek()).is_some();
    quillfont::closed();
    if !good {
        return tr("To nije font koji Neo može da crta.", "Not a font Neo can draw.");
    }
    let mut t = Txt::new();
    if shell.copy_quiet(file, to.as_str(), true) {
        t.push(tr("Instaliran: ", "Installed: ").as_str());
        t.push(to.as_str());
    } else {
        t.push(tr("Nije snimljen: ", "Not written: ").as_str());
        t.push(to.as_str());
    }
    t
}

/// `FONTS STAR "PT Serif"`: among the favourites, or no more.
fn star(shell: &Shell, name: &str) {
    if quillfont::ready(shell) {
        match quillfont::names().iter().position(|n| n.as_str().eq_ignore_ascii_case(name)) {
            Some(k) => {
                quillfont::star(k);
                let t = if quillfont::favourite(k) {
                    tr("među omiljenima.", "among the favourites.")
                } else {
                    tr("više nije među omiljenima.", "no more among the favourites.")
                };
                println!("{}: {}", name, t);
            }
            None => println!("{}: {}", name, tr("tog fonta nema ovde.", "that font is not here.")),
        }
        quillfont::closed();
    }
}

/// The four places with a font of their own (step 1684): the variable, the
/// names, and the word of `FONTS SET`.
const PLACES: [(&[u8], (&str, &str), [&str; 2]); 4] = [
    (b"sysfont", ("Sistem", "System"), ["SISTEM", "SYSTEM"]),
    (b"iconfont", ("Natpisi ikona", "Icons' names"), ["IKONE", "ICONS"]),
    (b"docfont", ("Dokumenti", "Documents"), ["DOKUMENTI", "DOCUMENTS"]),
    (b"dosfont", ("Neo DOS", "Neo DOS"), ["NEODOS", "DOS"]),
];
const DOCS: usize = 2;
/// The fonts for documents in Prefs, the first is Quill's usual one.
const PAPER_FONTS: [&str; 6] = ["PT Serif", "PT Sans", "Noto Serif", "Open Sans", "Caladea", "Carlito"];

fn var(place: usize) -> &'static str {
    crate::looks::now_text(PLACES[place].0).trim()
}
fn fonts_of(place: usize) -> &'static [(&'static str, &'static str)] {
    if place == 3 {
        &smooth::CELLS
    } else {
        &smooth::FONTS
    }
}
/// What the person chose there: the font's number (`smooth::LOOK` is the
/// look's own) and the size (0 the look's own).
fn choice(place: usize) -> (u64, u32) {
    smooth::parse_in(fonts_of(place), var(place)).unwrap_or((smooth::LOOK, 0))
}
/// The font a new document is written in, when the person chose one.
pub fn document() -> Option<&'static str> {
    Some(var(DOCS).trim_matches('"')).filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("look"))
}
/// The font and size of a place now, and whether the look chose it.
fn now(place: usize) -> (&'static str, u32, bool) {
    if place == DOCS {
        return (document().unwrap_or(PAPER_FONTS[0]), 0, document().is_none());
    }
    let look = crate::look_number(crate::looks::now_text(b"look"));
    if look == 7 {
        return (smooth::FONTS[0].0, 0, true);
    }
    let of = neo_look::fonts::of(look);
    let (mut k, mut size) = choice(place);
    let by_look = k == smooth::LOOK && (place != 1 || choice(0).0 == smooth::LOOK);
    // The names of icons go with the system unless chosen alone.
    if place == 1 {
        let all = choice(0);
        k = if k == smooth::LOOK { all.0 } else { k };
        size = if size == 0 { all.1 } else { size };
    }
    let (own, own_size) = [(of.system, of.size), (of.icons, of.icon_size), (0, 0), (of.columns, 0)][place];
    let k = if k == smooth::LOOK { own as u64 } else { k };
    (fonts_of(place)[k as usize].0, if size == 0 { own_size as u32 } else { size }, by_look)
}

/// Tells the desk which fonts to write in (from SETENV, so at start too).
pub fn apply_env(name: &str, _text: &str) {
    if PLACES.iter().any(|p| name.as_bytes().eq_ignore_ascii_case(p.0)) {
        let doc = document().map_or(Some(0), |d| PAPER_FONTS.iter().position(|f| f.eq_ignore_ascii_case(d)));
        let (sys, icons, dos) = (choice(0), choice(1), choice(3));
        let word = sys.0
            | (sys.1 as u64) << 4
            | icons.0 << 8
            | (icons.1 as u64) << 12
            | dos.0 << 16
            | (doc.unwrap_or(15) as u64) << 20;
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 26, word);
    }
}

/// `FONTS SET SYSTEM|ICONS|DOCUMENTS|DOS <font|LOOK> [9..12]` (step 1684);
/// `FONTS SYSTEM` is the same for the first.
fn set(arg: &str) {
    let word = arg.split(' ').next().unwrap_or("");
    let Some(place) = PLACES.iter().position(|p| p.2.iter().any(|w| w.eq_ignore_ascii_case(word))) else {
        println!("FONTS SET SYSTEM|ICONS|DOCUMENTS|DOS <font|LOOK> [9..12]");
        return crate::scripts::set_rc(10);
    };
    let arg = arg[word.len()..].trim();
    if arg.is_empty() {
        return told(place);
    }
    let mut line = Txt::new();
    if place == DOCS {
        let name = arg.trim_matches('"');
        line.push(name.get(..44).unwrap_or(name));
    } else {
        let (old, size) = choice(place);
        let asked = match arg.parse::<u32>() {
            Ok(n) => (9..=12).contains(&n).then_some((old, n)),
            // A font without a size keeps the size.
            _ => smooth::parse_in(fonts_of(place), arg)
                .map(|(k, n)| (k, if n == 0 && k != smooth::LOOK { size } else { n })),
        };
        let Some((k, size)) = asked else {
            println!("FONTS SET {} LOOK [9..12]", PLACES[place].2[1]);
            for f in fonts_of(place) {
                println!("  \"{}\"", f.0);
            }
            return crate::scripts::set_rc(10);
        };
        line.push(fonts_of(place).get(k as usize).map_or("look", |f| f.0));
        if size > 0 && place != 3 {
            let _ = write!(line, " {}", size);
        }
    }
    crate::looks::keep(core::str::from_utf8(PLACES[place].0).unwrap_or(""), line.as_str());
    told(place);
}

fn told(place: usize) {
    let (font, size, by_look) = now(place);
    // The pixel fonts have one size.
    let size = if font.starts_with("Neo ") { 0 } else { size };
    let mut t = tr(PLACES[place].1 .0, PLACES[place].1 .1);
    let _ = write!(t, ": {}", font);
    if size > 0 {
        let _ = write!(t, " {}", size);
    }
    let why = match (by_look, place) {
        (false, _) => tr(" (tvoj izbor)", " (your choice)"),
        (_, DOCS) => tr(" (isti u svakom izgledu)", " (the same in every look)"),
        _ => tr(" (kao izgled)", " (as the look)"),
    };
    println!("{}{}", t.as_str(), why);
}

/// `LOOK FONTS` (step 1684): what is written in now and why.
pub fn of_look() {
    (0..PLACES.len()).for_each(told);
}

/// `FONTS TEXT 1..8`: one scale for the size of everything written; 1 to 4
/// are 9 to 12 points, from 5 the whole desk grows (SCALE).
fn text_size(arg: &str) {
    let Some(n) = arg.trim().parse::<u32>().ok().filter(|n| (1..=8).contains(n)) else {
        println!(
            "FONTS TEXT 1..8: {}",
            tr("1 do 4 slova, 5 do 8 ceo sto", "1 to 4 the letters, 5 to 8 the whole desk")
        );
        return crate::scripts::set_rc(10);
    };
    let scale = ["100", "125", "150", "175", "200"][n.saturating_sub(4) as usize];
    if crate::access::scale_now() != scale.parse().unwrap_or(100) {
        crate::access::scale(scale);
    }
    let mut t = Txt::new();
    let _ = write!(t, "system {}", 8 + n.min(4));
    set(t.as_str());
}

const FACE: [(&str, &str); 4] =
    [("Obična", "Regular"), ("Masna", "Bold"), ("Kosa", "Italic"), ("Masna kosa", "Bold italic")];

fn face(font: usize, style: usize) -> Face {
    Face { font: font as u8, bold: style & 1 != 0, italic: style & 2 != 0, ..Face::default() }
}

/// `FONTS SHAPE "<font>" [BOLD] [ITALIC] "<words>"` (step 1687): what each
/// letter became, how wide it is and how the pairs stand.
fn shape(shell: &Shell, arg: &str) {
    let mut words = crate::quillcmd::Words(arg);
    let (Some(name), mut style, mut text) = (words.next(), 0, "") else {
        println!("FONTS SHAPE \"PT Serif\" ITALIC \"{}\"", tr("град", "град fi AV"));
        return crate::scripts::set_rc(10);
    };
    for w in words {
        match w {
            _ if w.eq_ignore_ascii_case("bold") || w.eq_ignore_ascii_case("masno") => style |= 1,
            _ if w.eq_ignore_ascii_case("italic") || w.eq_ignore_ascii_case("koso") => style |= 2,
            _ => text = w,
        }
    }
    if !quillfont::ready(shell) {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    }
    let here = quillfont::stand_in(name).unwrap_or(name);
    let at = quillfont::names().iter().position(|n| n.as_str().eq_ignore_ascii_case(here)).unwrap_or(0);
    let f = Face { other: neo_page::sheet::other_cyrillic(text), ..face(at, style) };
    println!("{} {}: {}", quillfont::names()[at].as_str(), tr(FACE[style].0, FACE[style].1), text);
    let mut sum = 0;
    quillfont::shaped(&f, text, &mut |s| {
        sum += s.wide + s.pair;
        let mut t = Txt::new();
        if s.pair != 0 {
            let _ = write!(t, "  {} {:+}", tr("par", "pair"), s.pair);
        }
        if s.serbian {
            t.push(tr("  srpski oblik", "  Serbian shape").as_str());
        }
        if s.many > 1 {
            t.push(tr("  sraslo", "  grown together").as_str());
        }
        println!("  {:<4} {:<24} {:>5} {:>5}{}", s.says, quillfont::face_name(s.face), s.glyph, s.wide, t.as_str());
    });
    println!("  {} {}", tr("širina u 1/2048 veličine:", "width in 1/2048 of the size:"), sum);
    quillfont::closed();
}

/// `FONTS LIST`, and `FONTS CHECK`: only the families with a face missing.
fn list(shell: &Shell, check: bool) {
    if !quillfont::ready(shell) {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    }
    let mut short = 0;
    for (k, name) in quillfont::names().iter().enumerate() {
        let has = quillfont::cuts(k);
        let whole = has.iter().all(|h| *h);
        short += !whole as u32;
        if check && whole {
            continue;
        }
        let mut t = Txt::new();
        for (style, _) in has.iter().enumerate().filter(|h| *h.1 != check) {
            let _ = write!(t, "{}{}", if t.as_str().is_empty() { "" } else { ", " }, tr(FACE[style].0, FACE[style].1));
        }
        println!("  {:<18} {}", name.as_str(), t.as_str());
    }
    if check {
        println!(
            "FONTS: {} {}",
            short,
            tr(
                "porodica nema sve rezove; njih Pero podeblja ili nagne samo.",
                "families lack a face; Quill thickens or leans the plain one for it."
            )
        );
    }
    quillfont::closed();
}

// -------------------------------------------------------------- the window

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const PAPER: u32 = 0xFFFFFF;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x5C5C5C;
const PICK: u32 = 0xC8DAEE;
const LINE: u32 = 0xD4D8DC;
const ROWS: usize = 11;
const LY: i32 = 30;
const RH: i32 = 22;
/// The list's width, and where the sample begins.
const LW: i32 = 196;
const SX: i32 = 212;

static MENU: [Row; 9] = [
    row("Veća slova", "Larger letters", ("+", "+"), b"+"),
    row("Manja slova", "Smaller letters", ("-", "-"), b"-").under(),
    row("Ovim fontom piše sistem", "The system writes in this font", ("S", "S"), b"s"),
    row("Natpisi ikona u ovom fontu", "Icons' names in this font", ("N", "N"), b"n"),
    row("Novi dokumenti u ovom fontu", "New documents in this font", ("D", "D"), b"d"),
    row("Neo DOS u ovom fontu", "Neo DOS in this font", ("O", "O"), b"o"),
    row("Sve kao izgled", "Everything as the look", ("L", "L"), b"l").under(),
    row("Omiljeni (da/ne)", "Favourite (on/off)", ("*", "*"), b"*").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

/// The button of a font looked at from a folder.
const INSTALL: (i32, i32, i32, i32) = (W - 170, H - 24, 130, 22);

/// Where the four places begin, and how high one is.
const PY: i32 = 277;
const PH: i32 = 24;

/// Whether the family can be the font of that place.
fn can(sel: usize, place: usize) -> bool {
    let name = quillfont::names()[sel].as_str();
    place == DOCS || fonts_of(place).iter().any(|f| f.0 == name && !f.1.is_empty())
}
/// The family into the place.
fn put(sel: usize, place: usize) {
    if can(sel, place) {
        let mut t = Txt::new();
        let _ = write!(t, "{} \"{}\"", PLACES[place].2[1], quillfont::names()[sel].as_str());
        set(t.as_str());
    }
}
/// The four places: whose font it is now, with a sample; those the chosen
/// family can go into have a button (grey where it cannot).
fn places(c: &Canvas, sel: usize) {
    for (k, p) in PLACES.iter().enumerate() {
        let y = PY + k as i32 * PH;
        c.rect(8, y, W - 16, PH - 3, PANEL);
        c.frame(8, y, W - 16, PH - 3, LINE);
        c.label(14, y + 3, tr(p.1 .0, p.1 .1).as_str(), ACCENT);
        let (font, size, _) = now(k);
        let mut t = Txt::new();
        t.push(font);
        if size > 0 {
            let _ = write!(t, " {}", size);
        }
        c.label(118, y + 3, t.as_str(), INK);
        let sample = tr("Žuti đak, Њу Љиг 123", "Quick fox, Žuti Њу 123");
        match quillfont::names().iter().position(|n| n.as_str() == font) {
            Some(f) => quillfont::text(c, &face(f, 0), 280, y + 16, sample.as_str(), 16, INK),
            _ => c.letters(None, 280, y + 3, sample.as_str(), 1, INK),
        };
        let on = can(sel, k);
        c.rect(W - 142, y + 2, 130, PH - 7, if on { ACCENT } else { LINE });
        let t = tr("Stavi izabrani", "Put the chosen");
        let x = W - 142 + (130 - neo_gfx::label_width(t.as_str())) / 2;
        c.label(x, y + 2, t.as_str(), if on { PAPER } else { MUTED });
    }
}

fn draw(c: &Canvas, at: usize, px: i32, file: Option<(&str, &Txt)>) {
    let (names, rows) = (quillfont::names(), quillfont::rows());
    let sel = rows[at] as usize;
    c.rect(0, 0, W, H, BACK);
    c.label(8, 7, tr("Fontovi", "Fonts").as_str(), ACCENT);
    c.rect(8, LY, LW, ROWS as i32 * RH + 2, PANEL);
    c.frame(8, LY, LW, ROWS as i32 * RH + 2, LINE);
    let first = (at + 1).saturating_sub(ROWS);
    c.set_clip((9, LY + 1, LW - 2, ROWS as i32 * RH));
    for (r, k) in (first..rows.len().min(first + ROWS)).enumerate() {
        let y = LY + 1 + r as i32 * RH;
        if k == at {
            c.rect(10, y, LW - 4, RH, PICK);
        }
        if rows[k] & quillfont::GROUP != 0 {
            let g = quillfont::GROUPS[(rows[k] & 7) as usize % 6];
            let g = tr(g.0, g.1);
            c.label(13, y + 4, g.as_str().split(',').next().unwrap_or(""), ACCENT);
            continue;
        }
        let k = rows[k] as usize;
        quillfont::text(c, &face(k, 0), 22, y + 16, names[k].as_str(), 16, INK);
        if quillfont::favourite(k) {
            quillfont::text(c, &face(15, 0), LW - 12, y + 16, "★", 16, ACCENT);
        }
    }
    c.clear_clip();
    let high = ROWS as i32 * RH + 2;
    c.rect(SX, LY, W - SX - 8, high, PAPER);
    c.frame(SX, LY, W - SX - 8, high, LINE);
    let has = quillfont::cuts(sel);
    let sample = tr("Šta će žaba, Đorđe? град потпис fi AV", "A quick fox, Šabac, град потпис fi AV");
    for style in 0..4 {
        let y = LY + 4 + style as i32 * 60;
        let mut t = Txt::new();
        t.push(tr(FACE[style].0, FACE[style].1).as_str());
        if !has[style] {
            t.push(tr(" (crta je Pero)", " (drawn by Quill)").as_str());
        }
        c.label(SX + 10, y, t.as_str(), MUTED);
        // As much as fits in the window.
        let f = face(sel, style);
        let wide = W - SX - 28;
        let mut end = sample.as_str().len();
        while end > 0 && quillfont::width(&f, &sample.as_str()[..end], px) > wide {
            end -= 1;
            while !sample.as_str().is_char_boundary(end) {
                end -= 1;
            }
        }
        quillfont::text(c, &f, SX + 10, y + 18 + px, &sample.as_str()[..end], px, INK);
    }
    places(c, sel);
    if let Some((name, said)) = file {
        // A file looked at, not in Quill's list yet.
        let done = !said.as_str().is_empty();
        c.label(8, H - 21, if done { said.as_str() } else { name }, if done { INK } else { MUTED });
        if !done {
            let (x, y, w, h) = INSTALL;
            c.rect(x, y, w, h, ACCENT);
            let t = tr("Instaliraj (I)", "Install (I)");
            c.label(x + (w - neo_gfx::label_width(t.as_str())) / 2, y + 4, t.as_str(), PAPER);
        }
        return;
    }
    // What it stands in for, or whose it is.
    let mut t = Txt::new();
    if quillfont::yours(sel) {
        t.push(tr("Tvoj font, iz DH0:Fonts/ ili WORK:Fonts/.", "Your font, from DH0:Fonts/ or WORK:Fonts/.").as_str());
    } else {
        for n in quillfont::stands_for(sel) {
            let first = t.as_str().is_empty();
            t.push(if first { tr("Umesto: ", "Stands in for: ") } else { tr(", ", ", ") }.as_str());
            t.push(n);
        }
    }
    if t.as_str().is_empty() {
        t = tr(
            "Svoje fontove (.ttf) stavi u DH0:Fonts/; rezovi su Ime-Bold.ttf i Ime-Italic.ttf.",
            "Put your own fonts (.ttf) in DH0:Fonts/; faces are Name-Bold.ttf and Name-Italic.ttf.",
        );
    }
    let t = t.as_str();
    c.label(8, H - 21, t.get(..77).unwrap_or(t), MUTED);
}

/// The window; `file` is a font somewhere else, to look at and install.
fn window(shell: &Shell, file: Option<&str>) {
    crate::drawer::close_window();
    if !quillfont::ready(shell) {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    }
    let Ok(win) = Window::open("Fonts", W, H) else {
        quillfont::closed();
        return list(shell, false);
    };
    let peeked = file.and_then(|f| quillfont::peek(shell, f));
    if file.is_some() && peeked.is_none() {
        let _ = win.close();
        quillfont::closed();
        println!("{}: {}", file.unwrap_or(""), tr("to nije font koji Neo može da crta.", "not a font Neo can draw."));
        return;
    }
    let mut said = Txt::new();
    let (mut at, mut px) = (quillfont::row_of(peeked.unwrap_or(0)), 22i32);
    let mut ctx = Ctx::with_help("fonts", (W, H));
    let (mut esc, mut redraw) = (0u8, true);
    'run: loop {
        while let Some(ev) = ctx.next_key(&win) {
            redraw = true;
            let sel = quillfont::rows()[at] as usize;
            let bits = (0..4).filter(|p| can(sel, *p)).fold(0b1_1100_0011, |b, p| b | 4 << p);
            if ctx.table(&ev, (W, H), |_, _| (&MENU, bits)) {
                continue;
            }
            match ev {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    match k {
                        b'A' | b'B' => at = quillfont::next_row(at, k == b'B'),
                        _ => {}
                    }
                }
                Event::Key(b'+' | b'=') => (esc, px) = (0, (px + 2).min(28)),
                Event::Key(b'-') => (esc, px) = (0, (px - 2).max(10)),
                Event::Key(b'*') => {
                    quillfont::star(sel);
                    at = quillfont::row_of(sel);
                }
                Event::Key(b'i' | b'I' | b'\r' | b'\n') if peeked.is_some() => {
                    esc = 0;
                    said = copied(shell, file.unwrap_or(""), said);
                }
                Event::Click { x, y, buttons }
                    if buttons & 1 != 0
                        && peeked.is_some()
                        && (INSTALL.0..INSTALL.0 + INSTALL.2).contains(&x)
                        && y >= INSTALL.1 =>
                {
                    said = copied(shell, file.unwrap_or(""), said);
                }
                Event::Key(k) if b"sndo".contains(&k.to_ascii_lowercase()) => {
                    esc = 0;
                    put(sel, b"sndo".iter().position(|c| *c == k.to_ascii_lowercase()).unwrap_or(0));
                }
                Event::Key(b'l' | b'L') => {
                    esc = 0;
                    for p in PLACES {
                        crate::looks::keep(core::str::from_utf8(p.0).unwrap_or(""), "look");
                    }
                }
                Event::Click { x, y, buttons }
                    if buttons & 1 != 0 && x >= W - 142 && (PY..PY + 4 * PH).contains(&y) =>
                {
                    put(sel, ((y - PY) / PH) as usize);
                }
                Event::Key(_) => esc = 0,
                Event::Click { x, y, buttons } if buttons & 1 != 0 && (8..8 + LW).contains(&x) => {
                    let r = (y - LY - 1).div_euclid(RH);
                    let k = (at + 1).saturating_sub(ROWS) + r.max(0) as usize;
                    let row = quillfont::rows().get(k);
                    if (0..ROWS as i32).contains(&r) && row.is_some_and(|r| r & quillfont::GROUP == 0) {
                        at = k;
                    }
                }
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if core::mem::take(&mut esc) == 1 {
            break;
        }
        if core::mem::take(&mut redraw) {
            draw(&win.canvas, at, px, file.map(|f| (f, &said)));
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE });
            let _ = win.drawn();
        }
        neo_rt::sleep(3);
    }
    let _ = win.close();
    if peeked.is_some() {
        quillfont::unpeek();
    }
    quillfont::closed();
}

/// Copies the font looked at into the person's folder, once.
fn copied(shell: &Shell, file: &str, said: Txt) -> Txt {
    if !said.as_str().is_empty() {
        return said;
    }
    let mut to = Txt::new();
    to.push("DH0:Fonts/");
    to.push(file.rsplit(['/', ':']).next().unwrap_or(file));
    let ok = shell.copy_quiet(file, to.as_str(), true);
    let mut t = if ok {
        tr("Instaliran, na spisku je: ", "Installed, it is in the list: ")
    } else {
        tr("Nije snimljen: ", "Not written: ")
    };
    t.push(to.as_str());
    t
}
