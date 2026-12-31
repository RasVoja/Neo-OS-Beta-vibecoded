//! Back where you were (step 1418, first part; Neo Zen 8: your work,
//! your time and your focus).
//!
//! - Every document open in Quill's window is written down in
//!   `DH0:system/session.list` with its cursor place, and taken off the
//!   list when the window closes. A crash, a power cut or a hard reset
//!   leaves the list behind, so at the next start Neo DOS says what was
//!   open, and `SESSION BACK` (SR `SESIJA NAZAD`) opens it again with the
//!   cursor where it was. `SESSION` shows the list, `SESSION FORGET`
//!   (`SESIJA ZABORAVI`) clears it.
//! - Text not yet saved is kept every 5 seconds (a book of 300 pages:
//!   every 20) beside the file as
//!   `<file>.neo-keep`, never over the file. Saving removes the copy;
//!   opening a file that has one brings the kept text back, marked as
//!   changed, and the file itself stays as it was until you save.
//!
//! End user: nothing is lost when the power goes. Power user: the list
//! is plain text (`QUILL <file> <byte>` a line); the keep copy is the
//! whole text, so `TYPE <file>.neo-keep` shows it.
//!
//! Inspired by: the Mac's Resume (Apple, OS X Lion, 2011), Word's
//! AutoRecover (Microsoft, 1997), the Vim swap file (1991), the Amiga's
//! snapshot of window places (Workbench, 1985).

use crate::{tr, Shell, Txt, DH0, VOLUMES};
use neo_rt::println;

const LIST: &str = "system/session.list";
const MOST: usize = 8;
const LINE: usize = 120;

/// The list as it is on the disk: up to 8 lines `QUILL <file> <byte>`.
struct Entries {
    line: [[u8; LINE]; MOST],
    len: [usize; MOST],
    n: usize,
}

impl Entries {
    fn load(shell: &Shell) -> Entries {
        let mut e = Entries { line: [[0; LINE]; MOST], len: [0; MOST], n: 0 };
        let mut buf = [0u8; MOST * (LINE + 1)];
        let mut p = Txt::new();
        p.push("DH0:");
        p.push(LIST);
        let Some(n) = shell.read_all(p.as_str(), &mut buf) else { return e };
        let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
        for l in text.lines() {
            let l = l.trim();
            if !l.is_empty() && l.len() <= LINE && e.n < MOST {
                e.line[e.n][..l.len()].copy_from_slice(l.as_bytes());
                e.len[e.n] = l.len();
                e.n += 1;
            }
        }
        e
    }
    fn get(&self, k: usize) -> &str {
        core::str::from_utf8(&self.line[k][..self.len[k]]).unwrap_or("")
    }
    /// The file of line `k` and its cursor byte.
    fn parts(&self, k: usize) -> (&str, &str, usize) {
        let l = self.get(k);
        let mut w = l.split(' ');
        let kind = w.next().unwrap_or("");
        let file = w.next().unwrap_or("");
        let at = w.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        (kind, file, at)
    }
    fn remove_file(&mut self, file: &str) {
        let mut k = 0;
        while k < self.n {
            if self.parts(k).1.eq_ignore_ascii_case(file) {
                self.line.copy_within(k + 1..self.n, k);
                self.len.copy_within(k + 1..self.n, k);
                self.n -= 1;
            } else {
                k += 1;
            }
        }
    }
    fn save(&self, shell: &Shell) {
        let mut out = [0u8; MOST * (LINE + 1)];
        let mut m = 0;
        for k in 0..self.n {
            let l = &self.line[k][..self.len[k]];
            out[m..m + l.len()].copy_from_slice(l);
            m += l.len();
            out[m] = b'\n';
            m += 1;
        }
        if m == 0 {
            let _ = neo_rt::remove(VOLUMES[DH0].1, LIST);
        } else {
            let mut p = Txt::new();
            p.push("DH0:");
            p.push(LIST);
            shell.put_quiet(p.as_str(), &out[..m]);
        }
    }
}

/// `file` with its volume in front (`DH0:notes/a.md`), as the list keeps it.
pub fn full_name(shell: &Shell, file: &str) -> Txt {
    let mut t = Txt::new();
    match shell.resolve(file) {
        Some((v, path)) => {
            t.push(VOLUMES[v].0);
            t.push(":");
            t.push(path);
        }
        None => t.push(file),
    }
    t
}

