# Neo Boing Platinum OS: leaner menus, working by task, and an experimental 3D/2.5D GUI

Analysis of 16 December 2026, **adopted by the owner the same evening** (*"Implement everything and reserve the steps"*): steps **789 to 805** are reserved in [ROADMAP-1.0.md](ROADMAP-1.0.md), and decisions D1 to D6 at the end are taken as proposed. Docs only, nothing coded yet. Serbian: [TASK-3D.sr.md](TASK-3D.sr.md).

**Short answer in three sentences**

1. Submenus stay only as one level and only for long lists of the same kind; everything else leads to **hubs** in one Prefs window, with 3-5 easy choices and a *More…* button.
2. Neo already has most parts of a "task-oriented OS" (DreamCatcher, Neo Plumber, Smart Drop, state save, What I changed, Ask Neo); what is missing is one shared object, the **Task**, which DreamCatcher opens and closes.
3. For 3D: **the desk stays 2D**, a **2.5D "Room"** view is added for orientation, and **spatial sound** works as a quiet helper; full 3D goes into 1.2, together with the GPU driver and VR (663-667).

---

## 1. Prefs hubs and menus

### 1.1 What we have today

| What | State |
|---|---|
| Step 699 | One **Prefs** (everyday, categories) + **Advanced Prefs**, shared search, menus of 5-7 items. First part coded in S-165 (Neo DOS `PREFS`, `ADVANCED`, `FIND`); the graphic window waits for Neo Kit 617-619 |
| Step 783 | *What I changed* (CHANGES) |
| Profiles 1.1 | Kid / normal / pro |

### 1.2 Proposal: two levels, no more

| Level | What the user sees | Rule |
|---|---|---|
| **Prefs home** | 8 large hub tiles + search at the top | No submenus. A tile shows the current state ("Theme: Platinum, Calm") |
| **Hub** | 3-5 **easy choices** as cards with a live preview (e.g. 4 theme thumbnails) | Change applies at once, *Undo* bar for 10 s |
| **More…** | The rest of that hub's settings **unfold in place** | No new window, no third level |
| **Advanced** | A switch at the bottom of the same window (Advanced Prefs is a mode, not a second program) | Pro profile has it on |

Proposed eight hubs: **Look**, **Sound**, **Network**, **Language and keyboard**, **Screen and power**, **Devices**, **User and profiles**, **Privacy and security**.

### 1.3 Pull-down menus: do submenus stay?

| Submenu stays | Leads to a hub |
|---|---|
| Recent files, theme list, language, Open with | Every "Settings…" item in a program (e.g. *View › View settings…* opens the Look hub at the right spot) |
| At most one level, at most 7 items | Anything with switches and sliders |

Rule: **the menu chooses, the hub adjusts.** Deep links also work from Neo DOS: `PREFS look/theme`.

### 1.4 What is better than Android and Windows

| Their problem | Neo answer |
|---|---|
| The same thing in two places (Windows: Settings and Control Panel) | Every setting has **one home**; other entries are only shortcuts |
| You do not know what you changed | *Undo* bar + *What I changed* list (783) |
| Search knows only the exact word | Synonyms in English (UK and US) and Serbian (both scripts): "wallpaper", "background", "pozadina" give the same result |
| A hidden expert world | Each setting shows its Neo DOS equivalent in small type (`SETENV look roots`), so the user learns the command line on the way |
| Too many choices for a beginner | Ready sets at the top of a hub: *For kids*, *For work*, *For play*, *Quiet evening* |

**Inspired by:** the AmigaOS Prefs drawer (Commodore, Amiga, 1985); MUI settings (Stefan Stuntz, Amiga, 1993); Mac OS X System Preferences (Apple, 2001); Android Settings (Google, 2008, Material 2014); Windows 11 Settings (Microsoft, 2021); KDE System Settings (KDE, 2008).

**Serbian angle:** the *Language and keyboard* hub puts **Cyrillic / Latin / both live** first, plus ekavian/ijekavian and the "Serbia" layout; a set *Like at home* (Serbian, 24-hour clock, day.month.year, dinar, Monday first).

---

## 2. Modern GUI paradigms: what to take while staying Neo

The Neo philosophy stays: **offline, no cloud AI, the user sees and approves, Neo Zen (calm by default), programs grow instead of new apps.**

