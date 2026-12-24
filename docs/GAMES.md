# Games in 1.0, 1.3 and later

**English** · [Srpski](GAMES.sr.md) · Plan, 27 November 2026

The owner asked to move the games, and as many earlier Pro features as possible, into the plan for ordinary PCs. Rule: a game goes into the plan if it runs in software on generic x86_64 or ARM hardware. Every game below runs in software on such hardware. Ready-made games, Arcade and the strategy shelf are **1.0**; Neo's own games are **1.3** ([ROADMAP-1.3.md](ROADMAP-1.3.md)). How well each class of game runs on a Raspberry Pi 5, an Intel Core 10th generation and an AMD Zen 2 PC is estimated in [FEATURES.md, section 4](FEATURES.md#4-performance-on-todays-hardware-estimate).

Taken from the Neo games page of the overview. "Original" means an original game of the genre; licensed games need the rights holder's written licence before they ship.

## Neo's own games [1.0, 1.3]

| Game | Genre | Source | Version and plan |
| --- | --- | --- | --- |
| Grandmaster | Chess | Original, Stockfish engine (GPL) | **1.3.** Engine plus Neo Kit board; 3D board only if the desktop has 3D, otherwise a flat board |
| Solitaire and Minesweeper | Classic pack (Solitaire, FreeCell, Hearts, Minesweeper) | Original, genre of the Windows classics | **1.0, from first start.** Smallest and cheapest; first game to ship |
| Crystal | Falling blocks, hexagonal | Original rules (Tetris is licensed) | **Later** (no step yet; its Jewels mode is 1.1, step 801). Sound and particles tied to music, from Gramophone |
| Cosmos Pinball | Pinball | Original | **1.3.** Software physics, several tables |
| Forest Bane | 2D platformer | Original | **1.3** (step 930). Colour 2D graphics |
| Block 70 | First-person shooter | Original, Quake engine (GPL) | **1.3** (step 962). Needs 3D in the Linux box or a native renderer |
| Uskoks | Naval adventure, Adriatic, 16th century | Original | **1.3.** Largest game; start with trade and sailing |
| Midnight Poker | Cards, 18+ | Original | **1.3, adult profile only.** Hidden from children's profiles ([KIDS.md](KIDS.md)); needs an age-checked profile |
| School Bell | School adventure, side view, ZX Spectrum style | **Original**, a homage to *Skool Daze* (Microsphere, 1984, ZX Spectrum) | **1.3.** Your own pupil in a school full of teachers and classmates who follow a timetable; instead of a catapult, you win by answering questions from Neo School (maths, languages, history) and by helping classmates. Spectrum look (8 colours, attribute clash as an optional filter), Spectrum-style beeper sound. Educational on purpose: the questions come from Neo School packs, teachers can add their own |
| Warblade Neo | Shoot 'em up | **Licensed**, rights holder named in the spec | **Not until the licence exists.** Original ran in a 68030 core; a software remake is possible once licensed |

## What the showcase meant, and what changes

In the specification each game also "showed a part of the hardware". On ordinary PCs every game runs in software or on the computer's own graphics card, so the line "Shows: …" is dropped from these documents (see the note at the end).

## Ready-made games for 1.0 [1.0]

Added 27 November 2026. These games already exist as free software for x86_64 and ARM Linux, so they do not wait for Neo games or Neo hardware. They run in the **Linux box** through **Flatpak** (Flathub), appear on the games shelf under a simple name with the "based on" line ([APP-NAMES.md](APP-NAMES.md)), and get only what Lock allows: their own save folder, sound, and network only when the game needs it. 3D games use Mesa (on old PCs its software renderer, slower but working).

