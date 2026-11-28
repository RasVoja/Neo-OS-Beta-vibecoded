# Advanced features: deeper ideas, some of them for 2.0

**English** · [Srpski](ADVANCED.sr.md) · Plan, 28 November 2026.

These eleven ideas came up in the discussion and are harder than most of the plan: some go deep into the start of the system, some need a lot of compatibility work. All are **[lite]** (software only, on ordinary x86_64 and ARM computers, no Neo hardware needed). X1 is **2.0 material**; the others can come before 1.0 if time allows. Where a part already exists in the plan, the row says so and only the new part is counted.

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| X1 | **AxRT: AROS programs as Neo programs** (2.0) | AROS and AmigaOS programs **rebuilt from source** with the AxRT runtime run on Neo as ordinary programs, with no emulator: they open Neo windows and see Neo volumes. It is a faster road to the AmigaOS API layer (A1 in [AMIGA.md](AMIGA.md)); old 68k programs without source still run in FS-UAE (A8). AxRT is under the AROS Public License, so it ships as a separate program | AxRT, the AROS runtime for Linux (around 2019-2020; author and year to be checked); AROS hosted on Linux (1990s on) | Wine runs Windows programs without an emulator; Darling for macOS programs |
| X2 | **Boot menu by holding a key** | Hold **Esc** (or both mouse buttons, the Amiga way, or a long press on touch) while the Neo splash shows: a menu with the start device, the previous system (A or B), **Safe start** (no start items, default theme, 1920x1080), **Show every line** (verbose start), **Start as last time it worked** and the Startup Editor (X3) | Amiga Early Startup Control, both mouse buttons at power-on (Kickstart 2.0, 1990); Mac Startup Manager, hold Option (Mac OS X era) | Windows F8 safe mode (Windows 95, 1995), GRUB menu with Shift |
| X3 | **Neo Startup Editor** | The start of the system stays one readable text file, `S:Startup-Sequence`, plus `S:User-Startup` for the user's own lines. The editor shows each line as a row: what it mounts, which service or program it starts, **how many seconds it costs**, a switch to turn it off, *Start later* (after the desk is up) and drag to reorder. Every change is kept, so the boot menu can go back to the last start that worked | AmigaOS `S:Startup-Sequence` (1985), `User-Startup` and `WBStartup` (AmigaOS 2.0, 1990) | Windows msconfig (1998) and the Task Manager *Startup* tab (2012), `systemd-analyze` (2010), macOS Login Items |
| X4 | **Stack & Tile** | Drag a window's tab onto another window and they become one window with two tabs (**Stack**); hold Super and push two windows together by an edge and they move and resize as one (**Tile**); a group can be saved with a Project. No tiling window manager needed, and nothing changes for those who never use it. Specified as H3 in [BEOS-HAIKU.md](BEOS-HAIKU.md); this step codes it | Haiku Stack & Tile (Haiku, 2010s; it began as a student project, detail to be checked); BeOS sliding window tabs (1990s) | Windows Snap (2009) and Snap Layouts (2021), macOS window tabs (2016), Fluxbox tabs |
| X5 | **System font rendering** | One font service for every Neo program and for the Linux box: smoothing (grey or subpixel), hinting (none, slight, full), a slight darkening for thin strokes, per screen and per scale, set once in Settings › Fonts. Serbian is done right: with the Serbian language set, italic Cyrillic б, г, д, п, т take their Serbian forms (OpenType `locl`) | FreeType (1996) and HarfBuzz (2000s); Amiga outline fonts through `bullet.library` (AmigaOS 2.04, 1991); the MorphOS font engine (detail to be checked) | Windows ClearType (2000), macOS font smoothing |
| X6 | **A screen of its own for a program** | A program can ask for its **own screen** (its own resolution, colours and refresh) instead of a window on the shared desk: Arcade, FilmCraft's full-screen preview, games, a presentation. Screen drag (A10 in [AMIGA.md](AMIGA.md)) pulls it down to show the desk behind; Super+M goes to the next screen | Amiga custom screens in Intuition (AmigaOS 1.0, 1985), kept by MorphOS | macOS full-screen spaces (2011), virtual desktops in X11 window managers |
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
| 233 | AxRT as a separate program; three AROS programs rebuilt and running in Neo windows (2.0) |
| 234 | Boot menu: hold-key check in the splash, safe start, verbose start, the previous system, *last time it worked* |
| 235 | Neo Startup Editor: `S:Startup-Sequence` and `S:User-Startup`, seconds per line, on and off, start later, history |
| 236 | Stack & Tile in the compositor and Neo Kit, groups saved with Projects |
| 237 | Font service: FreeType and HarfBuzz settings for Neo Kit and the Linux box, Serbian `locl` forms |
| 238 | A screen of its own: the screen request in Neo Kit, used by Arcade and FilmCraft, with screen drag |
| 239 | Scripting bridge: `ADDRESS` in Neo DOS, Lua binding to Lux ports, Lock prompt |
| 240 | *Watch me* recorder for Lux scripts |
| 241 | Network printing: IPP Everywhere and AirPrint discovery, `PRT:` icons, sharing a USB printer, class queue |
| 242 | Union folders in Cabinet Pro (stack badge, *Show layers*) and the per-program view in Lock |
| 243 | Neo network disk: discovery on the home network, `p9fs` mounts as disk icons, SMB fallback |
| 244 | Neo Starter Pack: the first-start questions, packs from Treasury, motto or koan |

About **22 person-months** of new work: AxRT 6, boot menu 1, Startup Editor 1.5, Stack & Tile 2, fonts 1.5, own screens 1.5, scripting bridge and Watch me 3, network printing 2, union view 1, network disk 1, Starter Pack 1.5. The union mounts, the per-program view and `p9fs` themselves stay counted in [PLAN9.md](PLAN9.md).

**Unique feature 21** ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)): a start of the system you can read, edit and take back.

See also [AMIGA.md](AMIGA.md), [PLAN9.md](PLAN9.md), [BEOS-HAIKU.md](BEOS-HAIKU.md), [MORPHOS.md](MORPHOS.md), [INSTALLER.md](INSTALLER.md), [FEATURES.md](FEATURES.md).
