# The desk that is not flat: the 2.5D Room in promotion and how it is drawn (steps 1248 to 1259)

[Srpski](DESK-25D.sr.md)

The owner approved (24 December 2026, *"Sve navedeno"*) using the 2.5D Room (steps 796 and 798, [TASK-3D.md](TASK-3D.md)) to promote a different desk and a different way of working, tied to the features Neo already plans. The same night he asked how to draw the 2.5D view fast on every PC (OpenGL where it exists, Vulkan on strong cards, the CPU's multimedia extensions), whether everything in the OS can switch between 2D and 2.5D, and whether everything can be seen as an object. This page answers both; he adopted the answers as steps 1255 to 1258 (*"Yes, as adopted steps"*). **Documentation only, nothing is coded.**

The Room moved into 1.0 (the owner, 24 December 2026): 796 and 798 come as the first round after 5 %, with an ISO to test; demos and the advanced parts (797, 801, 802, 805, the 2.5D part of 828) at the end of 1.0. The steps below follow that order. The Room keeps its own rule: **the desk stays 2D by default, and the window you work in always stays flat.**

## 1. Four messages for promotion

| # | Message (EN) | Poruka (SR) | Shown with | Steps |
| --- | --- | --- | --- | --- |
| 1 | **A desk that is not flat.** The 2.5D Room: programs and files as objects in a space, with your Tasks and the Brain in the same room | **Sto koji nije ravan.** Soba 2.5D: programi i fajlovi kao predmeti u prostoru, a tvoji Zadaci i Mozak u istoj sobi | the Room from '85 (Galaksija on the desk, Pirot rug), a task desk, the Brain shelf | 798, 791, 816, 1248 |
| 2 | **It works, it does not ask for attention.** Quiet spatial sound, nothing that blinks, a sound profile for each way of working | **Radi, ne traži pažnju.** Tih prostorni zvuk, ništa ne treperi, profil zvuka za svaki način rada | the notification comes softly from the side of its object; *Quiet* turns the room silent | 797, 1225, 1249 |
| 3 | **Everything at hand.** The 2.5D desk with the same keys as the 2D one, Win+Space search and quick actions | **Sve na dohvat ruke.** Sto 2.5D sa istim tasterima kao 2D, pretraga Win+Space i brze radnje | Win+Space, type *račun*, the room turns to the folder and lights it | 921, 1234, 1235, 1250 |
| 4 | **One desk, two views.** 2D for quick work, 2.5D for a look over everything, the same data | **Jedan sto, dva pogleda.** 2D za brz rad, 2.5D za pregled, isti podaci | one key, the same files move from Flat into the Room and back | 798, 1251 |

**Tagline (PROPOSAL, waiting for the owner's approval):** *"A desk that helps you see your work, not chase it."* / *„Sto koji ti pomaže da vidiš svoj posao, a ne da juriš za njim.”* Serbian short alternative (also a proposal): *„Posao na pogled, ne u poteri.”*

**Lines already adopted, used where they fit:** the three promo lines in their order (*Retro look, local brain.* / *Your assistant runs on your PC. Offline.*, coming in 1.2 / *Retro but future ready.*) close the video; *An OS that grows with you.* / *OS koji raste sa tobom.* goes with message 4 (start Flat, open the Room when you want); *Easy on top, power underneath* explains the two lines of every step below. No comparison that names other products and no superlatives about them.

**Concept sketch (24 December 2026):** a 32-second animated sketch of the Room (SR and EN) from [video/room-25d-sketch.html](video/room-25d-sketch.html) (open with `#sr` or `#en`); it is a sketch, not the step 1252 video.

**Main visual (recommendation):** the 2.5D desk is the main picture of the promo video and the demo: the opening shot, the poster and the social images. The Room from '85 is the Serbian angle that no one else has: a Yugoslav flat of 1985 with the Galaksija on the desk, the Pirot rug, a vinyl record for Gramophone and a film reel for NeoFilm, and Dijana asleep on the rug.

## 2. Steps 1248 to 1254: the promoted features and the promo material

Every step has a GUI entry with graphical output, a Neo DOS command and a Neo BASIC statement, and an end-user line and a power-user line.

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1248 | **Tasks and the Brain in the same room**: each Task (791) is its own desk in the Room with its files, windows and notes; a Brain shelf (816) on the wall shows what belongs to the task (notes, related files, the next step); a DreamCatcher board hangs as a corkboard and opens on a click | `ROOM TASK <name>`, `ROOM SHELF BRAIN ON/OFF` / Room › *Tasks*, right click on the shelf › *What is this?* / `ROOM TASK "School"` | Rooms (Austin Henderson and Stuart Card, Xerox PARC, 1986); KDE Plasma Activities (Linux, 2008); Data Mountain (Microsoft Research, 1998) | 1.1 (with 791 and 816) | 1.5 pm |
| 1249 | **A calm room: quiet spatial sound, nothing blinks**: sounds come from the side of their object, softly (797); four sound profiles by way of working: *Work* (only errors and finished jobs), *Focus* (silent, the *Quiet* switch 1225), *Review* (soft earcons as you pass objects), *Play* (all); nothing flashes, attention is a soft light on the object, never a bounce; a CI check *No flicker* fails any Room element that flashes more than three times a second | `ROOM SOUND WORK/FOCUS/REVIEW/PLAY`, `ROOM MOTION CALM` / Quick panel › *Room sound*, Prefs › Room / `ROOMSOUND "work"` | Calm Technology (Mark Weiser and John Seely Brown, Xerox PARC, 1995); SonicFinder (Apple Macintosh, 1989); WCAG 2.0 three flashes rule (W3C, 2008) | 1.0 (end, with 797) | 1 pm |
| 1250 | **Everything at hand: the same keys in 2D and 2.5D**: every key of the flat desk does the same in the Room (arrows move between objects, Enter opens, Delete to the Bin, Win+Space search turns the room to the object and lights it); right click on an object gives the same quick actions (1235) and *Send to…* (1234); a CI check *Same keys* compares the key tables of Flat and Room | `ROOM KEYS CHECK`, `ROOM FIND <words>` / Win+Space, right click on an object / `ROOMFIND "invoice"` | Quicksilver (Blacktree, Mac OS X, 2003); Workbench keyboard control (Commodore, AmigaOS 2.0, 1990) | 1.0 (with 798) | 1 pm |
| 1251 | **One desk, two views**: Flat and Room are two views over the same Cabinet data: move, tag or delete in one and the other shows it; positions in the Room are kept in `ENVARC:room/`; *Review today* opens the Room with today's touched objects lit (Time Traveller and the Brain know what changed) | `LOOK DESK FLAT/ROOM`, `ROOM REVIEW TODAY` / View › Desk › *Flat*, *Room*, *Review today* / `LOOK "desk room"`, `ROOMREVIEW` | Model-View-Controller (Trygve Reenskaug, Smalltalk-80, Xerox PARC, 1979); Finder icon and list views (Apple, Macintosh, 1984) | 1.0 (with 798) | 1 pm |
| 1252 | **Promo video *A desk that is not flat*** (SR and EN, 60 to 90 s, English video with English pictures): four scenes for the four messages, the Room from '85 as the opening shot, the three promo lines and the channel end card; rendered at the Room's GUI milestone (render rule) | — / — / — (video) | Boing Ball demo (Commodore Amiga, 1984) | 1.0 (Room milestone) | 0.5 pm |
| 1253 | **HTML demo *The Room*** (SR and EN): walk the room, open a task desk, Win+Space, switch Flat and Room, sound profiles; marked *planned* until 798 runs | — / demo page / — | SGI fsn demo (IRIX, 1992) | 1.0 (Room milestone) | 0.5 pm |
| 1254 | **Promo kit**: a brochure page, a poster, four social images (one per message), a README section *The desk that is not flat* once the tagline is approved; every piece carries the channel links | — / — / — | | 1.0 (Room milestone) | 0.25 pm |
| | **Steps 1248 to 1254** | | | | **5.75 pm**: 1.0 = 4.25 (1249 to 1254); 1.1 = 1.5 (1248) |

**For the end user, and for the power user:**

| Step | End user (on top) | Power user (underneath) |
| --- | --- | --- |
| 1248 | Walks into a task and sees everything for it | What the shelf shows is a rule list in the Brain, readable and editable; `ROOM TASK` in scripts |
| 1249 | The room is quiet and nothing blinks | Four profiles, each event's sound and side editable, `ENVARC:room/sound.prefs` |
| 1250 | The same keys work everywhere | Key table as a text file; *Same keys* check in CI |
| 1251 | One key between two views | Positions, layout and *Review* rules as files in `ENVARC:room/`, `ROOM REVIEW` with a date |
| 1252 to 1254 | Sees the Room in one minute | Script, shot list and demo source in the repository |

## 3. Answers to the owner's questions (24 December 2026)

### 3.1 A fast 2.5D picture on every PC, without a big cost

One library, `neo-25dgui.library` (796), with **three back ends over the same sprite atlas** (impostors: each object drawn once as a picture, then only moved and layered):

| GPU class | How it draws | What we gain |
| --- | --- | --- |
| 0 (no driver, framebuffer) | software with SIMD: SSE2 as the floor and AVX2 when the CPU has it on x86_64, NEON on ARM; blits, alpha, scaling and depth sort of sprites, and only the dirty rectangles are redrawn | smooth on every PC; the biggest gain for the least work |
| 1 and 2 | OpenGL ES 3 through Mesa: one textured quad per object, all in one instanced draw | almost no CPU work, saves battery |
| 3 | Vulkan first **through Zink** (OpenGL on Vulkan, part of Mesa); a thin own Vulkan path only if measurements show it is worth it | Vulkan without writing a second renderer |

Honest state: Neo has no 3D GPU driver today; OpenGL and Vulkan come with Mesa in the driver domain (Genode, the Linux driver domain). Until then the SIMD path is the Room. That is why it comes first. No ray tracing for 2.5D; that stays with 838 for 3D.

### 3.2 Can everything switch between 2D and 2.5D?

Yes, it can, but it only helps in **containers**, the places where you look over many things: the desk, folders in Cabinet, a Task, the Treasury shelf, Arcade and the Arcade Hall, Gramophone's library, the Album, Help and the Library of knowledge (about 8 to 10 places). In text, forms, settings, Neo DOS and every window you edit in, the switch would only be in the way: slower, harder for accessibility, nothing added. The transition takes about 250 ms and is off under *Quiet* (1225) and reduced motion (922).

### 3.3 Can everything be seen as an object?

Technically yes: a datatype can draw itself (828), and an unknown type gets a plain box with its icon. But not everything should be: 10 000 files become boxes by group, and abstract things (settings, the network, a process list) stay lists. **The rule: an object for what you own and collect, flat for what you edit.**

## 4. Steps 1255 to 1259: how the Room is drawn, where it is used, and 3D on the GPU

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1255 | **SIMD path of `neo-25dgui.library`**: sprite blit, alpha, scaling and depth sort with SSE2 (floor) and AVX2 (when present) on x86_64, NEON on ARM (stub until ARM is tested), chosen at start by CPUID; dirty rectangles; `BENCH ROOM` measures frames | `BENCH ROOM` / SysInfo › *Room speed* / `ROOMBENCH` | Amiga Blitter (Commodore, 1985); MMX (Intel, 1997); Pixman (freedesktop.org, 2007) | 1.0 (with 796) | 1.5 pm |
| 1256 | **GPU back ends**: OpenGL ES 3 through Mesa for classes 1 and 2 (instanced quads), Vulkan through Zink for class 3; chosen by the GPU class and stepped down by the watchdog of 838; the same atlas and API as 1255 | `ROOM DRAW AUTO/SOFT/GL/VULKAN` / Prefs › Room › *Drawing* (under *Expert*) / `ROOMDRAW "auto"` | Warp3D (Amiga, 1998); Zink (Mesa, 2018) | 1.0 end (when Mesa runs in the driver domain) | 1.5 pm |
| 1257 | **2D and 2.5D in the containers**: the switch View › *Room view* in Cabinet folders, Task, Treasury, Arcade, Gramophone's library, Album, Help and the Library of knowledge; never in editing windows; 250 ms transition, off under *Quiet* and reduced motion | `VIEW ROOM/FLAT` in each program / View › *Room view* / `VIEW "room"` | Cover Flow (Apple, iTunes 7, 2006); File System Navigator (SGI, IRIX, 1992) | 1.0 end (desk and Cabinet), 1.1 (other programs) | 2 pm |
| 1258 | **Objects rule and groups**: an unknown type is a plain box with its icon; more than about 200 objects in one place become boxes by group (type, date, tag); abstract things stay lists; a CI check *Objects or flat* keeps the rule | `ROOM GROUP BY TYPE/DATE/TAG` / Room › *Group by* / `ROOMGROUP "date"` | Datatypes (AmigaOS 3.0, 1992); Data Mountain (Microsoft Research, 1998) | 1.0 (with 798) | 0.75 pm |
| 1259 | **3D on the GPU, card by card** (the owner, 24 December 2026): Vulkan and OpenGL through Mesa in the Linux driver domain (part 2 of 336), in this order: **Intel Arc first** (ANV with the Xe kernel driver, the Arc B580 of the test PC), then **current AMD** (RADV, RDNA 2 to 4) and **current NVIDIA** (NVK with Nova or nouveau, Turing and newer), then **older cards** (the 2010 to 2020 path of 649); each card turns on 1256 by itself; this is the **bridge** until the native GPU kernel drivers 1267 to 1269 replace it card by card (the owner, 24 December 2026) | `GFX 3D` (which card, which driver, Vulkan version) / SysInfo › *Graphics* › *3D* / `GFX3D$` | Picasso96 card drivers one by one (Amiga, 1996); Mesa (Brian Paul, 1993) | 1.0 (Arc), 1.0 end or 1.1 (AMD, NVIDIA, older; with 634, 649, 661) | about 6 pm for Arc; AMD and NVIDIA counted in 634, 649, 661 |
| | **Steps 1255 to 1259** | | | | **11.75 pm**: 1.0 = 10.75; 1.1 = 1 (half of 1257) |

**Order (the owner, 24 December 2026):** 1255 (SIMD) is a priority in 1.0 and comes with the first Room round; 1256 (GL, Vulkan) turns on only when the 3D driver of 1259 exists. Intel Arc first, because it is the card of the owner's test PC; current AMD and NVIDIA next, older cards last.

| Step | End user (on top) | Power user (underneath) |
| --- | --- | --- |
| 1255 | The Room is smooth on an old PC | `BENCH ROOM`, the SIMD level shown in SysInfo |
| 1256 | Faster on a strong card, nothing to set | Choice of back end, frame log, step-down rules |
| 1257 | One switch *Room view* where it helps | Per program on or off, transition length in `ENVARC:` |
| 1258 | A tidy room even with many files | Group rules and the threshold as a file |
| 1259 | 3D just works on the Arc, later on AMD and NVIDIA | `GFX 3D` shows the card, the driver and the Vulkan version |

Serbian angle: the Room from '85 (Galaksija, Pirot rug), the *Kafana and kolo* sound set in the *Play* profile, the task desks *Slava* and *For paperwork*, all promo pieces in Serbian first with the same pictures in English.
