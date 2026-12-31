//! The manual inside a program's window (step 734 in the window, round
//! 42): F2, or Help › Manual for this program on the menu bar, opens the
//! program's chapter over the window, wrapped to its width; the up and
//! down arrows and Space move through it, F2 or Esc closes it. Quill and
//! NeoFilm use it, with the same text as `MANUAL QUILL` and `MANUAL FILM`.
//!
//! End user: the manual is one key away while working. Power user: the
//! chapter is the same text as in Neo DOS and docs/manual, so the three
//! never differ.
//!
//! Inspired by: Amiga Guide's help inside programs (Commodore, 1990),
//! Apple Help Viewer (Mac OS 8.5, 1998).

use crate::tr;
use neo_gfx::Canvas;

pub type Pair = (&'static str, &'static str);

/// One chapter: its title and its sections (a heading and paragraphs).
pub struct Chapter {
    pub title: Pair,
    pub sections: &'static [(Pair, &'static [Pair])],
}

/// The colours: back, panel, accent, ink, muted.
pub type Colours = (u32, u32, u32, u32, u32);

const LH: i32 = 16;

/// One wrapped line: a heading or a piece of a paragraph.
#[derive(Clone, Copy)]
enum Line<'a> {
    Head(&'a str),
    Text(&'a str, bool),
    Gap,
}

/// The Serbian or the English text (a chapter's lines are longer than a
/// `Txt`, so they are not copied).
fn pick(p: &Pair) -> &'static str {
    if crate::dos_lang() >= 2 {
        p.0
    } else {
        p.1
    }
}

/// Calls `f` for each wrapped line of the chapter, `cols` letters wide.
fn lines(ch: &Chapter, cols: usize, mut f: impl FnMut(Line<'static>)) {
    for (head, paras) in ch.sections.iter() {
        f(Line::Head(pick(head)));
        for p in paras.iter() {
            let text = pick(p);
            let mut first = true;
            wrapped(text, cols, |l| {
                f(Line::Text(l, first));
                first = false;
            });
        }
        f(Line::Gap);
    }
    // Step 1434: every program's manual ends with the way to its lesson.
    if !ch.title.1.starts_with("Lesson") {
        f(Line::Text(pick(&LESSON), true));
    }
}

const LESSON: Pair =
    ("Lekcija uz program: Pomoć › Učenje › Lekcije….", "A lesson beside the program: Help › Learning › Lessons….");

/// Cuts `text` into lines of at most `cols` letters, at spaces.
pub fn wrapped(text: &'static str, cols: usize, mut f: impl FnMut(&'static str)) {
    let mut rest = text;
    while !rest.is_empty() {
        // Cut at the last space that fits, by letters, not bytes.
        let mut cut = rest.len();
        let mut last_space = None;
        for (n, (i, c)) in rest.char_indices().enumerate() {
            if n == cols {
                cut = last_space.unwrap_or(i);
                break;
            }
            if c == ' ' {
                last_space = Some(i);
            }
        }
        f(&rest[..cut]);
        rest = rest[cut..].trim_start();
    }
}

/// Draws the chapter from wrapped line `top` over a `w` x `h` window and
/// gives `top` back, kept inside the chapter.
pub fn draw(c: &Canvas, w: i32, h: i32, ch: &Chapter, top: usize, col: Colours) -> usize {
    let (back, panel, accent, ink, muted) = col;
    let (x, y, bw, bh) = (24, 20, w - 48, h - 40);
    let cols = ((bw - 36) / 8).max(20) as usize;
    let mut total: usize = 0;
    lines(ch, cols, |_| total += 1);
    let shown = ((bh - 56) / LH).max(1) as usize;
    let top = top.min(total.saturating_sub(shown));
    c.rect(x + 4, y + 4, bw, bh, 0x000000);
    c.rect(x, y, bw, bh, panel);
    c.frame(x, y, bw, bh, accent);
    c.text(x + 12, y + 10, tr(ch.title.0, ch.title.1).as_str(), 1, accent);
    let mut k = 0;
    let mut row = 0;
    lines(ch, cols, |l| {
        if k >= top && row < shown {
            let ly = y + 32 + row as i32 * LH;
            match l {
                Line::Head(t) => {
                    c.rect(x + 8, ly - 1, bw - 16, LH, back);
                    c.text(x + 12, ly, t, 1, accent);
                }
                Line::Text(t, first) => {
                    if first {
                        c.rect(x + 14, ly + 6, 4, 4, muted);
                    }
                    c.text(x + 24, ly, t, 1, ink);
                }
                Line::Gap => {}
            }
            row += 1;
        }
        k += 1;
    });
    let mut foot = crate::Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut foot,
        format_args!(
            "{} {}-{} / {}",
            tr("Gore, dole, Razmak: dalje; F2 ili Esc zatvara.", "Up, down, Space: on; F2 or Esc closes.").as_str(),
            top + 1,
            (top + shown).min(total),
            total
        ),
    );
    c.text(x + 12, y + bh - 20, foot.as_str(), 1, muted);
    top
}

/// How far Space moves: one window of lines, less two.
pub fn page(h: i32) -> usize {
    (((h - 40 - 56) / LH).max(3) - 2) as usize
}
