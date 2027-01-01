<p align="center"><img src="assets/logo/A-lockup-lat.svg" alt="Neo Boing Platinum OS logo: Dijana in the platinum seal" width="420"></p>

# Neo Boing Platinum OS

> **Ease of look, ease of feel, ease of work, and real fun.**
>
> *Retrograde to the Future.* · *Upgraded Nostalgia.*
>
> **Retro but future ready.**

**English** · [Srpski](README.sr.md)

**Community:** [Telegram](https://t.me/neoboing) · [Reddit r/neoboing](https://www.reddit.com/r/neoboing/) · [Odysee](https://odysee.com/@RasVoja:f) · [GitHub](https://github.com/RasVoja/Neo-OS-Beta-vibecoded)

Neo Boing Platinum OS (NBPOS) is an operating system with a human face: one system that is the same for a child, an adult and a professional. It is meant to be the only computer in the house, covering mail, web, office, photos, music, learning, games and retro, with no account and no telemetry.

**Dijana**, the resident who lives on the desktop, is the system's logo for now. She appears on the demo pages and in the videos. Her art is in [assets/dijana/](assets/dijana/).

The **logo** is Dijana in a platinum seal with a blue orbit (variants, Cyrillic version and boot screen: [docs/LOGO.md](docs/LOGO.md)).

**The system stands on its own.** Its first release, **Neo Boing Platinum OS**, is built for ordinary computers that exist today: generic **x86_64 PCs** and **ARM boards**. No special hardware is needed. A separate *concept computer* (concept hardware) is described briefly at the end of this page as an optional idea for the future; it is not needed to build, run or use the system.

> **Status: the code is here and open for contributions.** The *Fortress* kernel boots on x86_64 and AArch64 under QEMU and from a bootable ISO (BIOS and UEFI). It runs Rust programs in user mode with capabilities and message ports, and has a keyboard (US and Serbian Latin), a mouse (PS/2 and USB), a screen with windows, a disk, a terminal and the Neo DOS command line. The first Neo program also runs on Genode and seL4 (see [genode/](genode/README.md)). [docs/STATUS.md](docs/STATUS.md) tracks what is done and planned; [docs/FEATURES.md](docs/FEATURES.md) lists every feature by scope; [docs/PROGRESS.md](docs/PROGRESS.md) is the step-by-step log.
>
> **Progress (25 December 2026):** about **5 %** of the 1.0 estimate is done (about 268 of 5 350 person-months, 60 coding rounds), with test ISO S-180. What works now, area by area: [ROADMAP-1.0.md, *Where we are*](docs/ROADMAP-1.0.md#where-we-are). Next goal: 10 %.

> **About the name.** Until 18 November 2026 the system was called *NeoOS* (or *Neo OS*). Other, unrelated projects use that name, so it is now **Neo Boing Platinum OS**. *Boing* here is a nod to the Amiga spirit; the project does not use the Amiga Boing Ball logo, which is a trademark of its owner. Some program names inside the code still show the old name. The videos were updated to the new name on 27 November 2026 (see [docs/VIDEOS.md](docs/VIDEOS.md)).

## User guide and help

| | English | Srpski |
| --- | --- | --- |
| **User guide (start here)**: every plan and feature page as a web page | [guide/html-en/index.html](guide/html-en/index.html) | [guide/html-sr/index.html](guide/html-sr/index.html) |
| The same guide as one PDF | [NBPOS-guide-en.pdf](guide/NBPOS-guide-en.pdf) | [NBPOS-vodic-sr.pdf](guide/NBPOS-vodic-sr.pdf) |
| Beta manual of the desktop (work in progress) | [neo-manual-beta.html](docs/html/en/neo-manual-beta.html) | [neo-prirucnik-beta.html](docs/html/sr/neo-prirucnik-beta.html) |
| For fans of AmigaOS, classic Mac OS, RISC OS, BeOS and Haiku: what the system borrows from each (page, 2-page PDF, 0:58 video) | [neo-classics.html](docs/html/en/neo-classics.html) · [PDF](guide/NBPOS-classics-en.pdf) · [video](docs/video/en/NBPOS-classics-en.mp4) | [neo-klasici.html](docs/html/sr/neo-klasici.html) · [PDF](guide/NBPOS-klasici-sr.pdf) · [video](docs/video/sr/NBPOS-klasici-sr.mp4) |
| Write, send, talk: Quill in three modes, Letter (mail) and Talk (chat with no account), plan with demo and 0:47 video | [page](docs/WRITE-SEND-TALK.md) · [demo](docs/html/en/demo/neo-write-send-talk.html) · [video](docs/video/en/NBPOS-write-send-talk-en.mp4) | [strana](docs/WRITE-SEND-TALK.sr.md) · [demo](docs/html/sr/demo/neo-pisi-posalji-pricaj.html) · [video](docs/video/sr/NBPOS-pisi-posalji-pricaj-sr.mp4) |
| Tasks, temperature and Map: plan with demo and 0:40 video | [tasks](docs/TASKS.md) · [map](docs/MAP.md) · [demo](docs/html/en/demo/neo-tasks-map.html) · [video](docs/video/en/NBPOS-tasks-map-en.mp4) | [zadaci](docs/TASKS.sr.md) · [mapa](docs/MAP.sr.md) · [demo](docs/html/sr/demo/neo-zadaci-mapa.html) · [video](docs/video/sr/NBPOS-zadaci-mapa-sr.mp4) |
| From MorphOS: seven small joys, plan with demo and 0:36 video | [page](docs/MORPHOS.md) · [demo](docs/html/en/demo/neo-morphos.html) · [video](docs/video/en/NBPOS-from-morphos-en.mp4) | [strana](docs/MORPHOS.sr.md) · [demo](docs/html/sr/demo/neo-morphos.html) · [video](docs/video/sr/NBPOS-iz-morphos-a-sr.mp4) |
| From Atari, p.OS, Amithlon and Amiga Anywhere: GEM conveniences, Arcade Atari box, Page mode in Quill, MIDI from the first minute, tidy-up after a program, a classic session from the boot menu, Neo Anywhere programs (plan, steps 345 to 354) | [Atari page](docs/ATARI.md) · [MorphOS page, new part](docs/MORPHOS.md) | [Atari strana](docs/ATARI.sr.md) · [MorphOS strana, nov deo](docs/MORPHOS.sr.md) |
| Installer, drivers and one kit: plan with demo and 0:45 video | [installer](docs/INSTALLER.md) · [kit](docs/LOOK-AND-KIT.md) · [demo](docs/html/en/demo/neo-installer.html) · [video](docs/video/en/NBPOS-installer-kit-en.mp4) | [instaler](docs/INSTALLER.sr.md) · [kit](docs/LOOK-AND-KIT.sr.md) · [demo](docs/html/sr/demo/neo-instaler.html) · [video](docs/video/sr/NBPOS-instaler-kit-sr.mp4) |
| Advanced features: boot menu, Startup Editor, Stack & Tile, one script for every program and more, plan with demo and 0:47 video | [page](docs/ADVANCED.md) · [demo](docs/html/en/demo/neo-advanced.html) · [video](docs/video/en/NBPOS-advanced-en.mp4) | [strana](docs/ADVANCED.sr.md) · [demo](docs/html/sr/demo/neo-napredno.html) · [video](docs/video/sr/NBPOS-napredno-sr.mp4) |
| How help will work inside the system (F1, pictures of the real screen, offline) | [docs/HELP.md](docs/HELP.md) | [docs/HELP.sr.md](docs/HELP.sr.md) |
| Building the bootable image and the first boot on a PC | [docs/BUILD-ISO.md](docs/BUILD-ISO.md) | [docs/BUILD-ISO.sr.md](docs/BUILD-ISO.sr.md) |
| Trying it on a real PC and reporting what happened | [docs/REAL-PC-TEST.md](docs/REAL-PC-TEST.md) | [docs/REAL-PC-TEST.sr.md](docs/REAL-PC-TEST.sr.md) |

GitHub shows HTML as source. Download the repository as a ZIP (or the `guide/` folder) and open `index.html` in a browser; it needs no server and no network. `python3 scripts/build-guide.py` rebuilds the guide (HTML and PDF) from the Markdown files in `docs/`.

## Neo Boing Platinum OS: what it runs on

Neo Boing Platinum OS is one system, built and tested now, with features split across versions 1.0, 1.1, 1.2, 1.3 and later. It takes in everything from the earlier full and Pro design that software can do on today's hardware, including the games, the creative and music apps, Cabinet Pro, Crunch, the Tiles and the help system. A build tuned for Neo hardware would only be an optimisation sub-version of the same OS, not a separate edition.

- **Generic x86_64 PCs**: first development target, with an AMD Zen 2 (Ryzen 3000) PC as the reference and Intel Core 10th generation as its equivalent. It runs under QEMU and from a USB stick or CD (hybrid ISO, BIOS and UEFI).
- **Generic ARM (AArch64)**: QEMU `virt` now, then the **Raspberry Pi 5** (main ARM board; the Pi 4 as well).
- **Neo Revive**: the system from a USB stick on old 64-bit UEFI PCs (roughly 2012 on, 2 GB RAM or more).
- **Phones**: experimental, only where open drivers exist.

Programs that already exist for Linux (games, Kdenlive, GIMP, gThumb, qBittorrent, Hydrogen and more) run in the **Linux box** through Flatpak, under Neo names and with Neo's privacy rules, until native versions exist. See [docs/FEATURES.md](docs/FEATURES.md), [docs/GAMES.md](docs/GAMES.md), [docs/CREATIVE-APPS.md](docs/CREATIVE-APPS.md) and [docs/MUSIC.md](docs/MUSIC.md).

### System requirements: Minimum, Optimal, Maximum (estimate)

*Flies on every class.* The full table, the three generations of classes, ARM, sound and automatic level detection are in [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md).

| | **Minimum** | **Optimal** | **Maximum** |
| --- | --- | --- | --- |
| Processor | Athlon 64 X2 or Core 2 (2005–2006), 64-bit only | AMD Zen 2 or Intel Core 10th gen | Threadripper class or high-end Intel Core 10th gen (reference: Threadripper PRO 3945WX) |
| Memory | 4 GB | 16 GB | 64 GB (reference), 128 GB+ for heavy video |
| Fastest storage of the class | SATA II SSD, Ultra320 SCSI; IDE/PATA works | NVMe PCIe 4.0 (Zen 2), PCIe 3.0 (Intel 10th gen) | NVMe PCIe 4.0, several drives |
| Graphics | OpenGL 2.1 | Vulkan, or at least OpenGL 3.3 | Newest Vulkan the driver offers (reference: Intel Arc B580) |
| Sound | Sound Blaster 16 level | AWE32 level (wavetable, SoundFont) | AWE64 / EAX / 5.1 level, ASIO-class low latency |
| ARM (untested) | Raspberry Pi 3/4 | Raspberry Pi 5 | Strongest ARM with open drivers |

The Sound Blaster names are a measure of what you hear, through the Sonic Weapon sound layer on any modern chip; old ISA cards are only emulated in the Arcade. NBPOS finds its level at every start and tunes itself (Settings › This computer › Level, or `LEVEL` in Neo DOS, to override).

### What to expect on today's hardware (estimate)

Targets for the planned 1.0 desktop, not measurements yet; the full table and notes are in [docs/FEATURES.md](docs/FEATURES.md#4-performance-on-todays-hardware-estimate).

| | **Raspberry Pi 5**, 8 GB (optimal ARM) | **Intel Core 10th gen** (e.g. i5-10400), 16 GB | **AMD Zen 2** (e.g. Ryzen 5 3600 with a graphics card), 16 GB (reference) |
| --- | --- | --- | --- |
| Start to desk | about 10–15 s from an SSD | about 5–8 s | about 5–8 s |
| Smooth desk at 60 Hz | 1080p, all effects | 1440p, all effects | 4K, all effects |
| Windows open before anything slows | about 15–20 | about 40 | 50 or more |
| Linux box programs | office, web, GIMP; Kdenlive 1080p with proxy files | all; Kdenlive 4K with proxy files | all; Kdenlive 4K |
| Games and Arcade | 2D games, SuperTuxKart on low; emulators up to PlayStation 1 | 3D games on medium; up to Nintendo 64 and Dreamcast | 3D games on high; up to PlayStation 2 and GameCube |

**Open Translation [1.0].** Right-click any document, web page or selected text and choose *Translate to…* to get it in a major world language. It uses **LibreTranslate** with Argos Translate models, running on your own computer and offline once the language packs are in; nothing is sent to Google Translate or any other cloud service. See [docs/FEATURES.md](docs/FEATURES.md).

**Built-in network services and data [1.0].** In the spirit of Amiga datatypes, the network is one more thing the system knows: web view as a system service (WebKit), FTP, SFTP, SMB and WebDAV servers as named disk icons on the desk, Flash through Ruffle, `.jar` programs through OpenJDK, SMB and NFS for a home NAS, Syncthing and the phone link without a cloud, and SQLite built in for every program. Only the drivers your hardware needs are started. See [docs/NETWORK-DATA.md](docs/NETWORK-DATA.md), and the list of proven ideas from 1982 to today in [docs/UNIQUE-FEATURES.md](docs/UNIQUE-FEATURES.md#proven-ideas-1982-to-today).

## System demos

Browser simulations of features of the system itself. They are made to show how the system will feel; they are not the system. Download the folder and open the file in a browser.

| | English | Srpski |
| --- | --- | --- |
| All demos (start here) | [neo-demos.html](docs/html/en/demo/neo-demos.html) | [neo-demoi.html](docs/html/sr/demo/neo-demoi.html) |
| The Neo desk | [neo-demo.html](docs/html/en/demo/neo-demo.html) | [neo-demo.html](docs/html/sr/demo/neo-demo.html) |
| Cabinet Pro and Duo (file manager) | [neo-cabinet.html](docs/html/en/demo/neo-cabinet.html) | [neo-ormar.html](docs/html/sr/demo/neo-ormar.html) |
| Cabinet Pro: Magellan (rules and automation) | [neo-cabinet-magellan.html](docs/html/en/demo/neo-cabinet-magellan.html) | [neo-ormar-magellan.html](docs/html/sr/demo/neo-ormar-magellan.html) |
| Neo DOS (command line) | [neo-dos.html](docs/html/en/demo/neo-dos.html) | [neo-dos.html](docs/html/sr/demo/neo-dos.html) |
| Tiles and the Bar | [neo-tiles.html](docs/html/en/demo/neo-tiles.html) | [neo-ploce.html](docs/html/sr/demo/neo-ploce.html) |
| Crunch (compression and archives) | [neo-crunch.html](docs/html/en/demo/neo-crunch.html) | [neo-zgusni.html](docs/html/sr/demo/neo-zgusni.html) |
| Write, send, talk: Quill in three modes, Letter and Talk (plan, not yet coded) | [neo-write-send-talk.html](docs/html/en/demo/neo-write-send-talk.html) | [neo-pisi-posalji-pricaj.html](docs/html/sr/demo/neo-pisi-posalji-pricaj.html) |
| First Desk (the retro theme) | [neo-first-desk.html](docs/html/en/demo/neo-first-desk.html) | [neo-prvi-sto.html](docs/html/sr/demo/neo-prvi-sto.html) |
| School, languages, news, phone link, and the Neo Assistant (an open model on your own computer, version 1.2) | [docs/html/en/demo](docs/html/en/demo) | [docs/html/sr/demo](docs/html/sr/demo) |
| Dijana, the resident (pixel and vector art) | [assets/dijana/](assets/dijana/) | [assets/dijana/](assets/dijana/) |

## Slogans

The leitmotiv (official since 29 November 2026): **Ease of look, ease of feel, ease of work, and real fun.**

> **Every idea has its place, in the right time and with the right tool.**

> **Learns with you, not for you.** (the Brain, [docs/BRAIN.md](docs/BRAIN.md))

- *Just open the toolbox and work.*
- *The best files are yours to view, use and make.*
- *Jack of all trades.* (one system for mail, school, video, music, games and retro)
- *Flies on every class.* (from an Athlon 64 X2 to a Threadripper, [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md))

- *An OS by people, for people.* (with the platinum ball)
- *We are not from outer space, but our system is.* (a Plan 9 nod)
- *Your computer. Your rules. No planet is safe.* (Plan 9 meets The War of the Worlds)
- *The past underneath, the future in view.*
- *It falls, it bounces, it never crashes.* (the platinum ball)
- *Sometimes they come back: your files, from the Bin.* (a Stephen King nod)
- *The Martians are coming? Fine, we have a backup.*
- *Don't panic. It's only an operating system.* (Douglas Adams)
- *Retrograde to the Future.* · *Upgraded Nostalgia.* · *Rewind. Evolve. Fast-Forward.* (the Retrofuture sub-line, [docs/RETROFUTURE.md](docs/RETROFUTURE.md))
- **Retro but future ready.** (adopted 16 December 2026: the classics' look and habits on a base that uses the newest chips when they are there, and works fine without them; advanced hardware plan: [docs/FUTURE-READY.md](docs/FUTURE-READY.md))
- **The best of open source, with new ideas.** / *Sve najbolje od otvorenog softvera, sa novim idejama.* Short: *Open engine, Neo heart.* / *Otvoren motor, Neo srce.* (adopted 23 December 2026: we ship the best free programs with the Neo face, the Neo connections and new ideas, and send fixes back; [docs/FLOSS-APPS-PROPOSAL.md](docs/FLOSS-APPS-PROPOSAL.md))

### Three lines for promotion

Adopted by the owner on 17 December 2026. They go together, in this order, in posts, the brochure, the videos and the demo pages; the motto stays the line under the title.

| # | Theme | English | Srpski |
| --- | --- | --- | --- |
| 1 | The look | **Retro look, local brain.** | **Retro izgled, lokalni mozak.** |
| 2 | The assistant | **Your assistant runs on your PC. Offline.** | **Asistent radi na tvom računaru. Offline.** |
| 3 | The whole picture | **Retro but future ready.** (the motto, above) | **Retro, ali spreman za budućnost.** |

- *Local brain* means the Brain ([docs/BRAIN.md](docs/BRAIN.md)): it learns on your computer and sends nothing off the device.
- *Your assistant* is the Neo Assistant, an open model that runs offline on your PC. It is planned for version 1.2, so until then the line is used with "coming in 1.2". There is no cloud AI from any company in the product.

### Three ways to do things

Adopted by the owner on 18 December 2026, next to the three lines above (they stay as they are).

| | English | Srpski |
| --- | --- | --- |
| Slogan | **3 ways to do things.** | **3 načina za svaki posao.** |
| Full statement | **3 ways to do things: with graphics, with DOS commands, and in the BASIC programming language.** | **3 načina za svaki posao: grafikom, DOS komandama i u programskom jeziku BASIC.** |
| Joke (promo plan only, not the name or the logo) | *More ways to compute a cat, instead of skinning it.* | *Više je puteva do cilja.* |

- The three ways are **Neo DOS, the desktop (GUI) and Neo BASIC**. The rule (the owner, 18 December 2026): everything in the system can be reached from all three, and every new capability of the OS is added to all three.

The jokes inside the system, its lines for the day, haiku, Silly mode and the name for your computer are in [docs/EASTER-EGGS.md](docs/EASTER-EGGS.md).

### An OS that grows with you

Adopted by the owner on 18 December 2026, next to the three lines for promotion and the three ways to do things (they stay as they are).

| | English | Srpski |
| --- | --- | --- |
| Slogan | **An OS that grows with you.** | **OS koji raste sa tobom.** |

- It grows with **you**: the kid, normal and pro profiles (version 1.1), each with its own settings and documents; the Brain learns your habits on your computer ([docs/BRAIN.md](docs/BRAIN.md)); programs get new modes instead of being swapped for new apps.
- It grows with **your computer**: the same system from a Raspberry Pi 5 or an older PC to a workstation, using newer hardware when it is there (*Retro but future ready*).

### Easy on top, power underneath

Adopted by the owner on 23 December 2026 as a rule for every feature from now on (*"Ease of use, power is beneath."*).

| | English | Srpski |
| --- | --- | --- |
| Slogan | **Easy on top, power underneath.** | **Lako na vrhu, snaga ispod.** |
| Longer | **Easy for everyone at first sight. All the power one click deeper.** | **Lako za svakoga na prvi pogled. Sva snaga klik dublje.** |

- **On top**: every feature has one simple way in: three looks to pick from, one *Fix my computer* button, one search box, backup that is on by itself, one quiet hint from the Brain, games and videos that start at once, three to five choices on a Prefs page.
- **Underneath**, on the same data: Theme Central, First Aid, search filters and Smart drawers, every backup setting, every Brain rule readable and editable, NeoFilm Pro, *Show expert options*, every setting as an `ENVARC:` text file, Neo DOS and Neo BASIC.
- Nothing is converted or lost when you go deeper and come back. Steps 1211 to 1217 in [docs/ROADMAP-1.0.md](docs/ROADMAP-1.0.md#versions-10-and-11-easy-on-top-power-underneath-steps-1211-to-1217); how help and tutorials show it: [docs/HELP.md](docs/HELP.md#easy-on-top-power-underneath).

## Accessibility: Neo adapts to you

**Large letters, strong contrast, one switch.** Overview, honest comparison and promo lines: **[docs/ACCESSIBILITY.md](docs/ACCESSIBILITY.md)**.

| Today (coded) | First in the next round | Then |
|---|---|---|
| `ACCESS LARGE ON` makes everything large, OFF brings your settings back; high contrast, desk 100 to 300 %, pointer 1x to 3x, sticky keys, captions, larger Neo DOS text | large text and contrast in every program (1500), **white on black** (1501), **black pointer with a white edge** (1502), magnifier Win+plus (1503) | screen reader Orca, slow and mouse keys, mouse settings, colour-blind palettes, on-screen keyboard, test with real users (1.0); Braille (1.1) |

Where Neo is ahead: one switch for all of it and back; the same in the desk, Neo DOS and (after 1501) the start menu; three ways for every option; runs on older PCs; no account, no cloud.

## The Browser

The program people open most gets its own overview: **[docs/BROWSER.md](docs/BROWSER.md)**. Slogans: *End of Web Wars* · *Calm browsing, your rules.*

| Version | What the Browser gets |
|---|---|
| 1.0 | WebKit with a second engine per tab when a page fails; privacy on from day one (Shield per site, cookie banners, clean links, HTTPS only, Forget site); vertical tabs, split view, Speed Dial, Win+K, Reader with Read aloud, page in Cyrillic or Latin (steps 251, 700-703) |
| 1.1 | Fingerprint protection, Tor window, containers, sync only between your own PCs, WireGuard VPN, defence against pop-ups and phishing, download Quarantine; side panel, Peek, video pop-out (steps 704-707) |
| 1.2 | Three engines: WebKit, then Gecko, then Chromium as the last fallback; *Hide AI boxes on pages*; Ask Neo searches with links to sources when you allow it (step 671) |

Search without AI answers by default (Mojeek, DuckDuckGo NoAI, SearXNG), never Google by default, no company AI in the Browser.

## Fair limits

Where Neo cannot win in 1.0, said plainly, and how free software makes each limit smaller. **What is known not to work today, and what can never work: [docs/WHAT-DOES-NOT-WORK.md](docs/WHAT-DOES-NOT-WORK.md).** The free paths for each limit: [docs/FAIR-LIMITS.md](docs/FAIR-LIMITS.md); reports from the system, the list and the fix priority are steps 1761 to 1783.

| Limit in 1.0 | What makes it smaller |
| --- | --- |
| Number of programs | Linux box with Flatpak, Wine for Windows programs, Android room (1.1), web programs in Voyager, *Instead of* page |
| Games with anti-cheat | Proton through Steam (1.2), open online games; Windows on a second disk for games whose makers block Linux |
| Newest hardware on day one | Linux driver domain, Mesa and Vulkan, firmware updates, a safe basic screen |
| A browser equal to Chrome | WebKit with a second engine per tab, Firefox from the Linux box; Chromium only as the last resort |

> **Fair limits.** Neo is a young system, and much of 1.0 is still planned; what does not work today is listed first, in [What does not work](docs/WHAT-DOES-NOT-WORK.md). In 1.0 the Linux box is planned to run free Linux programs, but not every Windows program will run. Games whose makers block Linux anti-cheat need Windows, which Neo's boot menu starts with one key. The newest hardware can need an update before it works fully. Voyager is planned on WebKit, with a second engine for the sites that need one. Every program and device is planned to carry a label: Works, Works with a note, Does not work or Not checked.

## System videos

Two short videos of the system itself, and both use real screenshots from QEMU. The first shows BIOS and UEFI boot, the first window, Neo DOS, keyboard layouts and what is planned for 1.0. The second shows what is new: Dijana on the Bar, her tip after an error and her good night at shutdown, the Meter tile, and the work under the hood (no flicker, USB behind hubs, USB and PCI in Neo DOS). No concept hardware appears in either.

| | English | Srpski |
| --- | --- | --- |
| Neo Boing Platinum OS: the system (1:16, 720p) | [NBPOS-system-en.mp4](docs/video/en/NBPOS-system-en.mp4) | [NBPOS-sistem-sr.mp4](docs/video/sr/NBPOS-sistem-sr.mp4) |
| What's new in the system (0:46, 720p) | [NBPOS-whats-new-en.mp4](docs/video/en/NBPOS-whats-new-en.mp4) | [NBPOS-sta-je-novo-sr.mp4](docs/video/sr/NBPOS-sta-je-novo-sr.mp4) |

The concept computer has its own video, in the concept section at the end of this page. [docs/VIDEOS.md](docs/VIDEOS.md) lists every video and says which side each one belongs to.

## System documents

| Document | English | Srpski |
| --- | --- | --- |
| Neo Boing Platinum OS 1.0: specification and development plan (its hardware chapters are concept hardware) | [PDF](docs/pdf/en/Neo-Boing-Platinum-OS-1.0-specification.pdf) · [web](docs/html/en/neoos-1-0-specification.html) | [PDF](docs/pdf/sr/Neo-Boing-Platinum-OS-1.0-specifikacija.pdf) · [web](docs/html/sr/neoos-1-0.html) |
| What else Neo can do | [PDF](docs/pdf/en/Neo-what-else-it-can-do.pdf) | [PDF](docs/pdf/sr/Neo-sta-jos-ume.pdf) |
| Fed up? (what the system removes from everyday computing) | [PDF](docs/pdf/en/Neo-fed-up.pdf) | [PDF](docs/pdf/sr/Neo-dosadilo-vam-je.pdf) |

The specification is a working draft. Every figure in it is an engineering estimate, not a measurement.

## Architecture in one table

| Layer | What it is |
| --- | --- |
| Apps and games | File manager, browser, office, Arcade (MAME, DOSBox, ScummVM, RetroArch), programs from the Treasury catalogue, Linux programs in the Linux box |
| Neo Kit and Lux | One windowing toolkit, themes, Datatypes, a scripting port in every app |
| System services | Exec-N (message ports), Dispatcher, Chronos (snapshots), Renewal (A/B updates), Lock (privacy), Time Traveller (backups), Find |
| Drivers | Native drivers in Rust; Linux driver code only inside isolated components |
| Fortress | seL4-class microkernel that hands out memory, CPU time and capabilities |
| Boot and Safe | Boot loader (GRUB or UEFI today), signed A/B system image, keys |

Design rules: responsiveness before throughput; one system, one API, one look; every app scriptable; small and understandable, with a size and memory budget for every system app. The system is written in Rust.

The desktop look, *Neo Silver*, follows classic Mac OS with the best of BeOS, Haiku, MorphOS and the Amiga. Every name, icon and drawing is the project's own. Serbian (Latin and Cyrillic) and English (UK and US) are the first languages, and a localisation kit makes adding any other language easy.

## Write, send, talk

> *Write it once. Send it as mail, a PDF, an e-book, or as a live file to a friend.*

**Quill** writes in plain text, Markdown or HTML, one button apart, and exports to HTML, PDF and EPUB. **Letter** sends the same document as a real HTML mail with its pictures, and **Talk** sends it to another Neo user on the network, with no account, as a live file you both edit. Inspired by Dreamweaver, MetalWeb and RocketCake, by YAM on the Amiga and Iris on MorphOS, and by WookieChat. Plan and coding steps: [docs/WRITE-SEND-TALK.md](docs/WRITE-SEND-TALK.md).

**Map** keeps the whole country on your disk: routes on foot, by bike and by car with the network off, and any address you write in Quill, Letter or Talk is a place one click away. Inspired by OpenStreetMap, Organic Maps and the Amiga datatypes: [docs/MAP.md](docs/MAP.md). And the Bar shows, quietly, how warm the computer is; a click shows which task is doing it ([docs/TASKS.md](docs/TASKS.md)).

**From MorphOS**, seven small joys: mount an ISO by right-click, a breadcrumb bar in Cabinet Pro, menus on the window gadgets, a clipboard history on the Bar, Amiga emulation in a window, a one-step Amiga wizard in Arcade, and a whole disk as one file for backups ([docs/MORPHOS.md](docs/MORPHOS.md)).

**From Atari: power for the people.** Next to the GEM, MiNT and Press Desk looks: *Run with parameters*, a function key per program, a live iconified window, an open drag and drop protocol, an Arcade Atari box with the free EmuTOS, a Calamus-style Page mode in Quill with a Print room, and MIDI from the first minute. From p.OS, Amithlon and Amiga Anywhere: tidy-up after a program, a classic session straight from the boot menu, and small Neo Anywhere programs in WebAssembly ([docs/ATARI.md](docs/ATARI.md), [docs/MORPHOS.md](docs/MORPHOS.md)).

**One look, one kit:** every Neo program uses the same gadgets, icons, notifications and one theme file, as MUI and MagicWB did for the Amiga ([docs/LOOK-AND-KIT.md](docs/LOOK-AND-KIT.md)). **From the stick to the disk:** a graphical Installer that draws your disks, never touches Windows, tells you its whole plan in plain sentences and can undo it, plus a hardware check that offers the right drivers with their source and licence ([docs/INSTALLER.md](docs/INSTALLER.md)). There is no installer yet; this is the plan.

**Deeper still:** hold Esc at the start for a boot menu with *Start as last time it worked*; see and edit the whole start of the system in the Startup Editor, with the seconds each line costs; glue windows together with Stack & Tile; let one script drive every open program, as ARexx did; print to any network printer with no driver; mount a Raspberry Pi as a disk named `PI:` ([docs/ADVANCED.md](docs/ADVANCED.md)). Plan, not yet coded; AxRT is for 2.0.

**Neo DOS grows up:** full AmigaDOS `ASSIGN` (`ADD`, `DEFER`, `PATH`), `COMMAND ?` templates, `#?` patterns, `ASK` with `IF WARN`, `CHARSETCONVERT` for old Serbian code pages, and from MorphOS `MOUNT SSH:`, `MIRROR`, `AUTOMATE`, `NTP`, `PING` and `TRACE` ([docs/NEO-DOS.md](docs/NEO-DOS.md)). The hidden commands are all in the **Hidden Treasure** ([docs/EASTER-EGGS.md](docs/EASTER-EGGS.md)).

**More in each program, not more programs:** one Browser with two web engines, Arcade that picks ScummVM or FinalBurn Neo by itself, a pixel art mode in NeoPhoto, a Production button in Gramophone, a Cleaning tab in Caretaker, tables in DreamCatcher and *Lock this folder* in Lock ([docs/MORE-IN-EACH.md](docs/MORE-IN-EACH.md)).

**Neo BASIC grows, and a QL look:** the best of Sinclair QL SuperBASIC with Toolkit II, the ZX Spectrum Next's NextBASIC and the MEGA65's BASIC 65 go into Neo BASIC: named procedures and loops, `WHEN ERRor`, Toolkit II files and tasks, sprites, `PLAY`, a split editor and a freeze key. The optional **ICE Look** theme brings the QL's paper and ink colours and square windows, and the **SymbOS Look** a compact Windows 95 style desk after SymbOS on the Amstrad CPC; try both in the [themes demo](docs/html/en/demo/neo-themes.html) ([docs/NEO-BASIC.md](docs/NEO-BASIC.md), [docs/THEMES.md](docs/THEMES.md)). From **OS-9** (Microware, 1979): modules checked before they load, shared modules, named shared data and task groups ([docs/ADVANCED.md](docs/ADVANCED.md), steps 270 to 273).

**Neo BASIC in the Hollywood style, and visual coding:** ideas from Hollywood, the Amiga multimedia language (Airsoft Softwair, 2002): pictures and sounds as named objects, layers that redraw themselves, transitions in one word, events instead of busy loops, one file to ship and a program that can never crash the system. The same program can also be built as blocks, a flowchart or a stage, and a DreamCatcher mind map becomes a Neo BASIC program and back ([docs/NEO-BASIC.md](docs/NEO-BASIC.md), sections 9 to 11; steps 510 to 518).

**Six more looks:** a MorphOS **Ambient** look, the classic Amiga **Workbench** (with an AROS variant), **AmigaOS 4** with Reaction gadgets, the black and gold **Gold Cabinet** after the Neo Geo, a light **GEOS** look for small computers, and an advanced **Spectrum** look with 15 colours, attribute cells, the 128 menu and a Spectrum Next mode. Each is one theme file, every one credited ([docs/THEMES.md](docs/THEMES.md), steps 304 to 309).

**Nine more looks for Windows, Linux and Atari users:** **Grey Office** after Windows NT 4.0 and 2000, **Glass** with Vista and 7 elements, a lower-priority **Retro Window** for 3.1 to ME fans, **Clear Grey** after MATE, **Soft Dock** after Zorin OS and Ubuntu, **Frost** after Deepin, the Atari **GEM Look** and **MiNT Look**, and **Press Desk** for DTP after Calamus. Each is one theme file, every one credited ([docs/THEMES.md](docs/THEMES.md), steps 316 to 324).

**Console looks and Arcade skins, with respect:** **Lilac Pad** after the Super Nintendo, **Turbo Black** after the Sega Master System and Mega Drive (8-bit and 16-bit modes) and **Night Cat** after the Atari Jaguar join **Gold Cabinet** (Neo Geo). The Arcade Hall gets its own skins, chosen apart from the system theme, also **Silver Remote** (CDTV) and **Blue Disc** (CD32), and the whole system learns to know console games. Only palette, layout and feel are taken, with Neo names and no logos, fonts or sounds; there is no PlayStation look ([docs/THEMES.md](docs/THEMES.md), [docs/GAMES.md](docs/GAMES.md), steps 376 to 381).

**Retrofuture: Brass Works and Anarcho (optional looks):** a steampunk look in brass, copper and wood with pressure-gauge progress bars and a brass Time Traveller, and a red and black cyberpunk look with stencil titles and zine backdrops. Both put sharing between people up front: **Pass it on** (LocalSend, three-word codes after Magic Wormhole, Syncthing folders, metadata removed first), **the Library** in Reader (The Anarchist Library, Project Gutenberg, Standard Ebooks, Wikisource EN and SR; links and catalogues only), **Strongroom** (an encrypted folder), **Beehive** (exchange over Bluetooth and Wi-Fi Direct with no internet) and **Station** (a local community stream). Every theme can now give skins to the system programs and one visualisation of its own to Gramophone. No Tor, no dark web, no Anarchist Cookbook. Slogans: *Retrograde to the Future* · *Upgraded Nostalgia*, also shown while the system starts. Every theme gets the whole **theme kit** (skins, a visualisation, pointer, sounds, Dijana's costume…), and Neo DOS gains classic anarchist eggs (`BAKUNIN`, `MAKHNO`, `KROPOTKIN`…). See [docs/RETROFUTURE.md](docs/RETROFUTURE.md) and [docs/THEME-KIT.md](docs/THEME-KIT.md).

**Osternostalgie, to the stars!** An optional look after the computers of Eastern Europe (Robotron, the U880 Z80 clone, KC 85), Sputnik and Carl Zeiss planetarium optics: crayon space posters, Neo DOS in KC mode, a *five-year plan* progress bar and **Comrade Robi**, who answers *"Yes, comrade!"*. A retro look, not a political message ([docs/OSTERNOSTALGIE.md](docs/OSTERNOSTALGIE.md), steps 412 to 418, low priority).

**Yugonostalgia, self-managed, and it works!** An optional look after the Yugoslav home computers (Galaksija, Lola 8, TIM-011, Pecom, Orao) and everyday life of the 1980s: veneer windows, Neo DOS in Galaksija mode, a small car you push to start, the self-management progress bar, the TV test card and a **non-aligned window** that snaps to the middle, with every language of the former Yugoslavia up front. Warm memory, not a political message ([docs/YUGONOSTALGIA.md](docs/YUGONOSTALGIA.md), steps 580 to 586, low priority).

**Graphics, older PCs and disks:** **Neo RTG**, one graphics layer over every card after Amiga RTG (CyberGraphX, Picasso96), reads what the card and monitor can do, keeps 800 x 600, 1024 x 768 and 1920 x 1080 as fallbacks, picks the highest refresh, and lets the Efficient, Pro and HDR profiles grey out what the card cannot do. *Scales to GPU abilities, gives always best brighter sharpest display.* **Neo for Retro PC** brings the system to early x86_64, Core 2 and older ARM boards. The **native Neo file system** has no swap, little fragmentation, a journal and a dynamic disk cache, keeps the system part protected and your part first; NBPOS reads and writes FAT32, exFAT, ext3/4, NTFS and Amiga OFS/FFS and SFS, and a new file system is one module ([docs/GRAPHICS.md](docs/GRAPHICS.md), [docs/FILESYSTEM.md](docs/FILESYSTEM.md), steps 333 to 344).

**Your part of the computer, kept better:** the system is a signed read-only layer, so what is really yours is your documents and your settings. Every program now keeps its settings in its own `ENV:` folder with ten versions back, Time Traveller backs them up first and an update never touches them (after AmigaOS `ENV:`/`ENVARC:` and NixOS generations). Also new in the plan: `>NIL:`, `PIPE:`, `TCP:` and `SPEAK` in Neo DOS, Renewal with one *Update* button after MorphOS Grunch, AutoTune for your processor, screen savers from the Hidden Treasure, a news widget with an offline queue, ICE Look rules in the dark and high-contrast themes, and the Potjera combat racer ([docs/ADVANCED.md](docs/ADVANCED.md), [docs/NEO-DOS.md](docs/NEO-DOS.md), steps 274 to 285).

**Time Traveller, easy keeping of your data, a trip through time:** backup and restore drawn as our own retro-futuristic car that drives into the future while it backs up and turns into a Victorian time machine (after H. G. Wells, 1895) when it restores. The name was DeLorean in the plan; it is not used because it is a protected mark. One file that any system can open holds your settings, documents and Desk, never the system; restoring shows the date and a preview of the past, asks twice and keeps a return ticket. Help grows too: one search for the whole OS, a first-start tutorial and *If you are coming from…* pages for Windows, Mac, Linux, Amiga and the 8-bit classics; a pointer you always see, in three sizes; a quick language switch by the clock. Plan: steps 361 to 374 ([docs/BACKUP.md](docs/BACKUP.md), [docs/HELP.md](docs/HELP.md)).

**Roots, a Rasta and Reggae look (optional):** red, gold and green stripes on vinyl black, a turntable in Gramophone, Dijana in sunglasses, the *Dub waves* screen saver and the Neo DOS eggs `ONELOVE`, `ROOTS`, `DUB`, `SKANK` and `IRIE`. Never the default. The sounds are ours and the owner's own; the Legalize theme is an 18+ corner with a link to the compilation, adult accounts only ([docs/RASTA-THEME.md](docs/RASTA-THEME.md), steps 382 to 388).

## Learning with Neo

> ***The OS you learn with by making things.***

Help that teaches while you work, a short Help page in every program and a written manual (1.0), full manuals (1.1) and interactive tutorials inside programs (1.2). Learning together needs no account and no cloud: **Talk**, **DreamCatcher** boards, **Quill Together** and **SchoolDesk** work on the home or school network, so children's work stays in the room. Already in the system (December 2026): Help for the whole system with *Did not help*, F1 in programs, the first-start tour, Quill with export to HTML, EPUB and PDF, a larger screen and the reader line. The plan, by version, with the video script and how the chat, cooperative work and file sharing fit in: [docs/LEARNING.md](docs/LEARNING.md). Not coded yet where it says *Plan*.

## The Brain

> ***Learns with you, not for you.***

The **Brain** remembers and connects your projects, people, files and what you already know, on your own computer, with no account and no cloud. It shows you how down to the click, does a job only after you confirm its plan, and teaches with a help ladder (hint, explanation, example, solution) instead of handing out answers. *What I know about you* shows everything it remembers, with **Forget this** on each item. Memory and rules come in 1.1 with no AI model; free speech in 1.2 only through the Neo Assistant, an open model on your own computer. No model from a company's cloud is built in. Plan: [docs/BRAIN.md](docs/BRAIN.md).

## Plans and feature lists

| Page | What it covers |
| --- | --- |
| [docs/FEATURES.md](docs/FEATURES.md) | Everything the system does or plans, tagged [done], [next], [1.0], [1.1], [1.2], [1.3], [later] or [concept] |
| [docs/STATUS.md](docs/STATUS.md) | Milestones and progress |
| [docs/ROADMAP-1.0.md](docs/ROADMAP-1.0.md), [docs/ROADMAP-1.3.md](docs/ROADMAP-1.3.md) | Every step in order of priority for 1.0, 1.1 and 1.2, and the 1.3 plan; next free step number **1344** (24 December 2026) |
| [docs/ADDITIONS-MAPPING.md](docs/ADDITIONS-MAPPING.md) | New on 23 December 2026: which documented features had a step and which did not; they now have steps **1001 to 1039** and **1059 to 1065** (BeOS and RISC OS ideas), and four number clashes moved to **1040 to 1058** (Retrofuture, Neo ASIO, the theme kit, Intelligent Crunch) |
| [docs/WHAT-DOES-NOT-WORK.md](docs/WHAT-DOES-NOT-WORK.md) | What does not work today, what can never work and why, what waits for upstream, how to report; 31 December 2026 |
| [docs/FAIR-LIMITS.md](docs/FAIR-LIMITS.md) | Fair limits of 1.0 (programs, anti-cheat games, newest hardware, browser), the free paths that make them smaller, five honest labels, promo text; steps 1761 to 1783, 31 December 2026 |
| [docs/BROWSER.md](docs/BROWSER.md) | The Browser in 1.0, 1.1 and 1.2 on one page: engines, search without AI, privacy, slogans, video script; added 12 December 2026 |
| [docs/FUTURE-READY.md](docs/FUTURE-READY.md) | *Retro but future ready*: the motto, and advanced hardware (3D GUI, local Neural API, the Brain on a quiet chip, system offload, instructions per job) with the rule that everything works without it; steps 832 to 840 (in the roadmap); added 16 December 2026 |
| [docs/GAMES.md](docs/GAMES.md) | Games in 1.0 and later: own games, Arcade (MAME, DOSBox, ScummVM, RetroArch) and open-source games through Flatpak |
| [docs/CREATIVE-APPS.md](docs/CREATIVE-APPS.md) | NeoFilm (Kdenlive), NeoPhoto (GIMP and Inkscape), Album (gThumb); NeoFilm for pro video work (FFV1 master, ProRes or DNxHR proxies, AV1 delivery, hardware encoding, *Convert to…* by right-click), added 29 November 2026 |
| [docs/MUSIC.md](docs/MUSIC.md) | HippoPlayer, qBittorrent, Hydrogen, a beatmaker, tracker exchange, the CD player, Sonic Weapon sound system |
| [docs/WIDGETS.md](docs/WIDGETS.md) | Widget mode for every program, the music widget, media keys and voice commands |
| [docs/APP-NAMES.md](docs/APP-NAMES.md) | Simple app names and what each program is based on |
| [docs/KIDS.md](docs/KIDS.md) | Neo Boing Platinum OS for children |
| [docs/RAD.md](docs/RAD.md) | RAD: in the base version |
| [docs/AMIGA.md](docs/AMIGA.md), [docs/CLASSIC-MAC.md](docs/CLASSIC-MAC.md), [docs/MORPHOS.md](docs/MORPHOS.md), [docs/ATARI.md](docs/ATARI.md), [docs/BEOS-HAIKU.md](docs/BEOS-HAIKU.md), [docs/RISC-OS.md](docs/RISC-OS.md), [docs/SYSTEM7-REFERENCE.md](docs/SYSTEM7-REFERENCE.md) | Ideas and software taken from other systems |
| [docs/RESIDENTS.md](docs/RESIDENTS.md), [docs/MASCOT.md](docs/MASCOT.md) | Residents: Dijana, plus Mangalica piglet, Cat and Chimpanzee to pick in the menu |
| [docs/DREAMCATCHER.md](docs/DREAMCATCHER.md), [docs/TOGETHER.md](docs/TOGETHER.md), [docs/EVERYDAY-APPS.md](docs/EVERYDAY-APPS.md), [docs/PLAN9.md](docs/PLAN9.md) | New on 28 November 2026: **DreamCatcher** ("Every idea has its place": mind map, notes, tasks), **Channel** (YouTube without adverts, FreeTube), Meeting (Jitsi), Broadcast (OBS), Decks (Mixxx), SchoolDesk, Weather, Collection, VideoCraft; **Smart Drop**; accessibility and Gen Z sections in [UNIQUE-FEATURES](docs/UNIQUE-FEATURES.md); homage to **Plan 9** (Neo Plumber, `p9fs`, namespaces); **School Bell**, a homage to the ZX Spectrum |
| [docs/MODERN-OS.md](docs/MODERN-OS.md) | New on 29 November 2026: **modern rivals** researched (FlowOS, HexOS, AnyVM, Friend OS and the "Anywhere OS", Redox, Theseus, Fuchsia, Qubes OS, NixOS) and what NBPOS takes: **Window to my Neo** (your desk in a browser), **Home Server** with Buddy Backup, **Guests** (other free systems in one click), **Guardian**, **Neo Recipe**, **Trust colours**, the **permission card**, live captions and head pointer; steps 355 to 360 |
| [docs/WRITE-SEND-TALK.md](docs/WRITE-SEND-TALK.md) | New on 28 November 2026: **write, send, talk**. Quill in three modes (plain text, Markdown, HTML) with export to HTML, PDF and EPUB; **Letter**, mail after YAM (Amiga) and Iris (MorphOS); **Talk**, chat and files on the local network with no account, after WookieChat; SchoolDesk on the school network |
| [docs/TASKS.md](docs/TASKS.md), [docs/MAP.md](docs/MAP.md) | New on 28 November 2026: a running program is a **task** (Caretaker, Neo DOS `TASKS`), **temperature** next to the clock on the Bar (after the BeOS Deskbar and the RISC OS iconbar), and **Map** with offline OpenStreetMap maps where every address in every program is a place |
| [docs/LOOK-AND-KIT.md](docs/LOOK-AND-KIT.md), [docs/INSTALLER.md](docs/INSTALLER.md) | New on 28 November 2026: Neo Kit gadget classes, icons, notifications and one theme file after MUI, MagicWB and Enhancer; the graphical Installer with partitions, and driver offers after a hardware check |
| [docs/ADVANCED.md](docs/ADVANCED.md) | New on 28 November 2026: eleven advanced features with credits (boot menu, Startup Editor, Stack & Tile, scripting bridge, network printing, union folders, network disk, Starter Pack, AxRT for 2.0) |
| [docs/NEO-DOS.md](docs/NEO-DOS.md), [docs/EASTER-EGGS.md](docs/EASTER-EGGS.md) | New on 28 November 2026: Neo DOS commands from AmigaDOS and MorphOS (steps 245 to 250); the Easter eggs page is now the Hidden Treasure, with every hidden command at a glance |
| [docs/MORE-IN-EACH.md](docs/MORE-IN-EACH.md) | New on 28 November 2026: the rule *grow a program before adding one*, with seven extensions of existing programs (steps 251 to 257) |
| [docs/NEO-BASIC.md](docs/NEO-BASIC.md), [docs/THEMES.md](docs/THEMES.md) | New on 29 November 2026: Neo BASIC with the best of SuperBASIC and Toolkit II, NextBASIC and BASIC 65 (56 items with credits), the themes with the new ICE Look and SymbOS Look (steps 258 to 269) |
| [docs/GRAPHICS.md](docs/GRAPHICS.md), [docs/FILESYSTEM.md](docs/FILESYSTEM.md) | New on 29 November 2026: Neo RTG graphics layer, Neo for Retro PC, the native Neo file system and handlers for other disks (steps 333 to 344) |
| [docs/HANDOFF.md](docs/HANDOFF.md), [docs/SCHEDULED-CODING.md](docs/SCHEDULED-CODING.md) | How to continue coding, and coding on a schedule on your own PC |

## Built on open source

Anything that already exists as a mature open project is used as the foundation; only what is new is written from scratch, and changes go back upstream. Candidates include Genode on seL4, Linux driver code in isolated components, Btrfs and EROFS, Mesa, Smithay, the Haiku Interface Kit, PipeWire, Flatpak, QEMU, LLVM and Rust.

**Giving back is a standard feature of the OS** (16 December 2026): whenever Neo extends a free program it ships, the work goes in one order: **Neo add-ons and services first** (GIMP and Inkscape in NeoPhoto, Kdenlive in NeoFilm: plug-ins, extensions, presets, palettes), **a patch upstream after**, **a fork only if upstream refuses**. Every change is on a public upstream list, and you see it in the system: Help › *Neo add-ons and upstream*, a tab in the Treasury, Neo DOS `UPSTREAM`. Serbian translations go back to the GNOME and KDE teams too. **Since 17 December 2026 Audacity is on the list as well** (Wave, Gramophone's Edit mode, step 867), and since then the upstream way is **general and automatic** for every Neo contribution. Where Neo has its own modified program, Neo offers only its own version, not the plain one (NeoPhoto, not plain GIMP; Wave, not plain Audacity), and says what is new and why it is easier. The docs keep one list of all Neo's FLOSS contributions: GIMP, Inkscape, Kdenlive, Audacity, AROS, disc tools, NetSurf and the Serbian translations ([docs/UPSTREAM.md](docs/UPSTREAM.md#our-floss-contributions-in-one-list-for-docs-and-promo)). *Built on free software, giving back.* Steps 787 (1.0) and 788 (1.1), [docs/UPSTREAM.md](docs/UPSTREAM.md).

## Community

| Where | What for | Link |
|---|---|---|
| Telegram group | news, devlog with every ISO, questions from testers (Serbian, with an English topic) | [t.me/neoboing](https://t.me/neoboing) |
| Reddit | r/neoboing, posts, screenshots, discussion | [r/neoboing](https://www.reddit.com/r/neoboing/) |
| Odysee | system videos and the NeoBoing playlist | [@RasVoja](https://odysee.com/@RasVoja:f) |
| GitHub | code, issues, pull requests | [RasVoja/Neo-OS-Beta-vibecoded](https://github.com/RasVoja/Neo-OS-Beta-vibecoded) |

These links and the channel logo go on every promo material (brochures, posters, demo pages, PDFs) and at the end of every system video. Avatar and banner pictures for these channels are in [assets/logo/social/](assets/logo/social/) (see [docs/LOGO.md](docs/LOGO.md#pictures-for-channels)).

## How to help

Start with [CONTRIBUTING.md](CONTRIBUTING.md): what you need, how to build and run the boot tests, and the rules a change must keep. [docs/STARTER-TASKS.md](docs/STARTER-TASKS.md) lists twelve starter tasks, each with its test, and each is also an issue. Questions, ideas and comments on the specification are welcome as issues too.

---

## Separately: the ideal computer concept (concept hardware)

> **Concept hardware. Not available, not needed.** Everything in this section is a vision of a future computer. None of it exists, and the system above does not depend on it.

In short: the **Neo 500, 2000 and 4000** and the **NeoPocket** handheld (concept hardware) are an idea of dedicated computers that would ship with Neo Boing Platinum OS, built around a fast ARM processor, an FPGA and the Neo chips. On them the preinstalled system would be **one feature among many**, not a requirement; the same system runs on any PC or ARM board. No model from a company's cloud is built in; the Neo Assistant (version 1.2) is an open model that runs on your own computer. See [docs/CONCEPT-COMPUTER.md](docs/CONCEPT-COMPUTER.md) for the rule that keeps the two apart.

| Concept document (concept hardware) | English | Srpski |
| --- | --- | --- |
| The Neo family of computers (overview) | [PDF](docs/pdf/en/Neo-overview.pdf) · [web](docs/html/en/neo-overview.html) | [PDF](docs/pdf/sr/Neo-pregled.pdf) · [web](docs/html/sr/neo-porodica.html) |
| Promo brochure | [PDF](docs/pdf/en/Neo-promo-brochure.pdf) · [web](docs/html/en/neo-promo-brochure.html) | [PDF](docs/pdf/sr/Neo-promo-brosura.pdf) · [web](docs/html/sr/neo-brosura.html) |
| Neo inside (technical book; the Crystal theme with DJ Nick is a concept, a possibility, not an agreement) | [PDF](docs/pdf/en/Neo-technical-book.pdf) · [web](docs/html/en/neo-technical-book.html) | [PDF](docs/pdf/sr/Neo-tehnicka-knjiga.pdf) · [web](docs/html/sr/neo-tehnicka-knjiga.html) |
| Neo identity | [web](docs/html/en/neo-identity.html) | [web](docs/html/sr/neo-identitet.html) |
| Video: the concept computer (0:55, 720p) | [video](docs/video/en/Neo-concept-computer-en.mp4) | [video](docs/video/sr/Neo-konceptni-racunar-sr.mp4) |
| Neo for everyone (device sizes from a handheld to the Neo 4000) | [demo](docs/html/en/demo/neo-for-everyone.html) | [demo](docs/html/sr/demo/neo-za-svakog.html) |

These documents were written before the system and the concept were separated, so they mix both. They will be split file by file in a later change; until then, whatever in them needs Neo hardware is concept hardware.

## Licence

Neo Boing Platinum OS is free software under the GNU General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).

Third-party code kept in the tree under its own licence: `user/vendor/nanomp3-core` (the MP3 decoder in Gramophone, a Rust port of minimp3 by Robert B. Langer, MIT or Apache-2.0); `user/vendor/opuscule` (the Opus decoder in Hi Fi Sound Box, a Rust port of libopus, MPL-2.0, with the BSD licence of Xiph.Org for the original); the fonts in `system/fonts/` (see `LICENCES.txt` there).
