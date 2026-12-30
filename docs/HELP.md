# Help and user guide: inside the system, as HTML and as PDF

**English** · [Srpski](HELP.sr.md) · Plan, 27 November 2026

The owner asked that the user guide and help be as available as possible: **inside the system** as graphic messages and pictures of the interface, and **outside it** as HTML and PDF.

## Read the guide now

| | English | Srpski |
| --- | --- | --- |
| **User guide, start page** | [guide/html-en/index.html](../guide/html-en/index.html) | [guide/html-sr/index.html](../guide/html-sr/index.html) |
| The whole guide as one PDF | [NBPOS-guide-en.pdf](../guide/NBPOS-guide-en.pdf) | [NBPOS-vodic-sr.pdf](../guide/NBPOS-vodic-sr.pdf) |
| Beta manual of the desktop | [neo-manual-beta.html](html/en/neo-manual-beta.html) | [neo-prirucnik-beta.html](html/sr/neo-prirucnik-beta.html) |
| Feature list | [FEATURES.html](../guide/html-en/FEATURES.html) | [FEATURES.sr.html](../guide/html-sr/FEATURES.sr.html) |
| Games | [GAMES.html](../guide/html-en/GAMES.html) | [GAMES.sr.html](../guide/html-sr/GAMES.sr.html) |
| Creative apps (NeoFilm, NeoPhoto, Album) | [CREATIVE-APPS.html](../guide/html-en/CREATIVE-APPS.html) | [CREATIVE-APPS.sr.html](../guide/html-sr/CREATIVE-APPS.sr.html) |
| Music | [MUSIC.html](../guide/html-en/MUSIC.html) | [MUSIC.sr.html](../guide/html-sr/MUSIC.sr.html) |
| For children | [KIDS.html](../guide/html-en/KIDS.html) | [KIDS.sr.html](../guide/html-sr/KIDS.sr.html) |
| Bootable image and first boot | [BUILD-ISO.html](../guide/html-en/BUILD-ISO.html) | [BUILD-ISO.sr.html](../guide/html-sr/BUILD-ISO.sr.html) |
| System demos in the browser | [neo-demos.html](html/en/demo/neo-demos.html) | [neo-demoi.html](html/sr/demo/neo-demoi.html) |

The HTML pages open from a downloaded copy of the repository, a folder or a USB stick, with no server and no network. On GitHub, download the repository as a ZIP first, because GitHub shows HTML as source.

## One source, three forms

Every help page is written once, in Markdown, in English and in Serbian (`help/en/…`, `help/sr/…`), with pictures next to it. A build step makes the three forms from that single source, so they cannot disagree.

| Form | For | How |
| --- | --- | --- |
| **In the system** | Everyone, offline, at the moment of need | The Help program and context help (below) |
| **HTML** | Reading in any browser, on the web page, on another computer | `scripts/build-docs.sh html`: one page per topic, an index and a search box, no server needed, opens from a folder or a USB stick |
| **PDF** | Printing, sending, reading on paper | `scripts/build-docs.sh pdf`: the whole guide as one book, with contents and the pictures |

## Inside the system

1. **Help key.** One key (F1 and a button in the menu bar) opens help for what is on screen: the window, the dialog, the error.
2. **Graphic messages.** Instead of a wall of text, help shows a **picture of the real interface** with a numbered arrow or frame on the part being explained, and two or three short lines. The pictures are captured from the real system by a test (below), so they do not go out of date.
3. **"Show me".** Where a task is a few steps, the Help program can point at the real control (a frame pulses around it), one step at a time. It never clicks for the user.
4. **Dijana** reads the "Hint" level (as in [KIDS.md](KIDS.md)) and points to the right help page; she does not repeat it.
5. **Error messages** carry the NEO code and a link to the help page of that code. In Easy mode the code is behind "grown-up details".
6. **First start tour:** five short screens with pictures, skippable, available again from Help.
7. **Language.** Help follows the system language and changes with it while the system runs ([FEATURES.md](FEATURES.md)). If a page has no translation, it shows English and says so.
8. **Offline always.** Help is part of the image. No account, no network.
9. **Accessibility.** Every picture has a text description; pages work with the screen reader and the large profile; nothing important is only in a picture.

