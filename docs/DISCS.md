# DVD and Blu-ray: writing through the file system, images both ways, playback (steps 869 and 870)

The owner asked (17 December 2026) for full DVD and Blu-ray support: **transparent writing through the file system on RW media**, writing **from and to ISO, IMG and similar files**, and **the most playback that free software allows**. This page is the proposed solution and the open discussion. Documentation only, nothing is coded. Steps 869 (writing and images, 1.1, 2 pm) and 870 (playback, 1.1, 1.5 pm) are in [ROADMAP-1.0.md](ROADMAP-1.0.md). x86_64 first, ARM stub. Any USB or SATA optical drive; nothing needs Neo hardware.

## 0. What the plan already had (checked in main on 17 December 2026)

| Step | What it covers | What it does not cover |
| --- | --- | --- |
| 343 | ISO 9660 and UDF handlers in the Fortress, **read only** | writing |
| 215 | Mount an ISO by right click, read only, *Mount* and *Eject* in Cabinet | IMG, BIN and CUE, disc to image |
| 362 | Time Traveller burns a **backup** to CD, DVD or Blu-ray and splits it across discs | any other burning, file system on RW |
| 310 to 315 | Gramophone's Disc mode: **audio CD** | video DVD and Blu-ray |

So writing through the file system on RW media, images both ways and video playback had no step. Steps 869 and 870 add them and reuse the handlers of 343 and 215 and the burn code of 362, so nothing is done twice.

## 1. The solution in one table

