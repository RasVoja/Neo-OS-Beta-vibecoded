# More games for 1.3 and 2.5D and 3D engine demos: proposal

**English** · [Srpski](GAMES-1.3-PROPOSAL.sr.md) · Proposal, 23 December 2026 · **Adopted the same day**

> **Adopted** (the owner, 23 December 2026: *"Yes all with engine demos growth to games in 1.3"*): every item below is in **1.3**, Grandmaster and demos A and B too, plus Orbit and Arena 22 as full games. Steps: demos A to G = 941 to 947, Grandmaster 948, Cosmos Pinball 949, School Bell 960, Midnight Poker 961, Block 70 962, Uskoks 963, Potjera 964, Kolo 965, Preferans and Remi 966, Kalemegdan 967, Dijana and the Lost Gramophone 968, Trolleybus 28 969, Orbit full game 970, Arena 22 full game 971. See [ROADMAP-1.3.md](ROADMAP-1.3.md); the text below is the proposal as it was.

The owner wrote (23 December 2026): *"We planned more games, check documentation and 2.5 - 3D engine demos as proposal for full games."* This page is a **proposal**: nothing here has a step number yet. Numbers come after the owner picks, starting at the next free step (950 today); the kept range 941 to 949 of [ROADMAP-1.3.md](ROADMAP-1.3.md) stays empty. Every number of work is an **estimate** (1 pm = 160 hours).

Same rules as in [ROADMAP-1.3.md](ROADMAP-1.3.md): art and sound only from CC0 and free licences, restyled to the Neo look; SR and EN together; *Win* in text; no shortcut and no default game key on Z or Y; each game gets an icon in Arcade and an item in Neo menu › Games › Neo games.

## 1. What is already planned (not counted again)

| Game or part | Where | Step | Version | About |
| --- | --- | --- | --- | --- |
| Open Games Pack (strategy shelf, Flatpak in the Linux box) | [GAMES.md](GAMES.md) | 560 to 565 | 1.0 | 5 pm |
| Native ports of the Open Games Pack (SDL, OpenGL and Vulkan, 2D and 3D ports, OpenXcom and OpenRA) | [GAMES.md](GAMES.md) | 566 to 571 | 1.1 | 24 pm |
| Game pads on a cable | ROADMAP-1.0 | 640 | 1.1 | |
| Games in VR through the Linux box | ROADMAP-1.0 | 666 | 1.2 | |
| `neo-25dgui.library` (isometric, Voxel Space terrain) | [TASK-3D.md](TASK-3D.md) | 796 | 1.1 | 2.5 pm |
| `neo-3dsound.library` | [TASK-3D.md](TASK-3D.md) | 797 | 1.1 | 2 pm |
| `neo-3dgui.library` (software rasteriser, Vulkan through Mesa) | [TASK-3D.md](TASK-3D.md) | 799 | 1.2 | 4 pm |
| Crystal: Jewels mode | [TASK-3D.md](TASK-3D.md) | 801 | 1.1 | 1 pm |
| Atoms (2D and 2.5D; 3D and VR in 1.2) | [TASK-3D.md](TASK-3D.md) | 802 | 1.1 and 1.2 | 2.5 pm |
| Arena 22 | [TASK-3D.md](TASK-3D.md) | 803 | 1.2 | 3 pm |
| Orbit (space demo on our own engine) | [TASK-3D.md](TASK-3D.md) | 804 | 1.2 | 4 pm |
| Game tools and the first batch: Dijana's Trail, Forest Bane, Sputnik 89 | [ROADMAP-1.3.md](ROADMAP-1.3.md) | 924 to 940 | 1.3 | 23.25 pm |
| Solitaire and Minesweeper, Crystal (base game) | [GAMES.md](GAMES.md) | 1019 | 1.0 plan, before 801 | stays as planned |

## 2. Games already named in GAMES.md that have no step or version

These were planned on 27 and 29 November 2026 but never got a version. Proposal: give them one.

| Game | Genre | Proposed version | Built on | About |
| --- | --- | --- | --- | --- |
| **Grandmaster** | Chess, Stockfish engine (GPL) | 1.2 (small) | Neo Kit board; 3D board with `neo-3dgui.library` when the desk has 3D | 2 pm |
| **Cosmos Pinball** | Pinball, several tables | 1.3 | `neo-game.library` + Box2D physics (MIT) | 3 pm |
| **School Bell** | School adventure, ZX Spectrum style, questions from Neo School | 1.3 | `neo-game.library`, Neo BASIC | 3 pm |
| **Midnight Poker** | Cards, 18+, adult profile only | 1.3 | `neo-game.library` | 1.5 pm |
| **Block 70** | First-person shooter | 1.3 | ioquake3 (GPL-2.0), see demo E below | 6 pm |
| **Uskoks** | Naval adventure, Adriatic, 16th century; trade and sailing first | 1.3 | `neo-25dgui.library`, see demo A | 8 pm |
| **Potjera** (Pursuit) | Combat racer | 1.3 (last, the largest) | `neo-3dgui.library`, see demo D; pixel-art mode for older PCs | 14 pm (estimate of 29 November 2026) |
| | **In all** | 1.2: 2 pm, 1.3: 35.5 pm | | **37.5 pm** |

Warblade Neo is dropped (owner, 31 December 2026); Sputnik 89 is our own Warblade-style game.

## 3. New full games (indie range)

