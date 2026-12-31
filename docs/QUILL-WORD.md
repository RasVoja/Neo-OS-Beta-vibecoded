# Quill as a small Word (steps 1600 to 1613)

*Serbian: [QUILL-WORD.sr.md](QUILL-WORD.sr.md). Status: **adopted by the owner on 31 December 2026** (option A for saving). **Steps 1600 to 1611 are coded** (round 100, tried in the virtual machine, REAL-PC-TEST 4fz); 1612 and 1613 wait for 1.1.*

![Quill on the page](img/quill/quill-page-en.png)

**What came out otherwise than planned:** the fonts are the free ones already in the system (PT Serif, PT Sans, Noto, Open Sans, Roboto, IBM Plex, Inter, Carlito, Caladea and two for code) instead of DejaVu and Liberation, because every one of them is already on the disk; bold and italics are made from the regular letters; a formatted note goes into an ODT beside it, without a question; `QUILL PRINT` makes a PDF or a LaserJet file, the printer itself waits for the print steps; footnotes go out to Word as text at the end with a raised number; a picture is put in by its button, not yet by dragging it from Cabinet.

The owner, after testing S-184 (31 December 2026): *"Quill is at the level of Notepad. Will it get a more advanced view? It was planned as a mini Word until LibreOffice arrives."*

The answer is yes. Quill stays Neo's own program (not the LibreOffice core, see [FLOSS-APPS-PROPOSAL.md](FLOSS-APPS-PROPOSAL.md)), and the features below go into Quill, not into a new program. LibreOffice with the Neo face (steps 1026 and 1090) stays in 1.1 for the hard cases.

## 1. What Quill has today (main, 31 December 2026)

| Area | Today | Missing for a small Word |
| --- | --- | --- |
| Window | `QUILL OPEN`, button strip, menu, mouse, F1 help, `LEARN QUILL` | a page on a desk, zoom, status bar |
| How text looks | one fixed-width system font; headings in the accent colour and underlined; bold shown as colour; Markdown marks visible on the cursor line | real fonts, sizes, true bold and italics, underline, colours, highlight |
| Paragraphs | headings, lists, quotes, code (from Markdown) | alignment, line spacing, indents, space before and after, ruler, tab stops |
| Styles | only what Markdown has | a style gallery (Normal, Title, Heading 1 to 3, Quote, Note) that changes every paragraph of that style at once |
| Editing | selection, clipboard, undo/redo, find and replace, word jumps, spelling underline, bold and link keys | — |
| Page tools (760) | contents, footnotes, symbol picker, outline (Ctrl+O) | header and footer, page numbers, page setup |
| Tables | read and written in DOCX/ODT and Markdown | drawn as a grid and edited with Tab, merge cells, column width |
| Pictures | counted and kept in `.orig.docx`, not shown | shown, placed, resized, with a caption |
| Print | export to PDF, EPUB, HTML | print preview, print to a printer (708 to 711) |
| Formats | Markdown, HTML, text, DOCX, ODT; RTF to do | formatting that Markdown cannot hold |
| Already planned | 1433 *As you will print it* (WYSIWYG, 3 pm), 1232 write without saving, 1208 Scribus layout room (1.1), 905 My words (1.1) | everything in section 2 |

Step 1433 makes Quill draw what Markdown already knows (bold, headings, lists, tables). The steps below take Quill from there to a small Word: a real page, fonts, paragraphs, styles, pictures and print.

## 2. Proposed steps

