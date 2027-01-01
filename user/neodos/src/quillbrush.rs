//! See a look on the text before choosing it, and paint one place's look
//! onto another (step 1681).
//!
//! End user: with a list of fonts, sizes, colours or styles open, the
//! marked words already look like the row under the pointer or the arrows;
//! leave it or press Esc and nothing has happened. The brush button takes
//! the look where the cursor is; what you mark next gets it. Press it twice
//! and it stays until Esc.
//! Power user: `QUILL PREVIEW ON|OFF`, `QUILL BRUSH <file> <from> <to>`
//! (paragraph numbers, `12-18` too), `ENVARC:quillpreview`, *brush* in
//! `QUILL KEYS` and macros, F9 x.
//!
//! A look that is tried is a real change of the text, in the room of the
//! changes after the ones that can be undone or done again, and is taken
//! back in the same way: neither list loses a step.
//!
//! Inspired by: Word 2007's live preview and its Format Painter (1997).

use crate::quilldo::Marked;
use crate::quilldress::{Panel, What};
use crate::quillpage::{Dress, Env, Page};
use crate::quillwin::tr_static;
use crate::quillwin::{Aside, Doc};
use crate::{tr, Shell, Txt};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use neo_page::rich::{self, Attrs};
use neo_page::{What as Is, COLOR};
use neo_rt::println;

/// More marked text than this is not tried on: it would not keep up.
const MOST: usize = 64 << 10;

pub fn wanted() -> bool {
    !crate::looks::now_text(b"quillpreview").trim().eq_ignore_ascii_case("off")
}

/// A look on the text that nobody chose yet.
pub struct Preview {
    on: Option<(Aside, Option<usize>, Option<Dress>)>,
    /// What the panel shows: it is tried once, not on every turn.
    shown: Option<u32>,
}

impl Preview {
    pub const fn new() -> Preview {
        Preview { on: None, shown: None }
    }

    pub fn is_on(&self) -> bool {
        self.on.is_some()
    }

    /// The text is as it was. True when something was on it.
    pub fn off(&mut self, page: &mut Page, doc: &mut Doc, anchor: &mut Option<usize>) -> bool {
        self.shown = None;
        let Some((aside, was, wait)) = self.on.take() else { return false };
        doc.put_back(aside);
        (*anchor, page.wait) = (was, wait);
        page.moved();
        true
    }

    /// Tries the row the panel is on; true when the text looks different.
    pub fn show(&mut self, page: &mut Page, doc: &mut Doc, e: Env, p: &Panel, anchor: &mut Option<usize>) -> bool {
        let want = if wanted() { p.tries() } else { None };
        if want == self.shown {
            return false;
        }
        let mut new = self.off(page, doc, anchor);
        let Some(k) = want else { return new };
        self.shown = want;
        let sel = anchor.map(|a| (a.min(doc.at), a.max(doc.at))).filter(|(a, b)| a < b);
        let small = sel.is_some_and(|(a, b)| b - a <= MOST);
        if small || sel.is_none() && p.what == What::Styles {
            let (was, wait) = (*anchor, page.wait);
            if let Some(aside) = doc.aside() {
                if let crate::quilldo::Did::Text(Some((s, e))) = crate::quilldo::panel(page, doc, e, p, Some(k), sel) {
                    (*anchor, doc.at) = (Some(s), e);
                }
                self.on = Some((aside, was, wait));
                new = true;
            }
        }
        new
    }
}

