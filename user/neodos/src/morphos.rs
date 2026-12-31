//! Neo DOS commands from MorphOS (step 776, docs/MORPHOS.md D12 to D19),
//! pausing a program by its name (step 769, M18) and `neo:` links
//! (step 773, M22).
//!
//! - `HASH <file> [SHA256|CRC32]`, `TIMEIT <command>`, `NEWER <a> <b>`,
//!   `PATHPART DIR|FILE|BASE|EXT|VOLUME <path>`, `TEE <file> <command>`,
//!   `REQUESTSTRING "<question>" [VAR=<name>] [DEFAULT=<text>]`,
//!   `REQUESTCHOICE "<title>" "<text>" "<a|b|c>" [VAR=<name>]`,
//!   `WAITFOR <file> [TIMEOUT=<s>]`, `BATTERY`, `NETSTAT`, `QUOTE <text>`.
//! - `FREEZE <task|name>` and `THAW <task|name>`: PAUSE and RESUME (steps
//!   206 and 207) by a program's name too; `FREEZE` alone lists the
//!   paused ones.
//! - `neo:` links: `neo:prefs/<word>`, `neo:dos/<command>`,
//!   `neo:folder/<volume:path>`, `neo:help/<topic>`; typed alone or with
//!   `OPEN`; `LINK <command>` makes one to share.
//!
//! Inspired by: MorphOS 2.0 to 3.20 (the commands, 2008 to 2025),
//! AmigaDOS 3.1 (`PATHPART`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAIT`,
//! 1994), Unix `tee` (1974) and `time` (1971), MorphOS's *pause program*
//! in Ambient's task list, Windows `ms-settings:` links (2015).

use crate::{close_after, say_long, set_var, tr, History, Shell, KEYBOARD, VOLUMES};
use neo_rt::{print, println};

/// Splits `"two words" next` into its first word or quoted part.
fn token(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    if let Some(r) = s.strip_prefix('"') {
        match r.find('"') {
            Some(k) => (&r[..k], &r[k + 1..]),
            None => (r, ""),
        }
    } else {
        match s.find(' ') {
            Some(k) => (&s[..k], &s[k + 1..]),
            None => (s, ""),
        }
    }
}

/// `KEY=value` among the words (the value may be quoted).
fn key<'a>(s: &'a str, k: &str) -> Option<&'a str> {
    let mut rest = s;
    while !rest.trim().is_empty() {
        let (t, r) = token(rest);
        if let Some((a, b)) = t.split_once('=') {
            if a.eq_ignore_ascii_case(k) {
                if b.is_empty() && r.trim_start().starts_with('"') {
                    return Some(token(r).0);
                }
                return Some(b);
            }
        }
        rest = r;
    }
    None
}

fn set(name: &str, value: &str) {
    let mut b = [0u8; 160];
    let n = name.len().min(40);
    b[..n].copy_from_slice(&name.as_bytes()[..n]);
    b[n] = b' ';
    let v = value.len().min(b.len() - n - 1);
    b[n + 1..n + 1 + v].copy_from_slice(&value.as_bytes()[..v]);
    set_var(core::str::from_utf8(&b[..n + 1 + v]).unwrap_or(""));
}

/// `HASH <file> [SHA256|CRC32]`.
pub fn hash(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let (Some(name), how) = (w.next(), w.next().unwrap_or("sha256")) else {
        println!("HASH <{}> [SHA256|CRC32]", tr("fajl", "file"));
        return;
    };
    let Some(f) = shell.open(name) else {
        crate::no_file(name);
        return;
    };
    let crc = how.eq_ignore_ascii_case("crc32") || how.eq_ignore_ascii_case("crc");
    let mut h = neo_disc::sha256::Sha256::new();
    let mut c = 0xFFFF_FFFFu32;
    let mut buf = [0u8; 8192];
    let mut at = 0u64;
    while let Ok(n @ 1..) = neo_rt::read(f, &mut buf, at) {
        if crc {
            for &b in &buf[..n] {
                c ^= b as u32;
                for _ in 0..8 {
                    c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
                }
            }
        } else {
            h.update(&buf[..n]);
        }
        at += n as u64;
    }
    close_after(f, ());
    if crc {
        println!("CRC32 {:08x}  {}", !c, name);
    } else {
        let d = neo_disc::sha256::hex(&h.finish());
        println!("SHA256 {}  {}", core::str::from_utf8(&d).unwrap_or(""), name);
    }
}

