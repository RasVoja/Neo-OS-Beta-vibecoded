//! neo-ui.library (alias intuition.library): Neo BOOPSI (step 1327, first
//! part, docs/NEO-BOOPSI.md option C).
//!
//! - **Classes** with public names (`group`, `text`, `button`, `slider`,
//!   ...), the Amiga names as aliases (`groupgclass`, `propgclass`), and
//!   the Neo Kit gadgets K33 to K40 of steps 617 to 619 as the first
//!   classes of their own (`list`, `tabs`, `lamp`, `link`, `about`,
//!   `process`, `colorpicker`).
//! - **Typed attributes**: every attribute has a number, a name and a kind
//!   (number, yes/no, colour); a slider keeps its value between its
//!   minimum and maximum by itself.
//! - **Notification**: "when the slider's value changes, set the text's
//!   value to it" is one line, `notify`. A change that changes nothing
//!   does not notify again, so two objects tied both ways do not loop.
//! - **Automatic layout in groups**: every object says how small it can
//!   be (from its text, so a Serbian or Cyrillic label that is longer
//!   makes the window grow by itself); a group puts its children in a row
//!   or a column and shares the extra room by weight.
//!
//! No allocation: a `Ui` holds a fixed number of objects and notes, so it
//! works in every Neo program, Neo DOS included. Drawing goes through the
//! `Paint` trait: the desk paints with Neo Kit's canvas, Neo DOS paints
//! with letters (`UI SHOW`). Statically linked until the Genode move
//! (decision of 11 December 2026: option C now, real shared libraries
//! after Genode).
//!
//! Inspired by: BOOPSI (AmigaOS 2.0, Commodore, 1990), MUI groups and
//! notification (Stefan Stuntz, Amiga, 1993), ReAction `layout.gadget`
//! (AmigaOS 3.5, 1999).

#![cfg_attr(not(test), no_std)]

pub mod shell;
pub mod tell;

pub const NAME: &str = "neo-ui.library";
pub const ALIAS: &str = "intuition.library";
pub const VERSION: &str = "0.1";

/// An object's number inside its `Ui`.
pub type Id = u16;
/// No object (a root has no parent).
pub const NONE: Id = u16::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Group,
    Text,
    Button,
    Slider,
    Check,
    List,
    Tabs,
    Lamp,
    Link,
    About,
    Process,
    ColorPicker,
}

/// The public classes: class, name, Amiga alias, what it is (SR, EN).
pub const CLASSES: [(Class, &str, &str, &str, &str); 12] = [
    (Class::Group, "group", "groupgclass", "red ili kolona drugih objekata", "a row or a column of other objects"),
    (Class::Text, "text", "textclass", "tekst ili broj", "a text or a number"),
    (Class::Button, "button", "buttongclass", "dugme", "a button"),
    (
        Class::Slider,
        "slider",
        "propgclass",
        "klizač između najmanje i najveće vrednosti",
        "a slider between a minimum and a maximum",
    ),
    (Class::Check, "check", "checkboxclass", "kvačica da ili ne", "a yes or no tick"),
    (Class::List, "list", "listviewclass", "spisak redova (K33)", "a list of rows (K33)"),
    (Class::Tabs, "tabs", "registerclass", "kartice nad stranom (K34)", "tabs over a page (K34)"),
    (Class::Lamp, "lamp", "lampclass", "lampica stanja (K35)", "a state lamp (K35)"),
    (Class::Link, "link", "urltextclass", "link koji se otvara klikom (K36)", "a link opened by a click (K36)"),
    (Class::About, "about", "aboutclass", "jedan prozor O programu (K37)", "one About window (K37)"),
    (
        Class::Process,
        "process",
        "processclass",
        "rad u pozadini sa trakom (K38)",
        "work in the background with a bar (K38)",
    ),
    (Class::ColorPicker, "colorpicker", "colorwheelclass", "birač boja (K39)", "a colour picker (K39)"),
];

pub fn class_by_name(name: &str) -> Option<Class> {
    CLASSES.iter().find(|c| c.1.eq_ignore_ascii_case(name) || c.2.eq_ignore_ascii_case(name)).map(|c| c.0)
}

pub fn class_name(c: Class) -> &'static str {
    CLASSES.iter().find(|x| x.0 == c).map_or("?", |x| x.1)
}

/// The kind of an attribute's value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Number,
    YesNo,
    Colour,
}

pub const A_VALUE: u32 = 1;
pub const A_MIN: u32 = 2;
pub const A_MAX: u32 = 3;
/// A group's direction: 1 a row, 0 a column.
pub const A_HORIZ: u32 = 4;
pub const A_DISABLED: u32 = 5;
/// How much of the extra room an object takes (0 none, default 1 for
/// sliders, lists and processes, 0 for the rest).
pub const A_WEIGHT: u32 = 6;
/// A button's press: set to 1 when it is clicked.
pub const A_PRESSED: u32 = 7;
/// A list's number of rows, or the tabs' number of cards.
pub const A_ENTRIES: u32 = 8;
pub const A_COLOUR: u32 = 9;
/// A lamp's state: 0 off, 1 on, 2 waiting, 3 error (K35).
pub const A_STATE: u32 = 10;
/// A list's sort arrow (K40): 0 none, 1 up (A to Ž), 2 down.
pub const A_SORT: u32 = 11;
/// Rows a person may change (K33, K34): F2 or a click on the chosen row
/// edits it; tabs get a + and a close mark; rows and tabs move by drag.
pub const A_EDIT: u32 = 12;
/// A list's columns (K33): cells stand between `;`, the first row holds
/// the titles; a click on a title sorts by it, a drag moves the column.
pub const A_COLUMNS: u32 = 13;
/// The column the list is sorted by, from 0.
pub const A_SORT_COLUMN: u32 = 14;

/// Every attribute: number, name, Amiga alias, kind.
pub const ATTRS: [(u32, &str, &str, Kind); 14] = [
    (A_VALUE, "value", "MUIA_Numeric_Value", Kind::Number),
    (A_MIN, "min", "MUIA_Numeric_Min", Kind::Number),
    (A_MAX, "max", "MUIA_Numeric_Max", Kind::Number),
    (A_HORIZ, "horiz", "MUIA_Group_Horiz", Kind::YesNo),
    (A_DISABLED, "disabled", "MUIA_Disabled", Kind::YesNo),
    (A_WEIGHT, "weight", "MUIA_Weight", Kind::Number),
    (A_PRESSED, "pressed", "MUIA_Pressed", Kind::YesNo),
    (A_ENTRIES, "entries", "MUIA_List_Entries", Kind::Number),
    (A_COLOUR, "colour", "MUIA_Coloradjust_RGB", Kind::Colour),
    (A_STATE, "state", "MUIA_Lamp_Color", Kind::Number),
    (A_SORT, "sort", "MUIA_List_SortColumn", Kind::Number),
    (A_EDIT, "edit", "MUIA_List_DragSortable", Kind::YesNo),
    (A_COLUMNS, "columns", "MUIA_List_Format", Kind::Number),
    (A_SORT_COLUMN, "sortcolumn", "MUIA_List_SortColumn2", Kind::Number),
];

pub fn attr_by_name(name: &str) -> Option<u32> {
    let n = if name.eq_ignore_ascii_case("color") { "colour" } else { name };
    ATTRS.iter().find(|a| a.1.eq_ignore_ascii_case(n) || a.2.eq_ignore_ascii_case(n)).map(|a| a.0)
}

pub fn attr_name(tag: u32) -> &'static str {
    ATTRS.iter().find(|a| a.0 == tag).map_or("?", |a| a.1)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Full,
    NoSuchObject,
    NotAGroup,
}

/// What a note puts into the target attribute.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Put {
    /// The value that triggered the note (MUIV_TriggerValue).
    Triggered,
    /// The opposite yes/no (MUIV_NotTriggerValue).
    Not,
    /// A fixed number.
    Fixed(i64),
}

#[derive(Clone, Copy)]
struct Note {
    src: Id,
    tag: u32,
    /// Only when the new value is this one (None: every time).
    when: Option<i64>,
    dst: Id,
    dst_tag: u32,
    put: Put,
}

const ATTR_SLOTS: usize = 10;
/// Room for an object's text; a list's or the tabs' rows share it,
/// with `|` between them.
const TEXT_MAX: usize = 512;
/// The most rows a list or tabs keep.
pub const ROWS_MAX: usize = 32;

#[derive(Clone, Copy)]
struct Obj {
    used: bool,
    class: Class,
    parent: Id,
    attrs: [(u32, i64); ATTR_SLOTS],
    n: usize,
    text: [u8; TEXT_MAX],
    tlen: usize,
    rect: (i32, i32, i32, i32),
}

const EMPTY: Obj = Obj {
    used: false,
    class: Class::Text,
    parent: NONE,
    attrs: [(0, 0); ATTR_SLOTS],
    n: 0,
    text: [0; TEXT_MAX],
    tlen: 0,
    rect: (0, 0, 0, 0),
};

/// Sizes the layout works in: a letter's width, a line's height, the
/// room inside a frame and between objects. The desk uses pixels, Neo
/// DOS letters.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub char_w: i32,
    pub line_h: i32,
    pub pad: i32,
    pub spacing: i32,
}

pub const PIXELS: Metrics = Metrics { char_w: 8, line_h: 16, pad: 4, spacing: 4 };
pub const LETTERS: Metrics = Metrics { char_w: 1, line_h: 1, pad: 1, spacing: 0 };

/// The colours an object asks for; the painter picks them from the look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Page,
    Ink,
    Muted,
    Line,
    Accent,
}

/// A part of a list or of tabs under a point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// A row, or a tab.
    Row(usize),
    /// A column's title.
    Title(usize),
    /// A tab's close mark.
    Close(usize),
    /// The + after the last tab.
    Add,
}

/// The longest text edited in place.
pub const EDIT_MAX: usize = 48;

#[derive(Clone, Copy)]
struct Edit {
    id: Id,
    row: usize,
    cell: usize,
    buf: [u8; EDIT_MAX],
    n: usize,
}

/// What draws the objects: Neo Kit's canvas on the desk, letters in Neo DOS.
pub trait Paint {
    fn fill(&mut self, r: (i32, i32, i32, i32), role: Role);
    /// A colour of its own (the colour picker, K39); where the painter
    /// has no colours, the accent.
    fn colour(&mut self, r: (i32, i32, i32, i32), _rgb: u32) {
        self.fill(r, Role::Accent);
    }
    fn frame(&mut self, r: (i32, i32, i32, i32), role: Role);
    /// A button's body in the look's button set (K40); false: a plain
    /// frame is drawn.
    fn button(&mut self, _r: (i32, i32, i32, i32), _focus: bool, _on: bool) -> bool {
        false
    }
    /// A lamp's picture, `state` as `A_STATE` (K35); false: the shape is
    /// written with letters.
    fn lamp(&mut self, _r: (i32, i32, i32, i32), _state: i64) -> bool {
        false
    }
    fn text(&mut self, x: i32, y: i32, s: &str, role: Role);
    /// Words that stand alone, in the system's own letters where the
    /// painter has them (step 1683); with `room`, in its middle. `cells`
    /// is how wide `text` would draw them.
    fn label(&mut self, x: i32, y: i32, s: &str, role: Role, (room, cells): (i32, i32)) {
        self.text(x + (room - cells).max(0) / 2, y, s, role);
    }
}

