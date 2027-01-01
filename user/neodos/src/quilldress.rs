//! The small windows of Quill's page view (steps 1602 to 1611): the lists
//! of styles, fonts, sizes, zoom, table and picture work, the colours, the
//! grid for a new table, and the forms for a paragraph, the page and
//! printing, with a small picture of what the numbers do.
//!
//! End user: they open under the button pressed. Power user: the arrows,
//! Enter and Esc work in each, and a size, a colour (`#2040a0`) or a
//! length (`2.5`) can be typed.
//!
//! Inspired by: MacWrite Pro's palettes (1993), Word's table grid (1991),
//! Final Writer's requesters (Amiga, 1993).

use crate::quillpaper::{Zoom, ZOOMS};
use crate::quillstyle::{NAMES, SETS};
use crate::quillwin::{h, w, ACCENT, INK, LH, MUTED, SELECT};
use crate::{quillfont, tr, Txt};
use core::fmt::Write;
use neo_gfx::Canvas;
use neo_page::sheet::{Face, Types};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Styles,
    Fonts,
    /// The fonts of the document and what shows them.
    Used,
    Sizes,
    Colour,
    Marker,
    Zoom,
    Grid,
    Table,
    Picture,
    Para,
    Paper,
    Print,
    Count,
    Templates,
}

/// What a panel gives back.
pub enum Answer {
    /// It stays open.
    Stay,
    Close,
    /// A row, a colour, or a grid (rows * 16 + columns).
    Pick(u32),
    /// The form's OK.
    Form,
}

pub const SIZES: [u16; 17] = [8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 24, 28, 32, 36, 48, 60, 72];

pub const TABLE: [(&str, &str); 13] = [
    ("Red iznad", "Row above"),
    ("Red ispod", "Row below"),
    ("Kolona desno", "Column to the right"),
    ("Obriši red", "Delete the row"),
    ("Obriši kolonu", "Delete the column"),
    ("Spoji sa desnim poljem", "Merge with the cell to the right"),
    ("Spoji sa poljem ispod", "Merge with the cell below"),
    ("Šira kolona", "Wider column"),
    ("Uža kolona", "Narrower column"),
    ("Pune ivice", "Full borders"),
    ("Svetle ivice", "Light borders"),
    ("Bez ivica", "No borders"),
    ("Ukloni tabelu", "Remove the table"),
];

pub const PICTURE: [(&str, &str); 9] = [
    ("Manja", "Smaller"),
    ("Veća", "Larger"),
    ("Pola širine teksta", "Half the width of the text"),
    ("Cela širina teksta", "The full width of the text"),
    ("Svoja veličina", "Its own size"),
    ("U redu, tekst iznad i ispod", "In line, text above and below"),
    ("Levo, tekst pored", "At the left, text beside it"),
    ("Desno, tekst pored", "At the right, text beside it"),
    ("Potpis ispod slike…", "The words under it…"),
];

/// 40 colours: greys, then five rows from dark to light.
pub const PALETTE: [u32; 40] = [
    0x000000, 0x404040, 0x707070, 0x9a9a9a, 0xc0c0c0, 0xdddddd, 0xf0f0f0, 0xffffff, //
    0x7a0f1c, 0x8a4a00, 0x7a6a00, 0x1f5e1f, 0x0f5a5a, 0x1b3f7a, 0x4a2a80, 0x7a1f5a, //
    0xc00020, 0xd97800, 0xc9a800, 0x2f8f2f, 0x1a9090, 0x2f6fd0, 0x7048c0, 0xc03890, //
    0xf08090, 0xf8b860, 0xf0dc50, 0x88cc88, 0x78c8c8, 0x88b0f0, 0xb090e8, 0xec90c8, //
    0xfde0e4, 0xfdebd0, 0xfff59a, 0xdcf2dc, 0xd4f0f0, 0xdde9fc, 0xe9e0fa, 0xfae0f0,
];

impl Field {
    /// The word of a choice.
    pub fn word(&self) -> Txt {
        match self.kind {
            Kind::Pick(l) => l.get(self.v as usize).map_or(Txt::new(), |p| tr(p.0, p.1)),
            _ => Txt::new(),
        }
    }
}

/// How a number is written and counted.
#[derive(Clone, Copy, PartialEq)]
pub enum Unit {
    /// Twips as centimetres or inches.
    Long,
    /// Twips as points.
    Points,
    Hundredths,
    Whole,
}

