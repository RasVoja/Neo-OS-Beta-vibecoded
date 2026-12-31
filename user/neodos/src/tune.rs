//! Tuned for this PC (step 1477): `TUNE` (SR `UGODI`).
//!
//! - `TUNE TEST` measures eight whole jobs each way Neo can do them
//!   (windows, a larger desk, shadows, sprites, photos, the disk, checking
//!   the system on every processor, big blocks of memory) and says which
//!   way is fastest here. Nothing changes yet.
//! - `TUNE USE` keeps the fastest ways for this PC (`ENVARC:tune`) with
//!   the PC's number: another processor, card or disk is measured again at
//!   the next start.
//! - `TUNE OFF` goes back to the plain ways; `TUNE SHOW` says what is used.
//! - `TUNE TEST DISK` only the disk; `TUNE WINDOW` the bars.
//!
//! The rule (owner, 31 December 2026): a faster way is taken only when the
//! job gets at least a tenth faster; else the plainer one stays.
//!
//! End user: Prefs › Screen and power › *Tuned for this PC*, one button and
//! bars. Power user: the words above, `TUNE PATH <job> PLAIN|SSE2|AVX2`.
//!
//! Inspired by: SetPatch (AmigaOS, 1980s and 1990s); ATLAS (University of
//! Tennessee, 1990s).

use crate::ctxrun::{row, Ctx, Row};
use crate::tr;
use neo_fast::{Cover, Job, Path, JOBS, PATHS};
use neo_gfx::ctxmenu::Colors;
use neo_gfx::{Canvas, Event, Window};
use neo_rt::lang::Txt;
use neo_rt::println;
use neo_ui::Paint;

type Pair = (&'static str, &'static str);

/// The bars: the six drawing jobs of neo-fast, then the kernel's three.
const NAMES: [Pair; 9] = [
    ("Prozori i pozadine", "Windows and backgrounds"),
    ("Sto na 125 do 175 %", "The desk at 125 to 175 %"),
    ("Širenje redova slike", "Making picture rows wider"),
    ("Senke i noćno svetlo", "Shadows and night light"),
    ("Sprajtovi, Soba 2.5D", "Sprites, the 2.5D Room"),
    ("Boje fotografija i filma", "Colours of photos and film"),
    ("Čitanje sa diska", "Reading the disk"),
    ("Provera sistema", "Checking the system"),
    ("Veliki blokovi memorije", "Big blocks of memory"),
];
const WORDS: [&str; 6] = ["fill", "mix", "stretch", "tint", "keyed", "colour"];
const DISK: usize = 6;
const CORES: usize = 7;
const MEMORY: usize = 8;

/// What is used on this PC.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Choice {
    paths: u64,
    ahead: usize,
    flight: usize,
    large: bool,
    near: bool,
}

/// As before step 1477.
const PLAIN: Choice = Choice { paths: 0, ahead: 16, flight: 4, large: false, near: false };
/// Nothing measured: the widest path the processor has.
const FRESH: Choice = Choice { paths: 0xFFF, ahead: 16, flight: 4, large: false, near: true };

/// The bars: how many times faster than the plain way, times 100 (0 not
/// measured).
type Bars = [u32; 9];

#[derive(Clone, Copy)]
struct Found {
    choice: Choice,
    bars: Bars,
}

static mut LAST: Option<Found> = None;

fn ask<'a>(words: &str, buf: &'a mut [u8; 1024]) -> &'a str {
    buf[..words.len()].copy_from_slice(words.as_bytes());
    buf[words.len()] = 0;
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_TUNE, buf).unwrap_or(0).min(buf.len());
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// The number after `name=` in `text`.
fn number(text: &str, name: &str) -> Option<u64> {
    let v = text.split_whitespace().find_map(|w| w.strip_prefix(name)?.strip_prefix('='))?;
    v.parse().ok()
}

fn line<'a>(text: &'a str, name: &str) -> &'a str {
    text.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('=')).unwrap_or("?")
}

