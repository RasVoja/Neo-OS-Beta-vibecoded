# One look, one kit: ideas from MUI, MagicWB and Enhancer

**English** · [Srpski](LOOK-AND-KIT.sr.md) · Plan, 28 November 2026.

On the Amiga three things made programs from different authors feel like one system: **MUI** (one set of gadgets every program used, set up once by the user), **MagicWB** (one small palette that made every icon fit together) and, on AmigaOS 4, the **Enhancer Software** pack (modern classes, handlers and tools on top of the system). NBPOS takes the same idea into **Neo Kit**, so that every Neo program looks and behaves the same. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| K1 | **System gadget classes in Neo Kit** | One set of components every program uses: **ListViewer** (lazy, smooth with 100 000+ rows, sortable columns, type to find), **Tabs** inside a window, **ToolBar** (icons, text or both, by the user's choice), **ProgressBar** (with time left and Pause), **PieChart** and bar charts (for disks, Caretaker, Collection). One fix or one improvement reaches every program at once | MUI custom classes (Stefan Stuntz, Amiga, 1993); sortable and multi-column lists from MUI 5 (MUI 5.0-2016R1, AmigaOS 3 and 4, 2016); Enhancer Software classes (AmigaOS 4, 2010s) | Qt and GTK widgets, BeOS Interface Kit |
| K2 | **An SSH server as a folder** | `sftp://user@server/` in Cabinet Pro (or `MOUNT SSH:`) shows a remote computer as a named disk icon (`SERVER:`); keys from Keyring, no passwords in files; Lock lists the connection | Enhancer SSH handler for AmigaOS 4 (detail to be checked); Amiga `ftp-handler` style handlers | GVfs (GNOME), KIO (KDE), sshfs (2004), WinSCP |
| K3 | **Thumbnails as icons** | Icons are made from the file itself: a picture shows itself, a PDF its first page, a video a frame, a font a sample, a Quill document its first lines. Made through Datatypes in a sandbox, kept in a cache, switched off per folder | Enhancer DT2ICO-style tools for AmigaOS 4 (detail to be checked); Amiga datatypes (1992) | macOS Quick Look and Finder previews (2007), Windows Explorer thumbnails |
| K4 | **One notification server** | Every program, Neo or Linux box, sends notices to one system server: one look, one history, one *Do not disturb*, one per-program rule; Dijana never interrupts and the Calm level holds them back | Ringhio, the AmigaOS 4.1 notification server (2008); Enhancer notification tools | freedesktop notifications (2004), macOS Notification Center (2012), Growl (2004) |
| K5 | **Neo icons** | One 16-colour core palette that every icon uses (so they fit together), a gentle hover glow, and sizes 24, 48, 96 and 192 pixels from one vector source, sharp at every scale, high-contrast versions for accessibility | MagicWB (Martin Huttenloher, Amiga, 1993); GlowIcons (AmigaOS 3.5, 1999, and AmigaOS 4) | Tango icon guidelines (2005), macOS icon grid |
| K6 | **Iconify to the desk** | Alt-click a window's minimise gadget and the window becomes an icon on the desk instead of going to the Bar; double-click it to bring it back. Good for things you park for hours | AmigaOS 4 iconify gadget; MorphOS Ambient | classic X11 window managers (twm, 1987) |
| K7 | **One theme file** | One JSON theme file sets colours, fonts, gadget shapes, spacing and sounds for every Neo program and, as far as they allow, for Linux box programs (GTK and Qt themes generated from it); themes are shared as single files | MUI preferences (Amiga, 1993): the user set the look of every MUI program in one place; gadget shapes, truecolor gradients and live changes in every open program from MUI 4 (MorphOS, MUI 4 alpha 2005) | KDE colour schemes, GTK themes, Windows themes |

## Demo and video

The *One kit* tab of `docs/html/en/demo/neo-installer.html` and the second half of the video `docs/video/en/NBPOS-installer-kit-en.mp4` (SR: `neo-instaler.html`, `NBPOS-instaler-kit-sr.mp4`).

## Coding steps and estimate

After step 221 ([MORPHOS.md](MORPHOS.md)):

| Step | Work |
| --- | --- |
| 222 | Neo Kit ListViewer and Tabs, with a 100 000-row test |
| 223 | ToolBar, ProgressBar, PieChart and bar charts **First slice done (11 December 2026)**: `neo_gfx::gadgets`, Help › Neo Kit › Gadgets, `KIT GADGETS`. |
| 224 | The theme file: one JSON format, applied live to Neo Kit; GTK and Qt themes generated from it **First slice done (11 December 2026)**: `neo_gfx::theme` (13 colours, border, bevel), `THEME LOAD` puts it on the desk live; GTK and Qt next. |
| 225 | Neo icons: the 16-colour core palette, the vector source, the four sizes, hover glow, high-contrast set **First slice done (11 December 2026)**: `neo_gfx::icons`, eight icons, Help › Neo Kit › Icons, `ICONS`. |
| 226 | Thumbnails as icons through Datatypes, in a sandbox, with a cache **First slice done (11 December 2026)**: `neo_gfx::datatypes` (a file's kind from its first bytes), the Drawer (`DRAWER <volume:>`, a window of Neo DOS's own: a QOI picture shows its thumbnail from the cache of step 302, a text its first lines, a program the Neo DOS icon), `DATATYPE <file>`; the files are read in Neo DOS, never in the desk |
| 227 | The notification server (also for Linux box programs through the freedesktop interface) **First slice done (11 December 2026)**: `NOTIFY`, a box top right for 5 s, Neo › Notifications keeps the last eight; freedesktop next. |
| 228 | Iconify to the desk; `SSH:` and `sftp://` mounted as a disk icon **First slice done (11 December 2026)**: Window › Iconify to the desk (and the right-click menu), `ICONIFY` and `ICONIFY BACK`; the icon is a small copy of the window, a double click brings it back; `SSH:` comes with the network stack |

About **11 person-months**: gadget classes 4, theme file 2, icons 2 (mostly drawing), thumbnails 1, notification server 1, iconify and SSH 1.

## ICE Look elements in the dark and high-contrast themes (added 29 November 2026)

The QL-style **ICE Look** ([THEMES.md](THEMES.md)) turned out to be very readable, so four of its rules go into the system's **dark** and **high-contrast** themes as well. ICE Look and SymbOS Look stay separate themes of their own.

| # | Rule | In the dark theme | In the high-contrast theme | Inspired by (platform, year) |
| --- | --- | --- | --- | --- |
| K8 | **Borders of at least 3 pixels** on windows, buttons and fields, so edges are seen without looking for them | 3 px, dark grey | 3 px, white | QL ICE (Eidersoft, 1985) and the QJump Pointer Environment (Sinclair QL, 1986) |
| K9 | **White text on deep black**, no grey-on-grey | text #FFFFFF on #0A0A0A for content; softer grey only for secondary labels, still above 7:1 | always #FFFFFF on #000000 | QL screen modes (Sinclair QL, 1984) |
| K10 | **One warm focus accent**: the window, field or button with the keyboard focus gets a red or orange frame, nothing else uses that colour | orange #FF8A00 | red #FF3B30, 4 px | the QL Pointer Environment's highlighted item (1986) |
| K11 | **Square corners** (radius 0 to 2 px), so frames meet and nothing blurs at the edge | 2 px | 0 px | QL ICE windows (1985) |

All values pass the contrast check in the theme file (K7); the screen reader and keyboard-only use ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md), accessibility) are not changed. **Step 285** (after the news widget, step 284 in [FEATURES.md](FEATURES.md)): the four rules in the dark and high-contrast theme files, a contrast test, screenshots for both. About **0.5 person-months**.

