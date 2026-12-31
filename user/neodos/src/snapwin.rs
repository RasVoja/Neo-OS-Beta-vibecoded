//! Snaps' window (steps 740 and 742): the camera's picture, what the mode
//! can do as buttons beside it, and the newest snaps. The work itself is
//! in `snaps.rs`.

use crate::ctxrun::{row, Ctx, Row};
use crate::gramwin::now_ms;
use crate::manview::{Chapter, Pair};
use crate::snaps::*;
use crate::{tr, Shell, Txt};
use core::fmt::Write;
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Rect, Window};
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const PICK: u32 = 0xC8DAEE;
const LINE: u32 = 0xD4D8DC;
const RED: u32 = 0xC03028;
const DARK: u32 = 0x20262C;

const VIEW: Rect = (8, 32, 432, 324);
/// The buttons' column, and the list under it.
const BX: i32 = 448;
const BW: i32 = 184;
const STEP: i32 = 25;
const LIST: usize = 5;
const LY: i32 = 276;

const TABS: [(Pair, Kind); 5] = [
    (("1 Slika", "1 Photo"), Kind::Photo),
    (("2 Film", "2 Film"), Kind::Film),
    (("3 Stop-motion", "3 Stop motion"), Kind::Stop),
    (("4 Ubrzano", "4 Time-lapse"), Kind::Lapse),
    (("5 Sveska", "5 Notebook"), Kind::Sheet),
];
const TAB_W: i32 = 125;

/// The buttons of the mode: the key each types.
fn buttons(e: &Snaps) -> &'static [u8] {
    match (e.kind, &e.show, &e.corners) {
        (_, Show::Still(_) | Show::Film(..), _) => b" xc",
        (Kind::Sheet, _, Some(_)) => b"\rwf\t ",
        (Kind::Photo, ..) => b" tmoq",
        (Kind::Film, ..) => b" tmq",
        (Kind::Stop, ..) => b" gupsnra",
        (Kind::Lapse, ..) => b" erq",
        (Kind::Sheet, ..) => b" wq",
    }
}

/// A button's words, and whether it is lit.
fn words(e: &Snaps, key: u8) -> (Txt, bool) {
    let busy = e.since.is_some();
    let live = matches!(e.show, Show::Live) && e.corners.is_none();
    let yes = |on: bool| if on { tr(": da", ": yes") } else { tr(": ne", ": no") };
    let with = |sr: &str, en: &str, more: &str| {
        let mut t = tr(sr, en);
        t.push(more);
        t
    };
    match key {
        b' ' if !live => (tr("Razmak Nazad na kameru", "Space Back to camera"), false),
        b' ' if e.timer.is_some() => (tr("Razmak Ne još", "Space Not yet"), true),
        b' ' => (
            match e.kind {
                Kind::Photo => tr("Razmak Slikaj", "Space Take photo"),
                Kind::Film | Kind::Lapse if busy => tr("Razmak Stani", "Space Stop"),
                Kind::Film => tr("Razmak Snimaj", "Space Record"),
                Kind::Lapse => tr("Razmak Kreni", "Space Start"),
                Kind::Stop => tr("Razmak Dodaj kadar", "Space Add picture"),
                Kind::Sheet => tr("Razmak Slikaj list", "Space Take sheet"),
            },
            busy,
        ),
        b't' => {
            let mut t = tr("T Odbrojavanje: ", "T Self-timer: ");
            let _ = write!(t, "{} s", e.o.timer);
            (t, e.o.timer > 0)
        }
        b'm' => (with("M Ogledalo", "M Mirror", yes(e.o.mirror).as_str()), e.o.mirror),
        b'o' => (with("O Đački album", "O School album", yes(e.o.album).as_str()), e.o.album),
        b'g' => (with("G Providan", "G See-through", yes(e.o.ghost).as_str()), e.o.ghost),
        b'w' => (with("W Beo papir", "W White paper", yes(e.o.white).as_str()), e.o.white),
        b'q' => {
            let mut t = tr("Q Veličina: ", "Q Size: ");
            match e.live {
                Some(m) => {
                    let _ = write!(t, "{}x{}", m.w, m.h);
                }
                None => t.push("?"),
            }
            (t, false)
        }
        b'e' => {
            let mut t = tr("E Na svakih ", "E Every ");
            let _ = write!(t, "{} s", EVERY[e.o.every]);
            (t, false)
        }
        b'r' => {
            let mut t = tr("R Brzina: ", "R Speed: ");
            let _ = write!(t, "{} {}", RATES[e.o.rate], tr("u s", "a s").as_str());
            (t, false)
        }
        b'u' => (tr("U Vrati kadar", "U Take one back"), false),
        b'p' => (tr("P Pusti", "P Play"), false),
        b's' => (tr("S Sačuvaj film", "S Keep the film"), false),
        b'n' => (tr("N Novi", "N New"), false),
        b'a' => (tr("A Nastavi izabrani", "A Go on with chosen"), false),
        b'\r' => (tr("Enter Ispravi, sačuvaj", "Enter Straighten, keep"), true),
        b'f' => (tr("F Nađi ivice ponovo", "F Find edges again"), false),
        b'\t' => (tr("Tab Sledeći ugao", "Tab Next corner"), false),
        b'x' => (tr("X Obriši", "X Delete"), false),
        b'c' => (tr("C Kamera", "C Camera"), false),
        _ => (Txt::new(), false),
    }
}

