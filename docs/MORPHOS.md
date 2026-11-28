# MorphOS: ideas worth taking

**English** · [Srpski](MORPHOS.sr.md) · Plan, 28 November 2026.

**MorphOS** (first public releases from 2000, steady releases from 2002 on PowerPC Macs and Pegasos boards) is the Amiga-style system that kept the Amiga feel and made it fast and modern: the *Ambient* desktop, MUI programs, a quick start and a calm, consistent look. NBPOS already borrows much from the Amiga ([AMIGA.md](AMIGA.md)); this page lists seven everyday conveniences that MorphOS users love. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

Credits are given as fairly as we can. Where a detail of the MorphOS original still needs checking on a real MorphOS machine, the line says so; corrections are welcome as issues.

| # | Feature in NBPOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| M1 | **Mount an ISO by right-click** | Right-click an `.iso` (or `.img`, `.dmg`, `.adf`, `.hdf`) in Cabinet Pro › *Mount*: it appears as a disk icon with a name on the desk and in Neo DOS (`CD0:`), read-only by default; *Eject* unmounts. Datatypes recognise the image by its content, so a wrongly named file still works. No terminal and no password | MorphOS image mounting from Ambient (2002+) | Windows 8 double-click ISO (2012), macOS DiskImageMounter (2001), GNOME Disk Image Mounter |
| M2 | **Arcade Amiga wizard** | One guided setup for Amiga emulation in Arcade: find or buy legal Kickstart ROMs (or use the free AROS ROM), set up Workbench 3.1 or 3.2 from the user's own disks, pick a model (A500, A1200, A4000), add WHDLoad games from a folder, and save it all as one Arcade box. Nothing copyrighted ships with NBPOS | MorphOS community packs such as Chrysalis that set up emulation in one go (detail to be checked); Amiga Forever (Cloanto, Windows, 1997) | WinUAE and FS-UAE configuration wizards |
| M3 | **Gadget menus** | Right-click a window's close, zoom or minimise gadget for a small menu: *Minimise all others*, *Send to back*, *Full screen*, *Move to › Monitor 2*, *Keep on top*, *Roll up into title bar*. A long press does the same on touch | MorphOS Ambient window gadgets (as described by MorphOS users; detail to be checked) | Windows system menu on the title bar (1985), classic Mac WindowShade roll-up (Mac OS 8, 1997) |
| M4 | **A disk as a file** | Cabinet Pro shows each disk and partition as a file in `DEVS:Disks/` (`NVMe0.raw`, `USB1-part2.raw`); copy it to make a full backup image, copy an image onto it to restore. Always behind Lock and an explicit *Write to disk* confirmation that names the disk, its size and its model; the system disk is read-only here | MorphOS raw device access (detail to be checked); Unix device files and `dd` (1970s) | Linux `/dev/sdX`, macOS `/dev/diskN`, Raspberry Pi Imager |
| M5 | **Breadcrumb bar in Cabinet Pro** | Above the files, the path as buttons (`DH1:` › `Work` › `School` › `2026`); click one to jump back, drop a file on one to move it there, right-click one for its sibling folders | MorphOS Ambient drawer navigation bar (MorphOS has it; AmigaOS 4.1 needs Directory Opus for it) | Windows Vista Explorer (2007), GNOME Files, macOS Finder path bar |
| M6 | **Emulation in a window** | Every Arcade emulator can run in an ordinary window on the desk, scaled with sharp pixels, next to other programs, not only full screen; Neo + Enter switches. With screen drag ([AMIGA.md](AMIGA.md), A10) a full-screen Amiga can be pulled down to see the desk | MorphOS E-UAE on a public screen, `screen_type=public` (2000s) | WinUAE and FS-UAE windowed mode, RetroArch windowed mode |
| M7 | **Clipboard history (Collection)** | The last 50 copied items (text, pictures, files, links) on the Bar: click the clipboard icon or Neo + Shift + V, pick an item to paste it; pin items you use often; passwords from Keyring are never kept; *Clear* empties it. Off in the Kids' room unless an adult turns it on | MorphOS clipboard tools from the community (detail to be checked); Amiga ConClip and clipboard units (1990) | Windows clipboard history (2018), KDE Klipper, Ditto |

**Name:** in the early concept the clipboard history was called *Zbirka* (Collection). *Collection* is now the catalogue program for music, films and books ([EVERYDAY-APPS.md](EVERYDAY-APPS.md)), so the clipboard history is called **Clips** (SR: *Isečci*) from now on.

## Demo and video

`docs/html/en/demo/neo-morphos.html` (SR: `docs/html/sr/demo/neo-morphos.html`) with a tour, and a 0:36 video recorded from it, `docs/video/en/NBPOS-from-morphos-en.mp4` (SR: `docs/video/sr/NBPOS-iz-morphos-a-sr.mp4`), marked "plan, not yet coded".

## Coding steps and estimate

After step 214 ([MAP.md](MAP.md)):

| Step | Work |
| --- | --- |
| 215 | Mount an image by right-click: ISO 9660 and UDF reader in the Fortress (read-only), loop mounting in the Linux box, *Mount* and *Eject* in Cabinet Pro and Neo DOS (`MOUNT`, `EJECT`) |
| 216 | Breadcrumb bar in Cabinet Pro, with drop to move and sibling menus |
| 217 | Gadget menus on every Neo Kit window; the same menu on the title bar |
| 218 | Clips: clipboard history on the Bar, pinning, Keyring exclusion, Kids' room rule |
| 219 | Emulation in a window: windowed mode and pixel-sharp scaling for every Arcade emulator, Neo + Enter |
| 220 | Arcade Amiga wizard: ROM finder (Amiga Forever, AROS ROM), Workbench set-up from the user's disks, WHDLoad folder import, one Arcade box |
| 221 | A disk as a file: `DEVS:Disks/` raw images behind Lock, backup and restore with a named confirmation |

About **9 person-months**: image mounting 1.5, breadcrumbs 0.5, gadget menus 1, Clips 1, emulation in a window 1, the Amiga wizard 2.5, a disk as a file 1.5. Each step with a boot test or a screenshot test.

See also [FEATURES.md](FEATURES.md), [AMIGA.md](AMIGA.md), [GAMES.md](GAMES.md), [NETWORK-DATA.md](NETWORK-DATA.md).
