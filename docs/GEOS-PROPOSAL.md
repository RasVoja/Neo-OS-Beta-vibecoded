# What Neo can learn from GEOS: proposal

**English** · [Srpski](GEOS-PROPOSAL.sr.md) · Proposal, 23 December 2026 · **Adopted the same day**

The owner asked (23 December 2026): *"What can we learn from GEOS and the GEOS office programs for the C64 and the 16/32-bit computers, and add to the Inspired by list for Commodore owners? Also research the updated GEOS for today's C64 Ultimate, MEGA65 and similar computers."*

> **Adopted** (the owner, 23 December 2026: *"We accept all, and write the Inspired by Commodore features and a plan for promotion among them"*): all twelve ideas, with steps **1066 to 1077** (section 5), the Commodore owners' *Inspired by* list (section 4, also in [COMING-FROM.md](COMING-FROM.md)) and the promotion plan (section 7, steps 1078 and 1079). Steps 1066 to 1073, 1078, 1079 are in [ROADMAP-1.0.md](ROADMAP-1.0.md), 1074 to 1077 in [ROADMAP-1.3.md](ROADMAP-1.3.md). The numbers 1001 to 1012 first suggested here were taken by another proposal the same day, so the GEOS steps start at 1066. The numbers from 1080 on went to other pages the same day.

The text below is the proposal, with the final step numbers. Every amount of work is an **estimate** (1 pm = 160 hours). "GEOS Office" is not the name of one product: here it means the GEOS office programs on the C64 and C128 (geoWrite, geoPaint, geoCalc, geoFile, geoPublish and the rest) and the PC office suite that grew out of GEOS (GeoWorks Ensemble, NewDeal Office, Breadbox Ensemble).

Same rules as for every proposal: new features go into programs that already exist, not into new programs; each one gets an icon or a place in the Neo menu and an item in a pull-down menu; everything is reachable from the GUI, Neo DOS and Neo BASIC; SR and EN together; *Win* in text; no shortcut on Z or Y.

## 1. What GEOS was, and what it is today

| Line | Who, when | What matters for Neo |
| --- | --- | --- |
| **GEOS 64** 1.0 to 2.0 | Berkeley Softworks, Commodore 64, 1986 (2.0 in 1988) | A whole desk with windows, menus, icons and proportional fonts in 64 KB; geoWrite and geoPaint in the box; Photo Scrap and Text Scrap carry pictures and text between programs; desk accessories open over any program; drivers for the 1351 mouse, joystick, light pen and KoalaPad; REU memory as a fast RAM disk. Commodore bundled it with the C64C for years |
| **GEOS 128, Apple II, Plus/4** | Berkeley Softworks, 1987 and 1988 | The same desk at 80 columns (640 x 200 on the C128) and on other 8-bit machines |
| **Add-on programs** | Berkeley Softworks, 1986 to 1988 | geoCalc (spreadsheet), geoFile (database with a drawn form), geoPublish (page layout), geoMerge (mail merge), geoSpell, geoDex (addresses), geoLabel, geoFont (bitmap font editor), geoChart, geoProgrammer, geoBASIC |
| **PC/GEOS: GeoWorks Ensemble** | GeoWorks, PC, November 1990 | An object-oriented system in C with objects (GOC), scalable fonts and a full office (GeoWrite, GeoDraw, GeoManager, GeoPlanner, GeoDex, GeoComm) on an 8088 with 640 KB |
| **PEN/GEOS on hand-held devices** | Tandy Zoomer (1993), HP OmniGo 100 (1995), Nokia 9000 Communicator (1996), Brother GeoBook (1997) | One system from the desk to the pocket |
| **NewDeal Office, Breadbox Ensemble** | NewDeal (late 1990s), Breadbox 4.0 (2001) to 4.1.3 (2009) | The PC line kept going for schools and old PCs |
| **FreeGEOS** | bluewaysw/pcgeos, Apache-2.0, open since 2016, still active in 2026 | The source of Breadbox Ensemble 4.13 (some modules taken out for licence reasons), built with an SDK on Windows and Linux, run in DOSBox or the pcgeos-basebox fork |
| **GEOS 2.0 source rebuilt** | Maciej Witkowiak, then Michael Steil for cc65 (2015 and 2016), mist64/geos | Readable source of the C64 and C128 KERNAL and drivers; also builds the gateWay 2.51 and Wheels variants. Public domain for the rebuilt work, the original GEOS keeps its licence |
| **MegaPatch 3 and GDOS64** | Markus Kanet: MegaPatch 3.3 (2018, now end of life), **GDOS64** 0.99 to 1.03 (February to May 2026) | GEOS 64 for fast hardware: up to 16 MB RAM disks, CMD and SD2IEC drives, Ultimate disk images, a task manager with up to 8 tasks, mouse wheel, smoother window dragging, a grid on the GeoDesk desk |
| **GEOS on the MEGA65** | MEGA65 C64 core with a 512 KB REU (guide updated 23 November 2026); **geos65**, a native MEGA65 GEOS "6.0" in early beta (Falk Rehwagen, on the rebuilt source) | GEOS in high resolutions and on every MEGA65 drive (SD, floppy, serial) is the goal; full colour is a stretch goal |
| **C64 Ultimate** | Commodore (new company), 2025, FPGA based on the Ultimate 64 by Gideon Zweijtzer | 16 MB of RAM that can act as an REU, HDMI, Wi-Fi, Ethernet, USB; GEOS bundled through a **planned** firmware update (to be checked when it ships) |
| **GeoUltra** 0.1 preview | Xander Mol, Ultimate 64, planned GPLv3, 2026 | A clean-room GEOS-compatible system: boots from a cartridge into the REU, two-pane file manager for USB and SD, converts GEOS files to `.cvt` when copying out and back when copying in, a shell with pipes. Not downloadable yet |
| **TeensyROM 0.9.1** | 10 December 2026 | GEOS 64 and GEOS 128 from a D81 image with no disk drive, USB mouse and GeoRAM emulation |

