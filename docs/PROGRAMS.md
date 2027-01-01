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
| 7 | Hi Fi Sound Box › Wave | The sound editor: cut, fade, normalise, echo, markers and regions. |
| 8 | Tester's desk | This ISO's test tasks, with Passed / Failed / Skipped and an export. |
| 9 | Renewal | Updates the installed Neo from a flash stick: shows what is new, one button, and a way back. |
| 10 | Lock screen | Covers the desk while you are away; the PIN opens it, and no program sees what you type. |
| 11 | Quill | The writing program: text, Markdown and HTML, export to PDF, EPUB and HTML. |
| 12 | The Room (2.5D) | A folder as a room: the files are objects on the floor (notebook, frame, record, film reel, box). |
| 13 | NeoFilm | A small cutting room: clips in a row, a cut, a title and music, an export for Shotcut. |
| 14 | Hi Fi Sound Box | Music in one window with five rooms: listen, edit, make, record, the system's sounds. It keeps where you stopped. |
| 15 | Production | Makes music: 4 to 16 tracks of patterns, a song of up to 64 bars and a mixer; exports WAV, tracks and MIDI. |
| 16 | Suitcase (SUITCASE) | The old computer's habits in Neo: mouse, keys, clock, desk picture, pinned programs, bookmarks. |
| 17 | Bluetooth (BLUETOOTH) | Wireless mice, keyboards, headphones and telephones: pairing with a number, sound, files both ways with a question. |
| 18 | Document formats (FILTERS) | What Quill reads and writes: Word, ODT, RTF and old documents (QL Quill, WordStar, Amiga); each can be off. |
| 19 | Fonts (FONTS) | Every font Quill has, each written in itself: plain, bold, italic and both. |
| 20 | Chart (CHART) | Makes a pie, bars, columns or a line from a small table, for Quill or as a PNG or SVG picture. |
| 21 | Old letters (CHARSET) | Finds texts in the old code pages (YUSCII, DOS, Windows, Mac) and makes them UTF-8. |
| 22 | Snaps | The USB camera: a photo, a short film, stop motion, time-lapse and a notebook sheet made straight as a JPEG. |
| 23 | Sonic Catcher | Records sound: a microphone, line in or a USB microphone, to WAV; meters, the wave and the takes. |
| 24 | Sound fonts | A sound for each of the system's 40 moments: a font per look, or your own from the editor. |
| 25 | The icon editor | Changes an icon set's colours and takes single icons from other sets; the desk and the Drawer change at once. |
| 26 | Lessons | Short lessons for the programs, with a card that stands beside the program and checks the step. |
| 27 | Colour picker | One colour picker for all of Neo: sliders, the Pirot kilim, the icons' colours, recent colours and a pipette. |
| 28 | On-screen keyboard | Typing with only a mouse, a switch or a head pointer, in any program: US, Serbian Latin and Cyrillic, with word suggestions. |
| 29 | Keyboard and mouse | Keys and the mouse for your hand: slow and bounce keys, the repeat, the mouse from the keypad, speed, the left hand, the double click, the wheel. |
| 30 | Tuned for this PC | Measures nine jobs on your PC and keeps the fastest way for each; only what is at least 10 % faster stays. |
| 31 | DreamCatcher notes | A quick note from anywhere; the notes are plain text on your disk. |
| 32 | Today | Today's tasks and the files you worked on, in one place. |
| 33 | Neo BASIC | The programming language built into Neo: words in Serbian and English, with Neo DOS and the programs within reach. |
| 34 | Prefs | Every setting in one place, in groups; the search knows the words of Windows, the Mac and the Amiga too. |
| 35 | Sheet | Small tables with formulas from .csv and .xlsx files. |
| 36 | Arena 22 | Robots fighting, seen from the cockpit: Belgrade Waterfront 2126, three rounds, mouse and keys. |
| 37 | Voyager | Neo's web browser. Today it shows About Voyager and keeps links; web pages come with the Linux box. |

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
- **Keys:** Arrows choose; H (F3) hidden; N (F4) notes; L link; right click menu; Esc back to Neo DOS.
- **Found by:** F1, `HELP DRAWER`

