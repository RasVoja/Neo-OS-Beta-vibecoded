# NBPOS feature list

**English** · [Srpski](FEATURES.sr.md) · Updated 25 December 2026

One page with everything NBPOS (Neo Boing Platinum OS) does or plans to do, tagged by scope. Details live in [STATUS.md](STATUS.md) (milestones), the specification (PDF) and the plan pages linked at the end.

## Scope rule

**One system, split by version.** Neo Boing Platinum OS on x86_64 and ARM takes in everything from the earlier full and pro design that software can do on today's hardware. The goal is to prove the system on an existing platform first. Features are split across versions 1.0, 1.1, 1.2, 1.3 and later. A build tuned for Neo hardware would only be an optimisation sub-version of the same OS, not a separate edition.

**Platforms: x86_64 and ARM only.** The yardsticks are a Raspberry Pi 5 (minimum), an AMD Zen 2 PC (reference) and an Intel Core 10th generation PC; what each one is expected to do is in section 4.

Dedicated Neo hardware that does not exist is a separate concept (concept hardware). It is kept only in the last section of this page, and in documents, videos and examples it carries a visible "concept" label so it is never mistaken for what runs.

Tags: **[done]** works and is tested in CI · **[next]** being built · **[1.0]**, **[1.1]**, **[1.2]**, **[1.3]** planned for that version of Neo Boing Platinum OS · **[later]** after 1.3, no version yet · **[concept]** needs hardware that does not exist (concept hardware).

Rule for the tags: anything that does not need Neo hardware gets the version it is planned for (**[1.0]** unless the roadmap puts it in 1.1, 1.2, 1.3 or later) and can go into the development plan now.

## At a glance

Updated 25 December 2026, at 5 % of the 1.0 work (ISO S-180). First parts count as [done] where you can use them today; the rest of the step stays [1.0].

| Area | [done] | [next] | [1.0] |
| --- | --- | --- | --- |
| Kernel and programs | Fortress on x86_64 (AArch64 in QEMU), SMP, NX/SMEP/UMIP, heap walls, SSE per thread, warm restart, the Minimum profile, Grim Reaper | Genode on seL4 | Renewal, Chronos, Lock |
| Boot and drivers | ISO for BIOS and UEFI, Secure Boot with our key, NVMe, SATA, USB 2/3 with UAS, sticks with FAT/exFAT, NTFS read, USB sound, Intel and Realtek LAN | The test machine (mouse, sound, every USB port, Marvell LAN), Arc display | Arc graphics driver, Wi-Fi, Bluetooth, network services |
| Desktop | Windows, menu bar with groups, right-click menus, Bar, tiles, 30 looks, eye candy on the processor, Snap and layouts, all windows at a glance, status strip, Neo DOS 0.7 (about 370 commands) and Neo BASIC | Gestures, the softer desk, the window base (Neo Kit) | Neo Kit whole, live language switch, Open Translation |
| Apps | Quill, NeoFilm (own window), Gramophone (Disc), the Room 2.5D, Calendar, Sheet, Today, sums and units, the Tester's list, Installer | Quill and NeoFilm to the end of 1.0, Gramophone and music | DreamCatcher, Voyager, Cinema, NeoPhoto, Album, the Linux box apps |
| Games | Arena 22 (first part) | | Neo's own games, Flatpak games, Arcade |
| Music | Gramophone plays WAV, Wave edits, tracker rows, samples | Piano roll, mixer, radio, mini player | HippoPlayer, Hydrogen, beatmaker |
| Help | F1 and F2 (manual) inside programs, HELP, MANUAL and LEARN in Neo DOS, beta manual | Help for every program in its round | Help program with pictures of the real screen |

## 1. Works now [done]

- Fortress kernel boots on x86_64 and AArch64 (QEMU), with a serial console and a boot test in CI.
- CPU exceptions, own page tables, stack guard page, all physical memory managed, kernel heap, timer, preemptive scheduler.
- Programs in user mode, one address space each; a crash stops only that program, and the **Grim Reaper** box in Neo DOS says which, why and where, with its **Guru Meditation** number (`GURU`, `GURU AGAIN`, `GURU OFF`); a kernel stop shows a calm *Software Failure* box with the number. *Inspired by: Guru Meditation (AmigaOS 1.x, 1985), Grim Reaper (AmigaOS 4.0, 2006).* See [AMIGA.md](AMIGA.md) A11.
- Named message ports and capabilities; shared-memory rings for large messages.
- Rust runtime (`neo-rt`), ELF loader, programs loaded from a disk image.
- User-mode services: console, keyboard (PS/2, virtio-input), framebuffer display, virtio block device with a file system that can be written.
- Keyboard layouts US, Serbian Latin (č, ć, ž, š, đ) and Serbian Cyrillic (step 374), switched with Alt+Shift or a click on the Bar's US / SR / СР box.
- Neo DOS 0.6 with BOOT: and DH0: volumes, line editing and history, BOOTLOG, USB and PCI; WRITE, COPY, RENAME and DELETE on a writable DH0:, ECHO > and >>, scripts (EXECUTE and `s/startup-sequence`), DATE and TIME, and small tools for text files: SEARCH, FIND, HEAD, TAIL, WC, SORT, UNIQ, TAC, NUMBER, CMP, HEXDUMP, plus CALC, REPEAT, WAIT, ALIAS, DU, NEWEST and CRC; wildcards in DIR, COPY and DELETE, TOUCH, REPLACE, variables (`SET`, `$name`), `IF`, `FOR`, and the line editor `EDIT`.
- First window, dragged with the mouse, the Clock, Meter and Calculator tiles, drawn through a back buffer (no flicker); Dijana on the Bar, with tips after errors and a good night at shutdown; the Neo menu (About, Help, Restart, Shut down; Ctrl + both Win keys restarts as on the Amiga); windows close with their close box, minimize to the Bar and are listed on it, change size by their edges and corner, and a double click on the title bar maximizes them.
- Bootable hybrid ISO for BIOS and UEFI (GRUB, Multiboot2), tested in CI with SeaBIOS and OVMF.
- The desk on the screen the boot loader sets up (UEFI GOP or VBE).
- USB keyboard and mouse (xHCI, hubs, HID boot reports, hot-plug on ports and behind hubs); PCI buses and high BARs; ACPI tables (CPUs, interrupt routing, power off).
- Genode on seL4 trial: an unchanged Neo program runs as a Genode component; the `neo_ports` server.
- Contributor guide, twelve starter tasks, GPLv3-or-later.
- Dijana's Bin: DELETE keeps a copy in the Bin (BIN, RESTORE, EMPTYBIN); NVMe disks: a Neo disk or a blank disk is written as DH0:, other disks are never written (memory disk instead); USB 3 hubs.
- Bluetooth adapters found and named (driver in steps 627 and 628, see [BLUETOOTH.md](BLUETOOTH.md)).
- Every processor has a block of its own (its number, TSS and syscall stack), step 126.
- Windows and screens (steps 127 to 130): every window keeps a picture of its own, so dragging only moves it; the screen box (or Win+F) makes a window a screen of its own, scaled up sharp on black, whose title bar is pulled down to show the desk above it, and the depth box (or Win+M) sends it behind the desk; minimized windows slide into their Bar button and back out. *Inspired by: AmigaOS screens, the depth gadget and Amiga+M/N (Amiga, 1985); the minimize animation of Windows 95 (PC, 1995).*
- Screen recorder and `TEMP:` (steps 520 to 525, 2 December 2026): `GRAB` takes a picture of the screen, `RECORD 60` records it while you work (a kernel thread, up to 10 pictures a second, QOI files), `scripts/rec-to-video.sh` makes an MP4; `TEMP:` (`T:`) is `RAM:t/`, empty after every restart, files older than 24 hours cleaned away by themselves, `TEMP CLEAN` empties it now. USB sticks with FAT32/exFAT, keys on the desk and video encoding come next ([SCREEN-RECORDER.md](SCREEN-RECORDER.md)). *Inspired by: `T:` in AmigaOS (Amiga, 1985), Grabbit (Amiga, 1987), Shift-Cmd-5 (macOS, 2018), the QOI format (2021).*
- The look from the Bar (step 151, 3 December 2026): a small button left of `US` shows the colours of the next look and switches to it with one click; Neo menu › Look and Win+L go through all three looks (Neo Silver, ICE, Roots), and Dijana names the new one. Since steps 382 and 383 the Neo menu also has *Backdrop* (the Roots backdrops) and *Gramophone* (the turntable tile). *Inspired by: the colour schemes of the Windows 95 Plus! pack (PC, 1995) and the light/dark switch in the macOS Control Center (2020).*
- **Quill, a small word processor** (steps 1600 to 1611 and Quill's half of 766, coded December 2026): Word and LibreOffice documents opened and saved by Quill itself, with no LibreOffice inside; three views on F5 (Page, Draft, Marks); a plain note stays Markdown; Serbian hyphenation in both scripts, *dopis* and *seminarski* templates; F8 help without a model, dates into *Today*; PDF, EPUB, HTML export. Guide with strengths, DreamCatcher and LibreOffice (today and plan): [QUILL-GUIDE.md](QUILL-GUIDE.md); promo text: [QUILL-PROMO.md](QUILL-PROMO.md).

## 1b. Keyboard shortcuts and reset [done]

USB and PS/2 keyboards (PS/2 since 2 December 2026). **The soft reset to remember is Shift + Alt + Alt**: hold either Shift and press both Alt keys (left Alt and right Alt / AltGr), in any order. It is the Amiga's Ctrl+Amiga+Amiga moved to keys every PC keyboard has, so it also works where the Win key is locked (gaming keyboards) or missing. The hard reset is **left Shift + right Shift + Esc**. The other habits keep working too:

| Keys | What happens | Origin |
| --- | --- | --- |
| **Shift + Alt + Alt** (either Shift, both Alt keys) | **Soft reset (primary)** | Amiga's Ctrl+Amiga+Amiga (Amiga, 1985), on any PC keyboard |
| Ctrl + Alt + Del | Soft reset | DOS, Windows |
| Ctrl + Win + Esc, Ctrl + left Win + right Win | Soft reset | Amiga's Ctrl+Amiga+Amiga with the logo key(s) |
| **Left Shift + right Shift + Esc** | **Hard reset**: the chipset restarts the whole machine, devices included | RISC OS style |

No numeric keypad is needed anywhere: the digits above the letters type the same digits, and Del next to Home and End works for Ctrl+Alt+Del.

Desk keys (steps 128 and 130), on every keyboard: they belong to the desk and never reach the window in focus.

| Keys | What happens | Origin |
| --- | --- | --- |
| Win+Tab (also Alt+Tab) | The next window, minimized ones too (they slide out of the Bar) | *Inspired by:* Windows Alt+Tab (PC, 1990) |
| Neo + H | Minimize the front window: it slides into its Bar button | *Inspired by:* Hide in classic Mac OS (Mac, 1988) |
| Neo + W | Close the front window (its program is asked first) | *Inspired by:* Cmd+W (Mac, 1984) |
| Neo + F | The front window becomes a screen of its own, and back | *Inspired by:* AmigaOS custom screens (Amiga, 1985) |
| Neo + M | The screen to the front, or behind the desk | *Inspired by:* Amiga+M (Amiga, 1985) |
| Neo + N | The desk to the front | *Inspired by:* Amiga+N (Amiga, 1985) |

Other shortcuts: Alt+Shift switches the keyboard layout (US, Serbian Latin, Serbian Cyrillic). The language button on the Bar (left of Dijana, step 615) switches the desk's language with one click: Serbian and English, English, Serbian Latin, Serbian Cyrillic (step 372; also Neo menu › Language, View › Language at the top, `SETENV SAVE lang cyr`). A click on the Bar's time shows the day and date. Win+E switches every effect off and back; `EFFECTS` in Neo DOS picks the profile Off, Calm, Full or Custom (steps 425 to 428: snap to an edge, rings that find the pointer, click ripple, copper title bars, the Boing ball).

## 2. Being built [next]

The order is the owner's plan from 5 % to 10 % (blocks, see [ROADMAP-1.0.md](ROADMAP-1.0.md#where-we-are)):

| Block | What |
| --- | --- |
| 1 | The test machine: mouse, sound over HDMI and the board, every USB port, the Marvell LAN, CPU profiles |
| 2 | Menus, gestures and the fluid desk (the 100 ms rule, the Do… box, undo instead of questions) |
| 3 | The softer desk: Candy, Night neon, Kids soft, desk icons and the Bin |
| 4 to 6 | MorphOS ideas, the window base (Neo Kit), Quill and NeoFilm to the end of 1.0 |
| 7 to 11 | Gramophone and music, DreamCatcher, Voyager, Cinema and photos, help |
| 12 to 16 | System 7 check, AROS and Scalos parts, the Linux box, the Arc display and graphics driver, Bluetooth, print and scan |

## 3. Planned for 1.0 and later [1.0]

**System**
- Renewal (one signed A/B update with one-click return), Chronos (snapshots, "back to yesterday"), Lock (per-app privacy, outgoing traffic log), Time Traveller (backups and restore, the earlier name Keeper, [BACKUP.md](BACKUP.md)), Find (one local index), Treasury (open-source app catalogue with reproducible builds).
- Linux box (applications domain) for Flatpak and POSIX programs; Bridge (FEX/Box64, Wine, Proton) on ARM; Android room (1.1).
- Native networking, audio and storage drivers for common hardware; Linux driver code only inside isolated components.
- Neo Revive: the system from a USB stick on old 64-bit UEFI PCs and Raspberry Pi 4/5 class boards, with a checked-computers list.
- Neighbourhood features: file sending to nearby computers, mail across the neighbourhood, borrowing power from bigger computers running NBPOS (Co-op).
- RAD: in the base version, in levels ([RAD.md](RAD.md)).

**Network, drivers and data** (added 28 November 2026; details in [NETWORK-DATA.md](NETWORK-DATA.md))
- **Built-in network services, in the datatypes spirit:** web view as a system service (WPE WebKit), remote folders over FTP, SFTP, SMB and WebDAV mounted as named disk icons on the desk (Amiga style: `NAS:`, `WORK:`), an opt-in local WebDAV server, Flash content through Ruffle, Java programs (`.jar` by double-click) through OpenJDK, and Open Translation by right-click. Every program uses them; Lock lists each one with its traffic.
- **Only the drivers that are needed (mount and devs):** a driver starts only when its device is found (already true in the Fortress for USB, virtio input and the disk); drivers described in `DEVS:`, volumes mounted on purpose with `MOUNT` and `ASSIGN`, devices plugged in later started at that moment.
- **Home networks and phones:** SMB and NFS for home shares and NAS, Syncthing for sync without a cloud, KDE Connect and LocalSend for the phone.
- **Databases:** SQLite built in for Cabinet Pro, Quill, Calendar, Album and Find; later a small database program for home lists; PostgreSQL and MariaDB as an optional server pack for advanced users.
- **Proven ideas from 1982 to today** (instant start, ARexx-style ports, RISC OS app folders, Mac aliases, BeOS attributes, Plan 9 mounts and more): the list is in [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md#proven-ideas-1982-to-today).

**Desk and manner**
- Neo Kit (one toolkit, Easy/Pro switch), Lux (scripting port in every app), Datatypes (1 000+ formats, decoders in a sandbox), Undo everywhere.
- Retro style with the Calm level only, Neo Silver look, First Desk theme, Serbian Latin and Cyrillic and English (UK and US), voice and "Ask Neo" with local models.
- **Smart Drop [1.0]** (unique feature, added 28 November 2026): drag and drop that knows the type of what you drag (Datatypes) and shows on the target, before you let go, what will happen; converts on the fly (TIFF to JPEG for a web form, a URL to a link note in DreamCatcher); a **Shelf** on the screen edge as a parking place between programs; none = move, Ctrl = copy, Alt = link, Shift = ask; program icons on the Bar accept drops. Neo Kit gives it to every program; Linux box programs get the basics through the usual drag-and-drop protocols. About 4 person-months, coding steps 190 to 193 ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)).
- Projects (the Lisa-style task workspaces, renamed so that *task* means a running program), Pads (templates), no Save button, Set aside, Jump key, universal Move/Copy/Properties/Again/Undo keys.
- **The language can be changed while the system runs**, without a restart and without losing open documents: from a menu-bar item and from Settings. Latin and Cyrillic script switch separately from the language; the keyboard layout is separate too. Programs show text only from language catalogs, never hard-coded strings. Programs from the Linux box follow where they can and may ask for a restart. The live switch of every open window is the target for version 1.2, in the plan (the owner, 10 December 2026); 1.0 has the choice at first start, the quick switch next to the clock for newly opened windows and a bilingual Neo DOS (steps 372 to 374 below).
- **Open Translation [1.0]:** right-click a document, a web page or selected text (in Cabinet, Quill, Browser, Readers and Letter) and choose *Translate to…*, then a major world language: English, Spanish, French, German, Portuguese, Italian, Russian, Chinese, Japanese, Korean, Arabic, Hindi, Turkish and more, Serbian where a model exists. The translation opens as a new document beside the original and keeps the layout where the format allows. The engine is **LibreTranslate** (AGPL-3.0, self-hosted) with **Argos Translate** models (MIT), as a local service, first in the Linux box. Language packs are downloaded once and then work offline. Nothing goes to Google Translate or any other cloud service; Lock shows that the service has no network access once the packs are in place. LibreTranslate ships as a separate program because of its licence; licences are re-checked before code is merged.
- **Screen drag [1.0]** (added 28 November 2026), after the Amiga: pull the title bar of a full-screen program down and the desk, or the program behind it, shows underneath; it stays where you drop it. A depth button, Super+M for the next screen, three fingers down on touch. Optional Windows-style slide: windows slide into the Bar when they minimise and back out when they open, with No motion / Calm / Brisk, and no motion when the system asks for reduced motion. Done in the compositor (a full-screen program is one surface that it moves), after "a buffer per window". See [AMIGA.md](AMIGA.md) (A10) and the [demo](html/en/demo/neo-screen-drag.html).
- **Widgets as a screen behind [1.0, Pro mode] (unique feature)** (added 28 November 2026): in the Pro mode, under advanced settings, the widgets (Clock, Meter, Calendar, notes, weather) can be pinned to a screen of their own, a separate compositor surface between the desk and the programs. Pull a program down with the screen-drag gesture and the widgets are there; pull the widget screen down too and the desk shows. The user picks which widgets go on which screen. As far as we know no current system does this: macOS Dashboard (until 2019) had widgets in a separate Space and Windows has a widget board that slides in from the side, but neither has a layer you pull down partly and leave where you dropped it. Same compositor work as screen drag, plus a settings page. Shown in the [demo](html/en/demo/neo-screen-drag.html) ("Widgets as a screen behind").
- Dijana as resident and guide that never interrupts ([MASCOT.md](MASCOT.md)); three more residents of our own (Mangalica piglet, Cat, Chimpanzee), picked in Neo menu › Resident, steps 620 to 623 ([RESIDENTS.md](RESIDENTS.md)).

