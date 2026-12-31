//! `ARENA22` (step 1378, docs/ACHIEVEMENTS.md section 6): Arena 22: Day
//! One, the first Neo game and the system test after the 2.5D Room.
//!
//! - `ARENA22`: the game in its window (Programs › Games and awards ›
//!   Arena 22: Day One). Game mode comes on by itself with GAMEMODE
//!   AUTO; when the day ends the awards it earned are given (`TROPHY`).
//! - `ARENA22 BENCH`: the speed test: the demo drawn 300 times in its
//!   window as fast as it goes; frames a second, the first frame's time
//!   and the most objects drawn.
//! - `ARENA22 SIM [seconds]`: the demo played without a screen (90 s of
//!   game time by default): drones down, objects broken, the most things
//!   moving at once, and how long it took.
//! - `ARENA22 AWARDS`: the ten awards of Day One (as `TROPHY LIST`).
//!
//! Neo BASIC: `ARENA22`, `ARENA22 BENCH`.

use crate::{tr, Shell, RAM, VOLUMES};
use neo_rt::println;

fn write_cfg(bench: bool) -> bool {
    let sr = tr("sr", "en").as_str() == "sr";
    let mut t = crate::Txt::new();
    t.push("arena22.cfg");
    t.push(if sr { "lang sr\n" } else { "lang en\n" });
    t.push(if bench { "mode bench\n" } else { "mode play\n" });
    // Step 797: where the game's sound goes and how loud (GAMESOUND).
    crate::gamesound::cfg_lines(&mut t);
    // Step 1468: the sound font the game plays its moments in.
    crate::soundfont::for_programs().line(&mut |s| t.push(s));
    neo_rt::put(VOLUMES[RAM].1, t.as_str().as_bytes(), "arena22.cfg".len()).is_ok()
}

/// Starts the game's program with RAM: as its handle 0; its exit code.
fn start(shell: &mut Shell) -> Option<i64> {
    let Some(f) = shell.find_program("arena22") else {
        println!("ARENA22: {}", tr("nema programa C:arena22.", "the program C:arena22 is missing."));
        return None;
    };
    let game = crate::modes::game_before("arena22");
    let r = match neo_rt::spawn(f, VOLUMES[RAM].1) {
        Ok(id) => neo_rt::wait(id).ok(),
        Err(e) => {
            println!("ARENA22: {} ({:?})", tr("ne može da počne", "cannot start"), e);
            None
        }
    };
    crate::modes::game_after(game);
    crate::close_after(f, r)
}

fn read_out(buf: &mut [u8; 256]) -> &str {
    let mut n = 0;
    if let Ok(h) = neo_rt::open(VOLUMES[RAM].1, "arena22.out") {
        n = neo_rt::read(h, buf, 0).unwrap_or(0);
        let _ = neo_rt::close(h);
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn value(text: &str, key: &str) -> u64 {
    text.lines()
        .filter_map(|l| l.split_once(' '))
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0)
}

pub fn command(shell: &mut Shell, arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    let is = |en: &str, sr: &str| first.eq_ignore_ascii_case(en) || first.eq_ignore_ascii_case(sr);
    if is("sim", "sim") {
        let secs = rest.parse::<u64>().unwrap_or(90).clamp(1, 600);
        let (t0, hz) = crate::ticks();
        let r = neo_arena22::simulate(22, secs * neo_arena22::HZ as u64);
        let (t1, _) = crate::ticks();
        let ms = t1.saturating_sub(t0) * 1000 / hz.max(1);
        println!(
            "Arena 22 SIM: {} s {} {} ms. {} {}, {} {}, {} {}, {} {}.",
            secs,
            tr("igre bez ekrana za", "of game without a screen in"),
            ms,
            tr("dronova oboreno", "drones down"),
            r.drones_down,
            tr("predmeta srušeno", "objects broken"),
            r.props_broken,
            tr("najviše u pokretu", "most moving at once"),
            r.most_moving,
            tr("najviše nacrtano", "most drawn"),
            r.most_drawn
        );
        return;
    }
    if is("bench", "brzina") {
        if !write_cfg(true) {
            println!("ARENA22 BENCH: {}", tr("RAM: nije za upis.", "RAM: cannot be written."));
            return;
        }
        let Some(frames) = start(shell) else { return };
        let mut buf = [0u8; 256];
        let out = read_out(&mut buf);
        let total = value(out, "total_ms").max(1);
        if frames <= 0 || out.is_empty() {
            println!("ARENA22 BENCH: {} ({})", tr("prozor nije otvoren, nema stola", "no window, no desk"), frames);
            return;
        }
        println!(
            "Arena 22 BENCH: {} {} {} ms ({} {}), {} {} ms, {} {}.",
            value(out, "frames"),
            tr("slika za", "frames in"),
            total,
            value(out, "frames") * 1000 / total,
            tr("slika u sekundi", "frames a second"),
            tr("prva slika", "first frame"),
            value(out, "first_ms"),
            tr("najviše objekata", "most objects"),
            value(out, "objects")
        );
        println!(
            "  {} {} ms ({} {}, neo-3dsound).",
            tr("Zvuk: 10 miksova svih 8 zvukova za", "Sound: 10 mixes of all 8 sounds in"),
            value(out, "mix10_ms"),
            value(out, "mix_frames"),
            tr("okvira po miksu", "frames a mix")
        );
        println!(
            "  {}",
            tr(
                "Put crtanja: procesor (CPU). OpenGL i Vulkan putevi dolaze sa koracima 1255 do 1257.",
                "Drawing path: the CPU. The OpenGL and Vulkan paths come with steps 1255 to 1257."
            )
        );
        return;
    }
    if is("awards", "odlicja") {
        crate::trophy::command(shell, "list");
        return;
    }
    if !arg.is_empty() && !is("play", "igraj") {
        println!("ARENA22 [PLAY | BENCH | SIM [{}] | AWARDS]", tr("sekunde", "seconds"));
        return;
    }
    if !write_cfg(false) {
        println!("ARENA22: {}", tr("RAM: nije za upis.", "RAM: cannot be written."));
        return;
    }
    println!(
        "{}",
        tr(
            "Arena 22: Prvi dan. Strelice ili W A S D, Space puca, Ctrl+Space ili X drugo oružje, klik nišani i puca, H savet, M zvuk, Esc pauza.",
            "Arena 22: Day One. Arrows or W A S D, Space fires, Ctrl+Space or X the second weapon, a click aims and fires, H a hint, M sound, Esc pauses."
        )
    );
    let Some(code) = start(shell) else { return };
    if code < 0 {
        println!("ARENA22: {} {}", tr("završen sa", "ended with"), code);
        return;
    }
    let mut new = 0;
    for (k, a) in neo_trophy::DAY_ONE.iter().enumerate() {
        if code >> k & 1 != 0 && crate::trophy::give(a.id) {
            new += 1;
        }
    }
    if code >> 16 & 1 != 0 {
        println!("{} {}", tr("Prvi dan je završen. Novih odličja:", "Day One is done. New awards:"), new);
    } else if new > 0 {
        println!("{} {}", tr("Novih odličja:", "New awards:"), new);
    }
}
