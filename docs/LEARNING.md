# Learning with Neo: the education features, and how we show them

**English** · [Srpski](LEARNING.sr.md) · Plan, 12 December 2026 · **[1.0]**

The owner asked (12 December 2026) for a plan to promote the education features in the README, the docs, the promotion plan and the videos, and how our chat, cooperative work, file sharing and DreamCatcher fit in. This page gathers what already exists on other pages; its roadmap steps are 754 to 756 (the owner, 13 December 2026: *"the steps must go into the roadmap"*). Features that are not coded yet are always shown as *Plan, not yet coded*.

Message: ***"The OS you learn with by making things."*** (SR: *„OS sa kojim učiš praveći.”*)

## The education features, by version

| Version | Feature | Where it is described | Steps | State |
| --- | --- | --- | --- | --- |
| 1.0 | Help for the whole system (*Do it, Learn it, Watch it, Open it*), the first-start tour, *If you are coming from…* | [HELP.md](HELP.md), [COMING-FROM.md](COMING-FROM.md) | 366 to 369 | first slices in the ISO |
| 1.0 | Short Help in every program and the written manual (HTML, PDF) | [HELP.md](HELP.md) | 733, 734 | planned |
| 1.0 | Neo DOS and the desk in Serbian (Latin, Cyrillic) and English | [ROADMAP-1.0.md](ROADMAP-1.0.md) | 372 to 374 | done |
| 1.0 | Kids' room, Neo BASIC, School Bell, DreamCatcher in its simple mode | [KIDS.md](KIDS.md), [NEO-BASIC.md](NEO-BASIC.md), [GAMES.md](GAMES.md), [DREAMCATCHER.md](DREAMCATCHER.md) | various | planned, Neo BASIC partly |
| 1.0 | Talk, Quill Together and SchoolDesk on the school network | [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md), [TOGETHER.md](TOGETHER.md) | 194 to 205 | planned |
| 1.0 | The camera for learning by making (stop-motion, time-lapse, a camera for the notebook) | proposed in PR #228 | 738 to 742 | proposed |
| 1.1 | Full manual per program, chapters for the pro package | [HELP.md](HELP.md) | 735, 736 | planned |
| 1.1 | SchoolDesk with the notebook, Neo School's first ten courses, kid, normal and pro profiles | proposed in PR #228 | 743 to 747 | proposed |
| 1.2 | Interactive tutorials inside every program | [HELP.md](HELP.md) | 737 | planned |
| 1.2 | Handwriting and a touch desk; Neo Assistant at the *Explain* level; VR in Neo School | [ROADMAP-1.0.md](ROADMAP-1.0.md) | 692, 693, 670, 663 to 667 | planned |

## How chat, cooperative work, file sharing and DreamCatcher fit in

They are the **"together" half** of learning: help and tutorials teach one person, these let a class or a family learn together. They are **not centralized**: there is no Neo server and no account. They work **local first**, on the home or school network, and that is the point to promote, because children's work and data stay in the room.

| Feature | What it does in learning | How it works |
| --- | --- | --- |
| **Talk** (Razgovor) | Class chat, handing out and collecting files, a live document sent to a friend | No account, computers find each other on the network (mDNS), files go straight from computer to computer (LocalSend protocol), messages encrypted (Noise); a bridge to XMPP or Matrix only when the user turns it on |
| **DreamCatcher** | A school project as a board: ideas, sources, tasks *To do, Doing, Done*; the teacher's task arrives as a card | Two or more Neo computers edit one board at the same time on the local network; a board is a plain folder, exported to OPML, Markdown, PDF |
| **Quill Together** | Writing an essay or a class newspaper together | The same live-file mechanism as Talk |
| **SchoolDesk** (Školska klupa) | The teacher sees the class as tiles, broadcasts a screen, sends a task | Veyon (open source) on the school's own network; a clear eye sign whenever a screen is watched |
| **Profiles** (1.1) | Kid, normal and pro, each with its own settings and documents | Sharing between profiles only through Talk, the bulletin board or the Hive, with explicit consent |

