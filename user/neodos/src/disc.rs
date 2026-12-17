//! `DISC` (steps 869 and 870, the parts that need no burner driver):
//! disc images both ways over `neo-disc.library`.
//!
//! - `DISC INFO <image>`: the format (ISO, BIN/IMG/MDF raw, NRG, UDF),
//!   the volume's name, the size, and what the disc is: data, DVD-Video
//!   with its titles and chapters, Blu-ray, VCD, AVCHD (step 870).
//! - `DISC LIST <image> [folder]`: the files inside, with real names
//!   (Joliet).
//! - `DISC CHECK <image> [sum]`: SHA-256 of an image of any size, against
//!   a sum typed or a `<image>.sha256` file beside it.
//! - `DISC IMAGE <folder/> TO <file.iso> [LABEL=<name>]`: a folder as an
//!   ISO 9660 + Joliet image (4 MiB for now, the biggest file Neo's disk
//!   writes in one go).
//! - `DISC CONVERT <in> TO <out.iso>`: BIN (with or without its CUE), IMG,
//!   MDF and NRG to a plain ISO (same limit).
//! - `DISC BURN`, `DISC ERASE`, `DISC PLAY`: say honestly what they wait
//!   for. Neo ships no CSS or AACS keys and breaks no protection.
//!
//! Inspired by: Toast (Astarte and Roxio, Mac, 1990s), mkisofs and
//! isoinfo (cdrtools, 1990s), Daemon Tools (Windows, 2000), lsdvd (2003),
//! the CD32's and CDTV's disc info screens (Commodore, 1991 and 1993).

use crate::{say_long, tr, Shell, VOLUMES};
use neo_disc::image::{self, Content, Kind, Layout, Source, Volume};
use neo_disc::iso::{Builder, SECTOR};
use neo_disc::sha256::{hex, Sha256};
use neo_rt::{print, println, Handle};

/// The biggest file the disk takes in one write, less room for the name.
const ROOM: usize = 4 * 1024 * 1024;
static mut OUT: [u8; ROOM + 200] = [0; ROOM + 200];

/// The same 4 MiB for ZIP (step 772): one big buffer for both, since
/// only one command runs at a time.
pub fn big() -> &'static mut [u8; ROOM + 200] {
    unsafe { &mut *core::ptr::addr_of_mut!(OUT) }
}

struct FileSrc {
    h: Handle,
    size: u64,
}

