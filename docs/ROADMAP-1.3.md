# Neo Boing Platinum OS 1.3: plan and reserved steps

**English** · [Srpski](ROADMAP-1.3.sr.md) · Plan, 23 December 2026

The owner asked (23 December 2026): *"Prepare plan for 1.3 (reserve steps)."* This page holds the plan for version 1.3 and the step numbers kept for it. Every number of work is an **estimate** (1 pm = 160 hours). Nothing on this page is coded yet.

## The rules for 1.3

| Rule | What it means |
| --- | --- |
| 1.2 first, then 1.3 | A new feature goes to 1.2 while 1.2 still has room. 1.3 holds what 1.2 cannot. |
| When is 1.2 full | When 1.2 passes **about 250 pm** in all (numbered steps plus agreed items without a step), the size of 1.1's numbered steps. Today 1.2 is about 175 to 245 pm (see below), so it still has room. |
| Games after the programs | Neo's own games are the theme of 1.3, because they need the programs of 1.0 to 1.2 to have grown first: Neo BASIC, NeoPhoto, Gramophone's Production, the Neo Guide, Treasury and the Brain profiles. |
| Grow programs, not new apps | The game tools live in programs that exist: the editor in the Neo BASIC IDE, the restyle filter in NeoPhoto, the shelf in Arcade. |
| DOS, GUI and BASIC | Every game feature is reachable from Neo DOS, from a window and from Neo BASIC. |
| Menus | Every game gets an icon in Arcade and an item in Neo menu › Games › Neo games and in the pull-down Arcade › Neo games. |
| Keys | Win is written as *Win* in text. **No shortcut and no default game key on Z or Y** (they swap places between the Serbian and English layouts). Default game keys: arrows or W A S D to move, Space for the main action, Ctrl for the second, Esc or P for pause. |
| SR and EN | Every game, menu and help page in Serbian (Cyrillic and Latin) and English from the first build. |

## How full is 1.2 today

