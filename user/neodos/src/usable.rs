//! Usability and speed, first parts of steps 919 to 921 and 923
//! (docs/ROADMAP-1.0.md, "fast, forgiving and quiet"; step 922 lives in
//! EFFECTS and the desk's effects).
//!
//! - 919 `SPEED`, `SPEED BUDGET`: how long the start took (firmware, the
//!   kernel, the desk with Neo DOS, the Neo DOS prompt), against the limits
//!   in `BOOT:s/speed-budget` (from `scripts/speed-budget.txt`, the file
//!   the CI boot test checks too). Over a limit says so.
//! - 920 `UNDO`, `REDO` (Win+U, Win+R on the desk): the system undo list.
//!   RENAME and MOVE of one file, DELETE (back from the Bin) and SETENV
//!   SAVE (the value before) go on it; `UNDO LIST` shows it. Not Win+Z:
//!   Z and Y swap places between the Serbian and the English keyboard.
//! - 921 `FIND ALL <word>` (Win+Space): one search over Neo DOS commands,
//!   help topics, Settings pages and the files of BOOT:, DH0: and RAM: by
//!   name, grouped *Open it*, *Do it*, *Learn it*. Latin, Cyrillic and
//!   words without diacritics find the same thing (trazi = traži = тражи).
//!   Only local; the web is never asked.
//! - 923 `WHATNOW` (SR `STASAD`): the last error in one calm sentence, one
//!   big suggested action (`WHATNOW DO` does it), other options and the
//!   details; the desk shows it as a notification. `WHATNOW LIST` is the
//!   catalogue in both languages.
//!
//! The windows (the speed tab on the Tester's desk, the search box, the
//! *What now?* window) come with the Neo Kit window of steps 617 to 619;
//! today the desk's notification, the menus and Neo DOS show them.
//!
//! Inspired by: Chrome's and Firefox's performance budgets (2010s), the
//! Amiga's quick boot (1985); Mac OS Undo (Apple, 1984), Windows Explorer's
//! undo (1995); Spotlight (Apple, 2005), KRunner (KDE, 2008), Amiga
//! `SEARCH` (1985); the Mac OS X error sheets (2001), GNOME's error
//! dialogs with one main action (HIG, 2004), the Amiga requester (1985).

use crate::{close_after, tr, var_value, History, Shell, Txt, DH0, VOLUMES};
use core::sync::atomic::{AtomicU64, Ordering};
use neo_rt::{print, println};

// --- 919: the speed budget ---

/// Ticks (100 a second) when the Neo DOS prompt first showed.
static PROMPT_TICKS: AtomicU64 = AtomicU64::new(0);

/// Called once, before the first prompt.
pub fn prompt_ready() {
    let (t, hz) = crate::ticks();
    PROMPT_TICKS.store(t * 1000 / hz.max(1) + 1, Ordering::Relaxed);
}

/// The numbers BOOTLOG keeps (step 444): (the kernel up, the desk and
/// Neo DOS started, firmware and boot loader), in milliseconds.
fn boot_times() -> (Option<u64>, Option<u64>, Option<u64>) {
    let (mut kernel, mut desk, mut before) = (None, None, None);
    let mut chunk = [0u8; 512];
    let mut line = [0u8; 256];
    let (mut len, mut offset) = (0usize, 0u64);
    let mut take = |l: &[u8]| {
        let Ok(t) = core::str::from_utf8(l) else { return };
        let Some(rest) = t.strip_prefix("Boot time: ") else { return };
        let Some((what, after)) = rest.split_once(" after ") else { return };
        let ms = after.split(' ').next().and_then(|n| n.parse::<u64>().ok());
        if what.starts_with("the kernel") {
            kernel = ms;
        } else if what.starts_with("the desk") {
            desk = ms;
        }
        if let Some(fw) = after.split("boot loader ").nth(1) {
            let fw = fw.trim_end_matches(|c| c == ')' || c == '.' || c == 's').trim();
            if let Some((s, d)) = fw.split_once('.') {
                if let (Ok(s), Ok(d)) = (s.trim().parse::<u64>(), d.trim().parse::<u64>()) {
                    before = Some(s * 1000 + d * 100);
                }
            }
        }
    };
    while let Ok(n) = neo_rt::read_log(crate::KEYBOARD, &mut chunk, offset) {
        if n == 0 {
            break;
        }
        offset += n as u64;
        for &b in &chunk[..n] {
            if b == b'\n' {
                take(&line[..len]);
                len = 0;
            } else if len < line.len() && b != b'\r' {
                line[len] = b;
                len += 1;
            }
        }
    }
    (kernel, desk, before)
}

