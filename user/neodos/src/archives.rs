//! TAR and ADF as folders (step 772, the MorphOS list: Ambient's archive
//! browsing). ZIP is in `zip.rs` (772c); here are the next two formats,
//! written in Rust without a library:
//!
//! - `DIR <file.tar>/[folder/]` lists one level of a tar archive (POSIX
//!   ustar and the old form), `TYPE <file.tar>/<member>` prints a member.
//! - `DIR <disk.adf>/[drawer/]` lists an Amiga floppy image (OFS and FFS,
//!   880 KB), `TYPE <disk.adf>/<file>` prints a file from it.
//!
//! End user: an archive or an old Amiga disk opens like a folder. Power
//! user: nothing is unpacked; the image is read where it lies (up to 2 MB
//! for now). 7z, LHA and LZX come later.
//!
//! Inspired by: xadmaster and xfdmaster (Amiga, 1998), Ambient's archive
//! browsing (MorphOS 2.0), the Amiga file system (Commodore, 1985, FFS
//! 1988).

use crate::{tr, Shell};
use neo_rt::println;

/// Where `.<ext>/` stands in a path, if it does.
fn split<'a>(path: &'a str, ext: &[u8]) -> Option<(&'a str, &'a str)> {
    let b = path.as_bytes();
    let k = ext.len() + 2;
    let at = (0..b.len().saturating_sub(k - 1)).find(|&i| {
        b[i] == b'.' && b[i + 1..i + 1 + ext.len()].eq_ignore_ascii_case(ext) && b[i + 1 + ext.len()] == b'/'
    })?;
    Some((&path[..at + 1 + ext.len()], &path[at + 2 + ext.len()..]))
}

/// One level of names under `prefix` from a list of (path, size, is dir).
struct Lister {
    shown: [[u8; 48]; 64],
    lens: [usize; 64],
    count: usize,
    files: usize,
    dirs: usize,
}

impl Lister {
    fn new() -> Self {
        Lister { shown: [[0; 48]; 64], lens: [0; 64], count: 0, files: 0, dirs: 0 }
    }
    fn add(&mut self, prefix: &str, name: &str, size: usize, dir: bool) {
        let name = name.trim_start_matches("./").trim_end_matches('/');
        let rest = if prefix.is_empty() {
            name
        } else {
            match name.strip_prefix(prefix).and_then(|r| r.strip_prefix('/')) {
                Some(r) => r,
                None => return,
            }
        };
        if rest.is_empty() {
            return;
        }
        let (part, is_dir) = match rest.split_once('/') {
            Some((d, _)) => (d, true),
            None => (rest, dir),
        };
        let k = part.len().min(48);
        if (0..self.count).any(|i| self.lens[i] == k && self.shown[i][..k] == part.as_bytes()[..k]) {
            return;
        }
        if self.count < 64 {
            self.shown[self.count][..k].copy_from_slice(&part.as_bytes()[..k]);
            self.lens[self.count] = k;
            self.count += 1;
        }
        if is_dir {
            self.dirs += 1;
            println!("  {:<32} {:>9}", part, "<dir>");
        } else {
            self.files += 1;
            println!("  {:<32} {:>9}", part, size);
        }
    }
    fn end(&self, path: &str, what: (&str, &str)) {
        println!(
            "{}: {} {}, {} {} ({})",
            path.trim(),
            self.files,
            tr("fajlova", "files"),
            self.dirs,
            tr("fascikli", "folders"),
            tr(what.0, what.1)
        );
    }
}

fn octal(b: &[u8]) -> usize {
    b.iter()
        .skip_while(|c| **c == b' ')
        .take_while(|c| (b'0'..=b'7').contains(c))
        .fold(0usize, |n, c| n.saturating_mul(8).saturating_add((c - b'0') as usize))
}

fn cstr(b: &[u8]) -> &str {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    core::str::from_utf8(&b[..n]).unwrap_or("?")
}

/// The members of a tar archive: name (prefix and name joined into `buf`),
/// size, is a folder, and where the data starts.
fn tar_each(data: &[u8], mut f: impl FnMut(&str, usize, bool, usize) -> bool) {
    let mut at = 0;
    while at + 512 <= data.len() {
        let h = &data[at..at + 512];
        if h.iter().all(|&c| c == 0) {
            break;
        }
        let size = octal(&h[124..136]);
        let kind = h[156];
        let mut buf = [0u8; 256];
        let mut n = 0;
        if &h[257..262] == b"ustar" && h[345] != 0 {
            let p = cstr(&h[345..500]).as_bytes();
            buf[..p.len()].copy_from_slice(p);
            buf[p.len()] = b'/';
            n = p.len() + 1;
        }
        let name = cstr(&h[0..100]).as_bytes();
        buf[n..n + name.len()].copy_from_slice(name);
        n += name.len();
        let full = core::str::from_utf8(&buf[..n]).unwrap_or("?");
        // Skip the long-name and extended-header records (L, K, x, g).
        if !matches!(kind, b'L' | b'K' | b'x' | b'g') && !f(full, size, kind == b'5' || full.ends_with('/'), at + 512) {
            return;
        }
        at += 512 + size.div_ceil(512) * 512;
    }
}

// ---------------------------------------------------------------- ADF

const BLOCK: usize = 512;

