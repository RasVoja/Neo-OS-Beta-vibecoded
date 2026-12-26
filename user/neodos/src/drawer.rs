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
        let key = thumb::key(name, size, time);
        let mut have = cache().is_some_and(|mut ch| ch.get(key, t));
        if !have {
            let pic = unsafe { &mut *core::ptr::addr_of_mut!(PIC) };
            if let Ok(f) = neo_rt::open(dir, name) {
                let mut got = 0;
                while got < size as usize {
                    match neo_rt::read(f, &mut pic[got..], got as u64) {
                        Ok(0) | Err(_) => break,
                        Ok(k) => got += k,
                    }
                }
                let _ = neo_rt::close(f);
                let made = if jpeg {
                    crate::jpeg::thumb_from(&pic[..got], t).is_ok()
                } else {
                    thumb::from_qoi(&pic[..got], t).is_ok()
                };
                if made {
                    if let Some(mut ch) = cache() {
                        ch.put(key, t);
                    }
                    have = true;
                }
            }
        }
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
    let px = unsafe { &mut *core::ptr::addr_of_mut!(ICON) };
    icons::render(&icons::SET[kind.icon()], 48, &icons::PALETTE, px);
    icons::draw(c, x, y, 48, px, None);
    if kind.icon() == 2 {
        // The kind's colour on the document's corner.
        c.rect(x + 12, y + 38, 24, 4, kind.tint());
    }
    kind
}

/// DRAWER <volume:> (FIOKA): the volume's files as icons in a window;
/// DRAWER CLOSE closes it. Prints what it showed.
pub fn drawer(shell: &Shell, arg: &str) {
    let arg = arg.trim();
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
            return drawer(shell, again.as_str());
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
    if show_notes {
        crate::notes::load();
    }
    let mut kept_back = 0;
    if win().is_none() {
        match Window::open("Drawer", W, H) {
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
    let mut name = [0u8; 100];
    let (mut index, mut shown, mut more) = (0, 0, 0);
    let mut counts = [0u32; 12];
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
        if shown == COLS * ROWS {
            more += 1;
            continue;
        }
        let (cx, cy) = (4 + (shown % COLS) * CELL_W, 4 + (shown / COLS) * CELL_H);
        let kind = icon(c, (cx + (CELL_W - 48) / 2, cy + 2), dir, file);
        counts[kind as usize] += 1;
        // The name under it: the part after the last /, ten letters.
        let short = file.rsplit('/').next().unwrap_or(file);
        let cut = short.char_indices().nth(10).map_or(short.len(), |(k, _)| k);
        let tw = short[..cut].chars().count() as i32 * 8;
        c.text(cx + (CELL_W - tw) / 2, cy + 56, &short[..cut], 1, INK);
        // The Note column (step 764): a yellow corner on the icon and the
        // note's first ten letters under the name.
        if let Some(note) = show_notes.then(|| crate::notes::note(v, file)).flatten() {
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
    let mut status = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut status,
        format_args!("{} {}  {}", VOLUMES[v].0, folder, if more > 0 { "+" } else { "" }),
    );
    if more > 0 {
        let _ = core::fmt::Write::write_fmt(&mut status, format_args!("{} {}", more, tr("još (DIR)", "more (DIR)")));
    }
    if kept_back > 0 {
        let _ = core::fmt::Write::write_fmt(
            &mut status,
            format_args!("  {} {}", kept_back, tr("skrivenih (HIDDEN ON)", "hidden (HIDDEN ON)")),
        );
    }
    c.rect(0, H - 20, W, 20, 0xD0D0D0);
    c.text(6, H - 16, status.as_str(), 1, INK);
    let _ = w.drawn();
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