/// The limits: `name ms` a line, # starts a remark.
pub fn budget(name: &str) -> Option<u64> {
    let mut buf = [0u8; 1024];
    let n = crate::envver::read_small(VOLUMES[0].1, "s/speed-budget", &mut buf);
    let text = core::str::from_utf8(&buf[..n]).ok()?;
    text.lines().filter(|l| !l.trim_start().starts_with('#')).find_map(|l| {
        let mut w = l.split_whitespace();
        (w.next()? == name).then(|| w.next()?.parse().ok())?
    })
}

/// Step 1205: where every start's times wait for SPEED HISTORY.
const SPEED_LOG: &str = "DH0:system/speed.log";

/// Step 1205: this start's times go to DH0:system/speed.log (the last 12).
pub fn record_start(shell: &Shell) {
    let (_, desk, _) = boot_times();
    let prompt = PROMPT_TICKS.load(Ordering::Relaxed).checked_sub(1);
    let (Some(desk), Some(prompt)) = (desk, prompt) else { return };
    let mut old = [0u8; 1024];
    let n = shell.read_all(SPEED_LOG, &mut old).unwrap_or(0);
    let text = core::str::from_utf8(&old[..n]).unwrap_or("");
    let mut out = [0u8; 1100];
    let mut len = 0;
    let lines = text.lines().filter(|l| !l.is_empty()).count();
    for l in text.lines().filter(|l| !l.is_empty()).skip(lines.saturating_sub(11)) {
        out[len..len + l.len()].copy_from_slice(l.as_bytes());
        len += l.len();
        out[len] = b'\n';
        len += 1;
    }
    let (y, mo, d, h, mi, _) = crate::from_unix(neo_rt::clock());
    let mut line = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut line,
        format_args!("{:04}-{:02}-{:02} {:02}:{:02} {} {}\n", y, mo, d, h, mi, desk, prompt),
    );
    let l = line.as_str().as_bytes();
    out[len..len + l.len()].copy_from_slice(l);
    len += l.len();
    shell.put_quiet(SPEED_LOG, &out[..len]);
}

/// SPEED HISTORY (step 1205): the last starts on this computer, and
/// whether the newest is slower than the ones before.
pub fn speed_history(shell: &Shell) {
    let mut b = [0u8; 1100];
    let n = shell.read_all(SPEED_LOG, &mut b).unwrap_or(0);
    let text = core::str::from_utf8(&b[..n]).unwrap_or("");
    println!(
        "{}",
        tr(
            "Brzina starta na ovom računaru (DH0:system/speed.log):",
            "Start speed on this computer (DH0:system/speed.log):"
        )
    );
    let (mut sum, mut count, mut last) = (0u64, 0u64, 0u64);
    for l in text.lines().filter(|l| !l.is_empty()) {
        let w: [&str; 4] = {
            let mut it = l.split_whitespace();
            [it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or("")]
        };
        let ms: u64 = w[3].parse().unwrap_or(0);
        println!("  {} {}  {:>6} ms", w[0], w[1], ms);
        if last > 0 {
            sum += last;
            count += 1;
        }
        last = ms;
    }
    if last == 0 {
        println!(
            "{}",
            tr(
                "  još nema zapisanih startova (DH0: treba da postoji).",
                "  no starts kept yet (DH0: has to be there)."
            )
        );
        return;
    }
    if count > 0 {
        let avg = sum / count;
        if last > avg + avg / 5 {
            println!(
                "{} {} ms {} {} ms: {}",
                tr("Poslednji start", "The last start"),
                last,
                tr("sporiji je od proseka", "is slower than the average"),
                avg,
                tr("pogledaj STARTUP i SPEED.", "see STARTUP and SPEED.")
            );
        } else {
            println!(
                "{} {} ms, {} {} ms.",
                tr("Poslednji", "Last"),
                last,
                tr("prosek ranijih", "the earlier average"),
                avg
            );
        }
    }
}

