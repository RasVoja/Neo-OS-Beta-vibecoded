# BOOPSI and LIBS: in Neo Boing Platinum OS: discussion and proposal

11 December 2026. **Owner's decision (11 December 2026): C now, B after Genode, D for 1.1.** Written into ROADMAP-1.0 as steps **1327** (C), **1328** (B) and **1329** (D) on 24 December 2026; no code changed yet.
Read: repo `RasVoja/Neo-OS-Beta-vibecoded` at `35b664e` (S-160), `system/libs/README`, `user/neo-gfx` (Neo Kit), `fortress/src/elf.rs`, `user/neo-rt`, [LOOK-AND-KIT.md](LOOK-AND-KIT.md), the 1.1 candidates list, item 4 (Application SDK).

## 1. What Neo has today

| Amiga idea | What it is on the Amiga | State in Neo (S-160) |
|---|---|---|
| `LIBS:` assign | Folder of `.library` files | **Exists as a name** (step 655), points to `BOOT:libs/`, which holds only a README |
| `OpenLibrary("name", version)` | Loads a shared library at run time, with a minimum version | **Does not exist.** The kernel loads static ELF programs only (`elf.rs` reads `PT_LOAD` only), no dynamic linking |
| One copy of code for all programs | Every program shares the library | **No.** Every program carries `neo-rt`, `neo-gfx` (Neo Kit) and `neo-keys` inside. A kit fix means rebuilding every program (the ISO is built whole anyway) |
| BOOPSI objects and classes | `rootclass`, `gadgetclass`, `imageclass`, `icclass`; `NewObject`, `SetAttrs`, `GetAttr` | **Does not exist.** Neo Kit is a set of drawing functions (`toolbar()`, `progress()`, `pie()`, `tabs()`) plus a `ListView` over a `Source` trait |
| Tag-based attributes | `OM_SET` / `OM_GET` with (tag, value) lists | No. The program holds its state and calls the drawing |
| Notification between objects | `ICA_TARGET`, `ICA_MAP`, `OM_NOTIFY` (a slider moves a field with no code) | No. The program wires every link by hand |
| Public classes by name | `AddClass()`: a third party adds a class, everyone uses it | No |
| Datatypes as BOOPSI classes | `picture.datatype`, `sound.datatype`, extensible | Step 226 only **recognises** a file's kind from its bytes (`sniff`); no classes, no decoder plug-ins |
| MUI on top of BOOPSI | Groups, automatic layout, notify, prefs | Neo Kit is **inspired by the look** of MUI classes (K1, K33-K40) but has **no layout and no notify** |

In short: Neo took the **name and layout** (`LIBS:`) and the **look of MUI gadgets**, but **not** the BOOPSI object model and **not** the Libraries mechanism. `neo-ui.library`, `neo-rtg.library` and `neo-ahi.library` are names in a README for now, tied to the 1.1 Application SDK.

## 2. Does it make sense today?

**Libraries model: yes, in a modern form.**

| Good then (take it) | Bad today (leave it) |
|---|---|
| Version on open (`OpenLibrary(name, 39)`): the program says what it needs | One address space, no protection: a library bug brings everything down |
| Swap the implementation without touching programs (Picasso96/CyberGraphX, AHI drivers) | Jump table as ABI: fragile, maintained by hand |
| Small programs, one fix reaches everyone | Rust has no stable ABI, so libraries must export an `extern "C"` layer |
| `LIBS:` as one place, `ASSIGN LIBS: ADD` for add-ons | |

Important for Fortress and Genode (decision 0001): on a microkernel a library **cannot** hold shared state the Amiga way. Only **code** is shared (Genode already has it, `ld.lib.so`); shared state (screen, sound, fonts) must be a **service** behind messages. So `neo-rtg.library` = thin shared code + RTG service; `neo-ahi.library` = shared code + sound service. Same as AmigaOS 4 and MorphOS today, but with protection.

**BOOPSI: the idea yes, the binary form no.**

BOOPSI's ideas are still the base of every toolkit: objects with attributes, links without code, classes added by third parties. Qt calls it *properties + signals/slots*, GTK *GObject + bindings*, SwiftUI and Flutter *reactive state*. What should not be copied literally: tag lists as `(u32, void*)` are not type-safe in Rust, and dispatching every method through one `DoMethod` number is hard to debug. The Neo version wants typed attributes in Rust, with tag lists only at the boundary for C and Neo BASIC.

## 3. Are LIBS: and BOOPSI classes enough for an SDK?

No. On their own they give code sharing and objects. An outside coder also needs:

| # | Missing | Why it matters for the SDK | Amiga/inspiration |
|---|---|---|---|
| 1 | **Automatic layout (groups)** | The biggest gap. Neo programs draw at pixel positions today. Serbian text is longer than English, Cyrillic and Latin switch live, the user changes the font: without layout every translation breaks windows | MUI groups (1993), ReAction `layout.gadget` (1999) |
| 2 | **Attributes + notification** | "Slider moves number" in one line instead of 30; fewer beginner bugs | BOOPSI `ICA_TARGET` (1990), MUI `MUIM_Notify` |
| 3 | **Window description outside code** (declarative file or macros) | Neo BASIC and a future visual editor build the same window; translators see the strings | MUI macros, Qt `.ui`, Slint language |
| 4 | **Stable ABI and versions** | A program built for 1.1 runs on 1.3 | `OpenLibrary` versions, semver |
| 5 | **Accessibility** (screen-reader tree, keyboard everywhere) | BOOPSI never had it; required today, for children and older users too | AT-SPI, AccessKit (Rust) |
| 6 | **Localisation in the kit** (catalogs) | Ties to the Language SDK | `locale.library` (1992) |
| 7 | **Bindings**: Rust first, C ABI for C/C++/Zig, Neo BASIC | More languages, more coders | Amiga NDK |
| 8 | **Datatypes as sandboxed plug-ins** | A new picture format for every program at once, safely | BOOPSI datatypes (AmigaOS 3.0, 1992) |
| 9 | **Background work** | A window never freezes | K38 already planned (step 619) |
| 10 | **Docs, templates, simulator** | Already in the Application SDK item | ROM Kernel Manuals, Be Book |

## 4. Options

Estimates are rough, in person-months (pm) on the roadmap's scale.

| Option | What | Cost | Pros | Cons |
|---|---|---|---|---|
| **A. Leave as is** | Static Neo Kit, empty `LIBS:` | 0 | Fast, safe, the ISO is built whole anyway | No third-party classes, no layout, the SDK is "copy our code" |
| **B. Real `.library` files (shared code only)** | Dynamic ELF, `OpenLibrary(name, version)`, `extern "C"` layer, `LIBS:` filled | ~3-4 | Swappable implementations (RTG/AHI), smaller programs | UI still written by hand; on Fortress it is work to be redone on Genode |
| **C. "Neo BOOPSI" in Neo Kit** | Classes, typed attributes, notification, layout groups, public classes by name; statically linked for now | ~4-6 | Biggest gain for the SDK and Neo BASIC; K33-K40 (617-619) become classes naturally | Existing programs move to the new classes gradually |
| **D. B + C + window description** | `neo-ui.library` = Neo BOOPSI as a shared library on Genode, `.neoui` window files, RTG/sound services | ~10-14 | The full Amiga story and an SDK ready for outside authors | Most expensive; depends on the Genode move |
| **E. An existing Rust toolkit** (Slint, iced, egui) | Use someone else's layout and model | ~3 integration | Layout and accessibility quickly | Loses the Neo/Amiga identity and the Neo Kit work; licences and `no_std` need checking |

## 5. Proposal, approved 11 December 2026

1. **Now, before the Application SDK: option C.** Layout groups first (point 1), then attributes and notification. Best done with steps 617-619, since K33-K40 easily become the first classes (`List`, `Tabs`, `Lamp`, `Link`, `About`, `Process`, `ColorPicker`).
2. **After the Genode move: option B**, because Genode already has shared libraries; do not build a dynamic loader on Fortress that will be thrown away.
3. **Goal for the 1.1 Application SDK: option D**, with accessibility and localisation from day one.
4. Amiga names stay as aliases (`intuition`, `gadgetclass`, `OpenLibrary` in Neo BASIC), as already agreed for LIBS.

**In the roadmap (steps 1327 to 1329 since 24 December 2026):** "Neo BOOPSI: classes, attributes, notification and layout in Neo Kit", 1.0 group with 617-619, ~4-6 pm; and for 1.1 "neo-ui.library as a shared library + `.neoui` window description", in the Application SDK item.

**Serbian angle:** the first example in the "My first program" track is a bus timetable: an hour slider linked to the list of departures with one line of notification, and the window grows by itself when switched to Cyrillic.

## 6. What is coded (round 24, 24 December 2026)

| Part | Where | End user | Power user |
|---|---|---|---|
| Neo BOOPSI (1327, first part) | `user/neo-ui` (neo-ui.library, alias intuition.library) | nothing to learn: programs use it | 12 public classes with Amiga aliases, 10 typed attributes, notes, layout in groups by weight, hit and click, drawing through `Paint`; 11 host tests |
| From Neo DOS | `CLASSES` (SR `KLASE`), `UI NEW|TEXT|SET|GET|NOTIFY|CLICK|SHOW|LIST|CLEAR` | — | the object model from the command line and from Neo BASIC through `DOS`; `UI SHOW` draws the window with letters |
| Real libraries (1328, first part) | `OPENLIBRARY <name> [<version>]` (SR `OTVORIBIBLIOTEKU`), `neo_ui::abi` | `LIBSTAT` shows what is opened | Amiga names accepted (`intuition`, `graphics`), the lowest version checked; the `extern "C"` calls `neoui_new`, `neoui_set`, `neoui_get`, `neoui_notify`, `neoui_set_text`, `neoui_version` stay the same when the shared `.library` comes with Genode |

Not done yet: the desk drawing Neo BOOPSI windows (the Neo Kit window with 617 to 619), keyboard focus and Tab between objects, `NEWOBJECT` as Neo BASIC keywords (today through `DOS "UI NEW ..."`), the shared `.library` files themselves (after Genode).