/// A window's objects and notes. `N` objects, `M` notes.
pub struct Ui<const N: usize, const M: usize> {
    objs: [Obj; N],
    notes: [Option<Note>; M],
    /// How deep notes are firing now (a guard against long chains).
    depth: u8,
    /// The object the keyboard works on (Tab moves it), or NONE.
    focus: Id,
    /// The row edited in place, if any.
    edit: Option<Edit>,
    /// Where the button went down: the object and its part.
    held: Option<(Id, Part)>,
}

/// The keys an object answers when it has the focus (step 1327).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    /// The next object that takes keys.
    Tab,
    /// Shift+Tab: the one before.
    BackTab,
    Left,
    Right,
    Up,
    Down,
    /// Space or Enter: a button is pressed, a check turns over.
    Press,
}

/// The numbers of [`Ui::call`], the one call script languages use (Neo
/// BASIC's NEWOBJECT, SETATTR, GETATTR, NOTIFY).
pub const CALL_NEW: u8 = 0;
pub const CALL_SET: u8 = 1;
pub const CALL_GET: u8 = 2;
pub const CALL_NOTIFY: u8 = 3;
pub const CALL_TEXT: u8 = 4;
/// What [`Ui::call`] gives when it cannot do it.
pub const CALL_NONE: i64 = i64::MIN;

impl<const N: usize, const M: usize> Default for Ui<N, M> {
    fn default() -> Self {
        Self::new()
    }
}

fn chars(s: &str) -> i32 {
    s.chars().count() as i32
}

impl<const N: usize, const M: usize> Ui<N, M> {
    pub const fn new() -> Self {
        Ui { objs: [EMPTY; N], notes: [None; M], depth: 0, focus: NONE, edit: None, held: None }
    }

    /// Takes every object and note away.
    pub fn clear(&mut self) {
        // One by one: a whole array would first stand on the stack.
        for o in self.objs.iter_mut() {
            *o = EMPTY;
        }
        self.notes = [None; M];
        self.focus = NONE;
        self.edit = None;
        self.held = None;
    }

    /// Does this object take keys (and so the focus)?
    pub fn takes_keys(&self, id: Id) -> bool {
        matches!(
            self.class(id),
            Some(
                Class::Button
                    | Class::Slider
                    | Class::Check
                    | Class::List
                    | Class::Tabs
                    | Class::Link
                    | Class::ColorPicker
            )
        ) && self.get(id, A_DISABLED) != Some(1)
    }

    /// The object with the focus, if any.
    pub fn focus(&self) -> Option<Id> {
        (self.focus != NONE && self.class(self.focus).is_some()).then_some(self.focus)
    }

    /// Gives `id` the focus (one that takes keys), or takes it away (NONE).
    pub fn set_focus(&mut self, id: Id) -> bool {
        if id == NONE || self.takes_keys(id) {
            self.focus = id;
            return true;
        }
        false
    }

    /// A key: Tab and Shift+Tab move the focus in the order the objects
    /// were made (wrapping around); arrows move a slider by one (Up and
    /// Down by a tenth), a list's row, the tabs' card; Press presses.
    /// Returns the object that took it.
    pub fn key(&mut self, k: Key) -> Option<Id> {
        if matches!(k, Key::Tab | Key::BackTab) {
            let ids: [Id; N] = core::array::from_fn(|i| i as Id);
            let order = ids.iter().copied().filter(|&i| self.takes_keys(i));
            let cur = self.focus();
            let next = if k == Key::Tab {
                let mut after = order.clone().skip_while(|&i| Some(i) != cur).skip(1);
                after.next().or_else(|| order.clone().next())
            } else {
                let before = order.clone().take_while(|&i| Some(i) != cur).last();
                if cur.is_some() && before.is_some() {
                    before
                } else {
                    order.last()
                }
            };
            self.focus = next.unwrap_or(NONE);
            return next;
        }
        let id = self.focus()?;
        if !self.takes_keys(id) {
            return None;
        }
        let v = self.get(id, A_VALUE).unwrap_or(0);
        let class = self.class(id)?;
        match (class, k) {
            (Class::Button, Key::Press) => {
                let _ = self.set(id, A_PRESSED, 1);
            }
            (Class::Check, Key::Press) => {
                let _ = self.set(id, A_VALUE, (v == 0) as i64);
            }
            (Class::Slider, _) => {
                let (lo, hi) = (self.get(id, A_MIN).unwrap_or(0), self.get(id, A_MAX).unwrap_or(100));
                let big = ((hi - lo) / 10).max(1);
                let d = match k {
                    Key::Left => -1,
                    Key::Right => 1,
                    Key::Down => -big,
                    Key::Up => big,
                    _ => 0,
                };
                let _ = self.set(id, A_VALUE, v + d);
            }
            (Class::Link, Key::Press) => {
                let _ = self.set(id, A_PRESSED, 1);
            }
            (Class::ColorPicker, Key::Left | Key::Right | Key::Up | Key::Down) => {
                // K39: arrows walk the hue by 15 degrees, Up and Down the
                // brightness by a tenth.
                let rgb = self.get(id, A_COLOUR).unwrap_or(0) as u32;
                let (h, sa, va) = to_hsv(rgb);
                let (h, sa, va) = if sa == 0 && va == 0 { (h, 100, 100) } else { (h, sa, va) };
                let c = match k {
                    Key::Left => from_hsv(h - 15, sa, va),
                    Key::Right => from_hsv(h + 15, sa, va),
                    Key::Up => from_hsv(h, sa, va + 10),
                    _ => from_hsv(h, sa, va - 10),
                };
                let _ = self.set(id, A_COLOUR, c as i64);
            }
            (Class::List | Class::Tabs, Key::Left | Key::Up | Key::Right | Key::Down) => {
                let rows = match class {
                    Class::Tabs => self.text(id).split('|').count() as i64,
                    _ => self.get(id, A_ENTRIES).unwrap_or(0),
                };
                let d = if matches!(k, Key::Left | Key::Up) { -1 } else { 1 };
                let _ = self.set(id, A_VALUE, (v + d).clamp(0, (rows - 1).max(0)));
            }
            _ => return None,
        }
        Some(id)
    }

    /// One call by numbers for script languages: `op` is one of `CALL_*`.
    /// NEW: `words` the class, n[0] the parent (-1 none); the new id.
    /// SET: n[0] id, n[1] value, `words` the attribute; the value kept.
    /// GET: n[0] id, `words` the attribute. TEXT: n[0] id, `words` the
    /// text; 0. NOTIFY: n = src, when (i64::MIN any change), dst, value
    /// (i64::MIN the triggering value), `words` "attr attr"; 0.
    /// [`CALL_NONE`] when it cannot be done.
    pub fn call(&mut self, op: u8, n: [i64; 4], words: &str) -> i64 {
        let id = |x: i64| Id::try_from(x).unwrap_or(NONE);
        let r = match op {
            CALL_NEW => {
                let parent = if n[0] < 0 { NONE } else { id(n[0]) };
                class_by_name(words.trim()).and_then(|c| self.new_object(c, parent).ok()).map(|i| i as i64)
            }
            CALL_SET => attr_by_name(words.trim()).and_then(|t| self.set(id(n[0]), t, n[1]).ok()),
            CALL_GET => attr_by_name(words.trim()).and_then(|t| self.get(id(n[0]), t)),
            CALL_TEXT => self.set_text(id(n[0]), words).ok().map(|_| 0),
            CALL_NOTIFY => {
                let mut w = words.split_whitespace();
                let (Some(a), Some(b)) = (w.next().and_then(attr_by_name), w.next().and_then(attr_by_name)) else {
                    return CALL_NONE;
                };
                let when = (n[1] != i64::MIN).then_some(n[1]);
                let put = if n[3] == i64::MIN { Put::Triggered } else { Put::Fixed(n[3]) };
                self.notify(id(n[0]), a, when, id(n[2]), b, put).ok().map(|_| 0)
            }
            _ => None,
        };
        r.unwrap_or(CALL_NONE)
    }

    /// NEWOBJECT: a new object of `class`, inside group `parent` (or NONE
    /// for a window's root). A slider starts at 0 of 0..100.
    pub fn new_object(&mut self, class: Class, parent: Id) -> Result<Id, Error> {
        if parent != NONE {
            match self.obj(parent) {
                Some(p) if p.class == Class::Group => {}
                Some(_) => return Err(Error::NotAGroup),
                None => return Err(Error::NoSuchObject),
            }
        }
        let i = self.objs.iter().position(|o| !o.used).ok_or(Error::Full)?;
        self.objs[i] = Obj { used: true, class, parent, ..EMPTY };
        let id = i as Id;
        match class {
            Class::Slider | Class::Process => {
                self.put(id, A_MAX, 100);
                self.put(id, A_WEIGHT, 1);
            }
            Class::List => self.put(id, A_WEIGHT, 1),
            _ => {}
        }
        Ok(id)
    }

    fn obj(&self, id: Id) -> Option<&Obj> {
        self.objs.get(id as usize).filter(|o| o.used)
    }

    pub fn class(&self, id: Id) -> Option<Class> {
        self.obj(id).map(|o| o.class)
    }

    pub fn parent(&self, id: Id) -> Option<Id> {
        self.obj(id).map(|o| o.parent)
    }

