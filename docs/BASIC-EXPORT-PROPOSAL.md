# Neo BASIC, visual coding and export: a proposal

**English** · [Srpski](BASIC-EXPORT-PROPOSAL.sr.md) · Proposal, 23 December 2026 · **[1.0, 1.1, 1.2]** · In the roadmap since 23 December 2026 (steps 976 to 990)

The owner asked (23 December 2026): *"We took a web app export idea from Hollywood and Amiga Anywhere. Does it apply to BASIC or to the whole OS, is it a unique feature, and how do we promote it? Is there anything more we can take from Visual Basic, CanDo, AMOS and HyperCard for DreamCatcher and our BASIC? The idea is to have an easy and powerful BASIC, its visual form (visual coding) and its use in mind maps and across the OS; ideally BASIC and visual coding become Neo programs, but can also be exported to every other platform (an almost platform-independent encoding)."*

This page answers the four questions and proposes steps **976 to 990**. The owner said yes the same day (*"Write to roadmap, enable any licensing, we cannot restrict to GPL unless user choice is to be FLOSS"*), so the steps are now in [ROADMAP-1.0.md](ROADMAP-1.0.md). They were first proposed as 972 to 986 and are numbered **976 to 990**, because 972 to 975 went to internet from the phone (PR #281) the same day. It builds on [NEO-BASIC.md](NEO-BASIC.md) (sections 9 to 11: H1 to H14, V1 to V6, M1 to M6, steps 510 to 518), [MORPHOS.md](MORPHOS.md) (P3 Neo Anywhere, steps 353 and 354), [DREAMCATCHER.md](DREAMCATCHER.md) and [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) (item 33).

Rules that apply to every proposed step: everything is reachable from the **GUI, Neo DOS and Neo BASIC**; every function has a **graphical output** (a window, not only a DOS line); a new function gets a **start menu entry or icon and a pull-down menu item**; ideas are added to **existing programs**, not new apps; shared code goes into **LIBS:**. Shortcuts use the **Win** key.

## Short answers

| # | Question | Short answer |
| --- | --- | --- |
| 1 | BASIC only, or the whole OS? | Today it is wider than BASIC but narrower than the OS: `MAKE APP FOR "web"` (H8, step 513) is Neo BASIC, while **Neo Anywhere** (P3, steps 353 and 354) already covers tiles, Kids' room games, screen savers and compiled Neo BASIC. Proposal: make Neo Anywhere an **OS service** with one package format that every *small* program can use. The OS itself (Fortress, drivers, the desk) stays native and is not exported |
| 2 | Is it unique, how to promote it? | **Export alone is not unique**: Hollywood, AOZ Studio, LiveCode and Decker already export. What is unique, as far as we know, is the **combination inside an OS**: one program with five faces (text, blocks, flow, stage, mind map), in Serbian or English keywords, that runs at native speed on NBPOS and goes out as one file to the web and other systems, always with its source inside. Promote it with a 60-second demo and the line *"Make it in Neo, play it anywhere"* |
| 3 | What more from Visual Basic, CanDo, AMOS, HyperCard? | Fifteen ideas (table in section 3): the property panel and double-click to code (VB), pick-a-command scripting and an automatic script port (CanDo), the tile map editor and the debugger view (AMOS), user levels, cards and backgrounds, messages that bubble up and "look inside" (HyperCard). For mind maps and the OS: **a map you can play** and **blocks for macros and rules in every program** |
| 4 | Neo programs and export everywhere? | Yes. The **text is the truth** (plain Neo BASIC, readable everywhere), **WebAssembly is the portable fast form**, and a small **Neo runtime** gives graphics, sound, input and forms. One `.neoapp` file runs natively on NBPOS (x86_64 and ARM), in a browser, and on Windows, macOS and Linux through the free Player; phones in 1.2 |

## 1. Does the export idea apply to BASIC or to the whole OS?

| What | What the docs say today | Proposal | Source (platform, year) | Serbian angle |
| --- | --- | --- | --- | --- |
| Neo BASIC programs | `MAKE APP` for NBPOS, then `FOR "linux"`, `"windows"`, `"web"`; Neo BASIC Player and `.nbas` applets (H7, H8, step 513) | Keep, and make it use the common `.neoapp` format (step 976) | Hollywood cross-compiling and `.hwa` applets (Airsoft Softwair, Amiga, 2002 on) | A child's game in Serbian keywords opens in English for a friend abroad (step 815) |
| Visual views (blocks, flow, stage, event sheet) | Views over the same text (V1 to V6) | They export automatically, because they *are* the text | Scratch projects packed as HTML by TurboWarp Packager (2020s, to be checked) | Block labels in Latin and Cyrillic |
| DreamCatcher boards | A board becomes a Neo BASIC skeleton (M1 to M6) | A board can also be **played** as a story, quiz or lesson and exported the same way (step 985) | HyperCard stacks (Apple, Mac, 1987) | A school map of *Srpske narodne bajke* becomes a clickable story |
| Small Neo programs: tiles, Kids' room games, screen savers, school exercises | Neo Anywhere WebAssembly packages (P3, steps 353 and 354) | Same runtime, same package, one export wizard (steps 976, 977) | Tao Group VP and intent (1998); Amiga Anywhere (Amiga Inc., 2001, to be checked) | Neo School exercises shared with a class that uses other computers |
| Macros and rules inside programs | `neo-basic.library` macros (step 865) | Macros stay inside their program; they can be shown as blocks (step 984), but are not exported apart from it | VBA (Microsoft, 1993) | |
| Large programs (Quill, NeoFilm, Cabinet) | Native | Stay native; no export | | |
| The OS itself | HTML demos of the desk exist ([html/](html/)) | Not exported. The browser demos stay demos; a real NBPOS in a browser tab would need an x86_64 emulator in WebAssembly and is now step **1400** (1.3, since 25 December 2026) | | |

**Answer:** the export is not only for BASIC. It is an **OS service for small programs** (made in Neo BASIC, in a visual view, from a DreamCatcher map, or as a tile), with one package and one wizard. Big programs and the OS stay native.

## 2. Is it a unique feature, and how to promote it?

Honest comparison first, as [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) requires:

| What comes closest | What it does | What it does not do | Source |
| --- | --- | --- | --- |
| **Hollywood** | One script to more than ten systems, applets for a player | Proprietary; no blocks or mind map; not part of an OS | hollywood-mal.com (read 30 November 2026) |
| **AOZ Studio** | AMOS-style BASIC turned into HTML5 and JavaScript | No native OS around it; no mind map; web is the main target | François Lionet, 2019 on ([github.com/Francaoz/AOZ-Studio](https://github.com/Francaoz/AOZ-Studio)) |
| **LiveCode** (earlier Revolution) | HyperCard-like stacks to Windows, macOS, Linux, phones and HTML5 | Its open source edition ended (2021, to be checked); not part of an OS | LiveCode Ltd., 2001 on |
| **Decker** | HyperCard-like decks, saved as one HTML file that runs in any browser | No native fast path, no BASIC, no blocks | John Earnest, 1.0 in 2022, MIT licence ([github.com/JohnEarnest/Decker](https://github.com/JohnEarnest/Decker)) |
| **Scratch / MakeCode** | Blocks for children, web export | Blocks only (or blocks and JavaScript); not part of an OS | MIT 2007, Microsoft 2016 |
| **Godot, GameMaker** | Export of games to many systems | Game engines, not a first language for everyone | 2014, 1999 |

**So the claim is the combination**, as far as we know no system does all of it:

| # | Part of the claim | Neo step |
| --- | --- | --- |
| U1 | The first language **comes with the OS**, starts in a window, in the user's own language (Serbian Latin, Cyrillic or English keywords) | 258, 815 |
| U2 | **One program, five faces**: text, blocks, flow, stage and a mind map, always the same file | 515 to 517 |
| U3 | The same program runs at **native speed** on NBPOS (translated once on install) **and** goes out as **one file** to the web, Windows, macOS and Linux | 353, 513, 976, 977 |
| U4 | **The source travels with it**: anyone can press *Look inside* and learn from it, unless the author turns it off | 976 |
| U5 | The same **permission card** and sandbox on NBPOS and in the Player | H9 |
| U6 | The same blocks drive **macros and rules in every program** of the OS | 865, 984 |

Proposed new line for [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) (number 36, after the owner's yes): **"Make it in Neo, play it anywhere"**: *a program made in text, blocks, a flow, a stage or a mind map is one file that runs natively on NBPOS and in any browser or other system, with its source inside*. Closest: Hollywood, AOZ Studio, LiveCode, Decker (each does one part, none inside an OS).

**How to promote it** (fits the plan in the promotion doc; nothing is posted without the owner's go):

| # | Idea | What | Serbian angle |
| --- | --- | --- | --- |
| R1 | **Slogan** | *"Make it in Neo, play it anywhere."* / *"Napravi u Neu, igraj bilo gde."* Short form for posters: *"Write once, share as a link."* Goes with the existing lines *3 ways to do things* and *An OS that grows with you* | Serbian first in the Serbian promo |
| R2 | **60-second video** | A map of a small game in DreamCatcher › blocks › text › Export › the game opens in a phone browser from a link | A child voice in Serbian, captions in English |
| R3 | **Browser demo on GitHub Pages** | The exported game itself is the demo: people play it before they install NBPOS. The link goes on the repo README | Game in the Srbija look |
| R4 | **"Send it to grandma"** | School story: a pupil makes a quiz in Neo School and sends one file or link to family who use Windows or a phone | *"Pošalji baki"* |
| R5 | **Listing in a magazine, the 1980s way** | Export as a printed listing with a QR code that imports the program (step 988), a nod to the type-in listings of *Računari u vašoj kući* and *Svet kompjutera* | Serbian computer magazines of the 1980s; Galaksija BASIC (Voja Antonić, 1983) only as history, never as "successor" |
| R6 | **Amiga and retro forums** | "Hollywood, AMOS and HyperCard ideas in an open OS": the AOZ and Hollywood communities will understand it at once | |

## 3. What more to take from Visual Basic, CanDo, AMOS and HyperCard

Ideas already in the docs are not repeated: events (H4), buttons from areas (H5, credited to HyperCard), forms from a file (H10), the stage (V3, credited to CanDo and HyperCard), AMAL paths (V5), objects like AMOS banks (H1), macros like VBA (865).

| # | Idea | In Neo | Where it lives (GUI, Neo DOS, Neo BASIC) | Inspired by (platform, year) | Serbian angle | Step |
| --- | --- | --- | --- | --- | --- | --- |
| VB1 | **Property panel** | Click any object on the stage, a block or a map node: a panel shows its properties (name, text, colour, position, picture) and you change them there or in code as `button1.text` | Neo BASIC IDE › View › Properties; `PROPS button1`; `button1.text = "Pucaj"` | Visual Basic 1.0 properties window (Microsoft, Windows, 1991) | Property names in Serbian or English with the keywords (815) | 979 |
| VB2 | **Double-click to code** | Double-click a button on the stage and the editor opens its `ON CLICK` procedure, already written | Stage view; Edit › Go to event | Visual Basic event procedures (1991) | | 979 |
| VB3 | **Change while paused** | Freeze a running program (Win+Pause, B54), change a line, continue without starting again | Neo BASIC window; `CONTINUE` | Visual Basic break mode and edit and continue (1990s, to be checked); HyperCard message box (1987) | | 979 |
| VB4 | **Word completion in two languages** | Typing `ŠTA` offers `ŠTAMPAJ`, `button1.` lists its properties, with a one-line help | Editor; Settings › Neo BASIC › Completion | IntelliSense, Visual Basic 5 (Microsoft, 1997) | Finds `čaša` when you type `casa` | 980 |
| VB5 | **Record a macro as Neo BASIC** | The *Watch me* recorder (Lux) can also write Neo BASIC, which then shows as blocks | Any program › Tools › Watch me; `RECORD MACRO` | Excel macro recorder with VBA (Microsoft, 1993) | | 983 |
| C1 | **Pick a command, no typing** | A panel between blocks and text: choose a command from a list, fill in its blanks in a small form, the correct line appears | Neo BASIC › Insert › Command | CanDo script editor with requesters (Inovatronics, Amiga, 1989) | Command list in Serbian or English | 980 |
| C2 | **Every program gets its own script port** | A Neo BASIC program gets a Lux port by itself, so Neo DOS and other programs can talk to it (`ADDRESS MYGAME "score"`) | Automatic; `PORT "name"` to rename | CanDo decks with ARexx (Amiga, 1989); ARexx (1987) | | 983 |
| C3 | **Cards and a deck** | The stage view's pages are *cards* in a *deck*; each card has objects with their own event scripts | Stage view › Cards | CanDo cards and decks (1989); HyperCard (1987) | | 982 |
| A1 | **Tile map editor** | `MAP EDIT` opens a tile map mode in NeoPhoto (not a new program); a tile map is an object you scroll and collide with | NeoPhoto › Mode › Tile map; `MAP EDIT 1`, `SHOW MAP 1` | AMOS map editor TOME (Amiga, early 1990s, to be checked); AMOS sprite and icon editors (1990) | A tile set of Kalemegdan and Belgrade streets for school games | 986 |
| A2 | **Object and screen inspector** | While frozen, see every sprite, layer and screen with its number and place, and click one to open it in the property panel | Freeze panel › Objects; `OBJECTS` | AMOS Professional monitor (Europress, 1992) | | 986 |
| A3 | **Easy mode** | A smaller Neo BASIC with big words and a tutor, for the Kids' room and the first lessons | Profile Kid › Neo BASIC opens in Easy mode | Easy AMOS (Europress, 1992) | Lessons in Serbian first | 981 |
| A4 | **Old listings come back** | Import AMOS and STOS listings as text (common commands mapped, the rest marked), plus QBasic and the BASICs of 8-bit machines for learning | Neo BASIC › File › Import listing; `IMPORT "game.asc"` | AMOS Professional source published (2020, licence to be checked); AOZ Studio's AMOS mode (2019 on) | Type-in listings from Serbian magazines of the 1980s | 987 |
| HC1 | **Levels of use** | Five levels: *Look*, *Type*, *Draw*, *Build*, *Code*. The level hides what you do not need yet and ties to the profiles (kid, normal, pro) | Neo BASIC › View › Level; `LEVEL 3` | HyperCard user levels 1 to 5 (Apple, 1987) | Level names: *Gledam, Pišem, Crtam, Slažem, Programiram* | 981 |
| HC2 | **Messages that bubble up** | A click goes to the object, then its card, the deck, the program and last the system; one `ON CLICK` on the card handles all its buttons | Neo BASIC events (H4) | HyperCard message passing (1987) | | 982 |
| HC3 | **Backgrounds** | Objects on a *background* are shared by many cards (a menu, a score) | Stage view › Background | HyperCard backgrounds (1987) | | 982 |
| HC4 | **Plain-word synonyms** | `GO NEXT CARD`, `PUT score INTO FIELD 1`, and the Serbian `IDI NA SLEDEĆU KARTU`, `STAVI poeni U POLJE 1`, next to the classic forms | Language, with 815 | HyperTalk (Dan Winkler, Apple, 1987) | Full Serbian sentences, Latin and Cyrillic | 982 |
| HC5 | **Look inside** | Every `.neoapp` carries its source; *Look inside* (Win+I on a running program) opens it read-only. The author can turn it off, and the Player shows that it is off | Cabinet right-click › Look inside; `LOOK INSIDE "game.neoapp"` | HyperCard stacks open to everyone (1987); Decker (2022) | | 976 |

**For mind maps and across the OS:**

| # | Idea | In Neo | Inspired by (platform, year) | Serbian angle | Step |
| --- | --- | --- | --- | --- | --- |
| D1 | **Play this map** | DreamCatcher › *Play this map*: every node becomes a card, links become buttons; a board plays as a story, a quiz, a lesson or a kiosk, and exports like any `.neoapp` | HyperCard stacks (1987); AmigaVision (1990) | A Neo School map of *Nikola Tesla* or *Ivo Andrić* as a quiz | 985 |
| D2 | **Node scripts** | A node can carry a small Neo BASIC script (`WHEN DONE`, `WHEN OPENED`), shown as blocks: *when this task is done, put a note in the Inbox*. The Brain may suggest a script, but never changes one by itself | CanDo object scripts (1989); HyperCard (1987) | | 985 |
| D3 | **Blocks for every macro and rule** | `neo-blocks.library`: the blocks view and the event sheet (V1, V4) for macros in Quill, rules in Cabinet and Magellan, the Startup Editor and DreamCatcher node scripts; the same blocks a child knows from Neo BASIC | Scratch (2007); Blockly (Google, 2012); Apple Shortcuts (2018) | One set of block words in Serbian and English for the whole OS | 984 |

## 4. Neo programs, and export to every platform

**Yes.** The plan in one table:

| Layer | What | Why | Source (platform, year) |
| --- | --- | --- | --- |
| **Truth: the text** | Plain Neo BASIC in UTF-8, stored in one keyword language and shown in either (815). Blocks, flow, stage and map are views of it | Text is the most platform-independent encoding there is: it can be read, diffed, printed and typed in again in fifty years | BASIC listings (1964 on); Leo outlines (about 1996) |
| **Fast portable form** | The program compiled to **WebAssembly** with WASI | One file for x86_64, ARM and the browser; near-native speed; a sandbox | WebAssembly (W3C, 2017); Tao VP (1998) |
| **Neo runtime** | A small runtime library for graphics, layers, sound, input, timers, files the Lock rules allow, and forms (a light Neo Kit, step 978) | The same program sees the same API everywhere | Hollywood Player (2002 on); Java runtime (1995) |
| **Package** | `.neoapp`: one file (zip) with the source, the `.wasm`, pictures, sounds, fonts, catalogs (SR Latin, SR Cyrillic, EN), an icon and a manifest (name, author, licence, permissions, "needs NBPOS" list) | One drag to copy; RISC OS spirit | RISC OS `!Run` (1988); Hollywood one file (2002) |

| Target | How it runs | Version |
| --- | --- | --- |
| NBPOS x86_64 and ARM | Translated once into native code on install (Wasmtime and Cranelift, step 353), full Neo services (Datatypes, Lux, `ENV:`, DreamCatcher) | 1.0 |
| Web | One self-contained HTML file (runtime, `.wasm` and data inside), runs offline in any modern browser | 1.0 |
| Windows, macOS, Linux | The free **Neo Player**, or a single file with the Player and the program joined | 1.0 (Linux, Windows), macOS to be checked (signing) |
| Android and iOS | Neo Player for phones; iOS through a web app first, since shops limit runtimes | 1.2 |
| AROS and classic Amiga | Only as an idea for 1.3: a Player on AROS ([AROS pack, steps 807 to 815](ROADMAP-1.0.md)); now step **1401** (since 25 December 2026) | planned |

**What does not travel:** what needs the OS itself (Lux ports to other Neo programs, Datatypes beyond common formats, `ENV:`, live DreamCatcher boards, Neo DOS commands). The manifest lists it, the export wizard says in plain words *"These 2 things work only on NBPOS: ..."*, and the program can check `ON NBPOS` to offer a simpler path.

**Licence (decided by the owner, 23 December 2026):** the author of an exported program picks **any licence**, closed or open. NBPOS, the Player and the runtime stay GPLv3, and the part of the runtime that goes inside an exported file carries a **runtime exception** (as the GCC Runtime Library Exception, 2009), so GPLv3 is never forced on a program. A program is FLOSS only when its author chooses a FLOSS licence; the export wizard (977) asks, with GPLv3, MIT and "all rights reserved" as quick choices.

## Steps 976 to 990 (in the roadmap since 23 December 2026)

| Step | Work | Where (GUI, Neo DOS, Neo BASIC) | Inspired by (platform, year) | Estimate | Version |
| --- | --- | --- | --- | --- | --- |
| 976 | **`.neoapp` package and Neo Anywhere as an OS service**: manifest, source always inside, *Look inside* (HC5), used by Neo BASIC, visual views, tiles, Kids' room games | Cabinet right-click › *Make a Neo Anywhere package*, Look inside; `ANYWHERE PACK`, `ANYWHERE RUN`, `ANYWHERE INFO`, `LOOK INSIDE`; `MAKE APP` writes `.neoapp` | Tao VP (1998); RISC OS `!Run` (1988); HyperCard (1987) | 2 pm | 1.0 |
| 977 | **Export wizard "Share outside Neo"**: web as one HTML file, Windows and Linux Player builds, the plain-words list of what will not work outside, the runtime exception | Neo BASIC › File › *Share outside Neo*; start menu › Neo BASIC › Share; `MAKE APP FOR "web"` | Hollywood (2002); Decker (2022); AOZ Studio (2019) | 2.5 pm | 1.0 |
| 978 | **Light Neo Kit for exports**: forms, buttons and the theme drawn on a canvas, so the Neo look travels | Automatic in exports; Settings › Export › Look | RapaGUI (Hollywood); MUI (Amiga, 1993) | 2 pm | 1.1 |
| 979 | **Property panel, double-click to code, change while paused** (VB1 to VB3) | Neo BASIC IDE › View › Properties; `PROPS`, `CONTINUE` | Visual Basic (1991); HyperCard message box (1987) | 2 pm | 1.0 |
| 980 | **Pick a command and word completion in two languages** (C1, VB4) | Neo BASIC › Insert › Command; Settings › Neo BASIC › Completion | CanDo (1989); IntelliSense (1997) | 1 pm | 1.0 |
| 981 | **Levels of use and Easy mode** (HC1, A3), tied to the profiles of 1.1 | Neo BASIC › View › Level; `LEVEL n` | HyperCard user levels (1987); Easy AMOS (1992) | 1 pm | 1.1 |
| 982 | **Cards, backgrounds, bubbling messages, plain-word synonyms** (C3, HC2 to HC4) | Stage view › Cards, Background; language | HyperCard and HyperTalk (1987); CanDo (1989) | 2 pm | 1.1 |
| 983 | **A script port for every program and the macro recorder writing Neo BASIC** (C2, VB5) | Automatic; Tools › Watch me; `PORT`, `RECORD MACRO` | CanDo with ARexx (1989); VBA recorder (1993) | 1 pm | 1.0 |
| 984 | **`neo-blocks.library`: blocks and event sheet for macros and rules in every program** (D3) | Quill, Cabinet, Magellan, Startup Editor, DreamCatcher › *Show as blocks*; `BLOCKS "macro"` | Scratch (2007); Blockly (2012); Apple Shortcuts (2018) | 3 pm | 1.1 |
| 985 | **Play this map and node scripts** in DreamCatcher (D1, D2) | DreamCatcher › Map › *Play this map*, node › Script; `PLAY MAP "Ideas/Quiz"` | HyperCard (1987); AmigaVision (1990) | 2 pm | 1.1 |
| 986 | **Tile maps in NeoPhoto and the object inspector** (A1, A2) | NeoPhoto › Mode › Tile map; freeze panel › Objects; `MAP EDIT`, `OBJECTS` | AMOS TOME and AMOS Pro monitor (1990s) | 1.5 pm | 1.1 |
| 987 | **Import of old listings**: AMOS and STOS text, QBasic, 8-bit BASICs for learning (A4) | Neo BASIC › File › Import listing; `IMPORT` | AOZ Studio AMOS mode (2019); AMOS Pro source (2020) | 2 pm | 1.2 |
| 988 | **Printed listing with a QR code** (R5): a readable listing that a phone camera or Neo's camera brings back in | Neo BASIC › File › Print listing; `LIST TO PRINTER QR` | Type-in listings in 1980s magazines | 0.5 pm | 1.1 |
| 989 | **Neo Player for Android and iOS** (web app first on iOS) | Share outside Neo › Phone | Hollywood Player for Android (2010s, to be checked) | 3 pm | 1.2 |
| 990 | **Demo and video** *"Make it in Neo, play it anywhere"* (map › blocks › text › export › browser), UNIQUE-FEATURES item 36, browser demo on GitHub Pages, at the next milestone | docs, `docs/html/en/demo/neo-anywhere.html`, `docs/html/sr/demo/neo-svuda.html` | | 0.5 pm | 1.0 |

**Sums (proposal):** 1.0 = 976, 977, 979, 980, 983, 990 = **9 pm**; 1.1 = 978, 981, 982, 984, 985, 986, 988 = **12 pm**; 1.2 = 987, 989 = **5 pm**; total **26 pm**. Written into ROADMAP-1.0 (SR and EN) with the size note and the inspirations row on 23 December 2026. Next free step: **1001** (991 to 1000 went to the Puma Phone style steps).

## Questions for the owner

Q2 is decided (any licence, runtime exception). The others follow our suggestion unless the owner says otherwise.

| # | Question | Our suggestion |
| --- | --- | --- |
| Q1 | Name of the service: *Neo Anywhere* / *Neo svuda*? | Yes, it already exists as P3 |
| Q2 | Runtime exception so exported programs can have any licence? | **Decided: yes** (owner, 23 December 2026) |
| Q3 | Should *Look inside* be on by default? | Yes, the author can turn it off |
| Q4 | Versions as above (9 pm in 1.0)? | Yes; if 1.0 is too full, 979 and 980 can move to 1.1 |
| Q5 | Slogan *"Make it in Neo, play it anywhere"* / *"Napravi u Neu, igraj bilo gde"*? | Yes, promo only |

## Sources

- [NEO-BASIC.md](NEO-BASIC.md) sections 9 to 11; [MORPHOS.md](MORPHOS.md) P3; [DREAMCATCHER.md](DREAMCATCHER.md); [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)
- Hollywood: hollywood-mal.com (read 30 November 2026)
- AOZ Studio: [github.com/Francaoz/AOZ-Studio](https://github.com/Francaoz/AOZ-Studio)
- AMOS Professional source: [amiga-news.de, December 2020](https://amiga-news.de/en/news/AN-2020-12-00082-EN.html), [Aminet AMOSProfessional](https://morphos.aminet.net/dev/amos/AMOSProfessional.readme)
- CanDo: [Randocity, "CanDo: an Amiga programming language"](https://randocity.com/2018/03/27/cando-an-amiga-programming-language), [Aminet CanDo 3.0 review](https://ftp.fau.de/mirrors/aminet/docs/rview/CanDo3.0.txt)
- Decker: [github.com/JohnEarnest/Decker](https://github.com/JohnEarnest/Decker), [Michael Tsai, Decker 1.0 (2022)](https://mjtsai.com/blog/2022/11/01/decker-1-0)
- Visual Basic, HyperCard, HyperTalk, Scratch, Blockly: general history; details marked "to be checked" where we could not confirm them
