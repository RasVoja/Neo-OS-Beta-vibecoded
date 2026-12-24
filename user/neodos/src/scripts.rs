//! Neo DOS scripting the AmigaDOS way (steps 245 to 247, docs/NEO-DOS.md):
//!
//! - 245: `COMMAND ?` gives every command's template (the `#?`, `~( )`,
//!   `[a-z]`, `%` and `'` patterns themselves live in neo-dos.library).
//! - 246: `ASSIGN <name>: <place> [ADD|PREPEND|DEFER|PATH]`, `ASSIGN
//!   <name>: REMOVE`, `ASSIGN SAVE` and `ASSIGN LOAD` (ENVARC:assigns):
//!   your own names for places, several places under one name.
//! - 247: in `EXECUTE` scripts `ASK "<question>"`, `IF WARN|ERROR|FAIL`,
//!   `IF [NOT] EXISTS <file>`, `IF <a> = <b>` as blocks with `ELSE` and
//!   `ENDIF`, `SKIP <label> [BACK]` and `LAB <label>`, `FAILAT <n>`,
//!   `QUIT [<rc>]`. A command that fails sets the return code (20 for a
//!   missing file or command), `ASK` sets 5 for yes (WARN).
//!
//! Inspired by: AmigaDOS 1.3 to 3.1 (Commodore, 1985 to 1994): templates
//! (ReadArgs), ASSIGN ADD/PATH/DEFER, the script commands of
//! Startup-Sequence; MorphOS (2000s).

use crate::{close_after, keys, read_line, tr, History, Shell, LINE_MAX, VOLUMES};
use neo_rt::{print, println};

/// AmigaDOS-style templates: /A must be given, /K needs its keyword,
/// /S is a switch, /N a number, /M many.
const TEMPLATES: [(&str, &str); 44] = [
    ("dir", "DIR [VOLUME:]PAT,ALL/S"),
    ("list", "LIST [VOLUME:]PAT"),
    ("type", "TYPE FILE/A"),
    ("copy", "COPY FROM/A,TO/A"),
    ("move", "MOVE FROM/A,TO/A"),
    ("rename", "RENAME FROM/A,TO/A"),
    ("delete", "DELETE FILE/A/M,FORCE/S"),
    ("makedir", "MAKEDIR NAME/A"),
    ("cd", "CD VOLUME/A"),
    ("echo", "ECHO TEXT/F,>FILE,>>FILE"),
    ("execute", "EXECUTE SCRIPT/A"),
    ("run", "RUN PROGRAM/A,&/S"),
    ("set", "SET NAME,VALUE/F"),
    ("setenv", "SETENV SAVE/S,NAME/A,VALUE/F"),
    ("getenv", "GETENV NAME/A"),
    ("unsetenv", "UNSETENV NAME/A"),
    ("assign", "ASSIGN NAME,TARGET/M,ADD/S,PREPEND/S,DEFER/S,PATH/S,REMOVE/S,SAVE/S,LOAD/S"),
    ("if", "IF NOT/S,WARN/S,ERROR/S,FAIL/S,EXISTS/K,A,=,B,COMMAND/F"),
    ("ask", "ASK PROMPT/A"),
    ("skip", "SKIP LABEL/A,BACK/S"),
    ("lab", "LAB LABEL/A"),
    ("failat", "FAILAT RCLIM/N/A"),
    ("quit", "QUIT RC/N"),
    ("wait", "WAIT SECONDS/N/A"),
    ("for", "FOR NAME/A,IN/K,LIST/M,DO/K,COMMAND/F"),
    ("search", "SEARCH TEXT/A,IN/K,PAT"),
    ("sort", "SORT FILE/A"),
    ("hash", "HASH FILE/A,SHA256/S,CRC32/S"),
    ("timeit", "TIMEIT COMMAND/F/A"),
    ("newer", "NEWER FILE1/A,FILE2/A"),
    ("pathpart", "PATHPART DIR/S,FILE/S,BASE/S,EXT/S,VOLUME/S,PATH/A"),
    ("tee", "TEE FILE/A,COMMAND/F/A"),
    ("requeststring", "REQUESTSTRING QUESTION/A,VAR/K,DEFAULT/K"),
    ("requestchoice", "REQUESTCHOICE TITLE/A,TEXT/A,GADGETS/A,VAR/K"),
    ("waitfor", "WAITFOR FILE/A,TIMEOUT/K/N"),
    ("quote", "QUOTE TEXT/F"),
    ("freeze", "FREEZE TASK"),
    ("thaw", "THAW TASK/A"),
    ("link", "LINK PREFS/S,FOLDER/S,WHAT/F/A"),
    ("disc", "DISC INFO/S,LIST/S,CHECK/S,IMAGE/S,CONVERT/S,FROM/A,TO/K,LABEL/K"),
    ("talas", "TALAS ACTION/A,ARGS/M"),
    ("charsetconvert", "CHARSETCONVERT FROM/A,TO/A,IN/A,OUT/K"),
    ("filenote", "FILENOTE FILE/A,COMMENT/F"),
    ("unpack", "UNPACK ARCHIVE/A,TO/K,LIST/S"),
];