impl Source for FileSrc {
    fn read_at(&mut self, at: u64, buf: &mut [u8]) -> usize {
        let mut got = 0;
        while got < buf.len() {
            match neo_rt::read(self.h, &mut buf[got..], at + got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        got
    }
    fn size(&self) -> u64 {
        self.size
    }
}

fn open(shell: &Shell, name: &str) -> Option<FileSrc> {
    let h = shell.open(name)?;
    let size = neo_rt::file_size(h).unwrap_or(0);
    Some(FileSrc { h, size })
}

fn close(f: FileSrc) {
    let _ = neo_rt::close(f.h);
}

fn usage() {
    say_long("DISC INFO <slika> | LIST <slika> [fascikla] | CHECK <slika> [zbir] | IMAGE <fascikla/> TO <fajl.iso> [LABEL=ime] | CONVERT <slika> TO <fajl.iso> | BURN | ERASE | PLAY", "DISC INFO <image> | LIST <image> [folder] | CHECK <image> [sum] | IMAGE <folder/> TO <file.iso> [LABEL=name] | CONVERT <image> TO <file.iso> | BURN | ERASE | PLAY");
}

pub fn command(shell: &mut Shell, arg: &str) {
    let mut words = arg.split_whitespace();
    let first = words.next().unwrap_or("");
    let is = |w: &str| first.eq_ignore_ascii_case(w);
    let rest = arg[first.len()..].trim();
    if first.is_empty() {
        usage();
    } else if is("info") {
        info(shell, rest);
    } else if is("list") || is("dir") {
        let mut w = rest.split_whitespace();
        list(shell, w.next().unwrap_or(""), w.next().unwrap_or(""));
    } else if is("check") || is("proveri") {
        let mut w = rest.split_whitespace();
        check(shell, w.next().unwrap_or(""), w.next());
    } else if is("image") || is("slika") {
        make_image(shell, rest);
    } else if is("convert") || is("pretvori") {
        convert(shell, rest);
    } else if is("burn") || is("narezi") || is("erase") || is("obrisi") || is("obriši") {
        say_long("DISC BURN i ERASE čekaju drajver za narezivač (SCSI MMC preko SATA i USB) i UDF: rukovalac, ostatak koraka 869. Danas: DISC IMAGE pravi sliku, a nareže je bilo koji Windows ili Linux (desni klik › Burn disc image).", "DISC BURN and ERASE wait for the burner driver (SCSI MMC over SATA and USB) and the UDF: handler, the rest of step 869. Today: DISC IMAGE makes the image and any Windows or Linux burns it (right click › Burn disc image).");
    } else if is("play") || is("pusti") {
        say_long("Bioskop pušta DVD i Blu-ray kad stignu libdvdnav i libbluray (ostatak koraka 870). Neo nema CSS ni AACS ključeve i ne zaobilazi zaštitu: tvoji diskovi bez zaštite rade, zaštićeni dobijaju pošten odgovor. DISC INFO već kaže šta je na disku.", "Cinema plays DVD and Blu-ray when libdvdnav and libbluray arrive (the rest of step 870). Neo has no CSS or AACS keys and does not get around protection: your own unprotected discs work, protected ones get an honest answer. DISC INFO already says what is on a disc.");
    } else {
        usage();
    }
}

/// Size in MiB with one decimal.
fn mib(b: u64) -> (u64, u64) {
    (b / 1_048_576, b % 1_048_576 * 10 / 1_048_576)
}

fn info(shell: &Shell, name: &str) {
    let Some(mut f) = open(shell, name).filter(|_| !name.is_empty()) else {
        println!("DISC INFO <{}>", tr("slika.iso", "image.iso"));
        return;
    };
    let size = f.size;
    let (m, d) = mib(size);
    let Some(l) = image::detect(&mut f) else {
        println!(
            "{}: {}.{} MiB, {}",
            name,
            m,
            d,
            tr(
                "nije slika diska koju Neo poznaje (ISO, BIN, IMG, MDF, NRG, UDF).",
                "not a disc image Neo knows (ISO, BIN, IMG, MDF, NRG, UDF)."
            )
        );
        close(f);
        return;
    };
    println!("{}: {}.{} MiB, {} {}", name, m, d, tr("oblik", "format"), l.kind.name());
    if l.kind == Kind::UdfOnly {
        println!(
            "  {}",
            tr(
                "Samo UDF (obično Blu-ray ili DVD narezan kao UDF). Čitanje UDF-a iz slike stiže sa UDF: rukovaocem (korak 869).",
                "UDF only (usually a Blu-ray or a DVD burned as UDF). Reading UDF inside an image comes with the UDF: handler (step 869)."
            )
        );
        close(f);
        return;
    }
    let Some(v) = Volume::open(&mut f, l) else {
        println!("  {}", tr("opis volumena se ne čita.", "the volume descriptor does not read."));
        close(f);
        return;
    };
    let blocks = v.blocks as u64;
    let (vm, vd) = mib(blocks * SECTOR as u64);
    println!(
        "  {} {}, {} {} ({}.{} MiB), {}{}",
        tr("Ime:", "Label:"),
        v.label(),
        blocks,
        tr("sektora", "sectors"),
        vm,
        vd,
        if v.joliet.is_some() { "Joliet" } else { "ISO 9660" },
        if v.udf_too { " + UDF" } else { "" }
    );
    print!("  ");
    match image::content(&mut f, &v) {
        Content::Data => say_long("Disk sa podacima.", "A data disc."),
        Content::DvdVideo { titles, chapters } => {
            print!("DVD-Video: {} {}", titles, tr("naslova", "titles"));
            if chapters > 0 {
                print!(", {} {}", tr("najviše poglavlja:", "most chapters:"), chapters);
            }
            println!(".");
            print!("  ");
            say_long(
                "Ako je disk bio zaštićen (CSS), slika može da drži šifrovan video; Neo ga ne dešifruje. Tvoj DVD (kamera, NeoFilm) radi.",
                "If the disc was protected (CSS), the image may hold scrambled video; Neo does not unscramble it. Your own DVD (camera, NeoFilm) works.",
            )
        }
        Content::BluRay { aacs: true } => say_long(
            "Blu-ray sa AACS zaštitom: Neo ne isporučuje ključeve i ne pušta ga. Tvoji Blu-ray diskovi bez zaštite rade.",
            "Blu-ray with AACS protection: Neo ships no keys and does not play it. Your own unprotected Blu-ray discs work.",
        ),
        Content::BluRay { aacs: false } => say_long("Blu-ray (BDMV) bez AACS-a.", "Blu-ray (BDMV) without AACS."),
        Content::Vcd => say_long("Video CD ili Super Video CD.", "Video CD or Super Video CD."),
        Content::Avchd => say_long("AVCHD sa kamere.", "AVCHD from a camera."),
    }
    close(f);
}

fn list(shell: &Shell, name: &str, folder: &str) {
    let Some(mut f) = open(shell, name).filter(|_| !name.is_empty()) else {
        println!("DISC LIST <{}> [{}]", tr("slika.iso", "image.iso"), tr("fascikla", "folder"));
        return;
    };
    let Some((l, v)) = image::detect(&mut f).and_then(|l| Volume::open(&mut f, l).map(|v| (l, v))) else {
        println!(
            "{}: {}",
            name,
            tr("nije ISO slika (DISC INFO kaže više).", "not an ISO image (DISC INFO says more).")
        );
        close(f);
        return;
    };
    let (mut dir, j) = match v.joliet {
        Some(r) => (r, true),
        None => (v.root, false),
    };
    for part in folder.split('/').filter(|p| !p.is_empty()) {
        match image::find(&mut f, &l, dir, j, part).filter(|e| e.dir) {
            Some(e) => dir = (e.at, e.size),
            None => {
                println!("{}: {} {}", name, part, tr("nije fascikla na disku.", "is not a folder on the disc."));
                close(f);
                return;
            }
        }
    }
    let mut count = 0;
    let mut bytes = 0u64;
    image::list(&mut f, &l, dir, j, &mut |e| {
        if e.dir {
            println!("  {:<32} {}", e.name(), tr("(fascikla)", "(folder)"));
        } else {
            println!("  {:<32} {:>10} {}", e.name(), e.size, tr("bajtova", "bytes"));
            bytes += e.size as u64;
        }
        count += 1;
        true
    });
    println!("{} {}, {} {}.", count, tr("stavki", "entries"), bytes, tr("bajtova u fajlovima", "bytes in files"));
    close(f);
}

/// Reads 64 hex digits from the start of `text`.
fn sum_in(text: &[u8]) -> Option<[u8; 64]> {
    let t: &[u8] = text.split(|c| c.is_ascii_whitespace()).next()?;
    if t.len() != 64 || !t.iter().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut o = [0u8; 64];
    for (k, c) in t.iter().enumerate() {
        o[k] = c.to_ascii_lowercase();
    }
    Some(o)
}

fn check(shell: &Shell, name: &str, want: Option<&str>) {
    let Some(mut f) = open(shell, name).filter(|_| !name.is_empty()) else {
        println!("DISC CHECK <{}> [{}]", tr("slika", "image"), tr("SHA-256 zbir", "SHA-256 sum"));
        return;
    };
    let mut h = Sha256::new();
    let mut buf = [0u8; 16384];
    let mut at = 0u64;
    let start = neo_rt::clock();
    let mut shown = 0;
    while at < f.size {
        let n = f.read_at(at, &mut buf);
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        at += n as u64;
        // A line every 10 % on big images.
        let pct = at * 10 / f.size.max(1);
        if f.size > 64 * 1_048_576 && pct > shown {
            shown = pct;
            print!("{}% ", pct * 10);
        }
    }
    if shown > 0 {
        println!();
    }
    let got = hex(&h.finish());
    let got_s = core::str::from_utf8(&got).unwrap_or("");
    println!("SHA-256 {}  {} ({} {}, {} s)", got_s, name, at, tr("bajtova", "bytes"), neo_rt::clock() - start);
    close(f);
    // The sum to compare with: typed, or <image>.sha256 beside it.
    let mut text = [0u8; 200];
    let expected = match want {
        Some(w) => sum_in(w.as_bytes()),
        None => {
            let mut p = [0u8; 160];
            let path = join(&mut p, &[name, ".sha256"]);
            match path.and_then(|p| shell.open(p)) {
                Some(s) => {
                    let n = neo_rt::read(s, &mut text, 0).unwrap_or(0);
                    let _ = neo_rt::close(s);
                    sum_in(&text[..n])
                }
                None => None,
            }
        }
    };
    match expected {
        Some(e) if e == got => {
            println!("{}", tr("Zbir se SLAŽE: slika je ispravna.", "The sum MATCHES: the image is good."))
        }
        Some(_) => println!(
            "{}",
            tr(
                "Zbir se NE slaže: slika je oštećena ili nije ista. Preuzmi je ponovo.",
                "The sum does NOT match: the image is damaged or not the same. Download it again."
            )
        ),
        None if want.is_some() => {
            println!("{}", tr("To nije SHA-256 zbir (64 znaka).", "That is not a SHA-256 sum (64 digits)."))
        }
        None => println!(
            "{}",
            tr(
                "Nema zbira za poređenje: DISC CHECK <slika> <zbir> ili fajl <slika>.sha256 pored nje.",
                "No sum to compare with: DISC CHECK <image> <sum> or a file <image>.sha256 beside it."
            )
        ),
    }
}

fn join<'a>(buf: &'a mut [u8], parts: &[&str]) -> Option<&'a str> {
    let mut at = 0;
    for p in parts {
        if at + p.len() > buf.len() {
            return None;
        }
        buf[at..at + p.len()].copy_from_slice(p.as_bytes());
        at += p.len();
    }
    core::str::from_utf8(&buf[..at]).ok()
}