In words: GEOS is alive again because new Commodore hardware (C64 Ultimate, Ultimate 64, MEGA65, TeensyROM) gives it what it always lacked: lots of RAM, fast storage and a real mouse. The PC line lives on as FreeGEOS under Apache-2.0, which Neo may ship.

## 2. What Neo already has from GEOS (not counted again)

| From GEOS | In Neo | Step |
| --- | --- | --- |
| The GEOS look (1-bit or 4 colours, patterns, pages of files, small font) | GEOS Look in the theme file ([THEMES.md](THEMES.md), O1 to O6) | 307 |
| A full desk on very little memory | GEOS Look "light on purpose" (O5) and the desk memory budget | 307 |
| geoSpell | Spelling in every text field, Serbian in both scripts | 759 |
| RAM disk in the REU | `RAD:` and `TEMP:` | done |
| Many tasks (MegaPatch task manager) | Neo is multitasking from the start; Caretaker | done |
| Clipboard | Clips (clipboard history) | 218 |
| One office: write, sheets, drawing | Quill, Abacus, Canvas | plan |
| GEOS on a phone (Nokia 9000) | NBPOS on phones | 1.2 |

## 3. The proposal: twelve ideas

| # | Idea | Source | What it does in Neo | Platform | Neo version |
| --- | --- | --- | --- | --- | --- |
| G1 | **Scrap albums** in Clips | Photo Manager and Text Manager desk accessories | Named albums of pictures and text that survive a restart; leaf through them page by page and drop any page into any program | C64, 1986 | 1.1 |
| G2 | **Desk accessories in every program** | GEOS desk accessories (Calculator, Note Pad, Alarm Clock, Preference Manager) | The leftmost menu of every program (the GEOS menu) opens Calculator, Notes, Clock and alarm, Clips and Prefs as small windows over the program, without leaving it | C64, 1986; Macintosh, 1984 | 1.1 |
| G3 | **Mail merge** in Quill and Letter | geoMerge, geoLabel, geoDex | A letter, labels or envelopes filled from an Abacus table, Collection or the address book; print or send each one as mail | C64, 1987 to 1988 (to be checked) | 1.1 |
| G4 | **Bitmap font editor** in the Theme SDK | geoFont | Draw pixel fonts for themes (GEOS, ICE, Spectrum looks), test them in a sample text, save into `FONTS:` | C64, 1987 (to be checked) | 1.1 |
| G5 | **User levels** in every program | User levels in GeoWorks Ensemble 2.0 | Options › Level: Beginner, Intermediate, Advanced; the menus show fewer or more items; tied to the kid, normal and pro profiles | PC, 1993 (to be checked) | 1.1 |
| G6 | **Commodore 64 box** in Arcade, with a GEOS wizard | GEOS on the C64 and the C64 Ultimate | VICE in Arcade like the Spectrum box; a wizard sets the 1351 mouse on the real mouse, a 16 MB REU and your own GEOS disk images | C64, 1986; C64 Ultimate, 2025 | 1.2 |
| G7 | **Bridge to a real Commodore** in Cabinet | GeoUltra, GDOS64, Ultimate and MEGA65 network tools | D64, D71 and D81 images open as folders; GEOS files keep their info by `.cvt` conversion; send files to a C64 Ultimate, Ultimate 64 or MEGA65 on the local network | C64 Ultimate, Ultimate 64, MEGA65, 2025 and 2026 | 1.2 |
| G8 | **Open GEOS documents** | geoWrite, geoPaint, Photo Scrap formats (from the rebuilt source and its docs) | Quill opens geoWrite text, Album and NeoPhoto open geoPaint pictures and scraps; *Convert to…* ODT, Markdown, PNG | C64 and C128, 1986 to 1988 | 1.2 |
| G9 | **Page mode** in Quill | geoPublish; GeoWrite in Ensemble | Master pages, text frames linked across columns and pages, text flowing around pictures; templates for a school paper, a leaflet and a club bulletin | C64, 1987; PC, 1990 | 1.3 |
| G10 | **Draw your own form** in Collection | geoFile | Draw a card (fields, labels, boxes), then fill in records; search by filling in the same card | C64, 1987 (to be checked) | 1.3 |
| G11 | **Any device as the pointer** in Prefs | GEOS input drivers (1351 mouse, joystick, light pen, KoalaPad) | Prefs › Pointer: mouse, game pad or joystick, graphics tablet, touch; changed without a restart, one driver per device in `DEVS:` | C64, 1986 | 1.3 |
| G12 | **FreeGEOS in Arcade** | FreeGEOS (Breadbox Ensemble 4.13 source), Apache-2.0 | An optional package: the PC GEOS office in DOSBox, ready to start from Arcade, with Neo's Serbian translation sent upstream | PC, 1990 to 2026 | 1.3 |

