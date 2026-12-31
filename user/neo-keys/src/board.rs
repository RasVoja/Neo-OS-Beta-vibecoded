//! The on-screen keyboard's keys and its word suggestions (step 1508):
//! where each key is, what stands on it in every layout, and how a word
//! begun is finished. The desk draws it (`user/display/src/osk.rs`).
//!
//! The words are the common ones of Serbian and English, chosen by hand,
//! the most used first. Nothing that is typed is kept: only the word being
//! typed is looked at, until a space or Enter.
//!
//! Inspired by: GOK (GNOME, 2003), On-Screen Keyboard (Windows 2000), T9
//! (Tegic, 1995) for words from their beginnings.

use crate::{Keys, Layout};

/// Keys of the board alone, beside the PC key codes.
pub const LAYOUT_KEY: u16 = 0x1000;
/// A board row is this many units wide.
pub const UNITS: i32 = 60;
pub const ROWS: usize = 5;

/// (key code, width in units).
const BOARD: [&[(u16, i32)]; ROWS] = [
    &[
        (41, 4),
        (2, 4),
        (3, 4),
        (4, 4),
        (5, 4),
        (6, 4),
        (7, 4),
        (8, 4),
        (9, 4),
        (10, 4),
        (11, 4),
        (12, 4),
        (13, 4),
        (14, 8),
    ],
    &[
        (15, 6),
        (16, 4),
        (17, 4),
        (18, 4),
        (19, 4),
        (20, 4),
        (21, 4),
        (22, 4),
        (23, 4),
        (24, 4),
        (25, 4),
        (26, 4),
        (27, 4),
        (43, 6),
    ],
    &[
        (58, 7),
        (30, 4),
        (31, 4),
        (32, 4),
        (33, 4),
        (34, 4),
        (35, 4),
        (36, 4),
        (37, 4),
        (38, 4),
        (39, 4),
        (40, 4),
        (28, 9),
    ],
    &[
        (42, 9),
        (44, 4),
        (45, 4),
        (46, 4),
        (47, 4),
        (48, 4),
        (49, 4),
        (50, 4),
        (51, 4),
        (52, 4),
        (53, 4),
        (103, 4),
        (111, 7),
    ],
    &[(1, 5), (29, 5), (125, 5), (56, 5), (57, 23), (LAYOUT_KEY, 5), (105, 4), (108, 4), (106, 4)],
];

/// Every key: its code, row, first unit and width.
pub fn keys() -> impl Iterator<Item = (u16, usize, i32, i32)> {
    BOARD.iter().enumerate().flat_map(|(row, line)| {
        line.iter().scan(0, move |x, &(code, w)| {
            *x += w;
            Some((code, row, *x - w, w))
        })
    })
}

/// The key at `unit` of `row`.
pub fn key_at(row: usize, unit: i32) -> Option<u16> {
    keys().find(|&(_, r, x, w)| r == row && (x..x + w).contains(&unit)).map(|k| k.0)
}

/// What a key types now, for its cap: None for a key with a name instead.
pub fn cap(code: u16, layout: Layout, shift: bool, caps: bool) -> Option<char> {
    if !matches!(code, 2..=13 | 16..=27 | 30..=41 | 43..=53) {
        return None;
    }
    let mut k = Keys { layout, ..Keys::default() };
    if caps {
        k.key(58, true);
    }
    if shift {
        k.key(42, true);
    }
    k.key(code, true)
}

/// A word, no longer than the longest here.
#[derive(Clone, Copy, Default)]
pub struct Word {
    b: [u8; 32],
    n: usize,
}