pub fn speed(shell: &Shell, arg: &str) {
    let a = arg.trim();
    let check =
        a.eq_ignore_ascii_case("budget") || a.eq_ignore_ascii_case("budzet") || a.eq_ignore_ascii_case("budžet");
    if !a.is_empty() && !check {
        println!("SPEED [BUDGET]  (BRZINA)");
        return;
    }
    let (kernel, desk, before) = boot_times();
    let prompt = PROMPT_TICKS.load(Ordering::Relaxed).checked_sub(1);
    println!("{}", tr("Brzina starta (korak 919):", "Start speed (step 919):"));
    // Step 1660: a book of 300 pages opens in Quill, measured now.
    let quill = if check { crate::quillbig::stats(shell, None).map(|s| s.open() as u64) } else { None };
    let rows: [(&str, (&str, &str), Option<u64>); 5] = [
        ("firmware_ms", ("firmver i učitavač", "firmware and loader"), before),
        ("kernel_ms", ("jezgro spremno", "kernel up"), kernel),
        ("desk_ms", ("radna površina i Neo DOS", "the desk and Neo DOS"), desk),
        ("prompt_ms", ("Neo DOS čeka naredbu", "Neo DOS prompt"), prompt),
        ("quill_ms", ("Pero otvara 300 strana", "Quill opens 300 pages"), quill),
    ];
    let mut over = 0;
    for (key, (sr, en), ms) in rows {
        if key == "quill_ms" && ms.is_none() {
            continue;
        }
        print!("  {:<28}", tr(sr, en).as_str());
        match ms {
            Some(ms) => print!(" {:>6} ms", ms),
            None => print!(" {:>9}", "?"),
        }
        if check {
            match (budget(key), ms) {
                (Some(lim), Some(ms)) if ms > lim => {
                    over += 1;
                    print!("  {} {} ms", tr("PREKO granice", "OVER the limit"), lim);
                }
                (Some(lim), Some(_)) => print!("  {} {} ms", tr("u granici", "within"), lim),
                _ => {}
            }
        }
        println!();
    }
    if check {
        if over == 0 {
            println!("{}", tr("Budžet brzine: sve u granici.", "Speed budget: all within the limits."));
        } else {
            println!(
                "{} {}",
                over,
                tr("preko granice (BOOT:s/speed-budget).", "over the limit (BOOT:s/speed-budget).")
            );
        }
    } else {
        println!(
            "{}",
            tr(
                "SPEED BUDGET poredi sa granicama; ključ do ekrana i otvaranje prozora meri CI.",
                "SPEED BUDGET compares with the limits; key to screen and window open are measured by the CI."
            )
        );
    }
}

// --- 920: the system undo list ---

const DEPTH: usize = 12;
const PATH: usize = 100;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    None,
    /// a renamed (or moved) to b.
    Rename,
    /// a went to the Bin.
    Delete,
    /// Setting a was b (b empty: there was none).
    Setting,
}

#[derive(Clone, Copy)]
struct Step {
    kind: Kind,
    a: [u8; PATH],
    an: u8,
    b: [u8; PATH],
    bn: u8,
}

const EMPTY: Step = Step { kind: Kind::None, a: [0; PATH], an: 0, b: [0; PATH], bn: 0 };

impl Step {
    fn new(kind: Kind, a: &str, b: &str) -> Step {
        let mut s = EMPTY;
        s.kind = kind;
        let (an, bn) = (a.len().min(PATH), b.len().min(PATH));
        s.a[..an].copy_from_slice(&a.as_bytes()[..an]);
        s.b[..bn].copy_from_slice(&b.as_bytes()[..bn]);
        (s.an, s.bn) = (an as u8, bn as u8);
        s
    }
    fn a(&self) -> &str {
        core::str::from_utf8(&self.a[..self.an as usize]).unwrap_or("")
    }
    fn b(&self) -> &str {
        core::str::from_utf8(&self.b[..self.bn as usize]).unwrap_or("")
    }
}

struct Stack {
    s: [Step; DEPTH],
    n: usize,
}

impl Stack {
    fn push(&mut self, st: Step) {
        if self.n == DEPTH {
            self.s.copy_within(1.., 0);
            self.n -= 1;
        }
        self.s[self.n] = st;
        self.n += 1;
    }
    fn pop(&mut self) -> Option<Step> {
        self.n = self.n.checked_sub(1)?;
        Some(self.s[self.n])
    }
}

static mut UNDO: Stack = Stack { s: [EMPTY; DEPTH], n: 0 };
static mut REDO: Stack = Stack { s: [EMPTY; DEPTH], n: 0 };
/// While UNDO or REDO run the commands, nothing new is recorded.
static REPLAY: AtomicU64 = AtomicU64::new(0);

fn undo_stack() -> &'static mut Stack {
    // Safe: only the one thread of Neo DOS uses the lists.
    unsafe { &mut *core::ptr::addr_of_mut!(UNDO) }
}
fn redo_stack() -> &'static mut Stack {
    unsafe { &mut *core::ptr::addr_of_mut!(REDO) }
}

