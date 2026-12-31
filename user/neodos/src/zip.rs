//! ZIP archives in Neo DOS (step 772, docs/MORPHOS.md M21), on
//! neo-zip.library:
//!
//! - `ZIP LIST <file.zip>`: the members with size, packed size, date.
//! - `ZIP TYPE <file.zip> <member>`: one member on the screen.
//! - `UNPACK <file.zip> [TO <folder/>]` (also `ZIP UNPACK`): every member
//!   out, CRC-32 checked; folders as the archive has them.
//! - `PACK <file.zip> <volume:folder/ | pattern>` (also `ZIP PACK`): a new
//!   archive, members packed with deflate (STORE: as they are); Windows opens it.
//!
//! Inspired by: xadmaster.library and UnArc (Amiga, 1998), Ambient's
//! archives as folders (MorphOS), PKZIP (1989), Windows Explorer's
//! compressed folders (1998).

use crate::{close_after, tr, wild_match, Shell, VOLUMES};
use neo_rt::{print, println};
use neo_zip::{Archive, Error, Writer};

/// Reads a whole archive into the top half of the big buffer.
const HALF: usize = 2 * 1024 * 1024;
static mut FILE: [u8; 1024 * 1024] = [0; 1024 * 1024];

fn why(e: Error) -> crate::Txt {
    match e {
        Error::NotZip => tr("nije ZIP arhiva", "not a ZIP archive"),
        Error::Broken => tr("arhiva je oštećena", "the archive is damaged"),
        Error::Unsupported => tr(
            "način pakovanja koji Neo još ne zna (samo stored i deflate, bez šifre)",
            "a method Neo does not know yet (stored and deflate only, no password)",
        ),
        Error::TooBig => tr("preveliko (do 2 MB po fajlu)", "too big (2 MB a file at most)"),
        Error::Crc => tr("CRC-32 se ne slaže, fajl je oštećen", "the CRC-32 does not match, the file is damaged"),
    }
}

pub(crate) fn load(shell: &Shell, name: &str) -> Option<&'static [u8]> {
    let big = crate::disc::big();
    let top = &mut big[HALF..];
    match shell.read_all(name, top) {
        Some(n) if n == top.len() => {
            println!(
                "{}: {}",
                name,
                tr("arhiva veća od 2 MB; Neo je još ne otvara.", "an archive over 2 MB; Neo does not open it yet.")
            );
            None
        }
        Some(n) => Some(&crate::disc::big()[HALF..HALF + n]),
        None => {
            crate::no_file(name);
            None
        }
    }
}

/// ZIP LIST | TYPE | UNPACK | PACK.
pub fn zip(shell: &Shell, arg: &str) {
    let (first, rest) = arg.trim().split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg.trim(), ""));
    let is = |w: &str| first.eq_ignore_ascii_case(w);
    if is("list") || is("l") {
        list(shell, rest);
    } else if is("type") {
        let (file, member) = rest.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((rest, ""));
        show(shell, file, member);
    } else if is("unpack") || is("x") {
        unpack(shell, rest);
    } else if is("pack") || is("a") {
        pack(shell, rest);
    } else if ends_zip(first) {
        list(shell, arg.trim());
    } else {
        println!("ZIP LIST <{0}.zip> | ZIP TYPE <{0}.zip> <{1}> | UNPACK <{0}.zip> [TO <{2}/>] | PACK <{0}.zip> <{2}/ | {3}>", tr("fajl", "file"), tr("član", "member"), tr("fascikla", "folder"), tr("obrazac", "pattern"));
    }
}

fn ends_zip(name: &str) -> bool {
    name.len() > 4 && name.is_char_boundary(name.len() - 4) && name[name.len() - 4..].eq_ignore_ascii_case(".zip")
}

fn list(shell: &Shell, file: &str) {
    let Some(data) = load(shell, file) else { return };
    let a = match Archive::open(data) {
        Ok(a) => a,
        Err(e) => {
            println!("{}: {}", file, why(e));
            return;
        }
    };
    let (mut size, mut packed) = (0u64, 0u64);
    for e in a.entries() {
        let (y, mo, d, h, mi) = e.time();
        let mut own = [0u8; 300];
        let name = neo_locale::charset::zip_name(e.name, &mut own).unwrap_or("?");
        if e.is_dir() {
            println!("  {:<32} {:>9}  {:04}-{:02}-{:02} {:02}:{:02}", name, "<dir>", y, mo, d, h, mi);
        } else {
            let how = match e.method {
                0 => "stored",
                8 => "deflate",
                _ => "?",
            };
            println!(
                "  {:<32} {:>9} {:>9} {:<7} {:04}-{:02}-{:02} {:02}:{:02}",
                name, e.size, e.packed, how, y, mo, d, h, mi
            );
        }
        size += e.size as u64;
        packed += e.packed as u64;
    }
    println!(
        "{}: {} {}, {} {} ({} {})",
        file,
        a.count,
        tr("članova", "members"),
        size,
        tr("bajtova", "bytes"),
        packed,
        tr("spakovano", "packed")
    );
}

