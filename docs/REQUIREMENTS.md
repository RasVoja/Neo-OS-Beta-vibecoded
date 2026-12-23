# System requirements: Minimum, Optimal, Maximum

**English** · [Srpski](REQUIREMENTS.sr.md) · Plan, 29 November 2026.

> **Flies on every class.**

Neo Boing Platinum OS (NBPOS) Lite runs on ordinary **x86_64** PCs and **ARM (AArch64)** boards. It does not need any Neo hardware. This page sets three levels, **Minimum**, **Optimal** and **Maximum**, says what each level gives you, and explains how the system finds its level by itself and tunes itself to it.

**Status:** these are targets for Lite 1.0, not measurements. Today's ISO draws the desk on the boot loader's framebuffer (UEFI GOP or VBE), has no GPU driver and no sound driver yet ([STATUS.md](STATUS.md)). Items marked *(to be checked)* are not confirmed yet.

## 1. The three levels on x86_64

All numbers below are **estimates** for Lite 1.0, not measurements.

| | **Minimum** | **Optimal** | **Maximum** |
| --- | --- | --- | --- |
| **Processor** | **AMD Athlon 64 X2** (2005) or **Intel Core 2** (2006), two cores, x86-64 with SSE2/SSE3. This is the **absolute minimum**. | **AMD Zen 2** (Ryzen 3000, e.g. Ryzen 5 3600) or **Intel Core 10th generation** (e.g. i5-10400) | **AMD Threadripper class** (reference: Threadripper PRO 3945WX, 12 cores / 24 threads) or a **high-end Intel Core 10th generation** (Core i9-10900K, 10 cores, or Core i9-10980XE of the Core X 10000 line, 18 cores) |
| **Memory (estimate)** | **4 GB** (DDR2): desk, Neo programs and one or two Linux box programs; 2 GB only starts the desk from the stick | **16 GB** (DDR4): everything at once, Kdenlive 1080p–4K with proxy files; 8 GB works with fewer Linux box programs | **64 GB** (reference, DDR4-3200); **128 GB or more** for 4K/8K video, several Guests (virtual machines) and big builds |
| **Fastest storage of the class** | **SATA II SSD** (about 250 MB/s) on AHCI, or Ultra320 SCSI / SAS 3 Gb/s on workstations; IDE/PATA UDMA/133 hard disk works, slowly | **NVMe PCIe 4.0 SSD** (about 5–7 GB/s) on Zen 2 X570/B550; on Intel 10th gen desktop boards **NVMe PCIe 3.0** (about 3.5 GB/s), since those boards have no PCIe 4.0 | **NVMe PCIe 4.0** on WRX80/TRX40 (reference), several drives striped (about 20 GB/s and more); PCIe 5.0 drives on newer boards run at PCIe 4.0 there |
| **Graphics** | **OpenGL 2.1** through Mesa, on PCIe cards such as GeForce 6/7, Radeon X1000 or Intel GMA X3100 (with no driver: the boot framebuffer, VBE or GOP; the desk works, effects off) | **Vulkan 1.1 or newer**, or at least **OpenGL 3.3** where Vulkan is missing | **The newest Vulkan the driver offers** (Vulkan 1.4 today, *to be checked* per card); reference: **Intel Arc B580**, 12 GB |
| **Sound** | **Sound Blaster 16 level:** 16-bit stereo PCM, 44.1 kHz, MIDI through the software synthesiser with a small SoundFont | **Sound Blaster AWE32 level and newer:** wavetable MIDI with SoundFonts, 32 voices or more, reverb and chorus | **AWE64 / EAX / 5.1 level and above:** 64 MIDI voices or more, EAX-style rooms and 3D sound (OpenAL Soft), 5.1/7.1, low latency (ASIO-class high-end card, see below) |
| **Screen** | 1024×768 or 1920×1080, effects off | 1920×1080 | 4K, or several screens |
| **Start** | BIOS or UEFI | UEFI (BIOS also works) | UEFI, Secure Boot optional ([SECURE-BOOT.md](SECURE-BOOT.md)) |

