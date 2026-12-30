# Themes: one theme file, many looks: ICE, SymbOS, Ambient, Workbench, AmigaOS 4, Gold Cabinet, GEOS, Spectrum, and Windows, Linux and Atari looks, and three console looks

**English** · [Srpski](THEMES.sr.md) · Plan, 29 November 2026.

Every look of NBPOS is **one theme file** (JSON) that sets colours, fonts, gadget shapes, spacing and sounds for every Neo program at once, and as far as they allow for Linux box programs ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7, step 224). A theme is a file you can share. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers.

## The themes

**Rule (the owner, 26 December 2026): every theme has its own icon set.** A look without an icon set is not finished; until a hand-drawn set arrives, the set is derived from the theme file. See [ICON-SETS.md](ICON-SETS.md).

| Theme | What it looks like | Inspired by (platform, year) | Where it is planned |
| --- | --- | --- | --- |
| **Neo Silver** (default) | Calm silver-grey windows, Neo icons with one 16-colour core palette | Classic Mac OS Platinum (Mac OS 8, 1997); MagicWB (Amiga, 1993) | [FEATURES.md](FEATURES.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K5 |
| **First Desk** | Striped title bars, close and zoom boxes, classic menus | Lisa Office System (Apple, 1983), System 7 (Apple, 1991) | [CLASSIC-MAC.md](CLASSIC-MAC.md) C1 |
| **Crystal** | Glassy, light, for the Crystal style; Dijana is its host. Inspired by Crystal (AmigaOS 4 skin) © Nikola Tomić (DJ Nick), Deetronic Design Studio, 2012-2013, only with his licence | Neo's own | [FEATURES.md](FEATURES.md), [RESIDENTS.md](RESIDENTS.md) |
| **High contrast** (light and dark) | Strong contrast, colour-blind-safe palettes, also in Neo DOS and the boot screens | Accessibility guidelines (WCAG 2.0, 2008) | [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) |
| **ICE Look** (new) | A Sinclair QL desk: paper and ink colours, square QL windows with a coloured border, top-bar gadgets for move, resize and sleep, a QL-style bitmap font | QL ICE (Eidersoft, Sinclair QL, 1985); QJump Pointer Environment (Tony Tebby, Sinclair QL, 1986 on); Window Manager 2 high colour (Marcel Kilgus, SMSQ/E, 2000s, to be checked) | This page |
| **SymbOS Look** (new) | A compact 8-bit take on the Windows 95 desk: grey raised windows, a blue title bar, a Start button and a taskbar, small sharp icons | SymbOS (Jörn "Prodatron" Mika, Amstrad CPC, from 2006; later MSX, Amstrad PCW and Enterprise, years to be checked), which itself took the look of Windows 95 (Microsoft, 1995) | This page |
| **Ambient Look** (new) | MorphOS: grey metal surfaces, rounded windows with gradients, a panel at the bottom | Ambient (MorphOS Team, MorphOS, early 2000s; year to be checked) | This page |
| **Workbench Look** (new, with an AROS variant) | The classic Amiga desk: grey and blue, flat bevelled edges, a Topaz-like font, pattern backdrop | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (open source, from 1995) | This page |
| **AmigaOS 4 Look** (new, Reaction) | Modern Workbench: 24-bit icons, translucent windows, Reaction gadgets, a dock | AmigaOS 4.1 (Hyperion, 2008) | This page |
| **Gold Cabinet** (new) | Black and gold arcade cabinet, pixel-perfect icons, bigger elements for a gamepad | Neo Geo MVS and AES (SNK, 1990) | This page |
| **GEOS Look** (new, "retro light") | Small windows, black and white or four colours, fill patterns, the lightest look | GEOS (Berkeley Softworks, Commodore 64, 1986) | This page |
| **Spectrum Look** (new) | Black screen, 15 Spectrum colours, 8 x 8 attribute cells, the border as a frame, BRIGHT for emphasis, a Next mode | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 to 2020) | This page |
| **Grey Office** (new, after Windows NT 4.0 and 2000) | Grey 3D bevels, a compact window, a blue title bar, a classic one-column Start-style menu; no gloss | Windows NT 4.0 (Microsoft, 1996); Windows 2000 (Microsoft, 2000) | This page |
| **Glass** (new, after Windows Vista and 7) | Frosted glass title bars (optional), rounded corners, depth and soft shadows, window previews on the Bar | Windows Vista Aero (Microsoft, 2007); Windows 7 (Microsoft, 2009) | This page |
| **Retro Window** (new, lower priority) | Flat grey, 16 VGA colours, program groups; a 95/ME variant | Windows 3.1 (Microsoft, 1992); Windows 95 (Microsoft, 1995); Windows ME (Microsoft, 2000) | This page |
| **Clear Grey** (new, after MATE) | Compact grey with a soft green-grey selection, a panel at the top and one at the bottom | GNOME 2 (2002) with Clearlooks (2005); MATE Desktop (from 2011) | This page |
| **Soft Dock** (new, after Zorin OS and Ubuntu) | Modern and gentle: rounded corners, a dock at the bottom, a layout chooser | Zorin OS (Zorin Group, from 2009); Ubuntu with GNOME and Ubuntu Dock (Canonical, 2017) | This page |
| **Frost** (new, after Deepin) | Blurred glass panels, a full-screen launcher, a dock with two modes, smooth animations | Deepin Desktop Environment (Deepin, DDE from about 2011, the 2015 look; to be checked) | This page |
| **GEM Look** (new, Atari TOS) | Grey or green desk, black and white GEM windows, square edges, menus that drop when the pointer touches them | Atari TOS 1.x and 2.x with GEM (Atari Corp. and Digital Research, 1985 to 1993) | This page |
| **MiNT Look** (new) | A more modern TOS: 3D objects, colour icons, slightly rounded, iconify | FreeMiNT with N.AES and XaAES (1998 on; to be checked); AES 4.1 (Atari Falcon, 1992 to 1993) | This page |
| **Press Desk** (new, DTP) | A clean white page on a grey pasteboard, rulers, precise tool panels, no decoration | Calamus (Ditek and DMC, Atari ST, 1987) | This page |
| **Lilac Pad** (new, console look) | Soft lilac and light grey, round buttons in four pad colours (red, yellow, blue, green), shoulder keys switch tabs | Super Famicom and Super Nintendo (Nintendo, 1990 and 1991) | This page |
| **Turbo Black** (new, console look, two modes) | Black with sharp corners; an *8-bit* mode with a red accent and a fine grid, a *16-bit* mode with a blue accent and chrome title bars | Sega Master System (Sega, Mark III 1985, Master System 1986); Sega Mega Drive / Genesis (Sega, 1988 and 1989) | This page |
| **Night Cat** (new, console look) | Black with red-orange accents and a purple variant, heavy bevels, a rough early "64-bit" feel, a keypad overlay for shortcuts | Atari Jaguar (Atari Corp., 1993) | This page |

Sound themes (Neo basic, Crystal, Wood, Chip) are separate and can be mixed with any look ([FEATURES.md](FEATURES.md)).

## ICE Look

**Why** (Vojin, 29 November 2026): "Meni se dopada i ICE Look". The QL's front ends were among the first icon desks on a home computer, and their simple colour model fits NBPOS's calm style.

