# Epic Heroes: Neo's own fantasy strategy game for 1.3

**English** · [Srpski](EPIC-HEROES.sr.md) · Plan, 24 December 2026 · Documentation only, nothing is coded

The owner chose (24 December 2026, option **A**): *Neo's own game inspired by Master of Magic, for 1.3, with new rules and the Neo look and sound*. The name is **Epic Heroes** (SR *Epski junaci*), decided by the owner on 24 December 2026, with the real names of the heroes of the Serbian epic poems; the same day the owner put **LAN and internet multiplayer** into 1.3, for this game and for all of Neo's own games (steps 1370 to 1373). Every number of work is an **estimate** (1 pm = 160 hours). Steps **1359 to 1374** in [ROADMAP-1.3.md](ROADMAP-1.3.md).

## 1. What we take and what we do not

| We take (general ideas of the genre, in our own words) | We do not take |
| --- | --- |
| A turn-based fantasy strategy game: explore a map, found towns, research magic, gather heroes and fight battles on a separate field | Any code, data, table, text, picture, sound, music or name from the original game |
| A wizard as the player's character, chosen at the start | Any part of a decompilation (for example `ankrh/mom-matching-decomp`): the people who write Epic Heroes do **not read** that code (clean room) |
| A world map and a tactical battle screen | The original's schools of magic, peoples, spells, monsters, worlds and the way it wins |
| | The name *Master of Magic* in the title, menus or box; it stands only in the *Inspired by* line and in About |

**Neo never ships the original game or its data.** Whoever owns the original (for example a copy bought on GOG or Steam) can run it in Arcade through DOSBox with their own files, like the *Bring your game files* page of OpenXcom ([GAMES.md](GAMES.md)); the owner said yes to this on 24 December 2026, so it is step **1374**.

## 2. The game in short

You are a **zduhač**, the storm keeper of Serbian folklore: a person whose spirit leaves the body during a storm and fights rival storm keepers in the clouds to keep the hail away from their own fields. Your land is a young country of villages, rivers and mountains. Rival storm keepers want the same land. You protect your people, grow your towns, learn old charms, call on heroes and creatures of the folk tales, and in the end win the land through peace, council or the taming of the Great Storm.

| | |
| --- | --- |
| Genre | Turn-based fantasy strategy (4X: explore, expand, exploit, defeat) |
| Players | 1 player against 1 to 5 computer rivals; *hot seat* for 2 to 4 people on one computer; **LAN and internet** play for 2 to 6 people (1370 to 1372), humans and computer rivals mixed |
| Length | A short game is about 2 hours, a long one 15 to 30 hours |
| Profiles | Normal and Pro profiles; the **Kids' profile** has its own gentle mode (section 6) |
| Made in | Rust on `neo-game.library` (924) and `neo-25dgui.library` (796); scenarios, events and mods in Neo BASIC |

## 3. The rules at a high level

### 3.1 The world: Java and Nav

| Part | What it is |
| --- | --- |
| **Java** (the waking world) | The surface: plains, river valleys, forests, mountains, marshes, the sea coast. Hex map, made new each game (seed you can share) or from a scenario |
| **Nav** (the world below) | Caves, underground rivers and the halls of the ancestors under the same map. Entered through **pits** (*propasti*) and old wells. Fewer towns, stronger creatures, rare ore |
| **Springs** (*kladenci*) | Places of power on both levels. A spring you hold gives **power** each turn; a spring left alone wakes a creature that guards it |
| **Fog** | You see only what your towns, units and storms see |

### 3.2 Weather is the battlefield (the rule that is ours alone)

Every turn **weather fronts** move across the map: rain, sun, wind, fog, snow and **hail**. Storm keepers spend power to **steer** a front one or two hexes, to make it stronger or to break it.

| Weather | On the map | In battle |
| --- | --- | --- |
| Rain | Fields grow more food next turn | Fire charms are weaker, the ground is mud |
| Sun | Normal | Normal |
| Wind | Ships and flying creatures move further | Arrows miss more |
| Fog | Armies under it are hidden | Short sight, surprise attacks |
| Snow | Moving costs more in the mountains | Slow units |
| **Hail** | Ruins the harvest of a town for one turn unless a storm keeper turns it away | Hurts every unit in the open |

