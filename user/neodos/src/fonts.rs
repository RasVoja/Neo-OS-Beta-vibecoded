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
        return window(shell);
    }
    let is = |a: &str, b: &str| file.eq_ignore_ascii_case(a) || file.eq_ignore_ascii_case(b);
    if is("list", "spisak") || is("list family", "list families") || is("check", "provera") {
        return list(shell, is("check", "provera"));
    }
    if let Some(rest) = after_system(file) {
        return system(rest);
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

static MENU: [Row; 4] = [
    row("Veća slova", "Larger letters", ("+", "+"), b"+"),
    row("Manja slova", "Smaller letters", ("-", "-"), b"-").under(),
    row("Ovim fontom piše sistem", "The system writes in this font", ("S", "S"), b"s").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

/// The family's number among the fonts the system can write in.
fn in_system(sel: usize) -> Option<usize> {
    let name = quillfont::names()[sel].as_str();
    smooth::FONTS.iter().position(|f| f.0 == name && !f.1.is_empty())
}

fn draw(c: &Canvas, sel: usize, px: i32) {
    let names = quillfont::names();
    c.rect(0, 0, W, H, BACK);
    c.text(8, 7, tr("Fontovi", "Fonts").as_str(), 1, ACCENT);
    c.rect(8, LY, LW, ROWS as i32 * RH + 2, PANEL);
    c.frame(8, LY, LW, ROWS as i32 * RH + 2, LINE);
    let first = (sel + 1).saturating_sub(ROWS);
    for (r, k) in (first..names.len().min(first + ROWS)).enumerate() {
        let y = LY + 1 + r as i32 * RH;
        if k == sel {
            c.rect(10, y, LW - 4, RH, PICK);
        }
        quillfont::text(c, &face(k, 0), 16, y + 16, names[k].as_str(), 16, INK);
    }
    let high = ROWS as i32 * RH + 2;
    c.rect(SX, LY, W - SX - 8, high, PAPER);
    c.frame(SX, LY, W - SX - 8, high, LINE);
    let has = quillfont::cuts(sel);
    let sample = tr("Šta će žaba u čaši, Đorđe? Љубав 123", "A quick brown fox, Šabac, Љубав 123");
    for style in 0..4 {
        let y = LY + 8 + style as i32 * 76;
        let mut t = Txt::new();
        t.push(tr(FACE[style].0, FACE[style].1).as_str());
        if !has[style] {
            t.push(tr(" (crta je Pero)", " (drawn by Quill)").as_str());
        }
        c.text(SX + 10, y, t.as_str(), 1, MUTED);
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
    c.text(8, H - 24, t.get(..77).unwrap_or(t), 1, MUTED);
}

fn window(shell: &Shell) {
    crate::drawer::close_window();
    if !quillfont::ready(shell) {
        println!("{}", tr("Nema memorije.", "No memory."));
        return;
    }
    let Ok(win) = Window::open("Fonts", W, H) else {
        quillfont::closed();
        return list(shell, false);
    };
    let (mut sel, mut px) = (0usize, 22i32);
    let mut ctx = Ctx::with_help("fonts", (W, H));
    let (mut esc, mut redraw) = (0u8, true);
    let count = quillfont::names().len();
    'run: loop {
        while let Some(ev) = ctx.next_key(&win) {
            redraw = true;
            if ctx.table(&ev, (W, H), |_, _| (&MENU, if in_system(sel).is_some() { 0b1111 } else { 0b1011 })) {
                continue;
            }
            match ev {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    match k {
                        b'A' => sel = sel.saturating_sub(1),
                        b'B' => sel = (sel + 1).min(count - 1),
                        _ => {}
                    }
                }
                Event::Key(b'+' | b'=') => (esc, px) = (0, (px + 2).min(36)),
                Event::Key(b'-') => (esc, px) = (0, (px - 2).max(10)),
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
                    let k = (sel + 1).saturating_sub(ROWS) as i32 + r;
                    if (0..ROWS as i32).contains(&r) && k < count as i32 {
                        sel = k as usize;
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
            draw(&win.canvas, sel, px);
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE });
            let _ = win.drawn();
        }
        neo_rt::sleep(3);
    }
    let _ = win.close();
    quillfont::closed();
}