## Three layers of depth

- **Quick start** (one screen per program): what it is, the three things you will do first.
- **User guide** (a few pages per program): the tasks, with pictures.
- **Reference** (technical): shortcuts, formats, Neo DOS commands. This is the part for experts.

## Easy on top, power underneath

The owner's rule of 23 December 2026 (*"Ease of use, power is beneath."*, steps 1211 to 1217 in [ROADMAP-1.0.md](ROADMAP-1.0.md#versions-10-and-11-easy-on-top-power-underneath-steps-1211-to-1217)) shapes every help page and every tutorial:

| Where | On top (end user) | Underneath (power user) |
| --- | --- | --- |
| Help page of a program | *The easy way*: the one simple way in, in three steps with pictures | A box *Going deeper* at the end: the *Expert…* window, the Neo DOS command, the Neo BASIC statement, the `ENVARC:` file |
| Quick start and user guide | Only the simple way | One line *More in the Reference* with a link |
| Reference | | Every option, filter, command and file, with examples |
| Tutorials (first start, 758, 737) | Every lesson does the task the simple way first | The last card of each lesson, *Under the hood*, shows the same task from Neo DOS or Neo BASIC; it can be skipped |
| Prefs | Three to five choices per page | *Show expert options* adds the expert rows in place (step 1217), *Show as text* opens the file |

Words in help: *More…* and *Expert…* (SR *Više…* and *Stručno…*), never "advanced mode" or "pro mode". A help page that shows an expert option before the simple way is a bug, the same as a program that does it.

## Every program has the same first help page

"What this program is based on", with the same facts as About ([APP-NAMES.md](APP-NAMES.md)), then "How to start". Games begin with "How to play" ([GAMES.md](GAMES.md)).

## Help and search for the whole system (added 29 November 2026)

The owner's goal: help and search that are **more interactive, more attractive and more intuitive**, easy for beginners, and work at the level of the **whole OS**, not only inside the documentation.

- **One search box for everything.** Win+Space (the command palette) and the search field of the Help program look in one local index (Find): help pages, **menu items of the open program**, **Settings pages**, programs, Neo DOS commands, your files and the "If you are coming from…" pages. Results are grouped by kind: *Do it* (a setting or menu command, opened in place), *Learn it* (a help page), *Watch it* (a short video), *Open it* (a file or program).
- **Ask in your own words, in your own system's words.** Typing *Control Panel*, *Start menu*, *Finder*, *Workbench*, *Prefs* or *LOAD ""* finds the Neo thing that does the same job, with a line that says so (*In NBPOS this is Settings*). Works offline; spelling mistakes and Latin, Cyrillic or English words are all understood.
- **"Show me" from every result.** A result that is a place on screen can be pointed at: a frame pulses around the real control, one step at a time, and the user clicks it themselves. It never clicks for the user.
- **Try it safely.** Tutorial steps that change something run in a small practice folder, so a beginner cannot spoil real documents while learning.
- Inspired by: AmigaGuide hypertext help (Commodore, AmigaOS, 1992; year of the first release to be checked), Apple Guide with its coach marks that circle the real control (System 7.5, 1994), Apple Help Viewer (Mac OS 8.5, 1998), the Help menu search that finds menu items (Mac OS X 10.5 Leopard, 2007), the BeOS User's Guide in the browser (Be Inc., late 1990s; to be checked).

## First-start tutorial

- Runs by itself at the **first start**, after the Neo Starter Pack questions ([ADVANCED.md](ADVANCED.md), X11). Every screen can be skipped, and the whole tour can be stopped and resumed.
- Always available again from **Help › First steps** and from **Settings › Help and tutorial**.
- Short, interactive lessons with pictures of the real interface: move and close a window, the Bar and the Neo menu, find a file, save a document, change the language, make a first Time Traveller backup ([BACKUP.md](BACKUP.md)), meet Dijana.
- After the first lesson it asks one question, *Where are you coming from?*, and adds the matching page below to the tour.

