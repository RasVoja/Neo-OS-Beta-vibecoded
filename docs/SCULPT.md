# Sculpt OS: smart principles for Neo

**English** · [Srpski](SCULPT.sr.md) · Analysis, 16 December 2026. Documentation only, nothing is coded.

**The owner's question (12 December 2026):** *"Which smart principles can we take from SculptOS?"*

**Sculpt OS** is the desktop system from Genode Labs (Dresden), built from the Genode OS Framework, the same framework Neo Fortress is moving to (decision 0001, confirmed on 11 December 2026: switch to Genode after the first successful boot on the WRX80). The latest release is **Sculpt OS 26.10** (30 October 2026): the first release on Genode's own microkernel, a USB driver that can be removed and restarted without disturbing USB devices, the Goa SDK running on Sculpt itself, a scalable mouse pointer and a UK keyboard layout. **Sculpt OS 26.04** (30 April 2026) opened the whole system to the user: the system plan is live, a change applies at once, and the wiring between parts changes while the system runs, in the readable HID format.

**Short answer:** Neo already has a good part of the Sculpt spirit (the Guardian that restarts crashed drivers, Trust colours, the permission card, a read-only `SYS:` with A/B rollback, signed Renewal). Six principles are still missing, and all of them fit into existing programs (Caretaker, Lock, Prefs, Treasury, Neo DOS), with no new applications. Since Fortress is moving to Genode, most of this comes almost free from the framework itself: what we need is the Neo face for it.

## What Neo already has, and what it takes

| # | Sculpt principle | What Neo already has | What Neo adds | Step |
| --- | --- | --- | --- | --- |
| S1 | Component graph in the Leitzentrale: you see every part of the system and who uses whom | Caretaker (tasks, CPU, memory) | **System map** in Caretaker, with *Look inside* | 779 |
| S2 | Capability routing: a program sees only what it was explicitly given | permission card (359), Lock | **Give only this**: a chosen folder, network, camera; clipboard and screenshots only on your move | 780 |
| S3 | Memory and CPU quotas per component | Caretaker measures | **Budget per program**: a program that outgrows its budget stops alone, the desk never freezes | 781 |
| S4 | The Leitzentrale is always reachable, drawn by the system, not the desktop | Ctrl+Shift+Esc opens Caretaker | full-screen **Control board** that works even when the desk hangs | 782 |
| S5 | A stateless base: all your changes live in one place (`/config`), the system can always start clean | read-only `SYS:`, `ENVARC:` with 10 versions, First Aid | **Clean start** and **What I changed** | 783 |
| S6 | Depot: many publishers, each signed with its own key, several versions of one program side by side | Treasury, signed Renewal with A/B rollback for the whole system | **Publishers and per-program versions** in Treasury | 784 |
| S7 | Goa SDK on Sculpt itself: programs are written, built and tested on the same system | Application SDK planned for 1.1 | **Neo builds Neo** (1.1) | 785 |
| S8 | A driver swapped while running (USB in 26.10) | Guardian and swap without restart (358) | nothing new; after the Genode switch, 358 uses the Genode mechanism instead of its own | 358 |
| S9 | A readable live configuration format (HID instead of XML) | `ENV:` files with versions | part of step 779 (*Look inside*) | 779 |

## New steps

The same rules as every step: no new program; every feature gets an icon or a place in the start menu and an item in a pull-down menu; x86_64 first, ARM untested until an ARM tester reports; SR and EN together.

### 779 System map in Caretaker (1.0, about 2 pm)

Caretaker gets a **System map** tab: a live drawing of every part of the system (drivers, services, programs) as boxes with lines between them. A line says who uses whom: which program writes to which disk, who has the network, who listens to the microphone, who looks through the camera, who draws on the graphics card. Click a box: memory, CPU, open files, *Restart*, *Stop*. **Look inside:** each box shows its settings and current state as readable text; an edit applies at once, and the old version stays in `ENVARC:`.

