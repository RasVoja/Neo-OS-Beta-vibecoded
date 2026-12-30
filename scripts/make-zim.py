#!/usr/bin/env python3
"""Neo's own small Knowledge Library (step 748): the program manual
(docs/PROGRAMS.md and PROGRAMS.sr.md) as a ZIM file with uncompressed
clusters, so KNOW reads it with no decoder. Each "## " section is one
article; the main page lists them.

    scripts/make-zim.py <out.zim> <file.md>...
"""
import html
import re
import struct
import sys


def md_html(md):
    out = []
    for line in md.splitlines():
        t = html.escape(line.strip())
        t = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", t)
        t = re.sub(r"`(.+?)`", r"<code>\1</code>", t)
        t = re.sub(r"\[(.+?)\]\(.+?\)", r"\1", t)
        if not t:
            continue
        if t.startswith("- "):
            out.append("<li>" + t[2:] + "</li>")
        elif re.match(r"\d+\. ", t):
            out.append("<li>" + t.split(" ", 1)[1] + "</li>")
        else:
            out.append("<p>" + t + "</p>")
    return "\n".join(out)


def articles(paths):
    arts = []
    for p in paths:
        text = open(p, encoding="utf-8").read()
        for part in text.split("\n## ")[1:]:
            title, _, body = part.partition("\n")
            title = re.sub(r"^\d+\.\s*", "", title.strip())
            arts.append((title.replace(" ", "_"), title, "<h1>%s</h1>\n%s" % (html.escape(title), md_html(body))))
    return arts


def build(arts):
    main = "<h1>Neo</h1>" + "".join('<li>%s</li>' % html.escape(t) for _, t, _ in arts)
    items = [(b"A", u.encode(), t.encode(), h.encode()) for u, t, h in arts]
    items.append((b"A", b"Main_Page", "Neo: programi i priručnik".encode(), main.encode()))
    # One URL may come twice (the same title in both languages): keep the first.
    seen, uniq = set(), []
    for it in items:
        if (it[0], it[1]) not in seen:
            seen.add((it[0], it[1]))
            uniq.append(it)
    uniq.sort(key=lambda x: (x[0], x[1]))
    f = bytearray(80)
    mime = len(f)
    f += b"text/html\0\0"
    clusters = []
    for _, _, _, body in uniq:
        clusters.append(len(f))
        f += b"\x01" + struct.pack("<II", 8, 8 + len(body)) + body
    dirents = []
    for i, (ns, url, title, _) in enumerate(uniq):
        dirents.append(len(f))
        f += struct.pack("<HBcIII", 0, 0, ns, 0, i, 0) + url + b"\0" + title + b"\0"
    url_ptr = len(f)
    for d in dirents:
        f += struct.pack("<Q", d)
    title_ptr = len(f)
    for i in sorted(range(len(uniq)), key=lambda i: uniq[i][2]):
        f += struct.pack("<I", i)
    cluster_ptr = len(f)
    for c in clusters:
        f += struct.pack("<Q", c)
    main_index = [u[1] for u in uniq].index(b"Main_Page")
    struct.pack_into("<IHH16sIIQQQQIIQ", f, 0, 0x044D495A, 6, 1, b"neo-boing-znanje", len(uniq),
                     len(clusters), url_ptr, title_ptr, cluster_ptr, mime, main_index, 0xFFFFFFFF, 0)
    return bytes(f)


if __name__ == "__main__":
    open(sys.argv[1], "wb").write(build(articles(sys.argv[2:])))
