# A game after Domanović, Nušić and Reiss for 1.3: proposal

**English** · [Srpski](SATIRE-GAME-1.3-PROPOSAL.sr.md) · Proposal, 30 December 2026 · **Waiting for the owner's decision**

The owner wrote (30 December 2026): *"For 1.3 and beyond: a game proposal. Work it out using the short stories of Domanović and Nušić, and Hear, Serbs by A. Reiss."* This page is a **proposal**: it does not change [ROADMAP-1.3.md](ROADMAP-1.3.md), and no step has a number yet. Numbers come only after the owner picks an option, starting from the first free number on main and in open PRs. Every amount of work is an **estimate** (1 pm = 160 hours).

The same rules as in [ROADMAP-1.3.md](ROADMAP-1.3.md) apply: art and sound only from CC0 and free licences, restyled to the Neo look; SR (Cyrillic and Latin) and EN from the first build; *Win* in text; no shortcut and no default key on Z or Y; an icon in Arcade and an item in Neo menu › Games › Neo games; the game works from Neo DOS, from a window and from Neo BASIC; network play where it fits (1373).

## 1. The idea in one sentence

You are the new clerk in the district office of a made-up market town in a made-up country. Every morning brings petitions, letters of recommendation and orders from the capital; every decision helps you today or the town tomorrow, rarely both. The laughs come from rules that reward a vice at once and send the bill later.

## 2. What already exists (no duplicates)

| Game in the 1.3 plan | Step | How this proposal relates |
| --- | --- | --- |
| School Bell (school adventure) | 960 | Different genre; here we only add a school reading link (Neo School), not a new school game |
| Dijana and the Lost Gramophone (point and click) | 968 | We reuse the same Neo BASIC story and dialogue kit, no new engine |
| Preferans and Remi (tavern cards) | 966 | The tavern from that game becomes the "Evening at the tavern" scene; art is shared |
| Epic Heroes (strategy, Prince Marko) | 1359-1374 | Domanović's *Prince Marko Among the Serbs Once Again* becomes a **guest visit** by Marko from Epic Heroes, not a second Marko game |
| I Love Serbia (look, Uncle Bre, `РЕЧНИК`) | 590-597 | Uncle Bre is a guest in the tavern; the dictionary gets words from the game (our own definitions) |
| `neo-game.library`, editor, awards, network | 924-928, 1385-1386, 1370-1373 | Used as they are |

No 1.3 game today is a satire or a decision game about power and paperwork, so this overlaps nothing.

## 3. Core loop

| Phase | What the player does | What is measured |
| --- | --- | --- |
| **Morning** | Mail arrives: citizens' petitions, letters of recommendation, orders from the capital | |
| **Day** | For each paper you choose: *by the law*, *through a connection*, *for the people* or *put off* (the drawer) | Four meters: **People**, **Treasury**, **Standing with the powers**, **Conscience** |
| **Evening at the tavern** | You hear the talk: the results of your choices as funny rumours; Uncle Bre comments | Rumours reveal hidden results |
| **End of the week** | A twist from the stories: an inspector is coming, the minister changes, an election is called | The meters add up to the end of the act |
| **End of the game** | A letter from "the Doctor from Lausanne" rates your town: the virtues and vices you grew | One of several endings |

