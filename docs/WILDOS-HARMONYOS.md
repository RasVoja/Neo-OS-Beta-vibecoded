# WildOS and HarmonyOS: what Neo can learn

**English** · [Srpski](WILDOS-HARMONYOS.sr.md) · Research and proposal, 23 December 2026 · documentation only, nothing is coded

The owner asked (23 December 2026): *"What can we learn from WildOS and HarmonyOS?"*, and added: *"Focus and Gaming auto modes"*. This page reads the public sources on **Wild OS** (a new Debian desktop for people leaving Windows), the other **WildOS** (interactive-room middleware from the Université Paris-Saclay ex)situ lab), **OpenHarmony** (the open code base) and **HarmonyOS NEXT** (Huawei's closed commercial system built on it). For each idea it asks: should Neo take it, change it, or stay away from it?

Rules kept from the rest of the project: everything is software on ordinary x86_64 and ARM PCs (**[lite]**), x86_64 first; no account, no company cloud and no cloud AI (the only assistant is the offline Neo assistant, steps 668-672); features grow inside existing programs, not new apps; every idea has its *Inspired by* credit and a Serbian or Yugoslav angle. A fact we could not confirm in a primary source is marked **(to be checked)**.

## At a glance

| System | What it is (December 2026) | Best idea for Neo | What to avoid |
| --- | --- | --- | --- |
| **Wild OS** (Wild Origins, Wales) | Debian 13 + KDE Plasma 6, Windows 11-style desktop, first beta November 2026, GPL-3.0 | "What it can reach" card in the store, restore point before every update, "Swap from Windows" page, USB device approval | Copying the Windows look; a hidden Windows VM that needs a Windows Pro licence |
| **WildOS** (ex)situ lab, LRI / Inria) | Web-based middleware for wall-sized displays, tabletops and phones in one room, MIT | One app across a wall of screens plus phones and tablets | Nothing to avoid; it is a research tool |
| **OpenHarmony** (OpenAtom Foundation) | Open base: LiteOS or Linux kernel, ArkUI, DSoftBus, Access Token Manager, Apache-2.0 | Scenes (do not disturb, sleep, study, work, custom), pickers instead of broad permissions, one UI that adapts to many screen sizes | ArkTS as a language for Neo; a second app model next to ours |
| **HarmonyOS NEXT / 5 / 6** (Huawei) | Closed system on OpenHarmony, HongMeng kernel, no Android apps | Game mode with a small bar, Super Device (drag a device onto another), continue a task on another device, phone as a game controller | Huawei ID for every link, Celia cloud AI, cloud rendering, closed code |

## The owner's question first: Focus and Gaming auto modes

What the sources show:

| Source | Focus / quiet | Gaming |
| --- | --- | --- |
| **OpenHarmony** `@ohos.intelligentScene` (API 23, OpenHarmony 6.1, March 2026) | Five scenes: *DND, sleep, study, work, custom*; any scene turns Do Not Disturb on; an app can ask *is DND on?* and *am I on the allow list?* (needs a permission) | Not covered |
| **HarmonyOS 2 to 5** Do Not Disturb | Schedules with repeat, exceptions for calls and messages, a second call from the same number within 15 minutes rings (*repeated calls*) | Not covered |
| **HarmonyOS NEXT 5.0.0.130** (March 2025) | Game mode turns DND on | A small white bar in the game; a long press opens DND, *block knuckle gestures*, screenshot and screen recording |
| **HarmonyOS 5.0.1.130** (June 2025, reported by users, not in the changelog) | — | Hidden performance mode for games: from the bar, from the Celia assistant, or switched on by some games themselves; claims higher frame rate and lower heat **(to be checked: which games turn it on and what it costs)** |
| **HarmonyOS NEXT native games** (July 2024) | — | GPU Turbo, AI super-resolution, cloud rendering, phone as a controller, game moves between phone, tablet, TV and car |
| **Wild OS** (0.1 Beta 2) | Not described in any source we read | A recent kernel, choice of NVIDIA driver, guided anti-cheat setup, Steam with one switch; games with kernel anti-cheat do not run |

What Neo already has to build on: one notification server with one *Do not disturb* (LOOK-AND-KIT K4), the Quick panel with a DND toggle (991), focus mode inside programs Win+Shift+F (959, 1.3), effect profiles Off / Calm / Full (425-435), CPU profiles (495-503), Neo RTG GPU classes 0-3, the energy line (579), GRAB and RECORD (898), Arkada and the Treasury games shelf, Steam in the Linux box (1.2).

