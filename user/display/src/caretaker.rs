//! The Caretaker (steps 207 to 209, docs/TASKS.md): the tasks grouped as
//! programs, the system's services and the kernel's own, with their
//! processor time and share, Pause or Resume, Close (BREAK) and *Why is
//! this running?*; and the temperature page with the last hour. The Bar
//! shows the processor's temperature by the clock, coloured by how close
//! it is to its limit; a click opens this page. The kernel gives the text
//! (TASKS and SENSORS); Pause, Resume and Close are typed into Neo DOS,
//! so the same rules hold there and here.
//!
//! Inspired by: the AmigaOS Exec task list and Scout (Amiga, 1990s), the
//! BeOS Deskbar's team menu (1996), the RISC OS task window (1987) and
//! GNOME System Monitor (2000s).

use core::sync::atomic::{AtomicU64, Ordering};

/// 0 closed, 1 the tasks, 2 the temperature.
pub static PAGE: AtomicU64 = AtomicU64::new(0);
/// The processor's temperature in tenths of a degree (0: none), its limit.
pub static TEMP: AtomicU64 = AtomicU64::new(0);
pub static CRIT: AtomicU64 = AtomicU64::new(0);
/// Dijana already fanned herself for this hot spell.
pub static FANNED: AtomicU64 = AtomicU64::new(0);

pub const ROWS: usize = 12;
pub const HOUR: usize = 60;

#[derive(Clone, Copy)]
pub struct Task {
    pub id: u64,
    pub name: [u8; 14],
    pub name_len: usize,
    /// 0 program, 1 system, 2 kernel.
    pub kind: u8,
    pub paused: bool,
    pub state: [u8; 9],
    pub state_len: usize,
    /// Hundredths of a second, and the share in percent.
    pub cpu: u64,
    pub share: u64,
}

const EMPTY: Task =
    Task { id: 0, name: [0; 14], name_len: 0, kind: 0, paused: false, state: [0; 9], state_len: 0, cpu: 0, share: 0 };

impl Task {
    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("?")
    }
    pub fn state(&self) -> &str {
        core::str::from_utf8(&self.state[..self.state_len]).unwrap_or("?")
    }
}

/// The idle task's share in percent at the last look (u64::MAX: not seen).
pub static IDLE_SHARE: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(u64::MAX);

/// The kernel's TASKS text, as rows: programs first, then the system's
/// services, then the kernel's own tasks (at most ROWS).
pub fn tasks(text: &str) -> ([Task; ROWS], usize) {
    let mut all = [EMPTY; 24];
    let mut n = 0;
    for line in text.lines() {
        let mut w = line.split_whitespace();
        let (Some(id), Some(name), Some(state), Some(kind), Some(cpu), Some(share)) =
            (w.next(), w.next(), w.next(), w.next(), w.next(), w.next())
        else {
            continue;
        };
        let Ok(id) = id.parse::<u64>() else { continue };
        if name == "idle" && kind == "kernel" {
            // Not a row: the processor's use is shown instead, as task
            // managers do (the owner, S-172 test: "normally usage is shown,
            // not idle").
            let idle: u64 = share.trim_end_matches('%').parse().unwrap_or(0);
            IDLE_SHARE.store(idle.min(100), core::sync::atomic::Ordering::Relaxed);
            continue;
        }
        if !matches!(kind, "program" | "system" | "kernel") {
            continue;
        }
        if n == all.len() {
            break;
        }
        let t = &mut all[n];
        t.id = id;
        t.name_len = name.len().min(14);
        t.name[..t.name_len].copy_from_slice(&name.as_bytes()[..t.name_len]);
        t.state_len = state.len().min(9);
        t.state[..t.state_len].copy_from_slice(&state.as_bytes()[..t.state_len]);
        t.paused = state == "paused";
        t.kind = match kind {
            "program" => 0,
            "system" => 1,
            _ => 2,
        };
        let (s, h) = cpu.split_once('.').unwrap_or((cpu, "0"));
        t.cpu = s.parse::<u64>().unwrap_or(0) * 100 + h.parse::<u64>().unwrap_or(0);
        t.share = share.trim_end_matches('%').parse().unwrap_or(0);
        n += 1;
    }
    let mut out = [EMPTY; ROWS];
    let mut k = 0;
    for kind in 0..3 {
        for t in all[..n].iter().filter(|t| t.kind == kind) {
            if k < ROWS {
                out[k] = *t;
                k += 1;
            }
        }
    }
    (out, k)
}

/// *Why is this running?* in one line, Serbian and English.
pub fn why(t: &Task) -> (&'static str, &'static str) {
    match (t.kind, t.name()) {
        (_, "idle") => (
            "Čeka kad niko drugi nema posla; njegov udeo je mir.",
            "Waits when nobody else has work; its share is rest.",
        ),
        (_, "boot") => (
            "Prvi zadatak jezgra; posle starta samo spava.",
            "The kernel's first task; after the start it only sleeps.",
        ),
        (_, "display") => ("Crta radni sto, prozore, Bar i mene.", "Draws the desk, the windows, the Bar and me."),
        (_, "keyboard") => {
            ("Čita tastere i šalje ih prozoru u fokusu.", "Reads the keys and sends them to the window in focus.")
        }
        (_, "terminal") => ("Prikazuje Neo DOS u prozoru.", "Shows Neo DOS in a window."),
        (_, "console") => ("Tekstualni ekran kad radnog stola nema.", "The text screen when there is no desk."),
        (_, "neodos") => {
            ("Komandna linija; preko nje radi i ovaj prozor.", "The command line; this window works through it too.")
        }
        (_, "runner") => ("Pokreće programe po spisku.", "Starts programs from a list."),
        (2, _) => ("Deo jezgra (USB, mreža, diskovi).", "Part of the kernel (USB, network, disks)."),
        _ => ("Ti si ga pokrenuo (RUN ili ikona).", "You started it (RUN or an icon)."),
    }
}

/// The SENSORS record line: temperature, limit and the last hour.
pub fn sensors(text: &str) -> (u64, u64, [u16; HOUR]) {
    let mut hour = [0u16; HOUR];
    let Some(rec) = text.lines().find_map(|l| l.strip_prefix("record ")) else { return (0, 0, hour) };
    let (mut temp, mut crit) = (0, 0);
    for kv in rec.split_whitespace() {
        match kv.split_once('=') {
            Some(("temp", v)) => temp = v.parse().unwrap_or(0),
            Some(("crit", v)) => crit = v.parse().unwrap_or(0),
            Some(("hour", v)) => {
                for (i, x) in v.split(',').take(HOUR).enumerate() {
                    hour[i] = x.parse().unwrap_or(0);
                }
            }
            _ => {}
        }
    }
    (temp, crit, hour)
}

/// How hot, from 0 (cool) to 3 (at the limit), against the limit.
pub fn heat(temp: u64, crit: u64) -> u8 {
    if temp == 0 || crit == 0 {
        return 0;
    }
    match temp * 100 / crit {
        0..=59 => 0,
        60..=79 => 1,
        80..=94 => 2,
        _ => 3,
    }
}

/// Reads the temperature for the Bar; true when the number changed.
pub fn poll(focus: neo_rt::Handle) -> bool {
    let mut buf = [0u8; 1024];
    let n = neo_rt::hardware(focus, neo_rt::HW_SENSORS, &mut buf).unwrap_or(0).min(buf.len());
    let (t, c, _) = sensors(core::str::from_utf8(&buf[..n]).unwrap_or(""));
    CRIT.store(c, Ordering::Relaxed);
    TEMP.swap(t, Ordering::Relaxed) / 10 != t / 10
}
