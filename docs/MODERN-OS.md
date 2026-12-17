# Modern rivals: what NBPOS takes from today's systems

**English** · [Srpski](MODERN-OS.sr.md) · Research and plan, 29 November 2026

Most of NBPOS learns from the classics (AmigaOS, classic Mac, BeOS, RISC OS, Plan 9). This page looks the other way: at systems and projects that are new or still moving in 2026, and asks one question of each: *what does it do that would make the ideal OS better, and what should we not copy?* The owner asked about FlowOS, HexOS, AnyVM and "Anywhere OS"; we added the research systems that matter most for an "OS with a human face" (Redox, Theseus, Fuchsia, Qubes OS, NixOS, MINIX 3).

Everything taken from here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed. Coding steps **355 to 360** at the end. Every idea carries its *Inspired by* credit.

## At a glance

| System | What it is (2026) | The one idea worth taking | NBPOS step |
| --- | --- | --- | --- |
| **FlowOS** | A desktop that runs inside a web browser | Your desk reachable from any browser | 355 |
| **Friend OS** and the "Anywhere OS" idea | A browser "meta OS"; an OS you reach from anywhere | The same, but on *your* computer, never someone's cloud | 355 |
| **HexOS** | A friendly face on TrueNAS for home servers | Home server in a few clicks, backup to a friend | 356 |
| **AnyVM** | One command boots BSD, Haiku, Plan 9, Redox, RISC OS in QEMU | Other systems as guests, one click | 357 |
| **Redox OS**, **MINIX 3** | Rust microkernel OS; self-healing microkernel OS | Drivers that crash and come back without you noticing | 358 |
| **Theseus OS** | Research OS that swaps its parts while running | Update a system service without restarting | 358 |
| **NixOS** | The whole system described in one file | Your whole setup as one recipe you can take to a new PC | 358 |
| **Qubes OS** | Security by isolation, window borders coloured by trust | Window colour tells you how far to trust a program | 359 |
| **Fuchsia** | Google's capability-based OS | A plain-language permission card before the first run | 359 |
| **Android, macOS, Google research** | Live Caption, Switch Access, head pointer | Captions, switches and head mouse, all on the device | 360 |

## The systems

### FlowOS (web desktop, 2020s)
**What it is:** "the customizable webOS", an open-source desktop with windows, apps and a file system that runs inside a browser tab, built on WinBox (windows), BrowserFS (files) and the Ultraviolet web proxy. MIT licence, GitHub organisation Flow-Works, several maintainers over the years and a separate FlowOS Legacy line. It is a hobby project, not a full OS: there is no kernel under it, the browser is the kernel.

**What is good:** zero install. Anyone with a browser sees a desktop at once, on a school PC, a Chromebook or a phone.

**What NBPOS takes:** two things. (1) **Neo in a tab**: our HTML demos already show NBPOS in a browser; they grow into one *live* demo desk (WebAssembly build of Neo Kit drawing, real Neo DOS commands on a pretend disk) linked from the README, so a curious person tries NBPOS before downloading the ISO. (2) **Window to my Neo** (below, Friend OS).

**What we do not take:** the web proxy for getting around school filters. NBPOS is for schools, not against them.

*Inspired by: FlowOS (web desktop, 2020s).*

### Friend OS (Friend Software Labs, 2014; open source 2017) and the "Anywhere OS"
**What it is:** Friend OS is a "meta operating system": a server core (Friend Core, in C) and an HTML5 desktop (Friend Workspace) you open from any browser. Its last listed release is 1.2.8 (December 2021), so it is quiet now. "Anywhere OS" is not one product; Forrester (2022) used the phrase for an OS that is *cloud-hosted, reachable from another OS and instantly available anywhere*, with Windows 365 Cloud PC and ChromeOS Flex as examples.

**What is good:** your desk follows you. You are at a friend's house, at school or on a phone, and your own desk, files and programs are one link away.

**What NBPOS takes:** **Window to my Neo** (SR: *Prozor u moj Neo*). Settings › Sharing › *Reach this computer from a browser*. Your own NBPOS computer serves its desk to a browser (noVNC-style, over WebSocket and TLS), first on the home network only, later through your own relay or a WireGuard link, never through a Neo company server. Each device must be paired once with a code shown on the Neo screen; Lock shows who is connected; a ribbon on the real screen says "seen from: phone of Ana" while it lasts. Kids' room off by default.

**What we do not take:** the cloud. An "Anywhere OS" that lives in someone else's data centre is a rented computer; Neo stays yours, offline-first, and works with the network cable pulled. Friend OS also mixed in a blockchain token; nothing like that in Neo.