fn record(st: Step) {
    if REPLAY.load(Ordering::Relaxed) == 0 {
        undo_stack().push(st);
        redo_stack().n = 0;
    }
}

fn exists(shell: &Shell, name: &str) -> bool {
    shell.open(name).map(|f| close_after(f, ())).is_some()
}

/// The two names of `RENAME a b` or `MOVE a b` (FORCE left out).
fn two(arg: &str) -> Option<(&str, &str)> {
    let (a, b) = arg.trim().split_once(' ')?;
    let (b, _) = crate::strip_force(b.trim());
    let b = b.trim();
    (!a.contains(['*', '?']) && !b.is_empty() && !b.contains(' ')).then_some((a.trim(), b))
}

/// After RENAME or MOVE: on the list when it happened.
pub fn after_rename(shell: &Shell, arg: &str) {
    if let Some((a, b)) = two(arg) {
        // MOVE to a folder ("dh0:docs/") keeps the name.
        let mut to = [0u8; PATH];
        let b = if b.ends_with('/') || b.ends_with(':') {
            let base = a.rsplit(['/', ':']).next().unwrap_or(a);
            let n = (b.len() + base.len()).min(PATH);
            to[..b.len().min(PATH)].copy_from_slice(&b.as_bytes()[..b.len().min(PATH)]);
            to[b.len().min(PATH)..n].copy_from_slice(&base.as_bytes()[..n - b.len().min(PATH)]);
            core::str::from_utf8(&to[..n]).unwrap_or(b)
        } else {
            b
        };
        if exists(shell, b) && !exists(shell, a) {
            record(Step::new(Kind::Rename, a, b));
            // Step 1202: undo you can see.
            if REPLAY.load(Ordering::Relaxed) == 0 {
                println!("{}", tr("(UNDO ili Win+U vraća staro ime.)", "(UNDO or Win+U brings the old name back.)"));
            }
        }
    }
}

/// After DELETE of one file on DH0: that went to the Bin.
pub fn after_delete(shell: &Shell, arg: &str) {
    let (name, _) = crate::strip_force(arg.trim());
    let name = name.trim();
    if name.is_empty() || name.contains(['*', '?']) || exists(shell, name) {
        return;
    }
    let Some((v, path)) = shell.resolve(name) else { return };
    if v != DH0 {
        return;
    }
    let mut b = [0u8; 100];
    let bin = crate::bin_path(&mut b, VOLUMES[v].0, path);
    if exists(shell, bin) {
        record(Step::new(Kind::Delete, path, ""));
    }
}

/// Before SETENV SAVE: the value it had.
pub fn before_setenv(arg: &str) {
    let (rest, save) = crate::strip_save(arg);
    if !save {
        return;
    }
    let Some(name) = rest.split_whitespace().next() else { return };
    let old = var_value(name.as_bytes()).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("");
    record(Step::new(Kind::Setting, name, old));
}

/// Runs `line` as a command, with nothing recorded.
fn replay(shell: &mut Shell, hist: &History, line: &str) {
    REPLAY.fetch_add(1, Ordering::Relaxed);
    let _ = crate::command(shell, hist, line, 1);
    REPLAY.fetch_sub(1, Ordering::Relaxed);
}

fn say(st: &Step, redo: bool) {
    let (sr, en) = match (st.kind, redo) {
        (Kind::Rename, false) => ("vraćam ime", "renaming back"),
        (Kind::Rename, true) => ("opet preimenujem", "renaming again"),
        (Kind::Delete, false) => ("vraćam iz Korpe", "back from the Bin"),
        (Kind::Delete, true) => ("opet brišem", "deleting again"),
        (Kind::Setting, false) => ("vraćam podešavanje", "the setting as it was"),
        (Kind::Setting, true) => ("opet podešavanje", "the setting again"),
        (Kind::None, _) => ("", ""),
    };
    println!("{} {}: {} {}", if redo { "REDO" } else { "UNDO" }, tr(sr, en).as_str(), st.a(), st.b());
}

