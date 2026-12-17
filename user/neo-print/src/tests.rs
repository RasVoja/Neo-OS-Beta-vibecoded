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
