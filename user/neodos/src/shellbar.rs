//! The tabs and buttons of a native program's window (step 1753, first
//! part): `neo_ui::shell` says where they stand, here they are drawn in
//! the look's colours, with pictures made of lines. Quill is the first
//! program on it (step 1675).
//!
//! Inspired by: as `neo_ui::shell`.

use crate::quillwin::tr_static;
use crate::{tr, Txt};
use neo_gfx::{label_width, Canvas, Pen};
use neo_ui::shell::{lay, tab_at, within, Rect, Slot};
pub use neo_ui::shell::{Row, State, ROOM, TABS};

/// A button: the word of what it does, its words, its place.
#[derive(Clone, Copy)]
pub struct Item {
    pub act: &'static str,
    pub sr: &'static str,
    pub en: &'static str,
    pub row: Row,
    pub wide: i32,
    pub group: bool,
}

/// A large button with its word under the picture.
pub const fn tall(act: &'static str, sr: &'static str, en: &'static str) -> Item {
    Item { act, sr, en, row: Row::Tall, wide: 0, group: false }
}
/// A small button, only its picture; the words are its help.
pub const fn small(act: &'static str, sr: &'static str, en: &'static str, row: Row, wide: i32) -> Item {
    Item { act, sr, en, row, wide, group: false }
}
impl Item {
    /// The first of a new group.
    pub const fn group(mut self) -> Item {
        self.group = true;
        self
    }
}

pub type Tab = ((&'static str, &'static str), &'static [Item]);

/// What was pressed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Tab(usize),
    Act(&'static str),
    Fold,
}

pub struct Bar<'a> {
    pub tabs: &'a [Tab],
    /// Small buttons at the right end of the tabs, always there.
    pub quick: &'a [Item],
    pub state: State,
    /// The words under the pictures.
    pub words: bool,
    pub w: i32,
}

/// The look's colours, as far as the frame needs them.
pub struct Tint {
    pub accent: u32,
    pub row: u32,
    pub room: u32,
    pub line: u32,
    pub ink: u32,
    pub muted: u32,
}

pub fn mix(a: u32, b: u32, part: u32) -> u32 {
    let one = |s: u32| ((a >> s & 255) * part + (b >> s & 255) * (16 - part)) / 16 << s;
    one(16) | one(8) | one(0)
}

pub fn tint() -> Tint {
    let word = crate::var_value(b"look").and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("");
    let c = neo_look::by_number(neo_look::number(word)).colours;
    // A dark look's window under the page's white would be a hole: the
    // frame stays light and takes the accent.
    let light = neo_look::contrast::luminance(c.window) > 4_500;
    let window = if light { c.window } else { 0xE4E2DC };
    Tint {
        accent: c.accent,
        row: window,
        room: mix(0xFFFFFF, window, 10),
        line: mix(0x000000, window, 4),
        ink: 0x1E1E1E,
        muted: 0x6A6A6A,
    }
}