A connection adds Standing at once, while Conscience and People drop a week later. The drawer costs nothing today, but the papers pile up (Domanović's *Dead Sea*: nothing moves). The good ending comes only from honest play over many weeks, and it is never easy.

## 4. How the satire becomes play

All scenes, dialogue and characters are **ours**, written in the spirit of the works. From the works we take the idea and the situation, not the text.

| Work (year) | Idea from the work, in our words | Mechanic |
| --- | --- | --- |
| Domanović, *Stradija* (1902) | A land where ministers change faster than they can read their own orders | The minister changes every few days; new orders cancel old ones; you keep a file to prove what was in force |
| Domanović, *The Leader* (1901) | People choose a leader and follow him without asking where | Road epilogue: the map is hidden, the crowd cheers every choice; at the end you learn who was leading |
| Domanović, *The Abolition of Passions* (1898) | The state abolishes human passions by decree | An absurd decree you must carry out: house visits, logging "banned" feelings |
| Domanović, *Danga* (1899) | People scramble to get the state's brand | Citizens ask for a stamp that shames them; you choose between the state's approval and people's dignity |
| Domanović, *The Dead Sea* (1902) | A society where nothing moves | The drawer and the pile of papers; the "dead sea" grows if you put things off |
| Domanović, *Thoughts of an Ordinary Serbian Ox* (1902) | An animal thinks more clearly than the people around it | The ox as the voice of reason on loading screens and in tips |
| Nušić, *The Suspicious Person* (written 1887, staged 1923) | A rumour of a secret inspector drives the whole office mad | Act 2: three days to hide your mistakes before the "suspicious person" arrives; Dijana sniffs out who is who |
| Nušić, *Protection* (1889) | A job is won by a letter, not by skill | A stack of recommendation letters for one post; candidates have real skills you see only if you ask |
| Nušić, *The Member of Parliament* (written 1883, staged 1896) | An election in a small town, promises with nothing behind them | Act 3: the campaign; each promise is a card you must pay out later |
| Nušić, *The Minister's Wife* (1929) | When one family member reaches power, the whole family wants its share | Relatives knock on the door after each promotion |
| Nušić, *The Deceased* (1937) | A man declared dead comes back, and others have already shared out his things | A paperwork puzzle: give the "deceased" back his name and property through the counters |
| Reiss, *Hear, Serbs! Beware of Yourselves* (written 1928) | A friend from abroad lists a people's virtues (courage, hospitality, warmth) and the vices that hold it back (party passion, connections, envy, disrespect for others' work) | The **Conscience** meter and "the Doctor from Lausanne's notebook": each choice writes down a virtue or a vice; the ending is a letter in our own words |

## 5. Serbian angle

| What | How |
| --- | --- |
| School reading | Domanović and Nušić are on the Serbian school reading list: *Neo School* mode gives each act a short retelling of the work and talking points (links to 743-747) |
| Language | Cyrillic and Latin; old words (district office, village head, clerk, decree) explained with one click, from the Knowledge Library (748-749) and `РЕЧНИК` |
| The town | Look and sounds of a Serbian market town around 1900: cobbles, market, tavern, church bell; our own drawings |
| Dijana | Dijana the basset is the office dog: she sniffs out rumours and suspicious persons (help in act 2). We draw Dijana ourselves |
| Uncle Bre | Guest from the *I Love Serbia* look, the tavern commentator |
| Local awards | Our own names, for example *No Strings* (hired nobody through a connection), *Empty Drawer*, *The Doctor Would Be Pleased* |

## 6. Options

| Option | What it is | Sources | Inspired by | About |
| --- | --- | --- | --- | --- |
| **A. Stradija** | Decision card game: swipe left or right; ministers change, meters fall | Domanović | Reigns (Nerial, 2016) | 3 pm |
| **B. The Office: Suspicious Person** | A desk of papers: stamps, the drawer, recommendation letters, the inspector is coming | Nušić | Papers, Please (Lucas Pope, 2013) | 3.5 pm |
| **C. The Member of Parliament** | Light strategy of a town election, promises as cards, network: two candidates over LAN | Nušić + Reiss | Democracy (Positech Games, 2005), Tropico (PopTop Software, 2001) | 4 pm |
| **D. Beware of Yourselves** (recommended) | One game in three acts (A, B, C) + *The Leader* epilogue + the Doctor from Lausanne's notebook through the whole game; the shared engine saves about 2 pm | all three authors | all of the above + Suzerain (Torpor Games, 2020) | 8.5 pm |

**Recommendation: D**, with act 1 (*Stradija*) as the first build, so the game can be tried early. If 1.3 is tight, A alone is the smallest real start.

## 7. Step proposal for option D (no numbers)

