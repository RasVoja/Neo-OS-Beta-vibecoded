//! The lesson as a card beside the program (step 1434, the rest, round
//! 94). P in the Lessons window, or `LEARN <program> WINDOW` (SR `UCI
//! <program> PROZOR`), opens the program and a small second window with
//! one step at a time: what to do, *Check* (it looks at the files the
//! step makes, as `LEARN … CHECK` does; a step that leaves no file has
//! *Did it* instead), *Again* and *Next*. A finished lesson gets a tick
//! in the list, kept in `ENVARC:lessons`.
//!
//! End user: the step stands beside the work, so nothing has to be
//! remembered. Power user: the card is a second window of the same
//! program; it looks at files only, never at the program's insides.
//!
//! Inspired by: Apple Guide's coach marks (System 7.5, 1994), the Amiga's
//! *AmigaGuide* windows beside the program (1992), the Windows 95 Welcome
//! tour (1995).

use crate::tutwin::{Check, Lesson, LESSONS};
use crate::{tr, Shell, Txt};
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use neo_gfx::{Event, Window};
use neo_rt::println;

const W: i32 = 368;
const H: i32 = 232;
const LH: i32 = 16;
const COLS: usize = 42;
const BACK: u32 = 0xF6F6F2;
const HEAD: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;
const GOOD: u32 = 0x1E7A34;
const LINE: u32 = 0xB8C2CC;
/// The buttons' row: top, height, and each one's left edge and width.
const BY: i32 = H - 34;
const BH: i32 = 24;
const BUTTONS: [(i32, i32); 4] = [(8, 90), (104, 72), (182, 72), (260, 76)];

/// What the card says under the step.
#[derive(Clone, Copy, PartialEq)]
enum Say {
    Nothing,
    NotYet,
    Done,
    End,
}

struct Card {
    win: Window,
    lesson: usize,
    step: usize,
    /// When this step began (seconds since 1970): a file must be newer.
    from: u64,
    say: Say,
    /// The program was opened from here once (the button says it again).
    drawn_free: bool,
}

/// The one card. Only the one thread of Neo DOS uses it.
static mut CARD: Option<Card> = None;
/// Bytes waiting to be typed at the prompt (the *Open* button).
static mut TYPED: Option<(Txt, usize)> = None;
static OPEN: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
/// 1: Neo DOS waits at its prompt, so *Open* can start the program.
static FREE: AtomicU64 = AtomicU64::new(0);

fn card() -> &'static mut Option<Card> {
    // Safe: one thread, and `tick` never runs inside itself (BUSY).
    unsafe { &mut *core::ptr::addr_of_mut!(CARD) }
}

fn typed() -> &'static mut Option<(Txt, usize)> {
    // Safe: as above.
    unsafe { &mut *core::ptr::addr_of_mut!(TYPED) }
}

pub fn is_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

/// Opens the card for lesson `k` at its first step. False without a desk.
pub fn open(k: usize) -> bool {
    close();
    let name = if crate::dos_lang() >= 2 { "Lekcija" } else { "Lesson" };
    let Ok(win) = Window::open_second(name, W, H) else { return false };
    *card() = Some(Card { win, lesson: k, step: 0, from: neo_rt::clock(), say: Say::Nothing, drawn_free: false });
    OPEN.store(true, Ordering::Relaxed);
    neo_gfx::set_idle(Some(in_program));
    if let Some(c) = card() {
        draw(c);
    }
    true
}

pub fn close() {
    if let Some(c) = card().take() {
        let _ = c.win.close();
    }
    OPEN.store(false, Ordering::Relaxed);
    neo_gfx::set_idle(None);
}

fn lesson(c: &Card) -> &'static Lesson {
    &LESSONS[c.lesson]
}

/// While a program of Neo DOS runs its window: its loop asks for events,
/// and between them the card gets its turn.
fn in_program() {
    FREE.store(0, Ordering::Relaxed);
    tick();
}

/// While Neo DOS waits at the prompt. Gives a byte to type, if any.
pub fn at_prompt() -> Option<u8> {
    if let Some((t, at)) = typed() {
        if let Some(&b) = t.as_str().as_bytes().get(*at) {
            *at += 1;
            return Some(b);
        }
        *typed() = None;
    }
    FREE.store(1, Ordering::Relaxed);
    tick();
    None
}

fn tick() {
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    turn();
    BUSY.store(false, Ordering::Relaxed);
}

