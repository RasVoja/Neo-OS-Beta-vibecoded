//! The Room (2.5D), step 798, first part; and BENCH 25D, step 1394,
//! stage 1 (the software renderer).
//!
//! - `ROOM [<folder>]` (SR `SOBA`), also `LOOK DESK ROOM`: a window with
//!   the folder as a room seen from above at an angle, on Neo's 2.5D
//!   library (796, `neo-25dgui`). Every file is an object on the floor:
//!   a notebook for text, a frame for a picture, a vinyl record for sound,
//!   a film reel for video, a box for a folder, a plain box for the rest.
//!   The look *Room from '85*: the Galaksija on a desk by the wall and a
//!   Pirot rug in the middle.
//! - Arrows (or a click) choose an object, Enter (or a click on the chosen
//!   one) opens it: a text in Quill's window, which is flat (the rule: the
//!   window you work in stays flat), a folder as a room of its own;
//!   Backspace goes up. F or Esc goes back to the flat desk.
//! - `BENCH 25D` draws the same Room again and again in memory with the
//!   software renderer and says the frames a second and the time of a
//!   frame; `BENCH 25D SAVE` keeps it in `ENVARC:bench25d`, so stage 2
//!   (Neo's subsystem) and stage 3 (Zen 2 and Battlemage at their most)
//!   can be compared with it.
//!
//! End user: a room of your files, one key back. Power user: the same
//! folder, the depth sort and the picks of the library, the frame time.
//!
//! Inspired by: SGI fsn (IRIX, 1992), Magic Cap (1994), BumpTop (2006),
//! Filmation (ZX Spectrum, 1984); warning taken from Microsoft Bob (1995):
//! a room for looking over things, never for editing them.

use crate::ctxrun::{row, Ctx, Row};
use crate::{tr, Shell};
use neo_25dgui::{diamond, Depth, Iso, Paint, Picks, Rect};
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
/// Tiles a side.
const SIDE: i32 = 8;
/// Units a tile.
const T: i32 = 16;
const MAX: usize = 32;

