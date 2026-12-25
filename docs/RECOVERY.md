# First Aid: a recovery mode without a partition backup

**English** · [Srpski](RECOVERY.sr.md) · Analysis, 3 December 2026. Everything on this page is **[1.0]**. The owner approved steps 504 to 507 on 3 December 2026; no code yet.

**Question:** for the last-resort recovery mode, is there a better, simpler and smaller solution than backing up the whole partition, and should the partition backup stay as a user choice?

**Short answer:** yes. Because the system (`SYS:`) is a signed read-only layer with A/B copies ([ADVANCED.md](ADVANCED.md), X17 and Renewal), recovery never has to keep the system at all. A small **First Aid slot with Neo DOS** (about 256 MB) is enough: it brings the system back from the other A/B copy, from a USB stick or from the network, and does not touch the user's data. The partition backup stays, but only as an advanced choice in Time Traveller Rescue (step 364, [BACKUP.md](BACKUP.md)), off by default.

## The options compared

| # | Option | Space on disk | Time (reference PC, NVMe) | Risk | What is kept |
| --- | --- | --- | --- | --- | --- |
| A | **Partition backup** (image of used blocks, zstd, plus GPT) | about 55-70% of used space; 80 GB used gives about 45-55 GB | backup and restore 5-30 min, depending on target (USB stick about 100 MB/s, USB SSD 400+ MB/s) | **high**: a restore erases everything newer than the image and brings old faults back; needs a disk of the same size or bigger | everything, but only as it was on the day of the image |
| B | **Restore the system from the ISO image** (NBPOS USB stick) | 0 on disk; a 32 GB stick (ISO 19 MB today, estimated 2-4 GB at 1.0) | 2-5 min | low: writes only the signed `SYS:`, the signature is checked | `ENVARC:`, `DOCS:`, the Desk; programs come back from the list |
| C | **Minimal recovery with Neo DOS** (own slot, First Aid) | about 256 MB reserved (Fortress and Neo DOS fit in about 20 MB today; the rest is for NVMe, USB, network and Wi-Fi firmware) | start 3-5 s; switch to the other A/B copy under 1 min; `SYS:` check about 30 s | very low: the slot is signed and read-only, nothing is written without two confirmations | everything of the user's; can also copy `DOCS:`/`ENVARC:` out into a `.timetrip` file |
| D | **File snapshots in `ENV:` or `TEMP:`** | KB to a few MB (10 versions per program in `ENVARC:`) | seconds | does not fix a system that will not start; **`TEMP:` lives in RAM and is emptied at restart**, so a snapshot there does not survive a crash | settings only; step 278 already does this |
| E | **Reinstall from packages** (Renewal and Treasury over the network) | 0 kept; 1-4 GB download cache | 10-40 min, depending on the network | medium: needs a network and a network card driver inside recovery; depends on the servers | `ENVARC:`, `DOCS:`, the Desk; programs are downloaded again |

**Recommendation (extended 3 December 2026): C, B and D together**, as one automatic ladder of tries (see below), with C as the recovery mode, taking the system from these sources in order: the other A/B copy on disk, then the USB stick (B), then the network (E). D stays as the existing settings layer, not as recovery. A stays as a **user choice, with an explanation and consent to the space it uses** in Time Traveller Rescue, off by default, in a red frame, for people who want a full image before a risky job (for example partitioning by hand).

The same as text: a partition backup (A) takes about 45-55 GB for 80 GB of used space, takes 5-30 minutes and has the highest risk, because it brings back an old state and erases newer files, but it keeps everything as of the day it was made. Restoring from the ISO image (B) takes no disk space, takes 2-5 minutes, has low risk and keeps settings, documents and the Desk. Minimal recovery with Neo DOS (C) takes about 256 MB, starts in 3-5 seconds, has very low risk and keeps everything of the user's. A snapshot in `ENV:` or `TEMP:` (D) is small and fast but does not fix a system that will not start, and `TEMP:` is emptied at restart. Reinstalling from packages (E) keeps nothing on disk, takes 10-40 minutes and depends on the network. We recommend C and keep A as an advanced choice.

## Why C and not a partition backup

1. **The system never needs a backup.** `SYS:` is signed, read-only and has an A/B copy. A broken system is fixed by swapping the copy, not by restoring an old image.
2. **The data is small and already kept.** `ENVARC:` keeps 10 versions per program (step 278), and Time Traveller keeps `DOCS:`, `ENVARC:` and the Desk in a `.timetrip` file (steps 361-363).
3. **A partition image goes stale.** Every day after the image is lost on restore, and old faults come back with it.
4. **256 MB instead of tens of GB**, and no second disk of the same size.

## Automatic restore, step by step (owner's addition, 3 December 2026)

