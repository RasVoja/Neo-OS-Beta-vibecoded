# NeoFilm Simple: a simple, dark video editor that grows into a pro one

**English** · [Srpski](VIDEO-SIMPLE-PROPOSAL.sr.md) · Proposal of 23 December 2026 (working name *Video Elements*, renamed **Simple** by the owner the same day). Docs only, nothing coded. **Adopted the same day** (*"Reserve steps"*): steps **1092 to 1101** in [ROADMAP-1.0.md](ROADMAP-1.0.md)

The owner asked (23 December 2026): *"I prefer the Adobe Premiere Elements interface, and even the simpler Shotcut NLE look, much more than Kdenlive 2026 (or the DaVinci Resolve pro look). And I would love a dark-themed NLE. Is this possible? How much work, and is it easier to reskin Shotcut than Kdenlive to this look and ease of use? How does that affect the options for users and the power of the NLE we offer? Take Premiere Elements 2023 as the reference for look and abilities. Or make it a future Video Elements editor in 1.3? Since Kdenlive is not coded yet and is more powerful and more complex, maybe move it to 1.3 and do Shotcut with an Elements interface now? Ideally one video manager that grows from Elements / Normal into a pro mode. Can the video engine be switched like the web engine or the audio layer?"*

## In short

| Question | Answer |
|---|---|
| Is a dark, Elements-like simple editor possible? | **Yes.** Shotcut already ships *Fusion Dark* as a theme, has layout presets and a plain three-part window (player, playlist, timeline). An Elements-like **Quick** view on top of it is a modest job |
| Shotcut or Kdenlive for the reskin? | **Shotcut is clearly easier**: plain Qt 6, few docks, no KDE Frameworks, a timeline already in QML. Kdenlive has far more panels, menus and KDE parts to hide or restyle |
| How much work? | Theme and layout only: **about 1.5 to 2.5 pm**. Elements-like Quick and Guided modes (theme, a few upstreamable Shotcut patches, Neo Guide wizards): **about 6 to 8 pm** for 1.0 and 1.1 together. A new Neo Kit front end on MLT: **about 25 to 45 pm** (not now) |
| Does the user lose power? | Not in the end. In 1.0 they get Shotcut's full power one click away (*Expert*), which covers most home, school and channel work. What waits until the Pro mode (Kdenlive, 1.3): multicam, scene detection, object masking, advanced titling and the deeper effect stack |
| One video manager from Elements to pro? | **Yes: NeoFilm stays the one video program** with levels Quick → Guided → Expert (Shotcut) and later **Pro** (Kdenlive). Both run on the same engine (MLT), so a project can move up |
| Can the video engine be switched like the web engine? | **Partly.** The layers *below* the editor (decoding, encoding, GPU processing, display) switch like the audio layer. The editing engine itself (MLT) is shared by Shotcut and Kdenlive, so it does not need switching; projects move between editors through OpenTimelineIO, not by swapping engines |
| Kdenlive to 1.3, Shotcut with the Simple look in 1.0? | **Yes, it makes sense** (table in section 8). It lowers 1.0 risk, gives the owner the asked-for look first, and Kdenlive comes back as Pro mode when 1.0 to 1.2 are done |
| Names (decided) | **NeoFilm Simple** for the simple look, **NeoFilm Pro** for the pro mode; **VideoCraft** stays our video converter (HandBrake, *Convert to…*, [APP-NAMES.md](APP-NAMES.md)) |

## 1. Where we stand today

| What | State in main |
|---|---|
| NeoFilm | Planned as **Kdenlive** under the Neo name ([CREATIVE-APPS.md](CREATIVE-APPS.md)); **not coded**, waits for the Linux box and Flatpak (168 to 173) |
| Steps built around Kdenlive | 286 to 291 (codecs, hardware encode, proxies, *Convert to…*), 723 to 727 (look and tuning in the Linux box), 841 to 851 (app gaps, [APP-GAPS.md](APP-GAPS.md)); in open PR #287: FA-5 / 1084 (DreamCatcher storyboard → timeline) |
| VideoCraft | The **converter** (HandBrake + FFmpeg) behind right-click *Convert to…* |
| Shotcut | Not used anywhere yet |

So nothing has to be thrown away: none of these steps is coded, and most of them are about the **engine** (FFmpeg, MLT, VA-API), which Shotcut and Kdenlive share.

