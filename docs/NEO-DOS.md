# Neo DOS commands: what works today, and what comes from AmigaDOS and MorphOS

**English** · [Srpski](NEO-DOS.sr.md) · Plan, 28 November 2026.

Neo DOS is NBPOS's command line, in the spirit of AmigaDOS: whole words, named arguments, errors in plain language. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers.

## In the ISO today

`DIR` with `*` and `?` patterns, `TYPE`, `MORE`, `EDIT`, `COPY`, `MOVE`, `DELETE`, `RENAME`, `TOUCH`, `TREE`, `FIND`, `SEARCH`, `HEAD`, `TAIL`, `SORT`, `UNIQ`, `TAC`, `NUMBER`, `WC`, `CMP`, `HEXDUMP`, `REPLACE`, `CALC`, `ECHO` with `>` and `>>`, `EXECUTE` scripts with comments (a line starting with `;`, or `;` after a space to the end of a line, not inside quotes; 11 Dec 2026, after AmigaDOS scripts, Amiga, 1985) and `IF [NOT] EXISTS`, `FOR ... IN ... DO`, `REPEAT`, `WAIT`, `SET`, `SETENV`, `GETENV`, `UNSETENV`, `ENV`, `ENVARC`, `ALIAS`, `PROMPT`, `HISTORY` and `!!`, `SAVECFG` into `s/user-startup`, `RUN`, `CD`, `INFO`, `DATE`, `TIME`, `BOOTLOG` (also `BOOT.LOG`), `USB`, `PCI`, `CPU`, `MEM` (or `AVAIL`), `TASKS` (or `STATUS`), `VERSION` (or `VER`), `GURU`, `HELP`, `ENDCLI`, and the hidden ones in the [Hidden Treasure](EASTER-EGGS.md) (`BOING`, `KOAN`, `HAIKU`, `PLAN9`, `ULLA`, `KNIGHT`). Source: `user/neodos/src/main.rs`.

Since steps 131 to 133 (29 November 2026, after the first report from the Threadripper PC): a mistyped command gets a *Did you mean* (`BOOTLG` finds `BOOTLOG`, `BOOT.LOG` runs it). *Inspired by: "did you mean" in git (2008) and zsh's spelling correction (1990).* `MEM` or `AVAIL` shows the memory free, in use and in all. *Inspired by: AVAIL in AmigaDOS (Amiga, 1985) and MEM in MS-DOS (PC, 1986).* `TASKS`, `STATUS` or `PS` lists what runs: number, name, state, program or kernel. *Inspired by: STATUS in AmigaDOS (Amiga, 1985) and ps (Unix, 1973).* Neo DOS starts on `BOOT:`, the read-only boot image; a plain `WRITE test.txt text` there now goes to `DH0:` and says so, and a write to `BOOT:` explains how to write to the disk. `HELP` wraps on whole words at 80 columns.

Since steps 148 and 442 (3 December 2026): `LOOKMENU` (also `LOOKS`, `IZGLED`) is the look chooser: 1 Neo Silver, 2 ICE Look, 3 ICE 8, 4 Roots, kept in `ENVARC:look`; `A` asks at every start (`ENVARC:lookmenu on`), `N` never. *Inspired by: the session menu of Linux login screens (GDM, LightDM, 2000s), Early Startup Control (AmigaOS Kickstart 2.0, 1990).* `AVAIL` starts with a table of **VRAM** (the CHIP of today), **RAM** (the FAST) and **DISK** in MiB; `AVAIL VRAM`, `FAST` or `DISK` shows one row, `AVAIL FUN` adds a wink. VRAM is the part of the graphics card the PCI bus shows until Neo RTG has a driver. *Inspired by: AmigaDOS AVAIL with CHIP and FAST (Commodore, 1985).*

