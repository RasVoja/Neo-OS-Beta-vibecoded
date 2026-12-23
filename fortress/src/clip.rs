//! The clipboard, step 771 (docs/MORPHOS.md, M20): one piece of text the
//! whole system shares, the way the Amiga's clipboard.device unit 0 was
//! (`CLIPS:0`). The terminal puts the lines picked with the mouse in it
//! and types it back with Ctrl+V; Neo DOS `CLIP` shows it, sets it, puts
//! the last command's whole output in it (*Copy the whole message*) and
//! turns it into Latin or Cyrillic. At most 64 KiB, in memory only.
//!
//! Inspired by: clipboard.device and the IFF FTXT clip (AmigaOS 1.2,
//! 1987), the MorphOS "copy any text" (MorphOS 3.x, to be checked).

use crate::sync::SpinLock;
use alloc::vec::Vec;

pub const MAX: usize = 64 << 10;
static CLIP: SpinLock<Vec<u8>> = SpinLock::new(Vec::new());

/// Clips (step 218): the last texts put in the clipboard, newest first,
/// each with its pin. Pinned ones stay when the list fills or is cleared.
/// At most `HIST` texts of `HIST_TEXT` bytes each, in memory only.
pub const HIST: usize = 12;
const HIST_TEXT: usize = 4096;
static CLIPS: SpinLock<Vec<(Vec<u8>, bool)>> = SpinLock::new(Vec::new());

/// Puts `text` at the top of Clips (once: an older equal one moves up).
fn remember(text: &[u8], replace_top: bool) {
    if text.is_empty() {
        return;
    }
    let text = &text[..text.len().min(HIST_TEXT)];
    let mut h = CLIPS.lock();
    // ADD grows the clip on top (the terminal adds a picked line at a time).
    if replace_top && !h.is_empty() {
        h[0].0 = Vec::from(text);
        return;
    }
    let mut pinned = false;
    if let Some(i) = h.iter().position(|e| e.0 == text) {
        pinned = h.remove(i).1;
    }
    h.insert(0, (Vec::from(text), pinned));
    while h.len() > HIST {
        // The oldest that is not pinned goes.
        match h.iter().rposition(|e| !e.1) {
            Some(i) => {
                h.remove(i);
            }
            None => {
                h.pop();
            }
        }
    }
}

/// Clips as lines: `<n> <pinned 0|1> <bytes> <first words>`.
fn clips_text() -> alloc::string::String {
    let h = CLIPS.lock();
    let mut t = alloc::string::String::new();
    for (i, (text, pin)) in h.iter().enumerate() {
        let mut end = text.len().min(60);
        while end > 0 && end < text.len() && text[end] & 0xC0 == 0x80 {
            end -= 1;
        }
        let shown: alloc::string::String = alloc::string::String::from_utf8_lossy(&text[..end])
            .chars()
            .map(|c| if c < ' ' { ' ' } else { c })
            .collect();
        t.push_str(&alloc::format!("{} {} {} {}\n", i + 1, *pin as u8, text.len(), shown));
    }
    t
}

/// `pick n`, `pin n`, `unpin n`, `clear`.
fn clips_do(word: &[u8], n: usize) -> alloc::string::String {
    let mut h = CLIPS.lock();
    if word == b"clear" {
        h.retain(|e| e.1);
        return alloc::format!("ok {}\n", h.len());
    }
    if n == 0 || n > h.len() {
        return alloc::string::String::from("error no such clip\n");
    }
    match word {
        b"pin" => h[n - 1].1 = true,
        b"unpin" => h[n - 1].1 = false,
        _ => {
            let text = h[n - 1].0.clone();
            let mut c = CLIP.lock();
            c.clear();
            c.extend_from_slice(&text);
            let e = h.remove(n - 1);
            h.insert(0, e);
        }
    }
    alloc::format!("ok {}\n", n)
}

/// HW 44: `set\n<text>` keeps the text, `add\n<text>` adds to it, `get`
/// gives it back (cut to `room`).
pub fn run(args: &[u8], room: usize) -> alloc::string::String {
    let (word, text) = match args.iter().position(|&b| b == b'\n') {
        Some(i) => (&args[..i], &args[i + 1..]),
        None => (args, &[][..]),
    };
    let number = || core::str::from_utf8(text).ok().and_then(|t| t.trim().parse::<usize>().ok()).unwrap_or(0);
    match word {
        b"clips" => clips_text(),
        b"pick" | b"pin" | b"unpin" | b"clear" => clips_do(word, number()),
        b"set" | b"add" => {
            let mut c = CLIP.lock();
            if word == b"set" {
                c.clear();
            }
            let n = text.len().min(MAX - c.len());
            c.extend_from_slice(&text[..n]);
            let len = c.len();
            let whole = c.clone();
            drop(c);
            remember(&whole, word == b"add");
            alloc::format!("ok {}\n", len)
        }
        _ => {
            let c = CLIP.lock();
            let mut end = c.len().min(room);
            // Whole characters only.
            while end > 0 && end < c.len() && c[end] & 0xC0 == 0x80 {
                end -= 1;
            }
            alloc::string::String::from_utf8_lossy(&c[..end]).into_owned()
        }
    }
}
