# One look, one kit: ideas from MUI, MagicWB and Enhancer

**English** · [Srpski](LOOK-AND-KIT.sr.md) · Plan, 28 November 2026.

On the Amiga three things made programs from different authors feel like one system: **MUI** (one set of gadgets every program used, set up once by the user), **MagicWB** (one small palette that made every icon fit together) and, on AmigaOS 4, the **Enhancer Software** pack (modern classes, handlers and tools on top of the system). NBPOS takes the same idea into **Neo Kit**, so that every Neo program looks and behaves the same. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| K1 | **System gadget classes in Neo Kit** | One set of components every program uses: **ListViewer** (lazy, smooth with 100 000+ rows, sortable columns, type to find), **Tabs** inside a window, **ToolBar** (icons, text or both, by the user's choice), **ProgressBar** (with time left and Pause), **PieChart** and bar charts (for disks, Caretaker, Collection). One fix or one improvement reaches every program at once | MUI custom classes (Stefan Stuntz, Amiga, 1993); Enhancer Software classes (AmigaOS 4, 2010s) | Qt and GTK widgets, BeOS Interface Kit |
| K2 | **An SSH server as a folder** | `sftp://user@server/` in Cabinet Pro (or `MOUNT SSH:`) shows a remote computer as a named disk icon (`SERVER:`); keys from Keyring, no passwords in files; Lock lists the connection | Enhancer SSH handler for AmigaOS 4 (detail to be checked); Amiga `ftp-handler` style handlers | GVfs (GNOME), KIO (KDE), sshfs (2004), WinSCP |
| K3 | **Thumbnails as icons** | Icons are made from the file itself: a picture shows itself, a PDF its first page, a video a frame, a font a sample, a Quill document its first lines. Made through Datatypes in a sandbox, kept in a cache, switched off per folder | Enhancer DT2ICO-style tools for AmigaOS 4 (detail to be checked); Amiga datatypes (1992) | macOS Quick Look and Finder previews (2007), Windows Explorer thumbnails |
| K4 | **One notification server** | Every program, Neo or Linux box, sends notices to one system server: one look, one history, one *Do not disturb*, one per-program rule; Dijana never interrupts and the Calm level holds them back | Ringhio, the AmigaOS 4.1 notification server (2008); Enhancer notification tools | freedesktop notifications (2004), macOS Notification Center (2012), Growl (2004) |
| K5 | **Neo icons** | One 16-colour core palette that every icon uses (so they fit together), a gentle hover glow, and sizes 24, 48, 96 and 192 pixels from one vector source, sharp at every scale, high-contrast versions for accessibility | MagicWB (Martin Huttenloher, Amiga, 1993); GlowIcons (AmigaOS 3.5, 1999, and AmigaOS 4) | Tango icon guidelines (2005), macOS icon grid |
| K6 | **Iconify to the desk** | Alt-click a window's minimise gadget and the window becomes an icon on the desk instead of going to the Bar; double-click it to bring it back. Good for things you park for hours | AmigaOS 4 iconify gadget; MorphOS Ambient | classic X11 window managers (twm, 1987) |
| K7 | **One theme file** | One JSON theme file sets colours, fonts, gadget shapes, spacing and sounds for every Neo program and, as far as they allow, for Linux box programs (GTK and Qt themes generated from it); themes are shared as single files | MUI preferences (Amiga, 1993): the user set the look of every MUI program in one place | KDE colour schemes, GTK themes, Windows themes |

## Demo and video

The *One kit* tab of `docs/html/en/demo/neo-installer.html` and the second half of the video `docs/video/en/NBPOS-installer-kit-en.mp4` (SR: `neo-instaler.html`, `NBPOS-instaler-kit-sr.mp4`).

## Coding steps and estimate

After step 221 ([MORPHOS.md](MORPHOS.md)):

| Step | Work |
| --- | --- |
| 222 | Neo Kit ListViewer and Tabs, with a 100 000-row test |
| 223 | ToolBar, ProgressBar, PieChart and bar charts |
| 224 | The theme file: one JSON format, applied live to Neo Kit; GTK and Qt themes generated from it |
| 225 | Neo icons: the 16-colour core palette, the vector source, the four sizes, hover glow, high-contrast set |
| 226 | Thumbnails as icons through Datatypes, in a sandbox, with a cache |
| 227 | The notification server (also for Linux box programs through the freedesktop interface) |
| 228 | Iconify to the desk; `SSH:` and `sftp://` mounted as a disk icon |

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

Six new themes use the same theme file (K7), the same Neo Kit classes (K1) and the same Neo icons (K5); full details and credits in [THEMES.md](THEMES.md). Every one is **[lite]**.

| # | Theme | What it brings to Neo Kit | Inspired by (platform, year) |
| --- | --- | --- | --- |
| K12 | **Ambient Look** | Grey metal frames, rounded windows with gradients, the Bar as a bottom panel | Ambient (MorphOS Team, MorphOS, early 2000s; year to be checked) |
| K13 | **Workbench Look** (AROS variant) | Grey and blue, flat bevels, square corners, the Neo Topaz font, pattern backdrops, optional right-button menus | AmigaOS Workbench 3.1 (Commodore, 1994); AROS (open source, from 1995) |
| K14 | **AmigaOS 4 Look** | 24-bit icons, translucent windows, Reaction-style gadgets, a dock | AmigaOS 4.1 with ReAction and AmiDock (Hyperion, 2008) |
| K15 | **Gold Cabinet** | Black and gold, pixel-perfect icons, gamepad focus navigation in every Neo Kit program | Neo Geo MVS and AES (SNK, 1990) |
| K16 | **GEOS Look** | Black and white or four colours, fill patterns, small windows, the lightest drawing path ("retro lite") | GEOS (Berkeley Softworks, Commodore 64, 1986) |
| K17 | **Spectrum Look** | 15 colours, 8 x 8 attribute cells, border frame, BRIGHT for focus, the 128 menu, a Next mode | ZX Spectrum 128 (Sinclair Research, 1985/1986); ZX Spectrum Next (2017 to 2020) |

What Neo Kit gains for them: gradient and translucency drawing in the compositor (K12, K14), gamepad focus navigation (K15), a light path with no effects (K16) and an attribute-cell renderer (K17). **Steps 304 to 309**, about **5 person-months** ([THEMES.md](THEMES.md)).

## Nine more looks: Windows, Linux and Atari TOS (added 29 November 2026)

Nine more themes over the same theme file (K7), Neo Kit classes (K1) and Neo icons (K5); full details and credits in [THEMES.md](THEMES.md). Every one is **[lite]**. The Windows looks have Neo's own names, because Windows, Luna and Aero are Microsoft's names.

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

Three more themes over the same theme file (K7); details and credits in [THEMES.md](THEMES.md). Every one is **[lite]** and follows *Respecting console brands* below.

| # | Theme | What it brings to Neo Kit | Inspired by (platform, year) |
| --- | --- | --- | --- |
| K27 | **Lilac Pad** | Lilac and light grey, round four-colour buttons that always carry text, L and R switch tabs, an optional tilted floor backdrop | Super Famicom and Super Nintendo (Nintendo, 1990 and 1991) |
| K28 | **Turbo Black** | Black with sharp corners, two modes in one file: 8-bit (red accent, grid) and 16-bit (blue accent, chrome title bars), three and six button pad maps | Sega Master System (Sega, 1985/1986); Mega Drive / Genesis (Sega, 1988/1989) |
| K29 | **Night Cat** | Black and red-orange with a purple variant, heavy bevels and soft shading, a keypad overlay with the shortcuts of the program in front | Atari Jaguar (Atari Corp., 1993) |

What Neo Kit gains for them: tab switching by shoulder keys in every program (K27), theme modes inside one theme file (K28) and the keypad overlay panel that every program can fill (K29). **Steps 376 to 378 and 381** ([THEMES.md](THEMES.md)); the Arcade Hall skins are steps 379 and 380 ([GAMES.md](GAMES.md)).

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

**Steps 382 to 384** ([RETROFUTURE.md](RETROFUTURE.md)). K32 grows into the full theme kit T1 to T12 for every theme, steps 425 to 427 ([THEME-KIT.md](THEME-KIT.md)).

See also [FEATURES.md](FEATURES.md), [AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md), [NETWORK-DATA.md](NETWORK-DATA.md), [INSTALLER.md](INSTALLER.md).