impl Word {
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
    pub fn push(&mut self, c: char) {
        let mut one = [0; 4];
        let s = c.encode_utf8(&mut one).as_bytes();
        if self.n + s.len() <= self.b.len() {
            self.b[self.n..self.n + s.len()].copy_from_slice(s);
            self.n += s.len();
        } else {
            // Too long to be one of ours: no suggestion fits it.
            self.b[self.n..].fill(b'#');
            self.n = self.b.len();
        }
    }
    pub fn pop(&mut self) {
        if let Some((at, _)) = self.as_str().char_indices().next_back() {
            self.n = at;
        }
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
}

/// The letter without its mark, small: č and ć are found by c, đ by d.
fn plain(c: char) -> char {
    match c {
        'č' | 'ć' | 'Č' | 'Ć' => 'c',
        'š' | 'Š' => 's',
        'ž' | 'Ž' => 'z',
        'đ' | 'Đ' => 'd',
        c => small(c),
    }
}
fn small(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}
fn capital(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

/// A Serbian word in the Cyrillic script: lj, nj and dž are one letter.
fn cyrillic(word: &str) -> Word {
    let mut out = Word::default();
    let mut it = word.chars().peekable();
    while let Some(c) = it.next() {
        let two = match (c, it.peek()) {
            ('l', Some('j')) => Some('љ'),
            ('n', Some('j')) => Some('њ'),
            ('d', Some('ž')) => Some('џ'),
            _ => None,
        };
        if let Some(l) = two {
            it.next();
            out.push(l);
            continue;
        }
        const FROM: &str = "abvgdđežzijklmnoprstćufhcčš";
        const TO: &str = "абвгдђежзијклмнопрстћуфхцчш";
        out.push(FROM.chars().zip(TO.chars()).find(|p| p.0 == c).map_or(c, |p| p.1));
    }
    out
}

/// Up to three words that begin as `typed` does; how many. On the US
/// layout English comes first, then Serbian without its marks.
pub fn suggest(typed: &str, layout: Layout, out: &mut [Word; 3]) -> usize {
    let len = typed.chars().count();
    if len == 0 {
        return 0;
    }
    let big = typed.chars().next().is_some_and(|c| c != small(c));
    let all_big = len > 1 && typed.chars().all(|c| c != small(c));
    let mut n = 0;
    let lists: &[&str] = if layout == Layout::Us { &[ENGLISH, SERBIAN] } else { &[SERBIAN] };
    for word in lists.iter().flat_map(|l| l.split(' ')) {
        // A name (Beograd) is capital whatever was typed.
        let name = word.chars().next().is_some_and(|c| c != small(c));
        let mut lower = Word::default();
        word.chars().for_each(|c| lower.push(small(c)));
        let word = if layout == Layout::SerbianCyrillic { cyrillic(lower.as_str()) } else { lower };
        let w = word.as_str();
        let longer = w.chars().count() > len || typed.chars().zip(w.chars()).any(|(a, b)| small(a) != b);
        // A letter typed with its mark is meant; a plain one may be either.
        let fits = |a: char, b: char| small(a) == b || small(a) == plain(b);
        if !longer || w.chars().count() < len || !typed.chars().zip(w.chars()).all(|(a, b)| fits(a, b)) {
            continue;
        }
        let mut cased = Word::default();
        for (i, c) in w.chars().enumerate() {
            cased.push(if all_big || (big || name) && i == 0 { capital(c) } else { c });
        }
        if out[..n].iter().any(|o| o.as_str() == cased.as_str()) {
            continue;
        }
        out[n] = cased;
        n += 1;
        if n == out.len() {
            break;
        }
    }
    n
}

/// How `typed` becomes `word`: how many letters to take back, and what to
/// type after that.
pub fn finish<'a>(typed: &str, word: &'a str) -> (usize, &'a str) {
    let same = typed.chars().zip(word.chars()).take_while(|(a, b)| a == b).count();
    let at = word.char_indices().nth(same).map_or(word.len(), |(i, _)| i);
    (typed.chars().count() - same, &word[at..])
}

/// The common words of Serbian (ekavian, Latin script).
const SERBIAN: &str = "je se da na za od sam su što šta sa ne li bi kao ali ako ili samo može mogu možemo možeš treba \
to ta taj te tako takođe tamo tebe tebi tvoj telefon tekst test tema \
i iz ima imam imamo imaš ime ide idem idemo inače isto ispod iznad između ipak igra internet izvinite izvini \
u uz uvek ujutru uveče uskoro učenik učiti ulica umesto unutra uradi uradio uradila uputstvo upravo usput \
o on ona oni ono ovo ova ovaj ovde onda opet odmah odgovor oko otac osoba otvori obično oprosti odlično \
a ali auto april avgust adresa \
biti bio bila bilo bili bih bez brat broj brzo beba baka Beograd bolje bolnica blizu \
vam vama vas vaš već veče večeras veliki veoma verovatno vreme vidim vidimo videti vozi volim voda vrata vest \
gde godina godine govoriti glava grad gore gost greška \
da dan danas dana dobar dobro dobra dobrodošli dok dole dolazim dom došao došla dugo drugi druga drugo deca dete \
deda doručak dva decembar doktor doviđenja dodaj datum dokument daj \
đak \
evo ekran \
žao želim želi žena život živim \
zašto zato zbog zdravo zdravlje zemlja znam znaš zna znači zovem zajedno završi zadatak zvuk zove zima \
jedan jedna jedno jer još juče jako jesam jeste januar jun jul jutro jutros jezik \
kako kada kad kaže kažem kod koji koja koje koliko ko kuća kuće kupiti knjiga kasnije kafa kola kraj kratko kompjuter ključ \
lako lepo lep lepa leto lice lista loše lek lekar levo \
ljubav ljudi ljubazno \
mi mene meni moj moja moje može možda mora moram moramo malo mali mama majka mnogo mleko minut mesto mesec misliti mislim \
muzika miš mart maj mir \
nam nama nas naš na nema nemam nemoj nešto neko nekad niko nikad ništa nije nisam nismo nisu novi novo nov noć novac \
nedelja nadam napiši naravno nazad novembar \
njega njen njegov njih \
pa po pre preko pored posle posao početak ponedeljak petak pet petnaest piši piše pišem pitanje pitati pomoć pomozi \
poruka pošalji pozdrav pozovi prijatelj prijateljica prvi prvo program problem put primer pravo previše pismo \
rad radi radim radio raditi razumem reč reći računar roditelji ručak rođendan rekao rekla ruka \
sada sad svi sve svaki svoj sestra sin sutra subota sreda srećno sreća stan stvar strana sat sati slika slušam slovo soba \
srpski Srbija sve svet sunce septembar stari sto spreman strpljenje snimi sačuvaj \
škola šta šef šest šeta \
ti trenutno tri tražim taksi tiho toplo tata teško \
utorak učitelj ukus \
fajl februar film folder fotografija \
hvala hoću hoćeš hoće hajde hleb hrana hladno \
cena ceo cela centar crno \
čaj čas često četiri četvrtak čitati čovek čuvaj čekaj čekam čestitam \
ćerka ćirilica ću ćeš će ćemo ćao \
džep";

/// The common words of English.
const ENGLISH: &str = "the and to of a in is it you that he was for on are with as I his they be at one have this from \
or had by not but what all were we when your can said there use an each which she do how their if will up other about \
out many then them these so some her would make like him into time has look two more write go see number no way could \
people my than first water been call who oil its now find long down day did get come made may part over new sound take \
only little work know place year live me back give most very after thing things our just name good sentence man think say \
great where help through much before line right too means old any same tell boy follow came want show also around form \
three small set put end does another well large must big even such because turn here why ask went men read need land \
different home us move try kind hand picture again change off play spell air away animal house point page letter mother \
answer found study still learn should world high every near add food between own below country last school father keep \
tree never start city earth eyes light thought head under story saw left few while along might close something seem next \
hard open example begin life always those both paper together got group often run important until children side feet car \
mile night walk white sea began grow took river four carry state once book hear stop without second later miss idea \
enough eat face watch far really almost let above girl sometimes mountain cut young talk soon list song being leave \
family it's hello thank thanks please today tomorrow yesterday morning evening week month meeting message sorry yes \
maybe doctor friend happy birthday welcome computer file folder save keyboard mouse screen window internet email address \
phone question problem better best everything everyone nothing someone already although available understand would \
believe remember weekend Monday Tuesday Wednesday Thursday Friday Saturday Sunday January February March April June July \
August September October November December good-bye love money music movie game job wait ready quick quickly quiet";

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    fn words(typed: &str, l: Layout) -> Vec<std::string::String> {
        let mut out = [Word::default(); 3];
        let n = suggest(typed, l, &mut out);
        out[..n].iter().map(|w| w.as_str().into()).collect()
    }

