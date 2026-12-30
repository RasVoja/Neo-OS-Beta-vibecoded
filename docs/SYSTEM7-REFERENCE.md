# System 7 references: window look, fonts, and a Classic Mac emulator in Arcade

**English** · [Srpski](SYSTEM7-REFERENCE.sr.md) · Plan, 27 November 2026

The owner asked to take three things from the Kelsidavis/System7 project. Here is what it turned out to be, and what Neo does with each point.

## What Kelsidavis/System7 is

An open-source reimplementation of Apple Macintosh System 7 for modern x86 hardware, written in C, booted through GRUB2 and Multiboot2, under the MIT licence (as listed by public repository statistics). It describes itself as an experimental proof of concept, built with the help of a language model. It is **not a CSS project**.

Two cautions: it shows the Chicago bitmap font and a rainbow Apple logo, which are Apple's. Neo copies neither. Neo takes the behaviour and the spirit, as the specification says, never Apple's graphics, fonts or trademarks.

## 1. CSS for classic windows (title bars, radio buttons, check boxes, scroll bars)

The CSS libraries for this look are separate projects (for example system7.css). Their licences and the licences of the fonts they ship were not confirmed, so **no code or font is copied**. Instead `docs/assets/first-desk.css` is written from scratch for the First Desk theme: striped title bar, close and zoom boxes, one-bit radio buttons and check boxes, rounded buttons with a double border for the default, and one-bit scroll bars. `first-desk-demo.html` shows them. It is for documents, demos and the web page; the real system draws its theme in Neo Kit.

*Not yet looked at in a browser; check it before use.*

## 2. Font and icon style for documentation and demos

Neo has its own bitmap font, **"Neo System"**, in Serbian Latin, Cyrillic and English, plus its own pixel icons. **Version 0.1 is coded (25 December 2026, step 1397):** an 8x16 font made from DejaVu Sans Bold by `scripts/make-neo-system-font.py` (heavy strokes, tight spacing), drawn by the desk in the First Desk look. DejaVu is under the Bitstream Vera licence, which allows changed versions if they do not use the names Bitstream, Vera or DejaVu, so this one is called Neo System and ships with the OS. Chicago and Geneva are Apple's; Neo does not use them.

### Font licences checked (25 December 2026)

The owner asked: *"Check the licence of every font, whether we can also ship them with the OS."* These are the free recreations of the classic Mac fonts that projects like system.css use, and the fonts Neo already has.

