# Screen recorder and TEMP:

**English** · [Srpski](SCREEN-RECORDER.sr.md) · 2 December 2026, at the owner's request (29 November 2026): "a screen recorder that dumps into TEMP: or a work folder, and for me onto a flash drive with a FAT/NTFS partition, so I can hand you the file for testing and promo; gamers and testers like easy screen recording too", and "a general TEMP: that cleans itself".

Everything on this page is **[lite]**: software only, on ordinary x86_64 and ARM computers. Steps 520 to 525 **work in the ISO now**; steps 526 and 527 work since 11 December 2026 (USB sticks with FAT32, exFAT; NTFS read only); 528 to 531 are planned.

## What works today [done]

### TEMP: cleans itself (steps 523 to 525)

- `TEMP:` (short: `T:`) is the place for things made for a moment: screen pictures, recordings, unpacked files, caches. It lives in memory, in `RAM:t/`, so **it is empty after every restart**, the way `T:` was on the Amiga.
- While the computer runs, files in `TEMP:` older than **24 hours** are cleaned away by themselves: when Neo DOS starts, and before every `TEMP`, `GRAB` and `RECORD`. `SETENV SAVE TEMPHOURS 4` changes the hours (kept in `ENVARC:`).
- `TEMP` tells how many files are in `TEMP:` and how much room they take, and how much `RAM:` has free; `TEMP CLEAN` empties `TEMP:` (and `DH0:t/`) at once. Cleaning never goes through the Bin: what is in `TEMP:` was never meant to be kept.
- `TEMP:` or `T:` typed alone goes there and lists it, as on the Amiga; `ASSIGN` lists every volume and name (`TEMP:`, `T:`, `ENVARC:`); `TEMPHOURS` tells the hours and `TEMPHOURS 4` changes them (3 December 2026, after the first real-PC test).
- Every command takes `TEMP:` and `T:` as a place: `DIR TEMP:`, `TYPE T:notes.txt`, `COPY TEMP:grab-001.qoi DH0:`.
- *Inspired by: `T:` assigned to `RAM:T` in AmigaOS (Amiga, 1985), `/tmp` on tmpfs and systemd-tmpfiles' cleaning by age (Linux, 2010), Storage Sense (Windows 10, 2015).*

### GRAB and RECORD (steps 520 to 522)

- `GRAB` takes one picture of the whole screen into `TEMP:grab-001.qoi`. `GRAB DH0` puts it on the disk instead (`DH0:t/`).
- `RECORD 60` records the screen for 60 seconds, 5 pictures a second, **while you keep working**: the recorder is a thread of its own in the kernel, so the desk, the mouse and every program carry on. `RECORD 30 10` takes 10 pictures a second (1 to 10, up to 600 seconds, 1 800 pictures a take). `RECORD 60 5 DH0` records to the disk. `RECORD STOP` ends it sooner; `RECORD` alone tells how far it is (`Recording take 01: 42 pictures so far`) or what the last take holds, and how fast this computer really took the pictures (`They took 19.8 s: 5.0 pictures a second`).
- Pictures are **QOI** files (*Quite OK Image*): lossless, simple enough to write inside the kernel, and read by ffmpeg, GIMP, ImageMagick and most viewers. A take is `rec-01-0001.qoi`, `rec-01-0002.qoi` and so on. A full 1920 × 1080 desk is about 50 to 150 KB a picture (65 KB on the test PC: flat colours pack well), an 800 × 600 one about 25 KB.
- On any computer with ffmpeg (5.1 or newer), `scripts/rec-to-video.sh` turns a take into an MP4 (H.264) that every phone, browser and video site plays: give it the folder with the pictures, or the Neo disk image straight from QEMU:

  ```sh
  scripts/rec-to-video.sh /path/to/pictures 1 5 test-report.mp4
  scripts/rec-to-video.sh dh0.img 1 5 promo.mp4   # a RECORD ... DH0 in QEMU
  ```