- Where: start menu › System › **System map** (icon: boxes joined by lines); Caretaker menu **View › System map** (Ctrl+M); Neo DOS `SYSMAP` (text list of links).
- Serbian angle: a **Dispatcher board** look, after the old Yugoslav Railways (JŽ) dispatcher boards with lamps and tracks: drivers are stations, links are lines, a busy line lights up. Labels in Latin and Cyrillic.
- Inspired by: Sculpt OS component graph and the *inspect* view in the Leitzentrale (Genode Labs, 2018 onwards), the live system plan in HID format (Sculpt OS 26.04, 2026), Haiku Process Controller (2000s).

### 780 Give only this (1.0, about 2 pm)

The permission card from step 359 becomes a **route**: instead of *Allow file access* it asks *Which folder?* and the program sees only that one (not all of `DOCS:`); network yes or no, or local network only; which camera and which microphone. You change it later by dragging a line in the System map or in Lock. Two quiet rules after Sculpt: **only the focused program reads the clipboard, and only when you paste**, and **screenshots and screen sharing** need your choice every time (or *Always for this program* in Lock).

- Where: Lock in the start menu (the existing padlock icon); in every program **Program › What this program sees…**; right-click a program on the Bar › *What it sees*; Neo DOS `ROUTE`.
- Serbian angle: card sentences in both scripts, in plain words ("This program sees only the folder *School 2026*"); in the Kids' room a parent picks the routes.
- Inspired by: Genode capability routing (Genode Labs, 2008 onwards), the Sculpt launch dialog with choice of connections (2018), Sculpt's focus-based clipboard policy; seen also in Fuchsia (2016) and Android per-folder access (2019).

### 781 Budget per program (1.0, about 1.5 pm)

Every program has a memory budget and a CPU share, shown in Caretaker as a bar. When a program outgrows its budget, Neo asks (*Give 512 MB more* or *Stop*) instead of killing some other program at random. The Desk, Bar, Neo DOS and Control board have reserved memory, so **the mouse and the Bar never freeze** because of one hungry program. Default budgets are generous; an ordinary user never sees them until they are needed.

- Where: Caretaker **Program › Budget…**; Prefs › Advanced Prefs › Budgets; Neo DOS `BUDGET` (after Amiga `STACK`).
- Serbian angle: "Household budget" (*Kućni budžet*) as the name of the Caretaker view, with a bar like a family expense notebook.
- Inspired by: Genode memory quotas and resource trading between parent and child (Genode Labs, 2008 onwards), Sculpt's per-component RAM and capability display (2018); seen also in Linux cgroups (2008).

### 782 Full-screen Control board (1.0, about 1 pm)

**Win+Shift+Esc** (adopted by the owner on 16 December 2026; one Shift, no Ctrl, so it never clashes with the soft reset Ctrl+Win+Esc or the hard reset left Shift + right Shift + Esc, which wins when both Shifts are down) switches to a Control board drawn by the system itself, not the Desk: System map, Caretaker, network, sound, *Shut down*, *Restart* and Renewal *Go back to the previous version*. It works even when the Desk or the Bar hangs, because it does not depend on them. The same key goes back to the Desk. This is Caretaker in full-screen mode, not a new program.

- Where: Neo menu › **Control board**; Caretaker **View › Full screen**; the Win+Shift+Esc key; the three-finger salute (697) still leads to restart, this one to the overview.
- Serbian angle: the optional switch sound is the bell of an old telephone exchange.
- Inspired by: the Sculpt Leitzentrale on F12 (Genode Labs, 2017 onwards), the Windows Ctrl+Alt+Del secure screen (Windows NT, 1993).

### 783 Clean start and What I changed (1.0, about 1 pm)

The Neo loader start menu (step 757, a GRUB-style list) gets a new item, **Clean start**: Neo starts with factory settings in RAM, and your settings in `ENVARC:` stay untouched for next time; useful to check whether a fault is in the system or in your settings. Prefs gets a **What I changed** page: a list of every difference from the factory settings, per program, with *Undo this* next to each and *Take with me* (export as a Neo recipe from step 358).