**My first program, the bus timetable (SDK example, not in the OS):**

```
UI NEW group
UI NEW group IN 0
UI SET 1 horiz 1
UI NEW text IN 1 Sat
UI NEW slider IN 1
UI SET 3 max 23
UI NEW text IN 0
UI NOTIFY 3 value 4 value
UI NEW button IN 0 Sada
UI NOTIFY 5 pressed =1 3 value 12
UI SET 3 value 14
UI SHOW
UI TEXT 2 Час
UI SHOW
```

The hour slider writes its value into the text with one note; the button sets the hour to 12; with a longer Cyrillic label the window grows by itself.

### Round 25: Neo BASIC and the keyboard

| Part | End user | Power user |
|---|---|---|
| Neo BASIC words `NEWOBJECT(class$[, parent])`, `SETATTR id, attr$, value`, `GETATTR(id, attr$)`, `NOTIFY src, attr$, [when,] dst, attr$[, value]` | — | a program makes the same objects as `UI` (and `DOS "UI SHOW"` draws them); a text goes in with `SETATTR id, "text", t$` |
| The keyboard: Tab, Shift+Tab, arrows, Space | Tab moves between buttons and sliders, Space presses | `UI KEY TAB|BACKTAB|LEFT|RIGHT|UP|DOWN|SPACE` (SR `UI TASTER ... NAZAD|LEVO|DESNO|GORE|DOLE|RAZMAK`); a slider moves by one, Up and Down by a tenth; the object with the focus is drawn `<--->` |
| One call for scripts | — | `Ui::call(op, numbers, words)`, the numbers `CALL_NEW` to `CALL_TEXT`, which Neo BASIC's `Host::ui` passes on |

The bus timetable in Neo BASIC:

```
g = NEWOBJECT("group")
s = NEWOBJECT("slider", g)
t = NEWOBJECT("text", g)
b = NEWOBJECT("button", g)
SETATTR s, "max", 23
SETATTR b, "text", "Sada"
NOTIFY s, "value", t, "value"
NOTIFY b, "pressed", 1, s, "value", 12
DOS "UI SHOW"
```

### Round 26: more from MUI 4 and MUI 5 (617 to 619, K33 to K39)

| K | What | End user | Power user |
|---|---|---|---|
| K33, K40 | List rows: edit in place, add, remove, move, sort | a list sorts in Serbian order (č after c, đ after d; Cyrillic in azbuka order) and shows the sort arrow | `Ui::set_row`, `add_row`, `remove_row`, `move_row`, `sort_rows`; `UI ROW|ADD|REMOVE|MOVE|SORT` (SR `UI RED|DODAJ|UKLONI|POMERI|SLOŽI`) |
| K34 | Tabs: add, close, move | the chosen card moves with its tab | the same row calls on tabs |
| K35 | Lamp | a shape for every state, never colour alone: `( )` off, `(*)` on, `(~)` waiting, `(!)` error | `state` 0 to 3 |
| K36 | Link | shows its address before it opens in Voyager | text `label|address`, `Ui::link_address`, Space or a click presses it |
| K38 | Background work | the bar shows how far it is, `40 %` | `process` class, `value` from `min` to `max` |
| K39 | Colour picker | the colour and its hex code; arrows walk the hue, Up and Down the brightness | `colour`, `to_hsv`, `from_hsv`, `hex`; `UI COLOUR <id> #rrggbb|KILIM <n>`, `UI KILIM` (the Pirot kilim palette) |
| 1328 | `VERSION <library>` | `VERSION intuition.library` as on the Amiga | version, Amiga name and the programs carrying it |

Not done yet: drag to reorder on the desk (needs the desk's Neo BOOPSI windows), remembered column widths, K37's one About window, K40's button sets from a theme file, the eyedropper and recent colours.

### Round 27: one About window (K37)

`ABOUT <program>` (SR `OPROGRAMU`) builds the same About window for every program from neo-ui.library's objects: name and version (its `$VER:`), what it is based on, the licence, where authors and translators are listed, a link to its manual and an OK button. The window grows with a longer Serbian or Cyrillic line. Power user: the program's page in `progdocs.rs` is the only place to fill in.

## Inspired by

| Source | Platform | Year |
|---|---|---|
| Exec Libraries, `OpenLibrary`, `LIBS:` | AmigaOS 1.0 (Commodore) | 1985 |
| BOOPSI (Object Oriented Intuition) | AmigaOS 2.0 (Commodore) | 1990 |
| BOOPSI datatypes | AmigaOS 3.0 (Commodore) | 1992 |
| MUI (Stefan Stuntz) | Amiga | 1993 |
| ClassAct / ReAction | Amiga, AmigaOS 3.5 | 1997 / 1999 |
| Zune (open MUI) | AROS | 2000s |
| Qt properties, signals and slots | Trolltech | 1995 |
| GObject | GTK 2 | 2002 |
| Shared libraries and sessions | Genode | 2008 onwards |