impl Bar<'_> {
    fn name(&self, k: usize) -> Txt {
        let (sr, en) = self.tabs[k].0;
        tr(sr, en)
    }

    fn tab(&self, k: usize) -> Rect {
        tab_at(k, &|i| label_width(self.name(i).as_str()))
    }

    /// The small buttons at the right, then the arrow that folds.
    fn quick_at(&self, k: usize) -> Rect {
        let n = self.quick.len() as i32 + 1;
        (self.w - 4 - (n - k as i32) * 24, 1, 22, TABS - 3)
    }

    pub fn items(&self) -> &[Item] {
        self.tabs.get(self.state.tab).map_or(&[], |t| t.1)
    }

    /// Words under the pictures: when they are wanted and there is room.
    fn worded(&self) -> bool {
        if !self.words {
            return false;
        }
        let mut end = 0;
        self.each_as(true, &mut |_, (x, _, w, _)| end = end.max(x + w));
        end <= self.w
    }

    fn each(&self, f: &mut dyn FnMut(Option<usize>, Rect)) {
        self.each_as(self.worded(), f);
    }

    fn each_as(&self, worded: bool, f: &mut dyn FnMut(Option<usize>, Rect)) {
        let items = self.items();
        let slot = |i: &Item| Slot {
            row: i.row,
            wide: if i.row == Row::Tall && !worded { 32 } else { i.wide },
            group: i.group,
        };
        let words = |k: usize| label_width(tr(items[k].sr, items[k].en).as_str());
        lay(items.iter().map(slot), &words, &mut |k, (x, y, w, h)| f(k, (x, y + TABS, w, h)));
    }

    /// Where the button of `act` is, for what opens under it.
    pub fn place_of(&self, act: &str) -> Option<Rect> {
        let mut at = None;
        if !self.state.folded {
            self.each(&mut |k, r| {
                if k.is_some_and(|k| self.items()[k].act == act) {
                    at = Some(r);
                }
            });
        }
        at
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if y < TABS {
            for (k, i) in self.quick.iter().enumerate() {
                if within(self.quick_at(k), x, y) {
                    return Some(Hit::Act(i.act));
                }
            }
            if within(self.quick_at(self.quick.len()), x, y) {
                return Some(Hit::Fold);
            }
            return (0..self.tabs.len()).find(|&k| within(self.tab(k), x, y)).map(Hit::Tab);
        }
        let mut got = None;
        if !self.state.folded {
            self.each(&mut |k, r| {
                if let Some(k) = k.filter(|_| within(r, x, y)) {
                    got = Some(Hit::Act(self.items()[k].act));
                }
            });
        }
        got
    }

    /// The words of a button, to say what it is.
    pub fn help(&self, act: &str) -> &'static str {
        self.quick.iter().chain(self.items()).find(|i| i.act == act).map_or("", |i| tr_static(i.sr, i.en))
    }

    /// With the keys: everything in a row, the tabs first.
    pub fn count(&self) -> usize {
        self.tabs.len() + if self.state.folded { 0 } else { self.items().len() }
    }
    pub fn nth(&self, k: usize) -> Option<Hit> {
        let n = self.tabs.len();
        if k < n {
            Some(Hit::Tab(k))
        } else {
            self.items().get(k - n).map(|i| Hit::Act(i.act))
        }
    }

    /// `on`: whether what a button does is on now. `own`: draws a button
    /// itself and says so (a list with the font's name). `at`: the button
    /// the keys stand on.
    pub fn draw(
        &self,
        c: &Canvas,
        t: &Tint,
        at: Option<usize>,
        on: &dyn Fn(&str) -> bool,
        own: &dyn Fn(&str, Rect) -> bool,
    ) {
        c.rect(0, 0, self.w, TABS, t.row);
        c.rect(0, TABS - 1, self.w, 1, t.line);
        for k in 0..self.tabs.len() {
            let (x, _, w, h) = self.tab(k);
            let open = k == self.state.tab && !self.state.folded;
            if open {
                c.rect(x, 2, w, h - 2, t.room);
                c.rect(x, 2, w, 1, t.line);
                c.rect(x, 2, 1, h - 2, t.line);
                c.rect(x + w - 1, 2, 1, h - 2, t.line);
                c.rect(x + 8, h - 4, w - 16, 2, t.accent);
            }
            if at == Some(k) {
                c.frame(x + 3, 4, w - 6, h - 6, t.accent);
            }
            c.label(x + 9, 4, self.name(k).as_str(), if open { t.accent } else { t.ink });
        }
        for (k, i) in self.quick.iter().enumerate() {
            let r = self.quick_at(k);
            if on(i.act) {
                c.rect(r.0, r.1, r.2, r.3, mix(t.accent, t.row, 4));
            }
            icon(c, i.act, (r.0 + 2, r.1 + 1), t);
        }
        let (x, y, w, h) = self.quick_at(self.quick.len());
        let (cx, cy) = (x + w / 2, y + h / 2);
        let d = if self.state.folded { 2 } else { -2 };
        c.line(cx - 4, cy - d, cx, cy + d, 2, t.muted);
        c.line(cx, cy + d, cx + 4, cy - d, 2, t.muted);
        if self.state.folded {
            return;
        }
        c.rect(0, TABS, self.w, ROOM, t.room);
        c.rect(0, TABS + ROOM - 1, self.w, 1, t.line);
        let items = self.items();
        let first = self.tabs.len();
        self.each(&mut |k, r| {
            let (x, y, w, h) = r;
            let Some(k) = k else {
                return c.rect(x, y, w, h, t.line);
            };
            let i = &items[k];
            if on(i.act) {
                c.rect(x + 1, y, w - 2, h, mix(t.accent, t.room, 4));
                c.rect(x, y + 1, w, h - 2, mix(t.accent, t.room, 4));
            }
            if !own(i.act, r) {
                if i.row == Row::Tall {
                    let words = tr(i.sr, i.en);
                    let words = words.as_str();
                    icon(c, i.act, (x + (w - 20) / 2, if self.worded() { y + 4 } else { y + 12 }), t);
                    if self.worded() {
                        c.label(x + (w - label_width(words)) / 2, y + 25, words, t.ink);
                    }
                } else {
                    icon(c, i.act, (x + (w - 20) / 2, y + 1), t);
                }
            }
            if at == Some(first + k) {
                c.frame(x, y, w, h, t.accent);
            }
        });
    }
}

