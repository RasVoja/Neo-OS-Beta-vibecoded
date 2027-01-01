# Quill: manual

[Srpski](QUILL.sr.md) · What Quill is good at, with DreamCatcher and LibreOffice: [QUILL-GUIDE.md](../QUILL-GUIDE.md)

Quill is the writing program, a small word processor: plain text (`.txt`), Markdown (`.md`), HTML (`.html`), LibreOffice (`.odt`) and Word (`.docx`). The kind comes from the file's name. Easy on top: paper to write on. Power underneath: the same file from Neo DOS, its styles, its exports.

![Quill on the page](../img/quill/quill-page-en.png)

In Neo DOS the same chapter is `MANUAL QUILL`; a lesson is `LEARN QUILL`; the short help is F1 in the window or `HELP QUILL`.

## User guide

| Task | How |
| --- | --- |
| Start a document | Neo menu › Programs › Quill, or `QUILL OPEN DH0:Documents/letter.md`; the **+** button on the strip has templates: letter, official letter, CV, school paper, invoice, invitation, recipe. Its last row saves this document as your own template (`DH0:Templates/`) |
| Write | Type on the page as on paper; Enter starts a paragraph (or the next item). Serbian letters work with the Serbian keyboard layout. F5 goes through three views: *Page* (paper, real fonts, header), *Draft* (quick writing, one font) and *Marks* (what is in the file) |
| Letters | Mark words, then pick a font, a size, **B**, *I*, U, a colour or the marker on the strip; with nothing marked, it is for what you type next. The fonts with the system have Serbian Latin and Cyrillic (Caladea only Latin); put your own `.ttf` files in `DH0:Fonts/`. Bold and italics are made from the font's regular letters |
| Styles | The first list on the strip (*Text, Title, Heading 1 to 3, Quote, Note, Code*) changes the whole paragraph, or every marked one. A set at the bottom of the list (*Classic, Book, Modern, Typewriter, Serbia*) changes the whole document at once |
| Paragraphs | Four alignment buttons; the paragraph button (next to the picture) has line spacing, space before and after, indents and a new page. Pull the triangles on the ruler for indents; a click on the ruler sets a tab stop, pull it down to take it off. Justified text is hyphenated by Serbian rules |
| Tables | The table button opens a grid: click how many cells. Tab goes to the next cell, and from the last one makes a new row. Inside a table the same button has rows, columns, merging and borders; pull the line between two columns with the mouse |
| Pictures | The picture button asks for the file (PNG, JPEG or QOI, `DH0:Pictures/cat.jpg`). Click the picture and pull a corner; the same button has left, right, in line and the caption |
| Page | The sheet button: A4, A5 or Letter, portrait or landscape, margins, header and footer (a double click on the header opens it too). `{page}`, `{pages}` and `{title}` fill themselves in; a bar `\|` parts left, middle and right |
| Zoom and count | Bottom right is the zoom, Ctrl and the wheel do the same. Bottom left are the page and the words; a click opens the count of characters and paragraphs |
| Links | Mark the words, Ctrl+K, type the address, Enter. On a link the status line shows its address, and Ctrl+K changes it (an empty address takes the link off) |
| Move | Arrows, Home, End; Ctrl+Home and Ctrl+End to the beginning and the end; the mouse wheel scrolls |
| See the marks | F5 until *Marks*: the file's own text. There, on every line except the cursor's the marks are hidden |
| Save | Ctrl+S, or Esc, which saves the changes and closes the window. A plain note stays `.md`. Once it has a font, a colour or a page of its own, it is kept as `.odt` beside it, and the note stays as it was; Quill says so. A `.docx` stays a `.docx` |
| Open a Word or LibreOffice document | Double click it, `OPEN letter.docx`, or `QUILL OPEN letter.docx` (also `.odt`): fonts, colours, tables and pictures come with it. Its pictures are in the folder `letter.files/` beside it while you change it; saving puts them back |
| Make a Word or LibreOffice file from a note | The Export button (Ctrl+E), F4 (*As…*) with a name ending in `.docx` or `.odt`, or `QUILL SAVE note.md AS DOCX` |
| Make a PDF, an e-book or a web page | The Export button, or `QUILL EXPORT letter.odt PDF` (or `EPUB`, `HTML`). The PDF looks as the page does, carries its own fonts, and its words can be found |
| Print | Export › *Print*, with a preview: pick the pages, then a PDF or a job for a LaserJet (`.pcl`, 300 or 600 dots). Neo does not send the job to the printer by itself yet |
| Write quickly without a name | `QUILL WRITE <text>`: kept in `DH0:Documents/`, named from the first line |
| An official letter, a mail, a map link | `QUILL LETTER`, `QUILL MAIL … TO …`, `QUILL MAP <file> "<place>"` |

