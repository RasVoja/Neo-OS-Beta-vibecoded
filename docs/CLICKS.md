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