The first three things:

1. DRAWER DH0: GO opens a drawer with keys and mouse.
2. A click chooses an icon, a second click or Enter opens it.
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

## 7. Hi Fi Sound Box › Wave

The sound editor: cut, fade, normalise, echo, markers and regions.

- **Based on:** neo-wave.library; modelled on Audacity (2000) and Sound Forge (1993).
- **Keys:** Commands in Neo DOS; the Hi Fi Sound Box window (SOUNDBOX) plays music.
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

## 11. Quill

The writing program: text, Markdown and HTML, export to PDF, EPUB and HTML.

- **Based on:** Neo's own code (Rust); Markdown after John Gruber (2004).
- **Keys:** Arrows, Home, End; F1 help; MANUAL QUILL, LEARN QUILL.
- **Found by:** F1, `HELP QUILL`

The first three things:

1. QUILL OPEN <file.md> opens the writing window.
2. Esc saves and closes; Ctrl+S only saves.
3. QUILL EXPORT <file> PDF makes a PDF to print.

## 12. The Room (2.5D)

A folder as a room: the files are objects on the floor (notebook, frame, record, film reel, box).

- **Based on:** Neo's own code (Rust) on the neo-25dgui library; modelled on SGI fsn (IRIX, 1992).
- **Keys:** Arrows, Enter, Backspace up, F flat; MANUAL ROOM, LEARN ROOM, BENCH 25D.
- **Found by:** F1, `HELP ROOM`

The first three things:

1. ROOM opens Documents as a room.
2. Arrows choose, Enter opens (a text in Quill).
3. F or Esc: back to the flat desk.

## 13. NeoFilm

A small cutting room: clips in a row, a cut, a title and music, an export for Shotcut.

- **Based on:** Neo's own code (Rust); the project is text, the export MLT XML; modelled on Premiere Elements (Adobe, 2004) and Shotcut (2011).
- **Keys:** Tab, arrows, Enter, S, Del, Space, the mouse; T title, G guide, M quieter music; F1 help; FILM ENGINE; MANUAL FILM, LEARN FILM.
- **Found by:** F1, `HELP FILM`

The first three things:

1. FILM opens the window; the clips of DH0:Videos/ and DH0:Music/ are on the left.
2. Enter puts a clip on the track; Tab goes to the timeline, S cuts.
3. Ctrl+E writes an .mlt for Shotcut; Esc keeps and closes.

## 14. Hi Fi Sound Box

Music in one window with five rooms: listen, edit, make, record, the system's sounds. It keeps where you stopped.

- **Based on:** Neo's own code (Rust), neo-wave.library; modelled on the 3DO CD Player (1993), CDTV (1991) and CD32 (1993).
- **Keys:** Alt+1 to 5 rooms, Alt+Q tell it, Alt+W workspace; arrows, Enter, Space, N, P, S, / search, E edit, the mouse; F1, F2 manual, V cover or spectrum, Q quality, R radio; SOUNDBOX SKIN; MANUAL SOUNDBOX, LEARN SOUNDBOX.
- **Found by:** F1, `HELP SOUNDBOX`

The first three things:

1. SOUNDBOX (or GRAMOPHONE) opens the window with the music of DH0:Music/: WAV, FLAC, MP3, OGG and Opus; SOUNDBOX <song> plays it at once.
2. The arrows choose, Enter plays, Space pauses, / searches, E opens the song to be cut.
3. Esc keeps the place; next time Enter goes on.

## 15. Production

Makes music: 4 to 16 tracks of patterns, a song of up to 64 bars and a mixer; exports WAV, tracks and MIDI.

