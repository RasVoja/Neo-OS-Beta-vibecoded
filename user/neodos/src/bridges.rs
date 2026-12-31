//! Round 12: programs and words that work together.
//!
//! - `ADDRESS <port> <command>` (step 239, first part): the scripting
//!   bridge. A port is a Neo program's command set (QUILL, CALENDAR,
//!   SHEET, WAVE, LOOK, CLIPS…), in Serbian and English names; a script
//!   needs the person's yes once per port (`ADDRESS ALLOW <port>`), the
//!   Lock prompt in words. Inspired by: ARexx `ADDRESS` (Amiga, 1987).
//! - `MACRO RECORD|STOP|PLAY|LIST|BASIC` (steps 240 and 983, first parts):
//!   *Watch me*, the commands you type kept as a macro, played back, or
//!   written out as a Neo BASIC program of `DOS` lines. Inspired by: the
//!   macro recorder of Word (1989) and CanDo with ARexx (Amiga, 1990).
//! - `TTP <command>` (step 345, first part): asks for the parameters of a
//!   command with its usage line and the last ones used. Inspired by:
//!   GEM's TTP programs (Atari TOS, 1985).
//! - `PLUMB <text>` and `PLUMB RULES|ADD` (steps 165 and 166, first parts):
//!   a link, a file name, an address or a mail goes where it belongs, by
//!   rules in `DH0:plumbing`. Inspired by: the plumber of Plan 9 (Rob
//!   Pike, 1992).
//! - `FAVS ADD|REMOVE|LIST|RUN` (step 994, first part): eight favourite
//!   programs. Inspired by: the Puma Phone favourites (2010).
//! - `PICTO LIST|<name>` (step 997, first part): Neo's own pictograms with
//!   Serbian and English names. Inspired by: the Puma Phone pictogram
//!   language (2010), Isotype (Otto Neurath, 1930s).
//! - `STARTER` (step 244, first part): the first-start questions.
//!   Inspired by: the Haiku first boot (2000s), the Amiga Kickstart hand.
//! - `TABLE <file.csv> [WHERE c=v] [SORT c] [COLS a,b]` (step 256, first
//!   part): a table read, filtered and sorted. Inspired by: dBase
//!   (Ashton-Tate, 1980), Datamat (Amiga, 1980s).
//! - `OUTBOX` (step 198, first part): letters wait before they go and can
//!   be taken back. Inspired by: Gmail *Undo send* (2009), YAM (1995).
//! - `TEMPLATE LIST|USE` (step 199, first part): letter and mail
//!   templates with fields. Inspired by: Mail Merge (WordStar, 1980).
//! - `MEETPOINT` (SR `ZBORNO`, step 214, first part): meeting and
//!   assembly points with map links. Inspired by: school trip sheets.
//! - `ASSIGN LAYERS <name:>` (step 242, first part): the layers of a union
//!   name and which file comes from which. Inspired by: Plan 9 union
//!   directories (1992).
//! - `WHATNOW` (SR `STASAD`, step 923, next part): what to do after the
//!   last error. Inspired by: the *What now?* help of Psion (1990s).
//! - Tidy-up (step 351, first part): temporaries in `ENV:` named
//!   `<program>.tmp…` go when the program ends.

use crate::{tr, Shell};
use neo_rt::{print, println};

// ---------------------------------------------------------- the queue

/// Commands another command asked for, run by the dispatcher after it.
static mut QUEUE: [[u8; 160]; 16] = [[0; 160]; 16];
static mut QUEUE_LEN: [usize; 16] = [0; 16];
static mut QUEUED: usize = 0;

pub fn queue(line: &str) {
    let k = unsafe { QUEUED };
    if k >= 16 || line.len() > 160 {
        return;
    }
    unsafe {
        (&mut *core::ptr::addr_of_mut!(QUEUE))[k][..line.len()].copy_from_slice(line.as_bytes());
        (&mut *core::ptr::addr_of_mut!(QUEUE_LEN))[k] = line.len();
        QUEUED = k + 1;
    }
}

/// How many commands wait, and takes them off the list (copied out).
pub fn take() -> usize {
    let n = unsafe { QUEUED };
    unsafe { QUEUED = 0 };
    n
}

/// The `k`th command that waited.
pub fn queued(k: usize, out: &mut [u8; 160]) -> &str {
    let n = unsafe { (&*core::ptr::addr_of!(QUEUE_LEN))[k % 16] };
    out[..n].copy_from_slice(unsafe { &(&*core::ptr::addr_of!(QUEUE))[k % 16][..n] });
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

fn join<'a>(out: &'a mut [u8; 160], parts: &[&str]) -> &'a str {
    let mut n = 0;
    for p in parts {
        let k = p.len().min(160 - n);
        out[n..n + k].copy_from_slice(&p.as_bytes()[..k]);
        n += k;
    }
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

/// A number as decimal text.
pub fn num(mut v: u64, out: &mut [u8]) -> &str {
    let mut tmp = [0u8; 20];
    let mut k = 0;
    loop {
        tmp[k] = b'0' + (v % 10) as u8;
        k += 1;
        v /= 10;
        if v == 0 || k == 20 {
            break;
        }
    }
    let k = k.min(out.len());
    for i in 0..k {
        out[i] = tmp[k - 1 - i];
    }
    core::str::from_utf8(&out[..k]).unwrap_or("0")
}

/// Calls `found` with the name (without the folder) of each file in a
/// folder such as `DH0:macros/`.
pub fn each_file(shell: &Shell, folder: &str, found: &mut dyn FnMut(&str)) {
    let Some((v, path)) = shell.resolve(folder) else { return };
    let dir = crate::VOLUMES[v].1;
    let mut name = [0u8; 100];
    let mut index = 0;
    while let Ok(n) = neo_rt::list(dir, index, &mut name) {
        index += 1;
        let shown = core::str::from_utf8(&name[..n.min(name.len())]).unwrap_or("");
        if let Some(rest) = shown.strip_prefix(path) {
            if !rest.is_empty() && !rest.contains('/') {
                found(rest);
            }
        }
    }
}

static mut FILE: [u8; 8192] = [0; 8192];

fn file_buf() -> &'static mut [u8; 8192] {
    unsafe { &mut *core::ptr::addr_of_mut!(FILE) }
}

/// Splits off the first word.
fn first(arg: &str) -> (&str, &str) {
    let a = arg.trim();
    a.split_once(' ').map(|(x, y)| (x, y.trim())).unwrap_or((a, ""))
}

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

/// A quoted text or the rest as it is.
fn unquote(t: &str) -> &str {
    t.trim().trim_matches('"')
}

// ------------------------------------------------------------ ADDRESS

/// The ports: English name, Serbian name, the Neo DOS command behind it.
const PORTS: [(&str, &str, &str); 18] = [
    ("SUITCASE", "KOFER", "suitcase"),
    ("DESKPIC", "SLIKASTOLA", "deskpic"),
    ("QUILL", "PERO", "quill"),
    ("CALENDAR", "KALENDAR", "calendar"),
    ("SHEET", "TABELA", "sheet"),
    ("WAVE", "TALAS", "wave"),
    ("LOOK", "IZGLED", "look"),
    ("CLIPS", "ISECCI", "clip"),
    ("SHELF", "POLICA", "shelf"),
    ("SAVER", "CUVAR", "saver"),
    ("SOUNDSET", "ZVUCI", "soundset"),
    ("NOTES", "BELESKE", "notes"),
    ("SOUNDBOX", "GRAMOFON", "gramophone"),
    ("DISC", "DISK", "disc"),
    ("BLUETOOTH", "PLAVIZUB", "bluetooth"),
    ("CAMERA", "KAMERA", "camera"),
    ("SNAPS", "SNIMKE", "snaps"),
    ("DESK", "STO", "desk"),
];

