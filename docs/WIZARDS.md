# Wizards (Guide) and shared libraries in Neo Boing Platinum OS

17 December 2026. The owner adopted everything on the card (*"Yes, all"*, 17 December 2026): steps **852 to 866** in [ROADMAP-1.0.md](ROADMAP-1.0.md). Documentation only, no code changed. Srpski: [WIZARDS.sr.md](WIZARDS.sr.md).

Read: repo `RasVoja/Neo-OS-Beta-vibecoded` (main `7c06185`), docs/INSTALLER, MORPHOS (steps 220, 776-778), ADVANCED (239-240 Lux ports and *Watch me*), ROADMAP-1.0 (367, 737, 789-794), the discussion NEO-BOOPSI (PR #210) (decision 2026-12-11: C now with 617-619, B after Genode, D for the 1.1 Application SDK), the MODULARITY rule (2026-12-16).

## 1. What wizards were, and what is still good

| System | Year | What was smart | What was bad |
|---|---|---|---|
| **Amiga Installer** (Sylvan Technical Arts / Commodore, AmigaOS 2.1) | 1991 DevCon, shipped 1992 | Three user levels (Novice, Average, Expert); **"Pretend to install"** (dry run); a log of everything done; one script language for all programs | Lisp syntax hard for authors; no "back", no undo |
| **wizard.library + StormWizard** (HAAGE & PARTNER, Thomas Mittelsdorf) | 1996-1998 | GUI from a **resource file**, not code; automatic group layout, font-sensitive; **Connection class** (links without code); **automatic Locale catalogs**; usable from any language (C, E, Pascal, Blitz BASIC); external BOOPSI classes; WYSIWYG editor | Closed source, tied to one company |
| **Wizards** (Microsoft Publisher PageWizards, then Windows 95) | 1991, 1995 | Step by step, Back / Next / Finish | Same questions for experts; you never see what really happens |
| **Assistants** (Mac OS 8 Setup Assistant; Mac OS X Setup and Migration Assistant) | 1997, 2001-2005 | Ask only what the system does not know; Migration moves a whole old computer | Closed, not scriptable |
| **Answers in advance** (Windows unattend file; Debian preseed) | 1995+, 2000s (to be checked) | The same wizard with no questions: for companies and schools | Files unreadable for normal users |
| **"Script" button** (SQL Server Management Studio) | 2005 | Every dialog shows the command it would run | Only in one program |

**Conclusion:** a wizard "for lamers" is one that **hides** what it does. A Neo Zen wizard does the opposite: **asks only what it does not know, shows its plan in sentences, can be tried without writing, and ends by showing the Neo DOS script** an expert can save, edit and run with no questions. The same tool serves a child, a grandmother and a school admin.

## 2. What Neo already has (no duplicates)

| Already there | Where | Link to wizards |
|---|---|---|
| Installer: five screens, plan in sentences, undo record, `INSTALL PLAN` (dry run) | steps 229-232, INSTALLER | This **is** a Neo wizard, locked inside one program |
| Arcade Amiga wizard, Atari box | step 220, ATARI T8 | Another hand-made wizard |
| `REQUESTSTRING`, `REQUESTCHOICE` | steps 776-777 | Building blocks for scripts |
| Lux ports, `ADDRESS`, *Watch me* recorder | steps 239-240 | Programs can already be driven by script |
| "Show me" and interactive tutorials | steps 367, 737 (1.2) | Learning, not setup |
| Prefs hubs, Task, Automator/Shortcuts idea | 789-794 | Workflows |
| Neo BOOPSI (classes, notify, layout) | decision C, with 617-619 | Base for the wizard GUI |
| `neo-ui.library`, `.neoui` window files | decision D, 1.1 Application SDK | = the "gui.library" in the question; wizard.library ideas go **here** |
| `neo-rtg`, `neo-ahi`, `crunch`, `sensors`, `neo-3dgui/25dgui/3dsound`, proposed `neo-print`, `neo-accel`, `neo-neural` | various steps and proposals | Already named libraries |

**Gap:** no shared **engine** for wizards. Each one (Installer, Arcade, Wi-Fi, printer, backup) would be hand-made, each behaving differently.

## 3. Do shared libraries really save memory and help growth?

Honest answer: **memory is the smallest gain today; maintenance and growth are the biggest.**

| Question | Amiga 1985 | Today (Neo on x86_64/ARM) |
|---|---|---|
| Saves RAM? | Hugely: 512 KB, one copy of `intuition.library` for all | **Yes, moderately.** Only code (read-only pages) is shared. If 20 programs each carry 2-4 MB of the same Neo Kit, sharing saves 40-80 MB. On 8 GB that is 1 %; on a 4 GB Raspberry Pi 5 and other NBPOS targets it still matters |
| Saves disk and ISO? | Yes | **Yes**, and a smaller `neo-update.tar` |
| A fix reaches everything? | Yes | **Yes, and this matters most** for the *update in place* rule: a fix in `neo-ui.library` reaches every program without rebuilding them |
| Easier development? | Yes (ROM Kernel Manuals) | **Yes**, if the API is stable and versioned (`OpenLibrary(name, version)`) with a C ABI layer: Rust, C, Zig and Neo BASIC call the same thing |
| Modularity, new versions? | Yes (Picasso96 replaced graphics without touching programs) | **Yes**: swap implementations (new GPU driver behind `neo-rtg`), third-party add-ons |
| Cost | One bug crashes everything (no protection) | **ABI must be kept**; Rust has no stable ABI (needs an `extern "C"` boundary); "DLL hell" without versions; on a microkernel (Fortress, Genode) a library **must not** hold shared state: state is a **service**, the library is a thin client |

**How this fits the 11 December decision** (no duplicates): until Genode we write **"library-shaped" crates**: a Rust crate whose public API is exactly the future `.library` (function names, version, C boundary) but still linked statically. After Genode (option B) the same crate becomes a real `LIBS:neo-xxx.library` without changing programs. MODULARITY applies right away, and no dynamic loader is written in vain on Fortress.

Proposed tool: `LIBSTAT` (Neo DOS) and the *Libraries* page in Prefs show each library, its version, how many programs use it and how much memory it shares. The gain is **measured**, not assumed. Inspired by: `Avail` and `Version` (AmigaDOS, 1985), Scout (Amiga, 1990s, to be checked).

## 4. Proposal: Neo Guide (wizards in Neo Zen style)

Not a new app: an **engine** (`neo-guide.library`) + a **step description** file (`.guide`, plain text) used by existing programs: Installer, Prefs, Arcade, Caretaker, Time Traveller, Letter (account), printer, Wi-Fi.

| # | Feature | What it does | GUI | Neo DOS | Inspired by (source, platform, year) | Serbian angle |
|---|---|---|---|---|---|---|
| V1 | **Wizard engine** `neo-guide.library` | One look and behaviour for all guides: steps, Back/Next, input checks, live Cyrillic/Latin (layout from Neo BOOPSI) | In every program **Tools › Guides…**; a *Guide me* button in each Prefs hub | `WIZARD <name>` (SR alias `VODIC`) | Amiga Installer (Commodore, AmigaOS 2.1, 1992); Windows wizards (Microsoft, 1995) | Dijana leads through the steps; first guides in Serbian, then English |
| V2 | **Three levels, one guide** | *Guide me* (step by step), *Ask only what matters* (skips defaults), *Expert* (everything on one page as a form) | Switch at the top; remembered in `ENVARC:` | `WIZARD wifi LEVEL=EXPERT` | Installer Novice/Average/Expert (1992) | "Like a craftsman" level: one page, no talk |
| V3 | **Dry run and plan in sentences** | Every guide shows what it will do ("I will make partition Neo, 200 GB") and can run as a trial | *Try* button beside *Finish* | `WIZARD … PRETEND` | Installer "Pretend to install" (1992); generalises our `INSTALL PLAN` (231) | |
| V4 | **Show as script + answers in advance** | At the end *Show as Neo DOS*: the commands it runs. Answers saved to an `.answers` file; the same guide runs with no questions on 30 PCs | *Show script*, *Save answers* buttons | `WIZARD … ANSWERS=WORK:school.answers` | Installer log (1992); Windows unattend (1995+); Debian preseed (to be checked); SQL Server "Script" button (2005) | A Serbian school sets up a classroom with one file; the teacher needs no commands |
| V5 | **Invisible wizard (asks only what it doesn't know)** | Before each step it asks `neo-hw` and ENV; if it knows, it skips. If it knows everything, the guide is just a confirmation | Shown greyed: "Already known: home Wi-Fi, Serbian keyboard" | automatic | Mac OS X Setup Assistant (Apple, 2001); Migration Assistant (2005, to be checked) | Detects Serbian keyboard and language from Windows on the same disk |
| V6 | **Resume + undo** | A guide survives a restart (uses state saving, 697) and has an undo record like the Installer | At start: "Continue the printer guide?" | `WIZARD RESUME`, `WIZARD UNDO` | Our Installer (232), Time Machine (Mac, 2007) | |
| V7 | **Make a guide from what I did** | *Watch me* (240) records steps; one click turns them into a `.guide` for someone else: grandma, a class | In *Watch me*: *Save as guide* | `WIZARD MAKE FROM=recording` | Installer scripts (1992); Automator (Mac, 2005) | A grandchild makes "How to send a photo" for grandma; Dijana reads it in Serbian |

For developers (from wizard.library, **add to existing option D / 1.1 Application SDK, no new step**):

| wizard.library had | Neo today | Add to D |
|---|---|---|
| GUI from a resource file | `.neoui` (D) | nothing new |
| Automatic layout, font-sensitive | layout (C, with 617-619) | nothing new |
| Connection class | notify (C) | nothing new |
| **Automatic Locale catalogs from the GUI file** | none | Yes: `.neoui` and `.guide` generate SR Latin/Cyrillic + EN catalogs for the Language SDK |
| **WYSIWYG editor** | none | Yes: a window editor inside an existing program (proposal: Neo BASIC IDE or DreamCatcher), not a new app |
| Usable from any language | C ABI (D) | Neo BASIC first, then C/Rust/Zig |
| Asynchronous dialogs | K38 background work (619) | nothing new |

## 5. Proposed libraries (your list mapped to what exists)

| Your proposal | Neo name | Exists? | What is new | Inspired by |
|---|---|---|---|---|
| gui.library | `neo-ui.library` | **Yes** (D, 1.1) | nothing, only the additions above | MUI (1993), wizard.library (1996) |
| theme.library | `neo-look.library` | Partly (looks, effects, Theme SDK 1.1) | One API: colours, theme sounds, resident (Dijana), progress bar, effects by GPU class; Theme SDK on top | MUI Prefs (1993), Kaleidoscope (Mac, 1997) |
| neodos.library | `neo-dos.library` | No | Template arguments (`ReadArgs`), assigns, paths, `#?`; every program gets the Neo DOS parser and the same errors | `dos.library` (AmigaOS 1.0, 1985; `ReadArgs` 2.0, 1990) |
| neobasic.library | `neo-basic.library` | No (Neo BASIC is a program) | Embedded interpreter: any program can have Neo BASIC macros | `rexxsyslib.library` (ARexx, 1987); VBA (Microsoft, 1993) |
| hardware.library | `neo-hw.library` | Partly: `HWCHECK` (229), `sensors.library` (778), proposal 832 *Who does what* | One live device list (USB plugged, Wi-Fi); `sensors` and 832 become parts of it, not duplicates | `expansion.library` (Amiga, 1985); IOKit (Mac OS X, 2001); udev (Linux, 2003) |
| wizards | `neo-guide.library` | No | V1-V7 | Installer (1992) |
| program functions as calls | `neo-lux.library` | Partly: Lux ports (239), Shortcuts idea (794) | A program **declares** its actions (name, parameters, SR+EN description); Neo DOS, Neo BASIC, Guide and Task call them the same way | ARexx ports (1987); App Intents (Apple, 2022) |
| language | `neo-locale.library` | Partly (372-374, Language SDK 1.1) | Catalogs, Cyrillic/Latin, grammatical cases, dates; catalogs from `.neoui`/`.guide` land here | `locale.library` (AmigaOS 2.1, 1992) |

Rules for all: name `neo-*.library`, Amiga name as alias; opened with a version; C boundary; shared state as a service; until Genode "library-shaped" (static), after it real; each library has SR+EN docs, a Neo BASIC example and an entry in Prefs › Libraries.

## 6. Rough estimate (person-months, roadmap scale)

| Item | Version (proposal) | pm |
|---|---|---|
| V1-V4 engine + three levels + dry run + script/answers, move the Installer onto the engine | 1.0 (with Installer) | ~3 |
| V5-V7 invisible, resume/undo, guide from *Watch me* | 1.1 | ~2.5 |
| `neo-dos`, `neo-hw` (library shape, merge with 229/778) | end of 1.0 | ~2.5 |
| `neo-look`, `neo-locale`, `neo-lux` (API over what exists) | 1.1 (with Theme/Language/Application SDK) | ~4 |
| `neo-basic.library` (embedded interpreter) | 1.1 | ~2 |
| Catalogs from `.neoui` + window editor (addition to option D) | 1.1 | ~2 |
| `LIBSTAT` + Prefs › Libraries measuring | 1.0 | ~0.5 |
| **Total** | | **~16.5** |

Code: 852 to 866 done 17 December 2026 (WIZARD, HW, LOOK, LOCALE, LUX, BASIC, WIZARD CATALOG; `user/neo-look/`, `user/neo-locale/`, `user/neo-lux/`, `user/neo-basic/`, `user/neo-guide/`, `user/neo-dos/`, `user/neo-hw/`); the window editor of 866 waits for the Neo BASIC IDE.

Steps: V1 = 852, V2 = 853, V3 = 854, V4 = 855, V5 = 856, V6 = 857, V7 = 858, `neo-dos` = 859, `neo-hw` = 860, `LIBSTAT` = 861, `neo-look` = 862, `neo-locale` = 863, `neo-lux` = 864, `neo-basic` = 865, catalogs and window editor = 866. The size table in ROADMAP-1.0 is updated. Since 18 December 2026, 865 and 866 are in 1.0 with all of Neo BASIC (1.0 = 10 pm, 1.1 = 6.5 pm).