The owner wants as many choices as possible, and a restore that is fast and automatic, from several sources. So First Aid, the `ENV` snapshot and restore from the ISO install work as **one process**: it tries step by step, from the fastest and smallest, until the system starts. After each try the system starts and is checked; when it works, the ladder stops and Dijana says which step helped.

| Step | Try | Source | Time | Extra space | What changes |
| --- | --- | --- | --- | --- | --- |
| 1 | **Settings as the last time it worked** | `ENVARC:` snapshot from the last good start (10 versions per program, step 278) | seconds | 0 (already there) | settings only; today's are set aside, not deleted |
| 2 | **Safe start** | the same system, no start items, default look (X2) | 5-10 s | 0 | nothing; add-ons are just not started |
| 3 | **Previous system (A/B)** | the other copy of `SYS:` on disk | under 1 min | 0 (already there) | the active system copy |
| 4 | **Restore from the ISO install** | the NBPOS USB stick, or a local copy of the ISO if the user turned it on | 2-5 min | 0 with the stick; 2-4 GB for the local copy (by choice) | `SYS:` only, the signature is checked |
| 5 | **Restore from the network** | Renewal and Treasury | 10-40 min | 1-4 GB cache, temporary | `SYS:` and programs from the list |
| 6 | **Stop and ask** | First Aid with Neo DOS | at once | 0 | nothing: offers *Save my files* and the options below |

The same as text: first the settings from the last good start come back (seconds, no extra space), then a safe start (5-10 seconds), then the previous system from the A/B copy (under a minute), then restore from the ISO install from the stick or from a local copy if the user turned it on (2-5 minutes), then restore from the network (10-40 minutes). If nothing works, First Aid stops and asks the user. The ladder never touches `DOCS:` or the Desk.

- **When it starts by itself:** after three failed starts in a row. The user can turn it off or shorten the ladder (Settings › This computer › First Aid).
- **Every step by hand too:** in the First Aid menu every try is also its own item, so the user picks the one they want, without the ladder (`FIRSTAID AUTO`, `FIRSTAID STEP 3`).
- **Log:** every try is written to `BOOTLOG` and to a short report Dijana shows after the start.

### Options that take long or need a lot of space: only with consent

These options are not part of the automatic ladder. The user turns them on, after a short explanation that says **how much space they take and how long they take**, and confirms consent to the space used:

| Option | Space | Time | Why someone would turn it on |
| --- | --- | --- | --- |
| **Local copy of the ISO install** | 2-4 GB (estimate for 1.0) | 2-5 min to restore | step 4 works without a USB stick or a network |
| **Partition image** (Time Traveller Rescue, step 364) | 55-70% of used space (80 GB used, about 45-55 GB) | 5-30 min | a full image before a risky job, for example partitioning by hand |
| **More `ENVARC:` snapshots** (over 10 per program) | a few MB to about a hundred MB | seconds | a longer settings history |

Consent screen example: *"The partition image will take about 48 GB on disk USB1 (Samsung T7, 1 TB). Saving takes about 12 minutes. Restoring erases everything newer than the image. I agree / Not now."*

## How First Aid works

- **Way in:** hold **Esc** on the Neo splash, item **First Aid** in the boot menu (X2); automatically after three failed starts in a row (the Android A/B and ChromeOS idea).
- **Screen:** Neo DOS with a plain menu of five items, and a **green cross** icon (the ISO 7010 first aid sign). **The red cross is not used**, as it is protected by the Geneva Conventions.
- **Items and Neo DOS commands (`PRVAPOMOC` is the Serbian alias of `FIRSTAID`):**
  1. *Start the previous system*: `SYSSWAP` (A/B).
  2. *Check the system*: `SYSCHECK` (signature and hash of `SYS:`).
  3. *Restore the system*: `RENEW FROM USB0:` or `RENEW FROM NET:` (B or E).
  4. *Save my files*: `RESCUE DOCS TO USB0:` (makes a `.timetrip` from `DOCS:`, `ENVARC:` and the Desk).
  5. *Reset settings* for one program or all: `ENV RESET` (old settings are set aside, not deleted).
- **Advanced (red frame):** Time Traveller Rescue, partition image and GPT (option A), two confirmations as in the Installer.
- **New feature rule:** First Aid gets an icon in the start menu and an item in the pull-down menu (*System › First Aid...*), which explains how to get in at start and offers *Restart into First Aid*.

## Serbian angle

- **Name:** *Prva pomoć* (EN *First Aid*). Help screen: "194 is for people, First Aid is for your computer." (194 is the ambulance number in Serbia.)
- Dijana as the nurse on duty on the First Aid screen, with a green cross (drawn by us).
- Message after a successful restore: "Preživeli smo i gore" ("We have survived worse"), working text, for the owner to confirm.

## Inspired by

