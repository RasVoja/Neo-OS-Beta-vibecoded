//! A more fluid desk (steps 1416 and 1417, first parts).
//!
//! - `DO <words>` / `URADI <reči>` (step 1416): say what you want to do,
//!   *write a letter*, *cut a video*, *play music*, in Serbian or English,
//!   and Neo opens the right program at the right place. Without words it
//!   lists every verb it knows. The same table will feed Win+Space.
//! - `QUESTIONS` / `PITANJA` (step 1417): every question in Neo that only
//!   asks to confirm, each marked *kept* (it cannot be undone, such as
//!   writing a partition table) or *replaced* (Neo does it at once and
//!   says how to undo it).
//!
//! Inspired by: Spotlight (Apple, 2005), Quicksilver (2003), the GNOME
//! Activities search (2011); Gmail's *Undo send* (Google, 2009) and
//! "Never use a warning when you mean undo" (Aza Raskin, 2007).

use crate::tr;
use neo_rt::println;

/// One thing you can ask for: the words that point to it (Serbian and
/// English, without accents, any one is enough), what it opens (Serbian,
/// English) and the Neo DOS command it runs.
struct Verb {
    words: &'static [&'static str],
    what: (&'static str, &'static str),
    command: &'static str,
}

const VERBS: [Verb; 23] = [
    Verb {
        words: &["pismo", "letter", "dopis", "napisi pismo", "write a letter", "write letter"],
        what: ("Pero, novo pismo", "Quill, a new letter"),
        command: "QUILL LETTER",
    },
    Verb {
        words: &[
            "napis", "pisi", "pisem", "pisati", "write", "tekst", "text", "beleska", "note", "dokument", "document",
        ],
        what: ("Pero (piši)", "Quill (write)"),
        command: "QUILL OPEN",
    },
    Verb {
        words: &["video", "film", "montaz", "cut", "edit video", "iseci"],
        what: ("NeoFilm (montaža)", "NeoFilm (video editing)"),
        command: "FILM",
    },
    Verb {
        words: &["muzik", "music", "pesm", "song", "plo", "record", "slusa", "listen", "play music", "pusti"],
        what: ("Hi Fi Sound Box", "Hi Fi Sound Box"),
        command: "SOUNDBOX",
    },
    Verb {
        words: &["zvuk uredi", "snimak zvuka", "audio", "wave", "talas"],
        what: ("Talas (uređivanje zvuka)", "Wave (sound editing)"),
        command: "TALAS",
    },
    Verb {
        words: &["slik", "photo", "picture", "fotograf", "uvezi slike", "import"],
        what: ("Slike: uvoz sa kamere ili stika", "Photos: import from a camera or stick"),
        command: "PHOTOS IMPORT",
    },
    Verb { words: &["bluetooth", "plavi", "upari", "pair"], what: ("Bluetooth", "Bluetooth"), command: "BLUETOOTH" },
    Verb { words: &["kamer", "camera", "webcam"], what: ("Kamera", "Camera"), command: "CAMERA" },
    Verb {
        words: &["tabel", "sheet", "racun", "sum", "budzet", "budget"],
        what: ("Tablica", "Sheet"),
        command: "SHEET",
    },
    Verb {
        words: &["kalendar", "calendar", "sastan", "meeting", "datum", "date"],
        what: ("Kalendar", "Calendar"),
        command: "CALENDAR",
    },
    Verb { words: &["tajmer", "timer", "podseti", "remind", "minut"], what: ("Tajmer", "Timer"), command: "TIMER" },
    Verb {
        words: &["stoperic", "stopwatch", "meri vreme", "time it"],
        what: ("Štoperica", "Stopwatch"),
        command: "STOPWATCH",
    },
    Verb { words: &["stampa", "print", "odstampa"], what: ("Štampanje", "Printing"), command: "PRINT" },
    Verb { words: &["skenir", "scan"], what: ("Skener", "Scanner"), command: "SCAN" },
    Verb { words: &["posalji", "send", "podeli", "share"], what: ("Pošalji u…", "Send to…"), command: "SENDTO" },
    Verb {
        words: &["web", "internet", "sajt", "site", "browse", "pretrazi web"],
        what: ("Putnik (pregledač)", "Voyager (browser)"),
        command: "VOYAGER",
    },
    Verb {
        words: &["znanje", "know", "wiki", "enciklop", "encyclop", "nauci", "learn about"],
        what: ("Biblioteka znanja", "Knowledge library"),
        command: "KNOW",
    },
    Verb {
        words: &["nadji", "find", "trazi", "search", "gde je", "where is"],
        what: ("Nađi svuda", "Find everywhere"),
        command: "FIND ALL",
    },
    Verb {
        words: &["rezerv", "backup", "sacuvaj sve", "save everything", "kopija"],
        what: ("Rezervna kopija", "Backup"),
        command: "BACKUP STATUS",
    },
    Verb {
        words: &["izgled", "look", "tema", "theme", "boj", "colour", "color", "pozadin", "wallpaper"],
        what: ("Izgled (probaj pre nego što izabereš)", "Look (try before you choose)"),
        command: "LOOK",
    },
    Verb {
        words: &["podes", "setting", "prefs", "opcij", "option"],
        what: ("Podešavanja", "Settings"),
        command: "PREFS",
    },
    Verb { words: &["mrez", "network", "lan", "wifi", "net", "ping"], what: ("Mreža", "Network"), command: "NET" },
    Verb { words: &["2.5d", "soba", "room", "3d"], what: ("Soba 2.5D", "Room 2.5D"), command: "ROOM" },
];

