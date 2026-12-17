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

/// HW 44: `set\n<text>` keeps the text, `add\n<text>` adds to it, `get`
/// gives it back (cut to `room`).
pub fn run(args: &[u8], room: usize) -> alloc::string::String {
    let (word, text) = match args.iter().position(|&b| b == b'\n') {
        Some(i) => (&args[..i], &args[i + 1..]),
        None => (args, &[][..]),
    };
    match word {
        b"set" | b"add" => {
            let mut c = CLIP.lock();
            if word == b"set" {
                c.clear();
            }
            let n = text.len().min(MAX - c.len());
            c.extend_from_slice(&text[..n]);
            alloc::format!("ok {}\n", c.len())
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