*Inspired by: Friend OS (Friend Software Labs, 2014/2017), FlowOS (web desktop, 2020s), Windows 365 Cloud PC (Microsoft, 2021), VNC (Olivetti and Oracle Research Lab, 1998), noVNC (2010).*

### HexOS (Eshtek, announced 2024)
**What it is:** a paid, friendly management layer on top of TrueNAS SCALE for home servers, the first "Powered by TrueNAS" partner (July 2024). Guided set-up of disks, one-click apps (Plex, Jellyfin), and in the November 2026 update a file explorer, folder encryption, CPU and memory charts, virtual machines from a URL and **Buddy Backup**: an encrypted copy of your data on a friend's HexOS box. Price US$199 lifetime in early access, US$299 after. Reviews in mid 2026 called it slow to deliver; the November 2026 update caught up.

**What is good:** a NAS for people who are not NAS people. You say *what* you want (photos safe, films on the TV), not *how* (RAID levels, datasets, ACLs).

**What NBPOS takes:** **Home Server** (SR: *Kućni server*), a mode of Settings and Cabinet, not a new program (the grow-a-program rule). Pick the disks, pick "keep two copies" or "keep it fast", tick *Photos*, *Films*, *Backups for this house*; NBPOS makes a mirrored pool (btrfs RAID1 or ZFS mirror where the licence and kernel allow), shared folders (`NAS:` on every other Neo in the house, through `p9fs` and SMB for Windows and Mac), Jellyfin for the TV, and Time Traveller backups of the other PCs. **Buddy Backup** is Time Traveller's new target: an encrypted copy (restic-style, the key never leaves you) to a friend's NBPOS over Syncthing or the Window link, both sides choosing how much space to lend.

**What we do not take:** an online account to reach your own files at home. HexOS's local access still went through its online identity in 2026; in NBPOS the home server works with the internet off, forever, and is free.

*Inspired by: HexOS (Eshtek, 2024), TrueNAS SCALE (iXsystems, 2022), CrashPlan peer-to-peer backup to friends (Code42, 2007), Syncthing (2013), restic (2015).*

### AnyVM (anyvm-org, 2020s)
**What it is:** "Run any VM anywhere": one Python file that downloads a ready cloud image and boots it in QEMU on Linux, macOS or Windows. FreeBSD, OpenBSD, NetBSD, illumos, Haiku, the Hurd, Plan 9, ReactOS, RISC OS, Redox and many Linux systems. It gives a web VNC on `localhost:6080`, shares a folder into the guest (rsync, sshfs, NFS, 9p and others) and runs a command inside the guest after `--`. MIT licence.

**What is good:** a museum of operating systems, each one line away. Perfect for an OS that loves its ancestors.

**What NBPOS takes:** **Guests** (SR: *Gosti*), a mode of the Linux box (the place where NBPOS already runs Linux programs), not a new program. A shelf of free systems with their logos: Haiku, AROS, FreeDOS, Plan 9 (9front), Redox, RISC OS Direct where its licence allows, ReactOS, a BSD. One click downloads a checked image (signed list in Treasury, checksums shown), starts it under KVM in a Neo window, and binds `GUEST:` in Cabinet to its shared folder over 9P, which `p9fs` already speaks. Neo DOS gets `GUEST HAIKU`, `GUEST LIST` and `GUEST REDOX RUN "uname -a"`. The Classics page (Amiga, Mac, BeOS, RISC OS fans) links straight to it; the Kids' room shows it as a "computer museum".

**What we do not take:** proprietary images (old Mac OS ROMs, Kickstart, Windows). Neo offers only what is free to give; users who own a licence can add their own image by drag and drop.

*Inspired by: AnyVM (anyvm-org, 2020s), QEMU (Fabrice Bellard, 2003), GNOME Boxes (2011), UTM gallery (macOS and iOS, 2019).*