| Paradigm | We take | We do not take | What we already have | Where it goes |
|---|---|---|---|---|
| **Generative UI** | "Build me a panel": Ask Neo picks only from a **closed set** of Neo Kit parts (button, list, chart) and saves it as a `.neoui` file the user can see and edit | A UI that changes by itself, unpredictably | Tiles, Neo BOOPSI (option D for 1.1) | Neo Kit, DreamCatcher |
| **Intent / agentic** | A **"What do you want to do?"** bar: verb + object ("shrink these photos and send them to Marko"). First by rules (a verb dictionary), later with Ask Neo. Always a **plan before running** | An agent that clicks by itself without asking | Neo Plumber (Plan 9 plumber), Smart Drop, Watch me, `AUTOMATE` | Find/Ask Neo, Neo DOS `DO` |
| **Spatial 3D** | 2.5D *Room* for overview, 3D in 1.2 | 3D as a mandatory desk | VR steps 663-667 | Desk (Cabinet) |
| **Multimodal input** | "This/here": voice + whatever is under the pointer or finger | Eye tracking as a requirement | SPEAK, voice commands (325-330), touch 693 | Neo Kit, SPEAK |
| **Zero-UI / ambient** | Triggers from the computer itself: time, battery, network, a plugged-in device ("when I plug in the camera, open import") | Biometrics, an always-on microphone, a camera that watches | `AUTOMATE`, Caretaker | Prefs › Privacy: all off until the user turns it on |
| **Progressive disclosure** | Hub › More… › Advanced; kid/normal/pro profiles | Menus that hide items by themselves (Office 2000 "personalised menus" confused people) | 699, profiles | Everywhere |
| **Context awareness** | *Focus* mode per task, denser screen for pro, larger for kids, dark in the evening | Guessing without explaining | Effects by GPU class, profiles | Prefs, Bar |
| **Human-in-the-loop** | Every automatic action shows: what, why, how sure, **Undo** | Silent actions | What I changed (783), Time Traveller, System map (779) | Everywhere, mandatory |

**Inspired by:** "Put-That-There" (Richard Bolt, MIT, 1980) for voice + pointing; the Plan 9 plumber (Bell Labs, 1992); ARexx (William Hawes, Amiga, 1987; in AmigaOS 2.0, 1990); Apple Automator (Mac OS X, 2005) and Shortcuts (iOS, 2018); generative UI in AI toolkits (2024-2025); Microsoft Office 2000 personalised menus as an example of what NOT to do.

**Serbian angle:** the "What do you want to do?" bar understands Serbian with its cases ("pošalji Marku", "slike od juče"), Cyrillic and Latin; voice commands come in Serbian first, not after English.

---

## 3. File and app as one object, and "editing inside the file"

Neo does not erase the difference between file and program, but **moves it out of the way**: the user works with **things** (a photo, a song, a letter), and the program is a tool that appears when needed.

| Idea | How in Neo | Inspired by |
|---|---|---|
| **Step into the file** | A double click or tap on a photo, video or text in Cabinet (or in the Room) opens **quick editing in place**: a bar with 5-7 actions (crop, rotate, trim, rename a heading). The code comes from the NeoPhoto/NeoFilm/Quill libraries; it is not a new program. *Open the full program* is one button | OLE 2 in-place editing (Microsoft, Windows, 1993); OpenDoc (Apple, Mac, 1994-1997); Amiga datatypes (AmigaOS 3.0, 1992) |
| **A file knows what it is** | Attributes and queries (who, when, which task) in Find | BeOS attributes and queries (Be Inc., 1996-1998) |
| **Document at the centre** | A new document is made from Cabinet (*New › Letter*), not "open the program, then New" | Xerox Star (1981) |
| **Verbs on the object** | Right click gives the verbs the object knows ("send", "translate", "shrink"), whichever program does it | Plan 9 plumber; Smart Drop (Neo) |

---

## 4. The Task as a basic object: DreamCatcher as beginning and end

A **Task** = a node of type *task* in DreamCatcher that holds: files, open windows (through state save 697), browser tabs, notes, a deadline in the Calendar, and a history of what was done.

| Moment | What happens |
|---|---|
| **Start** | In DreamCatcher: idea › *Make a task*. Or the "What do you want to do?" bar suggests a task |
| **Work** | *Open task* brings back every window and file exactly where it was. Everything you save while the task is active belongs to it automatically. The Bar shows the task name |
| **Pause** | *Park task*: save state, clear the desk. Another task opens on a clean desk |
| **End** | *Finish*: DreamCatcher writes a short report (what was made, which files), archives the task's desk, and the node moves to *Done* |

