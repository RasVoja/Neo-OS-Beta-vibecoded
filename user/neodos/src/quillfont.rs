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

/// Families in the list, and every face: after the families come the bold
/// and italic ones.
const MOST: usize = 32;
pub const FACES: usize = 80;
/// Widths kept for the letters below this one (Latin and Cyrillic).
const KNOWN: usize = 0x500;
/// Pictures of letters: how many, and the room for their greys.
const GLYPHS: usize = 4096;
const INK_ROOM: usize = 5 << 20;

#[derive(Clone, Copy)]
struct Kept {
    key: u64,
    at: u32,
    shape: Shape,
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
    /// Faces after the families, and for each family its face for plain,
    /// bold, italic and both (0: there is none of its own).
    cuts: usize,
    looks: [u8; FACES],
    cut: [[u8; 4]; MOST],
    glyphs: Option<&'static mut [Kept]>,
    ink: Option<&'static mut [u8]>,
    used: usize,
    count: usize,
    shell: Option<&'static Shell>,
}

static mut STORE: Store = Store {
    n: 0,
    name: [Txt::new(); MOST],
    file: [Txt::new(); FACES],
    state: [0; FACES],
    face: [None; FACES],
    bytes: [&[]; FACES],
    wide: [const { None }; FACES],
    cuts: 0,
    looks: [0; FACES],
    cut: [[0; 4]; MOST],
    glyphs: None,
    ink: None,
    used: 0,
    count: 0,
    shell: None,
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
    outline(0).is_some()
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
    fn add_cut(&mut self, family: usize, which: usize, folder: &str, stem: &str, end: &str) {
        let k = MOST + self.cuts;
        if k >= FACES || self.cut[family][which] != 0 {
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
    let s = store();
    if let Some(k) = s.name[..s.n].iter().position(|n| n.as_str().eq_ignore_ascii_case(name)) {
        return k;
    }
    // A name kept before step 1686 had the file's ending in it.
    if let Some(k) = s.name[..s.n].iter().position(|n| alike(n.as_str(), styled(name).0)) {
        return k;
    }
    FOR.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map_or(0, |f| f.1)
}

/// The font's outlines, read from its file the first time.
pub fn outline(k: usize) -> Option<&'static Outline<'static>> {
    let s = store();
    let k = if k < s.n || (MOST..MOST + s.cuts).contains(&k) { k } else { 0 };
    if s.state[k] == 0 {
        s.state[k] = 2;
        if let Some(d) = s.shell.and_then(|sh| load(sh, s.file[k].as_str())) {
            if let Some(f) = neo_font::Font::parse(d).ok().and_then(Outline::new) {
                if let Some(w) = memory(KNOWN * 2) {
                    // Safe: page aligned, KNOWN * 2 bytes long, any bits will do.
                    s.wide[k] = Some(unsafe { core::slice::from_raw_parts_mut(w.as_mut_ptr() as *mut u16, KNOWN) });
                }
                s.bytes[k] = d;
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
/// has it (a Latin-only font in a Cyrillic word).
pub fn find(f: &Face, ch: char) -> (usize, u16) {
    let style = style_of(f);
    for family in [f.font as usize, 0, 3] {
        for k in [face_of(family, style), family] {
            if let Some(g) = outline(k).map(|o| o.font.glyph(ch)).filter(|g| *g != 0) {
                return (k, g);
            }
        }
    }
    (0, 0)
}

/// The letter's width in 1/2048 of its size, and whether it is thickened.
fn units(f: &Face, ch: char) -> (i32, bool) {
    let c = ch as usize;
    let own = face_of(f.font as usize, style_of(f));
    if let Some(w) = store().wide[own].as_ref().and_then(|w| w.get(c)).filter(|w| **w != 0) {
        return (*w as i32 - 1, lacks(f, own).0);
    }
    let (k, g) = find(f, ch);
    let Some(o) = outline(k) else { return (1024, false) };
    let w = o.advance(g) * 2048 / o.em.max(1);
    if k == own {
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
    let s = store();
    if s.glyphs.is_none() {
        let m = memory(GLYPHS * core::mem::size_of::<Kept>())?;
        // Safe: page aligned and long enough; zeroes are an empty `Kept`.
        s.glyphs = Some(unsafe { core::slice::from_raw_parts_mut(m.as_mut_ptr() as *mut Kept, GLYPHS) });
        s.ink = Some(memory(INK_ROOM)?);
    }
    let (table, ink) = (s.glyphs.as_mut()?, s.ink.as_mut()?);
    let key = 1u64 << 63
        | glyph as u64
        | (font as u64) << 16
        | (cut.bold as u64) << 24
        | (cut.slant as u64) << 25
        | (cut.part as u64) << 26
        | (cut.size as u64 & 0xFFFF_FFFF) << 28;
    let mut at = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 52) as usize % GLYPHS;
    while table[at].key != 0 {
        if table[at].key == key {
            let k = table[at];
            let n = (k.shape.w * k.shape.h) as usize;
            return Some((k.shape, &ink[k.at as usize..k.at as usize + n]));
        }
        at = (at + 1) % GLYPHS;
    }
    // Scratch for the shape at the end of the room, four bytes a cell.
    const ROOM: usize = 2 << 20;
    if s.count >= GLYPHS * 3 / 4 || s.used + (ROOM / 4) > INK_ROOM - ROOM {
        table.iter_mut().for_each(|k| k.key = 0);
        (s.used, s.count) = (0, 0);
        at = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 52) as usize % GLYPHS;
    }
    let (ink, room) = ink.split_at_mut(INK_ROOM - ROOM);
    // Safe: page aligned (the room is whole megabytes from a page's start).
    let room = unsafe { core::slice::from_raw_parts_mut(room.as_mut_ptr() as *mut i32, ROOM / 4) };
    let shape = outline(font)?.draw(glyph, cut, room, &mut ink[s.used..])?;
    let n = (shape.w * shape.h) as usize;
    table[at] = Kept { key, at: s.used as u32, shape };
    s.count += 1;
    s.used += n;
    Some((shape, &ink[s.used - n..s.used]))
}

/// Draws one letter: `x4` is a quarter of a pixel, `y` the line it stands
/// on, `size` 1/64 of a pixel.
#[allow(clippy::too_many_arguments)]
pub fn letter(c: &Canvas, f: &Face, ch: char, x4: i32, y: i32, size: u32, color: u32) {
    if ch == ' ' || ch == '\t' {
        return;
    }
    let (font, glyph) = find(f, ch);
    let (bold, slant) = lacks(f, font);
    let cut = Cut { size, bold, slant, part: (x4 & 3) as u8 };
    let Some((s, ink)) = picture(font, glyph, cut) else { return };
    let (x, y) = ((x4 >> 2) + s.x, y - s.y);
    let color = contrast::ink(color);
    let (cr, cg, cb) = (color >> 16 & 255, color >> 8 & 255, color & 255);
    let (x0, y0, x1, y1) = c.clip();
    if x >= x1 || x + s.w <= x0 {
        return;
    }
    for yy in y.max(y0)..(y + s.h).min(y1) {
        let row = &ink[((yy - y) * s.w) as usize..][..s.w as usize];
        for (k, &a) in row.iter().enumerate() {
            let xx = x + k as i32;
            match a {
                0 => {}
                255 => c.put(xx, yy, color),
                a if xx >= x0 && xx < x1 => {
                    let b = c.get(xx, yy);
                    let a = a as u32 + (a as u32 >> 7);
                    let mix = |new: u32, old: u32| (new * a + old * (256 - a)) >> 8;
                    let rgb = mix(cr, b >> 16 & 255) << 16 | mix(cg, b >> 8 & 255) << 8 | mix(cb, b & 255);
                    c.put(xx, yy, rgb);
                }
                _ => {}
            }
        }
    }
}

/// How wide a line is, in pixels.
pub fn width(f: &Face, t: &str, px: i32) -> i32 {
    (t.chars().map(|ch| units(f, ch).0 * px * 4 / 2048).sum::<i32>() + 3) >> 2
}

/// A line of text at `x`, `y` in pixels; where it ends.
pub fn text(c: &Canvas, f: &Face, x: i32, y: i32, t: &str, px: i32, color: u32) -> i32 {
    let mut x4 = x * 4;
    for ch in t.chars() {
        letter(c, f, ch, x4, y, px as u32 * 64, color);
        x4 += units(f, ch).0 * px * 4 / 2048;
    }
    (x4 + 3) >> 2
}
