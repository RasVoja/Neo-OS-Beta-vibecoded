//! Real fonts for Quill's page (step 1602): the fonts of `FONTS:` and the
//! user's own in `WORK:Fonts/` (or `DH0:Fonts/`), read once and kept, with
//! the widths and the pictures of the letters used so far.
//!
//! End user: the text looks as it will on paper. Power user: `QUILL FONTS`
//! lists them; a TrueType file copied to `WORK:Fonts/` is in the list the
//! next time Quill opens.
//!
//! Inspired by: FONTS: and Compugraphic outlines (AmigaOS 2.0, 1990),
//! TrueType on the Macintosh (1991).

use crate::Shell;
use neo_font::draw::{Cut, Face as Outline, Shape};
use neo_font::screen::Shelf;
use neo_font::shape::Shaper;
use neo_gfx::{contrast, Canvas};
use neo_page::sheet::{Face, Types};
use neo_rt::lang::Txt;

/// The families Neo ships: the name in a document and the file.
const OWN: [(&str, &str); 17] = [
    ("PT Serif", "PTF55F"),
    ("PT Sans", "PTS55F"),
    ("Noto Serif", "NotoSerif-Regular"),
    ("Noto Sans", "NotoSans-Regular"),
    ("Open Sans", "OpenSans-Regular"),
    ("Roboto", "Roboto-Regular"),
    ("IBM Plex Sans", "IBMPlexSans-Regular"),
    ("Carlito", "Carlito-Regular"),
    ("Caladea", "Caladea-Regular"),
    ("JetBrains Mono", "JetBrainsMono-Regular"),
    ("Fira Code", "FiraCode-Regular"),
    ("ChiKareGo2", "ChiKareGo2"),
    // Step 1686: as wide as Arial, Times New Roman and Courier New, made
    // from Liberation (whose licence keeps that name for the original).
    ("Neo Press Sans", "NeoPressSans-Regular"),
    ("Neo Press Serif", "NeoPressSerif-Regular"),
    ("Neo Press Mono", "NeoPressMono-Regular"),
    ("DejaVu Sans", "DejaVuSans-Regular"),
    ("DejaVu Sans Mono", "DejaVuSansMono-Regular"),
];

const BOLD: usize = 1;
const ITALIC: usize = 2;
/// The real bold and italic faces (step 1686): the family, which, the file.
const CUTS: [(usize, usize, &str); 18] = [
    (0, BOLD, "NeoVukSerif-Bold"),
    (0, ITALIC, "NeoVukSerif-Italic"),
    (0, BOLD | ITALIC, "NeoVukSerif-BoldItalic"),
    (1, BOLD, "NeoVukSans-Bold"),
    (1, ITALIC, "NeoVukSans-Italic"),
    (1, BOLD | ITALIC, "NeoVukSans-BoldItalic"),
    (2, BOLD, "NotoSerif-Bold"),
    (2, ITALIC, "NotoSerif-Italic"),
    (3, BOLD, "NotoSans-Bold"),
    (3, ITALIC, "NotoSans-Italic"),
    (12, BOLD, "NeoPressSans-Bold"),
    (12, ITALIC, "NeoPressSans-Italic"),
    (12, BOLD | ITALIC, "NeoPressSans-BoldItalic"),
    (13, BOLD, "NeoPressSerif-Bold"),
    (13, ITALIC, "NeoPressSerif-Italic"),
    (13, BOLD | ITALIC, "NeoPressSerif-BoldItalic"),
    (14, BOLD, "NeoPressMono-Bold"),
    (15, BOLD, "DejaVuSans-Bold"),
];

/// Fonts Neo does not ship and what stands in for them; a document keeps
/// the name it came with.
const FOR: [(&str, usize); 21] = [
    ("Calibri", 7),
    ("Calibri Light", 7),
    ("Cambria", 8),
    ("Times New Roman", 13),
    ("Times", 13),
    ("Liberation Serif", 13),
    ("Tinos", 13),
    ("Georgia", 0),
    ("Garamond", 0),
    ("Arial", 12),
    ("Helvetica", 12),
    ("Liberation Sans", 12),
    ("Arimo", 12),
    ("Aptos", 3),
    ("Verdana", 15),
    ("Segoe UI", 4),
    ("Tahoma", 15),
    ("Courier New", 14),
    ("Courier", 14),
    ("Liberation Mono", 14),
    ("Consolas", 16),
];

