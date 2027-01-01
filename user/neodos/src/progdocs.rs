//! Short in-app help for every program, step 733 (docs/HELP.md, *Manuals
//! by version*): one quick-start page per program in Serbian and English:
//! what it is, what it is based on (as in its About), the three things you
//! will do first and its keys. F1 on the desk (or pull-down Help › *This
//! program*) opens the page of the window in front; Neo DOS `HELP
//! <program>` and `HELP PROGRAMS` the same. The pages follow the system
//! language (372 to 374); Cyrillic comes from the Latin text.
//!
//! Inspired by: WinHelp (Windows 3.0, 1990), AmigaGuide per program
//! (AmigaOS 3.0, 1992); Serbian angle: the step-by-step pages of *Računari
//! u vašoj kući* (Galaksija, 1984).

use crate::tr;
use neo_rt::println;

type Pair = (&'static str, &'static str);

pub struct Page {
    /// Words that find it: the command, the window's title, SR and EN names.
    pub keys: &'static [&'static str],
    pub name: Pair,
    pub what: Pair,
    pub based: Pair,
    pub first: [Pair; 3],
    pub keys_help: Pair,
}

pub const PAGES: [Page; 37] = [
    Page {
        keys: &["neodos", "neo dos", "dos", "shell", "terminal"],
        name: ("Neo DOS", "Neo DOS"),
        what: (
            "Komandna linija Nea: sve što radi radni sto, ovde se kuca rečima, na srpskom ili engleskom.",
            "Neo's command line: everything the desk does can be typed here in words, in Serbian or English.",
        ),
        based: (
            "Neo kod (Rust); ugledano na AmigaDOS 1.3 do 3.1 (Commodore, 1985 do 1994).",
            "Neo's own code (Rust); modelled on AmigaDOS 1.3 to 3.1 (Commodore, 1985 to 1994).",
        ),
        first: [
            ("DIR pokazuje fajlove, CD DH0: menja mesto.", "DIR shows the files, CD DH0: changes place."),
            (
                "HELP TOPICS: teme pomoći; <NAREDBA> ? daje šablon.",
                "HELP TOPICS: the help topics; <COMMAND> ? gives the template.",
            ),
            (
                "Klik na red pa klik na drugi red kopira tekst; Ctrl+V ga kuca (CLIP).",
                "A click on a line, then on another, copies the text; Ctrl+V types it (CLIP).",
            ),
        ],
        keys_help: (
            "Gore i Dole: ranije naredbe; Tab: dopuna; Ctrl+X: briše red; točkić: unazad.",
            "Up and Down: earlier commands; Tab: completion; Ctrl+X: clears the line; wheel: back.",
        ),
    },
    Page {
        keys: &["desk", "welcome", "dobrodosli", "dobrodošli", "radni sto", "sto"],
        name: ("Radni sto", "The desk"),
        what: (
            "Prozori, Traka dole, meni gore i Dijana: odatle se sve pokreće.",
            "Windows, the Bar below, the menu bar at the top and Dijana: everything starts here.",
        ),
        based: (
            "Neo kod; ugledano na Workbench (Amiga, 1985) i klasični Mac (1984).",
            "Neo's own code; modelled on Workbench (Amiga, 1985) and the classic Mac (1984).",
        ),
        first: [
            ("Win taster sam otvara Neo meni.", "The Win key alone opens the Neo menu."),
            (
                "Win+L menja izgled; Win+Shift+L zaključava ekran.",
                "Win+L changes the look; Win+Shift+L locks the screen.",
            ),
            ("Desni klik na sto ili prozor daje meni.", "A right click on the desk or a window gives a menu."),
        ],
        keys_help: (
            "Win+Tab, Win+H, Win+W, Win+F, Win+M, Win+E; F1: pomoć za prozor ispred.",
            "Win+Tab, Win+H, Win+W, Win+F, Win+M, Win+E; F1: help for the window in front.",
        ),
    },
    Page {
        keys: &["calculator", "calculat", "kalkulator", "digitron"],
        name: ("Kalkulator", "Calculator"),
        what: ("Pločica na stolu za brz račun.", "A tile on the desk for quick sums."),
        based: ("Neo kod; ugledano na Calculator (Mac, 1984).", "Neo's own code; modelled on Calculator (Mac, 1984)."),
        first: [
            ("Klik na cifre i znake, = daje rezultat.", "Click the digits and signs, = gives the result."),
            ("C briše.", "C clears."),
            ("Pomeri pločicu prevlačenjem.", "Move the tile by dragging it."),
        ],
        keys_help: ("Miš.", "The mouse."),
    },
    Page {
        keys: &["caretaker", "domar", "tasks", "procs"],
        name: ("Domar", "Caretaker"),
        what: (
            "Ko radi i koliko: zadaci, procesor, temperatura; drži ili pusti program.",
            "Who works and how much: tasks, processor, temperature; hold or let go a program.",
        ),
        based: (
            "Neo kod; ugledano na Exec (AmigaOS, 1985) i BeOS Deskbar (1996).",
            "Neo's own code; modelled on Exec (AmigaOS, 1985) and the BeOS Deskbar (1996).",
        ),
        first: [
            ("Neo › Domar otvara prozor.", "Neo › Caretaker opens the window."),
            ("Drži / Idi zaustavlja i pušta program.", "Hold / Go stops and lets go a program."),
            ("Zašto? kaže zašto je program spor.", "Why? says why a program is slow."),
        ],
        keys_help: (
            "Win+Shift+Esc: kontrolna tabla (kasnije); u Neo DOS-u TASKS, FREEZE.",
            "Win+Shift+Esc: the control board (later); in Neo DOS TASKS, FREEZE.",
        ),
    },
    Page {
        keys: &["drawer", "fioka", "cabinet", "ormar"],
        name: ("Fioka", "Drawer"),
        what: (
            "Fajlovi jednog diska kao ikone, napravljene od samih fajlova.",
            "One volume's files as icons made from the files themselves.",
        ),
        based: (
            "Neo kod; ugledano na Workbench fioke (Amiga, 1985).",
            "Neo's own code; modelled on Workbench drawers (Amiga, 1985).",
        ),
        first: [
            ("DRAWER DH0: GO otvara fioku sa tasterima i mišem.", "DRAWER DH0: GO opens a drawer with keys and mouse."),
            ("Klik bira ikonu, drugi klik ili Enter je otvara.", "A click chooses an icon, a second click or Enter opens it."),
            ("DATATYPE <fajl> kaže šta je fajl.", "DATATYPE <file> says what a file is."),
        ],
        keys_help: (
            "Strelice biraju; H (F3) skriveni; N (F4) beleške; L veza; desni klik meni; Esc nazad u Neo DOS.",
            "Arrows choose; H (F3) hidden; N (F4) notes; L link; right click menu; Esc back to Neo DOS.",
        ),
    },
    Page {
        keys: &["sysinfo", "neo sysinfo", "bench", "meter", "merac"],
        name: ("Neo SysInfo i Merač", "Neo SysInfo and Meter"),
        what: (
            "Brzina ovog računara prema Pi 5, Zen 2 i Intel računarima; Merač pokazuje VRAM, RAM i disk.",
            "This computer's speed against a Pi 5, Zen 2 and Intel PCs; the Meter shows VRAM, RAM and disk.",
        ),
        based: (
            "Neo kod; ugledano na SysInfo (Amiga, Nic Wilson, 1990-e).",
            "Neo's own code; modelled on SysInfo (Amiga, Nic Wilson, 1990s).",
        ),
        first: [
            ("Neo › Neo SysInfo.", "Neo › Neo SysInfo."),
            ("BENCH meri, BENCH SAVE čuva rezultat.", "BENCH measures, BENCH SAVE keeps the result."),
            ("AVAIL pokazuje memoriju na Amiga način.", "AVAIL shows the memory the Amiga way."),
        ],
        keys_help: ("Miš.", "The mouse."),
    },
    Page {
        keys: &["talas", "wave"],
        name: ("Hi Fi Sound Box › Talas", "Hi Fi Sound Box › Wave"),
        what: (
            "Uređivač zvuka: seci, utišaj, pojačaj, odjek, markeri i regioni.",
            "The sound editor: cut, fade, normalise, echo, markers and regions.",
        ),
        based: (
            "neo-wave.library; ugledano na Audacity (2000) i Sound Forge (1993).",
            "neo-wave.library; modelled on Audacity (2000) and Sound Forge (1993).",
        ),
        first: [
            (
                "TALAS OPEN <fajl.wav> ili SAMPLES MAKE pa SAMPLES kick.",
                "TALAS OPEN <file.wav> or SAMPLES MAKE, then SAMPLES kick.",
            ),
            ("TALAS VIEW, PLAY, CUT, UNDO.", "TALAS VIEW, PLAY, CUT, UNDO."),
            ("TALAS SAVE <fajl.wav>.", "TALAS SAVE <file.wav>."),
        ],
        keys_help: (
            "Naredbe u Neo DOS-u; muziku pušta prozor Hi Fi Sound Box (SOUNDBOX).",
            "Commands in Neo DOS; the Hi Fi Sound Box window (SOUNDBOX) plays music.",
        ),
    },
    Page {
        keys: &["tester", "testerski sto"],
        name: ("Testerski sto", "Tester's desk"),
        what: (
            "Spisak test zadataka ovog ISO-a, sa Prošlo / Palo / Preskočeno i izvozom.",
            "This ISO's test tasks, with Passed / Failed / Skipped and an export.",
        ),
        based: ("Neo kod; ugledano na Ubuntu Apport (2007).", "Neo's own code; modelled on Ubuntu Apport (2007)."),
        first: [
            ("TESTER TASKS.", "TESTER TASKS."),
            ("TESTER PASS <n> ili FAIL <n>.", "TESTER PASS <n> or FAIL <n>."),
            ("TESTER EXPORT na stik.", "TESTER EXPORT to a stick."),
        ],
        keys_help: ("Naredbe u Neo DOS-u.", "Commands in Neo DOS."),
    },
    Page {
        keys: &["renewal", "obnova", "update"],
        name: ("Obnova", "Renewal"),
        what: (
            "Osvežava instalirani Neo sa fleša: pokaže šta je novo, jedno dugme, i povratak na raniju verziju.",
            "Updates the installed Neo from a flash stick: shows what is new, one button, and a way back.",
        ),
        based: (
            "Neo kod; ugledano na Grunch (MorphOS, oko 2012).",
            "Neo's own code; modelled on Grunch (MorphOS, around 2012).",
        ),
        first: [
            (
                "Stavi neo-update.tar (ili neo-update-delta.tar) na FAT32 stik.",
                "Put neo-update.tar (or neo-update-delta.tar) on a FAT32 stick.",
            ),
            ("OBNOVA pokazuje šta donosi.", "RENEWAL shows what it brings."),
            ("OBNOVA URADI osvežava; OBNOVA NAZAD vraća.", "RENEWAL DO updates; RENEWAL BACK goes back."),
        ],
        keys_help: ("Neo › Obnova.", "Neo › Renewal."),
    },
    Page {
        keys: &["lock", "zakljucaj", "lock screen"],
        name: ("Zaključan ekran", "Lock screen"),
        what: (
            "Prekriva sto dok nisi tu; PIN otključava, a nijedan program ne vidi šta kucaš.",
            "Covers the desk while you are away; the PIN opens it, and no program sees what you type.",
        ),
        based: (
            "Neo kod; ugledano na MorphOS zaključavanje i Win+L u Windows XP (2001).",
            "Neo's own code; modelled on the MorphOS lock and Win+L in Windows XP (2001).",
        ),
        first: [
            ("LOCK PIN <pin> postavlja PIN.", "LOCK PIN <pin> sets the PIN."),
            ("Win+Shift+L zaključava.", "Win+Shift+L locks."),
            ("PIN pa Enter otključava.", "The PIN, then Enter, opens it."),
        ],
        keys_help: ("Win+Shift+L; Win+L ostaje promena izgleda.", "Win+Shift+L; Win+L stays the look switch."),
    },
    Page {
        keys: &["quill", "pero"],
        name: ("Pero", "Quill"),
        what: (
            "Program za pisanje: tekst, Markdown i HTML, izvoz u PDF, EPUB i HTML.",
            "The writing program: text, Markdown and HTML, export to PDF, EPUB and HTML.",
        ),
        based: (
            "Neo kod (Rust); Markdown po Džonu Gruberu (2004).",
            "Neo's own code (Rust); Markdown after John Gruber (2004).",
        ),
        first: [
            ("PERO OTVORI <fajl.md> otvara prozor za pisanje.", "QUILL OPEN <file.md> opens the writing window."),
            ("Esc čuva i zatvara; Ctrl+S samo čuva.", "Esc saves and closes; Ctrl+S only saves."),
            ("PERO IZVEZI <fajl> PDF pravi PDF za štampu.", "QUILL EXPORT <file> PDF makes a PDF to print."),
        ],
        keys_help: (
            "Strelice, Home, End; F1 pomoć; PRIRUCNIK PERO, UCI PERO.",
            "Arrows, Home, End; F1 help; MANUAL QUILL, LEARN QUILL.",
        ),
    },
    Page {
        keys: &["room", "soba"],
        name: ("Soba 2.5D", "The Room (2.5D)"),
        what: (
            "Fascikla kao soba: fajlovi su predmeti na podu (sveska, ram, ploča, rolna filma, kutija).",
            "A folder as a room: the files are objects on the floor (notebook, frame, record, film reel, box).",
        ),
        based: (
            "Neo kod (Rust) na biblioteci neo-25dgui; ugledano na SGI fsn (IRIX, 1992).",
            "Neo's own code (Rust) on the neo-25dgui library; modelled on SGI fsn (IRIX, 1992).",
        ),
        first: [
            ("SOBA otvara Documents kao sobu.", "ROOM opens Documents as a room."),
            ("Strelice biraju, Enter otvara (tekst u Peru).", "Arrows choose, Enter opens (a text in Quill)."),
            ("F ili Esc: nazad na ravan sto.", "F or Esc: back to the flat desk."),
        ],
        keys_help: (
            "Strelice, Enter, Backspace gore, F ravno; PRIRUCNIK SOBA, UCI SOBA, BENCH 25D.",
            "Arrows, Enter, Backspace up, F flat; MANUAL ROOM, LEARN ROOM, BENCH 25D.",
        ),
    },
    Page {
        keys: &["film", "neofilm"],
        name: ("NeoFilm", "NeoFilm"),
        what: (
            "Mala montažna soba: klipovi u nizu, rez, naslov i muzika, izvoz za Shotcut.",
            "A small cutting room: clips in a row, a cut, a title and music, an export for Shotcut.",
        ),
        based: (
            "Neo kod (Rust); projekat je tekst, izvoz MLT XML; ugledano na Premiere Elements (Adobe, 2004) i Shotcut (2011).",
            "Neo's own code (Rust); the project is text, the export MLT XML; modelled on Premiere Elements (Adobe, 2004) and Shotcut (2011).",
        ),
        first: [
            ("FILM otvara prozor; levo su klipovi iz DH0:Videos/ i DH0:Music/.", "FILM opens the window; the clips of DH0:Videos/ and DH0:Music/ are on the left."),
            ("Enter stavlja klip na traku; Tab vodi na traku, S seče.", "Enter puts a clip on the track; Tab goes to the timeline, S cuts."),
            ("Ctrl+E piše .mlt za Shotcut; Esc čuva i zatvara.", "Ctrl+E writes an .mlt for Shotcut; Esc keeps and closes."),
        ],
        keys_help: (
            "Tab, strelice, Enter, S, Del, Razmak, miš; T naslov, G vodič, M tiša muzika; F1 pomoć; FILM ENGINE; PRIRUCNIK FILM, UCI FILM.",
            "Tab, arrows, Enter, S, Del, Space, the mouse; T title, G guide, M quieter music; F1 help; FILM ENGINE; MANUAL FILM, LEARN FILM.",
        ),
    },
    Page {
        keys: &["soundbox", "gramophone", "gramofon", "radio"],
        name: ("Hi Fi Sound Box", "Hi Fi Sound Box"),
        what: (
            "Muzika u jednom prozoru sa pet soba: slušaj, uredi, pravi, snimaj, zvuci sistema. Pamti gde si stao.",
            "Music in one window with five rooms: listen, edit, make, record, the system's sounds. It keeps where you stopped.",
        ),
        based: (
            "Neo kod (Rust), neo-wave.library; ugledano na 3DO CD Player (1993), CDTV (1991) i CD32 (1993).",
            "Neo's own code (Rust), neo-wave.library; modelled on the 3DO CD Player (1993), CDTV (1991) and CD32 (1993).",
        ),
        first: [
            ("SOUNDBOX (i GRAMOFON) otvara prozor sa muzikom iz DH0:Music/: WAV, FLAC, MP3, OGG i Opus; SOUNDBOX <pesma> odmah pušta.", "SOUNDBOX (or GRAMOPHONE) opens the window with the music of DH0:Music/: WAV, FLAC, MP3, OGG and Opus; SOUNDBOX <song> plays it at once."),
            ("Strelice biraju, Enter pušta, Razmak pauzira, / traži, E otvara pesmu za sečenje.", "The arrows choose, Enter plays, Space pauses, / searches, E opens the song to be cut."),
            ("Esc pamti mesto; sledeći put Enter nastavlja.", "Esc keeps the place; next time Enter goes on."),
        ],
        keys_help: (
            "Alt+1 do 5 sobe, Alt+Q reci mu, Alt+W prostor; strelice, Enter, Razmak, N, P, S, / traži, E uredi, miš; F1, F2 priručnik, V omot ili spektar, Q kvalitet, R radio; SOUNDBOX SKIN; PRIRUCNIK SOUNDBOX, UCI SOUNDBOX.",
            "Alt+1 to 5 rooms, Alt+Q tell it, Alt+W workspace; arrows, Enter, Space, N, P, S, / search, E edit, the mouse; F1, F2 manual, V cover or spectrum, Q quality, R radio; SOUNDBOX SKIN; MANUAL SOUNDBOX, LEARN SOUNDBOX.",
        ),
    },
    Page {
        keys: &["production", "produkcija"],
        name: ("Produkcija", "Production"),
        what: (
            "Pravi muziku: 4 do 16 traka sa paternima, pesma do 64 takta i mikser; izvozi WAV, trake i MIDI.",
            "Makes music: 4 to 16 tracks of patterns, a song of up to 64 bars and a mixer; exports WAV, tracks and MIDI.",
        ),
        based: (
            "Neo kod (Rust), neo-studio.library; ugledano na FL Studio (1997), LMMS (2004) i Amiga trekere (1987).",
            "Neo's own code (Rust), neo-studio.library; modelled on FL Studio (1997), LMMS (2004) and Amiga trackers (1987).",
        ),
        first: [
            ("PRODUKCIJA DEMO otvara gotov čoček u 9/8.", "PRODUCTION DEMO opens a ready čoček in 9/8."),
            ("Razmak pušta, klik stavlja ili skida notu, Tab menja traku.", "Space plays, a click puts or takes a note, Tab changes the track."),
            ("1 note, 2 pesma, 3 mikser; S čuva, E izvozi.", "1 the notes, 2 the song, 3 the mixer; S saves, E exports."),
        ],
        keys_help: (
            "1 2 3, Razmak, Tab, strelice, Enter, , . + -, N B D X, I T M K L G, V, Q W, U, O S E, miš; F1 pomoć, F2 priručnik; PRODUKCIJA NEW, SET, EXPORT, IMPORT; UCI PRODUKCIJA.",
            "1 2 3, Space, Tab, arrows, Enter, , . + -, N B D X, I T M K L G, V, Q W, U, O S E, the mouse; F1 help, F2 manual; PRODUCTION NEW, SET, EXPORT, IMPORT; LEARN PRODUCTION.",
        ),
    },
    Page {
        keys: &["suitcase", "kofer", "deskpic", "slikastola"],
        name: ("Kofer (SUITCASE)", "Suitcase (SUITCASE)"),
        what: (
            "Navike sa starog računara u Neo-u: miš, tasteri, sat, slika na stolu, prikačeni programi, obeleživači.",
            "The old computer's habits in Neo: mouse, keys, clock, desk picture, pinned programs, bookmarks.",
        ),
        based: (
            "Neo kod, neo-suitcase.library; ugledano na Windows Easy Transfer (Microsoft, 2007) i Migration Assistant (Apple, 2003).",
            "Neo's own code, neo-suitcase.library; modelled on Windows Easy Transfer (Microsoft, 2007) and Migration Assistant (Apple, 2003).",
        ),
        first: [
            ("S stavlja skript na stik; na starom Windows-u dupli klik na Pack.cmd.", "S puts the script on a stick; on the old Windows double-click Pack.cmd."),
            ("F nađe kofer; Razmak bira šta hoćeš.", "F finds the suitcase; Space chooses what you want."),
            ("Enter počinje, U vraća kako je bilo.", "Enter starts, U puts it back."),
        ],
        keys_help: (
            "Strelice, Razmak, Enter, A, U, O, F, S, miš, desni klik; F1 pomoć; SUITCASE UNPACK PRETEND, ALL, ONLY; DESKPIC <fajl>.",
            "Arrows, Space, Enter, A, U, O, F, S, the mouse, right click; F1 help; SUITCASE UNPACK PRETEND, ALL, ONLY; DESKPIC <file>.",
        ),
    },
    Page {
        keys: &["bluetooth", "plavizub"],
        name: ("Bluetooth (BLUETOOTH)", "Bluetooth (BLUETOOTH)"),
        what: (
            "Bežični miševi, tastature, slušalice i telefoni: uparivanje sa brojem, zvuk, fajlovi u oba smera uz pitanje.",
            "Wireless mice, keyboards, headphones and telephones: pairing with a number, sound, files both ways with a question.",
        ),
        based: (
            "Neo kod, neo-bluetooth.library, po javnoj Bluetooth Core specifikaciji (Bluetooth SIG).",
            "Neo's own code, neo-bluetooth.library, from the public Bluetooth Core Specification (Bluetooth SIG).",
        ),
        first: [
            ("Drži taster za uparivanje na uređaju, u prozoru pritisni S.", "Hold the device's pairing button, press S in the window."),
            ("Izaberi uređaj, Enter; na tastaturi otkucaj prikazan broj.", "Choose the device, Enter; on a keyboard type the number shown."),
            ("Intel adapteru treba fajl: ime piše u prozoru, stavi ga na stik, W.", "An Intel adapter needs a file: the window says its name, put it on a stick, W."),
        ],
        keys_help: (
            "Strelice, Enter, S, D, F, O, T, R, U, W, Y, N, desni klik; BLUETOOTH LIST, SCAN, PAIR 1, SEND <fajl>; SOUND OUT BLUETOOTH; UCI TELEFON.",
            "Arrows, Enter, S, D, F, O, T, R, U, W, Y, N, right click; BLUETOOTH LIST, SCAN, PAIR 1, SEND <file>; SOUND OUT BLUETOOTH; LEARN PHONE.",
        ),
    },
    Page {
        keys: &["filters", "formati"],
        name: ("Formati dokumenata (FILTERS)", "Document formats (FILTERS)"),
        what: (
            "Šta Pero čita i piše: Word, ODT, RTF i stari dokumenti (QL Quill, WordStar, Amiga); svaki se može isključiti.",
            "What Quill reads and writes: Word, ODT, RTF and old documents (QL Quill, WordStar, Amiga); each can be off.",
        ),
        based: (
            "Neo kod, neo-office.library; ugledano na Amiga datatypes (1992) i dodatke AbiWord-a (1998).",
            "Neo's own code, neo-office.library; modelled on Amiga datatypes (1992) and AbiWord's plugins (1998).",
        ),
        first: [
            ("Dupli klik na .rtf ili stari dokument otvara ga u Peru.", "A double click on an .rtf or an old document opens it in Quill."),
            ("Stari dokument nastavlja kao .odt; original se ne menja.", "An old document goes on as .odt; the original is not changed."),
            ("FILTERS pokazuje spisak; Enter uključuje i isključuje.", "FILTERS shows the list; Enter turns one on and off."),
        ],
        keys_help: (
            "Strelice, Enter, A dodaj, Del ukloni svoj, miš, desni klik; FILTERS LIST, ON, OFF, ADD, REMOVE, TEST <fajl>.",
            "Arrows, Enter, A add, Del remove yours, the mouse, right click; FILTERS LIST, ON, OFF, ADD, REMOVE, TEST <file>.",
        ),
    },
    Page {
        keys: &["fonts", "fontovi"],
        name: ("Fontovi (FONTS)", "Fonts (FONTS)"),
        what: (
            "Svi fontovi za Pero, svaki napisan sobom: obično, masno, koso i oboje.",
            "Every font Quill has, each written in itself: plain, bold, italic and both.",
        ),
        based: (
            "Neo kod, neo-font.library; fontovi su slobodni: Noto, PT, Liberation, DejaVu i drugi (FONTS:LICENCES.txt).",
            "Neo's own code, neo-font.library; the fonts are free ones: Noto, PT, Liberation, DejaVu and more (FONTS:LICENCES.txt).",
        ),
        first: [
            ("Strelice ili klik biraju font; desno je kako izgleda.", "Arrows or a click pick a font; its look is at the right."),
            (
                "Dole su Sistem, Natpisi ikona, Dokumenti i Neo DOS: dugme stavlja izabrani font.",
                "Below are System, Icons' names, Documents and Neo DOS: the button puts the chosen font there.",
            ),
            ("Dva klika na svoj .ttf u Fioci, pa Instaliraj.", "Two clicks on a .ttf of yours in the Drawer, then Install."),
        ],
        keys_help: (
            "Strelice, + i - veličina, S sistem, N ikone, D dokumenti, O Neo DOS, L sve kao izgled; FONTS SET ICONS \"PT Sans\" 9, TEXT 1..8, LIST, CHECK, VIEW, INSTALL, STAR, SHAPE. Zvezdica (*): omiljeni.",
            "Arrows, + and - the size, S system, N icons, D documents, O Neo DOS, L all as the look; FONTS SET ICONS \"PT Sans\" 9, TEXT 1..8, LIST, CHECK, VIEW, INSTALL, STAR, SHAPE. A star (*): favourite.",
        ),
    },
    Page {
        keys: &["chart", "grafikon"],
        name: ("Grafikon (CHART)", "Chart (CHART)"),
        what: (
            "Od male tabele pravi pitu, trake, stubove ili liniju, za Pero ili kao sliku PNG i SVG.",
            "Makes a pie, bars, columns or a line from a small table, for Quill or as a PNG or SVG picture.",
        ),
        based: (
            "Neo kod, neo-chart.library; brojevi ostaju u samoj slici (PNG), pa se grafikon opet otvara.",
            "Neo's own code, neo-chart.library; the numbers stay in the picture itself (PNG), so a chart opens again.",
        ),
        first: [
            ("Ukucaj ime, Enter, broj, Enter; slika se menja uz kucanje.", "Type a name, Enter, a number, Enter; the picture follows."),
            ("Gore izaberi pitu, trake, stubove ili liniju i upiši naslov.", "Pick pie, bars, columns or line on top and write a title."),
            ("Gotovo ga stavlja u dokument ili pita gde da ga sačuva.", "Done puts it in the document, or asks where to save it."),
        ],
        keys_help: (
            "Strelice, Enter, Tab; Ctrl+V tabela, Ctrl+N nov red, Ctrl+D briše red, Ctrl+G pa P T S L vrsta, Ctrl+S gotovo; CHART troskovi.csv PIE TITLE \"Maj\" TO maj.svg.",
            "Arrows, Enter, Tab; Ctrl+V a table, Ctrl+N a new row, Ctrl+D deletes one, Ctrl+G then P B C L the kind, Ctrl+S done; CHART costs.csv PIE TITLE \"May\" TO may.svg.",
        ),
    },
    Page {
        keys: &["charset", "starapisma"],
        name: ("Stara pisma (CHARSET)", "Old letters (CHARSET)"),
        what: (
            "Nalazi tekstove u starim kodnim stranama (YUSCII, DOS, Windows, Mac) i pravi od njih UTF-8.",
            "Finds texts in the old code pages (YUSCII, DOS, Windows, Mac) and makes them UTF-8.",
        ),
        based: (
            "Neo kod, neo-locale.library; ugledano na uchardet (freedesktop.org, 2015) i CharsetConvert (MorphOS).",
            "Neo's own code, neo-locale.library; modelled on uchardet (freedesktop.org, 2015) and CharsetConvert (MorphOS).",
        ),
        first: [
            ("CHARSET otvara prozor sa spiskom starih tekstova.", "CHARSET opens the window with the list of old texts."),
            ("Čitaj uzorak: ako su č, ć, š i ž dobri, Enter.", "Read the sample: if č, ć, š and ž are right, Enter."),
            ("Stari fajl ostaje pored novog, kao .old.", "The old file stays beside the new one, as .old."),
        ],
        keys_help: (
            "Strelice, Enter, A, K, F, miš, desni klik; F1 pomoć; CHARSET GUESS, FIX … AS, FIX ALL, LIST; CHARSETCONVERT.",
            "Arrows, Enter, A, K, F, the mouse, right click; F1 help; CHARSET GUESS, FIX … AS, FIX ALL, LIST; CHARSETCONVERT.",
        ),
    },
    Page {
        keys: &["snaps", "snimke", "snimci"],
        name: ("Snaps", "Snaps"),
        what: (
            "USB kamera: fotografija, kratak film, stop-motion, ubrzani snimak i list sveske ispravljen u JPEG.",
            "The USB camera: a photo, a short film, stop motion, time-lapse and a notebook sheet made straight as a JPEG.",
        ),
        based: (
            "Neo kod, neo-snaps.library; ugledano na Photo Booth (Apple, 2005) i Cheese (GNOME, 2007).",
            "Neo's own code, neo-snaps.library; modelled on Photo Booth (Apple, 2005) and Cheese (GNOME, 2007).",
        ),
        first: [
            ("SNIMKE (Win+Shift+C) otvara prozor; dozvoli kameru sa D.", "SNAPS (Win+Shift+C) opens the window; allow the camera with Y."),
            ("1 do 5 biraju šta radiš, Razmak je okidač.", "1 to 5 choose what you do, Space is the shutter."),
            ("Sve je u DH0:Documents/Snaps/ i ne ide nigde drugde.", "All is in DH0:Documents/Snaps/ and goes nowhere else."),
        ],
        keys_help: (
            "1-5, Razmak, T M O Q, G U P S N R A, E, W F Tab Enter, strelice, V X C, miš; F1 pomoć, F2 priručnik; SNIMKE SLIKAJ, FILM, UBRZANO, LIST, SPISAK; UCI SNAPS.",
            "1-5, Space, T M O Q, G U P S N R A, E, W F Tab Enter, arrows, V X C, the mouse; F1 help, F2 manual; SNAPS TAKE, FILM, LAPSE, SCAN, LIST; LEARN SNAPS.",
        ),
    },
    Page {
        keys: &["catch", "catcher", "uhvati"],
        name: ("Sonic Catcher", "Sonic Catcher"),
        what: (
            "Snima zvuk: mikrofon, linijski ulaz ili USB mikrofon, u WAV; merači, talas i spisak snimaka.",
            "Records sound: a microphone, line in or a USB microphone, to WAV; meters, the wave and the takes.",
        ),
        based: (
            "Neo kod (Rust); ugledano na AudioMaster (Amiga, 1987), Sound Recorder (Windows, 1990) i kasetofone.",
            "Neo's own code (Rust); modelled on AudioMaster (Amiga, 1987), Sound Recorder (Windows, 1990) and tape decks.",
        ),
        first: [
            ("UHVATI otvara prozor; I bira ulaz, + i - pojačanje.", "CATCH opens the window; I chooses the input, + and - the gain."),
            ("R počinje i završava snimak, Razmak ga pušta.", "R starts and ends a take, Space plays it."),
            ("L pravi glasniju kopiju, E otvara snimak u Talasu.", "L makes a louder copy, E opens the take in Wave."),
        ],
        keys_help: (
            "R, Razmak, I, K, + -, W, L, E, B, X, strelice, miš; F1 pomoć, F2 priručnik; UHVATI SPISAK, SA, PROBA, U, KVALITET, POJACANJE, CEKAJ; UCI CATCHER.",
            "R, Space, I, K, + -, W, L, E, B, X, arrows, the mouse; F1 help, F2 manual; CATCH LIST, FROM, TEST, TO, QUALITY, GAIN, WAIT; LEARN CATCHER.",
        ),
    },
    Page {
        keys: &["soundfont", "zvucnifont", "sounds", "zvuci", "ambient", "ambijent"],
        name: ("Zvučni fontovi", "Sound fonts"),
        what: (
            "Zvuk za svaki od 40 trenutaka sistema: font po izgledu, ili tvoj iz uređivača.",
            "A sound for each of the system's 40 moments: a font per look, or your own from the editor.",
        ),
        based: (
            "Neo kod, neo-sound.library; ugledano na earcons (1989) i SonicFinder (Apple Macintosh, 1989).",
            "Neo's own code, neo-sound.library; modelled on earcons (1989) and SonicFinder (Apple Macintosh, 1989).",
        ),
        first: [
            ("SOUNDFONT USE AUTO, ili Podešavanja › Zvuk › Prati izgled.", "SOUNDFONT USE AUTO, or Prefs › Sound › Follows the look."),
            ("ZVUCNIFONT UREDI otvara prozor sa svim trenucima.", "SOUNDFONT EDIT opens the window with all the moments."),
            ("S čuva tvoj font u SOUNDS: i pali ga.", "S keeps your font in SOUNDS: and turns it on."),
        ],
        keys_help: (
            "Strelice, P, N, X, V, W, R, U, S, E, miš; F1 pomoć, F2 priručnik; PRIRUCNIK ZVUCNIFONT, UCI ZVUCNIFONT.",
            "Arrows, P, N, X, V, W, R, U, S, E, the mouse; F1 help, F2 manual; MANUAL SOUNDFONT, LEARN SOUNDFONT.",
        ),
    },
    Page {
        keys: &["icons", "ikone", "icon editor"],
        name: ("Uređivač ikona", "The icon editor"),
        what: ("Menja boje seta ikona i uzima pojedine ikone iz drugih setova; sto i Fioka se menjaju odmah.", "Changes an icon set's colours and takes single icons from other sets; the desk and the Drawer change at once."),
        based: ("Neo kod; ugledano na IconEdit (AmigaOS 2.0, 1990) i MagicWB (1992).", "Neo's own code; modelled on IconEdit (AmigaOS 2.0, 1990) and MagicWB (1992)."),
        first: [("Klikni boju seta, pa novu boju.", "Click a colour of the set, then a new colour."), ("C otvara birač boja sa pipetom.", "C opens the colour picker with a pipette."), ("S čuva kao tvoj set; F vraća fabričke boje.", "S keeps it as your set; F brings the factory colours back.")],
        keys_help: ("Levo i desno: ikona; Tab: boja; T: iz drugog seta; O: iz svog; Esc zatvara.", "Left and Right: the icon; Tab: the colour; T: from another set; O: from its own; Esc closes."),
    },
    Page {
        keys: &["lessons", "lekcije", "tutorials", "learn", "uci", "uči"],
        name: ("Lekcije", "Lessons"),
        what: ("Kratke lekcije za programe, sa karticom koja stoji pored programa i proverava korak.", "Short lessons for the programs, with a card that stands beside the program and checks the step."),
        based: ("Neo kod; ugledano na AmigaTutor (Commodore, 1985) i HyperCard stekove (Apple, 1987).", "Neo's own code; modelled on AmigaTutor (Commodore, 1985) and HyperCard stacks (Apple, 1987)."),
        first: [("Enter otvara lekciju.", "Enter opens a lesson."), ("P je probaš u samom programu.", "P tries it in the program itself."), ("Na kartici: Proveri, pa Dalje.", "On the card: Check, then Next.")],
        keys_help: ("Strelice i Enter: izbor; 1 do 9: lekcija; Esc: nazad.", "Arrows and Enter: choose; 1 to 9: a lesson; Esc: back."),
    },
    Page {
        keys: &["colour", "color", "boja"],
        name: ("Birač boja", "Colour picker"),
        what: ("Jedan birač boja za ceo Neo: klizači, pirotski ćilim, boje ikona, skorašnje boje i pipeta.", "One colour picker for all of Neo: sliders, the Pirot kilim, the icons' colours, recent colours and a pipette."),
        based: ("Neo kod; ugledano na birač boja iz MUI 4 (MorphOS, 2005) i pipetu Deluxe Paint-a (1985).", "Neo's own code; modelled on MUI 4's colour requester (MorphOS, 2005) and Deluxe Paint's pipette (1985)."),
        first: [("Klikni boju ili pomeri klizač.", "Click a colour or move a slider."), ("P, pa klik bilo gde na stolu: uzima tu boju.", "P, then a click anywhere on the desk: takes that colour."), ("Enter uzima boju; kod je u ostavi, Ctrl+V ga kuca.", "Enter takes the colour; its code is in the clipboard, Ctrl+V types it.")],
        keys_help: ("Gore i dole: klizač; levo i desno: vrednost; K: upiši kod; U: prethodna; O: suprotna; Esc zatvara.", "Up and Down: the slider; Left and Right: the value; K: type a code; U: the one before; O: the opposite; Esc closes."),
    },
    Page {
        keys: &["osk", "ekrantastatura"],
        name: ("Tastatura na ekranu", "On-screen keyboard"),
        what: ("Kucanje samo mišem, prekidačem ili pokazivačem glavom, u bilo koji program: US, srpska latinica i ćirilica, sa predlozima reči.", "Typing with only a mouse, a switch or a head pointer, in any program: US, Serbian Latin and Cyrillic, with word suggestions."),
        based: ("Neo kod; ugledano na GOK (GNOME, 2003) i On-Screen Keyboard (Windows 2000).", "Neo's own code; modelled on GOK (GNOME, 2003) and the On-Screen Keyboard (Windows 2000)."),
        first: [("Otvori Brzi panel (Win+A) i klikni Tastatura na ekranu.", "Open the Quick panel (Win+A) and click On-screen keyboard."), ("Klikni nekoliko slova, pa predloženu reč iznad njih.", "Click a few letters, then a suggested word above them."), ("Bez klika: Podešavanja › Pristupačnost › Taster se kuca zadržavanjem.", "Without clicking: Prefs › Access › Resting on a key types it.")],
        keys_help: ("OSK ON, OFF, TOP, BOTTOM, DWELL 900; Shift, Ctrl, Alt i Win važe za sledeći taster; taster US/SR/СР menja raspored.", "OSK ON, OFF, TOP, BOTTOM, DWELL 900; Shift, Ctrl, Alt and Win hold for the next key; the US/SR/СР key changes the layout."),
    },
    Page {
        keys: &["hands", "ruke", "mouse", "mis", "miš", "keyrepeat"],
        name: ("Tastatura i miš", "Keyboard and mouse"),
        what: ("Tasteri i miš po tvojoj ruci: spori i odbojni tasteri, ponavljanje, miš sa brojčane tastature, brzina, leva ruka, dupli klik, točkić.", "Keys and the mouse for your hand: slow and bounce keys, the repeat, the mouse from the keypad, speed, the left hand, the double click, the wheel."),
        based: ("Neo kod; ugledano na Easy Access (Mac System 6, 1988), AccessDOS (IBM i Trace Center, 1990-ih) i Input Preferences (Amiga, 1985).", "Neo's own code; modelled on Easy Access (Mac System 6, 1988), AccessDOS (IBM and the Trace Center, 1990s) and Input Preferences (Amiga, 1985)."),
        first: [("Klikni + ili - pored onoga što ti smeta.", "Click + or - beside what bothers you."), ("Probaj odmah dole: kucaj, pa dupli klik.", "Try it at once below: type, then double click."), ("F8 vraća sve kako je bilo na početku.", "F8 puts everything back as it came.")],
        keys_help: ("Strelice: izbor i vrednost; ACCESS SLOW 300, ACCESS BOUNCE 200, ACCESS MOUSEKEYS ON, KEYREPEAT 400 30, MOUSE SPEED 5; Esc zatvara.", "Arrows: choose and change; ACCESS SLOW 300, ACCESS BOUNCE 200, ACCESS MOUSEKEYS ON, KEYREPEAT 400 30, MOUSE SPEED 5; Esc closes."),
    },
    Page {
        keys: &["tune", "ugodi", "tuned"],
        name: ("Podešeno za ovaj PC", "Tuned for this PC"),
        what: ("Meri devet poslova na tvom računaru i čuva najbrži način za svaki; ostaje samo ono što je bar 10 % brže.", "Measures nine jobs on your PC and keeps the fastest way for each; only what is at least 10 % faster stays."),
        based: ("Neo kod; ugledano na SetPatch (AmigaOS, 1980-ih) i ATLAS (Univerzitet Tenesi, 1990-ih).", "Neo's own code; modelled on SetPatch (AmigaOS, 1980s) and ATLAS (University of Tennessee, 1990s)."),
        first: [("Izmeri: traje nekoliko sekundi.", "Measure: takes a few seconds."), ("Koristi: čuva najbrže načine za ovaj računar.", "Use: keeps the fastest ways for this PC."), ("Vrati: svuda običan način.", "Go back: the plain way everywhere.")],
        keys_help: ("T, U, V, Esc; UGODI SHOW, UGODI TEST DISK, UGODI PATH.", "T, U, V, Esc; TUNE SHOW, TUNE TEST DISK, TUNE PATH."),
    },
    Page {
        keys: &["notes", "note", "beleske", "beleške", "zabelezi", "dreamcatcher", "dream catcher"],
        name: ("DreamCatcher beleške", "DreamCatcher notes"),
        what: ("Brza beleška sa bilo kog mesta; beleške su običan tekst na tvom disku.", "A quick note from anywhere; the notes are plain text on your disk."),
        based: ("Neo kod; ugledano na Sidekick (Borland, 1984) i ToDo (AmigaOS, 1990-ih).", "Neo's own code; modelled on Sidekick (Borland, 1984) and ToDo tools (Amiga, 1990s)."),
        first: [("Win+D, otkucaj misao, Enter.", "Win+D, type the thought, Enter."), ("ZABELEZI bez reči pokazuje beleške.", "NOTE without words shows the notes."), ("POMOZI BELESKE DODAJ stavlja one sa datumom u Danas.", "ASSIST NOTES ADD puts the ones with a date into Today.")],
        keys_help: ("Win+D: nova beleška; NOTE DONE <n>: gotova; NOTE FIND <reč>: traži.", "Win+D: a new note; NOTE DONE <n>: done; NOTE FIND <word>: looks for one."),
    },
    Page {
        keys: &["today", "danas"],
        name: ("Danas", "Today"),
        what: ("Zadaci za danas i fajlovi na kojima si radio, na jednom mestu.", "Today's tasks and the files you worked on, in one place."),
        based: ("Neo kod; ugledano na Things (Cultured Code, 2009) i Lotus Agenda (1988).", "Neo's own code; modelled on Things (Cultured Code, 2009) and Lotus Agenda (1988)."),
        first: [("DANAS pokazuje listu.", "TODAY shows the list."), ("DANAS DODAJ predaj izveštaj do petka", "TODAY ADD hand in the report by Friday"), ("DANAS GOTOVO 1 skida prvi zadatak.", "TODAY DONE 1 takes the first task off.")],
        keys_help: ("Pomoć uz tekst (F8 u Peru) šalje rokove ovde.", "Help with a text (F8 in Quill) sends deadlines here."),
    },
    Page {
        keys: &["basic", "neo basic"],
        name: ("Neo BASIC", "Neo BASIC"),
        what: ("Programski jezik ugrađen u Neo: naredbe na srpskom i engleskom, a Neo DOS i programi su mu na dohvat ruke.", "The programming language built into Neo: words in Serbian and English, with Neo DOS and the programs within reach."),
        based: ("Neo kod; ugledano na AMOS (1990), SuperBASIC (Sinclair QL, 1984) i Galaksija BASIC (1983).", "Neo's own code; modelled on AMOS (1990), SuperBASIC (Sinclair QL, 1984) and Galaksija BASIC (1983)."),
        first: [("BASIC PRINT 2+2 radi jedan red.", "BASIC PRINT 2+2 does one line."), ("BASIC <fajl.bas> pokreće program.", "BASIC <file.bas> runs a program."), ("Posle greške otkucaj HELP: objasni je.", "After an error type HELP: it explains it.")],
        keys_help: ("Ctrl+C prekida program; BASIC SHOW <fajl> SR|EN menja jezik reči.", "Ctrl+C stops a program; BASIC SHOW <file> SR|EN changes the words' language."),
    },
    Page {
        keys: &["prefs", "podesavanja", "podešavanja", "settings"],
        name: ("Podešavanja", "Prefs"),
        what: ("Sva podešavanja na jednom mestu, po grupama; pretraga razume i reči iz Windowsa, Mac-a i Amige.", "Every setting in one place, in groups; the search knows the words of Windows, the Mac and the Amiga too."),
        based: ("Neo kod; ugledano na Prefs (AmigaOS 2.0, 1990) i System Preferences (Mac OS X, 2001).", "Neo's own code; modelled on Prefs (AmigaOS 2.0, 1990) and System Preferences (Mac OS X, 2001)."),
        first: [("Win+zarez otvara podešavanja programa ispred.", "Win+comma opens the settings of the program in front."), ("Klikni grupu, pa prekidač: važi odmah.", "Click a group, then a switch: it works at once."), ("PREFS FIND <reč> nalazi podešavanje.", "PREFS FIND <word> finds a setting.")],
        keys_help: ("Strelice i Enter: grupa; Esc: nazad. ENVARC RESTORE vraća staru vrednost.", "Arrows and Enter: a group; Esc: back. ENVARC RESTORE brings an old value back."),
    },
    Page {
        keys: &["sheet", "tablica"],
        name: ("Tablica", "Sheet"),
        what: ("Male tabele sa formulama iz fajlova .csv i .xlsx.", "Small tables with formulas from .csv and .xlsx files."),
        based: ("Neo kod; ugledano na VisiCalc (1979) i TurboCalc (Amiga, 1993).", "Neo's own code; modelled on VisiCalc (1979) and TurboCalc (Amiga, 1993)."),
        first: [("SHEET <fajl> pokazuje tabelu.", "SHEET <file> shows the table."), ("SHEET <fajl> CELL B2 pokazuje ćeliju i njenu formulu.", "SHEET <file> CELL B2 shows a cell and its formula."), ("SHEET <fajl> SAVE <novi.xlsx> čuva u drugom obliku.", "SHEET <file> SAVE <new.xlsx> keeps it in the other form.")],
        keys_help: ("SHEET ? daje šablon; PERO otvara .csv kao tekst.", "SHEET ? gives the template; QUILL opens a .csv as text."),
    },
    Page {
        keys: &["arena", "arena22", "arena 22"],
        name: ("Arena 22", "Arena 22"),
        what: (
            "Borba robota iz kokpita: Beograd na vodi 2126, tri runde, miš i tasteri.",
            "Robots fighting, seen from the cockpit: Belgrade Waterfront 2126, three rounds, mouse and keys.",
        ),
        based: (
            "Neo kod na neo-3dgui.library, sopstvena fizika; ugledano na Trex Warrior (Amiga, 1991).",
            "Neo's own code on neo-3dgui.library, its own physics; modelled on Trex Warrior (Amiga, 1991).",
        ),
        first: [
            ("Pokreni: ARENA22, pa Enter.", "Start it: ARENA22, then Enter."),
            ("W A S D vozi, miš okreće, levi taster puca.", "W A S D drives, the mouse turns, the left button fires."),
            ("Esc pauzira i vraća pokazivač; Esc još jednom izlazi.", "Esc pauses and gives the pointer back; Esc again leaves."),
        ],
        keys_help: (
            "Točkić ili 1 do 5 menja oružje; rakete: drži pa pusti. K upravljanje, F fizika, H savet, M zvuk. Posle runde: strelice ili klik označe, Enter uzima, R izvlači ponovo, T proba novo oružje. Zidovi, kolonada i prozori se ruše; bure gori koliko pokazuje krug. ARENA22 OPTIONS pokazuje kako je podešeno.",
            "The wheel or 1 to 5 changes the weapon; rockets: hold, then let go. K controls, F physics, H a hint, M sound. After a round: arrows or a click mark, Enter takes, R draws again, T tries the new weapon. Walls, the colonnade and windows break; a barrel burns as far as its ring. ARENA22 OPTIONS says how it is set.",
        ),
    },
    Page {
        keys: &["voyager", "putnik", "browser", "pregledac", "pregledač"],
        name: ("Putnik", "Voyager"),
        what: ("Neov pregledač. Danas otvara prozor O Putniku i pamti linkove; veb strane dolaze uz Linux kutiju.", "Neo's web browser. Today it shows About Voyager and keeps links; web pages come with the Linux box."),
        based: ("Neo ljuska oko WebKit-a (kasnije); ime po sondama Voyager (NASA, 1977).", "A Neo shell around WebKit (later); named after the Voyager probes (NASA, 1977)."),
        first: [("PUTNIK pokazuje platinastu kuglu.", "VOYAGER shows the platinum ball."), ("BOOKMARKS IMPORT <fajl> uvozi obeleživače.", "BOOKMARKS IMPORT <file> brings bookmarks in."), ("BOOKMARKS FIND <reč> ih pretražuje.", "BOOKMARKS FIND <word> looks through them.")],
        keys_help: ("Link sa Peru vidiš celim pre otvaranja.", "A link in Quill shows its address before it opens."),
    },
];

