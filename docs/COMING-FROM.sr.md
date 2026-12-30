# Ako dolaziš sa…

[English](COMING-FROM.md) · **Srpski** · Korak 368, 11. decembar 2026.

Neo Boing Platinum OS pozajmljuje od mnogo sistema. Ako znaš neki od njih, ova strana kaže šta ovde radi isto. Iste tabele su u Neo DOS-u: `KEYS FROM <sistem>` (Windows, Mac, Amiga, Linux, QL, console, rare). Poslednja strana obilaska pri prvom paljenju ima dugme za svaki sistem, a `TOUR FROM <sistem>` čuva izbor u `ENVARC:from`.

## Windows

| Tamo | Ovde |
| --- | --- |
| Win (Start) | Win: Neo meni |
| Ctrl+Alt+Del | restart (Ctrl+Alt+Del) |
| Alt+Tab | Alt+Tab: sledeći prozor (redom kojim su otvoreni); Win+Tab: svi prozori odjednom, klik dovodi jedan napred; ili klik na dugme na Baru |
| Win+D | Prozor › Na Traku |
| Task Manager | Domar: Neo › Domar, `TASKS` |
| `C:\` | `DH0:` (`ASSIGN` izlistava sva imena) |
| cmd: `dir`, `copy`, `del`, `type` | `DIR`, `COPY`, `DELETE`, `TYPE` |
| `taskkill /PID n` | `BREAK n` |

## Mac

| Tamo | Ovde |
| --- | --- |
| Command+Space | Win: Neo meni |
| Command+Q | kućica za zatvaranje (X) |
| Command+M | Prozor › Na Traku |
| Activity Monitor | Domar, `TASKS` |
| Trash | Dijanina Korpa |
| Terminal: `ls`, `cat` | Neo DOS: `ls`, `cat` (ili `DIR`, `TYPE`) |
| Finder | `DRAWER <disk:>` |

## Amiga, MorphOS i AROS

| Tamo | Ovde |
| --- | --- |
| Ctrl+Amiga+Amiga | Shift+Alt+Alt ili Ctrl+Alt+Del |
| desni taster miša: meni | desni klik na traku menija |
| Amiga+M | Prozor › Na Traku |
| `ASSIGN`, `C:`, `S:`, `LIBS:` | `ASSIGN`, `C:`, `S:`, `LIBS:` (korak 655) |
| `S:Startup-Sequence` | `S:startup-sequence`, `STARTUP` |
| `STATUS`, `BREAK n` | `STATUS`, `BREAK n` |
| fioka na Workbench-u | `DRAWER <disk:>` |
| dugme za ikonu (AmigaOS 4) | Prozor › Ikona na radnom stolu |

## Linux

| Tamo | Ovde |
| --- | --- |
| Super | Win: Neo meni |
| `ls`, `cat`, `ps` | `ls`, `cat`, `ps` |
| `kill -9 n` | `BREAK n` |
| `kill -STOP` / `-CONT` | `PAUSE n`, `RESUME n` |
| `sensors` | `SENSORS` |
| `~/.config` | `ENVARC:` |
| `/tmp` | `TEMP:` (`T:`) |

## Sinclair QL, ZX Spectrum i Commodore 8-bitni

| Tamo | Ovde |
| --- | --- |
| F1 (QL), BREAK | `HELP`, Ctrl+C |
| `PRINT 2+2` | `CALC 2+2` |
| `LOAD ""`, `RUN` | `RUN <program>` |
| `CAT`, `DIR mdv1_` | `DIR DH0:` |
| izgled QL-a | `SETENV look ice` (Win+L) |

Neo BASIC dolazi sa koracima 258 do 269.

### Ako dolaziš iz GEOS-a (Commodore 64 i 128)

| Tamo | Ovde |
| --- | --- |
| GEOS izgled | GEOS izgled, korak 307 (planirano, još nije u ISO-u) |
| GEOS meni sa dodacima stola | krajnji levi meni svakog programa › Dodaci stola (1067, 1.1) |
| Photo Scrap, Text Scrap, Photo i Text Manager | Isečci i njihovi albumi (218, 1066) |
| geoWrite, geoPaint | Pero, NeoPhoto; tvoji stari fajlovi se otvaraju i pretvaraju (1073, 1.2) |
| geoPublish, geoFile, geoMerge | režim Strana u Peru (1074), sopstvene forme u Kolekciji (1075), spajanje pošte (1068) |
| geoSpell | pravopis u svakom polju za tekst (759) |
| REU RAM disk | `RAD:`, `TEMP:` |
| tvoj C64 Ultimate, Ultimate 64 ili MEGA65 | Ormar › Pošalji na › Commodore (1072, 1.2); Commodore 64 kutija u Arkadi (1071, 1.2) |

**Inspired by, za vlasnike Commodore-a:** GEOS 64 (Berkeley Softworks, Commodore 64, 1986); GEOS 128 (Berkeley Softworks, Commodore 128, 1987); geoWrite i geoPaint (1986); geoPublish (1987); geoFile, geoMerge, geoLabel, geoDex, geoFont (1987. do 1988, za proveru); GeoWorks Ensemble (GeoWorks, PC, 1990); FreeGEOS (bluewaysw, Apache-2.0, od 2016); rekonstruisan kod GEOS 2.0 (Maciej Witkowiak i Michael Steil, 2016); MegaPatch 3 i GDOS64 (Markus Kanet, 2018. i 2026); geos65 (Falk Rehwagen, MEGA65, beta); GeoUltra (Xander Mol, Ultimate 64, 2026); C64 Ultimate (Commodore, 2025); TeensyROM 0.9.1 (2026). Ceo spisak: [GEOS-PROPOSAL.sr.md](GEOS-PROPOSAL.sr.md), odeljak 4.

## Konzole

| Tamo | Ovde |
| --- | --- |
| Home | Win taster |
| Start / Options | Neo meni |
| A / B | Enter / Esc |
| D-pad | strelice |

Arkada dolazi sa koracima 292 do 297, džojpadovi sa korakom 640.

## Retki računari: Atari ST, RISC OS, BeOS i Haiku

| Tamo | Ovde |
| --- | --- |
| Atari: meni Desk | Neo meni (Win) |
| RISC OS: srednji klik (meni) | desni klik (meni) |
| RISC OS: iconbar | Bar |
| BeOS: Deskbar | Bar, Neo meni |
| BeOS: Team Monitor | Domar |
| Haiku: Tracker | `DRAWER <disk:>` |

Inspirisano: Apple-ove strane *Switch* (2002), Ubuntu vodič *Prelazak sa Windows-a* (2000-te), Haiku paket *Welcome* (2010-te).
