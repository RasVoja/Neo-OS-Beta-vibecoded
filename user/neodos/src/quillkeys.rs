//! Quill's command line and its key sets (step 1662). F9 opens a menu of
//! one-letter commands at the bottom with a prompt that says what each of
//! them does. The keys can be Neo's, or those a person knows from Word,
//! WordPerfect or the QL's Quill; single keys can be changed on top of any
//! set. Every key ends in the bytes the button or menu entry types, so a
//! key does what they do.
//!
//! End user: F9 and a letter; *Keys…* in it chooses the set. Power user:
//! `QUILL KEYS NEO|WORD|WP|QL|LIST|CLEAR`, `QUILL KEYS SET ctrl+d=footnote`,
//! `ENVARC:quillkeys`, `DH0:quillkeys.txt`, `QUILLKEYS "WP"` in Neo BASIC.
//!
//! Undo has no key on Z and redo none on Y in any set: those two letters
//! change places between keyboards. Who wants them sets them.
//!
//! Inspired by: the commands of Psion's Quill (Sinclair QL, 1984) under F3,
//! WordPerfect's function key template (DOS, 1986).

use crate::looks::now_text;
use crate::quillwin::{h, tr_static as say, w, ACCENT, BAR, INK, LH, MUTED, SELECT};
use crate::{tr, Shell, Txt};
use neo_gfx::Canvas;
use neo_rt::println;

const FILE: &str = "DH0:quillkeys.txt";
const SHIFT: u8 = 1;
const CTRL: u8 = 2;
const ALT: u8 = 4;
/// Function keys are 0x80 and their number, then these.
const F: u8 = 0x80;
const LEFT: u8 = 0x91;
const RIGHT: u8 = 0x92;
const BACK: u8 = 0x93;

/// A key with what is held: `SHIFT | CTRL | ALT`, the letter or the rest.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Stroke(u8, u8);

/// What a key can do: its name in `QUILL KEYS`, SR, EN, the bytes.
struct Act(&'static str, &'static str, &'static str, &'static [u8]);

const ACTS: [Act; 68] = [
    Act("save", "Sačuvaj", "Save", b"\x13"),
    Act("open", "Otvori", "Open", b"\x1bOR"),
    Act("saveas", "Sačuvaj pod imenom", "Save as", b"\x1bOS"),
    Act("start", "Novo i skorašnje, u slikama", "New and recent, in pictures", b"\x1b{G"),
    Act("new", "Nov dokument iz šablona", "New from a template", b"\x1b{t"),
    Act("print", "Izvoz i štampa", "Export and print", b"\x05"),
    Act("quit", "Sačuvaj i zatvori", "Save and close", b"\x1b"),
    Act("undo", "Poništi", "Undo", b"\x15"),
    Act("redo", "Vrati poništeno", "Redo", b"\x12"),
    Act("cut", "Iseci", "Cut", b"\x18"),
    Act("copy", "Kopiraj", "Copy", b"\x03"),
    Act("paste", "Nalepi", "Paste", b"\x16"),
    Act("all", "Izaberi sve", "Select all", b"\x01"),
    Act("find", "Nađi", "Find", b"\x06"),
    Act("next", "Nađi sledeće", "Find the next", b"\x07"),
    Act("replace", "Zameni", "Replace", b"\x06\t"),
    Act("headings", "Naslovi (idi na)", "Headings (go to)", b"\x0f"),
    Act("bold", "Podebljano", "Bold", b"\x02"),
    Act("italics", "Kurziv", "Italics", b"\x1bOe"),
    Act("underline", "Podvučeno", "Underlined", b"\x1b{f"),
    Act("strike", "Precrtano", "Struck out", b"\x1bOf"),
    Act("super", "Izložilac", "Superscript", b"\x1b{w"),
    Act("sub", "Indeks", "Subscript", b"\x1b{x"),
    Act("plain", "Skini fontove i boje", "Take fonts and colours off", b"\x1b{v"),
    Act("brush", "Četkica: prenesi izgled", "Brush: copy the look", b"\x1b{B"),
    Act("font", "Font", "Font", b"\x1b{b"),
    Act("fonts", "Fontovi ovog dokumenta", "Fonts of this document", b"\x1b{F"),
    Act("size", "Veličina slova", "Size of the letters", b"\x1b{c"),
    Act("smaller", "Manja slova", "Smaller letters", b"\x1b{-"),
    Act("larger", "Veća slova", "Larger letters", b"\x1b{+"),
    Act("colour", "Boja slova", "Colour of the letters", b"\x1b{d"),
    Act("marker", "Marker", "Marker", b"\x1b{e"),
    Act("style", "Stil pasusa", "Style of the paragraph", b"\x1b{a"),
    Act("text", "Običan tekst", "Plain paragraph", b"\x1bOa"),
    Act("h1", "Naslov 1", "Heading 1", b"\x1bOb"),
    Act("h2", "Naslov 2", "Heading 2", b"\x1bOc"),
    Act("h3", "Naslov 3", "Heading 3", b"\x1bOd"),
    Act("left", "Levo", "Left", b"\x1b{g"),
    Act("centre", "Sredina", "Centre", b"\x1b{h"),
    Act("right", "Desno", "Right", b"\x1b{i"),
    Act("justify", "Obe ivice", "Justified", b"\x1b{j"),
    Act("paragraph", "Pasus: razmaci, uvlake", "Paragraph: spaces, indents", b"\x1b{k"),
    Act("page", "Strana: papir, margine", "Page: paper, margins", b"\x1b{l"),
    Act("newpage", "Nova strana", "New page", b"\x1b{u"),
    Act("bullets", "Lista sa tačkama", "List with dots", b"\x1bOh"),
    Act("numbers", "Lista sa brojevima", "Numbered list", b"\x1bOi"),
    Act("table", "Tabela", "Table", b"\x1b{m"),
    Act("picture", "Slika", "Picture", b"\x1bOn"),
    Act("chart", "Grafikon", "Chart", b"\x1b{C"),
    Act("link", "Link", "Link", b"\x0b"),
    Act("symbol", "Znak", "Symbol", b"\x10"),
    Act("footnote", "Fusnota", "Footnote", b"\x0e"),
    Act("contents", "Sadržaj", "Contents", b"\x14"),
    Act("view", "Sledeći prikaz", "The next view", b"\x1bOT"),
    Act("codes", "Oznake ispod strane", "Codes under the page", b"\x1b{K"),
    Act("panel", "Panel pored strane", "Panel beside the page", b"\x1b{I"),
    Act("words", "Brojanje i svojstva", "Counting and properties", b"\x1b{o"),
    Act("fix", "Ispravi reč", "Fix the word", b"\x1bOV"),
    Act("quickfix", "Brzi ispravljač", "Quick correct", b"\x1b{X"),
    Act("phrase", "Fraze", "Phrases", b"\x1b{Y"),
    Act("synonyms", "Sinonimi reči", "Synonyms of the word", b"\x1b{S"),
    Act("writing", "Režim pisanja", "Writing mode", b"\x1bOZ"),
    Act("slides", "Slajdovi", "Slides", b"\x1b{H"),
    Act("macro", "Makroi", "Macros", b"\x1b{M"),
    Act("tell", "Reci Peru šta hoćeš", "Tell Quill what you want", b"\x1b{Q"),
    Act("commands", "Komandna linija", "The command line", b"\x1bOX"),
    Act("deleteleft", "Briši slovo levo", "Delete the letter before", b"\x08"),
    Act("deleteright", "Briši slovo desno", "Delete the letter after", b"\x1b[3~"),
];

