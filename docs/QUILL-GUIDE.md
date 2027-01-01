# Quill: guide and strengths

*Serbian: [QUILL-GUIDE.sr.md](QUILL-GUIDE.sr.md). Written 31 December 2026. The full list of keys and commands is the manual, [manual/QUILL.md](manual/QUILL.md); this guide says what Quill is good at and how to get the most out of it. Promo text: [QUILL-PROMO.md](QUILL-PROMO.md).*

![Quill on the page](img/quill/quill-page-en.png)

Quill (SR *Pero*) is Neo's own writing program: a small word processor that opens Word and LibreOffice documents itself, in Rust, with no LibreOffice inside, and still keeps a plain note as a plain note. Easy on top: a white page to write on. Power underneath: the same file from Neo DOS, its styles, its exports.

**How to read this guide.** Everything marked **Today** is in main and in the ISOs from S-188 on (steps 1600 to 1611 coded in round 100, the file window in round 107; tried in the virtual machine and on the test PC). Everything marked **Plan** is an adopted roadmap step that is **not coded yet**; its step number is given. Nothing here adds a step.

## 1. Quill in five minutes (Today)

| You want to | Do this |
| --- | --- |
| Start writing | Neo menu › Programs › *Quill*, or the **+** button for a template: letter, official letter (*dopis*), CV, school paper (*seminarski*), invoice, invitation, recipe |
| Open a Word or LibreOffice file | double-click it (also on a USB stick), or F3: a window with all disks on the left |
| Make it look good | mark words, pick a font, size, **B**, *I*, colour on the *Home* tab; the first list there is the style (*Title, Heading 1*); a style set (*Classic, Book, Modern, Typewriter, Serbia*) changes the whole document |
| See the page as it will print | F5: *Page* (paper), *Draft* (quick writing), *Marks* (what is in the file) |
| Send it to someone | Ctrl+E: PDF, Word, LibreOffice, EPUB, HTML, Print |
| Save | Ctrl+S, or Esc (saves and closes) |
| Find a command | **Today** (round 124): Alt+Q, then *margins*, *font 14* or *zoom 150*, Enter |
| Show it to a class | **Today** (round 124): *View › Slides*: every Heading 1 is a slide; a PDF for the teacher with `QUILL SHOW <file> PDF` |
| Learn it | `LEARN QUILL`: five steps on a practice copy, the last card shows the same from Neo DOS; `LEARN SLIDES` |

**Recommendation for the end user:** start from a template and the *Serbia* or *Classic* style set; switch to *Draft* (F5) when you only want to get the words down, and back to *Page* before you send it.

## 2. Strengths: what Quill does that few writers do (Today)