## Six more looks in the theme family (added 29 November 2026)

Six new themes use the same theme file (K7), the same Neo Kit classes (K1) and the same Neo icons (K5); full details and credits in [THEMES.md](THEMES.md). Every one is **[1.0]**.

| # | Theme | What it brings to Neo Kit | Inspired by (platform, year) |
| --- | --- | --- | --- |
| K12 | **Ambient Look** | Grey metal frames, rounded windows with gradients, the Bar as a bottom panel | Ambient (MorphOS Team, MorphOS, early 2000s; year to be checked) |
| K13 | **Workbench Look** (AROS variant) | Grey and blue, flat bevels, square corners, the Neo Topaz font, pattern backdrops, optional right-button menus | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (open source, from 1995) |
| K14 | **AmigaOS 4 Look** | 24-bit icons, translucent windows, Reaction-style gadgets, a dock | AmigaOS 4.1 with ReAction and AmiDock (Hyperion, 2008) |
| K15 | **Gold Cabinet** | Black and gold, pixel-perfect icons, gamepad focus navigation in every Neo Kit program | Neo Geo MVS and AES (SNK, 1990) |
| K16 | **GEOS Look** | Black and white or four colours, fill patterns, small windows, the lightest drawing path ("retro light") | GEOS (Berkeley Softworks, Commodore 64, 1986) |
| K17 | **Spectrum Look** | 15 colours, 8 x 8 attribute cells, border frame, BRIGHT for focus, the 128 menu, a Next mode | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 to 2020) |

