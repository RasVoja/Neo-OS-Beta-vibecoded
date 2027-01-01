//! Quill's tabs (step 1675): *File*, *Home*, *Insert*, *Page*, *Review*,
//! *View*, and *Mine* with what the user put there; under them the buttons
//! of that job. The frame is `shellbar.rs`, shared with other programs.
//!
//! End user: click a tab, click a button; the arrow at the right, or the
//! open tab again, folds the buttons away. The right button says what a
//! button is. Power user: `QUILL BAR TABS|STRIP|OFF|WORDS ON|OFF`,
//! `QUILL BAR ADD link` and `REMOVE link`, `ENVARC:quillbar`, `quillmine`;
//! F6 and the arrows walk it.
//!
//! Inspired by: the Microsoft Office Fluent ribbon (2007) and its simpler
//! form (2019), LibreOffice's Notebookbar (FLOSS, 2016).

use crate::quillkeys;
use crate::quillpage::Page;
use crate::quillpaper::Set;
use crate::quillwin::{tr_static, w, Doc};
use crate::shellbar::{self, small, tall, Bar, Hit, Item, Row, State, Tab};
use crate::{tr, Txt};
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
use neo_gfx::{Canvas, Pen};
use neo_page::rich::Align;
use neo_page::{What, COLOR};
use neo_rt::println;
use Row::{Low, Top};

const FILE: [Item; 10] = [
    tall("open", "Otvori", "Open"),
    tall("save", "Sačuvaj", "Save"),
    tall("saveas", "Kao…", "Save as…"),
    tall("start", "Nov", "New").group(),
    tall("print", "Izvoz i štampa", "Export, print").group(),
    tall("words", "Brojanje", "Counting"),
    tall("fonts", "Fontovi", "Fonts"),
    tall("tell", "Reci Peru", "Tell Quill").group(),
    tall("commands", "Sve komande", "All commands"),
    tall("help", "Pomoć", "Help"),
];
const HOME: [Item; 25] = [
    tall("paste", "Nalepi", "Paste"),
    small("cut", "Iseci, Ctrl+X", "Cut, Ctrl+X", Top, 24),
    small("copy", "Kopiraj, Ctrl+C", "Copy, Ctrl+C", Low, 24),
    small("brush", "Četkica: prenesi izgled (dvaput: ostaje)", "Brush: copy the look (twice: it stays)", Top, 24),
    small("style", "Stil pasusa (Tekst, Naslov…)", "The paragraph's style", Top, 96).group(),
    small("font", "Font", "The font", Top, 116),
    small("size", "Veličina slova", "The size of the letters", Top, 44),
    small("bold", "Podebljano", "Bold", Low, 26),
    small("italics", "Kurziv", "Italics", Low, 26),
    small("underline", "Podvučeno", "Underlined", Low, 26),
    small("strike", "Precrtano", "Struck out", Low, 26),
    small("super", "Izložilac", "Superscript", Low, 26),
    small("sub", "Indeks", "Subscript", Low, 26),
    small("colour", "Boja slova", "The colour of the letters", Low, 28),
    small("marker", "Marker", "The marker", Low, 28),
    small("plain", "Skini fontove i boje", "Take fonts and colours off", Low, 26),
    small("left", "Levo", "Left", Top, 26).group(),
    small("centre", "Sredina", "Centre", Top, 26),
    small("right", "Desno", "Right", Top, 26),
    small("justify", "Obe ivice", "Justified", Top, 26),
    small("bullets", "Lista sa tačkama", "A list with dots", Low, 26),
    small("numbers", "Lista sa brojevima", "A numbered list", Low, 26),
    small("paragraph", "Pasus: razmaci, uvlake, prored", "Paragraph: spaces, indents", Low, 26),
    tall("find", "Nađi", "Find").group(),
    tall("replace", "Zameni", "Replace"),
];
const INSERT: [Item; 9] = [
    tall("table", "Tabela", "Table"),
    tall("picture", "Slika", "Picture"),
    tall("chart", "Grafikon", "Chart"),
    tall("link", "Link", "Link").group(),
    tall("symbol", "Znak", "Symbol"),
    tall("phrase", "Gotov tekst", "Ready text"),
    tall("footnote", "Fusnota", "Footnote").group(),
    tall("contents", "Sadržaj", "Contents"),
    tall("newpage", "Nova strana", "New page").group(),
];
const PAGE: [Item; 5] = [
    tall("page", "Papir i margine", "Paper, margins"),
    tall("paragraph", "Pasus", "Paragraph"),
    tall("newpage", "Nova strana", "New page").group(),
    tall("contents", "Sadržaj", "Contents"),
    tall("new", "Šabloni", "Templates").group(),
];
const REVIEW: [Item; 6] = [
    tall("fix", "Ispravi reč", "Fix the word"),
    tall("quickfix", "Ispravljač", "Quick correct"),
    tall("synonyms", "Sinonimi", "Synonyms"),
    tall("words", "Brojanje", "Counting").group(),
    tall("codes", "Oznake", "Codes"),
    tall("replace", "Zameni", "Replace").group(),
];
const VIEW: [Item; 9] = [
    tall("view", "Nacrt", "Draft"),
    tall("codes", "Oznake", "Codes"),
    tall("panel", "Panel", "Panel"),
    tall("writing", "Samo strana", "Just the page"),
    tall("slides", "Slajdovi", "Slides").group(),
    tall("zoom", "Veličina", "Zoom"),
    tall("headings", "Navigacija", "Navigation").group(),
    tall("macro", "Makroi", "Macros").group(),
    tall("keys", "Tasteri", "Keys"),
];
const QUICK: [Item; 3] = [
    small("save", "Sačuvaj", "Save", Top, 22),
    small("undo", "Poništi", "Undo", Top, 22),
    small("redo", "Vrati poništeno", "Redo", Top, 22),
];
const TABS: [Tab; 6] = [
    (("Fajl", "File"), &FILE),
    (("Početak", "Home"), &HOME),
    (("Umetanje", "Insert"), &INSERT),
    (("Strana", "Page"), &PAGE),
    (("Pregled", "Review"), &REVIEW),
    (("Prikaz", "View"), &VIEW),
];