/// `COMMAND ?`: prints the template if this command has one here.
pub fn template(cmd: &str) -> bool {
    match TEMPLATES.iter().find(|(c, _)| c.eq_ignore_ascii_case(cmd)) {
        Some((_, t)) => {
            println!("{}", t);
            true
        }
        None => false,
    }
}

// ---- 246: your own assigns -------------------------------------------

const ASSIGNS: usize = 8;
const TARGETS: usize = 4;
const PLACE: usize = 64;

#[derive(Clone, Copy)]
struct Assign {
    name: [u8; 16],
    nlen: usize,
    places: [[u8; PLACE]; TARGETS],
    plens: [usize; TARGETS],
    count: usize,
    defer: bool,
}

const NONE: Assign =
    Assign { name: [0; 16], nlen: 0, places: [[0; PLACE]; TARGETS], plens: [0; TARGETS], count: 0, defer: false };
static mut MINE: [Assign; ASSIGNS] = [NONE; ASSIGNS];

fn mine() -> &'static mut [Assign; ASSIGNS] {
    unsafe { &mut *core::ptr::addr_of_mut!(MINE) }
}

impl Assign {
    fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.nlen]).unwrap_or("?")
    }
    fn place(&self, k: usize) -> &str {
        core::str::from_utf8(&self.places[k][..self.plens[k]]).unwrap_or("?")
    }
}

/// The built-in names that cannot be taken.
fn reserved(name: &str) -> bool {
    let n = name.trim_end_matches(':');
    VOLUMES.iter().any(|(v, _)| v.eq_ignore_ascii_case(n))
        || [
            "SYS",
            "C",
            "S",
            "L",
            "LIBS",
            "DEVS",
            "PREFS",
            "TOOLS",
            "EXPANSION",
            "TEMP",
            "T",
            "SAMPLES",
            "ENV",
            "ENVARC",
        ]
        .iter()
        .any(|r| r.eq_ignore_ascii_case(n))
}

/// Whether `place` is somewhere Neo knows (a volume's name and a path).
fn known_place(shell: &Shell, place: &str) -> bool {
    place.contains(':') && shell.resolve(place).is_some()
}