    /// The objects in use, in the order they were made.
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.objs.iter().enumerate().filter(|(_, o)| o.used).map(|(i, _)| i as Id)
    }

    pub fn children(&self, id: Id) -> impl Iterator<Item = Id> + '_ {
        self.ids().filter(move |&c| self.objs[c as usize].parent == id)
    }

    /// Writes an attribute without notes or checks.
    fn put(&mut self, id: Id, tag: u32, v: i64) {
        let o = &mut self.objs[id as usize];
        if let Some(a) = o.attrs[..o.n].iter_mut().find(|a| a.0 == tag) {
            a.1 = v;
        } else if o.n < ATTR_SLOTS {
            o.attrs[o.n] = (tag, v);
            o.n += 1;
        }
    }

    /// GETATTR.
    pub fn get(&self, id: Id, tag: u32) -> Option<i64> {
        let o = self.obj(id)?;
        o.attrs[..o.n].iter().find(|a| a.0 == tag).map(|a| a.1).or(match tag {
            A_VALUE | A_MIN | A_HORIZ | A_DISABLED | A_PRESSED | A_ENTRIES | A_STATE | A_COLOUR => Some(0),
            A_WEIGHT => Some(0),
            _ => None,
        })
    }

    /// SETATTR: sets an attribute; a slider's value stays between its
    /// minimum and maximum. When the value really changes, the notes on
    /// it fire. Returns the value that was kept.
    pub fn set(&mut self, id: Id, tag: u32, v: i64) -> Result<i64, Error> {
        let o = self.obj(id).ok_or(Error::NoSuchObject)?;
        let class = o.class;
        let mut v = v;
        if tag == A_VALUE && matches!(class, Class::Slider | Class::Process) {
            let (lo, hi) = (self.get(id, A_MIN).unwrap_or(0), self.get(id, A_MAX).unwrap_or(100));
            v = v.clamp(lo.min(hi), hi.max(lo));
        }
        if matches!(tag, A_HORIZ | A_DISABLED | A_PRESSED) {
            v = (v != 0) as i64;
        }
        let before = self.get(id, tag);
        self.put(id, tag, v);
        if before != Some(v) || tag == A_PRESSED {
            self.fire(id, tag, v);
        }
        Ok(v)
    }

    fn fire(&mut self, src: Id, tag: u32, v: i64) {
        // Eight steps of notes in a row is more than any window needs; a
        // longer chain is a loop through different values.
        if self.depth >= 8 {
            return;
        }
        self.depth += 1;
        for k in 0..M {
            let Some(n) = self.notes[k] else { continue };
            if n.src != src || n.tag != tag || n.when.is_some_and(|w| w != v) {
                continue;
            }
            let put = match n.put {
                Put::Triggered => v,
                Put::Not => (v == 0) as i64,
                Put::Fixed(x) => x,
            };
            let _ = self.set(n.dst, n.dst_tag, put);
        }
        self.depth -= 1;
    }

    /// NOTIFY: when `src`'s attribute `tag` changes (to `when`, or to
    /// anything), `dst`'s attribute `dst_tag` gets `put`.
    pub fn notify(
        &mut self,
        src: Id,
        tag: u32,
        when: Option<i64>,
        dst: Id,
        dst_tag: u32,
        put: Put,
    ) -> Result<(), Error> {
        if self.obj(src).is_none() || self.obj(dst).is_none() {
            return Err(Error::NoSuchObject);
        }
        let slot = self.notes.iter().position(|n| n.is_none()).ok_or(Error::Full)?;
        self.notes[slot] = Some(Note { src, tag, when, dst, dst_tag, put });
        Ok(())
    }

    pub fn notes(&self) -> usize {
        self.notes.iter().filter(|n| n.is_some()).count()
    }

    /// An object's text: a label, a button's word, a link's address, the
    /// tabs' names split by `|`.
    pub fn set_text(&mut self, id: Id, s: &str) -> Result<(), Error> {
        self.obj(id).ok_or(Error::NoSuchObject)?;
        let o = &mut self.objs[id as usize];
        let mut n = s.len().min(TEXT_MAX);
        while n > 0 && !s.is_char_boundary(n) {
            n -= 1;
        }
        o.text[..n].copy_from_slice(&s.as_bytes()[..n]);
        o.tlen = n;
        if matches!(o.class, Class::Tabs | Class::List) {
            let rows =
                if n == 0 { 0 } else { core::str::from_utf8(&o.text[..n]).unwrap_or("").split('|').count() as i64 };
            self.put(id, A_ENTRIES, rows);
            let v = self.get(id, A_VALUE).unwrap_or(0);
            self.put(id, A_VALUE, v.clamp(0, (rows - 1).max(0)));
        }
        Ok(())
    }

    /// Row `n` of a list or a card's name of tabs (from 0), or "".
    pub fn row(&self, id: Id, n: usize) -> &str {
        let t = self.text(id);
        if t.is_empty() {
            return "";
        }
        t.split('|').nth(n).unwrap_or("")
    }

    /// The rows of a list or tabs, as `ROWS_MAX` slices of its text.
    fn rows(&self, id: Id) -> ([(usize, usize); ROWS_MAX], usize) {
        let mut out = [(0, 0); ROWS_MAX];
        let t = self.text(id);
        let mut k = 0;
        if !t.is_empty() {
            let mut at = 0;
            for r in t.split('|') {
                if k == ROWS_MAX {
                    break;
                }
                out[k] = (at, at + r.len());
                k += 1;
                at += r.len() + 1;
            }
        }
        (out, k)
    }

    /// Writes the rows back in `order` (indexes into `rows`), with
    /// `extra` put in at place `at` (K33 and K34: edit, add, close, move).
    fn rebuild(
        &mut self,
        id: Id,
        order: &[usize],
        swap: Option<(usize, &str)>,
        extra: Option<(usize, &str)>,
    ) -> Result<(), Error> {
        let (rows, _) = self.rows(id);
        let mut buf = [0u8; TEXT_MAX];
        let mut n = 0;
        let mut first = true;
        let old = self.objs[id as usize].text;
        let mut push = |b: &[u8], n: &mut usize, first: &mut bool| -> bool {
            let need = b.len() + (!*first) as usize;
            if *n + need > TEXT_MAX {
                return false;
            }
            if !*first {
                buf[*n] = b'|';
                *n += 1;
            }
            buf[*n..*n + b.len()].copy_from_slice(b);
            *n += b.len();
            *first = false;
            true
        };
        let total = order.len() + extra.is_some() as usize;
        let mut src = order.iter();
        for place in 0..total {
            let ok = match extra {
                Some((at, t)) if at == place => push(t.as_bytes(), &mut n, &mut first),
                _ => {
                    let Some(&i) = src.next() else { break };
                    match swap {
                        Some((k, t)) if k == i => push(t.as_bytes(), &mut n, &mut first),
                        _ => push(&old[rows[i].0..rows[i].1], &mut n, &mut first),
                    }
                }
            };
            if !ok {
                return Err(Error::Full);
            }
        }
        let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
        // Safe copy: set_text copies out of `buf`.
        let mut copy = [0u8; TEXT_MAX];
        copy[..text.len()].copy_from_slice(text.as_bytes());
        self.set_text(id, core::str::from_utf8(&copy[..text.len()]).unwrap_or(""))
    }

    fn row_order(&self, id: Id) -> ([usize; ROWS_MAX], usize) {
        let (_, k) = self.rows(id);
        (core::array::from_fn(|i| i), k)
    }

    /// K33: edits row `n` in place (F2 in a list).
    pub fn set_row(&mut self, id: Id, n: usize, text: &str) -> Result<(), Error> {
        let (order, k) = self.row_order(id);
        if n >= k || text.contains('|') {
            return Err(Error::NoSuchObject);
        }
        self.rebuild(id, &order[..k], Some((n, text)), None)
    }

    /// K33 and K34: a new row (a new tab) at place `at` (or the end).
    pub fn add_row(&mut self, id: Id, at: usize, text: &str) -> Result<(), Error> {
        let (order, k) = self.row_order(id);
        if k == ROWS_MAX || text.contains('|') {
            return Err(Error::Full);
        }
        self.rebuild(id, &order[..k], None, Some((at.min(k), text)))
    }

    /// K34: takes row (tab) `n` away; the choice stays on a row there.
    pub fn remove_row(&mut self, id: Id, n: usize) -> Result<(), Error> {
        let (order, k) = self.row_order(id);
        if n >= k {
            return Err(Error::NoSuchObject);
        }
        let mut keep = [0usize; ROWS_MAX];
        let mut m = 0;
        for &i in order[..k].iter().filter(|&&i| i != n) {
            keep[m] = i;
            m += 1;
        }
        self.rebuild(id, &keep[..m], None, None)
    }

    /// K34: moves row (tab) `from` to place `to`, as a drag does; the
    /// choice moves with it when it was the one chosen.
    pub fn move_row(&mut self, id: Id, from: usize, to: usize) -> Result<(), Error> {
        let (order, k) = self.row_order(id);
        if from >= k || to >= k {
            return Err(Error::NoSuchObject);
        }
        let mut o = [0usize; ROWS_MAX];
        let mut m = 0;
        for &i in order[..k].iter().filter(|&&i| i != from) {
            o[m] = i;
            m += 1;
        }
        o.copy_within(to..m, to + 1);
        o[to] = from;
        let picked = self.get(id, A_VALUE) == Some(from as i64);
        self.rebuild(id, &o[..k], None, None)?;
        if picked {
            self.put(id, A_VALUE, to as i64);
        }
        Ok(())
    }

    /// K33 with K40's arrows: sorts the rows in Serbian order (č after c,
    /// đ after d, lj after l; Cyrillic in azbuka order), up or down, and
    /// shows the arrow.
    pub fn sort_rows(&mut self, id: Id, down: bool) -> Result<(), Error> {
        let (rows, k) = self.rows(id);
        let (mut order, _) = self.row_order(id);
        let t = self.objs[id as usize].text;
        // With columns the titles stay first and the chosen column counts.
        let cols = self.columns(id);
        let by = self.get(id, A_SORT_COLUMN).unwrap_or(0).max(0) as usize;
        let from = (cols > 1) as usize;
        let text = |i: usize| {
            let row = core::str::from_utf8(&t[rows[i].0..rows[i].1]).unwrap_or("");
            if cols > 1 {
                row.split(';').nth(by).unwrap_or("")
            } else {
                row
            }
        };
        // Insertion sort: lists are short and there is no allocation.
        for i in from + 1..k {
            let mut j = i;
            while j > from && {
                let c = cell_cmp(text(order[j - 1]), text(order[j]));
                if down {
                    c == core::cmp::Ordering::Less
                } else {
                    c == core::cmp::Ordering::Greater
                }
            } {
                order.swap(j - 1, j);
                j -= 1;
            }
        }
        self.rebuild(id, &order[..k], None, None)?;
        self.put(id, A_SORT, if down { 2 } else { 1 });
        Ok(())
    }

    fn live(&self, id: Id) -> bool {
        self.get(id, A_EDIT) == Some(1) && self.get(id, A_DISABLED) != Some(1)
    }

    /// A list's columns, at least 1.
    fn columns(&self, id: Id) -> usize {
        match self.class(id) {
            Some(Class::List) => self.get(id, A_COLUMNS).unwrap_or(1).clamp(1, 8) as usize,
            _ => 1,
        }
    }

    /// Each column's width in letters, with two between columns.
    fn widths(&self, id: Id) -> ([i32; 8], usize) {
        let k = self.columns(id);
        let mut w = [0i32; 8];
        for r in self.text(id).split('|') {
            for (c, cell) in r.split(';').take(k).enumerate() {
                w[c] = w[c].max(chars(cell) + 2);
            }
        }
        (w, k)
    }

    /// The part of a list or of tabs under a point, as painted.
    pub fn part(&self, id: Id, x: i32, y: i32) -> Option<Part> {
        let r = self.rect(id);
        let unit = cw(r, self.min_size(id, &LETTERS));
        match self.class(id)? {
            Class::List => {
                let lh = if unit > 1 { 16 } else { 1 };
                let (_, k) = self.rows(id);
                if y <= r.1 {
                    return None;
                }
                let line = ((y - r.1 - 1) / lh) as usize;
                let titles = self.columns(id) > 1;
                if titles && line == 0 {
                    let (w, cols) = self.widths(id);
                    let mut at = r.0 + 2 * unit;
                    for (c, wide) in w[..cols].iter().enumerate() {
                        if x < at + wide * unit {
                            return Some(Part::Title(c));
                        }
                        at += wide * unit;
                    }
                    return Some(Part::Title(cols - 1));
                }
                let n = self.top(id, r, lh) + line;
                (n < k).then_some(Part::Row(n))
            }
            Class::Tabs => {
                let live = self.live(id);
                let pick = self.get(id, A_VALUE).unwrap_or(0) as usize;
                let mut at = r.0;
                for (i, s) in self.text(id).split('|').enumerate() {
                    let close = live && i == pick;
                    let w = (chars(s) + 2 + 2 * close as i32) * unit;
                    if x >= at && x < at + w {
                        return Some(if close && x >= at + w - 3 * unit { Part::Close(i) } else { Part::Row(i) });
                    }
                    at += w;
                }
                (live && x >= at && x < at + 3 * unit).then_some(Part::Add)
            }
            _ => None,
        }
    }

    /// The column under `x` in a list.
    fn cell_at(&self, id: Id, x: i32) -> usize {
        let r = self.rect(id);
        let unit = cw(r, self.min_size(id, &LETTERS));
        let (w, cols) = self.widths(id);
        let mut at = r.0 + 2 * unit;
        for (c, wide) in w[..cols].iter().enumerate() {
            at += wide * unit;
            if x < at {
                return c;
            }
        }
        cols - 1
    }

    /// The first row a list shows, so that the chosen one is in sight (with
    /// titles, the titles stay on top).
    fn top(&self, id: Id, r: (i32, i32, i32, i32), lh: i32) -> usize {
        let pick = self.get(id, A_VALUE).unwrap_or(0) as usize;
        let room = ((r.3 - 2) / lh).max(1) as usize;
        pick.saturating_sub(room - 1)
    }

    /// The button let go at a point (K33, K34): on another row or tab the
    /// held one moves there, on another title the column does; on the same
    /// title the list is sorted by it, and turned over the second time.
    pub fn release(&mut self, x: i32, y: i32) -> Option<Id> {
        let (id, from) = self.held.take()?;
        let to = self.part(id, x, y)?;
        match (from, to) {
            (Part::Row(a), Part::Row(b)) if a != b && self.live(id) => {
                self.move_row(id, a, b).ok()?;
                let _ = self.set(id, A_VALUE, b as i64);
            }
            (Part::Title(a), Part::Title(b)) if a == b => {
                let again = self.get(id, A_SORT) == Some(1) && self.get(id, A_SORT_COLUMN).unwrap_or(0) == a as i64;
                self.put(id, A_SORT_COLUMN, a as i64);
                self.sort_rows(id, again).ok()?;
            }
            (Part::Title(a), Part::Title(b)) => self.move_column(id, a, b).ok()?,
            _ => return None,
        }
        Some(id)
    }

    /// K33: column `from` to place `to`, in the titles and in every row.
    pub fn move_column(&mut self, id: Id, from: usize, to: usize) -> Result<(), Error> {
        let k = self.columns(id);
        if from >= k || to >= k {
            return Err(Error::NoSuchObject);
        }
        let mut out = [0u8; TEXT_MAX];
        let mut n = 0;
        let mut push = |s: &str| {
            let m = s.len().min(TEXT_MAX - n);
            out[n..n + m].copy_from_slice(&s.as_bytes()[..m]);
            n += m;
        };
        for (i, row) in self.text(id).split('|').enumerate() {
            if i > 0 {
                push("|");
            }
            for place in 0..k {
                if place > 0 {
                    push(";");
                }
                // Which old column stands at this place now.
                let old = match place {
                    p if p == to => from,
                    p if from < to && (from..to).contains(&p) => p + 1,
                    p if to < from && p > to && p <= from => p - 1,
                    p => p,
                };
                push(row.split(';').nth(old).unwrap_or(""));
            }
        }
        if n == TEXT_MAX {
            return Err(Error::Full);
        }
        let sorted = self.get(id, A_SORT_COLUMN).unwrap_or(0) as usize;
        let now = match sorted {
            s if s == from => to,
            s if from < to && s > from && s <= to => s - 1,
            s if to < from && s >= to && s < from => s + 1,
            s => s,
        };
        self.put(id, A_SORT_COLUMN, now as i64);
        self.set_text(id, core::str::from_utf8(&out[..n]).unwrap_or(""))
    }

    /// K33: begins editing the chosen row (or tab) in place; false when
    /// it may not be changed. With columns, `cell` is the one edited.
    pub fn edit(&mut self, id: Id, cell: usize) -> bool {
        let row = self.get(id, A_VALUE).unwrap_or(0) as usize;
        let (_, k) = self.rows(id);
        if !self.live(id) || row >= k {
            return false;
        }
        let mut e = Edit { id, row, cell, buf: [0; EDIT_MAX], n: 0 };
        let whole = self.row(id, row);
        let old = if self.columns(id) > 1 { whole.split(';').nth(cell).unwrap_or("") } else { whole };
        if old.len() > EDIT_MAX {
            return false;
        }
        e.buf[..old.len()].copy_from_slice(old.as_bytes());
        e.n = old.len();
        self.edit = Some(e);
        true
    }

    /// The object edited now, if any.
    pub fn editing(&self) -> Option<Id> {
        self.edit.map(|e| e.id)
    }

    /// A typed byte while editing: Enter keeps, Esc leaves it as it was,
    /// Tab keeps and goes to the next cell, Backspace takes a letter.
    /// Returns true when the row was changed.
    pub fn edit_key(&mut self, b: u8) -> bool {
        let Some(mut e) = self.edit else { return false };
        match b {
            0x1B => self.edit = None,
            b'\r' | b'\n' | b'\t' => {
                self.edit = None;
                let text = core::str::from_utf8(&e.buf[..e.n]).unwrap_or("");
                let cols = self.columns(e.id);
                let mut line = [0u8; TEXT_MAX];
                let mut n = 0;
                let mut push = |s: &str| {
                    let m = s.len().min(TEXT_MAX - n);
                    line[n..n + m].copy_from_slice(&s.as_bytes()[..m]);
                    n += m;
                };
                if cols > 1 {
                    let old = self.row(e.id, e.row);
                    for c in 0..cols {
                        if c > 0 {
                            push(";");
                        }
                        push(if c == e.cell { text } else { old.split(';').nth(c).unwrap_or("") });
                    }
                } else {
                    push(text);
                }
                let done = self.set_row(e.id, e.row, core::str::from_utf8(&line[..n]).unwrap_or("")).is_ok();
                if b == b'\t' && cols > 1 {
                    self.edit(e.id, (e.cell + 1) % cols);
                }
                return done;
            }
            8 | 0x7F => {
                while e.n > 0 {
                    e.n -= 1;
                    if e.buf[e.n] & 0xC0 != 0x80 {
                        break;
                    }
                }
                self.edit = Some(e);
            }
            b'|' | b';' => {}
            b if b >= 0x20 && e.n < EDIT_MAX => {
                e.buf[e.n] = b;
                e.n += 1;
                self.edit = Some(e);
            }
            _ => {}
        }
        false
    }

    /// K34: a new tab (or row) after the chosen one, chosen and edited.
    pub fn open_row(&mut self, id: Id, text: &str) -> bool {
        let (_, k) = self.rows(id);
        let at = if k == 0 { 0 } else { (self.get(id, A_VALUE).unwrap_or(0) as usize + 1).min(k) };
        if !self.live(id) || self.add_row(id, at, text).is_err() {
            return false;
        }
        let _ = self.set(id, A_VALUE, at as i64);
        self.edit(id, 0)
    }

    /// K34: closes tab (or row) `n`; the last tab stays.
    pub fn close_row(&mut self, id: Id, n: usize) -> bool {
        let (_, k) = self.rows(id);
        if !self.live(id) || k < 2 || self.columns(id) > 1 && n == 0 || self.remove_row(id, n).is_err() {
            return false;
        }
        let v = self.get(id, A_VALUE).unwrap_or(0);
        let _ = self.set(id, A_VALUE, if v > n as i64 { v - 1 } else { v.min(k as i64 - 2) });
        true
    }

    /// K36: a link's address, the part of its text after `|` (the label
    /// is before it).
    pub fn link_address(&self, id: Id) -> &str {
        self.text(id).split_once('|').map_or("", |x| x.1)
    }

    fn label(&self, id: Id) -> &str {
        let t = self.text(id);
        t.split_once('|').map_or(t, |x| x.0)
    }

    pub fn text(&self, id: Id) -> &str {
        self.obj(id).map_or("", |o| core::str::from_utf8(&o.text[..o.tlen]).unwrap_or(""))
    }

    /// What a text object shows: its text, or its value when it has none.
    fn shown<'a>(&'a self, id: Id, buf: &'a mut [u8; 24]) -> &'a str {
        let t = self.text(id);
        if !t.is_empty() {
            return t;
        }
        let v = self.get(id, A_VALUE).unwrap_or(0);
        number(v, buf)
    }

    /// How small an object can be, in the metrics' units.
    pub fn min_size(&self, id: Id, m: &Metrics) -> (i32, i32) {
        let Some(o) = self.obj(id) else { return (0, 0) };
        let mut buf = [0u8; 24];
        let line = m.line_h;
        // Buttons and tabs are a little taller than a line on the desk; in
        // letters a line is all there is.
        let vp = if m.line_h > 1 { m.pad } else { 0 };
        match o.class {
            Class::Group => {
                let horiz = self.get(id, A_HORIZ) == Some(1);
                let (mut w, mut h, mut k) = (0, 0, 0);
                for c in self.children(id) {
                    let (cw, ch) = self.min_size(c, m);
                    if horiz {
                        w += cw;
                        h = h.max(ch);
                    } else {
                        h += ch;
                        w = w.max(cw);
                    }
                    k += 1;
                }
                let gaps = (k - 1).max(0) * m.spacing;
                if horiz {
                    w += gaps;
                } else {
                    h += gaps;
                }
                (w + 2 * m.pad, h + 2 * m.pad)
            }
            Class::Text | Class::About => (chars(self.shown(id, &mut buf)) * m.char_w, line),
            Class::Link => (chars(self.label(id)) * m.char_w, line),
            Class::Button => ((chars(self.text(id)) + 2) * m.char_w + 2 * m.pad, line + vp),
            Class::Check => ((chars(self.text(id)) + 4) * m.char_w, line),
            Class::Slider | Class::Process => (16 * m.char_w, line),
            Class::Lamp => ((chars(self.text(id)) + 4) * m.char_w, line),
            Class::List => {
                let (rows, k) = self.rows(id);
                let t = self.text(id);
                let (wide, cols) = self.widths(id);
                let table: i32 = if cols > 1 { wide[..cols].iter().sum() } else { 0 };
                let widest = rows[..k].iter().map(|r| chars(&t[r.0..r.1]) + 2).max().unwrap_or(0).max(12);
                let widest = if cols > 1 { table + 2 } else { widest };
                let shown = (k as i32).clamp(3, 8);
                (widest * m.char_w + 2 * m.pad, shown * line + 2 * m.pad)
            }
            Class::Tabs => {
                let t = self.text(id);
                let w: i32 = t.split('|').map(|s| chars(s) + 2).sum();
                // Tabs a person may change: a close mark and a +.
                let w = w + if self.live(id) { 5 } else { 0 };
                (w * m.char_w, line + vp)
            }
            Class::ColorPicker => (12 * m.char_w, 2 * line + 2 * m.pad.max(1)),
        }
    }

    /// Places `id` and everything inside it in the rectangle; a group gives
    /// its children their smallest size along its direction plus a share
    /// of the extra room by weight, and its full width (or height) across.
    pub fn layout(&mut self, id: Id, r: (i32, i32, i32, i32), m: &Metrics) {
        if self.obj(id).is_none() {
            return;
        }
        self.objs[id as usize].rect = r;
        if self.objs[id as usize].class != Class::Group {
            return;
        }
        let horiz = self.get(id, A_HORIZ) == Some(1);
        let (x0, y0, w, h) = (r.0 + m.pad, r.1 + m.pad, r.2 - 2 * m.pad, r.3 - 2 * m.pad);
        let mut kids = [NONE; 64];
        let mut k = 0;
        for c in self.children(id) {
            if k < kids.len() {
                kids[k] = c;
                k += 1;
            }
        }
        let kids = &kids[..k];
        let along = |s: (i32, i32)| if horiz { s.0 } else { s.1 };
        let need: i32 =
            kids.iter().map(|&c| along(self.min_size(c, m))).sum::<i32>() + (k as i32 - 1).max(0) * m.spacing;
        let extra = ((if horiz { w } else { h }) - need).max(0);
        let weights: i64 = kids.iter().map(|&c| self.get(c, A_WEIGHT).unwrap_or(0).max(0)).sum();
        let mut at = if horiz { x0 } else { y0 };
        let mut given = 0;
        let mut weight_seen = 0i64;
        for &c in kids {
            let mut size = along(self.min_size(c, m));
            let wgt = self.get(c, A_WEIGHT).unwrap_or(0).max(0);
            if weights > 0 && wgt > 0 {
                weight_seen += wgt;
                // The last share takes what rounding left.
                let upto = (extra as i64 * weight_seen / weights) as i32;
                size += upto - given;
                given = upto;
            }
            let rect = if horiz { (at, y0, size, h) } else { (x0, at, w, size) };
            self.layout(c, rect, m);
            at += size + m.spacing;
        }
    }

    pub fn rect(&self, id: Id) -> (i32, i32, i32, i32) {
        self.obj(id).map_or((0, 0, 0, 0), |o| o.rect)
    }

    /// The deepest object at a point (after `layout`).
    pub fn hit(&self, x: i32, y: i32) -> Option<Id> {
        let inside = |r: (i32, i32, i32, i32)| x >= r.0 && y >= r.1 && x < r.0 + r.2 && y < r.1 + r.3;
        let mut best: Option<Id> = None;
        for id in self.ids() {
            if inside(self.rect(id)) && (best.is_none() || self.is_inside(id, best.unwrap_or(NONE))) {
                best = Some(id);
            }
        }
        best
    }

    /// Whether `inner` lies somewhere inside group `outer`.
    fn is_inside(&self, inner: Id, outer: Id) -> bool {
        let mut p = self.parent(inner).unwrap_or(NONE);
        while p != NONE {
            if p == outer {
                return true;
            }
            p = self.parent(p).unwrap_or(NONE);
        }
        false
    }

    /// A click at a point: a button is pressed, a check turns over, a
    /// slider jumps to the place, tabs pick the card. Returns the object.
    pub fn click(&mut self, x: i32, y: i32) -> Option<Id> {
        self.held = None;
        // A press while a row is edited keeps what is typed.
        if self.edit.is_some() {
            self.edit_key(b'\r');
        }
        let id = self.hit(x, y)?;
        if self.get(id, A_DISABLED) == Some(1) {
            return Some(id);
        }
        let r = self.rect(id);
        match self.class(id)? {
            Class::Button => {
                let _ = self.set(id, A_PRESSED, 1);
            }
            Class::Check => {
                let v = self.get(id, A_VALUE).unwrap_or(0);
                let _ = self.set(id, A_VALUE, (v == 0) as i64);
            }
            Class::Link => {
                let _ = self.set(id, A_PRESSED, 1);
            }
            Class::List | Class::Tabs => {
                let part = self.part(id, x, y);
                self.held = part.map(|p| (id, p));
                match part {
                    Some(Part::Row(n)) => {
                        let same = self.get(id, A_VALUE) == Some(n as i64);
                        let _ = self.set(id, A_VALUE, n as i64);
                        // A second click on the chosen row of a list edits
                        // it in place (K33), the cell under the pointer.
                        if same && self.class(id) == Some(Class::List) && self.live(id) {
                            let cell = self.cell_at(id, x);
                            self.edit(id, cell);
                        }
                    }
                    Some(Part::Close(n)) => {
                        self.close_row(id, n);
                    }
                    Some(Part::Add) => {
                        self.open_row(id, "");
                    }
                    _ => {}
                }
            }
            Class::Slider => {
                let (lo, hi) = (self.get(id, A_MIN).unwrap_or(0), self.get(id, A_MAX).unwrap_or(100));
                let span = (r.2 - 1).max(1) as i64;
                let v = lo + (hi - lo) * (x - r.0).clamp(0, r.2 - 1) as i64 / span;
                let _ = self.set(id, A_VALUE, v);
            }
            _ => {}
        }
        Some(id)
    }

    /// Draws `id` and everything inside it.
    pub fn paint(&self, id: Id, p: &mut dyn Paint) {
        let Some(o) = self.obj(id) else { return };
        let r = o.rect;
        let ink = if self.get(id, A_DISABLED) == Some(1) { Role::Muted } else { Role::Ink };
        // The object with the focus has its frame in the accent colour.
        let line = if self.focus() == Some(id) { Role::Accent } else { Role::Line };
        let mut buf = [0u8; 24];
        match o.class {
            Class::Group => {
                p.frame(r, Role::Line);
                for c in self.children(id) {
                    self.paint(c, p);
                }
            }
            Class::Text | Class::About => p.label(r.0, r.1, self.shown(id, &mut buf), ink, (0, 0)),
            Class::Link => p.label(r.0, r.1, self.label(id), Role::Accent, (0, 0)),
            Class::Button => {
                let on = self.get(id, A_PRESSED) == Some(1);
                if !p.button(r, self.focus() == Some(id), on) {
                    p.frame(r, line);
                }
                let unit = cw(r, self.min_size(id, &LETTERS));
                // On the desk the label sits in the middle of the taller button.
                let lh = if unit > 1 { 16 } else { 1 };
                let words = (r.2, chars(self.text(id)) * unit);
                p.label(r.0, r.1 + (r.3 - lh).max(0) / 2, self.text(id), ink, words);
            }
            Class::Check => {
                let on = self.get(id, A_VALUE) == Some(1);
                p.text(r.0, r.1, if on { "[x]" } else { "[ ]" }, ink);
                let x = r.0 + 4 * cw(r, self.min_size(id, &LETTERS));
                p.label(x, r.1, self.text(id), ink, (0, 0));
            }
            Class::Slider | Class::Process => {
                let (lo, hi) = (self.get(id, A_MIN).unwrap_or(0), self.get(id, A_MAX).unwrap_or(100));
                let v = self.get(id, A_VALUE).unwrap_or(0);
                // The bar fills the inside of the frame.
                let inner = (r.0 + 1, r.1, (r.2 - 2).max(0), r.3);
                let fill = if hi > lo { ((v - lo) * inner.2 as i64 / (hi - lo)) as i32 } else { 0 };
                p.frame(r, line);
                p.fill((inner.0, inner.1, fill, inner.3), Role::Accent);
                // K38: background work shows how far it is.
                if o.class == Class::Process && hi > lo {
                    let mut b = [0u8; 24];
                    let pc = number((v - lo) * 100 / (hi - lo), &mut b);
                    let unit = cw(r, self.min_size(id, &LETTERS));
                    let x = r.0 + (r.2 - (chars(pc) + 2) * unit) / 2;
                    p.text(x, r.1, pc, Role::Ink);
                    p.text(x + chars(pc) * unit, r.1, " %", Role::Ink);
                }
            }
            Class::Lamp => {
                // K35: always a shape too, never the colour alone.
                let (shape, role) = match self.get(id, A_STATE).unwrap_or(0) {
                    1 => ("(*)", Role::Accent),
                    2 => ("(~)", Role::Accent),
                    3 => ("(!)", Role::Accent),
                    _ => ("( )", Role::Muted),
                };
                let unit = cw(r, self.min_size(id, &LETTERS));
                let state = self.get(id, A_STATE).unwrap_or(0);
                if !p.lamp((r.0, r.1, 3 * unit, r.3), state) {
                    p.text(r.0, r.1, shape, role);
                }
                p.text(r.0 + 4 * unit, r.1, self.text(id), ink);
            }
            Class::List => {
                p.frame(r, line);
                let unit = cw(r, self.min_size(id, &LETTERS));
                let lh = if unit > 1 { 16 } else { 1 };
                let pick = self.get(id, A_VALUE).unwrap_or(0) as usize;
                let room = ((r.3 - 2) / lh).max(1) as usize;
                let top = self.top(id, r, lh);
                let (rows, k) = self.rows(id);
                let t = self.text(id);
                let (wide, cols) = self.widths(id);
                let edit = self.edit.filter(|e| e.id == id);
                for (line, n) in (top..k.min(top + room)).enumerate() {
                    // The titles stay on the first line.
                    let n = if cols > 1 && line == 0 { 0 } else { n };
                    let y = r.1 + 1 + line as i32 * lh;
                    let chosen = n == pick && !(cols > 1 && n == 0);
                    if chosen {
                        p.text(r.0 + unit, y, ">", Role::Accent);
                    }
                    let role = match () {
                        _ if chosen => Role::Accent,
                        _ if cols > 1 && n == 0 => Role::Muted,
                        _ => ink,
                    };
                    let row = &t[rows[n].0..rows[n].1];
                    let mut at = r.0 + 2 * unit;
                    let cells = if cols > 1 { cols } else { 1 };
                    for c in 0..cells {
                        let cell = if cols > 1 { row.split(';').nth(c).unwrap_or("") } else { row };
                        match edit {
                            Some(e) if e.row == n && e.cell.min(cells - 1) == c => {
                                let s = core::str::from_utf8(&e.buf[..e.n]).unwrap_or("");
                                p.text(at, y, s, Role::Ink);
                                p.text(at + chars(s) * unit, y, "_", Role::Accent);
                            }
                            _ => p.text(at, y, cell, role),
                        }
                        if cols > 1 && n == 0 && self.get(id, A_SORT_COLUMN).unwrap_or(0) == c as i64 {
                            let arrow = match self.get(id, A_SORT).unwrap_or(0) {
                                1 => "^",
                                2 => "v",
                                _ => "",
                            };
                            p.text(at + chars(cell) * unit, y, arrow, Role::Accent);
                        }
                        at += wide[c] * unit;
                    }
                }
                if cols == 1 {
                    match self.get(id, A_SORT).unwrap_or(0) {
                        1 => p.text(r.0 + r.2 - 2 * unit, r.1, "^", Role::Muted),
                        2 => p.text(r.0 + r.2 - 2 * unit, r.1, "v", Role::Muted),
                        _ => {}
                    }
                }
            }
            Class::Tabs => {
                let pick = self.get(id, A_VALUE).unwrap_or(0) as usize;
                let unit = cw(r, self.min_size(id, &LETTERS));
                let live = self.live(id);
                let edit = self.edit.filter(|e| e.id == id);
                let mut at = r.0;
                for (i, s) in self.text(id).split('|').enumerate() {
                    let mut buf = [0u8; EDIT_MAX];
                    let s = match edit {
                        Some(e) if e.row == i => {
                            buf = e.buf;
                            core::str::from_utf8(&buf[..e.n]).unwrap_or("")
                        }
                        _ => s,
                    };
                    let _ = &buf;
                    p.text(at + unit, r.1, s, if i == pick { Role::Accent } else { Role::Muted });
                    at += (chars(s) + 2) * unit;
                    if edit.is_some_and(|e| e.row == i) {
                        p.text(at - unit, r.1, "_", Role::Accent);
                    }
                    if live && i == pick {
                        p.text(at, r.1, "x", Role::Muted);
                        at += 2 * unit;
                    }
                }
                if live {
                    p.text(at + unit, r.1, "+", Role::Ink);
                }
            }
            Class::ColorPicker => {
                // K39: the colour itself and its hex code under it.
                let rgb = self.get(id, A_COLOUR).unwrap_or(0) as u32;
                let unit = cw(r, self.min_size(id, &LETTERS));
                let lh = if unit > 1 { 16 } else { 1 };
                p.frame(r, line);
                p.colour((r.0 + 1, r.1 + 1, (r.2 - 2).max(0), (r.3 - 2 - lh).max(1)), rgb);
                let mut b = [0u8; 7];
                p.text(r.0 + (r.2 - 7 * unit) / 2, r.1 + r.3 - 1 - lh, hex(rgb, &mut b), ink);
            }
        }
    }
}