**What the sources say.** **ICE** (Icon Controlled Environment) by **Eidersoft**, 1985, replaced QL housekeeping commands with an icon screen: a desk with a calculator, calendar and clock, file icons by type, and a pointer moved by keys, joystick or mouse, with Space or the fire button as the "click" (Centre for Computing History; *Computer Trader*, September 1986). The **Pointer Environment** from QJump (QPTR, Window Manager, Hotkey System II; Tony Tebby, 1986 on) gave the QL real windows with "loose items" (buttons that light up under the pointer), information windows and application sub-windows. **Window Manager 2** (Marcel Kilgus) added high-colour palettes on SMSQ/E (year to be checked). Later QL desks followed ICE's layout, for example QDesk (Erwin Dondorp). Details of ICE's exact colours and window frames could not be checked from the sources we read; the theme below is Neo's own drawing in that spirit, not a copy of QL artwork.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| Q1 | **Paper, ink, strip, border** | Every window has four colours: *paper* (background), *ink* (text and lines), *strip* (behind the highlighted line or the selection) and *border* (frame) with a border width. The theme file gains these four keys for each kind of window, and Neo BASIC's `PAPER`, `INK`, `STRIP`, `BORDER` use the same names ([NEO-BASIC.md](NEO-BASIC.md), B44) | SuperBASIC `PAPER`, `INK`, `STRIP`, `BORDER` (Sinclair QL, 1984) |
| Q2 | **Three palettes** | *ICE 4*: black, red, green, white, as in QL MODE 4 (512 x 256). *ICE 8*: black, blue, red, magenta, green, cyan, yellow, white, as in QL MODE 8 (256 x 256). *ICE High Colour*: the same colours as softer modern tones for long work. All three pass the contrast check; ICE 4 offers the high-contrast theme if text would be too weak | Sinclair QL screen modes (1984); Window Manager 2 palettes (SMSQ/E, to be checked) |
| Q3 | **Stipples** | Unavailable gadgets and the desk background can use a fine two-colour pattern instead of grey, as QL colours could mix two colours in a stipple. Off by default for people who find patterns tiring (reduced motion and calm settings) | QL colour stipples (Sinclair QL, 1984) |
| Q4 | **Square windows with a coloured border** | No rounded corners, no shadows; a 2-pixel border in the window's border colour (4 pixels at 1920 x 1080 and up), the title on the paper colour, and an information strip at the top | QJump Pointer Environment windows (1986 on) |
| Q5 | **Top-bar gadgets** | Small square gadgets on the top strip: **Move** (four arrows), **Resize** (corner), **Sleep** (zZ: the window becomes an icon on the desk, Neo's *iconify*, [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K6) and **Esc** (close). The same Neo Kit gadgets, only drawn in QL style | Pointer Environment standard items Move, Resize, Sleep, Esc (QJump, details to be checked) |
| Q6 | **Loose items** | Buttons are flat rectangles that light up in the strip colour when the pointer is over them; three states: *available*, *selected*, *unavailable* (stippled). Keyboard: the underlined letter selects the item, as on the QL | Pointer Environment loose items and their states (QJump, 1986 on, details to be checked) |
| Q7 | **The ICE desk** | Optional desk layout: big icons for the desk tools (Calculator, Calendar, Clock, Cabinet, Shell, Neo BASIC) in a neat grid, a desk-tray along the bottom, file icons by type. It is a layout of the existing desk, no new program | QL ICE desk (Eidersoft, 1985); QDesk, following ICE's layout (Erwin Dondorp, to be checked) |
| Q8 | **Neo QL font** | A bitmap font drawn for Neo in the spirit of the QL screen font (an even, narrow face on a small cell), with Serbian Latin and Cyrillic and the box-drawing characters; sharp at 1x, 2x and 3x so it stays crisp at 1920 x 1080. Used for titles and Neo DOS; body text keeps a readable font unless the user chooses otherwise | Sinclair QL ROM font (1984) |
| Q9 | **Pointer** | A plain arrow, a cross for Move and a corner for Resize, and a small "wait" sign, all in ink and paper colours | Pointer Environment pointer shapes (QJump, details to be checked) |
| Q10 | **Sounds** | A short, low beep for errors and a soft click for gadgets, made with the software mixer; can be combined with any sound theme | SuperBASIC `BEEP` (1984) |
| Q11 | **Keys that feel like a QL** (optional) | Ctrl+C moves the keyboard to the next window, as on the QL; Alt+Enter brings back the last line in Neo DOS and Neo BASIC | QL Ctrl+C between jobs (QDOS, 1984); Toolkit II Alt+Enter (QJump, 1986 on) |
| Q12 | **RESET** (early, step 149) | A RESET item in the ICE desk-tray: the same Restart, Shut down, Cancel question as step 138, drawn as a QL information window; keys Ctrl+Win+Neo, Ctrl+Alt+Del, Ctrl+Win+Esc as in every look; optional *F1 Desk · F2 Neo DOS* start screen after a restart, off by default. The ICE Look comes early through the look chooser of step 148 ([ROADMAP-1.0.md](ROADMAP-1.0.md)) | Sinclair QL reset button and F1/F2 start question (1984) |

**What the ICE Look does not change.** Programs work the same; only the drawing changes. Accessibility settings (scale, contrast, reduced motion, screen reader) win over the theme. Linux box programs get matching GTK and Qt colours from the same file, without the QL frame.

**For Neo BASIC.** With the ICE Look on, a Neo BASIC output window opens like a QL window (paper, ink and border), and `MODE 4` / `MODE 8` in a program switch that window to the ICE 4 or ICE 8 palette only, not the whole desk.

## SymbOS Look

**Why** (Vojin, 29 November 2026): show SymbOS next to the ICE Look. **SymbOS** by Jörn Mika (Prodatron) is a multitasking desktop system for 8-bit Z80 computers, first for the Amstrad CPC (2006). It brought a Windows 95 style desk (Start menu, taskbar, overlapping windows, desktop icons) to machines with 64 to 576 KB of memory and four to sixteen colours. What NBPOS learns from it is not only the look but how small and tidy its desktop layer is.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| Y1 | **Grey raised windows** | Light grey windows with a one-pixel light edge on top and left and a dark edge on bottom and right, so frames and buttons look raised; pressed buttons look sunk | SymbOS windows (2006), after Windows 95 (1995) |
| Y2 | **Blue title bar** | A dark blue title bar with white text for the window you are working in, grey for the others; minimise, maximise and close boxes on the right | SymbOS (2006); Windows 95 (1995) |
| Y3 | **Start button and taskbar** | The Bar can take a classic shape: a Start button with Dijana on the left, one button per open window, the clock and tray on the right. The Start button opens the Neo menu; nothing new, only the Bar drawn this way | SymbOS taskbar and Start menu (2006); Windows 95 (1995) |
| Y4 | **Compact, sharp icons** | Small icons (24 pixels at 1x) drawn to the pixel grid with few colours, labels under them; a whole desk fits on a small screen | SymbOS desktop icons, 4 to 16 colours (2006) |
| Y5 | **Four- and sixteen-colour palettes** | *SymbOS 4*: black, white, grey and blue for the frame, as on a 4-colour CPC screen; *SymbOS 16* with more colours for icons; the window drawing stays readable in both | SymbOS on Amstrad CPC mode 1 (4 colours) and MSX2 (16 colours) (details to be checked) |
| Y6 | **Plain small font** | A small, even sans-serif bitmap face for titles and menus, with Serbian Latin and Cyrillic | SymbOS system font (2006) |

## Ideas from SymbOS beyond the look

These go into programs and parts NBPOS already has; no new program.

| # | Where | What it gains | Inspired by (platform, year) |
| --- | --- | --- | --- |
| S1 | **Tiles (widgets) as tasks of their own** | Every tile on the desk (Clock, Meter, Calculator, Weather) is a small task of its own, in its own sandbox, that talks to the desk only by messages ("draw this", "the user clicked here"). A tile that hangs or crashes is restarted alone; the desk never waits for it. Caretaker lists tiles as tasks | SymbOS: applications and the desktop manager are separate processes that talk by messages (Prodatron, 2006, details to be checked); also AmigaOS Exec messages (1985) |
| S2 | **A window described as data** | A Neo Kit program can hand the desk a description of its window (controls, their places, texts) instead of drawing every pixel; the desk draws it in the current theme and sends back events as messages. Small programs, Neo BASIC windows and tiles stay tiny, and every theme (ICE Look, SymbOS Look, First Desk) applies to them for free | SymbOS window and control records drawn by the desktop manager (2006, details to be checked); MUI (Amiga, 1993) |
| S3 | **One drawing interface over any screen** | neo-gfx keeps one small drawing interface (rectangles, lines, text, pictures) that does not depend on the graphics hardware: the same desk on VGA, GOP, ramfb on ARM and a GPU compositor. This is already how the NBPOS desk runs on x86_64 and AArch64; the rule is now written down | SymbOS: the same desktop on the Amstrad CPC, MSX, PCW and Enterprise through one screen layer (details to be checked) |
| S4 | **Small is a feature** | A memory and speed budget for the desk itself: the basic desk with Dijana, the Bar and three tiles must start and stay smooth on a Raspberry Pi 5 with 2 GB; Caretaker shows what the desk itself uses | SymbOS running a full multitasking desktop in 128 KB (Amstrad CPC 6128, 2006) |

## Six more looks: Ambient, Workbench, AmigaOS 4, Gold Cabinet, GEOS and Spectrum (added 29 November 2026)

**Why** (Vojin, 29 November 2026): more looks from the systems NBPOS learns from, and "an advanced Spectrum theme à la ZX128 and Spectrum Next". Each look is **one theme file** over the same Neo Kit ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7): programs do not change, only the drawing. All artwork, icons, fonts and sounds are drawn for Neo in the spirit of the original; no original artwork, ROM fonts or logos are copied. Everything here is **[1.0]**.

