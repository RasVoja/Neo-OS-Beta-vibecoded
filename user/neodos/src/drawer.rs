//! The Drawer (step 226): a volume's files as icons in a window of Neo
//! DOS's own, each icon made from the file itself through the datatypes
//! (`neo_gfx::datatypes`): a QOI picture shows its thumbnail (from the
//! thumbnail cache of step 302), a text its first lines, a program the
//! Neo DOS icon, the rest the icon of their kind with its colour. The files
//! are read and the thumbnails made here, in Neo DOS, never in the desk.
//! `DATATYPE <file>` says what one file is.
//!
//! Inspired by: the Workbench drawer window (Amiga, 1985), Amiga datatypes
//! (1992), Enhancer's thumbnail icons (AmigaOS 4), the Mac Finder's icon
//! view with previews (2007).

use crate::{setenv, tr, var_value, Shell, Txt, VOLUMES};
use neo_gfx::ctxmenu::{Colors, Entry};
use neo_gfx::datatypes::{self, Kind};
use neo_gfx::{icons, thumb, Canvas, Event, Window};
use neo_rt::println;

const COLS: i32 = 5;
const ROWS: i32 = 3;
const CELL_W: i32 = 88;
const CELL_H: i32 = 80;
const W: i32 = COLS * CELL_W + 8;
const H: i32 = ROWS * CELL_H + 24;
const PAGE: u32 = 0xE8E8E8;
const INK: u32 = 0x202020;

static mut WIN: Option<Window> = None;
static mut T: thumb::Thumb = thumb::Thumb { w: 0, h: 0, px: [0; thumb::SIDE * thumb::SIDE] };
static mut ICON: [u32; 48 * 48] = [0; 48 * 48];
static mut PIC: [u8; 2 << 20] = [0; 2 << 20];

/// The last place shown (`VOLUME:folder`), so the switches below can show
/// it again; and its length.
static mut LAST: [u8; 120] = [0; 120];
static mut LAST_LEN: usize = 0;

/// Whether a switch kept in ENVARC: is on (`on`, `da`), else `default`.
fn switch(env: &str, default: bool) -> bool {
    match var_value(env.as_bytes()).and_then(|v| core::str::from_utf8(v).ok()).map(str::trim) {
        Some(t) if !t.is_empty() => ["on", "da", "yes", "1"].iter().any(|w| t.eq_ignore_ascii_case(w)),
        _ => default,
    }
}

/// Hidden files (step 764, MorphOS's Cabinet): names that start with a
/// dot, icons' `.info` files, Quill's `.neo-keep` copies and the notes file
/// itself. `DRAWER HIDDEN ON` shows them.
fn hidden(name: &str) -> bool {
    let short = name.rsplit('/').next().unwrap_or(name);
    short.starts_with('.') || short.ends_with(".info") || short.ends_with(".neo-keep") || name == "filenotes"
}

/// The Drawer's own loop (`DRAWER <volume:> GO`, round 72): the files
/// skipped before the first icon (scrolling), the chosen icon, the names
/// of the icons shown and the volume they are on, whether more follow, and
/// whether a redraw should print nothing in Neo DOS.
static mut SKIP: usize = 0;
static mut SEL: usize = usize::MAX;
static mut NAMES: [[u8; 200]; (COLS * ROWS) as usize] = [[0; 200]; (COLS * ROWS) as usize];
static mut NLEN: [usize; (COLS * ROWS) as usize] = [0; (COLS * ROWS) as usize];
static mut SHOWN: usize = 0;
static mut MORE: bool = false;
static mut VOL: usize = 0;
static mut QUIET: bool = false;
/// F2 rename in place (step 617, K33): the new name while it is typed.
static mut EDIT: [u8; 64] = [0; 64];
static mut EDIT_LEN: usize = 0;
static mut EDITING: Option<usize> = None;

fn win() -> &'static mut Option<Window> {
    // Neo DOS runs one command at a time: the Drawer is used only here.
    unsafe { &mut *core::ptr::addr_of_mut!(WIN) }
}

/// Closes the Drawer's window, so another Neo DOS window (UI WINDOW,
/// step 617) can open: a program has one window.
pub fn close_window() {
    if let Some(w) = win().take() {
        let _ = w.close();
    }
}

