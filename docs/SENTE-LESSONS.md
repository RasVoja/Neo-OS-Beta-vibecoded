# Sente: what Neo can learn from native apps for Haiku

**English** · [Srpski](SENTE-LESSONS.sr.md) · Research and steps, 24 December 2026 · documentation only, nothing is coded

The owner asked (24 December 2026): *"What can we learn from Sente for Haiku?"* ([getsente.io](https://getsente.io/)) and sent the app list from the author's post on r/haiku. Sente is a small personal project, *"native apps for Haiku, designed to belong together"*, made in London, for Haiku R1/beta 6 and newer and for air/OS on ARM64. Sources: the Sente website and the author's post. The website names **no licence**; the code is on GitHub under `sente-os`, and the licence of each repository must be checked before anyone even reads its code. **Neo copies no Sente code**: we learn ideas only.

Rules that apply here too: features grow in programs Neo already has, never as new apps; x86_64 first; no account and no company cloud; every idea has *Inspired by*, a Serbian angle and an end-user and an advanced-user line.

## Sente's four rules

| Rule | In Sente | In Neo |
| --- | --- | --- |
| Coherent | apps share conventions and one look | `neo-ui.library`, one look check (1204) |
| Native | apps follow how Haiku is designed | Neo Kit, Amiga-style libraries, no foreign toolkit look |
| Connected | apps work together and improve the whole desk | **new: step 1344**, a *Connected* check per program |
| Focused | each app does one thing well | the rule *grow a program before adding one* |

## Sente apps and what Neo already has

| Sente app | What it is | Neo today | New step |
| --- | --- | --- | --- |
| Bento | software centre, replaces HaikuDepot; `pkgman add-repo` | Treasury (878 to 884) | **1350** more sources, many at once |
| Games | launcher for free, classic PC (own copies) and console games | Arcade Hall (292 to 297) | **1351** one game library, *Domaće igre* shelf |
| Flit | native browser on Ladybird | Voyager (894) on WebKit, Gecko, Chromium | **1352** Ladybird as an engine to check (1.2) |
| Ditty | Winamp 2 style player, skins, MilkDrop, internet radio, mini player in the Deskbar | Gramophone skins (312, 328, 441), radio (315) | **1346** Serbian radio first, **1347** mini player on the Bar |
| Kino | light video player | Cinema (1241) | none |
| Maps | OpenStreetMap viewer | Map (210 to 214) | via **1349** (favourites in Win+Space) |
| Telly | IPTV, about 2,000 free channels from 80+ countries, own playlists, no sign-up | nothing | **1345** free TV in Cinema, Serbia first |
| Cally | mini calendar in the Deskbar | Calendar, family calendar (907) | **1348** mini calendar from the clock |
| Boffin | offline-first assistant | Ask Neo (668 to 672) | via **1349** (*Ask Neo* row) |
| Spotty | Spotlight/Alfred on Alt+Space: apps, documents, games, map favourites, bookmarks | Win+Space (921, 1213, 1228, 1305) | **1349** finds more, optional Alt+Space |
| Markdown | Markdown viewer and editor | Quill modes (194 to 197) | none |

## Serbian angle

- **TV (1345):** Serbia and the region first; only streams the broadcaster offers free; an honest Serbian message *Ovaj kanal trenutno nije dostupan*.
- **Radio (1346):** Radio Beograd 1, 2, 3 and 202 and local stations on the first start.
- **Calendar (1348):** Orthodox holidays, slava and name days from the clock.
- **Games (1351):** a *Domaće igre* shelf for Yugoslav and Serbian games whose authors allow it.

## Steps

The steps are 1344 to 1352 in [ROADMAP-1.0.md](ROADMAP-1.0.md), section *Lessons from Sente*. 1.0: 4 pm, 1.1: 8.5 pm, 1.2: 0.5 pm. Next free step: 1353.
