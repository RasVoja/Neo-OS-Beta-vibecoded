//! `BASIC` (step 865): Neo BASIC from neo-basic.library inside Neo DOS.
//! `BASIC <file>` runs a program file, `BASIC <statements>` runs one line
//! (`BASIC FOR I=1 TO 3: PRINT I: NEXT`). `DOS "…"` in a program runs a
//! Neo DOS command, `LUX "…"` a program's action: the same library gives
//! any Neo program its macros.
//!
//! Inspired by: ARexx in every Amiga program (1987), VBA (Microsoft,
//! 1993), SuperBASIC (Sinclair QL, 1984).

use crate::{command, tr, History, Shell};
use neo_rt::{print, println};

struct DosHost<'a> {
    shell: &'a mut Shell,
    hist: &'a History,
    depth: u8,
}

impl neo_basic::Host for DosHost<'_> {
    fn print(&mut self, text: &str) {
        print!("{}", text);
    }

    fn dos(&mut self, cmd: &str) -> i64 {
        let mut copy = [0u8; 120];
        let k = cmd.len().min(120);
        copy[..k].copy_from_slice(&cmd.as_bytes()[..k]);
        let cmd = core::str::from_utf8(&copy[..k]).unwrap_or("");
        command(self.shell, self.hist, cmd, self.depth + 1).unwrap_or(0)
    }

    fn lux(&mut self, words: &str) -> i64 {
        crate::libapis::lux(self.shell, self.hist, words);
        0
    }

    /// Step 260: files through the shell's volumes (BOOT:, DH0:, RAM:...).
    fn file_read(&mut self, path: &str, offset: u64, buf: &mut [u8]) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        let Ok(f) = neo_rt::open(crate::VOLUMES[v].1, rel) else { return neo_basic::FILE_NOT_FOUND };
        let r = neo_rt::read(f, buf, offset).map_or(neo_basic::FILE_DENIED, |k| k as i64);
        crate::close_after(f, r)
    }

    fn file_size(&mut self, path: &str) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        let Ok(f) = neo_rt::open(crate::VOLUMES[v].1, rel) else { return neo_basic::FILE_NOT_FOUND };
        let r = neo_rt::file_size(f).map_or(neo_basic::FILE_DENIED, |k| k as i64);
        crate::close_after(f, r)
    }

    /// The disk writes whole files, so adding reads the file first: a
    /// channel's file can grow to about 8 KiB.
    fn file_write(&mut self, path: &str, data: &[u8], append: bool) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        let dir = crate::VOLUMES[v].1;
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(FILE) };
        let name = rel.len();
        if name + data.len() > buf.len() {
            return neo_basic::FILE_FULL;
        }
        buf[..name].copy_from_slice(rel.as_bytes());
        let mut n = name;
        if append {
            n += crate::envver::read_small(dir, rel, &mut buf[name..]);
        }
        if n + data.len() > buf.len() {
            return neo_basic::FILE_FULL;
        }
        buf[n..n + data.len()].copy_from_slice(data);
        n += data.len();
        neo_rt::put(dir, &buf[..n], name).map_or(neo_basic::FILE_DENIED, |_| 0)
    }

    fn file_delete(&mut self, path: &str) -> i64 {
        let Some((v, rel)) = self.shell.resolve(path) else { return neo_basic::FILE_NOT_FOUND };
        neo_rt::remove(crate::VOLUMES[v].1, rel).map_or(neo_basic::FILE_NOT_FOUND, |_| 0)
    }

    /// Step 260: INPUT reads a line from the keyboard, as ASK does.
    fn read_line(&mut self, buf: &mut [u8]) -> i64 {
        let mut line = [0u8; crate::LINE_MAX];
        let mut h = crate::History {
            lines: [[0; crate::LINE_MAX]; crate::HISTORY],
            lens: [0; crate::HISTORY],
            count: 0,
            next: 0,
        };
        let got = crate::read_line(crate::keys(), &mut line, &mut h).unwrap_or("");
        let k = got.len().min(buf.len());
        buf[..k].copy_from_slice(&got.as_bytes()[..k]);
        k as i64
    }

    /// Step 261: the wall clock in the zone set with TZ (UTC without one).
    fn now(&mut self) -> u64 {
        let utc = neo_rt::clock();
        let off = crate::nettools::offset(utc).map_or(0, |o| o.0);
        utc.saturating_add_signed(off)
    }
}

