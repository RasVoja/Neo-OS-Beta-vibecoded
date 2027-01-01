//! How Quill's page looks on the screen (step 1678): the paper's colour,
//! the desk under it, a soft shadow, pages side by side, and the slider of
//! the zoom at the bottom right. Nothing of it is saved in the document or
//! printed.
//!
//! End user: pull the slider; *View › Zoom* has the rest. Power user:
//! `QUILL ZOOM 120|WIDTH|WHOLE|PAIR`, `QUILL PAPER WHITE|CREAM|NIGHT`,
//! `QUILL PAPER DESK LIGHT|DARK`, `SHADOW ON|OFF`, `SIDE ON|OFF`;
//! `ENVARC:quillpaper`, `ENVARC:quillzoom`.
//!
//! Inspired by: Pages (Apple, 2005), Word 2013's page modes, LibreOffice's
//! book view (FLOSS).

use crate::looks::{keep, now_text};
use crate::quillpaper::Zoom;
use crate::quillwin::{h, w, INK, LH};
use crate::shellbar::{mix, tint};
use crate::{tr, Txt};
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
use neo_gfx::Canvas;
use neo_rt::println;

fn has(word: &str) -> bool {
    now_text(b"quillpaper").split_whitespace().any(|x| x.eq_ignore_ascii_case(word))
}

/// 0 white, 1 cream, 2 night.
pub fn paper() -> u8 {
    if has("night") {
        2
    } else {
        has("cream") as u8
    }
}
pub fn night() -> bool {
    paper() == 2
}
fn dark() -> bool {
    has("dark") || night()
}
/// Pages beside each other when the window has the room.
pub fn side() -> bool {
    !has("single")
}
/// The shadow goes with the effects: with them off there is none.
fn shadow() -> bool {
    !has("noshadow") && !now_text(b"effects").trim().eq_ignore_ascii_case("off")
}

/// For Prefs: the paper, a dark desk, side by side, the shadow.
pub fn bits() -> u64 {
    paper() as u64 | (has("dark") as u64) << 2 | (side() as u64) << 3 | (!has("noshadow") as u64) << 4
}

pub fn desk() -> u32 {
    if dark() {
        0x2B2D31
    } else {
        mix(0x000000, tint().row, 2)
    }
}

/// The edge of the paper, and its soft shadow: rings that grow paler.
pub fn edge(c: &Canvas, (x, y, pw, ph): (i32, i32, i32, i32)) {
    if shadow() {
        for k in 1..7 {
            let v = (if dark() { 130 } else { 205 }) + k as u32 * 8;
            let (x, y, pw, ph) = (x - k, y - k + 2, pw + 2 * k, ph + 2 * k);
            let rgb = (v, v, v);
            c.tint((x, y, pw, 1), rgb);
            c.tint((x, y + ph - 1, pw, 1), rgb);
            c.tint((x, y + 1, 1, ph - 2), rgb);
            c.tint((x + pw - 1, y + 1, 1, ph - 2), rgb);
        }
        c.tint((x, y + ph, pw, 2), (200, 200, 200));
    } else {
        c.frame(x - 1, y - 1, pw + 2, ph + 2, 0xB8B4AA);
    }
}

/// Width of the slider with its two signs, left of the percent.
const LONG: i32 = 112;
fn slider() -> (i32, i32) {
    (w() - 116 - LONG, h() - LH - 6)
}
/// Where the status line's words have to end.
pub fn words_end() -> i32 {
    slider().0 - 6
}

/// 25 to 100 % on the left half, 100 to 400 % on the right one.
fn at(z: i32) -> i32 {
    let half = (LONG - 40) / 2;
    if z <= 100 {
        (z.max(25) - 25) * half / 75
    } else {
        half + (z.min(400) - 100) * half / 300
    }
}

pub fn draw_slider(c: &Canvas, z: i32) {
    let (x, y) = slider();
    let t = tint();
    let mid = y + 11;
    c.rect(x + 4, mid, 9, 2, INK);
    c.rect(x + LONG - 13, mid, 9, 2, INK);
    c.rect(x + LONG - 9 - 1, mid - 3, 2, 8, INK);
    c.rect(x + 20, mid, LONG - 40, 2, 0x9A968C);
    c.rect(x + 20 + (LONG - 40) / 2, mid - 3, 1, 8, 0x9A968C);
    c.rect(x + 20 + at(z) - 3, mid - 6, 7, 14, t.accent);
}

/// What a click at `x`, `y` asks of the zoom.
pub enum Pull {
    Step(bool),
    To(i32),
}

