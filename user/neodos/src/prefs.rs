//! One Prefs and one Advanced Prefs (step 699, the owner said yes on 12
//! December 2026).
//!
//! `PREFS` shows the everyday choices by category with what each is set
//! to now and the command that changes it; `PREFS ADVANCED` holds the
//! rest: ENVARC: and the ten versions of a setting, RAD: in memory as an
//! experiment, the hard reset through the BIOS (no longer in the Neo
//! menu), the GPU class modes, the state snapshot's interval. `PREFS FIND
//! <word>` searches both at once, by the Serbian or the English name.
//! The Neo menu's row *Prefs* types `PREFS` here; the pull-down menu Neo
//! has *Prefs* and *Advanced Prefs*.
//!
//! This first part is a list in Neo DOS; the graphic window with the same
//! categories and search comes with the Neo Kit window of steps 617 to
//! 619.
//!
//! Inspired by: the Amiga Prefs drawer (Workbench 2.0, 1990), System
//! Preferences (Mac OS X, 2001), KDE System Settings with search (KDE 4,
//! 2008) and `about:config` as the advanced layer (Firefox, 2004).

use crate::{tr, var_text};
use neo_rt::println;

/// One setting: category (sr, en), name (sr, en), the ENV: name whose
/// value is shown (or ""), the command that changes it, more words to
/// find it by, and whether it is in Advanced Prefs.
struct Pref {
    cat: (&'static str, &'static str),
    name: (&'static str, &'static str),
    env: &'static str,
    how: &'static str,
    words: &'static str,
    advanced: bool,
}

const fn p(
    cat: (&'static str, &'static str),
    name: (&'static str, &'static str),
    env: &'static str,
    how: &'static str,
    words: &'static str,
    advanced: bool,
) -> Pref {
    Pref { cat, name, env, how, words, advanced }
}

const LOOK: (&str, &str) = ("Izgled", "Look");
const SOUND: (&str, &str) = ("Zvuk", "Sound");
const NET: (&str, &str) = ("Mreža", "Network");
const LANG: (&str, &str) = ("Jezik", "Language");
const PROFILE: (&str, &str) = ("Profil korisnika", "User profile");
const EFFECTS: (&str, &str) = ("Efekti", "Effects");
const ACCESS: (&str, &str) = ("Pristupačnost", "Accessibility");
const START: (&str, &str) = ("Start i restart", "Start and restart");
const SETTINGS: (&str, &str) = ("Podešavanja (ENVARC:)", "Settings (ENVARC:)");
const MEMORY: (&str, &str) = ("Memorija i RAD:", "Memory and RAD:");
const GRAPHICS: (&str, &str) = ("Grafika po GPU klasi", "Graphics by GPU class");
const SYSTEM: (&str, &str) = ("Sistem", "System");
const DEVICES: (&str, &str) = ("Uređaji", "Devices");
const PRIVACY: (&str, &str) = ("Privatnost i bezbednost", "Privacy and security");

/// The eight Prefs hubs (step 789): the link word (790, `PREFS look/theme`),
/// the names, and the categories of settings each holds. "The menu
/// chooses, the hub adjusts."
const HUBS: [(&str, &str, (&str, &str), &[(&str, &str)]); 8] = [
    ("look", "izgled", ("Izgled", "Look"), &[LOOK, EFFECTS, ACCESS]),
    ("sound", "zvuk", ("Zvuk", "Sound"), &[SOUND]),
    ("network", "mreza", ("Mreža", "Network"), &[NET]),
    ("language", "jezik", ("Jezik i tastatura", "Language and keyboard"), &[LANG]),
    ("screen", "ekran", ("Ekran i napajanje", "Screen and power"), &[START, GRAPHICS, MEMORY]),
    ("devices", "uredjaji", ("Uređaji", "Devices"), &[DEVICES]),
    ("user", "korisnik", ("Korisnik i profili", "User and profiles"), &[PROFILE, SETTINGS, SYSTEM]),
    ("privacy", "privatnost", ("Privatnost i bezbednost", "Privacy and security"), &[PRIVACY]),
];

