# Advanced features: deeper ideas, some of them for 2.0

**English** · [Srpski](ADVANCED.sr.md) · Plan, 28 November 2026.

These eleven ideas came up in the discussion and are harder than most of the plan: some go deep into the start of the system, some need a lot of compatibility work. All are **[1.0]** (software only, on ordinary x86_64 and ARM computers, no Neo hardware needed). X1 is in 1.0 since 10 December 2026 (it was 2.0 material; it needs the Linux box first); the others can come before 1.0 if time allows. Where a part already exists in the plan, the row says so and only the new part is counted.

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| X1 | **AxRT: AROS programs as Neo programs** (1.0) | AROS and AmigaOS programs **rebuilt from source** with the AxRT runtime run on Neo as ordinary programs, with no emulator: they open Neo windows and see Neo volumes. It is a faster road to the AmigaOS API layer (A1 in [AMIGA.md](AMIGA.md)); old 68k programs without source still run in FS-UAE (A8). AxRT is under the AROS Public License, so it ships as a separate program | AxRT, the AROS runtime for Linux (around 2019-2020; author and year to be checked); AROS hosted on Linux (1990s on) | Wine runs Windows programs without an emulator; Darling for macOS programs |
| X2 | **Boot menu by holding a key** | Hold **Esc** (or both mouse buttons, the Amiga way, or a long press on touch) while the Neo splash shows: a menu with the start device, the previous system (A or B), **Safe start** (no start items, default theme, 1920x1080), **Show every line** (verbose start), **Start as last time it worked** and the Startup Editor (X3) | Amiga Early Startup Control, both mouse buttons at power-on (Kickstart 2.0, 1990); Mac Startup Manager, hold Option (Mac OS X era) | Windows F8 safe mode (Windows 95, 1995), GRUB menu with Shift |
| X3 | **Neo Startup Editor** | The start of the system stays one readable text file, `S:Startup-Sequence`, plus `S:User-Startup` for the user's own lines. The editor shows each line as a row: what it mounts, which service or program it starts, **how many seconds it costs**, a switch to turn it off, *Start later* (after the desk is up) and drag to reorder. Every change is kept, so the boot menu can go back to the last start that worked | AmigaOS `S:Startup-Sequence` (1985), `User-Startup` and `WBStartup` (AmigaOS 2.0, 1990) | Windows msconfig (1998) and the Task Manager *Startup* tab (2012), `systemd-analyze` (2010), macOS Login Items |
| X4 | **Stack & Tile** | Drag a window's tab onto another window and they become one window with two tabs (**Stack**); hold Super and push two windows together by an edge and they move and resize as one (**Tile**); a group can be saved with a Project. No tiling window manager needed, and nothing changes for those who never use it. Specified as H3 in [BEOS-HAIKU.md](BEOS-HAIKU.md); this step codes it | Haiku Stack & Tile (Haiku, 2010s; it began as a student project, detail to be checked); BeOS sliding window tabs (1990s) | Windows Snap (2009) and Snap Layouts (2021), macOS window tabs (2016), Fluxbox tabs |
| X5 | **System font rendering** | One font service for every Neo program and for the Linux box: smoothing (grey or subpixel), hinting (none, slight, full), a slight darkening for thin strokes, per screen and per scale, set once in Settings › Fonts. Serbian is done right: with the Serbian language set, italic Cyrillic б, г, д, п, т take their Serbian forms (OpenType `locl`) | FreeType (1996) and HarfBuzz (2000s); Amiga outline fonts through `bullet.library` (AmigaOS 2.04, 1991); the MorphOS font engine (detail to be checked) | Windows ClearType (2000), macOS font smoothing |
| X6 | **A screen of its own for a program** | A program can ask for its **own screen** (its own resolution, colours and refresh) instead of a window on the shared desk: Arcade, NeoFilm's full-screen preview, games, a presentation. Screen drag (A10 in [AMIGA.md](AMIGA.md)) pulls it down to show the desk behind; Super+M goes to the next screen | Amiga custom screens in Intuition (AmigaOS 1.0, 1985), kept by MorphOS | macOS full-screen spaces (2011), virtual desktops in X11 window managers |
| X7 | **One script drives every program** | Every Neo program already has a **Lux port** ([FEATURES.md](FEATURES.md)). The bridge lets a Neo DOS script or a Lua script reach the open programs by name: `ADDRESS QUILL OPEN "HOME:Report"`, then `ADDRESS LETTER SEND TO "Marko"`. **Watch me** records what you do in a program as a script you can read and edit. Lock asks the first time one program's script controls another | ARexx (William S. Hawes, Amiga, 1987; bundled with AmigaOS 2.0, 1990); Lua scripting on MorphOS (detail to be checked); AppleScript recording (1993) | macOS Automator *Watch Me Do* (2009), Windows PowerShell COM scripting |
| X8 | **Network printing without drivers** | Printers on the network (IPP Everywhere, AirPrint) appear by themselves as `PRT:` icons on the desk; nothing is installed on each computer. One Neo computer can share its USB printer with a whole classroom, and SchoolDesk shows the class queue to the teacher | AmigaOS `PRT:` and `PAR:` devices (1985); `NETPAR:`-style network printer devices on Amiga and MorphOS (detail to be checked); CUPS (1999), IPP Everywhere (2013) | Apple AirPrint (2010), Mopria (2013) |
| X9 | **Union folders you can see** | Union mounts and the per-program view are already planned (Plan 9 steps 160 to 167, [PLAN9.md](PLAN9.md)). This adds the visible part: in Cabinet Pro a union folder shows a small stack badge, and *Show layers* tells which file comes from the system, a theme, the user or the network. In Lock each program's own view can be opened as a folder: what is not in it does not exist for that program | Plan 9 from Bell Labs union directories (1992); AmigaOS `ASSIGN ADD` (AmigaOS 2.0, 1990) | UnionFS (2004), Linux overlayfs (2014) |
| X10 | **Neo network disk** | A folder on a NAS, a Raspberry Pi or another NBPOS computer is mounted as a named disk icon (`PI:`, `NAS:`) through `p9fs`, the 9P transport already planned ([PLAN9.md](PLAN9.md)); NBPOS computers and Pi boards on the home network are found by themselves, and SMB is used where 9P is missing. Keys from Keyring; Lock lists the connection | Plan 9 9P protocol (1992); RISC OS ShareFS (Acorn, early 1990s; year to be checked) | SMB and Windows shared folders, NFS (1984), Apple AFP |
| X11 | **Neo Starter Pack** | After the install, the first start asks a few plain questions, each one can be skipped: name and account, network, how private (Lock level), which packs to get from Treasury (School, Office, Creative, Retro, Developer), a theme, and a motto or koan Dijana greets you with. Nothing is sent anywhere | Chrysalis, the MorphOS community software pack (year to be checked); Ubuntu first-start setup (GNOME Initial Setup, 2010s) | macOS Setup Assistant (2001), Windows OOBE |