/// `ASSIGN …` with words (the list alone stays in main.rs).
pub fn assign(shell: &Shell, arg: &str) -> bool {
    let mut w = arg.split_whitespace();
    let Some(first) = w.next() else { return false };
    if first.eq_ignore_ascii_case("save") {
        save();
        return true;
    }
    if first.eq_ignore_ascii_case("load") {
        let n = load();
        println!("ASSIGN LOAD: {} {}", n, tr("dodela iz ENVARC:assigns.", "assigns from ENVARC:assigns."));
        return true;
    }
    // ASSIGN LAYERS <name:> [<file>] (step 242, first part): the places a
    // union name stacks, top first, and which of them holds the file.
    if first.eq_ignore_ascii_case("layers") || first.eq_ignore_ascii_case("slojevi") {
        let name = w.next().unwrap_or("");
        let file = w.next();
        let Some(a) = mine().iter().find(|a| a.nlen > 0 && a.name().eq_ignore_ascii_case(name)) else {
            println!("ASSIGN LAYERS <{}:> [<{}>]", tr("ime", "name"), tr("fajl", "file"));
            return true;
        };
        println!("{} {} ({} {}):", tr("Slojevi imena", "Layers of"), a.name(), a.count, tr("mesta", "places"));
        let mut found = false;
        for k in 0..a.count {
            let place = a.place(k);
            let has = file.is_some_and(|f| {
                let mut p = [0u8; 160];
                let (pl, fl) = (place.len().min(80), f.len().min(79));
                p[..pl].copy_from_slice(&place.as_bytes()[..pl]);
                p[pl..pl + fl].copy_from_slice(&f.as_bytes()[..fl]);
                core::str::from_utf8(&p[..pl + fl])
                    .ok()
                    .and_then(|path| shell.resolve(path))
                    .is_some_and(|(v, path)| neo_rt::open(crate::VOLUMES[v].1, path).map(neo_rt::close).is_ok())
            });
            let mark = if has && !found {
                found = true;
                tr("  <- odavde je fajl", "  <- the file comes from here")
            } else if has {
                tr("  (i ovde, ali je skriven)", "  (here too, but hidden)")
            } else {
                tr("", "")
            };
            println!("  {}. {}{}", k + 1, place, mark);
        }
        if file.is_some() && !found {
            println!("  {}", tr("Fajl nije ni u jednom sloju.", "The file is in no layer."));
        }
        return true;
    }
    if !first.ends_with(':') || first.len() < 2 || first.len() > 16 {
        println!(
            "ASSIGN <{}:> <{}> [ADD|PREPEND|DEFER|PATH] | <{}:> REMOVE | SAVE | LOAD | LAYERS <name:> [file]",
            tr("ime", "name"),
            tr("mesto", "place"),
            tr("ime", "name")
        );
        return true;
    }
    if reserved(first) {
        println!(
            "ASSIGN: {} {}",
            first,
            tr("pripada sistemu i ne menja se.", "belongs to the system and does not change.")
        );
        return true;
    }
    let place = w.next();
    let how = w.next().unwrap_or("");
    let table = mine();
    let at = table.iter().position(|a| a.nlen > 0 && a.name().eq_ignore_ascii_case(first));
    let remove = place.is_none_or(|p| p.eq_ignore_ascii_case("remove"));
    if remove {
        match at {
            Some(k) => {
                table[k] = NONE;
                println!("ASSIGN: {} {}", first, tr("uklonjen.", "removed."));
            }
            None => println!("ASSIGN: {} {}", first, tr("nije dodeljen.", "is not assigned.")),
        }
        return true;
    }
    let place = place.unwrap_or("");
    let is = |x: &str| how.eq_ignore_ascii_case(x);
    let defer = is("defer");
    if !defer && !known_place(shell, place) {
        println!(
            "ASSIGN: {} {}",
            place,
            tr(
                "nije mesto koje Neo zna (DH0:fascikla/; DEFER odlaže proveru).",
                "is not a place Neo knows (DH0:folder/; DEFER puts the check off)."
            )
        );
        return true;
    }
    if place.len() > PLACE {
        return true;
    }
    let k = match at {
        Some(k) => k,
        None => match table.iter().position(|a| a.nlen == 0) {
            Some(k) => {
                table[k] = NONE;
                table[k].name[..first.len()].copy_from_slice(first.as_bytes());
                table[k].nlen = first.len();
                k
            }
            None => {
                println!("ASSIGN: {}", tr("najviše 8 tvojih dodela.", "8 assigns of your own at most."));
                return true;
            }
        },
    };
    let a = &mut table[k];
    let add = is("add") || is("path") || is("prepend");
    if !add {
        a.count = 0;
    }
    if a.count == TARGETS {
        println!("ASSIGN: {}", tr("najviše 4 mesta pod jednim imenom.", "4 places under one name at most."));
        return true;
    }
    let mut p = [0u8; PLACE];
    p[..place.len()].copy_from_slice(place.as_bytes());
    let i = if is("prepend") { 0 } else { a.count };
    for j in (i..a.count).rev() {
        a.places[j + 1] = a.places[j];
        a.plens[j + 1] = a.plens[j];
    }
    a.places[i] = p;
    a.plens[i] = place.len();
    a.count += 1;
    a.defer = defer;
    show(a);
    true
}

