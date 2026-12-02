# Atari: power for the people

**English** · [Srpski](ATARI.sr.md) · Plan, 29 November 2026.

Until now NBPOS took almost nothing from Atari. That is unfair to the company that started home video games and then, in 1985, sold a 68000 computer with a mouse, a GEM desktop and built-in MIDI for a fraction of the price of a Mac or an Amiga. This page lists what is worth taking from the Atari ST, STE, TT030 and Falcon030, from TOS and GEM, from FreeMiNT and XaAES, and from Calamus. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

Credits are given as fairly as we can. Where a detail still needs checking, the line says so; corrections are welcome as issues. NBPOS borrows ideas and behaviour, not code or artwork: the GEM and MiNT Looks are drawn again from scratch, and no Atari ROM ships with NBPOS.

## A short history

| Year | Machine or software | Why it matters |
| --- | --- | --- |
| 1985 | **Atari 520ST** (Atari Corp., Jack Tramiel) with TOS and **GEM** (Digital Research) | A 68000, 512 KB, a mouse and a windowed desktop for about USD 800 with a monochrome monitor (prices to be checked). The slogan was **"Power Without the Price"**. MIDI ports were built in |
| 1986 | **1040ST** | Among the first computers with 1 MB of memory for under USD 1 000 (detail to be checked) |
| 1987 | **Calamus** (DMC GmbH) | Desktop publishing on the ST; the computer itself rasterised pages for the cheap Atari SLM804 laser printer (detail to be checked) |
| 1989 | **STE**; **Cubase** (Steinberg) on the ST | DMA sound, blitter, a bigger palette; the ST becomes the standard in music studios, with Notator (C-Lab, 1988, later Logic) |
| 1990 | **TT030**; **MiNT** ("MiNT is Not TOS", Eric Smith, first release May 1990) | A 68030 workstation; MiNT brings Unix-style multitasking to TOS |
| 1992 | **Falcon030** | A 68030 with a Motorola **DSP56001** for real-time audio and flexible video modes (Videl) |
| 1993 | **MultiTOS** | Atari adopts MiNT ("MiNT is Now TOS") with a multitasking AES |
| 1995 → today | **XaAES** (Craig Graham, 1995; later Johan Klockars, Henk Robbers, Odd Skancke, Frank Naumann, Alan Hourihane, Helmut Karlowski) | A GEM-compatible AES, now a FreeMiNT kernel module, with skins |
| 1990s → today | **FreeMiNT** (volunteers, GitHub, version 1.19 at the time of writing) | Open source MiNT for ST, TT, Falcon, FireBee, ARAnyM and even the Amiga |
| 2001 → today | **EmuTOS** (GPL) | A free TOS clone. It boots on Atari machines, in Hatari and ARAnyM, and even as a Kickstart replacement on Amiga hardware |
| 1997 → 2018 | **Calamus SL** (invers Software) | Developed for two decades; final versions SL, SLC and LE 2015, last release April 2017; invers closed in March 2018 |

## What worked well

- **The price.** The ST put a mouse, a desktop and a crisp monochrome monitor in front of people who could not afford a Mac. Schools, students, small print shops and musicians got a real tool.
- **Built-in MIDI.** Two DIN sockets on every machine made the ST the studio computer of its time. Nothing to buy, nothing to install: plug in a keyboard and it played.
- **Simple, predictable GEM.** One menu bar at the top, menus that **drop down when the pointer touches them**, windows with a close box, a full box, an info line under the title and a sizer in the corner, desk accessories always one menu away.
- **System in ROM.** TOS was ready in seconds and could not be broken by a bad disk.
- **The `AUTO` folder** ran small programs at start, in order, with no settings file to edit.
- **Program kinds by extension**: `.PRG` (a GEM program), `.TOS` (text, no mouse), **`.TTP` ("TOS Takes Parameters")**, which asked for its parameters in a small dialog before it started. A command line tool could be used from the desk.
- **Install application**: link a program to a file type and to a **function key** (detail confirmed in the EmuDesk guide of EmuTOS).
- **FreeMiNT's `U:` drive**: one unified root in which the system shows itself as folders: `U:\dev`, `U:\pipe`, `U:\proc`, `U:\kern`, and loadable file systems (`ext2.xfs`, `nfs.xfs`) and device drivers (`.xdd`).
- **Iconify.** MultiTOS, N.AES and XaAES windows got an extra gadget that shrinks a window to a small, still working icon window on the desk.
- **Program talk protocols.** The GEM drag and drop protocol (Atari, 1993, through MiNT pipes) and the **AV protocol** (from the Gemini desktop, early 1990s; author and year to be checked) let the desktop and programs tell each other "open this file", "this file has changed", "here is a drop of text".
- **Calamus: everything in a frame.** Text, pictures, lines and raster areas are frames that can be linked, masked and moved without destroying anything; its own vector font format with good kerning, a modular program, a RIP with several screens per page or per frame, stochastic screening, colour separations.
- **Falcon's DSP** turned an ordinary home computer into a hard disk recorder with effects in real time.

