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
//!   on any PCL LaserJet. `XL` writes PCL XL (630), `IPP` an IPP
//!   Print-Job with a PWG raster page for driverless printers such as the
//!   HP LaserJet MFP M139-M142 (721, 751). `PRINTSTATUS [<file>]` reads a
//!   printer's answer (IPP or PJL): toner, paper, jams (711).
//!   Sending the job straight to a USB printer (bulk
//!   OUT), network printers (241) and the print panel (711) come next.
//!
//! Inspired by: HP PCL (1984) and PJL, IEEE 1284 (1994), Amiga
//! printer.device and Preferences › Printer (1985), CUPS (1999).

use crate::{tr, Shell, VOLUMES};
use neo_print::{models, DeviceId, Duplex, Options, Out, Page, Paper};
use neo_rt::println;

static mut AT: [(usize, usize); 4] = [(0, 0); 4];
/// Gives a slot's memory back, after something large.
pub(crate) fn let_go(slot: usize) {
    let at = unsafe { &mut (*core::ptr::addr_of_mut!(AT))[slot] };
    if at.0 != 0 {
        let _ = neo_rt::unmap(at.0 as *const u8);
        *at = (0, 0);
    }
}
/// Memory mapped on demand (slots 0 to 3), kept for the next call; FONTS and
/// TREASURY PACK borrow slot 1 (one command runs at a time).
pub(crate) fn block(slot: usize, bytes: usize) -> Option<&'static mut [u8]> {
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
            "PRINT <{}>|TEST TO <{}.pcl> [DUPLEX|SHORT] [COPIES n] [ECONO] [600] [LETTER|A5] [XL|IPP] [EN]",
            tr("fajl", "file"),
            tr("fajl", "file")
        )
    };
    let mut words = arg.split_whitespace();
    let Some(what) = words.next() else { return usage() };
    let mut to = None;
    let mut o = Options::default();
    let mut english = crate::dos_lang() != 2 && crate::dos_lang() != 3;
    // IPP with a PWG raster page (steps 721, 751): for driverless printers
    // such as the HP LaserJet MFP M139-M142.
    let mut ipp = false;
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
        } else if is("ipp", "pwg") {
            ipp = true;
        } else if is("xl", "pclxl") {
            o.xl = true;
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
    let begin = |out: &mut Out| {
        if ipp {
            neo_print::ipp::print_job(out, 1, "ipp://localhost/ipp/print", o.job, o.copies, o.duplex != Duplex::Off);
            neo_print::pwg::begin(out);
        } else {
            neo_print::pjl_begin(&o, out);
        }
    };
    let put_page = |page: &Page, out: &mut Out| {
        if ipp {
            neo_print::pwg::page(page, o.paper, o.dpi, o.duplex != Duplex::Off, out);
        } else {
            neo_print::job_page(&o, page, out);
        }
    };
    begin(&mut out);
    let mut pages = 0;
    let mut missing = 0;
    if test {
        let Some(mut page) = Page::new(page_mem, w, h) else { return };
        neo_print::test_page(&mut page, o.dpi, english);
        put_page(&page, &mut out);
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
            put_page(&page, &mut out);
            pages += 1;
            if !any || out.full {
                break;
            }
        }
    }
    if !ipp {
        neo_print::pjl_end(&o, &mut out);
    }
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
                if ipp {
                    tr("bajtova IPP i PWG rastera", "bytes of IPP and PWG raster")
                } else if o.xl {
                    tr("bajtova PCL XL", "bytes of PCL XL")
                } else {
                    tr("bajtova PCL", "bytes of PCL")
                }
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

