//! The headings of a document and the chapters under them (step 1679): a
//! list to go by, and a chapter that moves with all it has.
//!
//! Inspired by: the outline of MORE (Mac, 1986) and of WordPerfect 5.1.

/// Every heading (`#` to `######`, not inside code): where its line
/// begins, its level and its words.
pub fn heads<'a>(t: &'a str, f: &mut dyn FnMut(usize, u8, &'a str)) {
    let mut off = crate::rich::front(t).1;
    let mut code: Option<&str> = None;
    for line in t[off..].split('\n') {
        let l = line.trim_start_matches(' ');
        let fence = ["```", "~~~"].into_iter().find(|x| l.starts_with(x));
        match (code, fence) {
            (Some(a), Some(b)) if a == b => code = None,
            (None, Some(b)) => code = Some(b),
            _ => {}
        }
        if code.is_none() && line.starts_with('#') {
            let level = line.bytes().take_while(|&c| c == b'#').count();
            let words = line[level..].trim();
            if level <= 6 && !words.is_empty() && line.as_bytes()[level] == b' ' {
                f(off, level as u8, words);
            }
        }
        off += line.len() + 1;
    }
}

/// A heading's line with the line of attributes over it.
fn begins(t: &str, at: usize) -> usize {
    let Some(over) = t[..at].strip_suffix('\n') else { return at };
    let line = over.rfind('\n').map_or(0, |n| n + 1);
    if crate::rich::is_attrs(&over[line..]) {
        line
    } else {
        at
    }
}

/// The chapter of the `k`th heading: from its line to the next heading
/// that is not under it.
pub fn chapter(t: &str, k: usize) -> Option<(usize, usize)> {
    let (mut n, mut from, mut end) = (0, None, None);
    heads(t, &mut |at, level, _| {
        match from {
            None if n == k => from = Some((at, level)),
            Some((_, l)) if level <= l && end.is_none() => end = Some(begins(t, at)),
            _ => {}
        }
        n += 1;
    });
    from.map(|(at, _)| (begins(t, at), end.unwrap_or(t.len())))
}

/// Chapter `k` goes before chapter `to` (or to the end): which part of the
/// text changes, and where in it the second piece begins; the change is
/// that the two pieces change places. `None`: it is there already, or
/// would go into itself.
pub fn moved(t: &str, k: usize, to: Option<usize>) -> Option<(usize, usize, usize)> {
    let (a, b) = chapter(t, k)?;
    let p = match to {
        Some(to) => chapter(t, to)?.0,
        None => t.len(),
    };
    if p < a {
        Some((p, a, b))
    } else if p > b {
        Some((a, b, p))
    } else {
        None
    }
}

/// The two pieces in their new places, with an empty line between them.
pub fn swapped<'a>(t: &'a str, (a, m, e): (usize, usize, usize)) -> [&'a str; 4] {
    let (one, two) = (&t[a..m], &t[m..e]);
    let whole = two.trim_end_matches('\n');
    if whole.len() + 2 <= two.len() || one.is_empty() {
        [two, one, "", ""]
    } else {
        // The last chapter has no empty line after it; now the other is
        // the last.
        let tail = &two[whole.len()..];
        [whole, "\n\n", one.trim_end_matches('\n'), tail]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::string::String;

    const T: &str = "# A\n\na\n\n## A1\n\nx\n\n{.center}\n# B\n\n```\n# not\n```\n\n# C\n\nc";

    fn go(k: usize, to: Option<usize>) -> Option<String> {
        let r = moved(T, k, to)?;
        Some(std::format!("{}{}{}", &T[..r.0], swapped(T, r).concat(), &T[r.2..]))
    }

    #[test]
    fn finds_headings_and_chapters() {
        let mut l = std::vec::Vec::new();
        heads(T, &mut |_, n, w| l.push((n, w)));
        assert_eq!(l, [(1, "A"), (2, "A1"), (1, "B"), (1, "C")]);
        let (a, b) = chapter(T, 2).unwrap();
        assert!(T[a..b].starts_with("{.center}\n# B") && T[a..b].ends_with("```\n\n"));
        assert_eq!(chapter(T, 0).unwrap().1, a);
    }

    #[test]
    fn moves_chapters_whole() {
        let t = go(3, Some(0)).unwrap();
        assert!(t.starts_with("# C\n\nc\n\n# A\n\na"), "{t}");
        assert!(t.ends_with("# not\n```"), "{t}");
        let t = go(0, None).unwrap();
        assert!(t.starts_with("{.center}\n# B") && t.ends_with("# C\n\nc\n\n# A\n\na\n\n## A1\n\nx"), "{t}");
        assert_eq!(go(0, Some(1)), None);
        assert_eq!(go(0, Some(2)), None);
        assert_eq!(go(3, None), None);
        assert!(go(1, Some(0)).unwrap().starts_with("## A1\n\nx\n\n# A\n\na\n\n{.center}"));
    }
}