/// Takes the Drawer's waiting events: the desk's close box closes it.
pub fn poll() {
    let Some(w) = win().as_ref() else { return };
    while let Ok(Some(e)) = w.poll() {
        if matches!(e, Event::Quit | Event::Key(0x1B)) {
            let _ = w.close();
            *win() = None;
            return;
        }
    }
}

/// DATATYPE <file>: what the file is, from its first bytes.
pub fn datatype(shell: &Shell, arg: &str) {
    let name = arg.trim();
    if name.is_empty() {
        println!("DATATYPE <file>");
        return;
    }
    let Some(f) = shell.open(name) else {
        crate::no_file(name);
        return;
    };
    let mut head = [0u8; 512];
    let n = neo_rt::read(f, &mut head, 0).unwrap_or(0);
    let size = neo_rt::file_size(f).unwrap_or(0);
    let _ = neo_rt::close(f);
    let k = datatypes::sniff(name, &head[..n]);
    let (sr, en) = k.name();
    if let Some((w, h, samp, prog)) = crate::jpeg::describe(&head[..n]) {
        // A JPEG photo: its size too (step 739).
        println!(
            "{}: {}, JPEG {} x {}, {}{} ({} {})",
            name,
            tr(sr, en),
            w,
            h,
            samp,
            if prog { tr(", progresivni", ", progressive") } else { neo_rt::lang::Txt::new() },
            size,
            tr("bajtova", "bytes")
        );
        return;
    }
    println!("{}: {} ({} {})", name, tr(sr, en), size, tr("bajtova", "bytes"));
}

/// The thumbnail cache, shared with THUMB (step 302).
fn cache() -> Option<thumb::Cache<'static>> {
    static mut AT: usize = 0;
    let at = unsafe { &mut *core::ptr::addr_of_mut!(AT) };
    if *at == 0 {
        let pages = thumb::BYTES.div_ceil(4096) as u64;
        *at = neo_rt::share(pages).and_then(neo_rt::map_device).ok()? as usize;
    }
    let mem = unsafe { core::slice::from_raw_parts_mut(*at as *mut u8, thumb::BYTES) };
    thumb::Cache::new(mem)
}

/// The thumbnail of a QOI or JPEG file into `t`: from the cache, or made
/// and kept there.
fn thumb_of(dir: neo_rt::Handle, name: &str, size: u64, time: u64, jpeg: bool, t: &mut thumb::Thumb) -> bool {
    let key = thumb::key(name, size, time);
    if cache().is_some_and(|mut ch| ch.get(key, t)) {
        return true;
    }
    let pic = unsafe { &mut *core::ptr::addr_of_mut!(PIC) };
    let Ok(f) = neo_rt::open(dir, name) else { return false };
    let mut got = 0;
    while got < size as usize {
        match neo_rt::read(f, &mut pic[got..], got as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => got += k,
        }
    }
    let _ = neo_rt::close(f);
    let made =
        if jpeg { crate::jpeg::thumb_from(&pic[..got], t).is_ok() } else { thumb::from_qoi(&pic[..got], t).is_ok() };
    if made {
        if let Some(mut ch) = cache() {
            ch.put(key, t);
        }
    }
    made
}

/// The thumbnail of a picture anywhere (step 1433: Quill's page); None when
/// it is not there or is not QOI or JPEG.
pub fn picture(dir: neo_rt::Handle, name: &str) -> Option<&'static thumb::Thumb> {
    let f = neo_rt::open(dir, name).ok()?;
    let mut head = [0u8; 4];
    let n = neo_rt::read(f, &mut head, 0).unwrap_or(0);
    let size = neo_rt::file_size(f).unwrap_or(0);
    let _ = neo_rt::close(f);
    let jpeg = head[..n].starts_with(b"\xFF\xD8\xFF");
    if !jpeg && !head[..n].starts_with(b"qoif") || size > (2 << 20) - 1 {
        return None;
    }
    let t = unsafe { &mut *core::ptr::addr_of_mut!(T) };
    let time = neo_rt::file_time(dir, name).unwrap_or(0);
    (thumb_of(dir, name, size, time, jpeg, t) && t.w > 0 && t.h > 0).then_some(&*t)
}