const PREFS: [Pref; 83] = [
    // Step 1563.
    p(
        LOOK,
        ("Slika na stolu", "Picture on the desk"),
        "deskpic",
        "DESKPIC <file>|FILL|WHOLE|OFF",
        "slika pozadina tapeta wallpaper background picture desk sto fotografija photo",
        false,
    ),
    p(
        LOOK,
        ("Sati na Traci: 24 ili 12", "Hours on the Bar: 24 or 12"),
        "clockhours",
        "CLOCK 24|12",
        "sat vreme 12 24 pm am time clock hours",
        false,
    ),
    // Step 1379: the awards' one switch (Prefs › User and profiles › Awards).
    p(
        PROFILE,
        ("Odličja", "Awards"),
        "trophymode",
        "TROPHY MODE OFF|QUIET|FULL",
        "odlicja awards trophy trofeji dostignuca achievements vitrina cabinet",
        false,
    ),
    // Step 797: the games' sound, placed where it happens.
    p(
        PROFILE,
        ("Zvuk igara", "Game sound"),
        "gamesound",
        "GAMESOUND OFF|SPEAKERS|HEADPHONES",
        "zvuk igre igara game sound slusalice headphones zvucnici speakers 3d prostorni spatial",
        false,
    ),
    p(
        PROFILE,
        ("Glasnoća igara", "Game volume"),
        "gamevolume",
        "GAMESOUND VOLUME 0-100",
        "glasnoca volume igre game zvuk sound",
        false,
    ),
    // Step 1645.
    p(
        PROFILE,
        ("Zvuk igara: grupe, izrada i na ekranu", "Game sound: groups, style and on screen"),
        "gamemix",
        "GAMESOUND DROIDS|WEAPONS|WORLD|SIGNS 0-100, MODERN|RETRO, ONSCREEN ON|OFF|AUTO",
        "zvuk igre droidi oruzje svet znaci droids weapons world signs retro modern titlovi captions gluvi deaf ekran",
        false,
    ),
    // Steps 1632 and 1633.
    p(
        DEVICES,
        ("Arena 22: upravljanje i fizika", "Arena 22: controls and physics"),
        "arena22",
        "ARENA22 CONTROLS BOTH|MOUSE|KEYS, MOUSE SLOW|NORMAL|FAST, PHYSICS SIMPLE|FULL, UPGRADE ONE|SAME|ALL, DROIDS FEW|USUAL|MANY|<name> ON|OFF, WEAPON CHANGE|ORDER|SWAP|RIGHT, BREAKS OBJECTS|SOME|ALL|REPAIR, PHYSICS WRECKS|SLIDE",
        "igre games arena mis miš mouse tasteri keys fizika physics upravljanje controls nadogradnje upgrades droidi droids oruzje oružje weapons tocak točkić wheel",
        false,
    ),
    p(
        LOOK,
        ("Izgled radnog stola", "Desk look"),
        "look",
        "SETENV SAVE look silver|ice|roots|srbija",
        "tema theme izgled look",
        false,
    ),
    p(
        LOOK,
        ("Izbor izgleda pri startu", "Look chooser at start"),
        "lookmenu",
        "SETENV SAVE lookmenu on|off",
        "start chooser",
        false,
    ),
    p(LOOK, ("Fajl teme", "Theme file"), "", "THEME LOAD <file>", "tema theme boje colours colors", false),
    p(
        LOOK,
        ("Ekrani za rastanak", "Goodbye screens"),
        "goodbye",
        "GOODBYE ON|OFF (GOODBYE TEST)",
        "rastanak goodbye gasenje shutdown laku noc good night dijana",
        false,
    ),
    p(SOUND, ("Zvuk sistema", "System sound"), "zvuk", "SETENV SAVE zvuk on|off", "sound zvuk frula", false),
    p(SOUND, ("Profil zvuka", "Sound profile"), "sound", "SOUND STUDIO | SOUND EVERYDAY", "audio studio", false),
    // Step 1347.
    p(
        SOUND,
        ("Mini plejer na Traci", "Mini player on the Bar"),
        "barmini",
        "SOUNDBOX MINI ON|OFF",
        "mini plejer player bar traka muzika music soundbox gramofon winamp jacina volume",
        false,
    ),
    // Step 1530.
    p(
        SOUND,
        ("Kvalitet muzike", "Music quality"),
        "soundquality",
        "SOUNDBOX QUALITY FULL|SAVE|EXACT",
        "kvalitet quality muzika music khz hz stereo bit perfect tačan tacan štednja stednja hifi soundbox rate",
        false,
    ),
    // Steps 1739 to 1752.
    p(
        SOUND,
        ("Hi Fi Sound Box: lice i radni prostor", "Hi Fi Sound Box: face and workspace"),
        "soundboxface",
        "SOUNDBOX FACE MODERN|RETRO|LOOK, WORKSPACE ALL|PODCAST|MUSIC, SIZE <w> <h>, DENSITY COMPACT",
        "soundbox hifi gramofon lice retro moderno modern face workspace radni prostor podkast podcast velicina",
        false,
    ),
    p(
        SOUND,
        ("Sound Box: početni ekran i sobe", "Sound Box: start screen and rooms"),
        "soundboxstart",
        "SOUNDBOX START ON|OFF, ROOMS ON|OFF",
        "soundbox pocetak start recepti recipes sobe rooms",
        false,
    ),
    // Step 1346.
    p(
        SOUND,
        ("Radio: server spiska", "Radio: the list's server"),
        "radioserver",
        "SETENV SAVE radioserver <ime>; RADIO LIST srb",
        "radio stanice stations internet server browser katalog directory",
        false,
    ),
    // Step 1471.
    p(
        SOUND,
        ("Ambijentalni zvuk", "Ambient sound"),
        "ambient",
        "AMBIENT RAIN|SEA|CAFE|KAFANA|RADIO|LOOK|OFF, AMBIENT VOLUME 0-100, AMBIENT STATE ON|OFF",
        "ambijent kisa more kafe kafana radio rain sea pozadina background stanje state",
        false,
    ),
    // Steps 1466 to 1474.
    p(
        SOUND,
        ("Zvučni font", "Sound font"),
        "soundfont",
        "SOUNDFONT USE AUTO|OFF|<font>, SOUNDFONT EDIT, SOUNDFONT VOLUME 0-100",
        "zvucni font trenuci moments earcons zvuci sounds uredi edit",
        false,
    ),
    p(SOUND, ("Klikovi koje osećaš", "Clicks you feel"), "clicks", "CLICKS ON|OFF", "klikovi haptika haptic", false),
    p(
        SOUND,
        ("Zvučne karte", "Sound cards"),
        "",
        "SOUND CARDS, SOUND TEST LEFT|RIGHT, SOUND WHY",
        "karte cards kartice audio hdmi usb levo desno left right zasto why",
        false,
    ),
    p(
        NET,
        ("Mreža (LAN, Wi-Fi)", "Network (LAN, Wi-Fi)"),
        "",
        "NET, NET PING",
        "lan wifi ethernet internet mreza",
        false,
    ),
    p(
        LANG,
        ("Jezik sistema", "System language"),
        "lang",
        "SETENV SAVE lang sr|en|both",
        "jezik language srpski english",
        false,
    ),
    p(
        LANG,
        ("Raspored tastature", "Keyboard layout"),
        "kbd",
        "SETENV SAVE kbd us|sr|srcyr",
        "tastatura keyboard layout",
        false,
    ),
    p(
        PROFILE,
        ("Profil (dete, običan, pro)", "Profile (child, normal, pro)"),
        "",
        "1.1",
        "profil profile kid dete",
        false,
    ),
    p(
        EFFECTS,
        ("Efekti: Isključeno, Mirno, Puno", "Effects: Off, Calm, Full"),
        "effects",
        "EFFECTS OFF|CALM|FULL",
        "efekti effects animacije animation",
        false,
    ),
    p(
        ACCESS,
        ("Pristupačnost", "Accessibility"),
        "access",
        "ACCESS",
        "kontrast contrast lepljivi sticky pokazivac pointer",
        false,
    ),
    p(
        START,
        ("Automatski snimak stanja", "Automatic state snapshot"),
        "stateauto",
        "STATE AUTO <minuta|minutes> | OFF",
        "snimak snapshot struja power stanje state",
        false,
    ),
    p(
        START,
        ("Ne prikazuj Obilazak na startu", "Do not show First steps at the start"),
        "tour",
        "TOUR OFF | TOUR ON",
        "tura tour obilazak dobrodosli welcome prikazuj show tutorijal tutorial",
        false,
    ),
    p(START, ("Start skripte", "Start scripts"), "startup", "STARTUP, STARTUP SKIP", "startup skripte scripts", false),
    // Steps 862 to 864: neo-look, neo-locale and neo-lux.
    p(
        LOOK,
        ("Izgledi i njihove boje", "Looks and their colours"),
        "look",
        "LOOK, LOOK <reč|word>",
        "izgled look boje colours tema theme",
        false,
    ),
    p(
        LANG,
        ("Datumi, množina i padeži", "Dates, plurals and cases"),
        "",
        "LOCALE, LOCALE PLURAL <n>, LOCALE CASES <reč|word>",
        "datum date mnozina plural padez case katalog catalog",
        false,
    ),
    p(
        SYSTEM,
        ("Radnje programa", "Program actions"),
        "",
        "LUX, LUX <program> <radnja|action>",
        "lux arexx radnje actions skripte",
        true,
    ),
    // Steps 867, 871, 872: Wave, the synths and the sample pack.
    p(
        SOUND,
        ("Talas, Ritam 8, Kiselina 3 i semplovi", "Wave, Ritam 8, Kiselina 3 and samples"),
        "",
        "TALAS, RITAM, KISELINA, SAMPLES LIST|MAKE",
        "talas wave zvuk sound uredi edit ritam beat bas bass semplovi samples gramofon gramophone soundbox hifi",
        false,
    ),
    // Step 865: Neo BASIC; step 878: the groups of programs to install.
    p(
        SYSTEM,
        ("Neo BASIC u programima", "Neo BASIC in programs"),
        "",
        "BASIC <fajl|file>, BASIC <naredbe|statements>",
        "basic makro macro skripta script program",
        true,
    ),
    p(
        SYSTEM,
        ("Šta da instaliram (grupe programa)", "What to install (groups of programs)"),
        "installgroups",
        "INSTALL GROUPS SMALL|ALL|<grupe|groups>",
        "instalacija install grupe groups paketi packages small malo",
        false,
    ),
    // Step 860: Settings › Devices, the one list of neo-hw.library.
    p(
        SYSTEM,
        ("Uređaji (neo-hw)", "Devices (neo-hw)"),
        "",
        "HW, HW WATCH, HW SENSORS, HWCHECK",
        "uredjaji uređaji devices hardware hw usb pci",
        false,
    ),
    // Step 852: *Guide me*, the guides of neo-guide.library and their level (853).
    p(
        SYSTEM,
        ("Vodiči (Vodi me) i njihov nivo", "Guides (Guide me) and their level"),
        "wizlevel",
        "WIZARD, WIZARD <ime|name>, WIZARD LEVEL GUIDE|ESSENTIAL|EXPERT",
        "vodic vodič wizard guide carobnjak čarobnjak pomocnik",
        false,
    ),
    p(
        SETTINGS,
        ("Sva sačuvana podešavanja", "All saved settings"),
        "",
        "ENVARC",
        "envarc env podesavanja settings",
        true,
    ),
    p(
        SETTINGS,
        ("Deset verzija podešavanja", "Ten versions of a setting"),
        "",
        "ENVARC VERSIONS <ime|name>, ENVARC RESTORE <ime|name> <n>",
        "verzije versions vrati restore",
        true,
    ),
    p(
        MEMORY,
        ("RAD: u memoriji (eksperiment)", "RAD: in memory (experiment)"),
        "",
        "AVAIL RAD:, docs/RAD.md",
        "rad ram memorija memory eksperiment experiment",
        true,
    ),
    p(
        MEMORY,
        ("Snimci stanja na disku", "State snapshots on the disk"),
        "",
        "STATE, STATE SAVE, STATE FORGET",
        "stanje state snimak snapshot",
        true,
    ),
    p(
        START,
        ("Tvrdi reset (pun reset PC-ja kroz BIOS)", "Hard reset (full PC reset through the BIOS)"),
        "",
        "RESTART FULL, Shift+Shift+Esc",
        "reset bios hard tvrdi restart",
        true,
    ),
    p(
        START,
        ("Otvori BIOS podešavanja (restart)", "Open the BIOS settings (restart)"),
        "",
        "RESTART BIOS",
        "bios uefi setup firmware podesavanja restart",
        true,
    ),
    p(
        START,
        ("Dual boot i Windows", "Dual boot and Windows"),
        "",
        "DUALBOOT, DUALBOOT FIRST NEO|WINDOWS",
        "windows dualboot",
        true,
    ),
    p(
        GRAPHICS,
        ("Profil grafike", "Graphics profile"),
        "",
        "GFX PROFILE EFFICIENT|PRO|HDR",
        "gpu grafika graphics hdr",
        true,
    ),
    p(
        GRAPHICS,
        ("Efekti po meri (po GPU klasi)", "Custom effects (by GPU class)"),
        "",
        "EFFECTS CUSTOM ...",
        "gpu klasa class efekti effects",
        true,
    ),
    p(
        SYSTEM,
        ("Provera sistema i Secure Boot", "System check and Secure Boot"),
        "",
        "SYSCHECK, SECUREBOOT",
        "secure boot sha provera check",
        true,
    ),
    p(
        SYSTEM,
        ("Biblioteke", "Libraries"),
        "",
        "LIBSTAT, LIBSTAT <name>",
        "libs biblioteke libraries library deljene shared",
        false,
    ),
    p(SYSTEM, ("Testerski sto", "Tester's desk"), "", "TESTER", "test tester iso greska bug", true),
    p(
        DEVICES,
        ("Štampači", "Printers"),
        "",
        "PRINTERS, PRINT TEST TO <file.pcl>",
        "printer stampac laserjet hp pcl",
        false,
    ),
    p(
        PRIVACY,
        ("Zaključan ekran i PIN", "Lock screen and PIN"),
        "lockpin",
        "LOCK PIN <pin> | LOCK PIN OFF (Win+Shift+L)",
        "lock zakljucaj pin lozinka password",
        false,
    ),
    p(PRIVACY, ("Secure Boot", "Secure Boot"), "", "SECUREBOOT", "secure boot potpis signature mok", true),
    // Round 4 (17 December 2026): steps 741, 711, 634, 748 and 364.
    p(
        PRIVACY,
        ("Kamera: ko sme da je koristi", "Camera: who may use it"),
        "camera",
        "CAMERA ALLOW <program> | CAMERA DENY <program> | CAMERA OFF",
        "camera kamera webcam veb privatnost",
        false,
    ),
    p(
        DEVICES,
        ("Stanje štampača", "Printer status"),
        "",
        "PRINTSTATUS <file>",
        "printer stampac toner papir paper jam zaglavljen",
        false,
    ),
    p(
        GRAPHICS,
        ("Profil grafičke kartice", "Graphics card profile"),
        "",
        "GFX CARD",
        "gpu kartica card arc radeon geforce hdr",
        false,
    ),
    p(
        SYSTEM,
        ("Biblioteka znanja", "Knowledge Library"),
        "",
        "KNOW <file.zim> [FIND | READ]",
        "kiwix zim wikipedia znanje knowledge offline",
        false,
    ),
    p(
        SYSTEM,
        ("Spas tabele particija", "Partition table rescue"),
        "",
        "RESCUE GPT CHECK|SAVE|REPAIR|RESTORE <disk>",
        "gpt particije partitions rescue spas disk",
        true,
    ),
    p(
        DEVICES,
        ("Skener", "Scanner"),
        "",
        "SCAN CAPS <file.xml> | SCAN JOB TO <file.xml>",
        "scanner skener escl airscan",
        false,
    ),
    p(
        SYSTEM,
        ("Riznica: polica programa", "Treasury: the shelf"),
        "shelf",
        "TREASURY ADD|REMOVE <group>",
        "riznica treasury programi apps paketi packages",
        false,
    ),
    p(
        LOOK,
        ("Kartice u Peru", "Quill's tabs"),
        "quillbar",
        "QUILL BAR TABS|STRIP|OFF, WORDS ON|OFF, ADD|REMOVE <action>",
        "quill pero kartice traka dugmad tabs ribbon strip buttons",
        false,
    ),
    p(
        LOOK,
        ("Panel pored strane u Peru", "Quill's side panel"),
        "quillside",
        "QUILL PANEL ON|OFF|LEFT|RIGHT|PIN|SLIDE",
        "quill pero panel pasus stilovi sidebar inspector",
        false,
    ),
    p(
        LOOK,
        ("Mala traka nad obeleženim u Peru", "Quill's small bar over marked words"),
        "quillmini",
        "QUILL MINIBAR ON|OFF|<action,action>",
        "quill pero traka obelezeno minibar toolbar selection",
        false,
    ),
    p(
        LOOK,
        ("Papir i sto u Peru", "Quill's paper and desk"),
        "quillpaper",
        "QUILL PAPER WHITE|CREAM|NIGHT, DESK LIGHT|DARK, SHADOW ON|OFF, SIDE ON|OFF",
        "quill pero papir nocni senka strane paper night dark pages",
        false,
    ),
    p(
        LOOK,
        ("Veličina strane u Peru", "Quill's zoom"),
        "quillzoom",
        "QUILL ZOOM 20..400|WIDTH|WHOLE|PAIR",
        "quill pero zum velicina zoom",
        false,
    ),
    p(
        LOOK,
        ("Navigacija u Peru", "Quill's navigation"),
        "quillnav",
        "QUILL NAV OFF|HEADINGS|PAGES|FOUND",
        "quill pero navigacija naslovi strane navigation outline pages",
        false,
    ),
    p(
        LOOK,
        ("Početni ekran Pera", "Quill's start screen"),
        "quillstart",
        "QUILL START ON|OFF",
        "quill pero pocetak sabloni start templates recent",
        false,
    ),
    p(
        LOOK,
        ("Pregled pre izbora u Peru", "Quill's preview before choosing"),
        "quillpreview",
        "QUILL PREVIEW ON|OFF",
        "quill pero pregled uzivo live preview font boja",
        false,
    ),
    p(
        LOOK,
        ("Slova sistema", "The system's letters"),
        "sysfont",
        "FONTS SET SYSTEM LOOK|<font> 9..12, FONTS TEXT 1..8",
        "font fontovi slova letters menus meniji smooth glatka veličina size",
        false,
    ),
    p(
        LOOK,
        ("Font natpisa ikona", "The font of the icons' names"),
        "iconfont",
        "FONTS SET ICONS LOOK|<font> 9..12",
        "font slova letters ikone icons natpisi labels",
        false,
    ),
    p(
        LOOK,
        ("Font dokumenata", "The font of documents"),
        "docfont",
        "FONTS SET DOCUMENTS LOOK|<font>",
        "font slova letters dokument document quill pero",
        false,
    ),
    p(
        LOOK,
        ("Font Neo DOS-a", "The font of Neo DOS"),
        "dosfont",
        "FONTS SET DOS LOOK|<font>",
        "font slova letters terminal konzola shell dos",
        false,
    ),
    p(
        LOOK,
        ("Natpisi ikona", "Icons' names"),
        "iconlabel",
        "ICONS LABEL HALO|BOX|PLAIN, STRENGTH 1..3, LINES 1..3",
        "ikone icons natpisi labels oreol halo citljivost",
        false,
    ),
    p(LOOK, ("Fontovi", "Fonts"), "", "FONTS <file.ttf>", "font fontovi slova letters dejavu liberation", false),
    p(
        NET,
        ("Wi-Fi i režim aviona", "Wi-Fi and airplane mode"),
        "airplane",
        "WIFI, WIFI AIRPLANE ON|OFF",
        "wifi wlan bezicna wireless avion airplane",
        false,
    ),
    p(
        DEVICES,
        ("Bluetooth: miš i tastatura", "Bluetooth: mouse and keyboard"),
        "",
        "BLUETOOTH, BLUETOOTH ON|OFF",
        "bluetooth plavi zub bezicni mis tastatura wireless mouse keyboard pair upari",
        false,
    ),
    p(
        SOUND,
        ("Mapa zvuka", "Sound map"),
        "soundmap",
        "SOUND MAP <program> <card>, SOUND MAP SAVE|LOAD <project>",
        "mapa map zice wires kartice cards",
        false,
    ),
    // Steps 401 to 404 and 408: the level, and what the desk takes from it.
    p(
        SYSTEM,
        ("Nivo računara (Minimum, Optimalno, Maksimum)", "This PC's level (Minimum, Optimal, Maximum)"),
        "level",
        "LEVEL, LEVEL SET <part> min|opt|max|auto, LEVEL APPLY, LEVEL CHECK",
        "nivo level zahtevi requirements minimum optimal maksimum hardver hardware",
        false,
    ),
    // Step 235: the Neo Startup Editor.
    p(
        START,
        ("Šta se pokreće na startu", "What runs at start"),
        "",
        "STARTUP LIST, STARTUP OFF|ON|REMOVE <n>, STARTUP ADD <line>",
        "startup start pokretanje user-startup autostart",
        false,
    ),
    // Round 74, step 770: the Startup Editor's page for event scripts.
    p(
        START,
        (
            "Skripte događaja (start, mreža, stik, gašenje, čuvar)",
            "Event scripts (start, network, stick, shutdown, saver)",
        ),
        "",
        "EVENTS, EVENTS ON|OFF, EVENTS EDIT <event>, EVENTS TEST <event>",
        "events dogadjaji skripte scripts on-start on-blank cuvar saver",
        false,
    ),
    // Step 255: the Caretaker's Cleaning.
    p(
        SYSTEM,
        ("Čišćenje", "Cleaning"),
        "",
        "CLEAN, CLEAN DO",
        "ciscenje cleaning temp smece junk prostor space",
        false,
    ),
    // Step 273: the task groups.
    p(
        SYSTEM,
        ("Grupe zadataka", "Task groups"),
        "",
        "TASKS GROUPS",
        "zadaci tasks grupe groups procesi processes",
        true,
    ),
];