What Neo Kit gains for them: gradient and translucency drawing in the compositor (K12, K14), gamepad focus navigation (K15), a light path with no effects (K16) and an attribute-cell renderer (K17). **Steps 304 to 309**, about **5 person-months** ([THEMES.md](THEMES.md)).

## Nine more looks: Windows, Linux and Atari TOS (added 29 November 2026)

Nine more themes over the same theme file (K7), Neo Kit classes (K1) and Neo icons (K5); full details and credits in [THEMES.md](THEMES.md). Every one is **[1.0]**. The Windows looks have Neo's own names, because Windows, Luna and Aero are Microsoft's names.

| # | Theme | What it brings to Neo Kit | Inspired by (platform, year) |
| --- | --- | --- | --- |
| K18 | **Grey Office** | Grey 3D bevels, blue title bars, compact windows, a one-column menu with cascades, access letters everywhere | Windows NT 4.0 (Microsoft, 1996); Windows 2000 (Microsoft, 2000) |
| K19 | **Glass** | Optional frosted glass, rounded corners, depth, glowing caption buttons, live window previews on the Bar (visual elements only, not the Aero stack) | Windows Vista Aero (Microsoft, 2007); Windows 7 (Microsoft, 2009) |
| K20 | **Retro Window** (lower priority) | 16 VGA colours, flat grey, program groups in Tiles, a 95/ME variant | Windows 3.1 (Microsoft, 1992); Windows 95 (1995); Windows ME (2000) |
| K21 | **Clear Grey** | Clearlooks-style controls, two panels, *Programs*, *Places* and *System* menus | GNOME 2 (2002), Clearlooks (2005), MATE Desktop (from 2011) |
| K22 | **Soft Dock** | Rounded soft palette, a dock at the bottom or left, a layout chooser for the Bar | Zorin OS (Zorin Group, from 2009); Ubuntu Dock (Canonical, 2017) |
| K23 | **Frost** | Blurred glass panels, a full-screen launcher, two dock modes, a side control panel, smooth animations | Deepin Desktop Environment (Deepin, 2015 look; to be checked) |
| K24 | **GEM Look** | Grey or green desk, black and white GEM windows and gadgets, menus that drop on touch, the Neo GEM font | Atari TOS 1.x and 2.x with GEM (Atari Corp. and Digital Research, 1985 to 1993) |
| K25 | **MiNT Look** | 3D objects, colour icons, slightly rounded, iconify gadget | FreeMiNT, N.AES and XaAES (1998 on; to be checked); AES 4.1 (Atari Falcon, 1992 to 1993) |
| K26 | **Press Desk** | White page on a grey pasteboard, docked precise tool panels with mm, pt and cicero, rulers and guides | Calamus (Ditek and DMC, Atari ST, 1987) |

What Neo Kit gains for them: blur behind panels and live window previews in the compositor (K19, K23), a Bar that can be split, docked or moved (K21, K22, K23), access letters and Tab order in every dialog (K18), an iconify gadget (K25) and precise number fields with print units (K26). **Steps 316 to 324**, about **6 person-months** ([THEMES.md](THEMES.md)).

## Three console looks (added 29 November 2026)

Three more themes over the same theme file (K7); details and credits in [THEMES.md](THEMES.md). Every one is **[1.0]** and follows *Respecting console brands* below.

| # | Theme | What it brings to Neo Kit | Inspired by (platform, year) |
| --- | --- | --- | --- |
| K27 | **Lilac Pad** | Lilac and light grey, round four-colour buttons that always carry text, L and R switch tabs, an optional tilted floor backdrop | Super Famicom and Super Nintendo (Nintendo, 1990 and 1991) |
| K28 | **Turbo Black** | Black with sharp corners, two modes in one file: 8-bit (red accent, grid) and 16-bit (blue accent, chrome title bars), three and six button pad maps | Sega Master System (Sega, 1985/1986); Mega Drive / Genesis (Sega, 1988/1989) |
| K29 | **Night Cat** | Black and red-orange with a purple variant, heavy bevels and soft shading, a keypad overlay with the shortcuts of the program in front | Atari Jaguar (Atari Corp., 1993) |