const MENU: [Row; 3] = [
    row("Otvori", "Open", ("Enter", "Enter"), b"\r"),
    row("Fascikla iznad", "The folder above", ("Backspace", "Backspace"), b"\x08").under(),
    row("Nazad na ravan sto", "Back to the flat desk", ("F", "F"), b"f"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Folder,
    Text,
    Picture,
    Sound,
    Video,
    Other,
}

fn kind_of(name: &str) -> Kind {
    if name.ends_with('/') {
        return Kind::Folder;
    }
    let ext = name.rsplit_once('.').map_or("", |x| x.1);
    let is = |list: &[&str]| list.iter().any(|e| ext.eq_ignore_ascii_case(e));
    if is(&["txt", "md", "html", "htm", "doc", "docx", "odt", "rtf", "eml", "csv"]) {
        Kind::Text
    } else if is(&["jpg", "jpeg", "png", "bmp", "gif", "webp", "ppm"]) {
        Kind::Picture
    } else if is(&["wav", "mp3", "ogg", "oga", "opus", "flac", "mod", "aiff", "8svx"]) {
        Kind::Sound
    } else if is(&["mp4", "mkv", "avi", "webm", "mov", "ass", "srt"]) {
        Kind::Video
    } else {
        Kind::Other
    }
}

/// The objects of one room: their names (short, as shown) and kinds.
pub struct Things {
    names: [[u8; 40]; MAX],
    lens: [u8; MAX],
    kinds: [Kind; MAX],
    pub n: usize,
}

impl Things {
    pub const fn new() -> Self {
        Things { names: [[0; 40]; MAX], lens: [0; MAX], kinds: [Kind::Other; MAX], n: 0 }
    }
    pub fn add(&mut self, name: &str) {
        if self.n == MAX || self.find(name) {
            return;
        }
        let b = name.as_bytes();
        let k = b.len().min(40);
        // Cut on a letter's start (Serbian letters are two bytes).
        let mut k2 = k;
        while k2 > 0 && k2 < b.len() && b[k2] & 0xC0 == 0x80 {
            k2 -= 1;
        }
        self.names[self.n][..k2].copy_from_slice(&b[..k2]);
        self.lens[self.n] = k2 as u8;
        self.kinds[self.n] = kind_of(name);
        self.n += 1;
    }
    fn find(&self, name: &str) -> bool {
        (0..self.n).any(|i| self.name(i) == name)
    }
    pub fn name(&self, i: usize) -> &str {
        core::str::from_utf8(&self.names[i][..self.lens[i] as usize]).unwrap_or("?")
    }
    pub fn kind(&self, i: usize) -> Kind {
        self.kinds[i]
    }
}

/// The floor places of objects, front rows last: two rows by the back
/// walls are the desk's and the wall's, the rug is in the middle.
pub fn place(i: usize) -> (i32, i32) {
    // Six places a row, from tile 1 to 6, rows 2 to 7.
    let col = (i % 6) as i32 + 1;
    let row = (i / 6) as i32 + 2;
    (col * T + T / 2, row.min(SIDE - 1) * T + T / 2)
}

const FLOOR_A: u32 = 0xC9A27A;
const FLOOR_B: u32 = 0xBD9670;
const WALL_L: u32 = 0xE8DCC0;
const WALL_R: u32 = 0xD8CBAE;
const RUG: u32 = 0xA8302A;
const RUG_DARK: u32 = 0x1E1A1A;
const RUG_LIGHT: u32 = 0xEDE3CF;
const ACCENT: u32 = 0x2F6FD0;

/// A wall standing on the floor line from `(x0, y0)` to `(x1, y1)`, `h`
/// units high, drawn column by column on the screen.
fn wall(p: &mut dyn Paint, iso: &Iso, a: (i32, i32), b: (i32, i32), h: i32, c: u32) {
    let (sx0, sy0) = iso.at(a.0, a.1);
    let (sx1, sy1) = iso.at(b.0, b.1);
    let up = h * iso.zs / iso.t;
    let (l, r) = if sx0 <= sx1 { ((sx0, sy0), (sx1, sy1)) } else { ((sx1, sy1), (sx0, sy0)) };
    let span = (r.0 - l.0).max(1);
    for x in l.0..=r.0 {
        let y = l.1 + (r.1 - l.1) * (x - l.0) / span;
        p.rect(x, y - up, 1, up, c);
    }
}

/// The whole room: walls, floor, rug, the desk with the Galaksija and the
/// objects in depth order, the chosen one lit. Fills `picks`.
pub fn scene(p: &mut dyn Paint, iso: &Iso, things: &Things, chosen: usize, picks: &mut Picks<MAX>) -> usize {
    back(p, iso);
    objects(p, iso, things, chosen, picks)
}

/// What does not move: walls, floor, rug, the desk with the Galaksija.
fn back(p: &mut dyn Paint, iso: &Iso) {
    let s = SIDE * T;
    p.rect(0, 0, W, H, 0x3A4A52);
    // The two back walls, a window in the left one.
    wall(p, iso, (0, 0), (0, s), 3 * T, WALL_L);
    wall(p, iso, (0, 0), (s, 0), 3 * T, WALL_R);
    let (wx, wy) = iso.at3(0, 3 * T, 2 * T);
    p.rect(wx - 22, wy - 4, 26, 22, 0x9CC8E8);
    p.rect(wx - 22, wy + 6, 26, 2, 0xFFFFFF);
    // Floor: boards in two tones.
    for r in 0..SIDE {
        for c in 0..SIDE {
            iso.tile(p, c, r, if (c + r) % 2 == 0 { FLOOR_A } else { FLOOR_B });
        }
    }
    // The Pirot rug: red field, a black frame, diamonds in black and white.
    for r in 3..7 {
        for c in 2..7 {
            let edge = r == 3 || r == 6 || c == 2 || c == 6;
            iso.tile(p, c, r, if edge { RUG_DARK } else { RUG });
            let (cx, cy) = iso.at(c * T + T / 2, r * T + T / 2);
            if edge {
                diamond(p, cx, cy, iso.hw / 3, iso.hh / 3, RUG);
            } else {
                diamond(p, cx, cy, iso.hw / 2, iso.hh / 2, RUG_LIGHT);
                diamond(p, cx, cy, iso.hw / 4, iso.hh / 4, RUG_DARK);
            }
        }
    }
    // The desk by the back wall, the Galaksija and its small monitor on it.
    iso.block(p, 2 * T, T / 2 + 2, 3 * T, T * 3 / 4, 0x8A5A34);
    iso.block(p, 2 * T - 4, T / 2, T, T / 4, 0xE6DFC8);
    let (gx, gy) = iso.at3(2 * T - 4, T / 2, T * 3 / 4 + T / 4);
    p.rect(gx - 9, gy - 3, 18, 2, 0x303030);
    iso.block(p, 3 * T, T / 3, T * 3 / 4, T * 3 / 4, 0x4A4A4A);
    let (mx, my) = iso.at3(3 * T, T / 3, T * 3 / 4 + T * 3 / 4);
    p.rect(mx - 6, my + 4, 12, 9, 0x2F9F4F);
}

/// The objects, far first, the chosen one on a blue tile.
fn objects(p: &mut dyn Paint, iso: &Iso, things: &Things, chosen: usize, picks: &mut Picks<MAX>) -> usize {
    let mut order: Depth<usize, MAX> = Depth::new(0);
    for i in 0..things.n {
        let (x, y) = place(i);
        order.add(Iso::depth(x, y, 0), i);
    }
    order.sort();
    picks.clear();
    let mut drawn = 0;
    for i in order.items() {
        let (x, y) = place(i);
        let (cx, cy) = iso.at(x, y);
        if i == chosen {
            diamond(p, cx, cy, iso.hw - 2, iso.hh - 1, ACCENT);
        }
        let top = object(p, iso, x, y, things.kind(i));
        picks.add(Rect::new(cx - iso.hw / 2, top, iso.hw, cy - top + iso.hh / 2), i as u32);
        drawn += 1;
    }
    drawn
}

/// One object at `(x, y)`; returns the screen row of its top.
fn object(p: &mut dyn Paint, iso: &Iso, x: i32, y: i32, k: Kind) -> i32 {
    match k {
        Kind::Folder => {
            iso.block(p, x, y, T * 6 / 10, T / 2, 0xC08A48);
            let (cx, cy) = iso.at3(x, y, T / 2);
            p.rect(cx - 3, cy - 1, 6, 2, 0x6A4A28);
            cy - iso.hh
        }
        Kind::Text => {
            iso.block(p, x, y, T / 2, T / 8, 0x2F5FA8);
            iso.block(p, x, y, T / 2 - 2, T / 6, 0xF4F0E4);
            let (_, cy) = iso.at3(x, y, T / 6);
            cy - iso.hh / 2
        }
        Kind::Picture => {
            // A frame on a small easel: gold border, a sky and a hill.
            let (cx, cy) = iso.at(x, y);
            p.rect(cx - 1, cy - 4, 2, 6, 0x5A3A20);
            p.rect(cx - 9, cy - 22, 18, 16, 0xC8A040);
            p.rect(cx - 7, cy - 20, 14, 12, 0x9CC8E8);
            p.rect(cx - 7, cy - 13, 14, 5, 0x4E9A48);
            cy - 22
        }
        Kind::Sound => {
            iso.block(p, x, y, T / 2, T / 10, 0xE0D4B0);
            let (cx, cy) = iso.at3(x, y, T / 10 + 1);
            p.disc(cx, cy - 3, 7, 0x141414);
            p.disc(cx, cy - 3, 2, 0xC83030);
            cy - 10
        }
        Kind::Video => {
            let (cx, cy) = iso.at(x, y);
            p.disc(cx - 5, cy - 9, 6, 0x6A6A6A);
            p.disc(cx + 5, cy - 9, 6, 0x6A6A6A);
            p.disc(cx - 5, cy - 9, 2, 0x202020);
            p.disc(cx + 5, cy - 9, 2, 0x202020);
            p.rect(cx - 8, cy - 3, 16, 4, 0x303030);
            cy - 15
        }
        Kind::Other => {
            iso.block(p, x, y, T / 2, T / 3, 0x9A9A9A);
            let (_, cy) = iso.at3(x, y, T / 3);
            cy - iso.hh / 2
        }
    }
}

fn kind_word(k: Kind) -> neo_rt::lang::Txt {
    match k {
        Kind::Folder => tr("fascikla (kutija)", "folder (a box)"),
        Kind::Text => tr("tekst (sveska)", "text (a notebook)"),
        Kind::Picture => tr("slika (ram)", "picture (a frame)"),
        Kind::Sound => tr("zvuk (ploča)", "sound (a record)"),
        Kind::Video => tr("video (rolna filma)", "video (a film reel)"),
        Kind::Other => tr("fajl (kutija)", "file (a box)"),
    }
}

/// A painter for the window's canvas.
struct Pen<'a>(&'a Canvas);