**Apps (P0 first)**
- Cabinet (file manager, dual pane), Caretaker (tasks and temperature), Map, Shell, Neo BASIC, Quill, Abacus, Letter (mail), Browser, Album, Gramophone, Cinema, Calendar and contacts, Keyring, Arcade (emulators and boxes, with a Classic Mac emulator: [SYSTEM7-REFERENCE.md](SYSTEM7-REFERENCE.md)), Time Traveller, Readers.
- Added in November 2026: HippoPlayer engine, qBittorrent, Hydrogen and a beatmaker, tracker exchange ([MUSIC.md](MUSIC.md)); NeoFilm (video editor, based on Kdenlive), NeoPhoto (image editor, based on GIMP and Inkscape) and Album (image viewer, based on gThumb) ([CREATIVE-APPS.md](CREATIVE-APPS.md)).
- Ready-made free games through Flatpak in the Linux box: SuperTuxKart, 0 A.D., Luanti (Minetest), Frozen Bubble, Battle for Wesnoth; Arcade with MAME, DOSBox, ScummVM, RetroArch and a ZX Spectrum box (Fuse); **School Bell**, Neo's own school adventure and a homage to the Spectrum's *Skool Daze*, with questions from Neo School ([GAMES.md](GAMES.md)).
- Every program shows a simple name and says what it is based on, on its splash screen, in About, in Help and in the documentation ([APP-NAMES.md](APP-NAMES.md)).
- **Neo Boing Platinum OS for children:** the same system with the Kids' room profile as default, a smaller program set and adult functions locked ([KIDS.md](KIDS.md)).

**Ideas, video and people together** (added 28 November 2026)
- **DreamCatcher [1.0]**, "Every idea has its place": a mind map, document organiser and workflow companion in one. Ideas, files from Cabinet Pro, Quill documents, links and tasks are nodes on a board; the same board shows as a map, an outline (opens in Quill) or a task list; Neo + D catches an idea from anywhere; several people can edit one board on the local network. About 8 person-months ([DREAMCATCHER.md](DREAMCATCHER.md)).
- **Channel [1.0]:** YouTube and PeerTube without adverts or an account, the desktop counterpart of NewPipe, based on **FreeTube** first and later on yt-dlp and mpv. A separate program from the Treasury, because YouTube's terms do not allow such players and it can break.
- **Meeting** (Jitsi Meet, video calls without accounts), **Broadcast** (OBS Studio, recording and streaming), **Decks** (Mixxx, DJ mixing), **PeerTube** inside Channel.
- **Quill Together and DreamCatcher Together:** one document or one mind map edited by several people on the local network at once, "Google Docs without Google", with no server on the internet.
- **Everyday apps after programs people love** (Keep, Obsidian, Shortcut, Classroom, Dub, Sonique, AccuWeather, Discogs and IMDb, PDFGear, Icecream Ebook Reader, HandBrake): DreamCatcher notes, graph mode and tasks, **SchoolDesk**, **Weather**, **Collection**, Reader with PDF tools and a bookshelf, **VideoCraft**, Gramophone with genre bins and visualisations; offline-first and without accounts, about 20 person-months ([EVERYDAY-APPS.md](EVERYDAY-APPS.md)).
- **One level, one box, speed as a contract, learning in 1.0** (31 December 2026, steps 1726 to 1738, [SYNTHESIS.md](SYNTHESIS.md)): one *Simple, Normal, Expert* ladder instead of six switches, one box behind the Win key to find and do anything, every action with a name (menus, keys, Neo DOS and Neo BASIC from one list) and key packs *Like Word*, *Like Photoshop*, *Like the Amiga*; a latency budget guarded in CI, input and the front window first, windows that answer at once and *Why is it slow?*; *Show me* and a light skill map in 1.0, *The first 10 minutes* in every core program and a printable key card; *Neo's promises* (six numbers per ISO beside Windows 11 and Linux) and a badge that says how well a file opens.
- **One home for every option, one input field, a budget for space and for rest** (1 January 2027, steps 1784 to 1801, [SHARED-UI-REVIEW.md](SHARED-UI-REVIEW.md)): every option defined once and drawn the same in Prefs, the gear tab, *More options…*, the Quick panel and the Win box, with *what it does* and *why this default*; pick from a list instead of blind cycling; one text field in every window that never drops a character without saying why, with Serbian fields for JMBG, PIB, account 3-13-2 and dates; one interaction grammar (Enter, Esc, verbs on buttons); the system's parts at most 7 % of a 1080p screen, one density, a Quick panel of nine tiles; a budget for the idle desk (*Quiet when you are idle*), start in layers, and in 1.1 one cache and light by day, dark by night.
- **Accessibility** (high contrast, keyboard-only use, screen reader over AT-SPI2, scalable interface) and **what Gen Z gets**: [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md); coding steps 150 to 159. **First priority of the next coding round (31 December 2026): large text and strong contrast in every program, white text on black (*High contrast dark*), a black pointer with a white edge and a magnifier, steps 1500 to 1503**; then screen reader, keyboard and mouse settings, colour-blind palettes, on-screen keyboard and a test with real users (1504 to 1510, Braille 1509 in 1.1), [ROADMAP-1.0.md](ROADMAP-1.0.md). Overview, comparison and promo: [ACCESSIBILITY.md](ACCESSIBILITY.md).
- **Fewer distractions, more work and learning** (31 December 2026, steps 1580 to 1593): a page has an end and nothing starts by itself in Voyager and Cinema, an offline *Read later* list, notifications in batches with no red counters, the *"What are you doing today?"* card, a work and break clock, an *Offline* switch and a *Works without internet* label in the Treasury, the `READY.` screen (switch on straight into Quill, Neo BASIC or Neo DOS, like Galaksija and the C64), *The book that comes with the computer* with exercises, *Small office* templates (invoice, offer, CV, household budget with tax ID), *Fun with taste* labels in the Treasury and Arcade and the *"No bait"* rule with a CI check; in 1.1 *My day on the computer*, a monthly *Neo Magazine*, *Watch and learn* in Cinema and exam mode. Models: the BBC's Reith *inform, educate, entertain* (1927) and 1980s home computers. [ROADMAP-1.0.md](ROADMAP-1.0.md), [EASY-EVERY-DAY.md](EASY-EVERY-DAY.md).
- **Neo in the background** (31 December 2026, steps 1714 to 1725, [BACKGROUND-ASSIST.md](BACKGROUND-ASSIST.md)): one *Background helpers* window with everything Neo does by itself, one set of rules for suggestions (at most 3 a day, each with *Why?* and *Not this again*), *Do with this* on any selection (dates, amounts, bank account and IPS QR payment slips, addresses, links, local translation), a gallery of ready jobs in Serbian, key tips and menu search for professionals, programs ready before you click and chores only while idle; in 1.1 *You do this often*, a Task that carries its own recent items and Focus filters per program. All local, no cloud AI, no screenshots as memory. Motto: *"Works quietly, asks first, says why."*
- What does the most for healthy fun and learning with other people, and the Kids' room limits for all of these: [TOGETHER.md](TOGETHER.md).

**Write, send, talk** (added 28 November 2026; details, inspirations and steps in [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md))
- **Quill in three modes [1.0]:** plain text for quick notes and code, **Markdown WYSIWYG** as the default, **HTML WYSIWYG** with a source view beside the page; one button or Neo + 1/2/3 switches. Export to HTML, PDF and EPUB from the same document. **Send as mail** hands the document to Letter as an HTML mail with inline pictures. Inspired by: Dreamweaver (Macromedia, 1997), MetalWeb (Amiga, late 1990s), RocketCake (Ambiera, 2010s), Typora (2015).
- **Letter [1.0]** (the mail program; earlier working name Pigeon): WYSIWYG HTML writing in the same WebKit engine, templates as Pads, attachment previews inside the letter, local drafts saved while you type, a 30-second send delay, rules and a Lux port, folders as saved searches. **Send to a Neo user** goes through Talk as a live file the receiver edits. Inspired by: YAM (Amiga, 1995), Iris (MorphOS, 2020s), BeOS Mail (1998).
- **Talk [1.0]:** chat on the local network with **no account** (mDNS discovery), GIF, JPG and PNG inline, files by drag and drop straight from computer to computer (LocalSend protocol), encrypted, themes and a retro window; an optional XMPP or Matrix bridge for friends outside the home network. Inspired by: WookieChat (Amiga, 2000s), Bonjour (Mac OS X, 2002), LocalSend (2022).
- **SchoolDesk on the school network [1.0]:** the teacher sees every computer in the class, broadcasts a screen to every monitor, hands out and collects files locally (not over the internet), and DreamCatcher tasks arrive with a quiet note on the pupil's desk; the pupil always sees when the screen is watched. Inspired by: Veyon (2017, earlier iTALC 2004), Google Classroom (2014).
- **Plain text, Markdown or HTML:** plain text for notes and code; Markdown as the better middle for everything else, because it stays plain text, AI writes it naturally and Git compares it line by line; HTML when a document needs layout or goes out as mail or an e-book.
- About 24 person-months, coding steps 194 to 205; an HTML demo and a short video (SR and EN).

**Tasks, temperature and maps** (added 28 November 2026; details in [TASKS.md](TASKS.md) and [MAP.md](MAP.md))
- **A running program is a task [1.0]:** the same word in Caretaker (the system monitor), Neo DOS (`TASKS`, `STATUS`, `BREAK n`), Meter, Lock and Help; *process* only in kernel and Linux box text. Inspired by: AmigaOS Exec (Amiga, 1985), Windows Task Manager (1996).
- **Temperature on the Bar [1.0]:** a quiet thermometer and one number next to the clock (the warmer of processor and graphics card), grey, amber or red against each part's own limit; hover for every sensor, click for Caretaker's *Temperature* page with the last hour and the tasks that caused the heat. Pro mode on, Easy mode off. Read through Linux `hwmon` (`k10temp` for the Zen 2 reference PC, `xe` for the Arc B580, `cpu-thermal` on the Raspberry Pi 5), later ACPI in the Fortress. Inspired by: BeOS Deskbar (1998), RISC OS iconbar (1987).
- **Map [1.0]:** offline OpenStreetMap maps, routes on foot, by bike and by car, search with no account, GPX and KML files; **every address in every program is a place** (the address datatype: click to open in Map, Route from here); Send location in Talk, places in Calendar and DreamCatcher, Insert map in Quill and Letter; **school mode** with assembly points and trip meeting points through SchoolDesk. Inspired by: OpenStreetMap (2004), Organic Maps (2021), OsmAnd (2010), Amiga datatypes (1992), Apple data detectors (2007).
- Coding steps 206 to 209 (tasks and temperature, about 4 person-months) and 210 to 214 (Map, about 10 person-months).

**From MorphOS** (added 28 November 2026; all inspired by MorphOS, 2002 on, with other sources credited in [MORPHOS.md](MORPHOS.md))
- **Mount an ISO by right-click [1.0]:** `.iso`, `.img`, `.dmg`, `.adf`, `.hdf` become a named disk icon, read-only, *Eject* to unmount; also `MOUNT` and `EJECT` in Neo DOS.
- **Arcade Amiga wizard [1.0]:** legal Kickstart ROMs (or the free AROS ROM), Workbench 3.1 or 3.2 from the user's own disks, a model, WHDLoad games, all saved as one Arcade box. Also inspired by Amiga Forever (1997).
- **Gadget menus [1.0]:** right-click the close, zoom or minimise gadget for *Minimise all others*, *Send to back*, *Full screen*, *Move to › Monitor 2*, *Keep on top*, *Roll up*.
- **A disk as a file [1.0]:** every disk and partition as a raw image file in `DEVS:Disks/` for full backup and restore, behind Lock and a confirmation that names the disk.
- **Breadcrumb bar in Cabinet Pro [1.0]:** the path as buttons, drop on one to move, right-click for siblings.
- **Emulation in a window [1.0]:** every Arcade emulator in an ordinary window with pixel-sharp scaling, Neo + Enter for full screen (E-UAE `screen_type=public`).
- **Clips [1.0]** (clipboard history, earlier *Zbirka*): the last 50 copied items on the Bar, Neo + Shift + V, pinning, never passwords.
- Coding steps 215 to 221, about 9 person-months.

