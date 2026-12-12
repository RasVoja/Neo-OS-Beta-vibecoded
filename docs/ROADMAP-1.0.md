# The road to 1.0: every step in order of priority

**English** · [Srpski](ROADMAP-1.0.sr.md) · Plan, 29 November 2026.

The owner asked (29 November 2026): *"Prioritise and apply all the listed OS inspirations in the roadmap."* Since 18 November 2026 more than 230 coding steps (138 to 443) were planned on many pages, each from one inspiration. This page puts all of them into **one order of work** for Neo Boing Platinum OS Lite 1.0, with an estimate in person-months (pm) and a state for every group. The step lists on the other pages stay as they are; this page only says **what comes first**.

Everything in groups 1 to 5 is **[lite]**: software for ordinary x86_64 and ARM computers, with no Neo hardware. Group 6 is kept apart.

## Where we are

```
Coding steps done:  138 of 443 planned   [##################----------------------------------]  36 %
Work done:          about 45.1 pm of the 5 350 pm estimate for 1.0   [#---------]  0.84 %
```

Step 138 (Restart) is done (PR #121); steps 139 to 147 follow in the same coding batch. On the owner's wish the **ICE Look moves forward**: steps 148 and 149 (a simple look chooser, then the ICE Look as its first look) come right after that batch, long before the theme editor.

## The order of work

The rule for the order: **first what stops testing on the owner's PC** (AMD Threadripper PRO 3945WX, ASUS WRX80, 64 GB, Intel Arc B580, 1920 x 1080), **then what the first ISO with a desk, Dijana and basic programs needs**, then keeping your data and help, then looks, then the advanced and modern ideas. A step from a later group can be done earlier when it is small and something in an earlier group needs it.

| # | Group | Steps | About | State |
| --- | --- | --- | --- | --- |
| 1 | Testing on the Threadripper and Arc B580, and the early ICE Look | 138 to 149, 438, 442, 298 to 303, 331, 333 to 336, 339 to 344 | 83.3 pm | 138 done, the rest planned |
| 2 | The ISO milestone: desk, Dijana, basic programs, first-start tutorial | 150 to 159, 168 to 173, 194 to 197, 206 to 209, 222 to 232, 366 to 369, 372 to 374, 443, 696 | 64.7 pm | the desk, Dijana on the Bar and her Bin are done (steps 1 to 137); the rest planned |
| 3 | Keeping your data: backup, settings, Renewal, state save and Prefs, help kept fresh | 277 to 280, 361 to 365, 697 to 699 | 23.3 pm | `ENV:` and `ENVARC:` in Neo DOS done (steps 134 to 136); the rest planned |
| 4 | Themes and skins (a small preview now; demos and videos at milestones) | 267, 285, 304 to 309, 312, 316 to 324, 328, 370 to 371, 376 to 381, 439 to 441 | 23 pm | planned |
| 5 | Advanced ideas and modern inspirations | the other [lite] steps, listed below | 372 pm | planned |
| 6 | Not for 1.0 or concept hardware, kept apart | none | not counted | ideas only |
| | **Groups 1 to 5** | | **about 566.3 pm** | |

Steps added after 30 November 2026 (for example Roots 382 to 388, Osternostalgie, Neo Zen 390 to 396, Grim Reaper 490 to 494, CPU profiles 495 to 503 in [CPU-PROFILES.md](CPU-PROFILES.md), First Aid recovery 504 to 507 in [RECOVERY.md](RECOVERY.md), faster boot and the boot screen 444 to 447) fall into the groups by the same rule and are described in [PROGRESS.md](PROGRESS.md); they are not listed again here. Numbers 438 to 443 were 382 to 387 before and were changed so they do not clash with Roots.

These are estimates, not measured work. They are the planned steps only; the 5 350 pm estimate for 1.0 also holds the base system (the move to Genode on seL4, drivers, the Linux box, translations, tests). Steps 355 to 443 are not yet added to the 5 350 pm.

### Group 1: what stops testing on the owner's PC

The owner tests every ISO on the Threadripper with the Arc B580. Anything that makes a test session hard (no restart without the power button, windows that cannot be resized, no way to save what the screen shows, no sound, the wrong screen size, a disk that cannot be written) comes first.

| Steps | What | Inspired by (platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 138 | **Restart** in the Neo menu and **Ctrl+Win+Neo** (Ctrl+Amiga+Amiga) | Amiga Ctrl+Amiga+Amiga reset (Commodore, 1985) | 0.5 pm | done (PR #121) |
| 139 | **Resize** by the window edge, double click on the title to maximise | Mac OS zoom box (Apple, 1987); Windows 95 edges (1995) | 0.5 pm | done (2 December 2026) |
| 140 | **`GRAB:`**, the screen recorder, saving to `TEMP:` and to FAT32 or NTFS sticks | Amiga screen grabbers (1980s, to be checked) | 0.5 pm | done as steps 520 to 525 (`GRAB`, `RECORD`; FAT32 and NTFS sticks are step 526) |
| 141 | **`TEMP:` cleaning by itself** at start and when space runs low | AmigaOS `T:` in `RAM:` (1985) | 0.3 pm | done as steps 523 to 525 (`TEMP:`, `TEMPHOURS`) |
| 142 | First-start **tutorial** from the Help menu (first slice of step 366) | Mac OS Guided Tour (Apple, 1980s), AmigaGuide (1992) | 0.5 pm | done (3 December 2026): five pages, Help, Neo menu, `TOUR` |
| 143 | **Pointer** white with a black edge (first slice of steps 370 and 371) | Amiga Workbench pointer editor (1985) | 0.3 pm | done (3 December 2026) |
| 144 | **Guru Meditation** screen: a crash says what happened, with a code and a calm way back | Amiga Guru Meditation (Commodore, 1985); RISC OS error boxes (Acorn, 1987) | 0.5 pm | first part done (2 December 2026); the desk window is steps 490 to 494 |
| **490 to 494** | **The Grim Reaper on the desk** (HIGH priority, 2 December 2026): the calm requester window with Continue, Restart, Details and Save report (490), registers and the return addresses, `GURU DETAILS`, `GURU SAVE` (491), one quiet note on the Bar when a system service stops (492), the last Guru number said once at the next start and a Serbian line on the kernel's box (493), styles Calm, Classic and Quiet (`GURU STYLE`, 494) | Guru Meditation (AmigaOS 1.x, 1985), Grim Reaper (AmigaOS 4.0, 2006), the bomb box (Mac System 1, 1984) | 4 pm | first slices done (11 December 2026); function names from the ELF and Guardian restarts (step 358) next |
| 145 | Grey Office (NT 4.0 and 2000) and Clear Grey (MATE) as a small preview (slice of steps 316 and 319, group 4) | Windows NT 4.0 (1996), MATE (2011) | 0.5 pm | done (3 December 2026): colours, bevels, navy title; `SETENV look office` and `mate` |
| 146 | **Sound**: HDA → ALSA → PipeWire, the first slice of Sonic Weapon | Amiga AHI (1996), ALSA (1998), PipeWire (2017) | 1.5 pm | first slice done (3 December 2026): HD Audio, the way out found by itself, `SOUND`, `SOUND TEST`; ALSA and PipeWire later |
| 147 | Widget face of a program (first slice of step 325, group 5) | BeOS Replicants (1998) | 0.5 pm | first slice done (10 December 2026): Window › Widget or window, half size, moves, double click back |
| **148** | **Look chooser** (simple, fully optional, for now): at start, before the desk, a small list *Neo Silver* or *ICE Look*; the choice is kept in `ENVARC:look`; a new choice takes effect after a restart (step 138) or *Restart the desk*, the way a Linux login screen lets you pick the desktop for the next session | Linux display managers (GDM, LightDM session menu, 2000s); Amiga Early Startup Control (Kickstart 2.0, 1990) | 0.5 pm | **done** (3 December 2026): Neo DOS `LOOKMENU` (also `LOOKS`), at start when `ENVARC:lookmenu` is on, Neo menu › Look at start; the look takes effect at once, `ENVARC:look` keeps it |
| **149** | **ICE Look, early edition**, the first look the chooser offers: paper, ink, strip and border colours (Q1), the ICE 4 and ICE 8 palettes (Q2), square windows with a coloured border (Q4), the Move, Resize, Sleep and Esc gadgets drawn QL-style (Q5), and the **RESET** item (Q12, below). The desk's fixed colours become a small palette record, the first piece of the one theme file of step 224 | QL ICE (Eidersoft, 1985); QJump Pointer Environment (1986); Sinclair QL reset button (1984) | 1 pm | **done** except the Neo QL font (step 267): palette, ICE colours, ICE 8 (Q2), QL gadgets Move, Esc, Sleep, Resize (Q5), RESET square and question on the Bar (Q12), 3 December 2026 |
| **438** | **Facelifting on the fly**: change the look from the Bar; the desk saves every open window, logs out and back in by itself in a few seconds and puts you back where you stopped, in the new look. Works for every coded theme. Step 148 stays the start-time chooser | GNOME and KDE session restore (2000s); Mac OS X Lion Resume (Apple, 2011); Linux login session menu (2000s) | 1.5 pm | done (10 December 2026): View › Choose a look..., at once, windows stay put (the desk redraws live, no log-out needed), kept in ENVARC:look |
| **442** | **`AVAIL` the Amiga way**: like AmigaDOS `AVAIL` with its CHIP and FAST columns, it shows **VRAM** (graphics card memory, the CHIP of today), **RAM** (system memory, the FAST) and **DISK**, with an optional wink line (`AVAIL FUN`: *"Plenty of CHIP left, Guru stays asleep"*); `MEM` keeps its GB and percent | AmigaDOS `AVAIL` (Commodore, 1985) | 0.3 pm | **done** (3 December 2026): VRAM from the PCI bus until Neo RTG; `AVAIL VRAM`, `AVAIL FUN` |
| **655, 656** | **AmigaOS-like inner layout** (the owner, 11 December 2026): `C:` (commands, BOOT:bin/), `S:` (scripts: DH0:s/ then BOOT:s/), `L:` (handlers), `LIBS:`, `DEVS:`, `SYS:`, `PREFS:`, `TOOLS:`, `EXPANSION:`, as assigns over the system volume; 656 the system's `S:startup-sequence` runs first, `STARTUP` shows the start order, `STARTUP SKIP` leaves your scripts out once | AmigaOS 1.x to 3.x layout and ASSIGN (Commodore, 1985 to 1992), Early Startup Control (AmigaOS 2.0, 1990) | 1 pm | **done (11 December 2026)**: `ASSIGN`, `DIR C:`, `TYPE S:startup-sequence`, `STARTUP`, Neo › System folders, Start scripts |
| **657** | **Secure Boot, the rest** (the owner, 11 December 2026): the signed Neo loader carries the SHA-256 of Fortress and of the boot image and starts only what matches; Fortress says how far the chain reached; `SECUREBOOT` shows it link by link | UEFI Secure Boot (2012), shim (2012), ChromeOS verified boot (2009), macOS Signed System Volume (2020) | 1 pm | **done (11 December 2026)**: tested in QEMU with OVMF (key enrolled, not enrolled, boot image changed after signing); measured start into the TPM is step 641 |
| **691** | **Tester's desk, a temporary debug window** (the owner, 11 December 2026: *"a window with text; the DOS output can stay as a command, but it is hard to read"*): one window in the style of *This computer* (step 229), plain text you can scroll, copy and save. At the top: the ISO name and number (for example S-164), the build, Lite, Fortress or Neo DOS, Secure Boot on or off, the date. Three buttons: **Report a bug** (a short form *What did you do, what happened*; it gathers `BOOTLOG`, `HWCHECK`, the last Guru and your test results into one text file on a FAT32 or exFAT stick or `DH0:`, and shows the GitHub issue address as text and a QR code for the phone, since there is no browser yet); **Test tasks** (the task list of the ISO you are running, built into the ISO from the SR and EN test lists, in the desk's language, each task with *Passed*, *Failed*, *Skipped* and a note, kept in `ENVARC:tests/` so it survives *INSTALL UPDATE*; the tasks of earlier ISOs that are still untested are shown below; *Export* writes the results as a Markdown file to the stick, so testers do not need Word); **Open GitHub** (the address and a QR code; opens the browser once there is one). Where: an icon on the desk of test builds, Neo menu › Tester, pull-down Help › Test this ISO; Neo DOS `TESTER` opens it and `TESTER LIST` prints the list; `BOOTLOG` and the other commands stay as they are. Hidden by a switch in Settings when 1.0 ships. Serbian angle: Serbian Latin by default on a Serbian desk, the report header in both languages | Ubuntu Apport (Canonical, 2007); Feedback Hub (Windows 10, Microsoft, 2015); the Grim Reaper crash report (AmigaOS 4.0, 2006) | 0.7 pm | planned, in the next coding round |
| no number | Fixes from every new Threadripper report (always first, in the next coding round) and threads on every processor | AmigaOS Exec (1985) | 1 pm | planned |
| 331 | Sonic Weapon core: the best mode found by itself, Everyday and Studio profiles | AHI (1996), PipeWire (2017) | 3.5 pm | first part done (10 December 2026): the best mode asked from the converters, SOUND STUDIO and EVERYDAY, jack sensing; ALSA and PipeWire later |
| 333 to 336 | **Neo RTG**: one capability record, a light native display driver (Intel Xe first, for the Arc B580), fallbacks 800 x 600, 1024 x 768, 1920 x 1080, highest refresh | CyberGraphX (Amiga, 1995), Picasso96 (Amiga, 1996) | 20 pm | first slices done (10 December 2026): 333 GFX and the record with EDID, 334 GFX MODES and GRUB fallbacks, 335 GFX PROFILE with reasons, 336 the Xe display read only; 336 part 2 (11 December 2026) `GFX EDID` over the cable; the native mode setting and Vulkan next; 11 December 2026: `GFX MODE` measures the Arc's refresh from its frame counter and plans 1920 x 1080 at the monitor's fastest refresh (EDID timing, or VESA CVT-RB v2); writing the mode after the WRX80 confirms the numbers |
| 339 to 344 | **Native file system** and handlers: FAT32, exFAT, NTFS and ext4 read and write, the read-only system volume | Amiga FFS (1988), PFS3 (1990s), SFS (1998), ZFS (2005), btrfs (2009) | 34 pm | first slices done (10 December 2026): 339 CRC-32 on every file and FSCHECK, 340 the name index (B-tree); 11 December 2026: 341 disk cache, 343 partitions and file systems named, 344 `MOUNT` and NTFS read only (`DH1:`), with 526 and 527 USB sticks with FAT32 and exFAT read and write; 342 first slice: `BOOT:` checked against its SHA-256 list at start and by `SYSCHECK` (the signature and A/B copies next) |
| 298 to 303 | NVMe with a queue per core, DMA through the IOMMU, Resizable BAR to the Arc | Plan 9 (1992), BeOS (1995), io_uring (Linux, 2019) | 14 pm | 298 first slice done (11 December 2026): a queue per processor, PRP lists; also 11 December 2026: 299 `io_batch` (call 48, many requests in one call) and `IOSTAT BATCH`, 300 NUMA nodes from the SRAT (`MEM NUMA`), 301 the other NVMe namespaces as read-only disks (`MOUNT USB0 NVME2 0`), 303 `IOSTAT`; huge pages, memory near the core, zstd and the Arc's Resizable BAR next; 302 first slice (11 December 2026): thumbnails made while a QOI picture is read (box filter, no full picture in memory) and kept in a cache in shared memory, `THUMB` |
| **625** | **LAN and Wi-Fi** for the board (the owner, 4 December 2026: a must, x86_64 first, then ARM): every network chip found and named; Intel e1000 family driven (DHCP, ARP, ping); Intel 2.5/10 GbE, Marvell AQtion, Realtek and Wi-Fi (firmware, WPA3) in part 2 | SANA-II (Amiga, 1992), Roadshow (Amiga, 2005), lwIP (2001) | 6 pm | first part done (10 December 2026): `NET`, `NET PING`, Neo › Network; part 2 (11 December 2026): Intel igb and igc (I210, I211, I225, I226, I350, 82576) |

### Group 2: the ISO milestone

The milestone ISO has a desk (GUI), Dijana living on it, and some basic programs, and it greets a new user with a tutorial. The desk with windows, screens, the Bar, Dijana's tips and her Bin are done (steps 1 to 137).

| Steps | What | Inspired by (platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 222 to 228 | Neo Kit gadgets, one theme file, Neo icons, thumbnails, one notification server, iconify | MUI (Amiga, 1993), MagicWB (1993), Enhancer (2000s) | 11 pm | 222 R2 first slice done (11 December 2026): list viewer over 100 000 rows and tabs; 11 December 2026: 223 ToolBar, ProgressBar (also unknown time), PieChart and bar chart; 224 the theme file (JSON, `THEME LOAD` live); 225 Neo icons (16 colours, vector source, 4 sizes, glow, high contrast); 227 the notification server (`NOTIFY`, Neo › Notifications);; 226 the Drawer (`DRAWER <volume:>`: icons made from the files through datatypes, a QOI picture its thumbnail, a text its first lines; `DATATYPE <file>`); 228 iconify to the desk (Window › Iconify to the desk, `ICONIFY`, double click back); `SSH:` waits for the network |
| 366 to 369 | Help for the whole system (Do it, Learn it, Watch it, Open it), the first-start tutorial, *If you are coming from…* | AmigaGuide (1992), Mac OS Balloon Help (1991) | 10 pm | 366 first slice (11 December 2026): ten topics with Do it, Learn it, Watch it, Open it (`HELP <topic>`, Help › Help for the system); 367 *If you are coming from…* (Windows, Mac, Amiga, Linux) as the tour's last page and `TOUR FROM`; 368 (11 December 2026) seven systems (also QL and 8-bits, consoles, rare computers) and the key tables `KEYS FROM <system>`, docs/COMING-FROM.md |
| 372 to 374 | Language next to the clock, English or Serbian Latin at first start, bilingual Neo DOS | Amiga Locale (1992) | 5 pm | 374 done (Cyrillic layout, UTF-8 in Neo DOS); 372 done (the desk in SR · EN, EN, SR or СР, a click on the time); 373 done (Neo DOS in Serbian, Latin or Cyrillic) |
| 590 to 597 | **The Cyrillic look *Ја волим Србију*** (the owner, 3 December 2026: right after Cyrillic, PR #162) | Serbian Cyrillic school primers and signs (to be checked in PR #162) | see PR #162 | first part done (4 December 2026): the look (number 6, `SETENV look srbija`), everything in Cyrillic while it is on, palette and woven border, prompt `Бре>` and Cyrillic command names, `RECNIK` with the eight words, `BRE`; then 592 and 593: three backdrops, the *Feast*, Dijana's headscarf and Čika Bre on the Bar; 594: the spit bar and the look's boot screen and lines; 596: `RECNIK DODAJ`, `LISTA` and the word of the day; 597 first part: Help › Rečnik in the menu bar; 595: frula, knock and truba, the Kolo screen saver; the dictionary window and program skins still to come |
| 150 to 159 | Accessibility: high contrast, keyboard only, Orca over AT-SPI2, 100 to 300 percent scale, reduced motion | WCAG 2.0 (2008), GNOME AT-SPI (2000s) | 8 pm (this page's estimate) | first slices done (11 December 2026): 150 the high-contrast look (`ACCESS CONTRAST`, Win+L, View › Choose a look), 151 the focus ring and the keyboard-only list (`ACCESS FOCUS`, `ACCESS KEYS`), 152 sticky keys on every keyboard (`ACCESS STICKY`), 153 the pointer 2 or 3 times bigger and reduced motion (`ACCESS POINTER`, `ACCESS MOTION`), 154 one panel `ACCESS` (Neo › Accessibility) kept in `ENVARC:access`; Orca, scaling and the rest next; 159 first slice (11 December 2026): `ACCESS CAPTIONS`, sounds shown on the desk in words |
| 206 to 209 | Tasks, Caretaker and the temperature by the clock | AmigaOS Exec (1985), BeOS Deskbar (1996), RISC OS iconbar (1987) | 4 pm | **first slices done (11 December 2026)**: 206 `TASKS` with processor time and share, `RUN prog &`, `BREAK`, `PAUSE`, `RESUME`; 207 the Caretaker (Neo › Caretaker, `CARETAKER`): tasks grouped, Hold or Go, X, *Why?*; 208 `SENSORS` (AMD Zen Tctl and CCDs, Intel package sensor); 209 the degrees on the Bar, coloured, the last hour, Dijana fans herself; ACPI thermal zones and fans through Genode |
| 229 to 232 | The Installer with a plan in words and undo, driver and firmware offers | Haiku Installer (2000s), fwupd (2015) | 10 pm | first slices done (11 December 2026): 229 `HWCHECK` (This computer), 230 `PART` (reads GPT and MBR), 231 `INSTALL PLAN` (a dry run with the undo record), 232 `DRIVERS` (offers, *Send this list*); the writing part done (11 December 2026, steps 674 to 683): `INSTALL DO <disk>` (the Neo partition, `\EFI\neo\`, the UEFI entry first), DH0: on the Neo partition (`neo.root`), the Neo loader starts the installed Neo and offers Windows, `INSTALL CHECK`, `INSTALL UNDO`, `DUALBOOT LIST`, `DUALBOOT WINDOWS`, `DUALBOOT FIRST`; tested in QEMU only; also 11 December 2026, steps 684 to 688: SATA disks (AHCI, read only, install target), `INSTALL DO WHOLE <disk>` (an empty disk only), `DUALBOOT KEEP ON` (Neo first again after Windows updates), `INSTALL UPDATE <disk>` (a newer stick refreshes the installed Neo in place, your files stay) |
| **673** | **Dual boot with Windows and Linux, without F11** (the owner, 11 December 2026, for 1.0): Windows and Linux entries in Neo's GRUB menu, `DUALBOOT`, and `DUALBOOT SCRIPT` for Windows (`bcdedit`: Neo in the Windows boot menu with Secure Boot off, in the firmware list with *Restart into Neo* with Secure Boot on); see [INSTALLER.md](INSTALLER.md) | EasyBCD (2006), bcdedit (Windows Vista, 2007), Boot Camp (2006), rEFInd (2012) | 1.5 pm | first slice done (11 December 2026); **not yet tested on a real Windows 10 or 11 PC**; the full support (Neo kept first after Windows updates, one-click fix) at the end of 1.0 |
| 168 to 173 | First everyday programs through Flatpak, with Lock rules | Flatpak (2015) | 8 pm | planned |
| **443** | **Meter** with the same VRAM, RAM and DISK bars, and an animated **lightning bolt** that grows with the load of the processors and the graphics card (a calm still picture with *Reduced motion*) | MUI animated images and gauges (Amiga, 1990s, to be checked); Workbench memory gauge (Amiga, 1985) | 0.7 pm | done (11 December 2026): VRAM and DISK rows, the lightning |
| 194 to 197 | Quill in three modes, export to HTML, PDF, EPUB | Dreamweaver (1997), YAM editor (Amiga, 1995) | 8 pm | planned |
| **696** | **A soft look for the whole system** (the owner, 11 December 2026: *"the GUI feels a bit rough for today's standards"*): `neo-ui.library` draws every window, requester, menu, Bar pop-up and Neo DOS window with one soft frame: **rounded corners** (the radius comes from the theme: 8 px in Neo Silver, 0 px in the ICE Look and the other square looks, K11), anti-aliased edges and text, a soft shadow under the window, a thin light inner edge in place of the hard bevel, rounded buttons and fields. The **MUI settings for frames and buttons** (frame kind, button shape, padding, backgrounds E18) live in the theme file and hold for **every window and every program**, not only in the menu. Follows the scale (step 155) and works on GPU class 0 on the framebuffer; the corners of effect E14 ([EYE-CANDY.md](EYE-CANDY.md), first coded in step 428 for the desk) move into `neo-ui.library` and become the default for all. A **Square and sharp** switch keeps the old look for those who like it. Settings › Look › Corners and shadows (pull-down Settings › Look › Corners and shadows); Neo DOS `LOOK SOFT 0` to `3`. Serbian angle: Latin and Cyrillic text are checked equally in the soft frames, and *Ја волим Србију* (590 to 597) gets its own radius; see [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K41 | MUI frame and image settings (Stefan Stuntz, Amiga, 1993); Aqua (Mac OS X, 2001); KDE Plasma 5 Breeze (KDE, 2014); Windows 11 rounded corners (Microsoft, 2021); libadwaita (GNOME 42, 2022) | 1.5 pm | planned for 1.0, after step 224 (one theme file) |

### Group 3: keeping your data, and help kept fresh

| Steps | What | Inspired by (platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 361 to 365 | **Backup** (DeLorean; the name is under review): one file, restore with a picture of the past, a rescue partition | Apple Time Machine (2007), Amiga backup tools (to be checked) | 12 pm | planned; first slices (11 December 2026): 361 `BACKUP <volume:>` (one `.timetrip` tar with a manifest and CRC-32), 362 `RESTORE` (what changes, the date typed as the second yes, a return ticket) |
| 277 to 278 | Per-program `ENV:` and `ENVARC:` with ten versions and backup | AmigaOS `ENV:`/`ENVARC:` (1990) | 3 pm | Neo DOS part done (134 to 136); 11 December 2026: 277 ten versions of every saved setting (`ENVARC VERSIONS`), 278 `ENVARC RESTORE <name> <n>` |
| 279 to 280 | Renewal with one button and differential updates | Grunch (MorphOS, around 2012) | 5 pm | planned |
| 697 | **Restart with a state save, and the three-finger salute** (the owner, 12 December 2026): the normal **Restart** (Neo menu, Neo DOS `RESTART`) and the **three-finger salute** (Ctrl+Alt+Del, and the Amiga soft reset Shift+Alt+Alt) do the same thing: a soft reset of the OS (the warm restart of step 616, not a restart of the whole PC) that first **saves the state to disk**: `ENV:` into `ENVARC:`, the list of open programs with their windows, places and screens, every open document (unsaved changes as a recovery copy next to it, never over the original), then the OS reset; at the next start Neo puts it all back (*Picking up where you left off: 4 programs, 6 documents*). The salute must be **held for about 2 seconds** with a small countdown on the screen, so a slip of the hand does nothing. **Order (the owner, 12 December 2026):** the salute and Restart do not call the restart directly; they first **send a request to save the state**, and only when the save **answers that it succeeded** do they cause the OS reset. That is safer and does not wait long (a few seconds at most, with a bar); if the save fails or takes too long, Neo says so and asks *Save again*, *Restart anyway* or *Cancel*, and nothing is lost by surprise. Programs take part through one message in `neo-ui.library` (*save your state*, *take it back*); a program that does not answer in time is listed and only its documents are kept. The owner after the S-164 test: *"pleasantly surprised how fast it is, it feels almost like the RAD: disk"*. Writes to `DH0:state/`. The **hard reset** (a full PC reset through the BIOS) stays as the *bail-out*: with the keys left Shift + right Shift + Esc, and as a hidden option in Advanced Prefs (step 699); it saves nothing, since it is meant for a frozen PC. Settings › Start and restart (pull-down Settings › Start and restart); Neo DOS `STATE SAVE`, `STATE SHOW`, `STATE FORGET`. Serbian angle: the Serbian Help says it plainly, *Tri prsta više ne briše posao* | Ctrl+Alt+Del (IBM PC, David Bradley, 1981); Ctrl+Amiga+Amiga (Amiga 1000, 1985); Resume (Mac OS X Lion, 2011); restart apps after sign-in (Windows 10, 2017); Windows 8 fast startup (2012) | 1.5 pm | planned for 1.0, after a writable disk (NVMe done, USB 526 to 531) |
| 698 | **Automatic state snapshot every 5 minutes** (the owner, 12 December 2026): the same state save as step 697 runs quietly every 5 minutes (only what changed, at low priority, never while a game or full-screen video needs the disk), so after a **power cut** Neo starts back where you were about 5 minutes ago. Slogan: ***"If the power goes out, you are 5 minutes back where you left off."*** Two snapshots are kept in turn, so a cut in the middle of a write never spoils both; each has a checksum. After a power cut the first screen says what came back and from when, with *Start clean* as the other choice. The interval is a setting (1, 5, 15 minutes, off; 5 by default); laptops on battery stretch it. Settings › Start and restart › Automatic snapshot; Neo DOS `STATE AUTO 5`, `STATE AUTO OFF`. Serbian angle: the power cuts (*restrikcije*) of 1990s Serbia, when everyone learned to press Save twice; the Serbian slogan *„U slučaju nestanka struje ste 5 minuta nazad gde ste stali.”* | Word AutoRecover (Microsoft Word 97, 1997); Vim swap file (1991); Resume (Mac OS X Lion, 2011); hibernation (Windows 2000, 2000) | 1 pm | planned for 1.0, with step 697 |
| 699 | **One Prefs and one Advanced Prefs** (the owner said yes on 12 December 2026): **Prefs** is one graphic window with the everyday choices in categories (look, sound, network, language, user profile, effects Off / Calm / Full); **Advanced Prefs** holds everything else: `ENVARC:` and the ten versions of every setting (277, 278), **RAD: in memory as an experiment** (no longer the main way to keep work, which is now steps 697 and 698), the **hard reset**, a full PC reset through the BIOS (a hidden option; was *Restart (BIOS)* in the Neo menu; the Esc keys of step 697 stay too), modes per GPU class, the warm-restart switch (616). Both windows share **one search** (type *sound* or *zvuk* and both show the place). The menus stay short: **5 to 7 items per menu**, only actions and quick switches; every choice lives in Prefs. Neo menu › Prefs, pull-down Settings › Prefs and Settings › Advanced Prefs; Neo DOS `PREFS`, `PREFS ADVANCED`, `PREFS FIND <word>`. Serbian angle: both windows read the same in Latin and Cyrillic, and the search finds a setting by its Serbian or English name | Amiga Prefs drawer (Workbench 2.0, 1990); System Preferences (Mac OS X, 2001); KDE System Settings with search (KDE 4, 2008); `about:config` as the advanced layer (Firefox, 2004) | 0.8 pm | planned for 1.0, together with step 224 (one theme file) |
| always | Help, the tutorial and *If you are coming from…* updated with every change (owner's rule, 29 November 2026) | | in every step | rule |

### Group 4: themes and skins

A small preview now; HTML demos and videos only at milestones.

| Steps | What | Inspired by (platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 267, 285 | The rest of the **ICE Look** (stipples Q3, loose items Q6, the ICE desk Q7, the Neo QL font Q8, pointer Q9, sounds Q10, keys Q11; the early edition is step 149), SymbOS Look, ICE rules in the dark and high-contrast themes | QL ICE (Eidersoft, 1985), QJump Pointer Environment (1986), SymbOS (2006) | 1.5 pm | planned |
| 375 | Not used: the ICE Look restart planned here first was moved into step 149 | | | moved |
| 304 to 309 | Ambient, Workbench (AROS), AmigaOS 4, Gold Cabinet, GEOS, Spectrum | MorphOS, AmigaOS 3.1 (1994), AmigaOS 4.1 (2008), Neo Geo (1990), GEOS (1986), ZX Spectrum 128 (1986) | 5 pm | planned |
| 316 to 324 | Grey Office, Glass, Retro Window, Clear Grey, Soft Dock, Frost, GEM, MiNT, Press Desk | Windows NT 4.0 (1996), Vista (2007), MATE (2011), Zorin OS (2009), Deepin (2015), Atari GEM (1985), Calamus (1987) | 6 pm | planned (145 is the preview) |
| 312, 328 | CD player skins (Platinum, CDTV, CD32, 3DO) and music widget skins | 3DO (1993), CDTV (1991), Winamp (1997) | 2 pm | planned |
| 370 to 371 | Pointer per theme, 1x, 2x, 3x, editor | Amiga pointer editor (1985) | 2 pm | planned (143 is the first slice) |
| **439** | **Theme Central**: detailed settings and customising of every look, with a small, simple **theme editor** (colours, gadgets) that has an **icon editor** and a **pixel editor**; it takes the place of the step 148 chooser for detailed work | Amiga IconEdit (Workbench, 1985); Kaleidoscope (Mac OS, 1990s); Appearance Manager (Mac OS 8, 1997) | 3 pm | planned |
| **440** | **OS and console time machine**: one click turns the whole desk into the look of a classic system or console era (QL, Amiga, Atari, Mac, Neo Geo and the rest), **every function stays**; it is only a look, through step 438, and the backup (step 361) keeps your chosen look with your settings | Neo's own; Kaleidoscope (Mac OS, 1990s) | 1 pm | planned |
| **441** | **Themes skin the system programs**: a theme can carry skins for Gramophone (the music player first), Disc mode, Meter and Calculator, and **one music visualisation of its own** in its style (QL paper and ink bars, Amiga copper bars, Neo Geo gold sparks) | Winamp skins (1997); Winamp AVS (2000); MilkDrop (2001); projectM (2003) | 2.5 pm | planned |
| 376 to 381 | Console looks, Arcade Hall skins, console support | see [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K27 to K29 | see that page | planned |
| 572 to 576 | Crystal look by DJ Nick (with written permission), per-program look in Theme Central, Dot look with a light strip on the Bar, `VOODOO` egg, slogan of the day ([ADDITIONS-REVIEW.md](ADDITIONS-REVIEW.md)) | Crystal theme by DJ Nick (AmigaOS 4, 2013), MUI (Amiga, 1993), Nothing Phone (1) (2022), 3dfx Voodoo (1996), Commodore and Atari ads (1980s) | 4 pm | planned |

### Group 5: advanced ideas and modern inspirations

In order inside the group: what other parts need comes first (Plan 9 `p9fs` before Guests, Neo Kit before Smart Drop).

| Steps | What | Inspired by (platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 355 to 360 | Window to my Neo, Home Server, Guests, Guardian (crashed drivers restarted), Neo Recipe, Trust colours, permission card, live captions | Friend OS (2014), FlowOS (2020s), HexOS (2024), AnyVM, MINIX 3 (2005), Redox (2015), Theseus (2020), NixOS (2003), Qubes OS (2012), Fuchsia (2016) | 11.5 pm | planned |
| 160 to 167 | `p9fs`, namespaces, Neo Plumber | Plan 9 (Bell Labs, 1992) | 6 pm | planned |
| 190 to 193 | Smart Drop, the Shelf | NeXTSTEP Shelf (1989), RISC OS drag and drop (1987) | 4 pm (this page's estimate) | planned |
| 345 to 354 | Atari ideas, p.OS tidy-up, Amithlon classic session, Neo Anywhere | Atari TOS (1985), FreeMiNT (1998), p.OS (1990s), Amithlon (2002), Amiga Anywhere (2000s) | 29 pm | planned |
| 337 to 338 | Neo for Retro PC (early x86_64, Core 2, older ARM) | | 4 pm | planned |
| 233 to 244 | AxRT (233, AROS programs as Neo programs, after the Linux box), boot menu, Startup Editor, Stack & Tile, scripting bridge, network printing, union folders | Haiku Stack & Tile (2010), ARexx (1987), Plan 9 union mounts (1992) | 22 pm | planned |
| 245 to 250 | Neo DOS: `#?`, `ASSIGN`, `ASK`, `MOUNT SSH:`, `PING` | AmigaDOS (1985), MorphOS (2000s) | 5 pm | planned |
| 251 to 257 | Two web engines, FinalBurn Neo, pixel art mode, Gramophone Production, Lock a folder | FinalBurn Neo (2019), Deluxe Paint (1985) | 16 pm | planned |
| 258 to 266, 268 to 269 | Neo BASIC | SuperBASIC (QL, 1984), Toolkit II (1986), NextBASIC (2017), BASIC 65 (2020), SymbOS (2006) | 19 pm | planned |
| 270 to 273 | Modules checked before use, task groups | OS-9 (Microware, 1979) | 6 pm | planned |
| 274 to 276, 281 to 284 | `NIL:`, `PIPE:`, `TCP:`, `SPEAK`, AutoTune, screen savers, news widget | AmigaDOS handlers (1985), AmRSS (Amiga), Amiga `SPEAK:` (1985) | 10 pm | planned |
| 286 to 291 | Video: FFV1, proxies, AV1 on the Arc, *Convert to…* | Cinelerra (2002), DaVinci Resolve (2010s), MovieShop (Amiga, 1995) | 9 pm | planned |
| 292 to 297 | Arcade Hall | Neo Geo (1990), 3DO (1993), CD32 (1993), EmulationStation (2012), Attract-Mode (2013) | 8 pm | planned |
| 310 to 311, 313 to 315 | Disc mode in Gramophone | 3DO CD Player (1993), CDTV (1991), VLM (Jaguar CD, 1995) | 5 pm | planned |
| 325 to 327, 329 to 330, 332 | Widget mode, media keys, voice commands, pro sound cards | BeOS Replicants (1998), Android widgets (2009), Apple Pro Keyboard (2000) | 11 pm | planned |
| 174 to 189 | DreamCatcher, Together programs, SchoolDesk, Weather, Collection, Spectrum box | Mind maps, OBS (2012), Jitsi (2003), Mixxx (2001), FreeTube (2018) | 34 pm | planned |
| 198 to 205 | Letter, Talk, live files, SchoolDesk class view | YAM (Amiga, 1995), Iris (MorphOS, 2008), WookieChat (Amiga), LocalSend (2022), Veyon | 16 pm | planned |
| 210 to 214 | Map | Organic Maps (2021), OpenStreetMap (2004) | 10 pm | planned |
| 215 to 221 | Mount an ISO by right-click, breadcrumb bar, Clips, emulation in a window | MorphOS (2000s) | 9 pm | planned |
| no number yet | Several monitors and video walls | | 18 pm | planned |
| no number yet | AmigaOS feature set (AROS layer, Zune, Wanderer, Directory Opus 5, FS-UAE) | AmigaOS (1985 to 1994), AROS (1995) | 106 pm | planned |
| no number yet | Classic Mac look and software | System 7 (Apple, 1991), Lisa (1983) | 13 pm | planned |
| 577 to 581 | Offline day and Paper look, time-zoom calendar, Energy page in Meter, Warp3D and MiniGL in the Amiga layer, Neo Everywhere ARM profile (untested until an ARM tester reports) ([ADDITIONS-REVIEW.md](ADDITIONS-REVIEW.md)) | Mudita Pure (2021), BALMUDA Phone (2021), Puma Phone (2010), Warp3D (Haage & Partner, 1998), OLPC XO (2007), Kiwix (2007), Endless OS (2016) | 10 pm | planned |

### Last of all: sound and motion for every theme

On the owner's wish (3 December 2026) these steps come **after everything else on this page**. Details in [THEME-SOUND-MOTION.md](THEME-SOUND-MOTION.md).

| Steps | What | Inspired by (platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 600 to 608 | Animations for every theme: the animation layer, then Yugonostalgia (pushed car, workers' council vote, Galaksija palettes), the Cyrillic look (piglet that turns golden on the spit, Kolo), Roots (Gramophone at 33 and 45), Brass Works (cogs, steam), Retrofuture (scanlines, zine pages), Neo Silver (Platinum Ball), ICE Look (QL palettes, Microdrive), one set for every other theme | Galaksija (1983), Boing Ball (Amiga, 1984), Sinclair QL (1984), steampunk (1987), Technics SL-1200 (1972) | 5.1 pm | planned |
| 609 to 610 | Sound sets for every theme, and animations that follow the music | AHI (Amiga, 1996), PipeWire (2017) | 2.5 pm | **can start: the audio driver's first slice (step 146) is in**, not in the plan for now |
| 611 | Help SR and EN, demo tab, video at a milestone | | 0.3 pm | planned |
| 612 | **Animated backdrops for the looks** (eye candy, the owner's wish of 3 December 2026): a slowly moving backdrop per look (Neo Silver's drifting light, ICE's QL scan, Roots' waving palm and record grooves, the Cyrillic look's Kolo), by GPU class (still on class 0 and on battery, the Calm profile moves little), a menu item and a pull-down entry; it comes **last, after the other steps**, by the owner's rule | Amiga Workbench backdrops (1985), Windows DreamScene (2007), KDE animated wallpapers (2008) | 1.5 pm | planned, at the end |
| no number yet | **Icons with `.info` files** (the owner, 11 December 2026: at the end of 1.0): icon sets, a program's start settings kept in its icon (tool types), and those icons in the backup | Workbench `.info` icons and tool types (Amiga, 1985), MagicWB (1993), NewIcons (1997) | to be estimated | planned, at the end of 1.0 |
| no number yet | **Disk animations and little fun touches** (the owner, 11 December 2026: at the end of 1.0): a drive lamp on each disk icon (green read, amber write), a disk row with MB/s in the Meter (from `IOSTAT`), flying papers while copying, a stick sliding onto the desk and fading out at `DISMOUNT`, a magnifier for `FSCHECK` and `SYSCHECK`; with Effects Full: an optional floppy click while writing (off by default), Dijana lying on a busy disk, flying embroidery in *Ја волим Србију* and a cassette in the Galaksija look. Off and *reduced motion*: only the lamp | Amiga drive LED and floppy sound (1985, 1987), DiskSpeed (Amiga, 1989), Mac Finder copy and eject (1984), Windows 95 flying papers (1995), Galaksija cassette (1983) | to be estimated | planned, at the end of 1.0 |
| 616 | **Warm restart (kexec) and RAD: on the disk** (the owner, 10 December 2026): Neo restarts without the BIOS, so RAD: stays on PCs that clear memory (ECC); Restart (BIOS) in the Neo menu, `RESTART FULL`, a GRUB entry; RAD: to DH0:radkeep/ at shut down when DH0: is a disk | kexec (Linux, 2005), the Amiga's warm reset with RAD: (1988), Windows 8 fast startup (2012) | 0.6 pm | done in QEMU, PR of 10 December 2026; real PC: REAL-PC-TEST 4ai |
| 615 | **Language button on the Bar** (the owner's S-154 test, 4 December 2026): the language gets its own one-click button (S·E, ENG, SRP, СРП) left of Dijana, the clock shows the date; also in the Neo menu, View and the right-click menu | language bar (Windows XP, 2001), input menu (Mac OS X, 2001) | 0.25 pm | done, PR of 4 December 2026 |
| 613 | **Right-click menu, one for the whole system** (the owner, 3 December 2026: "enter them and code them, without fail"): a right click on the desk, a window, a file in Cabinet, a Bar button or a tile opens a small menu of what can be done there; programs and system services add their entries (Open, Info, Crunch, Mount, Convert to…, Translate); keyboard: the Menu key and Shift+F10. Steps 215, 290 and 510 hang their entries on it | Workbench's right mouse button menus (Amiga, 1985), the context menu (Windows 95, 1995), the Services menu (NeXTSTEP, 1989) | 2 pm | first part done (3 December 2026): the desk's menu, a window's menu, Menu key and Shift+F10; entries from Cabinet and programs (Open, Info, Crunch, Translate) come with them |
| 614 | **Menu bar at the top of the screen, Amiga and Mac style** (the owner, 3 December 2026): the front program's menus in one bar along the top (Neo, File, Edit, View, Window, Help), opened by a click or, Amiga style, by holding the right button; Dijana's corner on the left, the time and the language on the right in looks that want it; the pull-down rule of 3 December 2026 (every feature gets a pull-down entry) lands here; a setting keeps the Bar alone for those who prefer it | Workbench screen title bar menus (Amiga, 1985), the Macintosh menu bar (1984), GEM (Atari ST, 1985), BeOS Deskbar (1998) | 3 pm | first part done (3 December 2026): Neo, Window, View, Help at the top, click or right button held, the front window's name on the right, `SETENV menubar off`; programs' own menus (File, Edit) come when programs send them |
| 617 to 619 | **More from MUI 4 and MUI 5 in Neo Kit** (the owner, 10 December 2026: "take everything possible and sensible"): edit in the list, tabs and ToolBar by drag, button sets and sort arrows (617); Lamp, link gadget, one About window (618); background work and one colour picker (619); [LOOK-AND-KIT.md](LOOK-AND-KIT.md) K33 to K40 | MUI 4 (MorphOS and AmigaOS 4, 2005 to 2015), MUI 5 (AmigaOS 3 and 4, 2016 to 2021), MorphOS 3.10 (2018) | 3.5 pm | planned, after steps 222 to 224 and 436 |
| 620 to 623 | **Pick your resident in the Neo menu** (the owner, 10 December 2026: "all residents, with a choice in the menu"): 620 the resident picker (Neo menu › Resident and the pull-down Settings › Resident: Dijana, Mangalica piglet, Cat, Chimpanzee, none; kept in `ENV:resident`; the system logo follows the pick, step 624); 621 the **Mangalica piglet** (curly, sniffs files like truffles, rolls in the Bin, bristles on an error); 622 the **Cat** (sleeps on the Bar, chases the pointer, purrs when a job is done); 623 the **Chimpanzee** (carries tools, "fixes" things, for Neo DOS and the Toolbox). All drawn by us, same seven states as Dijana, own progress-bar touch (PB7), off with *Calm* and *Reduced motion* ([RESIDENTS.md](RESIDENTS.md)) | Clippy and the Office Assistants (Office 97, 1997), Neko (Mac, 1989), BonziBuddy (Windows, 1999, the opposite of what we want: no ads, no data), Tamagotchi (1996) | 3.5 pm | planned, not coded |
| 624 | **The logo follows the resident** (the owner, 10 December 2026: "the logo changes with the chosen resident; the pictures have to be coded too"): for each resident (Dijana, Mangalica piglet, Cat, Chimpanzee) we draw and code the logo set: A, the resident's head in the platinum disc with the blue orbit (Bar head, Neo menu, About, Help); C, a 64 x 64 pixel version for the boot screen; the NB monogram (favicon) stays the same for all. SVG and pixel sheets in `assets/residents/<name>/`, generated by a script like `make-dijana.py`; the system picks the set from `ENV:resident`. With *none* picked, the NB monogram is shown. The project's public brand (README, site, promos) stays Dijana | Clippy changing to other Office Assistants (Office 97, 1997), per-user avatars on the Mac login screen (Mac OS X, 2001) | 1 pm | planned, not coded |

### Group 6: kept apart, not in the 1.0 count

- **Concept hardware**: Neo 500, 2000 and 4000, NeoPocket, the FPGA chips. A future vision, never a blocker for the OS ([CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).
- **AI assistant**: no model from a company's cloud is built in. Ask Neo gets an open model that runs on the computer itself, off until you turn it on: version 1.2, steps 668 to 672 below (the owner, 11 December 2026).
- **AxRT** for AROS programs moved into base Lite on 10 December 2026, step 233 in group 5.
- **Version 1.2, in the plan** (the owner, 10 December 2026): after 1.0 and 1.1, in this order of the table:

| Item | Earlier target |
| --- | --- |
| Live language switching of every open window | 1.5, 2.0 at the latest |
| Neo Studio, Cut, Broadcast (P2), stream across several Neo computers at home | 1.5 |
| Neo Revive for old x86 and ARM computers | 1.5 |
| ReactOS box (experimental) | 2.0 |
| Lite on phones (experimental) | 2.0 |
| Export from Neo Studio to Android and iOS | 2.0 |
| VR and mixed reality through OpenXR and Monado, steps 663 to 667 (the owner, 11 December 2026) | new |
| Neo Assistant: an open model on your own computer for work and web search, steps 668 to 672 (the owner, 11 December 2026) | new |
| Handwriting, touch-first desk, the residents' humour file and assembly where it is measured to help, steps 692 to 695 (the owner, 11 December 2026) | new |

- **Games made at home in Neo**: 1.1, steps 566 to 571, about 24 pm. In 1.0 the Open Games Pack (strategy shelf, steps 560 to 565) runs unchanged in the Linux box; 1.1 ports it natively through SDL on Neo Kit ([GAMES.md](GAMES.md)).
- **Neo Retro i686** (32-bit PCs): only an idea.
- **Browser in 1.2: three web engines, in this order** (the owner, 10 December 2026, revised the same evening). **WebKit first**, as the fastest; **Gecko second**, when a page does not show well; **Chromium third**, as the last fallback, kept as first choice only for the sites where it proves to show pages best (many sites today are made for Chrome). The default search engine is one **without AI answers** that looks like the search of old: **Mojeek** (its own index, no AI answers), with **DuckDuckGo NoAI** (`noai.duckduckgo.com`) as the quick choice in the same menu and a SearXNG server of your own as a further choice (the owner, 10 December 2026, Mojeek made the default). Google is not the default anywhere, in the DeGoogled spirit of the system. No step number yet and not in the 1.0 or 1.1 count; steps 251 to 257 are unchanged. Promo slogans: *End of Web Wars* and *Calm browsing, your rules* (Serbian *Mirno pregledanje, tvoja pravila*, the owner, 12 December 2026; promo only, not a step). Overview of the Browser in 1.0, 1.1 and 1.2: [BROWSER.md](BROWSER.md). Inspired by: Odyssey Web Browser (MorphOS, 2008), Microsoft Edge IE mode (2021), Mojeek (2004), DuckDuckGo NoAI (2025), /e/OS (2020).
- **ARM (Raspberry Pi 5)**: the ARM branch has an untested, unfixed kernel panic; ARM bugs stay "untested, unfixed" until an ARM tester reports.

### Version 1.1: hardware support from 2000 to 2027 (steps 635 to 654)

The owner asked (10 December 2026): review which hardware support is still missing for PCs and ARM boards, first for 2020 to 2027, then for 2000 to 2020, and put it in the 1.1 plan. Every item was checked against [FEATURES.md](FEATURES.md), [STATUS.md](STATUS.md) and this roadmap; what is already planned is not repeated (list under the tables). Docs only, nothing coded. The same rules as steps 626 to 634: **no new programs** (everything lives in Settings, the Bar, Neo DOS, Neo RTG, Sonic Weapon, Cabinet, Arcade or the Linux box), every item gets an icon or a place in the Neo menu plus an entry in the pull-down menu, x86_64 first, ARM as a stub that must build and stays "untested" until an ARM tester reports. Hard cases first go through the Linux driver domain, a native Neo driver later.

#### 2020 to 2027 (steps 635 to 647)

| Step | What | Inspired by (source, platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 635 | **USB4 and Thunderbolt 3, 4 and 5**: hot-plugged PCIe tunnels (NVMe enclosures, docks, external graphics), DisplayPort over USB-C (Alt Mode and USB4 tunnels), the security question *"Trust this device?"* before a new Thunderbolt device may reach memory (through the IOMMU), charger and port power shown through UCSI; Settings › Devices › USB and Thunderbolt (pull-down Settings › Devices), Neo DOS `USB` | Thunderbolt (Intel and Apple, 2011); USB4 (USB-IF, 2019); bolt and boltctl (Linux, 2017) | 2.5 pm | planned for 1.1 |
| 636 | **Power for laptops and desktops**: ACPI battery, charger, lid and power button; screen brightness keys; sleep (S3) and Modern Standby (S0ix) with a clean wake; processor frequency through amd-pstate and Intel HWP; power profiles *Quiet*, *Balanced*, *Full power*; a battery icon on the Bar (only when there is a battery), Settings › Power (pull-down Settings › Power), Neo DOS `POWER`; Dijana curls up and naps while the computer sleeps | power-profiles-daemon (GNOME, 2020); PowerBook Control Strip (Apple, Mac OS, 1994); amd-pstate (AMD, Linux, 2021) | 3 pm | planned for 1.1 |
| 637 | **Touchpads, touch screens and pens**: I2C-HID precision touchpads with two- and three-finger gestures (scroll, switch desks, show all windows), multitouch screens, pens (Wacom and USI 2.0) with pressure in NeoPhoto; Settings › Mouse and touchpad (pull-down Settings › Mouse and touchpad) | libinput (Linux, 2014); Windows Precision Touchpad (Microsoft, 2013); Wacom tablets on the Amiga (1990s) | 2 pm | planned for 1.1 |
| 638 | **Sound on new laptops**: the Intel Sound Open Firmware DSP with SoundWire codecs (most Intel laptops since 2020) and AMD ACP microphones, through the Linux driver domain into Sonic Weapon; Settings › Sound already has the place (pull-down Settings › Sound) | Sound Open Firmware (Intel and the Linux Foundation, 2018); AHI drivers per card (Amiga, 1996) | 1.5 pm | planned for 1.1 |
| 639 | **Cameras**: USB webcams (UVC, also older ones since 2005) and the built-in MIPI cameras of new laptops (Intel IPU6 and IPU7 through libcamera); a small camera dot on the Bar while any program uses it, and the picture never leaves the computer unless you send it; used by Talk, the head pointer (accessibility) and NeoPhoto; Settings › Camera (pull-down Settings › Camera) | libcamera (Linux, 2018); USB Video Class (USB-IF, 2005); camera indicator (Apple, macOS, 2020) | 2 pm | planned for 1.1 |
| 640 | **Game pads on a cable**: Xbox (XInput and GIP), PlayStation DualShock 4 and DualSense (light bar, rumble, adaptive triggers), Switch Pro, 8BitDo and the rest through the SDL mapping list; one test page with every button; the driver under the pad profiles of *Settings › Game controllers* (already planned in GAMES), pull-down Arcade › Game controllers; Bluetooth pads come from step 627 | SDL GameControllerDB (2013); Steam Input (Valve, 2015); Amiga CD32 pad (Commodore, 1993) | 1.5 pm | planned for 1.1 |
| 641 | **Security chips**: TPM 2.0 (measured start, keys for Strongroom kept in the chip), fingerprint readers through libfprint for log-in and Strongroom, FIDO2 security keys (YubiKey class) for log-in; Settings › Security (pull-down Settings › Security) | TPM 2.0 (Trusted Computing Group, 2014); libfprint (freedesktop.org, 2007); FIDO2 (FIDO Alliance, 2018) | 2 pm | planned for 1.1 |
| 642 | **NPU, local only and off by default**: the neural units of new processors (Intel AI Boost from Meteor Lake, 2023; AMD XDNA and XDNA 2 in Ryzen AI, 2023 to 2024) through their open Linux drivers, used only on the computer for the translator (LibreTranslate and Argos), voice typing and picture clean-up, with the processor or graphics card as fallback; nothing goes to a cloud; Settings › Processor shows the NPU (pull-down Settings › Processor) | OpenVINO (Intel, 2018); Neural Engine (Apple, iPhone, 2017); Argos Translate (2020) | 2 pm | planned for 1.1 |
| 643 | **The Raspberry Pi 5 family as a full board** (ARM): the RP1 chip (Ethernet, USB, GPIO), V3D 7 graphics through Mesa v3dv (Vulkan), NVMe on the PCIe connector (HATs), microSD start, the fan and the power button; Pi 5 (2023, 2 to 16 GB), Pi 500 (2024), Compute Module 5 (2024); Settings › This computer shows the board; untested until an ARM tester reports | Raspberry Pi OS (Raspberry Pi, 2012); AmigaOS 4 board support for the Sam440 (ACube, 2008) | 3 pm | planned for 1.1, ARM untested |
| 644 | **Other ARM computers** (ARM): RK3588 boards (Orange Pi 5, Radxa ROCK 5, 2022 to 2023) with the open Mali G610 driver Panthor; ARM computers that start the standard way (UEFI and ACPI, Arm SystemReady): Ampere Altra workstations and, experimental, Snapdragon X laptops (2024); untested until an ARM tester reports | Armbian (2013); Arm SystemReady (Arm, 2020); Panthor (Collabora, Linux, 2024) | 3 pm | planned for 1.1, ARM untested |
| 645 | **Memory and board health**: ECC memory reporting (corrected and uncorrected errors, which module, for the WRX80 with ECC RDIMMs), memory modules read from SPD (DDR4, DDR5, speed, timings), fan curves on boards that allow it, and board and keyboard lights through an OpenRGB-style service (one colour per look, off by default); Caretaker shows it, Settings › This computer (pull-down Settings › This computer), Neo DOS `MEM ECC` | EDAC (Linux, 2006); CPU-Z (2000); lm-sensors fancontrol (Linux, 1998); OpenRGB (2019) | 2 pm | planned for 1.1 |
| 646 | **Card readers and soldered storage**: SD and microSD card readers (PCI SDHCI, Realtek and Genesys readers, USB readers), SD Express (2018), eMMC and UFS in light laptops and boards; a card shows as a desk icon like any disk | SD card (SanDisk, Panasonic and Toshiba, 1999); the CF slot of the Amiga 600 and 1200 (PCMCIA, Commodore, 1992) | 1.5 pm | planned for 1.1 |
| 647 | **Scanners without drivers**: network and USB scanners that speak eSCL (AirScan) or WSD, found by themselves; File › Scan in NeoPhoto and Pero, the picture lands in Documents; SANE as an optional package for older scanners | sane-airscan (Linux, 2020); SANE (1996); Image Capture (Apple, Mac OS X, 2002) | 1.5 pm | planned for 1.1 |

#### 2000 to 2020 (steps 648 to 654)

| Step | What | Inspired by (source, platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 648 | **USB 1.1 and 2.0 controllers**: UHCI, OHCI and EHCI (boards before about 2012), so USB keyboards, mice and sticks work without the firmware's legacy emulation; today the system has xHCI only | Poseidon USB stack (Amiga, 2002); Linux USB (1999) | 2 pm | planned for 1.1 |
| 649 | **Graphics from 2010 to 2020**: Intel HD and UHD Graphics (Sandy Bridge to Comet Lake, including the UHD 630 of the Intel 10th generation target), AMD GCN 1 to 5 (Radeon HD 7000 to Vega, and the Vega graphics in Ryzen APUs) and RDNA 1 (RX 5000), NVIDIA Kepler to Turing through nouveau and NVK; Neo RTG profiles per family, Vulkan where Mesa has it, OpenGL otherwise; Settings › Screen › Card profile | Mesa (1993); Picasso96 (Amiga, 1996); NVK (Mesa, 2024) | 3 pm | planned for 1.1 |
| 650 | **Older wired network cards**: Realtek RTL8139 and early RTL8169 and RTL8168, Intel PRO/100 (e100), Broadcom NetXtreme (tg3), Atheros and Qualcomm (atl1c, alx), Marvell Yukon (sky2), NVIDIA nForce (forcedeth); same `NET` and the Wi-Fi box as step 625 | SANA-II drivers (Amiga, 1992); Linux network drivers of Donald Becker (1990s) | 2 pm | planned for 1.1 |
| 651 | **Older Wi-Fi cards and USB sticks**: Intel Wireless 3945 to 9260, Atheros (ath5k, ath9k, ath10k), Broadcom (brcmfmac; cards that need firmware we may not ship ask you to fetch it), Realtek USB sticks (RTL8188, RTL8192, RTL8812); WPA2, WPA3 where the card can; through the Linux driver box | iwlwifi (Intel, Linux, 2008); ath9k (Atheros, Linux, 2008); Miami (Amiga TCP/IP, 1997) | 2 pm | planned for 1.1 |
| 652 | **FireWire (IEEE 1394)**: PCI and PCIe FireWire cards (OHCI), FireWire sound cards for musicians (Focusrite Saffire, RME Fireface, M-Audio, Echo) through the ALSA FireWire drivers into Sonic Weapon, DV camcorders captured into NeoFilm, old FireWire disks | FireWire (Apple, 1995); ALSA FireWire drivers (Takashi Sakamoto, Linux, 2014); iMovie DV capture (Apple, 1999) | 2 pm | planned for 1.1 |
| 653 | **Floppies and old removable disks**: USB floppy drives (UFI) shown as `DF0:` the Amiga way, Greaseweazle and KryoFlux readers to make ADF images of Amiga disks and IMG images of PC disks, Iomega Zip and LS-120 over USB and ATAPI | Amiga `DF0:` (Commodore, 1985); KryoFlux (2009); Greaseweazle (Keir Fraser, 2019) | 1.5 pm | planned for 1.1 |
| 654 | **Serial and parallel ports**: 16550 serial ports, the LPT printer port, USB serial adapters (FTDI, CH340, PL2303) as `SER:` and `PAR:` like AmigaDOS; a terminal mode in Neo DOS (`TERM SER:`) for Arduino, ESP32 and a null-modem cable to a retro computer | AmigaDOS `SER:` and `PAR:` (Commodore, 1985); NComm (Amiga, 1990s); HyperTerminal (Windows 95, 1995) | 1 pm | planned for 1.1 |
| | **Steps 635 to 654** | | **41 pm** | |

**Already planned, so not added again:** LAN and Wi-Fi 6, 6E and 7, 2.5 and 10 GbE (step 625), Bluetooth 5.x (627, 628), HDR (629), the newest Intel and AMD processors with P and E cores (633), Intel Arc, AMD RDNA 3 and 4 and NVIDIA (634), NVMe (298 to 303), USB 3 (xHCI) and hubs (done), HDA, AC'97, USB Audio and HDMI audio (146, 331), USB MIDI (Sonic Weapon), high refresh and VRR ([EYE-CANDY.md](EYE-CANDY.md) E32), device firmware through fwupd (229 to 232), IDE/PATA (410), SCSI/SAS (411), optical drives (310), old graphics GeForce 6 and 7, Radeon X1000 and Intel GMA (338), old processors and the Pi 3 and 4 (337, 338).

**Left out on purpose:** native drivers for ISA Sound Blaster cards (no board has had an ISA slot for about twenty years; DOSBox and 86Box emulate the SB16 and AWE32 in Arcade, see [REQUIREMENTS.md](REQUIREMENTS.md)); 3dfx, AGP and plain PCI graphics (boot framebuffer only, decided 29 November 2026); Apple Silicon (the owner's call); DisplayLink docks (closed driver).

Serbian angle: the null-modem cable of step 654 can talk to a **Galaksija** replica (Voja Antonić, Yugoslavia, 1983); `DF0:` (step 653) reads the Amiga floppies that went round Belgrade and Novi Sad in the 1990s; the battery and the camera dot speak Serbian Latin and Cyrillic from the first day.

### Version 1.1: tuned for high-end processors and graphics cards (steps 658 to 662)

The owner asked (11 December 2026): *"for 1.1, optimisation for modern high-end AMD, Intel and ARM processors and graphics cards"*. Steps 633 and 634 (end of 1.0) make the newest chips **work** and pick the right instruction level; steps 658 to 662 make them **fly**: they use many cores, big caches, wide vector units and strong graphics cards the way their makers meant. Docs only, nothing coded. Same rules as steps 635 to 654: no new programs, every item gets an icon or a place in the Neo menu plus an entry in the pull-down menu, x86_64 first, ARM untested until an ARM tester reports. Nothing here overclocks or goes past the limits set in the firmware.

| Step | What | Inspired by (source, platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 658 | **Many cores and chiplets**: the scheduler knows the shape of the processor: CCDs and CCXs that share an L3 cache (AMD Ryzen, Threadripper and EPYC), Intel P and E cores with Thread Director hints, SMT pairs, and NUMA nodes (on top of step 300). A program's threads stay on one cache island when they talk a lot, and spread out when they work alone; a long build or a video export gets all cores, the desk keeps one core free so it never stutters. Settings › Processor › Cores shows the map (pull-down Settings › Processor); Neo DOS `CPU MAP` | BeOS pervasive multithreading (Be, 1995); Linux scheduler domains (2004) and EEVDF (2023); Intel Thread Director (Intel and Microsoft, 2021) | 3 pm | planned for 1.1 |
| 659 | **Wide vectors in the programs that need them**: Crunch, NeoPhoto filters, NeoFilm export, Sonic Weapon effects, the translator and the local assistant (step 668) get fast paths for AVX2, AVX-512 and AVX10 (x86) and Neon, SVE2 and SME (ARM), picked at start by what the processor says it has (CPUID, step 633), always with a plain fallback; the system itself is built with LTO, PGO and BOLT for each x86-64 level. About › This computer says which fast paths are on | Clear Linux function multiversioning (Intel, 2015); LLVM BOLT (2018); SLEEF vector maths (2016); the 68881 and 68882 FPU builds of Amiga programs (1980s) | 2.5 pm | planned for 1.1 |
| 660 | **High-end ARM processors** (ARM): Cortex-X925 and A725 (2024), Neoverse V2 and V3 (Ampere, NVIDIA Grace, 2023 to 2024) and Snapdragon X (Oryon, 2024); big and small cores through Energy Aware Scheduling, the frequency driver (CPPC), SVE2 and SME from step 659, large pages; untested until an ARM tester reports | Energy Aware Scheduling (Arm and Linux, 2019); big.LITTLE (Arm, 2011); System76 Thelio Astra (Ampere workstation, 2024) | 2.5 pm | planned for 1.1, ARM untested |
| 661 | **Strong graphics cards to the full**: through the open drivers (Mesa RADV, ANV and Xe for Intel Arc, NVK, Panthor on ARM): Vulkan 1.4, async compute queues, a shader cache on disk so a game starts fast the second time, Resizable BAR for large uploads (on the owner's WRX80 it is already on), the video engines for AV1, HEVC and H.264 (Vulkan Video and VA-API) in NeoFilm, Album and the screen recorder; two cards at once (the screen on one, video export or the local assistant on the other); GPU compute for NeoPhoto filters and for step 668. Settings › Screen › Card profile (pull-down Settings › Screen) | the Amiga Blitter that took work off the CPU (Commodore, 1985); Mesa ACO shader compiler (Valve, 2019); Vulkan Video (Khronos, 2022) | 3 pm | planned for 1.1 |
| 662 | **Measure, do not guess**: a *Speed* tab in Meter runs short tests (cores, memory, disk, graphics, video engine) before and after a profile, keeps the numbers and shows them as bars; Caretaker suggests a profile when the numbers say so; heat and power limits are watched and the system slows down by itself before the firmware has to; Neo DOS `BENCH` | SysSpeed and AIBB (Amiga, 1990s); Phoronix Test Suite (2008) | 1 pm | planned for 1.1 |
| | **Steps 658 to 662** | | **12 pm** | |

Serbian angle: the *Speed* tab can show, just for fun, *"how many Galaksijas"* the computer is (Galaksija, Voja Antonić, Yugoslavia, 1983, Z80 at about 3 MHz); every name in Settings and Meter is in Serbian Latin and Cyrillic from the first day.

### Version 1.2: VR and mixed reality (steps 663 to 667)

The owner asked (11 December 2026): *"VR and mixed reality support, as far as open source exists for the most used headsets and sets; how can existing programs use it?"* The answer is **OpenXR**, the open Khronos standard, and **Monado**, the open OpenXR runtime (Collabora, Boost licence) that Android XR, Pico and Qualcomm also build on. Neo carries Monado in the Linux driver domain and talks OpenXR to the programs; no closed runtime (SteamVR, Meta) is shipped. Docs only, nothing coded, no step before 1.2. No new program: the headset lives in Settings, on the Bar and in Neo DOS, and existing programs get a VR mode.

What open source reaches today (checked 11 December 2026 against the community list on vronlinux.org; it changes often and is checked again before coding):

| Headset | Open way in Neo | State today |
| --- | --- | --- |
| Valve Index, HTC Vive, Vive Pro 2 | Monado, native (lighthouse tracking) | works well |
| Bigscreen Beyond 1, 2 and 2e | Monado, native | works after kernel patches |
| Pimax 5K, 8K, Crystal Light | Monado, native | works or partial, kernel patches |
| Meta Quest 2, 3, 3S and Pro, Pico 4 and 4 Ultra | **WiVRn** (GPLv3) or **ALVR** (MIT): the picture is streamed over Wi-Fi or a cable from the PC to the headset | works well; the most used headsets of today |
| PlayStation VR2 (with Sony's PC adapter) | Monado, native driver | partial |
| Oculus Rift CV1 and Rift S | Monado with OpenHMD | partial |
| Windows Mixed Reality (HP Reverb G2, Lenovo Explorer) | community drivers | partial or not yet |
| Xreal and similar glasses (a screen in front of the eyes) | Monado and a plain extra screen | works as a screen, tracking partial |
| Steam Frame (Valve, 2026) and Apple Vision Pro | no open way confirmed | to be checked; not promised |

| Step | What | Inspired by (source, platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 663 | **The headset as a device**: Monado and the OpenXR loader in the Linux driver domain; native drivers for lighthouse headsets, WiVRn and ALVR for Quest and Pico over Wi-Fi 6 and 7 (step 625) or a cable; the room set-up (floor height, play area, guardian) once; a headset icon on the Bar while it is on; Settings › VR and mixed reality (pull-down Settings › VR); Neo DOS `XR` | Monado (Collabora, 2019); OpenXR 1.0 (Khronos, 2019); OpenHMD (2013) | 3 pm | planned for 1.2 |
| 664 | **Your desk in the headset**: every Neo window can float in the room, be made large like a cinema screen or pinned to a wall; the Bar and the Neo menu follow your left hand; mouse and keyboard keep working, hand tracking and controllers point and click; in mixed reality (passthrough) the windows stand in your real room. Programs need no change: Neo Kit gives them this for free | xrdesktop (Collabora, 2019); Stardust XR (2021); SimulaVR (2017) | 4 pm | planned for 1.2 |
| 665 | **A VR mode for the programs that gain from it**: Arcade puts an emulator into a virtual arcade cabinet or living room; Album and NeoFilm play 180° and 360° photos and films; Map shows terrain in 3D; NeoPhoto views panoramas; Neo BASIC gets `XR` commands so children can build a small VR world; Neo School opens a 3D model of the solar system. Each is an entry in the program's View menu (pull-down View › In the headset) | Virtuality arcade machines, built on the Amiga 3000 (W Industries, 1991); Bigscreen virtual cinema (2016) | 4 pm | planned for 1.2 |
| 666 | **Games in VR through the Linux box**: OpenXR games run in the Linux box with Proton where needed; Steam and SteamVR only when the user installs them on their own (as for Steam in the Linux box); open VR games first (the Open Games Pack) | Proton (Valve, 2018); OpenComposite (2019, runs OpenVR games on OpenXR) | 2 pm | planned for 1.2 |
| 667 | **For developers and for comfort**: an OpenXR page in the Application SDK (1.1) with a small sample in Rust and in Neo BASIC; comfort settings (snap turn, vignette, seated mode, a break reminder, and children under 12 only with a parent's choice, as the makers advise); everything in Serbian and English | OpenXR SDK samples (Khronos, 2019); Godot XR tools (2020) | 1 pm | planned for 1.2 |
| | **Steps 663 to 667** | | **14 pm** | |

How existing programs use it (the owner's question): **without any change**, every window can be shown in the headset (step 664). **With a small change**, a program adds a VR view through the Neo Kit XR layer and its View menu (step 665); the Application SDK shows how in a few lines (step 667). Programs from the Linux box speak OpenXR to Monado directly.

Serbian angle: a *virtual Galaksija* in Arcade, where you sit at the 1983 computer in a Belgrade room of the 1980s; a VR walk through Neo School's history lesson (Studenica, Viminacium, the Petrovaradin fortress, in 3D models that are free to use); all VR menus in Serbian Latin and Cyrillic.

### Version 1.2: Neo Assistant, an open model on your own computer (steps 668 to 672)

The owner asked (11 December 2026): *"the best open, open-source AI model as an optional assistant for work and web search: ours, offline, not forced on us by websites"*. The assistant is **Ask Neo**, the program that is already planned (help, voice, search); it gets an open language model that runs on the computer itself. **Off until you turn it on.** No account, no cloud, nothing is sent anywhere; it works without the internet, and web search is a separate switch. No model from a company's cloud is built in.

| Step | What | Inspired by (source, platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 668 | **The engine and the model**: llama.cpp (MIT) with its Vulkan back end, so the same build runs on Intel Arc, AMD and NVIDIA (open drivers), on the NPU where one exists (step 642), or on the processor alone; models in the open GGUF format in `LIBS:models/`; a model is a package you add or remove like a program. Size by memory: **small** (about 4 to 8 billion parameters) for 8 to 16 GB, **medium** (about 20 to 35 billion, mixture-of-experts models run well on the processor) for 32 GB and more, such as the owner's 64 GB Threadripper with the 12 GB Arc B580 | llama.cpp (Georgi Gerganov, 2023); GGUF (2023); Ollama (2023) | 3 pm | planned for 1.2 |
| 669 | **Which model: the best truly open one, chosen by test**: the rule is an open licence (Apache 2.0 or MIT), weights we may ship on the ISO, and, where it is good enough, open training data too. Candidates today: **OLMo** (Ai2, fully open: weights, data and code, Apache 2.0) and **Apertus** (Swiss AI, 2025, fully open, more than a thousand languages; Serbian to be confirmed in our test) as the default for openness; **Qwen** (Apache 2.0) and **gpt-oss** (Apache 2.0) as stronger open-weight choices. Models change every few months, so the pick is made at 1.2 by our own test in **Serbian and English** (writing, summary, Neo help, search answers), and the result is published | OLMo (Allen Institute for AI, 2024); Apertus (EPFL, ETH Zurich and CSCS, 2025); the Open Source AI Definition (OSI, 2024) | 2 pm | planned for 1.2 |
| 670 | **Help with your work, at four levels**: *Off* (default), *Hint*, *Explain*, *Work with me* (it may act only after you approve each step). It sees only the window you show it (the menu bar says what it sees); it works through the program ports (the ARexx-style Lux ports of every program), so it can tell Abacus to add a column or Cabinet to rename photos, and every change goes to Caretaker's log and can be undone. Profiles: a child gets *Hint* at most, a school test turns it off (1.1 user profiles) | ARexx (William Hawes, Amiga, 1987); AppleScript (Apple, Mac, 1993); the Model Context Protocol, an open standard for tools (2024) | 3 pm | planned for 1.2 |
| 671 | **Web search that is yours**: when you allow it, Ask Neo searches through the browser's own search engine (Mojeek by default, DuckDuckGo NoAI or your SearXNG server), reads the pages on your computer and answers with **links to the sources**; only the search words leave the computer. The browser gets *Hide AI boxes on pages*: chat bubbles and AI answers that websites push in are hidden, so the only assistant is the one you chose | SearXNG (2021); Perplexica (2024, open answer engine); uBlock Origin filter lists (2014) | 2 pm | planned for 1.2 |
| 672 | **Where you find it**: a Dijana button in the Neo menu and the pull-down Help › Ask Neo, a right click on selected text or a file (*Ask Neo about this*, *Summarise*, *Translate*, next to the translator), a key (Win+Space), voice through SPEAK; Neo DOS `ASK "question"`; Settings › Assistant shows the model, its licence, its size, and a single big *Off* switch | Spotlight (Apple, 2005); Amiga `SPEAK:` (1985); KDE KRunner (2008) | 1 pm | planned for 1.2 |
| | **Steps 668 to 672** | | **11 pm** | |

Serbian angle: Serbian first, Latin and Cyrillic, with a Serbian test set (school texts, public administration, Vukajlija-style slang only if the user turns it on); open Serbian language resources (for example the CLASSLA tools and the Serbian corpora of the University of Belgrade) are welcome for the test; Dijana carries the answers, so the assistant has a familiar face, not a brand.

### Version 1.2: handwriting, touch, the residents' humour and assembly (steps 692 to 695)

The owner asked (11 December 2026): *"Put handwriting into 1.2 if it is not too complicated. Add touchscreen, a humour base for the mascots, assembler."* Docs only, nothing coded. Same rules as for 663 to 672: no new program, every item gets an icon or a place in the Neo menu and a pull-down entry, x86_64 first, ARM untested until an ARM tester reports.

**Is handwriting too complicated for 1.2?** Not if it comes in two parts. Letters and short words written into a writing pad that learns your hand are a known, small job (CellWriter did it on Linux in 2007 with no cloud): about 2 pm. Free cursive lines and whole notes need a small open recognition model trained for Serbian Latin and Cyrillic, and there is little open Serbian handwriting data to train it with: about 3 pm more, and that half **may move to a later version** if our test shows it is not good enough. So step 692 stays in 1.2, with its second half marked *can move*.

| Step | What | Inspired by (source, platform, year) | About | State |
| --- | --- | --- | --- | --- |
| 692 | **Handwriting**: part 1, a writing pad (in the on-screen keyboard of step 693 and in Settings › Touch and pen) where you write letters or a word with a finger or a pen and it becomes text in any program; it learns your hand from a few samples; Serbian Latin and Cyrillic from the start, with the Serbian dictionary for word guesses; gestures for space, delete and new line. Part 2, *can move to a later version*: write freely in Quill or Notes and the line becomes text, through a small open model (TrOCR class, MIT licence) run on the computer itself, never in a cloud; the ink is kept beside the text. Neo DOS `HANDWRITING` shows the state and trains | Apple Newton MessagePad (Apple, 1993); Graffiti (Palm, 1996); CellWriter (Linux, 2007); TrOCR (Microsoft Research, 2021, MIT licence) | 5 pm (2 + 3) | planned for 1.2, part 2 can move |
| 693 | **A desk for touch screens**: on the drivers of step 637 (1.1) the desk becomes good to use by finger: bigger targets on their own while you touch and back when you take the mouse; a long press is a right click (step 613); swipes from the left edge open the Neo menu, from the bottom the Bar, from the top the menu bar; drag windows and screens by finger (the Amiga screen drag included); pinch to zoom in Album, Map, NeoPhoto and Quill; an on-screen keyboard with Serbian Latin, Cyrillic and English layouts and the writing pad of step 692. **The mouse and keyboard always keep working**, as the fallback and the main way for those who prefer them. Settings › Touch and pen (pull-down Settings › Touch and pen); Neo DOS `TOUCH`, `TOUCH CALIBRATE` | HP-150 touch screen (Hewlett-Packard, 1983); iPhone multitouch (Apple, 2007); Windows 8 touch (Microsoft, 2012); GNOME on-screen keyboard (Linux, 2000s, to be checked) | 3 pm | planned for 1.2 |
| 694 | **The residents' humour file**: one plain text file per language (`S:humor/sr.txt` and `en.txt`, your own copy in `ENVARC:humor/`), one sentence per line, with optional tags for the resident (`[dijana]`, `[mangulica]`, `[cat]`, `[chimp]`) and the moment (`[bin]`, `[start]`, `[copy]`, `[error]`, `[night]`, `[silly]`). When **Humor** is on, the chosen resident (step 620) says a line in its bubble at fitting moments, at most once every few minutes. You edit the file in Quill or any text editor, or with `HUMOR ADD "..."`; `HUMOR` says one line, `HUMOR OFF` stops them. Silly mode ([EASTER-EGGS.md](EASTER-EGGS.md)) draws its lines from the same file. The easter-egg rules hold: one switch stops all jokes, never during a school test or full-screen work, a child profile shows only lines marked `[kids]`. Neo menu › Humor and the pull-down Settings › Fun › Humor | `fortune` (Unix V7, 1979); Talking Moose (Mac, 1986); `SAY` (Amiga Workbench 1.x, 1985) | 1 pm | planned for 1.2 |
| 695 | **Assembly where measuring shows it helps**: Rust stays the main language. Neo already has small assembly pieces for the start and the interrupts (`fortress/src/arch/x86_64/boot.S` and `isr.S`). In 1.2 we **measure first** (`PROFILE` with the processor's counters and the time stamp counter) and write a hand-made assembly path only where it wins clearly over Rust with intrinsics: the interrupt and system-call entry and exit, the task switch, copying and filling memory (`rep movsb` on processors that do it fast), the start-up entry points. Each piece keeps a Rust twin, a test that compares both, and the measurement in the docs; ARM gets its version later (untested until an ARM tester reports). Meter › Speed shows which paths are in use | AmigaOS Exec in 68000 assembly (Commodore, 1985); MenuetOS (2000) and KolibriOS (2004), systems in assembly; the Linux `entry_64.S` (2008) | 1.5 pm | planned for 1.2, after measuring |
| | **Steps 692 to 695** | | **10.5 pm** | |

Serbian angle: the writing pad knows *đ, ž, č, ć, š* and every Cyrillic letter, and learns the school handwriting of Serbian primers; the humour file starts with our own lines in Serbian (Čika Bre of the Cyrillic look, original lines in the spirit of the folk Ero tales), never copied from websites; touch layouts for Serbian Latin and Cyrillic.

## Inspirations → steps

Every inspiration that is in the plan, with the steps that use it. Years and authors marked "to be checked" on the topic pages stay so here.

| Source | Platform | Year | Steps | Group |
| --- | --- | --- | --- | --- |
| AmigaOS Exec, tasks and messages | Amiga | 1985 | threads on every processor, 206, 268 to 269 | 1, 2, 5 |
| Ctrl+Amiga+Amiga reset | Amiga | 1985 | 138 | 1 |
| Guru Meditation | Amiga | 1985 | 144 | 1 |
| `T:` in `RAM:` | Amiga | 1985 | 141 | 1 |
| `ENV:` and `ENVARC:` | AmigaOS 2.0 | 1990 | 134 to 136 (done), 148, 277 to 278 | 1, 3 |
| `$VER:` and `VERSION` | AmigaOS | 1985, 1990 | 137 (done) | done |
| AmigaDOS handlers `NIL:`, `PIPE:`, `SPEAK:` | Amiga | 1985 | 274 to 276 | 5 |
| AmigaDOS `ASSIGN`, `#?`, templates | Amiga | 1985 | 245 to 250 | 5 |
| Screen drag, slide into the Bar | Amiga | 1985 | 128 to 129 (done) | done |
| Early Startup Control | Amiga Kickstart 2.0 | 1990 | **148** | 1 |
| AmigaGuide | Amiga | 1992 | 142, 366 to 369 | 1, 2 |
| Locale | AmigaOS 2.1 | 1992 | 372 to 374 | 2 |
| AHI | Amiga | 1996 | 146, 331 to 332 | 1, 5 |
| CyberGraphX, Picasso96 (RTG) | Amiga | 1995, 1996 | 333 to 336 | 1 |
| FFS, SFS, PFS3 | Amiga | 1988, 1998, 1990s | 339 to 344 | 1 |
| MUI, MagicWB | Amiga | 1993 | 222 to 228 | 2 |
| MUI frames and buttons for every window (Stefan Stuntz); Aqua; KDE Plasma 5 Breeze; Windows 11 corners; libadwaita | Amiga, Mac OS X, Linux, Windows | 1993, 2001, 2014, 2021, 2022 | **696** | 2 |
| Workbench 3.1, AROS | Amiga, open source | 1994, 1995 | 305 | 4 |
| AmigaOS 4.1, Reaction | Amiga | 2008 | 304 | 4 |
| ARexx | Amiga | 1987 | 233 to 244 | 5 |
| YAM, WookieChat | Amiga | 1995, 2000s | 198 to 202 | 5 |
| MovieShop, VLab Motion | Amiga | 1995 | 286 to 291 | 5 |
| CDTV, CD32 | Amiga | 1991, 1993 | 292 to 297, 310 to 315 | 4, 5 |
| AmigaOS feature set (Zune, Wanderer, DOpus 5, FS-UAE) | Amiga | 1985 to 1994 | no number yet | 5 |
| Ambient, Grunch, Iris, ISO mount, Clips | MorphOS | 2000s, about 2012 | 215 to 221, 279 to 280, 304 | 3, 4, 5 |
| p.OS, Amithlon, Amiga Anywhere | Amiga | 1990s, 2002, 2000s | 351 to 354 | 5 |
| SuperBASIC, QDOS keys | Sinclair QL | 1984 | 258 to 266 | 5 |
| QL reset button | Sinclair QL | 1984 | **149** | 1 |
| ICE | Sinclair QL | 1985 | **149**, 267, 285 | 1, 4 |
| Pointer Environment | Sinclair QL | 1986 | **149**, 267 | 1, 4 |
| Login screen session menu | Linux (GDM, LightDM) | 2000s | **148**, **438** | 1 |
| Session restore, Resume | GNOME, KDE, Mac OS X | 2000s, 2011 | **438** | 1 |
| AmigaDOS `AVAIL` (CHIP and FAST) | Amiga | 1985 | **442** | 1 |
| MUI animated images, Workbench gauge | Amiga | 1985, 1990s | **443** | 2 |
| IconEdit, Kaleidoscope, Appearance Manager | Amiga, Mac OS | 1985, 1990s, 1997 | **439**, **440** | 4 |
| Winamp skins and AVS, MilkDrop, projectM | Windows, Linux | 1997 to 2003 | **441** | 4 |
| Toolkit II | Sinclair QL | 1986 | 258 to 266 | 5 |
| ZX Spectrum 128, Spectrum Next, NextBASIC | Sinclair, Spectrum Next | 1986, 2017 | 258 to 266, 308 | 4, 5 |
| BASIC 65 | MEGA65 | 2020 | 258 to 266 | 5 |
| SymbOS | Amstrad CPC | 2006 | 267, 269 | 4, 5 |
| GEOS | Commodore 64 | 1986 | 307 | 4 |
| OS-9 | Microware | 1979 | 270 to 273 | 5 |
| Atari TOS and GEM, FreeMiNT, N.AES, Calamus | Atari ST | 1985, 1998, 1987 | 322 to 324, 345 to 350 | 4, 5 |
| Lisa Office System, System 7, Platinum | Apple | 1983, 1991, 1997 | 139, Neo Silver, First Desk | 1, 4 |
| Time Machine | Apple | 2007 | 361 to 365 | 3 |
| Pro Keyboard media keys | Apple | 2000 | 329 to 330 | 5 |
| BeOS Replicants, Deskbar | BeOS | 1998, 1996 | 147, 206 to 209, 325 to 327 | 1, 2, 5 |
| Haiku Stack & Tile | Haiku | 2010 | 233 to 244 | 5 |
| RISC OS iconbar, errors, drag and drop | Acorn | 1987 | 144, 190 to 193, 206 to 209 | 1, 2, 5 |
| NeXTSTEP Shelf | NeXT | 1989 | 190 to 193 | 5 |
| Plan 9 | Bell Labs | 1992 | 160 to 167, 298 to 303 | 1, 5 |
| io_uring | Linux | 2019 | 298 to 303 | 1 |
| ALSA, PipeWire | Linux | 1998, 2017 | 146, 331 | 1 |
| GNOME 2, MATE, Zorin OS, Ubuntu Dock, Deepin | Linux | 2002 to 2017 | 145, 319 to 321 | 1, 4 |
| Windows NT 4.0, 2000, 3.1, 95, ME, Vista, 7 | Microsoft | 1992 to 2009 | 145, 316 to 318 | 1, 4 |
| Neo Geo MVS and AES | SNK | 1990 | 292 to 297, 306 | 4, 5 |
| 3DO | The 3DO Company | 1993 | 292 to 297, 310 to 315 | 4, 5 |
| EmulationStation, Attract-Mode | Linux | 2012, 2013 | 292 to 297 | 5 |
| Winamp, AmigaAMP | Windows, Amiga | 1997 | 327 to 328 | 4, 5 |
| Android widgets, Live Caption | Google | 2009, 2019 | 325, 360 | 5 |
| Friend OS, FlowOS | web | 2014, 2020s | 355 | 5 |
| HexOS | Eshtek | 2024 | 356 | 5 |
| AnyVM | | 2020s | 357 | 5 |
| MINIX 3, Redox, Theseus | | 2005, 2015, 2020 | 358 | 5 |
| NixOS | | 2003 | 358 | 5 |
| Qubes OS | | 2012 | 359 | 5 |
| Fuchsia | Google | 2016 | 359 | 5 |
| Dreamweaver, MetalWeb, RocketCake | | 1997, 2000s | 194 to 197 | 2 |
| LocalSend, Veyon | | 2022, 2010s | 201 to 205 | 5 |
| Organic Maps, OpenStreetMap | | 2021, 2004 | 210 to 214 | 5 |
| Cinelerra, DaVinci Resolve | Linux, Blackmagic | 2002, 2010s | 286 to 291 | 5 |
| WCAG 2.0, AT-SPI2 and Orca | W3C, GNOME | 2008 | 150 to 159 | 2 |
| Flatpak | Linux | 2015 | 168 to 173 | 2 |
| fwupd | Linux | 2015 | 229 to 232 | 2 |
| Thunderbolt, USB4 | Intel and Apple, USB-IF | 2011, 2019 | 635 | 6 (1.1) |
| power-profiles-daemon, amd-pstate | GNOME, Linux | 2020, 2021 | 636 | 6 (1.1) |
| libinput, libcamera | Linux | 2014, 2018 | 637, 639 | 6 (1.1) |
| Sound Open Firmware | Intel, Linux Foundation | 2018 | 638 | 6 (1.1) |
| SDL GameControllerDB | SDL | 2013 | 640 | 6 (1.1) |
| TPM 2.0, FIDO2 | TCG, FIDO Alliance | 2014, 2018 | 641 | 6 (1.1) |
| OpenVINO | Intel | 2018 | 642 | 6 (1.1) |
| Arm SystemReady, Armbian | Arm, Linux | 2020, 2013 | 643, 644 | 6 (1.1) |
| EDAC, OpenRGB | Linux | 2006, 2019 | 645 | 6 (1.1) |
| sane-airscan, SANE | Linux | 2020, 1996 | 647 | 6 (1.1) |
| Poseidon USB | Amiga | 2002 | 648 | 6 (1.1) |
| NVK, Mesa | Linux | 2024, 1993 | 649 | 6 (1.1) |
| FireWire, ALSA FireWire | Apple, Linux | 1995, 2014 | 652 | 6 (1.1) |
| Greaseweazle, KryoFlux | PC | 2019, 2009 | 653 | 6 (1.1) |
| AmigaDOS `SER:` and `PAR:` | Amiga | 1985 | 654 | 6 (1.1) |
| BeOS threads, EEVDF, Thread Director | Be, Linux, Intel | 1995, 2023, 2021 | 658 | 6 (1.1) |
| LLVM BOLT, SLEEF, function multiversioning | LLVM, Clear Linux | 2018, 2016, 2015 | 659 | 6 (1.1) |
| Energy Aware Scheduling | Arm, Linux | 2019 | 660 | 6 (1.1) |
| Amiga Blitter, Mesa ACO, Vulkan Video | Commodore, Valve, Khronos | 1985, 2019, 2022 | 661 | 6 (1.1) |
| SysSpeed, AIBB, Phoronix Test Suite | Amiga, Linux | 1990s, 2008 | 662 | 6 (1.1) |
| OpenXR, Monado, OpenHMD | Khronos, Collabora | 2019, 2019, 2013 | 663 | 6 (1.2) |
| xrdesktop, Stardust XR, SimulaVR | Linux | 2019, 2021, 2017 | 664 | 6 (1.2) |
| Virtuality arcade machines | Amiga 3000, W Industries | 1991 | 665 | 6 (1.2) |
| Proton, OpenComposite | Valve, Linux | 2018, 2019 | 666 | 6 (1.2) |
| llama.cpp, GGUF | open source | 2023 | 668 | 6 (1.2) |
| OLMo, Apertus | Ai2, Swiss AI | 2024, 2025 | 669 | 6 (1.2) |
| ARexx, AppleScript | Amiga, Mac | 1987, 1993 | 670 | 6 (1.2) |
| SearXNG, Perplexica | open source | 2021, 2024 | 671 | 6 (1.2) |
| Spotlight, KRunner | Mac, KDE | 2005, 2008 | 672 | 6 (1.2) |
| Ubuntu Apport, Feedback Hub, Grim Reaper report | Linux, Windows, AmigaOS 4 | 2007, 2015, 2006 | 691 | 1 |
| Apple Newton, Graffiti, CellWriter, TrOCR | Newton, Palm, Linux | 1993, 1996, 2007, 2021 | 692 | 6 (1.2) |
| HP-150, iPhone multitouch, Windows 8 touch | HP, Apple, Microsoft | 1983, 2007, 2012 | 693 | 6 (1.2) |
| `fortune`, Talking Moose, `SAY` | Unix, Mac, Amiga | 1979, 1986, 1985 | 694 | 6 (1.2) |
| AmigaOS Exec in assembly, MenuetOS, KolibriOS | Amiga, x86 | 1985, 2000, 2004 | 695 | 6 (1.2) |

## New: the ICE Look comes early, with a look chooser and its own Restart (steps 148 and 149)

The owner asked (29 November 2026): *"Where is my QL theme, and is there a restart in it?"* and then *"Move the ICE Look much closer, to what I can reach in the next steps, before the theme editor and the central theme manager, as a fully optional, temporary GUI chooser. On Linux you can change the GUI after logging in again."*

**Where the QL theme is.** It is the **ICE Look** ([THEMES.md](THEMES.md), parts Q1 to Q11). It was planned for step 267, after Neo Kit and the theme file. Until today it had **no restart of its own**: the Restart of step 138 works in every look, but nothing drew it the QL way.

**What changes, in simple words.**

1. **Step 148, the look chooser.** When NBPOS starts, before the desk, a small window can show two looks: *Neo Silver* (the usual one) and *ICE Look*. You pick one with the arrow keys or the mouse; if you do nothing, the last choice starts after 3 seconds. The choice is written to `ENVARC:look`, so it is remembered. You can also change it from Neo DOS: `SETENV look ice SAVE`. Like a Linux login screen, where you choose the desktop for the next session, **the new look takes effect after a restart** (step 138) or *Restart the desk*; nothing changes while you work. It is fully optional (off with `SETENV lookchooser off SAVE`) and temporary: the theme editor and the central theme manager (steps 224 and 309) take its place later.
2. **Step 149, the ICE Look early edition.** The desk's colours, today fixed in the program, become a small palette record with two entries, Neo Silver and ICE Look. ICE Look brings paper, ink, strip and border colours, the ICE 4 and ICE 8 palettes, square windows with a coloured border, and the Move, Resize, Sleep and Esc gadgets drawn QL-style. The rest of the ICE Look (stipples, the ICE desk, the Neo QL font, sounds) stays in step 267.
3. **Restart in the ICE Look (part Q12).** A **RESET** item in the ICE desk-tray, a small square in the strip colour, after the reset button on the side of the Sinclair QL (1984). Clicking it asks the same question as Restart in the Neo menu (step 138), drawn as a QL information window: *Restart*, *Shut down*, *Cancel*. The keys are the same in every look: **Ctrl+Win+Neo** (Ctrl+Amiga+Amiga), **Ctrl+Alt+Del** and **Ctrl+Win+Esc**. As an optional homage, after a restart in the ICE Look the start screen can ask *F1 Desk · F2 Neo DOS*, after the QL's F1 and F2 question at power on (1984); off by default, 3 seconds at most.

No new program: the chooser is part of the start, the look is part of the desk. About 1.5 pm for both steps. A small preview picture comes with step 149; an HTML demo and a video only at a milestone.

Inspired by: Linux display manager session menus (GDM and LightDM, 2000s); Amiga Early Startup Control (Kickstart 2.0, 1990); Sinclair QL reset button and F1/F2 start question (Sinclair Research, 1984); QL ICE (Eidersoft, 1985); QJump Pointer Environment information windows (1986).
