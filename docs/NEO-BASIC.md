# Neo BASIC: the best of SuperBASIC and its Toolkits, NextBASIC and BASIC 65

**English** · [Srpski](NEO-BASIC.sr.md) · Plan, 29 November 2026.

Neo BASIC is NBPOS's first language: it starts in a window, a child can type `PRINT "Hello"` and press Enter, and a grown-up can write a real program in the same window. Its core is SmallBASIC ([APP-NAMES.md](APP-NAMES.md)). This page plans what it takes from the BASICs that users kept improving for decades: Sinclair QL **SuperBASIC** with **Toolkit II** and the community toolkits, **SMSQ/E SBASIC**, the ZX Spectrum Next's **NextBASIC** and the MEGA65's **BASIC 65**. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers.

**The rule** (Vojin, 28 November 2026): no new programs. Every idea on this page makes Neo BASIC (or a program it already talks to) do more. A sprite editor is not a new app: `SPRITE EDIT` opens PhotoCraft's pixel art mode. A freezer is not a new app: it is a key in Neo BASIC and in Arcade.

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
| B42 | **`SPRITE`, `MOVSPR`, `SPRITE EDIT`** | Show a small picture that moves by itself (`MOVSPR 1, 90#2`: direction 90, speed 2) and tells you when it touches another. `SPRITE EDIT 1` opens **PhotoCraft's pixel art mode** ([MORE-IN-EACH.md](MORE-IN-EACH.md), E3) on that sprite, no separate editor | Commodore BASIC 7.0 `SPRITE`, `MOVSPR`, `SPRDEF` sprite editor (C128, 1985), in BASIC 65 (to be checked); NextBASIC `SPRITE` (to be checked) | Scratch (2007) |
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

After step 257 ([MORE-IN-EACH.md](MORE-IN-EACH.md)):

| Step | Work |
| --- | --- |
| 258 | Language: `DEFine PROCedure`/`FuNction`, `LOCal`, reference parameters and `PAR...` functions, named loops with `EXIT`/`NEXT`, `FOR` ranges, `SELect ON`, slicing with `TO`, short keywords in capitals, integers and `%`, labels; synonyms from NextBASIC and BASIC 65 (B1 to B13) |
| 259 | Errors: `WHEN ERRor`, `ERNUM`/`ERLIN`/`REPORT`/`RETRY`/`CONTINUE`, `ERR_xx`, `TRAP`/`RESUME`/`ON ERROR`, `HELP` with Dijana's tip (B14 to B18) |
| 260 | Files and channels: `OPEN_*`, `FOP_*`, file facts, direct access, default folders, wildcard care, copy family, `CHANNELS`, `FSERVE` through the Neo network disk (B19 to B27) |
| 261 | Text and numbers: `PRINT_USING`, `FDEC$` family, `HEX$`/`BIN$`, `INSTR`, `FILL$`, `UPPER$`/`LOWER$`/`TRIM$`/`PAD$` with Serbian rules, date words, `CLOCK`, `ALARM` (B28 to B34) |
| 262 | Programs as tasks: own interpreter per program, `EX`/`EW`/`ET`, job commands through Caretaker's rules, `EXTRAS`, extension packs from Treasury, `BUFFER` (B35 to B40) |
| 263 | Matrices (B41) |
| 264 | Pictures and sound: sprites with `SPRITE EDIT` in PhotoCraft, layers and tiles, QL screen words, drawing and turtle, `PLAY` through Gramophone (B42 to B46) |
| 265 | Editor: `ED`, split editor and columns, `RENUM` with references, `AUTO`/`FIND`/`CHANGE`, mode cursor, `ALTKEY`, load family, old listings, dot commands (B47 to B53, B55, B56) |
| 266 | The freeze key in Neo BASIC and Arcade, snapshots; Arcade personalities; Neo School course; `HELP KEYS` (B54, N1 to N4) |
| 267 | The **ICE Look** and **SymbOS Look** themes ([THEMES.md](THEMES.md)) |
| 268 | Demo *Neo BASIC* in ICE Look and the video, SR and EN |
| 269 | From SymbOS: tiles as tasks with messages, windows described as data, one drawing interface, the desk's memory budget ([THEMES.md](THEMES.md), S1 to S4) |

About **20 person-months**: language 4, errors 1.5, files 2.5, text and numbers 1, tasks and packs 2, matrices 0.5, pictures and sound 2.5, editor 2, freeze key and the rest 1, ICE Look and SymbOS Look 1 (the theme file and gadgets come from step 224), demo and video 0.5, SymbOS ideas 1.5.

See also [THEMES.md](THEMES.md), [NEO-DOS.md](NEO-DOS.md), [MORE-IN-EACH.md](MORE-IN-EACH.md), [TASKS.md](TASKS.md), [KIDS.md](KIDS.md), [APP-NAMES.md](APP-NAMES.md), [GAMES.md](GAMES.md).