#[derive(Clone, Copy)]
pub enum Kind {
    Pick(&'static [(&'static str, &'static str)]),
    Num(Unit, i32, i32),
    /// Words, in `Panel::words`.
    Words(usize),
}

#[derive(Clone, Copy)]
pub struct Field {
    pub name: (&'static str, &'static str),
    pub kind: Kind,
    pub v: i32,
}

pub const ALIGN: [(&str, &str); 4] =
    [("levo", "left"), ("sredina", "centre"), ("desno", "right"), ("obe ivice", "justified")];
const YES: [(&str, &str); 2] = [("ne", "no"), ("da", "yes")];
pub const PAPERS: [(&str, &str); 3] = [("A4", "A4"), ("Letter", "Letter"), ("A5", "A5")];
const TURN: [(&str, &str); 2] = [("uspravno", "portrait"), ("položeno", "landscape")];
const FIRST: [(&str, &str); 2] = [("kao ostale", "as the others"), ("bez zaglavlja", "without header")];
const JOB: [(&str, &str); 3] =
    [("PDF fajl", "PDF file"), ("posao za štampač (PCL)", "printer job (PCL)"), ("posao 600 dpi", "job at 600 dpi")];

const fn field(sr: &'static str, en: &'static str, kind: Kind) -> Field {
    Field { name: (sr, en), kind, v: 0 }
}

pub const PARA: [Field; 8] = [
    field("Poravnanje", "Alignment", Kind::Pick(&ALIGN)),
    field("Prored", "Line spacing", Kind::Num(Unit::Hundredths, 50, 500)),
    field("Razmak iznad (pt)", "Space above (pt)", Kind::Num(Unit::Points, 0, 2880)),
    field("Razmak ispod (pt)", "Space below (pt)", Kind::Num(Unit::Points, 0, 2880)),
    field("Prvi red", "First line", Kind::Num(Unit::Long, -3000, 5670)),
    field("Uvlaka levo", "Left indent", Kind::Num(Unit::Long, 0, 5670)),
    field("Uvlaka desno", "Right indent", Kind::Num(Unit::Long, 0, 5670)),
    field("Počinje novu stranu", "Starts a new page", Kind::Pick(&YES)),
];

pub const PAGE: [Field; 9] = [
    field("Papir", "Paper", Kind::Pick(&PAPERS)),
    field("Položaj", "Turned", Kind::Pick(&TURN)),
    field("Margina gore", "Top margin", Kind::Num(Unit::Long, 0, 5000)),
    field("Margina desno", "Right margin", Kind::Num(Unit::Long, 0, 5000)),
    field("Margina dole", "Bottom margin", Kind::Num(Unit::Long, 0, 5000)),
    field("Margina levo", "Left margin", Kind::Num(Unit::Long, 0, 5000)),
    field("Zaglavlje", "Header", Kind::Words(0)),
    field("Podnožje", "Footer", Kind::Words(1)),
    field("Prva strana", "First page", Kind::Pick(&FIRST)),
];

pub const PRINT: [Field; 3] = [
    field("Od strane", "From page", Kind::Num(Unit::Whole, 1, 999)),
    field("Do strane", "To page", Kind::Num(Unit::Whole, 1, 999)),
    field("Pravi", "Makes", Kind::Pick(&JOB)),
];

const MOST: usize = 9;

pub struct Panel {
    pub what: What,
    /// The row, the field or the colour the arrows are on.
    pub sel: usize,
    top: usize,
    pub field: [Field; MOST],
    pub fields: usize,
    pub words: [Txt; 2],
    /// Digits or a colour being typed.
    typed: Txt,
    /// Under this place of the strip.
    x: i32,
    /// Lower, when the small bar opened it (step 1677).
    y: i32,
    /// The counting window's numbers: pages, words, letters, without
    /// spaces, paragraphs, minutes; twice, all and marked.
    pub counted: [[u32; 5]; 2],
    /// Bytes of text, and the milliseconds opening took (step 1660).
    pub size: (usize, u32),
    /// The owner's own templates.
    pub mine: [Txt; crate::quillcmd::OWN],
    pub mine_n: usize,
    /// The arrows or the pointer chose the row: it is tried on the text
    /// (step 1681).
    tried: bool,
}

const ROW: i32 = 22;

impl Panel {
    pub fn new(what: What, x: i32) -> Panel {
        let from: &[Field] = match what {
            What::Para => &PARA,
            What::Paper => &PAGE,
            What::Print => &PRINT,
            _ => &[],
        };
        let mut f = [PRINT[0]; MOST];
        f[..from.len()].copy_from_slice(from);
        Panel {
            what,
            sel: 0,
            top: 0,
            field: f,
            fields: from.len(),
            words: [Txt::new(); 2],
            typed: Txt::new(),
            x,
            y: 0,
            counted: [[0; 5]; 2],
            size: (0, 0),
            mine: [Txt::new(); crate::quillcmd::OWN],
            mine_n: 0,
            tried: false,
        }
    }

    /// At the small bar, when that opened it.
    pub fn near(mut self, at: Option<(i32, i32)>) -> Panel {
        if let Some((x, y)) = at {
            (self.x, self.y) = (x, y);
        }
        self
    }

    fn rows(&self) -> usize {
        match self.what {
            What::Styles => NAMES.len() + SETS.len(),
            What::Fonts => quillfont::rows().len(),
            What::Used => quillfont::last_named().len(),
            What::Sizes => SIZES.len(),
            What::Zoom => ZOOMS.len() + 2,
            What::Table => TABLE.len(),
            What::Picture => PICTURE.len(),
            What::Templates => crate::quilltemplates::ALL.len() + self.mine_n + 1,
            _ => 0,
        }
    }

    fn row_tall(&self) -> i32 {
        match self.what {
            What::Styles | What::Fonts => 24,
            What::Used => 42,
            _ => 18,
        }
    }

    /// Rows that fit in the window.
    fn fit(&self) -> usize {
        let (_, y, _, _) = self.frame_at();
        (((h() - LH - 14 - y) / self.row_tall()) as usize).clamp(3, self.rows().max(3)).min(self.rows())
    }

