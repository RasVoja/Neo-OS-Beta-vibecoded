#!/usr/bin/env python3
"""Makes user/neo-gfx/src/font_readable.rs: the readable 8x16 font (step
1507), drawn from Atkinson Hyperlegible Mono (Braille Institute, SIL OFL
1.1). It has no Cyrillic letters, so only the first characters of
font.rs are made (ASCII and Serbian Latin); the rest stay as they are.

    scripts/make-font-readable.py AtkinsonHyperlegibleMono[wght].ttf > user/neo-gfx/src/font_readable.rs
"""
import sys
from PIL import Image, ImageDraw, ImageFont

CHARS = "".join(chr(c) for c in range(32, 127)) + "čćžšđČĆŽŠĐ·"
UP = 16  # drawn this many times larger, then averaged
SIZE, WEIGHT, LEVEL, BASE = 13.4, 720, 128, 13
THIN = {"m": 480, "w": 520, "M": 560, "W": 520, "@": 420, "#": 480, "%": 480, "&": 560, "8": 640}
# At this size the marks of č and ć come out alike, so they are set by
# hand over the plain letter: two rows, and one free row under them.
CARON, ACUTE = (0x24, 0x18), (0x0C, 0x18)
MARKED = {"č": ("c", CARON), "ć": ("c", ACUTE), "ž": ("z", CARON), "š": ("s", CARON),
          "Č": ("C", CARON), "Ć": ("C", ACUTE), "Ž": ("Z", CARON), "Š": ("S", CARON)}
font = ImageFont.truetype(sys.argv[1], round(SIZE * UP))


# l by hand: its tail alone reads as a capital L this small, so it gets a
# serif at the top too, and a round tail.
HAND = {"l": [0, 0, 0, 0x38, 0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x1C, 0x0E, 0, 0, 0]}


def cut(big, dx, dy):
    """The letter moved by dx, dy big pixels, as 8x16 averages."""
    img = Image.new("L", (8 * UP, 16 * UP), 0)
    img.paste(big, (dx, dy))
    return img.resize((8, 16), Image.BOX).load()


rows = []
for ch in CHARS:
    plain, mark = MARKED.get(ch, (ch, None))
    font.set_variation_by_axes([THIN.get(plain, WEIGHT)])
    big = Image.new("L", (12 * UP, 20 * UP), 0)
    d = ImageDraw.Draw(big)
    l, t, r, b = d.textbbox((0, 0), plain, font=font, anchor="ls")
    d.text((-l + 2 * UP, BASE * UP), plain, font=font, fill=255, anchor="ls")
    # Hinting by hand: of the places within half a pixel of the middle,
    # the one where the letter's edges fall on whole pixels best.
    mid = (8 * UP - (r - l)) // 2 - 2 * UP
    best = None
    for dx in range(-UP // 2, UP // 2):
        px = cut(big, mid + dx, 0)
        grey = sum(min(px[x, y], 255 - px[x, y]) for x in range(8) for y in range(16))
        if best is None or (grey, abs(dx)) < best[:2]:
            best = (grey, abs(dx), px)
    px = best[2]
    row = [sum(1 << (7 - x) for x in range(8) if px[x, y] > LEVEL) for y in range(16)]
    if mark:
        top = next(y for y in range(16) if row[y])
        up = max(top - 3, 0)
        row[up], row[up + 1] = mark
    rows.append(HAND.get(ch, row))

print("//! The readable 8x16 font (step 1507), made by")
print("//! scripts/make-font-readable.py from Atkinson Hyperlegible Mono")
print("//! (Copyright 2020-2024 The Atkinson Hyperlegible Mono Project")
print("//! Authors, SIL Open Font License 1.1). Do not edit by hand.")
print()
print("/// The first characters of `font::CHARS`: ASCII and Serbian Latin.")
print("pub const GLYPHS: [[u8; 16]; %d] = [" % len(rows))
for r in rows:
    print("    [" + ", ".join("0x%02X" % v for v in r) + "],")
print("];")
