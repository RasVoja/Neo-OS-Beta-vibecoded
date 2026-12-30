//! LEVEL / NIVO (steps 401 to 404 and 408, first parts): which of the
//! three levels of docs/REQUIREMENTS (Minimum, Optimal, Maximum) this PC
//! reaches, part by part (processor, memory, storage, graphics, screen),
//! worked out from what Fortress found. `LEVEL SET <part|ALL> MIN|OPT|MAX`
//! overrides a part (kept in `ENVARC:level`), `LEVEL SET ALL AUTO` goes
//! back to what was found. The desk profile (404) follows the level: on
//! Minimum the effects start Off, on Optimal Calm, on Maximum Full, unless
//! you chose them yourself. `LEVEL CHECK` (408) remembers the hardware in
//! `ENVARC:hwprint` and, once that is there, says in one line at start when
//! the processor, memory, cores or graphics card changed.
//!
//! Inspired by: the Windows Experience Index (Windows Vista, 2007), the
//! game settings that pick Low, Medium or High by themselves (PC games,
//! 2000s), the Amiga's chip set check at start (Kickstart, 1985).

use crate::{setenv, tr, var_text, KEYBOARD};
use neo_rt::lang::Txt;
use neo_rt::println;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lv {
    Min,
    Opt,
    Max,
}

impl Lv {
    fn name(self) -> Txt {
        match self {
            Lv::Min => tr("Minimum", "Minimum"),
            Lv::Opt => tr("Optimalno", "Optimal"),
            Lv::Max => tr("Maksimum", "Maximum"),
        }
    }
    fn word(self) -> &'static str {
        match self {
            Lv::Min => "min",
            Lv::Opt => "opt",
            Lv::Max => "max",
        }
    }
    fn parse(w: &str) -> Option<Lv> {
        let w = w.to_ascii_lowercase_txt();
        match w.as_str() {
            "min" | "minimum" => Some(Lv::Min),
            "opt" | "optimal" | "optimalno" => Some(Lv::Opt),
            "max" | "maximum" | "maksimum" => Some(Lv::Max),
            _ => None,
        }
    }
}

trait Lower {
    fn to_ascii_lowercase_txt(&self) -> Txt;
}
impl Lower for str {
    fn to_ascii_lowercase_txt(&self) -> Txt {
        let mut t = Txt::new();
        for c in self.chars() {
            let mut b = [0u8; 4];
            t.push(c.to_ascii_lowercase().encode_utf8(&mut b));
        }
        t
    }
}

/// The parts, with their names in ENVARC:level.
const PARTS: [(&str, &str, &str); 5] = [
    ("cpu", "Procesor", "Processor"),
    ("ram", "Memorija", "Memory"),
    ("disk", "Disk", "Storage"),
    ("gfx", "Grafika", "Graphics"),
    ("screen", "Ekran", "Screen"),
];

/// What Fortress found, for the levels and the fingerprint.
pub struct Found {
    pub mib: u64,
    pub cores: u64,
    pub x86_level: u64,
    pub family: Txt,
    pub gpu: Txt,
    pub class: u64,
    pub width: u64,
    pub nvme: bool,
}

fn ask(what: u64, buf: &mut [u8]) -> &str {
    let n = neo_rt::hardware(KEYBOARD, what, buf).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

pub fn found() -> Found {
    let mib = neo_rt::stats().map(|s| s.ram_frames * 4096 / (1024 * 1024)).unwrap_or(0);
    let mut buf = [0u8; 8192];
    let cores = ask(neo_rt::HW_CPU, &mut buf).split_whitespace().next().and_then(|w| w.parse().ok()).unwrap_or(1);
    let prof = ask(neo_rt::HW_PROFILE, &mut buf);
    let x86_level = prof
        .lines()
        .find_map(|l| l.strip_prefix("x86-64 level: v"))
        .and_then(|r| r.get(..1))
        .and_then(|d| d.parse().ok())
        .unwrap_or(0);
    let mut family = Txt::new();
    if let Some(l) = prof.lines().find(|l| l.starts_with("CPU family ")) {
        // "CPU family 0x17, model 0x31, stepping 0: ..." -> "17/31"
        let mut w = l.split([' ', ',']).filter(|w| w.starts_with("0x"));
        family.push(w.next().unwrap_or("0x0").trim_start_matches("0x"));
        family.push("/");
        family.push(w.next().unwrap_or("0x0").trim_start_matches("0x"));
    }
    let class = crate::gfx_record("class");
    let width = crate::gfx_record("w");
    let gfx = ask(neo_rt::HW_GFX, &mut buf);
    let mut gpu = Txt::new();
    if let Some(id) =
        gfx.lines().find(|l| l.starts_with("record ")).and_then(|l| l.split(' ').find_map(|w| w.strip_prefix("id=")))
    {
        gpu.push(id);
    }
    let pci = ask(neo_rt::HW_PCI, &mut buf);
    let nvme = pci.lines().any(|l| l.split_whitespace().nth(2).is_some_and(|c| c.starts_with("0108")));
    Found { mib, cores, x86_level, family, gpu, class, width, nvme }
}

/// The level each part reaches by itself (docs/REQUIREMENTS section 1).
fn measured(f: &Found) -> [Lv; 5] {
    let cpu = if f.x86_level >= 3 && f.cores >= 12 {
        Lv::Max
    } else if f.x86_level >= 3 && f.cores >= 6 {
        Lv::Opt
    } else {
        Lv::Min
    };
    let ram = if f.mib >= 56 * 1024 {
        Lv::Max
    } else if f.mib >= 14 * 1024 {
        Lv::Opt
    } else {
        Lv::Min
    };
    let disk = if f.nvme { Lv::Opt } else { Lv::Min };
    let gfx = match f.class {
        0 | 1 => Lv::Min,
        2 => Lv::Opt,
        _ => Lv::Max,
    };
    let screen = if f.width >= 3840 {
        Lv::Max
    } else if f.width >= 1920 {
        Lv::Opt
    } else {
        Lv::Min
    };
    [cpu, ram, disk, gfx, screen]
}

fn overrides() -> &'static str {
    var_text("level").unwrap_or("").trim_matches('"')
}