| Part of 1.2 | About |
| --- | --- |
| Numbered steps in the size table of [ROADMAP-1.0.md](ROADMAP-1.0.md) | 77.5 pm |
| Added under that table: 794, 799, 800, 803, 804 (15.5), 838, 839 and 846 (6), 873 (1.5), 892 and 893 (4) | 27 pm |
| Brain uses of steps 901 to 918 for 1.2 (open PR #275) | 7 pm |
| Agreed items without a step (live language switching, Neo Studio, Neo Revive, ReactOS box, Lite on phones, export to Android and iOS, Gecko and Chromium, Steam entry) | 64 to 131 pm |
| **1.2 in all** | **about 175 to 245 pm**, just under the 250 pm line |

So 1.2 is close to full. From now on a large new feature (more than about 5 pm) goes to 1.3; small ones may still go to 1.2 while it stays under the line.

## Theme 1: Neo's own games (steps 924 to 940)

Indie-level games made in Neo itself, in **Neo BASIC** (small games and the learning examples) and in **Rust** (the bigger ones), with art and sound only from **CC0 and free licences**, restyled to the Neo look. The **Open Games Pack** of 1.0 (steps 560 to 565) and its native ports in 1.1 (steps 566 to 571, [GAMES.md](GAMES.md)) are the reference: 1.3 reuses their SDL back end, freeze key, saves and *How to play* pages instead of building them again.

### The first batch: a puzzle, a platformer and a shooter

| Game (working name) | Genre | Made in | Serbian angle | Inspired by |
| --- | --- | --- | --- | --- |
| **Dijana's Trail** (SR *Dijanin trag*) | Puzzle: turn tiles so the scent trail leads Dijana the basset to her bone; more dogs, bridges and one-way tiles in later levels | Neo BASIC (also the learning example) | Levels named after Belgrade streets and parks; Cyrillic and Latin hints | Pipe Mania (The Assembly Line, Amiga, 1989), Lemmings (DMA Design, Amiga, 1991) |
| **Forest Bane** (SR *Šumski Bane*) | 2D platformer, the game already named in [GAMES.md](GAMES.md) without a step; it gets its steps here | Rust on `neo-game.library` | Worlds in Fruška Gora, Tara, the Đerdap gorge and Stara planina, with local animals as friends and foes | Giana Sisters (Time Warp, Amiga and C64, 1987), SuperTux (free, Linux, 2003) |
| **Sputnik 89** (working name) | Side-scrolling shoot 'em up in the Osternostalgie look | Rust on `neo-game.library` | East European space-age style, a Galaksija-style boot screen, the SPUTNIK egg of step 417 grows into the game | Project-X (Team17, Amiga, 1992), Chromium B.S.U. (free, Linux, 2000) |

Warblade Neo stays out until its licence exists ([GAMES.md](GAMES.md)). Crystal and its Jewels mode (step 801) keep their own plan.

### Steps

| Step | What | Inspired by | About |
| --- | --- | --- | --- |
| 924 | **`neo-game.library`**: a fixed 60 Hz game loop, sprites, tile maps, scrolling, collisions, particles, sound through `neo-ahi.library`, gamepad, pause, saves in `DOCS:Games/`; in `LIBS:` like every shared part | AMOS (Europress, Amiga, 1990), Blitz Basic 2 (Acid Software, Amiga, 1993), SDL (1998) | 2.5 pm |
| 925 | **Game statements in Neo BASIC** (`SPRITE`, `TILES`, `HIT`, `PAD`, `SCORE`, bilingual like step 815) and **Neo DOS** `GAME LIST`, `GAME RUN <name>`, `GAME SCORES` (SR `IGRA`) | AMOS (1990), PICO-8 (Lexaloffle, 2015) | 1.5 pm |
| 926 | **Restyle to the Neo look**: NeoPhoto › Filters › *Neo game look* and `ASSETS RESTYLE`: the Neo palette, a dark outline, pixel scale 1x, 2x, 4x, Dijana's colours, the theme's own palette as an option | Grafx2 (free, 1996), Deluxe Paint palettes (Electronic Arts, Amiga, 1985) | 2 pm |
| 927 | **Licence check and credits**: `ASSETS IMPORT` and `ASSETS CHECK` accept only CC0, CC-BY, CC-BY-SA, OFL and GPL-compatible files, keep the source address, author and licence of every file, write the game's *Credits* page by itself; the check runs in CI. Sources: Kenney (CC0), OpenGameArt (CC0 and CC-BY filters), Quaternius (CC0), Freesound (CC0), Liberated Pixel Cup (CC-BY-SA, GPL) | the Debian free software guidelines (1997), REUSE (FSFE, 2017) | 0.5 pm |
| 928 | **Tile and level editor** in the Neo BASIC IDE (next to the window editor of step 866): paint tiles, place objects, test the level with one key (F5) | Tiled (2008), AMOS TOME (1990) | 2 pm |
| 929 | **Dijana's Trail**, the puzzle (see the table above): 60 levels, a hint button, a kids' mode with no timer | Pipe Mania (1989) | 2 pm |
| 930 | **Forest Bane**, the platformer: four worlds, a boss per world, checkpoints, a gentle mode | Giana Sisters (1987) | 3 pm |
| 931 | **Sputnik 89**, the shooter: five stages, weapons to collect, a two-player mode on one keyboard, a CRT look as an option | Project-X (1992) | 2.5 pm |
| 932 | **Neo games shelf** in Arcade and **high scores** per profile (`ENVARC:` of each profile; the kids' profile has its own list and no online scores) | Hall of Fame screens (1980s arcades) | 0.5 pm |
| 933 | **Controls for everyone**: any key or gamepad button can be moved (never to Z or Y by default), slow mode, colour-blind palettes, one-button mode, no flashing light mode | Xbox Adaptive Controller (Microsoft, 2018), Celeste assist mode (2018) | 1 pm |
| 934 | **Sound and music**: CC0 effects; music made in Gramophone's Production with the CC0 samples of step 872; the owner's LTDFM music only with a written agreement | Protracker (Amiga, 1990), SFXR (2007) | 1 pm |
| 935 | **Make your own game**: a Neo Guide wizard (step 852) with three templates (puzzle, platformer, shooter) that opens a working game in the Neo BASIC IDE, plus a lesson series in *Learning with Neo* ([LEARNING.md](LEARNING.md)) | Game Maker (1999), Scratch (MIT, 2007) | 1.5 pm |
| 936 | **Pack and share**: a game becomes a `.neogame` package on the Treasury shelf (step 879); shared only through BBBS, chat or Hive and only with the maker's clear consent | itch.io (2013), Aminet (1992) | 1 pm |
| 937 | **Game tests in CI**: a recorded run is replayed frame by frame (`GAME TEST`), the result must match; the speed budget of step 919 covers the games | deterministic replays (Doom demos, id Software, 1993) | 0.5 pm |
| 938 | **ARM and touch**: on-screen controls for the touch desk of step 693, builds for the Raspberry Pi 5; untested until an ARM tester reports | Android touch controls (2010s) | 1 pm |
| 939 | **Shared with the Open Games Pack**: one SDL back end (566), the freeze key, `DOCS:Games/` saves for DeLorean and *How to play* pages (571) serve both the ports and Neo's own games, so nothing is built twice | HaikuPorts (2010s) | 0.5 pm |
| 940 | **Plan the second batch**: choose the next three genres (proposal: a top-down racer, a rhythm game on Gramophone's beat, a board or card game) and give them steps after 949 | | 0.25 pm |
| | **Games in all** | | **about 23.25 pm** |

## Kept for what 1.2 cannot hold (steps 941 to 949)

These nine numbers are reserved and empty today. When 1.2 passes the 250 pm line, the next large items move here in this order and take these numbers, each with its own estimate:

| Order | Item now in 1.2 without a step | About |
| --- | --- | --- |
| 1 | Neo Studio, Cut and Broadcast | 20 to 40 pm |
| 2 | Lite on phones (experimental) | 15 to 30 pm |
| 3 | Export from Neo Studio to Android and iOS | 10 to 20 pm |

Nothing moves until the owner says so.

## Size of 1.3

| Part | About |
| --- | --- |
| Games, steps 924 to 940 | 23.25 pm |
| Kept steps 941 to 949 | 0 today; 45 to 90 pm if all three items above move from 1.2 |
| **1.3 in all** | **about 23 pm today** (about 0.4 % of 1.0), up to about 113 pm (about 2 %) with the moved items |

**Next free step number after this page: 950.**

**Proposal (23 December 2026), no step numbers yet:** more games (the named games that have no version, five new ones) and 2.5D and 3D engine demos that grow into full games, about 54 pm: [GAMES-1.3-PROPOSAL.md](GAMES-1.3-PROPOSAL.md).

See also: [ROADMAP-1.0.md](ROADMAP-1.0.md) (the size table of all versions), [GAMES.md](GAMES.md), [NEO-BASIC.md](NEO-BASIC.md), [LEARNING.md](LEARNING.md).
