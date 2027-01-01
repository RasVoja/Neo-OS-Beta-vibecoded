#!/usr/bin/env python3
"""Makes system/tools/thesaurus/en.txt (step 1664), the English synonyms of
Quill and SYNONYM, from MyThes' th_en_US_v2.dat (Princeton WordNet, see
LICENCE.txt beside it):

    scripts/make-thesaurus.py <th_en_US_v2.dat> <folder of scowl's lists>

On Ubuntu both are in the packages mythes-en-us and scowl. Kept: sets of
single words that all are in SCOWL's sizes 10 to 35 (common words; the lists
only choose, nothing of them is copied), one set a line: a letter (n noun,
v verb, a adjective, d adverb), then the words, the commonest first. Sets
that are a word's first meanings come before the rare ones.
"""
import re
import sys

LEVELS, MEANINGS, MEMBERS = (10, 20, 35), 3, 6
LETTER = {"nou": "n", "ver": "v", "adj": "a", "adv": "d"}


def main(data, lists):
    level = {}
    for n in LEVELS:
        for kind in ("english-words", "american-words"):
            with open(f"{lists}/{kind}.{n}", encoding="latin1") as f:
                for word in f:
                    level.setdefault(word.strip(), n)
    sets = {}
    with open(data, encoding="utf-8") as f:
        f.readline()
        while head := f.readline():
            word, n = head.rstrip("\n").rsplit("|", 1)
            seen = {}
            for _ in range(int(n)):
                row = f.readline().rstrip("\n").split("|")
                pos = LETTER[row[0].strip("()")[:3]]
                seen[pos] = seen.get(pos, 0) + 1
                every = [word] + [x for x in row[1:] if "(" not in x]
                kept = frozenset(x for x in every if x in level and re.fullmatch("[a-z]{2,}", x))
                if 2 <= len(kept) <= 12:
                    ranks = sets.setdefault((pos, kept), {})
                    ranks[word] = min(ranks.get(word, 99), seen[pos])
    best = {}
    for (pos, words), ranks in sets.items():
        rank = sum(ranks.values()) / len(ranks)
        if rank <= MEANINGS:
            row = tuple(sorted(words, key=lambda x: (level[x], ranks.get(x, 9), x))[:MEMBERS])
            best[pos, row] = min(best.get((pos, row), 99), rank)
    for (pos, row), _ in sorted(best.items(), key=lambda x: (x[1], x[0])):
        print(pos, ",".join(row))


main(*sys.argv[1:3])
