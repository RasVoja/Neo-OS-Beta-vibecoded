//! IPP for driverless printers (steps 721 and 751, first part): the
//! requests Neo sends over IPP over USB (USB class 7/1/4) or the network,
//! and the answers it reads: Get-Printer-Attributes (state, toner levels,
//! paper, what the printer takes) and Print-Job with a PWG raster page
//! (`pwg.rs`). HP LaserJet MFP M139-M142, the owner's printer, takes only
//! this (no PCL), so it goes first.
//!
//! Inspired by: IPP/1.1 (IETF RFC 8010/8011, 1999), IPP Everywhere (PWG,
//! 2013), AirPrint (Apple, 2010), ipptool of CUPS (2007).

use crate::Out;

pub const GET_PRINTER_ATTRIBUTES: u16 = 0x000B;
pub const PRINT_JOB: u16 = 0x0002;

// Value tags.
const OPERATION: u8 = 0x01;
const JOB: u8 = 0x02;
const END: u8 = 0x03;
const PRINTER: u8 = 0x04;
const INTEGER: u8 = 0x21;
const ENUM: u8 = 0x23;
const KEYWORD: u8 = 0x44;
const URI: u8 = 0x45;
const CHARSET: u8 = 0x47;
const LANGUAGE: u8 = 0x48;
const MIME: u8 = 0x49;
const NAME: u8 = 0x42;
const TEXT: u8 = 0x41;

fn attr(out: &mut Out, tag: u8, name: &str, value: &[u8]) {
    out.put(&[tag]);
    out.put(&(name.len() as u16).to_be_bytes());
    out.put(name.as_bytes());
    out.put(&(value.len() as u16).to_be_bytes());
    out.put(value);
}

fn head(out: &mut Out, op: u16, id: u32, uri: &str) {
    out.put(&[2, 0]); // IPP 2.0
    out.put(&op.to_be_bytes());
    out.put(&id.to_be_bytes());
    out.put(&[OPERATION]);
    attr(out, CHARSET, "attributes-charset", b"utf-8");
    attr(out, LANGUAGE, "attributes-natural-language", b"sr-latn");
    attr(out, URI, "printer-uri", uri.as_bytes());
    attr(out, NAME, "requesting-user-name", b"neo");
}

/// Get-Printer-Attributes for what the status and the print panel need.
pub fn get_printer_attributes(out: &mut Out, id: u32, uri: &str) {
    head(out, GET_PRINTER_ATTRIBUTES, id, uri);
    for (k, w) in [
        "printer-state",
        "printer-state-reasons",
        "marker-names",
        "marker-levels",
        "media-ready",
        "document-format-supported",
        "sides-supported",
        "printer-make-and-model",
    ]
    .iter()
    .enumerate()
    {
        if k == 0 {
            attr(out, KEYWORD, "requested-attributes", w.as_bytes());
        } else {
            // Further values of the same attribute have an empty name.
            attr(out, KEYWORD, "", w.as_bytes());
        }
    }
    out.put(&[END]);
}

/// Print-Job header; the document (PWG raster) follows it directly.
pub fn print_job(out: &mut Out, id: u32, uri: &str, job: &str, copies: u32, two_sided: bool) {
    head(out, PRINT_JOB, id, uri);
    attr(out, NAME, "job-name", job.as_bytes());
    attr(out, MIME, "document-format", b"image/pwg-raster");
    out.put(&[JOB]);
    attr(out, INTEGER, "copies", &copies.clamp(1, 999).to_be_bytes());
    attr(out, KEYWORD, "sides", if two_sided { b"two-sided-long-edge" as &[u8] } else { b"one-sided" });
    attr(out, KEYWORD, "print-color-mode", b"monochrome");
    out.put(&[END]);
}

