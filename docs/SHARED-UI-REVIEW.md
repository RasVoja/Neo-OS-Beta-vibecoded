# Shared UI review: easier choices, less clutter, one way to interact

**English** · [Srpski](SHARED-UI-REVIEW.sr.md) · 1 January 2027

**Status: draft for the owner's decision.** Nothing here is coded and nothing is written into [ROADMAP-1.0.md](ROADMAP-1.0.md) yet. The proposals carry labels Z1 to Z18; step numbers are given only when the owner adopts them (the next free step on main today is 1784). Every person-month figure (pm, 1 pm = 160 hours) is an **estimate**.

The owner asked (1 January 2027): *"Go through the OS shared features, menus and options once more and propose optimisations for easier use, choosing options, rationalising space, to be turned into a lighter and better shared UI, optimising how the OS works, and clarity of the interaction with the user and of their input. Give modern suggestions while keeping our Zen."*

**What this page adds.** Earlier reviews already joined many things: the Quiet ladder (1484), one Go back (1485), one Level ladder (1730), one box behind the Win key (1731), the action registry (1732), the program shell (1753), the UX review of the desk (1700 to 1713) and *Neo in the background* (1714 to 1725). This page does not repeat them. It reads **today's code** next to those steps and finds what is still split: options, controls, typing, space and idle work.

**The Zen test** used for every proposal (the motto of BACKGROUND-ASSIST): ***Works quietly, asks first, says why.*** Plus the owner's two rules: *easy on top, power underneath* and the general GUI principle (switch, 2 or 3 buttons, drop-down list, slider).

## 1. The short answer

