# Themes: one theme file, many looks, and the new ICE Look and SymbOS Look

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

## Demo and video

**Demo now:** [neo-themes.html](html/en/demo/neo-themes.html) shows both looks side by side: the ICE desk with a Neo BASIC window (switch ICE 4, ICE 8 and ICE High Colour; Sleep and Esc work) and the SymbOS desk with Start menu, taskbar and a tile that talks to the desk by messages. It is drawn in the browser as Neo's own artwork, not QL or SymbOS artwork. The video is made when step 267 is coded.

Also planned together with the Neo BASIC demo ([NEO-BASIC.md](NEO-BASIC.md)): the demo page is drawn in the ICE Look, and has a switch between ICE 4, ICE 8 and ICE High Colour. Made when step 267 is coded.

## Coding steps and estimate

| Step | Work |
| --- | --- |
| 267 | ICE Look and SymbOS Look. ICE: the four colour keys in the theme file, three palettes with a contrast check, stipples, square windows and QL-style gadgets and loose items in neo-gfx and Neo Kit, the ICE desk layout, the Neo QL font, pointer and sounds, optional QL keys. SymbOS: raised grey frames, the classic Bar shape with Start, compact icons, two palettes, small font. Needs steps 222 to 224 (Neo Kit gadget classes and the theme file) |
| 269 | Tiles as tasks of their own with messages (S1), windows described as data (S2), the drawing interface written down (S3), the desk's memory budget in Caretaker (S4) |

About **2.5 person-months**: ICE Look 0.5 and SymbOS Look 0.5 on top of the theme file (the fonts are the largest part), and 1.5 for step 269.

See also [LOOK-AND-KIT.md](LOOK-AND-KIT.md), [NEO-BASIC.md](NEO-BASIC.md), [CLASSIC-MAC.md](CLASSIC-MAC.md), [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md).
