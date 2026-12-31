//! The state save (steps 697 and 698, the owner's rules of 12 December
//! 2026).
//!
//! - **Restart and the three-finger salute save the state first.** The
//!   kernel does not restart at once: it puts byte `RESTART_ASKED` into the
//!   console input; Neo DOS writes its state to `DH0:state/` and ends, and
//!   only then the kernel makes the OS reset (the warm restart). At the next
//!   start the state comes back: ENV: variables that are not in ENVARC:,
//!   aliases, the prompt, the current volume, the last lines typed and the
//!   programs that were open.
//! - **A snapshot every 5 minutes.** The kernel's timer puts byte `BEAT`
//!   into the console input once a minute; after `stateauto` beats (5 by
//!   default, `STATE AUTO <n>`, `STATE AUTO OFF`) Neo DOS writes the same
//!   state quietly. *If the power goes out, you are 5 minutes back where
//!   you left off.*
//! - **Two snapshots in turn** (`DH0:state/snap-a` and `snap-b`), each with
//!   a sequence number and a CRC-32 of its text, so a power cut in the
//!   middle of a write never spoils both; the newest good one comes back.
//! - Shut down (and ENDCLI) is a clean end: the snapshots are removed, so
//!   the next start is clean, as asked.
//!
//! Open documents are not part of it yet: Quill and the other document
//! programs are not written (they will answer the desk's *save your state*
//! message, docs/ROADMAP-1.0.md step 697).
//!
//! Inspired by: Resume (Mac OS X Lion, 2011), Word AutoRecover (Microsoft
//! Word 97, 1997), the Vim swap file (1991), Ctrl+Alt+Del (IBM PC, 1981)
//! and Ctrl+Amiga+Amiga (Amiga 1000, 1985).

use crate::{from_unix, plural, tr, writable, Shell, ALIAS_TABLE, DH0, LINE_MAX, PROMPT_TEXT, VAR_TABLE, VOLUMES};
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use neo_rt::println;

/// The kernel's beat for the automatic snapshot (fortress input.rs).
pub const BEAT: u8 = 0x1F;
/// The kernel's "restart asked: save the state first" (fortress input.rs).
pub const RESTART_ASKED: u8 = 0x1E;
/// The desk was started again (fortress input.rs, round 101).
pub const DESK_BACK: u8 = 0;
/// Where the snapshots live on DH0:.
pub const DIR: &str = "state/";
const SLOTS: [&str; 2] = ["state/snap-a", "state/snap-b"];
const MAGIC: &str = "NEOSTATE1";
/// Beats (minutes on a PC) between automatic snapshots, by default.
pub const AUTO_DEFAULT: u64 = 5;

const TEXT_LEN: usize = 8192;
static mut TEXT: [u8; TEXT_LEN] = [0; TEXT_LEN];
static mut READ: [u8; TEXT_LEN] = [0; TEXT_LEN];

/// The last lines typed, a copy kept here for the snapshot taken between
/// keys (the history itself lives in Neo DOS's main loop).
const LINES: usize = 16;
static mut LAST: [([u8; LINE_MAX], usize); LINES] = [([0; LINE_MAX], 0); LINES];
static LAST_NEXT: AtomicUsize = AtomicUsize::new(0);
static LAST_COUNT: AtomicUsize = AtomicUsize::new(0);
/// The current volume (index into VOLUMES), kept by the prompt.
pub static CURRENT: AtomicUsize = AtomicUsize::new(0);
/// Beats since the last snapshot.
static BEATS: AtomicU64 = AtomicU64::new(0);
/// Snapshots written in this run (automatic ones included).
static WRITTEN: AtomicU64 = AtomicU64::new(0);
/// The kernel asked for a restart: the next end of input saves first.
pub static ASKED: AtomicBool = AtomicBool::new(false);

/// A line was typed (History::add).
pub fn remember_line(line: &[u8]) {
    let n = line.len().min(LINE_MAX);
    let i = LAST_NEXT.load(Ordering::Relaxed);
    // Safe: only the one thread of Neo DOS uses the copy.
    let last = unsafe { &mut *core::ptr::addr_of_mut!(LAST) };
    last[i].0[..n].copy_from_slice(&line[..n]);
    last[i].1 = n;
    LAST_NEXT.store((i + 1) % LINES, Ordering::Relaxed);
    LAST_COUNT.store((LAST_COUNT.load(Ordering::Relaxed) + 1).min(LINES), Ordering::Relaxed);
}

