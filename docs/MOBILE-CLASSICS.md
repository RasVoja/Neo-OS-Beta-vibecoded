# What Neo learns from Symbian Belle, Palm OS, MeeGo Harmattan and Sailfish OS

Serbian: [MOBILE-CLASSICS.sr.md](MOBILE-CLASSICS.sr.md)

The owner asked (24 December 2026): *"What can we learn and use from the last Symbian OS Belle, PalmOS, Nokia hartman OS and SelfishOS?"* This page answers that question. The ideas are written as roadmap steps **1301 to 1314** in [ROADMAP-1.0.md](ROADMAP-1.0.md). The page also covers the second question from the same message, full Italian support at the end of 1.0 (steps **1315 to 1320**). Documentation only, nothing is coded.

## 1. Which systems these are (names checked)

| The owner wrote | Real name | What it is | Years |
| --- | --- | --- | --- |
| Symbian OS Belle | **Nokia Belle** (Symbian^3 line, last version **Belle Feature Pack 2**, on the Nokia 808 PureView) | The last big Symbian release: a pull-down panel with switches and notifications, six home screens with resizable live widgets, NFC, Glance screen | Belle 2011 to 2012, FP2 2012 to 2013 |
| PalmOS | **Palm OS** (Pilot 1996 to Garnet 5.4, 2004) | The handheld system that became famous for its speed: instant on, no Save button, HotSync, Graffiti, global Find, the *Zen of Palm* design rules | 1996 to 2009 |
| Nokia hartman OS | **MeeGo 1.2 Harmattan**, on the **Nokia N9** (2011) and N950 | Linux and Qt phone system with the *Swipe* interface: no home key, swipe from the edge, three home views (Events, Applications, Open applications), Aegis security | 2011 to 2012 |
| SelfishOS | **Sailfish OS** (Jolla, Finland) | No system called "SelfishOS" exists (search of 24 December 2026 found only an unrelated hobby kernel called HugOS). The owner almost surely means Sailfish OS, the successor of Harmattan, made by former Nokia people. Version 5.0 came out in 2025 with a new Jolla Phone that has a physical privacy switch | 2013 to today |

## 2. What Neo already has from them

Before adding anything we checked main and the open pull requests. These ideas are **already planned** and get no new step:

| Idea | From | Where it already is in Neo |
| --- | --- | --- |
| Pull-down panel with Wi-Fi, Bluetooth, sound, Do not disturb | Belle | Quick panel, step 991 |
| Several home pages | Belle, N9 | Three desk pages, step 993 |
| Graffiti handwriting | Palm OS | Step 692 (1.2) |
| Beam to a nearby device | Palm OS | SmartDrop and phone link |
| Program permissions, *ask only for this* | Symbian, Aegis | Steps 359, 780, 1192, 1193 |
| Android programs | Sailfish | Android room, step 874 |
| Sailfish phone as modem | Sailfish | Step 974 |
| WireGuard | Sailfish 5 | Step 706 |
| "What happened" list | N9 Events | Step 1201 (open PR #301) |
| Focus modes | Nokia profiles | Steps 1185, 1186 (open PR #298) |

## 3. What is new: 14 steps (1301 to 1314)

Every step goes into a program that already exists (no new application), has an entry in the Neo menu and the pull-down menu, gives a graphical result, and is reachable from Neo DOS, the GUI and Neo BASIC. x86_64 first, ARM as a stub.

| Step | What | From | Version | About |
| --- | --- | --- | --- | --- |
| 1301 | Sound profiles with a time limit (Normal, Silent, Meeting, Outdoor, Offline) | Nokia profiles, Belle | 1.0; **first part coded** (round 13, 24 December 2026: `SOUNDPROFILE`, REAL-PC-TEST 4ch) |
| 1302 | Low memory guard | Symbian OOM monitor | 1.0 | 1 pm |
| 1303 | Every program keeps its data in its own drawer | Symbian data caging, Aegis | 1.1 | 1.5 pm |
| 1304 | Pick up where you left off, no Save needed | Palm OS | 1.0 | 1.5 pm |
| 1305 | Programs answer the one search | Palm OS global Find | 1.1 | 1.5 pm |
| 1306 | One button Sync, with a conduit per program | Palm HotSync | 1.1 | 2.5 pm |
| 1307 | Count the clicks (rule and check) | Zen of Palm | 1.0 | 0.5 pm |
| 1308 | Swipe in from the edge on touch screens and trackpads | N9 Swipe | 1.2 | 1.5 pm |
| 1309 | Three views on one gesture: Happened, Programs, Open | N9 home views | 1.1 | 1.5 pm |
| 1310 | Glance screen | Nokia Glance (Belle, N9) | 1.1 | 0.75 pm |
| 1311 | A look from your own photo | Sailfish Ambiences | 1.0 | 1 pm |
| 1312 | Live covers with two buttons | Sailfish active covers | 1.1 | 1.5 pm |
| 1313 | Pull down for the menu in touch mode | Sailfish pulley menus | 1.2 | 0.75 pm |
| 1314 | Privacy switch: microphone, camera, location, screen | Jolla Phone (2025), Librem 5 | 1.0 | 1 pm |
| | **Together** | | 1.0 = 5.75; 1.1 = 9.25; 1.2 = 2.25 | **17.25 pm** |

The full text of each step, with *Inspired by*, is in [ROADMAP-1.0.md](ROADMAP-1.0.md), section *Versions 1.0, 1.1 and 1.2: lessons from Symbian Belle, Palm OS, MeeGo Harmattan and Sailfish OS*.

## 4. For the end user, and for the power user

| Step | End user (on top) | Power user (underneath) |
| --- | --- | --- |
| 1301 | One click: *Silent until 14:00* | Each profile is a file in `ENVARC:profiles/`: sounds, notices, network, effects; triggers by time, Wi-Fi or calendar |
| 1302 | A calm card: *Memory is low, close Album? Your work is kept* | `MEMGUARD` levels, per-program priority, a signal programs use to free caches |
| 1303 | *Remove program* removes everything it left | `PROGDATA:` drawers, size per program, export a program's data |
| 1304 | Close and open again, everything is where it was | Autosave interval, versions in Time Traveller, off per program |
| 1305 | Win+Space finds a note, a contact, a mail | Find providers in `neo-find.library`, Neo BASIC providers, a search log |
| 1306 | One button *Sync* | Conduits per program, conflict rules, Syncthing, CalDAV, CardDAV |
| 1307 | Common tasks take three clicks or fewer | The click count in Tester's desk and a CI table |
| 1308 | Swipe in from the edge and you are on the desk | Each edge is configurable, or switched off |
| 1309 | One gesture shows what happened, the programs and what is open | Choose the views and their order |
| 1310 | The clock and unread icons on a dark screen | What is shown, brightness, hours when it is off |
| 1311 | Pick a photo, Neo makes a look from it | Edit the colours, save as a look file, share |
| 1312 | Play or pause music from the open program view | Neo BASIC and `neo-ui.library` covers for your own programs |
| 1313 | Pull a list down and its menu appears | Off for mouse users, sensitivity |
| 1314 | One switch: no microphone, no camera, no location | Per-device rules, a log of who asked, hardware kill switches |

## 5. Serbian angle

- Nokia was the phone of Serbia in the 2000s (3310, 6300, N-series, then Symbian smartphones such as the E71 and N8). The Belle-style sound profiles use the names Serbian users knew: *Opšti*, *Bez zvuka*, *Sastanak*, *Napolju*, *Van mreže*.
- Graffiti and Palm were rare in Serbia; the Palm lessons are about speed and the *no Save button* habit, which helps first-time users and children.
- Sailfish is a European Linux phone system, close to Neo's own idea; Jolla is in Finland, and Neo's Help pages for Sailfish come in Serbian Latin and Cyrillic.
- A look from your own photo: Kalemegdan at sunset, Đerdap, a Zlatibor field, the Novi Sad Danube front.

## 6. Full Italian support at the end of 1.0 (steps 1315 to 1320)

The owner asked (24 December 2026): *"At end steps of 1.0 add full Italian support incl. help, docs, manuals etc."* Italian is the **third language** of Neo, after Serbian and English. It is done **at the end of 1.0**, with the closing help round of the rule of 23 December 2026, so it translates finished texts once instead of chasing every change.

| Step | What | About |
| --- | --- | --- |
| 1315 | Italian interface: desktop, Neo DOS messages, every 1.0 program, the Italian keyboard, dates and numbers | 2 pm |
| 1316 | Italian in the Linux box programs, spelling, hyphenation, offline translation and speech | 0.5 pm |
| 1317 | Italian help: F1 help, Help pages, Neo Guide wizards, the tour, error texts | 1.5 pm |
| 1318 | Italian docs and manuals: the written manual, the full 1.0 manual, tutorials, Learning page, README | 2.5 pm |
| 1319 | Italian quality: glossary, native reviewer, CI check for missing strings | 1 pm |
| 1320 | Italian release note and promotion (only after the owner's go) | 0.25 pm |
| | **Together, all in 1.0** | **7.75 pm** |

Why Italian fits: Italy has one of the strongest Amiga and retro scenes in Europe, and AmigaOS itself shipped an Italian catalog (*Cassetto* for Drawer, *Cestino* for Trashcan), so Neo keeps those words. Serbian angle: the Yugoslav *shopping in Trieste* (Trst) of the 1970s and 1980s, when jeans, coffee and home computers came over the Italian border; Italian TV (RAI) watched along the Adriatic coast.

Questions, answered by the owner on 24 December 2026 (*"Yes all"*): all three proposals adopted; Q2 became steps 1321 to 1323.

| # | Question | Proposal |
| --- | --- | --- |
| Q1 | Neo DOS and Neo BASIC keywords in Italian too, or only messages? | Only messages and help in 1.0; keywords stay English with Serbian aliases (815) |
| Q2 | Do 1.1, 1.2 and 1.3 also get Italian in their closing help round? | Yes, about 1 to 2 pm per version |
| Q3 | Do the test lists (REAL-PC-TEST) get Italian? | No, they stay Serbian and English |

## Sources

- Nokia Belle Feature Pack 2: [All About Symbian review](https://allaboutsymbian.com/reviews/item/15957_Belle_Feature_Pack_2.php), [GSMArena, 808 PureView gets FP2](https://www.gsmarena.com/nokia_808_pureview_gets_belle_fp2_plus_imaging_updates-news-4887.php)
- Palm OS: [Zen of Palm (PalmSource, 2003), archive.org](https://ia804601.us.archive.org/33/items/zen-of-palm/zenofpalm.pdf), [O'Reilly, Designing Applications for Palm Devices](https://oreilly.com/library/view/palm-programming-the/1565925254/ch01s02.html)
- MeeGo Harmattan: [Nokia N9 (Wikipedia)](https://en.wikipedia.org/wiki/Nokia_N9), [GSMArena N9 review](https://m.gsmarena.com/nokia_n9-review-610p3.php), [Aegis notes, maemo.org](https://wiki.maemo.org/N950/Aegis-notes)
- Sailfish OS: [Phoronix, Sailfish OS 5.0](https://phoronix.com/news/Jolla-Sailfish-OS-5.0), [The Register, Jolla Phone and Sailfish 5](https://www.theregister.com/2025/12/15/jolla_sailfish_5_hands_on/), [GSMArena, Jolla Phone with privacy switch](https://www.gsmarena.com/new_jolla_phone_features_price_sale_date-news-70598.php)