fn port(name: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    PORTS.iter().find(|p| name.eq_ignore_ascii_case(p.0) || name.eq_ignore_ascii_case(p.1))
}

/// ADDRESS [<port> <command> | ALLOW <port>|ALL | FORGET].
pub fn address(arg: &str, depth: u8) {
    let (name, rest) = first(arg);
    if name.is_empty() {
        println!("ADDRESS <port> <{}>   ADDRESS ALLOW <port>|ALL   ADDRESS FORGET", tr("naredba", "command"));
        print!("{} ", tr("Portovi:", "Ports:"));
        for p in PORTS {
            print!("{} ({}) ", p.0, p.1);
        }
        println!();
        return;
    }
    let allowed = crate::looks::now_text(b"addressok");
    if word_is(name, &["allow", "dozvoli"]) {
        let p = rest.trim();
        if !p.eq_ignore_ascii_case("all") && port(p).is_none() {
            println!("ADDRESS: {} {}", p, tr("nije port.", "is not a port."));
            return;
        }
        let mut out = [0u8; 160];
        let list = if allowed.is_empty() { join(&mut out, &[p]) } else { join(&mut out, &[allowed, ",", p]) };
        let mut keep = [0u8; 160];
        let k = list.len();
        keep[..k].copy_from_slice(list.as_bytes());
        crate::looks::keep("addressok", core::str::from_utf8(&keep[..k]).unwrap_or(""));
        println!("{} {}", tr("Skripte smeju da govore sa:", "Scripts may talk to:"), p);
        return;
    }
    if word_is(name, &["forget", "zaboravi"]) {
        crate::looks::keep("addressok", "none");
        println!("{}", tr("Skripte opet pitaju za svaki port.", "Scripts ask again for every port."));
        return;
    }
    let Some(p) = port(name) else {
        println!("ADDRESS: {} {}", name, tr("nije port (ADDRESS daje spisak).", "is not a port (ADDRESS lists them)."));
        crate::scripts::set_rc(10);
        return;
    };
    // The Lock prompt: a script (not a person typing) needs the yes.
    if depth > 0 {
        let ok = allowed.split(',').any(|a| a.trim().eq_ignore_ascii_case("all") || port(a.trim()) == Some(p));
        if !ok {
            println!(
                "{} {} {} ADDRESS ALLOW {}",
                tr("Brava: skripta hoće da upravlja portom", "Lock: a script wants to drive the port"),
                p.0,
                tr("- dozvoli jednom rukom:", "- allow it once by hand:"),
                p.0
            );
            crate::scripts::set_rc(20);
            return;
        }
    }
    let mut out = [0u8; 160];
    let line = if p.2 == "desk" { join(&mut out, &[rest]) } else { join(&mut out, &[p.2, " ", rest]) };
    queue(line);
}

// -------------------------------------------------------------- MACRO

static mut REC: [u8; 4096] = [0; 4096];
static mut REC_LEN: usize = 0;
static mut REC_NAME: [u8; 24] = [0; 24];
static mut REC_NAME_LEN: usize = 0;
static mut RECORDING: bool = false;

/// Called with every command typed at the prompt (depth 0).
pub fn record(text: &str) {
    if !unsafe { RECORDING } {
        return;
    }
    let (w, _) = first(text);
    if w.is_empty() || word_is(w, &["macro", "makro"]) {
        return;
    }
    let n = unsafe { REC_LEN };
    if n + text.len() + 1 > 4096 {
        return;
    }
    let rec = unsafe { &mut *core::ptr::addr_of_mut!(REC) };
    rec[n..n + text.len()].copy_from_slice(text.as_bytes());
    rec[n + text.len()] = b'\n';
    unsafe { REC_LEN = n + text.len() + 1 };
}

fn macro_path<'a>(out: &'a mut [u8; 160], name: &str, ext: &str) -> &'a str {
    join(out, &["DH0:macros/", name, ext])
}

pub fn macros(shell: &Shell, arg: &str) {
    let (what, rest) = first(arg);
    let name = rest.split_whitespace().next().unwrap_or("");
    let ok_name = !name.is_empty() && name.len() <= 24 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if word_is(what, &["record", "snimaj"]) {
        if !ok_name {
            println!("MACRO RECORD <{}>", tr("ime", "name"));
            return;
        }
        unsafe {
            REC_LEN = 0;
            (&mut *core::ptr::addr_of_mut!(REC_NAME))[..name.len()].copy_from_slice(name.as_bytes());
            REC_NAME_LEN = name.len();
            RECORDING = true;
        }
        println!(
            "{} {} {}",
            tr("Gledam i pamtim:", "Watching and keeping:"),
            name,
            tr("(MACRO STOP kad završiš).", "(MACRO STOP when you are done).")
        );
        return;
    }
    if word_is(what, &["stop", "stani"]) {
        if !unsafe { RECORDING } {
            println!("{}", tr("Ništa se ne snima.", "Nothing is being recorded."));
            return;
        }
        unsafe { RECORDING = false };
        let name = unsafe { core::str::from_utf8(&(&*core::ptr::addr_of!(REC_NAME))[..REC_NAME_LEN]).unwrap_or("m") };
        let body = unsafe { &(&*core::ptr::addr_of!(REC))[..REC_LEN] };
        let mut p = [0u8; 160];
        let path = macro_path(&mut p, name, ".macro");
        if shell.put(path, body) {
            println!(
                "{} {} ({} {}). MACRO PLAY {}",
                tr("Makro sačuvan:", "Macro kept:"),
                path,
                body.iter().filter(|&&b| b == b'\n').count(),
                tr("naredbi", "commands"),
                name
            );
        }
        return;
    }
    if word_is(what, &["play", "pusti"]) || word_is(what, &["basic"]) {
        if !ok_name {
            println!("MACRO PLAY|BASIC <{}>", tr("ime", "name"));
            return;
        }
        let mut p = [0u8; 160];
        let path = macro_path(&mut p, name, ".macro");
        let buf = file_buf();
        let Some(n) = shell.read_all(path, buf) else {
            crate::no_file(path);
            return;
        };
        let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
        if word_is(what, &["basic"]) {
            // Step 983: the macro as a Neo BASIC program.
            let mut out = [0u8; 8192];
            let mut m = 0;
            let mut put = |t: &[u8]| {
                let k = t.len().min(out.len() - m);
                out[m..m + k].copy_from_slice(&t[..k]);
                m += k;
            };
            put(b"10 REM ");
            put(tr("Makro", "Macro").as_str().as_bytes());
            put(b" ");
            put(name.as_bytes());
            put(b"\n");
            let mut ln = 20u32;
            for l in text.lines().filter(|l| !l.trim().is_empty()) {
                let mut d = [0u8; 10];
                put(num(ln as u64, &mut d).as_bytes());
                put(b" DOS \"");
                for c in l.bytes() {
                    put(if c == b'"' { b"'" } else { core::slice::from_ref(&c) });
                }
                put(b"\"\n");
                ln += 10;
            }
            let mut q = [0u8; 160];
            let bas = macro_path(&mut q, name, ".bas");
            if shell.put(bas, &out[..m]) {
                println!("{} {} (BASIC {})", tr("Neo BASIC program:", "Neo BASIC program:"), bas, bas);
            }
            return;
        }
        let mut count = 0;
        for l in text.lines().filter(|l| !l.trim().is_empty()) {
            queue(l);
            count += 1;
        }
        println!("{} {} ({} {})", tr("Puštam makro", "Playing the macro"), name, count, tr("naredbi", "commands"));
        return;
    }
    if word_is(what, &["list", "spisak"]) || what.is_empty() {
        let mut found = 0;
        each_file(shell, "DH0:macros/", &mut |n| {
            if let Some(m) = n.strip_suffix(".macro") {
                println!("  {}", m);
                found += 1;
            }
        });
        if found == 0 {
            println!("{}", tr("Još nema makroa. MACRO RECORD <ime>.", "No macros yet. MACRO RECORD <name>."));
        }
        println!("MACRO RECORD <{0}> | STOP | PLAY <{0}> | BASIC <{0}> | LIST", tr("ime", "name"));
        return;
    }
    println!("MACRO RECORD <{0}> | STOP | PLAY <{0}> | BASIC <{0}> | LIST", tr("ime", "name"));
}