### Inspired by and the Serbian angle, idea by idea

| # | Neo program, menu, Neo DOS | Inspired by (source, platform, year) | Serbian angle | About |
| --- | --- | --- | --- | --- |
| G1 | Clips › Albums; `CLIPS ALBUM` | Photo Manager, Text Manager (Berkeley Softworks, Commodore 64, 1986) | An album "Moji isečci" ready with Cyrillic and Latin sample text, so a user sees both scripts copy cleanly | 0.5 pm |
| G2 | The leftmost menu of every program › Desk accessories; `ACCESSORY <name>` | GEOS desk accessories (Berkeley Softworks, Commodore 64, 1986); Macintosh desk accessories (Apple, 1984) | Calculator with Serbian number format (decimal comma, 1.234,56), Clock with Serbian holidays in both calendars (Gregorian and Julian dates of the Orthodox feasts) | 1 pm |
| G3 | Quill › Tools › Mail merge, Letter › New › Series; `MERGE` | geoMerge and geoLabel (Berkeley Softworks, Commodore 64, 1987 to 1988, to be checked); geoDex (1987) | Serbian address order and postal codes of the Post of Serbia, envelope sizes C5 and DL, the vocative in greetings (*Poštovani Marko*, *Poštovana Jelena*) | 1.5 pm |
| G4 | Theme SDK › Fonts › Bitmap editor; `FONTEDIT` | geoFont (Berkeley Softworks, Commodore 64, 1987, to be checked) | Draw the Serbian italic forms of б, г, д, п, т (they differ from Russian italics); the Neo bitmap font is upright only today (step 374) | 1 pm |
| G5 | Options › Level in every program, Prefs › Profiles; `LEVEL` | User levels of GeoWorks Ensemble 2.0 (GeoWorks, PC, 1993, to be checked against the manual) | Beginner level for school pupils in Serbian Cyrillic by default, as the first reading script in Serbian schools | 1.5 pm |
| G6 | Arcade › Commodore 64 box, wizard GEOS; `C64BOX` | GEOS 64 (Berkeley Softworks, Commodore 64, 1986); C64 Ultimate (Commodore, 2025); VICE (VICE team, GPL-2.0, 1993 onward) | The C64 was one of the most common home computers in 1980s Yugoslavia; the box and the wizard speak Serbian, and a "Galaksija next door" note points to the Galaksija box if Arcade gets one | 1.5 pm |
| G7 | Cabinet › Disk images, Cabinet › Send to › Commodore; `SEND C64:` | GeoUltra (Xander Mol, Ultimate 64, 2026); GDOS64 (Markus Kanet, Commodore 64, 2026); MEGA65 network tools (MEGA65 team, 2020s, to be checked) | Help pages in Serbian for local Commodore clubs and owners; file names with č, ć, š, ž, đ turned into PETSCII-safe names with one clear rule (č → c and so on), shown before sending | 2 pm |
| G8 | Quill and Album › Open, *Convert to…*; `CONVERT <file> TO odt` | geoWrite and geoPaint (Berkeley Softworks, Commodore 64, 1986); mist64/geos (Michael Steil, 2016) | Old club letters, school work and magazine-era drawings from Yugoslav C64 owners come back as ODT and PNG; text written with local YU character sets is mapped to Unicode where the set is known (to be checked per set) | 1.5 pm |
| G9 | Quill › View › Page; `QUILL PAGE` | geoPublish (Berkeley Softworks, Commodore 64, 1987); GeoWrite (GeoWorks Ensemble, PC, 1990) | A school paper template in Cyrillic and Latin, in the spirit of the classroom papers of Serbian schools; a club bulletin in the look of *Svet kompjutera* (since 1984) pages, our own drawing, no copied art | 3 pm |
| G10 | Collection › New › Own form; `FORM` | geoFile (Berkeley Softworks, Commodore 64, 1987, to be checked) | Ready forms: school library card, home pantry list, a club's member list; field names in Serbian, sorting by the Serbian alphabet (Cyrillic order а б в г д ђ…, Latin order with dž, lj, nj as letters) | 1.5 pm |
| G11 | Prefs › Pointer; `POINTER <device>` | GEOS input drivers (Berkeley Softworks, Commodore 64, 1986) | Classrooms with cheap game pads instead of mice; texts of Prefs in both scripts | 1 pm |
| G12 | Arcade › Office classics › FreeGEOS; `ARCADE FREEGEOS` | FreeGEOS (bluewaysw, Apache-2.0, 2016 onward); Breadbox Ensemble (Breadbox, PC, 2001 to 2009); GeoWorks Ensemble (GeoWorks, PC, 1990) | Neo's Serbian translation of FreeGEOS goes upstream by the upstream rule (step 787) | 1 pm |