impl Paint for Pen<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.0.rect(x, y, w, h, c);
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        self.0.disc(cx, cy, r, c);
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32) {
        self.0.line(x0, y0, x1, y1, thick, c);
    }
    fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32 {
        self.0.text(x, y, s, scale, c)
    }
}

/// The grid of the room in a `W` x `H` window.
pub const fn grid() -> Iso {
    Iso::new(T, 34, W / 2, 70)
}

/// Fills `things` from a place like `DH0:Documents/`: its files, and its
/// folders once each; false when there is no such place.
fn fill(shell: &Shell, place: &str, things: &mut Things) -> bool {
    things.n = 0;
    let Some((dir, prefix)) = shell.place_dir(place) else {
        return false;
    };
    let mut name = [0u8; 100];
    let mut index = 0;
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let full = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
        let Some(rest) = full.strip_prefix(prefix) else { continue };
        if rest.is_empty() {
            continue;
        }
        match rest.find('/') {
            Some(k) => things.add(&rest[..=k]),
            None => things.add(rest),
        }
    }
    true
}

static mut THINGS: Things = Things::new();

/// `ROOM [<folder>]` (SR `SOBA`), `LOOK DESK ROOM`.
pub fn room(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    if arg.eq_ignore_ascii_case("help") || arg == "?" {
        println!(
            "{}",
            tr(
                "SOBA [<fascikla>]: fajlovi kao predmeti u sobi 2.5D. Strelice biraju, Enter otvara, Backspace gore, F ili Esc nazad na ravan sto. SOBA CRTAJ: kako crta.",
                "ROOM [<folder>]: files as objects in a 2.5D room. Arrows choose, Enter opens, Backspace goes up, F or Esc back to the flat desk. ROOM DRAW: how it draws."
            )
        );
        return;
    }
    if crate::first_word_is(arg, &["draw", "crtaj"]) {
        room_draw(arg.split_once(' ').map_or("", |x| x.1).trim());
        return;
    }
    let mut here = neo_rt::lang::Txt::new();
    here.push(if arg.is_empty() { "DH0:Documents/" } else { arg });
    if !here.as_str().ends_with('/') && !here.as_str().ends_with(':') {
        here.push("/");
    }
    // Safe: Neo DOS runs one command at a time; only the Room uses it.
    let things = unsafe { &mut *core::ptr::addr_of_mut!(THINGS) };
    if !fill(shell, here.as_str(), things) {
        println!("{} {}", tr("Nema tog mesta:", "No such place:"), here.as_str());
        return;
    }
    if things.n == 0 && arg.is_empty() {
        // Nothing in Documents yet: the whole disk.
        here = neo_rt::lang::Txt::new();
        here.push("DH0:");
        fill(shell, "DH0:", things);
    }
    println!(
        "{} {} ({} {}).",
        tr("Soba 2.5D:", "The Room (2.5D):"),
        here.as_str(),
        things.n,
        tr("predmeta", "objects").as_str()
    );
    let iso = grid();
    let mut picks: Picks<MAX> = Picks::default();
    let mut chosen = 0usize;
    let mut esc = 0u8;
    loop {
        crate::drawer::close_window();
        let Ok(win) = Window::open(tr("Soba", "Room").as_str(), W, H) else {
            println!("{}", tr("SOBA treba radni sto.", "ROOM needs the desk."));
            return;
        };
        let (mode, _) = draw_mode();
        let simd = mode == Draw::Simd;
        if mode != Draw::Soft {
            prepare(&iso, simd);
        }
        // `was`: the choice on the window now, to copy only what changed.
        let draw =
            |chosen: usize, was: Option<usize>, picks: &mut Picks<MAX>, things: &Things, here: &str, ctx: &Ctx| {
                if mode == Draw::Soft {
                    let mut pen = Pen(&win.canvas);
                    scene(&mut pen, &iso, things, chosen, picks);
                } else {
                    compose(&iso, things, chosen, picks, simd);
                    // Safe: FRAME is W x H pixels and nothing else writes it now.
                    let frame = unsafe { &*core::ptr::addr_of!(FRAME) };
                    let (x, y, w, h) = match was {
                        Some(old) if old != chosen => {
                            let (ax, ay, aw, ah) = spot(&iso, old);
                            let (bx, by, bw, bh) = spot(&iso, chosen);
                            let (x0, y0) = (ax.min(bx).max(0), ay.min(by).max(0));
                            let (x1, y1) = ((ax + aw).max(bx + bw).min(W), (ay + ah).max(by + bh).min(H));
                            (x0, y0, x1 - x0, y1 - y0)
                        }
                        _ => (0, 0, W, H),
                    };
                    if w > 0 && h > 0 {
                        // SAFETY: (x, y, w, h) lies inside FRAME, rows W apart.
                        unsafe { win.canvas.blit(x, y, frame.as_ptr().add((y * W + x) as usize), w, h, W) };
                    }
                }
                status(&win.canvas, things, chosen, here);
                ctx.paint(
                    &win,
                    &Colors { page: 0xFBFAF6, ink: 0x1E1E1E, muted: 0x7A7A7A, accent: 0x2F6FD0, line: 0xD8D5CC },
                );
                let _ = win.drawn();
            };
        let mut ctx = Ctx::with_help("room", (W, H));
        draw(chosen, None, &mut picks, things, here.as_str(), &ctx);
        let mut shown = chosen;
        // What to do once the window is closed.
        let mut then: Option<usize> = None;
        let mut up = false;
        'run: loop {
            let mut redraw = false;
            // The menu lies over the picture: opening, moving in it and
            // closing it draw the whole window.
            let mut whole = false;
            while let Some(e) = ctx.next(&win) {
                let took = ctx.table(&e, (W, H), |x, y| {
                    if let Some(i) = picks.at(x, y) {
                        chosen = i as usize;
                    }
                    let top = here.as_str().trim_end_matches('/').ends_with(':');
                    (&MENU, !(u32::from(things.n == 0) | u32::from(top) << 1))
                });
                if took {
                    whole = true;
                    continue;
                }
                match e {
                    // The help page went away.
                    Event::Release { .. } | Event::Look => whole = true,
                    Event::Quit => break 'run,
                    Event::Click { x, y, .. } => {
                        if let Some(i) = picks.at(x, y) {
                            let i = i as usize;
                            if i == chosen {
                                then = Some(i);
                                break 'run;
                            }
                            chosen = i;
                            redraw = true;
                        }
                    }
                    Event::Key(b) => {
                        let n = things.n.max(1);
                        match (esc, b) {
                            (1, b'[') => {
                                esc = 2;
                                continue;
                            }
                            (2, b'C') => chosen = (chosen + 1) % n,
                            (2, b'D') => chosen = (chosen + n - 1) % n,
                            (2, b'B') => chosen = (chosen + 6).min(n - 1),
                            (2, b'A') => chosen = chosen.saturating_sub(6),
                            (2, _) => {}
                            (_, 0x1B) => {
                                esc = 1;
                                continue;
                            }
                            (1, _) => break 'run,
                            (_, b'\r' | b'\n') if things.n > 0 => {
                                then = Some(chosen);
                                break 'run;
                            }
                            (_, 0x08 | 0x7F) => {
                                up = true;
                                break 'run;
                            }
                            (_, b'f' | b'F') => break 'run,
                            _ => {}
                        }
                        esc = 0;
                        redraw = true;
                    }
                    _ => {}
                }
            }
            whole |= ctx.settle();
            if esc == 1 {
                break;
            }
            if redraw || whole {
                draw(chosen, if whole { None } else { Some(shown) }, &mut picks, things, here.as_str(), &ctx);
                shown = chosen;
            }
            neo_rt::sleep(1);
        }
        let _ = win.close();
        esc = 0;
        if up {
            // Backspace: the folder above, while there is one.
            let s = here.as_str().trim_end_matches('/');
            match s.rfind(['/', ':']) {
                Some(k) if k + 1 < s.len() => {
                    let mut t = neo_rt::lang::Txt::new();
                    t.push(&s[..=k]);
                    here = t;
                    fill(shell, here.as_str(), things);
                    chosen = 0;
                    continue;
                }
                _ => continue,
            }
        }
        let Some(i) = then else { break };
        let mut path = neo_rt::lang::Txt::new();
        path.push(here.as_str());
        path.push(things.name(i));
        match things.kind(i) {
            Kind::Folder => {
                here = path;
                fill(shell, here.as_str(), things);
                chosen = 0;
            }
            Kind::Text => {
                // The window you work in stays flat: Quill, then the Room again.
                crate::quillwin::open(shell, path.as_str(), None);
            }
            _ => {
                println!(
                    "{} {} ({}): OPEN {}",
                    tr("Soba:", "Room:"),
                    things.name(i),
                    kind_word(things.kind(i)).as_str(),
                    path.as_str()
                );
            }
        }
    }
    println!("{}", tr("Nazad na ravan sto.", "Back to the flat desk."));
}