/// UNDO [LIST]: takes the last change back (Win+U).
pub fn undo(shell: &mut Shell, hist: &History, arg: &str) {
    if arg.trim().eq_ignore_ascii_case("list") || arg.trim().eq_ignore_ascii_case("lista") {
        let u = undo_stack();
        if u.n == 0 {
            println!("{}", tr("Spisak za poništavanje je prazan.", "The undo list is empty."));
        }
        for (k, st) in u.s[..u.n].iter().enumerate().rev() {
            let what = match st.kind {
                Kind::Rename => tr("preimenovano", "renamed"),
                Kind::Delete => tr("obrisano (u Korpi)", "deleted (in the Bin)"),
                Kind::Setting => tr("podešavanje", "setting"),
                Kind::None => Txt::new(),
            };
            println!("  {:>2}. {} {} {}", u.n - k, what.as_str(), st.a(), st.b());
        }
        println!("{}", tr("Win+U poništi, Win+R ponovi.", "Win+U undo, Win+R redo."));
        return;
    }
    let Some(st) = undo_stack().pop() else {
        println!(
            "{}",
            tr(
                "Nema šta da se poništi (UNDO LIST). U programima i dalje radi njihovo Ctrl+Z.",
                "Nothing to undo (UNDO LIST). Inside programs their own Ctrl+Z still works."
            )
        );
        return;
    };
    say(&st, false);
    let mut line = Txt::new();
    match st.kind {
        Kind::Rename => {
            line.push("rename ");
            line.push(st.b());
            line.push(" ");
            line.push(st.a());
        }
        Kind::Delete => {
            line.push("restore ");
            line.push(st.a());
        }
        Kind::Setting if st.bn == 0 => {
            line.push("unsetenv save ");
            line.push(st.a());
        }
        Kind::Setting => {
            // The value it has now goes on the redo list.
            let now = var_value(st.a().as_bytes()).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("");
            redo_stack().push(Step::new(Kind::Setting, st.a(), now));
            line.push("setenv save ");
            line.push(st.a());
            line.push(" ");
            line.push(st.b());
            replay(shell, hist, line.as_str());
            return;
        }
        Kind::None => return,
    }
    if st.kind == Kind::Setting {
        redo_stack().push(Step::new(Kind::Setting, st.a(), ""));
    } else {
        redo_stack().push(st);
    }
    replay(shell, hist, line.as_str());
}

/// REDO: does again what UNDO took back (Win+R).
pub fn redo(shell: &mut Shell, hist: &History) {
    let Some(st) = redo_stack().pop() else {
        println!("{}", tr("Nema šta da se ponovi.", "Nothing to redo."));
        return;
    };
    say(&st, true);
    let mut line = Txt::new();
    match st.kind {
        Kind::Rename => {
            line.push("rename ");
            line.push(st.a());
            line.push(" ");
            line.push(st.b());
        }
        Kind::Delete => {
            line.push("delete dh0:");
            line.push(st.a());
        }
        Kind::Setting if st.bn == 0 => {
            line.push("unsetenv save ");
            line.push(st.a());
        }
        Kind::Setting => {
            line.push("setenv save ");
            line.push(st.a());
            line.push(" ");
            line.push(st.b());
        }
        Kind::None => return,
    }
    let old = var_value(st.a().as_bytes()).and_then(|v| core::str::from_utf8(v).ok()).unwrap_or("");
    let back = if st.kind == Kind::Setting { Step::new(Kind::Setting, st.a(), old) } else { st };
    undo_stack().push(back);
    replay(shell, hist, line.as_str());
}

// --- 921: one search across the system ---

/// Serbian Cyrillic to Latin, lower case, and the letters with marks
/// without them: trazi = traži = тражи.
fn fold(text: &str, out: &mut [u8; 128]) -> usize {
    let mut n = 0;
    let mut put = |s: &str| {
        for b in s.bytes() {
            if n < out.len() {
                out[n] = b.to_ascii_lowercase();
                n += 1;
            }
        }
    };
    for c in text.chars() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        let t = match lc {
            'č' | 'ć' | 'ч' | 'ћ' => "c",
            'š' | 'ш' => "s",
            'ž' | 'ж' => "z",
            'đ' | 'ђ' => "dj",
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'е' => "e",
            'з' => "z",
            'и' => "i",
            'ј' => "j",
            'к' => "k",
            'л' => "l",
            'љ' => "lj",
            'м' => "m",
            'н' => "n",
            'њ' => "nj",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'у' => "u",
            'ф' => "f",
            'х' => "h",
            'ц' => "c",
            'џ' => "dz",
            _ => {
                let mut b = [0u8; 4];
                put(lc.encode_utf8(&mut b));
                continue;
            }
        };
        put(t);
    }
    n
}

/// Whether `hay` holds `needle`, both folded.
pub fn finds(hay: &str, needle: &[u8]) -> bool {
    let mut h = [0u8; 128];
    let n = fold(hay, &mut h);
    !needle.is_empty() && h[..n].windows(needle.len()).any(|w| w == needle)
}

