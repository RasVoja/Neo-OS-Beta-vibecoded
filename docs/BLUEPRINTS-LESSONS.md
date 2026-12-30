# What DreamCatcher and Neo BASIC can learn from Blueprints

**English** · [Srpski](BLUEPRINTS-LESSONS.sr.md) · Adopted 23 December 2026 (the owner: *"Build it in"*) · docs only, nothing coded · **[lite]**

The owner asked (23 December 2026): *"What can we learn for DreamCatcher and Neo BASIC from Blueprints (Blueprints Visual Scripting) by Epic Games?"* This page reads Epic's public Blueprints documentation, compares it with what Neo already plans, and proposes what to take. **Only ideas are taken.** Unreal Engine and its editor are under Epic's own licence, so no code, no pictures and no names of Epic's products go into Neo; Neo stays GPLv3.

## 1. What Blueprints is, in short

| Part of Blueprints | What it does | Source |
| --- | --- | --- |
| **Nodes and wires** | A program is a graph. White **exec pins** (a triangle) say *what runs next*; **data pins** pass values. A node runs only when its exec pin is reached | Epic, *Overview of Blueprints Visual Scripting* |
| **Typed pins** | Each value type has its own pin colour (number, text, true/false, object, vector); a wire only joins pins that fit, or the editor offers a converter node | Epic docs; colours known from the editor, list *to be checked* |
| **Pure and action nodes** | *Pure* nodes (no exec pins) only compute a value; action nodes change something and sit on the exec wire | Epic, *Exposing C++ to Blueprints* (`BlueprintPure`) |
| **Events** | An event node has no input exec pin and starts when something happens (overlap, key, timer) | Epic, *Overview* |
| **Functions and macros** | A function has one entry and one exit and can be called from elsewhere; a macro is copied into the graph at compile time and may have several exec outputs (good for flow control) | Epic, *Overview* |
| **Blueprint kinds** | Class, Level (one per level, took over Kismet's role), Interface (names only, no code), Function Library, Macro Library, data-only (only changed values), Editor Utility | Epic, *Overview*; Epic blog *What can you do with Blueprints*, 4 April 2014 |
| **Construction Script** | Runs when an object is placed and again in the editor whenever its properties change, so you see the result at once | Epic, *Overview* |
| **Debugger** | Breakpoints on nodes, watches on pins, hover a pin to see its value while paused, an execution trace, a call stack that mixes Blueprint and native C++ functions, pick which instance to watch | Epic, *Blueprint Debugger* |
| **Blueprint and C++ split** | Two reasons to choose C++: **speed** and **complexity of expression** (big data, strings, heavy maths read better as code). C++ shows itself to Blueprints with markers: `BlueprintCallable`, `BlueprintPure`, `Latent` (waits, such as a delay), `ExpandEnumAsExecs` (a choice becomes exec outputs), `DeprecatedFunction` with a message, `AdvancedDisplay`, and *Implementable Events* that a designer fills in | Epic, *Exposing C++ to Blueprints Visual Scripting* |
| **History** | Kismet in Unreal Engine 3 (about 2006, *to be checked*), Blueprints in Unreal Engine 4 (2014); **Blueprint Nativization** (turning graphs into C++) was **removed in Unreal Engine 5.0**; Verse (2023) runs on the Blueprint virtual machine (community statement, *to be checked*) | Epic blog 2014; Unreal forums thread *Why was Blueprint Nativization removed?* (2021) |

## 2. What Neo already has

Neo BASIC already plans "one program, several faces" ([NEO-BASIC.md](NEO-BASIC.md), section 10): blocks (V1), a flow view (V2), a stage (V3), an event sheet (V4), paths (V5) and live values (V6), steps 515 and 516 in 1.0; the DreamCatcher map turns into a program and back (M1 to M6, step 517). The export proposal ([BASIC-EXPORT-PROPOSAL.md](BASIC-EXPORT-PROPOSAL.md), PR #282, steps 976 to 990) adds a property panel and changing code while paused (979), command picking and completion (980), a script port and a macro recorder that writes Neo BASIC (983), `neo-blocks.library` (984) and *Play this map* (985). The Brain block (816 to 831) brings "Show me how" (818) and Worksheets (819).

So Neo does not need a second visual language. What Blueprints teaches is **how a graph face becomes a serious tool**: types on the wires, a real debugger, clean edges between the fast native part and the easy part, and tidy big graphs.

## 3. What to learn: the table

Versions: **1.0** only where the step makes the 1.0 flow view (515) usable; the rest in 1.1 to 1.3. Every idea gets a GUI entry, a Neo DOS command and a Neo BASIC word (the owner's rule of 18 December 2026), and a menu item.

| # | Idea | What Neo gets | Where (menu, Neo DOS, Neo BASIC) | Inspired by (source, platform, year) | Version | Serbian or Yugoslav angle | Step (proposed) | Estimate |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| BP1 | **Typed pins and wires** | In the flow view (V2) every pin has a type: number, text, yes/no, picture, sound, file, list, Neo object; **colour and shape** (circle, square, diamond, so colour-blind users and children read it too); a wrong wire will not snap and the editor offers a converter node (number › text); *pure* nodes without exec pins for values, a **formula node** (type `a*b+c`, get the small graph, and back) | Neo BASIC › View › Flow; `FLOW TYPES ON`; text view shows the same types as `%`, `$` and `?` suffixes | Blueprints typed pins and `BlueprintPure` (Epic, Unreal Engine 4, 2014); LabVIEW coloured wires (National Instruments, 1986); Math Expression node (Epic, *to be checked*) | 1.0 | Terms in Serbian: *čvor* (node), *priključak* (pin), *žica* (wire), *izvršna žica* (exec wire); a wire picture anyone who soldered a **Galaksija** (Voja Antonić, 1983; the build guide in the special issue *Računari u vašoj kući*) understands | 1131 | 1.5 pm |
| BP2 | **Live debugger on the graph** | F9 on a node sets a breakpoint (in blocks, flow, stage and text alike); while paused, hover a pin to see its value; a **Watch** list; the exec wires **glow** along the path that ran (calm, no glow with *Reduced motion*); an execution trace; one call stack that shows Neo BASIC procedures and the native library calls under them; choose which running copy of the program to watch | Neo BASIC › Debug › Breakpoint, Watch, Trace; `BREAK AT 120`, `WATCH score`, `TRON` and `TROFF` (the classic BASIC trace words; Neo DOS `TRACE` stays the network command); Neo DOS `BASIC DEBUG prog` | Blueprint Debugger (Epic, Unreal Engine 4 and 5); Scratch glowing blocks (MIT, 2007); Amiga MonAm and the SAS/C CodeProbe debugger (1980s, *to be checked*) | 1.0 | Dijana says the value in plain Serbian or English beside the pin (*"rezultat je 7"*); the trace can be printed like a 1980s magazine listing | 1132 | 2 pm |
| BP3 | **Context search for nodes** | Right click on the board, or drag a wire out of a pin into empty space: a search list shows **only the nodes that fit that pin's type**, in Serbian (Latin and Cyrillic) and English, with synonyms | Flow view › right click › Add node; the same list as 980 *Pick a command* | Blueprint context-sensitive action menu (Epic, 2014); IntelliSense (Microsoft, 1997) | 1.0 | Search finds a node by its Serbian or English word (`PONAVLJAJ` and `REPeat` are one node) on step 815's bilingual keywords | 1137 | 0.5 pm |
| BP4 | **Collapse to procedure, function or macro** | Select a group of nodes › *Collapse to procedure*: it becomes a `DEFine PROCedure` (one way in, one way out) or a **macro** (copied in place, may have several exec outputs, for your own `IF`-like nodes); local variables; procedure and macro libraries shared between programs as `MODULE`s | Flow view › Edit › Collapse to…; `MODULE`, `USE` (512) | Blueprint functions, macros, Collapse Nodes, Function and Macro Libraries (Epic, 2014); AmigaBASIC `SUB` (Microsoft for Commodore, 1985) | 1.1 | A shared Serbian school library of procedures (`CRTAJ_ZASTAVU`, `PITAJ_ODGOVOR`) in Neo School | 1133 | 1 pm |
| BP5 | **Event nodes and dispatchers** | Event nodes (red header, no input exec pin): `ON CLICK`, `ON KEY`, `EVERY` (511); a program can **announce its own event** ("level done") and other programs or Tiles **subscribe**, through the Lux port | Flow view › Add › Event, Announce; `ANNOUNCE "done"`, `ON ANNOUNCE`; Neo DOS `PORT LISTEN` | Blueprint events and Event Dispatchers (Epic, 2014); ARexx ports (Amiga, 1987); SymbOS messages between tasks (Prodatron, 2006) | 1.1 | A Tile on the Bar that listens to the school bell event of *Školsko zvono* (960) | 1134 | 1 pm |
| BP6 | **Interfaces: "this object can…"** | A named promise without code (*can print*, *can play*, *can show in the Room*); any Neo object, datatype or Neo BASIC program that keeps the promise appears in nodes and menus that need it; DreamCatcher links know them | Neo BASIC › Insert › Interface; `CAN "print"`; Settings › Libraries shows who keeps which promise | Blueprint Interfaces (Epic, 2014); Amiga datatypes (Commodore, 1992); BOOPSI methods (Commodore, 1990) | 1.1 | Interface names in both languages in the catalogs (*ume da štampa*) | 1135 | 1 pm |
| BP7 | **Setup script on the stage** | Every object on the stage (V3) or a DreamCatcher board can have a **Setup** part that runs while you edit, whenever a property changes, so you see the result at once (a fence with *count = 8* draws eight posts); it never touches files outside its project | Stage view › object › Setup; `ON SETUP` | Blueprint Construction Script (Epic, 2014); HyperCard `openCard` (Apple, 1987) | 1.1 | Example in Neo School: a *kolo* of N dancers in a circle, drawn as you change N | 1136 | 1 pm |
| BP8 | **Native and easy, cleanly split (the Blueprint and C++ lesson)** | Rust libraries in `LIBS:` describe what they show to Neo BASIC in a small description file (like the Amiga `.fd` files): *callable*, *pure*, *waits* (latent), *choice as outputs*, *retired, use X* with a message, *advanced* (hidden by default), and **events a Neo BASIC procedure fills in**. From that one file the Neo BASIC word, the Neo DOS command, the flow node and the Help line are made automatically (the DOS/GUI/BASIC rule). The profiler marks a slow hot spot and suggests *move this into a library*. **No nativization**: Epic removed it in 5.0, so Neo keeps one byte-code path and makes the libraries fast instead | Settings › Libraries › *What it offers*; `LIBSTAT` (861) shows exported words; Neo BASIC › Debug › Profile; Brain SDK (831), `neo-basic.library` (865) | `UFUNCTION` specifiers and *Balancing Blueprint and C++* (Epic, 2014 to 2018); Blueprint Nativization removed (Unreal Engine 5.0, 2022); Amiga `.fd` files and `fd2pragma` (Commodore, 1985 onward) | 1.1 | Serbian help lines come from the same description file, so a library is never half translated | 1138 | 2 pm |
| BP9 | **Recorder that writes a graph** | Blueprints has **no** macro recorder (its *macros* are reusable graphs). Neo joins both: *Watch me* (983) records clicks in any program and writes Neo BASIC, and the same recording opens as an **editable flow graph** with typed pins, which can be collapsed into a macro (BP4) and given a key or a Tile | Tools › Watch me › *Open as graph*; `RECORD MACRO`, `FLOW "macro"` | Excel VBA recorder (Microsoft, 1993); Blueprint macros (Epic, 2014); Apple Shortcuts (2018) | 1.1 | A ready recorded example: filling in a Serbian *zahtev* form in Quill | 1139 | 0.5 pm |
| BP10 | **Tidy big graphs, and text underneath** | Comment boxes with colour, reroute dots, align and straighten, bookmarks, a mini-map; **the graph is saved as Neo BASIC text** with small layout markers, never a binary file, so Time Traveller and git show a readable **diff**, and two versions can be merged; *Copy* puts text on the clipboard that pastes into a post or a mail | Flow view › Arrange; Time Traveller › Compare; `FLOW DIFF a b` | Blueprint comment boxes, reroute nodes and Diff tool (Epic); lesson from Blueprint binary `.uasset` merges (Unreal users, *to be checked*); Godot VisualScript removed in Godot 4 (2023) because text stayed the main face (*to be checked*) | 1.1 | Comment boxes accept Cyrillic and Latin at once; the printed listing with QR (988) carries the graph too | 1140 | 1 pm |
| BP11 | **Graph face for automation in every program** | `neo-blocks.library` (984) gets the flow face too: Magellan rules, the Startup Editor, Neo DOS scripts and DreamCatcher node scripts (985) can be seen and edited as typed node graphs, with the same debugger | Any program › Tools › Automation › *Show as flow*; `FLOW "S:startup-sequence"` | Blueprint Level and Editor Utility Blueprints (Epic, 2014); Node-RED (IBM, 2013, Apache-2.0); Quartz Composer (Apple, 2005) | 1.2 | Ready flows for Serbian use: Cyrillic ↔ Latin conversion of a folder, *e-Uprava* PDF forms sorted into a folder (idea, *to be checked*) | 1141 | 1.5 pm |
| BP12 | **Actors with components for the 1.3 games** | In the 1.3 game tools (924 to 940) a sprite or Room object is an **actor** made of components (picture, sound, collision, movement, path V5) with its own event graph; data-only children change only values (*Šumski Bane* with more speed) | Game tools › Actor; `ACTOR`, `COMPONENT` | Blueprint Class, components and data-only Blueprints (Epic, 2014); Kismet (Unreal Engine 3, about 2006, *to be checked*); Klik & Play (1994) | 1.3 | Example actors from the 1.3 games: *Trolejbus 28*, *Dijanin trag*, *Uskoci* | 1142 | 2 pm |

**Sum: 15 pm.** 1.0: 4 pm (1131, 1132, 1137); 1.1: 7.5 pm (1133 to 1136, 1138 to 1140); 1.2: 1.5 pm (1141); 1.3: 2 pm (1142). Numbers 1131 to 1142 are proposed because 1102 to 1130 are held by other open proposals (Enforcer 1102 to 1113, PR #290; browser import 1114 to 1117, PR #294; Simple look 1118, PR #289; games using the whole system 1114 to 1130, PR #293); if those move, these move with them.

## 4. What not to take

| Do not take | Why |
| --- | --- |
| A graph-only language | Godot removed its separate VisualScript in Godot 4, and Blueprints users keep heavy logic in C++; in Neo the graph stays a face of the same Neo BASIC text (rule of section 10) |
| Binary graph files | They cannot be compared or merged; Neo saves text |
| "Spaghetti" by default | Big graphs need collapse (BP4), comment boxes and the formula node (BP1); the Brain may suggest *collapse this* once, never by itself |
| Nativization (graph to C++ to machine code) | Epic removed it in Unreal Engine 5.0; one byte-code path plus fast libraries (BP8) is easier to keep correct |
| Epic code, art, names or the Unreal look | Unreal Engine licence; Neo takes ideas only and credits them |
| Cloud AI to write graphs | Not in Neo (rule of 11 December 2026); only the offline Neo assistant (668 to 672) in 1.2 |

## 5. Open-source helpers to check before code

| Library | For | Licence |
| --- | --- | --- |
| `egui_node_graph` / `egui-snarl` (Rust) | Drawing the node board in a Rust GUI | MIT or Apache-2.0, *to be checked* |
| imnodes (C++) | Reference for pins and wire hit-testing | MIT, *to be checked* |
| Rete.js | Web export of the graph (977 web build) | MIT, *to be checked* |
| Node-RED | Ideas for flow debugging and node packs | Apache-2.0 |

## 6. Sources

- Epic Games, *Overview of Blueprints Visual Scripting in Unreal Engine*, dev.epicgames.com (read 23 December 2026)
- Epic Games, *Blueprint Debugger in Unreal Engine*, dev.epicgames.com
- Epic Games, *Exposing C++ to Blueprints Visual Scripting*, dev.epicgames.com
- Epic Games, *Coding in Unreal Engine: Blueprint vs. C++*, dev.epicgames.com
- Epic Games blog, *What can you do with Blueprints?*, 4 April 2014
- Epic Games tech blog, *Balancing Blueprint and C++*, 17 August 2018 (page could not be fetched from the cloud, title and date from search)
- Unreal Engine forums, *Why was Blueprint Nativization removed?* (2021) and *Who invented Blueprints?*

## 7. Decisions for the owner

| # | Question | Proposal |
| --- | --- | --- |
| D1 | Take BP1 to BP12 as steps 1131 to 1142? | Yes, as in the table |
| D2 | BP1, BP2 and BP3 in 1.0 (with the flow view of step 515)? | Yes; without types and a debugger the 1.0 flow view stays a toy |
| D3 | Neo words: *čvor, priključak, žica* in Serbian, *node, pin, wire* in English? | Yes |

See also [NEO-BASIC.md](NEO-BASIC.md), [DREAMCATCHER.md](DREAMCATCHER.md), [BRAIN.md](BRAIN.md), [BASIC-EXPORT-PROPOSAL.md](BASIC-EXPORT-PROPOSAL.md) (PR #282), [ROADMAP-1.0.md](ROADMAP-1.0.md), [ROADMAP-1.3.md](ROADMAP-1.3.md).