    fn frame_at(&self) -> (i32, i32, i32, i32) {
        let y = (crate::quillpaper::top(false) + 2).max(self.y.min(h() - LH - 230));
        let wide = match self.what {
            What::Styles => 250,
            What::Fonts => 290,
            What::Used => 430,
            What::Sizes => 70,
            What::Zoom => 190,
            What::Table | What::Picture => 290,
            What::Templates => 330,
            What::Colour | What::Marker => 8 * 24 + 16,
            What::Grid => 8 * 22 + 16,
            _ => 560,
        };
        (self.x.min(w() - wide - 8).max(4), y, wide, 0)
    }

    /// The box: x, y, width and height.
    fn area(&self) -> (i32, i32, i32, i32) {
        let (x, y, wide, _) = self.frame_at();
        let tall = match self.what {
            What::Colour | What::Marker => 5 * 24 + 46,
            What::Grid => 6 * 22 + 34,
            What::Para | What::Paper | What::Print => {
                let rows = if self.what == What::Print { 10 } else { self.fields as i32 };
                let tall = 34 + rows * ROW + 34;
                return ((w() - wide) / 2, (y + 6).min(h() - LH - 10 - tall), wide, tall);
            }
            What::Count => return ((w() - 460) / 2, 90, 460, 212),
            _ => self.fit() as i32 * self.row_tall() + 8,
        };
        (x, y, wide, tall)
    }

    /// The row the panel opens on, in sight.
    pub fn at(mut self, sel: usize) -> Panel {
        self.sel = sel;
        self.show();
        self
    }

    fn show(&mut self) {
        let fit = self.fit();
        if self.sel < self.top {
            self.top = self.sel;
        } else if fit > 0 && self.sel >= self.top + fit {
            self.top = self.sel + 1 - fit;
        }
    }

    fn form(&self) -> bool {
        self.fields > 0
    }

    /// Typed digits go into the field.
    fn settle(&mut self) {
        let t = self.typed;
        self.typed = Txt::new();
        let t = t.as_str().trim();
        if t.is_empty() || !self.form() {
            return;
        }
        let Kind::Num(unit, lo, hi) = self.field[self.sel].kind else { return };
        let (minus, t) = t.strip_prefix('-').map_or((1, t), |t| (-1, t));
        if let Some(v) = neo_page::rich::decimal(t) {
            let v = v.min(100_000_000) as i64;
            let v = match unit {
                Unit::Long if crate::quillstyle::inches() => v * 1440 / 100,
                Unit::Long => (v * 1440 + 127) / 254,
                Unit::Points => v * 20 / 100,
                Unit::Hundredths => v,
                Unit::Whole => v / 100,
            };
            self.field[self.sel].v = (v as i32 * minus).clamp(lo, hi);
        }
    }

    pub fn change(&mut self, more: bool) {
        self.settle();
        let f = &mut self.field[self.sel];
        match f.kind {
            Kind::Pick(l) => {
                let n = l.len() as i32;
                f.v = (f.v + if more { 1 } else { n - 1 }) % n;
            }
            Kind::Num(unit, lo, hi) => {
                let step = match unit {
                    Unit::Long if crate::quillstyle::inches() => 180,
                    Unit::Long => 142,
                    Unit::Points => 60,
                    Unit::Hundredths => 5,
                    Unit::Whole => 1,
                };
                // Onto the steps, so 1.15 goes to 1.2 and not to 1.23.
                let v = if more { f.v.div_euclid(step) + 1 } else { (f.v - 1).div_euclid(step) };
                f.v = (v * step).clamp(lo, hi);
            }
            Kind::Words(_) => {}
        }
    }

    /// What to try on the text now, as `Answer::Pick` says it.
    pub fn tries(&self) -> Option<u32> {
        if !self.tried || !self.typed.as_str().is_empty() {
            return None;
        }
        match self.what {
            What::Colour | What::Marker => Some(colour(self.sel)),
            What::Fonts if !quillfont::asked().as_str().is_empty() => None,
            What::Fonts | What::Sizes | What::Styles => match self.pick(self.sel) {
                Answer::Pick(k) => Some(k),
                _ => None,
            },
            _ => None,
        }
    }

    /// The pointer is at this place, no button held: its row is the one
    /// the arrows are on. True when that changed something.
    pub fn hover(&mut self, x: i32, y: i32) -> bool {
        if !matches!(self.what, What::Colour | What::Marker | What::Fonts | What::Sizes | What::Styles) {
            return false;
        }
        let (bx, by, bw, bh) = self.area();
        let inside = (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y);
        let k = match self.what {
            _ if !inside => None,
            What::Colour | What::Marker => {
                let (c, r) = ((x - bx - 8).div_euclid(24), (y - by - 8).div_euclid(24));
                match r {
                    0..=4 if (0..8).contains(&c) => Some((r * 8 + c) as usize),
                    5.. if x < bx + bw / 2 => Some(PALETTE.len()),
                    _ => None,
                }
            }
            _ => {
                let k = self.top + ((y - by - 4).max(0) / self.row_tall()) as usize;
                Some(k).filter(|k| *k < self.rows() && matches!(self.pick(*k), Answer::Pick(_)))
            }
        };
        let was = (self.tried, self.sel);
        self.tried = k.is_some();
        if let Some(k) = k {
            self.sel = k;
            self.typed = Txt::new();
        }
        was != (self.tried, self.sel)
    }