fn override_of(part: &str) -> Option<Lv> {
    overrides().split(',').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k.eq_ignore_ascii_case(part) || k == "all").then(|| Lv::parse(v)).flatten()
    })
}

/// Step 403: started from the boot menu's *Minimum profile* entry.
pub fn boot_minimum() -> bool {
    let mut buf = [0u8; 8192];
    ask(neo_rt::HW_PROFILE, &mut buf).contains("the Minimum profile for this start")
}

/// The boot menu's normal entries (owner, 2026-12-27): Neo DOS waits in
/// the Neo menu instead of standing on the desk from the start.
pub fn dos_in_menu() -> bool {
    let mut buf = [0u8; 8192];
    ask(neo_rt::HW_PROFILE, &mut buf).contains("Neo DOS waits in the Neo menu")
}

/// The levels in use: measured, then what you set; everything Minimum
/// when the boot menu asked for it.
pub fn levels(f: &Found) -> [Lv; 5] {
    if boot_minimum() {
        return [Lv::Min; 5];
    }
    let mut l = measured(f);
    for (i, p) in PARTS.iter().enumerate() {
        if let Some(o) = override_of(p.0) {
            l[i] = o;
        }
    }
    l
}

/// The whole PC's level: its weakest part.
pub fn overall() -> Lv {
    *levels(&found()).iter().min().unwrap_or(&Lv::Min)
}

/// Step 404: the effects profile a desk starts with on this level, when
/// you did not choose one (`EFFECTS`).
pub fn desk_effects() -> &'static str {
    match overall() {
        Lv::Min => "off",
        Lv::Opt => "calm",
        Lv::Max => "full",
    }
}

fn fingerprint(f: &Found) -> Txt {
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!(
            "cpu={} cores={} ram={} gpu={}",
            f.family.as_str(),
            f.cores,
            (f.mib + 512) / 1024,
            if f.gpu.as_str().is_empty() { "-" } else { f.gpu.as_str() }
        ),
    );
    t
}

/// What changed between two fingerprints, in words (empty if nothing).
fn changes(old: &str, new: &str) -> Txt {
    let mut out = Txt::new();
    for (k, sr, en) in [
        ("cpu", "procesor", "processor"),
        ("cores", "broj jezgara", "cores"),
        ("ram", "memorija", "memory"),
        ("gpu", "grafička karta", "graphics card"),
    ] {
        let o = old.split(' ').find_map(|w| w.strip_prefix(k).and_then(|r| r.strip_prefix('=')));
        let n = new.split(' ').find_map(|w| w.strip_prefix(k).and_then(|r| r.strip_prefix('=')));
        if o != n {
            if !out.as_str().is_empty() {
                out.push(", ");
            }
            out.push(tr(sr, en).as_str());
            out.push(" ");
            out.push(o.unwrap_or("?"));
            out.push(" -> ");
            out.push(n.unwrap_or("?"));
        }
    }
    out
}

fn save_print(t: &str) {
    let mut line = Txt::new();
    line.push("save hwprint \"");
    line.push(t);
    line.push("\"");
    setenv(line.as_str());
}

/// At start (step 408): only once `ENVARC:hwprint` exists (`LEVEL CHECK`
/// made it), one line when the hardware changed, and the new print kept.
pub fn start_check() {
    if boot_minimum() {
        // Not saved: the next start is as before.
        setenv("effects off");
        println!(
            "{}",
            tr(
                "Minimalni profil za ovaj start (meni za pokretanje): efekti isključeni, svi delovi na Minimumu.",
                "The Minimum profile for this start (boot menu): effects off, every part at Minimum."
            )
        );
    }
    let Some(old) = var_text("hwprint") else { return };
    let old = old.trim_matches('"');
    let f = found();
    let new = fingerprint(&f);
    let ch = changes(old, new.as_str());
    if !ch.as_str().is_empty() {
        println!(
            "{} {}. {}",
            tr("Hardver se promenio:", "The hardware changed:"),
            ch.as_str(),
            tr("LEVEL pokazuje nivo.", "LEVEL shows the level.")
        );
        save_print(new.as_str());
    }
}

pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let op = w.next().unwrap_or("");
    let is = |a: &str, b: &str| op.eq_ignore_ascii_case(a) || op.eq_ignore_ascii_case(b);
    if is("check", "proveri") {
        let f = found();
        let new = fingerprint(&f);
        match var_text("hwprint").map(|t| t.trim_matches('"')) {
            None => println!(
                "{} {}",
                tr("Hardver je zapamćen (ENVARC:hwprint):", "The hardware is remembered (ENVARC:hwprint):"),
                new.as_str()
            ),
            Some(old) => {
                let ch = changes(old, new.as_str());
                if ch.as_str().is_empty() {
                    println!(
                        "{} {}",
                        tr("Hardver je isti kao prošli put:", "The hardware is the same as last time:"),
                        new.as_str()
                    );
                } else {
                    println!("{} {}.", tr("Hardver se promenio:", "The hardware changed:"), ch.as_str());
                }
            }
        }
        save_print(new.as_str());
        return;
    }
    if is("set", "postavi") {
        let (Some(part), Some(val)) = (w.next(), w.next()) else {
            println!("LEVEL SET <cpu|ram|disk|gfx|screen|all> <min|opt|max|auto>");
            return;
        };
        let part = part.to_ascii_lowercase_txt();
        let all = part.as_str() == "all" || part.as_str() == "sve";
        if !all && !PARTS.iter().any(|p| p.0 == part.as_str()) {
            println!("LEVEL SET: {} {}", tr("nepoznat deo:", "no such part:"), part.as_str());
            return;
        }
        let auto = val.eq_ignore_ascii_case("auto");
        let lv = Lv::parse(val);
        if !auto && lv.is_none() {
            println!("LEVEL SET: min, opt, max {} auto", tr("ili", "or"));
            return;
        }
        let mut out = Txt::new();
        if !all {
            for kv in overrides().split(',').filter(|kv| !kv.is_empty() && *kv != "-") {
                if kv.split_once('=').is_some_and(|(k, _)| k != part.as_str() && k != "all") {
                    if !out.as_str().is_empty() {
                        out.push(",");
                    }
                    out.push(kv);
                }
            }
        }
        if let Some(lv) = lv {
            if !out.as_str().is_empty() {
                out.push(",");
            }
            out.push(if all { "all" } else { part.as_str() });
            out.push("=");
            out.push(lv.word());
        }
        let mut line = Txt::new();
        line.push("save level ");
        line.push(if out.as_str().is_empty() { "-" } else { out.as_str() });
        setenv(line.as_str());
        println!("{} (ENVARC:level).", tr("Zapamćeno", "Kept"));
        show();
        return;
    }
    if is("apply", "primeni") {
        // Step 404: the desk profile follows the level (kept).
        let e = desk_effects();
        let mut line = Txt::new();
        line.push("save effects ");
        line.push(e);
        setenv(line.as_str());
        println!("{} {} (ENVARC:effects).", tr("Efekti prema nivou:", "Effects from the level:"), e);
        return;
    }
    if !op.is_empty() {
        println!("LEVEL [CHECK | APPLY | SET <{}> <min|opt|max|auto>]", tr("deo", "part"));
        return;
    }
    show();
}

fn show() {
    let f = found();
    let m = measured(&f);
    let l = levels(&f);
    println!("{}", tr("Nivo ovog računara (docs/REQUIREMENTS):", "This PC's level (docs/REQUIREMENTS):"));
    for (i, p) in PARTS.iter().enumerate() {
        let what = match i {
            0 => {
                let mut t = Txt::new();
                let _ = core::fmt::Write::write_fmt(&mut t, format_args!("x86-64 v{}, {} ", f.x86_level, f.cores));
                t.push(tr("jezgara", "cores").as_str());
                t
            }
            1 => {
                let mut t = Txt::new();
                let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} MiB", f.mib));
                t
            }
            2 => tr(if f.nvme { "NVMe" } else { "bez NVMe" }, if f.nvme { "NVMe" } else { "no NVMe" }),
            3 => {
                let mut t = Txt::new();
                let _ = core::fmt::Write::write_fmt(
                    &mut t,
                    format_args!("GPU {} {}", tr("klasa", "class").as_str(), f.class),
                );
                t
            }
            _ => {
                let mut t = Txt::new();
                let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{} px", f.width));
                t
            }
        };
        let set = if l[i] != m[i] { tr(" (postavljeno)", " (set)") } else { tr("", "") };
        println!("  {:<10} {:<10}{} ({})", tr(p.1, p.2).as_str(), l[i].name().as_str(), set.as_str(), what.as_str());
    }
    let all = *l.iter().min().unwrap_or(&Lv::Min);
    println!("{} {}", tr("Ceo računar:", "The whole PC:"), all.name().as_str());
    println!(
        "{} {}",
        tr("Efekti na početku (ako ih nisi sam izabrao):", "Effects at start (unless you chose them):"),
        desk_effects()
    );
}