/// `#rrggbb` for a colour.
pub fn hex(rgb: u32, out: &mut [u8; 7]) -> &str {
    const D: &[u8; 16] = b"0123456789ABCDEF";
    out[0] = b'#';
    for i in 0..6 {
        out[1 + i] = D[((rgb >> (20 - 4 * i)) & 15) as usize];
    }
    core::str::from_utf8(out).unwrap_or("#000000")
}

/// A colour from `#rrggbb` or `rrggbb`.
pub fn parse_hex(s: &str) -> Option<u32> {
    let h = s.trim().trim_start_matches('#');
    (h.len() == 6).then(|| u32::from_str_radix(h, 16).ok()).flatten()
}

/// K39's ready palette with a Serbian angle: the colours of a Pirot
/// kilim (madder red, indigo, black, wool white, ochre, green, rose,
/// walnut brown).
pub const KILIM: [(u32, &str, &str); 8] = [
    (0xA3201C, "crvena (broć)", "madder red"),
    (0x1F2F6B, "indigo", "indigo"),
    (0x1A1A1A, "crna", "black"),
    (0xEFE6D2, "bela vuna", "wool white"),
    (0xC8962E, "oker", "ochre"),
    (0x3E6B3A, "zelena", "green"),
    (0xC9677A, "ruža", "rose"),
    (0x5A3A22, "orah", "walnut brown"),
];