fn show(a: &Assign) {
    print!("  {:<11}", a.name());
    for k in 0..a.count {
        print!("{}{}", if k > 0 { " + " } else { "" }, a.place(k));
    }
    println!("{}", if a.defer { "  (DEFER)" } else { "" });
}

/// The list of your own assigns, under the system's.
pub fn list() {
    let any = mine().iter().any(|a| a.nlen > 0);
    if any {
        println!("{}", tr("Tvoje dodele (ASSIGN SAVE ih čuva):", "Your assigns (ASSIGN SAVE keeps them):"));
        for a in mine().iter().filter(|a| a.nlen > 0) {
            show(a);
        }
    }
}

/// A word that starts with one of your names: the text it stands for,
/// the first place where the rest of the word exists (else the first).
pub fn expand(shell: &Shell, word: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    for a in mine().iter().filter(|a| a.nlen > 0 && a.count > 0) {
        if word.len() < a.nlen || !word[..a.nlen].eq_ignore_ascii_case(&a.name[..a.nlen]) {
            continue;
        }
        let rest = &word[a.nlen..];
        let end = rest.iter().position(|c| *c == b' ' || *c == b'"').unwrap_or(rest.len());
        let rest = &rest[..end];
        let mut pick = 0;
        for k in 0..a.count {
            let mut full = [0u8; 200];
            let (p, l) = (&a.places[k][..a.plens[k]], a.plens[k]);
            if l + rest.len() > full.len() {
                continue;
            }
            full[..l].copy_from_slice(p);
            full[l..l + rest.len()].copy_from_slice(rest);
            let f = core::str::from_utf8(&full[..l + rest.len()]).unwrap_or("");
            if rest.is_empty() || shell.open(f).map(|h| close_after(h, ())).is_some() {
                pick = k;
                break;
            }
        }
        let p = &a.places[pick][..a.plens[pick]];
        if p.len() > out.len() {
            return None;
        }
        out[..p.len()].copy_from_slice(p);
        return Some((a.nlen, p.len()));
    }
    None
}

const FILE: &str = "envarc/assigns";

fn save() {
    let mut buf = [0u8; 2048];
    let mut n = FILE.len();
    buf[..n].copy_from_slice(FILE.as_bytes());
    let mut count = 0;
    for a in mine().iter().filter(|a| a.nlen > 0) {
        for part in [a.name(), if a.defer { " DEFER" } else { "" }] {
            buf[n..n + part.len()].copy_from_slice(part.as_bytes());
            n += part.len();
        }
        for k in 0..a.count {
            buf[n] = b' ';
            buf[n + 1..n + 1 + a.plens[k]].copy_from_slice(&a.places[k][..a.plens[k]]);
            n += 1 + a.plens[k];
        }
        buf[n] = b'\n';
        n += 1;
        count += 1;
    }
    match neo_rt::put(VOLUMES[crate::DH0].1, &buf[..n], FILE.len()) {
        Ok(_) => println!("ASSIGN SAVE: {} {}", count, tr("dodela u ENVARC:assigns.", "assigns to ENVARC:assigns.")),
        Err(e) => Shell::say_write_error("ENVARC:assigns", e),
    }
}

/// Reads ENVARC:assigns (also at start); returns how many.
pub fn load() -> usize {
    let Ok(h) = neo_rt::open(VOLUMES[crate::DH0].1, FILE) else { return 0 };
    let mut buf = [0u8; 2048];
    let n = neo_rt::read(h, &mut buf, 0).unwrap_or(0);
    let _ = neo_rt::close(h);
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let table = mine();
    *table = [NONE; ASSIGNS];
    let mut count = 0;
    for line in text.lines() {
        let mut w = line.split_whitespace();
        let Some(name) = w.next().filter(|n| n.ends_with(':') && n.len() <= 16) else { continue };
        if count == ASSIGNS {
            break;
        }
        let a = &mut table[count];
        a.name[..name.len()].copy_from_slice(name.as_bytes());
        a.nlen = name.len();
        for p in w {
            if p == "DEFER" {
                a.defer = true;
            } else if a.count < TARGETS && p.len() <= PLACE {
                a.places[a.count][..p.len()].copy_from_slice(p.as_bytes());
                a.plens[a.count] = p.len();
                a.count += 1;
            }
        }
        count += 1;
    }
    count
}