## Reference

| Command or key | What it does |
| --- | --- |
| `QUILL OPEN <file> [PAGE\|DRAFT\|MARKS]` (SR `PERO OTVORI`) | the writing window, in one of its three views |
| `MENU SET QUILLVIEW PAGE\|DRAFT\|OFF` | how Quill opens documents (OFF: the marks); also Prefs › Language and keyboard › *Quill shows*, with the style set and the ruler (cm or inches) below it |
| `QUILL FONTS`, `QUILL FONT <file> "PT Serif" 12` | the fonts there are; the font of a document's text |
| `QUILL STYLE <file> H1 size=20 color=#2040a0 .b` | one style of a document; `QUILL STYLE <file>` lists them |
| `QUILL STYLE <file> SET BOOK`, `QUILL STYLE DEFAULT BOOK` | a set for this document, and for new ones |
| `QUILL PAGE <file> A4 LANDSCAPE MARGINS 2.5 HEADER "a \| b \| c"` | paper, margins in cm, header; FOOTER the same |
| `QUILL TABLE <file> 3x4` | a table at the end |
| `QUILL COUNT <file>` | pages, words, characters, paragraphs |
| `QUILL STATS [<file>]` (SR `PERO STANJE`), Neo BASIC `QUILLSTATS "<file>"` | how big the document is and how long Quill needs to open it; with no file, a book of 300 pages made for the measurement |
| F9, or right click › *All commands…* | the command line: 24 commands, one letter each; arrows and Enter work too, the row below says what the command does and what you type next. F2 hides that row, Esc closes |
| F9, K (*Keys*) | the keys you know: 1 *Neo*, 2 *Word*, 3 *WordPerfect*, 4 *QL Quill*. Enter on a row and the next key you press does that action; Delete takes your key off. Quill asks for the set once, in a row at the bottom |
| `QUILL KEYS NEO\|WORD\|WP\|QL` (SR `PERO TASTERI`), Neo BASIC `QUILLKEYS "WP"`, Prefs › Language and keyboard › *Quill: keys as in* | the same choice |
| `QUILL KEYS LIST`, `QUILL KEYS SET ctrl+d=footnote`, `QUILL KEYS CLEAR` | every key and its action; one key of your own (kept in `DH0:quillkeys.txt`); without your own |
| quick correct, while you type | `"a"` becomes “a” (or „a“), `--` a dash, `...` three dots, `(c)` ©, `->` an arrow; a capital after a full stop; common slips (`nebi` → `ne bi`, `teh` → `the`; in a question that begins with it, `dali` → `da li`). The note at the bottom says what changed; Ctrl+U takes back only the correction. Nothing is corrected inside code |
| F9, I (*Quick fix*) | switch it or a single rule off, choose the quotes (Tab), add a pair of your own: the wrong word, a space, the right words, Enter. Delete removes the pair |
| `QUILL FIX ON\|OFF\|LIST`, `QUILL FIX ADD teh the`, `REMOVE teh`, `DASHES OFF`, `QUOTES SR\|EN`, `TRY "a -- b"` (SR `PERO ISPRAVLJAC`), Neo BASIC `QUILLFIX 0`, Prefs › Language and keyboard › *Quill: quick correct* | the same; your pairs are in `DH0:quillfix.txt`, and `dali = dali` leaves a word alone |
| `;;name` and a space, or F9, 5 | a phrase: text kept under a name. Ready: `;;dear`, `;;regards`, `;;today` (the date), `;;postovani`, `;;pozdrav`, `;;danas`. Mark your own text, F9, 5, type a name, Enter: it is kept. In the list a letter goes to the next one that begins with it, Delete puts yours in the Bin |
| `QUILL PHRASE LIST`, `QUILL PHRASE ADD tel "011 123"`, `ADD sign FROM ram:s.md`, `SHOW tel`, `DELETE tel` (SR `PERO FRAZA`) | the same; the phrases are Markdown files in `DH0:Phrases/`, `[DATE]` in one becomes today's date |
| right click on an English word › *Synonyms…*, or F9, 6 (Shift+F7 in the Word set) | other words of the same meaning; Enter or a click puts one in the place of the word, in its form (*walked* → *…ed*) and with its capital. The thesaurus is English only; a Serbian one is planned for 1.1 |
| `SYNONYM quick` (SR `SINONIM`), Neo BASIC `SYNONYM$("quick")` | the same words in Neo DOS |
| F11, or F9, 7 (*Writing mode*) | the page over the whole screen; the line you write stays in the middle, the other paragraphs fade, and notifications wait (Focus). In the quiet row at the bottom a click changes the typewriter sound, the paper (white, cream, night), the fading and the goal of words for today. F11 or Esc brings the window back as it was |
| `QUILL WRITE MODE letter.odt`, `ON\|OFF`, `SOUND ON`, `PAPER WHITE\|CREAM\|NIGHT`, `FADE OFF\|LIGHT\|STRONG`, `GOAL 500`, Neo BASIC `QUILLWRITE 1`, Prefs › Language and keyboard | the same; `ON` means that Quill always opens this way. The goal only counts words: no streaks and no reminders |
| F9, 8 (*Macro*) | record what you do: Enter on *Record a new macro*, do it, then the red *REC* (or F9, 8) and a name. In the list Enter plays a macro, T gives it a key, Delete puts it in the Bin. Keys and what you pick in lists (font, style, table) are kept; the place you click with the mouse is not, so move in the text with the arrows |
| `QUILL MACRO LIST`, `SHOW name`, `PLAY name letter.md`, `RECORD name letter.md`, `KEY name ctrl+m`, `DELETE name` | the same. A macro is a Neo BASIC program, `DH0:Macros/name.bas`, so it can be changed and given a loop |
| `ADDRESS QUILL "bold"` in Neo BASIC | one command for Quill: every action of `QUILL KEYS LIST`, `type words`, `enter`, `go right 3`, `mark wordright`, `font Inter`, `size 14`, `colour #c00020`, `style Heading 1`, `table 3x4`, `phrase regards`, `open other.md` |
| Alt+F3, or right click › *Show codes* | a strip under the page with a coloured tag for every format, `Bold`, `Centre`, `Size 16`. Click a tag or go to it with the arrows (up and down: another paragraph): Delete removes it and the words stay, Enter or a second click opens the list that changes it, Esc goes back to the text. Alt+F3 again, or ×, closes the strip |
| `QUILL CODES ON\|OFF` (SR `PERO OZNAKE`), Neo BASIC `QUILLCODES 1`, Prefs › Language and keyboard › *Quill: codes under* | Quill opens with the strip, or without it |
| `QUILL CODES <file>` | prints the text with its codes |
| Right click › *Properties…*, or a click on the word count | pages, words, letters, paragraphs, reading time, size and how long opening took |
| `QUILL PRINT <file> [PAGES 1-3] [600] [TO <f.pcl>]` | a job for a PCL printer |
| `QUILL TEMPLATES`, `QUILL NEW TEMPLATE cv [<file>]` | the templates, and a document from one |
| `QUILL SAVE <file> AS ODT\|DOCX\|MD\|TEMPLATE [<name>]` | the document in another kind, or as your own template |
| `QUILL PRINTED <file>` (SR `PERO ODSTAMPANO`) | what is on the page: headings, paragraphs, items, tables, pictures, its height, and how many parts Quill does not know |
| `QUILL NEW <file>` | a new empty document |
| `QUILL VIEW <file>` | Markdown shown in Neo DOS |
| `QUILL MODE <file> TEXT\|MARKDOWN\|HTML` | the document in another mode (a new file beside it) |
| `QUILL EXPORT <file> HTML\|EPUB\|PDF\|DOCX\|ODT [TO <out>]` | the exports |
| `CONVERT <file.docx\|file.odt> TO MD\|TXT\|HTML\|DOCX\|ODT\|CYR\|LAT` | a Word or LibreOffice document into another kind (`CONVERT <file>` lists them) |
| `CONVERT <file.md> TO DOCX\|ODT` | a note as a Word or LibreOffice document |
| `QUILL LETTER`, `MAIL`, `MAP`, `WRITE` | letter, `.eml`, map link, quick writing |
| Arrows, Home, End | the cursor |
| Ctrl+Home, Ctrl+End | the beginning and the end of the document |
| Backspace, Delete | delete the letter before and after the cursor; at the start of an item or heading Backspace first makes it plain text, then joins it with the one above |
| Page Up, Page Down | a page up, a page down |
| F5 | page, draft, marks |
| F6, then Left and Right, Enter | walks the style strip without a mouse; Esc leaves it |
| Tab, Shift+Tab | the next and previous cell of a table; an item deeper and back; elsewhere four spaces |
| HTML Quill does not know | scripts, videos, forms and comments stay in the file as they are and are shown as a grey box |
| Ctrl+S / Esc | saves / saves and closes |
| The buttons on top | Open, Save (lit while there is something to save), As…, B, Link, Symbol, Find, Export, Undo, Redo, ?: each does what its key does, so Quill works with the mouse alone |
| F3 or *Open* | the documents of the file's folder (.md, .txt, .html, .docx, .odt) in a box; a click or Enter opens one in the same window (the one open now is saved first), Esc cancels |
| F4 or *As…* | a name to type (offered: the name with *-copy*); Enter saves the text there (no dot gets `.md`) and goes on in the new file; the old file stays as it was |
| F1 | the keys, in a box in the window; any key closes it |
| Shift+arrows, Ctrl+A | select, select all (typing replaces the selection) |
| Ctrl+C, Ctrl+X, Ctrl+V | copy, cut, paste (the system clipboard, shared with Neo DOS); with nothing selected, Ctrl+C copies the line |
| Ctrl+U, Ctrl+R | undo, redo (six steps; a run of typing is one step). Not Ctrl+Z or Ctrl+Y: Z and Y change place between Serbian and English keyboards |
| Ctrl+T | puts a table of contents from the headings at the cursor (Markdown links) |
| Ctrl+N | a footnote: the mark [^1] at the cursor, its line at the end of the text, the cursor there |
| Ctrl+P | the symbol picker: „ ” – — … € № ° × ©, key 1 to 0 puts one in, Esc closes |
| F7 | fixes the word at the cursor when it is underlined with red dots (a known spelling mistake, SPELL LIST shows them) |
| F8 | help with this text, without a model: a card beside it with key sentences picked from the text, dates (a click puts one into Today), related files and the next step |
| Right click (or the Menu key, Shift+F10) | the menu for the place clicked: Fix this word (only on a word with red dots), Cut and Copy (only with a selection), Paste, Select all, Bold, Link, Symbol…, Footnote, Contents, Find…, Undo, Help. Each entry shows its key; greyed entries do not fit here. The arrows and Enter pick, Esc closes |
| Ctrl+F, Ctrl+G | find (type, Enter for the next, Esc ends), find the next |
| In the find line: Tab, Enter, Ctrl+A | Tab goes to *Replace with*; Enter replaces the found word and finds the next; Ctrl+A replaces all (one undo step) |
| Ctrl+Left, Ctrl+Right | a word back, a word on |
| A click, Shift+click | the cursor where you click; with Shift, marks up to there |
| Neo menu › Programs › *Quill (write)* | opens `DH0:Documents/Beleska.md` in the window |
| Ctrl+E | the Export box: PDF, Word, LibreOffice, EPUB, HTML, Print |
| Ctrl+O | the headings in a box; arrows choose, Enter goes there |
| Ctrl+B, Ctrl+I, Ctrl+K | bold, italics, a link (in the marks view Ctrl+K puts `[` `]()` with the cursor where the address goes) |
| `#`, `##`, `###` | heading, sub-heading |
| `-` or `*`, `>` | list item, quote |
| `**bold**`, `[text](address)` | bold, link |

