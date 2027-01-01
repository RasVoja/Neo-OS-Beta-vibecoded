//! FONTS / FONTOVI (step 631, first part): what a TrueType or OpenType
//! font is and whether it carries every Serbian letter, Latin and
//! Cyrillic, read with neo-font.library (alias diskfont.library).
//! `FONTS <file.ttf>`; `FONTS LIST` names the families and their faces,
//! `FONTS CHECK` what is missing (step 1686).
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
    if let Some(rest) = after_system(file) {
        return system(rest);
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

/// What follows `SYSTEM` (`SISTEM`), or `None`.
fn after_system(arg: &str) -> Option<&str> {
    let word = arg.split(' ').next()?;
    ["system", "sistem"].iter().any(|w| word.eq_ignore_ascii_case(w)).then(|| arg[word.len()..].trim())
}

/// The system's letters now: the font's number in `smooth::FONTS`, points.
fn letters() -> (usize, u32) {
    let t = crate::var_value(b"sysfont").and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("");
    smooth::parse(t).unwrap_or((1, 10))
}

/// Tells the desk which letters to write in (from SETENV, so at start too).
pub fn apply_env(name: &str, _text: &str) {
    if name.eq_ignore_ascii_case("sysfont") {
        let (k, size) = letters();
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 26, k as u64 | (size as u64) << 8);
    }
}

/// `FONTS SYSTEM ["Noto Sans"|"PT Sans"|Inter|OFF] [9..12]` (step 1683).
fn system(arg: &str) {
    let (now, size) = letters();
    let mut t = Txt::new();
    if let Ok(n) = arg.parse::<u32>() {
        let _ = write!(t, "{} {}", smooth::FONTS[now.max(1)].0, n);
    } else if !arg.is_empty() {
        t.push(arg.get(..40).unwrap_or(arg));
        // A font without a size keeps the size.
        if !arg.rsplit(' ').next().is_some_and(|w| w.parse::<u32>().is_ok()) {
            let _ = write!(t, " {}", size);
        }
    }
    if !arg.is_empty() {
        let Some((k, size)) = smooth::parse(t.as_str()) else {
            println!(
                "{}",
                tr(
                    "FONTS SYSTEM \"Noto Sans\", \"PT Sans\", Inter ili OFF, veličina 9 do 12.",
                    "FONTS SYSTEM \"Noto Sans\", \"PT Sans\", Inter or OFF, size 9 to 12."
                )
            );
            crate::scripts::set_rc(10);
            return;
        };
        let mut line = Txt::new();
        let _ = write!(line, "{} {}", if k == 0 { "off" } else { smooth::FONTS[k].0 }, size);
        crate::looks::keep("sysfont", line.as_str());
    }
    let (k, size) = letters();
    if k == 0 {
        println!("{}", tr("Sistem piše pikselskim slovima Neo 8x16.", "The system writes in the pixel font Neo 8x16."));
    } else {
        println!("{} {} {}.", tr("Sistem piše fontom", "The system writes in"), smooth::FONTS[k].0, size);
    }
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
const ROWS: usize = 15;
const LY: i32 = 30;
const RH: i32 = 22;
/// The list's width, and where the sample begins.
const LW: i32 = 196;
const SX: i32 = 212;

static MENU: [Row; 5] = [
    row("Veća slova", "Larger letters", ("+", "+"), b"+"),
    row("Manja slova", "Smaller letters", ("-", "-"), b"-").under(),
    row("Ovim fontom piše sistem", "The system writes in this font", ("S", "S"), b"s").under(),
    row("Omiljeni (da/ne)", "Favourite (on/off)", ("*", "*"), b"*").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

/// The button of a font looked at from a folder.
const INSTALL: (i32, i32, i32, i32) = (W - 170, H - 29, 130, 24);

/// The family's number among the fonts the system can write in.
fn in_system(sel: usize) -> Option<usize> {
    let name = quillfont::names()[sel].as_str();
    smooth::FONTS.iter().position(|f| f.0 == name && !f.1.is_empty())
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
        let y = LY + 8 + style as i32 * 76;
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
        quillfont::text(c, &f, SX + 10, y + 22 + px, &sample.as_str()[..end], px, INK);
    }
    if let Some((name, said)) = file {
        // A file looked at, not in Quill's list yet.
        let done = !said.as_str().is_empty();
        c.label(8, H - 24, if done { said.as_str() } else { name }, if done { INK } else { MUTED });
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
    c.label(8, H - 24, t.get(..77).unwrap_or(t), MUTED);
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
            if ctx.table(&ev, (W, H), |_, _| (&MENU, if in_system(sel).is_some() { 0b11111 } else { 0b11011 })) {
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
                Event::Key(b'+' | b'=') => (esc, px) = (0, (px + 2).min(36)),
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
                Event::Key(b's' | b'S') => {
                    esc = 0;
                    if let Some(k) = in_system(sel) {
                        let mut t = Txt::new();
                        let _ = write!(t, "\"{}\"", smooth::FONTS[k].0);
                        system(t.as_str());
                    }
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
