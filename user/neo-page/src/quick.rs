//! Quick correct (step 1663): what the letter just typed makes right, as
//! straight quotes, two hyphens for a dash or a small letter after a full
//! stop. It looks only at the paragraph up to the cursor and says what to
//! put where; the caller changes the text as one step, so one undo takes
//! just the correction back.
//!
//! Inspired by: AutoCorrect in Wordworth (Amiga, 1990s) and Word 6.0
//! (1993), QuickCorrect in WordPerfect (Windows, 1996).

/// The rules, a bit each.
pub const QUOTES: u8 = 1;
pub const DASHES: u8 = 2;
pub const DOTS: u8 = 4;
pub const SIGNS: u8 = 8;
pub const CAPITALS: u8 = 16;
pub const SLIPS: u8 = 32;
pub const ALL: u8 = 63;

/// What goes in the place of `from..to` of the text looked at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fix<'a> {
    pub from: usize,
    pub to: usize,
    pub with: &'a str,
    /// The first letter of `with` becomes a capital.
    pub capital: bool,
    pub rule: u8,
}

/// Words that end in a full stop inside a sentence.
const SHORT: [&str; 60] = [
    "npr", "dr", "mr", "prof", "ul", "br", "str", "itd", "tj", "tzv", "god", "gosp", "ing", "dipl", "bul", "inž", "čl",
    "st", "sl", "vek", "sv", "tel", "min", "max", "sek", "kom", "din", "op", "vidi", "resp", "нпр", "др", "мр", "проф",
    "ул", "бр", "стр", "итд", "тј", "тзв", "год", "инж", "чл", "св", "тел", "mrs", "ms", "vs", "etc", "eg", "ie", "no",
    "vol", "fig", "jr", "sr", "inc", "ltd", "approx", "dept",
];

fn is_mark(c: char) -> bool {
    matches!(c, '*' | '_' | '~' | '[')
}

/// `t` without the marks and tags at its end.
fn bare(t: &str) -> &str {
    let mut t = t.trim_end_matches(is_mark);
    while let Some((a, tag)) = t.strip_suffix('>').and_then(|x| x.rsplit_once('<')) {
        if !tag.starts_with(|c: char| c == '/' || c.is_ascii_alphabetic()) {
            break;
        }
        t = a.trim_end_matches(is_mark);
    }
    t
}

/// The letters at the end of `t`.
fn tail(t: &str) -> &str {
    let n: usize = t.chars().rev().take_while(|c| c.is_alphabetic()).map(char::len_utf8).sum();
    &t[t.len() - n..]
}

fn capital(w: &str) -> bool {
    w.chars().next().is_some_and(char::is_uppercase)
}

/// `t` is the paragraph up to the cursor, `c` the letter typed last: its
/// last one, or `\n` for Enter, which is not in it yet. `right` knows the
/// slips and the person's own words.
pub fn fix<'a>(t: &str, c: char, rules: u8, serbian: bool, right: &dyn Fn(&str) -> Option<&'a str>) -> Option<Fix<'a>> {
    let on = |r: u8| rules & r != 0;
    let rest = if c == '\n' { t } else { t.strip_suffix(c)? };
    // Inside `code` nothing is corrected.
    if rest.bytes().filter(|b| *b == b'`').count() % 2 != 0 || c == '`' {
        return None;
    }
    let put = |from: usize, to: usize, with: &'a str, rule: u8| Some(Fix { from, to, with, capital: false, rule });
    let seen = bare(rest);
    let before = seen.chars().next_back();
    let begins = before.is_none_or(|b| b.is_whitespace() || "([{—–/„‘".contains(b) || !serbian && b == '“');
    let k = rest.len();
    match c {
        '"' if on(QUOTES) => {
            let (open, close) = if serbian { ("„", "“") } else { ("“", "”") };
            let inside = seen.matches(open).count() > seen.matches(close).count();
            // 5" are inches, unless a quotation is open.
            let inches = before.is_some_and(|b| b.is_ascii_digit()) && !inside;
            return if inches { None } else { put(k, k + 1, if begins { open } else { close }, QUOTES) };
        }
        '\'' if on(QUOTES) && before.is_some_and(char::is_alphabetic) => return put(k, k + 1, "’", QUOTES),
        '\'' if on(QUOTES) && begins && !serbian => return put(k, k + 1, "‘", QUOTES),
        '.' if on(DOTS) && rest.ends_with("..") && !rest.ends_with("...") => return put(k - 2, k + 1, "…", DOTS),
        ')' if on(SIGNS) => {
            for (w, s) in [("(c", "©"), ("(r", "®"), ("(tm", "™")] {
                let at = k.saturating_sub(w.len());
                if rest.get(at..).is_some_and(|e| e.eq_ignore_ascii_case(w)) {
                    return put(at, k + 1, s, SIGNS);
                }
            }
        }
        '>' if on(SIGNS) && (rest.ends_with(" -") || rest == "-") => return put(k - 1, k + 1, "→", SIGNS),
        _ => {}
    }
    if on(CAPITALS) && c.is_lowercase() && rest.ends_with(|b: char| b.is_whitespace() || is_mark(b)) {
        let ended = seen.trim_end();
        let ended = ended.trim_end_matches(is_mark).trim_end_matches(['”', '“', '"', ')']);
        let stop = ended.chars().next_back();
        let word = tail(ended.strip_suffix('.').unwrap_or(""));
        let head = ended.len().saturating_sub(word.len() + 1);
        let abbreviated = word.chars().count() < 2
            || SHORT.iter().any(|s| s.chars().eq(word.chars().flat_map(char::to_lowercase)))
            || ended.get(..head).is_some_and(|h| h.ends_with('.'));
        if seen.ends_with(char::is_whitespace) && (matches!(stop, Some('!' | '?')) || stop == Some('.') && !abbreviated)
        {
            return Some(Fix { from: k, to: k + c.len_utf8(), with: "", capital: true, rule: CAPITALS });
        }
    }
    if c.is_alphabetic() || c.is_ascii_digit() {
        return None;
    }
    if on(DASHES) && matches!(c, ' ' | '\n') {
        for (w, s) in [("---", "—"), ("--", "–")] {
            if let Some(a) = rest.strip_suffix(w) {
                let good = !a.trim().is_empty() && !a.ends_with('-');
                return if good { put(a.len(), k, s, DASHES) } else { None };
            }
        }
    }
    if !on(SLIPS) {
        return None;
    }
    if c == '?' {
        // "Dali" asks only where the question begins.
        let from = rest.rfind(['.', '!', '?']).map_or(0, |p| p + 1);
        let from = from + rest[from..].find(char::is_alphabetic).unwrap_or(0);
        let first = rest[from..].split(|x: char| !x.is_alphabetic()).next().unwrap_or("");
        for (w, r) in [("dali", "da li"), ("дали", "да ли")] {
            if first.chars().flat_map(char::to_lowercase).eq(w.chars()) && first.len() < rest.len() - from {
                return Some(Fix { from, to: from + w.len(), with: r, capital: capital(first), rule: SLIPS });
            }
        }
    }
    let word = tail(rest);
    // Part of an address or a file's name is no word.
    let joined = rest[..rest.len() - word.len()].ends_with(['/', '.', ':', '@', '_', '-', '\\', '#']);
    if word.is_empty() || joined || matches!(c, '/' | '@' | '_' | '-' | ':' | '\\') {
        return None;
    }
    right(word).map(|w| Fix { from: k - word.len(), to: k, with: w, capital: capital(word), rule: SLIPS })
}

