# More in each program, not more programs

**English** · [Srpski](MORE-IN-EACH.sr.md) · Plan, 28 November 2026.

**The rule** (Vojin, 28 November 2026): NBPOS grows by giving the programs it already has more to do, not by adding new programs. We do not need two browsers, but one browser can have two web engines. A cleaning tool does not need its own icon when Caretaker can have a tab for it. Every idea below follows that rule. All of it is **[1.0]**: software only, on ordinary x86_64 and ARM computers.

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

| # | Program | What it gains | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| E1 | **Browser: two engines, one program** | WPE WebKit stays the main engine. If a page does not work, *Open this tab with the other engine* switches only that tab to a second engine, and the Browser remembers it for that site. The second engine is Servo once it is ready to embed; until then a Gecko view from the Linux box. One set of bookmarks, passwords (Keyring), history and Lock rules for both | Odyssey Web Browser, WebKit on MorphOS (2010s; also on AROS, detail to be checked); Microsoft Edge *IE mode*, a second engine per tab (2021), and the IE Tab add-on for Firefox (2006) | Vivaldi and Brave share one engine; Servo (embeddable, from 2023 under Linux Foundation Europe) |
| E2 | **Arcade: FinalBurn Neo next to ScummVM** | ScummVM is already in Arcade for adventure classics; **FinalBurn Neo** joins it for arcade boards. They are engines inside Arcade, not programs of their own: Arcade looks at the game and picks the engine (ScummVM for adventures, FinalBurn Neo for arcade boards, MAME for the rest). FinalBurn Neo is under a non-commercial licence, so it is an optional download from Treasury with the licence shown | Chrysalis, the MorphOS community pack that bundled such engines (year to be checked); RetroArch and its cores (2010) | OpenEmu (macOS, 2013), Batocera |
| E3 | **NeoPhoto: a pixel art mode** | One switch turns the photo editor into a pixel art editor: a limited palette (the 16-colour Neo icon palette, Amiga OCS 32 colours, or your own), a grid, brushes made from a piece of the picture, colour cycling, and an animation strip. **RAW photos** open through an import step (LibRaw) with exposure, white balance and lens fixes before editing | Deluxe Paint (Electronic Arts, Amiga, 1985); GrafX2 (Sunset Design, DOS, 1996, later open source and ported to AmigaOS, MorphOS and AROS); SilkRAW, a RAW converter for MorphOS (detail to be checked) | Aseprite (2001 on), Pro Motion, darktable (2009) for RAW |
| E4 | **Gramophone: a Production button** | **Production** opens, inside Gramophone, a software synthesizer, a step sequencer and the tracker. The tracker and the beatmaker planned in [MUSIC.md](MUSIC.md) (M4, M5) become this mode instead of separate programs; a finished song goes straight into the library | ProTrekkr (a tracker that grew from NoiseTrekker, 2000s, with builds for AROS, AmigaOS and MorphOS; detail to be checked); Amiga trackers from Ultimate Soundtracker (1987) on | GarageBand (2004), LMMS (2004), Renoise |
| E5 | **Caretaker: a Cleaning tab ("Neo Metlar")** | No new program: Caretaker gets a **Cleaning** tab, called Metlar in Serbian. It shows what can go and how much space it frees: temporary files, the Bin, old logs, caches, old system versions beyond the last two, duplicate downloads. Nothing is removed before you see the list; personal files are never touched without asking. For folder encryption it points to Lock (E7) | WitchCleaner, from the MorphOS Chrysalis pack (detail to be checked); macOS storage management (2016) | CCleaner (2004), BleachBit (2008, whose cleaning rules are open) |
| E6 | **DreamCatcher: tables** | A **Table** tab for simple records with links between them, no SQL: a record collection, class tasks, a lending list. Columns with types (text, number, date, picture, link to another table), forms, filters and saved views; export to CSV and ODS. Collection and SchoolDesk can open the same tables | MUIbase (Steffen Gutmann, Amiga, 1990s, grown from AmigaBase; later on MorphOS; detail to be checked) | FileMaker (1985), Microsoft Access (1992), LibreOffice Base, Airtable (2012) |
| E7 | **Lock: lock a folder** | Right-click a folder › **Lock**: its files are encrypted on the disk and open as usual while you are signed in; on another computer or a stolen disk they are unreadable. The key lives in Keyring, and a recovery key is printed or saved once. It is a Lock function, not a program | GiCryptoFileX on AROS One (detail to be checked); Windows EFS (Windows 2000), macOS encrypted disk images (Mac OS X, 2000s); Linux fscrypt (2015) underneath | Cryptomator (2016), VeraCrypt (2013). macOS FileVault encrypts the whole disk, not a folder |

## What this changes elsewhere

- [APP-NAMES.md](APP-NAMES.md): *Tracker* and the beatmaker are no longer separate programs; they are Gramophone's Production mode. Hydrogen stays an optional Linux box program for those who want it.
- [FEATURES.md](FEATURES.md) carries the rule in the Apps list: grow a program before adding one.

## Demo and video

No separate demo for this batch: each item is a mode of a program that will get its own demo when its program is coded. The rule is shown in the *Advanced features* demo's "Where each idea comes from" list.

## Coding steps and estimate

After step 250 ([NEO-DOS.md](NEO-DOS.md)):

| Step | Work |
| --- | --- |
| 251 | Browser: the second engine per tab and per site, shared bookmarks, Keyring and Lock rules |
| 252 | Arcade: FinalBurn Neo engine from Treasury, the engine chooser by game type |
| 253 | NeoPhoto: pixel art mode (palette, grid, brushes, colour cycling, animation strip) and RAW import through LibRaw |
| 254 | Gramophone: Production mode with synthesizer, step sequencer and the tracker (replaces the separate M4 and M5 programs); **first part coded** (round 13, 24 December 2026: `TRACKER`, REAL-PC-TEST 4ch) |
| 255 | Caretaker: the Cleaning tab, with a list before anything is removed **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 256 | DreamCatcher: Table tab, links between tables, forms, views, CSV and ODS |
| 257 | Lock: lock a folder (fscrypt), Keyring key, recovery key; **first part coded** (round 13, 24 December 2026: `VAULT`, REAL-PC-TEST 4ch) |

About **16 person-months**: browser engine 4, Arcade 0.5, NeoPhoto 3, Gramophone 3 (part of the earlier M4 and M5 estimate moves here), Cleaning 1, tables 3, folder lock 1.5.

See also [FEATURES.md](FEATURES.md), [APP-NAMES.md](APP-NAMES.md), [MUSIC.md](MUSIC.md), [GAMES.md](GAMES.md), [CREATIVE-APPS.md](CREATIVE-APPS.md), [DREAMCATCHER.md](DREAMCATCHER.md), [TASKS.md](TASKS.md).