static mut PROGRAM: [u8; 8192] = [0; 8192];
/// Step 260: a channel's file while PRINT # adds to it (name, then contents).
static mut FILE: [u8; 8192] = [0; 8192];

pub fn basic(shell: &mut Shell, hist: &History, arg: &str, depth: u8) {
    let arg = arg.trim();
    if arg.is_empty() {
        println!(
            "{}",
            tr(
                "Neo BASIC (neo-basic.library): BASIC <fajl> pušta program, BASIC <naredbe> jedan red. Primer: BASIC FOR I=1 TO 3: PRINT I: NEXT",
                "Neo BASIC (neo-basic.library): BASIC <file> runs a program, BASIC <statements> one line. Example: BASIC FOR I=1 TO 3: PRINT I: NEXT"
            )
        );
        return;
    }
    // A file when the word names one, otherwise the line itself.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(PROGRAM) };
    let first = arg.split(' ').next().unwrap_or("");
    let mut text = arg;
    if !first.contains('"') {
        if let Some((v, path)) = shell.resolve(first) {
            let n = crate::envver::read_small(crate::VOLUMES[v].1, path, buf);
            if n > 0 {
                text = core::str::from_utf8(&buf[..n]).unwrap_or("");
            }
        }
    }
    // Step 258: one Neo BASIC at a time (its machine and buffers are
    // static); BASIC from inside a BASIC program's DOS "…" is refused.
    if unsafe { BUSY } {
        println!("{}", tr("Neo BASIC već radi.", "Neo BASIC is already running."));
        return;
    }
    let copy = unsafe { &mut *core::ptr::addr_of_mut!(LINE) };
    if core::ptr::eq(text, arg) {
        // Keep the line apart from the shell's own buffer.
        let k = arg.len().min(copy.len());
        copy[..k].copy_from_slice(&arg.as_bytes()[..k]);
        text = core::str::from_utf8(&copy[..k]).unwrap_or("");
    }
    // Both buffers are static, so the program text lives as long as needed.
    let text: &'static str = unsafe { &*(text as *const str) };
    if let Err(e) = load(text) {
        println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
        return;
    }
    // Safe: `load` just filled it, and BUSY keeps anyone else out.
    let b = unsafe { (*core::ptr::addr_of_mut!(MACHINE)).assume_init_mut() };
    unsafe { BUSY = true };
    // Step 261: PRINT_USING and FDEC$ write 1.234,50 in Serbian, DATE$
    // and DAY$ give Serbian words.
    b.serbian(crate::dos_lang() >= 2);
    let mut host = DosHost { shell, hist, depth };
    let r = b.run(&mut host);
    unsafe { BUSY = false };
    if let Err(e) = r {
        println!();
        println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
    }
}

/// Step 258: the Neo BASIC machine lives here, not on the stack, which
/// is left for procedures calling procedures (programs have 64 KiB).
static mut MACHINE: core::mem::MaybeUninit<neo_basic::Basic<'static>> = core::mem::MaybeUninit::uninit();
static mut BUSY: bool = false;
/// A one-line program, apart from the shell's own line.
static mut LINE: [u8; 160] = [0; 160];

/// Builds the machine for `text` in MACHINE; its own frame is gone before
/// the program runs.
#[inline(never)]
fn load(text: &'static str) -> Result<(), neo_basic::Error> {
    let b = neo_basic::Basic::new(text)?;
    unsafe { (*core::ptr::addr_of_mut!(MACHINE)).write(b) };
    Ok(())
}
