# Mapping check: ADDITIONS-REVIEW and other docs against the roadmap

*Neo Boing Platinum OS (NBPOS). Review only, 23 December 2026: no code, no ISO, no roadmap or FEATURES text changed. Checked on `main` at 84ba1ed. Srpski: [ADDITIONS-MAPPING.sr.md](ADDITIONS-MAPPING.sr.md).*

What was checked:

- every feature named in [ADDITIONS-REVIEW.md](ADDITIONS-REVIEW.md) (SR and EN say the same);
- whether it has a step number in [ROADMAP-1.0.md](ROADMAP-1.0.md) (which also holds the 1.1 and 1.2 sections) or [ROADMAP-1.3.md](ROADMAP-1.3.md), or a step in its own plan page;
- whether it appears in [FEATURES.md](FEATURES.md);
- the rest of `docs/` for features described in prose with no step, and for step numbers used twice.

There are no separate ROADMAP-1.1 or ROADMAP-1.2 files; 1.1 and 1.2 live in ROADMAP-1.0 (group 6 and the version sections). Open PRs #275 (901 to 918) and #280 (950 to 959) were not checked.

## 1. ADDITIONS-REVIEW: every feature

| # | Feature | Where documented | Step | In FEATURES.md |
| --- | --- | --- | --- | --- |
| 1 | Themes in general | THEMES.md, ROADMAP-1.0 group 4 | 148, 149, 267, 285, 304 to 309, 316 to 324, 376 to 381, 439 to 441 | yes |
| 2 | Effects, the Future Shock style | EYE-CANDY.md | 425 to 435 (425 to 428 coded) | yes (Eye candy, Future Shock line) |
| 3 | Crystal look by DJ Nick (needs written permission) | ROADMAP-1.0 group 4 | 572 | yes |
| 4 | Per-program look in Theme Central (MUI) | ROADMAP-1.0 group 4 | 573 | yes (since 23 December 2026) |
| 4a | Neo Kit gadgets (MUI as a toolkit idea) | ROADMAP-1.0 group 2 | 222 to 228 | yes |
| 4b | Window described as data (THEMES S2) | THEMES.md, NEO-BASIC.md | 269 | yes |
| 4c | Meter as gauges (review says "step 387") | RETROFUTURE.md B4 | 382 in RETROFUTURE, but 382 to 388 are now Roots, see section 3 | yes (Brass Works) |
| 5 | KDE: KDE Connect, remote folders, Qt colours from the theme | ROADMAP-1.0 1.1 and 1.2 | 730 (phone link, 1.1), 750 (Qt and GTK in the Neo look, 1.2) | yes (KDE Connect) |
| 6 | Time-zoom calendar (Balmuda) | ROADMAP-1.0 group 5 | 578 | yes (since 23 December 2026) |
| 7 | Offline day and the Paper look (Mudita) | ROADMAP-1.0 group 5 | 577 (Calm level is 404, REQUIREMENTS.md) | yes (since 23 December 2026) |
| 8 | Dot look and the light strip on the Bar (Nothing) | ROADMAP-1.0 group 4 | 574 | yes (since 23 December 2026) |
| 8a | Real Glyph lights on a case | CONCEPT-COMPUTER.md, group 6 | **1403** (concept hardware, kept apart from the OS) | no |
| 9 | Energy page in Meter (Puma Phone) | ROADMAP-1.0 group 5 | 579 | yes (since 23 December 2026) |
| 9a | Solar charging | CONCEPT-COMPUTER.md, group 6 | **1404** (concept hardware, kept apart from the OS) | yes (concept part) |
| 10 | OpenGL through Zink, compatibility path | GRAPHICS.md, REQUIREMENTS.md | 333 to 336, 407, 661 | yes (Neo RTG) |
| 11 | Warp3D and MiniGL in the Amiga layer | ROADMAP-1.0 group 5 | 580 (needs the AmigaOS feature set, now 1003 to 1011) | yes (since 23 December 2026) |
| 12 | Intel Arc | ROADMAP-1.0 group 1, 1.1 | 333 to 336, 634, 286 to 291 | yes |
| 13 | Hollywood Show mode | NEO-BASIC.md | 510 to 518 (dropped as its own step) | yes |
| 14 | Neo Everywhere ARM profile | ROADMAP-1.0 group 5 | 581 (untested until an ARM tester reports) | yes (since 23 December 2026) |
| 15 | `VOODOO` egg | ROADMAP-1.0 group 4 | 575 | yes (since 23 December 2026) |
| 16 | Slogan of the day | ROADMAP-1.0 group 4 | 576 | yes (since 23 December 2026) |
| 16a | E Ink NeoPocket, small Balmuda-like case | CONCEPT-COMPUTER.md | **1405** (concept hardware, kept apart from the OS) | yes (concept part) |