/// Help, keys and prompts belong to the menu only.
const HELP: &[u8] = b"\x1bOP";
const KEYS: &[u8] = b"\x1b{L";
const PROMPTS: &[u8] = b"\x1b{P";

fn bytes(name: &str) -> &'static [u8] {
    match name {
        "help" => HELP,
        "keys" => KEYS,
        "prompts" => PROMPTS,
        _ => ACTS.iter().find(|a| a.0 == name).map_or(b"", |a| a.3),
    }
}

impl Stroke {
    pub const NONE: Stroke = Stroke(0, 0);
}

/// The bytes of an action, for macros (step 1666); empty when unknown.
pub fn action(name: &str) -> &'static [u8] {
    ACTS.iter().find(|a| a.0.eq_ignore_ascii_case(name)).map_or(b"", |a| a.3)
}

/// The words of an action, SR and EN, and its own name kept for good.
pub fn known(name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    ACTS.iter().find(|a| a.0.eq_ignore_ascii_case(name)).map(|a| (a.0, a.1, a.2))
}

/// All actions by number: the word, SR and EN.
pub fn count() -> usize {
    ACTS.len()
}
pub fn nth(k: usize) -> (&'static str, &'static str, &'static str) {
    let a = &ACTS[k.min(ACTS.len() - 1)];
    (a.0, a.1, a.2)
}

/// Its place in the list; the last number when there is none.
pub fn place(name: &str) -> u8 {
    ACTS.iter().position(|a| a.0 == name).map_or(u8::MAX, |k| k as u8)
}

/// The action of these bytes, or nothing.
pub fn action_of(keys: &[u8]) -> &'static str {
    ACTS.iter().find(|a| a.3 == keys).map_or("", |a| a.0)
}

type Map = &'static [(u8, u8, &'static str)];

/// The four sets: the word, how it is shown, its keys. What a set does not
/// say stays as in Neo's.
const SETS: [(&str, &str, Map); 4] =
    [("neo", "Neo", &NEO), ("word", "Word", &WORD), ("wp", "WordPerfect", &WP), ("ql", "QL Quill", &QL)];

/// What Quill's window does by itself; here to be shown.
const NEO: [(u8, u8, &str); 27] = [
    (ALT, b'q', "tell"),
    (CTRL, b's', "save"),
    (0, F + 3, "open"),
    (0, F + 4, "saveas"),
    (CTRL, b'e', "print"),
    (CTRL, b'u', "undo"),
    (CTRL, b'r', "redo"),
    (CTRL, b'x', "cut"),
    (CTRL, b'c', "copy"),
    (CTRL, b'v', "paste"),
    (CTRL, b'a', "all"),
    (CTRL, b'f', "find"),
    (CTRL, b'g', "next"),
    (CTRL, b'o', "headings"),
    (CTRL, b'b', "bold"),
    (CTRL, b'i', "italics"),
    (CTRL, b'k', "link"),
    (CTRL, b'p', "symbol"),
    (CTRL, b'n', "footnote"),
    (CTRL, b't', "contents"),
    (0, F + 5, "view"),
    (ALT, F + 3, "codes"),
    (0, F + 7, "fix"),
    (0, F + 9, "commands"),
    (0, F + 11, "writing"),
    (0, BACK, "deleteleft"),
    (0, F + 2, "manual"),
];

