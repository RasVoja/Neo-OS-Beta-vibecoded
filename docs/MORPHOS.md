# MorphOS: ideas worth taking

**English** · [Srpski](MORPHOS.sr.md) · Plan, 28 November 2026; MorphOS 3.x and BasicWorks part added 16 December 2026.

**MorphOS** (first public releases from 2000, steady releases from 2002 on PowerPC Macs and Pegasos boards) is the Amiga-style system that kept the Amiga feel and made it fast and modern: the *Ambient* desktop, MUI programs, a quick start and a calm, consistent look. NBPOS already borrows much from the Amiga ([AMIGA.md](AMIGA.md)); this page lists seven everyday conveniences that MorphOS users love. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

Credits are given as fairly as we can. Where a detail of the MorphOS original still needs checking on a real MorphOS machine, the line says so; corrections are welcome as issues.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| M1 | **Mount an ISO by right-click** | Right-click an `.iso` (or `.img`, `.dmg`, `.adf`, `.hdf`) in Cabinet Pro › *Mount*: it appears as a disk icon with a name on the desk and in Neo DOS (`CD0:`), read-only by default; *Eject* unmounts. Datatypes recognise the image by its content, so a wrongly named file still works. No terminal and no password | MorphOS image mounting from Ambient (2002+) | Windows 8 double-click ISO (2012), macOS DiskImageMounter (2001), GNOME Disk Image Mounter |
| M2 | **Arcade Amiga wizard** | One guided setup for Amiga emulation in Arcade: find or buy legal Kickstart ROMs (or use the free AROS ROM), set up Workbench 3.1 or 3.2 from the user's own disks, pick a model (A500, A1200, A4000), add WHDLoad games from a folder, and save it all as one Arcade box. Nothing copyrighted ships with NBPOS | MorphOS community packs such as Chrysalis that set up emulation in one go (detail to be checked); Amiga Forever (Cloanto, Windows, 1997) | WinUAE and FS-UAE configuration wizards |
| M3 | **Gadget menus** | Right-click a window's close, zoom or minimise gadget for a small menu: *Minimise all others*, *Send to back*, *Full screen*, *Move to › Monitor 2*, *Keep on top*, *Roll up into title bar*. A long press does the same on touch | MorphOS Ambient window gadgets (as described by MorphOS users; detail to be checked) | Windows system menu on the title bar (1985), classic Mac WindowShade roll-up (Mac OS 8, 1997) |
| M4 | **A disk as a file** | Cabinet Pro shows each disk and partition as a file in `DEVS:Disks/` (`NVMe0.raw`, `USB1-part2.raw`); copy it to make a full backup image, copy an image onto it to restore. Always behind Lock and an explicit *Write to disk* confirmation that names the disk, its size and its model; the system disk is read-only here | MorphOS raw device access (detail to be checked); Unix device files and `dd` (1970s) | Linux `/dev/sdX`, macOS `/dev/diskN`, Raspberry Pi Imager |
| M5 | **Breadcrumb bar in Cabinet Pro** | Above the files, the path as buttons (`DH1:` › `Work` › `School` › `2026`); click one to jump back, drop a file on one to move it there, right-click one for its sibling folders | MorphOS Ambient drawer navigation bar (MorphOS has it; AmigaOS 4.1 needs Directory Opus for it) | Windows Vista Explorer (2007), GNOME Files, macOS Finder path bar |
| M6 | **Emulation in a window** | Every Arcade emulator can run in an ordinary window on the desk, scaled with sharp pixels, next to other programs, not only full screen; Neo + Enter switches. With screen drag ([AMIGA.md](AMIGA.md), A10) a full-screen Amiga can be pulled down to see the desk | MorphOS E-UAE on a public screen, `screen_type=public` (2000s) | WinUAE and FS-UAE windowed mode, RetroArch windowed mode |
| M7 | **Clipboard history (Collection)** | The last 50 copied items (text, pictures, files, links) on the Bar: click the clipboard icon or Neo + Shift + V, pick an item to paste it; pin items you use often; passwords from Keyring are never kept; *Clear* empties it. Off in the Kids' room unless an adult turns it on | MorphOS clipboard tools from the community (detail to be checked); Amiga ConClip and clipboard units (1990) | Windows clipboard history (2018), KDE Klipper, Ditto |

**Name:** in the early concept the clipboard history was called *Zbirka* (Collection). *Collection* is now the catalogue program for music, films and books ([EVERYDAY-APPS.md](EVERYDAY-APPS.md)), so the clipboard history is called **Clips** (SR: *Isečci*) from now on.

## Demo and video

`docs/html/en/demo/neo-morphos.html` (SR: `docs/html/sr/demo/neo-morphos.html`) with a tour, and a 0:36 video recorded from it, `docs/video/en/NBPOS-from-morphos-en.mp4` (SR: `docs/video/sr/NBPOS-iz-morphos-a-sr.mp4`), marked "plan, not yet coded".

## Coding steps and estimate

After step 214 ([MAP.md](MAP.md)):

| Step | Work |
| --- | --- |
| 215 | Mount an image by right-click: ISO 9660 and UDF reader in the Fortress (read-only), loop mounting in the Linux box, *Mount* and *Eject* in Cabinet Pro and Neo DOS (`MOUNT`, `EJECT`) |
| 216 | Breadcrumb bar in Cabinet Pro, with drop to move and sibling menus; **first part coded** (round 13, 24 December 2026: `PATHBAR`, REAL-PC-TEST 4ch) |
| 217 | Gadget menus on every Neo Kit window; the same menu on the title bar |
| 218 | Clips: clipboard history on the Bar, pinning, Keyring exclusion, Kids' room rule |
| 219 | Emulation in a window: windowed mode and pixel-sharp scaling for every Arcade emulator, Neo + Enter |
| 220 | Arcade Amiga wizard: ROM finder (Amiga Forever, AROS ROM), Workbench set-up from the user's disks, WHDLoad folder import, one Arcade box; **first part coded** (round 13, 24 December 2026: `AMIGA ROMS`, REAL-PC-TEST 4ch) |
| 221 | A disk as a file: `DEVS:Disks/` raw images behind Lock, backup and restore with a named confirmation |