/// `ROOM DRAW [SOFT|FAST|SIMD|AUTO]` (SR `SOBA CRTAJ`, step 1256 first
/// part): how the Room draws, kept in `ENVARC:roomdraw`.
fn room_draw(arg: &str) {
    let pick = ["SOFT", "FAST", "SIMD", "AUTO"].iter().find(|w| arg.eq_ignore_ascii_case(w));
    if let Some(w) = pick {
        let mut line = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("save roomdraw {}", w));
        crate::setenv(line.as_str());
    } else if !arg.is_empty() {
        println!("{}", tr("SOBA CRTAJ [SOFT|FAST|SIMD|AUTO]", "ROOM DRAW [SOFT|FAST|SIMD|AUTO]"));
        return;
    }
    let (mode, auto) = draw_mode();
    println!(
        "{} {}{}",
        tr("Soba crta:", "The Room draws:"),
        mode.word(),
        if auto { tr(" (AUTO)", " (AUTO)") } else { tr("", "") }.as_str()
    );
    let rows: [(&str, Pair); 5] = [
        ("SOFT", ("sve ispočetka, svaki put", "everything again, every time")),
        ("FAST", ("mirna soba jednom, predmeti kao sprajtovi", "the still room once, objects as sprites")),
        ("SIMD", ("isto, kopija sa SSE2 (korak 1255)", "the same, the copy with SSE2 (step 1255)")),
        (
            "GLES",
            (
                "OpenGL ES 3 kroz Mesa: još ne, dolazi sa drajverom za Arc (1259)",
                "OpenGL ES 3 through Mesa: not yet, comes with the Arc driver (1259)",
            ),
        ),
        ("VULKAN", ("Vulkan kroz Zink: još ne, posle GLES", "Vulkan through Zink: not yet, after GLES")),
    ];
    for (name, p) in rows.iter() {
        println!("  {:<7} {}", name, tr(p.0, p.1).as_str());
    }
    println!("{} {}", tr("SIMD na ovom procesoru:", "SIMD on this processor:"), neo_25dgui::simd().name());
    crate::tune::bench_paths();
}