/// Rows of the list: groups and, in them, families.
pub const GROUPS: [(&str, &str); 6] = [
    ("Omiljeni", "Favourites"),
    ("Sa serifima, za duži tekst", "Serif, for longer text"),
    ("Bez serifa", "Sans"),
    ("Jednake širine, za kod i kolone", "Mono, for code and columns"),
    ("Retro", "Retro"),
    ("Moji", "Mine"),
];
/// A row that is a group's name has this bit.
pub const GROUP: u8 = 0x80;
const IN: [u8; 17] = [1, 2, 1, 2, 2, 2, 2, 2, 1, 3, 3, 4, 2, 1, 3, 2, 3];
/// The person's choices: `favourite PT Serif`, `instead Calibri = Roboto`,
/// `group retro = Sysfont`, a line each.
const FILE: &str = "DH0:quillfonts.txt";

/// Why a name in a document shows in this font.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Here,
    /// As wide, letter by letter: the lines stay as they were.
    Wide,
    Like,
    Chosen,
    Unknown,
}

impl Why {
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            Why::Here => ("taj font je ovde", "the font itself is here"),
            Why::Wide => ("slova iste širine, redovi ostaju isti", "letters as wide, so lines stay as they were"),
            Why::Like => ("najsličniji ovde; redovi mogu da se pomere", "the most like it here; lines may move"),
            Why::Chosen => ("tvoj izbor", "your choice"),
            Why::Unknown => ("Neo ne zna taj font, pa stoji osnovni", "Neo does not know it, so the basic one stands"),
        }
    }
}

/// A font a document names, and the family that shows it.
#[derive(Clone, Copy)]
pub struct Named {
    pub name: Txt,
    pub family: u8,
    pub why: Why,
}

/// Families in the list, and every face: after the families come the bold
/// and italic ones.
const MOST: usize = 32;
pub const FACES: usize = 80;
/// Widths kept for the letters below this one (Latin and Cyrillic).
const KNOWN: usize = 0x500;
/// Pictures of letters: how many, and the room for their greys.
const GLYPHS: usize = 4096;
const INK_ROOM: usize = 5 << 20;

/// The little pictures (emoji): a face of no family, asked last.
const EMOJI: usize = FACES - 1;
/// Pairs of letters kept with their distance.
const PAIRS: usize = 8192;

#[derive(Clone, Copy)]
struct Pair {
    /// The face + 1, the two letters.
    key: u64,
    /// In 1/2048 of the size.
    k: i64,
}

