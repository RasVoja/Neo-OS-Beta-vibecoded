# Neo in the background: easier for beginners, faster for professionals

**ADOPTED, 31 December 2026** (the owner: *"Usvoji sve, kako je predloženo"*, adopt all as proposed; D1 to D4 as recommended). Steps 1714 to 1725 are in ROADMAP-1.0, FEATURES and EASY-EVERY-DAY (point 13). Serbian: [BACKGROUND-ASSIST.sr.md](BACKGROUND-ASSIST.sr.md).

The owner's question: *how do we make tasks easier, make the OS more intuitive and easier for both beginners and professionals, faster and more efficient, working more "in the background" to follow what the user wants?*

Short answer: Neo already has nearly all the parts (the Brain, the Task in DreamCatcher, the *Do…* bar, Focus, Easy every day, Prefs). What is missing is not another helper but **one background layer** that: (1) shows everything it does without being asked, (2) makes suggestions under one set of rules, (3) works on whatever is selected on screen, (4) gets programs and chores ready while the user is idle. All local, no cloud and no cloud AI.

Proposed motto: **"Works quietly, asks first, says why."** / *"Radi tiho, pita pre, kaže zašto."*

## 1. What Neo already has (so we do not build it twice)

| Area | Steps | What it does | State |
|---|---|---|---|
| The Brain | 816-831, 895-897, 901-918, 1215 | local memory of habits, rules the user reads and changes, Apprentice › Journeyman › Master | planned 1.1 (821 Notes in 1.0) |
| DreamCatcher and the Task | 791, 1248 | a Task reopens its windows, files and tabs; Park, Finish | planned 1.0 |
| The *Do…* bar | 792, 817, 1416 | verb + object in SR and EN, plan before running, Undo | first parts coded (DO, 22 verbs) |
| Automations | 795, 858, 864, 865, 983, 984, 1141 | *When … do …*, *Watch me*, neo-lux (ARexx model), blocks | first parts of 858, 864, 865 coded |
| Focus and quiet | 1185-1187, 1484, 1486 | ladder Normal, Quiet, Focus, Game; notification history | planned 1.0/1.1 |
| Easy every day | 1222-1247, 1484-1493, 1580-1593 | smart defaults, Expert, Continue, *What are you doing today?* | planned 1.0 |
| Neo Zen | NEO-ZEN | small tools that switch on and off, nothing extra | principle |
| Prefs | 699, 789, 1709, 1710 | Settings with tiles, search, ↺ Default | 699 coded |
| Sculpt principles | 779-785 | System map, *Give only this*, budget per program | planned 1.0 |

Conclusion: the parts exist but are **scattered**. Today the user cannot see in one place what Neo does by itself, suggestions come from five sources with five sets of rules, and the "background" speeds nothing up (no program preloading and no idle-time chores).

## 2. What other systems do (and what we take without the cloud)

| System | What is good | What is bad or we leave out | What Neo takes |
|---|---|---|---|
| **macOS Shortcuts** (Apple, iOS 2018, Mac 2021; in macOS 26 time and file automations, actions with Apple Intelligence) | a gallery of ready shortcuts, automation by time, folder, device | some actions need Private Cloud Compute or ChatGPT | a gallery of **ready jobs** in Serbian (1717), local only |
| **macOS Focus** and Focus filters (iOS 15, 2021; filters iOS 16, 2022) | Focus also changes what programs show (work mail only) | many hidden settings | **Focus filters per program** (1724) |
| **Windows Copilot, Recall, Click to Do** (Copilot+ PCs, 2024-2025) | *Click to Do*: an action on whatever is on screen; on-device processing (NPU) | Recall takes screenshots every few seconds; privacy; tied to an account and the cloud | **Do with this** on the selection (1716), no screenshots; we do not take Recall (912 already finds things by memory from the graph, not from pictures) |
| **Windows SuperFetch / SysMain** (Vista, 2007) and idle maintenance | programs open faster; chores when the PC is free | can hit the disk at the wrong moment | **Ready before you click** (1721) and **Chores while idle** (1722) with a budget and an instant pause |
| **ChromeOS** (Welcome Recap, 2024; quiet A/B updates) | after sign-in "continue where you left off"; updates with no waiting | Gemini and the account | Neo already has it: 697, 1233, 1194, 1485; nothing new |
| **Haiku / BeOS** (queries as live folders, 1996) and **AmigaOS Commodities / Exchange** (2.0, 1990) | one window with all the small background helpers, each with *On/Off* | Exchange was technical and explained nothing | **Background helpers** (1714): Exchange in the Neo look, with *What it did today* |
| **Sculpt OS** (Genode, 2018) | nothing runs unless it is on the list | expert-level for a beginner | every helper registered + a CI check (1725) |
| **KDE Activities** (Plasma 4.3, 2009; simplified in Plasma 6.5, 2025) | a work context with its own files and recent items | few people used them: separate desktops were heavy; KDE simplified them in 6.5 | **The Task carries its own** (1723): recent items, clips and tabs per Task, **without** separate desktops |
| **VS Code command palette** (2015), **macOS menu search** (10.5, 2007) | a professional does not hunt through menus, they type | none | **Commands of this program** (1720) |
| **Power Automate** (Microsoft, 2016) and Shortcuts suggestions | "you do this often, shall I make an automation?" | suggestions in the cloud | **You do this often** (1718), counting on the PC only |

