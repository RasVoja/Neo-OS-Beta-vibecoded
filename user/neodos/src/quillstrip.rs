//! The strip of the page view (steps 1602 to 1608): the style, the font
//! and the size with their lists, the looks of letters, alignment, lists,
//! a table, a picture, the paragraph, the page and templates.
//!
//! End user: press a button; the right button on one says what it is.
//! Power user: F6 and the arrows walk the strip, and each button is a key
//! (`F1` lists them).
//!
//! Inspired by: Word 6's formatting toolbar (1993), Final Writer's strip
//! (Amiga, 1993).

use crate::quillpage::{Page, SB};
use crate::quillpaper::Set;
use crate::quillwin::{w, Doc, ACCENT, BAR, INK, TB};
use neo_gfx::{Canvas, Pen};
use neo_page::rich::Align;
use neo_page::{What, COLOR};

pub struct Button {
    pub sr: &'static str,
    pub en: &'static str,
    wide: i32,
    /// The gap after it.
    gap: i32,
    pub keys: &'static [u8],
}

const fn b(sr: &'static str, en: &'static str, wide: i32, gap: i32, keys: &'static [u8]) -> Button {
    Button { sr, en, wide, gap, keys }
}

pub const ALL: [Button; 20] = [
    b("Stil pasusa (Tekst, Naslov…)", "The paragraph's style", 90, 1, b"\x1b{a"),
    b("Font", "The font", 108, 1, b"\x1b{b"),
    b("Veličina slova", "The size of the letters", 40, 4, b"\x1b{c"),
    b("Podebljano, Ctrl+B", "Bold, Ctrl+B", 20, 1, b"\x02"),
    b("Kurziv, Ctrl+I", "Italics, Ctrl+I", 20, 1, b"\x1bOe"),
    b("Podvučeno", "Underlined", 20, 1, b"\x1b{f"),
    b("Boja slova", "The colour of the letters", 24, 1, b"\x1b{d"),
    b("Marker", "The marker", 24, 4, b"\x1b{e"),
    b("Levo", "Left", 20, 1, b"\x1b{g"),
    b("Sredina", "Centre", 20, 1, b"\x1b{h"),
    b("Desno", "Right", 20, 1, b"\x1b{i"),
    b("Obe ivice", "Justified", 20, 4, b"\x1b{j"),
    b("Lista sa tačkama", "A list with dots", 20, 1, b"\x1bOh"),
    b("Lista sa brojevima", "A numbered list", 20, 4, b"\x1bOi"),
    b("Tabela", "A table", 20, 1, b"\x1b{m"),
    b("Slika", "A picture", 20, 1, b"\x1bOn"),
    b("Pasus: razmaci, uvlake, prored", "Paragraph: spaces, indents", 20, 1, b"\x1b{k"),
    b("Stranica: papir, margine, zaglavlje", "Page: paper, margins, header", 20, 1, b"\x1b{l"),
    b("Nov dokument iz šablona", "A new document from a template", 20, 4, b"\x1b{t"),
    b("Sledeći prikaz: nacrt, oznake (F5)", "The next view: draft, marks (F5)", 20, 0, b"\x1bOT"),
];

pub fn at(k: usize) -> (i32, i32) {
    let x: i32 = ALL[..k].iter().map(|b| b.wide + b.gap).sum();
    (x + 4, ALL[k].wide)
}

pub fn hit(x: i32) -> Option<usize> {
    (0..ALL.len()).find(|&k| {
        let (bx, bw) = at(k);
        x >= bx && x < bx + bw
    })
}

/// The place of the button that types these keys, for its panel.
pub fn under(keys: &[u8]) -> i32 {
    if crate::quilltabs::on() {
        return crate::quilltabs::under(keys).unwrap_or(4);
    }
    ALL.iter().position(|b| b.keys == keys).map_or(4, |k| at(k).0)
}

