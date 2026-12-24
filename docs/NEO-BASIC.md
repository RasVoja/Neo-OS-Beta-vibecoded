# Neo BASIC: the best of SuperBASIC and its Toolkits, NextBASIC, BASIC 65 and Hollywood

**English** · [Srpski](NEO-BASIC.sr.md) · Plan, 29 November 2026; Hollywood ideas, visual coding and mind map to program added 30 November 2026 (sections 9 to 11).

Neo BASIC is NBPOS's first language: it starts in a window, a child can type `PRINT "Hello"` and press Enter, and a grown-up can write a real program in the same window. Its core is SmallBASIC ([APP-NAMES.md](APP-NAMES.md)). This page plans what it takes from the BASICs that users kept improving for decades: Sinclair QL **SuperBASIC** with **Toolkit II** and the community toolkits, **SMSQ/E SBASIC**, the ZX Spectrum Next's **NextBASIC** and the MEGA65's **BASIC 65**. Everything here is **[1.0]**: software only, on ordinary x86_64 and ARM computers.

**The rule** (Vojin, 28 November 2026): no new programs. Every idea on this page makes Neo BASIC (or a program it already talks to) do more. A sprite editor is not a new app: `SPRITE EDIT` opens NeoPhoto's pixel art mode. A freezer is not a new app: it is a key in Neo BASIC and in Arcade.

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

## Where the ideas come from

| Source | Platform, year | Who | Note |
| --- | --- | --- | --- |
| **SuperBASIC** | Sinclair QL, 1984 | Jan Jones, Sinclair Research | Procedures with parameters, named loops, `SELect`, string slicing, keywords you may shorten. Not a Microsoft BASIC |
| **Toolkit II** | Sinclair QL, 1986 on (manual up to V2.13) | Tony Tebby, QJump | About 115 keywords: files, directories, jobs, formatting, errors, editor. Source: the Toolkit II manual (sinclairql.net, DJW library) |
| **SMSQ/E SBASIC** | QL compatibles (Atari ST/QL, QXL, QPC, Q40, Q68), 1990s on | Tony Tebby, later the community (open source) | Every SBASIC program can be its own job; Toolkit II built in; `WHEN ERRor` working properly (details to be checked) |
| **Community toolkits** | Sinclair QL, 1980s to today | DIY Toolkit (Simon Goodwin, QL World), Turbo Toolkit, TinyToolkit, Minerva, DJToolkit, the Math Package | Index of the *SBASIC/SuperBASIC Reference Manual Online* (superbasic-manual.readthedocs.io). Which keyword came from which toolkit is to be checked per keyword |
| **NextBASIC** | ZX Spectrum Next, 2017 on (manual 1st edition 2020) | Garry Lancaster | Grows Sinclair BASIC (Nine Tiles, 1982); not a Microsoft BASIC. Verified in the manual: the editor menu, renumber with references, 32/64/85 columns, the split screen editor, the colour-coded cursor. The rest of the list below is to be checked in chapters 3 on |
| **BASIC 65** | MEGA65, 2020 on | The MEGA65 team, from Commodore 65 BASIC 10 (1991) | Grows Commodore BASIC, which came from **Microsoft** 6502 BASIC (1977). Most structures are already in Commodore 128 BASIC 7.0 (1985). The MEGA65 Book could not be read from here, so the BASIC 65 lines are to be checked |

To the question "did they improve Microsoft BASIC?": the MEGA65 did (Commodore BASIC is a Microsoft BASIC grown by Commodore); the Spectrum Next and the QL did not, they grew Sinclair's own BASICs.

## 1. Structure (the language)

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B1 | **`DEFine PROCedure name(a, b)` ... `END DEFine`** | A named procedure with parameters, called by its name like a built-in command: `draw_house 10, 20`. `DEFine FuNction area(w, h)` returns a value with `RETurn`. Short forms `DEF PROC`, `DEFPROC ... ENDPROC` and `PROC name` are accepted too, so listings from any of the three machines run | SuperBASIC (Sinclair QL, 1984); NextBASIC `DEFPROC`/`ENDPROC` (ZX Spectrum Next, details to be checked); BBC BASIC `DEF PROC` (Acorn, 1981) | QBasic `SUB` (1991) |
| B2 | **`LOCal`** | Variables and arrays that live only inside a procedure | SuperBASIC `LOCal` (1984); NextBASIC `LOCAL` (to be checked) | BBC BASIC `LOCAL` |
| B3 | **Parameters by reference and by value** | A parameter that is a variable is changed by the procedure; `(x)` in brackets passes only its value. `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` tell the procedure what it was given (number, string, array, name) | SuperBASIC (1984); Toolkit II `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` (QJump, 1986 on) | Pascal `var` parameters |
| B4 | **Named loops: `REPeat name` ... `END REPeat name`, `EXIT name`, `NEXT name`** | A loop has a name, so `EXIT outer` leaves the right loop and `NEXT outer` starts its next turn, even from deep inside. `FOR` loops may have a code block after `NEXT` that runs only when the loop ends normally (the SuperBASIC epilogue) | SuperBASIC `REPeat`/`EXIT`/`NEXT` and loop epilogues (1984) | Ada and Rust loop labels |
| B5 | **`DO` ... `LOOP WHILE` / `LOOP UNTIL`, `REPEAT` ... `UNTIL`, `WHILE` ... `WEND`, `EXIT`** | The loops people know from other BASICs, as synonyms of B4, so a listing from a Commodore or a Spectrum Next runs as it is | Commodore BASIC 7.0 `DO`/`LOOP`/`EXIT` (C128, 1985), kept in BASIC 65 (MEGA65, 2020, to be checked); NextBASIC `REPEAT`/`WHILE`/`REPEAT UNTIL` (to be checked) | QBasic `DO`/`LOOP` (1991) |
| B6 | **`FOR` with a list and ranges** | `FOR i = 1 TO 5, 10, 20 TO 30 STEP 2`: one loop over several ranges and single values | SuperBASIC `FOR` with ranges (1984) | Python `for x in [...]` |
| B7 | **`SELect ON x` ... `= 1 TO 9` ... `= REMAINDER` ... `END SELect`** | Choose by value or by range, with `REMAINDER` for "anything else"; also on strings | SuperBASIC `SELect ON` (1984) | QBasic `SELECT CASE` (1991) |
| B8 | **`IF` ... `ELSE` ... `END IF` on many lines; `BEGIN` ... `BEND` blocks** | Long `IF` blocks; `BEGIN`/`BEND` keeps a group of lines together after a one-line `IF ... THEN` | SuperBASIC `END IF` (1984); Commodore BASIC 7.0 `BEGIN`/`BEND` (1985), in BASIC 65 (to be checked) | |
| B9 | **Slicing with `TO`** | `name$(1 TO 3)`, `name$(5 TO)`, `a(2 TO 4)`: part of a string or of an array, also on the left of `=`. `LEFT$`, `MID$`, `RIGHT$` stay for old listings | SuperBASIC string and array slicing (1984), after Sinclair ZX81/Spectrum BASIC (1981, 1982) | Python slices |
| B10 | **Keywords you may shorten, shown in capitals** | `DEFine PROCedure` may be typed `def proc`; the listing always shows the long word with the short part in capitals, so a child sees which letters are enough. The same in Serbian keywords (`DEFiniši PROCeduru`), from the language pack | SuperBASIC keyword display (1984) | AmigaDOS templates; Vim abbreviations |
| B11 | **Integer variables and fast integer sums** | `count%` is a whole number; `%` before an expression (`%a+b*2`) asks for integer-only, fast arithmetic. Integer `FOR` loops | SuperBASIC `%` integers (1984); NextBASIC integer expressions `%` (verified: 26 integer variables in the Next manual); SMSQ/E integer `FOR` (to be checked) | |
| B12 | **Long names, Unicode names** | Names of any length, in any language: `brojač`, `površina_kuće` | SuperBASIC long names (1984); SMSQ/E (to be checked) | Modern languages |
| B13 | **Labels instead of line numbers** | Line numbers are optional. `GO TO`, `GO SUB` and `RESTORE` take a label (`@start`) or a number, so old listings still run | NextBASIC line labels (to be checked); SuperBASIC procedures replaced most `GO SUB` (1984) | BBC BASIC V (Acorn Archimedes, 1987) |