fn turn() {
    let Some(c) = card() else { return };
    let free = FREE.load(Ordering::Relaxed) == 1;
    let mut act = None;
    let mut redraw = c.drawn_free != free;
    while let Some(e) = c.win.poll().ok().flatten() {
        redraw = true;
        match e {
            Event::Quit | Event::Key(0x1B) => act = Some(9),
            Event::Click { x, y, .. } if (BY..BY + BH).contains(&y) => {
                act = BUTTONS.iter().position(|&(bx, bw)| (bx..bx + bw).contains(&x));
            }
            Event::Key(b'\r' | b'\n' | b'c' | b'C' | b'p' | b'P') => act = Some(0),
            Event::Key(b'a' | b'A' | b'o' | b'O') => act = Some(1),
            Event::Key(b'n' | b'N' | b'd' | b'D') => act = Some(2),
            Event::Key(b'w' | b'W') => act = Some(3),
            _ => {}
        }
    }
    match act {
        Some(9) => {
            close();
            return;
        }
        Some(0) if c.say == Say::End => {
            close();
            return;
        }
        Some(0) => check(c),
        Some(1) => again(c),
        Some(2) if c.say != Say::End => next(c),
        Some(3) if free => {
            let mut t = Txt::new();
            // Ctrl+X clears a line somebody began to type.
            t.push("\x18");
            t.push(lesson(c).cmd);
            t.push("\r");
            *typed() = Some((t, 0));
        }
        _ => {}
    }
    if redraw {
        c.drawn_free = free;
        draw(c);
    }
}

/// LEARN CARD [CHECK|AGAIN|NEXT|CLOSE] (SR UCI KARTICA): the card's
/// buttons from Neo DOS, and where it stands.
pub fn command(arg: &str) {
    let is = |a: &str, b: &str| arg.eq_ignore_ascii_case(a) || arg.eq_ignore_ascii_case(b);
    let Some(c) = card() else {
        println!(
            "{}",
            tr(
                "Nijedna kartica lekcije nije otvorena; UCI <program> PROZOR je otvara.",
                "No lesson's card is open; LEARN <program> WINDOW opens one."
            )
        );
        return;
    };
    if is("close", "zatvori") {
        close();
        println!("{}", tr("Kartica je zatvorena.", "The card is closed."));
        return;
    }
    if is("check", "proveri") {
        check(c);
    } else if is("again", "ponovo") {
        again(c);
    } else if is("next", "dalje") && c.say != Say::End {
        next(c);
    }
    draw(c);
    let how = match c.say {
        Say::Nothing => ("na redu", "to do"),
        Say::NotYet => ("još nije", "not yet"),
        Say::Done => ("urađeno", "done"),
        Say::End => ("lekcija je gotova", "the lesson is done"),
    };
    let key = lesson(c).key;
    println!(
        "{} {}: {} {}/{}, {}",
        tr("Kartica", "The card"),
        tr(key.0, key.1),
        tr("korak", "step"),
        c.step + 1,
        steps(c).len(),
        tr(how.0, how.1)
    );
}

fn check(c: &mut Card) {
    if c.say == Say::Done {
        return next(c);
    }
    match done(c) {
        Some(false) => c.say = Say::NotYet,
        // A step without a file: the person says so.
        Some(true) | None => c.say = Say::Done,
    }
    if c.say == Say::Done && c.step + 1 == steps(c).len() {
        finish(c);
    }
}

fn next(c: &mut Card) {
    if c.step + 1 == steps(c).len() {
        return finish(c);
    }
    c.step += 1;
    c.from = neo_rt::clock();
    c.say = Say::Nothing;
}

/// *Again*: this step once more; after the end, the whole lesson.
fn again(c: &mut Card) {
    if c.say == Say::End {
        c.step = 0;
    }
    c.from = neo_rt::clock();
    c.say = Say::Nothing;
}

fn finish(c: &mut Card) {
    c.say = Say::End;
    let key = lesson(c).key.1;
    if !ticked(key) {
        let mut line = Txt::new();
        let _ = write!(line, "save lessons {} {}", crate::var_text("lessons").unwrap_or(""), key);
        crate::setenv(line.as_str());
    }
}

/// Was lesson `key` finished once (`ENVARC:lessons`)?
pub fn ticked(key: &str) -> bool {
    crate::var_text("lessons").is_some_and(|t| t.split(' ').any(|w| w.eq_ignore_ascii_case(key)))
}

fn steps(c: &Card) -> &'static [crate::manview::Pair] {
    lesson(c).chapter.sections[0].1
}

fn what(c: &Card) -> Check {
    lesson(c).checks.get(c.step).copied().unwrap_or(Check::See)
}