/// PRINTSTATUS [<file>] (step 711, first part): what a printer says about
/// itself, from its IPP answer (Get-Printer-Attributes) or its PJL status
/// (`@PJL INFO STATUS`) saved in a file. Asking a USB printer directly
/// comes with sending jobs to it.
pub fn printstatus(shell: &Shell, arg: &str) {
    let file = arg.trim();
    if file.is_empty() {
        println!(
            "{}",
            tr(
                "PRINTSTATUS <fajl>: čita odgovor štampača (IPP ili PJL) sačuvan u fajlu: toner, papir, zaglavljen papir. Pitanje USB štampaču direktno dolazi sa slanjem poslova (korak 708, drugi deo).",
                "PRINTSTATUS <file>: reads a printer's answer (IPP or PJL) saved in a file: toner, paper, jams. Asking a USB printer directly comes with sending jobs (step 708, second part)."
            )
        );
        return;
    }
    let mut buf = [0u8; 8192];
    let Some(n) = shell.read_all(file, &mut buf) else {
        crate::no_file(file);
        return;
    };
    let b = &buf[..n];
    let (s, how) = if n > 8 && (b[0] == 1 || b[0] == 2) && b[1] <= 2 {
        match neo_print::ipp::parse(b) {
            Some(s) => (s, "IPP"),
            None => {
                println!("PRINTSTATUS: {}", tr("oštećen IPP odgovor.", "a damaged IPP answer."));
                return;
            }
        }
    } else {
        (neo_print::ipp::pjl_status(core::str::from_utf8(b).unwrap_or("")), "PJL")
    };
    let state = match s.state {
        3 => tr("spreman", "ready"),
        4 => tr("radi", "printing"),
        5 => tr("stao, treba ti pažnja", "stopped, needs you"),
        _ => tr("nepoznato", "unknown"),
    };
    println!("{} ({}): {}", tr("Štampač", "Printer"), how, state);
    if s.toner >= 0 {
        println!("  Toner: {} %{}", s.toner, if s.toner_low { tr(", pri kraju", ", low") } else { tr("", "") });
    } else if s.toner_low {
        println!("  Toner: {}", tr("pri kraju", "low"));
    }
    if s.paper_out {
        println!("  {}", tr("Nema papira: dodaj papir u ladicu.", "Out of paper: put paper in the tray."));
    }
    if s.jam {
        println!(
            "  {}",
            tr(
                "Zaglavljen papir: otvori zadnja ili prednja vrata i polako izvuci list.",
                "Paper jam: open the back or front door and pull the sheet out slowly."
            )
        );
    }
    if s.door_open {
        println!("  {}", tr("Vrata su otvorena.", "A door is open."));
    }
    if how == "IPP" {
        println!(
            "  {} {}{}{}{}",
            tr("Prima:", "Takes:"),
            if s.pwg_raster { "PWG raster " } else { "" },
            if s.urf { "URF " } else { "" },
            if s.pdf { "PDF " } else { "" },
            if s.duplex {
                tr("(dvostrano)", "(both sides)")
            } else {
                tr("(jednostrano: okreni listove ručno)", "(one side: turn the pages by hand)")
            }
        );
    }
}

/// SCAN (step 752, first part): eSCL, scanning with no driver.
/// `SCAN CAPS <file.xml>` reads a scanner's ScannerCapabilities (or
/// ScannerStatus); `SCAN JOB TO <file.xml> [COLOR] [PDF] [600] [FEEDER]`
/// writes the ScanSettings Neo sends. The transfer over the network or
/// IPP over USB comes with step 241.
pub fn scan(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let op = w.next().unwrap_or("");
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if is("caps", "mogucnosti") {
        let Some(file) = w.next() else { return println!("SCAN CAPS <file.xml>") };
        let mut buf = [0u8; 16384];
        let Some(n) = shell.read_all(file, &mut buf) else {
            crate::no_file(file);
            return;
        };
        let xml = core::str::from_utf8(&buf[..n]).unwrap_or("");
        if xml.contains("ScannerStatus") {
            let (state, adf) = neo_print::escl::status(xml);
            println!("{} {}", tr("Skener:", "Scanner:"), state);
            if let Some(loaded) = adf {
                println!(
                    "  {}",
                    if loaded {
                        tr("Ulagač ima papir.", "The feeder has paper.")
                    } else {
                        tr("Ulagač je prazan.", "The feeder is empty.")
                    }
                );
            }
            return;
        }
        let c = neo_print::escl::capabilities(xml);
        println!(
            "{} {}, {}-{} dpi, {}{}, {}{}{}, {} x {} mm",
            tr("Skener:", "Scanner:"),
            if c.platen && c.feeder {
                tr("staklo i ulagač", "glass and feeder")
            } else if c.feeder {
                tr("ulagač", "feeder")
            } else {
                tr("staklo", "glass")
            },
            c.min_dpi,
            c.max_dpi,
            if c.gray { tr("sivo ", "grey ") } else { tr("", "") },
            if c.color { tr("u boji", "colour") } else { tr("", "") },
            if c.jpeg { "JPEG " } else { "" },
            if c.pdf { "PDF " } else { "" },
            if c.png { "PNG" } else { "" },
            c.max_w * 254 / 3000,
            c.max_h * 254 / 3000
        );
        return;
    }
    if is("job", "posao") {
        let mut to = None;
        let (mut dpi, mut color, mut feeder, mut pdf) = (300, false, false, false);
        while let Some(x) = w.next() {
            let is = |a: &str, b: &str| x.eq_ignore_ascii_case(a) || x.eq_ignore_ascii_case(b);
            if is("to", "u") {
                to = w.next();
            } else if is("color", "boja") {
                color = true;
            } else if is("pdf", "pdf") {
                pdf = true;
            } else if is("feeder", "ulagac") {
                feeder = true;
            } else if let Ok(d) = x.parse::<u32>() {
                dpi = d;
            }
        }
        let Some(to) = to else { return println!("SCAN JOB TO <file.xml> [COLOR] [PDF] [600] [FEEDER]") };
        let Some((v, path)) = shell.resolve(to) else {
            println!("{}: {}", to, tr("nema takvog diska.", "no such volume."));
            return;
        };
        let mut buf = [0u8; 2048];
        let name_len = path.len().min(100);
        buf[..name_len].copy_from_slice(&path.as_bytes()[..name_len]);
        let (_, body) = buf.split_at_mut(name_len);
        let mut out = Out::new(body);
        neo_print::escl::scan_settings(&mut out, dpi, color, feeder, pdf, (2480, 3508));
        let len = out.len;
        match neo_rt::put(VOLUMES[v].1, &buf[..name_len + len], name_len) {
            Ok(_) => println!(
                "SCAN: {} ({} dpi, {}, {}) {} {}.",
                tr("posao za eSCL skener", "an eSCL scan job"),
                dpi,
                if color { tr("u boji", "colour") } else { tr("sivo", "grey") },
                if pdf { "PDF" } else { "JPEG" },
                tr("upisan u", "written to"),
                to
            ),
            Err(e) => Shell::say_write_error(path, e),
        }
        return;
    }
    println!(
        "{}",
        tr(
            "SCAN CAPS <fajl.xml> | SCAN JOB TO <fajl.xml> [COLOR] [PDF] [600] [FEEDER]: skeniranje bez drajvera (eSCL); prenos preko mreže dolazi sa korakom 241.",
            "SCAN CAPS <file.xml> | SCAN JOB TO <file.xml> [COLOR] [PDF] [600] [FEEDER]: scanning with no driver (eSCL); the transfer over the network comes with step 241."
        )
    );
}

