//! neo-office.library: Quill's own DOCX and ODT (step 766, the Quill half,
//! in 1.0 since 23 December 2026; docs/QUILL-DOCX-ODT.md).
//!
//! Quill keeps its documents as Markdown. This library reads a DOCX or
//! an ODT into that Markdown and writes Markdown back as DOCX or ODT,
//! in Rust, with no LibreOffice inside and no allocation: the caller gives
//! the buffers. Fonts, colours, paragraphs, tables, pictures and the
//! paper are kept (step 1600). What it cannot keep (notes, comments, text
//! boxes) it counts, so Quill can say so and keep the original aside;
//! the full office over LibreOffice is step 1026, *Convert to…* 1338.
//!
//! Inspired by: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc's
//! docx and odt readers (John MacFarlane, 2006), Amiga datatypes (1992),
//! Final Writer and Wordworth's Word filters (Amiga, 1990s).

#![cfg_attr(not(test), no_std)]

pub mod common;
pub mod docx;
pub mod filter;
pub mod mdout;
pub mod odt;
pub mod old;
pub mod rtf;
pub mod xml;

pub const NAME: &str = "neo-office.library";
pub const VERSION: &str = "0.2";

/// Why a document could not be read or written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The ZIP container (`neo-zip.library`) said no.
    Zip(neo_zip::Error),
    /// A ZIP, but no `word/document.xml`.
    NotDocx,
    /// A ZIP, but no `content.xml`.
    NotOdt,
    /// The text or the file does not fit the buffers.
    TooBig,
    /// Not of the kind its filter reads.
    NotMine,
    Damaged,
}

/// What reading gave: Markdown bytes, and how many things were left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Read {
    pub n: usize,
    pub lost: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Docx,
    Odt,
}

impl Kind {
    pub fn ext(self) -> &'static str {
        match self {
            Kind::Docx => "docx",
            Kind::Odt => "odt",
        }
    }
}

/// The kind from a file name (`.docx`, `.odt`, case does not matter).
pub fn kind_of(name: &str) -> Option<Kind> {
    let ext = name.rsplit_once('.')?.1;
    if ext.eq_ignore_ascii_case("docx") {
        Some(Kind::Docx)
    } else if ext.eq_ignore_ascii_case("odt") {
        Some(Kind::Odt)
    } else {
        None
    }
}

/// The kind from the bytes: an ODT names its mimetype first, a DOCX has
/// `word/document.xml`.
pub fn sniff(data: &[u8]) -> Option<Kind> {
    let zip = neo_zip::Archive::open(data).ok()?;
    if zip.find("word/document.xml").is_some() {
        return Some(Kind::Docx);
    }
    if zip.find("content.xml").is_some() {
        return Some(Kind::Odt);
    }
    None
}

/// Reads a DOCX or ODT into Markdown in `out`. `scratch` holds the
/// unpacked XML (a few times the file's size is plenty).
pub fn to_markdown(data: &[u8], scratch: &mut [u8], out: &mut [u8]) -> Result<Read, Error> {
    to_markdown_with(data, "", scratch, out)
}

/// The same, with the pictures named `<dir>/image1.png`; `picture_file`
/// then gives them one by one.
pub fn to_markdown_with(data: &[u8], dir: &str, scratch: &mut [u8], out: &mut [u8]) -> Result<Read, Error> {
    match sniff(data) {
        Some(Kind::Docx) => docx::read(data, dir, scratch, out),
        Some(Kind::Odt) => odt::read(data, dir, scratch, out),
        None => match neo_zip::Archive::open(data) {
            Err(e) => Err(Error::Zip(e)),
            Ok(_) => Err(Error::NotDocx),
        },
    }
}

/// Writes Markdown as `kind` into `out`; returns the file's length.
/// `date` and `time` are MS-DOS form (`neo_zip::dos_time`).
pub fn from_markdown(
    kind: Kind,
    md: &str,
    scratch: &mut [u8],
    out: &mut [u8],
    date: u16,
    time: u16,
) -> Result<usize, Error> {
    from_markdown_with(kind, md, &common::NoFiles, scratch, out, date, time)
}

/// The same, with the pictures `files` has.
pub fn from_markdown_with(
    kind: Kind,
    md: &str,
    files: &dyn common::Files,
    scratch: &mut [u8],
    out: &mut [u8],
    date: u16,
    time: u16,
) -> Result<usize, Error> {
    match kind {
        Kind::Docx => docx::write(md, files, scratch, out, date, time),
        Kind::Odt => odt::write(md, files, scratch, out, date, time),
    }
}

/// The `k`-th picture in the file: its name (as the Markdown says it,
/// without the directory) and its bytes into `out`.
pub fn picture_file<'a>(
    data: &'a [u8],
    k: usize,
    name: &mut [u8; 64],
    out: &mut [u8],
) -> Option<Result<(usize, usize), Error>> {
    let zip = neo_zip::Archive::open(data).ok()?;
    let e = zip
        .entries()
        .filter(|e| e.name.starts_with(b"word/media/") || e.name.starts_with(b"Pictures/"))
        .filter(|e| !e.is_dir())
        .nth(k)?;
    let file = e.name.rsplit(|c| *c == b'/').next().unwrap_or(b"");
    let n = file.len().min(name.len());
    name[..n].copy_from_slice(&file[..n]);
    Some(zip.unpack(&e, out).map(|m| (n, m)).map_err(Error::Zip))
}

#[cfg(test)]
mod filter_tests;
#[cfg(test)]
mod tests;