fn status(c: &Canvas, things: &Things, chosen: usize, here: &str) {
    let y = H - 22;
    c.rect(0, y, W, 22, 0xE4E2DC);
    let mut s = neo_rt::lang::Txt::new();
    if things.n > 0 {
        let _ = core::fmt::Write::write_fmt(
            &mut s,
            format_args!("{}{}  ·  {}", here, things.name(chosen), kind_word(things.kind(chosen)).as_str()),
        );
    } else {
        s.push(here);
        s.push(tr("  ·  prazno", "  ·  empty").as_str());
    }
    c.text(8, y + 3, s.as_str(), 1, 0x303030);
    let keys = tr("Enter otvara · F ravno", "Enter opens · F flat");
    c.text(W - 40 - keys.as_str().chars().count() as i32 * 8, y + 3, keys.as_str(), 1, 0x707070);
}

// ---------------------------------------------------------------------
// BENCH 25D (step 1394, stage 1).

/// A painter into memory: the software renderer measured alone.
struct Mem<'a> {
    px: &'a mut [u32],
    w: i32,
    h: i32,
    /// Copy sprites with SSE2 (step 1255) or a pixel at a time.
    simd: bool,
}

impl Paint for Mem<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + w).min(self.w), (y + h).min(self.h));
        for yy in y0..y1 {
            let row = (yy * self.w) as usize;
            self.px[row + x0 as usize..row + x1.max(x0) as usize].fill(c);
        }
    }
    fn blit(&mut self, x: i32, y: i32, w: i32, h: i32, src: &[u32]) {
        let (x0, x1) = (x.max(0), (x + w).min(self.w));
        if x1 <= x0 {
            return;
        }
        for r in y.max(0)..(y + h).min(self.h) {
            let s = ((r - y) * w + (x0 - x)) as usize;
            let d = (r * self.w + x0) as usize;
            let len = (x1 - x0) as usize;
            if self.simd {
                neo_25dgui::blit_keyed(&mut self.px[d..d + len], &src[s..s + len]);
            } else {
                neo_25dgui::blit_keyed_plain(&mut self.px[d..d + len], &src[s..s + len]);
            }
        }
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        for dy in -r..=r {
            let mut dx = 0;
            while (dx + 1) * (dx + 1) + dy * dy <= r * r {
                dx += 1;
            }
            self.rect(cx - dx, cy + dy, 2 * dx + 1, 1, c);
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u32) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for k in 0..=steps {
            self.rect(x0 + (x1 - x0) * k / steps, y0 + (y1 - y0) * k / steps, thick, thick, c);
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32 {
        // Letters as small blocks: the cost of text, not its look.
        let mut x = x;
        for _ in s.chars() {
            self.rect(x + 1, y + 4, 6 * scale, 8 * scale, c);
            x += 8 * scale;
        }
        x
    }
}

static mut FRAME: [u32; (W * H) as usize] = [0; (W * H) as usize];

/// Draws the Room of 24 objects for a quarter of a second; gives frames and
/// microseconds.
pub fn bench_frames() -> (u64, u64) {
    let things = bench_things();
    let iso = grid();
    let mut picks: Picks<MAX> = Picks::default();
    // Safe: one command at a time; only BENCH 25D uses the frame.
    let px = unsafe { &mut *core::ptr::addr_of_mut!(FRAME) };
    let mut frame = 0u64;
    let (frames, micros) = crate::bench_time_pub(|| {
        let mut m = Mem { px: &mut px[..], w: W, h: H, simd: false };
        scene(&mut m, &iso, &things, (frame % 24) as usize, &mut picks);
        frame += 1;
        1
    });
    (frames, micros)
}

const SW: i32 = 48;
const SH: i32 = 44;
/// Rows of a sprite under the object's floor point.
const BELOW: i32 = 12;
static mut BACK: [u32; (W * H) as usize] = [0; (W * H) as usize];
static mut SPRITES: [[u32; (SW * SH) as usize]; 6] = [[0; (SW * SH) as usize]; 6];
/// The top row of each sprite's object, from the sprite's floor point.
static mut TOPS: [i32; 6] = [0; 6];

const KINDS: [Kind; 6] = [Kind::Text, Kind::Picture, Kind::Sound, Kind::Video, Kind::Folder, Kind::Other];

fn kind_index(k: Kind) -> usize {
    KINDS.iter().position(|x| *x == k).unwrap_or(5)
}

/// How the Room draws (`ROOM DRAW`, step 1256 first part): every object
/// drawn in full each time, or the fast way (step 1255).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Draw {
    /// Everything drawn again, straight into the window.
    Soft,
    /// The still room once, objects as sprites, a pixel-at-a-time copy.
    Fast,
    /// The same with the SIMD copy.
    Simd,
}

