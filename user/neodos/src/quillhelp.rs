//! Quill's manual and lessons, in the same round as the program (the rule
//! at the top of ROADMAP-1.0):
//!
//! - Step 735, Quill part: `MANUAL QUILL` (SR `PRIRUCNIK PERO`) prints the
//!   chapter: the user guide (the tasks) and the reference (every command,
//!   key and mark). The same text is `docs/manual/QUILL.md` and
//!   `QUILL.sr.md`, for HTML and PDF.
//! - Step 737, Quill part: `LEARN QUILL` (SR `UCI PERO`) is a lesson in
//!   five steps on a practice copy (`RAM:vezba.md`, nothing real is
//!   touched). Each step says what to do; `LEARN QUILL CHECK` looks at the
//!   file and says if it is done, then gives the next step. The last card,
//!   *Under the hood*, shows the same from Neo DOS.
//!
//! End user: one lesson, one chapter. Power user: the reference part.
//!
//! Inspired by: Apple Guide coach marks (System 7.5, 1994), AmigaGuide
//! (1992), vimtutor (1991); Serbian angle: the step-by-step pages of
//! *Računari u vašoj kući* (Galaksija, 1984).

use crate::{tr, Shell};
use core::sync::atomic::{AtomicU8, Ordering};
use neo_rt::println;

type Pair = (&'static str, &'static str);