- **Based on:** Neo's own code (Rust), neo-studio.library; modelled on FL Studio (1997), LMMS (2004) and Amiga trackers (1987).
- **Keys:** 1 2 3, Space, Tab, arrows, Enter, , . + -, N B D X, I T M K L G, V, Q W, U, O S E, the mouse; F1 help, F2 manual; PRODUCTION NEW, SET, EXPORT, IMPORT; LEARN PRODUCTION.
- **Found by:** F1, `HELP PRODUCTION`

The first three things:

1. PRODUCTION DEMO opens a ready čoček in 9/8.
2. Space plays, a click puts or takes a note, Tab changes the track.
3. 1 the notes, 2 the song, 3 the mixer; S saves, E exports.

## 16. Suitcase (SUITCASE)

The old computer's habits in Neo: mouse, keys, clock, desk picture, pinned programs, bookmarks.

- **Based on:** Neo's own code, neo-suitcase.library; modelled on Windows Easy Transfer (Microsoft, 2007) and Migration Assistant (Apple, 2003).
- **Keys:** Arrows, Space, Enter, A, U, O, F, S, the mouse, right click; F1 help; SUITCASE UNPACK PRETEND, ALL, ONLY; DESKPIC <file>.
- **Found by:** F1, `HELP SUITCASE`

The first three things:

1. S puts the script on a stick; on the old Windows double-click Pack.cmd.
2. F finds the suitcase; Space chooses what you want.
3. Enter starts, U puts it back.

## 17. Bluetooth (BLUETOOTH)

Wireless mice, keyboards, headphones and telephones: pairing with a number, sound, files both ways with a question.

- **Based on:** Neo's own code, neo-bluetooth.library, from the public Bluetooth Core Specification (Bluetooth SIG).
- **Keys:** Arrows, Enter, S, D, F, O, T, R, U, W, Y, N, right click; BLUETOOTH LIST, SCAN, PAIR 1, SEND <file>; SOUND OUT BLUETOOTH; LEARN PHONE.
- **Found by:** F1, `HELP BLUETOOTH`

The first three things:

1. Hold the device's pairing button, press S in the window.
2. Choose the device, Enter; on a keyboard type the number shown.
3. An Intel adapter needs a file: the window says its name, put it on a stick, W.

## 18. Document formats (FILTERS)

What Quill reads and writes: Word, ODT, RTF and old documents (QL Quill, WordStar, Amiga); each can be off.

- **Based on:** Neo's own code, neo-office.library; modelled on Amiga datatypes (1992) and AbiWord's plugins (1998).
- **Keys:** Arrows, Enter, A add, Del remove yours, the mouse, right click; FILTERS LIST, ON, OFF, ADD, REMOVE, TEST <file>.
- **Found by:** F1, `HELP FILTERS`

The first three things:

1. A double click on an .rtf or an old document opens it in Quill.
2. An old document goes on as .odt; the original is not changed.
3. FILTERS shows the list; Enter turns one on and off.

## 19. Fonts (FONTS)

Every font Quill has, each written in itself: plain, bold, italic and both.

- **Based on:** Neo's own code, neo-font.library; the fonts are free ones: Noto, PT, Liberation, DejaVu and more (FONTS:LICENCES.txt).
- **Keys:** Arrows, + and - the size, S system, N icons, D documents, O Neo DOS, L all as the look; FONTS SET ICONS "PT Sans" 9, TEXT 1..8, LIST, CHECK, VIEW, INSTALL, STAR, SHAPE. A star (*): favourite.
- **Found by:** F1, `HELP FONTS`

The first three things:

1. Arrows or a click pick a font; its look is at the right.
2. Below are System, Icons' names, Documents and Neo DOS: the button puts the chosen font there.
3. Two clicks on a .ttf of yours in the Drawer, then Install.

## 20. Chart (CHART)

Makes a pie, bars, columns or a line from a small table, for Quill or as a PNG or SVG picture.

