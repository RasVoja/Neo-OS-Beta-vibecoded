# Neo Boing Platinum OS: status and targets

**English** · [Srpski](STATUS.sr.md) · Updated 29 November 2026

> **Ease of look, ease of feel, ease of work, and real fun.** (the official leitmotiv) · *Just open the toolbox and work.* · *The best files are yours to view, use and make.* · *Jack of all trades.*

This page tracks what is done and what is planned, area by area. It also sets the **contribution threshold**: the point at which the code moves from the private working repository into this one, so that others can build it, run it and add to it. The threshold was reached on 18 November 2026, and development continues here.

## Tags

**ARM / aarch64: UNTESTED, UNFIXED.** The project has no Raspberry Pi 5 or other ARM machine, so aarch64 runs only in QEMU; an intermittent boot failure is known and not fixed. ARM testers, please report as an Issue: [fortress/src/arch/aarch64/README.md](../fortress/src/arch/aarch64/README.md).

Every item below and in [FEATURES.md](FEATURES.md) carries one tag: **[done]** works and is tested in CI · **[next]** being built now · **[lite]** planned for Neo Boing Platinum OS Lite on generic x86_64 and ARM, can enter the plan now · **[concept]** needs Neo hardware that does not exist (concept hardware). Anything that does not need Neo hardware is [lite].

## Milestones