/// Whether a key does something now; its button is greyed when not.
fn works(e: &Snaps, key: u8) -> bool {
    let busy = e.since.is_some();
    let live = e.live.is_some() || e.corners.is_some() || !matches!(e.show, Show::Live);
    let film = e.reel.as_ref().is_some_and(|r| !r.film.is_empty());
    match key {
        b' ' => live,
        b'u' | b'p' | b's' | b'n' => film,
        b'x' | b'a' => e.files > 0 && !busy,
        b'q' | b'e' | b'r' | b't' | b'm' => !busy,
        b'\r' | b'f' | b'\t' => e.corners.is_some(),
        _ => true,
    }
}

static MENU: [Row; 14] = [
    row("Slikaj / snimaj / kadar", "Take / record / add", ("Razmak", "Space"), b" "),
    row("Odbrojavanje 0, 3, 10 s", "Self-timer 0, 3, 10 s", ("T", "T"), b"t"),
    row("Ogledalo", "Mirror", ("M", "M"), b"m"),
    row("Okvir Đački album", "School album frame", ("O", "O"), b"o"),
    row("Veličina slike", "Picture size", ("Q", "Q"), b"q").under(),
    row("Providan prethodni kadar", "See the last picture through", ("G", "G"), b"g"),
    row("Vrati poslednji kadar", "Take the last one back", ("U", "U"), b"u"),
    row("Pusti", "Play", ("P", "P"), b"p"),
    row("Sačuvaj film", "Keep the film", ("S", "S"), b"s"),
    row("Nastavi izabrani film", "Go on with the chosen film", ("A", "A"), b"a").under(),
    row("Pokaži izabrani snimak", "Show the chosen snap", ("Enter", "Enter"), b"v"),
    row("Obriši izabrani", "Delete the chosen one", ("X", "X"), b"x").under(),
    row("Kamera: dozvole", "Camera: permissions", ("Win+,", "Win+,"), &[0, 5]),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

/// The rows that do something in this mode.
fn menu(e: &Snaps) -> (&'static [Row], u32) {
    let mut on = 0;
    for (k, r) in MENU.iter().enumerate() {
        let key = r.types[0];
        let here = match key {
            b' ' | b't' | b'm' | b'o' | b'q' | b'g' | b'u' | b'p' | b's' | b'a' => buttons(e).contains(&key),
            b'v' => e.files > 0,
            _ => true,
        };
        on |= ((here && works(e, key)) as u32) << k;
    }
    (&MENU, on)
}

const HELP: [Pair; 12] = [
    ("Snaps: slika, film, stop-motion, ubrzano, sveska", "Snaps: photo, film, stop motion, time-lapse, notebook"),
    (
        "Kamera radi samo dok vidiš živu sliku; sve ostaje na tvom disku.",
        "The camera runs only while you see it live; all stays on your disk.",
    ),
    ("1 do 5 biraju šta radiš, Razmak je okidač.", "1 to 5 choose what you do, Space is the shutter."),
    (
        "Slika: T odbrojava 3 ili 10 s, M ogledalo, O okvir Đački album.",
        "Photo: T waits 3 or 10 s, M mirror, O the School album frame.",
    ),
    (
        "Film: Razmak počinje i staje; najviše minut, bez zvuka.",
        "Film: Space starts and stops; a minute at most, no sound.",
    ),
    (
        "Stop-motion: pomeri figuru malo, Razmak, opet malo, Razmak.",
        "Stop motion: move the figure a little, Space, again, Space.",
    ),
    (
        "  G providan prethodni kadar, U vrati, P pusti, S sačuvaj.",
        "  G sees the last one through, U back, P play, S keep.",
    ),
    (
        "Ubrzano: E koliko često, R kojom brzinom; biljka, oblaci.",
        "Time-lapse: E how often, R how fast; a plant, clouds.",
    ),
    (
        "Sveska: slikaj papir ukoso; Enter ga ispravi i izbeli.",
        "Notebook: take the paper askew; Enter makes it straight.",
    ),
    ("  Ugao: klik gde treba da bude, ili Tab i strelice.", "  A corner: click where it belongs, or Tab and arrows."),
    (
        "Spisak: strelice biraju, V pokazuje, X briše (u Kantu).",
        "The list: arrows choose, V shows, X deletes (to the Bin).",
    ),
    ("F2: priručnik. Bilo koji taster zatvara pomoć.", "F2: the manual. Any key closes the help."),
];

/// Everything the window says about how the camera got its permission.
struct Ask {
    open: bool,
}

const ASK: Rect = (90, 110, 460, 150);
const ANSWERS: [(Pair, u8); 3] =
    [(("D Da, uvek", "Y Yes, always"), b'y'), (("J Samo sada", "J Just this time"), b'j'), (("N Ne", "N No"), b'n')];

fn answer_at(k: usize) -> Rect {
    (ASK.0 + 16 + k as i32 * 145, ASK.1 + 104, 138, 28)
}

fn inside((x, y, w, h): Rect, px: i32, py: i32) -> bool {
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

fn chip(c: &Canvas, (x, y, w, h): Rect, text: &str, lit: bool, on: bool) {
    c.rect(x, y, w, h, if lit { PICK } else { PANEL });
    c.frame(x, y, w, h, if on { ACCENT } else { LINE });
    c.text(x + 6, y + (h - 16) / 2, text, 1, if on { INK } else { MUTED });
}

/// Draws the window; where the picture stands in it.
fn draw(c: &Canvas, e: &mut Snaps, ask: &Ask) -> Rect {
    c.rect(0, 0, W, H, BACK);
    for (k, ((sr, en), kind)) in TABS.iter().enumerate() {
        let on = e.kind == *kind;
        chip(c, (8 + k as i32 * TAB_W, 5, TAB_W - 2, 22), tr(sr, en).as_str(), on, true);
        if on {
            c.rect(8 + k as i32 * TAB_W, 25, TAB_W - 2, 2, ACCENT);
        }
    }
    c.rect(VIEW.0, VIEW.1, VIEW.2, VIEW.3, DARK);
    let now = now_ms();
    let at = e.draw(c, VIEW);
    if now < e.flash {
        c.rect(at.0, at.1, at.2, at.3, 0xFFFFFF);
    }
    if e.pic.is_none() && !ask.open {
        c.text(VIEW.0 + 130, VIEW.1 + 150, tr("Kamera je ugašena", "The camera is off").as_str(), 1, 0xC8D0D8);
    }
    // The self-timer, large.
    if let Some(t) = e.timer {
        let mut s = Txt::new();
        let _ = write!(s, "{}", t.saturating_sub(now).div_ceil(1000));
        let x = VIEW.0 + (VIEW.2 - 64 * s.as_str().len() as i32) / 2;
        c.text(x + 3, VIEW.1 + 101, s.as_str(), 8, DARK);
        c.text(x, VIEW.1 + 98, s.as_str(), 8, 0xFFFFFF);
    }
    // What is being made, on the picture.
    let frames = e.reel.as_ref().map_or(0, |r| r.film.frames);
    let mut s = Txt::new();
    if let Some(from) = e.since {
        let ms = now - from.min(now);
        let _ = write!(s, "{}:{:02}", ms / 60_000, ms / 1000 % 60);
        if e.kind == Kind::Lapse {
            let _ = write!(s, " · {} {}", frames, tr("slika", "pictures").as_str());
        }
    } else if e.kind == Kind::Stop && frames > 0 && matches!(e.show, Show::Live) {
        let tenths = frames * 10 / RATES[e.o.rate] as usize;
        let _ = write!(s, "{} {} · {}.{} s", frames, tr("kadrova", "pictures").as_str(), tenths / 10, tenths % 10);
    }
    if !s.as_str().is_empty() {
        let w = s.as_str().chars().count() as i32 * 8 + 28;
        c.rect(VIEW.0 + 6, VIEW.1 + 6, w, 20, DARK);
        c.disc(VIEW.0 + 17, VIEW.1 + 16, 5, if e.since.is_some() { RED } else { PICK });
        c.text(VIEW.0 + 28, VIEW.1 + 8, s.as_str(), 1, 0xFFFFFF);
    }
    // The sheet's corners.
    if let (Some((corners, sel)), Some(p)) = (e.corners, e.pic.as_ref()) {
        let on = |(x, y): (i32, i32)| (at.0 + x * at.2 / p.w as i32, at.1 + y * at.3 / p.h as i32);
        for k in 0..4 {
            let (a, b) = (on(corners[k]), on(corners[(k + 1) % 4]));
            c.line(a.0, a.1, b.0, b.1, 4, DARK);
            c.line(a.0, a.1, b.0, b.1, 2, 0xFFD030);
        }
        for (k, corner) in corners.iter().enumerate() {
            let (x, y) = on(*corner);
            c.disc(x, y, 9, DARK);
            c.disc(x, y, 7, if k == sel { RED } else { 0xFFFFFF });
        }
    }
    for (k, &key) in buttons(e).iter().enumerate() {
        let (t, lit) = words(e, key);
        chip(c, (BX, 32 + k as i32 * STEP, BW, 23), t.as_str(), lit, works(e, key));
    }
    // The newest snaps.
    c.rect(BX, LY, BW, LIST as i32 * 16 + 4, PANEL);
    c.frame(BX, LY, BW, LIST as i32 * 16 + 4, LINE);
    let mut t = tr("Snimci: ", "Snaps: ");
    let _ = write!(t, "{}", e.files);
    c.text(BX, LY - 17, t.as_str(), 1, ACCENT);
    let first = e.sel.saturating_sub(LIST - 1);
    for (r, k) in (first..e.files.min(first + LIST)).enumerate() {
        let y = LY + 2 + r as i32 * 16;
        if k == e.sel {
            c.rect(BX + 2, y, BW - 4, 16, PICK);
        }
        c.set_clip((BX + 2, y, BW - 6, 16));
        c.text(BX + 6, y, name(k), 1, INK);
        c.clear_clip();
    }
    if !e.said.as_str().is_empty() {
        c.text(8, H - 40, e.said.as_str(), 1, INK);
    }
    let foot = tr(
        "Razmak okidač · 1-5 šta · strelice, V: snimci · C kamera · F1 F2 pomoć",
        "Space shutter · 1-5 what · arrows, V: snaps · C camera · F1 F2 help",
    );
    c.text(8, H - 20, foot.as_str(), 1, MUTED);
    if ask.open {
        let (x, y, w, h) = ASK;
        c.rect(x, y, w, h, PANEL);
        c.frame(x, y, w, h, ACCENT);
        c.frame(x + 1, y + 1, w - 2, h - 2, ACCENT);
        for (k, (sr, en)) in [
            ("Dozvoli kameru za Snaps?", "Allow the camera for Snaps?"),
            (
                "Slika ostaje na ovom računaru. Kamera radi samo dok",
                "The picture stays on this computer. The camera runs",
            ),
            (
                "je vidiš u prozoru; CAMERA DENY SNAPS je opet brani.",
                "only while you see it; CAMERA DENY SNAPS forbids it.",
            ),
        ]
        .iter()
        .enumerate()
        {
            c.text(x + 16, y + 14 + k as i32 * 24, tr(sr, en).as_str(), 1, if k == 0 { ACCENT } else { INK });
        }
        for (k, ((sr, en), _)) in ANSWERS.iter().enumerate() {
            chip(c, answer_at(k), tr(sr, en).as_str(), k == 0, true);
        }
    }
    at
}

/// One key; false closes the window.
fn key(e: &mut Snaps, shell: &mut Shell, k: u8) -> bool {
    let k = if k == b'\n' { b'\r' } else { k.to_ascii_lowercase() };
    if e.corners.is_some() && k == b' ' {
        // Back to the live picture, nothing kept.
        e.open();
        return true;
    }
    let shown = !matches!(e.show, Show::Live);
    if let b'1'..=b'5' = k {
        let kind = KINDS[(k - b'1') as usize];
        e.finish(shell);
        e.timer = None;
        if kind != e.kind {
            // A stop motion that was not kept is kept now, not lost.
            if e.kind == Kind::Stop && e.reel.is_some() {
                e.keep_anim(shell);
            }
            (e.reel, e.ghost, e.saved) = (None, None, Txt::new());
            e.kind = kind;
        }
        if e.live.is_none() {
            e.open();
        }
        return true;
    }
    let here = buttons(e).contains(&k) || matches!(k, 0x1B | b'c' | b'v' | b'x' | b'\r');
    if !here || !works(e, k) {
        return true;
    }
    match k {
        0x1B => return false,
        b' ' if shown => {
            e.open();
            e.look_back();
        }
        b' ' if e.timer.take().is_some() => {}
        b' ' if e.o.timer > 0 && matches!(e.kind, Kind::Photo | Kind::Film) && e.since.is_none() => {
            e.timer = Some(now_ms() + e.o.timer as u64 * 1000);
        }
        b' ' => e.press(shell),
        b't' => e.change(|o| {
            o.timer = match o.timer {
                0 => 3,
                3 => 10,
                _ => 0,
            }
        }),
        b'm' => e.change(|o| o.mirror = !o.mirror),
        b'o' => e.change(|o| o.album = !o.album),
        b'g' => e.change(|o| o.ghost = !o.ghost),
        b'w' => e.change(|o| o.white = !o.white),
        b'q' => {
            // The next size this camera really has.
            let was = e.live;
            for _ in 0..3 {
                e.change(|o| o.size = (o.size + 1) % 4);
                if e.live != was {
                    break;
                }
            }
        }
        b'e' => e.change(|o| o.every = (o.every + 1) % EVERY.len()),
        b'r' => e.change(|o| o.rate = (o.rate + 1) % RATES.len()),
        b'u' => {
            if let Some(r) = e.reel.as_mut() {
                r.film.undo();
            }
            e.look_back();
        }
        b'p' => e.play(),
        b's' => e.keep_anim(shell),
        b'n' => {
            e.keep_anim(shell);
            (e.reel, e.ghost, e.saved) = (None, None, Txt::new());
        }
        b'a' => e.go_on(shell),
        b'f' => {
            // The same picture once more.
            e.find_again();
        }
        b'\t' => {
            if let Some((_, sel)) = e.corners.as_mut() {
                *sel = (*sel + 1) % 4;
            }
        }
        b'\r' if e.corners.is_some() => e.keep_sheet(shell, None),
        b'\r' | b'v' => {
            e.finish(shell);
            e.view(shell);
        }
        b'c' => {
            e.finish(shell);
            e.open();
        }
        b'x' if e.files > 0 => {
            let gone = path(name(e.sel));
            shell.delete(gone.as_str());
            e.files = find(shell);
            e.sel = e.sel.min(e.files.saturating_sub(1));
            if shown {
                e.open();
            }
            e.said = tr("Obrisano: ", "Deleted: ");
            e.said.push(gone.as_str());
        }
        _ => {}
    }
    true
}

/// Moves the chosen corner by dx, dy of the picture's dots.
fn nudge(e: &mut Snaps, dx: i32, dy: i32) {
    let Some(p) = e.pic.as_ref() else { return };
    let (w, h) = (p.w as i32, p.h as i32);
    if let Some((c, sel)) = e.corners.as_mut() {
        c[*sel] = ((c[*sel].0 + dx).clamp(0, w - 1), (c[*sel].1 + dy).clamp(0, h - 1));
    }
}

pub fn window(shell: &mut Shell, kind: Kind) {
    crate::drawer::close_window();
    let Ok(win) = Window::open("Snaps", W, H) else {
        println!(
            "{}",
            tr(
                "Prozor treba radni sto; bez njega: SNIMKE SLIKAJ.",
                "The window needs the desk; without it: SNAPS TAKE."
            )
        );
        return;
    };
    win.want_release();
    println!("Snaps: {}", FOLDER);
    let mut e = Snaps::new(shell, kind);
    let mut ask = Ask { open: !crate::camera::may("snaps") };
    if !ask.open {
        e.open();
    }
    // Drawn out of sight, then put into the window whole: no flicker.
    let Some(mut back) = Pic::new(W as usize, H as usize) else {
        let _ = win.close();
        return;
    };
    let hidden = unsafe { Canvas::new(back.px().as_mut_ptr(), W, H) };
    let mut ctx = Ctx::new();
    let (mut help, mut manual) = (false, None::<usize>);
    let mut at = VIEW;
    let mut esc = 0u8;
    let mut redraw = true;
    let mut drawn = 0;
    'run: loop {
        while let Some(ev) = ctx.next_key(&win) {
            redraw = true;
            if !ask.open && !help && manual.is_none() && ctx.table(&ev, (W, H), |_, _| menu(&e)) {
                continue;
            }
            let over = help || manual.is_some();
            let mut typed = None;
            match ev {
                Event::Quit => break 'run,
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(b'O') if esc == 1 => esc = 3,
                Event::Key(b'0'..=b'9' | b';') if esc == 2 => {}
                Event::Key(k) if esc >= 2 => {
                    let f = esc == 3;
                    esc = 0;
                    let (dx, dy) = match k {
                        b'A' if !f => (0, -1),
                        b'B' if !f => (0, 1),
                        b'C' if !f => (1, 0),
                        b'D' if !f => (-1, 0),
                        _ => (0, 0),
                    };
                    if f && k == b'Q' {
                        manual = if manual.is_some() { None } else { Some(0) };
                    } else if let Some(top) = manual {
                        manual = Some((top as i32 + dy).max(0) as usize);
                    } else if f && k == b'P' {
                        help = !help;
                    } else if help {
                        help = false;
                    } else if e.corners.is_some() {
                        let step = e.pic.as_ref().map_or(1, |p| (p.w as i32 / 160).max(1));
                        nudge(&mut e, dx * step, dy * step);
                    } else if e.files > 0 {
                        e.sel = (e.sel as i32 + dy).clamp(0, e.files as i32 - 1) as usize;
                    }
                }
                Event::Key(b' ') if manual.is_some() => manual = manual.map(|t| t + crate::manview::page(H)),
                Event::Key(k) => {
                    esc = 0;
                    if over {
                        (manual, help) = (None, false);
                    } else {
                        typed = Some(k);
                    }
                }
                Event::Wheel(by) if manual.is_some() => {
                    manual = manual.map(|t| (t as i64 - by * 3).max(0) as usize);
                }
                Event::Wheel(by) if !over && e.files > 0 => {
                    e.sel = (e.sel as i64 - by.signum()).clamp(0, e.files as i64 - 1) as usize;
                }
                Event::Click { .. } if over => (manual, help) = (None, false),
                Event::Click { x, y, .. } if ask.open => {
                    typed = (0..3).find(|&k| inside(answer_at(k), x, y)).map(|k| ANSWERS[k].1);
                }
                Event::Click { x, y, .. } => {
                    if (5..27).contains(&y) {
                        typed = Some(b'1' + ((x - 8) / TAB_W).clamp(0, 4) as u8);
                    } else if x >= BX && y >= LY {
                        let k = e.sel.saturating_sub(LIST - 1) + ((y - LY - 2) / 16).clamp(0, LIST as i32 - 1) as usize;
                        if k < e.files {
                            // The first click chooses, the second shows.
                            if k == e.sel {
                                typed = Some(b'v');
                            }
                            e.sel = k;
                        }
                    } else if x >= BX && y >= 32 {
                        typed = buttons(&e).get(((y - 32) / STEP) as usize).copied();
                    } else if inside(at, x, y) {
                        if e.corners.is_some() {
                            place(&mut e, at, (x, y), true);
                        } else if !matches!(e.show, Show::Live) {
                            typed = Some(b' ');
                        }
                    }
                }
                Event::Release { x, y } if e.corners.is_some() && inside(at, x, y) => {
                    place(&mut e, at, (x, y), false);
                }
                _ => {}
            }
            let Some(k) = typed else { continue };
            if ask.open {
                match k.to_ascii_lowercase() {
                    k @ (b'd' | b'y' | b'\r' | b'\n' | b'j') => {
                        ask.open = false;
                        if k != b'j' {
                            crate::camera::command("allow snaps");
                        }
                        e.open();
                    }
                    b'n' | 0x1B => break 'run,
                    _ => {}
                }
                continue;
            }
            if !key(&mut e, shell, k) {
                break 'run;
            }
        }
        if ctx.settle() {
            redraw = true;
        }
        if esc == 1 {
            esc = 0;
            redraw = true;
            if manual.is_some() || help {
                (manual, help) = (None, false);
            } else if e.corners.is_some() || !matches!(e.show, Show::Live) {
                e.open();
                e.look_back();
            } else {
                break 'run;
            }
        }
        if e.timer.is_some_and(|t| now_ms() >= t) {
            e.press(shell);
        }
        let mut lively = e.pull(shell) | e.turn();
        lively |= e.timer.is_some() || e.flash > 0;
        let now = now_ms();
        if e.flash > 0 && now >= e.flash {
            e.flash = 0;
            redraw = true;
        }
        redraw |= lively && now >= drawn + 40;
        if core::mem::take(&mut redraw) {
            drawn = now;
            let c = &hidden;
            at = draw(c, &mut e, &ask);
            if help {
                c.rect(40, 40, W - 80, H - 100, PANEL);
                c.frame(40, 40, W - 80, H - 100, ACCENT);
                for (k, (sr, en)) in HELP.iter().enumerate() {
                    c.text(52, 50 + k as i32 * 23, tr(sr, en).as_str(), 1, if k == 0 { ACCENT } else { INK });
                }
            }
            if let Some(top) = manual {
                manual = Some(crate::manview::draw(c, W, H, &CHAPTER, top, (BACK, PANEL, ACCENT, INK, MUTED)));
            }
            for (k, p) in back.px().iter().enumerate() {
                win.canvas.put((k as i32) % W, (k as i32) / W, *p);
            }
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: LINE });
            let _ = win.drawn();
        }
        neo_rt::sleep(1);
    }
    // What was being made is kept, not lost.
    e.finish(shell);
    if e.kind == Kind::Stop && e.reel.as_ref().is_some_and(|r| !r.film.is_empty()) {
        e.keep_anim(shell);
        println!("{}", e.said);
    }
    drop(e);
    let _ = win.close();
}

