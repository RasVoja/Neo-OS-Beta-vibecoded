//! Show codes in Quill (step 1661): a strip under the page where each
//! thing that makes the words look as they do is a tag among them, as
//! `Bold`, `Centre` or `Size 16`. A tag taken away takes its look with it
//! and leaves the words; a tag can be changed from there too. The tags are
//! the document's extended Markdown (`neo-page.library`, `codes`), so
//! nothing can hide.
//!
//! End user: right click › *Show codes*, or Alt+F3; click a tag, then
//! Delete or Enter. Power user: `QUILL CODES ON|OFF`, `QUILL CODES <file>`
//! prints them, `QUILLCODES 1` in Neo BASIC.
//!
//! Inspired by: Reveal Codes in WordPerfect 5.1 (DOS, 1989).

use crate::looks::now_text;
use crate::quilldress::Panel;
use crate::quillpage::{Ask, Env, Page};
use crate::quillwin::{h, w, Doc, ACCENT, BAR, INK, LH, MUTED};
use crate::{tr, Txt};
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
use neo_gfx::Canvas;
use neo_page::codes::{self, Bit, Code, Tag};
use neo_page::{Block, Kind, Letter, Mark, What};
use neo_rt::println;

const HEAD: i32 = 18;
const ROW: i32 = 18;
const X0: i32 = 10;
const PAPER: u32 = 0xF4F2EC;

/// How tall the strip is now; 0 while it is closed. The page's view ends
/// above it.
static TALL: AtomicI32 = AtomicI32::new(0);
pub fn tall() -> i32 {
    TALL.load(Relaxed)
}
fn rows() -> i32 {
    if h() < 620 {
        4
    } else {
        6
    }
}

/// `ENVARC:quillcodes`: the strip is open when Quill opens.
pub fn wanted() -> bool {
    ["on", "1", "da", "uklj", "yes"].iter().any(|x| now_text(b"quillcodes").trim().eq_ignore_ascii_case(x))
}

/// `QUILL CODES ON|OFF`; false when the word is another one.
pub fn setting(word: &str) -> bool {
    let is = |all: &[&str]| all.iter().any(|x| word.eq_ignore_ascii_case(x));
    if is(&["on", "1", "da", "uklj", "ukljuci"]) {
        crate::looks::keep("quillcodes", "on");
    } else if is(&["off", "0", "ne", "isklj", "iskljuci"]) {
        crate::looks::keep("quillcodes", "off");
    } else if !word.is_empty() {
        return false;
    }
    println!(
        "{} {}",
        tr("Pero, prikaz oznaka (QUILL CODES ON|OFF):", "Quill, show codes (QUILL CODES ON|OFF):"),
        if wanted() { tr("uključen", "on") } else { tr("isključen", "off") }
    );
    true
}

/// An attribute's name: its key, SR, EN.
const NAMES: [(&str, &str, &str); 28] = [
    (".left", "Levo", "Left"),
    (".center", "Sredina", "Centre"),
    (".right", "Desno", "Right"),
    (".justify", "Obostrano", "Justified"),
    (".b", "Podebljano", "Bold"),
    (".nob", "Nije podebljano", "Not bold"),
    (".i", "Kurziv", "Italics"),
    (".noi", "Nije kurziv", "Not italics"),
    (".u", "Podvučeno", "Underlined"),
    (".sup", "Izložilac", "Superscript"),
    (".sub", "Indeks", "Subscript"),
    (".newpage", "Nova strana", "New page"),
    (".besideleft", "Slika levo", "Picture left"),
    (".besideright", "Slika desno", "Picture right"),
    (".noborder", "Bez linija", "No lines"),
    (".light", "Tanke linije", "Light lines"),
    (".border", "Sve linije", "All lines"),
    ("font", "Font", "Font"),
    ("size", "Veličina", "Size"),
    ("color", "Boja", "Colour"),
    ("mark", "Marker", "Marker"),
    ("line", "Prored", "Line spacing"),
    ("before", "Razmak pre", "Space before"),
    ("after", "Razmak posle", "Space after"),
    ("first", "Prvi red", "First line"),
    ("tabs", "Tabulatori", "Tab stops"),
    ("width", "Širina", "Width"),
    ("cols", "Kolone", "Columns"),
];