/// `TIMEIT <command>`: runs it and says how long it took.
pub fn timeit(shell: &mut Shell, hist: &History, arg: &str, depth: u8) {
    if arg.trim().is_empty() {
        println!("TIMEIT <{}>", tr("naredba", "command"));
        return;
    }
    let (t0, hz) = crate::ticks();
    let _ = crate::command(shell, hist, arg, depth);
    let ms = (crate::ticks().0 - t0) * 1000 / hz;
    println!("TIMEIT: {}.{:02} s ({})", ms / 1000, ms % 1000 / 10, arg.trim());
}

/// `NEWER <a> <b>`: whether `a` was written after `b`. Sets `newer` to 1
/// or 0, for IF.
pub fn newer(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let (Some(a), Some(b)) = (w.next(), w.next()) else {
        println!("NEWER <{}> <{}>", tr("fajl", "file"), tr("fajl", "file"));
        return;
    };
    let time = |n: &str| shell.resolve(n).and_then(|(v, p)| neo_rt::file_time(VOLUMES[v].1, p).ok());
    match (time(a), time(b)) {
        (Some(ta), Some(tb)) => {
            let yes = ta > tb;
            set("newer", if yes { "1" } else { "0" });
            if yes {
                println!("{} {} {}.", a, tr("je noviji od", "is newer than"), b);
            } else {
                println!("{} {} {}.", a, tr("nije noviji od", "is not newer than"), b);
            }
        }
        (None, _) => crate::no_file(a),
        (_, None) => {
            // A missing second file: the first counts as newer (MorphOS).
            set("newer", "1");
            println!("{} {} {}.", a, tr("je noviji (nema fajla", "is newer (there is no file"), b);
        }
    }
}

/// `PATHPART DIR|FILE|BASE|EXT|VOLUME <path>`.
pub fn pathpart(arg: &str) {
    let mut w = arg.split_whitespace();
    let (Some(what), Some(path)) = (w.next(), w.next()) else {
        println!("PATHPART DIR|FILE|BASE|EXT|VOLUME <{}>", tr("putanja", "path"));
        return;
    };
    let cut = path.rfind(['/', ':']).map(|k| k + 1).unwrap_or(0);
    let (dir, file) = path.split_at(cut);
    let is = |x: &str| what.eq_ignore_ascii_case(x);
    let out = if is("dir") {
        dir
    } else if is("file") {
        file
    } else if is("base") {
        file.rsplit_once('.').map(|(b, _)| b).filter(|b| !b.is_empty()).unwrap_or(file)
    } else if is("ext") {
        file.rsplit_once('.').map(|(_, e)| e).filter(|_| !file.starts_with('.')).unwrap_or("")
    } else if is("volume") {
        path.split_once(':').map(|(v, _)| v).unwrap_or("")
    } else {
        println!("PATHPART DIR|FILE|BASE|EXT|VOLUME <{}>", tr("putanja", "path"));
        return;
    };
    println!("{}", out);
}

/// What TEE keeps of a command's output.
const TEE_MAX: usize = 16 * 1024;
static mut TEE_BUF: [u8; TEE_MAX + 120] = [0; TEE_MAX + 120];

/// `TEE <file> <command>`: the command's output on the screen and in the
/// file.
pub fn tee(shell: &mut Shell, hist: &History, arg: &str, depth: u8) {
    let (file, cmd) = token(arg);
    if file.is_empty() || cmd.trim().is_empty() {
        println!("TEE <{}> <{}>", tr("fajl", "file"), tr("naredba", "command"));
        return;
    }
    let Some((v, path)) = shell.resolve(file) else {
        println!("{}: {}", file, tr("nema takvog diska.", "no such volume."));
        return;
    };
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEE_BUF) };
    let name_len = path.len().min(100);
    buf[..name_len].copy_from_slice(&path.as_bytes()[..name_len]);
    neo_rt::capture_start(&mut buf[name_len..name_len + TEE_MAX]);
    let _ = crate::command(shell, hist, cmd.trim(), depth);
    let n = neo_rt::capture_end();
    match neo_rt::put(VOLUMES[v].1, &buf[..name_len + n], name_len) {
        Ok(_) => println!("TEE: {} {} {}.", n, tr("bajtova u", "bytes to"), file),
        Err(e) => Shell::say_write_error(path, e),
    }
}

