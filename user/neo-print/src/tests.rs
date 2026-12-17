//! Host tests: Device IDs, the model table, PackBits both ways, the PCL
//! stream's shape and the Serbian test page.
extern crate std;
use super::*;
use std::string::String;
use std::vec;
use std::vec::Vec;

fn unpack(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let n = data[i] as i8;
        i += 1;
        if n >= 0 {
            out.extend_from_slice(&data[i..i + n as usize + 1]);
            i += n as usize + 1;
        } else if n != -128 {
            for _ in 0..(1 - n as i32) {
                out.push(data[i]);
            }
            i += 1;
        }
    }
    out
}

#[test]
fn device_id() {
    let d = DeviceId::parse("MFG:HP;MDL:LaserJet Pro M404dn;CMD:PCL,PJL,PCLXL,POSTSCRIPT;CLS:PRINTER;");
    assert_eq!(d.maker, "HP");
    assert_eq!(d.model, "LaserJet Pro M404dn");
    assert!(d.speaks("pclxl") && d.speaks("PJL") && !d.speaks("URF"));
    let long = DeviceId::parse("MANUFACTURER:Hewlett-Packard;MODEL:HP LaserJet 1020;COMMAND SET:ZJS;");
    assert_eq!(long.model, "HP LaserJet 1020");
    assert_eq!(models::takes(&long), models::Takes::HostBased);
    assert_eq!(models::takes(&d), models::Takes::Pcl);
    // The longest name wins: "LaserJet Professional P1102" over "P1102".
    assert_eq!(models::find("HP LaserJet Professional P1102w").unwrap().name, "LaserJet Professional P1102");
    let owner = DeviceId::parse("MFG:HP;MDL:HP LaserJet MFP M140w;CMD:PWGRaster,URF,PCLm;");
    assert_eq!(models::takes(&owner), models::Takes::Driverless);
    let unknown = DeviceId::parse("MFG:Brother;MDL:HL-L2350DW;CMD:PJL,PCL,PCLXL;");
    assert_eq!(models::takes(&unknown), models::Takes::Pcl);
}

#[test]
fn packbits_round_trip() {
    let mut rows: Vec<Vec<u8>> = vec![vec![0; 300], vec![0xFF; 7], (0..=255u8).collect(), vec![1, 2, 2, 2, 3, 4, 4]];
    let mut seed = 7u32;
    rows.push(
        (0..1000)
            .map(|_| {
                seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                if seed >> 28 > 10 {
                    0
                } else {
                    (seed >> 16) as u8
                }
            })
            .collect(),
    );
    for r in rows {
        for chunk in r.chunks(512) {
            let mut out = [0u8; 1024];
            let n = packbits(chunk, &mut out);
            assert!(n <= chunk.len() + chunk.len() / 128 + 1);
            assert_eq!(unpack(&out[..n]), chunk);
        }
    }
}