| Font | What it recreates | Author | Licence | Ship with Neo? |
| --- | --- | --- | --- | --- |
| **DejaVu Sans, Sans Mono** (base of Neo System and the everyday desk font) | none, Neo's own base | Bitstream, DejaVu team | Bitstream Vera licence, DejaVu changes public domain | **Yes**, already in the OS; changed versions under another name |
| **Sysfont** | Chicago (scalable revival) | Arne Ekberg | SIL OFL 1.1 ([README](https://raw.githubusercontent.com/arnesava/sysfont/main/README.md)) | **Yes, legally**: OFL allows shipping and changes; the OFL text goes along, a changed version needs another name. Serbian letters not confirmed (the author says accents were guesswork); a Chicago look-alike, so only as an optional font in `FONTS:`, not as the system font |
| **ChiKareGo2** | Chicago 12 | Giles Booth | Creative Commons Attribution ([BitFontMaker2](https://www.pentacom.jp/pentacom/bitfontmaker2/gallery/?id=3780)) | **Yes, with credit** (name and licence in the About box and `FONTS:` notes); Latin only |
| **FindersKeepers** | Geneva 9 | Giles Booth | not confirmed (no licence found) | **No**, until the author confirms a licence |
| **ChicagoFLF** | Chicago | Casady & Greene (Robin Casady) | conflicting: often called public domain, but FontSpace lists it as freeware, non-commercial | **No**, unclear |
| **Monaco** (as shipped in system.css) | Monaco | Apple | Apple's font, no licence to ship | **No** |
| **Urban Renewal** (Athene, Liverpool, Los Altos, Sanfrisco, Valencia, Torrance, Parc Place) | Athens, London, Los Angeles, San Francisco, Venice, Toronto | Kreative Software | not stated on its page | **No**, until a licence is confirmed |
| **system.css** itself (the CSS, not its fonts) | System 6 controls | sakofchit | MIT | **Yes** for ideas and code with the MIT notice; its fonts each follow their own row above |

**Decision for 1.0:** the system font of First Desk is our own Neo System (1397). The owner said yes on 25 December 2026, so Sysfont (OFL) and ChiKareGo2 (CC BY) are in `FONTS:` (step 1398) with their licence and credits; nothing marked *No* ships. No font is called Chicago, Geneva or Monaco in Neo. Both licences allow our own versions with the Serbian letters (OFL under a new name, CC BY with credit): step 1406, *Neo Klasik*.

### The other fonts in `FONTS:` (step 1398, 25 December 2026)

The owner: *"Put in right away about ten more free and popular fonts with Serbian support, and Carlito and Caladea."* Checked with fontTools for every Serbian letter (Latin č ć đ š ž, the whole Serbian Cyrillic); "Serbian forms" means the font has its own Serbian (SRB) language forms, such as the Serbian italic б, г, д, п, т.

| Font | Licence | Serbian Latin and Cyrillic | Serbian forms | Packed size |
| --- | --- | --- | --- | --- |
| Noto Sans | SIL OFL 1.1 | yes | yes | 252 KiB |
| Noto Serif | SIL OFL 1.1 | yes | yes | 272 KiB |
| Open Sans | Apache 2.0 | yes | no | 111 KiB |
| Roboto | Apache 2.0 | yes | no | 177 KiB |
| PT Sans | ParaType Free Font License | yes | no | 217 KiB |
| PT Serif | ParaType Free Font License | yes | no | 162 KiB |
| IBM Plex Sans | SIL OFL 1.1 | yes | no | 81 KiB |
| Inter | SIL OFL 1.1 | yes | no | 220 KiB |
| Fira Code | SIL OFL 1.1 | yes | no | 137 KiB |
| JetBrains Mono | SIL OFL 1.1 | yes | no | 119 KiB |
| **Carlito** (metric-compatible with Calibri) | SIL OFL 1.1, Reserved Font Name "Carlito" | yes | yes | 261 KiB |
| **Caladea** (metric-compatible with Cambria) | Apache 2.0 | Latin only, **no Cyrillic** | no | 39 KiB |

All ship unchanged (only packed with raw deflate on BOOT:); `BOOT:fonts/LICENCES.txt` holds every copyright line and the full OFL and Apache texts. BOOT: grows by about 2 MiB, so its Neo Zen limit goes from 2 560 to 4 608 KiB. Drawing these fonts on the desk needs the outline renderer of 631, which now has priority.

## 3. A Classic Mac emulator in Arcade

Arcade picks the way to run a program, and the user picks the program. Classic Mac OS becomes one more system there, in the way the Amiga is run today.

| Emulator | Licence | Runs |
| --- | --- | --- |
| Basilisk II | GPLv2 | 68k Macs, System 7 to 8.1 |
| SheepShaver | GPLv2 | PowerPC Mac OS 7.5.2 to 9 |
| Mini vMac (also as a libretro core) | GPLv2 | Compact Macs, System 3 to 7.5 |
| Snow | MIT | 68k Macs (128K to Mac II) |
| Advanced Mac Substitute | to check | old Mac programs without Apple ROM or system software |

**Not shipped:** Apple ROM images and Apple system software. Most of these emulators need both. Arcade asks the user for their own copies and shows a plain explanation, and then runs the program as with any other system. Emulators ship as separate programs, per the licence rule in [AMIGA.md](AMIGA.md).

## Licence check (25 December 2026, step 1014)

The owner asked (25 December 2026): *"Check the licence and put it in the next coding step."*

| Question | Answer |
| --- | --- |
| Licence | **MIT**, from the repository's LICENSE file: *Copyright (c) 2025 Kelsi Rae Davis* (read 25 December 2026) |
| May Neo use it? | Yes, MIT code may go into GPLv3 code if the copyright line and the MIT text are kept (in THIRD_PARTY_NOTICES) |
| What holds us back | The README calls it an AI-assisted reverse-engineering project of Apple's System 7, and its screenshots show Apple's Chicago font and logo. The licence covers the author's own work, not anything taken from Apple |
| So | Step 1014 checks each file we would want, one by one: no Apple ROM or system code, no Apple fonts, icons, sounds or resources. Only files that pass are used, with the MIT notice. Until then nothing is copied; the behaviour is studied, as before |
| What could be useful | its 68K interpreter for Arcade, the Toolbox call list as a reference for behaviour, the boot fixes it documents (GDT, PIC cascade, UEFI ISO) as a check list for our own loader |

## Order

The CSS and the demo are ready now. The emulators come with Arcade, after the Linux box; Advanced Mac Substitute is worth testing first because it needs no Apple files.