## Demo and video

`docs/html/en/demo/neo-advanced.html` (SR: `neo-napredno.html`) and the video `docs/video/en/NBPOS-advanced-en.mp4` (SR: `NBPOS-napredno-sr.mp4`), marked "plan, not yet coded".

## Coding steps and estimate

After step 232 ([INSTALLER.md](INSTALLER.md)):

| Step | Work |
| --- | --- |
| 233 | AxRT as a separate program; three AROS programs rebuilt and running in Neo windows (1.0, after the Linux box) |
| 234 | Boot menu: hold-key check in the splash, safe start, verbose start, the previous system, *last time it worked* |
| 757 | The Neo loader's start menu like GRUB: a list with a bar, arrows, Enter, a count, a default entry, Windows and the UEFI settings as entries (done 16 December 2026, see below) |
| 806 | The start menu in the Neo look: Dijana's logo, Neo colours, entries in English and Serbian, the count as a bar; C switches to the classic menu (done 16 December 2026, see below) |
| 235 | Neo Startup Editor: `S:Startup-Sequence` and `S:User-Startup`, seconds per line, on and off, start later, history **First part coded (17 December 2026), REAL-PC-TEST 4by. Seconds per line coded (18 December 2026).** |
| 236 | Stack & Tile in the compositor and Neo Kit, groups saved with Projects |
| 237 | Font service: FreeType and HarfBuzz settings for Neo Kit and the Linux box, Serbian `locl` forms |
| 238 | A screen of its own: the screen request in Neo Kit, used by Arcade and NeoFilm, with screen drag |
| 239 | Scripting bridge: `ADDRESS` in Neo DOS, Lua binding to Lux ports, Lock prompt |
| 240 | *Watch me* recorder for Lux scripts |
| 241 | Network printing: IPP Everywhere and AirPrint discovery, `PRT:` icons, sharing a USB printer, class queue |
| 242 | Union folders in Cabinet Pro (stack badge, *Show layers*) and the per-program view in Lock |
| 243 | Neo network disk: discovery on the home network, `p9fs` mounts as disk icons, SMB fallback |
| 244 | Neo Starter Pack: the first-start questions, packs from Treasury, motto or koan |

