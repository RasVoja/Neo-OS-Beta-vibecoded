//! `LIBSTAT` and Settings › Libraries (step 861): which library, its
//! version, how many programs use it and how much memory it shares, so
//! the gain of shared libraries is measured instead of assumed.
//!
//! Today the libraries are "library-shaped" crates linked into every
//! program (the BOOPSI and LIBS decision, option C): each program carries
//! its own copy, so nothing is shared yet. The build writes
//! BOOT:libs/LIBSTAT.list (scripts/make-bootfs.sh): every library with
//! its version, the programs that carry it and the size of its code.
//! LIBSTAT reads it and says what sharing would save, honestly: the code
//! of one copy times the extra copies. When the libraries become real
//! `.library` files (after Genode, option B), the same command shows the
//! shared memory measured.
//!
//! `LIBSTAT` the table, `LIBSTAT <name>` one library with its programs.
//!
//! Inspired by: Avail and Version (AmigaDOS, 1985), ShowConfig and the
//! library list of Scout (Amiga, 1990s).

use crate::{tr, VOLUMES};
use neo_rt::println;

const LIST: &str = "libs/LIBSTAT.list";
static mut TEXT: [u8; 4096] = [0; 4096];

/// The Amiga name a library answers to as well (the aliases of
/// docs/WIZARDS.md and docs/AMIGA.md).
fn alias(name: &str) -> &'static str {
    match name {
        "neo-rt" => "exec.library",
        "neo-gfx" => "graphics.library",
        "neo-keys" => "keymap.library",
        "neo-ring" => "-",
        "neo-guide" => "wizard.library",
        "neo-dos" => "dos.library",
        "neo-hw" => "hardware.library",
        "neo-look" => "theme.library",
        "neo-locale" => "locale.library",
        "neo-lux" => "rexxsyslib.library",
        "neo-basic" => "neobasic.library",
        "neo-wave" => "audio.device",
        "neo-disc" => "cdrom.library",
        "neo-zip" => "xadmaster.library",
        "neo-jpeg" => "jpeg.datatype",
        "neo-print" => "printer.device",
        "neo-zim" => "zim.datatype",
        "neo-font" => "diskfont.library",
        _ => "-",
    }
}

/// Libraries of the 1.0 plan, not written yet: name, alias, step.
/// (All three of 1.0 are written now: 852, 859, 860.)
const PLANNED: [(&str, &str, u32); 0] = [];

fn list() -> &'static str {
    // Safe: only the one thread of Neo DOS uses the buffer.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let n = crate::envver::read_small(VOLUMES[0].1, LIST, buf);
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// One line of the list: name|version|programs (comma separated)|code bytes.
struct Lib<'a> {
    name: &'a str,
    version: &'a str,
    programs: &'a str,
    code: u64,
}

fn libs(text: &str) -> impl Iterator<Item = Lib<'_>> {
    text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| {
        let mut f = l.split('|');
        Some(Lib {
            name: f.next()?.trim(),
            version: f.next()?.trim(),
            programs: f.next()?.trim(),
            code: f.next()?.trim().parse().unwrap_or(0),
        })
    })
}

fn count(programs: &str) -> u64 {
    programs.split(',').filter(|p| !p.trim().is_empty()).count() as u64
}

/// Bytes as KB, at least 1 when not 0.
fn kb(b: u64) -> u64 {
    if b == 0 {
        0
    } else {
        b.div_ceil(1024)
    }
}

pub fn libstat(arg: &str) {
    let text = list();
    if text.is_empty() {
        println!(
            "{}",
            tr("LIBSTAT: nema spiska LIBS:LIBSTAT.list na BOOT:.", "LIBSTAT: no LIBS:LIBSTAT.list on BOOT:.")
        );
        return;
    }
    let arg = arg.trim().trim_end_matches(".library");
    if !arg.is_empty() {
        match libs(text).find(|l| l.name.eq_ignore_ascii_case(arg)) {
            Some(l) => {
                println!("{}.library {} ({}: {})", l.name, l.version, tr("i kao", "also as"), alias(l.name));
                println!("  {}{}", tr("Nose ga: ", "Carried by: "), l.programs.replace_commas());
                println!("  {}{} KB", tr("Kod jedne kopije: ", "Code of one copy: "), kb(l.code));
            }
            None => println!("LIBSTAT: {} {}", arg, tr("nije u LIBS:", "is not in LIBS:")),
        }
        return;
    }
    println!("{}", tr("Biblioteke (LIBS:, Podešavanja › Biblioteke):", "Libraries (LIBS:, Settings › Libraries):"));
    println!(
        "  {}",
        tr(
            "Biblioteka          Verzija  Programa  Kod     Deljeno  Kopija",
            "Library             Version  Programs  Code    Shared   Copies"
        )
    );
    let (mut copies, mut saved) = (0u64, 0u64);
    for l in libs(text) {
        let n = count(l.programs);
        copies += n;
        saved += l.code * n.saturating_sub(1);
        let mut name = neo_rt::lang::Txt::new();
        name.push(l.name);
        name.push(".library");
        let code = if l.code == 0 { 0 } else { kb(l.code) };
        println!("  {:<19} {:<8} {:<9} {:>4} KB  0 KB     {}", name.as_str(), l.version, n, code, n);
    }
    for (name, al, step) in PLANNED {
        println!("  {}.library ({}): {} {}", name, al, tr("u planu, korak", "planned, step"), step);
    }
    println!(
        "{}{}{}",
        tr("Danas svaki program nosi svoju kopiju (", "Today every program carries its own copy ("),
        copies,
        tr(" kopija): deljeno 0 KB.", " copies): 0 KB shared.")
    );
    println!(
        "{}{}{}",
        tr("Deljenje bi uštedelo oko ", "Sharing would save about "),
        kb(saved),
        tr(" KB koda (posle Genode-a, opcija B).", " KB of code (after Genode, option B).")
    );
    println!(
        "{}",
        tr("LIBSTAT <ime>: jedna biblioteka i njeni programi.", "LIBSTAT <name>: one library and its programs.")
    );
}

/// "a,b,c" as "a, b, c".
trait Commas {
    fn replace_commas(&self) -> neo_rt::lang::Txt;
}

impl Commas for str {
    fn replace_commas(&self) -> neo_rt::lang::Txt {
        let mut t = neo_rt::lang::Txt::new();
        for (k, p) in self.split(',').enumerate() {
            if k > 0 {
                t.push(", ");
            }
            t.push(p.trim());
        }
        t
    }
}
