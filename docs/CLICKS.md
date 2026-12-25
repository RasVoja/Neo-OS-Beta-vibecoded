# Count the clicks (step 1307)

**Easy on top, power underneath.** The 20 tasks people do most should each take **three clicks or fewer** on the desk, or **one line** in Neo DOS. This page lists them, the target and the Neo DOS line. The desk column is filled in by hand on a real PC (REAL-PC-TEST 4cj, row 20); a task over its target is a bug.

Inspired by: the "three-click rule" in web design (Jeffrey Zeldman, 2001), Apple's Human Interface Guidelines (Macintosh, 1987).

| # | Task | Target on the desk | Neo DOS, one line | Desk today |
| --- | --- | --- | --- | --- |
| 1 | Open a file | 2 (double click) | `OPEN <file>` | to count |
| 2 | Find a file or command | 1 + typing (Win+Space) | `FIND ALL <word>` | to count |
| 3 | Send a picture | 3 | `SENDTO <file>` | to count |
| 4 | Change the look | 2 | `LOOK PICK 1`, `LOOK TRY <name>` | to count |
| 5 | Take a screen picture | keys only (Win+Shift+P) | `GRAB` | to count |
| 6 | Connect to Wi-Fi | 3 | `WIFI` | to count |
| 7 | Plug in a stick and see it | 1 | `DIR USB0:` | to count |
| 8 | Copy a file to a stick | 2 (drag) | `COPY <file> USB0:` | to count |
| 9 | Delete a file, bring it back | 2 and 2 | `DELETE`, `RESTORE` | to count |
| 10 | Undo the last step | keys only (Win+U) | `UNDO` | to count |
| 11 | Make text larger | 2 | `EASIER 3` | to count |
| 12 | Make it quiet | 1 (Quick panel) | `QUIET ON` | to count |
| 13 | Change the language | 1 (top right) | `LANG en` | to count |
| 14 | See recent work | 2 | `CONTINUE` | to count |
| 15 | Back up now | 2 | `BACKUP DH0:`, `BACKUP STATUS` | to count |
| 16 | Fix the computer | 2 | `FIXIT` | to count |
| 17 | Print a page | 3 | `COPY <file> PRT:` | to count |
| 18 | Install a program | 3 | `TREASURY` | to count |
| 19 | Turn off camera and screen capture | 1 (Quick panel) | `PRIVACY ON` | to count |
| 20 | Restart, or leave Neo DOS | 2 | `RESTART`, `ENDCLI` | to count |

- **End user:** each task as the first row in its menu, no more than three clicks away.
- **Power user:** the same task as one Neo DOS line, in a script or on a key (MACRO).
- The CI check that counts menu depth comes later (with Neo Kit windows, 617 to 619); until then this list is checked by hand with every ISO.

## The right-click menu, everywhere (step 1412)

The right mouse button opens a menu that fits the place clicked. The Menu key and Shift+F10 open the same menu where the pointer is, so it works without a mouse. Entries that do not fit the place are greyed, never hidden, so each menu keeps its shape. Each entry shows its key, so the menu also teaches the keys.

| Where you right-click | What the menu offers |
| --- | --- |
| The empty desk or the Bar | Neo DOS, look, language, About, Welcome, the menu bar on or off |
| The top band of the desk | the main menu, pulled down above the pointer |
| A window's title bar or its button on the Bar | To the front, To the Bar, Widget or window, Close, Iconify, Settings of this program |
| The Clock tile | Analogue clock, Digital clock, Timer 5 minutes, Stopwatch, This month |
| The Meter tile | Caretaker, Gauges, Numbers, Processor power |
| Inside Neo DOS | Copy line, Paste, Last again, Short help, What now? |
| Inside Quill | Fix this word (on red dots), Cut and Copy (with a selection), Paste, Select all, Bold, Link, Symbol, Footnote, Contents, Find, Undo, Help |
| Inside Gramophone | Play the chosen one, Pause or Go on, Next, Previous, Stop, 5 seconds forward, The keys, The manual |
| Inside NeoFilm, on a clip | To the track, Title, Guide, To the timeline, Undo, Redo, Save, Export, The keys, The manual, Close |
| Inside NeoFilm, on the timeline | Cut here, Take out the part, Play / stop, Title, Music under the voice, Undo, Save, Export, To the bin, The keys, The manual |

- **End user:** right-click where you are; the menu has only what makes sense there.
- **Power user:** every entry is a key or a Neo DOS command, shown beside it; programs build their menu with `neo_gfx::ctxmenu` (one look for all).