const GUIDE: [Pair; 32] = [
    (
        "Pero je program za pisanje, mali Word: običan tekst (.txt), Markdown (.md), HTML (.html), LibreOffice (.odt) i Word (.docx). Vrsta dolazi od imena fajla.",
        "Quill is the writing program, a small word processor: plain text (.txt), Markdown (.md), HTML (.html), LibreOffice (.odt) and Word (.docx). The kind comes from the file's name.",
    ),
    (
        "Nov dokument: Neo meni › Programi › Pero, ili PERO OTVORI DH0:Documents/pismo.md. *Nov* na kartici Fajl daje šablone: pismo, dopis, biografija, seminarski rad, faktura, pozivnica, recept. Poslednji red čuva ovaj dokument kao tvoj šablon (DH0:Templates/).",
        "A new document: Neo menu › Programs › Quill, or QUILL OPEN DH0:Documents/letter.md. *New* on the File tab has templates: letter, official letter, CV, school paper, invoice, invitation, recipe. The last row saves this document as your own template (DH0:Templates/).",
    ),
    (
        "Tri prikaza, F5 ih menja: Stranica (papir, pravi fontovi, zaglavlje), Nacrt (brzo pisanje, sve isti font) i Oznake (šta je u fajlu). Enter je nov pasus.",
        "Three views, F5 goes through them: Page (paper, real fonts, header), Draft (quick writing, one font) and Marks (what is in the file). Enter is a new paragraph.",
    ),
    (
        "Sve komande po slovu: F9, pa slovo ili strelice i Enter; red ispod kaže šta svaka radi. Prečice (C) biraju tastere koje već znaš: Neo, Word, WordPerfect ili QL Quill. U istom prozoru svakoj radnji daješ i svoj taster.",
        "Every command by a letter: F9, then a letter or the arrows and Enter; the row below says what each does. Keys (K) picks the keys you already know: Neo, Word, WordPerfect or QL Quill. In the same window you give any action a key of your own.",
    ),
    (
        "Brzi ispravljač radi dok kucaš: \"a\" postaje „a“, -- crta, ... tri tačke, (c) znak ©, posle tačke ide veliko slovo, a nebi postaje ne bi. Ctrl+U vraća samo ispravku. F9, pa U: isključi pravilo ili dodaj svoj par.",
        "Quick correct works while you type: \"a\" becomes “a”, -- a dash, ... three dots, (c) the sign ©, a capital comes after a full stop, and teh becomes the. Ctrl+U takes only the correction back. F9, then I: switch a rule off or add a pair of your own.",
    ),
    (
        "Gotov tekst na jedan klik: obeleži ga, F9 pa 5, ukucaj ime, Enter. Posle piši ;;ime i razmak, ili ga izaberi u istoj listi; ;;danas stavlja datum. Desni klik na englesku reč, pa Sinonimi, daje druge reči istog značenja.",
        "Ready text by one click: mark it, F9 then 5, type a name, Enter. Then write ;;name and a space, or pick it in the same list; ;;today puts the date. A right click on an English word, then Synonyms, gives other words of the same meaning.",
    ),
    (
        "Zašto tekst izgleda baš tako: Alt+F3 (ili desni klik) otvara traku ispod strane, sa obojenom oznakom za svaki format. Klikni oznaku: Del briše format a reči ostaju, Enter ili drugi klik ga menja.",
        "Why the text looks as it does: Alt+F3 (or a right click) opens a strip under the page with a coloured tag for every format. Click a tag: Del removes the format and the words stay, Enter or a second click changes it.",
    ),
    (
        "Gore su kartice: Fajl, Početak, Umetanje, Strana, Pregled i Prikaz, a ispod dugmad za taj posao. Strelica desno, ili opet klik na otvorenu karticu, sklanja dugmad. Desni klik na dugme kaže šta je, a drugi ga stavlja i na karticu Moje (ili skida); QUILL BAR STRIP vraća staru traku.",
        "On top are the tabs: File, Home, Insert, Page, Review and View, and under them the buttons of that job. The arrow at the right, or the open tab again, folds the buttons away. A right click says what a button is, a second one puts it on the tab Mine too (or takes it off); QUILL BAR STRIP brings the old strip back.",
    ),
    (
        "Ne znaš gde je nešto? Alt+Q, pa napiši šta hoćeš: margine, font 14, zum 150. Strelice i Enter biraju; ako to nije komanda, Pero ponudi da reči potraži u tekstu.",
        "Not sure where a thing is? Alt+Q, then write what you want: margins, font 14, zoom 150. The arrows and Enter choose; what is not a command Quill offers to look for in the text.",
    ),
    (
        "Navigacija: Prikaz › Navigacija ili Ctrl+O otvara levo naslove, male slike strana i mesta gde je reč nađena. Klik vodi tamo. Naslov prevučen preko drugog seli celo svoje poglavlje.",
        "Navigation: View › Navigation or Ctrl+O opens the headings, small pages and the places a word was found, at the left. A click goes there. A heading pulled over another moves its whole chapter.",
    ),
    (
        "Vidi pre nego što izabereš: dok je otvoren spisak fontova, veličina, boja ili stilova, obeležen tekst već izgleda tako; Esc ne menja ništa. Četkica na Početku uzima izgled, a sledeće što obeležiš ga dobija.",
        "See before you choose: while the list of fonts, sizes, colours or styles is open the marked text already looks so; Esc changes nothing. The brush on Home takes a look, and what you mark next gets it.",
    ),
    (
        "Slajdovi: Prikaz › Slajdovi. Svaki Naslov 1 je slajd, tekst ispod su tačke, slika stoji pored. Strelice ili klik idu dalje, N pokazuje beleške, desni klik zove Dijanu da pokaže, Esc završava.",
        "Slides: View › Slides. Every Heading 1 is a slide, the text under it the points, a picture stands beside them. Arrows or a click go on, N shows the notes, a right click calls Dijana to point, Esc ends.",
    ),
    (
        "Panel: Prikaz › Panel (ili F9 pa 9) otvara pored strane Tekst, Pasus, Stranu i Stilove. Svaki klik se odmah vidi na strani. Bez miša: F6 dva puta, pa strelice, Enter i Tab.",
        "The panel: View › Panel (or F9 then 9) opens Text, Paragraph, Page and Styles beside the page. Every click shows on the page at once. Without a mouse: F6 twice, then the arrows, Enter and Tab.",
    ),
    (
        "Mala traka: obeleži reči mišem i iznad njih stoje font, veličina, B, I, U, boja, marker i link. Nestaje čim kucaš. QUILL MINIBAR OFF je gasi.",
        "The small bar: mark words with the mouse and font, size, B, I, U, colour, marker and link stand over them. It goes as soon as you type. QUILL MINIBAR OFF turns it off.",
    ),
    (
        "Strana na ekranu: klizač dole desno menja zum; kad ima mesta, strane stoje jedna pored druge. Papir može biti krem ili noćni, a sto taman (Podešavanja › Korisnik i profili). To važi samo za ekran, ne za štampu.",
        "The page on the screen: the slider at the bottom right changes the zoom; where there is room, pages stand side by side. The paper can be cream or night, and the desk dark (Prefs › User and profiles). That is for the screen only, not for print.",
    ),
    (
        "Slova: obeleži reči pa izaberi font, veličinu, B, I, U, boju ili marker na kartici Početak. Bez obeleženog važi za ono što sledeće kucaš. Svoje .ttf fontove stavi u DH0:Fonts/. Gde font nema masna ili kosa slova, Pero podeblja ili nagne obična.",
        "Letters: mark words, then pick a font, a size, B, I, U, a colour or the marker on the Home tab. With nothing marked it is for what you type next. Put your own .ttf fonts in DH0:Fonts/. Where a font has no bold or italics, Quill thickens or leans the plain ones.",
    ),
    (
        "Stilovi: prva lista na kartici Početak (Tekst, Naslov, Naslov 1 do 3, Citat, Napomena, Kod) menja ceo pasus. Skup na dnu liste (Klasično, Knjiga, Savremeno, Pisaća mašina, Srbija) menja ceo dokument odjednom.",
        "Styles: the first list on the Home tab (Text, Title, Heading 1 to 3, Quote, Note, Code) changes the whole paragraph. A set at the bottom of the list (Classic, Book, Modern, Typewriter, Serbia) changes the whole document at once.",
    ),
    (
        "Pasus: četiri dugmeta poravnanja, a dugme za pasus (pored slike) otvara prored, razmak, uvlake i novu stranu. Na lenjiru vuci trouglove; klik stavlja tabulator, povuci ga dole da ga skineš. Kod obostranog poravnanja reči se dele po srpskim pravilima.",
        "Paragraph: four alignment buttons, and the paragraph button (next to the picture) opens line spacing, space, indents and a new page. Pull the triangles on the ruler; a click sets a tab stop, pull it down to take it off. Justified text is hyphenated by Serbian rules.",
    ),
    (
        "Tabela: dugme otvara mrežu, klikni koliko polja. U tabeli isto dugme ima redove, kolone, spajanje polja i ivice; crtu između kolona vuci mišem.",
        "Table: the button opens a grid, click how many cells. Inside a table the same button has rows, columns, merging and borders; pull the line between columns with the mouse.",
    ),
    (
        "Slika (PNG, JPEG, QOI): dugme traži fajl. Klikni je pa vuci ugao; isto dugme ima levo, desno, u redu i potpis.",
        "Picture (PNG, JPEG, QOI): the button asks for the file. Click it and pull a corner; the same button has left, right, in line and the caption.",
    ),
    (
        "Strana: dugme lista otvara A4, A5 ili Letter, uspravno ili položeno, margine, zaglavlje i podnožje. {page}, {pages} i {title} se popune same; crta | deli levo, sredinu i desno.",
        "Page: the sheet button opens A4, A5 or Letter, portrait or landscape, margins, header and footer. {page}, {pages} and {title} fill themselves in; a bar | parts left, middle and right.",
    ),
    (
        "Dole levo piše strana i broj reči; klik otvara brojanje znakova i pasusa. Dole desno je uvećanje; isto radi Ctrl i točkić.",
        "Bottom left are the page and the words; a click opens the count of characters and paragraphs. Bottom right is the zoom; Ctrl and the wheel do the same.",
    ),
    (
        "Čuvanje: Ctrl+S, ili Esc, koji čuva izmene i zatvara prozor. Obična beleška ostaje .md. Čim dobije font, boju ili stranu, čuva se kao .odt pored nje, a beleška ostaje kakva je bila. Fajl .docx ostaje .docx.",
        "Saving: Ctrl+S, or Esc, which saves the changes and closes the window. A plain note stays .md. Once it has a font, a colour or a page of its own, it is kept as .odt beside it and the note stays as it was. A .docx stays a .docx.",
    ),
    (
        "Izvoz: dugme Izvoz (Ctrl+E): PDF sa svojim fontovima, Word, LibreOffice, EPUB, HTML.",
        "Export: the Export button (Ctrl+E): PDF with its own fonts, Word, LibreOffice, EPUB, HTML.",
    ),
    (
        "Štampa: Izvoz › Štampa sa pregledom. Izaberi strane i PDF ili posao za LaserJet (.pcl, 300 ili 600 tačaka). Neo još ne šalje posao štampaču sam.",
        "Print: Export › Print, with a preview. Pick the pages and a PDF or a LaserJet job (.pcl, 300 or 600 dots). Neo does not send the job to the printer by itself yet.",
    ),
    (
        "Slike iz Word ili LibreOffice dokumenta stoje u fascikli ime.files pored njega dok ga menjaš; pri čuvanju se vraćaju u dokument.",
        "The pictures of a Word or LibreOffice document are in the folder name.files beside it while you change it; saving puts them back in the document.",
    ),
    (
        "RTF se otvara i čuva kao svaki drugi dokument. Stari dokumenti (QL Quill, WordStar, ProWrite, Amiga tekst, ispis za štampač, YUSCII) otvaraju se na dupli klik i nastavljaju kao .odt; original ostaje. Šta Pero čita bira se u Podešavanja › Korisnik i profili › Formati dokumenata.",
        "RTF opens and saves like any other document. Old documents (QL Quill, WordStar, ProWrite, Amiga text, a printer's text, YUSCII) open with a double click and go on as .odt; the original stays. What Quill reads is chosen in Prefs › User and profiles › Document formats.",
    ),
    (
        "Režim pisanja (F11, ili F9 pa 7): strana preko celog ekrana, red koji pišeš ostaje u sredini, ostali pasusi blede, a obaveštenja čekaju. Dole su zvuk pisaće mašine, boja papira, bleđenje i reči današnjeg dana; klik menja svako. F11 ili Esc vraća prozor.",
        "Writing mode (F11, or F9 then 7): the page over the whole screen, the line you write stays in the middle, the other paragraphs fade, and notifications wait. At the bottom are the typewriter sound, the paper, the fading and the words of today; a click changes each. F11 or Esc brings the window back.",
    ),
    (
        "Makro (F9 pa 8): Enter na Snimi nov makro, pa radi šta inače radiš; dugme REC ili opet F9 i 8 završava i pita za ime. Enter na imenu ga pušta, T mu daje taster. Pamte se tasteri i ono što izabereš u listama, a mesto koje klikneš mišem ne: po tekstu idi strelicama.",
        "A macro (F9 then 8): Enter on Record a new macro, then do what you do; the REC button or F9 and 8 again ends it and asks for a name. Enter on a name plays it, T gives it a key. Keys and what you pick in lists are kept, but not the place you click with the mouse: move in the text with the arrows.",
    ),
    (
        "Brzo pisanje bez imena: PERO PIŠI <tekst> čuva u DH0:Documents/ sa imenom iz prvog reda.",
        "Quick writing without a name: QUILL WRITE <text> keeps it in DH0:Documents/, named from the first line.",
    ),
    (
        "Grafikon za minut: stani u tabelu (ili obeleži redove), Umetanje › Grafikon. Izaberi pitu, trake, stubove ili liniju, dopiši naslov, Gotovo. Dva klika na grafikon opet otvaraju tabelu. Enter ide na sledeće polje, Ctrl+V lepi tabelu iz Excela ili Calca.",
        "A chart in a minute: stand in a table (or mark its rows), Insert › Chart. Choose a pie, bars, columns or a line, write a title, Done. Two clicks on the chart open its table again. Enter goes to the next cell, Ctrl+V pastes a table from Excel or Calc.",
    ),
    (
        "Spisak fontova je po grupama, a zvezda (klik ili *) stavlja font na vrh. Fajl › Fontovi kaže čime je koji zamenjen i zašto. Svoj font dodaješ duplim klikom na .ttf u Fioci, pa Instaliraj.",
        "The list of fonts is in groups, and a star (a click or *) puts a font on top. File › Fonts says what stands in for which one, and why. Your own font: two clicks on a .ttf in the Drawer, then Install.",
    ),
];

