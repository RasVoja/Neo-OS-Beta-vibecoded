//! High contrast in every program (steps 1500 and 1501): while the desk is
//! in a high-contrast look, the colours a program draws with are turned
//! into ones that are easy to tell apart, inside `Canvas`, so no program
//! has to know about it.
//!
//! - Dark (white on black): what is filled is black, or a deep shade of
//!   its colour; words and lines are white, or a light shade.
//! - Light (black on white): the other way round.
//!
//! The rule that holds for every pair of colours: whatever a word is drawn
//! with and whatever was filled under it, the contrast is at least 7 to 1
//! (WCAG AAA). Pictures (`put`, `sprite`, `blit`) stay as they are.
//!
//! Inspired by: High Contrast Black (Windows 95 Plus!, 1995), forced
//! colours on the web (CSS `forced-colors`, 2020).

use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

pub const OFF: u8 = 0;
pub const LIGHT: u8 = 1;
pub const DARK: u8 = 2;

static MODE: AtomicU8 = AtomicU8::new(OFF);
static OWN: AtomicBool = AtomicBool::new(false);

/// Sets this program's contrast (the desk says which, `EVENT_LOOK`).
pub fn set(mode: u8) {
    MODE.store(if mode > DARK { OFF } else { mode }, Ordering::Relaxed);
}

/// A game or a picture keeps its own colours whatever the desk says.
pub fn keep_own() {
    OWN.store(true, Ordering::Relaxed);
}

pub fn mode() -> u8 {
    if OWN.load(Ordering::Relaxed) {
        return OFF;
    }
    MODE.load(Ordering::Relaxed)
}

/// Fills are at most this light in the dark mode, and at least the other
/// in the light one (relative luminance, 0 to 10 000); words the opposite.
const DEEP: u32 = 480;
const BRIGHT: u32 = 6_600;

/// Relative luminance (WCAG 2) in 10 000ths, a channel's curve by a table
/// of 17 points.
pub fn luminance(c: u32) -> u32 {
    const CURVE: [u32; 17] =
        [0, 52, 144, 296, 513, 802, 1170, 1620, 2159, 2789, 3515, 4342, 5271, 6308, 7454, 8714, 10_140];
    let ch = |v: u32| {
        let (i, f) = ((v >> 4) as usize, v & 15);
        CURVE[i] + (CURVE[i + 1] - CURVE[i]) * f / 16
    };
    ((ch(c >> 16 & 0xFF) * 2126 + ch(c >> 8 & 0xFF) * 7152 + ch(c & 0xFF) * 722) / 10_000).min(10_000)
}

fn mix(a: u32, b: u32, t: u32) -> u32 {
    let ch = |s: u32| (((a >> s & 0xFF) * (16 - t) + (b >> s & 0xFF) * t) / 16) << s;
    ch(16) | ch(8) | ch(0)
}

/// Toward black until it is deep, or toward white until it is bright.
fn deep(c: u32) -> u32 {
    (0..=16).map(|t| mix(c, 0, t)).find(|&c| luminance(c) <= DEEP).unwrap_or(0)
}
fn bright(c: u32) -> u32 {
    (0..=16).map(|t| mix(c, 0xFF_FFFF, t)).find(|&c| luminance(c) >= BRIGHT).unwrap_or(0xFF_FFFF)
}

/// How far a colour is from grey, 0 to 255.
fn chroma(c: u32) -> u32 {
    let (r, g, b) = (c >> 16 & 0xFF, c >> 8 & 0xFF, c & 0xFF);
    r.max(g).max(b) - r.min(g).min(b)
}
fn vivid(c: u32) -> bool {
    chroma(c) >= 64
}
/// The same hue as strong as it goes.
fn full(c: u32) -> u32 {
    let (r, g, b) = (c >> 16 & 0xFF, c >> 8 & 0xFF, c & 0xFF);
    let (low, wide) = (r.min(g).min(b), chroma(c).max(1));
    ((r - low) * 255 / wide) << 16 | ((g - low) * 255 / wide) << 8 | ((b - low) * 255 / wide)
}

