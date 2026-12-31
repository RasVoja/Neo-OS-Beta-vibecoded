#!/usr/bin/env python3
"""The filters of neo_sound::stream (step 1530), a windowed sinc.

32 taps at 33 places between two samples (0 to 1, both ends), Q15, each
place adding up to 32768. `NEAR` keeps what the smaller of 44.1 and 48
kHz can hold; `HALF` halves the rate (96 to 48 or 44.1). A Kaiser window
(beta 8: about 80 dB down). Writes user/neo-sound/src/sinc.rs."""
import math

TAPS, PLACES = 32, 32


def i0(x):
    s, t, k = 1.0, 1.0, 1
    while t > 1e-12 * s:
        t *= (x / (2 * k)) ** 2
        s += t
        k += 1
    return s


def table(cut):
    rows = []
    for p in range(PLACES + 1):
        f = p / PLACES
        row = []
        for k in range(TAPS):
            # hist[k] is the k-th oldest; the place lies between 15 and 16.
            x = k - (TAPS / 2 - 1) - f
            w = x / (TAPS / 2)
            win = i0(8 * math.sqrt(max(0.0, 1 - w * w))) / i0(8) if abs(w) <= 1 else 0.0
            a = 2 * cut * x
            row.append(2 * cut * (1.0 if a == 0 else math.sin(math.pi * a) / (math.pi * a)) * win)
        s = sum(row)
        q = [round(v / s * 32768) for v in row]
        q[max(range(TAPS), key=lambda i: q[i])] += 32768 - sum(q)
        rows.append(q)
    return rows


out = ["//! Written by scripts/make-sinc.py: the filters of `stream` (step 1530).", ""]
for name, cut in [("NEAR", 0.44), ("HALF", 0.215)]:
    out.append("#[rustfmt::skip]")
    out.append(f"pub static {name}: [[i32; {TAPS}]; {PLACES + 1}] = [")
    for r in table(cut):
        out.append("    [" + ", ".join(map(str, r)) + "],")
    out.append("];")
open("user/neo-sound/src/sinc.rs", "w").write("\n".join(out) + "\n")