- Where: start menu (757) › *Neo, clean start*; Prefs › **What I changed** (also in Prefs search); Neo DOS `CHANGES`.
- Serbian angle: on Clean start the message "Like new, from the factory in Niš" as a joke in the Serbia theme (EI Niš), only in that theme.
- Inspired by: Sculpt's stateless base and the `/config` folder on the chosen partition (Genode Labs, 2018), Amiga *No Startup-Sequence* in the Early Startup menu (Kickstart 2.0, 1990).

### 784 Publishers and per-program versions in Treasury (1.0, about 1.5 pm)

Treasury shows **who published** each program (Neo, the upstream project, the community) and its signature. A new publisher is added only by its key, with a clear warning, never through an account. For each program Treasury keeps the previous version next to the new one: **Use previous version** rolls back only that program, without rolling back the whole system (the A/B Renewal does that). Keys are checked through Sequoia-PGP, which Pismo already uses.

- Where: Treasury in the start menu; in Treasury **Program › Versions…** and **Treasury › Publishers…**; right-click a program › *Use previous version*; Neo DOS `TREASURY VERSIONS`.
- Serbian angle: a **Serbian community** publisher for translations and local programs, with a key exchanged in person at Amiga and Linux meetups in Belgrade and Novi Sad.
- Inspired by: the Genode depot with many publishers and OpenPGP signatures (Genode 17.05, 2017), Sculpt's version choice at launch (2018), Sequoia in the Goa SDK (2026); seen also in Flathub remotes (2017).

### 785 Neo builds Neo (1.1, about 3 pm)

The 1.1 Application SDK runs on Neo itself: Neo DOS `BUILD`, `RUN`, `TEST` build, run and test a Neo program with no second computer and no virtual machine; the new program appears in the System map with its routes and budget. The first example is a small program in Rust and in Neo BASIC.

- Where: start menu › Programming › **New Neo program** (hammer icon); in the Neo DOS window **File › New Neo program…**; Neo DOS `BUILD`.
- Serbian angle: a first-program template "Hello, Serbia" (*Zdravo, Srbijo*) in Cyrillic and Latin.
- Inspired by: the Goa SDK on Sculpt OS (experimental in 26.04, with GCC, Git, Sequoia, Make and CMake in 26.10, 2026); Amiga development on the Amiga itself (SAS/C, 1990s).

## What we do not take

| Sculpt | Why not |
| --- | --- |
| The Leitzentrale as the only way to configure | Neo is for children, adults and professionals; the graph is an extra, ordinary Prefs stay the main way |
| Genode's own microkernel instead of seL4 | The kernel choice stays with decision 0001 (seL4, NOVA kept open); we follow the new kernel, we do not choose it here |
| Everything as a component the user assembles | Neo comes assembled; assembling is for advanced users, behind *Look inside* |
| PinePhone and MNT Reform images | Outside the Lite targets (x86_64, then ARM Pi 5) |

## Estimate

| Step | Version | About |
| --- | --- | --- |
| 779 System map | 1.0, group 5 | 2 pm |
| 780 Give only this | 1.0, group 5 | 2 pm |
| 781 Budget per program | 1.0, group 5 | 1.5 pm |
| 782 Control board | 1.0, group 5 | 1 pm |
| 783 Clean start and What I changed | 1.0, group 5 | 1 pm |
| 784 Publishers and versions in Treasury | 1.0, group 5 | 1.5 pm |
| 785 Neo builds Neo | 1.1 | 3 pm |
| **Total** | | **1.0 about 9 pm, 1.1 about 3 pm** |

Dependencies: 779 to 781 are easier after Fortress moves to Genode (Genode provides the graph, routes and quotas); before that they are drawn over Fortress's own services. 780 builds on 359, 783 on 757 and 358, 784 on Treasury and Renewal (279 to 280), 785 on the 1.1 Application SDK.

## Sources

- [Sculpt OS 26.10, Genode news 2026](https://genode.org/news/2026)
- [Sculpt OS 26.04](https://genode.org/news/sculpt-os-release-26.04)
- [Sculpt OS download and description](https://genode.org/download/sculpt)
- [Phoronix: Sculpt OS 26.10](https://phoronix.com/news/Sculpt-OS-26.10)