/// A byte from the console that is not a key. Returns what the reader
/// should see instead: `None` to read on, `Some(0x04)` to end.
pub fn special(b: u8) -> Option<Option<u8>> {
    match b {
        BEAT => {
            beat();
            Some(None)
        }
        DESK_BACK => {
            if crate::AT_LINE.load(Ordering::Relaxed) {
                neo_rt::println!();
            }
            // A window of Neo DOS may have heard it first.
            if !crate::BACK_HEARD.swap(false, Ordering::Relaxed) {
                crate::desk_back();
                crate::BACK_HEARD.store(false, Ordering::Relaxed);
            }
            // The line being typed shows itself again; other readers of
            // keys do not see it.
            Some(crate::AT_LINE.load(Ordering::Relaxed).then_some(DESK_BACK))
        }
        RESTART_ASKED => {
            ASKED.store(true, Ordering::Relaxed);
            Some(Some(0x04))
        }
        _ => None,
    }
}

/// Beats between automatic snapshots (`stateauto`; 0 = off).
fn interval() -> u64 {
    match crate::var_text("stateauto") {
        Some(t) if t.eq_ignore_ascii_case("off") || t.eq_ignore_ascii_case("isk") => 0,
        Some(t) => t.trim().parse::<u64>().unwrap_or(AUTO_DEFAULT).min(1440),
        None => AUTO_DEFAULT,
    }
}

/// One beat of the kernel's timer: the snapshot when its time has come.
fn beat() {
    let every = interval();
    if every == 0 {
        return;
    }
    let n = BEATS.fetch_add(1, Ordering::Relaxed) + 1;
    if n >= every {
        BEATS.store(0, Ordering::Relaxed);
        // Quiet: someone may be typing a line.
        let _ = save("auto");
    }
}

fn push(out: &mut [u8], n: &mut usize, parts: &[&[u8]]) -> bool {
    let len: usize = parts.iter().map(|p| p.len()).sum();
    if *n + len > out.len() {
        return false;
    }
    for p in parts {
        out[*n..*n + p.len()].copy_from_slice(p);
        *n += p.len();
    }
    true
}

/// CRC-32 (the one zip and PNG use).
fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn hex8(v: u32, out: &mut [u8; 8]) {
    for (i, o) in out.iter_mut().enumerate() {
        let d = (v >> (28 - 4 * i)) & 15;
        *o = if d < 10 { b'0' + d as u8 } else { b'a' + d as u8 - 10 };
    }
}

fn dec(mut v: u64, out: &mut [u8; 20]) -> &[u8] {
    let mut i = out.len();
    loop {
        i -= 1;
        out[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    &out[i..]
}

/// The programs open now (TASKS: kind "program", not ended).
fn open_programs(out: &mut [u8], n: &mut usize) -> usize {
    let mut buf = [0u8; 4096];
    let Ok(len) = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_TASKS, &mut buf) else { return 0 };
    let text = core::str::from_utf8(&buf[..len.min(buf.len())]).unwrap_or("");
    let mut count = 0;
    for line in text.lines() {
        let mut w = line.split_whitespace();
        let (Some(_id), Some(name), Some(state), Some(kind)) = (w.next(), w.next(), w.next(), w.next()) else {
            continue;
        };
        if kind != "program" || state == "ended" || SKIP.contains(&name) {
            continue;
        }
        if push(out, n, &[b"prog ", name.as_bytes(), b"\n"]) {
            count += 1;
        }
    }
    count
}

/// Programs never started again from a snapshot.
const SKIP: [&str; 3] = ["crash", "hello-console", "ring-send"];

/// What a snapshot holds, for the messages.
#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub vars: usize,
    pub lines: usize,
    pub programs: usize,
}