What Neo Kit gains for them: tab switching by shoulder keys in every program (K27), theme modes inside one theme file (K28) and the keypad overlay panel that every program can fill (K29). **Steps 376 to 378 and 381** ([THEMES.md](THEMES.md)); the Arcade Hall skins are steps 379 and 380 ([GAMES.md](GAMES.md)).

## The progress bar follows the theme (added 2 December 2026)

**Today, in the code:** the only progress bar in NBPOS is the one in the *Hello* window (`user/hello-window`): a fixed amber bar (`#C86F00`) that fills in ten steps. It does **not** follow the theme yet, and the boot self-test checks that exact colour. The Neo Kit **ProgressBar** (K1) is planned for step 223 and the theme file (K7) for step 224; this section says how the bar takes its look from the theme and how you change it yourself.

| # | What | How it works | Inspired by (platform, year) |
| --- | --- | --- | --- |
| PB1 | **The bar is drawn by the theme** | Keys in the theme file: `progress.track`, `progress.fill`, `progress.border`, `progress.radius`, `progress.height`, `progress.style`. Every program that uses the Neo Kit ProgressBar changes with the look at once, Linux box programs too through the generated GTK and Qt colours | MUI preferences (Amiga, 1993); GTK and Qt themes |
| PB2 | **A style for every look** | Neo Silver: smooth fill with soft stripes; Grey Office: blue segmented blocks; Glass: a green fill with a moving shine; Retro Window: flat blocks; Workbench: flat blue fill; ICE: stipple; GEOS: fill pattern; Spectrum: loading stripes in the border; Gold Cabinet: gold segments; Clear Grey, Soft Dock and Frost: rounded smooth fill | Mac OS 8 Platinum (Apple, 1997); Windows NT 4.0 and 2000 (Microsoft, 1996 and 2000); Windows Vista and 7 (Microsoft, 2007 and 2009); ZX Spectrum tape loading (Sinclair Research, 1982) |
| PB3 | **Your own bar** | Settings, *Look*, *Progress bar*: "as the theme" (default) or any style from any look, your own colour, thickness, and what is written in it (percent, time left, both, nothing). Kept in `ENV:` with the other settings, so it survives a theme change and an update | Customisable gauges in MUI (Amiga, 1993); KDE Plasma colour schemes (2014) |
| PB4 | **When the time is not known** | A moving stripe ("barber pole") or a block that walks back and forth; with *Reduced motion* on it stays still and says "Working..." in words | Mac OS barber pole (Apple, 1980s/1997); Windows marquee bar (Microsoft, 2000s) |
| PB5 | **Progress where you look** | The program's button on the Bar fills too, so a long copy is seen from another window; Neo DOS draws a text bar `[#####.....] 50%` in the theme's colours; Dijana can walk along a long bar (off with *Calm*) | Windows 7 taskbar progress (Microsoft, 2009); Unity launcher (Canonical, 2010) |
| PB6 | **Accessibility and fun** | High contrast always wins over the theme (solid fill, 3 px border); the screen reader says every 10 percent; the *Life of Brian* line under long bars ([EASTER-EGGS.md](EASTER-EGGS.md)) works with every style | WCAG 2.0 (2008) |
| PB7 | **The bar follows the resident too** | The theme gives the bar its colours and shape; the resident on duty adds its own touch: with Dijana she walks along the bar and sits at the end when it is done, with a guest resident the fill can move to the beat of Gramophone. A resident package can bring its own bar detail (a sprite on the fill, a done animation), drawn only from system events. Off with *Calm* and *Reduced motion* | Residents ([RESIDENTS.md](RESIDENTS.md)); themed progress bars above |

**Coding steps:** **436** the themed ProgressBar in Neo Kit (theme keys, the styles above, unknown time, reduced motion, screen reader, the setting in `ENV:`), after steps 223 and 224; **437** progress on the Bar button and in Neo DOS, and the *Hello* window takes its bar colour from the theme (with the boot self-test changed to read the colour from the theme, not a fixed value). About **1 person-month**. Demo and video: a progress bar tab in the themes demo, made at the next milestone (render rule).

