# Graphics: Neo RTG, one layer over every graphics card

**English** · [Srpski](GRAPHICS.sr.md) · Plan, 29 November 2026.

> **Scales to GPU abilities, gives always best brighter sharpest display.**

**Where we are today:** the desk is drawn on the framebuffer the boot loader sets up (UEFI GOP or VBE), write-combining, with no acceleration and no native graphics driver ([TEST-MACHINES.md](TEST-MACHINES.md), [REAL-PC-TEST.md](REAL-PC-TEST.md)). The ISO asks for 1920 x 1080 at 32 bits. This page plans what comes next. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

## The idea, after Amiga RTG

On the Amiga, a graphics card from any maker worked with every program because of **RTG** (ReTargetable Graphics): CyberGraphX and Picasso96 put one layer between programs and the card. The card's small driver only said what the card could do (modes, colour depths, blitter), and the layer did the rest. A program asked for "a screen of 1024 x 768 with 16 bits", never for a register.

**Neo RTG** does the same on today's PCs:

| # | Part | What it does |
|---|---|---|
| G1 | **The card board** | At start, Neo RTG reads one **capability record** of every graphics card and monitor: the Vulkan device features and limits, memory, the outputs, the monitor's EDID (resolutions, refresh rates, HDR and colour depth), and the boot loader's GOP modes as the safe base. Every program and every setting reads this one record; nothing guesses. |
| G2 | **One API for programs** | Neo Kit and neo-gfx draw 2D the same way on any card (as today). 3D and compute go through **Vulkan 1.4**; OpenGL programs run through **Zink** (OpenGL on Vulkan); Direct3D in the Linux box through **DXVK** and **VKD3D-Proton**. Programs never talk to a vendor driver. |
| G3 | **A light native display driver** | A small Fortress driver for the **display engine only**: set the mode, flip pages without tearing, a hardware cursor, several outputs. It is far less than a full GPU driver and starts with the Intel Xe display (Arc B580, the test machine). 3D still comes from the full driver in the Linux driver domain (Mesa ANV, RADV, NVK, or the NVIDIA driver), so the Fortress needs fewer Linux pieces for the everyday desk and none at all for a still picture. |
| G4 | **Modes, fallbacks and refresh** | Three fallback resolutions every card must offer: **800 x 600**, **1024 x 768** and **1920 x 1080** (the default on the test machine with the Arc B580). Above that, the monitor's own native resolution. The rule: **native resolution at the highest refresh the card and monitor share**, in the spirit of the Amiga **Productivity** and **DblPAL** modes, which made the same picture sharp and steady at a higher scan rate. Odd modes are named plainly: *1920 x 1080, 144 Hz (Productivity)*. |
| G5 | **Profiles limit the options by themselves** | The display profiles **Efficient**, **Pro** and **HDR** from the specification. Neo RTG greys out what the card or monitor cannot do, with the reason in one sentence (*HDR: this monitor does not report HDR*). The **colour depth** is chosen like Amiga **bitplanes**: 8, 16, 24 or 30 bits per pixel, as many as the card, the monitor and the profile allow. Efficient caps refresh and effects to save power; Pro takes the highest refresh and full colour; HDR adds 10-bit output and a wide colour space only where both ends support it. |
| G6 | **Brighter and sharper by default** | Integer scaling for low resolutions (crisp pixels, no blur), font rendering tuned for the actual pixel density, the monitor's full RGB range (no washed-out limited range on HDMI), and a calibration picture in Settings › Screen. The user can always override, the profile only chooses the start. |

**Inspired by (platform, year):** CyberGraphX (Vision Factory Development, AmigaOS, 1995) and Picasso96 (Alexander Kneer and Tobias Abt, AmigaOS, 1996), the two Amiga RTG systems; the Amiga **ECS Productivity mode** (Commodore, 1990) and the **AGA chipset** with DblPAL and up to 8 bitplanes (Commodore, A1200 and A4000, 1992); the BeOS graphics add-on model (Be Inc., 1995 on), where a small accelerant driver served one app_server. Today's model: Mesa Zink (2018 on) and the Linux KMS display API.

## Neo for Retro PC: graphics side

Older cards are served by the same layer, through a **compatibility path**: OpenGL 2.1 (and 1.2 for the simplest programs) on Mesa's older drivers, for Intel GMA (X3100 class and later), ATI Radeon X1000 and NVIDIA GeForce 6 and 7, and software drawing (llvmpipe) as the last fallback. On such cards the desk runs with the effects off at 1024 x 768 or 1920 x 1080, 24 bits, and Vulkan programs are not offered. The processor side is in [INSTALLER.md](INSTALLER.md), section *Neo for Retro PC*.