fn big_enough(dir: neo_rt::Handle, name: &str, min_kib: u64) -> bool {
    if min_kib == 0 {
        return true;
    }
    neo_rt::open(dir, name)
        .ok()
        .and_then(|f| close_after(f, neo_rt::file_size(f)).ok())
        .is_some_and(|b| b / 1024 >= min_kib)
}

fn new_enough(dir: neo_rt::Handle, name: &str, days: u64) -> bool {
    days == 0 || neo_rt::file_time(dir, name).is_ok_and(|t| neo_rt::clock().saturating_sub(t) <= days * 86400)
}

/// FIND ALL with filters only (`type:picture in:DH0:`).
fn files_by_filter(f: &Filters) {
    let mut hits = 0;
    for v in [0, DH0, 2] {
        if f.vol.is_some_and(|want| want != v) {
            continue;
        }
        let (vol, dir) = VOLUMES[v];
        let (mut buf, mut index) = ([0u8; 100], 0);
        while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
            index += 1;
            let Ok(name) = core::str::from_utf8(&buf[..n.min(100)]) else { continue };
            if name.starts_with("system/") || name.starts_with("trash/") || name.starts_with("envver/") {
                continue;
            }
            if kind_fits(f.kind, name) && big_enough(dir, name, f.min_kib) && new_enough(dir, name, f.days) && hits < 20
            {
                println!("  {}:{}", vol, name);
                hits += 1;
            }
            if index > 4000 {
                break;
            }
        }
    }
    println!("{} {}", hits, tr("fajlova odgovara filterima.", "files fit the filters."));
}

/// The edit distance of two short words (step 1228), at most 32 bytes.
fn distance(a: &[u8], b: &[u8]) -> usize {
    if a.len() > 32 || b.len() > 32 {
        return usize::MAX;
    }
    let mut row = [0usize; 33];
    for (j, r) in row.iter_mut().enumerate().take(b.len() + 1) {
        *r = j;
    }
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let here = row[j];
            let cost = usize::from(a[i - 1] != b[j - 1]);
            row[j] = (row[j] + 1).min(row[j - 1] + 1).min(prev + cost);
            prev = here;
        }
    }
    row[b.len()]
}

/// FIND ALL <word>: commands, help, Settings and files.
/// Step 1213: the filters FIND ALL understands, and the word without them.
struct Filters<'a> {
    kind: &'a str,
    min_kib: u64,
    vol: Option<usize>,
    /// Step 1213: changed in the last so many days (`new:7`).
    days: u64,
}

fn filters(arg: &str, rest: &mut crate::Txt) -> Filters<'static> {
    let mut f = Filters { kind: "", min_kib: 0, vol: None, days: 0 };
    for w in arg.split_whitespace() {
        if let Some(k) = w.strip_prefix("type:").or_else(|| w.strip_prefix("vrsta:")) {
            f.kind =
                KINDS.iter().find(|x| x.0.eq_ignore_ascii_case(k) || x.1.eq_ignore_ascii_case(k)).map_or("?", |x| x.0);
        } else if let Some(n) = w.strip_prefix("size>").or_else(|| w.strip_prefix("velicina>")) {
            let (num, unit) = n.split_at(n.find(|c: char| !c.is_ascii_digit()).unwrap_or(n.len()));
            let v = num.parse::<u64>().unwrap_or(0);
            f.min_kib = if unit.eq_ignore_ascii_case("mb") { v * 1024 } else { v };
        } else if let Some(d) = w.strip_prefix("new:").or_else(|| w.strip_prefix("novo:")) {
            f.days = d.parse::<u64>().unwrap_or(1).max(1);
        } else if let Some(v) = w.strip_prefix("in:").or_else(|| w.strip_prefix("u:")) {
            f.vol = VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(v.trim_end_matches(':')));
        } else {
            if !rest.as_str().is_empty() {
                rest.push(" ");
            }
            rest.push(w);
        }
    }
    f
}

/// The kinds for `type:` (EN, SR) and their extensions.
const KINDS: [(&str, &str, &[&str]); 5] = [
    ("picture", "slika", &["jpg", "jpeg", "png", "bmp", "gif", "iff"]),
    ("text", "tekst", &["txt", "md", "eml", "csv", "docx", "odt"]),
    ("sound", "zvuk", &["wav", "mod", "mp3", "ogg", "oga", "opus", "flac"]),
    ("video", "video", &["mp4", "mkv", "mov", "webm", "avi"]),
    ("archive", "arhiva", &["zip", "iso", "neoapp", "timetrip"]),
];

