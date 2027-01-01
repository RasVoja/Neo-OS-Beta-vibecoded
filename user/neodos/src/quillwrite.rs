//! Writing mode (step 1665): F11 gives the page the whole screen, the line
//! being written stays in the middle, the other paragraphs fade, and Focus
//! holds the notifications back. One quiet row at the bottom has the words
//! of today and the choices: a click changes each.
//!
//! End user: F11, and F11 or Esc to leave. Power user: `QUILL WRITE MODE
//! ON|OFF|<file>`, `SOUND ON|OFF`, `PAPER WHITE|CREAM|NIGHT`, `FADE
//! OFF|LIGHT|STRONG`, `GOAL <words>`; `ENVARC:quillwrite`, `quillsound`,
//! `quillsheet`, `quillfade`, `quillgoal`; `QUILLWRITE 1` in Neo BASIC.
//!
//! The goal counts today's words and says nothing but the number: no
//! streaks, no praise, no reminder (rule 1593).
//!
//! Inspired by: FocusWriter (Graeme Gott, 2008), Ghostwriter (2014), the
//! typewriter.

use crate::looks::{keep, now_text};
use crate::quillwin::{h, tr_static as say, w, LH};
use crate::{tr, Txt};
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use neo_gfx::Canvas;
use neo_rt::println;

static ON: AtomicBool = AtomicBool::new(false);
/// The next window opens in the mode (`QUILL WRITE MODE <file>`).
static NEXT: AtomicBool = AtomicBool::new(false);
/// The choices, read when the mode begins and when one changes.
static SOUND: AtomicBool = AtomicBool::new(false);
static PAPER: AtomicU8 = AtomicU8::new(0);
static FADE: AtomicU8 = AtomicU8::new(1);