/// This PC's number, 0 when the kernel has none.
fn this_pc() -> u32 {
    let mut b = [0u8; 1024];
    u32::from_str_radix(line(ask("", &mut b), "pc"), 16).unwrap_or(0)
}

/// Puts a choice to work: here, in the kernel and on the desk.
fn put(c: &Choice) {
    neo_fast::unpack(c.paths);
    neo_rt::tell_desk(neo_rt::MENU_PREFS, 18, c.paths);
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!("set ahead={} flight={} large={} near={}", c.ahead, c.flight, c.large as u8, c.near as u8),
    );
    let mut b = [0u8; 1024];
    ask(t.as_str(), &mut b);
}

/// `ENVARC:tune`: the PC, the paths and the kernel's four, in one word.
fn read(text: &str) -> Option<(u32, Choice)> {
    let mut w = text.trim().split('-');
    let pc = u32::from_str_radix(w.next()?, 16).ok()?;
    let mut n = || w.next()?.parse::<u64>().ok();
    let c = Choice {
        paths: n()? & 0xFFF,
        ahead: (n()? as usize).clamp(1, 256),
        flight: (n()? as usize).clamp(1, 8),
        large: n()? != 0,
        near: n()? != 0,
    };
    Some((pc, c))
}

fn keep(c: &Choice) {
    let mut t = Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut t,
        format_args!(
            "save tune {:08x}-{}-{}-{}-{}-{}",
            this_pc(),
            c.paths,
            c.ahead,
            c.flight,
            c.large as u8,
            c.near as u8
        ),
    );
    crate::setenv(t.as_str());
}

/// `ENVARC:tune` at start: this PC's choice is put to work; a choice made
/// on another PC (or before a new processor, card or disk) is measured
/// again.
pub fn apply_env(name: &str, text: &str) {
    if !name.eq_ignore_ascii_case("tune") {
        return;
    }
    match read(text) {
        // Turned off by the owner: stays off, on a changed PC too.
        Some((pc, c)) if pc == this_pc() || c == PLAIN => put(&c),
        Some(_) => {
            put(&FRESH);
            unsafe { *core::ptr::addr_of_mut!(STALE) = true };
        }
        None => put(&FRESH),
    }
}

/// The kept choice was made for another PC.
static mut STALE: bool = false;

/// Called once Neo DOS runs: a changed PC is measured again.
pub fn after_start() {
    if !core::mem::take(unsafe { &mut *core::ptr::addr_of_mut!(STALE) }) {
        return;
    }
    println!(
        "{}",
        tr(
            "Ovaj računar se promenio (procesor, grafika ili disk): merim ponovo, nekoliko sekundi…",
            "This PC has changed (processor, card or disk): measuring again, a few seconds…"
        )
    );
    let f = test();
    keep(&f.choice);
    keep_bars(&f.bars);
}

// ---------------------------------------------------------------------
// Measuring.

#[cfg(target_arch = "x86_64")]
fn cycles() -> u64 {
    // RDTSC may be used by programs; constant rate on every PC Neo aims at.
    unsafe { core::arch::x86_64::_rdtsc() }
}

#[cfg(not(target_arch = "x86_64"))]
fn cycles() -> u64 {
    crate::ticks().0
}

const N: usize = 2048;
#[repr(align(64))]
struct Rows {
    a: [u32; N],
    b: [u32; N],
    out: [u32; N],
    cov: [Cover; N],
    share: [u32; N],
    y: [i16; N],
    c: [i16; N],
}
static mut ROWS: Rows =
    Rows { a: [0; N], b: [0; N], out: [0; N], cov: [Cover { a: 0, b: 0 }; N], share: [0; N], y: [0; N], c: [0; N] };