- **Based on:** Neo's own code, neo-chart.library; the numbers stay in the picture itself (PNG), so a chart opens again.
- **Keys:** Arrows, Enter, Tab; Ctrl+V a table, Ctrl+N a new row, Ctrl+D deletes one, Ctrl+G then P B C L the kind, Ctrl+S done; CHART costs.csv PIE TITLE "May" TO may.svg.
- **Found by:** F1, `HELP CHART`

The first three things:

1. Type a name, Enter, a number, Enter; the picture follows.
2. Pick pie, bars, columns or line on top and write a title.
3. Done puts it in the document, or asks where to save it.

## 21. Old letters (CHARSET)

Finds texts in the old code pages (YUSCII, DOS, Windows, Mac) and makes them UTF-8.

- **Based on:** Neo's own code, neo-locale.library; modelled on uchardet (freedesktop.org, 2015) and CharsetConvert (MorphOS).
- **Keys:** Arrows, Enter, A, K, F, the mouse, right click; F1 help; CHARSET GUESS, FIX … AS, FIX ALL, LIST; CHARSETCONVERT.
- **Found by:** F1, `HELP CHARSET`

The first three things:

1. CHARSET opens the window with the list of old texts.
2. Read the sample: if č, ć, š and ž are right, Enter.
3. The old file stays beside the new one, as .old.

## 22. Snaps

The USB camera: a photo, a short film, stop motion, time-lapse and a notebook sheet made straight as a JPEG.

- **Based on:** Neo's own code, neo-snaps.library; modelled on Photo Booth (Apple, 2005) and Cheese (GNOME, 2007).
- **Keys:** 1-5, Space, T M O Q, G U P S N R A, E, W F Tab Enter, arrows, V X C, the mouse; F1 help, F2 manual; SNAPS TAKE, FILM, LAPSE, SCAN, LIST; LEARN SNAPS.
- **Found by:** F1, `HELP SNAPS`

The first three things:

1. SNAPS (Win+Shift+C) opens the window; allow the camera with Y.
2. 1 to 5 choose what you do, Space is the shutter.
3. All is in DH0:Documents/Snaps/ and goes nowhere else.

## 23. Sonic Catcher

Records sound: a microphone, line in or a USB microphone, to WAV; meters, the wave and the takes.

- **Based on:** Neo's own code (Rust); modelled on AudioMaster (Amiga, 1987), Sound Recorder (Windows, 1990) and tape decks.
- **Keys:** R, Space, I, K, + -, W, L, E, B, X, arrows, the mouse; F1 help, F2 manual; CATCH LIST, FROM, TEST, TO, QUALITY, GAIN, WAIT; LEARN CATCHER.
- **Found by:** F1, `HELP CATCH`

The first three things:

1. CATCH opens the window; I chooses the input, + and - the gain.
2. R starts and ends a take, Space plays it.
3. L makes a louder copy, E opens the take in Wave.

## 24. Sound fonts

A sound for each of the system's 40 moments: a font per look, or your own from the editor.

- **Based on:** Neo's own code, neo-sound.library; modelled on earcons (1989) and SonicFinder (Apple Macintosh, 1989).
- **Keys:** Arrows, P, N, X, V, W, R, U, S, E, the mouse; F1 help, F2 manual; MANUAL SOUNDFONT, LEARN SOUNDFONT.
- **Found by:** F1, `HELP SOUNDFONT`

The first three things:

1. SOUNDFONT USE AUTO, or Prefs › Sound › Follows the look.
2. SOUNDFONT EDIT opens the window with all the moments.
3. S keeps your font in SOUNDS: and turns it on.

## 25. The icon editor

Changes an icon set's colours and takes single icons from other sets; the desk and the Drawer change at once.