const REFERENCE: [Pair; 65] = [
    (
        "QUILL OPEN <fajl> [PAGE|DRAFT|MARKS]  prozor za pisanje",
        "QUILL OPEN <file> [PAGE|DRAFT|MARKS]  the writing window",
    ),
    (
        "QUILL NEW TEMPLATE dopis [<fajl>]   iz šablona; QUILL TEMPLATES",
        "QUILL NEW TEMPLATE official [<file>]  from a template; QUILL TEMPLATES",
    ),
    (
        "QUILL FONT <fajl> \"PT Serif\" 12    font teksta; QUILL FONTS",
        "QUILL FONT <file> \"PT Serif\" 12    the text's font; QUILL FONTS",
    ),
    (
        "QUILL BAR TABS|STRIP|OFF|WORDS ON|ADD link   dugmad gore",
        "QUILL BAR TABS|STRIP|OFF|WORDS ON|ADD link   the buttons on top",
    ),
    (
        "QUILL PANEL ON|OFF|LEFT|RIGHT|PIN|SLIDE   panel sa strane",
        "QUILL PANEL ON|OFF|LEFT|RIGHT|PIN|SLIDE   the side panel",
    ),
    (
        "QUILL MINIBAR ON|OFF|bold,link   traka nad obeleženim",
        "QUILL MINIBAR ON|OFF|bold,link   the bar over marked words",
    ),
    ("QUILL ZOOM 120|WIDTH|WHOLE|PAIR   veličina strane", "QUILL ZOOM 120|WIDTH|WHOLE|PAIR   the zoom of the page"),
    (
        "QUILL PAPER NIGHT DESK DARK   papir i sto na ekranu",
        "QUILL PAPER NIGHT DESK DARK   paper and desk on the screen",
    ),
    (
        "QUILL DO \"font 14\" [<fajl>]   reci Peru šta hoćeš (Alt+Q)",
        "QUILL DO \"font 14\" [<file>]   tell Quill (Alt+Q)",
    ),
    (
        "QUILL NAV HEADINGS|PAGES|FOUND|OFF, NAV <fajl> MOVE 3 BEFORE 1",
        "QUILL NAV HEADINGS|PAGES|FOUND|OFF, NAV <file> MOVE 3 BEFORE 1",
    ),
    ("QUILL START ON|OFF   početni ekran sa šablonima", "QUILL START ON|OFF   the start screen with templates"),
    ("QUILL PREVIEW ON|OFF   izgled pre izbora", "QUILL PREVIEW ON|OFF   a look before it is chosen"),
    (
        "QUILL BRUSH <fajl> 2 5-7   izgled pasusa 2 na 5 do 7",
        "QUILL BRUSH <file> 2 5-7   paragraph 2's look onto 5 to 7",
    ),
    ("QUILL SHOW <fajl> [PLAIN] [4:3] [LIST|PDF]   slajdovi", "QUILL SHOW <file> [PLAIN] [4:3] [LIST|PDF]   slides"),
    ("CHART tabela.csv PIE TO slika.svg   grafikon; SR GRAFIKON", "CHART table.csv PIE TO picture.svg   a chart"),
    (
        "QUILL FONTS <fajl>   fontovi dokumenta i čime su zamenjeni",
        "QUILL FONTS <file>   a document's fonts and what shows them",
    ),
    (
        "QUILL FONTS INSTEAD \"Calibri\" \"Roboto\"|OFF   svoja zamena",
        "QUILL FONTS INSTEAD \"Calibri\" \"Roboto\"|OFF   your own choice",
    ),
    (
        "QUILL STYLE <fajl> H1 size=20 color=#2040a0 .b   stil",
        "QUILL STYLE <file> H1 size=20 color=#2040a0 .b   a style",
    ),
    (
        "QUILL STYLE <fajl> SET BOOK, QUILL STYLE DEFAULT BOOK   skup",
        "QUILL STYLE <file> SET BOOK, QUILL STYLE DEFAULT BOOK   a set",
    ),
    (
        "QUILL PAGE <fajl> A4 LANDSCAPE MARGINS 2.5 HEADER \"a | b | c\"",
        "QUILL PAGE <file> A4 LANDSCAPE MARGINS 2.5 HEADER \"a | b | c\"",
    ),
    ("QUILL SAVE <fajl> AS ODT|DOCX|MD|TEMPLATE [<ime>]", "QUILL SAVE <file> AS ODT|DOCX|MD|TEMPLATE [<name>]"),
    ("QUILL TABLE <fajl> 3x4   tabela na kraju", "QUILL TABLE <file> 3x4   a table at the end"),
    (
        "QUILL STATS [<fajl>]     veličina i brzina (do 4 MB teksta)",
        "QUILL STATS [<file>]     size and speed (up to 4 MB of text)",
    ),
    ("QUILL COUNT <fajl>       strane, reči, znakovi, pasusi", "QUILL COUNT <file>       pages, words, characters"),
    (
        "QUILL PRINT <fajl> [PAGES 1-3] [600] [TO <f.pcl>]   posao za štampač",
        "QUILL PRINT <file> [PAGES 1-3] [600] [TO <f.pcl>]   a printer job",
    ),
    (
        "QUILL PRINTED <fajl>    šta je na strani, i sivi okviri",
        "QUILL PRINTED <file>    what is on the page, and grey boxes",
    ),
    (
        "QUILL KEYS NEO|WORD|WP|QL|LIST, QUILL KEYS SET ctrl+d=footnote",
        "QUILL KEYS NEO|WORD|WP|QL|LIST, QUILL KEYS SET ctrl+d=footnote",
    ),
    (
        "QUILL FIX ON|OFF|LIST, ADD nebi ne bi, DASHES OFF, TRY \"a -- b\"",
        "QUILL FIX ON|OFF|LIST, ADD teh the, DASHES OFF, TRY \"a -- b\"",
    ),
    (
        "QUILL PHRASE LIST, ADD tel \"011 123\", SHOW, DELETE   fraze (;;tel)",
        "QUILL PHRASE LIST, ADD tel \"011 123\", SHOW, DELETE   phrases (;;tel)",
    ),
    (
        "FILTERS LIST, ON|OFF rtf, ADD ime.format, TEST fajl; QUILL EXPORT x.md RTF",
        "FILTERS LIST, ON|OFF rtf, ADD name.format, TEST file; QUILL EXPORT x.md RTF",
    ),
    (
        "QUILL MACRO LIST|SHOW, PLAY ime fajl, KEY ime ctrl+m; ADDRESS QUILL \"bold\"",
        "QUILL MACRO LIST|SHOW, PLAY name file, KEY name ctrl+m; ADDRESS QUILL \"bold\"",
    ),
    (
        "QUILL WRITE MODE <fajl>, ON|OFF, SOUND ON, PAPER NIGHT, GOAL 500",
        "QUILL WRITE MODE <file>, ON|OFF, SOUND ON, PAPER NIGHT, GOAL 500",
    ),
    ("SYNONYM quick           sinonimi engleske reči", "SYNONYM quick           synonyms of an English word"),
    (
        "QUILL CODES ON|OFF, QUILL CODES <fajl>   oznake ispod strane; ispis",
        "QUILL CODES ON|OFF, QUILL CODES <file>   codes under the page; a list",
    ),
    ("MENU SET QUILLVIEW PAGE|DRAFT|OFF  kako se otvara", "MENU SET QUILLVIEW PAGE|DRAFT|OFF  how it opens"),
    ("QUILL NEW <fajl>        nov prazan dokument", "QUILL NEW <file>        a new empty document"),
    ("QUILL VIEW <fajl>       Markdown prikazan u Neo DOS-u", "QUILL VIEW <file>       Markdown shown in Neo DOS"),
    (
        "QUILL MODE <fajl> TEXT|MARKDOWN|HTML   u drugi režim",
        "QUILL MODE <file> TEXT|MARKDOWN|HTML   into another mode",
    ),
    (
        "QUILL EXPORT <fajl> HTML|EPUB|PDF|DOCX|ODT [TO <izlaz>]",
        "QUILL EXPORT <file> HTML|EPUB|PDF|DOCX|ODT [TO <out>]",
    ),
    (
        "QUILL LETTER, MAIL, MAP, WRITE   dopis, .eml, mapa, brzo pisanje",
        "QUILL LETTER, MAIL, MAP, WRITE   letter, .eml, map, quick writing",
    ),
    (
        "Strelice, Home, End     kursor (uz Ctrl: početak, kraj)",
        "Arrows, Home, End       the cursor (Ctrl: start, end)",
    ),
    ("Backspace               briše slovo pre kursora", "Backspace               deletes the letter before the cursor"),
    (
        "Tab                     sledeće polje, dublja stavka, 4 razmaka",
        "Tab                     next cell, deeper item, 4 spaces",
    ),
    ("F9                      komandna linija; C su prečice", "F9                      the command line; K is Keys"),
    (
        "Alt+F3                  oznake; strelice, Del briše, Enter menja",
        "Alt+F3                  codes; arrows, Del removes, Enter changes",
    ),
    (
        "F5, F6                  stranica, nacrt, oznake; kartice i dugmad",
        "F5, F6                  page, draft, marks; the tabs and buttons",
    ),
    (
        "Delete, Page Up, Page Down  briše napred, strana gore, dole",
        "Delete, Page Up, Page Down  deletes ahead, a page up, down",
    ),
    ("Ctrl+S / Esc            čuva / čuva i zatvara", "Ctrl+S / Esc            saves / saves and closes"),
    (
        "F3, F4                  otvori, sačuvaj kao, sa svakog diska",
        "F3, F4                  open, save as, on any disk",
    ),
    ("Dugmad gore             isto što i tasteri", "Buttons on top          the same as the keys"),
    ("F1                      tasteri u prozoru", "F1                      the keys, in the window"),
    ("Shift+strelice, Ctrl+A  označi, označi sve", "Shift+arrows, Ctrl+A    select, select all"),
    ("Ctrl+C, Ctrl+X, Ctrl+V  kopiraj, iseci, nalepi", "Ctrl+C, Ctrl+X, Ctrl+V  copy, cut, paste"),
    (
        "Ctrl+U, Ctrl+R, Ctrl+F, Ctrl+G  poništi, vrati, traži, sledeće",
        "Ctrl+U, Ctrl+R, Ctrl+F, Ctrl+G  undo, redo, find, next",
    ),
    ("U traženju: Tab zameni sa, Enter zameni, Ctrl+A sve", "In find: Tab replace with, Enter replace, Ctrl+A all"),
    (
        "Ctrl+strelice, klik, Shift+klik  po rečima, kursor, oznaka",
        "Ctrl+arrows, click, Shift+click  by words, cursor, mark",
    ),
    ("Ctrl+E, Ctrl+O          izvoz i štampa, naslovi", "Ctrl+E, Ctrl+O          export and print, headings"),
    ("Ctrl+B, Ctrl+I, Ctrl+K  jako, kurziv, link", "Ctrl+B, Ctrl+I, Ctrl+K  bold, italics, link"),
    (
        "Ctrl+T, Ctrl+N, Ctrl+P  sadržaj, fusnota, znakovi („ ” – …)",
        "Ctrl+T, Ctrl+N, Ctrl+P  contents, footnote, symbols („ ” – …)",
    ),
    ("F7                      ispravi reč sa crvenim tačkama", "F7                      fixes a word with red dots"),
    (
        "F8                      ključne rečenice, rokovi, srodni fajlovi",
        "F8                      key sentences, deadlines, related files",
    ),
    ("Desni klik, Shift+F10   meni za mesto klika", "Right click, Shift+F10  the menu for the place clicked"),
    ("# , ## , ###            naslov, podnaslov", "# , ## , ###            heading, sub-heading"),
    ("- ili *, >              stavka, citat", "- or *, >               item, quote"),
    ("**jako**, [tekst](adr.) jako, link", "**bold**, [text](addr.) bold, link"),
];