/// Hue (0 to 359), saturation and value (0 to 100) of a colour.
pub fn to_hsv(rgb: u32) -> (i32, i32, i32) {
    let (r, g, b) = (((rgb >> 16) & 255) as i32, ((rgb >> 8) & 255) as i32, (rgb & 255) as i32);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let v = max * 100 / 255;
    let s = if max == 0 { 0 } else { d * 100 / max };
    // Rounded to the nearest degree, so a walk by 15 degrees comes back.
    let near = |a: i32| (2 * 60 * a + d).div_euclid(2 * d);
    let h = if d == 0 {
        0
    } else if max == r {
        (near(g - b) + 360) % 360
    } else if max == g {
        near(b - r) + 120
    } else {
        near(r - g) + 240
    };
    (h, s, v)
}

/// A colour from hue, saturation and value.
pub fn from_hsv(h: i32, s: i32, v: i32) -> u32 {
    let h = h.rem_euclid(360);
    let (s, v) = (s.clamp(0, 100), v.clamp(0, 100));
    let c = v * s * 255 / 10000;
    let x = c * (60 - ((h % 120) - 60).abs()) / 60;
    let m = v * 255 / 100 - c;
    let (r, g, b) = match h / 60 {
        0 => (c, x, 0),
        1 => (x, c, 0),
        2 => (0, c, x),
        3 => (0, x, c),
        4 => (x, 0, c),
        _ => (c, 0, x),
    };
    (((r + m).clamp(0, 255) as u32) << 16) | (((g + m).clamp(0, 255) as u32) << 8) | (b + m).clamp(0, 255) as u32
}

