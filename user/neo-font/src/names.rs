//! A name under a picture (step 1685): in a few short lines, and when that
//! is not enough cut in the middle, so the end that says what it is stays:
//! `Seminarski…rad.odt`.
//!
//! Inspired by: the names of Mac OS X's Finder (2001), cut in the middle,
//! and Workbench 3.5's icon texts (1999).

/// The longest line, in bytes.
pub const LONG: usize = 96;

fn cut(c: char) -> bool {
    matches!(c, ' ' | '-' | '_' | ',')
}

/// The longest beginning of `t` no wider than `room`; at least a letter.
fn fits(t: &str, room: i32, wide: &dyn Fn(&str) -> i32) -> usize {
    let mut end = 0;
    for (k, c) in t.char_indices() {
        let to = k + c.len_utf8();
        if end > 0 && wide(&t[..to]) > room {
            break;
        }
        end = to;
    }
    end
}

/// `name` in at most `most` lines no wider than `room`; each to `f` with
/// its number. Returns how many.
pub fn lay(name: &str, room: i32, most: usize, wide: &dyn Fn(&str) -> i32, f: &mut dyn FnMut(usize, &str)) -> usize {
    let mut rest = name.trim();
    let mut n = 0;
    while n + 1 < most && !rest.is_empty() && wide(rest) > room {
        let end = fits(rest, room, wide);
        // After a space or a dash, when a good part of the line stays.
        let good = rest[..end].char_indices().rev().find(|x| cut(x.1)).map(|x| x.0 + x.1.len_utf8());
        // A whole word that just fits before a space is a line too.
        let end = if rest[end..].starts_with(' ') { end } else { good.filter(|g| *g * 2 >= end).unwrap_or(end) };
        f(n, rest[..end].trim_end());
        rest = rest[end..].trim_start();
        n += 1;
    }
    if rest.is_empty() && n > 0 {
        return n;
    }
    if wide(rest) <= room || most == 0 {
        f(n, rest);
        return n + 1;
    }
    // The last line: its beginning, three dots, its end.
    let mut b = [0u8; LONG];
    let mut made = |a: usize, z: usize| -> usize {
        let parts = [&rest[..a], "…", &rest[z..]];
        let mut n = 0;
        for p in parts {
            if n + p.len() > LONG {
                return 0;
            }
            b[n..n + p.len()].copy_from_slice(p.as_bytes());
            n += p.len();
        }
        n
    };
    // The ending and three letters before it, in two thirds of the line.
    let dot = rest.rfind('.').filter(|d| rest.len() - d <= 6).unwrap_or(rest.len());
    let mut z = rest.len();
    for (k, _) in rest.char_indices().rev() {
        if wide(&rest[k..]) > room * 2 / 3 || k < dot && rest[k..dot].chars().count() > 3 {
            break;
        }
        z = k;
    }
    let mut a = 0;
    for (k, c) in rest[..z].char_indices() {
        let to = k + c.len_utf8();
        // The three dots are as wide as two letters at most.
        if made(to, z) == 0 || wide(&rest[..to]) + wide("…") + wide(&rest[z..]) > room {
            break;
        }
        a = to;
    }
    let m = made(a, z);
    f(n, core::str::from_utf8(&b[..m]).unwrap_or(rest));
    n + 1
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::{String, ToString};
    use std::vec::Vec;

    fn of(name: &str, cells: i32, most: usize) -> Vec<String> {
        let mut v = Vec::new();
        let n = lay(name, cells * 8, most, &|t| t.chars().count() as i32 * 8, &mut |k, t| {
            assert_eq!(k, v.len());
            assert!(t.chars().count() as i32 <= cells, "{t}");
            v.push(t.to_string());
        });
        assert_eq!(n, v.len());
        v
    }

    #[test]
    fn names_under_icons() {
        assert_eq!(of("Kanta", 9, 2), ["Kanta"]);
        assert_eq!(of("WINDOWS 11", 9, 2), ["WINDOWS", "11"]);
        assert_eq!(of("Seminarski-rad.odt", 11, 2), ["Seminarski-", "rad.odt"]);
        // One line: the end stays.
        assert_eq!(of("Seminarskirad.odt", 11, 1), ["Sem…rad.odt"]);
        assert_eq!(of("Pismo za škola i još nešto.docx", 9, 2), ["Pismo za", "šk…o.docx"]);
        assert_eq!(of("ŠĐČĆŽŠĐČĆŽŠĐČĆŽ", 6, 1), ["ŠĐ…ČĆŽ"]);
        assert_eq!(of("", 6, 2), [""]);
        assert_eq!(of("abc", 1, 1).len(), 1);
    }
}
