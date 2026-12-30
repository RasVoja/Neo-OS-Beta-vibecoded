#!/usr/bin/env python3
"""Differential update pieces, step 280: make-delta.py <old> <new> <out.delta>

Writes a Neo delta (fortress/src/delta.rs reads it): the new file as pieces
copied from the old one and new bytes in between. Both files are cut into
chunks where a rolling (gear) hash says so, the way content-defined
chunking does it, so an insertion moves the cuts only near itself and the
rest of the file still matches. Prints the delta's size and the new size.

Inspired by: rsync (Andrew Tridgell, 1996), LBFS content-defined chunks
(2001), zchunk (2018), OSTree static deltas (2012).
"""
import hashlib
import struct
import sys

MIN, MAX, MASK = 512, 16384, (1 << 11) - 1
# 256 fixed random-looking numbers for the gear hash (a simple LCG, so the
# cuts are the same every time).
GEAR = []
x = 0x2545F491
for _ in range(256):
    x = (x * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
    GEAR.append(x >> 32)


def chunks(data):
    """(start, end) of each chunk."""
    out, start, h, n = [], 0, 0, len(data)
    i = 0
    gear = GEAR
    while i < n:
        h = ((h << 1) + gear[data[i]]) & 0xFFFFFFFF
        i += 1
        size = i - start
        if (size >= MIN and (h & MASK) == 0) or size >= MAX:
            out.append((start, i))
            start, h = i, 0
    if start < n:
        out.append((start, n))
    return out


def make(old, new):
    index = {}
    for a, b in chunks(old):
        index.setdefault(hashlib.sha1(old[a:b]).digest(), a)
    pieces = []  # [kind, offset or bytes, length]
    for a, b in chunks(new):
        at = index.get(hashlib.sha1(new[a:b]).digest())
        if at is not None:
            last = pieces[-1] if pieces else None
            if last and last[0] == 1 and last[1] + last[2] == at:
                last[2] += b - a
            else:
                pieces.append([1, at, b - a])
        else:
            last = pieces[-1] if pieces else None
            if last and last[0] == 2:
                last[1] += new[a:b]
                last[2] += b - a
            else:
                pieces.append([2, bytearray(new[a:b]), b - a])
    body = bytearray()
    for kind, what, length in pieces:
        if kind == 1:
            body += struct.pack("<BQI", 1, what, length)
        else:
            body += struct.pack("<BI", 2, length) + what
    head = b"NEODELTA1\n" + struct.pack("<Q", len(new)) + hashlib.sha256(old).digest()
    head += hashlib.sha256(new).digest() + struct.pack("<I", len(pieces))
    return head + body


def apply(old, delta):
    """The kernel's way, to check the delta before it ships."""
    assert delta[:10] == b"NEODELTA1\n"
    n = struct.unpack_from("<Q", delta, 10)[0]
    count = struct.unpack_from("<I", delta, 82)[0]
    at, out = 86, bytearray()
    for _ in range(count):
        if delta[at] == 1:
            off, length = struct.unpack_from("<QI", delta, at + 1)
            out += old[off:off + length]
            at += 13
        else:
            length = struct.unpack_from("<I", delta, at + 1)[0]
            out += delta[at + 5:at + 5 + length]
            at += 5 + length
    assert len(out) == n and at == len(delta)
    assert hashlib.sha256(out).digest() == delta[50:82]
    return bytes(out)


if __name__ == "__main__":
    old = open(sys.argv[1], "rb").read()
    new = open(sys.argv[2], "rb").read()
    d = make(old, new)
    assert apply(old, d) == new
    open(sys.argv[3], "wb").write(d)
    print(len(d), len(new))