| # | Finding (checked in the code on main, 5040c56) | What the person feels | Proposal |
| --- | --- | --- | --- |
| 1 | **One option, many homes, different commands.** *Effects* is a row in the Neo menu (it jumps to the next profile), a tile in the Quick panel (`quick effects`) and a three-button choice in Prefs › Look (`setenv save effects calm`). Language and look are the same | the same thing behaves three ways; help has to explain each | **Z1 Options registry**: each option is defined once, every place is drawn from it |
| 2 | **Two control engines.** The desk's Prefs window draws its own controls (the `Ctl` table in `user/display`, 145 controls: 38 switches, 30 choices, 23 drop-down lists, 16 sliders, 38 *Open* rows); programs use `neo-ui.library` (12 classes). Two looks of a switch, two ways to be keyboard friendly | small differences everywhere, double work for every fix | **Z2 One control engine** |
| 3 | **Blind cycling.** *Next look*, *Language* and *Effects* in menus and the Quick panel go to the next value without showing what comes | the person clicks until it looks right, then cannot go back one | **Z3 Pick, do not cycle** |
| 4 | **The Quick panel has 18 tiles**, four of them for the sound output (HDMI, speakers, headphones, Bluetooth), *Do not disturb* and *Quiet* still two tiles (the Quiet ladder 1484 is planned, not coded) | a panel meant for a glance needs reading | **Z7 Quick panel on a diet** |
| 5 | **No shared text field.** `neo-ui.library` has no input class: text is edited only inside list cells, byte by byte, without a cursor to move, selection, paste or undo, and `;` and `\|` are silently dropped. At least ten places (Neo DOS, Quill, Drawer, lock screen, colour picker, on-screen keyboard, tester's desk and others) handle typing on their own (estimate from a search of the code) | typing feels different in each window; a wrong character disappears with no word why | **Z8 One input field, input without punishment**, **Z9 Serbian data fields** |
| 6 | **Four command fields and four recipe lists are planned.** Command fields: the Do… box (1416), the Win box (1731), Alt+Q in the shell (1746, 1753), menu search (1720). Recipes and first jobs: *What are you doing today?* (1582), *Ready jobs* (1717), *The first 10 minutes* (1735), start screens with recipes (1747, 1756). Previews: 1229, 1231, 1419, 1710, 1744 | before they are built, one more split to merge later | **Z11 One field, two scopes**, **Z12 One recipe format**, **Z13 One Try bar** |
| 7 | **Space and idle work have no budget.** Speed has a budget (1726), but nothing limits how much of the screen the system takes, or how often the system wakes up when nobody touches it | a small screen fills with bars; a laptop fan turns while nothing happens | **Z5 Chrome budget**, **Z6 One density**, **Z15 Quiet when you are idle** |

## 2. What we looked at

| Surface | Today in the code | Planned steps that touch it |
| --- | --- | --- |
| Neo menu | 13 rows (`MENU_ITEMS`), Effects first, several rows cycle | 1702 one Neo menu, 1704 rows say their state |
| Menu bar | 5 menus, 23 groups (`MBAR`, `MGROUPS`), favourites, *More options…* | 1375 to 1377, 1713, 1720 |
| Quick panel | 18 tiles (`QUICK_ITEMS`), each with its own `quick …` command | 991, 1484 |
| Prefs window | 9 hubs, 145 controls (`PREFS_HUBS`, `HUB_CTLS`), each typing a Neo DOS command | 789, 992 gear tab, 1709, 1710 |
| Right-click menus | 4 separate tables on the desk (desk, window, clock, Meter) and `neo_gfx::ctxmenu` in programs | 1412 |
| `neo-ui.library` | 12 classes (group, text, button, slider, check, list, tabs, lamp, link, about, process, colour picker), no text field | 1732, 1753, 1754 |
| Typing | own line editing in at least ten places | 1228 forgiving search, 1716 data detectors |
| Waiting and progress | one progress widget planned (1226) | 1726 to 1728 |

**Good news:** the `Ctl` table already follows the general GUI principle (switch, choice, drop-down list, slider), and every control already types a Neo DOS command. That is the right base; Z1 only makes it the one source.

## 3. Proposals

Each row: what it is, how it passes the Zen test, inspiration (source, platform, year), version and size.

### 3.1 Easier choices

| Label | Proposal | Zen: quietly · asks first · says why | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **Z1** | **Options registry** (SR *Registar opcija*): every option is one entry in a text file per program in `SYS:Options/`: name (SR Latin, SR Cyrillic, EN), type (on/off, 2 to 3 choices, list, number with unit), default, the one Neo DOS command and Neo BASIC word, level (Simple, Normal, Expert of 1730), home group, one line *what it does*, one line *why this default*, can it be previewed, does it need a restart. Prefs, the gear tab (992), *More options…* (1377), the Quick panel, the Win box search, `PREFS`, `ENVARC:` and the help pages are **drawn from it**; the control type follows from the type (the GUI principle is automatic). A CI check fails an option defined outside the registry, with two commands for one value, or without a *why* line | no new window; an option never changes by itself; *why* is part of the data | MUI settings per program (Stefan Stuntz, Amiga, 1993); GSettings schemas (GNOME, Linux, 2010); `about:config` (Mozilla, 2004) | 1.0 | 2 pm |
| **Z2** | **One control engine**: the desk's Prefs window, the Quick panel and the right-click menus of the desk move onto `neo-ui.library` classes (with the option types of Z1); one switch, one slider, one list, one focus ring, one balloon (1711) for every window | one look, one behaviour | BOOPSI (Commodore, AmigaOS 2.0, 1990) | 1.0 | 1.5 pm |
| **Z3** | **Pick, do not cycle**: a click on *Look*, *Language* or *Effects* in a menu or the Quick panel opens a small list of all values with the current one marked and a live preview on rest (1229); cycling stays only on a key (Win+L for the look), and then a short note says what it became and offers *Go back* | shows before it changes; says where you are | Control Center pop-outs (Apple, macOS 11, 2020); MagicMenu (Amiga, 1993) | 1.0 | 0.5 pm |
| **Z4** | **An option explains itself**: under each Prefs row a grey line *what it does*; a small *i* opens *why this default*; a dot marks a value the person changed; a filter *Only what I changed* shows every change against the defaults in one list, with *Default* per row and *Save as a recipe* (a text file to carry to another PC or profile) | says why; nothing hidden; one click back | *Modified* filter (KDE System Settings, 2020); `PREFS DIFF` idea from ENV: versions (Neo, 2026) | 1.0 | 0.75 pm |

### 3.2 Less clutter, more room for the work

| Label | Proposal | Zen | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **Z5** | **Chrome budget** (SR *Budžet okvira*): the system's own parts (Bar, menu bar, title bar, toolbars, status strip) take at most **7 % of the screen height at 1920x1080** in Normal density and 10 % in Comfortable; a maximised window folds its title into the menu bar at the top (one line, not two); toolbars that do not fit go into a *»* button instead of a second row; side panels fold to a rail of icons and each program remembers it. Measured by the boot test from a screenshot, reported like the speed budget (1726) | the work gets the room; nothing shown that is not used | Maximised windows in the top bar (Ubuntu Unity, 2011); Chrome's tab strip in the title bar (Google, 2008); overflow menus (Android, 2012) | 1.0 | 1 pm |
| **Z6** | **One density**: *Compact*, *Normal*, *Comfortable* for the whole system, one value (the shell's density of 1753 becomes this value); Comfortable by itself in touch mode and from position 3 of *Easier to read* (1224); Compact suggested once for Expert on screens of 27" and more | one value instead of one per program; asks once | Density settings (Gmail, 2011); compact mode (Firefox, 2019, as the lesson: keep it, do not hide it) | 1.0 | 0.75 pm |
| **Z7** | **Quick panel on a diet**: nine tiles in view (Wi-Fi, Bluetooth, sound with *Goes to: ▾*, the Quiet ladder slider of 1484, Cyrillic/Latin, look, *Large and clear*, energy, privacy), the rest under *More*; the four sound-output tiles become one drop-down list; the person pins and orders tiles | one glance, not reading | Puma Phone status tab (Sagem and Puma, 2010); Android quick settings edit (Google, 2014) | 1.0 | 0.5 pm (with 991 and 1484) |

### 3.3 One shared UI: clear interactions and input

| Label | Proposal | Zen | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **Z8** | **One input field, input without punishment** (SR *Unos bez kazne*): a `field` class in `neo-ui.library` that every window uses: full UTF-8 in both scripts, a cursor that moves by letter and word, selection, cut, copy, paste, undo and redo in the field; a character that is not allowed is **never dropped silently**: the field shows why in one line under it (*A name cannot contain \| — use -*); on an error the text stays and the wrong part is underlined, with an example of the right form; a field that reads a number or a date shows how it understood it (*= Friday, 8 January 2027*); Caps Lock and wrong script are named in a password field; paste removes invisible characters. The ten own line editors move onto it | explains instead of refusing; keeps what was typed | String gadget with undo buffer (Commodore, AmigaOS 1.0, 1985); NSTextField with formatters (NeXT, 1989); inline validation (Luke Wroblewski's research, 2009) | 1.0 | 2 pm |
| **Z9** | **Serbian data fields**: ready field kinds on top of Z8, with the same parsers as the data detectors of 1716: date (*1. 2.*, *sutra*, *petak*, *31. 12. 2026.*), amount in dinars and euros (*1.250,50* and *1250.5* both accepted), bank account 3-13-2 with the check digits, reference number, PIB and company number with the checksum, JMBG with the date check (shown masked), phone +381, postal code; used in Quill's forms, Sheet, Calendar, Keyring, Suitcase and the Installer | catches a typo before it costs; the number never leaves the PC | national ID checks in GOV.UK Design System (UK Government, 2015); eUprava forms (Serbia, as the lesson) | 1.0 | 0.75 pm |
| **Z10** | **One interaction grammar** (SR *Gramatika klika*): a written list and a CI lint for every Neo window: Enter does the main action, Esc always cancels or closes; the main button says a verb (*Save*, *Send*), never *OK*, and stands at the same place; a destructive button is never the default and shows *Go back* after, instead of *Are you sure?* (1417); every drag says under the pointer what will happen (*Copy to USB · Ctrl moves*); a long press is a right click; a double click is never the only way; typing in any list jumps to the row, without caring for č/c and for the script; the focus ring shows as soon as a key is used | predictable; says what will happen | Apple Human Interface Guidelines (Apple, 1987); Amiga User Interface Style Guide (Commodore, 1991) | 1.0 | 1 pm |
| **Z11** | **One command field, two scopes**: the Do… box (1416), the Win box (1731), Alt+Q in programs (1746, 1753) and menu search (1720) are one component; Alt+Q opens it scoped to the front program (*In Quill*) with *Everywhere* one arrow below; one history, one list of verbs, one set of Serbian forms (*napiši*, *pošalji*) | one place to learn | Command palette (Sublime Text, 2011; VS Code, 2015); KRunner (KDE, 2008) | 1.0 | 0.5 pm joining (saves building three) |
| **Z12** | **One recipe format**: *Ready jobs* (1717), *What are you doing today?* (1582), *The first 10 minutes* (1735) and program start screens (1747, 1756) read the same small recipe files from `neo-guide.library`: title, the steps as actions of the registry (1732), practice copy or real file; a teacher or parent writes one file and it shows in all four places | one format, written once | Shortcuts gallery (Apple, iOS 12, 2018); Amiga Installer scripts (Commodore, 1993) | 1.0 | 0.5 pm joining |
| **Z13** | **One Try bar**: every preview (1229 looks, 1231 bigger changes, 1419 try before you click, 1710 Prefs rows, 1744 effects) ends with the same bar *Keep · Go back* with the same keys (Enter keeps, Esc goes back) and the same countdown rule | the same promise everywhere: you can look first | *Keep these display settings?* (Microsoft, Windows, to be checked); ScreenMode *Test* (Commodore, AmigaOS 2.0, 1990) | 1.0 | 0.25 pm joining |
| **Z14** | **Sheets and no stolen focus**: a question that belongs to one window slides out of its title as a sheet and blocks only that window; a window that opens while the person types does not take the keys, its button on the Bar lights up instead; only the person's own action brings a window to the front | never interrupts typing; asks in the right place | Sheets (Apple, Mac OS X 10.0, 2001); focus stealing prevention (KDE, KWin, 2003) | 1.0 | 0.75 pm |

### 3.4 How the system works

| Label | Proposal | Zen | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **Z15** | **Quiet when you are idle** (SR *Miran kad ti miruješ*): a budget for the idle desk next to the speed budget (1726): no redraw when nothing changes (only damaged areas are drawn), at most 20 wake-ups a second (clock, cursor blink and tiles tick together once a second), no disk write for a minute (`ENVARC:` writes gathered for 1 s), zero network bytes without a yes; measured in QEMU on each PR, a change over the budget fails; `IDLE REPORT` and Meter › *At rest* show who woke the PC | quiet in the literal sense; says who woke it | PowerTOP (Intel, Linux, 2007); timer coalescing (Apple, OS X 10.9, 2013); Amiga Wait() on signals instead of polling (Commodore, 1985) | 1.0 | 1.5 pm |
| **Z16** | **Start in layers**: the desk is usable first; services that are not needed at once (Bluetooth, printing, network shares, the Linux box, the indexer) start when first asked for, or in idle time (1722); `BOOTLOG` shows the layers; the person can mark a service *at start* | the desk is there sooner; nothing runs without a reason | launchd on demand (Apple, OS X 10.4, 2005); systemd socket activation (Linux, 2010) | 1.0 | 1 pm |
| **Z17** | **One cache with a budget**: thumbnails, previews, font and icon caches, Voyager's cache and the Linux box packages live under one `CACHE:` name with one size limit, shown in Caretaker (*Cache: 1,2 GB of 4 GB*), cleaned in idle time, never holding the person's files | the disk does not fill by itself; one place to look | `~/.cache` (freedesktop.org XDG, 2003); Storage Sense (Microsoft, Windows 10, 2017) | 1.1 | 0.75 pm |
| **Z18** | **Light by day, dark by night**: a look that has a dark face (Simple 1118, Obsidian, Night neon, high contrast 1501) follows sunrise and sunset for the chosen place (Belgrade by default, from the time zone, no location service); the first evening Neo **asks once** whether to do it; night light (E30) joins the same schedule | asks first; no location sent anywhere | Dark mode *Auto* (Apple, macOS 10.15, 2019); Redshift (Jon Lund Steffensen, Linux, 2008) | 1.1 | 1 pm |

**Sums (estimate):** 17 pm in all; **1.0: 15.25 pm** (Z1 to Z16), **1.1: 1.75 pm** (Z17, Z18). About 1.5 pm of it is joining work that saves building three command fields, four recipe lists and five preview bars separately (Z11 to Z13), so the real growth of 1.0 is closer to 14 pm (about 0.25 %).

## 4. End user and customisation

| Label | End user | Customisation |
| --- | --- | --- |
| Z1 | every option looks and works the same wherever it is found | own recipes of settings, options per profile, `PREFS` scripts |
| Z2 | one switch, one slider, one focus ring in every window | theme of the controls from the look (Theme SDK) |
| Z3 | sees all looks and languages at once, picks one | keep cycling on a key, preview on or off |
| Z4 | knows what a setting does and why it is so | *Only what I changed*, save and carry settings as a recipe |
| Z5 | more room for the letter, the photo, the film | budget per program (Expert), title in the top bar on or off |
| Z6 | a screen that fits the eyes and the fingers | density per program, Compact for large screens |
| Z7 | the nine things used every day, at a glance | pin, order, hide tiles |
| Z8 | typing works the same everywhere and never loses text | field history on or off, paste cleaning on or off |
| Z9 | a wrong digit in an account or JMBG is caught at once | own field kinds in Neo BASIC (`FIELD "pib"`) |
| Z10 | Enter and Esc always mean the same thing | button order SR/EN (Expert), drag hints on or off |
| Z11 | one box for *find* and *do* | own verbs, which sources are searched |
| Z12 | ready jobs from real life | write own recipes (teacher, parent, office) |
| Z13 | can always look before keeping | countdown length |
| Z14 | a window never jumps into the middle of a sentence | which programs may come to the front by themselves |
| Z15 | a quiet fan and a cool laptop | own budget, `IDLE REPORT` |
| Z16 | the desk comes sooner | which services start at once |
| Z17 | the disk does not fill with leftovers | cache size, what is kept |
| Z18 | eyes rest in the evening | own hours, which looks follow |

## 5. Serbian angle

| Label | Serbian angle |
| --- | --- |
| Z1 | every option has its Serbian name in both scripts and its *why* written in Serbian first, not translated |
| Z3 | the language list shows *Srpski (latinica)*, *Српски (ћирилица)*, *English* side by side, so nobody has to guess the next one |
| Z5 | the budget is measured also at 1366x768 and 1600x900, screens common on older office and school PCs in Serbia |
| Z7 | the Cyrillic/Latin tile always stays among the nine |
| Z8 | a field accepts ć, č, š, ž, đ and their Cyrillic letters on any keyboard layout; in the password field Neo says *You are typing in Cyrillic* |
| Z9 | JMBG, PIB, company number, account 3-13-2, the reference number model 97, +381, dinars with a decimal comma and dates *31. 12. 2026.* as ready fields; the same checks as eUprava and the banks |
| Z10 | underlined letters and verbs per language (*Sačuvaj*, *Pošalji*), so the Serbian and the English window behave alike |
| Z11 | Serbian verbs in all cases and both scripts (*napiši pismo*, *напиши писмо*) |
| Z12 | ready recipes from Serbian life: a request to the municipality, the household budget in dinars, the slava invitation, the school timetable |
| Z15 | matters most on old PCs and 4 GB machines common in Serbian schools |
| Z18 | sunrise and sunset for Belgrade, Novi Sad, Niš and Kragujevac without any location service; Orthodox holidays stay in the Calendar |

## 6. Suggested order

| Order | Labels | Why |
| --- | --- | --- |
| 1 | Z1, Z2 | the registry and one control engine come before more Prefs rows are added (145 today) |
| 2 | Z8, Z10 | one field and one grammar before more programs get the shell (1753) |
| 3 | Z11, Z12, Z13 | decide the joining before 1416, 1717, 1735, 1746 and 1747 are coded |
| 4 | Z3, Z4, Z7 | quick wins on the desk, easy to test on the WRX80 |
| 5 | Z15, Z16 | measure first, then tune; fits next to 1726 and 1727 |
| 6 | Z5, Z6, Z14, Z9 | with the shell's programs (Quill, Sound Box, NeoPhoto) |
| 7 | Z17, Z18 | 1.1 |

This order fits after the current coding order (Quill 1660 to 1668, 1683, 1686 …) and moves nothing already agreed.

## 7. Decisions for the owner

| # | Question | Options | Recommendation |
| --- | --- | --- | --- |
| D1 | Adopt the options registry and one control engine (Z1, Z2)? | yes / only the registry / no | **yes**: every new option then follows the GUI principle by itself |
| D2 | How large may the system's parts be (Z5)? | 7 % at 1080p / 10 % / no number | **7 %**, 10 % in Comfortable |
| D3 | Quick panel: nine tiles in view and *More* (Z7)? | nine / twelve / keep all 18 | **nine**, the person pins the rest |
| D4 | Light by day, dark by night (Z18): how does it start? | ask once on the first evening / off until turned on / on by default | **ask once**, the Zen way |