| Layer | How it shows |
|---|---|
| GUI | Tasks as tiles on the Bar; Win+Tab shows tasks, not windows |
| **Neo DOS** | `TASK NEW "Music video"`, `TASK OPEN`, `TASK ADD photo.png`, `TASK PARK`, `TASK DONE`, `TASK LIST` |
| **Neo BASIC** | A `TASK` object, `ON TASK OPEN DO …`, `FOR EACH FILE IN TASK` (e.g. a script that turns every image into a PDF when the task ends) |
| SDK | A program declares what it can save and restore (`task.save_state`, `task.restore_state`) |

**Inspired by:** KDE Plasma Activities (KDE, Linux, 2008); Microsoft Task Gallery (Microsoft Research, Windows, 2000); Mac Spaces (Apple, Mac OS X 10.5, 2007); Arc browser Spaces (The Browser Company, 2022); Lotus Agenda (Lotus, DOS, 1988) for things that find their own place.

**Serbian angle:** task templates *For school* (essay, presentation), *For paperwork* (official letter from 760-765, scanned documents, deadline), *Slava* (guest list, recipes, budget), *For music* (song, cover, video).

### 4.1 Demo jobs (examples)

| # | Job | What it looks like |
|---|---|---|
| D1 | **Music video for a song** (the owner's own) | DreamCatcher: task "Video". Drag the song from Gramophone and the record cover from a folder. In NeoFilm *step into the clip*, point with the mouse and say "cut here". End: MP4 export, task done, report |
| D2 | **School essay on Tesla** | Task from a template. Ask Neo (offline) suggests a plan, DreamCatcher turns it into an outline in Quill. *Step into* photos and crop them in place. End: PDF and send to the teacher |
| D3 | **Holiday photos** | Bar: "shrink these photos by half and send them to Marko". Neo shows the plan (14 photos, 48 MB › 9 MB, Pismo, recipient Marko), you click *Do it*, and *Undo* still works afterwards |
| D4 | **A children's story** (Kids' room) | Large nodes and stickers, by voice "add a cat here", print |

---

## 5. Experimental 3D / 2.5D Neo GUI

### 5.1 Three desk modes

| Mode | Description | Good for | Version |
|---|---|---|---|
| **Flat (2D)** | Today's Neo desk | Work, precision, text. **Default** | 1.0 |
| **Room (2.5D, isometric)** | A study seen from above at an angle: files are objects on the desk and shelves. Document = a notebook whose thickness follows its size; photo = a frame; music = a **vinyl record** (with its sleeve); video = a film reel or cassette; folder = a box or drawer; task = a desk of its own. Zooming from the Room back to Flat is one key | Overview, orientation, "where is what", kids, presenting | 1.1, experiment |
| **Space (3D)** | Windows and objects in 3D space, the camera moves; the same mode in VR (663-667) | Viewing, play, VR, showing | 1.2 |

Rule for mixing **2D/3D**: the window you work in is always **flat and sharp** (text in 3D reads badly); 3D is only surroundings, transition and overview. When you click an object in the Room, it "flies out" into an ordinary 2D window.

**Inspired by:** SGI fsn File System Navigator (SGI, IRIX, 1992); Xerox PARC Cone Trees (1991); Microsoft Data Mountain (Microsoft Research, 1998); Sun Project Looking Glass (Java, 2003-2004); BumpTop (Anand Agarawala, Windows/Mac, 2006-2009); the Compiz cube (Linux, 2006); Apple visionOS (2024); the Magic Cap room (General Magic, 1994); Amiga isometry: Populous (Bullfrog, 1989), Cadaver (Bitmap Brothers, 1990), Syndicate (Bullfrog, 1993); Knight Lore's Filmation (Ultimate, ZX Spectrum, 1984); RoboCop 3 filled polygons (Digital Image Design/Ocean, Amiga, 1991-1992); Virtuality 1000CS (W Industries, Amiga 3000 + two TMS34020 accelerators, 1991). A warning from history: Microsoft Bob (1995), a room that got in the way of work.

**Serbian angle:** a Room theme **"Room from '85"**: a Yugoslav flat of the 1980s, a Galaksija on the desk (1983), a cassette deck, a rug with a Pirot pattern, a calendar with a Yugo. A second theme: a **reading room** in the spirit of the National Library. Music as vinyl naturally carries your own record sleeves.

### 5.2 What your PC can drive (Threadripper PRO 3945WX, 64 GB, Arc B580 12 GB)

