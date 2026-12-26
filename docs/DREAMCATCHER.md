# DreamCatcher: every idea has its place

**English** · [Srpski](DREAMCATCHER.sr.md) · Plan, 28 November 2026 · **[1.0]**

DreamCatcher is a new NBPOS program: a **mind map**, a **document organiser** and a **workflow companion** in one window. It catches ideas before they fly away, shows how documents, people and tasks are tied together, and walks with you from the first sketch to the finished work. Tagline: **"Every idea has its place."**

The name is a working name; a trademark check comes before release (several products already use "Dreamcatcher").

## What it does

- **Nodes on a board.** Every idea is a node: a word, a sentence, a picture, a voice note, a file from Cabinet, a document from Quill, a link, a task. Nodes are joined by lines that say how they are related ("needs", "part of", "contradicts", "next").
- **Documents are real nodes.** Drag a file from Cabinet onto the board and it is linked, not copied; rename or move the file and the board still finds it (through Find, the local index). Double-click opens it in its own program, through the Neo Plumber ([PLAN9.md](PLAN9.md)).
- **From map to outline to tasks.** The same board shows as a mind map, as an outline (which Quill opens as the skeleton of a document), or as a task list with three columns: *To do*, *Doing*, *Done*. A node becomes a task with one key.
- **Workflow companion.** A board can have steps ("Research › Draft › Review › Send"). DreamCatcher shows which step you are on, what is still open, and offers the Pad (template) that fits the next step. No deadlines nagging: Dijana mentions an open step at most once a day, and only if you asked her to.
- **Catch quickly.** A key combination from anywhere (Win+D) opens a small catch window: type or speak an idea, it lands on the "Inbox" board and waits to be sorted.
- **Together on the local network.** Two or more NBPOS computers in the same home or classroom can open one board and edit it at the same time, each with their own colour pointer, without an account and without a server on the internet (see [TOGETHER.md](TOGETHER.md)).
- **Plain file format.** A board is a folder with one text file (nodes and links) and its pictures, so Time Traveller, Chronos and `p9fs` handle it like any other folder; export to OPML, Markdown, FreeMind `.mm`, PNG, SVG and PDF.

## Works with

| Program | How |
| --- | --- |
| Quill (Pero) | An outline opens as a new document; headings in a document can be sent back as nodes |
| Cabinet Pro (Ormar Pro) | Drag files in; a board can be a "smart folder" in Cabinet; Magellan rules can put new files on a board |
| Calendar (Rokovnik) | A task with a date shows in the calendar |
| Find (Traži) | Searches boards, nodes and the documents they point to |
| Neo School | Ready boards for school projects and for learning a language |
| Kids' room | A simple mode with big nodes, pictures and stickers, no task columns ([KIDS.md](KIDS.md)) |

## From a map to a program (added 30 November 2026)

**Make a program from this map** turns a board into a Neo BASIC skeleton: the central node is the program, child nodes become procedures with their notes as comments, nodes marked *When*, *Ask*, *Show*, *Repeat* or *Choose* become events and commands, pictures and sounds on nodes become `USE` lines, and a workflow board becomes a small state machine. It also works the other way: Neo BASIC shows any program as a map, and hand-written lines are never overwritten. In the Kids' room a picture map becomes blocks. Rules and credits (FreeMind 2000, ThinkTank 1984, Leo, DRAKON 1986, Statecharts 1987): [NEO-BASIC.md](NEO-BASIC.md), section 11 (M1 to M6); coding step 517.

Lessons from Epic's Blueprints for the map-to-program path (typed pins, a live debugger, recorder that writes a graph, automation as flow): proposal [BLUEPRINTS-LESSONS.md](BLUEPRINTS-LESSONS.md), steps 1131 to 1142.

## The Brain, Notes and Worksheets (added 16 December 2026)

DreamCatcher becomes the Brain's workspace: Notes instead of the Notes widget (step 821, 1.0), the Conversation panel and Worksheets (819), Task and "Neo, do" (791, 817), "Show me how" (818), NeoGenie (825) and object links (827), all without cloud AI. See [BRAIN.md](BRAIN.md).

## How it looks: 2D and 2.5D in 1.0, 3D in 1.2 (added 26 December 2026)

The owner decided (26 December 2026): *"Confirm, and move the BASIC layer of DreamCatcher into 1.0"*, *"Put 2D and 2.5D into 1.0"*, *"They also adapt to the OS theme in their look"* and *"DreamCatcher is our own separate program too, the hub but also the link between applications."* The pictures below are **concepts, not screenshots**; nothing of this is coded yet.