#[test]
fn pcl_stream() {
    let o = Options { job: "Đurđevdan \"test\"", copies: 2, duplex: Duplex::LongEdge, ..Options::default() };
    let (w, h) = o.paper.dots(300);
    let mut buf = vec![0u8; Page::bytes_for(w, h)];
    let mut page = Page::new(&mut buf, w, h).unwrap();
    test_page(&mut page, 300, false);
    let mut stream = vec![0u8; 4 << 20];
    let mut out = Out::new(&mut stream);
    pjl_begin(&o, &mut out);
    pcl_page(&page, 300, &mut out);
    pjl_end(&o, &mut out);
    assert!(!out.full);
    let s = out.bytes();
    assert!(
        s.starts_with(b"\x1B%-12345X@PJL JOB NAME = \"Durdjevdan 'test'\"")
            || s.starts_with(b"\x1B%-12345X@PJL JOB NAME = \"Durdevdan 'test'\"")
    );
    let text = String::from_utf8_lossy(s);
    assert!(text.contains("@PJL SET COPIES = 2\r\n"));
    assert!(text.contains("@PJL SET BINDING = LONGEDGE"));
    assert!(text.contains("\x1B&l26a0o0E"));
    assert!(text.contains("\x1B&l1S"));
    assert!(text.contains("\x1B*t300R"));
    assert!(s.ends_with(b"\x1B%-12345X"));
    // Decode the raster back and compare with the page.
    let start = text.find("\x1B*b2M").unwrap() + 5;
    let mut i = start;
    let mut y = 0;
    let mut mode = 2;
    while i < s.len() && !s[i..].starts_with(b"\x1B*rB") {
        assert_eq!(s[i], 0x1B);
        assert_eq!(&s[i + 1..i + 3], b"*b");
        let mut j = i + 3;
        let mut n = 0usize;
        while s[j].is_ascii_digit() {
            n = n * 10 + (s[j] - b'0') as usize;
            j += 1;
        }
        match s[j] {
            b'M' => {
                mode = n;
                i = j + 1;
                continue;
            }
            b'W' => {}
            c => panic!("unexpected {}", c as char),
        }
        let data = &s[j + 1..j + 1 + n];
        let row = if mode == 2 { unpack(data) } else { data.to_vec() };
        let want = &page.bits[y * page.stride..(y + 1) * page.stride];
        assert_eq!(&row[..], &want[..row.len()], "row {}", y);
        assert!(want[row.len()..].iter().all(|&b| b == 0));
        y += 1;
        i = j + 1 + n;
    }
    assert!(y > 1000, "rows {}", y);
}

#[test]
fn serbian_letters_are_drawn() {
    // Every letter of the test page is in Neo's font: none would print as
    // a box.
    for l in ["Ђурђевдан Шећер Џеп Љубовија Њива", "Đurđevdan Šećer Džep Čačak Ćuprija Žabalj"]
    {
        assert_eq!(Page::missing(l), 0, "{}", l);
    }
    assert_eq!(Page::missing("€"), 1);
    let mut buf = vec![0u8; Page::bytes_for(64, 16)];
    let mut p = Page::new(&mut buf, 64, 16).unwrap();
    p.text(0, 0, "Ђ", 1);
    assert!((0..16).any(|y| (0..8).any(|x| p.get(x, y))));
}

/// Walks a PCL XL stream: header, then tags, attributes and operators;
/// returns the operators in order and the image bytes read.
fn pclxl_walk(s: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let start = s.iter().position(|&b| b == b'\n').unwrap() + 1;
    assert!(s.starts_with(b") HP-PCL XL;2;0;"));
    let (mut ops, mut img) = (Vec::new(), Vec::new());
    let mut i = start;
    while i < s.len() {
        let t = s[i];
        i += 1;
        match t {
            0xC0 => i += 1,
            0xC1 | 0xC3 => i += 2,
            0xC2 => i += 4,
            0xD0 => i += 2,
            0xD1 | 0xD3 => i += 4,
            0xF8 => i += 1,
            0xFA => {
                let n = u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]]) as usize;
                img.extend_from_slice(&s[i + 4..i + 4 + n]);
                i += 4 + n;
            }
            0x41..=0xB2 => ops.push(t),
            _ => panic!("unknown tag {:#x} at {}", t, i - 1),
        }
    }
    (ops, img)
}