## 2. The four editors side by side

Versions checked: **Premiere Elements 2023** (Adobe, Windows and macOS, paid), **Shotcut 26.11** (Meltytech, GPL-3.0, November 2026), **Kdenlive 26.12** (KDE, GPL-3.0, December 2026), **DaVinci Resolve 20** (Blackmagic, free and Studio). From the official docs, release notes and screenshots; anything not confirmed is marked *to be checked*.

### 2.1 The interface

| | Premiere Elements 2023 | Shotcut 26.11 | Kdenlive 26.12 | DaVinci Resolve 20 |
|---|---|---|---|---|
| First impression | three tabs **Quick / Guided / Expert**; big buttons along the bottom (Add Media, Titles, Transitions, Effects, Music, Export) | one window: player, playlist, timeline; panels you open from the toolbar | many docks (bin, monitors, effects, properties, mixer); welcome screen and new dock system since 25.12 | seven **pages** along the bottom (Media, Cut, Edit, Fusion, Color, Fairlight, Deliver) |
| Dark theme | dark grey by default | **Fusion Dark** and Fusion Light themes, rounded corners since 26.9 | Breeze Dark and other colour schemes | dark only |
| Layouts | fixed per mode | presets: Logging, Editing, FX, Color, Audio, Player, and your own | presets: Logging, Editing, Audio, Effects, Color | one page per job |
| Learning curve | lowest | low to medium | medium to high | high (the Cut page is the gentle one) |
| Help for beginners | **Guided Edits** step by step inside the program | tooltips, online videos | welcome screen, online manual | training books, the Cut page |

### 2.2 Features: what Shotcut and Kdenlive have and lack against Elements 2023

| Elements 2023 feature | Shotcut 26.11 | Kdenlive 26.12 | Resolve 20 | Neo plan |
|---|---|---|---|---|
| Quick mode (one simple timeline) | no (layout can be trimmed) | no | Cut page | **Quick mode** (V2) |
| Guided Edits | no | no | no | **Guided mode** through the Neo Guide (V3) |
| Instant Movie / auto edit from a theme | no | no | partly (AI tools in Studio) | **Quick film** from Album or DreamCatcher (V4) |
| Slideshows with styles | slideshow generator in the playlist | slideshow clip | yes | style pack (V5) |
| Motion titles, animated overlays | text filters, Glaxnimate animations | titler, Glaxnimate | Fusion titles | Serbian title pack (V5) |
| Artistic Effects (style of famous artworks, new in 2023) | no | no | Studio effects | local, offline style filter (V7, 1.1) |
| Smart Trim, Smart Fix colour | no | no | auto colour | V7, 1.1 |
| Auto Reframe for phones | no | no (manual) | Smart Reframe (Studio) | V7, 1.1 |
| Freeze frame with a title, video collage | freeze by speed; collage by hand | by hand | yes | V7 helpers |
| Stabilise (Shake Stabilizer) | **yes** (vid.stab) | **yes** | yes | already there |
| Time remapping, speed | **yes** | **yes** | yes | already there |
| Audio ducking under speech (Smart Mix) | **yes** (26.9), Audio Mixing Assistant (26.11) | **yes** (26.12) | Fairlight | already there |
| Speech to subtitles | **yes** (Whisper, Vulkan since 26.4) | **yes** (Whisper) | yes | Serbian Latin and Cyrillic subtitles |
| Organizer (faces, tags, albums) | no | bin with tags | media pool | **Album** (gThumb) does this, once for all programs |
| Export presets for web and phones | **yes**, many | **yes** | Deliver page | AV1 first (286 to 291) |
| HDR, 10-bit | **yes** (HDR10, HLG since 26.6; HDR preview not yet on Linux) | planned in MLT | yes | follows upstream |
| Scene detection, multicam | no | **yes** | yes | Pro mode (Kdenlive) |
| Object masking (AI) | no | **yes** (SAM2, 25.04) | Magic Mask | Pro mode |
| Node compositing, deep colour, pro audio | no | partly | Fusion, Color, Fairlight | Pro mode + Natron (848), Ardour (889) |

**What this says:** for the Elements-level user, Shotcut is missing the *beginner path* (Quick, Guided, Instant Movie, smart helpers), not the *engine power*. Those are exactly the parts Neo can add **around** Shotcut with the Neo Guide, Album and DreamCatcher, without forking the editor.

