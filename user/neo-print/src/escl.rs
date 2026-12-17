//! eSCL, scanning without drivers (step 752, first part): what Neo asks a
//! network or IPP-over-USB scanner (HP LaserJet MFP M139-M142 and most
//! scanners since 2014) and what it reads back. The scanner's
//! `ScannerCapabilities` (sizes, resolutions, colour modes, formats) and
//! `ScannerStatus` are read; the `ScanSettings` job is written. The
//! transfer (HTTP over the network or IPP-USB) comes with the network
//! printing of step 241.
//!
//! Inspired by: eSCL / AirScan (Apple and Mopria, 2014), sane-airscan
//! (Alexander Pevzner, Linux, 2020), the Amiga's ScanQuix (1990s).

use crate::Out;

/// Colour modes a scanner offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Caps {
    pub platen: bool,
    pub feeder: bool,
    pub max_dpi: u32,
    pub min_dpi: u32,
    pub gray: bool,
    pub color: bool,
    pub jpeg: bool,
    pub pdf: bool,
    pub png: bool,
    /// Largest width and height in 1/300 inch.
    pub max_w: u32,
    pub max_h: u32,
}

/// The text between `<tag>` (with any namespace prefix) and its end.
fn each<'a>(xml: &'a str, tag: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    let mut rest = xml;
    core::iter::from_fn(move || loop {
        let i = rest.find('<')?;
        rest = &rest[i + 1..];
        let end = rest.find('>')?;
        let name = &rest[..end];
        let local = name.rsplit(':').next().unwrap_or(name);
        if local == tag && !name.starts_with('/') {
            let body = &rest[end + 1..];
            let close = body.find("</")?;
            rest = &body[close..];
            return Some(body[..close].trim());
        }
    })
}

/// Reads `ScannerCapabilities`.
pub fn capabilities(xml: &str) -> Caps {
    let mut c = Caps { min_dpi: u32::MAX, ..Caps::default() };
    c.platen = xml.contains("Platen>");
    c.feeder = xml.contains("Adf>");
    for r in each(xml, "XResolution").filter_map(|v| v.parse::<u32>().ok()) {
        c.max_dpi = c.max_dpi.max(r);
        c.min_dpi = c.min_dpi.min(r);
    }
    if c.min_dpi == u32::MAX {
        c.min_dpi = 0;
    }
    for m in each(xml, "ColorMode") {
        match m {
            "Grayscale8" | "Grayscale16" | "BlackAndWhite1" => c.gray = true,
            "RGB24" | "RGB48" => c.color = true,
            _ => {}
        }
    }
    for f in each(xml, "DocumentFormat").chain(each(xml, "DocumentFormatExt")) {
        match f {
            "image/jpeg" => c.jpeg = true,
            "application/pdf" => c.pdf = true,
            "image/png" => c.png = true,
            _ => {}
        }
    }
    c.max_w = each(xml, "MaxWidth").filter_map(|v| v.parse().ok()).max().unwrap_or(0);
    c.max_h = each(xml, "MaxHeight").filter_map(|v| v.parse().ok()).max().unwrap_or(0);
    c
}

/// `ScannerStatus`: the state (Idle, Processing, Testing, Stopped, Down)
/// and whether the feeder has paper.
pub fn status(xml: &str) -> (&str, Option<bool>) {
    let state = each(xml, "State").next().unwrap_or("?");
    let adf = each(xml, "AdfState").next().map(|s| s == "ScannerAdfLoaded");
    (state, adf)
}

/// One scan job: A4 (or the scanner's largest) at `dpi`, grey or colour,
/// from the glass or the feeder, as JPEG or PDF.
pub fn scan_settings(out: &mut Out, dpi: u32, color: bool, feeder: bool, pdf: bool, (w, h): (u32, u32)) {
    out.put(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<scan:ScanSettings xmlns:scan=\"http://schemas.hp.com/imaging/escl/2011/05/03\" xmlns:pwg=\"http://www.pwg.org/schemas/2010/12/sm\">\n<pwg:Version>2.0</pwg:Version>\n<pwg:ScanRegions><pwg:ScanRegion><pwg:Height>");
    out.num(h as u64);
    out.put(b"</pwg:Height><pwg:ContentRegionUnits>escl:ThreeHundredthsOfInches</pwg:ContentRegionUnits><pwg:Width>");
    out.num(w as u64);
    out.put(b"</pwg:Width><pwg:XOffset>0</pwg:XOffset><pwg:YOffset>0</pwg:YOffset></pwg:ScanRegion></pwg:ScanRegions>\n<pwg:InputSource>");
    out.put(if feeder { b"Feeder" as &[u8] } else { b"Platen" });
    out.put(b"</pwg:InputSource>\n<scan:ColorMode>");
    out.put(if color { b"RGB24" as &[u8] } else { b"Grayscale8" });
    out.put(b"</scan:ColorMode>\n<scan:XResolution>");
    out.num(dpi as u64);
    out.put(b"</scan:XResolution><scan:YResolution>");
    out.num(dpi as u64);
    out.put(b"</scan:YResolution>\n<pwg:DocumentFormat>");
    out.put(if pdf { b"application/pdf" as &[u8] } else { b"image/jpeg" });
    out.put(b"</pwg:DocumentFormat>\n</scan:ScanSettings>\n");
}
