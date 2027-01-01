//! The fonts a look comes with (step 1684): what the system writes in, the
//! names under the icons and the text in columns (Neo DOS). The person's
//! own choice goes before it, slot by slot. The font of documents is not
//! here: a letter must not get longer because the desk changed its look.
//!
//! Inspired by: Amiga Font Preferences (1985), KDE's font settings (FLOSS).

/// Numbers in `neo_gfx::smooth::FONTS` and `CELLS`, sizes in points.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fonts {
    pub system: u8,
    pub size: u8,
    pub icons: u8,
    pub icon_size: u8,
    pub columns: u8,
}

const fn set(system: u8, size: u8, icons: u8, icon_size: u8, columns: u8) -> Fonts {
    Fonts { system, size, icons, icon_size, columns }
}

/// Everything in the 8x16 pixel font.
pub const PIXEL: Fonts = set(0, 10, 0, 10, 0);
/// The same, heavier: as the screens of the Amiga wrote.
const BENCH: Fonts = set(4, 10, 4, 10, 4);

pub const fn of(look: u64) -> Fonts {
    match look {
        // High contrast, GEOS, Spectrum, SymbOS, Retro Window, GEM, MiNT;
        // First Desk, whose heavy font the desk puts in by itself.
        7 | 13 | 14 | 15 | 18 | 21 | 22 | 29 => PIXEL,
        // Workbench.
        10 => BENCH,
        // Ambient, AmigaOS 4, AROS: smooth, with the Amiga's letters in
        // Neo DOS.
        8 | 9 | 11 => set(2, 10, 2, 10, 4),
        // Soft Dock, Frost.
        19 | 20 => set(3, 10, 3, 9, 1),
        // Press Desk.
        23 => set(2, 10, 2, 10, 1),
        // Turbo Black, Night Cat: coders' letters.
        25 | 26 => set(3, 10, 3, 9, 2),
        _ => set(1, 10, 1, 10, 1),
    }
}
