# Windows 11, a modern Linux desktop and NBPOS: an honest comparison

*Added 30 November 2026. **An estimate, not a test.** Windows 11 and Linux figures are typical values from their own published requirements and common experience (to be checked against each vendor's current pages); the NBPOS column says what exists today and what is only a plan.*

[Srpski](COMPARISON.sr.md)

The owner asked how the whole Neo idea stands today against **Windows 11** (24H2/25H2) and a **modern Linux desktop** (Ubuntu 24.04 LTS or Fedora Workstation 41 and later, GNOME). These are the categories NBPOS wants to compete in. Two NBPOS columns keep us honest: **NBPOS today** (the code in this repo, about 0.84% of the 1.0 estimate, tested in QEMU and on one real PC) and **1.0 target** (the plan in [FEATURES.md](FEATURES.md), not yet real).

Scores: ●●●●● best of the three · ●○○○○ weakest. A score for *1.0 target* is what we aim for, so it is in *italics*.

## Summary table

![Bar chart: Windows 11, modern Linux, NBPOS today and the 1.0 target in eight categories, scores 1 to 5 (estimate)](img/comparison-en.svg)


| Category | Windows 11 | Modern Linux (Ubuntu / Fedora) | NBPOS today | NBPOS 1.0 target |
| --- | --- | --- | --- | --- |
| 1. Size and install speed | ●●○○○ | ●●●○○ | ●●●●● (tiny, but little inside) | *●●●●○* |
| 2. Intel/AMD and ARM | ●●●●○ | ●●●●● | ●●○○○ (ARM untested) | *●●●●○* |
| 3. Ease of use | ●●●○○ | ●●●○○ | ●○○○○ (first desk only) | *●●●●●* |
| 4. Quality of the tools | ●●●●● | ●●●●○ | ●○○○○ | *●●●●○* (with the Linux box) |
| 5. Responsiveness and UX | ●●●○○ | ●●●●○ | ●●●●○ (small, fast, but little to do) | *●●●●●* |
| 6. Easy to maintain and install | ●●●○○ | ●●●●○ | ●●●○○ | *●●●●●* |
| 7. Learning and workflow value | ●●○○○ | ●●●●○ | ●●●○○ (readable code) | *●●●●●* |
| 8. Unique features | ●●○○○ | ●●●○○ | ●●○○○ | *●●●●●* |

**In one sentence:** Windows 11 wins on programs and hardware support today, Linux wins on openness and ARM, and NBPOS is a small, fast, readable start whose real advantages (calm, readable, Amiga-style habits, one program per job) are still mostly on paper.

## 1. Size and install speed (estimate)

| | Windows 11 | Modern Linux | NBPOS today | NBPOS 1.0 target |
| --- | --- | --- | --- | --- |
| Download | ISO about 5.5 to 7 GB | ISO about 2.5 to 6 GB | **ISO about 17 MB** (29 November 2026 build) | about 1.5 to 2.5 GB with the Linux box base |
| On disk after install | about 25 to 40 GB; minimum disk 64 GB | about 8 to 15 GB; recommended 25 GB | runs from the ISO; a few MB on disk | base about 2 to 3 GB; Linux box programs extra (Flatpak) |
| Install time on an SSD | about 15 to 30 min plus updates and restarts | about 8 to 20 min | none yet (live ISO; installer is a plan, [INSTALLER.md](INSTALLER.md)) | under 10 min, one plan shown in plain sentences before any write |
| Start to desk | about 15 to 30 s | about 10 to 25 s | a few seconds in QEMU (first desk) | under 5 s on NVMe (goal), 5 to 8 s estimated on the Zen 2 reference |
| Account needed | Microsoft account in Home setup (workarounds exist) | no | no | no, never |

## 2. Compatibility: Intel/AMD branch and ARM branch

| | Windows 11 | Modern Linux | NBPOS today | NBPOS 1.0 target |
| --- | --- | --- | --- | --- |
| x86_64 | very wide, but strict CPU list (Intel 8th gen, AMD Zen+ and later officially) and TPM 2.0 | very wide, old PCs too | QEMU, one real Threadripper PRO 3945WX with Arc B580 (several fixes from its reports) | Zen 2 and Intel 10th gen reference, older PCs with effects off (Neo Revive) |
| ARM | Snapdragon laptops, x64 emulation (Prism); no Raspberry Pi | excellent: Raspberry Pi, servers, many boards | **QEMU `virt` only; untested on real boards; an intermittent kernel panic is open** | Raspberry Pi 5 as the minimum machine |
| Drivers | vendor drivers for nearly everything | in the kernel for most hardware; some Wi-Fi and printers harder | own small drivers (USB, NVMe, virtio, framebuffer) | Linux as a driver domain for the rest (spec, [FEATURES.md](FEATURES.md)) |

## 3. Ease of use

- **Windows 11:** familiar to most people; but settings are split between Settings and Control Panel, and the system pushes accounts, cloud and suggestions.
- **Linux (GNOME):** clean and calm; some tasks still end in a terminal, and every distribution is a little different.
- **NBPOS today:** a first desk, Neo DOS and a few small programs; nobody should use it for daily work yet.
- **NBPOS target:** Easy and Pro modes, one program per job, help that knows where you came from, Dijana who never interrupts, the same keys everywhere.

## 4. Quality and usefulness of the tools

- **Windows 11:** the widest choice of programs and games; Office, Adobe and most commercial software.
- **Linux:** excellent free tools (LibreOffice, GIMP, Kdenlive, Blender, Firefox), Steam with Proton for many games; some commercial tools missing.
- **NBPOS today:** Neo DOS commands, Meter, Calculator, first window tools; useful for testing, not for work.
- **NBPOS target:** native Neo programs for everyday jobs (Cabinet, Quill, Letter, Album, Sonic Weapon) and **the same free Linux programs** in the Linux box, with Neo names that say what they are based on (unique feature 11).

## 5. Responsiveness and user experience

- **Windows 11:** fast on new hardware; background updates, indexing and telemetry can make it feel busy; the Start menu shows suggestions.
- **Linux:** usually light and quick; GNOME animations smooth on modern graphics.
- **NBPOS today:** very small and quick because it does very little; window moves at 60 frames a second in QEMU.
- **NBPOS target:** pointer within one frame, programs in under 0.3 s on the reference PC, nothing in the background without your yes ([FEATURES.md](FEATURES.md) section 4).

## 6. Ease of maintenance and installing programs

- **Windows 11:** Windows Update is automatic but forced, with restarts; programs from the Store, from websites and from winget, each updated its own way.
- **Linux:** one package manager updates everything; Flatpak for desktop programs; rare breakage on major upgrades.
- **NBPOS today:** a live ISO; nothing to maintain yet.
- **NBPOS target:** Grunch Renewal updates the system as a whole with a way back, Time Traveller shows the past before you restore it, settings as versions in `ENV:`, an installer that can undo what it added.

## 7. Learning and workflow value

- **Windows 11:** good for learning the tools most offices use; the system itself is closed.
- **Linux:** excellent for learning how computers work; everything is open, but there is a lot of it.
- **NBPOS today:** a small Rust kernel and programs you can read in an afternoon, documented in two languages; good for learning how an OS starts.
- **NBPOS target:** the system as a textbook: readable start-up, Neo DOS and Neo BASIC, School desk and Kids' room, *If you are coming from…* pages, every unique idea credited to where it came from.

## 8. Unique features (the accent)

What NBPOS plans that neither Windows 11 nor a usual Linux desktop does out of the box (full list with "closest elsewhere" in [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)):

- Amiga screen drag on today's PCs ([done, first part])
- Three reset habits at once: DOS, Amiga and RISC OS ([done])
- Startup Editor with the cost of every line
- Open Translation by right-click, offline (LibreTranslate class, not a cloud service)
- Smart Drop that shows what it will do before you let go
- Time Traveller: see the past before you go back to it
- Settings as versions in `ENV:`
- Widgets as a screen behind the programs
- Neo Zen: size, start time and memory checked on every change (step 391)

## 9. Accessibility

Full comparison in [ACCESSIBILITY.md](ACCESSIBILITY.md). Short: Windows 11 and macOS are ahead today (mature screen readers, Braille, voice control, years of tests); Neo is ahead on **one switch for everything and back** (`ACCESS LARGE`), **three ways** for every option, **older PCs** and **no account**; the same contrast in Neo DOS, the start menu and every program comes with steps 1500 to 1503.

## Where NBPOS is not proven

Said plainly, so the table above is not read as a promise:

- **0.84% of the 1.0 estimate** is done (about 7,160 hours of 5,350 person-months).
- Tested only in QEMU and on **one real PC** (Threadripper PRO 3945WX, Arc B580).
- **ARM is untested** on real hardware and has an open intermittent kernel panic.
- No installer, no Linux box, no browser and no office programs yet.
- All 1.0 figures are engineering estimates from comparable systems (Haiku, light Linux desktops, Raspberry Pi OS), not measurements.

**The four limits Neo cannot remove in 1.0** (number of programs, anti-cheat games, newest hardware on day one, a browser equal to Chrome) and how free software makes them smaller: [FAIR-LIMITS.md](FAIR-LIMITS.md).

Sources for Windows and Linux figures (to be checked again before printing): Microsoft, *Windows 11 specifications and system requirements*; Ubuntu, *Ubuntu Desktop system requirements*; Fedora, *Fedora Workstation hardware overview*.

**What comes in the box, tool by tool** (Neo 1.0, 1.1 and 1.2 against a basic install of Windows 11, macOS 27 and Ubuntu 26.04, every claim with a source): [IN-THE-BOX.md](IN-THE-BOX.md).

See also: [NEO-ZEN.md](NEO-ZEN.md), [FEATURES.md](FEATURES.md) section 4, [STATUS.md](STATUS.md).
