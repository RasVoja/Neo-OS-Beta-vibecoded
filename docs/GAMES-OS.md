# Neo's own games that use the whole system

**English** · [Srpski](GAMES-OS.sr.md) · Plan, 23 December 2026 · docs only, nothing is coded

The owner asked (23 December 2026): *"Add a plan for our native games, and work out how our games can use the abilities of the OS as much as possible."* The games themselves are already planned for **1.3** ([ROADMAP-1.3.md](ROADMAP-1.3.md), steps 924 to 971). This page adds the missing half: **a Neo game is a citizen of the system, not a full-screen island.** Every Neo game is built on `neo-game.library` (step 924), so what is written here is done **once in the library** and every game gets it for free. Steps **1143 to 1158**, about **16 person-months**, theme 4 of 1.3. Uncertain years are marked *to be checked*.

## The plan for our native games, in one place

| When | What | Steps | Where it is written |
| --- | --- | --- | --- |
| 1.0 | Open Games Pack in the Linux box (Freeciv, OpenTTD, UFO: Alien Invasion, OpenXcom with your own files…); Solitaire and Minesweeper | 560 to 565 | [GAMES.md](GAMES.md) |
| 1.1 | The Open Games Pack made native: SDL back end on Neo Kit, Neo RTG, freeze key, saves in `DOCS:Games/` | 566 to 571 | [GAMES.md](GAMES.md) |
| 1.3, theme 1 | Game tools (`neo-game.library`, game statements in Neo BASIC, level editor, licence check) and the first batch: *Dijana's Trail*, *Forest Bane*, *Sputnik 89* | 924 to 940 | [ROADMAP-1.3.md](ROADMAP-1.3.md) |
| 1.3, theme 2 | Engine demos that grow into games, and the full games: Grandmaster, Cosmos Pinball, School Bell, Midnight Poker, Block 70, Uskoks, Potjera, Kolo, Preferans and Remi, Kalemegdan, Dijana and the Lost Gramophone, Trolleybus 28, Orbit, Arena 22 | 941 to 949, 960 to 971 | [ROADMAP-1.3.md](ROADMAP-1.3.md), [GAMES-1.3-PROPOSAL.md](GAMES-1.3-PROPOSAL.md) |
| **1.3, theme 4 (new)** | **The games use the whole system** (this page) | **1143 to 1158** | here |