/// The pictures, 20 by 20, as lines of a small language: `l` x y x y a
/// line, `L` a thick one, `f` x y w h a frame, `r` a filled box, `d` x y r
/// a dot, `o` a ring; `a` `i` `g` `w` change the colour to the accent, ink,
/// grey and white. So they follow every look and need no files.
#[rustfmt::skip]
const PICTURES: [(&str, &str); 101] = [
    ("delete", "i r 5 6 10 12 r 3 3 14 2 r 8 1 4 2 w r 7 8 1 8 r 10 8 1 8 r 12 8 1 8"),
    ("smaller", "i L 4 16 8 6 L 8 6 12 16 l 6 12 10 12 a r 13 5 6 2"),
    ("larger", "i L 3 17 8 4 L 8 4 13 17 l 5 12 11 12 a r 13 5 6 2 r 15 3 2 6"),
    ("marker", "a L 8 13 15 5 l 6 15 9 12"),
    ("panel", "i f 2 3 16 14 a r 12 3 6 14 w l 14 7 16 7 l 14 10 16 10 l 14 13 16 13"),
    ("brush", "i r 3 3 12 5 l 15 5 18 5 l 18 5 18 10 l 18 10 9 10 r 8 10 3 3 a r 8 13 3 5"),
    ("tell", "i f 2 3 16 10 L 6 13 6 17 l 6 17 10 13 a r 5 6 10 2 r 5 9 6 2"),
    ("save", "a f 3 3 14 14 r 6 3 8 5 i r 11 4 2 3 a f 6 11 8 6"),
    ("open", "a l 2 5 8 5 l 8 5 10 7 l 10 7 17 7 f 2 5 1 12 r 2 9 16 8 w r 4 11 12 1"),
    ("saveas", "a f 2 2 12 12 r 5 2 6 4 i L 10 17 17 10 l 9 18 11 17"),
    ("start", "i f 4 2 12 16 a r 9 6 2 8 r 6 9 8 2"),
    ("new", "i f 4 2 12 16 a r 9 6 2 8 r 6 9 8 2"),
    ("print", "i f 5 2 10 6 r 2 8 16 6 w f 5 12 10 6 i f 5 12 10 6 a r 14 9 2 2"),
    ("help", "a o 10 10 8 i l 7 7 9 5 l 9 5 12 6 l 12 6 12 8 l 12 8 10 10 l 10 10 10 12 r 9 14 2 2"),
    ("undo", "a L 4 7 13 7 L 13 7 16 10 L 16 10 13 14 L 13 14 8 14 L 4 7 8 3 L 4 7 8 11"),
    ("redo", "a L 15 7 6 7 L 6 7 3 10 L 3 10 6 14 L 6 14 11 14 L 15 7 11 3 L 15 7 11 11"),
    ("cut", "i l 6 2 12 12 l 13 2 7 12 a o 5 15 3 o 14 15 3"),
    ("copy", "g f 3 2 10 12 w r 7 6 10 12 a f 7 6 10 12 l 9 10 14 10 l 9 13 14 13"),
    ("paste", "i f 3 3 14 15 a r 7 1 6 4 w r 6 8 8 7 i l 7 10 12 10 l 7 13 12 13"),
    ("find", "a o 8 8 6 o 8 8 5 i L 12 12 17 17"),
    ("replace", "a l 2 6 14 6 l 11 3 14 6 l 11 9 14 6 i l 17 14 5 14 l 8 11 5 14 l 8 17 5 14"),
    ("all", "a f 2 2 16 16 r 5 5 10 2 r 5 9 10 2 r 5 13 7 2"),
    ("strike", "i l 6 4 13 4 l 6 4 6 8 l 6 8 13 12 l 13 12 13 16 l 6 16 13 16 a r 3 9 14 2"),
    ("super", "i L 3 8 10 17 L 10 8 3 17 a l 13 4 16 4 l 16 4 13 8 l 13 8 16 8"),
    ("sub", "i L 3 3 10 12 L 10 3 3 12 a l 13 13 16 13 l 16 13 13 17 l 13 17 16 17"),
    ("plain", "i L 4 4 14 4 L 9 4 9 12 a L 11 11 17 17 L 17 11 11 17"),
    ("left", "i r 3 4 14 2 r 3 8 8 2 r 3 12 14 2 r 3 16 8 2"),
    ("centre", "i r 3 4 14 2 r 6 8 8 2 r 3 12 14 2 r 6 16 8 2"),
    ("right", "i r 3 4 14 2 r 9 8 8 2 r 3 12 14 2 r 9 16 8 2"),
    ("justify", "i r 3 4 14 2 r 3 8 14 2 r 3 12 14 2 r 3 16 14 2"),
    ("bullets", "a d 4 5 2 d 4 11 2 d 4 17 2 i r 9 4 8 2 r 9 10 8 2 r 9 16 8 2"),
    ("numbers", "a l 4 3 4 7 l 3 10 5 10 l 5 10 3 13 l 3 13 5 13 l 3 16 5 16 i r 9 4 8 2 r 9 10 8 2 r 9 16 8 2"),
    ("paragraph", "a l 4 4 4 16 l 2 6 4 4 l 6 6 4 4 l 2 14 4 16 l 6 14 4 16 i r 9 4 8 2 r 9 9 8 2 r 9 14 8 2"),
    ("table", "a r 2 3 16 4 i f 2 3 16 14 l 2 11 17 11 l 7 3 7 16 l 12 3 12 16"),
    ("picture", "i f 2 3 16 14 a d 13 7 2 L 4 15 8 9 L 8 9 11 13 L 11 13 13 11 L 13 11 16 15"),
    ("chart", "i r 2 17 16 1 a r 4 9 3 7 r 9 4 3 12 i r 14 12 3 4"),
    ("link", "a f 2 8 8 5 f 3 9 6 3 f 10 8 8 5 f 11 9 6 3 i r 7 10 6 1"),
    ("symbol", "i L 4 16 8 16 L 8 16 8 13 L 8 13 5 10 L 5 10 5 6 L 5 6 8 3 L 8 3 12 3 L 12 3 15 6 L 15 6 15 10 L 15 10 12 13 L 12 13 12 16 L 12 16 16 16"),
    ("footnote", "i r 3 3 10 2 r 3 7 10 2 a l 15 2 15 6 g r 3 12 6 1 i r 3 14 12 1 r 3 17 9 1"),
    ("contents", "a r 3 3 8 2 i r 5 7 7 1 r 5 10 7 1 a r 3 13 8 2 i r 5 17 7 1 g r 15 3 2 2 r 15 7 2 1 r 15 10 2 1 r 15 13 2 2 r 15 17 2 1"),
    ("phrase", "a f 2 4 16 10 L 6 14 5 18 i r 5 7 10 1 r 5 10 7 1"),
    ("newpage", "i f 4 1 12 7 f 4 12 12 7 a l 1 10 18 10 l 4 8 2 10 l 4 12 2 10"),
    ("page", "i f 4 2 12 16 a f 6 5 8 10"),
    ("headings", "a r 2 3 6 2 i r 5 7 12 2 r 5 11 9 2 a r 2 15 6 2"),
    ("synonyms", "i f 2 3 9 7 a f 9 10 9 7 i l 5 13 7 15 l 5 13 5 11 g l 13 5 15 7"),
    ("fix", "i l 2 14 5 5 l 5 5 8 14 l 3 11 7 11 a L 9 13 12 17 L 12 17 18 7"),
    ("quickfix", "a L 11 1 6 10 L 6 10 13 9 L 13 9 8 18"),
    ("fonts", "i L 2 17 7 3 L 7 3 12 17 l 4 12 10 12 a c 15 14 3 L 18 10 18 17"),
    ("words", "i f 3 2 14 16 a r 6 5 8 3 i r 6 11 2 2 r 9 11 2 2 r 12 11 2 2 r 6 14 2 2 r 9 14 2 2 r 12 14 2 2"),
    ("codes", "a l 7 5 2 10 l 2 10 7 15 l 13 5 18 10 l 18 10 13 15 i l 11 4 9 16"),
    ("view", "i l 1 10 6 5 l 6 5 13 5 l 13 5 18 10 l 18 10 13 15 l 13 15 6 15 l 6 15 1 10 a d 10 10 3"),
    ("writing", "a L 16 2 7 11 L 18 4 9 13 i L 7 11 5 15 l 2 18 17 18"),
    ("slides", "i f 2 3 16 11 l 10 14 6 18 l 10 14 14 18 a r 5 6 7 2 r 5 10 10 1"),
    ("macro", "a f 2 2 16 16 r 7 5 2 10 r 9 6 2 8 r 11 8 2 4"),
    ("keys", "i f 1 5 18 11 r 4 8 2 2 r 8 8 2 2 r 12 8 2 2 a r 5 12 10 2"),
    ("commands", "i f 1 3 18 14 a L 4 7 7 10 L 7 10 4 13 i r 9 13 6 1"),
    ("headphones", "i L 4 11 4 8 L 4 8 7 4 L 7 4 13 4 L 13 4 16 8 L 16 8 16 11 a r 3 11 4 6 r 13 11 4 6"),
    ("wave", "a r 2 9 2 3 r 5 6 2 9 r 8 3 2 15 r 11 7 2 7 r 14 5 2 11 r 17 9 2 3"),
    ("beat", "i f 2 3 16 14 a r 4 5 3 4 i f 8 5 3 4 a r 12 5 3 4 i f 4 11 3 4 a r 8 11 3 4 r 12 11 3 4"),
    ("mic", "a r 8 2 5 9 i l 5 9 5 12 l 5 12 8 14 l 8 14 13 14 l 13 14 16 12 l 16 12 16 9 r 10 14 1 4 r 7 17 7 1"),
    ("sounds", "i L 7 14 7 4 L 7 4 16 3 L 16 3 16 12 a d 5 14 3 d 14 12 3"),
    ("face", "i f 2 3 16 14 a c 7 10 3 c 13 10 3 i r 4 14 12 1"),
    ("home", "i L 2 10 10 3 L 10 3 18 10 f 4 10 12 8 a r 8 13 4 5"),
    ("play", "w L 7 4 7 16 L 8 5 8 15 L 10 7 10 13 L 12 8 12 12 L 14 9 14 11"),
    ("pause", "w r 6 4 3 12 r 11 4 3 12"),
    ("prev", "i r 4 5 2 10 L 15 5 8 10 L 8 10 15 15 L 15 5 15 15"),
    ("next", "i r 14 5 2 10 L 5 5 12 10 L 12 10 5 15 L 5 5 5 15"),
    ("back", "i L 10 5 4 10 L 4 10 10 15 L 16 5 10 10 L 10 10 16 15"),
    ("on", "i L 4 5 10 10 L 10 10 4 15 L 10 5 16 10 L 16 10 10 15"),
    ("speaker", "i r 3 8 4 5 L 7 7 11 3 L 7 14 11 17 L 11 3 11 17 a l 14 7 15 10 l 15 10 14 13 l 16 4 18 10 l 18 10 16 16"),
    ("tape", "i f 2 4 16 12 c 7 9 2 c 13 9 2 a r 6 13 8 2"),
    ("bell", "i L 5 14 6 7 L 6 7 10 4 L 10 4 14 7 L 14 7 15 14 L 3 14 17 14 a d 10 17 2"),
    ("podcast", "a r 8 3 5 8 i c 10 7 7 r 10 14 1 4 r 7 17 7 1"),
    ("trim", "i l 5 2 5 15 l 2 5 15 5 a l 15 5 15 18 l 5 15 18 15 r 7 7 7 7"),
    ("fadein", "a r 3 14 2 3 r 6 12 2 5 r 9 9 2 8 r 12 6 2 11 r 15 3 2 14"),
    ("fadeout", "a r 15 14 2 3 r 12 12 2 5 r 9 9 2 8 r 6 6 2 11 r 3 3 2 14"),
    ("normalise", "i r 2 2 16 1 r 2 17 16 1 a r 4 4 2 12 r 8 4 2 12 r 12 4 2 12 r 16 4 1 12"),
    ("louder", "i r 2 8 3 5 L 5 7 9 3 L 5 14 9 17 L 9 3 9 17 a L 11 10 18 10 L 15 6 15 14"),
    ("quieter", "i r 2 8 3 5 L 5 7 9 3 L 5 14 9 17 L 9 3 9 17 a L 11 10 18 10"),
    ("silence", "i r 2 8 3 5 L 5 7 9 3 L 5 14 9 17 L 9 3 9 17 a L 12 7 18 13 L 18 7 12 13"),
    ("reverse", "i L 3 7 16 7 L 3 7 7 3 a L 3 14 16 14 L 16 14 12 18"),
    ("join", "i f 2 6 7 9 f 11 6 7 9 a L 7 10 13 10"),
    ("punch", "i r 2 9 5 3 r 13 9 5 3 a d 10 10 4 L 10 2 10 5"),
    ("mark", "a r 5 2 10 7 i L 5 2 5 18"),
    ("split", "i r 2 7 5 7 r 13 7 5 7 a l 10 2 10 6 l 10 8 10 12 l 10 14 10 18"),
    ("songs", "i f 2 3 11 11 a f 5 6 11 11 r 9 9 3 5"),
    ("keep", "i f 3 2 11 15 l 5 6 11 6 l 5 9 11 9 a L 11 14 13 17 L 13 17 18 10"),
    ("savesel", "i f 2 5 16 10 a r 7 6 6 8 L 10 14 10 19"),
    ("hiss", "g r 3 5 1 1 r 6 9 1 1 r 9 4 1 1 r 5 13 1 1 r 12 8 1 1 r 15 5 1 1 r 11 12 1 1 r 16 11 1 1 a L 3 16 17 16"),
    ("hum", "g l 2 10 5 4 l 5 4 8 10 l 8 10 11 16 l 11 16 14 10 l 14 10 17 4 a L 3 17 17 3"),
    ("voice", "i c 7 7 3 L 2 16 4 12 L 4 12 10 12 L 10 12 12 16 a l 14 5 15 7 l 15 7 14 9 l 17 3 18 7 l 18 7 17 11"),
    ("even", "g r 3 4 2 12 r 7 8 2 4 r 11 6 2 8 a r 2 10 16 1 i r 15 5 2 10"),
    ("radio", "i f 2 7 16 10 L 5 7 14 2 a c 7 12 3 r 12 10 4 1 r 12 13 4 1"),
    ("chains", "i f 2 3 16 4 f 2 9 16 4 f 2 15 16 3 a r 4 4 2 2 r 4 10 2 2"),
    ("zoomin", "i c 8 8 6 L 12 12 17 17 a L 5 8 11 8 L 8 5 8 11"),
    ("zoomout", "i c 8 8 6 L 12 12 17 17 a L 5 8 11 8"),
    ("fitall", "i r 2 4 1 12 r 17 4 1 12 a L 4 10 16 10 l 4 10 7 7 l 4 10 7 13 l 16 10 13 7 l 16 10 13 13"),
    ("spectrum", "i f 2 2 16 16 a r 4 12 2 4 r 7 8 2 8 r 10 5 2 11 r 13 10 2 6"),
    ("effects", "i r 5 3 1 14 r 10 3 1 14 r 15 3 1 14 a r 3 6 5 3 r 8 11 5 3 r 13 5 5 3"),
    ("history", "i c 10 10 7 a L 10 5 10 10 L 10 10 14 12"),
    ("bed", "a r 3 4 2 4 r 6 3 2 6 r 9 4 2 4 r 12 3 2 6 r 15 4 2 4 i r 2 12 16 1 l 3 15 6 13 l 6 13 9 16 l 9 16 12 13 l 12 13 17 16"),
];

