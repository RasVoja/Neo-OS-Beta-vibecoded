//! Colours that are easier to tell apart (step 1507), for people who see
//! red and green (protan, deutan) or blue and yellow (tritan) alike, and
//! shades of grey for a tired eye.
//!
//! What a colour-blind eye loses of a colour is worked out and put back
//! where that eye sees it: red and green move apart into blue and light,
//! blue and yellow into red and green. Greys stay grey (each row of a
//! table adds up to one), so text keeps its contrast.
//!
//! It works in two ways. `drawn` changes what programs draw (buttons,
//! lamps, bars, charts) and leaves pictures alone; `row` changes a whole
//! finished row of the screen, pictures and films too.
//!
//! Inspired by: "A Physiologically-based Model for Simulation of Color
//! Vision Deficiency" (Machado, Oliveira and Fernandes, 2009; the
//! numbers of the three eyes), the "daltonize" correction (Fidaner, Lin
//! and Ozguven, Stanford, 2005), Color Filters (iOS 10, 2016).

use core::sync::atomic::{AtomicU8, Ordering};

pub const OFF: u8 = 0;
pub const PROTAN: u8 = 1;
pub const DEUTAN: u8 = 2;
pub const TRITAN: u8 = 3;
pub const GREY: u8 = 4;

static DRAWN: AtomicU8 = AtomicU8::new(OFF);

/// How this program's drawn colours change (the desk says, `EVENT_LOOK`).
pub fn set(kind: u8) {
    DRAWN.store(if kind > GREY { OFF } else { kind }, Ordering::Relaxed);
}
pub fn kind() -> u8 {
    DRAWN.load(Ordering::Relaxed)
}

/// Rows for red, green and blue, in 256ths.
type Table = [[i32; 3]; 3];
const FIX: [Table; 4] = [
    [[256, 0, 0], [123, 122, 11], [153, -176, 279]],
    [[256, 0, 0], [42, 185, 29], [116, -165, 305]],
    [[189, -104, 171], [19, 150, 87], [0, 0, 256]],
    [[54, 183, 19]; 3],
];

fn through(t: &Table, c: u32) -> u32 {
    let (r, g, b) = ((c >> 16 & 0xFF) as i32, (c >> 8 & 0xFF) as i32, (c & 0xFF) as i32);
    let ch = |k: &[i32; 3]| ((k[0] * r + k[1] * g + k[2] * b) / 256).clamp(0, 255) as u32;
    ch(&t[0]) << 16 | ch(&t[1]) << 8 | ch(&t[2])
}

/// One colour for the eye `kind`.
pub fn shift(kind: u8, c: u32) -> u32 {
    match kind {
        PROTAN..=GREY => through(&FIX[kind as usize - 1], c),
        _ => c,
    }
}

/// A colour this program draws with.
pub fn drawn(c: u32) -> u32 {
    shift(kind(), c)
}

/// A finished row of the screen. Neighbours are often the same colour, so
/// the last answer is kept.
pub fn row(kind: u8, px: &mut [u32]) {
    let Some(t) = (kind as usize).checked_sub(1).and_then(|k| FIX.get(k)) else { return };
    let mut last = (0, 0);
    for p in px {
        let c = *p & 0xFF_FFFF;
        if c != last.0 {
            last = (c, through(t, c));
        }
        *p = last.1;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    /// What each eye sees (Machado and others, full strength), in 256ths.
    const SEEN: [Table; 3] = [
        [[39, 269, -52], [29, 202, 25], [-1, -12, 269]],
        [[94, 220, -58], [72, 172, 12], [-3, 11, 248]],
        [[322, -20, -46], [-20, 238, 38], [1, 177, 78]],
    ];
    fn apart(a: u32, b: u32) -> i32 {
        (0..3).map(|k| ((a >> (8 * k) & 0xFF) as i32 - (b >> (8 * k) & 0xFF) as i32).pow(2)).sum::<i32>().isqrt()
    }

    #[test]
    fn colours_that_look_alike_move_apart() {
        // Red and green, green and yellow; blue and teal, yellow and pink.
        for (kind, pairs) in [
            (PROTAN, [(0xC03030, 0x30A050), (0xE080A0, 0x0F6F78)]),
            (DEUTAN, [(0xC03030, 0x30A050), (0x30A050, 0xE080A0)]),
            (TRITAN, [(0x2F6FC0, 0x0F6F78), (0xD8A820, 0xE080A0)]),
        ] {
            let eye = &SEEN[kind as usize - 1];
            for (a, b) in pairs {
                let before = apart(through(eye, a), through(eye, b));
                let after = apart(through(eye, shift(kind, a)), through(eye, shift(kind, b)));
                std::println!("{kind}: {a:06X} {b:06X}: {before} -> {after}");
                assert!(after > before, "{kind}: {a:06X} {b:06X}: {before} -> {after}");
            }
        }
    }

    #[test]
    fn greys_stay_and_rows_match() {
        for kind in OFF..=GREY {
            for v in 0..=255u32 {
                assert_eq!(shift(kind, v * 0x01_0101), v * 0x01_0101);
            }
            let mut px = [0x123456, 0x123456, 0xC03030, 0, 0xFFFFFF, 0xC03030];
            let want = px.map(|c| shift(kind, c));
            row(kind, &mut px);
            assert_eq!(px, want);
        }
    }
}
