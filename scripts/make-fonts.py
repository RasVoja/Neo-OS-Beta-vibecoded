#!/usr/bin/env python3
"""The smaller cuts of the free fonts in system/fonts (step 1686).

  python3 scripts/make-fonts.py <folder with the originals> [<out>]

Kept of each font: Latin, Greek, Cyrillic (Noto's regular faces keep the
rare extensions, Vietnamese and IPA too), punctuation, arrows, fractions, currency. Left out:
the instructions for screens of 1995 (Neo does not run them) and every
OpenType feature but pairs (kern), ligatures (liga, not in fonts for code)
and the letters of a language (locl: Serbian italics), step 1687.

The originals: fonts of Google Fonts (github.com/google/fonts, folder ofl),
Liberation 2.1 (fonts-liberation) and DejaVu 2.37 (fonts-dejavu). A font
whose licence reserves its name gets another name here, as the licence
asks: PT Sans and PT Serif are "Neo Vuk Sans" and "Neo Vuk Serif",
Liberation is "Neo Press". Needs fontTools; the sums of the files made are
in git, nothing of this runs in a build.
"""
import os
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

KEEP = [
    (0x20, 0x7E), (0xA0, 0x24F), (0x250, 0x2FF), (0x300, 0x36F), (0x370, 0x3FF), (0x400, 0x52F),
    (0x1E00, 0x1EFF), (0x2000, 0x206F), (0x2070, 0x209F), (0x20A0, 0x20BF), (0x2100, 0x214F),
    (0x2150, 0x218F), (0x2190, 0x2199), (0xFB00, 0xFB02),
]
# What the letters beside the regular Noto are without: IPA, Vietnamese and
# the rare extensions. Quill takes such a letter from Noto Sans.
RARE = [(0x180, 0x1F4), (0x21C, 0x2C5), (0x310, 0x36F), (0x4A0, 0x4CF), (0x500, 0x52F), (0x1E00, 0x1EFF)]
# The little pictures people write most, from Noto Emoji (one colour).
EMOJI = (
    "😀😁😂🤣😃😄😅😆😉😊😋😎😍😘🥰😗😙😚🙂🤗🤩🤔🤨😐😑😶🙄😏😣😥😮🤐😯😪😫🥱😴😌😛😜😝🤤😒😓😔😕🙃🤑😲🙁😖😞😟😤😢😭😦😧😨😩"
    "🤯😬😰😱🥵🥶😳🤪😵🥴😠😡🤬😷🤒🤕🤢🤮🤧😇🥳🥺🤠🤫🤭🧐🤓😈👿💀👻👽🤖💩😺🙈🙉🙊"
    "👍👎👌✌🤞🤟🤘🤙👈👉👆👇☝✋🤚🖐🖖👋👏🙌👐🙏🤝💪✍👀👶👦👧👨👩👴👵"
    "❤🧡💛💚💙💜🖤💔💕💖💯💤💬⭐🌟✨⚡🔥💧🌈☀☁❄☔🌙🌍🌲🌳🌸🌹🌻🍀🌿"
    "🐶🐱🐭🐰🦊🐻🐼🐷🐸🐵🐔🐧🐦🦆🦉🐝🐛🦋🐌🐞🐢🐍🐙🐟🐬🐳🐎🐄🐖🐑🐐"
    "🍎🍐🍊🍋🍌🍉🍇🍓🍒🍑🍅🥕🌽🥔🍞🧀🥚🍳🍔🍕🌭🍟🍝🍰🎂🍫🍬🍭☕🍵🍺🍻🍷🍴"
    "⚽🏀🏈🎾🏐🎮🎲🎯🎵🎶🎤🎧🎸🎹🥁🎬🎨📷🏆🥇🎁🎉🎈🎄🚗🚕🚌🚓🚑🚒🚜🚲✈🚀🚢⛵🏠🏫🏥🏰"
    "⌚📱💻⌨🖥🖨💾💿📞📺📻🔋💡🔦📚📖📝✏📌📎✂📅📁🔍🔒🔓🔑🔨🔧⚙💊💰💵💳✉📧📦🗑⏰⌛"
    "✅❌❓❗⚠🚫♻➕➖➡⬅⬆⬇🔴🟢🔵🟡🏁"
)
SIGNS = "☺☹♥♦♣♠♩♪♫♬★☆☎✉✔✖❦☕♀♂∂∆∏∑−√∞∫≈≠≤≥◊●○■□▪▫☐☑✓"


def google(name, file, ital=""):
    """The four faces of a variable font."""
    out = []
    for face in ("Regular", "Bold", "Italic", "BoldItalic")[: 4 if ital else 1]:
        at = {"wght": 700 if face.startswith("Bold") else 400}
        src = ital if face.endswith("Italic") else file
        out.append((src, at, name, face))
    return out


