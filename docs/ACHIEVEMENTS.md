# Awards and the first test game: Neo gives you trophies, Arena 22 tests them (steps 1378 to 1388)

**English** · [Srpski](ACHIEVEMENTS.sr.md) · **ADOPTED** (the owner, 24 December 2026: *"Adopt everything as proposed"*), plan of 24 December 2026

The owner asked (24 December 2026): *"After the 2.5 desk put one example of game (inspired by 22nd century gladiator) for coding. It will be nice system test. Also for this game, and overall for our games and even productivity app usage, we could create some achievement system. Should not be distracting, too often and too easy to get, but visible at one place (as Steam trophies and achievements at profile page). Should be funny and motivational. Our first game should also test it."* And a minute later: *"Also savable, transferable and shown in user's profile. Kind of personalization of OS by user and OS awards to the user."* Then: *"Usage of various icons and symbols and linked short messages (as in achievements in games on Steam) should be a baseline idea."* And: *"Also mascot could just say the text part (or repeat it), when clicked or mouse hovered over. Can we use mouse hovering as usable action in some apps and games?"*

The owner adopted the whole plan the same evening; the open questions of section 10 are answered as proposed. **Steps 1378 and 1379 are coded** (24 December 2026, first slice, section 11); the other steps are documentation only. Every number of work is an **estimate** (1 pm = 160 hours).

## 1. In short

| Part | What | Version | About |
| --- | --- | --- | --- |
| **Arena 22: Day One** | A small, finished slice of Arena 22 coded right after the 2.5D Room (796, 798), as a **system test** of the 2.5D library, sound, input, game mode and speed, and as the first user of the awards | 1.0 | 1.75 pm |
| **Neo awards** (SR *Odličja*) | One small library, one place to see everything (the **Trophy cabinet** on your profile page), rewards that personalise the OS, saved in the backup and moved with you | 1.0 to 1.3 | 8 pm |
| **Hover as an action** | Pointing at something with the mouse does something useful: Dijana says an award's line, programs show a preview, games show what you aim at; never the only way; Dijana's links to actions | 1.0 | 1.25 pm |
| **All together** | steps 1378 to 1388 | | **about 11 pm** (1.0: 7, 1.1: 2, 1.2: 1, 1.3: 1) |

The bigger Arena 22 steps stay where they are: the demo (803, 1.2) and the full game (971, 1.3) **grow from Day One** instead of starting from nothing. Step 1157 (*Medals, offline*, 1.3) is folded into this plan: the medals become Neo awards, and 1157 now only connects every Neo game to the library (step 1385).

## 2. Principles of Neo awards

| # | Principle | What it means in practice |
| --- | --- | --- |
| P1 | **Rare** | About **40 awards for the whole system** and **10 to 25 per game**. In normal use you get one every few days, not every few minutes |
| P2 | **Earned, never given for nothing** | No award for *opened a program*, *logged in*, *used Neo for 10 hours*. Each one marks a real skill, a finished piece of work or a good habit |
| P3 | **Quiet** | A small card in the corner for 4 seconds, no sound by default, no animation over your work. Never during full screen work, a call, a recording, Focus (1185) or *Do not disturb*: then the card waits and you see it on the cabinet. At most **one card per hour**, the rest are grouped |
| P4 | **One place** | Everything lives in the **Trophy cabinet** on your profile page, like the Steam profile showcase. No counters in program windows, no red badges |
| P5 | **Funny and kind** | Every award has a short, warm, funny text, written by us in Serbian and English (Dijana says it). It never mocks the user and never makes a failure into an award |
| P6 | **No pressure** | **No streaks, no daily logins, no countdowns, no "you will lose it"**, no loot boxes, no money, no points for time spent. Nothing can be taken away |
| P7 | **Yours and offline** | Kept on your PC, per profile. No company server, no account, no ranking. Compare with friends only if you choose to (1386) |
| P8 | **Saved and moved** | In every backup (Time Traveller), exported as one file, moved to a new PC or a reinstalled Neo, and they come back exactly as they were (1382) |
| P9 | **The OS rewards you, you shape the OS** | An award can unlock a **personal touch**: a wallpaper, a Dijana outfit, a sound set, a colour of the Boing ball, a small title under your name. Rewards are only looks; **no function of the OS is ever locked behind an award** (1381) |
| P0 | **Icon plus a short line, always** (the owner, 24 December 2026: *"Usage of various icons and symbols and linked short messages, as in achievements in games on Steam, should be a baseline idea"*) | Every award is **one own icon** (64 x 64 and 256 x 256, drawn by us in the Neo look, its tier shown by the frame: bronze, silver, gold, platinum) plus **a name of 2 to 5 words** plus **one short funny line** (at most about 80 characters) that says what you did. The card, the cabinet, the Room shelf and the export all show the same three things. Not yet earned: the icon in grey with its line as a hint; hidden: a question mark icon and *"A secret, keep exploring"* |
| P11 | **Dijana says it** | Click an award, or rest the mouse on it for about half a second, and Dijana says its short line in a speech bubble (and aloud if speech is on); click again and she repeats it. The same on the card, in the cabinet and on the Room shelf (1388) |
| P10 | **Easy on top, power underneath** | Easy: one switch *Awards: Off / Quiet / Full* and the cabinet. Power: every award is a text file, `TROPHY` in Neo DOS, `TROPHY` in Neo BASIC |

## 3. What counts as an award