/// One file's icon at (x, y), 48 x 48; returns its kind.
fn icon(c: &Canvas, (x, y): (i32, i32), dir: neo_rt::Handle, name: &str) -> Kind {
    let mut head = [0u8; 512];
    let (n, size, time) = match neo_rt::open(dir, name) {
        Ok(f) => {
            let n = neo_rt::read(f, &mut head, 0).unwrap_or(0);
            let size = neo_rt::file_size(f).unwrap_or(0);
            let _ = neo_rt::close(f);
            (n, size, neo_rt::file_time(dir, name).unwrap_or(0))
        }
        Err(_) => (0, 0, 0),
    };
    let kind = datatypes::sniff(name, &head[..n]);
    let t = unsafe { &mut *core::ptr::addr_of_mut!(T) };
    let jpeg = kind == Kind::Picture && head[..n].starts_with(b"\xFF\xD8\xFF");
    if (kind == Kind::PictureQoi || jpeg) && size <= (2 << 20) - 1 {
        let have = thumb_of(dir, name, size, time, jpeg, t);
        if have && t.w > 0 && t.h > 0 {
            // The thumbnail, 48 pixels on its longer side, framed.
            let s = t.w.max(t.h);
            let (tw, th) = ((t.w * 48 / s) as i32, (t.h * 48 / s) as i32);
            let (ox, oy) = (x + (48 - tw) / 2, y + (48 - th) / 2);
            for yy in 0..th {
                for xx in 0..tw {
                    let sx = xx as usize * s / 48;
                    let sy = yy as usize * s / 48;
                    c.put(ox + xx, oy + yy, t.px[sy * thumb::SIDE + sx]);
                }
            }
            c.frame(ox - 1, oy - 1, tw + 2, th + 2, 0x404040);
            return kind;
        }
    }
    if matches!(kind, Kind::Text | Kind::Script | Kind::Sums) {
        // A page with its first lines, greyed to their length.
        c.rect(x + 8, y + 2, 32, 44, 0xFFFFFF);
        c.frame(x + 8, y + 2, 32, 44, 0x404040);
        c.rect(x + 9, y + 3, 30, 3, kind.tint());
        for (i, line) in head[..n].split(|&b| b == b'\n').take(8).enumerate() {
            let len = (line.len() as i32 * 24 / 40).min(24);
            if len > 0 {
                c.rect(x + 12, y + 9 + 4 * i as i32, len, 2, 0x808080);
            }
        }
        return kind;
    }
    if crate::office::kind(name).is_some() || name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(".doc") {
        // Round 107: a written page, not a packet, though it is a ZIP inside.
        c.rect(x + 8, y + 2, 32, 44, 0xFFFFFF);
        c.frame(x + 8, y + 2, 32, 44, 0x404040);
        c.rect(x + 9, y + 3, 30, 6, 0x2F6FD0);
        for (i, len) in [16, 24, 24, 20, 0, 24, 22, 12].iter().enumerate() {
            c.rect(x + 12, y + 13 + 4 * i as i32, *len, 2, 0x707070);
        }
        return kind;
    }
    let px = unsafe { &mut *core::ptr::addr_of_mut!(ICON) };
    // Round 86: the icon's own set (ICONS TAKE, ICONS MIX) and the look's
    // own drawing of it.
    let set = crate::iconsets::for_icon(kind.icon());
    icons::render_set(icons::icon_in(set, kind.icon()), 48, set, px);
    icons::draw(c, x, y, 48, px, None);
    if kind.icon() == 2 {
        // The kind's colour on the document's corner.
        c.rect(x + 12, y + 38, 24, 4, kind.tint());
    }
    kind
}

/// DRAWER <volume:> (FIOKA): the volume's files as icons in a window;
/// DRAWER CLOSE closes it. Prints what it showed. `DRAWER <volume:> GO`
/// stays in the Drawer for keys and clicks; it returns the OPEN command
/// for the icon opened there, for Neo DOS to run.
pub fn drawer(shell: &Shell, arg: &str) -> Option<Txt> {
    let arg = arg.trim();
    let go_word = arg.rsplit_once(' ').filter(|(_, w)| w.eq_ignore_ascii_case("go") || w.eq_ignore_ascii_case("kreni"));
    if let Some((vol, _)) = go_word {
        unsafe {
            SKIP = 0;
            SEL = 0;
        }
        draw(shell, vol.trim());
        return win().is_some().then(|| go(shell)).flatten();
    }
    if !unsafe { QUIET } {
        unsafe {
            SKIP = 0;
            SEL = usize::MAX;
        }
    }
    draw(shell, arg);
    None
}

