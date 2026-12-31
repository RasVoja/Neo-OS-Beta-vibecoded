//! The system's answers as a clear message window (owner, 2026-12-27:
//! "većina odgovora OS-a bi bio jasan ekran sa porukom, a ne NeoDOS
//! prozor, osim ukoliko ga korisnik nije sam otvorio").
//!
//! While Neo DOS is put away (the start's `neo.dos=menu`, its X, on the
//! Bar), a menu item's command comes in quietly (Ctrl+] from the desk).
//! Neo DOS runs it out of sight. Its whole answer is kept anyway (CLIP
//! LAST), and:
//!
//! - nothing said: a short *Done* notification on the desk;
//! - one short line: that line as a notification;
//! - more: this window, with the answer's lines, Up and Down (or the
//!   wheel) to scroll, C copies it all, Enter or Esc closes.
//!
//! A command that opened a window of its own (Gramophone, the Tester's
//! desk, Quill) gets nothing more: its window is the answer. The trace
//! stays in Neo DOS, for anyone who opens it (Neo menu › Neo DOS) and in
//! the logs.
//!
//! Inspired by: the Amiga requester (Intuition, 1985), the Mac OS alert
//! box (1984), GNOME's message dialogs with one main action (HIG, 2004).

use crate::tr;
use core::sync::atomic::AtomicBool;
use neo_gfx::{Event, Window};
use neo_rt::lang::Txt;

/// The next line came from a menu while Neo DOS was put away.
pub static QUIET: AtomicBool = AtomicBool::new(false);

const W: i32 = 560;
const LH: i32 = 16;
const COLS: usize = 66;
const ROWS: usize = 18;
const PAGE: u32 = 0xFBFAF6;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x6A6E76;
const ACCENT: u32 = 0x2F6FD0;
const BAR: u32 = 0xE4E2DC;

/// The answer's lines, wrapped at `COLS` characters: (start, end) bytes.
fn wrap(text: &str, out: &mut [(usize, usize); 200]) -> usize {
    let mut n = 0;
    let mut at = 0;
    for line in text.split('\n') {
        let base = at;
        at += line.len() + 1;
        let line = line.trim_end_matches('\r');
        let mut from = 0;
        loop {
            let rest = &line[from..];
            if rest.chars().count() <= COLS {
                if n < out.len() {
                    out[n] = (base + from, base + line.len());
                    n += 1;
                }
                break;
            }
            // Break at the last space before COLS characters, else at COLS.
            let cut = rest.char_indices().nth(COLS).map_or(rest.len(), |(i, _)| i);
            let space = rest[..cut].rfind(' ').filter(|&k| k > 0).unwrap_or(cut);
            if n < out.len() {
                out[n] = (base + from, base + from + space);
                n += 1;
            }
            from += space;
            while line[from..].starts_with(' ') {
                from += 1;
            }
        }
    }
    // No empty lines at the end.
    while n > 0 && out[n - 1].0 == out[n - 1].1 {
        n -= 1;
    }
    n
}

/// Shows the answer of `cmd` (`text`, what it printed).
pub fn show(cmd: &str, text: &str) {
    let text = text.trim_matches(|c| c == '\n' || c == '\r');
    let mut lines = [(0usize, 0usize); 200];
    let n = wrap(text, &mut lines);
    if n == 0 {
        neo_rt::notify(tr("Gotovo.", "Done.").as_str(), 1);
        return;
    }
    if n == 1 && text.len() <= 90 {
        neo_rt::notify(text.trim(), 1);
        return;
    }
    let rows = n.min(ROWS);
    let h = 64 + rows as i32 * LH + 34;
    let Ok(win) = Window::open("Neo", W, h) else {
        // No desk: the answer is already on the console.
        return;
    };
    let mut top = 0usize;
    let draw = |top: usize| {
        let c = &win.canvas;
        c.rect(0, 0, W, h, PAGE);
        c.rect(0, 0, W, 30, BAR);
        c.text(12, 7, tr("Neo kaže", "Neo says").as_str(), 1, ACCENT);
        let mut what = Txt::new();
        let short = &cmd[..cmd.char_indices().nth(40).map_or(cmd.len(), |(i, _)| i)];
        what.push(short);
        c.text(W - 12 - what.as_str().chars().count() as i32 * 8, 7, what.as_str(), 1, MUTED);
        for (k, &(a, b)) in lines[top..n].iter().take(rows).enumerate() {
            c.text(14, 40 + k as i32 * LH, &text[a..b], 1, INK);
        }
        if n > rows {
            // Where in the answer: a thin bar on the right.
            let track = rows as i32 * LH;
            let len = (track * rows as i32 / n as i32).max(8);
            let y = 40 + track * top as i32 / n as i32;
            c.rect(W - 8, 40, 3, track, BAR);
            c.rect(W - 8, y, 3, len, ACCENT);
        }
        let by = h - 30;
        c.rect(0, by - 6, W, 36, BAR);
        c.rect(W - 132, by, 120, 22, ACCENT);
        c.text(W - 120, by + 4, tr("U redu (Enter)", "OK (Enter)").as_str(), 1, PAGE);
        c.rect(W - 264, by, 120, 22, PAGE);
        c.frame(W - 264, by, 120, 22, MUTED);
        c.text(W - 252, by + 4, tr("Kopiraj (C)", "Copy (C)").as_str(), 1, INK);
        c.text(
            12,
            by + 4,
            tr("Ceo trag: Neo meni › Neo DOS", "The whole trace: Neo menu › Neo DOS").as_str(),
            1,
            MUTED,
        );
        let _ = win.drawn();
    };
    draw(top);
    let mut esc = 0u8;
    loop {
        let mut changed = false;
        while let Some(e) = win.poll().ok().flatten() {
            let key = match e {
                Event::Quit => return close(&win),
                Event::Look => {
                    changed = true;
                    continue;
                }
                Event::Key(b) => b,
                Event::WheelLines(l) => {
                    top = if l > 0 { top.saturating_sub(l as usize) } else { top + (-l) as usize };
                    changed = true;
                    continue;
                }
                Event::Click { x, y, buttons } if buttons & 1 != 0 => {
                    let by = h - 30;
                    if (by..by + 22).contains(&y) && (W - 132..W - 12).contains(&x) {
                        return close(&win);
                    }
                    if (by..by + 22).contains(&y) && (W - 264..W - 144).contains(&x) {
                        crate::clip::set(text.as_bytes());
                        neo_rt::notify(tr("Kopirano.", "Copied.").as_str(), 1);
                    }
                    continue;
                }
                _ => continue,
            };
            match (esc, key) {
                (0, 0x1B) => esc = 1,
                (1, b'[') => esc = 2,
                (2, b'A') => {
                    top = top.saturating_sub(1);
                    changed = true;
                    esc = 0;
                }
                (2, b'B') => {
                    top += 1;
                    changed = true;
                    esc = 0;
                }
                (2, _) => esc = 0,
                (1, _) => return close(&win),
                (_, b'\r' | b'\n' | b' ') => return close(&win),
                (_, b'c' | b'C') => {
                    crate::clip::set(text.as_bytes());
                    neo_rt::notify(tr("Kopirano.", "Copied.").as_str(), 1);
                }
                _ => {}
            }
        }
        if esc == 1 {
            return close(&win);
        }
        if changed {
            top = top.min(n.saturating_sub(rows));
            draw(top);
        }
        neo_rt::sleep(2);
    }
}

fn close(win: &Window) {
    let _ = win.close();
}