    /// An arrow: `A` up, `B` down, `C` right, `D` left.
    pub fn arrow(&mut self, k: u8) {
        self.settle();
        self.tried = true;
        let on = matches!(k, b'B' | b'C');
        let step = |v: usize, n: usize| if on { (v + 1) % n } else { (v + n - 1) % n };
        match self.what {
            What::Colour | What::Marker => {
                let n = PALETTE.len() + 1;
                self.sel = match k {
                    b'A' => (self.sel + n - 8) % n,
                    b'B' => (self.sel + 8) % n,
                    _ => step(self.sel, n),
                };
            }
            What::Grid => {
                // Rows in the high four bits, columns in the low.
                let (r, c) = (self.sel >> 4, self.sel & 15);
                self.sel = match k {
                    b'A' | b'B' => step(r, 6) << 4 | c,
                    _ => r << 4 | step(c, 8),
                };
            }
            _ if self.form() => match k {
                b'A' | b'B' => self.sel = step(self.sel, self.fields),
                _ => self.change(on),
            },
            _ if self.rows() > 0 => {
                self.sel = match self.what {
                    What::Fonts => quillfont::next_row(self.sel, on),
                    _ => step(self.sel, self.rows()),
                };
                self.show();
            }
            _ => {}
        }
    }

    /// As if typed into the list: a size, or a colour as #c00020.
    pub fn write(&mut self, t: &str) {
        self.typed = Txt::new();
        self.typed.push(t);
    }

    /// A letter, Enter, Tab or Backspace; Esc is the window's.
    pub fn key(&mut self, b: u8) -> Answer {
        let enter = matches!(b, b'\r' | b'\n');
        if self.what == What::Count {
            return Answer::Close;
        }
        if self.form() {
            if enter {
                self.settle();
                return Answer::Form;
            }
            if b == b'\t' {
                self.arrow(b'B');
                return Answer::Stay;
            }
            if let Kind::Words(k) = self.field[self.sel].kind {
                return self.write_words(k, b);
            }
        }
        match b {
            _ if enter => {
                let t = self.typed;
                let t = t.as_str().trim();
                match self.what {
                    What::Colour | What::Marker if !t.is_empty() => {
                        let mut full = Txt::new();
                        full.push("#");
                        full.push(t.trim_start_matches('#'));
                        return neo_page::rich::colour(full.as_str()).map_or(Answer::Stay, Answer::Pick);
                    }
                    What::Colour | What::Marker => return Answer::Pick(colour(self.sel)),
                    What::Sizes if !t.is_empty() => {
                        return neo_page::rich::decimal(t).map_or(Answer::Stay, |v| Answer::Pick(1000 + v / 50));
                    }
                    What::Grid => return Answer::Pick((((self.sel >> 4) + 1) << 4 | ((self.sel & 15) + 1)) as u32),
                    _ => return self.pick(self.sel),
                }
            }
            0x08 | 0x7F => cut(&mut self.typed),
            b'0'..=b'9' | b'.' | b',' | b'-' | b'#' | b'a'..=b'f' | b'A'..=b'F' => {
                let hex = matches!(self.what, What::Colour | What::Marker);
                if (hex || !b.is_ascii_alphabetic() && b != b'#') && self.typed.as_str().len() < 8 {
                    let c = if b == b',' { b'.' } else { b };
                    self.typed.push(core::str::from_utf8(&[c]).unwrap_or(""));
                } else if self.what == What::Fonts {
                    self.jump(b);
                }
            }
            c if self.what == What::Fonts => self.jump(c),
            _ => {}
        }
        Answer::Stay
    }

    /// The next font whose name begins with the letter.
    fn jump(&mut self, b: u8) {
        let (r, n) = (quillfont::rows(), quillfont::names());
        if b == b'*' {
            return self.star(self.sel);
        }
        for k in 1..=r.len() {
            let k = (self.sel + k) % r.len();
            if r[k] & quillfont::GROUP == 0
                && n[r[k] as usize].as_str().as_bytes().first().is_some_and(|c| c.eq_ignore_ascii_case(&b))
            {
                self.sel = k;
                return self.show();
            }
        }
    }

    /// The font of a row among the favourites, or no more.
    fn star(&mut self, row: usize) {
        if let Some(k) = quillfont::rows().get(row).filter(|r| **r & quillfont::GROUP == 0) {
            let k = *k as usize;
            quillfont::star(k);
            self.sel = quillfont::row_of(k);
            self.show();
        }
    }

    /// The row as the document's side takes it: a font's own number.
    fn pick(&self, k: usize) -> Answer {
        match self.what {
            What::Fonts => match quillfont::rows().get(k) {
                Some(r) if r & quillfont::GROUP == 0 => Answer::Pick(*r as u32),
                _ => Answer::Stay,
            },
            _ => Answer::Pick(k as u32),
        }
    }

    fn write_words(&mut self, k: usize, b: u8) -> Answer {
        match b {
            0x08 | 0x7F => cut(&mut self.words[k]),
            0x15 => self.words[k] = Txt::new(),
            c if c >= 0x20 && self.words[k].as_str().len() < 150 => self.utf(k, c),
            _ => {}
        }
        Answer::Stay
    }