/// COPY PRT: <front.jpg> [<back.jpg>] [IDCARD|TWOUP] [LIGHTER|DARKER]
/// [COPIES n] [TO <file>] (step 753, first part): a photocopy made from
/// scans (JPEG, as the eSCL scanner sends them), one page: the scan fitted
/// to the sheet; TWOUP two scans on one sheet; IDCARD the card's front and
/// back (the top left 86 x 54 mm of each scan) at their real size on one
/// page. LIGHTER and DARKER move the threshold of the ordered dither. The
/// job is written to a file (RAM:copy.pcl unless TO says) until sending
/// to the printer comes. Inspired by: the Xerox 914 (1959), the ID card
/// copy of HP's multifunction printers (2000s).
pub fn copy_job(shell: &Shell, arg: &str) {
    let mut scans: [&str; 2] = ["", ""];
    let mut n = 0;
    let (mut idcard, mut twoup, mut shift) = (false, false, 0i32);
    let mut o = Options { job: "Neo copy", ..Options::default() };
    let mut to = "ram:copy.pcl";
    let mut w = arg.split_whitespace();
    while let Some(x) = w.next() {
        let is = |a: &str, b: &str| x.eq_ignore_ascii_case(a) || x.eq_ignore_ascii_case(b);
        if is("idcard", "licna") {
            idcard = true;
        } else if is("twoup", "dve") {
            twoup = true;
        } else if is("lighter", "svetlije") {
            shift = 40;
        } else if is("darker", "tamnije") {
            shift = -40;
        } else if is("copies", "kopija") {
            o.copies = w.next().and_then(|c| c.parse().ok()).unwrap_or(1);
        } else if is("to", "u") {
            to = w.next().unwrap_or(to);
        } else if n < 2 {
            scans[n] = x;
            n += 1;
        }
    }
    if n == 0 || ((idcard || twoup) && n < 2) {
        println!(
            "{}",
            tr(
                "COPY PRT: <sken.jpg> [<poleđina.jpg>] [IDCARD|TWOUP] [LIGHTER|DARKER] [COPIES n] [TO <fajl>]: fotokopija od skenova (IDCARD i TWOUP traže dva skena).",
                "COPY PRT: <scan.jpg> [<back.jpg>] [IDCARD|TWOUP] [LIGHTER|DARKER] [COPIES n] [TO <file>]: a photocopy from scans (IDCARD and TWOUP need two scans)."
            )
        );
        return;
    }
    let dpi = o.dpi;
    let (pw, ph) = o.paper.dots(dpi);
    let Some(page_mem) = block(0, Page::bytes_for(pw, ph)) else {
        println!("COPY: {}", tr("nema memorije.", "no memory."));
        return;
    };
    let Some(mut page) = Page::new(page_mem, pw, ph) else { return };
    // Where each scan goes: (x, y, w, h) on the page, and the part of the
    // scan used: the whole one, or the card at the top left.
    let card = (dpi * 856 / 254, dpi * 540 / 254);
    let places: [(usize, usize, usize, usize); 2] = if idcard {
        [(pw / 2 - card.0 / 2, ph / 8, card.0, card.1), (pw / 2 - card.0 / 2, ph / 2, card.0, card.1)]
    } else if twoup {
        [(0, 0, pw, ph / 2 - dpi / 20), (0, ph / 2 + dpi / 20, pw, ph / 2 - dpi / 20)]
    } else {
        [(0, 0, pw, ph), (0, 0, 0, 0)]
    };
    let used = if idcard || twoup { 2 } else { 1 };
    let Some(file) = block(3, 4 << 20) else { return };
    for k in 0..used {
        let Some(len) = shell.read_all(scans[k], file) else {
            crate::no_file(scans[k]);
            return;
        };
        let data = &file[..len];
        let head = match neo_jpeg::info(data) {
            Ok(h) => h,
            Err(e) => {
                let (sr, en) = e.words();
                println!("COPY: {}: {}", scans[k], tr(sr, en));
                return;
            }
        };
        let (sw, sh) = (head.width, head.height);
        let (cw, ch) = if idcard { (card.0.min(sw), card.1.min(sh)) } else { (sw, sh) };
        let (px, py, bw, bh) = places[k];
        // Fit, keeping the shape.
        let (dw, dh) = if cw * bh > ch * bw { (bw, ch * bw / cw.max(1)) } else { (cw * bh / ch.max(1), bh) };
        let (dw, dh) = if idcard { (card.0.min(dw.max(cw)), card.1.min(dh.max(ch))) } else { (dw, dh) };
        let Some(grey) = block(2, cw * ch) else { return };
        let Some(band) = block(1, sw * 16 * 4)
            .map(|b| unsafe { core::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut u32, sw * 16) })
        else {
            return;
        };
        let r = neo_jpeg::decode(data, band, |y0, rows, pxs| {
            for r in 0..rows {
                let y = y0 + r;
                if y >= ch {
                    continue;
                }
                for x in 0..cw {
                    let p = pxs[r * sw + x];
                    let l = ((p >> 16 & 0xFF) * 299 + (p >> 8 & 0xFF) * 587 + (p & 0xFF) * 114) / 1000;
                    grey[y * cw + x] = l as u8;
                }
            }
        });
        if let Err(e) = r {
            let (sr, en) = e.words();
            println!("COPY: {}: {}", scans[k], tr(sr, en));
            return;
        }
        // Ordered dither (Bayer 4 x 4), moved by LIGHTER or DARKER.
        const BAYER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        for y in 0..dh {
            for x in 0..dw {
                let g = grey[(y * ch / dh) * cw + x * cw / dw] as i32 + shift;
                if g < BAYER[(y & 3) * 4 + (x & 3)] * 16 + 8 {
                    page.dot(px + x, py + y);
                }
            }
        }
        if idcard {
            page.frame(px, py, dw, dh, 1);
        }
    }
    let Some((v, path)) = shell.resolve(to) else {
        println!("{}: {}", to, tr("nema takvog diska.", "no such volume."));
        return;
    };
    // The band buffer is done with: slot 1 holds the job now.
    let Some(out_mem) = block(1, 8 << 20) else { return };
    let name_len = path.len().min(100);
    out_mem[..name_len].copy_from_slice(&path.as_bytes()[..name_len]);
    let (_, body) = out_mem.split_at_mut(name_len);
    let mut out = Out::new(body);
    neo_print::pjl_begin(&o, &mut out);
    neo_print::job_page(&o, &page, &mut out);
    neo_print::pjl_end(&o, &mut out);
    let len = out.len;
    if out.full {
        println!("COPY: {}", tr("posao je veći od 8 MiB.", "the job is larger than 8 MiB."));
        return;
    }
    match neo_rt::put(VOLUMES[v].1, &out_mem[..name_len + len], name_len) {
        Ok(_) => println!(
            "COPY: {} ({}{}, {} {}) {} {} ({} {}).",
            if idcard {
                tr("lična karta, lice i poleđina na jednoj strani", "ID card, front and back on one page")
            } else if twoup {
                tr("dva skena na jednom listu", "two scans on one sheet")
            } else {
                tr("jedan sken na list", "one scan to a sheet")
            },
            if shift > 0 {
                tr("svetlije, ", "lighter, ")
            } else if shift < 0 {
                tr("tamnije, ", "darker, ")
            } else {
                tr("", "")
            },
            o.paper.name(),
            o.copies,
            tr("kop.", "cop."),
            tr("upisano u", "written to"),
            to,
            len,
            tr("bajtova PCL", "bytes of PCL")
        ),
        Err(e) => Shell::say_write_error(path, e),
    }
}
