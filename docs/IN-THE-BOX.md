# What is in the box: NBPOS against a basic install of Windows 11, macOS and Ubuntu

**English** · [Srpski](IN-THE-BOX.sr.md) · Added 12 December 2026

The owner asked for one table of **every tool that comes in the box** with NBPOS, set against what a **basic install** of the three big systems gives you on day one, before you download anything. This page grows out of [COMPARISON.md](COMPARISON.md), which scores the same systems in eight categories.

## How to read this page

- **Competitors, as checked on 12 December 2026:** Windows 11 version 25H2, macOS 27 Golden Gate, Ubuntu 26.04 LTS (Desktop). Only what comes with the system counts, not what you can download later.
- **Every competitor claim has a source** in square brackets, for example [W1]; the list is at the end. Claims with no official source we could read are marked ***to be checked***. **Do not use a *to be checked* line in promo** until someone confirms it on the vendor's own page.
- **NBPOS columns are a plan**, split by version: **1.0**, **1.1** and **1.2**. "Same" means the version keeps what the column to its left has. Today's NBPOS is an early build (first desk, Neo DOS, small tools, installer, tested in QEMU and on one real PC); see [STATUS.md](STATUS.md). Where something already works today, the cell says **(works today)**.
- No new roadmap steps come from this page. Step numbers point to [ROADMAP-1.0.md](ROADMAP-1.0.md) and [FEATURES.md](FEATURES.md).

## 1. Programs in the box

| Job | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Web browser | Voyager, the browser (WebKit, step 894), privacy, tabs that sleep, Cyrillic/Latin in one click (steps 700 to 703) | + Tor window, containers, defence at the door with Quarantine (704 to 707) | Three engines: WebKit, then Gecko, then Chromium | Microsoft Edge, Bing as default search [W7] | Safari [M1]; default search *to be checked* | Firefox *to be checked* (Ubuntu names Firefox among its apps, not as preinstalled [U3]) |
| Default search | Mojeek, no AI answers; DuckDuckGo NoAI one click away | Same | Same | Bing [W7] | *to be checked* | *to be checked* |
| Mail | Letter | Same | Same | Outlook (new) [W2]; old Mail and Calendar ended 31 Dec 2024 [W1] | Mail [M1] | Thunderbird in the full desktop set [U1] |
| Writing, spreadsheets, slides | Quill, Abacus, Canvas and Stage | + Quill reads and writes an ODT and DOCX subset; LibreOffice as an optional package (1.1 candidate list) | Same | Notepad [W2]; WordPad removed in 24H2 [W3]; Microsoft 365 Copilot app (MicrosoftOfficeHub) [W2] | Pages, Numbers, Keynote, TextEdit (some may need the App Store) [M1] | LibreOffice in the full desktop set [U1] |
| PDF and e-books | Reader (PDF, EPUB, comics) | Same | Same | *to be checked* | Preview, Books [M1] | Papers [U1] |
| Photos | Album (gThumb base) and NeoPhoto (GIMP, Inkscape) in the Linux box with a Neo look (723 to 727) | + native Neo look (728) | Same | Photos, Paint [W2] | Photos, Preview, Photo Booth, Image Playground [M1] | Image Viewer (Loupe) [U1] |
| Video editing | NeoFilm (Kdenlive base) | + native look (728) | Same | Clipchamp [W2] | iMovie (may need the App Store) [M1] | none found *to be checked* |
| Music and audio | Gramophone with tracker mode, Wave, Drums | Same | Same | Media Player, Sound Recorder [W2] | Music, GarageBand, Voice Memos [M1] | Rhythmbox in the full desktop set [U1] |
| Video player | Cinema (mpv) | Same | Same | Media Player [W2] | QuickTime Player, TV [M1] | Showtime in the full desktop set [U1] |
| Screen shot and recording | `GRAB`, `RECORD` **(works today)** | Same | Same | Snipping Tool (ScreenSketch) [W2] | Screenshot [M1] | *to be checked* |
| Backup | Time Traveller to your own disk, with preview before restore | Same | Same | Windows Backup (to OneDrive), File History, restore points [W4] | Time Machine *to be checked* (not in the app list, lives in Settings) | Déjà Dup in the full desktop set [U1] |
| Passwords | Keyring (KeePassXC format) | Same | Same | *to be checked* | Passwords [M1] | *to be checked* |
| Calendar, contacts, notes | Calendar; DreamCatcher (mind map, notes) | Same | Same | Outlook, To Do, Sticky Notes [W2] | Calendar, Contacts, Notes, Stickies, Reminders, Freeform [M1] | GNOME Calendar in the full desktop set [U1] |
| Maps | Map, offline (OpenStreetMap) | Same | Same | *to be checked* | Maps [M1] | *to be checked* |
| Translation | Open Translation by right-click, offline | Same | Same | *to be checked* | Systemwide translation; Serbian not in its list [M3] | *to be checked* |
| Assistant (AI) | none, by rule | none | The Brain (memory, no model, [BRAIN.md](BRAIN.md)); Ask Neo: an open model on your own computer, off until you turn it on (668 to 672) | Copilot app preinstalled [W2] | Apple Intelligence, Image Playground [M1]; Serbian not among its languages [M3] | *to be checked* |
| Calls and chat | Meeting (Jitsi), Talk on the local network without an account | Same | Same | Teams [W2] | FaceTime, Messages, Phone [M1] | *to be checked* |
| Games and retro | Arcade (MAME, DOSBox, ScummVM, RetroArch), School Bell, Open Games Pack in the Linux box | + native ports of open games (566 to 571) | Same | Solitaire Collection, Xbox app [W2] | Chess, Apple Games [M1] | *to be checked* |
| Learning to program | Neo BASIC, Neo DOS **(Neo DOS works today)** | + Application SDK | + assembly where it is measured to help (695) | Windows Terminal [W2] | Terminal, Script Editor, Automator, Shortcuts [M1] | Terminal (Ptyxis) [U1] |
| System monitor | Caretaker, Meter **(Meter works today)** | + Speed tab in Meter (662) | Same | Task Manager *to be checked* | Activity Monitor [M1] | Resources, Sysprof [U1] |