#[test]
fn pclxl_stream() {
    let (w, h) = (130, 70);
    let mut buf = vec![0u8; Page::bytes_for(w, h)];
    let mut p = Page::new(&mut buf, w, h).unwrap();
    p.dot(0, 0);
    p.dot(129, 69);
    let mut big = vec![0u8; 100_000];
    let mut out = Out::new(&mut big);
    let o = Options { xl: true, ..Options::default() };
    pjl_begin(&o, &mut out);
    job_page(&o, &p, &mut out);
    pjl_end(&o, &mut out);
    let all = out.bytes();
    let at = all.windows(8).position(|w| w == b") HP-PCL").unwrap();
    let end = all.len() - all.iter().rev().position(|&b| b == 0x42).unwrap();
    assert!(all[..at].ends_with(b"@PJL ENTER LANGUAGE = PCLXL\r\n"));
    let mut out2 = vec![0u8; 0];
    out2.extend_from_slice(&all[at..end]);
    assert!(!out.full);
    let (ops, img) = pclxl_walk(&out2);
    use pclxl::*;
    assert_eq!(
        ops,
        [
            BEGIN_SESSION,
            OPEN_DATA_SOURCE,
            BEGIN_PAGE,
            SET_COLOR_SPACE,
            SET_CURSOR,
            BEGIN_IMAGE,
            READ_IMAGE,
            READ_IMAGE,
            END_IMAGE,
            END_PAGE,
            CLOSE_DATA_SOURCE,
            END_SESSION
        ]
    );
    // 130 dots = 17 bytes, padded to 20; 70 rows in bands of 64 and 6.
    assert_eq!(img.len(), 20 * 70);
    assert_eq!(img[0], 0x7F, "the first dot is black, the rest white");
    assert!(img[1..20].iter().all(|&b| b == 0xFF));
    let last = &img[69 * 20..];
    // Dot 129 is bit 6 of byte 16 (MSB first): black, the spare bits white.
    assert_eq!(last[16], 0xBF);
    assert!(last[17..].iter().all(|&b| b == 0xFF));
}

fn ipp_attr(b: &mut Vec<u8>, tag: u8, name: &str, v: &[u8]) {
    b.push(tag);
    b.extend_from_slice(&(name.len() as u16).to_be_bytes());
    b.extend_from_slice(name.as_bytes());
    b.extend_from_slice(&(v.len() as u16).to_be_bytes());
    b.extend_from_slice(v);
}

#[test]
fn ipp_requests_and_answers() {
    let mut big = vec![0u8; 4096];
    let mut out = Out::new(&mut big);
    ipp::get_printer_attributes(&mut out, 7, "ipp://localhost/ipp/print");
    let r = out.bytes();
    assert_eq!(&r[..8], &[2, 0, 0, 0x0B, 0, 0, 0, 7]);
    assert_eq!(*r.last().unwrap(), 3);
    assert!(r.windows(13).any(|w| w == b"marker-levels"));
    // An answer as an M140 gives it: idle, toner 12 %, low, paper out.
    let mut a = vec![2, 0, 0, 0, 0, 0, 0, 7, 1];
    ipp_attr(&mut a, 0x47, "attributes-charset", b"utf-8");
    a.push(4);
    ipp_attr(&mut a, 0x23, "printer-state", &3i32.to_be_bytes());
    ipp_attr(&mut a, 0x44, "printer-state-reasons", b"toner-low-warning");
    ipp_attr(&mut a, 0x44, "", b"media-empty-error");
    ipp_attr(&mut a, 0x21, "marker-levels", &12i32.to_be_bytes());
    ipp_attr(&mut a, 0x49, "document-format-supported", b"image/urf");
    ipp_attr(&mut a, 0x49, "", b"image/pwg-raster");
    ipp_attr(&mut a, 0x44, "sides-supported", b"one-sided");
    a.push(3);
    let s = ipp::parse(&a).unwrap();
    assert_eq!((s.state, s.toner, s.toner_low, s.paper_out, s.jam), (3, 12, true, true, false));
    assert!(s.pwg_raster && s.urf && !s.pdf && !s.duplex);
    let p = ipp::pjl_status("@PJL INFO STATUS\r\nCODE=42000\r\nDISPLAY=\"Jam\"\r\nONLINE=FALSE\r\n");
    assert!(p.jam && p.state == 5);
    assert_eq!(ipp::pjl_status("CODE=10001").state, 3);
}

/// Unpacks PWG raster rows back into pixels.
fn pwg_rows(data: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut img = Vec::new();
    let mut i = 0;
    while img.len() < w * h {
        let rep = data[i] as usize + 1;
        i += 1;
        let mut row = Vec::new();
        while row.len() < w {
            let c = data[i];
            i += 1;
            if c < 128 {
                for _ in 0..=c {
                    row.push(data[i]);
                }
                i += 1;
            } else {
                let n = 257 - c as usize;
                row.extend_from_slice(&data[i..i + n]);
                i += n;
            }
        }
        assert_eq!(row.len(), w);
        for _ in 0..rep {
            img.extend_from_slice(&row);
        }
    }
    assert_eq!(i, data.len());
    img
}