fn show(shell: &Shell, file: &str, member: &str) {
    let Some(data) = load(shell, file) else { return };
    let a = match Archive::open(data) {
        Ok(a) => a,
        Err(e) => return println!("{}: {}", file, why(e)),
    };
    let Some(e) = a.find(member) else {
        return println!("{}: {} {}", file, tr("nema člana", "has no member"), member);
    };
    let out = &mut crate::disc::big()[..HALF];
    match a.unpack(&e, out) {
        Ok(n) => {
            let text = &crate::disc::big()[..n];
            crate::print_text(text.strip_suffix(b"\n").unwrap_or(text), true);
            println!("");
        }
        Err(e) => println!("{}: {}", member, why(e)),
    }
}

fn unpack(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let Some(file) = w.next() else {
        return println!("UNPACK <{}.zip> [TO <{}/>]", tr("fajl", "file"), tr("fascikla", "folder"));
    };
    let mut to = w.next().unwrap_or("");
    if to.eq_ignore_ascii_case("to") {
        to = w.next().unwrap_or("");
    }
    if to.is_empty() {
        to = "DH0:";
    }
    let Some((v, base)) = shell.resolve(to) else {
        return println!("{}: no such volume", to);
    };
    let Some(data) = load(shell, file) else { return };
    let a = match Archive::open(data) {
        Ok(a) => a,
        Err(e) => return println!("{}: {}", file, why(e)),
    };
    let (mut ok, mut bad) = (0, 0);
    for e in a.entries().filter(|e| !e.is_dir()) {
        let mut own = [0u8; 300];
        let name = neo_locale::charset::zip_name(e.name, &mut own).unwrap_or("?");
        // No way out of the folder: no "..", no leading "/".
        if name.contains("..") || name.starts_with('/') || base.len() + name.len() > 180 {
            println!("  {} {}", name, tr("preskočen (ime izlazi iz fascikle)", "skipped (the name leaves the folder)"));
            bad += 1;
            continue;
        }
        let path_len = base.len() + name.len();
        let at = 200;
        let out = &mut crate::disc::big()[..HALF];
        match a.unpack(&e, &mut out[at..]) {
            Ok(n) => {
                let start = at - path_len;
                out[start..start + base.len()].copy_from_slice(base.as_bytes());
                out[start + base.len()..at].copy_from_slice(name.as_bytes());
                match neo_rt::put(VOLUMES[v].1, &out[start..at + n], path_len) {
                    Ok(_) => {
                        println!("  {:<32} {:>9} {}", name, n, tr("CRC u redu", "CRC ok"));
                        ok += 1;
                    }
                    Err(err) => {
                        Shell::say_write_error(name, err);
                        bad += 1;
                    }
                }
            }
            Err(err) => {
                println!("  {} {}", name, why(err));
                bad += 1;
            }
        }
    }
    println!("UNPACK: {} {}, {} {} ({})", ok, tr("raspakovano", "unpacked"), bad, tr("nije", "not"), to);
}