struct Store {
    n: usize,
    name: [Txt; MOST],
    file: [Txt; FACES],
    /// Not tried yet, there, or not to be had.
    state: [u8; FACES],
    face: [Option<Outline<'static>>; FACES],
    bytes: [&'static [u8]; FACES],
    wide: [Option<&'static mut [u16]>; FACES],
    /// The letters side by side (step 1687), and the pairs asked for so far.
    shape: [Option<Shaper<'static>>; FACES],
    pairs: Option<&'static mut [Pair]>,
    /// Faces after the families, and for each family its face for plain,
    /// bold, italic and both (0: there is none of its own).
    cuts: usize,
    looks: [u8; FACES],
    cut: [[u8; 4]; MOST],
    shelf: Option<Shelf>,
    shell: Option<&'static Shell>,
    own: [u8; 2048],
    own_n: usize,
    rows: [u8; 80],
    rows_n: usize,
    /// Grows when a choice changes, so pages are laid out again.
    era: u32,
    named: [Named; 24],
    named_n: usize,
    /// The font in whose place one is being picked.
    asked: Txt,
}

static mut STORE: Store = Store {
    n: 0,
    name: [Txt::new(); MOST],
    file: [Txt::new(); FACES],
    state: [0; FACES],
    face: [None; FACES],
    bytes: [&[]; FACES],
    wide: [const { None }; FACES],
    shape: [None; FACES],
    pairs: None,
    cuts: 0,
    looks: [0; FACES],
    cut: [[0; 4]; MOST],
    shelf: None,
    shell: None,
    own: [0; 2048],
    own_n: 0,
    rows: [0; 80],
    rows_n: 0,
    era: 0,
    named: [Named { name: Txt::new(), family: 0, why: Why::Here }; 24],
    named_n: 0,
    asked: Txt::new(),
};

fn store() -> &'static mut Store {
    // Safe: Neo DOS runs one command at a time, and only Quill uses it.
    unsafe { &mut *core::ptr::addr_of_mut!(STORE) }
}

/// Memory of the program's own, zeroed, kept for good.
fn memory(bytes: usize) -> Option<&'static mut [u8]> {
    let pages = bytes.div_ceil(4096) as u64;
    let h = neo_rt::share(pages).ok()?;
    let p = neo_rt::map_device(h).ok()?;
    let _ = neo_rt::close(h);
    // Safe: just mapped, `pages` long, and never unmapped.
    Some(unsafe { core::slice::from_raw_parts_mut(p, pages as usize * 4096) })
}

/// Quill's fonts ready for use; false when not even the first can be read.
/// The shell must live as long as the fonts are used: `closed` lets go.
pub fn ready(shell: &Shell) -> bool {
    let s = store();
    // Safe: `closed` takes it away before the command ends.
    s.shell = Some(unsafe { &*(shell as *const Shell) });
    if s.n == 0 {
        for (k, (name, file)) in OWN.iter().enumerate() {
            s.name[k].push(name);
            // FONTS: said in full: only typed lines know the assigns.
            s.file[k].push("BOOT:fonts/");
            s.file[k].push(file);
            s.file[k].push(".ttf");
        }
        s.n = OWN.len();
        s.file[EMOJI].push("BOOT:fonts/NotoEmoji-Regular.ttf");
        for (family, which, file) in CUTS.iter() {
            s.add_cut(*family, *which, "BOOT:fonts/", file, ".ttf");
        }
    }
    // The families first, then their bold and italic files beside them.
    for styled in [false, true] {
        for folder in ["WORK:Fonts/", "DH0:Fonts/"] {
            crate::bridges::each_file(shell, folder, &mut |f| s.found(folder, f, styled));
        }
    }
    s.own_n = shell.read_all(FILE, &mut s.own).unwrap_or(0).min(s.own.len());
    s.sort();
    outline(0).is_some()
}

/// The person's lines that begin with `word`.
fn lines(word: &'static str) -> impl Iterator<Item = &'static str> {
    let s = store();
    let t = core::str::from_utf8(&s.own[..s.own_n]).unwrap_or("");
    t.lines().filter_map(move |l| l.strip_prefix(word)).map(str::trim)
}

fn known(name: &str) -> Option<usize> {
    let s = store();
    s.name[..s.n].iter().position(|n| n.as_str().eq_ignore_ascii_case(name))
}

pub fn favourite(family: usize) -> bool {
    lines("favourite ").any(|l| known(l) == Some(family))
}

/// A line of the person's taken out (`gone`) and another put in.
fn choose(gone: &dyn Fn(&str) -> bool, new: &[&str]) -> bool {
    let s = store();
    let Some(shell) = s.shell else { return false };
    let mut b = [0u8; 2048];
    let mut n = 0;
    let mut put = |t: &str| {
        if let Some(to) = b.get_mut(n..n + t.len()) {
            to.copy_from_slice(t.as_bytes());
            n += t.len();
        }
    };
    let was = core::str::from_utf8(&s.own[..s.own_n]).unwrap_or("");
    for l in was.lines().filter(|l| !l.is_empty() && !gone(l)) {
        [l, "\n"].iter().for_each(|t| put(t));
    }
    if !new.is_empty() {
        new.iter().chain(&["\n"]).for_each(|t| put(t));
    }
    let kept = shell.put(FILE, &b[..n]);
    (s.own, s.own_n) = (b, n);
    s.era += 1;
    s.sort();
    kept
}

/// The star of a family on or off.
pub fn star(family: usize) -> bool {
    let name = names()[family];
    let on = favourite(family);
    let gone = |l: &str| l.strip_prefix("favourite ").is_some_and(|n| known(n.trim()) == Some(family));
    let new = ["favourite ", name.as_str()];
    choose(&gone, if on { &[] } else { &new })
}

/// From now on `family` stands in for `name`; `None`: Neo's own choice.
pub fn instead(name: &str, family: Option<usize>) -> bool {
    let gone = |l: &str| {
        let was = l.strip_prefix("instead ").and_then(|l| l.split_once('='));
        was.is_some_and(|w| w.0.trim().eq_ignore_ascii_case(name))
    };
    match family.and_then(|k| names().get(k)) {
        Some(f) => choose(&gone, &["instead ", name, " = ", f.as_str()]),
        None => choose(&gone, &[]),
    }
}

pub fn era() -> u32 {
    store().era
}

/// The font one is being picked for, until the list closes.
pub fn ask(name: &str) {
    let t = &mut store().asked;
    *t = Txt::new();
    t.push(name);
}

pub fn asked() -> Txt {
    store().asked
}

/// The list: a group's number with `GROUP`, then its families.
pub fn rows() -> &'static [u8] {
    let s = store();
    &s.rows[..s.rows_n]
}

pub fn row_of(family: usize) -> usize {
    rows().iter().position(|r| *r as usize == family).unwrap_or(1)
}

/// The next row that is a font, over the names of groups.
pub fn next_row(at: usize, on: bool) -> usize {
    let (r, n) = (rows(), rows().len().max(1));
    let mut k = at;
    for _ in 0..n {
        k = if on { (k + 1) % n } else { (k + n - 1) % n };
        if r.get(k).is_some_and(|r| r & GROUP == 0) {
            break;
        }
    }
    k
}

/// What the fonts a text names are shown in; each once.
pub fn named(t: &str, sheet: &neo_page::rich::Sheet) -> &'static [Named] {
    store().named_n = 0;
    let mut add = |name: &str| {
        let s = store();
        if s.named_n == s.named.len() || s.named[..s.named_n].iter().any(|n| n.name.as_str().eq_ignore_ascii_case(name))
        {
            return;
        }
        let (family, why) = meant(name);
        let mut t = Txt::new();
        t.push(name);
        let s = store();
        s.named[s.named_n] = Named { name: t, family: family as u8, why };
        s.named_n += 1;
    };
    // The text's and the headings' own, then those in the text.
    sheet.s[..2].iter().filter_map(|a| a.font).for_each(&mut add);
    neo_page::rich::fonts_used(t, &mut add);
    last_named()
}

pub fn last_named() -> &'static [Named] {
    let s = store();
    &s.named[..s.named_n]
}