About **9 person-months**: image mounting 1.5, breadcrumbs 0.5, gadget menus 1, Clips 1, emulation in a window 1, the Amiga wizard 2.5, a disk as a file 1.5. Each step with a boot test or a screenshot test.

## Other Amiga roads: p.OS, Amithlon and Amiga Anywhere (added 29 November 2026)

MorphOS was one of several attempts around 2000 to carry the Amiga forward. Three others failed as products but left good ideas. NBPOS takes one concrete thing from each. All three are **[1.0]**.

### p.OS (proDAD, 1996 to 1998)

**History.** p.OS was a new operating system for the Amiga by the German company proDAD, shown in 1996 and 1997. It ran on 68k Amigas first and was written to be portable (PowerPC and other processors were planned; this and the exact dates are to be checked). It had a new, object-based API, its own desktop and a compatibility layer for AmigaOS programs. Development stopped after Gateway bought Amiga and chose another path (detail to be checked). PowerPC Amigas of the time used PowerUP (phase5, 1997) and WarpOS (Haage & Partner, 1998) next to AmigaOS, not p.OS.

**What worked well.** Where AmigaOS trusted every program to give back what it took, p.OS **tracked resources**: memory, open files, locks, windows and ports belonged to a task and were freed when the task ended or crashed. Its API was object-based and versioned, and compatibility with old programs was planned from day one instead of added later.

**What NBPOS takes.** **P1, Tidy-up after a program:** the Fortress already frees memory and files when a program ends; NBPOS goes further and also takes back what lives in the desk and the services: Bar icons, tiles, Clips entries, Exec-N message ports, `ASSIGN`s a program made, temporary `ENV:` values, timers and Plumber rules. Caretaker shows a line "Cleaned up after Quill: 3 ports, 1 Bar icon, 12 MB" and Neo DOS `PROCS` shows what each running program holds. Inspired by: p.OS resource tracking (proDAD, Amiga, 1996; detail to be checked). Also seen in: Unix process cleanup (1970s), the BeOS application server (1995).

### Amithlon (Harald Frank and Bernd "Bernie" Meyer, 2001 to 2002)

**History.** Amithlon ran AmigaOS 3.9 on an ordinary x86 PC with no other system to load first. It was announced as "AmigaOS x86" at AmiWest in July 2001 by Harald Frank (VMC) and Bernie Meyer (author of the UAE JIT) and sold with Haage & Partner's AmigaOS 3.9 (sales details to be checked). Under the hood it was a small, changed Linux kernel booted from CD, acting only as a hardware layer, with a fast 68k JIT running AmigaOS on top and Linux drivers made visible to AmigaOS for disks, network and sound (design details to be checked against the Amithlon FAQ). Sales ended in 2002 over licensing disputes (reported by users, not confirmed by the sources read). A later open source kernel project carried it on for a while (2006).

**What worked well.** On a cheap Pentium, AmigaOS felt faster than on any real Amiga. A boot CD, no install, the PC's own drivers, and the Amiga programs ran as if native.

**What NBPOS takes.** First a confirmation: NBPOS already uses Linux only as a driver domain under the Fortress, the same bet Amithlon made. **P2, a classic session from the boot menu:** in the NBPOS boot menu (hold Esc) the user can pick a saved Arcade box, for example *Amiga 1200 with Workbench 3.2* or *Atari Falcon with FreeMiNT* ([ATARI.md](ATARI.md), T8). NBPOS starts with the smallest set of services and goes straight into that emulator in full screen, with the JIT on, the network through a bsdsocket bridge, a shared folder as `DH1:` and sound; it feels like a machine of its own. Leaving the session goes back to the boot menu. Also for retro PC clubs and show stands. Inspired by: Amithlon (Harald Frank and Bernie Meyer, x86 PC, 2001). Also seen in: AmiKit and Icaros Desktop (AROS on x86, 2000s and 2010s), Batocera (2010s).

### Amiga Anywhere and Tao intent (Tao Group, 1998 to around 2005)

**History.** Tao Group (UK, founded 1992; ideas from games programmer Chris Hinsley, co-founded by Francis Charig) built **VP**, a virtual processor: programs were written for VP (VP2 from 1998, able to express C, C++ and Java), stored as VP code and translated into the real processor's code when loaded. Elate was the embedded system around it, later called **intent**, about 500 KB for the graphical interface, multimedia, fonts and Java. Amiga Inc. licensed it as the **Amiga Digital Environment (AmigaDE)** in 2000; small games and programs were sold as **Amiga Anywhere** for Windows, Linux and handhelds such as the Sharp Zaurus (years and platforms to be checked). The same Doom binary ran on several processors without recompiling.

**What worked well.** One program file for every processor, tiny programs, near-native speed because the translation was done once at load time, not interpreted.