/// One round of a job: 64 rows of 2048 pixels.
fn round(job: Job, p: Path, r: &mut Rows) {
    for _ in 0..64 {
        let out = core::hint::black_box(&mut r.out[..]);
        match job {
            Job::Fill => neo_fast::fill_with(p, out, 0xECECEC),
            Job::Mix => neo_fast::mix_with(p, out, &r.a, &r.b, 77),
            Job::Stretch => neo_fast::stretch_with(p, out, &r.a, &r.cov, &r.share),
            Job::Tint => neo_fast::tint_with(p, out, (256, 240, 200)),
            Job::Keyed => neo_fast::keyed_with(p, out, &r.a, 0xFF_00FF),
            Job::Colour => neo_fast::colour_with(p, out, &r.y, &r.c, &r.c),
        }
    }
}

/// The least time of several rounds: what other tasks take does not count.
fn time(mut f: impl FnMut()) -> u64 {
    f();
    (0..9)
        .map(|_| {
            let t = cycles();
            f();
            cycles().saturating_sub(t)
        })
        .min()
        .unwrap_or(0)
        .max(1)
}

fn times(before: u64, after: u64) -> u32 {
    (before * 100 / after.max(1)).min(99_999) as u32
}

/// Copies between two halves of a big shared block, with large pages or
/// without; the time, or None when there is no memory.
fn memory(large: bool) -> Option<u64> {
    let mut b = [0u8; 1024];
    ask(if large { "set large=1" } else { "set large=0" }, &mut b);
    const PAGES: u64 = 4096; // 16 MiB
    let h = neo_rt::share(PAGES).ok()?;
    let m = neo_rt::map_device(h).ok();
    let _ = neo_rt::close(h);
    let m = m?;
    let n = PAGES as usize * 4096 / 8;
    // The program's own 16 MiB, mapped above.
    let words = unsafe { core::slice::from_raw_parts_mut(m as *mut u64, n) };
    // As the desk is put together: a 640 x 400 window from one picture of
    // 1920 x 1080 into another, at twelve places.
    let t = time(|| {
        let (from, to) = words.split_at_mut(n / 2);
        for k in 0..12 {
            let at = k * 40 * 960 + k * 50;
            for y in 0..400 {
                let row = at + y * 960..at + y * 960 + 320;
                to[row.clone()].copy_from_slice(&from[row]);
            }
        }
        core::hint::black_box(&to[0]);
    });
    let _ = neo_rt::unmap(m);
    Some(t)
}

/// Measures the disk; what the kernel found best, and how much faster.
fn disk(show: bool) -> Option<(usize, usize, u32)> {
    let mut b = [0u8; 1024];
    let t = ask("test disk", &mut b);
    if show {
        for l in t.lines().filter(|l| l.starts_with("read")) {
            let g = |k| number(l, k).unwrap_or(0);
            println!("  {:>5} KiB × {}: {:>6} MB/s", g("pieces") * 4, g("flight"), g("mbs"));
        }
        if let Some(e) = t.lines().find_map(|l| l.strip_prefix("error=")) {
            println!("  {}", e);
        }
    }
    let best = t.lines().find(|l| l.starts_with("best"))?;
    let g = |k| number(best, k).unwrap_or(0);
    // Against how Neo comes: 64 KiB, four requests.
    let usual = t.lines().find(|l| l.starts_with("read") && number(l, "pieces") == Some(16))?;
    Some((g("ahead") as usize, g("flight") as usize, times(g("mbs"), number(usual, "mbs").unwrap_or(0))))
}

fn fill_rows(r: &mut Rows) {
    for i in 0..N {
        r.a[i] = (i as u32).wrapping_mul(2_654_435_761) >> 8;
        r.b[i] = (i as u32).wrapping_mul(40_503) & 0xFF_FFFF;
        let (a, b, w) = neo_fast::cover(i as i32, 125, N as i32);
        r.cov[i] = Cover { a: a as u32, b: b as u32 };
        r.share[i] = neo_fast::share_of(w);
        r.y[i] = (i & 255) as i16;
        r.c[i] = (i * 7 & 255) as i16 - 128;
    }
}