The arcade look is called **Gold Cabinet**, not "Neo Geo Look": the name belongs to SNK, and next to the system's own "Neo" it would confuse. The credit below says where it comes from.

### Ambient Look

A MorphOS desk: grey metal surfaces, rounded windows with gradients, a panel at the bottom.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| L1 | **Grey metal surfaces** | Brushed silver-grey frames, a soft vertical gradient in title bars, the active window a little lighter than the others | Ambient, the MorphOS desktop (MorphOS Team, early 2000s; year to be checked) |
| L2 | **Rounded windows with a gradient** | Rounded top corners (6 px), gradient title bar, soft shadow from the compositor; with *Reduced motion* or *High contrast* the shadow and gradient go away | MorphOS window decorations (MorphOS 2 and 3, 2009 on; to be checked) |
| L3 | **A panel at the bottom** | The Bar drawn as an Ambient-style panel: big program icons, open windows marked under them, the clock and tray at the end. Same Bar, only its shape | Ambient panels (MorphOS, to be checked) |
| L4 | **Soft icons on a calm backdrop** | Large shaded icons with labels on a gentle gradient desk; Cabinet Pro list rows with light stripes | Ambient icons and backdrop (MorphOS) |

### Workbench Look (with an AROS variant)

The classic Amiga desk: grey and blue, flat bevelled edges, a Topaz-like font, a pattern backdrop.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| W1 | **Four colours, grey and blue** | Grey, black, white and blue for every frame, with an 8-colour option for icons; the blue backdrop can be turned turquoise. Exact original values to be checked; Neo's values pass the contrast check | AmigaOS Workbench 2.0 (Commodore, 1990) and 3.1 (Commodore, 1994) |
| W2 | **Flat bevelled edges** | Thin raised edges (light top and left, dark bottom and right), square corners, the close gadget on the left, zoom and depth gadgets on the right of the title bar | Workbench 2.0 and 3.x windows (Commodore, 1990 to 1994) |
| W3 | **The screen title bar** | One bar across the top with the screen's name and free memory; optional *Amiga menus*: the menus show only while the right mouse button is held | Workbench screen title and right-button menus (AmigaOS, 1985 on) |
| W4 | **Neo Topaz font** | An 8-pixel bitmap font drawn for Neo in the spirit of Topaz, with Serbian Latin and Cyrillic; sharp at 2x and 3x at 1920 x 1080. Used for titles and Neo DOS | Topaz, the Amiga ROM font (Commodore, 1985) |
| W5 | **Pattern backdrop** | A small tiled pattern on the desk and in drawer windows, picked in Settings like the WBPattern preferences; off by default for a calm desk | WBPattern preferences (AmigaOS 2.0, 1990) |
| W6 | **AROS variant** | The same theme with AROS's own colours and backdrop and Zune-style gadgets, for those who know the open Amiga desk | AROS Research Operating System, Wanderer and Zune (open source, project from 1995) |

### AmigaOS 4 Look (Reaction)

The modern Amiga desk: true-colour icons, translucent windows, Reaction gadgets.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| R1 | **True-colour icons** | 24-bit icons with alpha, a soft glow when selected, the four Neo icon sizes ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K5) | AmigaOS 4 icons (Hyperion, 2006 on; to be checked); GlowIcons (AmigaOS 3.5, 1999) |
| R2 | **Translucent windows** | Window frames and menus a little see-through, with shadows from the compositor; inactive windows fade slightly. Off with *Reduced transparency* | AmigaOS 4.1 compositing (Hyperion, 2008) |
| R3 | **Reaction gadgets** | Rounded gradient buttons, tabs, lists with alternating rows; the Neo Kit classes (K1) drawn this way | ReAction (from ClassAct, Amiga, 1990s; part of AmigaOS 3.5, 1999, and AmigaOS 4) |
| R4 | **A dock** | The Bar as a dock with sub-docks (a dock icon opens a small dock of its own) | AmiDock (AmigaOS 3.5, 1999, and AmigaOS 4) |

### Gold Cabinet (the arcade look)

An arcade cabinet desk in black and gold, big enough for a gamepad.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| G1 | **Black and gold** | Deep black base, gold frames and titles, white text, red only for warnings | Neo Geo MVS cabinet and AES console (SNK, 1990) |
| G2 | **Big elements for a gamepad** | Buttons and spacing 1.5 times larger, a gold focus ring moved by the D-pad, A to choose, B to go back, Start for the Neo menu. Every Neo program can be used by gamepad in this theme; the same navigation as the Arcade Hall couch mode (step 295, [GAMES.md](GAMES.md)) | Neo Geo MVS game select (SNK, 1990); Steam Big Picture (Valve, 2012) |
| G3 | **Pixel-perfect icons** | Icons drawn on a 16 and 32 pixel grid and scaled only by whole numbers (2x, 3x) with sharp pixels, so they stay crisp at 1920 x 1080 | 16-bit arcade sprite art (1990s) |
| G4 | **A bold title font and game-select lists** | A big bold pixel font for titles; lists with cover tiles, as in a game-select screen | Neo Geo MVS game select (SNK, 1990) |
| G5 | **Coin sounds** | A short coin-in sound when a program starts and a select click, Neo's own; held back by the Calm level | Arcade cabinets (1980s and 1990s) |

### GEOS Look ("retro light")

The lightest look: small windows, black and white or four colours, patterns.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| O1 | **Black and white, or four colours** | 1-bit black and white as the base; a 4-colour option (black, white, light grey, blue) | GEOS (Berkeley Softworks, Commodore 64, 1986) |
| O2 | **Small windows, thin frames** | 1-pixel frames, a striped title bar, compact menus at the top with the system menu on the left | GEOS deskTop and applications (1986) |
| O3 | **Fill patterns** | Backgrounds and unavailable items use patterns from a small pattern palette instead of grey | geoPaint pattern palette (Berkeley Softworks, 1986) |
| O4 | **Pages of files** | A Cabinet Pro view: a page of file icons with a turned-down corner to go to the next page, the disk icons on the right | GEOS deskTop file pages (1986) |
| O5 | **Light on purpose** | No shadows, no transparency, no animation, the fewest redraws: the theme suggested on a Raspberry Pi 5 with 2 GB, in a virtual machine or on an old PC; it keeps the desk's memory budget (S4) with room to spare | GEOS running a whole desk in 64 KB (Commodore 64, 1986) |
| O6 | **Small sharp font** | A small bitmap system font drawn for Neo in the GEOS spirit, with Serbian Latin and Cyrillic | GEOS system font (1986) |

Also GEOS for the Apple II (1988) and the PC (GeoWorks Ensemble, 1990) showed the same idea: a full desk on a very small computer.

### Spectrum Look (ZX Spectrum 128 and Spectrum Next)