impl Draw {
    fn word(self) -> &'static str {
        match self {
            Draw::Soft => "SOFT",
            Draw::Fast => "FAST",
            Draw::Simd => "SIMD",
        }
    }
}

/// The chosen way from `ENVARC:roomdraw`; `AUTO` (or nothing) is SIMD when
/// the processor has it, else FAST.
pub fn draw_mode() -> (Draw, bool) {
    let saved = crate::var_text("roomdraw").unwrap_or("AUTO").trim();
    let auto = neo_25dgui::simd() == neo_25dgui::Simd::None;
    let mode = if saved.eq_ignore_ascii_case("soft") {
        return (Draw::Soft, false);
    } else if saved.eq_ignore_ascii_case("fast") {
        return (Draw::Fast, false);
    } else if saved.eq_ignore_ascii_case("simd") {
        return (Draw::Simd, false);
    } else if auto {
        Draw::Fast
    } else {
        Draw::Simd
    };
    (mode, true)
}

/// Draws the still room and one sprite for each kind of object.
fn prepare(iso: &Iso, simd: bool) {
    // Safe: one command at a time; only the Room and BENCH 25D use these.
    let (back_px, sprites, tops) = unsafe {
        (
            &mut *core::ptr::addr_of_mut!(BACK),
            &mut *core::ptr::addr_of_mut!(SPRITES),
            &mut *core::ptr::addr_of_mut!(TOPS),
        )
    };
    back(&mut Mem { px: &mut back_px[..], w: W, h: H, simd }, iso);
    let small = Iso { ox: SW / 2, oy: SH - BELOW, ..*iso };
    for (k, kind) in KINDS.iter().enumerate() {
        sprites[k].fill(neo_25dgui::CLEAR);
        let top = object(&mut Mem { px: &mut sprites[k][..], w: SW, h: SH, simd }, &small, 0, 0, *kind);
        tops[k] = top - (SH - BELOW);
    }
}

/// The Room the fast way into `FRAME` (step 1255): the still part copied,
/// the objects copied from their sprites in depth order, the chosen one on
/// its blue tile. Fills `picks` like `scene`. `prepare` comes first.
fn compose(iso: &Iso, things: &Things, chosen: usize, picks: &mut Picks<MAX>, simd: bool) {
    // Safe: one command at a time; only the Room and BENCH 25D use these.
    let (back_px, sprites, tops, px) = unsafe {
        (
            &*core::ptr::addr_of!(BACK),
            &*core::ptr::addr_of!(SPRITES),
            &*core::ptr::addr_of!(TOPS),
            &mut *core::ptr::addr_of_mut!(FRAME),
        )
    };
    px.copy_from_slice(&back_px[..]);
    let mut m = Mem { px: &mut px[..], w: W, h: H, simd };
    let mut order: Depth<usize, MAX> = Depth::new(0);
    for i in 0..things.n {
        let (x, y) = place(i);
        order.add(Iso::depth(x, y, 0), i);
    }
    order.sort();
    picks.clear();
    for i in order.items() {
        let (x, y) = place(i);
        let (cx, cy) = iso.at(x, y);
        if i == chosen {
            diamond(&mut m, cx, cy, iso.hw - 2, iso.hh - 1, ACCENT);
        }
        let k = kind_index(things.kind(i));
        m.blit(cx - SW / 2, cy - (SH - BELOW), SW, SH, &sprites[k]);
        let top = cy + tops[k];
        picks.add(Rect::new(cx - iso.hw / 2, top, iso.hw, cy - top + iso.hh / 2), i as u32);
    }
}

/// The screen box of object `i` with its blue tile: what changes when the
/// choice moves (the dirty rectangle, step 1255).
fn spot(iso: &Iso, i: usize) -> (i32, i32, i32, i32) {
    let (x, y) = place(i);
    let (cx, cy) = iso.at(x, y);
    let half = iso.hw.max(SW / 2);
    (cx - half, cy - (SH - BELOW), 2 * half, SH - BELOW + iso.hh + 1)
}

fn bench_things() -> Things {
    let mut things = Things::new();
    let names = ["a.md", "b.jpg", "c.wav", "d.mkv", "e/", "f.bin"];
    for k in 0..24 {
        let mut t = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}{}", k, names[k % 6]));
        things.add(t.as_str());
    }
    things
}