| Source | Platform, year | What we take |
| --- | --- | --- |
| macOS Recovery (Recovery HD) and Internet Recovery | Mac OS X 10.7 Lion, 2011 | a small recovery part on disk and restoring the system from the network |
| Windows Recovery Environment (WinRE) | Windows Vista, 2007 | automatic entry after failed starts |
| Android A/B (seamless) updates | Android 7.0, 2016 | falling back to the other copy of the system |
| ChromeOS recovery stick and Powerwash | ChromeOS, around 2011 (to be checked) | restore from a stick, data kept apart from the system |
| Haiku boot options and earlier package states | Haiku R1/beta1, 2018 (to be checked) | starting an earlier state of the system from the boot menu |
| AmigaOS Kickstart in ROM and Early Startup Control | Amiga, 1985 and 1990 | a system that cannot be damaged, a menu at start |
| Fedora Silverblue (OSTree) | Fedora, 2018 | rollback of a whole system copy |

## Steps 504 to 507 (approved 3 December 2026)

| Step | What |
| --- | --- |
| 504 | First Aid slot: signed, read-only, about 256 MB; made by the Installer; boot menu item; automatic restore ladder (ENVARC: snapshot, safe start, A/B, ISO, network) after 3 failed starts |
| 505 | Neo DOS: `FIRSTAID`/`PRVAPOMOC`, `SYSCHECK`, `SYSSWAP`, `RENEW FROM USB0:/NET:`, `RESCUE DOCS TO`, `ENV RESET`, `FIRSTAID AUTO`/`FIRSTAID STEP n` |
| 506 | First Aid window (green cross, Dijana), start menu icon, pull-down menu item, consent screens for the local ISO copy and the partition image, help SR and EN |
| 507 | Tests in QEMU (broken `SYS:`, broken settings, three failed starts, each ladder step) and a REAL-PC-TEST list |

Estimate: about **4 person-months**. Time Traveller Rescue (step 364, [BACKUP.md](BACKUP.md)) stays as it is, with the partition image as an advanced choice.

## When the power goes, when a program breaks, when Neo itself stops (25 December 2026)

The owner: *"Write it down and use it for promo, with the fine print: how well Neo does after a hard stop or a power cut, and how well when a program or the OS breaks."* Rule with Neo Zen 8: **you come back where you left off** (step 1418).

| What happened | What comes back today | What step 1418 adds (1.0) | The fine print |
|---|---|---|---|
| **Power cut** or the PC pulled out of the wall | Neo starts at the newest good snapshot (step 698, every 5 minutes by default, two copies in turn with a checksum): settings (`ENV:`), aliases, the prompt, the last lines typed and the list of open programs; *After a power cut: the last automatic snapshot came back* | the open documents, cursor places and windows; text not yet saved kept every few seconds in a `.neo-keep` copy beside the file | up to the last snapshot is lost (about 5 minutes, 1 at the shortest); a file being written at that very moment can be spoiled, its earlier copy is in Time Traveller; `RAD:` in memory is always gone after a cut; tested only in QEMU so far, not on a real PC |
| **A program breaks** (Quill, NeoFilm, a game) | only that program goes: every program has its own memory, the Grim Reaper box says which one, why and where (`GURU`); the desk and the other programs go on; Quill, Gramophone and the Neo DOS editor keep their place (`AUTOSAVE`, step 1304) | the program can be started again at the same place with the text kept aside | what was typed since the last automatic save of that program can be lost until 1418 is coded |
| **Neo itself stops** (a kernel stop, *Software Failure*) | a calm *Software Failure* box with its number; after the restart Neo comes back from the newest snapshot, as after a power cut | the same as a power cut, with the documents | drivers still live inside the kernel (USB, sound, disks), so a driver fault can stop the whole system; separating them is planned (spec 12b) |
| **The PC freezes** | the three-finger salute held 2 s saves first and then restarts (step 697); the bail-out left Shift + right Shift + Esc restarts at once | nothing more | the bail-out saves nothing, it is meant for a frozen PC; what was not in a snapshot is lost |
| **A normal Restart** | everything that Neo DOS keeps comes back at once (step 697, warm restart 616) | documents and windows too | none |

### Promo lines (always with the fine print under them)

- ***"If the power goes out, you are 5 minutes back where you left off."*** Fine print: *by default; 1 minute if you set it; tested in QEMU, real PCs next.*
- ***"A program breaks, Neo stays."*** Fine print: *each program has its own memory; a fault in a driver can still stop the system.*
- ***"Three fingers no longer wipe your work."*** Fine print: *held for 2 seconds; the emergency keys save nothing.*
- ***"You come back where you left off."*** Fine print: *documents and windows come with step 1418 in 1.0.*
- **Round 53 (first part of 1418):** Quill now keeps unsaved text beside the file every 5 seconds (`<file>.neo-keep`), and after a power cut the next start says what was left open; `SESSION BACK` opens it with the cursor where it was. Tested only in QEMU so far. Other programs and window places come next.

Never promise *nothing is ever lost*: Neo promises that it loses as little as it can and says plainly what came back and from when.
