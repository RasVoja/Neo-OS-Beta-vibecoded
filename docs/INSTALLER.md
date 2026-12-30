# Installer and drivers: from the stick to the disk, and the right drivers

**English** · [Srpski](INSTALLER.sr.md) · Plan, 28 November 2026.

**Where we are today:** there is no installer yet. The ISO is a live system and writes nothing to a disk by itself ([BUILD-ISO.md](BUILD-ISO.md), section 6). The Fortress already starts a driver only when it finds its device (USB, NVMe, virtio, input), but nothing is downloaded or updated. This page plans both. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers.

## The NBPOS Installer [1.0]

A graphical installer, started from the live desk (*Install on this computer*) or from the boot menu. Five screens:

1. **Language and keyboard** (Serbian Latin or Cyrillic, English UK or US, others).
2. **This computer:** what the hardware check found (processor, graphics, disks, network, sound) with a green, amber or red mark for each: works, works with a driver from Treasury, not yet supported. Nothing is installed if the disk itself is not supported.
3. **Where:** a picture of every disk as a bar of coloured partitions with names, sizes and what is on them (Windows, Linux, data, free space). Three choices:
   - **Beside Windows** (the default when Windows is found): use free space, or shrink a data partition the user picks (never the Windows system partition), with a slider and the size left for each;
   - **The whole disk** (only after typing the disk's name to confirm);
   - **By hand:** the partition editor (make, delete, resize, format, label), the same tool as the Disks program later.
4. **The plan:** one plain sentence per step (*Shrink "Data" from 900 GB to 700 GB. Make "Neo" 200 GB. Add a boot entry "Neo Boing Platinum OS"*), and the button **Do it**. Nothing is written before this.
5. **Done:** progress with time left, then *Restart*. The installer keeps an **undo record**: the boot entry and the Neo partition can be removed later from the live stick, and Windows is untouched.

**Rules, always:** never write to the Windows system partition or its EFI System Partition (a separate small Neo partition for the boot files when possible); show the plan before writing; ask for the disk's name before erasing anything; keep a log the user can read. On the reference PC (ASUS WRX80, NVMe, Windows 11 beside) this is the path to test first. The user never chooses a file system: NBPOS needs only one free partition, or shrinks the last one and goes at the end of the disk, and its own partition gets no drive letter in Windows ([FILESYSTEM.md](FILESYSTEM.md)).

**Inspired by (platform, year):** Enhancer PartitionWizard (AmigaOS 4, 2010s) and the MorphOS installer (2002 on) for the simple guided style (details to be checked); HDToolBox (AmigaOS, 1990) for showing a disk as named partitions; GParted (2004) for the editor; the Ubuntu Ubiquity installer (2006) and macOS Boot Camp Assistant (2006) for *beside the other system* with a slider.

## Hardware check and driver offers [1.0]

At the first start (and from Settings › This computer at any time) NBPOS lists every **PCI and USB device** and every ACPI device it can read, and matches each against a local table of known devices:

- **Works:** a Fortress driver or a Linux box driver is already in the system image.
- **Needs a driver or firmware from Treasury:** for example Wi-Fi firmware, the GuC and HuC firmware for an Intel Arc card, or a printer driver. NBPOS shows the device's name, the driver's name, **what it is based on, its licence and its source**, and the size, then asks. Signed packages only; the same signature check as Renewal; a driver can be removed again with one click.
- **Device firmware updates** (SSD, dock, keyboard, BIOS where the maker publishes them) are offered through **fwupd and LVFS**, never forced, with a note to keep the laptop plugged in.
- **Not supported yet:** listed honestly, with a link to report it ([REAL-PC-TEST.md](REAL-PC-TEST.md)), so that the next release can add it.
- **Offline:** the live stick carries the most common firmware, so Wi-Fi often works before there is any network.

Lock shows each download; nothing is sent about your hardware unless you choose *Send this list* to help the project.

**Inspired by (platform, year):** Windows Update offering device drivers (Windows 98, 1998, and Windows Vista on); Ubuntu *Additional Drivers* (2008) and its hardware enablement stack; fwupd and the Linux Vendor Firmware Service (2015); Haiku's hardware list in *About this system*; AmigaOS `DEVS:` where each driver is one visible file.

## Demo and video

`docs/html/en/demo/neo-installer.html` (SR: `neo-instaler.html`) and the 0:45 video `docs/video/en/NBPOS-installer-kit-en.mp4` (SR: `NBPOS-instaler-kit-sr.mp4`), marked "plan, not yet coded"; shared with [LOOK-AND-KIT.md](LOOK-AND-KIT.md).

## Coding steps and estimate

After step 228 ([LOOK-AND-KIT.md](LOOK-AND-KIT.md)):

| Step | Work |
| --- | --- |
| 229 | Hardware check: PCI, USB and ACPI lists, the known-device table, the This computer page with green, amber and red marks |
| 230 | Partition engine: read GPT and MBR, make, resize (NTFS shrink through ntfsresize in the Linux box), format FAT32 and the Neo file system; a QEMU test with a Windows-like disk image |
| 231 | The Installer screens, the plan sentence, the undo record, the boot entry (UEFI) |
| 232 | Driver and firmware offers from Treasury, fwupd and LVFS, removing a driver, *Send this list* |

About **10 person-months**: hardware check 2, partition engine 3, installer screens and undo 3, driver offers 2. Stage 1 of [BUILD-ISO.md](BUILD-ISO.md) (manual dual boot) stays as the way to test before step 231.

**Done so far (11 December 2026, first slices):** 229 `HWCHECK` (Neo › *This computer*: every PCI device marked *[OK]*, *[??]* or *[NE]*, with a known-device table that names Intel VMD/RST, which hides NVMe disks, the Arc, Realtek LAN, Wi-Fi firmware); 230 `PART` (reads GPT and MBR, the disk as a bar with free space; it never writes); 231 `INSTALL PLAN` (the plan in sentences and the undo record, a dry run into `RAM:`; `INSTALL PLAN WHOLE <disk>` only with the disk's name; Neo never shrinks the Windows partition itself); 232 `DRIVERS` (what each device needs, based on, licence, source, size; `DRIVERS SAVE` is *Send this list*). The writing part (making the partition, `\EFI\neo\`, the UEFI entry) is next.

**Unique feature 20** ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)): the installer shows its whole plan in plain sentences and keeps an undo record that removes only what it added.