Important: today Neo has **no GPU driver** (class 0, the CPU draws through the UEFI framebuffer). The Arc driver is step 634.

| What | Today (class 0, CPU draws, 24 threads) | With an Arc B580 driver (class 3) |
|---|---|---|
| Flat 2D | Already works | Smooth, Full effects |
| **Room 2.5D**, 1920x1080 | **Yes, 60 fps** with pre-drawn objects (sprites) and redrawing only changed parts. Estimate: a few percent of CPU | Trivial, also in 4K |
| Space 3D, simple (hundreds of objects, textures, no shadows) | **Possible, ~30-60 fps** with a software rasteriser spread over 24 threads (estimate, not measured; comparison: Mesa llvmpipe) | 4K at 120 Hz with no trouble |
| Space 3D, pretty (shadows, reflections, glass) | No, too slow | Yes, the B580 is a current mid-range class card |
| VR | No | Yes, with OpenXR/Monado (663) |

| Other targets | Room 2.5D | Space 3D |
|---|---|---|
| Zen 2 / Intel 10th gen with integrated graphics (class 1, 649) | Yes, smooth | Yes, simple, 1080p |
| Raspberry Pi 5 (V3D 7) | Yes | Simple, 720p (untested, no ARM tester) |
| Old PC with no driver | Yes, CPU | No |

**Conclusion:** the 2.5D Room is the right experiment for now: it runs on your PC already on the framebuffer, runs on every NBPOS target, and does not wait for a GPU driver.

### 5.3 Texels and voxels: do they speed up 2.5D?

| Technique | What it is | For Neo |
|---|---|---|
| **Texel / sprite atlas (impostors)** | An object is drawn once (from 4-8 angles) into a texture, afterwards it is only copied | **The biggest speed-up for the Room.** Icons and objects are ready pictures in an atlas; the CPU only places them and sorts by depth. This is the path for class 0 |
| **Voxel Space (height map)** | Terrain from a height and colour map, drawn in columns | Excellent for **terrain in games** (a ship above a planet, Atoms in 3D) on the CPU; not needed for icons |
| **True voxels (3D grid of cubes)** | A world of cubes, easy to change | Excellent for a **level editor** (Atoms, Arena): the user stacks cubes. Too much for the desk |
| **Dirty rectangles** | Only what changed is redrawn | Mandatory with all of the above, as on the Amiga |

Answer: **yes, but the texel atlas (impostors) is the main gain for the desk; voxels are for games and level editors.**

**Inspired by:** Voxel Space (NovaLogic, Comanche, DOS, 1992); Filmation (Ultimate, 1984); MagicaVoxel (ephtracy, 2013) for the editor; impostors in games (2000s).

### 5.4 Spatial and pseudo-3D sound

Agreed: sound is underused, it helps orientation a lot and does not tire the eyes.

| Idea | How it works | Default |
|---|---|---|
| **Sound follows place** | A notification is heard from the side of the screen where its window is (left/right, gently); in the Room also distance | Yes, in the Calm profile, quietly |
| **Earcon per kind** | A short sound mark: a document rustles, a photo clicks, music crackles like a record, a folder sounds like wood | Yes (already part of theme sounds 600-611) |
| **Sonar** | "Where is…?" in Find: a quiet ping comes from the object's direction in the Room, louder as the pointer gets closer | On request |
| **Sound of a task's progress** | The end of a long job (export, copy) has a sound that rises while it runs | Yes, quietly |
| **Accessibility** | For low-vision users: the Room can be "walked" by sound and keyboard; every object says its name from its direction | Included in ACCESS (150-154) |
| **Games and VR** | Full HRTF 3D sound on headphones | In games |

**Best combination for work (recommendation):** **2D for work + the 2.5D Room for overview (one key) + quiet spatial sound everywhere.** Full 3D only for viewing, play and VR. That gives orientation without tired eyes and without losing precision.

**Inspired by:** SonicFinder (William Gaver, Apple Macintosh, 1989); earcons (Meera Blattner and colleagues, 1989); Amiga Paula stereo channels (Commodore, 1985); Aureal A3D (PC, 1997); Microsoft Soundscape (2018, open-sourced 2023); OpenAL Soft (LGPL, Linux/Windows, 2009 to today) and Steam Audio (Valve, Apache 2.0 since 2024).