## 2. Errors

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B14 | **`WHEN ERRor` ... `END WHEN`** | A block that runs when an error happens anywhere below it; it can read the error and then `RETRY` the line, `CONTINUE` after it, or stop with a message | SuperBASIC `WHEN ERRor` (designed in 1984, working from Minerva and SMSQ/E; details to be checked) | `try`/`catch` |
| B15 | **`ERNUM`, `ERLIN`, `REPORT`, `RETRY`, `CONTINUE`** | The error's number and line; `REPORT` prints it in words in the user's language; `RETRY` and `CONTINUE` take a line or a label | Toolkit II error handling (QJump, 1986 on) | |
| B16 | **`ERR_NF`, `ERR_EX`, `ERR_DF` ...** | Yes/no functions for each kind of error ("not found", "already exists", "drive full"), so code reads like words: `IF ERR_NF THEN PRINT "No such file"` | Toolkit II `ERR_xx` functions (QJump, 1986 on; `ERR_DF` verified, the others to be checked) | |
| B17 | **`TRAP @label` / `RESUME`, `ON ERROR GO TO`** | The Commodore and Microsoft way, for old listings: jump to a label on error, then `RESUME` or `RESUME NEXT` | Commodore BASIC 7.0 `TRAP`/`RESUME` (1985), in BASIC 65 (to be checked); Microsoft BASIC `ON ERROR GOTO` (1980s); NextBASIC `ON ERROR` (to be checked) | |
| B18 | **`HELP` after an error** | After an error, `HELP` shows the line with the wrong part marked, says what went wrong in plain words and offers Dijana's tip | Commodore BASIC 7.0 `HELP` (1985), in BASIC 65 (to be checked); NextBASIC red error marker in the cursor (verified) | Elm and Rust compiler messages |

## 3. Files and channels

Neo BASIC talks to files through numbered **channels**, as SuperBASIC did. Paths are Neo DOS paths with logical names (`WORK:Letters/`), so Neo BASIC and Neo DOS see the same disks ([NEO-DOS.md](NEO-DOS.md)).

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B19 | **`OPEN_IN`, `OPEN_NEW`, `OPEN_OVER`, `OPEN_DIR`, `OPEN`, `CLOSE`** | Open a file to read, a new file (error if it exists), a file to overwrite, a folder to list, or read and write; `CLOSE` with no channel closes them all | SuperBASIC `OPEN` (1984); Toolkit II `OPEN_IN`, `OPEN_NEW`, `OPEN_OVER`, `OPEN_DIR` (QJump, 1986 on) | |
| B20 | **`FOPEN`, `FOP_IN`, `FOP_NEW`, `FOP_OVER`, `FOP_DIR`** | The same opens as functions: they return a channel, or a negative error code instead of stopping the program. `FTEST` checks a file without opening it | Toolkit II (QJump, 1986 on) | C `fopen` returning NULL |
| B21 | **`FLEN`, `FTYP`, `FDAT`, `FXTRA`, `FNAME$`, `FUPDT`, `FBKDT`** | Facts about a file: length, type, extra data, name, last change, last backup. In Neo they also read Datatypes (what the file is) | Toolkit II file information (QJump, 1986 on); `FBKDT` from later toolkits (to be checked) | |
| B22 | **`BGET`, `BPUT`, `GET`, `PUT`, `FPOS`, `TRUNCATE`, `FLUSH`** | Direct access: read or write bytes or values at a position, ask the position, cut the file, write the buffers now | Toolkit II direct access (QJump, 1986 on) | |
| B23 | **`DATA_USE`, `PROG_USE`, `DEST_USE`, `DLIST`, `DDOWN`, `DUP`, `DNEXT`** | Default folders for data, programs and copies, and moving up and down the tree. In Neo they are a thin face of Neo DOS `CD` and `ASSIGN` | Toolkit II directory defaults (QJump, 1986 on) | Neo DOS `ASSIGN` ([NEO-DOS.md](NEO-DOS.md), D1) |
| B24 | **`WDIR`, `WSTAT`, `WCOPY`, `WDEL`, `WREN`** | Wildcard file care that asks for each file: "Copy Letter1.txt? Yes, No, All, Quit". Patterns are Neo DOS `#?` patterns | Toolkit II wildcard commands (QJump, 1986 on) | Neo DOS `#?` ([NEO-DOS.md](NEO-DOS.md), D3) |
| B25 | **`COPY`, `COPY_O`, `COPY_N`, `COPY_H`, `DELETE`, `RENAME`, `SPL`, `SPLF`** | Copy (ask, overwrite, without header, with header), delete, rename, print in the background | Toolkit II (QJump, 1986 on) | |
| B26 | **`CHANNELS`** | Lists every open channel: number, what it points to, position | `CHANNELS` from a QL toolkit (index of the SuperBASIC manual; which toolkit is to be checked) | `lsof` |
| B27 | **`FSERVE`, `NFS_USE`** | Share this computer's files with another NBPOS computer, and give a network disk a short name. In Neo this goes through the Neo network disk and Lock | Toolkit II network file server (QJump, 1986 on) | Neo network disk ([ADVANCED.md](ADVANCED.md)) |