/// All nine jobs; the choice by the rule of a tenth.
fn test() -> Found {
    // One command at a time uses the rows.
    let r = unsafe { &mut *core::ptr::addr_of_mut!(ROWS) };
    fill_rows(r);
    let mut f = Found { choice: PLAIN, bars: [0; 9] };
    for (k, job) in JOBS.into_iter().enumerate() {
        let plain = time(|| round(job, Path::Plain, r));
        let (mut best, mut least) = (Path::Plain, plain);
        for p in PATHS.into_iter().filter(|&p| p > Path::Plain && p <= neo_fast::widest()) {
            let t = time(|| round(job, p, r));
            // At least a tenth faster, or the plainer path stays.
            if t * 10 <= least * 9 {
                (best, least) = (p, t);
            }
        }
        f.choice.paths |= (best as u64) << (2 * k);
        f.bars[k] = times(plain, least);
    }
    let was = now();
    if let Some((ahead, flight, by)) = disk(false) {
        f.bars[DISK] = by;
        // Below a tenth the usual 64 KiB and four requests stay.
        if by >= 110 && ahead > 0 {
            f.choice.ahead = ahead;
            f.choice.flight = flight.max(1);
        }
    }
    let mut b = [0u8; 1024];
    let t = ask("test cores", &mut b);
    f.bars[CORES] = times(number(t, "one_us").unwrap_or(1), number(t, "all_us").unwrap_or(1));
    let (near, far) = (number(t, "near_ns").unwrap_or(0), number(t, "far_ns").unwrap_or(0));
    f.choice.near = near > 0 && far * 10 >= near * 11;
    if let (Some(small), Some(big)) = (memory(false), memory(true)) {
        f.bars[MEMORY] = times(small, big);
        f.choice.large = big * 10 <= small * 9;
    }
    // Measuring tried several ways: back to what was used.
    put(&was);
    // One command at a time writes and reads it.
    unsafe { LAST = Some(f) };
    f
}

/// What is used now, from the setting or as Neo comes.
fn now() -> Choice {
    match crate::var_text("tune").and_then(read) {
        Some((pc, c)) if pc == this_pc() || c == PLAIN => c,
        _ => FRESH,
    }
}

fn last_bars() -> Option<Bars> {
    if let Some(f) = unsafe { *core::ptr::addr_of!(LAST) } {
        return Some(f.bars);
    }
    let mut out = [0; 9];
    let text = crate::var_text("tunebars")?;
    for (o, w) in out.iter_mut().zip(text.trim().split('-')) {
        *o = w.parse().ok()?;
    }
    Some(out)
}

fn keep_bars(b: &Bars) {
    let mut t = Txt::new();
    t.push("save tunebars ");
    for (k, v) in b.iter().enumerate() {
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}{}", if k > 0 { "-" } else { "" }, v));
    }
    crate::setenv(t.as_str());
}

/// `3,5` or `3.5` from 350.
fn by_text(v: u32) -> Txt {
    let mut t = Txt::new();
    let comma = if crate::dos_lang() >= 2 { ',' } else { '.' };
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}{}{}", v / 100, comma, v / 10 % 10));
    t
}

/// Every path of every drawing job (`BENCH 25D`, step 1478).
pub fn bench_paths() {
    println!(
        "{}",
        tr("Putevi za crtanje, u odnosu na običan (TUNE):", "Paths for drawing, against the plain one (TUNE):")
    );
    // One command at a time uses the rows.
    let r = unsafe { &mut *core::ptr::addr_of_mut!(ROWS) };
    fill_rows(r);
    for (k, job) in JOBS.into_iter().enumerate() {
        let plain = time(|| round(job, Path::Plain, r));
        let mut t = Txt::new();
        for p in PATHS.into_iter().filter(|&p| p > Path::Plain && p <= neo_fast::widest()) {
            let took = time(|| round(job, p, r));
            let _ = core::fmt::Write::write_fmt(
                &mut t,
                format_args!("{} {}x  ", p.name(), by_text(times(plain, took)).as_str()),
            );
        }
        println!("  {:<28} {}", tr(NAMES[k].0, NAMES[k].1).as_str(), t.as_str());
    }
}