type Choice = (&'static str, &'static str, &'static str);
const PAPERS: [Choice; 3] = [("white", "bela", "white"), ("cream", "krem", "cream"), ("night", "noć", "night")];
const FADES: [Choice; 3] = [("light", "blago", "light"), ("strong", "jako", "strong"), ("off", "ne", "off")];
pub const GOALS: [u32; 5] = [0, 250, 500, 1000, 2000];

/// Dark paper: pictures are drawn again over it, a little darker.
pub fn night() -> bool {
    on() && PAPER.load(Relaxed) == 2
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Whether the window that opens now begins in the mode.
pub fn begins() -> bool {
    NEXT.swap(false, Relaxed) || now_text(b"quillwrite").trim().eq_ignore_ascii_case("on")
}

pub fn set(on: bool) {
    read();
    ON.store(on, Relaxed);
}

fn of(name: &[u8], of: &[Choice; 3]) -> u8 {
    let t = now_text(name).trim();
    of.iter().position(|p| t.eq_ignore_ascii_case(p.0)).unwrap_or(0) as u8
}

fn read() {
    SOUND.store(now_text(b"quillsound").trim().eq_ignore_ascii_case("on"), Relaxed);
    PAPER.store(of(b"quillsheet", &PAPERS), Relaxed);
    FADE.store(of(b"quillfade", &FADES), Relaxed);
}

fn goal() -> u32 {
    now_text(b"quillgoal").trim().parse().unwrap_or(0)
}

/// For Prefs, packed: bit 0 opens so, 1 sound, 2 and 3 the paper, 4 and 5
/// fading, 6 to 8 the goal.
pub fn bits() -> u64 {
    read();
    let goal = GOALS.iter().rposition(|g| *g <= goal()).unwrap_or(0) as u64;
    now_text(b"quillwrite").trim().eq_ignore_ascii_case("on") as u64
        | (SOUND.load(Relaxed) as u64) << 1
        | (PAPER.load(Relaxed) as u64) << 2
        | (FADE.load(Relaxed) as u64) << 4
        | goal << 6
}

/// The sound of a key, when it is on: `line` at the end of a row.
pub fn key(line: bool) {
    if on() && SOUND.load(Relaxed) {
        crate::soundfont::typewriter(line);
    }
}

/// Today as its number, for the count that starts anew each day.
fn day() -> u64 {
    neo_rt::clock() / 86_400
}

/// Words of today before this window.
pub fn before() -> u32 {
    let t = now_text(b"quilltoday");
    let mut w = t.split_whitespace();
    match (w.next().and_then(|d| d.parse::<u64>().ok()), w.next().and_then(|n| n.parse().ok())) {
        (Some(d), Some(n)) if d == day() => n,
        _ => 0,
    }
}

pub fn keep_today(words: u32) {
    let mut t = Txt::new();
    let _ = write!(t, "{} {}", day(), words);
    if t.as_str() != now_text(b"quilltoday").trim() {
        keep("quilltoday", t.as_str());
    }
}

/// The paper's own colour and the fading over what is drawn in `part`:
/// the rows from `lit.0` to `lit.1` stay as they are.
pub fn dress(c: &Canvas, part: (i32, i32, i32, i32), lit: (i32, i32)) {
    let (x, y, wide, high) = part;
    // How much of the ink stays, in 256ths.
    let ink = [110, 50, 256][FADE.load(Relaxed) as usize % 3];
    let (a, b) = (lit.0.clamp(y, y + high), lit.1.clamp(y, y + high));
    let pale = |p: u32| {
        let one = |s: u32| (255 - (255 - (p >> s & 255)) * ink / 256) << s;
        one(16) | one(8) | one(0)
    };
    if ink < 256 {
        c.each((x, y, wide, a - y), pale);
        c.each((x, b, wide, y + high - b), pale);
    }
    colour(c, part, PAPER.load(Relaxed));
}

/// Gives what is drawn in `part` the paper's colour: 1 cream, 2 night.
pub fn colour(c: &Canvas, part: (i32, i32, i32, i32), paper: u8) {
    match paper {
        1 => c.tint(part, (250, 244, 228)),
        2 => c.each(part, |p| {
            let (r, g, b) = (p >> 16 & 255, p >> 8 & 255, p & 255);
            // Light and dark change places, the hue stays.
            let turn = 255 - (r.min(g).min(b) + r.max(g).max(b)) as i32;
            let one = |c: u32, s: u32| (16 + (c as i32 + turn).clamp(0, 255) as u32 * 214 / 255) << s;
            one(r, 16) | one(g, 8) | one(b, 0)
        }),
        _ => {}
    }
}

/// The pieces of the quiet row, from the left, each with its width.
fn pieces(words: u32, f: &mut dyn FnMut(usize, &str)) {
    let mut t = Txt::new();
    t.push(say("F11 kraj", "F11 ends"));
    f(0, t.as_str());
    let pick = |p: &Choice| say(p.1, p.2);
    for (k, name, v) in [
        (
            1,
            say("zvuk", "sound"),
            if SOUND.load(Relaxed) { say("pisaća mašina", "typewriter") } else { say("bez", "none") },
        ),
        (2, say("papir", "paper"), pick(&PAPERS[PAPER.load(Relaxed) as usize % 3])),
        (3, say("bledi ostalo", "fade the rest"), pick(&FADES[FADE.load(Relaxed) as usize % 3])),
    ] {
        t = Txt::new();
        let _ = write!(t, "{}: {}", name, v);
        f(k, t.as_str());
    }
    t = Txt::new();
    let _ = write!(t, "{}: {}", say("reči danas", "words today"), words);
    let _ = match goal() {
        0 => write!(t, ", {}", say("bez cilja", "no goal")),
        g => write!(t, " {} {}", say("od", "of"), g),
    };
    f(4, t.as_str());
}

/// The quiet row at the bottom; `note` comes in its place for a moment.
pub fn row(c: &Canvas, words: u32, note: &str) {
    let y = h() - LH - 6;
    let night = PAPER.load(Relaxed) == 2;
    let paper = [0xFFFFFF, 0xFAF4E4, 0x101010][PAPER.load(Relaxed) as usize % 3];
    let ink = if night { 0x8A8A8A } else { 0x8E8A80 };
    c.rect(0, y, w(), LH + 6, paper);
    if !note.is_empty() {
        c.text(16, y + 3, note, 1, if night { 0xE6E6E6 } else { 0x1E1E1E });
        return;
    }
    let mut x = 16;
    pieces(words, &mut |_, t| x = c.text(x, y + 3, t, 1, ink) + 24);
}

/// A click on the row; true when it was `F11 ends`.
pub fn click(x: i32, words: u32) -> bool {
    let mut at = 16;
    let mut hit = None;
    pieces(words, &mut |k, t| {
        let end = at + t.chars().count() as i32 * 8;
        if (at - 8..end + 8).contains(&x) {
            hit = Some(k);
        }
        at = end + 24;
    });
    match hit {
        Some(0) => return true,
        Some(1) => {
            keep("quillsound", if SOUND.load(Relaxed) { "off" } else { "on" });
            read();
            key(false);
        }
        Some(2) => keep("quillsheet", PAPERS[(PAPER.load(Relaxed) as usize + 1) % 3].0),
        Some(3) => keep("quillfade", FADES[(FADE.load(Relaxed) as usize + 1) % 3].0),
        Some(4) => {
            let next = GOALS.iter().position(|g| *g > goal()).unwrap_or(0);
            keep_goal(GOALS[next]);
        }
        _ => {}
    }
    read();
    false
}

fn keep_goal(words: u32) {
    let mut t = Txt::new();
    let _ = write!(t, "{}", words.min(100_000));
    keep("quillgoal", t.as_str());
}

/// `QUILL WRITE MODE …`; the file to open in the mode, if one was named.
pub fn dos(arg: &str) -> Option<&str> {
    let arg = arg.trim();
    let (first, more) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let yes = |t: &str| match t {
        t if t.eq_ignore_ascii_case("on") || t == "1" => Some("on"),
        t if t.eq_ignore_ascii_case("off") || t == "0" => Some("off"),
        _ => None,
    };
    let of =
        |p: &'static [Choice; 3]| p.iter().find(|x| more.eq_ignore_ascii_case(x.0) || more.eq_ignore_ascii_case(x.1));
    let kept = if let Some(v) = yes(first) {
        keep("quillwrite", v);
        true
    } else if is("sound", "zvuk") {
        yes(if more.is_empty() { "on" } else { more }).map(|v| keep("quillsound", v)).is_some()
    } else if is("paper", "papir") {
        of(&PAPERS).map(|p| keep("quillsheet", p.0)).is_some()
    } else if is("fade", "bledi") {
        of(&FADES).map(|p| keep("quillfade", p.0)).is_some()
    } else if is("goal", "cilj") {
        let n = yes(more).map_or(more.parse().ok(), |_| Some(0));
        n.map(keep_goal).is_some()
    } else if !first.is_empty() {
        NEXT.store(true, Relaxed);
        return Some(arg.trim_matches('"'));
    } else {
        true
    };
    if !kept {
        println!("QUILL WRITE MODE ON|OFF | SOUND ON|OFF | PAPER WHITE|CREAM|NIGHT");
        println!("QUILL WRITE MODE FADE OFF|LIGHT|STRONG | GOAL 500 | <{}>", tr("fajl", "file"));
        return None;
    }
    read();
    let opens = now_text(b"quillwrite").trim().eq_ignore_ascii_case("on");
    println!(
        "{} {}",
        tr("Režim pisanja (F11 u Peru); Pero se otvara u njemu:", "Writing mode (F11 in Quill); Quill opens in it:"),
        if opens { tr("da", "yes") } else { tr("ne", "no") }
    );
    pieces(before(), &mut |k, t| {
        if k > 0 {
            println!("  {}", t);
        }
    });
    None
}