/// Reads one line typed by a person.
pub(crate) fn ask_line<'a>(line: &'a mut [u8; crate::LINE_MAX]) -> Option<&'a str> {
    let mut h = History {
        lines: [[0; crate::LINE_MAX]; crate::HISTORY],
        lens: [0; crate::HISTORY],
        count: 0,
        next: 0,
        loaded: 0,
    };
    print!("> ");
    crate::read_line(crate::keys(), line, &mut h)
}

/// `REQUESTSTRING "<question>" [VAR=<name>] [DEFAULT=<text>]`: asks, and
/// keeps the answer in a variable (`answer` unless VAR= names one).
pub fn requeststring(arg: &str) {
    let (q, rest) = token(arg);
    if q.is_empty() {
        println!(
            "REQUESTSTRING \"<{}>\" [VAR=<{}>] [DEFAULT=<{}>]",
            tr("pitanje", "question"),
            tr("ime", "name"),
            tr("tekst", "text")
        );
        return;
    }
    let var = key(rest, "var").unwrap_or("answer");
    let def = key(rest, "default").unwrap_or("");
    if def.is_empty() {
        println!("{}", q);
    } else {
        println!("{} [{}]", q, def);
    }
    let mut line = [0u8; crate::LINE_MAX];
    let got = ask_line(&mut line).map(|s| s.trim()).unwrap_or("");
    let got = if got.is_empty() { def } else { got };
    let mut keep = [0u8; crate::LINE_MAX];
    keep[..got.len()].copy_from_slice(got.as_bytes());
    let got = core::str::from_utf8(&keep[..got.len()]).unwrap_or("");
    set(var, got);
    println!("{} = {}", var, got);
}

/// `REQUESTCHOICE "<title>" "<text>" "<a|b|c>" [VAR=<name>]`: shows the
/// choices with numbers; the number picked goes into `choice` (or VAR=).
pub fn requestchoice(arg: &str) {
    let (title, rest) = token(arg);
    let (body, rest) = token(rest);
    let (gadgets, rest) = token(rest);
    if gadgets.is_empty() {
        println!(
            "REQUESTCHOICE \"<{}>\" \"<{}>\" \"<{}>\" [VAR=<{}>]",
            tr("naslov", "title"),
            tr("tekst", "text"),
            tr("da|ne|možda", "yes|no|maybe"),
            tr("ime", "name")
        );
        return;
    }
    let var = key(rest, "var").unwrap_or("choice");
    println!("{}", title);
    println!("{}", body);
    let count = gadgets.split('|').count();
    for (k, g) in gadgets.split('|').enumerate() {
        print!("  {}) {}", k + 1, g.trim());
    }
    println!();
    let mut line = [0u8; crate::LINE_MAX];
    let got = ask_line(&mut line).map(|s| s.trim()).unwrap_or("");
    // A number, or the choice's first letters.
    let pick = got.parse::<usize>().ok().filter(|&n| n >= 1 && n <= count).or_else(|| {
        (!got.is_empty())
            .then(|| {
                gadgets.split('|').position(|g| {
                    let g = g.trim();
                    g.len() >= got.len() && g[..got.len()].eq_ignore_ascii_case(got)
                })
            })
            .flatten()
            .map(|k| k + 1)
    });
    let n = pick.unwrap_or(count);
    let mut d = [0u8; 4];
    let s = if n >= 10 {
        d[0] = b'0' + (n / 10) as u8;
        d[1] = b'0' + (n % 10) as u8;
        &d[..2]
    } else {
        d[0] = b'0' + n as u8;
        &d[..1]
    };
    let s = core::str::from_utf8(s).unwrap_or("0");
    set(var, s);
    println!("{} = {} ({})", var, s, gadgets.split('|').nth(n - 1).unwrap_or("").trim());
}

/// `WAITFOR <file> [TIMEOUT=<s>]` (10 s unless said, at most 600).
pub fn waitfor(shell: &Shell, arg: &str) {
    let (file, rest) = token(arg);
    if file.is_empty() {
        println!("WAITFOR <{}> [TIMEOUT=<{}>]", tr("fajl", "file"), tr("sekundi", "seconds"));
        return;
    }
    let limit = key(rest, "timeout").and_then(|t| t.parse::<u64>().ok()).unwrap_or(10).min(600);
    let start = neo_rt::clock();
    loop {
        if let Some(h) = shell.open(file) {
            close_after(h, ());
            set("waitfor", "1");
            println!("WAITFOR: {} {} ({} s).", file, tr("je tu", "is there"), neo_rt::clock() - start);
            return;
        }
        if neo_rt::clock() - start >= limit {
            set("waitfor", "0");
            println!("WAITFOR: {} {} {} s.", file, tr("se nije pojavio za", "did not appear in"), limit);
            return;
        }
        neo_rt::sleep(10);
    }
}

