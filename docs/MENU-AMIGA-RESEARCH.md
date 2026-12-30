# Menus from the Amiga world: research for the Neo menus

**English** · [Srpski](MENU-AMIGA-RESEARCH.sr.md) · Research, 23 December 2026; steps 950 to 959 added the same day after the owner's answer (section 5). Docs only, no code changed.

The owner (23 December 2026): *"user additions to the menus are not a bad idea; look at Amiga MagicMenu 2.x and 3.x on GitHub and Aminet, take shadow, custom and pop-up menus and everything that makes sense, read the readmes and the GitHub code. Look at VisualPrefs and NewIcons."*

NBPOS already has the right-click menu (step 613, first part done) and the menu bar at the top (step 614, first part done), both drawn by `user/display`. Everything below would grow those two, plus Prefs (step 699) and `neo-ui.library` (step 696), following the rule "grow a program before adding one" and the modularity rule (shared code in `LIBS:`, settings in `ENVARC:`).

## 1. What was read

| Program | Version read | Authors | Licence | Source | Read |
| --- | --- | --- | --- | --- | --- |
| **MagicMenu 2.x** | 2.35 (20 March 2002, last 2.x) | Martin Korndörfer, Olaf Barthel, Stephan Rupprecht, Jens Langner | **GPL-2.0-or-later** (opened 1 June 2009) | [github.com/jens-maus/magicmenu](https://github.com/jens-maus/magicmenu), [Aminet util/wb/MagicMenu_2.35](https://aminet.net/package/util/wb/MagicMenu_2.35), [SourceForge](https://sourceforge.net/projects/magicmenu/) | `COPYING`, `src/prefs.h`, `docu/MagicMenu.guide` (all prefs pages), `ChangeLog` |
| **MagicMenu 3.x** | 3.0 (22 July 2026), 3.1 (15 August 2026) | same, plus Jan Zahurancik (AmiKit) | **GPL-2.0-or-later** | [github.com/AmiKit/MagicMenu](https://github.com/AmiKit/MagicMenu), [Aminet util/wb/MagicMenu_3.1](http://generic.aminet.net/package/util/wb/MagicMenu_3.1), [amiga-news.de](https://www.amiga-news.de/en/news/AN-2026-08-00086-EN.html) | `LICENSE`, `README.md` |
| **popupmenu.library** (pop-up menus) | 10.11 (2026, amigazen project); 10.10 by the author | Henrik Isaksson (1996-2002), amigazen project | **BSD-2-Clause** (the author allowed "any licence" when giving the source to AROS) | [github.com/amigazen/popupmenu.library](https://github.com/amigazen/popupmenu.library); also in AROS `workbench/libs/popupmenu` | `LICENSE.md`, `README.md`, `CHANGELOG.md`, the `PM_` tags in `SDK/` |
| **ToolsMenu** (user's own menu entries) | 1.11.4 (27 September 2024) | Kim Fastrup Larsen | not stated on Aminet | full source in the archive | [Aminet readme](https://se.aminet.net/util/cdity/ToolsMenu.readme) |
| **MyMenu** | 1.0 (8 March 1998) | Ralf Stecher | not stated | source in the archive | [Aminet](https://mos.aminet.net/package/util/wb/MyMenu) |
| **WBMenuEditor** (editor for AmigaOS 3.2 MenuTools) | 1.0 | C.R.A.N.E (TecniMan) | not stated | JavaScript source in the archive | [Aminet readme](https://aminet.net/util/wb/WBMenuEditorV1.0.readme) |
| **UserMenus** | 1.01 (19 February 2023) | Nathan Hesterman | not stated | no source | [Aminet](https://pup.aminet.net/package/util/wb/UserMenus) |
| **NewIcons** | 4.6 (23 June 1999) | Nicola Salmoria (first), Eric Sauvageau, Phil Vedovatti | "totally free", no formal licence | only DefIcons prefs and ShowNI source | [Aminet util/wb/NewIcons46](https://aminet.net/package/util/wb/NewIcons46) |
| **VisualPrefs** | 1.5k (20 October 2001) | Massimo Tantignone | **shareware** | no source | [Aminet readme](https://generic.aminet.net/util/wb/VisualPrefs.readme) |

**"Shadow" and "Custom" menus:** no Amiga tool named *ShadowMenu* turned up on Aminet or GitHub, and `CUSTOMMENU` on Aminet is a CNet BBS add-on, not a desktop menu tool. So this page reads them as the *features*: drop shadows (MagicMenu, popupmenu.library) and custom, user-made menus (ToolsMenu, MyMenu, MenuTools, UserMenus). The owner confirmed this the same day (section 5).

## 2. Features, one table per source

**Neo fit:** *yes* = fits 1.0 next to steps 613/614/696/699; *later* = 1.1 or with Effects; *no* = not needed or does not fit. Each line has the Serbian angle (project rule).

### 2a. MagicMenu 2.x and 3.x (GPL-2.0-or-later, may be reused)

| ID | Feature | What it does | Neo fit | Serbian angle |
| --- | --- | --- | --- | --- |
| MM1 | **Sticky menus** | The menu opens on the right button and stays open after you let go; press again to close | yes | Setting reads *"Meni ostaje otvoren"*, good for older users who can't hold a button |
| MM2 | **Smart select** | Menu stays open, items are picked with the left button | yes | Default in the Kids' profile and with ACCESS (steps 150-154) |
| MM3 | **Pull-down or pop-up by pointer position** | In the top bar you get a pull-down; anywhere else the same menus pop up under the pointer | yes | Sample menus in the demo use *Datoteka, Uredi, Prikaz* in both scripts |
| MM4 | **Keyboard control** | A hotkey (Amiga: Right Amiga + Space or Right Amiga + Right Alt) opens the menus; arrows, Enter, Esc | yes | Neo: Win + Space is the command palette, so the menu key would be **Win + Right Alt** (like Right Amiga + Right Alt); works with the Serbian layout, letters Č Ć Š Ž Đ as shortcuts |
| MM5 | **Three looks: flat, old 3D, multicolour 3D** (MagicWB) | Menu drawing follows a style, with its own checkmark and Amiga-key images | yes | Each Neo look brings its menu style; the Roots and Osternostalgie looks get their own checkmark picture |
| MM6 | **Drop shadows, adjustable** (3.x: 1-10 px, 1-100 %) | Shadow under menus; on truecolour it darkens the real pixels | yes | Shadow follows the Effects profile: *Isključeno / Mirno / Puno* |
| MM7 | **Transparency and background picture** | Menu background shines through, or shows an image (also transparent) | later | Background picture can be a *ćilim* (Pirot rug) pattern in the folk look |
| MM8 | **Opening delay** (3.x: 0-1000 ms) | Submenus open only when the mouse rests, so big menus don't flicker | yes | Slider label *"Sačekaj pre otvaranja"* |
| MM9 | **Separator style: dent or gap** | Short indented line, or a line across the whole menu | yes | Small thing; the folk look can use a *vez* (embroidery) line |
| MM10 | **Submenu marker** | An arrow on items that have a submenu | yes | Arrow side follows the text direction, same in Cyrillic |
| MM11 | **Highlight disabled items** | Greyed items also light up under the pointer, for a steady look | yes | Under ACCESS (steps 150-154): with a spoken *"nedostupno"* |
| MM12 | **Bypass key** | Holding Alt or Ctrl while opening shows the plain system menu | yes | A safe way out when a theme breaks; told in *Prva pomoć* |
| MM13 | **Ctrl toggles 3D/flat while open** | Quick switch of look inside an open menu | no | Too hidden; Win+L already changes the look |
| MM14 | **Own settings for pull-down and pop-up, Prefs that grey out what can't apply, bubble help** (3.x) | Two columns side by side; switching something off greys its sliders | yes | In Prefs (step 699): every row has an SR/EN bubble |
| MM15 | **Non-blocking menus** | The screen keeps updating while a menu is open; no freeze | yes (rule) | Neo's compositor already does it; write it down as a rule |
| MM16 | **Verify and fix patches** | Guards MagicMenu's OS patches against other patches | no | Neo menus are native, nothing to patch |
| MM17 | **Own banner picture in Prefs** (`magicmenuprefs.pic`) | User picture on top of the editor | later | Dijana on the banner by default |

### 2b. popupmenu.library (BSD-2-Clause, may be reused)

| ID | Feature | What it does | Neo fit | Serbian angle |
| --- | --- | --- | --- | --- |
| PM1 | **A menu library for every program** | One shared library draws pop-up and pull-down menus for all programs, set up from one prefs file | yes | As part of `neo-ui.library` in `LIBS:`, with Amiga name `popupmenu.library` as an alias |
| PM2 | **Icons and pictures in items** | Small icon beside the text, also selected/unselected states | yes | Icons from the Neo set; the Serbian flag next to the language item |
| PM3 | **Multi-select** | Tick several check items without the menu closing | yes | Good for *Prikaz* options (show hidden, show sizes) |
| PM4 | **Mutual-exclude groups** | Picking one item clears the others in the group | yes | Script choice *ćirilica / latinica* as a pair |
| PM5 | **Submenus built when opened** (`PM_SubConstruct`, `PM_AbortHook`) | A submenu fills itself only when opened: recent files, Wi-Fi networks, disks | yes | *Skorašnji dokumenti*, *Wi-Fi mreže* and *Diskovi* with Serbian names |
| PM6 | **Insert and remove items at runtime** | Programs add and take away their entries | yes | Step 613 already wants it (Open, Info, Crunch, *Prevedi*) |
| PM7 | **Menus in the window's title bar** ("windowbar") | Pull-down drops from the window itself, not the screen bar | later | For people who switch the top bar off (`SETENV menubar off`) |
| PM8 | **Tooltip / hint box** (`PM_HintBox`) | Short hint when the pointer rests, gone when it moves | yes | Dijana's tips can use the same box |
| PM9 | **Locale hook** (`PM_LocaleHook`, `PM_StringID`) | Menu text from a catalogue by ID | yes | SR latin, SR Cyrillic and EN from one ID; ties to the Language SDK (1.1) |
| PM10 | **Bold, italic, shadow, outline text; colour box items** | Styled item text and colour swatches | yes | Colour box for the colour picker (K-list, step 617-619) |
| PM11 | **Open/close animations** (Fade, Pixels, Rez/Derez) | Menus dissolve in and out | later | With Effects *Puno* only; a *Rez* effect fits the retro looks |
| PM12 | **Toast notices with stacking animation** (10.11) | Pop-up notices that slide when one goes away | no | Neo has Lampica on the Bar already |
| PM13 | **Shadow intensity, depth, "real shadow" off** | Shadow strength and limits | yes | Same as MM6 |

### 2c. User's own menu entries: ToolsMenu, MyMenu, MenuTools + WBMenuEditor, UserMenus (licences not stated: inspiration only)

| ID | Feature | What it does | Neo fit | Serbian angle |
| --- | --- | --- | --- | --- |
| UM1 | **User entries in a Tools menu** | The user adds programs, scripts and documents to a *Tools* menu at the top | yes | Menu name **Alati / Tools**; first sample entries *Kalkulator*, *Pero*, a Neo DOS script |
| UM2 | **Selected icons go along as arguments** | Pick files in Cabinet, then a Tools entry: the program gets those files | yes | Example: *"Pošalji na štampač"* for selected PDFs |
| UM3 | **Documents open with their own program** | A document in the menu opens with its default tool | yes | Works with the datatypes; the sample is a Serbian recipe file |
| UM4 | **Own menus and submenus** (MenuTools in AmigaOS 3.2) | Not only Tools: the user makes a new top menu with submenus | yes | E.g. *Škola*, *Posao*, *Muzika* menus a family sets up |
| UM5 | **Text file + visual editor, backup before saving** | `ENVARC:menus` as plain text, an editor in Prefs, `.bak` before every save | yes | Editor fully in Serbian; the file may hold Cyrillic names |
| UM6 | **Hotkey list window, sort and reorder** (ToolsMenu: Ctrl+Alt+T) | A small window with all entries; drag to reorder, sort A-Z | yes | Sorting follows Serbian order (Č after C, Dž, Lj, Nj as letters) |
| UM7 | **Separator by name** (`-`, `_` or `~`) | An entry named only `-` becomes a line | yes | Same in both scripts, no translation needed |
| UM8 | **Run Shell and Workbench programs alike** | Entry can be a Neo DOS command or a desk program | yes | Neo DOS commands in both languages (step 815) |
| UM9 | **Small floating menu strip** (UserMenus) | User menus in a little window on the bar, movable | later | A *Pločica* (tile) with the user's own menu |

### 2d. NewIcons (free, no formal licence: inspiration only)

| ID | Feature | What it does | Neo fit | Serbian angle |
| --- | --- | --- | --- | --- |
| NI1 | **Many-colour icons whatever the palette** | Icons show right colours on any screen | no | Neo is truecolour already |
| NI2 | **Default icons by file type** (DefIcons, by content) | A file without its own icon gets one from its type | yes | Types named in Serbian (*Slika, Pesma, Dokument*) |
| NI3 | **Borderless icons** | Icons without the frame | yes | Look setting; the Roots look without frames |
| NI4 | **Transparent dragging** | Icons see-through while dragged | later | With Effects *Mirno* and up |
| NI5 | **Icon data in fast memory, on/off as a commodity** | Speed and a switch | no | Not needed on modern PCs |
| NI6 | **Read old NewIcons and `.info` icons** | Show Amiga users' icons as they were | later | With the `.info` icons item at the end of 1.0; credit in *Inspired by*. MIT library [iffliction](https://github.com/damir-sijakovic/iffliction) reads these formats and may be reused |

### 2e. VisualPrefs (shareware: inspiration only)

| ID | Feature | What it does | Neo fit | Serbian angle |
| --- | --- | --- | --- | --- |
| VP1 | **Active and inactive edge colours** | Different colours for the front window and the rest | yes | Part of each look; Iskra and Osternostalgie colours |
| VP2 | **Border thickness, title bar height not tied to the font** | Thicker or thinner frames and title bars | yes | Bigger title bar with ACCESS large text |
| VP3 | **Title position: centred in drag bar or whole bar** | Where the window title sits | yes | Small setting in Prefs › Izgled |
| VP4 | **Cycle gadgets as pop-up menus** | A cycle button opens a list instead of stepping | yes | Fits the menus directly: language and script pickers become pop-ups |
| VP5 | **Same gadget style across toolkits** (MUI, ClassAct, DirOpus, Scalos) | One look in every program | later | Matches step 750 (Linux programs in the Neo look, 1.2) |
| VP6 | **Per-screen look or one global look** | Each screen its own style | later | With multi-monitor plans; one monitor in Cyrillic, one in latin? |

## 3. What we may reuse and what only inspires

NBPOS is GPLv3-or-later, written in Rust, so "reuse" means porting logic, keeping copyright lines and naming the source; the original C code is not dropped in.

| Source | Licence | With GPLv3 | What that means for Neo |
| --- | --- | --- | --- |
| MagicMenu 2.x and 3.x | GPL-2.0-or-later | **compatible** (the "or later" lets us use it under GPLv3) | We may port behaviour, prefs layout, shadow and transparency math; keep the authors in the file header and in *Inspired by* |
| popupmenu.library | BSD-2-Clause | **compatible** | We may port the API ideas, tag names, shadow code and animations; keep the BSD notice |
| ToolsMenu, MyMenu, WBMenuEditor | not stated | **unclear** | Inspiration only, until an author confirms a licence; ToolsMenu and MyMenu have source, so we could ask |
| UserMenus | not stated, no source | no | Inspiration only |
| AmigaOS 3.2 MenuTools | closed (Hyperion) | no | Inspiration only |
| NewIcons | "free", no licence | no | Inspiration only; read the icon format from public docs or the MIT library iffliction |
| VisualPrefs | shareware | no | Inspiration only |

## 4. Top five fits

| # | Feature | Why first | Builds on |
| --- | --- | --- | --- |
| 1 | **UM1 + UM4 + UM5: user's own menus (Alati / Tools)** | Exactly the owner's wish; small work on top of the menu bar | 614, 699 |
| 2 | **MM1 + MM2: sticky menus and smart select** | Easier for older users, kids and touchpads | 613, 614 |
| 3 | **MM3: pull-down or pop-up by pointer position** | Joins 613 and 614 into one feel | 613, 614 |
| 4 | **MM4: full keyboard control of menus** | Accessibility and speed; Menu key and Shift+F10 already exist | 613, 150-154 |
| 5 | **PM5 + PM6: menus that fill themselves and programs that add entries** | Recent files, Wi-Fi, disks, and step 613's "programs add their entries" | 613, 625 |

Close runners-up: MM6 adjustable shadows, PM2 icons in menus, VP4 cycle buttons as pop-ups.

## 5. Steps 950 to 959

The owner's answer (23 December 2026): "shadow" and "custom" meant **shadowed menus and custom menus as features**, not programs. Make steps for the five fits above, plus shadows and the customization options, and add his new ideas: the **Bar and the menu bar hide after a while without use and come back when the mouse touches them**, **a right click in the upper part of the screen opens the menus**, **see-through bars as an alternative to hiding**, and **a focus mode in programs where the bars go away**.

**Which version:** by the rule of [ROADMAP-1.3.md](ROADMAP-1.3.md) (PR #279), a feature goes to 1.2 while 1.2 stays under about 250 pm; larger work goes to 1.3. 1.2 is about 175 to 245 pm today, so only the smallest steps that the owner wants most go to 1.2 and stay under the line. The other seven (8 pm) go to 1.3. The owner accepted the steps the same day and moved **952 into 1.0** (*"Yes, I accept, but 952 goes to 1.0"*): 950 and 951 stay in 1.2 (3.25 pm, 1.2 about 178.25 to 248.25 pm). Step 613 (right-click menu) and 614 (menu bar) stay in 1.0 as they are; these steps build on them.

Every step follows the project rules: a menu entry and a Prefs item, Neo DOS and Neo BASIC as well as the GUI, SR + EN docs, *Inspired by*, and a demo/video at the milestone. The keys are proposals, checked against the Win key table when coded.

| Step | Version | What | Inspired by (source, platform, year) | About | Serbian angle |
| --- | --- | --- | --- | --- | --- |
| **950** | **1.2** | **Your own menus**: a **Tools** menu (SR *Alati*) in the menu bar where you add programs, scripts, documents and Neo DOS commands; your own top menus with submenus (e.g. *School*, *Work*, *Music*); files selected in Cabinet go along as arguments; an entry named `-` is a separator line. Kept as plain text in `ENVARC:menus` (Cyrillic allowed), edited in Prefs › Menus with drag to reorder and A-Z sort, a `.bak` before every save; **Win+Alt+T** opens a small list of all entries; Neo DOS `MENU ADD/REMOVE/LIST`, Neo BASIC `MENU ADD` (UM1-UM8) | ToolsMenu (Kim Fastrup Larsen, AmigaOS, 1990s-2024), MyMenu (Ralf Stecher, AmigaOS, 1998), MenuTools (AmigaOS 3.2, 2021) | 2.5 pm | A-Z follows Serbian order (Č after C; Dž, Lj, Nj as letters); first sample entries *Kalkulator*, *Pero*, one Neo DOS script |
| **951** | **1.2** | **Menus that stay open**: *sticky* (opens on the right button, stays after release, a second press closes it) and *smart select* (stays open, pick with the left button); set apart for pull-down and pop-up menus; smart select is the default in the Kids' profile and with ACCESS (MM1, MM2) | MagicMenu (Martin Korndörfer, AmigaOS, 1993), popupmenu.library sticky mode (Henrik Isaksson, 1997) | 0.75 pm | Setting reads *"Meni ostaje otvoren"*; helps older users who cannot hold a button |
| **952** | **1.0** (owner, 23 Dec) | **Pull-down or pop-up by where the pointer is, and a right click up top**: on the menu bar the menus drop down; anywhere else the same front-program menus pop up under the pointer (a setting, off by default, since a plain right click on the desk keeps the menu of step 613); a **right click in the upper part of the screen** (the top band; later also when the menu bar is hidden by 957) opens the menu bar's menus, Amiga style (MM3 + the owner's idea) | MagicMenu "mouse pointer position dependent" (AmigaOS, 1993); the Amiga right mouse button and screen title bar menus (Commodore, 1985) | 0.75 pm | The demo shows *Datoteka, Uredi, Prikaz* in both scripts |
| **953** | **1.3** | **Menus by keyboard**: **Win+Right Alt** opens the menu bar (like Right Amiga + Right Alt), arrows move, Enter opens or picks, Esc goes back; the underlined letter picks, Č Ć Š Ž Đ too; holding Alt or Ctrl while opening shows the plain system menu, a safe way out when a look breaks (MM4, MM12) | MagicMenu keyboard control (AmigaOS, 1993); Windows Alt menus (1985) | 0.75 pm | Works with the Serbian layouts (Latin and Cyrillic) |
| **954** | **1.3** | **Richer menu items**: submenus that fill when opened (recent documents, Wi-Fi networks, disks), programs add and remove their entries while running, small icons beside items, several ticks without the menu closing, groups where one choice clears the others (Cyrillic / Latin), hint boxes; text from catalogues by ID; part of `neo-ui.library` in `LIBS:` with `popupmenu.library` as an Amiga alias (PM1-PM6, PM8, PM9) | popupmenu.library (Henrik Isaksson, AmigaOS, 1996-2002; BSD-2, amigazen 2026) | 1.5 pm | *Skorašnji dokumenti*, *Wi-Fi mreže*, *Diskovi*; one ID gives SR Latin, SR Cyrillic and EN |
| **955** | **1.3** | **Shadowed menus**: a drop shadow under every menu and pop-up, distance 1 to 10 px and strength 1 to 100 %, darkening the real pixels; follows the Effects profile (*Off*: none, *Calm*: soft, *Full*: deep) and the GPU class (MM6, PM13) | MagicMenu 3 adjustable shadows (AmiKit, AmigaOS, 2026), popupmenu.library shadows (1997) | 1 pm | Profile names *Isključeno / Mirno / Puno* |
| **956** | **1.3** | **Custom menus, the look**: each look brings its menu style (flat, 3D, multicolour 3D) with its own checkmark; separators short or full width; opening delay 0 to 1000 ms; submenu arrow; highlight greyed items; transparent or picture background; open/close animation (fade, *rez*) only with Effects *Full*; in Prefs › Menus two columns (pull-down, pop-up) that grey out what cannot apply, with an SR/EN bubble on every row (MM5, MM7-MM11, MM14, PM10, PM11) | MagicMenu 2.x and 3.x (AmigaOS, 1993-2026), MagicWB (Martin Huttenloher, 1993), popupmenu.library (1996-2002) | 1.5 pm | A *ćilim* (Pirot rug) background and an embroidery separator in the folk look |
| **957** | **1.3** | **Bars that hide on their own**: after a time without use (Prefs: 2, 5, 10 s or never) the Bar and the menu bar slide away; touching the screen edge with the mouse, pressing Win, or a notice from Lampica brings them back; off by default, never on in the Kids' profile unless an adult turns it on | Windows 95 auto-hide taskbar (1995), OS X El Capitan auto-hide menu bar (2015), Amiga backdrop windows over the title bar (1985) | 1.5 pm | Setting reads *"Sakrij trake kad miruju"* |
| **958** | **1.3** | **See-through bars instead of hiding**: the third choice next to *Always shown* and *Hide*: after the same wait the bars fade to a set see-through level (20 to 80 %) and turn solid when the mouse comes near; with Effects *Off* this falls back to plain hiding | Windows Vista Aero glass (2007), KDE Plasma adaptive panel opacity (2014), MagicMenu transparent menus (1997) | 0.75 pm | Three choices *Uvek vidljive / Sakrij / Providne* |
| **959** | **1.3** | **Focus mode in programs**: View › Focus mode (**Win+Shift+F**) hides the Bar, the menu bar and the program's own toolbars, so only the work is left; the mouse at the top edge or Win shows them for a moment, Win+Shift+F or Esc twice ends it; Quill, Pero, NeoPhoto, NeoFilm and Voyager first; Neo DOS `FOCUS ON/OFF`, Neo BASIC `FOCUS` | WriteRoom (Hog Bay Software, macOS, 2007), Mac OS X Lion full screen (2011), VS Code Zen mode (2016) | 1 pm | Name *Fokus* / *Focus mode*; a small Dijana in the corner says *"Samo ti i tekst"* the first time |

| Version | Steps | About |
| --- | --- | --- |
| 1.0 | 952 (the owner moved it, 23 December 2026) | 0.75 pm (1.0 about 5 564.25 pm) |
| 1.2 | 950, 951 | 3.25 pm (1.2 about 178.25 to 248.25 pm, under the 250 line) |
| 1.3 | 953 to 959 | 8 pm |
| **In all** | **950 to 959** | **12 pm** |

Next free step after these was 972 on 23 December 2026; numbers up to 1441 have been taken since. The current next free step is always the last *Next free step* line of [ROADMAP-1.0.md](ROADMAP-1.0.md): **1476** on 30 December 2026.

## Inspired by

| Source | Platform | Year |
| --- | --- | --- |
| MagicMenu (Martin Korndörfer; later Olaf Barthel, Stephan Rupprecht, Jens Langner; 3.x Jan Zahurancik, AmiKit) | AmigaOS | 1993; GPL 2009; 3.0/3.1 2026 |
| popupmenu.library (Henrik Isaksson; amigazen project) | AmigaOS, AROS | 1996-2002; 10.11 2026 |
| ToolsMenu (Kim Fastrup Larsen) | AmigaOS | 1.11.4, 2024 |
| MyMenu (Ralf Stecher) | AmigaOS | 1998 |
| MenuTools (AmigaOS 3.2) and WBMenuEditor (C.R.A.N.E) | AmigaOS 3.2 | 2021+ |
| UserMenus (Nathan Hesterman) | AmigaOS, AROS | 2023 |
| NewIcons (Nicola Salmoria, Eric Sauvageau, Phil Vedovatti) | AmigaOS | 1995-1999 |
| VisualPrefs (Massimo Tantignone) | AmigaOS | 1998-2001 |
| MagicWB look (Martin Huttenloher) | AmigaOS | 1993 |