fn pack(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let (Some(zip), Some(what)) = (w.next(), w.next()) else {
        return println!(
            "PACK <{}.zip> <{}/ | {}> [STORE]",
            tr("fajl", "file"),
            tr("fascikla", "folder"),
            tr("obrazac", "pattern")
        );
    };
    let Some((zv, zpath)) = shell.resolve(zip) else { return println!("{}: no such volume", zip) };
    let Some((v, pattern)) = shell.resolve(what) else { return println!("{}: no such volume", what) };
    // Packed with deflate (step 772, second part) unless STORE is asked.
    let store = w.next().is_some_and(|x| x.eq_ignore_ascii_case("store") || x.eq_ignore_ascii_case("bez"));
    let dir = VOLUMES[v].1;
    let big = crate::disc::big();
    let mut writer = Writer::new(&mut big[200..]);
    let mut name = [0u8; 100];
    let mut index = 0;
    let mut total = 0usize;
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let file = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("?");
        let in_folder = pattern.ends_with('/') && file.starts_with(pattern);
        if !(pattern.is_empty() || in_folder || wild_match(pattern.as_bytes(), file.as_bytes())) {
            continue;
        }
        if VOLUMES[v].0 == VOLUMES[zv].0 && file.eq_ignore_ascii_case(zpath) {
            continue;
        }
        let Ok(h) = neo_rt::open(dir, file) else { continue };
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(FILE) };
        let mut got = 0;
        while got < buf.len() {
            match neo_rt::read(h, &mut buf[got..], got as u64) {
                Ok(0) | Err(_) => break,
                Ok(k) => got += k,
            }
        }
        let size = neo_rt::file_size(h).unwrap_or(0) as usize;
        close_after(h, ());
        if size > got {
            println!("  {} {}", file, tr("preskočen (preko 1 MB)", "skipped (over 1 MB)"));
            continue;
        }
        let (date, time) = neo_zip::dos_time(neo_rt::file_time(dir, file).unwrap_or(0));
        // In the archive the name starts after the folder given.
        let inside = if in_folder { &file[pattern.len()..] } else { file };
        let added = if store {
            writer.add(inside, &buf[..got], date, time)
        } else {
            writer.add_packed(inside, &buf[..got], date, time)
        };
        match added {
            Ok(()) => {
                print!(".");
                total += got;
            }
            Err(_) => {
                println!();
                println!(
                    "PACK: {}",
                    tr("arhiva je puna (do 4 MB, 128 fajlova).", "the archive is full (4 MB, 128 files at most).")
                );
                break;
            }
        }
    }
    println!();
    let count = writer.count;
    let Ok(len) = writer.finish() else { return println!("PACK: {}", tr("arhiva je puna.", "the archive is full.")) };
    let big = crate::disc::big();
    let start = 200 - zpath.len();
    big[start..200].copy_from_slice(zpath.as_bytes());
    match neo_rt::put(VOLUMES[zv].1, &big[start..200 + len], zpath.len()) {
        Ok(_) => println!(
            "PACK: {} {} {} ({} {}, {} {}).",
            zip,
            count,
            tr("fajlova", "files"),
            total,
            tr("bajtova", "bytes"),
            len,
            tr("bajtova arhiva", "bytes the archive")
        ),
        Err(e) => Shell::say_write_error(zip, e),
    }
}

/// Where `.zip/` stands in a path, if it does ("DH0:a.zip/docs/").
fn zip_split(path: &str) -> Option<(&str, &str)> {
    let low = path.as_bytes();
    let at = (0..low.len().saturating_sub(4)).find(|&i| low[i..i + 5].eq_ignore_ascii_case(b".zip/"))?;
    Some((&path[..at + 4], &path[at + 5..]))
}

/// Archives as folders (step 772c, M21): `DIR <file.zip>/[folder/]`
/// shows one level of the archive the way DIR shows a drawer, and
/// `TYPE <file.zip>/<member>` prints a member. True when the path went
/// into an archive. Inspired by: xadmaster (Amiga, 1998), Windows XP's
/// compressed folders (2001).
pub fn as_folder(shell: &Shell, path: &str, type_it: bool) -> bool {
    let Some((file, inner)) = zip_split(path.trim()) else { return false };
    if type_it {
        show(shell, file, inner);
        return true;
    }
    let Some(data) = load(shell, file) else { return true };
    let a = match Archive::open(data) {
        Ok(a) => a,
        Err(e) => {
            println!("{}: {}", file, why(e));
            return true;
        }
    };
    let prefix = inner.trim_end_matches('/');
    let mut shown = [[0u8; 48]; 64];
    let mut lens = [0usize; 64];
    let mut count = 0;
    let (mut files, mut dirs) = (0, 0);
    for e in a.entries() {
        let mut own = [0u8; 300];
        let name = neo_locale::charset::zip_name(e.name, &mut own).unwrap_or("?");
        let rest = if prefix.is_empty() {
            name
        } else {
            match name.strip_prefix(prefix).and_then(|r| r.strip_prefix('/')) {
                Some(r) => r,
                None => continue,
            }
        };
        if rest.is_empty() {
            continue;
        }
        let (part, is_dir) = match rest.split_once('/') {
            Some((d, _)) => (d, true),
            None => (rest, e.is_dir()),
        };
        let k = part.len().min(48);
        if (0..count).any(|i| lens[i] == k && shown[i][..k] == part.as_bytes()[..k]) {
            continue;
        }
        if count < 64 {
            shown[count][..k].copy_from_slice(&part.as_bytes()[..k]);
            lens[count] = k;
            count += 1;
        }
        if is_dir {
            dirs += 1;
            println!("  {:<32} {:>9}", part, "<dir>");
        } else {
            files += 1;
            println!("  {:<32} {:>9}", part, e.size);
        }
    }
    println!(
        "{}: {} {}, {} {} ({})",
        path.trim(),
        files,
        tr("fajlova", "files"),
        dirs,
        tr("fascikli", "folders"),
        tr("u arhivi; UNPACK je raspakuje", "inside the archive; UNPACK unpacks it")
    );
    true
}