- **Based on:** Neo's own code; modelled on IconEdit (AmigaOS 2.0, 1990) and MagicWB (1992).
- **Keys:** Left and Right: the icon; Tab: the colour; T: from another set; O: from its own; Esc closes.
- **Found by:** F1, `HELP ICONS`

The first three things:

1. Click a colour of the set, then a new colour.
2. C opens the colour picker with a pipette.
3. S keeps it as your set; F brings the factory colours back.

## 26. Lessons

Short lessons for the programs, with a card that stands beside the program and checks the step.

- **Based on:** Neo's own code; modelled on AmigaTutor (Commodore, 1985) and HyperCard stacks (Apple, 1987).
- **Keys:** Arrows and Enter: choose; 1 to 9: a lesson; Esc: back.
- **Found by:** F1, `HELP LESSONS`

The first three things:

1. Enter opens a lesson.
2. P tries it in the program itself.
3. On the card: Check, then Next.

## 27. Colour picker

One colour picker for all of Neo: sliders, the Pirot kilim, the icons' colours, recent colours and a pipette.

- **Based on:** Neo's own code; modelled on MUI 4's colour requester (MorphOS, 2005) and Deluxe Paint's pipette (1985).
- **Keys:** Up and Down: the slider; Left and Right: the value; K: type a code; U: the one before; O: the opposite; Esc closes.
- **Found by:** F1, `HELP COLOUR`

The first three things:

1. Click a colour or move a slider.
2. P, then a click anywhere on the desk: takes that colour.
3. Enter takes the colour; its code is in the clipboard, Ctrl+V types it.

## 28. On-screen keyboard

Typing with only a mouse, a switch or a head pointer, in any program: US, Serbian Latin and Cyrillic, with word suggestions.

- **Based on:** Neo's own code; modelled on GOK (GNOME, 2003) and the On-Screen Keyboard (Windows 2000).
- **Keys:** OSK ON, OFF, TOP, BOTTOM, DWELL 900; Shift, Ctrl, Alt and Win hold for the next key; the US/SR/СР key changes the layout.
- **Found by:** F1, `HELP OSK`

The first three things:

1. Open the Quick panel (Win+A) and click On-screen keyboard.
2. Click a few letters, then a suggested word above them.
3. Without clicking: Prefs › Access › Resting on a key types it.

## 29. Keyboard and mouse

Keys and the mouse for your hand: slow and bounce keys, the repeat, the mouse from the keypad, speed, the left hand, the double click, the wheel.

- **Based on:** Neo's own code; modelled on Easy Access (Mac System 6, 1988), AccessDOS (IBM and the Trace Center, 1990s) and Input Preferences (Amiga, 1985).
- **Keys:** Arrows: choose and change; ACCESS SLOW 300, ACCESS BOUNCE 200, ACCESS MOUSEKEYS ON, KEYREPEAT 400 30, MOUSE SPEED 5; Esc closes.
- **Found by:** F1, `HELP HANDS`

The first three things:

1. Click + or - beside what bothers you.
2. Try it at once below: type, then double click.
3. F8 puts everything back as it came.

## 30. Tuned for this PC

Measures nine jobs on your PC and keeps the fastest way for each; only what is at least 10 % faster stays.

- **Based on:** Neo's own code; modelled on SetPatch (AmigaOS, 1980s) and ATLAS (University of Tennessee, 1990s).
- **Keys:** T, U, V, Esc; TUNE SHOW, TUNE TEST DISK, TUNE PATH.
- **Found by:** F1, `HELP TUNE`

The first three things:

1. Measure: takes a few seconds.
2. Use: keeps the fastest ways for this PC.
3. Go back: the plain way everywhere.

## 31. DreamCatcher notes

A quick note from anywhere; the notes are plain text on your disk.

- **Based on:** Neo's own code; modelled on Sidekick (Borland, 1984) and ToDo tools (Amiga, 1990s).
- **Keys:** Win+D: a new note; NOTE DONE <n>: done; NOTE FIND <word>: looks for one.
- **Found by:** F1, `HELP NOTES`

