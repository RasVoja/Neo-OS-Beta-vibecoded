# Plain words in every message (step 1227, first part)

Every text a person reads in Neo (Neo DOS, the desk, Dijana's bubble, the
programs) says **what happened** and **what to do next**, in words anyone
knows. *Easy on top, power underneath*: the code and the technical detail
go one step deeper (WHATNOW, BUGREPORT, the serial log), never first.

| Instead of | Write |
|---|---|
| `ENOENT`, *file not found (errno 2)* | *There is no such file. DIR shows what is there.* |
| *invalid handle* | *The file was closed before it was read. Try again.* |
| *segfault*, *null pointer* | *The program stopped. Your files are safe. WHATNOW says what to do.* |
| *stack trace* | *the report for the developers (BUGREPORT)* |
| *syscall failed* | *The system said no. LEVEL shows what this program may do.* |

Rules:

1. One sentence for what happened, one for the next step.
2. A command the person can type is named in capitals (DIR, WHATNOW).
3. Serbian and English say the same thing; no jargon in either.
4. Numbers and codes go after the words, in brackets, or one step deeper.

`scripts/check-plain-words.sh` runs in CI (job *format*) and fails when a
quoted text in `user/neodos` or `user/display` holds one of the listed
programmer's words.

Inspired by: the Apple Human Interface Guidelines on alerts (1987), the
GOV.UK style guide on error messages (2012).