| Shown as | Based on | Genre | Licence (to re-check) | Notes |
| --- | --- | --- | --- | --- |
| Kart | SuperTuxKart | Kart racing | GPL-3.0 | 3D; local split screen and network play |
| Empires | 0 A.D. | Historical real-time strategy | GPL-2.0+ code, CC BY-SA art | 3D; needs more memory, adult and teen profiles |
| Blocks | Luanti (formerly Minetest) | Block world building | LGPL-2.1+ code, CC BY-SA media | Kids' room version with a locked server list ([KIDS.md](KIDS.md)) |
| Bubbles | Frozen Bubble | Puzzle | GPL-2.0 | 2D, small, good for first start |
| Wesnoth | Battle for Wesnoth | Turn-based fantasy strategy | GPL-2.0+ | 2D; campaigns teach slowly, suits the Calm level |

## Arcade and emulators [1.0]

Arcade (emulators and boxes) runs these through Flatpak first and natively later. The user brings their own ROMs, disks and game files; Neo ships none.

| In Arcade | Based on | Licence (to re-check) | For |
| --- | --- | --- | --- |
| DOS box | DOSBox (DOSBox Staging as the candidate) | GPL-2.0+ | Old PC games and programs from DOS |
| Adventure box | ScummVM | GPL-3.0+ | Point-and-click adventures; many free games (Beneath a Steel Sky, Flight of the Amazon Queen) can be offered from the Treasury |
| Arcade machines | MAME (Multiple Arcade Machine Emulator), the standalone program first, the libretro core later | GPL-2.0+ as a whole; many source files also BSD-3-Clause | Coin-op arcade machines and many old computers and consoles, on x86_64 and ARM (Flathub has it). The user brings the ROMs; only ROMs whose owners allow free use are offered (the list on mamedev.org) |
| Retro box | RetroArch (libretro cores) | GPL-3.0; each core has its own licence | Consoles and home computers; only cores with a free licence are shipped |
| Classic Mac | from [SYSTEM7-REFERENCE.md](SYSTEM7-REFERENCE.md) | see there | The classic Mac emulators |
| Amiga | FS-UAE, from [AMIGA.md](AMIGA.md) | GPL-2.0+ | The Amiga emulator |
| ZX Spectrum | Fuse (the Free Unix Spectrum Emulator), standalone and as a libretro core | GPL-2.0+ | The Spectrum 48K, 128K and +3. Amstrad allows the Spectrum ROMs to be shipped with emulators, so this box works from the first start; many authors have released their Spectrum games for free distribution |

### The Arcade Hall: the launcher (added 29 November 2026)

Arcade gets a face worth sitting in front of: the **Hall**, a view inside Arcade, not a new program. It opens when Arcade starts and works the same with a mouse, a keyboard or a gamepad.