/// What a printer's answer says, the parts Neo shows.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// IPP status code (0 = successful-ok).
    pub code: u16,
    /// 3 idle, 4 processing, 5 stopped.
    pub state: u8,
    /// Toner (first marker) in percent, if told; -1 unknown.
    pub toner: i32,
    pub toner_low: bool,
    pub paper_out: bool,
    pub jam: bool,
    pub door_open: bool,
    pub pwg_raster: bool,
    pub urf: bool,
    pub pdf: bool,
    pub duplex: bool,
}

/// Reads an IPP answer (the attribute groups only, no document).
pub fn parse(b: &[u8]) -> Option<Status> {
    if b.len() < 9 {
        return None;
    }
    let mut s = Status { code: u16::from_be_bytes([b[2], b[3]]), toner: -1, ..Status::default() };
    let mut i = 8;
    let mut last = [0u8; 40];
    let mut last_len = 0;
    while i < b.len() {
        let tag = b[i];
        i += 1;
        if tag == END {
            break;
        }
        if tag < 0x10 {
            continue; // a group tag
        }
        let nl = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        let name = b.get(i + 2..i + 2 + nl)?;
        i += 2 + nl;
        let vl = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        let v = b.get(i + 2..i + 2 + vl)?;
        i += 2 + vl;
        if nl > 0 {
            last_len = nl.min(last.len());
            last[..last_len].copy_from_slice(&name[..last_len]);
        }
        let name = &last[..last_len];
        let int = || (v.len() == 4).then(|| i32::from_be_bytes([v[0], v[1], v[2], v[3]]));
        match name {
            b"printer-state" if tag == ENUM => s.state = int().unwrap_or(0) as u8,
            b"marker-levels" if tag == INTEGER && s.toner == -1 => s.toner = int().unwrap_or(-1),
            b"printer-state-reasons" => {
                let r = v
                    .strip_suffix(b"-error")
                    .or(v.strip_suffix(b"-warning"))
                    .or(v.strip_suffix(b"-report"))
                    .unwrap_or(v);
                match r {
                    b"toner-low" | b"marker-supply-low" => s.toner_low = true,
                    b"media-empty" | b"media-needed" => s.paper_out = true,
                    b"media-jam" => s.jam = true,
                    b"door-open" | b"cover-open" => s.door_open = true,
                    _ => {}
                }
            }
            b"document-format-supported" => match v {
                b"image/pwg-raster" => s.pwg_raster = true,
                b"image/urf" => s.urf = true,
                b"application/pdf" => s.pdf = true,
                _ => {}
            },
            b"sides-supported" if v.starts_with(b"two-sided") => s.duplex = true,
            _ => {}
        }
        let _ = (PRINTER, TEXT);
    }
    Some(s)
}

/// The PJL status a USB LaserJet gives (`@PJL INFO STATUS`): CODE= and
/// DISPLAY=. Codes after HP's PJL reference: 10001 ready, 10002 not
/// ready, 10006 toner low, 40xxx and 41xxx paper, 42xxx jams, 30xxx
/// door and other attention.
pub fn pjl_status(text: &str) -> Status {
    let mut s = Status { toner: -1, ..Status::default() };
    for l in text.lines() {
        if let Some(c) = l.trim().strip_prefix("CODE=").and_then(|c| c.trim().parse::<u32>().ok()) {
            match c {
                10001 => s.state = 3,
                10006 | 10014 => {
                    s.state = 3;
                    s.toner_low = true
                }
                41000..=41999 | 40000..=40999 => {
                    s.state = 5;
                    s.paper_out = true
                }
                42000..=42999 => {
                    s.state = 5;
                    s.jam = true
                }
                30000..=30999 => {
                    s.state = 5;
                    s.door_open = c == 30016 || c == 30017;
                }
                _ => s.state = 4,
            }
        }
    }
    s
}

/// The request that asks a USB LaserJet for its status.
pub const PJL_INFO_STATUS: &[u8] = b"\x1B%-12345X@PJL INFO STATUS\r\n\x1B%-12345X";