/// The same Room the fast way (step 1255): the still part drawn once and
/// copied, each kind of object drawn once into a sprite and then only
/// copied (impostors), the copies with SSE2 when `simd`.
pub fn bench_fast(simd: bool) -> (u64, u64) {
    let iso = grid();
    let things = bench_things();
    prepare(&iso, simd);
    let mut picks: Picks<MAX> = Picks::default();
    let mut frame = 0usize;
    crate::bench_time_pub(|| {
        compose(&iso, &things, frame % 24, &mut picks, simd);
        frame += 1;
        1
    })
}

static mut SLOW: [u32; (W * H) as usize] = [0; (W * H) as usize];

/// Draws the Room both ways and compares them pixel by pixel: the fast
/// way must give the same picture as drawing everything (step 1255).
pub fn fast_matches() -> bool {
    let iso = grid();
    let things = bench_things();
    let mut picks: Picks<MAX> = Picks::default();
    // Safe: one command at a time; only BENCH 25D uses these.
    let (slow, fast) = unsafe { (&mut *core::ptr::addr_of_mut!(SLOW), &*core::ptr::addr_of!(FRAME)) };
    for chosen in [0usize, 7, 23] {
        scene(&mut Mem { px: &mut slow[..], w: W, h: H, simd: false }, &iso, &things, chosen, &mut picks);
        for simd in [false, true] {
            prepare(&iso, simd);
            compose(&iso, &things, chosen, &mut picks, simd);
            if slow[..] != fast[..] {
                return false;
            }
        }
    }
    true
}

/// Puts a value in xmm5, lets other tasks run, and reads it back: Fortress
/// must keep each program's SSE registers (step 1255).
#[cfg(target_arch = "x86_64")]
fn sse_kept() -> bool {
    let want: u32 = 0x5EE2_1255;
    // SAFETY: SSE2 is on (CR4.OSFXSR, step 1255); this program is built
    // without SSE, so nothing else uses xmm5 between the two blocks.
    unsafe { core::arch::asm!("movd xmm5, {:e}", in(reg) want, options(nostack, nomem)) };
    for _ in 0..3 {
        neo_rt::sleep(1);
    }
    let got: u32;
    unsafe { core::arch::asm!("movd {:e}, xmm5", out(reg) got, options(nostack, nomem)) };
    got == want
}

/// Step 502: puts 32 bytes in ymm5, lets other tasks run, and reads them
/// back; the upper half only survives if Fortress keeps AVX registers
/// (XSAVE). `None` when the processor or the system has no AVX.
#[cfg(target_arch = "x86_64")]
fn avx_kept() -> Option<bool> {
    // CPUID 1: AVX (ECX bit 28) and OSXSAVE (bit 27); then XCR0 must hold
    // SSE and AVX (bits 1 and 2).
    let ecx = core::arch::x86_64::__cpuid(1).ecx;
    if ecx & (3 << 27) != 3 << 27 {
        return None;
    }
    let (lo, _hi): (u32, u32);
    // SAFETY: XGETBV is allowed in user mode once OSXSAVE is on (checked).
    unsafe { core::arch::asm!("xgetbv", in("ecx") 0u32, out("eax") lo, out("edx") _hi, options(nostack, nomem)) };
    if lo & 6 != 6 {
        return None;
    }
    let want: [u8; 32] = core::array::from_fn(|k| (k as u8).wrapping_mul(37) ^ 0x50);
    let mut got = [0u8; 32];
    // SAFETY: AVX is on (checked above); this program is built without
    // AVX, so nothing else uses ymm5 between the two blocks.
    unsafe { core::arch::asm!("vmovdqu ymm5, [{}]", in(reg) want.as_ptr(), options(nostack, readonly)) };
    for _ in 0..3 {
        neo_rt::sleep(1);
    }
    unsafe { core::arch::asm!("vmovdqu [{}], ymm5", in(reg) got.as_mut_ptr(), options(nostack)) };
    Some(got == want)
}

