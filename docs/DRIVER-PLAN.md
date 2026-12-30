# Drivers: what comes first, native or Linux, and the gaps (steps 1260 to 1275)

[Srpski](DRIVER-PLAN.sr.md)

The owner asked (24 December 2026): *"Can Neo RTG and the Arc driver get priority if testing effects and parts of the GUI depends on them? Write in the missing steps anyway, there are many holes. Check the docs and steps for more gaps like this. Estimate how good it is to pull in Linux drivers, how much we gain by going native, and whether anything native is planned."* **Documentation only, nothing is coded.** All numbers are estimates.

## 1. What is native today, and what waits for Linux

| Area | Native in Fortress today (code) | Planned native | Through the Linux driver domain |
| --- | --- | --- | --- |
| Screen | GOP framebuffer, Neo RTG record, EDID, modes, Xe display read only (`gfx.rs`, `display.rs`) | **Intel Xe display engine**: mode set, tear-free flip, cursor, outputs (GRAPHICS G3, now step 1260) | 3D and Vulkan (Mesa with the GPU kernel driver), 1259, 1264 |
| Storage | NVMe (`nvme.rs`), AHCI/SATA (`ahci.rs`), FAT, exFAT, NTFS | the rest of 298 to 303, 339 to 344 | none needed |
| USB and input | xHCI, HID keyboards and mice | more classes | rare devices |
| Sound | HDA (`hda.rs`), USB Audio Class 1 and 2 (689) | HDMI audio | laptop DSPs (SOF, SoundWire, AMD ACP), step 638 |
| Network | Intel e1000 family (`net.rs`), 625 part 1 | 2.5 GbE where the chip is simple | **Wi-Fi** (iwlwifi and others with firmware), 10 GbE families |
| Bluetooth | adapters found and named (120) | | HCI stack and profiles 627, 628 |
| Printers, VR, cameras | IPP, PCL, UVC names | | HPLIP, Monado, rare webcams (712, 663) |

## 2. Linux drivers or native: the estimate

