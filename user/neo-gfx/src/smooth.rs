//! The smooth letters of a program (step 1683): one font of `FONTS:`, read
//! once, its letters drawn when they are first needed.
//!
//! End user: Prefs › Look › *Letters*. Power user: `FONTS SYSTEM "PT Sans"
//! 11`, `FONTS SYSTEM OFF`, `ENVARC:sysfont`.

use crate::{Letter, Smooth};
use neo_font::screen::Book;
use neo_rt::Handle;

/// What `ENVARC:sysfont` and the desk's message call them: the number, the
/// name, the file. 0 is the 8x16 font.
pub const FONTS: [(&str, &str); 4] = [
    ("Neo 8x16", ""),
    ("Noto Sans", "fonts/NotoSans-Regular.ttf"),
    ("PT Sans", "fonts/PTS55F.ttf"),
    ("Inter", "fonts/Inter-Regular.ttf"),
];
/// Text in columns: every letter in a cell of 8 pixels.
pub const CELL: &str = "fonts/JetBrainsMono-Regular.ttf";

/// The text's font, and the labels' where a program has both.
static mut BOOKS: [Option<Book>; 2] = [None, None];

fn book(k: usize) -> Option<&'static mut Book> {
    // Safe: a program draws from one thread, and nobody keeps what a call
    // got from here across another call.
    unsafe { (*core::ptr::addr_of_mut!(BOOKS))[k].as_mut() }
}

const fn letters<const K: usize>() -> Smooth {
    Smooth {
        wide: |ch, k| book(K)?.wide(ch, k),
        letter: |ch, k, part| {
            let wide = book(K)?.wide(ch, k)?;
            let (s, ink) = book(K)?.letter(ch, k, part)?;
            Some(Letter { wide, x: s.x, y: s.y, w: s.w, ink })
        },
    }
}
static LETTERS: [Smooth; 2] = [letters::<0>(), letters::<1>()];

/// Zeroed memory of the program's own, kept for good.
fn memory(bytes: usize) -> Option<&'static mut [u8]> {
    let pages = bytes.div_ceil(4096) as u64;
    let h = neo_rt::share(pages).ok()?;
    let p = neo_rt::map_device(h).ok()?;
    let _ = neo_rt::close(h);
    // Safe: just mapped, `pages` long, and never unmapped.
    Some(unsafe { core::slice::from_raw_parts_mut(p, pages as usize * 4096) })
}

/// What `ENVARC:sysfont` says: the font's number in `FONTS` and its size in
/// points, 9 to 12 (`Noto Sans 10` when it says nothing).
pub fn parse(text: &str) -> Option<(usize, u32)> {
    let t = text.trim();
    if t.is_empty() {
        return Some((1, 10));
    }
    let (name, size) = match t.rsplit_once(' ') {
        Some((n, s)) if s.parse::<u32>().is_ok() => (n, s.parse().unwrap_or(10)),
        _ => (t, 10),
    };
    let name = name.trim().trim_matches('"');
    let k = if ["off", "isključeno", "iskljuceno"].iter().any(|w| name.eq_ignore_ascii_case(w)) {
        0
    } else {
        FONTS.iter().position(|f| f.0.eq_ignore_ascii_case(name))?
    };
    (9..=12).contains(&size).then_some((k, size))
}

/// Quarters of a pixel for a size in points, 96 dots an inch.
pub fn quarters(points: u32) -> u32 {
    (points * 16).div_ceil(3)
}

/// The letters of a program whose windows are laid out in columns: text
/// in cells of 8 pixels, labels in the system's font. `word` is the
/// desk's (`smooth_word`). The text's font is read the first time only.
pub fn program(dir: Handle, word: u64) {
    if word == 0 {
        crate::set_smooth(None);
        return;
    }
    if book(0).is_some() {
        crate::set_smooth(Some(&LETTERS[0]));
    } else {
        start(dir, CELL, 0, true);
    }
    crate::set_label(None);
    let file = FONTS.get(word as usize & 15).map_or("", |f| f.1);
    if !file.is_empty() && load(1, dir, file, quarters((word >> 4) as u32), false) {
        crate::set_label(Some(&LETTERS[1]));
    }
}

/// Letters come from `file` on BOOT: (through `dir`) from now on, `quarter`
/// quarters of a pixel high (0 with `cell`: as the cell asks). False: the
/// 8x16 font stays.
pub fn start(dir: Handle, file: &str, quarter: u32, cell: bool) -> bool {
    crate::set_smooth(None);
    let there = load(0, dir, file, quarter, cell);
    crate::set_smooth(there.then_some(&LETTERS[0]));
    there
}

/// The files read so far: a program reads each of them once.
static mut READ: [&[u8]; FONTS.len() + 1] = [&[]; FONTS.len() + 1];

fn data(dir: Handle, file: &str) -> Option<&'static [u8]> {
    let at = FONTS.iter().position(|f| f.1 == file).unwrap_or(FONTS.len());
    // Safe: as in `book`.
    let kept = unsafe { &mut (*core::ptr::addr_of_mut!(READ))[at] };
    if kept.is_empty() {
        let f = neo_rt::open(dir, file).ok()?;
        let all = neo_rt::file_size(f).ok().and_then(|n| {
            let room = memory((n as usize).clamp(1, 1 << 20))?;
            let mut at = 0;
            while at < n as usize {
                match neo_rt::read(f, room.get_mut(at..)?, at as u64) {
                    Ok(0) | Err(_) => break,
                    Ok(k) => at += k,
                }
            }
            (at == n as usize).then_some(&room[..at])
        });
        let _ = neo_rt::close(f);
        *kept = all?;
    }
    Some(kept)
}

fn load(k: usize, dir: Handle, file: &str, quarter: u32, cell: bool) -> bool {
    let Some(data) = data(dir, file) else { return false };
    if book(k).is_none() {
        let b = memory(640 << 10).and_then(Book::new);
        // Safe: as in `book`.
        unsafe { (*core::ptr::addr_of_mut!(BOOKS))[k] = b };
    }
    book(k).is_some_and(|b| b.set(data, quarter * 16, cell))
}