**Answer for the review:** yes, everything the owner approved on 3 December 2026 is in the roadmap (572 to 581, SR and EN). What is missing is **FEATURES.md**: eight of the ten approved steps (573 to 581 without 572) are not listed there. Only the concept hardware has no step, as intended.

Two old references in ADDITIONS-REVIEW are out of date: "Theme Central 382 to 385" is now **439** (382 to 388 are Roots), and "Meter gauges 387" is now the Roots sounds and the 18+ corner (387). Theme Central (439) is also missing from FEATURES.md.

## 2. Other docs: features in prose with no step

| Feature | Where documented | Version | Step |
| --- | --- | --- | --- |
| Several monitors and video walls | MULTI-MONITOR.md, ROADMAP-1.0 group 5 | 1.0 | **1001, 1002** (was: NONE ("no number yet", 18 pm)) |
| AmigaOS feature set (AROS layer, Zune, Wanderer, Directory Opus 5, FS-UAE) | AMIGA.md, ROADMAP-1.0 group 5 | 1.0 | **1003 to 1011** (was: NONE ("no number yet", 106 pm)) |
| Classic Mac look and software | CLASSIC-MAC.md, SYSTEM7-REFERENCE.md | 1.0 | **1012 to 1014** (was: NONE ("no number yet", 13 pm)) |
| Icons with `.info` files and tool types | ROADMAP-1.0 last group | end of 1.0 | **1015** (was: NONE) |
| Disk animations and small fun touches | ROADMAP-1.0 last group | end of 1.0 | **1016** (was: NONE) |
| Chronos snapshots, "back to yesterday" (`CHRONOS:`) | FEATURES.md, PLAN9.md | 1.0 | **1017** (was: NONE) |
| Kids' room as a profile | KIDS.md | 1.1 (with profiles) | **1022** (was: NONE (only the parts in 741, 743, 895)) |
| User profiles kid, normal, pro | ROADMAP-1.0 size table | 1.1 | **1021** (was: NONE (4 to 6 pm)) |
| Language, Application and Theme SDK | ROADMAP-1.0 size table, WIZARDS.md | 1.1 | **1023 to 1025** (was: NONE (16 to 30 pm)) |
| Full native office over LibreOfficeKit | ROADMAP-1.0 size table, neo-1.1 list | 1.1 | **1026** (was: NONE (about 92 pm; Quill DOCX and ODT are the Quill half of 766, in 1.0)) |
| Pro editions on ArtCraft (FilmCraft and PhotoCraft by ArtCraft) | ROADMAP-1.0, ROADMAP-1.3 | 1.1, Neo GUI in 1.3 | 1027, 1324 to 1326 (names decided 24 December 2026) |
| Open Translation by right-click | FEATURES.md 3 | 1.0 | **1018 (1.1)** (was: NONE (only the NPU part in 642)) |
| Solitaire and Minesweeper, Crystal base game | GAMES.md | 1.0 (Lite) | **1019** (was: NONE) |
| Warblade Neo | GAMES.md | dropped 31 Dec 2026 | ~~1038~~, replaced by Sputnik 89 (931) |
| Live language switching, Neo Studio, Neo Revive, ReactOS box, Lite on phones, export to Android and iOS, Gecko and Chromium, Steam entry | ROADMAP-1.0 group 6, ROADMAP-1.3 | 1.2 | **1029 to 1036** (was: NONE (64 to 131 pm)) |
| Neo Retro i686 | ROADMAP-1.0 group 6, INSTALLER.md | idea | **1039** (was: NONE) |
| BeOS: live queries (H5), vector icons HVIF (H8), Media Kit graph (H9), MIME with preferred apps (H10), mail as queries (H11) | BEOS-HAIKU.md | 1.0 | **1059 to 1063** (was: NONE) |
| RISC OS: applications as folders `!App` (R4), RISC OS in Arcade (R7) | RISC-OS.md | to evaluate | **1064, 1065** (was: NONE) |
| Amithlon and Umilator | ADVANCED.md | design note | **1399** (was: NONE) |
| Bridge to a school server (Moodle, Nextcloud) | LEARNING.md | idea | **1028** (was: NONE) |
| Brain in the Neo menu, 1.2 idea | BRAIN.md | 1.2 idea | **1037** (was: NONE) |
| "Millionaires" easter egg | ROADMAP-1.0 (867 to 877 note) | text decided 24 December 2026 | **1020** |