An advanced Spectrum desk: black screen, the 15 Spectrum colours, 8 x 8 attribute cells, the border as a frame, BRIGHT for what matters.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| Z1 | **Fifteen colours** | Black, blue, red, magenta, green, cyan, yellow and white, each normal and BRIGHT (black is the same in both: 15 colours), on a black desk | ZX Spectrum palette (Sinclair Research, 1982) |
| Z2 | **Attribute cells** | The desk is drawn on a grid of 8 x 8 cells (scaled 2x to 4x at 1920 x 1080); each cell has an INK and a PAPER colour, and windows, icons and text line up with the grid: a clean, blocky look. Neo BASIC's `INK`, `PAPER`, `BRIGHT`, `FLASH` and `BORDER` use the same names ([NEO-BASIC.md](NEO-BASIC.md)) | Spectrum attributes, 32 x 24 cells (1982) |
| Z3 | **The border as a frame** | A coloured border around the whole screen, of a colour you choose or following the active window; optional loading stripes in the border while a big program starts (off with *Reduced motion*) | Spectrum `BORDER` and tape-loading stripes (1982) |
| Z4 | **BRIGHT for emphasis** | The focused window, the default button and selected items use the BRIGHT version of their colour; nothing else is highlighted | Spectrum BRIGHT attribute (1982) |
| Z5 | **FLASH, sparingly** | Only an important notice may slowly swap its ink and paper; never with *Reduced motion* | Spectrum FLASH attribute (1982) |
| Z6 | **The 128 menu** | The Neo menu drawn like the Spectrum 128 start menu: a black title strip with the four rainbow stripes (red, yellow, green, cyan) at its right end, a white list and a cyan bar for the chosen line | ZX Spectrum 128 start menu (Sinclair Research, 1985 in Spain, 1986 in the UK); +2 (Amstrad, 1986) |
| Z7 | **Next mode** | The advanced variant: pictures and icons in a 256 or 512 colour palette while frames stay in attribute style, a sprite-like pointer, an 80-column text mode for Neo DOS and Neo BASIC | ZX Spectrum Next (SpecNext, Kickstarter 2017, shipped 2020): Layer 2, sprites, tilemap, NextZXOS browser; Timex TS2068 hi-res (1983) |
| Z8 | **Neo Spectrum font** | An 8 x 8 bitmap font drawn for Neo in the spirit of the Spectrum ROM font, with Serbian Latin and Cyrillic | ZX Spectrum ROM character set (1982) |
| Z9 | **Attribute clash** (easter egg) | Hidden in the Hidden Treasure ([EASTER-EGGS.md](EASTER-EGGS.md)): `CLASH` in Neo DOS makes the pointer and moving windows take the colours of the cells they cross, like old Spectrum games; any key turns it off, never on by default | Attribute clash on the ZX Spectrum (1982 on) |

### What these six looks do not change

The same rules as for the ICE Look: programs work the same, accessibility settings (scale, contrast, reduced motion and transparency, screen reader) win over any theme, every palette passes the contrast check in the theme file, and Linux box programs get matching GTK and Qt colours from the same file. All six can be mixed with any sound theme.

## Nine more looks: Windows, Linux and Atari TOS (added 29 November 2026)

**Why** (Vojin, 29 November 2026): "a theme for hard-core Windows users: WinNT/2000, Windows Vista or some Windows 7 elements; Win 3.x to ME are less pretty, but consider them. The default look is nice for Linux users, but think about MATE, Zorin and Deepin themes and GUI elements." Atari TOS and FreeMiNT looks and a Calamus-style DTP look come with them. Each look is **one theme file** over the same Neo Kit ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7); programs do not change. All artwork, icons, fonts and sounds are drawn for Neo in the spirit of the original; no original artwork, fonts, sounds or logos are copied. Everything here is **[1.0]**.

**Names:** the Windows looks get Neo's own names (*Grey Office*, *Glass*, *Retro Window*), because Windows, Luna and Aero are Microsoft's names and would suggest Microsoft software; the same for *Clear Grey*, *Soft Dock*, *Frost* and *Press Desk*. The credits say where each comes from. **A correction:** Luna was the look of Windows XP (2001); Windows NT 4.0 and 2000 used the classic grey look, so *Grey Office* follows that, flat and without gloss.

### Grey Office (after Windows NT 4.0 and 2000)

**In the ISO since step 145 (3 December 2026), a small preview:** colours, raised 3D edges and the navy title bar (N1, N2); `SETENV look office`, Win+L or the look button. Picture: [look-grey-office.png](img/look-grey-office.png).

For people who come from NT and 2000 and want a sober, fast, compact desk.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| N1 | **Grey 3D bevels** | Two-pixel raised and sunken edges, a silver-grey face, square corners, no gloss, no shadows | Windows NT 4.0 (Microsoft, 1996) |
| N2 | **The blue title bar** | A navy title bar (NT 4.0) or a navy-to-light-blue gradient (2000); inactive windows grey; caption buttons minimise, maximise and close on the right | Windows NT 4.0 (1996) and Windows 2000 (2000), Microsoft |
| N3 | **Compact windows** | Tight spacing, small 16-pixel icons in lists, a status bar at the bottom of Cabinet Pro, details view with columns by default | Windows 2000 Explorer (Microsoft, 2000) |
| N4 | **A classic one-column menu** | The Neo menu as one column with a vertical banner on the left and cascading submenus; Win key opens it, arrow keys move | Start menu of Windows NT 4.0 and 2000 (Microsoft, 1996 and 2000) |
| N5 | **Keyboard everywhere** | Underlined access letters in every menu and button (Alt shows them), Tab order in every Neo Kit dialog; Caretaker opens with Ctrl+Shift+Esc in this theme | Windows NT and 2000 keyboard use, Task Manager (Microsoft, 1996) |

### Glass (after Windows Vista and 7)

Only the visual elements, not the whole Aero stack: no separate window manager, no Flip 3D.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| V1 | **Frosted glass, optional** | Title bars and the Bar blur and tint what is behind them; off by default on a Raspberry Pi 5 and with *Reduced transparency* (then a solid tint) | Windows Vista Aero Glass (Microsoft, 2007) |
| V2 | **Rounded corners and depth** | Rounded top corners, a soft shadow around the active window, a stronger one when a window is moved | Windows Vista and 7 (Microsoft, 2007 and 2009) |
| V3 | **Glowing caption buttons** | Minimise, maximise and close glow softly under the pointer; close turns red | Windows 7 (Microsoft, 2009) |
| V4 | **Previews on the Bar** | Holding the pointer over a program on the Bar shows small live previews of its windows; one click goes there | Windows 7 taskbar thumbnails and Aero Peek (Microsoft, 2009) |

### Retro Window (after Windows 3.1, 95 and ME; lower priority)

For "retro Windows" fans. The 95 desk shape is already in the SymbOS Look, so this look shares its frames and adds the 3.1 side.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| H1 | **Sixteen colours** | The 16 VGA colours, flat grey faces, thin black frames, a teal desk | Windows 3.1 (Microsoft, 1992) |
| H2 | **Program groups** | A Tiles view of program groups as small windows with icons, like a Program Manager; the Bar can be hidden | Program Manager (Windows 3.x, Microsoft, 1990 to 1992) |
| H3 | **The 95 and ME variant** | The same theme with a Start button and the taskbar, shared with the SymbOS Look frames | Windows 95 (Microsoft, 1995), Windows ME (Microsoft, 2000) |

### Clear Grey (after MATE and GNOME 2)

**In the ISO since step 145 (3 December 2026), a small preview:** colours and the green-grey selection (E1); `SETENV look mate`, Win+L or the look button. Picture: [look-clear-grey.png](img/look-clear-grey.png).

Familiar to Linux desktop users: compact, calm, grey with a green-grey touch.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| E1 | **Clearlooks-style controls** | Light grey faces, soft gradients on buttons, a green-grey or blue-grey selection, compact spacing | Clearlooks (GTK theme, default in GNOME 2.12, 2005) |
| E2 | **Two panels** | The Bar can be split: menus, places and the clock at the top, the window list and workspaces at the bottom | GNOME 2 (2002) and MATE (from 2011) panels |
| E3 | **Three menus** | The Neo menu split into *Programs*, *Places* and *System*, as in the classic Linux desk | GNOME 2 Applications, Places, System menus (2002); MATE (2011) |
| E4 | **Matching Linux programs** | The GTK and Qt themes made from the theme file (K7) look almost the same, so Linux box programs fit in best here | MATE Desktop (from 2011) |

### Soft Dock (after Zorin OS and Ubuntu)

Modern, gentle, pleasant: what many new Linux users already know.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| U1 | **Soft and rounded** | Rounded corners (8 to 12 px), soft pastel accents, a light and a dark variant with one switch | Zorin OS (Zorin Group, from 2009) |
| U2 | **A dock at the bottom** | The Bar as a centred dock at the bottom, or on the left as in Ubuntu; running programs marked with dots | Ubuntu Dock (Canonical, 2017); Zorin OS taskbar |
| U3 | **A layout chooser** | In Settings, one click picks the Bar's layout: classic bar, dock at the bottom, dock on the left, or two panels (E2); only the shape changes | Zorin Appearance layouts (Zorin OS, about 2017 on; to be checked) |
| U4 | **Friendly first look** | Large clear icons, a calm wallpaper, generous spacing for touch | Zorin OS and Ubuntu (2009 and 2017 on) |

### Frost (after Deepin)

