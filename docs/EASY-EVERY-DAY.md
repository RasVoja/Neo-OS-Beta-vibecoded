# Easy every day: the usability rule and what the bundled programs still make hard

**English** · [Srpski](EASY-EVERY-DAY.sr.md) · Plan, 23 December 2026. Documentation only, nothing is coded.

The owner asked (23 December 2026): *"How do we further improve the ease of use, the look and the usability of the OS on the base we have?"* and, after the eight ideas, *"Implement them all and suggest as a rule. And about productivity of what is bundled in OS?"* This page has three parts: the rule, the checklist every new feature is held to, and a review of the programs Neo ships for the everyday jobs that still take one click too many. The steps themselves are in [ROADMAP-1.0.md](ROADMAP-1.0.md): **1222 to 1231** (ease of use, adopted) and **1232 to 1247** (everyday productivity, adopted).

## 1. The rule

**Every new feature brings one end-user improvement and one customisation improvement** (the owner, 23 December 2026). A step is not written down until it says, in one line each:

| Line | Question it answers | Example (step 1229) |
| --- | --- | --- |
| **End user** | What gets easier for the person who never opens Prefs? | Sees a look on the real desk before keeping it |
| **Customisation** | What can a person change, script or switch off? | Countdown length, side-by-side view under *Expert*, `LOOK TRY` in Neo DOS and Neo BASIC |