/// Most buttons on *Mine*.
const MOST: usize = 8;

/// The tab that is open, and folded in bit 7.
static OPEN: AtomicU8 = AtomicU8::new(1);
/// The button the right click asked about last.
static ASKED: AtomicU8 = AtomicU8::new(u8::MAX);

fn text(name: &[u8]) -> &'static str {
    crate::var_value(name).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("").trim()
}

fn has(word: &str) -> bool {
    text(b"quillbar").split_whitespace().any(|w| w.eq_ignore_ascii_case(word))
}

/// 0 the tabs, 1 the strip of round 100, 2 nothing.
pub fn mode() -> u64 {
    if has("strip") {
        1
    } else if has("off") {
        2
    } else {
        0
    }
}

pub fn on() -> bool {
    mode() == 0
}

/// For Prefs: the kind, and whether the words show.
pub fn bits() -> u64 {
    mode() | (!has("nowords") as u64) << 2
}

fn state() -> State {
    let v = OPEN.load(Relaxed);
    State { tab: (v & 15) as usize, folded: v & 0x80 != 0 }
}

fn keep(s: State) {
    OPEN.store(s.tab as u8 | (s.folded as u8) << 7, Relaxed);
}

/// How high the tabs and buttons of the page view are now.
pub fn high() -> i32 {
    match mode() {
        0 => state().high(),
        1 => crate::quillwin::TB + crate::quillpage::SB,
        _ => 0,
    }
}

/// Runs `f` with the bar: the tabs, and *Mine* when something is on it.
fn bar<R>(f: impl FnOnce(&Bar) -> R) -> R {
    let mut mine = [tall("help", "", ""); MOST];
    let mut n = 0;
    for w in text(b"quillmine").split(',') {
        if let Some((act, sr, en)) = quillkeys::known(w.trim()).filter(|_| n < MOST) {
            mine[n] = tall(act, sr, en);
            n += 1;
        }
    }
    let first = TABS;
    let mut all: [Tab; 7] = [first[0], first[1], first[2], first[3], first[4], first[5], (("Moje", "Mine"), &[])];
    // Safe: the slice lives only as long as this call, and `Bar` hands out
    // nothing of it but words that live for good.
    all[6].1 = unsafe { core::slice::from_raw_parts(mine.as_ptr(), n) };
    let tabs = &all[..if n > 0 { 7 } else { 6 }];
    let mut state = state();
    if state.tab >= tabs.len() {
        state.tab = 1;
    }
    f(&Bar { tabs, quick: &QUICK, state, words: !has("nowords"), w: w() })
}

/// The bytes of a button's action.
fn keys(act: &str) -> &'static [u8] {
    match act {
        "zoom" => b"\x1b{n",
        "help" => b"\x1bOP",
        "keys" => b"\x1b{L",
        _ => quillkeys::action(act),
    }
}

/// Where the list of these keys opens: under its button.
pub fn under(bytes: &[u8]) -> Option<i32> {
    let act = match bytes {
        b"\x1b{n" => "zoom",
        b => quillkeys::action_of(b),
    };
    bar(|b| b.place_of(act)).map(|r| r.0)
}