/// A font file anywhere as a family of the list for as long as the window
/// is open; its number.
pub fn peek(shell: &Shell, path: &str) -> Option<usize> {
    let s = store();
    if s.n >= MOST {
        return None;
    }
    let name = path.rsplit(['/', ':']).next().unwrap_or(path);
    let stem = name.rsplit_once('.').map_or(name, |x| x.0);
    let k = s.n;
    let _ = shell;
    (s.name[k], s.file[k]) = (Txt::new(), Txt::new());
    s.name[k].push(stem);
    s.file[k].push(path);
    (s.state[k], s.face[k], s.wide[k], s.shape[k], s.cut[k]) = (0, None, None, None, [0; 4]);
    s.n += 1;
    if outline(k).is_none() {
        s.n -= 1;
        return None;
    }
    s.sort();
    Some(k)
}

/// The one `peek` put there is gone from the list.
pub fn unpeek() {
    let s = store();
    s.n -= 1;
    s.state[s.n] = 0;
    // What was kept of its pairs and pictures belongs to no one now.
    s.pairs.iter_mut().for_each(|p| p.iter_mut().for_each(|p| p.key = 0));
    if let Some(s) = s.shelf.as_mut() {
        s.clear();
    }
    s.sort();
}

/// `Name-BoldItalic` is `Name`, bold and italic.
fn styled(stem: &str) -> (&str, usize) {
    let Some((family, end)) = stem.rsplit_once('-') else { return (stem, 0) };
    let which = [
        ("Regular", 0),
        ("Bold", BOLD),
        ("Italic", ITALIC),
        ("Oblique", ITALIC),
        ("BoldItalic", BOLD | ITALIC),
        ("BoldOblique", BOLD | ITALIC),
    ];
    which.iter().find(|w| w.0.eq_ignore_ascii_case(end)).map_or((stem, 0), |w| (family, w.1))
}

/// The same name, whether its words are apart or not.
fn alike(a: &str, b: &str) -> bool {
    let mut x = a.chars().filter(|c| *c != ' ');
    let mut y = b.chars().filter(|c| *c != ' ');
    loop {
        match (x.next(), y.next()) {
            (None, None) => return true,
            (Some(p), Some(q)) if p.eq_ignore_ascii_case(&q) => {}
            _ => return false,
        }
    }
}