// ---- 247: script control ----------------------------------------------

/// The return code of the last command (0 good, 5 WARN, 10 ERROR, 20 FAIL).
static mut RC: u32 = 0;

/// Step 235: while the start runs DH0:s/user-startup, how long each of its
/// lines took, in milliseconds (index: the line, from 0; u32::MAX for a
/// line that did not run).
static mut LINE_MS: [u32; 64] = [u32::MAX; 64];
static mut TIMING: bool = false;

/// Step 235: turns the timing of script lines on (the start's
/// user-startup) or off, and forgets the old times when turned on.
pub fn time_lines(on: bool) {
    // Safe: Neo DOS has one thread; only scripts::run reads these.
    unsafe {
        TIMING = on;
        if on {
            LINE_MS = [u32::MAX; 64];
        }
    }
}

/// The times of the last timed script: milliseconds per line.
pub fn line_times() -> [u32; 64] {
    unsafe { LINE_MS }
}

/// Milliseconds since boot, from the timer's ticks.
fn now_ms() -> u64 {
    neo_rt::stats().map_or(0, |s| s.ticks * 1000 / s.hz.max(1))
}

pub fn set_rc(rc: u32) {
    unsafe { RC = rc };
}

pub fn rc() -> u32 {
    unsafe { RC }
}

/// A condition at the start of `rest`: its truth and what is left.
/// WARN, ERROR, FAIL, EXISTS <file>, <a> = <b>, each with NOT before it.
pub fn condition<'a>(shell: &Shell, rest: &'a str) -> Option<(bool, &'a str)> {
    let mut r = rest.trim();
    let mut not = false;
    if let Some((w, x)) = r.split_once(' ') {
        if w.eq_ignore_ascii_case("not") {
            not = true;
            r = x.trim();
        }
    } else if r.eq_ignore_ascii_case("not") {
        return None;
    }
    let (w, x) = r.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((r, ""));
    let rc = rc();
    let (v, left) = if w.eq_ignore_ascii_case("warn") {
        (rc >= 5, x)
    } else if w.eq_ignore_ascii_case("error") {
        (rc >= 10, x)
    } else if w.eq_ignore_ascii_case("fail") {
        (rc >= 20, x)
    } else if w.eq_ignore_ascii_case("exists") {
        let (f, left) = x.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((x, ""));
        if f.is_empty() {
            return None;
        }
        (shell.open(f).map(|h| close_after(h, ())).is_some(), left)
    } else {
        let mut parts = x.splitn(3, ' ');
        match (parts.next(), parts.next()) {
            (Some("="), Some(b)) => (w == b, parts.next().unwrap_or("").trim()),
            _ => return None,
        }
    };
    Some((v != not, left))
}

/// `ASK "<question>"`: y/d/j (yes, da) gives WARN (5), anything else 0.
pub fn ask(arg: &str) {
    let q = arg.trim().trim_matches('"');
    println!("{} ({}/{})", q, tr("d", "y"), tr("n", "n"));
    let mut line = [0u8; LINE_MAX];
    let mut h =
        History { lines: [[0; LINE_MAX]; crate::HISTORY], lens: [0; crate::HISTORY], count: 0, next: 0, loaded: 0 };
    print!("> ");
    let got = read_line(keys(), &mut line, &mut h).unwrap_or("");
    let yes = matches!(got.trim().chars().next(), Some('y' | 'Y' | 'd' | 'D' | 'j' | 'J'));
    set_rc(if yes { 5 } else { 0 });
}

