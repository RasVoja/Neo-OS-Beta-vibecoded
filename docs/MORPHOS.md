# MorphOS: ideas worth taking

**English** · [Srpski](MORPHOS.sr.md) · Plan, 28 November 2026.

**MorphOS** (first public releases from 2000, steady releases from 2002 on PowerPC Macs and Pegasos boards) is the Amiga-style system that kept the Amiga feel and made it fast and modern: the *Ambient* desktop, MUI programs, a quick start and a calm, consistent look. NBPOS already borrows much from the Amiga ([AMIGA.md](AMIGA.md)); this page lists seven everyday conveniences that MorphOS users love. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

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
| 216 | Breadcrumb bar in Cabinet Pro, with drop to move and sibling menus |
| 217 | Gadget menus on every Neo Kit window; the same menu on the title bar |
| 218 | Clips: clipboard history on the Bar, pinning, Keyring exclusion, Kids' room rule |
| 219 | Emulation in a window: windowed mode and pixel-sharp scaling for every Arcade emulator, Neo + Enter |
| 220 | Arcade Amiga wizard: ROM finder (Amiga Forever, AROS ROM), Workbench set-up from the user's disks, WHDLoad folder import, one Arcade box |
| 221 | A disk as a file: `DEVS:Disks/` raw images behind Lock, backup and restore with a named confirmation |

About **9 person-months**: image mounting 1.5, breadcrumbs 0.5, gadget menus 1, Clips 1, emulation in a window 1, the Amiga wizard 2.5, a disk as a file 1.5. Each step with a boot test or a screenshot test.

## Other Amiga roads: p.OS, Amithlon and Amiga Anywhere (added 29 November 2026)

MorphOS was one of several attempts around 2000 to carry the Amiga forward. Three others failed as products but left good ideas. NBPOS takes one concrete thing from each. All three are **[lite]**.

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

See also [ATARI.md](ATARI.md), [FEATURES.md](FEATURES.md), [AMIGA.md](AMIGA.md), [GAMES.md](GAMES.md), [NETWORK-DATA.md](NETWORK-DATA.md).
