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

static mut BOOK: Option<Book> = None;

fn book() -> Option<&'static mut Book> {
    // Safe: a program draws from one thread, and nobody keeps what a call
    // got from here across another call.
    unsafe { (*core::ptr::addr_of_mut!(BOOK)).as_mut() }
}

static LETTERS: Smooth = Smooth {
    wide: |ch, k| book()?.wide(ch, k),
    letter: |ch, k, part| {
        let wide = book()?.wide(ch, k)?;
        let (s, ink) = book()?.letter(ch, k, part)?;
        Some(Letter { wide, x: s.x, y: s.y, w: s.w, ink })
    },
};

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

/// Text in cells of 8 pixels for a program whose windows are laid out in
/// columns; the font is read the first time only.
pub fn cells(dir: Handle, on: bool) {
    if on && book().is_some() {
        crate::set_smooth(Some(&LETTERS));
    } else if on {
        start(dir, CELL, 0, true);
    } else {
        crate::set_smooth(None);
    }
}

/// Letters come from `file` on BOOT: (through `dir`) from now on, `quarter`
/// quarters of a pixel high (0 with `cell`: as the cell asks). False: the
/// 8x16 font stays.
pub fn start(dir: Handle, file: &str, quarter: u32, cell: bool) -> bool {
    crate::set_smooth(None);
    let Ok(f) = neo_rt::open(dir, file) else { return false };
    let data = neo_rt::file_size(f).ok().and_then(|n| {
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
    let Some(data) = data else { return false };
    if book().is_none() {
        let b = memory(640 << 10).and_then(Book::new);
        // Safe: as in `book`.
        unsafe { *core::ptr::addr_of_mut!(BOOK) = b };
    }
    let there = book().is_some_and(|b| b.set(data, quarter * 16, cell));
    crate::set_smooth(there.then_some(&LETTERS));
    there
}
