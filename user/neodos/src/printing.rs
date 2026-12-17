//! Printing (steps 708 to 710, first part; docs/ROADMAP-1.0.md, HP
//! LaserJet printing), with neo-print.library (alias printer.device):
//!
//! - `PRINTERS`: the USB printers Fortress found (class 07) with their
//!   IEEE 1284 Device ID, the model from the LaserJet table and what it
//!   takes (PCL, PCL XL, host-based with HP's firmware, driverless).
//!   `PRINTERS ID "<Device ID>"` tries the table on any ID.
//! - `PRINT <file> TO <file.pcl>` (SR `STAMPAJ`, `U`): a text file as a
//!   PCL 5e job with a PJL header; options `DUPLEX`, `SHORT`, `COPIES n`,
//!   `ECONO`, `600`, `LETTER`, `A5`. `PRINT TEST TO <file>` is the Serbian
//!   test page (710; `EN` for the English one).
//! - The text is drawn in Neo's font, so č, ć, đ and Cyrillic print right
//!   on any PCL LaserJet. Sending the job straight to a USB printer (bulk
//!   OUT), network printers (241) and the print panel (711) come next.
//!
//! Inspired by: HP PCL (1984) and PJL, IEEE 1284 (1994), Amiga
//! printer.device and Preferences › Printer (1985), CUPS (1999).

use crate::{tr, Shell, VOLUMES};
use neo_print::{models, DeviceId, Duplex, Options, Out, Page, Paper};
use neo_rt::println;

fn block(slot: usize, bytes: usize) -> Option<&'static mut [u8]> {
    static mut AT: [(usize, usize); 2] = [(0, 0); 2];
    let at = unsafe { &mut (*core::ptr::addr_of_mut!(AT))[slot] };
    if at.1 < bytes {
        if at.0 != 0 {
            let _ = neo_rt::unmap(at.0 as *const u8);
        }
        let pages = bytes.div_ceil(4096) as u64;
        let p = neo_rt::share(pages).and_then(neo_rt::map_device).ok()? as usize;
        *at = (p, pages as usize * 4096);
    }
    Some(unsafe { core::slice::from_raw_parts_mut(at.0 as *mut u8, at.1) })
}

fn takes_words(t: models::Takes) -> (&'static str, &'static str) {
    match t {
        models::Takes::Pcl => {
            ("PCL 5e i PCL 6 sa PJL: Neo štampa sam (709)", "PCL 5e and PCL 6 with PJL: Neo prints by itself (709)")
        }
        models::Takes::PclXl => ("samo PCL 6 (PCL XL): dolazi u 709", "PCL 6 (PCL XL) only: comes in 709"),
        models::Takes::HostBased => (
            "štampač na računaru (GDI): treba HP-ov fajl firmvera, Neo ga ne isporučuje (DEVS:printers/firmware/)",
            "host-based (GDI): needs HP's firmware file, which Neo does not ship (DEVS:printers/firmware/)",
        ),
        models::Takes::Driverless => (
            "bez drajvera (PWG raster, URF, PCLm): IPP Everywhere, korak 241",
            "driverless (PWG raster, URF, PCLm): IPP Everywhere, step 241",
        ),
    }
}

fn describe(id: &DeviceId) {
    let t = models::takes(id);
    let (sr, en) = takes_words(t);
    println!(
        "  {} {}",
        if id.maker.is_empty() { "?" } else { id.maker },
        if id.model.is_empty() { "?" } else { id.model }
    );
    if !id.langs.is_empty() {
        println!("    {} {}", tr("Jezici:", "Languages:"), id.langs);
    }
    match models::find(id.model) {
        Some(m) => println!(
            "    {} {}; {}: {}; {}: {}",
            tr("U tabeli LaserJet-a:", "In the LaserJet table:"),
            m.name,
            tr("dvostrano", "duplex"),
            if m.duplex { tr("da", "yes") } else { tr("ručno (okreni strane)", "by hand (turn the pages)") },
            tr("skener", "scanner"),
            if m.scanner { tr("da", "yes") } else { tr("ne", "no") }
        ),
        None => println!(
            "    {}",
            tr("Nije u tabeli: koristi se ono što ID kaže.", "Not in the table: what its ID says is used.")
        ),
    }
    println!("    {} {}", tr("Prima:", "Takes:"), tr(sr, en));
}

