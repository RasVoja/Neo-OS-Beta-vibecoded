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
//! It ends when the display service stops, and returns how many bytes it
//! showed.

#![no_std]
#![no_main]

use neo_gfx::{Event, Window};
use neo_rt::{Error, Handle};

const TEXT_PORT: Handle = 0;
const TYPING: Handle = 1;
/// The kernel's tag for console text: `TEXT + n` carries n bytes.
const TEXT: u64 = 0x40;

const COLS: usize = 80;
const ROWS: usize = 25;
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

struct Term {
    win: Window,
    cells: [[char; COLS]; ROWS],
    /// Lines that scrolled off the top, a ring (in memory of its own), how
    /// many it holds and where the oldest is.
    history: Option<&'static mut [[char; COLS]; HISTORY]>,
    kept: usize,
    oldest: usize,
    /// How many lines the view is scrolled back (0: the live screen).
    back: usize,
    /// A UTF-8 character still arriving: its bytes so far.
    pending: ([u8; 4], usize),
    col: usize,
    row: usize,
    shown: i64,
}

impl Term {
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
        let (x, y) = (col as i32 * CW, row as i32 * CH);
        let c = &self.win.canvas;
        c.rect(x, y, CW, CH, PAGE);
        let ch = self.shown_at(col, row);
        if ch != ' ' && ch != '\0' {
            c.text(x, y, ch.encode_utf8(&mut [0; 4]), 1, INK);
        }
    }

    fn draw_cursor(&self, on: bool) {
        if self.col < COLS {
            if on {
                let (x, y) = (self.col as i32 * CW, self.row as i32 * CH);
                self.win.canvas.rect(x, y + CH - 3, CW, 2, CURSOR);
            } else {
                self.draw_cell(self.col, self.row);
            }
        }
    }

    fn redraw(&self) {
        for row in 0..ROWS {
            for col in 0..COLS {
                self.draw_cell(col, row);
            }
        }
        if self.back > 0 {
            // Where the view is in the whole: a bar on the right edge.
            let all = (self.kept + ROWS) as i32;
            let h = ROWS as i32 * CH;
            let top = (self.kept - self.back) as i32 * h / all;
            self.win.canvas.rect(COLS as i32 * CW - 3, top, 3, (ROWS as i32 * h / all).max(4), SCROLL_BAR);
        }
    }

    /// The wheel: `steps` up (positive) or down. Returns whether the view moved.
    fn wheel(&mut self, steps: i64) -> bool {
        let before = self.back;
        let lines = steps.unsigned_abs() as usize * WHEEL_LINES;
        self.back = if steps > 0 { (self.back + lines).min(self.kept) } else { self.back.saturating_sub(lines) };
        self.back != before
    }

    /// Back to the live screen (new text, a key).
    fn live(&mut self) {
        if self.back != 0 {
            self.back = 0;
            self.redraw();
        }
    }

    /// Keeps the top line before it scrolls away.
    fn keep(&mut self, line: [char; COLS]) {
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
        if self.row + 1 < ROWS {
            self.row += 1;
            return;
        }
        // Scroll up one line; the top one is kept for the wheel.
        self.keep(self.cells[0]);
        self.cells.copy_within(1.., 0);
        self.cells[ROWS - 1] = [' '; COLS];
        self.redraw();
    }

    fn byte(&mut self, b: u8) {
        self.shown += 1;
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
        if self.col >= COLS {
            self.newline();
        }
        self.cells[self.row][self.col] = c;
        self.draw_cell(self.col, self.row);
        self.col += 1;
    }
}

fn run() -> Result<i64, Error> {
    let win = Window::open("Neo DOS", COLS as i32 * CW, ROWS as i32 * CH)?;
    // The history's memory: shared pages of its own (no heap here).
    let pages = (HISTORY * COLS * 4).div_ceil(4096) as u64;
    let history = neo_rt::share(pages).ok().and_then(|h| {
        let at = neo_rt::map_device(h).ok();
        let _ = neo_rt::close(h);
        // Fresh pages are zero: a NUL is drawn as nothing, like a space.
        at.map(|p| unsafe { &mut *(p as *mut [[char; COLS]; HISTORY]) })
    });
    let mut t = Term {
        win,
        cells: [[' '; COLS]; ROWS],
        history,
        kept: 0,
        oldest: 0,
        back: 0,
        pending: ([0; 4], 0),
        col: 0,
        row: 0,
        shown: 0,
    };
    t.redraw();
    t.draw_cursor(true);
    t.win.drawn()?;
    loop {
        let mut changed = false;
        while let Some(m) = neo_rt::try_recv(TEXT_PORT)? {
            let n = m.tag.wrapping_sub(TEXT) as usize;
            if !(1..=16).contains(&n) {
                continue;
            }
            if !changed {
                t.live();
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
            match event {
                Event::Quit => {
                    // The window goes with the program.
                    let _ = t.win.close();
                    return Ok(t.shown);
                }
                Event::Key(k) => {
                    if t.back != 0 {
                        t.live();
                        t.draw_cursor(true);
                        t.win.drawn()?;
                    }
                    let _ = neo_rt::type_to_console(TYPING, k);
                }
                Event::Wheel(steps) => {
                    if t.wheel(steps) {
                        t.redraw();
                        if t.back == 0 {
                            t.draw_cursor(true);
                        }
                        t.win.drawn()?;
                    }
                }
                Event::Click { .. } => {}
            }
        }
        if changed {
            t.draw_cursor(true);
            t.win.drawn()?;
        }
        neo_rt::sleep(2);
    }
}

neo_rt::version!("terminal 0.4 (30.11.2026)");

#[no_mangle]
fn neo_main() -> i64 {
    neo_rt::keep_version!();
    run().unwrap_or(-1)
}