impl Store {
    /// The rows of the list: favourites, then every group that has a font.
    fn sort(&mut self) {
        self.rows_n = 0;
        let group = |k: usize| {
            let said = lines("group ").filter_map(|l| l.split_once('=')).find(|l| known(l.1.trim()) == Some(k));
            let named = said.and_then(|l| {
                ["serif", "sans", "mono", "retro", "mine"].iter().position(|g| g.eq_ignore_ascii_case(l.0.trim()))
            });
            named.map_or(IN.get(k).copied().unwrap_or(5), |g| g as u8 + 1)
        };
        for g in 0..GROUPS.len() as u8 {
            let from = self.rows_n;
            for k in 0..self.n {
                if if g == 0 { favourite(k) } else { group(k) == g } {
                    if self.rows_n == from {
                        self.row(g | GROUP);
                    }
                    self.row(k as u8);
                }
            }
        }
    }

    fn row(&mut self, r: u8) {
        if let Some(to) = self.rows.get_mut(self.rows_n) {
            *to = r;
            self.rows_n += 1;
        }
    }

    fn add_cut(&mut self, family: usize, which: usize, folder: &str, stem: &str, end: &str) {
        let k = MOST + self.cuts;
        if k >= EMOJI || self.cut[family][which] != 0 {
            return;
        }
        self.file[k] = Txt::new();
        [folder, stem, end].iter().for_each(|t| self.file[k].push(t));
        self.state[k] = 0;
        (self.cut[family][which], self.looks[k]) = (k as u8, which as u8);
        self.cuts += 1;
    }

    /// A file in the user's own folder: a family, or a face of one.
    fn found(&mut self, folder: &str, f: &str, cuts: bool) {
        let ttf = f.len() > 4 && f.is_char_boundary(f.len() - 4) && f[f.len() - 4..].eq_ignore_ascii_case(".ttf");
        if !ttf || f.len() > 44 {
            return;
        }
        let (stem, end) = f.split_at(f.len() - 4);
        let (family, which) = styled(stem);
        if (which != 0) != cuts {
            return;
        }
        let known = |s: &Store, n: &str| s.name[..s.n].iter().position(|x| alike(x.as_str(), n));
        if which != 0 {
            if let Some(k) = known(self, family) {
                return self.add_cut(k, which, folder, stem, end);
            }
        }
        // A bold file with no family beside it is a font of its own.
        let name = if which == 0 { family } else { stem };
        if self.n >= MOST || known(self, name).is_some() {
            return;
        }
        let k = self.n;
        self.name[k] = Txt::new();
        self.name[k].push(name);
        self.file[k] = Txt::new();
        [folder, f].iter().for_each(|t| self.file[k].push(t));
        (self.state[k], self.cut[k]) = (0, [0; 4]);
        self.n += 1;
    }
}

/// The face for a family with this look, as near as there is one.
fn face_of(family: usize, style: usize) -> usize {
    let cut = store().cut.get(family).copied().unwrap_or([0; 4]);
    for want in [style, style & BOLD, style & ITALIC] {
        let k = cut[want] as usize;
        if want != 0 && k != 0 && outline(k).is_some() {
            return k;
        }
    }
    family
}

fn style_of(f: &Face) -> usize {
    f.bold as usize * BOLD + f.italic as usize * ITALIC
}

/// What a face lacks of the look asked for: Quill thickens it or leans it.
pub fn lacks(f: &Face, face: usize) -> (bool, bool) {
    let has = store().looks[face] as usize;
    (f.bold && has & BOLD == 0, f.italic && has & ITALIC == 0)
}

/// The families' real faces: plain, bold, italic, both.
pub fn cuts(family: usize) -> [bool; 4] {
    let c = store().cut[family];
    [true, c[1] != 0, c[2] != 0, c[3] != 0]
}

/// The names a family stands in for.
pub fn stands_for(family: usize) -> impl Iterator<Item = &'static str> {
    FOR.iter().filter(move |f| f.1 == family).map(|f| f.0)
}

/// Whether the family came from the user's own folder.
pub fn yours(family: usize) -> bool {
    family >= OWN.len()
}

/// The name of a face as a PDF keeps it: its file's, without the ending.
pub fn face_name(k: usize) -> &'static str {
    let t = store().file[k].as_str();
    let t = t.rsplit(['/', ':']).next().unwrap_or(t);
    t.rsplit_once('.').map_or(t, |x| x.0)
}

pub fn closed() {
    store().shell = None;
}

/// The names for the list, in order.
pub fn names() -> &'static [Txt] {
    let s = store();
    &s.name[..s.n]
}

/// What stands in for `name` when it is not here itself.
pub fn stand_in(name: &str) -> Option<&'static str> {
    if names().iter().any(|n| n.as_str().eq_ignore_ascii_case(name)) {
        return None;
    }
    Some(names()[index(name)].as_str())
}