/// The look taken from one place: its letters and, when a whole paragraph
/// was meant, the paragraph.
#[derive(Clone, Copy)]
struct Look {
    dress: Dress,
    /// As `quillpage::MARKS`: bold, italics, code, struck.
    marks: [bool; 4],
    block: Option<(Is, Attrs<'static>)>,
}

/// Whether the brush holds a look, for the button's picture.
static HELD: AtomicBool = AtomicBool::new(false);
pub fn held() -> bool {
    HELD.load(Relaxed)
}

#[derive(Default)]
pub struct Brush {
    look: Option<Look>,
    /// Stays after it was used.
    stays: bool,
    /// What it painted last, or came from: not painted again.
    last: Marked,
}

fn take(page: &Page, doc: &Doc, sel: Marked) -> Look {
    let t = doc.text();
    // The first marked letter; with only a cursor, the letter before it.
    let at = sel.map_or(doc.at, |(s, _)| s + t[s..].chars().next().map_or(0, char::len_utf8));
    let b = doc.big.block(t, at);
    let l = neo_page::look_in(t, page.kind, &b, at);
    let mut font = Txt::new();
    font.push(l.font_name(t));
    let own = neo_page::attrs(t, page.kind, &b);
    let what = match b.what {
        Is::Item { depth, number, tick } => Some(Is::Item { depth, number: number.min(1), tick: tick.min(1) }),
        Is::Para | Is::Head(_) | Is::Quote => Some(b.what),
        _ => None,
    };
    Look {
        dress: Dress {
            font: Some(font).filter(|f| !f.as_str().is_empty()),
            size: Some(l.half).filter(|h| *h > 0),
            color: Some(l.color & 0xFF_FFFF).filter(|_| l.color & COLOR != 0),
            mark: Some(l.mark & 0xFF_FFFF).filter(|_| l.mark & COLOR != 0),
            under: Some(true).filter(|_| l.under),
            raise: Some(l.raise).filter(|r| *r != 0),
        },
        marks: [l.bold, l.italic, l.code, l.strike],
        block: what.filter(|_| sel.is_none()).map(|w| {
            let a = Attrs { style: own.style, ..crate::quilldo::plain(&own) };
            (w, a)
        }),
    }
}

/// Puts the look on the marked words, or on the word or paragraph the
/// cursor is in.
fn paint(l: &Look, page: &mut Page, doc: &mut Doc, sel: Marked) -> Marked {
    let word = if l.block.is_some() { None } else { page.word(doc) };
    let part = match (sel, l.block) {
        (Some(_), _) => sel,
        (None, Some(_)) => Some(page.block(doc).inner).filter(|(s, e)| s < e),
        _ => word,
    };
    let mut done = part.and_then(|p| page.repaint(doc, &l.dress, &l.marks, p));
    if let Some((what, attrs)) = l.block {
        let (s, e) = done.unwrap_or((doc.at, doc.at));
        let tail = doc.n - e;
        page.blocks(doc, (s, e), what);
        let e = doc.n - tail.min(doc.n);
        let s = if s == doc.n - tail { e } else { s.min(e) };
        page.block_attrs(doc, Some((s, e)), &|a| {
            let page = a.page;
            *a = Attrs { page, ..attrs };
        });
        doc.at = doc.n - tail.min(doc.n);
        done = None;
    }
    done.filter(|_| sel.is_some())
}

impl Brush {
    pub fn holds(&self) -> bool {
        self.look.is_some()
    }

    /// The button: takes the look, paints what is marked since, stays, or
    /// is put down. What to say, and whether the text changed.
    pub fn press(&mut self, page: &mut Page, doc: &mut Doc, anchor: &mut Option<usize>) -> (&'static str, bool) {
        let sel = anchor.map(|a| (a.min(doc.at), a.max(doc.at))).filter(|(a, b)| a < b);
        if self.look.is_none() {
            HELD.store(true, Relaxed);
            *self = Brush { look: Some(take(page, doc, sel)), stays: false, last: sel };
            return (
                tr_static(
                    "Četkica ima izgled: označi tekst koji ga dobija. Još jednom: ostaje. Esc: kraj.",
                    "The brush has the look: mark the text that gets it. Once more: it stays. Esc: done.",
                ),
                false,
            );
        }
        if sel.is_some() && sel != self.last {
            return ("", self.used(page, doc, anchor));
        }
        if !self.stays {
            self.stays = true;
            return (tr_static("Četkica ostaje do Esc.", "The brush stays until Esc."), false);
        }
        self.down();
        (tr_static("Četkica je spuštena.", "The brush is put down."), false)
    }

    pub fn down(&mut self) -> bool {
        HELD.store(false, Relaxed);
        core::mem::take(self).look.is_some()
    }

