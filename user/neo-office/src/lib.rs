//! neo-office.library: Quill's own DOCX and ODT (step 766, the Quill half,
//! in 1.0 since 23 December 2026; docs/QUILL-DOCX-ODT.md).
//!
//! Quill keeps its documents as Markdown. This library reads a DOCX or
//! an ODT into that Markdown and writes Markdown back as DOCX or ODT,
//! in Rust, with no LibreOffice inside and no allocation: the caller gives
//! the buffers. What it cannot keep (pictures, notes, comments, text
//! boxes) it counts, so Quill can say so and keep the original aside;
//! the full office over LibreOffice is step 1026, *Convert to…* 1338.
//!
//! Inspired by: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc's
//! docx and odt readers (John MacFarlane, 2006), Amiga datatypes (1992),
//! Final Writer and Wordworth's Word filters (Amiga, 1990s).

#![cfg_attr(not(test), no_std)]

pub mod docx;
pub mod md;
pub mod odt;
pub mod xml;

pub const NAME: &str = "neo-office.library";
pub const VERSION: &str = "0.1";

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
    match sniff(data) {
        Some(Kind::Docx) => docx::read(data, scratch, out),
        Some(Kind::Odt) => odt::read(data, scratch, out),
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
    match kind {
        Kind::Docx => docx::write(md, scratch, out, date, time),
        Kind::Odt => odt::write(md, scratch, out, date, time),
    }
}

#[cfg(test)]
mod tests;