/// A row or a button of a colour of its own (the chosen one, most often):
/// the outline it gets, so that it is not told by a dark shade alone
/// (3 to 1 against the page, WCAG 1.4.11).
pub fn outline(c: u32, w: i32, h: i32) -> Option<u32> {
    let row = (14..=40).contains(&h) && w >= 40;
    match mode() {
        DARK if row && chroma(c) >= 20 => Some(bright(full(c))),
        LIGHT if row && chroma(c) >= 20 => Some(deep(full(c))),
        _ => None,
    }
}

/// The colour of a word, a frame or a drawn line.
pub fn ink(c: u32) -> u32 {
    match mode() {
        DARK if vivid(c) => bright(c),
        DARK => 0xFF_FFFF,
        LIGHT if vivid(c) => deep(c),
        LIGHT => 0,
        _ => crate::colours::drawn(c),
    }
}

/// The colour of a filled rectangle `w` x `h`.
pub fn fill(c: u32, w: i32, h: i32) -> u32 {
    let m = mode();
    if m == OFF {
        return crate::colours::drawn(c);
    }
    let least = w.min(h);
    if vivid(c) {
        // A bar, a lamp or a mark is seen by its colour; a row, a button
        // or a panel has words on it.
        let mark = least <= 12;
        return if (m == DARK) == mark { bright(c) } else { deep(c) };
    }
    // A pale row on a pale page: the chosen one.
    if chroma(c) >= 20 && (14..=40).contains(&h) {
        return if m == DARK { deep(full(c)) } else { bright(full(c)) };
    }
    // A thin grey rectangle is a line, unless it is as light as the paper.
    if least <= 3 && luminance(c) < 7_500 {
        return ink(c);
    }
    if m == DARK {
        0
    } else {
        0xFF_FFFF
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn ratio(a: u32, b: u32) -> f64 {
        let l = |c: u32| {
            let ch = |v: u32| {
                let v = v as f64 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch(c >> 16 & 0xFF) + 0.7152 * ch(c >> 8 & 0xFF) + 0.0722 * ch(c & 0xFF)
        };
        let (x, y) = (l(a), l(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Every word on every panel reaches 7 to 1, in both modes. One test,
    /// since the mode is one for the program.
    #[test]
    fn words_reach_seven_to_one() {
        for m in [DARK, LIGHT] {
            set(m);
            let step = [0u32, 0x22, 0x44, 0x66, 0x88, 0xAA, 0xCC, 0xEE, 0xFF];
            let mut all = std::vec::Vec::new();
            for r in step {
                for g in step {
                    for b in step {
                        all.push(r << 16 | g << 8 | b);
                    }
                }
            }
            let worst_ink = all.iter().map(|&c| ink(c));
            let fills: std::vec::Vec<u32> = all.iter().map(|&c| fill(c, 200, 20)).collect();
            for i in worst_ink {
                for &f in &fills {
                    assert!(ratio(i, f) >= 7.0, "mode {m}: {i:06X} on {f:06X}: {:.2}", ratio(i, f));
                }
            }
            // A bar stands out from the panel it is on.
            assert!(ratio(fill(0x0F6F78, 100, 8), fill(0xFBFAF6, 300, 40)) >= 3.0);
            // So does the chosen row, by its outline.
            assert!(ratio(outline(0xC8DAEE, 300, 16).unwrap(), fill(0xFBFAF6, 300, 40)) >= 3.0);
            assert_eq!(outline(0xFBFAF6, 300, 16), None);
            // A thin line shows, the paper's own colour does not.
            assert!(ratio(fill(0xC4CCD4, 100, 1), fill(0xFBFAF6, 300, 40)) >= 7.0);
        }
        set(OFF);
        assert_eq!((ink(0x123456), fill(0x123456, 9, 9)), (0x123456, 0x123456));
    }
}