/// `IN TO OUT` with an optional `LABEL=`.
fn in_to_out(rest: &str) -> Option<(&str, &str, Option<&str>)> {
    let mut w = rest.split_whitespace();
    let src = w.next()?;
    let to = w.next()?;
    if !to.eq_ignore_ascii_case("to") && !to.eq_ignore_ascii_case("u") {
        return None;
    }
    let dst = w.next()?;
    let label = w.find_map(|x| {
        let (k, v) = x.split_once('=')?;
        (k.eq_ignore_ascii_case("label") || k.eq_ignore_ascii_case("ime")).then_some(v)
    });
    Some((src, dst, label))
}

fn put(shell: &Shell, dst: &str, size: usize) -> bool {
    let Some((v, path)) = shell.resolve(dst) else {
        println!("{}: {}", dst, tr("nema takvog diska.", "no such volume."));
        return false;
    };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    // The image was built after room for the name; move the name in front.
    let name_at = 200 - path.len();
    out[name_at..200].copy_from_slice(path.as_bytes());
    match neo_rt::put(VOLUMES[v].1, &out[name_at..200 + size], path.len()) {
        Ok(_) => true,
        Err(e) => {
            Shell::say_write_error(path, e);
            false
        }
    }
}

fn too_big(need: u64) {
    let (m, d) = mib(need);
    println!(
        "{} {}.{} MiB; {}",
        tr("Slika bi imala", "The image would be"),
        m,
        d,
        tr(
            "Neo za sada piše fajlove do 4 MiB u jednom komadu. Veće slike stižu sa pisanjem velikih fajlova (korak 869).",
            "Neo writes files of up to 4 MiB in one piece for now. Bigger images come with writing big files (step 869)."
        )
    );
}