fn print_bars(b: &Bars) {
    for (n, &v) in NAMES.iter().zip(b) {
        if v == 0 {
            println!("  {:<28} {}", tr(n.0, n.1).as_str(), tr("nije mereno", "not measured").as_str());
            continue;
        }
        let bar = (v as usize / 25).clamp(1, 32);
        println!(
            "  {:<28} {:>5}x {}",
            tr(n.0, n.1).as_str(),
            by_text(v).as_str(),
            &"################################"[..bar]
        );
    }
}

fn path_name(paths: u64, k: usize) -> &'static str {
    match paths >> (2 * k) & 3 {
        3 => neo_fast::widest().name(),
        n => Path::from(n as u8).name(),
    }
}

fn show() {
    let mut b = [0u8; 1024];
    let t = ask("", &mut b);
    println!("{} {}", tr("Ovaj računar:", "This PC:"), line(t, "cpu"));
    println!(
        "  {} {}, {} {}; GPU {}; {} {}",
        number(t, "cores").unwrap_or(1),
        tr("procesora", "processors").as_str(),
        t.lines().find(|l| l.starts_with("islands")).and_then(|l| number(l, "islands")).unwrap_or(1),
        tr("ostrva L3 keša", "L3 cache islands").as_str(),
        line(t, "gpu"),
        tr("disk", "disk").as_str(),
        line(t, "disk")
    );
    if line(t, "cpu").contains("3945WX") {
        println!(
            "{}",
            tr(
                "Gotov profil: Threadripper PRO 3945WX (Zen 2). UGODI TEST ga proverava.",
                "Ready profile: Threadripper PRO 3945WX (Zen 2). TUNE TEST checks it."
            )
        );
    }
    let kept = crate::var_text("tune").and_then(read).is_some_and(|k| k.0 == this_pc());
    let c = now();
    println!(
        "{}",
        if c == PLAIN {
            tr("Isključeno: svuda običan način.", "Turned off: the plain way everywhere.")
        } else if kept {
            tr("U upotrebi: izmereno za ovaj računar.", "In use: measured for this PC.")
        } else {
            tr(
                "U upotrebi: kako Neo dolazi (još nije mereno: UGODI TEST).",
                "In use: as Neo comes (not measured yet: TUNE TEST).",
            )
        }
    );
    for (k, w) in WORDS.iter().enumerate() {
        println!("  {:<8} {:<6} {}", w, path_name(c.paths, k), tr(NAMES[k].0, NAMES[k].1).as_str());
    }
    println!(
        "  {} {} KiB × {}; {} {}; {} {}",
        tr("disk", "disk").as_str(),
        c.ahead * 4,
        c.flight,
        tr("velike stranice", "large pages").as_str(),
        if c.large { tr("da", "yes") } else { tr("ne", "no") }.as_str(),
        tr("blizu na L3", "near on L3").as_str(),
        if c.near { tr("da", "yes") } else { tr("ne", "no") }.as_str()
    );
}

fn use_it() {
    let f = match unsafe { *core::ptr::addr_of!(LAST) } {
        Some(f) => f,
        None => test(),
    };
    put(&f.choice);
    keep(&f.choice);
    keep_bars(&f.bars);
}

fn off() {
    put(&PLAIN);
    keep(&PLAIN);
}