pub fn find(word: &str) -> Option<&'static Page> {
    let w = word.trim().trim_matches('"');
    PAGES.iter().find(|p| p.keys.iter().any(|k| k.eq_ignore_ascii_case(w)))
}

/// `HELP <program>`, `HELP PROGRAM <window title>` (F1), `HELP PROGRAMS`.
/// False when the words are no program.
pub fn help(arg: &str) -> bool {
    let arg = arg.trim();
    if arg.eq_ignore_ascii_case("programs") || arg.eq_ignore_ascii_case("programi") {
        println!(
            "{}",
            tr(
                "Pomoć za programe (F1 na prozoru, HELP <program>):",
                "Help for the programs (F1 on a window, HELP <program>):"
            )
        );
        for p in PAGES.iter() {
            println!("  {:<12} {}", p.keys[0], tr(p.name.0, p.name.1));
        }
        return true;
    }
    let (asked, word) = match arg.split_once(' ') {
        Some((p, rest)) if p.eq_ignore_ascii_case("program") => (true, rest),
        _ => (false, arg),
    };
    let Some(p) = find(word).or_else(|| if asked && word.trim().is_empty() { find("desk") } else { None }) else {
        if asked {
            println!(
                "{} {} {}",
                tr("Za", "No short help for"),
                word.trim(),
                tr(
                    "još nema kratke pomoći; HELP PROGRAMS pokazuje koji imaju.",
                    "yet; HELP PROGRAMS lists the ones that have it."
                )
            );
            return true;
        }
        return false;
    };
    println!("{} · {}", tr(p.name.0, p.name.1), tr("kratka pomoć (F1)", "short help (F1)"));
    crate::wrap(if crate::dos_lang() >= 2 { p.what.0 } else { p.what.1 }, 78, crate::dos_lang() == 3);
    println!("{} {}", tr("Na čemu je:", "Based on:"), tr(p.based.0, p.based.1));
    println!("{}", tr("Prve tri stvari:", "The first three things:"));
    for (k, f) in p.first.iter().enumerate() {
        println!("  {}. {}", k + 1, tr(f.0, f.1));
    }
    println!("{} {}", tr("Tasteri:", "Keys:"), tr(p.keys_help.0, p.keys_help.1));
    true
}