fn make_image(shell: &Shell, rest: &str) {
    let Some((src, dst, label)) = in_to_out(rest) else {
        println!(
            "DISC IMAGE <{}/> TO <{}.iso> [LABEL={}]",
            tr("fascikla", "folder"),
            tr("fajl", "file"),
            tr("ime", "name")
        );
        return;
    };
    let Some((v, prefix)) = shell.resolve(src) else {
        println!("{}: {}", src, tr("nema takvog diska.", "no such volume."));
        return;
    };
    let dir = VOLUMES[v].1;
    let label = label.unwrap_or_else(|| {
        let p = prefix.trim_end_matches('/');
        let p = p.rsplit('/').next().unwrap_or(p);
        if p.is_empty() {
            VOLUMES[v].0
        } else {
            p
        }
    });
    let mut b = Builder::new(label, neo_rt::clock());
    let mut name = [0u8; 100];
    let mut i = 0;
    let mut bytes = 0u64;
    while let Ok(k) = neo_rt::list(dir, i, &mut name) {
        i += 1;
        let f = core::str::from_utf8(&name[..k.min(name.len())]).unwrap_or("");
        if !f.starts_with(prefix) || f.len() == prefix.len() {
            continue;
        }
        let size = neo_rt::open(dir, f).and_then(|h| crate::close_after(h, neo_rt::file_size(h))).unwrap_or(0);
        bytes += size;
        if let Err(p) = b.add(&f[prefix.len()..], size as u32) {
            let (sr, en) = p.text();
            println!("DISC IMAGE: {}.", tr(sr, en));
            return;
        }
    }
    if b.files() == 0 {
        println!("DISC IMAGE: {} {}", src, tr("nema fajlova.", "has no files."));
        return;
    }
    let total = match b.plan() {
        Ok(t) => t,
        Err(p) => {
            let (sr, en) = p.text();
            println!("DISC IMAGE: {}.", tr(sr, en));
            return;
        }
    };
    if total > ROOM {
        too_big(total as u64);
        return;
    }
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    let img = &mut out[200..200 + total];
    if b.write(img).is_err() {
        return;
    }
    // The files' data, in the order they were added.
    i = 0;
    let mut k = 0;
    while let Ok(n) = neo_rt::list(dir, i, &mut name) {
        i += 1;
        let f = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
        if !f.starts_with(prefix) || f.len() == prefix.len() {
            continue;
        }
        let at = b.file_offset(k);
        let len = b.file_size(k);
        if let Ok(h) = neo_rt::open(dir, f) {
            let mut got = 0;
            while got < len {
                match neo_rt::read(h, &mut img[at + got..at + len], got as u64) {
                    Ok(0) | Err(_) => break,
                    Ok(r) => got += r,
                }
            }
            let _ = neo_rt::close(h);
        }
        k += 1;
    }
    let mut h = Sha256::new();
    h.update(img);
    let sum = hex(&h.finish());
    if put(shell, dst, total) {
        println!(
            "{} {}: {} {}, {} {}, {} {} ({} {}), {} \"{}\".",
            tr("Napravljena slika", "Image made"),
            dst,
            b.files(),
            tr("fajlova", "files"),
            b.folders(),
            tr("fascikli", "folders"),
            total,
            tr("bajtova", "bytes"),
            bytes,
            tr("u fajlovima", "in files"),
            tr("ime", "label"),
            label
        );
        println!("SHA-256 {}", core::str::from_utf8(&sum).unwrap_or(""));
    }
}