**In the ISO today (step 142, 3 December 2026):** the first slice. At the first start the Welcome window shows a five-page tour (the desk, the Neo menu, Neo DOS, the looks, Dijana and Help) with *Show me*, *Skip* and *Next*; Skip or Done keeps `tour=done` in `ENVARC:`. Again from Help (first line), Neo menu › First steps and `TOUR` in Neo DOS; `TOUR AGAIN` brings it back at the next start. The practice folder, lessons with files and the *Where are you coming from?* question come with step 367.

## If you are coming from…

Pages that make the move easier: they show **what is the same, what is different and where things are now**, with a table of keys and a short video for each. They are written in English and Serbian and are part of help inside the system, the HTML guide and the PDF.

| Coming from | What the page shows |
| --- | --- |
| **Windows** | Start menu → Neo menu and Win+Space; taskbar → the Bar; Explorer → Cabinet; Control Panel → Settings; Ctrl+Alt+Del → Caretaker; drive letters → named volumes (`DH0:`, `USB0:`); File History → Time Traveller |
| **macOS and classic Mac OS** | The menu bar at the top stays; Finder → Cabinet; Spotlight → Win+Space; Time Machine → Time Traveller; First Desk theme for System 7 fans ([CLASSIC-MAC.md](CLASSIC-MAC.md)) |
| **Linux** | The Linux box for your programs (Flatpak); the shell → Neo DOS or the Linux shell; where `~/.config` went (`ENV:`); packages → Treasury |
| **AmigaOS, MorphOS, AROS** | Workbench → the Desk; CLI and Shell → Neo DOS with the same commands; Ctrl+Amiga+Amiga → **Shift+Alt+Alt** (soft reset), hard reset left Shift + right Shift + Esc; assigns, `ENV:`/`ENVARC:`, screens and screen drag; the Workbench and Ambient looks ([AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md), [THEMES.md](THEMES.md)) |
| **Sinclair QL, ZX Spectrum, Commodore 64 and 128** | Neo BASIC from SuperBASIC and NextBASIC, `LOAD`/`SAVE` habits, the ICE, Spectrum and GEOS looks, emulators in Arcade ([NEO-BASIC.md](NEO-BASIC.md), [THEMES.md](THEMES.md)) |
| **Consoles** (Neo Geo, CD32, 3DO and others) | The Arcade Hall with gamepad first, couch mode, the CD player in Gramophone ([GAMES.md](GAMES.md), [MUSIC.md](MUSIC.md)) |
| **Rare 8- to 32-bit computers** (Atari ST and 8-bit Atari, Acorn and RISC OS, MSX, Amstrad CPC, BeOS and others) | One page per family, written as the community asks for it: which look, which emulator, which habits carry over ([RISC-OS.md](RISC-OS.md), [BEOS-HAIKU.md](BEOS-HAIKU.md)) |

**Videos come from the promo section.** Each page shows the matching short video from [VIDEOS.md](VIDEOS.md) (for example *What the system owes the classics*, *From MorphOS*, *Neo DOS 0.4*); new feature videos are linked as they are made. Inside the system they play offline from the help pack.

## Help that keeps growing with the system

- Help, the tutorial and the *If you are coming from…* pages are **part of the OS**, not a separate download: they ship in the system image and are updated with every Renewal update as a **help pack**, so they never describe an older system.
- They are **reviewed regularly**: at every release, and whenever a feature changes how something is done, the matching help page, its pictures and, at milestones, its video are updated in both languages.
- Users can say *This page did not help* from any help page; the note stays on the computer until the user chooses to send it.

## Coding steps 366 to 369 (about 12 person-months)

| Step | What |
| --- | --- |
| 366 | System-wide search for help: one Find index for help pages, menu items, Settings pages, programs, Neo DOS commands and files; results by kind (*Do it*, *Learn it*, *Watch it*, *Open it*); words from other systems map to Neo names |
| 367 | The interactive first-start tutorial with "Show me", the practice folder, stop and resume; from Help and Settings |
| 368 | The *If you are coming from…* pages for Windows, macOS, Linux, AmigaOS/MorphOS/AROS, QL/Spectrum/Commodore, consoles and rare computers, SR and EN, with key tables |
| 369 | Videos from the promo section inside help (offline), help packs through Renewal, the review checklist for every release, *This page did not help* |