## 4. Text, numbers and formatting

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B28 | **`PRINT_USING`** | Fixed-format output: `PRINT_USING "Total: ####.## din", sum` | Toolkit II `PRINT_USING` (QJump, 1986 on) | Microsoft BASIC `PRINT USING` (1970s) |
| B29 | **`FDEC$`, `IDEC$`, `CDEC$`, `FEXP$`** | A number as text with a fixed number of decimals, scaled, with thousands separators (by the user's language: `1.234,50` in Serbian), or in exponent form | Toolkit II format functions (QJump, 1986 on) | |
| B30 | **`HEX$`, `BIN$`, `HEX`, `BIN`** | Numbers to hexadecimal or binary text and back | Toolkit II (QJump, 1986 on) | |
| B31 | **`INSTR`** | Finds text in text: `IF "ana" INSTR name$ THEN ...` (SuperBASIC writes it as an operator), and `INSTR(text$, part$)` as a function for other listings. `INSTR_CASE` ignores capital letters | SuperBASIC `INSTR` operator (1984); `INSTR_CASE` from a toolkit (to be checked) | |
| B32 | **`FILL$`** | `FILL$("-", 40)`: a string of one piece repeated | SuperBASIC `FILL$` (1984) | |
| B33 | **`UPPER$`, `LOWER$`, `TRIM$`, `PAD$`** | Capitals and small letters (correct for Serbian Latin and Cyrillic, including `Lj` and `Dž`), trim spaces, pad to a width. `LOWER$` and `UPPER$` follow toolkit names (to be checked); `PAD$` and `TRIM$` are Neo's own | QL toolkits `LOWER$`, `UPPER$` (index of the SuperBASIC manual, to be checked) | |
| B34 | **`DATE$`, `DAY$`, `CLOCK`, `ALARM`** | Date and day in words in the user's language; `CLOCK` puts a small clock in a window; `ALARM 7,30` rings at 7:30 | SuperBASIC `DATE$`, `DAY$` (1984); Toolkit II `CLOCK`, `ALARM` (QJump, 1986 on) | |

## 5. Programs as tasks

A running Neo BASIC program is a **task** like any other, seen in Caretaker and in Neo DOS `TASKS` ([TASKS.md](TASKS.md)).

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B35 | **Every program its own task** | Two Neo BASIC programs run at once, each in its own window and its own interpreter; one crashing does not stop the other | SMSQ/E SBASIC: each SBASIC program a job of its own (1990s, details to be checked) | |
| B36 | **`EX`, `EW`, `ET`** | Start another program and go on (`EX`), start it and wait (`EW`), or start it paused for the debugger (`ET`); with channels as its input and output | Toolkit II `EX`, `EW`, `ET` (QJump, 1986 on) | Unix `&`, `wait` |
| B37 | **`JOBS`, `RJOB`, `SPJOB`, `AJOB`; `JOB$`, `PJOB`, `OJOB`, `NXJOB`** | List tasks, remove one, set its priority, wake it; and functions for a task's name, priority, owner and the next in the tree. The same rules as Caretaker: you can only touch your own tasks | Toolkit II job control (QJump, 1986 on) | Caretaker, Neo DOS `CHANGETASKPRI` ([NEO-DOS.md](NEO-DOS.md)) |
| B38 | **`EXTRAS`, `TK2_EXT`** | `EXTRAS` lists every command and function Neo BASIC knows, with its extension pack; `TK2_EXT` brings back the Toolkit II meaning of a word that another pack changed | Toolkit II `EXTRAS`, `TK2_EXT` (QJump, 1986 on) | |
| B39 | **Extension packs** | New commands come in packs from Treasury (a graphics pack, a sound pack, a QL compatibility pack), signed and in a sandbox, never raw machine code. This is where `LRESPR` of the QL ends up, in a safe form | Toolkit II `LRESPR` and the QL's many toolkits (1980s on) | Python packages |
| B40 | **`FREE_MEM`; `BUFFER`** | How much memory the program may still use; `BUFFER` is a safe block of bytes for `BGET`/`BPUT`. No `PEEK`/`POKE` into the system: the Toolkit II `ALCHP`/`RECHP` ideas become `BUFFER` | Toolkit II `FREE_MEM`, `ALCHP`, `RECHP` (QJump, 1986 on) | |

## 6. Matrices

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B41 | **`MATADD`, `MATSUB`, `MATMULT`, `MATTRN`, `MATINV`, `MATIDN`, `MATSUM`, `MATMAX`, `MATMIN`, `MATMEAN`, `MATSEQ`, `MATRND`** | Whole-array arithmetic: add, subtract, multiply, transpose, invert, identity, sum, largest, smallest, mean, a sequence, random fill. Good for school maths (Neo School) and for games | The QL Math Package (keyword names from the SuperBASIC manual's index, which also lists `MATPROD`, `MATPLOT`, `MATREAD`, `MATINPUT`, `MATEQU`, `MATCOUNT`, `MATDEV`; the package's author and year are to be checked) | Dartmouth BASIC `MAT` (1964), NumPy |

## 7. Pictures and sound (for children first)

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B42 | **`SPRITE`, `MOVSPR`, `SPRITE EDIT`** | Show a small picture that moves by itself (`MOVSPR 1, 90#2`: direction 90, speed 2) and tells you when it touches another. `SPRITE EDIT 1` opens **NeoPhoto's pixel art mode** ([MORE-IN-EACH.md](MORE-IN-EACH.md), E3) on that sprite, no separate editor | Commodore BASIC 7.0 `SPRITE`, `MOVSPR`, `SPRDEF` sprite editor (C128, 1985), in BASIC 65 (to be checked); NextBASIC `SPRITE` (to be checked) | Scratch (2007) |
| B43 | **`LAYER`, `TILE`, `PALETTE`** | Draw on layers (background, tiles, sprites, text), make a level from tiles, change colours of a palette for colour cycling | NextBASIC `LAYER`, `TILE`, `PALETTE` (ZX Spectrum Next, to be checked) | PICO-8 (2015) |
| B44 | **`PAPER`, `INK`, `STRIP`, `BORDER`, `WINDOW`, `CSIZE`, `CURSEN`, `CURDIS`, `CHAR_USE`, `CHAR_INC`** | QL screen words: paper (background), ink (text), strip (behind one line), border of the window; window size; character size; cursor on and off; another font and character spacing. Colours can be the QL eight or any colour. In the **ICE Look** theme ([THEMES.md](THEMES.md)) the output window looks like a QL window | SuperBASIC `PAPER`, `INK`, `STRIP`, `BORDER`, `WINDOW`, `CSIZE` (1984); Toolkit II `CURSEN`, `CURDIS`, `CHAR_USE`, `CHAR_INC` (QJump, 1986 on) | Spectrum `PAPER`, `INK`, `BORDER` (1982) |
| B45 | **`LINE`, `CIRCLE`, `ELLIPSE`, `ARC`, `FILL`, `BOX`, `PAINT`, `SCALE`, `TURN`, `MOVE`, `PENUP`, `PENDOWN`** | Drawing with your own scale, and turtle graphics (`TURN`, `MOVE`) for the youngest | SuperBASIC graphics and turtle commands (1984); Commodore BASIC 7.0 `BOX`, `PAINT` (1985) | Logo (1967) |
| B46 | **`PLAY`, `SOUND`, `ENVELOPE`, `TEMPO`, `VOL`, `FILTER`** | Play a tune written as notes (`PLAY "O4 C D E F G"`), make a sound, shape it; it uses **Gramophone's** Production synthesizer ([MORE-IN-EACH.md](MORE-IN-EACH.md), E4), not a sound engine of its own | Commodore BASIC 7.0 `PLAY`, `ENVELOPE`, `TEMPO`, `VOL`, `FILTER` (1985), in BASIC 65 (to be checked); SuperBASIC `BEEP` (1984); NextBASIC `PLAY` on AY chips (to be checked) | |

## 8. The editor

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| B47 | **`ED`: a full-screen editor in a window** | Move around the program with the arrows, change any line, the listing scrolls; a line changes when you leave it | Toolkit II `ED` (QJump, 1986 on) | |
| B48 | **Split editor and column widths** | The program in the lower half, the output in the upper half undisturbed; 40, 64 or 85 columns with one key | NextBASIC Edit menu: *Screen* split and 32/64/85 columns (ZX Spectrum Next, verified in the manual) | |
| B49 | **`RENUM` that fixes every reference** | Renumber in steps of 10 (or your own) and change every `GO TO`, `GO SUB`, `RESTORE`, `RUN` and `LIST` that pointed at the old numbers | NextBASIC renumber (verified in the manual); Commodore BASIC 7.0 `RENUMBER` (1985); SuperBASIC `RENUM` (1984) | |
| B50 | **`AUTO`, `FIND`, `CHANGE`, `DELETE` lines** | Automatic line numbers while typing; find a word in the program; change it everywhere (it shows each one first); delete a range of lines | Commodore BASIC 7.0 `AUTO`, `DELETE` (1985); BASIC 65 `FIND`, `CHANGE` (MEGA65, to be checked) | |
| B51 | **A cursor that shows the mode** | The cursor's colour shows the mode (typing, keyword, command line) and turns red on the spot of an error | NextBASIC colour-coded cursor and red error marker (verified in the manual) | |
| B52 | **`ALTKEY`; Alt+Enter** | `ALTKEY "p", "PRINT "` puts a whole word on Alt+P; Alt+Enter brings back the last line typed | Toolkit II `ALTKEY` and Alt+Enter (QJump, 1986 on) | Neo DOS `!!` |
| B53 | **`DO file`, `LOAD`, `LRUN`, `MERGE`, `MRUN`, `SAVE_O`** | Run commands from a file; load, load and run, merge into the program, merge and run, save over an old file | Toolkit II (QJump, 1986 on) | |
| B54 | **The freeze key** | Neo + Pause stops a running program and opens a small panel: every variable with its value (change it if you like), the line it stopped on, *Continue*, *Step*, *Save a snapshot*. A snapshot opens later exactly where it stopped | MEGA65 Freezer (2020, to be checked); ZX Spectrum Next NMI menu, a Multiface replacement (verified in the manual); Multiface (Romantic Robot, 1986) and Action Replay (Datel, C64, 1986) | Debuggers in IDEs |
| B55 | **Opens old listings** | `LOAD` reads plain-text listings of SuperBASIC, NextBASIC, Commodore BASIC (`.bas`, `.txt`) and SmallBASIC; what it cannot run, it marks in the listing with a reason | Neo's own; Toolkit II `MERGE` (1986 on) | |
| B56 | **Neo DOS inside Neo BASIC** | A line starting with a dot is a Neo DOS command: `.DIR WORK:`, `.COPY a TO b`. Output goes to the current window | NextBASIC dot commands (`.keyhelp` verified in the manual, others to be checked); esxDOS dot commands (2010s) | |

## 9. Ideas from Hollywood: a modern, multimedia Neo BASIC

Added 30 November 2026. **Hollywood** is the multimedia programming language for the Amiga family by Andreas Falkenhahn (Airsoft Softwair): version 1.0 in November 2002 on the 68000 Amiga, MorphOS a month later, a Lua-based virtual machine from version 2.0 (January 2006), and today one source compiles to AmigaOS 3 and 4, AROS, MorphOS, Windows, macOS, Linux (also ARM) and Android. Its stated aim is "to make software creation as easy as possible". We take its **philosophy**, not its code (Hollywood is proprietary): a few strong ideas that make Neo BASIC a language a child starts with and a grown-up ships a real program in.

Sources: Hollywood's own pages (hollywood-mal.com: *Introduction*, *Features*, Designer *History*) and Wikipedia's *Hollywood (programming language)*, read 30 November 2026. Command names marked "to be checked" come from memory of the Hollywood manual and must be checked against it.

**What Hollywood teaches, in one line each:**

1. *Everything you show is an object you can name*: a picture, a sound, a layer, a button.
2. *The screen redraws itself*: you move an object, the system repaints what was behind it.
3. *A program waits for events* instead of spinning in a loop, so it uses almost no processor.
4. *Ship one file*: pictures, sounds and fonts go inside the program.
5. *One source, many computers*, and *a program can never crash the system*.

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| H1 | **Objects with a number or a name: `LOAD PICTURE 1, "ras.png"`, `p = LOAD PICTURE("ras.png")`** | Pictures, sounds, music, fonts, videos, layers and buttons are objects. Give a number (old style) or let Neo BASIC give one back. `FREE PICTURE 1` frees it; at the end of a program everything is freed by itself | Hollywood object IDs for brushes, sounds and layers, with an automatic ID when none is given (Amiga, 2002 on; names to be checked) | AMOS banks (Amiga, 1990) |
| H2 | **Layers that redraw themselves: `LAYERS ON`** | Every `SHOW`, `TEXT` or `SPRITE` becomes a layer; `MOVE LAYER 3 TO 200, 80`, `HIDE LAYER 3`, `LAYER 3 ON TOP`. No manual erasing of the background | Hollywood's layer-based graphics engine (Amiga, 2002 on) | Flash display list (1996) |
| H3 | **Transitions in one word: `SHOW 2 WITH "crossfade"`** | Pictures, layers and text appear and leave with an effect: crossfade, wipe, zoom, pixelate, roll; speed in seconds. The same effects as the Neo desk's and the slide show in Album | Hollywood's 150+ transition effects for graphics and text (Amiga, 2002 on) | Scala (Amiga, 1988) |
| H4 | **Events instead of busy loops: `ON CLICK`, `ON KEY`, `EVERY`, `AFTER`, `WAIT EVENTS`** | `ON CLICK button 1 DO shoot`, `ON KEY "space" DO reload`, `EVERY 20 MS DO move_goats`, `AFTER 3 S DO mango_falls`; the program ends its setup with `WAIT EVENTS` and sleeps until something happens. Old `DO ... LOOP` games still run | Hollywood's event-based model with event handlers and intervals, "guarantees moderate CPU usage" (Amiga, 2002 on; handler names to be checked) | Visual Basic events (1991); JavaScript `setInterval` (1995) |
| H5 | **Buttons from any area: `BUTTON 1 AT x, y, w, h`** | A rectangle or a layer becomes clickable with hover and press; perfect for games and kiosks without learning a GUI toolkit | Hollywood buttons from screen areas (Amiga; name to be checked) | HyperCard buttons (Mac, 1987) |
| H6 | **Tables and functions as values** | `goat = {x: 10, y: 40, speed: 2}`, `goats[3].x`, `FOR EACH g IN goats`; a function can be passed to `ON CLICK` or kept in a table; `MODULE` and `USE` share code between programs. `DIM` stays for old listings | Lua tables and first-class functions (PUC-Rio, Brazil, 1993), which Hollywood 2.0 built on (2006) | Python dicts (1991) |
| H7 | **Everything in one file: `USE "ras.png" AS PICTURE 1`** | Lines at the top name the pictures, sounds and fonts the program needs; `MAKE APP` packs them into one Neo app bundle that is copied with one drag ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md), RISC OS `!Run`) | Hollywood preprocessor commands that embed data files and fonts into one executable (Amiga, 2002 on; `@BRUSH`, `@DISPLAY` to be checked) | |
| H8 | **One source, every NBPOS computer, and outside** | `MAKE APP` builds for NBPOS on x86_64 and ARM; `MAKE APP FOR "linux"`, `"windows"`, `"web"` (WebAssembly) for friends who do not have NBPOS yet. A small free **Neo BASIC Player** runs `.nbas` applets anywhere | Hollywood's cross-compiling from one script to more than ten systems, and `.hwa` applets for the Hollywood Player (Amiga, 2002 on; Player for Android and iOS later) | |
| H9 | **A program can never crash the system** | Every Neo BASIC program runs in its own sandbox with the Lock rules of the permission card; a wrong line stops the program with a message in plain words, never the desk | Hollywood's sandboxed scripts: "programs can never crash" (Amiga, 2002 on) | Neo permission card ([MODERN-OS.md](MODERN-OS.md)) |
| H10 | **Windows and forms from a small file: `WINDOW FROM "form.xml"`** | A form with buttons, lists and fields is described in a short XML or Neo Kit file and drawn with real Neo Kit controls, so a Neo BASIC tool looks like any other Neo program and follows the theme | RapaGUI, Hollywood's plugin for native GUIs described in XML (Windows, macOS, Linux, AmigaOS; year to be checked) | MUI (Amiga, 1993); Glade (Linux, 1998) |
| H11 | **Smooth pictures: `DOUBLE BUFFER`, `FLIP`, vector shapes and SVG** | Drawing goes to a hidden picture and appears at once, with the graphics card's help; `LOAD PICTURE` reads SVG and keeps it sharp at any size; vector fonts | Hollywood hardware double-buffered displays and SVG, Bézier and vector fonts (5.0, 2012) | |
| H12 | **Video and animation as objects: `PLAY VIDEO 1 IN LAYER 2`, `RECORD "game.mp4"`** | A video or an animation plays inside a layer like a picture; a program can record what it draws to a video file (NeoFilm opens it) | Hollywood animation, video playback and export to video (5.0, 2012) | |
| H13 | **Packs that teach Neo BASIC new formats** | An extension pack ([B39](#5-programs-as-tasks)) can also bring a picture, sound or video format, but in Neo most formats are already there through Datatypes, so the language does not need its own decoders | Hollywood plugin system that adds file formats, display and sound drivers, with a public SDK (Amiga, 2002 on) | Amiga Datatypes (1992) |
| H14 | **Run, stop and build from the window** | One key runs the program, one stops it, one makes the app; errors jump to the line (B18) | Hollywood IDE on Windows (4.5, 2010) | |

**An example in the new style** (a shooter like the owner's *Irie Garden*, an adult game that stays out of the Kids' room):

```
USE "garden.png" AS PICTURE 1
USE "goat.png"   AS PICTURE 2
LAYERS ON
SHOW 1 WITH "crossfade"
goats = {}
EVERY 20 MS DO move_goats
ON CLICK DO shoot
ON KEY "space" DO reload
WAIT EVENTS

DEFine PROCedure shoot
  IF stones > 0 THEN stones = stones - 1 : hit_test MOUSE.X, MOUSE.Y
END DEFine
```

## 10. Visual coding: blocks, a flow and a stage

Yes, Neo BASIC can be coded visually. The rule is **one program, several faces**: blocks, the flow and the stage are other views of the same Neo BASIC text, never a separate language. Switch with one key (Neo + V); what you build in blocks you can read as text, and the other way round. It is not a new program: these are modes of the Neo BASIC window.

| # | In Neo BASIC | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| V1 | **Blocks view** | Commands are coloured blocks that snap together (`ON CLICK`, `REPeat`, `IF`); a block cannot be put where it does not fit, so there are no syntax errors. Words in the child's language, Serbian Latin and Cyrillic too | Scratch (MIT Media Lab, 2007); Blockly (Google, 2012) | MakeCode (Microsoft, 2016) |
| V2 | **Flow view** | The program as a flowchart: icons for *show*, *wait*, *ask*, *choose*, joined by arrows, read from top to bottom. Good for presentations, lessons and kiosks | AmigaVision, flowchart authoring (Commodore, Amiga, 1990); DRAKON visual language (Buran space programme, USSR, 1986) | Hollywood Designer (2004) |
| V3 | **Stage view** | Drag pictures, text and buttons onto a stage, set a transition for each, add pages; Neo BASIC writes the code, and you can add your own lines that the stage keeps | Hollywood Designer: slide-based WYSIWYG presentations that make Hollywood scripts, with your own code inside (Amiga, April 2004); CanDo (Inovatronics, Amiga, 1989) | HyperCard (Mac, 1987) |
| V4 | **Event sheet** | A table of *When this happens → do that* rows ("When a goat touches a plant → plant loses 1, play sound 3"); good for games without a single loop | Klik & Play event editor (Europress and Clickteam, 1994) | Construct (Scirra, 2007) |
| V5 | **Paths for moving things: `PATH 1 DRAW`, `SPRITE 2 FOLLOW PATH 1`** | Draw a path with the mouse on the stage; a sprite or layer follows it, with speed and loops, without code for each step | AMAL, the animation language of AMOS (Europress, Amiga, 1990) | |
| V6 | **Live values on the picture** | While the program runs, each block or flow icon shows how many times it ran and the values it is using; the freeze key (B54) stops on a block | Scratch's live run (2007); MEGA65 Freezer idea (B54) | |

**Lessons from Blueprints (proposal, 23 December 2026):** typed pins and wires, a live debugger on the graph, context search for nodes, collapse to procedure or macro, events and interfaces, and a clean split between Rust libraries and Neo BASIC, proposed as steps 1131 to 1142 in [BLUEPRINTS-LESSONS.md](BLUEPRINTS-LESSONS.md).

## 11. From a DreamCatcher mind map to a program, and back

Yes, and easily, because a DreamCatcher board is already a plain text file of nodes and links ([DREAMCATCHER.md](DREAMCATCHER.md)). **Make a program from this map** in DreamCatcher's menu (and `FROM MAP "Ideas/Game"` in Neo BASIC) turns the board into a Neo BASIC skeleton by simple, visible rules:

| # | On the map | In Neo BASIC | Inspired by (platform, year) |
| --- | --- | --- | --- |
| M1 | The central node | The program's name and its first `REMark` with the node's note | FreeMind outlines (2000); outlining in ThinkTank (Living Videotext, 1984) |
| M2 | A child node | A procedure `DEFine PROCedure name ... END DEFine`, with the node's note as comments and `TODO` inside; children of children become calls in that procedure, in their order on the map | Leo, outlines as programs (Edward K. Ream, about 1996, to be checked); literate programming (Donald Knuth, 1984) |
| M3 | Node kinds: *When*, *Ask*, *Show*, *Repeat*, *Choose* (a small icon on the node) | `ON ...` event, `INPUT`, `SHOW`, `REPeat`, `SELect ON`; a picture or sound attached to a node becomes a `USE` line (H7) | DRAKON icons that become code (USSR, 1986) |
| M4 | A workflow board with steps ("Start › Play › Game over") | A small state machine: `STATE start`, `STATE play`, `GO STATE over`, each a procedure | Statecharts (David Harel, 1987) |
| M5 | Links between nodes ("needs", "next") | "needs" becomes the order of `USE` and `MODULE` lines, "next" the order of calls | DreamCatcher's own link words |
| M6 | **Back to the map** | Neo BASIC shows any program as a map: procedures as nodes, calls as links, events as *When* nodes. Changes on either side are matched by small markers in comments, and lines you wrote by hand are never overwritten | Code maps in IDEs (Visual Studio, 2010s); Neo's own round trip |

In the **Kids' room** the same rule works with picture nodes and the blocks view (V1): a child draws a map of a story ("cat › jumps › finds fish") and gets blocks that play it.

Nothing here needs Neo hardware: all of sections 9 to 11 is **[1.0]**.

## What other programs gain (not new programs)

| # | Program | What it gains | Inspired by (platform, year) |
| --- | --- | --- | --- |
| N1 | **Arcade: freeze any game** | The freeze key (B54) works in Arcade too: snapshot, swap the disk image, change the machine's settings, cheat by changing a value, thumbnails of saved snapshots | MEGA65 Freezer (2020, to be checked); Multiface (1986), Action Replay (1986); ZX Spectrum Next NMI menu (verified) |
| N2 | **Arcade: machine personalities** | Arcade remembers the "personality" of each machine (48K, 128K, +3, Timex; C64, C128; QL with Toolkit II or Minerva) and offers them in one list | ZX Spectrum Next personalities chosen by holding Space at start (verified in the manual) |
| N3 | **Neo School: a BASIC course with Neo BASIC** | Lessons that open Neo BASIC in the split editor (B48), with Dijana's tips after errors (B18) | ZX Spectrum Next manual's chapters written as exercises (verified, 2020); the QL *Beginner's Guide* (Sinclair, 1984) |
| N4 | **Help: the hidden key list** | `HELP KEYS` in Neo BASIC and on the Bar shows every shortcut on a picture of the keyboard | ZX Spectrum Next on-screen keyboard help and `.keyhelp` (verified in the manual) |

## Demo and video

Planned: one HTML demo *Neo BASIC* (`docs/html/en/demo/neo-basic.html` and `docs/html/sr/demo/neo-bejzik.html`) with a short program in the split editor, a named loop, `WHEN ERRor`, a sprite and a tune, drawn in the **ICE Look** theme, and a one-minute video from it (SR and EN). They will be made when step 258 is coded, so they show the real thing.

## Coding steps and estimate

**All of Neo BASIC is in version 1.0** (the owner, 18 December 2026: *"Move the full BASIC into 1.0"*): steps 258 to 266, 268, 269, 510 to 518 below, and also 815 (bilingual keywords), 865 (`neo-basic.library`) and 866 (catalogs and the window editor in the Neo BASIC IDE). Step numbers stay. Intelligent Crunch used 510 to 514 too; since 23 December 2026 its steps are 1054 to 1058 ([CRUNCH.md](CRUNCH.md)), so 510 to 518 belong to Neo BASIC alone. Sums: [ROADMAP-1.0.md](ROADMAP-1.0.md), *How big are 1.1 and 1.2*.

**Rule for 1.1 and 1.2: everything is reachable from Neo DOS, the GUI and Neo BASIC** (the owner, 18 December 2026). Neo BASIC and Neo DOS grow with new OS capabilities: every new capability gets a GUI entry, a Neo DOS command and a Neo BASIC statement or function, within the step that brings it, with no separate steps.

After step 257 ([MORE-IN-EACH.md](MORE-IN-EACH.md)):

| Step | Work |
| --- | --- |
| 258 | Language: `DEFine PROCedure`/`FuNction`, `LOCal`, reference parameters and `PAR...` functions, named loops with `EXIT`/`NEXT`, `FOR` ranges, `SELect ON`, slicing with `TO`, short keywords in capitals, integers and `%`, labels; synonyms from NextBASIC and BASIC 65 (B1 to B13) **First part coded (18 December 2026): block `IF`/`ELSE`/`END IF` and one-line `IF ... ELSE`, `WHILE`/`WEND`, `REPEAT`/`UNTIL`, `REPEAT name`/`END REPEAT name`, `DO`/`LOOP WHILE|UNTIL`, `EXIT [name]`, `SELECT ON` with `= values`, `= a TO b`, `= REMAINDER`, `END SELECT`. Second part: `DEFine PROCedure`/`FuNction` (also `DEF PROC`, `DEF FN`, `DEFPROC`/`ENDPROC`), called by name or with `PROC`/`FN`, parameters by value, `LOCAL`, `RETURN` with a value, recursion up to 8 calls. Long names (B12): whole names up to 24 bytes, Serbian letters too, 64 per program. Slicing of text with `TO` on both sides of `=` (B9) and FOR lists (B6). Parameters by reference, `(x)` by value (B3); `count%` names (B11); labels `@name` for `GOTO`, `GO SUB`, `THEN`, `ON ERROR`, `RESUME` and `RESTORE`, with `DATA`/`READ`/`RESTORE` (B13); `IF ... THEN BEGIN` ... `BEND` (B8); `NEXT name` of a `REPEAT` loop (B4). Arrays with `DIM`, one or two sizes, numbers and texts, `READ` into elements (B9); `PARTYP`, `PARUSE`, `PARNAM$`, `PARSTR$` (B3); `END FOR`, the epilogue after `NEXT`, `EXIT` of a `FOR` (B4). Short keywords `def proc`, `loc`, `rep`, `sel`, `ret`, `func` and `BASIC LIST` showing `DEFine PROCedure` (B10, English keywords; Serbian keywords wait for the language pack). Step 258 is coded in full.** |
| 259 | Errors: `WHEN ERRor`, `ERNUM`/`ERLIN`/`REPORT`/`RETRY`/`CONTINUE`, `ERR_xx`, `TRAP`/`RESUME`/`ON ERROR`, `HELP` with Dijana's tip (B14 to B18) **First part coded (17 December 2026), REAL-PC-TEST 4by. Rest coded (18 December 2026): `WHEN ERRor` ... `END WHEN`, `ERNUM`, `ERLIN`, `REPORT`, `RETRY`, `CONTINUE`, twelve `ERR_xx`, `TRAP`, `ON ERROR GO TO`, Neo DOS `HELP` right after an error.** |
| 260 | Files and channels: `OPEN_*`, `FOP_*`, file facts, direct access, default folders, wildcard care, copy family, `CHANNELS`, `FSERVE` through the Neo network disk (B19 to B27) **First part coded (18 December 2026): `OPEN_IN`, `OPEN_NEW`, `OPEN_OVER`, `OPEN`, `CLOSE`, `PRINT #`, `INPUT #`, `EOF`, `FLEN`, `DELETE`, channels #1 to #7. Second part: `FOP_IN`, `FOP_NEW`, `FOP_OVER`, `FOPEN`, `FTEST`, `FPOS`, `CHANNELS`, typed `INPUT`. Third part: `BGET`, `BPUT`, `TRUNCATE`, `#n\pos`. Rest (18 December 2026): `OPEN_DIR`, `FOP_DIR`, `FNAME$`, `FTYP`, `FUPDT`, `FDAT`, `FXTRA`, `FBKDT`, `GET`, `PUT`, `FLUSH`, `DATA_USE`, `PROG_USE`, `DEST_USE`, `DLIST`, `DDOWN`, `DUP`, `DNEXT`, `WDIR`, `WSTAT`, `WCOPY`, `WDEL`, `WREN`, `COPY`, `COPY_O`, `COPY_N`, `COPY_H`, `RENAME`, `SPL`, `SPLF`, `NFS_USE`; `FSERVE` waits for the Neo network disk (step 243).** |
| 261 | Text and numbers: `PRINT_USING`, `FDEC$` family, `HEX$`/`BIN$`, `INSTR`, `FILL$`, `UPPER$`/`LOWER$`/`TRIM$`/`PAD$` with Serbian rules, date words, `CLOCK`, `ALARM` (B28 to B34) **First part coded (17 December 2026), REAL-PC-TEST 4by. Second part coded (18 December 2026): `PRINT_USING`, `FDEC$`/`IDEC$`/`CDEC$`/`FEXP$`, `TRIM$`, `PAD$`, `HEX`, `BIN`, `INSTR_CASE`, the `INSTR` operator, `DATE`, `DATE$`, `DAY$`, `TIME$`; `CLOCK` and `ALARM` wait for the desk and its timers.** |
| 262 | Programs as tasks: own interpreter per program, `EX`/`EW`/`ET`, job commands through Caretaker's rules, `EXTRAS`, extension packs from Treasury, `BUFFER` (B35 to B40) |
| 263 | Matrices (B41) **First part coded (18 December 2026): `DIM A(n)`, `A(i)`, `MAT A = x`, `MAT PRINT A`; REAL-PC-TEST 4bz.** |
| 264 | Pictures and sound: sprites with `SPRITE EDIT` in NeoPhoto, layers and tiles, QL screen words, drawing and turtle, `PLAY` through Gramophone (B42 to B46) **First part coded (18 December 2026): `BEEP ms, hz` (HD Audio or USB sound); REAL-PC-TEST 4bz.** |
| 265 | Editor: `ED`, split editor and columns, `RENUM` with references, `AUTO`/`FIND`/`CHANGE`, mode cursor, `ALTKEY`, load family, old listings, dot commands (B47 to B53, B55, B56) **First part coded (18 December 2026): `BASIC RENUM <file> [start] [step]` with GOTO, GOSUB, THEN, RESUME changed; REAL-PC-TEST 4bz.** |
| 266 | The freeze key in Neo BASIC and Arcade, snapshots; Arcade personalities; Neo School course; `HELP KEYS` (B54, N1 to N4) |
| 267 | The **ICE Look** and **SymbOS Look** themes ([THEMES.md](THEMES.md)) |
| 268 | Demo *Neo BASIC* in ICE Look and the video, SR and EN |
| 269 | From SymbOS: tiles as tasks with messages, windows described as data, one drawing interface, the desk's memory budget ([THEMES.md](THEMES.md), S1 to S4) |
| 510 | Hollywood ideas, part 1: objects with numbers or names, layers that redraw, transitions, buttons from areas, double buffer, vector shapes and SVG, video and recording in layers (H1 to H3, H5, H11, H12) |
| 511 | Events: `ON CLICK`, `ON KEY`, `EVERY`, `AFTER`, `WAIT EVENTS`, with a test that an idle program uses under 1 % of a core (H4) |
| 512 | Tables, functions as values, `FOR EACH`, `MODULE`/`USE` (H6) |
| 513 | One file and many computers: `USE ... AS`, `MAKE APP` (NBPOS x86_64 and ARM, then Linux, Windows, WebAssembly), the Neo BASIC Player and `.nbas` applets, the sandbox with the permission card, run/stop/build keys (H7 to H9, H14) |
| 514 | Forms from a file with Neo Kit controls; format packs through Datatypes (H10, H13) |
| 515 | Visual coding, part 1: the blocks view and the flow view over the same text, live values (V1, V2, V6) |
| 516 | Visual coding, part 2: the stage view, the event sheet, paths (V3 to V5) |
| 517 | DreamCatcher map to Neo BASIC and back, with markers and the Kids' room picture mode (M1 to M6) |
| 518 | Demo *Neo BASIC: Hollywood style* (the shooter example, blocks and a map) and its video at the next milestone, SR and EN; the shooter as an acceptance test: under 300 lines in Neo BASIC |

About **20 person-months**: language 4, errors 1.5, files 2.5, text and numbers 1, tasks and packs 2, matrices 0.5, pictures and sound 2.5, editor 2, freeze key and the rest 1, ICE Look and SymbOS Look 1 (the theme file and gadgets come from step 224), demo and video 0.5, SymbOS ideas 1.5.

Steps 510 to 518 (Hollywood ideas, visual coding, DreamCatcher map; numbered from 510 because 382 to 411 are already planned on other pages): about **16 person-months** more: objects, layers, transitions and media 3, events 1.5, tables and modules 1.5, one file and many computers 3, forms and packs 1, blocks, flow and live values 3, stage, event sheet and paths 1.5, map and back 1, demo and acceptance test 0.5.

See also [THEMES.md](THEMES.md), [NEO-DOS.md](NEO-DOS.md), [MORE-IN-EACH.md](MORE-IN-EACH.md), [TASKS.md](TASKS.md), [KIDS.md](KIDS.md), [APP-NAMES.md](APP-NAMES.md), [GAMES.md](GAMES.md).