/// The Drawer's loop (round 72, step 764's F-keys): arrows choose an
/// icon, Enter or a second click opens it, the wheel and the arrows past
/// the edge scroll, H (F3) shows hidden files, N (F4) the notes, L copies
/// the link, a right click gives the same as a menu, Esc goes back to
/// Neo DOS with the Drawer left open. Inspired by: the Workbench drawer
/// with the keyboard (AmigaOS 3.5, 1999), Cabinet Pro's F-keys (MorphOS).
fn go(shell: &Shell) -> Option<Txt> {
    println!(
        "{}",
        tr(
            "Fioka: strelice biraju, Enter otvara, F2 preimenuje, H skriveni (F3), N beleške (F4), L veza, desni klik meni, Esc nazad.",
            "Drawer: arrows choose, Enter opens, F2 renames, H hidden (F3), N notes (F4), L link, right click menu, Esc back."
        )
    );
    let t = |sr: &'static str, en: &'static str| if crate::dos_lang() >= 2 { sr } else { en };
    let entries = [
        Entry::new(t("Otvori", "Open"), "Enter"),
        Entry::new(t("Preimenuj", "Rename"), "F2"),
        // Step 1563: a picture goes on the desk.
        Entry::new(t("Sliku na radni sto", "Picture onto the desk"), "P").then_line(),
        Entry::new(t("Skriveni fajlovi", "Hidden files"), "H"),
        Entry::new(t("Beleške", "Notes"), "N"),
        Entry::new(t("Kopiraj vezu", "Copy link"), "L").then_line(),
        // Step 762: Prefs › Look.
        Entry::new(t("Podešavanja ovog programa", "Settings of this program"), "Win+,"),
        Entry::new(t("Nazad u Neo DOS", "Back to Neo DOS"), "Esc"),
    ];
    let keys: [&[u8]; 8] = [b"\r", b"\x1bOQ", b"p", b"h", b"n", b"l", b"\0\x00", b"q"];
    let colors = Colors { page: PAGE, ink: INK, muted: 0x707070, accent: 0x2F6FB0, line: 0xA0A0A0 };
    let mut ctx = crate::ctxrun::Ctx::new();
    let mut esc = 0u8;
    loop {
        let mut redraw = false;
        let mut open: Option<usize> = None;
        let mut paper: Option<usize> = None;
        let mut leave = false;
        loop {
            let e = {
                let w = win().as_ref()?;
                match ctx.next(w) {
                    Some(e) => e,
                    None => break,
                }
            };
            if ctx.at.is_some() && ctx.take(&e, &entries, &keys) {
                redraw = true;
                continue;
            }
            let (sel, shown) = unsafe { (SEL, SHOWN) };
            // Typing a new name (F2): letters go into it, Enter renames,
            // Esc leaves the old name.
            if let (Some(k), Event::Key(c)) = (unsafe { EDITING }, &e) {
                let c = *c;
                let buf = unsafe { &mut *core::ptr::addr_of_mut!(EDIT) };
                let len = unsafe { &mut *core::ptr::addr_of_mut!(EDIT_LEN) };
                match c {
                    b'\r' | b'\n' => {
                        unsafe { EDITING = None };
                        rename(shell, k, core::str::from_utf8(&buf[..*len]).unwrap_or(""));
                    }
                    0x1B => unsafe { EDITING = None },
                    0x7F | 0x08 => {
                        // One letter back, a whole UTF-8 letter.
                        while *len > 0 {
                            *len -= 1;
                            if buf[*len] & 0xC0 != 0x80 {
                                break;
                            }
                        }
                    }
                    b' ' | b'/' | b':' => {}
                    0x20.. if *len < buf.len() => {
                        buf[*len] = c;
                        *len += 1;
                    }
                    _ => {}
                }
                esc = 0;
                redraw = true;
                continue;
            }
            let step = |by: i64| -> usize {
                let to = sel as i64 + by;
                if to < 0 {
                    // Above the first row: scroll back a row.
                    unsafe { SKIP = SKIP.saturating_sub(COLS as usize) };
                    sel
                } else if to as usize >= shown {
                    // Past the last icon: a row further, if there is one.
                    if unsafe { MORE } {
                        unsafe { SKIP += COLS as usize };
                        sel.saturating_sub(COLS as usize).max(0)
                    } else {
                        shown.saturating_sub(1)
                    }
                } else {
                    to as usize
                }
            };
            match e {
                Event::Quit => {
                    close_window();
                    return None;
                }
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(b'O') if esc == 1 => esc = 3,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    let before = unsafe { SKIP };
                    let to = match k {
                        b'A' => step(-(COLS as i64)),
                        b'B' => step(COLS as i64),
                        b'C' => step(1),
                        b'D' => step(-1),
                        _ => sel,
                    };
                    if to == sel && unsafe { SKIP } == before && matches!(k, b'A'..=b'D') {
                        // Step 1473: at the edge, a click you feel.
                        crate::soundfont::haptic();
                    }
                    unsafe { SEL = to };
                    redraw = true;
                }
                Event::Key(k) if esc == 3 => {
                    // F3 and F4 (ESC O R, ESC O S), as Cabinet Pro.
                    esc = 0;
                    match k {
                        b'Q' if sel < shown => start_rename(sel),
                        b'R' => toggle("drawerhidden", false),
                        b'S' => toggle("drawernotes", true),
                        _ => {}
                    }
                    redraw = true;
                }
                Event::Key(b'\r' | b'\n') if sel < shown => open = Some(sel),
                Event::Key(b'p' | b'P') if sel < shown => paper = Some(sel),
                Event::Key(b'h' | b'H') => {
                    toggle("drawerhidden", false);
                    redraw = true;
                }
                Event::Key(b'n' | b'N') => {
                    toggle("drawernotes", true);
                    redraw = true;
                }
                Event::Key(b'l' | b'L') => {
                    let last =
                        unsafe { core::str::from_utf8(&(&*core::ptr::addr_of!(LAST))[..LAST_LEN]).unwrap_or("") };
                    let mut cmd = Txt::new();
                    cmd.push("copy folder ");
                    cmd.push(last);
                    crate::morphos::link(cmd.as_str());
                }
                Event::Key(b'q') => leave = true,
                Event::Click { x, y, buttons } if buttons & 2 != 0 => {
                    ctx.open((x, y), &entries, (W, H));
                    redraw = true;
                }
                Event::Click { x, y, .. } => {
                    if let Some(k) = cell_at(x, y).filter(|&k| k < shown) {
                        if k == sel {
                            open = Some(k);
                        } else {
                            unsafe { SEL = k };
                            redraw = true;
                        }
                    }
                }
                Event::Wheel(n) | Event::WheelLines(n) => {
                    unsafe {
                        if n > 0 {
                            SKIP = SKIP.saturating_sub(COLS as usize);
                        } else if MORE {
                            SKIP += COLS as usize;
                        }
                    }
                    redraw = true;
                }
                _ => esc = 0,
            }
        }
        if esc == 1 {
            // A lone Esc: the menu closes, or back to Neo DOS.
            esc = 0;
            if ctx.at.take().is_some() {
                redraw = true;
            } else {
                leave = true;
            }
        }
        if leave {
            println!(
                "{}",
                tr(
                    "Fioka ostaje otvorena (DRAWER CLOSE je zatvara).",
                    "The Drawer stays open (DRAWER CLOSE closes it)."
                )
            );
            return None;
        }
        if let Some(k) = open.or(paper) {
            let mut cmd = Txt::new();
            cmd.push(if paper.is_some() { "deskpic " } else { "open " });
            cmd.push(VOLUMES[unsafe { VOL }].0);
            cmd.push(":");
            let name = unsafe { &(&*core::ptr::addr_of!(NAMES))[k][..NLEN[k]] };
            cmd.push(core::str::from_utf8(name).unwrap_or(""));
            return Some(cmd);
        }
        if redraw {
            let last = unsafe { core::str::from_utf8(&(&*core::ptr::addr_of!(LAST))[..LAST_LEN]).unwrap_or("") };
            let mut again = Txt::new();
            again.push(last);
            unsafe { QUIET = true };
            draw(shell, again.as_str());
            unsafe { QUIET = false };
            if let Some(w) = win().as_ref() {
                ctx.draw(w, &entries, &colors);
                let _ = w.drawn();
            }
        }
        neo_rt::sleep(1);
    }
}

