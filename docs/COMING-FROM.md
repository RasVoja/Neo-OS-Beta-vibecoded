# If you are coming from…

**English** · [Srpski](COMING-FROM.sr.md) · Step 368, 11 December 2026.

Neo Boing Platinum OS borrows from many systems. If you know one of them, this page says what does the same thing here. The same tables are in Neo DOS: `KEYS FROM <system>` (Windows, Mac, Amiga, Linux, QL, console, rare). The first-start tour's last page has a button for each system, and `TOUR FROM <system>` keeps your choice in `ENVARC:from`.

## Windows

| There | Here |
| --- | --- |
| Win (Start) | Win: the Neo menu |
| Ctrl+Alt+Del | restart (Ctrl+Alt+Del) |
| Alt+Tab | Alt+Tab: the next window (in the order they opened); Win+Tab: all windows at a glance, a click brings one forward; or click a button on the Bar |
| Win+D | Window › To the Bar |
| Task Manager | the Caretaker: Neo › Caretaker, `TASKS` |
| `C:\` | `DH0:` (`ASSIGN` lists every name) |
| cmd: `dir`, `copy`, `del`, `type` | `DIR`, `COPY`, `DELETE`, `TYPE` |
| `taskkill /PID n` | `BREAK n` |

## Mac

| There | Here |
| --- | --- |
| Command+Space | Win: the Neo menu |
| Command+Q | the close box (X) |
| Command+M | Window › To the Bar |
| Activity Monitor | the Caretaker, `TASKS` |
| Trash | Dijana's Bin |
| Terminal: `ls`, `cat` | Neo DOS: `ls`, `cat` (or `DIR`, `TYPE`) |
| Finder | `DRAWER <volume:>` |

## Amiga, MorphOS and AROS

| There | Here |
| --- | --- |
| Ctrl+Amiga+Amiga | Shift+Alt+Alt or Ctrl+Alt+Del |
| right mouse button: the menu | right-click the menu bar |
| Amiga+M | Window › To the Bar |
| `ASSIGN`, `C:`, `S:`, `LIBS:` | `ASSIGN`, `C:`, `S:`, `LIBS:` (step 655) |
| `S:Startup-Sequence` | `S:startup-sequence`, `STARTUP` |
| `STATUS`, `BREAK n` | `STATUS`, `BREAK n` |
| a Workbench drawer | `DRAWER <volume:>` |
| the iconify gadget (AmigaOS 4) | Window › Iconify to the desk |

## Linux

| There | Here |
| --- | --- |
| Super | Win: the Neo menu |
| `ls`, `cat`, `ps` | `ls`, `cat`, `ps` |
| `kill -9 n` | `BREAK n` |
| `kill -STOP` / `-CONT` | `PAUSE n`, `RESUME n` |
| `sensors` | `SENSORS` |
| `~/.config` | `ENVARC:` |
| `/tmp` | `TEMP:` (`T:`) |

## Sinclair QL, ZX Spectrum and Commodore 8-bits

| There | Here |
| --- | --- |
| F1 (QL), BREAK | `HELP`, Ctrl+C |
| `PRINT 2+2` | `CALC 2+2` |
| `LOAD ""`, `RUN` | `RUN <program>` |
| `CAT`, `DIR mdv1_` | `DIR DH0:` |
| the QL's look | `SETENV look ice` (Win+L) |

Neo BASIC comes with steps 258 to 269.

### Coming from GEOS (Commodore 64 and 128)

| There | Here |
| --- | --- |
| the GEOS look | the GEOS Look, step 307 (planned, not in the ISO yet) |
| the GEOS menu with desk accessories | the leftmost menu of every program › Desk accessories (1067, 1.1) |
| Photo Scrap, Text Scrap, Photo and Text Manager | Clips and its albums (218, 1066) |
| geoWrite, geoPaint | Quill, NeoPhoto; your old files open and convert (1073, 1.2) |
| geoPublish, geoFile, geoMerge | Quill page mode (1074), own forms in Collection (1075), mail merge (1068) |
| geoSpell | spelling in every text field (759) |
| REU RAM disk | `RAD:`, `TEMP:` |
| your C64 Ultimate, Ultimate 64 or MEGA65 | Cabinet › Send to › Commodore (1072, 1.2); the Commodore 64 box in Arcade (1071, 1.2) |

**Inspired by, for Commodore owners:** GEOS 64 (Berkeley Softworks, Commodore 64, 1986); GEOS 128 (Berkeley Softworks, Commodore 128, 1987); geoWrite and geoPaint (1986); geoPublish (1987); geoFile, geoMerge, geoLabel, geoDex, geoFont (1987 to 1988, to be checked); GeoWorks Ensemble (GeoWorks, PC, 1990); FreeGEOS (bluewaysw, Apache-2.0, 2016 onward); GEOS 2.0 rebuilt source (Maciej Witkowiak and Michael Steil, 2016); MegaPatch 3 and GDOS64 (Markus Kanet, 2018 and 2026); geos65 (Falk Rehwagen, MEGA65, beta); GeoUltra (Xander Mol, Ultimate 64, 2026); C64 Ultimate (Commodore, 2025); TeensyROM 0.9.1 (2026). Full list: [GEOS-PROPOSAL.md](GEOS-PROPOSAL.md), section 4.

## Consoles

| There | Here |
| --- | --- |
| Home | the Win key |
| Start / Options | the Neo menu |
| A / B | Enter / Esc |
| D-pad | the arrows |

The Arcade Hall comes with steps 292 to 297, game pads with step 640.

## Rare computers: Atari ST, RISC OS, BeOS and Haiku

| There | Here |
| --- | --- |
| Atari: the Desk menu | the Neo menu (Win) |
| RISC OS: the middle click (menu) | a right-click (menu) |
| RISC OS: the iconbar | the Bar |
| BeOS: the Deskbar | the Bar, the Neo menu |
| BeOS: the Team Monitor | the Caretaker |
| Haiku: Tracker | `DRAWER <volume:>` |

Inspired by: Apple's *Switch* pages (2002), the Ubuntu *Switching from Windows* guide (2000s), the Haiku *Welcome* package (2010s).
