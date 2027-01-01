# Hi Fi Sound Box with a modern face, and the same for every native program (draft, steps 1739 to 1760 proposed)

*Serbian: [SOUNDBOX-MODERN.sr.md](SOUNDBOX-MODERN.sr.md). Status: **adopted on 31 December 2026** (the owner: *"Usvoji sve, kako je predloženo"*), written into ROADMAP-1.0 (steps, priority with Quill's 1675 to 1690, the principle in the introduction) and CONTRIBUTING rule 12. **Coded on 1 January 2027 (round 125): 1739 to 1752**; what is left of 1739, 1745, 1747, 1748 and 1751 stands in ROADMAP-1.0. Section 1 below describes the program before that. Numbers 1739 to 1760 were free on main and in the open pull requests (#415 to #420 hold 1700 to 1738) on 31 December 2026; check again before writing them in.*

The owner (31 December 2026): *"Generally I am happy with the ideas and planned functions of our native programs. We modernised Quill nicely; I would like to modernise the GUI and the functions of all our native programs the same way. As the example I take the music box, aka Gramophone, as a multi-purpose sound editor. It looks like an 8/16-bit program in its GUI, although it has good abilities."*

**Short answer.** The functions are fine and mostly planned (Wave, Production, Sonic Catcher, radio, visualisers, sound fonts, steps 867, 885 to 893, 1530 to 1551). What looks 8/16-bit is the **shell around them**: small fixed windows, a blocky enlarged bitmap font, one separate window per mode, and the editor (Wave) with no window at all. The proposal is one modern **Sound Box window with rooms**, drawn smooth and resizable, with the habits people know from Audacity 4, Ardour 9 and LMMS, and then the same **shell for every native program** (Quill's steps 1675 to 1682 become its first user). The retro face stays as a switch, not as the default prison.

## 1. Why it looks 8/16-bit today (checked in the code on main, 31 December 2026)

| What | Where in the code | What the eye sees |
| --- | --- | --- |
| Every window is a fixed **640 × 400** | `const W: i32 = 640; const H: i32 = 400;` in `gramwin.rs`, `production.rs`, `catcher.rs` | a small box in the middle of a 1920 × 1080 screen, no resizing, no maximise |
| Text is the **8 × 16 bitmap font**, enlarged 2× or 3× for the display | `c.text(x, y, …, 3, colour)` in `hifi_front` | blocky digits and titles, like a 1980s home computer |
| Everything is drawn from **flat rectangles** at fixed pixel places | `c.rect(10, 26, 282, 262, …)` and so on | no rounded corners, no shadows, no depth; it does not follow SCALE |
| **One window per mode**: Disc and radio (`GRAMOPHONE`), Production (`PRODUCTION`), Sonic Catcher (`CATCH`), the sound font editor | four separate programs on the Bar | it feels like four little tools, not one sound program |
| **Wave (the editor) has no window** | `talas.rs`: Neo DOS only (`TALAS VIEW`, `CUT`, `FADE`…) | the strongest part, the editor, is invisible to a mouse user |
| Wave keeps **16-bit mono at 24 kHz, 20 seconds** at most | `talas.rs` (20 s buffer) | not yet a real editor for a song or a podcast |
| The player lists **one folder, 40 tracks** | `gramwin.rs` `MAX` | no library, no covers, no search (planned in 1533, 1534) |
| One-letter keys as the main way in | O folder, V visualiser, R radio, Q quality, N/P/S | quick for us, hidden for everybody else |

What is already good and stays: the plain-text settings (`ENVARC:gramplace`, `gramskin`), the Neo DOS commands for everything, markers kept in the WAV's own `cue ` chunk, live preview `TALAS TRY` and `BYPASS`, stereo at the file's own rate (1530), FLAC, Ogg and Opus (1531), the radio from the open directory, the skins per look.

## 2. What modern FLOSS sound programs do (state of 31 December 2026)

| Program (licence, year) | What its window does that people now expect | What we take | What we do not take |
| --- | --- | --- | --- |
| **Audacity 4.0** (GPL, September 2026, new Qt 6 interface) | coloured clips with a visible playhead, clips that can overlap and be moved, **workspaces** (a ready layout for a job), toolbars you arrange, a cleaner home tab | workspaces, coloured clips, clear playhead, the home screen idea; Audacity stays the engine behind Wave (1339) | its whole multitrack model inside Wave (that is Production's job, M10 *What we skip*) |
| **Tenacity** (GPL, fork of Audacity 3, to be checked) | the classic Audacity layout, themes, no telemetry | proof that a calm classic layout is still wanted: our *Classic* workspace | — |
| **Ardour 9** (GPL, 9.0 with a multi-touch GUI, 9.11 in late 2026) | resizable everything, mixer strips, regions, markers ruler, **multi-touch** on the editor and mixer, cue page for loops | touch and pinch zoom, the markers ruler, mixer strips for Production, take lanes for Sonic Catcher | its depth by default (it stays in 889 for power users) |
| **LMMS 1.3** (GPL, 1.3.0-alpha.2 in September 2026) | song editor, beat and bassline editor, piano roll, side browser of sounds and presets | the **side browser** of samples, presets and projects for Production | the floating sub-windows inside one window (they make a small screen messy) |
| **Zrythm** (AGPL, to be checked) | a modern single window, inspector panel at the side, timeline and panel at the bottom | the **inspector** (properties of what is chosen) at the side | — |
| **Kwave** (GPL, KDE) and **ocenaudio** (closed, only as a reference for ease) | a single-file editor that opens at once, effects with real-time preview | quick start and preview while the knob turns | — |

Sources: Audacity 4.0 release reports (Phoronix, OMG! Ubuntu, MusicRadar, Sonicstate, September 2026); Ardour 9.0 and 9.11 release notes (ardour.org); LMMS 1.3.0-alpha.2 note (AlternativeTo, September 2026). Tenacity and Zrythm states are marked *to be checked*.

## 3. Proposed steps for Hi Fi Sound Box (1739 to 1752)

Every step follows the standing rules: a place in the pull-down menu (in its group) and the start menu, the same function in Neo DOS and Neo BASIC, a tile in Prefs and *More options…*, easy on top and power underneath, the look of the OS theme, no new program (all inside Hi Fi Sound Box).

### 3a. The modern face (GUI)

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Serbian angle | Inspired by (source, platform, year) | Version | Size |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1739 | **One window, five rooms**: Hi Fi Sound Box opens one window with a slim rail of rooms: *Listen* (library, disc, radio), *Edit* (Wave), *Make* (Production), *Record* (Sonic Catcher), *Sounds* (sound fonts); `CATCH`, `PRODUCTION`, `TALAS` open the same window in their room | which rooms show, their order, the rail on the left or at the top; each room can still be torn off as its own window | `SOUNDBOX ROOM EDIT\|LISTEN\|MAKE\|RECORD\|SOUNDS` | room names in Latin and Cyrillic (*Slušaj, Uredi, Pravi, Snimaj, Zvuci*) | Ardour's Editor/Mixer/Cue pages (2020s); Audacity 4 home tab (2026); Amiga screens as rooms (1985) | 1.0 | 2 pm |
| 1740 | **Any size, smooth and sharp**: the window resizes and maximises, follows SCALE and EASIER, the text is the smooth system font (1683), buttons and icons come from the look's icon set as vectors; the big amber display becomes a clean, sharp display | minimum size, density *Comfortable / Compact*; the bitmap display stays in the retro face (1752) | `SOUNDBOX SIZE 1280 800`, `SOUNDBOX DENSITY COMPACT` | Cyrillic and Latin both drawn smooth in the display (the song names of the old YU records) | KDE Plasma and GNOME scalable apps (FLOSS); MorphOS (2000s) | 1.0 | 2 pm |
| 1741 | **Transport at the bottom, always the same**: one bar under every room with play, pause, stop, back, forward, the time, the loudness and the volume; it controls what is playing whatever room you are in; the Bar's mini player and the media keys use the same | which buttons, big or small, time as minutes or as bars | `SOUNDBOX PLAY\|PAUSE\|STOP` | — | Winamp (1997), Audacity transport toolbar (2000), the hi-fi deck front | 1.0 | 1 pm |
| 1742 | **Listen room like a modern player**: library as a grid of covers or a list, search as you type, by artist, album, folder, genre; *Now playing* with a big cover, the queue at the side; the disc and the Hi-Fi front become two *Now playing* faces | columns, sort, the face (*Cover*, *Hi-Fi*, *Disc*, *Turntable* for Roots); rides on the library 1534 and tags 1533 | `SOUNDBOX FIND "<words>"` | search ignores š/s, č/c, ć/c, đ/dj and Cyrillic/Latin (*Đorđe Balašević* = *Djordje Balasevic* = *Ђорђе Балашевић*) | Rhythmbox (FLOSS, 2001), Strawberry (FLOSS, 2018), foobar2000 (2002) | 1.0 | 2 pm |
| 1743 | **Edit room: the wave you can touch** (Wave's window, the window part of 867): the waveform of the whole file at the top, the zoomed part below, select with the mouse, cut, copy, paste, delete, fades drawn as handles on the wave, markers and regions on a ruler; spectrogram one click away | colours follow the look; waveform, spectrogram or both; the Neo DOS `TALAS` commands still work on the open sound | `TALAS VIEW` opens the room | *Cut a cassette into songs* is a button on the Start screen (1747) | Audacity 4 coloured clips and playhead (2026); Sound Forge (1993); AudioMaster (Amiga, 1987) | 1.0 | 3 pm |
| 1744 | **Effects at the side, heard before you choose**: an *Effects* panel lists effects by job (*Clean*, *Loudness*, *Shape*, *Space*, *Fun*); a click opens its knobs and you hear the change at once on the loop of the selection (TRY/BYPASS made visible); *Apply*, or add to a chain | chains saved as presets, shared with batch; inspector of the chosen region (length, rate, loudness) | `TALAS TRY`, `TALAS CHAIN SAVE <name>` | presets *RTS / Radio Beograd* (EBU R128, to be checked), *Narodna u kafani* (EQ), *Kaseta 1985* (tape hiss filter) | Sound Forge live preview (1993); Zrythm inspector; ocenaudio preview (reference) | 1.0 | 2 pm |
| 1745 | **Workspaces for the job**: one choice at the top: *Simple* (play and cut), *Podcast and voice*, *Music making*, *Recording*, *Classic* (Tenacity-like); each shows only the panels for that job | your own workspace saved from the current layout; *Simple* is the default for new users and the Kid profile | `SOUNDBOX WORKSPACE PODCAST` | a *School radio* workspace for teachers (with 743 to 747) | Audacity 4 workspaces (2026); Ardour window layouts | 1.0 | 1.5 pm |
| 1746 | **Tell Sound Box what to do and a visible history**: Alt+Q opens a field: *normalise*, *remove noise*, *spoji*, in Serbian or English, and the command opens; the *History* panel lists every change, a click goes back to any of them | words from LUX actions and plain words (982); history length | `SOUNDBOX DO "<words>"`, `TALAS HISTORY` | understands Serbian words in both scripts | Quill 1682; Word *Tell me* (2016); Photoshop History panel (1998) | 1.0 | 1 pm |
| 1747 | **Start screen with recipes**: Sound Box opens to *Recent* (with a small wave of each file) and recipes: *Clean a voice message*, *Cut a cassette or a record into songs*, *Make a ringtone*, *Record a podcast*, *Make a beat*; each recipe opens the right room and workspace | start screen on/off; your own recipes (a recipe is a Neo BASIC macro) | `SOUNDBOX START ON\|OFF` | *Digitalizuj porodičnu kasetu* (family tapes from the Yugoslav years), *Zvono od narodne* | LibreOffice Start Center (2011); GarageBand templates (2004) | 1.0 | 1 pm |
| 1748 | **Drag and touch**: drag a song from the Drawer, the desk or the Listen room to Edit or Make; drag a region out to the desk as a new file; pinch to zoom the wave, two fingers to scroll, on touch screens and touchpads | gestures map (1413); drag targets highlighted | — | — | Ardour 9 multi-touch (2026); Amiga drag to Workbench (1985) | 1.0 | 1 pm |

### 3b. The functions, one step further

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Serbian angle | Inspired by (source, platform, year) | Version | Size |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1749 | **Wave without the 20 seconds**: open a whole song, a lecture or a two-hour tape, in stereo at the file's own rate (as 1530 does for playing); edits are kept as a list and nothing is written until *Save*, so undo has no limit and is instant | the edit list is plain text beside the file (`.talas`), readable and scriptable; the native path stays when the Audacity engine (1339) comes in 1.1 | `TALAS OPEN <file>` same | long recordings of *sabor* speeches, lectures, family tapes | Audacity's non-destructive clips; ProTools edit lists (1990s) | 1.0 | 3 pm |
| 1750 | **Voice and music bed** in the Podcast workspace: two lanes in Edit, a voice and a music bed under it; the music goes quieter by itself when the voice speaks (ducking); export with podcast loudness | ducking amount and speed; still one file out, so Wave stays an editor and Production stays the multitrack | `TALAS BED <music.wav> DUCK 12` | intro jingles for local radio and school radio | Audacity Auto Duck (2000s); Hindenburg (reference, 2010s) | 1.0 | 1.5 pm |
| 1751 | **Sonic Catcher and Production with modern habits**: Catcher shows takes as lanes, punch in over a mistake, split on silence, listen to the input; Production gets a side browser of samples, presets and projects, mixer strips with meters, and more than four tracks (up to 16) | lanes on/off; track count; browser folders (`SAMPLES:`, `DH0:Music/`) | `CATCH PUNCH <from> <to>`, `PRODUCTION TRACKS 16` | sample folder *Srpski zvuci* (CC0 voices and shouts we record ourselves, from 872) | LMMS side browser (2004, 1.3 in 2026); Ardour take lanes and mixer strips | 1.0 | 2.5 pm |
| 1752 | **Retro face as a switch**: *Look of the program: Modern / Retro*; Retro brings back today's Hi-Fi front, the disc, the turntable for Roots, the bitmap display and the one-letter keys, inside the same resizable window; each look picks its default (Amiga and classic looks: Retro; Neo and modern looks: Modern) | per-look default in the theme file (`soundbox` part, Theme SDK); the one-letter keys keep working in both faces | `SOUNDBOX FACE MODERN\|RETRO` | the Gorenje hi-fi line and the RTB turntable as Retro faces (drawn by us, no brand marks) | Winamp classic and modern skins (2003); WMP skins | 1.0 | 1 pm |

**End user**: one program you can find, a start screen that says what it can do, the wave you can touch, effects you hear before choosing, a *Simple* workspace with only what you need. **Customisation**: rooms, workspaces, panels, density, the face, the transport buttons, your own recipes; all in Prefs › Sound › *Hi Fi Sound Box* and in *More options…*. **Serbian angle**: search that does not care about š/č/ć/đ and scripts, recipes for family tapes and ringtones from folk songs, presets for Serbian radio loudness, room names in both scripts.

## 4. The principle for every native program: "Modern face, retro soul" (*Moderno lice, retro duša*)

Quill (1675 to 1682) and Sound Box (1739 to 1752) are two answers to the same question. Written once, it becomes a rule for every native program (the 34 in [PROGRAMS.md](PROGRAMS.md)), and the shared parts go into `neo-ui.library` so each program does not draw them again.

| # | Rule | What it means in a window | Quill | Sound Box |
| --- | --- | --- | --- | --- |
| P1 | **One program, rooms inside** | modes are rooms (tabs or a rail) of one window, not separate programs on the Bar | — (one room) | 1739 |
| P2 | **Any size, smooth, sharp** | resizable, maximise, SCALE and EASIER, smooth system font, vector icons from the look's set; no fixed 640 × 400 | 1678, 1683 | 1740 |
| P3 | **Start screen with recipes** | *Recent* with a picture, *New* from templates or recipes, one key to a blank start | 1680 | 1747 |
| P4 | **Commands by job** | tabs or a side panel group commands by what you are doing; the pull-down menu (in groups, 1375) and the right-click menu (1412) stay | 1675, 1676 | 1744 |
| P5 | **See before you choose** | live preview of styles, effects, filters; *Apply* or *Cancel* | 1681 | 1744 |
| P6 | **History you can see** | a *History* panel; undo has no small limit; *undo instead of "Are you sure?"* (1417) | Win+U, 1417 | 1746, 1749 |
| P7 | **Tell it what to do** | Alt+Q field, Serbian and English, both scripts | 1682 | 1746 |
| P8 | **Workspaces: easy on top, power underneath** | *Simple* by default (and for the Kid profile), job workspaces, your own saved one | Simple 1118 | 1745 |
| P9 | **Drag, touch, Clips** | drag between rooms, programs and the desk; pinch and two-finger scroll; the system Clips shelf | 1677 | 1748 |
| P10 | **Follows the look; retro face as a switch** | colours, frame, icons, fonts and sound font of the OS theme (rule of 26 December 2026); the program's old face stays as *Retro* | 1684 | 1752 |
| P11 | **Same in Neo DOS and Neo BASIC** | every button has its command; keys of today keep working | `QUILL …` | `SOUNDBOX …`, `TALAS …` |
| P12 | **Fast and accessible** | opens in under a second, answers in 100 ms (1415), full keyboard use, high contrast and large text (1500 to 1510) | 1660 | 1749 |

### Shared steps for the principle (proposed)

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Serbian angle | Inspired by | Version | Size |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1753 | **Neo program shell** in `neo-ui.library`: one ready frame every native program uses: rooms rail, header with search and Alt+Q, side panel (inspector), transport or status strip at the bottom, start screen, History panel, workspaces, resizing and SCALE | a program declares its rooms, panels and recipes in a small text file; the look draws them | `LIBSTAT neo-ui` shows the version | rooms, recipes and Alt+Q words in SR (both scripts) and EN from day one | MUI (Amiga, 1993); GNOME HIG and libadwaita (FLOSS, 2021); KDE Kirigami (FLOSS, 2016) | 1.0 | 3 pm |
| 1754 | **The modern check** (*Moderna provera*): a list P1 to P12 in CONTRIBUTING and a CI check that every native window is resizable, uses the shell and has its commands in Neo DOS; a program that fails shows in a table, not as a broken build | the table in docs/STATUS; exceptions written with a reason (Neo DOS itself, games) | `TESTER MODERN` | — | Quill and Sound Box as the first two | 1.0 | 0.5 pm |
| 1755 | **Quill moves onto the shell**: Quill's tabs, side panel, start screen and Alt+Q (1675 to 1682) are built on 1753 instead of on their own, so the next programs reuse them | none new | — | — | — | 1.0 | 0 pm (inside 1675 to 1682, less work, not more) |
| 1756 | **NeoPhoto and NeoFilm with the modern face**: rooms (*Library*, *Edit*, *Export*), start screen with recipes (*Straighten a scan*, *Old photo of grandma*, *Film from the trip*), effects with preview, History | follows 1753 | `NEOPHOTO ROOM`, `NEOFILM ROOM` | recipe *Restore an old family photo* | Darktable, digiKam, Shotcut (FLOSS) | 1.0 | 3 pm |
| 1757 | **Sheet, Drawer and Prefs with the modern face**: Sheet gets tabs by job and a side panel; Drawer a side panel of places and an inspector; Prefs the start screen of the most used tiles | follows 1753 | — | — | LibreOffice Calc Notebookbar; Nautilus/Dolphin sidebars (FLOSS) | 1.0 | 2.5 pm |
| 1758 | **DreamCatcher, Neo BASIC, Voyager and Today with the modern face** | follows 1753 | — | — | — | 1.1 | 3 pm |
| 1759 | **The small programs** (Calculator, Clock, Caretaker, Lock screen, Snaps, Colour picker, icon editor, Tester's desk): only P2, P10, P11 and P12 (they are tiles and small windows; rooms would be too much) | follows 1753 | — | — | — | 1.1 | 1.5 pm |
| 1760 | **Lessons and help for the new face**: each program's F1 help, its lesson card (Lessons) and the manual show the modern face first and say *Retro face: one switch* | — | `LEARN SOUNDBOX` | SR and EN together, screenshots in the matching language | — | 1.0 | 1 pm |

**End user**: every Neo program looks and behaves like one family; what you learnt in Quill works in Sound Box, NeoPhoto and Sheet. **Customisation**: the shell has the same switches everywhere (rooms, panels, density, face, workspaces). **Serbian angle**: the shell speaks Serbian in both scripts first-class (Alt+Q, search without diacritics, recipes for Serbian homes and schools), which no big office or sound program does.

## 5. Sizes (estimate)

| Part | Steps | Version | Size |
| --- | --- | --- | --- |
| Sound Box, modern face | 1739 to 1748 | 1.0 | 16.5 pm |
| Sound Box, functions | 1749 to 1752 | 1.0 | 8 pm |
| The shell and the check | 1753 to 1755 | 1.0 | 3.5 pm |
| Other programs | 1756, 1757, 1760 | 1.0 | 6.5 pm |
| Other programs | 1758, 1759 | 1.1 | 4.5 pm |
| **Together** | 22 steps | | **1.0: 34.5 pm, 1.1: 4.5 pm, 39 pm in all** |

Order proposed: 1753 (the shell) together with 1683 (smooth letters), so Quill's 1675 to 1682 and Sound Box share it from the start; then 1739, 1740, 1741, 1743, 1749 (the editor gets its window and loses the 20 seconds); then 1742 and 1744 to 1748; 1750 to 1752; then 1756 and 1757, 1760; 1758 and 1759 in 1.1. If adopted, the ROADMAP size table (SR and EN) and the planned-updates lists get the rows.

## 6. Questions for the owner

| Question | Proposal |
| --- | --- |
| Adopt the 14 Sound Box steps (1739 to 1752)? | Yes, as above |
| Adopt the principle *Modern face, retro soul* (P1 to P12) as a rule for all native programs? | Yes, written into ROADMAP-1.0's intro and CONTRIBUTING, next to the general GUI principle |
| Shared steps 1753 to 1760? | Yes; 1753 first, so Quill and Sound Box are built on it |
| Default face | *Modern* in the Neo and modern looks, *Retro* in the Amiga, classic Mac and retro looks, one switch |
| Room names | SR: *Slušaj, Uredi, Pravi, Snimaj, Zvuci*; EN: *Listen, Edit, Make, Record, Sounds* |
| Where in the coding order | together with Quill's 1675 to 1690, since they share the shell and the fonts |