// ---------------------------------------------------------------- TTP

/// TTP <command>: the parameters asked for, with the last ones offered.
pub fn ttp(arg: &str) {
    let cmd = arg.trim();
    if cmd.is_empty() || cmd.contains(' ') || cmd.len() > 20 {
        println!("TTP <{}>", tr("naredba", "command"));
        return;
    }
    if !crate::known(cmd) {
        println!("TTP: {} {}", cmd, tr("nije naredba Neo DOS-a.", "is not a Neo DOS command."));
        return;
    }
    let mut var = [0u8; 160];
    let var = join(&mut var, &["ttp_", cmd]);
    let mut vb = [0u8; 40];
    let k = var.len().min(40);
    vb[..k].copy_from_slice(&var.as_bytes()[..k]);
    let last = crate::looks::now_text(&vb[..k]);
    println!(
        "{} {}{}",
        tr("Parametri za", "Parameters for"),
        cmd.to_ascii_uppercase_str(),
        if last.is_empty() { tr("", "") } else { tr(" (Enter = prošli)", " (Enter = the last ones)") }
    );
    if !last.is_empty() {
        println!("  [{}]", last);
    }
    let mut line = [0u8; crate::LINE_MAX];
    let got = crate::morphos::ask_line(&mut line).map(|s| s.trim()).unwrap_or("");
    let mut keepb = [0u8; 160];
    let got = if got.is_empty() { last } else { got };
    let kk = got.len().min(160);
    keepb[..kk].copy_from_slice(&got.as_bytes()[..kk]);
    let got = core::str::from_utf8(&keepb[..kk]).unwrap_or("");
    if !got.is_empty() {
        let name = core::str::from_utf8(&vb[..k]).unwrap_or("ttp");
        crate::looks::keep(name, got);
    }
    let mut out = [0u8; 160];
    queue(join(&mut out, &[cmd, " ", got]));
}

trait Upper {
    fn to_ascii_uppercase_str(&self) -> neo_rt::lang::Txt;
}
impl Upper for str {
    fn to_ascii_uppercase_str(&self) -> neo_rt::lang::Txt {
        let mut t = neo_rt::lang::Txt::new();
        for c in self.chars() {
            let mut b = [0u8; 4];
            t.push(c.to_ascii_uppercase().encode_utf8(&mut b));
        }
        t
    }
}

// -------------------------------------------------------------- PLUMB

const PLUMBING: &str = "DH0:plumbing";

/// The rules everyone starts with: kind, then the command (`{}` is the
/// text). DH0:plumbing's own lines come first.
const RULES: [(&str, &str); 17] = [
    ("url", "voyager {}"),
    ("mail", "quill mail note.md TO {}"),
    ("address", "streets \"{}\""),
    (".md", "quill view {}"),
    (".txt", "type {}"),
    (".csv", "table {}"),
    (".bas", "basic {}"),
    (".gpx", "gpx {}"),
    (".zip", "dir {}/"),
    (".iso", "disc mount {}"),
    (".wav", "wave play {}"),
    (".mp3", "soundbox {}"),
    (".flac", "soundbox {}"),
    (".ogg", "soundbox {}"),
    (".opus", "soundbox {}"),
    (".xlsx", "sheet {}"),
    ("word", "search {}"),
];

/// What kind of text it is: url, mail, address, a file's ending, word.
pub fn kind(text: &str) -> &str {
    let t = text.trim();
    let low = t.as_bytes();
    if low.len() > 7
        && (low[..7].eq_ignore_ascii_case(b"http://") || low.len() > 8 && low[..8].eq_ignore_ascii_case(b"https://"))
    {
        return "url";
    }
    if t.contains('@') && !t.contains(' ') && t.rsplit('@').next().is_some_and(|d| d.contains('.')) {
        return "mail";
    }
    if crate::moderns::addresses(t, &mut |_| {}) > 0 {
        return "address";
    }
    if !t.contains(' ') {
        if let Some(dot) = t.rfind('.') {
            if dot > 0 && t.len() - dot <= 5 {
                return &t[dot..];
            }
        }
    }
    "word"
}

/// The command for a text, by the person's rules and then Neo's.
fn rule_for<'a>(own: &'a str, k: &str) -> Option<&'a str> {
    for l in own.lines() {
        if let Some((rk, cmd)) = l.trim().split_once(' ') {
            if rk.eq_ignore_ascii_case(k) {
                return Some(cmd.trim());
            }
        }
    }
    RULES.iter().find(|r| r.0.eq_ignore_ascii_case(k)).map(|r| r.1)
}

pub fn plumb(shell: &Shell, arg: &str) {
    let buf = file_buf();
    let n = shell.read_all(PLUMBING, buf).unwrap_or(0);
    let own = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let (w, rest) = first(arg);
    if w.is_empty() {
        println!(
            "PLUMB <{}> | RULES | ADD <{}> <{}>",
            tr("tekst", "text"),
            tr("vrsta", "kind"),
            tr("naredba sa {}", "command with {}")
        );
        return;
    }
    if word_is(w, &["rules", "pravila"]) {
        println!("{} ({}):", tr("Pravila", "Rules"), PLUMBING);
        for l in own.lines().filter(|l| !l.trim().is_empty()) {
            println!("  {}  ({})", l.trim(), tr("tvoje", "yours"));
        }
        for r in RULES {
            println!("  {} {}", r.0, r.1);
        }
        return;
    }
    if word_is(w, &["add", "dodaj"]) {
        let (k, cmd) = first(rest);
        if k.is_empty() || !cmd.contains("{}") {
            println!("PLUMB ADD <url|mail|address|.ext|word> <{}>", tr("naredba sa {}", "command with {}"));
            return;
        }
        let parts: [&[u8]; 5] = [own.as_bytes(), k.as_bytes(), b" ", cmd.as_bytes(), b"\n"];
        if shell.put_parts(PLUMBING, &parts) {
            println!("{} {} -> {}", tr("Novo pravilo:", "New rule:"), k, cmd);
        }
        return;
    }
    let text = unquote(arg);
    let k = kind(text);
    let Some(cmd) = rule_for(own, k) else {
        println!("PLUMB: {}", tr("nema pravila za to.", "no rule for that."));
        return;
    };
    let mut out = [0u8; 160];
    let (a, b) = cmd.split_once("{}").unwrap_or((cmd, ""));
    let line = join(&mut out, &[a, text, b]);
    println!("{} ({}) -> {}", tr("Plumber:", "Plumber:"), k, line);
    let mut copy = [0u8; 160];
    let n = line.len();
    copy[..n].copy_from_slice(line.as_bytes());
    queue(core::str::from_utf8(&copy[..n]).unwrap_or(""));
}