fn convert(shell: &Shell, rest: &str) {
    let Some((src, dst, _)) = in_to_out(rest) else {
        println!(
            "DISC CONVERT <{}> TO <{}.iso>",
            tr("slika.bin|.cue|.img|.mdf|.nrg", "image.bin|.cue|.img|.mdf|.nrg"),
            tr("fajl", "file")
        );
        return;
    };
    // A CUE sheet points at its BIN beside it.
    let mut binpath = [0u8; 160];
    let mut src = src;
    if src.len() > 4 && src[src.len() - 4..].eq_ignore_ascii_case(".cue") {
        let Some(h) = shell.open(src) else {
            crate::no_file(src);
            return;
        };
        let mut t = [0u8; 2048];
        let n = neo_rt::read(h, &mut t, 0).unwrap_or(0);
        let _ = neo_rt::close(h);
        let text = core::str::from_utf8(&t[..n]).unwrap_or("");
        let Some((bin, mode)) = image::cue(text) else {
            println!("{}: {}", src, tr("CUE nema FILE red.", "the CUE has no FILE line."));
            return;
        };
        println!("CUE: {} {}, {}", tr("fajl", "file"), bin, mode);
        let dir = &src[..src.rfind(['/', ':']).map(|k| k + 1).unwrap_or(0)];
        let Some(p) = join(&mut binpath, &[dir, bin]) else { return };
        src = p;
    }
    let Some(mut f) = open(shell, src) else {
        crate::no_file(src);
        return;
    };
    let Some(l) = image::detect(&mut f) else {
        println!("{}: {}", src, tr("nije slika diska koju Neo poznaje.", "not a disc image Neo knows."));
        close(f);
        return;
    };
    if l.kind == Kind::UdfOnly || l == (Layout { kind: Kind::Iso, start: 0, step: 2048, data: 0 }) {
        println!(
            "{}: {} ({}).",
            src,
            tr(
                "već je u obliku od 2048 bajtova; nije potrebno pretvaranje",
                "is already in 2048-byte form; no converting needed"
            ),
            l.kind.name()
        );
        close(f);
        return;
    }
    let sectors = l.sectors(f.size);
    let need = sectors * SECTOR as u64;
    if need > ROOM as u64 {
        too_big(need);
        close(f);
        return;
    }
    let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
    let mut s = [0u8; SECTOR];
    for n in 0..sectors {
        if !l.read_sector(&mut f, n, &mut s) {
            break;
        }
        let at = 200 + n as usize * SECTOR;
        out[at..at + SECTOR].copy_from_slice(&s);
    }
    close(f);
    if put(shell, dst, need as usize) {
        println!(
            "{} {} ({}) {} {}: {} {}.",
            tr("Pretvoreno", "Converted"),
            src,
            l.kind.name(),
            tr("u", "to"),
            dst,
            sectors,
            tr("sektora od 2048 bajtova", "sectors of 2048 bytes")
        );
    }
}