**May start, not supported:** single-core 64-bit processors, AMD Athlon 64 and Opteron (2003), Intel Pentium 4 and Pentium D with EM64T (2004–2005). The kernel can start on them (x86-64 level 1), but they are below the minimum: nobody tests them and bugs found only there are not fixed first. **Cannot run at all:** 32-bit processors (P6: Pentium Pro/II/III, Pentium M, Core Duo/Solo, 32-bit Pentium 4, K6, Cyrix, Atom N270/N280), because the kernel is 64-bit only ([INSTALLER.md](INSTALLER.md), *Neo for Retro PC*).

**The reference for Maximum** is the project's own test PC: AMD Ryzen Threadripper PRO 3945WX (Zen 2, 12 cores / 24 threads), ASUS WRX80 Creator R2.0 board, 64 GB DDR4-3200, Intel Arc B580 (Battlemage, 12 GB), 1920×1080 as its preferred screen ([TEST-MACHINES.md](TEST-MACHINES.md)). A Zen 2 PC is also the reference for Optimal.

**Limits of today's kernel on old PCs:** installing to a disk needs NVMe for now (AHCI for SATA is planned, IDE/PATA and SCSI/SAS are steps 410–411 below); USB is xHCI only, so older boards need a PS/2 keyboard or the firmware's USB legacy mode; firmware that starts in x2APIC mode is not supported yet. 3dfx Voodoo, AGP and old PCI cards get no special support: framebuffer only, where the card's BIOS offers VESA modes.

### Three generations, three sets of classes

"Flies on every class" means the system is tuned for the **best of each generation**, not only for the newest PC. Optimisations and self-tuning profiles (section 5) are built for three generations of classes. Each generation has an entry class and a high class; the profile follows the generation, and the class inside it adds cores, memory and cache.

| Generation | Processors (entry → high class) | Memory (estimate) | Fastest storage of that generation | Graphics | Profile |
| --- | --- | --- | --- | --- | --- |
| **Old (2005–2011)** | Athlon 64 X2, Core 2 Duo → Phenom II X6, Core 2 Quad, first Core i7 (Nehalem) | 4 GB → 8–16 GB (DDR2/DDR3) | IDE/PATA UDMA/133 (133 MB/s) → SATA II (300 MB/s), first SATA SSDs (2008 on, about 250 MB/s); Ultra320 SCSI (320 MB/s) or SAS 3 Gb/s on workstations | OpenGL 2.1 – 3.3 | **Minimum** |
| **Middle (2012–2018)** | Core i3/i5 2nd–8th gen, FX, Ryzen 1000/2000 → Core i7/i9, Xeon E5, Threadripper 1000/2000 | 8 GB → 32 GB (DDR3/DDR4) | SATA III SSD (about 550 MB/s) → NVMe PCIe 3.0 (from about 2015, about 3.5 GB/s); SAS 12 Gb/s on servers | OpenGL 4.x, Vulkan 1.0–1.1 | **Optimal**, with lighter effects and cache (the *recommended* step) |
| **New (2019 on)** | Ryzen 3000+ (Zen 2), Core 10th gen → Threadripper / Threadripper PRO, Core i9 / Core X | 16 GB → 64–128 GB and more (DDR4/DDR5) | NVMe PCIe 3.0 (Intel 10th gen) / PCIe 4.0 (Zen 2, about 7 GB/s) → PCIe 5.0 (2022 on, about 14 GB/s), several drives | Vulkan 1.2–1.4 | **Optimal** (entry) and **Maximum** (high) |

Storage drivers per generation: NVMe works today; AHCI (SATA) is planned; IDE/PATA (legacy mode) and SCSI/SAS (LSI/Adaptec class, *to be checked*) are new steps 410 and 411. Until then, old disks are reached through the Linux box drivers or the system runs from the USB stick in memory.

## 2. The three levels on ARM (untested, unfixed)

**ARM status:** no developer has a Raspberry Pi 5 or another ARM board yet. Every ARM line below is a plan, **untested and unfixed**; the known kernel panic on the ARM branch ("unknown instruction" from EL1) is still open ([TEST-MACHINES.md](TEST-MACHINES.md)). ARM testers are very welcome.