/// What a tag says; the colour it stands for goes to `shade`.
fn label(t: &str, c: &Code, shade: &mut Option<u32>) -> Txt {
    let mut o = Txt::new();
    let say = |k: &str| NAMES.iter().find(|n| n.0 == k).map(|n| tr(n.1, n.2));
    let number = |o: &mut Txt, n: u32| {
        let _ = core::fmt::Write::write_fmt(o, format_args!(" {n}"));
    };
    match c.tag {
        Tag::Style(k) | Tag::Object(k) => {
            o = match k {
                What::Head(_) => tr("Naslov", "Heading"),
                What::Item { .. } => tr("Stavka", "Item"),
                What::Quote => tr("Citat", "Quote"),
                What::Code => tr("Kôd", "Code"),
                What::Cell { .. } => tr("Ćelija", "Cell"),
                What::Rule => tr("Linija", "Line"),
                What::Picture => tr("Slika", "Picture"),
                What::Box => tr("Sivi okvir", "Grey box"),
                What::Para | What::Empty => tr("Tekst", "Text"),
            };
            match k {
                What::Head(n) => number(&mut o, n as u32),
                What::Item { number: n, .. } if n > 0 => number(&mut o, n as u32),
                What::Item { tick, .. } if tick > 0 => o.push(if tick > 1 { " [x]" } else { " [ ]" }),
                What::Cell { row, col, .. } => {
                    number(&mut o, row as u32 + 1);
                    o.push(",");
                    number(&mut o, col as u32 + 1);
                }
                _ => {}
            }
        }
        Tag::Mark(m, _) => {
            o = match m {
                Mark::Bold => tr("Podebljano", "Bold"),
                Mark::Italic => tr("Kurziv", "Italics"),
                Mark::Code => tr("Kôd", "Code"),
                Mark::Strike => tr("Precrtano", "Struck"),
                _ => tr("Link", "Link"),
            }
        }
        Tag::Para | Tag::Span(_) => {
            let word = t.get(c.own.0..c.own.1).unwrap_or("");
            let (key, value) = word.split_once('=').unwrap_or((word, ""));
            match say(key) {
                Some(n) => o = n,
                // The indents share their keys with nothing above.
                None if key == "left" => o = tr("Uvlaka levo", "Left indent"),
                None if key == "right" => o = tr("Uvlaka desno", "Right indent"),
                None => match neo_page::rich::Style::from_key(key.trim_start_matches('.')) {
                    Some(s) => {
                        o = tr("Stil ", "Style ");
                        o.push(crate::quillstyle::name(s).as_str());
                    }
                    None => o.push(key),
                },
            }
            let value = value.trim_matches('"');
            match value.strip_prefix('#').and_then(|v| u32::from_str_radix(v, 16).ok()) {
                Some(v) => *shade = Some(v),
                None if !value.is_empty() => {
                    o.push(" ");
                    value.chars().take(28).for_each(|ch| o.push(ch.encode_utf8(&mut [0; 4])));
                }
                None => {}
            }
        }
    }
    o
}

/// Begins, ends, or stands by itself.
fn side(c: &Code) -> i32 {
    match c.tag {
        Tag::Mark(_, on) | Tag::Span(on) => on as i32 * 2 - 1,
        _ => 0,
    }
}

fn fill(c: &Code) -> u32 {
    match c.tag {
        Tag::Style(_) => ACCENT,
        Tag::Object(_) => 0x6B4FA0,
        Tag::Para => 0x2E7D4F,
        Tag::Span(_) => 0x9A5B12,
        Tag::Mark(..) => 0xA33A4E,
    }
}

#[derive(Clone, Copy)]
enum Item {
    Code(Code),
    Letter(Letter),
    /// The paragraph's end.
    End,
}

/// What a click in the strip met.
pub enum Hit {
    Close,
    Nothing,
    At(usize),
    Code(Code),
}

/// The strip: whether it is open, whether the arrows walk its tags, and
/// the tag they are on.
pub struct Reveal {
    pub open: bool,
    pub focus: bool,
    pick: Option<Code>,
    /// The first row seen.
    first: i32,
}

fn walk(doc: &Doc, r: (usize, usize), f: &mut dyn FnMut(&Block, Item)) {
    let (t, kind) = (doc.text(), doc.big.kind);
    neo_page::blocks_in(t, kind, r, &mut |b| {
        codes::codes(t, kind, b, &mut |x| {
            f(
                b,
                match x {
                    Bit::Code(c) => Item::Code(c),
                    Bit::Letter(l) => Item::Letter(l),
                },
            )
        });
        f(b, Item::End);
    });
}