fn kind_fits(kind: &str, name: &str) -> bool {
    if kind.is_empty() {
        return true;
    }
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    KINDS.iter().any(|k| k.0 == kind && k.2.iter().any(|e| e.eq_ignore_ascii_case(ext)))
}

pub fn find_all(shell: &Shell, arg: &str) {
    // Step 1423: Win+Space answers a sum or a conversion first.
    if crate::sums::quick(arg) {
        return;
    }
    // Step 1416: words that say what you want to do get the program first.
    if let Some((what, command)) = crate::fluid::suggest(arg) {
        println!("{} {} ({}; DO {})", tr("Za to:", "For that:"), tr(what.0, what.1), command, arg.trim());
    }
    let mut plain = crate::Txt::new();
    let filt = filters(arg, &mut plain);
    let filtered = !filt.kind.is_empty() || filt.min_kib > 0 || filt.vol.is_some() || filt.days > 0;
    let word = plain.as_str().trim();
    if word.is_empty() && filtered {
        // Only filters: every file that fits them.
        files_by_filter(&filt);
        return;
    }
    if word.is_empty() {
        println!("FIND ALL <{}>  (Win+Space; NADJI SVE)", tr("reč", "word"));
        return;
    }
    let mut nb = [0u8; 128];
    let nn = fold(word, &mut nb);
    let needle = &nb[..nn];
    let mut total = 0;
    // Do it: Neo DOS commands and Settings pages.
    println!("{}", tr("Uradi:", "Do it:"));
    let mut shown = 0;
    for c in crate::COMMANDS.iter().filter(|c| finds(c, needle)).take(8) {
        print!("  {}", c);
        shown += 1;
    }
    if shown > 0 {
        println!();
    }
    total += shown;
    total += crate::prefs::find_into(needle);
    // Learn it: help topics.
    println!("{}", tr("Nauči:", "Learn it:"));
    let sr = crate::dos_lang() >= 2;
    for t in neo_rt::help::TOPICS.iter() {
        if finds(t.key, needle) || finds(t.name.0, needle) || finds(t.name.1, needle) {
            println!("  HELP {:<10} {}", t.key, if sr { t.name.0 } else { t.name.1 });
            total += 1;
        }
    }
    // Open it: files by name on BOOT:, DH0: and RAM:.
    println!("{}", tr("Otvori:", "Open it:"));
    for v in [0, DH0, 2] {
        if filt.vol.is_some_and(|want| want != v) {
            continue;
        }
        let (vol, dir) = VOLUMES[v];
        let (mut buf, mut index, mut hits) = ([0u8; 100], 0, 0);
        while let Ok(n) = neo_rt::list(dir, index, &mut buf) {
            index += 1;
            let Ok(name) = core::str::from_utf8(&buf[..n.min(100)]) else { continue };
            if name.starts_with("trash/") || name.starts_with("envver/") || name.starts_with("system/") {
                continue;
            }
            if finds(name, needle)
                && kind_fits(filt.kind, name)
                && big_enough(dir, name, filt.min_kib)
                && new_enough(dir, name, filt.days)
                && hits < 10
            {
                println!("  {}:{}", vol, name);
                hits += 1;
            }
            if index > 4000 {
                break;
            }
        }
        total += hits;
    }
    if total == 0 {
        println!("{} \"{}\".", tr("Ništa za", "Nothing for"), word);
        // Step 1228: a search that forgives: the commands one or two
        // letters away (Latin and Cyrillic are the same here).
        let mut near = 0;
        for c in crate::COMMANDS.iter() {
            let mut cb = [0u8; 128];
            let cn = fold(c, &mut cb);
            let most = if needle.len() > 5 { 2 } else { 1 };
            if distance(&cb[..cn], needle) <= most {
                if near == 0 {
                    print!("{}", tr("Možda si mislio:", "Did you mean:"));
                }
                print!(" {}", c);
                near += 1;
                if near == 6 {
                    break;
                }
            }
        }
        if near > 0 {
            println!();
        }
    } else {
        println!(
            "{} {} \"{}\" {}",
            total,
            tr("nađeno za", "found for"),
            word,
            tr("(samo na ovom računaru; mreža se ne pita).", "(on this computer only; the web is not asked).")
        );
    }
    let _ = shell;
}

// --- 923: "What now?" after an error ---

/// The last error the user saw (an index into CATALOGUE + 1).
static LAST: AtomicU64 = AtomicU64::new(0);