/// Looks at the files: None when the step leaves none.
fn done(c: &Card) -> Option<bool> {
    let shell = Shell::fresh();
    Some(match what(c) {
        Check::See => return None,
        Check::Quill(k) => crate::quillhelp::done(&shell, k),
        Check::New(folder, ending) => newer(&shell, folder, ending, c.from),
        Check::There(folder, ending) => newer(&shell, folder, ending, 0),
    })
}

/// Is there a file in `folder` that ends so and was written since `from`?
/// The clock and a volume's dates may differ by a few seconds.
fn newer(shell: &Shell, folder: &str, ending: &str, from: u64) -> bool {
    let Some((v, path)) = shell.resolve(folder) else { return false };
    let dir = crate::VOLUMES[v].1;
    let mut name = [0u8; 100];
    let mut k = 0;
    while let Ok(n) = neo_rt::list(dir, k, &mut name) {
        k += 1;
        let Ok(file) = core::str::from_utf8(&name[..n.min(name.len())]) else { continue };
        let fits = |a: &str, b: &str| a.len() >= b.len() && a.is_char_boundary(b.len());
        if fits(file, path)
            && file[..path.len()].eq_ignore_ascii_case(path)
            && file.len() > ending.len()
            && file.as_bytes()[file.len() - ending.len()..].eq_ignore_ascii_case(ending.as_bytes())
            && (from == 0 || neo_rt::file_time(dir, file).unwrap_or(0) + 3 >= from)
        {
            return true;
        }
    }
    false
}

fn button(c: &Card, k: usize, label: &str, lit: bool, on: bool) {
    let (x, w) = BUTTONS[k];
    let g = &c.win.canvas;
    g.rect(x, BY, w, BH, if lit && on { HEAD } else { BACK });
    g.frame(x, BY, w, BH, if on { HEAD } else { LINE });
    let tw = label.chars().count() as i32 * 8;
    let ink = match (on, lit) {
        (false, _) => LINE,
        (true, true) => 0xFFFFFF,
        _ => HEAD,
    };
    g.text(x + (w - tw) / 2, BY + 4, label, 1, ink);
}

fn draw(c: &Card) {
    let g = &c.win.canvas;
    let all = steps(c);
    g.rect(0, 0, W, H, BACK);
    g.rect(0, 0, W, 24, HEAD);
    let title = lesson(c).chapter.title;
    g.text(8, 4, tr(title.0, title.1).as_str(), 1, 0xFFFFFF);
    // The way so far: a dot for each step.
    for k in 0..all.len() {
        let full = k < c.step || c.say == Say::End || (k == c.step && c.say == Say::Done);
        let x = 8 + k as i32 * 18;
        g.rect(x, 32, 14, 6, if full { GOOD } else { LINE });
        if k == c.step && !full {
            g.rect(x, 32, 14, 6, HEAD);
        }
    }
    let (sr, en) = all[c.step];
    let text = if crate::dos_lang() >= 2 { sr } else { en };
    let mut y = 46;
    crate::manview::wrapped(text, COLS, |l| {
        if y < BY - 2 * LH {
            g.text(8, y, l, 1, INK);
        }
        y += LH;
    });
    let (line, ink) = match c.say {
        Say::Nothing if what(c) == Check::See => {
            (("Kad to uradiš, klikni Urađeno.", "When it is done, click Did it."), MUTED)
        }
        Say::Nothing => (("Sačuvaj, pa klikni Proveri.", "Save it, then click Check."), MUTED),
        Say::NotYet => (("Još nije: ne vidim to u fajlu.", "Not yet: I do not see it in the file."), 0xA03020),
        Say::Done => (("Odlično, urađeno.", "Well done, that's it."), GOOD),
        Say::End => (("Lekcija je gotova.", "The lesson is done."), GOOD),
    };
    g.text(8, BY - LH - 6, tr(line.0, line.1).as_str(), 1, ink);
    let first = match c.say {
        Say::End => ("Zatvori", "Close"),
        Say::Done => ("Dalje", "Next"),
        _ if what(c) == Check::See => ("Urađeno", "Did it"),
        _ => ("Proveri", "Check"),
    };
    button(c, 0, tr(first.0, first.1).as_str(), true, true);
    button(c, 1, tr("Ponovo", "Again").as_str(), false, true);
    button(c, 2, tr("Dalje", "Next").as_str(), false, c.say != Say::End);
    // Greyed while the program is open: it is there already.
    button(c, 3, tr("Otvori", "Open").as_str(), false, FREE.load(Ordering::Relaxed) == 1);
    let _ = c.win.drawn();
}