Since steps 134 to 136 (29 November 2026): **`ENV:` and `ENVARC:`**. `ENV:` is the settings in memory (the same table as `SET` and `$name`); `ENVARC:` is the kept copy on the disk (`DH0:envarc/`), and at every start Neo DOS loads it into `ENV:` ("ENV: has 2 settings from ENVARC:"). `SETENV boja plava` changes `ENV:` only, gone at restart (the Amiga *Use*); `SETENV SAVE boja plava` writes both (the Amiga *Save*); `SETENV SAVE` alone keeps everything in `ENV:`; `GETENV boja` shows one, `ENV` lists `ENV:`, `ENVARC` lists the kept copy, `UNSETENV [SAVE] boja` takes one out. `ENVARC:` is **protected**: `DELETE`, `RENAME` and `MOVE` refuse it ("ENVARC: keeps your saved settings and is protected"), a pattern such as `DELETE DH0:envarc/*` leaves it alone, and only `DELETE <file> FORCE` or `UNSETENV SAVE <name>` take a setting away. This is the first piece of X17 ([ADVANCED.md](ADVANCED.md)); versions, per-program folders and Time Traveller come later. *Inspired by: `ENV:` and `ENVARC:` with Use and Save in AmigaOS (Amiga, 1990).*

Since step 137 (29 November 2026): **`VER` tells the system's version**, for testers and for everyone: `VER` shows `Neo Boing Platinum OS Lite 0.1-dev (test build 2026-11-29, 4bd0ed0, x86_64)` (the release, the date and commit it was built from, the processor), `Kernel: Fortress 0.1.0` and Neo DOS; `VER display` shows one program's own version (`display 0.6 (29.11.2026)`), read from the `$VER:` string inside its file, as on the Amiga; `VER ALL` lists every program on `BOOT:`. A bug report with the `VER` lines says exactly which build it was. *Inspired by: `VERSION` and the `$VER:` string in AmigaOS (Amiga, 1985 and 1990).*

Since steps 520 to 525 (2 December 2026): **`TEMP:` and the screen recorder**. `TEMP:` (or `T:`) is `RAM:t/`: empty after every restart, files older than `TEMPHOURS` (24) hours cleaned away by themselves, `TEMP` tells what is in it, `TEMP CLEAN` empties it. `GRAB [DH0]` takes a picture of the screen, `RECORD <seconds> [fps] [DH0]` records it while you work, `RECORD STOP` ends it. Details: [SCREEN-RECORDER.md](SCREEN-RECORDER.md). *Inspired by: `T:` in AmigaOS (Amiga, 1985) and Grabbit (Amiga, 1987).*

Since the second Threadripper report (29 November 2026): `VER Neo DOS`, `VER neodos` and `VER Terminal:` all work (names are matched without spaces, dashes or case, and a trailing colon is not a volume, so `VER ALL:` is `VER ALL`); every program on `BOOT:` has a `$VER:` string now. `SETENV` always answers (`boja = plava in ENV: until restart`, `Saved boja=plava to ENVARC:`, `2 settings of ENV: saved to ENVARC:.`), and `SET ENV boja plava` asks *Did you mean: SETENV boja plava?*. `BOOTLOG` alone shows the whole log (the terminal scrolls), `BOOTLOG 2` one page of 20. `TASKS` starts with `7 tasks: 4 programs, 3 in the kernel` and no longer counts its header line as a device; the Meter calls them *Tasks* too. `MEM` adds the total in GB and the share in use: `RAM 65348 32 65380 (63.8 GB total, 0% in use)`.

Since 3 December 2026 (step 495): **`PROFILE`** (or `CPUID`, `FEATURES`) shows which CPU profile the processor fits (Base AMD64, Middle, or Zen 2 / Intel 10th gen class), every FPU/vector and MMU feature, and the fallback for each one it lacks; the boot log has the same three CPU lines. See [CPU-PROFILES.md](CPU-PROFILES.md). *Inspired by: lscpu (Linux, 2005), CPU-Z (Windows, 2001), SysInfo (Amiga, 1990s).*

