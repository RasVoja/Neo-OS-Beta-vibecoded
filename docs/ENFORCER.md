# What Neo's developer tools can learn from Amiga Enforcer and Mungwall

*Adopted proposal, docs only, nothing coded. Written 23 December 2026 after the owner asked: "Developer Tools: What can we learn from Amiga Enforcer?" ([Michael Sinz's Enforcer page](http://www.sinz.org/Michael.Sinz/Enforcer/index.html)). Serbian version: [ENFORCER.sr.md](ENFORCER.sr.md).*

**Step numbers.** Numbers 1102 to 1172 were taken by other proposals while this one waited; main and every open pull request were checked again on 23 December 2026 in the evening. The ideas below are marked E1 to E12 and are **steps 1173 to 1184**, adopted by the owner on 23 December 2026 (*"Ugradi i zatvori"*, then *"Uradi i zatvori"*); Serbian command names are the main names, English ones are aliases and written into [ROADMAP-1.0.md](ROADMAP-1.0.md). Answers A to C below follow the proposal.

## 1. The tools, in short

On the Amiga every program shared one address space and there was no memory protection. A stray pointer could quietly damage another program or the system, and the crash came minutes later, somewhere else. Enforcer and Mungwall made those bugs show up **at once, with a report that names the culprit**, and they were run by developers and ordinary users alike.

| Tool | What it does | How | Author, years | Licence |
| --- | --- | --- | --- | --- |
| **Enforcer** | Catches illegal memory accesses: the lowest page (except reading ExecBase at address 4), writes to ROM, reads and writes to addresses where there is no memory | Uses the CPU's MMU (68020+68851, 68030, 68040, 68060) to mark those pages invalid. A bad read returns 0 (or `$ABADFEED` with `DEADLY`), a bad write is dropped, and the program **keeps running**. Each event is an *Enforcer hit*: program name, PC, fault address, access type (READ-LONG, WRITE-BYTE…), all registers, stack lines, Forbid/Disable state, hunk and offset | First Enforcer by Bryce Nesbitt (Commodore, 1991 doc). **Enforcer V37** is Michael Sinz's rewrite (MKSoft, 1992 to 2001, last V37.73) | V37 source on GitHub since 2022 under **Apache 2.0** (checked: README of `MichaelSinz/AmigaEnforcer`). Before that: free, non-commercial, not public domain (Aminet readme) |
| Options of Enforcer | `QUIET`, `TINY`, `SMALL`, `SHOWPC`, `STACKLINES n`, `AREGCHECK`, `DREGCHECK` (registers that point to bad memory), `DATESTAMP`, `DEADLY`, `VERBOSE`, `LED n` (blinks the power LED on each hit), `STDIO`/`FILE`/`PARALLEL`/serial output, `BUFFERED`, `INTRO "text"` | Output to the serial port by default, so a second machine logs the hits even if the first one dies | Michael Sinz | as above |
| **Mungwall** (also written MungWall) | Catches heap misuse: overruns past the end of a block, writes before it, freeing with the wrong size, freeing twice or freeing address 0, reading memory after it was freed or before it was set | Needs no MMU. Puts **walls** (32 bytes by default, 4 to 64) before and after every allocation, filled with a rolling odd byte; checks the walls on every `FreeMem`. Fills memory with **patterns**: free memory `$ABADCAFE`, new blocks `$DEADF00D`, freed blocks `$DEADBEEF`, address 0 `$C0DEDBAD`. A pattern seen in a register tells you at once what kind of bug it is | Ewout Walraven, from Memmung (Bryce Nesbitt) and Memwall (Randell Jesup); Commodore developer tools, doc of V37.64 dated 1993 | No licence text in the copies we read (Amiga Developer CD); treat as **ideas only, to be checked** |
| Options of Mungwall | `TASK name` (watch only these programs, `!name` to skip them), `WAIT` (freeze the culprit until Ctrl-C), `SNOOP` (log every alloc and free), `PRESIZE`/`POSTSIZE`, `FILLCHAR`, `SHOWSTACK`, `NAMETAG` (tag each block with its owner), `SHOWFAIL`, `SHOWPC`, `SHOWHUNK`, `UPDATE` (change a running Mungwall) | Companion **MungList** lists who owns which block | as above | as above |
| **SegTracker** | Remembers where every program, library and device was loaded, and where the ROM modules are | Patches `LoadSeg`/`UnLoadSeg`; any address can then be turned into *name, hunk, offset*. "A system-global Hunk-o-matic" | Michael Sinz, 1992 to 2001 | Apache 2.0 |
| **FindHit** | Turns *hunk and offset* from a hit into **source file and line** | Reads the `LINE` debug hunk (SAS/C, DICE) | Michael Sinz | Apache 2.0 |
| **LawBreaker** | A small program that **breaks the rules on purpose** (four hits and one Alert) so you can see that Enforcer works and how a report looks; built with debug lines so FindHit can be tried on it | | Michael Sinz | Apache 2.0 |
| **MMU** | Shows (and changes) the MMU tables of a 68040/060, one line per range of pages that are mapped the same | | Michael Sinz, V37.62 | Apache 2.0 |
| **Move4K** | Moves what it can out of the first 4 KB of chip RAM so the whole first 4 KB page can be guarded without slowing the machine | 68040 pages are 4 KB, but only 1 KB is meant to be invalid | Michael Sinz | Apache 2.0 |
| **RebootOff** | Turns Enforcer off cleanly on a keyboard reset | A small reset handler | Michael Sinz | Apache 2.0 |
| Later relatives | **Wipeout** (Olaf Barthel, Amiga, later MorphOS port; pools too, source included, licence to be checked); **AROS**: the `mungwall` boot option in debug builds, `CheckMem`, `LeakWatch`, `set __debug_mem` in the Shell, Snoopy, Sashimi (checked on the AROS debugging page) | | | |

**What the licence means for Neo.** Neo is GPLv3. Apache 2.0 code may be used inside a GPLv3 program (one way only), keeping the copyright and the NOTICE text. In practice the Enforcer source is 68k assembler and SAS/C for one CPU family, so Neo **takes the ideas, the report format and the names of the options, and writes its own Rust code**; the credit goes into each program's *About* and into the *Inspired by* lists. Mungwall's terms are unclear, so only ideas.

## 2. Where Neo stands today (main, 23 December 2026)

| What | State | File |
| --- | --- | --- |
| Programs run in their own address space; kernel memory is not readable from a program | done; the `crash` program checks it (reads kernel memory and must be stopped) | `user/crash`, `fortress/src/process.rs` |
| Kernel stack guard page | done (stack overflow is reported, not a reset) | `fortress/src/arch/x86_64/idt.rs` |
| Kernel heap | first-fit free list, no walls, no patterns | `fortress/src/mem/heap.rs` |
| Grim Reaper / Guru | first slices (steps 490 to 494): reason, PC, Guru number, return addresses; function names from the ELF still to come | `fortress`, Neo DOS `GURU` |
| Report a bug from the system | first part coded (step 813): `BUGREPORT` / `PRIJAVI`, nothing sent alone | `user/neodos/src/bugreport.rs` |
| Tester's desk | first part in Neo DOS (step 691) | Neo DOS `TESTER` |
| SDK, test box, AROS kit | planned (steps 809, 811, 812) | [ROADMAP-1.0.md](ROADMAP-1.0.md) |

The big difference from the Amiga: on Neo a bad pointer **already** stops the program instead of breaking the system (that is what Fortress is for). So the lesson is not "add protection" but the other half of Enforcer: **report it so well that the bug is fixed in minutes**, let the program go on when the user wants, and catch the heap bugs that no MMU sees.

## 3. Ideas for Neo (proposal)

Everything goes into programs Neo already has (Grim Reaper window, Tester's desk, Neo DOS, Help, the SDK, the test box, Domar / the Control panel); no new application. Each idea gets a Start menu or pull-down entry as the rule for new features says.

| # | Step | Idea | Where in Neo | Version | About (pm) | Serbian or Yugoslav angle | Inspired by (source, platform, year, checked?) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E1 | 1173 | **Enforcer mode for programs**: a bad access becomes a *hit* with an Enforcer-style report (program, PC, address, READ/WRITE and size, registers, stack lines). Default stays *stop the program*; for test builds and developers `ENFORCER ON` lets a read return 0 and drops the write, so the program goes on and **all** hits are collected, not only the first. Options with the old names: `QUIET`, `TINY`, `SMALL`, `STACKLINES`, `DATESTAMP`, `DEADLY` | Neo DOS `ČUVAR` (alias `ENFORCER`); Grim Reaper window › *Details*; Settings › For developers | 1.0 | 1.5 | Serbian name **Čuvar** (the guard) and the report in Serbian Latin or Cyrillic with the English one under it | Enforcer V37 (Michael Sinz, Amiga, 1992 to 2001, checked) |
| E2 | 1174 | **Mungwall for the kernel heap**: in debug and test builds the Fortress heap puts walls before and after each block, checks them on free, fills new and freed memory with patterns, and reports wrong-size and double frees. GRUB *Neo (debug)* entry gets `mungwall`; `MUNGWALL INFO` shows the counts | `fortress/src/mem/heap.rs`; GRUB menu; Neo DOS `BEDEM` (alias `MUNGWALL`) | 1.0 | 1.5 | Classic Amiga patterns stay (anyone can search for `$DEADBEEF`), plus one Serbian hex word for freed memory, `$BEDABEDA` ("beda" = misery), explained in Help | Mungwall (Ewout Walraven, Amiga, 1993, checked); AROS `mungwall` boot option (AROS, year to be checked) |
| E3 | 1175 | **LawBreaker for Neo**: the `crash` program grows into **Prekršilac** (English alias LawBreaker): four known hits (null read, kernel read, write to read-only code, heap overrun) and one Guru, with debug lines so E4 can be tried. Becomes a standard item of the REAL-PC-TEST list: "four hits, all named, the desk keeps running" | `user/crash`; Tester's desk › *Test the guard*; Neo DOS `PREKRŠILAC` (alias `LAWBREAKER`) | 1.0 | 0.5 | Name **Prekršilac**; the about box keeps Sinz's joke "4 known hits, will not be fixed" in both languages | LawBreaker (Michael Sinz, Amiga, 1992 to 2001, checked) |
| E4 | 1176 | **SegTracker and FindHit for Neo**: every address in a hit or Guru becomes *program or library + offset + function*, and, when the program has debug lines (DWARF), **file and line**. One shared resolver for Grim Reaper (491), `BUGREPORT` (813) and the SDK | `neo-debug.library` in `LIBS:`; Neo DOS `NAĐI` (alias `FINDHIT`) | 1.0 | 2 | File and line shown with Serbian words ("datoteka, red"); works on paths with č, ć, š, ž, đ | SegTracker, FindHit (Michael Sinz, Amiga, 1992 to 2001, checked); ARDA symbol resolver (Nick Andrews, AROS, 2026, from step 813 row) |
| E5 | 1177 | **Where hits go**: serial port (GRUB serial is there), `RAM:hits.log` and `DH0:` when it can be written, one quiet note on the Bar, and like Enforcer's `LED` option a short blink of the keyboard Caps Lock LED. Same hit at the same place counts once with a counter | Bar; Neo DOS `ENFORCER FILE`/`SERIAL`; BOOTLOG | 1.0 | 0.5 | Bar note in the desk's language; the log header in both languages | Enforcer output options (Amiga, 1992 to 2001, checked) |
| E6 | 1178 | **Hits on the Tester's desk**: a line *Hits this session: 0* and *Heap walls: clean*; `TESTER REPORT` and `BUGREPORT` attach the hit log (after the privacy filter of 813). Zero hits becomes a pass rule in REAL-PC-TEST | Tester's desk (691); REAL-PC-TEST | 1.0 | 0.5 | Serbian testers see the counters in Serbian first; the test list stays in SR and EN | Enforcer hit reports used by beta testers (Amiga, 1990s, to be checked) |
| E7 | 1179 | **Mungwall for programs**: when `neo_rt` gets a heap (and for `LIBS:` libraries), the same walls and patterns per program, switched on only for chosen programs: `MUNGWALL TASK quill` or `!quill`, `WAIT` freezes the culprit for a debugger, `NAMETAG` tags each block with its owner | `neo_rt`; Domar › Programs › *Watch memory*; Neo DOS | 1.1 | 2 | Kid profile never shows these menus; Serbian help page "Kako se lovi greška u memoriji" | Mungwall options (Amiga, 1993, checked); Wipeout (Olaf Barthel, Amiga, year and licence to be checked) |
| E8 | 1180 | **MungList and LeakWatch**: who owns which memory, and a *before and after* view that shows what a program left behind (blocks, files, windows, ports). Feeds the budget per program of step 781 | Domar / Control panel (Win+Shift+Esc) › *Memory*; Neo DOS `MUNGLIST`, `LEAKWATCH` | 1.1 | 1.5 | Same counters for Serbian school labs (743 to 747): the teacher sees which exercise leaks | MungList (Amiga, 1993, checked); LeakWatch and `__debug_mem` (AROS, year to be checked) |
| E9 | 1181 | **MMU map tool**: one line per range of a program's address space (code, stack, heap, devices, shared), read only for users; changes only in developer mode. Joins the System map of step 779 | Domar › System map › *Memory of a program*; Neo DOS `MAPA` (alias `MMU`) | 1.1 | 1 | Map labels in Serbian; a Galaksija-style view of a 64 KB map for the kids' lesson | MMU tool (Michael Sinz, Amiga, V37.62, checked); Sculpt OS component view (Genode, to be checked) |
| E10 | 1182 | **SDK and test box with the guards on**: `neo-sdk run --guard` starts the program in the test box (811) with Enforcer mode and Mungwall for it; `neo-sdk test` runs Rust tests under Miri and the C parts under AddressSanitizer on the developer's PC; CI gets a job that boots QEMU, runs LawBreaker and fails on unexpected hits | SDK (812), test box (811), GitHub CI | 1.2 | 2 | SDK samples and error texts in Serbian and English; a Serbian "first bug hunt" tutorial in the AROS kit | Enforcer + Mungwall developer setup (Amiga Mail I-47, Carolyn Scheppner, year to be checked); Miri (Rust, to be checked); AddressSanitizer (LLVM, 2012, to be checked) |
| E11 | 1183 | **Bug report with the hit inside**: `BUGREPORT` and *Report a bug…* (813) add the last hits with file and line (E4), dedupe them, remove private data and show everything before it goes out; the GitHub task gets a label *memory* and the program's area | Help › Report a bug…; Grim Reaper; Tester's desk | 1.2 | 1 | Report template headings in both languages; Serbian testers can write in Serbian, the report adds an English summary line | Enforcer logs sent to developers (Amiga, 1990s, to be checked); Ubuntu Apport (Linux, 2007, checked in 691 row) |
| E12 | 1184 | **Watchpoints and replay**: *Watch this variable* in the Neo debugger with the x86 debug registers (and ARM watchpoints, untested), so a write to one address becomes a hit with the writer named; later a record-and-replay of one program for bugs that come once in a hundred runs. Linux driver domain gets KASAN in its debug build | Neo debugger (SDK); Domar › For developers | 1.3 | 3 | Lesson for Serbian university courses (operating systems), material offered upstream in Serbian | x86 debug registers (Intel 80386, 1985, to be checked); rr (Mozilla, 2014, to be checked); KASAN (Linux, 2015, to be checked) |
| | | **Total** | | | **17 pm**: 1.0 = 6.5, 1.1 = 4.5, 1.2 = 3, 1.3 = 3 | | |

**What Neo does not take.** Move4K and RebootOff solve problems of the 68040 page size and of the Amiga reset; Neo has neither (no program is ever mapped at address 0, and warm restart 616 starts a fresh kernel). The *return 0 and go on* behaviour (E1) is never the default for ordinary users, only an option for testers and developers.

## 4. A Serbian and Yugoslav angle for the whole topic

| Idea | What |
| --- | --- |
| Serbian names | **Čuvar** (Enforcer), **Bedem** (Mungwall), **Prekršilac** (LawBreaker), **Nađi** (FindHit), **Mapa** (MMU); English names stay as aliases, as with all Neo DOS commands (814) |
| Serbian hex word | `$BEDABEDA` for freed memory next to the Amiga patterns; Help lists all patterns with their meaning in both languages |
| Schools | a short lesson "Lovac na greške" (Bug hunter): run Prekršilac, read the four hits, find the line; fits the school use of 1.1 (743 to 747) and Serbian learning sites such as Petlja (to be checked) |
| Home computer history | Yugoslav home computers (Galaksija, 1983; Lola 8, Orao) had no memory protection at all; the lesson shows why a guard matters, using the E9 map |

## 5. Inspired by (sources)

| Source | Platform | Year | Checked |
| --- | --- | --- | --- |
| Enforcer V37 and its tools (SegTracker, FindHit, LawBreaker, MMU, Move4K, RebootOff), Michael Sinz | Amiga (68020 to 68060) | 1992 to 2001; Apache 2.0 source on GitHub 2022 | checked (sinz.org page, GitHub README, Enforcer.doc) |
| First Enforcer, Bryce Nesbitt | Amiga | 1991 doc | checked (Commodore doc copy) |
| Mungwall, Ewout Walraven (from Memmung and Memwall) | Amiga | 1993 doc, V37.64 | checked (mungwall.doc copy); licence to be checked |
| "Debugging with Enforcer and Mungwall", Carolyn Scheppner, Amiga Mail I-47 | Amiga | year to be checked | checked (text) |
| Wipeout, Olaf Barthel and others | Amiga, MorphOS | to be checked | partly (Aminet readme) |
| AROS mungwall, CheckMem, LeakWatch, `__debug_mem` | AROS | to be checked | checked (AROS debugging page) |
| Miri, AddressSanitizer, KASAN, rr, x86 debug registers | Rust, LLVM, Linux, Mozilla, Intel | see table | to be checked |

## 6. Decisions (23 December 2026)

| # | Question | Decided |
| --- | --- | --- |
| A | Take E1 to E12 into the roadmap as steps 1173 to 1184? | yes, all twelve; the 1.0 part (E1 to E6, 6.5 pm) after the current round |
| B | Serbian names Čuvar / Bedem / Prekršilac, or keep Enforcer / Mungwall only? | both, English as aliases |
| C | `$BEDABEDA` as an extra pattern, or classic Amiga patterns only? | both, classic first |