| # | Strength | What it means for you | Serbian angle | Recommendation for the end user |
| --- | --- | --- | --- | --- |
| 1 | **Word and LibreOffice without LibreOffice** | `.docx` and `.odt` open and save in Quill itself with fonts, colours, tables, pictures, header and footer | Serbian style names such as *Naslov 1* are understood; documents from offices and schools open as they are | Double-click a document from work or school; if Quill says something was left out (comments, columns), the original is kept once as `<name>.orig.docx`, send that one back if you need those parts |
| 2 | **Honest about what it cannot keep** | on opening, Quill counts what it does not know (comments, text boxes, tracked changes) and tells you, instead of losing it quietly | — | Read the one line Quill shows on opening; it tells you whether the document is safe to edit in Quill |
| 3 | **A note stays a note** | a plain note stays Markdown, readable in Neo DOS `TYPE` and in any editor; only when you add a font, colour or page does Quill keep an `.odt` beside it, and it says so | — | Write quick notes freely; nothing is locked into one program |
| 4 | **Three views of one file (F5)** | *Page* as printed, *Draft* for speed, *Marks* shows what is really in the file (like WordPerfect's *Reveal codes*) | — | When formatting does something strange, press F5 until *Marks* and look |
| 5 | **Serbian on the page** | justified text is hyphenated by Serbian rules; fonts with Latin and Cyrillic; „Serbian quotes” in the symbol picker (Ctrl+P); `CONVERT <file> TO CYR` or `TO LAT` switches the script | templates for *dopis* and *seminarski rad*, the *Serbia* style set, the date as *31. decembar 2026.* | Use justified text with no fear of ugly gaps; for official mail start from the *Official letter* template |
| 6 | **Help without a model (F8)** | a card beside the text with its key sentences, the dates in it (a click puts one into *Today*), related files and the next step; no cloud, no AI, nothing leaves the PC | finds Serbian dates such as *5. januara* | Press F8 on a long letter or contract to see the deadlines it names, and put them into *Today* with one click |
| 7 | **Undo on Ctrl+U, redo on Ctrl+R** | not Z and Y, because those two swap places between the Serbian and the English keyboard | made for people who switch layouts every day | Learn Ctrl+U once; it is in the same place on every layout |
| 8 | **Mouse alone or keyboard alone** | every button has a key; F6 and the arrows walk the tabs and their buttons; right click shows the menu for the place you clicked | — | Use the buttons at first, read the key in the menu, and the keys come by themselves |
| 9 | **The same Quill in Neo DOS** | every function is also a command: `QUILL EXPORT letter.odt PDF`, `QUILL COUNT`, `QUILL STYLE`, `QUILL PAGE A4 MARGINS 2.5`, `QUILL TABLE 3x4`; scripts can make a hundred letters | Serbian command names too (`PERO OTVORI`) | Leave this for later; when you do the same thing for the tenth time, ask for it as a script |
| 10 | **PDF that looks like the page** | the PDF carries its own fonts and its words can be searched; also EPUB, HTML and a print job for a LaserJet (`.pcl`) | — | Send PDFs to offices that want "a file that cannot change"; send `.docx` to people who will edit it |
| 11 | **Quick writing without a name** | `QUILL WRITE <text>` keeps a note in `DH0:Documents/`, named from its first line; `QUILL LETTER`, `QUILL MAIL`, `QUILL MAP` | — | Use `QUILL WRITE` for a thought you want to keep in two seconds |
| 12 | **Private by design** | no account, no cloud, no ads; your documents live on your disk | — | Back up `DH0:Documents/` with Time Traveller; that is all Quill needs |

Inspired by: Word for Windows (Microsoft, PC, 1991), WordPerfect 5.1 *Reveal codes* (PC, 1989), Final Writer (SoftWood, Amiga, 1993), Wordworth (Digita, Amiga, 1991), Markdown (John Gruber, 2004), Typora (2016), PageBasics (BasicWorks, MorphOS, 2026), Pandoc (John MacFarlane, 2006), Amiga datatypes (Commodore, 1992).

## 3. Quill and DreamCatcher

DreamCatcher is the hub where a piece of work starts and ends. What already ties it to Quill today is small; the board itself is a plan.

| What | Status | How it works | Serbian angle | Recommendation for the end user |
| --- | --- | --- | --- | --- |
| Quick capture, **Win+D** | **Today** (step 821) | Win+D anywhere, type a note; it lands in DreamCatcher's *Inbox* (`DH0:dreamcatcher/inbox.md`), which Quill opens as an ordinary note | `NOTE FIND casa` finds *čaša* and *Чаша* | Catch the idea with Win+D, write it out later in Quill |
| Dates from a document into *Today* | **Today** (step 1428) | F8 in Quill lists the dates the text names; a click puts one into *Today*; `ASSIST NOTES ADD` does the same for notes | dates written the Serbian way (*5. januara*) are found | Use it on letters from the bank, school or the municipality |
| A task tied to a document | **Today** | `TODAY ADD Send the report WITH DH0:Documents/report.odt`; `TODAY OPEN 1` opens the document | `DANAS DODAJ` | Tie every "write this" task to its file, so the file is one click away |
| Outline from a map into Quill | **Plan** (DreamCatcher's part of steps 174 to 189, row 7 of the coding order) | a mind map turns into an outline; Quill opens it as the skeleton of a document, with the headings in place | — | When it comes: plan a school paper on the board, write it in Quill |
| Headings back to the board | **Plan** (same steps) | the headings of a document go back to the board as nodes | — | Keep a long text and its plan in step |
| The corkboard in the 2.5D Room | **Plan** (1248, corkboard part) | a Quill document is a notebook on the desk of the Room, a card on the corkboard | the *Room from '85* with a Galaksija | — |
| The Brain learns your writing | **Plan, 1.1** (816 to 831, 897, 905 *My words*) | local memory, no model: your words for the spelling check, your usual templates; never changes the program | Serbian *My words* list | — |

## 4. Quill and LibreOffice

Quill is **not** built on LibreOffice and does not need it. LibreOffice comes later for the hard cases: large spreadsheets, presentations, documents with tracked changes and macros.

| What | Status | Step | Recommendation for the end user |
| --- | --- | --- | --- |
| DOCX and ODT in Quill itself | **Today** | Quill's half of 766 | everyday letters, school papers, CVs: Quill is enough |
| RTF | **Yes** (round 119) | step 1667, an add-on in `LIBS:filters/` | opens and saves like a `.docx` |
| QL Quill, WordStar, ProWrite, Amiga text, YUSCII | **Yes, reading** (round 119) | step 1668; from Wordworth and Final Writer the words only | goes on as `.odt`, the original stays |
| Old binary Word `.doc` | **Not yet** (not in 1668, which covers the older programs) | Quill says today that it cannot read it yet and what to do | ask the sender for `.docx` or PDF |
| *Convert to…* through headless LibreOffice and Pandoc | **Plan** (1338: `CONVERT <file>` and `CONVERT TO HTML` are coded, the LibreOffice part is not) | 1338 | — |
| *Open in LibreOffice* for what Quill cannot keep | **Plan** | 766, with the Linux box | — |
| LibreOffice with the Neo face (Neo style, menus, file window, Serbian templates in both scripts) | **Plan, 1.1** | 1090 | for spreadsheets and presentations, when it comes |
| Full native Neo office over LibreOfficeKit | **Plan, 1.1** | 1026 | — |

**The point:** what you write in Quill is ODT or DOCX, so the same file opens in LibreOffice and Word on any other computer, today and later. Nothing has to be converted when LibreOffice arrives.

## 5. What Quill does not do yet (Today's limits)

| Limit | When it goes | Recommendation for the end user |
| --- | --- | --- |
| the size of a document | **Today** (round 112): up to 4 MB of text in the window | — |
| slides with the speaker's notes on a second screen | Neo has no second screen yet | the notes stand in a strip on the same screen (N) |
| bold and italics | **Today** (round 120), 1686 the font's real faces | Programs › *Fonts* shows which font has which face; where one is missing, Quill thickens or leans the plain one |
| Neo does not send a job to the printer by itself | **Plan**, 708 to 711 (HP LaserJet) | export to PDF and print from a phone or another PC, or copy the `.pcl` |
| comments, columns, track changes | **Plan, 1.1**, 1612 and 1613 | keep the `.orig.docx` Quill saved and send it back |
| real footnotes in DOCX/ODT (today: text at the end with a raised number) | **Plan** | fine for school papers; for a thesis check with your professor |
| pictures dragged from Cabinet | **Plan** | use the picture button |
| the window waits like a dialog (Neo DOS goes on after it closes) | **Plan** (Neo Kit window, 617 to 619) | — |

## 6. What comes next for Quill (Plan, adopted)

| Block | Steps | What you will get | Version |
| --- | --- | --- | --- |
| Word-processor tradition | 1660 to 1668 | big documents, *Show codes* (Alt+F3), F9 command line and key sets (Neo, Word, WordPerfect), quick correct, phrases and synonyms, writing mode (F11), macros as Neo BASIC, formats as LIBS: filters | 1.0 |
| Modern look and fonts | 1675 to 1690 | **Today** (rounds 120 to 124): tabs and side panel, the page as paper, a look before choosing, *Tell Quill* (Alt+Q), smooth fonts, fine typesetting, charts, slides | 1.0 |
| Bigger office | 1612, 1613, 1669 to 1673, 1691 | track changes, comments, columns, form letters, live tables, grammar, formulas, citations, PPTX/ODP | 1.1 |
| Writing together | 1674 | two people in one document on the local network | 1.2 |

Order and sizes: [ROADMAP-1.0.md](ROADMAP-1.0.md), section *Quill as a small Word*, and [QUILL-WORD.md](QUILL-WORD.md); steps 1660 to 1691 are described in the Quill tradition review (docs/QUILL-TRADITION.md, PR #414).