/// F2: the name of icon `k` (without its folder) ready to be changed.
fn start_rename(k: usize) {
    let name = unsafe { &(&*core::ptr::addr_of!(NAMES))[k][..NLEN[k]] };
    let base = name.rsplit(|&b| b == b'/').next().unwrap_or(name);
    let n = base.len().min(64);
    unsafe {
        (&mut *core::ptr::addr_of_mut!(EDIT))[..n].copy_from_slice(&base[..n]);
        EDIT_LEN = n;
        EDITING = Some(k);
    }
}

/// RENAME of icon `k` to `new` in the same folder, as Neo DOS's RENAME.
fn rename(shell: &Shell, k: usize, new: &str) {
    let name = unsafe { &(&*core::ptr::addr_of!(NAMES))[k][..NLEN[k]] };
    let name = core::str::from_utf8(name).unwrap_or("");
    let folder = name.rsplit_once('/').map_or("", |(f, _)| f);
    if new.is_empty() || name.ends_with(new) && name.len() - new.len() == folder.len() + (!folder.is_empty()) as usize {
        return;
    }
    if name.contains(' ') {
        println!(
            "{}",
            tr("Ime sa razmakom preimenuj u Neo DOS-u: RENAME \"...\"", "A name with a space: rename it in Neo DOS")
        );
        return;
    }
    let vol = VOLUMES[unsafe { VOL }].0;
    let mut arg = Txt::new();
    arg.push(vol);
    arg.push(":");
    arg.push(name);
    arg.push(" ");
    arg.push(vol);
    arg.push(":");
    if !folder.is_empty() {
        arg.push(folder);
        arg.push("/");
    }
    arg.push(new);
    println!("> RENAME {}", arg.as_str());
    shell.rename(arg.as_str());
    crate::usable::after_rename(shell, arg.as_str());
}