**Serbian angle:** a sound set *Kafana and kolo*: notifications as a tamburica from the window's direction; in the Room from '85 the cassette deck plays from the corner of the room; *Ask Neo* speaks Serbian from where Dijana sits on the desk.

---

## 6. Libraries for developers (SDK)

Names as you proposed, with the `neo-` prefix like the other libraries; your short names stay as aliases (like the Amiga names).

| Library | Alias | What it gives | Built on |
|---|---|---|---|
| **neo-25dgui.library** | `25dgui.library` | Isometric grid, sprites and atlas (impostors), depth sorting, dirty rects, click on an object, Voxel Space terrain | neo-rtg.library; runs on class 0 |
| **neo-3dgui.library** | `3dgui.library` | Scene, camera, meshes, textures, light; a window as a plane in 3D; software rasteriser (multithreaded) + Vulkan through Mesa when there is a driver; OpenXR bridge for VR | neo-rtg.library; Warp3D/MiniGL aliases (581) |
| **neo-3dsound.library** | `3dsound.library` | Sound at a position (x, y, z), distance, HRTF on headphones, earcons, sonar | neo-ahi.library; OpenAL Soft or our own |

| Layer | Example |
|---|---|
| Neo BASIC | `SCENE`, `OBJECT 1 LOAD "ship.obj"`, `CAMERA 0,5,-10`, `ISO MAP 1`, `SOUND 3 AT x,y,z`, `VOXEL TERRAIN` (continuing B42/B43 SPRITE/LAYER/TILE) |
| Neo DOS | `LOOK DESK FLAT / ROOM / SPACE`, `SOUND SPATIAL ON` |

Note: real shared `.library` files come after Genode (BOOPSI/LIBS decision: C now, B after Genode, D for 1.1). Until then these are modules inside Neo Kit with the same API, so programs do not change when they become real libraries.

**Serbian angle:** the first SDK sample is a **3D Galaksija** that turns (the 1983 computer as a model) and the isometric *Room from '85*; documentation in English and Serbian from day one.

---

## 7. Games that show off the engine and the GUI