| Game (working name) | Genre | Serbian angle | Inspired by | Version | About |
| --- | --- | --- | --- | --- | --- |
| **Kolo** | Rhythm game on Gramophone's beat: hit the steps of the dance in time; your own songs from Gramophone as levels | Kolo, trubači, the CC0 rap and reggae samples of step 872 | Frequency (Harmonix, 2001), StepMania (free, 2001) | 1.3 | 2 pm |
| **Preferans and Remi** | Traditional card games against the computer or friends on LAN | The card games of Serbian kafanas, rules in Serbian first | KPat and KDE card games (Linux, 1990s), Hoyle Card Games (1989) | 1.3 | 1.5 pm |
| **Kalemegdan** | Tower defence through the history of the Belgrade fortress, wave by wave | Kalemegdan, Sava and Danube, history levels for Neo School | Mindustry (free, 2017), Kingdom Rush (2011) | 1.3 | 2.5 pm |
| **Dijana and the Lost Gramophone** | Point-and-click adventure, Neo BASIC adventure kit | Belgrade flat from '85 (the Room look of step 798), Dijana sniffs the clues | Lucasfilm SCUMM games (1987 onward), ScummVM (free, 2001) | 1.3 | 3 pm |
| **Trolleybus 28** | 2.5D driving puzzle: get the trolleybus round the route on time, traffic and passengers | Belgrade trolleybus line 28, Slavija and Studentski trg | Mini Metro (2015), OpenTTD (free, 2004) | 1.3 | 2.5 pm |
| | **In all** | | | | **11.5 pm** |

These fill the second batch of step 940 (racer: Potjera; rhythm: Kolo; board and cards: Preferans and Remi).

## 4. 2.5D and 3D engine demos that grow into full games

A demo is small (a few minutes of play), runs from Arcade › Neo games › Demos, shows one engine part, and comes with its Neo BASIC or Rust source as a learning example. Each one is the seed of a full game above.

| Demo | Engine | What the demo shows | Grows into | Licence | Version | About |
| --- | --- | --- | --- | --- | --- | --- |
| **A. Harbour** (2.5D) | `neo-25dgui.library` (step 796) | An isometric Adriatic harbour: ships come and go, click to trade, day and night | Uskoks | GPL-3.0 (Neo code), CC0 art | 1.2 (small, the library is 1.1) | 0.75 pm |
| **B. Over the mountains** (2.5D) | Voxel Space terrain in `neo-25dgui.library` | Free flight over Tara and Durmitor height maps from open map data | an exploration or flight game | GPL-3.0; the algorithm is free to use (open versions under MIT exist, s-macke/VoxelSpace); height data from Copernicus DEM or SRTM (free with credit) | 1.2 (small) | 0.75 pm |
| **C. Corridor** (2.5D) | A raycaster in Neo BASIC on `neo-game.library` | Walk a maze with doors and sprites, the way games of 1992 drew it; the whole engine in about 500 lines of BASIC | a light mode of Block 70, a lesson in *Learning with Neo* | GPL-3.0 | 1.3 | 0.5 pm |
| **D. Night road** (3D) | `neo-3dgui.library` (step 799), software rasteriser and Vulkan | A 3D road through hills at night, headlights, one chase car; the frame budget shown on screen | Potjera | GPL-3.0, CC0 car and road models (Kenney, Quaternius) | 1.3 | 1 pm |
| **E. Block 70 room** (3D) | ioquake3 (GPL-2.0) built natively on Neo Kit through the SDL back end of step 566 | One level of a Belgrade block of flats with free art | Block 70 | GPL-2.0 engine; free textures and models (LibreQuake set, licence to re-check, and CC0) | 1.3 | 1 pm |
| **F. Pinball table** (2.5D) | `neo-game.library` + Box2D (MIT) | One table with a tilted top-down view, real ball physics, the platinum Boing ball as the ball | Cosmos Pinball | GPL-3.0 + MIT | 1.3 | 0.75 pm |
| **G. Godot check** (3D) | Godot 4 (MIT) in the Linux box | The same scene as demo D, made in Godot, to compare speed and work with our own engine; decides whether big 3D games use Godot or `neo-3dgui.library` | a decision for Potjera, Arena 22 and Orbit | MIT | 1.3 | 0.5 pm |
| | **In all** | | | | 1.2: 1.5 pm, 1.3: 3.75 pm | **5.25 pm** |

Inspired by: the demo disks of Amiga magazines (1980s and 1990s), Wolfenstein 3D's raycasting (id Software, 1992), Comanche's Voxel Space (NovaLogic, 1992), Pinball Dreams (Digital Illusions, Amiga, 1992), Godot's demo projects (2014 onward).

## 5. Sum of this proposal

| Part | 1.2 | 1.3 | In all |
| --- | --- | --- | --- |
| Games already named, now with a version (section 2) | 2 pm | 35.5 pm | 37.5 pm |
| New full games (section 3) | | 11.5 pm | 11.5 pm |
| Engine demos (section 4) | 1.5 pm | 3.75 pm | 5.25 pm |
| **This proposal** | **3.5 pm** | **50.75 pm** | **54.25 pm** |

If everything is taken, 1.3 grows from about 23 pm to **about 74 pm** (about 1.3 % of 1.0) and 1.2 by 3.5 pm (it stays under the 250 pm line). The owner picks; then each picked item gets its step number from 950 on.