/// `MANUAL QUILL`: the chapter (user guide, then reference).
pub fn manual() {
    println!("{}", tr("Pero · priručnik", "Quill · manual"));
    println!("{}", tr("Vodič za korisnika", "User guide"));
    for (k, p) in GUIDE.iter().enumerate() {
        print_wrapped(k + 1, tr(p.0, p.1).as_str());
    }
    println!("{}", tr("Referenca", "Reference"));
    for p in REFERENCE.iter() {
        println!("  {}", tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Lekcija: UCI PERO. Kratka pomoć: F1 u prozoru ili HELP QUILL.",
            "A lesson: LEARN QUILL. Short help: F1 in the window or HELP QUILL."
        )
    );
}

fn print_wrapped(n: usize, text: &str) {
    let mut line = neo_rt::lang::Txt::new();
    let mut first = true;
    let mut used = 0;
    for word in text.split(' ') {
        let wl = word.chars().count();
        if used + wl + 1 > 74 && used > 0 {
            if first {
                head(n, line.as_str());
            } else {
                println!("     {}", line.as_str());
            }
            first = false;
            line = neo_rt::lang::Txt::new();
            used = 0;
        }
        if used > 0 {
            line.push(" ");
            used += 1;
        }
        line.push(word);
        used += wl;
    }
    if first {
        head(n, line.as_str());
    } else {
        println!("     {}", line.as_str());
    }
}