    fn utf(&mut self, k: usize, c: u8) {
        // Safe: Neo DOS runs one command at a time.
        static mut HALF: (u8, u8) = (0, 0);
        let half = unsafe { &mut *core::ptr::addr_of_mut!(HALF) };
        let b = match c {
            0..=0x7F => [c, 0],
            0xC0..=0xDF => {
                *half = (c, 1);
                return;
            }
            0x80..=0xBF if half.1 == 1 => {
                half.1 = 0;
                [half.0, c]
            }
            _ => return,
        };
        let n = if b[1] == 0 { 1 } else { 2 };
        self.words[k].push(core::str::from_utf8(&b[..n]).unwrap_or(""));
    }

    pub fn click(&mut self, x: i32, y: i32) -> Answer {
        let (bx, by, bw, bh) = self.area();
        if x < bx || x >= bx + bw || y < by || y >= by + bh || self.what == What::Count {
            return Answer::Close;
        }
        match self.what {
            What::Colour | What::Marker => {
                let (c, r) = ((x - bx - 8) / 24, (y - by - 8) / 24);
                if (0..8).contains(&c) && (0..5).contains(&r) {
                    return Answer::Pick(PALETTE[(r * 8 + c) as usize]);
                }
                if r >= 5 && x < bx + bw / 2 {
                    return Answer::Pick(neo_page::NONE);
                }
                Answer::Stay
            }
            What::Grid => {
                let (c, r) = ((x - bx - 8) / 22, (y - by - 8) / 22);
                if (0..8).contains(&c) && (0..6).contains(&r) {
                    return Answer::Pick(((r + 1) << 4 | (c + 1)) as u32);
                }
                Answer::Stay
            }
            _ if self.form() => {
                self.settle();
                let r = (y - by - 34).div_euclid(ROW);
                if (0..self.fields as i32).contains(&r) {
                    self.sel = r as usize;
                    let (vx, vw) = (bx + 190, 170);
                    if (vx..vx + 20).contains(&x) {
                        self.change(false);
                    } else if (vx + vw - 20..vx + vw).contains(&x) {
                        self.change(true);
                    }
                } else if y > by + bh - 32 {
                    if x > bx + bw - 90 {
                        return Answer::Form;
                    }
                    if x > bx + bw - 190 {
                        return Answer::Close;
                    }
                }
                Answer::Stay
            }
            _ => {
                let k = self.top + ((y - by - 4).max(0) / self.row_tall()) as usize;
                if self.what == What::Fonts && x > bx + bw - 36 && x < bx + bw - 10 {
                    self.star(k);
                    Answer::Stay
                } else if k < self.rows() {
                    self.pick(k)
                } else {
                    Answer::Stay
                }
            }
        }
    }

    pub fn wheel(&mut self, rows: i32) {
        let most = self.rows().saturating_sub(self.fit()) as i32;
        self.top = (self.top as i32 - rows).clamp(0, most) as usize;
    }

    fn label(&self, k: usize) -> Txt {
        let mut t = Txt::new();
        let pair = match self.what {
            What::Styles if k < NAMES.len() => NAMES[k],
            What::Styles => {
                t.push(tr("Skup: ", "Set: ").as_str());
                let s = &SETS[k - NAMES.len()];
                (s.0, s.1)
            }
            What::Table => TABLE[k],
            What::Picture => PICTURE[k],
            What::Templates => match crate::quilltemplates::ALL.get(k) {
                Some(t) => (t.sr, t.en),
                None if k < crate::quilltemplates::ALL.len() + self.mine_n => {
                    t.push(self.mine[k - crate::quilltemplates::ALL.len()].as_str());
                    return t;
                }
                None => ("Sačuvaj ovaj dokument kao šablon", "Save this document as a template"),
            },
            What::Fonts => {
                let r = quillfont::rows()[k];
                let g = quillfont::GROUPS[(r & 7) as usize % 6];
                if r & quillfont::GROUP != 0 {
                    t.push(tr(g.0, g.1).as_str());
                } else {
                    t.push(quillfont::names()[r as usize].as_str());
                }
                return t;
            }
            What::Sizes => {
                let _ = write!(t, "{}", SIZES[k]);
                return t;
            }
            What::Zoom => match ZOOMS.get(k) {
                Some(Zoom::Width) => ("Širina strane", "Page width"),
                Some(Zoom::Whole) => ("Cela strana", "Whole page"),
                Some(Zoom::Pair) => ("Dve strane", "Two pages"),
                Some(Zoom::Percent(z)) => {
                    let _ = write!(t, "{} %", z);
                    return t;
                }
                None if k == ZOOMS.len() => ("Lenjir (da/ne)", "Ruler (on/off)"),
                None => ("cm ili inč na lenjiru", "cm or inches on it"),
            },
            _ => return t,
        };
        t.push(tr(pair.0, pair.1).as_str());
        t
    }

    pub fn draw(&self, c: &Canvas, s: &crate::quillpaper::Set) {
        let (x, y, bw, bh) = self.area();
        c.rect(x + 4, y + 4, bw, bh, 0xB4B0A6);
        c.rect(x, y, bw, bh, 0xFFFFFF);
        c.frame(x, y, bw, bh, ACCENT);
        match self.what {
            What::Colour | What::Marker => self.colours(c, x, y, bh),
            What::Grid => self.grid(c, x, y),
            What::Count => self.count(c, x, y),
            _ if self.form() => self.draw_form(c, s, (x, y, bw, bh)),
            _ => self.list(c, s, (x, y, bw)),
        }
    }