pub fn draw(p: &Page, c: &Canvas, doc: &Doc, s: &Set) {
    c.rect(0, TB, w(), SB, BAR);
    c.rect(0, TB + SB - 1, w(), 1, 0xC8C4BA);
    let (font, half, look) = p.face_at(doc, s);
    let block = p.block(doc);
    let own = neo_page::attrs(s.t, s.kind, &block);
    let style = neo_page::style_of(s.t, s.kind, &block);
    let align = own.align.or(s.sheet.get(style).align).unwrap_or(Align::Left);
    for (k, b) in ALL.iter().enumerate() {
        let lit = match k {
            3 => p.lit(&look, 0) && !matches!(block.what, What::Head(_)),
            4 => p.lit(&look, 1),
            5 => look.under,
            8 => align == Align::Left,
            9 => align == Align::Center,
            10 => align == Align::Right,
            11 => align == Align::Justify,
            12 => matches!(block.what, What::Item { number: 0, tick: 0, .. }),
            13 => matches!(block.what, What::Item { number: 1.., .. }),
            14 => matches!(block.what, What::Cell { .. }),
            15 => block.what == What::Picture,
            _ => false,
        };
        let (x, _) = at(k);
        let y = TB + 2;
        let (bw, bh) = (b.wide, SB - 6);
        c.rect(x, y, bw, bh, if lit { ACCENT } else { 0xF4F2EC });
        c.frame(x, y, bw, bh, if p.strip == Some(k) { INK } else { 0xB8B4AA });
        if p.strip == Some(k) {
            c.frame(x + 1, y + 1, bw - 2, bh - 2, INK);
        }
        let ink = if lit { 0xFFFFFF } else { INK };
        let row = |x: i32, y: i32, long: i32| c.rect(x, y, long, 1, ink);
        match k {
            0..=2 => {
                let mut t = crate::Txt::new();
                match k {
                    0 => t = crate::quillstyle::name(style),
                    1 => t.push(font.as_str()),
                    _ => neo_page::rich::hundredths(half as i32 * 50, &mut |s| t.push(s)),
                }
                c.set_clip((x + 2, y, bw - 14, bh));
                c.label(x + 4, y + 1, t.as_str(), ink);
                c.clear_clip();
                // The small arrow of a list.
                (0..4).for_each(|r| c.rect(x + bw - 11 + r, y + 7 + r, 7 - 2 * r, 1, ink));
            }
            3 | 4 => {
                let pen = Pen { size: 16, bold: k == 3, italic: k == 4 };
                c.glyph(x + 6, y + 1, if k == 3 { 'B' } else { 'I' }, pen, ink);
            }
            5 => {
                c.text(x + 6, y - 1, "U", 1, ink);
                row(x + 5, y + 15, 10);
            }
            6 => {
                c.text(x + 8, y - 2, "A", 1, ink);
                c.paint(x + 5, y + 13, 14, 3, if look.color & COLOR != 0 { look.color & 0xFFFFFF } else { 0x1a1a1a });
            }
            7 => {
                // A pen with a wide point.
                c.line(x + 9, y + 9, x + 15, y + 3, 3, ink);
                c.paint(x + 5, y + 13, 14, 3, if look.mark & COLOR != 0 { look.mark & 0xFFFFFF } else { 0xfff59a });
            }
            8..=11 => {
                for r in 0..5 {
                    let long = if r % 2 == 0 || k == 11 { 12 } else { 7 };
                    let shift = match k {
                        9 => (12 - long) / 2,
                        10 => 12 - long,
                        _ => 0,
                    };
                    row(x + 4 + shift, y + 3 + r * 3, long);
                }
            }
            12 | 13 => {
                for r in 0..3 {
                    row(x + 9, y + 4 + r * 5, 8);
                    if k == 12 {
                        c.rect(x + 4, y + 3 + r * 5, 3, 3, ink);
                    } else {
                        c.rect(x + 5, y + 2 + r * 5, 1, 4, ink);
                    }
                }
            }
            14 => {
                c.frame(x + 3, y + 3, 14, 12, ink);
                row(x + 3, y + 7, 14);
                row(x + 3, y + 11, 14);
                c.rect(x + 8, y + 3, 1, 12, ink);
                c.rect(x + 12, y + 3, 1, 12, ink);
            }
            15 => {
                c.frame(x + 3, y + 3, 14, 12, ink);
                c.rect(x + 12, y + 5, 2, 2, ink);
                c.line(x + 4, y + 13, x + 8, y + 8, 1, ink);
                c.line(x + 8, y + 8, x + 13, y + 13, 1, ink);
            }
            16 => {
                // The paragraph sign.
                c.rect(x + 5, y + 4, 5, 5, ink);
                c.rect(x + 7, y + 3, 8, 1, ink);
                c.rect(x + 10, y + 3, 1, 12, ink);
                c.rect(x + 13, y + 3, 1, 12, ink);
            }
            17 => {
                c.frame(x + 4, y + 2, 12, 14, ink);
                c.frame(x + 6, y + 4, 8, 10, 0x9A968C);
            }
            18 => {
                c.frame(x + 4, y + 2, 12, 14, ink);
                c.rect(x + 9, y + 5, 2, 8, ink);
                c.rect(x + 6, y + 8, 8, 2, ink);
            }
            _ => {
                // An eye.
                c.line(x + 3, y + 9, x + 10, y + 5, 1, ink);
                c.line(x + 10, y + 5, x + 16, y + 9, 1, ink);
                c.line(x + 3, y + 9, x + 10, y + 13, 1, ink);
                c.line(x + 10, y + 13, x + 16, y + 9, 1, ink);
                c.disc(x + 10, y + 9, 2, ink);
            }
        }
    }
}