pub fn pull(x: i32, y: i32, held: bool) -> Option<Pull> {
    let (x0, y0) = slider();
    if !held && !(y >= y0 && (x0..x0 + LONG).contains(&x)) {
        return None;
    }
    let at = x - x0;
    if !held && at < 17 {
        return Some(Pull::Step(false));
    }
    if !held && at > LONG - 17 {
        return Some(Pull::Step(true));
    }
    let half = (LONG - 40) / 2;
    let at = (at - 20).clamp(0, 2 * half);
    let z = if at <= half { 25 + at * 75 / half } else { 100 + (at - half) * 300 / half };
    // Onto fives, and onto 100 when it is near.
    Some(Pull::To(if (at - half).abs() < 3 { 100 } else { (z + 2) / 5 * 5 }))
}

/// The zoom asked for with `QUILL ZOOM`, once for each time it changes.
static ASKED: AtomicI32 = AtomicI32::new(0);

/// A window opens: what was asked for holds again.
pub fn fresh() {
    ASKED.store(0, Relaxed);
}

pub fn asked() -> Option<Zoom> {
    let word = now_text(b"quillzoom").trim();
    let (code, zoom) = match word.parse::<i32>() {
        Ok(z) => (z, Zoom::Percent(z)),
        _ if word.eq_ignore_ascii_case("width") => (1, Zoom::Width),
        _ if word.eq_ignore_ascii_case("whole") => (2, Zoom::Whole),
        _ if word.eq_ignore_ascii_case("pair") => (3, Zoom::Pair),
        _ => return None,
    };
    (ASKED.swap(code, Relaxed) != code).then_some(zoom)
}

/// `QUILL ZOOM 120|WIDTH|WHOLE|PAIR`.
pub fn zoom_dos(rest: &str) {
    let t = rest.trim().trim_end_matches('%').trim();
    let is = |l: &[&str]| l.iter().any(|x| t.eq_ignore_ascii_case(x));
    let to = if is(&["width", "sirina"]) {
        "width"
    } else if is(&["whole", "cela"]) {
        "whole"
    } else if is(&["pair", "dve"]) {
        "pair"
    } else if t.parse::<i32>().is_ok_and(|z| (20..=400).contains(&z)) {
        t
    } else if t.is_empty() {
        let now = now_text(b"quillzoom").trim();
        println!("{} {}", tr("Veličina strane:", "Zoom of the page:"), if now.is_empty() { "100" } else { now });
        return;
    } else {
        println!("QUILL ZOOM 20..400|WIDTH|WHOLE|PAIR");
        crate::scripts::set_rc(10);
        return;
    };
    keep("quillzoom", to);
}

/// `QUILL PAPER WHITE|CREAM|NIGHT`, `DESK LIGHT|DARK`, `SHADOW`, `SIDE`.
pub fn paper_dos(rest: &str) {
    let (mut sheet, mut dim, mut soft, mut pair) = (paper(), has("dark"), !has("noshadow"), side());
    let mut words = rest.split_whitespace();
    while let Some(word) = words.next() {
        let is = |w: &str, l: &[&str]| l.iter().any(|x| w.eq_ignore_ascii_case(x));
        let mut yes = || match words.next().unwrap_or("") {
            v if is(v, &["on", "da", "dark", "taman"]) => Some(true),
            v if is(v, &["off", "ne", "light", "svetao"]) => Some(false),
            _ => None,
        };
        let done = if is(word, &["white", "beli"]) {
            sheet = 0;
            true
        } else if is(word, &["cream", "krem"]) {
            sheet = 1;
            true
        } else if is(word, &["night", "noc"]) {
            sheet = 2;
            true
        } else {
            let what = if is(word, &["desk", "sto"]) {
                Some(&mut dim)
            } else if is(word, &["shadow", "senka"]) {
                Some(&mut soft)
            } else if is(word, &["side", "pored"]) {
                Some(&mut pair)
            } else {
                None
            };
            match (what, yes()) {
                (Some(to), Some(v)) => {
                    *to = v;
                    true
                }
                _ => false,
            }
        };
        if !done {
            println!("QUILL PAPER WHITE|CREAM|NIGHT, DESK LIGHT|DARK, SHADOW ON|OFF, SIDE ON|OFF");
            crate::scripts::set_rc(10);
            return;
        }
    }
    let mut t = Txt::new();
    t.push(["white", "cream", "night"][sheet as usize % 3]);
    for (on, name) in [(dim, " dark"), (!soft, " noshadow"), (!pair, " single")] {
        t.push(if on { name } else { "" });
    }
    if !rest.trim().is_empty() {
        keep("quillpaper", t.as_str());
    }
    let say = |on: bool| if on { tr("da", "yes") } else { tr("ne", "no") };
    println!(
        "{} {}, {} {}, {} {}, {} {}",
        tr("Papir:", "Paper:"),
        [tr("beli", "white"), tr("krem", "cream"), tr("noćni", "night")][sheet as usize % 3],
        tr("taman sto:", "dark desk:"),
        say(dim),
        tr("senka:", "shadow:"),
        say(soft),
        tr("strane jedna pored druge:", "pages side by side:"),
        say(pair)
    );
}
