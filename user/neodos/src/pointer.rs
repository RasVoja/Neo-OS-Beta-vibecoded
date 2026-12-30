//! `POINTER` (SR `POKAZIVAC`), steps 370 and 371: the pointer per look and
//! your own pointer.
//!
//! Step 370: the pointer wears the look's colours (green in the ICE Look,
//! gold in Roots and Gold Cabinet, orange in Workbench, black with a white
//! edge in GEOS...), always with an edge that shows it on light and dark
//! alike; `POINTER THEME OFF` keeps the white arrow with a black edge of
//! step 143 in every look (`ENVARC:pointertheme`). The size stays `ACCESS
//! POINTER 1|2|3` (step 153), here also as `POINTER SIZE`.
//!
//! Step 371: the pointer editor. On the desk: View › *Pointer editor*
//! (also `POINTER EDIT`), a grid of 12 x 19 cells, a click turns a cell
//! clear, edge, body; *Save* keeps it. In Neo DOS: `POINTER SHOW` prints
//! the grid (`.` clear, `#` edge, `o` body), `POINTER SET <row> <12
//! letters>` changes one row, `POINTER SAVE` keeps it in `DH0:pointer`,
//! `POINTER RESET` brings the drawn arrow back. Your pointer comes back at
//! every start.
//!
//! Inspired by: the Workbench pointer editor in Preferences (Amiga,
//! 1985), the Mac's cursor resources (1984), Windows cursor schemes (1995).

use crate::{setenv, tr, var_value, Shell, DH0, VOLUMES};
use neo_rt::println;

const FILE: &str = "pointer";
pub const W: usize = 12;
pub const H: usize = 19;

/// The drawn arrow of step 143, the same as the desk's.
pub const ARROW: [&[u8; W]; H] = [
    b"#...........",
    b"##..........",
    b"#o#.........",
    b"#oo#........",
    b"#ooo#.......",
    b"#oooo#......",
    b"#ooooo#.....",
    b"#oooooo#....",
    b"#ooooooo#...",
    b"#oooooooo#..",
    b"#ooooooooo#.",
    b"#oooooo#####",
    b"#ooo#oo#....",
    b"#oo#.#oo#...",
    b"#o#..#oo#...",
    b"##....#oo#..",
    b"#.....#oo#..",
    b".......#o#..",
    b".......##...",
];

static mut GRID: [[u8; W]; H] = [[b'.'; W]; H];
static mut LOADED: bool = false;

fn grid() -> &'static mut [[u8; W]; H] {
    // Neo DOS has one thread.
    unsafe {
        if !LOADED {
            LOADED = true;
            for (r, row) in ARROW.iter().enumerate() {
                (*core::ptr::addr_of_mut!(GRID))[r] = **row;
            }
        }
        &mut *core::ptr::addr_of_mut!(GRID)
    }
}

/// A cell's two bits: 0 clear, 1 edge, 2 body.
fn bits(c: u8) -> u64 {
    match c {
        b'#' => 1,
        b'o' | b'O' | b'x' => 2,
        _ => 0,
    }
}

/// One row as the desk takes it.
pub fn pack(row: &[u8; W]) -> u64 {
    row.iter().enumerate().fold(0, |a, (i, &c)| a | bits(c) << (2 * i))
}