**What NBPOS takes.** **P3, Neo Anywhere programs:** small Neo programs (tiles, games from the Kids' room, Neo BASIC programs that are compiled, screen savers, school exercises) can be packed as **WebAssembly** with WASI instead of a native binary. One file runs on x86_64 and ARM; on install NBPOS translates it once into native code (ahead of time, with Wasmtime and Cranelift) and keeps the result in a cache, so it starts at native speed. Each one runs in a sandbox that sees only the folders and ports Lock allows. The same file can run in a browser as a demo. Large programs stay native. Inspired by: Tao Group VP and intent (1998), Amiga Anywhere (Amiga Inc., 2001; year to be checked). Also seen in: Java (1995), .NET (2002), WebAssembly (2017).

### Steps

After the Atari part ([ATARI.md](ATARI.md), steps 345 to 350):

| Step | Work |
| --- | --- |
| 351 | P1, Tidy-up after a program: ownership of Bar icons, tiles, Clips entries, ports, assigns, `ENV:` temporaries, timers and Plumber rules; cleanup on exit and on crash; the Caretaker line and the `PROCS` details; a crash test |
| 352 | P2, classic session from the boot menu: saved Arcade boxes listed in the boot menu, a minimal start, full-screen emulator with JIT, bsdsocket bridge, shared folder, sound, return to the boot menu |
| 353 | P3, Neo Anywhere runtime: WebAssembly with WASI (Wasmtime), ahead-of-time translation on install with a cache, Lock rules per program, a test on x86_64 and on ARM |
| 354 | P3, Neo Anywhere packing: tiles, Kids' room games and compiled Neo BASIC programs as `.wasm` packages, one file for both processors, the browser demo |

About **12 person-months**: Tidy-up 4, classic session 3, Neo Anywhere runtime 3, packing 2. With the Atari part: steps 345 to 354, about 29 person-months.

## MorphOS 3.x and BasicWorks: what else to take (added 16 December 2026)

The owner asked (13 December 2026): *"MorphOS recent release included two packages, PageBasics and CellBasics. Can we learn anything there, integrate in Quill and DreamCatcher? You check the release notes for all MorphOS editions."* We read the BasicWorks pages in the MorphOS Library and the release notes of MorphOS 3.0, 3.10, 3.12 to 3.22 on morphos-team.net. Ideas only, no MorphOS code is copied (MorphOS is closed source). The rule stays: **features go into existing programs**, every feature gets a start menu entry or icon and a pull-down menu item.

### What we read

| Source | What it brings | Year |
| --- | --- | --- |
| **BasicWorks** (PageBasics and CellBasics), new in MorphOS 3.21 | A small native office suite: PageBasics writes documents with pictures, shapes, symbols, emoji, bookmarks, links, comments, cross-references, a table of contents, tables, lists and a spell checker, and loads and saves DOCX, ODT and RTF; CellBasics is a spreadsheet with an Excel-compatible formula engine (hundreds of functions), CSV, XLSX and ODS, cell types for dates, times, durations and currency, merged cells, borders, multi-column sort; both have undo everywhere, a colour picker that remembers recent and *document* colours, and an ARexx port. New code in Objective-C++ on Cairo and HarfBuzz, with open-source loaders for formulas and XLSX | 2026 (MorphOS 3.21, 7 November 2026) |
| MorphOS 3.22 | A release of fixes only: memory safety (use-after-free, out-of-bounds) in Exec, Intuition, MUI, libraries and drivers | 2026 |
| MorphOS 3.20 | Keyword search in Preferences, programs can open one page of a Preferences panel, SMARTDoctor and a Smart screenbar for disk health, DriveImager (ISO to and from a stick), MirrorBackup, Iris Contacts (CalDAV/CardDAV), multi-selection in list edit mode, Automator that controls MUI programs, QOI and FLAC datatypes | 2026 |
| MorphOS 3.16 | Expose (Command+Tab), MagicBeacon notifications and `SendBeacon`, the `Quote` command, window fades, Wayfarer as the default browser | year to be checked |
| MorphOS 3.12 | Spell checking in every MUI text field, placeholder text, asynchronous drag and drop in lists; Ambient function key shortcuts and a searchable *Comment* column | year to be checked |
| MorphOS 3.10 | FlowStudio, LogTool, SVG icons, trashcan, Ssh2FS, CSVViewer, FirstFlight, Calendar class | year to be checked |
| MorphOS 3.0 | Flacapella, Jalapeno, VPDF, Transfer, video thumbnails in Ambient, Slave.mui for threads | 2012 |
| morphos-user.com news | MorphOS 3.22, MorphUAE 1.3, MBlue 1.0 (a native Bluetooth stack), Wayfarer 12 and 13, Iris 1.58, Java 21 and NodeJS, BlueFox 57.4; in the forum, Wordsworth returns as WrightType | 2026 |
| morphosjs.org and morphos.praxisjs.org | **Not MorphOS.** Two JavaScript libraries that share the name (a JSON mapper with OpenAI and Anthropic modules, and web UI components). Nothing to take: Neo has no cloud AI, and Neo Kit is native | 2020 to 2026 |

### New ideas for Neo (M8 to M16)

| # | Idea | Goes into (no new program) | Start menu / icon and pull-down menu | Inspired by (source, platform, year) | Serbian angle |
| --- | --- | --- | --- | --- | --- |
| M8 | **Spelling in every text field**: a red wavy line in every Neo Kit text field (Quill, Letter, DreamCatcher, Talk, Browser forms, file names), suggestions on right-click, *Add to my dictionary* kept per profile, placeholder text in empty fields | Neo Kit (one service for all programs) | Prefs › Language and spelling; Edit › Spelling (F7) in every program; right-click on the word | MUI String spell checking (MorphOS 3.12); Hunspell (László Németh, 2002) | Serbian in **both scripts** and **ekavian and ijekavian**, the script picked by itself from the text; English UK and US |
| M9 | **Quill page tools**: table of contents, bookmarks, cross-references, comments in the margin, footnotes, a symbol and emoji picker, shapes and pictures in the text, the colour picker with *document colours* | Quill | Insert › Table of contents, Bookmark, Cross-reference, Comment, Footnote, Symbol…, Emoji…; start menu Quill › *New official letter* | PageBasics (BasicWorks, MorphOS, 2026); Wordsworth (Digita, Amiga, early 1990s; back on MorphOS as WrightType, 2026); Final Writer (SoftWood, Amiga, 1993) | Template **Official letter** (Broj, Datum, place for the stamp), Serbian letters (Ђ, Љ, Њ, Ћ, Џ and Latin đ, ć, č, ž, š, dž) first in the symbol picker |
| M10 | **Sheet view in DreamCatcher tables**: DreamCatcher tables (already planned after MUIbase) get a *Sheet* view with Excel-compatible formulas, cell types (number, currency, date, time, duration, percent, text), merged cells, borders, multi-column sort, insert and delete of ranges, CSV and XLSX in and out; heavy sheets go on in Abacus (LibreOffice Calc) with one click | DreamCatcher (Abacus stays for full spreadsheets) | Start menu **Sheet** (opens DreamCatcher in sheet view, like *Snaps* opens Album); View › Sheet; Table › Formula, Sort…, Merge cells; File › Import CSV/XLSX, Export, *Open in Abacus* | CellBasics (BasicWorks, MorphOS, 2026); IronCalc (Rust spreadsheet engine, MIT/Apache, 2023); MUIbase (Amiga, 1990s) | Dinar format (1.234,56 RSD) and the Serbian date; ready sheets *Household budget* and *Slava guest list* |
| M11 | **Prefs search and direct links**: one search box at the top of Prefs (SR and EN words, and the words of other systems: *Control Panel*, *Workbench*); every program has *Settings for this…* that opens Prefs exactly on its page; Neo DOS `PREFS mouse scrolling` | Prefs (step 699) | Prefs search box (Ctrl+F); Program › Settings for this…; Neo DOS `PREFS` | Preferences keyword search and direct panel pages (MorphOS 3.20, 2026); Windows 10 Settings search (Microsoft, 2015) | Search finds Latin and Cyrillic, with and without diacritics (*misa* finds *miša*) |
| M12 | **Disk health and writing an image to a stick**: Caretaker gets a *Disks* page (SMART and NVMe health, temperature, hours, the trend), a Lamp on the Bar when a disk gets worse, *Make a backup now* through Time Traveller; Cabinet Pro: right-click an `.iso` or `.img` › *Write to USB stick…*, check after writing (SHA256), never offers the disk Neo runs from | Caretaker, Cabinet Pro, the Lamp (K35) | Start menu Tools › Disk health; Caretaker › Disks; right-click › Write to USB stick…; Neo DOS `DISKHEALTH`, `IMAGE WRITE` | SMARTDoctor and Smart screenbar, DriveImager (MorphOS 3.20, 2026); smartmontools (2002); balenaEtcher (2016); Rufus (2011) | Plain words: *the disk is getting old, copy your work*; writing the next NBPOS ISO for a test no longer needs Rufus on Windows |
| M13 | **File notes**: a note on any file (the Amiga *filenote*), shown as a *Note* column in Cabinet Pro, editable in place like the date, found by Find; kept in an extended attribute so a copy keeps it; *Show hidden files* switch; function key shortcuts in Cabinet Pro | Cabinet Pro, Find, Neo DOS | Right-click › Note…; View › Note column; View › Hidden files; Neo DOS `FILENOTE`, `LIST` shows notes | AmigaDOS `FILENOTE` (Amiga, 1985); Ambient Comment column and F-keys (MorphOS 3.12), hide dotfiles (MorphOS 3.20, 2026) | Notes in Cyrillic or Latin, searched both ways |
| M14 | **"Generalka", a fixes-only release**: every fourth Renewal release brings no new features, only fixes: fuzzing of every file reader (ISO 9660, DOCX, XLSX, PNG, QOI), Miri and sanitizers on the `unsafe` Rust, a check of every driver lock order; Renewal says *Generalka: only fixes* | Renewal, the build service | Help › What is new shows *Generalka*; Neo DOS `VER` names it | MorphOS 3.22 (2026); Mac OS X Snow Leopard, "no new features" (Apple, 2009) | The name: *generalka*, the general overhaul a Yugo or a Zastava got |
| M15 | **Quill and Sheet open office files natively (1.1)**: Quill reads and writes DOCX, ODT and RTF with its own Rust reader (zip and XML), Sheet reads and writes ODS and full XLSX (styles, several sheets); the hard cases still go through LibreOffice and *Convert to…* | Quill, DreamCatcher Sheet | File › Open (all formats); File › Save as › DOCX, ODT, RTF, XLSX, ODS | PageBasics and CellBasics (BasicWorks, MorphOS, 2026); this is option E of the 1.1 office list | Serbian fonts and both scripts kept exactly on save |
| M16 | **Contacts and calendars from your own server (1.1)**: Letter's contacts and the Calendar sync through CardDAV and CalDAV (Nextcloud, Radicale, mailbox providers that offer it), no Google account needed | Letter, Calendar | Letter › Contacts › Add account…; Calendar › Add calendar… | Iris Contacts (MorphOS 3.20, 2026); DAVx5 (Android, 2013) | A ready calendar of Serbian holidays, the Orthodox ones with Julian dates |

### Already in Neo (MorphOS confirms the direction)

| MorphOS | Neo |
| --- | --- |
| Expose, Command+Tab (3.16) | Overview, Win+Tab (EYE-CANDY E21) |
| MagicBeacon and `SendBeacon` (3.16) | The notification server and `NOTIFY` (step 227, first slice done) |
| Automator controls MUI programs (3.20, 3.21) | `AUTOMATE` and the Lux port in every program (steps 245 to 250, X7) |
| MirrorBackup (3.20) | Time Traveller (BACKUP.md) |
| Ssh2FS, NetworksFS (3.10, 3.18) | `SSH:`, `SMB:`, `MOUNT` (steps 222, 245 to 250) |
| Workbench screen on several displays, EDID (3.20) | Several monitors (MULTI-MONITOR.md), `GFX EDID` (step 336) |
| List edit with multi-selection, colour picker with recent colours | Neo Kit K33 and K39 (steps 617 to 619); M9 adds *document colours* |
| QOI datatype (3.20) | QOI pictures in the screen recorder (SCREEN-RECORDER.md) |
| FirstFlight welcome (3.10) | The first-steps tour (step 757) |
| Iris mail, Wayfarer (WebKit) | Letter, the Browser (WebKit first) |
| Hollywood in FlowStudio (3.12) | Neo BASIC in the Hollywood style (NEO-BASIC.md) |
| Hex editor (3.18) | `HEXDUMP` in Neo DOS (step 81); a full hex editor is not taken for 1.0 |
| MBlue, a native Bluetooth stack | Bluetooth steps 627, 628 (1.0) and 731 (1.1) |
| MorphUAE, Java 21 and NodeJS | The Arcade Amiga wizard (step 220) and the Linux box |
| IFF HAM6 and HAM8 (3.20) | Left for the separate *IFF format* item of the owner's list |

### Steps 759 to 767

| Step | Version | Work | About |
| --- | --- | --- | --- |
| 759 | 1.0 | M8, spelling in every Neo Kit text field: Hunspell dictionaries SR (Cyrillic and Latin, ekavian and ijekavian) and EN (UK, US), the script found by itself, right-click suggestions, a dictionary per profile, placeholder text | 1.5 pm |
| 760 | 1.0 | M9, Quill page tools: table of contents, bookmarks, cross-references, comments, footnotes, symbol and emoji picker, shapes, document colours, the *Official letter* template, Lux commands for all of it | 2.5 pm |
| 761 | 1.0 | M10, the Sheet view in DreamCatcher tables on IronCalc: formulas, cell types, merged cells, borders, multi-column sort, CSV and XLSX in and out, *Open in Abacus*, the start menu entry *Sheet*, Lux commands | 3 pm |
| 762 | 1.0 | M11, Prefs search (SR, EN, other systems' words, with and without diacritics) and *Settings for this…* direct links, Neo DOS `PREFS <words>` | 1 pm |
| 763 | 1.0 | M12, disk health in Caretaker (SMART, NVMe), the Lamp on the Bar, *Write to USB stick…* with a SHA256 check, `DISKHEALTH`, `IMAGE WRITE`; x86_64 first (ARM stub) | 1.5 pm |
| 764 | 1.0 | M13, file notes (extended attribute, Note column, editing in place, Find), *Hidden files*, F-keys in Cabinet Pro, `FILENOTE` | 1 pm |
| 765 | 1.0 | M14, the *Generalka* rhythm: fuzzing of every file reader, Miri and sanitizers in CI, the Renewal and `VER` label | 0.5 pm |
| 766 | 1.1 | M15, Quill DOCX, ODT and RTF and Sheet ODS and full XLSX natively (option E of the 1.1 office list, now with a step number) | 8 pm |
| 767 | 1.1 | M16, CardDAV and CalDAV in Letter and Calendar, the Serbian holidays calendar | 1.5 pm |

About **11 person-months** in 1.0 (steps 759 to 765) and **9.5 person-months** in 1.1 (766, 767). With the MorphOS part from 28 November (steps 215 to 221, about 9 pm), MorphOS now gives Neo about 29.5 pm of planned work. Docs only, nothing coded.

### OS features from the whole MorphOS history (M17 to M24, added 16 December 2026)

The owner asked the same day to look past the programs, at the **OS features** of every MorphOS release, for anything Neo missed. We read the release notes of 2.0 to 2.7 and 3.1 to 3.22 (3.1, 3.3, 3.5, 3.7 and 3.9 hold only fixes). Most of what MorphOS added is already in the Neo plan (the table above); these eight are not:

| # | Idea | Goes into (no new program) | Start menu / icon and pull-down menu | Inspired by (source, platform, year) | Serbian angle |
| --- | --- | --- | --- | --- | --- |
| M17 | **Lock screen with a password**: **Win+Shift+L** locks the desk at once; also after the screen saver, on closing a laptop lid, and from the Neo menu; the user's password or PIN per profile; notifications hidden while locked; a Kids' room profile can have no lock. **Win+L stays the look switch** (the owner's choice, 16 December 2026): the look is changed often, the lock is needed less often, so it gets the longer combination | The desk, Prefs › Users, Lock | Neo menu › Lock (Win+Shift+L); Prefs › Users › Lock the screen; Neo DOS `LOCK` | Password Lock and the Lock Screen hotkey in IControl (MorphOS 3.4); Win+L (Windows XP, 2001), here on Win+Shift+L | Dijana sleeps on her blanket on the lock screen; *Zaključano* / *Закључано* in the script of the profile |
| M18 | **Pause a program**: right-click a program on the Bar or in Caretaker › *Pause*, and it stops using the processor until *Continue*; for a long render, a game behind a meeting, or a program that runs wild; the Bar shows a small pause mark | Caretaker, the Bar, Neo DOS | Caretaker › Program › Pause / Continue; right-click on the Bar button; Neo DOS `FREEZE`, `THAW` | `Freeze` (MorphOS 2.1); `SIGSTOP` and `SIGCONT` (Unix, 1980s) | Plain words: *Pauziraj*, *Nastavi* |
| M19 | **Scripts that run on an event**: Neo DOS scripts in `S:` run by themselves when something happens: `S:Network-Up` when the network is there, `S:Stick-In` when a USB stick is plugged in, `S:Blank` when the screen saver starts, `S:Battery-Low`, `S:Shutdown`; edited and switched on and off in the Startup Editor, with the seconds each one costs | Neo DOS, the Startup Editor (steps 233 to 244) | Prefs › Startup › Event scripts; Neo DOS `EVENTS` lists them | `S:user-network-startup` and blanker DOS scripts (MorphOS 3.4); `S:User-Startup` (AmigaOS, 1985); NetworkManager dispatcher scripts (Linux, 2000s) | A ready example: a stick named NEO-TEST offers *Osveži Neo sa fleša* (INSTALL UPDATE FLASH) |
| M20 | **Every text on screen can be copied**: drag over any text in any window (an error, a dialog, About, a label, a notification) and copy it; *Copy the whole message* on every error | Neo Kit (every program) | Right-click › Copy, Copy the whole message; Ctrl+C | `MUIA_Text_Marking` for marking and copying any text (MorphOS 3.4) | *Kopiraj kao latinicu* / *Kopiraj kao ćirilicu* on any text |
| M21 | **Archives as folders**: ZIP, 7z, TAR, LHA, LZX and ADF open in Cabinet Pro like a folder: look inside, drag a file out, search inside; *Unpack here* and *Pack into ZIP* on right-click; read-only first, writing ZIP later | Cabinet Pro, Find, Neo DOS | Right-click › Open as folder, Unpack here, Pack into ZIP; Neo DOS `CD` into an archive | Archive browsing in Ambient (MorphOS 2.0), xadfs (MorphOS); xadmaster (Amiga, 1998); compressed folders (Windows XP, 2001) | Old Yugoslav archives with YUSCII file names come out with the right č, ć, ž, š, đ (the existing `CHARSETCONVERT`) |
| M22 | **`neo:` links**: a link in Help, a Quill document, a DreamCatcher note or a Letter that opens a Prefs page (`neo:prefs/mouse`), a folder (`neo:cabinet/DH1:Work`) or a Neo DOS command (always with a question before it runs); the link gadget (K36) knows them | Neo Kit link gadget, Help, Prefs | Right-click on any Prefs page or folder › Copy link; Help pages use them | MUI Hyperlink class with `amigados:` and `workbench:` links (MorphOS 2.7) | Help in Serbian links straight to the right setting, no more *go to… then…* |
| M23 | **One keyboard and mouse for two computers (1.1)**: move the mouse past the edge of the screen to the next computer on the desk (Neo, Windows, macOS, Linux), the clipboard comes along; **Wake-on-LAN** wakes the other computer from Meter | Prefs › Devices, Meter | Prefs › Devices › Shared keyboard and mouse; Meter › Network › Wake a computer; Neo DOS `WAKEONLAN` | Synergy client and server (MorphOS 3.6 and 3.8); Input Leap (open source, 2021); `WakeOnLAN` (MorphOS 2.3) | The owner's own case: the WRX80 test PC and a laptop on one desk |
| M24 | **Macro recorder (1.1)**: *Record* in any Neo program writes what you do as a Lux script (or Neo BASIC), *Play* repeats it, the script can be edited, saved, put on the Bar or tied to a key | Neo Kit, Lux port, Neo BASIC | Program › Macro › Record, Stop, Play; Neo DOS `MACRO` | Lua macro recorder in Scribble (MorphOS 3.8); ARexx macros (Amiga, 1987) | Ready macros in Quill: *Convert the document to Cyrillic*, *Fix quotes to „Serbian“* |

**The owner's choice (M17, 16 December 2026):** *"Win+L stays the look change, and the more complex combination is the lock, which is needed less often."* So Win+L keeps going through the looks as today, and the lock is **Win+Shift+L**; the *If you are coming from Windows* page and the Neo menu say so. The owner adopted M8 to M24 the same day.

| Step | Version | Work | About |
| --- | --- | --- | --- |
| 768 | 1.0 | M17, the lock screen: password or PIN per profile, Win+Shift+L (Win+L stays the look switch), lid and screen saver, hidden notifications, Dijana asleep | 1 pm |
| 769 | 1.0 | M18, pause and continue a program (Caretaker, the Bar, `FREEZE`, `THAW`) | 0.5 pm |
| 770 | 1.0 | M19, event scripts in `S:` (network up, stick in, blank, battery low, shutdown), the Startup Editor page, `EVENTS` | 1 pm |
| 771 | 1.0 | M20, any text on screen can be selected and copied, *Copy the whole message*, copy as Latin or Cyrillic | 0.5 pm |
| 772 | 1.0 | M21, archives as folders in Cabinet Pro (read-only), *Unpack here*, *Pack into ZIP* | 1.5 pm |
| 773 | 1.0 | M22, `neo:` links for Prefs pages, folders and Neo DOS commands, *Copy link* | 0.5 pm |
| 774 | 1.1 | M23, shared keyboard and mouse (Input Leap protocol) and Wake-on-LAN | 1.5 pm |
| 775 | 1.1 | M24, the macro recorder in every Neo program (Lux script, Neo BASIC) | 2 pm |

The OS-feature part adds about **5 pm** to 1.0 (768 to 773) and **3.5 pm** to 1.1 (774, 775). With the programs part above, this whole MorphOS review is about **16 pm in 1.0** and **13 pm in 1.1**. Commands and system solutions follow below.

### Commands and system solutions from MorphOS (added 16 December 2026)

On the owner's follow-up (*"I meant OS concepts, commands and solutions too"*), the commands and inner solutions of every release, beyond what [NEO-DOS.md](NEO-DOS.md) D7 to D11 already took:

| # | Command or solution | What it does in Neo | Inspired by (source, platform, year) | Serbian angle |
| --- | --- | --- | --- | --- |
| D12 | `HASH` | `HASH neo.iso SHA256` prints the sum; `HASH CHECK SHA256SUMS` checks every file in the list and says *good* or *changed* in words. Every NBPOS ISO comes with SHA256 sums, so a tester checks the stick on Neo itself | `OFHash` (MorphOS 3.20, 2026); `sha256sum` (GNU coreutils, 2002) | Messages *ispravan* / *izmenjen* |
| D13 | `TIMEIT` | `TIMEIT COPY big.iso USB0:` runs a command and tells how long it took | `Time` (MorphOS 2.3); `time` (Unix, 1970s) | |
| D14 | `NEWER` | `IF NEWER a b` for scripts: is one file newer (by date or by `$VER`) than another | `Newer` (MorphOS 3.6, `FILEDATES` in 3.8) | |
| D15 | `PATHPART` | Splits and joins names in scripts: `PATHPART FILE DH1:Work/a.txt` gives `a.txt` | `PathPart` (MorphOS 3.2) | |
| D16 | `TEE` | Runs a command, shows its output and writes it to a file at the same time: `TEE RAM:log.txt BOOTLOG` | `Clone` (MorphOS 3.4); `tee` (Unix, 1970s) | |
| D17 | `REQUESTSTRING`, `REQUESTCHOICE` | A script asks for a line of text or a choice in a small Neo Kit window, the answer goes into `ENV:` | `RequestString`, `RequestChoice` (MorphOS 3.20; AmigaOS 3.x) | Buttons *Da / Ne* in the language of the profile |
| D18 | `WAITFOR` | `WAITFOR VOLUME USB0:`, `WAITFOR NETWORK`, `WAITFOR PROGRAM Quill`: a script waits for a volume, the network or a program, with a time limit | `WaitForLib`, `WaitForNotification` (MorphOS 3.4, 3.10) | |
| D19 | `BATTERY`, `NETSTAT`, `QUOTE` | Battery in words and per cent; open network connections by program; quote a string for the shell, a URL or JSON | `C/Battery` (MorphOS 3.0), `NetStat` (MorphOS 3.2), `Quote` (MorphOS 3.16) | |
| S1 | **TLSF allocator in the Fortress** | Memory for drivers, sound and the compositor comes from a TLSF allocator: allocation and freeing in a bounded, constant time, so sound and the picture never stutter because of memory | TLSF memory system (MorphOS 2.0); TLSF (Masmano and others, 2004) | |
| S2 | **One sensors interface (1.1)** | Light sensor, accelerometer, laptop lid, fans and temperatures, game pads behind one Neo interface: brightness follows the room, the screen turns with a tablet, Arcade sees every pad the same way | `sensors.library` (MorphOS 3.2) | |

| Step | Version | Work | About |
| --- | --- | --- | --- |
| 776 | 1.0 | D12 to D19, the Neo DOS commands `HASH`, `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` (x86_64 first, ARM stub) | 1 pm |
| 777 | 1.0 | S1, TLSF allocator for the Fortress real-time paths (drivers, sound, compositor), with a timing test in CI | 1 pm |
| 778 | 1.1 | S2, one sensors interface and its first users (brightness, screen turn, Arcade pads) | 1.5 pm |

### In the coding order

The owner adopted M8 to M24, D12 to D19, S1 and S2 on 16 December 2026 and asked for them in the coding order. They go with the parts they grow, not as a block at the end:

| When | Steps | Why then |
| --- | --- | --- |
| Next coding rounds (small, on code that exists) | 776 commands, 765 *Generalka* fuzzing in CI, 763 disk health and *Write to USB stick…* (USB storage of step 526 is done), 769 `FREEZE`/`THAW` | Neo DOS, USB and tasks already run on the ISO; `HASH` and *Write to USB stick* help every ISO test |
| With group 2, the ISO milestone (desk, Neo Kit, Prefs) | 771 copy any text, 768 lock screen, 773 `neo:` links, 762 Prefs search (with 699), 770 event scripts (with the Startup Editor), 759 spelling (with Neo Kit text fields) | They are parts of Neo Kit, the desk and Prefs, built in that group |
| With Cabinet Pro, Quill and DreamCatcher (group 5) | 764 file notes, 772 archives as folders, 760 Quill page tools, 761 Sheet | Each one grows its program when that program is coded |
| With the move to Genode on seL4 | 777 TLSF | It belongs to the kernel memory paths |
| 1.1 | 766, 767, 774, 775, 778 | After 1.0, in the 1.1 order |

Together the MorphOS review is about **18 pm in 1.0** (759 to 765, 768 to 773, 776, 777) and **14.5 pm in 1.1** (766, 767, 774, 775, 778). Next free step: 787 (779 to 785 are the Sculpt OS steps of docs/SCULPT; 786 is below).

### Remote desk: VNC server and RDP client (1.1, step 786, added 16 December 2026)

The owner chose (16 December 2026): *"VNC server, RDesktop: put them in 1.1."*

| # | Idea | Goes into (no new program) | Start menu / icon and pull-down menu | Inspired by (source, platform, year) | Serbian angle |
| --- | --- | --- | --- | --- | --- |
| M25 | **Remote desk both ways**: a **VNC server** so another computer (or a phone) can see and help on this Neo desk, off by default, only on the home network unless the user allows more, a password and a lamp on the Bar while someone watches, *View only* or *Allow control*; and an **RDP and VNC client** that opens a Windows PC or another computer in an ordinary Neo window (clipboard, files by drag and drop, sound) | Window to my Neo (step 355), Prefs › Sharing, Cabinet Pro for files | Prefs › Sharing › Let someone see my desk; start menu Network › Remote desk…; Neo DOS `VNCSERVER ON`, `REMOTE <host>` | VNCServer (MorphOS 3.6), RDesktop and RDesktopGui (MorphOS 3.2, 3.4); RFB/VNC (Olivetti and Oracle Research Lab, 1998); FreeRDP (2009); KRDC and Remmina (Linux) | Help a parent or grandparent from your own computer: *Pomozi mi* button sends a one-time code instead of an address |

| Step | Version | Work | About |
| --- | --- | --- | --- |
| 786 | 1.1 | M25, VNC server (wayvnc-style, off by default, password, lamp, view only or control, one-time *Help me* code) and RDP/VNC client in a Neo window (FreeRDP, LibVNCClient), clipboard and file drop; x86_64 first (ARM stub) | 2 pm |

See also [ATARI.md](ATARI.md), [FEATURES.md](FEATURES.md), [AMIGA.md](AMIGA.md), [GAMES.md](GAMES.md), [NETWORK-DATA.md](NETWORK-DATA.md).

## Code: steps 776, 769 and 773 (17 December 2026)

| Step | What works | Not yet |
| --- | --- | --- |
| 776 | Neo DOS `HASH <file> [SHA256|CRC32]`, `TIMEIT <command>`, `NEWER <a> <b>` (sets `newer` 1 or 0), `PATHPART DIR|FILE|BASE|EXT|VOLUME <path>`, `TEE <file> <command>` (the output on the screen and in the file, through a capture in `neo-rt`), `REQUESTSTRING "<question>" [VAR=] [DEFAULT=]`, `REQUESTCHOICE "<title>" "<text>" "<a|b|c>" [VAR=]` (a number or the first letters), `WAITFOR <file> [TIMEOUT=]`, `BATTERY`, `NETSTAT`, `QUOTE <text>` (`*"` and `**` the AmigaDOS way) | `BATTERY` reads nothing yet (ACPI battery methods need AML); `NETSTAT` has no connections to list until TCP (step 276); requesters are text in Neo DOS, the Neo Kit window comes with the desk's requester |
| 769 | `FREEZE <task|name>` and `THAW <task|name>` (PAUSE and RESUME of steps 206 and 207 by a program's name too), `FREEZE` alone lists the frozen ones; Neo › *Freeze a program (FREEZE)* | The button in the Caretaker and on the Bar |
| 773 | `neo:` links typed alone or with `OPEN`: `neo:prefs/<word>`, `neo:dos/<command>` (`+` and `%20` for spaces), `neo:folder/<volume:path>`, `neo:help/<topic>`; `LINK <command>`, `LINK PREFS <word>`, `LINK FOLDER <path>` make one; Neo › *Tools › Make a link (LINK)* | *Copy link* in Prefs and Cabinet (clipboard), links clicked in Quill and Letter |

Inspired by: MorphOS 2.0 to 3.20 (2008 to 2025), AmigaDOS 3.1 `PATHPART`, `REQUESTSTRING`, `REQUESTCHOICE` (1994), Unix `tee` (1974) and `time` (1971), Windows `ms-settings:` links (2015).

## Code: steps 762 and 764 (17 December 2026)

| Step | Done | Not yet |
| --- | --- | --- |
| 762 | `PREFS <words>`: every word must match, in Serbian or English, with or without č ć š ž đ; 30 words of other systems (Windows *control panel*, *wallpaper*, *ease of access*, Mac *appearance*, *universal access*, AmigaOS *screenmode*, *locale*, *wbstartup*, Serbian Windows *pozadina*, *bežična* ...) say which Neo word they mean; `neo:prefs/<word>` links (step 773) are the direct links | The search field of the graphic Prefs window (Neo Kit, steps 617 to 619), *Settings for this…* in right-click menus |
| 764 | `FILENOTE <file> "<note>"`, `FILENOTE <file>`, `FILENOTE <file> ""`, `FILENOTE LIST`, `FILENOTE FIND <word>`; `DIR` shows the note under its file; kept in `DH0:filenotes` | A real extended attribute in diskfs (the note does not follow a `COPY` or `RENAME` yet), the Note column and *Hidden files* in Cabinet Pro (not coded yet) |

Inspired by: FILENOTE (AmigaDOS, 1985), Ambient's Comment column (MorphOS), the search of Windows Settings (2015) and macOS System Settings (2022). Test list: REAL-PC-TEST 4bi.

## Code: steps 772, 763 and 765 (17 December 2026)

| Step | Done | Not yet |
| --- | --- | --- |
| 772 | neo-zip.library (alias xadmaster.library): ZIP read (stored and deflate, CRC-32 checked), written (stored and deflate, step 772 second part); `ZIP LIST`, `ZIP TYPE`, `UNPACK [TO]`, `PACK <folder/ or pattern>`; names cannot leave the folder | Archives shown as folders in Cabinet Pro and the Drawer, LhA, 7z, tar.gz; archives over 2 MB |
| 763 | `DISKHEALTH`: the NVMe health log (temperature, life used, spare, hours, power cycles, unsafe shutdowns, media errors) and a verdict in plain words; the kernel keeps the admin queue for it (HW call 41) | SATA SMART through AHCI, the Caretaker's Disks page, the Lamp, the trend over time, `IMAGE WRITE` to a stick (writing to USB sticks needs the Installer's safety checks first) |
| 765 | *Generalka* checks in CI: host tests that feed thousands of damaged inputs to every file reader Neo has in a library (ISO 9660/Joliet, ZIP and inflate, WAV header and markers, code pages); they found and fixed a crash on a too-short ISO directory record; `VER` names the release kind | Miri and sanitizers (need a nightly toolchain in CI), DOCX/XLSX/PNG/QOI readers (not coded yet), Renewal's label |

Inspired by: xadmaster.library (Amiga, 1998), SMARTDoctor (MorphOS 3.20, 2026), smartmontools (2002), MorphOS 3.22 and Snow Leopard (fixes-only releases). Test list: REAL-PC-TEST 4bj.

## Code: step 770 (17 December 2026)

| Step | Done | Not yet |
| --- | --- | --- |
| 770 | Event scripts `DH0:s/on-start`, `on-network` (the first time NTP or ROUTE find the network), `on-stick` (a stick mounted), `on-shutdown` (ENDCLI or shutting down); `EVENTS` lists them, `EVENTS TEST <event>`, `EVENTS OFF` / `ON` | Battery low (waits for the battery reading), a stick plugged in without MOUNT, the Startup Editor page in Prefs |

Inspired by: WBStartup and the Startup Editor (MorphOS), udev rules (Linux), Folder Actions (Mac OS 9, 1999). Test list: REAL-PC-TEST 4bk.

## Code: steps 768, 771 and 777 (17 December 2026)

| Step | Done | Not yet |
| --- | --- | --- |
| 768 | The lock screen on **Win+Shift+L** and `LOCK` (SR `ZAKLJUCAJ`): the clock, Dijana asleep, notifications hidden; `LOCK PIN <pin>` keeps only its SHA-256 in `ENVARC:lockpin`; the kernel takes every key while locked, so no program sees the PIN; 30 s wait after five wrong tries (HW call 43) | A password per profile (profiles are 1.1), the lid and the screen saver, the Neo Kit window to set the PIN |
| 771 | The kernel's clipboard (64 KiB, HW call 44): `CLIP`, `CLIP <text>`, `CLIP LAST` (the last command's whole output), `CLIP LATIN` / `CLIP CYRILLIC`, `CLIP SAVE` / `LOAD` (SR `OSTAVA`); in the terminal a click picks a line, a second click a range, Ctrl+V types it | Selecting in every Neo Kit field and window, *Copy the whole message* in dialogs |
| 777 | TLSF in the Fortress (`fortress/src/mem/tlsf.rs`): O(1) allocate and free from a 2 MiB real-time pool; the sound clip buffer (HW call 40) comes from it; a self-test at boot (512 blocks x 8 rounds) compares its worst time with the kernel heap's | Drivers and the compositor on it; the timing test as its own CI job |

Inspired by: the MorphOS lock screen and its clipboard.device (MorphOS 3.x), TLSF (M. Masmano and others, 2004). Test list: REAL-PC-TEST 4bq.