| Way | Cost (estimate) | Gain | Price |
| --- | --- | --- | --- |
| **Linux driver domain** (Genode's DDE Linux components; for what is not ported, a small Linux VM with the device passed through) | about 30 to 60 pm to bring the domain into Neo (inside the 5 350 pm base system), then about 1 to 4 pm per driver class | thousands of devices, Wi-Fi, Bluetooth, laptop sound, **3D and Vulkan through Mesa**, fixes from upstream every month | more memory (tens of MB per driver component), slower start of those devices, Linux is GPLv2 so it stays a separate component |
| **Native, display engine only** (Intel Xe first) | about 8 pm (GRAPHICS estimate, now 1260) | tear-free animation, high refresh, hardware cursor, two screens, HDR base, the desk without any Linux part | one card family at a time |
| **Native, simple devices** (NVMe, AHCI, xHCI, HID, HDA, e1000) | mostly done | fast start, small, easy to test, a still picture and a working desk with no Linux at all | each new chip family is our work |
| **Native Wi-Fi** (one family) | about 15 to 25 pm | small and fast | firmware rules, security fixes are ours, few chips |
| **Native full 3D for Arc** | more than 150 to 300 pm, and Mesa is still needed above it | none that Mesa does not give | **replaced (owner, 24 December 2026)**: native GPU kernel drivers under Mesa, steps 1267 to 1269, section 6 |

**First recommendation** (the owner then extended it, see section 6): native for everything the desk needs to start, to be tested and to look smooth (screen engine, storage, USB, input, built-in sound, wired network); the Linux driver domain for 3D, Wi-Fi, Bluetooth, laptop audio and rare devices. That gives the Amiga-like small core and the device list of Linux at the same time.

**About Genode and Intel graphics (to be checked when the move starts):** Genode has had Intel GPU 3D through Mesa since 2021 (Gen9 and newer, Gen12 in 22.11, newer integrated chips later), so the **integrated Intel graphics of the 1.0 targets (UHD 630, 10th generation)** should come almost ready. The **discrete Arc B580** uses the newer Xe kernel driver and its own video memory; that is new work, so 1259's Arc part is a low estimate.

## 3. Priority: yes, the Arc display first

Effects (425 to 435, 612), the soft look (696) and the Room (798) can already be drawn on the framebuffer, but without the native display engine they tear, stay at 60 Hz and cannot use the second screen. **Step 1260 moves to the top of group 1** and comes in the next coding round, before effects are tested on the WRX80. 3D is not needed for that test.

## 4. Steps 1260 to 1266: the holes we found

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1260 | **Neo RTG: the native Intel Xe display engine (Arc B580 first)**: mode set at 1920 x 1080 and the highest refresh, tear-free page flip on vblank, hardware cursor, a second output; the part of 336 that said *"native mode setting next"*, now its own step and **priority in group 1** | `GFX MODE SET`, `GFX VSYNC ON/OFF`, `GFX OUTPUTS` / Settings › Screen / `GFXMODE` | Picasso96 (Amiga, 1996); Linux atomic mode setting (2015) | 1.0, group 1 | 8 pm (moved out of the 20 pm of 333 to 336, not new) |
| 1261 | **Test effects and the GUI now, without 3D**: every effects profile measured on the framebuffer and on 1260, a tearing meter, a CI screenshot per look, `FX TEST` writes a short report for the test list | `FX TEST [profile]` / Settings › Effects › *Test* / `FXTEST$` | Amiga demo scene frame counters (1987); Mesa's piglit tests (2007) | 1.0, with 1260 | 1 pm |
| 1262 | **The move to Genode on seL4, as a step with milestones**: G1 each service through a `neo-rt` back end, G2 the whole desk on Genode in QEMU, G3 on the WRX80, G4 Fortress stays as the teaching kernel and the Revive fallback (decision 0001) | `ABOUT KERNEL` / About › *Kernel* / `KERNEL$` | Sculpt OS (Genode Labs, 2018) | 1.0 | in the 5 350 pm base (no new pm, it only gets a number and a place) |
| 1263 | **The Linux driver domain**: DDE Linux components for Wi-Fi (625 part 2), Bluetooth (627, 628), laptop sound (638), printers (712), VR (663) and the GPU kernel driver (1259, 1264); a small Linux VM with the device passed through for what is not ported; each driver in its own box, restarted alone if it fails | `DRIVERS DOMAIN`, `DRIVERS RESTART <name>` / Settings › This computer › *Drivers* / `DRIVERS$` | DDE Linux (Genode, 2009); Qubes OS driver domains (2012) | 1.0 | in the 5 350 pm base (about 30 to 60 pm of it) |
| 1264 | **Mesa for the integrated graphics of the 1.0 targets first**: Intel UHD 630 and other Gen9 to Gen12 chips through Genode's GPU path, then AMD Vega APUs; turns on 1256 for them; the discrete Arc stays in 1259 | `GFX 3D` / SysInfo › *Graphics* › *3D* / `GFX3D$` | Mesa (Brian Paul, 1993); Sculpt OS 3D (Genode, 2021) | 1.0 end | 3 pm |
| 1265 | **AHCI and SATA get their number**: the native AHCI driver that already exists (`fortress/src/ahci.rs`, used by `INSTALL` SATA 684 to 687) is written into the roadmap; port multipliers, NCQ and hot plug are the rest | `DISKS`, `DISKHEALTH` / Neo disk / `DISKS$` | Amiga trackdisk.device (1985); AHCI (Intel, 2004) | 1.0 | done in part (no new pm), the rest 1 pm |
| 1266 | **Driver map**: Settings › This computer and `DRIVERS` show for every device *native*, *Linux domain* or *none yet*, with the step that brings it; the same table in the docs is checked in CI | `DRIVERS MAP` / Settings › This computer › *Drivers* / `DRIVERS MAP$` | Device Manager (Microsoft, Windows 95, 1995); Amiga ShowConfig (1985) | 1.0 | 0.5 pm |
| | **Steps 1260 to 1266** | | | | **new: 5.5 pm** (1261, 1264, 1265 rest, 1266); 1260 moves 8 pm out of 333 to 336; 1262 and 1263 are in the base |

| Step | End user (on top) | Power user (underneath) |
| --- | --- | --- |
| 1260 | Smooth, sharp picture at the screen's best refresh | Modes, vsync, outputs from Neo DOS |
| 1261 | Effects look right on the first ISO | `FX TEST` report, frame times |
| 1262 | Nothing changes on the screen | Kernel and milestone shown in About |
| 1263 | Wi-Fi, Bluetooth and laptop sound just work | Each driver box can be seen and restarted |
| 1264 | 3D on ordinary Intel PCs | Driver and Vulkan version in `GFX 3D` |
| 1265 | SATA disks work | `DISKHEALTH`, NCQ, hot plug |
| 1266 | Sees what works on this PC | Full map with steps, checked in CI |

## 5. Other holes found in the docs (no new step needed, noted)

- Step 625 part 2 and steps 627, 628 read as if Wi-Fi and Bluetooth were native; they go through 1263 unless the chip is simple.
- Steps 333 to 336 (Neo RTG, 20 pm) held the native display engine without its own number; now 1260.
- The size table counted the Genode move and the driver domain only inside the 5 350 pm base, with no step; now 1262 and 1263 have numbers, the sum does not change.
- 3D for the discrete Arc depends on the Xe kernel driver in the driver domain, so 1259's Arc part (about 6 pm) is a low estimate; it will be re-estimated when 1263 starts.

## 6. The owner's rule and the native GPU and device steps (steps 1267 to 1275)

The owner decided (24 December 2026): *"Write in all the holes. Drivers: native for everything the desk needs to start and run smoothly, and for 3D as soon as it is possible. Linux for Wi-Fi, Bluetooth and rare devices, ideally native later, by the system, through self-optimisation. Arc native as soon as possible, and ideally NVIDIA and ATI by the end of 1.0."*

**The rule (adopted):** native for everything the desk needs to start and to be smooth, **and native 3D as soon as it is possible**; the Linux driver domain (1263) for Wi-Fi, Bluetooth and rare devices, and also as the **bridge for 3D** until the native GPU drivers exist; later the system itself moves devices to native drivers by **self-optimisation** (1270).

**What "native 3D" means here, to keep the cost sane:** we write the **GPU kernel side** ourselves (memory, command queues, firmware loading, display, power), as Fortress and later Genode components in Rust, and we keep **Mesa's user-space drivers** (ANV for Intel, RADV for AMD, NVK for NVIDIA) unchanged above it, through the same interface they use on Linux. Writing our own Vulkan drivers would cost many times more and give nothing Mesa does not give.

**Honest size:** these three GPU steps are the biggest driver work in the plan, about **180 to 300 pm** together (about 3 to 5.5 % more on 1.0). That is why NVIDIA and AMD are *"ideally by the end of 1.0"*: if they are late, they move to 1.1 without holding 1.0 back, and the Linux bridge keeps 3D working on them meanwhile.

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | Version | About |
| --- | --- | --- | --- | --- | --- |
| 1267 | **Native GPU kernel driver for Intel Arc (Xe2, Arc B580 first)**: video memory, GuC and HuC firmware, command submission, power; Mesa ANV and Iris on top; follows 1260 (display) and replaces the Linux bridge for Arc | `GFX 3D`, `GFX DRIVER NATIVE/LINUX` / SysInfo › *Graphics* › *3D* / `GFX3D$` | Picasso96 card drivers (Amiga, 1996); the Linux xe driver as reference (Intel, 2023) | 1.0, as soon as 1260 is done | about 60 to 100 pm |
| 1268 | **Native GPU kernel driver for current NVIDIA (Turing and newer)**: the GSP firmware does most of the work, so the kernel side is smaller; display, memory, channels; Mesa NVK on top | the same | Nova (Rust NVIDIA driver, Linux, 2024) and nouveau as reference | 1.0 end, ideally; else 1.1 | about 40 to 80 pm |
| 1269 | **Native GPU kernel driver for current AMD (RDNA 2 to 4)**: display (DCN), memory, rings, firmware, power; Mesa RADV and radeonsi on top | the same | the Linux amdgpu driver as reference (AMD, 2015) | 1.0 end, ideally; else 1.1 | about 80 to 120 pm |
| 1270 | **Native by self-optimisation**: the driver map (1266) records which Linux-domain drivers this PC uses; when a native driver exists, Neo offers it with a test and *Go back*; with the user's yes, an anonymous list *devices still on Linux* helps choose the next native driver; part of *Tuned for this PC* | `DRIVERS SUGGEST`, `DRIVERS USE NATIVE <device>`, `DRIVERS REPORT` / Settings › This computer › *Drivers* › *Use native* / `DRIVERS SUGGEST$()` | Windows Update optional drivers (Microsoft, 2000s); fwupd (Richard Hughes, 2015); Amiga DEVS: swapping (1985) | 1.0 (switching), 1.1 (report) | 2 pm |
| 1271 | **Wi-Fi through the Linux domain, as its own step** (was hidden in 625 part 2): Intel AX and BE, Realtek, MediaTek, Qualcomm with their firmware; WPA3; Settings › Network | `WIFI` / Neo › Network / `WIFI$` | DDE Linux (Genode, 2009) | 1.0 | 3 pm |
| 1272 | **Native Wi-Fi, first family** (Intel AX200 to BE200, the most common), chosen by 1270's list | the same | iwlwifi as reference (Intel, 2008) | 1.1 | about 15 to 25 pm |
| 1273 | **Bluetooth: native HCI over USB** (the standard part of 627, no Linux needed), the Linux domain only for chips that need vendor setup | `BT` / Settings › Bluetooth / `BT$` | BlueZ HCI as reference (2001) | 1.0, with 627 | in 627 (no new pm) |
| 1274 | **HDMI and DisplayPort sound, native**: the audio part of the Arc display engine and of HDA; picked in Settings › Sound › *Cards* (868) | `SOUND CARDS` / Settings › Sound / `SOUNDCARD$` | HDA HDMI codecs (Intel, 2004) | 1.0, after 1260 | 1 pm |
| 1275 | **2.5 GbE native**: Intel I225 and I226, Realtek RTL8125 (common on boards since 2019), next to e1000 | `NET` / Neo › Network / `NET$` | Roadshow (Amiga, 2005) | 1.0 | 2 pm |
| | **Steps 1267 to 1275** | | | | **1.0: about 185 to 310 pm** (1267 to 1271, 1274, 1275; 1268 and 1269 move to 1.1 if late); **1.1: 15 to 25 pm** (1272) |

| Step | End user (on top) | Power user (underneath) |
| --- | --- | --- |
| 1267 to 1269 | 3D works on Arc, then NVIDIA and AMD, with no Linux part | `GFX DRIVER NATIVE/LINUX` to compare, frame and power log |
| 1270 | Neo offers a better driver and can go back | The map, the switch per device, the optional report |
| 1271 | Wi-Fi works on most PCs | Firmware and driver per chip in the map |
| 1272 | Faster, smaller Wi-Fi on Intel cards | Native or Linux per card |
| 1273 | Bluetooth keyboards and pads just work | HCI log, vendor setup per chip |
| 1274 | Sound through the monitor or TV | Pick the output per program |
| 1275 | Fast wired network on new boards | Link speed and offloads in `NET` |

**Updated:** step 1259 is now the **bridge**: 3D through Mesa in the Linux domain, Arc first, until 1267 to 1269 replace it card by card. The line *"Native full 3D for Arc: not planned"* in section 2 is replaced by this section.
