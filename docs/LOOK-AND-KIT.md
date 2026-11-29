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

See also [FEATURES.md](FEATURES.md), [AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md), [NETWORK-DATA.md](NETWORK-DATA.md), [INSTALLER.md](INSTALLER.md).