So Neo does not need new programs here, only **two system modes** that switch existing parts together, by hand or by themselves:

* **Focus (Fokus)**: one switch for *Work, Study, Sleep, Reading, Custom*. Turns DND on, quiets Dijana, sets effects to Calm, can hide the Bar's badges, lets only chosen people and programs through, shows a small lamp on the Bar. Automatic by time (every weekday 8 to 16), by program (Quill full screen means Work), by full screen, by a calendar entry marked *busy* **(to be checked: calendar program and step)**, or when the screen is shared.
* **Gaming (Igra)**: switches on by itself when a program from the Games shelf, Arkada, the Linux box Steam or any exclusive full-screen program starts. DND on, effects Off, CPU profile *Performance*, top GPU class, background jobs paused (indexing, Crunch, DeLorean backup, updates), mouse acceleration off, the Win key can be locked so it does not throw you out of a game. A small **game bar** (Win+G, free on main and in every open PR on 23 December 2026) gives screenshot, recording, frame counter, temperature and *leave game mode*. Everything goes back the way it was when the game closes.

## Ideas table

Version means the Neo release we propose: 1.0 (the first full release), 1.1, 1.2 or 1.3. The owner accepted every step on 23 December 2026 (*"All, as proposed"*); they are written into [ROADMAP-1.0.md](ROADMAP-1.0.md) and [ROADMAP-1.3.md](ROADMAP-1.3.md).

