# File systems: the Neo disk, and every other disk

**English** · [Srpski](FILESYSTEM.sr.md) · Plan, 29 November 2026.

**Where we are today:** the Fortress has block devices (virtio, and NVMe on PCs, read only unless it is a Neo disk) and a first file system that can be written: files are appended to a ustar archive, so `tar` still reads it ([STATUS.md](STATUS.md)). There is no native Neo file system yet, no foreign file systems and no installer ([INSTALLER.md](INSTALLER.md)). This page plans them. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers.

## The native Neo file system

| # | Property | How |
|---|---|---|
| F1 | **No swap** | NBPOS never writes memory to a swap partition or file: no slowdowns from paging, less wear on SSDs, and no secret copies of your memory on the disk. When memory gets short, a small **compressed memory** area (in RAM, like zram) takes the overflow, Caretaker warns early and names the task that uses the most, and a program is asked to save before anything is closed. |
| F2 | **Little or no fragmentation** | A **copy-on-write** layout with **extents**: a file is written in long runs in free space, never patched in the middle; small files are packed together, and a quiet background pass rejoins a file that got split, only on an idle machine and on mains power. |
| F3 | **Journal and checksums by itself** | Every change is first written to a short **intent log**, so a power cut leaves the disk either before or after the change, never in between; every block has a checksum, a damaged file is named, not silently served. Nothing to switch on. |
| F4 | **Finding files fast** | Names and attributes (tags, rating, author, date taken) are in a **B+ tree index** next to the data, so search and Cabinet's views answer at once, without a separate indexing database. |
| F5 | **Dynamic disk cache** | At mount, NBPOS reads what kind of disk it is (NVMe, SATA SSD, hard disk, USB stick, SD card), whether it has its own **write cache** and how big (from the NVMe and ATA identify data), and measures its speed for a few seconds. A fast NVMe gets a small RAM cache and direct writes; a slower disk gets more RAM for **caching and buffering**, longer readahead and grouped writes, sized against the free system memory and shrunk at once when programs need it. |
| F6 | **The system part is protected** | NBPOS itself lives on a **read-only, signed** system volume in two copies (A and B, as in Renewal), mounted read only and checked at boot, until the system goes to ROM on the concept hardware. Programs and the user cannot change it by accident; an update writes the other copy and switches. |
| F7 | **Your part comes first** | Your settings (`ENV:` and `ENVARC:`, ten versions each, [ADVANCED.md](ADVANCED.md)), your documents and your programs' data live on a **separate user volume**. It ranks **above** every system component: an update or a reset of the system never overwrites it, a **snapshot** is taken before every update, and a damaged system can be reinstalled while the user volume stays as it is. |

**Inspired by (platform, year):** BeOS BFS (Be Inc., Dominic Giampaolo, 1997) for the journal, attributes and the index; ZFS (Sun Microsystems, 2005) for copy-on-write, checksums and snapshots; Plan 9 from Bell Labs (1992) for a per-program view of the namespace; the read-only A/B system of ChromeOS (Google, 2011) and Android (Google, 2017) for the protected system part.

## Every other disk: read and write

NBPOS reads and writes the disks you already have. Each file system is a **handler**: a small separate program that gives a disk a name (`USB0:`, `WIN:`, `WORK:`) in Neo DOS and an icon in Cabinet.

| File system | Where you meet it | Read | Write | Through |
|---|---|---|---|---|
| **FAT32** | USB sticks, SD cards, EFI partitions | yes | yes | Fortress handler (works since 11 December 2026, step 527) |
| **exFAT** | big USB sticks and SD cards, cameras | yes | yes | Fortress handler (open specification since 2019; works since 11 December 2026, step 527) |
| **ext3 / ext4** | Linux disks, Raspberry Pi cards | yes | yes | Linux driver domain |
| **NTFS** | Windows disks | yes | yes | Linux driver domain (kernel `ntfs3`, `ntfs-3g` as the fallback); never the Windows system partition while Windows is hibernated. Today (step 344, 11 December 2026) a small Fortress handler already **reads** NTFS: the Windows partition is `DH1:`, read only |
| **btrfs** | Linux disks (Fedora, openSUSE) | yes | no (later) | Linux driver domain |
| **ISO 9660 / UDF** | CDs, DVDs, ISO files | yes | no | Fortress handler |
| **OFS / FFS** (Amiga Old and Fast File System) | Amiga hard files, CF cards, ADF floppy images | yes | yes | Linux `affs` driver at first, then a Neo handler |
| **SFS** (Smart File System) | AmigaOS 4, MorphOS and AROS disks | yes | yes | Neo handler from the open SFS sources (licence to be checked, kept a separate program) |
| **PFS3** (Professional File System) | classic Amiga hard disks | yes | no (later) | Neo handler from the open pfs3aio sources (licence to be checked) |

Amiga disks show in Cabinet with their Amiga volume names (`Workbench:`, `Work:`), Amiga `.info` icons where the file has one, and can be handed straight to FS-UAE in Arcade.