**Word and LibreOffice documents.** Quill reads and writes them itself, in Rust (`neo-office.library`), with no LibreOffice inside. What it keeps: headings and styles (also ones named in Serbian, such as *Naslov 1*), fonts, sizes, colours, the marker, alignment, spacing, indents, tab stops, lists with levels, to-do boxes, links, quotes, tables with merged cells, pictures with their size and place, the paper, margins, header and footer. What it does not keep: comments, text boxes, columns, tracked changes (deletions are left out, insertions stay), and real footnotes: a footnote's text goes to the end of the document with a raised number. When a document has such things, Quill says how many on opening and once keeps the original beside it as `<name>.orig.docx` (or `.orig.odt`). Inspired by: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc's DOCX and ODT readers (John MacFarlane, 2006), Amiga datatypes (1992). For a full office: LibreOffice in the Linux box (steps 1026, 1090, 1338).

**RTF and old documents.** An `.rtf` (WordPad, TextEdit, Word since 1987, LibreOffice) opens and saves like a `.docx`. Old documents open with a double click too: QL Quill (`_doc`), WordStar 3 to 7, ProWrite, Amiga text (IFF FTXT), texts with printer codes, YUSCII; from Wordworth and Final Writer only the words come. Such a document goes on as `<name>.odt` beside it, and the original is never changed. What was left out is said at the lower right. *Prefs › User and profiles › Document formats* (`FILTERS`) lists every format and turns it on and off; `FILTERS TEST <file>` says what would read a file. Each of these formats is a small program in `LIBS:filters/` that is given the document and nothing else, no disk and no network; your own go into `DH0:Filters/` (`FILTERS ADD <file.format>`). `QUILL EXPORT <file> RTF` and `CONVERT <file> TO RTF` write it from Neo DOS. The old binary Word `.doc` is not read yet.

Limits now: one document up to 4 MB of text (some 1,300 pages), a Word or LibreOffice file up to 64 MB; a longer one is not opened, so nothing of it can be lost; text goes round a picture only when it stands left or right; the window waits like a dialog (Neo DOS goes on after it closes).

## Lesson

`LEARN QUILL` (SR `UCI PERO`) has five steps on a practice copy, `RAM:vezba.md`: a heading, two items, one bold word, a font and a size (Quill makes the `.odt`), a PDF. `LEARN QUILL CHECK` looks at the file and gives the next step; the last card, *Under the hood*, shows the same from Neo DOS. `LEARN QUILL AGAIN` starts over.

Inspired by: Markdown (John Gruber, 2004), Word for Windows (Microsoft, 1991), Final Writer (Amiga, SoftWood, 1993), Wordworth (Amiga, Digita, 1991), Typora's live Markdown (2016), CygnusEd (Amiga, 1987), Apple Guide (1994).
