//! Quill's own DOCX and ODT in Neo DOS (step 766, the Quill half, 1.0),
//! on neo-office.library: a Word or LibreOffice document opens in Quill
//! as Markdown and is saved back as the same kind of file.
//!
//! - `QUILL OPEN <file.docx|file.odt>`: the window, as with `.md`.
//! - `QUILL VIEW`, `QUILL EXPORT <file.docx> HTML|EPUB|PDF|DOCX|ODT`.
//! - `CONVERT <file.docx> TO MD|TXT|HTML|ODT`, `CONVERT <file.md> TO
//!   DOCX|ODT`.
//! - Fonts, colours, paragraphs, tables, headers and the page come and go
//!   whole (step 1600); pictures are put in `<name>.files/` beside the
//!   document and go back into it when it is saved (step 1607).
//! - What Quill does not keep (notes, comments, text boxes, drawings) is
//!   counted when the file opens; the first time, the original is kept
//!   beside it as `<name>.orig.docx` (or `.orig.odt`), so saving never
//!   loses it for good. The full office is step 1026 and *Convert to…*
//!   through LibreOffice step 1338.
//!
//! End user: double click a .docx, write, Ctrl+S. Power user: the same
//! from Neo DOS, in scripts, and the library for other programs.
//!
//! Inspired by: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc
//! (John MacFarlane, 2006), Amiga datatypes (1992).

use crate::quillpics::{self, Moment};
use crate::{tr, Shell};
use neo_office::{Error, Kind};
use neo_rt::println;

/// The most a document may have, packed and with its pictures.
const WHOLE: usize = 64 << 20;
/// Tried first when one is written: most fit in it.
const USUAL: usize = 12 << 20;
/// Its XML, unpacked; what is tried first, and the most.
const USUAL_XML: usize = 8 << 20;
const XML: usize = 32 << 20;

pub fn kind(name: &str) -> Option<Kind> {
    neo_office::kind_of(name)
}

/// Why the last document could not be opened, for Quill's window.
static mut WHY: crate::Txt = crate::Txt::new();

pub fn why_not() -> crate::Txt {
    // Safe: Neo DOS runs one command at a time.
    unsafe { *core::ptr::addr_of!(WHY) }
}

/// Memory for a moment; says so when there is none.
fn room(bytes: usize) -> Option<Moment> {
    let m = Moment::new(bytes);
    if m.is_none() {
        let t = tr("nema dovoljno slobodne memorije", "not enough free memory");
        unsafe { *core::ptr::addr_of_mut!(WHY) = t };
        println!("{} ({} MB)", t.as_str(), bytes >> 20);
    }
    m
}

/// The same for a text file.
pub fn too_big() {
    why(Error::TooBig);
}

fn why(e: Error) -> crate::Txt {
    let t = reason(e);
    unsafe { *core::ptr::addr_of_mut!(WHY) = t };
    t
}

