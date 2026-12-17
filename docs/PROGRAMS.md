# The desk and the basic programs: the manual

[Srpski](PROGRAMS.sr.md)

The written manual of Neo's desk and basic programs (step 734). Every page here is the one **F1** shows for the window in front, and the one Neo DOS `HELP <program>` prints: this file is made from the same source (`user/neodos/src/progdocs.rs`) by `scripts/make-program-manual.py`, so the two never differ. The full manual per program (the user guide and the reference) is step 735 in 1.1.

| # | Programs | What it is |
| --- | --- | --- |
| 1 | Neo DOS | Neo's command line: everything the desk does can be typed here in words, in Serbian or English. |
| 2 | The desk | Windows, the Bar below, the menu bar at the top and Dijana: everything starts here. |
| 3 | Calculator | A tile on the desk for quick sums. |
| 4 | Caretaker | Who works and how much: tasks, processor, temperature; hold or let go a program. |
| 5 | Drawer | One volume's files as icons made from the files themselves. |
| 6 | Neo SysInfo and Meter | This computer's speed against a Pi 5, Zen 2 and Intel PCs; the Meter shows VRAM, RAM and disk. |
| 7 | Gramophone › Wave | The sound editor: cut, fade, normalise, echo, markers and regions. |
| 8 | Tester's desk | This ISO's test tasks, with Passed / Failed / Skipped and an export. |
| 9 | Renewal | Updates the installed Neo from a flash stick: shows what is new, one button, and a way back. |
| 10 | Lock screen | Covers the desk while you are away; the PIN opens it, and no program sees what you type. |

## 1. Neo DOS

Neo's command line: everything the desk does can be typed here in words, in Serbian or English.

- **Based on:** Neo's own code (Rust); modelled on AmigaDOS 1.3 to 3.1 (Commodore, 1985 to 1994).
- **Keys:** Up and Down: earlier commands; Tab: completion; Ctrl+X: clears the line; wheel: back.
- **Found by:** F1, `HELP NEODOS`

The first three things:

1. DIR shows the files, CD DH0: changes place.
2. HELP TOPICS: the help topics; <COMMAND> ? gives the template.
3. A click on a line, then on another, copies the text; Ctrl+V types it (CLIP).

## 2. The desk

Windows, the Bar below, the menu bar at the top and Dijana: everything starts here.

- **Based on:** Neo's own code; modelled on Workbench (Amiga, 1985) and the classic Mac (1984).
- **Keys:** Win+Tab, Win+H, Win+W, Win+F, Win+M, Win+E; F1: help for the window in front.
- **Found by:** F1, `HELP DESK`

The first three things:

1. The Win key alone opens the Neo menu.
2. Win+L changes the look; Win+Shift+L locks the screen.
3. A right click on the desk or a window gives a menu.

## 3. Calculator

A tile on the desk for quick sums.

- **Based on:** Neo's own code; modelled on Calculator (Mac, 1984).
- **Keys:** The mouse.
- **Found by:** F1, `HELP CALCULATOR`

The first three things:

1. Click the digits and signs, = gives the result.
2. C clears.
3. Move the tile by dragging it.

## 4. Caretaker

Who works and how much: tasks, processor, temperature; hold or let go a program.

- **Based on:** Neo's own code; modelled on Exec (AmigaOS, 1985) and the BeOS Deskbar (1996).
- **Keys:** Win+Shift+Esc: the control board (later); in Neo DOS TASKS, FREEZE.
- **Found by:** F1, `HELP CARETAKER`

The first three things:

1. Neo › Caretaker opens the window.
2. Hold / Go stops and lets go a program.
3. Why? says why a program is slow.

## 5. Drawer

One volume's files as icons made from the files themselves.

- **Based on:** Neo's own code; modelled on Workbench drawers (Amiga, 1985).
- **Keys:** The mouse; X closes.
- **Found by:** F1, `HELP DRAWER`

The first three things:

1. DRAWER DH0: opens a drawer.
2. A double click opens a file.
3. DATATYPE <file> says what a file is.

## 6. Neo SysInfo and Meter

This computer's speed against a Pi 5, Zen 2 and Intel PCs; the Meter shows VRAM, RAM and disk.

- **Based on:** Neo's own code; modelled on SysInfo (Amiga, Nic Wilson, 1990s).
- **Keys:** The mouse.
- **Found by:** F1, `HELP SYSINFO`

The first three things:

1. Neo › Neo SysInfo.
2. BENCH measures, BENCH SAVE keeps the result.
3. AVAIL shows the memory the Amiga way.

## 7. Gramophone › Wave

The sound editor: cut, fade, normalise, echo, markers and regions.

- **Based on:** neo-wave.library; modelled on Audacity (2000) and Sound Forge (1993).
- **Keys:** Commands in Neo DOS; the Gramophone window comes later.
- **Found by:** F1, `HELP TALAS`

The first three things:

1. TALAS OPEN <file.wav> or SAMPLES MAKE, then SAMPLES kick.
2. TALAS VIEW, PLAY, CUT, UNDO.
3. TALAS SAVE <file.wav>.

## 8. Tester's desk

This ISO's test tasks, with Passed / Failed / Skipped and an export.

- **Based on:** Neo's own code; modelled on Ubuntu Apport (2007).
- **Keys:** Commands in Neo DOS.
- **Found by:** F1, `HELP TESTER`

The first three things:

1. TESTER TASKS.
2. TESTER PASS <n> or FAIL <n>.
3. TESTER EXPORT to a stick.

## 9. Renewal

Updates the installed Neo from a flash stick: shows what is new, one button, and a way back.

- **Based on:** Neo's own code; modelled on Grunch (MorphOS, around 2012).
- **Keys:** Neo › Renewal.
- **Found by:** F1, `HELP RENEWAL`

The first three things:

1. Put neo-update.tar (or neo-update-delta.tar) on a FAT32 stick.
2. RENEWAL shows what it brings.
3. RENEWAL DO updates; RENEWAL BACK goes back.

## 10. Lock screen

Covers the desk while you are away; the PIN opens it, and no program sees what you type.

- **Based on:** Neo's own code; modelled on the MorphOS lock and Win+L in Windows XP (2001).
- **Keys:** Win+Shift+L; Win+L stays the look switch.
- **Found by:** F1, `HELP LOCK`

The first three things:

1. LOCK PIN <pin> sets the PIN.
2. Win+Shift+L locks.
3. The PIN, then Enter, opens it.

Inspired by: the Amiga Workbench manual (Commodore, 1985), the Macintosh owner's guide (Apple, 1984); Serbian angle: *Računari u vašoj kući* (Galaksija, 1984).
