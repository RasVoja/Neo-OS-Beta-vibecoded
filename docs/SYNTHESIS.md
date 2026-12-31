# Features, UX and synergy: one picture of 1.0, 1.1 and 1.2, and what to do next (draft)

**English** · [Srpski](SYNTHESIS.sr.md) · 31 December 2026

**Status: draft for the owner.** Nothing here is in [ROADMAP-1.0.md](ROADMAP-1.0.md) yet. The step numbers 1726 to 1738 are reserved for this proposal only and are written into the roadmap if the owner adopts them (decisions in section 9). Every number of person-months (pm, 1 pm = 160 hours) and every comparison with other systems is an **estimate**, not a measurement.

The owner asked (31 December 2026): *"Do a synthetic analysis of features, UX and the synergy of programs, now and later (full 1.0, 1.1, 1.2 …), and work out further improvements and the competitiveness of the OS in responsiveness, ease of use, the GUI for beginners and professionals, capabilities and ease of learning programs."*

Sources read for this page: [FEATURES.md](FEATURES.md), [ROADMAP-1.0.md](ROADMAP-1.0.md), [ROADMAP-1.3.md](ROADMAP-1.3.md), [COMPARISON.md](COMPARISON.md), [EASY-EVERY-DAY.md](EASY-EVERY-DAY.md), [HELP.md](HELP.md), [LEARNING.md](LEARNING.md), [BRAIN.md](BRAIN.md), and the two open drafts of the same day: the UX review (PR #415, steps 1700 to 1713) and *Neo in the background* (PR #417, steps 1714 to 1725).

## 1. The short answer

| # | Finding | What it means for the person | Proposal |
| --- | --- | --- | --- |
| 1 | **The plan is rich, the entrances are many.** One job can start from the Neo menu, the Win+Space search (921), the *What do you want to do?* bar (792), *What are you doing today?* (1582), *Ready jobs* (1717), menu search (1720) and Prefs search (1709) | A beginner does not know which door to use; a pro learns seven places | **One box behind the Win key** (1731): type to find, a verb to do, empty shows today's jobs and recent work |
| 2 | **"How much do I see" has six switches**: Simple look (1118), *Show expert options* (1217), *Stručno* in every program (1223), the three guide levels (853), Apprentice/Journeyman/Master (897), *Who is this computer for?* (1488) | The same idea under six names; settings can contradict each other | **One Level ladder** (1730): *Simple, Normal, Expert*, per profile, with an override per program |
| 3 | **Learning is spread over three versions**: help and tour in 1.0 (366 to 369, 733, 734), *Show me*, the help ladder and the skill map in 1.1 with the Brain (818, 820, 903), tutorials in programs in 1.2 (737) | At the 1.0 launch, the strongest promise (*easy to learn*) has only half its tools | **Move the core of *Show me* and a light skill map into 1.0** (1734), plus *The first 10 minutes* in every core program (1735) |
| 4 | **Speed is a goal, not yet a contract.** The 100 ms rule (1415) measures clicks; FEATURES section 4 has targets; nothing guards menus, program starts, file opening or waking up, and nothing gives the front window priority | "Fast" can slowly be lost one PR at a time | **A latency budget with a CI gate** (1726), **input and the front window first** (1727), **answer first, work after** (1728), **Why is it slow?** (1729) |
| 5 | **Competitiveness hangs on two questions people ask first:** *will my files work?* and *is it really faster?* | Without proof, Neo looks like a hobby system next to Windows, macOS and Linux | **File confidence badge** (1738) and **Neo's promises**, six numbers per ISO measured beside Windows and Linux on the same PC (1737) |

Already merged earlier and kept as examples of the way: the **Quiet ladder** (1484) joined five quiet switches into one, and **Go back** (1485) joined the undo mechanisms into one timeline. This page does the same for entrances, levels and learning.

## 2. What each version gives the person (summary of the plan)

| Version | Size (estimate) | Beginner gets | Professional gets | Learning | Speed and feel |
| --- | --- | --- | --- | --- | --- |
| **1.0** | about 5 560 pm, 92 to 95 % of all work | calm desk with Dijana, Simple look, Puma-style Quick panel and Favourites (991 to 1000), *Who is this computer for?*, Quill, Sheet, Calendar, Gramophone, NeoFilm Simple, Voyager, Cabinet, Suitcase from Windows/Mac (1560 to 1578), Go back, Quiet ladder | Neo DOS (~370 commands) and Neo BASIC whole, *Show expert options*, `ENVARC:` as text, three ways for everything, Linux box (GIMP, Inkscape, Kdenlive in the Neo look), Tuned for this PC (1477), multi-monitor | F1/F2 help, first-start tour with *Show me* (367), *If you are coming from…* (368), printed manual (734), monthly *Learning with Neo* | 100 ms rule (1415), Back where you were (1418), eye candy by GPU class, freeze finder |
| **1.1** | about 190 to 320 pm (3.5 to 6 % of 1.0) | profiles (kid, normal, pro), the Brain as a personal helper, Task in DreamCatcher, school use, Today board (1247) | native pro looks (728), Pro editions on ArtCraft, SDKs (language, app, theme), office with DOCX/ODT in full, more hardware 2000 to 2027 | *Show me how* (818), *You first* help ladder (820), skill map (903), full manuals per program (735, 736) | high-end tuning (658 to 662), preload and idle chores grow with the Brain |
| **1.2** | about 150 to 250 pm (2.5 to 4 % of 1.0) | live language switch, Ask Neo (offline), Neo Revive for old PCs, handwriting and touch | VR/MR (663 to 667), Neo Studio, Cut and Broadcast, every Linux program in the full Neo look (750), WebKit/Gecko/Chromium | interactive tutorials in the real window (737) | 3D desk, spatial sound |
| **1.3** | about 115 to 180 pm | Neo's own games | game tools, engine demos | games that teach the system (GAMES-OS) | |

**Reading of the table:** 1.0 carries almost everything a beginner and a pro need, except the learning tools that make Neo *easy to learn*, which arrive mostly in 1.1 with the Brain. Section 5.3 proposes to bring their core forward.

## 3. Synergy map

### 3.1 Shared layers that already join programs (keep and widen)

| Layer | What it gives every program | Programs that use it (planned) | Note |
| --- | --- | --- | --- |
| `neo-ui.library` (Neo Kit) | windows, menus in groups, Simple look, balloons, *Why is this unavailable?* (1452), right-click menu (1412) | all native programs, games | the natural home for the action registry (1732) and the Level ladder (1730) |
| Datatypes and Smart Drop | open, preview and convert any file by drag | Cabinet, Quill, NeoPhoto, NeoFilm, Gramophone, Album, mail | the base of the file confidence badge (1738) |
| `ENV:`/`ENVARC:` with versions | every setting as a text file, ten versions back | all programs, Prefs, Neo DOS, Neo BASIC | the power layer of *easy on top, power underneath* |
| Three ways (desk, Neo DOS, Neo BASIC) | every action reachable three ways | all | needs one list of actions so the three never drift apart (1732) |
| The Brain and `neo-hint.library` | local memory, at most 3 suggestions a day (1715) | DreamCatcher, Quill, Voyager, Help | one budget for every voice that speaks to the user (section 3.2) |
| `neo-guide.library` (Neo Guide) | wizards with three levels | Wi-Fi, Installer, Prefs, Suitcase | carries *The first 10 minutes* (1735) |
| Send to…, Do with this (1234, 1716) | a file or a piece of text goes to the right program | all | |
| Task (791, 1.1) and Back where you were (1418) | open work comes back together | all | |

### 3.2 Concepts that exist in several places (merge them)

| Concept | Where it lives today (steps) | Risk | Proposal |
| --- | --- | --- | --- |
| **How much of the interface I see** | 1118 Simple look, 1217 expert options, 1223 *Stručno*, 853 guide levels, 897 Apprentice/Journeyman/Master, 1488 who the PC is for, 991 to 1000 Puma | contradicting switches; help must explain six names | **1730 One Level ladder**: *Simple, Normal, Expert*; the six become views of one value; Child locks it |
| **Where I start a job** | Neo menu, 921, 792, 1582, 1586, 1702, 1717, 1720, 1709 | a beginner gets lost, a pro learns many keys | **1731 One box behind the Win key** |
| **Who speaks to me** | Dijana tips (1712), `neo-hint` (1715), *Faster way* key tips (1719), the Brain (816 on), DreamCatcher helper, Ask Neo (1.2), notifications (1581) | too many voices; the 3-a-day rule could be bypassed | **One voice, one budget**: Dijana is the face, the Brain the memory, `neo-hint` the rules; everything that suggests goes through 1715 and counts against one daily budget (written into 1730, no own step) |
| **How I learn a program** | 366 to 369, 733 to 737, 818, 820, 903, 1587, 1719, LEARNING, achievements (Odličja) | parts in three versions, no single *Help › This program* page | **1734 + 1735**: one learning page per program, *Show me* and the skill map in 1.0 |
| **Which keys** | 1713 keyboard everywhere, 368 `KEYS FROM`, 1719, 1413 gestures, own shortcuts | keys defined in several tables | **1732 action registry**: one list of named actions; menus, keys, gestures, Neo DOS and Neo BASIC read from it |

## 4. Competitiveness (honest, estimate)

Scores: ●●●●● best of the group. *Neo 1.0* is a target, in italics. Rivals are judged as an ordinary user meets them at the end of 2026, without a measurement of our own (to be checked against current vendor pages).

| Area | Windows 11 | macOS | ChromeOS | Linux (GNOME/KDE) | Haiku | *Neo 1.0 target* | How Neo wins, or what holds it back |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Responsiveness (feel) | ●●●○○ | ●●●●○ | ●●●●○ | ●●●●○ | ●●●●● | *●●●●●* | small native programs, front window first (1727), budget in CI (1726) |
| Ease for a beginner | ●●●○○ | ●●●●○ | ●●●●● | ●●●○○ | ●●●○○ | *●●●●●* | Simple look, one box (1731), plain words, no ads or bait (rule 12) |
| GUI for a pro | ●●●●○ | ●●●●○ | ●●○○○ | ●●●●● | ●●●○○ | *●●●●○* | three ways, `ENVARC:` as text, action registry (1732); the pro programs come from the Linux box |
| Ease of learning programs | ●●○○○ | ●●●○○ | ●●●●○ | ●●○○○ | ●●○○○ | *●●●●●* | *Show me* in the real window, first 10 minutes, Serbian help written, not translated |
| Programs and files | ●●●●● | ●●●●○ | ●●●○○ | ●●●●○ | ●●○○○ | *●●●○○* | weakest point: honest badge (1738), Linux box, Quill with DOCX/ODT |
| Privacy and offline | ●●○○○ | ●●●○○ | ●○○○○ | ●●●●● | ●●●●● | *●●●●●* | no cloud AI, local Brain, nothing in the background without a yes |
| Serbian (both scripts) | ●●●○○ | ●●●○○ | ●●●○○ | ●●●○○ | ●●○○○ | *●●●●●* | Cyrillic and Latin as equals, Serbian formats everywhere (IPS QR, 3-13-2, dates) |

**Where Neo cannot win in 1.0:** the number of programs, games with anti-cheat, the newest hardware on day one, a browser equal to Chrome. The plan answers with the Linux box, Flatpak and honest labels, not with promises.

**Where Neo can win clearly:** feel (speed you notice), calm (no ads, no nagging), learning in the real window, three ways to every job, Serbian that is not an afterthought. These five go into promotion together with numbers (1737).

## 5. Proposed steps 1726 to 1738

Each step has a Neo DOS / GUI / Neo BASIC way (the rule of three ways) and follows the general GUI principle and *easy on top, power underneath*.

### 5.1 Responsiveness

| Step | What | Neo DOS / GUI / Neo BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1726 | **Latency budget with a CI gate** (widens 1415): pointer and typing on screen within one frame; any click answers in 100 ms; a menu opens in 50 ms; a native program in 0.3 s warm and 1 s cold on the reference PC (Pi 5: 1 s and 2 s); the first page of a document in 0.5 s; wake from sleep in 2 s. Measured in QEMU on every PR (relative, a slowdown over 10 % fails) and on the WRX80 for every ISO (absolute, a table in the test list) | `SPEED REPORT`, `SPEED BUDGET` / Meter › Speed / `SPEED` | RAIL model (Google Chrome team, 2015); Jakob Nielsen's response limits (1993); BeOS feel (Be Inc., 1995) | 1.0 | 1 pm |
| 1727 | **Input and the front window first**: four priority classes in the Fortress scheduler and the compositor: input and pointer, the front window, sound in Studio mode, everything else; background helpers (1721, 1722), indexing and updates step aside within 5 ms of any key or click | `PRIORITY SHOW`, `PRIORITY FRONT ON\|OFF` / Prefs › Speed (Expert) / `PRIORITY` | BeOS window threads (Be Inc., 1995); Windows foreground boost (Microsoft, NT 3.1, 1993); AmigaOS input.device priority 20 (Commodore, 1985) | 1.0 | 1.5 pm |
| 1728 | **Answer first, work after**: a window appears at once with its frame and the last picture of its content, then fills in; big documents load the visible page first (with 1660); every job longer than 2 s shows the one progress (1226) with *Cancel*; nothing ever waits behind a modal box that could be a bar in the window | — / every window / `PROGRESS` | Mac OS X launch snapshots (Apple, 2001); progressive JPEG (JPEG group, 1992) | 1.0 | 1 pm |
| 1729 | **Why is it slow?**: a button in Meter and in the freeze finder (HANGS) that says in one sentence what is holding the PC (*Voyager has 34 tabs*, *the disk is 97 % full*, *the Linux box is updating*) and offers one fix with Go back | `WHYSLOW` (SR `ZAŠTOSPORO`) / Meter, Caretaker / `WHYSLOW$` | Activity Monitor energy tab (Apple, 2013); Windows Reliability Monitor (Microsoft, 2008) | 1.0 | 0.75 pm |

### 5.2 Ease of use and the GUI for beginners and professionals

| Step | What | Neo DOS / GUI / Neo BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1730 | **One Level ladder: Simple, Normal, Expert**: one value per profile, chosen at first start (*Who is this computer for?*), changed in the Quick panel and in every program's View menu; Simple look (1118), expert options (1217), *Stručno* (1223), guide levels (853) and the Brain's levels (897) read this value instead of their own; a program may be one level higher or lower than the system; Child locks the level; one suggestion budget for every voice (section 3.2) | `LEVEL SIMPLE\|NORMAL\|EXPERT [program]` (SR `NIVO`) / Quick panel, View › Level / `LEVEL` | Microsoft Office *Personalized menus* (Office 2000, as a lesson: one switch, not hidden rows); Nautilus user levels (Eazel, 2001); MUI levels per program (Stefan Stuntz, Amiga, 1993) | 1.0 | 1 pm |
| 1731 | **One box behind the Win key**: the Win key opens one field; typing finds programs, files, Settings, help and menu rows (921, 1709, 1720); a verb with an object runs the job with a plan (792, *write a letter to the bank*); an empty box shows *What are you doing today?* (1582) with recent work (1233) and ready jobs (1717); the Neo menu (1702) is the same box with its rows below | `FIND`, `DO` / Win key, Neo menu / `FIND$`, `DO` | Spotlight (Apple, 2005); Quicksilver (Blacktree, Mac, 2003); KRunner (KDE, 2008) | 1.0 | 1 pm |
| 1732 | **Every action has a name**: one action registry in `neo-ui.library` (on the input layer of 1413): each menu row, button and gesture is a named action with its key, Neo DOS command and Neo BASIC word; menus, toolbars, shortcuts, *Show me*, key tips (1719), the command search (1720), macros (865) and the printed key card (1736) all read from it; a CI check fails an action that has no key, no help line or no translation | `ACTIONS [program]`, `ACTION RUN <name>` / Prefs › Keys / `ACTION` | ARexx ports (William Hawes, Amiga, 1987); Emacs named commands (Richard Stallman, 1976); macOS Services (Apple, NeXTSTEP, 1989) | 1.0 | 1.5 pm |
| 1733 | **Layouts you can take with you**: toolbars and keys of every program editable by drag (from the registry), saved as `ENVARC:` text, exported and imported as a pack; ready packs *Like Word*, *Like Photoshop*, *Like Premiere*, *Like the Amiga*, *Like the Mac* for people coming from other systems (with `KEYS FROM`, 368) | `KEYS PACK LOAD\|SAVE <name>` / Prefs › Keys, right-click on a toolbar / `KEYS PACK` | Blender keymap presets (Blender Foundation, 2.80, 2019); Photoshop workspaces (Adobe, CS3, 2007) | 1.0 | 1 pm |

### 5.3 Learning programs

| Step | What | Neo DOS / GUI / Neo BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1734 | **The core of *Show me* and a light skill map in 1.0** (moves the non-Brain part of 818 and 903 forward): Help › This program shows the five most used jobs with *Show me* (a frame pulses around the real control, the user clicks) and a short list *you already use / try next*, counted locally from the action registry, no Brain needed; 1.1 adds the Brain's personal path (818 *Do it with me*, 820, 903 full) | `SHOWME <action>`, `SKILLS [program]` / Help › This program / `SHOWME` | Help menu search that points at the menu (Apple, Mac OS X 10.5, 2007); Khan Academy mastery (2014) | 1.0 (moved from 1.1) | 2 pm moved, 0 new |
| 1735 | **The first 10 minutes in every core program**: the first open of Quill, Sheet, Calendar, Gramophone, NeoFilm, NeoPhoto, Voyager and Cabinet shows one card with three real jobs (*write and send a letter*, *sum a column*, *cut a clip*), each on a practice copy that Go back removes; the card ends with *Under the hood* (the power layer); one format in `neo-guide.library`; CI fails a core program without it | `LEARN <program> FIRST` / first open, Help › This program / `LEARN` | Duolingo first lesson before sign-up (2012); Amiga *Insight* tutorials (Commodore, 1985); GEOS on-disk tutorial (Berkeley Softworks, 1986) | 1.0 | 1.5 pm |
| 1736 | **A printable key card per program**: one page from the action registry, in SR Latin, SR Cyrillic and English, for the US and Serbian keyboard layouts, with the Neo DOS and Neo BASIC word beside each key; PDF from Help, also in the printed manual (734) | `KEYS CARD <program>` / Help › Key card / — | WordPerfect function key template (WordPerfect Corp., 1980s); Amiga keyboard overlays for DPaint (Electronic Arts, 1985) | 1.0 | 0.5 pm |

### 5.4 Competitiveness and capabilities

| Step | What | Neo DOS / GUI / Neo BASIC | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1737 | **Neo's promises, measured every ISO**: six numbers on one page: start to desk, menu opening, program start, memory at rest, bytes sent in the background without a yes (target 0), clicks for ten everyday jobs (with 1493); measured on the WRX80 beside Windows 11 and a Linux desktop on the same PC; [COMPARISON.md](COMPARISON.md) updated at every milestone; a number that gets worse is written, not hidden | `PROMISES` (SR `OBEĆANJA`) / About Neo › Promises / — | Phoronix test suite (Michael Larabel, 2008); Haiku boot time pages (Haiku project) | 1.0 | 0.75 pm |
| 1738 | **File confidence badge**: when a DOCX, XLSX, PPTX, ODT, PSD, KRA, PDF form or video project opens, a small badge says *Opens fully*, *Opens, with changes* (what: fonts, macros, layers) or *View only*, and offers the best program (native or the Linux box) and a font check for Serbian Cyrillic; the same badge in Smart Drop and Suitcase | `FILECHECK <file>` / badge in the title bar, right-click › *How well does this open?* / `FILECHECK$` | LibreOffice compatibility warning on save (The Document Foundation, 2011); Apple Pages import report (Apple, 2005) | 1.0 | 1 pm |

**Sums (estimate):** new work **12.75 pm**, all in 1.0 (1726 1, 1727 1.5, 1728 1, 1729 0.75, 1730 1, 1731 1, 1732 1.5, 1733 1, 1735 1.5, 1736 0.5, 1737 0.75, 1738 1); step 1734 **moves 2 pm** from 1.1 into 1.0. 1.0 grows by about 14.75 pm (about 0.27 %), 1.1 shrinks by 2 pm, 1.2 does not change. 1730 and 1731 mostly join steps that exist, so part of their cost is already counted in 1118, 1217, 1223, 921 and 1702; the numbers above are the joining work only.

## 6. End user and customisation

| Step | End user | Customisation |
| --- | --- | --- |
| 1726 | the system stays as quick as on the first day | own budget per program (Expert), report on or off |
| 1727 | typing and the pointer never stutter, even during updates | front-window boost on or off, per program |
| 1728 | a click always shows something at once | snapshots on or off (privacy), progress style from the theme |
| 1729 | knows why the PC is slow, in one sentence | which causes are checked, auto-fix off |
| 1730 | one switch for "more or less on screen" | level per program, child lock, suggestion budget |
| 1731 | one key for everything | what the empty box shows, which sources are searched, own verbs |
| 1732 | every button explains itself and has a key | own names and keys for any action, macros from actions |
| 1733 | the keys of the old system work from day one | own packs, share a pack on a stick |
| 1734 | learns a program by doing, in the real window | *Show me* speed, skill list on or off |
| 1735 | three real results in the first ten minutes | card off, own jobs on the card (teacher, parent) |
| 1736 | a key card on paper beside the keyboard | which actions go on the card, size A4 or A5 |
| 1737 | sees proof, not slogans | which numbers are shown, own comparison runs |
| 1738 | knows before working whether a file will survive | badge off, preferred program per type |

## 7. Serbian angle

| Step | Serbian angle |
| --- | --- |
| 1726 | budgets also for the Pi 5 and older PCs common in Serbian schools and offices (Intel 6th to 10th generation with 8 GB) |
| 1729 | answers in plain Serbian (*Putnik ima 34 kartice otvorene*), never translated jargon |
| 1730 | level names *Jednostavno, Obično, Stručno*; Child profile for schools that share one PC |
| 1731 | the box understands Serbian cases and both scripts (*pismo banci*, *писмо банци*), and verbs like *napiši, izračunaj, pošalji* |
| 1733 | a pack *Kao u školi* with the keys taught in Serbian informatics classes (Windows and Word habits) |
| 1735 | first jobs from Serbian life: a request to the municipality (zahtev opštini), a household budget in dinars, a school timetable, the slava invitation |
| 1736 | the key card for the Serbian Latin and Cyrillic layouts, where Z and Y swap places, so every key is drawn where it really is |
| 1737 | promises also measured on a typical Serbian school PC, published in Serbian first |
| 1738 | a check that a DOCX from a Serbian state office keeps its Cyrillic fonts and form fields; eUprava PDFs |

## 8. Suggested order

| Order | Steps | Why |
| --- | --- | --- |
| 1 | 1726, 1727 | the budget and the priorities protect every later round |
| 2 | 1732 | the action registry is the base of 1731, 1733, 1734, 1736 and the key tips of 1719 |
| 3 | 1730, 1731 | the two merges, before more switches and entrances are added |
| 4 | 1728, 1729 | feel and trust |
| 5 | 1734, 1735, 1736 | learning, with the first core programs that are finished (Quill first) |
| 6 | 1738, 1733, 1737 | competitiveness, ready before promotion (first video January 2027) |

This order fits after the Quill priority (1660 to 1668) and the current coding table, and does not push anything already agreed.

## 9. Decisions for the owner

| # | Question | Options | Recommendation |
| --- | --- | --- | --- |
| D1 | Adopt the two merges (one Level ladder 1730, one box 1731)? | yes / only the Level ladder / no | **yes**: fewer switches before more programs arrive |
| D2 | Move the core of *Show me* and a light skill map from 1.1 into 1.0 (1734)? | yes / leave in 1.1 | **yes**: *easy to learn* is the strongest promise at launch |
| D3 | The latency budget (1726): does a slower PR fail CI, or only warn? | fail over 10 % / warn only | **fail**, with an Expert override for a PR that says why |
| D4 | Publish Neo's promises next to Windows 11 and Linux (1737)? | yes, also negative numbers / only Neo's numbers | **yes, honestly**: one worse number published builds more trust than ten hidden |