fn index(name: &str) -> usize {
    meant(name).0
}

/// The family a name means here, and why.
fn meant(name: &str) -> (usize, Why) {
    let s = store();
    if name.is_empty() {
        return (0, Why::Here);
    }
    if let Some(k) = known(name) {
        return (k, Why::Here);
    }
    let own = lines("instead ").filter_map(|l| l.split_once('=')).find(|l| l.0.trim().eq_ignore_ascii_case(name));
    if let Some(k) = own.and_then(|l| known(l.1.trim())) {
        return (k, Why::Chosen);
    }
    // A name kept before step 1686 had the file's ending in it.
    if let Some(k) = s.name[..s.n].iter().position(|n| alike(n.as_str(), styled(name).0)) {
        return (k, Why::Here);
    }
    FOR.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map_or((0, Why::Unknown), |f| {
        let same = matches!(f.1, 7 | 8 | 12 | 13 | 14) && f.0 != "Calibri Light";
        (f.1, if same { Why::Wide } else { Why::Like })
    })
}

/// The font's outlines, read from its file the first time.
pub fn outline(k: usize) -> Option<&'static Outline<'static>> {
    let s = store();
    let k = if k < s.n || (MOST..MOST + s.cuts).contains(&k) || k == EMOJI { k } else { 0 };
    if s.state[k] == 0 {
        s.state[k] = 2;
        if let Some(d) = s.shell.and_then(|sh| load(sh, s.file[k].as_str())) {
            if let Some(f) = neo_font::Font::parse(d).ok().and_then(Outline::new) {
                if let Some(w) = memory(KNOWN * 2) {
                    // Safe: page aligned, KNOWN * 2 bytes long, any bits will do.
                    s.wide[k] = Some(unsafe { core::slice::from_raw_parts_mut(w.as_mut_ptr() as *mut u16, KNOWN) });
                }
                s.bytes[k] = d;
                s.shape[k] = Some(Shaper::new(&f.font));
                s.face[k] = Some(f);
                s.state[k] = 1;
            }
        }
    }
    s.face[k].as_ref()
}

fn load(shell: &Shell, file: &str) -> Option<&'static [u8]> {
    let to = crate::disc::big();
    let n = shell.read_all(file, to).filter(|n| *n > 0 && *n < to.len())?;
    let data = &to[..n];
    let own = memory(data.len())?;
    own[..data.len()].copy_from_slice(data);
    Some(&own[..data.len()])
}

/// The face a letter is really in: the one asked for, else the first that
/// has it (a Latin-only font in a Cyrillic word): the first two families,
/// DejaVu Sans with its signs, the little pictures, then every other font.
pub fn find(f: &Face, ch: char) -> (usize, u16) {
    let style = style_of(f);
    for family in [f.font as usize, 0, 3, SIGNS] {
        for k in [face_of(family, style), family] {
            if let Some(g) = outline(k).map(|o| o.font.glyph(ch)).filter(|g| *g != 0) {
                let local = cyrillic(ch) && !f.other;
                return (k, if local { store().shape[k].as_ref().map_or(g, |s| s.serbian(g)) } else { g });
            }
        }
    }
    let rest = core::iter::once(EMOJI).chain(OWN.len()..store().n).chain(1..OWN.len());
    for k in rest {
        if let Some(g) = outline(k).map(|o| o.font.glyph(ch)).filter(|g| *g != 0) {
            return (k, g);
        }
    }
    (0, 0)
}

/// DejaVu Sans among the families.
const SIGNS: usize = 15;

/// Letters a language may write its own way.
fn cyrillic(ch: char) -> bool {
    ('\u{400}'..'\u{530}').contains(&ch)
}

/// Signs that say how the one before them looks; they have no place.
pub fn unseen(ch: char) -> bool {
    matches!(ch, '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FE00}'..='\u{FE0F}' | '\u{1F3FB}'..='\u{1F3FF}')
}

/// Letters that grow together here (fi, fl): the face, the one letter they
/// make, and how many they are.
pub fn grown(f: &Face, mut next: impl Iterator<Item = char>) -> Option<(usize, u16, usize)> {
    let first = next.next().filter(|c| matches!(c, 'f' | 't' | 'T'))?;
    let (k, g) = find(f, first);
    let (mut all, mut n) = ([g, 0, 0], 1);
    for ch in next.take(2) {
        let (k2, g) = find(f, ch);
        if k2 != k {
            break;
        }
        all[n] = g;
        n += 1;
    }
    let (g, n) = store().shape[k].as_ref()?.grown(&all[..n])?;
    Some((k, g, n))
}

