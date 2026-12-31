//! The on-screen keyboard (step 1508, `OSK ON`): for people who use only
//! the mouse, a switch or a head pointer. It stands over every window,
//! above the Bar or at the top, never takes the keyboard's place from the
//! program, and types into it as the real keyboard does, in the layout of
//! the Bar's button (US, Serbian Latin, Serbian Cyrillic).
//!
//! Shift, Ctrl, Alt and Win are tapped once and hold for the next key. A
//! key held down repeats. With *dwell* a key types when the pointer rests
//! on it, with no click at all. Over the keys are up to three words that
//! begin as the one being typed (`neo_keys::board`).
//!
//! While a menu is open it steps aside, so the menu can be clicked.
//!
//! Inspired by: GOK (GNOME, 2003; dwell and word completion), On-Screen
//! Keyboard (Windows 2000), Dasher's idea that writing needs no keyboard
//! (David MacKay, 2002).

use crate::{desk_h, desk_top, desk_w, lang, pal, soft_box, Rect, Screen, FOCUS, LAYOUT};
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use neo_keys::board::{self, Word};
use neo_keys::{Keys, Layout};

/// What `OSK` said: 1 on, 2 at the top, and from bit 8 the dwell in ms.
static SET: AtomicU64 = AtomicU64::new(0);
/// Whether the last picture had it.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// What the pointer is on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum On {
    Key(u16),
    Word(usize),
    Place,
    Close,
    /// The board between the keys.
    Board,
}

struct Osk {
    keys: Keys,
    /// The word being typed.
    typed: Word,
    words: [Word; 3],
    count: usize,
    /// What is under the pointer, since which tick, and how many times it
    /// was typed by resting there.
    over: Option<On>,
    since: u32,
    rested: u32,
    /// The key held down and the tick of its next repeat.
    down: Option<(u16, u32)>,
}
static mut OSK: Option<Osk> = None;

fn osk() -> &'static mut Osk {
    // Only the display service's one thread uses it.
    let o = unsafe { &mut *core::ptr::addr_of_mut!(OSK) };
    o.get_or_insert_with(|| Osk {
        keys: Keys::default(),
        typed: Word::default(),
        words: [Word::default(); 3],
        count: 0,
        over: None,
        since: 0,
        rested: 0,
        down: None,
    })
}

/// `OSK` from Neo DOS (`ACCESS_MORE` 9).
pub fn set(v: u64) {
    SET.store(v, Ordering::Relaxed);
}
/// For Prefs: 1 on, 2 at the top, 4 dwell.
pub fn now() -> u64 {
    let v = SET.load(Ordering::Relaxed);
    v & 3 | ((v >> 8 != 0) as u64) << 2
}
fn dwell() -> u32 {
    (SET.load(Ordering::Relaxed) >> 8) as u32 / 10
}

pub fn visible() -> bool {
    SET.load(Ordering::Relaxed) & 1 != 0 && !crate::menu_is_open()
}

const HEAD: i32 = 30;
fn unit() -> i32 {
    // In quarters of a pixel, so the board fills its width evenly.
    ((desk_w() - 24) * 4 / board::UNITS).min(48)
}
fn row_h() -> i32 {
    (unit() * 3 / 4).clamp(28, 40)
}
pub fn at() -> Rect {
    let (w, h) = (board::UNITS * unit() / 4 + 12, HEAD + board::ROWS as i32 * row_h() + 8);
    let y = if SET.load(Ordering::Relaxed) & 2 != 0 { desk_top() + 4 } else { desk_h() - 44 - h };
    ((desk_w() - w) / 2, y, w, h)
}
fn key_rect(row: usize, x: i32, w: i32) -> Rect {
    let (bx, by, _, _) = at();
    let (u, h) = (unit(), row_h());
    let (l, r) = (x * u / 4, (x + w) * u / 4);
    (bx + 6 + l + 1, by + HEAD + row as i32 * h + 1, r - l - 2, h - 2)
}
fn word_rect(i: usize) -> Rect {
    let (x, y, w, _) = at();
    let each = (w - 12 - 76) / 3;
    (x + 6 + i as i32 * each + 1, y + 4, each - 4, HEAD - 6)
}
fn tool_rect(close: bool) -> Rect {
    let (x, y, w, _) = at();
    (x + w - if close { 36 } else { 72 }, y + 4, 30, HEAD - 6)
}

fn hit(p: (i32, i32)) -> Option<On> {
    let inside = |(x, y, w, h): Rect| (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1);
    if !visible() || !inside(at()) {
        return None;
    }
    if inside(tool_rect(true)) {
        return Some(On::Close);
    }
    if inside(tool_rect(false)) {
        return Some(On::Place);
    }
    if let Some(i) = (0..osk().count).find(|&i| inside(word_rect(i))) {
        return Some(On::Word(i));
    }
    let key = board::keys().find(|&(_, r, x, w)| inside(key_rect(r, x, w)));
    Some(key.map_or(On::Board, |k| On::Key(k.0)))
}

fn send(bytes: &[u8], modifiers: u64) {
    for &b in bytes {
        let _ = neo_rt::type_key(FOCUS, b, modifiers);
    }
}