The first three things:

1. Win+D, type the thought, Enter.
2. NOTE without words shows the notes.
3. ASSIST NOTES ADD puts the ones with a date into Today.

## 32. Today

Today's tasks and the files you worked on, in one place.

- **Based on:** Neo's own code; modelled on Things (Cultured Code, 2009) and Lotus Agenda (1988).
- **Keys:** Help with a text (F8 in Quill) sends deadlines here.
- **Found by:** F1, `HELP TODAY`

The first three things:

1. TODAY shows the list.
2. TODAY ADD hand in the report by Friday
3. TODAY DONE 1 takes the first task off.

## 33. Neo BASIC

The programming language built into Neo: words in Serbian and English, with Neo DOS and the programs within reach.

- **Based on:** Neo's own code; modelled on AMOS (1990), SuperBASIC (Sinclair QL, 1984) and Galaksija BASIC (1983).
- **Keys:** Ctrl+C stops a program; BASIC SHOW <file> SR|EN changes the words' language.
- **Found by:** F1, `HELP BASIC`

The first three things:

1. BASIC PRINT 2+2 does one line.
2. BASIC <file.bas> runs a program.
3. After an error type HELP: it explains it.

## 34. Prefs

Every setting in one place, in groups; the search knows the words of Windows, the Mac and the Amiga too.

- **Based on:** Neo's own code; modelled on Prefs (AmigaOS 2.0, 1990) and System Preferences (Mac OS X, 2001).
- **Keys:** Arrows and Enter: a group; Esc: back. ENVARC RESTORE brings an old value back.
- **Found by:** F1, `HELP PREFS`

The first three things:

1. Win+comma opens the settings of the program in front.
2. Click a group, then a switch: it works at once.
3. PREFS FIND <word> finds a setting.

## 35. Sheet

Small tables with formulas from .csv and .xlsx files.

- **Based on:** Neo's own code; modelled on VisiCalc (1979) and TurboCalc (Amiga, 1993).
- **Keys:** SHEET ? gives the template; QUILL opens a .csv as text.
- **Found by:** F1, `HELP SHEET`

The first three things:

1. SHEET <file> shows the table.
2. SHEET <file> CELL B2 shows a cell and its formula.
3. SHEET <file> SAVE <new.xlsx> keeps it in the other form.

## 36. Arena 22

Robots fighting, seen from the cockpit: Belgrade Waterfront 2126, three rounds, mouse and keys.

- **Based on:** Neo's own code on neo-3dgui.library, its own physics; modelled on Trex Warrior (Amiga, 1991).
- **Keys:** The wheel or 1 to 5 changes the weapon; rockets: hold, then let go. K controls, F physics, H a hint, M sound. After a round: arrows or a click mark, Enter takes, R draws again, T tries the new weapon. Walls, the colonnade and windows break; a barrel burns as far as its ring. ARENA22 OPTIONS says how it is set.
- **Found by:** F1, `HELP ARENA`

The first three things:

1. Start it: ARENA22, then Enter.
2. W A S D drives, the mouse turns, the left button fires.
3. Esc pauses and gives the pointer back; Esc again leaves.

## 37. Voyager

Neo's web browser. Today it shows About Voyager and keeps links; web pages come with the Linux box.

- **Based on:** A Neo shell around WebKit (later); named after the Voyager probes (NASA, 1977).
- **Keys:** A link in Quill shows its address before it opens.
- **Found by:** F1, `HELP VOYAGER`

The first three things:

1. VOYAGER shows the platinum ball.
2. BOOKMARKS IMPORT <file> brings bookmarks in.
3. BOOKMARKS FIND <word> looks through them.

Inspired by: the Amiga Workbench manual (Commodore, 1985), the Macintosh owner's guide (Apple, 1984); Serbian angle: *Računari u vašoj kući* (Galaksija, 1984).
