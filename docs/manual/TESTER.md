# Test tasks: manual

[Srpski](TESTER.sr.md)

The test tasks window shows every task of the test list as a to-do list: a box per task, its full text and your comment below. It uses the same marks and comments as the Neo DOS commands, and the numbers are the same as in the Word file of remaining tasks. Easy on top: click the box, press P, F or S. Power underneath: `TESTER PASS|FAIL|SKIP <n>`, `TESTER NOTE <n> <text>` and `TESTER GO` keep working, and the marks live in plain files.

The short help is F1 in the window.

## User guide

| Task | How |
| --- | --- |
| Open the list | Menu bar › Help › Testing › *Test tasks (list)*, or `TESTER WINDOW` (SR `TESTER PROZOR`) |
| Move | Up and down arrows, Page Up and Page Down, the wheel; a click chooses a task |
| Mark a task | P passed, F failed, S skipped (the next task comes); a click on the box goes open › passed › failed › skipped › open; Space makes it open again |
| Write a comment | C or Enter; type, Enter keeps it, Esc gives up. A `*` at the end of a row says it has a comment |
| See only what is left | O (or *Open only*): only open tasks; O again shows all |
| Export the results | E (or *Export*): tester-results.txt and tester-results.md on the stick, or on DH0: without one |
| Report a bug | R (or *Report a bug*): say what happened in one line, Enter; neo-bug-report.md with the build, the marks, the comments and the end of the boot log goes on the stick or DH0: |
| Close | Esc; the marks and comments are already kept |

## Reference

| Command, key or file | What it does |
| --- | --- |
| `TESTER WINDOW` / `TESTER PROZOR` | the list as a window |
| `TESTER` | the tester's desk: the build, the count of tasks, the GitHub address |
| `TESTER TASKS [n|ALL]` | the list in Neo DOS, 20 at a time |
| `TESTER PASS|FAIL|SKIP <n> [comment]` | marks a task from Neo DOS |
| `TESTER NOTE <n> <text>` | a comment |
| `TESTER GO [n]` / `TESTER KRENI` | task by task in Neo DOS |
| `TESTER EXPORT`, `TESTER REPORT <text>` | the results; a bug report |
| `DH0:tester/marks`, `DH0:tester/notes` | the marks and comments (on the stick when Neo runs from it) |
| `BOOT:tools/tester/tasks-sr.z`, `tasks-en.z` | the list built into this ISO, the same as the Word file |

## Lesson: one test in a minute

1. Help › Testing › Test tasks (list). The first open task is chosen.
2. Read *Try* and *Expect* under the list, do it.
3. Press P if it worked, F if not; for F press C and say what you saw.
4. When you are done for the day, press E and take the stick to the PC; send tester-results.txt.