An animated, glassy, modern desk.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| D1 | **Blurred glass panels** | The Bar, menus and side panels blur what is behind them, with a light or dark tint | Deepin Desktop Environment (Deepin, 2015 look; to be checked) |
| D2 | **Full-screen launcher** | The Neo menu can open full screen as a grid of programs by group, with search at the top | Deepin launcher (DDE, 2015 on) |
| D3 | **A dock with two modes** | *Fashion*: a centred dock with large icons; *Efficient*: a full-width bar; switched from the Bar's menu | Deepin dock fashion and efficient modes (DDE, 2015 on; to be checked) |
| D4 | **A side control panel** | Quick settings slide in from the right edge; the full Settings stay one click away | Deepin Control Center (DDE, 2015 on) |
| D5 | **Smooth animations** | Windows and panels open and close with short animations; all off with *Reduced motion* and in the light path (O5) | Deepin (DDE) |

### GEM Look (after Atari TOS)

The Atari ST desk: simple, black and white, square.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| A1 | **Grey or green desk** | A grey patterned desk (as on the monochrome high resolution) or a green desk (as in colour), drive and trash icons on it | Atari TOS 1.0 desktop (Atari Corp., 1985) |
| A2 | **Black and white GEM windows** | 1-pixel black frames, a patterned title bar, the closer top left, the fuller top right, the sizer bottom right, scroll arrows and sliders | GEM AES windows (Digital Research, 1985) on TOS |
| A3 | **Menus that drop by themselves** | A menu opens when the pointer touches its title, no click needed (an option, off by default) | GEM drop-down menus (Digital Research, 1985) |
| A4 | **Neo GEM font** | An 8 x 16 bitmap system font drawn for Neo in the spirit of the TOS font, with Serbian Latin and Cyrillic | Atari TOS system font (1985) |
| A5 | **TOS 2 touches** | The newer desk options: icons placed freely on the desk, a darker grey 3D look for buttons | TOS 2.06 (Atari Corp., 1991) |

### MiNT Look (after FreeMiNT and N.AES)

A slightly more modern TOS, for those who know the multitasking Atari desk.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| F1 | **3D objects and colour icons** | Raised 3D buttons and colour icons, as AES 4 brought them; slightly rounded corners (2 to 3 px) | AES 4.1 (Atari, TOS 4 on the Falcon, 1992 to 1993) |
| F2 | **Iconify** | An extra title-bar gadget shrinks a window to a small icon on the desk; a click brings it back | AES 4.1 iconify (1993); MultiTOS (Atari, 1993) |
| F3 | **Window themes of the modern AES** | Calm grey frames, a choice of title-bar styles, a window list from the menu bar | N.AES (Woller Systeme, mid 1990s; to be checked); XaAES (open source, to be checked); FreeMiNT (from MiNT by Eric Smith, 1990; FreeMiNT 1998 on, to be checked) |

### Press Desk (after Calamus, for DTP)

For people who lay out pages: a clean, minimal, precise workspace.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| P1 | **White page on grey pasteboard** | Documents are white pages on a light grey pasteboard; no wallpaper, no colourful frames | Calamus (Ditek and DMC, Atari ST, 1987) |
| P2 | **Precise tool panels** | Tool panels docked at the sides with number fields in mm, pt and cicero, small exact icons | Calamus and Calamus SL (Atari ST, 1987 and 1990s; to be checked) |
| P3 | **Rulers and guides** | Rulers, guides and a baseline grid in Pero's page view and in NeoPhoto, drawn in thin, calm lines | Calamus (1987); Atari ST as a DTP machine (late 1980s) |
| P4 | **Colour stays true** | The theme itself is neutral grey and white, so it never tints what you see in a picture or on a page | DTP practice (1980s on) |

### Ideas for the default look (proposed, not decided)

The default **Neo Silver** stays as it is; Linux users like it. From these looks, three elements could also be offered in Neo Silver, each as an option in Settings: the **layout chooser** (U3), the **two panels** (E2) and the **dock modes** (D3). Vojin decides.

### What these nine looks do not change

The same rules as for the other themes: programs work the same, accessibility settings (scale, contrast, reduced motion and transparency, screen reader) win over any theme, every palette passes the contrast check in the theme file, and Linux box programs get matching GTK and Qt colours from the same file.

## Three console looks: Lilac Pad, Turbo Black and Night Cat (added 29 November 2026)

**Why** (Vojin, 29 November 2026): "Does it make sense to do Neo Geo, Atari Jaguar, Sega Master System and Genesis, and SNES themes? I would not touch PlayStation, because it is alive and the company is very protective." The Neo Geo already has its look, **Gold Cabinet** (G1 to G5 above, step 306). Three more follow here. Each is **one theme file** over the same Neo Kit ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7); programs do not change. Everything here is **[1.0]**.

All three follow the rule **Respecting console brands** ([LOOK-AND-KIT.md](LOOK-AND-KIT.md)): we take only the palette, the layout and the feel, give every look a Neo name, and use no logos, fonts, sounds or protected names of the console makers. The console names appear only in the "Inspired by" credits. **No PlayStation look is made** (Vojin, 29 November 2026): the brand is alive and its owner protects it closely.

The same consoles also get a **skin for the Arcade Hall**, chosen apart from the theme of the system, and the whole system learns to know console games ([GAMES.md](GAMES.md), *Console skins for the Arcade Hall* and *Consoles in the whole system*).

**A small preview** of the three looks and the Hall skins: [console-looks.svg](img/console-looks.svg). The demo tabs and the video come later, at a milestone.

### Lilac Pad (after the Super Nintendo)

A soft, friendly desk in the colours of the 16-bit Nintendo console and its pad.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| L1 | **Lilac and light grey** | Light grey windows, soft lilac title bars and selection, dark grey text; a dark variant with deep purple | Super Nintendo console and its US pad (Nintendo, 1991); Super Famicom (Nintendo, 1990) |
| L2 | **Four round coloured buttons** | Dialog buttons are round: confirm green, cancel red, the other choices yellow and blue. Each always has its text, so colour is never the only sign, and the colour-blind palette swaps the hues | The four face buttons of the Super Famicom and European SNES pad (Nintendo, 1990 and 1992) |
| L3 | **Shoulder keys switch tabs** | L and R on a gamepad (Ctrl+PageUp and Ctrl+PageDown on the keyboard) move between tabs, pages and screens in every Neo Kit program | The SNES pad's shoulder buttons (Nintendo, 1990) |
| L4 | **A tilted floor backdrop** (optional) | The wallpaper can lie as a floor in perspective and turn slowly. Off with *Reduced motion* and off by default on a Raspberry Pi 5 | Mode 7 graphics (Super Famicom, 1990) |
| L5 | **Soft 16-bit sounds** | Short sounds in the style of a 16-bit sampler, recorded for Neo; held back by the Calm level | 16-bit console sound (early 1990s) |

### Turbo Black (after the Sega Master System and Mega Drive / Genesis; one theme, two modes)

One theme file with two modes, picked in Settings › Look.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| T1 | **8-bit mode** | Black base, a red accent line under titles, a fine grid on the backdrop, a small bright palette, square pixel icons | Sega Master System (Sega, Mark III 1985, Master System 1986) |
| T2 | **16-bit mode** | Black with a blue accent, a chrome-like gradient on title bars, a wide bold title font drawn for Neo | Sega Mega Drive (Sega, 1988) and Genesis (1989) |
| T3 | **Sharp corners and speed** | No rounded corners anywhere; windows open with a quick slide (a plain fade with *Reduced motion*) | Sega 16-bit game menus (around 1990) |
| T4 | **Three and six buttons** | The gamepad map of the theme knows three-button and six-button pads: A to choose, B to go back, C for the menu (X, Y and Z for tabs and search) | Mega Drive pads (Sega, 1988; six-button pad 1993) |

### Night Cat (after the Atari Jaguar)

A dark, heavy desk with the rough charm of early 3D.