/// Step 762: words other systems use, and the word Neo finds them by.
/// (word, Neo word, where it comes from).
const OTHER: [(&str, &str, &str); 30] = [
    ("control panel", "prefs", "Windows"),
    ("wallpaper", "deskpic", "Windows"),
    ("background", "deskpic", "Windows, Mac"),
    ("pozadina", "deskpic", "Windows SR"),
    ("personalization", "look", "Windows 10/11"),
    ("personalizacija", "look", "Windows SR"),
    ("appearance", "look", "Mac, GNOME"),
    ("dark", "look", "Mac, Windows"),
    ("screenmode", "gpu", "AmigaOS"),
    ("display", "graphics", "Windows, Mac"),
    ("ekran", "graphics", "Windows SR"),
    ("monitor", "graphics", "Linux"),
    ("resolution", "graphics", "Windows"),
    ("rezolucija", "graphics", "Windows SR"),
    ("volume", "sound", "Windows, Mac"),
    ("jacina", "sound", "Windows SR"),
    ("speaker", "sound", "Windows"),
    ("ahi", "sound", "AmigaOS"),
    ("locale", "language", "AmigaOS, Linux"),
    ("region", "language", "Windows"),
    ("input", "keyboard", "Windows, GNOME"),
    ("ease of access", "accessibility", "Windows 10"),
    ("universal access", "accessibility", "Mac, GNOME"),
    ("wireless", "wifi", "Mac, Windows"),
    ("bezicna", "wifi", "Windows SR"),
    ("startup", "start", "Windows, AmigaOS"),
    ("wbstartup", "start", "AmigaOS"),
    ("users", "profile", "Windows, Mac"),
    ("nalozi", "profile", "Windows SR"),
    ("update", "install", "Windows Update"),
];