Since 2 December 2026: **the Grim Reaper and `GURU`**. When the system has to stop a program (it read memory it may not, divided by zero, jumped nowhere), Neo DOS carries on and shows a calm box: which program, why, where, and its **Guru Meditation** number, `#0000000E.0000004D` (the first half says what went wrong: the CPU exception on x86_64, the exception class on ARM; the second the low half of the address). `GURU` shows the last report again, with how many programs were stopped since start; `GURU AGAIN` runs that program again (the *Restart* of the AmigaOS 4 requester); just typing on is *Continue*; `GURU OFF` keeps the next ones to one line and `GURU ON` brings the box back (also as `REAPER`). No red, no blinking, nothing to click away. If the kernel itself stops, the screen ends with a framed *Software Failure* box and a number whose bit 31 is set, the Amiga's sign of a dead end. A window on the desk comes in steps 490 to 494 ([AMIGA.md](AMIGA.md) A11). *Inspired by: Guru Meditation (AmigaOS 1.x, Commodore, 1985), Grim Reaper crash requester (AmigaOS 4.0, Hyperion Entertainment, 2006).*

Since step 142 (3 December 2026): **`TOUR`** opens Dijana's first-steps tour on the desk; it opens by itself at the first start. `TOUR DONE` (or `OFF`) keeps it away at the start (`tour=done` in `ENVARC:`, typed by the desk when you press Skip or Done), `TOUR AGAIN` (or `ON`) brings it back. *Inspired by: the Guided Tour disks (Macintosh, 1984).*

Since step 146 (3 December 2026): **`SOUND`** (or `AUDIO`) shows the sound card (an HD Audio controller), its codecs and the way out the kernel found (line out, speaker or headphones); `SOUND TEST` plays Neo's chime, A then E. *Inspired by: AHI (Amiga, 1996), aplay -l (ALSA, 1998).*

Since RAD: level 3 (3 December 2026): **`RAD:` survives `RESTART`** and every other restart Neo starts itself (not switching off). On a PC with no Neo disk yet, `SETENV SAVE` keeps the setting in `RAD:envarc/` too, so it comes back after the restart (`ENVARC: 1 setting came back from RAD: (kept over the restart)`); `RAD:s/startup-sequence`, if there, runs at start after DH0:'s. See [RAD.md](RAD.md). *Inspired by: RAD:, the recoverable RAM disk (Amiga, AmigaOS 1.3, 1988).*

Since 10 December 2026 (step 616) `RESTART` is **warm** on x86_64: Neo jumps back into itself without the BIOS (kexec), so memory and `RAD:` stay even on PCs whose firmware clears memory (ECC boards). **`RESTART FULL`** (or `RESTART BIOS`) restarts through the BIOS, as the Neo menu's *Restart (BIOS)* does. When DH0: is a Neo disk, Neo DOS also writes `RAD:` to `DH0:radkeep/` when it ends and puts it back at start if `RAD:` came back empty. See [RAD.md](RAD.md). *Inspired by: kexec (Linux, 2005).*

Since 12 December 2026 (steps 697 to 699, 691): **`RESTART` and the three-finger salute save the state first** (held 2 s; ENV: variables, aliases, the prompt, the volume, the last lines typed and the open programs go to `DH0:state/`, then the OS reset; the next start says *Picking up where you left off*). **`STATE`** shows the snapshots, `STATE SAVE` takes one now, `STATE FORGET` starts clean, `STATE AUTO <minutes>|OFF` sets the automatic snapshot (5 minutes by default: *if the power goes out, you are 5 minutes back where you left off*). Shut down and `ENDCLI` are a clean end. The hard reset is `RESTART FULL` or left Shift + right Shift + Esc, in Advanced Prefs. **`PREFS`**, `PREFS ADVANCED`, `PREFS FIND <word>` list the settings; **`TESTER`** is the tester's desk. *Inspired by: Resume (Mac OS X Lion, 2011), Word AutoRecover (1997), the Amiga Prefs drawer (1990), Ubuntu Apport (2007).*

Since step 373 (3 December 2026): **Neo DOS speaks the desk's language.** With `SETENV lang sr` (or the Bar's language button, step 615) `HELP` and the everyday answers come in Serbian: `nema.txt: nema takvog fajla`, `Upisano 6 bajtova u ram:a.txt`, `Doviđenja.`; with `cyr` the same in Cyrillic (`нема таквог фајла`), made from the Latin word by word, while commands, volumes, files and keys stay as they are (`DIR`, `DH0:`, `Home`). `en` and `both` keep English (a terminal line has room for one language). Not yet in Serbian: the rarer messages and the programs' own words. *Inspired by: Locale and its catalogs (AmigaOS 2.1, 1992), `LANG` in Unix shells (POSIX, 1988).*