## What NBPOS takes (concrete)

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| T1 | **GEM Look and MiNT Look** (already planned) | The Atari looks are already in [THEMES.md](THEMES.md): GEM Look (grey or green desk, GEM windows, Neo GEM font, TOS 2 touches) and MiNT Look (3D objects, colour icons, modern AES frames), steps 322 and 323; Press Desk (step 324) gives Calamus users their workspace. This page adds only the **info line** under the title (T6), which both looks show | Atari TOS with GEM (1985), AES 4.1 (Falcon, 1992), XaAES | See [THEMES.md](THEMES.md) |
| T2 | **Menus that open on touch** (already planned) | Part of the GEM Look (THEMES A3, step 322), an option off by default | GEM drop-down menus (Digital Research, 1985) | See [THEMES.md](THEMES.md) |
| T3 | **Iconify gadget** (already planned) | Part of the MiNT Look (THEMES F2, step 323). This page asks one thing more: the iconified window stays **live** (a clock keeps ticking, a download keeps its bar) | AES 4.1 and MultiTOS iconify (Atari, 1993) | Window Maker miniwindows |
| T4 | **Run with parameters (the TTP way)** | Every command line program in `C:` can be double-clicked on the desk: a small dialog asks for its parameters (with a history and a help line taken from the program's template), then the output opens in a Neo DOS window. Lets beginners use `CONVERT`, `MIRROR` or `PING` without typing | `.TTP` programs on TOS (1985) | Amiga icon *Tool Types* and the *Execute Command* dialog (1985), RISC OS `*` commands |
| T5 | **Function key launch** | In Cabinet Pro › *Install program*, give any program or document a function key (F1 to F12 with Neo held, so the keys still work in programs) | EmuDesk / TOS desktop *Install application* (TOS 2.0, 1990; detail to be checked) | Windows shortcut keys on links (1995) |
| T6 | **Window file mask** | Cabinet Pro › View › *Show only…*: a mask per window such as `*.PDF` or `Pic#?`, shown in the info line, kept with the folder | TOS desktop *Set file mask* (detail to be checked) | AmigaDOS patterns `#?` (1985), Directory Opus filters |
| T7 | **Open drag and drop, and program talk** | A written, public Neo Kit protocol for drag and drop in which the receiver lists what it can take (text, picture, file, link) and the sender offers the best one, plus short desk messages: *open this*, *this file changed, reload*, *show this folder*. Third-party programs and the Linux box get the same rules through the Exec-N message ports. Documented for developers in two languages | GEM drag and drop protocol (Atari, 1993); AV protocol (Gemini desktop, Atari, early 1990s; to be checked) | XDND (X11, 1998), macOS Pasteboard, Wayland data devices |
| T8 | **Arcade Atari box** | One guided setup in Arcade: **Hatari** (GPL) with the free **EmuTOS** as the default ROM, so it works at once with no copyrighted file; the user's own TOS ROM optional. Models ST, STE, TT and Falcon; a host folder as a GEMDOS hard disk (`C:`); a ready **FreeMiNT + XaAES** set-up with **ARAnyM** for a modern Atari desktop; Atari 2600, 7800, 8-bit and Jaguar through the existing RetroArch and MAME cores. Saved as one Arcade box with a cover | Hatari (Thomas Huth and others, 2001 to today), EmuTOS (2001 to today), ARAnyM (2000s), the uploaded Hatari for MiNT build (2012) | Amiga wizard (MorphOS page, M2), STeem |
| T9 | **Page mode in Quill (DTP)** | Quill (SR: *Pero*) gets a fourth mode, *Page*: everything on the page is a frame (text, picture, line, colour area); text frames link so text flows from one to the next; master pages; guides and rulers in mm, pt or cicero; non-destructive masks on pictures; text runs around frames. No new program, Quill grows ([MORE-IN-EACH.md](MORE-IN-EACH.md) rule). Scribus (GPL) is evaluated as the engine for the PDF/X output; the frame editing is Neo Kit | Calamus (DMC, Atari ST, 1987; Calamus SL, invers Software, 1997 to 2017) | Adobe PageMaker (1985), QuarkXPress (1987), Scribus (2003), Affinity Publisher |
| T10 | **Print room** | Before printing: a preview of the colour separations (C, M, Y, K, spot colours) and of the screen, PDF/X-4 export with ICC profiles, and for cheap printers the computer does the rasterising (Ghostscript and Gutenprint), so a simple laser or inkjet prints like a better one. Shared by Quill, PhotoCraft and Album | Calamus RIP and the Atari SLM804 laser printer driven by the ST (1987; detail to be checked) | CUPS with Gutenprint (2000s), Ghostscript (1988) |
| T11 | **MIDI from the first minute** | Plug a USB MIDI keyboard into NBPOS Lite and it plays at once: Gramophone's Production mode and the tracker see it, a built-in General MIDI synth (FluidSynth with a free sound font) answers if no other program is open, MIDI clock sync between programs, a *MIDI* tile that shows what comes in. Part of the Exec-N `midi.*` ports already planned ([MUSIC.md](MUSIC.md) M6) | Atari ST built-in MIDI ports (1985); Cubase (Steinberg, Atari ST, 1989); Notator (C-Lab, Atari ST, 1988) | Windows GS Wavetable synth (1990s), macOS Audio MIDI Setup |
| T12 | **`U:` in Neo DOS** (a teaching view, later) | `CD U:` shows the system as folders: `U:Tasks` (running programs), `U:Devs` (devices that were found), `U:Pipes`, `U:Kernel` (version, cores, memory), read-only and safe, a living lesson for school. Built on the Plan 9 namespace work ([PLAN9.md](PLAN9.md)); no new step until the namespace is done | FreeMiNT `U:` drive (1990s) | Plan 9 `/proc` (1992), Linux `/proc` and `/sys` |

## Power for the people

Atari's 1985 promise was *Power Without the Price*. NBPOS makes the same promise in today's terms, and it is already in the plan:

- **No new computer needed.** NBPOS Lite targets a Raspberry Pi 5 and AMD Zen 2 or Intel 10th generation PCs, machines many people already have or can buy second hand ([TEST-MACHINES.md](TEST-MACHINES.md)).
- **Nothing to pay, nothing locked.** GPLv3, no accounts, no adverts, no paid tier for the good parts.
- **Real tools for real work** in the box: writing and pages (Quill), pictures (PhotoCraft), video (FilmCraft), music with MIDI from the first minute (T11), a print room that makes a cheap printer good (T10).
- **For schools and clubs.** The Kids' room, the School bench and the Co-op ([KIDS.md](KIDS.md), [TOGETHER.md](TOGETHER.md)).
- **Light looks for small machines.** The GEM Look and the GEOS Look draw without compositor effects.

The project slogan stays *"Ease of look, ease of feel, ease of work, and real fun"*; **"Power for the people"** is used as a line for the Atari pages and the classics promo, credited to Atari's *Power Without the Price* (Atari Corp., 1985).

## The uploaded files

Three files were shared with the project on 29 November 2026; they are references, not part of NBPOS:

- **EmuTOS 1.2.1 for Amiga** (GPL): proves that a clean, free TOS can run on other hardware with the same desktop. It is the reason T8 can work without any copyrighted ROM.
- **Hatari 0.50 for TOS and MiNT** (GPL, 2012, a proof of concept that needs a 68020 and about 24 MB): Hatari's configuration dialog (F12, here F10) is a model for the Arcade box settings.
- **Calamus LE 2015** (invers Software): single-user licence, so NBPOS cannot ship it. Users who own it can run it in the Arcade Atari box (T8); its frame model is the model for T9.

## Demo and video

Planned: a demo page `docs/html/en/demo/neo-atari.html` (SR: `docs/html/sr/demo/neo-atari.html`) with the TTP dialog, the live iconified window, the file mask and the Arcade Atari box, next to the GEM and MiNT tabs of the themes demo, marked "plan, not yet coded", and a short video recorded from it. Both are made at the next milestone, as the render rule says, not with this page.

## Coding steps and estimate

See [MORPHOS.md](MORPHOS.md) for the p.OS, Amithlon and Amiga Anywhere part of the same block. Steps 345 to 350 are the Atari part:

| Step | Work |
| --- | --- |
| 345 | GEM conveniences in Cabinet Pro and Neo DOS: Run with parameters, the TTP dialog for every `C:` program from its template, with history and help line (T4); the function key launch (T5); the window file mask with the info line under the title (T6); the live iconified window (T3) |
| 346 | Open drag and drop and program talk (T7): the protocol in Neo Kit and on Exec-N ports, the developer page in two languages, a test program |
| 347 | Arcade Atari box (T8): Hatari with EmuTOS by default, ST/STE/TT/Falcon models, GEMDOS folder, FreeMiNT + XaAES on ARAnyM, Atari consoles through RetroArch and MAME |
| 348 | Page mode in Quill (T9): frames, linked text, master pages, guides, non-destructive masks, text around frames; uses the Press Desk workspace (step 324) |
| 349 | Print room (T10): separations and screen preview, PDF/X-4 with ICC, rasterising for cheap printers through Ghostscript and Gutenprint, shared by Quill, PhotoCraft and Album |
| 350 | MIDI from the first minute (T11): USB MIDI hot plug, FluidSynth General MIDI fallback, MIDI clock between programs, the MIDI tile |

About **17 person-months**: GEM conveniences 2, drag and drop protocol 2, Arcade Atari box 2.5, Page mode 5.5, Print room 2.5, MIDI 2.5. Each step with a boot test or a screenshot test. T1 to T3 are counted with the looks (steps 322 to 324). T12 (`U:`) waits for the Plan 9 namespace work and has no step of its own yet.

See also [FEATURES.md](FEATURES.md), [THEMES.md](THEMES.md), [GAMES.md](GAMES.md), [MUSIC.md](MUSIC.md), [AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md).