## 3. Reskin Shotcut or Kdenlive, or a new front end?

| Option | What it is | Shotcut | Kdenlive | What the user gets |
|---|---|---|---|---|
| **A. Theme and layout only** | Neo dark palette and Qt style sheet, a *Simple* layout preset (player large, timeline below, a strip of big buttons), Neo fonts, language, Win key shortcuts | **1.5 to 2.5 pm**; no code change in Shotcut | 2.5 to 4 pm; many more panels, KDE colour schemes and XMLGUI menus to trim | the look, but still all the menus |
| **B. A + Quick and Guided modes** | A, plus a small Shotcut patch for a **Simple layout** (hide panels, big buttons, offered upstream), plus Guided Edits and Quick film from the Neo side (the Neo Guide writes an MLT project and opens it) | **6 to 8 pm** (1.0 and 1.1) | 10 to 14 pm; Kdenlive's project file has more of its own structure, more to patch and maintain | the Elements feel, full Shotcut power one click away |
| **C. A new Neo Kit front end on MLT** | Our own Rust/Neo Kit editor window over the MLT engine | 25 to 45 pm (any engine) | same | full Neo look, but years of work to reach Shotcut's features; every tutorial in the world stops applying |

**Why Shotcut is easier:** plain Qt 6 widgets and QML, a small number of docks, one main toolbar, layouts already saved by name, its project file is plain MLT XML (so Neo tools can write one directly), and no KDE Frameworks to pull into the Linux box. Kdenlive is built from KDE Frameworks (XMLGUI menus, KXmlGui toolbars, KDE colour schemes, many docks); trimming it to an Elements feel means touching many more places, and every Kdenlive release (three a year) moves them.

**One honest limit:** Shotcut has no scripting or D-Bus interface like Kdenlive's. The Neo bridge (FA-1, `neo-bridge.library`) talks to Shotcut by **writing MLT XML projects** and by running the same MLT engine (`melt`) for renders, not by remote control. That covers Guided mode, Quick film and render queues; live control of an open Shotcut window would need an upstream patch (*to be checked* with the Shotcut authors).

**Recommendation: option B on Shotcut.** It gives the look and ease the owner asked for, keeps every Shotcut tutorial valid, and its patches are small enough to offer upstream (787, 788).

## 4. How it changes options and power