## 2. Privacy and safety on day one

| Point | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Online account to set up | never | never | never | Home and Pro for personal use need internet and a Microsoft account [W1] | *to be checked* | *to be checked* |
| Disk encryption | Strongroom (encrypted folder), Lock a folder (fscrypt) | + keys in the TPM chip, fingerprint, FIDO2 (641) | Same | Automatic device encryption is armed only after sign-in with a Microsoft or Entra account, not with a local account [W5] | Data on Apple silicon is encrypted automatically; FileVault adds a layer [M4] | TPM-backed full-disk encryption, optional at install [U1] |
| Firewall and outgoing traffic | Lock: per-program rights, log of outgoing traffic | + WireGuard VPN, off by default (706) | Same | *to be checked* | Built-in firewall; default state *to be checked* [M5] | ufw is initially disabled [U2] |
| Malware | Signed read-only system, permission card before first run | + Quarantine for downloads with ClamAV (707) | Same | *to be checked* | *to be checked* | *to be checked* |
| Usage data sent home | nothing in the background without your yes | Same | Same | *to be checked* | *to be checked* | Ubuntu Insights, opt-in [U1] |
| AI in the cloud | none | none | none; the assistant runs on your computer | Copilot preinstalled [W2] | Apple Intelligence [M1]; where it runs *to be checked* | none found *to be checked* |
| Removing what came preinstalled | every program can go | Same | Same | Policy to remove Store apps, Enterprise and Education 25H2 only [W2] | *to be checked* | *to be checked* |

## 3. Devices and hardware

| Point | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Processors | x86_64 (reference AMD Zen 2 and Intel 10th gen); ARM: Raspberry Pi 5 as target, **untested on real boards** | + tuned for high-end AMD, Intel and ARM (658 to 662) | Same | 64-bit, 2 cores, 1 GHz, 4 GB RAM, 64 GB disk, UEFI Secure Boot, TPM 2.0 [W1] | Only Apple silicon Macs are listed [M2] | x86_64 and an official generic ARM64 desktop ISO; Snapdragon X Elite first support; Raspberry Pi images [U1] |
| Older and newer hardware | modern PCs, USB 3, NVMe, SATA **(USB, NVMe and SATA work today)** | 2000 to 2027: USB 1 and 2, older graphics and network cards, FireWire, floppies, serial ports, Thunderbolt, laptops (635 to 654) | Same | See requirements [W1] | See list [M2] | *to be checked* |
| Network | LAN and Wi-Fi (625, first part coded) | + older wired and Wi-Fi cards (650, 651) | Same | *to be checked* | *to be checked* | Installer offers third-party Wi-Fi drivers [U1] |
| Printers and scanners | printers (*plan, steps to be confirmed*) | + scanners without drivers, eSCL and WSD (647) | Same | *to be checked* | Print Center, Image Capture [M1] | *to be checked* |
| Phone | phone files by cable and Bluetooth (729, plan) | + KDE Connect exchange (730) | Same | Phone Link *to be checked* | iPhone Mirroring, Phone [M1] | *to be checked* |
| VR and mixed reality | none | none | OpenXR through Monado (663 to 667) | Windows Mixed Reality removed in 24H2 [W3] | *to be checked* | *to be checked* |

## 4. Help, manuals and language