/// The first line of a wrapped paragraph: numbered, or (n = 0) not.
fn head(n: usize, s: &str) {
    if n == 0 {
        println!("  {}", s);
    } else {
        println!("  {}. {}", n, s);
    }
}

/// The chapter for the manual inside Quill's window (F2, round 42).
pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Pero · priručnik (F2)", "Quill · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &GUIDE),
        (("Referenca", "Reference"), &REFERENCE),
        (("Lekcija: Pero za pet minuta", "Lesson: Quill in five minutes"), &STEPS),
    ],
};

const PRACTICE: &str = "RAM:vezba.md";

/// Which step of the lesson is next (0 = not started).
static STEP: AtomicU8 = AtomicU8::new(0);

pub(crate) const STEPS: [Pair; 5] = [
    (
        "1/5: Otvori vežbu: PERO OTVORI RAM:vezba.md. Kucaj # i razmak i napiši naslov (ili ga izaberi u prvoj listi na kartici Početak). Esc čuva i zatvara.",
        "1/5: Open the practice copy: QUILL OPEN RAM:vezba.md. Type # and a space and write a heading (or pick it in the first list on the Home tab). Esc saves and closes.",
    ),
    (
        "2/5: Otvori je opet i dodaj dve stavke: Enter posle naslova, dugme za listu na kartici Početak, pa Enter između stavki. F5 pokazuje oznake u fajlu.",
        "2/5: Open it again and add two items: Enter after the heading, the list button on the Home tab, then Enter between them. F5 shows the marks in the file.",
    ),
    (
        "3/5: Istakni jednu reč: obeleži je (Shift i strelice) pa klikni B. Sačuvaj sa Ctrl+S pa Esc.",
        "3/5: Make one word stand out: mark it (Shift and the arrows), then click B. Save with Ctrl+S, then Esc.",
    ),
    (
        "4/5: Otvori je opet, obeleži naslov, pa na kartici Početak izaberi font, veličinu i dugme za sredinu. Esc: Pero pravi RAM:vezba.odt, jer fontovi ne staju u .md.",
        "4/5: Open it again, mark the heading, then pick a font, a size and the centre button on the Home tab. Esc: Quill makes RAM:vezba.odt, because fonts do not fit in .md.",
    ),
    (
        "5/5: Napravi PDF: otvori RAM:vezba.odt, na kartici Fajl klikni Izvoz i štampa, pa PDF. Ili PERO IZVEZI RAM:vezba.odt PDF.",
        "5/5: Make a PDF: open RAM:vezba.odt, on the File tab click Export, print, then PDF. Or QUILL EXPORT RAM:vezba.odt PDF.",
    ),
];

