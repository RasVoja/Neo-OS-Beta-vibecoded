//! Neo icons, step 225 (docs/LOOK-AND-KIT.md, K3): a 16-colour core
//! palette, a vector source for every icon, four sizes made from it
//! (16, 24, 32 and 48 pixels), a hover glow, and a high-contrast set.
//!
//! An icon is a short list of shapes on a 48 x 48 grid (rectangles,
//! discs, triangles and lines), each in one of the 16 palette colours.
//! Every size is drawn from the same list with 4 x 4 samples a pixel, so
//! the small sizes keep soft edges; nothing is a picture file, so the set
//! weighs a few kilobytes and a theme may recolour it. The high-contrast
//! set swaps the palette for black, white and yellow, as the
//! accessibility settings ask.
//!
//! Inspired by: MagicWB (Amiga, Roman Patzner, 1993, its 8-colour
//! palette), NewIcons (Amiga, 1997), the Tango icon palette (2005), Haiku's
//! HVIF vector icons (2006), Workbench 2.0 icons (1990).

use crate::Canvas;

/// The core palette (0xRRGGBB): MagicWB's greys and blue, and eight more.
pub const PALETTE: [u32; 16] = [
    0x000000, // 0 black (outline)
    0x959595, // 1 grey (MagicWB)
    0xFFFFFF, // 2 white
    0x3B67A2, // 3 blue (MagicWB)
    0x7B7B7B, // 4 dark grey
    0xAFAFAF, // 5 light grey
    0xAA907C, // 6 beige (MagicWB)
    0xFFA997, // 7 pink (MagicWB)
    0xC86F00, // 8 amber (Neo)
    0x0D6F78, // 9 teal (Neo Silver accent)
    0x2E8B3A, // 10 green
    0xC0302A, // 11 red
    0xE8C547, // 12 yellow
    0x6B4A2B, // 13 brown (Dijana)
    0x9FC6E8, // 14 sky
    0x3A3A50, // 15 slate
];

/// The high-contrast palette: each colour becomes black, white or yellow.
pub const HIGH_CONTRAST: [u32; 16] = [
    0x000000, 0xFFFFFF, 0xFFFFFF, 0xFFFF00, 0x000000, 0xFFFFFF, 0xFFFFFF, 0xFFFF00, 0xFFFF00, 0xFFFF00, 0xFFFF00,
    0xFFFF00, 0xFFFF00, 0x000000, 0xFFFFFF, 0x000000,
];

/// One shape on the 48 x 48 grid, with its palette colour.
#[derive(Clone, Copy)]
pub enum Shape {
    Rect(i32, i32, i32, i32, u8),
    Disc(i32, i32, i32, u8),
    Tri([(i32, i32); 3], u8),
    /// From, to, thickness.
    Line((i32, i32), (i32, i32), i32, u8),
}

/// An icon: its names and its shapes, drawn in order.
pub struct Icon {
    pub sr: &'static str,
    pub en: &'static str,
    pub shapes: &'static [Shape],
}

use Shape::*;

/// The first set: what the desk, the Bar and Help show most.
pub const SET: [Icon; 8] = [
    Icon {
        sr: "Disk",
        en: "Disk",
        shapes: &[
            Rect(6, 12, 36, 26, 0),
            Rect(7, 13, 34, 24, 5),
            Rect(10, 30, 28, 5, 4),
            Rect(33, 31, 3, 3, 10),
            Rect(10, 15, 28, 12, 1),
        ],
    },
    Icon {
        sr: "Fioka",
        en: "Drawer",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
        ],
    },
    Icon {
        sr: "Dokument",
        en: "Document",
        shapes: &[
            Rect(10, 4, 28, 40, 0),
            Rect(11, 5, 26, 38, 2),
            Tri([(29, 5), (37, 5), (37, 13)], 1),
            Rect(15, 16, 18, 2, 4),
            Rect(15, 22, 18, 2, 4),
            Rect(15, 28, 18, 2, 4),
            Rect(15, 34, 12, 2, 4),
        ],
    },
    Icon {
        sr: "Neo DOS",
        en: "Neo DOS",
        shapes: &[
            Rect(4, 8, 40, 32, 0),
            Rect(5, 13, 38, 26, 15),
            Rect(5, 9, 38, 4, 3),
            Line((10, 19), (16, 24), 2, 10),
            Line((16, 24), (10, 29), 2, 10),
            Rect(19, 28, 10, 2, 10),
        ],
    },
    Icon {
        sr: "Pomoć",
        en: "Help",
        shapes: &[
            Disc(24, 24, 20, 0),
            Disc(24, 24, 18, 12),
            Line((17, 17), (24, 12), 3, 0),
            Line((24, 12), (31, 17), 3, 0),
            Line((31, 17), (24, 26), 3, 0),
            Rect(22, 26, 4, 5, 0),
            Rect(22, 34, 4, 4, 0),
        ],
    },
    Icon {
        sr: "Merač",
        en: "Meter",
        shapes: &[
            Rect(4, 6, 40, 36, 0),
            Rect(5, 7, 38, 34, 2),
            Rect(9, 28, 6, 10, 9),
            Rect(18, 20, 6, 18, 9),
            Rect(27, 13, 6, 25, 8),
            Rect(36, 24, 4, 14, 9),
        ],
    },
    Icon {
        sr: "Korpa",
        en: "Bin",
        shapes: &[
            Rect(12, 14, 24, 28, 0),
            Rect(13, 15, 22, 26, 1),
            Rect(8, 9, 32, 5, 0),
            Rect(20, 5, 8, 4, 0),
            Rect(17, 18, 2, 20, 4),
            Rect(23, 18, 2, 20, 4),
            Rect(29, 18, 2, 20, 4),
        ],
    },
    Icon {
        sr: "Podešavanja",
        en: "Settings",
        shapes: &[
            Disc(24, 24, 17, 0),
            Disc(24, 24, 15, 5),
            Rect(21, 3, 6, 9, 0),
            Rect(21, 36, 6, 9, 0),
            Rect(3, 21, 9, 6, 0),
            Rect(36, 21, 9, 6, 0),
            Disc(24, 24, 6, 0),
            Disc(24, 24, 4, 2),
        ],
    },
];