    #[test]
    fn every_row_is_full_and_every_letter_has_a_key() {
        for row in 0..ROWS {
            assert_eq!(keys().filter(|k| k.1 == row).map(|k| k.3).sum::<i32>(), UNITS, "row {row}");
        }
        assert_eq!(key_at(1, 6), Some(16));
        assert_eq!(key_at(4, 30), Some(57));
        assert_eq!(key_at(4, 60), None);
        for (l, all) in [
            (Layout::Us, "abcdefghijklmnopqrstuvwxyz0123456789-=[];',./\\`"),
            (Layout::SerbianLatin, "abcčćdđefghijklmnoprsštuvzž"),
            (Layout::SerbianCyrillic, "абвгдђежзијклљмнњопрстћуфхцчџш"),
        ] {
            for c in all.chars() {
                assert!(keys().any(|k| cap(k.0, l, false, false) == Some(c)), "{c} in {l:?}");
            }
        }
        assert_eq!(cap(16, Layout::Us, true, false), Some('Q'));
        assert_eq!(cap(57, Layout::Us, false, false), None);
    }

    #[test]
    fn words_are_finished() {
        assert_eq!(words("hv", Layout::SerbianLatin), ["hvala"]);
        assert_eq!(words("Hv", Layout::SerbianLatin), ["Hvala"]);
        assert_eq!(words("HV", Layout::SerbianLatin), ["HVALA"]);
        assert_eq!(words("sk", Layout::SerbianLatin), ["škola"]);
        assert!(words("šk", Layout::SerbianLatin).contains(&"škola".into()));
        assert_eq!(words("љу", Layout::SerbianCyrillic), ["љубав", "људи", "љубазно"]);
        assert_eq!(words("том", Layout::SerbianCyrillic), Vec::<std::string::String>::new());
        assert_eq!(words("tom", Layout::Us), ["tomorrow"]);
        assert!(words("hval", Layout::Us).contains(&"hvala".into()));
        assert!(words("", Layout::Us).is_empty());
        // A whole word is not offered again, its marked twin is.
        assert_eq!(words("sta", Layout::SerbianLatin)[0], "šta");
        assert!(!words("hvala", Layout::SerbianLatin).contains(&"hvala".into()));
        assert_eq!(words("beo", Layout::SerbianLatin), ["Beograd"]);
        assert_eq!(words("београ", Layout::SerbianCyrillic), ["Београд"]);
        assert_eq!(finish("hv", "hvala"), (0, "ala"));
        assert_eq!(finish("sk", "škola"), (2, "škola"));
        let mut w = Word::default();
        "nešto".chars().for_each(|c| w.push(c));
        w.pop();
        w.pop();
        assert_eq!(w.as_str(), "neš");
        (0..60).for_each(|_| w.push('š'));
        assert_eq!(w.b.len(), w.as_str().len());
    }

    #[test]
    fn every_serbian_word_has_a_cyrillic_form() {
        for w in SERBIAN.split(' ') {
            assert!(cyrillic(&w.to_lowercase()).as_str().chars().all(|c| !c.is_ascii_alphabetic()), "{w}");
        }
    }
}
