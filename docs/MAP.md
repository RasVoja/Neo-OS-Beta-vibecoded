# Map: offline maps, and every address is a place

**English** · [Srpski](MAP.sr.md) · Plan, 28 November 2026.

**Map** (SR: *Mapa*) is the NBPOS map program, built on OpenStreetMap: maps that work without the internet, routes on foot, by bike and by car, and one system idea that ties it to everything else, **an address written anywhere is a place you can open**. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers, no Neo hardware needed.

## What Map does [lite]

- **Offline maps:** download a country or a region once (Serbia is a few hundred megabytes), then search, browse and plan with the network off. Updates are offered monthly, never forced.
- **Routes:** walking, cycling (with hills shown) and driving, with turn-by-turn directions, also offline. Public transport where the city publishes open GTFS data, online.
- **Search without an account:** places, addresses and points of interest are searched on your own computer; nothing about where you look goes to a company.
- **Bookmarks and tracks:** saved places and walked tracks as ordinary GPX and KML files in Cabinet, so they open in any other map program.
- **Map layers:** standard, outdoors (hiking paths and contour lines), cycling, and a large high-contrast map for low vision.

## Every address is a place (the Datatypes idea)

The system knows an address the way it knows a picture: through **Datatypes**. When Quill, Letter, Talk, Browser, Reader, Calendar or even Neo DOS shows text that is an address, a place name or coordinates, it is underlined quietly. A click opens it in Map; a right-click offers **Show on map**, **Route from here** and **Copy as coordinates**. Smart Drop works too: drag an address onto Map on the Bar and Map shows it. Recognition runs on your own computer (libpostal for addresses, plain patterns for coordinates and plus codes), offline.

## Map with the other programs

- **Send location in Talk:** share the place you picked, or where you are now if the computer knows it, as a small map card; the friend opens it in their Map. It is a one-time position, never live tracking unless both turn it on for a set time.
- **Calendar:** an event with a place shows a small map and *Leave by 17:40* for the route you usually take; a click opens the route.
- **DreamCatcher:** a node can carry a place; a board can be shown as a map (a trip plan, a field project, a family tree of towns).
- **Letter and Quill:** an address in a letter becomes a place; *Insert map* puts a small static map into a document or an HTML mail, drawn on your computer.

## School mode: meeting points and assembly points

With **SchoolDesk** the school can publish, on its own network:
- **assembly points** for evacuation (the yard, the field across the street), shown in every pupil's Map and in the school's emergency help page, offline;
- **meeting points for a trip** (the school gate at 9:00, the monastery parking), with the route and the time, sent to the class as a SchoolDesk card;
- a **map of the school** itself where the school draws one (classrooms, the gym, exits).
No pupil location is collected; the map only shows places, not people.

## Inspired by

| Inspired by (platform, year) | What it did well | What Map takes |
| --- | --- | --- |
| **OpenStreetMap** (web, 2004) | A free world map made by people, under an open licence | All map data (ODbL), with credit on the map |
| **Organic Maps** (Android, iOS, Linux and macOS, 2021) | Fast offline maps and routes, no tracking, no adverts | The base engine and offline map format, first in the Linux box (Apache-2.0) |
| **OsmAnd** (Android, iOS, 2010) | Rich offline layers: hiking, contour lines, cycling | Outdoors and cycling layers, GPX tracks |
| **Amiga datatypes** (AmigaOS 3.0, 1992) | The system knows a type, every program uses it | An address is a datatype; every program can open it in Map |
| **Apple data detectors** (Mac OS X 10.5, 2007) | Addresses and dates in text become clickable | The same in every NBPOS program, offline, with no account |

## Demo and video

Shared with tasks and temperature: `docs/html/en/demo/neo-tasks-map.html` (the *Map* tab) and the video `docs/video/en/NBPOS-tasks-map-en.mp4`; SR: `neo-zadaci-mapa.html`, `NBPOS-zadaci-mapa-sr.mp4`.

## Coding steps and estimate

After step 209 ([TASKS.md](TASKS.md)):

| Step | Work |
| --- | --- |
| 210 | Map in the Linux box: the Organic Maps desktop engine with a Neo theme, offline map download and update |
| 211 | Routes (walking, cycling, driving), search, bookmarks and tracks as GPX and KML files |
| 212 | The address datatype: recognition in Neo Kit text, Show on map, Route from here, Smart Drop onto Map |
| 213 | Send location in Talk, places in Calendar and DreamCatcher, Insert map in Quill and Letter |
| 214 | School mode: assembly points, trip meeting points and the school map through SchoolDesk |

About **10 person-months**: the engine in the Linux box and the Neo theme 3, routes, search and files 2, the address datatype 2, the links with other programs 2, school mode 1. Later, a Neo Kit interface for Map replaces the Qt one. Licences: OpenStreetMap data ODbL (credit shown), Organic Maps Apache-2.0, libpostal MIT; OsmAnd (GPL-3.0) only as a source of ideas.

See also [FEATURES.md](FEATURES.md), [UNIQUE-FEATURES.md](UNIQUE-FEATURES.md) (item 19), [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md), [DREAMCATCHER.md](DREAMCATCHER.md), [EVERYDAY-APPS.md](EVERYDAY-APPS.md).