About **22 person-months** of new work: AxRT 6, boot menu 1, Startup Editor 1.5, Stack & Tile 2, fonts 1.5, own screens 1.5, scripting bridge and Watch me 3, network printing 2, union view 1, network disk 1, Starter Pack 1.5. The union mounts, the per-program view and `p9fs` themselves stay counted in [PLAN9.md](PLAN9.md).

**Unique feature 21** ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)): a start of the system you can read, edit and take back.

## The start menu like GRUB (step 757, 16 December 2026)

The owner, 12 December 2026: *"Take Windows boot out of the Neo menu, it only invites mistakes. Replace it with Restart the PC, not into Neo. Make the boot menu like GRUB, not only keys (those can stay)."* Done:

| What | Before | Now |
| --- | --- | --- |
| Neo loader's start menu (installed Neo, Secure Boot stick) | lines 1 to 4, only number keys | a frame with the entries and a **light bar** on the chosen one; **Up, Down, Home, End** move it, **Enter** starts it, **1 to 6** still start an entry at once |
| Count and default | 10 s, any key stops it | the same; the line under the frame says which entry starts and in how many seconds, and *Count stopped* after a key |
| Entries | Neo, text only, self-test, Windows | Neo, text only, self-test, **Neo with restarts through the BIOS** (as GRUB's 4th entry), Windows (when it is on the disk), **UEFI firmware settings (BIOS)** (as GRUB's `fwsetup`, when the firmware offers it) |
| Neo menu › Neo | *Restart into Windows* | **Restart the PC (through the BIOS)**: `RESTART FULL`, no warm jump into Neo; the PC comes to the start menu, where Windows is one entry. `DUALBOOT WINDOWS` stays in Neo DOS for those who want it |

Inspired by: GRUB 2 menu (GNU, 2009), rEFInd (Roderick W. Smith, 2012), Amiga Early Startup Control (Kickstart 2.0, 1990). Serbian angle: the hint line under the frame is in English and Serbian. Code: `loader/src/main.rs`, `user/display/src/main.rs`; test: `scripts/test-usb-x86_64.sh` (Down, Down, Enter picks the self-test). Real PC: [REAL-PC-TEST.md](REAL-PC-TEST.md) 4at.

## The start menu in the Neo look (step 806, 16 December 2026)

The owner, 16 December 2026: *"Can it look a bit nicer than GRUB, a visually nicer menu in Neo style?"*

![The start menu in the Neo look](img/start-menu-neo-look.png)

| What | Step 757 (classic) | Step 806 (Neo look, the default) |
| --- | --- | --- |
| Screen | the firmware's text screen, black | drawn by the loader: a night-blue gradient (the logo's colours) |
| Top | one yellow line | **Dijana's logo** (variant C, the boot screen's), *Neo Boing Platinum OS*, *start menu · meni za start* |
| Entries | a frame, English only | a **rounded panel** with a platinum edge; each entry in **English** and under it in **Serbian**; a **number badge** (the key that starts it) |
| Chosen entry | reverse colours | a **blue rounded bar** with **Dijana's red scarf dot** |
| Default | *(default)* | *default · podrazumevano* in her coat's colour |
| Count | *... starts in 10 s.* | a **bar that empties** with a red dot at its end, *Starts in 7 s · Kreće za 7 s* |
| Keys | arrows, Home, End, Enter, 1 to 9 | the same, plus **C** (or **K**, *klasičan*) for the classic menu |