Mapped but worth knowing: VideoCraft (HandBrake), Reader PDF tools, Weather and Collection are in **168 to 189**; Theme kit, Sound and motion, Srbija, Yugonostalgia, Neo Zen, Widgets and the Screen recorder have steps on their own pages, not in the ROADMAP-1.0 tables (by the rule on its line 42).

## 3. Step numbers used twice

| Steps | First use | Second use |
| --- | --- | --- |
| 382 to 388 (389) | RETROFUTURE.md: Brass Works, Anarcho, skins, Pass it on, Library, Strongroom, Beehive and Station, zine mode | RASTA-THEME.md: Roots (382 to 386 partly coded) |
| 420 to 422 | REQUIREMENTS.md: Neo ASIO, ASIO settings, WineASIO and VST 3 | SYSINFO-BENCH.md: BENCH (coded) |
| 425 to 427 | THEME-KIT.md: theme kit, skins, boot line | EYE-CANDY.md: effect engine, profiles, GPU class (coded) |
| 510 to 514 | CRUNCH.md: Intelligent crunch | NEO-BASIC.md: Neo BASIC in the Hollywood style |
| 168 to 189 and 960 | School Bell inside Together and everyday apps (PROGRESS.md) | School Bell as 1.3 game step 960 |

The coded side keeps its number. The other side needs new numbers from the next free one (972 after ROADMAP-1.3, or after PR #280). Nothing was renumbered here.

## Done on 23 December 2026

The owner said *"Add steps, update readme and other doc files"*. Every feature in section 2 now has a step, **1001 to 1039**, and the BeOS ideas H5 and H8 to H11 and the RISC OS ideas R4 and R7 got **1059 to 1065** (the owner: *"Add all"*); only Amithlon and Umilator (a design note) have no step. The four clashes of section 3 moved to **1040 to 1058**; School Bell is 960 only. 573 to 581 and Theme Central are in FEATURES.md. Full tables: [ROADMAP-1.0.md](ROADMAP-1.0.md), *Versions 1.0 to 1.3: features that had no step*. Next free step: **1324**.

## 4. Suggested next steps (for the owner to decide)

| # | Suggestion |
| --- | --- |
| 1 | Add 573 to 581 and Theme Central 439 to FEATURES.md (SR and EN) |
| 2 | Renumber the second side of the four clashes in section 3 |
| 3 | Give numbers to the 1.0 items without a step (monitors, AmigaOS set, Classic Mac, `.info` icons, disk touches, Chronos, Open Translation, Solitaire pack) |
| 4 | Decide which BeOS and RISC OS ideas (H5, H8 to H11, R4, R7) get steps or are dropped |
| 5 | Fix the two old numbers in ADDITIONS-REVIEW (382 to 385 → 439, 387 → RETROFUTURE B4) |

## Checked again on 25 December 2026

The owner asked: *"check whether we have more planned features without a step."* The table in section 2 still says NONE in many rows, but those rows got steps 1001 to 1065 on 23 December 2026 (see "Done on 23 December 2026"). Going through the docs again, these were the only planned things left with no step; the owner then said *"Give steps to all these ideas"*, so they are now 1397 to 1406:

| What | Where | Version | State |
| --- | --- | --- | --- |
| Neo System font | SYSTEM7-REFERENCE.md | 1.0 | **now step 1397** (0.1 coded) |
| Amithlon and Umilator | ADVANCED.md | 1.2 | **step 1399** (Amithlon start) |
| The real NBPOS in a browser tab (an x86_64 emulator in WebAssembly) | BASIC-EXPORT-PROPOSAL.md | 1.3 | **step 1400** |
| A Neo BASIC Player on AROS | BASIC-EXPORT-PROPOSAL.md | 1.3 | **step 1401** |
| A local adapter for the Neo Assistant, trained on your own documents | BRAIN.md | 1.2 | **step 1402** |
| Optional classic Mac fonts in `FONTS:` (Sysfont, OFL; ChiKareGo2, CC BY) | SYSTEM7-REFERENCE.md | 1.0, if the owner wants them | **step 1398**, coded |
| Concept hardware (Glyph lights, solar charging, E Ink NeoPocket) | CONCEPT-COMPUTER.md | concept hardware | **steps 1403 to 1405**, kept apart from the OS |

Open questions with no step (decisions, not features): the 2.5D Room tagline, the Ask Neo motto, the nine word questions of TRANSLATION-REVIEW.md.

## Checked again on 30 December 2026

The owner asked: *"Add everything to roadmap that has no step, plus re-check after."* Checked on `main` at 3ec5648: every feature in sections 1 and 2 now shows its step in the tables above (the old NONE is kept in brackets as *was*). Every docs page was searched again for "no step", "no number", "idea only" and "without a number", and every step number of ROADMAP-1.0 and ROADMAP-1.3 was checked for a second use.

| What was found | What was done |
| --- | --- |
| No planned feature is left without a step | Nothing new to number. The last numbers are still 1436 to 1441 (icon sets); next free step **1442** (1476 after the other plans of the same day: 1442 to 1451 LumaOS, 1452, 1453 to 1475) |
| **1402 repeated 1037** (the personal adapter for the Neo Assistant was numbered twice, on 23 and 25 December 2026) | Merged into **1037** (3 pm, planned for 1.2); 1402 stays empty; the 25 December size note is corrected (1.2 grows by 3 pm, not 5) |
| Old "no step" lines in ADVANCED (Amithlon), BASIC-EXPORT-PROPOSAL (Neo in a browser tab, Player on AROS), BRAIN (the adapter) and ADDITIONS-REVIEW (Warp3D) | Now point to 1399, 1400, 1401, 1037 and 580 with 1003 to 1011 (SR and EN) |
| Four open pull requests could not merge because main moved on (same lines changed): #210 BOOPSI, #234 Sculpt OS 779 to 785, #247 Knowledge Library in FEATURES, #291 next free step | main merged into each, both sides kept: #234 brings 779 to 785 and SCULPT.md into main, #247 the FEATURES 3h section, #210 the decision note in `LIBS:` with 1327 to 1329, #291 now points to the current next free step |
| A step number used twice for different things | None left. Numbers that appear twice in ROADMAP-1.0 are the same step in a second table (end user and customisation, graphical output, version moves), which is intended |

**Still open, decisions and not features (no step needed):** the 2.5D Room tagline (DESK-25D.md), the Ask Neo motto (BRAIN-ASKNEO.md), the nine word questions of TRANSLATION-REVIEW.md. The row *Fixes from every new Threadripper report* in group 1 stays without a number on purpose: it is a standing rule for every round, not a feature.
