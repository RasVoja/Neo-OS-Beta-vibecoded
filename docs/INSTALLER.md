# Installer and drivers: from the stick to the disk, and the right drivers

**English** · [Srpski](INSTALLER.sr.md) · Plan, 28 November 2026.

**Where we are today:** there is no installer yet. The ISO is a live system and writes nothing to a disk by itself ([BUILD-ISO.md](BUILD-ISO.md), section 6). The Fortress already starts a driver only when it finds its device (USB, NVMe, virtio, input), but nothing is downloaded or updated. This page plans both. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers.

## The NBPOS Installer [lite]

A graphical installer, started from the live desk (*Install on this computer*) or from the boot menu. Five screens:

1. **Language and keyboard** (Serbian Latin or Cyrillic, English UK or US, others).
2. **This computer:** what the hardware check found (processor, graphics, disks, network, sound) with a green, amber or red mark for each: works, works with a driver from Treasury, not yet supported. Nothing is installed if the disk itself is not supported.
3. **Where:** a picture of every disk as a bar of coloured partitions with names, sizes and what is on them (Windows, Linux, data, free space). Three choices:
   - **Beside Windows** (the default when Windows is found): use free space, or shrink a data partition the user picks (never the Windows system partition), with a slider and the size left for each;
   - **The whole disk** (only after typing the disk's name to confirm);
   - **By hand:** the partition editor (make, delete, resize, format, label), the same tool as the Disks program later.
4. **The plan:** one plain sentence per step (*Shrink "Data" from 900 GB to 700 GB. Make "Neo" 200 GB. Add a boot entry "Neo Boing Platinum OS"*), and the button **Do it**. Nothing is written before this.
5. **Done:** progress with time left, then *Restart*. The installer keeps an **undo record**: the boot entry and the Neo partition can be removed later from the live stick, and Windows is untouched.

**Rules, always:** never write to the Windows system partition or its EFI System Partition (a separate small Neo partition for the boot files when possible); show the plan before writing; ask for the disk's name before erasing anything; keep a log the user can read. On the reference PC (ASUS WRX80, NVMe, Windows 11 beside) this is the path to test first.

**Inspired by (platform, year):** Enhancer PartitionWizard (AmigaOS 4, 2010s) and the MorphOS installer (2002 on) for the simple guided style (details to be checked); HDToolBox (AmigaOS, 1990) for showing a disk as named partitions; GParted (2004) for the editor; the Ubuntu Ubiquity installer (2006) and macOS Boot Camp Assistant (2006) for *beside the other system* with a slider.

## Hardware check and driver offers [lite]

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

**Unique feature 20** ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)): the installer shows its whole plan in plain sentences and keeps an undo record that removes only what it added.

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

See also [BUILD-ISO.md](BUILD-ISO.md), [SECURE-BOOT.md](SECURE-BOOT.md), [TEST-MACHINES.md](TEST-MACHINES.md), [FEATURES.md](FEATURES.md).