| Step | Idea | Source (platform, year) | What it does in Neo | Version | Serbian or Yugoslav angle | Effort |
| --- | --- | --- | --- | --- | --- | --- |
| 1185 | **Focus modes** (Rad, Učenje, Spavanje, Čitanje, Po meri) | OpenHarmony intelligentScene (API 23, 2026); HarmonyOS DND (2021); macOS Focus (2021) | One switch in the Quick panel (991) and menu bar › Neo › *Focus*; uses the notification server K4; allow list of people and programs; *repeated call within 15 min rings*; `FOCUS WORK\|STUDY\|SLEEP\|OFF` (`FOKUS RAD\|UCENJE\|SPAVANJE\|ISKLJUCI`) in Neo DOS | 1.0 | *Učenje* mode for pupils during homework, with the school bell timetable (45 minutes on, 5 off, the long break) as a ready rhythm; **first part coded** (round 13, 24 December 2026: `FOCUS`, REAL-PC-TEST 4ch) |
| 1186 | **Focus that turns on by itself** | OpenHarmony scenes (2026); HarmonyOS schedules (2021) | Rules: by time, by program, by full screen, when the screen is shared or recorded; a little card says *Focus Work is on because Quill is full screen*; one click to undo; rules in Prefs › Focus | 1.1 | Weekday rule *posle 22h tišina* (quiet after 10 pm, as in a Belgrade apartment block's house rules) as a ready example | 1 pm |
| 1187 | **Game mode, automatic** | HarmonyOS NEXT game mode (2025); Feral GameMode (Linux, 2018, BSD-3-Clause); Windows Game Mode (2017) | Starts with any program on the Games shelf, Arkada, Steam in the Linux box, or an exclusive full-screen program; DND, effects Off, CPU profile Performance, top GPU class, pause background jobs, lock the Win key; restores everything when the game ends; `GAMEMODE ON\|OFF\|AUTO` (`IGRA UKLJUCI\|ISKLJUCI\|AUTO`) | 1.0 | First test titles: open Yugoslav and Serbian games in Arkada (Galaksija programs through an emulator), so the mode is seen on our own heritage; **first part coded** (round 13, 24 December 2026: `GAMEMODE`, REAL-PC-TEST 4ch) |
| 1188 | **Game bar** (Win+G) | HarmonyOS game bar (2025); Xbox Game Bar (Windows 10, 2016) | Small see-through bar: screenshot (898), recording (RECORD), frame counter, CPU and GPU temperature, *Do not disturb*, *leave game mode*; never covers the game for more than a second | 1.1 | Labels in Cyrillic or Latin as the system is set; Dijana's red scarf dot shows when recording | 1 pm |
| 1189 | **Phone as a game pad** | HarmonyOS NEXT native connectivity (2024) | A phone on the same Wi-Fi opens a page or the phone link (729) and becomes a game pad for Arkada; pairing by a code on the screen, no account | 1.2 | Local multiplayer for two in Arkada, like two joysticks on a Commodore at a friend's house in the 1980s | 2 pm |
| 1190 | **My devices panel** (drag a device onto this PC) | HarmonyOS Super Device (HarmonyOS 3, 2022); Wild OS Linked devices (2026) | A panel shows phones, a second PC and printers nearby; drag one onto *This PC* to share clipboard, send files or mirror the phone; pairing by a code on the LAN or Bluetooth, **never an online account**; builds on 729-731 | 1.2 | Device names and the panel fully in Serbian; Bluetooth pairing words checked by a Serbian speaker, not machine-translated | 3 pm |
| 1191 | **Continue on the other device** | HarmonyOS app continuation (2021); Apple Handoff (2014) | A document open in Quill, a page in Voyager / Putnik or a song in Gramophone can move to the second Neo PC with one click, at the same place; only between your own paired devices | 1.3 | — (no special angle; keep Serbian file names with č, ć, š, đ, ž intact when moving) | 3 pm |
| 1192 | **Pick, do not grant** (picker and one-tap buttons) | HarmonyOS NEXT System Picker and Security Controls (2024) | A program gets only the file, photo or contact you picked in the system picker, never the whole folder; one-tap *Paste*, *Save* and *Location* buttons in neo-ui.library give access for that one tap; extends 359 permission card and the Sculpt step *give only this* | 1.1 | Fits the eID and qualified signature work (715-722): a program sees only the document you choose to sign | 2 pm |
| 1193 | **"What it can reach" in the Treasury** | Wild OS store (2026); Flathub permissions (2018) | Before install each program shows a short card in plain words: files, network, camera, microphone, devices; red, yellow or green line by trust colour (359) | 1.0 | Plain Serbian sentences (*Može da čita tvoje slike*), not technical names; **first part coded** (round 13, 24 December 2026: `TREASURY REACH`, REAL-PC-TEST 4ch) |
| 1194 | **Restore point before every update** | Wild OS updates (2026); Windows System Restore (Windows ME, 2000) | INSTALL UPDATE always takes a DeLorean snapshot first and offers *go back* on the next start if something broke; restarts after updates ask first | 1.0 | — (keeps the owner's in-place update rule); **first part coded** (round 13, 24 December 2026: `RESTOREPOINT`, REAL-PC-TEST 4ch) |
| 1195 | **"Instead of this Windows program" page** | Wild OS *Swap from Windows* (2026); AlternativeTo (2009) | A Treasury page: you used Paint, Word, Photoshop, Media Player, here is the Neo or Linux box program and how to start; no Microsoft logos, names only | 1.0 | A column for programs common in Serbian schools and offices, and Serbian Cyrillic font notes; **first part coded** (round 13, 24 December 2026: `INSTEAD`, REAL-PC-TEST 4ch) |
| 1196 | **New USB device asks first** | Wild OS / Kicksecure (2026); USBGuard (Linux, 2015) | A new keyboard or network device that appears on USB asks *Allow this device?* (BadUSB protection); disks and sticks you already trust go through; on by default in Fortress, optional in Lite | 1.1 | — | 1 pm |
| 1197 | **One window, many screen sizes** | OpenHarmony / ArkUI breakpoints (2021-2026); responsive web design (2010) | neo-ui.library layouts with breakpoints, so one program fits a phone, a tablet, a laptop and a 4K desktop; needed for Lite on phones (1.2) | 1.2 | Serbian words are longer than English ones: test every breakpoint in Serbian first | 3 pm |
| 1198 | **Card programs without install** | HarmonyOS atomic services and service widgets (2021) | A Tile (Pločica) can open a small program from the Treasury without a full install, and remove it when you are done; local only, no cloud | 1.3 | Example tile: the daily name days and Orthodox and Catholic holidays, timetable of the city bus | 2 pm |
| 1199 | **One program across a wall of screens** | WildOS (ex)situ, LRI / Inria, MIT, 2010s **(to be checked: year)** | For the video wall plan: Neo spreads one desk over many monitors and lets phones and tablets in the same room act as pointers and controllers | 1.3 | A school or Galaksija museum room: one big map of Yugoslav computers on the wall, pupils point with their phones | 4 pm |

Total (adopted): 1.0 = 4.5 pm (1185, 1187, 1193, 1194, 1195), 1.1 = 5 pm (1186, 1188, 1192, 1196), 1.2 = 8 pm (1189, 1190, 1197), 1.3 = 9 pm (1191, 1198, 1199). About 26.5 pm in all. Next free step after this page: **1200**.

## What Neo should avoid

| What | Seen in | Why not |
| --- | --- | --- |
| An online account for linking devices | HarmonyOS Super Device needs the same HUAWEI ID | Neo has no accounts; pairing is by a code on the screen, LAN or Bluetooth |
| Cloud AI assistant in the modes | Celia turns on game performance mode | The only assistant is the offline Neo assistant (668-672); modes work without it |
| Cloud rendering for games | HarmonyOS NEXT (2024) | Sends your game to a company server; against "no company cloud" |
| Looking like Windows 11 | Wild OS | Neo has its own face (Dijana, classic Mac, BeOS, Amiga); copying another system's trade dress is a legal and identity risk |
| A hidden Windows VM | Wild OS Windows mode needs Windows 11 Pro, hardware virtualization, 8 GB RAM, 30 GB | Neo keeps dual boot (673) and Guests (357); Windows is never shipped |
| Promising anti-cheat games | Wild OS says kernel anti-cheat games do not run | Say it plainly in the Treasury and in Game mode help instead |
| Taking HarmonyOS NEXT code | Closed and proprietary | Ideas only, never code, names or icons |
| ArkTS / a second app model | OpenHarmony Stage model | Neo programs stay Rust with neo-ui.library; a second model doubles the work |

## Licences

| Project | Licence | What it means for Neo (GPLv3) |
| --- | --- | --- |
| Wild OS | GPL-3.0-or-later (SourceForge page; the public GitHub is a snapshot of a private build) | Same licence family as Neo; code could be reused with credit, but we only take ideas **(to be checked: licence file in the repository)** |
| WildOS (ex)situ) | MIT | Free to reuse with the copyright notice |
| OpenHarmony | Apache-2.0 for most of the code; kernels have their own (Linux GPL-2.0; LiteOS and others **to be checked**) | Apache-2.0 code may go into a GPLv3 program (keep NOTICE and credits), not the other way; the Apache patent grant helps; the names *OpenHarmony* and the compatibility logo are not ours to use |
| HarmonyOS NEXT | Proprietary, Huawei | No reuse at all: ideas from public descriptions only; *HarmonyOS*, *Celia*, *Super Device* are Huawei names, Neo uses its own (*Moji uređaji*, *Igra*, *Fokus*) |
| Feral GameMode | BSD-3-Clause | Could run inside the Linux box for Linux games; the Neo side is our own code |

## Sources (read 23 December 2026)

* Wild OS first look, StarryHope, 3 December 2026: https://www.starryhope.com/linux/wildos-first-look/
* Wild OS, LinuxLinks, November 2026: https://www.linuxlinks.com/wild-os-debian-based-linux-distribution/
* Wild OS on SourceForge: https://sourceforge.net/projects/wildos/
* Wild OS site: https://wildos.io
* WildOS middleware, ex)situ: https://ex-situ.lri.fr/software/wildos
* OpenHarmony, Wikipedia: https://en.wikipedia.org/wiki/OpenHarmony
* `@ohos.intelligentScene`, OpenHarmony docs: https://gitcode.com/openharmony/docs/blob/master/en/application-dev/reference/apis-basic-services-kit/js-apis-intelligentScene.md
* HarmonyOS Do Not Disturb, Huawei support: https://consumer.huawei.com/uk/support/content/en-gb15867488
* HarmonyOS Super Device, Huawei support: https://consumer.huawei.com/ca/support/content/en-us15982971
* HarmonyOS NEXT game mode, Huawei Central, March 2025: https://www.huaweicentral.com/harmonyos-next-5-0-0-130-public-beta-unlocks-a-new-game-mode/
* HarmonyOS game performance mode, Huawei Central, June 2025: https://www.huaweicentral.com/huawei-devices-getting-new-performance-mode-to-elevate-game-experience/
* HarmonyOS native game features, Huawei Central, July 2024: https://www.huaweicentral.com/huawei-shares-harmonyos-native-game-features-and-enhancements/
* HarmonyOS NEXT System Picker and Security Controls, DEV Community: https://dev.to/xun_wang_6384a403f9817c2/harmonyos-next-new-paradigm-of-secure-access-analysis-of-system-picker-and-security-controls-5b97

Huawei Central and DEV Community are secondary sources; what they say is marked to be checked where it matters for a step.