/// Writes the state into the older of the two slots. `why` is restart,
/// auto or save. Returns what it holds, or None when there is no disk.
pub fn save(why: &str) -> Option<Counts> {
    let disk = VOLUMES[DH0].1;
    if !writable(disk) {
        return None;
    }
    // Safe: only the one thread of Neo DOS uses these.
    let out = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let vars = unsafe { &*core::ptr::addr_of!(VAR_TABLE) };
    let aliases = unsafe { &*core::ptr::addr_of!(ALIAS_TABLE) };
    let (prompt, plen) = unsafe { &*core::ptr::addr_of!(PROMPT_TEXT) };
    let last = unsafe { &*core::ptr::addr_of!(LAST) };
    let mut c = Counts::default();
    // The header is written last, in front: room for it first.
    const HEAD: usize = 80;
    let mut n = HEAD;
    for v in vars.iter().filter(|v| v.name_len > 0) {
        if push(out, &mut n, &[b"var ", &v.name[..v.name_len as usize], b" ", &v.text[..v.text_len as usize], b"\n"]) {
            c.vars += 1;
        }
    }
    for a in aliases.iter().filter(|a| a.name_len > 0) {
        push(out, &mut n, &[b"alias ", &a.name[..a.name_len as usize], b" ", &a.text[..a.text_len as usize], b"\n"]);
    }
    if *plen > 0 {
        push(out, &mut n, &[b"prompt ", &prompt[..*plen], b"\n"]);
    }
    let cur = CURRENT.load(Ordering::Relaxed).min(VOLUMES.len() - 1);
    push(out, &mut n, &[b"cd ", VOLUMES[cur].0.as_bytes(), b"\n"]);
    let count = LAST_COUNT.load(Ordering::Relaxed);
    let next = LAST_NEXT.load(Ordering::Relaxed);
    for back in (1..=count).rev() {
        let (line, len) = &last[(next + LINES - back) % LINES];
        // Lines that would restart or end again are left out.
        let l = core::str::from_utf8(&line[..*len]).unwrap_or("");
        if l.split_whitespace()
            .next()
            .is_some_and(|w| ["restart", "reboot", "endcli", "exit", "state"].iter().any(|x| w.eq_ignore_ascii_case(x)))
        {
            continue;
        }
        if push(out, &mut n, &[b"hist ", &line[..*len], b"\n"]) {
            c.lines += 1;
        }
    }
    c.programs = open_programs(out, &mut n);
    // The slot: the other one than the newest good one.
    let (newest, seq) = newest();
    let slot = match newest {
        Some(0) => 1,
        _ => 0,
    };
    let mut crc = [0u8; 8];
    hex8(crc32(&out[HEAD..n]), &mut crc);
    let mut head = [0u8; HEAD];
    let mut h = 0;
    let (mut a, mut b) = ([0u8; 20], [0u8; 20]);
    let path = SLOTS[slot];
    push(
        &mut head,
        &mut h,
        &[
            MAGIC.as_bytes(),
            b" ",
            dec(seq + 1, &mut a),
            b" ",
            dec(neo_rt::clock(), &mut b),
            b" ",
            why.as_bytes(),
            b" ",
            &crc,
        ],
    );
    // The header pads to its fixed size with spaces, then a new line.
    while h < HEAD - 1 {
        head[h] = b' ';
        h += 1;
    }
    head[HEAD - 1] = b'\n';
    out[..HEAD].copy_from_slice(&head);
    // put() takes the name, then the bytes, in one buffer.
    let all = unsafe { &mut *core::ptr::addr_of_mut!(READ) };
    if path.len() + n > all.len() {
        return None;
    }
    all[..path.len()].copy_from_slice(path.as_bytes());
    all[path.len()..path.len() + n].copy_from_slice(&out[..n]);
    neo_rt::put(disk, &all[..path.len() + n], path.len()).ok()?;
    WRITTEN.fetch_add(1, Ordering::Relaxed);
    Some(c)
}

/// A slot's text when its header and CRC-32 check out: (seq, time, why,
/// body length) with the body in `READ`.
fn check(slot: usize) -> Option<(u64, u64, [u8; 8], usize)> {
    let disk = VOLUMES[DH0].1;
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(READ) };
    let n = crate::envver::read_small(disk, SLOTS[slot], buf);
    if n < 80 || n >= buf.len() {
        return None;
    }
    let head = core::str::from_utf8(&buf[..79]).ok()?;
    let mut w = head.split_whitespace();
    if w.next()? != MAGIC {
        return None;
    }
    let seq = w.next()?.parse::<u64>().ok()?;
    let time = w.next()?.parse::<u64>().ok()?;
    let why = w.next()?;
    let crc = u32::from_str_radix(w.next()?, 16).ok()?;
    if crc32(&buf[80..n]) != crc {
        return None;
    }
    let mut why8 = [b' '; 8];
    let k = why.len().min(8);
    why8[..k].copy_from_slice(&why.as_bytes()[..k]);
    Some((seq, time, why8, n))
}