/// Where a letter stands in Serbian order: Latin gajica (c, č, ć, d, dž,
/// đ ... s, š ... z, ž) and Cyrillic azbuka (ђ after д, ј after и, љ after
/// л, њ after н, ћ after т, џ after ч); case does not count.
fn rank(c: char) -> u32 {
    let lower = c.to_lowercase().next().unwrap_or(c);
    match lower {
        'č' => 'c' as u32 * 4 + 1,
        'ć' => 'c' as u32 * 4 + 2,
        'đ' => 'd' as u32 * 4 + 2,
        'š' => 's' as u32 * 4 + 1,
        'ž' => 'z' as u32 * 4 + 1,
        'ђ' => 'д' as u32 * 4 + 2,
        'ј' => 'и' as u32 * 4 + 2,
        'љ' => 'л' as u32 * 4 + 2,
        'њ' => 'н' as u32 * 4 + 2,
        'ћ' => 'т' as u32 * 4 + 2,
        'џ' => 'ч' as u32 * 4 + 2,
        c => c as u32 * 4,
    }
}

/// Two cells: numbers by their size, the rest in Serbian order.
fn cell_cmp(a: &str, b: &str) -> core::cmp::Ordering {
    match (a.trim().parse::<i64>(), b.trim().parse::<i64>()) {
        (Ok(x), Ok(y)) => x.cmp(&y),
        _ => serbian_cmp(a, b),
    }
}

/// Two texts in Serbian order (lj, nj and dž count as the letter they
/// are written with first, as dictionaries in gajica do).
pub fn serbian_cmp(a: &str, b: &str) -> core::cmp::Ordering {
    a.chars().map(rank).cmp(b.chars().map(rank))
}

/// The width of a letter in this rectangle (1 in Neo DOS, 8 on the desk):
/// the rectangle's width over the object's width in letters, at least 1.
fn cw(r: (i32, i32, i32, i32), letters: (i32, i32)) -> i32 {
    if letters.0 <= 0 {
        return 1;
    }
    if r.2 >= letters.0 * 8 {
        8
    } else {
        1
    }
}

