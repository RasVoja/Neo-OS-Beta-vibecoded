# Review of the owner's additions: does each one fit NBPOS, and when?

*Neo Boing Platinum OS (NBPOS). Analysis only, 2 December 2026: no code and no ISO changed. Srpski: [ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md).*

Progress at the time of writing: steps 1 to 138 done (ISO `S-138`, 30 November 2026). Steps up to **418** are already planned, so the new proposals below start at **419**. Groups are the ones in [ROADMAP-1.0.md](ROADMAP-1.0.md) (1: what stops testing on the owner's PC, 2: the ISO milestone, 3: data and help, 4: themes and skins, 5: advanced ideas, 6: kept apart).

## Approved, 3 December 2026: final step numbers

The owner approved the proposal. Steps 419 to 430 were taken meanwhile by other plans (SysInfo, Eye candy), so the approved steps get new numbers, **572 to 581**. Two proposals were dropped as duplicates: the Future Shock effects are already the Eye candy plan (steps 425 to 435, [EYE-CANDY.md](EYE-CANDY.md)), and the Hollywood Show mode is already Neo BASIC in the Hollywood style (steps 510 to 518). The table below still shows the first proposal numbers; this list is the one that counts.

| Step | Was | What | Group | About |
| --- | --- | --- | --- | --- |
| 572 | 420 | Crystal look by DJ Nick, only with his written permission and files | 4 | 1 pm |
| 573 | 421 | Per-program look in Theme Central (MUI style), `ENVARC:` | 4 | 1 pm |
| 574 | 423 | Dot look and the light strip on the Bar (Nothing) | 4 | 1.5 pm |
| 575 | 429 | `VOODOO` egg in Neo DOS, no 3dfx art | 4 | 0.2 pm |
| 576 | 430 | Slogan of the day | 4 | 0.3 pm |
| 577 | 422 | Offline day and the Paper look (Mudita) | 5 | 1 pm |
| 578 | 424 | Time-zoom calendar (Balmuda) | 5 | 1 pm |
| 579 | 425 | Energy page in Meter (Puma Phone) | 5 | 1 pm |
| 580 | 426 | Warp3D and MiniGL in the Amiga layer | 5 | 3 pm |
| 581 | 428 | Neo Everywhere ARM profile, untested until an ARM tester reports | 5 | 4 pm |

Together about **14 person-months**, not yet in the 5 350 pm estimate. Next free step: 582.

**Update, 23 December 2026** ([ADDITIONS-MAPPING.md](ADDITIONS-MAPPING.md)): 572 to 581 are in [FEATURES.md](FEATURES.md) now. Two older numbers below are out of date: Theme Central is step **439** (382 to 388 are the Roots look), and the Meter as gauges is part of Brass Works, now step **1040** (387 is the Roots sounds and the 18+ corner). Next free step today: **1324**.

## Short summary

- **Already covered, no new step:** themes in general, KDE, Intel Arc, OpenGL as such, MUI as a toolkit idea. They are in the roadmap; this page only points to the steps.
- **Worth adding to 1.0 (12 new steps, 419 to 430, about 19 person-months):** the Future Shock effects style, the Crystal look by DJ Nick (needs his permission), per-program looks in the MUI way, an Offline day (Mudita), a Dot look with status lights (Nothing), a time-zoom calendar (Balmuda), an energy page (Puma Phone), Warp3D in the Amiga layer, a Show mode for Neo BASIC (Hollywood), the Neo Everywhere ARM profile, the `VOODOO` egg and a retro slogan line.
- **Concept hardware only (Group 6):** physical Glyph-style lights, solar charging, the E Ink NeoPocket and the small Balmuda-like case. They stay in [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md).

## Item by item

| # | Addition | Fits 1.0? | What Neo takes | Phase | Inspired by (name, platform, year) |
| --- | --- | --- | --- | --- | --- |
| 1 | **Themes** | Yes, already planned | Nothing new: 148 to 149, 267, 285, 304 to 324, 376 to 385, 412 to 418 | Group 4 | See [THEMES.md](THEMES.md) |
| 2 | **Effects** (Future Shock) | Yes, as an option | **Step 419**: one switch *Retro* ↔ *Future Shock*; zoom open and close, lamp-style minimise, fade, live shadows, optional wobbly windows and a sliding desk switch. *Reduced motion* always wins, off by default on a Raspberry Pi 5 | Group 4, after the compositor | Compiz Fusion (Linux, 2006 to 2007); Genie minimise (Mac OS X 10.0, Apple, 2001); KWin desktop effects (KDE 4.0, 2008); AmigaOS 4.1 compositing (Hyperion, 2008) |
| 3 | **DJ Nick, Future Shock / Crystal theme** | Yes, only with written permission | **Step 420**: Crystal look (glass windows, the Crystal sound theme that already exists, Dijana as host; the Snake was dropped on 5 December 2026) for the Future Shock style; until permission and the original files arrive, an empty slot | Group 4, blocked on permission | Crystal theme by DJ Nick (Deetronic Design Studio, AmigaOS 4, 2013) |
| 4 | **Amiga MUI** | Yes, the toolkit idea is planned | Already: Neo Kit gadgets 222 to 228, window as data (THEMES S2), Meter gauges 387. New **step 421**: each program's look (gadgets, fonts, colours, frames) set by the user in Theme Central, saved in `ENVARC:` | Group 4, after 383 | MUI per-application settings (Stefan Stuntz, Amiga, 1993); Zune (AROS, 2000s) |
| 5 | **KDE** | Yes, already planned | Nothing new: KDE Connect (phone link), KIO-style remote folders, Qt colours from the theme file for Linux box programs | Groups 4 and 5 | KDE (1996), KDE Connect (2013) |
| 6 | **Balmuda** | Partly | **Step 424**: a time-zoom calendar, one timeline zoomed from hour to year by scroll or pinch, in the Calendar of the everyday apps. The small rounded case is concept hardware | Group 5 (everyday apps) | BALMUDA Phone and its Scheduler app (BALMUDA, Japan, 2021) |
| 7 | **Mudita** | Yes | **Step 422**: *Offline day*: one switch or a schedule turns off the network, notifications and feeds for set hours; alarms and calls from favourites stay. Adds a calm, E Ink-friendly *Paper* look (no animation, few redraws). Builds on the Calm level (404), does not repeat it | Group 5 | Mudita Pure (Mudita, Poland, 2021); Mudita Kompakt offline mode (2024); Light Phone II (2019) |
| 8 | **Nothing** | Yes, the look; lights are concept | **Step 423**: *Dot look*: dot-matrix font, monochrome widgets, one red accent; a thin light strip on the Bar that shows notifications and progress (on a PC on screen, keyboard LEDs optional through OpenRGB). Real Glyph lights on a case go to Group 6 | Group 4 | Nothing Phone (1), Glyph Interface and the dot-matrix Nothing OS style (Nothing, London, 2022) |
| 9 | **Puma Phone** | Partly | **Step 425**: *Energy* page in Meter: power draw (RAPL on x86, the PMIC on a Pi), battery or UPS, an *Eco* profile. Solar charging is concept hardware (NeoPocket) | Group 5; also feeds row 13 | Puma Phone with a solar panel (Sagem Wireless and Puma, 2010) |
| 10 | **OpenGL** | Yes, already planned | Nothing new: Vulkan 1.4 base, OpenGL through Zink, the compatibility path (OpenGL 2.1), step 407 | Groups 1 and 5 | Mesa Zink (2018) |
| 11 | **Warp3D** | Yes, in the Amiga layer | **Step 426**: Warp3D and MiniGL calls of Amiga programs mapped to OpenGL (then Vulkan through Zink); part of the AmigaOS feature set (steps 1003 to 1011 since 23 December 2026); the approved number is **580** (426 went to Eye candy) | Group 5, after the AROS layer | Warp3D (Haage & Partner, AmigaOS, 1998); MiniGL (Hyperion, AmigaOS, early 2000s, to be checked); Warp3D Nova (AmigaOS 4.1, 2016) |
| 12 | **Intel Arc** | Yes, already top priority | Nothing new: the owner's Arc B580 (xe driver, Linux 6.12+), 1920 × 1080 fallback, AV1 encode in steps 286 to 291 | Group 1 | Intel Arc Alchemist (2022), Battlemage B580 (December 2024) |
| 13 | **Hollywood** | Yes, as a mode of Neo BASIC | **Step 427**: *Show mode*: one script makes a presentation, kiosk or small game with sprites, sound and video, and exports a program for NBPOS and Linux. Hollywood itself is commercial; its Linux version can run in the Linux box | Group 5, after Neo BASIC 258 to 269 | Hollywood (Andreas Falkenhahn, Airsoft Softwair, Amiga, 2002); AmigaVision (Commodore, 1990); Scala Multimedia (Amiga, 1990s) |
| 14 | **ARM for Africa, Asia and Latin America** | Yes, but ARM is **untested** | **Step 428**: *Neo Everywhere* profile on cheap ARM boards: offline knowledge pack (Kiwix: Wikipedia and lessons), updates from a USB stick and small delta updates on slow links, a data saver, language packs first for Swahili, Hausa, Yoruba, Amharic, Hindi, Bengali, Indonesian, Vietnamese, Spanish, Portuguese and Quechua, one shared classroom computer, and the Energy page (425) for solar or battery power. Offline Open Translation helps here | Docs now; code in Group 5 after an ARM tester reports | One Laptop per Child XO (OLPC, 2007); Raspberry Pi (2012); Kiwix (2007); Endless OS (Endless, 2016); RACHEL offline server (World Possible, 2010s, to be checked) |
| 15 | **3dfx easter egg** | Yes, small | **Step 429**: `VOODOO` in Neo DOS: a spinning, drawn *Neo 3D* splash in the style of a 1990s 3D card, the line *SLI: two Dijanas draw every other line*, and a wink to the Glide retro mode. No 3dfx logo or trademark art | Group 4 (eggs) | 3dfx Voodoo Graphics start splash (3dfx Interactive, PC, 1996); Voodoo2 SLI (1998) |
| 16 | **Retro slogans** | Yes, small | **Step 430**: a *slogan of the day* in About, at boot and in one screensaver, in the voice of 1980s ads, all Neo's own lines (Neo Zen and the leitmotiv stay as they are; Osternostalgie keeps its own lines in 412) | Group 4 | "Only Amiga makes it possible" (Commodore, 1980s); "Power Without the Price" (Atari, 1985); Sinclair QL ads (1984) |

## Proposed phases

| When | Steps | Why |
| --- | --- | --- |
| **Now** (Group 1 and 2) | none new | The ISO test on the owner's PC (Arc B580) comes first |
| **With the themes** (Group 4) | 419, 420, 421, 423, 429, 430 | They need the compositor and Theme Central (382 to 385); 420 waits for DJ Nick's permission |
| **Everyday apps and calm** (Group 5, early) | 422, 424, 425 | Small, useful on every PC, no new hardware |
| **Advanced** (Group 5, later) | 426, 427 | Need the AROS layer and Neo BASIC first |
| **When ARM is tested** | 428 | ARM stays *untested, unfixed* until a Pi 5 or other ARM tester reports |
| **Concept hardware** (Group 6) | none | Glyph lights, solar panel, E Ink NeoPocket, small case |

New steps together: about **19 person-months** (419: 2, 420: 1, 421: 1, 422: 1, 423: 1.5, 424: 1, 425: 1, 426: 3, 427: 3, 428: 4, 429: 0.2, 430: 0.3). Not yet added to the 5 350 pm estimate. Each one, once approved, follows the usual rule: documentation SR and EN, the Unique / Inspired features list, the roadmap, and a demo page and video at the next milestone.