Since steps 245 to 247 (17 December 2026): **scripts the AmigaDOS way.** `COPY ?` (any command with `?`) prints its template, `COPY FROM/A,TO/A`. Patterns know `#?`, `~(...)`, `[a-z]`, `[~a-z]`, `%` (nothing) and `'` (the next sign as itself), in neo-dos.library. `ASSIGN WORK: DH0:work/` makes your own name, `ASSIGN WORK: RAM: ADD` puts a second place under it (the first place where the file is wins), `PREPEND` puts it first, `DEFER` checks the place only when used, `ASSIGN WORK: REMOVE` takes it away, `ASSIGN SAVE` keeps them in `ENVARC:assigns` and they come back at every start; the system's names (`C:`, `LIBS:` ...) cannot be taken. In `EXECUTE` scripts: `ASK "Go on?"` (yes gives WARN, 5), `IF WARN|ERROR|FAIL`, `IF [NOT] EXISTS <file>` and `IF <a> = <b>` as blocks with `ELSE` and `ENDIF`, `SKIP <label> [BACK]` to `LAB <label>`, `FAILAT <n>` stops the script when a return code reaches n, `QUIT [<rc>]`. A missing file or command gives 20 (FAIL); `RC` shows the last code. *Inspired by: AmigaDOS 1.3 to 3.1 scripts, ReadArgs templates and ASSIGN ADD/PATH/DEFER (Commodore, 1985 to 1994).* Not done: keyword synonyms from language packs (they need the locale catalogs of step 863 for every command).
Since step 248 (17 December 2026): **`CHARSETCONVERT`** turns old texts into UTF-8 and back: `CHARSETCONVERT AUTO UTF8 DH0:staro.txt DH0:novo.txt` guesses the set (CP1250, CP1251, ISO-8859-2, ISO-8859-5, CP852, CP855, YUSCII), `CHARSETCONVERT CP1251 UTF8 <file>` shows it on the screen, `CHARSETCONVERT GUESS <file>` only guesses, `CHARSETCONVERT LIST` lists the sets and their names; signs the target set has no place for become `?` and are counted. The tables live in neo-locale.library (charset part, with host tests). *Inspired by: CharsetConvert (MorphOS), iconv (Unix), YUSCII (JUS I.B1.002, Yugoslavia, 1980s).* `CHANGETASKPRI` is not done: Neo's scheduler has no task priorities yet.

## Planned: from AmigaDOS

Credits are given as fairly as we can; where a detail of an original still needs checking, the line says so.

