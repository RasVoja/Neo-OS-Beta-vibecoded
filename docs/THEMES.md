# Themes: one theme file, many looks: ICE, SymbOS, Ambient, Workbench, AmigaOS 4, Gold Cabinet, GEOS and Spectrum

**English** · [Srpski](THEMES.sr.md) · Plan, 29 November 2026.

Every look of NBPOS is **one theme file** (JSON) that sets colours, fonts, gadget shapes, spacing and sounds for every Neo program at once, and as far as they allow for Linux box programs ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7, step 224). A theme is a file you can share. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers.

## The themes

| Theme | What it looks like | Inspired by (platform, year) | Where it is planned |
| --- | --- | --- | --- |
| **Neo Silver** (default) | Calm silver-grey windows, Neo icons with one 16-colour core palette | Classic Mac OS Platinum (Mac OS 8, 1997); MagicWB (Amiga, 1993) | [FEATURES.md](FEATURES.md), [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K5 |
| **First Desk** | Striped title bars, close and zoom boxes, classic menus | Lisa Office System (Apple, 1983), System 7 (Apple, 1991) | [CLASSIC-MAC.md](CLASSIC-MAC.md) C1 |
| **Crystal** | Glassy, light, for the Crystal style; its resident is the Snake | Neo's own | [FEATURES.md](FEATURES.md), [RESIDENTS.md](RESIDENTS.md) |
| **High contrast** (light and dark) | Strong contrast, colour-blind-safe palettes, also in Neo DOS and the boot screens | Accessibility guidelines (WCAG 2.0, 2008) | [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) |
| **ICE Look** (new) | A Sinclair QL desk: paper and ink colours, square QL windows with a coloured border, top-bar gadgets for move, resize and sleep, a QL-style bitmap font | QL ICE (Eidersoft, Sinclair QL, 1985); QJump Pointer Environment (Tony Tebby, Sinclair QL, 1986 on); Window Manager 2 high colour (Marcel Kilgus, SMSQ/E, 2000s, to be checked) | This page |
| **SymbOS Look** (new) | A compact 8-bit take on the Windows 95 desk: grey raised windows, a blue title bar, a Start button and a taskbar, small sharp icons | SymbOS (Jörn "Prodatron" Mika, Amstrad CPC, from 2006; later MSX, Amstrad PCW and Enterprise, years to be checked), which itself took the look of Windows 95 (Microsoft, 1995) | This page |
| **Ambient Look** (new) | MorphOS: grey metal surfaces, rounded windows with gradients, a panel at the bottom | Ambient (MorphOS Team, MorphOS, early 2000s; year to be checked) | This page |
| **Workbench Look** (new, with an AROS variant) | The classic Amiga desk: grey and blue, flat bevelled edges, a Topaz-like font, pattern backdrop | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (open source, from 1995) | This page |
| **AmigaOS 4 Look** (new, Reaction) | Modern Workbench: 24-bit icons, translucent windows, Reaction gadgets, a dock | AmigaOS 4.1 (Hyperion, 2008) | This page |
| **Gold Cabinet** (new) | Black and gold arcade cabinet, pixel-perfect icons, bigger elements for a gamepad | Neo Geo MVS and AES (SNK, 1990) | This page |
| **GEOS Look** (new, "retro lite") | Small windows, black and white or four colours, fill patterns, the lightest look | GEOS (Berkeley Softworks, Commodore 64, 1986) | This page |
| **Spectrum Look** (new) | Black screen, 15 Spectrum colours, 8 x 8 attribute cells, the border as a frame, BRIGHT for emphasis, a Next mode | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 to 2020) | This page |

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
| S3 | **One drawing interface over any screen** | neo-gfx keeps one small drawing interface (rectangles, lines, text, pictures) that does not depend on the graphics hardware: the same desk on VGA, GOP, ramfb on ARM and a GPU compositor. This is already how the Lite desk runs on x86_64 and AArch64; the rule is now written down | SymbOS: the same desktop on the Amstrad CPC, MSX, PCW and Enterprise through one screen layer (details to be checked) |
| S4 | **Small is a feature** | A memory and speed budget for the desk itself: the basic desk with Dijana, the Bar and three tiles must start and stay smooth on a Raspberry Pi 5 with 2 GB; Caretaker shows what the desk itself uses | SymbOS running a full multitasking desktop in 128 KB (Amstrad CPC 6128, 2006) |