**More from MorphOS 3.x and BasicWorks** (added 16 December 2026; the owner asked to learn from PageBasics and CellBasics and to read every MorphOS release note; details, credits and the Serbian angle in [MORPHOS.md](MORPHOS.md), M8 to M16)
- **Spelling in every text field [1.0]:** Serbian in both scripts, ekavian and ijekavian, English UK and US, in every Neo Kit field; Edit › Spelling (F7), Prefs › Language and spelling. Inspired by: MUI spell checking (MorphOS 3.12), Hunspell (2002).
- **Quill page tools [1.0]:** table of contents, bookmarks, cross-references, comments, footnotes, symbol and emoji picker, document colours, an *Official letter* template; the Insert menu. Inspired by: PageBasics (MorphOS, 2026), Wordsworth (Amiga, early 1990s).
- **Sheet [1.0]:** DreamCatcher tables get a sheet view with Excel-compatible formulas (IronCalc, Rust), currency in dinars, CSV and XLSX, *Open in Abacus*; its own *Sheet* entry in the start menu. Inspired by: CellBasics (MorphOS, 2026), MUIbase (Amiga, 1990s).
- **Prefs search and *Settings for this…* [1.0]**, **disk health and *Write to USB stick…* [1.0]** in Caretaker and Cabinet Pro, **file notes [1.0]** (Amiga `FILENOTE`) in Cabinet Pro, and **Generalka**, a fixes-only Renewal release every fourth time (after MorphOS 3.22, 2026).
- In 1.1: Quill and Sheet open and save DOCX, ODT, RTF, XLSX and ODS natively (step 766); contacts and calendars through CardDAV and CalDAV (step 767).
- **OS features from the whole MorphOS history** (M17 to M24): a **lock screen** with a password on Win+Shift+L, Win+L stays the look switch (MorphOS 3.4, Windows XP), **pause a program** (`FREEZE`, MorphOS 2.1), **event scripts** in `S:` (MorphOS 3.4), **every text on screen can be copied** (MorphOS 3.4), **archives as folders** in Cabinet Pro (Ambient, MorphOS 2.0; xadmaster, 1998), **`neo:` links** to Prefs pages and folders (MorphOS 2.7); in 1.1 **one keyboard and mouse for two computers** with Wake-on-LAN (Synergy on MorphOS 3.6) and a **macro recorder** (Scribble, MorphOS 3.8).
- **Neo DOS commands and system solutions from MorphOS:** `HASH` (check the ISO's SHA256 on Neo itself), `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` ([NEO-DOS.md](NEO-DOS.md) D12 to D19), a TLSF allocator in the Fortress (MorphOS 2.0), and in 1.1 one sensors interface (`sensors.library`, MorphOS 3.2).
- Coding steps 759 to 765, 768 to 773, 776 and 777 (1.0, about 18 person-months), 766, 767, 774, 775, 778 and 786 remote desk with a VNC server and an RDP client (1.1, about 16.5 person-months). The owner adopted all of them on 16 December 2026; where each one goes in the coding order is in [MORPHOS.md](MORPHOS.md). Docs only, nothing coded.

**One look, one kit** (added 28 November 2026; details and credits in [LOOK-AND-KIT.md](LOOK-AND-KIT.md))
- **System gadget classes [1.0]:** ListViewer (100 000+ rows), Tabs, ToolBar, ProgressBar, PieChart in Neo Kit, the same in every program. Inspired by: MUI (Stefan Stuntz, Amiga, 1993), MUI 5 sortable and multi-column lists for the ListViewer (MUI 5.0-2016R1, AmigaOS 3 and 4, 2016), Enhancer Software (AmigaOS 4).
- **More from MUI 4 and MUI 5 [1.0]** (the owner, 10 December 2026): edit in the list (F2), tabs you open, close and drag, status lamps, a link gadget, one About window with the program's *Inspired by* list, work in the background without a frozen window, one colour picker with a Pirot kilim palette, button sets in the theme (an *Iskra* set for Yugonostalgia); all in Neo Kit, steps 617 to 619, [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K33 to K40. Inspired by: MUI 4 (MorphOS and AmigaOS 4, 2005 to 2015), MUI 5 (AmigaOS 3 and 4, 2016 to 2021), MorphOS 3.10 button sets (2018).
- **SSH server as a folder [1.0]** (`sftp://`, `SSH:`), **thumbnails as icons [1.0]** through Datatypes, **one notification server [1.0]** (after Ringhio, AmigaOS 4.1, 2008), **Neo icons [1.0]** with one 16-colour core palette and four sizes (after MagicWB, Martin Huttenloher, 1993, and GlowIcons, 1999), **iconify to the desk [1.0]** (AmigaOS 4, MorphOS), **one theme file [1.0]** for every program (after MUI preferences).
- Coding steps 222 to 228, about 11 person-months.

**Installer and drivers** (added 28 November 2026; details in [INSTALLER.md](INSTALLER.md))
- **NBPOS Installer [1.0]:** five screens; a picture of every disk with named partitions; *Beside Windows* with a slider, *Whole disk* after typing its name, or *By hand* with the partition editor; the whole plan in plain sentences before anything is written; an undo record; never the Windows system or EFI partition. Inspired by: Enhancer PartitionWizard (AmigaOS 4), the MorphOS installer, HDToolBox (1990), GParted (2004), Ubuntu Ubiquity and Boot Camp (2006).
- **Hardware check and driver offers [1.0]:** every PCI, USB and ACPI device marked works, needs a driver from Treasury, or not supported yet; signed drivers and firmware offered with their source and licence; device firmware through fwupd and LVFS; common firmware on the live stick. Inspired by: Windows Update drivers (1998), Ubuntu Additional Drivers (2008), fwupd and LVFS (2015).
- Coding steps 229 to 232, about 10 person-months.

**Advanced features** (added 28 November 2026; details and credits in [ADVANCED.md](ADVANCED.md))
- **Start of the system [1.0]:** a **boot menu** by holding Esc or both mouse buttons (safe start, verbose start, the previous system, *last time it worked*), after the Amiga Early Startup Control (Kickstart 2.0, 1990); the **Neo Startup Editor** for `S:Startup-Sequence` and `S:User-Startup`, with the seconds each line costs, after AmigaOS `Startup-Sequence` (1985).
- **Start menu like GRUB [1.0]** (step 757, done 16 December 2026): the Neo loader's menu is a list with a light bar; Up, Down, Home, End and Enter, a 10-second count, a default entry, and the number keys still start an entry at once; Windows and the UEFI firmware settings are entries of it, and the Neo menu on the desk no longer has *Restart into Windows* (in its place *Restart the PC (through the BIOS)*). Inspired by: GRUB 2 (GNU, 2009), rEFInd (2012).
- **Start menu in the Neo look [1.0]** (step 806, done 16 December 2026): the Neo loader's start menu drawn in Neo's colours with Dijana's logo, every entry in English and Serbian, a blue bar with her red scarf dot, the count as a bar; **C** (or **K**) switches to the classic menu and is remembered; `DUALBOOT MENU NEO|CLASSIC|SWITCH`, menu bar › Neo › *Start menu look (Neo / classic)*. Inspired by: rEFInd (2012), Haiku boot menu (2009), Apple Startup Manager (2006), GRUB gfxmenu (2009). See [ADVANCED.md](ADVANCED.md).
- **Windows and screens [1.0]:** **Stack & Tile** (Haiku, 2010s), a **screen of its own** for a program (Amiga custom screens, 1985, kept by MorphOS), **system font rendering** with FreeType and HarfBuzz and Serbian italic forms.
- **Programs working together [1.0]:** **one script drives every program** through the Lux ports, from Neo DOS (`ADDRESS QUILL ...`) or Lua, with a *Watch me* recorder (after ARexx, Amiga, 1987, and AppleScript, 1993); **network printing without drivers** as `PRT:` icons (IPP Everywhere, CUPS).
- **Folders and network [1.0]:** **union folders you can see** in Cabinet Pro and Lock (Plan 9, 1992), the **Neo network disk** over `p9fs` for a NAS or a Raspberry Pi (Plan 9 9P, RISC OS ShareFS).
- **AxRT [1.0]:** AROS programs rebuilt from source run as Neo programs, no emulator (AxRT, AROS runtime for Linux). **Neo Starter Pack [1.0]:** first-start questions and packs from Treasury (after the MorphOS Chrysalis pack and Ubuntu's first-start setup). **Packages by group and a Treasury shelf [1.0, 1.1]** (steps 878 to 884, [NIXOS.md](NIXOS.md)): the installer asks *What to install* by groups (Office, Classroom, Games, Retro…), Treasury adds and removes in one click like a game library, programs keep generations you can start again from Restart, *Try it* runs a program without installing it. Inspired by: NixOS (2003/2006), Steam library (Valve, 2003).
- Coding steps 233 to 244, about 22 person-months.

**Neo DOS commands from AmigaDOS and MorphOS** (added 28 November 2026; details and credits in [NEO-DOS.md](NEO-DOS.md))
- **From AmigaDOS (1985 and 2.0, 1990) [1.0]:** `ASSIGN` with `ADD`, `PREPEND`, `REMOVE`, `DEFER`, `PATH`, plus `SAVE` and `LOAD`; templates with `COMMAND ?`; `#?` and `~(...)` patterns; `CHARSETCONVERT` with the Serbian code pages; `ASK` with `IF WARN`, `ELSE`, `ENDIF`; `CHANGETASKPRI`.
- **From MorphOS [1.0]:** `MOUNT SSH:`, `SMB:`, `P9:`; `MIRROR` that shows its plan first; `AUTOMATE` for open programs; `NTP`; `PING`, `ROUTE`, `TRACE`.
- Coding steps 245 to 250, about 5 person-months.

**More in each program, not more programs** (rule set 28 November 2026; details and credits in [MORE-IN-EACH.md](MORE-IN-EACH.md))
- **The rule:** grow a program before adding one. One Browser with **two web engines** (WebKit, and Servo or Gecko per tab when a page fails; after Odyssey on MorphOS and Edge IE mode, 2021); **in 1.2 the Browser has three engines in this order: WebKit first (the fastest), Gecko second, Chromium third as the last fallback**, first only on sites where it proves to show pages best; the default search engine has no AI answers (Mojeek, with DuckDuckGo NoAI as the quick choice in the same menu and SearXNG as a further choice), never Google by default (the owner, 10 December 2026; promo slogans *End of Web Wars* and *Calm browsing, your rules*, the second added 12 December 2026, see [NEO-ZEN.md](NEO-ZEN.md); the whole Browser on one page: [BROWSER.md](BROWSER.md)); **Arcade** picks ScummVM or **FinalBurn Neo** by itself (after the MorphOS Chrysalis pack and RetroArch, 2010).
- **NeoPhoto pixel art mode** with limited palettes and RAW import (after Deluxe Paint, Amiga, 1985, GrafX2, 1996, and SilkRAW on MorphOS); **Gramophone Production** with synthesizer, step sequencer and tracker (after ProTrekkr and the Amiga trackers from 1987); the separate Tracker and beatmaker fold into it.
- **Caretaker Cleaning tab, "Neo Metlar"** (after WitchCleaner on MorphOS and BleachBit, 2008); **DreamCatcher tables** with links and no SQL (after MUIbase, Amiga, 1990s); **Lock a folder** by right-click, encrypted with fscrypt (after GiCryptoFileX on AROS One and Windows EFS, 2000).
- Coding steps 251 to 257, about 16 person-months.

**Neo BASIC grows; the ICE Look theme** (added 29 November 2026; details and credits in [NEO-BASIC.md](NEO-BASIC.md) and [THEMES.md](THEMES.md))
- **From SuperBASIC (Sinclair QL, 1984) [1.0]:** `DEFine PROCedure` and `FuNction` with `LOCal`, named `REPeat` loops with `EXIT` and `NEXT`, `FOR` over ranges, `SELect ON`, slicing with `TO`, keywords you may shorten shown in capitals, `WHEN ERRor`.
- **From Toolkit II (QJump, 1986 on) [1.0]:** `OPEN_NEW`, `FOPEN` and the file facts, direct access, wildcard `WCOPY`, `WDEL`, `WREN`, `PRINT_USING` and `FDEC$`, `EX`, `JOBS`, `RJOB`, `ED`, `ALTKEY`, `ERR_xx`, `EXTRAS`; matrices after the QL Math Package.
- **From NextBASIC (ZX Spectrum Next, 2017 on) and BASIC 65 (MEGA65, 2020, from Commodore BASIC 7.0, 1985) [1.0]:** `DEFPROC`, `DO`/`LOOP`, `TRAP`, `HELP` after an error, the split editor with 40/64/85 columns, `RENUM` that fixes references, `SPRITE` with `SPRITE EDIT` in NeoPhoto, `PLAY` through Gramophone, dot commands for Neo DOS, a **freeze key** in Neo BASIC and Arcade (after the MEGA65 Freezer and Multiface, 1986).
- **ICE Look [1.0]:** an optional theme after QL ICE (Eidersoft, 1985) and the QJump Pointer Environment: paper, ink, strip and border colours, ICE 4 and ICE 8 palettes, square windows with Move, Resize, Sleep and Esc gadgets, the Neo QL font. **SymbOS Look [1.0]:** grey raised windows, Start button and taskbar, compact icons, after SymbOS (Prodatron, Amstrad CPC, 2006). From SymbOS also: **tiles as tasks of their own** that talk to the desk by messages, and windows described as data.
- Coding steps 258 to 269, about 20 person-months. No new programs. **All of Neo BASIC is in 1.0** (the owner, 18 December 2026), with 815, 865 and 866; in 1.1 and 1.2 the rule *everything from DOS, GUI and BASIC* applies.

**Neo BASIC in the Hollywood style, visual coding, a mind map becomes a program** (added 30 November 2026; details and credits in [NEO-BASIC.md](NEO-BASIC.md), sections 9 to 11, and [DREAMCATCHER.md](DREAMCATCHER.md))
- **From Hollywood (Airsoft Softwair, Amiga, 2002; Lua VM 2006) [1.0]:** pictures, sounds, videos and buttons as objects with a number or a name, layers that redraw themselves, transitions in one word (`SHOW 2 WITH "crossfade"`), events instead of busy loops (`ON CLICK`, `EVERY 20 MS`, `WAIT EVENTS`), tables and functions as values (after Lua, 1993), one file with all pictures inside, `MAKE APP` for NBPOS on x86_64 and ARM and for other systems, a Neo BASIC Player, a sandbox so a program never crashes the system, forms with Neo Kit controls (after RapaGUI), double buffer, SVG and video in layers.
- **Visual coding [1.0]:** the same program as text, blocks (after Scratch, 2007, and Blockly, 2012), a flow (after AmigaVision, Amiga, 1990, and DRAKON, 1986), a stage (after Hollywood Designer, Amiga, 2004, and CanDo, Amiga, 1989), an event sheet (after Klik & Play, 1994) and paths (after AMAL in AMOS, Amiga, 1990), with live values while it runs.
- **From a DreamCatcher map to a program and back [1.0]:** nodes become procedures, *When*/*Ask*/*Show* nodes become events and commands, a workflow becomes a state machine; any program can be shown as a map; in the Kids' room a picture map becomes blocks.
- Coding steps 510 to 518, about 16 person-months, version 1.0 (since 18 December 2026). No new programs.

**Ideas from OS-9** (added 29 November 2026; details in [ADVANCED.md](ADVANCED.md))
- **[1.0]:** every driver and library is a module checked by header, check sum and signature before it loads (after OS-9 module CRC, Microware, 1979), which the Installer's driver check also reads; one shared copy with link counts in a Caretaker *Modules* tab and Neo DOS `MDIR`; named shared data between tiles (after OS-9 data modules); tasks in groups System, Yours and Background, `PROCS`; priority aging so background jobs never starve.
- Coding steps 270 to 273, about 6 person-months.

**Handlers, settings, updates, speed and fun** (added 29 November 2026; details and credits in [NEO-DOS.md](NEO-DOS.md), [ADVANCED.md](ADVANCED.md), [INSTALLER.md](INSTALLER.md), [EASTER-EGGS.md](EASTER-EGGS.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [GAMES.md](GAMES.md))
- **Named I/O handlers in Neo DOS [1.0]:** `>NIL:` throws output away, `PIPE:` joins two tasks, `TCP:host:port` and `UDP:host:port` make a network connection a file, with Lock asking first. Inspired by: AmigaDOS `NIL:` (1985) and `PIPE:` (AmigaOS 1.3, 1988), the AmiTCP `TCP:` handler (Amiga, 1990s), Plan 9 `/net` (Bell Labs, 1992).
- **SPEAK and Read aloud [1.0]:** `SPEAK "text"` and `>SPEAK:` in Neo DOS, *Read aloud* on right-click of any text in Quill, Letter, Reader and the Browser; local voices only (Piper, espeak-ng). Inspired by: AmigaOS `SAY` and the `SPEAK:` handler (Commodore, 1985).
- **Your settings are ENV:, kept and taken back [1.0]:** the system is a signed read-only layer, so what is yours is documents and settings; every program keeps its settings in its own isolated `ENV:` folder, the last 10 versions are kept for one-click rollback, Time Traveller backs up `ENVARC:` first, Syncthing can carry it to your other computers, and an update never touches it. **First piece in the ISO (steps 134 to 136):** `SETENV`, `SETENV SAVE`, `GETENV`, `ENV`, `ENVARC` in Neo DOS, `ENVARC:` loaded at start and protected from deleting. Inspired by: AmigaOS `ENV:` and `ENVARC:` (AmigaOS 2.0, 1990), NixOS generations (2006).
- **Renewal, the Grunch way [1.0]:** *What is new* in plain words and one *Update* button; upstream releases and Neo patches built and signed together; differential downloads of only the changed blocks. Inspired by: Grunch (MorphOS, around 2012), OSTree static deltas (2012).
- **AutoTune [1.0]:** the right build for this processor at install (x86-64-v2/v3/v4, ARMv8.2), runtime CPU feature detection (AVX2, AVX-512), an optional PGO rebuild after about 24 hours of use, kept beside the original, and GPU compute for thumbnails and media. Inspired by: Apple Rosetta 2 ahead-of-time translation (2020), Android ART profile-guided compilation (2016).
- **Screen savers from the Hidden Treasure [1.0]:** Boing, Plan 9 flying saucers, the Knight, the Ulla tripod and a Haiku poet as screen savers and idle pictures; right-click the desk › *Screen saver*, or `BLANKER BOING` in Neo DOS. Inspired by: the Amiga Blanker commodity (AmigaOS 2.0, 1990), After Dark (Berkeley Systems, 1989).
- **News widget with feeds you choose [1.0]:** feeds in categories you make (*School*, *Town*, *Science*), an **offline queue** (articles are fetched while online and read later, also on the train), and a **keyword filter** that hides or highlights stories by words you set; still no push, no recommendations, no propaganda; step 284 (first part coded: `NEWS` reads a saved feed), grown by steps 1511 to 1518: OPML in and out, the same story from several sources grouped on your computer (1.1), links without tracking, the Neo-look window and tile, *Read aloud*, a summary on request (1.2); about 1 + 7.3 person-months; demo in [demo/neo-news-demo.html](demo/neo-news-demo.html). Inspired by: AmRSS (AmigaOS, 2008; detail to be checked), and RSS readers such as NetNewsWire (2002).
- **ICE Look rules in the dark and high-contrast themes [1.0]:** borders of at least 3 pixels, white text on deep black, one red or orange focus accent, square corners; ICE Look and SymbOS Look stay separate themes. Inspired by: QL ICE (Eidersoft, 1985) and the QJump Pointer Environment (1986).
- **Potjera (Pursuit) [1.3]:** an original combat racer, chase and stop getaway cars. Inspired by: Chase H.Q. (Taito, 1988, and its 1992 sequels), Road Blasters (Atari Games, 1987).
- **Why it works on any PC:** Amithlon (Haage & Partner, 2002) and Umilator (early 2000s) already ran an Amiga system above a small Linux that did only the hardware; NBPOS is a native OS above a Linux HAL, not a desktop inside Linux ([ADVANCED.md](ADVANCED.md)).
- Coding steps 274 to 285, about 18 person-months (Potjera counted apart, about 14). No new programs.

**Six more looks** (added 29 November 2026; details and credits in [THEMES.md](THEMES.md) and [LOOK-AND-KIT.md](LOOK-AND-KIT.md))
- **Ambient Look [1.0]:** grey metal surfaces, rounded windows with gradients, the Bar as a bottom panel. Inspired by: Ambient (MorphOS Team, MorphOS, early 2000s; year to be checked).
- **Workbench Look [1.0], with an AROS variant:** grey and blue, flat bevelled edges, the Neo Topaz font, pattern backdrops, optional right-button menus. Inspired by: AmigaOS Workbench 3.1 (Commodore, 1994), AROS (open source, from 1995).
- **AmigaOS 4 Look [1.0] (Reaction):** 24-bit icons, translucent windows, Reaction-style gadgets, a dock. Inspired by: AmigaOS 4.1 (Hyperion, 2008), ReAction and AmiDock (AmigaOS 3.5, 1999).
- **Gold Cabinet [1.0]:** black and gold arcade look, pixel-perfect icons, bigger elements and focus navigation by gamepad in every Neo program. Inspired by: Neo Geo MVS and AES (SNK, 1990).
- **GEOS Look [1.0] ("retro light"):** small windows, black and white or four colours, fill patterns, pages of files, the lightest look for a Raspberry Pi 5 or an old PC. Inspired by: GEOS (Berkeley Softworks, Commodore 64, 1986).
- **From GEOS, for Commodore owners (adopted 23 December 2026, steps 1066 to 1079):** scrap albums in Clips, desk accessories in every program, mail merge, a bitmap font editor, user levels (1.1); a Commodore 64 box in Arcade with a GEOS wizard, a bridge from Cabinet to a C64 Ultimate, Ultimate 64 or MEGA65, geoWrite and geoPaint files opened and converted (1.2); page mode in Quill, own forms in Collection, any device as the pointer, FreeGEOS in Arcade (1.3); and a promotion among Commodore owners. The real GEOS never ships: you bring your own disks. See [GEOS-PROPOSAL.md](GEOS-PROPOSAL.md). Inspired by: GEOS 64 and its office programs (Berkeley Softworks, Commodore 64, 1986 to 1988), GeoWorks Ensemble (GeoWorks, PC, 1990), FreeGEOS (2016 onward), GDOS64 (Markus Kanet, 2026), GeoUltra (Xander Mol, 2026), C64 Ultimate (Commodore, 2025).
- **Spectrum Look [1.0]:** black screen, the 15 Spectrum colours, 8 x 8 attribute cells, the border as a frame, BRIGHT for emphasis, the 128 menu with rainbow stripes, a Next mode with 256 colours and 80 columns; attribute clash as a hidden `CLASH` easter egg. Inspired by: ZX Spectrum 128 (Sinclair Research, 1985 in Spain, 1986 in the UK), ZX Spectrum Next (SpecNext, Kickstarter 2017, shipped 2020).
- Coding steps 304 to 309, about 5 person-months. No new programs: each look is one theme file.

**Nine more looks: Windows, Linux and Atari TOS** (added 29 November 2026; details and credits in [THEMES.md](THEMES.md) and [LOOK-AND-KIT.md](LOOK-AND-KIT.md))
- **Grey Office [1.0]:** grey 3D bevels, blue title bars, compact windows, a classic one-column menu, no gloss, for people coming from NT and 2000. Inspired by: Windows NT 4.0 (Microsoft, 1996), Windows 2000 (Microsoft, 2000).
- **Glass [1.0]:** optional frosted glass title bars, rounded corners, depth, live window previews on the Bar; visual elements only, not the whole Aero stack. Inspired by: Windows Vista Aero (Microsoft, 2007), Windows 7 (Microsoft, 2009).
- **Retro Window [1.0, lower priority]:** 16 VGA colours, flat grey, program groups, a 95/ME variant. Inspired by: Windows 3.1 (Microsoft, 1992), Windows 95 (Microsoft, 1995), Windows ME (Microsoft, 2000).
- **Clear Grey [1.0]:** compact grey with a green-grey selection, two panels, three menus, Linux programs fit in best. Inspired by: GNOME 2 (2002), Clearlooks (2005), MATE Desktop (from 2011).
- **Soft Dock [1.0]:** modern and gentle, rounded corners, a dock at the bottom, a layout chooser for the Bar. Inspired by: Zorin OS (Zorin Group, from 2009), Ubuntu with Ubuntu Dock (Canonical, 2017).
- **Frost [1.0]:** animated and glassy, blurred panels, a full-screen launcher, two dock modes. Inspired by: Deepin Desktop Environment (Deepin, 2015 look; to be checked).
- **GEM Look [1.0]:** grey or green desk, black and white GEM windows, square edges, menus that drop when touched. Inspired by: Atari TOS 1.x and 2.x with GEM (Atari Corp. and Digital Research, 1985 to 1993).
- **MiNT Look [1.0]:** a more modern TOS with 3D objects, colour icons and iconify. Inspired by: FreeMiNT with N.AES and XaAES (1998 on; to be checked), AES 4.1 (Atari Falcon, 1992 to 1993).
- **Press Desk [1.0]:** a clean white page on a grey pasteboard, rulers, precise tool panels for DTP work. Inspired by: Calamus (Ditek and DMC, Atari ST, 1987).
- The Windows looks have Neo's own names, because Windows, Luna and Aero are Microsoft's names. Coding steps 316 to 324, about 6 person-months. No new programs: each look is one theme file.
- **Coming over from Windows (adopted 24 December 2026, steps 1353 to 1358, [ROADMAP-1.0.md](ROADMAP-1.0.md)):** one Neo Guide brings files, bookmarks and program tips from the Windows partition and fixes old Windows-1250 and 1251 texts [1.0]; Serbian Latin and Cyrillic keyboards from the first screen, switched as in Windows [1.0]; two layouts, *Classic Neo* (default) and a *Windows layout*, for any look [1.0]; the **Bright Pane** look for people from Windows 10 and 11 [1.0, lower priority]; Neo built from a recipe, your own ISO from your own Recipe, and a safe *Apply* with System state and a restore point [1.1]. Own design only, no Microsoft or AnduinOS images. Inspired by: AnduinOS 2.0 (Anduin Xue, Aiursoft, Ubuntu 26.04 based, 2026), Windows Easy Transfer (Microsoft, 2007), NixOS (2006).

**Three console looks, Arcade Hall skins and consoles in the whole system** (added 29 November 2026; details and credits in [THEMES.md](THEMES.md), [GAMES.md](GAMES.md) and [LOOK-AND-KIT.md](LOOK-AND-KIT.md))
- **Lilac Pad [1.0]:** soft lilac and light grey, round buttons in the four pad colours (always with text), L and R switch tabs, an optional tilted floor backdrop. Inspired by: Super Famicom and Super Nintendo (Nintendo, 1990 and 1991), Mode 7 (1990).
- **Turbo Black [1.0]:** black with sharp corners, one theme with an 8-bit mode (red accent, grid) and a 16-bit mode (blue accent, chrome title bars), three and six button pads. Inspired by: Sega Master System (Sega, 1985/1986), Mega Drive / Genesis (Sega, 1988/1989).
- **Night Cat [1.0]:** black and red-orange with a purple variant, heavy bevels, a keypad overlay that shows the shortcuts of the program in front. Inspired by: Atari Jaguar and its keypad overlays (Atari Corp., 1993), Virtual Light Machine (Jeff Minter, 1995).
- **Arcade Hall skins [1.0]:** the Hall's look is chosen apart from the system's theme: Platinum, Gold Cabinet (Neo Geo), Silver Remote (CDTV), Blue Disc (CD32), Lilac Pad, Turbo Black, Night Cat; optionally it follows the shelf you open. Inspired by: EmulationStation system themes (2012), Neo Geo MVS (SNK, 1990), Amiga CDTV (1991) and CD32 (1993).
- **Consoles in the whole system [1.0]:** console games known by their content, *Play in Arcade* from Cabinet, the right free engine per console, the user's own BIOS checked, pads in the console's own layout. Inspired by: datatypes (AmigaOS 3.0, 1992), the libretro database (2010 on).
- **Respecting console brands:** only palette, layout and feel; Neo names; no logos, fonts, sounds or protected names; no PlayStation look. Coding steps 376 to 381, about 6 person-months. No new programs.

**Retrofuture: Brass Works and Anarcho, sharing and the Library** (added 30 November 2026; details and credits in [RETROFUTURE.md](RETROFUTURE.md))
- **Brass Works [1.0]:** steampunk look in brass, copper, walnut and green glass; valve and cog gadgets, a pressure-gauge progress bar, gear pointer, gauge Meter, pocket-watch Clock, a brass Time Traveller, steam and spring effects (off with *Reduced motion*). Inspired by: steampunk (K. W. Jeter, 1987), Jules Verne illustrations (1860s), Babbage's Difference Engine (1822).
- **Anarcho [1.0]:** red and black cyberpunk look with stencil titles, a signal-line progress bar, short glitch and scanline effects (with *Reduced flashing*) and zine backdrops. Inspired by: the red and black flag of anarcho-syndicalism (1930s), punk zines (1970s), cyberpunk (*Neuromancer*, 1984).
- **Pass it on [1.0]:** a mode of Cabinet and Talk: cards on the local network, three-word codes for a direct encrypted transfer, Syncthing folders, peer-to-peer among friends, metadata removed first. Inspired by: LocalSend (2022), Magic Wormhole (2016), Syncthing (2013), AirDrop (2011).
- **The Library [1.0]:** a shelf in Reader with OPDS catalogues of open libraries in English and Serbian (The Anarchist Library, Project Gutenberg, Standard Ebooks, Wikisource, Internet Archive, Projekat Rastko); links only, offline only where the licence allows. Inspired by: OPDS (2010), Calibre (2006).
- **Strongroom, Beehive, Station, Zine mode [1.0]:** an encrypted folder with *Lock and blank* (VeraCrypt, 2013; Cryptomator, 2016); exchange over Bluetooth and Wi-Fi Direct with no internet (Briar, 2018; FireChat, 2014); a local community stream with a board (PirateBox, 2011; Icecast, 1999); an eight-page fold zine in Quill.
- **Skins and one visualisation per theme [1.0]:** a theme file can skin Gramophone, Clock, Calculator, Meter, Neo DOS and Cabinet's toolbar, and bring one visualisation (Steam Organ, Pirate Signal, Platinum Ball…). Inspired by: Winamp skins (1997), Sonique (1998), MilkDrop (2001).
- **Theme kit for every theme [1.0]** (added 2 December 2026): every theme can carry program skins, one Gramophone visualisation, progress bar, pointers, sounds, effects, backdrops, a screen saver, Dijana's costume and a boot line; mix and match in the picker; a table for all 27 themes. Slogans shown while the system starts, at no boot cost. Classic anarchist eggs (`BAKUNIN`, `MAKHNO`, `KROPOTKIN`, `PROUDHON`, `MALATESTA`, `GOLDMAN`, `ANARCHY`). Steps 1051 to 1053, [THEME-KIT.md](THEME-KIT.md).
- **Limits:** no Anarchist Cookbook or weapon instructions, no Tor or dark web feature, nothing that helps break the law; both looks optional, never default. Coding steps 382 to 389, about 12 person-months.

**Osternostalgie, the East European space-age look** (added 30 November 2026, low priority; details, tone and credits in [OSTERNOSTALGIE.md](OSTERNOSTALGIE.md))
- **Osternostalgie [1.0]:** poster red, cream and cosmic navy, windows as beige plastic cases with lamp gadgets, crayon space-poster backdrops (*To the stars!*), Neo DOS in KC mode, the *five-year plan* progress bar, Sputnik on the Clock, Planetarium and Laser show screensavers, Gramophone as a cassette deck. Inspired by: VEB Kombinat Robotron (GDR, 1969 to 1990), U880 (Z80 clone, GDR, about 1980), KC 85 and CAOS (GDR, 1984 to 1988), Sputnik 1 (USSR, 1957), Carl Zeiss Jena planetarium projectors (from 1923).
- **Comrade Robi and Peak 1989 [1.0]:** a tin robot who answers *"Yes, comrade!"*, Dijana the cosmonaut, the eggs `ROBI`, `PLAN`, `MEGABIT`, `SPUTNIK`. Inspired by: East European children's space drawings (1957 to the 1980s), the U61000 megabit chip (GDR, 1988).
- **Tone:** retro look, not a political message; no emblems, flags, party slogans or leaders. Coding steps 412 to 418, about 3 person-months. No new programs.

**Yugonostalgia, Yugoslav computers and everyday life** (added 3 December 2026, low priority; details, tone and credits in [YUGONOSTALGIA.md](YUGONOSTALGIA.md))
- **Yugonostalgia [1.0]:** orange, mustard, olive and walnut veneer, windows like 1980s radio and TV sets, Neo DOS in Galaksija mode, a *push to start* busy pointer, the self-management progress bar, the relay baton when copying, a TV test card and *End of programme*, a record-label Gramophone skin. Inspired by: Galaksija (Voja Antonić, 1983), Lola 8 and TIM-011 (Mihajlo Pupin Institute, 1980s), Pecom (Ei Niš, 1985), Orao (1984), Iskra Delta Partner (1983), JRT test cards.
- **The non-aligned window [1.0]:** a real centre snap (Win+C) with the line *Non-aligned, and proud of it.* Inspired by: the Non-Aligned Movement (Belgrade, 1961).
- **All our languages up front [1.0]:** Serbian (Latin and Cyrillic), Croatian, Bosnian, Montenegrin, Slovenian, Macedonian, with Albanian and Hungarian, and a keyboard for each (with steps 372 to 374).
- **Tone:** warm memory, not a political message; no flags, red star, portraits or 1990s wars. Coding steps 580 to 586, about 3 person-months. No new programs.

**Sound and motion for every theme** (added 3 December 2026, the very end of the roadmap; details in [THEME-SOUND-MOTION.md](THEME-SOUND-MOTION.md))
- **Theme animations [1.0]:** the pushed car, the workers' council vote and Galaksija palettes (Yugonostalgia), the piglet that turns golden on the spit and the Kolo (Cyrillic look), the Gramophone at 33 and 45 (Roots), cogs and steam (Brass Works), scanlines and zine pages (Retrofuture), the bouncing Platinum Ball (Neo Silver), QL palettes and the Microdrive (ICE Look), one set for every other theme. Calm by default, off with *Reduced motion*; Neo menu › Look › *Sound and motion*. Inspired by: Galaksija (1983), Boing Ball (Amiga, 1984), Sinclair QL (1984).
- **Theme sounds [1.0]:** one sound set per theme, our own recordings. The audio driver's first slice is in (step 146, HD Audio, `SOUND TEST`); the sets themselves are not planned for now. Steps 600 to 611, about 7.6 person-months.

**Video, the trade of our day** (added 29 November 2026; details in [CREATIVE-APPS.md](CREATIVE-APPS.md))
- **NeoFilm is the default video program [1.0]**, with the pro path inside it, not in a new program. One video, three jobs: **FFV1** (lossless master for editing and archive), **ProRes or DNxHR proxies** (smooth cutting), **AV1** (delivery to the web and YouTube).
- **Proxy editing [1.0]:** proxies are made in the background for 4K or on slow machines, you cut on them, the export reads the originals at full resolution; a *Proxy / Original* switch above the preview.
- **Codecs out of the box [1.0]:** H.264, H.265/HEVC, AV1, VP9, FFV1 and DNxHR read and write, ProRes read (and written as a proxy), through FFmpeg and MLT; licence check for H.264 and H.265 before the first release.
- **Hardware encoding and decoding [1.0]:** Intel Arc B580 with AV1 encode (VA-API and oneVPL, `xe` driver), AMD through VA-API, NVIDIA NVENC (with the NVIDIA driver), the processor as fallback (SVT-AV1, x264, x265); the engine in use is shown in one line.
- **Convert to… [1.0]:** right-click a video in Cabinet, Album, Letter or Channel, choose *Web*, *Phone*, *Archive*, *YouTube* or *For editing*; runs in the background (the VideoCraft engine, HandBrake and FFmpeg) on the graphics card when it can; Smart Drop offers *Small for mail*; `CONVERT` in Neo DOS.
- Inspired by: Cinelerra (Heroine Virtual, Linux, 2002) and Cinelerra-GG (Linux, 2010s), the proxy workflow of DaVinci Resolve (Blackmagic Design, 2010s), MovieShop / VLab Motion (Macro System, Amiga, 1995: non-linear editing, A/B roll transitions, Motion-JPEG, random access to the recorded material), HandBrake presets (2003).
- Coding steps 286 to 291, about 9 person-months. No new programs.

**I/O for modern hardware** (added 29 November 2026; details in [ADVANCED.md](ADVANCED.md), X19)
- **No needless copy, wait or lock [1.0]:** NVMe with a queue per core and DMA straight into the program's memory through the IOMMU; requests handed in on shared rings in the io_uring way, many at once; lock-free rings between services.
- **Memory near the work [1.0]:** huge pages for the file cache, memory given near the core that uses it (NUMA), the framebuffer write-combining (already done, step 125).
- **Disk to graphics card [1.0]:** with the native Xe driver, NVMe straight into the Arc B580's memory through Resizable BAR; one shared thumbnail cache for Cabinet, Album and the Desk.
- **Disk [1.0]:** NVMe namespaces as separate volumes, zstd in the file system layer, readahead by kind of file.
- Inspired by: Plan 9 (Bell Labs, 1992), BeOS (Be Inc., 1995), io_uring (Linux, 2019).
- Coding steps 298 to 303, about 14 person-months.

**Disc mode, the Neo CD player** (added 29 November 2026; details in [MUSIC.md](MUSIC.md), M7)
- **A mode of Gramophone, not a new program [1.0]:** put a CD in and Gramophone opens on a **spinning disc** with the cover printed on it; cover art and track names found by themselves (MusicBrainz Disc ID, Cover Art Archive, GnuDB, CD-Text first), then kept offline.
- **Concert mode [1.0]:** full screen for the TV and the sofa, projectM or a light show behind the cover, keyboard, remote or game controller (as on the CD32 pad); an optional **lyrics overlay** (local `.lrc` or LRCLIB), off by default; skins *Platinum*, *CDTV*, *CD32*, *3DO*.
- **Plays what those consoles never could [1.0]:** FLAC, MP3, Ogg, Opus, AAC, WAV, ALAC and modules, disc images, CD+G, **gapless** and ReplayGain, **internet radio** (radio-browser.info) and **podcasts** in the offline queue of the News widget.
- **Your music from everywhere (adopted 31 December 2026, steps 1530 to 1551, [MUSIC.md](MUSIC.md) M13):** full stereo instead of 24 kHz mono, FLAC/Ogg/Opus, tags with old Serbian encodings fixed, a real library, playlists that work from a stick, the whole queue kept after a restart, *stick for the car*, equaliser and audiobook tools [1.0]; your own music server (OpenSubsonic, Jellyfin), NAS and UPnP, podcasts synced with the phone, free legal music, playlists and history from streaming services through their own data export, the official streaming programs with Neo's mini player and keys [1.1]; the phone plays through Neo by AirPlay or Bluetooth [1.2]. No Spotify or other DRM service inside Neo's player: API limits and DRM rule it out.
- **Physical CD [1.0]:** auto-mount with the album's name on the icon, `CD0:` in Neo DOS, **Eject** on screen, by key, by dragging to the Bin or `EJECT`; **Rip to library** with paranoia reading and an AccurateRip check.
- Inspired by: 3DO CD Player (The 3DO Company, 1993; detail to be checked), Amiga CDTV Player (Commodore, 1991), Amiga CD32 audio CD player (Commodore, 1993), Virtual Light Machine (Atari Jaguar CD, Jeff Minter, 1995), Exact Audio Copy (1998) and AccurateRip (2002).
- Coding steps 310 to 315, about 6 person-months. No new programs.

**Widget mode, the music widget, media keys and Sonic Weapon** (added 29 November 2026; details in [WIDGETS.md](WIDGETS.md) and [MUSIC.md](MUSIC.md), M8)
- **Every program has a widget form [1.0]:** not only iconify; minimise a native or supported program and it becomes a small live, clickable widget on the desk (small and large face, declared in the program's manifest and its icon's tool types); a program and its tile are one thing. Inspired by: BeOS Replicants (Be Inc., 1998), Android widgets (Google, 2009), Amiga Workbench tool types (Commodore, 1985).
- **The music player as a widget [1.0]:** Gramophone minimised is a small player like a phone's home-screen music widget: cover, title, play/pause, next and previous, seek, shuffle and repeat; looks for every theme and skins *Pocket*, *Deck*, *Classic*; one widget for every MPRIS player in the Linux box too. Inspired by: Winamp (Nullsoft, 1997), AmigaAMP (Amiga, 1997; to be checked), the Marshall London phone's music player (Marshall, 2016; to be checked).
- **Multimedia keys [1.0]:** the USB HID Consumer Page (Volume Up/Down, Mute, Play/Pause, Next, Previous, Shuffle, Repeat, Eject) and Bluetooth AVRCP, sent to the player that played last; a software version as a mini widget next to the clock or in the Neo menu; `PLAY`, `NEXT`, `VOLUME` in Neo DOS; basic **offline voice commands** (Play, Pause, Next, Volume up/down) by push-to-talk. Motto: *Music everywhere, always.* Inspired by: the Apple Pro Keyboard (Apple, 2000), the Amiga keyboard (Commodore, 1985).
- **Sonic Weapon, the sound system [1.0]:** from a Sound Blaster 16 to ASIO-class pro cards: HDA, AC'97, USB Audio → ALSA → PipeWire; finds the card and its best mode by itself (bit depth, rate, channels, the output plugged in), *Everyday* and *Studio* profiles chosen for you, one Settings › Sound page, `AUDIO` and `AUDIO:` in Neo DOS. Motto: *"Low end sound chip required, best sound given always."* Inspired by: Amiga AHI (Martin Blom, 1996), ALSA (Linux, 1998), PipeWire (Linux, 2017).
- Coding steps 325 to 332, about 16 person-months. No new programs.

**Plan 9 ideas** (added 28 November 2026, homage to Plan 9 from Bell Labs and to Ed Wood's film *Plan 9 from Outer Space*)
- **"Everything is a file"** is the base of the Neo mount system: every resource a program uses has a name in its own namespace.
- **`p9fs`:** the internal network file transport speaks 9P2000 (9P2000.L for the Linux box): shared folders between NBPOS computers, the Linux box and virtual machines, and the Co-op work like Plan 9's `cpu` command.
- **Neo Plumber:** a service that gets a file name, URL, address or phone number and its context and decides which program opens it and how; Datatypes says what a file is, the Plumber says who opens it.
- **Union mounts** (several folders seen as one, for app bundles and themes) and a **per-process namespace** (every program sees only what it needs), the security base for Lock and the Kids' room.
- A small homage: a Plan 9 screen saver with flying saucers on strings, `PLAN9` in Neo DOS, credits in About. About 6 person-months ([PLAN9.md](PLAN9.md)).

**Monitors and video walls** (added 28 November 2026)
- **Several monitors [1.0]:** one continuous desk across all monitors (windows carry on across the edge at the right size, even with mixed resolutions); every window remembers its monitor by the monitor's identity and goes back to it when the monitor is plugged in again; right-click the title bar for **Move to › Monitor 2**, or Neo + Shift + arrow; "always open here" rules per program; one Bar or a Bar on every monitor.
- **Monitor profiles [1.0]:** "Work", "Cinema", "Presenting", "Gaming" save the monitors, resolutions, the Bar and which program goes on which monitor; one click to switch, offered (not forced) when the monitors are plugged in.
- **Video wall [1.0]:** many monitors or projectors as one picture, drawn by the compositor as one large frame split across the screens, with bezel correction; later across several NBPOS computers (Co-op). **Show on › Projector** sends a live copy of one window only. Programs can ask for a monitor through Neo Kit, the user's rules win. Details and estimates (about 18 person-months on top of the graphics drivers): [MULTI-MONITOR.md](MULTI-MONITOR.md).

**Arcade Hall, the game launcher** (added 29 November 2026; details in [GAMES.md](GAMES.md))
- **The Hall [1.0]:** a view inside Arcade with big cover tiles like cartridges in a slot, a short silent clip when you stop on a game, shelves by genre, platform, players and decade, quick search as you type, a couch mode for the TV, gamepad first; game data from MAME's list and the libretro database, offline; attract mode as a screen saver. Inspired by: Neo Geo MVS and AES (SNK, 1990), 3DO (The 3DO Company, 1993), Amiga CD32 (Commodore, 1993), EmulationStation (2012), Attract-Mode (2013).
- **Emulators kept fresh [1.0]:** upstream MAME and the other emulators are built with the Neo patches, tested, signed and offered through Renewal; ROM sets checked after an update, the previous version kept for rollback. Inspired by: Grunch (MorphOS, around 2012).
- Coding steps 292 to 297, about 8 person-months. No new programs.

**Atari: power for the people** (added 29 November 2026; details in [ATARI.md](ATARI.md))
- **The looks are already planned:** GEM Look, MiNT Look and Press Desk (above, steps 322 to 324).
- **GEM conveniences [1.0]:** a live iconified window, *Run with parameters* for every command line program (the TTP way), a function key per program, a file mask per Cabinet Pro window. Inspired by: `.TTP` programs (TOS, 1985), *Install application* (TOS desktop), MultiTOS iconify (1993).
- **Open drag and drop and program talk [1.0]:** a public protocol in which receiver and sender agree on the best data type, plus desk messages such as *open this* and *this file changed*. Inspired by: GEM drag and drop protocol (Atari, 1993), AV protocol (Gemini desktop, early 1990s; to be checked).
- **Arcade Atari box [1.0]:** Hatari with the free EmuTOS by default (no copyrighted ROM needed), ST/STE/TT/Falcon, FreeMiNT + XaAES on ARAnyM, Atari consoles through RetroArch and MAME. Inspired by: Hatari (2001 to today), EmuTOS (2001 to today).
- **Page mode in Quill and the Print room [1.0]:** frames, linked text, master pages, masks, a separations preview, PDF/X-4 and rasterising for cheap printers. Quill grows, no new program. Inspired by: Calamus (DMC, Atari ST, 1987; invers Software, 1997 to 2017).
- **MIDI from the first minute [1.0]:** plug in a USB MIDI keyboard and it plays, with a General MIDI fallback synth and MIDI clock between programs. Inspired by: the built-in MIDI ports of the Atari ST (1985), Cubase (Steinberg, ST, 1989), Notator (C-Lab, ST, 1988).
- Coding steps 345 to 350, about 17 person-months. No new programs.

**Other Amiga roads: p.OS, Amithlon, Amiga Anywhere** (added 29 November 2026; details in [MORPHOS.md](MORPHOS.md))
- **Tidy-up after a program [1.0]:** when a program ends or crashes, NBPOS also takes back its Bar icons, tiles, ports, assigns and timers, and Caretaker says what was cleaned. Inspired by: p.OS resource tracking (proDAD, Amiga, 1996; to be checked).
- **A classic session from the boot menu [1.0]:** pick a saved Arcade box (an Amiga 1200, an Atari Falcon) in the boot menu and NBPOS starts straight into it in full screen, like a machine of its own. Inspired by: Amithlon (Harald Frank and Bernie Meyer, x86 PC, 2001).
- **Neo Anywhere programs [1.0]:** small programs as WebAssembly, one file for x86_64 and ARM, translated once into native code on install, each in its own sandbox. Inspired by: Tao Group VP and intent (1998), Amiga Anywhere (Amiga Inc., 2001; to be checked).
- Coding steps 351 to 354, about 12 person-months.
**Neo games use the whole system** (added 23 December 2026, version 1.3; details in [GAMES-OS.md](GAMES-OS.md))
- **A game is a citizen of the system [1.0]:** the hooks are built once in `neo-game.library`, so every Neo game gets them: a game profile of the system (refresh, CPU profile, game sound, *Do not disturb*), its own screen pulled down the Amiga way, freeze, save anywhere and rewind with saves kept by DeLorean, a Lux port per game for scripts and mods, game content as datatypes with Smart Drop, Dijana's hints and the Brain that never plays for you, widgets (daily puzzle, *Your turn*), your own music through Gramophone, map on the second monitor, LAN and remote play without accounts, per-game permission cards and kids' time limits, the system look and language inside the game, *How is this made?*, offline medals, a *Neo native* badge.
- **Fair games rule:** no ads, no loot boxes, no paid extras, no tracking in any game on the Neo shelf.
- Inspired by: Amiga screens (AmigaOS 1.0, 1985), ARexx (Amiga, 1987), AmigaOS datatypes (AmigaOS 3.0, 1992), Feral GameMode (Linux, 2018), Action Replay (Datel, Amiga, 1989, to be checked), Nintendo DS (2004), Steam Remote Play Together (Valve, 2019), QBasic Gorillas (MS-DOS 5, 1991).
- Coding steps 1143 to 1158, about 16 person-months (1.3, theme 4).

**Strategy shelf and games that need your own files** (added 30 November 2026; details in [GAMES.md](GAMES.md))
- **Free strategy games [1.0]:** Freeciv, OpenTTD (with its free OpenGFX/OpenSFX/OpenMSX sets), UFO: Alien Invasion (the fully free X-COM-style game), FreeOrion, Widelands, Warzone 2100 and Hedgewars join 0 A.D. and Wesnoth as ready-made games through Flatpak.
- **OpenXcom as "Defenders" [1.0]:** the GPL-3.0 engine ships; the original X-COM data is not free, so the user brings it from their own copy (Steam, GOG or CD). Neo never ships protected game files.
- **"This game needs your own files" [1.0]:** one page in Arcade for OpenXcom, OpenApoc, Pyskool, ROMs and BIOS files: find them on this computer, choose a folder or a CD/ISO, check names and checksums, copy into `DOCS:Games/`, re-check after a Renewal update. Inspired by: the OpenXcom data folder (2010 on), the MAME ROM audit (1997 on), the OpenRA content installer (2010 on).
- *Step 565, a label soundtrack pack, dropped on 30 December 2026 (owner): game music is ours or the owner's own.*
- Coding steps 560 to 565, about 5 person-months. **Version 1.1:** native Neo ports of these games through SDL on Neo Kit, steps 566 to 571, about 24 person-months.

**Graphics, older PCs and file systems** (added 29 November 2026; details in [GRAPHICS.md](GRAPHICS.md), [FILESYSTEM.md](FILESYSTEM.md), [INSTALLER.md](INSTALLER.md))
- **Neo RTG [1.0]:** one graphics layer over every card: a capability record per card and monitor (Vulkan features, EDID, GOP modes), one API (Vulkan 1.4, OpenGL through Zink, Direct3D through DXVK in the Linux box), a light native display driver starting with the Intel Xe display of the Arc B580. Fallback resolutions 800 x 600, 1024 x 768 and 1920 x 1080; native resolution at the highest shared refresh (Productivity); the Efficient, Pro and HDR profiles grey out what the card or monitor cannot do, with the reason; colour depth 8/16/24/30 bits like Amiga bitplanes. *Scales to GPU abilities, gives always best brighter sharpest display.* Inspired by: CyberGraphX (AmigaOS, 1995), Picasso96 (AmigaOS, 1996), the ECS Productivity mode (Amiga, 1990) and the AGA chipset with DblPAL (Amiga, 1992), BeOS graphics add-ons (BeOS, 1995 on).
- **Neo for Retro PC [1.0]:** processor profiles for early x86_64 (Athlon 64, Opteron, Pentium 4 with EM64T), Core 2 and older ARM boards (Raspberry Pi 3 and 4, Allwinner H5 and H6, Rockchip RK3399, untested); minimum x86_64 or ARMv8-A, graphics OpenGL 2.1 or software drawing; an OpenGL 2.1 path for Intel GMA, Radeon X1000 and GeForce 6/7. Cyrix 6x86MX/MII, Pentium III and 32-bit Pentium 4 cannot run the 64-bit kernel; a *Neo Retro i686* edition is only an idea. Inspired by: Amithlon (AmigaOS on x86 PCs, 2002).
- **The native Neo file system [1.0]:** no swap (compressed memory and an early warning instead), copy-on-write with extents so there is little fragmentation, a journal and checksums by itself, a B+ tree index for fast search, a **dynamic disk cache** that reads the disk's own cache and speed and helps a slower disk from RAM, a protected read-only system volume (A and B) until the system goes to ROM, and the user volume (`ENV:`, documents) ranked above every system component on update. Inspired by: BeOS BFS (BeOS, 1997), ZFS (Solaris, 2005), Plan 9 (Bell Labs, 1992).
- **Every disk you have [1.0]:** read and write FAT32, exFAT, ext3/4, NTFS; btrfs, ISO 9660 and UDF read; Amiga OFS/FFS and SFS read and write, PFS3 read. A new file system is one module (a handler), no kernel rebuild. The installer needs one free partition or a smart resize at the end of the disk; the Neo partition gets no drive letter in Windows and is not mounted by Linux. Inspired by: AmigaOS FileSystem handlers (AmigaOS, 1985).
- Coding steps 333 to 344, about 58 person-months (graphics 20, Retro PC 4, file systems 34).

**Time Traveller, backup and restore** (added 29 November 2026; details in [BACKUP.md](BACKUP.md))
- **Time Traveller [1.0]** is the backup program (the earlier name Keeper), drawn as our own retro-futuristic car that drives forward while it backs up and turns into a Victorian time machine (after H. G. Wells, *The Time Machine*, 1895) that travels back while it restores. Named DeLorean in the plan until 29 November 2026; that name is not used (protected mark), and *Time Machine* is Apple's (2007), so it is only credited as an inspiration. Both new names are to be checked before 1.0. It saves only what is yours: `ENV:`/`ENVARC:` settings, `DOCS:`, the documents and layout of the Desk, `TEMP:` if you tick it, and the list of installed programs; never the system, which is a signed read-only layer.
- **One file** (`.timetrip`, tar and zstd) that any system can open, with a manifest, the date, a small picture of the Desk, checksums and optional PAR2 and password; split under 4 GB for FAT32 sticks; to USB, CD/DVD/Blu-ray, `SMB:`/`SSH:`/`NAS:` or a folder; *Only what changed* after the first full copy; verify after writing.
- **Restore without fuss:** open the file, see the date and a **preview** of how things should look (the Desk picture from the backup beside today's, and a list of what changes), confirm **twice** (the second names the date), and a **return ticket** undoes it in one click. Single files and one program's settings too; the Installer offers a Time Traveller file after a fresh install, and old settings are converted by their `ENV:` versions on upgrade.
- **Time Traveller Rescue**, apart and only for emergencies: a partition image and GPT backup from the boot menu or the USB stick when the system cannot start, in a red frame with a double confirmation.
- **First Aid [1.0]** (steps 504 to 507): a 256 MB signed slot with Neo DOS and an automatic restore ladder after three failed starts (settings from the last good start, safe start, previous A/B system, restore from the ISO, network), every step also by hand; the partition image above and a local ISO copy only with an explanation and consent to the space ([RECOVERY.md](RECOVERY.md)).
- **Intelligent Crunch [1.0]** (steps 508, 509 and 1054 to 1058): `crunch.library` with signed sublibraries (zstd, LZ4, LZMA2 + BCJ for programs, FLAC, JPEG XL lossless, Brotli, Shrinkler), transparent in the Neo FS and a user Crunch only where it pays; reads old Amiga crunched files ([CRUNCH.md](CRUNCH.md)). Inspired by: XPK (Amiga, early 1990s), Turbo Imploder and PowerPacker (Amiga, late 1980s), Stacker and DoubleSpace (MS-DOS, 1990 and 1993), zstd in Btrfs (Linux, 2017).
- Inspired by: Amiga Backup Version 3 (AmigaOS 3.2, 2020s), BackUp by Onyxsoft (AmigaOS 2.04, 1990s), AMI-Back and Diavolo Backup (Amiga, 1990s), DiskPart and Amiga Guardian (Amiga, 2020s), Video Backup System (Amiga, 1990s), Time Machine (macOS 10.5, 2007); exact years to be checked ([BACKUP.md](BACKUP.md)).
- Coding steps 361 to 365, about 10 person-months. No new programs: Keeper grows into Time Traveller.

**Help, tutorial and "If you are coming from…"** (added 29 November 2026; details in [HELP.md](HELP.md))
- **Help and search at the level of the whole OS [1.0]:** one box finds help pages, menu items, Settings pages, programs, Neo DOS commands and files, grouped as *Do it*, *Learn it*, *Watch it*, *Open it*; words from other systems (*Control Panel*, *Finder*, *Workbench*) lead to the Neo name; "Show me" points at the real control.
- **First-start tutorial [1.0]:** interactive, skippable, with a practice folder; again any time from Help and Settings.
- **If you are coming from… [1.0]:** Windows, macOS, Linux, AmigaOS/MorphOS/AROS, Sinclair QL, ZX Spectrum and Commodore, consoles and rare 8- to 32-bit computers: what is the same, what is different, where things are now, with key tables and the matching promo videos.
- **Part of the OS:** help is updated with every Renewal update as a help pack and reviewed at every release, in both languages.
- Inspired by: AmigaGuide (Commodore, AmigaOS, 1992), Apple Guide coach marks (System 7.5, 1994), Apple Help Viewer (Mac OS 8.5, 1998), Help menu search (Mac OS X 10.5, 2007), the BeOS User's Guide (Be Inc., late 1990s; to be checked).
- Coding steps 366 to 369, about 12 person-months. No new programs: the Help program grows.

**The pointer** (added 29 November 2026; details in [THEMES.md](THEMES.md))
- **Always visible [1.0]:** the default pointer is **white with a black edge**, readable on any background; the accessibility variant is **black with a white edge**.
- **Three sizes [1.0]:** 1x, 2x and 3x, sharp at every size (drawn as vectors, not stretched); the large profile starts at 2x; optional *shake to find* makes it grow for a moment.
- **Every theme has its pointer [1.0]:** the Workbench, ICE, Spectrum, GEOS and First Desk looks bring their own pointer in the theme file; a small pointer editor in Settings, the Amiga Preferences way.
- Inspired by: the Amiga pointer editor in Preferences (Workbench 1.0, 1985; a 16-pixel sprite in three colours plus transparent; "PointerX", as named in the request, to be checked), Mac OS X cursor size (Universal Access, Mac OS X 10.4, 2005) and shake to locate (OS X 10.11, 2015).
- Coding steps 370 and 371, about 2 person-months.

**Two languages and Serbian Cyrillic** (added 29 November 2026)
- **Quick language switch [1.0]:** a language item next to the clock in the Bar and in the system menu; the first start offers **English** or **Serbian (Latin)**, Cyrillic is one more choice.
- **Bilingual Neo DOS [1.0]:** messages and `HELP` in Serbian or English, the commands stay the same words in both.
- **Realistic order:** for 1.0 the choice at first start, the quick switch for newly opened windows and a bilingual Neo DOS; the **live switch of every open window** (above) is the target for version 1.2, in the plan (the owner, 10 December 2026). The **Serbian Cyrillic keyboard layout** and checked Cyrillic fonts are planned and are not a blocker for 1.0.
- Coding steps 372 to 374, about 5 person-months.

**Ideas from modern rivals** (added 29 November 2026; research, sources and credits in [MODERN-OS.md](MODERN-OS.md))
- **Window to my Neo [1.0]:** your own desk in any browser (pairing code, home network first, never a company cloud); **Neo in a tab**, a live demo desk for the README. Inspired by: Friend OS (Friend Software Labs, 2014/2017), FlowOS (web desktop, 2020s), noVNC (2010).
- **Home Server [1.0]:** a mode of Settings and Cabinet: mirrored disks, `NAS:` shares, Jellyfin, house backups (Time Traveller), **Buddy Backup** to a friend's NBPOS, no online account ever. Inspired by: HexOS (Eshtek, 2024), TrueNAS SCALE (2022), CrashPlan (Code42, 2007).
- **Guests [1.0]:** free systems (Haiku, AROS, FreeDOS, Plan 9, Redox, ReactOS, a BSD) one click away in the Linux box, `GUEST:` over 9P, `GUEST` in Neo DOS. Inspired by: AnyVM (anyvm-org, 2020s), GNOME Boxes (2011).
- **Guardian, swap without restart, Neo Recipe [1.0]:** crashed drivers come back by themselves; Neo services update without a restart; your whole setup as one readable recipe file. Inspired by: MINIX 3 (2005), Redox OS (2015), Theseus OS (OSDI 2020), NixOS (2003/2006).
- **Trust colours and the permission card [1.0]:** a title-bar colour no program can paint over says where a program comes from; before the first run Lock shows its rights in four plain lines. Inspired by: Qubes OS (2012), Fuchsia (Google, 2016 onward), Android runtime permissions (2015).
- **Live captions, Switch Access, head pointer [1.0]:** all on the device, no cloud. Inspired by: Android Live Caption (2019), Android Switch Access (2014), macOS Head Pointer (2019), Project Gameface (Google, 2023).
- Coding steps 355 to 360, about 11.5 person-months. New modes, no new programs.

**Smart principles from Sculpt OS** (added 16 December 2026; the owner asked on 12 December which principles of Sculpt OS, the Genode system Fortress is moving to, we can apply; details, credits and the Serbian angle in [SCULPT.md](SCULPT.md), S1 to S7)
- **System map in Caretaker [lite]:** a live drawing of every driver, service and program and who uses whom (disk, network, microphone, camera); *Look inside* shows each part's settings and state as readable text, an edit applies at once; a *Dispatcher board* look after the Yugoslav Railways (JŽ) dispatcher boards. Start menu › System › System map, Caretaker *View › System map*, `SYSMAP`. Inspired by: the Sculpt OS component graph and Leitzentrale (Genode Labs, 2018), Sculpt OS 26.04 (2026).
- **Give only this [lite]:** the permission card (359) becomes a route: a program sees only the chosen folder, network or camera; only the focused program reads the clipboard, when you paste; screenshots need your choice. Lock, *Program › What this program sees…*, `ROUTE`. Inspired by: Genode capability routing (2008), Sculpt (2018).
- **Budget per program [lite]:** memory and CPU share per program in Caretaker (*Household budget*); a program that outgrows its budget stops alone, and the mouse and the Bar never freeze. Caretaker *Program › Budget…*, `BUDGET`. Inspired by: Genode memory quotas (2008).
- **Control board [lite]:** Caretaker in full screen, drawn by the system, works even when the Desk hangs; Win+Shift+Esc (adopted 16 December 2026), Neo menu › Control board, Caretaker *View › Full screen*. Inspired by: the Sculpt Leitzentrale on F12 (2017).
- **Clean start and What I changed [lite]:** start with factory settings without deleting yours (start menu, step 757); a Prefs page with every difference from the factory settings and *Undo this*; `CHANGES`. Inspired by: Sculpt's stateless base (2018), Amiga *No Startup-Sequence* (1990).
- **Publishers and versions in Treasury [lite]:** who published a program and its signature, a new publisher only by its key, *Program › Versions…* and *Use previous version* for one program. Inspired by: the Genode depot (Genode 17.05, 2017).
- In 1.1: **Neo builds Neo**, the Application SDK on Neo itself, `BUILD`, `RUN`, `TEST` (step 785). Inspired by: the Goa SDK on Sculpt OS (2026).
- Coding steps 779 to 784 (1.0, about 9 person-months) and 785 (1.1, about 3 person-months). Documentation only, nothing is coded.

**The progress bar follows the theme** (added 2 December 2026; details and credits in [LOOK-AND-KIT.md](LOOK-AND-KIT.md), PB1 to PB7)
- **Themed progress bar [1.0]:** the Neo Kit ProgressBar takes track, fill, border, shape and style from the theme file, with a style for every look (segmented blocks in Grey Office, a moving shine in Glass, loading stripes in Spectrum...). Today only the *Hello* window has a bar, a fixed amber one. Inspired by: MUI preferences (Amiga, 1993), MUI 4 truecolor gradients and user-defined gadget shapes (MorphOS, MUI 4 alpha 2005), Mac OS 8 Platinum (Apple, 1997), Windows NT 4.0/2000 (Microsoft, 1996/2000), Windows Vista/7 (Microsoft, 2007/2009).
- **Your own bar [1.0]:** "as the theme" or any style, colour, thickness and text, kept in `ENV:`; a still bar with words under *Reduced motion*; progress on the program's Bar button and in Neo DOS; the resident (Dijana, or another) adds its own touch to the bar. Inspired by: Windows 7 taskbar progress (Microsoft, 2009), Unity launcher (Canonical, 2010).
- Coding steps 436 and 437, about 1 person-month.

**Inspiration lists**
- AmigaOS, Atari TOS and FreeMiNT, classic Mac, BeOS and Haiku, RISC OS, Plan 9 from Bell Labs, the ZX Spectrum, and modern macOS and Unix habits: see the plan pages below.

### Roots look and the 18+ Legalize corner (added 30 November 2026)

- **Roots look** (optional, never the default): red, gold and green stripes on vinyl black, sand and palm wood; record-crate icons; three backdrops *Roots and vinyl*; a turntable skin for Gramophone; Dijana in sunglasses and a knitted cap; Neo DOS eggs `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE`; *Dub waves* screen saver. Inspired by: Rastafarian red, gold and green (Jamaica, from the 1930s), sound system culture (Jamaica, 1950s on), `fortune` (Unix, 1979).
- **Roots sounds and the 18+ Legalize corner** (changed 30 December 2026): our own and the owner's own sounds as the Roots sound font; the `LEGALIZE` egg with a link to the *Legalizuj 2026* compilation, marked 18+, adult accounts only, off by default.
- Coded 3 December 2026 (steps 382 to 384): the three backdrops *Roots*, *Vinyl* and *Sound system* (Neo menu › Backdrop), Roots icons in the Neo menu, the **Gramophone** tile with a turning record and tonearm (Neo menu › Gramophone, in any look), Dijana Roots who nods on the beat, and an empty guest slot. No sound yet (no audio driver). After the owner's test: the Gramophone stays in every look, and every desk tile moves by its title strip.
- Coding steps 382 to 388, about 7 person-months ([RASTA-THEME.md](RASTA-THEME.md)).

### Network, Bluetooth, HDR, printing, fonts, Wayland and the newest chips (added 10 December 2026)

- **Wired network and Wi-Fi [1.0]:** Ethernet (Intel I21x/I22x, Realtek RTL8111/8125) and Wi-Fi (Intel, MediaTek, Realtek; WPA2 and WPA3), x86_64 first, the Pi 5 later (drivers: step 625); a **Wi-Fi box** (step 626) on the Bar and in Settings › Network, Neo DOS `NET` and `WIFI`. *Inspired by: AmiTCP (Amiga, 1994), iwd (Intel, Linux, 2018), Mac OS AirPort menu (Apple, 1999).*
- **Full Bluetooth [1.0]:** the adapters already found start to work: keyboards, mice, game pads, headphones (A2DP, HFP), media keys, file sending; Settings › Bluetooth and a Bar icon. *Inspired by: BlueZ (Linux, 2001), Mac OS X Bluetooth Setup Assistant (Apple, 2002).*
- **HDR [1.0]:** the HDR profile of Neo RTG on HDR10 and HLG monitors, the desk mapped into HDR at the white level you choose, Settings › Screen › HDR. *Inspired by: Windows HDR (2017), KDE Plasma HDR (2024), macOS EDR (Apple, 2019).*
- **PCL printing [1.0]:** laser printers that do not speak IPP Everywhere get PCL 5 and PCL 6 over USB or the network, as a `PRT:` icon. *Inspired by: HP PCL (Hewlett-Packard, 1984), Amiga `DEVS:printers` (1985), CUPS (1999).*
- **Base fonts [1.0]:** DejaVu and Liberation (metric-compatible with Arial, Times New Roman, Courier New), with Serbian Cyrillic and Latin and the Serbian italic б, г, д, п, т; Settings › Fonts. *Inspired by: DejaVu (2004), Liberation (Red Hat, 2007), Amiga `FONTS:` (1985).*
- **Wayland in the Linux box [1.0]:** Linux programs as Neo windows through Wayland, Xwayland for older X11 programs. *Inspired by: Wayland (Linux, 2008), Xwayland (2014).*
- **Tuned for the newest chips [1.0]:** profiles per chip for the newest Intel and AMD processors (x86-64 v2/v3/v4, AVX-512, AVX10, AMX only after a CPUID check) and Neo RTG profiles for the newest graphics cards (Arc B580 first). *Inspired by: x86-64 microarchitecture levels (2020), CachyOS (2021), Picasso96 (Amiga, 1996).*
- Coding steps 626 to 634, about 17 person-months ([ROADMAP-1.0.md](ROADMAP-1.0.md)).


### Owner's additions of 3 December 2026 and features that had no step (added 23 December 2026)

From [ADDITIONS-REVIEW.md](ADDITIONS-REVIEW.md) and [ADDITIONS-MAPPING.md](ADDITIONS-MAPPING.md). Details and estimates: [ROADMAP-1.0.md](ROADMAP-1.0.md), steps 572 to 581, 439 and 1001 to 1065.

- **Theme Central [1.0]** (step 439): detailed settings for every look, with a small theme editor, an icon editor and a pixel editor.
- **Per-program look [1.0]** (573): each program's gadgets, fonts, colours and frames set by you in Theme Central, kept in `ENVARC:`. Inspired by MUI per-application settings (Stefan Stuntz, Amiga, 1993).
- **Dot look and the light strip [1.0]** (574): dot-matrix font, monochrome widgets, one red accent, a thin strip on the Bar for notifications and progress (keyboard LEDs optional). Inspired by Nothing Phone (1) Glyph Interface (Nothing, 2022).
- **`VOODOO` egg [1.0]** (575): a drawn *Neo 3D* splash in Neo DOS, *SLI: two Dijanas draw every other line*; no 3dfx art. Inspired by the 3dfx Voodoo splash (PC, 1996).
- **Slogan of the day [1.0]** (576): one of Neo's own lines in About, at boot and in a screen saver. Inspired by 1980s computer ads.
- **Offline day and the Paper look [1.0]** (577): one switch or a schedule turns off the network, notifications and feeds; alarms and calls from favourites stay; a calm, E Ink-friendly look. Inspired by Mudita Pure (2021).
- **Time-zoom calendar [1.0]** (578): one timeline zoomed from hour to year. Inspired by BALMUDA Phone Scheduler (2021).
- **Energy page in Meter [1.0]** (579): power draw, battery or UPS, an *Eco* profile. Inspired by Puma Phone (2010).
- **Warp3D and MiniGL in the Amiga layer [1.0]** (580): Amiga 3D calls mapped to OpenGL and Vulkan. Inspired by Warp3D (Haage & Partner, 1998).
- **Neo Everywhere [1.0, ARM untested]** (581): a profile for cheap ARM boards with an offline knowledge pack, updates from a USB stick, a data saver and language packs. Inspired by OLPC XO (2007), Kiwix (2007).
- **Several monitors and video walls [1.0]** (1001, 1002); **AmigaOS feature set** (1003 to 1011: AROS API layer, Shell, Zune, Wanderer, Directory Opus 5, Galileo, Scalos, FS-UAE, Janus-UAE); **Classic Mac** (1012 to 1014); **`.info` icons** (1015) and **disk animations** (1016) at the end of 1.0; **Chronos** snapshots (1017); **Open Translation by right-click** (1018); the **classic games pack and Crystal** (1019); the "millionaires" egg (1020, text waits for the owner).
- **Why is this unavailable? [1.0]** (1452, the owner, 30 December 2026): an unavailable option says *unavailable*, and when the mouse rests on it Dijana says what is missing, with a *Show me* link; Neo DOS `WHY`. Inspired by: balloon help (Apple, System 7, 1991), MUI bubble help (Amiga, 1993).
- **1.1:** user profiles kid, normal and pro (1021), the Kids' room profile (1022), Language, Application and Theme SDK (1023 to 1025), the full native office over LibreOfficeKit (1026), Pro editions on ArtCraft (1027), a bridge to a school server (1028).
- **1.2:** live language switching (1029), Neo Studio, Cut and Broadcast (1030), Neo Revive (1031), NT box with ReactOS and LiberNT (1032, 1451), NBPOS on phones (1033), export to Android and iOS (1034), Gecko and Chromium in Voyager (1035), the Steam menu entry (1036), a personal adapter for the Neo Assistant (1037).
- **1.3 and later:** Sputnik 89 as our own Warblade-style game (931; the licensed Warblade Neo, 1038, is dropped); Neo Retro i686 stays an idea (1039).
- **New numbers, nothing else changed:** Retrofuture is now 1040 to 1047, Neo ASIO 1048 to 1050, the theme kit 1051 to 1053, Intelligent Crunch 508, 509 and 1054 to 1058. Next free step: 1344 (1324 to 1326: the real FilmCraft and PhotoCraft with the Neo GUI in 1.3; 1066 to 1323 are taken by other pages and PRs; 1327 to 1342 are the steps found in the docs that had no number, 24 December 2026: Neo BOOPSI and libraries 1327 to 1329, closing help rounds 1330 to 1333, `U:` 1334, screen picture permission 1335, SysInfo standard part 1336, proposals 1337 to 1342; 1343 discs within the law).
- **From BeOS and RISC OS [1.0]** (1059 to 1065): attributes and live queries in Cabinet (1059), a media graph for the audio server (1060), file types with a preferred program (1061), all 1.0; vector icons (1062), mail as queries in Letter (1063), a program as a folder (1064), all 1.1; RISC OS in Arcade through RPCEmu (1065), 1.2. Inspired by BFS and Tracker (BeOS, 1997), the Media Kit (BeOS R4, 1998), HVIF (Haiku, 2006) and RISC OS `!App` folders (Acorn, 1988).

## 3b. Moved from Pro into the plan for ordinary PCs (27 November 2026)

Everything that does not wait for full hardware is now in the plan (1.0 unless a later version is named). Where the Pro text needed dedicated hardware, NBPOS uses a software version.

| Pro idea | In NBPOS |
| --- | --- |
| All games ([GAMES.md](GAMES.md)) | Software versions; Sputnik 89 is our own Warblade-style game |
| Arcade | Emulators: MAME, DOSBox, ScummVM, RetroArch, FS-UAE, Classic Mac; plus open-source games through Flatpak |
| Workshop pack (video, photo, drawing) | NeoFilm (Kdenlive), NeoPhoto (GIMP and Inkscape), Album (gThumb) |
| Studio sound features | HippoPlayer, qBittorrent, Hydrogen, tracker, beatmaker ([MUSIC.md](MUSIC.md)) |
| Neo School, Neo Cards, Neo BASIC, languages course, news, phone link | Same programs, on generic hardware (demos already in `docs/html/en/demo`) |
| Help from an assistant | Ask Neo with an open model on your own computer, off by default: version 1.2, steps 668 to 672 (section 3d); the demo shows the idea |
| Cabinet Pro and Magellan (rules and automation), Crunch (archives), Tiles and the Bar | Same; they are the first desktop work |
| Styles: Retro, Future Shock and the Crystal theme | Retro first; Future Shock and Crystal as the desktop allows. Crystal only with the written licence of its author, DJ Nick; Dijana is its host ([RESIDENTS.md](RESIDENTS.md)) |
| Easy/Pro switch, Kids' room, large profile, accessibility | 1.0, with the kids' version ([KIDS.md](KIDS.md)) |
| Sound themes (Neo basic, Crystal, Wood, Chip) | 1.0, software mixer |
| Looks: Neo Silver, First Desk, Crystal, High contrast, ICE, SymbOS, Ambient, Workbench (AROS), AmigaOS 4, Gold Cabinet, GEOS, Spectrum, Grey Office, Glass, Retro Window, Clear Grey, Soft Dock, Frost, GEM, MiNT, Press Desk, Lilac Pad, Turbo Black, Night Cat, Brass Works, Anarcho | 1.0, one theme file each ([THEMES.md](THEMES.md)) |
| Pro tools: Chronos, Renewal, Lock, Time Traveller (Keeper), Find, Treasury | 1.0 (section 3 above) |
| Graphics, AI and physics that the Pro text gave to dedicated chips | The computer's own graphics card (Mesa, Vulkan) or software rendering, local models on the processor, software physics, emulators |
| Help and user guide | In the system, HTML and PDF ([HELP.md](HELP.md)) |

## 3c. Version 1.1: hardware support from 2000 to 2027 (added 10 December 2026)

Planned for 1.1, steps 635 to 654, about 41 person-months, nothing coded yet; details and Inspired by in [ROADMAP-1.0.md](ROADMAP-1.0.md) (group 6). No new programs; x86_64 first, ARM untested until an ARM tester reports.

| Years | What is added | Steps |
| --- | --- | --- |
| 2020 to 2027 | USB4 and Thunderbolt 3, 4, 5; power for laptops (battery, sleep, brightness, power profiles); touchpads, touch screens, pens; sound DSPs of new laptops (SOF, SoundWire); cameras (UVC, MIPI); game pads on a cable; TPM 2.0, fingerprint, FIDO2 keys; NPU, local only and off by default; the Raspberry Pi 5 family as a full board; RK3588 and SystemReady ARM computers; ECC, memory modules, fans and lights; card readers, eMMC, UFS; scanners without drivers | 635 to 647 |
| 2000 to 2020 | USB 1.1 and 2.0 controllers; graphics 2010 to 2020 (Intel HD and UHD, AMD GCN and RDNA 1, NVIDIA Kepler to Turing); older wired network cards; older Wi-Fi cards and USB sticks; FireWire for musicians and DV; USB floppies as `DF0:` and Greaseweazle; `SER:` and `PAR:` | 648 to 654 |

*Inspired by (a few): Thunderbolt (Intel and Apple, 2011), power-profiles-daemon (GNOME, 2020), libcamera (Linux, 2018), Arm SystemReady (2020), Poseidon USB (Amiga, 2002), FireWire (Apple, 1995), Greaseweazle (2019), AmigaDOS `SER:` and `PAR:` (1985).*

## 3d. Version 1.1 and 1.2: high-end tuning, VR and the Neo Assistant (added 11 December 2026)

Planned, docs only, nothing coded; details and Inspired by in [ROADMAP-1.0.md](ROADMAP-1.0.md) (group 6). No new programs.

| Version | What is added | Steps | About |
| --- | --- | --- | --- |
| 1.1 | Tuned for high-end AMD, Intel and ARM processors and graphics cards: a scheduler that knows cores, chiplets, P and E cores and NUMA; wide vectors (AVX-512, AVX10, SVE2, SME) in Crunch, NeoPhoto, NeoFilm, Sonic Weapon and the assistant; high-end ARM (Cortex-X925, Neoverse, Snapdragon X); Vulkan 1.4, shader cache, Resizable BAR, AV1 video engines and two cards at once; a *Speed* tab in Meter | 658 to 662 | 12 pm |
| 1.2 | VR and mixed reality through OpenXR and Monado: Valve Index, Vive and Bigscreen natively, Quest and Pico through WiVRn or ALVR; the whole desk in the headset with no change to programs; a VR view in Arcade, Album, NeoFilm, Map, NeoPhoto, Neo BASIC and Neo School; comfort settings and an SDK page | 663 to 667 | 14 pm |
| 1.2 | Neo Assistant in Ask Neo: an open language model (OLMo, Apertus, Qwen or gpt-oss class, Apache 2.0 or MIT, picked by our own Serbian and English test) through llama.cpp on your own computer; off by default, no account, no cloud; four help levels; web search through Mojeek or SearXNG with links to the sources; AI boxes that websites push in are hidden | 668 to 672 | 11 pm |

*Inspired by (a few): BeOS threads (1995), the Amiga Blitter (1985), OpenXR and Monado (2019), xrdesktop (2019), Virtuality arcade machines on the Amiga 3000 (1991), llama.cpp (2023), OLMo (2024), ARexx (1987), SearXNG (2021).*

## 3e. A tester's window for 1.0; handwriting, touch, humour and assembly for 1.2 (added 11 December 2026)

Planned, docs only, nothing coded; details and Inspired by in [ROADMAP-1.0.md](ROADMAP-1.0.md). No new programs.

| Version | What is added | Steps | About |
| --- | --- | --- | --- |
| 1.0 | **Tester's desk**: a temporary window with readable text instead of Neo DOS output: the ISO name and build, *Report a bug* (one report file on a stick, the GitHub address as a QR code), *Test tasks* (the current ISO's list with Passed, Failed, Skipped, exported as Markdown, no Word needed), *Open GitHub*; Neo menu › Tester, Help › Test this ISO, `TESTER` | 691 | 0.7 pm |
| 1.2 | **Handwriting**: a writing pad that learns your hand, Serbian Latin and Cyrillic (part 1); free lines become text through a small open model on the computer (part 2, can move to a later version) | 692 | 5 pm |
| 1.2 | **A desk for touch screens**: bigger targets while you touch, long press as right click, edge swipes, pinch zoom, on-screen keyboard; the mouse always works | 693 | 3 pm |
| 1.2 | **The residents' humour file**: one editable text file per language, lines said by the chosen resident when Humor is on; Silly mode uses it too | 694 | 1 pm |
| 1.2 | **Assembly where measured**: Rust stays the main language; hand-made paths only for interrupt and system-call entry, task switch and memory copy, each with a Rust twin and a test | 695 | 1.5 pm |

*Inspired by (a few): Ubuntu Apport (2007), Apple Newton (1993), CellWriter (2007), HP-150 (1983), `fortune` (Unix V7, 1979), Talking Moose (Mac, 1986), AmigaOS Exec in 68000 assembly (1985).*

## 3f. Giving back to free software: the upstream way (added 16 December 2026)

A standard feature of the OS (the owner, 16 December 2026): whenever Neo extends a free program it ships, the work goes in one order: **Neo add-ons and services first, a patch upstream after, a fork only if upstream refuses**. Plan page: [UPSTREAM.md](UPSTREAM.md).

| Step | What | Version | About |
| --- | --- | --- | --- |
| 787 | Neo add-ons for GIMP and Inkscape (NeoPhoto) and Kdenlive (NeoFilm): plug-ins, extensions, presets, palettes, templates; the public upstream list, a *Neo and upstream* tab in the Treasury, Help › *Neo add-ons and upstream*, Start menu › System › *Giving back*, Neo DOS `UPSTREAM` [1.0] | 1.0 | 1.5 pm |
| 867 | Wave (Audacity) joins the same way: Nyquist add-ons and presets first, then patches to Audacity on GitHub (added 17 December 2026); all contributions in one list in [UPSTREAM.md](UPSTREAM.md) | 1.0 and 1.1 | inside 867 |
| 788 | Patches upstream (GNOME GitLab, Inkscape GitLab, KDE Invent, Audacity on GitHub) for what add-ons cannot do, Serbian translations to the GNOME and KDE teams, a small public fork only after a refusal; the same way for every FLOSS program Neo adds or extends later | 1.1 | 2 pm |

Inspired by: Fedora "upstream first" (2008, to be checked), Debian DEP-3 (2009), GIMP plug-ins and Script-Fu (1997), Inkscape extensions (2000s, to be checked), ChromeOS upstream first (2010s, to be checked). Serbian angle: Serbian Cyrillic and Latin translations reach every Linux user in Serbia, not only Neo users.

## 3g. The Brain and DreamCatcher as a personal helper (added 16 December 2026)

Motto: **"Learns with you, not for you."** The Brain is local memory and rules, not a chatbot and not cloud AI; free conversation only through the Neo assistant (668 to 672). Full description: [BRAIN.md](BRAIN.md).

- **1.0**: DreamCatcher Notes instead of the Notes widget, Win+D from anywhere (step 821).
- **1.1**: the Brain and the *What I know about you* page (816), "Neo, do" with a plan before execution (817), "Show me how" (818), Conversation and Worksheets (819), "You first" help ladder (820), encrypted Brain state (822), sync with Android, iPhone, Windows, Linux and macOS over open protocols (823), Move to a new phone (824), NeoGenie (825), IFF and Neo objects with links (826, 827), `neo-newton.library` (829), motto and SDK (830, 831).
- **1.1, added 18 December 2026**: every profile has its own Brain, a child's profile a separate one, shared only with explicit consent through BBBS, chat or Hive (895); Brain backup and transfer under the same rule, carrying the progress with you and the Brain's own growth (Apprentice → Journeyman → Master) so it continues where it stopped, always with a password you choose a warning at every backup to keep the password in 3 places, as an optional protected part of a full backup or on its own, with protected import (896, unique feature 35); a *Brain…* item in every program opens its options with what was learned and *Undo*; the Brain never changes program code, self-modification is not planned (897). Promo line: *"Your Brain, your profile. Shared only when you say so."*
- **Added 18 December 2026 (the owner's "Sve", all)**: Brain privacy rules (local only, permission per thing, summary answers, access log, forget, encrypted with your password, never marketing; [BRAIN.md](BRAIN.md) section 17) and 18 more uses, steps 901 to 918: in 1.1 resume my project, music studio memory, skill map, accessibility memory, my words, household bills with IPS QR, family calendar with slava, what is normal for my PC, privacy guard, Neo BASIC coach, exam planner, find it the way I remember it, knowledge links, simple mode for older users, places in photos; in 1.2 games at your level, voice notes, faces in photos, digital legacy.
- **1.2**: NeoGenie with free description (825) and a datatype that draws itself in 2.5D and 3D (828), in synergy with the Room and Space (789 to 805).

## 3h. Knowledge Library without internet (added 17 December 2026)

Wikipedia, a dictionary and lessons on disk, with no internet and no account. Not a new application: the early edition is an icon and a Help item, and the full edition reads the packs in the existing Reader and searches them from Help › Learn. The steps are in [ROADMAP-1.0.md](ROADMAP-1.0.md) (PR #228; the owner chose "Early in 1.0 + full in 1.1" on 16 December 2026 and confirmed it on 17 December 2026).

| Step | What | Version | About |
| --- | --- | --- | --- |
| 748 | Kiwix as a Flatpak in the Linux box with the Serbian (Cyrillic and Latin) and English Wikipedia and Wiktionary; a *Knowledge Library* icon in the start menu, pull-down Help › Knowledge Library; packs are downloaded once or copied from a USB stick [lite] | 1.0 | 0.2 pm |
| 749 | ZIM packs read natively in Reader (no Linux box), search from Help › Learn and from Find, links in Neo School open the real article, lessons through Kolibri, packs per profile (Kids' Room), updates from a USB stick; x86_64 first, the Neo Everywhere ARM profile (581) the same | 1.1 | 1.3 pm |

About **1.5 pm** in total. Inspired by: Kiwix (Kiwix, Linux, Windows, macOS, Android, 2007), libzim and the ZIM format (openZIM, 2007), Kolibri (Learning Equality, 2017), Encarta (Microsoft, Windows, 1993), Wikipedia (2001). Serbian angle: the Serbian Wikipedia first on the list in the chosen script, a Serbian school glossary and Serbian Wikibooks in the same search.

## 4. Performance on today's hardware (estimate)

NBPOS is made for x86_64 and ARM (AArch64) computers that exist today. Three machines are the yardstick: a **Raspberry Pi 5** as the minimum, an **AMD Zen 2** PC as the reference, and an **Intel Core 10th generation** PC as its Intel equivalent.

These are engineering estimates for the planned 1.0 desktop, worked out from what comparable systems (Haiku, light Linux desktops, Raspberry Pi OS) do on the same hardware. They are targets, not measurements: today's code shows the first desk only, and the Raspberry Pi 5 port has not started yet (ARM runs in QEMU `virt`). Reports from real machines ([REAL-PC-TEST.md](REAL-PC-TEST.md)) will replace them with measured numbers.

| | **Raspberry Pi 5**, 8 GB (minimum) | **Intel Core 10th gen** (Comet Lake, e.g. Core i5-10400 with UHD 630 graphics), 16 GB | **AMD Zen 2** (Ryzen 3000, e.g. Ryzen 5 3600 with a mid-range graphics card), 16 GB (reference) |
| --- | --- | --- | --- |
| Processor | 4 × Cortex-A76, 2.4 GHz | 6 cores, 12 threads, up to 4.3 GHz | 6 cores, 12 threads, up to 4.2 GHz |
| Start to desk | about 10–15 s from an NVMe or USB SSD, 20–30 s from microSD | about 5–8 s from an SSD | about 5–8 s from an SSD |
| Smooth desk at 60 Hz | 1080p with all effects; 1440p and 4K with glass and shadows turned down | 1440p with all effects; 4K with fewer effects | 4K with all effects; 1440p at 120–144 Hz |
| Pointer and window drag | 60 frames a second, pointer within one frame | the same | the same, up to 144 Hz on fast monitors |
| Windows open before anything slows | about 15–20 | about 40 | 50 or more |
| Native Neo program starts (Cabinet, Quill, Abacus) | under 1 s | under 0.3 s | under 0.3 s |
| Memory for the desk and a few programs | about 400–600 MB | about 400–600 MB | about 400–600 MB |
| Linux box programs (Flatpak) | Office, browser with about 10 tabs, Album (gThumb), NeoPhoto (GIMP) fine; NeoFilm (Kdenlive) 1080p with proxy files; 3–4 heavy programs at once | all of them; NeoFilm 4K with proxy files | all of them; NeoFilm 4K, rendering on the graphics card |
| Games | Frozen Bubble, Wesnoth and Neo's 2D games at full speed; SuperTuxKart and Luanti 720p–1080p on low, 30–60 fps; 0 A.D. small maps | SuperTuxKart and Luanti 1080p medium; 0 A.D. medium maps | 1080p–1440p on high |
| Arcade (emulators) | DOSBox, ScummVM, FS-UAE (Amiga 500 and 1200) at full speed; MAME for most 1980s and early 1990s games; RetroArch up to PlayStation 1 | MAME for nearly all 2D games; RetroArch up to Nintendo 64 and Dreamcast | up to PlayStation 2 and GameCube in most games |
| Local models ("Ask Neo", speech) | speech with small models; a 1–3 B language model at a few tokens a second | a 3–4 B model at about 8–12 tokens a second | a 7–8 B model at about 6–10 tokens a second on the processor, faster on the graphics card |
| Open Translation, one page (~500 words) | about 5–15 s | about 1–3 s | about 1–3 s |
| Power at the desk | about 4–8 W | about 25–40 W (whole PC) | about 40–60 W with a graphics card |

Notes:
- A **Raspberry Pi 5 with 4 GB** runs the same desk, with fewer Linux box programs open at once. A Raspberry Pi 4 and old PCs (Neo Revive, about 2012 on) run NBPOS with the effects off.
- **Zen 2 with built-in graphics** (Ryzen 4000 and 5000 APUs such as the Ryzen 5 4600G, and laptops with the Ryzen 5 4500U) sit between the Intel and the Ryzen columns: the processor of the reference, graphics close to Intel UHD 630 or a little better.
- The Intel column is the equivalent of the AMD reference for the processor; the difference between the two columns is mostly the graphics card.

## 5. What only NBPOS does (unique features)

Kept on a page of its own, [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md), with what comes closest in other systems for every item. In short:

1. Widgets as a screen behind the programs (Pro mode)
2. Amiga screen drag on today's PCs
3. Windows remember their monitor by its identity
4. Monitor profiles in one click, with which program goes where
5. Video wall without special software
6. One window shown on another monitor, the rest of the desk private
7. Open Translation by right-click, offline
8. The language changes while you work
9. Dijana, a resident that never interrupts [done, first part]
10. Three reset habits at once (DOS, Amiga, RISC OS) [done]
11. Every program says what it is based on
12. The network as a datatype
13. A remote server is a disk icon with a name
14. Only the drivers your hardware needs
15. Smart Drop: the target shows what it will do before you let go, converts on the fly, a Shelf for parking, the same modifier keys everywhere
16. A sense of humour you can switch off [done, first part]
17. One document in three modes (plain text, Markdown, HTML), straight into mail (Quill and Letter)
18. Talk: chat and files on the local network with no account
19. Every address is a place: click an address in any program to open it in Map, offline
20. An installer that shows its whole plan in plain sentences and can undo what it added
21. A start of the system you can read, edit and take back: a boot menu and the Startup Editor with the cost of every line
22. Your settings as versions: every program's settings in its own `ENV:` folder, ten versions back, never touched by an update
23. One video, three jobs: lossless master, proxies and AV1 delivery in NeoFilm, *Convert to…* by right-click on any video
24. Time Traveller: a restore that shows the past before you go there (the Desk then and now, a list of changes), two confirmations and a return ticket, in a file any system can open
25. Help that knows where you came from: one search for help, menus, Settings and files, and *If you are coming from…* pages for Windows, Mac, Linux, Amiga and the 8-bit classics
26. Sharing between people with no cloud and no account, near or far, even with no internet (Pass it on and Beehive), with photo data removed before anything leaves
27. Tuned for this PC, with proof: whole jobs measured on your own PC, only what helps is kept, bars before and after, and it goes back by itself (planned for 1.0, step 1477)

## 6. Leitmotiv and slogans (marketing)

The official leitmotiv, since 29 November 2026:

> **Ease of look, ease of feel, ease of work, and real fun.**

- **Ease of look:** calm, readable screens (Neo Silver, First Desk, ICE Look). **Ease of feel:** the same keys and menus everywhere, Dijana who never interrupts. **Ease of work:** one program per job, more inside it. **Real fun:** games, retro, Hidden Treasure.
- Slogans that go with it: *Just open the toolbox and work.* · *The best files are yours to view, use and make.* · *Jack of all trades.* · *Easy keeping of your data.* · *A trip through time: back to the past, easy; back to the future.* (Time Traveller, [BACKUP.md](BACKUP.md))
- **The Retrofuture sub-line** (30 November 2026): main slogan *Retrograde to the Future.*, for promotional material *Upgraded Nostalgia.*, together with the leitmotiv *Zen of the Future Retro*; second line *Rewind. Evolve. Fast-Forward.* · *Timeless, yet ahead of time.* · *The future is analog at heart.* The name of the system stays Neo Boing Platinum OS ([RETROFUTURE.md](RETROFUTURE.md)).
- Where it appears: under the title of the README and in the brochure; on the **splash screen** under the name *Neo Boing Platinum OS* (small type, planned with the platinum piece, [EASTER-EGGS.md](EASTER-EGGS.md)); on the first-start welcome, in About and at the end of the videos. The motto *Every idea has its place* stays with DreamCatcher.
- **Retro but future ready** (adopted by the owner, 16 December 2026): the motto for the whole system next to the leitmotiv; the classics' look and habits on a base that uses advanced hardware (3D on strong graphics cards, the NPU through a local, offline Neural API, quiet chips for the Brain, system offload, special instructions per job) **only as an extra**: everything works without it, you see which chip works and can switch it off, nothing goes to a cloud, and there is no company cloud AI in the product. Analysis and steps 832 to 840 (in the roadmap since 17 December 2026): [FUTURE-READY.md](FUTURE-READY.md). Inspired by: the Amiga custom chips (Commodore, 1985), Core ML (Apple, 2017).
- **Three lines for promotion** (adopted by the owner, 17 December 2026), used together in this order: 1. the look, *Retro look, local brain.*; 2. the assistant, *Your assistant runs on your PC. Offline.* (the Neo Assistant, version 1.2, so "coming in 1.2" until then); 3. the whole picture, the motto *Retro but future ready.* Serbian: *Retro izgled, lokalni mozak.* · *Asistent radi na tvom računaru. Offline.* · *Retro, ali spreman za budućnost.* Table and notes: [README.md](../README.md#three-lines-for-promotion). Inspired by: local-first software (Ink & Switch essay, 2019).
- **3 ways to do things** (adopted by the owner, 18 December 2026; Serbian *3 načina za svaki posao.*): with graphics (the desktop), with DOS commands (Neo DOS) and in the BASIC programming language (Neo BASIC), with everything reachable from all three. Joke for the promo plan: *More ways to compute a cat, instead of skinning it.* (Serbian *Više je puteva do cilja.*). Table: [README.md](../README.md#three-ways-to-do-things). Inspired by: AmigaOS (Workbench, AmigaShell and ARexx, 1987).
- With the Grim Reaper (added 2 December 2026): *Fast. Safe. Works. (Unless you catch a Grim Reaper, and even then only that one program goes.)*
- **Neo Zen** (added 30 November 2026): ten lines on how we build it, slogan *Neo Zen: less waiting, more making*, moniker *the calm OS*; how NBPOS stands against Windows 11 and Linux today, honestly: [NEO-ZEN.md](NEO-ZEN.md), [COMPARISON.md](COMPARISON.md). Inspired by: Zen of Amiga (Amiga users), Amiga User Interface Style Guide (Commodore, 1991), The Zen of Python (2004).
- **Giving back** (added 16 December 2026): *Built on free software, giving back.* For the README, the brochure and the 1.0 launch; the upstream way of steps 787 and 788, [UPSTREAM.md](UPSTREAM.md).
- **Eye candy by GPU class** (added 2 December 2026, MID): profiles Off, Calm (default) and Full plus Custom, GPU classes 0 to 3 (no driver, integrated, older dedicated, modern dedicated), 36 effects each with cost and credit, an effect budget bar, a watchdog that steps down and says so, Win+Shift+F12 to switch all off; *quality is free, motion is chosen*: [EYE-CANDY.md](EYE-CANDY.md). Inspired by: KDE Plasma KWin effects (KDE 4.0, 2008 onward), MUI (Stefan Stuntz, Amiga, 1993), MUI 4 alpha blending and gradients (MorphOS, 2005), Compiz (Linux, 2006), Exposé (Mac OS X 10.3, 2003), Aero (Windows Vista, 2007), Galaksija (Yugoslavia, 1983).

### Working by task, the Room and the 3D desk (added 16 December 2026)

- **Prefs hubs** (1.0, steps 789 and 790): 8 hubs with easy choices, *More…* in place, Advanced as a switch; one submenu level at most.
- **The Task** in DreamCatcher (1.1, 791): open, park and finish a task with its windows and files; `TASK` in Neo DOS and Neo BASIC.
- **"What do you want to do?"** with a plan and *Undo* (792), **Step into the file** (793), "this/here" by voice and pointer (794, 1.2), ambient triggers off by default (795).
- **Room (2.5D)** desk mode for ordinary PCs (798, 1.1) and **Space (3D)** with VR (800, 1.2); libraries `neo-25dgui`, `neo-3dsound`, `neo-3dgui` (796, 797, 799); games Crystal: Jewels, Atoms, Arena 22, Orbit (801 to 804). Details: [TASK-3D.md](TASK-3D.md).
- **Arena 22 grows** (31 December 2026, steps 1639 to 1646, planned): four more droids (*Wasp*, *Tortoise*, *Mole*, *Spider*), five weapons with one new each round, walls, pillars and windows of Belgrade Waterfront that break, more physics (weight, blast chains, wrecks as cover; water, wind and cloth in 1.2), an upgrade screen that waits for you and offers one of three cards, its own sound for every droid and weapon with *Sound on screen*, and in 1.1 an Arena workshop for your own rounds; every part can be switched or set in Prefs › Games. Details: [ROADMAP-1.0.md](ROADMAP-1.0.md), [ACHIEVEMENTS.md](ACHIEVEMENTS.md) 11.3.

## Plan pages

[NEO-ZEN.md](NEO-ZEN.md) · [EYE-CANDY.md](EYE-CANDY.md) · [COMPARISON.md](COMPARISON.md) · [NETWORK-DATA.md](NETWORK-DATA.md) · [AMIGA.md](AMIGA.md) · [CLASSIC-MAC.md](CLASSIC-MAC.md) · [BEOS-HAIKU.md](BEOS-HAIKU.md) · [RISC-OS.md](RISC-OS.md) · [MUSIC.md](MUSIC.md) · [CREATIVE-APPS.md](CREATIVE-APPS.md) · [APP-NAMES.md](APP-NAMES.md) · [KIDS.md](KIDS.md) · [RAD.md](RAD.md) · [GAMES.md](GAMES.md) · [HELP.md](HELP.md) · [BACKUP.md](BACKUP.md) · [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md) · [RESIDENTS.md](RESIDENTS.md) · [SYSTEM7-REFERENCE.md](SYSTEM7-REFERENCE.md) · [BUILD-ISO.md](BUILD-ISO.md) · [HANDOFF.md](HANDOFF.md) · [MULTI-MONITOR.md](MULTI-MONITOR.md) · [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) · [PLAN9.md](PLAN9.md) · [DREAMCATCHER.md](DREAMCATCHER.md) · [TOGETHER.md](TOGETHER.md) · [EVERYDAY-APPS.md](EVERYDAY-APPS.md) · [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md) · [TASKS.md](TASKS.md) · [MAP.md](MAP.md) · [MORPHOS.md](MORPHOS.md) · [LOOK-AND-KIT.md](LOOK-AND-KIT.md) · [INSTALLER.md](INSTALLER.md) · [ADVANCED.md](ADVANCED.md) · [NEO-DOS.md](NEO-DOS.md) · [MORE-IN-EACH.md](MORE-IN-EACH.md) · [NEO-BASIC.md](NEO-BASIC.md) · [THEMES.md](THEMES.md) · [GRAPHICS.md](GRAPHICS.md) · [FILESYSTEM.md](FILESYSTEM.md) · [MODERN-OS.md](MODERN-OS.md) · [SCULPT.md](SCULPT.md) · [RETROFUTURE.md](RETROFUTURE.md) · [THEME-KIT.md](THEME-KIT.md) · [SCREEN-RECORDER.md](SCREEN-RECORDER.md) · [UPSTREAM.md](UPSTREAM.md) · [FUTURE-READY.md](FUTURE-READY.md)

## Concept hardware (separate, not needed)

> **Concept hardware.** A vision of a future dedicated computer. None of it exists, nothing above depends on it, and every feature above runs on ordinary x86_64 and ARM computers. The Neo Assistant (an open model on your own computer, version 1.2) is not part of it either: it runs on ordinary computers.

- **Neo 500, 2000 and 4000** boards, the **NeoPocket** handheld and the Neo 100 keyboard computer, with the exchangeable Neo card and Autoconfig.
- The Neo package of chips (VSA-6000 graphics, Zrak, Panorama, Newton physics, Kopernik, Neuron AI, Orfej sound, Courier, Chronos and Safe), FPGA cores (Chameleon service, Arcade cores) and the Satellite x86 module.
- Hardware privacy switches with LED, Eye cameras, cartridges and the Pocket card, UHD Blu-ray and M-DISC bay, Sun station, Neo Automat, e-ink Dvolik.
- Hardware extras for system features: a RAD: that survives power loss, glass and physics effects in hardware. On ordinary computers the same features run in software (section 3b).

Details: [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md).
