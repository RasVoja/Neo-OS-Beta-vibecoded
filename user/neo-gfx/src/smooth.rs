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
pub const FONTS: [(&str, &str); 5] = [
    ("Neo 8x16", ""),
    ("Noto Sans", "fonts/NotoSans-Regular.ttf"),
    ("PT Sans", "fonts/PTS55F.ttf"),
    ("Inter", "fonts/Inter-Regular.ttf"),
    // The 8x16 font with strokes two pixels wide (`set_bench`).
    ("Neo Bench", ""),
];
/// Text in columns (Neo DOS, step 1684): every letter in a cell of 8
/// pixels.
pub const CELLS: [(&str, &str); 5] = [
    ("Neo 8x16", ""),
    ("JetBrains Mono", "fonts/JetBrainsMono-Regular.ttf"),
    ("Fira Code", "fonts/FiraCode-Regular.ttf"),
    ("DejaVu Sans Mono", "fonts/DejaVuSansMono-Regular.ttf"),
    ("Neo Bench", ""),
];
/// "As the look says", in the place of a number.
pub const LOOK: u64 = 15;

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

/// What a font's variable says: its number in `list` and its size in
/// points, 9 to 12 (0: the look's own). Empty or `look`: `LOOK`.
pub fn parse_in(list: &[(&str, &str)], text: &str) -> Option<(u64, u32)> {
    let t = text.trim();
    let (name, size) = match t.rsplit_once(' ') {
        Some((n, s)) if s.parse::<u32>().is_ok_and(|s| s < 16) => (n, s.parse().unwrap_or(0)),
        _ => (t, 0),
    };
    let name = name.trim().trim_matches('"');
    let is = |l: &[&str]| l.iter().any(|w| name.eq_ignore_ascii_case(w));
    let k = if name.is_empty() || is(&["look", "izgled"]) {
        LOOK
    } else if is(&["off", "isključeno", "iskljuceno"]) {
        0
    } else {
        list.iter().position(|f| f.0.eq_ignore_ascii_case(name))? as u64
    };
    (size == 0 || (9..=12).contains(&size)).then_some((k, size))
}

/// Quarters of a pixel for a size in points, 96 dots an inch.
pub fn quarters(points: u32) -> u32 {
    (points * 16).div_ceil(3)
}

/// The font of the columns that is in the book now.
static COLUMNS: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// The letters of a program whose windows are laid out in columns: text
/// in cells of 8 pixels, labels in the system's font. `word` is the
/// desk's: `smooth_word`, and the columns' font from bit 8. A font is read
/// the first time only.
pub fn program(dir: Handle, word: u64) {
    use core::sync::atomic::Ordering::Relaxed;
    let (label, points, columns) = (word as usize & 15, (word >> 4) as u32 & 15, (word >> 8) as usize & 15);
    crate::set_bench(FONTS.get(label).is_some_and(|f| f.0 == "Neo Bench") || columns == 4);
    let cell = CELLS.get(columns).map_or("", |f| f.1);
    if cell.is_empty() {
        crate::set_smooth(None);
    } else if COLUMNS.load(Relaxed) == columns {
        crate::set_smooth(Some(&LETTERS[0]));
    } else if start(dir, cell, 0, true) {
        COLUMNS.store(columns, Relaxed);
    }
    second(dir, FONTS.get(label).map_or("", |f| f.1), points);
}

/// The font of `Canvas::label` (on the desk: of the icons' names), or none.
pub fn second(dir: Handle, file: &str, points: u32) -> bool {
    crate::set_label(None);
    let there = !file.is_empty() && load(1, dir, file, quarters(points), false);
    if there {
        crate::set_label(Some(&LETTERS[1]));
    }
    there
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
static mut READ: [&[u8]; FONTS.len() + CELLS.len()] = [&[]; FONTS.len() + CELLS.len()];

fn data(dir: Handle, file: &str) -> Option<&'static [u8]> {
    let at = FONTS.iter().chain(&CELLS).position(|f| f.1 == file)?;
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