/// A number as text, in `buf`.
pub fn number(v: i64, buf: &mut [u8; 24]) -> &str {
    let mut i = buf.len();
    let neg = v < 0;
    let mut u = v.unsigned_abs();
    loop {
        i -= 1;
        buf[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if neg {
        i -= 1;
        buf[i] = b'-';
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// The `extern "C"` layer (step 1328, first part): the calls a program
/// in any language makes on neo-ui.library, with plain numbers only. Today
/// it is linked into the program; after the Genode move the same calls
/// are the shared `.library` file's entry points, so programs written
/// against them do not change. One window per program here.
pub mod abi {
    use super::*;

    static mut WINDOW: Ui<128, 64> = Ui::new();

    fn window() -> &'static mut Ui<128, 64> {
        // Safe: a Neo program calls its library from one thread; the
        // shared library will keep one window per caller.
        unsafe { &mut *core::ptr::addr_of_mut!(WINDOW) }
    }

    /// The library's version as major * 100 + minor (0.1 is 1).
    #[no_mangle]
    pub extern "C" fn neoui_version() -> u32 {
        let p: [u32; 2] = {
            let mut it = VERSION.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
            [it.next().unwrap_or(0), it.next().unwrap_or(0)]
        };
        p[0] * 100 + p[1]
    }

    /// NEWOBJECT: `class` is the place in CLASSES (0 group, 1 text, ...);
    /// `parent` 65535 for none. The object's number, or -1.
    #[no_mangle]
    pub extern "C" fn neoui_new(class: u32, parent: u16) -> i32 {
        let Some(c) = CLASSES.get(class as usize) else { return -1 };
        window().new_object(c.0, parent).map_or(-1, |id| id as i32)
    }

    /// SETATTR: the value kept, or i64::MIN when there is no such object.
    #[no_mangle]
    pub extern "C" fn neoui_set(id: u16, tag: u32, value: i64) -> i64 {
        window().set(id, tag, value).unwrap_or(i64::MIN)
    }

    /// GETATTR: the value, or i64::MIN.
    #[no_mangle]
    pub extern "C" fn neoui_get(id: u16, tag: u32) -> i64 {
        window().get(id, tag).unwrap_or(i64::MIN)
    }

    /// NOTIFY: `when_any` 1 for every change, else only for `when`;
    /// `put` 0 the triggering value, 1 its opposite, 2 the fixed `value`.
    /// 0 when done, -1 when not.
    #[no_mangle]
    pub extern "C" fn neoui_notify(
        src: u16,
        tag: u32,
        when_any: u8,
        when: i64,
        dst: u16,
        dst_tag: u32,
        put: u8,
        value: i64,
    ) -> i32 {
        let put = match put {
            0 => Put::Triggered,
            1 => Put::Not,
            _ => Put::Fixed(value),
        };
        let when = (when_any == 0).then_some(when);
        window().notify(src, tag, when, dst, dst_tag, put).map_or(-1, |_| 0)
    }

    /// An object's text, `len` bytes of UTF-8 at `text`. 0 or -1.
    ///
    /// # Safety
    /// `text` must point to `len` readable bytes.
    #[no_mangle]
    pub unsafe extern "C" fn neoui_set_text(id: u16, text: *const u8, len: usize) -> i32 {
        if text.is_null() {
            return -1;
        }
        // Safe: the caller promises `len` readable bytes at `text`.
        let b = unsafe { core::slice::from_raw_parts(text, len) };
        let Ok(s) = core::str::from_utf8(b) else { return -1 };
        window().set_text(id, s).map_or(-1, |_| 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_edit_add_move_sort() {
        let mut u: Ui<4, 2> = Ui::new();
        let l = u.new_object(Class::List, NONE).unwrap();
        u.set_text(l, "Zemun|Čukarica|Banovo brdo|Ćirilica|Dorćol").unwrap();
        assert_eq!(u.get(l, A_ENTRIES), Some(5));
        u.set_row(l, 2, "Banjica").unwrap();
        u.add_row(l, 0, "Vračar").unwrap();
        assert_eq!(u.text(l), "Vračar|Zemun|Čukarica|Banjica|Ćirilica|Dorćol");
        u.set(l, A_VALUE, 1).unwrap();
        u.move_row(l, 1, 4).unwrap();
        assert_eq!(u.row(l, 4), "Zemun");
        assert_eq!(u.get(l, A_VALUE), Some(4));
        u.sort_rows(l, false).unwrap();
        assert_eq!(u.text(l), "Banjica|Čukarica|Ćirilica|Dorćol|Vračar|Zemun");
        assert_eq!(u.get(l, A_SORT), Some(1));
        u.remove_row(l, 0).unwrap();
        assert_eq!(u.get(l, A_ENTRIES), Some(5));
        let t = u.new_object(Class::List, NONE).unwrap();
        u.set_text(t, "Шабац|Ђаково|Јагодина|Ниш|Љиг|Džep|Чачак|Ћуприја").unwrap();
        u.sort_rows(t, false).unwrap();
        assert_eq!(u.text(t), "Džep|Ђаково|Јагодина|Љиг|Ниш|Ћуприја|Чачак|Шабац");
        assert!(u.set_row(t, 0, "a|b").is_err());
    }

    #[test]
    fn colours_lamps_links_process() {
        assert_eq!(parse_hex("#a3201c"), Some(0xA3201C));
        let mut b = [0u8; 7];
        assert_eq!(hex(0x1F2F6B, &mut b), "#1F2F6B");
        assert_eq!(from_hsv(0, 100, 100), 0xFF0000);
        assert_eq!(from_hsv(120, 100, 100), 0x00FF00);
        assert_eq!(to_hsv(0x0000FF), (240, 100, 100));
        let mut u: Ui<8, 4> = Ui::new();
        let c = u.new_object(Class::ColorPicker, NONE).unwrap();
        u.set(c, A_COLOUR, 0xFF0000).unwrap();
        u.set_focus(c);
        u.key(Key::Right);
        assert_eq!(to_hsv(u.get(c, A_COLOUR).unwrap() as u32).0, 15);
        let k = u.new_object(Class::Link, NONE).unwrap();
        u.set_text(k, "Neo na webu|https://example.org/neo").unwrap();
        assert_eq!(u.link_address(k), "https://example.org/neo");
        assert_eq!(u.min_size(k, &LETTERS).0, 11);
        u.set_focus(k);
        assert_eq!(u.key(Key::Press), Some(k));
        assert_eq!(u.get(k, A_PRESSED), Some(1));
        let p = u.new_object(Class::Process, NONE).unwrap();
        u.set(p, A_VALUE, 40).unwrap();
        u.layout(p, (0, 0, 16, 1), &LETTERS);
        let mut g = Grid([[' '; 40]; 6]);
        u.paint(p, &mut g);
        assert!(g.line(0).contains("40 %"));
        let lamp = u.new_object(Class::Lamp, NONE).unwrap();
        u.set_text(lamp, "Mreža").unwrap();
        u.set(lamp, A_STATE, 3).unwrap();
        u.layout(lamp, (0, 1, 10, 1), &LETTERS);
        u.paint(lamp, &mut g);
        assert_eq!(g.line(1).trim_end(), "(!) Mreža");
        u.layout(c, (0, 2, 12, 4), &LETTERS);
        u.paint(c, &mut g);
        assert!(g.line(4).contains("#FF3F00"));
    }

    #[test]
    fn tab_and_keys() {
        let mut u: Ui<8, 4> = Ui::new();
        let g = u.new_object(Class::Group, NONE).unwrap();
        let t = u.new_object(Class::Text, g).unwrap();
        let s = u.new_object(Class::Slider, g).unwrap();
        let b = u.new_object(Class::Button, g).unwrap();
        let c = u.new_object(Class::Check, g).unwrap();
        u.set(c, A_DISABLED, 1).unwrap();
        assert_eq!(u.key(Key::Left), None);
        // Text and the disabled check are passed over; Tab wraps.
        assert_eq!(u.key(Key::Tab), Some(s));
        assert_eq!(u.key(Key::Tab), Some(b));
        assert_eq!(u.key(Key::Tab), Some(s));
        assert_eq!(u.key(Key::BackTab), Some(b));
        assert_eq!(u.key(Key::BackTab), Some(s));
        u.key(Key::Right);
        u.key(Key::Up);
        assert_eq!(u.get(s, A_VALUE), Some(11));
        u.key(Key::Tab);
        u.notify(b, A_PRESSED, Some(1), s, A_VALUE, Put::Fixed(50)).unwrap();
        assert_eq!(u.key(Key::Press), Some(b));
        assert_eq!(u.get(s, A_VALUE), Some(50));
        assert!(!u.set_focus(t));
        assert_eq!(u.focus(), Some(b));
    }

    #[test]
    fn one_call_for_scripts() {
        let mut u: Ui<8, 4> = Ui::new();
        let g = u.call(CALL_NEW, [-1, 0, 0, 0], "group");
        let s = u.call(CALL_NEW, [g, 0, 0, 0], "propgclass");
        let t = u.call(CALL_NEW, [g, 0, 0, 0], "text");
        assert_eq!(u.call(CALL_NEW, [g, 0, 0, 0], "nothing"), CALL_NONE);
        assert_eq!(u.call(CALL_NOTIFY, [s, i64::MIN, t, i64::MIN], "value value"), 0);
        assert_eq!(u.call(CALL_SET, [s, 140, 0, 0], "value"), 100);
        assert_eq!(u.call(CALL_GET, [t, 0, 0, 0], "MUIA_Numeric_Value"), 100);
        assert_eq!(u.call(CALL_TEXT, [t, 0, 0, 0], "Сат"), 0);
        assert_eq!(u.call(CALL_GET, [77, 0, 0, 0], "value"), CALL_NONE);
    }

    #[test]
    fn the_c_layer_does_the_same() {
        use abi::*;
        assert_eq!(neoui_version(), 1);
        let g = neoui_new(0, NONE);
        let s = neoui_new(3, g as u16);
        let t = neoui_new(1, g as u16);
        assert!(g >= 0 && s > g && t > s);
        assert_eq!(neoui_notify(s as u16, A_VALUE, 1, 0, t as u16, A_VALUE, 0, 0), 0);
        assert_eq!(neoui_set(s as u16, A_VALUE, 250), 100);
        assert_eq!(neoui_get(t as u16, A_VALUE), 100);
        let name = "Час";
        assert_eq!(unsafe { neoui_set_text(t as u16, name.as_ptr(), name.len()) }, 0);
        assert_eq!(neoui_new(99, NONE), -1);
    }

    #[test]
    fn classes_by_name_and_alias() {
        assert_eq!(class_by_name("slider"), Some(Class::Slider));
        assert_eq!(class_by_name("PROPGCLASS"), Some(Class::Slider));
        assert_eq!(class_by_name("lamp"), Some(Class::Lamp));
        assert_eq!(class_by_name("nothing"), None);
        assert_eq!(attr_by_name("MUIA_Numeric_Value"), Some(A_VALUE));
        assert_eq!(attr_by_name("color"), Some(A_COLOUR));
    }

    #[test]
    fn slider_keeps_its_range() {
        let mut ui: Ui<8, 4> = Ui::new();
        let s = ui.new_object(Class::Slider, NONE).unwrap();
        ui.set(s, A_MIN, 5).unwrap();
        ui.set(s, A_MAX, 23).unwrap();
        assert_eq!(ui.set(s, A_VALUE, 99).unwrap(), 23);
        assert_eq!(ui.set(s, A_VALUE, -3).unwrap(), 5);
    }

    #[test]
    fn notification_in_one_line() {
        // The bus timetable: the hour slider sets the departures' hour.
        let mut ui: Ui<8, 4> = Ui::new();
        let g = ui.new_object(Class::Group, NONE).unwrap();
        let hour = ui.new_object(Class::Slider, g).unwrap();
        let shown = ui.new_object(Class::Text, g).unwrap();
        ui.notify(hour, A_VALUE, None, shown, A_VALUE, Put::Triggered).unwrap();
        ui.set(hour, A_VALUE, 14).unwrap();
        assert_eq!(ui.get(shown, A_VALUE), Some(14));
    }

    #[test]
    fn two_way_notes_do_not_loop() {
        let mut ui: Ui<8, 4> = Ui::new();
        let a = ui.new_object(Class::Slider, NONE).unwrap();
        let b = ui.new_object(Class::Slider, NONE).unwrap();
        ui.notify(a, A_VALUE, None, b, A_VALUE, Put::Triggered).unwrap();
        ui.notify(b, A_VALUE, None, a, A_VALUE, Put::Triggered).unwrap();
        ui.set(a, A_VALUE, 40).unwrap();
        assert_eq!((ui.get(a, A_VALUE), ui.get(b, A_VALUE)), (Some(40), Some(40)));
    }

    #[test]
    fn button_with_a_fixed_value_and_a_check_turned_over() {
        let mut ui: Ui<8, 4> = Ui::new();
        let reset = ui.new_object(Class::Button, NONE).unwrap();
        let s = ui.new_object(Class::Slider, NONE).unwrap();
        let c = ui.new_object(Class::Check, NONE).unwrap();
        let l = ui.new_object(Class::Lamp, NONE).unwrap();
        ui.set(s, A_VALUE, 70).unwrap();
        ui.notify(reset, A_PRESSED, Some(1), s, A_VALUE, Put::Fixed(0)).unwrap();
        ui.notify(c, A_VALUE, None, l, A_DISABLED, Put::Not).unwrap();
        ui.set(reset, A_PRESSED, 1).unwrap();
        assert_eq!(ui.get(s, A_VALUE), Some(0));
        ui.set(c, A_VALUE, 1).unwrap();
        assert_eq!(ui.get(l, A_DISABLED), Some(0));
    }

    #[test]
    fn longer_cyrillic_label_makes_the_window_grow() {
        let mut ui: Ui<8, 4> = Ui::new();
        let g = ui.new_object(Class::Group, NONE).unwrap();
        let t = ui.new_object(Class::Text, g).unwrap();
        ui.set_text(t, "Polasci").unwrap();
        let lat = ui.min_size(g, &PIXELS).0;
        ui.set_text(t, "Полазак аутобуса").unwrap();
        let cyr = ui.min_size(g, &PIXELS).0;
        assert!(cyr > lat, "{cyr} > {lat}");
        // Letters, not bytes: Cyrillic is two bytes a letter in UTF-8.
        assert_eq!(cyr, 16 * 8 + 2 * PIXELS.pad);
    }

    #[test]
    fn group_shares_extra_room_by_weight() {
        let mut ui: Ui<8, 4> = Ui::new();
        let g = ui.new_object(Class::Group, NONE).unwrap();
        ui.set(g, A_HORIZ, 1).unwrap();
        let label = ui.new_object(Class::Text, g).unwrap();
        ui.set_text(label, "Sat").unwrap();
        let s = ui.new_object(Class::Slider, g).unwrap();
        ui.layout(g, (0, 0, 400, 24), &PIXELS);
        let (lr, sr) = (ui.rect(label), ui.rect(s));
        assert_eq!(lr.2, 24, "the text keeps its size");
        assert_eq!(sr.0, lr.0 + lr.2 + PIXELS.spacing);
        assert_eq!(sr.0 + sr.2, 400 - PIXELS.pad, "the slider takes the rest");
    }

    #[test]
    fn a_click_moves_the_slider_and_notifies() {
        let mut ui: Ui<8, 4> = Ui::new();
        let g = ui.new_object(Class::Group, NONE).unwrap();
        let s = ui.new_object(Class::Slider, g).unwrap();
        let t = ui.new_object(Class::Text, g).unwrap();
        ui.set(s, A_MAX, 23).unwrap();
        ui.notify(s, A_VALUE, None, t, A_VALUE, Put::Triggered).unwrap();
        ui.layout(g, (0, 0, 236, 60), &PIXELS);
        let r = ui.rect(s);
        assert_eq!(ui.click(r.0 + r.2 - 1, r.1 + 2), Some(s));
        assert_eq!(ui.get(t, A_VALUE), Some(23));
        assert_eq!(ui.hit(1, 1), Some(g));
    }

    #[test]
    fn only_groups_hold_objects_and_the_pool_has_an_end() {
        let mut ui: Ui<2, 1> = Ui::new();
        let t = ui.new_object(Class::Text, NONE).unwrap();
        assert_eq!(ui.new_object(Class::Text, t), Err(Error::NotAGroup));
        ui.new_object(Class::Text, NONE).unwrap();
        assert_eq!(ui.new_object(Class::Text, NONE), Err(Error::Full));
    }

    struct Letters {
        grid: [[u8; 40]; 8],
    }

    /// Letters as chars, for Cyrillic and marks.
    struct Grid([[char; 40]; 6]);

    impl Grid {
        fn line(&self, y: usize) -> String {
            self.0[y].iter().collect()
        }
    }

    impl Paint for Grid {
        fn fill(&mut self, r: (i32, i32, i32, i32), _: Role) {
            for y in r.1..r.1 + r.3.max(1) {
                for x in r.0..r.0 + r.2 {
                    if (0..40).contains(&x) && (0..6).contains(&y) {
                        self.0[y as usize][x as usize] = '=';
                    }
                }
            }
        }
        fn frame(&mut self, _: (i32, i32, i32, i32), _: Role) {}
        fn text(&mut self, x: i32, y: i32, s: &str, _: Role) {
            for (i, c) in s.chars().enumerate() {
                let x = x + i as i32;
                if (0..40).contains(&x) && (0..6).contains(&y) {
                    self.0[y as usize][x as usize] = c;
                }
            }
        }
    }

    impl Paint for Letters {
        fn fill(&mut self, r: (i32, i32, i32, i32), _: Role) {
            for x in r.0..r.0 + r.2 {
                if (0..40).contains(&x) && (0..8).contains(&r.1) {
                    self.grid[r.1 as usize][x as usize] = b'=';
                }
            }
        }
        fn frame(&mut self, _: (i32, i32, i32, i32), _: Role) {}
        fn text(&mut self, x: i32, y: i32, s: &str, _: Role) {
            for (i, b) in s.bytes().enumerate() {
                let x = x + i as i32;
                if (0..40).contains(&x) && (0..8).contains(&y) {
                    self.grid[y as usize][x as usize] = b;
                }
            }
        }
    }

    #[test]
    fn painted_with_letters() {
        let mut ui: Ui<8, 4> = Ui::new();
        let g = ui.new_object(Class::Group, NONE).unwrap();
        ui.set(g, A_HORIZ, 1).unwrap();
        let t = ui.new_object(Class::Text, g).unwrap();
        ui.set_text(t, "Sat").unwrap();
        let s = ui.new_object(Class::Slider, g).unwrap();
        ui.set(s, A_VALUE, 50).unwrap();
        ui.layout(g, (0, 0, 30, 3), &LETTERS);
        let mut p = Letters { grid: [[b' '; 40]; 8] };
        ui.paint(g, &mut p);
        let row = core::str::from_utf8(&p.grid[1]).unwrap();
        assert!(row.starts_with(" Sat =========== "), "{row}");
    }

    #[test]
    fn columns_sort_by_a_title_and_move_by_a_drag() {
        let mut u: Ui<4, 4> = Ui::new();
        let l = u.new_object(Class::List, NONE).unwrap();
        u.set_text(l, "Ime;Str|Žaba;9|Čaj;100|Ada;20").unwrap();
        u.set(l, A_COLUMNS, 2).unwrap();
        let (w, h) = u.min_size(l, &LETTERS);
        u.layout(l, (0, 0, w, h), &LETTERS);
        // The titles are the first line; Ime begins at 2, Str at 2 + 6.
        assert_eq!(u.part(l, 3, 1), Some(Part::Title(0)));
        assert_eq!(u.part(l, 9, 1), Some(Part::Title(1)));
        assert_eq!(u.part(l, 3, 2), Some(Part::Row(1)));
        u.click(3, 1);
        assert_eq!(u.release(3, 1), Some(l));
        assert_eq!(u.text(l), "Ime;Str|Ada;20|Čaj;100|Žaba;9");
        // Numbers by size, and the second time turned over.
        u.click(9, 1);
        u.release(9, 1);
        assert_eq!(u.text(l), "Ime;Str|Žaba;9|Ada;20|Čaj;100");
        u.click(9, 1);
        u.release(9, 1);
        assert_eq!(u.text(l), "Ime;Str|Čaj;100|Ada;20|Žaba;9");
        // A title dragged onto the other: the columns change places, and
        // the arrow goes along.
        u.click(3, 1);
        u.release(9, 1);
        assert_eq!(u.text(l), "Str;Ime|100;Čaj|20;Ada|9;Žaba");
        assert_eq!(u.get(l, A_SORT_COLUMN), Some(0));
        // The list may not be changed: no edit, rows do not move.
        u.click(3, 2);
        assert!(u.release(3, 3).is_none() && !u.edit(l, 0));
    }

    #[test]
    fn columns_of_three_move_both_ways() {
        let mut u: Ui<2, 2> = Ui::new();
        let l = u.new_object(Class::List, NONE).unwrap();
        u.set_text(l, "a;b;c|1;2;3").unwrap();
        u.set(l, A_COLUMNS, 3).unwrap();
        u.move_column(l, 0, 2).unwrap();
        assert_eq!(u.text(l), "b;c;a|2;3;1");
        u.move_column(l, 2, 0).unwrap();
        assert_eq!(u.text(l), "a;b;c|1;2;3");
        assert!(u.move_column(l, 0, 3).is_err());
    }

    #[test]
    fn a_row_is_edited_in_place() {
        let mut u: Ui<4, 4> = Ui::new();
        let l = u.new_object(Class::List, NONE).unwrap();
        u.set_text(l, "mleko|hleb").unwrap();
        assert!(!u.edit(l, 0));
        u.set(l, A_EDIT, 1).unwrap();
        u.layout(l, (0, 0, 14, 5), &LETTERS);
        u.click(4, 2);
        assert_eq!((u.get(l, A_VALUE), u.editing()), (Some(1), None));
        // The second click on the chosen row edits it.
        u.click(4, 2);
        assert_eq!(u.editing(), Some(l));
        u.edit_key(8);
        for b in "č|;".bytes() {
            u.edit_key(b);
        }
        assert!(u.edit_key(b'\r'));
        assert_eq!(u.text(l), "mleko|hleč");
        // Backspace takes a whole letter; Esc keeps the old text.
        u.edit(l, 0);
        u.edit_key(8);
        u.edit_key(0x1B);
        assert_eq!((u.text(l), u.editing()), ("mleko|hleč", None));
        // Dragged onto the first row.
        u.click(4, 2);
        u.edit_key(0x1B);
        assert_eq!(u.release(4, 1), Some(l));
        assert_eq!((u.text(l), u.get(l, A_VALUE)), ("hleč|mleko", Some(0)));
    }

    #[test]
    fn tabs_open_and_close() {
        let mut u: Ui<4, 4> = Ui::new();
        let g = u.new_object(Class::Tabs, NONE).unwrap();
        u.set_text(g, "Ada|Beo").unwrap();
        u.set(g, A_EDIT, 1).unwrap();
        let (w, h) = u.min_size(g, &LETTERS);
        u.layout(g, (0, 0, w, h), &LETTERS);
        // " Ada x  Beo  +": the mark at 5, Beo at 8, + at 13.
        assert_eq!(u.part(g, 5, 0), Some(Part::Close(0)));
        assert_eq!(u.part(g, 8, 0), Some(Part::Row(1)));
        assert_eq!(u.part(g, 13, 0), Some(Part::Add));
        u.click(13, 0);
        for b in b"Novi" {
            u.edit_key(*b);
        }
        assert!(u.edit_key(b'\r'));
        assert_eq!((u.text(g), u.get(g, A_VALUE)), ("Ada|Novi|Beo", Some(1)));
        assert!(u.close_row(g, 1));
        assert!(u.close_row(g, 1));
        assert_eq!((u.text(g), u.get(g, A_VALUE)), ("Ada", Some(0)));
        // The last one stays.
        assert!(!u.close_row(g, 0));
    }
}