/// A letter as a capital: the one letter most of them become.
pub fn upper(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slips(w: &str) -> Option<&'static str> {
        [("nebi", "ne bi"), ("нећу", "нећу"), ("teh", "the")].iter().find(|x| w.to_lowercase() == x.0).map(|x| x.1)
    }

    /// Types `s` letter by letter, as the window does.
    fn typed(s: &str, rules: u8, serbian: bool) -> String {
        let mut t = String::new();
        for c in s.chars() {
            if c != '\n' {
                t.push(c);
            }
            if let Some(f) = fix(&t, c, rules, serbian, &slips) {
                let mut with = f.with.to_string();
                if f.with.is_empty() {
                    with = t[f.from..f.to].into();
                }
                if f.capital {
                    let first = with.chars().next().unwrap();
                    with = upper(first).to_string() + &with[first.len_utf8()..];
                }
                t.replace_range(f.from..f.to, &with);
            }
        }
        t
    }

    #[test]
    fn typing_is_corrected() {
        for (s, sr, en) in [
            ("Kaže \"Dobar dan\" i ode", "Kaže „Dobar dan“ i ode", "Kaže “Dobar dan” i ode"),
            ("(\"a\") **\"b\"**", "(„a“) **„b“**", "(“a”) **“b”**"),
            ("ekran od 24\" i \"soba 5\"", "ekran od 24\" i „soba 5“", "ekran od 24\" i “soba 5”"),
            ("<b>\"a\"</b> \"b\"", "<b>„a“</b> „b“", "<b>“a”</b> “b”"),
            ("it's", "it’s", "it’s"),
            ("a -- b --- c", "a – b — c", "a – b — c"),
            ("ls --help", "ls --help", "ls --help"),
            ("--- ", "--- ", "--- "),
            ("i tako... (c) (TM) a -> b", "i tako… © ™ a → b", "i tako… © ™ a → b"),
            ("Kraj. novo! šta? ћао", "Kraj. Novo! Šta? Ћао", "Kraj. Novo! Šta? Ћао"),
            (
                "npr. ovo, 5. maja, dr. petar, A. b",
                "npr. ovo, 5. maja, dr. petar, A. b",
                "npr. ovo, 5. maja, dr. petar, A. b",
            ),
            ("e.g. this", "e.g. this", "e.g. this"),
            ("Nebi došao, nebi.", "Ne bi došao, ne bi.", "Ne bi došao, ne bi."),
            ("Dali ideš?", "Da li ideš?", "Da li ideš?"),
            ("Šta su dali?", "Šta su dali?", "Šta su dali?"),
            ("`nebi \"a\" -- ` x.nebi ", "`nebi \"a\" -- ` x.nebi ", "`nebi \"a\" -- ` x.nebi "),
            ("on nebi\n", "on ne bi", "on ne bi"),
        ] {
            assert_eq!(typed(s, ALL, true), sr);
            assert_eq!(typed(s, ALL, false), en);
            assert_eq!(typed(s, 0, true), s.replace('\n', ""));
        }
        assert_eq!(typed("\"a\" -- nebi ", ALL & !QUOTES, true), "\"a\" – ne bi ");
    }
}