/// A letter as it will stand, for `FONTS SHAPE`.
pub struct Shaped<'t> {
    pub says: &'t str,
    pub many: usize,
    pub face: usize,
    pub glyph: u16,
    /// In 1/2048 of the size, and what the next letter moves it.
    pub wide: i32,
    pub pair: i32,
    pub serbian: bool,
}

pub fn shaped(f: &Face, t: &str, put: &mut dyn FnMut(&Shaped)) {
    let mut it = t.char_indices();
    while let Some((at, ch)) = it.next() {
        let (face, glyph, many) = match grown(f, t[at..].chars()) {
            Some(g) => g,
            None => (find(f, ch).0, find(f, ch).1, 1),
        };
        let (mut wide, mut last) = (units(f, ch).0, ch);
        for (_, z) in it.by_ref().take(many - 1) {
            wide += apart(f, last, z) + units(f, z).0;
            last = z;
        }
        let after = it.clone().next();
        let end = after.map_or(t.len(), |a| a.0);
        let pair = after.filter(|z| last != ' ' && z.1 != ' ').map_or(0, |z| apart(f, last, z.1));
        let plain = find(&Face { other: true, ..*f }, ch).1;
        put(&Shaped { says: &t[at..end], many, face, glyph, wide, pair, serbian: cyrillic(ch) && plain != glyph });
    }
}

/// How much further `z` stands for being next to `a`, in 1/2048 of the
/// size: the font's pair, or what the two grown together take.
fn apart(f: &Face, a: char, z: char) -> i32 {
    // A pair of digits stays as it is, so columns of numbers stay straight.
    if a.is_ascii_digit() && z.is_ascii_digit() {
        return 0;
    }
    let own = face_of(f.font as usize, style_of(f));
    let key = (own as u64 + 1) << 48 | (f.other as u64) << 47 | (a as u64) << 24 | z as u64;
    let at = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 51) as usize;
    let s = store();
    if s.pairs.is_none() {
        s.pairs = memory(PAIRS * core::mem::size_of::<Pair>()).map(|m| {
            // Safe: page aligned, as long as said, any bits will do.
            unsafe { core::slice::from_raw_parts_mut(m.as_mut_ptr() as *mut Pair, PAIRS) }
        });
    }
    if let Some(p) = s.pairs.as_ref().map(|p| p[at]).filter(|p| p.key == key) {
        return p.k as i32;
    }
    let (ka, ga) = find(f, a);
    let (kz, gz) = find(f, z);
    let mut v = 0;
    if let (true, Some(o), Some(sh)) = (ka == kz, outline(ka), store().shape[ka].as_ref()) {
        let units = match sh.grown(&[ga, gz]) {
            Some((g, 2)) if a == 'f' => o.advance(g) - o.advance(ga) - o.advance(gz),
            _ => sh.pair(ga, gz),
        };
        v = units * 2048 / o.em.max(1);
    }
    if let Some(p) = store().pairs.as_mut() {
        p[at] = Pair { key, k: v as i64 };
    }
    v
}

/// The letter's width in 1/2048 of its size, and whether it is thickened.
fn units(f: &Face, ch: char) -> (i32, bool) {
    let c = ch as usize;
    if unseen(ch) {
        return (0, false);
    }
    let own = face_of(f.font as usize, style_of(f));
    // The widths kept are the Serbian ones.
    let kept = !(f.other && cyrillic(ch));
    if let Some(w) = store().wide[own].as_ref().filter(|_| kept).and_then(|w| w.get(c)).filter(|w| **w != 0) {
        return (*w as i32 - 1, lacks(f, own).0);
    }
    let (k, g) = find(f, ch);
    let Some(o) = outline(k) else { return (1024, false) };
    let w = o.advance(g) * 2048 / o.em.max(1);
    if k == own && kept {
        if let Some(s) = store().wide[own].as_mut().and_then(|t| t.get_mut(c)) {
            *s = (w + 1).clamp(1, 65535) as u16;
        }
    }
    (w, lacks(f, k).0)
}

/// The page's measure of the fonts, on the screen, in the PDF and in print.
pub struct Fonts<'a> {
    pub shell: &'a Shell,
    pub folder: &'a str,
}