/// The page of `word` over a program's window (733, the rest): F1 works
/// while Neo DOS is busy with that very window. Drawn as a panel in the
/// middle; the window draws itself again after the next key or click.
pub fn draw_over(win: &neo_gfx::Window, (w, h): (i32, i32), word: &str) {
    const PAGE: u32 = 0xFBFAF6;
    const INK: u32 = 0x1E1E1E;
    const MUTED: u32 = 0x6A6A6A;
    const ACCENT: u32 = 0x2F6FD0;
    let Some(p) = find(word) else { return };
    let c = &win.canvas;
    let (x, wide) = (16, w - 32);
    let cols = ((wide - 32) / 8) as usize;
    let sr = crate::dos_lang() >= 2;
    let pick = |t: &Pair| if sr { t.0 } else { t.1 };
    // Once to count the lines, once to draw them.
    let mut top = 0;
    for pass in 0..2 {
        let mut y = top + 12;
        let mut line = |s: &'static str, indent: i32, col: u32| {
            crate::manview::wrapped(s, cols - indent as usize, |l| {
                if pass == 1 {
                    c.text(x + 16 + indent * 8, y, tr(l, l).as_str(), 1, col);
                }
                y += 18;
            });
        };
        line(pick(&p.name), 0, ACCENT);
        line(pick(&p.what), 0, INK);
        for f in &p.first {
            line(pick(f), 2, INK);
        }
        line(pick(&p.keys_help), 0, INK);
        line(pick(&p.based), 0, MUTED);
        line(if sr { "Bilo koji taster ili klik zatvara." } else { "Any key or click closes this." }, 0, MUTED);
        let tall = y - top + 8;
        if pass == 0 {
            top = ((h - tall) / 2).max(4);
            c.rect(x, top, wide, tall, PAGE);
            c.frame(x, top, wide, tall, ACCENT);
            c.frame(x + 1, top + 1, wide - 2, tall - 2, ACCENT);
        }
    }
    let _ = win.drawn();
}
