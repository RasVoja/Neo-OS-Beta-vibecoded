#!/usr/bin/env python3
"""Makes user/neo-gfx/src/dijana_roots.rs: Dijana Roots (step 384,
docs/RASTA-THEME.md), our own variant of Dijana for the Roots look: a
knitted red, gold and green cap, round sunglasses and headphones around
her neck. It is one small overlay drawn over her normal frames, moved with
her head in each frame (the offsets are found here by matching her head
against the first idle frame), so every animation keeps working.

    scripts/make-dijana-roots.py > user/neo-gfx/src/dijana_roots.rs

It also writes assets/dijana/pixel/dijana-roots-sheet.png and its x4
copy, for the docs. Drawn by us; not after any real artist, and not DJ
Nick's Running Snake (that is a separate guest resident).
"""
import os
import sys
from PIL import Image

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
pixel = os.path.join(root, "assets", "dijana", "pixel")
sheet = Image.open(os.path.join(pixel, "dijana-sheet.png")).convert("RGBA")
W, H, COLS, N = 64, 48, 4, 12

# The overlay, in the first idle frame's pixels, from (OX, OY).
OX, OY = 40, 3
COLOURS = {
    "k": 0x2B1A12,  # outline, as Dijana's own
    "r": 0xC8102E,  # Roots red
    "g": 0xF2B705,  # Roots gold
    "G": 0x1E8C3A,  # Roots green
    "b": 0x141414,  # vinyl black (lenses, the cup)
    "w": 0xF4E9D2,  # sand (a glint on the lens)
}
# fmt: off
ART = [
    #         x = 40 ......................... 63
    "..........kkk...........",  # y 3  pompom
    ".........kgggk..........",  # y 4
    "..........kkk...........",  # y 5
    ".......kkrrrrkk.........",  # y 6  cap: red
    "......krrrrrrrrrk.......",  # y 7
    ".....kggggggggggggk.....",  # y 8  gold
    "....kgggggggggggggk.....",  # y 9
    "....kGGGGGGGGGGGGGGk....",  # y 10 green
    "....kGkGkGkGkGkGkGGk....",  # y 11 knitted brim
    "....kkkkkkkkkkkkkkkk....",  # y 12
    "........................",  # y 13
    ".....kk..kbbbk..kbk.....",  # y 14 sunglasses
    "........kbwbbbkkbbbk....",  # y 15
    ".........bbbbb..kbbk....",  # y 16
    ".........kbbbk...kk.....",  # y 17
    "........................",  # y 18
    "........................",  # y 19
    "........................",  # y 20
    "........................",  # y 21
    "........................",  # y 22
    "............kkkk........",  # y 23 headphones
    "........kkkkbrrbk.......",  # y 24
    "............bgrbk.......",  # y 25
    "............kkkk........",  # y 26
]
# fmt: on
OW = len(ART[0])
OH = len(ART)
assert all(len(r) == OW for r in ART)
keys = list(COLOURS)
overlay = [0 if c == "." else keys.index(c) + 1 for row in ART for c in row]


def frame(f):
    fx, fy = (f % COLS) * W, (f // COLS) * H
    return [[sheet.getpixel((fx + x, fy + y)) for x in range(W)] for y in range(H)]


frames = [frame(f) for f in range(N)]
# Her head in the first frame, to find it again in the others.
BOX = (44, 6, 64, 24)


def misses(f, dx, dy):
    s = 0
    for y in range(BOX[1], BOX[3]):
        for x in range(BOX[0], BOX[2]):
            a = frames[0][y][x]
            X, Y = x + dx, y + dy
            b = frames[f][Y][X] if 0 <= X < W and 0 <= Y < H else (0, 0, 0, 0)
            if (a[3] > 128) != (b[3] > 128) or (a[3] > 128 and a[:3] != b[:3]):
                s += 1
    return s


offsets = [min((misses(f, dx, dy), dx, dy) for dx in range(-6, 6) for dy in range(-2, 16))[1:] for f in range(N)]

# The sheet with the overlay, for the docs.
out = sheet.copy()
for f, (dx, dy) in enumerate(offsets):
    fx, fy = (f % COLS) * W, (f // COLS) * H
    for i, p in enumerate(overlay):
        if p:
            x, y = OX + dx + i % OW, OY + dy + i // OW
            if 0 <= x < W and 0 <= y < H:
                c = COLOURS[keys[p - 1]]
                out.putpixel((fx + x, fy + y), (c >> 16, c >> 8 & 255, c & 255, 255))
out.save(os.path.join(pixel, "dijana-roots-sheet.png"))
out.resize((out.width * 4, out.height * 4), Image.NEAREST).save(os.path.join(pixel, "dijana-roots-sheet-x4.png"))

p = sys.stdout.write
p("//! Dijana Roots (step 384, docs/RASTA-THEME.md): a knitted red, gold\n")
p("//! and green cap, round sunglasses and headphones, drawn over her normal\n")
p("//! frames in the Roots look. Made by scripts/make-dijana-roots.py. Do not\n")
p("//! edit by hand.\n\n")
p("/// Where the overlay's top left corner is in a frame, before the offset.\n")
p("pub const OX: i32 = %d;\npub const OY: i32 = %d;\n" % (OX, OY))
p("/// The overlay's size.\npub const W: i32 = %d;\npub const H: i32 = %d;\n\n" % (OW, OH))
p("/// Colours (0xRRGGBB); index 0 is transparent.\n#[rustfmt::skip]\n")
p("pub const PALETTE: [u32; %d] = [0, %s];\n\n" % (len(keys) + 1, ", ".join("0x%06X" % COLOURS[k] for k in keys)))
p("/// How far her head has moved in each frame (x, y), as `dijana::FRAMES`.\n#[rustfmt::skip]\n")
p("pub const OFFSET: [(i32, i32); %d] = [%s];\n\n" % (N, ", ".join("(%d, %d)" % o for o in offsets)))
p("/// The overlay, row after row, as palette indices.\n#[rustfmt::skip]\n")
p("pub static OVERLAY: [u8; %d] = [\n" % (OW * OH))
for i in range(0, len(overlay), OW):
    p("    " + ", ".join(str(v) for v in overlay[i:i + OW]) + ",\n")
p("];\n")
