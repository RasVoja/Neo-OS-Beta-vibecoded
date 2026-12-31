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

/// The colour that cuts a hole: what is under it stays clear (the round
/// of the headphones' band, round 86).
pub const CLEAR: u8 = 255;

/// One shape on the 48 x 48 grid, with its palette colour (or `CLEAR`).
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

/// The base set (step 225's first eight, step 1436 the next 52): the
/// desk, the Bar and Help first, then drives, devices, file types and
/// drawers by purpose, then (round 86) SSD, network drive, more drawers,
/// more file types, the system's own programs and the devices on the
/// desk. The numbers stay: programs keep using them.
pub const SET: [Icon; 60] = [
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
    // Step 1436, second part (round 86): the next 26, to 60.
    // 34
    Icon {
        sr: "NVMe/SSD",
        en: "NVMe/SSD",
        shapes: &[
            Rect(2, 17, 44, 14, 0),
            Rect(3, 18, 42, 12, 9),
            Rect(7, 20, 10, 8, 15),
            Rect(20, 20, 10, 8, 15),
            Rect(34, 20, 1, 8, 12),
            Rect(37, 20, 1, 8, 12),
            Rect(40, 20, 1, 8, 12),
            Disc(5, 24, 1, 10),
        ],
    },
    // 35
    Icon {
        sr: "Mrežni disk",
        en: "Network drive",
        shapes: &[
            Rect(6, 6, 36, 22, 0),
            Rect(7, 7, 34, 20, 5),
            Rect(10, 20, 22, 4, 4),
            Rect(35, 21, 3, 3, 10),
            Rect(23, 28, 2, 8, 0),
            Rect(6, 36, 36, 3, 0),
            Disc(24, 38, 5, 0),
            Disc(24, 38, 3, 14),
        ],
    },
    // 36
    Icon {
        sr: "Video fioka",
        en: "Videos",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Rect(25, 25, 17, 13, 0),
            Rect(26, 26, 15, 11, 15),
            Tri([(31, 28), (31, 35), (37, 31)], 8),
        ],
    },
    // 37
    Icon {
        sr: "Preuzimanja",
        en: "Downloads",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Rect(30, 4, 8, 18, 0),
            Rect(31, 5, 6, 17, 9),
            Tri([(25, 21), (43, 21), (34, 32)], 0),
            Tri([(27, 22), (41, 22), (34, 30)], 9),
        ],
    },
    // 38
    Icon {
        sr: "Primljeno",
        en: "Received",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Rect(24, 25, 19, 13, 0),
            Rect(25, 26, 17, 11, 2),
            Line((25, 26), (33, 32), 2, 4),
            Line((33, 32), (41, 26), 2, 4),
        ],
    },
    // 39
    Icon {
        sr: "Igre",
        en: "Games",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 6),
            Rect(5, 15, 16, 4, 6),
            Rect(5, 23, 38, 1, 13),
            Rect(22, 26, 21, 11, 0),
            Rect(23, 27, 19, 9, 15),
            Rect(25, 30, 6, 2, 2),
            Rect(27, 28, 2, 6, 2),
            Disc(36, 30, 1, 11),
            Disc(39, 33, 1, 12),
        ],
    },
    // 40
    Icon {
        sr: "Sistem (SYS:)",
        en: "System (SYS:)",
        shapes: &[
            Rect(4, 14, 18, 6, 0),
            Rect(4, 18, 40, 22, 0),
            Rect(5, 19, 38, 20, 4),
            Rect(5, 15, 16, 4, 4),
            Rect(5, 23, 38, 1, 15),
            Disc(33, 31, 7, 0),
            Disc(33, 31, 5, 5),
            Disc(33, 31, 2, 0),
        ],
    },
    // 41
    Icon {
        sr: "Quill dokument",
        en: "Quill document",
        shapes: &[
            Rect(10, 4, 28, 40, 0),
            Rect(11, 5, 26, 38, 2),
            Tri([(29, 5), (37, 5), (37, 13)], 1),
            Rect(15, 18, 12, 2, 4),
            Rect(15, 24, 10, 2, 4),
            Rect(15, 30, 14, 2, 4),
            Tri([(44, 8), (28, 34), (33, 36)], 0),
            Tri([(43, 10), (30, 33), (33, 34)], 9),
            Line((30, 35), (27, 41), 2, 0),
        ],
    },
    // 42
    Icon {
        sr: "Markdown",
        en: "Markdown",
        shapes: &[
            Rect(4, 10, 40, 28, 0),
            Rect(5, 11, 38, 26, 2),
            Rect(9, 17, 3, 14, 15),
            Line((10, 17), (15, 24), 3, 15),
            Line((15, 24), (20, 17), 3, 15),
            Rect(19, 17, 3, 14, 15),
            Rect(32, 16, 3, 10, 9),
            Tri([(27, 25), (40, 25), (33, 32)], 9),
        ],
    },
    // 43
    Icon {
        sr: "HTML strana",
        en: "HTML page",
        shapes: &[
            Rect(10, 4, 28, 40, 0),
            Rect(11, 5, 26, 38, 2),
            Tri([(29, 5), (37, 5), (37, 13)], 1),
            Line((20, 18), (14, 24), 3, 8),
            Line((14, 24), (20, 30), 3, 8),
            Line((28, 18), (34, 24), 3, 8),
            Line((34, 24), (28, 30), 3, 8),
            Line((26, 16), (22, 32), 2, 9),
            Rect(15, 36, 18, 2, 4),
        ],
    },
    // 44
    Icon {
        sr: "E-knjiga",
        en: "E-book",
        shapes: &[
            Rect(4, 8, 40, 32, 0),
            Rect(5, 9, 18, 30, 2),
            Rect(25, 9, 18, 30, 2),
            Rect(23, 8, 2, 32, 13),
            Rect(8, 14, 12, 1, 4),
            Rect(8, 19, 12, 1, 4),
            Rect(8, 24, 10, 1, 4),
            Rect(28, 14, 12, 1, 4),
            Rect(28, 19, 12, 1, 4),
            Rect(28, 24, 9, 1, 4),
            Tri([(34, 8), (38, 8), (36, 18)], 11),
        ],
    },
    // 45
    Icon {
        sr: "Paket ikona",
        en: "Icon pack",
        shapes: &[
            Rect(4, 12, 40, 30, 0),
            Rect(5, 13, 38, 28, 6),
            Rect(5, 13, 38, 6, 13),
            Rect(9, 23, 9, 7, 3),
            Rect(20, 23, 9, 7, 8),
            Rect(31, 23, 9, 7, 10),
            Rect(9, 32, 9, 6, 11),
            Rect(20, 32, 9, 6, 12),
            Rect(31, 32, 9, 6, 9),
        ],
    },
    // 46
    Icon {
        sr: "Domar",
        en: "Caretaker",
        shapes: &[
            Rect(4, 8, 40, 32, 0),
            Rect(5, 9, 38, 30, 15),
            Line((9, 30), (16, 22), 2, 10),
            Line((16, 22), (22, 27), 2, 10),
            Line((22, 27), (30, 16), 2, 10),
            Line((30, 16), (39, 20), 2, 10),
            Line((34, 24), (40, 36), 4, 1),
            Disc(33, 23, 4, 1),
            Disc(33, 23, 2, 15),
        ],
    },
    // 47
    Icon {
        sr: "Riznica",
        en: "Treasury",
        shapes: &[
            Rect(4, 18, 40, 24, 0),
            Rect(5, 19, 38, 22, 13),
            Rect(4, 10, 40, 10, 0),
            Rect(5, 11, 38, 8, 8),
            Rect(5, 23, 38, 2, 12),
            Rect(20, 20, 8, 10, 0),
            Rect(21, 21, 6, 8, 12),
            Rect(23, 24, 2, 3, 0),
        ],
    },
    // 48
    Icon {
        sr: "Vremeplov",
        en: "Time Traveller",
        shapes: &[
            Disc(24, 24, 20, 0),
            Disc(24, 24, 18, 2),
            Rect(23, 10, 2, 15, 0),
            Line((24, 24), (33, 30), 2, 0),
            Disc(24, 24, 2, 11),
            Tri([(2, 16), (12, 14), (6, 24)], 9),
            Line((6, 30), (8, 18), 3, 9),
        ],
    },
    // 49
    Icon {
        sr: "Testerski sto",
        en: "Tester's desk",
        shapes: &[
            Rect(8, 6, 32, 38, 0),
            Rect(9, 7, 30, 36, 6),
            Rect(16, 3, 16, 7, 0),
            Rect(17, 4, 14, 5, 5),
            Rect(12, 14, 24, 26, 2),
            Line((14, 20), (16, 23), 2, 10),
            Line((16, 23), (20, 17), 2, 10),
            Rect(22, 19, 11, 2, 4),
            Line((14, 30), (16, 33), 2, 10),
            Line((16, 33), (20, 27), 2, 10),
            Rect(22, 29, 11, 2, 4),
        ],
    },
    // 50
    Icon {
        sr: "Pismo",
        en: "Mail",
        shapes: &[
            Rect(4, 10, 40, 28, 0),
            Rect(5, 11, 38, 26, 2),
            Line((5, 11), (24, 26), 3, 4),
            Line((24, 26), (43, 11), 3, 4),
            Rect(33, 14, 7, 8, 11),
        ],
    },
    // 51
    Icon {
        sr: "Putnik",
        en: "Voyager",
        shapes: &[
            Disc(24, 24, 20, 0),
            Disc(24, 24, 18, 14),
            Disc(24, 24, 12, 3),
            Tri([(24, 8), (20, 24), (28, 24)], 11),
            Tri([(24, 40), (20, 24), (28, 24)], 2),
            Disc(24, 24, 2, 0),
        ],
    },
    // 52
    Icon {
        sr: "Kalendar",
        en: "Calendar",
        shapes: &[
            Rect(6, 6, 36, 36, 0),
            Rect(7, 14, 34, 27, 2),
            Rect(7, 7, 34, 7, 11),
            Rect(13, 3, 3, 7, 0),
            Rect(32, 3, 3, 7, 0),
            Rect(11, 18, 5, 4, 4),
            Rect(19, 18, 5, 4, 4),
            Rect(27, 18, 5, 4, 4),
            Rect(11, 25, 5, 4, 4),
            Rect(19, 25, 5, 4, 11),
            Rect(27, 25, 5, 4, 4),
            Rect(11, 32, 5, 4, 4),
            Rect(19, 32, 5, 4, 4),
        ],
    },
    // 53
    Icon {
        sr: "Beleške",
        en: "Notes",
        shapes: &[
            Rect(8, 6, 32, 36, 0),
            Rect(9, 7, 30, 34, 12),
            Rect(9, 7, 30, 5, 8),
            Rect(13, 17, 22, 1, 13),
            Rect(13, 23, 22, 1, 13),
            Rect(13, 29, 22, 1, 13),
            Rect(13, 35, 14, 1, 13),
        ],
    },
    // 54
    Icon {
        sr: "Gramofon",
        en: "Gramophone",
        shapes: &[
            Rect(3, 10, 42, 32, 0),
            Rect(4, 11, 40, 30, 13),
            Disc(21, 26, 13, 0),
            Disc(21, 26, 9, 15),
            Disc(21, 26, 3, 11),
            Line((40, 14), (34, 32), 2, 5),
            Disc(40, 14, 2, 5),
        ],
    },
    // 55
    Icon {
        sr: "Tastatura",
        en: "Keyboard",
        shapes: &[
            Rect(2, 14, 44, 22, 0),
            Rect(3, 15, 42, 20, 5),
            Rect(6, 18, 4, 4, 2),
            Rect(12, 18, 4, 4, 2),
            Rect(18, 18, 4, 4, 2),
            Rect(24, 18, 4, 4, 2),
            Rect(30, 18, 4, 4, 2),
            Rect(36, 18, 6, 4, 2),
            Rect(6, 24, 6, 4, 2),
            Rect(14, 24, 4, 4, 2),
            Rect(20, 24, 4, 4, 2),
            Rect(26, 24, 4, 4, 2),
            Rect(32, 24, 10, 4, 2),
            Rect(12, 30, 24, 3, 2),
        ],
    },
    // 56
    Icon {
        sr: "Miš",
        en: "Mouse",
        shapes: &[
            Disc(24, 20, 12, 0),
            Rect(12, 20, 24, 18, 0),
            Disc(24, 38, 12, 0),
            Disc(24, 20, 11, 5),
            Rect(13, 20, 22, 18, 5),
            Disc(24, 38, 11, 5),
            Rect(23, 9, 2, 14, 4),
            Rect(13, 22, 22, 1, 4),
            Line((24, 2), (24, 9), 2, 0),
        ],
    },
    // 57
    Icon {
        sr: "Ekran",
        en: "Screen",
        shapes: &[
            Rect(3, 5, 42, 30, 0),
            Rect(4, 6, 40, 28, 5),
            Rect(7, 9, 34, 22, 15),
            Rect(10, 12, 12, 2, 9),
            Rect(10, 17, 18, 2, 14),
            Rect(20, 35, 8, 6, 0),
            Rect(12, 40, 24, 4, 0),
            Rect(13, 41, 22, 2, 1),
        ],
    },
    // 58
    Icon {
        sr: "Slušalice",
        en: "Headphones",
        shapes: &[
            Disc(24, 24, 18, 0),
            Disc(24, 24, 14, CLEAR),
            Rect(4, 24, 40, 20, CLEAR),
            Rect(4, 26, 12, 16, 0),
            Rect(5, 27, 10, 14, 3),
            Rect(32, 26, 12, 16, 0),
            Rect(33, 27, 10, 14, 3),
            Disc(10, 34, 2, 9),
        ],
    },
    // 59
    Icon {
        sr: "Biblioteka (LIBS:)",
        en: "Library (LIBS:)",
        shapes: &[
            Rect(4, 6, 10, 36, 0),
            Rect(5, 7, 8, 34, 3),
            Rect(15, 10, 9, 32, 0),
            Rect(16, 11, 7, 30, 11),
            Rect(25, 4, 9, 38, 0),
            Rect(26, 5, 7, 36, 10),
            Line((36, 12), (44, 40), 9, 0),
            Line((36, 12), (44, 40), 7, 8),
            Rect(2, 41, 44, 3, 0),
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
                    if let Some(s) =
                        icon.shapes.iter().rev().find(|s| inside(s, gx, gy)).filter(|s| colour_of(s) != CLEAR)
                    {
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

// ------------------------------------------------ step 1437: a set per look

/// How a look's set is drawn over the same shapes (docs/ICON-SETS).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Light from above: the top of each icon a little brighter.
    Gradient,
    /// The palette as it is.
    Flat,
    /// Drawn at half size and doubled: square pixels, hard edges.
    Pixel,
    /// Dark bodies with bright edges.
    Neon,
}

/// One look's icon set: palette and style over the base set's shapes
/// (owner's rule, 26 December 2026: every look has its own set).
pub struct LookSet {
    /// The word `ICONS SET` takes.
    pub word: &'static str,
    pub sr: &'static str,
    pub en: &'static str,
    pub style: Style,
    pub palette: [u32; 16],
}

/// The sets of the 33 looks, by the look's number: the base set is look
/// 0's, high contrast keeps step 150's three colours, the eight-colour and
/// computer looks take their machines' own palettes.
pub static LOOK_SETS: [LookSet; 33] = [
    // 0
    LookSet {
        word: "retrofuture",
        sr: "Neo Retrofutura",
        en: "Neo Retrofuture",
        style: Style::Gradient,
        palette: [
            0x000000, 0x959595, 0xFFFFFF, 0x3B67A2, 0x7B7B7B, 0xAFAFAF, 0xAA907C, 0xFFA997, 0xC86F00, 0x0D6F78,
            0x2E8B3A, 0xC0302A, 0xE8C547, 0x6B4A2B, 0x9FC6E8, 0x3A3A50,
        ],
    },
    // 1
    LookSet {
        word: "ice",
        sr: "Led",
        en: "Ice",
        style: Style::Flat,
        palette: [
            0x1F4E79, 0xA7B8C4, 0xE2F2FF, 0x769ECB, 0x99A9B6, 0xB6C6D3, 0xB3B5B6, 0xE2C3C5, 0xC3A372, 0x5DA3B4,
            0x6FB292, 0xBF8089, 0xD5D299, 0x908E8A, 0xADD3F2, 0x75869E,
        ],
    },
    // 2
    LookSet {
        word: "roots",
        sr: "Koreni",
        en: "Roots",
        style: Style::Gradient,
        palette: [
            0x000000, 0x8C6A3F, 0xFFFFFF, 0x1F7A2E, 0x5A4024, 0xC9A66B, 0xA0522D, 0xFFA997, 0xC86F00, 0xD4A017,
            0x2E8B3A, 0xC0302A, 0xE8C547, 0x6B4A2B, 0xE8D08A, 0x3A3A50,
        ],
    },
    // 3
    LookSet {
        word: "ice8",
        sr: "Led 8",
        en: "ICE 8",
        style: Style::Pixel,
        palette: [
            0x000000, 0x7F7F7F, 0xFFFFFF, 0x1F4E79, 0x7F7F7F, 0xD0D0D0, 0x7F7F7F, 0xE8C547, 0xE8C547, 0x1F4E79,
            0xE8C547, 0x7F7F7F, 0xE8C547, 0x7F7F7F, 0xBFE3FF, 0x1F4E79,
        ],
    },
    // 4
    LookSet {
        word: "office",
        sr: "Siva kancelarija",
        en: "Grey Office",
        style: Style::Flat,
        palette: [
            0x000000, 0x808080, 0xFFFFFF, 0x008080, 0x808080, 0xC0C0C0, 0x808080, 0xC0C0C0, 0x808000, 0x008080,
            0x008000, 0xFF0000, 0xFFFF00, 0x808000, 0xC0C0C0, 0x000080,
        ],
    },
    // 5
    LookSet {
        word: "cleargrey",
        sr: "Čisto sivo",
        en: "Clear Grey",
        style: Style::Flat,
        palette: [
            0x000000, 0x959595, 0xFFFFFF, 0x606060, 0x7B7B7B, 0xAFAFAF, 0x959595, 0xC0C0C0, 0x7D7D7D, 0x0D6F78,
            0x666666, 0x5A5A5A, 0xC1C1C1, 0x505050, 0xBEBEBE, 0x3C3C3C,
        ],
    },
    // 6
    LookSet {
        word: "srbija",
        sr: "Srbija",
        en: "Serbia",
        style: Style::Gradient,
        palette: [
            0x000000, 0xB8AFA0, 0xFFFFFF, 0x0C4076, 0x7B7B7B, 0xDCD3C2, 0xE9DCC0, 0xFFA997, 0xC6363C, 0x0C4076,
            0x2E8B3A, 0xC6363C, 0xE8C547, 0x8B1E1E, 0x9FC6E8, 0x3A3A50,
        ],
    },
    // 7
    LookSet {
        word: "contrast",
        sr: "Visok kontrast",
        en: "High contrast",
        style: Style::Flat,
        palette: [
            0x000000, 0xFFFFFF, 0xFFFFFF, 0xFFFF00, 0x000000, 0xFFFFFF, 0xFFFFFF, 0xFFFF00, 0xFFFF00, 0xFFFF00,
            0xFFFF00, 0xFFFF00, 0xFFFF00, 0x000000, 0xFFFFFF, 0x000000,
        ],
    },
    // 8
    LookSet {
        word: "ambient",
        sr: "Ambient",
        en: "Ambient",
        style: Style::Gradient,
        palette: [
            0x000000, 0x9DA0A5, 0xEDF0F5, 0x5A7EAF, 0x8A8D92, 0xB1B4B9, 0xAD9D93, 0xEDAFA7, 0xC48436, 0x378490,
            0x509961, 0xBE5555, 0xDCC46B, 0x7E6856, 0xA5C5E4, 0x595C72,
        ],
    },
    // 9
    LookSet {
        word: "glow",
        sr: "Sjaj",
        en: "Glow",
        style: Style::Gradient,
        palette: [
            0x000000, 0x959595, 0xFFFFFF, 0x2D69B8, 0x7B7B7B, 0xAFAFAF, 0xB18E73, 0xFFA088, 0xE26900, 0x007885,
            0x1A972A, 0xE32119, 0xF5C61C, 0x74471D, 0x94C8F6, 0x393956,
        ],
    },
    // 10
    LookSet {
        word: "classic",
        sr: "Klasičnih 8 boja",
        en: "Classic 8 colours",
        style: Style::Pixel,
        palette: [
            0x000000, 0x959595, 0xFFFFFF, 0x3B67A2, 0x7B7B7B, 0xAFAFAF, 0xAA907C, 0xFFA997, 0xAA907C, 0x3B67A2,
            0x7B7B7B, 0x7B7B7B, 0xFFA997, 0x7B7B7B, 0xAFAFAF, 0x3B67A2,
        ],
    },
    // 11
    LookSet {
        word: "aros",
        sr: "AROS",
        en: "AROS",
        style: Style::Gradient,
        palette: [
            0x000000, 0x848E9A, 0xCFD8E4, 0x456EA3, 0x727C88, 0x97A0AC, 0x938A89, 0xCF9C9C, 0xA87332, 0x257386,
            0x3C875B, 0xA2474F, 0xBEB064, 0x675950, 0x8BB0D4, 0x454E6A,
        ],
    },
    // 12
    LookSet {
        word: "gold",
        sr: "Zlatni ormar",
        en: "Gold Cabinet",
        style: Style::Gradient,
        palette: [
            0x3A2410, 0xA7996E, 0xECDEB3, 0x6C7B76, 0x96885D, 0xB8AA7F, 0xB4965E, 0xECA66F, 0xC8800D, 0x4E805B,
            0x649333, 0xC35728, 0xDDB83B, 0x8B6829, 0xADB9A4, 0x6C5E41,
        ],
    },
    // 13
    LookSet {
        word: "geos",
        sr: "GEOS",
        en: "GEOS",
        style: Style::Pixel,
        palette: [
            0x000000, 0xFFFFFF, 0xFFFFFF, 0x000000, 0x000000, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0x000000, 0x000000,
            0xFFFFFF, 0x000000, 0xFFFFFF, 0x000000, 0xFFFFFF, 0x000000,
        ],
    },
    // 14
    LookSet {
        word: "spectrum",
        sr: "Spectrum",
        en: "Spectrum",
        style: Style::Pixel,
        palette: [
            0x000000, 0xD7D7D7, 0xFFFFFF, 0x0000D7, 0xD7D7D7, 0xD7D7D7, 0xD7D7D7, 0xD7D7D7, 0xD7D700, 0x00D7D7,
            0x00D700, 0xD70000, 0xD7D700, 0x000000, 0xD7D7D7, 0x000000,
        ],
    },
    // 15
    LookSet {
        word: "symbos",
        sr: "SymbOS",
        en: "SymbOS",
        style: Style::Pixel,
        palette: [
            0x000000, 0x808080, 0xFFFFFF, 0x008080, 0x808080, 0x808080, 0x808080, 0xFF8080, 0xFF8000, 0x008080,
            0x008000, 0xFF0000, 0xFFFF80, 0x808000, 0x80FFFF, 0x000080,
        ],
    },
    // 16
    LookSet {
        word: "office2000",
        sr: "Kancelarija 2000",
        en: "Grey Office 2000",
        style: Style::Gradient,
        palette: [
            0x000000, 0xA1A09F, 0xF6F5F4, 0x597CA9, 0x8C8C8A, 0xB6B5B4, 0xB29C8B, 0xF6B0A0, 0xCA8228, 0x348288,
            0x4F9856, 0xC45049, 0xE4C760, 0x80644A, 0xA9C8E1, 0x585868,
        ],
    },
    // 17
    LookSet {
        word: "glass",
        sr: "Staklo",
        en: "Glass",
        style: Style::Gradient,
        palette: [
            0x000000, 0xA9B2B6, 0xEEF6FB, 0x6E94BF, 0x98A1A5, 0xBAC2C7, 0xB6AEA6, 0xEEBFB7, 0xCA9955, 0x5099A3,
            0x66AB7B, 0xC57071, 0xDFD183, 0x8E8171, 0xAFD1EC, 0x6E7689,
        ],
    },
    // 18
    LookSet {
        word: "retrowindow",
        sr: "Retro prozor",
        en: "Retro Window",
        style: Style::Pixel,
        palette: [
            0x000000, 0x808080, 0xFFFFFF, 0x008080, 0x808080, 0xC0C0C0, 0x808080, 0xC0C0C0, 0x808000, 0x008080,
            0x008000, 0xFF0000, 0xFFFF00, 0x808000, 0xC0C0C0, 0x000080,
        ],
    },
    // 19
    LookSet {
        word: "softdock",
        sr: "Meki dok",
        en: "Soft Dock",
        style: Style::Gradient,
        palette: [
            0x000000, 0x9F9F9F, 0xFFFFFF, 0x4977B3, 0x888888, 0xB7B7B7, 0xB59A85, 0xFFAE9B, 0xD77A19, 0x1B818A,
            0x3A9B47, 0xD33E38, 0xEECA48, 0x7C5B3A, 0xA4CCEF, 0x4C4C63,
        ],
    },
    // 20
    LookSet {
        word: "frost",
        sr: "Inje",
        en: "Frost",
        style: Style::Gradient,
        palette: [
            0x355C7D, 0xBBBFC4, 0xF5FAFF, 0x89A6CB, 0xACB1B6, 0xC9CED3, 0xC6BDB6, 0xF5CAC5, 0xD7AA72, 0x70AAB4,
            0x82BA92, 0xD28889, 0xE8DA99, 0xA4968A, 0xC0DAF2, 0x898D9E,
        ],
    },
    // 21
    LookSet {
        word: "gem",
        sr: "GEM",
        en: "GEM",
        style: Style::Pixel,
        palette: [
            0x000000, 0xA0A0A0, 0xFFFFFF, 0xA0A0A0, 0xA0A0A0, 0xA0A0A0, 0xA0A0A0, 0xA0A0A0, 0xA0A0A0, 0x00A000,
            0x00A000, 0xA0A0A0, 0xA0A0A0, 0x000000, 0xA0A0A0, 0x000000,
        ],
    },
    // 22
    LookSet {
        word: "mint",
        sr: "MiNT",
        en: "MiNT",
        style: Style::Flat,
        palette: [
            0x000000, 0xAAAAAA, 0xFFFFFF, 0x555555, 0x555555, 0xAAAAAA, 0xAAAAAA, 0xAAAAAA, 0xFF5555, 0x555555,
            0x55FF55, 0xFF5555, 0xFFFF55, 0x555555, 0xAAAAAA, 0x000000,
        ],
    },
    // 23
    LookSet {
        word: "press",
        sr: "Štamparija",
        en: "Press Desk",
        style: Style::Flat,
        palette: [
            0x1A1A1A, 0x989284, 0xF2E8D0, 0x6B675E, 0x827D71, 0xAEA796, 0x989284, 0xBDB5A3, 0x847F73, 0x5F5C54,
            0x706C62, 0x66635A, 0xBEB6A4, 0x5E5B53, 0xBAB3A1, 0x4D4A45,
        ],
    },
    // 24
    LookSet {
        word: "lilac",
        sr: "Lila blok",
        en: "Lilac Pad",
        style: Style::Gradient,
        palette: [
            0x000000, 0xA19AAB, 0xE6DFF0, 0x677DB4, 0x908A9A, 0xB2ABBC, 0xAF979B, 0xE6A7AD, 0xC2824A, 0x498298,
            0x5E9470, 0xBD5966, 0xD7BA79, 0x866A66, 0xA8BAE1, 0x665F7E,
        ],
    },
    // 25
    LookSet {
        word: "turbo",
        sr: "Turbo crni",
        en: "Turbo Black",
        style: Style::Gradient,
        palette: [
            0x000000, 0x2A2A2A, 0xD8D8D8, 0xB01818, 0x1A1A1A, 0x5A5A5A, 0x3A3A3A, 0xFFA997, 0xC86F00, 0xC0C0C0,
            0x2E8B3A, 0xC0302A, 0xE8C547, 0x6B4A2B, 0x8A8A8A, 0x101010,
        ],
    },
    // 26
    LookSet {
        word: "nightcat",
        sr: "Noćna mačka",
        en: "Night Cat",
        style: Style::Flat,
        palette: [
            0xE02020, 0x202020, 0xE0E0E0, 0xD01010, 0x101010, 0x404040, 0x302020, 0xFFA997, 0xC86F00, 0xD01010,
            0x2E8B3A, 0xC0302A, 0xE8C547, 0x6B4A2B, 0x503030, 0x181818,
        ],
    },
    // 27
    LookSet {
        word: "starke",
        sr: "Jaka boja",
        en: "One strong colour",
        style: Style::Flat,
        palette: [
            0x000000, 0xD02040, 0xFFFFFF, 0xD02040, 0xD02040, 0xFFFFFF, 0xD02040, 0xFFFFFF, 0xD02040, 0xD02040,
            0xD02040, 0xD02040, 0xFFFFFF, 0xD02040, 0xFFFFFF, 0x000000,
        ],
    },
    // 28
    LookSet {
        word: "brightpane",
        sr: "Svetlo okno",
        en: "Bright Pane",
        style: Style::Flat,
        palette: [
            0x6A7A8A, 0xAAAAAA, 0xFFFFFF, 0x6285B4, 0x959595, 0xBFBFBF, 0xBBA696, 0xFFBAAB, 0xD38B33, 0x3D8B93,
            0x57A261, 0xCC5954, 0xECD06B, 0x886E55, 0xB2D1EC, 0x616173,
        ],
    },
    // 29
    LookSet {
        word: "firstdesk",
        sr: "Prvi sto",
        en: "First Desk",
        style: Style::Pixel,
        palette: [
            0x000000, 0x959595, 0xFFFFFF, 0x3B67A2, 0x7B7B7B, 0xAFAFAF, 0xAA907C, 0xFFA997, 0xAA907C, 0x3B67A2,
            0x7B7B7B, 0x7B7B7B, 0xFFA997, 0x7B7B7B, 0xAFAFAF, 0x3B67A2,
        ],
    },
    // 30
    LookSet {
        word: "candy",
        sr: "Ratluk",
        en: "Candy",
        style: Style::Gradient,
        palette: [
            0x7A5060, 0xBFBFBF, 0xFFFFFF, 0xF4A6C1, 0xAFAFAF, 0xCFCFCF, 0xCCBCB0, 0xFFCBC0, 0xDEA866, 0xA8D8A0,
            0x81B988, 0xD9827F, 0xF1DC90, 0xA6927F, 0xC5DCF1, 0x888896,
        ],
    },
    // 31
    LookSet {
        word: "neon",
        sr: "Noćni neon",
        en: "Night Neon",
        style: Style::Neon,
        palette: [
            0x00E5FF, 0x3A374A, 0x3A3060, 0x1F2A4E, 0x323042, 0x423F51, 0x413642, 0xFF2E97, 0xFF2E97, 0x00E5FF,
            0x39FF88, 0xFF2E97, 0xFFE45C, 0x2E212A, 0x3D4663, 0x1F1C35,
        ],
    },
    // 32
    LookSet {
        word: "kids",
        sr: "Dečji meki",
        en: "Kids Soft",
        style: Style::Gradient,
        palette: [
            0x000000, 0xA4A4A4, 0xFFFFFF, 0x4E7FC0, 0x8E8E8E, 0xBBBBBB, 0xBB9E88, 0xFFAF9B, 0xE28026, 0x268B95,
            0x3EA54B, 0xE2443D, 0xF4CE43, 0x876340, 0xA4D0F5, 0x56566E,
        ],
    },
];

/// The set a look uses (Neo Retrofuture for a look without one).
pub fn set_for_look(look: u64) -> &'static LookSet {
    LOOK_SETS.get(look as usize).unwrap_or(&LOOK_SETS[0])
}

/// The set whose word (or English or Serbian name) this is.
pub fn set_by_word(word: &str) -> Option<usize> {
    let w = word.trim();
    LOOK_SETS
        .iter()
        .position(|s| s.word.eq_ignore_ascii_case(w) || s.en.eq_ignore_ascii_case(w) || s.sr.eq_ignore_ascii_case(w))
}

/// Draws `icon` in a look's set: the set's palette, then its style.
/// Returns the pixels used, as `render` does.
pub fn render_set(icon: &Icon, size: i32, set: &LookSet, out: &mut [u32]) -> usize {
    let n = (size * size) as usize;
    if out.len() < n {
        return 0;
    }
    match set.style {
        Style::Pixel if size >= 16 => {
            // Half size, then each pixel doubled, alpha all or nothing.
            let half = size / 2;
            render(icon, half, &set.palette, &mut out[(n - (half * half) as usize)..n]);
            let base = n - (half * half) as usize;
            let mut used = 0;
            // Front to back: the half picture sits at the end and each
            // pixel reads from at or after itself, so nothing is read
            // after it is overwritten.
            for i in 0..n {
                let (x, y) = (i as i32 % size, i as i32 / size);
                let v = out[base + ((y / 2).min(half - 1) * half + (x / 2).min(half - 1)) as usize];
                out[i] = if v >> 24 >= 128 { 0xFF00_0000 | (v & 0xFF_FFFF) } else { 0 };
            }
            for v in out[..n].iter() {
                if *v != 0 {
                    used += 1;
                }
            }
            used
        }
        Style::Gradient => {
            let used = render(icon, size, &set.palette, out);
            for y in 0..size {
                // +12 % light at the top down to -6 % at the bottom.
                let lift = 12 - 18 * y / size.max(1);
                for x in 0..size {
                    let v = &mut out[(y * size + x) as usize];
                    if *v >> 24 != 0 {
                        *v = *v & 0xFF00_0000 | shade(*v & 0xFF_FFFF, lift);
                    }
                }
            }
            used
        }
        Style::Neon => {
            let used = render(icon, size, &set.palette, out);
            // Edge pixels (part covered) light up in the outline colour.
            let edge = set.palette[0];
            for v in out[..n].iter_mut() {
                let a = *v >> 24;
                if a > 0 && a < 200 {
                    *v = 0xFF00_0000 | edge;
                }
            }
            used
        }
        _ => render(icon, size, &set.palette, out),
    }
}

/// A colour lighter (positive) or darker by `pct` per cent.
fn shade(c: u32, pct: i32) -> u32 {
    let f = |s: u32| -> u32 {
        let v = (c >> s & 255) as i32;
        let w = if pct >= 0 { v + (255 - v) * pct / 100 } else { v + v * pct / 100 };
        w.clamp(0, 255) as u32
    };
    f(16) << 16 | f(8) << 8 | f(0)
}

// ------------------------------- round 86: a look's own icons and groups

/// The Microdrive cartridge of the QL looks (ICE and ICE 8).
const MICRODRIVE: &[Shape] = &[
    Rect(6, 10, 36, 28, 0),
    Rect(7, 11, 34, 26, 15),
    Rect(10, 14, 28, 10, 2),
    Rect(12, 17, 24, 2, 4),
    Rect(14, 28, 20, 9, 0),
    Rect(15, 29, 18, 8, 4),
    Rect(30, 11, 8, 3, 11),
];

/// A few icons a look draws its own way (docs/ICON-SETS, step 1437:
/// "palette + style + a few icons of its own per look"): the set's word,
/// the icon's number in `SET`, and the icon. Every other icon comes from
/// the base set in the look's palette and style.
pub static OWN: [(&str, usize, Icon); 9] = [
    // Roots: Music is a record in red, gold and green.
    (
        "roots",
        29,
        Icon {
            sr: "Muzika",
            en: "Music",
            shapes: &[
                Disc(24, 24, 21, 0),
                Disc(24, 24, 19, 15),
                Disc(24, 24, 15, 4),
                Disc(24, 24, 14, 15),
                Disc(24, 24, 8, 11),
                Rect(16, 21, 16, 3, 12),
                Rect(16, 24, 16, 4, 10),
                Disc(24, 24, 2, 0),
            ],
        },
    ),
    // Roots: Sound is a speaker box.
    (
        "roots",
        15,
        Icon {
            sr: "Zvuk",
            en: "Sound",
            shapes: &[
                Rect(10, 3, 28, 42, 0),
                Rect(11, 4, 26, 40, 13),
                Disc(24, 13, 6, 0),
                Disc(24, 13, 4, 4),
                Disc(24, 31, 10, 0),
                Disc(24, 31, 8, 4),
                Disc(24, 31, 3, 15),
                Rect(11, 42, 26, 2, 10),
            ],
        },
    ),
    // I love Serbia: the Bin is a woven basket.
    (
        "srbija",
        6,
        Icon {
            sr: "Pletena korpa",
            en: "Woven basket",
            shapes: &[
                Rect(8, 14, 32, 6, 0),
                Tri([(9, 18), (39, 18), (24, 45)], 0),
                Rect(12, 18, 24, 26, 0),
                Rect(13, 19, 22, 24, 13),
                Rect(9, 15, 30, 4, 6),
                Rect(13, 24, 22, 2, 6),
                Rect(13, 30, 22, 2, 6),
                Rect(13, 36, 22, 2, 6),
                Line((14, 14), (24, 4), 2, 13),
                Line((24, 4), (34, 14), 2, 13),
            ],
        },
    ),
    // I love Serbia: Documents has a kilim band.
    (
        "srbija",
        27,
        Icon {
            sr: "Dokumenti",
            en: "Documents",
            shapes: &[
                Rect(4, 14, 18, 6, 0),
                Rect(4, 18, 40, 22, 0),
                Rect(5, 19, 38, 20, 6),
                Rect(5, 15, 16, 4, 6),
                Rect(5, 26, 38, 7, 11),
                Tri([(5, 33), (11, 26), (17, 33)], 3),
                Tri([(17, 33), (23, 26), (29, 33)], 2),
                Tri([(29, 33), (35, 26), (41, 33)], 3),
            ],
        },
    ),
    // Spectrum: the disk is a cassette.
    (
        "spectrum",
        0,
        Icon {
            sr: "Kaseta",
            en: "Cassette",
            shapes: &[
                Rect(3, 10, 42, 28, 0),
                Rect(4, 11, 40, 26, 15),
                Rect(8, 14, 32, 12, 2),
                Rect(8, 14, 32, 3, 11),
                Rect(8, 17, 32, 2, 12),
                Rect(8, 19, 32, 2, 10),
                Disc(16, 23, 3, 0),
                Disc(32, 23, 3, 0),
                Rect(14, 30, 20, 7, 4),
            ],
        },
    ),
    // ICE: the disk is a Microdrive cartridge.
    ("ice", 0, Icon { sr: "Mikrodrajv", en: "Microdrive", shapes: MICRODRIVE }),
    ("ice8", 0, Icon { sr: "Mikrodrajv", en: "Microdrive", shapes: MICRODRIVE }),
    // Gold Cabinet: the disk is a gold game cartridge.
    (
        "gold",
        0,
        Icon {
            sr: "Kertridž",
            en: "Cartridge",
            shapes: &[
                Rect(8, 4, 32, 40, 0),
                Rect(9, 5, 30, 38, 12),
                Rect(13, 9, 22, 20, 15),
                Rect(15, 11, 18, 3, 8),
                Rect(15, 16, 12, 2, 5),
                Rect(12, 34, 24, 9, 8),
                Rect(14, 38, 2, 5, 0),
                Rect(19, 38, 2, 5, 0),
                Rect(24, 38, 2, 5, 0),
                Rect(29, 38, 2, 5, 0),
            ],
        },
    ),
    // Kids Soft: Help is a smiling face.
    (
        "kids",
        4,
        Icon {
            sr: "Pomoć",
            en: "Help",
            shapes: &[
                Disc(24, 24, 21, 0),
                Disc(24, 24, 19, 12),
                Disc(17, 19, 3, 0),
                Disc(31, 19, 3, 0),
                Disc(24, 29, 10, 0),
                Disc(24, 29, 8, 7),
                Rect(13, 18, 22, 11, 12),
                Disc(17, 19, 3, 0),
                Disc(31, 19, 3, 0),
            ],
        },
    ),
];

/// Icon `k` as `set` draws it: the look's own if it has one, otherwise
/// the base set's.
pub fn icon_in(set: &LookSet, k: usize) -> &'static Icon {
    OWN.iter().find(|o| o.1 == k && o.0.eq_ignore_ascii_case(set.word)).map_or(&SET[k.min(SET.len() - 1)], |o| &o.2)
}

