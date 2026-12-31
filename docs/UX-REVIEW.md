# Neo UX today: what I saw, and proposals (draft)

**English** · [Srpski](UX-REVIEW.sr.md) · 31 December 2026 · **ADOPTED** (the owner: "Write all in and fix the bugs", 31 December 2026): steps 1700 to 1713 are in ROADMAP-1.0; bugs B1 to B8 are fixed in code.

The owner asked for *"proposals to improve the look and the functionality of today's Neo UX"*. This page reviews what runs **today** (not what is planned), lists the bugs found on the way, and proposes steps 1700 to 1713. Each step has an end-user line, a customisation line and a Serbian angle (the project's rules of 23 December 2026 and 30 November 2026).

## 1. How the review was done

| What | Detail |
| --- | --- |
| Build | `main` at ca79391 (31 December 2026), `cargo build --release` |
| Machine | QEMU q35, 1 GB, Bochs display at 800 x 600, boot `neo.shell`, first start (tour on) |
| Path | first start → Neo menu on the Bar → pull-down menus → Programs › Writing → Quill → Prefs → Prefs › Look → Neo DOS (`DIR`, `PREFS`, typing mistakes) |
| Evidence | eight screenshots in [img/ux-review/](img/ux-review/) |
| Limits | 800 x 600 only (the WRX80 runs at 1920 x 1080, so some crowding is smaller there); no real-PC test; the right-click menu did not open under QEMU's monitor mouse, so it is not judged here |

## 2. What already works well (keep it)

| Part | Why it is good |
| --- | --- |
| Prefs window, nine tiles | big, clear icons, both scripts; switches, two or three choice buttons and a slider exactly as the GUI rule of 24 December says ([05](img/ux-review/05-prefs-tiles.png), [06](img/ux-review/06-prefs-look.png)) |
| Window menu | halves, three columns, four quarters: more than most desks give by default |
| Tour | one page at a time, *Show me*, *Do not show*, progress dots |
| Dijana's tips | short, kind, both languages, a real help after a mistake |
| Neo DOS *Did you mean* | already suggests a command after a typo |
| The Bar | calm, readable, the front program is lit |

## 3. Bugs found (fix without a new step, BUGFIX rule)

| # | Where | What I saw | Screenshot |
| --- | --- | --- | --- |
| B1 | Pull-down submenus | the *Writing and numbers* submenu runs past the right edge of the screen and is cut; the menu's width is limited (`main.rs` ~5259) but its left edge is not moved back | [03](img/ux-review/03-programs-submenu.png) |
| B2 | Menu bar, program name at top right | shows *Neo DOS* while Quill is in front, and *Quill* after Quill has closed | [04](img/ux-review/04-quill-english.png), [08](img/ux-review/08-neo-dos.png) |
| B3 | The Bar | a click on the *Neo DOS* button lit it, but the window stayed behind Prefs | (between 06 and 07) |
| B4 | Closing Prefs | black lines and the word *Advanced* stay on the desk until something else redraws there | [07](img/ux-review/07-redraw-leftovers.png) |
| B5 | Neo DOS | letters typed while `DIR` was printing landed in the middle of its list (`bin/display  dr`) | [08](img/ux-review/08-neo-dos.png) |
| B6 | Neo DOS suggestions | `dr` → *Did you mean DO?* (DIR is the likely one), `cls` → *LS?* | [08](img/ux-review/08-neo-dos.png) |
| B7 | `PREFS` list | a setting never changed shows `-` instead of its default value (`prefs.rs`, `show_one`) | in Neo DOS |
| B8 | Dijana's bubble | covers Quill's status line and the last lines of Neo DOS output | [04](img/ux-review/04-quill-english.png) |

## 4. Findings behind the steps

| # | What I saw | Step |
| --- | --- | --- |
| F1 | With the language on *S·E* every word is shown twice (*Obilazak · First steps*); menus become twice as wide and run off the screen | 1700 |
| F2 | The desk is bilingual, but Quill's toolbar, the `PREFS` list and Neo DOS errors are only in English; Quill's title is *Quill*, not *Pero* | 1701 |
| F3 | Two Neo menus with different contents: on the Bar (Effects, Look, Backdrop, Hi Fi…) and in the menu bar (Computer, Disks, Network…) | 1702 |
| F4 | Programs › Writing lists Quill four times and uses technical words: *CSV*, *KURS*, *POMOZI, bez modela*, *eSCL*, *PCL XL*, *GAMESOUND*; *Testing* sits in every user's Help menu | 1703 |
| F5 | *Look: ICE* and *Language: EN* do not say whether this is the current value or the next one; no icons in menus | 1704 |
| F6 | Quill opened from the menu is typed into Neo DOS, so Neo DOS is blocked while Quill runs; Dijana says *"Neo DOS runs it for you"* | 1705 |
| F7 | At first start five things overlap: Welcome, tour, Neo DOS, the Clock tile (half hidden) and Calculator; new windows open on top of the tiles | 1706, 1200 addition |
| F8 | Neo DOS text touches the window's edge, breaks words in the middle (*E / sc*), shows sizes only in bytes, long output scrolls away | 1707 |
| F9 | `CLS` is unknown; after every mistake two lines *What now? WHATNOW says the next step.* | 1708 |
| F10 | The Prefs window has no search field (only `PREFS FIND` in Neo DOS), no *Accessibility* tile, and the Look page cuts *Advanced* at the bottom with no scroll bar shown | 1709 |
| F11 | A setting cannot be put back to its default from its row | 1710 |
| F12 | The three lights on the Bar, *US*, the centre button and Quill's *B*, *As…*, *?* have no explanation; the clock shows no date | 1711 |
| F13 | Dijana's bubble sometimes covers what the user is reading (see B8) | 1712 |
| F14 | In the code I found Shift+F10 for the right-click menu, but no F10 or Alt to walk the menu bar with the keyboard | 1713 |

## 5. Proposed steps 1700 to 1713

All in 1.0, because they touch what people see on day one. Numbers 1692 to 1699 are left free for threads working in parallel today.

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1700 | **One language on screen, the other on demand**: the default shows only the language picked at first start (SR Latin, SR Cyrillic or EN); resting the pointer on a word for 0.8 s, or holding Alt, shows the other language in a small balloon; *both at once* (S·E) stays as the *Learning a language* mode and for testers | `LANG SR\|SRCYR\|EN\|BOTH`, `LANG HINT ON\|OFF` / the language button, Prefs › Language / `LANG$` | Balloon Help (Apple, System 7, 1991); Locale prefs (Commodore, AmigaOS 2.1, 1992) | 1.0 | 1 pm |
| 1701 | **Every program and Neo DOS speak the chosen language**: Quill (title *Pero*, toolbar, status line), the `PREFS` list, Neo DOS messages and errors, every menu; a CI check lists any `neo-ui.library` label with no translation (next to the plain words check of 1227) | `LANG` / every window / — | locale.library catalogs (Commodore, AmigaOS 2.1, 1992); GNU gettext (GNU, Unix, 1995) | 1.0 | 2 pm |
| 1702 | **One Neo menu**: the Neo menu on the Bar and the pull-down Neo menu hold the same rows; the Bar's one opens with the search field on top (921), then pinned and recent programs with icons (1233), then the system rows; *Effects* moves to View and the Quick panel | `MENU` / Neo menu / `MENU$` | Apple menu (Apple, Mac OS, 1984); Start menu (Microsoft, Windows 95, 1995) | 1.0 | 1.5 pm |
| 1703 | **Programs by name and icon**: the Programs menu shows one row per program with its icon and *name · job* (1489); variants (letter from a template, open…) go into the program's own File menu; technical words (CSV, eSCL, PCL XL, GAMESOUND) only under *Expert*; *Testing* only when `TESTER ON` | `MENU SET EXPERT`, `TESTER ON\|OFF` / Programs menu / — | Apple Menu Items folder (Apple, System 7, 1991); Deskbar (Be Inc., BeOS, 1998) | 1.0 | 1 pm |
| 1704 | **Menu rows say their state plainly**: switches with a check mark, choices with a dot, the current value written as *Look: Neo Silver › Change…*, never a bare next value; an icon on the left of every row from the theme's icon set (1436) | — / every menu / — | Mac OS check-mark menus (Apple, 1984); MagicMenu (Martin Korndörfer, Amiga, 1993) | 1.0 | 0.75 pm |
| 1705 | **Programs from menus run on their own**: a menu, icon or search result starts the program as its own task (as `RUN` does), so Neo DOS stays free; nothing about Neo DOS is said to the user; the menu bar's name follows the front window (B2) | `RUN <program>` / menus, icons / `RUN` | AmigaDOS `RUN` (Commodore, AmigaOS 1.0, 1985) | 1.0 | 1.5 pm |
| 1706 | **Smart window placement**: a new window opens where it covers the least (free space first, then a small cascade); tiles (Clock, Calculator, Meter) have their own layer and are not covered unless a window is maximised; each program's last place and size are remembered | `WINDOW PLACE SMART\|CASCADE\|CENTRE` / Prefs › Windows / `WINDOW` | Smart placement (KDE, KWin, 1999); Snapshot (Commodore, Workbench 1.0, 1985) | 1.0 | 1 pm |
| 1707 | **Readable Neo DOS**: an 8 px inner margin, lines broken between words, colour for headings, errors and commands, sizes as *12,6 KB* (`DIR BYTES` for bytes), long output stops at a full window with *-- More (Space) --*, keys typed during output wait in a queue (B5) | `DIR`, `SETENV SAVE more on\|off` / Neo DOS window / `PRINT` | `MORE` (Microsoft, MS-DOS 2.0, 1983); KingCON (David Larsson, Amiga, 1994) | 1.0 | 1.5 pm |
| 1708 | **Neo DOS for newcomers**: words from MS-DOS, cmd and Linux are understood and explained once (`CLS` → *in Neo this is CLEAR*; `DEL`, `RM`, `MD`, `TYPE`, `CAT`, `CD..`); suggestions rank common commands first (B6); the *What now?* hint shows once per session, then only on request | `ALIAS`, `WHATNOW ON\|OFF` / Prefs › Neo DOS / — | 4DOS aliases (JP Software, MS-DOS, 1989); command-not-found (Canonical, Ubuntu, 2008) | 1.0 | 0.75 pm |
| 1709 | **Prefs with a search field and Accessibility on top**: a search field at the top of the Prefs window (the GUI face of `PREFS FIND`), a tenth tile *Accessibility* in the first row (the same panel as `ACCESS`), a *Recently changed* row with undo (1202), a visible scroll bar when a page is longer than the window | `PREFS FIND`, `ACCESS` / Prefs / `PREFS$` | System Settings search (KDE, KDE 4, 2008); Prefs drawer (Commodore, Workbench 2.0, 1990) | 1.0 | 1 pm |
| 1710 | **Every Prefs row: its real value, a preview and Default**: a row shows the value in use even if never set (B7), a small *↺ Default* per row and per page, resting on a choice previews it (1229 for every row) | `PREFS`, `PREFS RESET <name>` / Prefs / `PREFS RESET` | `about:config` reset (Mozilla, Firefox, 2004); GNOME Tweaks reset (GNOME, 2011) | 1.0 | 0.75 pm |
| 1711 | **Balloons everywhere and the date on the Bar**: every Bar part and toolbar button gets a balloon after 0.6 s with name, shortcut and state: the three lights, *US* (keyboard, click to change), Quill's buttons; the clock shows the date on hover and opens Calendar on click; same mechanism as 1452 in `neo-ui.library` | `CLOCK DATE ON\|OFF` / the Bar, toolbars / — | Balloon Help (Apple, System 7, 1991); tooltips (Microsoft, Windows 95, 1995) | 1.0 | 1 pm |
| 1712 | **Dijana knows when to be quiet and where to stand**: her bubble never covers the text cursor, a status line or the last lines of the front window (it moves to the free side), fades after 5 s unless the pointer is on it, speaks about what the user can do, not about internals; *Do not repeat* per tip | `DIJANA QUIET`, `DIJANA TIPS ON\|OFF` / Prefs › Help / — | Office Assistant (Microsoft, Office 97, 1997, as the lesson of what not to do); Dogz (PF.Magic, Windows, 1995) | 1.0 | 0.5 pm |
| 1713 | **The keyboard reaches every part**: F10 or a single Alt opens the menu bar, arrows walk it, an underlined letter jumps to a row; the Win key opens the Neo menu with the cursor in search; Tab walks Prefs rows with the focus ring (151) | `KEYS` / menus, Prefs / — | menu access keys (Microsoft, Windows 3.0, 1990); Amiga right-Amiga shortcuts (Commodore, 1985) | 1.0 | 1 pm |
| (1200) | **Addition to 1200, calm first start**: only Dijana's welcome and the tour at first start; Neo DOS and Calculator do not open (Neo DOS opens by itself only for the Pro and tester profiles); the tour is centred and nothing covers it | `TOUR` / first start / — | (as 1200) | 1.0 | +0.5 pm |

**Total: 15.75 pm, all in 1.0** (14 steps 15.25 pm + 0.5 pm on 1200).

## 6. End user and customisation

| Step | End user gets | Customisation |
| --- | --- | --- |
| 1700 | half the words on screen, menus that fit | per-user language, balloon delay, S·E mode for learning |
| 1701 | one language in every window | per-program language (Expert) |
| 1702 | one menu to learn; recent things one click away | pins, how many recent rows, search on or off |
| 1703 | programs found by name, no jargon | Expert shows the technical rows; hide any group (`MENU HIDE`) |
| 1704 | sees at once what is on and what will change | icons on or off, compact rows |
| 1705 | Neo DOS never "freezes" because of a program | keep the old way: `SETENV SAVE menurun dos` |
| 1706 | new windows do not hide the others or the tiles | Smart, Cascade or Centre; remember place on or off |
| 1707 | Neo DOS readable like a page | margin, colours, *More* on or off, bytes or KB |
| 1708 | old habits work from day one | own aliases (`ALIAS`), hints off |
| 1709 | finds a setting by typing; Accessibility in plain sight | tile order, hide tiles (Expert) |
| 1710 | never afraid to try a setting | preview on or off |
| 1711 | every button explains itself | balloon delay, balloons off, date format |
| 1712 | Dijana helps without getting in the way | tips off, quiet hours, other resident |
| 1713 | the whole desk without a mouse | own shortcuts in Prefs › Keys |
| (1200) | a calm first minute | profile decides what opens at start |

## 7. Serbian angle

| Step | Serbian / Yugoslav angle |
| --- | --- |
| 1700 | SR Latin, SR Cyrillic and English as equals; the S·E mode helps children of the diaspora learn Serbian and visitors learn the words |
| 1701 | *Pero*, *Tablica*, *Rokovnik* everywhere; the CI check also catches a Latin word left in a Cyrillic menu |
| 1703 | job words in plain Serbian (*Pero · pisanje*, *Gramofon · muzika*), no anglicisms (the language rule of 11 December) |
| 1707 | sizes with a decimal comma (*12,6 KB*), dates *31. 12. 2026.* |
| 1708 | Serbian command names (`OČISTI`, `SPISAK`) as aliases next to `CLS` and `DIR`, the way Galaksija users typed BASIC words |
| 1711 | the date as *sreda, 31. decembar 2026.*, Calendar with state and Orthodox holidays (Julian dates) |
| 1712 | Dijana's lines in a natural Serbian tone, not translated English |
| 1713 | underlined letters chosen per language (SR *D*atoteka, EN *F*ile) and correct on the Serbian Cyrillic keyboard |

## 8. Questions for the owner

| # | Question | Recommendation |
| --- | --- | --- |
| D1 | Default language on screen: one (chosen at first start) or both as now? | one, with balloons (1700); S·E stays as an option |
| D2 | Neo DOS window at first start for the normal profile? | no, only for Pro and testers (1200 addition) |
| D3 | The Neo menu on the Bar as a start menu with search and recent programs? | yes (1702) |
| D4 | Fix bugs B1 to B8 now in a small code PR, before the steps? | yes, by the BUGFIX rule |
| D5 | Which steps go first? | 1705, 1707, 1709 and 1700 first (they remove the biggest friction), the rest in order |

Once the owner decides, the chosen steps go into ROADMAP-1.0 (SR+EN), the table *How big are 1.1 and 1.2*, and the planned updates files.