| | **Minimum** | **Optimal** | **Maximum** |
| --- | --- | --- | --- |
| **Board / processor** | **Raspberry Pi 3** (Cortex-A53, ARMv8.0) or **Raspberry Pi 4** (Cortex-A72) | **Raspberry Pi 5** (Cortex-A76), 8 GB, and similar boards (RK3588 class) | The strongest ARM machines with open drivers: Ampere Altra / AmpereOne workstations, Snapdragon X laptops where Linux drivers exist (*to be checked*) |
| **Memory (estimate)** | 1 GB (Pi 3: desk and Neo programs only), 4 GB (Pi 4) | 8 GB (16 GB for video) | 32 GB or more |
| **Fastest storage of the class** | microSD, about 20–40 MB/s (Pi 3, USB 2.0 disks); SSD over USB 3.0, about 350 MB/s (Pi 4) | NVMe over PCIe 2.0 x1 on the Pi 5 (about 450 MB/s; PCIe 3.0 x1 about 900 MB/s, unofficial, *to be checked*); NVMe PCIe 3.0 on RK3588 boards | NVMe PCIe 4.0 on Ampere workstations |
| **Graphics** | OpenGL 2.1 through Mesa `vc4` (Pi 3) or `v3d` (Pi 4) (*to be checked*) | Vulkan 1.2 or newer through Mesa `v3dv` (Pi 5) (*to be checked*) | The newest Vulkan of a PCIe or built-in GPU with open drivers |
| **Sound** | SB16 level: HDMI or the 3.5 mm jack, stereo PCM, software MIDI | AWE32 level: wavetable MIDI with SoundFonts | AWE64 / EAX / 5.1 level, USB or HDMI multichannel |

**Three ARM generations:** **old** Pi 3 class (2016, Cortex-A53) → Minimum; **middle** Pi 4 / RK3399 class (2018–2019, Cortex-A72) → Minimum with light effects; **new** Pi 5 / RK3588 class (2022–2023, Cortex-A76) → Optimal; server-class ARM (Neoverse N1 and newer) → Maximum. The ARM build targets ARMv8.0 as its base, so a Pi 3 can start it; faster code for ARMv8.2 and newer is chosen by AutoTune ([FEATURES.md](FEATURES.md)).

## 3. Sound: what the Sound Blaster names mean here

NBPOS uses the Sound Blaster names as an easy **measure of what you hear**, the way PC games once did. It does not mean that a 1990s card is required, and today's PCs have no ISA slot. All sound goes through the **Sonic Weapon** sound system ([MUSIC.md](MUSIC.md)), which gives the same features on any modern sound chip (Intel HDA, USB audio, HDMI).

| Level | The original card | What it brought | What it did **not** have | How NBPOS gives it |
| --- | --- | --- | --- | --- |
| **Minimum: SB16** | Sound Blaster 16 (Creative, 1992, ISA) | 16-bit stereo sampling up to 44.1 kHz, FM synthesis (OPL3), MPU-401 MIDI port | No wavetable synthesis on the card itself | Stereo PCM on any chip; MIDI through FluidSynth with a small SoundFont; OPL3 through an FM emulator for old games |
| **Optimal: AWE32** | Sound Blaster AWE32 (Creative, 1994, ISA) | SB16 compatibility plus the **EMU8000** wavetable synthesiser: **32 voices**, **SoundFont** banks loaded into card memory (512 KB on board, more with SIMMs on full-length models), hardware reverb and chorus | **No EAX** (EAX came in 1998 with the PCI Sound Blaster Live!), no 3D positional sound, no 5.1 output, ISA only | FluidSynth with SoundFont 2 banks, 32 voices or more, reverb and chorus on |
| **Maximum: AWE64, EAX, 5.1** | Sound Blaster AWE64 (1996/97, ISA) for MIDI; Sound Blaster Live! (1998, PCI) for EAX; Live! 5.1 (2000) and Audigy (2001) for 5.1 | AWE64: **64 voices** (32 in hardware, 32 in software), SoundFont 2. Live!/Audigy: **EAX** environment effects, 5.1 output, later ASIO drivers for music programs | The AWE64 itself has **no EAX and no 5.1**: those are separate, later cards. No single card is "AWE64 + EAX + 5.1" | 64–256 FluidSynth voices, EAX-style rooms and 3D sound through **OpenAL Soft** (EFX), 5.1 and 7.1 over HDMI, USB or HDA, low-latency path through PipeWire / JACK |