Together about **17 pm**: 1.1 = 5.5 pm (G1 to G5), 1.2 = 5 pm (G6 to G8), 1.3 = 6.5 pm (G9 to G12). 1.2 is close to full (about 250 pm), so only the three Commodore owner ideas go there; page mode, own forms, pointer devices and FreeGEOS go to 1.3. Nothing goes into 1.0: the GEOS Look (307) and spelling (759) are already there.

## 4. Inspired by: for Commodore owners

A list to add to the *Inspired by* pages and to the Commodore part of [COMING-FROM.md](COMING-FROM.md) once the owner picks ideas.

- **GEOS 64**: Berkeley Softworks, Commodore 64, 1986 (2.0 in 1988). Ideas G1, G2, G6, G11, and the GEOS Look (307).
- **GEOS 128**: Berkeley Softworks, Commodore 128, 1987. The 80-column desk.
- **geoWrite and geoPaint**: Berkeley Softworks, Commodore 64, 1986. Idea G8.
- **geoPublish**: Berkeley Softworks, Commodore 64, 1987. Idea G9.
- **geoFile**: Berkeley Softworks, Commodore 64, 1987 (to be checked). Idea G10.
- **geoMerge, geoLabel, geoDex**: Berkeley Softworks, Commodore 64, 1987 to 1988 (to be checked). Idea G3.
- **geoFont**: Berkeley Softworks, Commodore 64, 1987 (to be checked). Idea G4.
- **geoSpell**: Berkeley Softworks, Commodore 64. Already in Neo as step 759.
- **GeoWorks Ensemble**: GeoWorks, PC, 1990; user levels in 2.0, 1993 (to be checked). Ideas G5, G9, G12.
- **FreeGEOS**: bluewaysw, Apache-2.0, 2016 onward. Idea G12.
- **GEOS 2.0 rebuilt source**: Maciej Witkowiak and Michael Steil, Commodore 64 and 128, 2015 and 2016. Idea G8.
- **MegaPatch 3 and GDOS64**: Markus Kanet, Commodore 64, 2018 and 2026. Idea G7.
- **geos65**: Falk Rehwagen, MEGA65, beta. Idea G7.
- **GeoUltra**: Xander Mol, Ultimate 64, 2026 (preview). Idea G7.
- **C64 Ultimate**: Commodore, 2025. Ideas G6 and G7.
- **TeensyROM 0.9.1**: TeensyROM, Commodore 64 and 128, December 2026. GEOS with no disk drive and a USB mouse, the model for the G6 wizard.

