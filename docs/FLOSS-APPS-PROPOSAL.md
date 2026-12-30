# The free photo and video programs we ship: how far to take them

**English** · [Srpski](FLOSS-APPS-PROPOSAL.sr.md) · Proposal, 23 December 2026

The owner asked (23 December 2026): Gramophone, Quill and DreamCatcher are practically the only Neo programs that use everything the OS can do. How can the free (FLOSS) photo and video programs we take in become more useful, easier than the originals and able to use the full OS? How much extra work is that, can part of it go back upstream as a contribution while giving us a head start, and how easily can we keep pulling their updates in the long run? Should we build our own replacements from 1.3, or keep the principle *the best of open source, with new ideas*? And is a Neo GUI for LibreOffice already in the plan?

**Adopted on 23 December 2026.** The owner: *"Keep the principle. Quill is a native program, coded so that it already has DOCX and ODT in 1.0. Write in the Neo GUI for LibreOffice. And the Neo face. I accept everything listed, put it into steps."* Docs only, nothing is coded. Every number of work is an **estimate** (1 pm = 160 hours). The working ids now have steps in [ROADMAP-1.0.md](ROADMAP-1.0.md):

| Id | Step | Version |
| --- | --- | --- |
| FA-1 to FA-10 | 1080 to 1089 | 1.1 |
| FA-11 Neo face for LibreOffice | 1090 | 1.1 |
| FA-12 check "keep or replace" | 1091 | 1.3 |
| Neo GUI for LibreOffice (native office over LibreOfficeKit: Abacus, Canvas, Stage, Archive) | 1026 (open PR #284) | 1.1 |
| Quill DOCX, ODT, RTF (Quill half of 766) | 766, moved to 1.0 | 1.0 |

Decisions D1 to D5 below: all **yes**, as proposed; D3 changed: the Neo GUI for LibreOffice is written in too, not left for later.

"MindCatcher" in the question is read as **DreamCatcher** (with the Brain); there is no program called MindCatcher in the docs.

## Short answer

| Question | Answer |
| --- | --- |
| Is a Neo GUI for LibreOffice in the plan? | **Partly, and without its own step.** See section 1 |
| Can the FLOSS programs use the full OS? | Yes, mostly **without touching their code**: one shared Neo bridge plus a small adapter per program (FA-1 to FA-8) |
| Extra work | about **19 pm** for the photo and video programs, plus **3 pm** for a cheap Neo face on LibreOffice (FA-11); on top of what is already planned (723 to 728, 787, 788, 841 to 851) |
| Upstream part | about **a third** of that work can go back: automation (D-Bus) fixes, Serbian translations, the `sr` text language, portal and menu fixes, darktable Lua scripts, mpv scripts |
| Cost of pulling updates | with add-ons only about **2.5 to 3.5 pm a year** for all six programs; an automatic "upstream train" (FA-10) cuts that by about 40 %. A fork costs 3 to 5 times more |
| Own replacements from 1.3? | **No, keep the principle.** Own replacements cost about **100 to 200 pm** and **15 to 30 pm a year**, and would still do less. Build only our own *face* where it is small (Album, quick edits), keep the open *engine* |
| Hours saved | about **12 500 to 28 500 hours** up front (78 to 178 pm) and about **2 000 to 4 300 hours a year** after that |
| Motto | ***The best of open source, with new ideas.*** / ***Sve najbolje od otvorenog softvera, sa novim idejama.*** Beside *Retro but future ready*, not instead of it |

## 1. Is a Neo GUI for LibreOffice in the plan?

Checked on `main` (84ba1ed, 23 December 2026): `ROADMAP-1.0`, `ROADMAP-1.3`, the 1.1 list (`neo-1.1/NEO-1.1-candidates.md`), `APP-NAMES`, `IN-THE-BOX`, `UPSTREAM`, `MORPHOS`.

| What | Where | Version | Step | State |
| --- | --- | --- | --- | --- |
| **Native Neo office over LibreOfficeKit**: Quill, Abacus, Canvas, Stage, Archive as Neo Kit programs on the LibreOffice core (option B) | 1.1 list, item 1; ROADMAP-1.0 size table, 1.1 row "agreed without a step" | 1.1 | **1026** | about **92 pm** |
| LibreOffice as an optional package in the Linux box, Neo frame, "based on LibreOffice" (option A) | 1.1 list, item 1 | 1.0 when the Linux box runs | **1337** | dropped (the owner, 24 December 2026: Quill has ODT and DOCX; LibreOffice comes with the Neo GUI, 1026 and 1090) |
| *Convert to…* through headless LibreOffice, unoserver and Pandoc (option C) | 1.1 list, item 1 | 1.0 (Quill engine and Pandoc), 1.1 (LibreOffice formats) | **1338** | adopted 24 December 2026 |
| Own Quill reads and writes DOCX, ODT, RTF; DreamCatcher *Sheet* reads and writes ODS and XLSX, LibreOffice for the hard cases (option E) | ROADMAP-1.0, MORPHOS M15 | 1.1 | **766** (and 767 for contacts) | planned, about 8 pm |
| Every Linux program, LibreOffice included, in the full Neo look (Qt and GTK Neo style, menus on top, portals) | ROADMAP-1.0 | 1.2 | **750** | planned, 9.5 pm |
| Office in 1.3 | ROADMAP-1.3 | — | — | nothing |

**One contradiction to fix:** `APP-NAMES` still says Quill is built on the *LibreOffice Writer core*, while the decision of 4 December 2026 (option E, step 766) is that Quill is Neo's own program and LibreOffice is only behind it for the hard cases. Proposal: correct the Quill row in `APP-NAMES` and the Quill line in `UPSTREAM` when this page is adopted.

**Proposal FA-11, a cheap Neo face on LibreOffice (1.1, about 3 pm):** instead of waiting for the 92 pm native office, LibreOffice's own Qt 6 front end (it already has one) gets the Neo Qt style from step 750 part (a) early, the Neo menu bar (D-Bus global menu, 725), the Neo file dialog (portal, 726), a Lux port over UNO (so DreamCatcher, Neo BASIC and the assistant can drive it), Serbian templates and *Convert to…*. That gives the user a LibreOffice that looks and behaves like Neo in 1.1 for about 3 % of the cost; the 92 pm native office stays a separate decision for 1.2 or 1.3. Serbian angle: templates for Serbian paperwork (*zahtev*, *izjava*, *CV*, *faktura*) in both scripts, one-click Latin ↔ Cyrillic for the whole document, and LibreOffice's existing `sr-Latn` and `sr` spelling and hyphenation set by itself. Inspired by: Collabora Office (LibreOfficeKit, 2015), KDE Plasma integration of LibreOffice (kf5/qt6 VCL plug-in, 2010s).

## 2. What "the full OS" means: the reference of Gramophone, Quill and DreamCatcher

These three are written for Neo, so they reach every system service. The table is the checklist a shipped FLOSS program is measured against, with the way it can get each part **without a fork**.

| Neo feature | Gramophone, Quill, DreamCatcher have it | How a FLOSS program can get it | Kind |
| --- | --- | --- | --- |
| **Lux port** (ARexx-style scripting port) | yes | a bridge to the program's own automation: GIMP 3 Python plug-in, Inkscape actions over D-Bus, Kdenlive D-Bus, darktable Lua, mpv JSON IPC, gThumb extension | add-on (FA-1) |
| **Datatypes and Smart Drop** | yes | MIME types and thumbnailers already exist; Neo adds drop targets that say *"NeoFilm: add 3 clips to the bin"* | Neo service |
| **Neo Plumber** (send a file or address to the right program) | yes | plumber rules call the Lux bridge | Neo service |
| **Neo menu bar and pull-down items** | yes | D-Bus global menu (step 725) | already planned |
| **Neo file dialog, Neo look, resident** | yes | portals (726), GTK and Qt Neo style (723, 750) | already planned |
| **Brain options per program** (step 897) | yes | the bridge reports chosen presets and recent actions (local only); the Brain proposes, never changes code | add-on (FA-7) |
| **DreamCatcher links and Task object** | yes | *Send to DreamCatcher* and *Open from a map* through the bridge | add-on (FA-5) |
| **Time Traveller snapshots, Grim Reaper** | yes | snapshot of the project folder before export or save-over; Grim Reaper stops only the failing program and offers the last autosave | Neo service (FA-8) |
| **Neo DOS and Neo BASIC commands** | yes | `PHOTO`, `FILM`, `ALBUM` commands that call the program headless (GIMP batch, `inkscape --actions`, `melt`, `darktable-cli`, `mpv`) | add-on (FA-6) |
| **Widget mode and Tiles** | yes | small Neo Kit tiles that talk to the program: render queue, slideshow, now playing | add-on (FA-3, FA-5) |
| **F1 help, Win-key shortcuts, SR and EN** | yes | 727, 733, 735; Serbian translations upstream | planned + upstream |
| **Logical names** (`WORK:`, `FONTS:`, `SAMPLES:`) | yes | the bridge maps them to paths in the program's config (fonts, palettes, LUT folders) | add-on (FA-1) |

So the honest gap is not the look (723 to 728 and 750 cover that) but the **connections**: scripting, the Brain, DreamCatcher, Time Traveller, Neo DOS and widgets. One shared bridge closes most of it.

## 3. Program by program

Already planned and not counted again here: look and tuning 723 to 727, native shells 728, newest packages 732, add-ons 787, patches 788, the gap steps 841 to 851, *Step into the file* 793.

### 3.1 What each program gains

| Neo program | Built on | What it gains from the full OS | Easier than the original | Serbian or Yugoslav angle | Inspired by |
| --- | --- | --- | --- | --- | --- |
| **Album** (view and sort photos) | gThumb | Lux port, Smart Drop, slideshow Tile, *Send to DreamCatcher* (a trip becomes a board), places on the Map, Brain learns your sort rules | opens on *Today, This month, Places, People you named*; no catalogue setup; one button *Make an album for print* | Places of Serbia named in Cyrillic or Latin by the text language; a *Slava* and *Wedding* album template | iPhoto (Apple, 2002), Picasa (Google, 2004, ideas only) |
| **Cinema** (watch video) | mpv | Lux port over JSON IPC (very easy), now-playing Tile, Neo DOS `PLAY`, resume across profiles | one window, no settings page needed for subtitles and audio | **Subtitles in Latin or Cyrillic** as you like: Serbian subtitles are often Latin, Cinema transliterates on the fly; YU film archive night as a playlist template | QuickTime Player (Apple, 1991), MPC-HC (2006) |
| **NeoPhoto, raster** | GIMP 3 | Lux port through a Python plug-in, Brain presets, Time Traveller history, Neo BASIC `PHOTO` batch, DreamCatcher moodboard in and out | an **Easy mode (Lako)**: a start screen by task (*Crop and straighten*, *Fix a portrait*, *Remove an object*, *Text on a photo*), twelve tools, full GIMP one switch away | Cyrillic text with Serbian italic forms (844) by default; palettes from the Srbija and Yugonostalgia looks | Photoshop Elements Guided Edits (Adobe, 2000s), Paint.NET (2004) |
| **NeoPhoto, vector** | Inkscape 1.x | Lux port over Inkscape actions and D-Bus, symbols and palettes from `WORK:Libraries/` (849), Neo DOS `DRAW EXPORT` for icons | Easy mode: *Poster*, *Invitation*, *Logo*, *Sticker*, *School sign*, ready A4 and A3 frames | School and office signs in both scripts; slava and wedding invitations; Dijana sticker sheet | CorelDRAW templates (1990s), Canva (2013, ideas only) |
| **NeoFilm** | Kdenlive and MLT | Lux port over D-Bus, render queue Tile on the Bar, **DreamCatcher storyboard → timeline**, music bed from Gramophone with ducking, Time Traveller snapshot before export, `FILM RENDER` in Neo DOS | **Quick edit**: drop clips, trim, title, music, export in one row; the full timeline one switch away | Title templates *Vesti*, *Slava*, *Svadba*, *Priredba* in both scripts; loudness to EBU R128 as RTS uses it; LUT *Belgrade '85* (847) | iMovie (Apple, 1999), Windows Movie Maker (2000) |
| **NeoPhoto Develop RAW** | darktable (842) | Lux port through Lua, Album thumbnails, Brain learns your starting edit | *Auto start* preset and four sliders on top, the full module list hidden until you ask | **Film looks of Yugoslav film stock**: *Efke* (Fotokemika, Samobor) black and white presets, made from open measurements, names to be checked | Lightroom presets (Adobe, 2007), darktable styles (2009) |
| **NeoFilm motion** | Glaxnimate (848) | title animations saved to `WORK:Libraries/`, used by NeoFilm and Quill | five ready animated titles to change by text only | an animated-title set in the spirit of the **Zagreb school of animation** (Zagreb Film, 1950s onward), our own drawings | After Effects templates (Adobe, 1993) |

### 3.2 Extra work, upstream share and long-term cost

| Id | What | Version | Extra work | Part that can go upstream | Inspired by |
| --- | --- | --- | --- | --- | --- |
| **FA-1** | **`neo-bridge.library`**: one bridge from the Lux port, Datatypes, Plumber, logical names, Brain and Time Traveller to D-Bus, Python, Lua and JSON IPC; one adapter file per program | 1.1 | 4 pm | the D-Bus and automation fixes found on the way (Kdenlive, Inkscape) | ARexx (Amiga, 1987; in AmigaOS 2.0, 1990), D-Bus (freedesktop.org, 2006), KParts (KDE, 2000) |
| **FA-2** | **Easy mode (Lako)** in NeoPhoto (GIMP and Inkscape), NeoFilm and Develop RAW: start screen by task, short tool set, one switch to the full program; as add-ons and saved workspaces | 1.1 | 3 pm | none needed; a GIMP "simple toolbox" idea can be offered to the GIMP UX team | Photoshop Elements (2001), iMovie (1999) |
| **FA-3** | **Album and Cinema fully connected**: Lux ports, slideshow and now-playing Tiles, live Latin ↔ Cyrillic subtitles, `PLAY` and `ALBUM` in Neo DOS | 1.1 (Cinema part can be end of 1.0) | 2 pm | mpv user scripts to the mpv scripts list; gThumb extension fixes | MPC-HC (2006), Amiga datatypes (1992) |
| **FA-4** | **One NeoPhoto window over two programs** (add-on version, before 728): *Edit as vector* and *Edit as photo* hand one file between GIMP and Inkscape with layers kept | 1.1 | 1.5 pm | none | Affinity personas (Serif, 2015) |
| **FA-5** | **NeoFilm with DreamCatcher and Gramophone**: storyboard board → Kdenlive project, music bed with ducking from Gramophone, render queue Tile | 1.1 | 2.5 pm | MLT or Kdenlive fixes if the project import needs them | Storyboard Pro (Toon Boom, 2000s), Final Cut Pro X auto ducking (Apple, 2011) |
| **FA-6** | **Neo DOS and Neo BASIC for media**: `PHOTO RESIZE`, `PHOTO FIX`, `DRAW EXPORT`, `FILM RENDER`, `RAW DEVELOP`, bilingual (SR `SLIKA`, `FILM`, `RAW`) | 1.1 | 1.5 pm | none | ImageMagick (1990), AmigaDOS scripts (1985) |
| **FA-7** | **Brain hooks** in these programs (uses 897): learns presets, export targets, title texts; local only, kids' profile apart | 1.1 | 1 pm | none | 897 itself |
| **FA-8** | **Time Traveller and Grim Reaper for projects**: snapshot before export or overwrite, crash → last autosave offered | 1.1 | 1 pm | autosave fixes if found | Premiere auto-save, Guru Meditation (Amiga, 1985) |
| **FA-9** | **The upstream package of this work** (inside 788): automation fixes, Serbian translations of GIMP, Inkscape, Kdenlive, gThumb and darktable kept at 100 %, the `sr` text language, portal and global-menu fixes, darktable Lua scripts to `darktable-org/lua-scripts` | 1.1, ongoing | 1 pm | **all of it** | 788 |
| **FA-10** | **Upstream train**: CI builds the newest upstream Flatpak of each program with the Neo add-ons, runs the test sheet of 727 with screenshots in every theme, and reports what broke before a user sees it | 1.1 | 1.5 pm | test reports to upstream where a bug is theirs | Debian autopkgtest (2000s), openQA (openSUSE, 2010s) |
| **FA-11** | **Cheap Neo face on LibreOffice** (section 1) | 1.1 | 3 pm | Qt 6 front-end fixes and Serbian templates to LibreOffice | Collabora Office (2015) |
| **FA-12** | **1.3 checkpoint "keep or replace"**: one review per program with the rules of section 4 | 1.3 | 0.25 pm | — | — |
| | **In all** | | **about 22 pm** (photo and video: 19, LibreOffice: 3); about 7 pm of it is work that leaves Neo once upstream accepts it | | |

### 3.3 How easy it is to keep pulling updates

Release pace is from the programs' own release history (checked in [APP-GAPS.md](APP-GAPS.md), 16 December 2026; pace is approximate). Hours per release are for checking the Neo add-ons, the look and the test sheet (the 20 to 40 hours of 727 and 732).

| Program | Releases a year (about) | Add-ons only, per release | With our patches waiting upstream | With a fork |
| --- | --- | --- | --- | --- |
| GIMP | 2 to 3 | 25 h | 40 h | 80 to 120 h |
| Inkscape | 2 to 3 | 20 h | 35 h | 80 h |
| Kdenlive and MLT | 3 (April, August, December) | 30 h | 45 h | 100 to 150 h |
| gThumb | 2 | 15 h | 20 h | 50 h |
| darktable | 2 | 15 h | 25 h | 80 h |
| mpv | 2 | 5 h | 10 h | 30 h |
| **A year, all six** | **about 14 releases** | **about 400 to 550 h = 2.5 to 3.5 pm** | about 4 to 5 pm | about 9 to 14 pm |
| with the upstream train (FA-10) | | **about 1.5 to 2 pm** | | |

The rule that keeps this cheap is the one already adopted in [UPSTREAM.md](UPSTREAM.md): add-on first, patch upstream second, fork only after a clear no, and an accepted patch leaves Neo. The native shells of step 728 (Neo Kit over GEGL and MLT) sit in the middle: engine APIs change less often than the program's interface, about 3 to 4 pm a year for both.

## 4. Own replacements from 1.3, or keep the principle?

| | **A. Own replacements from 1.3** | **B. Keep "the best of open source, with new ideas"** (recommended) |
| --- | --- | --- |
| What | Neo's own photo editor, vector editor, video editor and viewer, written in Rust on Neo Kit | Ship the best FLOSS programs, give them the Neo face, the Neo connections (FA-1 to FA-8) and our new ideas; send fixes back |
| Work up front | photo editor at home level 30 to 60 pm, vector 25 to 50, video 40 to 80 (on FFmpeg and GStreamer), viewer 5 to 8: **about 100 to 200 pm**, more than all of 1.1's numbered steps | **about 22 pm** (this page) |
| Work every year | 15 to 30 pm (bugs, new cameras, codecs, formats, file compatibility) | 2.5 to 3.5 pm, 1.5 to 2 with the train |
| What the user gets | years later, fewer features than GIMP, Inkscape and Kdenlive have today | from 1.1, the full feature set plus Neo's easier modes |
| Known programs | no; tutorials and habits from the world do not apply | yes: every GIMP, Inkscape and Kdenlive tutorial still works, and Easy mode sits on top |
| File compatibility | must be rebuilt (XCF, SVG, Kdenlive projects, PSD import) | comes with the program |
| Risk | big project that delays the OS itself | an upstream can change direction; answered by the fork rule and the 1.3 checkpoint |

**Recommendation: B.** It saves about **78 to 178 pm (12 500 to 28 500 hours)** up front and about **12 to 27 pm (2 000 to 4 300 hours) every year**, gives full features from day one and keeps programs people already know. What we build ourselves is the **face and the connections**, where Neo is really different: Easy mode, the Lux port, the Brain, DreamCatcher, Time Traveller, Neo DOS, the Serbian work.

**Where our own code still makes sense** (already in the plan or small):

| Own part | Why | Where |
| --- | --- | --- |
| Album native in Neo Kit on gThumb ideas | a viewer is small, used every day, and is the face of the system | 728, 5 to 8 pm |
| *Step into the file*: crop, rotate, trim in Cabinet | small edits should not open a big program | 793, 2.5 pm |
| Neo Kit shells over GEGL and MLT | own face, open engine | 728 |
| Gramophone, Quill, DreamCatcher | already Neo's own; stay the reference | — |

**The 1.3 checkpoint (FA-12)** replaces a program with our own only if one of these is true: upstream refuses a change we need and the fork grows past about 1 pm a year; the project stops releasing for 18 months; its licence changes to one Neo cannot ship; or a small own program would clearly serve the user better (as with Album). Otherwise the program stays.

## 5. Motto

| Proposal | EN | SR |
| --- | --- | --- |
| **Main (recommended)** | ***The best of open source, with new ideas.*** | ***Sve najbolje od otvorenog softvera, sa novim idejama.*** |
| Short, for the About box | *Open engine, Neo heart.* | *Otvoren motor, Neo srce.* |

It sits beside the adopted motto *Retro but future ready* and the leitmotiv *Ease of look, ease of feel, ease of work, and real fun*, and fits the existing upstream line *Built on free software, giving back*. Proposed places: README under the motto, FEATURES section 6, UPSTREAM, the About box of NeoPhoto, NeoFilm and Album, and the promo plan (`PLANIRANI-UPDATEI` and `PLANNED-UPDATES` lists, once adopted). Serbian angle: *Sa novim idejama* echoes the Yugoslav home computer scene of the eighties (Galaksija, 1983, built from parts anyone could get, with new ideas on top).

## 6. Decisions for the owner

| # | Question | Proposal |
| --- | --- | --- |
| D1 | Keep the principle (B) and drop own replacements as a 1.3 theme? | Yes, with the 1.3 checkpoint FA-12 |
| D2 | FA-1 to FA-10 into 1.1 (about 19 pm)? 1.1 has room; 1.2 is nearly full | Yes; FA-3's Cinema part at the end of 1.0 if it is free |
| D3 | FA-11 cheap Neo face on LibreOffice in 1.1, and the 92 pm native office moved to a later decision? | Yes |
| D4 | Adopt the motto *The best of open source, with new ideas* (and the short *Open engine, Neo heart*)? | Yes, both |
| D5 | Fix the Quill row in APP-NAMES and UPSTREAM (Quill is our own, not the LibreOffice core)? | Yes, in the adoption PR |

When the owner says yes, the items get step numbers from the next free number on `main` (after the open proposal PRs), and the size tables in ROADMAP-1.0 and the planned-updates lists are updated as the rule asks.