/// The picture of `act` at (x, y); a dot when there is none.
/// A button's picture, or its letter for bold, italics, underlined, colour.
pub fn face(c: &Canvas, act: &str, (x, y): (i32, i32), t: &Tint) {
    let pen = Pen { size: 16, bold: act == "bold", italic: act == "italics" };
    let ch = match act {
        "bold" => 'B',
        "italics" => 'I',
        "underline" => 'U',
        "colour" => 'A',
        _ => return icon(c, act, (x, y), t),
    };
    c.glyph(x + 6, y + 2 - (act == "colour") as i32 * 2, ch, pen, t.ink);
    if ch == 'U' {
        c.rect(x + 5, y + 17, 9, 1, t.ink);
    }
}

pub fn icon(c: &Canvas, act: &str, (x, y): (i32, i32), t: &Tint) {
    let Some((_, p)) = PICTURES.iter().find(|p| p.0 == act) else {
        return c.disc(x + 10, y + 10, 3, t.accent);
    };
    let mut ink = t.ink;
    let mut w = p.split(' ');
    while let Some(what) = w.next() {
        let mut n = || w.next().and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
        match what {
            "a" => ink = t.accent,
            "i" => ink = t.ink,
            "g" => ink = t.muted,
            "w" => ink = 0xFFFFFF,
            "l" | "L" => {
                let (x0, y0, x1, y1) = (n(), n(), n(), n());
                c.line(x + x0, y + y0, x + x1, y + y1, if what == "L" { 2 } else { 1 }, ink);
            }
            "f" => c.frame(x + n(), y + n(), n(), n(), ink),
            "r" => c.rect(x + n(), y + n(), n(), n(), ink),
            "d" => c.disc(x + n(), y + n(), n(), ink),
            _ => c.ring(x + n(), y + n(), n(), ink),
        }
    }
}