## 5. Step numbers (adopted)

| Step | Idea | Version |
| --- | --- | --- |
| 1066 | G1 Scrap albums in Clips | 1.1 (first part coded, round 45) |
| 1067 | G2 Desk accessories in every program | 1.1 (first part coded, round 45) |
| 1068 | G3 Mail merge in Quill and Letter | 1.1 (command coded, round 45) |
| 1069 | G4 Bitmap font editor in the Theme SDK | 1.1 |
| 1070 | G5 User levels in every program | 1.1 (first part coded, round 45) |
| 1071 | G6 Commodore 64 box with the GEOS wizard | 1.2 |
| 1072 | G7 Bridge to a real Commodore in Cabinet | 1.2 |
| 1073 | G8 Open GEOS documents | 1.2 |
| 1074 | G9 Page mode in Quill | 1.3 |
| 1075 | G10 Draw your own form in Collection | 1.3 |
| 1076 | G11 Any device as the pointer | 1.3 |
| 1077 | G12 FreeGEOS in Arcade | 1.3 |
| 1078 | Promotion for Commodore owners: materials (section 7) | 1.1 |
| 1079 | Promotion for Commodore owners: release (section 7) | 1.2 |

Sizes: 1.1 = 6 pm, 1.2 = 5.25 pm, 1.3 = 6.5 pm, about **17.75 pm** in all.

## 6. Open points

| # | Question | Proposal |
| --- | --- | --- |
| P1 | GEOS itself is not free software. May Neo ship it? | No. Only VICE (GPL) and FreeGEOS (Apache-2.0) ship; the user brings their own GEOS 64 disks, the TeensyROM and GeoUltra way |
| P2 | Is the C64 Ultimate firmware open enough for G7? | Use only the documented network features of each firmware, check them when G7 starts, and keep MEGA65 and Ultimate 64 as the first targets if the C64 Ultimate stays closed |
| P3 | Years marked *to be checked* | Check against the original manuals before any of it goes into promotion |

## 7. Promotion plan for Commodore owners (steps 1078 and 1079)

Part of the Neo promotion plan of 10 December 2026: nothing is posted to any channel without the owner's go for that channel, and every claim says what is in the ISO today and what is coming.