fn long(d: &[u8], at: usize) -> u32 {
    d.get(at..at + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn blk(d: &[u8], n: u32) -> Option<&[u8]> {
    let s = n as usize * BLOCK;
    d.get(s..s + BLOCK)
}

/// The name of a header block (BCPL string at 432).
fn adf_name(b: &[u8]) -> &str {
    let n = (b[432] as usize).min(30);
    core::str::from_utf8(&b[433..433 + n]).unwrap_or("?")
}

/// Every entry of one directory block: (block, name, size, is dir).
fn adf_dir(d: &[u8], dir: u32, mut f: impl FnMut(u32, &str, usize, bool)) {
    let Some(b) = blk(d, dir) else { return };
    for i in 0..72 {
        let mut next = long(b, 24 + i * 4);
        let mut guard = 0;
        while next != 0 && guard < 200 {
            guard += 1;
            let Some(e) = blk(d, next) else { break };
            let sec = long(e, BLOCK - 4) as i32;
            f(next, adf_name(e), long(e, 324) as usize, sec == 2);
            next = long(e, 496);
        }
    }
}

/// The block of `path` ("drawer/file") under the root, if it is there.
fn adf_find(d: &[u8], path: &str) -> Option<(u32, bool)> {
    let mut at = 880u32;
    let mut is_dir = true;
    for part in path.split('/').filter(|p| !p.is_empty()) {
        let mut found = None;
        adf_dir(d, at, |n, name, _, dir| {
            if found.is_none() && name.eq_ignore_ascii_case(part) {
                found = Some((n, dir));
            }
        });
        let (n, dir) = found?;
        at = n;
        is_dir = dir;
    }
    Some((at, is_dir))
}

/// A file's bytes into `out` (OFS and FFS), how many.
fn adf_read(d: &[u8], header: u32, ffs: bool, out: &mut [u8]) -> usize {
    let Some(h) = blk(d, header) else { return 0 };
    let size = (long(h, 324) as usize).min(out.len());
    let mut n = 0;
    let mut table = header;
    let mut guard = 0;
    while n < size && guard < 64 {
        guard += 1;
        let Some(t) = blk(d, table) else { break };
        // The data block numbers, from the end of the table backwards.
        for i in 0..72 {
            let p = long(t, BLOCK - 204 - i * 4);
            if p == 0 || n >= size {
                break;
            }
            let Some(db) = blk(d, p) else { break };
            let (data, room) = if ffs { (&db[..], BLOCK) } else { (&db[24..], long(db, 12) as usize) };
            let k = room.min(BLOCK).min(size - n).min(data.len());
            out[n..n + k].copy_from_slice(&data[..k]);
            n += k;
        }
        table = long(t, BLOCK - 8);
        if table == 0 {
            break;
        }
    }
    n
}

static mut FILE_BUF: [u8; 64 * 1024] = [0; 64 * 1024];

fn show_text(name: &str, bytes: &[u8], total: usize) {
    match core::str::from_utf8(bytes) {
        Ok(t) => println!("{}", t),
        Err(_) => println!("{}: {} {}", name, total, tr("bajtova, nije tekst", "bytes, not text")),
    }
    if total > bytes.len() {
        println!("({} {})", tr("prikazano prvih", "shown the first"), bytes.len());
    }
}

/// DIR and TYPE inside a .tar or an .adf; true when the path was one.
pub fn as_folder(shell: &Shell, path: &str, type_it: bool) -> bool {
    let path = path.trim();
    if let Some((file, inner)) = split(path, b"tar") {
        let Some(data) = crate::zip::load(shell, file) else { return true };
        if type_it {
            let mut done = false;
            tar_each(data, |name, size, dir, at| {
                if dir || !name.trim_start_matches("./").eq_ignore_ascii_case(inner) {
                    return true;
                }
                let k = size.min(data.len().saturating_sub(at)).min(64 * 1024);
                show_text(name, &data[at..at + k], size);
                done = true;
                false
            });
            if !done {
                println!("{} {}", tr("Nema u arhivi:", "Not in the archive:"), inner);
            }
            return true;
        }
        let mut l = Lister::new();
        let prefix = inner.trim_end_matches('/');
        tar_each(data, |name, size, dir, _| {
            l.add(prefix, name, size, dir);
            true
        });
        l.end(path, ("u tar arhivi", "inside the tar archive"));
        return true;
    }
    if let Some((file, inner)) = split(path, b"adf") {
        let Some(d) = crate::zip::load(shell, file) else { return true };
        if d.len() < 881 * BLOCK || &d[..3] != b"DOS" {
            println!("{}: {}", file, tr("nije Amiga disketa (DOS).", "not an Amiga floppy (DOS)."));
            return true;
        }
        let ffs = d[3] & 1 == 1;
        let Some((at, is_dir)) = adf_find(d, inner) else {
            println!("{} {}", tr("Nema na disketi:", "Not on the floppy:"), inner);
            return true;
        };
        if type_it && !is_dir {
            let out = unsafe { &mut *core::ptr::addr_of_mut!(FILE_BUF) };
            let n = adf_read(d, at, ffs, &mut out[..]);
            let total = blk(d, at).map_or(0, |b| long(b, 324) as usize);
            show_text(inner, &out[..n], total);
            return true;
        }
        let disk = blk(d, 880).map_or("?", adf_name);
        println!("{} {} ({})", tr("Disketa", "Floppy"), disk, if ffs { "FFS" } else { "OFS" });
        let mut l = Lister::new();
        adf_dir(d, at, |_, name, size, dir| l.add("", name, size, dir));
        l.end(path, ("na Amiga disketi", "on the Amiga floppy"));
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_paths() {
        assert_eq!(split("DH0:a.tar/docs/x", b"tar"), Some(("DH0:a.tar", "docs/x")));
        assert_eq!(split("DH0:WB.ADF/", b"adf"), Some(("DH0:WB.ADF", "")));
        assert_eq!(split("DH0:a.tar", b"tar"), None);
    }

    #[test]
    fn reads_octal() {
        assert_eq!(octal(b"00000001750\0"), 1000);
        assert_eq!(octal(b"  17 "), 15);
    }
}