/// Is step `k` (0-based) done, looking at the practice file?
pub(crate) fn done(shell: &Shell, k: usize) -> bool {
    let mut buf = [0u8; 4096];
    if k >= 3 {
        let made = if k == 3 { "RAM:vezba.odt" } else { "RAM:vezba.pdf" };
        return shell.read_all(made, &mut buf).is_some_and(|n| n > 0);
    }
    let Some(n) = shell.read_all(PRACTICE, &mut buf) else {
        return false;
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    match k {
        0 => text.lines().next().is_some_and(|l| l.trim_start().starts_with("# ")),
        1 => {
            text.lines()
                .filter(|l| {
                    let t = l.trim_start();
                    t.starts_with("- ") || t.starts_with("* ")
                })
                .count()
                >= 2
        }
        _ => text.split("**").count() >= 3,
    }
}

/// `LEARN QUILL [CHECK|AGAIN]` (SR `UCI PERO [PROVERI|PONOVO]`).
pub fn learn(shell: &mut Shell, arg: &str) {
    let w = arg.split_whitespace().next().unwrap_or("");
    let is = |a: &str, b: &str| w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b);
    if is("again", "ponovo") || STEP.load(Ordering::Relaxed) == 0 {
        STEP.store(1, Ordering::Relaxed);
        println!(
            "{}",
            tr(
                "Lekcija: Pero za pet minuta. Radiš na vežbi RAM:vezba.md; ništa pravo se ne dira.",
                "Lesson: Quill in five minutes. You work on the practice copy RAM:vezba.md; nothing real is touched."
            )
        );
        say_step(0);
        return;
    }
    let k = (STEP.load(Ordering::Relaxed) - 1) as usize;
    if k >= STEPS.len() {
        under_the_hood();
        return;
    }
    if is("check", "proveri") || w.is_empty() {
        if done(shell, k) {
            println!("{}", tr("Odlično, urađeno.", "Well done, that's it."));
            STEP.store(k as u8 + 2, Ordering::Relaxed);
            if k + 1 < STEPS.len() {
                say_step(k + 1);
            } else {
                under_the_hood();
            }
        } else {
            println!("{}", tr("Još nije; evo opet:", "Not yet; here it is again:"));
            say_step(k);
        }
    }
}

fn say_step(k: usize) {
    print_wrapped(0, tr(STEPS[k].0, STEPS[k].1).as_str());
    println!("{}", tr("   Kad uradiš: UCI PERO PROVERI.", "   When it is done: LEARN QUILL CHECK."));
}

fn under_the_hood() {
    println!("{}", tr("Ispod haube:", "Under the hood:"));
    println!(
        "{}",
        tr(
            "  Isto bez prozora: PERO VIEW RAM:vezba.md prikazuje ga; PERO MODE ... HTML pravi HTML; PERO IZVEZI ... EPUB pravi knjigu.",
            "  The same without a window: QUILL VIEW RAM:vezba.md shows it; QUILL MODE ... HTML makes HTML; QUILL EXPORT ... EPUB makes a book."
        )
    );
    println!(
        "{}",
        tr(
            "  Lekcija je gotova. UCI PERO PONOVO kreće iz početka.",
            "  The lesson is done. LEARN QUILL AGAIN starts over."
        )
    );
}