pub fn battery() {
    say_long(
        "BATTERY: ovaj računar ne kaže da ima bateriju. Čitanje baterije laptopa traži ACPI metode baterije (AML), koje Neo još ne izvršava; desktop (kao WRX80) je nema. Događaj slabe baterije stiže sa korakom 770.",
        "BATTERY: this computer does not report a battery. Reading a laptop's battery needs ACPI's battery methods (AML), which Neo does not run yet; a desktop (like the WRX80) has none. The battery-low event comes with step 770.",
    );
}

pub fn netstat() {
    crate::print_hw(neo_rt::HW_NET);
    say_long(
        "Veze: nijedna otvorena (Neo još nema TCP; TCP: i UDP: stižu sa korakom 276). NET PING pita mrežni prolaz.",
        "Connections: none open (Neo has no TCP yet; TCP: and UDP: come with step 276). NET PING asks the gateway.",
    );
}

/// `QUOTE <text>`: the text in quotes for a script, `"` and `*` escaped
/// the AmigaDOS way (`*"`, `**`).
pub fn quote(arg: &str) {
    print!("\"");
    for c in arg.trim().chars() {
        match c {
            '"' => print!("*\""),
            '*' => print!("**"),
            _ => print!("{}", c),
        }
    }
    println!("\"");
}

/// A program's task number from TASKS, by name (programs only).
fn task_by_name(name: &str) -> Option<u64> {
    let mut buf = [0u8; 4096];
    let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_TASKS, &mut buf).ok()?;
    let text = core::str::from_utf8(&buf[..n.min(buf.len())]).ok()?;
    text.lines().find_map(|l| {
        let mut w = l.split_whitespace();
        let id = w.next()?.parse::<u64>().ok()?;
        let nm = w.next()?;
        (nm.eq_ignore_ascii_case(name) && l.contains("program")).then_some(id)
    })
}

/// Tells the desk to frost (or thaw) the program's window (step 769), so
/// FREEZE and PAUSE look the same as the Bar button's Pause.
pub fn frost(id: u64, frozen: bool) {
    neo_rt::tell_desk(neo_rt::SNAP, if frozen { 30 } else { 31 }, id);
}

/// `FREEZE <task|name>` and `THAW <task|name>` (step 769).
pub fn freeze(arg: &str, thaw: bool) {
    let arg = arg.trim();
    let word = if thaw { "resume" } else { "pause" };
    if arg.is_empty() {
        // The paused ones.
        let mut buf = [0u8; 4096];
        let n = neo_rt::hardware(KEYBOARD, neo_rt::HW_TASKS, &mut buf).unwrap_or(0);
        let text = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
        let mut any = false;
        for l in text.lines().filter(|l| l.contains(" paused ")) {
            println!("{}", l);
            any = true;
        }
        if !any {
            println!("{}", tr("Nijedan program nije zamrznut.", "No program is frozen."));
        }
        println!(
            "{} <{}>",
            if thaw { "THAW" } else { "FREEZE" },
            tr("zadatak ili ime programa", "task or program name")
        );
        return;
    }
    if let Ok(id) = arg.parse::<u64>() {
        if crate::task_act(word, arg) {
            frost(id, !thaw);
        }
        return;
    }
    match task_by_name(arg) {
        Some(id) => {
            let mut b = [0u8; 20];
            let mut n = 0;
            let mut v = id;
            let mut digits = [0u8; 20];
            let mut k = 0;
            loop {
                digits[k] = b'0' + (v % 10) as u8;
                k += 1;
                v /= 10;
                if v == 0 {
                    break;
                }
            }
            while k > 0 {
                k -= 1;
                b[n] = digits[k];
                n += 1;
            }
            if crate::task_act(word, core::str::from_utf8(&b[..n]).unwrap_or("0")) {
                frost(id, !thaw);
            }
        }
        None => println!(
            "{} {} {}",
            if thaw { "THAW:" } else { "FREEZE:" },
            arg,
            tr("nije program koji radi (TASKS).", "is not a running program (TASKS).")
        ),
    }
}

/// Whether a line is a `neo:` link.
pub fn is_link(text: &str) -> bool {
    text.len() > 4 && text.as_bytes()[..4].eq_ignore_ascii_case(b"neo:")
}