**The oldest cards, plainly** (answer of 29 November 2026): NBPOS has **no special support for 3dfx Voodoo cards** (1996 to 2000), **AGP** or plain **PCI** graphics, and none is planned. What every card gets is the **boot framebuffer**: on a BIOS PC GRUB sets a VESA (VBE) mode from the card's own BIOS, on a UEFI PC it takes the GOP mode. The ISO asks for 1920 x 1080; where the card or monitor does not offer it, the fallbacks are **1024 x 768** and **800 x 600** (how GRUB picks the nearest VBE mode on real old cards is to be checked). On the framebuffer the desk is drawn by the processor, with the effects off. Neo RTG's own profile, with acceleration, is switched on **only where a driver exists**: a Mesa driver in the Linux driver domain (OpenGL 2.1 on GeForce 6 and 7, Radeon X1000, GMA X3100 and later; Vulkan on newer cards) or the light native display driver (G3). An AGP GeForce 6 or 7 or Radeon X1000 in an early Athlon 64 or Pentium 4 board is served like its PCI Express sister, through the same Mesa driver (to be tested when a tester has one). 3dfx's Glide lives on only as a retro mode in Arcade, through a Glide wrapper on Vulkan or OpenGL, never as a driver for a Voodoo card. The processor side and the full minimum / recommended / target table are in [INSTALLER.md](INSTALLER.md), section *The oldest x86-64 PC*.

## Graphics by level (Minimum, Optimal, Maximum)

- **Minimum:** OpenGL 2.1 (the compatibility path above), effects off; with no driver, the boot framebuffer.
- **Optimal:** Vulkan 1.1 or newer, or at least OpenGL 3.3; all desk effects at 1920×1080, 60 Hz.
- **Maximum:** the newest Vulkan the driver offers (Vulkan 1.4 today, *to be checked* per card); reference card Intel Arc B580, 12 GB.

The level is found at every start and the desk tunes itself to it; details and the override are in [REQUIREMENTS.md](REQUIREMENTS.md).

## Demo and video

Planned: `docs/html/en/demo/neo-rtg.html` (SR: `neo-rtg.html`) showing the capability record of three cards and how the Screen settings change with each profile; a 0:40 video recorded from it, marked "plan, not yet coded". Rendered at the next milestone, not now.

## Coding steps and estimate

After step 332:

| Step | Work |
| --- | --- |
| 333 | The card board: one capability record from GOP modes, EDID and (with the Linux driver domain) Vulkan device features; `GFX` in Neo DOS prints it |
| 334 | Modes and fallbacks: the mode list, 800 x 600, 1024 x 768, 1920 x 1080 always present, native resolution at the highest shared refresh, Productivity names; Settings › Screen |
| 335 | Profiles Efficient, Pro and HDR that limit refresh, colour depth (8/16/24/30 bits), HDR and effects by the record, with a reason for every greyed option; integer scaling and full-range RGB |
| 336 | One API: Vulkan 1.4 through the Linux driver domain, Zink for OpenGL, the OpenGL 2.1 compatibility path and llvmpipe; then the light native display driver for the Intel Xe display (mode set, page flip, cursor) |

About **20 person-months**: card board 2, modes and Settings 3, profiles 3, the API and compatibility path 4, the native Xe display driver 8 (Vulkan and 3D stay in the Linux driver domain). A native 3D driver for any card is **not** in this estimate.

## Concept hardware (separate, not needed)

> **Concept hardware.** The VSA-6000 graphics chip of the Neo 500, 2000 and 4000 would be one more card on the card board, nothing more. None of it exists, and nothing above depends on it ([CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).

See also [FEATURES.md](FEATURES.md), [MULTI-MONITOR.md](MULTI-MONITOR.md), [THEMES.md](THEMES.md), [FILESYSTEM.md](FILESYSTEM.md).

## State, 10 December 2026

| Step | Coded |
| --- | --- |
| 333 | `GFX` in Neo DOS: the card, the screen mode, the monitor's EDID (QEMU now; over the cable with the native driver), the GPU class |
| 334 | `GFX MODES`: the monitor's modes and the three fallbacks; GRUB asks for 1920 x 1080, then 1024 x 768, 800 x 600 |
| 335 | `GFX PROFILE EFFICIENT|PRO|HDR`: every option *available* or *greyed* with its reason |
| 336 | first slice: the Intel Xe display's pipes read (never written) on an Arc card |
| 1260 | first part: `GFX FLIP GO`, a try of tear-free flips between two pictures on an Arc B card (`neo-xe`) |