/// The Neo word for a word of another system (with its source), if any.
fn other(word: &str) -> Option<(&'static str, &'static str)> {
    let mut a = [0u8; 40];
    let a = fold(word, &mut a);
    OTHER.iter().find_map(|(w, neo, from)| {
        let mut b = [0u8; 40];
        (fold(w, &mut b) == a).then_some((*neo, *from))
    })
}

/// `PREFS <words>`: the settings that match every word (step 762). A
/// phrase of another system ("control panel", "ease of access") counts
/// as one word.
fn search(words: &str) -> usize {
    let mut shown = 0;
    let mut list: [&str; 8] = [""; 8];
    let mut n = 0;
    let mut rest = words.trim();
    while !rest.is_empty() && n < list.len() {
        // A two or three word phrase from OTHER first.
        let mut took = None;
        for len in [3usize, 2] {
            let mut ends = rest.match_indices(' ').map(|(i, _)| i);
            if let Some(end) =
                ends.nth(len - 1).or(if rest.split(' ').count() == len { Some(rest.len()) } else { None })
            {
                if other(&rest[..end]).is_some() {
                    took = Some(end);
                    break;
                }
            }
        }
        let end = took.unwrap_or_else(|| rest.find(' ').unwrap_or(rest.len()));
        list[n] = &rest[..end];
        n += 1;
        rest = rest[end..].trim_start();
    }
    for w in &list[..n] {
        if let Some((neo, from)) = other(w) {
            println!("  \"{}\" ({}) = {}", w, from, neo);
        }
    }
    for p in PREFS.iter() {
        let all = list[..n].iter().all(|w| {
            let w = other(w).map(|o| o.0).unwrap_or(w);
            w == "prefs" || matches(p, w)
        });
        if all {
            show_one(p, true);
            shown += 1;
        }
    }
    shown
}