/// A click: the keys to type, or the words of a button (right click).
pub enum Done {
    Type(&'static [u8]),
    Say(Txt),
    Nothing,
}

fn press(hit: Option<Hit>) -> Done {
    let mut s = state();
    match hit {
        Some(Hit::Act(a)) => return Done::Type(keys(a)),
        Some(Hit::Tab(k)) => s.press(k),
        Some(Hit::Fold) => s.folded = !s.folded,
        None => {}
    }
    keep(s);
    Done::Nothing
}

pub fn click(x: i32, y: i32, buttons: u64) -> Done {
    let hit = bar(|b| b.hit(x, y));
    match hit {
        Some(Hit::Act(a)) if buttons & 2 != 0 => Done::Say(about(a)),
        _ => press(hit),
    }
}

/// What a button is; a second right click puts it on *Mine*, or takes it
/// off again.
fn about(act: &'static str) -> Txt {
    let at = quillkeys::place(act);
    let again = ASKED.swap(at, Relaxed) == at;
    let mut t = Txt::new();
    t.push(bar(|b| b.help(act)));
    if at == u8::MAX {
        return t;
    }
    let there = text(b"quillmine").split(',').any(|w| w.trim() == act);
    if !again {
        t.push(if there {
            tr_static(". Opet desni klik: skida ga sa kartice Moje.", ". Right click again: off the Mine tab.")
        } else {
            tr_static(". Opet desni klik: stavlja ga i na karticu Moje.", ". Right click again: on the Mine tab too.")
        });
        return t;
    }
    ASKED.store(u8::MAX, Relaxed);
    t.push(match mine(act, !there) {
        false => tr_static(": na kartici Moje je već 8 dugmadi.", ": the Mine tab already has 8 buttons."),
        true if there => tr_static(": skinuto sa kartice Moje.", ": off the Mine tab."),
        true => tr_static(": i na kartici Moje.", ": on the Mine tab too."),
    });
    t
}

/// Puts a button on *Mine* or takes it off; false when there is no room.
fn mine(act: &str, add: bool) -> bool {
    let mut t = Txt::new();
    let mut n = 0;
    let old = text(b"quillmine").split(',').map(str::trim).filter(|w| !w.is_empty() && *w != "-" && *w != act);
    for w in old.chain(add.then_some(act)) {
        if n > 0 {
            t.push(",");
        }
        t.push(w);
        n += 1;
    }
    if n > MOST || t.as_str().len() > 60 {
        return false;
    }
    crate::looks::keep("quillmine", if n > 0 { t.as_str() } else { "-" });
    true
}

/// F6: the first place the keys stand on, how many there are, and a press.
pub fn first() -> usize {
    state().tab
}
pub fn count() -> usize {
    bar(|b| b.count())
}
/// The arrow down opens the tab and goes to its first button; up goes back
/// to the open tab.
pub fn row(k: usize, down: bool) -> usize {
    let tabs = bar(|b| (0..).take_while(|n| matches!(b.nth(*n), Some(Hit::Tab(_)))).count());
    if !down {
        return state().tab;
    }
    if k < tabs {
        keep(State { tab: k, folded: false });
        return tabs;
    }
    k
}
pub fn enter(k: usize) -> Done {
    press(bar(|b| b.nth(k)))
}

pub fn draw(p: &Page, c: &Canvas, doc: &Doc, s: &Set) {
    let t = shellbar::tint();
    let (font, half, look) = p.face_at(doc, s);
    let block = p.block(doc);
    let own = neo_page::attrs(s.t, s.kind, &block);
    let style = neo_page::style_of(s.t, s.kind, &block);
    let align = own.align.or(s.sheet.get(style).align).unwrap_or(Align::Left);
    let on = |act: &str| match act {
        "save" => doc.changed,
        "bold" => p.lit(&look, 0) && !matches!(block.what, What::Head(_)),
        "italics" => p.lit(&look, 1),
        "strike" => p.lit(&look, 2),
        "underline" => look.under,
        "super" => look.raise > 0,
        "sub" => look.raise < 0,
        "left" => align == Align::Left,
        "centre" => align == Align::Center,
        "right" => align == Align::Right,
        "justify" => align == Align::Justify,
        "bullets" => matches!(block.what, What::Item { number: 0, tick: 0, .. }),
        "numbers" => matches!(block.what, What::Item { number: 1.., .. }),
        "table" => matches!(block.what, What::Cell { .. }),
        "picture" => block.what == What::Picture,
        "codes" => crate::quillcodes::tall() > 0,
        "panel" => crate::quillside::on(),
        "brush" => crate::quillbrush::held(),
        "headings" => crate::quillnav::on(),
        _ => false,
    };
    let special = |act: &str, (x, y, w, h): (i32, i32, i32, i32)| {
        let list = |words: &str| {
            c.rect(x, y, w, h, 0xFFFFFF);
            c.frame(x, y, w, h, t.line);
            c.set_clip((x + 2, y, w - 16, h));
            c.label(x + 5, y + 3, words, t.ink);
            c.clear_clip();
            (0..4).for_each(|r| c.rect(x + w - 12 + r, y + 9 + r, 8 - 2 * r, 1, t.muted));
        };
        let letter = |ch: char, pen: Pen| {
            c.glyph(x + (w - pen.size / 2) / 2, y + 3, ch, pen, t.ink);
        };
        let pen = Pen { size: 16, bold: false, italic: false };
        let shade = |v: u32, or: u32| {
            c.paint(x + 6, y + 17, w - 12, 3, if v & COLOR != 0 { v & 0xFFFFFF } else { or });
        };
        match act {
            "style" => list(crate::quillstyle::name(style).as_str()),
            "font" => list(font.as_str()),
            "size" => {
                let mut n = Txt::new();
                neo_page::rich::hundredths(half as i32 * 50, &mut |s| n.push(s));
                list(n.as_str());
            }
            "bold" => letter('B', Pen { bold: true, ..pen }),
            "italics" => letter('I', Pen { italic: true, ..pen }),
            "underline" => {
                letter('U', pen);
                c.rect(x + 8, y + 18, w - 16, 1, t.ink);
            }
            "colour" => {
                c.glyph(x + w / 2 - 4, y, 'A', pen, t.ink);
                shade(look.color, 0x1A1A1A);
            }
            "marker" => {
                c.line(x + w / 2 - 2, y + 13, x + w / 2 + 5, y + 4, 3, t.accent);
                shade(look.mark, 0xFFF59A);
            }
            "zoom" => {
                let mut n = Txt::new();
                let _ = core::fmt::Write::write_fmt(&mut n, format_args!("{} %", p.place.z));
                c.label(x + (w - neo_gfx::label_width(n.as_str())) / 2, y + 5, n.as_str(), t.accent);
                let words = tr("Veličina", "Zoom");
                if !has("nowords") {
                    c.label(x + (w - neo_gfx::label_width(words.as_str())) / 2, y + 25, words.as_str(), t.ink);
                }
            }
            _ => return false,
        }
        true
    };
    bar(|b| b.draw(c, &t, p.strip, &on, &special));
}

/// `QUILL BAR …`.
pub fn dos(rest: &str) {
    let mut words = rest.split_whitespace();
    let (one, two) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let is = |w: &str, l: &[&str]| l.iter().any(|x| w.eq_ignore_ascii_case(x));
    let set = |kind: u64, shown: bool| {
        let mut t = Txt::new();
        t.push(["tabs", "strip", "off"][kind as usize % 3]);
        if !shown {
            t.push(" nowords");
        }
        crate::looks::keep("quillbar", t.as_str());
    };
    let shown = !has("nowords");
    if is(one, &["tabs", "kartice"]) {
        set(0, shown);
    } else if is(one, &["strip", "traka"]) {
        set(1, shown);
    } else if is(one, &["off", "bez"]) {
        set(2, shown);
    } else if is(one, &["words", "reci"]) {
        set(mode(), !is(two, &["off", "ne"]));
    } else if is(one, &["add", "dodaj", "remove", "skini"]) {
        let Some((act, ..)) = quillkeys::known(two) else {
            println!(
                "{}",
                tr(
                    "QUILL BAR ADD <radnja>; imena su u QUILL KEYS LIST.",
                    "QUILL BAR ADD <action>; the names are in QUILL KEYS LIST."
                )
            );
            crate::scripts::set_rc(10);
            return;
        };
        if !mine(act, is(one, &["add", "dodaj"])) {
            println!("{}", tr("Na kartici Moje je najviše 8 dugmadi.", "The Mine tab holds at most 8 buttons."));
            crate::scripts::set_rc(10);
            return;
        }
    } else if !one.is_empty() {
        println!("QUILL BAR TABS|STRIP|OFF, WORDS ON|OFF, ADD <{0}>, REMOVE <{0}>", tr("radnja", "action"));
        crate::scripts::set_rc(10);
        return;
    }
    let kind = match mode() {
        0 => tr("kartice sa dugmadima", "tabs with buttons"),
        1 => tr("traka", "the strip"),
        _ => tr("bez trake", "none"),
    };
    let mine = text(b"quillmine");
    println!("{} {}", tr("Traka Pera:", "Quill's bar:"), kind);
    if !mine.is_empty() && mine != "-" {
        println!("  {} {}", tr("Moje:", "Mine:"), mine);
    }
}
