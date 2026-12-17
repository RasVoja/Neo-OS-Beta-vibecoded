//! PCL XL (PCL 6) output, step 630 first part: the same 1-bit page as
//! `pcl_page`, sent as a PCL XL session for LaserJets whose Device ID says
//! `CMD:...PCLXL` and that print PCL 5e slowly or not at all. Binary
//! stream, little-endian, one gray image per page, sent in bands of
//! `BAND` rows, uncompressed (rows padded to four bytes, as PCL XL wants).
//!
//! Inspired by: HP PCL XL class 2.0 (Hewlett-Packard, 1996) and the
//! pxlmono driver of Ghostscript (Artifex, 1997).

use crate::{Out, Page, Paper};

/// Rows sent by one ReadImage.
pub const BAND: usize = 64;

// Data types.
const UBYTE: u8 = 0xC0;
const UINT16: u8 = 0xC1;
const UINT16_XY: u8 = 0xD1;
const SINT16_XY: u8 = 0xD3;
const ATTR: u8 = 0xF8;
const DATA32: u8 = 0xFA;

// Attributes.
const COLOR_SPACE: u8 = 3;
const MEDIA_SIZE: u8 = 37;
const ORIENTATION: u8 = 40;
const PAGE_COPIES: u8 = 49;
const POINT: u8 = 76;
const DATA_ORG: u8 = 130;
const MEASURE: u8 = 134;
const SOURCE_TYPE: u8 = 136;
const UNITS_PER_MEASURE: u8 = 137;
const ERROR_REPORT: u8 = 143;
const COLOR_MAPPING: u8 = 100;
const COLOR_DEPTH: u8 = 98;
const BLOCK_HEIGHT: u8 = 99;
const COMPRESS_MODE: u8 = 101;
const DESTINATION_SIZE: u8 = 103;
const SOURCE_HEIGHT: u8 = 107;
const SOURCE_WIDTH: u8 = 108;
const START_LINE: u8 = 109;

// Operators.
pub const BEGIN_SESSION: u8 = 0x41;
pub const END_SESSION: u8 = 0x42;
pub const BEGIN_PAGE: u8 = 0x43;
pub const END_PAGE: u8 = 0x44;
pub const OPEN_DATA_SOURCE: u8 = 0x48;
pub const CLOSE_DATA_SOURCE: u8 = 0x49;
pub const SET_COLOR_SPACE: u8 = 0x6A;
pub const SET_CURSOR: u8 = 0x6B;
pub const BEGIN_IMAGE: u8 = 0xB0;
pub const READ_IMAGE: u8 = 0xB1;
pub const END_IMAGE: u8 = 0xB2;

/// The stream header: little-endian binding, class 2.0.
pub const HEADER: &[u8] = b") HP-PCL XL;2;0;Comment Neo Boing Platinum OS\r\n";

fn ubyte(out: &mut Out, v: u8, attr: u8) {
    out.put(&[UBYTE, v, ATTR, attr]);
}
fn uint16(out: &mut Out, v: u16, attr: u8) {
    let b = v.to_le_bytes();
    out.put(&[UINT16, b[0], b[1], ATTR, attr]);
}
fn xy(out: &mut Out, tag: u8, x: u16, y: u16, attr: u8) {
    let (a, b) = (x.to_le_bytes(), y.to_le_bytes());
    out.put(&[tag, a[0], a[1], b[0], b[1], ATTR, attr]);
}

fn media(p: Paper) -> u8 {
    match p {
        Paper::Letter => 0,
        Paper::A4 => 2,
        Paper::A5 => 16,
    }
}

/// Session and data source start; `dpi` is the unit.
pub fn begin(dpi: usize, out: &mut Out) {
    out.put(HEADER);
    ubyte(out, 0, MEASURE); // eInch
    xy(out, UINT16_XY, dpi as u16, dpi as u16, UNITS_PER_MEASURE);
    ubyte(out, 0, ERROR_REPORT); // eNoReporting
    out.put(&[BEGIN_SESSION]);
    ubyte(out, 0, SOURCE_TYPE); // eDefaultDataSource
    ubyte(out, 1, DATA_ORG); // eBinaryLowByteFirst
    out.put(&[OPEN_DATA_SOURCE]);
}

/// One page: the 1-bit page as a gray image at the top left of the
/// printable area, `copies` times.
pub fn page(page: &Page, paper: Paper, copies: u16, out: &mut Out) {
    ubyte(out, 0, ORIENTATION); // ePortraitOrientation
    ubyte(out, media(paper), MEDIA_SIZE);
    out.put(&[BEGIN_PAGE]);
    ubyte(out, 1, COLOR_SPACE); // eGray
    out.put(&[SET_COLOR_SPACE]);
    xy(out, SINT16_XY, 0, 0, POINT);
    out.put(&[SET_CURSOR]);
    let (w, h) = (page.w as u16, page.h as u16);
    ubyte(out, 0, COLOR_MAPPING); // eDirectPixel
    ubyte(out, 0, COLOR_DEPTH); // e1Bit
    uint16(out, w, SOURCE_WIDTH);
    uint16(out, h, SOURCE_HEIGHT);
    xy(out, UINT16_XY, w, h, DESTINATION_SIZE);
    out.put(&[BEGIN_IMAGE]);
    let padded = page.stride.div_ceil(4) * 4;
    let mut y = 0;
    while y < page.h {
        let rows = BAND.min(page.h - y);
        uint16(out, y as u16, START_LINE);
        uint16(out, rows as u16, BLOCK_HEIGHT);
        ubyte(out, 0, COMPRESS_MODE); // eNoCompression
        out.put(&[READ_IMAGE, DATA32]);
        out.put(&((rows * padded) as u32).to_le_bytes());
        let spare = page.stride * 8 - page.w;
        for r in y..y + rows {
            let src = &page.bits[r * page.stride..(r + 1) * page.stride];
            // Gray: 1 is white, so the page's dots (1 = black) are turned
            // over; dots past the width and the padding stay white.
            let mut chunk = [0xFFu8; 256];
            let mut at = 0;
            while at < padded {
                let n = (padded - at).min(chunk.len());
                for (i, d) in chunk[..n].iter_mut().enumerate() {
                    let k = at + i;
                    *d = match src.get(k) {
                        Some(s) if k + 1 == page.stride && spare > 0 => !s | ((1u8 << spare) - 1),
                        Some(s) => !s,
                        None => 0xFF,
                    };
                }
                out.put(&chunk[..n]);
                at += n;
            }
        }
        y += rows;
    }
    out.put(&[END_IMAGE]);
    uint16(out, copies.max(1), PAGE_COPIES);
    out.put(&[END_PAGE]);
}

pub fn end(out: &mut Out) {
    out.put(&[CLOSE_DATA_SOURCE, END_SESSION]);
}