fn show(advanced: bool, only: Option<&str>) -> usize {
    let mut last = ("", "");
    let mut shown = 0;
    for p in PREFS.iter().filter(|p| p.advanced == advanced || only.is_some()) {
        if let Some(word) = only {
            if !matches(p, word) {
                continue;
            }
        }
        if p.cat != last && only.is_none() {
            println!("{}", tr(p.cat.0, p.cat.1));
            last = p.cat;
        }
        show_one(p, only.is_some());
        shown += 1;
    }
    shown
}

fn show_one(p: &Pref, search: bool) {
    let yes_no = if var_text("tour").is_some() { tr("da", "yes") } else { tr("ne", "no") };
    // UX review B7: a setting never changed shows that it is at its
    // default, not a bare "-".
    let default = tr("podrazumevano", "default");
    let now = if p.env == "tour" {
        // Yes or no, not the word kept in ENVARC:.
        Some(yes_no.as_str())
    } else if p.env.is_empty() {
        None
    } else {
        Some(var_text(p.env).unwrap_or(default.as_str()))
    };
    let place = if search {
        if p.advanced {
            tr(" [Napredna podešavanja]", " [Advanced Prefs]")
        } else {
            tr(" [Podešavanja]", " [Prefs]")
        }
    } else {
        tr("", "")
    };
    match now {
        Some(v) => println!("  {}: {}  ({}){}", tr(p.name.0, p.name.1), v, p.how, place),
        None => println!("  {}  ({}){}", tr(p.name.0, p.name.1), p.how, place),
    }
}