/// The paragraphs around the cursor in rows: row, x, width, what.
fn lay(doc: &Doc, f: &mut dyn FnMut(i32, i32, i32, &Block, Item)) {
    let r = doc.big.parts.borrow().around(doc.text(), doc.at, doc.at);
    let (mut row, mut x) = (0, X0);
    walk(doc, r, &mut |b, i| {
        let wide = match &i {
            Item::Code(c) => {
                let mut s = None;
                let n = label(doc.text(), c, &mut s).as_str().chars().count() as i32;
                n * 8 + 14 + if s.is_some() { 14 } else { 0 }
            }
            Item::Letter(l) if l.ch == '\t' => 32,
            _ => 8,
        };
        if x + wide > w() - X0 && x > X0 {
            (row, x) = (row + 1, X0);
        }
        f(row, x, wide, b, i);
        x += wide;
        if matches!(i, Item::End) || matches!(i, Item::Letter(l) if l.ch == '\n') {
            (row, x) = (row + 1, X0);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn tag(c: &Canvas, x: i32, y: i32, wide: i32, words: &str, shade: Option<u32>, k: i32, back: u32) {
    // One that begins points to its words, one that ends points back.
    let (a, z) = (if k < 0 { 7 } else { 1 }, if k > 0 { 7 } else { 1 });
    c.rect(x + a, y + 1, wide - a - z, ROW - 3, back);
    for r in 0..7 {
        let long = ROW - 3 - 2 * r;
        if k > 0 {
            c.rect(x + wide - 7 + r, y + 1 + r, 1, long, back);
        } else if k < 0 {
            c.rect(x + 6 - r, y + 1 + r, 1, long, back);
        }
    }
    let end = c.text(x + 7, y, words, 1, 0xFFFFFF);
    if let Some(s) = shade {
        c.rect(end + 3, y + 4, 10, 9, 0xFFFFFF);
        c.paint(end + 4, y + 5, 8, 7, s);
    }
}

impl Reveal {
    /// Stands in while the real one works on the page it is in.
    pub const NONE: Reveal = Reveal { open: false, focus: false, pick: None, first: 0 };

    pub fn new() -> Reveal {
        TALL.store(0, Relaxed);
        Reveal { open: wanted(), focus: false, pick: None, first: 0 }
    }

    /// Makes room for the strip; the marks view has none.
    pub fn fit(&self, on: bool) {
        TALL.store(if self.open && on { HEAD + rows() * ROW + 4 } else { 0 }, Relaxed);
    }

    /// Alt+F3: open, then the arrows on the tags, then closed.
    pub fn switch(&mut self, doc: &mut Doc) {
        if !self.open {
            (self.open, self.focus) = (true, true);
            crate::looks::keep("quillcodes", "on");
        } else if !self.focus {
            self.focus = true;
        } else {
            return self.close();
        }
        if self.on(doc).is_none() {
            self.go(doc, b'C');
        }
    }

    pub fn close(&mut self) {
        (self.open, self.focus) = (false, false);
        crate::looks::keep("quillcodes", "off");
    }

    /// The tag the arrows are on, while the cursor stands at it.
    fn on(&self, doc: &Doc) -> Option<Code> {
        self.pick.filter(|c| self.focus && c.at.min(doc.n) == doc.at)
    }

    pub fn choose(&mut self, doc: &mut Doc, c: Code) {
        (self.pick, self.focus) = (Some(c), true);
        doc.at = c.at.min(doc.n);
    }

    pub fn is_on(&self, doc: &Doc, c: &Code) -> bool {
        self.on(doc) == Some(*c)
    }

    /// Right and left (`C`, `D`) to the next tag; down and up (`B`, `A`)
    /// to one of another paragraph.
    pub fn go(&mut self, doc: &mut Doc, key: u8) {
        let on = matches!(key, b'C' | b'B');
        let pick = self.on(doc);
        let here = doc.big.block(doc.text(), doc.at).outer.0;
        let far = matches!(key, b'A' | b'B');
        let mut found: Option<Code> = None;
        {
            let parts = doc.big.parts.borrow();
            let k0 = parts.of(doc.at);
            let mut k = k0;
            loop {
                let mut past = false;
                walk(doc, parts.get(k), &mut |b, i| {
                    let Item::Code(c) = i else { return };
                    let reached = match pick {
                        _ if far && on => b.outer.0 > here,
                        _ if far => b.outer.0 >= here,
                        Some(p) if k == k0 => past || c == p,
                        _ if k == k0 => c.at >= doc.at,
                        _ => on,
                    };
                    if on {
                        // Right of a tag: not that tag itself.
                        if reached && found.is_none() && pick != Some(c) {
                            found = Some(c);
                        }
                    } else if !reached && !past {
                        found = Some(c);
                    }
                    past |= reached;
                });
                if found.is_some() || (if on { k + 1 >= parts.count() } else { k == 0 }) {
                    break;
                }
                k = if on { k + 1 } else { k - 1 };
            }
        }
        if let Some(c) = found {
            self.choose(doc, c);
        }
    }

    /// Takes the tag away; what to say when it stays.
    pub fn take(&mut self, page: &mut Page, doc: &mut Doc) -> &'static str {
        let Some(c) = self.on(doc) else {
            return crate::quillwin::tr_static("Strelicom izaberi oznaku.", "Pick a tag with the arrows.");
        };
        doc.step();
        let at = doc.at;
        self.pick = None;
        if page.change(doc, |t| t.uncode(c.own.0 - (at - t.at), c.tag)) {
            ""
        } else {
            crate::quillwin::tr_static("Ćelija ide samo sa celom tabelom.", "A cell goes only with its table.")
        }
    }

    /// Enter on the tag: the list or form that changes it opens, on the
    /// words it holds.
    pub fn change(
        &mut self,
        page: &mut Page,
        doc: &mut Doc,
        e: Env,
        anchor: &mut Option<usize>,
    ) -> Result<Option<Panel>, &'static str> {
        use crate::quillwin::tr_static as say;
        let Some(c) = self.on(doc) else {
            return Err(say("Strelicom izaberi oznaku.", "Pick a tag with the arrows."));
        };
        let (t, kind) = (doc.text(), doc.big.kind);
        let b = doc.big.block(t, c.at);
        let (s, z) = codes::covers(t, kind, &b, &c);
        let word = t.get(c.own.0..c.own.1).unwrap_or("");
        let key = match c.tag {
            Tag::Mark(Mark::Link, _) => {
                doc.at = s;
                page.moved();
                page.ask(doc, Ask::Link);
                return Ok(None);
            }
            Tag::Object(What::Picture) => b'p',
            Tag::Object(_) => return Err(say("Ovo se samo briše (Del).", "This one can only go (Del).")),
            Tag::Style(What::Cell { .. }) => b'm',
            Tag::Style(_) => b'a',
            Tag::Para => b'k',
            Tag::Span(_) if word.starts_with("font") => b'b',
            Tag::Span(_) if word.starts_with("size") => b'c',
            Tag::Span(_) if word.starts_with("color") => b'd',
            Tag::Span(_) if word.starts_with("mark") => b'e',
            _ => 0,
        };
        let words = matches!(c.tag, Tag::Mark(..) | Tag::Span(_));
        if words {
            (*anchor, doc.at) = (Some(s), z);
            page.moved();
        }
        if key != 0 && kind == Kind::Html {
            return Err(say("U HTML-u toga nema: sačuvaj kao .odt.", "Not in HTML: save as .odt."));
        }
        if key == 0 {
            return Err(say(
                "Reči su obeležene: dugme na traci ih menja.",
                "The words are marked: a button on the strip changes them.",
            ));
        }
        Ok(crate::quilldo::open(page, doc, e, key, words.then_some((s, z))))
    }

    /// What stands at `x`, `y` of the window.
    pub fn hit(&self, doc: &Doc, x: i32, y: i32) -> Hit {
        let top = h() - LH - 6 - tall();
        if y < top + HEAD {
            return if x > w() - 26 { Hit::Close } else { Hit::Nothing };
        }
        let row = self.first + (y - top - HEAD) / ROW;
        let mut found = Hit::Nothing;
        lay(doc, &mut |r, x0, wide, b, i| {
            if r != row || !matches!(found, Hit::Nothing | Hit::At(_)) || x < x0 && x0 > X0 {
                return;
            }
            found = match i {
                Item::Code(c) if x < x0 + wide => Hit::Code(c),
                Item::Code(c) => Hit::At(c.at),
                Item::Letter(l) => Hit::At(if x < x0 + wide / 2 { l.at } else { l.at + l.ch.len_utf8() }),
                Item::End if b.what.is_object() => Hit::At(b.outer.0),
                Item::End => Hit::At(b.inner.1),
            };
        });
        found
    }

    pub fn draw(&mut self, c: &Canvas, doc: &Doc) {
        if tall() == 0 {
            return;
        }
        let top = h() - LH - 6 - tall();
        let pick = self.on(doc);
        let (mut cur, mut last) = (None, 0);
        lay(doc, &mut |row, _, _, b, i| {
            last = row;
            let here = match (pick, i) {
                (Some(p), Item::Code(c)) => p == c,
                (Some(_), _) => false,
                (_, Item::Letter(l)) => l.at >= doc.at,
                (_, Item::End) => b.inner.1.max(b.outer.0) >= doc.at,
                _ => false,
            };
            if here && cur.is_none() {
                cur = Some(row);
            }
        });
        let n = rows();
        self.first = (cur.unwrap_or(last) - 1).min(last + 1 - n).max(0);
        c.rect(0, top, w(), tall(), PAPER);
        c.rect(0, top, w(), HEAD - 1, BAR);
        c.rect(0, top, w(), 1, 0xB8B4AA);
        let x = c.text(X0, top + 1, tr("Oznake", "Codes").as_str(), 1, INK);
        let hint = if self.focus {
            tr(
                "Del briše oznaku · Enter je menja · Esc: nazad u tekst",
                "Del removes the code · Enter changes it · Esc: back to the text",
            )
        } else {
            tr("klik na oznaku, pa Del ili Enter · Alt+F3", "click a code, then Del or Enter · Alt+F3")
        };
        c.text(x + 16, top + 1, hint.as_str(), 1, MUTED);
        c.text(w() - 18, top + 1, "×", 1, INK);
        let first = self.first;
        let mut caret = true;
        lay(doc, &mut |row, x, wide, b, i| {
            let y = top + HEAD + 2 + (row - first) * ROW;
            let seen = (first..first + n).contains(&row);
            let at = match i {
                Item::Code(k) if seen => {
                    let mut shade = None;
                    let words = label(doc.text(), &k, &mut shade);
                    let on = pick == Some(k);
                    tag(c, x, y, wide, words.as_str(), shade, side(&k), if on { INK } else { fill(&k) });
                    if on {
                        c.frame(x - 1, y - 1, wide + 2, ROW + 1, ACCENT);
                    }
                    return;
                }
                Item::Code(_) => return,
                Item::Letter(l) => {
                    if seen {
                        c.text(x, y, l.ch.encode_utf8(&mut [0; 4]), 1, INK);
                    }
                    l.at
                }
                Item::End => {
                    if seen {
                        // The paragraph sign.
                        c.rect(x + 1, y + 4, 3, 4, MUTED);
                        c.rect(x + 3, y + 3, 5, 1, MUTED);
                        c.rect(x + 4, y + 3, 1, 10, MUTED);
                        c.rect(x + 6, y + 3, 1, 10, MUTED);
                    }
                    b.inner.1.max(b.outer.0)
                }
            };
            if caret && pick.is_none() && at >= doc.at {
                caret = false;
                if seen {
                    c.rect(x - 1, y, 2, LH, ACCENT);
                }
            }
        });
    }
}

/// `QUILL CODES <file>`: the text with its codes, a row for a paragraph.
pub fn print(t: &str, kind: Kind) {
    neo_page::blocks(t, kind, &mut |b| {
        let mut line = Txt::new();
        neo_rt::print!("  ");
        codes::codes(t, kind, b, &mut |x| {
            match x {
                Bit::Letter(l) => line.push(l.ch.encode_utf8(&mut [0; 4])),
                Bit::Code(c) => {
                    let mut shade = None;
                    let words = label(t, &c, &mut shade);
                    line.push(if side(&c) < 0 { "[/" } else { "[" });
                    line.push(words.as_str());
                    if let Some(s) = shade {
                        let _ = core::fmt::Write::write_fmt(&mut line, format_args!(" #{s:06x}"));
                    }
                    line.push("]");
                }
            }
            if line.as_str().len() > 90 {
                neo_rt::print!("{}", line.as_str());
                line = Txt::new();
            }
        });
        println!("{}", line.as_str());
    });
}