| Part | What you see | How it works | Free software under it (licences to be checked) |
| --- | --- | --- | --- |
| **File system on RW media** | Put in a DVD+RW, DVD-RW, DVD-RAM or BD-RE and it appears in Cabinet as a disk: copy, rename, delete, like a stick | A Neo `UDF:` handler in `DEVS:` (modularity rule) writes UDF 2.01 straight to the drive with MMC commands; DVD+RW, DVD-RAM and BD-RE are random-writable in 32 KiB (DVD) or 64 KiB (BD) blocks, DVD-RW is first switched to restricted overwrite; writes are cached in RAM and flushed on *Eject* or after a quiet moment, with a lamp *Writing… do not eject* | our own handler; UDF knowledge from udftools (GPL) and the Linux UDF driver |
| **Write-once media** (DVD±R, BD-R) | A *Burn folder* on the desk: drop files, press *Burn*; later *Add to disc* appends a new session | Staging in `TEMP:`, then a whole session is written; multisession for later additions | libburnia: libburn and libisofs, xorriso (GPL; our ISO build already uses xorriso) |
| **Image to disc** | Right click on ISO or IMG › *Burn to disc*; Neo DOS `DISC BURN <image>` | Raw write of the image, then read back and check SHA-256 | libburn or growisofs (dvd+rw-tools, GPL) |
| **Disc to image** | Right click on the disc › *Save disc as image*; `DISC IMAGE <file> [FORMAT=ISO|BIN]` | Data discs to ISO; audio and mixed CDs to BIN and CUE; bad sectors retried like ddrescue and listed in a report | libburn, cdrdao (GPL), our own retry logic |
| **Folder to image** | Right click on a folder › *Make disc image*; `DISC MAKE <folder> <file>` | ISO 9660 with Joliet and Rock Ridge, plus UDF for files over 4 GiB, Cyrillic names kept | libisofs, xorriso |
| **Open an image without a disc** | Double click an ISO, IMG, BIN and CUE, NRG, MDF and MDS or CHD and it mounts read-only in Cabinet | Loop mount through the same handlers as a real disc | our handlers; libcdio (GPL) for odd formats; chdman (MAME, BSD) for CHD |
| **Erase and format** | *Erase disc* (quick or full), *Format for files* (UDF) | MMC blank and format commands | libburn |
| **DVD playback** | Cinema opens on the disc: menus, chapters, audio tracks, subtitles; the Disc mode look of Gramophone | libdvdnav and libdvdread on top of FFmpeg; hardware decoding through VA-API where the card has it (the owner's Arc B580 decodes MPEG-2 and H.264) | libdvdnav, libdvdread (GPL), FFmpeg (LGPL and GPL) |
| **Blu-ray playback** | The same, with BD menus | libbluray; BD-J (Java) menus only if a Java runtime is installed, otherwise *simple menu* (title list) | libbluray (LGPL), optional OpenJDK |

## 2. Playback: what free software can and cannot do

| Disc | Plays in Neo? | Why |
| --- | --- | --- |
| Your own video DVD, DVD from a camcorder, home-made Blu-ray or AVCHD | **Yes, fully** | No encryption |
| Commercial DVD with CSS | **Not out of the box** (see question A) | Needs CSS descrambling (libdvdcss); the law on breaking copy protection differs by country |
| Commercial Blu-ray (AACS, BD+) | **No** | Needs AACS keys and BD+ code that Neo will not ship (libaacs, libbdplus without keys) |
| 4K Ultra HD Blu-ray (AACS 2.0) | **No** | No free way exists |
| Audio CD, Video CD, Super Video CD | **Yes** | Gramophone's Disc mode and Cinema |
| Region codes | We never change the drive's region | RPC-2 is in the drive's firmware; changing it is limited and can lock the drive |

When a disc cannot play, Cinema says so honestly in one sentence (*"This disc is copy protected; Neo cannot play it"*) and does not hang.

## 3. Discussion (open questions)

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **A** | CSS on commercial DVDs | 1) Neo does not ship libdvdcss, honest message; 2) Neo ships it; 3) a separate optional package the user adds | **1** until a legal check of Serbian and EU law (the Serbian copyright law, the EU Copyright Directive 2001/29/EC); this choice is the owner's after that check |
| **B** | BD-J menus need Java (about 40 to 50 MB) | 1) never; 2) optional package; 3) always | **2**: simple title menu by default |
| **C** | CD-RW in the `UDF:` handler | CD-RW needs fixed packets and is slow | **Later**: images and Burn folder on CD-RW now, UDF only if someone asks |
| **D** | Where the RAM cache flushes | on Eject only, or also after 5 s quiet | **Both**, with the lamp; a power cut can lose at most the last 5 s |
| **E** | The owner's drive | The WRX80 test PC may have no optical drive | **Ask the owner**; a USB DVD or BD writer is enough for the test |
| **F** | The Linux packet-writing driver (pktcdvd) | it is deprecated in recent Linux kernels (to be checked) | Our own handler, not pktcdvd; the Linux box only as a fallback |

## 4. Inspired by

| Source | Platform | Year |
| --- | --- | --- |
| DirectCD (Adaptec), packet writing | Windows | 1990s |
| Toast (Astarte, later Roxio) | Mac | 1990s |
| Burn folders | Mac OS X | 2000s (to be checked) |
| growisofs and dvd+rw-tools (Andy Polyakov) | Linux | 2000s |
| K3b | Linux (KDE) | 1998 onward |
| libburnia (libburn, libisofs, xorriso) | Linux and BSD | 2006 onward |
| VLC (VideoLAN) | many | 2001 |
| CDTV and CD32 players (Commodore) | Amiga | 1991, 1993 |

## 5. Menus and commands

- Start menu › Discs (in Cabinet's place in the menu, no new program); pull-down Cabinet › Disc › *Burn*, *Save as image*, *Erase*, *Format for files*, *Eject*.
- Cinema › File › *Open disc*; Gramophone › Mode › Disc for audio CDs.
- Neo DOS: `DISC INFO`, `DISC BURN`, `DISC IMAGE`, `DISC MAKE`, `DISC ERASE`, `DISC FORMAT`, `DISC EJECT`.

**Serbian angle:** disc and file names in Cyrillic survive (Joliet and UDF are Unicode); *Save disc as image* is the quickest way to rescue family DVDs and school CDs from the 2000s before they fade; a guide *Save old discs* in the Neo Guide (852).