What is missing for school today: homework from home without the bridge, and a link to the school's own platform. A bridge to an existing school server (for example Moodle or Nextcloud) is step **1028** (1.1, see [ROADMAP-1.0.md](ROADMAP-1.0.md)).

## Promotion plan for the education features

| Where | What | When |
| --- | --- | --- |
| **README** (SR, EN) | A section *Learning with Neo* with the message, the table above in short and a link here | now (this change) |
| **Docs** | This page, links from [HELP.md](HELP.md), [KIDS.md](KIDS.md) and [WRITE-SEND-TALK.md](WRITE-SEND-TALK.md) | now |
| **Promotion plan** (the project's plan document) | An *education* line in each phase: devlog posts with the first manual and the tour (1.0), teachers and informatics groups at 1.0 launch, schools and the course pack at 1.1, tutorials at 1.2; nothing is posted without the owner's go | with the next update of the plan |
| **Video** *Learn with Neo* (SR, EN, about 0:50) | See the script below | first version January 2027 (step 756), then refreshed every month (step 754) |
| **HTML demo** `neo-learn.html` / `neo-ucenje.html` | Help with *Show me*, a manual page, a DreamCatcher board shared by two computers, Talk handing out a task, marked *Plan, not yet coded* where it is | with the video |
| **Easy on top, power underneath** (the owner's rule, 23 December 2026) | Every lesson and every video shows the simple way first and ends with a short *Under the hood* part (the same task from Neo DOS or Neo BASIC); the slogan *Easy on top, power underneath* goes with the education line in each phase of the plan: easy for pupils and parents, power for teachers and informatics groups. Steps 1211 to 1217 in [ROADMAP-1.0.md](ROADMAP-1.0.md#versions-10-and-11-easy-on-top-power-underneath-steps-1211-to-1217), help in [HELP.md](HELP.md#easy-on-top-power-underneath) | from now on, in every tutorial and video |

### Video script: *Learn with Neo* (about 0:50)

| Time | Picture | Words (EN; SR in the Serbian page) |
| --- | --- | --- |
| 0:00 | Dijana opens the Help window | *Neo teaches you while you work.* |
| 0:06 | F1 in a program, the quick-start page, the frame pulsing around a button (real screenshot of the tour where it exists) | *Every program has its own short help, in Serbian and English.* |
| 0:15 | The written manual as HTML and PDF | *The whole manual, on the computer, offline.* |
| 0:22 | Two computers, one DreamCatcher board, two coloured pointers | *A class project on one board, no account, no cloud.* |
| 0:30 | Talk: the teacher sends a task, a pupil sends back a file | *Files stay in the classroom.* |
| 0:38 | SchoolDesk tiles, screen broadcast | *The teacher sees the class and shares a screen.* |
| 0:44 | Kids' room, Neo BASIC, School Bell | *From the first click to the first program.* |
| 0:48 | Dijana, the message | *The OS you learn with by making things.* |

Every slide of a feature that is not coded yet carries the label *Plan, not yet coded*.

## Month by month: phases from now (step 755)

The owner asked (13 December 2026) for the plan by phases and by months from now, with how we progress, and for the docs and videos to be refreshed every month (step 754). The months ahead are a plan, not a promise: at each monthly refresh the row *Where we are* is filled in and the later months move with the real pace.

| Month | Phase (promotion plan) | Education focus | Steps it needs | What README, docs and video show that month |
| --- | --- | --- | --- | --- |
| December 2026 | 0, devlog | The plan itself: Help, manuals, learning together | 733 to 737, 754 to 756 (written) | This page, the README section, the script of *Learn with Neo* |
| January 2027 | 0, devlog | Help for the whole system and the first-start tour, finished | 366 to 369 | First video *Learn with Neo* (756) with real shots of Help and the tour |
| February 2027 | 0, devlog | Short Help in the first programs (F1, Help › This program) | 733 (first programs) | Help pages of Cabinet, Neo DOS, Settings; shots of F1 |
| March 2027 | 1, quiet | The written manual, first edition (HTML, PDF) with the milestone ISO | 734 | The manual in the Neo folder and on the web page; teachers' groups only with the owner's go |
| April 2027 | 1, quiet | Quill and Talk on the local network | 194 to 197, 201 to 203 | Talk handing out a task, a live Quill file |
| May 2027 | 1, quiet | DreamCatcher board shared by two computers | DreamCatcher steps in [DREAMCATCHER.md](DREAMCATCHER.md) | Two pointers on one board |
| June 2027 | 1, quiet | SchoolDesk class view and screen broadcast | 205 | SchoolDesk tiles; a school end-of-year demo |
| July 2027 | 1, quiet | Kids' room and Neo BASIC for the summer | [KIDS.md](KIDS.md), [NEO-BASIC.md](NEO-BASIC.md) | A summer coding corner for children |
| August 2027 | 1, quiet | The camera for learning by making, if approved | 738 to 742 (PR #228) | Stop-motion made on Neo |
| September 2027 | 1 → 2 | Back to school: the manual for every 1.0 program | 733, 734 complete | *Learn with Neo* with nearly all slides real |
| October 2027 | 2, launch when 1.0 is ready | 1.0 launch, if groups 1 and 2 are done | groups 1 and 2 | Launch video and README; otherwise the month repeats the focus that is late |
| November 2027 | 2 → 3 | Start of 1.1: full manuals and school use | 735, 736, 743 to 747 | What 1.1 brings for schools |
| after 1.1 | 3 | Interactive tutorials inside programs (1.2) | 737 | Tutorials in action |

### Where we are (filled in every month)

| Month | Steps done (education) | Coding overall | Person-months | Note |
| --- | --- | --- | --- | --- |
| December 2026 | 366 first slice, 367, 368, 372 to 374 | see [PROGRESS.md](PROGRESS.md) | about 66 of 5 350 pm (about 1.2 %) | plan written; numbers from the last coding report |
| End of December 2026 | 369 (Help learns where it falls short), 155 to 158 (larger screen and text, the reader line), 194, 195, 197 (Quill with HTML, EPUB, PDF), 733 F1 and 734 manual first parts, 821 Notes | see [PROGRESS.md](PROGRESS.md), rounds 3 to 9 | about 184 of 5 350 pm (about 3.4 %) | ahead of the plan: Quill (planned for April 2027) has its first part; the video *Learn with Neo* still waits for January |
| 25 December 2026 (5 % milestone) | 733 F1 and 734 manual inside Quill, NeoFilm, Gramophone and the Tester window (F1 and F2), Quill and NeoFilm manuals, LEARN QUILL, LEARN ROOM, LEARN GRAMOPHONE | see [PROGRESS.md](PROGRESS.md), rounds 10 to 60 | about 268 of 5 350 pm (5.0 %) | ISO S-180; the Tester holds all 952 open test tasks in one window; the video *Learn with Neo* still waits for January |

## Serbian angle

The tone of *Računari u vašoj kući* (1984), whose step-by-step texts taught a generation to build the Galaksija at home, is the model for the manual and the video (the Galaksija only as history, never as a predecessor of Neo). Lessons follow the primary-school informatics curriculum; everything in Latin and Cyrillic. Channels for teachers (Serbian informatics teachers' groups and forums) are listed in the promotion plan and used only with the owner's go.

Inspired by: the BBC Computer Literacy Project and the BBC Micro in schools (BBC, United Kingdom, 1981), Apple II in classrooms and MECC (United States, 1978 and later), Scratch and its online-free desktop editor (MIT, 2007 and later), Veyon (2017, earlier iTALC 2004).

Steps (23 December 2026): the bridge to a school server (Moodle, Nextcloud) is step **1028** in 1.1, [ROADMAP-1.0.md](ROADMAP-1.0.md).