    /// The mouse or the button marked a place: it gets the look.
    pub fn used(&mut self, page: &mut Page, doc: &mut Doc, anchor: &mut Option<usize>) -> bool {
        let sel = anchor.map(|a| (a.min(doc.at), a.max(doc.at))).filter(|(a, b)| a < b);
        let Some(l) = self.look else { return false };
        doc.step();
        self.last = paint(&l, page, doc, sel);
        *anchor = self.last.map(|(s, _)| s);
        if let Some((_, e)) = self.last {
            doc.at = e;
        }
        if !self.stays {
            self.down();
        }
        page.moved();
        true
    }
}

/// The places of paragraph `n` (from 1): blocks with words in them.
fn paragraph(t: &str, kind: neo_page::Kind, n: usize) -> Option<(usize, usize)> {
    let (mut k, mut at) = (0, None);
    neo_page::blocks(t, kind, &mut |b| {
        if b.inner.0 < b.inner.1 && !b.what.is_object() && b.what != Is::Code {
            k += 1;
            if k == n {
                at = Some(b.inner);
            }
        }
    });
    at
}

/// `QUILL PREVIEW` and `QUILL BRUSH` in Neo DOS.
pub fn preview_dos(rest: &str) {
    let w = rest.trim();
    let is = |a: &str, b: &str| w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b);
    if is("on", "da") || is("off", "ne") {
        crate::looks::keep("quillpreview", if is("on", "da") { "on" } else { "off" });
    } else if !w.is_empty() {
        println!("QUILL PREVIEW ON|OFF");
        return crate::scripts::set_rc(10);
    }
    println!(
        "{} {}",
        tr("Izgled na tekstu pre izbora:", "A look on the text before it is chosen:"),
        if wanted() { tr("uključen", "on") } else { tr("isključen", "off") }
    );
}

pub fn brush_dos(shell: &Shell, rest: &str) {
    let mut w = rest.split_whitespace();
    let (file, from, to) = (w.next(), w.next().and_then(|x| x.parse().ok()), w.next());
    let to = to.and_then(|x| match x.split_once('-') {
        Some((a, b)) => Some((a.parse().ok()?, b.parse().ok()?)),
        None => x.parse::<usize>().ok().map(|a| (a, a)),
    });
    let (Some(file), Some(from), Some((a, b))) = (file, from, to) else {
        println!("QUILL BRUSH <{}> 2 5-7", tr("fajl", "file"));
        println!(
            "{}",
            tr("Izgled 2. pasusa dobijaju pasusi 5 do 7.", "Paragraphs 5 to 7 get the look of the 2nd one.")
        );
        return crate::scripts::set_rc(10);
    };
    let (mut done, mut none) = (0, false);
    crate::quillcmd::change(shell, file, |t| {
        let kind = t.kind;
        let Some(p) = paragraph(t.text(), kind, from) else {
            none = true;
            return false;
        };
        // The look as attributes, its words kept outside the text.
        let mut line = Txt::new();
        let (what, font, letters) = {
            let text = t.text();
            let mut b = None;
            neo_page::blocks(text, kind, &mut |x| {
                if x.inner == p {
                    b = Some(*x);
                }
            });
            let Some(b) = b else { return false };
            neo_page::attrs(text, kind, &b).write(&mut |s| line.push(s));
            let first = text[p.0..].chars().next().map_or(0, char::len_utf8);
            let l = neo_page::look_in(text, kind, &b, p.0 + first);
            let mut font = Txt::new();
            font.push(l.font_name(text));
            (b.what, font, l)
        };
        // From the last one, so the numbers before stay true.
        for n in (a..=b.min(a + 999)).rev().filter(|n| *n != from) {
            let Some((s, e)) = paragraph(t.text(), kind, n) else { continue };
            let some = |c: u32| Some(c & 0xFF_FFFF).filter(|_| c & COLOR != 0);
            let heads = matches!(what, Is::Head(_));
            let set = Attrs {
                font: Some(font.as_str()).filter(|f| !f.is_empty()),
                size: Some(letters.half).filter(|h| *h > 0),
                color: some(letters.color),
                mark: some(letters.mark),
                bold: Some(true).filter(|_| letters.bold && !heads),
                italic: Some(true).filter(|_| letters.italic),
                under: Some(true).filter(|_| letters.under),
                raise: Some(letters.raise).filter(|r| *r != 0),
                ..Attrs::default()
            };
            let Some((s, _)) = t.restyle(s, e, &set, true) else { continue };
            if matches!(what, Is::Para | Is::Head(_) | Is::Quote | Is::Item { .. }) {
                t.at = s;
                t.set_blocks_to(s, s, what);
            }
            let new = rich::Attrs::parse(line.as_str()).map(|a| Attrs { style: a.style, ..crate::quilldo::plain(&a) });
            if let (Some((s, _)), Some(new)) = (paragraph(t.text(), kind, n), new) {
                t.set_attrs(s, s, &|x| *x = Attrs { page: x.page, ..new });
            }
            done += 1;
        }
        done > 0
    });
    if none {
        println!("{}: {} {}", file, tr("nema pasusa", "there is no paragraph"), from);
        crate::scripts::set_rc(10);
    } else if done > 0 {
        println!("{}: {} {}", file, tr("pasusa sa novim izgledom:", "paragraphs with the new look:"), done);
    }
}