/// A click puts the nearest corner there; a drag ends where it is let go.
fn place(e: &mut Snaps, at: Rect, (x, y): (i32, i32), press: bool) {
    let Some(p) = e.pic.as_ref() else { return };
    let (w, h) = (p.w as i32, p.h as i32);
    let to = ((x - at.0) * w / at.2, (y - at.1) * h / at.3);
    let Some((c, sel)) = e.corners.as_mut() else { return };
    let far = |q: (i32, i32)| (q.0 - to.0).abs() + (q.1 - to.1).abs();
    if press {
        *sel = (0..4).min_by_key(|&k| far(c[k])).unwrap_or(0);
        // On the corner's own dot: a drag begins, nothing moves yet.
        if far(c[*sel]) < w / 40 {
            return;
        }
    } else if far(c[*sel]) < w / 100 {
        return;
    }
    c[*sel] = to;
}

pub(crate) const LESSON: [Pair; 6] = [
    (
        "1. SNIMKE (ili Programi › Slike i film › Snaps). Dozvoli kameru: D.",
        "1. SNAPS (or Programs › Pictures and film › Snaps). Allow the camera: Y.",
    ),
    (
        "2. T dok ne piše 3 s, pa Razmak. Nasmeši se: slika je u spisku.",
        "2. T until it says 3 s, then Space. Smile: the photo is in the list.",
    ),
    (
        "3. Pritisni 3 i stavi figuricu na sto. Razmak je prvi kadar.",
        "3. Press 3 and put a small figure on the table. Space is the first picture.",
    ),
    (
        "4. Pomeri je za prst, Razmak, i tako deset puta: providni kadar pokazuje gde je bila.",
        "4. Move it by a finger's width, Space, ten times over: the see-through picture shows where it was.",
    ),
    ("5. P pušta tvoj crtani, S ga čuva kao film.", "5. P plays your cartoon, S keeps it as a film."),
    (
        "6. Pritisni 5, stavi svesku pod kameru, Razmak, Enter: list je prav i beo.",
        "6. Press 5, put a notebook under the camera, Space, Enter: the sheet is straight and white.",
    ),
];