/// Turns a Drawer switch kept in ENVARC: the other way.
fn toggle(env: &str, default: bool) {
    let mut line = Txt::new();
    line.push("save ");
    line.push(env);
    line.push(if switch(env, default) { " off" } else { " on" });
    setenv(line.as_str());
}

/// The icon cell under a click, if any.
fn cell_at(x: i32, y: i32) -> Option<usize> {
    let (cx, cy) = ((x - 4).div_euclid(CELL_W), (y - 4).div_euclid(CELL_H));
    ((0..COLS).contains(&cx) && (0..ROWS).contains(&cy) && x >= 4 && y >= 4).then(|| (cy * COLS + cx) as usize)
}

/// Draws the Drawer for `arg` (`VOLUME:folder`); prints unless QUIET.
fn draw(shell: &Shell, arg: &str) {
    if arg.eq_ignore_ascii_case("close") || arg.eq_ignore_ascii_case("zatvori") {
        if let Some(w) = win().take() {
            let _ = w.close();
        }
        return;
    }
    let (first, rest) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let last = unsafe { core::str::from_utf8(&(&*core::ptr::addr_of!(LAST))[..LAST_LEN]).unwrap_or("") };
    let mut again = Txt::new();
    again.push(last);
    // DRAWER HIDDEN|NOTES ON|OFF (step 764) and DRAWER LINK (step 773).
    if is("hidden", "skriveni") || is("notes", "beleske") {
        let on = ["on", "da", "yes", "1"].iter().any(|w| rest.eq_ignore_ascii_case(w));
        let off = ["off", "ne", "no", "0"].iter().any(|w| rest.eq_ignore_ascii_case(w));
        let env = if is("hidden", "skriveni") { "drawerhidden" } else { "drawernotes" };
        if on || off {
            let mut line = Txt::new();
            line.push("save ");
            line.push(env);
            line.push(if on { " on" } else { " off" });
            setenv(line.as_str());
        } else {
            println!("DRAWER HIDDEN|NOTES ON|OFF");
            return;
        }
        if win().is_some() && !again.as_str().is_empty() {
            return draw(shell, again.as_str());
        }
        return;
    }
    if is("link", "veza") {
        if again.as_str().is_empty() {
            println!("{}", tr("Prvo otvori fioku: DRAWER <disk:>.", "Open a drawer first: DRAWER <volume:>."));
            return;
        }
        let mut cmd = Txt::new();
        cmd.push("copy folder ");
        cmd.push(again.as_str());
        crate::morphos::link(cmd.as_str());
        return;
    }
    let vol = if arg.is_empty() { "BOOT:" } else { arg };
    let Some((v, folder)) = shell.resolve(vol) else {
        println!("{}: {}", vol.trim_end_matches(':'), tr("nema tog diska", "no such volume"));
        return;
    };
    let dir = VOLUMES[v].1;
    {
        // Kept for HIDDEN, NOTES and LINK.
        let keep = unsafe { &mut *core::ptr::addr_of_mut!(LAST) };
        let n = vol.len().min(keep.len());
        keep[..n].copy_from_slice(&vol.as_bytes()[..n]);
        unsafe { LAST_LEN = n };
    }
    let show_hidden = switch("drawerhidden", false);
    let show_notes = switch("drawernotes", true);
    let lines = crate::iconsets::labels()[2].min(2) as usize;
    if show_notes {
        crate::notes::load();
    }
    let mut kept_back = 0;
    if win().is_none() {
        match Window::open(tr("Fioka", "Drawer").as_str(), W, H) {
            Ok(w) => *win() = Some(w),
            Err(_) => {
                println!("{}", tr("DRAWER treba radni sto.", "DRAWER needs the desk."));
                return;
            }
        }
    }
    let Some(w) = win().as_ref() else { return };
    let c = &w.canvas;
    c.rect(0, 0, W, H, PAGE);
    let mut name = [0u8; 200];
    let (mut index, mut shown, mut more) = (0, 0, 0);
    let mut counts = [0u32; 12];
    // Files passed over by scrolling (round 72).
    let mut skip = unsafe { SKIP };
    unsafe { VOL = v };
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let Ok(file) = core::str::from_utf8(&name[..n.min(name.len())]) else { continue };
        if !folder.is_empty() && !file.starts_with(folder) {
            continue;
        }
        if !show_hidden && hidden(file) {
            kept_back += 1;
            continue;
        }
        if skip > 0 {
            skip -= 1;
            continue;
        }
        if shown == COLS * ROWS {
            more += 1;
            continue;
        }
        let (cx, cy) = (4 + (shown % COLS) * CELL_W, 4 + (shown / COLS) * CELL_H);
        {
            // Kept, so a click or Enter can open it.
            let names = unsafe { &mut *core::ptr::addr_of_mut!(NAMES) };
            let k = shown as usize;
            let m = file.len().min(200);
            names[k][..m].copy_from_slice(&file.as_bytes()[..m]);
            unsafe { NLEN[k] = m };
        }
        if shown as usize == unsafe { SEL } {
            // The chosen icon (round 72).
            c.rect(cx + 2, cy, CELL_W - 4, CELL_H - 2, 0xC8DCF0);
            c.frame(cx + 2, cy, CELL_W - 4, CELL_H - 2, 0x2F6FB0);
        }
        let kind = icon(c, (cx + (CELL_W - 48) / 2, cy + 2), dir, file);
        counts[kind as usize] += 1;
        // The name under it: the part after the last /, in two lines, or
        // one above a note, cut in the middle (step 1685).
        let short = file.rsplit('/').next().unwrap_or(file);
        let noted = show_notes.then(|| crate::notes::note(v, file)).flatten();
        let most = if noted.is_some() { 1 } else { lines };
        let top = if most == 1 { 56 } else { 51 };
        neo_gfx::names::lay(short, CELL_W - 4, most, &neo_gfx::label_width, &mut |k, t| {
            c.label(cx + (CELL_W - neo_gfx::label_width(t)) / 2, cy + top + k as i32 * 13, t, INK);
        });
        // The Note column (step 764): a yellow corner on the icon and the
        // note's first ten letters under the name.
        if let Some(note) = noted {
            c.rect(cx + (CELL_W + 48) / 2 - 10, cy + 2, 10, 10, 0xF2D24A);
            c.frame(cx + (CELL_W + 48) / 2 - 10, cy + 2, 10, 10, 0x806A10);
            let cut = note.char_indices().nth(10).map_or(note.len(), |(k, _)| k);
            let nw = note[..cut].chars().count() as i32 * 8;
            c.text(cx + (CELL_W - nw) / 2, cy + 68, &note[..cut], 1, 0x6A5A10);
        }
        if hidden(file) {
            // A hidden file shown: its name greyed.
            c.rect(cx + 4, cy + 66, CELL_W - 8, 1, 0xA0A0A0);
        }
        shown += 1;
    }
    unsafe {
        SHOWN = shown as usize;
        MORE = more > 0;
        if SEL != usize::MAX && SEL >= SHOWN {
            SEL = SHOWN.saturating_sub(1);
        }
    }
    let mut status = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut status,
        format_args!("{} {}  {}", VOLUMES[v].0, folder, if more > 0 { "+" } else { "" }),
    );
    if more > 0 {
        let _ = core::fmt::Write::write_fmt(&mut status, format_args!("{} {}", more, tr("još (DIR)", "more (DIR)")));
    }
    // Round 107: the whole name of the chosen icon (ten letters fit under it).
    if let Some(k) = unsafe { (SEL < SHOWN).then_some(SEL) } {
        let name = unsafe { &(&*core::ptr::addr_of!(NAMES))[k][..NLEN[k]] };
        let name = core::str::from_utf8(name).unwrap_or("");
        let cut = name.char_indices().nth(48).map_or(name.len(), |x| x.0);
        status = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut status, format_args!("{}:{}", VOLUMES[v].0, &name[..cut]));
        if more > 0 {
            let _ = core::fmt::Write::write_fmt(&mut status, format_args!("  +{}", more));
        }
    }
    if kept_back > 0 {
        let _ = core::fmt::Write::write_fmt(
            &mut status,
            format_args!("  {} {}", kept_back, tr("skrivenih (HIDDEN ON)", "hidden (HIDDEN ON)")),
        );
    }
    if let Some(k) = unsafe { EDITING } {
        // F2: the new name in the status line, the icon framed.
        status = Txt::new();
        status.push(tr("Novo ime: ", "New name: ").as_str());
        status.push(unsafe { core::str::from_utf8(&(&*core::ptr::addr_of!(EDIT))[..EDIT_LEN]).unwrap_or("") });
        status.push("_   ");
        status.push(tr("Enter preimenuje, Esc ostavlja", "Enter renames, Esc keeps it").as_str());
        let (cx, cy) = (4 + (k as i32 % COLS) * CELL_W, 4 + (k as i32 / COLS) * CELL_H);
        c.frame(cx + 1, cy + 52, CELL_W - 2, 14, 0x2F6FB0);
    }
    c.rect(0, H - 20, W, 20, 0xD0D0D0);
    c.text(6, H - 16, status.as_str(), 1, INK);
    let _ = w.drawn();
    if unsafe { QUIET } {
        return;
    }
    println!(
        "DRAWER {}:{} {} {} {}",
        VOLUMES[v].0,
        folder,
        shown,
        tr("ikona", "icons"),
        if more > 0 { tr("(ima još)", "(more not shown)") } else { tr("", "") }
    );
    if kept_back > 0 {
        println!(
            "  {} {}",
            kept_back,
            tr("skrivenih fajlova (DRAWER HIDDEN ON ih pokazuje)", "hidden files (DRAWER HIDDEN ON shows them)")
        );
    }
    for (k, n) in counts.iter().enumerate().filter(|(_, n)| **n > 0) {
        let kind = KINDS[k];
        let (sr, en) = kind.name();
        println!("  {:>3} {}", n, tr(sr, en));
    }
}

const KINDS: [Kind; 12] = [
    Kind::PictureQoi,
    Kind::Picture,
    Kind::Text,
    Kind::Program,
    Kind::Script,
    Kind::Pdf,
    Kind::Archive,
    Kind::DiskImage,
    Kind::Sound,
    Kind::Font,
    Kind::Sums,
    Kind::Unknown,
];