- **C or K** switches between the two looks on the same entry and remembers the choice in the firmware (UEFI variable `NeoStartMenu`, Neo's own vendor GUID `B0C8A6E2-6E65-4F00-8A1B-4E424F534D4E`); nothing on any disk is written.
- From Neo: `DUALBOOT MENU` says which look is set; `DUALBOOT MENU NEO`, `CLASSIC` or `SWITCH` change it (Serbian words: `MENI NEO`, `KLASICNI`, `PREBACI`). Menu bar › Neo › *Start menu look (Neo / classic)* runs `DUALBOOT MENU SWITCH`.
- The classic menu shows by itself when the firmware gives no screen that can be drawn on (no GOP frame buffer, or smaller than 640 x 480). The Neo look draws in the mode the firmware is in (2x on 1920 x 1080 and up), and Fortress still sets Full HD after it.
- The tests are unchanged: with `\boot\default.txt` the menu is plain lines and nothing waits.
- AMD64 first: the loader is a UEFI x86_64 program; on ARM, `DUALBOOT MENU` answers that UEFI boot settings come later.
- The stick's own GRUB menu (normal ISO, Secure Boot off) stays as it is: it waits 1 second only.

Inspired by: rEFInd (Roderick W. Smith, UEFI, 2012), Haiku boot menu (2009), Apple Startup Manager (Intel Macs, 2006), GRUB 2 gfxmenu themes (2009), AmigaOS Early Startup Control (Kickstart 2.0, 1990), Plymouth (Linux, 2008). Serbian angle: every entry has its Serbian line, and **K** (*klasičan*) works beside C. Code: `loader/src/look.rs` (new), `loader/src/main.rs`, `fortress/src/efi.rs` (`start_menu`), `fortress/src/syscall.rs` (call 37 `menu`), `user/neodos/src/install.rs` (`DUALBOOT MENU`), `user/display/src/main.rs` (menu item).

## From OS-9 (added 29 November 2026)

**OS-9** from Microware (with Motorola, for the 6809, 1979; OS-9/68000 from 1983) is a small real-time, multitasking system with Unix-like commands. It ran on the Tandy Color Computer (OS-9 Level II, 1986), in factories and in Philips CD-i players (1991), and lives on in the open NitrOS-9. Its best ideas are about **modules** and **processes**, and they fit NBPOS without a new program. Credits are given as fairly as we can; where a detail still needs checking, the line says so.

| # | Where in NBPOS | What it gains | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| X12 | **Modules checked before use: the driver check** | Every driver, library and program part is a module with a header (name, type, version, size) and a check sum, and in Neo also a signature. Nothing is loaded until the check passes; a damaged or changed module is refused with a message in words. The hardware check in the Installer ([INSTALLER.md](INSTALLER.md)) uses the headers to say which driver fits which device before anything is installed | OS-9 memory modules with a header and CRC, checked by the kernel before use (Microware, 1979) | Linux signed kernel modules (2012), Windows driver signing |
| X13 | **One copy, many users: shared modules** | A module that several programs use (a Datatype, a Neo Kit class, a Neo BASIC extension pack) is in memory once; each program *links* to it, and it is freed when the last one *unlinks*. Caretaker gets a **Modules** tab: name, version, how many programs use it, memory. Neo DOS gets `MDIR` | OS-9 re-entrant shared modules with link counts, `link`, `unlink`, `mdir` (Microware, 1979) | Shared libraries (`.so`, `.dll`); AmigaOS libraries with open counts (1985) |
| X14 | **Named shared data between tiles and programs** | Besides messages (SymbOS idea S1 in [THEMES.md](THEMES.md)), two tasks can share a **named data module**: `WEATHER.DATA` is written by the Weather tile and read by the Clock tile and the Bar, without copying. Lock decides who may read or write it; small notices still go as messages, big data in the named module | OS-9 data modules found by name (Microware, 1979, details to be checked) | POSIX named shared memory (`shm_open`, 1993), BeOS areas (1995) |
| X15 | **Tasks in groups** | Caretaker and Neo DOS `TASKS` show tasks in three groups, **System**, **Yours** and **Background**, with owner, group and priority from each task's description; you see at once what is yours to stop and what belongs to the system. Neo DOS `PROCS` is another name for `TASKS`, for OS-9 and Unix habits | OS-9 process descriptors with owner (group.user) and priority, and the `procs` command (Microware, 1979) | Unix process groups and `ps` (1970s), Windows Task Manager groups (Windows 10, 2015) |
| X16 | **Fair turns for waiting tasks** | A task that waits long for its turn slowly gains priority until it runs, so a background job never starves; sound in Gramophone Production keeps a real-time priority that nothing else may take | OS-9 priority aging in the scheduler (Microware, details to be checked) | Linux CFS (2007) fairness; Haiku real-time sound threads |

### Coding steps for the OS-9 ideas

After step 269 ([THEMES.md](THEMES.md)):

| Step | Work |
| --- | --- |
| 270 | Module header, check sum and signature for drivers, libraries and program parts; the refusal message; the Installer's hardware check reads the headers (X12) |
| 271 | Shared modules with link counts, Caretaker *Modules* tab, Neo DOS `MDIR` (X13) |
| 272 | Named data modules between tasks with Lock rules; the Weather, Clock and Bar example (X14) |
| 273 | Task groups System, Yours, Background in Caretaker and `TASKS`/`PROCS`; priority aging and the sound exception (X15, X16) **First part coded (17 December 2026), REAL-PC-TEST 4by.** |

About **6 person-months**: module check and signatures 2, shared modules 1.5, named data 1, groups and aging 1.5.

## Your part of the computer: settings in ENV:, kept and taken back (added 29 November 2026)

The question behind this section: *if the system is stable, protected and cannot be changed by programs, then what is really yours is your documents and your settings, so should the settings not be kept and backed up much better?* Yes. NBPOS makes that the rule.

**Three layers, and only two are yours:**

1. **The system** (`SYS:`) is one signed, read-only image. Renewal replaces it whole (A/B), so nothing a program does can damage it, and it never needs a backup: a fresh copy is always one download away.
2. **Your documents** (`HOME:`) are kept by Time Traveller and Chronos, as today.
3. **Your settings** are `ENV:`. Every program, and the system's own Settings, writes its settings **only** there, never into `SYS:`. Caches and thumbnails go to `T:` and are never backed up, because they can always be made again.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| X17 | **ENV: with versions and a backup** | `ENV:` is the live copy in memory, `ENVARC:` the kept copy on disk, the Amiga way: *Use* changes `ENV:` only (gone at restart), *Save* writes both. New in NBPOS: every program gets **its own isolated folder** (`ENV:Quill/`, `ENV:Letter/`), and Lock lets a program see only its own; every *Save* keeps a **version**, the **last 10** per program, so Settings › *History* shows *Quill, yesterday 18:40, font changed* and takes it back with one click; Neo DOS `ENV HISTORY Quill` and `ENV RESTORE Quill 3` do the same. **Renewal never touches `ENVARC:`**, so a new system starts with all your settings; a setting the new version no longer understands is kept aside, not deleted. **Time Traveller backs up `ENVARC:` first**, small and often, and an optional **Syncthing** folder carries it to your other NBPOS computers (per program, your choice, encrypted, no cloud account). *Export my settings* makes one file you can carry on a stick | AmigaOS `ENV:` and `ENVARC:` with *Use* and *Save* (AmigaOS 2.0, 1990; `ENV:` already in AmigaOS 1.3, detail to be checked); NixOS generations you can boot back to (Eelco Dolstra, Nix 2003, NixOS 2006) | Fedora Silverblue with OSTree (2018), macOS Time Machine for preferences, Windows roaming profiles |

**In the ISO since steps 134 to 136 (29 November 2026):** the first piece, in Neo DOS: `SETENV` (Use) and `SETENV SAVE` (Save), `GETENV`, `UNSETENV`, `ENV`, `ENVARC`; `ENVARC:` is `DH0:envarc/`, loaded into `ENV:` at every start, and protected from `DELETE`, `RENAME` and `MOVE` unless you add `FORCE` ([NEO-DOS.md](NEO-DOS.md)).

How this changes the work: a program that writes outside its `ENV:` folder (or into `SYS:`) is refused by Lock with a plain message, and Treasury marks such programs. Linux box programs get the same through their own `ENV:LinuxBox/<program>/` folder mapped to their `~/.config`.

## AutoTune: the system tunes itself to your computer (added 29 November 2026)

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| X18 | **AutoTune** | Three steps, each one optional and each one reversible. **1. The right build at install:** Treasury and Renewal carry Neo programs built for several processor levels (x86-64-v2, v3 with AVX2, v4 with AVX-512; ARMv8.0 and ARMv8.2 for the Raspberry Pi 5) and install the one this processor has; Neo libraries also choose the fastest code path while running (runtime CPU feature detection), so one image runs on an old PC and is fast on the Zen 2 reference. **2. Learning from use:** after about **24 hours of real use**, the profile of what you actually run (counted on this computer only, never sent) is used to rebuild the busiest Neo programs with profile-guided optimisation (PGO) in the background, on mains power, when the computer is idle; the new build is checked, signed with this computer's own key and kept beside the original, and Settings › *This computer* › *AutoTune* shows what got faster and can go back. **3. The graphics card helps:** thumbnails, picture scaling, video decoding and the Album and Reader previews go to GPU compute (Vulkan compute, VA-API) when the card can do it, on the Arc B580 and on the Pi 5's VideoCore | Apple Rosetta 2 ahead-of-time translation, done once at install (macOS 11, 2020); Android ART profile-guided compilation from real use (Android 7, 2016) | Gentoo builds for the local CPU (2002), Clear Linux function multi-versioning (2015), glibc hwcaps (2020) |

The signed, reproducible build from Treasury always stays the reference: AutoTune never replaces it, and *Safe start* in the boot menu (X2) uses only the original builds.

## Amithlon and Umilator: proof that the plan is sound (added 29 November 2026)

**Amithlon** (Haage & Partner, 2002, by Bernie Meyer) ran AmigaOS 3.9 on ordinary PCs: a small, cut-down Linux kernel did only the hardware (disk, network, graphics, sound) and the Amiga system ran **above it** as the real operating system, faster than any Amiga of its day. **Umilator** (early 2000s, details to be checked) did a similar thing: a Linux base that started straight into an Amiga system, so the user never saw Linux. Both showed that a classic, small, friendly system can live on PC hardware by **borrowing Linux's drivers without becoming a Linux desktop**.

That is exactly the NBPOS design: Fortress, the Neo services and Neo Kit are the operating system; Linux is only a **hardware layer** (driver domains) and the Linux box for ready-made programs. NBPOS is a **native OS above a Linux HAL, not a desktop inside Linux**. What NBPOS adds to the old lesson: the Linux part is isolated (it cannot reach your files or the system), and the long-term plan moves drivers into native Fortress components one by one. Amithlon ended over licensing of the Amiga system, not over technology; NBPOS is GPLv3 from the first line, so it cannot end that way. See also [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md).

### Coding steps for ENV: and AutoTune

After step 276 ([NEO-DOS.md](NEO-DOS.md)):

| Step | Work |
| --- | --- |
| 277 | `ENV:` and `ENVARC:` with *Use* and *Save*, one isolated folder per program under Lock, Linux box `~/.config` mapped into `ENV:LinuxBox/` |
| 278 | Ten versions per program, Settings › *History* and `ENV HISTORY`/`ENV RESTORE`, Time Traveller backs up `ENVARC:` first, optional Syncthing per program, *Export my settings*; Renewal leaves `ENVARC:` alone |

Steps 279 and 280 are the Renewal window ([INSTALLER.md](INSTALLER.md)), then:

| Step | Work |
| --- | --- |
| 281 | AutoTune 1: builds for several processor levels in Treasury and Renewal, the installer picks one; runtime CPU feature detection in Neo libraries |
| 282 | AutoTune 2 and 3: local use profile, PGO rebuild in the background with this computer's key and a way back; GPU compute for thumbnails, scaling and video |

About **8 person-months**: `ENV:` with isolation 1.5, versions, history and backup 2, AutoTune builds and detection 1.5, PGO rebuild and GPU compute 3. Amithlon and Umilator were a design note; since 25 December 2026 the *Amithlon start* is step **1399** (1.2) in [ROADMAP-1.0.md](ROADMAP-1.0.md).


## I/O for modern hardware (added 29 November 2026)

A computer of today is not slow at computing; it is slow at **waiting**: for the disk, for memory far away, for copies from one buffer to the next. An NVMe disk answers in about 10 microseconds and can take a million requests a second, a graphics card has gigabytes of its own memory, a Threadripper has many cores and memory in several places. NBPOS is a microkernel, so every request is a message between services; done the old way (one request, one copy, one wait) that would waste most of the hardware. The rule here: **no copy that is not needed, no wait that is not needed, no lock between processors where a ring will do**. All of it is **[1.0]**: software only, on the x86_64 and ARM computers of today.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| X19 | **I/O for modern hardware** | **Processor:** the NVMe driver gives each core its **own submission and completion queue** and the disk writes straight into the program's memory by **DMA** (the kernel only checks the IOMMU mapping, no copy in between); programs hand in requests through **shared rings, in the io_uring way**: many requests at once, answers when they are ready, no system call per request; rings between services are **lock-free** (one writer, one reader, the `neo-ring` crate already in the tree). **Memory:** the file cache uses **huge pages** (2 MiB, on x86_64 and ARM), so the processor's page tables cover gigabytes with few entries; memory is given **near the core that uses it** (NUMA, from the ACPI SRAT table; the Threadripper PRO has several memory controllers, the Pi 5 one); the framebuffer is already **write-combining** (step 125). **Graphics card:** with a native Xe driver, the disk can fill the **Arc B580's memory directly through its BAR (Resizable BAR, PCIe peer to peer)**, so a big picture or video goes from NVMe to the card without passing through main memory; thumbnails live in **one shared-memory cache** that Cabinet, Album and the Desk all read, made once. **Disk:** **NVMe namespaces** can keep the system, your documents and scratch space apart on one disk; **zstd** compression in the file system layer (fast level, off for files that are already compressed); **readahead by kind of file**: a video is read far ahead in a straight line, a database by pages, a program's own file in the order it was read last time (*learned at start*) | Plan 9 (Bell Labs, 1992): everything a message on one protocol, kept small; BeOS (Be Inc., 1995): media as streams with buffers handed over, not copied, and threads everywhere; io_uring (Jens Axboe, Linux 5.1, 2019): shared submission and completion rings | SPDK (Intel, 2015) and NVMe multi-queue in Linux (blk-mq, 2013); DirectStorage (Microsoft, 2020) and GPUDirect Storage (NVIDIA, 2019); ZFS ARC and Btrfs zstd (2017); Windows SuperFetch (2007) |

What this means for the steps already made: the job queue per processor (step 124) and the per-CPU block (step 126) are the base for per-core NVMe queues; write-combining (step 125) is the first piece for graphics. **The GPU part needs a native Xe driver** for Intel Arc (and later AMD), so until then a picture goes through main memory and nothing changes for the user except speed. Every part has a plain fallback: no IOMMU means bounce buffers, no NUMA table means one node, no Resizable BAR means copies; Caretaker shows which path is used (*Disk: NVMe, 24 queues, DMA direct*).

### Coding steps for I/O

After step 297 ([GAMES.md](GAMES.md)):

| Step | Work |
| --- | --- |
| 298 | NVMe driver in Fortress: a submission and completion queue per core, MSI-X per queue, DMA into program memory through the IOMMU (VT-d, AMD-Vi, SMMU), bounce buffers without one |
| 299 | Neo I/O rings: shared submission and completion rings for programs and services (io_uring style), many requests in one go, waits only when asked; built on `neo-ring` |
| 300 | Memory: huge pages for the file cache, NUMA nodes from ACPI SRAT, memory given near the core that asks, Caretaker shows it |
| 301 | Disk: NVMe namespaces as separate volumes, zstd in the file system layer, readahead profiles by kind of file and *learned at start* |
| 302 | Graphics: a shared-memory thumbnail cache for Cabinet, Album and the Desk; with the native Xe driver, NVMe to Arc B580 memory through Resizable BAR (peer to peer), with copies as the fallback |
| 303 | Measuring: `IOSTAT` in Neo DOS and a Caretaker page (queues, depth, MB/s, which path), tests in CI with QEMU NVMe, help, demo and video |

About **14 person-months**: NVMe queues and IOMMU 4, I/O rings 2.5, huge pages and NUMA 2, namespaces, zstd and readahead 2, GPU P2P and thumbnail cache 2.5 (the native Xe driver itself is counted with the graphics work), measuring and docs 1.

See also [AMIGA.md](AMIGA.md), [THEMES.md](THEMES.md), [TASKS.md](TASKS.md), [PLAN9.md](PLAN9.md), [BEOS-HAIKU.md](BEOS-HAIKU.md), [MORPHOS.md](MORPHOS.md), [INSTALLER.md](INSTALLER.md), [FEATURES.md](FEATURES.md).
