//! Smooth letters for the screen (step 1683): a shelf that keeps the
//! pictures of the letters drawn so far, and a font at the size of the
//! menus, sharp at every scale.
//!
//! The heights are fitted to whole pixels (the line, the small letters, the
//! capitals), as light hinting does; the widths stay as the font has them.
//!
//! Inspired by: ttf.library on AmigaOS 3.5 (1999), FreeType's light hinting
//! (1996 on).

use crate::draw::{Cut, Face, Shape};
use crate::Font;

#[derive(Clone, Copy)]
struct Kept {
    key: u64,
    at: u32,
    shape: Shape,
}

/// Pictures of letters in memory that lives as long as the program.
pub struct Shelf {
    table: &'static mut [Kept],
    ink: &'static mut [u8],
    room: &'static mut [i32],
    used: usize,
    count: usize,
}

impl Shelf {
    /// `memory`: zeroed, on a page's start. Places for `letters` (a power
    /// of two) and `room` bytes (a multiple of four) to draw in are taken
    /// from it, the rest is for the pictures.
    pub fn new(memory: &'static mut [u8], letters: usize, room: usize) -> Option<Shelf> {
        let first = letters * core::mem::size_of::<Kept>();
        let (table, rest) = memory.split_at_mut_checked(first)?;
        let (work, ink) = rest.split_at_mut_checked(room)?;
        if !letters.is_power_of_two()
            || ink.is_empty()
            || table.as_ptr() as usize % core::mem::align_of::<Kept>() != 0
            || work.as_ptr() as usize % 4 != 0
        {
            return None;
        }
        // Safe: aligned and long enough, checked above; zeroes (or any bits)
        // are a good value of both.
        let (table, work) = unsafe {
            (
                core::slice::from_raw_parts_mut(table.as_mut_ptr() as *mut Kept, letters),
                core::slice::from_raw_parts_mut(work.as_mut_ptr() as *mut i32, room / 4),
            )
        };
        Some(Shelf { table, ink, room: work, used: 0, count: 0 })
    }

    /// Everything is drawn anew: another font stands under the same number.
    pub fn clear(&mut self) {
        self.table.iter_mut().for_each(|k| k.key = 0);
        (self.used, self.count) = (0, 0);
    }

    /// The picture of a letter, drawn the first time it is needed; `font`
    /// is the caller's number for `face`.
    pub fn get(&mut self, face: &Face, font: u8, glyph: u16, cut: Cut) -> Option<(Shape, &[u8])> {
        let key = 1u64 << 63
            | glyph as u64
            | (font as u64) << 16
            | (cut.bold as u64) << 24
            | (cut.slant as u64) << 25
            | (cut.part as u64 & 3) << 26
            | (cut.fit as u64) << 28
            | (cut.size as u64 & 0xFFFF_FFFF) << 29;
        let n = self.table.len();
        let place = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as usize % n;
        let mut at = place;
        while self.table[at].key != 0 {
            if self.table[at].key == key {
                let k = self.table[at];
                let area = (k.shape.w * k.shape.h) as usize;
                return Some((k.shape, &self.ink[k.at as usize..k.at as usize + area]));
            }
            at = (at + 1) % n;
        }
        let shape = match face.draw(glyph, cut, self.room, &mut self.ink[self.used..]) {
            Some(s) if self.count < n * 3 / 4 => s,
            // Full: begin again with this one.
            _ => {
                self.clear();
                at = place;
                face.draw(glyph, cut, self.room, self.ink)?
            }
        };
        let (from, area) = (self.used, (shape.w * shape.h) as usize);
        self.table[at] = Kept { key, at: from as u32, shape };
        self.count += 1;
        self.used += area;
        Some((shape, &self.ink[from..from + area]))
    }
}

/// One font at the menus' size.
pub struct Book {
    shelf: Shelf,
    face: Option<Face<'static>>,
    /// The size in 1/64 of a pixel at scale 1.
    size: u32,
    /// Every letter in a cell of 8 pixels, for text in columns.
    cell: bool,
}

impl Book {
    pub fn new(memory: &'static mut [u8]) -> Option<Book> {
        // Large enough for a letter of 64 pixels.
        Some(Book { shelf: Shelf::new(memory, 2048, 64 << 10)?, face: None, size: 13 * 64, cell: false })
    }

    /// `px64`: the size in 1/64 of a pixel; 0 with `cell`: as large as the
    /// cell is wide. False when the font has no outlines.
    pub fn set(&mut self, font: &'static [u8], px64: u32, cell: bool) -> bool {
        self.shelf.clear();
        self.face = Font::parse(font).ok().and_then(Face::new);
        self.cell = cell;
        self.size = match &self.face {
            Some(f) if cell && px64 == 0 => {
                (8 * 64 * f.em / f.advance(f.font.glyph('0')).max(1)).clamp(8 * 64, 20 * 64) as u32
            }
            _ => px64.clamp(6 * 64, 40 * 64),
        };
        self.face.is_some()
    }

    /// How far the next letter is at scale `k`, in quarters of a pixel.
    /// `None`: the font has no such letter.
    pub fn wide(&self, ch: char, k: i32) -> Option<i32> {
        let f = self.face.as_ref()?;
        let g = f.font.glyph(ch);
        if g == 0 {
            return None;
        }
        if self.cell {
            return Some(32 * k);
        }
        let size = self.size as i32 * k;
        Some((f.advance(g) * size / 16 + f.em / 2) / f.em)
    }

    /// The picture of a letter at scale `k` that begins `part` quarters
    /// into a pixel.
    pub fn letter(&mut self, ch: char, k: i32, part: u8) -> Option<(Shape, &[u8])> {
        let f = self.face?;
        let g = f.font.glyph(ch);
        if g == 0 {
            return None;
        }
        let cut = Cut { size: self.size * k.max(1) as u32, part, fit: true, ..Cut::default() };
        self.shelf.get(&f, 0, g, cut)
    }
}
