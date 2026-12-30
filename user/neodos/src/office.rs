//! Quill's own DOCX and ODT in Neo DOS (step 766, the Quill half, 1.0),
//! on neo-office.library: a Word or LibreOffice document opens in Quill
//! as Markdown and is saved back as the same kind of file.
//!
//! - `QUILL OPEN <file.docx|file.odt>`: the window, as with `.md`.
//! - `QUILL VIEW`, `QUILL EXPORT <file.docx> HTML|EPUB|PDF|DOCX|ODT`.
//! - `CONVERT <file.docx> TO MD|TXT|HTML|ODT`, `CONVERT <file.md> TO
//!   DOCX|ODT`.
//! - What Quill does not keep (pictures, notes, comments, text boxes) is
//!   counted when the file opens; the first time, the original is kept
//!   beside it as `<name>.orig.docx` (or `.orig.odt`), so saving never
//!   loses a picture for good. The full office is step 1026 and
//!   *Convert to…* through LibreOffice step 1338.
//!
//! End user: double click a .docx, write, Ctrl+S. Power user: the same
//! from Neo DOS, in scripts, and the library for other programs.
//!
//! Inspired by: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc
//! (John MacFarlane, 2006), Amiga datatypes (1992).

use crate::{tr, Shell};
use neo_office::{Error, Kind};
use neo_rt::println;

/// The ZIP file in the top half of the big buffer, the XML below it.
const HALF: usize = 2 * 1024 * 1024;

pub fn kind(name: &str) -> Option<Kind> {
    neo_office::kind_of(name)
}

fn why(e: Error) -> crate::Txt {
    match e {
        Error::Zip(neo_zip::Error::NotZip) => tr("nije ni DOCX ni ODT (nije ZIP)", "neither DOCX nor ODT (not a ZIP)"),
        Error::Zip(neo_zip::Error::Unsupported) => tr(
            "zaštićen lozinkom ili ZIP64, Pero ga još ne otvara",
            "password protected or ZIP64, Quill cannot open it yet",
        ),
        Error::Zip(neo_zip::Error::TooBig) | Error::TooBig => tr(
            "prevelik za Pero (tekst do 46 KB, fajl do 2 MB)",
            "too big for Quill (text up to 46 KB, the file up to 2 MB)",
        ),
        Error::Zip(_) => tr("fajl je oštećen", "the file is damaged"),
        Error::NotDocx | Error::NotOdt => tr("ZIP, ali nije dokument", "a ZIP, but not a document"),
    }
}

/// `<base>.orig.<ext>` beside `file`.
fn orig_name(file: &str, k: Kind) -> crate::Txt {
    let base = file.rsplit_once('.').map_or(file, |x| x.0);
    let mut t = crate::Txt::new();
    t.push(base);
    t.push(".orig.");
    t.push(k.ext());
    t
}

/// Reads a DOCX or ODT as Markdown into `out`; says on the screen what
/// was left out. None (with a word why) when it cannot.
pub fn read_md(shell: &Shell, file: &str, out: &mut [u8]) -> Option<usize> {
    let big = crate::disc::big();
    let (scratch, top) = big.split_at_mut(HALF);
    let top = &mut top[..HALF];
    let n = match shell.read_all(file, top) {
        Some(n) if n == top.len() => {
            println!("{}: {}", file, why(Error::TooBig).as_str());
            return None;
        }
        Some(n) => n,
        None => {
            crate::no_file(file);
            return None;
        }
    };
    match neo_office::to_markdown(&top[..n], scratch, out) {
        Ok(r) => {
            if r.lost > 0 {
                let k = neo_office::sniff(&top[..n]).unwrap_or(Kind::Docx);
                let orig = orig_name(file, k);
                let kept = shell.open(orig.as_str()).map(|h| crate::close_after(h, ())).is_some()
                    || put_after_name(shell, orig.as_str(), top, n, true);
                println!(
                    "{} {} {} {}",
                    tr("Pero:", "Quill:"),
                    r.lost,
                    tr(
                        "stvari (slike, fusnote, komentari, okviri) Pero ne čuva u tekstu;",
                        "things (pictures, notes, comments, frames) Quill does not keep in the text;"
                    )
                    .as_str(),
                    if kept {
                        tr("original je sačuvan kao", "the original is kept as")
                    } else {
                        tr("original nije mogao da se sačuva kao", "the original could not be kept as")
                    }
                    .as_str()
                );
                println!("  {}", orig.as_str());
            }
            Some(r.n)
        }
        Err(e) => {
            println!("{}: {}", file, why(e).as_str());
            None
        }
    }
}

/// Room in front of a file in the big buffer for its name.
const NAME_ROOM: usize = 256;

/// Writes `buf[NAME_ROOM..NAME_ROOM + n]` as `file`, its path put just in
/// front of it (the way the system wants a file: name, then contents).
/// When `buf` holds the data at 0 instead, it is moved up first.
fn put_after_name(shell: &Shell, file: &str, buf: &mut [u8], n: usize, at_zero: bool) -> bool {
    let Some((v, path)) = shell.resolve(file) else {
        println!("{}: {}", file, tr("nema takvog diska.", "no such volume.").as_str());
        return false;
    };
    if path.len() > NAME_ROOM || NAME_ROOM + n > buf.len() {
        return false;
    }
    if at_zero {
        buf.copy_within(0..n, NAME_ROOM);
    }
    let start = NAME_ROOM - path.len();
    buf[start..NAME_ROOM].copy_from_slice(path.as_bytes());
    match neo_rt::put(crate::VOLUMES[v].1, &buf[start..NAME_ROOM + n], path.len()) {
        Ok(_) => true,
        Err(e) => {
            crate::Shell::say_write_error(file, e);
            false
        }
    }
}

/// Writes Markdown `md` as `file`, DOCX or ODT by its name. True when it
/// was written.
pub fn write_md(shell: &Shell, file: &str, md: &[u8]) -> bool {
    let Some(k) = kind(file) else { return false };
    let text = core::str::from_utf8(md).unwrap_or("");
    let big = crate::disc::big();
    let (scratch, out) = big.split_at_mut(HALF);
    let (date, time) = neo_zip::dos_time(neo_rt::clock());
    match neo_office::from_markdown(k, text, scratch, &mut out[NAME_ROOM..HALF], date, time) {
        Ok(n) => put_after_name(shell, file, &mut out[..HALF], n, false),
        Err(e) => {
            println!("{}: {}", file, why(e).as_str());
            false
        }
    }
}
