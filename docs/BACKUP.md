# DeLorean: easy backup, a trip through time

**English** · [Srpski](BACKUP.sr.md) · Plan, 29 November 2026. Everything on this page is **[lite]**: software only, on ordinary x86_64 and ARM computers.

![DeLorean, a drawn silver car with a gull-wing door, between the arrows PAST and FUTURE](assets/delorean.svg)

> **Easy keeping of your data. A trip through time.**
> *Back to the past, easy. Back to the future.*

**DeLorean** is the backup and restore program of Neo Boing Platinum OS. It takes the place of the earlier name **Keeper** ([APP-NAMES.md](APP-NAMES.md)); it is the same program, grown, not a second one ([MORE-IN-EACH.md](MORE-IN-EACH.md)). Its icon is a drawn car that travels through time: while a backup is written it drives **forward**, into the future; while a restore runs it drives **back**, into the past, with two glowing trails behind it.

The name is a tribute to the time machine car in *Back to the Future* (1985) and the DeLorean DMC-12 (1981). Both names are trademarks of their owners, so the name must be checked before release 1.0; if it cannot be used, the program keeps its drawing and is called **Time Car** (*Vremeplov* in Serbian).

## Why it can be this simple

The system itself is a **signed read-only layer** ([ADVANCED.md](ADVANCED.md), X17). Renewal or a fresh install gives it back at any time, so a backup never has to copy the whole system. What is really yours is small:

| What | Where | In a DeLorean file |
| --- | --- | --- |
| Settings of every program, with their versions | `ENV:` and `ENVARC:` | always |
| Your documents | `DOCS:` (the `HOME:` documents folders) | always |
| What lies on the Desk, and how it is laid out | the Desk folder and its layout file | always |
| Work in progress, unsaved drafts | `TEMP:` | only if you tick it (off by default) |
| Programs from Treasury and the Linux box | names and versions only | as a **list**: the restore installs them again |
| The system | the signed layer | never |

A typical DeLorean file is therefore megabytes to a few gigabytes, not a disk image.

## The DeLorean file

- **One file**, `Name-2026-11-29.delorean`: a tar archive packed with **zstd** (spec 7d), so it can be opened with ordinary tools on any system, even without NBPOS.
- **A manifest first**, read in a moment without unpacking: date and time, computer name, NBPOS version, how many files and how big, the list of programs whose settings are inside, and a **small picture of the Desk** at the moment of the backup.
- **Checksums** for every file (BLAKE3) and optional **PAR2 recovery data** (spec 7d), so a scratched disc or a tired USB stick can still be read.
- **Split into parts** of under 4 GB when the target is **FAT32**; on exFAT, NTFS, ext4 and the Neo file system it stays one file.
- **Optional password** (age encryption), asked twice, with a warning that a forgotten password cannot be recovered. Lock keeps it in Keyring only if you ask.

## Making a backup

1. Open **DeLorean** (Neo menu › *DeLorean*, or right-click a USB stick › *Back up here*).
2. Choose the target: a **USB stick or disk**, a **CD, DVD or Blu-ray** (the burn and the split across discs are done by DeLorean), a **network disk** (`SMB:`, `SSH:`, `NAS:` from [NETWORK-DATA.md](NETWORK-DATA.md)) or a folder.
3. Press **Travel to the future**. The car drives right while the file is written; then DeLorean **reads the file back** and checks every checksum before it says *Done*.

Further options, all one tick away:

- **Only what changed:** after the first full backup the next ones keep only files changed since then, found through the file system's change journal (the Amiga archive bit idea). A chain of such files restores to any of its dates.
- **On a schedule:** daily, weekly or when a chosen USB stick is plugged in. Dijana reminds you **once a week** at most, quietly in the Bar, if there has been no backup for a long time; she never interrupts ([RESIDENTS.md](RESIDENTS.md)).
- **Skip list:** folders you never want in the file (game caches, downloads).
- **Neo DOS:** `DELOREAN BACKUP TO USB0:`, `DELOREAN LIST file`, `DELOREAN RESTORE file`, `DELOREAN VERIFY file` ([NEO-DOS.md](NEO-DOS.md)).

## Restoring: a trip to the past, with a preview

