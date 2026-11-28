# Neo DOS commands: what works today, and what comes from AmigaDOS and MorphOS

**English** · [Srpski](NEO-DOS.sr.md) · Plan, 28 November 2026.

Neo DOS is NBPOS's command line, in the spirit of AmigaDOS: whole words, named arguments, errors in plain language. Everything here is **[lite]**: software only, on ordinary x86_64 and ARM computers.

## In the ISO today

`DIR` with `*` and `?` patterns, `TYPE`, `MORE`, `EDIT`, `COPY`, `MOVE`, `DELETE`, `RENAME`, `TOUCH`, `TREE`, `FIND`, `SEARCH`, `HEAD`, `TAIL`, `SORT`, `UNIQ`, `TAC`, `NUMBER`, `WC`, `CMP`, `HEXDUMP`, `REPLACE`, `CALC`, `ECHO` with `>` and `>>`, `EXECUTE` scripts with `IF [NOT] EXISTS`, `FOR ... IN ... DO`, `REPEAT`, `WAIT`, `SET`, `ALIAS`, `PROMPT`, `HISTORY` and `!!`, `SAVECFG` into `s/user-startup`, `RUN`, `CD`, `INFO`, `DATE`, `TIME`, `BOOTLOG`, `USB`, `PCI`, `VERSION`, `HELP`, `ENDCLI`, and the hidden ones in the [Hidden Treasure](EASTER-EGGS.md) (`BOING`, `KOAN`, `HAIKU`, `PLAN9`, `ULLA`, `KNIGHT`). Source: `user/neodos/src/main.rs`.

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

## Demo and video

The *Script* tab of `docs/html/en/demo/neo-advanced.html` (SR: `neo-napredno.html`) types `ASSIGN`, `#?`, `ASK` and `AUTOMATE` in Neo DOS; also in the video `docs/video/en/NBPOS-advanced-en.mp4` (SR: `NBPOS-napredno-sr.mp4`), marked "plan, not yet coded".

## Coding steps and estimate

After step 244 ([ADVANCED.md](ADVANCED.md)):

| Step | Work |
| --- | --- |
| 245 | `#?` and `~(...)` patterns next to `*` and `?`; one template per command, `COMMAND ?`, keyword synonyms from language packs |
| 246 | `ASSIGN` with `ADD`, `PREPEND`, `REMOVE`, `DEFER`, `PATH`, `SAVE` and `LOAD`, on the Neo mount system |
| 247 | `ASK`, `IF WARN`, `ELSE`, `ENDIF`, `SKIP`, `LAB`, `FAILAT` in `EXECUTE` scripts |
| 248 | `CHARSETCONVERT` (with the Serbian code pages) and `CHANGETASKPRI` |
| 249 | `MOUNT SSH:`, `SMB:`, `P9:` and `MIRROR` with its plan |
| 250 | `AUTOMATE`, `NTP` and a time zone, `PING`, `ROUTE`, `TRACE` |

About **5 person-months**: patterns and templates 0.5, `ASSIGN` 1, script flow 0.7, charset and priority 0.5, mounts and `MIRROR` 1.2, `AUTOMATE` and network commands 1.1. The mount drivers themselves stay counted in [LOOK-AND-KIT.md](LOOK-AND-KIT.md) and [ADVANCED.md](ADVANCED.md).

See also [FEATURES.md](FEATURES.md) (section 8j, Neo DOS), [AMIGA.md](AMIGA.md), [MORPHOS.md](MORPHOS.md), [EASTER-EGGS.md](EASTER-EGGS.md).