Sources (read 31 December 2026): [Apple, what's new in Shortcuts 26](https://support.apple.com/en-gb/125148), [MacStories on macOS 26](https://www.macstories.net/stories/macos-26-tahoe-the-macstories-review/4), [Microsoft, Click to Do](https://support.microsoft.com/en-us/windows/click-to-do-in-recall-do-more-with-what-s-on-your-screen-967304a8-32d1-4812-a904-fad59b5e6abf), [Tom's Hardware on Recall](https://www.tomshardware.com/software/windows/microsoft-launches-recall-to-windows-11-general-availability-click-to-do-and-improved-search-also-coming), [KDE, changes to Activities in Plasma 6.5](https://planet.kde.org/david-edmundson-2025-09-19-upcoming-changes-to-activities-in-plasma-6-5/), [Chrome Unboxed on Welcome Recap](https://chromeunboxed.com/welcome-recap-in-chromeos-129-is-a-productivity-game-changer/).

## 3. Rules of the background layer (they apply to every step below)

1. **Local only.** No helper sends data off the computer; no cloud AI. The network only for what the user asks for explicitly (exchange rates, weather).
2. **Everything is on the list.** Every background helper registers in *Background helpers* (1714) with a name, a purpose and a cost (RAM, CPU, disk). If it is not on the list, it does not run.
3. **Every suggestion says why.** With every suggestion: *Why?*, *Not this again*, *Adjust*.
4. **Asks first, undoes after.** Nothing that changes files runs without confirmation the first time; after that everything goes into *Go back* (1485).
5. **Quiet wins.** In Focus and Game (1484) there are no suggestions, and preloading and idle chores pause.
6. **Easy on top, power underneath.** A beginner sees one switch; a professional opens *Expert* with all the rules, the same as in Neo DOS and Neo BASIC.
7. **Never marketing.** No suggestion to buy, to make an account, or to get a program the user did not ask for (rule 12 "No bait").

## 4. Proposed steps 1714 to 1725

Numbers: 1692-1699 are left free, 1700-1713 are held by the UX review draft (PR #415). The first free number is 1714.

| Step | What | Where (GUI / Neo DOS / Neo BASIC) | Inspired by | Version | Estimate |
|---|---|---|---|---|---|
| **1714** | **Background helpers**: one window with everything Neo does by itself (search and index, Brain, backup, automations, automatic Focus, program preloading, updates); for each: a switch, when it last ran, what it costs, and a row *What it did today* | Prefs › *In the background* tile; Neo menu › *In the background*; the Bar: a dot while something runs; `HELPERS` / `POMOĆNICI`; BASIC `HELPERS()` | Commodities Exchange (AmigaOS 2.0, 1990); Sculpt OS (Genode, 2018); Activity Monitor (macOS, 2001) | 1.0 | 1.5 pm |
| **1715** | **One set of rules for suggestions**: all suggestions (Brain 1215, automatic Focus 1186, automations 795, Dijana's tips, 1582) go through `neo-hint.library`: at most 3 a day (default), *Why?*, *Not this again*, *Adjust*, a suggestion log | one balloon in the corner or Dijana's bubble; Prefs › In the background › Suggestions; `HINTS LOG`, `HINTS OFF`; BASIC `HINT` | on-device Siri Suggestions (iOS 9, 2015); Clippy as an example of what not to do (Office 97) | 1.0 | 1 pm |
| **1716** | **Do with this**: select text or right-click (or Win+.) and Neo recognises the kind: date › Calendar, phone › Talk/People, address › Map (already exists), amount › conversion in the Calculator, bank account and reference number › payment slip with the **IPS QR** code, e-mail › Letter, link › Voyager, path › Cabinet; plus *Translate* (local LibreTranslate), *Read aloud*, *Cyrillic ⇄ Latin* | context menu in every program (Neo Kit), Win+.; `DO WITH "<text>"`; BASIC `DETECT$()` | Apple Data Detectors (Mac OS 8, 1997); Click to Do (Windows 11, 2025); Plan 9 plumber (1992) | 1.0 basic (1.25), 1.1 more kinds (0.75) | 2 pm |
| **1717** | **Ready jobs**: a gallery of 20 automations in Serbian and English, one click *Add*, first a plan in sentences and *Try*; examples: *When I plug in a stick, copy new photos to the Album*, *Fridays at 18:00 a backup*, *Every morning: weather, Calendar, news*, *Remind me about EPS and Infostan* (with 906), *Make a PDF and send it to the accountant* | Prefs › Automations › Ready jobs; Treasury shelf *Jobs*; `AUTOMATE GALLERY`; recipes are Neo BASIC files | Shortcuts Gallery (Apple, 2018); IFTTT (2010); ARexx scripts (Amiga, 1987) | 1.0 | 1.5 pm |
| **1718** | **You do this often**: when the Brain counts the same chain of actions 3 times in a week (for example export a PDF, then send it to the same person), it offers a ready job or a shortcut, under the rules of 1715 | one suggestion; Brain › Habits; `BRAIN HABITS` | Power Automate suggestions (Microsoft, 2016); Shortcuts suggestions (iOS 12, 2018) | 1.1 (needs the Brain, 816) | 1 pm |
| **1719** | **The faster way**: after picking the same menu row with the mouse three times, a quiet tip with its key once a week; a weekly total *140 fewer clicks this week*; tied to Apprentice › Journeyman › Master | a balloon by the menu; Prefs › In the background › Tips; `TIPS`, `KEYS` | KeyCue (Mac, 2000s); Key Promoter (JetBrains IntelliJ IDEA, 2000s) | 1.0 | 0.75 pm |
| **1720** | **Commands of this program**: in an open program Win+Space first shows its menu rows (with the path *File › Export › PDF* and the key), then everything else; also for Linux programs through the global menu (725). Merges with 921 and 1702 | Win+Space, Help › Search menus; `MENU FIND <word>` | menu search (Mac OS X 10.5, 2007); command palette (VS Code, 2015) | 1.0 | 1 pm |
| **1721** | **Ready before you click**: Neo preloads (at low priority) the programs the user usually opens first after sign-in or at that time of day; budget 10 % of RAM, never in Game, off on computers with less than 8 GB | Prefs › In the background › Ready before you click; `PRELOAD LIST`, `PRELOAD OFF` | SuperFetch (Windows Vista, 2007); preload (Linux, 2005) | 1.0 from last week's list (0.5), 1.1 learned by the Brain (0.5) | 1 pm |
| **1722** | **Chores while idle**: index, thumbnails, Crunch, backup check, Brain jobs and TRIM run only when the PC has been idle for 3 minutes, on mains power and not in Focus/Game; the first key press pauses them at once | Prefs › In the background › While idle; `IDLEJOBS`; with 835 and 698 | Power Nap (OS X 10.8, 2012); idle maintenance (Windows Vista, 2007) | 1.0 | 1 pm |
| **1723** | **The Task carries its own**: a Task (791) remembers its own recent files, clips, Voyager tabs, Focus level and *Do…* ranking; switching the Task switches those too; **no** separate desktops | the Bar and Win+Tab show the Task; `TASK SWITCH <name>` | KDE Activities (Plasma 4.3, 2009; the lesson of Plasma 6.5, 2025) | 1.1 | 1.5 pm |
| **1724** | **Focus filters per program**: in the *Work* Focus, Letter shows only the work account, Calendar only the work calendar, Voyager the *Work* tab group; a program declares its filter over neo-lux | Prefs › Focus › What I see in Focus; `FOCUS FILTER` | Focus filters (Apple, iOS 16, 2022) | 1.1 | 1 pm |
| **1725** | **The background rule and check**: every new helper must register in 1714 (name, why, cost); CI fails if not; the speed budget (919) also measures helper cost; rule 13 in Easy every day | CONTRIBUTING, scripts; `HELPERS CHECK` | Sculpt OS (2018); speed budget 919 | 1.0 | 0.5 pm |

**Total: 13.75 pm** (1.0 = 9 pm: 1714, 1715, part of 1716, 1717, 1719, 1720, part of 1721, 1722, 1725; 1.1 = 4.75 pm: part of 1716, 1718, part of 1721, 1723, 1724). If adopted, the next free number is 1726.

## 5. What the end user notices and what they can change

| Step | End user (recommended default) | Customisation (Expert) |
|---|---|---|
| 1714 | one window "what Neo does by itself", in plain words | turn a helper off, change its time and budget |
| 1715 | at most 3 suggestions a day, never in Focus | 0, 1, 3 or 10 a day; per source; the log |
| 1716 | right-click knows what a date, an account or an address is | which kinds it recognises, action order, own actions in Neo BASIC |
| 1717 | automation with no programming, one click | open a job as blocks or Neo BASIC and edit it |
| 1718 | Neo notices repetition and offers help | threshold (3 or 5 times), off per program |
| 1719 | learns keys along the way, without pressure | how often, off, show all keys |
| 1720 | no hunting through menus, just typing | this program only or all; own abbreviations |
| 1721 | programs open at once | RAM budget, own list, off |
| 1722 | the PC is ready and never slows you down while you work | idle minutes, on battery too |
| 1723 | each job has its own recent items and tabs | what a Task remembers, shared or separate |
| 1724 | in Focus you see only the work | filter per program and per Focus |
| 1725 | the system stays fast and honest | the `HELPERS CHECK` report |

## 6. Serbian angle

| Step | Serbian aspect |
|---|---|
| 1714 | helper names in Serbian with no jargon (*Pretraga*, *Rezervna kopija*, *Priprema programa*) |
| 1716 | Serbian formats: date *31. 12. 2026.*, "sutra u 5" (tomorrow at 5), "posle Dnevnika" (after the evening news); phone +381; bank account 3-13-2 and the reference number; PIB tax number; the NBS **IPS QR** code for payment slips; amounts in dinars and euros; Cyrillic ⇄ Latin in one click |
| 1717 | ready jobs from Serbian life: EPS, Infostan, slava (with 907), school timetable, property tax, *Send to the accountant* |
| 1719 | tips for the Serbian keyboard layout (Win+U for Undo, because Z and Y swap places) |
| 1720 | menu search understands Serbian cases and both scripts (*izvoz*, *izvezi*, *извези*) |
| 1724 | a *School* Focus for pupils: only Neo School and the Knowledge Library |

## 7. What we deliberately leave out

- Screenshots as memory (Windows Recall): too risky, and 912 already finds things by memory from the graph.
- Cloud AI, an account, a Copilot key.
- Program suggestions and "recommended" items in the Start menu.
- Separate desktops per activity (KDE simplified them itself).
- An always-listening microphone.

## 8. Coding order (proposal)

1. 1714 and 1725 together (the list and the rule), because every other step registers in them.
2. 1715 (one set of rules for suggestions), then 1720 and 1719 (faster for professionals, little code).
3. 1716 basic (date, amount, account and IPS QR, link, e-mail), then 1717.
4. 1722 and 1721 (speed), after measuring with the 919 budget.
5. In 1.1: 1718, 1723, 1724, the rest of 1716, learning in 1721.

## 9. Decisions for the owner

| # | Question | Recommendation |
|---|---|---|
| D1 | Adopt all steps 1714-1725 or only the 1.0 part? | all, as proposed (1.0 = 9 pm) |
| D2 | How many suggestions a day by default? | 3 a day (1 for a child's profile) |
| D3 | *Ready before you click* on by default? | yes, with a 10 % RAM budget, off below 8 GB |
| D4 | Name for 1716: *Do with this* or *What about this?* | *Do with this* (SR *Uradi sa ovim*), the same verb as the *Do…* bar |