## Six more looks: Ambient, Workbench, AmigaOS 4, Gold Cabinet, GEOS and Spectrum (added 29 November 2026)

**Why** (Vojin, 29 November 2026): more looks from the systems NBPOS learns from, and "an advanced Spectrum theme à la ZX128 and Spectrum Next". Each look is **one theme file** over the same Neo Kit ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), K7): programs do not change, only the drawing. All artwork, icons, fonts and sounds are drawn for Neo in the spirit of the original; no original artwork, ROM fonts or logos are copied. Everything here is **[lite]**.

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

### GEOS Look ("retro lite")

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

## The pointer (added 29 November 2026)

The pointer is part of every theme file, so a look brings its own pointer, but some rules hold in every theme:

| | What |
| --- | --- |
| **Default** | A white arrow with a **black edge**, visible on light, dark and busy backgrounds alike |
| **Accessibility variant** | A black arrow with a **white edge**; also in high contrast and the large profile |
| **Size** | **1x, 2x and 3x** in Settings › Pointer and with Neo+Shift+P; drawn from vectors, so it is sharp at every size, also on HiDPI screens; the large profile starts at 2x |
| **Find it** | Optional *shake to find*: a quick shake makes the pointer big for a moment |
| **Per theme** | Workbench and AROS (the red-and-white Amiga-style arrow, Neo's own drawing), ICE (the QL pointer), Spectrum (a block cursor with BRIGHT), GEOS (a 1-bit arrow), First Desk (a classic black arrow), Gold Cabinet (a gold arrow); every themed pointer keeps an edge that contrasts with the background |
| **Busy and other shapes** | Wait, text, move, resize, link and forbidden shapes in every theme; the busy pointer shows Dijana's ball only in the Neo looks |
| **Pointer editor** | A small editor in Settings: draw your own pointer in a few colours and save it into your theme file |

Accessibility settings win over any theme: if the user chose a large or inverted pointer, a theme cannot make it smaller or remove its edge.

Inspired by: the Amiga pointer editor in Preferences (Workbench 1.0, Commodore, 1985; a hardware sprite 16 pixels wide in three colours plus transparent; the name "PointerX" given in the request is to be checked), Mac OS X cursor size (Universal Access, Mac OS X 10.4, 2005) and shake to locate (OS X 10.11 El Capitan, 2015). Coding steps 370 and 371, about 2 person-months ([FEATURES.md](FEATURES.md)).

## Demo and video

**Demo now:** [neo-themes.html](html/en/demo/neo-themes.html) shows both looks side by side: the ICE desk with a Neo BASIC window (switch ICE 4, ICE 8 and ICE High Colour; Sleep and Esc work) and the SymbOS desk with Start menu, taskbar and a tile that talks to the desk by messages. It is drawn in the browser as Neo's own artwork, not QL or SymbOS artwork. The video is made when step 267 is coded.

**Planned for the six more looks:** the same demo gains six tabs (Ambient, Workbench with AROS, AmigaOS 4, Gold Cabinet with gamepad keys, GEOS, Spectrum with the 128 menu, BRIGHT and the `CLASH` egg), and a video shows them one after another; both are made with step 309, at a milestone.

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

About **2.5 person-months**: ICE Look 0.5 and SymbOS Look 0.5 on top of the theme file (the fonts are the largest part), and 1.5 for step 269.

The six more looks, steps 304 to 309: about **5 person-months** (Ambient and AmigaOS 4 1.5, because of the compositor effects and icons; Workbench 0.5; Gold Cabinet 1, mostly gamepad navigation; GEOS 0.5; Spectrum 1; picker, help and demo 0.5). They need steps 222 to 224 (Neo Kit and the theme file). No new programs.

See also [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [NEO-BASIC.md](NEO-BASIC.md), [CLASSIC-MAC.md](CLASSIC-MAC.md), [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).