pub(crate) const CHAPTER: Chapter = Chapter {
    title: ("Snaps: kamera", "Snaps: the camera"),
    sections: &[
        (
            ("Šta je", "What it is"),
            &[(
                "Program za USB kameru: fotografija, kratak film, stop-motion, ubrzani snimak i kamera za svesku. Sve se čuva u DH0:Documents/Snaps/ i ne ide nigde drugde.",
                "The program for a USB camera: a photo, a short film, stop motion, time-lapse and a notebook camera. All is kept in DH0:Documents/Snaps/ and goes nowhere else.",
            ),
            (
                "Kamera se pali tek kad je dozvoliš, i radi samo dok vidiš živu sliku. Tačka na Traci svetli dok radi. CAMERA DENY SNAPS je opet brani.",
                "The camera starts only once you allow it, and runs only while you see it live. A dot on the Bar is lit while it runs. CAMERA DENY SNAPS forbids it again.",
            )],
        ),
        (
            ("Slika i film", "Photo and film"),
            &[(
                "Razmak slika. T čeka 3 ili 10 sekundi, M okreće kao ogledalo, O stavlja sliku na stranu Đačkog albuma sa datumom, Q menja veličinu.",
                "Space takes the photo. T waits 3 or 10 seconds, M turns it like a mirror, O puts the photo on a School album page with the date, Q changes the size.",
            ),
            (
                "Bez ogledala i okvira čuva se JPEG baš kakav je kamera poslala. Film je AVI (slike u JPEG-u), bez zvuka, najviše jedan minut.",
                "Without the mirror and the frame, the JPEG is kept just as the camera sent it. A film is an AVI (JPEG pictures) without sound, a minute at most.",
            )],
        ),
        (
            ("Stop-motion", "Stop motion"),
            &[(
                "Kao Zagrebačka škola crtanog filma: kadar po kadar. Razmak dodaje kadar, G pokazuje prethodni providno preko žive slike, U ga vraća, P pušta, R menja brzinu (5 do 24 u sekundi), S čuva, A nastavlja film izabran u spisku.",
                "Like the Zagreb School of Animated Film: picture by picture. Space adds one, G shows the last one through the live picture, U takes it back, P plays, R changes the speed (5 to 24 a second), S keeps, A goes on with the film chosen in the list.",
            )],
        ),
        (
            ("Ubrzano", "Time-lapse"),
            &[(
                "E bira na koliko sekundi se slika (1 do 300), R kojom brzinom se gleda. Razmak počinje i staje. Biljka koja raste: na 300 s, preko noći.",
                "E chooses how many seconds between pictures (1 to 300), R how fast it is watched. Space starts and stops. A growing plant: every 300 s, over the night.",
            )],
        ),
        (
            ("Sveska", "Notebook"),
            &[(
                "Razmak zamrzava sliku i traži ivice papira. Ugao pomeraš klikom na pravo mesto, povlačenjem, ili Tab i strelicama. Enter ispravlja list; W uz to vadi senke, pa je papir beo.",
                "Space freezes the picture and looks for the paper's edges. Move a corner by a click where it belongs, by dragging, or with Tab and the arrows. Enter makes the sheet straight; W takes the shadows out as well, so the paper is white.",
            )],
        ),
        (
            ("Neo DOS i Neo BASIC", "Neo DOS and Neo BASIC"),
            &[(
                "SNIMKE SLIKAJ [ime], FILM <sekundi>, UBRZANO <na s> <slika>, LIST [ime], SPISAK. U BASIC-u isto kao naredba: SNIMKE UBRZANO 5 100.",
                "SNAPS TAKE [name], FILM <seconds>, LAPSE <every s> <pictures>, SCAN [name], LIST. In BASIC the same as a statement: SNAPS LAPSE 5 100.",
            )],
        ),
        (("Lekcija: moj prvi crtani", "Lesson: my first cartoon"), &LESSON),
    ],
};

pub fn manual() {
    let say = |p: &Pair| if crate::dos_lang() >= 2 { p.0 } else { p.1 };
    println!("{}", say(&CHAPTER.title));
    for (head, lines) in CHAPTER.sections {
        println!("{}", say(head));
        for p in lines.iter() {
            println!("  {}", say(p));
        }
    }
}

pub fn learn() {
    println!("{}", tr("Lekcija: moj prvi crtani.", "Lesson: my first cartoon."));
    for p in &LESSON {
        println!("  {}", tr(p.0, p.1).as_str());
    }
}
