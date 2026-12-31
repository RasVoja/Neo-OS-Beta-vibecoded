#!/usr/bin/env python3
"""Checks pictures of the desk in high contrast, white on black (step 1500).

    contrast-check.py PICTURE.ppm...

Inside the front program's window (where windows open on an 800 x 600
desk) every colour must be either deep, a page, or bright, a word or a
line, so that any two of them are at least 7 to 1 apart (WCAG AAA), and
there must be some of both.
"""
import sys
from collections import Counter

AREA = (160, 152, 780, 530)


def light(c):
    def ch(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return 0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])


def main():
    bad = False
    for path in sys.argv[1:]:
        data = open(path, "rb").read()
        _, size, _, pixels = data.split(b"\n", 3)
        w = int(size.split()[0])
        x0, y0, x1, y1 = AREA
        count = Counter()
        for y in range(y0, y1):
            row = pixels[(y * w + x0) * 3:(y * w + x1) * 3]
            count.update(zip(row[::3], row[1::3], row[2::3]))
        total = sum(count.values())
        deep = sum(n for c, n in count.items() if light(c) <= 0.0501)
        bright = sum(n for c, n in count.items() if (light(c) + 0.05) / 0.1001 >= 6.99)
        between = 1 - (deep + bright) / total
        ok = between < 0.002 and bright / total > 0.01 and deep / total > 0.5
        print("%s: %.1f %% page, %.1f %% words and lines, %.2f %% between%s"
              % (path.rsplit("/", 1)[-1], 100 * deep / total, 100 * bright / total, 100 * between, "" if ok else "  TOO WEAK"))
        bad |= not ok
    return bad


sys.exit(main())