| Milestone | Meaning | State |
| --- | --- | --- |
| **M0: kernel seed** | A small kernel that boots, runs isolated Rust programs and passes an automatic boot test | [done] |
| **M1: open for contributions** | The code moves here. Two architectures, programs loaded from disk, keyboard, screen, a minimal shell and a first window, with a contributor guide and starter tasks | [done], 22 of 22 targets (18 November 2026) |
| **M2: Neo Boing Platinum OS Lite alpha** | Boots from USB on a real PC (Neo Revive), network, Neo Kit windows, file manager, first everyday apps, the Linux box with Flatpak (first games, Album, FilmCraft, PhotoCraft, qBittorrent) | [next]: real-PC boot work has started |
| **M3: Neo Boing Platinum OS Lite beta** | Updates (Renewal), privacy (Lock), backups (DeLorean), Treasury catalogue, Help program with F1, Serbian and English complete | [lite] |
| **AmigaOS feature set** | AROS API layer, shell and C: commands, Zune, Wanderer, Directory Opus 5, FS-UAE and Janus-UAE, about 106 person-months net, plus A10 screen drag in Neo's own compositor; see [AMIGA.md](AMIGA.md) | [lite]: FS-UAE and shell commands with M2, screen drag with the compositor, the rest after M3 |
| **Classic Mac look and software** | Classic windows and controls for the "First Desk" theme, classic Mac emulators in Arcade, an evaluation of the System 7 reimplementation (Kelsidavis/System7, MIT); about 13 person-months; see [CLASSIC-MAC.md](CLASSIC-MAC.md) | [lite]: the theme with M3, the rest after M3 |
| **Games, creative and music apps in Lite** | Ready-made games through Flatpak, Arcade (MAME, DOSBox, ScummVM, RetroArch), Neo's own games; FilmCraft (Kdenlive), PhotoCraft (GIMP and Inkscape), Album (gThumb); HippoPlayer, qBittorrent, Hydrogen, tracker; see [GAMES.md](GAMES.md), [CREATIVE-APPS.md](CREATIVE-APPS.md), [MUSIC.md](MUSIC.md) | [lite]: Flatpak programs with M2, Neo Kit versions after the desktop |
| **DreamCatcher, together apps, Plan 9 ideas** (added 28 November 2026) | DreamCatcher (mind map, documents, workflow); Channel (FreeTube, YouTube and PeerTube without adverts), Meeting (Jitsi), Broadcast (OBS), Decks (Mixxx), Quill Together; Neo Plumber, `p9fs`, union mounts, per-process namespace; School Bell and the ZX Spectrum box; SchoolDesk, Weather, Collection, Reader PDF tools, VideoCraft; see [DREAMCATCHER.md](DREAMCATCHER.md), [TOGETHER.md](TOGETHER.md), [PLAN9.md](PLAN9.md), [EVERYDAY-APPS.md](EVERYDAY-APPS.md) | [lite]: Flatpak programs with M2; `p9fs` with the Linux box; Plumber and DreamCatcher after Neo Kit; coding steps 160 to 189; about 42 person-months |
| **Write, send, talk** (added 28 November 2026) | Quill in three modes (plain text, Markdown WYSIWYG, HTML WYSIWYG) with export to HTML, PDF, EPUB and Send as mail; Letter (mail, earlier working name Pigeon; inspired by YAM and Iris); Talk (chat with no account, inspired by WookieChat); SchoolDesk class view and screen broadcast; see [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md) | [lite]: after Neo Kit and the system web view; coding steps 194 to 205; about 24 person-months |
| **Tasks, temperature and Map** (added 28 November 2026) | A running program is a *task* everywhere (Caretaker, Neo DOS `TASKS` and `BREAK`); the Lisa-style workspaces are now Projects; temperature next to the clock on the Bar, click to Caretaker; Map with offline OpenStreetMap, routes, the address datatype and school assembly points; see [TASKS.md](TASKS.md), [MAP.md](MAP.md) | [lite]: steps 206 to 214; about 14 person-months |
| **From MorphOS** (added 28 November 2026) | Mount an ISO by right-click, Arcade Amiga wizard, gadget menus, a disk as a file, breadcrumb bar in Cabinet Pro, emulation in a window, Clips (clipboard history); see [MORPHOS.md](MORPHOS.md) | [lite]: steps 215 to 221; about 9 person-months |
| **One look, one kit; Installer and drivers** (added 28 November 2026) | Neo Kit gadget classes, one theme file, Neo icons, thumbnails, one notification server, iconify, `SSH:`; a graphical Installer with partitions, a plan in words and undo; hardware check and driver offers; see [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [INSTALLER.md](INSTALLER.md) | [lite]: steps 222 to 232; about 21 person-months. No installer exists yet |
| **Advanced features** (added 28 November 2026) | AxRT for AROS programs (2.0), boot menu, Neo Startup Editor, Stack & Tile, font rendering, a screen of its own, one script for every program, network printing, union folders, Neo network disk, Neo Starter Pack; see [ADVANCED.md](ADVANCED.md) | [lite]: steps 233 to 244; about 22 person-months. Nothing coded yet |
| **Neo DOS commands from AmigaDOS and MorphOS** (added 28 November 2026) | Full `ASSIGN`, templates, `#?` patterns, `ASK` and `IF WARN`, `CHARSETCONVERT`, `CHANGETASKPRI`, `MOUNT SSH:`/`SMB:`/`P9:`, `MIRROR`, `AUTOMATE`, `NTP`, `PING`, `ROUTE`, `TRACE`; see [NEO-DOS.md](NEO-DOS.md) | [lite]: steps 245 to 250; about 5 person-months. Today's Neo DOS has `*` and `?` patterns and one-line `IF` |
| **More in each program, not more programs** (rule set 28 November 2026) | Browser with two engines, FinalBurn Neo in Arcade, PhotoCraft pixel art mode, Gramophone Production (the Tracker and beatmaker fold into it), Caretaker Cleaning tab, DreamCatcher tables, Lock a folder; see [MORE-IN-EACH.md](MORE-IN-EACH.md) | [lite]: steps 251 to 257; about 16 person-months. No new programs |
| **Neo BASIC from SuperBASIC, NextBASIC and BASIC 65; ICE Look theme** (added 29 November 2026) | Procedures, named loops, `SELect ON`, slicing, `WHEN ERRor`, Toolkit II files, channels, tasks and formatting, matrices, sprites and `PLAY` through PhotoCraft and Gramophone, the split editor with `RENUM`, a freeze key in Neo BASIC and Arcade; a QL-style theme with paper and ink colours and a SymbOS-style theme; tiles as tasks with messages; see [NEO-BASIC.md](NEO-BASIC.md), [THEMES.md](THEMES.md) | [lite]: steps 258 to 269; about 20 person-months. No new programs |
| **Ideas from OS-9** (added 29 November 2026) | Modules checked before use (driver check), shared modules with link counts and `MDIR`, named shared data between tiles, task groups System/Yours/Background, priority aging; see [ADVANCED.md](ADVANCED.md) | [lite]: steps 270 to 273; about 6 person-months |
| **Handlers, settings, updates, speed and fun** (added 29 November 2026) | `NIL:`, `PIPE:`, `TCP:`, `UDP:` handlers and `SPEAK` in Neo DOS; settings in per-program `ENV:` with ten versions and backup; Renewal with one button and differential updates (after MorphOS Grunch); AutoTune; screen savers from the Hidden Treasure; news widget with categories, offline queue and keyword filter; ICE Look rules in the dark and high-contrast themes; Potjera combat racer (games plan); see [NEO-DOS.md](NEO-DOS.md), [ADVANCED.md](ADVANCED.md), [INSTALLER.md](INSTALLER.md), [EASTER-EGGS.md](EASTER-EGGS.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [GAMES.md](GAMES.md) | [lite]: steps 274 to 285; about 18 person-months. No new programs |
| **Six more looks** (added 29 November 2026) | Ambient (MorphOS), Workbench with an AROS variant, AmigaOS 4 (Reaction), Gold Cabinet (after Neo Geo MVS/AES), GEOS ("retro lite") and Spectrum (ZX Spectrum 128 and Next) themes, each one theme file with "Inspired by" credits; see [THEMES.md](THEMES.md) | [lite]: steps 304 to 309; about 5 person-months. No new programs |
| **Nine more looks: Windows, Linux and Atari TOS** (added 29 November 2026) | Grey Office (after Windows NT 4.0 and 2000), Glass (Vista and 7 visual elements), Retro Window (3.1, 95, ME; lower priority), Clear Grey (MATE), Soft Dock (Zorin OS and Ubuntu), Frost (Deepin), GEM Look (Atari TOS), MiNT Look (FreeMiNT, N.AES) and Press Desk (Calamus DTP), each one theme file with "Inspired by" credits; see [THEMES.md](THEMES.md) | [lite]: steps 316 to 324; about 6 person-months. No new programs |
| **Three console looks, Arcade Hall skins, consoles in the whole system** (added 29 November 2026) | Lilac Pad (after the Super Nintendo), Turbo Black (Sega Master System and Mega Drive / Genesis, two modes), Night Cat (Atari Jaguar, keypad overlay); seven Hall skins chosen apart from the theme (Platinum, Gold Cabinet, Silver Remote for CDTV, Blue Disc for CD32, and the three console looks); console games known by content, free engine per console, BIOS check, pad layouts; the rule *Respecting console brands*, no PlayStation look; see [THEMES.md](THEMES.md), [GAMES.md](GAMES.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md) | [lite]: steps 376 to 381; about 6 person-months. No new programs |
| **Osternostalgie, the East European space-age look** (added 30 November 2026, low priority) | Poster red, cream and cosmic navy, plastic-case windows, crayon space-poster backdrops, Neo DOS KC mode, the five-year plan progress bar, Sputnik, Planetarium and Laser show, cassette-deck Gramophone, Comrade Robi (*"Yes, comrade!"*), Dijana the cosmonaut; retro look, not a political message; see [OSTERNOSTALGIE.md](OSTERNOSTALGIE.md) | [lite]: steps 412 to 418; about 3 person-months. No new programs |
| **Neo Zen, Neo Anywhere and an honest comparison** (added 30 November 2026) | Ten Neo Zen lines (from the Zen of Amiga), slogan *Neo Zen: less waiting, more making*, moniker *the calm OS*, promo video script; Anywhere badge and *Carry your Neo* USB guest session; kind, fact-checked slogans about Commodore USA and Commodore OS; Windows 11 vs Linux vs NBPOS table and bar chart by eight categories, marked as an estimate; see [NEO-ZEN.md](NEO-ZEN.md), [COMPARISON.md](COMPARISON.md) | [lite]: steps 390 to 396; about 2.8 person-months. No new programs |
| **Neo SysInfo: comparable BENCH** (added 30 November 2026, LOW priority) | BENCH against reference machines (QEMU, Pi 5, Zen 2, Intel 10th gen), descriptive and numeric results with an average mark, funny SR/EN lines, a SysInfo-style window with bar charts, anonymous `BENCH SAVE`, later a sysbench-style standard part; inspired by SysInfo (Amiga, 1990s); see [SYSINFO-BENCH.md](SYSINFO-BENCH.md) | [lite]: steps 419 to 424; about 2.2 person-months. Ten memory tests and a score already done (PR #138) |
| **Disc mode, the Neo CD player** (added 29 November 2026) | Gramophone's Disc mode with the look of the 3DO and Amiga CDTV/CD32 players: spinning disc, cover art and track names found by themselves, Concert mode with remote and game controller, optional lyrics; audio CD, files, gapless, internet radio, podcasts; auto-mount, Eject, rip to library; see [MUSIC.md](MUSIC.md), M7 | [lite]: steps 310 to 315; about 6 person-months. No new programs |
| **Video, the trade of our day** (added 29 November 2026) | FilmCraft as the default video program: FFV1 master, ProRes or DNxHR proxies made in the background, AV1 delivery, H.264/HEVC/AV1/VP9/FFV1 out of the box, hardware encoding (Intel Arc AV1, AMD VA-API, NVIDIA NVENC), *Convert to…* by right-click with Web, Phone, Archive, YouTube presets; see [CREATIVE-APPS.md](CREATIVE-APPS.md) | [lite]: steps 286 to 291; about 9 person-months. No new programs |
| **Arcade Hall, the game launcher** (added 29 November 2026) | Big cover tiles, a clip on focus, shelves by genre and platform, quick search, couch mode and gamepad; emulators built from upstream and kept fresh through Renewal (after MorphOS Grunch); see [GAMES.md](GAMES.md) | [lite]: steps 292 to 297; about 8 person-months. No new programs |
| **Graphics, older PCs and file systems** (added 29 November 2026) | Neo RTG (one layer over every card, capability record, fallbacks 800 x 600, 1024 x 768, 1920 x 1080, Efficient/Pro/HDR profiles, light native Xe display driver); Neo for Retro PC (early x86_64, Core 2, older ARM, OpenGL 2.1 path); the native Neo file system (no swap, copy-on-write, journal, dynamic disk cache, protected system volume, user volume first) and handlers for FAT32, exFAT, ext3/4, NTFS, btrfs, OFS/FFS, SFS, PFS3; see [GRAPHICS.md](GRAPHICS.md), [FILESYSTEM.md](FILESYSTEM.md), [INSTALLER.md](INSTALLER.md) | [lite]: steps 333 to 344; about 58 person-months. Today: GOP framebuffer only, the ustar-based file system |
| **DeLorean, help, the pointer and two languages** (added 29 November 2026) | DeLorean backup and restore (one tar and zstd file with settings, documents and the Desk, a preview of the past, two confirmations, a return ticket, DeLorean Rescue for emergencies); help and search for the whole OS, the first-start tutorial and *If you are coming from…* pages with videos; a white pointer with a black edge in 1x, 2x and 3x, per theme; a quick language switch by the clock, bilingual Neo DOS, Serbian Cyrillic keyboard later | [lite], plan: steps 361 to 374, about 29 person-months ([BACKUP.md](BACKUP.md), [HELP.md](HELP.md), [THEMES.md](THEMES.md), [FEATURES.md](FEATURES.md)) |
| **Accessibility** (added 28 November 2026) | High-contrast theme, keyboard-only use, screen reader over AT-SPI2 (Orca), scalable interface, reduced motion; see [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) | [lite]: coding steps 150 to 159, with the desktop and Neo Kit |

## M1 targets by area

### Kernel (Fortress) · 5 of 6

- [x] Boots on x86_64 under QEMU, with a serial console and a boot test in CI
- [x] CPU exceptions, the kernel's own page tables, a stack guard page
- [x] All physical memory managed, a kernel heap
- [x] Timer, preemptive scheduler, sleeping and parking threads
- [x] Boots on AArch64 (QEMU `virt`) with the same boot test: page tables, timer, scheduler and message ports run there too
- [x] Decision recorded: when the bootstrap kernel gives way to Genode on seL4: accepted 2026-11-15, with the Genode trial started at once. The first Neo program already runs unchanged as a Genode component on seL4 under QEMU (2026-11-18)

### Programs and messages (Exec-N seed) · 5 of 5

- [x] Programs in user mode, each in its own address space, with system calls; a crash stops only that program
- [x] Named message ports and capabilities (send and receive rights, lookup permission)
- [x] Rust runtime for programs, ELF loader
- [x] Programs loaded from a disk image instead of being built into the kernel (boot image and virtio disk)
- [x] Shared-memory rings for large messages: a lock-free ring in a shared block with a port as the doorbell; a self-test sends a megabyte through a 64 KiB ring on both architectures

### Drivers and services · 4 of 4

- [x] Console service in user mode: the only program that touches the serial port
- [x] Keyboard input: PS/2 driver in user mode on x86_64, virtio-input on AArch64; US and Serbian Latin layouts (Alt+Shift or a click on the Bar switches; the Bar shows US or SR), with č, ć, ž, š, đ typed into Neo DOS and its window
- [x] Simple framebuffer service (pixels on screen; the desk fills the boot loader's screen up to 2560 x 1440, 1920 x 1080 asked first on PCs): display service in user mode on x86_64 (VGA) and AArch64 (ramfb), the same program on both
- [x] Block devices (virtio, and NVMe on PCs, read only unless it is a Neo disk) and a file system on the disk that can be written (files are appended to a ustar archive, so `tar` still reads it; reading only on the boot image)

### Shell and desktop · 2 of 2

- [x] Neo DOS, minimal: list, show, run, write, copy, rename and delete files, scripts and a startup sequence, the clock (`DATE`, `TIME`, file dates in `DIR`), text tools (`SEARCH`, `FIND`, `HEAD`, `TAIL`, `WC`, `SORT`, `UNIQ`, `TAC`, `NUMBER`, `CMP`, `HEXDUMP`) and `CALC`, `REPEAT`, `WAIT`, `ALIAS`, `DU`, `NEWEST`, `CRC`, `MOVE`, `TREE`, `MORE`, `PROMPT`, `SAVECFG`, wildcards, `TOUCH`, `REPLACE`, `SET` and `$name`, `IF`, `FOR` and the line editor `EDIT` (writing on DH0: when the disk is writable; Neo DOS 0.6, with the BOOT: and DH0: volumes, on both architectures; the command line can be edited with the arrows, Home, End and Delete, and Up and Down bring back earlier commands)
- [x] First window on screen and the Clock tile (desktop roadmap D0 to D3): the window is drawn and can be dragged with the mouse, and the Clock tile ticks, on both architectures

### Ready for contributors · 2 of 5

- [x] One-command boot test, run by CI on every change
- [x] Step-by-step progress log
- [x] Contributor guide: building, code style, how to add a program or a service (in English and Serbian; it moves here with the code)
- [x] Licence chosen for the code: GNU GPL version 3 or later, for this repository and the development one
- [x] At least ten starter tasks as issues, each with a clear test: twelve, issues #3 to #14

## After M1

- **Hardware path [next]:** UEFI boot on real PCs (reference: AMD Zen 2 and Intel Core 10th generation), then the Raspberry Pi 5 [lite] (the Pi 4 as well). Expected performance on these machines: [FEATURES.md, section 4](FEATURES.md#4-performance-on-todays-hardware-estimate).
  - [x] A bootable PC image (ISO for CD or USB stick): GRUB loads Fortress with Multiboot2, on BIOS and UEFI; tested in CI with SeaBIOS and OVMF
  - [x] The desk on the screen the boot loader sets up (UEFI GOP or VBE), tested with no VGA card at all
  - [x] USB keyboard and mouse (xHCI controller, device setup, HID boot reports, interrupts by MSI or MSI-X)
  - [x] Real-PC groundwork: every PCI bus and high BARs, USB hubs, ACPI tables (CPUs, interrupt routing, power off)
  - [x] Ready for testers: USB devices plugged in and pulled out while running (on the PC's ports and behind hubs), the boot messages and the USB and PCI devices on screen (`BOOTLOG`, `USB`, `PCI` in Neo DOS), a test guide and a report template ([REAL-PC-TEST.md](REAL-PC-TEST.md))
  - [x] Steps 121 to 125 (28 November 2026): mice and tablets in their own report protocol (report descriptors: report IDs, 16-bit movement, wheel, absolute positions), USB endpoints reset after a stall; Ctrl, Alt, Shift and the Neo key reach the window in focus with every key (Ctrl+C, Ctrl+X and the rest), the number pad, Page Up and Down, F1 to F4; the close box frees a window's memory, a second click closes a window whose program does not answer; every processor started (ACPI MADT, INIT and SIPI, a job queue per processor with work stealing, `CPU` in Neo DOS); the framebuffer write-combining (PAT) and copied in whole rows
  - [x] Steps 131 to 133 (29 November 2026), after the first Threadripper report: "Did you mean" for mistyped commands (BOOT.LOG runs BOOTLOG), MEM/AVAIL, TASKS/STATUS, VER; a plain WRITE on read-only BOOT: goes to DH0:; HELP wrapped at 80 columns
  - [x] Steps 134 to 136 (29 November 2026): ENV: and ENVARC: in Neo DOS, the Amiga way: SETENV, GETENV, UNSETENV, ENV, ENVARC; ENVARC: on DH0: is loaded into ENV: at every start and is protected from DELETE, RENAME and MOVE (FORCE to override); SETENV SAVE keeps all of ENV:
  - [x] Step 137 (29 November 2026): VER shows the release, the test build's date and commit, the processor and the kernel; VER <program> and VER ALL read each program's AmigaOS-style `$VER:` string
  - [x] Steps 126 to 130 (29 November 2026): a block of its own for every processor (its number, its TSS and its `syscall` stack, reached with `swapgs`), the base for threads on every processor; a picture of its own for every window (dragging only moves it, the program draws nothing); a window can become a screen of its own and be pulled down by its title bar, as on the Amiga (screen box, depth box, Neo+F, Neo+M, Neo+N); windows slide into the Bar when minimized and back out; the desk by keys (Neo+Tab, Neo+H, Neo+W)
  - [x] Step 138 (29 November 2026): Restart in the Neo menu, Ctrl + both Neo keys restarts as Ctrl+Amiga+Amiga, the ACPI reset register first
  - [x] Step 139 (29 November 2026): windows resized by their right and bottom edges and the corner; a double click on the title bar maximizes and restores
  - [ ] First boot on real PCs
- **Genode on seL4 (decision 0001) [next]:**
  - [x] An unchanged Neo program runs as a Genode component
  - [x] Ports and messages between Neo programs (the neo_ports server)
  - [ ] Wake-up by signal, shared memory, handles in messages; then Neo DOS
- **Desktop [next]:** [done] Dijana, the logo and first resident, lives on the Bar (greets, sniffs, sleeps, answers a click, gives a tip after an error, says good night at shutdown); [done] the compositor's first piece (the desk is drawn in memory and copied to the screen, no flicker); [done] the Meter tile (processor, memory, threads) under the Clock and the Calculator tile; the Neo menu on the Bar (About, Help, Restart, Shut down); [done] close boxes on windows, minimizing, and the window list on the Bar; [done] a picture per window, screens of their own pulled down by the title bar (Amiga A10), the slide into the Bar, the desk by keys (Neo+Tab, H, W, F, M, N); next Shelf and Bar, drag and drop, Neo menu and command palette, then the Neo Silver look.
- **Files [lite]:** Cabinet Pro (dual pane, Magellan rules), Crunch (compression formats), Btrfs and EROFS.
- **Everyday apps [lite]:** browser, office, mail, Album (gThumb), Gramophone with HippoPlayer, qBittorrent, through mature open projects in the Linux box first.
- **Games [lite]:** SuperTuxKart, 0 A.D., Luanti, Frozen Bubble, Battle for Wesnoth through Flatpak; Arcade with MAME, DOSBox, ScummVM, RetroArch; then Neo's own games ([GAMES.md](GAMES.md)).
- **Open Translation [lite]:** right-click a document, choose *Translate to…*, get it in a major world language; LibreTranslate with Argos Translate models, local and offline once the language packs are in, no Google or other cloud service ([FEATURES.md](FEATURES.md)).
- **Monitors and video walls [lite]:** one continuous desk across monitors, windows that remember their monitor, Move to › Monitor 2, monitor profiles, a video wall and showing one window on a projector; after the compositor and the first display driver that lists monitors ([MULTI-MONITOR.md](MULTI-MONITOR.md)). What only NBPOS does is listed in [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).
- **Help [lite]:** the user guide as HTML and PDF already exists in [guide/](../guide/html-en/index.html) [done]; the Help program, F1 and pictures of the real screen come with the desktop ([HELP.md](HELP.md)).
- **From Atari, p.OS, Amithlon and Amiga Anywhere [lite], plan:** GEM conveniences, open drag and drop, Arcade Atari box, Page mode in Quill and the Print room, MIDI from the first minute (steps 345 to 350, [ATARI.md](ATARI.md)); tidy-up after a program, a classic session from the boot menu, Neo Anywhere programs (steps 351 to 354, [MORPHOS.md](MORPHOS.md)); about 29 person-months.

## Overall progress against the specification

The specification estimates Neo Boing Platinum OS 1.0 at 5 350 person-months. The coding done so far is about 7 210 engineering hours, roughly 45.1 person-months or 0.84% of that estimate (after step 137, 29 November 2026). This counts the kernel seed and the first desk (with Dijana). Part of it may be replaced when the system moves to Genode on seL4, so it is an upper bound.

## Concept hardware (separate)

> Not a milestone of the system and not a blocker for it. The Neo 500, 2000 and 4000, the NeoPocket handheld, the Neo 100, the Neo chips and FPGA cores are concept hardware, a vision for later; Lite uses software versions of everything they would add ([CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)). Claude integration is a distant-future idea, not guaranteed.
