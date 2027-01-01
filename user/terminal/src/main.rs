//! The terminal: Neo DOS in a window on the desk.
//!
//! Handle 0 is a port where the kernel copies what programs print on the
//! console (tag `TEXT + n`, n bytes packed in the two words); handle 1 lets
//! it type into the console, as a keyboard does. It opens an 80 x 25 window
//! through the display service, draws the text as it comes, and passes the
//! keys typed while its window has the focus on to the console, where
//! Neo DOS reads them.
//!
//! Lines that scroll off the top are kept (the last `HISTORY`); the mouse
//! wheel over the window scrolls back through them, three lines a step,
//! and new text or a key brings the live screen back (the owner's report,
//! 30.11.2026: "scroll mouse support").
//!
//! Any text in it can be copied (step 771): a click picks a line, a click
//! on another line picks everything between, a third click lets go; what
//! is picked goes to the clipboard at once (the kernel's, shared by the
//! whole system, Neo DOS `CLIP` shows it). Ctrl+V types the clipboard into
//! the line (new lines become spaces, so nothing runs by itself).
//!
//! It ends when the display service stops, and returns how many bytes it
//! showed.

#![no_std]
#![no_main]

use neo_gfx::ctxmenu::{self, Colors, Entry};
use neo_gfx::{Event, Window};
use neo_rt::{Error, Handle};

const TEXT_PORT: Handle = 0;
const TYPING: Handle = 1;
/// The boot volume, for the font of Neo DOS (step 1684).
const BOOT: Handle = 2;
/// The kernel's tag for console text: `TEXT + n` carries n bytes.
const TEXT: u64 = 0x40;

/// The size it opens at.
const COLS: usize = 80;
const ROWS: usize = 25;
/// The most it follows its window to (step 139: the owner's report,
/// 2.12.2026, the Neo DOS window grew but its text did not): 1920 x 1056.
const MAX_COLS: usize = 240;
const MAX_ROWS: usize = 66;
/// The fewest it shrinks to.
const MIN_COLS: usize = 20;
const MIN_ROWS: usize = 4;
const CW: i32 = 8;
const CH: i32 = 16;
const PAGE: u32 = 0xFFFFFF;
const INK: u32 = 0x1B2125;
const CURSOR: u32 = 0xC86F00;
/// Lines kept above the screen for the wheel.
const HISTORY: usize = 300;
/// Lines one wheel step scrolls.
const WHEEL_LINES: usize = 3;
/// A thin bar on the right while scrolled back, showing where.
const SCROLL_BAR: u32 = 0x0D6F78;
/// Picked lines (step 771).
const PICKED: u32 = 0xCFE8EA;
/// Ctrl+V.
const CTRL_V: u8 = 0x16;
/// The text handed to the clipboard and back.
static mut CLIP_BUF: [u8; 32 * 1024] = [0; 32 * 1024];

struct Term {
    win: Window,
    /// The screen's text (in memory of its own), `cols` x `rows` of it used.
    cells: &'static mut [[char; MAX_COLS]; MAX_ROWS],
    cols: usize,
    rows: usize,
    /// Lines that scrolled off the top, a ring (in memory of its own), how
    /// many it holds and where the oldest is.
    history: Option<&'static mut [[char; MAX_COLS]; HISTORY]>,
    kept: usize,
    oldest: usize,
    /// How many lines the view is scrolled back (0: the live screen).
    back: usize,
    /// A UTF-8 character still arriving: its bytes so far.
    pending: ([u8; 4], usize),
    col: usize,
    row: usize,
    shown: i64,
    /// The picked lines (first, last) on the view, or one picked end.
    picked: Option<(usize, usize)>,
    /// The text size, 1 to 3 times (step 157, `ACCESS TEXT`): Neo DOS
    /// prints ESC # 1, 2 or 3 and the cells grow, fewer of them fitting.
    k: i32,
    /// Where an ESC # sequence has got to: 0 none, 1 after ESC, 2 after #.
    esc: u8,
    /// The window's inside in pixels, as last told.
    px: (i32, i32),
}

impl Term {
    fn cw(&self) -> i32 {
        CW * self.k
    }
    fn ch(&self) -> i32 {
        CH * self.k
    }