## Manuals by version (steps 733 to 737, added 12 December 2026)

The owner said yes (12 December 2026) to manuals for every program, in three stages. They use the three layers above and the one source; steps 366 to 369 stay as they are.

| Version | Step | What the user gets | Where | About |
| --- | --- | --- | --- | --- |
| 1.0 | 733 | A short Help page in every shipped program, SR and EN: what it is, what it is based on, the first three things, the keys | F1, pull-down Help › This program, Neo DOS `HELP <program>` | 2 pm |
| 1.0 | 734 | The written manual for the desk and the basic programs, HTML and PDF, SR and EN, replacing the beta manual | Help › Manual, Neo DOS `MANUAL`, `guide/`, the Neo folder | 2 pm |
| 1.1 | 735 | The full manual per program: User guide and Reference for every program | Help › Manual for this program, `MANUAL <program>` | 6 pm |
| 1.1 | 736 | Manual chapters for the pro package (step 728) and a refresh at every newest upstream release (step 732), with a *What changed* page | the same | 1.5 pm, then about 0.2 pm per release |
| 1.2 | 737 | Interactive tutorials inside programs: lessons in the real window with "Show me", a practice copy, pause and resume, levels for children, everyday users and pros, a lesson format for the community and schools | Help › Tutorials, Neo DOS `LEARN <program>` | 4 pm |
| | | **Total** | | **15.5 pm** |

Inspired by: WinHelp (Windows 3.0, 1990), AmigaGuide per program (AmigaOS 3.0, 1992), Apple Guide coach marks (System 7.5, 1994), Apple Help Viewer (Mac OS 8.5, 1998), the built-in Inkscape tutorials (2000s, to be checked). Serbian angle: Latin and Cyrillic from one source, plain Serbian words first, a lesson pack for primary-school informatics, and the step-by-step tone of *Računari u vašoj kući* (1984). Details and the state are in [ROADMAP-1.0.md](ROADMAP-1.0.md).

How Help, the manuals and learning together are promoted: [LEARNING.md](LEARNING.md).

## Pictures from the real system

A boot test runs the system in QEMU, opens each program in its main states and saves a screenshot with a name from a list (`help/shots.list`). The Help program shows these files, and the HTML and PDF builds include the same files. When the interface changes, the pictures change with the next build. Today the repository already has screenshots of this kind in `docs/img/`.

An arrow, frame or number is added on top by a small script from a text file (`help/annotations/…`) that holds the coordinates, so the original screenshot is never edited by hand.

## Beginning today

The repository already has a beta manual (HTML) and demos in `docs/html/`, and six PDF documents. The first step is to move these into the one-source build, then add the in-system Help program once the desktop exists.

## Help learns where it falls short (23 December 2026, step 369)

| Who | What |
| --- | --- |
| End user | Every open topic has a *Nije pomoglo · Did not help* button; Dijana thanks you |
| Power user | `HELP NOTHELPED <topic>`, `HELP FEEDBACK` (which pages did not help, how often), `HELP REVIEW` (the list every release goes through) |

The notes stay in `DH0:helpnotes` on this computer; nothing is sent. Inspired by: "Was this page helpful?" on documentation sites (Microsoft Docs 2016, MDN 2017).

## Build tool

`scripts/build-docs.sh` uses `pandoc` for HTML and `wkhtmltopdf` for PDF, both free software. It is a first version and has been tested only on the documents in this folder. `scripts/build-guide.py` builds the published guide in `guide/` (HTML for both languages with an index, and one PDF per language); it needs only pandoc and, for the PDF, wkhtmltopdf or a headless Chrome. Run it after changing any page in `docs/`.

## Order

1. One-source build for HTML and PDF (done as a first version).
2. Screenshot test and annotation script.
3. Help program, F1, error codes with links (after the desktop and Neo Kit).
4. "Show me" and the first-start tour.
5. System-wide help search, the interactive tutorial and the *If you are coming from…* pages (steps 366 to 369).