/// PRINTERS [ID "<Device ID>"].
pub fn printers(arg: &str) {
    let arg = arg.trim();
    if let Some(rest) = arg.strip_prefix("id ").or_else(|| arg.strip_prefix("ID ")).or_else(|| arg.strip_prefix("Id "))
    {
        let id = DeviceId::parse(rest.trim().trim_matches('"'));
        println!("{}", tr("Device ID:", "Device ID:"));
        describe(&id);
        return;
    }
    let mut buf = [0u8; 4096];
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_PRINTERS, &mut buf).unwrap_or(0);
    let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
    let mut count = 0;
    println!("{}", tr("Štampači (Podešavanja › Štampači):", "Printers (Settings › Printers):"));
    for line in text.lines().filter(|l| !l.is_empty()) {
        let mut f = line.splitn(4, '|');
        let (path, ids, proto, id) =
            (f.next().unwrap_or(""), f.next().unwrap_or(""), f.next().unwrap_or(""), f.next().unwrap_or(""));
        count += 1;
        let how = match proto {
            "1" => tr("jednosmerni", "one-way"),
            "2" => tr("dvosmerni", "bidirectional"),
            "4" => tr("IPP preko USB-a", "IPP over USB"),
            _ => tr("USB štampač", "USB printer"),
        };
        println!("{}. USB {} [{}], {}", count, path, ids, how);
        describe(&DeviceId::parse(id));
    }
    if count == 0 {
        println!(
            "  {}",
            tr(
                "Nema USB štampača. Mrežni (IPP Everywhere) dolaze u koraku 241; PRINT <fajl> U <fajl.pcl> pravi posao za svaki PCL LaserJet.",
                "No USB printer found. Network printers (IPP Everywhere) come in step 241; PRINT <file> TO <file.pcl> makes the job for any PCL LaserJet."
            )
        );
    }
}

