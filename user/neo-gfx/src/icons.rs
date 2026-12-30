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
//! Inspired by: MagicWB (Amiga, Martin Huttenloher, 1993, its 8-colour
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

/// The base set (step 225's first eight, step 1436 the next 26): the
/// desk, the Bar and Help first, then drives, devices, file types and
/// drawers by purpose. The numbers stay: programs keep using them.
pub const SET: [Icon; 34] = [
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
    // 8
    Icon {
        sr: "USB stik",
        en: "USB stick",
        shapes: &[
            Rect(14, 4, 20, 10, 0),
            Rect(15, 5, 18, 8, 5),
            Rect(18, 7, 4, 3, 0),
            Rect(26, 7, 4, 3, 0),
            Rect(10, 13, 28, 32, 0),
            Rect(11, 14, 26, 30, 3),
            Rect(15, 18, 18, 8, 14),
            Disc(24, 36, 3, 9),
        ],
    },
    // 9
    Icon {
        sr: "CD/DVD",
        en: "CD/DVD",
        shapes: &[
            Disc(24, 24, 21, 0),
            Disc(24, 24, 20, 5),
            Disc(24, 24, 14, 14),
            Disc(24, 24, 6, 0),
            Disc(24, 24, 4, 2),
        ],
    },
    // 10
    Icon {
        sr: "RAM:",
        en: "RAM:",
        shapes: &[
            Rect(4, 12, 40, 22, 0),
            Rect(5, 13, 38, 20, 10),
            Rect(9, 17, 8, 12, 15),
            Rect(20, 17, 8, 12, 15),
            Rect(31, 17, 8, 12, 15),
            Rect(7, 34, 3, 6, 12),
            Rect(14, 34, 3, 6, 12),
            Rect(21, 34, 3, 6, 12),
            Rect(28, 34, 3, 6, 12),
            Rect(35, 34, 3, 6, 12),
        ],
    },
    // 11
    Icon {
        sr: "Mreža",
        en: "Network",
        shapes: &[
            Disc(24, 24, 17, 0),
            Disc(24, 24, 16, 14),
            Line((8, 24), (40, 24), 2, 3),
            Line((24, 8), (24, 40), 2, 3),
            Line((3, 33), (45, 15), 3, 8),
            Disc(41, 17, 4, 8),
        ],
    },
    // 12
    Icon {
        sr: "Disketa",
        en: "Floppy",
        shapes: &[
            Rect(6, 6, 36, 36, 0),
            Rect(7, 7, 34, 34, 3),
            Rect(14, 7, 18, 12, 5),
            Rect(26, 9, 4, 8, 0),
            Rect(11, 24, 26, 16, 2),
            Rect(14, 28, 20, 2, 4),
            Rect(14, 33, 16, 2, 4),
        ],
    },
    // 13
    Icon {
        sr: "Štampač",
        en: "Printer",
        shapes: &[
            Rect(12, 4, 24, 14, 0),
            Rect(13, 5, 22, 13, 2),
            Rect(4, 16, 40, 20, 0),
            Rect(5, 17, 38, 18, 5),
            Rect(12, 30, 24, 14, 0),
            Rect(13, 31, 22, 12, 2),
            Disc(38, 22, 2, 10),
        ],
    },
    // 14
    Icon {
        sr: "Slika",
        en: "Picture",
        shapes: &[
            Rect(4, 8, 40, 32, 0),
            Rect(5, 9, 38, 30, 14),
            Disc(34, 17, 4, 12),
            Tri([(5, 38), (19, 19), (32, 38)], 10),
            Tri([(22, 38), (32, 26), (43, 38)], 9),
        ],
    },
    // 15
    Icon {
        sr: "Zvuk",
        en: "Sound",
        shapes: &[
            Rect(4, 4, 40, 40, 0),
            Rect(5, 5, 38, 38, 7),
            Disc(15, 34, 6, 0),
            Disc(32, 31, 6, 0),
            Rect(18, 10, 3, 24, 0),
            Rect(35, 8, 3, 23, 0),
            Line((19, 11), (37, 8), 5, 0),
        ],
    },
    // 16
    Icon {
        sr: "Video",
        en: "Video",
        shapes: &[
            Rect(4, 8, 40, 32, 0),
            Rect(10, 9, 28, 30, 15),
            Rect(5, 11, 4, 4, 2),
            Rect(5, 19, 4, 4, 2),
            Rect(5, 27, 4, 4, 2),
            Rect(5, 35, 4, 3, 2),
            Rect(39, 11, 4, 4, 2),
            Rect(39, 19, 4, 4, 2),
            Rect(39, 27, 4, 4, 2),
            Rect(39, 35, 4, 3, 2),
            Tri([(19, 16), (19, 32), (31, 24)], 8),
        ],
    },
    // 17
    Icon {
        sr: "Arhiva",
        en: "Archive",
        shapes: &[
            Rect(6, 10, 36, 32, 0),
            Rect(7, 11, 34, 30, 6),
            Rect(4, 6, 40, 8, 0),
            Rect(5, 7, 38, 6, 13),
            Rect(22, 14, 4, 24, 0),
            Rect(22, 17, 4, 2, 12),
            Rect(22, 23, 4, 2, 12),
            Rect(22, 29, 4, 2, 12),
        ],
    },
    // 18
    Icon {
        sr: "Skripta",
        en: "Script",
        shapes: &[
            Rect(10, 4, 28, 40, 0),
            Rect(11, 5, 26, 38, 15),
            Line((15, 14), (21, 19), 2, 10),
            Line((21, 19), (15, 24), 2, 10),
            Rect(23, 23, 8, 2, 10),
            Rect(15, 30, 18, 2, 9),
            Rect(15, 35, 12, 2, 9),
        ],
    },
    // 19
    Icon {
        sr: "Neo BASIC",
        en: "Neo BASIC",
        shapes: &[
            Rect(4, 8, 40, 32, 0),
            Rect(5, 9, 38, 30, 3),
            Rect(10, 15, 6, 3, 12),
            Rect(19, 15, 18, 3, 2),
            Rect(10, 22, 6, 3, 12),
            Rect(19, 22, 14, 3, 2),
            Rect(10, 29, 6, 3, 12),
            Rect(19, 29, 16, 3, 2),
        ],
    },
    // 20
    Icon {
        sr: "Program",
        en: "Program",
        shapes: &[
            Rect(15, 18, 18, 20, 0),
            Rect(16, 19, 16, 18, 5),
            Tri([(24, 2), (14, 19), (34, 19)], 11),
            Tri([(15, 26), (5, 42), (15, 38)], 11),
            Tri([(33, 26), (43, 42), (33, 38)], 11),
            Disc(24, 26, 4, 14),
            Tri([(18, 38), (30, 38), (24, 47)], 8),
        ],
    },
    // 21
    Icon {
        sr: "Font",
        en: "Font",
        shapes: &[
            Rect(4, 4, 40, 40, 0),
            Rect(5, 5, 38, 38, 2),
            Line((12, 38), (24, 10), 4, 3),
            Line((24, 10), (36, 38), 4, 3),
            Rect(17, 27, 14, 3, 3),
        ],
    },
    // 22
    Icon {
        sr: "Izgled",
        en: "Look",
        shapes: &[
            Disc(24, 24, 20, 0),
            Disc(24, 24, 19, 6),
            Disc(15, 16, 4, 11),
            Disc(26, 12, 4, 12),
            Disc(35, 19, 4, 10),
            Disc(34, 31, 4, 3),
            Disc(18, 32, 5, 2),
        ],
    },
    // 23
    Icon {
        sr: "PDF",
        en: "PDF",
        shapes: &[
            Rect(10, 4, 28, 40, 0),
            Rect(11, 5, 26, 38, 2),
            Tri([(29, 5), (37, 5), (37, 13)], 1),
            Rect(11, 24, 26, 12, 11),
            Rect(15, 14, 18, 2, 4),
            Rect(15, 38, 14, 2, 4),
        ],
    },
    // 24
    Icon {
        sr: "Tabela",
        en: "Spreadsheet",
        shapes: &[
            Rect(6, 6, 36, 36, 0),
            Rect(7, 7, 34, 34, 2),
            Rect(7, 7, 34, 6, 10),
            Rect(18, 7, 1, 34, 4),
            Rect(29, 7, 1, 34, 4),
            Rect(7, 20, 34, 1, 4),
            Rect(7, 27, 34, 1, 4),
            Rect(7, 34, 34, 1, 4),
        ],
    },
    // 25
    Icon {
        sr: "Nepoznato",
        en: "Unknown",
        shapes: &[
            Rect(10, 4, 28, 40, 0),
            Rect(11, 5, 26, 38, 2),
            Tri([(29, 5), (37, 5), (37, 13)], 1),
            Line((19, 18), (24, 13), 3, 4),
            Line((24, 13), (29, 18), 3, 4),
            Line((29, 18), (24, 25), 3, 4),
            Rect(22, 25, 4, 4, 4),
            Rect(22, 32, 4, 4, 4),
        ],
    },
    // 26
    Icon {
        sr: "Otv. fioka",
        en: "Open drawer",
        shapes: &[
            Rect(4, 8, 40, 22, 0),
            Rect(5, 9, 38, 20, 6),
            Rect(10, 12, 14, 14, 2),
            Rect(26, 10, 12, 14, 2),
            Rect(2, 24, 44, 18, 0),
            Rect(3, 25, 42, 16, 13),
            Rect(18, 31, 12, 3, 12),
        ],
    },
    // 27
    Icon {
        sr: "Dokumenti",
        en: "Documents",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Rect(28, 24, 13, 15, 0),
            Rect(29, 25, 11, 13, 2),
            Rect(31, 29, 7, 1, 4),
            Rect(31, 33, 7, 1, 4),
        ],
    },
    // 28
    Icon {
        sr: "Slike",
        en: "Pictures",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Rect(25, 25, 17, 13, 0),
            Rect(26, 26, 15, 11, 14),
            Disc(37, 29, 2, 12),
            Tri([(26, 37), (31, 30), (36, 37)], 10),
        ],
    },
    // 29
    Icon {
        sr: "Muzika",
        en: "Music",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Disc(31, 34, 4, 0),
            Rect(34, 24, 2, 10, 0),
            Line((35, 25), (40, 28), 2, 0),
        ],
    },
    // 30
    Icon {
        sr: "Puna korpa",
        en: "Bin full",
        shapes: &[
            Rect(15, 1, 8, 11, 0),
            Rect(16, 2, 6, 9, 2),
            Rect(25, 2, 8, 10, 0),
            Rect(26, 3, 6, 8, 14),
            Rect(12, 14, 24, 28, 0),
            Rect(13, 15, 22, 26, 1),
            Rect(8, 9, 32, 5, 0),
            Rect(17, 18, 2, 20, 4),
            Rect(23, 18, 2, 20, 4),
            Rect(29, 18, 2, 20, 4),
        ],
    },
    // 31
    Icon {
        sr: "Telefon",
        en: "Phone",
        shapes: &[Rect(13, 2, 22, 44, 0), Rect(14, 3, 20, 42, 15), Rect(16, 7, 16, 30, 14), Disc(24, 41, 2, 5)],
    },
    // 32
    Icon {
        sr: "Kamera",
        en: "Camera",
        shapes: &[
            Rect(4, 14, 40, 26, 0),
            Rect(5, 15, 38, 24, 15),
            Rect(14, 9, 12, 6, 0),
            Disc(24, 27, 9, 0),
            Disc(24, 27, 7, 3),
            Disc(24, 27, 3, 14),
            Disc(37, 19, 2, 12),
        ],
    },
    // 33
    Icon {
        sr: "Slika diska",
        en: "Disk image",
        shapes: &[
            Disc(22, 22, 19, 0),
            Disc(22, 22, 18, 15),
            Disc(22, 22, 12, 4),
            Disc(22, 22, 5, 0),
            Disc(22, 22, 3, 5),
            Rect(28, 30, 18, 16, 0),
            Rect(29, 31, 16, 14, 8),
            Rect(32, 35, 10, 2, 2),
            Rect(32, 39, 10, 2, 2),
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