## Dual boot with Windows and Linux, without F11 (step 673, 11 December 2026)

The owner asked (11 December 2026): *"Maximum dual boot support with Windows and Linux. With Linux it is easy, GRUB usually finds it. Windows 11 does not allow a GRUB rewrite: can we add ourselves to its boot menu, so it is not Select Boot from BIOS/F11?"*

**Status: coded first slices, NOT YET TESTED on a real Windows 10 or Windows 11 PC** (the owner, 11 December 2026: mark it until it is tested). The QEMU tests only show that Neo finds Windows' boot manager and writes the script.

**What is true about Windows' boot manager** (checked 11 December 2026):

- On UEFI, Windows never needs GRUB to be written over its files: each system keeps its own folder on the EFI system partition (`\EFI\Microsoft\`, `\EFI\ubuntu\`, `\EFI\neo\`), and the firmware keeps a list of boot entries and their order. Neo never touches `\EFI\Microsoft\`.
- The Windows Boot Manager *can* list a non-Windows loader: `bcdedit /copy {bootmgr} /d "Neo Boing Platinum OS"`, then `bcdedit /set {id} path \EFI\neo\grubx64.efi` and `bcdedit /displayorder {id} /addlast`. **This works only with Secure Boot off**: with Secure Boot on, the Windows Boot Manager starts only loaders signed for Windows, so a Linux-style loader (shim or GRUB) is refused (error 0xc0000428). Windows 11 PCs ship with Secure Boot on.
- `bcdedit` can also edit the **firmware's** list (`{fwbootmgr}`): put an entry in it, change its order, and set **bootsequence**, a one-time choice for the next start only. That works with Secure Boot on.

**So Neo offers three ways, and picks by itself:**

| Way | Secure Boot | What the user sees |
| --- | --- | --- |
| 1. Neo first in the firmware's order; Neo's GRUB menu lists **Windows** (chainloads `bootmgfw.efi`, which is signed, so it also works with Secure Boot) and Linux | on or off | the Neo menu for 1 second, then Neo; *Windows* is one arrow key away |
| 2. Neo in the **Windows boot menu** (`bcdedit`, the blue *Choose an operating system* screen) | off only | Windows' own menu, 5 seconds, with *Neo Boing Platinum OS* |
| 3. **Restart into Neo** from Windows: `bcdedit /set {fwbootmgr} bootsequence {neo}` then a restart | on or off | one click in Windows, the PC starts Neo once, then Windows stays the default |

**Coded now:**

- The normal ISO's GRUB menu (since 30 December 2026 without a Windows row: Windows started from it asked for the BitLocker key; use F11 or the firmware settings row) has **Linux: Ubuntu / Debian / Fedora (on this PC's disk)** when their loaders are found, and **UEFI firmware settings (BIOS)**, so no F11 is needed even from the stick (UEFI only). The Secure Boot image's chain (shim, Neo's loader) is not changed.
- `DUALBOOT` lists what the EFI system partition starts (Windows Boot Manager, Linux loaders by folder, Neo) and the three ways.
- `DUALBOOT SCRIPT` writes `neo-dual-boot.cmd` (to USB0: or DH0:): run as administrator in Windows, it checks Secure Boot (`Confirm-SecureBootUEFI`) and takes way 2 (off) or way 1 + 3 (on); `neo-dual-boot.cmd restart` restarts into Neo once; `neo-dual-boot.cmd remove` takes the entry away again. It refuses to run before Neo's files are in `\EFI\neo\`, which the Installer's writing part (step 231, next) puts there.
- **It is part of the installation** (the owner, 11 December 2026): `INSTALL PLAN` has the line *Add Neo to the Windows boot menu* whenever Windows is on the disk, and the undo record removes it again; `DUALBOOT SCRIPT` is the same thing by hand.
- Linux: GRUB's os-prober finds Neo once Neo is on the disk; Neo's own menu lists Linux.

**Next (for 1.0):** the Installer's writing part (owner, 11 December 2026: *put the installation into coding as soon as it is possible*): the Neo partition in free space, `\EFI\neo\`, the UEFI boot entry (UEFI runtime services from Fortress), and at every start a check that Windows did not move Neo out of first place after an update, with a one-click fix. Then the test on the owner's WRX80 with Windows 11 (REAL-PC-TEST 4ao) and a Windows 10 PC.

**Inspired by (platform, year):** EasyBCD (NeoSmart, 2006), Windows `bcdedit` and `{fwbootmgr}` (Windows Vista, 2007; UEFI from Windows 8, 2012), Boot Camp's *Startup Disk* restart (macOS, 2006), rEFInd (2012), GRUB os-prober (2000s).

## The writing part: `INSTALL DO`, the UEFI entry, starting from the disk, `INSTALL UNDO` (steps 674 to 683, 11 December 2026)

**Status: coded and tested in QEMU (UEFI, with and without Secure Boot); NOT YET TESTED on a real PC or with a real Windows 10 or 11** (REAL-PC-TEST 4ap).

| Command | What it does |
| --- | --- |
| `INSTALL DO <disk>` | the plan of `INSTALL PLAN`, carried out once the disk's name is typed: the Neo partition in the free space, Neo's files in `\EFI\neo\`, the UEFI entry (second, after Windows, when the Windows Boot Manager is first: Windows stays the default; first on a disk without Windows), a progress bar of six steps, then everything read back |
| `INSTALL CHECK` | the tables, the Neo partition, every file against this system (SHA-256), `neo.cfg`, the UEFI entry |
| `INSTALL UNDO <disk>` | takes away only what was added; from the stick, never from the installed Neo |
| `DUALBOOT LIST` | the firmware's own boot list |
| `DUALBOOT WINDOWS` | restarts into Windows once (`BootNext`) |
| `DUALBOOT FIRST NEO` or `WINDOWS` | which system the firmware starts by itself |

**What lands where:**

| Place | What |
| --- | --- |
| New GPT partition *Neo*, type `B0C8A6E2-6E65-4F00-8A1B-4E424F534C54` | DH0: of the installed Neo (a Neo disk; Windows gives it no letter) |
| `\EFI\neo\` on the EFI partition | `grubx64.efi` (the Neo loader), `fortress`, `bootfs.tar`, `neo.cfg` (`neo.root=<GUID>`), `undo.txt`, `gpt-before.bin`, `neo-dual-boot.cmd`; with Secure Boot also `shimx64.efi`, `mmx64.efi`, `neo-secure-boot.der` |
| The firmware's list | `Boot####` *Neo Boing Platinum OS*, starting `\EFI\neo\shimx64.efi` (Secure Boot) or `\EFI\neo\grubx64.efi`, first in `BootOrder` |

**Safety:** the kernel checks the plan again before writing; the PC's disk is read only except for the byte ranges of this plan (the tables, the new partition, the EFI partition), so Windows' partitions cannot be written even by a mistake in the code; the backup table is written before the primary; nothing of Windows' (`\EFI\Microsoft\`, its partitions) is changed.

**BitLocker:** starting Windows through another loader (the *Windows* entry of Neo's start menu; since step 757 no longer in the Neo menu on the desk) changes what the TPM measures, so BitLocker may ask for its recovery key once. Have the key at hand, or keep Windows first (`DUALBOOT FIRST WINDOWS`) and start Neo with the firmware's key or `neo-dual-boot.cmd restart`.

**Next:** a whole disk and MBR disks, AHCI (SATA) disks, keeping Neo first after a Windows update with a one-click fix, the installer as a desk window.

**Inspired by (platform, year):** the Haiku Installer (2000s), Ubuntu's *Install alongside* (2009), GPT fdisk (2009), efibootmgr (Linux, 2001), `bcdedit` (Windows Vista, 2007), rEFInd (2012), Boot Camp (macOS, 2006).

## SATA disks, a whole empty disk, `DUALBOOT KEEP` and `INSTALL UPDATE` (steps 684 to 688, 11 December 2026)

- **SATA disks** (684, 685): `PART` and `MOUNT` show `SATA0`, `SATA1`...; `INSTALL DO SATA0` installs there like on the NVMe disk, and the installed Neo finds its partition on either.
- **A whole empty disk** (686): `INSTALL PLAN WHOLE <disk>`, then `INSTALL DO WHOLE <disk>`. Only a disk with no partitions: Neo makes a new GPT, an EFI partition (512 MiB, FAT32) and the Neo partition. A disk with partitions is refused; delete them yourself first (Windows Disk Management or gdisk).
- **Neo kept first** (687): `DUALBOOT KEEP ON`; every start puts Neo back at the top of the firmware's list if Windows moved it.
- **Update in place** (688): start the newer ISO or Secure Boot image from the stick, then `INSTALL UPDATE NVMe` (or `SATA0`). Only `\EFI\neo\` changes; your files on DH0: and the partitions stay. No new installation for every new ISO.
- Not yet tested on a real PC.

## Renewal, the Grunch way: one window, one button (added 29 November 2026)

Renewal (signed A/B updates with one-click return) already exists in the plan. This gives it a face that anyone can use:

- **One window, one button.** Renewal shows *What is new* as a short list in plain words for each part (*Browser: pages with video start faster*; *Fortress: fix for USB hubs*), grouped into **System**, **Programs** and **Drivers**, each line openable for the full change log and its source. Below it one button: **Update**. Nothing else to choose, unless you open *Details*, where each program can be held back.
- **Upstream and Neo together.** Many parts come from upstream projects (Mesa, the Linux driver code, WebKit, Piper, gThumb). Renewal follows their releases by itself, applies the Neo patches on top, builds and tests them on the Neo build servers (reproducible, signed), and offers them as one update; you never chase several sources.
- **Only what changed.** Updates are **differential**: only the changed blocks of the system image are downloaded (OSTree-style static deltas or zchunk), so a small fix is a few megabytes, also on a Raspberry Pi on a slow line. The full image stays available for a fresh copy.
- **Your settings stay.** The new system starts with your `ENVARC:` untouched ([ADVANCED.md](ADVANCED.md), X17); if anything goes wrong, *Go back* returns the previous system in one click.

**Inspired by (platform, year):** Grunch, the MorphOS software update tool with a list of changes and one update button (MorphOS, around 2012; author and year to be checked); OSTree static deltas (2012) and zchunk (2018) for differential downloads; ChromeOS A/B updates (2010s).

### Coding steps for the Renewal window

After step 278 ([ADVANCED.md](ADVANCED.md)):

| Step | Work |
| --- | --- |
| 279 | Renewal window: *What is new* in plain words by System, Programs and Drivers, one *Update* button, *Details* with hold-back per program, *Go back*; the upstream feed with Neo patches on the build servers |
| 280 | Differential updates: block deltas of the system image, resume after a lost connection, a test that updates an old image to a new one in QEMU |

About **4 person-months**: Renewal window and the upstream feed 2, differential updates 2.

## Neo for Retro PC: older processors and graphics (added 29 November 2026)

Neo Revive already starts NBPOS from a stick on old 64-bit PCs (about 2012 on). **Neo for Retro PC** goes further back, with an honest line where it has to stop. Everything is **[1.0]**.

**Minimum (absolute, decided 29 November 2026):** an **AMD Athlon 64 X2 or Intel Core 2** (2005–2006, two cores), or an **ARMv8-A** (AArch64) board from the Pi 3 on; graphics with **OpenGL 2.1**, or none (software drawing); 4 GB of memory (2 GB only starts the desk from the stick). The full Minimum / Optimal / Maximum table, the three generations of classes and the fastest storage of each generation are in [REQUIREMENTS.md](REQUIREMENTS.md).

| Profile | Processors | What NBPOS does |
|---|---|---|
| **Early x86_64 (may start, not supported)** | Single-core AMD Athlon 64 and Opteron (2003 on), Intel Pentium 4 and Pentium D with EM64T (2004 on) | The baseline build (x86-64 level 1) may start, effects off; below the minimum, not tested, bugs found only there are not fixed first |
| **Minimum: dual-core x86_64** | AMD Athlon 64 X2 (2005), Intel Core 2 Duo (2006) | The baseline build, effects off, the desk at 1024 x 768 or 1920 x 1080, Linux box programs one or two at a time |
| **Core 2 class** | Intel Core 2 (2006 on, SSE4.1 from 2007), AMD Phenom | A build tuned for SSSE3 and SSE4.1 where the chip has them, effects light |
| **Older ARM** | Raspberry Pi 3 and 4 (Cortex-A53, A72), Allwinner H5 and H6 boards, Rockchip RK3399 boards | The AArch64 build with the board's device tree, effects off on the Pi 3. **Untested:** the ARM build has a known, unfixed kernel panic and no ARM tester yet ([REAL-PC-TEST.md](REAL-PC-TEST.md)) |

AutoTune ([ADVANCED.md](ADVANCED.md), X18) picks the right build at install by reading the processor (`cpuid` on x86, the ID registers on ARM); the user never has to choose.

**Where it has to stop:** the **Cyrix 6x86MX and MII**, the **Pentium III** and the 32-bit **Pentium 4** are 32-bit processors without x86_64 (and without SSE2, except the Pentium 4). The NBPOS kernel is 64-bit only, so they **cannot run it**. For them there is an idea, not a promise: a separate small *Neo Retro i686* edition with Neo DOS and a simple desk, only if volunteers take it up. Until then such a PC can use Neo DOS through `SSH:` or Talk from another NBPOS computer.

**Graphics on old cards:** Neo RTG's compatibility path, OpenGL 2.1 (and 1.2) for Intel GMA (X3100 class and later), ATI Radeon X1000 and NVIDIA GeForce 6 and 7 through Mesa, software drawing as the last fallback ([GRAPHICS.md](GRAPHICS.md)).

**Inspired by (platform, year):** Amithlon (Haage & Partner, 2002), AmigaOS running on ordinary x86 PCs over a small Linux for the hardware; the AmigaOS habit of one system running on every Amiga from the A500 to the A4000 with accelerator cards (Commodore, 1985 to 1994).

### The oldest x86-64 PC: minimum, recommended, target

**Question (29 November 2026):** which is the first 64-bit PC NBPOS can support, when the P6 processors (Pentium Pro, II and III), the 3dfx Voodoo cards and AGP, and today even plain PCI, are all out of reach?

**Answer (Vojin's decision, 29 November 2026): the supported minimum is a two-core x86-64 processor, AMD Athlon 64 X2 (2005) or Intel Core 2 (2006).** The first single-core x86-64 chips (2003 to 2005) may start NBPOS, but they are not supported: nobody tests on them and bugs found only there are not fixed first. The NBPOS kernel is 64-bit only and is built for the plain `x86_64-unknown-none` target, which uses no SSE or AVX in the kernel itself ([BUILD-ISO.md](BUILD-ISO.md)), so technically any chip with x86-64 (level 1) can start it. SSE2 is part of every x86-64 chip, so the baseline programs can rely on it.

| | **May start, not supported** | **Minimum (supported)** | **Recommended** | **Target (what we tune for)** |
| --- | --- | --- | --- | --- |
| Processor | AMD Opteron (April 2003) and Athlon 64 (September 2003); Intel Xeon *Nocona* with EM64T (2004); Pentium 4 6xx and 5x1 and Pentium D with EM64T (2005) | Two cores: AMD Athlon 64 X2 (2005), Intel Core 2 Duo (2006) | About 2012 or newer, x86-64 level 2 (SSE4.2, POPCNT), four cores | AMD Zen 2 (Ryzen 3000, 2019) or Intel 10th generation Core (2020); the test machine is a Threadripper PRO 3945WX |
| Memory | 2 GB (the desk only) | 4 GB (desk and the Linux box) | 8 GB | 16 GB or more |
| Firmware | BIOS or UEFI (the hybrid GRUB ISO boots on both) | BIOS or UEFI, ACPI with an APIC table (MADT) | UEFI with GOP | UEFI with GOP, Secure Boot optional ([SECURE-BOOT.md](SECURE-BOOT.md)) |
| Storage | none needed: NBPOS runs from the USB stick in memory | SATA in **AHCI** mode, or NVMe | SATA SSD or NVMe | NVMe |
| USB and keyboard | PS/2, or a USB keyboard through the firmware's legacy emulation | the same | USB 3 (xHCI) | USB 3 (xHCI) |
| Graphics | only the boot framebuffer (VESA BIOS or UEFI GOP), 800 x 600 or 1024 x 768, no acceleration | PCI Express card with a Mesa OpenGL 2.1 driver: NVIDIA GeForce 6 and 7, ATI Radeon X1000, Intel GMA X3100 and later | Vulkan through Mesa (Intel HD 4000 class and later, AMD GCN, NVIDIA through NVK) | Vulkan 1.4, 1920 x 1080 or native; the test card is an Intel Arc B580 |
| Desk | effects off, one or two programs | light effects | full effects | everything, several monitors |

**Honest notes on today's code** (the first two columns are what the design allows; these are the gaps in the kernel as of step 136):

- Disk install needs **NVMe** today. The **AHCI** (SATA) driver is planned ([HANDOFF.md](HANDOFF.md), item 5); until then an old PC runs NBPOS from the USB stick. Some Intel boards of the Core 2 era (the supported minimum) with the plain ICH7 chip have no AHCI mode at all, only IDE (to be checked per board); they will need IDE mode support or a USB stick.
- USB is **xHCI (USB 3) only** today. On older boards (UHCI, OHCI and EHCI, before about 2010) a USB keyboard works only if the firmware emulates a PS/2 keyboard, which most BIOS setups do (*USB legacy support*). EHCI and UHCI drivers are a later step.
- Firmware that starts the processors in **x2APIC** mode is not supported yet; that concerns big new machines, not old ones.
- Watch out for **32-bit look-alikes** of the same years: the Pentium M, Core Solo and Core Duo (*Yonah*, 2006) and the first netbook Atoms (N270, N280) have no x86-64 and cannot start NBPOS. The early Celeron D and Sempron chips differ by model; AutoTune reads `cpuid` and says so in one line.

**Not a target, and why:** P6 processors (Pentium Pro 1995, Pentium II, Pentium III), AMD K6, Cyrix 6x86 and MII, VIA C3, and the 32-bit Pentium 4 have no x86-64 mode. 3dfx Voodoo cards (1996 to 2000), AGP and plain PCI graphics get **no special support** in NBPOS: if such a card sits in a 64-bit PC and its BIOS offers VESA modes, the desk draws on its framebuffer like on any other card, without acceleration ([GRAPHICS.md](GRAPHICS.md)). Glide games are a separate matter: they run in Arcade through a Glide wrapper, not on a Voodoo card.

**Inspired by:** the x86-64 microarchitecture levels (AMD, Intel, Red Hat and SUSE in the x86-64 psABI, 2020), which name exactly which instructions each build may use; Debian's habit of naming the oldest supported processor in its release notes.

### Coding steps for Neo for Retro PC

After step 336 ([GRAPHICS.md](GRAPHICS.md)):

| Step | Work |
| --- | --- |
| 337 | Processor profiles: the x86-64 level 1 baseline build, the Core 2 tuned build and the AArch64 older-board build; detection by `cpuid` and ID registers in AutoTune; an honest message on a 32-bit processor ("this PC is 32-bit; NBPOS needs x86_64"), also for the 32-bit look-alikes (Pentium M, Core Duo, Atom N270); **first part coded** (round 13, 24 December 2026: `CPU FIT`, REAL-PC-TEST 4ch) |
| 338 | Old graphics and old boards: the OpenGL 2.1 path tested in QEMU and on a GeForce 6/7 or Radeon X1000 card when a tester has one; BIOS boot kept; device trees for Pi 3/4, H5, H6 and RK3399 marked untested; the checked-computers list in [REAL-PC-TEST.md](REAL-PC-TEST.md); the minimum, recommended and target table above kept up to date with every real-PC report. Real use of a 2005 to 2008 PC also needs the AHCI driver and USB 2 (EHCI) and USB 1 (UHCI, OHCI) keyboards, which come with the everyday drivers ([HANDOFF.md](HANDOFF.md), item 5) |

About **4 person-months**: builds and detection 2, old graphics and boards 2. The *Neo Retro i686* edition is not in the estimate.

See also [BUILD-ISO.md](BUILD-ISO.md), [SECURE-BOOT.md](SECURE-BOOT.md), [TEST-MACHINES.md](TEST-MACHINES.md), [FEATURES.md](FEATURES.md).

- **Windows stays the default** (S-162 fix): beside Windows, Neo's UEFI entry goes second; start Neo from the firmware's boot menu (F11 on ASRock and ASUS boards) or make it the default with `DUALBOOT FIRST NEO` (`DUALBOOT FIRST WINDOWS` takes it back). The Neo loader's menu: a clean screen, 10 seconds counted on screen, any key stops the count. Since step 757 (16 December 2026) it is a list like GRUB's: a light bar on the chosen entry, Up, Down, Home and End move it, Enter starts it, the number keys still start an entry at once; the entries are Neo, Neo text only, the boot self-test, Neo with restarts through the BIOS, Windows (when it is on the disk) and the UEFI firmware settings.

- **Update file** (step 690): copy `neo-update.tar` to a FAT32 or exFAT stick, start the installed Neo, plug the stick in and type `INSTALL UPDATE NVME FROM USB0:neo-update.tar` (`MOUNT` shows the stick). Every file is checked by SHA-256 before anything is written. The first time, the installed Neo must already know this command: update once from the S-163 stick (`INSTALL UPDATE NVME`).