## Respecting console brands (added 29 November 2026)

Rule set by Vojin, 29 November 2026. It holds for every theme of the system, every Arcade Hall skin, the Disc mode skins of Gramophone, and the demos and videos that show them.

1. **We take only the palette, the layout and the feel.** Never the artwork itself.
2. **Every look and skin has a Neo name** (Gold Cabinet, Lilac Pad, Turbo Black, Night Cat, Silver Remote, Blue Disc). The name of a console or its maker appears only in the "Inspired by" credit, as a plain fact of where the idea came from.
3. **No logos, wordmarks, mascots or game characters; no original fonts, start sounds, jingles, boot animations or box art.** Every picture, font and sound is drawn or recorded for Neo.
4. **No protected names in the product.** Theme and skin files, menus and Settings show only the Neo name; the credit is in the info panel.
5. **No ROMs, BIOS or firmware are shipped.** Only what the owners allow to be shared freely (the free ROMs on mamedev.org, the Spectrum ROMs that Amstrad allows) comes with Neo.
6. **Living, protective brands are left out.** No PlayStation look or skin is made (Vojin, 29 November 2026): the brand is alive and its owner protects it closely. The same holds for consoles on sale today, unless the owner allows it.
7. **If a brand owner asks, the look is changed or removed**, without argument.
8. **A check in the tools.** The theme and skin tools warn when a file uses a name from a list of protected names, and the theme picker shows the credit next to each look (step 381).

## Retrofuture looks and program skins (added 30 November 2026)

| # | Theme | What it brings to Neo Kit | Inspired by (platform, year) |
| --- | --- | --- | --- |
| K30 | **Brass Works** | Plate frames with rivets, valve, lens and cog gadgets, a gauge style for every progress bar and meter | Steampunk (K. W. Jeter, 1987); Babbage's Difference Engine (1822) |
| K31 | **Anarcho** | Stencil titles, diagonal title stripes, a signal-line progress style, the *Reduced flashing* check for every effect | Anarcho-syndicalist red and black (1930s); punk zines (1970s); cyberpunk (1984) |
| K32 | **Program skins and one visualisation** (for every theme) | A `skins/` part of the theme file for Gramophone, Clock, Calculator, Meter, Neo DOS and Cabinet's toolbar; one visualisation per theme. A skin changes only the look, never the controls, keys or access names | Winamp skins and AVS (Nullsoft, 1997 and 2000); Sonique (1998); MilkDrop (2001) |

**Steps 1040 to 1042** ([RETROFUTURE.md](RETROFUTURE.md)). K32 grows into the full theme kit T1 to T12 for every theme, steps 1051 to 1053 ([THEME-KIT.md](THEME-KIT.md)).

## From MUI 4 and MUI 5 (added 10 December 2026)

The owner asked (10 December 2026) to take everything possible and sensible from **MUI 4** (MorphOS, and AmigaOS 3 and 4) and **MUI 5** (AmigaOS 3 and 4), not only from the MUI of 1993. Everything goes into **Neo Kit** and the programs that already exist; no new program. Each item has a place in a menu, as the rule asks.