1. **Double-click** a `.delorean` file, drag it onto DeLorean, or answer *Yes* when the Installer asks *Do you have a DeLorean file?* after a fresh install ([INSTALLER.md](INSTALLER.md)).
2. DeLorean shows **the date** in big letters (*Trip to: 12 November 2026, 18:40*) and a **preview of how things should look**: the Desk picture from the backup next to today's Desk, and a plain list: *42 documents will come back, 7 will be replaced by older versions, settings of 12 programs will return, 3 programs will be installed again; nothing else is touched.*
3. **First confirmation:** *Travel to the past*.
4. **Second confirmation**, which names the date: *Yes, take me back to 12 November 2026*. Nothing is changed before the second click.
5. Before the first file is written, DeLorean makes a **return ticket**: a small backup of what is about to be replaced. If the past does not look right, **Back to the future** undoes the restore with one click.

You can also restore **one file, one folder or one program's settings** from any date: open the file, browse it like a Cabinet window, drag out what you need.

**Upgrade with a DeLorean file:** the settings carry their program versions (the `ENV:` versions of step 278), so on a newer NBPOS each program converts its old settings itself, and the ones it cannot convert are kept aside and listed, never dropped quietly.

## DeLorean Rescue: only for emergencies

When the system **cannot start**, the normal backup cannot run. For that case there is a separate, clearly marked tool, **DeLorean Rescue**, on the boot menu (hold Esc, [ADVANCED.md](ADVANCED.md)) and on the NBPOS USB stick:

- it saves a **whole partition as an image** (only used blocks, packed with zstd) and the **partition table** (GPT) to another disk, and writes them back;
- it can also copy out just the `DOCS:`, `ENVARC:` and Desk folders from a system that does not start, into a normal DeLorean file;
- it is shown in a **red frame**, every screen names the disk by make, size and name, and writing back asks twice, as the Installer does;
- it is not part of the everyday program, so nobody overwrites a disk by mistake.

## Inspired by

| Source | Platform, year | What DeLorean takes from it |
| --- | --- | --- |
| Amiga Backup Version 3 (Aminet `disk/bakup`) | AmigaOS 3.2, m68k, 2020s (year to be checked) | Full and incremental backups by the archive bit, restoring a single file or folder at a chosen version, backup to a NAS, the *RescueRestorer* emergency helper |
| BackUp by Onyxsoft | AmigaOS 2.04 and up, 1990s (year to be checked) | Copy only what changed, skip lists, auto-quit after the job, a shell interface |
| AMI-Back and Diavolo Backup | Amiga, 1990s (years to be checked) | Full, selective and image modes, archive-bit filtering, scheduled backups, network targets |
| DiskPart | AmigaOS, 2020s (to be checked) | Saving the partition table (on the Amiga, the RDB) on its own, in DeLorean Rescue |
| Amiga Guardian (Copperbyte) | Amiga, 2020s (to be checked) | Restore points as something a beginner understands |
| Video Backup System (Hugo Lyppens) | Amiga, 1990s (to be checked) | Error correction (Reed-Solomon) on unreliable media; in DeLorean, PAR2 on optical discs |
| X-Copy | Amiga, late 1980s (to be checked) | Verify after writing, always |
| Time Machine | macOS 10.5 Leopard, 2007 | A backup you browse by date, and the idea that a backup should be fun to look at |

## What only NBPOS does

Restoring with a **preview of the past** (the Desk picture from the backup next to today's, and a plain list of what will change), **two confirmations, the second naming the date**, and an automatic **return ticket**, in a file that any system can open. See [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md), item 24.

## Coding steps 361 to 365 (about 10 person-months)

| Step | What |
| --- | --- |
| 361 | The `.delorean` format: tar and zstd, manifest with the Desk picture, BLAKE3 checksums, PAR2, parts under 4 GB for FAT32, optional age password; a library and tests that open the file with plain `tar` and `zstd` on Linux |
| 362 | Making a backup: what goes in, *Only what changed* by the change journal, verify after writing, targets USB, optical (burn and split), `SMB:`/`SSH:`/`NAS:`; schedule; Dijana's weekly reminder; `DELOREAN` in Neo DOS |
| 363 | Restore: open the file, the date and the preview (Desk side by side, list of changes), two confirmations, return ticket, single-file and per-program restore, upgrade of old settings by their `ENV:` versions, the Installer question |
| 364 | DeLorean Rescue: partition image and GPT backup and restore from the boot menu and the USB stick, rescue of `DOCS:`/`ENVARC:`/Desk from a system that does not start; red frame and double confirmation |
| 365 | The drawn car as the icon, its drive forward and back as an animation, the slogans, help pages SR and EN, an HTML demo and a video (rendered at the next milestone) |
