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
const OWN: [(&str, &str); 12] = [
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
];

/// Fonts Neo does not ship and what stands in for them; a document keeps
/// the name it came with.
const FOR: [(&str, usize); 17] = [
    ("Calibri", 7),
    ("Calibri Light", 7),
    ("Cambria", 8),
    ("Times New Roman", 0),
    ("Times", 0),
    ("Liberation Serif", 0),
    ("Georgia", 0),
    ("Garamond", 0),
    ("Arial", 3),
    ("Helvetica", 3),
    ("Liberation Sans", 3),
    ("Aptos", 3),
    ("Verdana", 3),
    ("Segoe UI", 4),
    ("Tahoma", 1),
    ("Courier New", 9),
    ("Liberation Mono", 9),
];

pub const MOST: usize = 28;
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
    file: [Txt; MOST],
    /// Not tried yet, there, or not to be had.
    state: [u8; MOST],
    face: [Option<Outline<'static>>; MOST],
    bytes: [&'static [u8]; MOST],
    wide: [Option<&'static mut [u16]>; MOST],
    glyphs: Option<&'static mut [Kept]>,
    ink: Option<&'static mut [u8]>,
    used: usize,
    count: usize,
    shell: Option<&'static Shell>,
}

static mut STORE: Store = Store {
    n: 0,
    name: [Txt::new(); MOST],
    file: [Txt::new(); MOST],
    state: [0; MOST],
    face: [None; MOST],
    bytes: [&[]; MOST],
    wide: [const { None }; MOST],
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
    }
    for folder in ["WORK:Fonts/", "DH0:Fonts/"] {
        crate::bridges::each_file(shell, folder, &mut |f| {
            let ttf = f.len() > 4 && f.is_char_boundary(f.len() - 4) && f[f.len() - 4..].eq_ignore_ascii_case(".ttf");
            if !ttf || s.n >= MOST || f.len() > 44 {
                return;
            }
            let stem = &f[..f.len() - 4];
            if s.name[..s.n].iter().any(|n| n.as_str().eq_ignore_ascii_case(stem)) {
                return;
            }
            s.name[s.n] = Txt::new();
            s.name[s.n].push(stem);
            s.file[s.n] = Txt::new();
            s.file[s.n].push(folder);
            s.file[s.n].push(f);
            s.state[s.n] = 0;
            s.n += 1;
        });
    }
    outline(0).is_some()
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
    FOR.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map_or(0, |f| f.1)
}

/// The font's outlines, read from its file the first time.
pub fn outline(k: usize) -> Option<&'static Outline<'static>> {
    let s = store();
    let k = if k < s.n { k } else { 0 };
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
    let (from, to) = crate::disc::big().split_at_mut(2 << 20);
    let mut packed = Txt::new();
    packed.push(file);
    packed.push(".z");
    // The big fonts are packed on BOOT: (step 1398).
    let data: &[u8] = match shell.read_all(file, to) {
        Some(n) if n > 0 && n < to.len() => &to[..n],
        _ => {
            let n = shell.read_all(packed.as_str(), from)?;
            let n = neo_zip::inflate::inflate(&from[..n], to).ok()?;
            &to[..n]
        }
    };
    let own = memory(data.len())?;
    own[..data.len()].copy_from_slice(data);
    Some(&own[..data.len()])
}

/// The font a letter is really in: the one asked for, else the first that
/// has it (a Latin-only font in a Cyrillic word).
pub fn find(font: usize, ch: char) -> (usize, u16) {
    for k in [font, 0, 3] {
        if let Some(g) = outline(k).map(|o| o.font.glyph(ch)).filter(|g| *g != 0) {
            return (k, g);
        }
    }
    (0, 0)
}

/// The letter's width in 1/2048 of its size.
fn units(font: usize, ch: char) -> i32 {
    let c = ch as usize;
    if let Some(w) = store().wide.get(font).and_then(|w| w.as_ref()).and_then(|w| w.get(c)).filter(|w| **w != 0) {
        return *w as i32 - 1;
    }
    let (k, g) = find(font, ch);
    let Some(o) = outline(k) else { return 1024 };
    let w = o.advance(g) * 2048 / o.em.max(1);
    if let Some(s) = store().wide.get_mut(font).and_then(|w| w.as_mut()).and_then(|t| t.get_mut(c)) {
        *s = (w + 1).clamp(1, 65535) as u16;
    }
    w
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
        units(f.font as usize, ch) * size / 2048 + if f.bold { size / 40 } else { 0 }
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
    let (font, glyph) = find(f.font as usize, ch);
    let cut = Cut { size, bold: f.bold, slant: f.italic, part: (x4 & 3) as u8 };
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

/// A line of text at `x`, `y` in pixels; where it ends.
pub fn text(c: &Canvas, f: &Face, x: i32, y: i32, t: &str, px: i32, color: u32) -> i32 {
    let mut x4 = x * 4;
    for ch in t.chars() {
        letter(c, f, ch, x4, y, px as u32 * 64, color);
        x4 += units(f.font as usize, ch) * px * 4 / 2048;
    }
    (x4 + 3) >> 2
}