| # | Command in Neo DOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| D1 | **`ASSIGN` with all its options** | `ASSIGN WORK: HOME:Company/2026` makes a logical name; `ADD` puts one more folder behind a name (`ASSIGN FONTS: HOME:MyFonts ADD`), `PREPEND` puts it in front, `REMOVE` takes it off, `DEFER` resolves the name only when first used, `PATH` keeps the path and looks it up each time. Neo's own addition: `ASSIGN SAVE` and `ASSIGN LOAD` keep and bring back the whole set of names. This is the Neo DOS face of the union mounts in [PLAN9.md](PLAN9.md) | AmigaDOS `ASSIGN` (AmigaOS 1.0, 1985); `ADD`, `REMOVE`, `DEFER` and `PATH` (AmigaOS 2.0, 1990); `PREPEND` (detail to be checked) | Unix symbolic links and `mount --bind`, Windows `SUBST` (MS-DOS 3.1, 1985) |
| D2 | **Templates: `COMMAND ?`** | Every command describes its arguments in one template (`FROM/M/A,TO/A,ALL/S`); `COPY ?` shows it and then asks for each argument; `HELP COPY` says it in words. Language packs add synonyms for the keywords, so `KOPIRAJ OD ... U ...` works too | AmigaDOS templates (1985), parsed for every command by `ReadArgs` (AmigaOS 2.0, 1990) | PowerShell parameter help, `--help` in GNU tools |
| D3 | **`#?` patterns** | `COPY DH0:Docs/#? RAM:`, `CD SYS:Li#?`, `DELETE #?.bak`, `DIR ~(#?.info)` for "everything except". `*` and `?` keep working as today | AmigaDOS patterns (AmigaOS 1.0, 1985) | Unix shell globs, Windows wildcards |
| D4 | **`CHARSETCONVERT`** | `CHARSETCONVERT old.txt FROM CP1250 TO UTF-8`: turns text between UTF-8 and older code pages, also the Serbian ones (CP1250, CP1251, ISO 8859-2, ISO 8859-5, YUSCII); `FROM ?` guesses the code page and says how sure it is | Charset conversion tools on AmigaOS 4 and MorphOS (detail to be checked); Unix `iconv` (1990s) | `recode`, Notepad++ *Encoding* menu |
| D5 | **`ASK` with `IF WARN`, `ELSE`, `ENDIF`** | Interactive scripts: `ASK "Copy the photos too?"` answers yes or no, and `IF WARN ... ELSE ... ENDIF` acts on it; also `SKIP` and `LAB` for jumps and `FAILAT` for how bad an error may be before the script stops. One-line `IF EXISTS` from today stays | AmigaDOS `ASK`, `IF`, `ELSE`, `ENDIF`, `SKIP`, `LAB`, `FAILAT` (AmigaOS 1.0, 1985) | Windows batch `CHOICE` and `IF ERRORLEVEL` (MS-DOS 6, 1993), shell `read` |
| D6 | **`CHANGETASKPRI`** | `CHANGETASKPRI 2 TASK Quill` raises or lowers a task's priority from the terminal (-5 to +5 for a user, more with Lock's permission); the same as the slider in Caretaker ([TASKS.md](TASKS.md)) | AmigaDOS `CHANGETASKPRI` (AmigaOS 1.0, 1985) | Unix `nice` and `renice` |

## Planned: from MorphOS

| # | Command in Neo DOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| D7 | **`MOUNT SSH:`, `SMB:`, `P9:`** | `MOUNT SSH: user@server`, `MOUNT SMB: //nas/photos AS PHOTOS:`, `MOUNT P9: pi.local AS PI:`: a network folder becomes a named volume, the same one Cabinet Pro shows as a disk icon. Keys and passwords from Keyring; Lock lists the connection. The Neo DOS face of `SSH:` ([LOOK-AND-KIT.md](LOOK-AND-KIT.md) K2) and the Neo network disk ([ADVANCED.md](ADVANCED.md) X10) | MorphOS SSH and SMB file systems (2010s; names and years to be checked); smbfs for AmigaOS (Olaf Barthel, 2000s, detail to be checked) | sshfs (2004), `mount -t cifs`, Windows `NET USE` |
| D8 | **`MIRROR`** | `MIRROR HOME:Photos TO NAS:Photos` makes one folder tree the same as another, copying only what changed. It always shows the plan first (*copy 12 files, delete 3*) and asks; `DELETE` is off unless you say so | MorphOS MirrorCopy-style tools (detail to be checked); `rsync` (1996) | Windows `robocopy /MIR` (1990s), FreeFileSync |
| D9 | **`AUTOMATE`** | Drives an open program from a script: `AUTOMATE QUILL OPEN "HOME:Report"`, `AUTOMATE LETTER CLICK "Send"`. Neo programs answer through their Lux port ([ADVANCED.md](ADVANCED.md) X7); Linux box programs are reached through the accessibility tree (AT-SPI2). Lock asks the first time | MorphOS automation tools (detail to be checked); ARexx (Amiga, 1987) | macOS Automator (2005) and AppleScript, AutoHotkey (2003) |
| D10 | **`NTP`** | `NTP` sets the clock from the network now; `NTP AUTO` keeps it right. Also a time zone for `DATE` and `TIME`, which show UTC today | MorphOS network clock tools (detail to be checked); Amiga SNTP tools; NTP (David L. Mills, 1985) | `chrony`, Windows Time service |
| D11 | **`PING`, `ROUTE`, `TRACE`** | Network checks in plain words: `PING pi.local` (with the time in ms and *no answer* in words), `ROUTE` for the path out of this computer, `TRACE neo.example` for each hop on the way | Network commands of Amiga TCP stacks (AmiTCP, 1990s) and the MorphOS network stack (detail to be checked); `ping` (Mike Muuss, 1983), `traceroute` (Van Jacobson, 1987) | Windows `ping`, `route`, `tracert` |
| D12 | **`HASH`** | `HASH neo.iso SHA256` prints the sum; `HASH CHECK SHA256SUMS` checks every file in the list and says *good* or *changed* in words; a tester checks the ISO stick on Neo itself | `OFHash` (MorphOS 3.20, 2026) | `sha256sum` (GNU coreutils, 2002) |
| D13 | **`TIMEIT`** | Runs a command and tells how long it took | `Time` (MorphOS 2.3) | `time` (Unix, 1970s) |
| D14 | **`NEWER`** | `IF NEWER a b`: is one file newer, by date or by `$VER` | `Newer` (MorphOS 3.6) | |
| D15 | **`PATHPART`** | Splits and joins file names in scripts | `PathPart` (MorphOS 3.2) | |
| D16 | **`TEE`** | `TEE RAM:log.txt BOOTLOG` shows the output and writes it to a file | `Clone` (MorphOS 3.4) | `tee` (Unix, 1970s) |
| D17 | **`REQUESTSTRING`, `REQUESTCHOICE`** | A script asks for text or a choice in a small window, the answer goes into `ENV:` | MorphOS 3.20 | AmigaOS 3.x |
| D18 | **`WAITFOR`** | Waits for a volume, the network or a program, with a time limit | `WaitForLib`, `WaitForNotification` (MorphOS 3.4, 3.10) | |
| D19 | **`BATTERY`, `NETSTAT`, `QUOTE`** | Battery in words; network connections per program; quoting for the shell, URLs and JSON | MorphOS 3.0, 3.2, 3.16 | |