/// TUNE [TEST [DISK]|USE|OFF|SHOW|WINDOW|PATH <job> <path>].
pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("show");
    let second = w.next().unwrap_or("");
    let is = |all: &[&str]| all.iter().any(|a| first.eq_ignore_ascii_case(a));
    if is(&["show", "pokazi"]) {
        show();
        println!("UGODI TEST | USE | OFF | SHOW | WINDOW   (TUNE)");
    } else if is(&["test", "izmeri"]) && second.eq_ignore_ascii_case("disk") {
        println!(
            "{}",
            tr("Disk, čitanje (komad × zahteva odjednom):", "The disk, reading (piece × requests at once):")
        );
        if let Some((ahead, flight, by)) = disk(true) {
            println!(
                "{} {} KiB × {}, {}x {}",
                tr("Najbolje:", "Best:"),
                ahead * 4,
                flight,
                by_text(by).as_str(),
                tr("u odnosu na 64 KiB × 4 (kako Neo dolazi)", "against 64 KiB × 4 (as Neo comes)").as_str()
            );
        }
    } else if is(&["test", "izmeri"]) {
        println!("{}", tr("Merim devet poslova, nekoliko sekundi…", "Measuring nine jobs, a few seconds…"));
        let f = test();
        println!("{}", tr("Koliko puta brže od običnog načina:", "How many times faster than the plain way:"));
        print_bars(&f.bars);
        println!(
            "{}",
            tr(
                "UGODI USE koristi ovo; UGODI OFF vraća obično.",
                "TUNE USE takes this; TUNE OFF goes back to the plain ways."
            )
        );
    } else if is(&["use", "koristi"]) {
        use_it();
        println!(
            "{}",
            tr(
                "Podešeno za ovaj računar. UGODI OFF vraća obično.",
                "Tuned for this PC. TUNE OFF goes back to the plain ways."
            )
        );
    } else if is(&["off", "vrati"]) {
        off();
        println!("{}", tr("Obični načini, kao pre podešavanja.", "The plain ways, as before tuning."));
    } else if is(&["window", "prozor"]) {
        window();
    } else if is(&["path", "put"]) {
        let job = WORDS.iter().position(|j| second.eq_ignore_ascii_case(j));
        let p = w.next().and_then(|n| PATHS.into_iter().find(|p| n.eq_ignore_ascii_case(p.name())));
        let (Some(k), Some(p)) = (job, p) else {
            println!("TUNE PATH FILL|MIX|STRETCH|TINT|KEYED|COLOUR PLAIN|SSE2|AVX2");
            return;
        };
        let mut c = now();
        c.paths = c.paths & !(3 << (2 * k)) | (p.min(neo_fast::widest()) as u64) << (2 * k);
        put(&c);
        keep(&c);
        println!("{} {}", WORDS[k], path_name(c.paths, k));
    } else {
        println!("TUNE [TEST [DISK] | USE | OFF | SHOW | WINDOW | PATH <job> <path>]");
    }
}

// ---------------------------------------------------------------------
// The window.

const W: i32 = 560;
const H: i32 = 360;
const PAGE: u32 = 0xECECEC;
const PANEL: u32 = 0xFBFAF6;
const INK: u32 = 0x1E1E1E;
const MUTED: u32 = 0x6A6A6A;
const ACCENT: u32 = 0x0F6F78;
const GREY: u32 = 0xB4B4AE;
const BX: i32 = 236;
const BW: i32 = 248;
const BY: i32 = 318;
const BUTTONS: [(&str, &str, u8); 4] = [
    ("Izmeri (T)", "Measure (T)", b't'),
    ("Koristi (U)", "Use (U)", b'u'),
    ("Vrati (V)", "Go back (V)", b'v'),
    ("Zatvori", "Close", 0x1B),
];
const MENU: [Row; 4] = [
    row("Izmeri ovaj računar", "Measure this PC", ("T", "T"), b"t"),
    row("Koristi najbrže načine", "Use the fastest ways", ("U", "U"), b"u"),
    row("Vrati obične načine", "Go back to the plain ways", ("V", "V"), b"v").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];

fn button_at(k: usize) -> (i32, i32, i32, i32) {
    (16 + k as i32 * 134, BY, 126, 28)
}