/// Quill opened `file`: on the list, with the cursor at byte `at`. A
/// name with a space is not kept (the list is split at spaces).
pub fn opened(shell: &Shell, file: &str, at: usize) {
    let name = full_name(shell, file);
    let name = name.as_str();
    if name.contains(' ') || name.len() > LINE - 20 || !present_dh0() {
        return;
    }
    let mut e = Entries::load(shell);
    e.remove_file(name);
    if e.n == MOST {
        e.line.copy_within(1..MOST, 0);
        e.len.copy_within(1..MOST, 0);
        e.n -= 1;
    }
    let mut l = Txt::new();
    l.push("QUILL ");
    l.push(name);
    l.push(" ");
    let mut d = [0u8; 20];
    l.push(crate::bridges::num(at as u64, &mut d));
    let s = l.as_str();
    e.line[e.n][..s.len()].copy_from_slice(s.as_bytes());
    e.len[e.n] = s.len();
    e.n += 1;
    e.save(shell);
}

/// Quill closed `file` the normal way: off the list.
pub fn closed(shell: &Shell, file: &str) {
    if !present_dh0() {
        return;
    }
    let name = full_name(shell, file);
    let mut e = Entries::load(shell);
    let before = e.n;
    e.remove_file(name.as_str());
    if e.n != before {
        e.save(shell);
    }
}

/// Where the cursor was in `file` the last time, if it is on the list.
pub fn cursor(shell: &Shell, file: &str) -> Option<usize> {
    let name = full_name(shell, file);
    let e = Entries::load(shell);
    (0..e.n).map(|k| e.parts(k)).find(|p| p.1.eq_ignore_ascii_case(name.as_str())).map(|p| p.2)
}

/// How many documents were left open by a crash (for LIGHTS, step 1424).
pub fn left_open(shell: &Shell) -> usize {
    if !present_dh0() {
        return 0;
    }
    Entries::load(shell).n
}

fn present_dh0() -> bool {
    let mut b = [0u8; 4];
    neo_rt::list(VOLUMES[DH0].1, 0, &mut b).is_ok()
}

/// The keep copy's name: the file's with `.neo-keep` added.
pub fn keep_name(file: &str) -> Txt {
    let mut t = Txt::new();
    t.push(file);
    t.push(".neo-keep");
    t
}

/// Writes the unsaved text beside the file (never over it).
pub fn keep(shell: &Shell, file: &str, text: &[u8]) -> bool {
    shell.put_quiet(keep_name(file).as_str(), text)
}

/// The text was saved: the keep copy goes.
pub fn kept_done(shell: &Shell, file: &str) {
    let k = keep_name(file);
    if let Some((v, path)) = shell.resolve(k.as_str()) {
        let _ = neo_rt::remove(VOLUMES[v].1, path);
    }
}

/// At the start of Neo DOS: what was open when Neo stopped without
/// closing it.
pub fn at_start(shell: &Shell) {
    if !present_dh0() {
        return;
    }
    let e = Entries::load(shell);
    if e.n == 0 {
        return;
    }
    println!(
        "{} {} {}",
        tr("Prošli put je ostalo otvoreno:", "Left open last time:"),
        e.n,
        tr(
            "dokumenata. SESIJA NAZAD ih vraća gde si stao, SESIJA ZABORAVI briše spisak.",
            "documents. SESSION BACK brings them back where you were, SESSION FORGET clears the list."
        )
    );
}

/// `SESSION [BACK|FORGET]`.
pub fn command(shell: &Shell, arg: &str) {
    let w = arg.trim();
    let e = Entries::load(shell);
    let is = |names: &[&str]| names.iter().any(|n| w.eq_ignore_ascii_case(n));
    if is(&["forget", "zaboravi"]) {
        let n = e.n;
        let _ = neo_rt::remove(VOLUMES[DH0].1, LIST);
        println!("{} {}", tr("Spisak sesije obrisan, stavki:", "The session list is cleared, entries:"), n);
        return;
    }
    if is(&["back", "nazad"]) {
        if e.n == 0 {
            println!("{}", tr("Nema ničega za vraćanje.", "Nothing to bring back."));
            return;
        }
        // Quill opens one window at a time: the newest comes back first,
        // the others when it closes.
        for k in (0..e.n).rev() {
            let (_, file, _) = e.parts(k);
            let mut l = Txt::new();
            l.push("QUILL OPEN ");
            l.push(file);
            crate::bridges::queue(l.as_str());
        }
        println!("{} {}", tr("Vraćam dokumenata:", "Bringing back documents:"), e.n);
        return;
    }
    if !w.is_empty() {
        println!("SESSION [BACK|FORGET]  (SESIJA [NAZAD|ZABORAVI])");
        return;
    }
    if e.n == 0 {
        println!(
            "{}",
            tr("Sesija je prazna: ništa nije ostalo otvoreno.", "The session is empty: nothing was left open.")
        );
    }
    for k in 0..e.n {
        let (_, file, at) = e.parts(k);
        println!("  {} ({} {})", file, tr("kursor na bajtu", "cursor at byte"), at);
    }
    println!("SESSION BACK | SESSION FORGET");
}