| Step | End user | Power user | Inspired by | Version | Size |
| --- | --- | --- | --- | --- | --- |
| 1600 | **Quill remembers formatting**: fonts, sizes, colours, alignment and styles are kept when you save; a plain note stays plain Markdown, a formatted letter is saved as ODT (open standard) or DOCX, Quill asks only once | rich document model in `neo-office.library`, shared with the DOCX/ODT reader; `QUILL SAVE AS ODT\|DOCX\|MD`; Markdown keeps simple attributes as `{.center}` (Pandoc style) | Pandoc attributes (2014), ODF (OASIS, 2005), Wordworth's own format (Amiga, Digita, 1991) | 1.0 | 2 pm |
| 1601 | **Page view** (*Na papiru*): you write on a white A4 or Letter page on a grey desk, with margins, page breaks and the page number in the corner; zoom 100 %, page width, whole page (Ctrl+wheel) | View › *Page* / *Draft* (today's view), `MENU SET QUILLVIEW PAGE`, `QUILL OPEN file PAGE` | Word for Windows 2.0 page layout (1991), Final Writer (Amiga, 1993), MacWrite (1984) | 1.0 | 2.5 pm |
| 1602 | **Real fonts**: DejaVu and Liberation (step 631, Latin and Cyrillic) in the document, sizes 8 to 72, true bold and italics, underline, strikethrough, colour, highlight, superscript and subscript; the font list shows each name in its own font | proportional text drawing in `neo-ui.library` from FONTS:; `QUILL FONT "Liberation Serif" 12`; fonts embedded in PDF export | Amiga Compugraphic fonts in Final Writer (1993), TrueType (Apple, 1991) | 1.0 | 3 pm |
| 1603 | **Paragraphs**: left, centre, right, justified; line spacing 1, 1.15, 1.5, 2; space before and after; first-line indent; justified text uses Serbian hyphenation in Latin and Cyrillic | Format › *Paragraph…* window with buttons and sliders (GUI principle); hyphenation patterns in LIBS: (hyph_sr, Hunspell/TeX patterns) | WordPerfect 5.1 (1989), TeX hyphenation (1983) | 1.0 | 2 pm |
| 1604 | **Ruler** (*Lenjir*): a ruler above the page shows margins and indents; you drag them with the mouse; click to set a tab stop | centimetres or inches by locale; View › *Ruler* on/off | Word 1.0 for Windows (1989), ProWrite (Amiga, 1987) | 1.0 | 1.5 pm |
| 1605 | **Style gallery** (*Stilovi*): Normal, Title, Heading 1 to 3, Quote, Note, Code in a strip above the page; change a style once and every paragraph of that style follows; style sets follow the OS theme (owner rule, 26 December 2026) | styles map to DOCX/ODT styles both ways; `QUILL STYLE "Heading 1" FONT … SIZE …`; style sets in ENVARC:quill/styles | Word's Style gallery (2007), Ami Pro style sheets (1988), Wordworth (1991) | 1.0 | 2 pm |
| 1606 | **Tables you can edit**: Insert › *Table* with a grid picker; Tab moves to the next cell and adds a row at the end; add or remove rows and columns from the right-click menu; merge cells; drag column width; light or no borders | tables kept in ODT/DOCX/Markdown (pipe tables when they fit); `QUILL TABLE 3x4` | Word 2.0 tables (1991), Pages (Apple, 2005) | 1.0 | 2 pm |
| 1607 | **Pictures in the text**: drag a picture from Cabinet or Album into Quill; it shows in place, you resize it at the corners, choose *in line* or *beside the text*, add a caption; DOCX and ODT pictures no longer get lost | pictures stored inside DOCX/ODT, or next to the `.md` as `name.files/`; uses the NeoPhoto code for crop and rotate | Final Writer (1993), Word 6.0 (1993) | 1.0 | 2 pm |
| 1608 | **Header, footer and page setup**: double-click the top or bottom of the page to write a header or footer; page numbers *Page 3 of 10*; File › *Page setup* (A4/Letter/A5, portrait or landscape, margins) | sections with their own setup; `QUILL PAGE A4 PORTRAIT MARGINS 2.5` | Word 2.0 (1991), WordPerfect (1989) | 1.0 | 1.5 pm |
| 1609 | **Print preview and print**: File › *Print* shows the pages as they will come out, then prints on the HP LaserJet (708 to 711) or saves a PDF | `QUILL PRINT file [PAGES 1-3]`; same drawing as the page view | Word for Windows (1989), Amiga Preferences printer (1985) | 1.0 | 1 pm |
| 1610 | **Status bar and counting**: at the bottom page 3 of 10, words, letters, Latin or Cyrillic, zoom; a click on the word count opens *Counting* (words, letters, reading time) | `QUILL COUNT file` | Word 97 status bar (1997), MacWrite II (1988) | 1.0 | 0.5 pm |
| 1611 | **Templates** (*Šabloni*): File › *New from template*: letter, Serbian official letter (dopis, with the usual layout), CV, school essay (seminarski rad, margins as schools ask), invoice, invitation, recipe; your own document can be saved as a template | templates in WORK:Templates/ as ODT; `QUILL NEW TEMPLATE dopis` | Word 6.0 wizards (1993), Wordworth templates (1991) | 1.0 | 1 pm |
| 1612 | **Changes and comments**: *Track changes* shows what someone added and removed, you accept or reject each; comments sit in the page margin as notes (extends the comments of 760) | DOCX `w:ins`/`w:del` and ODT change tracking kept both ways; `QUILL CHANGES ON\|ACCEPT ALL` | Word 97 track changes (1997), WordPerfect redlining (1989) | 1.1 | 2.5 pm |
| 1613 | **Columns and form letters**: two or three columns for a school paper; *Form letter* (cirkularno pismo) fills names from People (Ljudi) or a Sheet table | columns stored in ODT/DOCX; `QUILL MERGE letter.odt WITH people.csv` | Word 6.0 mail merge (1993), PageStream columns (Amiga, 1986) | 1.1 | 1.5 pm |

**Graphical output for every option** (rule of 18 December 2026): every step has a menu item, a button or a window; the Neo DOS and Neo BASIC commands are the same function underneath, never the only way. Every new menu item goes into the pull-down menu and *More options…* of Quill.

**Serbian angle**: Serbian hyphenation in both scripts (1603), official letter and school essay templates (1611), Cyrillic in every font (1602), Serbian quotation marks „…“ and the date as *31. decembar 2026.* in templates.

## 3. Sizes and order

| Version | Steps | Size |
| --- | --- | --- |
| 1.0 | 1600 to 1611 | **21 pm** |
| 1.1 | 1612, 1613 | **4 pm** |
| Together | 14 steps | **25 pm** |

Order inside block 2 (*Quill to the maximum*) of the coding order, after 1433: 1600 (the model), 1601 and 1602 (page and fonts), 1603 to 1605, then 1606 to 1611. Block 2 grows from 15 pm to 36 pm. **Priority** (owner, 31 December 2026): 1600 to 1611 are coded right after the Arena 22 rewrite.

1602 needs the fonts of step 631 (DejaVu and Liberation); if 631 is not coded yet, it is coded with 1602.

## 4. The owner's choice (31 December 2026: A)

How Quill saves a formatted document (step 1600):

| Option | What happens |
| --- | --- |
| **A (chosen)** | Plain notes stay Markdown; when you use fonts, colours, alignment or pictures Quill saves as ODT (or DOCX if the file came as DOCX) and says so once |
| B | Always Markdown, extra formatting as `{…}` attributes; simple, but Word users see marks in other programs |
| C | Always ODT; most like Word, but plain notes stop being readable in Neo DOS `TYPE` |
