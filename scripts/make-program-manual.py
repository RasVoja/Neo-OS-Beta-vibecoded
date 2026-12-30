#!/usr/bin/env python3
"""Writes the printed manual of the desk and the basic programs (step 734)
from the same pages F1 shows (user/neodos/src/progdocs.rs, step 733), so
the two never differ: docs/PROGRAMS.md (English) and docs/PROGRAMS.sr.md
(Serbian). scripts/build-guide.py turns them into HTML and PDF.

    python3 scripts/make-program-manual.py
"""
import os, re

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
SRC = os.path.join(ROOT, "user", "neodos", "src", "progdocs.rs")
LIT = re.compile(r'"((?:[^"\\]|\\.)*)"')


def pages():
    text = open(SRC, encoding="utf-8").read()
    body = text[text.index("pub const PAGES"):]
    out = []
    for block in body.split("    Page {")[1:]:
        start = block.index("name:")
        strings = [bytes(s, "utf-8").decode("unicode_escape").encode("latin-1").decode("utf-8")
                   for s in LIT.findall(block[start:])]
        keys = LIT.findall(block[:start])
        name, what, based, f1, f2, f3, keyhelp = [tuple(strings[i:i + 2]) for i in range(0, 14, 2)]
        out.append(dict(keys=keys, name=name, what=what, based=based, first=[f1, f2, f3], keyhelp=keyhelp))
    return out


TEXT = {
    "en": dict(
        file="PROGRAMS.md", other="[Srpski](PROGRAMS.sr.md)",
        title="The desk and the basic programs: the manual",
        intro="The written manual of Neo's desk and basic programs (step 734). Every page here is the one **F1** shows "
              "for the window in front, and the one Neo DOS `HELP <program>` prints: this file is made from the same "
              "source (`user/neodos/src/progdocs.rs`) by `scripts/make-program-manual.py`, so the two never differ. "
              "The full manual per program (the user guide and the reference) is step 735 in 1.1.",
        what="What it is", based="Based on", first="The first three things", keys="Keys", find="Found by",
        index="Programs", inspired="Inspired by: the Amiga Workbench manual (Commodore, 1985), the Macintosh owner's guide "
              "(Apple, 1984); Serbian angle: *Računari u vašoj kući* (Galaksija, 1984).", idx=0),
    "sr": dict(
        file="PROGRAMS.sr.md", other="[English](PROGRAMS.md)",
        title="Radni sto i osnovni programi: uputstvo",
        intro="Pisano uputstvo za Neo radni sto i osnovne programe (korak 734). Svaka strana ovde je ista ona koju **F1** "
              "pokazuje za prozor u prvom planu i koju Neo DOS `HELP <program>` ispisuje: ovaj fajl se pravi iz istog "
              "izvora (`user/neodos/src/progdocs.rs`) skriptom `scripts/make-program-manual.py`, pa se nikad ne razlikuju. "
              "Puno uputstvo po programu (vodič i referenca) je korak 735 u 1.1.",
        what="Šta je", based="Zasnovano na", first="Prve tri stvari", keys="Tasteri", find="Nalazi se sa",
        index="Programi", inspired="Inspirisano: priručnik za Amiga Workbench (Commodore, 1985), Macintosh owner's guide "
              "(Apple, 1984); srpski ugao: *Računari u vašoj kući* (Galaksija, 1984).", idx=0),
}


def write(lang):
    t = TEXT[lang]
    i = 0 if lang == "sr" else 1
    ps = pages()
    lines = [f"# {t['title']}", "", t["other"], "", t["intro"], "", f"| # | {t['index']} | {t['what']} |", "| --- | --- | --- |"]
    for n, p in enumerate(ps, 1):
        lines.append(f"| {n} | {p['name'][i]} | {p['what'][i]} |")
    lines.append("")
    for n, p in enumerate(ps, 1):
        lines += [f"## {n}. {p['name'][i]}", "", p["what"][i], "", f"- **{t['based']}:** {p['based'][i]}",
                  f"- **{t['keys']}:** {p['keyhelp'][i]}",
                  f"- **{t['find']}:** F1, `HELP {p['keys'][0].upper()}`", "", f"{t['first']}:", ""]
        for k, f in enumerate(p["first"], 1):
            lines.append(f"{k}. {f[i]}")
        lines.append("")
    lines += [t["inspired"], ""]
    open(os.path.join(ROOT, "docs", t["file"]), "w", encoding="utf-8").write("\n".join(lines))


for lang in TEXT:
    write(lang)
print("docs/PROGRAMS.md and docs/PROGRAMS.sr.md:", len(pages()), "programs")