// --------------------------------------------------------------- FAVS

pub fn favs(arg: &str) {
    let now = crate::looks::now_text(b"favs");
    let list = now.split(',').map(|s| s.trim()).filter(|s| !s.is_empty() && *s != "none");
    let (w, rest) = first(arg);
    let save = |items: &mut dyn Iterator<Item = &str>| {
        let mut out = [0u8; 160];
        let mut n = 0;
        for (i, it) in items.take(8).enumerate() {
            let need = it.len() + usize::from(i > 0);
            if n + need > 160 {
                break;
            }
            if i > 0 {
                out[n] = b',';
                n += 1;
            }
            out[n..n + it.len()].copy_from_slice(it.as_bytes());
            n += it.len();
        }
        let t = core::str::from_utf8(&out[..n]).unwrap_or("");
        crate::looks::keep("favs", if t.is_empty() { "none" } else { t });
    };
    if word_is(w, &["add", "dodaj"]) {
        let p = unquote(rest);
        if p.is_empty() || p.contains(',') || p.contains(' ') && p.len() > 24 {
            println!("FAVS ADD <program>");
            return;
        }
        if list.clone().count() >= 8 {
            println!(
                "{}",
                tr(
                    "Omiljenih je najviše 8: prvo skini jedan (FAVS REMOVE).",
                    "8 favourites at most: take one off first (FAVS REMOVE)."
                )
            );
            return;
        }
        if list.clone().any(|x| x.eq_ignore_ascii_case(p)) {
            println!("{} {}", p, tr("je već među omiljenima.", "is a favourite already."));
            return;
        }
        save(&mut list.clone().chain(core::iter::once(p)));
        println!("{} {}", tr("Omiljeno:", "Favourite:"), p);
        return;
    }
    if word_is(w, &["remove", "skini"]) {
        let p = unquote(rest);
        save(&mut list.clone().filter(|x| !x.eq_ignore_ascii_case(p)));
        println!("{} {}", tr("Skinuto sa omiljenih:", "Off the favourites:"), p);
        return;
    }
    if word_is(w, &["run", "pokreni"]) {
        let k: usize = rest.trim().parse().unwrap_or(0);
        match list.clone().nth(k.wrapping_sub(1)) {
            Some(p) => {
                let mut out = [0u8; 160];
                let mut low = [0u8; 40];
                let n = p.len().min(40);
                for (i, b) in p.bytes().take(n).enumerate() {
                    low[i] = b.to_ascii_lowercase();
                }
                queue(join(&mut out, &[core::str::from_utf8(&low[..n]).unwrap_or("")]));
            }
            None => println!("FAVS RUN 1..{}", list.clone().count().max(1)),
        }
        return;
    }
    // LIST: big tiles, four in a row.
    let items: [&str; 8] = {
        let mut a = [""; 8];
        for (i, x) in list.clone().take(8).enumerate() {
            a[i] = x;
        }
        a
    };
    let count = items.iter().filter(|x| !x.is_empty()).count();
    if count == 0 {
        println!(
            "{}",
            tr("Omiljenih još nema. FAVS ADD Quill (najviše 8).", "No favourites yet. FAVS ADD Quill (8 at most).")
        );
        return;
    }
    for row in items[..count].chunks(4) {
        for _ in row {
            print!("+--------------+ ");
        }
        println!();
        for it in row {
            let name: &str = if it.len() > 12 { &it[..12] } else { it };
            print!("| {:<12} | ", name);
        }
        println!();
        for _ in row {
            print!("+--------------+ ");
        }
        println!();
    }
    println!("FAVS RUN <1-{}> | ADD <program> | REMOVE <program>", count);
}

// -------------------------------------------------------------- PICTO

/// The pictograms: English name, Serbian name, 8 rows of 8 dots.
pub const PICTOS: [(&str, &str, [u8; 8]); 24] = [
    ("coffee", "kafa", [0x24, 0x12, 0x24, 0x7E, 0x43, 0x42, 0x3C, 0x7E]),
    ("house", "kuća", [0x18, 0x3C, 0x7E, 0xFF, 0x42, 0x5A, 0x5A, 0x7E]),
    ("heart", "srce", [0x66, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C, 0x18, 0x00]),
    ("sun", "sunce", [0x99, 0x5A, 0x3C, 0xFF, 0xFF, 0x3C, 0x5A, 0x99]),
    ("rain", "kiša", [0x3C, 0x7E, 0xFF, 0x00, 0x49, 0x92, 0x24, 0x48]),
    ("phone", "telefon", [0x3C, 0x24, 0x24, 0x24, 0x24, 0x24, 0x3C, 0x18]),
    ("letter", "pismo", [0xFF, 0xC3, 0xA5, 0x99, 0x81, 0x81, 0xFF, 0x00]),
    ("music", "muzika", [0x1F, 0x11, 0x11, 0x11, 0x77, 0xF7, 0x60, 0x00]),
    ("book", "knjiga", [0x7E, 0x42, 0x5A, 0x42, 0x5A, 0x42, 0x7E, 0x00]),
    ("clock", "sat", [0x3C, 0x42, 0x91, 0x91, 0x9D, 0x81, 0x42, 0x3C]),
    ("car", "auto", [0x00, 0x3C, 0x42, 0xFF, 0xFF, 0xFF, 0x66, 0x00]),
    ("train", "voz", [0x7E, 0x42, 0x7E, 0x7E, 0x7E, 0x24, 0xFF, 0x00]),
    ("food", "hrana", [0x00, 0x54, 0x54, 0xFE, 0x7C, 0x38, 0x10, 0x10]),
    ("water", "voda", [0x10, 0x10, 0x38, 0x7C, 0xFE, 0xFE, 0x7C, 0x38]),
    ("school", "škola", [0x18, 0x18, 0x3C, 0x7E, 0xFF, 0xA5, 0xA5, 0xFF]),
    ("game", "igra", [0x00, 0x7E, 0xFF, 0xDB, 0xFF, 0xBD, 0x7E, 0x00]),
    ("dog", "pas", [0x00, 0xC0, 0xC6, 0x7F, 0x7E, 0x42, 0x42, 0x00]),
    ("cat", "mačka", [0x42, 0x66, 0x7E, 0x5A, 0x7E, 0x3C, 0x7E, 0x7E]),
    ("flower", "cvet", [0x18, 0x24, 0x5A, 0x24, 0x18, 0x18, 0x5A, 0x3C]),
    ("star", "zvezda", [0x18, 0x18, 0xFF, 0x7E, 0x3C, 0x7E, 0x66, 0x42]),
    ("yes", "da", [0x00, 0x01, 0x03, 0x06, 0x8C, 0xD8, 0x70, 0x20]),
    ("no", "ne", [0x81, 0x42, 0x24, 0x18, 0x18, 0x24, 0x42, 0x81]),
    ("help", "pomoć", [0x3C, 0x66, 0x06, 0x0C, 0x18, 0x18, 0x00, 0x18]),
    ("sleep", "spavanje", [0x0F, 0x02, 0x04, 0x0F, 0xF0, 0x20, 0x40, 0xF0]),
];