    /// The character shown at a cell: from the history while scrolled back.
    fn shown_at(&self, col: usize, row: usize) -> char {
        if self.back == 0 {
            return self.cells[row][col];
        }
        // The history, then the screen, as one list of lines.
        let v = self.kept + row - self.back;
        match &self.history {
            Some(h) if v < self.kept => h[(self.oldest + v) % HISTORY][col],
            _ => self.cells[v - self.kept][col],
        }
    }

    fn draw_cell(&self, col: usize, row: usize) {
        let (x, y) = (col as i32 * self.cw(), row as i32 * self.ch());
        let c = &self.win.canvas;
        let picked = self.picked.is_some_and(|(a, b)| (a..=b).contains(&row));
        c.rect(x, y, self.cw(), self.ch(), if picked { PICKED } else { PAGE });
        let ch = self.shown_at(col, row);
        if ch != ' ' && ch != '\0' {
            c.text(x, y, ch.encode_utf8(&mut [0; 4]), self.k, INK);
        }
    }

    fn draw_cursor(&self, on: bool) {
        if self.col < self.cols {
            if on {
                let (x, y) = (self.col as i32 * self.cw(), self.row as i32 * self.ch());
                self.win.canvas.rect(x, y + self.ch() - 3, self.cw(), 2, CURSOR);
            } else {
                self.draw_cell(self.col, self.row);
            }
        }
    }