fn layout() -> Layout {
    Layout::from_number(LAYOUT.load(Ordering::Relaxed))
}

impl Osk {
    fn press(&mut self, on: On) {
        match on {
            On::Key(board::LAYOUT_KEY) => {
                let _ = neo_rt::keyboard_layout(FOCUS, neo_rt::LAYOUT_SWITCH);
                self.typed.clear();
            }
            On::Key(code) => self.key(code),
            On::Word(i) => {
                let word = self.words[i];
                let (back, rest) = board::finish(self.typed.as_str(), word.as_str());
                (0..back).for_each(|_| send(&[8], 0));
                send(rest.as_bytes(), 0);
                send(b" ", 0);
                self.typed.clear();
            }
            On::Place => {
                SET.fetch_xor(2, Ordering::Relaxed);
            }
            On::Close => {
                SET.fetch_and(!1, Ordering::Relaxed);
            }
            On::Board => {}
        }
        // Nothing of a PIN is shown on the lock screen.
        if crate::LOCK_ON.load(Ordering::Relaxed) {
            self.typed.clear();
        }
        self.count = board::suggest(self.typed.as_str(), layout(), &mut self.words);
    }

    /// One key, down and up, as the keyboard's driver does it.
    fn key(&mut self, code: u16) {
        self.keys.layout = layout();
        self.keys.sticky = true;
        let mut out = [0u8; 4];
        for down in [true, false] {
            let n = self.keys.key_bytes(code, down, &mut out);
            let held = self.keys.modifiers();
            send(&out[..n], held);
            if n == 0 {
                continue;
            }
            match core::str::from_utf8(&out[..n]).ok().and_then(|t| t.chars().next()) {
                Some('\x08') => self.typed.pop(),
                Some(c) if c.is_alphabetic() && held & (neo_keys::CTRL | neo_keys::ALT | neo_keys::NEO) == 0 => {
                    self.typed.push(c)
                }
                _ => self.typed.clear(),
            }
        }
        // Alt+Shift on the board switches the layout for everyone.
        if self.keys.layout != layout() {
            let _ = neo_rt::keyboard_layout(FOCUS, neo_rt::LAYOUT_SWITCH);
        }
    }
}

/// A pointer report. Some when the board takes it: true when it must be
/// drawn again.
pub fn pointer(p: (i32, i32), pressed: bool, held: bool) -> Option<bool> {
    let on = hit(p);
    let o = osk();
    let was = o.over;
    if on != was {
        (o.over, o.since, o.rested) = (on, crate::ticks(), 0);
    }
    if !held {
        o.down = None;
    }
    let Some(on) = on else {
        // A click elsewhere may move the cursor: another word begins.
        if pressed && visible() {
            o.typed.clear();
            o.count = 0;
        }
        // Drawn once more, without the mark under the pointer.
        return was.map(|_| true).filter(|_| !pressed);
    };
    if pressed {
        crate::sound::click(0);
        o.press(on);
        o.rested = u32::MAX;
        if let On::Key(code) = on {
            o.down = Some((code, crate::ticks() + 45));
        }
        return Some(true);
    }
    Some(Some(on) != was)
}

/// Each turn of the desk's loop: the repeat and the dwell. True when the
/// board must be drawn again.
pub fn tick() -> bool {
    let shown = visible();
    let mut dirty = SHOWN.swap(shown, Ordering::Relaxed) != shown;
    if !shown {
        // Nothing rests on a board that is away.
        (osk().over, osk().down) = (None, None);
        return dirty;
    }
    let (o, now) = (osk(), crate::ticks());
    if let Some((code, next)) = o.down {
        let repeats = !matches!(code, 1 | 28 | 29 | 42 | 56 | 58 | 125 | board::LAYOUT_KEY);
        if repeats && now.wrapping_sub(next) < u32::MAX / 2 {
            o.press(On::Key(code));
            o.down = Some((code, now + 4));
            dirty = true;
        }
    }
    // Resting on a key types it; staying twice as long types it again.
    let need = dwell();
    if let (Some(on), true) = (o.over, need != 0 && o.rested != u32::MAX) {
        let times = if o.rested == 0 { 1 } else { 1 + 2 * o.rested };
        if on != On::Board && now.wrapping_sub(o.since) >= need * times {
            crate::sound::click(0);
            o.rested += 1;
            o.press(on);
            dirty = true;
        }
        // The line under the key grows.
        dirty |= now % 5 == 0 && on != On::Board && o.rested == 0;
    }
    dirty
}

/// What the reader line says of the board.
pub fn describe(p: (i32, i32)) -> Option<lang::Txt> {
    let mut t = lang::pick("Taster", "Key");
    t.push(": ");
    match hit(p)? {
        On::Key(code) => {
            let o = osk();
            match board::cap(code, layout(), o.keys.held_for_next().0 & neo_keys::SHIFT != 0, false) {
                Some(c) => t.push(c.encode_utf8(&mut [0; 4])),
                None => t.push(name(code)),
            }
        }
        On::Word(i) => t.push(osk().words[i].as_str()),
        On::Place => t.push(lang::pick("Gore ili dole", "Top or bottom").as_str()),
        On::Close => t.push(lang::pick("Zatvori", "Close").as_str()),
        On::Board => return Some(lang::pick("Tastatura na ekranu", "On-screen keyboard")),
    }
    Some(t)
}

