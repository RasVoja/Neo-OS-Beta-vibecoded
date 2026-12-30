# AmigaOS feature set on Neo

**English** · [Srpski](AMIGA.sr.md) · Plan, 18 November 2026

Neo takes ideas from AmigaOS: a fast shell with `LoadDesk`, a desktop of drawers and icons, the Directory Opus style of file management, and the ability to run classic Amiga software. This page lists the open projects we plan to use, what each one costs, and what its licence lets us do.

## The rule for licences

Neo is GPLv3-or-later. Projects under the AROS Public License (APL 1.1, based on the MPL 1.1) or under GPL-2.0-only cannot be merged into Neo's own code. They can still ship **as separate programs** on Neo, because a program running on an OS is not combined with it. So we keep each of them as its own program, in its own folder, under its own licence. GPL-2.0-or-later and BSD code can be merged directly.

## Items

| # | Item | Licence (checked 18 Nov 2026) | What Neo gets | Estimate (pm = person-months) |
| --- | --- | --- | --- | --- |
| A1 | **AmigaOS API layer** from AROS (exec, dos, intuition, graphics, icon, workbench libraries) hosted on Neo, the way AROS runs hosted on Linux | APL 1.1, separate program | Amiga programs rebuilt from source run on Neo natively. This is what A3 to A7 need, and it is the main cost | 60 pm |
| A2 | **AROS Shell and C: commands** behind Neo DOS | APL 1.1, separate programs | Real AmigaDOS commands (`List`, `Copy`, `Assign`, scripts) next to Neo DOS's own; Neo DOS 0.3 already has the line editor and history | 8 pm |
| A3 | **MUI programs, through Zune** | Zune: APL 1.1 (part of AROS). MUI itself: closed freeware | Zune implements the MUI interface, so MUI programs rebuilt from source run natively on Neo. Original 68k MUI programs run with real MUI inside FS-UAE (A8). Shipping MUI itself natively would need a licence from its authors; we will ask | 12 pm |
| A4 | **AROS Wanderer** as an optional "classic desk" mode | APL 1.1, separate program | Drawers, icons and a backdrop, the Workbench way, started with `LoadWB`; the Neo desk stays the default | 10 pm |
| A5 | **Directory Opus 5** ("dopus5allamigas", actively maintained in 2026) | APL 1.1, separate program | The original file manager for those who want it; Cabinet Pro, Neo's own file manager, keeps borrowing its ideas | 10 pm |
| A6 | **Galileo** | GPL-2.0 fork of DOpus 5 (repository also carries GPLv3 text) | Evaluate only: it overlaps A5. We take fixes and ideas, not a second port | 2 pm |
| A7 | **Scalos** | BSD / GPL-2.0 / LGPL-2.0 (sources differ, to be settled per file); inactive since 2023 | A second classic desk next to Wanderer, with Scalos's icon handling and plugins, ported on top of A1 | 8 pm |
| A8 | **FS-UAE** in Arcade | GPL-2.0-or-later, can be merged | Runs unmodified classic Amiga software and games (needs Kickstart ROMs from the user, or AROS ROM) | 6 pm |
| A9 | **Janus-UAE** coherent mode | GPL-2.0, separate program | Amiga windows appear as ordinary windows on the Neo desk instead of inside one emulator screen | 10 pm |

**Total:** about 126 pm, about 20 000 hours. About 20 pm of it overlaps with work the specification already counts (Neo DOS 8j, Cabinet Pro 8k, Arcade), so the net addition is about **106 pm**, about 2% on top of the 5 350 pm estimate.

## Inherited from the Amiga, in Neo's own code

Not every Amiga idea needs AROS. Some go straight into NBPOS's own desk.