/// Whether `set` draws icon `k` its own way.
pub fn has_own(set: &LookSet, k: usize) -> bool {
    OWN.iter().any(|o| o.1 == k && o.0.eq_ignore_ascii_case(set.word))
}

/// The four groups of the base set, for mixing sets (Prefs › Look ›
/// Icons › Advanced, `ICONS MIX`): the word, Serbian, English.
pub const GROUPS: [(&str, &str, &str); 4] = [
    ("drives", "diskovi i uređaji", "drives and devices"),
    ("drawers", "fioke", "drawers"),
    ("files", "vrste fajlova", "file types"),
    ("system", "sistem i programi", "system and programs"),
];

/// The group of icon `k` (0 drives and devices, 1 drawers, 2 file types,
/// 3 system and programs).
pub fn group_of(k: usize) -> usize {
    match k {
        0 | 8..=13 | 31..=35 | 55..=58 => 0,
        1 | 26..=29 | 36..=40 => 1,
        2 | 14..=25 | 41..=45 => 2,
        _ => 3,
    }
}

/// The group whose word (Serbian or English) this is.
pub fn group_by_word(w: &str) -> Option<usize> {
    let w = w.trim();
    GROUPS.iter().position(|g| {
        g.0.eq_ignore_ascii_case(w)
            || g.2.eq_ignore_ascii_case(w)
            || g.1.split(' ').next().is_some_and(|f| f.eq_ignore_ascii_case(w))
    })
}

/// The icon whose number or name (Serbian or English) this is.
pub fn icon_by_word(w: &str) -> Option<usize> {
    let w = w.trim();
    if let Ok(n) = w.parse::<usize>() {
        return (n < SET.len()).then_some(n);
    }
    SET.iter().position(|i| i.en.eq_ignore_ascii_case(w) || i.sr.eq_ignore_ascii_case(w))
}

/// The biggest size an icon is drawn at (the desk's slider, 16 to 96).
pub const MAX_SIZE: i32 = 96;
