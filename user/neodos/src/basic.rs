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
}

static mut PROGRAM: [u8; 8192] = [0; 8192];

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
    let mut copy = [0u8; 160];
    if core::ptr::eq(text, arg) {
        // Keep the line apart from the shell's own buffer.
        let k = arg.len().min(copy.len());
        copy[..k].copy_from_slice(&arg.as_bytes()[..k]);
        text = core::str::from_utf8(&copy[..k]).unwrap_or("");
    }
    let mut b = match neo_basic::Basic::new(text) {
        Ok(b) => b,
        Err(e) => {
            println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
            return;
        }
    };
    let mut host = DosHost { shell, hist, depth };
    if let Err(e) = b.run(&mut host) {
        println!();
        println!("Neo BASIC: {} ({} {})", tr(e.serbian(), e.what), tr("red", "line"), e.line);
    }
}
