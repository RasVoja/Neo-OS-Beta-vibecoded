#!/usr/bin/env python3
"""Makes the residents' pixels (steps 621 to 624): the Mangalica piglet, the
Cat and the Chimpanzee, each in the same twelve frames as Dijana (idle 0-3,
sniff 4-7, sleep 8-11, 64 x 48) and a 28 x 21 head for the Bar and the
logo. All drawn here in code, by us; writes user/neo-gfx/src/residents.rs.
Run: python3 scripts/make-residents.py"""
import sys
from PIL import Image, ImageDraw

W, H = 64, 48

def piglet(d, f, pal):
    sleep = f >= 8
    sniff = 4 <= f < 8
    breathe = [0, 0, 1, 0][f % 4]
    dz = [0, 1, 2, 1][f % 4] if sniff else 0
    y0 = 14 + (6 if sleep else 0)
    # Legs.
    if not sleep:
        for x in (18, 26, 38, 46):
            d.rectangle([x, 38, x + 3, 45], fill=pal['leg'])
    # Body: curly wool.
    d.ellipse([12, y0 + breathe, 52, 42], fill=pal['wool'])
    for k in range(0, 40, 5):
        for j in range(0, 22, 5):
            x, y = 15 + k + (j % 2) * 2, y0 + 3 + j + breathe
            if (x - 32) ** 2 / 400 + (y - 30) ** 2 / 110 < 1:
                d.arc([x, y, x + 4, y + 4], 30, 300, fill=pal['curl'])
    # Head with snout, at the right.
    hx, hy = 44, y0 - 2 + dz + breathe
    d.ellipse([hx - 6, hy, hx + 12, hy + 16], fill=pal['wool'])
    d.ellipse([hx + 7, hy + 7 + dz // 2, hx + 16, hy + 14 + dz // 2], fill=pal['snout'])
    d.point([(hx + 10, hy + 10 + dz // 2), (hx + 13, hy + 10 + dz // 2)], fill=pal['dark'])
    d.polygon([(hx - 2, hy + 2), (hx + 2, hy - 4), (hx + 5, hy + 3)], fill=pal['curl'])
    if sleep:
        d.line([hx + 3, hy + 7, hx + 6, hy + 7], fill=pal['dark'])
        z = [0, 2, 4, 6][f % 4]
        d.line([hx + 4, hy - 6 - z, hx + 7, hy - 6 - z], fill=pal['dark'])
        d.line([hx + 7, hy - 6 - z, hx + 4, hy - 3 - z], fill=pal['dark'])
        d.line([hx + 4, hy - 3 - z, hx + 7, hy - 3 - z], fill=pal['dark'])
    else:
        d.rectangle([hx + 4, hy + 6, hx + 5, hy + 7], fill=pal['dark'])
    # Curly tail at the left, it wags.
    t = [0, 1, 0, -1][f % 4]
    d.arc([6, y0 + 6 + t, 14, y0 + 14 + t], 0, 330, fill=pal['curl'])

def cat(d, f, pal):
    sleep = f >= 8
    sniff = 4 <= f < 8
    breathe = [0, 0, 1, 0][f % 4]
    if sleep:
        # Curled up in a ball, the tail around.
        d.ellipse([14, 26 + breathe, 50, 46], fill=pal['fur'])
        for k in range(18, 48, 6):
            d.line([k, 28 + breathe, k - 2, 34 + breathe], fill=pal['stripe'])
        d.ellipse([38, 24, 54, 38], fill=pal['fur'])
        d.polygon([(40, 27), (42, 19), (46, 26)], fill=pal['fur'])
        d.polygon([(48, 26), (52, 19), (53, 28)], fill=pal['fur'])
        d.line([42, 32, 45, 32], fill=pal['dark'])
        d.line([48, 32, 51, 32], fill=pal['dark'])
        d.arc([10, 30, 34, 48], 90, 250, fill=pal['stripe'], width=3)
        z = [0, 2, 4, 6][f % 4]
        d.text((52, 10 - z), "z", fill=pal['dark'])
        return
    lean = [0, 1, 2, 1][f % 4] if sniff else 0
    # Sitting body.
    d.ellipse([20, 18 + breathe, 44, 46], fill=pal['fur'])
    d.ellipse([26, 28 + breathe, 38, 44], fill=pal['white'])
    for k in range(22, 44, 5):
        d.line([k, 20 + breathe, k + 1, 26 + breathe], fill=pal['stripe'])
    # Tail, swinging.
    t = [0, 2, 4, 2][f % 4]
    d.arc([6 + t, 22, 26 + t, 46], 120, 260, fill=pal['fur'], width=4)
    # Head.
    hx, hy = 32 + lean, 6 + breathe + lean
    d.ellipse([hx - 10, hy, hx + 10, hy + 16], fill=pal['fur'])
    d.polygon([(hx - 9, hy + 4), (hx - 7, hy - 5), (hx - 2, hy + 1)], fill=pal['fur'])
    d.polygon([(hx + 9, hy + 4), (hx + 7, hy - 5), (hx + 2, hy + 1)], fill=pal['fur'])
    d.point([(hx - 7, hy - 2), (hx + 7, hy - 2)], fill=pal['pink'])
    d.rectangle([hx - 6, hy + 6, hx - 4, hy + 8], fill=pal['eye'])
    d.rectangle([hx + 4, hy + 6, hx + 6, hy + 8], fill=pal['eye'])
    d.point([(hx - 5, hy + 7), (hx + 5, hy + 7)], fill=pal['dark'])
    d.ellipse([hx - 4, hy + 9, hx + 4, hy + 15], fill=pal['white'])
    d.point([(hx, hy + 10)], fill=pal['pink'])
    for s in (-1, 1):
        d.line([hx + 3 * s, hy + 12, hx + 11 * s, hy + 11], fill=pal['dark'])

def chimp(d, f, pal):
    sleep = f >= 8
    sniff = 4 <= f < 8
    breathe = [0, 0, 1, 0][f % 4]
    if sleep:
        d.ellipse([10, 30 + breathe, 50, 46], fill=pal['fur'])
        d.ellipse([40, 26, 58, 42], fill=pal['fur'])
        d.ellipse([44, 30, 56, 40], fill=pal['face'])
        d.line([46, 34, 49, 34], fill=pal['dark'])
        d.line([51, 34, 54, 34], fill=pal['dark'])
        d.rectangle([16, 40, 28, 42], fill=pal['tool'])
        z = [0, 2, 4, 6][f % 4]
        d.text((54, 12 - z), "z", fill=pal['dark'])
        return
    # Sitting, a wrench in the hand that goes up and down.
    d.ellipse([18, 20 + breathe, 46, 46], fill=pal['fur'])
    d.ellipse([24, 28 + breathe, 40, 44], fill=pal['belly'])
    lift = [0, 2, 4, 2][f % 4]
    d.line([44, 30, 52, 24 - lift], fill=pal['fur'], width=4)
    d.rectangle([50, 16 - lift, 53, 26 - lift], fill=pal['tool'])
    d.rectangle([48, 14 - lift, 55, 17 - lift], fill=pal['tool'])
    d.line([20, 30, 14, 40], fill=pal['fur'], width=4)
    look = [0, 1, 2, 1][f % 4] if sniff else 0
    hx, hy = 32 + look, 4 + breathe + look
    d.ellipse([hx - 16, hy + 4, hx - 8, hy + 12], fill=pal['face'])
    d.ellipse([hx + 8, hy + 4, hx + 16, hy + 12], fill=pal['face'])
    d.ellipse([hx - 11, hy, hx + 11, hy + 20], fill=pal['fur'])
    d.ellipse([hx - 8, hy + 4, hx + 8, hy + 19], fill=pal['face'])
    d.rectangle([hx - 5, hy + 7, hx - 3, hy + 9], fill=pal['dark'])
    d.rectangle([hx + 3, hy + 7, hx + 5, hy + 9], fill=pal['dark'])
    d.arc([hx - 5, hy + 11, hx + 5, hy + 17], 20, 160, fill=pal['dark'])

RESIDENTS = [
    ("PIGLET", "Mangalica piglet", piglet,
     dict(wool=0xF0E6D2, curl=0xB8A68A, snout=0xE8A0A0, dark=0x2A1E1A, leg=0x4A3A32)),
    ("CAT", "Cat", cat,
     dict(fur=0x8A8A92, stripe=0x55555C, white=0xF2F2F0, eye=0x6AC060, pink=0xE89AA0, dark=0x1E1E22)),
    ("CHIMP", "Chimpanzee", chimp,
     dict(fur=0x4A3020, face=0xD8B890, belly=0x7A5A40, tool=0xA8A8B0, dark=0x1A1210)),
]

def rgb(v):
    return ((v >> 16) & 255, (v >> 8) & 255, v & 255)

def frame_pixels(draw_fn, pal, f):
    img = Image.new("RGB", (W, H), (255, 0, 255))
    d = ImageDraw.Draw(img)
    rgbpal = {k: rgb(v) for k, v in pal.items()}
    draw_fn(d, f, rgbpal)
    order = list(pal.values())
    idx = {rgb(v): i + 1 for i, v in enumerate(order)}
    out = []
    for y in range(H):
        for x in range(W):
            out.append(idx.get(img.getpixel((x, y)), 0))
    return out

def head(frame0, w=W):
    # The head: the 28 x 21 block around the top right of the idle frame
    # with the most pixels.
    best, at = -1, (0, 0)
    for oy in range(0, H - 21 + 1, 1):
        for ox in range(0, W - 28 + 1, 2):
            n = sum(1 for y in range(21) for x in range(28) if frame0[(oy + y) * w + ox + x] and (oy + y) < 24)
            if n > best:
                best, at = n, (ox, oy)
    ox, oy = at
    return [frame0[(oy + y) * w + ox + x] for y in range(21) for x in range(28)]

def rows(values, width):
    return "\n".join("        " + ", ".join(str(v) for v in values[i:i + width]) + "," for i in range(0, len(values), width))

def main(out):
    src = ['//! The residents besides Dijana (steps 621 to 624): the Mangalica piglet,',
           '//! the Cat and the Chimpanzee, in the same twelve frames as Dijana (idle',
           '//! 0 to 3, sniff 4 to 7, sleep 8 to 11) and a head for the Bar and the',
           '//! logo. Made by scripts/make-residents.py; do not edit by hand. All drawn',
           '//! by us in code.', '',
           '/// One resident: its name, colours (index 0 is transparent), frames',
           '/// and head.',
           'pub struct Resident {',
           '    pub name: &\'static str,',
           '    pub palette: &\'static [u32],',
           '    pub frames: &\'static [[u8; 3072]; 12],',
           '    pub head: &\'static [u8; 588],',
           '}', '']
    for const, name, fn, pal in RESIDENTS:
        frames = [frame_pixels(fn, pal, f) for f in range(12)]
        hd = head(frames[0])
        src.append('#[rustfmt::skip]')
        src.append('static %s_PALETTE: [u32; %d] = [0, %s];' % (const, len(pal) + 1, ", ".join("0x%06X" % v for v in pal.values())))
        src.append('#[rustfmt::skip]')
        src.append('static %s_FRAMES: [[u8; 3072]; 12] = [' % const)
        for fr in frames:
            src.append('    [')
            src.append(rows(fr, W))
            src.append('    ],')
        src.append('];')
        src.append('#[rustfmt::skip]')
        src.append('static %s_HEAD: [u8; 588] = [' % const)
        src.append(rows(hd, 28))
        src.append('];')
        src.append('pub static %s: Resident = Resident { name: "%s", palette: &%s_PALETTE, frames: &%s_FRAMES, head: &%s_HEAD };' % (const, name, const, const, const))
        src.append('')
        # A picture sheet for the docs.
    open(out, "w").write("\n".join(src) + "\n")
    sheet = Image.new("RGB", (W * 12, H * 3), (240, 240, 240))
    for r, (const, name, fn, pal) in enumerate(RESIDENTS):
        for f in range(12):
            img = Image.new("RGB", (W, H), (240, 240, 240))
            d = ImageDraw.Draw(img)
            fn(d, f, {k: rgb(v) for k, v in pal.items()})
            sheet.paste(img, (f * W, r * H))
    return sheet

if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "user/neo-gfx/src/residents.rs"
    sheet = main(out)
    if len(sys.argv) > 2:
        sheet.resize((W * 12 * 2, H * 3 * 2), Image.NEAREST).save(sys.argv[2])