    fn list(&self, c: &Canvas, s: &crate::quillpaper::Set, (x, y, bw): (i32, i32, i32)) {
        let tall = self.row_tall();
        let fit = self.fit();
        for k in self.top..(self.top + fit).min(self.rows()) {
            let yy = y + 4 + (k - self.top) as i32 * tall;
            if k == self.sel {
                c.rect(x + 2, yy, bw - 4, tall, SELECT);
            }
            c.set_clip((x + 2, yy, bw - 12, tall));
            self.row(c, s, k, (x, yy, bw, tall));
            c.clear_clip();
        }
        if self.rows() > fit {
            // Where in the list this is.
            let all = fit as i32 * tall;
            let (n, f, top) = (self.rows() as i32, fit as i32, self.top as i32);
            c.rect(x + bw - 8, y + 4, 5, all, 0xEDEBE5);
            c.rect(x + bw - 8, y + 4 + all * top / n, 5, (all * f / n).max(8), 0x9A968C);
        }
    }

    /// One row of a list, in its own letters where it has some.
    pub fn row(&self, c: &Canvas, s: &crate::quillpaper::Set, k: usize, (x, yy, bw, tall): (i32, i32, i32, i32)) {
        let t = self.label(k);
        match self.what {
            What::Fonts => {
                // Its own letters; a font of signs says its name plainly.
                let r = quillfont::rows()[k];
                if r & quillfont::GROUP != 0 {
                    c.text(x + 8, yy + 5, t.as_str(), 1, ACCENT);
                    return;
                }
                let f = Face { font: r, half: 26, ..Face::default() };
                quillfont::text(c, &f, x + 20, yy + 17, t.as_str(), 17, INK);
                let star = if quillfont::favourite(r as usize) { ("★", ACCENT) } else { ("☆", 0x9A968C) };
                quillfont::text(c, &Face { font: 15, ..f }, x + bw - 32, yy + 18, star.0, 17, star.1);
            }
            What::Used => {
                let n = &quillfont::last_named()[k];
                let (own, mut px) = (quillfont::names()[n.family as usize], x + 10);
                let f = Face { font: n.family, half: 26, ..Face::default() };
                if n.why != quillfont::Why::Here {
                    c.text(px, yy + 4, n.name.as_str(), 1, INK);
                    px += neo_gfx::text_width(n.name.as_str(), 1) + 8;
                    c.text(px, yy + 4, "→", 1, ACCENT);
                    px += 18;
                }
                quillfont::text(c, &f, px, yy + 17, own.as_str(), 17, INK);
                let why = n.why.text();
                c.text(x + 10, yy + 22, tr(why.0, why.1).as_str(), 1, crate::quillwin::MUTED);
            }
            What::Styles if k < NAMES.len() => {
                let a = s.sheet.s[k];
                let px = (a.size.unwrap_or(24) as i32 * 2 / 3).clamp(12, 19);
                let f = Face {
                    font: s.ty.font(a.font.or(s.sheet.s[0].font).unwrap_or("")),
                    half: 24,
                    bold: a.bold == Some(true),
                    italic: a.italic == Some(true),
                    ..Face::default()
                };
                if let Some(m) = a.mark {
                    c.rect(x + 4, yy + 2, bw - 14, tall - 4, m);
                }
                quillfont::text(c, &f, x + 10, yy + 17, t.as_str(), px, a.color.unwrap_or(INK));
            }
            _ => {
                if self.what == What::Styles && k == NAMES.len() {
                    c.rect(x + 4, yy, bw - 14, 1, 0xC8C4BA);
                }
                c.text(x + 10, yy + (tall - 16) / 2, t.as_str(), 1, INK);
            }
        }
    }

    fn colours(&self, c: &Canvas, x: i32, y: i32, bh: i32) {
        for (k, &p) in PALETTE.iter().enumerate() {
            let (cx, cy) = (x + 8 + k as i32 % 8 * 24, y + 8 + k as i32 / 8 * 24);
            c.paint(cx, cy, 20, 20, p);
            c.frame(cx, cy, 20, 20, 0x9A968C);
            if k == self.sel {
                c.frame(cx - 2, cy - 2, 24, 24, INK);
            }
        }
        let yy = y + bh - 30;
        let none = if self.what == What::Colour { tr("Obična", "Plain") } else { tr("Bez", "None") };
        if self.sel >= PALETTE.len() {
            c.rect(x + 4, yy - 2, 74, 20, SELECT);
        }
        c.text(x + 8, yy, none.as_str(), 1, INK);
        let t = self.typed;
        let t = if t.as_str().is_empty() { "#rrggbb" } else { t.as_str() };
        c.text(x + 110, yy, t, 1, if t == "#rrggbb" { MUTED } else { INK });
    }

