# The Brain and Ask Neo together: answers from your own knowledge

**English** · [Srpski](BRAIN-ASKNEO.sr.md) · **Adopted 23 December 2026** (owner: *"Ugradi i zatvori"*, build it in and close). Docs only, nothing is coded. Steps 1159 to 1172 are in [ROADMAP-1.0.md](ROADMAP-1.0.md) (1171 and 1172 also in [ROADMAP-1.3.md](ROADMAP-1.3.md)); the open questions in section 8 are settled as proposed.

The owner asked (23 December 2026): the Brain should work with Ask Neo, so that together they search the knowledge libraries and give relevant answers; the Brain follows the user's interests; when the offline library has no answer, online sources are offered; when an answer is incomplete or Ask Neo or the Brain has a limit, they say so plainly; and the Brain "learns" from working with the user and with Ask Neo, where that helps.

Proposed motto: **"Who asks, won't get lost. And when Neo doesn't know, it says so."** / *"Ko pita, ne skita. A kad Neo ne zna, kaže da ne zna."*

## 0. Short answer

| Question | Answer | When |
|---|---|---|
| Can the Brain and Ask Neo work together? | **Yes.** The Brain knows *you* (interests, level, script, sources you trust); Ask Neo knows *how to read and write*. The Knowledge Library (748, 749, `KNOW`) holds the facts | 1.1 search, 1.2 answers |
| Offline first? | **Yes, always.** Order: your notes › Neo Help › Knowledge Library (ZIM). The web only after you allow it, for that question | 1.1 and 1.2 |
| Honest about gaps and limits? | **Yes, by rule.** Every answer carries a label: *Complete*, *Partial*, *Not sure* or *Not found*, says what is missing and why (old pack, small model, no source) | 1.2 |
| Does the Brain learn from this? | **Yes, only a picture of you**: which topics interest you, which answers helped, how long you like them, which sources you trust. It never changes the model or the code (BRAIN section 16) | 1.1 and 1.2 |
| Privacy? | The rules of BRAIN section 17 apply unchanged, plus four new ones for answers (section 4 here) | all |

## 1. Who does what

| Part | Job | Needs a model | Already planned in |
|---|---|---|---|
| **Brain** | Knows your interests, level per subject, script (Latin or Cyrillic), favourite length, trusted and distrusted sources, unanswered questions | No | 816-831, 895-897, 901-918 |
| **Knowledge Library** | Offline packs: Wikipedia SR and EN, Wiktionary, Neo Help and manuals as ZIM; search with `KNOW` (the reader `neo-zim` is coded) | No | 748 (1.0), 749 (1.1) |
| **Ask Neo** | Reads the found passages and writes the answer in your language, with a link behind every claim | Yes, open offline model | 668-672 (1.2) |
| **Web** | Mojeek by default, DuckDuckGo NoAI or your SearXNG; only the search words leave the computer | No | 671 (1.2) |

Without a model (1.1, or when Ask Neo is off) the same path still works as **smart search**: ranked passages from your notes, Help and the library, with snippets and links, ordered by what the Brain knows about you. With the model (1.2) Ask Neo turns the passages into an answer.

## 2. The answer path

1. You ask (Help › Ask Neo, Win+Space, right click › *Ask Neo about this*, Neo DOS `ASK`).
2. The Brain adds context **only if you allowed it** (section 17 rule 2): "level: beginner in electronics", "script: Cyrillic", "likes short answers". It sends a summary, never your history.
3. Search, in order: **your notes and DreamCatcher boards › Neo Help and manuals (733-736) › Knowledge Library packs**. The Brain ranks results by your interests and trusted sources.
4. Ask Neo writes the answer **only from the passages found**, and links each claim to its passage.
5. Neo checks how well the passages cover the question and sets the **honesty label** (section 3).
6. If the label is *Partial*, *Not sure* or *Not found*, Neo offers **Search online?** and shows the exact words that would be sent (section 4). Nothing goes out without a click.
7. You may mark the answer *Helped* or *Didn't help*, save it to DreamCatcher, or ask *Why this answer?* The Brain remembers only what you allow.

## 3. Honesty rules

| Label | When | What Neo says (example) |
|---|---|---|
| **Complete** | Every part of the question is covered by at least one found passage | "Answer from Wikipedia (Serbian, pack of November 2026) and your note *Lemljenje*." |
| **Partial** | Some parts are covered, some are not | "I found who built Galaksija and when, but not how many were sold. Search online?" |
| **Not sure** | Sources disagree, or the passage is weak or old | "Two sources give different years (1983 and 1984). I show both." |
| **Not found** | Nothing relevant offline | "I didn't find this in your offline library. I won't guess. Search online, or add the *WikiMed* pack?" |

Rules that hold for every answer:

- **No source, no claim.** Ask Neo does not answer from the model's own memory as if it were fact. If you ask it to try anyway, the answer is marked *From the model, unchecked*.
- **Say the limit.** The answer names the limit that matters: pack date ("this library is from November 2026; for news, search online"), model size ("the small model may miss details"), missing language.
- **Show the sources.** *Why this answer?* shows the passages used, highlighted, with the pack name and date.
- **Labels by measurement, not by the model's feelings.** The label comes from coverage of the question by passages and from agreement between sources, not from the model saying "I am sure". To be tuned in our Serbian and English test (669).

## 4. Privacy and consent

All nine rules of BRAIN section 17 apply as written: local only, permission per program per thing (default *Don't allow*), summary answers, access log, undo and forget, encryption with your password, export only with a password, label per program, **no marketing ever**. Ask Neo is a program like any other: it asks the Brain for specific things and appears in Settings › Brain › Who asked and in `BRAIN LOG`.

New rules for answers:

| # | Rule | In practice |
|---|---|---|
| A | **Learning interests is off until you turn it on** | First-run tour asks once: *Let the Brain learn what interests me?* No / Yes. The answer can be changed in Settings › Brain |
| B | **Online only per question, with the words shown** | The dialog shows the engine and the exact search words, which you can edit: **Search once / Don't search**. No "always" option for questions; a profile may allow "always for this topic" only by an adult's choice in Kids' Room |
| C | **The Brain never goes online** | Brain answers (interests, level) are used only on the computer to rank and phrase. They are never added to a web search. Rule 9 of section 17 stops any attempt and logs it |
| D | **Unanswered questions are yours** | The list of open questions (1165) is a Brain node like any other: visible, editable, *Forget this* deletes it |

Kids' Room (895): only packs chosen for children, online search off unless an adult allows it for that question, honest answer *"I don't know this. Ask a parent or teacher, or let's look together."*

## 5. Proposals and steps (adopted)

Checked against `main` and every open pull request on 23 December 2026: the highest step in main is 1091; open pull requests hold up to 1142 (#289, #290, #294, #295 Blueprints 1131 to 1142), and the games proposal #293 moves to 1143 to 1158. So this proposal takes **1159 to 1172**.

| # | Idea | What it does | Version | Step | Estimate | Inspired by | Open question |
|---|---|---|---|---|---|---|---|
| A1 | **Knowledge first** | One search over your notes, Help and the library, ranked by the Brain; snippets and links; works with no model. Extends `KNOW` and the single search Win+Space (921) | 1.1 | 1159 | 1 pm | Spotlight (Apple, Mac OS X 10.4, 2005); Kiwix (2007); Encarta (Microsoft, 1993) | Should notes come before Wikipedia always, or only when they match well? |
| A2 | **Answer from sources** | Ask Neo writes the answer only from found passages, a link behind every claim | 1.2 | 1160 | 1.5 pm | Retrieval-augmented generation (Lewis et al., Facebook AI, 2020); Perplexica (open answer engine, 2024) | Size of the context the small model can read, to be measured on the B580 and on CPU |
| A3 | **Honest labels and *Why this answer?*** | Complete / Partial / Not sure / Not found, what is missing, the limit, the highlighted passages | 1.2 | 1161 | 1 pm | Calibrated uncertainty language (IPCC AR5 guidance, 2010); Wikipedia's *citation needed* (2000s) | How strict for *Complete*? Proposal: every part of the question covered |
| A4 | **Interests from the Brain** | Interest and level nodes per subject (with rule A); Ask Neo gets a summary to rank and to explain at your level; *Because you are interested in…* shown and switchable | 1.1 | 1162 | 1 pm | TheBrain (1998); Khan Academy mastery (2010s) | Learn only from questions, or also from programs you use (with the per-program permission)? |
| A5 | **Pack suggestions** | "You often ask about medicine. Add the *WikiMed* pack (size shown)?" Never downloads by itself; packs also from a USB stick | 1.1 | 1163 | 0.5 pm | Kiwix library catalogue (OPDS, 2010s) | Which packs go on the ISO, which are download only (size to be measured) |
| A6 | **Online only with permission** | Rule B dialog on top of 671; Mojeek by default; the answer marks web sources apart from offline ones | 1.2 | 1164 | 1 pm | Little Snitch (macOS, 2003); SearXNG (2021) | Show the dialog also when the label is *Complete*? Proposal: no, only a small *Also search online* link |
| A7 | **Questions I couldn't answer** | A list of *Partial* and *Not found* questions; when a pack is added or you allow the web, Neo offers to try again | 1.2 | 1165 | 0.5 pm | Wikipedia *Requested articles* (2000s) | Keep the list forever or 90 days by default? |
| A8 | **Save to DreamCatcher** | An answer or a search result becomes a node with links to the articles (fits P13, 913) | 1.1 | 1166 | 0.5 pm | Memex (Vannevar Bush, 1945); Obsidian graph (2020) | none |
| A9 | **The Brain learns from cooperation** | *Helped / Didn't help*, favourite length, trusted and distrusted sources per topic; all in *What I know about you* with *Forget this*. Never changes the model or the code | 1.2 | 1167 | 1 pm | Pandora thumbs (2005); Anki (2006) | Show the two buttons after every answer, or only on request? |
| A10 | **Kids' and school mode** | Only children's packs, online off, honest "ask a parent or teacher", a test switch turns Ask Neo off (670) | 1.2 | 1168 | 0.5 pm | Kolibri (Learning Equality, 2017); Kiwix for schools (2010s) | Which children's packs in Serbian exist; to be checked |
| A11 | **Serbian knowledge shelf** | Serbian Wikipedia, Wiktionary, Wikisource and Wikibooks in the chosen script, Vuk's *Srpski rječnik* (1818, public domain), Neo Help in Serbian, as one shelf | 1.1 | 1169 | 1 pm | Wikipedia in Serbian (2003); Vuk Karadžić, *Srpski rječnik* (1818) | Project Rastko and other Serbian libraries: licence to be checked before anything is shipped |
| A12 | **Ask in Serbian, search every language** | A Serbian question also searches the English packs; the answer comes in Serbian with the local translator (Argos Translate or LibreTranslate), marked *translated* | 1.2 | 1170 | 1 pm | Argos Translate (2020s); LibreTranslate (2021) | Show the original English passage next to the translation? Proposal: yes, one click |
| A13 | **Your own knowledge packs** | Turn your notes or a folder into a ZIM pack for family or a class (libzim tools); shared only with consent through BBBS, chat or Hive | 1.3 | 1171 | 1.5 pm | openZIM zim-tools (2010s); Kiwix Hotspot (2010s) | Sign packs so a class knows who made them? |
| A14 | **Shared class or family shelf** | A teacher or parent shares a shelf of packs and answered questions; the receiver sees the source and date; each person keeps their own Brain | 1.3 | 1172 | 1 pm | Kiwix-serve (2010s); sneakernet libraries | Needs profiles (1.1) and Hive; when is Hive ready? |

Every step: a Help item (Help › Ask Neo or Help › Knowledge Library), an item in Settings › Assistant or Settings › Brain, a Neo DOS command and a Neo BASIC call (the DOS / GUI / BASIC rule), Serbian Latin and Cyrillic and English from the first build.

Neo DOS (proposed): `ASK "question"` (offline first), `ASK "question" WEB` (opens the consent dialog), `ASK WHY` (sources of the last answer), `ASK GAPS` (open questions), `KNOW SHELF` (installed packs and dates), `BRAIN INTERESTS` (what the Brain thinks interests you), `BRAIN INTERESTS OFF`.

## 6. Serbian and Yugoslav angle

- Serbian first: the Serbian Wikipedia first on the shelf, the answer in the script you use, the question in Serbian searches English packs too (A12).
- A Serbian shelf (A11) with Vuk's dictionary of 1818, public domain, and the Serbian school glossary of 749.
- The motto from folk speech: *"Ko pita, ne skita."* An honest *"Ne znam"* ("I don't know") is a respectable answer, not a failure.
- Yugoslav examples in Help: "Who built Galaksija?" (Voja Antonić, 1983) as the first demo question, *Complete* offline from the Serbian Wikipedia.
- Privacy follows the Serbian *Zakon o zaštiti podataka o ličnosti* (2018), as in BRAIN section 17.

## 7. Size and where it goes

| Version | Steps | About |
|---|---|---|
| 1.1 | 1159, 1162, 1163, 1166, 1169 | 4 pm |
| 1.2 | 1160, 1161, 1164, 1165, 1167, 1168, 1170 | 6.5 pm |
| 1.3 | 1171, 1172 | 2.5 pm |
| **In all** | 14 steps | **13 pm** |

1.2 is close to its 250 pm line ([ROADMAP-1.3.md](ROADMAP-1.3.md)). Every 1.2 step here is small (at most 1.5 pm), which the rule allows while 1.2 stays under the line. If it does not fit, 1165, 1167 and 1170 (2.5 pm) move to 1.3 first.

## 8. Questions settled on adoption (as proposed)

| # | Question | Proposal |
|---|---|---|
| Q1 | Adopt all 14 steps, or only some? | All, in the versions above |
| Q2 | If 1.2 is full, what moves to 1.3? | 1165, 1167, 1170 |
| Q3 | Learning interests: off until turned on (rule A)? | Yes, off, asked once in the first-run tour |
| Q4 | May Ask Neo answer from the model without a source when you ask it to? | Yes, but always marked *From the model, unchecked* |
| Q5 | Which packs on the ISO by default? | Neo Help and manuals, a small Serbian and English Wikipedia (no pictures); the rest download or USB. Sizes to be measured |
| Q6 | Motto *"Ko pita, ne skita. A kad Neo ne zna, kaže da ne zna."* for promo? | Yes, for Ask Neo and the Knowledge Library |

See also: [BRAIN.md](BRAIN.md) (sections 16 to 18), [ROADMAP-1.0.md](ROADMAP-1.0.md) (668 to 672, 748, 749, 921), [BROWSER.md](BROWSER.md) (search engines), [KIDS.md](KIDS.md).
