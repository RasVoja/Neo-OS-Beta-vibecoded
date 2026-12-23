# Menus from the Amiga world: research for the Neo menus

**English** · [Srpski](MENU-AMIGA-RESEARCH.sr.md) · Research, 23 December 2026. **Nothing here is adopted yet**: this page lists what the Amiga menu tools do, so the owner can pick. Research only, no code changed.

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

**"Shadow" and "Custom" menus:** no Amiga tool named *ShadowMenu* turned up on Aminet or GitHub, and `CUSTOMMENU` on Aminet is a CNet BBS add-on, not a desktop menu tool. So this page reads them as the *features*: drop shadows (MagicMenu, popupmenu.library) and custom, user-made menus (ToolsMenu, MyMenu, MenuTools, UserMenus). If the owner meant a specific program, a name or link will let us add it.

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

## 5. If the owner adopts some

- Step numbers would start at **950** (924-949 are reserved by the 1.3 plan).
- Rough guess, not yet measured: the top five ~3 č-m; the other "yes" lines ~2.5 č-m; the "later" lines ~2 č-m.
- Each adopted feature, by the project rules: a menu entry and a Prefs item, SR + EN docs, *Inspired by* line (below), a roadmap step, and a demo/video at the next milestone.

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