Driving hail onto a rival's fields is the first quarrel of storm keepers, as in the folk tales. Two storm keepers can **fight in the clouds** over one front: a short duel of power that decides who steers it.

### 3.3 Your storm keeper

At the start you pick a portrait, a name and a **lineage** (*rod*), then share **eleven points** among **gifts** of five schools:

| School | Field | Example charms (*basme*), our own names |
| --- | --- | --- |
| **Sky** (*Nebo*) | Thunder, wind, weather | *Turn the hail*, *Lightning on the hill*, *Clear sky* |
| **Water** (*Voda*) | Rivers, mountain fairies (*vile*), healing | *Healing spring*, *River crossing*, *Call of the vila* |
| **Woods** (*Gora*) | Forests, beasts, growth | *Old oak*, *Wolf pack*, *Hidden path* |
| **Hearth** (*Ognjište*) | Home, smithing, craft, towns | *Strong walls*, *Smith's blessing*, *Good harvest* |
| **Night** (*Nav*) | Ancestors, dreams, the world below | *Voice of the ancestors*, *Night watch*, *Dream path* |

More points in a school mean more and stronger charms of it, and cheaper casting. A **trait** (*osobina*) costs points too, for example *Born in a storm* (steering costs less), *Good host* (heroes come sooner), *Smith* (cheaper items).

Charms are **learned** (research, from power and from schools in your towns) and **cast** with power, on the map or in battle. A charm can be kept running over turns; it costs power every turn.

### 3.4 Towns and the economy

| Thing | What it does |
| --- | --- |
| Four sizes | Hamlet, village, market town (*varoš*), town; your first town is the **seat** (*prestonica*) |
| Four resources | **Food** (growth), **ducats** (buildings, upkeep, hiring), **power** (charms, from springs and shrines), **renown** (*ugled*: heroes and creatures join you) |
| Buildings | Watermill, smithy, market, school, walls, watchtower, shrine of the ancestors, harbour, stables, and more; each building opens units or charms |
| Peoples | **Plainsfolk** (*Ratari*), **Highlanders** (*Gorštaci*), **Riverfolk** (*Brodari*), **Woodfolk** (*Šumari*), **Deepfolk** (*Rudari*, in Nav). Each people has its own units and one building only it can build |
| Unrest | Too high taxes, hunger or a lost battle make a town restless; a feast (*zavetina*) calms it |

### 3.5 Heroes, units and creatures

- **Units** come from town buildings: spearmen, archers, riders, boatmen, miners.
- **Heroes** come by renown, and they give the game its name: the heroes of the **Serbian epic poems**, with their real names. The epics are oral folk poetry, collected by Vuk Karadžić (1814 to 1862) and others, and are public domain; every hero's text, rules and picture are ours, told with respect for the poems. A hero gains experience, carries up to three items and leads a stack.

| Hero | From the epics | In the game (our rules) |
| --- | --- | --- |
| **Kraljević Marko** and his horse **Šarac** | The most loved hero of the epics | Very strong in single combat, Šarac moves far; drinks and loses a turn now and then |
| **Miloš Obilić** | The Kosovo cycle | Bravest in battle against a stronger enemy; gives courage to the whole stack |
| **Banović Strahinja** | His own poem | Never leaves a captured friend; a bonus when he frees a hero or a town |
| **Starina Novak** and **Deli-Radivoje** | The hajduk poems | Ambush and fog; move through forest and mountains without a road |
| **Relja Krilatica** | The poems of Marko's time | Fast, almost flying; scout and messenger |
| **Zmaj Ognjeni Vuk** | The poems of the Despot Vuk | Half man, half dragon; the only hero who can fight the Ala in the clouds without a storm keeper |
| **Jug Bogdan and the nine Jugovići** | The Kosovo cycle | Come as one family stack; stronger together |
| **Kosovka devojka** | Her own poem | Heals after battle and brings back the wounded |
| **Mother of the Jugovići** | Her own poem | Raises the renown of every town she visits |

  More heroes come with scenarios (Neo BASIC, 1368). In the Kids' profile the heroes stay, without blood and without death: a beaten hero goes home to rest.
- **Creatures of Serbian folklore** are called by charms or met in the world: *vila* (mountain fairy), *zmaj* (the Serbian dragon, a protector), *ala* (the storm demon, an enemy), *aždaja* (many-headed serpent), *vukodlak*, *karakondžula*, *drekavac*, *bauk*, *psoglavi*. Each has its own rules written by us.
- **Items** are forged in the smithy with the *Smith's blessing*: you pick the shape and two or three powers.
- **Dijana the basset** is a scout that sniffs out springs and hidden paths (one per game, as a nod to the logo).