/// `%20` and `+` as spaces.
fn unescape<'a>(s: &str, out: &'a mut [u8; 160]) -> &'a str {
    let b = s.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < b.len() && n < out.len() {
        if b[i] == b'+' {
            out[n] = b' ';
        } else if b[i] == b'%' && i + 2 < b.len() {
            let hexv = |c: u8| (c as char).to_digit(16);
            match (hexv(b[i + 1]), hexv(b[i + 2])) {
                (Some(h), Some(l)) => {
                    out[n] = (h * 16 + l) as u8;
                    i += 2;
                }
                _ => out[n] = b'%',
            }
        } else {
            out[n] = b[i];
        }
        n += 1;
        i += 1;
    }
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

/// Opens a `neo:` link (step 773).
pub fn open_link(shell: &mut Shell, hist: &History, link: &str, depth: u8) {
    let rest = link.trim()[4..].trim_start_matches('/');
    let (kind, what) = rest.split_once('/').unwrap_or((rest, ""));
    let mut b = [0u8; 160];
    let what = unescape(what, &mut b);
    let mut line = [0u8; 200];
    let mut run = |parts: &[&str]| {
        let mut n = 0;
        for p in parts {
            let k = p.len().min(line.len() - n);
            line[n..n + k].copy_from_slice(&p.as_bytes()[..k]);
            n += k;
        }
        let text = core::str::from_utf8(&line[..n]).unwrap_or("");
        println!("{} {}", tr("Link otvara:", "The link opens:"), text);
        let _ = crate::command(shell, hist, text, depth);
    };
    let is = |w: &str| kind.eq_ignore_ascii_case(w);
    if is("prefs") || is("podesavanja") {
        if what.is_empty() {
            run(&["prefs"]);
        } else {
            run(&["prefs find ", what]);
        }
    } else if is("dos") {
        if what.is_empty() || is_link(what) {
            println!("neo:dos/<{}>", tr("naredba", "command"));
        } else {
            run(&[what]);
        }
    } else if is("folder") || is("fascikla") {
        run(&["dir ", what]);
    } else if is("help") || is("pomoc") {
        run(&["help ", if what.is_empty() { "topics" } else { what }]);
    } else {
        println!(
            "{} neo:prefs/<{}>, neo:dos/<{}>, neo:folder/<{}>, neo:help/<{}>",
            tr("Linkovi:", "Links:"),
            tr("reč", "word"),
            tr("naredba", "command"),
            tr("disk:putanja", "volume:path"),
            tr("tema", "topic")
        );
    }
}

/// `LINK <command>`, `LINK PREFS <word>`, `LINK FOLDER <path>`: a `neo:`
/// link to put in a note, a mail or a guide.
pub fn link(arg: &str) {
    let arg = arg.trim();
    if arg.is_empty() {
        println!(
            "LINK <{}> | LINK PREFS <{}> | LINK FOLDER <{}>",
            tr("naredba", "command"),
            tr("reč", "word"),
            tr("putanja", "path")
        );
        return;
    }
    // LINK COPY ... (step 773): the same link, straight into the clipboard,
    // so Copy link works for a Prefs page or a folder from anywhere.
    let (copy, arg) = match arg.split_once(' ') {
        Some((c, r)) if c.eq_ignore_ascii_case("copy") || c.eq_ignore_ascii_case("kopiraj") => (true, r.trim()),
        _ => (false, arg),
    };
    let (first, rest) = arg.split_once(' ').unwrap_or((arg, ""));
    let (kind, what) = if first.eq_ignore_ascii_case("prefs") {
        ("prefs", rest.trim())
    } else if first.eq_ignore_ascii_case("folder") {
        ("folder", rest.trim())
    } else {
        ("dos", arg)
    };
    let mut out = neo_rt::lang::Txt::new();
    out.push("neo:");
    out.push(kind);
    out.push("/");
    for c in what.chars() {
        match c {
            ' ' => out.push("+"),
            '%' | '+' | '"' | '#' | '?' => {
                let _ = core::fmt::Write::write_fmt(&mut out, format_args!("%{:02X}", c as u32));
            }
            _ => {
                let mut b = [0u8; 4];
                out.push(c.encode_utf8(&mut b));
            }
        }
    }
    println!("{}", out.as_str());
    if copy {
        crate::clip::set(out.as_str().as_bytes());
        println!("{}", tr("Link je u ostavi (Ctrl+V ga kuca).", "The link is in the clipboard (Ctrl+V types it)."));
    }
}