- **Big covers, like cartridges in a slot.** Every game is a large tile with its cover or marquee, the name, the year and the box it runs in. A row of tiles looks like the slots of a multi-game arcade cabinet; the chosen one comes forward a little.
- **A moving picture when you stop on a game.** Hover with the mouse or move the focus with the gamepad and the cover turns into a short silent clip of the game (the attract mode, or a snap the user made), with sound only after a moment and only if the user wants it. *Reduced motion* shows a still picture instead.
- **Shelves.** By genre (fighting, shoot 'em up, platform, puzzle, adventure, racing), by platform (arcade boards, Amiga, ZX Spectrum, DOS, consoles, Classic Mac), by number of players, by decade; *Favourites*, *Played lately* and *Not yet tried*. The Kids' room sees only the shelves the parent allows ([KIDS.md](KIDS.md)).
- **Quick search.** Start typing anywhere and the Hall narrows as you type; on a gamepad a letter wheel. `ARCADE "name"` in Neo DOS starts a game straight away.
- **The couch mode.** Neo + Enter makes the Hall full screen at 1920x1080 (or the monitor's own size) with large letters, for a TV across the room; the *Gaming* monitor profile can open it by itself ([MULTI-MONITOR.md](MULTI-MONITOR.md)).
- **It knows your games without the internet.** The Hall reads names, makers, years and players from MAME's own list and from the open libretro database, and covers and clips from the user's own folders; an online picture source is only an option the user turns on. Neo ships no ROMs, as above.
- **The engine is chosen for you.** The Hall starts every game in the right box (MAME, FinalBurn Neo, ScummVM, RetroArch, FS-UAE, Fuse; [MORE-IN-EACH.md](MORE-IN-EACH.md)), and the freeze key, saves and local high-score tables work the same everywhere.
- **Attract mode as a screen saver.** When the computer is idle, the Hall can play clips of the user's own games, one after another (`BLANKER ARCADE`), next to the Hidden Treasure savers ([EASTER-EGGS.md](EASTER-EGGS.md)).
- **A start of its own.** A short original start: the platinum Boing ball rolls in and Dijana pulls the curtain. No logo or sound from any console is used.

**Inspired by (platform, year):** the Neo Geo MVS game select and the Neo Geo AES console (SNK, 1990); the 3DO Interactive Multiplayer start screen (The 3DO Company, 1993); the Amiga CD32 start screen (Commodore, 1993); MAME front ends such as EmulationStation (2012) and Attract-Mode (2013); Steam Big Picture (Valve, 2012) for the couch mode. Names, pictures and sounds in the Hall are Neo's own.

**Fresh emulators, the Grunch way.** Arcade's emulators come through Renewal ([INSTALLER.md](INSTALLER.md)): the build service watches the upstream releases (MAME comes out about once a month), builds each one with the small Neo patches (the Neo Kit window, the freeze key, AutoTune builds per processor level), runs the test games, signs it and offers it as one line in *What is new*. This is automatic up to the tests; a release whose tests fail waits for a person. Because MAME's ROM sets change between versions, the Hall checks the user's ROM sets after an update and says plainly which games need a newer set, and the previous emulator version stays installed for one-click rollback. The user picks *Stable* (default) or *Newest*. Inspired by: Grunch (MorphOS, around 2012).

Coding steps 292 to 297, about 8 person-months ([PROGRESS.md](PROGRESS.md)). A demo page and a video are planned for when the Hall runs (render at a milestone).

### Console skins for the Arcade Hall (added 29 November 2026)

**Why** (Vojin, 29 November 2026): "give that kind of respect and support for consoles in the main OS too, and a separate skin that changes the look of the Arcade, including the Neo Geo but also the CDTV and CD32."

A **skin** changes only how the Hall looks: colours, the shape of the cover tiles, the title font, the small sounds and the short start. It is chosen **apart from the theme of the system**: a Neo Silver desk can open a Hall in Gold Cabinet. Everything here is **[1.0]**.

| Skin | What the Hall looks like | Inspired by (platform, year) |
| --- | --- | --- |
| **Platinum** (default) | Silver and white, the platinum Boing ball and Dijana | Neo's own |
| **Gold Cabinet** | Black and gold, cover tiles like the slots of a multi-slot cabinet, a big bold title font, same as the theme (G1 to G5, [THEMES.md](THEMES.md)) | Neo Geo MVS game select and Neo Geo AES (SNK, 1990) |
| **Silver Remote** | Black and silver, big calm tiles readable from the sofa, every action on the keys of a remote control (arrows, OK, back) | Amiga CDTV (Commodore, 1991) |
| **Blue Disc** | Deep blue, a disc that spins up when a game starts, hints in the four colours of the pad's face buttons | Amiga CD32 (Commodore, 1993) |
| **Lilac Pad** | Lilac and light grey, round tiles, L and R move between shelves | Super Famicom and Super Nintendo (Nintendo, 1990 and 1991) |
| **Turbo Black** | Black with a red (8-bit) or blue (16-bit) accent, sharp tiles that slide in quickly | Sega Master System (1985/1986) and Mega Drive / Genesis (Sega, 1988/1989) |
| **Night Cat** | Black and red-orange, heavy bevels, the keypad overlay shows shelves 1 to 9 and search on 0 | Atari Jaguar (Atari Corp., 1993) |

- **Where it is changed:** in Arcade, *Hall › Skin*, or `ARCADE SKIN "Blue Disc"` in Neo DOS. The theme of the system stays where it is, in *Settings › Look*.
- **Follow the shelf** (optional, off by default): the skin changes by itself with the shelf you open: the Neo Geo shelf in Gold Cabinet, the CD32 shelf in Blue Disc, the CDTV shelf in Silver Remote, and so on. *Reduced motion* turns the change into a plain fade.
- **A skin is a file**, like a theme: it can be shared, and a user's own skin is checked by the same contrast and brand check as a theme ([LOOK-AND-KIT.md](LOOK-AND-KIT.md), *Respecting console brands*).
- **The same start in every skin:** the platinum Boing ball rolls in and Dijana pulls the curtain, coloured to fit the skin. No console logo, boot sound or start jingle is ever used.
- **Matches the Neo CD player:** the CDTV and CD32 skins share their palettes with the Disc mode skins of Gramophone ([MUSIC.md](MUSIC.md), M7), so a disc and a game look like one family.

Inspired by (platform, year): the system themes of EmulationStation (2012); the Neo Geo MVS game select (SNK, 1990); the Amiga CDTV (1991) and CD32 (1993) start screens (Commodore). The names, pictures and sounds of every skin are Neo's own.

### Consoles in the whole system (added 29 November 2026)

Console games are known by the whole system, not only inside Arcade. Everything here is **[1.0]**, on ordinary x86_64 and ARM computers.

- **Known by their content.** Datatypes ([NETWORK-DATA.md](NETWORK-DATA.md)) know console files by what is inside them, not by the name: Super Nintendo cartridges (`.sfc`, `.smc`), Mega Drive and Master System cartridges (`.md`, `.gen`, `.sms`), Neo Geo sets (checked against MAME's own list), Jaguar cartridges (`.j64`, `.jag`), CD32 and CDTV disc images (`.iso`, `.cue`, `.chd`). The open libretro database names the game by its checksum, without the internet.
- **From Cabinet straight into the game.** A double click on a console game opens it in Arcade in the right engine; the right-click menu has *Play in Arcade* and *Add to shelf*. Cabinet shows a cover instead of a plain file icon when the user has one.
- **The engine per console** (licences to re-check; only engines with a free licence are shipped, the others are optional downloads from Treasury with the licence shown, as for FinalBurn Neo in [MORE-IN-EACH.md](MORE-IN-EACH.md), E2):

| Console | Engine shipped | Optional engine | Note |
| --- | --- | --- | --- |
| Neo Geo MVS, AES and CD | MAME (GPL-2.0+) | FinalBurn Neo (non-commercial licence) | The user brings the BIOS and the game sets |
| Super Nintendo / Super Famicom | bsnes (GPL-3.0) | Snes9x (non-commercial licence) | bsnes is the more exact one |
| Sega Master System | Gearsystem (GPL-3.0) | Genesis Plus GX (non-commercial licence) | |
| Sega Mega Drive / Genesis | BlastEm (GPL-3.0) | Genesis Plus GX (non-commercial licence) | Mega-CD only with the optional engine |
| Atari Jaguar | Virtual Jaguar (GPL-3.0) | | Not every game runs; the Hall says so plainly |
| Amiga CDTV and CD32 | FS-UAE (GPL-2.0+, [AMIGA.md](AMIGA.md)) | | Needs the user's own Kickstart and extended ROM (for example from Amiga Forever); AROS ROM as a free stand-in for some titles (to be checked) |

- **BIOS and firmware.** Neo ships none. Arcade checks the files the user brings by their checksum, says in plain words which one is missing and where it goes, and never downloads one from an unofficial source.
- **Controllers in the console's own layout.** Profiles for the Super Nintendo layout, Sega three-button and six-button pads, the Jaguar keypad, the CD32 pad and the CDTV remote are picked by themselves for USB and Bluetooth pads (and original pads through adapters). The map is shown as a drawing of the pad and can be changed in *Settings › Game controllers*.
- **A Consoles shelf** in the Hall, with a shelf per console; the Kids' room sees only the shelves the parent allows ([KIDS.md](KIDS.md)).
- **Where to change what:** the system's look in *Settings › Look*; the Hall's look in *Arcade › Hall › Skin*; pads in *Settings › Game controllers*; engines and BIOS folders in *Arcade › Consoles*.

Inspired by (platform, year): datatypes (AmigaOS 3.0, Commodore, 1992); RetroArch playlists and the libretro database (2010 on); EmulationStation (2012). Coding steps 379 and 380, with the looks in steps 376 to 378 and 381 ([THEMES.md](THEMES.md)). No PlayStation skin or support is planned (Vojin, 29 November 2026). A Hall page with the skin switcher and a video are planned for the milestone when the Hall runs.

### The ZX Spectrum heritage

Arcade (MAME and the retro boxes) is partly a homage to the home computers of the 1980s, and the **ZX Spectrum** most of all: in Yugoslavia and across Europe it was the first computer of a whole generation, often a home-made clone, with games loaded from cassette. *Skool Daze* (1984) and its sequel *Back to Skool* (1985) by David Reidy and Keith Warrington are the classic example: a school that lives by its timetable, with teachers who have names and habits.

- **School Bell** above is Neo's own original game in that genre, not a copy: its own school, its own characters, its own rules.
- **Pyskool** by Richard Dymond (GPL-3.0) is an open-source remake of *Skool Daze* and *Back to Skool* in Python. As far as we know it builds its graphics and sounds from the original game files, which are not free, so Neo can offer Pyskool in the Treasury but the user brings the game files, as with any ROM. His **SkoolKit** (GPL-3.0), a toolkit for taking Spectrum games apart, is a good tool for the Neo School course on how old games work.
- The Spectrum box (Fuse) can run the original *Skool Daze* when the user has a copy.

Programs under GPL-2.0-only or with other licences ship as separate programs, never merged into the system (the rule in [AMIGA.md](AMIGA.md)).

Downloading game and music files through **qBittorrent** is also a 1.0 app; see [MUSIC.md](MUSIC.md) (M2).

## Pursuit (working title "Potjera"): a combat racer for the full version (added 29 November 2026)

| Game | Genre | Source | Plan |
| --- | --- | --- | --- |
| **Potjera** (Pursuit) | Combat racer: chase and stop getaway cars on highways, in towns and mountain passes, with a turbo, ramps and a partner on the radio | **Original**: own cars, roads, characters and music; a homage to the genre, not a copy of any game | **Full version, later** (after Block 70). Software 3D through Neo Kit's 3D or the Linux box; a pixel-art mode with sprite scaling for older PCs; split screen for two players; Kids' room gets a version with no weapons, only catching up and a "tag" |

**Inspired by (platform, year):** the Chase H.Q. series (Taito, arcade, 1988; the 1992 sequels such as *Super Chase: Criminal Termination* and *Super H.Q.*, details to be checked) for the chase and the radio partner; Road Blasters (Atari Games, arcade, 1987) for driving with fuel and pickups. All names and art are Neo's own. About **14 person-months** (a game, counted apart from the system steps); it comes in **step 4** of the order below, after Block 70.

## Better strategy: OpenXcom and free strategy games (added 30 November 2026)

The owner asked whether the free games Neo gives out can get a deeper strategy game, and whether **OpenXcom** can come with its data files. Short answer: **OpenXcom itself is free (GPL-3.0) and Neo can ship it, but the data files of the original X-COM are not free and Neo cannot ship them; the user brings them from their own copy (Steam or GOG), and Neo ships fully free strategy games next to it.**

### OpenXcom: what it is and what it needs

| | |
| --- | --- |
| What | An open-source re-implementation of the engine of *UFO: Enemy Unknown* / *X-COM: UFO Defense* (MicroProse, 1994) and *X-COM: Terror from the Deep* (MicroProse, 1995): geoscape, base building, research and turn-based tactical battles |
| Licence | **GPL-3.0** (code); OpenXcom Extended (OXCE), the fork most big mods use, is also GPL-3.0 |
| Data files | **Needed and not free.** OpenXcom says it needs a "vanilla copy" of the original game ([openxcom.org](https://openxcom.org/?p=916)). The graphics, sounds, music and maps belong to the rights holder (today Take-Two / 2K; to be checked). The game is still sold (Steam, GOG), so it is not abandonware and Neo may **not** put the files in the ISO, in Treasury or on a mirror |
| Demo | A playable demo of *UFO: Enemy Unknown* existed in 1994 ([UFOpaedia, Demos](https://www.ufopaedia.org/index.php/Demos_(EU))); whether OpenXcom runs on demo data and whether the demo may be redistributed is **to be checked**. Until then: no demo in the package |
| Size and needs | Small: the engine is a few MB, the original data about 30 MB (UFO) and 60 MB (TFTD); 2D, runs on a Raspberry Pi 5 and on any Zen 2 or Intel 10th generation PC; big OXCE mods (The X-Com Files, Final Mod Pack) need more memory but still little. **[1.0] candidate** |
| Big mods | Most big mods (The X-Com Files, Final Mod Pack, X-Piratez) still **need the original data** under their own art; their licences differ mod by mod, so each one is checked before Treasury offers it (to be checked) |
| Related | **OpenApoc** (GPL-3.0) does the same for *X-COM: Apocalypse* (1997) and also needs the original CD data |

**In Neo:** OpenXcom ships as a ready-made game in Arcade under the simple name **"Defenders"** (based on OpenXcom), engine only, with the *Bring your game files* page below. It waits on the shelf with a grey cover and a key icon until the data is there.

### Arcade: "this game needs your own files"

Arcade and Grunch/Renewal treat every game that needs the user's own data the same way, whether it is OpenXcom, OpenApoc, Pyskool, a MAME ROM or a console BIOS:

1. **Neo ships only the free engine.** The engine is built, signed and kept fresh through Renewal like every emulator ([INSTALLER.md](INSTALLER.md)). Protected files are never shipped, mirrored or downloaded by Neo.
2. **A clear page in Arcade:** *"This game needs files from your own copy of X-COM: UFO Defense (Steam, GOG or the original CD). Neo cannot give them to you."* With three buttons: **Find them on this computer** (looks in the usual Steam and GOG folders, also in the Linux box), **Choose a folder or a CD/ISO**, **Where can I buy it?** (opens the shop page in the Browser, no affiliate links).
3. **Check, then copy.** Arcade checks the files against a list of names and checksums (the way MAME checks ROM sets), copies them into the game's own folder in `DOCS:Games/` (never into the system), and tells you plainly what is missing.
4. **Updates do not break it.** After a Renewal update of the engine, Arcade checks the files again; the previous engine version stays installed for one-click rollback.
5. **Backup knows.** DeLorean saves your saved games and, only if you tick it, the copied game files ([BACKUP.md](BACKUP.md)).

Inspired by: the OpenXcom data-folder setup (2010 on), the MAME ROM set audit (MAME, 1997 on), OpenRA's "install content from the original disc or freeware download" assistant (2010 on), and Debian's `game-data-packager` (2010s, year to be checked).

### Fully free strategy games (no outside data needed)

These ship as ready-made games through Flatpak like the table above. All licences are **to be re-checked** before release.

| Shown as | Based on | Genre | Licence (to re-check) | Size and version |
| --- | --- | --- | --- | --- |
| **Alien Invasion** | UFO: Alien Invasion | X-COM-style: geoscape, bases, research, turn-based squad battles in 3D | GPL-2.0+ code; data mostly GPL and CC BY-SA, packaged in Debian main | ~1.5 GB, 3D; **[1.0]** on Zen 2 and Intel 10th gen, slow on a Pi 5. The **fully free X-COM answer**; last release 2.5 (2016), so check how alive it is |
| **Galaxies** | FreeOrion | Turn-based space empire (4X) | GPL-2.0 code, CC BY-SA 3.0 content | ~300 MB; **[1.0]**, also on a Pi 5 |
| **Civilisation** | Freeciv | Turn-based empire building | GPL-2.0+ | Small, 2D; **[1.0]**, good first strategy, also on a Pi 5; web and network play |
| **Railways** | OpenTTD with OpenGFX, OpenSFX, OpenMSX | Transport and economy | GPL-2.0 (engine and the free graphics, sound and music sets) | Small, 2D; **[1.0]**, runs everywhere. The **model case**: it began needing the original *Transport Tycoon Deluxe* data and now ships with free sets of its own |
| **Settlers** | Widelands | Economy and building | GPL-2.0+ | ~400 MB, 2D; **[1.0]** |
| **Empires** | 0 A.D. | Historical real-time strategy | GPL-2.0+ code, CC BY-SA art | Already in the table above |
| **Wesnoth** | Battle for Wesnoth | Turn-based fantasy strategy | GPL-2.0+ | Already in the table above |
| **Warzone** | Warzone 2100 | Real-time strategy, near future | GPL-2.0+ (released by Pumpkin Studios / Eidos in 2004) | ~500 MB, 3D; **[1.0]** on Zen 2 and Intel 10th gen |
| **Tanks and worms** | Hedgewars | Turn-based artillery, funny | GPL-2.0 code, mixed free art | Small; **[1.0]**, family game |
| **Command** | OpenRA | Classic real-time strategy | GPL-3.0 engine | Needs the original *Command & Conquer* / *Red Alert* data, which EA released as **freeware** (2007/2008); OpenRA's own assistant downloads it, so Arcade only points to that assistant. Whether Neo may mirror those files is **to be checked**; until then it does not |

**Recommendation for the strategy shelf, in order:** Freeciv and OpenTTD first (smallest, run on a Pi 5), then UFO: Alien Invasion as the free X-COM, FreeOrion and Widelands, then OpenXcom ("Defenders") with *Bring your game files* for those who own X-COM.

### Neo concept games with LTDFM music (optional, separate package)

The owner's publisher **LTDFM** (LTDFM Music Global) may allow its music and cover art to be used in Neo games. This is a **plan, not a promise**, and it depends on a written agreement.

- **Separate package, not in the free ISO.** Music and art under the publisher's licence are **not free (not GPL or CC)**, so they come as their own optional package, e.g. *Neo Soundtrack Pack: LTDFM*, which the user installs on purpose. The GPL games and the ISO stay fully free; the games still play with free music without the pack.
- **What the agreement must say (to be checked with the publisher):** which tracks and pictures; may they be **redistributed for free** with the games; on which platforms (ISO extra, Treasury download, videos, demos); attribution text; how long; may they be streamed in videos and demos; what happens with artists' rights and collecting societies (e.g. SOKOJ in Serbia; to be checked).
- **Where it fits:** Neo's own games first: **Crystal** (sound and particles already follow the music), **Cosmos Pinball** (one table per album), **Potjera** (the radio in the car), **Forest Bane**, the Arcade Hall start and attract mode, plus *Gramophone* playlists for the games. The art (covers, posters) can become a Pinball table, a Crystal background set or a loading screen, always with the artist's name.
- **Credits in the game.** Every track shows *artist, title, LTDFM* in the game's music page and the end credits.

Inspired by: game soundtracks licensed from labels, e.g. *Wipeout* (Psygnosis, PlayStation, 1995) and *Tony Hawk's Pro Skater* (Neversoft, 1999); the free-game rule of keeping non-free content in a separate package (Debian main and non-free, 1990s).

Coding steps 560 to 565, about 5 person-months ([PROGRESS.md](PROGRESS.md)). A demo page and a video are planned for a milestone (no render now).

### Version 1.1: the games made at home in Neo (added 3 December 2026)

**Do the games need adapting?** For 1.0, no: every game in the Open Games Pack already exists on Flathub for x86_64 (most also for ARM) and runs unchanged in the Linux box. Neo only adds its own layer around them: the name on the shelf with the "based on" line, a "How to play" help page, permissions through Lock (own save folder, sound, network only when needed), gamepad mapping and the couch mode in the Arcade Hall, and the *Bring your game files* page for OpenXcom and OpenRA. 2D games (Freeciv, OpenTTD, Widelands, Wesnoth) run well at once; 3D games (UFO: Alien Invasion, Warzone 2100, 0 A.D.) need the graphics card in the Linux box, until then software drawing, slow.

**Version 1.1** makes them native, without the Linux box, steps 566 to 571, about 24 person-months:

| Step | What |
| --- | --- |
| 566 | A Neo back end for SDL2 and SDL3 on Neo Kit (window, keys, mouse, gamepad, sound): most open games use SDL, so they build with no change to their code |
| 567 | OpenGL and Vulkan for native games through Neo RTG (OpenGL through Zink); software drawing as the fallback |
| 568 | First native 2D ports: Freeciv, OpenTTD, Battle for Wesnoth, Widelands, Hedgewars, Frozen Bubble |
| 569 | Native 3D ports: UFO: Alien Invasion, Warzone 2100, SuperTuxKart, 0 A.D., FreeOrion |
| 570 | OpenXcom and OpenRA native with *Bring your game files*; ARM builds tuned for the Raspberry Pi 5 (untested until an ARM tester reports) |
| 571 | Neo touches in every game: Neo Kit file dialogs, the freeze key, saves in `DOCS:Games/` for DeLorean, Serbian translations checked and sent upstream, "How to play", the Arcade Hall tile |

Small Neo patches are offered upstream where the projects accept them, so the ports stay easy to update through Renewal.

Inspired by: the SDL ports to AmigaOS 4 and MorphOS (2000s), Haiku's native game ports through HaikuPorts (2010s), Steam's native Linux ports (Valve, 2013).

## Order

1. Ready-made games and Arcade through Flatpak, as soon as the Linux box runs (needs the Linux box, sound and the games shelf).
2. Solitaire and Minesweeper (needs Neo Kit and the desktop).
3. Grandmaster, Crystal, Cosmos Pinball, Forest Bane.
4. Block 70, Uskoks, Midnight Poker, then Potjera (Pursuit).
5. Warblade Neo only with a licence.
6. Strategy shelf: Freeciv and OpenTTD, then UFO: Alien Invasion, FreeOrion and Widelands, then OpenXcom ("Defenders") with *Bring your game files*; the LTDFM soundtrack pack only after a written agreement.
7. Version 1.1: native Neo ports of the Open Games Pack (steps 566 to 571).
8. Version 1.3: Neo's own games made in Neo BASIC and Rust (Dijana's Trail, Forest Bane, Sputnik 89, steps 924 to 940), engine demos that grow into games and the rest of the games above with Orbit and Arena 22 in full (steps 941 to 949 and 960 to 971) ([ROADMAP-1.3.md](ROADMAP-1.3.md)).
9. Version 1.3, theme 4: Neo games use the whole system (game profile, own screen, save anywhere, a port per game, datatypes, Dijana's hints, widgets, your own music, second monitor, LAN without accounts, fair-games rule), steps 1143 to 1158 ([GAMES-OS.md](GAMES-OS.md)).

Games use the same help rules as other programs ([HELP.md](HELP.md)): the simple name, the "based on" line, and a first page of "How to play".

## Concept hardware (separate)

> On the concept computers (Neo 500, 2000, 4000 and the NeoPocket handheld; concept hardware, not needed) each game would also show off a Neo chip or an FPGA core, and Arcade would get FPGA cores. None of this is needed for NBPOS; a build tuned for that hardware would only be an optimisation sub-version ([CONCEPT-COMPUTER.md](CONCEPT-COMPUTER.md)).

Steps (23 December 2026): the classic pack (Solitaire, FreeCell, Hearts, Minesweeper) and the Crystal base game are step **1019** in 1.0; Warblade Neo is step **1038**, 1.3, only once the licence exists, [ROADMAP-1.0.md](ROADMAP-1.0.md).