### Redox OS (2015) and MINIX 3 (2005): drivers that come back
**What it is:** Redox is a Unix-like microkernel OS written in Rust, MIT licence, moving fast in 2026: it compiled Rust and Cargo on itself (January), got Vulkan and Node.js (February), better real-hardware support (April), a GTK3 back end and fractional scaling for its Orbital desktop (June), an io_uring-like API and NUMA (August). Its drivers run as ordinary user programs and every resource has a URL-like *scheme* (`file:`, `tcp:`, `disk:`), very close to Amiga device names. MINIX 3 (Andrew Tanenbaum's group, 2005) added the *reincarnation server*: when a driver crashes, it is restarted and the system carries on.

**What is good:** a broken driver is a hiccup, not a crash.

**What NBPOS takes:** Fortress already runs drivers outside the kernel (Rust services on seL4, Genode later). Step 358 adds the **Guardian** (SR: *Čuvar*): it watches every driver and service, restarts a crashed one within a second, replays the open requests it can, and says so in plain words in the Bar ("The sound driver stumbled and is back"). Three crashes in a minute and it stops, keeps the old version and offers to send a report. Redox's schemes confirm the Neo DOS device names we already have (`NET:`, `ENV:`, `CD0:`); no change needed, only the credit.

*Inspired by: MINIX 3 reincarnation server (Vrije Universiteit Amsterdam, 2005), Redox OS (2015), Erlang/OTP supervisors (Ericsson, 1998).*

### Theseus OS (Rice and Yale, 2020)
**What it is:** a research OS in Rust (OSDI 2020) made of many tiny cells that can be replaced while the system runs ("live evolution"), keeping almost no state that crosses cell borders, so a part can be swapped or recovered without a reboot.

**What NBPOS takes:** **Swap without restart** inside Renewal, for Neo's own services: a new version of the network service, Datatypes or the Bar is loaded beside the old one, the open ports move over, and the old one leaves. A full restart is needed only for the Fortress kernel itself. Renewal's *What is new* says which updates were swapped live.

*Inspired by: Theseus OS (Kevin Boos and Lin Zhong, Rice University and Yale, OSDI 2020), Erlang hot code loading (Ericsson, 1990s), Linux livepatch (2015).*

### NixOS (Eelco Dolstra, Nix 2003, NixOS 2006)
**What it is:** the whole system, packages and settings, written as one file; build it again anywhere and you get the same system. Every change is a new *generation* you can boot back into (we already credit this for `ENV:` versions).

**What NBPOS takes:** **Neo Recipe** (SR: *Recept*), without the programming language. Settings › *Take my Neo with me* writes one readable text file: installed programs from Treasury, theme, Bar, `ENVARC:` settings, Home Server shares, Guests. On a new PC the installer (or `RECIPE APPLY` in Neo DOS) reads it, shows the plan in sentences like the installer already does, and builds the same Neo. Documents travel with Time Traveller, not in the recipe.

More from NixOS (17 December 2026): packages by group, Treasury as a shelf, generations of programs, *Try it*, steps 878 to 884, [NIXOS.md](NIXOS.md).

*Inspired by: NixOS (Eelco Dolstra, 2003/2006), Fedora Kickstart (Red Hat, 1999), Apple Migration Assistant (2003).*

### Qubes OS (Invisible Things Lab, 2012)
**What it is:** "a reasonably secure operating system": every task runs in its own lightweight virtual machine, and every window border has the colour of the domain it comes from (red for untrusted, green for banking, and so on), so a fake window cannot pretend to be a trusted one.

**What NBPOS takes:** a new UI model not seen in any retro OS: **Trust colours** (SR: *Boje poverenja*). A thin strip in the title bar, chosen by the system and impossible for a program to paint over: none for Neo's own programs, blue for Treasury programs, amber for programs from the Linux box or Flatpak, red for a downloaded program Neo does not know, violet for a Guest system or the Window to my Neo. The password and Lock dialogs are drawn only by the system and always carry the Neo mark, so a program cannot fake them. In themes like Workbench Look the colour is a small corner flag, so the look stays true.

*Inspired by: Qubes OS (Joanna Rutkowska, Invisible Things Lab, 2012), Windows UAC secure desktop (Microsoft, 2007).*

### Fuchsia (Google, public since 2016)
**What it is:** Google's capability-based OS on the Zircon microkernel, shipped on Nest Hub devices. Every component gets only the capabilities its manifest asks for and its parent routes to it; there is no global file system it can wander. Releases continue in 2026 (F30 in April, F31 in July).

**What NBPOS takes:** Fortress has the same base (seL4 capabilities, Genode routing), so the new part is the face of it: the **permission card**. Before a program's first run Lock turns its manifest into four plain lines with icons, for example *"Sees: your Pictures folder. Talks to: the internet. Hears: the microphone, only when you press. Never: your Mail."* Each line can be switched off; the program then gets an empty answer, not a crash. The card can be shown again from the program's Info window.

*Inspired by: Fuchsia component manifests and capability routing (Google, 2016 onward), Android runtime permissions (Google, 2015), Flatpak portals (2016).*

### Accessibility from today's phones and research
Accessibility is already a firm promise (steps 150 to 159: high contrast, keyboard-only, Orca, scaling, calm mode). Modern systems add three things a desktop OS rarely has built in, all possible offline:
- **Live captions everywhere**: any sound the computer plays (a video, a call in Meeting, Dijana) gets captions on screen, made on the device with whisper.cpp (MIT) or Vosk (Apache 2.0); Serbian and English first.
- **Switch Access**: one or two buttons (a big USB switch, a key, a gamepad button) scan through the screen row by row, for people who cannot use a mouse or keyboard.
- **Head pointer**: the webcam follows the head and moves the pointer; a smile, raised eyebrows or a held stop clicks; uses MediaPipe face landmarks (Apache 2.0), the picture never leaves the computer.

*Inspired by: Android Live Caption (Google, 2019), Android Switch Access (Google, 2014), macOS Head Pointer (Apple, 2019), Project Gameface (Google, 2023).*

## What we deliberately do not copy

- **The cloud as the computer** (Anywhere OS, Windows 365): NBPOS must work fully offline; remote access is to *your* machine.
- **An online account for local things** (HexOS local log-in): never, for anything on your own network.
- **Tokens, crypto, adverts** (Friend OS token): no.
- **Hidden complexity behind a pretty face**: when NBPOS hides details (Home Server, Recipe), the plan is always shown in sentences first, and the details are one *More* click away.

## Coding steps 355 to 360

| Step | What | Builds on | Estimate |
| --- | --- | --- | --- |
| 355 | **Window to my Neo**: desk served to a browser (WebSocket + TLS, pairing code, home network first, Lock list, "seen from" ribbon); **Neo in a tab** live demo desk (WebAssembly) in the README | Neo Kit drawing, Lock, Talk pairing | 2 person-months |
| 356 | **Home Server** mode in Settings and Cabinet: mirrored pool, shares as `NAS:`, Jellyfin, house backups; **Buddy Backup** as a Time Traveller target | Time Traveller, `p9fs`, SMB, Syncthing | 2 person-months |
| 357 | **Guests** in the Linux box: signed image shelf, KVM window, `GUEST:` over 9P, `GUEST` in Neo DOS, link from the Classics page and the Kids' museum | Linux box, `p9fs`, Treasury | 1.5 person-months |
| 358 | **Guardian** (restart crashed drivers and services, plain words in the Bar), **swap without restart** for Neo services in Renewal, **Neo Recipe** (`RECIPE SAVE`/`RECIPE APPLY`) | Fortress services, Renewal, installer plan | 2.5 person-months |
| 359 | **Trust colours** in every title bar and theme, system-only password and Lock dialogs, **permission card** before the first run | Lock, Fortress capabilities, themes | 1.5 person-months |
| 360 | **Live captions**, **Switch Access**, **head pointer**; help chapter; demo HTML page *Modern ideas* and video planned (rendered at the next milestone, per the render rule) | Accessibility steps 150 to 159 | 2 person-months |

About **11.5 person-months** in all. This is a planning addition; the specification's 5 350 person-month total is not changed until the next estimate review.

**Demo and video (planned, not yet rendered):** one HTML page *Modern ideas* (SR *Moderne ideje*) showing Trust colours on windows, the permission card, the Guests shelf and the Home Server set-up; one short video in Serbian and English once steps 355 to 360 have code.

## Sources (read 29 November 2026)

- FlowOS: [github.com/Flow-Works/FlowOS](https://github.com/Flow-Works/FlowOS)
- Friend OS: [Wikipedia](https://en.wikipedia.org/wiki/Friend_(operating_system))
- "Anywhere OS": [Forrester, The Anywhere Operating System (2022)](https://www.forrester.com/blogs/the-anywhere-operating-system/)
- HexOS: [TrueNAS, Powered by TrueNAS with HexOS (2024)](https://truenas.com/blog/powered-by-truenas-hexos), [NASCompares, mid-2026 update](https://nascompares.com/news/is-hexos-in-trouble-mid-2026-update/), [NASCompares, November 2026 update](https://nascompares.com/2026/11/16/hexos-gets-big-nas-software-updates-is-it-worth-299-yet/)
- AnyVM: [github.com/anyvm-org/anyvm](https://github.com/anyvm-org/anyvm)
- Redox OS: Phoronix monthly reports 2026 ([January](https://phoronix.com/news/redox-os-january-2026), [February](https://phoronix.com/news/redox-os-february), [April](https://phoronix.com/news/redox-os-april-2026), [June](https://www.phoronix.com/news/Redox-OS-June-2026), [August](https://phoronix.com/news/Redox-OS-August-2026))
- Theseus OS: [OSDI 2020 paper](https://usenix.org/conference/osdi20/presentation/boos), [Theseus book](https://www.theseus-os.com/Theseus/book/)
- Fuchsia: [release notes F30](https://fuchsia.dev/whats-new/release-notes/f30), [F31](https://fuchsia.dev/whats-new/release-notes/f31), [components](https://fuchsia.dev/fuchsia-src/get-started/learn/intro/components)
- Qubes OS, NixOS, MINIX 3 and the accessibility features: from their public documentation; years as commonly cited, to be checked again before the 1.0 credits page.