    fn grid(&self, c: &Canvas, x: i32, y: i32) {
        let (sr, sc) = ((self.sel >> 4) as i32, (self.sel & 15) as i32);
        for r in 0..6 {
            for k in 0..8 {
                let on = r <= sr && k <= sc;
                let (cx, cy) = (x + 8 + k * 22, y + 8 + r * 22);
                c.rect(cx, cy, 19, 19, if on { SELECT } else { 0xF6F5F1 });
                c.frame(cx, cy, 19, 19, if on { ACCENT } else { 0xB8B4AA });
            }
        }
        let mut t = Txt::new();
        let _ = write!(t, "{} x {}  {}", sr + 1, sc + 1, tr("redova x kolona", "rows x columns").as_str());
        c.text(x + 8, y + 8 + 6 * 22 + 2, t.as_str().get(..24).unwrap_or(t.as_str()), 1, INK);
    }

    fn count(&self, c: &Canvas, x: i32, y: i32) {
        let names = [
            tr("Strana", "Pages"),
            tr("Reči", "Words"),
            tr("Znakova sa razmacima", "Characters with spaces"),
            tr("Znakova bez razmaka", "Characters without spaces"),
            tr("Pasusa", "Paragraphs"),
        ];
        c.text(x + 14, y + 10, tr("Svojstva dokumenta", "Properties").as_str(), 1, ACCENT);
        c.text(x + 262, y + 10, tr("ceo tekst", "all of it").as_str(), 1, MUTED);
        let some = self.counted[1][1] + self.counted[1][2] > 0;
        if some {
            c.text(x + 366, y + 10, tr("označeno", "marked").as_str(), 1, MUTED);
        }
        for (k, n) in names.iter().enumerate() {
            let yy = y + 34 + k as i32 * 22;
            c.text(x + 14, yy, n.as_str(), 1, INK);
            for (side, at) in [(0, 262), (1, 366)] {
                if side == 1 && (!some || k == 0) {
                    continue;
                }
                let mut t = Txt::new();
                let _ = write!(t, "{}", self.counted[side][k]);
                c.text(x + at, yy, t.as_str(), 1, INK);
            }
        }
        let mut t = Txt::new();
        let _ = write!(
            t,
            "{} {} KB {} {} KB · {} {} ms",
            tr("Tekst", "Text"),
            self.size.0.div_ceil(1024),
            tr("od najviše", "of at most"),
            crate::quillbig::MAX >> 10,
            tr("otvoren za", "opened in"),
            self.size.1
        );
        c.text(x + 14, y + 34 + 6 * 22 + 8, t.as_str(), 1, MUTED);
        let mut t = Txt::new();
        let min = self.counted[0][1].div_ceil(200);
        let _ = write!(t, "{} {} min", tr("Čitanje: oko", "Reading: about").as_str(), min);
        c.text(x + 14, y + 34 + 5 * 22 + 8, t.as_str(), 1, MUTED);
        c.text(x + 262, y + 34 + 5 * 22 + 8, tr("Taster zatvara", "A key closes").as_str(), 1, MUTED);
    }

    pub fn value(&self, k: usize) -> Txt {
        let f = &self.field[k];
        let mut t = Txt::new();
        match f.kind {
            Kind::Pick(l) => t.push(l.get(f.v as usize).map_or(Txt::new(), |p| tr(p.0, p.1)).as_str()),
            Kind::Words(w) => return self.words[w],
            Kind::Num(..) if k == self.sel && !self.typed.as_str().is_empty() => return self.typed,
            Kind::Num(u, ..) => {
                let v = f.v;
                let hundred = match u {
                    Unit::Long if crate::quillstyle::inches() => v * 100 / 1440,
                    Unit::Long => (v * 254 + v.signum() * 720) / 1440,
                    Unit::Points => v * 5,
                    Unit::Hundredths => v,
                    Unit::Whole => v * 100,
                };
                neo_page::rich::hundredths(hundred, &mut |s| t.push(s));
                if u == Unit::Long {
                    t.push(if crate::quillstyle::inches() { " in" } else { " cm" });
                }
            }
        }
        t
    }