#[test]
fn pwg_raster_page() {
    let (w, h) = (200, 150);
    let mut buf = vec![0u8; Page::bytes_for(w, h)];
    let mut p = Page::new(&mut buf, w, h).unwrap();
    p.text(4, 4, "Čuvaj Ђ", 2);
    p.dot(199, 149);
    let mut big = vec![0u8; 1 << 20];
    let mut out = Out::new(&mut big);
    pwg::begin(&mut out);
    // 72 dpi: a sheet of 595 x 842 points, margin 12 dots.
    pwg::page(&p, Paper::A4, 72, false, &mut out);
    assert!(!out.full);
    let b = out.bytes();
    assert_eq!(&b[..4], b"RaS2");
    let hd = &b[4..4 + 1796];
    let be = |at: usize| u32::from_be_bytes([hd[at], hd[at + 1], hd[at + 2], hd[at + 3]]) as usize;
    assert_eq!((be(372), be(376), be(400)), (595, 842, 18));
    let img = pwg_rows(&b[4 + 1796..], 595, 842);
    for y in 0..842 {
        for x in 0..595 {
            let want = x >= 12 && y >= 12 && x - 12 < w && y - 12 < h && p.get(x - 12, y - 12);
            assert_eq!(img[y * 595 + x] == 0, want, "pixel {} {}", x, y);
        }
    }
}

#[test]
fn escl_scanner() {
    let caps = r#"<?xml version="1.0"?><scan:ScannerCapabilities xmlns:scan="x" xmlns:pwg="y">
<scan:Platen><scan:PlatenInputCaps><scan:MaxWidth>2550</scan:MaxWidth><scan:MaxHeight>3508</scan:MaxHeight>
<scan:SettingProfiles><scan:SettingProfile><scan:ColorModes><scan:ColorMode>Grayscale8</scan:ColorMode><scan:ColorMode>RGB24</scan:ColorMode></scan:ColorModes>
<scan:DocumentFormats><pwg:DocumentFormat>image/jpeg</pwg:DocumentFormat><pwg:DocumentFormat>application/pdf</pwg:DocumentFormat></scan:DocumentFormats>
<scan:SupportedResolutions><scan:DiscreteResolutions><scan:DiscreteResolution><scan:XResolution>75</scan:XResolution><scan:YResolution>75</scan:YResolution></scan:DiscreteResolution>
<scan:DiscreteResolution><scan:XResolution>600</scan:XResolution></scan:DiscreteResolution><scan:DiscreteResolution><scan:XResolution>300</scan:XResolution></scan:DiscreteResolution></scan:DiscreteResolutions></scan:SupportedResolutions>
</scan:SettingProfile></scan:SettingProfiles></scan:PlatenInputCaps></scan:Platen></scan:ScannerCapabilities>"#;
    let c = escl::capabilities(caps);
    assert!(c.platen && !c.feeder && c.gray && c.color && c.jpeg && c.pdf && !c.png);
    assert_eq!((c.min_dpi, c.max_dpi, c.max_w, c.max_h), (75, 600, 2550, 3508));
    let st = "<scan:ScannerStatus><pwg:Version>2.6</pwg:Version><pwg:State>Idle</pwg:State></scan:ScannerStatus>";
    assert_eq!(escl::status(st), ("Idle", None));
    let mut big = vec![0u8; 4096];
    let mut out = Out::new(&mut big);
    escl::scan_settings(&mut out, 300, false, false, true, (2480, 3508));
    let x = String::from_utf8(out.bytes().to_vec()).unwrap();
    assert!(x.contains("<pwg:Width>2480</pwg:Width>") && x.contains("<scan:ColorMode>Grayscale8</scan:ColorMode>"));
    assert!(x.contains("<pwg:DocumentFormat>application/pdf</pwg:DocumentFormat>"));
    assert_eq!(escl::capabilities(&x).max_dpi, 300, "the job reads back with the same reader");
}