/// (key, what happened sr/en, the big action sr/en, its command, other
/// options sr/en).
type Entry = (
    &'static str,
    (&'static str, &'static str),
    (&'static str, &'static str),
    &'static str,
    (&'static str, &'static str),
);

const CATALOGUE: [Entry; 7] = [
    (
        "nofile",
        ("Taj fajl nije tu.", "That file is not there."),
        ("Potraži ga", "Look for it"),
        "find all",
        ("DIR, BIN (možda je u Korpi), RESTORE", "DIR, BIN (it may be in the Bin), RESTORE"),
    ),
    (
        "full",
        ("Disk je pun.", "The disk is full."),
        ("Oslobodi prostor", "Free up space"),
        "clean",
        ("EMPTYBIN, TEMP CLEAN, AVAIL", "EMPTYBIN, TEMP CLEAN, AVAIL"),
    ),
    (
        "readonly",
        ("Na taj disk se ne može pisati.", "That disk cannot be written to."),
        ("Sačuvaj na DH0:", "Save to DH0:"),
        "avail",
        ("MOUNT, COPY na stik", "MOUNT, COPY to a stick"),
    ),
    (
        "command",
        ("Neo DOS ne zna tu naredbu.", "Neo DOS does not know that command."),
        ("Potraži naredbu", "Look for the command"),
        "find all",
        ("HELP, Win+Space", "HELP, Win+Space"),
    ),
    (
        "network",
        ("Nema mreže.", "There is no network."),
        ("Poveži se", "Connect"),
        "net",
        ("WIFI, OFFLINE (možda je Dan bez mreže)", "WIFI, OFFLINE (it may be the Offline day)"),
    ),
    (
        "driver",
        ("Za ovaj uređaj nema drajvera.", "There is no driver for this device."),
        ("Pogledaj drajvere", "See the drivers"),
        "drivers",
        ("HWCHECK, DRIVERS SAVE (spisak za prijavu)", "HWCHECK, DRIVERS SAVE (a list to report)"),
    ),
    (
        "start",
        ("Program nije hteo da se pokrene.", "The program would not start."),
        ("Probaj ponovo", "Try again"),
        "tasks",
        ("GURU, BUGREPORT (prijavi grešku)", "GURU, BUGREPORT (report a bug)"),
    ),
];

/// Notes the error the user just saw, by its key.
pub fn happened(key: &str) {
    if let Some(i) = CATALOGUE.iter().position(|e| e.0 == key) {
        LAST.store(i as u64 + 1, Ordering::Relaxed);
    }
}

/// WHATNOW [DO | LIST | <key>].
pub fn whatnow(shell: &mut Shell, hist: &History, arg: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("list") || a.eq_ignore_ascii_case("lista") {
        for (k, sr, act, cmd, _) in CATALOGUE.iter() {
            println!("  {:<9} {}  [{} = {}]", k, tr(sr.0, sr.1).as_str(), tr(act.0, act.1).as_str(), cmd);
        }
        return;
    }
    let pick = CATALOGUE.iter().position(|e| e.0.eq_ignore_ascii_case(a));
    let i = match pick {
        Some(i) => i,
        None => match LAST.load(Ordering::Relaxed).checked_sub(1) {
            Some(i) => i as usize,
            None => {
                // Not in the catalogue: the general advice from step 923b.
                crate::bridges::whatnow();
                return;
            }
        },
    };
    let (_, what, act, cmd, other) = CATALOGUE[i];
    let doing = a.eq_ignore_ascii_case("do") || a.eq_ignore_ascii_case("uradi");
    if doing {
        println!("{} {}", tr("Šta sad: ", "What now: ").as_str(), tr(act.0, act.1).as_str());
        LAST.store(0, Ordering::Relaxed);
        let _ = crate::command(shell, hist, cmd, 1);
        return;
    }
    println!("{} {}", tr("Šta sad?", "What now?"), tr(what.0, what.1).as_str());
    println!("  [ {} ]  WHATNOW DO", tr(act.0, act.1).as_str());
    println!("  {} {}", tr("Druge mogućnosti:", "Other options:"), tr(other.0, other.1).as_str());
    println!(
        "  {} {}",
        tr("Detalji:", "Details:"),
        tr("BOOTLOG, BUGREPORT (prijava greške).", "BOOTLOG, BUGREPORT (report a bug).")
    );
    let mut note = Txt::new();
    note.push(tr(what.0, what.1).as_str());
    note.push(" > ");
    note.push(tr(act.0, act.1).as_str());
    let _ = neo_rt::notify(note.as_str(), 2);
}