fn name(code: u16) -> &'static str {
    match code {
        1 => "Esc",
        14 => "Backspace",
        15 => "Tab",
        28 => "Enter",
        29 => "Ctrl",
        42 => "Shift",
        56 => "Alt",
        57 => "Space",
        58 => "Caps",
        103 => "Up",
        105 => "Left",
        106 => "Right",
        108 => "Down",
        111 => "Del",
        125 => "Win",
        board::LAYOUT_KEY => ["US", "SR", "СР"][(LAYOUT.load(Ordering::Relaxed) % 3) as usize],
        _ => "",
    }
}

/// A small triangle: 0 up, 1 down, 2 left, 3 right.
fn arrow(s: &Screen, (x, y, w, h): Rect, way: i32, c: u32) {
    let (cx, cy) = (x + w / 2, y + h / 2);
    for k in 0..6 {
        match way {
            0 => s.rect(cx - k, cy - 3 + k, 2 * k + 1, 1, c),
            1 => s.rect(cx - k, cy + 3 - k, 2 * k + 1, 1, c),
            2 => s.rect(cx - 3 + k, cy - k, 1, 2 * k + 1, c),
            _ => s.rect(cx + 3 - k, cy - k, 1, 2 * k + 1, c),
        }
    }
}

pub fn draw(s: &Screen) {
    if !visible() {
        return;
    }
    let o = osk();
    let (x, y, w, h) = at();
    let p = pal();
    s.rect(x, y, w, h, p.window);
    s.frame(x, y, w, h, p.accent);
    let ((latched, caps), lay) = (o.keys.held_for_next(), layout());
    // One key or button: its box, then the line of a dwell under way.
    let need = dwell();
    let face = |r: Rect, on: On, lit: bool| {
        let over = o.over == Some(on);
        let fill = if lit { p.accent } else { p.page };
        soft_box(s, r, fill, if over { p.accent } else { p.line }, 5);
        if over {
            s.frame(r.0 + 1, r.1 + 1, r.2 - 2, r.3 - 2, p.accent);
            if need != 0 && o.rested == 0 {
                let part = crate::ticks().wrapping_sub(o.since).min(need) as i32;
                s.rect(r.0 + 3, r.1 + r.3 - 5, (r.2 - 6) * part / need as i32, 3, p.amber);
            }
        }
        if lit {
            p.page
        } else {
            p.ink
        }
    };
    for (code, row, ux, uw) in board::keys() {
        let r = key_rect(row, ux, uw);
        let bit = match code {
            42 => neo_keys::SHIFT,
            29 => neo_keys::CTRL,
            56 => neo_keys::ALT,
            125 => neo_keys::NEO,
            _ => 0,
        };
        let pressed = o.down.is_some_and(|d| d.0 == code);
        let ink = face(r, On::Key(code), latched & bit != 0 || code == 58 && caps || pressed);
        match (code, board::cap(code, lay, latched & neo_keys::SHIFT != 0, caps)) {
            (_, Some(c)) => {
                let pen = neo_gfx::Pen { size: 24, bold: false, italic: false };
                s.glyph(r.0 + r.2 / 2 - 6, r.1 + (r.3 - 24) / 2, c, pen, ink);
            }
            (103, _) => arrow(s, r, 0, ink),
            (108, _) => arrow(s, r, 1, ink),
            (105, _) => arrow(s, r, 2, ink),
            (106, _) => arrow(s, r, 3, ink),
            (57, _) => s.rect(r.0 + r.2 / 4, r.1 + r.3 - 10, r.2 / 2, 2, ink),
            (_, None) => {
                let full = name(code);
                let word = if full.len() as i32 * 8 > r.2 - 4 { "Back" } else { full };
                s.text(r.0 + (r.2 - 8 * word.chars().count() as i32) / 2, r.1 + (r.3 - 16) / 2, word, 1, ink);
            }
        }
    }
    for i in 0..o.count {
        let r = word_rect(i);
        let ink = face(r, On::Word(i), false);
        let word = o.words[i].as_str();
        s.text(r.0 + (r.2 - 8 * word.chars().count() as i32) / 2, r.1 + 4, word, 1, ink);
    }
    if o.count == 0 {
        let hint = lang::pick("Ovde stižu reči dok pišeš.", "Words come here as you type.");
        s.text(x + 12, y + 8, hint.as_str(), 1, p.muted);
    }
    let r = tool_rect(false);
    arrow(s, r, (SET.load(Ordering::Relaxed) >> 1 & 1) as i32, face(r, On::Place, false));
    let r = tool_rect(true);
    let ink = face(r, On::Close, false);
    let (cx, cy) = (r.0 + r.2 / 2, r.1 + r.3 / 2);
    s.line(cx - 5, cy - 5, cx + 5, cy + 5, 2, ink);
    s.line(cx + 5, cy - 5, cx - 5, cy + 5, 2, ink);
}