/// A setting matches a search word by its names, category or words, in
/// either language, without minding case or the Serbian letters' marks.
fn matches(p: &Pref, word: &str) -> bool {
    let mut w = [0u8; 40];
    let w = fold(word, &mut w);
    if w.is_empty() {
        return false;
    }
    [p.name.0, p.name.1, p.cat.0, p.cat.1, p.words, p.how].iter().any(|t| {
        let mut b = [0u8; 160];
        let t = fold(t, &mut b);
        t.windows(w.len()).any(|x| x == w)
    })
}

/// Lower case, and č ć š ž đ as c c s z dj, so "zvuk" finds "Zvuk" and
/// "podesavanja" finds "Podešavanja".
fn fold<'a>(text: &str, out: &'a mut [u8]) -> &'a [u8] {
    let mut n = 0;
    let mut put = |b: u8| {
        if n < out.len() {
            out[n] = b;
            n += 1;
        }
    };
    for ch in text.chars() {
        match ch {
            'č' | 'ć' | 'Č' | 'Ć' => put(b'c'),
            'š' | 'Š' => put(b's'),
            'ž' | 'Ž' => put(b'z'),
            'đ' | 'Đ' => {
                put(b'd');
                put(b'j');
            }
            c if c.is_ascii() => put(c.to_ascii_lowercase() as u8),
            _ => {}
        }
    }
    &out[..n]
}