| Step | What | About |
| --- | --- | --- |
| P1 | Story and card engine on `neo-game.library` and the Neo BASIC story kit from 968; `GAME RUN BEWARE` in Neo DOS, Neo BASIC commands `CARD`, `METER`, `CHOICE` | 1.5 pm |
| P2 | Act 1 *Stradija* (cards, ministers changing, the decree on passions, the brand) | 1.25 pm |
| P3 | Act 2 *The Office* (desk, stamps, drawer, protection, inspector, Dijana sniffs) | 1.75 pm |
| P4 | Act 3 *The Member of Parliament* (campaign, promises, relatives after the win; LAN and hot-seat for two candidates) | 1.75 pm |
| P5 | *The Leader* epilogue, the Doctor from Lausanne's notebook and several endings | 0.75 pm |
| P6 | Town art, the tavern from 966, CC0 sounds, SR Cyrillic/Latin + EN text, *Credits* page (927) | 0.75 pm |
| P7 | Gentle and children's mode, *Neo School* reading, *Make Your Own Stradija* (your own cards in the Neo BASIC IDE), awards | 0.75 pm |
| | **Total** | **8.5 pm** |

With 8.5 pm, version 1.3 would grow from about 193.25 to about 201.75 pm.

**For the end user:** one button for every choice (one-button mode from 933), constant autosave, every old word explained with one click, a clock that can be turned off. **For customization:** your own deck of cards and your own town in the editor (928), humour level (gentle, sharp), Cyrillic or Latin script independent of the system language, text size on the papers.

## 8. Rights and texts

| Question | Status | What we do |
| --- | --- | --- |
| Original texts | Domanović (died 1908), Nušić (1938) and Reiss (1929) are in the **public domain** in Serbia and the EU (70 years after the author's death) | Even so we **retell, we do not quote**: every scene and sentence is written by us. From the works we take only the titles (in credits and *Inspired by*) and the ideas |
| Modern editions and translations | Editors' texts, notes, illustrations and **English translations** can carry their own rights | We do not use them. The English version of the game is our translation of our own Serbian text |
| Films, TV series, stage productions of the works | Have their own rights (script, actors, music, images) | Nothing from adaptations: no shot, no music, no character look |
| Character names from the plays | Free, but tied to well-known adaptations | All characters are ours, with our own names |
| Reiss as a real person | A historical figure, respected in Serbia | He does not appear as a character or caricature; the game has a made-up "Doctor from Lausanne", and Reiss and his work stand in the credits |
| Sensitivity | Satire about power and the faults of a society | No real living politicians, parties or current events; no mockery of other nations; the country and the town are made up |
| *Only Fools and Horses* | The *Millionaires* Easter egg (1020) belongs to the OS, credit BBC 1981 | No lines, characters or music from the show in this game |
| Dijana | The logo, drawn by us | The same Dijana as in the other games; no outside drawing |

## 9. Inspired by

| Source | Platform | Year |
| --- | --- | --- |
| Radoje Domanović, satirical stories (*The Abolition of Passions*, *Danga*, *The Leader*, *Prince Marko Among the Serbs Once Again*, *Stradija*, *The Dead Sea*, *Thoughts of an Ordinary Serbian Ox*) | press, Serbia | 1898-1902 |
| Branislav Nušić, comedies (*The Member of Parliament*, *The Suspicious Person*, *Protection*, *The Minister's Wife*, *The Deceased*) | theatre, Serbia | 1883-1937 |
| Archibald Reiss, *Hear, Serbs! Beware of Yourselves* | manuscript, published after the author's death | written 1928 |
| Reigns (Nerial) | iOS, Android, PC | 2016 |
| Papers, Please (Lucas Pope) | PC | 2013 |
| Democracy (Positech Games) | PC | 2005 |
| Tropico (PopTop Software) | PC | 2001 |
| Suzerain (Torpor Games) | PC | 2020 |
| The Oregon Trail (MECC), for the road epilogue | Apple II | 1985 |

## 10. What the owner needs to decide

| Question | Proposal |
| --- | --- |
| Which option | D, with act 1 as the first build |
| Name | *Beware of Yourselves* (SR *Čuvajte se sebe*); alternative *Stradija* |
| Where in the roadmap | A new theme in [ROADMAP-1.3.md](ROADMAP-1.3.md), after theme 8, with numbers from the first free one |