**ASIO, the standard of high-end sound cards (confirmed 30 November 2026).** At the Maximum level the card is a high-end card with **ASIO** support: Steinberg's *Audio Stream Input/Output* standard (1997) for very low latency, used by studio and high-end cards (Creative Audigy and later, ASUS Xonar, RME, Focusrite and others). NBPOS supports ASIO **natively** (below), and also gives ASIO-class low latency (a few milliseconds) to every other program through **PipeWire and JACK**. The cards that work are the ones with Linux drivers (USB Audio Class cards almost always).

**Real old cards.** Native drivers for ISA Sound Blaster cards (SB16, AWE32, AWE64) are **not planned** for the system itself: they only fit very old boards. In the Arcade, DOSBox and 86Box/PCem **emulate** the SB16 and AWE32 for old games and demos ([GAMES.md](GAMES.md)). PCI Live!/Audigy cards may work later through the Linux box drivers (`snd-emu10k1`, *to be checked*).

### Native ASIO [lite] (added 2 December 2026)

NBPOS speaks **ASIO natively**: the ASIO 2 driver interface is part of the system, not only a bridge from Windows. A music program built for NBPOS opens an ASIO device directly, the same way it would on Windows, and gets the card's own buffers with no mixer in between.

- **Why it is possible:** in October 2025 Steinberg released the ASIO SDK under a dual licence, its own licence or **GPLv3**, so a GPLv3 system such as NBPOS can carry ASIO in its own code ([LibreArts](https://librearts.org/2025/11/steinberg-relicenses-vst3-and-asio/), [heise](https://heise.de/-10963451); exact SDK version and terms *to be checked* before coding). VST 3 moved to the MIT licence at the same time (VST 3.8), so music programs can load VST 3 plug-ins natively too.
- **How it works:** a *Neo ASIO* service in Sonic Weapon. It talks to the card through the low-latency path (ALSA direct in the Linux box first, the Fortress's own drivers later) and offers each card as an ASIO device with its real inputs, outputs, sample rates (44.1 to 192 kHz where the card has them) and buffer sizes (32 to 2048 samples). One program can take the card in **exclusive mode** for the lowest latency; everything else keeps playing through PipeWire when it does not.
- **Settings › Sound › ASIO:** the card, buffer size, sample rate, the round-trip latency in milliseconds (measured, not guessed), direct monitoring where the card has it, and *Give this card to one program only*.
- **Windows programs** in the Linux box use the same device through **WineASIO**, so Reaper, Cubase-class programs and others see one ASIO device whether they are native or not (*to be checked* per program).
- **Which cards:** every card with a Linux driver: USB Audio Class 2 interfaces (Focusrite, MOTU, Behringer, most class-compliant ones), RME HDSPe and Babyface (Linux drivers, *to be checked*), ASUS Xonar (`snd-oxygen` / `snd-virtuoso`), Creative Audigy and X-Fi (`snd-emu10k1`, `snd-ctxfi`). On a plain onboard HDA chip ASIO also works, with larger buffers.
- **On every level:** ASIO is there from Minimum on; the Maximum profile picks the smallest stable buffer by itself (it tries smaller ones and steps back after the first dropout).

**Inspired by:** Steinberg ASIO (Cubase VST, Windows and Mac OS, 1997), the low-latency standard of studio cards; JACK (Linux, 2002); AHI, one sound interface for every Amiga card (AmigaOS, 1996).

| Step | Work |
| --- | --- |
| 1048 | Neo ASIO service: the ASIO 2 interface from the GPLv3 SDK over Sonic Weapon's low-latency path; exclusive mode; one test program that records and plays back |
| 1049 | Settings › Sound › ASIO: card, buffer, rate, measured round-trip latency, direct monitoring; the Maximum profile finds the smallest stable buffer |
| 1050 | WineASIO bridge for Windows music programs in the Linux box; native VST 3 hosting for NBPOS music programs |

About **5 person-months**: the service 2.5, settings and buffer search 1, WineASIO and VST 3 1.5.

## 4. Graphics: what each level draws

- **Minimum, OpenGL 2.1:** the desk, windows and Dijana are drawn; shadows, blur and window animations are off; the Linux box programs draw with the software path (Mesa llvmpipe) when the card is too old. With no driver at all, the desk still works on the UEFI/VBE framebuffer, as today.
- **Optimal, Vulkan (or OpenGL 3.3):** all desk effects at 1920×1080 and 60 Hz; OpenGL programs run through Zink on Vulkan; D3D games through DXVK in the Linux box.
- **Maximum, newest Vulkan:** 4K or several screens with all effects, hardware video encoding, ray tracing where the card has it, GPU computing for previews and media.

**Effects by level and who draws them.** On Minimum the processor draws everything; from Optimal on, Neo RTG ([GRAPHICS.md](GRAPHICS.md)) hands the drawing to the graphics card. All are estimates.

| Effect | Minimum (processor draws) | Optimal (Neo RTG on the GPU) | Maximum (Neo RTG, newest Vulkan) |
| --- | --- | --- | --- |
| Window moves and screen drag (Amiga style) | Outline while dragging, solid on release | Solid windows at 60 Hz | Solid at the screen's full refresh rate (120 Hz and more) |
| Shadows, rounded corners, transparency | Off (flat edges) | On | On, softer shadows |
| Blur behind menus and the Bar | Off | On, light | On, full |
| Slide into the Bar, open and close animations | Off, or short and simple when the processor has room | On | On, smoother curves |
| Dijana's animation | Pixel art, few frames | Vector art, all frames | Vector art, all frames, at 4K |
| Wallpaper | Still picture | Still or slowly moving | Moving and live wallpapers |
| Thumbnails and previews | Made by the processor in the background, small | GPU-made, quick | GPU-made, also video previews |
| Video playback | Up to 720p–1080p by the processor (codec dependent) | Hardware decode where the card has it (H.264, HEVC, VP9) | Hardware decode and encode, also AV1 (Arc B580) |
| Several screens | One screen | Two screens | Several screens and a video wall |

The **Calm** level and *reduced motion* switch animations off on every level. Per part means a strong processor with an old card gets the Minimum graphics profile but the Maximum cores and cache profile.

The graphics plan itself (Vulkan 1.4 as the base, OpenGL through Zink, Glide as a retro mode, Neo RTG) is on its own page, [GRAPHICS.md](GRAPHICS.md).

## 5. Level detection and self-tuning profiles [lite]

At every start NBPOS **finds its level by itself** and picks a matching profile. The user never has to know the words "SSE2" or "Vulkan".

**What is checked (in under a second, before the desk):**
- **Processor:** CPUID on x86_64 (x86-64-v1, v2, v3 or v4; AVX2, AVX-512), the ID registers on ARM (ARMv8.0, v8.2 and newer), the number of cores and threads.
- **Memory:** total and free.
- **Graphics:** the framebuffer size, then (when a driver exists) the Vulkan version and the OpenGL version.
- **Sound:** the sound chips found, number of output channels, and whether the low-latency path is available.
- **Disk:** hard disk, SSD or NVMe, and its speed from a short read test.

**The three profiles** (one per generation, section 1). Each part can sit at a different level; the profile is set **per part**, and the desk shows the overall level as the lowest important one.

| Setting | Minimum profile | Optimal profile | Maximum profile |
| --- | --- | --- | --- |
| Screen | 1024×768 or 1920×1080 | 1920×1080 (the test PC default) | Screen's own size, up to 4K and several screens |
| Desk effects | Off (no shadows, blur or animations); Calm level high | All effects at 60 Hz | All effects, high refresh rate |
| Sound | Stereo, 44.1 kHz, 16 MIDI voices, small SoundFont | Stereo or 5.1, 48 kHz, 32–64 voices, reverb and chorus | 5.1/7.1, 48–96 kHz, 64–256 voices, EAX-style rooms, low latency |
| Cache | Small (thumbnails and help pages only) | Medium (thumbnails, previews, Linux box start cache) | Large (also video proxy files and precompiled programs) |
| Cores used | All cores, background work only when idle | All cores, background work at low priority | All cores and threads; heavy work (Kdenlive, compiling) spread over all of them |
| Linux box | Starts only when asked, small programs | Starts in the background after the desk | Started early; several boxes at once |
| AutoTune | Base build | x86-64-v3 / ARMv8.2 builds | x86-64-v3/v4 builds, PGO rebuild after a day of use |

**When the hardware changes** (new graphics card, more memory, a USB sound card) the level is checked again and a small note says what changed: *"New graphics card found. Desk effects are now on (Optimal)."* Nothing changes silently in the middle of work.

**The user can always override it:**
- **Settings › This computer › Level:** shows the level found for each part (processor, memory, graphics, sound, disk) with a green, amber or red mark, and a choice *Automatic* (the default), *Minimum*, *Optimal* or *Maximum*, for the whole system or for one part.
- **At start:** holding **Shift** in the boot menu offers *Start with the Minimum profile* (a safe start after a bad driver or setting).
- **In Neo DOS:** `LEVEL` shows the levels found; `LEVEL SET MINIMUM`, `LEVEL SET OPTIMAL`, `LEVEL SET MAXIMUM` or `LEVEL SET AUTO` changes it; `LEVEL SET SOUND MAXIMUM` changes one part. The choice is kept in `ENVARC:Level` and read at start into `ENV:Level` ([ADVANCED.md](ADVANCED.md)).
- **Per program:** a program's *Information* window can ask for a higher or lower profile for that program only (for example a game at Maximum on an Optimal machine).

**Inspired by:** Windows Experience Index (Windows Vista, 2007), which rated each part of the PC separately; *Adjust for best performance* in Performance Options (Windows 2000/XP, 2000–2001); automatic graphics presets in PC games and NVIDIA GeForce Experience "Optimise" (Windows, 2013); Android Go edition, a low-memory profile chosen by the device (Android 8.1, 2018); and the Sound Blaster names as a sound measure from DOS game setup screens (DOS, 1990s).

## 6. Coding steps and estimate

These steps follow the other planned steps; numbers 400 to 411 are kept for this work.

| Step | Work |
| --- | --- |
| 400 | Detection service: CPUID / ARM ID registers, cores, memory, framebuffer; result in `ENV:Level` |
| 401 | Neo DOS `LEVEL` command (show, `SET`, per part) and `ENVARC:Level` **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 402 | Settings › This computer › Level page with marks per part and the override choices **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 403 | Boot menu: Shift → *Start with the Minimum profile* **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 404 | Desk profile: screen size, effects on/off, Calm level, from the level **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 405 | Sound profile in Sonic Weapon: sample rate, channels, MIDI voices, SoundFont size, reverb, EAX-style rooms (OpenAL Soft) |
| 406 | Cache and cores profile: cache sizes, background work priority, Linux box start policy |
| 407 | Graphics detection once GPU drivers exist: Vulkan / OpenGL version, Zink, llvmpipe fallback |
| 408 | Hardware change check at start and the one-line note **First part coded (17 December 2026), REAL-PC-TEST 4by.** |
| 409 | ARM levels (Pi 3/4, Pi 5, strongest ARM), untested until an ARM tester reports |
| 410 | IDE/PATA disk driver (legacy mode) for old-generation PCs, beside the planned AHCI driver |
| 411 | SCSI/SAS driver (LSI / Adaptec class, *to be checked*) for old and middle-generation workstations |

About **8 person-months**: detection 1, `LEVEL` and Settings 1, desk and boot 0.5, sound profile 1, cache, cores and Linux box 0.5, graphics detection 0.5, ARM 0.5, IDE/PATA driver 1.5, SCSI/SAS driver 1.5. Each step with a boot test or a screenshot test. Demo and video: planned for a later milestone, per the render rule (only at milestones).

## Concept hardware (separate)

The Neo 500, 2000 and 4000 and the NeoPocket (concept hardware) are not part of these levels. Their planned specifications are only in [CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md).

See also [INSTALLER.md](INSTALLER.md), [GRAPHICS.md](GRAPHICS.md), [MUSIC.md](MUSIC.md), [FEATURES.md](FEATURES.md), [TEST-MACHINES.md](TEST-MACHINES.md).
