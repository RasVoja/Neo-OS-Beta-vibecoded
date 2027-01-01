# Trying Neo Boing Platinum OS on a real PC

**English** · [Srpski](REAL-PC-TEST.sr.md) · 28 November 2026

The ISO runs in QEMU on every change. What QEMU cannot show is how it behaves on real machines: other USB controllers, other firmware, other ACPI tables. This page is for anyone who wants to try it and tell us what happened. It takes about ten minutes and writes nothing to your disks.

## What you need

- A PC with an x86_64 processor (Intel or AMD), BIOS or UEFI.
- A USB stick of 64 MB or more; everything on it is erased.
- A USB keyboard and mouse (PS/2 works too).
- A phone, to photograph the screen.

## What to expect on your machine

The image is x86_64 only for now; an ARM image for the Raspberry Pi 5 comes later. The machines we most want reports from are the yardsticks of NBPOS: any **AMD Zen 2** PC (Ryzen 3000, and Zen 2 APUs such as the Ryzen 5 4600G or 4500U) and any **Intel Core 10th generation** PC (such as the i5-10400). Older and newer PCs are welcome too.

| | Today's image (this test) | Planned 1.0 (estimate) |
| --- | --- | --- |
| AMD Zen 2 (e.g. Ryzen 5 3600), 16 GB, reference | GRUB to desk in a few seconds; desk at 800 x 600; Neo DOS, mouse, Dijana | about 5–8 s to the desk; 4K at 60 Hz with all effects (with a graphics card); 50 or more windows |
| Intel Core 10th gen (e.g. i5-10400), 16 GB | the same as Zen 2 | about 5–8 s; 1440p with all effects on UHD 630, 4K with fewer; about 40 windows |
| Raspberry Pi 5, 8 GB, minimum | not yet (no ARM image) | about 10–15 s from an SSD; 1080p with all effects; about 15–20 windows |
| Old PC (Neo Revive, about 2012 on, 2 GB or more) | should reach the desk if the firmware gives 800 x 600 | runs with the effects off |

The full estimate, with programs, games, emulators and local models, is in [FEATURES.md, section 4](FEATURES.md#4-performance-on-todays-hardware-estimate). Your report turns these estimates into measurements.

## Printers and scanners to test first

| # | Device | What to try | Since |
| --- | --- | --- | --- |
| 1 | **HP LaserJet MFP M139-M142** (the owner's printer, print, copy, scan) | print over Wi-Fi and USB, manual duplex, toner level on the Bar, scan over Wi-Fi (eSCL), copy from Neo | steps 708 to 711, 751 to 753, 721 (1.0, not coded yet) |
| 2 | Other HP LaserJet models (testers add theirs here) | print a Serbian test page | steps 708 to 711 |

## Test build names

A test build's file name is short; the same facts, spelled out, are in About and in `VER`.

`NBPOS-0.1-dev_NDOS-0.7_F-0.1.0_S-138_8762116_2026-11-30.iso` means:

| Part | Means |
| --- | --- |
| NBPOS-0.1-dev | Neo Boing Platinum OS, release 0.1-dev |
| NDOS-0.7 | Neo DOS 0.7 |
| F-0.1.0 | Fortress (the kernel) 0.1.0 |
| S-138 | the last roadmap step done: 138 |
| 8762116 | the build: the commit on `main` it was made from |
| 2026-11-30 | the build date |

Test builds so far:

| Build | Date | What is new |
| --- | --- | --- |
| 136a3f5 | 2026-11-30 | About and Help pages, AVAIL per volume, Restart fixes |
| bd0c3c4 | 2026-11-30 | fifth report fixes: About shows CPU and RAM, MEM in GB first, Neo DOS in the Neo menu, Help runs commands |
| 8762116 | 2026-11-30 | Serbian Cyrillic keyboard, mouse wheel in Neo DOS |

## 1. Write the image

Download `neo-boing-platinum-os-x86_64.iso` (or build it: `./scripts/make-usb-image.sh`) and write it to the stick with balenaEtcher, Raspberry Pi Imager, Rufus in **DD mode**, or `dd if=… of=/dev/sdX bs=4M` on Linux.

## 2. Boot it

1. **Windows with BitLocker:** if you change Secure Boot, Windows may later ask for its recovery key. Find the key first (your Microsoft account, "BitLocker recovery key").
2. The image is not signed: switch **Secure Boot off** for the test, and back on afterwards.
3. Pick the stick in the one-time boot menu (often F8, F11, F12 or Esc while the PC starts).
4. GRUB shows three entries for **one second** (press ↓ to stop the count). The first, **Neo Boing Platinum OS**, starts the desk. The second, **text only**, does not start the desk: it keeps the boot log on the screen (white letters on black), which is what to photograph when the first entry gives a black screen; since step 445 it has the name, a short line and the colours of the look above it. The third runs the boot self-test.

## 3. What you should see

- The desk: wallpaper, the Welcome window, the Clock tile, the Neo DOS window and the Bar at the bottom.
- **Dijana** on the Bar, right of the middle, saying hello. Move the mouse near her: she sniffs. Leave the mouse alone for half a minute: she falls asleep.
- Typing goes into Neo DOS. Try `HELP`, `INFO`, `DIR`.
- Unplug the USB keyboard and plug it in again (or into another port): it should keep working. Ports of a USB hub (front panels, monitors, keyboards with ports) count too.

## 4. Read what the kernel found

A real PC has no serial line to read boot messages from, so Neo DOS shows them on the screen:

| Command | Shows |
| --- | --- |
| `BOOTLOG` | the first 20 lines; `BOOTLOG 2`, `BOOTLOG 3` … the next pages |
| `BOOTLOG USB` | only the lines about USB: the controller, its interrupts (MSI, MSI-X or polling), each device |
| `BOOTLOG ACPI` | processors, interrupt routing, whether power off works |
| `BOOTLOG PCI` | how many devices and buses were found |
| `BOOTLOG Screen` | which framebuffer the desk uses |
| `USB` | the USB devices set up right now, one a line (port, ids, speed, what it is) |
| `PCI` | every PCI device, one a line (place, vendor:device, class and its name) |
| `CPU` | the processors: how many run, and the jobs each one did (step 124) |
| `BOOTLOG SMP` | whether every processor started, with their local APIC IDs |

Photograph every page of `BOOTLOG` and the output of `USB` and `PCI`, then type `ENDCLI`: on a PC with working ACPI the machine switches off by itself.

## 4b. What to try since steps 121 to 125 (28 November 2026)

| Try | Expect | If not, send |
| --- | --- | --- |
| Move the mouse, click the Clock or a window, drag a title bar | the arrow follows, clicks land | `USB` (the mouse line says "boot protocol" or "report protocol, 16-bit movement") and `BOOTLOG USB` |
| A gaming mouse, a second mouse, a KVM switch or a tablet | all of them move the arrow; a tablet (absolute positions) puts it where you point | the same, and the mouse's make and model |
| In Neo DOS type `abc`, then Ctrl+X | the line is cleared (AmigaDOS); Ctrl+A and Ctrl+E go to its start and end, Ctrl+C drops it with `***Break` | which key did nothing |
| The number pad, Page Up/Down, F1 to F4 | the number pad types digits (Num Lock is taken as on); the others do nothing yet but no longer type stray letters | |
| Open a program window (Neo menu, About; or `RUN hello-window`), click its X | it closes; click X twice on a program that hangs: it closes anyway | a photo if a window stays |
| `CPU` | on the Threadripper PRO 3945WX: **24 processors running of 24 listed** (12 cores, two threads each), each with some jobs from the boot self-test (`neo.test`) or 0 on a normal start (already checked in earlier reports, like `USB`) | the output of `CPU` |
| `BOOTLOG SMP` (new test) | one line: **SMP: 24 processors listed, 24 running (local APIC IDs …)**, with no "did not start" and no "only the first is used" | a photo of that line |
| Drag a window around quickly | smoother than before: the screen is now written in bursts (write-combining) | say if it got worse, or if the picture tears |

If the PC hangs or resets right after the line `Timer running at 100 Hz`, the other processors are the cause: press `e` in the GRUB menu, add ` neo.onecpu` to the end of the `multiboot2` line and press F10; report it.

## 4c. What to try since steps 126 to 130 (29 November 2026)

| Try | Expect | If not, send |
| --- | --- | --- |
| `CPU` | the last line: **24 of 24 with a block, TSS and syscall stack of their own** | the output of `CPU` |
| Drag a program window (`RUN hello-window`) quickly | it follows the arrow; the program does not draw it again | say if it lags or leaves traces |
| Click the screen box (the third box from the right on the title bar), or press Win+F | the window fills the screen, its pixels larger and sharp, on black | a photo |
| Pull the screen's title bar down, let go | the Desk shows above it, the screen stays where you let go | a photo |
| Win+M, Win+M; the depth box at the right end | the screen goes behind the Desk and comes back | which key did nothing |
| Win+H, then Win+Tab | the window slides into its button on the Bar, then out again | say if it jumps instead |
| Win+W | the front window closes (a program is asked first) | |

## 4d. What to try since steps 131 to 133 (29 November 2026)

| Try | Expect |
| --- | --- |
| `WRITE test.txt hello`, then `TYPE DH0:test.txt` | "(BOOT: is read only, so this goes to DH0:test.txt)", then `hello` |
| `VER`, `MEM`, `TASKS` | the version; RAM available, in use and in all (MiB); a line per task |
| `BOOT.LOG USB`, `BOOTLG` | the USB lines of the boot log; "Did you mean BOOTLOG?" |
| `HELP` | no word cut at the window's right edge |

## 4e. What to try since steps 134 to 136 (29 November 2026)

| Try | Expect |
| --- | --- |
| `SETENV SAVE boja plava`, then `GETENV boja` | "boja = plava (kept in ENVARC:)", then `plava` |
| `DELETE DH0:envarc/boja` | "ENVARC: keeps your saved settings and is protected." |
| restart, then `GETENV boja` | at start "ENV: has 1 setting from ENVARC:", then `plava` (on a PC whose disk is not a Neo disk, DH0: is in memory, so it is gone after power off) |
| `UNSETENV SAVE boja` | "boja is gone from ENV: and ENVARC:" |
| `VER`, `VER ALL` (step 137) | the release with the test build's date and commit; every program's version. **Put the `VER` lines in every report.** |

## 4f. Test list for the build after the third report (30 November 2026)

Tick each one and send a photo where it says so.

1. `VER ALL`: the first line names the build (date, commit); every program has its version, `runner 0.2` whole (it was `runne`).
2. `VER Neo DOS`, `VER neodos`, `VER kernel`, `VER ALL:` all answer.
3. Neo menu › Restart: the screen shows `Restart: chipset warm reset...` and the PC starts again. If it switches off instead, photograph the last lines first.
4. **Shift + Alt + Alt** (either Shift, both Alt keys) restarts; Ctrl+Alt+Del restarts. Write down which keyboard (USB or PS/2). Ctrl+Win+Esc only if your Win key is not locked.
5. Neo menu › Shut down switches the PC off.
6. `AVAIL` gives one line (what is free); `MEM` gives the table with GB and %.
7. `PROCS` (and `TASKS`) start with "N processes: ..." and list them; the Meter tile says *Procesi · Processes*.
8. `SETENV SAVE test hello`, then Restart, then `GETENV test` says `hello`.
9. `BOOTLOG` shows every line; `BOOTLOG 2` one page; `BOOTLOG usb` the USB lines.
10. `CPU` shows 24 of 24 on the Threadripper.
11. Up and Down bring back earlier commands; a mistyped command gets "Did you mean".
12. Windows: minimize and back from the Bar, close with X, drag by the title; Neo DOS over the Welcome window draws cleanly at the edge (photo).
13. The clock on the Bar and the Clock tile tick.
14. `AVAIL` lists RAM, `DH0:` (if there is a disk) and `BOOT:` read only; the Meter shows RAM in GB.
15. `VER` says `Kernel: Fortress 0.1.0`.
16. Neo menu › About shows the system, the build (date, commit) and the kernel version; Help shows the help page and a tip from Dijana (a new tip each time).
17. On the USB stick, `guide/index.html` opens the guide on another computer.

Next build (not in this one yet): window close animation, a close box on widgets, ICE Look and the look switch.

## 4g. Test list for the build after the fifth report (30 November 2026)

1. Neo menu › About: the processor's name, cores, threads and the RAM in GB (12 cores, 24 threads, 63.x GB on the Threadripper); `VER` shows the same two lines.
2. `MEM` starts with "RAM: x GB of y GB in use (z%), w GB free.", the table follows under "Details".
3. `AVAIL DH0:`, `AVAIL BOOT:`, `AVAIL RAM:` show only that one; under 1 GB in MiB only.
4. The Meter shows the number of processes (label *Procesi · Proc.*).
5. The Calculator is on the right, under the Meter.
6. Close Neo DOS with X: it goes to the Bar. Neo menu › Neo DOS brings it back, in front.
7. Neo menu › Help: click a line (for example MEM): Neo DOS comes to the front and runs it; Dijana sniffs about and answers.
8. Ctrl+Alt+Del with the Del next to Home and End restarts; the digits above the letters type digits in Neo DOS and the Calculator. (No numeric keypad needed; skip the keypad if your keyboard has none.)
9. Shift + Alt + Alt restarts (the soft reset to use; it needs no Win key).

Next build: a faster Restart, window resize, ICE Look and the look switch.

## 4h. Next build: Cyrillic and the wheel (30 November 2026)

1. Left Alt + Shift twice: the Bar shows СР; Q W E type љ њ е; once more: US.
2. A click on the Bar's layout box goes US › SR › СР › US.
3. In Neo DOS type `bootlog`, then turn the wheel up over the window: older lines come back, a bar shows on the right; type a key: the live screen returns.

## 4i. Next build: fixes from the sixth report (30 November 2026)

1. Left Alt + Shift: SR; once more: US. Cyrillic (СР) is hidden until full Cyrillic support; a click on the Bar box goes US › SR › US.
2. `AVAIL`: RAM shows GB first, then MiB.
3. `AVAIL DH0:` says "(in memory: no Neo disk on this PC yet, gone at restart)". DH0: is not your SSD yet: there is no SSD/USB write driver; it is a 16 MiB disk in RAM.
4. `SETENV SAVE test hello` adds a note that ENVARC: lasts until restart on this PC. After Restart, `GETENV test` saying "not set" is expected for now; RAD: (survives soft reset) or writing to the USB stick fixes it later.
5. X on Neo DOS still sends it to the taskbar; the Neo menu brings it back. X will close it (and free the memory) once click-to-front comes.

6. `CPU`: the processor count must match your CPU's threads (Threadripper 3945WX: 24). An older build once showed one fewer. Also `SMP` (new, or `BOOTLOG smp`): the start-up line "SMP: N processors listed, N running" and then the CPU list.
7. `USB`: the list of USB devices (keyboard, mouse, hubs, the stick); compare with what is plugged in.

8. Window size: over a window's right or bottom edge the pointer becomes a diagonal double arrow; drag the corner or an edge to make it larger or smaller; Neo DOS then shows more (or fewer) columns and rows. Double click the **title bar** (the strip with the name): it fills the desk; double click again: it comes back.

9. ICE Look (step 149): in Neo DOS type `SETENV look ice`: the whole desk turns into QL colours (black desk, green title bars and Bar, red borders) while everything keeps running; **Win+L** or the Neo menu item **Izgled · Look** switches back and forth; `SETENV SAVE look ice` keeps it for the next start (until restart on a PC without a Neo disk).

10. Roots look (steps 382, 385): `SETENV look roots`: sand windows, gold Bar, thin red, gold and green stripes; Win+L goes through Neo Silver, ICE and Roots; try `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE`.

## 4j. Reset keys and no keypad (2 December 2026)

The soft reset is now **Shift + Alt + Alt** everywhere; the hard reset stays **left Shift + right Shift + Esc**. No test needs a numeric keypad.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Hold left Shift, press left Alt and right Alt (AltGr) | the PC restarts (soft reset) |
| 2 | The same with the right Shift, and once with both Alt keys first, Shift last | it restarts each time |
| 3 | Left Shift + right Shift + Esc | the PC restarts through the chipset (hard reset) |
| 4 | Ctrl+Alt+Del (the Del next to Home and End) | it restarts |
| 5 | Neo menu › Help | the line "Restart: Shift+Alt+Alt (Amiga) · Ctrl+Alt+Del" |
| 6 | `HELP` in Neo DOS, `BOOTLOG restart` | the "Restart: Shift+Alt+Alt ..." part; the line "Restart keys: ..." |
| 7 | Digits above the letters in Neo DOS (`CALC 12*3`) and on the Calculator tile | digits type and count as on a keypad |
| 8 | If you have a PS/2 keyboard: 1 and 3 again | they work there too (new in this build) |

The same as a list: 1) left Shift + left Alt + right Alt restarts; 2) also with the right Shift, and with Shift pressed last; 3) left Shift + right Shift + Esc is the hard reset; 4) Ctrl+Alt+Del restarts; 5) the Help page names Shift+Alt+Alt; 6) Neo DOS `HELP` and `BOOTLOG restart` name the reset keys; 7) the top-row digits do everything a keypad does; 8) on PS/2, 1 and 3 work too.

## 4k. Screen recorder, TEMP: and the look button (3 December 2026)

New in this build: `GRAB`, `RECORD` and a `TEMP:` that cleans itself ([SCREEN-RECORDER.md](SCREEN-RECORDER.md)). On a real PC the pictures stay in memory for now (a USB stick comes in steps 526 and 527), so the test is whether it records and how fast.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `GRAB` | `The screen is in TEMP:grab-001.qoi`, at once (under a second) |
| 2 | `DIR TEMP:` | `t/grab-001.qoi`, about 50 to 150 KB at 1920 x 1080 (65 KB is right) |
| 3 | `RECORD 20`, then drag a window, open the Neo menu, type in Neo DOS | everything stays smooth while it records |
| 4 | `RECORD` while it runs, then again after 20 s | `Recording take 01: N pictures so far`, then `Take 01 has N pictures` (about 100; fewer means the PC is slower than 5 a second at this size, tell us N) |
| 5 | `RECORD 10 10` | about 100 pictures in 10 s; `RECORD STOP` in the middle stops it |
| 6 | `TEMP` | the files, the KiB they take and `RAM: has ... MiB free` |
| 7 | `TEMP CLEAN`, then `TEMP` | `TEMP: is empty now (N files deleted)`, then 0 files |
| 8 | `SETENV SAVE TEMPHOURS 1`, restart, `TEMP` | `files older than 1 hours`; `TEMP:` is empty after the restart |
| 9 | `TYPE T:nothing`, then `T:` alone, then `ASSIGN` | `RAM:t/nothing: no such file` and the line `(TEMP: and T: are both RAM:t/...)`: the file does not exist, the point is that `T:` became `RAM:t/`; alone it lists `RAM:t/`; ASSIGN shows `TEMP:` and `T:` |
| 9b | `TEMPHOURS`, `TEMPHOURS 2`, then `RESTART` | the hours; `Saved TEMPHOURS=2`; the PC starts again |
| 10 | Click the small three-colour button left of `US` on the Bar, three times | ICE, then Roots, then Neo Silver again; Dijana names each |
| 11 | Neo menu › Look (Izgled), three times | the same three looks; the item names the next one |

The same as a list: 1) GRAB answers at once; 2) DIR TEMP: shows the picture; 3) the desk stays smooth during RECORD 20; 4) RECORD tells the count, about 100 for 20 s; 5) RECORD 10 10 gives about 100, RECORD STOP stops it; 6) TEMP shows files and free RAM; 7) TEMP CLEAN empties it; 8) TEMPHOURS changes the age, a restart empties TEMP:; 9) T: works like TEMP:; 10) the look button on the Bar goes ICE, Roots, Silver; 11) Neo menu › Look does the same.

## 4m. Recorder fixes after the S-151b test (3 December 2026)

What changed: pictures come from the desk in RAM, not from video memory, so a picture takes milliseconds instead of about a second; a take lasts the seconds asked for.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RECORD 10 10`, wait 12 s, then `RECORD` | `Take NN has` about 100 pictures and `They took 9.9 s: 10.0 pictures a second (asked for 10)` |
| 2 | `RECORD 20`, then `RECORD` at once, then again after 20 s | first `Recording take NN: N pictures so far`, then `Take NN has` about 100 and the `They took ...` line |
| 3 | `GRAB`, `DIR TEMP:` | about 50 to 150 KB; the pointer's arrow is in the picture |
| 4 | `TYPE T:nothing` | `RAM:t/nothing: no such file` and `(TEMP: and T: are both RAM:t/; TEMP lists what is there)` |

The same as a list: 1) RECORD 10 10 gives about 100 pictures in 10 s; 2) RECORD tells the count while it runs and the real rate after; 3) GRAB is 50 to 150 KB with the arrow; 4) T: is RAM:t/, and Neo DOS says so.

## 4l. Faster boot and the boot screen (3 December 2026, steps 444 to 446)

GRUB waits one second instead of three, and the kernel no longer waits for the serial line, the screen or each processor. The boot screen has the name, one slogan and the colours of the look.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Start from the stick, do nothing in GRUB | after 1 second the first entry starts by itself |
| 2 | Start again, press ↓ in GRUB | the count stops; *text only* can be picked |
| 3 | *text only* | at the top *Neo Boing Platinum OS* in large letters and one line under it, on the Neo Silver gradient; the log below |
| 4 | Neo DOS: `BOOTLOG time` | two lines *Boot time: ...*: ms in the kernel and seconds since power-on; please send both numbers |
| 5 | `SETENV SAVE look roots`, then restart (Shift+Alt+Alt) | (only with a Neo disk, DH0: on NVMe kept) the boot screen in the Roots colours with the three thin stripes |
| 6 | `SETENV SAVE lang sr`, restart | the line under the name in Serbian |
| 7 | `BOOTLOG SMP` | all 24 processors running, as before |
| 8 | A stopwatch from the GRUB menu to the desk | write the seconds down; the target is under 5 s |
| 9 | *text only* again (step 447) | Dijana at the left of the head with one line from her; in Roots her words are different |

The same as a list: 1) GRUB starts the first entry after 1 second; 2) ↓ stops the count; 3) *text only* shows the name, a line and the log on the Neo Silver gradient; 4) `BOOTLOG time` shows the two *Boot time* lines, send the numbers; 5) with a Neo disk, `SETENV SAVE look roots` and a restart give the Roots boot screen; 6) `SETENV SAVE lang sr` gives the line in Serbian; 7) `BOOTLOG SMP` still shows 24 processors; 8) time GRUB to desk with a stopwatch, target under 5 s; 9) *text only* shows Dijana with a line from her, other words in Roots.

## 4m. Roots: backdrops, Gramophone, Dijana Roots (3 December 2026, steps 382 to 384)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SETENV look roots` (or Win+L until Roots) | the *Roots* backdrop: a palm against a setting sun, roots going down as waves; the Gramophone tile at the top left |
| 2 | Neo menu › *Pozadina · Backdrop*, three times | *Vinyl*, *Sound system*, *Roots* again; Dijana names each; the item names the next one |
| 3 | Click the record on the Gramophone | the tonearm swings onto the record, the label turns; *Svira · Plays*; Dijana nods on the beat |
| 4 | Click 45, then 33 | the label turns faster, then slower |
| 5 | Click the record again | the tonearm lifts back; *Stoji · Stopped* |
| 6 | Look at Dijana and her head on the Bar | a red, gold and green cap, round sunglasses, headphones |
| 7 | Win+L to Neo Silver | the Gramophone goes away with the look |
| 8 | Neo menu › *Gramofon · Gramophone* in Neo Silver | the Gramophone comes in Neo Silver colours and stays when the look changes; the item again puts it away |
| 9 | Drag a window over the backdrop at 1920 x 1080 | as smooth as on the gradient (the backdrop is drawn once, then copied) |

The same as a list: 1) `SETENV look roots` shows the Roots backdrop and the Gramophone; 2) Neo menu › Backdrop goes Vinyl, Sound system, Roots; 3) a click on the record starts it, Dijana nods; 4) 45 and 33 change the speed; 5) a second click lifts the tonearm; 6) Dijana wears the cap, sunglasses and headphones; 7) Neo Silver hides the Gramophone; 8) Neo menu › Gramophone shows it in any look; 9) windows drag smoothly over the backdrop. There is no sound yet.

## 4n. After the Roots test: Gramophone everywhere, moving tiles (3 December 2026)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SETENV look roots` at 1920 x 1080 | the Gramophone in the right column, under the Calculator |
| 2 | Win+L to Neo Silver, then ICE | the Gramophone stays, in that look's colours |
| 3 | Neo menu › *Gramofon* | it goes away; again: it comes back |
| 4 | Drag the Clock, Meter, Calculator or Gramophone by its title strip | the tile follows the mouse and stays on the desk, above the Bar |
| 5 | Drag a tile under a window, then click its title where the window covers it | the window gets the click, the tile does not move |

The same as a list: 1) in Roots at 1920 x 1080 the Gramophone is under the Calculator; 2) it stays in Neo Silver and ICE; 3) Neo menu › Gramofon hides and shows it; 4) every tile moves by its title strip and stays on the desk; 5) a window over a tile takes the click.

## 4o. Look chooser, ICE 8, QL gadgets, RESET and AVAIL (3 December 2026, steps 148, 149 and 442)

| # | Do | Expect |
| --- | --- | --- |
| 1 | Neo DOS: `LOOKMENU`, then `3` and Enter | the desk turns ICE 8 (blue desk, cyan title strips, yellow Bar); `Saved look=ice8 to ENVARC:` |
| 2 | Look at a window's title strip in ICE 8 | four arrows at the left, at the right a red-cross Esc, a zZ Sleep and the screen box; a corner mark bottom right |
| 3 | Click Sleep, then the window's button on the Bar | the window goes to the Bar and comes back |
| 4 | Click the small RESET square on the Bar (left of Dijana), then *Cancel* | a QL window *RESET* with Restart, Shut down, Cancel; Cancel closes it |
| 5 | `LOOKMENU`, `A` and Enter, then Neo menu › Restart | the boot screen is in ICE colours; Neo DOS asks *Look for this start* first; `2` gives the ICE Look |
| 6 | `LOOKMENU`, `N`; Neo menu › *Look at start* | no question at the next start; the menu item opens the chooser in Neo DOS |
| 7 | `AVAIL`, then `AVAIL FUN` | a table with VRAM, RAM and DISK (MiB), then the volumes; a wink line. Send a photo: the VRAM row shows what the Arc B580 opens to the processor (256 MiB without Resizable BAR, more with it) |

The same as a list: 1) LOOKMENU 3 gives ICE 8 and saves it; 2) the title strip has the QL gadgets; 3) Sleep sends a window to the Bar; 4) RESET asks Restart, Shut down, Cancel; 5) with A the next start asks the look first, on an ICE boot screen; 6) N turns it off and the Neo menu item brings the chooser; 7) AVAIL shows VRAM, RAM and DISK, AVAIL FUN a wink: send the photo of the VRAM row.
## 4p. First steps, the pointer, two grey looks and sound (3 December 2026, steps 142 to 146)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Boot the ISO | the Welcome window shows *Prvi koraci · First steps*, page 1 of 5 |
| 2 | *Dalje · Next* on every page, *Pokaži mi · Show me* on pages 2, 3 and 4 | the Neo menu opens; Neo DOS types `VER`; the next look comes on |
| 3 | *Gotovo · Done* | Neo DOS shows `TOUR DONE` and `Saved tour=done to ENVARC:` |
| 4 | Neo menu › *Prvi koraci*, and Help › first line | the tour comes back |
| 5 | Move the mouse over the ICE desk, white pages and Roots | the pointer is white with a black edge everywhere |
| 6 | Win+L six times | Neo Silver, ICE, ICE 8, Roots, Grey Office (navy title bars, 3D edges), Clear Grey |
| 7 | `SOUND` | the HD Audio controller, the codec (Realtek on the WRX80) and *Sound out: line out (rear green)* or another pin (see 4ad) |
| 8 | Speakers or headphones in the back green jack, then `SOUND TEST` | two soft notes; tell us which jack plays, or if none |
| 9 | `BOOTLOG sound` | the same two Sound lines |

The same as a list: 1) the tour opens at start; 2) Next and Show me work; 3) Done keeps it in ENVARC:; 4) Neo menu and Help bring it back; 5) the pointer is white with a black edge; 6) Win+L goes through six looks; 7) SOUND names the card, codec and pin; 8) SOUND TEST plays two notes, tell us which jack; 9) BOOTLOG sound has the lines.

## 4q. RAD: over a restart (3 December 2026, RAD: level 3)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `WRITE ram:a.txt zdravo`, `COPY ram:a.txt rad:b.txt` | `Copied 6 bytes to rad:b.txt` |
| 2 | `RESTART` (or Neo menu › *Restart*) | on the screen, just before the PC restarts: `RAD: kept 1 file (6 bytes) for the restart.` |
| 3 | After the restart, `DIR RAD:` and `TYPE rad:b.txt` | `b.txt` is there and says `zdravo` |
| 4 | `BOOTLOG rad` | `RAD: came back after the restart: 1 file, 6 bytes.`, or a line saying why not (damaged, under the boot loader's data) |
| 5 | `SETENV SAVE look roots`, `RESTART` | the boot screen comes in Roots; Neo DOS says `ENVARC: 1 setting came back from RAD:` |
| 6 | `WRITE rad:s/startup-sequence echo Zdravo`, `RESTART` | at start `Running RAD:s/startup-sequence` and `Zdravo` |
| 7 | Switch the PC off at the wall, on again, `DIR RAD:` | `RAD:` is empty (a power cycle does not keep it) |

The same as a list: 1) copy a file to RAD:; 2) RESTART says it kept the file; 3) after the restart the file is there; 4) BOOTLOG rad has the line, or says why not; 5) a saved look comes back after RESTART; 6) RAD:'s startup sequence runs; 7) after a power cycle RAD: is empty. Point 3 is the question: whether the WRX80 firmware keeps RAM on a warm reset. A photo of `BOOTLOG rad` either way, please.

## 4r. Serbian Cyrillic (3 December 2026, step 374)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Left Alt + Shift three times, watching the Bar's box | US, SR, СР, US |
| 2 | On СР type `ECHO ` (switch back to US for the command) and then `Здраво` | the letters show as typed, both on the screen and after Enter |
| 3 | `WRITE ram:a.txt Ја волим Србију`, then `TYPE ram:a.txt` | the Cyrillic line, not dots |
| 4 | Click the Bar's box three times | US, SR, СР, US |
| 5 | Click the time on the Bar four times | the desk's words go English, Serbian (Latin), Serbian (Cyrillic), then both again; Dijana says each one |
| 6 | Leave it on Cyrillic, Neo menu › Restart | after the restart the desk is in Cyrillic again (`Језик: српски, ћирилица` in Neo DOS) |
| 7 | Press and let go the Win key alone, twice | the Neo menu opens, then closes; Win+L still switches the look |
| 8 | Still on Cyrillic, in Neo DOS: `HELP`, then `TYPE nema.txt`, then `SETENV lang sr` and `TYPE nema.txt` again (step 373) | Help in Cyrillic with the commands in Latin; `nema.txt: нема таквог фајла`, then `nema.txt: nema takvog fajla` |

The same as a list: 1) Alt+Shift goes through US, SR and СР; 2) Cyrillic typing shows letters; 3) TYPE shows Cyrillic text; 4) the Bar's box goes through all three; 5) a click on the time changes the desk's language; 6) the language stays after a restart; 7) the Win key alone opens and closes the Neo menu; 8) Neo DOS answers in Cyrillic and in Serbian Latin.

## 4s. The right-click menu (3 December 2026, step 613)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Right click on an empty part of the desk | a small menu at the pointer: Neo DOS, Look, Language, Help, About |
| 2 | Pick *Jezik · Language* | the desk's language goes on to the next one, as a click on the time |
| 3 | Right click on the Neo DOS title bar, pick *To the Bar* | Neo DOS goes to its button on the Bar |
| 4 | Right click on Neo DOS's button on the Bar, pick *To the front* | it comes back |
| 5 | Press the Menu key (right of the right Win key), then Shift+F10 | the menu opens where the pointer is; the second press closes it |
| 6 | Right click inside Neo DOS's window | nothing opens (the inside belongs to the program) |

The same as a list: 1) a right click on the desk opens its menu; 2) Language works from it; 3) a window's menu sends it to the Bar; 4) and brings it back; 5) the Menu key and Shift+F10 open and close it; 6) inside a program it stays the program's.

## 4t. The menu bar at the top (3 December 2026, step 614)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look at the top of the screen | a bar with Neo, Prozor, Izgled, Pomoć; on the right the front window's name |
| 2 | Click *Izgled*, then *Jezik* | the menu pulls down; the language goes on to the next one |
| 3 | Hold the right button on *Neo*, move right to *Pomoć* and down to *Prvi koraci*, let go | the menus follow the pointer; the tour opens |
| 4 | Drag a window up to the top | its title bar stops under the menu bar |
| 5 | *Izgled* › *Bez trake menija*, then a right click on the desk › *Traka menija gore* | the bar goes, then comes back; both kept after a restart |

The same as a list: 1) the menu bar is at the top; 2) a click opens a menu and an item works; 3) the right button held works the Amiga way; 4) windows stay under the bar; 5) the bar can be turned off and on, and it is kept.

## 4u. The look *Ја волим Србију* (4 December 2026, steps 590 to 596, first part)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `LOOKMENU`, then `7` | cream windows with walnut title bars and a red and white woven border, a green desk; every word on the desk in Cyrillic |
| 2 | Look at Neo DOS | the prompt is `BOOT: Бре>`; answers in Cyrillic |
| 3 | `RECNIK`, then `RECNIK komsibut` | a joke word with its meaning, then *комшибут* |
| 4 | `BRE` | a short line such as *Ајде, бре!* |
| 5 | Type `ДИР` on the СР layout | the same list as `DIR` |
| 6 | Win+L | Neo Silver again, the desk back in the language it had |

The same as a list: 1) the look turns everything Cyrillic; 2) Neo DOS has the Бре> prompt; 3) RECNIK gives the joke words; 4) BRE answers; 5) Cyrillic command names work; 6) leaving the look brings the language back.

## 4v. Backdrops, the *Feast* and Čika Bre (4 December 2026, steps 592 and 593)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SETENV look srbija` | Čika Bre on the Bar left of Dijana raises his šajkača for three seconds; Dijana wears a red headscarf |
| 2 | Neo menu, the backdrop item, which names the next one (three times) | Šumadija, Lunch in the yard, Village fair, then Šumadija again |
| 3 | `SETENV pozadina dvoriste`, then `SETENV gozba jagnje` | the yard with the table; a lamb on the spit (put the windows on the Bar to see it) |
| 4 | `SETENV gozba gibanica` | gibanica and proja instead of meat |
| 5 | `SETENV cikabre ne`, then `SETENV cikabre da` | Čika Bre goes, then comes back |

The same as a list: 1) Čika Bre greets and Dijana has her scarf; 2) the Backdrop item goes through three pictures; 3) the yard shows the chosen feast; 4) gibanica for those who eat no meat; 5) Čika Bre can rest.

## 4w. The spit bar and the boot screen (4 December 2026, step 594)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SETENV SAVE look srbija`, then `RESTART` | the boot screen in walnut and green with red and white lines; under the name one of „Полако, бре.”, „Само да проври кафа.”, „Стиже, стиже.”; Dijana's words beside her |
| 2 | `BOOTLOG` | `Boot screen: Ja volim Srbiju.` with the same line in Latin letters |
| 3 | Look at the Meter (put the windows on the Bar) | the CPU and RAM bars are a spit with embers and a small piglet |
| 4 | `SETENV SAVE look silver`, `RESTART` | the usual Neo Silver boot screen |

The same as a list: 1) the look has its own boot screen and lines; 2) BOOTLOG shows them; 3) the Meter's bars are a spit; 4) Silver brings the usual screen back.

## 4x. Your own words and the word of the day (4 December 2026, step 596)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RECNIK DODAJ zmajkafa = Kafa posle ponoći.` | `Added to the dictionary: zmajkafa` (in Cyrillic in the look) |
| 2 | `RECNIK LISTA` | the eight words, then *zmajkafa*, and *9 words* |
| 3 | `RECNIK DANA` | one word with its meaning; the same again today |
| 4 | `SETENV SAVE look srbija`, `RESTART` | Neo DOS starts with *Реч дана: ...* |
| 5 | `RECNIK zmajkafa` | your word, in Cyrillic, also after the restart |

The same as a list: 1) you add a word; 2) the list shows it; 3) the word of the day stays all day; 4) the look greets with it; 5) your word lasts over a restart.

## 4y. Rečnik in the menu bar (4 December 2026, step 597)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Click *Pomoć · Help* in the menu bar at the top | three items: Help, First steps, Rečnik (in Cyrillic in the look) |
| 2 | Click *Rečnik* | Neo DOS comes to the front with `RECNIK DANA` and the word of the day; Dijana says it waits in Neo DOS |

The same as a list: 1) the Help pull-down has Rečnik; 2) it shows the word of the day in Neo DOS.

## 4z. Frula, knock, truba and *Коло* (4 December 2026, step 595)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUND FRULA`, `SOUND KUCANJE`, `SOUND TRUBA` (a PC with HD Audio, speakers on) | a quick flute phrase, two knocks, a short trumpet stab |
| 2 | `SETENV SAVE look srbija`, `RESTART` | after the word of the day, the frula plays once |
| 3 | `SETENV kolo 30s`, then leave the mouse and keyboard | after 30 s dancers in a ring under a night sky; the ring turns |
| 4 | Move the mouse | the desk comes back at once |
| 5 | `SETENV SAVE zvuk off`, `SETENV SAVE kolo off` | no frula at start, no Kolo |

The same as a list: 1) three new sounds; 2) the frula at start; 3) Kolo after the rest you chose; 4) the mouse ends it; 5) both can be turned off.

## 4aa. BENCH against other machines (4 December 2026, steps 419 to 421)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BENCH` | the ten memory lines, then three processor lines; each has a number, a speed such as `1.5x` (against a Pi 5) and a word |
| 2 | Look at the end | *Neo mark* against QEMU, Pi 5, Zen 2 and Intel, and a *Verdict* line |
| 3 | `BENCH SAVE` | `Saved DH0:bench-result.txt (... bytes, anonymous)` |
| 4 | `TYPE DH0:bench-result.txt` | the processor, cores, memory and the 13 results; no names or serial numbers |

The same as a list: 1) every test against a Pi 5 with a word; 2) one mark per reference machine; 3) BENCH SAVE writes the file; 4) the file is anonymous. **Please send the file** (or a photo): it becomes the first measured line for your PC.

## 4ab. The Neo SysInfo window (4 December 2026, step 422)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BENCH`, wait for the verdict | the *Neo SysInfo* window opens by itself, with your processor at the top |
| 2 | Look at the bars | *This PC* in colour, then QEMU, Pi 5, Zen 2, Intel, each with a number such as `3.1x` |
| 3 | Close it, then Neo › Neo SysInfo in the menu bar | the same window comes back without a new BENCH |
| 4 | Help › Help, click the BENCH line (step 424) | BENCH runs in Neo DOS, then the window opens |

The same as a list: 1) the window opens after BENCH; 2) bars against the four references; 3) the Neo menu brings it back. **A photo of the window** on your PC helps most.

## 4ac. BENCH STANDARD, to compare with Linux (4 December 2026, step 423)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BENCH STANDARD` | six or seven lines: cpu (1 thread and all), memory write and read, threads, fileio write and read, each with a number and a Linux command |
| 2 | If the PC also runs Linux: `sysbench cpu run` there | a number of events a second close to Neo's cpu line (a few percent apart) |

The same as a list: 1) all lines with numbers; 2) the cpu line near Linux's. **A photo of both** says whether Neo's numbers can be trusted.

## 4ad. Fixes from the S-154 test (4 December 2026)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Boot the ISO and watch the GRUB menu | it counts one second and boots the first entry; the third entry now reads *boot self-test (for developers; restarts after)* |
| 2 | `SOUND` | `Sound: HD Audio controller 1022:...` with a codec, for example `codec 10ec:1220 (Realtek ALC1220)`, then one `Sound out:` line per jack: *line out (rear green)*, *headphones (front)*; maybe one more line for the Arc's HDMI controller, *not used* |
| 3 | Speakers in the rear green jack and headphones in the front, then `SOUND TEST` | two soft notes; tell us which of the two plays (or both, or none) |
| 4 | `BOOTLOG sound` and `BOOTLOG SOUND` | the same lines both times (lower or upper case does not matter) |
| 5 | `BOOTLOG rad` (right after the start) | one line that starts with `RAD:` |
| 6 | `WRITE ram:a.txt zdravo`, `COPY ram:a.txt rad:b.txt`, `RESTART`, then `DIR RAD:` and `BOOTLOG rad` | either `b.txt` is back, or the line *RAD: nothing came back: ... this PC clears its memory on a restart*; a photo of it |
| 7 | Ctrl+Alt+Del (the Del key above the arrows) | the PC restarts; if not, Shift+Alt+Alt, then `BOOTLOG keys` and a photo of the *Keys: Ctrl+Alt+key* lines |
| 8 | Double click a window's button on the Bar | the window comes to the front and fills the desk; a second double click puts it back |

The same as a list: 1) GRUB boots the first entry by itself; 2) SOUND finds the Realtek codec and lists the rear and front jacks; 3) SOUND TEST plays, tell us where; 4) BOOTLOG sound works in any case; 5) BOOTLOG rad always has a line; 6) after RESTART, RAD: comes back or the log says why; 7) Ctrl+Alt+Del restarts, or BOOTLOG keys shows what Del sends; 8) a double click on a Bar button works like one on the title bar.

## 4ae. The language button and the date (4 December 2026, step 615)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look at the Bar left of Dijana | a small button **S·E** |
| 2 | Click it four times | ENG, SRP, СРП, S·E: the desk's language changes with each click; Neo DOS saves it (`Saved lang=...`) |
| 3 | Click the time at the right end of the Bar | Dijana says the day, the date and the time, in Serbian and English |
| 4 | View › *Jezik · Language* at the top | the language changes too |

The same as a list: 1) the language has its own button; 2) one click per language, kept by Neo DOS; 3) the clock shows the date; 4) the pull-down menu has the language as well.

## 4af. Eye candy, first part (4 December 2026, steps 425 to 428)

| # | Try | Expect |
| --- | --- | --- |
| 1 | `EFFECTS` | *Effects: Calm*, *Card: 8086:e20b Intel Arc B580 (class 3 once its driver comes)*, *Class now: 0*, a budget bar |
| 2 | Drag Neo DOS by its title bar to the left edge of the screen, let go | a frame shows the left half while you hold it; the window takes the left half. Then the right edge, then the top (the whole desk) |
| 3 | Shake the mouse left and right quickly | rings close in on the pointer |
| 4 | Minimize a window (its Bar button), then bring it back | it slides into the Bar and out, softly at the end |
| 5 | `EFFECTS CUSTOM`, `EFFECTS ADD copper`, `EFFECTS ADD ripple`, `EFFECTS ADD boing` | title bars get thin colour bands; every click leaves rings; after a quiet minute a red and white ball bounces at the top right and stops when you move the mouse |
| 6 | Win+E, then Win+E again | Dijana says *Off*: nothing moves, no snap frame; then the profile comes back |
| 7 | Neo menu, first row *Efekti*, and View › *Efekti* | each click goes to the next profile: Off, Calm, Full, Custom |
| 8 | `EFFECTS LIST` | the effects with their profile, class and cost |

The same as a list: 1) EFFECTS names the card and class 0; 2) snap to the left, right and top works with a preview; 3) shaking finds the pointer; 4) minimizing slides softly; 5) the Custom extras work; 6) Win+E turns all effects off and back; 7) the menus switch the profile; 8) EFFECTS LIST explains them. A photo of `EFFECTS` and one of the copper title bars, please.

## 4ag. Eye candy, the rest of class 0 (9 December 2026, step 428)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look at a window's corners in Neo Silver, then in ICE (View › look) | small round corners in Neo Silver; square in ICE and Grey Office |
| 2 | Click a Calculator key | the key presses in for a moment |
| 3 | `EFFECTS ADD kilim` | behind the Calculator's keys a red and cream pattern in the manner of the Pirot kilim; `EFFECTS REMOVE kilim` takes it away |
| 4 | Type `HELP` in Neo DOS, then turn the mouse wheel up over its window | the text glides up line by line, it does not jump |
| 5 | Win+F on Neo DOS (its own screen), then Win+M, then Win+M again | the screen slides down behind the desk and comes back up, softly at the end |
| 6 | `EFFECTS OFF`, then try 1 to 5 again | square corners, no press, the wheel jumps three lines, the screen is just there |

The same as a list: 1) rounded corners follow the look; 2) keys press in; 3) the kilim extra draws behind the keys; 4) the wheel glides; 5) a program's screen slides to the desk and back; 6) Off turns all of it off. A photo of the kilim Calculator, please.

## 4ah. Fixes from the Cyrillic test (9 December 2026, step 374)

| # | Try | Expect |
| --- | --- | --- |
| 1 | Left Alt + Shift twice (the Bar's field shows СР) | Neo DOS shows `setenv save kbd sr`, then `setenv save kbd cyr` and *Keyboard: СР* |
| 2 | Neo menu › Restart | on your PC (WRX80, ECC memory) `BOOTLOG rad` most likely says *RAD: nothing came back*: memory is cleared on a restart, so nothing in ENVARC: survives until Neo writes to a USB stick (steps 526 to 531); take a photo of that line |
| 3 | Right after the start: `SETENV kbd cyr` | the Bar's field is СР, typing is Cyrillic (this sets the layout by hand while a restart cannot keep it) |
| 4 | Start the ISO and touch nothing | after one second GRUB starts the first entry (Neo Boing Platinum OS), not the third |
| 5 | Neo menu › Gramophone, then click the time until Cyrillic | title *Грамофон*, below it *Стоји*, then *Свира* when you click the record |

Same as a list: 1) Alt+Shift keeps the layout in ENVARC:kbd; 2) a restart on your PC does not keep it yet (memory is cleared), BOOTLOG rad says so; 3) SETENV kbd cyr brings Cyrillic back by hand; 4) GRUB starts the first entry by itself; 5) the Gramophone writes in Cyrillic.

## 4ai. Warm restart (kexec) and RAD: (10 December 2026, step 616)

Your PC clears memory when the BIOS restarts it, so Neo now restarts **without the BIOS**: it jumps back into itself and memory stays. This list says whether that works on your WRX80.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Neo DOS: `write rad:proba.txt zdravo`, then Neo menu › Restart | no ASUS logo and no GRUB menu: the screen goes straight to Neo's boot log and the desk, much faster than before |
| 2 | `type rad:proba.txt` | `zdravo` (RAD: came back) |
| 3 | `BOOTLOG warm` and `BOOTLOG rad` | *Warm start: Neo jumped back into itself without the BIOS (kexec)* and *RAD: came back after the restart: 1 file, 6 bytes*; take a photo |
| 4 | Mouse, keyboard, `USB`, `SOUND TEST` after the warm restart | all work as after a cold start |
| 5 | Shift + left Alt + right Alt (soft reset) | the same warm restart; `type rad:proba.txt` still says `zdravo` |
| 6 | Neo menu › **Restart (BIOS)** | the ASUS logo and GRUB come back (a normal restart); RAD: is most likely empty after it on your PC |
| 7 | Neo DOS `RESTART FULL` | the same as 6 |
| 8 | Only if 1 shows a black screen or freezes for more than 30 seconds: hold the power button, start again and pick the GRUB entry **restart through the BIOS (if the warm restart freezes)** | everything as before this change; send a photo of the frozen screen |

If 1 freezes, also look in the BIOS (ASUS WRX80 Creator, Advanced mode) and tell us what these say, without changing them: Advanced › AMD CBS › UMC Common Options › DDR4 Common Options › **Memory Clear**, **TSME** and **Data Scramble**; Boot › **Fast Boot**. They change only the restart through the BIOS, not the warm one, but they tell us why memory is cleared.

Same as a list: 1) Restart without the ASUS logo; 2) the RAD: file comes back; 3) BOOTLOG says warm start and RAD: came back; 4) mouse, keys, USB and sound work after it; 5) Shift+Alt+Alt does the same; 6) Restart (BIOS) shows the logo; 7) RESTART FULL the same; 8) if frozen: power off, GRUB entry 4, photo.

## 4aj. Ten steps and the network (10 December 2026, steps 597, 147, 438, 331, 333 to 336, 339, 340, 625)

For the WRX80: plug a network cable into one of the board's LAN ports before you start.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › Help (Pomoć) › Rečnik | a *Rečnik · Dictionary* window: the word of the day large, its meaning, the other seven words; Neo DOS also says the word of the day |
| 2 | `SETENV look srbija`, then `SETENV kraj dobar` | the line is in Cyrillic: *kraj = dobar у ENV: до рестарта (SETENV SAVE ... га чува)*; `ПОМОЋ` and `pomoć` both show the help |
| 3 | Neo DOS's window in front, then menu bar › Window › *Widget or window* | the window becomes a small tile (half size) with its name on a thin strip; drag it anywhere; a double click makes it a window again |
| 4 | Menu bar › View (Izgled) › *Choose a look...*, then click *ICE Look* | the look changes at once, every window stays where it was; Neo DOS shows `setenv save look ice`; after Restart the desk comes up in ICE (if ENVARC: survives on your PC) |
| 5 | `SOUND` | a new line *Sound mode: Everyday ...; the best the converters share: ... kHz, ... bits*; for the rear green jack also *plugged in* or *nothing plugged in* |
| 6 | `SOUND STUDIO`, then `SOUND TEST`, then `SOUND EVERYDAY` | *Sound profile: Studio, 96 kHz, 24 bits* (or what your Realtek takes), the chime plays clean in both; photo of the lines |
| 7 | `GFX` | *Card: 8086:e20b Intel Arc B580 ...*, *Screen: 1920 x 1080 ...*, *Monitor: EDID not read yet ...*, and **Xe display: pipe A runs 1920 x 1080 ...** (read from the card's registers, nothing is written); photo |
| 8 | `GFX MODES`, `GFX PROFILE`, `GFX PROFILE EFFICIENT` | the modes with 1920 x 1080 marked `*` and the fallbacks; the profile options with *greyed* and why; Efficient makes the effects calm |
| 9 | `FSCHECK` | on your PC (no Neo disk yet) *FSCHECK: no Neo disk*; that is right for now |
| 10 | `NET` | one line per network controller of the board, with its PCI id; **photo please**: we need the ids of your LAN and Wi-Fi chips (the ASRock WRX80 Creator R2.0 has Marvell AQtion 10 GbE and Intel Wi-Fi as far as we know). A chip Neo does not drive yet says *found; its driver comes next* |
| 11 | Menu bar › Neo › *Network*, and View › *Screen and card* | Neo DOS comes to the front and runs `NET` or `GFX` |

Same as a list: 1) Help › Rečnik opens the dictionary window; 2) Neo DOS's SETENV line is in Serbian in the look; 3) Window › Widget or window makes a tile and back; 4) View › Choose a look changes it at once and keeps it; 5) SOUND shows the mode and the jacks; 6) SOUND STUDIO plays in the best mode; 7) GFX shows the card, the screen and the Xe pipe; 8) GFX MODES and GFX PROFILE; 9) FSCHECK; 10) NET lists the network chips (photo); 11) the two new menu items.

## 4ak. USB sticks, the Windows partition, the Neo Kit and the Meter (11 December 2026, steps 526, 527, 341, 343, 344, 625 part 2, 336 part 2, 298, 222, 443)

Bring a USB stick formatted in Windows (FAT32 or exFAT, nothing on it you need; Neo writes to it). Leave the network cable in.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Plug the stick in while the desk runs | Neo DOS says *Plugged in: USB port ... USB stick or disk (mass storage, Bulk-Only)*; `MOUNT` lists it, and `USB0:` mounted (FAT32 or exFAT) |
| 2 | `DIR USB0:` and `TYPE USB0:<a text file>` | the stick's files with their long names; the text |
| 3 | `COPY BOOT:README USB0:neo/readme.txt`, then `DIR USB0:neo` | the folder is made, the file is there; on Windows afterwards the file opens and *Scan and fix* finds nothing |
| 4 | `GRAB USB0` | a picture of the screen goes straight to the stick (`USB0:grab-001.qoi`, QOI format; on Windows open it with a QOI viewer or IrfanView) |
| 5 | `RECORD 5 USB0` | a 5 second recording on the stick |
| 6 | `DISMOUNT USB0:`, then pull the stick out | *You can pull the stick out now.*, then *USB stick pulled out.* |
| 7 | `MOUNT` | your NVMe disk(s) with their partitions named (NTFS for Windows, FAT for EFI ...), **`DH1:` = the Windows partition, read only**, the line *NVMe: N I/O queues (one for each processor ...)* in `BOOTLOG`, and the cache line; **photo please** |
| 8 | `DIR DH1:` and `COPY DH1:Windows/win.ini RAM:` (or any small file of yours), then `TYPE RAM:win.ini` | **this is the step-344 promise: a file copied from your Windows partition.** Writing to `DH1:` is refused (read only, on purpose) |
| 9 | `NET` | if your board's LAN is an Intel I210/I211/I225/I226 it is now driven: *link up, 1000 (or 2500) Mb/s, address ...*; Marvell AQtion still says its driver comes next. Photo |
| 10 | `GFX EDID`, then `GFX` | *Monitor: <your monitor's name>* read over the cable (HDMI or DisplayPort), or a line saying why not; photo |
| 11 | Menu bar › Help › *Neo Kit (list)* | a window with tabs *List* and *About*; 100 000 rows; click *Name*, *Town*, *KB* titles (a second click turns it round); click a row; the scroll bar arrows and the wheel |
| 12 | `KIT` in Neo DOS | *Sorted by name in N ms ...*, *KIT: all good.*; photo (the times show the Threadripper's speed) |
| 13 | Look at the Meter tile (right, under the Clock) | new rows VRAM and DISK, and a small lightning bolt beside *Meter* that grows when the processor is busy (try `BENCH`); with View › Effects › Off it stands still |
| 14 | Menu bar › Neo › *Disks and sticks* | Neo DOS comes to the front and runs `MOUNT` |

Same as a list: 1) a stick plugged in shows as USB0:; 2) DIR and TYPE on it; 3) COPY to a new folder, clean on Windows; 4) GRAB USB0; 5) RECORD 5 USB0; 6) DISMOUNT and pull out; 7) MOUNT shows disks, DH1: and the NVMe queues (photo); 8) copy a file from the Windows partition; 9) NET on an Intel chip; 10) GFX EDID; 11) Help › Neo Kit; 12) KIT; 13) the Meter's VRAM, DISK and lightning; 14) Neo › Disks and sticks.

## 4fz. Quill as a small Word (31 December 2026, round 100)

About 25 minutes. So far tried only in the virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu open, then a click on the desk above it; open it again and click *Neo* once more | the menu closes, the desk goes on (**this used to stop the whole desk**); is this the freeze you saw? |
| 2 | Programs › Quill, write two sentences, mark a word, pick a font, a size, a colour, the marker, B, I, U | a white page with real letters; the word changes, the marking stays |
| 3 | The centre button, then the *Title* style; at the bottom of the style list the *Serbia* set, then *Classic* | the paragraph moves; the whole document changes at once |
| 4 | Type a long paragraph, justify it, pull the triangles on the ruler, click the ruler, press Tab | even edges, words divided by Serbian rules; the indent and the tab stop follow |
| 5 | The table button, 3 by 3, type with Tab, pull a line between columns, merge two cells | the table is as you made it |
| 6 | The picture button with a photo of yours (`.jpg`), pull a corner, put it on the right | the text goes beside it; is it quick enough? |
| 7 | Double click on the top of the page: a header `School \| \| {page}`, landscape, margins 2 | the header on every page, the page turned |
| 8 | Ctrl and the wheel; then the window to full size (double click the title) | larger and smaller at the pointer; the page has its grey desk around it |
| 9 | Esc on a note `.md` that has fonts | *Saved as … .odt*, and the note is as it was |
| 10 | The **+** button: *Official letter*, then *CV*; save one as your own template | the letters are ready to fill in; yours is at the bottom of the list next time |
| 11 | Export › PDF, open the PDF in Windows | the same page, Serbian letters, a word can be searched |
| 12 | Export › Word; open it in Word or LibreOffice; change it there, bring it back and open it in Quill | fonts, colours, table and picture are there in both directions; photo of anything that moved |
| 13 | Open an old Word document of yours, with pictures (a copy) | it opens as in Word, or nearly; say what is missing |
| 14 | Export › Print: look at the preview, make a `.pcl` file | pages as on the screen; if you have a LaserJet, copy the file to it and say what came out |
| 15 | Prefs › Language and keyboard: *Quill shows*, *Quill: styles*, *Quill: ruler* | the next document opens that way |
| 16 | `QUILL COUNT`, `QUILL FONTS`, F1 and F2 in the window, `LEARN QUILL` | the counts, the fonts, the help, a lesson in five steps |

The same as a list: 1) the Neo menu and a click beside it; 2) letters; 3) styles; 4) paragraph and ruler; 5) a table; 6) a picture; 7) the page and the header; 8) the zoom; 9) a note that becomes ODT; 10) templates; 11) PDF; 12) Word and back; 13) an old Word document; 14) print; 15) Prefs; 16) commands, help, lesson.

## 4gy. Hi Fi Sound Box with a modern face (1 January 2027, round 125)

About 15 minutes. So far tried only in tests and in a virtual machine. **Write down your BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Hi Fi Sound Box | one window, five rooms at the left, recipes on Start; play, time and volume at the bottom |
| 2 | Maximise it, then pull a corner | everything follows the size, letters stay sharp |
| 3 | *Songs*: type a part of a name without š, č, ž | your music from all the disks, found while you type |
| 4 | Play a song, then press Alt+2 to Alt+5 | the music goes on while you change rooms |
| 5 | A right click on a song › *Edit*, or pull it onto *Edit* | the whole song as a wave, in under a second for a WAV |
| 6 | Press on the wave and pull, Del, then Ctrl+U | the piece is gone, then it is back |
| 7 | Press an effect at the side, move its knob, *Without it* | you hear the change at once, and the sound without it |
| 8 | Alt+Q, *podcast*, Enter; then Ctrl+S | the loudness is set; a new WAV, the old file stays |
| 9 | With a microphone: *Record*, a few sentences; then *Edit*, choose a bad word, *Punch in* | three seconds of the old sound, then you speak over the bad word |
| 10 | *View › Music bed*, choose a song, play | the music goes quieter while the voice speaks |
| 11 | *Make*: press A twice and play the example | two more tracks, up to 16 |
| 12 | The button for the retro face at the top, twice | the hi-fi front, then the modern face again |
| 13 | Settings › Sound | face, workspace, density and start screen |

The same as a list: 1) one window; 2) any size; 3) search; 4) music in every room; 5) a whole song in Edit; 6) cut and undo; 7) effects; 8) Alt+Q and save; 9) record and punch in; 10) music bed; 11) 16 tracks; 12) retro face; 13) Settings.

## 4gx. Quill helps you find, try and show; fonts for each look (1 January 2027, round 124)

About 10 minutes. So far tried only in tests and in a virtual machine. **Write down your BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Quill | pictures of the templates and of your last documents; N gives a blank page |
| 2 | In a document with headings: *View › Navigation* (Ctrl+O), pull one heading over another | the whole chapter moves; Ctrl+U brings it back |
| 3 | Mark a few words, open the list of fonts, go down with the pointer | the words change at once; Esc leaves them as they were |
| 4 | The brush on *Home*, then mark other words | they get the same look |
| 5 | Alt+Q, *margins*, Enter; again Alt+Q, *font 14* | the margins open; the text is 14 |
| 6 | *View › Slides*, arrows, N, a right click, Esc | each Heading 1 is a slide; notes; Dijana points |
| 7 | Win+L through a few looks, then *Programs › Fonts* | letters change with the look, in Neo DOS too; the four places at the bottom say which font it is |
| 8 | In *Fonts* choose PT Sans and press the button in *Icons' names* | only the names under the icons change |
| 9 | Your own picture on the desk, a light and a dark one | the names under the icons can be read on both |
| 10 | Settings › Look, second page: *Size of the text* to 4, then to 5 | the letters grow; at 5 the whole desk does |

The same as a list: 1) start screen; 2) move a chapter; 3) see before choosing; 4) brush; 5) Alt+Q; 6) slides; 7) fonts of looks; 8) a font for icons; 9) names on a picture; 10) size of the text.

## 4gw. Quill: finer type, fonts, a chart (1 January 2027, round 123)

About 7 minutes. So far tried only in tests and in a virtual machine. **Write down your BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Quill type *град, потпис, Ђорђе* in Cyrillic, then italics, font PT Serif | г д п т in italics look as in a Serbian book, not a Russian one |
| 2 | Paste an emoji from a Windows file | a black and white emoji, not a box |
| 3 | Open the list of fonts; click a star | the fonts are in groups, the favourite on top |
| 4 | Open a Word file; *File › Fonts* | it says what stands in for which font, and why |
| 5 | In the Drawer double-click a .ttf, then *Install* | the font is in Quill's list, in the group Mine |
| 6 | Make a table of names and numbers, stand in it, *Insert › Chart*, choose *Pie*, *Done* | the pie is under the table, in the look's colours |
| 7 | Double-click the pie, change a number, choose *Bars*, *Done* | the chart changes where it stands |
| 8 | Save as .docx and open it in Word; export a PDF | the chart is there too |

The same as a list: 1) Serbian italics; 2) an emoji; 3) a star; 4) replaced fonts; 5) install a font; 6) a pie from a table; 7) change it; 8) Word and PDF.

## 4gv. Quill: side panel, small bar, paper (1 January 2027, round 122)

About 7 minutes. So far tried only in tests and in a virtual machine. **Write down your BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Quill: *View › Panel* | the panel opens at the right and the page moves over |
| 2 | Mark a paragraph; in the panel change colour, size, line spacing, alignment | the page changes at every click and the words stay marked |
| 3 | In the panel: *Page* and *Styles* | paper, margins and styles change at once; Ctrl+U takes each back |
| 4 | Mark words with the mouse | the small bar stands over them; B and A+ work; it goes when you type |
| 5 | Pull the slider at the bottom right | the page grows and shrinks; write down if it is slow |
| 6 | Make the window as large as the screen, with a text of 3 pages or more | pages stand side by side; a click lands where you click on each |
| 7 | Prefs › User and profiles › *Quill: paper*: Cream, Night | the paper changes; pictures keep their colours; a PDF stays white |

The same as a list: 1) open the panel; 2) change a paragraph; 3) change the page; 4) use the small bar; 5) pull the slider; 6) look at pages side by side; 7) try cream and night.

## 4gu. Quill's tabs (1 January 2027, round 121)

About 5 minutes. So far tried only in tests and in a virtual machine. **Write down your BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open Quill; click *Insert*, *Page*, *Review*, *View*, *Home* | the buttons under the tabs change, the page does not jump |
| 2 | On *Home*: mark a word, pick a font, a size, B, a colour | the same as the old strip did; lists open under their button |
| 3 | Click the arrow at the right, then a tab | the buttons fold away and come back |
| 4 | Right click a button twice | first it says what it is, then the button is on the tab *Mine* too |
| 5 | F6, arrow down, arrows, Enter | every button works without the mouse |
| 6 | Prefs › User and profiles › *Quill: buttons*: Strip, None, Tabs | the old strip comes back, then no buttons, then the tabs |
| 7 | Win+L to another look with Quill open | the tabs take the colours of the look |

The same as a list: 1) click through the tabs; 2) format a word; 3) fold and unfold; 4) put a button on Mine; 5) try F6; 6) try the old strip; 7) change the look.

## 4gt. Smooth letters and real bold (1 January 2027, round 120)

About 5 minutes. Tried only in the tests and in a virtual machine so far. **Write down the BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look at the menus, the Bar and Prefs | smooth letters, nothing cut off or running over its edge |
| 2 | Prefs › Look › *Letters*: PT Sans, Inter, then Neo 8x16, then the one you like | everything changes at once; write down which reads best on your screen |
| 3 | *Size of the letters* 9, then 12 | everything still fits; write down where it does not |
| 4 | Programs › *Fonts*; arrows, + and - | each font in itself, plain, bold, italic and both |
| 5 | In Quill open a Word file written in Arial or Times with bold and italics | the lines break where they do in Word; the bold is real bold |
| 6 | Export it as PDF and open that in Windows | it looks the same |
| 7 | Win+L to Workbench, Spectrum or High contrast, and back | there the pixel letters stay, then the smooth ones return |

The same as a list: 1) look around; 2) choose letters; 3) choose a size; 4) look at the fonts; 5) open a Word file; 6) make a PDF; 7) try an old look.

## 4gs. Quill: RTF and old documents (1 January 2027, round 119)

About 5 minutes. Tried only in the tests and in a virtual machine so far, and the old formats only on samples we made ourselves, so an old file of yours is worth the most. **Write down the BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Windows make a document in WordPad or Word with a heading, bold words and a table, save it as `.rtf` on a stick; in Neo double-click it | it opens in Quill, looking the same |
| 2 | Change a word, Ctrl+S, open it again in Windows | the change is there, the rest is as it was |
| 3 | Prefs › User and profiles › *Document formats* | the list; Enter turns RTF off and on |
| 4 | If you have an old file (QL Quill, WordStar, Amiga, YUSCII): double-click it | words, headings and bold are there; *the original stays, this is a new ODT* at the lower right |
| 5 | `FILTERS TEST <that file>` | its name and the first lines; write down what it says if something is wrong |
| 6 | `FONTS`, and change the font in Quill | all fonts are there and open quickly (they are packed in a new way) |

The same as a list: 1) open an RTF; 2) change and save it; 3) look at the formats; 4) open an old file; 5) ask what reads it; 6) look at the fonts.

## 4gr. Quill: macros (1 January 2027, round 118)

About 5 minutes. Tried only in the tests and in a virtual machine so far. **Write down the BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Quill F9, 8, Enter on *Record a new macro* | a red *REC* at the top right |
| 2 | Type your name, Enter, then F9, T and *Heading 1*, then type `Diary` | writing works as always |
| 3 | Click *REC*, type `diary`, Enter | *Kept* |
| 4 | T, then Ctrl+D; Esc | the key stands beside the name |
| 5 | On a new line press Ctrl+D | it all happens again, the heading is a heading |
| 6 | In Neo DOS `QUILL MACRO SHOW diary` | a readable program with `ADDRESS QUILL` |

The same as a list: 1) begin the record; 2) work; 3) end it; 4) give it a key; 5) play it; 6) look at the program.

## 4gq. Quill: the writing mode (1 January 2027, round 117)

About 5 minutes. Tried only in the tests and in a virtual machine so far. **Write down the BitLocker key before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open a longer document in Quill, press F11 | the page over the whole screen, the other paragraphs fade, one quiet row at the bottom |
| 2 | Go down with the arrow, then type | the line you write stays in the middle of the screen, without stutter |
| 3 | Click *sound* at the bottom and type | a quiet typewriter, a different sound on Enter |
| 4 | Click *paper* twice | cream, then night: a dark page, light letters, pictures almost the same |
| 5 | Click *words today* | a goal of 250, then 500; the number grows as you type |
| 6 | F11, then F11 again and Esc | each time the window as it was, and the document stays open |

The same as a list: 1) F11; 2) the line in the middle; 3) sound; 4) paper; 5) goal; 6) back to the window.

## 4gp. Quill: phrases and synonyms (1 January 2027, round 116)

About 5 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | In a document type `;;today` and a space | today's date |
| 2 | Write your name and phone, mark them, F9, 5, type `sign`, Enter, Esc | *Kept* |
| 3 | On a new line type `;;sign` and a space | your name and phone |
| 4 | F9, 5; the arrows; Enter | the phrase picked goes in |
| 5 | Type `a quick walk`; right click on *quick* › *Synonyms…*; click *speedy* | *a speedy walk* |
| 6 | The same on a Serbian word | *No synonyms for this word*, or the row is grey |

The same as a list: 1) the date; 2) keep a phrase; 3) call it; 4) pick from the list; 5) a synonym; 6) a word that has none.

## 4go. Quill: quick correct (1 January 2027, round 115)

About 5 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open a document and type `He said "hi" -- ok...` and a space | curly quotes, a dash, three dots; a note at the bottom says what changed |
| 2 | Type `teh`, a space, then Ctrl+U | *the*, and after Ctrl+U *teh* again |
| 3 | Type `End. then` | *End. Then* |
| 4 | F9, I; click *Dashes*; × ; type `a -- b` | the two hyphens stay |
| 5 | F9, I; type `omw on my way`, Enter; Esc; type `omw` and a space | *on my way* |
| 6 | Prefs › Language and keyboard › *Quill: quick correct* › Off, open Quill again | nothing is corrected |

The same as a list: 1) quotes, dash, dots; 2) undo one correction; 3) the capital; 4) a rule off; 5) a pair of your own; 6) Prefs.

## 4gn. Quill: the command line and your keys (1 January 2027, round 114)

About 10 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open a document for the first time | a row at the bottom: *Which keys do you know?*; you can write all the same |
| 2 | F9, then the arrows | 24 commands, the row below says what each does |
| 3 | F9, F; type a word, Enter | it finds the word |
| 4 | F9, K, then 2 | Word is lit, the list shows Word's keys |
| 5 | Esc; mark a word, Ctrl+U, Ctrl+E, Alt+Backspace | underlined, centred, the last one undone |
| 6 | F9, K, 3; Esc; F6, Shift+F7, Alt+F3 | WordPerfect: bold, printing, codes |
| 7 | F9, K, 4; Esc; F3, F2 | QL Quill: the commands, then without the prompts |
| 8 | F9, K; the row *Footnote*, Enter, Ctrl+D; Esc; Ctrl+D | a footnote; the row says *(yours)* |
| 9 | Right click in the smallest window | the whole menu is seen, *Settings of this program* last |

The same as a list: 1) the question; 2) F9; 3) find; 4) choose Word; 5) try its keys; 6) WordPerfect; 7) QL; 8) a key of your own; 9) the right-click menu.

## 4gm. Quill: codes under the page (1 January 2027, round 113)

About 10 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open a Word file with a heading, bold and colours; Alt+F3 | a strip under the page, a coloured tag for every format |
| 2 | Click the tag *Bold*, press Delete | the words stay and are not bold any more; both tags are gone |
| 3 | Ctrl+U | bold again |
| 4 | Click *Size …* or *Colour*, click it again | the list opens; what you pick changes only those words |
| 5 | Arrows left, right, up, down; Enter on *Centre* | the dark tag moves and the page follows; the paragraph form opens |
| 6 | Esc, then write | you write in the text again, the strip follows the cursor |
| 7 | Close with × or Alt+F3, open the file again | the strip stays closed |
| 8 | Prefs › Language and keyboard › *Quill: codes under* › On, open Quill | the strip is there at once |
| 9 | A Markdown file with a link, in English letters | the letters stay Latin |

The same as a list: 1) Alt+F3 on a Word file; 2) take bold away; 3) undo; 4) change a size or a colour; 5) the arrows and Enter; 6) back to writing; 7) close; 8) Prefs; 9) Markdown with a link.

## 4gl. Quill: big documents (31 December 2026, round 112)

About 10 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | `QUILL STATS` | a book of some 300 pages; the last line: *Opening: … ms within 1000 ms* |
| 2 | Open your longest Word file (50 pages or more) by a double click | it opens at once, the page count at the bottom is right |
| 3 | Ctrl+End, write a line, Ctrl+Home, write a word | letters appear as fast as in a short note |
| 4 | Ctrl+A, Ctrl+B, then Ctrl+U | all of it bold, then as it was; the cursor back in its place |
| 5 | Ctrl+A, Delete, then Ctrl+U | an empty page, then the whole text back |
| 6 | Right click › *Properties…* | pages, words, letters, size and how long opening took |
| 7 | Ctrl+S, close, open the same file on Windows in Word or LibreOffice | everything is there, the headings too |
| 8 | Export › PDF, open it on Windows | as many pages as in Quill |
| 9 | F1, the row about Home and End | Ctrl+Home and Ctrl+End stand there |

The same as a list: 1) the book for the test; 2) your longest Word file; 3) writing at the end and at the beginning; 4) bold on all of it and back; 5) delete all and back; 6) Properties; 7) back in Word; 8) PDF; 9) help.

Please write the numbers from row 1 and how many pages your file has.

## 4gk. Arena 22: walls, the colonnade, barrels and wrecks (31 December 2026, round 111)

About 15 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ARENA22`, shoot one place of the back wall | cracks, then a hole you see through, then the part falls; you can drive through the gap |
| 2 | Shoot a pillar by the river | it creaks and shakes, then falls, and the roof with it; under it you are pushed aside, not hurt |
| 3 | Drive over the heap, then hide behind it | you go up and down; low shots stop at it |
| 4 | Look up at the towers behind the back wall and shoot | single windows go dark, glass falls |
| 5 | Drive near a barrel, step back, shoot it | the ring shows how far it reaches; droids inside fall, another barrel in the ring burns too |
| 6 | Round 3: fell an *Ironclad* | its wreck smokes, stops shots, and you can push it |
| 7 | Break the river's wall, throw a droid there (the wave, a barrel) | it falls into the Sava with a splash |
| 8 | Turn fast at full speed | the robot slides a little; Prefs › Devices › *fast turns slide* off: it does not |
| 9 | Win the round | the next one starts with everything mended; *mended between rounds* off: it stays broken |
| 10 | Prefs › Devices › *Arena 22: what breaks* | *Only the objects*: walls and pillars stay whole |

Please write whether the game stays smooth when much falls at once, and whether the sliding helps or annoys.

## 4gj. Arena 22: four new droids and three new weapons (31 December 2026, round 110)

About 15 minutes. Tried so far only in tests and in QEMU. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ARENA22`, round 1 | a swarm of small green *Wasps* beside the Bumblebees; a card says who they are the first time |
| 2 | Win it, look at the top of the upgrade screen | *New: Scatter*; T gives five seconds with it against three droids that stand still, then the cards are back as they were |
| 3 | Round 2: shoot the *Tortoise* from the front, then drive round it | the shield turns the shots with a clear ring; from behind it falls after three hits |
| 4 | Wait where the floor cracks, then another time drive off | the *Mole* comes up there and throws you; the second time it misses |
| 5 | Round 3: look at the walls | *Spiders* walk on them and throw mines; a mine blinks and beeps, and bursts when shot |
| 6 | The mouse wheel, then 1 to 5 | the weapon changes; its name and place light up over the cockpit |
| 7 | 4, hold the button on several droids, let go | red brackets on up to three; the rockets fly to them, also to a Tortoise from the front |
| 8 | 5, hold it on an Ironclad, and through the glass by the river | a steady beam; it heats fast and stops; the glass stays whole |
| 9 | Prefs › Devices › *Arena 22*: how many droids, one kind off, the right button | the next round is so |
| 10 | Win a round while still firing and moving the mouse | the upgrade screen waits; keys and mouse work in it at once |
| 11 | Prefs › Look, Sound, User: the wheel or the buttons *< 1 / 3 >* | every row fits in the window, part by part |

Please write for each new droid and weapon: too easy, right or too hard.

## 4gi. Arena 22: the upgrade screen waits, and every droid has its sound (31 December 2026, round 109)

About 10 minutes. Tried so far only in tests and in QEMU, where sound can be measured but not judged by ear. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ARENA22`, win round 1 while holding the fire button | the upgrade screen stays; nothing is chosen by itself |
| 2 | Click a card, then another | a click only marks; name, what it does, the change in numbers, Dijana's tip below |
| 3 | R once, then R again | three other cards; the second time it says *used today* |
| 4 | *Next round* or Enter | round 2 begins; at the next screen *Your robot* shows what you took |
| 5 | `ARENA22 UPGRADE ALL`, play again | all twelve cards; arrows, 1 to 9 or a click mark |
| 6 | Listen in round 2 and 3 | the Bumblebee buzzes, the Hornet's blades beat, the Ironclad rumbles, each from its side; three beeps before a rocket, a rising hum before the Ironclad fires |
| 7 | Break glass, a barrier, a container, a lamp | four different sounds |
| 8 | C in a round | *Sound on screen*: the name and an arrow to the side it comes from |
| 9 | `GAMESOUND RETRO`, `GAMESOUND PLAY LOCK`, then `GAMESOUND MODERN` | the same sound as from an old chip, then clean |
| 10 | Prefs › User › *Games: droids* and the three below | each slider changes only its group |

Please write which sound is too loud, too quiet or unpleasant: that is what a test cannot tell.

## 4gh. The Arc B580 shows whole pictures: the first try (31 December 2026, round 108)

About 3 minutes, on the PC with the Arc B580. Tried only on a pretend card in tests so far, so **save your work first**. **Write down your BitLocker recovery key before testing.** Neo puts the card back by itself after five seconds; if the picture is not right after that, hold Shift+Alt+Alt for two seconds, and if that does not help, the Reset button.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `GFX MODE` | the pipe, the size and the measured Hz (photo) |
| 2 | `GFX FLIP` | what the try does; nothing happens yet |
| 3 | `GFX FLIP GO`, watch the white bar | 2 seconds it may break into steps, then 3 seconds with straight edges; the desk is back; photo of all the lines |
| 4 | Once more | the same |
| 5 | Move windows, play Arena 22 for a minute | everything as before |

If it says *Neo did not touch the card*, the reason stands there: a photo is all that is needed.

## 4gg. The BIOS from the menu, and Word documents from a stick (31 December 2026, round 107)

About 5 minutes. What you reported about S-188. Tried only in a virtual machine so far. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | A stick with Word documents; double-click the stick on the desk, then a `.docx` with spaces in its name | Quill opens it, with its text |
| 2 | Quill › *Open* (F3) | a window with all the disks on the left; click the stick, a folder, a document: it opens |
| 3 | Quill › *As…* (F4), click the stick, type a name, Enter | the document is on the stick; Windows opens it |
| 4 | F4 again with the same name | a red line says it is there; Enter once more replaces it |
| 5 | An old `.doc`, double-click | Quill says it cannot read it yet and what to do |
| 6 | Programs menu › *Quill: open a document…* | the same window as in 2 |
| 7 | Neo › Starting the PC › *Open the BIOS settings (restart)* | the PC restarts straight into the ASRock settings; if not, send a photo of what Neo said before the restart |
| 8 | In Neo's start menu, *UEFI firmware settings (BIOS)* | the same; say whether 7 or 8 works, or both |

## 4gf. Bluetooth headphones and files from a telephone (31 December 2026, round 106)

About 10 minutes, after 4ge works (the adapter must be on). Tried only in a virtual machine so far. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Hold the headphones' pairing button; S in the *Bluetooth* window, Enter on them | *connected*; Neo's sounds are heard in them |
| 2 | Play a song in Hi Fi Sound Box for a few minutes, move windows meanwhile | even sound without gaps or crackling |
| 3 | The headphones' button for pause, twice | the music stops and goes on |
| 4 | U in the window, twice | the sound goes to your speakers and back |
| 5 | Watch a film or play Arena 22 with them | say how late the sound is |
| 6 | Switch the headphones off while music plays | the sound goes to the card, nothing freezes |
| 7 | Pair an Android telephone; the same number on both, Y | *phone*, *connected* |
| 8 | On it: Share › Bluetooth › Neo, a photo | BT on the Bar turns amber; click, Y, a percentage runs; R opens the folder with the photo; it opens |
| 9 | Once more, N | the telephone says it was refused |
| 10 | T, choose a picture, Enter; accept on the telephone | the picture is on the telephone |

## 4ge. Bluetooth mice and keyboards (31 December 2026, round 105)

About 10 minutes, with one Bluetooth mouse or keyboard. Tried only in a virtual machine so far. **Write down your BitLocker recovery key before testing.** Keep a wired keyboard at hand.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `USB` | a line with *Bluetooth adapter* and its number (yours should be 8087:0032 or 8087:0029); send a photo |
| 2 | Copy `ibt-0041-0041.sfi` (or the file the window names) to a USB stick; `BLUETOOTH`, press W | the file goes to `DH0:devs/firmware/`, a percentage runs, then *Bluetooth is on*; if not, a photo of the line |
| 3 | Hold the pairing button of the mouse, press S in the window | its name, *mouse* and the bars appear within some ten seconds |
| 4 | Enter on it | *Connected*; the pointer moves, the buttons and the wheel work |
| 5 | The same with a keyboard; type the number shown on it, then Enter on it | *Connected*; it types in Neo DOS, with č, ć, š, ž and đ on the Serbian layout |
| 6 | Switch the mouse off, wait ten seconds, switch it on | it comes back by itself within a few seconds |
| 7 | Restart Neo | both come back by themselves, no number |
| 8 | O in the window, then restart; O again | Bluetooth stays off after the restart, and works again after O |
| 9 | F on the mouse | it is gone from the list and does not come back until paired again |

A device paired with Neo must be paired again in Windows if it remembers only one computer.

## 4gd. The suitcase, a picture on the desk, the camera and old letters (31 December 2026, round 104)

About 15 minutes. Tried only in a virtual machine so far, with a pretend camera and made-up Windows data; not yet on a real Windows or with a real camera. **Write down your BitLocker recovery key before testing.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › *I'm coming from…* (or `SUITCASE`), put a USB stick in, press S | the folder `NEO-SUITCASE` with `Pack.cmd` and `pack.ps1` is on the stick |
| 2 | On Windows double-click `Pack.cmd` on the stick; Enter (no) to both questions | the script says what it packed; if Windows shows a warning, send its exact words |
| 3 | The stick back in Neo, `SUITCASE`, F; read the table *how it was, how it is in Neo* | the numbers match your Windows; nothing has changed yet |
| 4 | Enter | the picture from Windows is on the desk, the mouse and the keys are as on Windows; send a picture |
| 5 | U | everything is as it was before Enter |
| 6 | Prefs › Look: *Hours* 12 and 24, *Picture on the desk* Whole and None; restart with a picture | it changes at once; the picture is there after the restart |
| 7 | Switch the keyboard to Cyrillic and type `дир` in Neo DOS | it works as `dir` |
| 8 | If you have a USB camera: Win+Shift+C, allow it, Space, then 2 and Space twice | a photo and a film in `DH0:Documents/Snaps/`; a red dot by the clock while the camera works |
| 9 | Snaps: 3 (stop motion), a few pictures, S; then 5 (notebook) and a sheet of paper | a small film; the sheet comes out straight and white |
| 10 | If you have an old text or subtitles with broken č and ć: `CHARSET`, read the sample, Enter | the letters are right, the old file stays as `.old` |

## 4gc. Full sound, FLAC, OGG and Opus (31 December 2026, round 103)

About 10 minutes. So far tried only in the virtual machine. Copy a few songs of yours to `DH0:Music/`: one FLAC, one MP3, and an OGG or Opus if you have one.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUNDBOX`, play an MP3 you know well, on your 2.0 speakers | stereo, clear highs, bass on the woofer; no crackle and no gaps |
| 2 | Read the grey line under the bar | the file's rate and what the card plays, for example *44.1 kHz, 16 bit; the card plays 44.1 kHz*; send a photo |
| 3 | Play a FLAC; better still one of 24 bits and 96 kHz | it plays; the line says 24 bit and 96 kHz, or that the card plays 48 |
| 4 | Left and right arrow a few times, then Space twice | 5 seconds back and forward, pause and on, without a click |
| 5 | Q three times | Saving (duller, mono), Exact, Full; the music goes on |
| 6 | While music plays, open and close windows and drag one | the music does not stop or crackle; system sounds are heard over it |
| 7 | Double click on a song in the Drawer | Sound Box opens and plays it |
| 8 | If you have a whole album in one FLAC file with a cue sheet inside | its tracks are in the list, with a number |

## 4gb. Keys, mouse, colours and letters for everyone (31 December 2026, round 102)

About 10 minutes. So far tried only in the virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Hold a letter in Quill or Neo DOS on your USB keyboard | it repeats after about half a second |
| 2 | Tools › *Keyboard and mouse…* (or `HANDS`): change *Pointer speed* and *Double click within*, try them in the two boxes, F1, then Esc | the change is felt at once and stays after a restart; F8 puts everything back |
| 3 | In the same window *Mouse from the keypad* on, then 4, 6, 8, 2 and 5 on the keypad | the pointer moves, 5 clicks; turn it off again |
| 4 | Prefs › Access › *Colours for your eye* › *Green is weaker*, then *Colours change pictures and films too* | first only buttons and charts change, then the whole screen; *As they are* brings the old colours back |
| 5 | Prefs › Access › *Readable font* | text in every open program changes at once; say which one you like more |
| 6 | Quick panel (Win+A) › *On-screen keyboard*; type *hvala* in Quill with the mouse only, use a suggested word | letters go into Quill; the SR key changes the layout to Cyrillic and back |
| 7 | `OSK DWELL 900`, rest the pointer on a key without a click | the key types itself after about a second; `OSK DWELL OFF`, `OSK OFF` |

## 4ga. Anti freeze: the desk comes back by itself (31 December 2026, round 101)

About 5 minutes. So far tried only in the virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Neo DOS `HANGS TEST` | the screen blinks, the desk comes back with the same look, Neo DOS says that it was started again |
| 2 | `HANGS TEST STUCK`, then at once open a note: `QUILL OPEN RAM:try.md` (make it first with `QUILL NEW RAM:try.md`) | everything stands still for about 10 seconds, the red box, then the desk comes back, Quill is open and you can type on |
| 3 | `HANGS` | the reason, the time and which comeback it was since the start |
| 4 | Work as usual for half an hour: menus, Quill, Arena 22 | if the desk ever stops, it comes back by itself in about 10 seconds; type `HANGS` and send a photo |
| 5 | If the screen freezes and does **not** come back in 30 seconds | write down what you were doing, whether the mouse moved and whether there was a red box |

## 4fy. Arena 22 from the cockpit (31 December 2026, round 99)

About 12 minutes. So far tried only in the virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Programs › Games and awards › Arena 22, Enter | the view from the cockpit over the square by the Sava at sunset; below it Enemies, the radar, TEMP, SHIELD, SPEED; photo |
| 2 | Move the mouse, hold the left button | the robot turns smoothly, the pointer is hidden, the gun fires; the crosshair turns green when a droid is near it |
| 3 | Hold W and D together, then Q and E, then the left and right arrows | it drives and steps aside at the same time; the arrows turn |
| 4 | Esc, then Enter; then the Win key in the middle of a round | a pause, the pointer comes back; Enter goes on; the Win key pauses too and opens the menu |
| 5 | Fire without stopping | TEMP turns red, the gun stops, and works again after two to three seconds |
| 6 | Drive over a blue, a green and a red pad | the blue one throws you up, the green one mends the shield, the red one hurts |
| 7 | Push a red and white barrier, shoot a lamp down, land on a Bumblebee | the barrier slides, the lamp tips over away from you, the droid is gone |
| 8 | Round 2: wait for a Hornet's rocket | it follows you with smoke; a shot brings it down |
| 9 | K in the game three times, F twice | mouse only (push it ahead to drive), keys only, both; simple and full physics; kept after you leave |
| 10 | Prefs › Devices, the four *Arena 22* rows | the same as you chose in the game; *Fast* and *mouse inverted* work in the next game |
| 11 | `ARENA22 BENCH` | frames a second on your PC; send the line |
| 12 | Play the whole day | three rounds, two upgrades, the story, the awards; is it too hard, too easy, or right? |

The same as a list: 1) the view from the cockpit; 2) the mouse and the left button; 3) two keys at once; 4) Esc and Win; 5) the heat; 6) the pads; 7) the physics; 8) the rocket; 9) K and F; 10) Prefs; 11) BENCH; 12) the whole day.

## 4fx. Large letters, strong contrast, magnifier (31 December 2026, round 98)

About 8 minutes. So far tried only in a virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Win+A, *Large and clear* | the desk larger, white on black, Neo DOS text larger; the same again brings it back |
| 2 | Prefs › User and profiles › *Strong contrast* › White on black; then open Quill, NeoFilm, Hi Fi Sound Box, `TESTER WINDOW` | every one white on black, the chosen row blue with an outline; a picture of anything hard to read |
| 3 | *Black on white*, with one of those windows open | the window changes at once |
| 4 | The pointer on black and on a light picture | black with a clear white edge; is it easy to find? |
| 5 | *Pointer* › Black, white edge, in your usual look | the same pointer there too |
| 6 | Win+plus three times, move the pointer | a lens beside the pointer, larger each time; Win+minus less, Win+Esc off |
| 7 | `ZOOM 2 FULL`, move to the edges, then Alt+Tab | the whole screen larger and smooth; the chosen window comes into view; is it quick enough? |
| 8 | `ZOOM LENS INVERT` | the colours in the lens turned over; the same again turns them back; `ZOOM OFF` |
| 9 | `ACCESS LARGE ON`, then `ACCESS LARGE OFF` | everything large and white on black; then your own look and sizes back |

## 4fw. Tuned for this PC (31 December 2026, round 97)

About 10 minutes. **This is the measurement before and after.** So far tried only in a virtual machine, whose numbers say nothing about your PC.

| # | Try | Expect |
| --- | --- | --- |
| 1 | **Before the update**, still on S-185: `BENCH`, a picture | the numbers to compare with |
| 2 | After the update: `BENCH`, a picture | no number should be more than a tenth worse |
| 3 | `TUNE` | your processor, the cards, the disk, the number of L3 islands (the 3945WX should show more than one); a picture |
| 4 | `TUNE TEST DISK` | MB/s for each request size and the best one; a picture |
| 5 | Prefs › Screen and power › *Tuned for this PC*, then Measure (T) | nine bars after a few seconds; a picture |
| 6 | Use (U), then work a little: windows, the Room, photos | faster or the same; anything drawn wrong is a fault, send a picture |
| 7 | Go back (V), move windows again; then Use | can you see the difference with your own eyes? |
| 8 | Restart, `TUNE` | *In use: measured for this PC* |
| 9 | Put in a USB stick and wait a few seconds | its icon on the desk (did not work in S-185); `HANGS` says there were none |

## 4fv. Menus, lists, colours and F1 (31 December 2026, round 96)

About 8 minutes. So far tried only in a virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `LESSONS`, a right click on a lesson; the same in `ROOM`, `ICONS EDIT`, `SOUNDFONT EDIT` and `TESTER WINDOW` | a menu for what you clicked; a grey row cannot be done now; Esc closes only the menu |
| 2 | `COLOUR`, drag a slider, then P and a click anywhere on the desk | the colour of that place; Enter, then Ctrl+V in Quill types its code; a picture, please |
| 3 | Press C in `ICONS EDIT` | the same picker; Enter brings the colour into the set |
| 4 | `UI NEW list`, `UI TEXT 0 Name;Age\|Ana;9\|Marko;41`, `UI SET 0 columns 2`, `UI SET 0 edit 1`, `UI WINDOW` | a click on a title sorts, a title can be dragged, a second click on a row edits it |
| 5 | Prefs › Look › *Buttons in programs* › Iskra, then `COLOUR` | buttons like an old radio's keys; do you like them? |
| 6 | F1 in the windows Icons, Lessons, Colour and Room | the short help over the window; any key takes it away |
| 7 | Sonic Catcher and Production: right click › *Sound settings* | Sound opens (until now it opened Network by mistake) |

## 4fu. Help with a text, without a model (31 December 2026, round 95)

About 7 minutes. Take a longer text of yours (.md, .txt, .html, .docx) with at least one date still to come. So far tried only in a virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open the text in Quill, then F8 (or right click › *Help with this text…*) | a card at the right edge: the next step, key sentences, dates, related texts; a picture, please |
| 2 | Click a key sentence | Quill marks it in the text; the sentence is the same word for word |
| 3 | Read the picked sentences | do they say what the text is about? If not, send the text or describe it |
| 4 | Click a date, then `TODAY` in Neo DOS | [x] beside the date, the task is in Today with the file |
| 5 | Click a related text | it opens in the same window, and yours is saved |
| 6 | Win+D, `NOTE call the bank on Friday`, then `ASSIST NOTES ADD` | the note is in Today with Friday's real date |
| 7 | `ASSIST` | one to three things that wait |

## 4ft. A lesson as a card beside the program (31 December 2026, round 94)

About 5 minutes. So far tried only in a virtual machine, on a small screen.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Help › Learning › *Lessons…* | nine lessons, First steps is the first |
| 2 | Choose Quill (Enter), then P | Quill opens, and at the right edge of the screen a small card with the first step; it does not cover Quill; a picture, please |
| 3 | Click H1, write a heading, Ctrl+S, then *Check* on the card | *Well done, that's it*, the first mark is green |
| 4 | *Next*, then *Check* at once | *Not yet: I do not see it in the file* |
| 5 | Close Quill with Esc, then *Open* on the card | Quill opens again with your text |
| 6 | Finish the lesson, then Help › Learning › *Lessons…* again | a tick beside Quill; it stays after a restart |
| 7 | Any manual (F2), to its end | the line *A lesson beside the program: Help › Learning › Lessons…* |

## 4fs. Fixes from S-184: the freeze finder, disks on the desk, soft controls (31 December 2026, update S-185)

About 10 minutes, with one USB stick. So far tried only in a virtual machine.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Type `HANGS` right after the start | it says there was none since the start |
| 2 | Work as usual; if Neo freezes, wait up to 30 seconds | a red box at the top of the screen with the reason; **take a photo of it** (the lines *Waits at:* and *Taken at:* matter most), then Reset. If no box comes, say that too |
| 3 | Look at the desk, then plug in a USB stick | icons `DH1:` (Windows) and `DH2:` (DATA) with the partitions' names; the stick's icon comes in about two seconds and goes when you pull it out |
| 4 | Double click the DATA icon, then `DIR DATA:` in Neo DOS | a drawer with your files opens; the same list in Neo DOS (the disk is only read, nothing is written) |
| 5 | The names under the icons on a light and on a dark wallpaper | readable before you select them |
| 6 | The Bar's buttons (Quick panel, look, language), switches in Prefs | rounded in the soft looks, square in Classic, AROS and GEM; a picture, please |

## 4fr. Quill as printed (31 December 2026, round 93)

About 10 minutes, with your own `.md` and `.html` files. Tested so far in a virtual machine only.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `QUILL OPEN DH0:Documents/proba.md`, click *H1*, write a title, Enter, a few words | a white sheet; the title is big, Enter goes back to plain text |
| 2 | Mark a word (Shift and the arrows, or Shift and a click), *B*, then *I* | it is bold and leans; the buttons are lit when the cursor is on it |
| 3 | *·*, three items with Enter, then Enter on an empty one | a list with bullets, and the empty item ends it |
| 4 | *Table*, write, Tab through the cells to the end | cells grow with the words; Tab in the last one makes a new row |
| 5 | *Picture*, the name of a JPEG on your disk | the photo is small, with its name below |
| 6 | Mark words, Ctrl+K, an address, Enter | a blue underlined link; the address is in the status line |
| 7 | F5, look, F5 | the file's own marks, then the page again, the cursor in the same place |
| 8 | Delete, Backspace, Ctrl+U a few times | deletes ahead and back; undo brings it back |
| 9 | Open a web page saved from the Internet (`.html`), change a word, Ctrl+S | text, tables and links are there; scripts and forms are grey boxes; only your word has changed in the file |
| 10 | `QUILL PRINTED` and the file, then `QUILL EXPORT` … `HTML`, open it on Windows | the same headings, lists and table |
| 11 | Prefs › Language and keyboard › *Quill shows* › *The marks*, then open a document; put it back | it opens with the marks; F5 still changes it |
| 12 | F1, F2, a right click, F6 and the arrows | the help, the manual, the menu, and the strip without a mouse |

Same as a list: 1) heading; 2) bold, italics; 3) list; 4) table; 5) picture; 6) link; 7) F5; 8) Delete and undo; 9) a web page; 10) export; 11) Prefs; 12) help and keys.

## 4fq. Sonic Catcher: record sound (31 December 2026, round 92)

About 10 minutes, with a microphone (or a phone on a cable into the blue jack). Recording from the built-in sound chip was tested in a virtual machine; **recording over USB, as on the WRX80 board and from a webcam, was never tried on a real device**, so this list matters.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `CATCH LIST` | the inputs of the sound card and of USB microphones; a photo, please |
| 2 | `CATCH TEST 5` while you talk | the bar jumps with your voice, *lost 0* |
| 3 | If it is silent: `CATCH FROM 2`, `3`…, then `CATCH TEST 5` again | write down which number is which jack |
| 4 | Neo menu › Programs › Hi Fi Sound Box › *Record sound*, talk | green meters and the wave move; it says that nothing is kept yet |
| 5 | R, a few sentences, R, then Space | the take is in the list and you hear yourself at the right speed and pitch, without clicks |
| 6 | + a few times, loud and quiet | amber near the top, CLIP when it is too loud |
| 7 | W, R, wait three seconds, then speak | the take begins with your voice |
| 8 | K (24 kHz mono), a take, L | a take and a louder copy beside it |
| 9 | Record music for a minute from the line input | `take-…`, `_2`, `_3`: Hi Fi Sound Box plays them in order without a gap |
| 10 | Play a song in Hi Fi Sound Box, close it, record, then play again | playing still works after recording |
| 11 | Copy a take to a stick and play it on Windows | sounds the same |
| 12 | `PRIVACY ON`, `CATCH`, then `PRIVACY OFF` | recording is refused while the privacy switch is on |
| 13 | F1, F2, right click, *Lessons* › Sonic Catcher | the help, the manual, the menu and the lesson |

Same as a list: 1) inputs; 2) test; 3) the right jack; 4) window; 5) record and hear; 6) level; 7) wait for sound; 8) voice and louder; 9) a long take; 10) playing after recording; 11) on Windows; 12) privacy; 13) help.

## 4fp. Production: make your own music (31 December 2026, round 91)

About 15 minutes. Tested so far in a virtual machine; not by ear and not on a real PC.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Programs › Hi Fi Sound Box › *Make music*, close with Esc, then `PRODUCTION DEMO` | first an empty song, then the window with a ready čoček in 9/8; a photo, please |
| 2 | Space | the drums go round without a hole, an orange column shows the step |
| 3 | While it plays, click an empty square in the *Bell* row, then again | heard within about half a second, then gone |
| 4 | Tab twice (melody), click a note, then the square above | the note goes, the new one is heard; grey squares are outside the scale |
| 5 | The 2 key, Space | the whole song; a line crosses the bars, the chords grow louder |
| 6 | The 3 key, click the sliders, Q and W | volume, place, echo and tone change; the window is mono, so *Place* is heard only in the WAV |
| 7 | T, Shift+T, M, K, L, G, then U a few times | tempo, meter, key, scale and swing change; U goes back |
| 8 | I on the bass, then on the melody | the next sound is heard at once; note which one sounds bad |
| 9 | E | *Done: 6 files*; `SOUNDBOX` plays `cocek.wav` in stereo; note how long the export took |
| 10 | Copy `cocek.mid` to a stick and open it on Windows | the same čoček in other sounds |
| 11 | A MIDI file from a stick: O, Enter | it says how many notes it took; you recognise the tune |
| 12 | Change something and close with Esc without S, then `PRODUCTION` | you are where you stopped, with the change and a star |
| 13 | F1, F2, right click, *Lessons* › Production | the help, the manual, the menu and the lesson |

Same as a list: 1) open; 2) play; 3) change while it plays; 4) melody; 5) song; 6) mixer; 7) tempo and meter; 8) sounds; 9) export; 10) MIDI on Windows; 11) import; 12) go on; 13) help.

## 4fo. The radio in Hi Fi Sound Box (31 December 2026, round 90)

About 10 minutes, with the LAN cable in (`NET` shows an address). The list comes from radio-browser.info; Neo sends it only the country or the word you look for. Tested so far only against a test station in a virtual machine, so real stations are new here.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Programs › Hi Fi Sound Box › *Radio · Serbian stations* (or `RADIO`) | *Looking for Serbian stations…*, then the window with their names and *live* in place of the length; a photo of the list, please |
| 2 | Enter on a station | it plays in a few seconds, bars and VU move, the song's name is written below (if the station sends it) |
| 3 | Let it play for 10 minutes | no holes and no jumps; write down the station if there are |
| 4 | Space, wait, Space | silence, then the station again, live |
| 5 | Click the name on the Bar | the window goes to the Bar, the radio plays on; the song's name glides there |
| 6 | Try all the stations of the list | each plays, or a sentence below says why not (https, AAC, no answer); write down which ones do not |
| 7 | `RADIO LIST bih`, `RADIO GENRE jazz`, `RADIO FIND beograd` | a new list each time; `RADIO PLAY 1` plays its first |
| 8 | `RADIO ADD http://… My station` with an address you know, then `RADIO STATIONS` | your station stands first and stays after a restart |
| 9 | R in the window, ten times or so | the list again each time, nothing falls over |
| 10 | Pull the LAN cable out while it plays, put it back | *The station stopped* after a while, the desk works; Enter calls it again |

Same as a list: 1) open; 2) play; 3) 10 minutes; 4) pause; 5) the Bar; 6) every station; 7) other lists; 8) your own; 9) R; 10) the cable.

## 4fn. The mini player on the Bar (31 December 2026, round 89)

About 5 minutes, with a few MP3 or WAV files in `DH0:Music/` (or `SAMPLES MAKE`, then `SOUNDBOX SAMPLES:`).

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Programs › Hi Fi Sound Box, Enter on a track | beside the Quick panel's button: previous, pause, next, small moving bars and the track's name; a long name glides |
| 2 | Click pause, play, next, previous on the Bar | the music does it at once |
| 3 | Click the name | the window goes to the Bar, the music plays on; again: the window is back |
| 4 | Turn the wheel over the mini player | the music gets louder and softer (*Music volume* in the window); other sounds stay as they were |
| 5 | Right click on it | the next skin of the window |
| 6 | Prefs › Menus › *Mini player on the Bar* off, then on (or M in the window) | it goes away, the window's own button is back; then it returns |
| 7 | Esc in the window | the mini player goes away |

Same as a list: 1) it shows; 2) the buttons; 3) the name; 4) the wheel; 5) the skin; 6) off and on; 7) closed.

## 4fm. A quiet bed of sound, and the state as sound (31 December 2026, round 88)

About 8 minutes, with the speakers on (line out). Everything here is off until you turn it on.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Prefs › Sound › *Ambient sound › Rain* | soft rain, coming in slowly, without breaks or clicks; let it run for a minute |
| 2 | *Ambient volume* to 60 %, then to 10 % | louder, then hardly there |
| 3 | The sea, A café, A kafana at night, A radio, Follows the look | each one is different; write down which sounds wrong to you |
| 4 | With the rain on, play music in Hi Fi Sound Box, then stop it | on USB sound the rain lies under the music; on a sound chip it waits and comes back after |
| 5 | `FOCUS WORK`, `AMBIENT`, `FOCUS OFF` | silence in Focus, *quiet for now: Focus is on*; the rain comes back |
| 6 | Quick panel (Win+A) › *Ambient sound*, twice | off, then the last one again |
| 7 | *State as sound* on, `AMBIENT STATE TEST`, then `COPY` a folder with more than ten files | eight tones going up and a low one; the copy rises to its end |
| 8 | Restart Neo | what you chose sounds again |
| 9 | *Ambient sound › Off* | silence |

Same as a list: 1) rain; 2) volume; 3) the others; 4) under music; 5) Focus; 6) Quick panel; 7) copying as sound; 8) after a restart; 9) off.

## 4fl. Your own sounds: the sound font editor, sounds of windows, clicks and spoken moments (31 December 2026, round 87)

About 10 minutes, with the speakers on (line out).

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Prefs › Sound › *Sound font › Follows the look*, then open, minimise, restore and close a window | a short sound for each, never louder than the music |
| 2 | *Moments' volume* to 40 %, then open a window | the same sound, quieter; the music keeps its volume |
| 3 | *Edit the sound font* (or `SOUNDFONT EDIT`), click *Done*, click higher in the first bar, N, U | you hear the moment; the pitch rises; a note more; the note is gone again |
| 4 | F1, then F2, then Esc | the short help, the manual, back to the editor |
| 5 | W with a WAV on `DH0:` or a stick (`TALAS NEW 300`, `TALAS SAVE DH0:hit.wav` makes one) | the list of WAV files; Enter puts it in the moment |
| 6 | S, then Prefs › Sound | *Saved and in use: SOUNDS:mine.neosound*; *Mine* is lit; *Follows the look* brings the look's sounds back |
| 7 | E, then `SOUNDFONT IMPORT DH0:mine.neosound.zip` | one ZIP with the font, taken back in |
| 8 | Play music in Hi Fi Sound Box, then `SOUNDFONT MOMENT done` in Neo DOS | the moment sounds over the music, the music does not stop |
| 9 | *Clicks you feel* on; pull a slider to its end, snap a window (Win+left), hold the mouse button on the desk, turn the wheel | a very short soft click each time |
| 10 | `ACCESS CAPTIONS ON`, `SOUNDFONT SAY ON`, `SOUNDFONT MOMENT save` | words on the desk, and the small voice says them |
| 11 | Arena 22 with the sound font on: finish a round, lose a game | *done* and *error* of your font among the game's sounds |
| 12 | `BASIC SOUND MOMENT "done"` (SR `ZVUK TRENUTAK "done"`) | the moment sounds |

Same as a list: 1) windows are heard; 2) volume; 3) the editor; 4) F1 and F2; 5) a WAV; 6) save and Mine; 7) ZIP out and in; 8) over music; 9) clicks; 10) words and voice; 11) Arena 22; 12) Neo BASIC.

## 4fk. A crash with an NVMe disk fixed: the disk's health report (31 December 2026, update S-183)

About 10 minutes, on the installed Neo (NVMe disk) after the update to S-183. Until now Neo asked the NVMe disk for its health report into memory it had already given back, so the disk wrote over another program's memory: Neo could stop with a Guru Meditation soon after the start, or a window could jump.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Start Neo from the NVMe disk and leave it at the desk for 10 minutes | **no Guru Meditation**, no window jumping by itself; photo if it happens (write down the number) |
| 2 | `DISKHEALTH` (SR `ZDRAVLJEDISKA`) | your disk's model, temperature, life used and a verdict; ask it three times in a row, still no crash |
| 3 | Look at the thin status strip under the menu bar | no amber line about the disk if the disk is healthy; a click says why |
| 4 | Open and close Quill, Hi Fi Sound Box and the Drawer a few times | all open and close as before |

Same as a list: 1) 10 minutes on the desk, no crash; 2) DISKHEALTH three times; 3) the status strip; 4) programs open and close.

## 4fi. Quill opens and saves Word and LibreOffice documents (30 December 2026, step 766, Quill's half)

About 10 minutes. Bring on the stick (or put in `DH0:Documents/`) one real `.docx` from Word and one `.odt` from LibreOffice, best with headings, bold, a list, a table and a picture.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `QUILL OPEN USB0:yours.docx` (or a double click on it in the Drawer, or `OPEN USB0:yours.docx`) | Quill's window, the bottom line says *Markdown · DOCX*; headings with `#`, **bold** and lists as in Word; picture of the window please |
| 2 | If the document has pictures or footnotes | Neo DOS says *N things (pictures, notes, comments, frames) Quill does not keep in the text; the original is kept as* `yours.orig.docx` |
| 3 | Change a word, Ctrl+S, Esc | saved; on Windows Word opens `yours.docx` with your change, the headings still headings, the list still a list (the pictures are in `yours.orig.docx`) |
| 4 | The same with your `.odt` | the bottom line says *Markdown · ODT*; LibreOffice opens it after saving |
| 5 | `CONVERT DH0:Documents/Beleska.md` | the list now also offers *DOCX a Word document* and *ODT a LibreOffice document* |
| 6 | `CONVERT DH0:Documents/Beleska.md TO DOCX` and `… TO ODT` | *Converted: DH0:Documents/Beleska.docx* and `.odt`; both open in Word and LibreOffice on Windows, in Serbian letters (č, ć, ž, š, đ and Cyrillic) |
| 7 | `CONVERT USB0:yours.docx TO MD`, then `TYPE USB0:yours.md` | the text as Markdown |
| 8 | `QUILL EXPORT DH0:Documents/Beleska.md DOCX TO USB0:test.docx` | *Quill, export: … → USB0:test.docx (docx)*; open it on Windows |
| 9 | In Quill's window F3 (*Open*) | `.docx` and `.odt` files are in the box too |
| 10 | `QUILL NEW DH0:Documents/nov.odt`, then `QUILL OPEN DH0:Documents/nov.odt` | a small sample document opens in the window |

Same as a list: 1) a Word document in Quill; 2) pictures counted, original kept; 3) saved, Word opens it; 4) the same with ODT; 5) CONVERT lists DOCX and ODT; 6) a note to DOCX and ODT; 7) DOCX to MD; 8) QUILL EXPORT DOCX; 9) F3 shows docx and odt; 10) QUILL NEW .odt.

## 4fj. 60 icons, a look's own icons, mixing sets (30 December 2026, round 86)

About 4 minutes, keyboard and mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ICONS LIST` | 60 icons in four groups (drives and devices, drawers, file types, system and programs), each with its number |
| 2 | `DRAWER DH0: GO` | Markdown, HTML and Quill files have their own icons |
| 3 | Win+L to Roots, then to Spectrum, then to Kids Soft | the desk's DH0: is a cassette in Spectrum; in the Drawer Music is a record in Roots; Help is a smiling face in Kids Soft |
| 4 | View › Look › *Icons › Bigger on the desk* three times | DH0:, RAM: and the Bin at 64, then 96, then 16 px; the column widens and nothing overlaps |
| 5 | `ICONS MIX drives neon`, then `ICONS MIX` | the disks on the desk in Night Neon, the rest in the look's set; the list says so |
| 6 | `ICONS TAKE 6 geos` | the Bin on the desk in black and white GEOS pixels |
| 7 | `ICONS EDIT 1`, T a few times, then O, Esc | the line *On the desk and in the Drawer from the set: …* changes with each T; O gives it back |
| 8 | `THEME RESET` | *Icons back to factory*: icons follow the look, 48 px, no mixing |

Same as a list: 1) ICONS LIST; 2) new file icons in the Drawer; 3) a look's own icons; 4) bigger desk icons; 5) ICONS MIX; 6) ICONS TAKE; 7) T and O in the editor; 8) THEME RESET.

## 4fh. Sound fonts and the clicks you feel (30 December 2026, round 85)

About 4 minutes, with the speakers on (line out).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUNDFONT` | 33 fonts, one per look, and *Now: no font*; the sounds are quiet until you pick one |
| 2 | `SOUNDFONT USE AUTO`, then Win+L a few times and `SOUNDFONT PLAY done` after each | the same moment in the voice of each look (chime, QL beeps, marimba, frula, chip tunes…) |
| 3 | `SOUNDFONT MOMENTS` | 40 moments in seven groups, each with a line saying when it sounds |
| 4 | `SOUNDFONT PLAY error frula`, `SOUNDFONT PLAY mail neon` | an error on the frula, mail in Night Neon's synth |
| 5 | `SOUNDFONT MAKE moj FROM candy`, `SOUNDFONT INFO moj`, `SOUNDFONT USE moj` | *Made: SOUNDS:moj.neosound/font.txt*, *moments 40/40*, *your font moj*; change a line in `DH0:sounds/moj.neosound/font.txt` with Quill and hear it |
| 6 | `ASSIGN` | `SOUNDS:` is DH0:sounds/ |
| 7 | `CLICKS ON`, then `DRAWER DH0: GO` and the up arrow at the first icon | a very short soft click at the edge (also in TESTER WINDOW and LESSONS) |
| 8 | `SOUNDPROFILE MEETING` | no moments sound |

Same as a list: 1) SOUNDFONT; 2) fonts follow the look; 3) MOMENTS; 4) PLAY in another font; 5) a font of your own; 6) SOUNDS:; 7) CLICKS; 8) quiet in a meeting.

## 4fg. The icon colour editor (30 December 2026, round 84)

About 3 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Prefs › Look › *Icons › Edit colours…* (or `ICONS EDIT`) | a window *Icons*: the icon big on the left, the set's 16 colours top right, a box of new colours under them (picture) |
| 2 | Left and right arrows, or a click on a small icon under the big one | the icon changes |
| 3 | Click the blue colour (the fourth), then red in the box | the USB stick and every blue part turn red at once; the line says *not saved* |
| 4 | S, then Esc | *Saved iconset=mine*; the desk icons use your colours |
| 5 | `ICONS EDIT` again, F, S | the factory colours of the set you started from come back |
| 6 | `ICONS SET LOOK`, then `ICONS SET MINE` | the look's set, then your set again |

Same as a list: 1) the editor; 2) choose an icon; 3) change a colour; 4) S keeps it; 5) F factory; 6) ICONS SET MINE.

## 4ff. A set of icons for every look (30 December 2026, round 83)

About 3 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ICONS SETS` | 33 sets, one per look, with the style (gradient, flat, pixel, neon) and *<- now* beside the one in use |
| 2 | Win+L a few times (or Prefs › Look › another look) | the desk icons (DH0:, RAM:, Bin) change colour with the look; GEOS black and white, Spectrum in ZX colours, Night Neon dark with cyan edges (photo) |
| 3 | `ICONS SET neon`, then `DRAWER DH0: GO` | the Drawer's icons in Night Neon, whatever the look |
| 4 | `ICONS SET LOOK` | the icons follow the look again |
| 5 | Prefs › Look: *Icons › Follow the look* and *Icons › All sets* | the same as 4 and 1 |
| 6 | `ICONS` | *33 look sets, each draws all 34 icons: 2244* and *ICONS: all good.* |

Same as a list: 1) ICONS SETS; 2) icons follow the look; 3) ICONS SET neon; 4) ICONS SET LOOK; 5) Prefs › Look › Icons; 6) ICONS check.

## 4fe. The base set of icons (30 December 2026, round 82)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look at the desk's left column | DH0: as a grey disk with a green light, RAM: as a green memory bar with gold pins, the Bin as a grey pail (picture) |
| 2 | `ICONS` in Neo DOS | 34 icons (Disk to Disk image), each in four sizes, then *ICONS: all good.* (photo) |
| 3 | `DRAWER DH0: GO` | programs as a rocket, a PDF with a red band, a picture as hills and a sun, a sound as two notes, a ZIP as a box with a zip, an unknown file with a question mark |
| 4 | Menu bar › View › Look › High contrast, look at the desk again | the three desk icons only in black, white and yellow |
| 5 | Help › Neo Kit › the *Icons* tab | as many icons as fit the tab, all sharp |

Same as a list: 1) desk icons; 2) ICONS; 3) Drawer icons by file type; 4) high contrast; 5) Neo Kit Icons tab.

## 4fd. The lessons in a window (30 December 2026, round 81)

About 3 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › Help › Learning › *Lessons…* (or `LESSONS`, SR `LEKCIJE`) | a window *Lessons* with four lessons: Quill, NeoFilm, Gramophone, the Room (picture) |
| 2 | Down arrow, Enter (or click a lesson twice) | the lesson's steps, the same words as `LEARN FILM` |
| 3 | P | the window closes and NeoFilm opens, to try the steps |
| 4 | `LESSONS` again, open a lesson, Esc, Esc | the first Esc goes back to the list, the second closes the window |

Same as a list: 1) Help › Lessons; 2) a lesson's steps; 3) P tries it; 4) Esc back and close.

## 4fc. The disk's health on the status strip (30 December 2026, round 80)

About 1 minute.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `DISKHEALTH` | the NVMe disk's numbers and a verdict (photo) |
| 2 | `LIGHTS` | with a healthy disk no disk line; if the verdict was *keep an eye on it* or *failing*, an amber line about the disk |
| 3 | Look at the thin strip under the menu bar | amber only when the disk (or something else) waits for you |

Same as a list: 1) DISKHEALTH; 2) LIGHTS; 3) the strip.

## 4fb. Renaming in the Drawer with F2 (30 December 2026, round 79)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `WRITE DH0:pismo.txt zdravo`, then `DRAWER DH0: GO` | the Drawer with *pismo.txt* among the icons |
| 2 | Click *pismo.txt* once, press F2 | the status line says *New name: pismo.txt* and the name is framed (picture) |
| 3 | Backspace four times, type `md`, Enter | Neo DOS shows *Renamed DH0:pismo.txt to DH0:pismomd*; the icon has the new name |
| 4 | F2 again, then Esc | the old name stays |
| 5 | Right click on an icon › *Rename (F2)* | the same as 2 |
| 6 | `UNDO` in Neo DOS | the old name comes back |

Same as a list: 1) the Drawer; 2) F2; 3) Enter renames; 4) Esc keeps it; 5) the menu entry; 6) UNDO.

## 4fa. Writing an image to a USB stick (30 December 2026, round 78)

About 5 minutes. **Use a spare stick: everything on it is erased.** Two sticks: one with the image (FAT32, from Windows), one to be written.

| # | Try | Expect |
| --- | --- | --- |
| 1 | On Windows, copy `neo-update.tar` (or any small .img) and its `.sha256` to the first stick; in Neo, `MOUNT` | both sticks listed as USB0 and USB1 |
| 2 | `IMAGE WRITE USB0:<file> TO USB1` | *The image's SHA-256 matches its .sha256 file*, the image's size, the stick's name, and the warning; nothing written yet (photo) |
| 3 | The same with `YES` at the end (SR `DA`) | the percentages, then *Written ... every piece read back and the same* |
| 4 | `IMAGE WRITE USB0:<file> TO USB0 YES` | refused: the image is on the very stick that would be erased |
| 5 | Menu bar › Disks › *Write image to USB stick…* | Neo DOS shows how to use `IMAGE WRITE` |

Same as a list: 1) two sticks; 2) the plan and the warning; 3) YES writes and checks; 4) refused from the same stick; 5) the Disks menu item.

## 4ez. The real-time memory's timing test (30 December 2026, round 77)

About 1 minute; nothing to click, the boot does it.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Boot with `neo.test` (in the start menu press E and add it to the boot line) | *Self-test: TLSF real-time allocator ok (... 3 steps per allocation and 3 per free at most (constant time) ...)*; photo |
| 2 | Compare the *worst allocation ... cycles* number with the QEMU one (about 670 000) | on the Threadripper it is far lower; the steps stay 3 and 3 |

Same as a list: 1) the TLSF line says constant time; 2) the cycles number on real hardware.

## 4ey. What is new in this release and the Generalka label (30 December 2026, round 76)

About 1 minute.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Help › About… › *What is new in this release* (or `WHATSNEW` / `NOVO`) | this release's news in English, the first line says every fourth release is a Generalka (picture) |
| 2 | `VER` | the line *Release: new features (every fourth one is a Generalka, fixes only)* |
| 3 | After an update from a stick (`RENEWAL`) | *What is new* shows the same lines as `WHATSNEW`, the release's kind first |

Same as a list: 1) What is new; 2) VER; 3) Renewal shows the same news.

## 4ex. Settings of this program from Hi Fi Sound Box, Quill, NeoFilm and the Drawer (30 December 2026, round 75)

About 3 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUNDBOX`, right click in the window › *Settings of this program* | the Prefs window opens at once on Sound, while Hi Fi Sound Box keeps running (picture) |
| 2 | The same in Quill (`QUILL OPEN DH0:letter.txt`) | Prefs › Language and keyboard |
| 3 | The same in NeoFilm (`FILM`) | Prefs › Screen and power |
| 4 | The same in the Drawer (`DRAWER DH0: GO`) | Prefs › Look |
| 5 | Win+, (comma) or right click on the window's title › *Settings of this program*, with Hi Fi Sound Box in front | the same as 1 (before, Neo DOS waited for Hi Fi Sound Box to close) |

Same as a list: 1) Hi Fi Sound Box › Sound; 2) Quill › Language; 3) NeoFilm › Screen; 4) Drawer › Look; 5) Win+, and the window's title.

## 4ew. Event scripts in Prefs and the screen saver's event (30 December 2026, round 74)

About 3 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `PREFS WINDOW screen` (or Prefs › Screen and power) | the rows *Event scripts* (a switch), *Event scripts: the list* and *Script when the saver starts* (picture) |
| 2 | *Script when the saver starts* › Open (or `EVENTS EDIT blank`) | Quill opens DH0:s/on-blank with a short example in comments |
| 3 | Add the line `ECHO the saver started`, Esc, then `SAVER STARS` and `SAVER TEST` | the saver starts, and Neo DOS shows *Event blank* and *the saver started* |
| 4 | The *Event scripts* switch to Off, then `SAVER TEST` again | the saver starts, the script does not run |
| 5 | `EVENTS` | five rows: start, network, stick, shutdown, blank |

Same as a list: 1) the page in Prefs; 2) EVENTS EDIT; 3) the saver's event; 4) the switch stops it; 5) EVENTS.
## 4ev. Sound to the speakers, the boot menu without Windows, Neo DOS waits in the menu, Hi Fi Sound Box (was Gramophone) with MP3 and Hi-Fi (30 December 2026)

About 10 minutes, speakers on the line out, an MP3 or two on the stick or in `DH0:Music/`.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Start Neo from the disk (or the stick) and wait 10 minutes with music or without | **no freeze**: HDMI sound is off for now; `BOOTLOG sound` says *HDMI sound: off for now, sound goes to line out* and *controller ...:e2f7 is the graphics card's HDMI sound, off for now* |
| 2 | `SOUND TEST` | the bell from the **speakers** (line out), not from the monitor |
| 3 | `SOUND OUT HDMI` | *HDMI sound is off for now, until the graphics driver is done; the sound goes to the speakers (line out).* |
| 4 | Restart and look at Neo's start menu | rows: Neo, text only, self-test, restart through the BIOS, Minimum, **UEFI firmware settings (BIOS)**; **no Windows row**, so no BitLocker question. Windows: F11 at the start, or *UEFI firmware settings* |
| 5 | The desk after the start | **no Neo DOS window**; Neo menu › *Neo DOS* opens it (and it then stays as before) |
| 6 | With Neo DOS put away: Neo menu › Help › *Last crash (GURU)* or Menu bar › Neo › *Check the system* | Neo DOS stays away; the answer comes in a window **Neo says** (OK, Copy, Up/Down); a short answer comes as a notification instead; picture |
| 7 | Open Neo DOS (Neo menu › Neo DOS), then the same menu item | now the command shows in Neo DOS, as before |
| 8 | Help › Testing › *Tester's desk* | the test tasks **window** opens (not text in Neo DOS) |
| 9 | Neo menu › Programs › Hi Fi Sound Box | the **Hi-Fi line**: a black and silver deck with an amber display, the level bars and a spectrum; in the Roots look the turntable stays; picture |
| 10 | In Hi Fi Sound Box press **O** (or the *O folder…* button) | the folder chooser: *Play this one*, `..`, the disks, the folders with their number of tracks; Enter opens a folder, the first row plays it |
| 11 | Choose a folder with MP3 files, Enter on a track | the MP3 plays; the display says *PLAY MP3*, the time runs, the spectrum moves with the music; tell us if it stutters (the decoder runs on the processor alone) |
| 12 | Press **V** twice, then once more | the spectrum, the wave (oscilloscope), back to the display; it stays after closing |
| 13 | Right and left arrows on an MP3 | 5 seconds forward and back |
| 14 | Neo menu › Hi Fi Sound Box on the desk (the tile), outside Roots | the Hi-Fi tile with the display; in Roots the record and the visualisation **under** the turntable, not over it; picture |

Same as a list: 1) no freeze, HDMI off; 2) SOUND TEST on the speakers; 3) SOUND OUT HDMI is off; 4) no Windows in the start menu; 5) no Neo DOS at the start; 6) the Neo says window; 7) Neo DOS opened, then the menu; 8) the Tester's desk window; 9) Gramophone Hi-Fi; 10) the folder chooser; 11) MP3 plays; 12) V for spectrum and wave; 13) the arrows on MP3; 14) the tile.

## 4eu. The lock screen with hidden messages, the whole message to the clipboard (26 December 2026, round 73)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `TIMER 0:05`, then at once `LOCK` (or Win+Shift+L) | the *Locked* screen over everything; the windows stay open (before, locking closed the front window and the screen did not show) |
| 2 | Wait 5 seconds | the lock screen says *1 waiting (hidden)*, without the message's text (picture) |
| 3 | Enter (or the PIN, then Enter) | the desk comes back, and only then Dijana says *Time is up!* |
| 4 | `VER`, then right click in the Neo DOS window › *Copy the whole message* | Neo DOS says the last command's whole output is in the clipboard |
| 5 | Right click › *Clipboard to Cyrillic*, then *Clipboard to Latin* | Neo DOS shows the clipboard in Cyrillic, then in Latin |

Same as a list: 1) LOCK shows the screen; 2) the count of hidden messages; 3) the message after unlocking; 4) Copy the whole message; 5) Cyrillic and Latin.

## 4et. The Drawer with keys and mouse, and three fixes (26 December 2026, round 72)

About 4 minutes with the mouse and a speaker.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Disks › *Drawer DH0: as icons* (or `DRAWER DH0: GO`) | a *Drawer* window, the first icon blue; Neo DOS says which keys work |
| 2 | The arrows, then arrow down on the last row | the blue frame moves over the icons; at the bottom the drawer scrolls a row if there are more files (picture) |
| 3 | `H`, then `H` (or F3); `N` (or F4) | hidden files show and go; notes go and come back |
| 4 | Right click in the Drawer | the menu *Open, Hidden files, Notes, Copy link, Back to Neo DOS*, with the key beside each entry |
| 5 | Click an icon, then click the same one again (or Enter) | the first click chooses it, the second opens it as `OPEN` does (a sound in Talas, text in Quill) |
| 6 | `L`, then Esc, then `CLIP` | `neo:folder/DH0:`; after Esc the Drawer stays open and Neo DOS is free |
| 7 | `SET lang sr`, then `SOBA` | the window title and the Bar button say *Soba* (it was *Room*) |
| 8 | `GRAMOPHONE DH0:Music/` on a PC with an HDA sound card (built-in sound), Enter | the song plays and the time runs (it stood at 0:00 / 0:00); at the end of the disc *The end of the disc.* shows at once |
| 9 | `VIDEO TITLE VHS Leto na Adi`, `FILM`, Tab, choose vhs-leto-na-adi.ass, Enter | at the Quick level a T track appears with the title (before, the title was on no track) |

Same as a list: 1) the Drawer with keys; 2) arrows and scrolling; 3) H and N; 4) right click; 5) two clicks open; 6) L and Esc; 7) Soba; 8) Gramophone with HDA; 9) the T track in NeoFilm.

## 4es. The Drawer's notes, hidden files and link (26 December 2026, round 71)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ECHO zdravo > DH0:pismo.txt`, `ECHO tajna > DH0:.skriven`, `FILENOTE DH0:pismo.txt "Za baku"`, then `DRAWER DH0:` (or Disks › *Drawer DH0: as icons*) | pismo.txt has a yellow corner and *Za baku* under its name; .skriven is not shown; the strip at the bottom and Neo DOS say how many files are hidden (photo) |
| 2 | `DRAWER HIDDEN ON`, then `DRAWER HIDDEN OFF` | the hidden files come in (with a grey line under them), then go again |
| 3 | `DRAWER NOTES OFF`, then `DRAWER NOTES ON` | the notes go and come back |
| 4 | `DRAWER LINK` (or Disks › *Drawer › Copy link*), then `CLIP` | `neo:folder/DH0:`; typing that link lists DH0: |

Same as a list: 1) note and hidden count; 2) HIDDEN; 3) NOTES; 4) LINK.

## 4er. Pause from the Caretaker and Neo DOS (26 December 2026, round 70)

About 1 minute.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RUN hello-window &` (the & keeps Neo DOS free), then `FREEZE hello-window` | the window turns frosted with a snowflake, as with the Bar button (photo) |
| 2 | `THAW hello-window` | the frost goes, the window is lively again |
| 3 | `CARETAKER`, then *Hold* on the hello-window row, then *Go* | the window frosts and thaws with the button |

Same as a list: 1) FREEZE frosts; 2) THAW thaws; 3) the Caretaker's Hold and Go.

## 4eq. Pause a program and copy a Prefs link (26 December 2026, round 69)

About 2 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RUN hello-window`, then right click its button *Zdravo!* on the Bar › *Pause or go on* | the window turns pale as frosted glass with a blue snowflake in the middle; a small snowflake on its Bar button (photo) |
| 2 | The same item again | the frost goes, the window is lively again |
| 3 | The same item on Quill (`QUILL OPEN RAM:a.txt`) | nothing is paused; Dijana says the window runs inside Neo DOS, which is not paused |
| 4 | Prefs › Look › *Copy link* (top right), then `CLIP` in Neo DOS | the button says *Link copied*; CLIP shows `neo:prefs/look`; typing that link opens the Look page |

Same as a list: 1) pause, frost; 2) go on; 3) Quill is not paused; 4) Copy link.

## 4ep. Rounded menus (26 December 2026, round 68)

About 1 minute with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In a round look (Neo Silver, Candy), open the menu bar's *View*, then *Look ›* | the menu and its submenu have small rounded corners, like the windows (photo) |
| 2 | Right click a tile, and open the Neo menu | the same rounded corners |
| 3 | Win+L to the ICE Look | the menus are square again |
| 4 | `MENU SET ROUND OFF` (or Prefs › Look › *Rounded menus*), then `MENU SET ROUND ON` | square menus in every look, then round again |

Same as a list: 1) View and Look › rounded; 2) right click and Neo menu; 3) ICE square; 4) OFF and ON.

## 4eo. The see-through Bar (26 December 2026, round 67)

About 1 minute.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `MENU SET TRANSLUCENT 60` (or Prefs › Look › *See-through Bar and menu*) | the Bar at the bottom and the menu bar at the top take the colours of the desk behind them, softly (photo) |
| 2 | Change the look with Win+L a few times | the bars follow each new desk |
| 3 | `MENU SET TRANSLUCENT 0` | the bars are solid again |

Same as a list: 1) see-through on; 2) follows the look; 3) off.

## 4en. Disks and the Bin on the desk (26 December 2026, round 66)

About 2 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look at the top of the desk's left column | three icons: DH0:, RAM: and the Bin (*Kanta* in Serbian) (photo) |
| 2 | Double click *DH0:* | Neo DOS comes to the front and shows DH0: as a drawer of icons (`drawer DH0:`) |
| 3 | Double click the Bin | Neo DOS shows what is in the Bin (`bin`) |
| 4 | `DESK ICONS OFF`, then `DESK ICONS ON`; also Prefs › Look › *Disks and the Bin on the desk* | the icons go and come back; an iconified window (`ICONIFY`) sits under them |

Same as a list: 1) three icons; 2) DH0: opens; 3) the Bin opens; 4) OFF and ON.

## 4em. The Kids Soft look (26 December 2026, round 65)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | View › Look › *Look › Kids Soft* (or `SETENV SAVE look kidsoft`, SR `meko`) | a sky blue to meadow green desk with big soft bubbles, sunny yellow title bars, thick rounded window edges (photo) |
| 2 | `TESTER WINDOW`, then the three round buttons one by one | big round buttons with white signs: blue minus minimizes, green square makes it big, red cross closes |
| 3 | Win+L after Night Neon; `LOOKMENU` | Kids Soft is the last look; Dijana says *Kids Soft: big, bright, nothing tiny.* |

Same as a list: 1) Kids Soft on; 2) big round buttons work; 3) Win+L and LOOKMENU.

## 4el. The Night Neon look (26 December 2026, round 64)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | View › Look › *Look › Night Neon* (or `SETENV SAVE look neon`, SR `nocnineon`) | a dark violet desk with a row of houses along the bottom, their roofs and signs outlined in pink, cyan, purple and orange (photo) |
| 2 | `QUILL OPEN RAM:a.md`, `TESTER WINDOW` | each window has its own neon outline and name colour (the same window always the same colour); three neon rings: cyan minimizes, orange makes it big, pink closes |
| 3 | Win+L after Candy; `LOOKMENU` | Night Neon is the last look; Dijana says *Night Neon: Terazije after midnight.* |

Same as a list: 1) Night Neon on; 2) neon outlines and rings work; 3) Win+L and LOOKMENU.

## 4ek. The Candy look (26 December 2026, round 63)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | View › Look › *Look › Candy* (or `SETENV SAVE look candy`, SR `ratluk`) | a rose to pistachio desk with soft pinstripes, rose gel title bars with a shine on top, round title buttons: pistachio minimizes, honey makes it big, rose closes (photo) |
| 2 | `QUILL OPEN RAM:a.md`, then the three round buttons one by one | each does what its square did in other looks |
| 3 | Win+L until Candy comes after First Desk; `LOOKMENU` | Candy is the last look in both; Dijana says *Candy: rose and pistachio, glossy.* |
| 4 | `MANUAL QUILL` | the key list now has Ctrl+T, Ctrl+N, Ctrl+P, F7 and the right click |

Same as a list: 1) Candy on; 2) round buttons work; 3) Win+L and LOOKMENU; 4) Quill keys in the manual.

## 4ej. Windows keep their place, Win+Space knows verbs (26 December 2026, round 62)

About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `TESTER WINDOW`, drag the window by its title to the top left, Esc, then `TESTER WINDOW` again | the window opens where you left it (photo) |
| 2 | `WINDOW PLACES FORGET`, Esc in the Tester, `TESTER WINDOW` | the window is back at its usual place |
| 3 | `WINDOW PLACES OFF`, then row 1 again; `WINDOW PLACES ON` | while off it always opens at the usual place; Prefs › Menus shows the switch |
| 4 | Win+Space, type `write a letter`, Enter | the first line says *For that: … (DO write a letter)* before the rest of the results |

Same as a list: 1) the place is kept; 2) FORGET; 3) OFF and ON; 4) Win+Space with a verb.

## 4ei. Try before you click, the long press and the 100 ms rule (26 December 2026, round 61)

About 3 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › View › Look, point at *Look › Starke* without clicking | the desk turns Starke at once (photo); point away (or close the menu) and the old look is back |
| 2 | The same, then click *Look › Starke* | Starke stays; Neo DOS shows `setenv save look starke` |
| 3 | `LOOKMENU`, point at a few looks in the chooser, then move the pointer off the list | each look shows while pointed at; off the list the old one is back; a click keeps one |
| 4 | Hold the left button still on an empty part of the desk for about a second | the desk's right-click menu opens where you hold (photo) |
| 5 | `GESTURES` | a table of eight actions with mouse, keys and touch; *Long press* says it works |
| 6 | `GESTURES HOLD OFF`, then row 4 again; then `GESTURES HOLD ON` | no menu while off; it comes back when on |
| 7 | Click around the desk for a minute (menus, windows), then `SPEED ANSWER` | a notification *ANSWER n clicks: average … ms, slowest … ms, over 100 ms …*; write the numbers down |
| 8 | `MENU SET PREVIEW OFF`, then row 1 again; then `MENU SET PREVIEW ON` | no preview while off; Prefs › Look shows the same switch |

Same as a list: 1) point at a look in the View menu; 2) click keeps it; 3) the chooser; 4) long press on the desk; 5) GESTURES; 6) HOLD OFF and ON; 7) SPEED ANSWER numbers; 8) the preview switch.

## 4eh. Test tasks as a list in a window (25 December 2026, round 60)

About 3 minutes with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › Help › Testing › *Test tasks (list)* | a window *Tester*: buttons on top, rows with a box, number, tag and task; the first open task is chosen; below it *Try* and *Expect* in full (photo) |
| 2 | Press P, then F | the box turns green, then the next one red; the selection moves on |
| 3 | Press C, type a few words, Enter | *Comment kept.*; the comment shows under the task and a `*` at the end of its row |
| 4 | Click a box a few times | open › passed › failed › skipped › open |
| 5 | Press O | only open tasks stay; O again shows all |
| 6 | Press F1, then any key | the window's own help, then back to the list |
| 7 | Press R, type `proba`, Enter | *The bug report is written*; `DIR USB0:` (or DH0:) shows neo-bug-report.md |
| 8 | Press E, Esc, then `TESTER TASKS 1` | tester-results.txt and .md written; Neo DOS shows the same marks |

Same as a list: 1) the window; 2) P and F; 3) a comment; 4) clicks on a box; 5) open only; 6) F1; 7) report a bug; 8) export and the same marks in Neo DOS.

## 4eg. The status strip and Today's rules (25 December 2026, round 59)

About 3 minutes; Neo installed on the disk; set View › Effects › Full for rows 3 and 4.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `LIGHTS` | *Status strip: off (all is quiet)* and *Nothing waits*, or the reasons listed (on a full disk *nearly full*) |
| 2 | `TODAY ADD pay rent by 20.12.`, `TODAY ADD call mum`, then `TODAY` | the rent task first with *(late)*; at the end *Changed today* lists today's files |
| 3 | `LIGHTS` with Full effects | a thin cyan line right under the menu bar (photo); `[~] Open tasks for today: 2` |
| 4 | Click the thin line | Neo DOS comes forward and runs `lights` |
| 5 | Write a file named `rent-note.txt` (`ECHO x > DH0:rent-note.txt`, then `TYPE DH0:rent-note.txt`), then `TODAY` | under the rent task: *maybe with: DH0:rent-note.txt* |
| 6 | `TODAY RULES`, then `TODAY RULES 2 OFF` and `TODAY` | three rules with ON; after OFF the *maybe with* line is gone |
| 7 | `TODAY DONE 1`, `TODAY DONE 1`, then `LIGHTS` | *All of today's tasks are done*; with Full a green line |
| 8 | Menu bar › Programs › Writing and numbers › *Today*, *Rates*, *Status strip* | Neo DOS runs `today`, `rate`, `lights` |

Same as a list: 1) LIGHTS; 2) a late task and Changed today; 3) the cyan line; 4) a click on it; 5) maybe with; 6) TODAY RULES; 7) green when all is done; 8) the three menu items.

## 4ef. Sums, units and Today (25 December 2026, round 58)

About 3 minutes in Neo DOS; Neo installed on the disk (DH0: must be writable).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `CALC 15 % of 2400`, then `CALC 10/4` and `CALC 2^10` | *360*, *2.5* (on a Serbian desk *2,5*), *1024* |
| 2 | `CONVERT 5 inches TO cm`, then `CONVERT 72 F TO C` | *5 in = 12.7 cm*, *72 °F = 22.2222 °C* |
| 3 | `CONVERT 10 EUR TO RSD` | *No rate for EUR*, and how to type one; nothing is fetched from the network |
| 4 | `RATE EUR 117,2`, then `CONVERT 10 EUR TO RSD` and `RATE` | *10 EUR = 1172 RSD*, then the list with your rate |
| 5 | Win+Space, type `2+2*3`, Enter | *= 8 (on the clipboard)*; Ctrl+V in Quill pastes 8 |
| 6 | `TODAY ADD call the bank WITH DH0:Documents/proba.md`, `TODAY ADD buy bread`, `TODAY PIN 2` | `TODAY` shows the date, *buy bread* pinned on top, the bank task with its file, and the recent work (photo) |
| 7 | `TODAY OPEN 2` | Quill opens proba.md |
| 8 | `TODAY DONE 1`, then `TODAY CLEAR`; restart and `TODAY` again | the done task goes away; the rest are still there after the restart |

Same as a list: 1) CALC with %, decimals and ^; 2) CONVERT units; 3) no rate; 4) RATE and money; 5) a sum in Win+Space; 6) TODAY with tasks; 7) TODAY OPEN; 8) DONE, CLEAR and a restart.

## 4ee. All windows at a glance (25 December 2026, round 57)

About 2 minutes on the desk; open two or three programs first (Quill, Gramophone, Neo DOS).

| # | Try | Expect |
| --- | --- | --- |
| 1 | Win+Tab | the desk darkens and every window shows small in a grid, its name under it; one is framed (photo) |
| 2 | Win+Tab again, then Win+arrows | the frame moves to the next window, then left, right, up and down |
| 3 | Win+Enter | the framed window comes to the front and the view closes |
| 4 | Win+Tab, then click a picture | that window comes forward |
| 5 | Win+Tab, then tap the Win key alone | the view closes, nothing else changes |
| 6 | Alt+Tab | the next window at once, without the view (the quick switch) |
| 7 | Menu bar › Window › *All windows (Win+Tab)* | Neo DOS shows `windows all` and the view opens |

Same as a list: 1) Win+Tab; 2) Win+Tab and Win+arrows; 3) Win+Enter; 4) a click; 5) the Win key alone; 6) Alt+Tab; 7) Window › All windows.

## 4ed. Quill with the mouse: buttons, Open and Save as (25 December 2026, round 56)

About 3 minutes; Neo installed on the disk (DH0: must be writable).

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › Programs › *Quill (write)* | the window has a strip of buttons on top: Open, Save, As…, B, Link, Symbol, Find, Export, Undo, Redo, ? (photo) |
| 2 | Type a few words | *Save* turns blue; click it and it turns back |
| 3 | Click *Open* | a box with the documents of the folder (.md, .txt, .html); arrows move, a click opens one in the same window |
| 4 | Click *As…*, type `proba`, Enter | the bottom line shows `proba.md`; in Neo DOS `DIR DH0:Documents/` shows it |
| 5 | Click *B* with a word selected, then *Undo* | `**` around the word, then gone again |

Same as a list: 1) the button strip; 2) Save lights up; 3) Open; 4) As… proba; 5) B and Undo.

## 4ec. Snap: halves, quarters and layouts (25 December 2026, round 55)

About 3 minutes on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Click the Neo DOS window, then Win+Left | it fills the left half of the desk (photo) |
| 2 | Win+Up, then Win+Right | the top left quarter, then the top right quarter |
| 3 | Win+Down, then Win+Up twice | the right half, the top right quarter, then the whole desk |
| 4 | Win+Down | back where and how large it was |
| 5 | Menu bar › Window › *Layout: four quarters* | Neo DOS shows `window layout four`; the windows in front take the quarters |
| 6 | `WINDOW SNAP RIGHT`, then `WINDOW SNAP BACK` | the right half, then back |

Same as a list: 1) Win+Left; 2) Win+Up and Win+Right; 3) Win+Down and Win+Up twice; 4) Win+Down back; 5) Window › Layout: four quarters; 6) WINDOW SNAP RIGHT and BACK.

## 4eb. Menus that learn, without hiding (25 December 2026, round 54)

About 3 minutes on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo › Computer › This computer, twice | it runs each time |
| 2 | Open the Neo menu again | on top *Favourites · sorted for you* with *This computer*, then *Usual order (menus stop learning)*, then *Everything, in the usual order*: every item still in its place (photo) |
| 3 | Click *Usual order* | Neo DOS shows `menus learn off`; the menu is as it always was |
| 4 | `MENUS LEARN ON`, then `MENUS RESET` | the learning is back, and the favourites start over |

Same as a list: 1) This computer twice; 2) the Neo menu; 3) Usual order; 4) MENUS LEARN ON and MENUS RESET.

## 4ea. Back where you were after a power cut (25 December 2026, round 53)

**Write down your BitLocker key before the test.** About 4 minutes; Neo installed on the disk (DH0: must be writable).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `QUILL OPEN DH0:proba.md`, type a few words, wait 10 seconds | nothing to see; the text is kept beside the file |
| 2 | Pull the power (or hold the power button) without saving | the PC goes off |
| 3 | Start Neo again | *Left open last time: 1 documents. SESSION BACK …* (photo) |
| 4 | `SESSION` | *DH0:proba.md (cursor at byte …)* |
| 5 | `SESSION BACK` | Quill opens with the words you typed and says *Brought back text that was not saved* (photo) |
| 6 | Esc, then `TYPE DH0:proba.md` | the words are in the file; `SESSION` says it is empty |

Same as a list: 1) QUILL OPEN and type; 2) power off; 3) the start line; 4) SESSION; 5) SESSION BACK; 6) Esc and TYPE.

## 4dz. Do… and undo instead of questions (25 December 2026, round 52)

About 3 minutes in Neo DOS.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `URADI napiši pismo` | *Opening Quill, a new letter (QUILL LETTER)*, then Quill makes `pismo.md` |
| 2 | `DO play music` | Gramophone opens |
| 3 | `URADI nađi recept` | *FIND ALL recept* runs |
| 4 | `DO` | the list of 22 things it knows |
| 5 | `PITANJA` | 6 rows: 4 kept (disks), 2 replaced by undo |
| 6 | `ECHO a > DH0:progdata/probe/x.txt`, then `PROGDATA REMOVE probe`, then `UNDO` | no question; *Moved 1 files … to the Bin*, then UNDO brings it back |

Same as a list: 1) URADI napiši pismo; 2) DO play music; 3) URADI nađi recept; 4) DO; 5) PITANJA; 6) PROGDATA REMOVE and UNDO.

## 4dy. Realtek LAN (25 December 2026, round 51)

**Write down your BitLocker key before the test.** About 3 minutes, on a PC or card with a Realtek RTL8111/8168 (1 GbE) or RTL8125 (2.5 GbE) port and a cable to the router. The WRX80 has no Realtek LAN; any other PC with one will do.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `NET` | *LAN: 10ec:8168 Realtek RTL8111/8168 1 GbE* (or *10ec:8125 … 2.5 GbE*) *, MAC …, link up, 1000 Mb/s* (or 2500) *, address …* (photo) |
| 2 | `NET PING` | *Reply from <gateway>* |
| 3 | `DRIVERS MAP` | the Realtek line says *Fortress driver* |
| 4 | If 1 says *no link* or no address | photo of `NET` and of `BOOTLOG` (look for *LAN*); the chip's model from Windows Device Manager helps |

Same as a list: 1) NET; 2) NET PING; 3) DRIVERS MAP; 4) photos if it does not work.

## 4dx. Fast USB disks over UAS (25 December 2026, round 50)

**Write down your BitLocker key before the test.** About 5 minutes, with a USB 3 disk or a fast stick (most SSDs in a USB case and newer sticks speak UAS) in a blue USB 3 port.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `USB` | your disk's line says *(mass storage, UAS)* or *(mass storage, Bulk-Only)*; a line *Disks set up over UAS since start: 1* when UAS was used (photo) |
| 2 | `BOOTLOG`, look for *stick* | *stick "…", … blocks …, over UAS (USB 3 streams)*; or *UAS did not work (…); Bulk-Only instead* with the reason (photo either way) |
| 3 | `USB SPEED` | *USB0: <name>, NNN MB/s (16 MiB in NN ms), UAS with USB 3 streams* (photo; the number tells us how fast your port and disk are) |
| 4 | `DIR USB0:` and copy a file to it, then open it on Windows | the file is whole |
| 5 | Restart with `neo.uas=off` added on the start line (GRUB: E), then `USB SPEED` | the same disk now says *Bulk-Only (the old way)*; compare the MB/s |

Same as a list: 1) USB; 2) BOOTLOG stick line; 3) USB SPEED; 4) copy and check on Windows; 5) neo.uas=off and USB SPEED again.

## 4dw. The desk at 125 and 150 % (25 December 2026, round 49)

**Write down your BitLocker key before the test.** About 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SCALE` | *Size of the desk: 100 %* and the choices 100, 125, 150, 175, 200 |
| 2 | `SCALE 125` | everything grows a quarter; the text of Neo DOS, the Bar and the menus has even strokes (no letter thicker than its neighbour); photo |
| 3 | `SCALE 150` | the desk is 1280 x 720 drawn on the whole 1920 x 1080 screen; text soft at the edges but even; photo |
| 4 | Menu bar › Settings › *Screen and power*, the drop-down list *Size*, pick 100 % | back to the full desk |
| 5 | `SCALE 150`, then restart | Neo starts again at 150 % (kept in ENVARC:access) |
| 6 | Menu bar › Settings › Screen › *Size (100, 125, 150 %)* | Neo DOS shows `SCALE` |

Same as a list: 1) SCALE; 2) SCALE 125; 3) SCALE 150; 4) Settings › Screen and power › Size; 5) kept after a restart; 6) the menu entry.

## 4dv. Your board's own LAN: the Marvell AQC113 (25 December 2026, round 48)

**Write down your BitLocker key before the test.** About 5 minutes, with the network cable in the 10 GbE port of the board. **This driver is written from the card's register facts and has never run on a real card** (QEMU has no such card): every line it prints helps, even an error.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BOOTLOG`, look for the line starting with *LAN:* | *LAN: 1d6a:… Marvell AQtion AQC113 10 GbE at …, MAC …, link up, 1000 (or 2500, 10000) Mb/s, card firmware x.y.z*; or *not set up (…)* with the reason (photo either way) |
| 2 | `NET` | the same line with *address 192.168.…/24, gateway …, DNS … (DHCP)*; or *DHCP: …* with the reason (photo) |
| 3 | `NET PING` | an answer from your router with the time in ms; or the reason (photo) |
| 4 | Take the cable out, wait 5 seconds, put it back, then `NET` | the link line again (photo) |

Same as a list: 1) BOOTLOG line *LAN:*; 2) NET; 3) NET PING; 4) cable out and in, then NET.

## 4du. The test machine, first part: the mouse, every NVMe drive, AVX (25 December 2026, round 48)

**Write down your BitLocker key before the test.** About 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Click quickly through the menus and move the mouse for a minute, then type `USB` | the mouse never stops; if a line *Events found without an interrupt: N* shows, the lost interrupts were caught (send a photo) |
| 2 | `DISKS` | every M.2 drive by name and size; the one Neo uses says *Neo uses it as DH0:*, a Windows drive says *Neo reads it* |
| 3 | `DISKS SPEED` | two numbers in MB/s, *one command after another* and *several commands at once*; the second is higher (send a photo) |
| 4 | `PROFILE` | the line *Registers kept per program: x87, SSE, AVX (XSAVE, step 502)* (the Threadripper has AVX2, no AVX-512) |
| 5 | `BENCH 25D` | *SSE registers kept over a task switch: yes* and *AVX registers kept over a task switch: yes* |

Same as a list: 1) the mouse and `USB`; 2) DISKS; 3) DISKS SPEED; 4) PROFILE; 5) BENCH 25D.

## 4dt. The right-click menu in every program (25 December 2026, round 47)

**Write down your BitLocker key before the test.** About 5 minutes, with the mouse.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Quill write `neznam predhodno`, right-click on `neznam` | a rounded menu with a shadow; *Fix this word F7* is black, *Cut* and *Copy* are grey; each entry shows its key |
| 2 | Click *Fix this word* | it becomes `ne znam`; the note *Fixed (F7)* |
| 3 | Select a word with Shift+arrows, right-click on it, then *Copy*; right-click elsewhere, *Paste* | the word is copied and put in |
| 4 | Open the menu again, use the arrows and Enter; then open it and press Esc | the arrows light the entries, Enter does one; Esc closes only the menu, Quill stays |
| 5 | In Gramophone right-click on a track, then *Play the chosen one* | the track is chosen and plays |
| 6 | In NeoFilm right-click on a clip, then on the timeline | the clip menu (To the track, Title, Guide...), then the timeline menu (Cut here, Take out the part, Play...) |
| 7 | Right-click inside Neo DOS, then *Short help* | Copy line, Paste, Last again, Short help, What now?; HELP SHORT runs |
| 8 | Right-click on the Clock tile, then *Digital clock*; on the Meter tile, then *Caretaker* | the clock changes; the Caretaker opens |
| 9 | Point inside Quill and press the Menu key (or Shift+F10) | the same Quill menu opens where the pointer is |

Same as a list: 1) Quill menu; 2) Fix this word; 3) Copy and Paste; 4) arrows, Enter, Esc; 5) Gramophone; 6) NeoFilm; 7) Neo DOS; 8) Clock and Meter tiles; 9) the Menu key.

## 4ds. Fixes from your S-178 photos, and Quill's page tools (25 December 2026, round 46 part two)

**Write down your BitLocker key before the test.** About 5 minutes. Sound through the board's USB sound chip (the ASRock 26ce:0a05) could only be checked here by reading the code: QEMU has no such chip.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUND CARDS`, then `SOUND TEST` with speakers on the back line out | the board's USB sound (26ce:0a05) is in the list as a card that plays; you hear the test tone. If not: `HW USB` and `BOOTLOG sound`, photo |
| 2 | Click X on Neo DOS | the window closes and its button leaves the Bar; Dijana says Neo menu › Neo DOS opens it again |
| 3 | Neo menu › *Neo DOS* | the window is back, with everything that was in it |
| 4 | Click quickly through all the menus at the top for half a minute | nothing freezes; if it does, say which menu was open and whether the mouse or the keyboard stopped |
| 5 | In Quill: Ctrl+P, then 1 | a small list of ten signs („ ” – — … € № ° × ©); 1 types „ |
| 6 | In Quill with `# Heading` lines: Ctrl+T | *Contents* with every heading is put at the cursor |
| 7 | In Quill: Ctrl+N | a footnote mark `[^1]` at the cursor and `[^1]: ` at the end for its text |
| 8 | In the Welcome window tick *Do not show at the start*, then Neo menu › Restart Neo | the Welcome window does not come; `TOUR WELCOME ON` brings it back at the next start (the First steps tour has its own box) |

Same as a list: 1) USB sound on the board; 2) X closes Neo DOS; 3) Neo menu brings it back; 4) menus do not freeze; 5) signs Ctrl+P; 6) contents Ctrl+T; 7) footnote Ctrl+N; 8) Welcome window only when you want it.

## 4dr. MorphOS round, part one: TAR and Amiga floppies as folders, Copy link, spelling in Quill (25 December 2026, round 46)

**Write down your BitLocker key before the test.** About 5 minutes. You need a stick with a `.tar` file and an Amiga `.adf` floppy image (Workbench or any game disk).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `DIR USB0:<file>.tar/`, then `TYPE USB0:<file>.tar/<a text file inside>` | the archive's files and folders like a drawer; the text printed |
| 2 | `DIR USB0:<disk>.adf/`, then `DIR USB0:<disk>.adf/S` and `TYPE USB0:<disk>.adf/S/Startup-Sequence` | *Floppy <name> (OFS or FFS)*, the files; the Amiga start script printed (photo) |
| 3 | `LINK COPY PREFS sound`, then Ctrl+V in a text field | `neo:prefs/sound`; the link is in the clipboard |
| 4 | In Quill write `neznam predhodno`, look at the words | red dots under both |
| 5 | Put the cursor in `neznam` and press F7 | it becomes `ne znam`; the note *Fixed (F7)* |

Same as a list: 1) tar as a folder; 2) Amiga floppy as a folder; 3) Copy link; 4) red dots; 5) F7.

## 4dq. Ideas from GEOS: scrap albums, desk accessories, mail merge, your level (25 December 2026, round 45)

For the update after S-178. **Write down your BitLocker key before the test.** About 5 minutes, in Neo DOS.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `CLIPS ALBUM ADD Recipes Sarma`, then `CLIPS ALBUM ADD Recipes Gibanica`, then `CLIPS ALBUM` | `Album Recipes now has pages: 2.`; the list shows Recipes with 2 pages |
| 2 | `CLIPS ALBUM Recipes 2`, then `CLIPS ALBUM PICK Recipes 1` and Ctrl+V in a text field | page 2/2 shows Gibanica; Ctrl+V types Sarma |
| 3 | Restart, `CLIPS ALBUM Recipes` | the album is still there (DH0:system/albums.list) |
| 4 | `ACCESSORY`, then `ACCESSORY calculator 2+3`; Neo menu › Tools › Desk accessories | the list of seven; 5; the same list from the menu |
| 5 | Make a table `DH0:a.csv` (header `name,surname,street,postcode,city`) and a letter `DH0:p.txt` with `Dear {name}`; `MERGE DH0:p.txt WITH DH0:a.csv`, `TYPE DH0:p-1.txt` | one letter per row, the name filled in |
| 6 | `MERGE LABELS DH0:a.csv TO DH0:labels.txt`, `TYPE DH0:labels.txt` | labels in the Post of Serbia's order: name, street, postcode and place |
| 7 | `LEVEL USER BEGINNER`, then `PREFS`, then `LEVEL USER INTERMEDIATE` | Beginner shows the twelve commands to start with; PREFS without the expert rows; back to usual |

Same as a list: 1) albums; 2) leaf and pick; 3) kept after a restart; 4) accessories; 5) mail merge; 6) labels; 7) user level.

## 4dp. Eye candy without the 3D driver, and Gramophone's VU meter (25 December 2026, round 44)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `EFFECTS CALM`, look at a window's lower right edge | a soft shadow that darkens what is under it, not a flat grey band (photo) |
| 2 | `EFFECTS FULL`, open two windows | a deeper shadow; the window behind is a little darker |
| 3 | `NIGHT 2`, then `NIGHT OFF` | the whole screen warmer (less blue), then normal; the Bar too |
| 4 | `ZOOM 2`, move the mouse over small text, then `ZOOM OFF` | a framed lens beside the pointer shows the place twice as large and follows it |
| 5 | `CRT ON`, then `CRT OFF` | the Neo DOS window gets scan lines and a green glow, the other windows do not |
| 6 | Open Gramophone, play a track | the time on flip cards right of the bar; the VU needle moves with the music |
| 7 | Restart (warm) | the night light, zoom and CRT come back as you left them |

Same as a list: 1) shadows with alpha; 2) Full dims the windows behind; 3) night light; 4) zoom lens; 5) CRT on Neo DOS; 6) Gramophone flip cards and VU; 7) kept after a restart.

## 4do. Gramophone in its own window, Disc mode (25 December 2026, round 43)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes, on the desk, with sound over HDMI or the speakers.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Copy two or three WAV files (music, any rate) to `DH0:Music/` (from a stick: `COPY USB0:<file>.wav DH0:Music/`) | the files are there (`DIR DH0:Music/`) |
| 2 | Menu bar › Programs › Gramophone › *Gramophone · Disc (window)* | a window with a disc on the left and the tracks with their lengths on the right (photo) |
| 3 | Down arrow, Enter | the music plays; the disc's mark turns, the bar and the time move |
| 4 | Space, wait, Space | the music stops at once, then goes on from the same place |
| 5 | N, then the right arrow twice | the next track; then 10 seconds forward |
| 6 | Click *N next >\|* and *[] S stop* | the next track; then it stops |
| 7 | F1, Esc, then F2, Esc | the short help, then the manual over the window; Esc closes only them |
| 8 | Play a track, wait 20 s, Esc; open Gramophone again, Enter | it goes on from about the same second |
| 9 | `GRAMOPHONE SKIN CD32`, open it again | blue and gold colours |

Same as a list: 1) WAV files in DH0:Music/; 2) the window from the menu; 3) Enter plays; 4) Space pauses at once; 5) N and the arrows; 6) the buttons; 7) F1 and F2; 8) the place is kept; 9) a skin.

## 4dn. The manual inside Quill and NeoFilm (25 December 2026, round 42)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 3 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open NeoFilm, press F2 | the chapter over the window: *User guide*, then the lesson; a line *1-19 / 50* at the bottom (photo) |
| 2 | Down arrow a few times, then Space | the text moves a line, then a page |
| 3 | Esc | only the manual closes; NeoFilm stays open |
| 4 | Open Quill (Programs › Quill), then menu bar › Help › *Manual for this program (F2)* | Quill's chapter: user guide, reference, lesson |
| 5 | F2 again | the manual closes |

Same as a list: 1) F2 in NeoFilm; 2) scrolling; 3) Esc closes only the manual; 4) the Help menu item in Quill; 5) F2 closes.

## 4dm. NeoFilm's buttons and the processor (25 December 2026, round 41)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 3 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `FILM ENGINE` | a line *Processor: 24 cores, the export gets 23 (one stays for the desk); AVX2 yes, AVX-512 no* (the Threadripper 3945WX has 12 cores and 24 threads; write down what it says) |
| 2 | Open NeoFilm, Tab | buttons under the viewer: S cut, Del take out, Space play, T title, G guide, Ctrl+E export (photo) |
| 3 | Click *Space play*, then *S cut* on a video | the playhead runs; the video is cut where it stopped |
| 4 | Click *Ctrl+E export*, Esc, `TYPE DH0:Videos/film.render.sh` | `real_time=-` with the number from row 1 |

Same as a list: 1) cores and vectors; 2) buttons; 3) buttons play and cut; 4) all cores but one in the render line.

## 4dl. NeoFilm titles and the mouse (25 December 2026, round 40)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `VIDEO TITLE` | six kinds, the last *vhs Yugo VHS* |
| 2 | `VIDEO TITLE VHS CIR Leto u Beogradu`, then `TYPE DH0:Videos/titles/vhs-cir-leto-u-beogradu.ass` | *Лето у Београду* in Cyrillic and a *PLAY ▶* line (photo) |
| 3 | `FILM LEVEL FULL`, open NeoFilm, press T | the title maker with 1 to 6 (photo) |
| 4 | 1, type *Srećna slava*, Enter | the title goes into the clips and onto T at the playhead; the viewer shows it |
| 5 | T, 6, Tab, type *Ljubav*, Enter | a second title, written in Cyrillic (`vhs-cir-ljubav.ass`) |
| 6 | Click a clip on the left, then click the V track at about 10 s | the clip is chosen; the playhead jumps to the click and V is chosen |
| 7 | Optional: on Windows play a video with the .ass in mpv (`mpv video.mp4 --sub-file=…`) | yellow VHS letters bottom left and PLAY top left |

Same as a list: 1) six kinds; 2) VHS in Cyrillic; 3) T opens the maker; 4) a title on T; 5) Cyrillic in the window; 6) the mouse; 7) mpv.

## 4dk. NeoFilm guides you and knows the engine (25 December 2026, round 39)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 6 minutes, on the desk. Keep the videos and the WAV from 4dj in `DH0:Videos/` and `DH0:Music/`.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `FILM ENGINE` | *NeoFilm video engine: Intel Arc B580*; decoding oneVPL / VA-API, encoding oneVPL (QSV); *Export: on Intel Arc B580, AV1* (photo) |
| 2 | `FILM ENGINE CPU`, then `FILM ENGINE AUTO` | first FFmpeg and SVT-AV1 on the CPU, then the card again |
| 3 | `FILM LEVEL GUIDED`, open NeoFilm | the title strip says *Guided* and *engine: Intel Arc B580, AV1*; the guide picker 1, 2, 3 opens by itself (photo) |
| 4 | 1 *Cut the boring part*: follow the orange strip (Enter on a video, Tab, arrows, S, arrows, S, Left, Del) | the strip moves on at each step by itself; at the end *The guide is done. Well done!* |
| 5 | G, 3 *Music under speech*: Enter on a video, Enter on the music, M | the strip ends; track A reads *A-*; M again brings back *A* |
| 6 | G, 2 *Add a title*: Tab, right arrow twice, Tab, Enter on the title, Tab, Space | the title on T at 2 s, on the viewer while the playhead passes it; the guide ends |
| 7 | Ctrl+E, Esc, then `TYPE DH0:Videos/film.render.sh` and `TYPE DH0:Videos/film.mlt` | a `melt` line with `vcodec=av1_qsv`; in the .mlt a `volume` filter with gain 0.25 on *music* (when M was on). Optional: on Windows run the .mlt in Shotcut and check that the music is quieter |
| 8 | F1 | the new line *G a guide step by step; M lowers the music under speech* |

Same as a list: 1) FILM ENGINE on the Arc; 2) CPU and back; 3) guided level opens the picker; 4) guide 1; 5) guide 3 and M; 6) guide 2; 7) render line and volume filter; 8) help.

## 4dj. NeoFilm's own window (25 December 2026, round 38)

For the update S-177. **Write down your BitLocker key before the test.** About 8 minutes, on the desk. Put one or two short videos in `DH0:Videos/` and a WAV in `DH0:Music/` first (COMEOVER WINDOWS or a USB stick).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `VIDEO TITLE SLAVA Srećna slava`, then Neo menu › Programs › Pictures and knowledge › NeoFilm | a dark window: clips on the left with their lengths, the viewer, the V and A tracks (photo) |
| 2 | Enter on a video, Down, Enter on the music | pieces on V and A, as long as the clips |
| 3 | `FILM LEVEL FULL`, open NeoFilm again, Enter on the title | the T track with the title; with the playhead on it the viewer shows *Srećna slava* |
| 4 | Tab, the right arrow five times, S; then Del | the video cut at 5 s; Del takes out the piece and the gap closes; Ctrl+U brings it back |
| 5 | F1, then Esc | the keys; Esc closes only the help |
| 6 | Ctrl+E, close with Esc, then `TYPE DH0:Videos/film.mlt` | the note *Exported*; the file is MLT XML; open it in Shotcut on Windows (copy `DH0:Videos/` with the clips) |
| 7 | `FILM LOOK SIMPLE OFF`, open NeoFilm | the desk's light colours |

Same as a list: 1) window; 2) clips on tracks; 3) title track; 4) cut, take out, undo; 5) help; 6) export for Shotcut; 7) plain look.

## 4di. Arena 22's sound comes first (25 December 2026, round 37)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 4 minutes, with the USB sound of the WRX80 (speakers or headphones).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `GAMESOUND` | the setting and the line *The game comes first: …* |
| 2 | `GAMESOUND TEST` | three zaps: left, in front, right, from the USB sound |
| 3 | Play Arena 22 for a minute; meanwhile click menus and windows that make desk sounds | the game's sound never drops out or stutters because of a desk sound; desk sounds stay quiet while the game plays |
| 4 | Close the game, wait 2 s, `SOUND CHIME` | the chime plays again |

Same as a list: 1) GAMESOUND line; 2) test on USB; 3) game sound first; 4) desk sounds come back.

## 4dh. The Room draws the fast way, ROOM DRAW (25 December 2026, round 36)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 4 minutes, on the desk and in Neo DOS.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ROOM DRAW` | *The Room draws: SIMD (AUTO)*, five ways (SOFT, FAST, SIMD, GLES, VULKAN; the last two *not yet*) and *SIMD on this processor* |
| 2 | `ROOM`, then arrows quickly left and right | the blue tile follows at once, no leftover blue tiles or torn objects (photo) |
| 3 | `ROOM DRAW SOFT`, `ROOM`, the same arrows | the same room; on the Threadripper you may not see a difference in speed |
| 4 | `ROOM DRAW AUTO`, then `BENCH ROOM` | the BENCH 25D lines and *Fast picture same as the full one: yes* |

Same as a list: 1) ROOM DRAW; 2) the Room's choice moves cleanly; 3) SOFT draws the same; 4) BENCH ROOM and the check.

## 4dg. The Room's SIMD path and SSE in programs (25 December 2026, round 35)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 3 minutes, in Neo DOS.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BENCH 25D` | three lines: plain, *fast, sprites and a pixel-at-a-time copy*, *fast, sprites and the SIMD copy*, each with frames a second and how many times faster than plain (photo: the Threadripper's numbers) |
| 2 | Look at the line *SIMD on this processor* | *SSE2 (AVX2 off)* on the Threadripper (AVX2 turns on with XSAVE, step 502) |
| 3 | Look at *SSE registers kept over a task switch* | *yes* |
| 4 | Use the desk for a few minutes (windows, Neo DOS, the Room) | nothing freezes or crashes (programs may now use SSE2; the system keeps each one's registers) |

Same as a list: 1) BENCH 25D three speeds; 2) SIMD level; 3) SSE kept; 4) the desk stays steady.

## 4df. Quill: export, headings, bold and link from the window (25 December 2026, round 34)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Quill write `# Uvod`, a line, `## Drugi deo`, a line; then Ctrl+O | a box with *Uvod* and, indented, *Drugi deo*; Down and Enter take the cursor there (photo) |
| 2 | Mark a word (Shift+arrows), Ctrl+B | `**` on both sides; when the cursor leaves the line the word is blue |
| 3 | Mark a word, Ctrl+K, type an address | `[word](address)` with the cursor in the brackets |
| 4 | Ctrl+E, then P | a box with P, E, H; then a note *Exported: PDF*; the PDF is beside the file (open it on Windows) |
| 5 | Ctrl+E, then E | an .epub beside the file |

Same as a list: 1) headings; 2) bold; 3) link; 4) PDF; 5) EPUB.

## 4de. Quill: replace, words, the mouse, the menu (25 December 2026, round 33)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › Programs › *Quill (write)* | Quill's window with `Beleska.md` (empty the first time) |
| 2 | Type `mama i tata i baba`, then Ctrl+F, type ` i `, Tab, type ` & `, Ctrl+A | the text becomes *mama & tata & baba*; a note *Replaced: 2* (photo) |
| 3 | Ctrl+U | the replacing goes back in one step |
| 4 | Ctrl+Left and Ctrl+Right | the cursor jumps word by word |
| 5 | Click in the middle of a word; Shift+click further on | the cursor goes where you clicked; Shift+click marks up to there |

Same as a list: 1) Quill from the menu; 2) replace all; 3) undo it; 4) word jumps; 5) the mouse.

## 4dd. Quill: select, copy, undo, find (25 December 2026, round 32)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `QUILL OPEN DH0:Documents/proba.md`, type `jedan dva tri`, then Shift+Left three times | *tri* is marked in light blue (photo) |
| 2 | Ctrl+C, Home, Ctrl+V | *tri* is pasted at the start; a small note says *Copied.* |
| 3 | Ctrl+U, then Ctrl+R | the paste goes away (*Undone.*), then comes back (*Redone.*) |
| 4 | Ctrl+F, type `dv`, Enter | a yellow find line; *dv* in *dva* is marked; Esc ends the find line and the window stays |
| 5 | Ctrl+A, then type `x` | the whole text becomes *x*; Ctrl+U brings it back |
| 6 | Ctrl+C on a line in Quill, then Ctrl+V in Neo DOS | the same text in Neo DOS (one clipboard) |

Same as a list: 1) select; 2) copy and paste; 3) undo and redo; 4) find; 5) select all and type; 6) one clipboard with Neo DOS.

## 4dc. The Room (2.5D) and BENCH 25D (25 December 2026, round 31)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes, on the desk; put a few files in DH0:Documents/ first (a .md, a .jpg, a .wav, a video, a folder).

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › View › Desk › *Room 2.5D* (or `ROOM` in Neo DOS) | a window *Room*: two walls, a wooden floor, a Pirot rug, a desk with the Galaksija; your files as objects (notebook, frame, record, film reel, box) (photo) |
| 2 | The arrows, then a click on another object | a blue tile under the chosen one; the bottom line says its name and kind |
| 3 | Choose a notebook (.md or .txt), Enter | Quill's flat window with the text; Esc closes it and the Room comes back |
| 4 | Choose a box (folder), Enter; then Backspace | the folder as a room; Backspace goes back up |
| 5 | F (or Esc) | the window closes; Neo DOS says *Back to the flat desk* |
| 6 | `BENCH 25D SAVE`, then `BENCH 25D` | *stage 1 (software) … frames a second (… ms a frame)*; the second run shows *Before:* with the first result (photo: the Threadripper's number) |
| 7 | `HELP ROOM`, `MANUAL ROOM`, `LEARN ROOM` | the short help, the chapter, three lesson steps |

While the Room is open Neo DOS waits for it. Same as a list: 1) open the Room; 2) choose; 3) a text in Quill and back; 4) a folder and back up; 5) F; 6) BENCH 25D; 7) help, manual, lesson.

## 4db. Quill's window, help, manual and lesson (25 December 2026, round 30)

For the next update. **Write down your BitLocker key before the test.** About 10 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Neo DOS: `QUILL OPEN DH0:Documents/proba.md` (SR `PERO OTVORI`) | a window *Quill*, empty, with *proba.md  Markdown  line 1  words 0* at the bottom |
| 2 | Type `# Moj dan`, Enter, `- **jutro** kafa`, Enter, `- veče`, then a few Serbian letters (č ć š ž đ) | the text appears; when the cursor leaves a line its marks go: the heading blue and underlined, the items with a bullet, *jutro* in blue (photo) |
| 3 | Arrows, Home, End, Backspace | the cursor moves; Backspace takes one letter, also a Serbian one |
| 4 | F1 | a box with the keys in the window; any key closes it |
| 5 | Esc | the window closes; Neo DOS says *Saved* and the words; `TYPE DH0:Documents/proba.md` shows the text with its marks |
| 6 | `QUILL EXPORT DH0:Documents/proba.md PDF` | a PDF beside it (open it on Windows) |
| 7 | `HELP QUILL`, `MANUAL QUILL` | the short help; the chapter with the user guide and the reference |
| 8 | `LEARN QUILL`, then do each step and type `LEARN QUILL CHECK` | four steps, *Well done* after each, *Under the hood* at the end |

While the window is open Neo DOS waits for it. Same as a list: 1) open; 2) write, marks hidden; 3) cursor keys; 4) F1; 5) Esc saves; 6) PDF; 7) help and manual; 8) the lesson.

## 4cz. Neo Kit objects in a real window (25 December 2026, round 29)

For the next update. **Write down your BitLocker key before the test.** About 5 minutes, on the desk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Neo DOS: `UI CLEAR`, `UI NEW check Zvuk`, `UI NEW slider`, `UI SET 1 value 40`, `UI NEW button U redu`, `UI WINDOW Probni` | a window *Probni* with *[ ] Zvuk*, a blue bar at 40 % and a button *U redu* (photo) |
| 2 | Click *Zvuk*, then press Tab twice and the right arrow | *[x] Zvuk*; the slider's frame turns blue and the bar grows |
| 3 | Click *U redu* (or press Esc) | the window closes; Neo DOS says *The window is closed*; `UI LIST` shows the new values |
| 4 | `ABOUT neodos WINDOW` (SR `OPROGRAMU neodos PROZOR`) | the About window of Neo DOS on the desk: name, version, based on, licence, authors, *Manual*, *OK* (photo) |

While the window is open Neo DOS waits for it (like a dialog). Same as a list: 1) a window from objects; 2) click, Tab, arrows; 3) OK or Esc closes it; 4) About as a window.

## 4cy. HDMI sound and the sound output switch (25 December 2026, round 28)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes, with the monitor on the Arc card's HDMI (its speakers on), the speakers on the back's green jack and headphones in the front.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUND OUT` (SR `ZVUK IZLAZ`) | *Sound output: ...* and every USB setting of the board's sound with where it goes (speakers, headphones); photo please, it tells which jacks the Realtek bridge has |
| 2 | `SOUND OUT FRONT`, then `SOUND TEST` | *The sound moves to the chosen output.*, then the chime in the headphones |
| 3 | `SOUND OUT LINE`, then `SOUND TEST` | the chime from the speakers |
| 4 | Win+A, click *Sound: headphones*, then *Sound: speakers* | the same as 2 and 3, from the Quick panel |
| 5 | `SOUND OUT HDMI`, then `SOUND TEST` | *The sound goes to the monitor over HDMI*, then the chime from the monitor's speakers; or *No HDMI sound found*, and the sound stays on the speakers |
| 6 | Restart Neo, then `SOUND OUT` | the choice is still there (ENVARC:soundout) |
| 7 | `BOOTLOG sound` (or `SOUND`) | lines *HDMI sound: output A is HDMI ...*, *card 8086:e20b audio part on*, and *codec 8086:281e (Intel HDMI)* on controller 8086:e2f7, *Sound out: HDMI or DisplayPort (the monitor)*; photo please, whatever it says |
| 8 | Only if the picture went wrong at start (black, flicker): restart, in the loader press E and add `neo.hdmi=off` | Neo starts without touching the card; tell me, with a photo of BOOTLOG sound |

If 2 or 3 gives no sound or SOUND says *output not moved*, please send BOOTLOG usb and the photo of row 1. If HDMI fails, the speakers and the front jack still work: `SOUND OUT LINE` or `FRONT`, and a failed HDMI sound plays on the USB card by itself.

Same as a list: 1) SOUND OUT; 2) headphones; 3) speakers; 4) the Quick panel; 5) HDMI sound; 6) kept after a restart; 7) BOOTLOG sound photo; 8) neo.hdmi=off only if the picture broke.

## 4cw. Lists, lamps, colours, VERSION of a library (24 December 2026, round 26)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `UI CLEAR`, `UI NEW list`, `UI TEXT 0 Zemun|Čukarica|Banovo brdo|Ćirilica`, `UI SORT 0`, `UI SHOW 20` | rows *Banovo brdo, Čukarica, Ćirilica, Zemun*, a `>` before the first, a `^` in the corner (photo) |
| 2 | `UI ADD 0 Dorćol`, `UI MOVE 0 5 1`, `UI SORT 0 DOWN` | *Dorćol* first after the move; after SORT DOWN *Zemun* is first |
| 3 | `UI NEW colorpicker`, `UI COLOUR 1 KILIM 1`, `UI KILIM` | *#A3201C*; eight kilim colours with Serbian names |
| 4 | `UI NEW lamp`, `UI TEXT 2 Mreža`, `UI SET 2 state 3`, `UI SHOW 20` | `(!) Mreža`, the shape and not only a colour |
| 5 | `VERSION intuition.library`, then `VER DOS` | *neo-ui.library 0.1.0 (also as: intuition.library)*; VER DOS still shows Neo DOS 0.7 |

Same as a list: 1) sort a list; 2) add, move, sort down; 3) kilim colours; 4) a lamp with a shape; 5) VERSION of a library.

## 4cv. One About window (24 December 2026, round 27)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 2 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ABOUT neodos` (SR `OPROGRAMU neodos`) | a frame: *Neo DOS · About*, the version line, what it is based on, the licence, authors and translators, *Manual*, an OK button (photo) |
| 2 | `LANG SR`, then `OPROGRAMU talas` | the same window in Serbian for Talas |
| 3 | `ABOUT nothing` | *ABOUT <program>; HELP PROGRAMS lists them.* |

Same as a list: 1) ABOUT neodos; 2) the same in Serbian; 3) an unknown name.
## 4da. Arena 22 with sound and the 2.5D library (25 December 2026, steps 796 and 797)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes. On the WRX80 with the Arc B580; sound through the board's USB card (ALC1220) and, if you have them, headphones.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Neo DOS `GAMESOUND` | *Game sound: speakers, volume 70 %.* |
| 2 | `GAMESOUND TEST` with speakers | three short zaps: on the left, in front, then on the right; the line ends with *Playing a stereo mix …* |
| 3 | `GAMESOUND HEADPHONES`, put the headphones on, `GAMESOUND TEST` again | the left zap is clearly in the left ear, the right one in the right ear, the middle one inside your head; write down whether it feels wider than with speakers |
| 4 | Prefs › **User and profiles**: *Game sound* buttons and the *Game volume* slider | the buttons show *Headphones*; move the slider to 40 and back; `GAMESOUND` in Neo DOS shows the same |
| 5 | Menu bar › Programs › **Games and awards** › *Arena 22: Day One*, Enter | the title, then round 1; behind the old town across the river soft blue hills (Voxel Space); photo |
| 6 | Fire with **Space**, then **click** on the floor somewhere | each shot zaps; a click turns the robot towards the point under the mouse and fires |
| 7 | Shoot a container on your left, then one on your right | the knocks and the crash come from that side; a drone going down is a soft boom where it was |
| 8 | Let a drone touch you | a buzz; the robot blinks |
| 9 | Press **M** three times | Dijana's line at the bottom: *Sound: headphones (M)*, *Sound: off (M)*, *Sound: speakers (M)*; off really is silent |
| 10 | Finish round 1 | four notes up when the round is won; an award adds two bright notes |
| 11 | Leave the game, then `ARENA22 BENCH` | the frames line, then *Sound: 10 mixes of all 8 sounds in N ms*; write both numbers here |
| 12 | `GAMESOUND OFF`, start the game again, fire | silence; then `GAMESOUND SPEAKERS` |

Same as a list: 1) GAMESOUND; 2) TEST on speakers; 3) TEST on headphones; 4) Prefs buttons and slider; 5) the hills; 6) Space and the click that aims; 7) sounds from the left and the right; 8) the hurt buzz; 9) M three times; 10) the round's notes; 11) BENCH with the mixer; 12) OFF is silent.

## 4cz. Arena 22: Day One and Neo awards (24 December 2026, steps 1378 and 1379)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 20 minutes (one whole day of the game). On the WRX80 with the Arc B580 at 1920 x 1080.

| # | Try | Expect |
| --- | --- | --- |
| 1 | In Neo DOS `TROPHY` | the ten awards of Day One, all with a dot and their hint, one as a question mark (the secret); the counts 0 bronze, 0 silver, 0 gold, 0 platinum; the switch Quiet |
| 2 | Menu bar › **Programs** › **Games and awards** › *Arena 22: Day One* | a window *Arena 22*: the title, Belgrade Waterfront 2126, three robots (Sparrow, Lala, Snail); photo |
| 3 | Wait 6 seconds without a key | the demo plays itself (*DEMO* at the top); any key brings the title back |
| 4 | Pick **3** (Snail), Enter | round 1: the promenade by the Sava, boats, glass, lamps, kiosks, containers; the robot and four drones; photo |
| 5 | Arrows (or W A S D) and **Space**; shoot a container several times | the robot moves and fires; the container gets cracks, then falls into rubble with debris; the glass breaks with one hit |
| 6 | Press **H** once | Dijana's hint at the bottom (this day will not give *Dijana Is Proud*) |
| 7 | Press **Esc**, then **Enter** | Paused, then the game goes on |
| 8 | Finish round 1, pick **2**, then in round 2 try **Ctrl+Space** (or X) | the upgrades: Armour, Second weapon, Speed; Dijana's tip changes with the arrows; the second weapon is a wave that knocks down all around |
| 9 | Finish the day (round 3) | the story card, then *Awards of Day One* with each award's icon, name and line; Esc closes the window |
| 10 | Back in Neo DOS, then click the **card** at the top right | *Award: …* lines for what you earned; one card with the icon (Quiet: only one this hour); a click and Dijana says the award's line; photo |
| 11 | `ARENA22 BENCH` | about 300 frames, frames a second and the first frame's time; write the numbers here |
| 12 | `TROPHY EXPORT TO USB0:odlicja.txt` (a stick in), then Prefs › **User and profiles** › Awards **Off** and back to **Quiet** | the file on the stick (open it on Windows: plain text); the switch changes; `TROPHY` after a Neo restart still lists the awards |

Same as a list: 1) TROPHY before; 2) the game from the Programs menu; 3) the demo; 4) round 1 with the Snail; 5) moving, firing, a container falls; 6) a hint; 7) pause; 8) an upgrade and the second weapon; 9) the end of the day and its awards; 10) the card and Dijana; 11) BENCH numbers; 12) export, the switch in Prefs, after a restart.

## 4cu. Menus in groups, More options and Prefs with icons (24 December 2026, steps 1375 to 1377)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › **Neo** | on top About, Neo DOS, Prefs…; then seven groups with "›" (Computer to Tools); at the bottom Restart Neo, Log off…, Shut down, More options…; photo |
| 2 | Neo › click **Disks** | a submenu opens to the side (Disks and sticks, Partitions, …); a click on *Partitions* runs `PART` in Neo DOS |
| 3 | Menu bar › **View**, then **Programs**, then **Help** | View: Look, Choose a look…, Language and six groups; Programs: Gramophone, Writing and numbers, Pictures and knowledge, Devices; Help: four headings with their items, no submenus |
| 4 | Hold the **right button** on the Neo title, move over *Network*, let go on *Wi-Fi* | the Amiga way: the submenu opens while you hold, Wi-Fi runs |
| 5 | Neo › **Prefs…** (or the Neo start menu › Prefs) | a window with nine icons: Look, Sound, Network, Language and keyboard, Screen and power, Devices, User and profiles, Privacy, Menus; photo |
| 6 | Click **Look**, then *Effects › Full*, then *Clock › Flip* | the button turns green, the effects and the clock change at once; the window stays in front |
| 7 | **< All**, then **Language and keyboard**, then *Keyboard* (drop-down list) › Serbian Cyrillic | the list opens below, the choice takes effect; `GETENV kbd` in Neo DOS says srcyr |
| 8 | Any menu › **More options…** | Prefs › Menus: Layout, Expert items, Command names, Shortcuts, A submenu opens, Favourites on top (slider), Groups of the menu; ticks for the groups on the right |
| 9 | Switch on **Expert items**, then open Neo › Disks | *Partition table rescue* at the bottom of the submenu |
| 10 | Click **Flat list**, then open Neo | every group with its heading, in columns, no submenus; set *Groups* again |
| 11 | Untick **Tools**, open Neo | the Tools group is gone; tick it again |
| 12 | Three times Neo › Disks › Disk speed, then open Neo | the heading *Favourites* and *Disk speed* on top |
| 13 | In Neo DOS `MENU`, then `MENU SET NAMES ON`, then open Neo › Disks | the settings and the 21 groups; after that *Partitions (PART)* with the command name |
| 14 | Restart Neo (Neo › Restart Neo) | the menu settings stay (ENVARC: keeps them); the favourites count starts from zero |

Same as a list: 1) the Neo menu in groups; 2) the Disks submenu; 3) View, Programs, Help; 4) the right button the Amiga way; 5) Prefs with icons; 6) Effects and Clock from the window; 7) the Keyboard drop-down list; 8) More options…; 9) expert items; 10) a flat list; 11) a hidden group; 12) Favourites on top; 13) MENU and command names; 14) after a restart.

## 4ct. Neo BASIC objects, Tab, Alt+Tab (24 December 2026, round 25)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | On the desk open two windows (Neo DOS and Prefs), then **Alt+Tab** a few times | each press brings the next window to the front, as Win+Tab |
| 2 | Hold Alt and press Shift, let go | the keyboard layout still switches (Alt+Shift), Alt+Tab did not break it |
| 3 | `UI CLEAR`, `UI NEW group`, `UI NEW slider IN 0`, `UI NEW button IN 0 Sada`, then `UI KEY TAB`, `UI KEY RIGHT`, `UI SHOW 12` | *Focus: #1 slider value=1*; the slider is drawn `<=--->` style (angle brackets) |
| 4 | `BASIC g=NEWOBJECT("group"):s=NEWOBJECT("slider",g):SETATTR s,"value",40:DOS "UI SHOW 10"` | a frame with a slider filled to about 40 % |

Same as a list: 1) Alt+Tab; 2) Alt+Shift still switches the layout; 3) Tab and arrows in UI; 4) objects from Neo BASIC.

## 4cs. Neo BOOPSI and OPENLIBRARY (24 December 2026, round 24)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes. This is a tool for people who write programs; the window on the desk comes later.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `CLASSES` (SR `KLASE`), then `CLASSES slider` | 12 classes with their Amiga names; the slider's attributes with their kinds |
| 2 | The bus timetable from docs/NEO-BOOPSI.md section 6, line by line | after `UI SHOW` a frame with *Sat*, a bar and *14* under it; `UI SET 3 value 99` keeps 23 (photo) |
| 3 | `UI TEXT 2 Час поласка`, then `UI SHOW` | the window is wider by itself, the Cyrillic label fits |
| 4 | `OPENLIBRARY intuition.library 0.1`, then `LIBSTAT` | *neo-ui.library 0.1.0 opened (also as: intuition.library)*; LIBSTAT shows *Opened: neo-ui.library 0.1.0* |
| 5 | `OPENLIBRARY neo-zip 2.0` | *is older than the asked 2.0* |

Same as a list: 1) CLASSES; 2) the bus timetable; 3) the Cyrillic label; 4) OPENLIBRARY and LIBSTAT; 5) a version too new.

## 4cr. Program tips from Windows, a bilingual first page, Bright Pane dark (24 December 2026, round 23)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `COMEOVER WINDOWS PRETEND` | after the plan: *Programs on this Windows and the Neo program for each*, one row for each program Neo knows in Program Files (Office, Firefox, VLC, 7-Zip, GIMP...) with the command to try (photo) |
| 2 | `STARTER` (SR `POCETAK`) | the first lines are in Serbian Latin, Serbian Cyrillic and English at once; question 1 offers sr, cyr, en or both |
| 3 | `SETENV SAVE look bright`, then `BRIGHT DARK ON` (SR `SVETLO TAMNO UKLJ`) | the same look with dark panels and a light blue accent (photo); `BRIGHT DARK OFF` brings the light panels back |

Same as a list: 1) program tips in COMEOVER; 2) STARTER in three scripts; 3) BRIGHT DARK ON and OFF.

## 4cq. The keyboards from Windows, a smaller boot image (24 December 2026, round 22)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `KEYMAP FROM WINDOWS PRETEND` (SR `TASTATURA SA WINDOWSA PROBA`) | the keyboards your Windows had (for example *Serbian Latin*, *Serbian Cyrillic*, *English (US)*) and the Neo layout for each; nothing changes (photo) |
| 2 | `KEYMAP FROM WINDOWS` | the same list, then *Keyboard: SR* (or the first one found); with two or more: *Alt+Shift switches the layout as in Windows* |
| 3 | Press Alt+Shift and type a few letters | the layout on the Bar changes and the letters follow it |
| 4 | Start Neo from the stick and note how long it takes to the desk | about as fast as before (the two large programs are now packed on the stick and unpacked at start); `SYSCHECK` says the system is whole |

Same as a list: 1) KEYMAP FROM WINDOWS PRETEND; 2) KEYMAP FROM WINDOWS; 3) Alt+Shift; 4) start time and SYSCHECK.

## 4cp. Coming over from Windows, two new guides, the Bright Pane look (24 December 2026, round 21)

For the ISO at 5 %. **Write down your BitLocker key before the test.** A Windows partition locked by BitLocker cannot be read by Neo; then use a USB stick with a copy of your `Users\<name>` folder. About 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `COMEOVER WINDOWS PRETEND` (SR `PRELAZAK WINDOWS PROBA`) | the Windows disk (DH1: or USB0:) and your folder under `Users/`; how many files in Documents, Pictures, Music, Videos and Desktop; *Bookmarks from Chrome* or *Edge* if you have them; nothing is copied (photo) |
| 2 | If it lists more than one person: `COMEOVER WINDOWS PRETEND USER <name>` | the plan for that folder |
| 3 | `COMEOVER WINDOWS` (add `USER <name>` if needed) | the counts per folder, *Bookmarks imported*, *Done: ... Report: DH0:work/windows/comeover.txt*; with many files it takes a while (photo) |
| 4 | `DIR DH0:work/windows/Documents/` and `TYPE` an old .txt in Serbian | the files are there; old texts with č, ć, š, ž show right (they were turned into UTF-8) |
| 5 | Start Windows afterwards | everything is still there: Neo only copied |
| 6 | `COMEOVER WINDOWS` once more | *0 copied, N already there*: a second run brings only what is new |
| 7 | `WIZARD` (SR `VODIC`), then `WIZARD WINDOWS` and `WIZARD TITLE` | the list has *Coming over from Windows* and *A title for a film*; each guide asks, shows the plan, then does it |
| 8 | Neo menu › Look › *Bright Pane*, or `SETENV SAVE look bright` | a light, calm desk with a blue accent and rounded corners; Win+L goes on to Neo Silver (photo) |

Same as a list: 1) COMEOVER WINDOWS PRETEND; 2) USER <name>; 3) COMEOVER WINDOWS; 4) DIR and TYPE in DH0:work/windows/; 5) Windows untouched; 6) a second run; 7) the guides windows and title; 8) the Bright Pane look.

## 4co. A small month from the clock, a timer and a stopwatch, the Windows layout and Alt+F4 (24 December 2026, round 20)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Click the time on the Bar | Dijana says the date and Neo DOS shows this month with week numbers, today marked `<` |
| 2 | `CAL SLAVA 19.12 Sveti Nikola`, then `CAL 2026-12` and `CAL 2027` | `19S` in December; the whole of 2027 three months to a row, holidays marked `*` (photo) |
| 3 | `TIMER 1`, then close or minimise Neo DOS and wait a minute | a notification *TIMER 1 min* and Dijana says *Time is up!* |
| 4 | `STOPWATCH`, wait, `STOPWATCH LAP`, `STOPWATCH STOP` | the lap and the total in minutes, seconds and tenths |
| 5 | `LAYOUT WINDOWS` | the menu bar on top goes away at once; the Neo button on the Bar opens the Neo menu |
| 6 | Open the Calculator or the welcome window and press Alt+F4 | the window closes; on Neo DOS it goes to the Bar and Dijana says why |
| 7 | `LAYOUT CLASSIC` | the menu bar is back |

Same as a list: 1) a click on the clock; 2) CAL with the slava and a year; 3) TIMER; 4) STOPWATCH; 5) LAYOUT WINDOWS; 6) Alt+F4; 7) LAYOUT CLASSIC.

## 4cn. One switch for a simple Neo, Serbian video titles, trying a driver, SATA again (24 December 2026, round 19)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SIMPLE ON`, then `HELP` | *Simple: on*; HELP shows the twelve commands to start with; `SIMPLE OFF` puts Expert and the effects back |
| 2 | `SIMPLE QUILL ON`, then `SIMPLE QUILL` | *Simple for quill: on* |
| 3 | `VIDEO TITLES`, then `VIDEO TITLE slava Srećna slava!` | five kinds of title; *Title: DH0:Videos/titles/slava-srecna-slava.ass*; `TYPE` it |
| 4 | Copy that `.ass` file to a stick and open a video with it in VLC or mpv on Windows | the title in the middle for five seconds, fading in and out (photo) |
| 5 | `DRIVERS MAP`, then `DRIVERS TRY <your SATA id> NATIVE`, then `DRIVERS BACK <id>` | *chosen: native*, MOUNT runs at once as the test; *back to native* |
| 6 | `MOUNT` on the WRX80 with a SATA disk | each SATA disk says *NCQ, 32 deep* (or *no NCQ*) (photo) |
| 7 | `MOUNT RESCAN` | *SATA ports looked at again: 0 new disk(s), 0 pulled out* |

Same as a list: 1) SIMPLE ON and HELP; 2) SIMPLE for one program; 3) VIDEO TITLE; 4) the title in a player; 5) DRIVERS TRY and BACK; 6) NCQ in MOUNT; 7) MOUNT RESCAN.

## 4cm. Writing without saving, the gear tab, the front row, FX TEST (24 December 2026, round 18)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `QUILL WRITE Shopping list`, `QUILL WRITE - bread` | *Kept in DH0:Documents/shopping-list.md*, no Save asked |
| 2 | `QUILL TITLE Christmas Eve`, then `QUILL LAST` | the file is renamed; its last lines and the place you stopped |
| 3 | Click the small gear at the bottom right of Neo DOS's window | Neo DOS shows *Settings for Neo DOS* |
| 4 | `PIN desk keyboard`, then `LUX desk` | *keyboard* under *In front*, the rest under *More*; `UNPIN desk ALL` brings back the first three |
| 5 | `FX TEST` on the WRX80 | a line and a notification: ms per frame for Off, Calm and Full (photo) |

Same as a list: 1) QUILL WRITE; 2) QUILL TITLE and LAST; 3) the gear tab; 4) PIN and UNPIN; 5) FX TEST.

## 4cl. The tester's desk with the whole Word list, a screen picture from the menu and in the corner, menus that fit (24 December 2026, round 17)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 20 minutes. A FAT32 or exFAT stick.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `TESTER` | *This ISO's test tasks:* the number of tasks in the Word file |
| 2 | `TESTER TASKS`, then `TESTER TASKS 21` | 20 tasks with the same numbers as in Word, each with its list and row in brackets, *[S-174 4cd/1]*; *More: TESTER TASKS 21* |
| 3 | `TESTER GO 5`, mark three tasks, then Q | task 5 first; at the end *Written to USB0:tester-results.txt* |
| 4 | Open `tester-results.txt` from the stick on Windows | one line per task with your mark and comment, the total at the end |
| 5 | **View › Screen picture › Take a picture now** with a stick in | Dijana says the picture is on the stick; the menu is not in the picture |
| 6 | Look at the corner after 5 | a small picture of the screen with *To stick* and *Send to…* for six seconds |
| 7 | Win+Shift+P, then *Send to…* in the corner | Neo DOS shows the SENDTO places for that picture |
| 8 | **View › Screen picture › Record video / stop** twice | the take starts, then stops; frames on the stick |
| 9 | Open **View** with the language button on S·E | no item runs into the next column; the › and … signs show |
| 10 | `SAVER GLANCE`, then `SAVER TEST` | a dark screen, the time and date in dim grey; a move brings the desk back |
| 11 | `PROGDATA` | the program drawers in PROGDATA: (maybe none yet) |
| 12 | `SOUND` on the WRX80 (as 4ck row 21) | the webcam is *a microphone only*; photo of `BOOTLOG sound` |

Same as a list: 1) TESTER counts the Word list; 2) TESTER TASKS by 20; 3) TESTER GO from 5; 4) the TXT on Windows; 5) a picture from the menu; 6) the picture in the corner; 7) Send to… from the corner; 8) a recording from the menu; 9) the View menu fits; 10) SAVER GLANCE; 11) PROGDATA; 12) USB sound.

## 4ck. Guards for testers and keepers for every day: Bedem, the Enforcer, FINDHIT, a folder played, Downloads, the Quick panel's Quiet and Privacy (24 December 2026, round 16)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 25 minutes. A stick with two or three WAV files and one PDF.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Start menu › *debug (Bedem walls in the kernel heap)*, then `BEDEM` | the walls on; the self-test line *Bedem ok*; one wall written over (the test's own) |
| 2 | Normal start, `BEDEM` | *not on for this start*, and how to turn it on |
| 3 | `ENFORCER ON FULL DATESTAMP`, `LAWBREAKER` | under the Grim Reaper: *Enforcer hit:* with the date, reason and address |
| 4 | `FINDHIT` | *Program: crash*, *code +0x..*, the address as *kernel memory* |
| 5 | `HITS`, restart, `TYPE DH0:system/hits.log` | the hit is still on the disk after the restart |
| 6 | `TESTER REPORT` | the report has *Zero hits rule* and *Heap walls (Bedem)* |
| 7 | Copy the WAVs to `DH0:book/`, `PLAY DH0:book/`, restart while the second one plays, `PLAY DH0:book/` again | the files one after another; the second time *Going on from 2* |
| 8 | `AUTOSAVE`, `AUTOSAVE EVERY 120` | the list of programs; *Automatic snapshot every 2 minutes* |
| 9 | `TOUR CARDS` (then `LANG sr`, `TOUR KARTICE`) | five cards; in Serbian too |
| 10 | `LOCALECHECK`, `LOCALECHECK en` | *Nothing is missing* |
| 11 | Copy the PDF and a WAV into `DH0:Downloads/`, `DOWNLOADS`, `DOWNLOADS DO` | where each goes; then a bar to 100 % and *2 files moved* |
| 12 | `FIND ALL new:1 in:DH0:` | only today's files |
| 13 | `ECHO # Naslov > DH0:a.md`, `CONVERT DH0:a.md TO HTML`, open a.html in Windows | a web page with the heading |
| 14 | Win+A › *Quiet*, then *Quiet* again | no sounds and no motion; then back |
| 15 | Win+A › *Privacy*, then `GRAB`, then *Privacy* again | the screen picture refused, then allowed |
| 16 | Menu bar › Neo › *Fix my computer* | FIXIT runs in Neo DOS |
| 17 | `EXPERT ON quill`, `EXPERT` | *Expert for quill: on*; the profile switch as it was |
| 18 | `LOOK PHOTO` with a pale photo (snow, sky) | *The accent made darker so it reads* |
| 19 | Leave the last backup older than a week (or set the clock), restart | one line *The last backup is N days old* |
| 20 | `MEMGUARD 50` on a busy PC | the calm card in Neo DOS and a note on the Bar |
| 21 | `SOUND`, `SOUND TEST`, `BOOTLOG sound` on the WRX80 | the webcam named *a microphone only*; the board's USB card found, or a line saying why (photo) |

Same as a list: 1) BEDEM with the debug entry; 2) BEDEM on a normal start; 3) ENFORCER FULL with LAWBREAKER; 4) FINDHIT; 5) hits on the disk after a restart; 6) the report's hit rules; 7) PLAY a folder and go on; 8) AUTOSAVE; 9) TOUR CARDS; 10) LOCALECHECK; 11) DOWNLOADS; 12) FIND ALL new:; 13) CONVERT TO HTML; 14) Quiet in the Quick panel; 15) Privacy in the Quick panel; 16) Neo › Fix my computer; 17) EXPERT per program; 18) LOOK PHOTO's contrast; 19) the backup reminder; 20) MEMGUARD on the Bar; 21) USB sound on the WRX80.

## 4cj. Steady and simple: a short help, Expert, Fix my computer, the memory guard, hits, privacy, three looks, a look from a photo, packages (24 December 2026, round 15)

For the ISO at 5 %. **Write down your BitLocker key before the test.** About 25 minutes. Plug in a FAT32 or exFAT stick with one JPEG photo on it.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `HELP SHORT`, then `HELP FULL` | twelve commands to start with; then the whole list |
| 2 | `EXPERT ON`, `PREFS`, `EXPERT OFF`, `PREFS` | first the advanced rows, then the everyday ones |
| 3 | `FIXIT` | the system check and the disk check run; the last stopped program and the restore point named |
| 4 | `MEMGUARD` | the free memory in %, and when the guard speaks (10 %) |
| 5 | `LAWBREAKER`, then `HITS` | the known hit is stopped, Neo DOS carries on; HITS lists one line |
| 6 | `TESTER REPORT` | the report on the stick has a line *Hits this session* |
| 7 | `PRIVACY ON`, `GRAB`, `CAMERA`, `PRIVACY OFF`, `GRAB` | GRAB and CAMERA refused while on; the screen picture works again after OFF |
| 8 | `LOOK PICK`, then `LOOK PICK 2`, then `LOOK PICK 1` | three looks; Classic (Workbench), then Neo Silver again |
| 9 | `LOOK PHOTO USB0:<photo>.jpg` | ten colours from the photo, and the look changes to match it |
| 10 | `BACKUP STATUS`, `BACKUP DH0:`, `BACKUP STATUS` | *none yet*, then the newest backup with its date |
| 11 | `KEYS` | fourteen keys of the desk and Neo DOS; `KEYS FROM amiga` still the old table |
| 12 | `CONVERT notes.txt`, `CONVERT list.csv` | the targets for each kind of file |
| 13 | `FIND ALL type:picture in:USB0:`, `FIND ALL size>1mb` | only the photos on the stick; only the big files |
| 14 | `MAKEDIR DH0:app`, `ECHO hi > DH0:app/a.txt`, `ANYWHERE PACK DH0:app DH0:app.neoapp` | a text bar to 100 %, then *Made the package* |
| 15 | `LOOK INSIDE DH0:app.neoapp` | the manifest and a.txt, marked *source, readable* |
| 16 | `RENAME DH0:app/a.txt DH0:app/b.txt` | under it: *UNDO or Win+U brings the old name back* |
| 17 | `TYPE nothere.txt` | the error, then *What now? WHATNOW says the next step* |
| 18 | `STARTER` to its end | *The first start took N s (the aim is under two minutes)* |
| 19 | `HELP SHORT` in Serbian (`LANG sr`) | *Za početak*, the commands with *<fajl>* |
| 20 | Count the clicks of the 20 tasks in docs/CLICKS.md on the desk | write the number in the *Desk today* column; over three is a bug |

Same as a list: 1) HELP SHORT and FULL; 2) EXPERT and PREFS; 3) FIXIT; 4) MEMGUARD; 5) LAWBREAKER and HITS; 6) hits in TESTER REPORT; 7) PRIVACY ON/OFF; 8) LOOK PICK; 9) LOOK PHOTO; 10) BACKUP STATUS; 11) KEYS; 12) CONVERT targets; 13) FIND ALL filters; 14) ANYWHERE PACK; 15) LOOK INSIDE; 16) the undo note after RENAME; 17) the next step after an error; 18) STARTER's time; 19) the short help in Serbian; 20) clicks of the 20 tasks.

## 4ci. Every day made easier: one slider, one Quiet switch, trying a look, recent work, Send to, quick actions, photos, subtitles, attributes, Open (24 December 2026, round 14)

With the ISO at 4 %. **Write down your BitLocker key before the test.** About 25 minutes. Plug in a FAT32 or exFAT stick; for row 9 a phone or a card with a DCIM folder.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `EASIER 4`, then `EASIER 1` | larger text, larger desk and high contrast; then back to normal |
| 2 | `QUIET ON`, `NOTIFY Test`, then `QUIET OFF` | no sounds, no motion, the note waits; OFF puts everything back and shows what waited |
| 3 | `LOOK TRY starke`, then `LOOK BACK` | the Starke look for a moment, then the old look again |
| 4 | `LOOK TRY glass`, `LOOK KEEP`, restart | Glass stays after the restart |
| 5 | `TYPE S:startup-sequence`, then `CONTINUE`, then `CONTINUE 1` | the file is listed as recent work, CONTINUE 1 shows it again; the list is still there after a restart |
| 6 | `SENDTO S:startup-sequence`, then `SENDTO S:startup-sequence USB` | the places it can go; then a copy on the stick |
| 7 | `ACTIONS DH0:*.txt`, then `ACTIONS DH0:*.txt 1` | the actions for text files; 1 turns each into Cyrillic |
| 8 | `ATTR DH0:notes.txt author=Vojin rating=5`, `QUERY author=voj` | the file is found by its attribute |
| 9 | `PHOTOS IMPORT` with a phone or card in, then the same again | new photos copied into DH0:Photos/<year-month>/, the second time all are *already imported* |
| 10 | `SUBTITLES USB0:film.mkv` with `film.sr.srt` beside it | the subtitle file, marked Serbian; `SUBTITLES USB0:film.sr.srt` shows the first lines |
| 11 | `OPEN DH0:list.csv`, `OPENWITH .csv sheet`, `OPEN DH0:list.csv`, `OPENWITH .csv DEFAULT` | first as a table, then in Sheet, then back to the table |
| 12 | type a few commands, restart, press Ctrl+R after typing `dir` | the history survived the restart; Ctrl+R brings the last line with *dir* |
| 13 | `DRIVERS MAP` | each device: Neo (native), Linux domain, or none yet, with a count |
| 14 | `SPEED HISTORY` after two or three starts | the starts with their times; a slow one is named |
| 15 | copy a bold word from a web page or Quill, then `CLIPS PLAIN` | the clip is plain text (no stars, tags or curly quotes) |
| 16 | `RECIPE SAVE`, change the look, `RECIPE SHOW` | the look's line is marked * with its value now; the rest *the same* |
| 17 | `FIND ALL bech` | nothing found, then *Did you mean: bench* |
| 18 | `DIR DH0:` with `TZ Europe/Belgrade` | the file times are local, as on the Bar's clock |
| 19 | click the Meter's dial (not its title) | the Caretaker opens, Dijana says how busy the processor is |
| 20 | `STARTER` to its end | three questions, then *Chosen for you*: effects, keyboard, backup, text size |

Same as a list: 1) EASIER 4 and 1; 2) QUIET ON/OFF; 3) LOOK TRY and BACK; 4) LOOK KEEP over a restart; 5) CONTINUE; 6) SENDTO; 7) ACTIONS; 8) ATTR and QUERY; 9) PHOTOS IMPORT twice; 10) SUBTITLES; 11) OPEN and OPENWITH; 12) history over a restart and Ctrl+R; 13) DRIVERS MAP; 14) SPEED HISTORY; 15) CLIPS PLAIN; 16) RECIPE SHOW marks; 17) FIND ALL with a typo; 18) DIR in local time; 19) a click on the Meter; 20) STARTER's chosen defaults.

## 4ch. Focus and Game modes, sound profiles, a locked folder, bookmarks, video facts, a tracker, one search (24 December 2026, round 13)

With the ISO at 4 %. **Write down your BitLocker key before the test.** About 25 minutes. Plug in a FAT32 or exFAT stick. Older rows about Menu bar › Help › *Neo Kit* (4ak row 11, 4am row 4) are void: that showcase moved to the SDK.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `FOCUS WORK`, then `NOTIFY Test` twice, then `FOCUS OFF` | the first note waits, the second rings (same note within 15 minutes); FOCUS OFF lists what waited |
| 2 | `FOCUS ALLOW Mama`, `FOCUS STUDY`, `NOTIFY Mama zove`, `FOCUS OFF` | the note with *Mama* comes through at once |
| 3 | `GAMEMODE ON`, look at the windows, then `GAMEMODE OFF` | effects off (no shadows or motion), then back as they were |
| 4 | `SOUNDPROFILE SILENT UNTIL <a time 2 minutes from now>`, type `xyzzy`, wait, type `ver` | no error sound; after the time *the time is over, Normal again* |
| 5 | `INSTEAD word`, `INSTEAD photoshop`, `INSTEAD` | the Neo program for each; the whole list of 22 |
| 6 | `TREASURY REACH games`, then `TREASURY REACH` | files, network, camera and microphone in plain words, with the trust colour |
| 7 | `CPU FIT` | *x86-64-v3* and *the main Neo build* on the Threadripper |
| 8 | Firefox, Chrome or Edge: export the bookmarks to HTML onto the stick; `BOOKMARKS IMPORT USB0:<file>.html`, then `BOOKMARKS` and `BOOKMARKS FIND <word>` | the bookmarks listed with their addresses; a second import adds none |
| 9 | `MOUNT` the Windows partition, `BOOKMARKS WHERE`, then `BOOKMARKS IMPORT <volume>:Users/<you>/AppData/Local/Google/Chrome/User Data/Default/Bookmarks` | Chrome's bookmarks straight from Windows |
| 10 | `WRITE DH0:private/a.txt secret`, `VAULT LOCK DH0:private/ <a passphrase of 8+>`, `DIR DH0:private/`, `VAULT OPEN DH0:private/ <the passphrase>`, `TYPE DH0:private/a.txt` | *a.txt.locked* only, a recovery key shown; after OPEN the text is back |
| 11 | Lock again, then `VAULT OPEN DH0:private/ <the recovery key>` | it opens with the recovery key too |
| 12 | `TRACKER PLAY` | a short tune: lead, bass and drums |
| 13 | Copy an MP4 or MKV from Windows to the stick, `VIDEO INFO USB0:<file>` | length, picture size and codecs (for example avc1, mp4a or V_VP9) |
| 14 | `VIDEO ENGINE`, `VIDEO PRESETS` | Intel Arc: *oneVPL / VA-API*; the three exports |
| 15 | `WRITE DH0:t.txt Zdravo, ljubav i džem`, `CONVERT DH0:t.txt TO CYR`, `TYPE DH0:t.cir.txt` | *Здраво, љубав и џем*; a notification *Converted* |
| 16 | Put a Kickstart ROM (from Amiga Forever or your Amiga) on the stick, `AMIGA ROMS` | the file, its size and the Kickstart version |
| 17 | `PATHBAR DH0:s/startup` | *DH0: › s › startup* and what is beside each part |
| 18 | `ONEJOB ON`, `WIZARD language`, Q to stop, `ONEJOB OFF` | the guide's name large in a frame |
| 19 | On the desk, right click in the top band of the screen where no window is | the menu above the pointer pulls down (the first one when no title is above) |
| 20 | `FIND ALL bench` | the command, the help topic and the settings with that word |
| 21 | `INSTALL UPDATE` from the new stick (as before), restart, look at the first lines, then `RESTOREPOINT` | *Restore point: N settings kept* before the update; after the restart *Neo was updated…* once; RESTOREPOINT shows the date. **About** must show the new build |

Same as a list: 1) FOCUS WORK, NOTIFY twice, FOCUS OFF; 2) FOCUS ALLOW; 3) GAMEMODE ON/OFF; 4) SOUNDPROFILE SILENT UNTIL; 5) INSTEAD; 6) TREASURY REACH; 7) CPU FIT; 8) BOOKMARKS IMPORT html; 9) BOOKMARKS from Chrome on Windows; 10) VAULT LOCK/OPEN; 11) VAULT recovery key; 12) TRACKER PLAY; 13) VIDEO INFO; 14) VIDEO ENGINE/PRESETS; 15) CONVERT TO CYR; 16) AMIGA ROMS; 17) PATHBAR; 18) ONEJOB; 19) right click at the top; 20) FIND ALL; 21) INSTALL UPDATE and RESTOREPOINT.

## 4cg. Neo BASIC in Serbian, Tab, scripts that drive programs, macros, the Plumber, favourites, pictograms, tables, the outbox (24 December 2026, round 12)

With the ISO after S-173. **Write down your BitLocker key before the test.** About 25 minutes. Plug in a FAT32 or exFAT stick.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BASIC 10 ZA I = 1 DO 3: STAMPAJ I: SLEDECI I` | 1, 2 and 3 on three lines: a program in Serbian keywords runs |
| 2 | `WRITE DH0:p.bas 10 ZA I = 1 DO 2: STAMPAJ I: SLEDECI I`, then `BASIC SHOW DH0:p.bas EN` and `BASIC SHOW DH0:p.bas CIR` | the same program with FOR, PRINT, NEXT, then with ЗА, ШТАМПАЈ, СЛЕДЕЋИ; `LANG KEYWORDS CIR` makes Cyrillic the default |
| 3 | Type `plu` and press Tab; type `sa` and press Tab twice | the first becomes `plumb `; the second lists SAVER, SAMPLES and the other commands that start so |
| 4 | `ADDRESS QUILL NEW DH0:a.md` | Quill makes the file, as `QUILL NEW DH0:a.md` would |
| 5 | Put `ADDRESS QUILL` in a script (`ECHO ADDRESS QUILL > DH0:s1`) and run `EXECUTE DH0:s1` | *Lock: a script wants to drive the port QUILL*; after `ADDRESS ALLOW QUILL` the script may |
| 6 | `MACRO RECORD m1`, `VER`, `DATE`, `MACRO STOP`, then `MACRO PLAY m1` | VER and DATE run again by themselves |
| 7 | `MACRO BASIC m1`, then `TYPE DH0:macros/m1.bas` and `BASIC DH0:macros/m1.bas` | a Neo BASIC program with `DOS "ver"` lines that does the same |
| 8 | `TTP dir`, type `DH0:`, Enter; then `TTP dir` again and only Enter | DIR DH0: runs; the second time the last parameters are offered and used |
| 9 | `PLUMB https://neo.rs`, `PLUMB "Knez Mihailova ulica 12"`, `PLUMB DH0:t.csv` | Voyager's page, the address with a map link, the table |
| 10 | `PLUMB ADD .txt type {}`, `PLUMB RULES` | your rule is listed first |
| 11 | `FAVS ADD Gramofon`, `FAVS ADD Sat`, `FAVS`, `FAVS RUN 1` | two big tiles; RUN 1 starts the first (8 at most) |
| 12 | `PICTO kafa`, `PICTO kuća`, `PICTO LIST` | a coffee cup and a house in big dots; 24 names in Serbian and English |
| 13 | `STARTER` | three questions (language, look, motto of the day); each answer is kept |
| 14 | Copy a .csv from Windows (Excel: Save as CSV) to the stick, then `TABLE USB0:<file>.csv`, then with `WHERE <column>=<value> SORT <column>` | an aligned table; only the rows asked for, sorted (numbers as numbers) |
| 15 | `QUILL LETTER DH0:l.md`, `QUILL MAIL DH0:l.md TO you@example.com`, then `OUTBOX ADD DH0:l.eml 2`, `OUTBOX`, `OUTBOX UNDO 1` | the letter waits two minutes and can be taken back |
| 16 | `SETENV SAVE myname Vojin`, `SETENV SAVE myplace Beograd`, then `TEMPLATE USE hvala DH0:h.txt TO Jovane` and `TYPE DH0:h.txt` | *Beograd, <today>*, *Poštovani Jovane*, and your name at the end |
| 17 | `MEETPOINT SET Izlet "Trg Republike 1, Beograd"`, `MEETPOINT` | the meeting point with an OpenStreetMap link |
| 18 | `ASSIGN W: DH0:`, `ASSIGN W: USB0: ADD`, `ASSIGN LAYERS W: README` | two layers; the README comes from DH0: |
| 19 | Type `foo`, then `WHATNOW` | what to do next: HELP, Tab, or a program from BIN: |
| 20 | `QUILL MAP DH0:l.md "Kalemegdan, Beograd"`, `TYPE DH0:l.md` | a map link at the end of the letter |
| 21 | `DISC IMAGE DH0:iso/ TO DH0:x.iso` (after `ECHO hello > DH0:iso/a.txt`), then `DIR DH0:x.iso/` and `TYPE DH0:x.iso/a.txt` | the image mounts as CD0: by itself; *hello* |

Same as a list: 1) BASIC 10 ZA I = 1 DO 3: STAMPAJ I: SLEDECI I; 2) WRITE DH0:p.bas 10 ZA I = 1 DO 2: STAMPAJ I: SLEDECI I; 3) plu; 4) ADDRESS QUILL NEW DH0:a.md; 5) ADDRESS QUILL; 6) MACRO RECORD m1; 7) MACRO BASIC m1; 8) TTP dir; 9) PLUMB https://neo.rs; 10) PLUMB ADD .txt type {}; 11) FAVS ADD Gramofon; 12) PICTO kafa; 13) STARTER; 14) TABLE USB0:<file>.csv; 15) QUILL LETTER DH0:l.md; 16) SETENV SAVE myname Vojin; 17) MEETPOINT SET Izlet "Trg Republike 1, Beograd"; 18) ASSIGN W: DH0:; 19) foo; 20) QUILL MAP DH0:l.md "Kalemegdan, Beograd"; 21) DISC IMAGE DH0:iso/ TO DH0:x.iso.

## 4cf. Settings in one file, the Shelf, tracks, news, a robot voice, Quill letters and mail, .xlsx, screen savers, trust colours, Concert (24 December 2026, round 11)

With the ISO after S-173. **Write down your BitLocker key before the test.** About 25 minutes. Plug in a FAT32 or exFAT stick.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RECIPE SAVE`, then `RECIPE SHOW` | *Recipe: N settings in DH0:neo.recipe*; SHOW lists them (look, language and others) |
| 2 | `COPY DH0:neo.recipe TO USB0:`, then on Windows open neo.recipe in Notepad | one setting per line, *name value* |
| 3 | `SHELF ADD DH0:neo.recipe`, `SHELF`, `SHELF COPY TO USB0:`, `SHELF CLEAR` | the shelf lists the file, COPY puts it on the stick, CLEAR empties the shelf |
| 4 | Put a .gpx file from a phone or a watch on the stick, then `GPX USB0:<file>.gpx` | points, distance in km, climb in m, time and pace; compare with the app it came from |
| 5 | `STREETS "Knez Mihailova ulica 12 i Main Street 5"` | two addresses, each with an OpenStreetMap link |
| 6 | Save an RSS feed as a file on the stick (in the browser: Save page as… on a feed address), then `NEWS USB0:<file>.xml` | the feed's name and up to 12 titles |
| 7 | `SPEAK Zdravo Neo` | a small robot voice through the speakers (USB or HD Audio); with `ACCESS CAPTIONS ON` the words also show |
| 8 | `MODCHECK BOOT:bin/neodos` | *ELF 64-bit, x86_64, program*, a SHA-256, *In the system's list: yes* |
| 9 | `QUILL LETTER USB0:dopis.md`, then `QUILL EXPORT USB0:dopis.md PDF` | an official letter with today's date; on Windows the PDF opens ready to print |
| 10 | `QUILL MAIL USB0:dopis.md TO someone@example.org SUBJECT Proba` | USB0:dopis.eml; on Windows it opens in Outlook or Thunderbird with the text |
| 11 | Make a small table in Excel or LibreOffice (numbers and a SUM), save as .xlsx on the stick, then `SHEET USB0:<file>.xlsx` | the table with the sum computed |
| 12 | `SHEET USB0:<file>.xlsx SAVE USB0:nova.xlsx`, open nova.xlsx on Windows | Excel or LibreOffice opens it with the same numbers and the formula |
| 13 | `SPELL IJEKAVSKI`, then `SPELL "mleko i reka"`, then `SPELL OBA` | it marks *mleko → mlijeko* and *reka → rijeka*; OBA accepts both again |
| 14 | `PACK USB0:arhiva.zip DH0:`, then `DIR USB0:arhiva.zip/` and `TYPE USB0:arhiva.zip/neo.recipe` | the archive listed like a drawer; the file printed from inside |
| 15 | `SAVER BOING`, then `SAVER TEST` | the checkered ball bounces over a grid floor; a mouse move ends it; `SAVER STARS` and `SAVER CLOCK` too; photo |
| 16 | `SAVER 1`, then leave the PC for a minute | the saver starts by itself |
| 17 | `TRUST ON` | a coloured stripe on the left of each title bar (blue for Neo's own windows, green for programs); `TRUST OFF` |
| 18 | `GLYPH ON`, then `NOTIFY Proba` | a line of small dots along the top of the Bar lights up and runs for a moment |
| 19 | `CONCERT ON`, then `RITAM kick=X...X...X...X... TEMPO=120` | while it plays the whole screen is a light show; a mouse move ends it |
| 20 | `LOOK FOR hello-window ice`, then `hello-window` and close its window | the desk turns ICE while the program runs, then back; `LOOK FOR hello-window OFF` |
| 21 | `VOODOO` and `SLOGAN` | a spinning wire cube and a line about the first 3D cards; a slogan of the day |

Same as a list: 1) RECIPE; 2) the recipe on Windows; 3) SHELF; 4) GPX; 5) STREETS; 6) NEWS; 7) SPEAK; 8) MODCHECK; 9) QUILL LETTER; 10) QUILL MAIL; 11) SHEET reads .xlsx; 12) SHEET writes .xlsx; 13) SPELL IJEKAVSKI; 14) archive as a folder; 15) SAVER; 16) the saver by itself; 17) TRUST; 18) GLYPH; 19) CONCERT; 20) LOOK FOR; 21) VOODOO and SLOGAN.

## 4ce. The animated corner, residents, sound sets, the Paper look, watts in the Meter (24 December 2026, round 10, steps 600 to 611, 620 to 624, 577b, 578b, 579b)

With the ISO after S-173. **Write down your BitLocker key before the test.** About 20 minutes. Close the First steps window first so the corner under the Meter shows.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Look under the Meter (right side) with Neo Silver | a small window with the Platinum Ball moving; photo |
| 2 | `EFFECTS FULL`, then `EFFECTS CALM`, then `EFFECTS OFF` | the ball moves quickly, then slowly, then stands still |
| 3 | `ANIM yugo`, `ANIM spit`, `ANIM roots`, `ANIM brass`, `ANIM ql`, then `ANIM look` | each scene in turn (the pushed car, the spit, the record, cogs, QL colours), then the look's own again |
| 4 | View › *Resident (next)* four times | Dijana on the Bar becomes a piglet, a cat, a chimpanzee, then the NB monogram; the logo at the left of the Bar follows; photo |
| 5 | Restart Neo | the resident you picked is still there |
| 6 | `RESIDENT dijana`, then the Roots look | Dijana with her cap is back |
| 7 | `SOUNDSET`, then `SOUNDSET AUTO` | the six sets are listed; AUTO plays the start sound of the look on now (through USB or HD Audio sound) |
| 8 | `SOUNDSET PLAY error ql`, `SOUNDSET PLAY mail roots`, `SOUNDSET PLAY done brass` | three different sounds: a low QL beep, a marimba, a horn |
| 9 | With `SOUNDSET AUTO` on, type `xyzzy` | the error sound of the look's set; `SOUNDSET OFF` makes it quiet again |
| 10 | `RITAM kick=X...X...X...X... TEMPO=120` | while it plays the corner moves in time, its frame lights on the beat and three small bars jump |
| 11 | `OFFLINE ON`, then `OFFLINE OFF` | the whole desk turns into black on off-white paper, Dijana says so; OFF brings the look back |
| 12 | `PAPER ON`, then `PAPER OFF` | the same Paper look by hand |
| 13 | `CALENDAR OUT`, `CALENDAR OUT`, `CALENDAR IN`, then just `CALENDAR` | month, then year, then month again; plain CALENDAR opens at the last level |
| 14 | Look at the Meter's *Processes* row on the Threadripper | a number of watts (for example *45 W*) before the count of processes; compare with `ENERGY` |

Same as a list: 1) the corner under the Meter; 2) effects change its speed; 3) the scenes; 4) residents; 5) the resident after a restart; 6) Dijana in Roots; 7) SOUNDSET AUTO; 8) three sets; 9) the error sound; 10) the corner dances to Ritam; 11) OFFLINE with Paper; 12) PAPER by hand; 13) calendar zoom; 14) watts in the Meter.

## 4cd. Ten more looks, Theme Central, the time machine of looks, Gramophone skins (24 December 2026, steps 317 to 324, 376 to 378, 381, 312, 328, 441, 439, 440, 159)

With the ISO after S-173. **Write down your BitLocker key before the test.** About 25 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | View › *Choose a look…* | three columns, 27 looks, each with a small picture; photo |
| 2 | Pick *Glass*, then `GLASS SOLID ON`, then `GLASS SOLID OFF` | the title bars take the desk's colour behind them with a light sheen; SOLID: one steady tint |
| 3 | Pick *Retro Window*, then `RETRO 31`, `RETRO ME`, `RETRO 95` | teal desk, grey 3D windows; 3.1 and 95 a navy title, ME a navy to light blue gradient |
| 4 | Pick *GEM Look*, then `GEM DROP ON` and move the pointer over the menu bar titles | green desk, dotted title bars; the menus drop as the pointer touches each title, without a click; `GEM DROP OFF` back to clicks |
| 5 | Pick *Press Desk* | grey desk, white windows with a millimetre ruler under each title |
| 6 | Pick *Lilac Pad* | lilac sky and a floor of tiles running to the horizon; photo |
| 7 | Pick *Turbo Black*, then `TURBO 16`, then `TURBO 8` | 8-bit: black with a red grid; 16-bit: dark blue desk and chrome titles |
| 8 | Pick *Night Cat*, then `NIGHTCAT PURPLE` | black and red-orange with heavy edges; then purple |
| 9 | Win+L through *Soft Dock*, *Frost*, *MiNT* and *Clear Grey* | Soft Dock light and blue, Frost dark glass, MiNT grey 3D with a blue title; Clear Grey's titles are light at the top with a green-grey line |
| 10 | View › *Theme Central*, click chips in two rows, then *Save* | the colours change at once; Neo DOS writes DH0:central.theme; *Back* returns to the look before; `THEME LOAD DH0:central.theme` brings yours back |
| 11 | View › *Time machine of looks*, click *1985 GEM*, then `ERA 2007` | the desk turns into GEM, then into Glass; Dijana names each |
| 12 | `GRAMOPHONE SKIN cdtv`, click the disc | the Gramophone shows a black player with a compact disc; it turns, and a small visualisation plays beside *Plays* |
| 13 | ICE Look and Workbench with the Gramophone playing (`GRAMOPHONE SKIN look`) | ICE: green and red bars on black; Workbench: copper colour bands |
| 14 | `ACCESS CAPTIONS ON`, then `CLASH` and `BASIC BEEP 200, 440` | a notification with the sound in words for each |

Same as a list: 1) chooser in three columns; 2) Glass; 3) Retro Window; 4) GEM and menus on touch; 5) Press Desk; 6) Lilac Pad; 7) Turbo Black; 8) Night Cat; 9) Soft Dock, Frost, MiNT, Clear Grey; 10) Theme Central; 11) time machine; 12) CD skin; 13) visualisation; 14) captions

## 4cc. Nine new looks, the look chooser, your own pointer, larger screen and text, the reader line, the Time Traveller's car, Help feedback, Quill export (23 December 2026, steps 304 to 309, 285, 316, 267, 370, 371, 155 to 158, 365, 369, 194, 195, 197)

Do list 4ca first (About must show this build). Start the installed Neo updated with the new files (INSTALL UPDATE, or Neo menu › Update Neo from a flash stick) and plug in a FAT32 or exFAT stick. **Write down your BitLocker key before the test** (Windows started from the Neo menu can ask for it). Takes about 30 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | View › *Choose a look…* | two columns of looks (17), each with a small live picture of a desk and a window in its colours; photo |
| 2 | Pick *Spectrum* (or `SETENV SAVE look spectrum`) | a cyan border round the desk, window titles with four coloured stripes; Dijana says *Try CLASH* |
| 3 | `CLASH` | for a few seconds the border shows the tape loading stripes and the colours of the desk clash in squares, then it calms down |
| 4 | Win+L several times | after Contrast come Ambient, AmigaOS 4, Workbench (a woven desk), AROS, Gold Cabinet, GEOS (dotted desk, lined titles), Spectrum, SymbOS, Grey Office 2000, then back to Neo Silver; Dijana names each one |
| 5 | ICE Look, then `ICE STIPPLE ON` | the desk gets the QL dot pattern; the pointer is green with a dark edge; `ICE STIPPLE OFF` takes the dots away |
| 6 | `POINTER THEME OFF`, then `POINTER THEME ON` | OFF: the white arrow in every look; ON: the pointer again in the look's colours (gold in Gold Cabinet, orange in Workbench) |
| 7 | View › *Pointer editor* | a grid of 12 x 19 cells and the pointer at 1x, 2x, 3x; a click turns a cell clear, edge, body; *Save* and the new pointer moves on the desk; photo |
| 8 | Restart Neo, then `POINTER SHOW`, then `POINTER RESET` | your pointer is back after the start; SHOW prints its grid and a POINTER SAVE line; RESET brings the drawn arrow back |
| 9 | `ACCESS SCALE 150`, then `ACCESS SCALE 300`, then `ACCESS SCALE 100` | at 150 everything (windows, text, Bar, Dijana) is half again as large; 300 is cut to what the screen allows (180 % on 1920 x 1080) and Dijana says so; 100 back to normal |
| 10 | `ACCESS READER ON`, move the pointer over the Bar, a window, the clock, Dijana | a line at the bottom names what is under the pointer (*Bar: Neo DOS*, *Clock*, ...); `ACCESS READER OFF` hides it |
| 11 | `ACCESS TEXT 2`, then `ACCESS TEXT 1` | Neo DOS letters twice as large (fewer columns), then normal again |
| 12 | `ACCESS LARGE ON`, then `ACCESS LARGE OFF` | ON: scale, text and pointer all large in one go; OFF: your earlier settings come back |
| 13 | `BACKUP DH0:` (a stick in: `BACKUP DH0: TO USB0:`) | while it writes a small car drives across the bottom of the screen; with View › Effects › Off it still shows, but calmly |
| 14 | Help › *Help for the system*, open a topic, click *Nije pomoglo · Did not help* | Dijana thanks you; `HELP FEEDBACK` lists that topic with the date; `HELP REVIEW` prints the review list |
| 15 | `QUILL NEW usb0:probni.md`, then `QUILL VIEW usb0:probni.md` | a new Markdown file with a heading, bold text and a list; VIEW shows it formatted, the marks gone |
| 16 | `QUILL EXPORT usb0:probni.md PDF`, `… EPUB`, `… HTML` | three files on the stick; on Windows the PDF opens in the browser (A4, page number), the HTML in the browser, the EPUB in any e-book app (also on a phone); photo |
| 17 | `QUILL MODE usb0:probni.md HTML` | a new probni.html beside it; the .md stays |

Same as a list: 1) the chooser in two columns; 2) Spectrum; 3) CLASH; 4) Win+L through the new looks; 5) ICE stipple and green pointer; 6) POINTER THEME; 7) the pointer editor; 8) your pointer after a restart; 9) ACCESS SCALE; 10) the reader line; 11) ACCESS TEXT; 12) ACCESS LARGE; 13) the car during BACKUP; 14) Did not help; 15) QUILL NEW and VIEW; 16) PDF, EPUB, HTML; 17) QUILL MODE

## 4cb. Quick panel, undo and redo, one search, What now?, settings of this program, three pages, flip clock and dial, fewer animations, the Starke look, speed budget, Bar clock in your time zone, no more "Lite" (23 December 2026, steps 919, 920, 921, 922, 923, 991, 992, 993, 996, 998)

Start the installed Neo updated with the new files (INSTALL UPDATE, or Neo menu › Update Neo from a flash stick). First check Neo menu › About: the build date must be 23 December 2026 or later, otherwise the update did not reach the disk. Takes about 20 minutes. **Write your BitLocker recovery key down before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | Restart and watch the start menu (GRUB and the Neo loader) | No entry or title says *Lite*; the entries say *Neo Boing Platinum OS* |
| 2 | Click the small button next to the Bar's clock, then **Win+A** | The Quick panel opens and closes: Wi-Fi, Bluetooth, sound, mute, Do not disturb, look, language, Cyrillic/Latin, effects; a click on the clock itself still shows the date |
| 3 | `QUICK mute on`, `QUICK dnd on`, then `NOTIFY test` | *Mute: on*, *Do not disturb: on*; the notification does not pop up; `QUICK dnd off` brings them back |
| 4 | `RENAME RAM:a RAM:b` (make `RAM:a` first with `ECHO >RAM:a hi`), then **Win+U** on the desk, then **Win+R** | Undo gives the old name back, redo the new one; `UNDO LIST` shows the steps |
| 5 | `SETENV SAVE look ice`, then `UNDO` | The look goes back to the one before |
| 6 | **Win+Space**, type `pristupacnost` (no diacritics), Enter | `FIND ALL` shows the Accessibility settings, the help topic and the commands; the same with `приступачност` |
| 7 | `TYPE RAM:nema`, then `WHATNOW` and `WHATNOW DO` | One calm sentence (*The file is not there*) and one suggested action, which `WHATNOW DO` runs |
| 8 | Open Gramophone, right-click its title bar › *Settings of this program*, then **Win+,** (comma) | Both open the Gramophone settings (`PREFS HERE Gramophone`) |
| 9 | `DESK PAGES 3`, `DESKPAGE 1`, `DESKPAGE 3`, click the page strip | A strip *Work · Favourites · Play* on the desk; the page changes with a click and the command; `DESK PAGES 1` takes it away |
| 10 | `CLOCK DIGITAL`, `METER GAUGES ON`, open Meter | The clock tile shows a flip clock; Meter shows a dial for the processor; `CLOCK ANALOG` and `METER GAUGES OFF` go back |
| 11 | `EFFECTS`, `EFFECTS MORE`, open and close a window, `EFFECTS FEWER` | *Animations: fewer* by default; with MORE the motion is longer and livelier; FEWER is calm and short |
| 12 | **Win+L** until the *Starke* look comes, or `SETENV SAVE look starke` | White with strong red, bold type, flat; restart: the look stays |
| 13 | `TZ Europe/Belgrade`, look at the Bar's clock | The Bar shows local time (an hour ahead of UTC in winter); the date line says *(local)* |
| 14 | `SPEED`, then `SPEED BUDGET` | The start times from this start (kernel, desk, prompt) next to the limits; *within budget* or which one is over; photo |
| 15 | `INSTALL GROUPS` | The choice says *Small*, nowhere *Lite* |

Same as a list: 1) No entry or title says Lite; 2) The Quick panel opens and closes: Wi-Fi, Bluetooth, sound, mute, Do not disturb, look, language, Cyrillic/Latin, effects; 3) Mute: on, Do not disturb: on; 4) Undo gives the old name back, redo the new one; 5) The look goes back to the one before; 6) `FIND ALL` shows the Accessibility settings, the help topic and the commands; 7) One calm sentence (The file is not there) and one suggested action, which `WHATNOW DO` runs; 8) Both open the Gramophone settings (`PREFS HERE Gramophone`); 9) A strip Work · Favourites · Play on the desk; 10) The clock tile shows a flip clock; 11) Animations: fewer by default; 12) White with strong red, bold type, flat; 13) The Bar shows local time (an hour ahead of UTC in winter); 14) The start times from this start (kernel, desk, prompt) next to the limits; 15) The choice says Small, nowhere Lite.
## 4ca. Fixes from the S-172 test (23 December 2026)

**First check which Neo is on the disk.** In the test photos About says *test build 2026-12-17, d182127*: that is a build from before S-172, so the USB sound (step 689) and Dijana's welcome (step 899) have not reached your disk yet, and list 4bz has not been tried. Update Neo with the new files (`INSTALL UPDATE`, or Neo menu › *Update Neo from a flash stick*), then this list. **Write your BitLocker recovery key down before the test.** Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Neo menu › *About* | *test build* with this ISO's date and code, not *2026-12-17, d182127*; photo |
| 2 | Left Alt + Shift, then let go of both | the layout on the Bar changes when you let go (no longer as soon as you press) |
| 3 | Shift + left Alt + right Alt, hold 2 seconds, let go | a warm restart; the keyboard layout stays the same (before, Shift+Alt+Alt changed the layout) |
| 4 | Ctrl+Alt+Del (the Del above the arrows), hold 2 seconds, let go | Neo saves the state and restarts; a short press does nothing on purpose (step 697); if not: `BOOTLOG keys`, photo |
| 5 | Look at the Meter, row DISK | used / total for the Neo partition: the total is the partition's size (about 230 GB on your disk), no longer 458.8/685.1 |
| 6 | Click X on Neo DOS | Neo DOS closes (it keeps running as the system's shell); Neo menu › Neo DOS opens it again (changed in 4ds) |
| 7 | The *Ја волим Србију* look, then Neo Silver; and language ENG | Dijana's sentence *…на ћирилици, бре.* is whole inside the bubble; the bubble is as wide as its text, longer sentences take two lines |
| 8 | Two quick clicks on **Neo DOS's button on the Bar at the bottom** (not inside the window) | the window comes to the front and fills the desk; two clicks again put it back |
| 9 | At the top *View › Language* | the language changes (the item is in the *View* menu, once called Look) |
| 10 | Drag Neo DOS by its title bar to the left edge of the screen and let go | the window takes the left half; if it covers the whole screen again and goes past it, Win+Shift+P (picture to the stick) and `BOOTLOG` |
| 11 | Look at the menu bar's right end | the language button (**S·E**, ENG, SRP, СРП) is there now, apart from the keyboard layout (US/SR/СР) on the Bar below; a click changes the language as before |
| 12 | Neo menu › *Caretaker* | no *idle* row any more; at the bottom *Processor in use: N %* (near 0 % when quiet) |

Same as a list: 1) About shows the new build; 2) Alt+Shift changes the layout on letting go; 3) Shift+Alt+Alt held 2 s restarts without changing the layout; 4) Ctrl+Alt+Del held 2 s; 5) DISK shows the Neo partition; 6) X on Neo DOS and Dijana's explanation; 7) the whole text in the bubble; 8) double click on the Bar button; 9) View › Language; 10) a window at the left edge takes half; 11) the language at the top right; 12) Caretaker shows the processor's use.

## 4bz. USB sound, testing with notes on a stick, screen pictures by key, Dijana's welcome and log off, calendar, energy, Offline day, spelling, sheet, Neo BASIC (18 December 2026, steps 689, 691, 898, 899, 900, 274, 218, 215, 578, 579, 577, 759, 761, 258, 260, 263, 264, 265, 503, 235)

Start the installed Neo updated with the new files (INSTALL UPDATE, or Neo menu › Update Neo from a flash stick). Plug in a FAT32 or exFAT USB stick first: the results and the pictures go there. Plug the board's USB sound (Realtek ALC1220-VB on the WRX80) or any USB headset in as usual. Takes about 25 minutes. **Write your BitLocker recovery key down before the test.**

| # | Try | Expect |
| --- | --- | --- |
| 1 | `USB`, then `SOUND` | A line *USB sound (USB Audio Class, played by Neo: step 689)* for the sound device; `SOUND` names the USB card with UAC 1 or 2, channels, bits and rate; photo of both |
| 2 | `SOUND TEST`, `SOUND TEST LEFT`, `FRULA` | You hear the chime, then only the left side, then the frula, from the USB sound; if not: `SOUND WHY` and `BOOTLOG usb` (photo) |
| 3 | `TALAS OPEN samples:rege-ritam-75.wav`, then `TALAS PLAY` | The beat plays through the USB sound |
| 4 | `TESTER KRENI` (EN `TESTER GO`): P, F with a comment, S, then Q | Task by task with your comment kept; at the end *Written to USB0:tester-results.txt* and *.md*; open the TXT on Windows: one line per task with your note and the total |
| 5 | `TESTER PASS 3 radi`, `TESTER NOTE 4 nisam stigao`, `TESTER EXPORT` | *Note for 4: ...*; the files on the stick are refreshed |
| 6 | Press **Win+Shift+P** on the desk | Dijana says where the picture went: *USB0:t/grab-NNN.bmp*; on Windows the BMP opens and shows the desk |
| 7 | **Win+Shift+R**, wait 10 s, **Win+Shift+R** again | A recording starts, then stops; the frames are on the stick |
| 8 | `GRAB TO DH0`, Win+Shift+P, `GRAB TO AUTO` | The picture goes to DH0:t/ while set; AUTO goes back to USB0: first |
| 9 | Restart Neo | At the start Dijana's welcome for two seconds (*Dobar dan! Dijana te čeka.* by the hour); the first window says *Hi! I am Dijana...* with the keys, no more words about the kernel |
| 10 | Neo menu › *Log off…* (or `ODJAVA`) | *Logging off. See you soon!* with Dijana, then the lock screen; Enter (or your PIN) opens it and Dijana says hello again |
| 11 | `GOODBYE OFF`, restart, then `GOODBYE ON` | No welcome while off; back when on |
| 12 | `KALENDAR`, `KALENDAR GODINA`, `PRAZNICI 2027` | This month with today in brackets and holidays starred, working days; the year with working days per month; Orthodox Easter 2027 on 2 May, Labour Day moved to 4 May |
| 13 | `ENERGIJA`, then `ENERGIJA CENA 9,5` and `ENERGIJA 5` | On the Threadripper: *The processor draws now: NN.N W (AMD RAPL...)* and the cost of a month at your price; photo |
| 14 | `BEZMREZE ON`, `NTP`, `NOTIFY zdravo`, `BEZMREZE OFF` | NTP waits (*Offline day: the network rests*), NOTIFY keeps quiet; after OFF both work |
| 15 | Write a text with *neznam* and *predpostavka* (WRITE or a stick file), `PRAVOPIS <file>`, then `PRAVOPIS <file> ISPRAVI` | Both found with the right form; the file corrected, the old one as .old |
| 16 | A CSV from Excel with `;` and a formula cell `=SUM(B2:B4)` on the stick, `TABLICA usb0:<file>.csv` | The table with the sum to the para; `TABLICA ... SAVE usb0:out.csv` opens in Excel with values |
| 17 | `BASIC DIM A(3) : A(2) = 5 : MAT PRINT A`, `BASIC BEEP 300, 440` | *0 0 5 0*; a short beep from the USB sound |
| 18 | A Neo BASIC program on the stick with `DEFine PROCedure`, `REPeat ... EXIT`, `OPEN_NEW #1` and `PRINT #1`; then `BASIC RENUM usb0:<file> 100 10` | It runs and writes its file; RENUM numbers it anew with the GOTOs changed |
| 19 | `DIR DH0: > usb0:dir.txt`, `DIR DH0: \| GREP s`, `CLIPS` | The list in the file, the filtered lines, the last clips |
| 20 | `DISC MOUNT <an .iso on the stick>`, `DIR CD0:`, `EJECT` | The disc image as CD0:, its files, then ejected |
| 21 | Start menu of the installed disk | A new row *Neo, Minimum profile (when a start goes wrong)* |
| 22 | `STARTUP` | Each start script with *ran, N ms* |

Same as a list: 1) USB sound found; 2) chime, left, frula; 3) Talas on USB; 4) TESTER KRENI to the stick; 5) PASS, NOTE, EXPORT; 6) Win+Shift+P; 7) Win+Shift+R; 8) GRAB TO; 9) welcome at start; 10) Log off; 11) GOODBYE OFF; 12) calendar; 13) energy; 14) Offline day; 15) spelling; 16) sheet; 17) arrays and BEEP; 18) procedures, files, RENUM; 19) > and |, CLIPS; 20) CD0:; 21) Minimum in the start menu; 22) start times.

## 4by. Page protection, the PC's level, Neo Zen, start-up lines, cleaning, the eggs, Neo BASIC (17 December 2026, steps 497, 498, 500, 501, 503, 401 to 404, 408, 390, 391, 840, 417, 585, 273, 235, 255, 259, 261)

Start the installed Neo updated with the new files. Takes about 15 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `PROFILE` | A line *Page protection: NX on, global kernel pages on, SMEP on, UMIP on, SMAP not yet; 1 GiB pages: N in use*; on the Threadripper all four *on* and about 60 GiB pages; photo |
| 2 | Use the desk for a few minutes (windows, Neo DOS, Gramophone) | Nothing stops or freezes that worked before; if something does, start once with `neo.noprotect` (boot menu, `e`) and tell what changed |
| 3 | `LEVEL` (SR `NIVO`) | A line per part (Processor, Memory, Storage, Graphics, Screen) with Minimum, Optimal or Maximum; on the Threadripper: Processor Maximum, Memory Maximum, Storage Optimal, Graphics Minimum (no GPU driver yet), Screen Optimal; photo |
| 4 | `LEVEL SET gfx opt`, `LEVEL`, then `LEVEL SET all auto` | Graphics shows *Optimal (set)*, then goes back |
| 5 | `LEVEL CHECK`, restart, then `LEVEL CHECK` again | First *The hardware is remembered*, then *The hardware is the same as last time* |
| 6 | Boot menu (from the stick): *Neo Boing Platinum OS: Minimum profile (effects off, this once)* | Neo DOS says *The Minimum profile for this start*; no effects; the next normal start has them back |
| 7 | The boot screen, a few starts | Now and then a Neo Zen line (*Neo Zen 3: the user is in control.*) or *Retro but future ready.*; `ZEN` lists the ten lines |
| 8 | Neo menu › About | Under the version: *Retro but future ready* (SR *Retro, ali spreman za budućnost*) |
| 9 | `TASKS GROUPS` | *System*, *Yours* and *Background* with tasks and processor time |
| 10 | `STARTUP ADD echo zdravo`, `STARTUP LIST`, `STARTUP OFF 1`, restart, `STARTUP ON 1` | The line is listed; when off it does not run at start; on again it does |
| 11 | `CLEAN`, then `CLEAN DO` | A list with sizes first, nothing removed; then *Removed: N files* |
| 12 | `GALAKSIJA`, `GURAJ`, `STAFETA`, `PLAVIVOZ`, `SAMOUPRAVA ver`, `ROBI`, `PLAN`, `MEGABIT`, `SPUTNIK` | Each plays in Neo DOS; SAMOUPRAVA approves and runs `VER` |
| 13 | `BASIC PRINT INSTR("Đurđevdan","đ"); VAL("41")+1` and a program with `ON ERROR GOTO` (docs/NEO-BASIC) | *442*; the error is caught, `ERR`, `ERL`, `ERR$` and `RESUME NEXT` work |
| 14 | Menu bar: *This PC's level*, *What runs at start*, *Caretaker › Cleaning*, *Task groups*, *Neo Zen*; `PREFS FIND level` | Each runs; Prefs show the level row |

Same as a list: 1) PROFILE page protection; 2) everyday use; 3) LEVEL; 4) LEVEL SET; 5) LEVEL CHECK; 6) Minimum profile in the boot menu; 7) Zen lines at start; 8) the motto in About; 9) TASKS GROUPS; 10) STARTUP editor; 11) CLEAN; 12) the eggs; 13) Neo BASIC; 14) menus and Prefs.

## 4bx. Fonts, the sound map, Wi-Fi and airplane mode, photocopies from scans, soft window edges (17 December 2026, steps 631, 887, 626, 753, 696)

Start the installed Neo updated with the new files. Takes about 10 minutes. For row 1 put a TrueType font from Windows (for example `C:\Windows\Fonts\arial.ttf`) on a FAT32 stick.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `MOUNT`, then `FONTS USB0:arial.ttf` (SR `FONTOVI`) | *Arial Regular, outlines, N glyphs, ... KB* and *Has every Serbian letter, Latin and Cyrillic.* (or the letters it misses) |
| 2 | `SOUND MAP` | *Sound map (Settings › Sound › Map):*, a line per program with a wire to card 1 and its name |
| 3 | `SOUND MAP ritam 2`, `SOUND MAP SAVE pesma`, `SOUND MAP ritam 1`, `SOUND MAP LOAD pesma` | Ritam 8 moves to card 2 and comes back with the saved project (needs two cards, for example the onboard and a USB one) |
| 4 | `WIFI` | *Wi-Fi adapters:* with the card's name if the board has Wi-Fi (*... found; its driver comes in step 625*), else *No Wi-Fi adapter*; *Airplane mode: off*; photo |
| 5 | `WIFI AIRPLANE ON`, restart, `WIFI`, then `WIFI AIRPLANE OFF` | *Airplane mode: on* stays after the restart |
| 6 | Copy a JPEG photo of a document (for example a phone photo of an ID card front and back) to the stick, then `COPY PRT: USB0:front.jpg USB0:back.jpg IDCARD` | *COPY: ID card, front and back on one page (A4, 1 cop.) written to RAM:copy.pcl (N bytes of PCL).* |
| 7 | `COPY PRT: USB0:front.jpg TWOUP` and `COPY PRT: USB0:front.jpg DARKER COPIES 2 TO RAM:c.pcl` | *TWOUP and IDCARD need two scans*; the second is written with *darker, ... 2 cop.* |
| 8 | View › Effects › Full, open two windows | Rounded windows now have a soft light edge inside the top and left and a dark one inside the right and bottom; photo |
| 9 | The menu bar menu with *Fonts (FONTS)*, *Network › Wi-Fi (WIFI)*, *Gramophone › Sound map*; `PREFS` | Neo DOS runs each; Prefs list *Fonts*, *Wi-Fi and airplane mode*, *Sound map* |

Same as a list: 1) FONTS on a Windows font; 2) SOUND MAP; 3) move a wire, SAVE and LOAD; 4) WIFI; 5) airplane mode after a restart; 6) ID card copy; 7) TWOUP and DARKER; 8) soft window edges; 9) menus and Prefs.

## 4bw. Partition table rescue (17 December 2026, step 364)

Start Neo **from the stick** (the ISO). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Use a FAT32 stick for the saved table. Takes about 10 minutes. Only `CHECK` and `SAVE` are needed on your PC; `REPAIR` and `RESTORE` write the table, so try them only on a spare disk.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `PART`, then `RESCUE GPT CHECK nvme` (SR `SPAS GPT PROVERI nvme`) | *GPT on NVME: ... sectors*, *First copy (start of the disk): good*, *Backup copy (end of the disk): good*, *Both copies are good and the same.*; photo |
| 2 | `MOUNT`, then `RESCUE GPT SAVE nvme USB0:gpt-nvme.neogpt` | *The partition table of NVME (N partitions, disk ...) is saved in USB0:gpt-nvme.neogpt*; on Windows the file is about 17 KB |
| 3 | `RESCUE GPT REPAIR nvme` (no confirmation) | Two red lines *!! This writes the disk's partition table...* and nothing is written |
| 4 | Menu bar › Tools › *Partition table rescue (RESCUE)* | Neo DOS runs `RESCUE GPT CHECK nvme` |
| 5 | (spare disk only) `RESCUE GPT RESTORE <disk> USB0:gpt-<disk>.neogpt YES <disk>` | *The partition table of ... is back as saved*; with the file of another disk: *... wrong disk* |

Same as a list: 1) RESCUE GPT CHECK; 2) SAVE to a stick; 3) REPAIR without confirmation writes nothing; 4) the menu item; 5) RESTORE on a spare disk only.

## 4bv. Printing without drivers: PCL XL, IPP, printer status, scanning (17 December 2026, steps 630, 711, 721, 751, 752)

Start the installed Neo updated with the new files. Takes about 15 minutes. Sending to the printer itself comes in the next part, so the jobs are written to files; on Windows you can send a file to a printer to check it.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `PRINT TEST TO RAM:t.pxl XL` | *PRINT: 1 pages of the test page ... written to RAM:t.pxl (N bytes of PCL XL)* |
| 2 | `PRINT TEST TO RAM:t.pwg IPP` | *... (N bytes of IPP and PWG raster)*; this is the format of the HP LaserJet MFP M139-M142 |
| 3 | Plug in the M139-M142 (or another printer) by USB, then `PRINTERS` and `USB` | The printer with its Device ID; `USB` says *printer, IPP over USB (driverless)* for the M139-M142; photo |
| 4 | `WRITE RAM:s.txt CODE=41000`, then `PRINTSTATUS RAM:s.txt` | *Printer (PJL): stopped, needs you* and *Out of paper: put paper in the tray.* |
| 5 | `SCAN JOB TO RAM:j.xml COLOR PDF`, then `TYPE RAM:j.xml` | *an eSCL scan job (300 dpi, colour, PDF) written to RAM:j.xml*; the XML Neo will send to the scanner |
| 6 | Menu bar › View › *Printers › Test page (PCL XL)*, *(IPP)*, *Status* | Neo DOS runs each |
| 7 | (optional, on Windows) copy `t.pxl` to a stick and send it to a PCL 6 LaserJet (`copy /b t.pxl \\localhost\<shared printer>`) | The Serbian test page with č, ć, đ and Cyrillic; photo |

Same as a list: 1) PCL XL file; 2) IPP file; 3) USB printer named; 4) PRINTSTATUS; 5) SCAN JOB; 6) menu items; 7) optional print from Windows.

## 4bu. Tuned for this PC: processor, graphics card, HDR (17 December 2026, steps 629, 633, 634)

Start the installed Neo updated with the new files. Takes about 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `PROFILE` (or Menu bar › View › *Processor profile*) | *CPU family 0x17, model 0x31 ...: AMD Zen 2 (Ryzen 3000/4000, Threadripper 3000, EPYC Rome)* and *x86-64 level: v3; tuned: v3 build; 4-core CCX ...*; photo |
| 2 | `GFX CARD` (or View › *Graphics card profile*) | *Card: 8086:e20b Intel Arc B580*, *Family: Intel Xe2 (Battlemage)*, the best mode, 10 bits, HDR, AV1, *Resizable BAR: used when it is on in the BIOS*; photo |
| 3 | `GFX EDID`, then `GFX` | With an HDR monitor a line *HDR: PQ (HDR10) ..., up to N nits, BT.2020 colours*; without one no HDR line |
| 4 | `BOOTLOG HDR` | *Self-test: HDR from the EDID ok (PQ true, HLG true, 603 nits, BT.2020 true)* |

Same as a list: 1) PROFILE with Zen 2 and v3; 2) GFX CARD with Arc B580; 3) HDR line from the monitor; 4) the HDR self-test.

## 4bt. Camera, Knowledge Library, the Treasury shelf (17 December 2026, steps 738, 741, 748, 879)

Start the installed Neo updated with the new files. Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Plug in a USB webcam, then `CAMERA` (SR `KAMERA`) | Its line *webcam (USB Video Class ...)*, *The picture comes with the UVC driver*, *The camera is off for every program.* |
| 2 | `CAMERA ALLOW snaps`, `CAMERA`, `CAMERA DENY snaps` | *May use the camera: snaps*, then *snaps may not use the camera any more.*; the list stays after a restart |
| 3 | `KNOW BOOT:tools/neo-znanje.zim` (SR `ZNANJE`) | *ZIM 6.1, N entries*, *Main page: Neo: programi i priručnik* |
| 4 | `KNOW BOOT:tools/neo-znanje.zim FIND kalk`, then `... READ Renewal` | *Kalkulator* found; the Renewal page as text |
| 5 | (optional) a Kiwix ZIM from download.kiwix.org on a stick: `KNOW USB0:<name>.zim` and `FIND` | Its size and titles found; `READ` says *compressed with zstd (the decoder comes next)* |
| 6 | `TREASURY` (SR `RIZNICA`), `TREASURY ADD office`, `TREASURY`, `TREASURY REMOVE office` | The shelf with *[Installed]* and *[Add]*; Office moves between them; Basics cannot be removed |
| 7 | Menu bar › View › *Camera and permissions*, *Knowledge Library*; `PREFS privacy`, `PREFS devices` | Each runs; Prefs show *Camera: who may use it* and *Printer status* |

Same as a list: 1) webcam named; 2) CAMERA ALLOW and DENY; 3) KNOW; 4) FIND and READ; 5) a real Kiwix file; 6) TREASURY shelf; 7) menus and Prefs.

## 4bs. Report a bug from the Grim Reaper, menus in columns, ZIP with compression (17 December 2026, steps 772, 813)

Start the installed Neo updated with the new files. Takes about 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RUN crash` | The Grim Reaper window with five buttons; *Report* types `BUGREPORT Guru Meditation #... crash` and the report is in RAM:bug-report.txt |
| 2 | Open the first menu of the menu bar (the long one) | It shows in columns and every item can be clicked, also the last ones (before, they went past the bottom of the screen) |
| 3 | `PACK RAM:t.zip BOOT:s/`, `ZIP LIST RAM:t.zip` | The file packed with *deflate* (smaller than before); on Windows the ZIP opens |

Same as a list: 1) Report button; 2) long menus in columns; 3) ZIP with deflate.

## 4br. Renewal: what an update brings, a differential update, going back (17 December 2026, steps 279, 280, 342)

Start the **installed** Neo. **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Put the new `neo-update.tar` (or `neo-update-delta.tar`) on a FAT32 stick. Takes about 15 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `MOUNT`, then `RENEWAL` (SR `OBNOVA`) | *Renewal*, *Installed on nvme: ...*, *Running now: ...*, *File: USB0:neo-update...*, *New version*, *What is new* (a few lines), then a line per file: *same* or *changes* with its size |
| 2 | Neo menu › *Renewal (what an update brings)* | Neo DOS runs `RENEWAL` |
| 3 | `RENEWAL DO` (or Neo menu › *Renewal › Update*) | The files updated; with the delta file *... built from the installed one: N KiB carried instead of M KiB*; *The earlier version is kept beside it (prev-*)* |
| 4 | Restart from the disk | The new build in `VER`; your files and settings are there |
| 5 | `RENEWAL` again | *Earlier version kept to go back to*, and *The installed Neo is already this version* |
| 6 | `RENEWAL BACK` (or `INSTALL BACK nvme`, Neo menu › *Renewal › Go back*) | *Going back to: ...*, *Read back: every file's SHA-256 matches*, *Neo on nvme is back at the earlier version* |
| 7 | Restart from the disk | The earlier build in `VER`; `RENEWAL BACK` again goes forward |

Same as a list: 1) RENEWAL shows the update; 2) menu item; 3) RENEWAL DO; 4) restart; 5) already this version; 6) RENEWAL BACK; 7) restart, earlier build.

## 4bq. The lock screen, the clipboard, the real-time allocator (17 December 2026, steps 768, 771, 777)

Start the installed Neo updated with the new files (4br). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Press **Win+Shift+L** | The lock screen: the clock, Dijana asleep, *Press Enter*; Enter opens it (no PIN set yet) |
| 2 | `LOCK PIN 2468` (SR `ZAKLJUCAJ`), then Win+Shift+L | Dots for each digit typed; a wrong PIN says how many tries; 2468 and Enter opens |
| 3 | Five wrong PINs | *Wait 30 s*; the keys do nothing until then |
| 4 | `LOCK STATE`, `LOCK PIN OFF` | *Screen: open; PIN: set*, then *The PIN is gone* |
| 5 | In the Neo DOS window click a line, click another line | The lines are marked; Ctrl+V types them at the prompt |
| 6 | `CLIP Zdravo, ljubav i Džem`, `CLIP CYRILLIC`, `CLIP LATIN` (SR `OSTAVA`) | *Здраво, љубав и Џем*, then the Latin again |
| 7 | `DIR BOOT:`, then `CLIP LAST`, `CLIP SAVE RAM:dir.txt`, `TYPE RAM:dir.txt` | The whole listing in the file |
| 8 | `BOOTLOG TLSF` | *Self-test: TLSF real-time allocator ok (512 blocks x 8 rounds ...)* with the worst times; photo |

Same as a list: 1) Win+Shift+L; 2) PIN; 3) five wrong tries; 4) LOCK STATE and PIN OFF; 5) select lines and Ctrl+V; 6) CLIP in both scripts; 7) CLIP LAST and SAVE; 8) TLSF self-test line.

## 4bp. F1 help, JPEG photos, DreamCatcher Notes (17 December 2026, steps 733, 739, 821)

Copy two or three photos from your phone or camera (JPEG, under 16 MB) to a stick. Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Open the Calculator, press **F1** | Neo DOS comes forward with the Calculator's short help |
| 2 | `HELP PROGRAMS`, then Help › *This program (F1)* | The list of program help pages; the help of the window in front |
| 3 | `JPEG TEST` | *mean difference from libjpeg ... (OK)*, *Thumbnail: 64 x 48 (OK)*, *Half a file: refused (OK)* |
| 4 | `MOUNT`, `JPEG USB0:<photo>.jpg` | Its size, *4:2:0*, *baseline*, *The whole picture reads, decoded in N ms*; a progressive photo says *progressive JPEG (comes later)* |
| 5 | `JPEG USB0:<photo>.jpg TO DH0:photo.qoi`, then `THUMB DH0:photo.qoi` and `THUMB USB0:<photo>.jpg` | *Written as QOI*, then two thumbnails |
| 6 | `DRAWER USB0:` | Photos under 2 MB show as small pictures (larger ones as icons, for now) |
| 7 | Press **Win+D** anywhere, type *Kupi hleb*, Enter | Neo DOS with `note ` typed; *Note 1 is in the Inbox* |
| 8 | `NOTE Позови Ђорђа`, `NOTE TASK 1`, `NOTE DONE 1`, `NOTE FIND djordja`, `NOTE LIST` (SR `ZABELEZI`) | The Cyrillic note found by *djordja*; *[x] Kupi hleb* |
| 9 | Neo menu › *DreamCatcher › Notes (Win+D)* | Neo DOS runs `NOTE LIST` |

Same as a list: 1) F1; 2) HELP PROGRAMS; 3) JPEG TEST; 4) your photo; 5) to QOI and thumbnails; 6) Drawer; 7) Win+D; 8) notes, tasks, find; 9) menu item.

## 4bo. Printing to an HP LaserJet: what the printer is, the Serbian test page (17 December 2026, first parts of steps 708, 709, 710)

Your **HP LaserJet MFP M139-M142** by USB cable. Takes about 10 minutes. Note: this model is most likely *driverless* (PWG raster, URF, PCLm), so Neo cannot print to it yet (IPP Everywhere, step 241); this test is about finding it.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Printer on, USB in, then start Neo; `BOOTLOG printer` | *USB port N: printer, Device ID: MFG:HP;MDL:...;CMD:...*; photo of the line |
| 2 | `PRINTERS` (SR `STAMPACI`) | Your printer, *bidirectional* or *IPP over USB*, its languages, *In the LaserJet table: MFP M14x*, *Takes: driverless ...*; photo |
| 3 | `PRINTERS ID MFG:HP;MDL:LaserJet Pro M404dn;CMD:PCL,PJL,PCLXL;` | *Takes: PCL 5e and PCL 6 with PJL: Neo prints by itself* |
| 4 | `PRINT TEST TO DH0:probna.pcl` (SR `STAMPAJ PROBA U ...`), `PRINT TEST TO DH0:test.pcl EN` | *1 pages of the test page ... written* |
| 5 | Copy `probna.pcl` to Windows; if you have any PCL LaserJet (school, office), send it raw (`copy /b probna.pcl \\computer\printer`) | One page: both scripts, *Ђурђевдан, Šećer, Džep*, a grey scale, a frame at the page's edge |
| 6 | Neo menu › *Printers*, *Printers › Test page (PCL)* | Neo DOS runs them |

Same as a list: 1) BOOTLOG printer; 2) PRINTERS; 3) PRINTERS ID; 4) PRINT TEST; 5) the page on a PCL printer, if you have one; 6) menu items.

## 4bn. One file back from a backup, Serbian command names, a bug report (17 December 2026, steps 363, 814, 813)

Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BACKUP USB0:` (a stick), then change one file of yours on DH0: | The backup file |
| 2 | `RESTORE USB0: ONLY <that file>` | *Only: ...*, one line *changed*, and the command with `ONLY` and the date to type |
| 3 | Type that command with the date | Only that one file comes back; the return ticket is written |
| 4 | `RESTORE USB0: PROGRAM talas` | Only Wave's settings (`envarc/talas...`) |
| 5 | `KOMANDE` | The table: Latin, Cyrillic, English (*KOPIRAJ КОПИРАЈ COPY*) |
| 6 | `KOPIRAJ BOOT:README U RAM:r.txt`, `ПРИКАЖИ RAM:r.txt`, `OBRISI RAM:r.txt SILOM` | Copied, shown, deleted, as COPY, TYPE, DELETE |
| 7 | `BUGREPORT Meni se zamrzne posle F1` (SR `PRIJAVI`), `TYPE RAM:bug-report.txt` | *The bug report is in RAM:bug-report.txt and DH0:bug-report.txt*; the file has the version, CPU, last stopped program and the end of BOOTLOG, none of your files |
| 8 | Help › *Report a bug…* | Neo DOS runs `BUGREPORT` |

Same as a list: 1) BACKUP; 2) RESTORE ONLY; 3) with the date; 4) RESTORE PROGRAM; 5) KOMANDE; 6) Serbian commands; 7) BUGREPORT; 8) menu item.

## 4bm. Prefs hubs and deep links, the soft shadow (17 December 2026, steps 789, 790, first part of 696)

Takes about 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `PREFS HUBS` (SR `PREFS CVORISTA`) | Eight hubs: Look, Sound, Network, Language and keyboard, Screen and power, Devices, User and profiles, Privacy and security |
| 2 | `PREFS look`, `PREFS izgled` | The Look hub's easy choices, and *More… PREFS look MORE* |
| 3 | `PREFS look MORE` | The advanced ones unfold in the same list |
| 4 | `PREFS look/goodbye`, `PREFS privacy/pin` | Only that setting (a deep link) |
| 5 | Look at a window on the Silver look, then `SETENV look ice` | Silver: a soft shadow that fades out; ICE: the hard square shadow; photo of both |

Same as a list: 1) PREFS HUBS; 2) a hub; 3) MORE; 4) deep links; 5) soft shadow.

## 4bl. The Neo test box on Windows, the program manual (17 December 2026, steps 811, 734)

On Windows 10 or 11, with QEMU for Windows installed (qemu.weilnetz.de). Takes about 15 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Unpack `neo-testbox.zip`, double-click `neo-testbox.bat` | A QEMU window, Neo's start menu, then the desk |
| 2 | In the window: `SETENV SAVE look srbija`, close QEMU, start again | The Srbija look stays (the 2 GB disk file keeps DH0:) |
| 3 | Open `guide/html-en/PROGRAMS.html` (or `PROGRAMS.sr.html`) | The manual of the desk and the basic programs, the same pages as F1 |

Same as a list: 1) the test box starts; 2) settings stay; 3) the program manual.

## 4bk. The clock from the network, time zone, ROUTE and TRACE, event scripts (17 December 2026, steps 250, 770)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). The LAN cable in (the Intel LAN of the WRX80). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ROUTE` | Your network (for example 192.168.1.0/24), *default* your router, DNS |
| 2 | `NSLOOKUP pool.ntp.org` | An address |
| 3 | `NTP` | *NTP: pool.ntp.org ... UTC* and how far the clock was off (*corrected*) |
| 4 | `TZ Europe/Belgrade`, `DATE` | The UTC line, then the local time with *CET* (in winter) |
| 5 | `TRACE 1.1.1.1` | Your router as hop 1, more hops (some may be `*`) |
| 6 | `ECHO echo Zdravo od starta >DH0:s/on-start`, `ECHO echo Laku noc >DH0:s/on-shutdown`, `EVENTS` | Both *has a script* |
| 7 | Restart Neo | *Event start (DH0:s/on-start)*, then *Zdravo od starta*; on shutting down *Laku noc* before goodbye |
| 8 | `ECHO echo Stik je tu >DH0:s/on-stick`, plug in a stick, `MOUNT USB0 USB0 1` (or as `MOUNT` shows) | After the mount, *Stik je tu* |
| 9 | `EVENTS OFF`, restart | No event lines; `EVENTS ON` brings them back |
| 10 | Neo › *Tools › Clock from the network (NTP)* and *Tools › Event scripts (EVENTS)* | Neo DOS runs `NTP` and `EVENTS` |

Same as a list: 1) ROUTE; 2) NSLOOKUP; 3) NTP; 4) TZ and DATE; 5) TRACE; 6) event scripts; 7) start and shutdown events; 8) stick event; 9) EVENTS OFF; 10) menu items.

## 4bj. ZIP archives, disk health, the Generalka line in VER (17 December 2026, steps 772, 763, 765)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). A ZIP made on Windows (right-click › *Send to › Compressed folder*, under 2 MB) on a stick helps. Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `DISKHEALTH` | Your NVMe model (on the WRX80 the disk Neo runs from), temperature, life used, hours, a verdict; photo please |
| 2 | `PACK DH0:s.zip DH0:s/`, `ZIP LIST DH0:s.zip` | *PACK: ... files*; the list with sizes and *stored* |
| 3 | Copy `DH0:s.zip` to a stick, open it on Windows | Windows opens it and shows the files |
| 4 | Your Windows ZIP: `ZIP LIST USB0:<file>.zip`, `UNPACK USB0:<file>.zip TO DH0:raspakovano/`, `DIR DH0:raspakovano/` | The members with *deflate*; each *CRC ok*; the files there |
| 5 | `ZIP TYPE USB0:<file>.zip <a .txt inside>` | The text on the screen |
| 6 | `VER` | The last line: *Release: new features (every fourth one is a Generalka, fixes only)* |
| 7 | Neo › *Tools › ZIP archives (ZIP)* and *Tools › Disk health (DISKHEALTH)* | Neo DOS runs `ZIP` and `DISKHEALTH` |

Same as a list: 1) DISKHEALTH; 2) PACK and LIST; 3) Windows opens Neo's ZIP; 4) a Windows ZIP unpacked; 5) ZIP TYPE; 6) VER; 7) menu items.

## 4bi. Old code pages, Prefs in other systems' words, file notes (17 December 2026, steps 248, 762, 764)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). An old text from Windows (Notepad *Save as* ANSI with Serbian letters, or an old .txt from the 1990s) on a stick helps. Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `CHARSETCONVERT LIST` | Eight sets: UTF-8, CP1250, CP1251, ISO-8859-2, ISO-8859-5, CP852, CP855, YUSCII |
| 2 | `ECHO Čačak Šabac >DH0:u.txt`, `CHARSETCONVERT UTF8 CP1250 DH0:u.txt DH0:w.txt`, `CHARSETCONVERT AUTO UTF8 DH0:w.txt` | *Converted ... 0 signs with no place*; *looks like CP1250*, then `Čačak Šabac` |
| 3 | Your old Windows text: `CHARSETCONVERT GUESS USB0:<file>.txt`, then `CHARSETCONVERT AUTO UTF8 USB0:<file>.txt DH0:novo.txt`, `TYPE DH0:novo.txt` | The right set (CP1250 for Latin, CP1251 for Cyrillic); the letters č ć š ž đ or Cyrillic right |
| 4 | `PREFS wallpaper`, `PREFS control panel sound`, `PREFS ease of access`, `PREFS bežična` | Each says which Neo word it means and shows the matching settings |
| 5 | `PREFS nešto što ne postoji` | *Nothing in Prefs or Advanced Prefs for ...* |
| 6 | `FILENOTE DH0:u.txt "moj prvi tekst"`, `DIR DH0:u#?` | Under u.txt: `: moj prvi tekst` |
| 7 | `FILENOTE FIND prvi`, `FILENOTE LIST`, `FILENOTE DH0:u.txt ""` | The note found; listed; *note taken away* |
| 8 | Neo › *Tools › File notes (FILENOTE)* and *Tools › Code pages (CHARSETCONVERT)* | Neo DOS runs `FILENOTE LIST` and `CHARSETCONVERT LIST` |

Same as a list: 1) the sets; 2) UTF-8 to CP1250 and back; 3) your old Windows text; 4) PREFS in other words; 5) nothing found; 6) FILENOTE and DIR; 7) FIND, LIST, remove; 8) menu items.

## 4bh. Scripts the AmigaDOS way: templates, your own assigns, IF blocks (17 December 2026, steps 245, 246, 247)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `COPY ?`, `ASSIGN ?`, `DISC ?` | One template line each, `COPY FROM/A,TO/A` |
| 2 | `DIR BOOT:[a-m]#?`, `DIR BOOT:[~a-m]#?` | Only names starting with a to m; then all the others |
| 3 | `MAKEDIR DH0:posao` (or `ECHO x >DH0:posao/x`), `ASSIGN POSAO: DH0:posao/`, `ASSIGN POSAO: RAM: ADD`, `ASSIGN` | At the end of the list *Your assigns*: `POSAO: DH0:posao/ + RAM:` |
| 4 | `ECHO zdravo >RAM:r.txt`, `TYPE POSAO:r.txt` | `zdravo` (found in the second place) |
| 5 | `ASSIGN SAVE`, restart Neo, `TYPE POSAO:x` | *1 assigns to ENVARC:assigns*; after the restart POSAO: still works |
| 6 | `ASSIGN C: DH0:` | *belongs to the system and does not change* |
| 7 | With `ECHO ... >>DH0:sk` make a script: `ask Dalje?`, `if warn`, `echo DA`, `else`, `echo NE`, `endif`; then `EXECUTE DH0:sk`, answer `d` | `DA`; run it again and answer `n`: `NE` |
| 8 | Add to it `skip kraj`, `echo preskočeno`, `lab kraj`, `failat 10`, `type nema`, `echo posle`; run it | No *preskočeno*; *nema: no such file*, then *the script stops after line ...*, no *posle* |
| 9 | `TYPE nema`, `IF FAIL ECHO palo`, `RC` | `palo`, then `RC 0` (ECHO succeeded) |
| 10 | Neo › *Tools › My assigns (ASSIGN)* | Neo DOS runs `ASSIGN` |

Same as a list: 1) templates; 2) [a-m] patterns; 3) ASSIGN ADD; 4) the second place; 5) SAVE survives a restart; 6) system names protected; 7) ASK and IF/ELSE; 8) SKIP, FAILAT; 9) IF FAIL and RC; 10) menu item.

## 4bg. Commands from MorphOS, freezing a program, neo: links (17 December 2026, steps 776, 769, 773)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `HASH BOOT:README`, `HASH BOOT:README CRC32` | A SHA256 line and a CRC32 line |
| 2 | `TIMEIT SYSCHECK` | SYSCHECK, then *TIMEIT: n.nn s* |
| 3 | `PATHPART BASE DH0:muzika/pesma.wav`, `PATHPART EXT DH0:muzika/pesma.wav` | `pesma`, then `wav` |
| 4 | `TEE RAM:ver.txt VER`, `TYPE RAM:ver.txt` | VER on the screen, then the same text from the file |
| 5 | `REQUESTSTRING "Kako se zoveš?" VAR=ime`, type your name, then `ECHO $ime` | `ime = <your name>`, then your name |
| 6 | `REQUESTCHOICE "Neo" "Kafa?" "da\|ne\|možda"`, type `2` | `choice = 2 (ne)` |
| 7 | `NEWER RAM:ver.txt BOOT:README`, `WAITFOR RAM:ver.txt`, `QUOTE a "b"` | *is newer than*; *is there*; `"a *"b*""` |
| 8 | `BATTERY`, `NETSTAT` | Honest: no battery read yet; your LAN line, *Connections: none open* |
| 9 | `RUN hello-window &`, `FREEZE hello-window`, `FREEZE`, `THAW hello-window` | *is paused*; the list shows it *paused*; *runs again* |
| 10 | `LINK PREFS zvuk`, then type `neo:prefs/zvuk`; `neo:dos/ver` | `neo:prefs/zvuk`; the sound settings; VER |
| 11 | Neo › *Freeze a program (FREEZE)* and *Tools › Make a link (LINK)* | Neo DOS runs `FREEZE` and `LINK` |

Same as a list: 1) HASH; 2) TIMEIT; 3) PATHPART; 4) TEE; 5) REQUESTSTRING; 6) REQUESTCHOICE; 7) NEWER, WAITFOR, QUOTE; 8) BATTERY, NETSTAT; 9) FREEZE and THAW; 10) neo: links; 11) menu items.

## 4bf. Disc images both ways, what a disc holds, About Voyager (17 December 2026, first parts of steps 869, 870, 876)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). A FAT32 or exFAT stick helps (step 526). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SAMPLES MAKE`, `DISC IMAGE DH0:samples/ TO DH0:semplovi.iso LABEL=Semplovi` | *Image made ... 13 files*, a SHA-256 line |
| 2 | `DISC INFO DH0:semplovi.iso`, `DISC LIST DH0:semplovi.iso` | *ISO 9660 (2048)*, label SEMPLOVI, Joliet, *A data disc*; the 13 files with real names |
| 3 | `COPY DH0:semplovi.iso USB0:`, open it on Windows (double click) | Windows mounts it and shows the 13 WAV files |
| 4 | Put any ISO from Windows on the stick (a Linux ISO, the Neo ISO itself), `DISC INFO USB0:<file>.iso` | Its format, label and size |
| 5 | `DISC CHECK USB0:<file>.iso <its SHA-256 from the web page>` | *The sum MATCHES* (big images show 10 % steps) |
| 6 | If you have a DVD-Video ISO of your own (camera, home video): `DISC INFO USB0:<dvd>.iso` | *DVD-Video: N titles, most chapters: M* |
| 7 | A small BIN/CUE (under 4 MB): `DISC CONVERT USB0:<x>.cue TO DH0:x.iso` | *Converted ... sectors of 2048 bytes* |
| 8 | `DISC BURN`, `DISC PLAY` | Honest messages: what burning and playback wait for, no keys |
| 9 | `VOYAGER` and `PUTNIK BALL`; Help › *About Voyager (Putnik)* | The platinum ball in letters, *In memory of Oliver Wagner. With thanks to David Gerber.* |
| 10 | Neo › *Disc images (DISC)* | Neo DOS runs `DISC` |

Same as a list: 1) DISC IMAGE; 2) INFO and LIST; 3) Windows opens it; 4) INFO of your ISO; 5) CHECK with the sum; 6) DVD-Video titles; 7) CONVERT a BIN; 8) honest BURN and PLAY; 9) Voyager; 10) menu item.

## 4be. Wave: markers, live preview, many files at once (17 December 2026, step 867, second part)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Speakers on (on the WRX80 the sound may say *no codec*: then only the text counts). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RITAM TEMPO=90 BARS=4`, `TALAS REGION verse 0 3s`, `TALAS REGION chorus 3s 6s`, `TALAS MARK drop 4500`, `TALAS MARKS` | Three lines: verse, drop, chorus with their times |
| 2 | `TALAS PLAY chorus` | Only the chorus part plays |
| 3 | `TALAS TRY ECHO 300 60 AT verse` | *Preview, nothing changed*, the verse with echo, the peak after it |
| 4 | `TALAS BYPASS`, then `TALAS APPLY` | The same part without echo; then *Applying to the whole sound* |
| 5 | `TALAS SAVE DH0:pesma.wav`, `TALAS OPEN DH0:pesma.wav`, `TALAS MARKS` | *3 markers and regions*, the same list |
| 6 | `TALAS SPLIT DH0:delovi/`, `DIR DH0:delovi/` | verse.wav and chorus.wav |
| 7 | `SAMPLES MAKE`, `TALAS BATCH DH0:samples/*.wav NORMALIZE` | A bar `[####....] n/12` per file, then *12 done* |
| 8 | Copy `DH0:pesma.wav` to a stick and open it in Audacity on Windows | The markers and the regions are there as labels |
| 9 | View › Gramophone › *Markers and regions (Wave)* | Neo DOS runs `TALAS MARKS` |

Same as a list: 1) regions and marker; 2) play a region; 3) TRY; 4) BYPASS, APPLY; 5) saved with markers; 6) SPLIT; 7) BATCH; 8) Audacity reads them; 9) menu item.

## 4bd. A phone as the ARM tester; speed profiles for the creative programs (17 December 2026, steps 873 and 845)

Part A on the PC (installed Neo, updated with the new `neo-update.tar`). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Part B on an Android phone (for example Nothing Phone 2a or Redmi Turbo 5 Max). Takes about 15 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | PC: `BENCH APPS` | *This PC: ... MiB RAM, 24 cores, GPU class ...: profile Strong* (Threadripper with 64 GB), settings for NeoPhoto, Inkscape and NeoFilm |
| 2 | PC: `BENCH APPS SAVE`, then `GETENV appspeed` | *strong* |
| 3 | Phone: install Termux from F-Droid, `pkg install qemu-system-aarch64-headless unzip` | Installed |
| 4 | Phone: unzip the NBPOS-ARM zip from Download, `sh start-neo-arm.sh` | Sums checked, `BOOT:>` after a few seconds |
| 5 | Phone: `VER`, `HELP`, `BENCH`, `ENDCLI` | Answers; Neo ends |
| 6 | Phone: `cat neo-arm-report.txt \| head` | The phone model and Android version at the top, then the session |

Win key: a phone in QEMU has no PC keyboard, so Win key shortcuts are tested on the PC only.

Same as a list: 1) BENCH APPS; 2) BENCH APPS SAVE; 3) Termux and QEMU; 4) start on the phone; 5) VER, HELP, BENCH; 6) the report file.

## 4bc. Wave, Ritam 8, Kiselina 3 and the samples (17 December 2026, steps 867, 871 and 872)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Speakers or headphones on the rear green jack (on the WRX80 the Realtek is on USB, so HD Audio may say *no codec*: then only the text items count). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RITAM PLAY` | A basic beat, two bars at 120 BPM: kick, snare, hat |
| 2 | `RITAM TEMPO=90 kick=X.....x...x..... snare=....X.......X... hat=x.x.x.x.x.x.x.xx PLAY` | A rap beat |
| 3 | `KISELINA PLAY` | A squelchy bass line (accents and glides) |
| 4 | `TALAS VIEW`, `TALAS FADE OUT 500 S`, `TALAS PLAY` | The wave in text; the end fades softly |
| 5 | `TALAS UNDO`, `TALAS SAVE DH0:bas.wav` | One step back; file saved |
| 6 | `SAMPLES MAKE`, `DIR SAMPLES:` | 12 WAV files and CREDITS.txt |
| 7 | `SAMPLES dub-sirena`, `TALAS ECHO 300 50`, `TALAS PLAY` | The siren with an echo |
| 8 | Copy a WAV from Windows to a stick, `TALAS OPEN USB0:<file>.wav`, `TALAS PLAY 0 5s` | Five seconds of your file (stereo becomes mono) |
| 9 | View › Gramophone › *Edit sound (Wave)* and *Ritam 8* | Neo DOS runs `TALAS`, then `RITAM PLAY` |

Same as a list: 1) RITAM PLAY; 2) rap beat; 3) KISELINA PLAY; 4) view and fade; 5) undo and save; 6) SAMPLES MAKE; 7) siren with echo; 8) your WAV; 9) menu items.

## 4bb. Neo BASIC, guide catalogs and what to install (17 December 2026, steps 865, 866 and 878)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BASIC FOR I=1 TO 5: PRINT I;" ";: NEXT: PRINT` | *1 2 3 4 5* |
| 2 | `BASIC DOS "VER"` | Neo DOS's version line |
| 3 | Neo › *Tools › Neo BASIC* | Neo DOS shows how to use BASIC |
| 4 | `WIZARD CATALOG sound` | Three files in DH0:catalogs/ |
| 5 | `LOCALE CATALOG sound.sr-Cyrl title`, then `TYPE DH0:catalogs/sound.en.catalog` | *title: Звук*; the English texts of the sound guide |
| 6 | `INSTALL GROUPS`, `INSTALL GROUPS music,games`, then `INSTALL PLAN` | Eight groups; your choice with its size; the plan shows *Program groups* |
| 7 | Neo › *What to install (groups)* | Neo DOS runs `INSTALL GROUPS` |

Same as a list: 1) BASIC loop; 2) DOS inside BASIC; 3) menu item; 4) WIZARD CATALOG; 5) catalogs read; 6) INSTALL GROUPS and plan; 7) menu item.

## 4ba. Looks, language and program actions as libraries (17 December 2026, steps 862 to 864)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 5 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `LOOK`, then `LOOK srbija` | Eight looks, *<- now* by yours; Ja volim Srbiju with its colours, *Dijana (opanci)*, the spit bar, wood sounds |
| 2 | Win+L through every look | Every look looks exactly as before (the colours moved into neo-look.library); photo of two looks |
| 3 | `LOCALE` | Today in Serbian Latin, Cyrillic and English with the day of the week |
| 4 | `LOCALE PLURAL 21`, `LOCALE PLURAL 14`, `LOCALE CASES Traka` | *21 fajl*, *14 fajlova*; Traka, Trake, Traci, Traku... |
| 5 | `LUX`, then `LUX desk effects calm` | 14 actions; *LUX desk effects: EFFECTS calm* and the effects change |
| 6 | View › *Language and dates*; Neo › *Tools › Program actions* | Neo DOS runs `LOCALE`, then `LUX` |

Same as a list: 1) LOOK; 2) all looks the same as before (photo); 3) LOCALE; 4) plurals and cases; 5) LUX; 6) the two menu items.

## 4az. Invisible guide, resume and undo, a guide from what you did (17 December 2026, steps 856 to 858)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `WIZARD language` | Both questions *(already known)* (your language and keyboard are saved); only the plan |
| 2 | `WIZARD language ALL` | Both questions asked again |
| 3 | `WIZARD look`, answer `roots`, the rest Enter; then `WIZARD UNDO` | The desk turns Roots, then back to the look you had |
| 4 | `WIZARD zvuk`, answer the profile, then `x`; restart the PC; `WIZARD` then `WIZARD RESUME` | *A stopped guide waits*; RESUME starts at the next question |
| 5 | `SETENV SAVE effects full`, `GOODBYE OFF`, then `WIZARD MAKE FROM=HISTORY AS=moj`, `WIZARD moj PRETEND` | *Guide made: DH0:guides/moj.guide*; the plan has both lines |
| 6 | `WIZARD zvuk` on the WRX80 | *Sound card* is *(already known)* only where HD Audio has a codec; on the WRX80 it is asked (its sound is on USB, step 689) |

Same as a list: 1) known answers not asked; 2) ALL; 3) UNDO; 4) RESUME after a restart; 5) MAKE from HISTORY; 6) sound card known or not.

## 4ay. Guide as a script, answers in advance, templates, devices (17 December 2026, steps 855, 859, 860)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `WIZARD ?` | The template `NAME,LEVEL/K,PRETEND=PROBA=TRY/S,...` |
| 2 | `WIZARD look SCRIPT SAVE=DH0:look.answers`, answer the questions | The plan, *As a Neo DOS script* with SETENV, EFFECTS and GOODBYE, *Answers saved*; the look changes |
| 3 | `WIZARD look ANSWERS=DH0:look.answers` | No questions; the same look again |
| 4 | `DIR DH0: #?.answers` | `look.answers` |
| 5 | `HW` | On the WRX80: the Arc B580 under Graphics, the LAN under Network, NVMe and SATA under Storage, the USB devices; photo |
| 6 | `HW WATCH 20`, plug in a USB stick, pull it out | `+ USB port …` then `- USB port …`, *2 changes* |
| 7 | `HW SENSORS` | The Threadripper's temperature |
| 8 | `HW foo`, `WIZARD look LEVEL` | The same kind of error, with its number |
| 9 | Menu bar › Neo › *Devices (HW)* | Neo DOS runs `HW` |

Same as a list: 1) WIZARD ?; 2) SCRIPT and SAVE; 3) ANSWERS with no questions; 4) DIR #?; 5) HW (photo); 6) HW WATCH with a stick; 7) HW SENSORS; 8) errors; 9) Neo › Devices.

## 4ax. Neo Guide: guides, three levels, dry run (17 December 2026, steps 852 to 854)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Menu bar › Neo › *Tools › Guides…* | Neo DOS runs `WIZARD`: language, look, sound, install, and the level |
| 2 | `VODIC zvuk PRETEND`; Enter, `9`, `2`, `<`, `1`, `no` | `9` is refused, `<` goes back a question, then *The plan:* and *A dry run (PRETEND): nothing was changed.* |
| 3 | `WIZARD look LEVEL=ESSENTIAL`, answer `roots` | Only the look is asked; the desk turns Roots, effects calm, goodbye screens on |
| 4 | `WIZARD language LEVEL=EXPERT`, answer `lang=sr kbd=sr` | One page of two questions; Neo DOS in Serbian, the Serbian keyboard |
| 5 | `WIZARD LEVEL EXPERT`, restart, `WIZARD LEVEL` | *Expert* is kept |
| 6 | `PREFS FIND vodic` | *Guides (Guide me) and their level* |

Same as a list: 1) Tools › Guides…; 2) sound guide dry run with a wrong answer and Back; 3) look at Ask only what matters; 4) language at Expert; 5) level kept; 6) PREFS FIND.

## 4aw. Sound cards, goodbye screens and LIBSTAT (17 December 2026, steps 868, 875, 861)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `SOUND CARDS` in Neo DOS | Every card numbered: on the WRX80 the board's HD Audio with *no codec*, the Arc B580's HDMI and DisplayPort sound, and *USB sound (USB Audio Class)* (the ALC1220-VB) with *step 689*; photo |
| 2 | `SOUND WHY` | The checks in order; on the WRX80: *no codec behind it* and *This board's sound is on USB ... step 689*; photo |
| 3 | On a PC whose sound works (or later on the WRX80): `SOUND TEST LEFT`, then `SOUND TEST RIGHT` | The chime from the left speaker only, then the right only |
| 4 | Menu bar › Neo › *Sound cards* | Neo DOS comes to the front and runs `SOUND CARDS` |
| 5 | `GOODBYE TEST` | For two seconds: Dijana curled up and *Dijani je žao što odlaziš · Dijana is sad to see you go*; then the desk again; photo |
| 6 | `GOODBYE TEST NIGHT` | The same with *Laku noć · Good night* |
| 7 | Neo menu › *Shut down* (Laku noć) | The goodbye screen for two seconds, then the PC switches off; on the next try press a key while it shows: it goes at once |
| 8 | `GOODBYE OFF`, shut down, start again, `GOODBYE ON` | No goodbye screen while it is off |
| 9 | `LIBSTAT`, then `LIBSTAT neo-gfx` | The table of libraries (neo-rt, neo-gfx, neo-keys, neo-ring), *Shared 0 KB*, what sharing would save, and the planned ones; then the programs that carry neo-gfx |
| 10 | `PREFS FIND karte`, `PREFS FIND rastanak`, `PREFS FIND biblioteke` | *Sound cards*, *Goodbye screens*, *Libraries* |

Same as a list: 1) SOUND CARDS (photo); 2) SOUND WHY (photo); 3) left and right where sound works; 4) Neo › Sound cards; 5) GOODBYE TEST (photo); 6) GOODBYE TEST NIGHT; 7) Shut down shows it, a key skips it; 8) GOODBYE OFF and ON; 9) LIBSTAT; 10) PREFS FIND finds all three.

## 4av. The start menu in the Neo look (16 December 2026, step 806)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Switch the PC on (Neo first) and wait | The start menu in the Neo look: night-blue screen, Dijana's logo, *Neo Boing Platinum OS*, a rounded panel with the entries in English and Serbian, a blue bar on the first one with a red dot, a bar under the panel that empties, *Starts in N s · Kreće za N s*; after 10 s Neo starts; photo |
| 2 | Restart, press **Down** twice, then **Up** once | The blue bar follows; *Count stopped · Odbrojavanje stalo* |
| 3 | Press **K** | The classic text menu of 4at, on the same entry; photo |
| 4 | Restart and wait | The classic menu again (the choice is kept) |
| 5 | Press **C** | The Neo look again; press **Enter** on the first entry, Neo starts |
| 6 | In Neo: menu bar › Neo › *Start menu look (Neo / classic)* | Neo DOS: *Start menu: classic ...* and *It shows at the next start.* |
| 7 | Menu bar › Neo › *Restart the PC (through the BIOS)* | The classic menu shows; press **C** to go back to the Neo look |
| 8 | In Neo DOS: `DUALBOOT MENU` | *Start menu: Neo look ...* |
| 9 | On the Neo look, is anything cut off or blurry at 1920 x 1080? | Note it with a photo |

Same as a list: 1) the Neo look and the count bar (photo); 2) Down and Up move the bar, the count stops; 3) K gives the classic menu (photo); 4) the classic menu is kept after a restart; 5) C brings the Neo look back; 6) the Neo menu item switches the look; 7) the next start shows the classic menu; 8) `DUALBOOT MENU` says the look; 9) nothing cut off at 1920 x 1080.

## 4au. Words for the translation: your decision (16 December 2026, step 758)

Nine Serbian words from [TRANSLATION-REVIEW.md](TRANSLATION-REVIEW.md) that wait for your decision. Nothing has been changed: look at the word in Neo and write in the Result column what stays or what it should be. Works on any ISO from S-165 on, with language `sr`. Takes about 10 minutes. The shortcuts are already decided (16 December 2026): Win+L stays for looks, the screen lock is Win+Shift+L.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `RESET` in Neo DOS (the question with buttons) | The shut-down button says *Laku noć* (Good night). Decide: keep the playful *Laku noć*, or *Isključi* (Shut down) as everywhere else? |
| 2 | First steps, the restart page, then `ACCESS KEYS` | Shift+Alt+Alt is *meki reset* (soft reset) in the tour and *topli restart* (warm restart) in ACCESS KEYS. Decide one name (proposal: *topli restart*) |
| 3 | Neo menu › First steps, `TOUR` in Neo DOS, `PREFS FIND tura` | The same tour is called *Prvi koraci*, *Obilazak* and *tura*. Decide one word (proposal: *Prvi koraci* everywhere, *tutorijal* only as a search word) |
| 4 | `CRASH`, then look at the Grim Reaper window buttons | The button says *Sačuvaj* (Save; EN *Save report*); *Sačuvaj izveštaj* does not fit the button. Decide: keep *Sačuvaj*? |
| 5 | `GFX PROFILE` | A choice that is not available says *sivo* (grey). Decide: *nedostupno* (unavailable), or keep *sivo*? |
| 6 | `TOUCH RAM:proba` | The line says *Datum osvežen: RAM:proba* (Date refreshed). Decide: fine, or *Dodirnuto* (Touched)? |
| 7 | Click Dijana on the desk | The bubble says *Vau!*. Decide: keep *Vau!*, or the Serbian bark *Av!*? |
| 8 | `INSTALL CHECK` (easiest from a stick, with no Neo entry in the firmware) | The line *Neo nije bio u spisku firmvera.* (Neo was not in the firmware's list). Decide: keep it, or *Neo nije u spisku firmvera.* (Neo is not in the list)? |
| 9 | `RESTORE USB0: DO <date>` (Time Traveller, as 4aq item 12) | The line *Povratna karta: ...* (Return ticket). Decide: the joke stays, or *zapis za vraćanje* (restore record)? |

Same as a list: 1) Laku noć or Isključi; 2) meki reset or topli restart; 3) Prvi koraci, Obilazak, tura or tutorijal; 4) Sačuvaj on the Grim Reaper; 5) sivo or nedostupno; 6) Datum osvežen or Dodirnuto; 7) Vau or Av; 8) nije bio or nije u spisku firmvera; 9) Povratna karta or zapis za vraćanje.

## 4at. The start menu like GRUB, and no Windows in the Neo menu (16 December 2026, step 757)

Start the **installed** Neo, updated with the new `neo-update.tar` (Neo menu › *Update Neo from a flash stick*). **Write down the BitLocker recovery key first** (Windows started through Neo's start menu can ask for it). Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Switch the PC on (Neo first) and wait | The start menu: a frame with the entries, the first one in reverse colours (light bar), *"Neo Boing Platinum OS" starts in 10 s.* counting down; after 10 s Neo starts by itself; photo |
| 2 | Restart, press **Down** once | The bar moves to *Neo, text only*; the line says *Count stopped: choose with ↑ ↓ and press Enter.* and nothing starts by itself |
| 3 | **Up**, **Down**, **Home**, **End** a few times, then **Enter** on the first entry | The bar follows the keys (Up from the top goes to the bottom); Enter starts the entry under the bar |
| 4 | Restart, press **2** | Neo text only starts at once (the number keys still work) |
| 5 | Restart, choose *Windows (on this PC's disk)* with the arrows and Enter | Windows starts (BitLocker may ask for its key once) |
| 6 | Restart, choose *UEFI firmware settings (BIOS)* | The PC restarts straight into the ASRock UEFI setup; leave it with *Exit without saving* |
| 7 | In Neo: menu bar › Neo | There is **no** *Restart into Windows* any more; in its place *Restart the PC (through the BIOS)* |
| 8 | Click *Restart the PC (through the BIOS)* | Neo DOS runs `RESTART FULL`: the PC goes through the BIOS (no warm jump into Neo) and stops at the start menu of task 1 |

Same as a list: 1) the start menu with a bar and a 10 s count (photo); 2) Down stops the count; 3) Up, Down, Home, End, Enter; 4) the key 2 still starts text only; 5) Windows from the menu; 6) the firmware's setup from the menu; 7) no *Restart into Windows* in the Neo menu; 8) *Restart the PC* goes through the BIOS to the start menu.

## 4as. The state save, the three-finger salute held 2 seconds, Prefs, the tester's desk (12 December 2026, steps 697, 698, 699, 691)

Start the **installed** Neo, updated with `neo-update.tar` (S-165) by item 13 first (Neo menu › *Update Neo from a flash stick*). The state is written to the Neo partition (`DH0:state/`). Write down the BitLocker recovery key first. Takes about 20 minutes. The same list is in Neo: `TESTER TASKS`, and `TESTER PASS <n>`, `TESTER EXPORT` write your marks as Markdown.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Press Ctrl+Alt+Del briefly and let go | Nothing happens; BOOTLOG salute says "let go too soon" |
| 2 | Hold Ctrl+Alt+Del for 2 to 3 seconds, then let go | "State saved to DH0:state/...", then the warm restart; after the start "Picking up where you left off (restart...)" |
| 3 | Hold Shift + left Alt + right Alt for 2 seconds | The same as task 2 |
| 4 | SET probe yes, CD RAM:, then Neo menu › Restart Neo | After the restart SET shows probe = yes and the prompt is on RAM: |
| 5 | STATE | Automatic snapshot every 5 minutes, the snapshots in DH0:state/ |
| 6 | STATE AUTO 1, wait 2 minutes, switch the power off with the button, then on | "Picking up where you left off (automatic snapshot...)" and "After a power cut" |
| 7 | Neo menu › Shut down, then switch on | A clean start: no "Picking up where you left off" line |
| 8 | Left Shift + right Shift + Esc | Hard reset at once, nothing saved (the bail-out) |
| 9 | Neo menu › Prefs | Neo DOS shows PREFS: look, sound, network, language, effects, accessibility, start |
| 10 | PREFS ADVANCED, then PREFS FIND sound | Advanced Prefs with the hard reset (RESTART FULL) and RAD: as an experiment; the search finds Sound |
| 11 | TESTER, TESTER TASKS, TESTER PASS 1, TESTER EXPORT | The list of these tasks; the file tester-results.md on the stick (USB0:) or DH0: |
| 12 | TESTER REPORT a test report | The file neo-bug-report.md with the end of the boot log |
| 13 | INSTALL UPDATE FLASH (Neo menu › Update Neo from a flash stick) | The installed Neo gets S-165 without losing your files |

Same as a list: 1) short Ctrl+Alt+Del does nothing; 2) Ctrl+Alt+Del held: state saved, warm restart, picking up (photo); 3) Shift+Alt+Alt held; 4) SET and CD come back after Restart; 5) STATE; 6) power cut: back to the last snapshot (photo); 7) Shut down: clean start; 8) Shift+Shift+Esc at once; 9) Neo menu › Prefs; 10) PREFS ADVANCED, PREFS FIND; 11) TESTER, EXPORT; 12) TESTER REPORT; 13) INSTALL UPDATE FLASH.

## 4ar. Fixes from the S-163 test, and the update from the Neo menu (12 December 2026)

**Item 1 writes to your disk** (only `\EFI\neo\`). Write down the BitLocker recovery key first. Takes about 10 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Copy `neo-update.tar` (S-164) to a FAT32 stick. Start the **installed** Neo (no stick to start from), plug the stick in, then Neo menu › *Update Neo from a flash stick* | *Update file USB0:neo-update.tar: ... every file matches its SHA-256*, the changed files *updated*, *Neo on nvme is updated*; restart: About shows the new build; photo |
| 2 | `SETENV look ice`, then `HELP` (the looks line) | **Win+L**, never Win+L; no *Win key* / *Win taster* anywhere |
| 3 | `ACCESS CAPTIONS ON` | `Saved access="... captions" to ENVARC:` (the value in quotes) |
| 4 | Look *Ja volim Srbiju* | the Bar's buttons in Cyrillic: **Нео**, **Нео ДОС**; photo |
| 5 | Installed Neo started from the disk: `SETENV SAVE boja plava` | no note that DH0: is in memory |

Same as a list: 1) Neo menu › Update Neo from a flash stick (photo); 2) Win+L in HELP; 3) access value in quotes; 4) Cyrillic Bar on Ja volim Srbiju (photo); 5) no in-memory note when started from the disk.

## 4aq. Update in place, SATA disks, a whole empty disk, Neo kept first, setting versions, Time Traveller, captions, window buttons (11 December 2026, steps 684 to 688, 277, 278, 361, 362, 159)

**Items 1 to 4 write to your disk** (only `\EFI\neo\`, after Neo was installed with 4ap). Before you start: **write down the BitLocker recovery key**. Takes about 25 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | With Neo installed from S-162 (4ap): start **this** ISO (or the Secure Boot image) from the stick, `INSTALL CHECK` | the files *differ from this system* (an older Neo is installed) |
| 2 | `INSTALL UPDATE NVMe` | one line per file *updated*, *Read back: every updated file's SHA-256 matches*, *Neo on NVMe is updated ... Your files on DH0: and the partitions were not touched*; photo |
| 3 | Take the stick out, restart | the installed Neo starts, now this version (`VERSION`, About); your `DH0:proba.txt` from 4ap is still there |
| 4 | From now on, for every new ISO: steps 1 to 3 again, no new installation | the same |
| 5 | `HWCHECK` | the two SATA controllers (cf:00.0, d0:00.0) are *[OK] SATA (AHCI): Fortress driver* |
| 6 | `BOOTLOG sata`, then `MOUNT` | *SATA0: port N, "<model>", ... read only* for each SATA disk; their partitions listed; photo |
| 7 | `MOUNT USB0 SATA0 1` (a partition with FAT, exFAT or NTFS), `DIR USB0:` | its files; nothing is written |
| 8 | `DUALBOOT KEEP ON`, restart twice | *Neo is first in the firmware's list*; Neo starts by itself both times |
| 9 | `SETENV SAVE boja plava`, `SETENV SAVE boja crvena`, `ENVARC VERSIONS boja`, `ENVARC RESTORE boja 1`, `GETENV boja` | version 1 *plava*; then *plava* is back |
| 10 | `BACKUP USB0:` with a stick in (or `BACKUP RAM:`) | *Backup: USB0:neo-....timetrip (N files, ... KiB)* |
| 11 | `ECHO drugo > DH0:proba.txt`, `RESTORE USB0:` | *changed proba.txt*; *Nothing was written. To bring it back, type the backup's date too: ... DO YYYY-MM-DD* |
| 12 | `RESTORE USB0: DO <that date>`, `TYPE DH0:proba.txt` | *Brought back ... Return ticket: RESTORE DH0:return.timetrip DO ...*; the old text again |
| 13 | `ACCESS CAPTIONS ON`, `SOUND FRULA` | a note on the desk *Sound: the frula*, as well as the sound |
| 14 | Any window: the three boxes at the top right | from the left **minimize, maximize, close**; maximize fills the desk (no black screen), a second click puts it back; Win+F still makes a screen of its own |
| 15 | `THEME SHOW` with Roots on | *the Neo Silver template as JSON (the look on now: roots)* |
| 16 | Neo menu, in both languages (SR · EN) | every item whole, none cut off; *Restart Neo* (quick, warm) and *Restart the computer* (through the BIOS) |
| 17 | Neo is first from S-162: start Neo (it starts by itself), `DUALBOOT FIRST WINDOWS`, restart | **Windows starts by itself again**, as before Neo; Neo now from the firmware's boot menu (F11) › *Neo Boing Platinum OS* |
| 18 | Start Neo with F11 › *Neo Boing Platinum OS* | a clean screen (no board logo under it), the menu 1 to 4, **a count from 10 s** you can see; any key stops it; Enter starts the desk; 4 starts Windows |
| 19 | `SOUND` | if the board's sound is on USB (ASRock WRX80 Creator: Realtek ALC1220-VB): *this PC's sound chip is on USB (....:...., USB Audio Class)*; photo. `BOOTLOG usb`: a line *USB sound (USB Audio Class, not driven yet: step 689)* |
| 20 | Copy `neo-update.tar` (beside the ISO) to a FAT32 stick. Start the **installed** Neo (no ISO), plug the stick in, `MOUNT`, then `INSTALL UPDATE NVME FROM USB0:neo-update.tar` | *Update file USB0:neo-update.tar: ... every file matches its SHA-256*, then *already this version* (after item 2) or the files *updated*; photo. From now on this is enough for every new version |

Same as a list: 1) start the new ISO, INSTALL CHECK; 2) INSTALL UPDATE NVMe (photo); 3) restart: new version, files kept; 4) every new ISO the same; 5) HWCHECK SATA; 6) BOOTLOG sata, MOUNT (photo); 7) MOUNT USB0 SATA0 1; 8) DUALBOOT KEEP ON; 9) ENVARC VERSIONS and RESTORE; 10) BACKUP; 11) RESTORE preview; 12) RESTORE DO; 13) ACCESS CAPTIONS; 14) window buttons; 15) THEME SHOW; 16) menus whole, the new Restart names; 17) DUALBOOT FIRST WINDOWS: Windows starts by itself; 18) F11 › Neo: clean menu, 10 s count; 19) SOUND names the USB sound chip; 20) INSTALL UPDATE NVME FROM USB0:neo-update.tar from the installed Neo.

## 4ap. The Installer writes: Neo on your disk beside Windows, the UEFI entry, start from the disk, undo (11 December 2026, steps 674 to 683)

**This list writes to your NVMe disk** (only items 6 and later, and only after you type the disk's name). Before you start: in Windows, make a backup you trust, and if BitLocker is on (`manage-bde -status` in an administrator window, or Settings › Privacy & security › Device encryption) **write down the BitLocker recovery key** or suspend BitLocker for one restart (`manage-bde -protectors -disable C: -RebootCount 3`). Starting Windows through another loader can make BitLocker ask for its key once. Make room first: Windows Disk Management › C: › *Shrink Volume* by 64 GB (16 GB at least). Takes about 30 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | Start from the stick: the ISO with Secure Boot **off**, or the Secure Boot image (`...-secureboot.img`) with Secure Boot **on** and the key enrolled | the desk as always |
| 2 | `PART` | your disk's bar with the free space you made (*free, from ...*); photo |
| 3 | `INSTALL PLAN` | *Make "Neo" ... in the free space of disk NVMe*, *Copy Neo's boot files ... \EFI\neo\*, *Add a UEFI boot entry*, *Add Neo to the Windows boot menu*; photo |
| 4 | `INSTALL DO` (without the disk's name) | *Nothing was written. To have the Installer do this, type the disk's name: INSTALL DO NVMe* |
| 5 | `INSTALL CHECK` | *Neo is not installed on this PC's disks*, and the UEFI line |
| 6 | `INSTALL DO NVMe` | six lines with a bar, 1/6 to 6/6: old tables kept, boot files in \EFI\neo\, the Neo partition, *Partition N "Neo" in both copies of the GPT*, *Read back: ... match*, *UEFI entry Boot#### ... first in the order*; then *Neo is installed*; **photo please**. Any line *The Installer did nothing: ...*: photo, and nothing was written |
| 7 | `INSTALL CHECK`, then `DUALBOOT LIST` (or Neo › *Installed Neo (check)*, *UEFI boot list*) | the Neo partition *a Neo disk*, the files *same as this system*, *neo.cfg: neo.root=...*; the firmware's list with *Neo Boing Platinum OS* at place 1 and *Windows Boot Manager* below; photo |
| 8 | Take the stick out, restart | the firmware starts **Neo from the disk**: *Neo loader: starting the installed Neo*, a menu 1 to 4 (4 = Windows) for 3 seconds, then the desk; tell me if the firmware goes straight to Windows |
| 9 | `BOOTLOG partition`, `INSTALL CHECK` | *DH0: is the Neo partition (partition N of the NVMe disk, ... MiB)*; *DH0: is on it now* |
| 10 | `ECHO zdravo > DH0:proba.txt`, restart, `TYPE DH0:proba.txt` | *zdravo*: Neo keeps your files on its own partition now |
| 11 | Restart; in the loader's menu press **4** | Windows starts (BitLocker may ask for its key once, see above) |
| 12 | In Windows as administrator: `mountvol S: /S`, then `S:\EFI\neo\neo-dual-boot.cmd` | Secure Boot off: *Neo is in the Windows boot menu*; on: *Neo is in the firmware boot list*. **Not yet tested on Windows 10 or 11: photo of every line please.** `neo-dual-boot.cmd remove` takes it back |
| 13 | Back in Neo: `DUALBOOT WINDOWS` in Neo DOS (since step 757 no longer in the Neo menu; Windows is an entry of the start menu) | *Next start, once: Windows*; the PC restarts into Windows once, then Neo is first again |
| 14 | `DUALBOOT FIRST WINDOWS`, restart; then from the stick or F11 `DUALBOOT FIRST NEO` | Windows starts by itself; then Neo again (use Windows first if BitLocker keeps asking) |
| 15 | `INSTALL UNDO NVMe` from the installed Neo | *Neo is running from this partition now: start Neo from the stick to take it away* |
| 16 | Only if you want Neo gone: start from the stick, `INSTALL UNDO NVMe`, then `PART` | *\EFI\neo\ removed*, *Partition N "Neo" ... removed from both tables*, *UEFI entry ... removed*; PART shows the free space again; Windows starts as before |

Same as a list: 1) start from the stick; 2) PART (photo); 3) INSTALL PLAN (photo); 4) INSTALL DO without a name; 5) INSTALL CHECK; 6) INSTALL DO NVMe (photo); 7) INSTALL CHECK, DUALBOOT LIST (photo); 8) restart without the stick: Neo from the disk; 9) BOOTLOG partition, INSTALL CHECK; 10) a file on DH0: survives a restart; 11) loader menu 4 starts Windows; 12) neo-dual-boot.cmd in Windows (photo of every line); 13) DUALBOOT WINDOWS; 14) DUALBOOT FIRST WINDOWS and NEO; 15) INSTALL UNDO refuses from the disk; 16) optional: INSTALL UNDO from the stick.

## 4ao. This computer, drivers, partitions, the install plan, dual boot with Windows and Linux, accessibility (11 December 2026, steps 229 to 232, 673, 150 to 154)

No stick needed (one helps for items 9 and 10). **Nothing in this list writes to your NVMe disk**: PART, INSTALL PLAN and DUALBOOT only read. Takes about 15 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `HWCHECK` (or menu bar › Neo › *This computer*) | every PCI device with *[OK]*, *[??]* or *[NE]*: the Arc B580 *[??]* (screen from the boot loader), NVMe *[OK]*, USB *[OK]*, Intel LAN *[OK]*, SATA *[??]*; the last line counts them; **photo please** |
| 2 | `DRIVERS`, then `DRIVERS SAVE` | for each *[??]*: what it needs, *based on*, *licence*, *source*, *size*; nothing is downloaded; *The list is in dh0:neo-hardware.txt* |
| 3 | `PART` (or Neo › *Partitions*) | your NVMe disk as a bar (E EFI, M MSR, W Windows, R recovery, . free) and one line per partition with its size; free space, if any; **photo please** |
| 4 | `INSTALL PLAN` | either a numbered plan (*Make "Neo" ... in the free space*, *Copy Neo's boot files ... \EFI\neo\*, *Add a UEFI boot entry*, *Add Neo to the Windows boot menu*, *Windows stays as it is*) or, with no free space, *Neo never shrinks the Windows partition by itself* and how to shrink C: in Windows; photo |
| 5 | `INSTALL PLAN WHOLE`, then `INSTALL DO` | it asks for the disk's name; *INSTALL DO* says the Installer does not write yet (**do not** type `INSTALL PLAN WHOLE NVMe` expecting anything to happen: it only prints a plan, but read it calmly) |
| 6 | `DUALBOOT` (or Neo › *Windows and Linux beside Neo*) | *NVMe partition EFI 1: Windows Boot Manager*, any Linux it finds, then the three ways to start Neo without F11; photo |
| 7 | Restart; in the GRUB menu (1 second, press an arrow key to stop it) | new entries at the bottom: **Windows (on this PC's disk)** and **UEFI firmware settings (BIOS)**; pick *Windows*: Windows 11 starts, without F11; tell me if it does not |
| 8 | Back in Neo: `DUALBOOT SCRIPT` | *The Windows script is in dh0:neo-dual-boot.cmd* (or USB0: with a stick); `TYPE` it to read it. **Do not run it in Windows yet**: it needs Neo installed on the disk (step 231's writing part) |
| 9 | Optional: with a FAT32 stick in, `DUALBOOT SCRIPT` | the script goes to `USB0:neo-dual-boot.cmd`, to carry to Windows later |
| 10 | Optional, the Secure Boot stick (`...-secureboot.img`, Secure Boot on, key enrolled): items 1, 3 and 6 | the same answers; `SECUREBOOT` all *yes* |
| 11 | `ACCESS CONTRAST ON` | the whole desk in black and white with a deep blue, thick borders; photo; `ACCESS CONTRAST OFF` brings your look back |
| 12 | `ACCESS POINTER 3`, then `ACCESS POINTER 2` | the arrow three, then two times bigger; it still points where it did |
| 13 | `ACCESS FOCUS ON`, then Win+Tab a few times | a thick frame around the window in front, moving with Win+Tab |
| 14 | `ACCESS STICKY ON`; then press and let go **Shift**, then **a**; then **Win**+... as two presses: Win (let go), then **L** | a capital *A*; the next look comes (Win+L with one finger); `ACCESS STICKY OFF` ends it |
| 15 | `ACCESS`, `ACCESS KEYS`, `ACCESS MOTION OFF` | the five settings and their state; the keyboard-only list; effects stay still (reduced motion) |
| 16 | Restart (warm), then `ACCESS` | everything as you left it (kept in `ENVARC:access`) |

Same as a list: 1) HWCHECK (photo); 2) DRIVERS, DRIVERS SAVE; 3) PART (photo); 4) INSTALL PLAN (photo); 5) INSTALL PLAN WHOLE, INSTALL DO; 6) DUALBOOT (photo); 7) GRUB: Windows entry starts Windows; 8) DUALBOOT SCRIPT, TYPE it (do not run it yet); 9) optional stick; 10) optional Secure Boot stick; 11) ACCESS CONTRAST ON/OFF (photo); 12) pointer 3x, 2x; 13) focus ring with Win+Tab; 14) sticky keys Shift then a, Win then L; 15) ACCESS, KEYS, MOTION OFF; 16) restart keeps it.

## 4an. AmigaOS layout, start scripts, Secure Boot chain, tasks, the Caretaker, temperature, the Drawer, iconify, Coming from (11 December 2026, steps 655 to 657, 206 to 209, 226, 228, 368)

No stick needed, except for item 14 (the Secure Boot stick, optional).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `ASSIGN` | the volumes, then *SYS:, C:, S:, L:, LIBS:, DEVS:, PREFS:, TOOLS:, EXPANSION:, TEMP:, T:* each with its place, as on the Amiga; photo |
| 2 | `DIR C:`, then `TYPE S:startup-sequence`, then `TYPE LIBS:README` | the programs; the system's start script (comments); what LIBS: will hold |
| 3 | `STARTUP` | *1 BOOT:s/startup-sequence ran*, then your DH0: scripts (*not there* unless you made them) |
| 4 | `SECUREBOOT` | *Secure Boot: not used (started by GRUB, the normal stick)* and the five links, only link 5 *yes* |
| 5 | `SENSORS` | **the Threadripper's temperature** (*AMD Zen Tctl (SMN)*), and one line per CCD; **photo please**: if it says *No temperature sensor*, tell me |
| 6 | Look at the Bar, left of the language button | the degrees (e.g. *45°C*), in ink while cool, amber when hot; click it | the Caretaker opens on *Temperature*: the big number, the limit, the bars of the last hour (one a minute: leave it 10 minutes and look again) |
| 7 | Menu bar › Neo › *Caretaker* | the *Tasks* tab: your programs first, then *system*, then *kernel*, with CPU seconds and share; photo |
| 8 | `RUN hello-window &`, then in the Caretaker click *Hold* on hello-window, then *Go*, then *X* | Neo DOS gets `PAUSE n`, `RESUME n`, `BREAK n`; the window stops answering, answers again, then closes (*ended by BREAK* in `BOOTLOG`) |
| 9 | Click *?* beside *display* | Dijana says why it runs (*Draws the desk, the windows, the Bar and me*) |
| 10 | `TASKS`, then `BREAK 5` | the table with *CPU s* and *Share*; BREAK on neodos says *keeps the system going; it is left alone* |
| 11 | `DRAWER BOOT:`, then `GRAB` and `DRAWER RAM:t/` | a *Drawer* window with icons: programs, text pages with their lines, the script; the grab shows as its own small picture; photo |
| 12 | `RUN hello-window &`, then menu bar › Window › *Iconify to the desk* (or `ICONIFY`) | the window becomes a small picture of itself at the top left of the desk; a double click brings it back |
| 13 | `KEYS FROM AMIGA` (and WINDOWS, MAC, LINUX, QL, CONSOLE, RARE); Help › First steps, last page | the key table; seven buttons on the tour's last page (QL/8-bit, Console, Rare are new) |
| 14 | Optional, with the Secure Boot stick (`neo-boing-platinum-os-x86_64-secureboot.img`, Secure Boot on, key enrolled): `SECUREBOOT` | *Secure Boot: on; shim, loader, Fortress and BOOT: all checked.*, links 1 to 5 *yes* |

Same as a list: 1) ASSIGN; 2) DIR C:, TYPE S:, LIBS:; 3) STARTUP; 4) SECUREBOOT; 5) SENSORS (photo); 6) degrees on the Bar and the hour graph; 7) Neo › Caretaker; 8) Hold, Go, X; 9) the ? button; 10) TASKS, BREAK 5; 11) DRAWER (photo); 12) iconify; 13) KEYS FROM and the tour's seven buttons; 14) optional Secure Boot stick.

## 4am. Neo Kit gadgets, theme file, icons, thumbnails, screen mode, notifications, Help for the whole system, Coming from (11 December 2026, steps 223, 224, 225, 302, 333 to 336, 227, 366, 367)

No stick needed (one helps for item 6). Takes about 15 minutes.

| # | Try | Expect |
| --- | --- | --- |
| 1 | `GFX MODE` | *Xe pipe A: 1920 x 1080, total ..., measured 59.9x Hz* (or your monitor's refresh), then *Target: 1920 x 1080 at N Hz*; **photo please**: the measured refresh and the totals are what the next part programs |
| 2 | `GFX EDID`, then `GFX MODE` again | the target now names the monitor's own timing (EDID) and its fastest refresh at 1920 x 1080; photo |
| 3 | `KIT GADGETS` | four lines and *GADGETS: all good.* |
| 4 | Help › *Neo Kit (list, gadgets, icons)*, tab *Gadgets* | a ToolBar, a ProgressBar that fills again and again, a walking block, a pie and four bars, in the look's colours; photo |
| 5 | The tab *Icons* | eight icons in four sizes, the first with a soft glow, and a black row in high contrast; photo |
| 6 | `GRAB`, then `THUMB TEMP:` + the file name `GRAB` gave, twice | *3840 x 2160* or *1920 x 1080 -> 96 x 54 in N ms*, the second time *from the cache*; photo (the time shows the Threadripper's speed) |
| 7 | `THEME TEST`, then `THEME SAVE RAM:t.json`, then `TYPE RAM:t.json` | *THEME: all good.*, and the Neo Silver theme as JSON |
| 8 | `EDIT RAM:t.json`: change `"accent"` to `"#C8A020"`, save; `THEME LOAD RAM:t.json` | the whole desk takes the new accent at once (title buttons, the Bar, the Kit), nothing restarts; photo |
| 9 | `NOTIFY DONE Proba` and `NOTIFY WARN Pazi` | a box top right under the menu bar for 5 seconds (green line, then amber); a click puts it away |
| 10 | Menu bar › Neo › *Notifications* | the list of the last ones, newest first |
| 11 | Help › *Help for the system* | ten topics, each with *Do it*, *Watch*, *Open*; click a topic's name: two lines to read; click *Do it* on *Disks and sticks*: Neo DOS runs `MOUNT`; photo |
| 12 | `HELP DISKS`, `HELP LOOKS WATCH` | the topic's text and its three ways in; the tour opens on its Looks page |
| 13 | `TOUR`, then *Next* to the last page | *Coming from...* with Windows, Mac, Amiga, Linux; click one: three tips; Neo DOS keeps it (`GETENV from`); photo |
| 14 | `TOUR FROM WINDOWS` in Neo DOS | four lines for Windows users |

Same as a list: 1) GFX MODE (photo); 2) GFX EDID, GFX MODE again (photo); 3) KIT GADGETS; 4) the Gadgets tab (photo); 5) the Icons tab (photo); 6) GRAB and THUMB twice (photo); 7) THEME TEST, SAVE, TYPE; 8) THEME LOAD with a new accent (photo); 9) NOTIFY DONE and WARN; 10) Neo › Notifications; 11) Help for the system (photo); 12) HELP DISKS and HELP LOOKS WATCH; 13) the tour's Coming from page (photo); 14) TOUR FROM WINDOWS.

## 4al. Disk speed, NUMA, NVMe namespaces, the system check and the Grim Reaper (11 December 2026, steps 303, 300, 301, 299, 342, 490 to 494)

No stick needed. Before you start, on Windows check whether your board's BIOS has *NUMA nodes per socket* (NPS); note what it is set to (NPS1 is usual).

| # | Try | Expect |
| --- | --- | --- |
| 1 | `BOOTLOG` (look near the top) | *System volume: 11 files whole (SHA-256), read only.* and *NUMA: one memory node.* (or *N memory nodes* with NPS2/NPS4) |
| 2 | `SYSCHECK` | *SYSCHECK: the system is whole: 11 files on BOOT: match their SHA-256 sums.* |
| 3 | `IOSTAT` | a row *NVMe* (and *memory disk*) with reads, bytes and MB/s, the path line, *NVMe queues: N (one per processor)*, one line per NVMe namespace; **photo please** (the speed of your NVMe) |
| 4 | `COPY DH1:<a big file of yours, 10 to 60 MB> RAM:`, then `IOSTAT` again | the NVMe row grows; the MB/s is the real reading speed of your disk through Neo; photo |
| 5 | `IOSTAT BATCH` | *IOSTAT BATCH: N files of BOOT: ... 2 calls instead of ...*, and in `IOSTAT` the line *I/O batches (step 299)* |
| 6 | `MEM NUMA` | *One memory node ...* or the nodes with their MiB and processors; photo |
| 7 | `MOUNT` | if your NVMe disk has more than one namespace (rare at home) each shows as `NVME2` ... read only; otherwise nothing new |
| 8 | `CRASH` (a program that misbehaves on purpose) | Neo DOS shows the Grim Reaper box, and **on the desk the Grim Reaper window opens**: the program, *page fault*, the Guru Meditation number, buttons *Continue*, *Restart*, *Details*, *Save report*; calm colours, no red; photo |
| 9 | Click *Details* | the registers (rax ... rflags) and *trace* |
| 10 | Click *Save report* | Neo DOS types `GURU SAVE`: *Saved to RAM:guru-report.txt*; with a stick in, `COPY RAM:guru-report.txt USB0:` |
| 11 | Click *Restart*, then *Continue* | the program runs again (and is stopped again); *Continue* closes the window |
| 12 | `GURU STYLE CLASSIC`, then `CRASH` | the Neo DOS box has a frame of stars, the desk window a red frame (not with Effects Off); `GURU STYLE CALM` brings it back |
| 13 | Menu bar › Neo › *Disk speed* and › *Check the system*; Help › *Last crash (GURU)* | Neo DOS comes to the front and runs `IOSTAT`, `SYSCHECK`, `GURU` |
| 14 | With a writable Neo disk only (not from the ISO alone): `CRASH`, then `RESTART` | after the restart Neo DOS says once *Last time the system stopped a program: crash, Guru Meditation #0000000E....* |

Same as a list: 1) BOOTLOG system volume and NUMA lines; 2) SYSCHECK; 3) IOSTAT (photo); 4) copy a big file from DH1:, IOSTAT again (photo); 5) IOSTAT BATCH; 6) MEM NUMA (photo); 7) MOUNT and namespaces; 8) CRASH and the Grim Reaper window (photo); 9) Details; 10) Save report; 11) Restart and Continue; 12) GURU STYLE CLASSIC; 13) the three menu items; 14) the last Guru after a restart (Neo disk only).

## 5. Tell us

Open an issue with the **Real PC report** template (or write in Serbian, that is fine). Add:

- the PC or motherboard model, processor, BIOS or UEFI;
- how far it got: GRUB menu, black screen, desk, typing; **for a black screen, a photo of the screen after choosing the "text only" entry** (its last lines say where the boot stopped; if the screen stays black there too, say so);
- the photos of `BOOTLOG`, `USB` and `PCI`;
- what did not work: the keyboard, the mouse, a port, power off.

Every report, also "black screen after GRUB", helps: it says where to look.

## Known limits

- No network, sound, disk or Wi-Fi drivers yet; nothing is saved.
- Threads and programs still run on the first processor; the others run kernel jobs (step 124). Moving threads to every processor is the next step.
- The Intel Arc B580 is drawn on through the framebuffer the firmware set up (UEFI GOP), now write-combining. Its own 2D engine, page flipping without tearing and other resolutions need a native Xe driver, which is a large later step (or the Linux driver domain on Genode).
- The screen must be 800 x 600 at 32 bits; GRUB asks the firmware for it. If the firmware cannot, the desk does not appear (the self-test entry says so).