/// The words, lower case and without Serbian accents, in a small buffer.
fn plain<'a>(text: &str, buf: &'a mut [u8; 160]) -> &'a str {
    let mut n = 0;
    for c in text.chars() {
        let c = match c {
            'č' | 'ć' | 'Č' | 'Ć' => 'c',
            'š' | 'Š' => 's',
            'ž' | 'Ž' => 'z',
            'đ' | 'Đ' => 'd',
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii() && n < buf.len() {
            buf[n] = c as u8;
            n += 1;
        }
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// How well `verb` fits the words: one point a word that matches, six
/// for a whole phrase, two more when it is in the first word.
fn score(verb: &Verb, words: &str) -> usize {
    // The first word is most often the verb: it counts twice.
    let head = words.split(' ').next().unwrap_or("");
    verb.words
        .iter()
        .filter(|w| words.contains(*w))
        .map(|w| if w.contains(' ') { 6 } else { 1 } + if head.contains(*w) { 2 } else { 0 })
        .sum()
}

/// Step 1416 in Win+Space: the verb that fits the words best, as (what
/// it opens in Serbian and English, its command), for FIND ALL to show
/// first.
pub fn suggest(arg: &str) -> Option<((&'static str, &'static str), &'static str)> {
    let mut b = [0u8; 160];
    let words = plain(arg.trim(), &mut b);
    if words.is_empty() {
        return None;
    }
    VERBS
        .iter()
        .map(|v| (v, score(v, words)))
        .filter(|(_, s)| *s > 0)
        .max_by_key(|(_, s)| *s)
        .map(|(v, _)| (v.what, v.command))
}

/// `DO <words>`: opens what fits best; with no words, the list.
pub fn command(arg: &str) {
    // Step 1423: a sum or a conversion is answered at once.
    if crate::sums::quick(arg) {
        return;
    }
    let mut b = [0u8; 160];
    let words = plain(arg.trim(), &mut b);
    if words.is_empty() {
        println!(
            "{}",
            tr(
                "URADI <šta želiš>: reci rečima, na srpskom ili engleskom. Na primer URADI napiši pismo, URADI pusti muziku.",
                "DO <what you want>: say it in words, in Serbian or English. For example DO write a letter, DO play music."
            )
        );
        for v in &VERBS {
            println!("  {:<15} {}", v.command, tr(v.what.0, v.what.1));
        }
        return;
    }
    let mut best: Option<(&Verb, usize)> = None;
    let mut also = 0;
    for v in &VERBS {
        let s = score(v, words);
        if s == 0 {
            continue;
        }
        match best {
            Some((_, b)) if b > s => also += 1,
            Some((_, b)) if b == s => also += 1,
            _ => {
                if best.is_some() {
                    also += 1;
                }
                best = Some((v, s));
            }
        }
    }
    let Some((v, _)) = best else {
        println!(
            "{}",
            tr(
                "Ne znam još taj glagol. URADI bez reči pokazuje šta znam; FIND ALL traži po imenu.",
                "I do not know that verb yet. DO without words shows what I know; FIND ALL looks by name."
            )
        );
        return;
    };
    println!("{} {} ({})", tr("Otvaram", "Opening"), tr(v.what.0, v.what.1), v.command);
    if also > 0 {
        println!(
            "{}",
            tr(
                "Odgovara još nešto: URADI bez reči pokazuje ceo spisak.",
                "Something else fits too: DO without words shows the whole list."
            )
        );
    }
    // A file named among the words goes along (DO write letter mama.md);
    // for FIND ALL the words after the verb are what to look for.
    let mut line = crate::Txt::new();
    line.push(v.command);
    let mut rest = arg.trim().split_whitespace();
    if v.command == "FIND ALL" {
        let mut skip = true;
        for w in rest {
            let mut wb = [0u8; 160];
            if skip && v.words.iter().any(|x| plain(w, &mut wb).starts_with(x)) {
                skip = false;
                continue;
            }
            if !skip {
                line.push(" ");
                line.push(w);
            }
        }
    } else if let Some(f) = rest.find(|w| w.contains('.') || w.contains(':')) {
        line.push(" ");
        line.push(f);
    } else if v.command == "QUILL LETTER" {
        // No file named: a new one with a plain name, Quill says where.
        line.push(" ");
        line.push(tr("pismo.md", "letter.md").as_str());
    } else if v.command == "QUILL OPEN" {
        line.push(" ");
        line.push(tr("beleska.md", "note.md").as_str());
    }
    crate::bridges::queue(line.as_str());
}

/// One question Neo asks: where, the question, kept or replaced, and why.
struct Question {
    place: &'static str,
    ask: (&'static str, &'static str),
    kept: bool,
    why: (&'static str, &'static str),
}

const QUESTIONS: [Question; 6] = [
    Question {
        place: "GPT RESCUE",
        ask: ("dodaj YES i ime diska", "add YES and the disk's name"),
        kept: true,
        why: ("piše tabelu particija; ne može da se poništi", "writes the partition table; cannot be undone"),
    },
    Question {
        place: "INSTALL DO / UNDO",
        ask: ("ukucaj ime diska", "type the disk's name"),
        kept: true,
        why: ("menja ceo disk; zapis za vraćanje ostaje u RAM:", "changes a whole disk; the undo record stays in RAM:"),
    },
    Question {
        place: "INSTALL PLAN WHOLE",
        ask: ("ukucaj ime diska", "type the disk's name"),
        kept: true,
        why: ("ceo disk za Neo; Windows bi nestao", "the whole disk for Neo; Windows would go"),
    },
    Question {
        place: "EMPTYBIN",
        ask: ("bez pitanja", "no question"),
        kept: true,
        why: ("briše zauvek, ali samo kad to izričito kucaš", "deletes for good, but only when you type it"),
    },
    Question {
        place: "PROGDATA REMOVE",
        ask: ("bilo je Da? (D/N)", "was Yes? (Y/N)"),
        kept: false,
        why: ("sada odmah u Kantu; UNDO ili RESTORE vraća", "now straight to the Bin; UNDO or RESTORE brings it back"),
    },
    Question {
        place: "DELETE",
        ask: ("bez pitanja", "no question"),
        kept: false,
        why: ("ide u Kantu na disku; UNDO vraća poslednji", "goes to the Bin on the disk; UNDO brings back the last"),
    },
];

/// `QUESTIONS`: every confirmation question, kept or replaced.
pub fn questions() {
    println!(
        "{}",
        tr(
            "Pitanja koja samo traže potvrdu (korak 1417): zadržana samo gde nema povratka.",
            "Questions that only ask to confirm (step 1417): kept only where there is no way back."
        )
    );
    println!("  {:<20} {:<10} {}", tr("Gde", "Where").as_str(), tr("Stanje", "State").as_str(), tr("Zašto", "Why"));
    for q in &QUESTIONS {
        let state = if q.kept { tr("zadržano", "kept") } else { tr("zamenjeno", "replaced") };
        println!("  {:<20} {:<10} {} ({})", q.place, state.as_str(), tr(q.why.0, q.why.1), tr(q.ask.0, q.ask.1));
    }
    let kept = QUESTIONS.iter().filter(|q| q.kept).count();
    println!(
        "{} {}, {} {}.",
        tr("Zadržano:", "Kept:"),
        kept,
        tr("zamenjeno poništavanjem:", "replaced by undo:"),
        QUESTIONS.len() - kept
    );
}