All are **original** games (no one else's names, pictures, music or levels), on the shelves of the existing Arcade. Each has: player against the computer, co-op against the computer, player against player over LAN, a school mode (through Neo School, 743-747), and a **level editor** that is part of the game itself.

| Working name | Inspired by | What it is | 2D › 2.5D › 3D › VR | Serbian angle |
|---|---|---|---|---|
| **Atoms** (new original game) | Atomix (Thalion, Amiga/Atari ST, 1990); KAtomic (KDE, GPL, Linux) | Slide atoms until you build the molecule | 2D board › isometric › 3D molecule in a voxel cube › VR "lab" | Chemistry levels for school with Serbian names; a pack *Pavle Savić's lab* |
| **Crystal: Jewels** (a mode of the existing **Crystal**, not a new game) | Columns (Sega, 1990); Bejeweled (PopCap, 2001) | Next to hexagonal blocks, a jewel-matching mode and a level editor | 2D › 2.5D hex board › 3D tower | Jewels with Pirot rug motifs; music from Gramophone |
| **Arena 22** (new original game) | Trex Warrior: 22nd Century Gladiator (Thalion, Amiga/Atari ST, 1991) | A short arena: your vehicle against drones, jump/shield pads, buying weapons between days. **A showcase users mod** (new arena, drone, weapon as a text file) | 2.5D isometric › 3D › VR | An arena in Belgrade in 2126, at Belgrade Waterfront (full game: Ušće, Terazije, Pula, Rome, Viminacium), destructible in the fight; drones called "Sparrows" |
| **Orbit** (new original game) | Elite (Acornsoft, BBC Micro, 1984); Frontier: Elite II (1993); Frontier: First Encounters (1995); Oolite (GPL, 2004) | A small space demo: one system, one ship, Newtonian flight, docking at a station, trade in 5 goods. Users add systems and ships | Vector 3D with textures, Voxel Space for landing › VR cockpit | The *Milanković* system, *Tesla* and *Pupin* stations, the ship *Galeb* (after the G-2 Galeb jet) |

**Important for Orbit and JJFFE:** JJFFE is a reconstruction of the **original** Frontier: First Encounters DOS executable; the new Amiga 68K port (November 2026) also needs the original game data and is not official. Neo **cannot ship** a game based on JJFFE. Proposal: **our own engine** on neo-3dgui.library; for fans, Oolite (GPL) in the Linux box and a *Bring your own files* page (as for OpenXcom) for those who own the original.

Order by difficulty: Crystal mode (easiest, the game exists) › Atoms › Arena 22 › Orbit.

---

## 8. Steps (reserved 16 December 2026)

| Step | What | Version | Estimate |
|---|---|---|---|
| 789 | Prefs hubs: 8 tiles, easy choices, *More…* in place, Advanced as a mode, *Undo* for 10 s, Neo DOS equivalent next to every setting, synonyms in search (upgrade of 699) | 1.0 | 1.5 pm |
| 790 | Menu rule: one submenu level, at most 7 items, "Settings…" leads to a hub, `PREFS look/theme` deep links | 1.0 | 0.5 pm |
| 791 | **Task** in DreamCatcher: open/park/finish, window state (697), Bar and Win+Tab by task, `TASK` in Neo DOS, `TASK` in Neo BASIC | 1.1 | 3 pm |
| 792 | **"What do you want to do?"** bar: English/Serbian verb dictionary, plan before running, Undo; later with Ask Neo (668-672) | 1.1 (rules), 1.2 (Ask Neo) | 2 pm |
| 793 | **Step into the file**: quick editing of photo, video and text in Cabinet from NeoPhoto/NeoFilm/Quill code | 1.1 | 2.5 pm |
| 794 | Multimodal "this/here": voice + pointer/finger | 1.2 | 1.5 pm |
| 795 | Ambient triggers (time, battery, device) and *Focus* per task, all off until the user turns them on | 1.1 | 1 pm |
| 796 | **neo-25dgui.library** (isometry, atlas, dirty rects, Voxel Space); moved into 1.0, first part coded 25 Dec 2026 (`user/neo-25dgui`) | 1.1 | 2.5 pm |
| 797 | **neo-3dsound.library** + spatial sound on the desk, earcons, sonar; moved to the end of 1.0, first part coded 25 Dec 2026 for Arena 22 (`user/neo-3dsound`, `GAMESOUND`) | 1.1 | 2 pm |
| 798 | **Room 2.5D** desk mode (objects by file kind, Room from '85) | 1.1, experiment | 3 pm |
| 799 | **neo-3dgui.library** (software rasteriser, Vulkan through Mesa, OpenXR bridge) | 1.2 | 4 pm |
| 800 | **Space 3D** desk mode, the same in VR | 1.2 | 3 pm |
| 801 | Crystal: Jewels mode + level editor | 1.1 | 1 pm |
| 802 | Atoms (2D/2.5D + editor), 3D/VR later | 1.1 / 1.2 | 2.5 pm |
| 803 | Arena 22 (2.5D, mod files, LAN) | 1.2 | 3 pm |
| 804 | Orbit (small space demo, our own engine) | 1.2 | 4 pm |
| 805 | Demo jobs D1-D4 + HTML demo and video (by the render rule, at a milestone) | with 791-798 | 1 pm |

Total ~38 pm: **1.0 = 2 pm** (789-790), **1.1 ≈ 20.5 pm** (with 805), **1.2 ≈ 15.5 pm**. The size note in ROADMAP-1.0 and the planned updates list are updated with these numbers.

Every feature gets an icon or a place in the start menu and an item in a pull-down menu (e.g. *View › Room*, *File › New task*), docs in English and Serbian, "Inspired by" and a demo.

---

## 9. Decisions (taken as proposed, 16 December 2026)

| # | Question | Decision |
|---|---|---|
| D1 | Hubs: the 8 proposed? | Yes |
| D2 | Advanced Prefs as a switch in the same window instead of a second window? | Yes (changes the 699 description) |
| D3 | Task in 1.1 or earlier? | 1.1, because it depends on DreamCatcher and state save |
| D4 | Room 2.5D as an experiment in 1.1, 3D in 1.2? | Yes |
| D5 | Game names (Atoms, Crystal: Jewels, Arena 22, Orbit) | Working names, change freely |
| D6 | Library names: `neo-3dgui`, `neo-25dgui`, `neo-3dsound` + your short ones as aliases? | Yes |

Sources checked: [Trex Warrior (Wikipedia)](https://en.wikipedia.org/wiki/Trex_Warrior), [Virtuality (Wikipedia)](https://en.wikipedia.org/wiki/Virtuality_(product)), [FFE on Amiga 68K (Generation Amiga, Nov 2026)](https://www.generationamiga.com/2026/11/01/frontier-first-encounters-finally-arrives-on-amiga-68k-31-years-after-its-pc-debut/).