| Point | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Help | Help program, F1, pictures of the real screen, *If you are coming from…* pages, offline; beta manual in HTML and PDF **(works today)** | + manuals for every program in Serbian and English | Same | search on the taskbar, *Get Help* app, support.microsoft.com [W8] | Tips app [M1]; macOS User Guide online [M1] | *to be checked* |
| Serbian | Latin and Cyrillic everywhere, Serbian keyboards **(keyboards work today)** | Same | + live language switch for every open window | Serbian Latin full language pack, Serbian Cyrillic as an interface pack [W6] | Apple's System Language list for macOS 27 names Croatian but not Serbian; Serbian keyboards (Latin and Cyrillic) exist [M3]; iPhone users confirmed to the owner on 12 December 2026 that iOS offers Serbian, so this stays out of promo until checked on a Mac | *to be checked* |

## What may go into promo

**Only lines with a source.** For example, today we can say with sources:

- NBPOS never asks for an online account; Windows 11 Home and Pro for personal use do [W1].
- NBPOS has no cloud AI; Windows 11 ships Copilot [W2].
- NBPOS 1.2 plans VR through open OpenXR; Windows 11 removed Windows Mixed Reality in 24H2 [W3].

**Taken out of promo on 12 December 2026:** the line on Serbian in macOS, because the owner sees Serbian on iOS; it goes back only after someone checks it on a real Mac.

**Fair limits go with the strengths** (31 December 2026): wherever the promo lists what Neo does, the short *Fair limits* text from [FAIR-LIMITS.md](FAIR-LIMITS.md#fair-limits-text-for-readme-docs-and-promo) goes on the same page or at the end of the video, with a link to [WHAT-DOES-NOT-WORK.md](WHAT-DOES-NOT-WORK.md). No superlatives about other products.

**Not for promo yet:** every *to be checked* cell, and every NBPOS cell that is a plan. Say "planned for 1.0" (or 1.1, 1.2) next to any NBPOS feature that is not marked **(works today)**.

## Sources (read on 12 December 2026)

- [W1] Microsoft, *Windows 11 Specs and System Requirements*, https://www.microsoft.com/en-us/windows/windows-11-specifications
- [W2] Microsoft, *Policy-Based Removal of Pre-installed Microsoft Store Apps* (Windows 11 25H2), https://support.microsoft.com/en-us/servicing/os/windows/docs/2025/08/policy-based-removal-of-pre-installed-microsoft-store-apps
- [W3] Microsoft Learn, *Features and functionality removed in Windows client*, https://learn.microsoft.com/en-us/windows/whats-new/removed-features
- [W4] Microsoft, *Backup, restore, and recovery in Windows*, https://support.microsoft.com/en-us/windows/experience/backup-recovery/backup-restore-and-recovery-in-windows
- [W5] Microsoft Learn, *BitLocker drive encryption in Windows 11 for OEMs*, https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/oem-bitlocker
- [W6] Microsoft Learn, *Available Language Packs for Windows*, https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/available-language-packs-for-windows?view=windows-11
- [W7] Microsoft, *Change your default search engine in Microsoft Edge*, https://support.microsoft.com/en-us/edge/change-your-default-search-engine-in-microsoft-edge
- [W8] Microsoft, *How to get help in Windows*, https://support.microsoft.com/en-us/windows/how-to-get-help-in-windows-711b6492-0435-0038-8706-7c6b0feb200a
- [M1] Apple, *Apps included on your Mac* (macOS 27 guide), https://support.apple.com/guide/mac-help/mchl110b00b7
- [M2] Apple, *macOS 27 Golden Gate is compatible with these computers*, https://support.apple.com/en-us/127255
- [M3] Apple, *macOS Feature Availability*, https://www.apple.com/ph/macos/feature-availability/
- [M4] Apple, *Protect data on your Mac with FileVault*, https://support.apple.com/guide/mac-help/protect-data-on-your-mac-with-filevault-mh11785/mac
- [M5] Apple, *Block connections to your Mac with a firewall*, https://support.apple.com/guide/mac-help/block-connections-to-your-mac-with-a-firewall-mh34041/mac
- [U1] Canonical, *Ubuntu 26.04 LTS summary for LTS users* (release notes), https://documentation.ubuntu.com/release-notes/26.04/summary-for-lts-users/ . "Full desktop set" means the apps the release notes name as left out of the minimal seed (Thunderbird, LibreOffice, Rhythmbox, GNOME Calendar, Showtime, Déjà Dup); which of the two installer choices is the default is *to be checked*.
- [U2] Canonical, *Firewalls* (Ubuntu Server docs), https://ubuntu.com/server/docs/how-to/security/firewalls/
- [U3] Canonical, *Ubuntu Desktop*, https://ubuntu.com/desktop

See also: [COMPARISON.md](COMPARISON.md), [FEATURES.md](FEATURES.md), [ROADMAP-1.0.md](ROADMAP-1.0.md).