/// A pictogram by either name (without the marks: kuća is kuca).
pub fn picto_find(name: &str) -> Option<&'static (&'static str, &'static str, [u8; 8])> {
    let mut a = [0u8; 24];
    let wanted = plain(name, &mut a);
    PICTOS.iter().find(|p| {
        let mut b = [0u8; 24];
        p.0 == wanted || plain(p.1, &mut b) == wanted
    })
}

/// A name in lower case without the marks (kuća is kuca).
fn plain<'a>(name: &str, plain: &'a mut [u8; 24]) -> &'a str {
    let mut n = 0;
    for c in name.chars() {
        let p = match c.to_lowercase().next().unwrap_or(c) {
            'ć' | 'č' => 'c',
            'š' => 's',
            'ž' => 'z',
            'đ' => 'd',
            x => x,
        };
        if p.is_ascii() && n < 24 {
            plain[n] = p as u8;
            n += 1;
        }
    }
    core::str::from_utf8(&plain[..n]).unwrap_or("")
}

pub fn picto(arg: &str) {
    let name = unquote(arg);
    if name.is_empty() || word_is(name, &["list", "spisak"]) {
        for p in PICTOS {
            print!("{}/{}  ", p.1, p.0);
        }
        println!();
        println!("PICTO \"<{}>\"", tr("ime", "name"));
        return;
    }
    let Some(p) = picto_find(name) else {
        println!("PICTO: {} {}", name, tr("ne znam (PICTO LIST).", "I don't know it (PICTO LIST)."));
        return;
    };
    for row in p.2 {
        for bit in (0..8).rev() {
            print!("{}", if row >> bit & 1 == 1 { "██" } else { "  " });
        }
        println!();
    }
    println!("{} / {}", p.1, p.0);
}

// ------------------------------------------------------------ STARTER

/// STARTER: the three first-start questions, each answer kept.
pub fn starter() {
    // Step 1354: the first page is readable before any choice, in Serbian
    // Latin, Serbian Cyrillic and English at once.
    println!("Srpski · Српски · English");
    println!("Dobro došao u Neo! · Добро дошао у Нео! · Welcome to Neo!");
    println!("Tri kratka pitanja · Три кратка питања · Three short questions (Enter)");
    // Step 1200: the first start is meant to take under two minutes.
    let began = neo_rt::clock();
    let mut line = [0u8; crate::LINE_MAX];
    println!("1. Jezik · Језик · Language: sr, cyr, en, oba/both?");
    let lang = crate::morphos::ask_line(&mut line).map(|s| s.trim()).unwrap_or("");
    if word_is(lang, &["sr", "en", "cyr", "both", "oba"]) {
        let v = if word_is(lang, &["oba"]) { "both" } else { lang };
        let mut b = [0u8; 8];
        let k = v.len().min(8);
        b[..k].copy_from_slice(&v.as_bytes()[..k]);
        queue(join(&mut [0u8; 160], &["setenv save lang ", core::str::from_utf8(&b[..k]).unwrap_or("both")]));
    }
    let mut line = [0u8; crate::LINE_MAX];
    println!("2. {}", tr("Izgled: silver, srbija, paper, ice ili geos?", "Look: silver, srbija, paper, ice or geos?"));
    let look = crate::morphos::ask_line(&mut line).map(|s| s.trim()).unwrap_or("");
    if word_is(look, &["silver", "srbija", "ice", "geos"]) {
        let mut b = [0u8; 160];
        queue(join(&mut b, &["look ", look]));
    } else if word_is(look, &["paper", "papir"]) {
        queue("paper on");
    }
    let mut line = [0u8; crate::LINE_MAX];
    println!("3. {}", tr("Moto dana pri startu? da/ne", "A motto of the day at start? yes/no"));
    let motto = crate::morphos::ask_line(&mut line).map(|s| s.trim()).unwrap_or("");
    if word_is(motto, &["da", "yes", "y", "d"]) {
        crate::looks::keep("startmotto", "on");
        queue("slogan");
    } else if word_is(motto, &["ne", "no", "n"]) {
        crate::looks::keep("startmotto", "off");
    }
    crate::looks::keep("starter", "done");
    let took = neo_rt::clock().saturating_sub(began);
    println!(
        "{} {} s ({})",
        tr("Prvi start je trajao", "The first start took"),
        took,
        tr("cilj je ispod dva minuta", "the aim is under two minutes")
    );
    // Step 1222: the rest is chosen for this computer, and said so.
    let (_, card, class) = crate::effects_card();
    println!("{}", tr("Izabrano za tebe (sve se menja u PREFS):", "Chosen for you (all can change in PREFS):"));
    println!(
        "  {} {} ({}, {} {})",
        tr("Efekti:", "Effects:"),
        if class >= 2 {
            tr("Mirno, Puno kad stigne drajver", "Calm, Full once the driver comes")
        } else {
            tr("Mirno", "Calm")
        },
        card,
        tr("klasa", "class"),
        class
    );
    let lang = crate::looks::now_text(b"lang");
    if lang.eq_ignore_ascii_case("en") {
        println!("  {} US", tr("Tastatura:", "Keyboard:"));
    } else {
        println!(
            "  {} {}",
            tr("Tastatura:", "Keyboard:"),
            tr("srpska latinica (Alt+Shift menja)", "Serbian Latin (Alt+Shift switches)")
        );
    }
    println!(
        "  {} {}",
        tr("Rezervna kopija:", "Backup:"),
        tr("BACKUP kad priključiš disk", "BACKUP when you plug in a disk")
    );
    println!("  {} {}", tr("Veličina teksta:", "Text size:"), tr("EASIER 1..5 kad zatreba", "EASIER 1..5 when needed"));
    println!(
        "{}",
        tr(
            "Gotovo. Paketi iz Riznice: TREASURY; sve opet: STARTER.",
            "Done. Packs from the Treasury: TREASURY; all again: STARTER."
        )
    );
}

// -------------------------------------------------------------- TABLE

/// Splits one CSV line into fields (commas or semicolons, quotes kept
/// together); how many.
pub(crate) fn fields<'a>(line: &'a str, out: &mut [&'a str; 16]) -> usize {
    let sep = if line.contains(';') && !line.contains(',') { b';' } else { b',' };
    let b = line.as_bytes();
    let (mut n, mut start, mut quote) = (0, 0, false);
    for i in 0..=b.len() {
        let end = i == b.len();
        if !end && b[i] == b'"' {
            quote = !quote;
        }
        if end || (!quote && b[i] == sep) {
            if n < 16 {
                out[n] = line[start..i].trim().trim_matches('"');
                n += 1;
            }
            start = i + 1;
        }
    }
    n
}

/// Compares two cells: as numbers when both are, else as text.
fn cell_cmp(a: &str, b: &str) -> core::cmp::Ordering {
    match (a.replace_comma().as_str().parse::<f64>(), b.replace_comma().as_str().parse::<f64>()) {
        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(core::cmp::Ordering::Equal),
        _ => a.to_ascii_lowercase_cmp(b),
    }
}