impl Types for Fonts<'_> {
    fn font(&self, name: &str) -> u8 {
        index(name) as u8
    }
    fn wide(&self, f: &Face, ch: char) -> i32 {
        let size = f.half as i32 * 10;
        let (w, thick) = units(f, ch);
        w * size / 2048 + if thick { size / 40 } else { 0 }
    }
    fn near(&self, f: &Face, a: char, z: char) -> i32 {
        apart(f, a, z) * f.half as i32 * 10 / 2048
    }
    fn tall(&self, f: &Face) -> (i32, i32) {
        let size = f.half as i32 * 10;
        outline(f.font as usize).map_or((size, size / 4), |o| (o.up * size / o.em, o.down * size / o.em))
    }
    fn picture(&self, file: &str) -> Option<(i32, i32)> {
        let path = beside(self.folder, file);
        crate::quillpics::size(self.shell, path.as_str()).map(|s| (s.0 as i32, s.1 as i32))
    }
}

/// A picture's file: beside the document unless its volume is said.
pub fn beside(folder: &str, file: &str) -> Txt {
    let mut path = Txt::new();
    if !file.contains(':') {
        path.push(if folder.is_empty() { "DH0:" } else { folder });
    }
    path.push(file);
    path
}

/// The picture of a letter, drawn the first time it is needed.
fn picture(font: usize, glyph: u16, cut: Cut) -> Option<(Shape, &'static [u8])> {
    let face = outline(font)?;
    let s = store();
    if s.shelf.is_none() {
        s.shelf = Shelf::new(memory(INK_ROOM)?, GLYPHS, 2 << 20);
    }
    s.shelf.as_mut()?.get(face, font as u8, glyph, cut)
}

/// Draws one letter: `x4` is a quarter of a pixel, `y` the line it stands
/// on, `size` 1/64 of a pixel.
#[allow(clippy::too_many_arguments)]
pub fn letter(c: &Canvas, f: &Face, ch: char, x4: i32, y: i32, size: u32, color: u32) {
    if ch == ' ' || ch == '\t' || unseen(ch) {
        return;
    }
    drawn(c, f, find(f, ch), x4, y, size, color);
}

/// A letter found already, or one that others grew into.
pub fn drawn(c: &Canvas, f: &Face, (font, glyph): (usize, u16), x4: i32, y: i32, size: u32, color: u32) {
    let (bold, slant) = lacks(f, font);
    let cut = Cut { size, bold, slant, part: (x4 & 3) as u8, fit: false };
    let Some((s, ink)) = picture(font, glyph, cut) else { return };
    let (x, y) = ((x4 >> 2) + s.x, y - s.y);
    c.ink(x, y, s.w, ink, contrast::ink(color));
}

/// How wide a line is, in pixels.
pub fn width(f: &Face, t: &str, px: i32) -> i32 {
    let mut x4 = 0;
    row(f, t, px, &mut |_, _, next| x4 = next);
    (x4 + 3) >> 2
}

/// A line of text at `x`, `y` in pixels; where it ends.
pub fn text(c: &Canvas, f: &Face, x: i32, y: i32, t: &str, px: i32, color: u32) -> i32 {
    let mut end = x * 4;
    row(f, t, px, &mut |g, at, next| {
        if let Some(g) = g {
            drawn(c, f, g, x * 4 + at, y, px as u32 * 64, color);
        }
        end = x * 4 + next;
    });
    (end + 3) >> 2
}

/// The letters of a line as they stand: the letter, where, and where the
/// next is, in quarters of a pixel.
fn row(f: &Face, t: &str, px: i32, put: &mut dyn FnMut(Option<(usize, u16)>, i32, i32)) {
    let (mut x, mut skip) = (0i32, 0);
    let mut it = t.chars();
    while let Some(ch) = it.next() {
        let after = it.clone().next();
        let mut w = units(f, ch).0;
        if let Some(z) = after.filter(|z| ch != ' ' && *z != ' ') {
            w += apart(f, ch, z);
        }
        let at = x * px / 512;
        x += w;
        let g = if skip > 0 {
            skip -= 1;
            None
        } else if let Some((k, g, n)) = grown(f, core::iter::once(ch).chain(it.clone())) {
            skip = n - 1;
            Some((k, g))
        } else {
            (ch != ' ' && !unseen(ch)).then(|| find(f, ch))
        };
        put(g, at, x * px / 512);
    }
}
