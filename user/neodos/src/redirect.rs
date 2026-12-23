//! `NIL:`, `PIPE:` and redirection for every command (step 274).
//!
//! - `<command> > <file>` writes what the command prints into the file
//!   instead of on the screen; `>>` adds it at the end.
//! - `<command> > NIL:` throws the output away (the AmigaDOS `NIL:`).
//! - `<command> | <command>` hands the first command's output to the next
//!   one through `PIPE:` (a file in `RAM:t/`). The next command reads
//!   `PIPE:` where it names it; otherwise Neo adds it as the file to read
//!   (`DIR | SORT`, `DIR | HEAD 5`); `GREP`/`SEARCH <word>` after a `|`
//!   keeps the lines with the word. Up to four commands in a row.
//!
//! The target must name a volume (`RAM:x.txt`, `DH0:log`, `NIL:`), so a
//! `>` in `IF`, `CALC` or Neo BASIC still compares.
//!
//! Inspired by: AmigaDOS `>`, `>>` and `NIL:` (Commodore, 1985), the
//! `PIPE:` handler (AmigaOS 2.0, 1990), Unix pipes (Doug McIlroy, 1973).

use crate::{expand_and_run, History, Shell};
use neo_rt::println;

const MAX: usize = 32 * 1024;
static mut OUT: [u8; MAX] = [0; MAX];
static mut OLD: [u8; MAX] = [0; MAX];

/// The file behind `PIPE:`.
pub const PIPE_FILE: &str = "RAM:t/pipe";

/// Commands that read `>` or `|` themselves.
const OWN: [&str; 9] = ["echo", "basic", "calc", "if", "alias", "bejzik", "racunaj", "ako", "for"];

/// Splits off an unquoted `sep` (with a space before it).
fn split_unquoted<'a>(text: &'a str, sep: &str) -> Option<(&'a str, &'a str)> {
    let b = text.as_bytes();
    let mut quoted = false;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'"' {
            quoted = !quoted;
        } else if !quoted && text[i..].starts_with(sep) && i > 0 && b[i - 1] == b' ' {
            return Some((&text[..i], &text[i + sep.len()..]));
        }
        i += 1;
    }
    None
}

/// Runs `text` when it has `>`, `>>` or `|`; None when it has none.
pub fn run(shell: &mut Shell, hist: &History, text: &str, depth: u8) -> Option<Option<i64>> {
    let first = text.trim_start().split(' ').next().unwrap_or("");
    if OWN.iter().any(|w| first.eq_ignore_ascii_case(w)) {
        return None;
    }
    if text.contains(" | ") && split_unquoted(text, "| ").is_some() {
        return Some(pipe(shell, hist, text, depth));
    }
    // The last unquoted `>` or `>>` with a volume name after it.
    let (cmd, rest) = split_last_gt(text)?;
    let (append, target) = match rest.strip_prefix('>') {
        Some(t) => (true, t.trim()),
        None => (false, rest.trim()),
    };
    if target.is_empty() || target.contains(' ') || !target.contains(':') {
        return None;
    }
    Some(to_file(shell, hist, cmd.trim(), target, append, depth))
}

fn split_last_gt(text: &str) -> Option<(&str, &str)> {
    let b = text.as_bytes();
    let mut quoted = false;
    let mut at = None;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'"' {
            quoted = !quoted;
        } else if !quoted && b[i] == b'>' && i > 0 {
            at = Some(i);
            if i + 1 < b.len() && b[i + 1] == b'>' {
                i += 1;
            }
        }
        i += 1;
    }
    let at = at?;
    // `>>` keeps both: the second `>` tells to add.
    let start = if at > 0 && b[at - 1] == b'>' { at - 1 } else { at };
    Some((&text[..start], &text[start + 1..]))
}

/// Runs `cmd` with its printing kept; returns the bytes and the result.
fn quiet(shell: &mut Shell, hist: &History, cmd: &str, depth: u8) -> (usize, Option<i64>) {
    // Safe: the one static buffer of this program; the capture ends below.
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    neo_rt::capture_quiet(&mut out[..]);
    let r = expand_and_run(shell, hist, cmd, depth);
    (neo_rt::capture_end(), r)
}

fn is_nil(target: &str) -> bool {
    target.eq_ignore_ascii_case("nil:")
}

