//! Step 1232, first part: Quill writes without saving.
//!
//! - `QUILL WRITE <text>`: the first line starts a document in
//!   `DH0:Documents/`, named from that line; each next line is added at
//!   the end and kept at once. `QUILL WRITE NEW <text>` starts another.
//! - `QUILL TITLE <text>`: a new first line, and the file is renamed with
//!   it.
//! - `QUILL LAST`: the last document, its last lines and the place you
//!   stopped (ENVARC:quilllast).
//!
//! End user: write, nothing to save, the name comes by itself. Power user:
//! the file is plain Markdown in Documents, *Save as* stays (`COPY`).
//!
//! Inspired by: Apple Notes (Apple, 2007), Google Docs autosave (Google,
//! 2006).

use crate::looks::{keep, now_text};
use crate::{tr, Shell, Txt};
use neo_rt::println;

const MAX: usize = crate::quillbig::MAX;

/// Room for the document at `path` and what is added to it.
fn doc(shell: &Shell, path: &str) -> Option<crate::quillpics::Moment> {
    let long = shell.open(path).map_or(0, |h| crate::close_after(h, neo_rt::file_size(h).unwrap_or(0)));
    crate::quillpics::Moment::new((long as usize).min(MAX) + 8192)
}

/// A file name from a line: lower case letters and digits, the rest a
/// dash, at most 40 characters, `.md` at the end.
fn name_from(line: &str) -> Txt {
    let mut t = Txt::new();
    t.push("DH0:Documents/");
    let mut n = 0;
    let mut dash = false;
    for c in line.trim().trim_start_matches('#').trim().chars() {
        if n >= 40 {
            break;
        }
        let c = match c {
            'č' | 'ć' | 'Č' | 'Ć' => 'c',
            'š' | 'Š' => 's',
            'ž' | 'Ž' => 'z',
            'đ' | 'Đ' => 'd',
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            let mut b = [0u8; 4];
            t.push(c.encode_utf8(&mut b));
            n += 1;
            dash = false;
        } else if !dash && n > 0 {
            t.push("-");
            n += 1;
            dash = true;
        }
    }
    if n == 0 {
        t.push("beleska");
    }
    let s = t.as_str().trim_end_matches('-');
    let mut out = Txt::new();
    out.push(s);
    out.push(".md");
    out
}

fn last() -> &'static str {
    now_text(b"quilllast")
}

fn lines_of(text: &[u8]) -> usize {
    text.iter().filter(|&&b| b == b'\n').count()
}

#[inline(never)]
pub fn write(shell: &mut Shell, arg: &str) {
    let mut text = arg.trim();
    let mut fresh = last().is_empty();
    if let Some(rest) =
        text.strip_prefix("NEW ").or_else(|| text.strip_prefix("new ")).or_else(|| text.strip_prefix("NOV "))
    {
        fresh = true;
        text = rest.trim();
    }
    if text.is_empty() {
        println!("QUILL WRITE [NEW] <{}>", tr("tekst", "text"));
        return;
    }
    let Some(mut m) = doc(shell, last()) else { return };
    let buf = &mut m[..];
    let mut path = Txt::new();
    let mut n = if fresh {
        path.push(name_from(text).as_str());
        buf[..2].copy_from_slice(b"# ");
        2
    } else {
        path.push(last());
        shell.read_all(path.as_str(), buf).unwrap_or(0)
    };
    let add = text.as_bytes();
    if n + add.len() + 1 > MAX {
        println!("{}", tr("Dokument je pun (4 MB): QUILL WRITE NEW.", "The document is full (4 MB): QUILL WRITE NEW."));
        return;
    }
    buf[n..n + add.len()].copy_from_slice(add);
    n += add.len();
    buf[n] = b'\n';
    n += 1;
    if fresh {
        // A blank line under the heading.
        buf[n] = b'\n';
        n += 1;
    }
    if shell.put_quiet(path.as_str(), &buf[..n]) {
        keep("quilllast", path.as_str());
        println!(
            "{} {} ({} {})",
            tr("Zapamćeno u", "Kept in"),
            path.as_str(),
            lines_of(&buf[..n]),
            tr("redova", "lines")
        );
    }
}

#[inline(never)]
pub fn title(shell: &mut Shell, arg: &str) {
    let text = arg.trim();
    let mut old = Txt::new();
    old.push(last());
    if text.is_empty() || old.as_str().is_empty() {
        println!("QUILL TITLE <{}> ({})", tr("naslov", "title"), tr("posle QUILL WRITE", "after QUILL WRITE"));
        return;
    }
    let Some(mut m) = doc(shell, old.as_str()) else { return };
    let buf = &mut m[..];
    let n = shell.read_all(old.as_str(), buf).unwrap_or(0);
    let body_at = buf[..n].iter().position(|&b| b == b'\n').map_or(n, |i| i + 1);
    let mut out = [0u8; 256];
    let head = b"# ";
    let t = text.as_bytes();
    let k = (head.len() + t.len() + 1).min(out.len());
    out[..2].copy_from_slice(head);
    out[2..k - 1].copy_from_slice(&t[..k - 3]);
    out[k - 1] = b'\n';
    let rest = n - body_at;
    if k + rest > MAX {
        return;
    }
    buf.copy_within(body_at..n, k);
    buf[..k].copy_from_slice(&out[..k]);
    let new = name_from(text);
    if shell.put_quiet(new.as_str(), &buf[..k + rest]) {
        if new.as_str() != old.as_str() {
            if let Some((v, p)) = shell.resolve(old.as_str()) {
                let _ = neo_rt::remove(crate::VOLUMES[v].1, p);
            }
        }
        keep("quilllast", new.as_str());
        println!("{} {}", tr("Novi naslov, fajl je sada", "New title, the file is now"), new.as_str());
    }
}

#[inline(never)]
pub fn show_last(shell: &mut Shell) {
    let mut path = Txt::new();
    path.push(last());
    if path.as_str().is_empty() {
        println!(
            "{}",
            tr("Još nema poslednjeg dokumenta: QUILL WRITE <tekst>.", "No last document yet: QUILL WRITE <text>.")
        );
        return;
    }
    let Some(mut m) = doc(shell, path.as_str()) else { return };
    let buf = &mut m[..];
    let Some(n) = shell.read_all(path.as_str(), buf) else {
        println!("{} {}", tr("Nema više:", "Gone:"), path.as_str());
        return;
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let total = text.lines().count();
    println!(
        "{} {} ({} {})",
        tr("Poslednji dokument:", "The last document:"),
        path.as_str(),
        total,
        tr("redova", "lines")
    );
    for l in text.lines().skip(total.saturating_sub(5)) {
        println!("  {}", l);
    }
    println!("{} {}", tr("Mesto: kraj, red", "Place: the end, line"), total);
}
