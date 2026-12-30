//! Bilingual Neo DOS commands, step 814 (docs/ROADMAP-1.0.md, AROS and
//! developer tools): next to every English word a Serbian name, typed in
//! Latin (with or without č, ć, š, ž, đ) or in Cyrillic: `KOPIRAJ`,
//! `КОПИРАЈ` and `kopiraj` are all COPY. Serbian argument words (`SVE`,
//! `SILOM`, `U`, `OD`) mean ALL, FORCE, TO, FROM. Scripts keep working in
//! either language; `KOMANDE` (COMMANDS) shows the table.
//!
//! Inspired by: localized command names in the Commodore 64's Simons'
//! BASIC translations (1980s), AmigaOS 3.x locale catalogs (1992), the
//! Serbian keyboard layouts of Neo (step 372).

use crate::tr;
use neo_rt::println;

/// Serbian name (Latin) and the English command.
pub const NAMES: &[(&str, &str)] = &[
    ("kopiraj", "copy"),
    ("spas", "rescue"),
    ("nivo", "level"),
    ("čisti", "clean"),
    ("spisak", "dir"),
    ("obriši", "delete"),
    ("prikaži", "type"),
    ("preimenuj", "rename"),
    ("premesti", "move"),
    ("idi", "cd"),
    ("pomoć", "help"),
    ("kraj", "endcli"),
    ("datum", "date"),
    ("vreme", "time"),
    ("verzija", "ver"),
    ("piši", "write"),
    ("ispiši", "echo"),
    ("traži", "search"),
    ("nađi", "find"),
    ("uporedi", "cmp"),
    ("ponovi", "repeat"),
    ("zadaci", "tasks"),
    ("memorija", "mem"),
    ("prostor", "avail"),
    ("diskovi", "info"),
    ("istorija", "history"),
    ("početak", "head"),
    ("rep", "tail"),
    ("brojač", "wc"),
    ("drvo", "tree"),
    ("čekaj", "wait"),
    ("kanta", "bin"),
    ("isprazni", "emptybin"),
    ("vrati", "restore"),
    ("rezerva", "backup"),
    ("ostava", "clip"),
    ("kalkulator", "calc"),
    ("podešavanja", "prefs"),
    ("zvuk", "sound"),
    ("restartuj", "restart"),
    ("instaliraj", "install"),
    ("komande", "commands"),
];

/// Argument words: Serbian and English.
const ARGS: &[(&str, &str)] =
    &[("sve", "all"), ("silom", "force"), ("od", "from"), ("uključeno", "on"), ("isključeno", "off")];

/// A word in lower-case Latin without marks: Cyrillic is transliterated
/// (Ђ, Џ, Љ, Њ to dj, dz, lj, nj), č ć to c, š to s, ž to z, đ to dj.
pub fn fold(word: &str, out: &mut [u8; 48]) -> usize {
    let mut n = 0;
    let mut push = |s: &str| {
        for &b in s.as_bytes() {
            if n < out.len() {
                out[n] = b;
                n += 1;
            }
        }
    };
    for c in word.chars().flat_map(char::to_lowercase) {
        let s: &str = match c {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'ђ' | 'đ' => "dj",
            'е' => "e",
            'ж' | 'ž' => "z",
            'з' => "z",
            'и' => "i",
            'ј' => "j",
            'к' => "k",
            'л' => "l",
            'љ' => "lj",
            'м' => "m",
            'н' => "n",
            'њ' => "nj",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'ћ' | 'ć' | 'ч' | 'č' => "c",
            'у' => "u",
            'ф' => "f",
            'х' => "h",
            'ц' => "c",
            'џ' => "dz",
            'ш' | 'š' => "s",
            c if c.is_ascii() => {
                let mut b = [0u8; 4];
                let t: &str = c.encode_utf8(&mut b);
                push(t);
                continue;
            }
            _ => "?",
        };
        push(s);
    }
    n
}

/// The English command for a Serbian name (any script); None if it is not one.
pub fn english(cmd: &str) -> Option<&'static str> {
    let mut b = [0u8; 48];
    let n = fold(cmd, &mut b);
    find(NAMES, &b[..n])
}

/// The English argument word for a Serbian one.
pub fn english_arg(word: &str) -> Option<&'static str> {
    let mut b = [0u8; 48];
    let n = fold(word, &mut b);
    find(ARGS, &b[..n])
}

fn find(table: &[(&str, &'static str)], w: &[u8]) -> Option<&'static str> {
    table
        .iter()
        .find(|(sr, _)| {
            let mut b = [0u8; 48];
            let n = fold(sr, &mut b);
            &b[..n] == w
        })
        .map(|(_, en)| *en)
}

/// KOMANDE / COMMANDS: the table, Serbian Latin, Cyrillic, English.
pub fn list() {
    println!(
        "{}",
        tr(
            "Neo DOS komande na oba jezika (latinica, ćirilica, engleski):",
            "Neo DOS commands in both languages (Serbian Latin, Cyrillic, English):"
        )
    );
    for (sr, en) in NAMES {
        let up = sr.to_owned_upper();
        // cyr() keeps words in capitals Latin (names like DIR): the
        // lower-case word goes over, then it is put in capitals.
        let c = neo_rt::lang::cyr(sr).as_str().to_owned_upper();
        let pad = |t: &str, w: usize| w.saturating_sub(t.chars().count());
        println!(
            "  {}{:p1$} {}{:p2$} {}",
            up.as_str(),
            "",
            c.as_str(),
            "",
            en.to_owned_upper().as_str(),
            p1 = pad(up.as_str(), 12),
            p2 = pad(c.as_str(), 12)
        );
    }
    println!(
        "{}",
        tr(
            "Reči uz komande: SVE = ALL, SILOM = FORCE, U = TO, OD = FROM. Kvačice nisu obavezne: obriši i obrisi su isto.",
            "Words after commands: SVE = ALL, SILOM = FORCE, U = TO, OD = FROM. Marks are optional: obriši and obrisi are the same."
        )
    );
}

/// Upper case without allocation (ASCII words).
trait Upper {
    fn to_owned_upper(&self) -> neo_rt::lang::Txt;
}

impl Upper for str {
    fn to_owned_upper(&self) -> neo_rt::lang::Txt {
        let mut t = neo_rt::lang::Txt::new();
        for c in self.chars() {
            let mut b = [0u8; 4];
            for u in c.to_uppercase() {
                t.push(u.encode_utf8(&mut b));
            }
        }
        t
    }
}