| Kind | Counts | Does not count |
| --- | --- | --- |
| **A skill learned** | first Neo BASIC program that runs, first script in Neo DOS, first piece of music in Production, first edited video exported | opening the BASIC IDE |
| **A finished piece of work** | a 10-page document in Pero, a photo album of 50 photos, a mixed song | typing, clicking, time in a program |
| **A good habit** | first backup, first backup **restored** as a test, an encrypted disk, updates installed | logging in every day |
| **Discovery** | a hidden corner of the OS (Easter eggs, the Room from '85, a Neo DOS joke command) | menus you have to see anyway |
| **In a game** | finishing a day, a run with no hints, a clever win, a funny mistake done on purpose | dying 100 times, grinding |
| **Helping** | a classmate helped in School Bell, a bug report sent from the OS (812), a translation sent upstream | |

A few awards are **hidden** (only *"A secret, keep exploring"* is shown) for surprises. A Kids' profile has a gentle set: no hard awards, more discovery, nothing about time.

## 4. Tiers

The tiers follow the medals of sport and the name of the system:

| Tier | SR | How hard | How many in the system set | Look on the shelf |
| --- | --- | --- | --- | --- |
| **Bronze** | Bronza | a first step done right | about 20 | bronze medal with Dijana's paw |
| **Silver** | Srebro | a real skill | about 12 | silver medal |
| **Gold** | Zlato | a big piece of work or a hard win | about 6 | gold medal |
| **Platinum** | Platina | all gold of one area, or one very rare deed | 1 per area | a small spinning **Boing ball** in platinum |

Every award also shows **when** you earned it and **where** (*earned on this PC* or *brought from another PC*). There are no points to add up; the cabinet shows the count per tier only.

## 5. The Trophy cabinet (one profile page)

| Part | What you see |
| --- | --- |
| **Header** | your name, picture, the title you chose (for example *Majstor sa Ušća*), counts per tier |
| **Showcase** | three awards **you** pick to show first (like the Steam showcase) |
| **Shelves** | System, Programs, Games, Discovery, Helping; each shelf opens to its list, with earned and not yet earned (not yet earned are grey with a hint, hidden ones are a question mark) |
| **Rewards** | what each award unlocked, with one button *Use it* (wallpaper, outfit, sounds, ball colour, title) |
| **In the Room** | in the 2.5D Room (798) the cabinet is a real **shelf on the wall**: the medals and the Boing ball stand on it, click one to read it |

Where: Neo menu › *My trophies*, Prefs › User and profiles › *Trophy cabinet*, the profile picture in the Bar, Arcade › *Trophies* for the game shelf. In 1.0 there is one profile; with the profiles of 1.1 every profile has its own cabinet.

## 6. Arena 22: Day One, the first game and the system test

A short, complete day in the arena at **Belgrade Waterfront (Beograd na vodi), 2126**, the home of Arena 22 from Day One to the full game (the owner, 24 December 2026): you drive a small fighting robot through **three rounds against drones**, pick **one upgrade between rounds** (armour, a second weapon or speed), and the day ends with a short story card. About 15 minutes to play, replayable. Our own game, our own art and text: **inspired by** Trex Warrior: 22nd Century Gladiator, nothing taken from it.

**Destructible arena** (the owner, 24 December 2026): the objects of the arena and of the background (barriers, lamps, kiosks, containers, the glass of the promenade, boats at the pier) **can be destroyed during the fight**, each with three looks (whole, damaged, broken) and debris; the arena is whole again at the start of each day. In Day One this also tests the library: many changing sprites and dirty rectangles at once.

**Places of the full game (971):** Belgrade Waterfront stays the home arena; the campaign adds **Ušće**, **Terazije** and other Belgrade places, and real **arenas in cities that have one**: the Roman amphitheatre of **Pula**, the **Colosseum** in Rome and others (for example Verona, Nîmes), with **Viminacium** near Kostolac as the Serbian Roman one. All drawn by us in the Neo look, no logos or brand marks of real companies or projects.

What it tests in the system:

| It tests | How |
| --- | --- |
| `neo-25dgui.library` (796) | isometric arena from the sprite atlas, depth sort, dirty rectangles, up to 60 moving objects, destructible objects with three looks and debris |
| The Room's speed path (1255 to 1257) | the same scene drawn by the CPU (SIMD), OpenGL and Vulkan, frame time logged per path |
| Input | keyboard (arrows or W A S D, Space, Ctrl, Esc or P; **nothing on Z or Y**), mouse, a USB gamepad if the driver exists |
| Sound | Sonic Weapon game sound, quiet spatial sound if 797 is in, music through Gramophone |
| Game mode (1187) | effects off and everything put back after the game |
| Speed budget (919) | a CI run of the attract mode in QEMU; time to the first frame and frame time go into `scripts/speed-budget.txt` |
| Freeze and save | Esc pauses, the day can be left and continued |
| **Neo awards (1379 to 1382)** | ten awards for Day One, the card, the cabinet, a reward, the backup and the move |
| SR and EN | Cyrillic and Latin text from the first build |
| Real PC | a line in [REAL-PC-TEST.md](REAL-PC-TEST.md) for the WRX80 with the Arc B580 at 1920 x 1080 |

The ten Day One awards (proposal, texts ours; each has its own icon and short line, principle P0):

| Icon | Award (EN) | Odličje (SR) | Tier | Short line (EN) | For |
| --- | --- | --- | --- | --- | --- |
| a bridge over two rivers | Welcome to Ušće | Dobro došao na Ušće | Bronze | *"Two rivers, one robot, zero fear."* | finish round 1 |
| a screw and a nut | Screws and Bolts | Šrafovi i navrtke | Bronze | *"Your robot thanks you. Quietly."* | first upgrade bought |
| a shiny clean shield | Not a Scratch | Ni ogrebotine | Silver | *"Mother would not even notice you went out."* | a round with no damage |
| a snail with a helmet | Slow but Sure | Polako, ali sigurno | Silver | *"Slow but sure, as grandpa said."* | finish the day with the slowest robot |
| Dijana's paw | Dijana Is Proud | Dijana je ponosna | Silver | *"No hints. Dijana wags her tail."* | finish the day without a hint |
| a three-leaf clover | Third Time Lucky | Treća sreća | Bronze | *"The third time is the charm. Officially."* | win round 3 on the third try (only once, a joke, not grinding) |
| the bridge pillar | The Bridge Holds | Most se drži | Gold | *"Hard level, and the bridge is still standing."* | finish the day on the hard level |
| a robot raising its arm | Bre, It Worked! | Bre, uspelo je! | Bronze | *"Bre! Day One is behind you."* | the first time Day One is finished at all |
| a TV remote | Remote Control | Na daljinski | Silver | *"Like the TV in '85, but with lasers."* | win a round using only the gamepad |
| the platinum Boing ball with a laurel | Champion of Day One | Šampion Prvog dana | Platinum | *"Ušće has a new champion."* | all gold and silver of Day One |

## 6b. Hover as an action (step 1388)

Yes, mouse hover can be a real action, with one rule: **hover only shows and tells, it never changes or deletes anything, and everything it does can also be reached by a click, a key and a touch** (touch screens and many tablets have no hover).

| Where | What hover does |
| --- | --- |
| Awards | Dijana says the award's short line; on a grey award, the hint |
| Desk and Cabinet (file manager) | after about half a second a small preview: the first page of a document, a picture, the first seconds of a song in Gramophone (quiet, only if sound is on) |
| Menus and buttons | the short help line (the Amiga and Mac *balloon* way) in the status line, not over your work |
| Bar | a live picture of the window behind a Bar button |
| The 2.5D Room | the object under the mouse lifts a little and shows its name; Dijana turns her head to it |
| Games | Arena 22: the enemy or the part of the robot under the mouse shows its name and strength; point-and-click games show the name of what is under the cursor in the line at the bottom; strategy games (Epic Heroes) show a unit's card |
| Accessibility | **dwell click**: rest the mouse still for a time you choose and it clicks, for people who cannot press a button easily (part of ACCESS, steps 150 to 154) |

Settings: Prefs › Mouse › *Hover help* Off / Short (default, about 0.5 s) / Long (about 1.5 s); *Dwell click* off by default.

## 6c. Dijana and actions: more links of the same kind (part of step 1388)

The owner (24 December 2026): *"Dijana reads the award's line on click or hover over the icon of an award (the icon has its text next to it or under it, but Dijana also says it). If you have a tasteful proposal for more such links between an action and the mascot that stays true to the principles, apply it."* So: **every award icon always has its name and short line printed next to it or under it**, and Dijana also says it. More links, all under the same rules:

**Rules for Dijana:** she speaks **only when you ask** (a click, a hover, a drag onto her), **one short line**, in a bubble that fades in 4 seconds; she never interrupts work, never speaks aloud in Focus, a call, a recording or a full-screen game; she only tells, she never asks you to do anything and never does anything by herself. One setting: Prefs › Dijana › *Dijana speaks*: Never / On click / On click and hover (default *On click*; hover is offered with awards and the Room).

| # | Action | What Dijana says (example) | Why it is useful |
| --- | --- | --- | --- |
| L1 | Click or hover on an award icon | its short line; on a grey award its hint | the owner's idea, the base of all others |
| L2 | **Click on Dijana herself** | repeats the last line she said (award, notice) | nothing missed, *"say it again"* |
| L3 | **Double-click on Dijana** | opens the Trophy cabinet | one way to the one place |
| L4 | **Drag a file onto Dijana** | *"A photo, 3 MB, from summer 2019."* / *"A song, 4 minutes, Gramophone knows it."* | a friendly *What is this?*, read only |
| L5 | Hover on the backup icon in the Bar | *"Last copy: yesterday at 21:40. All good."* | a calm check without opening a program |
| L6 | Hover on the **?** of an error message (Grim Reaper / Guru) | the error in one plain sentence | less fear of errors |
| L7 | Hover on a choice between rounds in Arena 22 | one tip: *"Armour helps when the drones are fast."* | the game teaches itself, no manual |
| L8 | In the Room, hover on an object | she turns her head to it and says its name | the Room feels alive, quietly |

Ideas we **do not** take, because they break the principles: Dijana popping up by herself with advice (the Clippy mistake, Microsoft Office 97), Dijana commenting on how long you worked, sounds on every hover.

## 7. Serbian angle

- The library and the cabinet use the Serbian word **Odličja** in Serbian (Cyrillic and Latin) and **Awards** in English; Neo DOS knows both `TROPHY` and `ODLICJA`.
- System award names with a local touch, for example: *Piši kao što govoriš* (first document written in Cyrillic, after Vuk Karadžić), *Domaćin* (first backup restored as a test), *Galaksija se budi* (first Galaksija program run in Arcade), *Bre, radi!* (first Neo BASIC program), *Kafanski DJ* (a full Gramophone playlist mixed in Production), *Majstor sa Ušća* (a title from Arena 22).
- A reward set from home: the Pirot rug as a wallpaper, Dijana in a šajkača, the *Kafana and kolo* sound set, a Galaksija-green Boing ball.
- Arena 22 is at Belgrade Waterfront from Day One to the full game, with the Sava, the bridges and the old town across the river in the background; the full game adds Ušće, Terazije, Pula, Rome and Viminacium.

## 8. Steps 1378 to 1387

Every step has a GUI entry with graphical output, a Neo DOS command and a Neo BASIC statement, and an end-user line and a power-user line.

| Step | What | DOS / GUI / BASIC | End user / power user | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- | --- |
| 1378 | **Arena 22: Day One** at Belgrade Waterfront, with a destructible arena, a short finished slice of Arena 22 and the system test of the 2.5D library, sound, input, game mode, speed budget and awards (section 6); coded right after 796 and 798; 803 and 971 grow from it | Arcade › Neo games › *Arena 22: Day One*; Neo menu › Games; `ARENA22`; BASIC `RUN "ARENA22"` | plays in 15 minutes / speed report per drawing path, `ARENA22 BENCH` | Trex Warrior: 22nd Century Gladiator (Thalion, Amiga and Atari ST, 1991); destructible scenery of Rampage (Bally Midway, arcade, 1986) | 1.0 (after 798) | 1.75 pm |
| 1379 | **`neo-trophy.library`** (alias `trophy.library`): award definitions as text files in `TROPHIES:` (icon, name, short line in SR and EN, tier, rule; principle P0), unlock events from programs and games, tiers, hidden awards, the quiet card with the one-per-hour rule and waiting in Focus and *Do not disturb*, switch *Off / Quiet / Full* | Prefs › User and profiles › *Awards*; `TROPHY LIST`, `TROPHY MODE QUIET`; BASIC `TROPHY UNLOCK "id"` | one switch / definitions and rules as files, ENVARC:trophy | Xbox 360 achievements (Microsoft, 2005); PlayStation trophies (Sony, PS3, 2008); Amiga shared libraries (AmigaOS 1.0, 1985) | 1.0 | 1.5 pm |
| 1380 | **The Trophy cabinet** on the profile page: header, showcase of three, shelves of icons with their names and short lines, rewards; the first icon set (system and Day One, about 50 icons, drawn by us); a shelf on the wall in the Room (798) | Neo menu › *My trophies*; Bar › profile picture; `TROPHY SHOW`; BASIC `TROPHY SHOW` | one page / filter, sort, `TROPHY LIST SHELF games` | Steam profile showcase and achievement icons (Valve, 2007 and later); Xbox 360 gamercard (Microsoft, 2005) | 1.0 | 1.25 pm |
| 1381 | **Rewards that personalise the OS**: wallpapers, Dijana outfits, sound sets, ball colours, a title under your name; looks only, never a function | cabinet › *Rewards* › *Use it*; `TROPHY REWARD USE <id>` | one button / rewards are look packs in `LOOKS:` you can edit | Activision patches mailed for high scores (Atari 2600, early 1980s, *to be checked*); Steam profile backgrounds (Valve, 2014) | 1.0 | 0.75 pm |
| 1382 | **Saved and moved**: awards in every Time Traveller backup, export to one file and import on another PC or a reinstalled Neo, *earned here / brought from another PC* mark; in 1.1 per profile | cabinet › *Save* and *Bring from file*; `TROPHY EXPORT TO <file>`, `TROPHY IMPORT <file>` | two buttons / plain text file you can read | Brain export (896, Neo); memory card saves (PlayStation, 1995) | 1.0 | 0.5 pm |
| 1383 | **Awards in the system and its programs**: about 40 for skill, work, good habits, discovery and helping in Pero, NeoPhoto, NeoFilm, Gramophone, Neo DOS, Neo BASIC, backup and Help; no time, no streaks | the cabinet's *System* and *Programs* shelves; `TROPHY LIST SYSTEM` | quiet by default / edit or switch off any shelf | Microsoft Office achievements experiment *Ribbon Hero* (Microsoft, 2010, *to be checked*); Amiga *Guru* jokes as discovery (Neo) | 1.1 | 1.5 pm |
| 1384 | **Awards for other programs**: a third-party program ships its awards as one text file; the Application SDK documents it; the cabinet shows the publisher | SDK › *Awards*; `TROPHY CHECK <file>` | nothing to do / write your own awards for your BASIC game | Steamworks achievements (Valve, 2007); Game Center (Apple, iOS, 2010) | 1.1 | 0.5 pm |
| 1385 | **Every Neo game uses the library**: `neo-game.library` connects each game of 924 to 971 and later to `neo-trophy.library`; this is what step 1157 becomes; 10 to 25 awards per game, tiles in Arcade show counts | Arcade › game tile; `GAME MEDALS` | automatic / per-game files | RetroAchievements sets (community, 2012) | 1.3 | 0.5 pm |
| 1386 | **Compare with friends, only if you choose**: show your cabinet to a friend over LAN or the internet through `neo-netgame.library` (1370, 1371), or as a picture or HTML page; never a public list; Kids' profile only with a parent's yes | cabinet › *Show a friend*; `TROPHY SHARE` | one button / export as HTML | Xbox Live friends compare (Microsoft, 2005); LAN parties (1990s) | 1.3 (with 1370) | 0.5 pm |
| 1387 | **RetroAchievements in Arcade, optional**: for your own retro games in the emulators, through the free `rcheevos` library (licence *to be checked*, MIT expected), with **your own** RetroAchievements account; off by default, the only part that talks to an outside server, and only when you switch it on | Arcade › Prefs › *RetroAchievements*; `ARCADE RA ON` | off / hardcore mode | RetroAchievements (community, 2012); rcheevos (RetroAchievements, 2018, *to be checked*) | 1.2 | 1 pm |
| 1388 | **Hover as an action**: a hover service in Neo Kit (`neo-ui.library`) for previews, help lines, names in the Room and in games, Dijana saying an award's line on click or hover and the links L1 to L8 of section 6c (click on Dijana repeats, double-click opens the cabinet, a file dropped on her is described), dwell click for ACCESS; hover only shows, never changes; the same reachable by click, key and touch | Prefs › Mouse › *Hover help*, *Dwell click*; `PREFS MOUSE HOVER SHORT`, `PREFS MOUSE DWELL ON`; BASIC `ON HOVER GOSUB` | half a second, it shows / delay, what shows, per program, CI check *Hover has a key* | Balloon Help (Apple, System 7, 1991); the object name line under the cursor in SCUMM games (LucasArts, Maniac Mansion, 1987); taskbar thumbnails (Windows 7, 2009); dwell click (GNOME Mousetweaks, about 2008, *to be checked*); Workbench drop on an AppIcon (AmigaOS 2.0, 1990); warning: Clippy (Microsoft Office 97, 1997) | 1.0 | 1.25 pm |
| | | | | | | **about 11 pm** |

## 9. End-user and customization improvements (the standing rule)

| For the end user | For customization |
| --- | --- |
| One switch *Off / Quiet / Full*, quiet by default | Each shelf on or off; the card position and length |
| A missed card is never lost, it waits in the cabinet | Pick the three showcase awards and your title |
| Hints for not yet earned awards, so you learn the OS | Write your own awards for your own BASIC programs and games (`TROPHIES:`) |
| Kids' gentle set | Reward look packs are files you can edit and share |

## 10. Open questions for the owner

| # | Question | Proposal |
| --- | --- | --- |
| Q1 | Is Arena 22: Day One in 1.0, right after the Room? | Yes, as step 1378 (1.5 pm), so the Room gets a real test |
| Q2 | Is the award library and cabinet in 1.0, or only with the games in 1.3? | 1.0 for 1379 to 1382, so Day One can test it; programs in 1.1 |
| Q3 | RetroAchievements (an outside server, optional) or not? | Yes, in 1.2, off by default, with the user's own account |
| Q4 | The Serbian name: *Odličja*, *Trofeji* or *Priznanja*? | *Odličja* in Serbian, *Awards* in English |

## 11. What is coded (24 December 2026, steps 1378 and 1379)

The owner agreed to code steps 1378 and 1379 on 24 December 2026 (*"Slažem se"*). This is the first slice: the game is playable from start to end, and every award is its icon, its name and its short line, kept on the disk and moved to another PC.

| Part | Where | What works |
| --- | --- | --- |
| `neo-trophy.library` (alias `trophy.library`) | `user/neo-trophy` | The ten Day One awards with their own icons drawn from lines and discs (bronze, silver, gold, platinum frames; grey when not yet earned; a question mark for the secret one), names and short lines in SR and EN; the switch *Off / Quiet / Full*; the card rule (at most one an hour in Quiet, none in Focus or *Do not disturb*, the award then waits marked new); the ledger as a plain text file (`NEO-TROPHIES 1`, one line per award: id, time, *here* or *brought*); export and import that keep what is already there; your own awards as one line each (`award <id> <tier> [icon] \| name sr \| name en \| line sr \| line en [\| hint sr \| hint en]`); Champion of Day One given by itself when every gold and silver that can be earned is in. 7 tests |
| The game's rules and drawing | `user/neo-arena22` | Belgrade Waterfront in 2126: the Sava, the pier with boats, the promenade glass, lamps, kiosks, containers and barriers (24 objects, each with three looks and debris, whole again each day); three robots (Vrabac fast, Lala medium, Puž slow and tough), normal and hard level, three rounds of drones (orange ones shoot), an upgrade between rounds with Dijana's tip for the choice in front (link L7), hints (H), pause, the story card, the awards of the day with their icons; the demo plays itself after 6 seconds on the title; isometric drawing with depth sorting of up to 117 objects. 7 tests |
| The program | `C:arena22` | A 640 x 400 window; arrows or W A S D, Space, Ctrl+Space or X, H, Esc or P, J for the language, L for the level, 1 to 3; **nothing on Z or Y**; a click picks on the title and the upgrades and, in a round, aims and fires (since 25 December 2026, with M for the sound); 50 game ticks a second; ends by itself after two minutes untouched on the title or the awards |
| Neo DOS | `TROPHY`, SR `ODLICJA`; `ARENA22` | `TROPHY [LIST]`, `TROPHY SAY <id>`, `TROPHY MODE OFF\|QUIET\|FULL` (SR `ISKLJUCENO\|TIHO\|PUNO`), `TROPHY UNLOCK <id>` (own awards only; a built-in one is earned in its game), `TROPHY EXPORT [TO] <file>`, `TROPHY IMPORT <file>`, `TROPHY CHECK <file>`, `TROPHY OPTIONS`; `ARENA22` (the game, game mode with GAMEMODE AUTO, the day's awards given at the end), `ARENA22 BENCH` (300 frames of the demo in its window: frames a second, first frame, most objects), `ARENA22 SIM [s]` (the demo without a screen), `ARENA22 AWARDS`; PREFS lists *Awards* under User profile |
| Neo BASIC | `TROPHY`, `ODLICJA`, `ARENA22` | `TROPHY UNLOCK "moja.prva"`, `TROPHY LIST`, `ARENA22 BENCH`: the words go to Neo DOS as typed |
| The desk | the card, Prefs, the menu | The award's card under the notification (icon in its frame, tier, name, line, 4 seconds); a click on it and Dijana says the line, again with each click (link L1); Prefs › User and profiles: *Awards Off / Quiet / Full* and *My awards*; Programs › **Games and awards**: Arena 22: Day One, My awards (TROPHY), and the speed test as an expert item; More options… reaches the Prefs window as for every menu (General GUI principle) |
| Tests | CI | 14 library tests and one Neo BASIC test; four boots in QEMU: the list, the switch, SIM, BENCH in a window (about 300 frames a second in QEMU), a built-in award that cannot be typed, an own award written by Neo BASIC, earned once and not twice, kept on the disk and exported, Serbian, Dijana and the menu; and the game opened, started, paused and left with the keyboard |

### 11.1 Sound and the 2.5D library (25 December 2026, steps 796 and 797, first part)

The owner asked (25 December 2026, *"Add sound in the game and the 2.5D library"*). Day One now draws through `neo-25dgui.library` and sounds through `neo-3dsound.library`, the first parts of steps 796 and 797.

| Part | Where | What it does |
| --- | --- | --- |
| `neo-25dgui.library` (796) | `user/neo-25dgui` | The isometric grid (`Iso`: world to screen and back, the tile under the mouse), the depth sort (`Depth`, far first, stable), click on an object (`Picks`, the front one wins), dirty rectangles (`Dirty`, joined, one box when too many), sprites kept as impostors (`Sprite`, drawn once, then copied with `Paint::blit`), Voxel Space hills (`Terrain`, diamond-square from a seed, drawn column by column, the near hill hides the far one); software only, GPU class 0, no allocation, 7 tests |
| `neo-3dsound.library` (797) | `user/neo-3dsound` | A sound has a place, the listener a place and a way they face: farther is quieter, equal power left and right; on **headphones** a simple head model (the far ear hears it up to 0.6 ms later, quieter and duller, duller still behind you; a model, not a measured HRTF, those come with 839); a mixer of 16 sounds; the eight sounds of the games made from numbers (zap, the drones' zap, knock, crash, boom, hurt, round won, award); 6 tests |
| The kernel | `hardware` call 49 | A program's stereo mix, 16-bit, 24 kHz, up to 0.9 s, **without waiting**: it replaces what was playing (HD Audio: the stream starts and the timer stops it; USB sound: the queue is replaced), so a game sends the whole mix from now on each time a sound starts and the tails of older sounds are in it. Any program may play its own sound, as any program may open a window |
| Arena 22 | `C:arena22` | Draws through the library (the grid, the depth sort, the hazy hills behind the old town in Voxel Space), **a click in a round aims at the floor point under the mouse and fires**, every shot, hit, crash, boom, hurt, won round and award is heard where it happened, the listener is your robot; **M** switches Off / Speakers / Headphones while playing; `ARENA22 BENCH` also times 10 mixes of all eight sounds |
| Neo DOS | `GAMESOUND`, SR `ZVUKIGRE` | `GAMESOUND OFF\|SPEAKERS\|HEADPHONES` (SR `ISKLJUCENO\|ZVUCNICI\|SLUSALICE`), `GAMESOUND VOLUME 0-100` (SR `GLASNOCA`), `GAMESOUND TEST` (SR `PROBA`: a zap on the left, in front, then on the right), `GAMESOUND OPTIONS`; kept in `ENVARC:gamesound` and `ENVARC:gamevolume`; PREFS lists both under User profile |
| Neo BASIC | `GAMESOUND`, `ZVUKIGRE` | `GAMESOUND HEADPHONES`, `ZVUKIGRE GLASNOCA 50`: the words go to Neo DOS |
| The desk | Prefs, the menu | Prefs › User and profiles: *Game sound Off / Speakers / Headphones* (three buttons) and *Game volume* (a slider), shown as Neo DOS keeps them (desk tag 52); Programs › Games and awards: *Game sound test*, *headphones*, *speakers*, and *off* as an expert item; More options… reaches the Prefs window (General GUI principle) |
| Tests | CI | 7 + 6 library tests, Arena 22's tests now also check that every kind of moment is heard and that the demo is silent, a click that aims; one boot in QEMU records the sound into a WAV: `GAMESOUND TEST` goes from the left to the right, BENCH times the mixer, Neo BASIC sets the sound |

The game pad for *Remote Control* comes with steps 1391 and 1393 (1.1, [ROADMAP-1.0.md](ROADMAP-1.0.md)), which work for Arena 22, every game in the system and the Arcade.

**Not yet, said plainly:**

- The Room (798) is not coded yet. Day One draws the whole frame every tick through the CPU; the library has dirty rectangles and sprites, but the game does not use them yet, and the OpenGL and Vulkan paths (1255 to 1257, the Arc phases in 1394) come later.
- No game pad driver yet (steps 1391 and 1393, 1.1), so *Remote Control* cannot be earned yet; Champion of Day One does not wait for it. The game's sound has no music yet, and the head model is not a measured HRTF.
- A program's window gets clicks and keys but not pointer movement, so Dijana's tip between rounds follows the choice picked with the keys or a click; real hover is step 1388.
- Your own awards show as a plain notification for now; their icon on a card, the Trophy cabinet (1380), the rewards (1381) and the backup check (1382) come with their steps. Export and import, and the *here / brought* mark, are already in.
- `TROPHIES:` is not an assign yet; the files are in `DH0:trophies/`.
- A day left with Esc is not kept for the next start.

### 11.2 Arena 22 in 3D, the way of the original (31 December 2026, steps 1630 to 1635, priority)

The owner tested S-184 (31 December 2026): *"Arena 22 is far from its model, Trex Warrior; the game should be a droid, full 3D vector game, not an isometric shooter"*, and then: *"The original was played with the mouse, I would keep both the mouse and the keyboard. Add these steps as a priority in the roadmap."* We watched longplay videos of the model (Amiga, 1991): a view from the robot's cockpit, filled 3D polygons, a sunset sky with the sun, a flat arena with grey walls, droids as vector bodies and balls, and below a cockpit panel with the enemies, a radar and TEMP / SHIELD / SPEED bars; pads on the floor for a jump, the shield and spikes. The rewrite keeps **our own** game, art, names and text; nothing is taken from the original.

![Arena 22 in 3D, a picture of the plan](img/arena22/arena22-3d-preview-en.png)

*A picture of the plan, drawn for this page; not a screenshot of the game.*

![Arena 22 from the cockpit, round 99](img/arena22/arena22-round99-en.png)

*A picture from the game in the virtual machine, round 99.*

| Step | What | DOS / GUI / BASIC | Inspired by | Version | Size | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 1630 | (coded, round 99, REAL-PC-TEST 4fy) **`neo-3dgui.library`, first software part** (the start of 799, moved into 1.0 for the game): a camera (place, turn, eye height), filled flat polygons lit by the sun, cutting at the camera (near plane), depth sort, faces turned away left out, balls as discs, the sky in bands and the floor with its grid, drawn through the same `Paint` as the 2.5D library, GPU class 0, no allocation; the GL and Vulkan paths stay with 1255 to 1257 | `ARENA22 BENCH` also counts the polygons; in the program's window | Trex Warrior (Thalion, Amiga, 1991); Elite (BBC Micro, 1984); Starglider 2 (Argonaut, Amiga, 1988) | 1.0, **priority** | 1.5 pm | coded (round 99) |
| 1631 | (coded, round 99, REAL-PC-TEST 4fy) **Arena 22 in the first person**: the view from the robot's cockpit at Belgrade Waterfront in 2126 (the Sava and the old town beyond the wall, the towers behind you, sunset sky), the cockpit with the **Enemies** list, a **radar** that turns with you, **TEMP** (the gun heats and must cool), **SHIELD** and **SPEED** bars, messages in the middle of the view; three droids of our own: **Bumblebee** (SR *Bumbar*, fast, rams you), **Hornet** (SR *Stršljen*, flies and fires slow missiles that follow you), **Ironclad** (SR *Oklopnik*, slow, three hits); floor pads: **Jump** (over barriers), **Shield** (mends three marks, then charges for 15 seconds), **Spikes** (hurt); the 24 objects as 3D bodies with three looks each, still destructible; rounds, upgrades, the story card, the ten awards, the sound placed in the arena, `ARENA22 SIM` and `BENCH` stay | `ARENA22`; Programs › Games and awards › Arena 22; `ARENA22` from Neo BASIC | Trex Warrior (Thalion, Amiga and Atari ST, 1991); Battlezone (Atari, arcade, 1980); Rampage (Bally Midway, arcade, 1986) for the destructible scenery | 1.0, **priority** | 2 pm | coded (round 99) |
| 1632 | (coded, round 99, REAL-PC-TEST 4fy; the game pad waits for 1391 and 1393) **Both the mouse and the keyboard** (owner, 31 December 2026): the window gets **mouse movement** (a new window event, the pointer held inside the game while you play, Esc lets it go): moving the mouse turns the robot as in the original, the left button fires, the right button the second weapon; **the keyboard stays complete**: arrows or W / S forward and back, A / D turn, Q / E sideways, Space fires, X the second weapon, nothing on Z or Y; Prefs › Games: mouse speed, inverted mouse, *Mouse only / Keyboard only / Both* (three buttons, *Both* the default); the same mapping later for the game pad (1391, 1393) | `GAMESOUND`-style `ARENA22 MOUSE SLOW\|NORMAL\|FAST`, `ARENA22 MOUSE INVERT ON\|OFF`; Prefs › Games; Neo BASIC passes the words | Trex Warrior (mouse control, 1991); mouse look in Marathon (Bungie, Macintosh, 1994) | 1.0, **priority** | 1 pm | coded (round 99) |
| 1633 | (coded with our own whole-number solver instead of Rapier, which needs a floating-point unit and a memory allocator that Neo programs do not have; round 99, REAL-PC-TEST 4fy) **Real physics in the arena** (owner, 31 December 2026: physics in 1.0): Rapier (Rust, MIT / Apache-2.0) under Arena 22: debris that bounces and rolls, objects that fall, tip over and push each other, barriers knocked aside, droids thrown back by a blast, the robot landing from a Jump pad with weight; the same in both looks, runs on the CPU with no GPU driver, a fixed step of 50 a second so `ARENA22 SIM` plays the same on every PC | `ARENA22 SIM` counts the bodies; Prefs › Games › *Physics Simple / Full*; Neo BASIC passes the words | Rapier (Dimforge, 2020); Havok in Half-Life 2 (Valve, 2004) | 1.0, with 1631 | 1.5 pm | coded (round 99) |
| 1634 | **Modern look: textures** (1.2): a *Classic / Modern* switch in Prefs › Games, *Classic* (flat vector polygons, faithful to the model) stays the default; *Modern* puts textures on the floor, walls, objects and droids (our own CC0 art in the Neo look), first in software in `neo-3dgui` (the floor only on slower PCs), then on the GPU | Prefs › Games › *Look Classic / Modern*; `ARENA22 LOOK CLASSIC\|MODERN` | Quake (id Software, 1996); Descent (Parallax, 1995) | 1.2, after 1255 to 1257 | 1.5 pm | planned |
| 1635 | **Modern look: Vulkan effects** (1.2): shadows, the Sava reflecting the sunset, glowing shots, smoke and sparks, bloom, haze at dusk, through Vulkan on Mesa when the GPU driver exists (Arc first, 1260 and 1394, then NVIDIA and AMD); falls back to *Classic* by itself on GPU class 0 and 1 | `ARENA22 BENCH` measures both looks; Prefs › Games › *Effects* (with the effect profiles Off / Calm / Full) | Doom 3 (id Software, 2004); vkQuake (2016) | 1.2, after 1255 to 1257 and the Arc driver | 2 pm | planned |
| 1636 | **Decimals and memory for Neo programs** (1.1): what Rapier needs before anything else | A program that runs out of memory says so plainly | AmigaOS `AllocMem` (Commodore, 1985) | 1.1 | 1 pm | planned |
| 1637 | **Rapier under Arena 22** (1.2, after 829 and 1636): towers that fall, walls that break, hinges, droids that tumble; our own solver stays the default | `ARENA22 PHYSICS RAPIER`; Prefs › Games › Physics; BASIC the same command | Half-Life 2 (Valve, 2004); Red Faction (Volition, 2001) | 1.2 | 1.5 pm | planned |

Together **12 pm**: 1630 to 1633 in 1.0 (**6 pm**), 1636 in 1.1 (**1 pm**) and 1637 in 1.2 (**1.5 pm**, Rapier for later, the owner's words), 1634 and 1635 in 1.2 (**3.5 pm**, the *Modern* look, after the Vulkan path); the 1.0 steps go ahead of the other game steps (owner: *"as a priority"*). Order: 1630, then 1631, 1632 and 1633 together in one round, with a REAL-PC-TEST item for the WRX80. The isometric drawing of Day One stays in `neo-25dgui.library` for the Room (798) and the Arcade's 2.5D games; Arena 22 itself becomes a 3D game. Steps 803 (1.2) and 971 (1.3) grow from this 3D game: more days, credits and a shop for weapons between days, the city arenas.

**End user:** the game looks and plays like the model, with the mouse or the keys, whichever is easier. **Customization:** mouse speed and direction, the three control choices, sound on speakers or headphones. **Serbian angle:** the Sava and Kalemegdan at sunset seen from the cockpit, droids with Serbian names (*Bumbar*, *Stršljen*, *Oklopnik*).

### 11.3 Arena 22 grows: droids, weapons, destruction, physics, upgrades, sound (31 December 2026, steps 1639 to 1646, planned)

The owner: *"Upiši sve"* (write it all in). Documentation only; the full table with end-user and customization lines is in [ROADMAP-1.0.md](ROADMAP-1.0.md), section *Arena 22: more droids and weapons*.

| Step | What | DOS / GUI / BASIC | Version | Size |
| --- | --- | --- | --- | --- |
| 1639 | Four more droids: *Wasp* (swarm), *Tortoise* (shield in front), *Mole* (under the floor), *Spider* (walls, mines); one new kind each round | `ARENA22 DROIDS`; Prefs › Games › Arena 22 › Droids; BASIC the same | 1.0 | 2 pm |
| 1640 | Five weapons (Gun, Wave, Scatter, Homing rockets, Beam), one new each round; keys 1 to 5 and the mouse wheel | `ARENA22 WEAPON`; Prefs › Games › Arena 22 › Weapons | 1.0 | 2 pm |
| 1641 | Walls, pillars and windows break; what is broken stays for the round; *Destruction Off / Some / All* | Prefs › Games › Arena 22; `ARENA22 SIM` gives the same result | 1.0 | 2 pm |
| 1642 | More of our own physics: weight and sliding, blast falloff and chains, wrecks as cover, splash in the Sava | Prefs › Games › Physics | 1.0 | 1.5 pm |
| 1643 | 1.2 physics beyond Rapier: water, wind, cloth, soft parts, craters | Advanced Prefs; `ARENA22 BENCH` | 1.2 | 2 pm |
| 1644 | Upgrade screen waits for you, one of three cards from twelve, a try-out of the new weapon, one *Draw again* per day | `ARENA22 UPGRADE`; keys 1 / 2 / 3, mouse | 1.0 | 1 pm |
| 1645 | Own sound for every droid and weapon, placed in 3D, *Sound on screen* for those who do not hear, volume per group | `GAMESOUND` groups; Prefs › Games › Sound | 1.0 | 1.5 pm |
| 1646 | Arena workshop: your own rounds as a small text file, shared through Talk | `ARENA22 LOAD`; BASIC the same | 1.1 | 1.5 pm |

Together **13.5 pm**: 1.0 = 10, 1.1 = 1.5, 1.2 = 2. Order: 1644 and 1645 first, then 1639 with 1640, then 1641 with 1642.

## Inspired by

Balloon Help (Apple, System 7, 1991); the SCUMM object name line (LucasArts, 1987); Xbox 360 achievements and gamerscore (Microsoft, 2005); PlayStation trophies with bronze, silver, gold and platinum (Sony, PS3, 2008); Steam achievements and the profile showcase (Valve, 2007 and later); RetroAchievements (community, PC emulators, 2012); Game Center (Apple, iOS, 2010); Activision patches for high scores (Atari 2600, early 1980s, *to be checked*); Trex Warrior: 22nd Century Gladiator (Thalion, Amiga and Atari ST, 1991). **Warning examples, not copied:** daily streaks that make you feel guilty, loot boxes and paid unlocks.