- Pictures are read from the display service's back buffer (the desk drawn in ordinary RAM), with the pointer's arrow laid on top, not from video memory: reading video memory back takes about a second per picture on a real card. A take lasts the seconds asked for; a computer slower than the rate asked skips pictures instead of running longer (fixed after the S-151b test, 3 December 2026).
- Privacy: only Neo DOS on the console may take pictures of the screen (a program needs the console's handle, as for `USB` and `PCI`). Later, Lock asks the user once per program and shows a red dot on the Bar for as long as anything records.
- Tested in CI (`scripts/test-boot-x86_64.sh`): the kernel's self-test turns a picture into QOI and back and checks every pixel, then checks a picture of the real screen; a boot types `GRAB`, a two-second `RECORD` (10 pictures), `DIR TEMP:`, `TEMP`, `TEMP CLEAN` and `GRAB DH0`, and the picture is read back from the disk with tar.
- *Inspired by: the QOI format (Dominic Szablewski, 2021); Grabbit, the screen grabber (Amiga, 1987); Shift-Cmd-5 screen recording (macOS Mojave, 2018); the Xbox Game Bar (Windows 10, 2015); Steam's game recording (2024).*

### How a tester uses it today

1. In Neo DOS: `RECORD 120`, then do the test on the desk.
2. `RECORD STOP` when done; `RECORD` shows the take's number.
3. In QEMU: record with `DH0`, then `scripts/rec-to-video.sh` on the disk image gives the MP4 for the report or for promo.
4. On a real PC, the pictures stay in `TEMP:` until the computer can write a USB stick (steps 526 and 527 below). Until then, the boot log and `VER` lines are the report, and a phone video of the screen helps.

## Planned [lite]

| Step | What | Estimate |
| --- | --- | --- |
| 526 | **USB sticks and disks:** USB mass storage (Bulk-Only, then UAS) on the xHCI driver; a stick appears as `USB0:` when plugged in, Amiga style, and goes away safely with `DISMOUNT USB0:` or from the Bar | 2 person-months |
| 527 | **FAT32 and exFAT, read and write**, so `COPY TEMP:rec-01-* USB0:` puts a recording on a stick that Windows, macOS, Linux, phones and TVs read; then `RECORD 60 USB0:` records straight onto it. NTFS read and write comes through the Linux driver domain (ntfs3) when the Linux box lands | 2.5 person-months |
| 528 | **Record from the desk:** *Record screen* in the Neo menu, **Neo + Shift + R** starts and stops, **Neo + Shift + G** grabs one picture; a red dot and the running time on the Bar; a window, an area or one monitor instead of the whole screen; Dijana says where the file went | 1.5 person-months |
| 529 | **Video in the system:** MP4 with H.264 or AV1 written in Neo itself, on the graphics card's encoder where there is one (Intel Arc AV1 and H.264, AMD VCN, NVIDIA NVENC, Raspberry Pi 5 in software), lossless FFV1 for NeoFilm; the QOI pictures stay as the fallback that always works | 4 person-months |
| 530 | **For testers:** clicks and keys shown on the recording, sound from the computer and the microphone, and *Test report*: one folder with the recording, `BOOTLOG`, `VER` and the hardware lists, ready to copy to a stick or send | 2 person-months |
| 531 | **For gamers and streamers:** *Save the last 30 seconds* (a replay kept in memory, Neo + Shift + S), recording a game at full frame rate on the graphics card's encoder; streaming and scenes stay in **Broadcast** (OBS Studio), which gets the same keys | 2 person-months |

Steps 526 to 531: about **14 person-months**. Steps 520 to 525 took about 220 hours.

## Where it fits

- One program per job ([APP-NAMES.md](APP-NAMES.md)): the quick recorder is a system function (Neo DOS, the Neo menu and the keys), like `GRAB`; **Broadcast** (OBS Studio) stays the program for streaming and scenes, and **NeoFilm** for editing ([CREATIVE-APPS.md](CREATIVE-APPS.md)).
- `TEMP:` is never backed up by DeLorean unless you tick it ([BACKUP.md](BACKUP.md)); settings stay in `ENV:` ([ADVANCED.md](ADVANCED.md)).
- Neo DOS: [NEO-DOS.md](NEO-DOS.md). Real-PC testing: [REAL-PC-TEST.md](REAL-PC-TEST.md).
