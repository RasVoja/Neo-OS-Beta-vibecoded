//! Step 1412: the right-click menu inside Neo DOS's own windows (Quill,
//! NeoFilm, Gramophone, the Room), one piece every window shares. The
//! menu is drawn by `neo_gfx::ctxmenu`; this keeps its state, takes the
//! arrows, Enter, Esc and clicks while it is open, and feeds the keys of
//! the picked entry back to the window as if they were typed, so every
//! entry does exactly what its key does.

use neo_gfx::ctxmenu::{self, Colors, Entry};
use neo_gfx::{Event, Window};

pub struct Ctx {
    /// Where the open menu is; None when closed.
    pub at: Option<(i32, i32)>,
    hover: Option<usize>,
    typed: [u8; 8],
    typed_n: usize,
    /// The menu's own Esc state, apart from the window's.
    esc: u8,
}

impl Ctx {
    pub const fn new() -> Self {
        Ctx { at: None, hover: None, typed: [0; 8], typed_n: 0, esc: 0 }
    }

    /// The next event: the picked entry's keys first, then the window's.
    pub fn next(&mut self, win: &Window) -> Option<Event> {
        if self.typed_n > 0 {
            let b = self.typed[0];
            self.typed.copy_within(1..self.typed_n, 0);
            self.typed_n -= 1;
            return Some(Event::Key(b));
        }
        win.poll().ok().flatten()
    }

    /// Types `keys` into the window, as a picked entry does: the window's
    /// button strips use it (Quill, round 56).
    pub fn feed(&mut self, keys: &[u8]) {
        let n = keys.len().min(self.typed.len());
        self.typed[..n].copy_from_slice(&keys[..n]);
        self.typed_n = n;
    }

    /// Opens the menu for a right click at `p` in a window `size` big.
    pub fn open(&mut self, p: (i32, i32), entries: &[Entry], size: (i32, i32)) {
        self.at = Some(ctxmenu::place(p, entries, size));
        self.hover = None;
        self.esc = 0;
    }

    /// While the menu is open it takes every event; true when it took
    /// this one (the window then only draws again). `keys[k]` is what
    /// entry `k` types.
    pub fn take(&mut self, e: &Event, entries: &[Entry], keys: &[&[u8]]) -> bool {
        let Some(at) = self.at else { return false };
        let mut pick = None;
        match *e {
            Event::Key(0x1B) if self.esc == 0 => self.esc = 1,
            Event::Key(b'[') if self.esc == 1 => self.esc = 2,
            Event::Key(k @ (b'A' | b'B')) if self.esc == 2 => {
                self.hover = ctxmenu::step(self.hover, entries, k == b'B');
                self.esc = 0;
            }
            Event::Key(b'\r' | b'\n') if self.esc == 0 => pick = self.hover,
            Event::Click { x, y, .. } if ctxmenu::inside(at, entries, (x, y)) => {
                pick = ctxmenu::hit(at, entries, (x, y));
            }
            Event::Quit => {
                self.at = None;
                return false;
            }
            _ => {
                // Any other key or a click outside closes it.
                self.at = None;
                self.esc = 0;
            }
        }
        if let Some(k) = pick {
            self.at = None;
            let b = keys[k];
            // Step 762, *Settings of this program*: `\0` and a hub's
            // number open that hub in the desk's Prefs window at once
            // (Neo DOS is busy with this program, so nothing is typed).
            if let [0, hub] = *b {
                neo_rt::tell_desk(neo_rt::MENU_PREFS, 0, hub as u64 + 1);
                return true;
            }
            let n = b.len().min(self.typed.len());
            self.typed[..n].copy_from_slice(&b[..n]);
            self.typed_n = n;
        }
        true
    }

    /// After a batch of events: a lone Esc closes the menu. True when it
    /// closed (draw again).
    pub fn settle(&mut self) -> bool {
        if self.esc == 1 && self.at.is_some() {
            self.at = None;
            self.esc = 0;
            return true;
        }
        false
    }

    /// Draws the open menu over the window's picture.
    pub fn draw(&self, win: &Window, entries: &[Entry], col: &Colors) {
        if let Some(at) = self.at {
            ctxmenu::draw(&win.canvas, at, entries, self.hover, col);
        }
    }
}
