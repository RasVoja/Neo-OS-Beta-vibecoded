//! Step 1424 first part: the thin status strip. One line a few pixels
//! high under the menu bar lights amber when something waits for you
//! (the disk nearly full or failing, memory low, documents left open by
//! a crash),
//! cyan while today's tasks are open, green when all of them are done.
//! A click on it, or `LIGHTS` (SR `SVETLA`), says why and what to do.
//!
//! End user: a glance at the top says whether all is well.
//! Power user: Neo DOS checks after commands (at most every 30 s) and
//! tells the desk only a change (desk tag 55 `STATUS_LIGHT`); `LIGHTS
//! OFF|ON` keeps it in ENVARC:lights. With the Calm effects only amber
//! shows, as quiet as the rest of the desk.
//!
//! Inspired by: the "micro-HUD" of task dashboards (2020s), the Amiga's
//! power and disk lights (1985), macOS menu bar extras (2001).

use crate::{tr, Shell, Txt, VOLUMES};
use core::sync::atomic::{AtomicU64, Ordering};
use neo_rt::println;

const OFF: u64 = 0;
const CYAN: u64 = 1;
const GREEN: u64 = 2;
const AMBER: u64 = 3;

/// What the desk shows now (+1, so 0 means "not told yet").
static SHOWN: AtomicU64 = AtomicU64::new(0);
static LAST: AtomicU64 = AtomicU64::new(0);

/// One reason: its colour and its words.
struct Why {
    colour: u64,
    text: Txt,
}

fn reasons(shell: &Shell, out: &mut [Option<Why>; 6]) -> u64 {
    let mut k = 0;
    let mut add = |colour: u64, text: Txt| {
        if k < out.len() {
            out[k] = Some(Why { colour, text });
            k += 1;
        }
    };
    // The disk: under a tenth free, or under 1 GB.
    let (_, dh0) = VOLUMES[crate::DH0];
    if !neo_rt::volume_in_memory(dh0) {
        if let (Ok((true, free)), Ok(used)) = (neo_rt::volume_status(dh0), neo_rt::volume_used(dh0)) {
            let all = free + used;
            if all > 0 && (free * 10 < all || free < 1 << 30) {
                let mut t = Txt::new();
                t.push(tr("Disk DH0: je skoro pun: ", "The disk DH0: is nearly full: ").as_str());
                let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} MiB. ", free / (1024 * 1024)));
                t.push(tr("CLEAN predlaže šta da skloniš.", "CLEAN suggests what to put away.").as_str());
                add(AMBER, t);
            }
        }
    }
    // The NVMe disk's own health (step 763, the Lamp on the Bar).
    match crate::health::verdict() {
        2 => {
            let mut t = Txt::new();
            t.push(
                tr(
                    "Disk se kvari: kopiraj svoj rad odmah (BACKUP DH0:); DISKHEALTH kaže zašto.",
                    "The disk is failing: copy your work now (BACKUP DH0:); DISKHEALTH says why.",
                )
                .as_str(),
            );
            add(AMBER, t);
        }
        1 => {
            let mut t = Txt::new();
            t.push(
                tr(
                    "Disk je star ili vruć: napravi rezervnu kopiju uskoro; DISKHEALTH kaže više.",
                    "The disk is old or hot: make a backup soon; DISKHEALTH says more.",
                )
                .as_str(),
            );
            add(AMBER, t);
        }
        _ => {}
    }
    // Memory under a tenth.
    if let Ok(st) = neo_rt::stats() {
        if st.ram_frames > 0 && st.free_frames * 10 < st.ram_frames {
            let mut t = Txt::new();
            t.push(
                tr("Memorija je pri kraju; TASKS pokazuje ko je troši.", "Memory is low; TASKS shows who uses it.")
                    .as_str(),
            );
            add(AMBER, t);
        }
    }
    // Documents left open by a crash or a power cut.
    let left = crate::session::left_open(shell);
    if left > 0 {
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(
            &mut t,
            format_args!(
                "{} {} {}",
                tr("Ostalo otvoreno posle pada:", "Left open after a crash:").as_str(),
                left,
                tr("dokumenata; SESIJA NAZAD ih vraća.", "documents; SESSION BACK brings them back.").as_str()
            ),
        );
        add(AMBER, t);
    }
    // Today's tasks.
    let (open, done) = crate::today::counts(shell);
    if open > 0 {
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(
            &mut t,
            format_args!(
                "{} {}; TODAY {}",
                tr("Otvorenih zadataka za danas:", "Open tasks for today:").as_str(),
                open,
                tr("ih pokazuje.", "shows them.").as_str()
            ),
        );
        add(CYAN, t);
    } else if done > 0 {
        let mut t = Txt::new();
        t.push(tr("Svi današnji zadaci su gotovi.", "All of today's tasks are done.").as_str());
        add(GREEN, t);
    }
    // The strongest colour wins: amber, then cyan, then green.
    let mut best = OFF;
    for w in out.iter().flatten() {
        best = match (best, w.colour) {
            (AMBER, _) | (_, AMBER) => AMBER,
            (CYAN, _) | (_, CYAN) => CYAN,
            _ => GREEN,
        };
    }
    best
}

fn off_by_hand() -> bool {
    crate::var_text("lights").is_some_and(|v| v.trim().eq_ignore_ascii_case("off"))
}

fn tell(colour: u64) {
    let c = if off_by_hand() { OFF } else { colour };
    if SHOWN.swap(c + 1, Ordering::Relaxed) != c + 1 {
        neo_rt::tell_desk(neo_rt::STATUS_LIGHT, c, 0);
    }
}

/// After a command: checks again at most every 30 seconds.
pub fn tick(shell: &Shell) {
    let now = neo_rt::clock();
    if now < LAST.load(Ordering::Relaxed) + 30 {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    let mut out = [const { None }; 6];
    tell(reasons(shell, &mut out));
}

/// LIGHTS [OFF|ON] (SR SVETLA): every light and why.
pub fn command(shell: &Shell, arg: &str) {
    let a = arg.trim();
    if a.eq_ignore_ascii_case("off") || a.eq_ignore_ascii_case("on") {
        let mut line = Txt::new();
        line.push("save lights ");
        line.push(if a.eq_ignore_ascii_case("off") { "off" } else { "on" });
        crate::setenv(line.as_str());
    }
    let mut out = [const { None }; 6];
    let best = reasons(shell, &mut out);
    LAST.store(neo_rt::clock(), Ordering::Relaxed);
    tell(best);
    let name = |c: u64| match c {
        AMBER => tr("žuto (čeka tebe)", "amber (waiting for you)"),
        CYAN => tr("plavo (radi se)", "cyan (working)"),
        GREEN => tr("zeleno (gotovo)", "green (done)"),
        _ => tr("ugašeno (sve je mirno)", "off (all is quiet)"),
    };
    if off_by_hand() {
        println!(
            "{}",
            tr("Traka stanja je isključena (LIGHTS ON je pali).", "The status strip is off (LIGHTS ON turns it on).")
                .as_str()
        );
    } else {
        println!("{} {}", tr("Traka stanja:", "Status strip:").as_str(), name(best).as_str());
    }
    for w in out.iter().flatten() {
        let mark = match w.colour {
            AMBER => "[!]",
            CYAN => "[~]",
            _ => "[+]",
        };
        println!("  {} {}", mark, w.text.as_str());
    }
    if out[0].is_none() {
        println!("  {}", tr("Ništa ne čeka.", "Nothing waits.").as_str());
    }
}