/// The newest good slot and its sequence number (0 when none).
fn newest() -> (Option<usize>, u64) {
    let a = check(0).map(|x| x.0);
    let b = check(1).map(|x| x.0);
    match (a, b) {
        (Some(x), Some(y)) if y > x => (Some(1), y),
        (Some(x), _) => (Some(0), x),
        (None, Some(y)) => (Some(1), y),
        (None, None) => (None, 0),
    }
}

/// At start: the newest good snapshot comes back. Returns true when one
/// did.
pub fn restore(shell: &mut Shell) -> bool {
    let (Some(slot), _) = newest() else { return false };
    let Some((_, time, why, n)) = check(slot) else { return false };
    // Copied out: setting things below may read files into READ again.
    let mut body = [0u8; TEXT_LEN];
    let buf = unsafe { &*core::ptr::addr_of!(READ) };
    let len = n - 80;
    body[..len].copy_from_slice(&buf[80..n]);
    let text = core::str::from_utf8(&body[..len]).unwrap_or("");
    let mut c = Counts::default();
    let mut progs = [[0u8; 24]; 8];
    let mut progs_len = [0usize; 8];
    for line in text.lines() {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        match word {
            // ENVARC: stays the authority for what was saved there.
            "var" => {
                let name = rest.split(' ').next().unwrap_or("");
                if !name.is_empty() && crate::var_text(name).is_none() {
                    crate::set_var(rest);
                    c.vars += 1;
                }
            }
            "alias" => crate::alias(rest),
            "prompt" => crate::set_prompt(rest),
            "cd" => {
                if let Some(v) = VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(rest)) {
                    if crate::present(VOLUMES[v].1) {
                        shell.current = v;
                    }
                }
            }
            "hist" => {
                remember_line(rest.as_bytes());
                c.lines += 1;
            }
            "prog" if c.programs < progs.len() && rest.len() <= 24 => {
                progs[c.programs][..rest.len()].copy_from_slice(rest.as_bytes());
                progs_len[c.programs] = rest.len();
                c.programs += 1;
            }
            _ => {}
        }
    }
    let (_, _, _, hh, mm, _) = from_unix(time);
    let why = core::str::from_utf8(&why).unwrap_or("").trim();
    let (sr_why, en_why) = match why {
        "auto" => ("automatski snimak", "automatic snapshot"),
        "restart" => ("restart", "restart"),
        _ => ("snimak", "snapshot"),
    };
    println!(
        "{} ({}, {:02}:{:02} UTC): {} {}, {} {}, {} {}.",
        tr("Nastavljaš gde si stao", "Picking up where you left off"),
        tr(sr_why, en_why),
        hh,
        mm,
        c.vars,
        tr("podešavanja", plural(c.vars, "setting", "settings")),
        c.programs,
        tr("programa", plural(c.programs, "program", "programs")),
        c.lines,
        tr("redova istorije", plural(c.lines, "line typed", "lines typed")),
    );
    if why == "auto" {
        println!(
            "{}",
            tr(
                "Posle nestanka struje: vraćen je poslednji automatski snimak. STATE FORGET počinje čisto.",
                "After a power cut: the last automatic snapshot came back. STATE FORGET starts clean."
            )
        );
    }
    for i in 0..c.programs {
        let name = core::str::from_utf8(&progs[i][..progs_len[i]]).unwrap_or("");
        let mut cmd = [0u8; 28];
        cmd[..name.len()].copy_from_slice(name.as_bytes());
        cmd[name.len()..name.len() + 2].copy_from_slice(b" &");
        shell.run(core::str::from_utf8(&cmd[..name.len() + 2]).unwrap_or(""));
    }
    true
}

/// A clean end (Shut down, ENDCLI): the snapshots go, so the next start
/// is clean.
pub fn forget(quiet: bool) -> usize {
    let disk = VOLUMES[DH0].1;
    let mut gone = 0;
    if writable(disk) {
        for s in SLOTS {
            if neo_rt::remove(disk, s).is_ok() {
                gone += 1;
            }
        }
    }
    if !quiet {
        if gone > 0 {
            println!(
                "{}",
                tr(
                    "STATE FORGET: snimci stanja su obrisani; sledeći start je čist.",
                    "STATE FORGET: the state snapshots are gone; the next start is clean."
                )
            );
        } else {
            println!("{}", tr("STATE FORGET: nema snimaka stanja.", "STATE FORGET: there are no state snapshots."));
        }
    }
    gone
}