| # | Part of the theme | What it does | Inspired by (platform, year) |
| --- | --- | --- | --- |
| J1 | **Black and red-orange** | Deep black, red-orange accents, white text; a purple and orange variant | Atari Jaguar console and its packaging (Atari Corp., 1993; colours to be checked) |
| J2 | **Heavy bevels and soft shading** | Thick bevels, chunky edges, large soft shadows and smooth colour gradients on large surfaces, drawn by the compositor | Jaguar 3D graphics with Gouraud shading (Atari Corp., 1993) |
| J3 | **Keypad overlay** | A small 12-key panel (0 to 9, * and #) shows the shortcuts of the program in front, like the paper overlays slid into the Jaguar pad's keypad. Every program can bring its own overlay; it works with the number keys of the keyboard and of a pad | The Jaguar controller with keypad overlays (Atari Corp., 1993) |
| J4 | **The light show plays along** | When Gramophone plays music in this theme, its Concert mode uses the light-show style by default ([MUSIC.md](MUSIC.md), M7) | Virtual Light Machine (Jeff Minter, Atari Jaguar CD, 1995) |

### What these three looks do not change

The same rules as for the other themes: programs work the same, accessibility settings (scale, contrast, reduced motion and transparency, screen reader) win over any theme, every palette passes the contrast check in the theme file, and Linux box programs get matching GTK and Qt colours from the same file. No console logo, font, startup sound or jingle is used; every picture and sound is drawn or recorded for Neo.

## Retrofuture: Brass Works and Anarcho (added 30 November 2026)

Two optional looks over the same theme file (K7), both **[1.0]** and never the default; details, credits and limits in [RETROFUTURE.md](RETROFUTURE.md). Small preview: [retrofuture-looks.svg](img/retrofuture-looks.svg).

- **Brass Works** (B1 to B8, steampunk): brass, copper, walnut and green glass, valve and cog gadgets, a pressure-gauge progress bar, a gear busy pointer, gauge Meter and pocket-watch Clock, a brass Time Traveller, steam and spring effects. Inspired by: steampunk (K. W. Jeter, 1987), Jules Verne illustrations (1860s on), Babbage's Difference Engine (1822).
- **Anarcho** (X1 to X8, red and black cyberpunk): black and signal red, stencil titles, a signal-line progress bar, short glitch and scanlines (with *Reduced flashing*), zine backdrops. Inspired by: the red and black flag of anarcho-syndicalism (Spain, 1930s), punk zines (1970s on), cyberpunk (*Neuromancer*, William Gibson, 1984).
- Both put **Pass it on**, **the Library**, **Strongroom**, **Beehive** and **Station** up front; those work in every look too.
- **New for every theme:** a theme file may carry skins for the system programs (Gramophone first, then Clock, Calculator, Meter, Neo DOS, Cabinet's toolbar) and **one visualisation of its own** for Gramophone ([RETROFUTURE.md](RETROFUTURE.md), section 5; [LOOK-AND-KIT.md](LOOK-AND-KIT.md), K32). Since 2 December 2026 every theme has its row: the whole theme kit and a table of skins and visualisations for all themes are in [THEME-KIT.md](THEME-KIT.md) (steps 1051 to 1053).

## Osternostalgie: the East European space-age look (added 30 November 2026)

One optional look, **[1.0]**, never the default, low priority; details, tone rules and credits in [OSTERNOSTALGIE.md](OSTERNOSTALGIE.md). Small preview: [osternostalgie.svg](img/osternostalgie.svg).

- **Osternostalgie** (K1 to K11): poster red, cream paper, cosmic navy and case beige; windows as plastic cases with lamp gadgets and membrane-key buttons; crayon backdrops in the style of a child's space poster with lines like *To the stars!*; Neo DOS in a KC mode (blue screen, `%` prompt, 40 columns); the *five-year plan* progress bar (*Ahead of plan!*); Sputnik on the Clock with a beep beep beep; Planetarium and Laser show screensavers; Gramophone as a cassette deck; **Comrade Robi**, a tin robot who says *"Yes, comrade!"*; Dijana the cosmonaut; a *Peak 1989* card in About.
- **Tone:** a retro look about engineering, optics and space-age optimism; it neither praises nor condemns any state. No emblems, flags, hammer and sickle, party slogans or leaders; Robotron and Carl Zeiss only in the credits. Yugoslavia was not in the Eastern Bloc, so the Galaksija, the Yugo and self-management go to a later theme of their own, *Yugonostalgia*.
- Inspired by: VEB Kombinat Robotron (GDR, 1969 to 1990), the U880 Z80 clone (GDR, about 1980), KC 85 with CAOS (GDR, 1984 to 1988), the U61000 megabit chip (GDR, 1988), Sputnik 1 (USSR, 1957), Carl Zeiss Jena planetarium projectors (from 1923), East European space-age posters (1957 to the 1980s).

## Yugonostalgia: Yugoslav computers and everyday life (added 3 December 2026)

One optional look, **[1.0]**, never the default, low priority; details, tone rules and credits in [YUGONOSTALGIA.md](YUGONOSTALGIA.md). Small preview: [yugonostalgia.svg](img/yugonostalgia.svg). Apart from Osternostalgie, because Yugoslavia was non-aligned and not in the Eastern Bloc.

- **Yugonostalgia** (J1 to J11): small-car orange, mustard, olive, cream and walnut veneer; windows like 1980s radio and TV sets with piano-key gadgets; Neo DOS in a Galaksija mode (`READY`, with Orao, Pecom and TIM-011 palettes); a *push to start* busy pointer; the self-management progress bar (*Workers' council: approved*); the relay baton when copying; a TV test card and *End of programme. Good night.*; a 1980s record-label Gramophone skin; the **non-aligned window** that snaps to the middle; Dijana on the Adriatic; every language of the former Yugoslavia up front, Latin and Cyrillic.
- **Tone:** warm memory, not a political message; no flags, coats of arms or the red star, no portraits, no 1990s wars, equal warmth for every republic; brand names only in the credits.
- Inspired by: Galaksija (Voja Antonić, 1983), Lola 8 and TIM-011 (Mihajlo Pupin Institute, 1980s), Pecom (Ei Niš, 1985), Orao (PEL Varaždin, 1984), Iskra Delta Partner (1983), the Zastava small cars (1955 and 1980), the Relay of Youth (1945 to 1987), the Non-Aligned Movement (Belgrade, 1961), JRT test cards.

## The pointer (added 29 November 2026)

The pointer is part of every theme file, so a look brings its own pointer, but some rules hold in every theme:

| | What |
| --- | --- |
| **Default** | A white arrow with a **black edge**, visible on light, dark and busy backgrounds alike |
| **Accessibility variant** | A black arrow with a **white edge**; also in high contrast and the large profile |
| **Size** | **1x, 2x and 3x** in Settings › Pointer and with Win+Shift+P; drawn from vectors, so it is sharp at every size, also on HiDPI screens; the large profile starts at 2x |
| **Find it** | Optional *shake to find*: a quick shake makes the pointer big for a moment |
| **Per theme** | Workbench and AROS (the red-and-white Amiga-style arrow, Neo's own drawing), ICE (the QL pointer), Spectrum (a block cursor with BRIGHT), GEOS (a 1-bit arrow), First Desk (a classic black arrow), Gold Cabinet (a gold arrow); every themed pointer keeps an edge that contrasts with the background |
| **Busy and other shapes** | Wait, text, move, resize, link and forbidden shapes in every theme; the busy pointer shows Dijana's ball only in the Neo looks |
| **Pointer editor** | A small editor in Settings: draw your own pointer in a few colours and save it into your theme file |

Accessibility settings win over any theme: if the user chose a large or inverted pointer, a theme cannot make it smaller or remove its edge.

Inspired by: the Amiga pointer editor in Preferences (Workbench 1.0, Commodore, 1985; a hardware sprite 16 pixels wide in three colours plus transparent; the name "PointerX" given in the request is to be checked), Mac OS X cursor size (Universal Access, Mac OS X 10.4, 2005) and shake to locate (OS X 10.11 El Capitan, 2015). Coding steps 370 and 371, about 2 person-months ([FEATURES.md](FEATURES.md)).

## Roots look, Rasta and Reggae (added 30 November 2026)

An optional look in red, gold and green stripes on vinyl black, sand and palm wood, with record-crate icons, three backdrops *Roots and vinyl*, a turntable skin for Gramophone and Dijana in sunglasses and a knitted cap. Never the default. Music from the owner's label LTDFM Music Global comes only as a separate, non-GPL **Root Sounds** pack with written permission. Full plan, easter eggs and risks: [RASTA-THEME.md](RASTA-THEME.md). Inspired by: Rastafarian red, gold and green (Jamaica, from the 1930s), Jamaican sound system culture (1950s on). Coding steps 382 to 388, about 7 person-months.

Coded 3 December 2026 (steps 382 to 384): the three backdrops, Roots icons in the Neo menu, the Gramophone tile with its turntable and Dijana Roots; see *What is coded* in [RASTA-THEME.md](RASTA-THEME.md).

## Ја волим Србију, the Cyrillic look (added 3 December 2026)

A joking folk look in which everything is in Serbian Cyrillic: Čika Bre in a gunj and šajkača on the Bar, a piglet turning on the spit as the progress bar (or lamb, or gibanica and proja), Dijana in jelek and opanci, three backdrops (Šumadija, Lunch in the yard, Village fair) and the joke dictionary `РЕЧНИК`. Never the default; one click goes back to your language. Waits for step 374 (Serbian Cyrillic font). Full plan: [SRBIJA-THEME.md](SRBIJA-THEME.md). Inspired by: Srbovanje and Vukajlija (ideas only), Vuk's *Srpski rječnik* (1818). Coding steps 590 to 597, about 4 person-months.

## Nine new looks and your own pointer (23 December 2026, steps 304 to 309, 285, 316, 267, 370, 371)

| Look | Word for SETENV | What you see | Inspired by |
| --- | --- | --- | --- |
| Ambient | ambient | MorphOS grey-blue, soft titles | MorphOS Ambient (2004) |
| AmigaOS 4 | os4 | blue titles with a gradient | AmigaOS 4.1 (2008) |
| Workbench | workbench | grey-blue and orange, woven desk, square windows | AmigaOS 3.1 (1994) |
| AROS | aros | AROS grey and blue | AROS Wanderer (2000s) |
| Gold Cabinet | gold | black and gold | Neo Geo MVS cabinets (1990) |
| GEOS | geos | dotted desk, lined titles, black and white | GEOS (Berkeley Softworks, 1986) |
| Spectrum | spectrum | cyan border, four stripes on titles, `CLASH` | ZX Spectrum and Spectrum 128 (1982, 1986) |
| SymbOS | symbos | Windows-like blue titles on a CPC | SymbOS (Amstrad CPC, 2006) |
| Grey Office 2000 | office2000 | grey with blue gradient titles | Windows 2000 (2000) |

- Easy on top: View › *Choose a look…* shows all 17 looks in two columns, each with a small live picture; Win+L steps through them.
- Power underneath: `SETENV SAVE look <word>`, `LOOKMENU <n>`, `CLASH`, `ICE STIPPLE ON|OFF`, `POINTER THEME ON|OFF`, `POINTER SHOW|SET|SAVE|RESET`.
- The pointer wears each look's colours (step 370) and can be drawn by you in View › *Pointer editor* (step 371, Inspired by: the Workbench pointer editor, Amiga, 1985).

## Ten more looks, Theme Central and the time machine (24 December 2026, round 9)

| Look | Word | What you see | Power underneath |
| --- | --- | --- | --- |
| Glass | glass | the desk shows through the title bars | `GLASS SOLID ON` |
| Retro Window | retro | teal desk, grey 3D windows | `RETRO 31\|95\|ME` |
| Soft Dock | softdock | light, rounded, blue accent | |
| Frost | frost | dark frosted glass | `GLASS SOLID ON` |
| GEM Look | gem | green desk, dotted titles | `GEM DROP ON` (menus on touch) |
| MiNT Look | mint | TOS in colour, 3D | |
| Press Desk | pressdesk | grey pasteboard, rulers | |
| Lilac Pad | lilac | lilac sky, a tilted floor | |
| Turbo Black | turbo | 8-bit red grid or 16-bit chrome | `TURBO 8\|16` |
| Night Cat | nightcat | black and red-orange, heavy bevels | `NIGHTCAT PURPLE` |

- Clear Grey got the Clearlooks title bars (step 319).
- View › *Theme Central* (step 439): every colour of the look on now; a click on a chip changes it live; *Save* writes `DH0:central.theme`.
- View › *Time machine of looks* (step 440): 24 systems from 1982 (Spectrum) to 2026 (Neo Silver); `ERA 1985` gives GEM's year.
- The Gramophone (steps 312, 328, 441): `GRAMOPHONE SKIN look|wood|platinum|cdtv|cd32|3do`; it plays the look's own visualisation.
## The animated corner, sound sets and the Paper look (24 December 2026, round 10)

Every look now has a small living corner under the Meter, its own system sounds, and the Offline day has a calm look of its own.

| Step | What | End user | Power user |
| --- | --- | --- | --- |
| 600 | The animated corner: a 128 x 72 scene that moves with the effects (ten pictures a second with Full, two with Calm, still with Off) | it is on by itself; View › *The look's animation* shows its scenes | `ANIM ON\|OFF\|<scene>` (SR `ANIMACIJA`), `ENVARC:anim` |
| 601 to 608 | Scenes: Yugonostalgia (the pushed car, the council's vote, Galaksija), the piglet on the spit and the Kolo, the record at 33 and 45, cogs and steam, scanlines and zine pages, the Platinum Ball, QL colours and the Microdrive, one for the other looks | pick a look, the scene follows | `ANIM yugo`, `spit`, `roots`, `brass`, `retro`, `ball`, `ql`, `other` |
| 609 | Sound sets: Neo Silver's chime, ICE's QL beeps, Roots' marimba, the frula, chip tunes, Brass Works' horn; six moments (start, open, close, error, mail, done) | `SOUNDSET AUTO`: the sounds follow the look | `SOUNDSET <set>`, `SOUNDSET PLAY <moment> [<set>]` (SR `ZVUCI`), `ENVARC:soundset`; quiet by default |
| 610 | The corner dances to music: two pictures a beat, the frame lights on the beat, three small bars jump | play something in Wave, Ritam, Kiselina or the Gramophone | the beat comes with desk tag 48 (a0 3) |
| 577b | The Paper look of the Offline day: off-white paper, black ink, no colour, over whichever look is on | `OFFLINE ON` puts it on | `PAPER ON\|OFF` (SR `PAPIR`), `ENVARC:paper` |

Inspired by: Amiga Workbench backdrops (1985), the Windows sound schemes (Windows 3.1, 1992), AHI (Amiga, 1996), Mudita Pure (2021), Kindle's e-ink (2007).

## Demo and video

**Demo now:** [neo-themes.html](html/en/demo/neo-themes.html) shows both looks side by side: the ICE desk with a Neo BASIC window (switch ICE 4, ICE 8 and ICE High Colour; Sleep and Esc work) and the SymbOS desk with Start menu, taskbar and a tile that talks to the desk by messages. It is drawn in the browser as Neo's own artwork, not QL or SymbOS artwork. The video is made when step 267 is coded.

**Planned for the six more looks:** the same demo gains six tabs (Ambient, Workbench with AROS, AmigaOS 4, Gold Cabinet with gamepad keys, GEOS, Spectrum with the 128 menu, BRIGHT and the `CLASH` egg), and a video shows them one after another; both are made with step 309, at a milestone.

**Planned for the nine more looks:** nine more tabs in the same demo (Grey Office, Glass, Retro Window, Clear Grey, Soft Dock with the layout chooser, Frost, GEM Look with drop-on-touch menus, MiNT Look, Press Desk) and a video; both made with step 324, at a milestone.

**Planned for the three console looks:** three more tabs in the same demo (Lilac Pad with the tilted floor, Turbo Black with the 8-bit and 16-bit switch, Night Cat with the keypad overlay) and a Hall page with the skin switcher; one video for both. Made with step 381, at a milestone. Now only the small preview [console-looks.svg](img/console-looks.svg).

**Planned for Retrofuture:** two more tabs in the same demo (Brass Works with the pressure gauge and the steam puff, Anarcho with the glitch and the zine backdrop, both with Gramophone's skin and visualisation) and a video; both made with step 1047, at a milestone.

**Planned for Osternostalgie:** one more tab in the same demo (the crayon desk, the plan bar, Neo DOS in KC mode, Robi and the Sputnik beep beep beep) and a short video, EN and SR apart; made with step 418, at a milestone. Now only the small preview [osternostalgie.svg](img/osternostalgie.svg).

**Planned for Yugonostalgia:** one more tab in the same demo (the veneer desk, Galaksija mode, the pushed car, the workers' council bar, the non-aligned window) and a short video, EN and SR apart; made with step 586, at a milestone. Now only the small preview [yugonostalgia.svg](img/yugonostalgia.svg).

Also planned together with the Neo BASIC demo ([NEO-BASIC.md](NEO-BASIC.md)): the demo page is drawn in the ICE Look, and has a switch between ICE 4, ICE 8 and ICE High Colour. Made when step 267 is coded.

## Coding steps and estimate

| Step | Work |
| --- | --- |
| 267 | ICE Look and SymbOS Look. ICE: the four colour keys in the theme file, three palettes with a contrast check, stipples, square windows and QL-style gadgets and loose items in neo-gfx and Neo Kit, the ICE desk layout, the Neo QL font, pointer and sounds, optional QL keys. SymbOS: raised grey frames, the classic Bar shape with Start, compact icons, two palettes, small font. Needs steps 222 to 224 (Neo Kit gadget classes and the theme file) |
| 269 | Tiles as tasks of their own with messages (S1), windows described as data (S2), the drawing interface written down (S3), the desk's memory budget in Caretaker (S4) |
| 304 | Ambient Look and AmigaOS 4 Look: gradients, rounded corners, translucency and shadows in the compositor (with *Reduced motion* and *Reduced transparency* checks), the panel and dock shapes of the Bar, the 24-bit icon set, Reaction-style Neo Kit gadgets |
| 305 | Workbench Look with the AROS variant: 4 and 8 colour palettes, bevels and gadgets, the screen title bar and optional right-button menus, the Neo Topaz font, pattern backdrops |
| 306 | Gold Cabinet: black and gold palette, gamepad focus navigation for every Neo Kit program (shared with the Arcade Hall couch mode, step 295), integer-scaled pixel icons, title font, coin sounds |
| 307 | GEOS Look: 1-bit and 4-colour palettes, fill patterns, the page view in Cabinet Pro, small font, the light drawing path (no compositor effects) with a memory test on a Raspberry Pi 5 with 2 GB |
| 308 | Spectrum Look: an attribute-cell renderer in neo-gfx (ink, paper, BRIGHT, FLASH per 8 x 8 cell), the 15-colour palette, border and loading stripes, the 128 menu, the Neo Spectrum font, Next mode, the `CLASH` easter egg |
| 309 | The theme picker in Settings with a live preview of every look, help pages, the demo (the six looks added to the themes demo) and the video at the next milestone |
| 316 | Grey Office: grey 3D bevels, the NT 4.0 and 2000 title bars, compact spacing, the one-column Neo menu with a banner and cascades, access letters and Tab order in every Neo Kit dialog |
| 317 | Glass: blur and tint behind title bars and the Bar in the compositor (off with *Reduced transparency* and by default on a Pi 5), rounded corners, shadows, glowing caption buttons, live window previews on the Bar |
| 318 | Retro Window (lower priority): the 16 VGA colours, the program-group view in Tiles, the 95 and ME variant over the SymbOS Look frames |
| 319 | Clear Grey: Clearlooks-style controls, the Bar split into two panels, the three menus, the GTK and Qt themes checked against MATE programs |
| 320 | Soft Dock: rounded soft palette with light and dark, the dock at the bottom or on the left, the layout chooser in Settings (U3) |
| 321 | Frost: blurred panels, the full-screen launcher, the two dock modes, the side control panel, animations with *Reduced motion* checks |
| 322 | GEM Look: grey and green desks, GEM windows and gadgets, menus that drop on touch, the Neo GEM font, TOS 2 touches |
| 323 | MiNT Look: 3D objects and colour icons, the iconify gadget, title-bar styles and the window list |
| 324 | Press Desk: the pasteboard, docked tool panels with mm, pt and cicero, rulers and guides in Pero and NeoPhoto; then all nine looks in the theme picker, help pages, nine tabs in the themes demo and the video at the next milestone |
| 376 | Lilac Pad: the lilac palette with dark and colour-blind variants, round four-colour buttons with labels, L and R tab switching in Neo Kit, the optional tilted floor backdrop with the *Reduced motion* check, the sounds |
| 377 | Turbo Black: two modes in one theme file (8-bit and 16-bit), the grid backdrop and chrome title bars, the Neo wide title font, the three and six button pad maps |
| 378 | Night Cat: the palette with its purple variant, heavy bevels and gradients in the compositor, the keypad overlay panel (each program's overlay is a small file in its bundle), the light show as Concert mode default |
| 379 | Arcade Hall skins: the skin file (apart from the theme file), the skin picker in Arcade, *Follow the shelf*, seven skins: Platinum, Gold Cabinet, Silver Remote (CDTV), Blue Disc (CD32), Lilac Pad, Turbo Black, Night Cat ([GAMES.md](GAMES.md)) |
| 380 | Consoles in the whole system: console games known by their content (datatypes and the offline libretro database), the engine per console, controller profiles per console, the BIOS and firmware check, *Play in Arcade* from Cabinet, the *Consoles* shelf |
| 381 | The three looks in the theme picker, the brand check in the theme and skin tools, help pages, the demo tabs and the video at the next milestone |
| 1040 to 1047 | Brass Works (1040), Anarcho (1041), skins for system programs and one visualisation per theme (1042), then Pass it on, the Library, Strongroom, Beehive and Station, Zine mode, eggs, picker, help and demo (1043 to 1047); details in [RETROFUTURE.md](RETROFUTURE.md) |
| 412 to 418 | Osternostalgie: the look (412), Neo DOS KC mode (413), the five-year plan bar and Sputnik (414), Planetarium, Laser show and the lens (415), the cassette-deck skin (416), Comrade Robi, Dijana the cosmonaut and the eggs (417), picker, tone check, help and demo (418); details in [OSTERNOSTALGIE.md](OSTERNOSTALGIE.md) |
| 580 to 586 | Yugonostalgia: the look (580), Neo DOS Galaksija mode (581), push-to-start pointer, self-management bar and relay baton (582), test card and record-label skin (583), the non-aligned centre snap and Dijana on the Adriatic (584), eggs (585), picker, languages, tone check, help and demo (586); details in [YUGONOSTALGIA.md](YUGONOSTALGIA.md) |

About **2.5 person-months**: ICE Look 0.5 and SymbOS Look 0.5 on top of the theme file (the fonts are the largest part), and 1.5 for step 269.

The six more looks, steps 304 to 309: about **5 person-months** (Ambient and AmigaOS 4 1.5, because of the compositor effects and icons; Workbench 0.5; Gold Cabinet 1, mostly gamepad navigation; GEOS 0.5; Spectrum 1; picker, help and demo 0.5). They need steps 222 to 224 (Neo Kit and the theme file). No new programs.

The nine more looks, steps 316 to 324: about **6 person-months** (Grey Office 0.5; Glass 1, because of blur and live previews; Retro Window 0.5; Clear Grey 0.5; Soft Dock 0.75 with the layout chooser; Frost 1, because of blur and animations; GEM Look 0.5; MiNT Look 0.5; Press Desk with picker, help and demo 0.75). They need steps 222 to 224 (Neo Kit and the theme file) and the compositor effects of step 304. No new programs.

The three console looks, Hall skins and console support, steps 376 to 381: about **6 person-months** (Lilac Pad 0.5; Turbo Black 0.75, two modes; Night Cat 0.75 with the keypad overlay; Hall skins 1.5; consoles in the whole system 2; picker, brand check, help and demo 0.5). They need steps 222 to 224 (Neo Kit and the theme file), the gamepad navigation of step 306 and the Arcade Hall, steps 292 to 297. No new programs.

Retrofuture, steps 1040 to 1047: about **12 person-months** (the two looks 1.75, skins and visualisations 1.5, the rest is sharing, the Library, Strongroom, Beehive and Station; see [RETROFUTURE.md](RETROFUTURE.md)). No new programs.

See also [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [NEO-BASIC.md](NEO-BASIC.md), [CLASSIC-MAC.md](CLASSIC-MAC.md), [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).

Osternostalgie, steps 412 to 418: about **3 person-months**, low priority ([OSTERNOSTALGIE.md](OSTERNOSTALGIE.md), section 6). They need steps 222 to 224. No new programs.

Yugonostalgia, steps 580 to 586: about **3 person-months**, low priority ([YUGONOSTALGIA.md](YUGONOSTALGIA.md), section 5). They need steps 222 to 224; J11 rests on steps 372 to 374. No new programs.