**Inspired by (platform, year):** AmigaOS FileSystem handlers and mount lists (Commodore, 1985; FFS in 1988), with `L:FastFileSystem` and `DEVS:DOSDrivers`; Haiku's file system add-ons (2002 on); FUSE (2005).

## Adding a file system: a module, never a kernel rebuild

A new file system is **one signed module** with a short description file (which partition types it serves, read or read and write, what it is based on, its licence). Drop it in `L:` or install it from Treasury, and `MOUNT` in Neo DOS or a double-click in Cabinet uses it at once, with no restart and no kernel rebuild. A handler runs as its own task with access only to its own disk, so a faulty handler cannot damage the system or another disk. Volunteers can write handlers for other systems (HFS+, BeOS BFS, RISC OS FileCore, QL and Spectrum disk images) in the same way.

## Installing: no choice of file system, no fuss

The installer asks for **one free partition**, or does a **smart resize** of the last partition and puts NBPOS **at the end of the disk** when another system is already there (dual boot). The user never chooses a file system: NBPOS always makes its own system and user volumes inside its partition. The Neo partition has its own GPT type, so **Windows gives it no drive letter and Linux does not mount it**; disk tools still show that a partition exists (it is not hidden from them, only not opened), which keeps it honest and safe. Details and the plan sentences: [INSTALLER.md](INSTALLER.md).

## Demo and video

Planned: `docs/html/en/demo/neo-disks.html` (SR: `neo-diskovi.html`) with Cabinet showing a Neo disk, a Windows disk, an Amiga hard file and a USB stick side by side, and the cache card for each; a 0:40 video recorded from it, marked "plan, not yet coded". Rendered at the next milestone, not now.

## Coding steps and estimate

After step 338 ([INSTALLER.md](INSTALLER.md), Neo for Retro PC):

| Step | Work |
| --- | --- |
| 339 | Native Neo file system, part 1: copy-on-write with extents, intent log, block checksums; a QEMU power-cut test |
| 340 | Part 2: B+ tree index for names and attributes, packing small files, the idle defragment pass; no swap, compressed memory and Caretaker's early warning |
| 341 | Dynamic disk cache: disk kind, its own write cache and speed read at mount; RAM cache, readahead and write grouping sized against free memory |
| 342 | Protected system volume (read only, signed, A and B) and the user volume above it: snapshots before every update, reinstall without touching the user volume |
| 343 | Foreign handlers: FAT32, exFAT, ISO 9660 and UDF in the Fortress; ext3/4, NTFS and btrfs (read) through the Linux driver domain; Amiga OFS/FFS, SFS, PFS3 (read) |
| 344 | Pluggable handlers: the module and description file, `L:` and Treasury, `MOUNT`, one task per handler; the installer's own GPT type, one free partition or smart resize at the end of the disk |

About **34 person-months**: the native file system 16 (steps 339 and 340), cache 3, protected system and user volumes 4, foreign and Amiga handlers 8, pluggable handlers and the installer rule 3.

See also [FEATURES.md](FEATURES.md), [INSTALLER.md](INSTALLER.md), [ADVANCED.md](ADVANCED.md), [AMIGA.md](AMIGA.md), [GRAPHICS.md](GRAPHICS.md).

## State, 10 December 2026

| Step | Coded |
| --- | --- |
| 339 | on the disk's log (already copy-on-write): a CRC-32 in every new file's header, checked on reading; `FSCHECK` checks the whole disk |
| 340 | the name index: a B-tree by name, read once, made again after a write |

## Disks on the desk and names of partitions (S-184, 31 December 2026)

The owner's S-184 test: "I have no USB flash icon", "when will I see the Windows disks as icons?", "I also need my DATA disk", "when a disk has a name, like DATA, show the partition's name; the system names stay, but on the Amiga the device names worked too".

| What | Now |
| --- | --- |
| Icons on the desk | Under DH0:, RAM: and the Bin come the volumes that are mounted: `USB0:` and `USB1:` (sticks, mounted by themselves when plugged in), `DH1:` (Windows) and `DH2:` (the DATA disk). An icon comes when the volume is there and goes when the stick is pulled out (checked every two seconds); a double click opens its drawer |
| Name under the icon | The partition's own name (`DATA`, `Windows`, the stick's name); without one, the system name (`USB0:`) |
| `DH2:` | The next disk with files, read only: another NVMe drive (`DISK2` in `MOUNT`), an NVMe namespace or a SATA disk that is not DH1:'s; failing that, a second partition of the first disk beside Windows. `MOUNT DH2: DISK2 1` takes another one, `DISMOUNT DH2:` lets it go |
| Names as volumes | `DIR DATA:`, `CD DATA:`, `COPY DATA:file RAM:` work like `DH2:` when DH2:'s partition is called DATA, as AmigaDOS volume names (1985). The system names come first |
| Labels readable | The names under the icons have a one-pixel outline in the colour that stands out from the letters, so they read on any wallpaper before they are selected |
| Icons and the look | The icons follow the look (33 sets, one per look) unless a set was chosen by hand: `ICONS SET LOOK` makes them follow again |