    fn draw_form(&self, c: &Canvas, s: &crate::quillpaper::Set, (x, y, bw, bh): (i32, i32, i32, i32)) {
        let head = match self.what {
            What::Para => tr("Pasus", "Paragraph"),
            What::Paper => tr("Stranica", "Page"),
            _ => tr("Štampa", "Print"),
        };
        c.text(x + 14, y + 10, head.as_str(), 1, ACCENT);
        for k in 0..self.fields {
            let f = &self.field[k];
            let yy = y + 34 + k as i32 * ROW;
            if k == self.sel {
                c.rect(x + 4, yy - 1, 366, ROW, SELECT);
            }
            c.text(x + 14, yy + 2, tr(f.name.0, f.name.1).as_str(), 1, INK);
            let (vx, vw) = (x + 190, 170);
            c.rect(vx, yy + 1, vw, ROW - 4, 0xFFFFFF);
            c.frame(vx, yy + 1, vw, ROW - 4, 0xB8B4AA);
            let v = self.value(k);
            let v = v.as_str();
            if let Kind::Words(_) = f.kind {
                let n = v.chars().count();
                let from = v.char_indices().nth(n.saturating_sub(19)).map_or(v.len(), |p| p.0);
                let end = c.text(vx + 5, yy + 1, &v[from..], 1, INK);
                if k == self.sel {
                    c.rect(end, yy + 3, 2, ROW - 8, ACCENT);
                }
                continue;
            }
            for r in 0..5 {
                c.rect(vx + 7 + r, yy + 9 - r, 1, 2 * r + 1, ACCENT);
                c.rect(vx + vw - 8 - r, yy + 9 - r, 1, 2 * r + 1, ACCENT);
            }
            let long = v.chars().count() as i32 * 8;
            c.set_clip((vx + 18, yy, vw - 36, ROW));
            c.text(vx + (vw - long).max(36) / 2, yy + 1, v, 1, INK);
            c.clear_clip();
        }
        let px = x + 384;
        match self.what {
            What::Para => self.para_picture(c, px, y + 34),
            What::Paper => {
                self.page_picture(c, px, y + 34);
                c.text(x + 14, y + bh - 25, "{page} {pages} {title}  a | b | c", 1, MUTED);
            }
            _ => {
                // The page as it will come out of the printer.
                let place = crate::quillpaper::Place::in_box(&s.paper, 160, 226);
                let (pw, ph) = (place.px(s.paper.w), place.px(s.paper.h));
                let (px, py) = (px + (160 - pw) / 2, y + 12);
                c.rect(px + 3, py + 3, pw, ph, 0xCFCCC4);
                c.rect(px, py, pw, ph, 0xFFFFFF);
                c.frame(px - 1, py - 1, pw + 2, ph + 2, 0x9A968C);
                c.set_clip((px, py, pw, ph));
                let pages = s.pages();
                place.sheet(c, s, (self.field[0].v - 1).clamp(0, pages - 1), pages, (px, py));
                c.clear_clip();
            }
        }
        for (k, t) in [tr("Odustani", "Cancel"), tr("U redu", "OK")].iter().enumerate() {
            let bx = x + bw - 186 + k as i32 * 96;
            c.rect(bx, y + bh - 30, 84, 22, if k == 1 { ACCENT } else { 0xF4F2EC });
            c.frame(bx, y + bh - 30, 84, 22, 0xB8B4AA);
            let long = t.as_str().chars().count() as i32 * 8;
            c.text(bx + (84 - long) / 2, y + bh - 27, t.as_str(), 1, if k == 1 { 0xFFFFFF } else { INK });
        }
    }

    /// What the numbers do to a paragraph: bars for rows of words.
    fn para_picture(&self, c: &Canvas, x: i32, y: i32) {
        let v = |k: usize| self.field[k].v;
        c.rect(x, y, 160, 170, 0xF6F5F1);
        c.frame(x, y, 160, 170, 0xB8B4AA);
        c.set_clip((x + 1, y + 1, 158, 168));
        let bar = |yy: i32, from: i32, long: i32, ink: u32| c.rect(x + 12 + from, yy, long.max(4), 4, ink);
        let mut yy = y + 12;
        bar(yy, 0, 136, 0xCFCCC4);
        bar(yy + 8, 0, 80, 0xCFCCC4);
        yy += 16 + v(2) / 40;
        let (l, r, first) = (v(5) / 60, v(6) / 60, v(4) / 60);
        for (k, long) in [130, 118, 134, 70].into_iter().enumerate() {
            let from = l + if k == 0 { first } else { 0 };
            let room = (136 - r - from).max(8);
            let long = if v(0) == 3 && k < 3 { room } else { (long * room / 136).min(room) };
            let shift = match v(0) {
                1 => (room - long) / 2,
                2 => room - long,
                _ => 0,
            };
            bar(yy, from + shift, long, ACCENT);
            yy += (8 * v(1) / 100).max(5);
        }
        yy += 4 + v(3) / 40;
        bar(yy, 0, 136, 0xCFCCC4);
        bar(yy + 8, 0, 110, 0xCFCCC4);
        c.clear_clip();
    }

    fn page_picture(&self, c: &Canvas, x: i32, y: i32) {
        let v = |k: usize| self.field[k].v;
        let (_, pw, ph) = neo_page::rich::SIZES[(v(0) as usize).min(2)];
        let (pw, ph) = if v(1) == 1 { (ph, pw) } else { (pw, ph) };
        let k = |t: i32| t * 160 / 16838;
        let (dw, dh) = (k(pw), k(ph));
        let (x, y) = (x + (160 - dw) / 2, y + (190 - dh) / 2);
        c.rect(x + 3, y + 3, dw, dh, 0xCFCCC4);
        c.rect(x, y, dw, dh, 0xFFFFFF);
        c.frame(x, y, dw, dh, 0x9A968C);
        let (t, r, b, l) = (k(v(2)), k(v(3)), k(v(4)), k(v(5)));
        let mut yy = y + t;
        while yy < y + dh - b {
            c.rect(x + l, yy, (dw - l - r).max(4), 2, 0xB8C8E4);
            yy += 6;
        }
        for (words, yy) in [(0, y + t / 2), (1, y + dh - b / 2)] {
            if !self.words[words].as_str().trim().is_empty() {
                c.rect(x + l, yy, (dw - l - r).max(4), 2, ACCENT);
            }
        }
    }
}

/// The colour of a place in the palette; past the last: none.
fn colour(k: usize) -> u32 {
    PALETTE.get(k).copied().unwrap_or(neo_page::NONE)
}

/// Takes the last letter off.
fn cut(t: &mut Txt) {
    let s = *t;
    let mut left = s.as_str().chars();
    left.next_back();
    *t = Txt::new();
    t.push(left.as_str());
}