/// The hub a word names (English or Serbian, marks optional).
fn hub(word: &str) -> Option<usize> {
    let mut a = [0u8; 40];
    let a = fold(word, &mut a);
    HUBS.iter().position(|h| {
        let (mut b, mut c) = ([0u8; 40], [0u8; 40]);
        fold(h.0, &mut b) == a || fold(h.1, &mut c) == a
    })
}

/// PREFS HUBS: the eight hubs, how many settings each has.
fn hubs() {
    println!("{}", tr("Podešavanja: osam čvorišta (PREFS <čvorište>):", "Prefs: eight hubs (PREFS <hub>):"));
    for (i, h) in HUBS.iter().enumerate() {
        let easy = PREFS.iter().filter(|p| h.3.contains(&p.cat) && !p.advanced).count();
        let more = PREFS.iter().filter(|p| h.3.contains(&p.cat) && p.advanced).count();
        println!(
            "  {}. {}  (PREFS {}; {} {}, {} {})",
            i + 1,
            tr(h.2 .0, h.2 .1),
            if crate::dos_lang() == 2 || crate::dos_lang() == 3 { h.1 } else { h.0 },
            easy,
            tr("lakih", "easy"),
            more,
            tr("još", "more")
        );
    }
}

/// PREFS <hub>[/<word>] [MORE]: one hub's easy choices, MORE unfolds the
/// rest in place (Advanced Prefs as a switch, step 789); `look/theme`
/// is a deep link (790).
fn hub_view(i: usize, word: Option<&str>, more: bool) {
    let h = HUBS[i];
    println!("{}", tr(h.2 .0, h.2 .1));
    let mut shown = 0;
    let mut hidden = 0;
    for p in PREFS.iter().filter(|p| h.3.contains(&p.cat)) {
        if word.is_some_and(|w| !matches(p, w)) {
            continue;
        }
        if p.advanced && !more && word.is_none() {
            hidden += 1;
            continue;
        }
        show_one(p, false);
        shown += 1;
    }
    if shown == 0 {
        println!("  {}", tr("Ništa za tu reč u ovom čvorištu.", "Nothing for that word in this hub."));
    }
    if hidden > 0 {
        println!(
            "  {} ({} {}): PREFS {} {}",
            tr("Još…", "More…"),
            hidden,
            tr("naprednih", "advanced"),
            h.0,
            tr("JOS", "MORE")
        );
    }
}

/// The rows by number, for other searches (step 1682): SR, EN and more
/// words; and the hub a row is in.
pub fn count() -> usize {
    PREFS.len()
}
pub fn nth(k: usize) -> (&'static str, &'static str, &'static str) {
    (PREFS[k].name.0, PREFS[k].name.1, PREFS[k].words)
}
pub fn hub_of(k: usize) -> usize {
    HUBS.iter().position(|h| h.3.contains(&PREFS[k].cat)).unwrap_or(0)
}