/// The four sizes every icon comes in.
pub const SIZES: [i32; 4] = [16, 24, 32, 48];

fn inside(shape: &Shape, x: i32, y: i32) -> bool {
    // x, y in 1/16 of a grid unit (the sample's centre).
    match *shape {
        Rect(rx, ry, w, h, _) => x >= rx * 16 && x < (rx + w) * 16 && y >= ry * 16 && y < (ry + h) * 16,
        Disc(cx, cy, r, _) => {
            let (dx, dy) = ((x - cx * 16) as i64, (y - cy * 16) as i64);
            dx * dx + dy * dy <= (r as i64 * 16) * (r as i64 * 16)
        }
        Tri(p, _) => {
            let s = |a: (i32, i32), b: (i32, i32)| {
                ((b.0 - a.0) * 16) as i64 * (y - a.1 * 16) as i64 - ((b.1 - a.1) * 16) as i64 * (x - a.0 * 16) as i64
            };
            let (d1, d2, d3) = (s(p[0], p[1]), s(p[1], p[2]), s(p[2], p[0]));
            let neg = d1 < 0 || d2 < 0 || d3 < 0;
            let pos = d1 > 0 || d2 > 0 || d3 > 0;
            !(neg && pos)
        }
        Line(a, b, t, _) => {
            // Distance from the segment, squared, against (t/2)^2.
            let (ax, ay, bx, by) = (a.0 as i64 * 16, a.1 as i64 * 16, b.0 as i64 * 16, b.1 as i64 * 16);
            let (px, py) = (x as i64, y as i64);
            let (vx, vy) = (bx - ax, by - ay);
            let len2 = (vx * vx + vy * vy).max(1);
            let k = ((px - ax) * vx + (py - ay) * vy).clamp(0, len2);
            let (qx, qy) = (ax + vx * k / len2, ay + vy * k / len2);
            let (dx, dy) = (px - qx, py - qy);
            let half = t as i64 * 8;
            dx * dx + dy * dy <= half * half
        }
    }
}

fn colour_of(shape: &Shape) -> u8 {
    match *shape {
        Rect(.., c) | Disc(.., c) | Tri(_, c) | Line(.., c) => c,
    }
}

/// Renders `icon` at `size` pixels into `out` (`size * size` pixels,
/// 0xAARRGGBB, alpha 0 where nothing is), in `palette`. Returns how many
/// pixels are not fully clear.
pub fn render(icon: &Icon, size: i32, palette: &[u32; 16], out: &mut [u32]) -> usize {
    let mut used = 0;
    for py in 0..size {
        for px in 0..size {
            let (mut r, mut g, mut b, mut hits) = (0u32, 0u32, 0u32, 0u32);
            for sy in 0..4 {
                for sx in 0..4 {
                    // The sample's centre on the grid, in 1/16 units.
                    let gx = ((px * 4 + sx) * 2 + 1) * 48 * 16 / (size * 8);
                    let gy = ((py * 4 + sy) * 2 + 1) * 48 * 16 / (size * 8);
                    if let Some(s) = icon.shapes.iter().rev().find(|s| inside(s, gx, gy)) {
                        let c = palette[colour_of(s) as usize & 15];
                        r += c >> 16 & 255;
                        g += c >> 8 & 255;
                        b += c & 255;
                        hits += 1;
                    }
                }
            }
            let v = if hits == 0 {
                0
            } else {
                used += 1;
                let a = hits * 255 / 16;
                a << 24 | (r / hits) << 16 | (g / hits) << 8 | b / hits
            };
            if let Some(o) = out.get_mut((py * size + px) as usize) {
                *o = v;
            }
        }
    }
    used
}

/// Blends a rendered icon onto the canvas at `(x, y)`; with `glow` (the
/// pointer is over it), a soft ring in `glow_colour` first.
pub fn draw(c: &Canvas, x: i32, y: i32, size: i32, px: &[u32], glow: Option<u32>) {
    if let Some(g) = glow {
        for yy in -2..size + 2 {
            for xx in -2..size + 2 {
                // A pixel next to the icon but not in it.
                let solid = |a: i32, b: i32| {
                    (0..size).contains(&a) && (0..size).contains(&b) && px[(b * size + a) as usize] >> 24 > 64
                };
                if solid(xx, yy) {
                    continue;
                }
                if (-2..=2).any(|d| solid(xx + d, yy) || solid(xx, yy + d)) {
                    c.put(x + xx, y + yy, blend(c.get(x + xx, y + yy), g, 140));
                }
            }
        }
    }
    for yy in 0..size {
        for xx in 0..size {
            let v = px[(yy * size + xx) as usize];
            let a = v >> 24;
            if a == 0 {
                continue;
            }
            c.put(x + xx, y + yy, blend(c.get(x + xx, y + yy), v & 0xFF_FFFF, a));
        }
    }
}

/// `over` on `under`, `a` of 255.
pub fn blend(under: u32, over: u32, a: u32) -> u32 {
    let mix = |s: u32| ((under >> s & 255) * (255 - a) + (over >> s & 255) * a) / 255;
    mix(16) << 16 | mix(8) << 8 | mix(0)
}