/// Before Neo DOS ends: a restart saves, a clean end forgets.
pub fn at_end() {
    if ASKED.load(Ordering::Relaxed) {
        say_saved(save("restart"), true);
    } else {
        forget(true);
    }
}

fn say_saved(c: Option<Counts>, restart: bool) {
    match c {
        Some(c) => println!(
            "{} DH0:{} ({} {}, {} {}, {} {}){}",
            tr("Stanje sačuvano u", "State saved to"),
            DIR,
            c.vars,
            tr("podešavanja", plural(c.vars, "setting", "settings")),
            c.programs,
            tr("programa", plural(c.programs, "program", "programs")),
            c.lines,
            tr("redova istorije", plural(c.lines, "line typed", "lines typed")),
            if restart { tr("; sada reset OS-a.", "; now the OS reset.") } else { tr(".", ".") }
        ),
        None => println!(
            "{}",
            tr(
                "Stanje nije sačuvano: nema diska u koji se piše (DH0:).",
                "The state was not saved: there is no disk to write to (DH0:)."
            )
        ),
    }
}

/// STATE [SHOW | SAVE | FORGET | AUTO <minutes>|OFF].
pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let mut low = [0u8; 16];
    match w.next().map(|s| crate::lower(s, &mut low)) {
        None | Some("show") => show(),
        Some("save") | Some("sacuvaj") | Some("snimi") => say_saved(save("save"), false),
        Some("forget") | Some("zaboravi") => {
            forget(false);
        }
        Some("auto") => match w.next() {
            Some(v) if v.eq_ignore_ascii_case("off") || v == "0" => {
                crate::setenv("SAVE stateauto off");
                println!("{}", tr("Automatski snimak je isključen.", "The automatic snapshot is off."));
            }
            Some(v) if v.parse::<u64>().is_ok_and(|m| (1..=1440).contains(&m)) => {
                let mut line = [0u8; 40];
                let n = 15 + v.len();
                line[..15].copy_from_slice(b"SAVE stateauto ");
                line[15..n].copy_from_slice(v.as_bytes());
                crate::setenv(core::str::from_utf8(&line[..n]).unwrap_or(""));
                BEATS.store(0, Ordering::Relaxed);
                println!(
                    "{} {} {}.",
                    tr("Automatski snimak na svakih", "Automatic snapshot every"),
                    v,
                    tr("minuta", "minutes")
                );
            }
            _ => println!("STATE AUTO <1..1440 minutes> | OFF"),
        },
        Some(_) => println!("STATE [SHOW | SAVE | FORGET | AUTO <minutes>|OFF]"),
    }
}

fn show() {
    let every = interval();
    if every == 0 {
        println!(
            "{}",
            tr(
                "Automatski snimak: isključen (STATE AUTO 5 ga pali).",
                "Automatic snapshot: off (STATE AUTO 5 turns it on)."
            )
        );
    } else {
        println!(
            "{} {} {} ({}: {}).",
            tr("Automatski snimak na svakih", "Automatic snapshot every"),
            every,
            tr("minuta", "minutes"),
            tr("ove sesije", "this session"),
            WRITTEN.load(Ordering::Relaxed)
        );
    }
    println!(
        "{}",
        tr(
            "U slučaju nestanka struje ste 5 minuta nazad gde ste stali.",
            "If the power goes out, you are 5 minutes back where you left off."
        )
    );
    let mut any = false;
    for slot in 0..2 {
        if let Some((seq, time, why, n)) = check(slot) {
            let (_, _, _, hh, mm, _) = from_unix(time);
            println!(
                "  DH0:{}  #{}  {:02}:{:02} UTC  {}  {} B",
                SLOTS[slot],
                seq,
                hh,
                mm,
                core::str::from_utf8(&why).unwrap_or("").trim(),
                n
            );
            any = true;
        }
    }
    if !any {
        println!(
            "{}",
            tr("  Nema snimaka stanja (STATE SAVE pravi jedan).", "  No state snapshots (STATE SAVE makes one).")
        );
    }
    println!(
        "{}",
        tr(
            "Restart i tri prsta (drži 2 s) prvo snimaju stanje, pa resetuju OS. Tvrdi reset (Shift+Shift+Esc) ne snima ništa.",
            "Restart and the three-finger salute (hold 2 s) save the state first, then reset the OS. The hard reset (Shift+Shift+Esc) saves nothing."
        )
    );
}