trait CellText {
    fn replace_comma(&self) -> neo_rt::lang::Txt;
    fn to_ascii_lowercase_cmp(&self, other: &str) -> core::cmp::Ordering;
}
impl CellText for str {
    fn replace_comma(&self) -> neo_rt::lang::Txt {
        let mut t = neo_rt::lang::Txt::new();
        for c in self.chars() {
            let mut b = [0u8; 4];
            t.push(if c == ',' { "." } else { c.encode_utf8(&mut b) });
        }
        t
    }
    fn to_ascii_lowercase_cmp(&self, other: &str) -> core::cmp::Ordering {
        self.bytes().map(|c| c.to_ascii_lowercase()).cmp(other.bytes().map(|c| c.to_ascii_lowercase()))
    }
}

pub fn table(shell: &Shell, arg: &str) {
    let (file, rest) = first(arg);
    if file.is_empty() {
        println!(
            "TABLE <{}.csv> [WHERE <{}>=<{}>] [SORT <{}>] [COLS a,b]",
            tr("fajl", "file"),
            tr("kolona", "column"),
            tr("vrednost", "value"),
            tr("kolona", "column")
        );
        return;
    }
    let buf = file_buf();
    let Some(n) = shell.read_all(file, buf) else {
        crate::no_file(file);
        return;
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let Some(head) = lines.next() else { return };
    let mut h = [""; 16];
    let hn = fields(head, &mut h);
    let col = |name: &str| (0..hn).find(|&i| h[i].eq_ignore_ascii_case(name));
    let words: [&str; 8] = {
        let mut a = [""; 8];
        for (i, w) in rest.split_whitespace().take(8).enumerate() {
            a[i] = w;
        }
        a
    };
    let mut filter: Option<(usize, &str)> = None;
    let mut sort: Option<usize> = None;
    let mut cols = [0usize; 16];
    let mut cn = hn;
    for (i, c) in cols.iter_mut().enumerate().take(hn) {
        *c = i;
    }
    let mut k = 0;
    while k < 8 && !words[k].is_empty() {
        let w = words[k];
        let next = words.get(k + 1).copied().unwrap_or("");
        if word_is(w, &["where", "gde"]) {
            if let Some((c, v)) = next.split_once('=') {
                match col(c) {
                    Some(ci) => filter = Some((ci, v)),
                    None => println!("TABLE: {} {}", c, tr("nije kolona.", "is not a column.")),
                }
            }
            k += 2;
        } else if word_is(w, &["sort", "sortiraj"]) {
            sort = col(next);
            k += 2;
        } else if word_is(w, &["cols", "kolone"]) {
            cn = 0;
            for c in next.split(',') {
                if let Some(ci) = col(c) {
                    if cn < 16 {
                        cols[cn] = ci;
                        cn += 1;
                    }
                }
            }
            k += 2;
        } else {
            k += 1;
        }
    }
    // The rows that pass, up to 200.
    let mut rows: [&str; 200] = [""; 200];
    let mut rn = 0;
    for l in lines {
        let mut f = [""; 16];
        let fnum = fields(l, &mut f);
        if let Some((ci, v)) = filter {
            if ci >= fnum || !f[ci].eq_ignore_ascii_case(v) {
                continue;
            }
        }
        if rn < 200 {
            rows[rn] = l;
            rn += 1;
        }
    }
    if let Some(si) = sort {
        rows[..rn].sort_unstable_by(|a, b| {
            let (mut fa, mut fb) = ([""; 16], [""; 16]);
            fields(a, &mut fa);
            fields(b, &mut fb);
            cell_cmp(fa[si], fb[si])
        });
    }
    // Column widths, at most 18.
    let mut wid = [0usize; 16];
    for i in 0..cn {
        wid[i] = h[cols[i]].chars().count().min(18);
    }
    for r in &rows[..rn] {
        let mut f = [""; 16];
        fields(r, &mut f);
        for i in 0..cn {
            wid[i] = wid[i].max(f[cols[i]].chars().count().min(18));
        }
    }
    let show = |f: &[&str; 16]| {
        for i in 0..cn {
            let t = f[cols[i]];
            let cut: &str = match t.char_indices().nth(18) {
                Some((at, _)) => &t[..at],
                None => t,
            };
            print!("{}", cut);
            for _ in cut.chars().count()..wid[i] + 2 {
                print!(" ");
            }
        }
        println!();
    };
    show(&h);
    for i in 0..cn {
        for _ in 0..wid[i] {
            print!("-");
        }
        print!("  ");
    }
    println!();
    for r in &rows[..rn] {
        let mut f = [""; 16];
        fields(r, &mut f);
        show(&f);
    }
    println!("({} {})", rn, tr("redova", "rows"));
}

// ------------------------------------------------------------- OUTBOX

const OUTBOX: &str = "DH0:outbox.list";

/// OUTBOX ADD <file> [<minutes>] | LIST | UNDO <n> | SEND
pub fn outbox(shell: &Shell, arg: &str) {
    let mut list = [0u8; 2048];
    let n = shell.read_all(OUTBOX, &mut list).unwrap_or(0);
    let text = core::str::from_utf8(&list[..n]).unwrap_or("");
    let now = neo_rt::clock();
    let (w, rest) = first(arg);
    if word_is(w, &["add", "dodaj"]) {
        let (file, mins) = first(rest);
        if file.is_empty() || shell.resolve(file).is_none() {
            println!("OUTBOX ADD <{}.eml> [{}]", tr("fajl", "file"), tr("minuta, 2", "minutes, 2"));
            return;
        }
        let mins: u64 = mins.parse().unwrap_or(2).min(1440);
        let mut d = [0u8; 20];
        let due = num(now + mins * 60, &mut d);
        let parts: [&[u8]; 5] = [text.as_bytes(), due.as_bytes(), b" ", file.as_bytes(), b"\n"];
        if shell.put_parts(OUTBOX, &parts) {
            println!(
                "{} {} {} min ({} OUTBOX UNDO {})",
                file,
                tr("čeka u odlaznoj pošti", "waits in the outbox for"),
                mins,
                tr("vraćanje:", "take it back:"),
                text.lines().count() + 1
            );
        }
        return;
    }
    if word_is(w, &["undo", "vrati"]) {
        let k: usize = rest.trim().parse().unwrap_or(0);
        let mut out = [0u8; 2048];
        let mut m = 0;
        let mut taken = false;
        for (i, l) in text.lines().enumerate() {
            if i + 1 == k {
                taken = true;
                continue;
            }
            out[m..m + l.len()].copy_from_slice(l.as_bytes());
            m += l.len();
            out[m] = b'\n';
            m += 1;
        }
        if taken && shell.put(OUTBOX, &out[..m]) {
            println!("{} {}", tr("Vraćeno iz odlazne pošte:", "Taken back from the outbox:"), k);
        } else {
            println!("OUTBOX UNDO <1-{}>", text.lines().count().max(1));
        }
        return;
    }
    if word_is(w, &["send", "posalji"]) {
        let mut due = 0;
        for l in text.lines() {
            if let Some((t, _)) = l.split_once(' ') {
                if t.parse::<u64>().is_ok_and(|t| t <= now) {
                    due += 1;
                }
            }
        }
        println!(
            "{} {}. {}",
            due,
            tr("pisama je spremno za slanje", "letters are ready to go"),
            tr(
                "Slanje preko SMTP-a dolazi sa ostatkom koraka 198; .eml fajl otvori bilo koji program za poštu.",
                "Sending over SMTP comes with the rest of step 198; any mail program opens the .eml file."
            )
        );
        return;
    }
    if text.trim().is_empty() {
        println!(
            "{}",
            tr(
                "Odlazna pošta je prazna. OUTBOX ADD <fajl.eml> [minuta].",
                "The outbox is empty. OUTBOX ADD <file.eml> [minutes]."
            )
        );
        return;
    }
    for (i, l) in text.lines().enumerate() {
        let Some((t, file)) = l.split_once(' ') else { continue };
        let t: u64 = t.parse().unwrap_or(0);
        if t > now {
            println!("  {}. {}  {} {} s", i + 1, file, tr("polazi za", "leaves in"), t - now);
        } else {
            println!("  {}. {}  {}", i + 1, file, tr("spremno", "ready"));
        }
    }
}

// ----------------------------------------------------------- TEMPLATE

/// The fields a template can use: {date}, {name}, {to}, {place}.
pub fn fill(template: &str, to: &str, out: &mut [u8]) -> usize {
    let now = neo_rt::clock() as i64 / 86_400;
    let (y, m, d) = crate::calendar::civil(now);
    let mut date = [0u8; 16];
    let mut dn = 0;
    for (v, sep) in [(d, "."), (m, "."), (y, ".")] {
        let mut b = [0u8; 20];
        let t = num(v as u64, &mut b);
        for x in t.bytes().chain(sep.bytes()) {
            if dn < 16 {
                date[dn] = x;
                dn += 1;
            }
        }
    }
    let date = core::str::from_utf8(&date[..dn]).unwrap_or("");
    let name = crate::looks::now_text(b"myname");
    let place = crate::looks::now_text(b"myplace");
    let mut n = 0;
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        let (head, tail) = rest.split_at(at);
        let (field, after) = match tail.find('}') {
            Some(e) => (&tail[1..e], &tail[e + 1..]),
            None => ("", tail),
        };
        let value = match field {
            "date" | "datum" => date,
            "name" | "ime" => name,
            "to" | "kome" => to,
            "place" | "mesto" => place,
            _ => "",
        };
        for part in [head, if field.is_empty() { tail } else { value }] {
            let k = part.len().min(out.len() - n);
            out[n..n + k].copy_from_slice(&part.as_bytes()[..k]);
            n += k;
        }
        if field.is_empty() {
            return n;
        }
        rest = after;
    }
    let k = rest.len().min(out.len() - n);
    out[n..n + k].copy_from_slice(&rest.as_bytes()[..k]);
    let n = n + k;
    // No place kept: the date line starts with the date.
    if place.is_empty() && out[..n].starts_with(b", ") {
        out.copy_within(2..n, 0);
        return n - 2;
    }
    n
}

