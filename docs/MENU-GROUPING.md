# Menus in groups, More options and Prefs with icons (steps 1375 to 1377)

**English** · [Srpski](MENU-GROUPING.sr.md) · Confirmed by the owner on 24 December 2026 (*"Yes, with the Programs menu"*), coded the same day.

Before: **Neo 62 items, View 75, Help 10**, in one flat list. Now: at most ~10 rows on top, the rest in submenus (›), rare items marked *expert* (shown only with a switch, rule "Easy on top, power underneath", step 1217). Command names in brackets (PART, ASSIGN…) hidden by default. Code: `MBAR` and `MGROUPS` in `user/display/src/main.rs`, `MENU` in `user/neodos/src/menus.rs`.

A new **Programs** menu takes the programs and devices out of View (Gramophone, Quill, printers…), because View mixes looks and programs today.

## Neo
| Group | Items |
|---|---|
| (top) | About, Neo DOS, Prefs |
| Computer | Neo SysInfo, Caretaker (+ Cleaning, Task groups), This computer, Devices (HW), Drivers and firmware, Sound cards, Libraries (LIBS:)*, Processor profile*, This PC's level* |
| Disks | Disks and sticks, Partitions, Disk speed, Disk health, Disc images, Disc image as CD0:, ZIP archives, Partition table rescue* |
| Network | Network, Wi-Fi, Clock from the network (NTP)*, Offline day |
| Fix and check | Fix my computer, Check the system, What now?, Undo (Win+U), Freeze a program*, Chain of trust (Secure Boot)* |
| Install and update | Renewal (what it brings), Renewal › Update, Renewal › Go back, Update the installed Neo, Update Neo from a flash stick, What to install (groups), Install (plan)*, Installed Neo (check)* |
| Starting the PC | What runs at start, Start speed, Windows and Linux beside Neo, Start menu look (Neo / classic), Restart the PC (through the BIOS), Start scripts*, UEFI boot list* |
| Tools | Guides, DreamCatcher › Notes (Win+D), Neo BASIC, Tester's desk (Go, Export to USB), Program actions (LUX)*, Make a link*, Assigns/folders (ASSIGN, now twice → once)*, File notes*, Code pages*, Event scripts* |
| (bottom) | Restart Neo, Log off…, Shut down, **More options…** |

Prefs on top opens Prefs; Advanced Prefs, Accessibility and Notifications become tabs of that window.

## View
| Group | Items |
|---|---|
| (top) | Look (next), Choose a look…, Language |
| Look | Look at start, Theme Central, Time machine of looks, Starke, Bright Pane, Looks and colours (LOOK)*, Theme file*, Pointer editor* |
| Desk | Backdrop, Resident, Pages: 1 / 3 (buttons), Clock: flip / dial (buttons), Meter: dial (switch), Quick panel (Win+A), Neo Zen, Menu bar (switch) |
| Motion and sound | Effects, Animations: fewer / more (buttons), The look's animation, The look's sounds, Screen saver, Goodbye screens |
| Screen | Screen and card, Screen mode, Graphics card profile*, Screen picture (now, video, where) |
| Language and script | Language and dates (LOCALE), Fonts, Spelling |
| Retro touches* | Trust colours, ICE desk stipple, Spectrum CLASH |
| (bottom) | **More options…** |

## Programs (new menu)
| Group | Items |
|---|---|
| Gramophone | Edit sound (Wave), Markers and regions*, Ritam 8, Sound map, Concert |
| Writing and numbers | Quill, Sheet (CSV), Calendar and holidays, Clips |
| Pictures and knowledge | Photos (JPEG), Knowledge Library, Treasury › Shelf |
| Devices | Printers (+ Test page PCL / PCL XL / IPP*, Status), Scanner, Camera and permissions, Meter › Energy |
| (bottom) | Settings of this program (Win+,), **More options…** |

## Help (10 items, no submenus, group headings only)
| Group | Items |
|---|---|
| Help | This program (F1), Help for the system (merges today's two), Search everywhere (Win+Space) |
| Learning | First steps, Dictionary, Thumbnails |
| When something goes wrong | Last crash (GURU), Report a bug… |
| About… | About Voyager, **More options…** |

`*` = expert item (hidden until "Expert items" is on).

## The "More options…" window and Prefs with icons
"More options…" at the bottom of every menu opens **Prefs** on its **Menus** tile. Prefs (Neo menu › Prefs…, the Neo start menu › Prefs, `PREFS WINDOW`) has nine icons: the eight hubs of step 789 (Look, Sound, Network, Language and keyboard, Screen and power, Devices, User and profiles, Privacy) and Menus. *Advanced* is a switch at the bottom of every tile.

| Control (General GUI principle) | On the Menus tile |
|---|---|
| Switch (2 states) | Expert items, Command names, Shortcuts |
| Buttons (2-3 choices) | Layout: Groups / Flat list; A submenu opens: On click / On hover |
| Drop-down list | Groups of the menu: Neo / View / Programs / Help (which menu shows on the right) |
| Slider | Favourites on top (0 to 5) |
| Check boxes | Which groups show in the menu |

A long list splits into columns by itself. Saved in `ENVARC:` (menuflat, menuexpert, menunames, menukeys, menuhover, menufavs, menuhide); the same from Neo DOS (`MENU`, `MENU SET ...`, `MENU HIDE/SHOW <n>`, `MENU OPTIONS`) and Neo BASIC (`DOS "MENU SET FLAT ON"`). Desk message `MENU_PREFS` (50). The menus' language follows the desk for now.

## Steps (next free 1378)
| Step | What | Version | pm |
|---|---|---|---|
| 1375 | Groups and submenus for Neo, View, Help + the Programs menu, expert items | 1.0 | 1.5 |
| 1376 | "More options…" window per menu (switch, buttons, list, slider), ENVARC:menus | 1.0 | 1.5 |
| 1377 | Switches and buttons inside the menu, Favourites on top | 1.0 | 0.75 |
Inspired by: Workbench submenus (Amiga, 1985), MagicMenu (Amiga, 1993), macOS Control Centre toggles (Apple, 2020), KDE "Configure…" (Linux, 1998).
Serbian touch: "Favourites on top" could be called "Moj špajz" (my pantry) in Serbian (name proposal).