    fn redraw(&self) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                self.draw_cell(col, row);
            }
        }
        if self.back > 0 {
            // Where the view is in the whole: a bar on the right edge.
            let all = (self.kept + self.rows) as i32;
            let h = self.rows as i32 * self.ch();
            let top = (self.kept - self.back) as i32 * h / all;
            self.win.canvas.rect(
                self.cols as i32 * self.cw() - 3,
                top,
                3,
                (self.rows as i32 * h / all).max(4),
                SCROLL_BAR,
            );
        }
    }

    /// The window's inside is `w` x `h` pixels now: as many columns and
    /// rows as fit. Lines that no longer fit go up into the history, so
    /// the line being typed stays in view. Returns whether it changed.
    fn resize(&mut self, w: i32, h: i32) -> bool {
        let cols = ((w / self.cw()) as usize).clamp(MIN_COLS, MAX_COLS);
        let rows = ((h / self.ch()) as usize).clamp(MIN_ROWS, MAX_ROWS);
        if (cols, rows) == (self.cols, self.rows) {
            return false;
        }
        // Fewer rows: the top lines scroll away (into the history).
        while self.row >= rows {
            self.keep(self.cells[0]);
            self.cells.copy_within(1.., 0);
            self.cells[MAX_ROWS - 1] = [' '; MAX_COLS];
            self.row -= 1;
        }
        // New room is blank; text beyond a narrower width is kept for
        // when the window grows again.
        for line in self.cells[rows..].iter_mut() {
            *line = [' '; MAX_COLS];
        }
        (self.cols, self.rows) = (cols, rows);
        self.col = self.col.min(cols);
        self.back = 0;
        true
    }

    /// Shows the text at the current size.
    fn show(&self) -> Result<(), Error> {
        self.win.drawn_at(self.cols as i32 * self.cw(), self.rows as i32 * self.ch())
    }

    /// The wheel: `lines` up (positive) or down. Returns whether the view
    /// moved.
    fn wheel(&mut self, lines_up: i64) -> bool {
        let before = self.back;
        let lines = lines_up.unsigned_abs() as usize;
        self.back = if lines_up > 0 { (self.back + lines).min(self.kept) } else { self.back.saturating_sub(lines) };
        self.back != before
    }

    /// Back to the live screen (new text, a key).
    fn live(&mut self) {
        if self.back != 0 {
            self.back = 0;
            self.redraw();
        }
    }

    /// A click on view row `row` (step 771): one end, then the range,
    /// then nothing. Returns true when the clipboard got new text.
    fn pick(&mut self, row: usize) -> bool {
        let row = row.min(self.rows - 1);
        self.picked = match self.picked {
            None => Some((row, row)),
            Some((a, b)) if a == b && a != row => Some((a.min(row), a.max(row))),
            Some(_) => None,
        };
        self.redraw();
        let Some((a, b)) = self.picked else { return false };
        // The lines as text, without the spaces at their ends.
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(CLIP_BUF) };
        buf[..4].copy_from_slice(b"set\n");
        let mut n = 4;
        for r in a..=b {
            let mut end = self.cols;
            while end > 0 && matches!(self.shown_at(end - 1, r), ' ' | '\0') {
                end -= 1;
            }
            for col in 0..end {
                let ch = match self.shown_at(col, r) {
                    '\0' => ' ',
                    c => c,
                };
                let mut e = [0u8; 4];
                let bytes = ch.encode_utf8(&mut e).as_bytes();
                if n + bytes.len() + 2 >= buf.len() {
                    break;
                }
                buf[n..n + bytes.len()].copy_from_slice(bytes);
                n += bytes.len();
            }
            if r != b {
                buf[n] = b'\n';
                n += 1;
            }
        }
        buf[n] = 0;
        neo_rt::hardware(TYPING, neo_rt::HW_CLIP, &mut buf[..n + 1]).is_ok()
    }

    /// Ctrl+V: the clipboard typed into the line, new lines as spaces.
    fn paste(&self) {
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(CLIP_BUF) };
        buf[..4].copy_from_slice(b"get\0");
        let n = neo_rt::hardware(TYPING, neo_rt::HW_CLIP, &mut buf[..]).unwrap_or(0).min(buf.len());
        for &b in &buf[..n] {
            let b = if b == b'\n' || b == b'\r' || b == b'\t' { b' ' } else { b };
            let _ = neo_rt::type_to_console(TYPING, b);
        }
    }

    /// Keeps the top line before it scrolls away.
    fn keep(&mut self, line: [char; MAX_COLS]) {
        let Some(h) = self.history.as_mut() else { return };
        if self.kept < HISTORY {
            h[(self.oldest + self.kept) % HISTORY] = line;
            self.kept += 1;
        } else {
            h[self.oldest] = line;
            self.oldest = (self.oldest + 1) % HISTORY;
        }
    }

    fn newline(&mut self) {
        self.col = 0;
        if self.row + 1 < self.rows {
            self.row += 1;
            return;
        }
        // Scroll up one line; the top one is kept for the wheel.
        self.keep(self.cells[0]);
        self.cells.copy_within(1..self.rows, 0);
        self.cells[self.rows - 1] = [' '; MAX_COLS];
        self.redraw();
    }

    fn byte(&mut self, b: u8) {
        self.shown += 1;
        // ESC # 1|2|3: the text size (step 157).
        match (self.esc, b) {
            (_, 0x1B) => {
                self.esc = 1;
                return;
            }
            (1, b'#') => {
                self.esc = 2;
                return;
            }
            (2, b'1'..=b'3') => {
                self.esc = 0;
                self.k = (b - b'0') as i32;
                let (w, h) = self.px;
                self.cols = 0;
                self.resize(w, h);
                let c = &self.win.canvas;
                c.rect(0, 0, c.w, c.h, PAGE);
                self.redraw();
                return;
            }
            (1 | 2, _) => self.esc = 0,
            _ => {}
        }
        match b {
            b'\n' => self.newline(),
            b'\r' => self.col = 0,
            0x08 => self.col = self.col.saturating_sub(1),
            0x20..=0x7E => self.put(b as char),
            0x80..=0xF4 => {
                // UTF-8: collect the bytes until the character is whole.
                let (buf, n) = &mut self.pending;
                if b & 0xC0 != 0x80 {
                    *n = 0;
                }
                if *n < 4 {
                    buf[*n] = b;
                    *n += 1;
                }
                if let Some(c) = core::str::from_utf8(&buf[..*n]).ok().and_then(|s| s.chars().next()) {
                    *n = 0;
                    self.put(c);
                }
            }
            _ => {}
        }
    }

    fn put(&mut self, c: char) {
        if self.col >= self.cols {
            self.newline();
        }
        self.cells[self.row][self.col] = c;
        self.draw_cell(self.col, self.row);
        self.col += 1;
    }
}