| | Kdenlive as NeoFilm in 1.0 (today's plan) | Shotcut with the Simple look in 1.0 (this proposal) |
|---|---|---|
| Beginner, child, school | steep; we would have to hide a lot | **Quick and Guided modes**, dark and calm |
| Family film, wedding, *slava*, channel | yes | yes |
| Small studio, multicam, masking, many tracks of effects | **yes** | partly in 1.0; **full in Pro mode (1.3)** |
| Download size in the Linux box | larger (KDE Frameworks) | smaller (Qt 6 only) |
| Upstream releases to check | 3 a year, 100 to 150 h a year (from PR #287) | Shotcut releases almost monthly, but each check is smaller; about 80 to 120 h a year (*estimate*) |
| ARM (Raspberry Pi 5) | Flathub builds for aarch64 *to be checked* | Flathub aarch64 *to be checked*; proxies matter most there |
| Fits Neo rules | yes | yes: still **one program, NeoFilm**, features added to it, no new app |

## 5. The proposal: NeoFilm with four levels

One video program, **NeoFilm**, one icon, one entry in the Neo menu. Inside it, the level is a switch in the View menu and in the settings corner (Puma rule, 991 to 1000):

| Level | SR | Under the hood | Version | Looks like |
|---|---|---|---|---|
| **Quick** | **Brzo** | Shotcut, Simple layout, big buttons, one video and one music track shown | 1.0 | Elements *Quick* |
| **Guided** | **Vođeno** | the same window, with a Neo Guide wizard in a side panel (*Cut out the boring part*, *Add a title*, *Music under speech*, *Make it for the phone*, *Old VHS look*…) | 1.0 first 3 guides, 1.1 the rest | Elements *Guided* |
| **Expert** | **Stručno** | full Shotcut, every panel, in the Neo dark theme | 1.0 | Shotcut / Elements *Expert* |
| **Pro** | **NeoFilm Pro** | Kdenlive opens the same project (through OpenTimelineIO) for multicam, masking and the deep effect stack | 1.3 | Kdenlive in the Neo dark theme |

- **Default:** Quick for a new user and in Kids' Room, Expert once the user picks it; the choice is kept per profile (`ENVARC:film/level`).
- **Moving up** is one click (*View › Level › Expert*); **moving to Pro** is *File › Open in Pro mode*, which writes an OTIO file and opens it in Kdenlive; the original Shotcut project stays.
- **Menus and keys:** NeoFilm icon in Start › Video and a pull-down *NeoFilm › Level*; shortcuts with the Win key, none on Z or Y; Neo DOS `FILM LEVEL QUICK | GUIDED | EXPERT | PRO`, `FILM NEW FROM ALBUM`, `FILM ENGINE`.
- **Simple look on or off (owner, 23 December 2026):** *Settings › Video › Simple look* (also NeoFilm › Settings) is one switch, **On** by default. **On**: the dark *Editing Room* theme and the Simple layout (big buttons strip, large player). **Off**: the plain Shotcut look and layout, following the desk look (light or dark). The level (Quick, Guided, Expert, Pro) and the switch are independent, so Expert can also run in the Simple look. Kept per profile in `ENVARC:film/simple` (`ON` / `OFF`); Neo DOS `FILM LOOK SIMPLE ON | OFF`; pull-down *NeoFilm › View › Simple look*. Part of V1 and V2.
- **Dark theme:** *Editing Room* (SR *Montažna sala*): Neo dark palette on Fusion Dark, softer contrast, Neo accent colour; a light variant follows the desk look. Inspired by the dark editing rooms of TV broadcasters and by Elements' grey (Adobe, 2023).

**Name of the simple editor:** the working name was "Video Elements", but *Elements* is part of Adobe's product names (Premiere Elements, Photoshop Elements). The owner decided (23 December 2026): it is called **Simple** (*NeoFilm Simple*, SR *NeoFilm Jednostavno*), and the switch is *Simple look*. Premiere Elements stays only as the reference we compare with (D2).

## 6. Can the video engine be switched like the web engine or the audio layer?

| Layer | What it is | Switchable? | Like |
|---|---|---|---|
| **Editing engine** | MLT (timeline, filters, transitions, project format) | **Not needed**: Shotcut and Kdenlive both use MLT. Other engines (GStreamer Editing Services under Pitivi, Olive's own engine) use other project formats, so a switch would only be an *export* | not like the web engine: web engines all read the same HTML; editors do not share one project format |
| **Project exchange** | OpenTimelineIO (OTIO): Kdenlive imports and exports it since 25.04; for Shotcut through an MLT adapter (*to be checked*) | **Yes**, by export and import | like *Convert to…* |
| **Decode and encode** | FFmpeg in software; VA-API and oneVPL (Intel Arc), VA-API (AMD), NVENC/NVDEC (NVIDIA), V4L2 (Pi 5); Vulkan Video later | **Yes**, chosen by itself or by hand | **like the audio layer** (Sonic Weapon: ALSA → PipeWire, best mode by itself) |
| **Processing** | CPU 8-bit, CPU or GPU 10-bit (Shotcut processing modes) | **Yes**, a setting | like effect profiles by GPU class ([EYE-CANDY.md](EYE-CANDY.md)) |
| **Display** | OpenGL, Vulkan (Shotcut on Linux since 26.6) | **Yes**, a setting | like Neo RTG profiles |

So Neo can offer **Settings › Video › Engine** with *Automatic* (default) and the choices per layer, shown in one line during export (*Exporting on Intel Arc, AV1, GPU 10-bit*), and `FILM ENGINE` in Neo DOS. The editing engine stays MLT for both levels, which is exactly what makes "one video manager from Quick to Pro" possible.

## 7. Serbian and Yugoslav angle

| Idea | What |
|---|---|
| Title pack | *Slava*, *Wedding*, *Graduation (matura)*, *School show*, *News* in the style of the evening news of the 1980s; Latin and Cyrillic, correct Serbian letters (Š Đ Č Ć Ž and Cyrillic forms) |
| Guided edit *Old VHS* | the look of a home tape from the 1980s (*Yugo VHS*): noise, colour bleed, date in the corner |
| Subtitles | speech to text in Serbian (Whisper, `sr`), written in Latin or Cyrillic by one switch, the same as in Cinema |
| Archive | FFV1 master (already in 286 to 291), the format film archives use; a *For the archive* preset in the spirit of the Yugoslav Film Archive (Jugoslovenska kinoteka) |
| Inspired by | Avala Film and Neoplanta (Yugoslav film studios); the editing rooms of TV Belgrade (RTB) |
| Upstream | Serbian translation of Shotcut kept at 100 % (part of 788) |

## 8. Kdenlive to 1.3 and Shotcut with the Simple look in 1.0: trade-offs

| | For | Against |
|---|---|---|
| **1.0 scope and risk** | One simpler program to tune in 1.0 (Kdenlive half of 727 moves out); smaller Linux box download | Shotcut must be learned and tuned instead; work on 727 changes, not disappears |
| **What the owner wants** | Dark, Elements-like, simple editor in the first release | — |
| **Power for pros** | Pro mode in 1.3 is still Kdenlive, with all its power | Studio users wait for multicam and masking until 1.3 (they can install Kdenlive from Flathub themselves before that) |
| **Engine and formats** | Same MLT engine, same FFmpeg, codecs and hardware encode, so 286 to 291 stay valid | OTIO bridge between the two editors is new work (V8) and loses some effects in transfer (*to be checked*) |
| **Upstream** | Small, clear patches (Simple layout) easier to get accepted | Two upstreams to follow in the long run (Shotcut from 1.0, Kdenlive from 1.3) |
| **Why 1.3, not 1.2** | 1.2 is close to its 250 pm line ([ROADMAP-1.3.md](ROADMAP-1.3.md)); Pro mode with the bridge is more than 5 pm | If 1.2 has room later, Pro mode can move forward |
| **Tutorials and habits** | Shotcut and Kdenlive tutorials both stay valid | Users switching from Premiere Pro find Kdenlive closer; that waits for 1.3 |

**Recommendation: yes.** Shotcut with the Simple look as NeoFilm in 1.0, Kdenlive as NeoFilm's Pro mode in 1.3.

## 9. Steps (reserved on 23 December 2026)

Main ends at step **1000** today; open PRs #284, #286 and #287 hold 1001 to 1091. The owner adopted this page and reserved **1092 to 1101** on 23 December 2026.

| Step (provisional) | What | Version | Work | Inspired by |
|---|---|---|---|---|
| V1 / 1092 | **NeoFilm on Shotcut**: Flatpak in the Linux box, *Editing Room* dark theme (Fusion Dark + Neo palette and style sheet), Neo fonts and language, Win key shortcuts; replaces the Kdenlive part of 727 | 1.0 | 1.5 pm | Premiere Elements (Adobe, Windows and macOS, 2004; 2023 as reference); Shotcut (Meltytech, 2011) |
| V2 / 1093 | **Quick level**: Simple layout (big buttons strip, one video and one music track shown, large player); patch offered upstream | 1.0 | 2 pm | Elements Quick view (Adobe, 2010s) |
| V3 / 1094 | **Guided level** through the Neo Guide (neo-guide.library): first 3 guides in 1.0, 10 more in 1.1 | 1.0 / 1.1 | 1 + 1.5 pm | Elements Guided Edits (Adobe, 2010s) |
| V4 / 1095 | **Quick film** from an Album selection or a DreamCatcher board (writes an MLT project, music from Gramophone); joins FA-5 / 1084 | 1.1 | 1.5 pm | Elements Instant Movie (Adobe, 2000s) |
| V5 / 1096 | **Serbian title and slideshow pack**, Latin and Cyrillic, *Yugo VHS* look | 1.0 | 1 pm | Elements Motion Titles (2020s); TV Belgrade news titles (1980s) |
| V6 / 1097 | **Settings › Video › Engine** per layer, `FILM ENGINE`, one-line engine report on export | 1.0 | 1 pm | Sonic Weapon (Neo, 331); HandBrake encoder choice (2003) |
| V7 / 1098 | **Smart helpers**, local and offline, off until turned on: Smart Trim, Smart Fix colour, Auto Reframe for phones, freeze frame with title, collage, style filter | 1.1 | 4 pm | Elements 2023 Artistic Effects, Smart Trim, Auto Reframe (Adobe) |
| V8 / 1099 | **Open in Pro mode**: OTIO bridge Shotcut → Kdenlive and back where possible | 1.3 | 2 pm | OpenTimelineIO (Pixar, 2017) |
| V9 / 1100 | **NeoFilm Pro mode = Kdenlive**: the Kdenlive parts of 727 and 847, 848 move here, Neo dark theme for Kdenlive | 1.3 | 3 pm (plus the moved Kdenlive work) | Kdenlive (KDE, 2002) |
| V10 / 1101 | Check in 1.3, with 1091: keep Shotcut + Kdenlive, or one own Neo Kit front end on MLT (option C) | 1.3 | 0.25 pm | — |

**In all:** 1.0 about **6.5 pm** (V1, V2, V3 first part, V5, V6), 1.1 about **7 pm** (V3 rest, V4, V7), 1.3 about **5.25 pm** (V8 to V10). The Kdenlive part of 727 (about 0.3 pm) leaves 1.0 for 1.3.

## 10. Decisions (all made by the owner on 23 December 2026)

| # | Question | Proposal |
|---|---|---|
| D1 | Name of the pro mode (VideoCraft is the converter today) | **Decided by the owner (23 December 2026): NeoFilm Pro**; VideoCraft stays the converter |
| D2 | Public name of the simple editor | **Decided by the owner (23 December 2026): Simple** (*NeoFilm Simple*, SR *NeoFilm Jednostavno*), not *Elements* |
| D3 | Kdenlive to 1.3 and Shotcut with the Simple look in 1.0 | **Decided by the owner (23 December 2026): yes**, NeoFilm Pro (Kdenlive) in 1.3 |
| D4 | Option B (small Shotcut patches, offered upstream) or A only (no patches) | **Decided by the owner (23 December 2026): B**, all the Shotcut patches accepted |
| D5 | Default level for a new user | **Decided by the owner (23 December 2026): Quick**; Kids' Room always Quick or Guided |
| D6 | Simple look as a switch | **Decided by the owner (23 December 2026)**: one video program with levels, and the dark Simple editor on or off in Settings |

## Sources

[Premiere Elements 2023, what's new (Adobe)](https://helpx.adobe.com/premiere-elements/desktop/using/whats-new-2023.html) · [Shotcut blog (releases 26.1 to 26.11)](https://shotcut.org/blog/) · [Shotcut 26.6: HDR](https://shotcut.org/blog/new-release-26.6.25/) · [Shotcut 26.9 (Phoronix)](https://www.phoronix.com/news/Shotcut-26.9) · [State of Kdenlive 2026](https://planet.kde.org/kdenlive-2026-04-18-state-of-kdenlive-2026/) · [Kdenlive 26.04](https://kdenlive.org/news/releases/26.04.0/) · [Kdenlive 26.12 (Linuxiac)](https://linuxiac.com/kdenlive-26-12-video-editor-adds-automatic-audio-ducking-11-new-effects/) · [DaVinci Resolve (Blackmagic Design)](https://www.blackmagicdesign.com/products/davinciresolve/) · [DaVinci Resolve 20 New Features Guide](https://documents.blackmagicdesign.com/SupportNotes/DaVinci_Resolve_20_New_Features_Guide.pdf)

## 11. The same idea for the whole OS (23 December 2026)

The owner, the same evening: *"Build the Simple look, the easy mode, as a principle for all Neo programs, even games, and the principle that they use the OS's features as much as they can."* Both are now rules at the top of [ROADMAP-1.0.md](ROADMAP-1.0.md):

| Rule | What | Step |
|---|---|---|
| Simple look everywhere | every Neo program and game has a dark Simple look with the main actions in front; one system switch plus one per program; `SIMPLE`, `ENVARC:simple`; in games big menus, default keys, easy level | **1118** (`neo-ui.library`, desk programs and Arcade first), 1.0, 2 pm |
| Use the OS fully | datatypes, logical names, Lux port, Plumber, Time Traveller, Brain, DreamCatcher, Gramophone, Tiles, Help, Neo DOS and Neo BASIC instead of each program's own copies; checked before a step counts as done | no step, every step carries its part |

Steps 1102 to 1117 are held by other open proposals (Enforcer 1102 to 1113, browser import 1114 to 1117), so this step is **1118**; next free: **1119**.