It sits next to the earlier rules of the same day (every proposal recommends end-user and customisation improvements, PR #301; easy on top, power underneath, PR #303) and makes them concrete: each new step is checked against the ten points below. Like those rules it adds no steps of its own.

## 2. The ten-point checklist "Easy every day"

A new feature passes when it answers each point, or says why the point does not apply.

| # | Point | Step that builds it | Check |
| --- | --- | --- | --- |
| 1 | **Smart default**: works without a question; Neo picks from the computer and says what it picked | 1222 | Nothing asked that the PC can tell |
| 2 | **Expert switch (Stručno)**: advanced options hidden until *Expert* is on, in every program | 1223, 1230 (with 1217) | No expert option in front by default |
| 3 | **Readable**: follows the one text-size and contrast slider | 1224 | Works at 200 % and in high contrast |
| 4 | **Quiet**: follows the one *Quiet* switch for sounds, motion and notifications | 1225 (with 922) | No sound or motion of its own when Quiet is on |
| 5 | **One progress language**: waits are shown with the system's progress bar and job list | 1226 | Cancel and *Go on in the background* always there |
| 6 | **Plain words**: every message says what happened and one next step, Serbian and English | 1227 (with 923) | Passes the *Plain words* check |
| 7 | **Findable**: its commands, settings and help appear in Win+Space, typos forgiven | 1228 (with 921) | Found by its Serbian and English name |
| 8 | **Preview**: a look, sound or bigger change is shown before it is kept | 1229, 1231 | *Keep / Go back*, or a list of what will change |
| 9 | **Undo**: what it changes can be taken back with Win+U | 920 | Shows in the undo list |
| 10 | **Three ways**: reachable from the GUI, Neo DOS and Neo BASIC, with a graphical output | the rule of 18 December 2026 | A menu item, a command and a statement |

Serbian angle: the switch is called *Stručno* in Serbian, every message is written first in Serbian (Latin and Cyrillic), search understands *gramofon*, *грамофон* and *gramfon* alike, and the Win key is called the Win key everywhere.

## 3. Everyday productivity of the bundled programs

What a person does every day with what Neo ships, and where it still takes one click (or one dialog, or one program) too many. *Today* is the plan as it stands on main and in the open pull requests; steps already planned are not repeated (Clips clipboard history, quick capture Win+D of 821, in-place editing in Cabinet 793, Quick panel 991, undo 920, one search 921).

| Program | Everyday job | Today | One click too many | Step | Version |
| --- | --- | --- | --- | --- | --- |
| Quill (Pero) | Write a note or a letter and find it tomorrow | Open, write, Save as, pick a folder, a name | The first Save dialog; finding yesterday's file | **1232** write without saving, reopen where you stopped | 1.0 |
| All programs, Neo menu | Go back to what I was doing | Open the program, then File › Open, then the folder | No recent files per program, no *Continue* across programs | **1233** *Continue*: recent files on the Bar and in the Neo menu | 1.0 |
| All programs, Cabinet | Send this to someone or somewhere | Save, open Letter, attach, find the file | Each target is its own program | **1234** one *Send to…* everywhere | 1.0 |
| Cabinet | Shrink photos for mail, make a PDF of scans, join PDFs, zip, rename by date | Open NeoPhoto, Reader or Neo DOS for each | A program for each small job | **1235** quick actions on a selection | 1.0 |
| Screen picture (898) | Take a picture of the screen, mark it, send it | Win+Shift+P saves a file; then open NeoPhoto | No mark-and-send right after the picture | **1236** thumbnail with *Mark*, *Copy*, *Send to…* | 1.0 |
| Clips, every program | Paste text without its formatting | Paste, then clean up | No plain paste everywhere | **1237** Ctrl+Shift+V plain paste, Clips in every program | 1.0 |
| Voyager (Putnik) | Download a file and open it; keep a page to read later | File lands in Downloads, then open it by hand | Downloads do not go to the right program | **1238** downloads through Plumber, *Send page to Quill or Reader* | 1.0 |
| Gramophone (Gramofon) | Play a folder; go on with an audiobook or podcast | Add the folder to the library first; the place is lost | No *Play* on a folder, no remembered place | **1239** *Play* from Cabinet, resume position | 1.0 |
| Album, NeoPhoto | Get the new photos off the phone or the card | Open Cabinet, copy, make folders, skip duplicates | No one-click import of only what is new | **1240** *Import new photos* | 1.0 |
| Cinema | Go on with a film, with subtitles; keep one scene | Find the place again; load subtitles by hand; NeoFilm for a cut | No resume, no automatic subtitles | **1241** resume, subtitles found by themselves, *Keep this part* | 1.0 |
| Caretaker (Domar) | Find out why the PC is slow and fix it | Open Caretaker, sort, find the program | The Bar's Meter does not lead to the cause | **1242** click the Meter: the culprit with *Pause*, *End*, *Full throttle* | 1.0 |
| Neo DOS | Repeat yesterday's command; type a long path | Up arrow many times; type the path | No history search, history lost on restart, no path from Cabinet | **1243** Ctrl+R, kept history, Tab with templates, drag a file into the shell | 1.0 |
| Whole system | Remember the keys of a program | Look in Help | No overview of keys | **1244** hold the Win key: the keys of this program | 1.0 |
| Letter (Pismo), Calendar | Turn a mail into a meeting or a task; answer later | Copy the date, open Calendar, type it again | No mail-to-event, no snooze, no templates | **1245** mail to event or task, *Remind me later*, templates, today at the clock | 1.1 |
| Keyring, Voyager, Letter | Log in; type a one-time code | Open Keyring, copy, paste; phone for the code | No autofill, no codes in Keyring | **1246** autofill and one-time codes (TOTP) | 1.1 |
| DreamCatcher, Brain, Calendar, Letter | See the day's tasks in one place | Three programs | No *Today* view | **1247** the *Today* board on a tile | 1.1 |

Not found to be a gap, because a step already covers it: clipboard history (Clips), quick notes (Win+D, 821), crop, rotate and trim inside Cabinet (793), Prefs of the open program (992), one search (921), undo (920), NeoFilm Simple's *Make a video from these* (1092), *Full throttle* (1210, PR #302), window placement (Stack and Tile, [ADVANCED.md](ADVANCED.md)).

**Sizes (estimates):** 1232 to 1244 in 1.0 = **8.25 pm**; 1245 to 1247 in 1.1 = **3.25 pm**; together **11.5 pm**. Adopted by the owner on 24 December 2026 (*"Build it in and close."*).

## 4. What the person notices, and what they can change (1232 to 1247)

| Step | End user | Customisation |
| --- | --- | --- |
| 1232 | Writes and closes; the text is just there tomorrow | Folder, naming pattern, autosave off per document, *Save as* still in the menu |
| 1233 | One click back to the last work | How many files, which programs, clear the list, private mode keeps no list |
| 1234 | *Send to…* gives the usual place as the first button | Order of targets, own targets (a folder, a script), PDF or original |
| 1235 | Small jobs without opening a program | Own quick actions as Neo DOS scripts in `S:actions/`, sizes and presets |
| 1236 | Picture, arrow, send, in five seconds | Thumbnail on or off, how long, default target (GRAB TO) |
| 1237 | Pasted text looks like the rest | Plain paste as the default per program |
| 1238 | A downloaded file opens where it belongs | Rules per file type in Plumber, always ask, a downloads folder per site |
| 1239 | Press *Play* on a folder; the book goes on where it stopped | Which kinds remember the place, how many seconds back on resume |
| 1240 | Plug in the phone, press one button | Folder pattern (year/month), keep or remove from the card, skip videos |
| 1241 | The film goes on, subtitles in the right script | Subtitle script (Latin or Cyrillic), size, resume on or off |
| 1242 | The slow program is named, with a fix button | What the Meter shows, the click action, ignore list |
| 1243 | Yesterday's command is three keys away | History size, private commands, completion style |
| 1244 | The keys are on screen when needed | Hold time, own key sheets, off |
| 1245 | A mail becomes a meeting in one click | Templates, snooze times, which calendar |
| 1246 | Logging in is one click | Which sites, ask before filling, codes only on this PC |
| 1247 | The day on one tile | Which sources, what counts as today, the tile's size |

Serbian angle: dates in mails are understood in Serbian (*u petak u 10*, *23. decembra*), subtitles follow the chosen script, file names keep *č, ć, š, ž, đ*, and *Pošalji…* is written first in Serbian.

## 5. Joining what Neo already has (steps 1484 to 1493, 31 December 2026)

The owner asked (31 December 2026) whether there is more synergy between the features for easier use, and adopted all ten answers (*"Saglasan, primeni"*). The finding: the biggest gain now comes from **joining** features, not adding them. The steps are in [ROADMAP-1.0.md](ROADMAP-1.0.md).

| Step | What it joins | New or a join | Version |
| --- | --- | --- | --- |
| 1484 | One Quiet ladder: Normal, Quiet, Focus, Game (991, 1225, 1185 to 1187, 922) | join | 1.0 |
| 1485 | One *Go back* timeline (920, 1202, Time Traveller, 1194, 880, 1212, 1356) | join | 1.0 |
| 1486 | Notifications with a history *What I missed* and buttons | new | 1.0 |
| 1487 | *Someone help me*: remote help for the family, watch first (786) | new | 1.1 |
| 1488 | *Who is this computer for?* Child, Adult, Older person, Expert (1222) | new | 1.0 |
| 1489 | Name and job: *Gramophone · music*, search by job | new | 1.0 |
| 1490 | One person everywhere: a small *People* list for *Send to…*, Letter, Talk | partly new | 1.0 |
| 1491 | Continue after a restart on one card (697, 698, 1233) | small join | 1.0 |
| 1492 | Updates without thinking: daily check, apply at shutdown, *What is new* (279, 280, 1194, 765) | small join | 1.0 |
| 1493 | The ease test with real people: ten everyday jobs and a click budget in CI | new | 1.0 |

Point 11 of the checklist (from now on): **one concept, one place**. A new feature that does something an existing control already does (be quiet, go back, search, settings) joins that control instead of adding a second switch. **1.0 grows by 6.5 pm, 1.1 by 1.5 pm.**

## 6. Fewer distractions, more work and learning (steps 1580 to 1593, 31 December 2026)

Second synergy pass (the owner: *"Upiši u roadmap i features"*, write it into the roadmap and features). Models: the educational expectations of film and TV before Hollywood (BBC Reith, 1927: *inform, educate, entertain*) and of home computers in the 1970s and 1980s (`READY.`, a book with exercises, listings from magazines). The steps are in [ROADMAP-1.0.md](ROADMAP-1.0.md).

| Step | What | Builds on | Version |
| --- | --- | --- | --- |
| 1580 | A page has an end, nothing starts by itself, offline *Read later* | 894, 1512 | 1.0 |
| 1581 | Notifications in batches, no red counters | 1484, 1486 | 1.0 |
| 1582 | *"What are you doing today?"*: work in one click | 1488, 1185, 1233 | 1.0 |
| 1583 | Work and break clock | 1484 | 1.0 |
| 1584 | *My day on the computer*, local only | 1489, 1583 | 1.1 |
| 1585 | *Offline* and the *Works without internet* label | 1193, 748 | 1.0 |
| 1586 | The `READY.` screen | 1488, 1200 | 1.0 |
| 1587 | *The book that comes with the computer*, with exercises | 734, 747 | 1.0 |
| 1588 | Monthly *Neo Magazine* | 754, 747 | 1.1 |
| 1589 | *Watch and learn* in Cinema | 1241, 749 | 1.1 |
| 1590 | *Fun with taste*: labels and a gentle reminder | 1484, 879 | 1.0 |
| 1591 | *Small office*: templates in Quill | 1232, 766 | 1.0 |
| 1592 | Exam mode / one program | 745, 911 | 1.1 |
| 1593 | Rule 12 *"No bait"* and a CI check | 1493 | 1.0 |

Point 12 of the checklist (from now on): **no bait**. No program has an endless feed, content that starts by itself, red counters or rewards for coming back every day; fun is allowed and welcome, but it has an end. **1.0 grows by 10.75 pm, 1.1 by 4.5 pm.**

## 7. Neo in the background (steps 1714 to 1725, 31 December 2026)

Adopted as proposed; details in [BACKGROUND-ASSIST.md](BACKGROUND-ASSIST.md) and the ROADMAP-1.0 section of the same name.

| Step | What | Joins | Version |
|---|---|---|---|
| 1714 | Background helpers window | 779, 206-209 | 1.0 |
| 1715 | One set of rules for suggestions, 3 a day | 1215, 1186, 795, 1582 | 1.0 |
| 1716 | Do with this on any selection | Map addresses, 792 | 1.0 / 1.1 |
| 1717 | Ready jobs gallery | 795, 983, 984 | 1.0 |
| 1718 | You do this often | 816 | 1.1 |
| 1719 | The faster way, key tips | 853, 897, 1244 | 1.0 |
| 1720 | Commands of this program | 921, 1702, 725 | 1.0 |
| 1721 | Ready before you click | 919 | 1.0 / 1.1 |
| 1722 | Chores while idle | 835, 698 | 1.0 |
| 1723 | The Task carries its own | 791 | 1.1 |
| 1724 | Focus filters per program | 1185, 1484 | 1.1 |
| 1725 | Rule 13 and a CI check | 919, 1593 | 1.0 |

Point 13 of the checklist (from now on): **on the list**. Anything that runs in the background registers in *Background helpers* (1714) with a name, a purpose and a cost, can be switched off, and every suggestion it makes says *why*.