/// FIND ALL (step 921): the Settings whose names or words hold `needle`
/// (already folded); returns how many were shown.
pub fn find_into(needle: &[u8]) -> usize {
    let mut n = 0;
    for p in PREFS.iter() {
        let f = |t: &str| crate::usable::finds(t, needle);
        if (f(p.name.0) || f(p.name.1) || p.words.split(' ').any(f)) && n < 6 {
            println!("  {}: {}  ({})", tr(p.cat.0, p.cat.1), tr(p.name.0, p.name.1), p.how);
            n += 1;
        }
    }
    n
}

/// PREFS HERE <program> (step 992, the Settings corner): the settings of
/// the program in front, in place. The desk types it for Win+, (comma),
/// View › Settings of this program and the window's right-click menu.
/// Inspired by: the Puma Phone settings corner (2010); AmigaOS Prefs (1985).
fn here(program: &str) {
    let p = program.trim();
    if p.is_empty() {
        println!(
            "{}",
            tr(
                "PREFS HERE <program>: podešavanja programa na licu mesta. Na radnoj površini Win+, (zarez) za prozor u prvom planu.",
                "PREFS HERE <program>: a program's settings in place. On the desk Win+, (comma) for the window in front."
            )
        );
        return;
    }
    // A program's name to the words of its settings.
    let low =
        |w: &str| p.len() >= w.len() && p.as_bytes().windows(w.len()).any(|x| x.eq_ignore_ascii_case(w.as_bytes()));
    let words = if low("gramof") || low("sound box") || low("soundbox") || low("talas") || low("wave") || low("ritam") {
        "zvuk sound"
    } else if low("dos") || low("terminal") || low("shell") {
        "jezik language"
    } else if low("meter") || low("merac") || low("caretaker") || low("domar") {
        "efekti effects"
    } else if low("calc") || low("kalk") || low("dobrodo") || low("welcome") {
        "izgled look"
    } else {
        p
    };
    println!("{} {}:", tr("Podešavanja za", "Settings for"), p);
    if search(words) == 0 {
        println!(
            "  {}",
            tr(
                "Ovaj program još nema svoja podešavanja; PREFS pokazuje sva.",
                "This program has no settings of its own yet; PREFS shows them all."
            )
        );
    }
}

/// PREFS [HUBS | <hub>[/<word>] [MORE] | ADVANCED | FIND <word> | HERE <program>].
pub fn command(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').unwrap_or((arg, ""));
    if first.eq_ignore_ascii_case("here") || first.eq_ignore_ascii_case("ovde") {
        here(rest);
        return;
    }
    if first.eq_ignore_ascii_case("window") || first.eq_ignore_ascii_case("prozor") {
        // The Prefs window with its icons (step 789's window): PREFS
        // WINDOW, or PREFS WINDOW <hub> straight on one.
        let to = hub(rest.trim()).map_or(0, |i| i as u64 + 1);
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 0, to);
        println!(
            "{}",
            tr("Podešavanja su na stolu (prozor sa ikonicama).", "Prefs are on the desk (the window with the icons).")
        );
        return;
    }
    if first.eq_ignore_ascii_case("hubs")
        || first.eq_ignore_ascii_case("cvorista")
        || first.eq_ignore_ascii_case("čvorišta")
    {
        hubs();
        return;
    }
    let (name, word) = match first.split_once('/') {
        Some((a, b)) => (a, Some(b).filter(|b| !b.is_empty())),
        None => (first, None),
    };
    if let Some(i) = hub(name) {
        let more = ["more", "jos", "još"].iter().any(|m| rest.trim().eq_ignore_ascii_case(m));
        if rest.trim().is_empty() || more {
            hub_view(i, word, more);
            return;
        }
    }
    if first.eq_ignore_ascii_case("advanced") || first.eq_ignore_ascii_case("napredna") {
        println!(
            "{}",
            tr(
                "Napredna podešavanja (sve što nije svakodnevno; PREFS za svakodnevna):",
                "Advanced Prefs (everything that is not everyday; PREFS for the everyday ones):"
            )
        );
        show(true, None);
    } else if first.eq_ignore_ascii_case("find")
        || first.eq_ignore_ascii_case("nadji")
        || first.eq_ignore_ascii_case("nađi")
    {
        let word = rest.trim();
        if word.is_empty() {
            println!("PREFS FIND <{}>", tr("reč", "word"));
            return;
        }
        let n = show(false, Some(word));
        if n == 0 {
            println!(
                "{} \"{}\".",
                tr("U Podešavanjima i Naprednim podešavanjima nema", "Nothing in Prefs or Advanced Prefs for"),
                word
            );
        }
    } else if first.is_empty() {
        println!(
            "{}",
            tr(
                "Podešavanja (svakodnevna; PREFS ADVANCED za ostalo, PREFS FIND <reč> traži u oba):",
                "Prefs (the everyday ones; PREFS ADVANCED for the rest, PREFS FIND <word> searches both):"
            )
        );
        show(false, None);
    } else if search(arg) == 0 {
        println!(
            "{} \"{}\". PREFS [ADVANCED | FIND <{}> | <{}>]",
            tr("U Podešavanjima i Naprednim podešavanjima nema", "Nothing in Prefs or Advanced Prefs for"),
            arg,
            tr("reč", "word"),
            tr("reči", "words")
        );
    }
}