/// The letters of one packed row.
pub fn unpack(v: u64) -> [u8; W] {
    let mut r = [b'.'; W];
    for (i, c) in r.iter_mut().enumerate() {
        *c = match (v >> (2 * i)) & 3 {
            1 => b'#',
            2 => b'o',
            _ => b'.',
        };
    }
    r
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The desk's *Save* types the grid as four letters a row (24 bits).
pub fn decode(text: &str) -> Option<[[u8; W]; H]> {
    let t = text.trim().as_bytes();
    if t.len() != 4 * H {
        return None;
    }
    let mut g = [[b'.'; W]; H];
    for (r, chunk) in t.chunks(4).enumerate() {
        let mut v = 0u64;
        for (k, c) in chunk.iter().enumerate() {
            v |= (B64.iter().position(|b| b == c)? as u64) << (6 * k);
        }
        g[r] = unpack(v);
    }
    Some(g)
}

/// The grid as four letters a row (the other way of `decode`).
pub fn encode(g: &[[u8; W]; H], out: &mut [u8; 4 * H]) {
    for (r, row) in g.iter().enumerate() {
        let v = pack(row);
        for k in 0..4 {
            out[4 * r + k] = B64[((v >> (6 * k)) & 63) as usize];
        }
    }
}

/// Sends the grid to the desk and puts it on.
fn send() {
    for (r, row) in grid().iter().enumerate() {
        neo_rt::tell_desk(neo_rt::POINTER_ROW, r as u64, pack(row));
    }
    neo_rt::tell_desk(neo_rt::POINTER_ROW, 98, 0);
}

fn save() -> bool {
    let mut out = [0u8; FILE.len() + H * (W + 1)];
    out[..FILE.len()].copy_from_slice(FILE.as_bytes());
    let mut n = FILE.len();
    for row in grid().iter() {
        out[n..n + W].copy_from_slice(row);
        out[n + W] = b'\n';
        n += W + 1;
    }
    match neo_rt::put(VOLUMES[DH0].1, &out[..n], FILE.len()) {
        Ok(_) => true,
        Err(e) => {
            Shell::say_write_error("DH0:pointer", e);
            false
        }
    }
}

/// At start: your own pointer from DH0:pointer, if you made one.
pub fn load_at_start() {
    let Ok(h) = neo_rt::open(VOLUMES[DH0].1, FILE) else { return };
    let mut buf = [0u8; H * (W + 2)];
    let n = neo_rt::read(h, &mut buf, 0).unwrap_or(0);
    let _ = neo_rt::close(h);
    let mut rows = 0;
    for (r, line) in buf[..n].split(|b| *b == b'\n').filter(|l| l.len() >= W).take(H).enumerate() {
        grid()[r].copy_from_slice(&line[..W]);
        rows += 1;
    }
    if rows == H {
        send();
    }
}

fn show() {
    println!("{}", tr("Pokazivač (. prazno, # ivica, o telo):", "Pointer (. clear, # edge, o body):"));
    for (r, row) in grid().iter().enumerate() {
        println!("  {:>2}  {}", r, core::str::from_utf8(row).unwrap_or(""));
    }
    // The same pointer as one code, to keep or to give to a friend.
    let mut code = [0u8; 4 * H];
    encode(grid(), &mut code);
    println!("POINTER SAVE {}", core::str::from_utf8(&code).unwrap_or(""));
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let is = |a: &str, b: &str| what.eq_ignore_ascii_case(a) || what.eq_ignore_ascii_case(b);
    if what.is_empty() {
        let themed = !var_value(b"pointertheme").is_some_and(|t| t.eq_ignore_ascii_case(b"off"));
        println!("{}", tr("Pokazivač (POINTER):", "Pointer (POINTER):"));
        println!(
            "  {:<26} {}   POINTER THEME ON|OFF",
            tr("Boje izgleda", "The look's colours").as_str(),
            if themed { tr("da", "yes") } else { tr("ne (belo sa crnom ivicom)", "no (white with a black edge)") }
        );
        println!("  {:<26} ACCESS POINTER 1|2|3", tr("Veličina", "Size").as_str());
        println!(
            "  {:<26} POINTER EDIT, SHOW, SET {}, SAVE, RESET",
            tr("Tvoj pokazivač", "Your own pointer").as_str(),
            tr("<red> <12 slova>", "<row> <12 letters>").as_str()
        );
        println!("{}", tr("Na stolu: Prikaz › Uređivač pokazivača.", "On the desk: View › Pointer editor."));
        return;
    }
    if is("theme", "tema") {
        let off = w.next().is_some_and(|v| v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("ne"));
        setenv(if off { "save pointertheme off" } else { "save pointertheme on" });
        println!(
            "{}",
            if off {
                tr(
                    "Pokazivač: belo sa crnom ivicom u svakom izgledu.",
                    "Pointer: white with a black edge in every look.",
                )
            } else {
                tr("Pokazivač nosi boje izgleda.", "The pointer wears the look's colours.")
            }
        );
    } else if is("size", "velicina") {
        let mut a = neo_rt::lang::Txt::new();
        a.push("pointer ");
        a.push(w.next().unwrap_or(""));
        crate::access::access(a.as_str());
    } else if is("show", "prikazi") {
        show();
    } else if is("edit", "uredi") {
        send();
        neo_rt::tell_desk(neo_rt::POINTER_ROW, 97, 0);
        println!(
            "{}",
            tr(
                "Uređivač je na stolu: klik menja polje (prazno, ivica, telo), Sačuvaj ga čuva.",
                "The editor is on the desk: a click turns a cell (clear, edge, body), Save keeps it."
            )
        );
    } else if is("set", "postavi") {
        let (Some(r), Some(text)) = (w.next().and_then(|r| r.parse::<usize>().ok()), w.next()) else {
            println!("POINTER SET <0-18> <12 {}>", tr("slova . # o", "letters . # o").as_str());
            return;
        };
        if r >= H || text.len() != W || !text.bytes().all(|c| matches!(c, b'.' | b'#' | b'o')) {
            println!("POINTER SET <0-18> <12 {}>", tr("slova . # o", "letters . # o").as_str());
            return;
        }
        grid()[r].copy_from_slice(text.as_bytes());
        send();
        println!("{} {}: {}", tr("Red", "Row"), r, text);
    } else if is("save", "sacuvaj") {
        // From the desk's editor: POINTER SAVE <76 letters>.
        if let Some(code) = w.next() {
            match decode(code) {
                Some(g) => *grid() = g,
                None => {
                    println!("POINTER SAVE: {}", tr("zapis nije dobar.", "the code is not right."));
                    return;
                }
            }
        }
        send();
        if save() {
            println!(
                "{}",
                tr(
                    "Tvoj pokazivač je sačuvan u DH0:pointer i vraća se pri startu.",
                    "Your pointer is kept in DH0:pointer and comes back at start."
                )
            );
        }
    } else if is("reset", "vrati") {
        for (r, row) in ARROW.iter().enumerate() {
            grid()[r] = **row;
        }
        let _ = neo_rt::remove(VOLUMES[DH0].1, FILE);
        neo_rt::tell_desk(neo_rt::POINTER_ROW, 99, 0);
        println!("{}", tr("Opet nacrtana strelica.", "The drawn arrow again."));
    } else {
        println!("POINTER [THEME ON|OFF | SIZE 1|2|3 | EDIT | SHOW | SET <row> <12 letters> | SAVE | RESET]");
    }
}