JOBS = (
    google("Noto Sans", "NotoSans-VF.ttf", "NotoSans-Italic-VF.ttf")[:3]
    + google("Noto Serif", "NotoSerif-VF.ttf", "NotoSerif-Italic-VF.ttf")[:3]
    + google("Inter", "Inter-VF.ttf")
    + google("JetBrains Mono", "JetBrainsMono-VF.ttf")
    + google("Fira Code", "FiraCode-VF.ttf")
    + google("Open Sans", "OpenSans-VF.ttf")
    + google("Roboto", "Roboto-VF.ttf")
    + [("PT_%s-Web-%s.ttf" % (k, f), None, "Neo Vuk " + k, f) for k in ("Sans", "Serif") for f in ("Bold", "Italic", "BoldItalic")]
    + [("Liberation%s-%s.ttf" % (k, f), None, "Neo Press " + k, f) for k in ("Sans", "Serif") for f in ("Regular", "Bold", "Italic", "BoldItalic")]
    + [("LiberationMono-%s.ttf" % f, None, "Neo Press Mono", f) for f in ("Regular", "Bold")]
    + [("DejaVuSans.ttf", None, "DejaVu Sans", "Regular"), ("DejaVuSans-Bold.ttf", None, "DejaVu Sans", "Bold"),
       ("DejaVuSansMono.ttf", None, "DejaVu Sans Mono", "Regular")]
    + google("Noto Emoji", "NotoEmoji-VF.ttf")
)


# The Serbian italic letters a PT font lacks, from letters it has: г is a
# long i, п a long u, д the written g, т a ш with a line over it.
FEATURES = """
languagesystem DFLT dflt; languagesystem latn dflt; languagesystem cyrl dflt; languagesystem cyrl SRB;
feature liga { sub %s by %s; sub %s by %s; } liga;
feature locl { script cyrl; language SRB; %s } locl;
"""


def serbian(font):
    from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
    from fontTools.pens.ttGlyphPen import TTGlyphPen

    cmap, glyf, hmtx = font.getBestCmap(), font["glyf"], font["hmtx"]
    sha, line = cmap[0x448], cmap[0xAF]
    glyf[line].recalcBounds(glyf), glyf[sha].recalcBounds(glyf)
    over = glyf[cmap[0x12B]]
    over.recalcBounds(glyf)
    subs = []
    for letter, like in ((0x433, 0x12B), (0x43F, 0x16B), (0x434, 0x67), (0x442, None)):
        name, was = "sr%04X" % letter, cmap[like or 0x448]
        pen = TTGlyphPen(font.getGlyphSet())
        pen.addComponent(was, (1, 0, 0, 1, 0, 0))
        if like is None:
            a, b = glyf[sha], glyf[line]
            # Over the middle, leaning with the letters, as high as on i.
            dx = (a.xMin + a.xMax) // 2 - (b.xMin + b.xMax) // 2 + a.yMax // 10
            pen.addComponent(line, (1, 0, 0, 1, dx, over.yMax - b.yMax))
        font.setGlyphOrder(font.getGlyphOrder() + [name])
        glyf.glyphs[name], hmtx[name] = pen.glyph(), hmtx[was]
        glyf[name].recalcBounds(glyf)
        hmtx[name] = (hmtx[was][0], glyf[name].xMin)
        subs.append("sub %s by %s;" % (cmap[letter], name))
    f, i, l = cmap[0x66], cmap[0x69], cmap[0x6C]
    addOpenTypeFeaturesFromString(
        font, FEATURES % (f + " " + i, cmap[0xFB01], f + " " + l, cmap[0xFB02], " ".join(subs)), tables=["GSUB"])


def rename(font, family, face):
    table, was = font["name"], font["name"].getDebugName(4)
    say = {"BoldItalic": "Bold Italic"}.get(face, face)
    version = table.getDebugName(5) or ""
    table.names = [n for n in table.names if n.nameID in (0, 13, 14) and n.platformID == 3]
    ps = family.replace(" ", "") + "-" + face
    for i, t in ((1, family), (2, say), (4, family + ("" if say == "Regular" else " " + say)), (5, version), (6, ps),
                 (10, "Made for Neo from %s: fewer letters, no instructions." % was)):
        table.setName(t, i, 3, 1, 0x409)


def main():
    src = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(__file__), "../system/fonts")
    for file, at, family, face in JOBS:
        font = TTFont(os.path.join(src, file), recalcTimestamp=False)
        if at:
            axes = {a.axisTag: a.defaultValue for a in font["fvar"].axes}
            axes.update(at)
            if "opsz" in axes:
                axes["opsz"] = 14
            font = instancer.instantiateVariableFont(font, axes)
        o = subset.Options()
        o.hinting, o.glyph_names, o.notdef_outline = False, False, True
        code = any(w in family for w in ("Mono", "Code"))
        o.layout_features = [] if code else ["kern", "liga", "locl"]
        o.layout_scripts = ["DFLT.dflt", "latn.dflt", "latn.SRB", "cyrl.dflt", "cyrl.SRB", "grek.dflt"]
        o.name_IDs, o.recalc_timestamp = ["*"], False
        o.drop_tables += ["DSIG", "FFTM", "GDEF", "kern", "STAT", "gasp", "meta", "prep"]
        s = subset.Subsetter(o)
        letters = {c for a, b in KEEP for c in range(a, b + 1)} | {ord(c) for c in SIGNS}
        if not (family.startswith("Noto") and face == "Regular"):
            letters -= {c for a, b in RARE for c in range(a, b + 1)}
        if family == "Noto Emoji":
            letters = {ord(c) for c in EMOJI}
        s.populate(unicodes=sorted(letters))
        s.subset(font)
        if "Vuk" in family and "Italic" in face:
            serbian(font)
        rename(font, family, face)
        to = os.path.join(out, family.replace(" ", "") + "-" + face + ".ttf")
        font.save(to)
        print(os.path.basename(to), os.path.getsize(to))


main()