| # | Feature in NBPOS | What it does | Menu | Inspired by (platform, year) |
| --- | --- | --- | --- | --- |
| K33 | **Edit in the list** | F2 or a slow second click edits a cell in place (rename in Cabinet Pro, change a DreamCatcher field); column widths are remembered per window; columns are reordered by dragging their titles | Edit > Rename / Edit cell (F2) | MUI 5 inline editing in lists and fixed column widths (MUI 5.0-2016R1, AmigaOS 3 and 4, 2016) |
| K34 | **Tabs you open, close and move** | Tabs get a + button and a close button, middle-click closes, tabs and ToolBar buttons are reordered by dragging (Cabinet Pro, Quill, Neo DOS windows) | File > New tab (Ctrl+T), Window > Close tab (Ctrl+W) | MUI 4 Title class (MorphOS and AmigaOS 4, by 2012); MUI 5 reordering of groups (2016) and new pages in Title (2021) |
| K35 | **Lamp** | A small status light (on, waiting, error, off) for network in Meter, recording in Broadcast, a server in Caretaker; colours from the theme, always with a shape and a word for colour-blind users. Serbian angle: an optional *Iskra* style, the round panel lamps of Yugoslav radio and measuring devices | View > Status lamps | MUI 4 Lamp class (MorphOS and AmigaOS 4, by 2012) |
| K36 | **Link gadget** | A clickable link in any Neo Kit window (About, Help, Settings), reachable by keyboard, shows the address before it opens in the web program | (inside the windows that use it) | MUI Hyperlink class (MUI 4.0-2015R2, AmigaOS 3 and 4, 2015) |
| K37 | **One About window** | Help > About in every Neo program is the same Neo Kit window: version, authors, licence (GPLv3), translators and the program's own *Inspired by* list, in SR (Latin and Cyrillic) and EN | Help > About (program) | MUI 4 About class (by 2012); the About MUI window (Amiga, 1993) |
| K38 | **Work in the background** | A Neo Kit helper runs a long job outside the window, so the window never freezes; it feeds the ProgressBar (time left, Pause) and the Bar button | View > Background jobs | MUI 4 Process class (MorphOS and AmigaOS 4, by 2012) |
| K39 | **One colour picker** | Wheel, RGB and HSV sliders, hex code, eyedropper, recent colours and the theme's palette, the same in Settings, Quill and NeoPhoto's Neo side; a ready *Pirot kilim* palette (Serbian angle) | Edit > Pick colour | MUI 4 colour requester (MorphOS, MUI 4 alpha 2005) |
| K40 | **Button sets and sort arrows in the theme** | A theme file can bring its own button pictures (normal, pressed, default, off) and list sort arrows; every look has a ready set, plus an *Iskra* set with knobs like Yugoslav radio and TV sets for the Yugonostalgia look | Settings > Look > Buttons | MorphOS 3.10 MUI button sets (2018); MUI 5 sort arrows from user images (2021) |
| K41 | **Soft frame in every window** (added 11 December 2026, step 696) | `neo-ui.library` gives every window, requester, menu and Neo DOS window rounded corners, smooth edges, a soft shadow and rounded buttons; the radius and the MUI frame and button settings come from the theme file and hold for all programs; square looks (ICE, Workbench, Turbo Black) keep 0 px; a *Square and sharp* switch | Settings > Look > Corners and shadows | MUI frame and image settings (Stefan Stuntz, Amiga, 1993); KDE Plasma 5 Breeze (KDE, 2014); libadwaita (GNOME 42, 2022) |

Also credited, already in the plan: the theme file is applied live to every open Neo program (step 224), as MUI 4 did (*all MUI programs react in realtime on preference changes*, MUI 4 alpha, MorphOS, 2005).

Not taken: the MUI 5 Textdata class for UTF-8 (Neo Kit is UTF-8 from the start), the MUI 4 Rawimage class (an inner detail), the MUI 4 image browser (Album and the Settings picture picker already do it).

**Coding steps 617 to 619**, after steps 222 to 224 and 436: **617** edit in the list, tabs and ToolBar by drag, button sets and sort arrows (K33, K34, K40); **618** Lamp, link gadget and the one About window (K35 to K37); **619** background work and the colour picker (K38, K39). About **3.5 person-months**. **Step 696** (K41, the soft frame in every window, 1.5 pm) is in group 2 of [ROADMAP-1.0.md](ROADMAP-1.0.md). Demo tab and video at the next milestone, as the render rule says.

See also [FEATURES.md](FEATURES.md), [AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md), [NETWORK-DATA.md](NETWORK-DATA.md), [INSTALLER.md](INSTALLER.md).

## Soft controls (S-184, 31 December 2026)

The owner's S-184 test: the buttons by Dijana on the Bar (the Quick panel, look, language and layout buttons, the temperature) looked "very rough for today's round, styled UX". Now, in every look that is not square by design: rounded Bar buttons and the next look's colours as round dots, round task buttons, pill buttons, a segmented control for two or three choices (one rounded track, the chosen part a pill inside it), round switches with a round knob, rounded drop-down lists, round dots in the Quick panel. ICE, the bevelled and the square looks (Classic, AROS, GEM and the like) keep their square boxes, as their machines had. Candy and Night Neon keep their own gel and neon buttons. One helper (`soft_box` in the display service) draws them all. Inspired by: Mac OS X Aqua (2001), KDE Breeze (2014), MUI 5 (MorphOS, 2015).