/// PRINT <file>|TEST TO <file.pcl> [options].
pub fn print(shell: &Shell, arg: &str) {
    let usage = || {
        println!(
            "PRINT <{}>|TEST TO <{}.pcl> [DUPLEX|SHORT] [COPIES n] [ECONO] [600] [LETTER|A5] [EN]",
            tr("fajl", "file"),
            tr("fajl", "file")
        )
    };
    let mut words = arg.split_whitespace();
    let Some(what) = words.next() else { return usage() };
    let mut to = None;
    let mut o = Options::default();
    let mut english = crate::dos_lang() != 2 && crate::dos_lang() != 3;
    while let Some(w) = words.next() {
        let is = |a: &str, b: &str| w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b);
        if is("to", "u") {
            to = words.next();
        } else if is("duplex", "dvostrano") {
            o.duplex = Duplex::LongEdge;
        } else if is("short", "kraca") {
            o.duplex = Duplex::ShortEdge;
        } else if is("copies", "kopija") {
            o.copies = words.next().and_then(|n| n.parse().ok()).unwrap_or(1);
        } else if is("econo", "stedi") {
            o.econo = true;
        } else if w == "600" {
            o.dpi = 600;
        } else if is("letter", "letter") {
            o.paper = Paper::Letter;
        } else if is("a5", "a5") {
            o.paper = Paper::A5;
        } else if is("en", "en") {
            english = true;
        } else if is("sr", "sr") {
            english = false;
        } else {
            return usage();
        }
    }
    let Some(to) = to else {
        println!(
            "{}",
            tr(
                "PRINT za sada piše posao u fajl (PRINT <fajl> U <fajl.pcl>); slanje pravo na USB štampač dolazi u sledećem delu koraka 708.",
                "PRINT writes the job to a file for now (PRINT <file> TO <file.pcl>); sending it straight to a USB printer comes in the next part of step 708."
            )
        );
        return;
    };
    let test = what.eq_ignore_ascii_case("test") || what.eq_ignore_ascii_case("proba");
    o.job = if test { "Neo test" } else { what };
    // The text: up to 64 KiB.
    static mut TEXT: [u8; 64 * 1024] = [0; 64 * 1024];
    let text_buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let text: &str = if test {
        ""
    } else {
        let Some(n) = shell.read_all(what, text_buf) else {
            crate::no_file(what);
            return;
        };
        match core::str::from_utf8(&text_buf[..n]) {
            Ok(t) => t,
            Err(_) => {
                println!(
                    "PRINT: {} {}",
                    what,
                    tr(
                        "nije tekst u UTF-8 (CHARSETCONVERT ga pretvara).",
                        "is not UTF-8 text (CHARSETCONVERT converts it)."
                    )
                );
                return;
            }
        }
    };
    let (w, h) = o.paper.dots(o.dpi);
    let (Some(page_mem), Some(out_mem)) = (block(0, Page::bytes_for(w, h)), block(1, 8 << 20)) else {
        println!("PRINT: {}", tr("nema memorije.", "no memory."));
        return;
    };
    let Some((v, path)) = shell.resolve(to) else {
        println!("{}: {}", to, tr("nema takvog diska.", "no such volume."));
        return;
    };
    let name_len = path.len().min(100);
    out_mem[..name_len].copy_from_slice(&path.as_bytes()[..name_len]);
    let (head, body) = out_mem.split_at_mut(name_len);
    let _ = head;
    let mut out = Out::new(body);
    neo_print::pjl_begin(&o, &mut out);
    let mut pages = 0;
    let mut missing = 0;
    if test {
        let Some(mut page) = Page::new(page_mem, w, h) else { return };
        neo_print::test_page(&mut page, o.dpi, english);
        neo_print::pcl_page(&page, o.dpi, &mut out);
        pages = 1;
    } else {
        // Lines of text, wrapped at the page's width; 1/6 inch apart.
        let s = o.dpi / 100;
        let (cols, rows) = ((w - 40 * s) / (8 * s), (h - 40 * s) / (18 * s));
        let mut lines = text.lines().flat_map(|l| Wrap { rest: l, cols, first: true });
        loop {
            let Some(mut page) = Page::new(page_mem, w, h) else { return };
            let mut any = false;
            for r in 0..rows {
                let Some(line) = lines.next() else { break };
                any = true;
                missing += Page::missing(line);
                page.text(20 * s, 20 * s + r * 18 * s, line, s);
            }
            if !any && pages > 0 {
                break;
            }
            neo_print::pcl_page(&page, o.dpi, &mut out);
            pages += 1;
            if !any || out.full {
                break;
            }
        }
    }
    neo_print::pjl_end(&o, &mut out);
    if out.full {
        println!(
            "PRINT: {}",
            tr("posao je veći od 8 MiB (za sada najviše).", "the job is larger than 8 MiB (the most for now).")
        );
        return;
    }
    let len = out.len;
    match neo_rt::put(VOLUMES[v].1, &out_mem[..name_len + len], name_len) {
        Ok(_) => {
            println!(
                "PRINT: {} {} {} ({}, {}, {} dpi, {}, {} {}{}{}) {} {} ({} {}).",
                pages,
                tr("strana", "pages"),
                if test { tr("probne strane", "of the test page") } else { tr("teksta", "of text") },
                o.paper.name(),
                if o.duplex == Duplex::Off { tr("jednostrano", "one side") } else { tr("dvostrano", "both sides") },
                o.dpi,
                if o.econo { "EconoMode" } else { "toner normal" },
                o.copies,
                tr("kop.", "cop."),
                "",
                "",
                tr("upisano u", "written to"),
                to,
                len,
                tr("bajtova PCL", "bytes of PCL")
            );
            if missing > 0 {
                println!(
                    "  {} {}",
                    missing,
                    tr(
                        "znakova nema u fontu: štampaju se kao kućice.",
                        "characters are not in the font: they print as boxes."
                    )
                );
            }
        }
        Err(e) => Shell::say_write_error(path, e),
    }
}

/// Splits a line at `cols` characters, at a space when there is one.
struct Wrap<'a> {
    rest: &'a str,
    cols: usize,
    first: bool,
}

impl<'a> Iterator for Wrap<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        if self.rest.is_empty() {
            if self.first {
                self.first = false;
                return Some("");
            }
            return None;
        }
        self.first = false;
        let cut = self.rest.char_indices().nth(self.cols).map(|(i, _)| i);
        let Some(cut) = cut else {
            let all = self.rest;
            self.rest = "";
            return Some(all);
        };
        let at = self.rest[..cut].rfind(' ').filter(|&i| i > 0).unwrap_or(cut);
        let (line, rest) = self.rest.split_at(at);
        self.rest = rest.trim_start_matches(' ');
        Some(line)
    }
}
