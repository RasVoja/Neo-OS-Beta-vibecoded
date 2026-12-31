# Neo Boing Platinum OS 1.3: plan and reserved steps

**English** · [Srpski](ROADMAP-1.3.sr.md) · Plan, 23 December 2026

The owner asked (23 December 2026): *"Prepare plan for 1.3 (reserve steps)."* This page holds the plan for version 1.3 and the step numbers kept for it. Every number of work is an **estimate** (1 pm = 160 hours). Nothing on this page is coded yet.

## The rules for 1.3

| Rule | What it means |
| --- | --- |
| 1.2 first, then 1.3 | A new feature goes to 1.2 while 1.2 still has room. 1.3 holds what 1.2 cannot. |
| When is 1.2 full | When 1.2 passes **about 250 pm** in all (numbered steps plus agreed items without a step), the size of 1.1's numbered steps. Today 1.2 is about 216.75 pm (see below), so it still has room. |
| Games after the programs | Neo's own games are the theme of 1.3, because they need the programs of 1.0 to 1.2 to have grown first: Neo BASIC, NeoPhoto, Gramophone's Production, the Neo Guide, Treasury and the Brain profiles. |
| Grow programs, not new apps | The game tools live in programs that exist: the editor in the Neo BASIC IDE, the restyle filter in NeoPhoto, the shelf in Arcade. |
| DOS, GUI and BASIC | Every game feature is reachable from Neo DOS, from a window and from Neo BASIC. |
| Menus | Every game gets an icon in Arcade and an item in Neo menu › Games › Neo games and in the pull-down Arcade › Neo games. |
| Keys | Win is written as *Win* in text. **No shortcut and no default game key on Z or Y** (they swap places between the Serbian and English layouts). Default game keys: arrows or W A S D to move, Space for the main action, Ctrl for the second, Esc or P for pause. |
| Multiplayer | Every Neo game gets **LAN and internet play** where it fits, with no company server and no account (the owner, 24 December 2026; steps 1370, 1371, 1373) |
| Faithful to the model | When a game names a model under *Inspired by*, it plays like that model: the same view (first person, isometric, side-on), the same kind of controls (the mouse if the model used it, and always the keyboard as well), the same structure (rounds, days, shop, map) and the same pace. **Our own** code, art, names, music and text; nothing is taken from the original (the owner, 31 December 2026, after Arena 22: *"When we take a game as a model, we should stick to the model"*). Before a game is coded, the thread watches videos of the model and writes down what to keep. Every game is **a title of its own for serious development**: its graphics and concept are worked out in detail, a preview comes first (a picture, then a small demo), and the game grows step by step. An **old** model (1980s and 1990s) must be **surpassed**; from a **modern** model we take the best gameplay, with top-class graphics and sound (the owner, 31 December 2026). |
| SR and EN | Every game, menu and help page in Serbian (Cyrillic and Latin) and English from the first build. |

## How full is 1.2 today