fn draw(c: &Canvas, cpu: &str, bars: &Option<Bars>, note: Pair) {
    c.rect(0, 0, W, H, PAGE);
    c.text(16, 12, cpu, 1, INK);
    c.text(16, 32, tr(note.0, note.1).as_str(), 1, MUTED);
    // The longest bar is the fastest job; the grey part is the plain way.
    let most = bars.map_or(100, |b| b.into_iter().max().unwrap_or(100)).max(200) as i32;
    for (k, n) in NAMES.iter().enumerate() {
        let y = 60 + k as i32 * 28;
        c.text(16, y, tr(n.0, n.1).as_str(), 1, INK);
        let v = bars.map_or(0, |b| b[k]) as i32;
        if v == 0 {
            c.frame(BX, y, BW, 15, GREY);
            continue;
        }
        c.rect(BX, y, (100 * BW / most).max(3), 7, GREY);
        c.rect(BX, y + 7, (v * BW / most).max(3), 8, ACCENT);
        let mut t = by_text(v as u32);
        t.push("x");
        c.text(BX + BW + 10, y, t.as_str(), 1, if v >= 110 { ACCENT } else { MUTED });
    }
    for (k, n) in BUTTONS.iter().enumerate() {
        let r = button_at(k);
        let mut px = crate::ui::Pixels(c);
        if !px.button(r, k == 1, false) {
            c.frame(r.0, r.1, r.2, r.3, if k == 1 { ACCENT } else { MUTED });
        }
        let w = tr(n.0, n.1);
        let len = w.as_str().chars().count() as i32 * 8;
        c.text(r.0 + (r.2 - len) / 2, r.1 + 6, w.as_str(), 1, INK);
    }
}

const FIRST: Pair =
    ("Sivo: običan način. Zeleno: najbrži na ovom računaru.", "Grey: the plain way. Green: the fastest on this PC.");

/// TUNE WINDOW: the bars and the three buttons.
fn window() {
    crate::drawer::close_window();
    let Ok(win) = Window::open(if crate::dos_lang() >= 2 { "Merenje" } else { "Tuning" }, W, H) else { return };
    let mut b = [0u8; 1024];
    let mut cpu = Txt::new();
    cpu.push(line(ask("", &mut b), "cpu"));
    let mut bars = last_bars();
    let mut note = if bars.is_some() {
        FIRST
    } else {
        ("Još nije mereno: Izmeri traje nekoliko sekundi.", "Not measured yet: Measure takes a few seconds.")
    };
    let mut ctx = Ctx::with_help("tune", (W, H));
    let mut redraw = true;
    let mut esc = false;
    loop {
        let mut act = 0u8;
        while let Some(e) = ctx.next(&win) {
            redraw = true;
            if ctx.table(&e, (W, H), |_, _| (&MENU, !0)) {
                continue;
            }
            match e {
                Event::Quit => act = 0x1B,
                Event::Click { x, y, .. } => {
                    if let Some(k) = (0..BUTTONS.len()).find(|&k| {
                        let r = button_at(k);
                        (r.0..r.0 + r.2).contains(&x) && (r.1..r.1 + r.3).contains(&y)
                    }) {
                        act = BUTTONS[k].2;
                    }
                }
                Event::Key(0x1B) => esc = true,
                Event::Key(k) if !core::mem::take(&mut esc) => act = k,
                _ => {}
            }
        }
        redraw |= ctx.settle();
        if core::mem::take(&mut esc) {
            act = 0x1B;
        }
        match act {
            0x1B => {
                let _ = win.close();
                return;
            }
            b't' | b'T' => {
                draw(
                    &win.canvas,
                    cpu.as_str(),
                    &None,
                    ("Merim devet poslova, nekoliko sekundi…", "Measuring nine jobs, a few seconds…"),
                );
                let _ = win.drawn();
                neo_rt::sleep(5);
                bars = Some(test().bars);
                note = FIRST;
                redraw = true;
            }
            b'u' | b'U' | b'\r' => {
                use_it();
                bars = last_bars();
                note = (
                    "Koristi se. Ostaje samo ono što je bar 10 % brže.",
                    "In use. Only what is at least 10 % faster stays.",
                );
                redraw = true;
            }
            b'v' | b'V' => {
                off();
                note = ("Vraćeno: svuda običan način.", "Gone back: the plain way everywhere.");
                redraw = true;
            }
            _ => {}
        }
        if core::mem::take(&mut redraw) {
            draw(&win.canvas, cpu.as_str(), &bars, note);
            ctx.paint(&win, &Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC4CCD4 });
            let _ = win.drawn();
        }
        neo_rt::sleep(1);
    }
}