A stack holds up to **eight** units on the map.

### 3.6 Battles

- When two stacks meet, a **battle field** opens: a small hex field with the terrain and the weather of that hex.
- Turn order by speed; move, strike, shoot or cast. The storm keeper casts from afar with power, even when not on the field.
- **Auto battle** button for the impatient, **retreat** at any time (lose a turn's move).
- Walls, towers and rivers matter; fog hides the far side; hail and lightning come from the map's weather.

### 3.7 Rivals, diplomacy and how you win

- Computer rivals each have a character (careful, greedy, proud, friendly) and a school they like.
- **Diplomacy:** peace, trade, a shared front against hail, swapping charms, a gift. Broken promises are remembered.
- **The Council** (*Sabor*): every 25 turns the towns of the land meet. Each town has a vote; a storm keeper who holds the votes of two thirds is chosen **Protector of the land**.

| Way to win | What it takes |
| --- | --- |
| **Peace over the land** | Every rival defeated or in a lasting alliance with you |
| **The Council** | Two thirds of the Council votes in one session |
| **Taming the Great Storm** | Late in the game the **Ala** wakes in Nav and sends a storm across the map. Whoever tames it (a long charm and a battle with the Ala) wins, whatever the map looks like |

## 4. The Serbian angle

| Where | What |
| --- | --- |
| The idea | The *zduhač* and the fight against hail come from Serbian and South Slavic folk belief |
| Creatures | *Vile*, *zmaj*, *ala*, *aždaja*, *vukodlak*, *karakondžula*, *drekavac*, *bauk*, *psoglavi*, each with a short text in the Help taken from folklore studies, in our own words |
| Places | Maps and scenarios with names from Serbian history and landscape (Ras, Golubac, Smederevo, Đerdap, Rtanj, Tara, Stara planina, Kosovo field); scenario *Ten storms over Rtanj* |
| Pictures | Event pictures in the style of **Serbian naïve art** (Kovačica, Jagodina), drawn by us |
| Music | Our own music in Gramophone's Production (CC0 samples of step 872); sound of the frula, gusle, tamburica and kaval; old public-domain folk melodies in new arrangements |
| Language | Serbian Cyrillic and Latin and English from the first build; charm names in the folk style |

### Guests from Futilia: tributes (the owner, 30 December 2026, step 1465)

The owner: *"We can put the same characters, as a tribute, into our Heroes too."* The same characters as in the Futilia games ([SATIRE-GAME-1.3-PROPOSAL.md](SATIRE-GAME-1.3-PROPOSAL.md)), in medieval dress, as random events and guests on the map.

| Guest | Tribute | In the game |
| --- | --- | --- |
| A travelling trader with a three-wheeled cart | *Only Fools and Horses* (BBC, 1981) | Sells Prince Marko's "real" sword, and then another one; the item is sometimes useful, more often not |
| An innkeeper who hides a holy relic in a sausage, and a messenger who says everything twice | *'Allo 'Allo!* (BBC, 1982) | A town event: a hidden relic, a message you must hear twice |
| A court clerk of the *Department of Funny Walks* | *Monty Python's Flying Circus* (BBC, 1969) | A unit passes through the town only if it registers its walk; gives a movement bonus |
| A knight who will not admit a wound | *Monty Python and the Holy Grail* (film, 1975) | Guards a bridge; the more he is hurt, the more stubbornly he says it is nothing (our own words) |
| Jova Rumour and Whitey the Ox | Futilia (our characters) | Jova sells rumours about the neighbours, Whitey gives advice |

The same rule as in Futilia: only our own words and drawings, no character names, lines, music or images from the series and the film, *Monty Python* only in the credits, everything under the *Jokes* switch; in the children's profile only gentle events.

## 5. In the Neo system

| Part | How |
| --- | --- |
| Arcade | An icon in Arcade › Neo games, Neo menu › Games › Neo games, the pull-down Arcade › Neo games |
| Neo DOS | `GAME RUN epicheroes` (SR `IGRA POKRENI epskijunaci`), `GAME NEW epicheroes SEED 1234`, `GAME SCORES epicheroes` |
| Neo BASIC | `GAME "epicheroes", "new"`; scenario scripts with `ON TURN`, `ON BATTLE`, `EVENT`, `WEATHER`, `UNIT`, bilingual keywords (815) |
| Saves | `DOCS:Games/Epic Heroes/`, one file per game, kept by DeLorean; settings in `ENVARC:games/epicheroes` per profile |
| Libraries | `neo-game.library` (924), `neo-25dgui.library` (796, the isometric map), `neo-3dsound.library` (797, the storm around you), `neo-ahi.library` |
| Keys | Arrows or W A S D move the view, Space ends the turn, Enter opens a town, Esc menu; no key on Z or Y |
| Easy on top, power below | *Quick game* with three clicks; advanced options (map size, weather strength, Council period, rules on and off) one click away |

## 6. Kids' profile and accessibility

- **Gentle mode, the only mode in the Kids' profile** (the owner, 24 December 2026): no blood; a defeated unit "runs home"; the Ala is a big grumpy cloud; rivals are friendly and slow; Dijana explains each new thing once. A parent cannot switch the Kids' profile to the normal mode; an older child moves to a normal profile instead.
- **Learning:** a short tutorial in the first scenario; each creature's page tells the real folk story; usable in Neo School as a lesson on folklore.
- **Controls for everyone** (933): every key can be moved, colour-blind palettes, larger text, no flashing light mode, a slower animation speed.

## 7. Phases and steps

| Phase | Step | What | DOS / GUI / BASIC | Inspired by (source, platform, year) | About |
| --- | --- | --- | --- | --- | --- |
| 1 Base | 1359 | **Rule book and data**: our own rule book SR and EN, our own table format (`.neotbl`) for units, charms, buildings, peoples and creatures, the clean-room rule written into CONTRIBUTING for the game, *Inspired by* and credits pages | Help › Epic Heroes › Rules; `GAME RULES epicheroes` | Master of Magic (SimTex and MicroProse, DOS, 1994); Civilization (MicroProse, DOS, 1991) | 1 pm |
| 2 World map | 1360 | **World map**: hex map of Java and Nav, the generator with a seed, rivers, pits, springs, fog, the isometric view on `neo-25dgui.library`, scrolling and zoom, the mini map | Arcade › Neo games › *Epic Heroes*; `GAME NEW epicheroes SEED n` | Civilization (1991); Heroes of Might and Magic (New World Computing, DOS, 1995); Wesnoth (free, 2005) | 3 pm |
| 2 World map | 1361 | **Towns and the economy**: four sizes, four resources, buildings, five peoples, unrest and feasts, the town window in Neo Kit | the town window; `TOWN` in scenario scripts | Master of Orion (SimTex, DOS, 1993); Settlers (Blue Byte, Amiga, 1993) | 2.5 pm |
| 2 World map | 1362 | **Weather fronts and the fight in the clouds**: fronts that move, steering, hail on fields, the short duel of power | Map › Weather; `WEATHER` in BASIC | Serbian folk belief about the *zduhač* (folklore); Populous (Bullfrog, Amiga, 1989) | 1.5 pm |
| 3 Storm keepers | 1363 | **Your storm keeper**: portrait, lineage, eleven points among five schools, traits, research of charms, casting on the map, charms that run over turns | New game › *Your storm keeper*; `GAME NEW ... KEEPER file` | Master of Magic (1994); Populous II (Bullfrog, Amiga, 1991) | 3 pm |
| 3 Storm keepers | 1364 | **Heroes, units, creatures and items**: the folklore bestiary with our rules and texts, heroes by renown, experience, the smithy for items, Dijana the scout | the unit and hero windows; `UNIT`, `HERO` | Heroes of Might and Magic (1995); Age of Wonders (Triumph Studios, Windows, 1999) | 2 pm |
| 4 Battles | 1365 | **Tactical battles**: the hex field from the map hex, speed order, shooting, charms, walls, weather in battle, auto battle and retreat | the battle screen; `ON BATTLE` | Master of Magic (1994); Battle Isle (Blue Byte, Amiga, 1991); Wesnoth (2005) | 3.5 pm |
| 5 Rivals | 1366 | **Computer rivals and the Council**: rival characters, diplomacy, memory of broken promises, the Council and its votes, the Great Storm and the three ways to win; all on the local computer, no network and no cloud AI | Diplomacy window; Council screen | Master of Orion (1993); Civilization's diplomacy (1991); Freeciv AI (free, 1996) | 3 pm |
| 6 Look and sound | 1367 | **Look and sound in the Neo style**: map tiles and units drawn by us and from CC0 restyled with 926, event pictures in the naïve art style, music and effects from Gramophone, the storm in spatial sound (797), each Neo theme's palette as an option | Settings › Look; `ASSETS CHECK epicheroes` | Serbian naïve art (Kovačica, 1950s); Protracker (Amiga, 1990) | 3 pm |
| 7 Neo BASIC | 1368 | **Scenarios, events and mods in Neo BASIC**: `ON TURN`, `EVENT`, `WEATHER`, `UNIT`, new tables; the map and scenario editor in the Neo BASIC IDE (reuses 928); a *Make your own scenario* wizard (852); `.neogame` package for Treasury (936) | Neo BASIC IDE › *Epic Heroes scenario*; `GAME EDIT epicheroes` | AMOS (Europress, Amiga, 1990); Warcraft III World Editor (Blizzard, 2002); Wesnoth WML (2005) | 2 pm |
| 8 Finish | 1369 | **Finish**: menus and icons, Help SR and EN, the tutorial with Dijana, the Kids' gentle mode, controls for everyone, hot seat, game tests with recorded turns (937), x86_64 first (ARM builds, untested), the scenario *Ten storms over Rtanj* | Help › Epic Heroes; `GAME TEST epicheroes` | Hot seat in Heroes of Might and Magic (1995); Doom demo replays (id Software, 1993) | 2 pm |
| 9 Multiplayer | 1370 | **`neo-netgame.library` on the LAN, for every Neo game**: finds games on the local network by itself (mDNS), a lobby with names and Dijana-style avatars, chat, turn and state sync (lockstep for turn games and deterministic action games, built on the replays of 937), rejoin after a dropped link, spectators; in `LIBS:` like every shared part; through Beehive and `TCP:` | Arcade › *Play together* › *On the LAN*; `GAME HOST name`, `GAME JOIN`; `NETGAME HOST`, `NETGAME JOIN` in Neo BASIC | IPX LAN games of DOS (Doom, id Software, 1993); Warcraft II LAN (Blizzard, 1995); Amiga null-modem games (Lotus 2, Gremlin, 1991) | 2.5 pm |
| 9 Multiplayer | 1371 | **Internet play, without a company server**: you host the game, or run the small **Neo game server** from Treasury on any PC (`GAME SERVE`); invite by a short code or a link, UPnP and hole punching, a relay you run yourself when that fails; every link encrypted (WireGuard 706 or Noise); no Neo account, no cloud, no ads; *Play only with friends* list; the Kids' profile plays on the internet only with a parent's yes and only with the friends list | Arcade › *Play together* › *Over the internet*; `GAME INVITE`, `GAME SERVE`; `NETGAME INVITE` | Kali (DOS, 1995); OpenTTD multiplayer (free, 2005); Wesnoth server (free, 2005); Syncthing pairing by device ID (2013) | 3 pm |
| 9 Multiplayer | 1372 | **Multiplayer in Epic Heroes**: 2 to 6 people, computer rivals fill the free seats, turns one after another or **at the same time** with a turn timer, diplomacy and the Council between people, battles watched by both sides, a long game saved and continued another evening, turns sent through BBBS or mail as files (*play by mail*) | New game › *With people*; `GAME HOST epicheroes` | Play-by-mail in Civilization II (MicroProse, 1996); Master of Orion II simultaneous turns (MicroProse, 1996) | 1.5 pm |
| 9 Multiplayer | 1373 | **Multiplayer for all of Neo's games** (the owner's rule, 24 December 2026): each game of steps 924 to 971 gets the mode that fits it, for example two players in Sputnik 89 and Forest Bane, duels in Arena 22 and Block 70, Grandmaster, Preferans and Remi at one table, Kolo dance-offs, Potjera as a quiz night, trading in Orbit, fleets in Uskoks; Midnight Poker only between adult profiles; a *Play together* button on the Neo games shelf (932); every new Neo game from now on is planned with its multiplayer mode | Arcade › *Play together*; `GAME LIST NET` | Battle.net-style lobby, but with no account (1996); Steam Remote Play Together (Valve, 2019) | 3.5 pm |
| 10 Arcade | 1374 | **Bring your own original** (the owner's yes, 24 December 2026): Arcade › *Bring your game files* finds the files of the user's own copy of Master of Magic (GOG, Steam or the old disks), checks them only by size and checksum, and starts them in DOSBox in a Neo frame with Neo keys, the CRT look as an option, saves in `DOCS:Games/`, a Serbian and English help page; Neo ships and downloads nothing of the game, and the decompilation is never used | Arcade › *Bring your game files* › *Master of Magic*; `ARCADE ADD mom folder`; `ARCADE "mom", folder$` | OpenXcom data import (free, 2010); GOG DOSBox packs (2008); DOSBox (free, 2002) | 0.5 pm |
| 11 Tributes | 1465 | **Guests from Futilia**: trader, innkeeper and messenger, funny-walk clerk, stubborn knight, Jova Rumour and Whitey the Ox as random events (see section 4) | `EVENT` in Neo BASIC; the *Jokes* switch | Only Fools and Horses (BBC, 1981); 'Allo 'Allo! (BBC, 1982); Monty Python's Flying Circus (BBC, 1969); Monty Python and the Holy Grail (1975) | 0.25 pm |
| | | **Epic Heroes in all** (1359 to 1369 and 1372) | | | **28 pm** |
| | | **Multiplayer for all games** (1370, 1371, 1373) | | | **9 pm** |
| | | **Your own original in Arcade** (1374) | | | **0.5 pm** |
| | | **Guests from Futilia** (1465) | | | **0.25 pm** |
| | | **Theme 7 in all** | | | **37.75 pm** |

The order of work: 1359, then 1360 to 1362 (a playable map with towns and weather), 1363 and 1364, 1365 (the first full game against one rival), 1366, 1367, 1368, 1369. Phases 6 and 7 can run next to phases 4 and 5. Multiplayer: 1370 and 1371 come first, because every game uses them, then 1372 and 1373.

**Inspired by** (source, platform, year): Master of Magic (SimTex, published by MicroProse, MS-DOS, 1994); Master of Orion (SimTex and MicroProse, MS-DOS, 1993); Civilization (MicroProse, MS-DOS and Amiga, 1991); Heroes of Might and Magic (New World Computing, MS-DOS, 1995); Age of Wonders (Triumph Studios, Windows, 1999); Battle Isle (Blue Byte, Amiga, 1991); Populous (Bullfrog, Amiga, 1989); The Battle for Wesnoth (free, GPL, 2005); Kali (DOS, 1995); Freeciv (free, GPL, 1996); the Serbian folk belief about the *zduhač* and the creatures of Serbian folklore (folklore, public domain); the Serbian epic poems (oral tradition, collected by Vuk Karadžić, 1814 to 1862, public domain).

## 8. Questions for the owner (all answered on 24 December 2026)

| # | Question | Today |
| --- | --- | --- |
| 1 | The licence of `ankrh/mom-matching-decomp`: keep it fully out, or check it later? | **Answered** (the owner, 24 December 2026): **fully out**. A decompilation of a commercial game is usually not free, whatever licence the repository shows. Nobody on the project reads it, links it or uses it, also not for the Arcade step 1374 |
| 2 | The name | **Answered** (the owner, 24 December 2026): **Epic Heroes** (SR *Epski junaci*) |
| 3 | The original game for owners in Arcade as a separate small step? | **Answered** (the owner, 24 December 2026): **yes**, step 1374. The trademark *Master of Magic* has another owner today (to be checked); it is shown only as the name of the user's own game |
| 4 | LAN and internet play: in 1.3 or later? | **Answered** (the owner, 24 December 2026): **in 1.3**, and for **all of Neo's own games**: steps 1370 to 1373 |
| 5 | The Kids' gentle mode the only mode in the Kids' profile? | **Answered** (the owner, 24 December 2026): **yes**, gentle only (section 6) |
| 6 | Real epic names or made-up ones? | **Answered** (the owner, 24 December 2026): **the real names** of the epic heroes (section 3.5) |

See also: [ROADMAP-1.3.md](ROADMAP-1.3.md), [GAMES.md](GAMES.md), [GAMES-1.3-PROPOSAL.md](GAMES-1.3-PROPOSAL.md), [NEO-BASIC.md](NEO-BASIC.md).