const WORD: [(u8, u8, &str); 23] = [
    (CTRL, b'b', "bold"),
    (CTRL, b'i', "italics"),
    (CTRL, b'u', "underline"),
    (CTRL, b'e', "centre"),
    (CTRL, b'l', "left"),
    (CTRL, b'r', "right"),
    (CTRL, b'j', "justify"),
    (CTRL, b'd', "font"),
    (CTRL, b'm', "paragraph"),
    (CTRL, b'q', "plain"),
    (CTRL, b'n', "start"),
    (CTRL, b'o', "open"),
    (CTRL, b'p', "print"),
    (CTRL, b'h', "replace"),
    (CTRL, b'k', "link"),
    (CTRL, b'w', "quit"),
    (ALT, BACK, "undo"),
    (ALT | SHIFT, BACK, "redo"),
    (SHIFT, F + 4, "next"),
    (SHIFT, F + 7, "synonyms"),
    (CTRL | SHIFT, F + 8, "words"),
    (0, F + 12, "saveas"),
    (0, F + 10, "commands"),
];

/// WordPerfect 5.1. F1 stays the desk's help and Shift+F10 its menu.
const WP: [(u8, u8, &str); 23] = [
    (0, F + 2, "find"),
    (ALT, F + 2, "replace"),
    (CTRL, F + 2, "fix"),
    (0, F + 3, "help"),
    (SHIFT, F + 3, "open"),
    (ALT, F + 3, "codes"),
    (CTRL, F + 3, "view"),
    (0, F + 4, "paragraph"),
    (0, F + 5, "open"),
    (SHIFT, F + 5, "headings"),
    (ALT, F + 5, "contents"),
    (0, F + 6, "bold"),
    (SHIFT, F + 6, "centre"),
    (ALT, F + 6, "right"),
    (0, F + 7, "quit"),
    (SHIFT, F + 7, "print"),
    (CTRL, F + 7, "footnote"),
    (ALT, F + 7, "table"),
    (0, F + 8, "underline"),
    (SHIFT, F + 8, "page"),
    (ALT, F + 8, "style"),
    (CTRL, F + 8, "font"),
    (0, F + 10, "save"),
];

/// Quill on the Sinclair QL: F1 help, F2 the prompts, F3 the commands.
const QL: [(u8, u8, &str); 5] = [
    (0, F + 2, "prompts"),
    (0, F + 3, "commands"),
    (0, F + 4, "font"),
    (CTRL, LEFT, "deleteleft"),
    (CTRL, RIGHT, "deleteright"),
];