| # | Item | Licence | What Neo gets | Estimate |
| --- | --- | --- | --- | --- |
| A10 | **Screen drag** [done in steps 128 and 129, 29 November 2026: the screen box, pulling the title bar down, the depth box, Win+M and Win+N, the slide into the Bar; touch and the Pro widget screen still to come], added 28 November 2026 | Neo's own code, GPLv3-or-later | Pull the title bar of a full-screen program down and the desk, or the program behind it, shows underneath; let go and it stays there, as on the Amiga. A depth button, Super+M for the next screen, three fingers down on touch. Also an optional Windows-style slide: windows slide into the Bar when they minimise and back out when they open. In the Pro mode (advanced settings) the widgets can also live on a screen of their own behind the programs, reached with the same gesture; see [FEATURES.md](FEATURES.md). Demo: [screen drag](html/en/demo/neo-screen-drag.html) | 2 pm, counted with the compositor |
| A11 | **Guru Meditation and the Grim Reaper** [first part done 2 December 2026: the box in Neo DOS, `GURU`, the Guru number in the kernel; the window on the desk is steps 490 to 494], added 2 December 2026 | Neo's own code, GPLv3-or-later | When a program does something it may not, only that program is stopped and the **Grim Reaper** box says which program, why, where, and its **Guru Meditation** number (`#0000000D.00401234`: what went wrong, then where). Neo DOS carries on; `GURU` shows the last report again, `GURU AGAIN` runs the program again, `GURU OFF` keeps the next ones to one line. If the kernel itself has to stop, a calm framed *Software Failure* box with the number (bit 31 set, a dead end, as on the Amiga) comes after the real reason. As informative as the AmigaOS 4 Grim Reaper, but calmer than both: no red, no blinking border, nothing that grabs the keyboard. Inspired by: Guru Meditation (AmigaOS 1.x, Commodore, 1985), Grim Reaper crash requester (AmigaOS 4.0, Hyperion Entertainment, 2006) | 0.4 pm done; about 4 pm planned (steps 490 to 494) |

**How NBPOS does it.** The Amiga had real layered screens: each program could open a screen with its own resolution and colours, and the video chip switched mode line by line, so two screens could be seen at once. A modern graphics card sends one picture, so NBPOS has no layered video modes. A full-screen program is one surface in the compositor. When you drag its title bar, the compositor only moves that surface and draws what is under it (the desk or the next program); the program redraws nothing. A program may keep its own resolution, for example 640 × 400 for old software, and the compositor scales it, so it still looks like its own screen. The effect is the same, without the hardware trick. It comes after the compositor step "a buffer per window", and needs no Neo hardware: an ordinary PC or a Raspberry Pi 5 is enough. A video follows once it is in the code.

## Order

1. **With M2:** A8 FS-UAE in Arcade, and A2 shell commands. They are cheap and visible.
2. **After M3:** A1 the API layer, then A3 Zune, A4 Wanderer and A5 Directory Opus on top of it.
3. **Then:** A7 Scalos and A9 Janus-UAE coherent mode; A6 Galileo stays an evaluation.

The API layer waits until Neo runs on Genode and seL4 (decision 0001), so that it is written once, for the final kernel.

**Queue of 25 December 2026** (owner: *"Put in only Scalos and the AROS API; Zune, Wanderer and DOpus can wait"*): A1 (1003) and A7 Scalos (1009) are in the coding queue after round 44 and the System 7 check (1014); A1 is built for real after Genode, Scalos on top of it. A2 to A6, A8 and A9 stay in the plan for later. See ROADMAP-1.0, *the order after the 2.5D Room*.

## Sources

- Directory Opus 5, APL 1.1: [THIRD_PARTY_NOTICES](https://raw.githubusercontent.com/BlitterStudio/dopus5/master/THIRD_PARTY_NOTICES.md), [Generation Amiga, April 2026](https://www.generationamiga.com/2026/04/22/the-return-of-directory-opus-amigas-legendary-file-manager-gets-new-life/)
- Galileo: [github.com/Hagbard-Celin/galileo](https://github.com/Hagbard-Celin/galileo)
- Scalos: [Wikipedia](https://en.wikipedia.org/wiki/Scalos), [SourceForge](https://sourceforge.net/projects/scalos/)
- Janus-UAE: [SourceForge](https://sourceforge.net/projects/janus-uae/)
- FS-UAE: [fs-uae.net](https://next.fs-uae.net/download/source)

Steps (23 December 2026): A1 to A9 are steps **1003 to 1011** in 1.0 (A1 1003, A2 1004, A3 1005, A4 1006, A5 1007, A6 1008, A7 1009, A8 1010, A9 1011), [ROADMAP-1.0.md](ROADMAP-1.0.md). A10 and A11 keep their steps (128, 129, 490 to 494).