/// `BENCH 25D [SAVE]`.
pub fn bench(arg: &str) {
    let (frames, micros) = bench_frames();
    let fps10 = frames * 10_000_000 / micros.max(1);
    let us = micros / frames.max(1);
    println!(
        "{} {}x{}, 24 {}: {}.{} {} ({}.{} ms {})",
        tr("BENCH 25D, faza 1 (softver): Soba", "BENCH 25D, stage 1 (software): the Room"),
        W,
        H,
        tr("predmeta", "objects").as_str(),
        fps10 / 10,
        fps10 % 10,
        tr("slika u sekundi", "frames a second").as_str(),
        us / 1000,
        us % 1000 / 100,
        tr("po slici", "a frame").as_str()
    );
    let simd = neo_25dgui::simd();
    for (label, on) in [
        (tr("  brzo, sprajtovi i kopija piksel po piksel:", "  fast, sprites and a pixel-at-a-time copy:"), false),
        (tr("  brzo, sprajtovi i SIMD kopija:", "  fast, sprites and the SIMD copy:"), true),
    ] {
        let (f, us_all) = bench_fast(on);
        let fps = f * 10_000_000 / us_all.max(1);
        let times10 = fps * 10 / fps10.max(1);
        println!(
            "{} {}.{} {} ({}.{}x)",
            label.as_str(),
            fps / 10,
            fps % 10,
            tr("slika u sekundi", "frames a second").as_str(),
            times10 / 10,
            times10 % 10
        );
    }
    println!("{} {}", tr("SIMD na ovom procesoru:", "SIMD on this processor:"), simd.name());
    println!(
        "{} {}",
        tr("Brza slika ista kao puna:", "Fast picture same as the full one:"),
        if fast_matches() { tr("da", "yes") } else { tr("NE", "NO") }.as_str()
    );
    #[cfg(target_arch = "x86_64")]
    println!(
        "{} {}",
        tr("SSE registri sačuvani pri smeni zadataka:", "SSE registers kept over a task switch:"),
        if sse_kept() { tr("da", "yes") } else { tr("NE", "NO") }.as_str()
    );
    #[cfg(target_arch = "x86_64")]
    println!(
        "{} {}",
        tr("AVX registri sačuvani pri smeni zadataka:", "AVX registers kept over a task switch:"),
        match avx_kept() {
            Some(true) => tr("da", "yes"),
            Some(false) => tr("NE", "NO"),
            None => tr("ovaj procesor nema AVX", "this processor has no AVX"),
        }
        .as_str()
    );
    if let Some(t) = crate::var_text("bench25d") {
        println!("{} {}", tr("Ranije:", "Before:"), t);
    }
    println!(
        "{}",
        tr(
            "Faza 2 (sva jezgra i kopiranje na Arc kartici) i faza 3 (Zen 2 i Battlemage do kraja) dolaze sa grafičkim drajverom.",
            "Stage 2 (all cores and the Arc card's copy engine) and stage 3 (Zen 2 and Battlemage at their most) come with the graphics driver."
        )
    );
    if arg.split_whitespace().any(|w| w.eq_ignore_ascii_case("save") || w.eq_ignore_ascii_case("sacuvaj")) {
        let mut line = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(
            &mut line,
            format_args!("save bench25d stage1-soft-{}.{}fps-{}us", fps10 / 10, fps10 % 10, us),
        );
        crate::setenv(line.as_str());
    }
}

// ---------------------------------------------------------------------
// MANUAL ROOM and LEARN ROOM (735 and 737, the Room's part).

type Pair = (&'static str, &'static str);

const MANUAL: [Pair; 9] = [
    ("Soba 2.5D pokazuje fasciklu kao sobu: svaki fajl je predmet na podu.", "The Room (2.5D) shows a folder as a room: every file is an object on the floor."),
    ("Sveska je tekst, ram je slika, ploča je zvuk, rolna filma je video, kutija je fascikla.", "A notebook is text, a frame a picture, a record sound, a film reel video, a box a folder."),
    ("Otvaranje: Neo meni › Prikaz › Radna površina › Soba 2.5D, ili SOBA [<fascikla>], ili LOOK DESK ROOM.", "Opening: Neo menu › View › Desk › Room 2.5D, or ROOM [<folder>], or LOOK DESK ROOM."),
    ("Strelice ili klik biraju; Enter ili drugi klik otvaraju.", "Arrows or a click choose; Enter or a second click opens."),
    ("Tekst se otvara u Peru, u ravnom prozoru; kad ga zatvoriš, vraćaš se u sobu.", "A text opens in Quill, in a flat window; close it and you are back in the room."),
    ("Fascikla postaje nova soba; Backspace ide gore.", "A folder becomes a new room; Backspace goes up."),
    ("F ili Esc: nazad na ravan sto.", "F or Esc: back to the flat desk."),
    ("Ispod: BENCH 25D meri brzinu crtanja (faza 1, softver); BENCH 25D SAVE je čuva u ENVARC:bench25d.", "Underneath: BENCH 25D measures the drawing speed (stage 1, software); BENCH 25D SAVE keeps it in ENVARC:bench25d."),
    ("SOBA CRTAJ kaže kako Soba crta; SOBA CRTAJ SOFT|FAST|SIMD|AUTO bira (AUTO: SIMD kad ga procesor ima).", "ROOM DRAW says how the Room draws; ROOM DRAW SOFT|FAST|SIMD|AUTO chooses (AUTO: SIMD when the processor has it)."),
];

pub fn manual() {
    println!("{}", tr("Soba 2.5D · priručnik", "The Room (2.5D) · manual"));
    for (k, p) in MANUAL.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(p.0, p.1).as_str());
    }
    println!("{}", tr("Lekcija: UCI SOBA. Pomoć: HELP ROOM.", "A lesson: LEARN ROOM. Help: HELP ROOM."));
}

/// The lesson's steps (also the Lessons window, step 1434).
pub(crate) const LESSON: [Pair; 3] = [
    ("1/3: Otkucaj SOBA. Strelicama idi od predmeta do predmeta; dole piše šta je koji.", "1/3: Type ROOM. Go from object to object with the arrows; the bottom line says what each is."),
    ("2/3: Izaberi svesku i pritisni Enter: tekst se otvara u Peru. Esc ga zatvara i vraća te u sobu.", "2/3: Choose a notebook and press Enter: the text opens in Quill. Esc closes it and brings you back to the room."),
    ("3/3: Pritisni F: opet si na ravnom stolu, sa istim fajlovima.", "3/3: Press F: you are on the flat desk again, with the same files."),
];

pub fn learn() {
    println!("{}", tr("Lekcija: Soba za dva minuta.", "Lesson: the Room in two minutes."));
    let steps = &LESSON;
    for s in steps.iter() {
        println!("  {}", tr(s.0, s.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Ispod haube: isto iz Neo DOS-a je DIR DH0:Documents/; SOBA <fascikla> otvara bilo koju; BENCH 25D meri crtanje.",
            "Under the hood: the same from Neo DOS is DIR DH0:Documents/; ROOM <folder> opens any; BENCH 25D measures the drawing."
        )
    );
}
