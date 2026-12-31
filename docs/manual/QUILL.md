# Quill: manual

[Srpski](QUILL.sr.md)

Quill is the writing program: plain text (`.txt`), Markdown (`.md`) and HTML (`.html`), and it opens and saves Word (`.docx`) and LibreOffice (`.odt`) documents by itself (step 766). The mode comes from the file's name. Easy on top: a window to write in. Power underneath: the same file from Neo DOS, its mode, its exports.

In Neo DOS the same chapter is `MANUAL QUILL`; a lesson is `LEARN QUILL`; the short help is F1 in the window or `HELP QUILL`.

## User guide

| Task | How |
| --- | --- |
| Start a document | `QUILL OPEN DH0:Documents/letter.md`; a file that does not exist is made when it is saved |
| Write | Markdown and HTML open *as printed*: bold is bold, italics lean, headings are bigger, lists, tables and pictures look as on paper. Type right there; Enter starts a paragraph (or the next item). Serbian letters work with the Serbian keyboard layout |
| Style | Mark words and click *B*, *I*, *S* (struck) or *<>* (code) on the style strip; with nothing marked, the style is for what you type next. *Text*, *H1* to *H3*, *·*, *1.*, *[x]*, *„”* and *{}* change the whole paragraph, or every marked one; a second click makes it plain text again |
| Tables | *Table* puts in three by three cells; Tab goes to the next one, and from the last one makes a new row |
| Pictures | *Picture* asks for the file (JPEG or QOI, by its name beside the document or in full, `DH0:Pictures/cat.jpg`); it is shown small, with its words below |
| Links | Mark the words, Ctrl+K, type the address, Enter. On a link the status line shows its address, and Ctrl+K changes it (an empty address takes the link off) |
| Move | Arrows, Home, End; the mouse wheel scrolls |
| See the marks | F5 (or *Marks* on the strip) shows the file's own text; F5 again goes back. There, on every line except the cursor's the marks are hidden: headings in colour and underlined, items with a bullet, quotes with a bar, **bold** and links in the accent colour |
| Save | Ctrl+S, or Esc, which saves the changes and closes the window |
| Open a Word or LibreOffice document | Double click it, `OPEN letter.docx`, or `QUILL OPEN letter.docx` (also `.odt`). It opens as Markdown; Ctrl+S saves it back as the same kind of file, which Word and LibreOffice open |
| Make a Word or LibreOffice file from a note | `QUILL EXPORT note.md DOCX` (or `ODT`), or `CONVERT note.md TO DOCX`; in the window F4 (*As…*) with a name ending in `.docx` or `.odt` |
| Make a PDF, an e-book or a web page | `QUILL EXPORT letter.md PDF` (or `EPUB`, `HTML`); the PDF is A4, ready to print |
| Write quickly without a name | `QUILL WRITE <text>`: kept in `DH0:Documents/`, named from the first line |
| An official letter, a mail, a map link | `QUILL LETTER`, `QUILL MAIL … TO …`, `QUILL MAP <file> "<place>"` |

## Reference

| Command or key | What it does |
| --- | --- |
| `QUILL OPEN <file> [WYSIWYG\|MARKS]` (SR `PERO OTVORI`) | the writing window, as printed or with the marks |
| `MENU SET QUILLVIEW ON\|OFF` | how Quill opens documents: as printed (ON) or with the marks; also Prefs › Language and keyboard › *Quill shows* |
| `QUILL PRINTED <file>` (SR `PERO ODSTAMPANO`) | what is on the page: headings, paragraphs, items, tables, pictures, its height, and how many parts Quill does not know |
| `QUILL NEW <file>` | a new empty document |
| `QUILL VIEW <file>` | Markdown shown in Neo DOS |
| `QUILL MODE <file> TEXT\|MARKDOWN\|HTML` | the document in another mode (a new file beside it) |
| `QUILL EXPORT <file> HTML\|EPUB\|PDF\|DOCX\|ODT [TO <out>]` | the exports |
| `CONVERT <file.docx\|file.odt> TO MD\|TXT\|HTML\|DOCX\|ODT\|CYR\|LAT` | a Word or LibreOffice document into another kind (`CONVERT <file>` lists them) |
| `CONVERT <file.md> TO DOCX\|ODT` | a note as a Word or LibreOffice document |
| `QUILL LETTER`, `MAIL`, `MAP`, `WRITE` | letter, `.eml`, map link, quick writing |
| Arrows, Home, End | the cursor |
| Backspace, Delete | delete the letter before and after the cursor; at the start of an item or heading Backspace first makes it plain text, then joins it with the one above |
| Page Up, Page Down | a page up, a page down |
| F5 | as printed or the marks |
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
| Ctrl+E, then P, E or H | saves, then exports to PDF, EPUB or HTML beside the file |
| Ctrl+O | the headings in a box; arrows choose, Enter goes there |
| Ctrl+B, Ctrl+I, Ctrl+K | bold, italics, a link (in the marks view Ctrl+K puts `[` `]()` with the cursor where the address goes) |
| `#`, `##`, `###` | heading, sub-heading |
| `-` or `*`, `>` | list item, quote |
| `**bold**`, `[text](address)` | bold, link |

**Word and LibreOffice documents.** Quill reads and writes them itself, in Rust (`neo-office.library`), with no LibreOffice inside. What it keeps: headings (also from styles named in Serbian, such as *Naslov 1*), paragraphs, line breaks, tabs, **bold**, *italic*, monospace, links, bullet and numbered lists with levels, quotes and tables. What it does not keep in the text: pictures, footnotes, comments, text boxes, page layout, fonts and colours. When a document has such things, Quill says how many when it opens and keeps the original beside it, once, as `<name>.orig.docx` (or `.orig.odt`), so saving never loses a picture for good. Tracked deletions are left out, insertions kept. Quill writes A4 pages with 2.5 cm margins, Serbian (Latin) as the language. Inspired by: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc's DOCX and ODT readers (John MacFarlane, 2006), Amiga datatypes (1992). For the full office with pictures and page layout: LibreOffice in the Linux box (steps 1026, 1090, 1338).

Limits now: one document up to 46 KiB of text in the window, a Word or LibreOffice file up to 2 MB; RTF comes next; the window waits like a dialog (Neo DOS goes on after it closes).

## Lesson

`LEARN QUILL` (SR `UCI PERO`) has four steps on a practice copy, `RAM:vezba.md`: a heading, two items, one bold word, a PDF. `LEARN QUILL CHECK` looks at the file and gives the next step; the last card, *Under the hood*, shows the same from Neo DOS. `LEARN QUILL AGAIN` starts over.

Inspired by: Markdown (John Gruber, 2004), Typora's live Markdown (2016), CygnusEd (Amiga, 1987), Apple Guide (1994).