Order inside 1.3: the library and the OS hooks of this page come **with** the first batch (steps 1143 to 1150 are needed by *Dijana's Trail* already), the rest (1151 to 1158) with the full games.

## Rules

1. **Once in the library, free in every game.** A game does not write its own pause menu, save system, sound mixer or network code; `neo-game.library` calls the system.
2. **DOS, window and BASIC.** Every hook below is reachable from Neo DOS, from a window and from Neo BASIC (the rule of [ROADMAP-1.3.md](ROADMAP-1.3.md)).
3. **The user stays in charge.** Network, microphone and camera only through Lock with a permission card; nothing online by default; no account.
4. **Fair games.** No ads, no loot boxes, no paid extras inside a game, no "come back or you lose" nagging, no tracking. This is a rule for every game on the Neo shelf, ours and the Treasury's.
5. **SR and EN, Cyrillic and Latin** from the first build; Win written as *Win*; no default key on Z or Y.

## The hooks, step by step

| Step | What the game gets from the system | Neo DOS / BASIC | Inspired by (platform, year) | About |
| --- | --- | --- | --- | --- |
| 1143 | **Game profile of the system**: when a game takes the front, Neo RTG picks the best refresh and variable refresh, AutoTune and the CPU profile go to *Fast*, Sonic Weapon switches to its game sound profile, *Do not disturb* holds notifications and Dijana keeps quiet, the Bar hides; all back as they were when the game ends or loses focus | `GAME PROFILE ON/OFF`, `PROFILE "game"` | Feral GameMode (Linux, 2018), Windows Game Mode (Windows 10, 2017) | 1 pm |
| 1144 | **The game on its own screen**: every Neo game opens on a Neo screen of its own resolution and palette; pull it down by its title strip (the Amiga way, step 128) to see the desk, the game pauses or runs on, as the player likes | `SCREEN GAME` | Amiga screens and screen dragging (AmigaOS 1.0, 1985) | 1 pm |
| 1145 | **Freeze, save anywhere, rewind**: the freeze key stops any Neo game and opens the system menu (save, load, settings, quit); because `neo-game.library` keeps the state in one place, every game can save anywhere and rewind the last 30 seconds; saves are plain files in `DOCS:Games/<game>/`, so DeLorean and Chronos keep them | `GAME SAVE`, `GAME LOAD`, `REWIND` | Action Replay cartridge (Datel, Amiga, 1989 to be checked), RetroArch rewind (2010s) | 1.5 pm |
| 1146 | **Every game has a port**: a Lux port in the ARexx way, so a script can ask the score, start a level, change a setting or feed a tournament table; *Watch me* records a macro; mods are scripts, not hacked binaries. In ranked or shared high scores a scripted game is marked as such | `ADDRESS SPUTNIK89 "SCORE"`, BASIC `PORT` | ARexx (William Hawes, Amiga 1987; in AmigaOS 2.0, 1990) | 1.5 pm |
| 1147 | **Game content as datatypes**: levels, sprite sheets, tile sets and music modules have datatypes, so Cabinet shows a preview, NeoPhoto edits a sprite, Gramophone plays a game's music, Search finds a level; **Smart Drop** a picture onto the level editor and it becomes a tile set (restyled to the Neo look, step 926) | `TYPE level.neolvl` | AmigaOS datatypes (AmigaOS 3.0, 1992), Smart Drop (Neo, 2026) | 1.5 pm |
| 1148 | **Dijana and the Brain as companions**: Dijana gives hints in the game's own style when asked (the hint button), cheers at a record, sniffs out a hidden room once per level; the Brain remembers where you stopped and what you learned (School Bell asks the maths you practised in Neo School). *Learns with you, not for you*: the Brain never plays for you. All local | `DIJANA HINT` | Sierra hint books (1980s) and the LucasArts hint line (1990s), Navi in *Ocarina of Time* (Nintendo, 1998) | 1.5 pm |
| 1149 | **Widgets and the Bar**: a *Daily puzzle* widget (a new Dijana's Trail level every day, offline), a *Your turn* widget for turn-based games over LAN (Preferans, Kolo), a paused game as a small tile on the Bar with a picture of where you stopped | `WIDGET ADD "dailypuzzle"` | Dashboard widgets (Mac OS X 10.4, 2005), play-by-mail turn notices (1980s) | 1 pm |
| 1150 | **Music the Neo way**: game music and effects go through the Gramophone mixer and `neo-ahi.library`; media keys work in every game; *your own music* can replace the game's, and Crystal, Cosmos Pinball and Sputnik 89 react to its beat; the LTDFM pack only with a written agreement | `GAME MUSIC OWN` | custom soundtracks (Xbox 360, 2005), Audiosurf (Dylan Fitterer, 2008) | 1 pm |
| 1151 | **Second monitor and couch**: a game can put its map, inventory or radar on the second monitor (Uskoks, Orbit, Kalemegdan, Trolleybus 28), the couch mode of the Arcade Hall on the TV, the video wall for a club or school evening | `GAME MONITOR 2 "map"` | Nintendo DS (2004), Wii U GamePad (2012), Supreme Commander two screens (2007) | 1 pm |
| 1152 | **Together without accounts**: LAN games find each other through the neighbourhood (Co-op), a voice party through Talk (Jitsi), levels, replays and mods shared through Hive or BBBS only with the maker's consent; **Play together remotely** streams the game window to a friend's Neo through *Window to my Neo*. The kids' profile sees only LAN friends the parent allowed | `GAME HOST`, `GAME JOIN` | null-modem and IPX LAN play (Amiga and DOS, *Doom*, 1993), Steam Remote Play Together (Valve, 2019) | 2 pm |
| 1153 | **Games in Neo DOS and BASIC, deeper**: beyond `GAME LIST/RUN/SCORES` (step 925): events (`ON GAMEOVER`, `ON RECORD` run a script), high scores in `ENVARC:`, `BLANKER GAME` plays recorded replays as a screen saver | `ON RECORD DO …` | AmigaDOS scripts (1985), attract mode (1980s arcades) | 0.5 pm |
| 1154 | **Trust and the kids' room**: a permission card per game (network, microphone, camera), Trust colours on the shelf, play-time limits from the kids' profile that save the game first and say kindly that time is up, the *Fair games* rule checked when a game enters the Treasury | `GAME LIMIT 45m` | Nintendo Switch Parental Controls (2017), Neo permission card (2026) | 1 pm |
| 1155 | **The game follows the system**: menus and dialogs of every Neo game take the current look (Neo Silver, ICE, Roots and the others through the theme kit), the pointer size, the ICE contrast, captions for all speech, Speak reads menus aloud, the live SR/EN/Cyrillic switch works inside the game | `LOOK ice` works in the game too | MUI system-wide prefs (Amiga, 1993), Xbox accessibility settings (2018) | 1 pm |
| 1156 | **See how it is made**: *How is this made?* in the game menu opens the Neo BASIC source of BASIC games (Dijana's Trail, the demos) in the IDE, read-only, with a lesson in *Learning with Neo*; Rust games show a short tour of their parts | `GAME SOURCE` | QBasic Gorillas and Nibbles (MS-DOS 5, 1991), browsers' View Source (1990s) | 1 pm |
| 1157 | **Medals, offline**: small local medals per profile (finished a world, no-hint run, helped a classmate in School Bell), shown on the game's tile in the Arcade Hall, kept by DeLorean; no online, no comparing unless you share | `GAME MEDALS` | achievements (Xbox 360, 2005), offline here | 0.5 pm |
| 1158 | **Neo native badge and the game developer's checklist**: a short page for anyone who makes a game for Neo (us or others) with the hooks above; a CI check counts them, and a game with the core set (1143, 1145, 1146, 1150, 1154, 1155) gets a *Neo native* mark on the shelf | `GAME CHECK` | the *Designed for Windows 95* logo programme (Microsoft, 1995), Haiku's native app guidelines (2010s, to be checked) | 0.5 pm |
| | **Theme 4 in all** | | | **about 16 pm** |

## Which game uses what most

| Game | The OS abilities it shows best |
| --- | --- |
| Dijana's Trail | Daily puzzle widget, Dijana's hints, *How is this made?*, Smart Drop your own photo as a level background |
| Forest Bane | Freeze and rewind, gentle mode with the system accessibility settings, own screen with screen drag |
| Sputnik 89 | Your own music drives the waves, the port for tournaments, Osternostalgie look following the system |
| Crystal, Cosmos Pinball | Gramophone mixer, your music, media keys, `BLANKER GAME` |
| School Bell | The Brain asks what you practised in Neo School, medals for helping, kids' room limits |
| Preferans and Remi, Kolo | LAN through the neighbourhood, *Your turn* widget, Talk voice party |
| Uskoks, Orbit, Kalemegdan, Trolleybus 28 | Map on the second monitor, saves anywhere, couch mode |
| Arena 22 | Mod files as datatypes, LAN duels, *Play together remotely* |
| Grandmaster | Port for analysis scripts (Stockfish), Dijana's hint of the best move only when asked |

## Demo and video

A demo page *Neo games use the whole system* (SR+EN) and a video are planned for the milestone when *Dijana's Trail* runs with steps 1143 to 1150; no render now (the render rule).

See also: [GAMES.md](GAMES.md), [ROADMAP-1.3.md](ROADMAP-1.3.md), [NEO-BASIC.md](NEO-BASIC.md), [KIDS.md](KIDS.md), [BRAIN.md](BRAIN.md), [MULTI-MONITOR.md](MULTI-MONITOR.md).