## Demo and video

The *Script* tab of `docs/html/en/demo/neo-advanced.html` (SR: `neo-napredno.html`) types `ASSIGN`, `#?`, `ASK` and `AUTOMATE` in Neo DOS; also in the video `docs/video/en/NBPOS-advanced-en.mp4` (SR: `NBPOS-napredno-sr.mp4`), marked "plan, not yet coded".

## Coding steps and estimate

After step 244 ([ADVANCED.md](ADVANCED.md)):

| Step | Work |
| --- | --- |
| 245 | `#?` and `~(...)` patterns next to `*` and `?`; one template per command, `COMMAND ?`, keyword synonyms from language packs (done 17 Dec 2026, synonyms later) |
| 246 | `ASSIGN` with `ADD`, `PREPEND`, `REMOVE`, `DEFER`, `PATH`, `SAVE` and `LOAD`, on the Neo mount system (done 17 Dec 2026) |
| 247 | `ASK`, `IF WARN`, `ELSE`, `ENDIF`, `SKIP`, `LAB`, `FAILAT` in `EXECUTE` scripts (done 17 Dec 2026) |
| 248 | `CHARSETCONVERT` (with the Serbian code pages) and `CHANGETASKPRI` (CHARSETCONVERT done 17 Dec 2026; CHANGETASKPRI waits for task priorities in the scheduler) |
| 249 | `MOUNT SSH:`, `SMB:`, `P9:` and `MIRROR` with its plan |
| 250 | `AUTOMATE`, `NTP` and a time zone, `PING`, `ROUTE`, `TRACE` |
| 776 | D12 to D19: `HASH`, `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` (16 December 2026, [MORPHOS.md](MORPHOS.md); in the next coding rounds) |

About **5 person-months**: patterns and templates 0.5, `ASSIGN` 1, script flow 0.7, charset and priority 0.5, mounts and `MIRROR` 1.2, `AUTOMATE` and network commands 1.1. The mount drivers themselves stay counted in [LOOK-AND-KIT.md](LOOK-AND-KIT.md) and [ADVANCED.md](ADVANCED.md).