fn to_file(shell: &mut Shell, hist: &History, cmd: &str, target: &str, append: bool, depth: u8) -> Option<i64> {
    let (n, r) = quiet(shell, hist, cmd, depth);
    if is_nil(target) {
        return r;
    }
    let target = if target.eq_ignore_ascii_case("pipe:") { PIPE_FILE } else { target };
    // Safe: the static buffers of this program.
    let out = unsafe { &(&*core::ptr::addr_of!(OUT))[..n] };
    let old = unsafe { &mut *core::ptr::addr_of_mut!(OLD) };
    let mut had = 0;
    if append {
        had = shell.read_all(target, &mut old[..]).unwrap_or(0);
    }
    if !shell.put_parts(target, &[&old[..had], out]) {
        println!("> {}: {}", target, crate::tr("nije upisano", "not written").as_str());
    }
    if n == MAX {
        println!("> {}: {}", target, crate::tr("izlaz je skraćen na 32 KiB", "the output was cut at 32 KiB").as_str());
    }
    r
}

/// `a | b | c`: each one's output is the next one's `PIPE:`.
fn pipe(shell: &mut Shell, hist: &History, text: &str, depth: u8) -> Option<i64> {
    let mut parts: [&str; 4] = [""; 4];
    let mut count = 0;
    let mut rest = text;
    while let Some((a, b)) = split_unquoted(rest, "| ") {
        if count == 3 {
            println!("{}", crate::tr("Najviše četiri naredbe u nizu.", "Four commands in a row at most.").as_str());
            return None;
        }
        parts[count] = a.trim_end().trim_end_matches('|').trim();
        count += 1;
        rest = b.trim();
    }
    parts[count] = rest;
    count += 1;
    let mut r = None;
    for (i, part) in parts[..count].iter().enumerate() {
        let mut line = [0u8; 240];
        let cmd = if i == 0 { part } else { with_pipe(part, &mut line) };
        if i > 0 {
            let first = cmd.split(' ').next().unwrap_or("");
            if first.eq_ignore_ascii_case("grep") || first.eq_ignore_ascii_case("search") {
                let word = cmd.split(' ').nth(1).unwrap_or("");
                let n = grep_pipe(shell, word, i + 1 == count);
                if i + 1 < count {
                    pipe_write(shell, n);
                }
                continue;
            }
        }
        if i + 1 == count {
            // The last one may itself go to a file.
            return match run(shell, hist, cmd, depth) {
                Some(r) => r,
                None => expand_and_run(shell, hist, cmd, depth),
            };
        }
        let (n, rr) = quiet(shell, hist, cmd, depth);
        r = rr;
        pipe_write(shell, n);
    }
    r
}

fn pipe_write(shell: &Shell, n: usize) {
    // Safe: the one static buffer of this program.
    let out = unsafe { &(&*core::ptr::addr_of!(OUT))[..n] };
    shell.put_parts(PIPE_FILE, &[out]);
}

/// The command with `PIPE:` in its place, or added as the file to read.
fn with_pipe<'a>(part: &'a str, line: &'a mut [u8; 240]) -> &'a str {
    let has = part.split(' ').any(|w| w.eq_ignore_ascii_case("pipe:"));
    let first = part.split(' ').next().unwrap_or("");
    let mut n = 0;
    let mut add = |s: &str, n: &mut usize| {
        let k = s.len().min(240 - *n);
        line[*n..*n + k].copy_from_slice(&s.as_bytes()[..k]);
        *n += k;
    };
    if has {
        return part;
    }
    let head = ["head", "tail", "type", "cat", "sort", "wc", "more"].iter().any(|w| first.eq_ignore_ascii_case(w));
    if head {
        // HEAD 5 → HEAD PIPE: 5
        add(first, &mut n);
        add(" PIPE:", &mut n);
        add(&part[first.len()..], &mut n);
    } else {
        add(part, &mut n);
        add(" PIPE:", &mut n);
    }
    core::str::from_utf8(&line[..n]).unwrap_or(part)
}

/// GREP after a `|`: the lines of `PIPE:` with `word` (letter case does
/// not count for A to Z). Prints them, or keeps them for the next one.
fn grep_pipe(shell: &Shell, word: &str, last: bool) -> usize {
    // Safe: the static buffers of this program.
    let old = unsafe { &mut *core::ptr::addr_of_mut!(OLD) };
    let got = shell.read_all(PIPE_FILE, &mut old[..]).unwrap_or(0);
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    let mut n = 0;
    for line in old[..got].split(|&b| b == b'\n') {
        if !contains_ci(line, word.as_bytes()) {
            continue;
        }
        if last {
            crate::show_line(line);
        } else if n + line.len() < MAX {
            out[n..n + line.len()].copy_from_slice(line);
            out[n + line.len()] = b'\n';
            n += line.len() + 1;
        }
    }
    n
}

fn contains_ci(hay: &[u8], needle: &[u8]) -> bool {
    needle.is_empty() || hay.windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
}