fn reason(e: Error) -> crate::Txt {
    match e {
        Error::Zip(neo_zip::Error::NotZip) => tr("nije ni DOCX ni ODT (nije ZIP)", "neither DOCX nor ODT (not a ZIP)"),
        Error::Zip(neo_zip::Error::Unsupported) => tr(
            "zaštićen lozinkom ili ZIP64, Pero ga još ne otvara",
            "password protected or ZIP64, Quill cannot open it yet",
        ),
        Error::Zip(neo_zip::Error::TooBig) | Error::TooBig => tr(
            "prevelik za Pero (tekst do 4 MB, fajl do 64 MB)",
            "too big for Quill (text up to 4 MB, the file up to 64 MB)",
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
    let Some((top, n)) = quillpics::file_to(shell, file, WHOLE as u64) else {
        match shell.open(file).map(|h| crate::close_after(h, neo_rt::file_size(h).unwrap_or(0))) {
            Some(1..) => println!("{}: {}", file, why(Error::TooBig).as_str()),
            Some(0) => println!("{}: {}", file, why(Error::Zip(neo_zip::Error::NotZip)).as_str()),
            None => crate::no_file(file),
        }
        return None;
    };
    let mut scratch = room(USUAL_XML)?;
    let dir = pictures_dir(shell, file);
    let mut r = neo_office::to_markdown_with(&top[..n], dir.as_str(), &mut scratch, out);
    if matches!(r, Err(Error::TooBig | Error::Zip(neo_zip::Error::TooBig))) {
        // A whole book: once more with all the room there is.
        drop(scratch);
        scratch = room(XML)?;
        r = neo_office::to_markdown_with(&top[..n], dir.as_str(), &mut scratch, out);
    }
    match r {
        Ok(r) => {
            let own = crate::quillfont::beside(crate::quillcmd::folder(file), dir.as_str());
            put_pictures(shell, &top[..n], own.as_str(), &mut scratch);
            if r.lost > 0 {
                let k = neo_office::sniff(&top[..n]).unwrap_or(Kind::Docx);
                let orig = orig_name(file, k);
                let kept = shell.open(orig.as_str()).map(|h| crate::close_after(h, ())).is_some() || {
                    drop(scratch);
                    Moment::new(NAME_ROOM + n).is_some_and(|mut m| {
                        m[NAME_ROOM..NAME_ROOM + n].copy_from_slice(&top[..n]);
                        put_after_name(shell, orig.as_str(), &mut m, n)
                    })
                };
                println!(
                    "{} {} {} {}",
                    tr("Pero:", "Quill:"),
                    r.lost,
                    tr(
                        "stvari (fusnote, komentari, okviri, crteži) Pero ne čuva u tekstu;",
                        "things (notes, comments, frames, drawings) Quill does not keep in the text;"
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
fn put_after_name(shell: &Shell, file: &str, buf: &mut [u8], n: usize) -> bool {
    let Some((v, path)) = shell.resolve(file) else {
        println!("{}: {}", file, tr("nema takvog diska.", "no such volume.").as_str());
        return false;
    };
    if path.len() > NAME_ROOM || NAME_ROOM + n > buf.len() {
        return false;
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

/// The pictures of `file` as its text names them: `<name>.files` beside
/// it, or in RAM: when nothing can be written there (a disc, a stick that
/// is only read).
fn pictures_dir(shell: &Shell, file: &str) -> crate::Txt {
    let mut t = crate::Txt::new();
    let own = shell.resolve(file).is_some_and(|(v, _)| crate::writable(crate::VOLUMES[v].1));
    if !own {
        t.push("RAM:");
    }
    let name = &file[crate::quillcmd::folder(file).len()..];
    let base = name.rsplit_once('.').map_or(name, |x| x.0);
    // The text's way of naming a picture ends at a space.
    for part in base.split_inclusive([' ', '(', ')']) {
        t.push(part.trim_end_matches([' ', '(', ')']));
        t.push(if part.ends_with([' ', '(', ')']) { "_" } else { "" });
    }
    t.push(".files");
    t
}

/// Every picture of the document as a file in `dir`, unless it is there.
fn put_pictures(shell: &Shell, data: &[u8], dir: &str, room: &mut [u8]) {
    let mut name = [0u8; 64];
    for k in 0..200 {
        let Some(r) = neo_office::picture_file(data, k, &mut name, &mut room[NAME_ROOM..]) else { return };
        let Ok((len, n)) = r else { continue };
        let Ok(own) = core::str::from_utf8(&name[..len]) else { continue };
        let mut path = crate::Txt::new();
        path.push(dir);
        path.push("/");
        path.push(own);
        let there = shell.open(path.as_str()).map(|h| crate::close_after(h, neo_rt::file_size(h).unwrap_or(0)));
        if there != Some(n as u64) && !put_after_name(shell, path.as_str(), room, n) {
            return;
        }
    }
}

/// The pictures beside a document, for the one being written.
struct Beside<'a> {
    shell: &'a Shell,
    folder: &'a str,
}

impl neo_office::common::Files for Beside<'_> {
    fn size(&self, file: &str) -> Option<(u32, u32)> {
        let path = crate::quillfont::beside(self.folder, file);
        quillpics::size(self.shell, path.as_str()).map(|(w, h)| (w as u32, h as u32))
    }
    fn load(&self, file: &str, out: &mut [u8]) -> Option<usize> {
        let path = crate::quillfont::beside(self.folder, file);
        let n = self.shell.read_all(path.as_str(), out)?;
        // A buffer just filled may have cut it short.
        (n > 0 && n < out.len()).then_some(n)
    }
}

/// Writes Markdown `md` as `file`, DOCX or ODT by its name. True when it
/// was written.
pub fn write_md(shell: &Shell, file: &str, md: &[u8]) -> bool {
    write_from(shell, file, md, crate::quillcmd::folder(file))
}

/// The same for a text that came from another folder, with its pictures.
pub fn write_from(shell: &Shell, file: &str, md: &[u8], folder: &str) -> bool {
    let Some(k) = kind(file) else { return false };
    let done = || -> Option<bool> {
        // The styles set in Prefs go with a document that has none of its
        // own, so Word shows it as Quill does.
        let mut own = Moment::new(md.len() + (16 << 10))?;
        own.get_mut(..md.len())?.copy_from_slice(md);
        let mut n = md.len();
        let set = crate::quillstyle::usual();
        if set > 0 && !core::str::from_utf8(md).ok()?.contains("style.") {
            let mut t = neo_page::edit::Text { b: &mut own, n, at: 0, kind: neo_page::Kind::Md };
            crate::quillstyle::write_set(&mut t, set);
            n = t.n;
        }
        let text = core::str::from_utf8(&own[..n]).ok()?;
        let mut scratch = room((8 << 20).max(n * 12))?;
        let mut out = room(USUAL)?;
        let (date, time) = neo_zip::dos_time(neo_rt::clock());
        let files = Beside { shell, folder };
        let mut r = neo_office::from_markdown_with(k, text, &files, &mut scratch, &mut out[NAME_ROOM..], date, time);
        if r.is_err() {
            // Many pictures: once more with all the room there is.
            drop(out);
            out = room(WHOLE)?;
            r = neo_office::from_markdown_with(k, text, &files, &mut scratch, &mut out[NAME_ROOM..], date, time);
        }
        Some(match r {
            Ok(n) => put_after_name(shell, file, &mut out, n),
            Err(e) => {
                println!("{}: {}", file, why(e).as_str());
                false
            }
        })
    };
    done().unwrap_or_else(|| {
        println!("{}: {}", file, tr("nema dovoljno memorije.", "not enough memory.").as_str());
        false
    })
}