const TEMPLATES: [(&str, &str); 4] = [
    ("thanks", "{place}, {date}\n\nDear {to},\n\nthank you very much.\n\nKind regards,\n{name}\n"),
    ("hvala", "{place}, {date}\n\nPoštovani {to},\n\nveliko hvala.\n\nSrdačan pozdrav,\n{name}\n"),
    ("invite", "{place}, {date}\n\nDear {to},\n\nyou are invited to our slava.\n\n{name}\n"),
    ("poziv", "{place}, {date}\n\nDragi {to},\n\npozivam te na slavu.\n\n{name}\n"),
];

/// TEMPLATE LIST | USE <name> <file> [TO <who>]
pub fn template(shell: &Shell, arg: &str) {
    let (w, rest) = first(arg);
    if word_is(w, &["use", "koristi"]) {
        let mut parts = rest.split_whitespace();
        let (Some(name), Some(file)) = (parts.next(), parts.next()) else {
            println!(
                "TEMPLATE USE <{}> <{}> [TO <{}>]",
                tr("šablon", "template"),
                tr("fajl", "file"),
                tr("kome", "who")
            );
            return;
        };
        let to = rest
            .split_once(" TO ")
            .or_else(|| rest.split_once(" to "))
            .or_else(|| rest.split_once(" KOME "))
            .map_or("", |x| x.1.trim());
        let mut own = [0u8; 160];
        let path = join(&mut own, &["DH0:templates/", name, ".txt"]);
        let buf = file_buf();
        let body = match shell.read_all(path, buf) {
            Some(n) => core::str::from_utf8(&buf[..n]).unwrap_or(""),
            None => match TEMPLATES.iter().find(|t| t.0.eq_ignore_ascii_case(name)) {
                Some(t) => t.1,
                None => {
                    println!(
                        "TEMPLATE: {} {}",
                        name,
                        tr("ne postoji (TEMPLATE LIST).", "does not exist (TEMPLATE LIST).")
                    );
                    return;
                }
            },
        };
        let mut out = [0u8; 4096];
        let n = fill(body, to, &mut out);
        if shell.put(file, &out[..n]) {
            println!("{} {} ({} {})", tr("Napisano:", "Written:"), file, tr("šablon", "template"), name);
        }
        return;
    }
    println!("{}:", tr("Šabloni", "Templates"));
    for t in TEMPLATES {
        println!("  {}", t.0);
    }
    each_file(shell, "DH0:templates/", &mut |n| {
        if let Some(m) = n.strip_suffix(".txt") {
            println!("  {}  ({})", m, tr("tvoj", "yours"));
        }
    });
    println!(
        "TEMPLATE USE <{}> <{}> [TO <{}>]   {{date}} {{name}} {{to}} {{place}} (SETENV SAVE myname …, myplace …)",
        tr("šablon", "template"),
        tr("fajl", "file"),
        tr("kome", "who")
    );
}

// ---------------------------------------------------------- MEETPOINT

const MEET: &str = "DH0:meetpoints.list";

/// MEETPOINT SET <name> <place> | <name> | LIST
pub fn meetpoint(shell: &Shell, arg: &str) {
    let mut list = [0u8; 2048];
    let n = shell.read_all(MEET, &mut list).unwrap_or(0);
    let text = core::str::from_utf8(&list[..n]).unwrap_or("");
    let (w, rest) = first(arg);
    if word_is(w, &["set", "postavi"]) {
        let (name, place) = first(rest);
        if name.is_empty() || place.is_empty() || name.contains('|') || place.contains('|') {
            println!("MEETPOINT SET <{}> <{}>", tr("ime", "name"), tr("mesto", "place"));
            return;
        }
        let parts: [&[u8]; 5] = [text.as_bytes(), name.as_bytes(), b"|", unquote(place).as_bytes(), b"\n"];
        if shell.put_parts(MEET, &parts) {
            println!("{} {} = {}", tr("Zborno mesto:", "Meeting point:"), name, unquote(place));
        }
        return;
    }
    let show = |name: &str, place: &str| {
        let mut q = [0u8; 160];
        let mut k = 0;
        for c in place.bytes() {
            let enc: &[u8] = if c == b' ' { b"+" } else { core::slice::from_ref(&c) };
            for &e in enc {
                if k < 160 {
                    q[k] = e;
                    k += 1;
                }
            }
        }
        println!(
            "  {}: {}  https://www.openstreetmap.org/search?query={}",
            name,
            place,
            core::str::from_utf8(&q[..k]).unwrap_or("")
        );
    };
    let mut any = false;
    for l in text.lines() {
        let Some((name, place)) = l.split_once('|') else { continue };
        if w.is_empty() || word_is(w, &["list", "spisak"]) || name.eq_ignore_ascii_case(w) {
            show(name, place);
            any = true;
        }
    }
    if !any {
        println!(
            "{}",
            tr(
                "Nema zbornih mesta. MEETPOINT SET Ekskurzija \"Trg Republike 1, Beograd\".",
                "No meeting points. MEETPOINT SET Trip \"Trg Republike 1, Beograd\"."
            )
        );
    }
}