/// Step 1412: Neo DOS's right-click menu. The terminal does not know the
/// language, so it says both, like the desk's own menus.
/// Round 73 (step 771): *Copy the whole message* (the last command's
/// whole output) and the clipboard in the other Serbian script.
const MENU: [Entry<'static>; 8] = [
    Entry::new("Kopiraj red · Copy line", ""),
    Entry::new("Kopiraj celu poruku · Copy the whole message", "CLIP LAST"),
    Entry::new("Ostava u ćirilicu · Clipboard to Cyrillic", ""),
    Entry::new("Ostava u latinicu · Clipboard to Latin", ""),
    Entry::new("Nalepi · Paste", "Ctrl+V").then_line(),
    Entry::new("Opet poslednja · Last again", ""),
    Entry::new("Kratka pomoć · Short help", ""),
    Entry::new("Šta sad? · What now?", ""),
];
const MENU_COLORS: Colors = Colors { page: 0xF6F7F8, ink: INK, muted: 0x7A8086, accent: 0x2F7A86, line: 0xB8BEC4 };

fn run() -> Result<i64, Error> {
    neo_gfx::on_smooth(|word| neo_gfx::smooth::program(BOOT, word));
    let win =
        Window::open_sized("Neo DOS", COLS as i32 * CW, ROWS as i32 * CH, MAX_COLS as i32 * CW, MAX_ROWS as i32 * CH)?;
    // Memory of its own for the history and the screen: shared pages (no
    // heap here). Fresh pages are zero: a NUL is drawn as nothing, like a space.
    let block = |bytes: usize| {
        let h = neo_rt::share(bytes.div_ceil(4096) as u64).ok()?;
        let at = neo_rt::map_device(h).ok();
        let _ = neo_rt::close(h);
        at
    };
    let history = block(HISTORY * MAX_COLS * 4).map(|p| unsafe { &mut *(p as *mut [[char; MAX_COLS]; HISTORY]) });
    let cells = block(MAX_ROWS * MAX_COLS * 4).ok_or(Error::Denied)?;
    let cells = unsafe { &mut *(cells as *mut [[char; MAX_COLS]; MAX_ROWS]) };
    let mut t = Term {
        win,
        cells,
        cols: COLS,
        rows: ROWS,
        history,
        kept: 0,
        oldest: 0,
        back: 0,
        pending: ([0; 4], 0),
        col: 0,
        row: 0,
        shown: 0,
        picked: None,
        k: 1,
        esc: 0,
        px: (COLS as i32 * CW, ROWS as i32 * CH),
    };
    t.redraw();
    t.draw_cursor(true);
    t.show()?;
    // The open menu: where, the entry lit, and the row clicked.
    let mut menu: Option<((i32, i32), Option<usize>, usize)> = None;
    let mut menu_esc = 0u8;
    loop {
        let mut changed = false;
        while let Some(m) = neo_rt::try_recv(TEXT_PORT)? {
            let n = m.tag.wrapping_sub(TEXT) as usize;
            if !(1..=16).contains(&n) {
                continue;
            }
            if !changed {
                if menu.take().is_some() {
                    // New text closes the menu.
                    menu_esc = 0;
                    t.redraw();
                }
                t.live();
                if t.picked.take().is_some() {
                    t.redraw();
                }
                t.draw_cursor(false);
                changed = true;
            }
            let mut bytes = [0u8; 16];
            bytes[..8].copy_from_slice(&m.a0.to_le_bytes());
            bytes[8..].copy_from_slice(&m.a1.to_le_bytes());
            for &b in &bytes[..n] {
                t.byte(b);
            }
        }
        while let Some(event) = t.win.poll()? {
            if let Some((at, hover, row)) = menu {
                // The menu takes the arrows, Enter, Esc and clicks.
                let mut pick = None;
                let mut keep = true;
                match event {
                    Event::Look => t.redraw(),
                    Event::Key(0x1B) if menu_esc == 0 => menu_esc = 1,
                    Event::Key(b'[') if menu_esc == 1 => menu_esc = 2,
                    Event::Key(k @ (b'A' | b'B')) if menu_esc == 2 => {
                        menu = Some((at, ctxmenu::step(hover, &MENU, k == b'B'), row));
                        menu_esc = 0;
                    }
                    Event::Key(b'\r') if menu_esc == 0 => pick = hover,
                    Event::Click { x, y, .. } if ctxmenu::inside(at, &MENU, (x, y)) => {
                        pick = ctxmenu::hit(at, &MENU, (x, y));
                    }
                    Event::Quit => {
                        let _ = t.win.close();
                        return Ok(t.shown);
                    }
                    _ => keep = false,
                }
                if pick.is_some() || !keep {
                    menu = None;
                    menu_esc = 0;
                    t.redraw();
                    t.draw_cursor(t.back == 0);
                }
                let typed: &[u8] = match pick {
                    Some(0) => {
                        t.picked = None;
                        t.pick(row);
                        b""
                    }
                    Some(1) => b"clip last\r",
                    Some(2) => b"clip cyrillic\r",
                    Some(3) => b"clip latin\r",
                    Some(4) => {
                        t.paste();
                        b""
                    }
                    // The arrow up brings the last command back, Enter runs it.
                    Some(5) => b"\x1b[A\r",
                    Some(6) => b"help short\r",
                    Some(7) => b"whatnow\r",
                    _ => b"",
                };
                for &b in typed {
                    let _ = neo_rt::type_to_console(TYPING, b);
                }
                if let Some((at, hover, _)) = menu {
                    ctxmenu::draw(&t.win.canvas, at, &MENU, hover, &MENU_COLORS);
                }
                t.show()?;
                continue;
            }
            match event {
                Event::Release { .. }
                | Event::Move { .. }
                | Event::Colour(_)
                | Event::Mouse { .. }
                | Event::Held { .. }
                | Event::HoldEnded => {}
                Event::Look => {
                    // Another contrast (step 1500): the whole screen again.
                    let c = &t.win.canvas;
                    c.rect(0, 0, c.w, c.h, PAGE);
                    t.redraw();
                    t.draw_cursor(t.back == 0);
                    t.show()?;
                }
                Event::Quit => {
                    // The window goes with the program.
                    let _ = t.win.close();
                    return Ok(t.shown);
                }
                Event::Key(k) => {
                    if t.back != 0 {
                        t.live();
                        t.draw_cursor(true);
                        t.show()?;
                    }
                    if k == CTRL_V {
                        t.paste();
                    } else {
                        let _ = neo_rt::type_to_console(TYPING, k);
                    }
                }
                Event::Wheel(_) | Event::WheelLines(_) => {
                    // Steps are three lines each; the desk's smooth
                    // scrolling (E20) sends lines.
                    let lines = match event {
                        Event::Wheel(steps) => steps * WHEEL_LINES as i64,
                        Event::WheelLines(n) => n,
                        _ => 0,
                    };
                    if t.wheel(lines) {
                        t.redraw();
                        if t.back == 0 {
                            t.draw_cursor(true);
                        }
                        t.show()?;
                    }
                }
                Event::Resize(w, h) => {
                    t.px = (w, h);
                    if t.resize(w, h) {
                        // The whole block is cleared: what was beyond the
                        // old size must not show.
                        let c = &t.win.canvas;
                        c.rect(0, 0, c.w, c.h, PAGE);
                        t.redraw();
                        t.draw_cursor(true);
                        t.show()?;
                    }
                }
                Event::Click { y, buttons, .. } if buttons & 1 != 0 => {
                    t.pick((y.max(0) / t.ch()) as usize);
                    if t.back == 0 {
                        t.draw_cursor(true);
                    }
                    t.show()?;
                }
                Event::Click { x, y, buttons } if buttons & 2 != 0 => {
                    // Step 1412: the menu where the right click was.
                    let at = ctxmenu::place((x, y), &MENU, t.px);
                    menu = Some((at, None, (y.max(0) / t.ch()) as usize));
                    menu_esc = 0;
                    ctxmenu::draw(&t.win.canvas, at, &MENU, None, &MENU_COLORS);
                    t.show()?;
                }
                Event::Click { .. } => {}
            }
        }
        if menu_esc == 1 && menu.is_some() {
            // A lone Esc closes the menu.
            menu = None;
            menu_esc = 0;
            t.redraw();
            t.draw_cursor(t.back == 0);
            t.show()?;
        }
        if changed {
            t.draw_cursor(true);
            t.show()?;
        }
        neo_rt::sleep(2);
    }
}

neo_rt::version!("terminal 0.6 (17.12.2026)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    run().unwrap_or(-1)
}