## Planned: named I/O handlers and SPEAK (added 29 November 2026)

In AmigaDOS a name with a colon is not always a disk: `NIL:` swallows everything, `CON:` is a window, `PIPE:` joins two programs, and network stacks added `TCP:`. Plan 9 took the same thought further: the network is a folder (`/net/tcp`). Neo DOS gets both, through the Neo mount system ([PLAN9.md](PLAN9.md)), so a handler works in every place a file name works: `>`, `>>`, `<`, `COPY`, `TYPE`, scripts and Neo BASIC `OPEN`.

| # | In Neo DOS | What it does | Inspired by (platform, year) | Also seen in |
| --- | --- | --- | --- | --- |
| D12 | **`>NIL:`** | Throws output away: `COPY #? RAM: >NIL:` copies quietly; `<NIL:` gives a program an empty input. Error messages still go to the window unless you write `*>NIL:` | AmigaDOS `NIL:` (AmigaOS 1.0, 1985) | Unix `/dev/null` (1971), MS-DOS `NUL` |
| D13 | **`PIPE:`** | A named pipe between two tasks: `LIST >PIPE:files` in one window, `SORT <PIPE:files` in another; `\|` on one line stays as today's short form | AmigaDOS `PIPE:` handler (AmigaOS 1.3, 1988); Unix pipes (1973) | Unix named pipes (`mkfifo`), Windows named pipes |
| D14 | **`TCP:host:port` and `UDP:host:port`** | A network connection as a file: `ECHO "GET /" >TCP:pi.local:80`, `TYPE TCP:time.example:13`, `COPY report.txt TCP:nas.local:9000`; `TCP:LISTEN:9000` waits for one incoming connection. **Lock** asks the first time a script opens the network, lists every connection, and the Kids' room has no `TCP:` at all | `TCP:` handler of AmiTCP (Amiga, 1990s; detail to be checked); Plan 9 `/net/tcp` (Bell Labs, 1992) | `netcat` (1995), Bash `/dev/tcp` (1990s) |
| D15 | **`SPEAK "text"` and `>SPEAK:`** | Reads text aloud: `SPEAK "Copy is done"`, `TYPE poem.txt >SPEAK:`, `SPEAK FILE HOME:Letter.txt VOICE Serbian RATE 90`. Local voices only, nothing goes to the internet: **Piper** for natural voices (Serbian and English UK/US first), **espeak-ng** as the small fallback for every other language. The same speech service gives **Read aloud** on right-click of any text in Quill, Letter, Reader and the Browser, with the word being read marked | AmigaOS `SAY` and the `SPEAK:` handler with `narrator.device` (Commodore, AmigaOS 1.0 to 1.3, 1985) | macOS `say` (2000s), Windows Narrator (2000), Orca |

Rules: handlers obey Lock the same as files; `TCP:` and `UDP:` are off for scripts that came from the internet until you allow them; `SPEAK` stays quiet when the sound is muted and honours *Do not disturb*. `SPEAK` and *Read aloud* are also part of accessibility ([UNIQUE-FEATURES.md](UNIQUE-FEATURES.md)).

### Coding steps for handlers and SPEAK

After step 273 ([ADVANCED.md](ADVANCED.md)):

| Step | Work |
| --- | --- |
| 274 | `NIL:` and `PIPE:` as Neo mount handlers; `>`, `>>`, `<` and `*>` reach any handler; Neo BASIC `OPEN` too |
| 275 | `TCP:` and `UDP:` handlers (connect and `LISTEN`), Lock prompt and connection list, off in the Kids' room |
| 276 | Speech service (Piper, espeak-ng fallback), `SPEAK` and `SPEAK:`, *Read aloud* on right-click in Quill, Letter, Reader and the Browser |

About **2.5 person-months**: `NIL:` and `PIPE:` 0.5, `TCP:` and `UDP:` with Lock 1, speech service and *Read aloud* 1. Voices for more languages come from language packs.

See also [FEATURES.md](FEATURES.md) (section 8j, Neo DOS), [AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md), [EASTER-EGGS.md](EASTER-EGGS.md).