**DreamCatcher is its own program** (Tools › DreamCatcher, Win+D for quick catch): the **hub** where a piece of work starts and ends, and the **link between programs**. A node points to a file of any program (Quill, NeoFilm, Gramophone, NeoPhoto, Neo BASIC, Cabinet), opens it in that program through the Neo Plumber, and the program can send things back to the board. No program needs DreamCatcher to work; DreamCatcher only ties them together.

**Neo BASIC is its own program too** (Tools › Neo BASIC, `BASIC` in Neo DOS; in the code already `user/neo-basic`, `neo-basic.library`). It opens plain-text listings (`.txt`, `.bas`, item B55 in [NEO-BASIC.md](NEO-BASIC.md)), and it also works inside DreamCatcher: a board opens as a listing and a listing as a board (517, DreamCatcher part of 1215).

| View | What you see | How you use it | Version | Step |
| --- | --- | --- | --- | --- |
| **2D: the flat board** (default) | one Neo window: tabs *Map*, *Outline*, *Tasks*, *Sheet*, *Neo BASIC*; nodes and labelled lines on a dotted board; on the right the workflow (*Research › Draft › Review › Send*) and a live Neo BASIC listing of the board; Dijana mentions an open step at most once | drag files in, a node becomes a task with one key, double-click opens the file in its program | 1.0 | 174 to 189 (DreamCatcher part), 761, 821, 1215 |
| **2.5D: the corkboard in the Room** | the same board pinned on a corkboard on the wall of the 2.5D Room: nodes are cards, links are red strings; on the desk the board's files as objects (Quill notebook, vinyl record for a song, film reel for a video); the Room in the theme of the OS (*Room from '85* with a Galaksija and a Pirot rug) | click a card and it flies out into an ordinary, flat and sharp 2D window; **Tab** goes back to the flat board; View › *Corkboard (Room)*, `DREAM VIEW ROOM` | 1.0 | 1248 (corkboard part), 798, 796 |
| **3D: the board in space** | cards as a wall in 3D space or in VR; the edited card always flies out flat | for showing and overview, not for typing | 1.2 | 800, 663 to 667 |
| **Neo BASIC views** | editor, *Flow* view (typed pins and wires) and *Map* view, in the same theme colours | listing ↔ board, `DREAM OPEN <board> AS BASIC` | 1.0 | 517, 1131, 1132, 1215 |

**Every view follows the OS theme** (step 1435, and the rule for all Neo programs): board colour, node shape, line style, font, window frame and Dijana's outfit change with the look; the board file stays the same.

| Theme | The board looks like |
| --- | --- |
| Neo (default) | light grey dotted board, white rounded nodes, the centre in orange |
| ICE Look | black board, red frames, green lines, square nodes, monospaced font (Sinclair QL, 1985) |
| Roots | cork and wood, red, yellow and green lines and nodes |
| Neon Noir | night blue, cyan frames, magenta lines |
| *Ја волим Србију* | everything in Cyrillic, white board, red embroidery-like border and blue lines |
| First Desk | 1-bit black and white, dithered board, Neo System font |

![DreamCatcher 2D: the flat board](img/dreamcatcher/dc-2d-en.png)

![DreamCatcher 2.5D: the corkboard in the Room](img/dreamcatcher/dc-25d-en.png)

![The same board in OS themes](img/dreamcatcher/dc-themes-en.png)

Inspired by: Minder and VYM mind maps (Linux, 2018 and 2004); Milanote and Miro boards (2015, 2011); the Magic Cap room (General Magic, 1994); Amiga Workbench palette prefs (Commodore, 1985). Serbian angle: *Room from '85* with a Galaksija (1983) and a Pirot rug, the *Ја волим Србију* look fully in Cyrillic, school boards (*Školski projekat*) and a *Slava* board.

## Based on

The mind-map engine follows open-source programs: **Minder** (GPL-3.0) and **VYM** (GPL-2.0) for the map, **Heimer** (GPL-3.0) for its simple style, and the FreeMind format for exchange. Live editing on the network uses a CRDT library (**Yjs** or **Automerge**, both MIT). The Neo interface is new, written with Neo Kit. Licences are checked again before code is taken ([APP-NAMES.md](APP-NAMES.md)).

## Estimate and order

About 8 person-months: board and nodes 3, Cabinet, Quill and Find links 2, outline and task views 1.5, live editing on the local network 1.5. It needs Neo Kit and the desktop first, so it comes after Cabinet and Quill. A first version can start earlier as a Flatpak program in the Linux box (Minder with a Neo theme) so the idea can be tried.