| Phase | When | What | Where |
| --- | --- | --- | --- |
| 0. Quiet | now, until 1.1 | Only the GEOS Look (307) and the existing retro looks in screenshots; no Commodore claims before something ships | the devlog channels already in the plan (GitHub, Telegram, Odysee) |
| 1. Materials (1078) | with the 1.1 release | Page *Neo for Commodore owners* (SR and EN), 2-page PDF, a video of about one minute, built like *What NBPOS owes the classics*: each feature marked *in the ISO today* or *coming in 1.2*; real screenshots only, illustrations marked as such | repository `docs/html`, the Neo folder, project files |
| 2. Release (1079) | with the 1.2 release, once 1071 to 1073 work on a real PC | One post per community, in its language, with the video and a short *what works today* list | Commodore and GEOS forums (for example Lemon64, Forum64, the 8bitboyz GEOS board, to be checked), MEGA65 and Ultimate 64 communities, the Commodore subreddits, Serbian retro groups and *Svet kompjutera* |
| 3. Thanks | after phase 2 | Ask the owner first, then offer thanks and links to the people whose work inspired the steps (GDOS64, GeoUltra, geos65, FreeGEOS) and offer Neo's Serbian translations upstream where they want them | their own channels, only with the owner's go |

**The message.** EN: *"Neo for Commodore owners: GEOS habits on a modern PC, and a bridge to your C64 Ultimate and MEGA65."* SR: *„Neo za vlasnike Commodore-a: GEOS navike na savremenom PC-ju i most do tvog C64 Ultimate-a i MEGA65.”* With it, the three promo lines in their usual order.

**Rules for this audience.**

| Rule | Why |
| --- | --- |
| *Commodore*, *C64 Ultimate*, *MEGA65*, *Ultimate 64* and *GEOS* are names of their owners; no logos of theirs, and a short trademark note on every page and in the video | they are not ours |
| Never say Neo ships GEOS; say *bring your own GEOS disks* | the real GEOS is not free software |
| No claim about the C64 Ultimate firmware before 1072 is tested on it | its network features are still to be checked |
| Jokes only about promises versus product, never about a person (the Commodore USA tone rule) | the Neo Zen tone rule |
| Say up front that Neo's code is written with AI help | the promotion plan's honesty rule |
| Serbian angle: the C64 in 1980s Yugoslavia, Cyrillic and Latin in every screenshot set, Galaksija only as history next to the C64, never as a successor | the promotion plan's Galaksija rule |

## Sources

- [GEOS (8-bit operating system), Wikipedia](https://en.wikipedia.org/wiki/GEOS_(8-bit_operating_system))
- [GEOS (16-bit operating system), Wikipedia](https://en.wikipedia.org/wiki/GEOS_(16-bit_operating_system))
- [mist64/geos, rebuilt GEOS 2.0 source](https://github.com/mist64/geos)
- [bluewaysw/pcgeos, FreeGEOS](https://github.com/bluewaysw/pcgeos)
- [dfernande132/geos65, GEOS for the MEGA65](https://github.com/dfernande132/geos65)
- [GEOS on the MEGA65 C64 core](https://kugelblitz360.github.io/C64MEGA65DOCS/geos-on-the-mega65-c64-core.html)
- [Kanet updates GEOS MegaPatch, AtariAge](https://forums.atariage.com/topic/284853-kanet-updates-geos-megapatch-geodos-64-geoconvert/)
- [GDOS64 v.99 teaser, 8bitboyz](https://8bitboyz.com/messageboards/geos/gdos64-v-99-teaser-first-boot-on-my-ultimate-64-cmd-hdd-setup/)
- [GeoUltra 0.1 preview, The Oasis BBS](https://theoasisbbs.com/geoultra-0-1-previews-a-geos-compatible-system-for-the-ultimate-64/)
- [TeensyROM 0.9.1 adds GEOS, The Oasis BBS](https://theoasisbbs.com/teensyrom-0-9-1-adds-geos-and-expands-c128-support/)
- [Commodore 64 Ultimate review, Hackster.io](https://www.hackster.io/news/keeping-up-with-the-commodore-a-hands-on-review-of-the-commodore-64-ultimate-235da0c5e23a)