/// The commands of F9: the letter, the word and the prompt in Serbian and
/// in English, and what it does.
type Command = ((char, &'static str, &'static str), (char, &'static str, &'static str), &'static str);
const COMMANDS: [Command; 34] = [
    (('s', "Sačuvaj", "čuva fajl"), ('s', "Save", "keeps the file"), "save"),
    (('o', "Otvori", "bira drugi dokument"), ('o', "Open", "picks another document"), "open"),
    (('d', "poD imenom", "traži novo ime i mesto"), ('a', "save As", "asks for a new name and place"), "saveas"),
    (
        ('n', "Nov", "bira šablon ili skorašnji dokument"),
        ('n', "New", "picks a template or a recent document"),
        "start",
    ),
    (
        ('i', "Izvoz", "pa slovo: W Word, O ODT, P PDF, S štampa…"),
        ('p', "Print", "then a letter: S print, P PDF, W Word, O ODT…"),
        "print",
    ),
    (('k', "Kraj", "čuva i zatvara prozor"), ('q', "Quit", "saves and closes the window"), "quit"),
    (('v', "Vrati", "poništava poslednju izmenu"), ('u', "Undo", "takes the last change back"), "undo"),
    (
        ('t', "Traži", "ukucaj reč, Enter ide na sledeću"),
        ('f', "Find", "type the word, Enter goes to the next one"),
        "find",
    ),
    (
        ('m', "zaMeni", "ukucaj čim, Tab, pa šta; Enter menja"),
        ('r', "Replace", "type with what, Tab, then what; Enter replaces"),
        "replace",
    ),
    (('a', "nAslovi", "strelicom izaberi gde ideš"), ('h', "Headings", "pick with the arrows where to go"), "headings"),
    (('g', "izGled", "stranica, nacrt, oznake"), ('v', "View", "page, draft, marks"), "view"),
    (('e', "oznakE", "traka sa oznakama ispod strane"), ('c', "Codes", "the strip of codes under the page"), "codes"),
    (
        ('l', "stiL", "tekst, naslov, citat… za ceo pasus"),
        ('t', "sTyle", "text, heading, quote… for the paragraph"),
        "style",
    ),
    (
        ('f', "Font", "za obeležene reči ili ono što sledeće kucaš"),
        ('l', "Letters", "the font of the marked words or of what you type next"),
        "font",
    ),
    (
        ('0', "0 fontovi ovde", "koji su ovde, a koji je čime zamenjen"),
        ('0', "0 fonts used", "which are here, and what stands in for the others"),
        "fonts",
    ),
    (('p', "Pasus", "poravnanje, razmaci, uvlake"), ('g', "paraGraph", "alignment, spaces, indents"), "paragraph"),
    (('r', "maRgine", "papir, margine, zaglavlje"), ('m', "Margins", "paper, margins, header"), "page"),
    (('j', "broJ reči", "reči, strane, veličina"), ('w', "Words", "words, pages, size"), "words"),
    (
        ('c', "prečiCe", "Neo, Word, WordPerfect ili QL Quill"),
        ('k', "Keys", "Neo, Word, WordPerfect or QL Quill"),
        "keys",
    ),
    (
        ('u', "aUtoispravka", "navodnici, crte, česte greške i tvoji parovi"),
        ('i', "quIck fix", "quotes, dashes, common slips and your pairs"),
        "quickfix",
    ),
    (('b', "taBela", "klikni koliko polja"), ('b', "taBle", "click how many cells"), "table"),
    (('1', "1 slika", "ukucaj ime fajla"), ('1', "1 picture", "type the name of the file"), "picture"),
    (
        ('%', "% grafikon", "pita, trake, stubovi ili linija iz male tabele"),
        ('%', "% chart", "a pie, bars, columns or a line from a small table"),
        "chart",
    ),
    (('x', "x četkica", "prenosi izgled"), ('x', "x brush", "copies the look"), "brush"),
    (
        ('!', "! slajdovi", "svaki naslov je slajd, preko celog ekrana"),
        ('!', "! slides", "every heading is a slide, over the whole screen"),
        "slides",
    ),
    (
        ('2', "2 znak", "pa cifra: navodnici, crte, tri tačke"),
        ('2', "2 symbol", "then a digit: quotes, dashes, dots"),
        "symbol",
    ),
    (
        ('3', "3 fusnota", "stavlja broj, pa pišeš njen tekst"),
        ('3', "3 footnote", "puts the number, then you type its text"),
        "footnote",
    ),
    (('4', "4 sadržaj", "pravi se od naslova"), ('4', "4 contents", "made from the headings"), "contents"),
    (
        ('5', "5 fraza", "gotov tekst pod imenom; obeleženo čuva kao novu"),
        ('5', "5 phrase", "text kept under a name; what is marked becomes one"),
        "phrase",
    ),
    (
        ('6', "6 sinonimi", "druge engleske reči za reč kod kursora"),
        ('6', "6 synonyms", "other words for the one at the cursor"),
        "synonyms",
    ),
    (
        ('7', "7 pisanje", "strana preko celog ekrana, red u sredini (F11)"),
        ('7', "7 writing", "the page on the whole screen, the line in the middle (F11)"),
        "writing",
    ),
    (
        ('8', "8 makro", "snimi šta radiš, pa pusti opet jednim tasterom"),
        ('8', "8 macro", "record what you do, play it again with one key"),
        "macro",
    ),
    (
        ('9', "9 panel", "font, pasus, strana i stilovi pored strane"),
        ('9', "9 panel", "font, paragraph, page and styles beside the page"),
        "panel",
    ),
    (('?', "? pomoć", "tasteri u prozoru"), ('?', "? help", "the keys, in the window"), "help"),
];

fn command(k: usize) -> (char, &'static str, &'static str) {
    let c = &COMMANDS[k];
    if crate::dos_lang() >= 2 {
        c.0
    } else {
        c.1
    }
}

const OWN: usize = 40;

/// The chosen set and the person's own keys over it.
pub struct Keys {
    set: usize,
    own: [(Stroke, u8); OWN],
    n: usize,
    /// The set was never chosen: Quill asks, once.
    pub asks: bool,
    /// The command line is open, on this command.
    pub menu: Option<usize>,
    prompts: bool,
    /// The *Keys* window: the row, and whether it waits for a key.
    pub window: Option<(usize, bool)>,
    esc: u8,
    lead: u8,
}

/// What the key was good for.
pub enum Did {
    /// The window draws itself again.
    Draw,
    Type(&'static [u8]),
}

pub fn chosen() -> usize {
    let t = now_text(b"quillkeys").trim();
    SETS.iter().position(|s| t.eq_ignore_ascii_case(s.0)).unwrap_or(0)
}

fn set_named(word: &str) -> Option<usize> {
    let also = |k: usize| match k {
        1 => word.eq_ignore_ascii_case("winword"),
        2 => word.eq_ignore_ascii_case("wordperfect"),
        3 => word.eq_ignore_ascii_case("quill"),
        _ => false,
    };
    (0..4).find(|&k| word.eq_ignore_ascii_case(SETS[k].0) || also(k))
}

pub fn name(s: Stroke) -> Txt {
    let mut t = Txt::new();
    for (bit, word) in [(CTRL, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
        if s.0 & bit != 0 {
            t.push(word);
        }
    }
    match s.1 {
        LEFT => t.push(say("levo", "Left")),
        RIGHT => t.push(say("desno", "Right")),
        BACK => t.push("Backspace"),
        k if k > F => {
            let _ = core::fmt::Write::write_fmt(&mut t, format_args!("F{}", k - F));
        }
        k => t.push((k.to_ascii_uppercase() as char).encode_utf8(&mut [0; 4])),
    }
    t
}

pub fn parse(s: &str) -> Option<Stroke> {
    let mut held = 0;
    let mut key = None;
    for w in s.split('+').map(str::trim) {
        let is = |x: &str| w.eq_ignore_ascii_case(x);
        match () {
            _ if is("ctrl") => held |= CTRL,
            _ if is("alt") => held |= ALT,
            _ if is("shift") => held |= SHIFT,
            _ if is("left") || is("levo") => key = Some(LEFT),
            _ if is("right") || is("desno") => key = Some(RIGHT),
            _ if is("backspace") => key = Some(BACK),
            _ if w.len() == 1 && w.as_bytes()[0].is_ascii_alphabetic() => {
                key = Some(w.as_bytes()[0].to_ascii_lowercase());
            }
            _ => {
                let n: u8 = w.strip_prefix(['f', 'F'])?.parse().ok()?;
                key = (2..=12).contains(&n).then_some(F + n);
            }
        }
    }
    // A letter alone is for writing; so are Backspace and the arrows.
    key.filter(|k| *k > F && *k <= F + 12 || held & (CTRL | ALT) != 0).map(|k| Stroke(held, k))
}

impl Keys {
    pub fn new(shell: &Shell) -> Keys {
        let mut k = Keys {
            set: chosen(),
            own: [(Stroke(0, 0), 0); OWN],
            n: 0,
            asks: now_text(b"quillkeys").trim().is_empty(),
            menu: None,
            prompts: !now_text(b"quillprompts").trim().eq_ignore_ascii_case("off"),
            window: None,
            esc: 0,
            lead: 0,
        };
        let mut buf = [0u8; 2048];
        let n = shell.read_all(FILE, &mut buf).unwrap_or(0);
        for l in core::str::from_utf8(&buf[..n]).unwrap_or("").lines() {
            if let Some((s, a)) = l.split_once('=') {
                k.put(s, a.trim());
            }
        }
        k
    }

    /// One key of the person's own; false when either word is unknown.
    fn put(&mut self, stroke: &str, act: &str) -> bool {
        let a = ACTS.iter().position(|x| x.0.eq_ignore_ascii_case(act));
        parse(stroke).zip(a).is_some_and(|(s, a)| self.set_own(s, a))
    }

    fn set_own(&mut self, s: Stroke, a: usize) -> bool {
        let at = self.own[..self.n].iter().position(|x| x.0 == s).unwrap_or(self.n);
        if at == OWN {
            return false;
        }
        self.own[at] = (s, a as u8);
        self.n = self.n.max(at + 1);
        true
    }

    fn save(&self, shell: &Shell) -> bool {
        let mut b = [0u8; 2048];
        let mut n = 0;
        for (s, a) in &self.own[..self.n] {
            let t = file_name(*s);
            for w in [t.as_str(), " = ", ACTS[*a as usize].0, "\n"] {
                b[n..n + w.len()].copy_from_slice(w.as_bytes());
                n += w.len();
            }
        }
        shell.put_quiet(FILE, &b[..n])
    }

    /// Takes the set `k` from now on.
    fn choose(&mut self, k: usize) {
        (self.set, self.asks) = (k, false);
        crate::looks::keep("quillkeys", SETS[k].0);
    }

    fn of(&self, s: Stroke) -> Option<&'static [u8]> {
        if let Some((_, a)) = self.own[..self.n].iter().find(|x| x.0 == s) {
            return Some(ACTS[*a as usize].3);
        }
        let set = SETS[self.set].2;
        (self.set > 0).then(|| set.iter().find(|k| (k.0, k.1) == (s.0, s.1)).map(|k| bytes(k.2))).flatten()
    }

    /// A key as the window gets it, `esc` of its keys read before `b`;
    /// what it types instead.
    pub fn take(&self, esc: u8, b: u8) -> Option<&'static [u8]> {
        self.of(stroke(esc, b)?)
    }

    /// The first key that does `ACTS[a]` now.
    fn key_for(&self, a: usize) -> Option<Stroke> {
        let own = self.own[..self.n].iter().find(|x| x.1 as usize == a).map(|x| x.0);
        let taken = |s: Stroke, own_too: bool| own_too && self.own[..self.n].iter().any(|x| x.0 == s);
        let from = |m: Map, free: &dyn Fn(Stroke) -> bool| {
            m.iter().filter(|k| k.2 == ACTS[a].0).map(|k| Stroke(k.0, k.1)).find(|s| free(*s))
        };
        let set = SETS[self.set].2;
        own.or_else(|| from(set, &|s| !taken(s, true)))
            .or_else(|| from(&NEO, &|s| !taken(s, true) && !set.iter().any(|k| (k.0, k.1) == (s.0, s.1))))
    }

    /// The key of an action now, by its word, as it is shown.
    pub fn shown(&self, act: &str) -> Txt {
        ACTS.iter().position(|a| a.0 == act).and_then(|a| self.key_for(a)).map_or(Txt::new(), name)
    }

    /// Whether the menu or the window is open and takes keys and clicks.
    pub fn open(&self) -> bool {
        self.menu.is_some() || self.window.is_some()
    }

    /// Esc by itself (nothing came after it).
    pub fn escape(&mut self) -> bool {
        if core::mem::take(&mut self.esc) != 1 {
            return false;
        }
        match &mut self.window {
            Some((_, wait)) if *wait => *wait = false,
            Some(_) => self.window = None,
            None => self.menu = None,
        }
        true
    }

    fn pick(&mut self, k: usize) -> Did {
        self.menu = None;
        Did::Type(bytes(COMMANDS[k].2))
    }

    /// A key while the menu or the window is open.
    pub fn key(&mut self, shell: &Shell, b: u8) -> Did {
        let esc = core::mem::take(&mut self.esc);
        if let Some((at, true)) = self.window {
            // The next key is the one wanted.
            let next = match (esc, b) {
                (0, 0x1B) => 1,
                (1, b'[') => 2,
                (1, b'O') => 3,
                _ => 0,
            };
            if next > 0 {
                self.esc = next;
            } else if let Some(s) = stroke(esc, b) {
                self.set_own(s, at);
                self.save(shell);
                self.window = Some((at, false));
            }
            return Did::Draw;
        }
        match (esc, b) {
            (0, 0x1B) => self.esc = 1,
            (1, b'[') => self.esc = 2,
            (1, b'O') => self.esc = 3,
            (2, b'A'..=b'D') => self.arrow(b),
            (2, k @ (b'5' | b'6')) => {
                (0..10).for_each(|_| self.arrow(if k == b'5' { b'A' } else { b'B' }));
                self.esc = 4;
            }
            (2, b'3') => {
                self.forget(shell);
                self.esc = 4;
            }
            (3, b'Q') if self.menu.is_some() => self.switch_prompts(),
            // F9 (or F3 as on the QL) again: closed.
            (3, _) => (self.menu, self.window) = (None, None),
            (0, b'\r' | b'\n') => match (self.menu, &mut self.window) {
                (_, Some((_, wait))) => *wait = true,
                (Some(k), _) => return self.pick(k),
                _ => {}
            },
            (0, 0x08 | 0x7F) => self.forget(shell),
            (0, b'\t') if self.window.is_some() => self.choose((self.set + 1) % 4),
            (0, 0xC0..) => self.lead = b,
            (0, _) => {
                // A Cyrillic letter counts as the Latin one beside it.
                let two = [core::mem::take(&mut self.lead), b];
                let c = if two[0] != 0 {
                    core::str::from_utf8(&two).ok().and_then(|t| t.chars().next())
                } else {
                    Some(b as char)
                };
                let c = c.map(|c| neo_keys::latin_key(c).unwrap_or(c).to_ascii_lowercase());
                if self.window.is_some() {
                    if let Some(k) = c.and_then(|c| c.to_digit(10)).filter(|k| (1..=4).contains(k)) {
                        self.choose(k as usize - 1);
                    }
                } else if let Some(k) = (0..COMMANDS.len()).find(|&k| Some(command(k).0) == c) {
                    return self.pick(k);
                }
            }
            _ => {}
        }
        Did::Draw
    }

    fn arrow(&mut self, b: u8) {
        if let Some((at, _)) = &mut self.window {
            *at = match b {
                b'A' => at.saturating_sub(1),
                b'B' => (*at + 1).min(ACTS.len() - 1),
                _ => *at,
            };
        } else if let Some(k) = &mut self.menu {
            let n = COMMANDS.len();
            *k = match b {
                b'A' => *k + n - ACROSS,
                b'B' => *k + ACROSS,
                b'C' => *k + 1,
                _ => *k + n - 1,
            } % n;
        }
    }

    /// Delete in the window: the row's own keys go.
    fn forget(&mut self, shell: &Shell) {
        let Some((at, _)) = self.window else { return };
        let mut n = 0;
        for k in 0..self.n {
            if self.own[k].1 as usize != at {
                self.own[n] = self.own[k];
                n += 1;
            }
        }
        if n != self.n {
            self.n = n;
            self.save(shell);
        }
    }

    pub fn switch_prompts(&mut self) {
        self.prompts = !self.prompts;
        crate::looks::keep("quillprompts", if self.prompts { "on" } else { "off" });
    }

    pub fn wheel(&mut self, rows: i32) {
        (0..rows.abs()).for_each(|_| self.arrow(if rows > 0 { b'A' } else { b'B' }));
    }

    pub fn click(&mut self, x: i32, y: i32) -> Did {
        if let Some((at, wait)) = self.window {
            let (x0, y0) = corner();
            let (x, y) = (x - x0, y - y0);
            if !(0..WIDE).contains(&x) || !(0..HIGH).contains(&y) {
                self.window = None;
            } else if (26..46).contains(&y) {
                if let Some(k) = (0..4).find(|&k| (set_x(k)..set_x(k + 1) - 6).contains(&x)) {
                    self.choose(k);
                }
            } else if let Some(r) = (y - LIST).checked_div(ROW).filter(|r| y >= LIST && *r < SEEN as i32) {
                let k = first(at) + r as usize;
                self.window = Some((k.min(ACTS.len() - 1), k == at && !wait));
            }
            return Did::Draw;
        }
        let top = self.top();
        let k = (y - top - 4).div_euclid(ROW) * ACROSS as i32 + (x - 8) / cell();
        if y < top + 4 || y >= top + 4 + DOWN * ROW || k < 0 || k as usize >= COMMANDS.len() {
            self.menu = None;
            return Did::Draw;
        }
        self.pick(k as usize)
    }

    /// Where the menu begins.
    fn top(&self) -> i32 {
        h() - LH - 6 - 8 - (DOWN + self.prompts as i32) * ROW
    }

    pub fn draw(&self, c: &Canvas) {
        if let Some((at, wait)) = self.window {
            return self.draw_window(c, at, wait);
        }
        let Some(at) = self.menu else {
            if self.asks {
                self.draw_ask(c);
            }
            return;
        };
        let top = self.top();
        c.rect(0, top, w(), h() - LH - 6 - top, 0xF4F2EC);
        c.rect(0, top, w(), 1, 0xB8B4AA);
        for k in 0..COMMANDS.len() {
            let (letter, word, _) = command(k);
            let (x, y) = (8 + (k % ACROSS) as i32 * cell(), top + 4 + (k / ACROSS) as i32 * ROW);
            if k == at {
                c.rect(x - 4, y - 1, cell() - 4, ROW, SELECT);
            }
            let mut x = x;
            let mut hit = false;
            for ch in word.chars() {
                // The letter that does it: the capital one.
                let on = !hit && (ch == letter.to_ascii_uppercase());
                hit |= on;
                if on {
                    c.rect(x, y + 14, 8, 1, ACCENT);
                }
                x = c.text(x, y, ch.encode_utf8(&mut [0; 4]), 1, if on { ACCENT } else { INK });
            }
        }
        if self.prompts {
            let y = top + 4 + DOWN * ROW;
            c.rect(0, y, w(), ROW + 4, BAR);
            let x = c.text(8, y + 2, command(at).2, 1, INK);
            let hint = say("slovo ili Enter · F2 ovaj red", "a letter or Enter · F2 this row");
            let hx = w() - 8 - hint.chars().count() as i32 * 8;
            if x + 16 < hx {
                c.text(hx, y + 2, hint, 1, MUTED);
            }
        }
    }

    fn draw_window(&self, c: &Canvas, at: usize, wait: bool) {
        let (x0, y0) = corner();
        c.rect(x0 + 4, y0 + 4, WIDE, HIGH, 0xC8C6C0);
        c.rect(x0, y0, WIDE, HIGH, 0xF4F2EC);
        c.frame(x0, y0, WIDE, HIGH, ACCENT);
        c.text(x0 + 12, y0 + 5, say("Tasteri: kao u…", "Keys: as in…"), 1, ACCENT);
        for (k, s) in SETS.iter().enumerate() {
            let (x, wide) = (x0 + set_x(k), set_x(k + 1) - set_x(k) - 6);
            let on = k == self.set;
            c.rect(x, y0 + 26, wide, 20, if on { ACCENT } else { BAR });
            c.frame(x, y0 + 26, wide, 20, 0xB8B4AA);
            c.text(x + 8, y0 + 28, s.1, 1, if on { 0xFFFFFF } else { INK });
        }
        let from = first(at);
        for r in 0..SEEN {
            let k = from + r;
            let y = y0 + LIST + r as i32 * ROW;
            if k == at {
                c.rect(x0 + 6, y - 1, WIDE - 12, ROW, SELECT);
            }
            c.text(x0 + 12, y, say(ACTS[k].1, ACTS[k].2), 1, INK);
            let x = x0 + 290;
            if k == at && wait {
                c.text(x, y, say("pritisni nov taster…", "press the new key…"), 1, ACCENT);
            } else if let Some(s) = self.key_for(k) {
                let own = self.own[..self.n].iter().any(|o| o.0 == s);
                let end = c.text(x, y, name(s).as_str(), 1, if own { ACCENT } else { INK });
                if own {
                    c.text(end + 8, y, say("(tvoj)", "(yours)"), 1, MUTED);
                }
            } else if ACTS[k].0 == "quit" {
                c.text(x, y, "Esc", 1, INK);
            }
        }
        // Where in the list this is.
        let all = SEEN as i32 * ROW;
        c.rect(x0 + WIDE - 6, y0 + LIST, 3, all, BAR);
        let (a, b) = (from as i32 * all / ACTS.len() as i32, SEEN as i32 * all / ACTS.len() as i32);
        c.rect(x0 + WIDE - 6, y0 + LIST + a, 3, b, MUTED);
        let hint = say(
            "1 do 4 skup · Enter menja taster · Del vraća · Esc zatvara",
            "1 to 4 the set · Enter changes a key · Del puts it back · Esc closes",
        );
        c.text(x0 + 12, y0 + HIGH - 20, hint, 1, MUTED);
    }

    /// The question of the first time; writing goes on under it.
    fn draw_ask(&self, c: &Canvas) {
        let y = h() - LH - 6 - ASK;
        c.rect(0, y, w(), ASK, 0xFFF4C8);
        c.rect(0, y, w(), 1, 0xB8B4AA);
        c.label(8, y + 4, say("Koje tastere znaš?", "Which keys do you know?"), INK);
        for (k, s) in SETS.iter().enumerate() {
            let x = ask_x(k);
            c.rect(x, y + 3, ask_x(k + 1) - x - 6, ASK - 6, 0xF4F2EC);
            c.frame(x, y + 3, ask_x(k + 1) - x - 6, ASK - 6, 0xB8B4AA);
            let wide = ask_x(k + 1) - x - 6;
            c.label(x + (wide - neo_gfx::label_width(s.1)) / 2, y + 4, s.1, INK);
        }
        c.text(w() - 18, y + 4, "×", 1, INK);
    }

    /// A click on the question; false when it was not on it.
    pub fn answer(&mut self, x: i32, y: i32) -> bool {
        let top = h() - LH - 6 - ASK;
        if !self.asks || !(top..top + ASK).contains(&y) {
            return false;
        }
        if x > w() - 26 {
            self.choose(0);
        } else if let Some(k) = (0..4).find(|&k| (ask_x(k)..ask_x(k + 1) - 6).contains(&x)) {
            self.choose(k);
        }
        true
    }
}

const ACROSS: usize = 6;
const DOWN: i32 = 5;
const ROW: i32 = 18;
const ASK: i32 = 24;
const WIDE: i32 = 580;
const SEEN: usize = 14;
const LIST: i32 = 54;
const HIGH: i32 = LIST + SEEN as i32 * ROW + 26;

fn cell() -> i32 {
    (w() - 12) / ACROSS as i32
}
fn corner() -> (i32, i32) {
    ((w() - WIDE) / 2, ((h() - HIGH) / 2 - 8).max(26))
}
/// The buttons of the sets, 1 to 4.
fn set_x(k: usize) -> i32 {
    12 + SETS[..k].iter().map(|s| s.1.len() as i32 * 8 + 22).sum::<i32>()
}
fn ask_x(k: usize) -> i32 {
    204 + SETS[..k].iter().map(|s| s.1.len() as i32 * 8 + 22).sum::<i32>()
}
/// The first row seen, so that row `at` is.
fn first(at: usize) -> usize {
    (at / SEEN * SEEN).min(ACTS.len() - SEEN)
}

/// The key `b` ends, after `esc` of the window's own counting: 0 alone, 2
/// after ESC [, 3 after ESC O.
pub fn stroke(esc: u8, b: u8) -> Option<Stroke> {
    let m = neo_gfx::modifiers() as u8 & 7;
    match (esc, b) {
        (0, 0x08 | 0x7F) if m & CTRL == 0 && m & ALT != 0 => Some(Stroke(m, BACK)),
        (0, 1..=26) if m & CTRL != 0 => Some(Stroke(m, b + b'a' - 1)),
        (3, b'P'..=b'[') => Some(Stroke(m, F + b - b'O')),
        (2, b'C') if m & CTRL != 0 => Some(Stroke(m, RIGHT)),
        (2, b'D') if m & CTRL != 0 => Some(Stroke(m, LEFT)),
        _ => None,
    }
}

/// As `name`, but the same in both languages: for the file.
pub fn file_name(s: Stroke) -> Txt {
    match s.1 {
        LEFT | RIGHT => {
            let mut t = name(Stroke(s.0, b'q'));
            let held = t.as_str().len() - 1;
            let mut o = Txt::new();
            o.push(&t.as_str()[..held]);
            o.push(if s.1 == LEFT { "Left" } else { "Right" });
            t = o;
            t
        }
        _ => name(s),
    }
}

/// `QUILL KEYS [NEO|WORD|WP|QL | LIST | SET <key>=<action> | CLEAR]`.
pub fn dos(shell: &Shell, rest: &str) {
    let mut words = crate::quillcmd::Words(rest);
    let first = words.next().unwrap_or("");
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let mut k = Keys::new(shell);
    if let Some(s) = set_named(first) {
        k.choose(s);
    } else if is("clear", "obrisi") {
        k.n = 0;
        k.save(shell);
    } else if is("set", "postavi") {
        let Some((s, a)) = words.0.trim().trim_matches('"').split_once('=') else {
            println!("QUILL KEYS SET ctrl+d=footnote");
            return;
        };
        if !k.put(s, a.trim()) || !k.save(shell) {
            println!(
                "{} {}={}",
                tr("QUILL KEYS: ne znam taj taster ili radnju:", "QUILL KEYS: no such key or action:"),
                s.trim(),
                a.trim()
            );
            return;
        }
    } else if !first.is_empty() && !is("list", "spisak") {
        println!("QUILL KEYS NEO|WORD|WP|QL | LIST | SET ctrl+d=footnote | CLEAR");
        return;
    }
    println!("{} {}", tr("Tasteri u Peru:", "Keys in Quill:"), SETS[k.set].1);
    let list = is("list", "spisak");
    for (n, a) in ACTS.iter().enumerate() {
        let Some(s) = k.key_for(n) else { continue };
        let own = k.own[..k.n].iter().any(|o| o.0 == s);
        if list || own {
            println!(
                "  {:<12} {}  ({}){}",
                a.0,
                name(s),
                tr(a.1, a.2),
                if own { tr("  tvoj", "  yours") } else { Txt::new() }
            );
        }
    }
}
