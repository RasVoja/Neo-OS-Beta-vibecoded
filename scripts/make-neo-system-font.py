#!/usr/bin/env python3
"""Makes user/neo-gfx/src/font_system.rs: "Neo System" 0.1, the heavy 8x16
bitmap font of the First Desk look (step 1012, docs/CLASSIC-MAC.md), in
Serbian Latin, Serbian Cyrillic and English.

Neo's own font, drawn by rendering DejaVu Sans Bold at 12 px into the 8x16
cell with a hard threshold (heavy strokes, tight spacing, the feel of the
classic one-bit desks); wide letters (M, W, Ш, Љ ...) are squeezed into the
full cell. DejaVu Sans is under the Bitstream Vera licence with the DejaVu
changes in the public domain: modified versions may be made and shipped if
they do not carry the names "Bitstream", "Vera" or "DejaVu", so this one is
called "Neo System". No Apple font and no copy of one is used.

    scripts/make-neo-system-font.py /path/to/DejaVuSans-Bold.ttf > user/neo-gfx/src/font_system.rs

The characters are the same, in the same order, as user/neo-gfx/src/font.rs
(scripts/make-font.py), so one index serves both fonts.
"""
import sys
from PIL import Image, ImageDraw, ImageFont

CYRILLIC = "АБВГДЂЕЖЗИЈКЛЉМНЊОПРСТЋУФХЦЧЏШЅабвгдђежзијклљмнњопрстћуфхцчџшѕ"
CHARS = "".join(chr(c) for c in range(32, 127)) + "čćžšđČĆŽŠĐ·" + CYRILLIC + "›…–„”—€№°×©“‘’®™→"
BASELINE = 12  # the baseline row inside the 16-row cell
INK = 100      # threshold for a set pixel
SQUEEZE = 120  # threshold after squeezing a wide letter

font = ImageFont.truetype(sys.argv[1], 12)
ascent, _ = font.getmetrics()
rows_out = []
for ch in CHARS:
    big = Image.new("L", (48, 48), 0)
    ImageDraw.Draw(big).text((10, 10 + BASELINE - ascent + 1), ch, font=font, fill=255)
    rows = [0] * 16
    box = big.getbbox()
    if box:
        left, _, right, _ = box
        cell = big.crop((left, 10, right, 26))
        w = right - left
        if w > 8:
            cell = cell.resize((8, 16), Image.BOX).point(lambda p: 255 if p > SQUEEZE else 0)
            w = 8
        x0 = (8 - w) // 2
        for y in range(16):
            rows[y] = sum(1 << (7 - (x0 + c)) for c in range(w) if cell.getpixel((c, y)) > INK)
    rows_out.append(rows)

print("//! \"Neo System\" 0.1: the heavy 8x16 bitmap font of the First Desk look,")
print("//! made by scripts/make-neo-system-font.py from DejaVu Sans Bold")
print("//! (Bitstream Vera licence; renamed as that licence asks). Do not edit by")
print("//! hand. Same characters, same order as `font::CHARS`.")
print()
print("/// One glyph per character of `font::CHARS`: 16 rows, bit 7 is the leftmost pixel.")
print("pub const GLYPHS: [[u8; 16]; %d] = [" % len(rows_out))
for r in rows_out:
    print("    [" + ", ".join("0x%02X" % v for v in r) + "],")
print("];")