// ------------------------------------------------------------ WHATNOW

static mut LAST_ERR: [u8; 80] = [0; 80];
static mut LAST_ERR_LEN: usize = 0;
static mut LAST_RC: u32 = 0;

/// Kept after every typed command that failed.
pub fn note_result(text: &str, rc: u32) {
    if rc == 0 {
        return;
    }
    let k = text.len().min(80);
    unsafe {
        (&mut *core::ptr::addr_of_mut!(LAST_ERR))[..k].copy_from_slice(&text.as_bytes()[..k]);
        LAST_ERR_LEN = k;
        LAST_RC = rc;
    }
}

pub fn whatnow() {
    let text = unsafe { core::str::from_utf8(&(&*core::ptr::addr_of!(LAST_ERR))[..LAST_ERR_LEN]).unwrap_or("") };
    let rc = unsafe { LAST_RC };
    if text.is_empty() {
        println!(
            "{}",
            tr("Sve je prošlo kako treba; nema šta da se popravlja.", "Everything went fine; nothing to fix.")
        );
        return;
    }
    let (cmd, rest) = first(text);
    println!("{} \"{}\" (RC {}):", tr("Posle greške u", "After the error in"), text, rc);
    if !crate::known(cmd) {
        println!(
            "  1. {}",
            tr(
                "Naredba nije poznata: HELP ili Tab posle prvih slova.",
                "The command is not known: HELP, or Tab after the first letters."
            )
        );
        println!(
            "  2. {}",
            tr("Program sa diska: DIR BIN: pa RUN <ime>.", "A program from the disk: DIR BIN: then RUN <name>.")
        );
        return;
    }
    let names_file = !rest.is_empty() && (rest.contains(':') || rest.contains('.'));
    if names_file {
        println!(
            "  1. {} DIR {}",
            tr("Pogledaj šta je tu:", "See what is there:"),
            rest.split_whitespace().next().unwrap_or("")
        );
        println!(
            "  2. {} SEARCH {}",
            tr("Nađi fajl po imenu:", "Find the file by name:"),
            rest.split_whitespace().next().unwrap_or("").rsplit(['/', ':']).next().unwrap_or("")
        );
        println!("  3. {}", tr("Disk pun? INFO, pa CLEAN.", "Disk full? INFO, then CLEAN."));
    } else {
        println!("  1. {} {}", tr("Uputstvo za naredbu:", "The command's help:"), cmd.to_ascii_uppercase_str());
        println!("  2. {}", tr("Mreža? NET pa NET PING.", "Network? NET then NET PING."));
        println!("  3. {}", tr("Prijavi grešku: BUGREPORT.", "Report it: BUGREPORT."));
    }
}

// --------------------------------------------------------------- TIDY

/// Step 351: after a program ends, its `ENV:<program>.tmp…` values go.
/// How many went.
pub fn tidy_after(program: &str) -> usize {
    let mut prefix = [0u8; 40];
    let p = program.rsplit(['/', ':']).next().unwrap_or(program);
    let k = p.len().min(32);
    prefix[..k].copy_from_slice(&p.as_bytes()[..k]);
    prefix[k..k + 4].copy_from_slice(b".tmp");
    let prefix = core::str::from_utf8(&prefix[..k + 4]).unwrap_or("");
    let n = crate::drop_vars_with_prefix(prefix);
    if n > 0 {
        println!(
            "{} {} {} {}.",
            tr("Pospremljeno posle", "Tidied up after"),
            p,
            n,
            tr("privremenih ENV: vrednosti", "temporary ENV: values")
        );
    }
    n
}

// ---------------------------------------------------------- QUILL MAP

/// QUILL MAP <file.md> "<place>" (step 213, first part): a map link for
/// a place goes at the end of a Quill or Letter file.
pub fn quill_map(shell: &Shell, arg: &str) {
    let (file, place) = first(arg);
    let place = unquote(place);
    if file.is_empty() || place.is_empty() {
        println!("QUILL MAP <{}.md> \"<{}>\"", tr("fajl", "file"), tr("mesto", "place"));
        return;
    }
    let buf = file_buf();
    let n = shell.read_all(file, buf).unwrap_or(0);
    let mut q = [0u8; 160];
    let mut k = 0;
    for c in place.bytes() {
        if k < 160 {
            q[k] = if c == b' ' { b'+' } else { c };
            k += 1;
        }
    }
    let query = core::str::from_utf8(&q[..k]).unwrap_or("");
    let parts: [&[u8]; 7] = [
        &buf[..n],
        if n > 0 && buf[n - 1] != b'\n' { b"\n" } else { b"" },
        b"\n[",
        place.as_bytes(),
        b"](https://www.openstreetmap.org/search?query=",
        query.as_bytes(),
        b")\n",
    ];
    if shell.put_parts(file, &parts) {
        println!("{} {} -> {}", tr("Mapa dodata:", "Map added:"), place, file);
    }
}

// --------------------------------------------------- an image as folder

/// `DIR <image.iso>/[folder]` and `TYPE <image.iso>/<file>` (step 215,
/// next part): the image is mounted as CD0: and read there. True when the
/// path went into an image.
pub fn image_as_folder(path: &str, type_it: bool) -> bool {
    let p = path.trim();
    let low = p.as_bytes();
    let Some(at) = (0..low.len().saturating_sub(4)).find(|&i| low[i..i + 5].eq_ignore_ascii_case(b".iso/")) else {
        return false;
    };
    let (image, inner) = (&p[..at + 4], &p[at + 5..]);
    let mut a = [0u8; 160];
    queue(join(&mut a, &["disc mount ", image]));
    let mut b = [0u8; 160];
    queue(join(&mut b, &[if type_it { "type CD0:" } else { "dir CD0:" }, inner]));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plumbing_kinds() {
        assert_eq!(kind("https://neo.rs/a"), "url");
        assert_eq!(kind("vojin@primer.rs"), "mail");
        assert_eq!(kind("DH0:docs/plan.md"), ".md");
        assert_eq!(kind("Knez Mihailova ulica 12"), "address");
        assert_eq!(kind("kolo"), "word");
    }

    #[test]
    fn csv_fields() {
        let mut f = [""; 16];
        assert_eq!(fields("ime,\"grad, mesto\",3", &mut f), 3);
        assert_eq!(f[1], "grad, mesto");
        assert_eq!(fields("a;b;c", &mut f), 3);
        assert_eq!(cell_cmp("10", "9"), core::cmp::Ordering::Greater);
        assert_eq!(cell_cmp("2,5", "2.4"), core::cmp::Ordering::Greater);
    }

    #[test]
    fn pictograms_by_both_names() {
        assert!(picto_find("Kuća").is_some_and(|p| p.0 == "house"));
        assert!(picto_find("coffee").is_some_and(|p| p.1 == "kafa"));
        assert!(picto_find("nema").is_none());
    }
}