/// Runs a script's lines with blocks, labels and FAILAT. Returns the
/// code that ends Neo DOS (ENDCLI in a script), if any.
pub fn run(shell: &mut Shell, hist: &History, script: &str) -> Option<i64> {
    let mut starts = [0usize; 400];
    let mut count = 0;
    let mut at = 0;
    for line in script.split_inclusive('\n') {
        if count < starts.len() {
            starts[count] = at;
            count += 1;
        }
        at += line.len();
    }
    let line_at = |k: usize| -> &str {
        let end = if k + 1 < count { starts[k + 1] } else { script.len() };
        crate::strip_comment(&script[starts[k]..end]).trim()
    };
    // The blocks: whether the parent ran, and whether this branch runs.
    let mut stack = [(true, true); 16];
    let mut depth = 0;
    let mut failat = u32::MAX;
    let mut k = 0;
    set_rc(0);
    let mut guard = 0;
    while k < count {
        guard += 1;
        if guard > 10_000 {
            println!(
                "EXECUTE: {}",
                tr("skripta se vrti u krug; zaustavljena.", "the script goes round in circles; stopped.")
            );
            break;
        }
        let line = line_at(k);
        k += 1;
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let (w, rest) = line.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((line, ""));
        let is = |x: &str| w.eq_ignore_ascii_case(x);
        let active = stack[depth].1;
        if is("if") {
            if let Some((v, left)) = condition(shell, rest) {
                if left.is_empty() {
                    if depth + 1 < stack.len() {
                        depth += 1;
                        stack[depth] = (active, active && v);
                    }
                    continue;
                }
            }
        } else if is("else") {
            if depth == 0 {
                continue;
            }
            let (parent, now) = stack[depth];
            stack[depth].1 = parent && !now;
            continue;
        } else if is("endif") {
            depth = depth.saturating_sub(1);
            continue;
        }
        if !active {
            continue;
        }
        println!("{}> {}", crate::Volume(VOLUMES[shell.current].0), line);
        if is("lab") {
            continue;
        } else if is("skip") {
            let (label, back) =
                rest.split_once(' ').map(|(a, b)| (a, b.eq_ignore_ascii_case("back"))).unwrap_or((rest, false));
            if back {
                k = 0;
                depth = 0;
            }
            let found = (k..count).find(|&j| {
                let l = line_at(j);
                let (a, b) = l.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((l, ""));
                a.eq_ignore_ascii_case("lab") && b.eq_ignore_ascii_case(label)
            });
            match found {
                Some(j) => k = j + 1,
                None => {
                    println!(
                        "SKIP: {} {}",
                        label,
                        tr("nema LAB-a za tu oznaku; skripta staje.", "has no LAB; the script stops.")
                    );
                    set_rc(20);
                    return None;
                }
            }
            continue;
        } else if is("failat") {
            match rest.parse::<u32>() {
                Ok(n) if n > 0 => failat = n,
                _ => println!("FAILAT <n>"),
            }
            continue;
        } else if is("quit") {
            let code = rest.parse::<u32>().unwrap_or(0);
            set_rc(code);
            println!("QUIT {}", code);
            return None;
        } else if is("ask") {
            ask(rest);
            continue;
        }
        let timing = unsafe { TIMING };
        let t0 = if timing { now_ms() } else { 0 };
        let ended = crate::command(shell, hist, line, 1);
        if timing && k - 1 < 64 {
            unsafe { LINE_MS[k - 1] = (now_ms() - t0).min(u32::MAX as u64 - 1) as u32 };
        }
        if let Some(code) = ended {
            return Some(code);
        }
        if rc() >= failat {
            println!(
                "EXECUTE: {} {} (RC {}, FAILAT {}).",
                tr("skripta staje posle reda", "the script stops after line"),
                k,
                rc(),
                failat
            );
            return None;
        }
    }
    None
}

/// The line with every word that starts with one of your own names (outside
/// double quotes) turned into its place; None when there was none.
pub fn expand_line(shell: &Shell, text: &str, out: &mut [u8; 256]) -> Option<usize> {
    if !mine().iter().any(|a| a.nlen > 0) {
        return None;
    }
    let b = text.as_bytes();
    let (mut i, mut n, mut found, mut quoted) = (0, 0, false, false);
    while i < b.len() {
        if b[i] == b'"' {
            quoted = !quoted;
        }
        let word_start = !quoted && (i == 0 || matches!(b[i - 1], b' ' | b'>' | b'='));
        if word_start {
            let mut place = [0u8; PLACE];
            if let Some((skip, len)) = expand(shell, &b[i..], &mut place) {
                if n + len > out.len() {
                    return None;
                }
                out[n..n + len].copy_from_slice(&place[..len]);
                n += len;
                i += skip;
                found = true;
                continue;
            }
        }
        if n == out.len() {
            return None;
        }
        out[n] = b[i];
        n += 1;
        i += 1;
    }
    found.then_some(n)
}