| Part of 1.2 | About |
| --- | --- |
| Numbered steps in the size table of [ROADMAP-1.0.md](ROADMAP-1.0.md) | 77.5 pm |
| Added under that table: 794, 799, 800, 803, 804 (15.5), 838, 839 and 846 (6), 873 (1.5), 892 and 893 (4) | 27 pm |
| Brain uses of steps 901 to 918 for 1.2 (open PR #275) | 7 pm |
| Items that had no step, numbered on 23 December 2026: 1029 live language switching, 1030 Neo Studio, 1031 Neo Revive, 1032 ReactOS box, 1033 NBPOS on phones, 1034 export to Android and iOS, 1035 Gecko and Chromium, 1036 Steam entry, plus 1037 the assistant's personal adapter | 100.75 pm |
| BeOS and RISC OS ideas for 1.2: 1065 RISC OS in Arcade | 1.5 pm |
| Menus from the Amiga world, steps 950 and 951 (23 December 2026, [MENU-AMIGA-RESEARCH.md](MENU-AMIGA-RESEARCH.md)) | 3.25 pm |
| **1.2 in all** | **about 216.75 pm**, under the 250 pm line |

So 1.2 is close to full. From now on a large new feature (more than about 5 pm) goes to 1.3; small ones may still go to 1.2 while it stays under the line.

## Theme 1: Neo's own games (steps 924 to 940)

Indie-level games made in Neo itself, in **Neo BASIC** (small games and the learning examples) and in **Rust** (the bigger ones), with art and sound only from **CC0 and free licences**, restyled to the Neo look. The **Open Games Pack** of 1.0 (steps 560 to 565) and its native ports in 1.1 (steps 566 to 571, [GAMES.md](GAMES.md)) are the reference: 1.3 reuses their SDL back end, freeze key, saves and *How to play* pages instead of building them again.

### The first batch: a puzzle, a platformer and a shooter

| Game (working name) | Genre | Made in | Serbian angle | Inspired by |
| --- | --- | --- | --- | --- |
| **Dijana's Trail** (SR *Dijanin trag*) | Puzzle: turn tiles so the scent trail leads Dijana the basset to her bone; more dogs, bridges and one-way tiles in later levels | Neo BASIC (also the learning example) | Levels named after Belgrade streets and parks; Cyrillic and Latin hints | Pipe Mania (The Assembly Line, Amiga, 1989), Lemmings (DMA Design, Amiga, 1991) |
| **Forest Bane** (SR *Šumski Bane*) | 2D action platformer to explore (metroidvania), the game already named in [GAMES.md](GAMES.md) without a step; it gets its steps here | Rust on `neo-game.library` | Worlds in Fruška Gora, Tara, the Đerdap gorge and Stara planina, with local animals as friends and foes | **models: Hollow Knight** (Team Cherry, PC, 2017) **and Hollow Knight: Silksong** (Team Cherry, PC, 2025), owner, 31 December 2026; also Giana Sisters (Time Warp, Amiga, 1987) |
| **Sputnik 89** (working name) | Fixed-screen shoot 'em up in the Osternostalgie look: waves of enemies swoop in formation, power-ups and a shop between levels, as in its model | Rust on `neo-game.library` | East European space-age style, a Galaksija-style boot screen, the SPUTNIK egg of step 417 grows into the game | **model: Warblade** (Edgar M. Vigdal, Amiga, 1997; PC 2002), owner, 31 December 2026; also Chromium B.S.U. (free, Linux, 2000) |

Sputnik 89 is **our own clone of Warblade** (owner, 31 December 2026): the same kind of play, our own code, art, names, music and text; the licensed Warblade Neo port (1038) is dropped. Crystal and its Jewels mode (step 801) keep their own plan.

### Steps

| Step | What | Inspired by | About |
| --- | --- | --- | --- |
| 924 | **`neo-game.library`**: a fixed 60 Hz game loop, sprites, tile maps, scrolling, collisions, particles, sound through `neo-ahi.library`, gamepad, pause, saves in `DOCS:Games/`; in `LIBS:` like every shared part | AMOS (Europress, Amiga, 1990), Blitz Basic 2 (Acid Software, Amiga, 1993), SDL (1998) | 2.5 pm |
| 925 | **Game statements in Neo BASIC** (`SPRITE`, `TILES`, `HIT`, `PAD`, `SCORE`, bilingual like step 815) and **Neo DOS** `GAME LIST`, `GAME RUN <name>`, `GAME SCORES` (SR `IGRA`) | AMOS (1990), PICO-8 (Lexaloffle, 2015) | 1.5 pm |
| 926 | **Restyle to the Neo look**: NeoPhoto › Filters › *Neo game look* and `ASSETS RESTYLE`: the Neo palette, a dark outline, pixel scale 1x, 2x, 4x, Dijana's colours, the theme's own palette as an option | Grafx2 (free, 1996), Deluxe Paint palettes (Electronic Arts, Amiga, 1985) | 2 pm |
| 927 | **Licence check and credits**: `ASSETS IMPORT` and `ASSETS CHECK` accept only CC0, CC-BY, CC-BY-SA, OFL and GPL-compatible files, keep the source address, author and licence of every file, write the game's *Credits* page by itself; the check runs in CI. Sources: Kenney (CC0), OpenGameArt (CC0 and CC-BY filters), Quaternius (CC0), Freesound (CC0), Liberated Pixel Cup (CC-BY-SA, GPL) | the Debian free software guidelines (1997), REUSE (FSFE, 2017) | 0.5 pm |
| 928 | **Tile and level editor** in the Neo BASIC IDE (next to the window editor of step 866): paint tiles, place objects, test the level with one key (F5) | Tiled (2008), AMOS TOME (1990) | 2 pm |
| 929 | **Dijana's Trail**, the puzzle (see the table above): 60 levels, a hint button, a kids' mode with no timer | Pipe Mania (1989) | 2 pm |
| 930 | **Forest Bane**, the platformer: four connected worlds to explore (a metroidvania), fast combat, new moves that open new paths, a boss per world, benches as checkpoints, hand-drawn look, a gentle mode | Hollow Knight (2017) and Hollow Knight: Silksong (2025), the models | 3 pm |
| 931 | **Sputnik 89**, the shooter: five stages, weapons to collect, a two-player mode on one keyboard, a CRT look as an option | Warblade (Amiga, 1997), the model | 2.5 pm |
| 932 | **Neo games shelf** in Arcade and **high scores** per profile (`ENVARC:` of each profile; the kids' profile has its own list and no online scores) | Hall of Fame screens (1980s arcades) | 0.5 pm |
| 933 | **Controls for everyone**: any key or gamepad button can be moved (never to Z or Y by default), slow mode, colour-blind palettes, one-button mode, no flashing light mode | Xbox Adaptive Controller (Microsoft, 2018), Celeste assist mode (2018) | 1 pm |
| 934 | **Sound and music**: CC0 effects; music made in Gramophone's Production with the CC0 samples of step 872; the owner's own music | Protracker (Amiga, 1990), SFXR (2007) | 1 pm |
| 935 | **Make your own game**: a Neo Guide wizard (step 852) with three templates (puzzle, platformer, shooter) that opens a working game in the Neo BASIC IDE, plus a lesson series in *Learning with Neo* ([LEARNING.md](LEARNING.md)) | Game Maker (1999), Scratch (MIT, 2007) | 1.5 pm |
| 936 | **Pack and share**: a game becomes a `.neogame` package on the Treasury shelf (step 879); shared only through BBBS, chat or Hive and only with the maker's clear consent | itch.io (2013), Aminet (1992) | 1 pm |
| 937 | **Game tests in CI**: a recorded run is replayed frame by frame (`GAME TEST`), the result must match; the speed budget of step 919 covers the games | deterministic replays (Doom demos, id Software, 1993) | 0.5 pm |
| 938 | **ARM and touch**: on-screen controls for the touch desk of step 693, builds for the Raspberry Pi 5; untested until an ARM tester reports | Android touch controls (2010s) | 1 pm |
| 939 | **Shared with the Open Games Pack**: one SDL back end (566), the freeze key, `DOCS:Games/` saves for DeLorean and *How to play* pages (571) serve both the ports and Neo's own games, so nothing is built twice | HaikuPorts (2010s) | 0.5 pm |
| 940 | **Plan the next batch**: the second batch is now steps 948 to 971 (theme 2); this step keeps the list of what players and testers ask for next and gives it steps after 971 | | 0.25 pm |
| | **Games in all** | | **about 23.25 pm** |

## Theme 2: engine demos that grow into full games, more games, Orbit and Arena 22 in full (steps 941 to 949 and 960 to 971)

The owner, 23 December 2026, on the proposal [GAMES-1.3-PROPOSAL.md](GAMES-1.3-PROPOSAL.md): *"Yes all with engine demos growth to games in 1.3 (inspired by FFE, 21st century gladiator etc.)"*. So every item of the proposal is in 1.3, and every 2.5D or 3D demo comes first and grows into its full game. The kept steps 941 to 949 were used for this; steps 950 to 959 belong to the Amiga menus (PR #280), so the rest continues at 960.

**Demos first** (each a few minutes of play, in Arcade › Neo games › Demos, with its source as a learning example):

| Step | Demo | Engine | Grows into | Licence | About |
| --- | --- | --- | --- | --- | --- |
| 941 | **A. Harbour** (2.5D): an isometric Adriatic harbour, ships, trade by click, day and night | `neo-25dgui.library` (796) | Uskoks (963) | GPL-3.0, CC0 art | 0.75 pm |
| 942 | **B. Over the mountains** (2.5D): free flight over Tara and Durmitor height maps | Voxel Space in `neo-25dgui.library` | landing on planets in Orbit (970) | GPL-3.0; Copernicus DEM or SRTM height data with credit | 0.75 pm |
| 943 | **C. Corridor** (2.5D): a raycaster maze with doors and sprites in about 500 lines of Neo BASIC | `neo-game.library` (924) | the light mode of Block 70 (962), a lesson | GPL-3.0 | 0.5 pm |
| 944 | **D. Night road** (3D): hills at night, headlights, one chase car, the frame budget on screen | `neo-3dgui.library` (799) | Potjera (964) | GPL-3.0, CC0 models | 1 pm |
| 945 | **E. Block 70 room** (3D): one level of a Belgrade block of flats | ioquake3 (GPL-2.0) on the SDL back end (566) | Block 70 (962) | GPL-2.0, free textures (LibreQuake, licence to re-check, and CC0) | 1 pm |
| 946 | **F. Pinball table** (2.5D): one tilted table, real ball physics, the platinum Boing ball | `neo-game.library` + Box2D (MIT) | Cosmos Pinball (949) | GPL-3.0 + MIT | 0.75 pm |
| 947 | **G. Godot check** (3D): demo D's scene made in Godot to compare speed and work; decides Godot or `neo-3dgui.library` for the big 3D games | Godot 4 (MIT) in the Linux box | a decision for 964, 970, 971 | MIT | 0.5 pm |

The demos of Orbit and Arena 22 already exist as steps 804 and 803 (1.2, our own engine); 970 and 971 grow them into full games.

**Full games:**

| Step | Game | Genre | From demo | Inspired by | About |
| --- | --- | --- | --- | --- | --- |
| 948 | **Grandmaster** (SR *Velemajstor*) | Chess, Stockfish (GPL), 3D board when the desk has 3D | | Battle Chess (Interplay, Amiga, 1988), Chessmaster (1986) | 2 pm |
| 949 | **Cosmos Pinball** (SR *Fliper Kosmos*) | Pinball, several tables | 946 | Pinball Dreams (Digital Illusions, Amiga, 1992) | 3 pm |
| 960 | **School Bell** (SR *Školsko zvono*) | School adventure, ZX Spectrum style, questions from Neo School | | Skool Daze (Microsphere, ZX Spectrum, 1984) | 3 pm |
| 961 | **Midnight Poker** (SR *Ponoćni poker*) | Cards, 18+, adult profile only | | Video poker machines (1970s) | 1.5 pm |
| 962 | **Block 70** (SR *Blok 70*) | First-person shooter in a Belgrade block, light raycaster mode for old PCs | 943, 945 | **model: HROT** (Spytihněv, PC, 2023: a retro shooter in 1980s Prague), owner, 31 December 2026; also Quake (id Software, 1996) | 6 pm |
| 963 | **Uskoks** (SR *Uskoci*) | Naval adventure, Adriatic, 16th century: trade and sailing first | 941 | Pirates! (MicroProse, 1987) | 8 pm |
| 964 | **Potjera** (Pursuit) | Combat racer | 944 | **models** (owner, 31 December 2026): Chase H.Q. (Taito, arcade, 1988), **Chase H.Q. II: Special Criminal Investigation** (Taito, arcade, 1989), the early **Need for Speed** (EA, 3DO and PC, 1994) and **Carmageddon** (Stainless Games, PC, 1997); also Road Blasters (1987) | 14 pm |
| 965 | **Kolo** | Rhythm game on Gramophone's beat | | Frequency (Harmonix, 2001), StepMania (2001) | 2 pm |
| 966 | **Preferans and Remi** | Traditional card games, LAN | | KDE card games (Linux, 1990s) | 1.5 pm |
| 967 | **Kalemegdan** | Tower defence through the fortress's history | | Mindustry (2017), Kingdom Rush (2011) | 2.5 pm |
| 968 | **Dijana and the Lost Gramophone** (SR *Dijana i izgubljeni gramofon*) | Point-and-click adventure, Neo BASIC adventure kit | | Lucasfilm SCUMM games (1987 onward), ScummVM (2001) | 3 pm |
| 969 | **Trolleybus 28** (SR *Trolejbus 28*) | 2.5D driving puzzle on a Belgrade line | | Mini Metro (2015), OpenTTD (2004) | 2.5 pm |
| 970 | **Orbit, the full game** (SR *Orbita*): many star systems from the *Milanković* system on, landing on planets without a loading screen (demo 942), Newtonian flight and combat, missions, factions, trade, the ship *Galeb*; users add systems and ships | Space trading and combat | 804, 942 | Frontier: First Encounters (Frontier Developments, 1995) and its fan engine FFE/JJFFE (not used, it needs the original data), Frontier: Elite II (1993), Elite (1984), Oolite (2004) | 8 pm |
| 971 | **Arena 22, the full game**: a campaign of days in Belgrade in 2126 from the home arena at Belgrade Waterfront (as in Day One, 1378) to Ušće, Terazije and other Belgrade places, then real arenas in cities that have one (Pula, the Colosseum in Rome, Verona, Nîmes, Viminacium near Kostolac), all drawn by us; arena and background destructible in the fight (the owner, 24 December 2026); build and upgrade your fighting robot between days, a story, LAN co-op and duels, mod files | Arena combat | 803 | Trex Warrior: 22nd Century Gladiator (Thalion, Amiga and Atari ST, 1991) | 6 pm |
| | **Theme 2 in all** | | | | **67.25 pm** (demos 5.25, games 62) |

Items moved from 1.2 if 1.2 overflows (Neo Studio 1030, NBPOS on phones 1033, export to Android and iOS 1034) keep their numbers when they move. Warblade Neo (1038) is dropped; Sputnik 89 takes its place.

## Theme 3: menus from the Amiga world (steps 953 to 959)

The owner accepted steps 950 to 959 on 23 December 2026 (*"Yes, I accept, but 952 goes to 1.0"*): 952 is in 1.0, 950 and 951 in 1.2, and these seven in 1.3. Full rows, *Inspired by* and the Serbian angle are in [MENU-AMIGA-RESEARCH.md](MENU-AMIGA-RESEARCH.md), section 5.

| Step | What | About |
| --- | --- | --- |
| 953 | Menus by keyboard (Win+Right Alt), plain-menu bypass key | 0.75 pm |
| 954 | Richer items: submenus that fill when opened, programs add entries, icons, multi-select, exclusive groups, hints | 1.5 pm |
| 955 | Shadowed menus, 1 to 10 px and 1 to 100 %, by Effects profile | 1 pm |
| 956 | Custom menus, the look: style per look, separators, delay, background, animation, Prefs in two columns | 1.5 pm |
| 957 | Bar and menu bar hide after a time without use, back on mouse-over or Win | 1.5 pm |
| 958 | See-through bars instead of hiding | 0.75 pm |
| 959 | Focus mode in programs (Win+Shift+F) | 1 pm |
| | **Theme 3 in all** | **8 pm** |

## Theme 4: the games use the whole system (steps 1143 to 1158)

The owner, 23 December 2026: *"Add a plan for our native games, and work out how our games can use the abilities of the OS as much as possible."* Every Neo game is a citizen of the system: the hooks are built once in `neo-game.library` and every game gets them. Full rows, *Inspired by* and the game-by-game table are in [GAMES-OS.md](GAMES-OS.md).

| Step | What | About |
| --- | --- | --- |
| 1143 | Game profile of the system (refresh, CPU profile, game sound, *Do not disturb*, Bar hides) | 1 pm |
| 1144 | The game on its own screen, pulled down the Amiga way | 1 pm |
| 1145 | Freeze, save anywhere, rewind; saves in `DOCS:Games/` for DeLorean and Chronos | 1.5 pm |
| 1146 | Every game has a Lux port (ARexx way), mods as scripts, *Watch me* macros | 1.5 pm |
| 1147 | Game content as datatypes, Smart Drop into the level editor | 1.5 pm |
| 1148 | Dijana's hints and the Brain as companions, never playing for you | 1.5 pm |
| 1149 | Widgets: daily puzzle, *Your turn*, paused game on the Bar | 1 pm |
| 1150 | Music through Gramophone, media keys, your own music drives the game | 1 pm |
| 1151 | Second monitor for map and inventory, couch mode, video wall | 1 pm |
| 1152 | Together without accounts: LAN through the neighbourhood, Talk party, sharing with consent, *Play together remotely* | 2 pm |
| 1153 | Neo DOS and BASIC events (`ON RECORD`), `BLANKER GAME` | 0.5 pm |
| 1154 | Permission card per game, kids' play-time limits, the *Fair games* rule | 1 pm |
| 1155 | The game follows the system look, pointer, contrast, captions and language | 1 pm |
| 1156 | *How is this made?*: the source of BASIC games in the IDE, a lesson | 1 pm |
| 1157 | Medals, offline, per profile (since 24 December 2026 done by step 1385, [ACHIEVEMENTS.md](ACHIEVEMENTS.md)) | 0.5 pm |
| 1158 | *Neo native* badge and the game developer's checklist, checked in CI | 0.5 pm |
| | **Theme 4 in all** | **about 16 pm** |

Steps 1143 to 1150 come with the first batch (theme 1), the rest with the full games (theme 2).

Step 1143 (the game profile of Neo games) uses the system-wide Game mode of step 1187 ([ROADMAP-1.0.md](ROADMAP-1.0.md)): 1187 switches the system for any game, Neo, Arkada or Linux box; 1143 adds what only Neo games can tell the system.

## Ideas from WildOS and HarmonyOS (steps 1191, 1198, 1199)

The owner accepted steps 1185 to 1199 on 23 December 2026 (*"All, as proposed"*); these three are in 1.3. Full rows: [ROADMAP-1.0.md](ROADMAP-1.0.md), research and the Serbian angle: [WILDOS-HARMONYOS.md](WILDOS-HARMONYOS.md).

| Step | What | About |
| --- | --- | --- |
| 1191 | Continue on the other device (Quill, Voyager, Gramophone), only between your own paired PCs | 3 pm |
| 1198 | Tile programs without install, local only | 2 pm |
| 1199 | One program across a wall of screens, phones and tablets as pointers | 4 pm |
| | **In all** | **9 pm** |

## Theme 5: GEOS ideas for Commodore owners (steps 1074 to 1077)

Adopted on 23 December 2026 (the owner: *"We accept all"*), docs only. Ideas G9 to G12 of [GEOS-PROPOSAL.md](GEOS-PROPOSAL.md); G1 to G8 and the promotion steps are 1.1 and 1.2 steps 1066 to 1073, 1078 and 1079 in [ROADMAP-1.0.md](ROADMAP-1.0.md). They are here because 1.2 is close to full.

| Step | What | Inspired by (source, platform, year) | About |
| --- | --- | --- | --- |
| 1074 | **Page mode** in Quill (G9): master pages, text frames linked across columns and pages, text around pictures; templates for a school paper, a leaflet and a club bulletin in Cyrillic and Latin; Quill › View › Page, Neo DOS `QUILL PAGE` | geoPublish (Berkeley Softworks, Commodore 64, 1987); GeoWrite (GeoWorks Ensemble, PC, 1990) | 3 pm |
| 1075 | **Draw your own form** in Collection (G10): draw a card, fill in records, search by filling in the same card; ready forms for a school library, a pantry, a club; Serbian alphabet sorting; Collection › New › Own form, Neo DOS `FORM` | geoFile (Berkeley Softworks, Commodore 64, 1987, to be checked) | 1.5 pm |
| 1076 | **Any device as the pointer** in Prefs (G11): mouse, game pad or joystick, graphics tablet, touch, changed without a restart, one driver per device in `DEVS:`; Prefs › Pointer, Neo DOS `POINTER <device>` | GEOS input drivers for the 1351 mouse, joystick, light pen and KoalaPad (Berkeley Softworks, Commodore 64, 1986) | 1 pm |
| 1077 | **FreeGEOS in Arcade** (G12): an optional package, the PC GEOS office in DOSBox, started from Arcade › Office classics; Neo's Serbian translation sent upstream (787); Neo DOS `ARCADE FREEGEOS` | FreeGEOS (bluewaysw, Apache-2.0, 2016 onward); Breadbox Ensemble (2001 to 2009); GeoWorks Ensemble (GeoWorks, PC, 1990) | 1 pm |
| | **Theme 5 in all** | | **6.5 pm** |

## Theme 6: the real FilmCraft and PhotoCraft with the Neo GUI (steps 1324 to 1326)

The owner asked (24 December 2026): *"In 1.3 we should also offer the real FilmCraft and PhotoCraft with the Neo GUI."* Documentation only, nothing is coded. **FilmCraft** (video) and **PhotoCraft** (images) are ArtCraft's own programs (storytold/artcraft, written in Rust, MIT or Apache-2.0; in October 2026 FilmCraft was at 0.6 and PhotoCraft at 0.7, both alpha; checked again before work starts). Neo's own programs were renamed NeoFilm and NeoPhoto on 4 December 2026 so the names do not clash. **Names decided** (the owner, 24 December 2026): the rooms are shown as **FilmCraft** and **PhotoCraft** with *by ArtCraft*, in menus, About and Help.

**No new Neo program.** FilmCraft comes in as a **room inside NeoFilm** and PhotoCraft as a **room inside NeoPhoto**, the same way Krita is NeoPhoto's painting room (1207). Step **1027** in 1.1 stays: it brings the ArtCraft programs in their own look; these 1.3 steps give them the **Neo GUI**. NeoFilm Pro (Kdenlive, 1100) stays too; check 1101 now also asks whether FilmCraft can take over the Pro level.

**No cloud AI.** Only local editing ships. The generative features of ArtCraft Studio that need an account or a cloud model are not shipped and not linked; the only helper is the offline Neo Assistant (668 to 672), where it fits.

| Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | About |
| --- | --- | --- | --- | --- |
| 1324 | **FilmCraft with the Neo GUI, NeoFilm's FilmCraft room**: a Neo Kit front end (`neo-ui.library`) over FilmCraft's Rust engine, the Neo menu bar at the top, the Simple look and the levels Quick, Guided and Expert (1093, 1094, 1118), the dark *Editing Room* theme, Serbian Cyrillic and Latin, Win key shortcuts (none on Z or Y), files through datatypes and Cabinet, export through the video engine of 1097; projects go to and from Shotcut and Kdenlive through OpenTimelineIO (1099); the Serbian title pack (1096) works here too | NeoFilm › Room › *FilmCraft*; `FILM ROOM FILMCRAFT file`; `FILM "filmcraft", file$` | FilmCraft (ArtCraft, Rust, 2026); Kdenlive (KDE, Linux, 2002); MovieShop (Amiga, 1990s, to be checked) | 4 pm |
| 1325 | **PhotoCraft with the Neo GUI, NeoPhoto's PhotoCraft room**: layers, masks and adjustments in Neo Kit panels, the Simple look with the main actions in front and Expert one click away, Neo file dialogs and help, pens and tablets (1001, 635 to 654), Serbian menus, pictures straight from Album | NeoPhoto › Room › *PhotoCraft*; `NEOPHOTO PHOTOCRAFT file`; `PHOTO "photocraft", file$` | PhotoCraft (ArtCraft, Rust, 2026); GIMP (GNOME, Linux, 1996); ImageFX (Amiga, 1990s, to be checked) | 3.5 pm |
| 1326 | **Build, upstream and the check**: a native Rust build for x86_64 first (ARM builds, untested), drawing through Neo RTG and Vulkan where it can, otherwise in the Linux box; a no-cloud check (no account, no network call without asking); the Serbian translation and the Neo GUI patches offered upstream (787, 788); the newest release taken each round with 732; Treasury entry and *Inspired by* in About | Treasury › *FilmCraft and PhotoCraft*; `INSTALL ARTCRAFT`; `INSTALL "artcraft"` | Upstream as a standard way (Neo, 787 and 788) | 1.5 pm |
| | **Theme 6 in all** | | | **9 pm** |

**For the end user:** one click, *Room › FilmCraft* or *Room › PhotoCraft*, opens the same file in the Simple look. **For the power user:** the Expert level shows the full FilmCraft or PhotoCraft panel set and its own shortcuts. **Customization:** each room keeps its own look, panel layout and key set per profile (`ENVARC:film/filmcraft`, `ENVARC:photo/photocraft`). **Serbian angle:** the Serbian translation goes upstream to ArtCraft, and the *Yugo VHS* look and the Serbian titles of 1096 are in the FilmCraft room from day one.

## Theme 7: Epic Heroes, our own fantasy strategy game, and multiplayer for all our games (steps 1359 to 1374)

The owner chose (24 December 2026, option A): *our own game inspired by Master of Magic, for 1.3, with new rules and the Neo look and sound*; the same day: the name **Epic Heroes** (SR *Epski junaci*) with the **real names of the heroes of the Serbian epic poems**, and **LAN and internet multiplayer in 1.3 for all of Neo's own games**. Full plan, rules and open questions in [EPIC-HEROES.md](EPIC-HEROES.md). Documentation only, nothing is coded. You are a *zduhač*, the storm keeper of Serbian folklore, who gathers the epic heroes; weather fronts move over the map and storm keepers steer them, so hail on a rival's fields is the first quarrel. No code, data, text, picture or sound of the original game and no part of any decompilation: the people who write the game do not read it (clean room). Neo never ships the original or its data. The epic poems are public domain; our texts are our own.

| Step | Phase | What | About |
| --- | --- | --- | --- |
| 1359 | 1 Base | Our own rule book SR and EN, our own `.neotbl` tables, the clean-room rule, *Inspired by* and credits | 1 pm |
| 1360 | 2 World map | Hex map of Java (surface) and Nav (the world below), generator with a seed, springs, pits, fog, isometric view on `neo-25dgui.library` (796) | 3 pm |
| 1361 | 2 World map | Towns, four resources (food, ducats, power, renown), buildings, five peoples, unrest and feasts | 2.5 pm |
| 1362 | 2 World map | Weather fronts, steering, hail on fields, the fight in the clouds | 1.5 pm |
| 1363 | 3 Storm keeper and heroes | Your storm keeper: lineage, eleven points among five schools (Sky, Water, Woods, Hearth, Night), traits, research and casting of charms | 3 pm |
| 1364 | 3 Storm keeper and heroes | The **epic heroes with their real names** (Kraljević Marko and Šarac, Miloš Obilić, Banović Strahinja, Starina Novak, Relja Krilatica, Zmaj Ognjeni Vuk, the Jugovići, Kosovka devojka), units, the bestiary of Serbian folklore, items from the smithy, Dijana the scout | 2 pm |
| 1365 | 4 Battles | Tactical battles on a hex field with the map's terrain and weather, auto battle, retreat | 3.5 pm |
| 1366 | 5 Rivals | Computer rivals with characters, diplomacy, the Council (*Sabor*), the Great Storm and three ways to win; local only, no cloud AI | 3 pm |
| 1367 | 6 Look and sound | Neo style art (ours and CC0 restyled with 926), naïve art event pictures, Gramophone music with frula, gusle and tamburica, the storm in spatial sound (797) | 3 pm |
| 1368 | 7 Neo BASIC | Scenarios, events and mods in Neo BASIC, the map and scenario editor in the IDE (928), *Make your own scenario* wizard, `.neogame` for Treasury | 2 pm |
| 1369 | 8 Finish | Menus, icons, Help SR and EN, tutorial with Dijana, Kids' gentle mode, controls for everyone, hot seat, replay tests, x86_64 first (ARM untested) | 2 pm |
| 1370 | 9 Multiplayer, all games | `neo-netgame.library` on the LAN for every Neo game: finds games by itself, lobby, chat, lockstep sync, rejoin, spectators | 2.5 pm |
| 1371 | 9 Multiplayer, all games | Internet play without a company server: you host or run the Neo game server from Treasury, invite codes, NAT traversal and your own relay, encrypted links, no account and no cloud; Kids' profile only with a parent's yes and friends | 3 pm |
| 1372 | 9 Multiplayer | Multiplayer in Epic Heroes: 2 to 6 people, computer rivals fill seats, turns in order or at the same time, the Council between people, play by mail | 1.5 pm |
| 1373 | 9 Multiplayer, all games | The mode that fits each Neo game of 924 to 971 (co-op, duels, card tables, quiz night), *Play together* on the games shelf; every new Neo game is planned with multiplayer | 3.5 pm |
| 1374 | 10 Arcade | Bring your own original: the user's own copy of Master of Magic runs in DOSBox in Arcade in a Neo frame; Neo ships and downloads nothing of it; the decompilation is never used | 0.5 pm |
| 1465 | 11 Tributes | **Guests from Futilia in Epic Heroes** (the owner, 30 December 2026): the same tribute characters as in theme 9, in medieval dress: a travelling trader with a three-wheeled cart (*Only Fools and Horses*), an innkeeper who hides a holy relic in a sausage and a messenger who says everything twice (*'Allo 'Allo!*), a clerk of the court's *Department of Funny Walks* and a knight who will not admit a wound (*Monty Python's Flying Circus* and *Monty Python and the Holy Grail*), plus Jova Rumour and Whitey the Ox; random map events, only in our own words and drawings, under the *Jokes* switch, gentle in the children's profile | 0.25 pm |
| | | **Epic Heroes** 1359 to 1369 and 1372: 28 pm; **multiplayer for all games** 1370, 1371, 1373: 9 pm; **your own original in Arcade** 1374: 0.5 pm | |
| | | **Theme 7 in all** | **37.75 pm** (with the tributes 1465) |

Inspired by: Master of Magic (SimTex, published by MicroProse, MS-DOS, 1994); Master of Orion (SimTex, MS-DOS, 1993); Civilization (MicroProse, 1991); Heroes of Might and Magic (New World Computing, 1995); Populous (Bullfrog, Amiga, 1989); The Battle for Wesnoth (free, 2005); Kali (DOS, 1995); the Serbian folk belief about the *zduhač* (folklore); the Serbian epic poems (collected by Vuk Karadžić, 1814 to 1862). **Answered** (the owner, 24 December 2026, *"All three yes"*): the decompilation `ankrh/mom-matching-decomp` stays fully out; the original in Arcade with the user's own files is step 1374; the Kids' profile has only the gentle mode ([EPIC-HEROES.md](EPIC-HEROES.md), section 8).

**Models to watch before coding** (the owner, 31 December 2026, rule *Faithful to the model*): Master of Magic (SimTex, MS-DOS, 1994) and its **remake** Master of Magic (MuHa Games, published by Slitherine, PC, 2022), and the related **Master of Orion** (SimTex, MS-DOS, 1993; remake by NGD Studios, PC, 2016) for the turn rhythm, the empire screens and the research tree. Epic Heroes plays like them: a turn-based map of two worlds, cities, research of charms, heroes and tactical battles; our own rules, art, names and text.

## Theme 8: Neo awards in every game (steps 1385 and 1386)

The awards system of [ACHIEVEMENTS.md](ACHIEVEMENTS.md) (adopted 24 December 2026) starts in 1.0 with `neo-trophy.library`, the Trophy cabinet and Arena 22: Day One (1378 to 1382, 1388). In 1.3:

| Step | What | About |
| --- | --- | --- |
| 1385 | Every Neo game of 924 to 971 and later connects to `neo-trophy.library` through `neo-game.library`, 10 to 25 awards per game, each an icon with a name and a short line; **step 1157 (medals, offline) becomes this step** | 0.5 pm (the 0.5 pm of 1157 move here) |
| 1386 | Show your cabinet to a friend over LAN or the internet (1370, 1371) or as a picture, only if you choose; never a public list | 0.5 pm |

## Theme 9: Futilia, a strange country: a decision game and an adventure after Domanović, Nušić and Reiss (steps 1453 to 1464)

Adopted on 30 December 2026 (the owner chose option **F, both games**). The whole proposal, world, chapters, endings, rights and *Inspired by*: [SATIRE-GAME-1.3-PROPOSAL.md](SATIRE-GAME-1.3-PROPOSAL.md). Both games live in the same made-up country, **Futilia** (SR *Zaludija*); every scene and line is ours, the works are retold, not quoted; tributes to *Only Fools and Horses*, *Monty Python's Flying Circus* and *'Allo 'Allo!* only in our own words and under the *Jokes* switch.

**The look** (the owner, 31 December 2026): Futilia should look like **Dark Seed** (Cyberdreams, MS-DOS and Amiga, 1992) and dark modern adventures such as Sanitarium (DreamForge, PC, 1998), The Last Door (The Game Kitchen, PC, 2013) and Kentucky Route Zero (Cardboard Computer, PC, 2013 to 2020): dark, surreal, biomechanical offices and streets, heavy shadows and a dreamlike unease under the satire. Our own art in that mood; nothing from H. R. Giger or from those games.

| Step | What | Inspired by | About |
| --- | --- | --- | --- |
| 1453 | **Futilia as a shared world**: map, places (Lower Waitsby, Headburgh, Brandwick, Stillwater, Plainfield, Thereandback), institutions, characters, the country's dictionary in `РЕЧНИК` | Domanović, *Stradija* (1902) | 0.75 pm |
| 1454 | **Story, card and paper engine** on `neo-game.library` and the adventure kit of 968: paper folder, the *Seal* verb, conversation tone (by the law, through a connection, for the people), meters, the Doctor from Lausanne's notebook; Neo DOS `GAME RUN FUTILIA`, `GAME RUN BEWARE`; Neo BASIC `SCENE`, `TALK`, `FORM`, `CARD`, `METER`, `CHOICE` | Reigns (Nerial, 2016), SCUMM (Lucasfilm, 1987) | 1.75 pm |
| 1455 | **Adventure *Futilia: The Clerk and the Stamp***: prologue (grandfather's letter, the Thereandback border, the frame from *Stradija*) and chapters 1 and 2 in Lower Waitsby (*A Paper Without a Stamp*, *The Suspicious Person*); tributes to *Only Fools and Horses* and *'Allo 'Allo!* | Nušić, *The Suspicious Person* (1887), The Secret of Monkey Island (1990) | 1.5 pm |
| 1456 | Adventure, chapters 3 and 4 in Headburgh (*The Endless Corridor*, *The Ministry of Passions*, Marko from Epic Heroes as a guest); tribute to *Monty Python's Flying Circus* | Domanović, *The Abolition of Passions* (1898), Day of the Tentacle (1993) | 1.25 pm |
| 1457 | Adventure, chapters 5 and 6 (*Brandwick*, *Stillwater*, Plainfield) | Domanović, *Danga* (1899), *The Dead Sea* (1902) | 1.25 pm |
| 1458 | Adventure, chapter 7 (*The Leader and the Vote*), four endings (one hidden) and the Doctor from Lausanne's letters | Domanović, *The Leader* (1901), Discworld (1995) | 0.75 pm |
| 1459 | **Decision game *Beware of Yourselves***, act 1 *Stradija*: cards, Tuesday ministers, the decree on passions, the brand | Domanović, *Stradija* (1902), Reigns (2016) | 1.25 pm |
| 1460 | Act 2 *The Office*: desk, stamps, drawer, protection, inspector, Dijana sniffs | Nušić, *Protection* (1889), Papers, Please (2013) | 1.75 pm |
| 1461 | Act 3 *The Member of Parliament*: campaign, promises as cards, relatives after the win; LAN, internet (1370, 1371) and one keyboard for two candidates | Nušić, *The Member of Parliament* (1883), Democracy (Positech, 2005) | 1.75 pm |
| 1462 | *The Leader* epilogue, the Doctor from Lausanne's notebook through all three acts, endings of the decision game | Reiss, *Hear, Serbs!* (1928), Suzerain (2020) | 0.75 pm |
| 1463 | **Art, sound and text for both games**: about 30 adventure scenes and the decision game's town (our drawings, CC0 parts), the tavern from 966, SR Cyrillic and Latin + EN, Neo voice as an option, *Credits* page (927) with the works, the film *Neka čudna zemlja* (1988) and the BBC series | Deluxe Paint (1985) | 1.5 pm |
| 1464 | **For everyone**: Whitey the Ox's three-level hints, gentle and children's mode, *Neo School* reading (743-747), *Make Your Own Stradija* and *Make Your Own Chapter* in the Neo BASIC IDE (928), awards (1385), both games tested in CI (`GAME TEST`) | Celeste's assist mode (2018) | 0.75 pm |
| | **Theme 9 in all** | | **15 pm** |

## Size of 1.3

| Part | About |
| --- | --- |
| Theme 1: game tools and the first batch, steps 924 to 940 | 23.25 pm |
| Theme 2: demos and full games, steps 941 to 949 and 960 to 971 (971 +1 pm for the city arenas, 24 December 2026) | 68.25 pm |
| Theme 3: menus from the Amiga world, steps 953 to 959 | 8 pm |
| Check "keep or replace" for the free photo and video programs, step 1091 ([ROADMAP-1.0.md](ROADMAP-1.0.md), steps 1080 to 1091; added 23 December 2026) | 0.25 pm |
| Actors with components for the game tools, step 1142 ([ROADMAP-1.0.md](ROADMAP-1.0.md), lessons from Blueprints; added 23 December 2026) | 2 pm |
| Theme 4: the games use the whole system, steps 1143 to 1158 | 16 pm |
| Theme 5: GEOS ideas for Commodore owners, steps 1074 to 1077 | 6.5 pm |
| Ideas from WildOS and HarmonyOS, steps 1191, 1198, 1199 (added 23 December 2026) | 9 pm |
| Brain and Ask Neo together: your own knowledge packs and a shared shelf, steps 1171 and 1172 ([BRAIN-ASKNEO.md](BRAIN-ASKNEO.md), 23 December 2026) | 2.5 pm |
| Sculptor: Blender as an optional 3D package, step 1209 ([ROADMAP-1.0.md](ROADMAP-1.0.md), steps 1207 to 1210, the former Pro pack; added 23 December 2026) | 2.5 pm |
| Theme 6: the real FilmCraft and PhotoCraft with the Neo GUI, steps 1324 to 1326 (added 24 December 2026) | 9 pm |
| Closing help round of 1.3, step 1333 (it was the 3 pm help line, now numbered; 24 December 2026). Adopted 24 December 2026: more Amiga menu ideas 1341 (1.5 pm). NBPOS in a browser tab 1342 (3 pm), only a web demo in the 1.3 promotion, noted as an emulation; Neo on a real PC runs much faster, [ROADMAP-1.0.md](ROADMAP-1.0.md) steps 1327 to 1342 | 7.5 pm |
| Theme 7: Epic Heroes, our own fantasy strategy game, 1359 to 1369 and 1372 (28 pm), and multiplayer for all our games, 1370, 1371, 1373 (9 pm), your own original in Arcade, 1374 (0.5 pm), guests from Futilia, 1465 (0.25 pm, 30 December 2026) (added 24 December 2026, [EPIC-HEROES.md](EPIC-HEROES.md)) | 37.75 pm |
| Theme 8: Neo awards in every game, 1385, 1386 (1157 folds into 1385; net +0.5 pm, added 24 December 2026, [ACHIEVEMENTS.md](ACHIEVEMENTS.md)) | 0.5 pm |
| Theme 9: Futilia, a decision game and an adventure after Domanović, Nušić and Reiss, 1453 to 1464 (added on 30 December 2026, [SATIRE-GAME-1.3-PROPOSAL.md](SATIRE-GAME-1.3-PROPOSAL.md)) | 15 pm |
| **1.3 in all** | **about 208.5 pm** (about 3.7 % of 1.0, with theme 9, 1453 to 1464, and the tributes 1465, with FilmCraft and PhotoCraft 1324 to 1326, the closing help round 1333, 1341, 1342 and theme 7, 1359 to 1374); 236.75 to 281.75 pm if the three items move from 1.2 |

**Next free step number today: 1466** (1465 = guests from Futilia in Epic Heroes; theme 9, Futilia, takes 1453 to 1464, 30 December 2026; 1442 to 1452 are held by open PRs #386 and #387). Earlier: **1389** (1375 to 1377 are the menu groups, and 1378 to 1388 are the adopted awards, Arena 22: Day One and hover steps, [ACHIEVEMENTS.md](ACHIEVEMENTS.md); before that: **1375**) (theme 7, Epic Heroes, multiplayer and your own original in Arcade, takes 1359 to 1374, 24 December 2026; 1327 to 1343 are on main 1344 to 1352 are held by the Sente lessons, PR #316, and 1353 to 1358 by the AnduinOS ideas, PR #319). Before that: 1327 (theme 6 took 1324 to 1326). The older note: **next free step number after this page: 1200** (950 to 959 are the menus, theme 3 and [MENU-AMIGA-RESEARCH.md](MENU-AMIGA-RESEARCH.md)). Theme 4 takes 1143 to 1158, because 972 to 1142 were already taken by other pages and open pull requests on 23 December 2026, and 1159 to 1172 by the Brain and Ask Neo steps ([BRAIN-ASKNEO.md](BRAIN-ASKNEO.md)); 1173 to 1184 are taken by the Enforcer steps and 1185 to 1199 by the WildOS and HarmonyOS steps, so the next free number is **1200**.

See also: [ROADMAP-1.0.md](ROADMAP-1.0.md) (the size table of all versions), [GAMES.md](GAMES.md), [NEO-BASIC.md](NEO-BASIC.md), [LEARNING.md](LEARNING.md).
