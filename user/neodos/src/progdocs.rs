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

pub const PAGES: [Page; 17] = [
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
        name: ("Hi Fi Sound Box · Disk", "Hi Fi Sound Box · Disc"),
        what: (
            "CD plejer na stolu: disk koji se vrti, spisak pesama, velika dugmad; pamti gde si stao.",
            "The CD player on the desk: a spinning disc, the list of tracks, big buttons; it keeps where you stopped.",
        ),
        based: (
            "Neo kod (Rust), neo-wave.library; ugledano na 3DO CD Player (1993), CDTV (1991) i CD32 (1993).",
            "Neo's own code (Rust), neo-wave.library; modelled on the 3DO CD Player (1993), CDTV (1991) and CD32 (1993).",
        ),
        first: [
            ("SOUNDBOX (i GRAMOFON) otvara prozor sa WAV i MP3 fajlovima iz DH0:Music/.", "SOUNDBOX (or GRAMOPHONE) opens the window with the WAV and MP3 files of DH0:Music/."),
            ("Strelice biraju, Enter pušta, Razmak pauzira.", "The arrows choose, Enter plays, Space pauses."),
            ("Esc pamti mesto; sledeći put Enter nastavlja.", "Esc keeps the place; next time Enter goes on."),
        ],
        keys_help: (
            "Gore, dole, Enter, Razmak, N, P, S, levo, desno (5 s), miš; F1 pomoć, F2 priručnik, O fascikla, V vizuelizator, R radio; SOUNDBOX SKIN; PRIRUCNIK SOUNDBOX, UCI SOUNDBOX.",
            "Up, down, Enter, Space, N, P, S, left, right (5 s), the mouse; F1 help, F2 manual, O folder, V visualiser, R radio; SOUNDBOX SKIN; MANUAL SOUNDBOX, LEARN SOUNDBOX.",
        ),
    },
    Page {
        keys: &["production", "produkcija"],
        name: ("Produkcija", "Production"),
        what: (
            "Pravi muziku: četiri trake sa paternima, pesma do 64 takta i mikser; izvozi WAV, trake i MIDI.",
            "Makes music: four tracks of patterns, a song of up to 64 bars and a mixer; exports WAV, tracks and MIDI.",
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
