//! The commands of steps 223 to 227, 302, 366 and 367 (11 December 2026):
//! `KIT GADGETS`, `THEME`, `ICONS`, `THUMB`, `NOTIFY`, `HELP <topic>` and
//! `TOUR FROM`. Each one that draws checks what it drew, so the boot test
//! sees the same lines as a person.

use crate::{ticks, tr, Shell};
use neo_gfx::kit::Look;
use neo_gfx::{gadgets, icons, theme, thumb, Canvas};
use neo_rt::println;

const W: i32 = 320;
const H: i32 = 200;
static mut PX: [u32; (W * H) as usize] = [0; (W * H) as usize];

fn canvas() -> Canvas {
    // Neo DOS runs one command at a time, so the pixels are only used here.
    unsafe { Canvas::new(core::ptr::addr_of_mut!(PX) as *mut u32, W, H) }
}

const LOOK: Look = Look {
    page: 0xFFFFFF,
    ink: 0x000000,
    muted: 0x606060,
    line: 0x909090,
    accent: 0x2050A0,
    header: 0xE0E0E0,
    selected_ink: 0xFFFFFF,
};

fn verdict(ok: bool, name: &str) {
    if ok {
        println!("{}: {}", name, tr("sve u redu.", "all good."));
    } else {
        println!("{}: {}", name, tr("GREŠKA.", "FAILED."));
    }
}

/// KIT GADGETS (step 223): the ToolBar, the ProgressBar, the PieChart and
/// the bar chart, each drawn and checked.
pub fn kit_gadgets() {
    let c = canvas();
    c.rect(0, 0, W, H, 0x808080);
    let mut ok = true;
    println!(
        "{}",
        tr(
            "Neo Kit (korak 223): traka alata, traka napretka, kružni i stubičasti grafikon.",
            "Neo Kit (step 223): ToolBar, ProgressBar, PieChart and bar chart."
        )
    );
    // ToolBar: the third button is hit, the separator and the disabled one are not.
    let tools = &gadgets::DEMO_TOOLS;
    let end = gadgets::toolbar(&c, 0, 0, tools, Some(1), &LOOK, true);
    let save = gadgets::tool_at(0, 0, tools, true, (end / 2, 10));
    let mut hits = [false; 6];
    for x in 0..end {
        if let Some(k) = gadgets::tool_at(0, 0, tools, true, (x, 10)) {
            hits[k] = true;
        }
    }
    let tb = hits == [true, true, true, false, false, true] && save.is_some();
    ok &= tb;
    println!(
        "  {} {} px, {}{}",
        tr("Traka alata:", "ToolBar:"),
        end,
        tr(
            "klik pogađa Novo, Otvori, Sačuvaj, Pomoć; razmak i Štampaj ne",
            "a click finds New, Open, Save, Help; not the gap or Print"
        ),
        if tb { "" } else { " (WRONG)" }
    );
    // ProgressBar: 37 of 100 fills 37 % of the inside.
    let r = (0, 40, 204, 20);
    gadgets::progress(&c, r, 37, 100, 0, false, &LOOK);
    let lit = (2..202).filter(|&x| c.get(x, 42) == LOOK.accent).count();
    let want = gadgets::filled(200, 37, 100) as usize;
    let pb = lit == want && want == 74;
    ok &= pb;
    println!(
        "  {} 37/100 = {} px {} 200{}",
        tr("Traka napretka:", "ProgressBar:"),
        lit,
        tr("od", "of"),
        if pb { "" } else { " (WRONG)" }
    );
    // Unknown time: the block walks; with reduced motion it stands still.
    let first_lit = |c: &Canvas| (2..202).find(|&x| c.get(x, 42) == LOOK.accent);
    gadgets::progress(&c, r, 0, 0, 10, false, &LOOK);
    let a = first_lit(&c);
    gadgets::progress(&c, r, 0, 0, 60, false, &LOOK);
    let b = first_lit(&c);
    gadgets::progress(&c, r, 0, 0, 60, true, &LOOK);
    let m = first_lit(&c);
    gadgets::progress(&c, r, 0, 0, 10, true, &LOOK);
    let m2 = first_lit(&c);
    let walk = a.is_some() && a != b && m == m2;
    ok &= walk;
    println!(
        "  {}{}",
        tr(
            "Nepoznato vreme: blok se kreće, a sa smanjenim pokretom stoji.",
            "Unknown time: the block walks, and stands still with reduced motion."
        ),
        if walk { "" } else { " (WRONG)" }
    );
    // PieChart: 1/2, 1/4, 1/4 by pixels, within 3 %.
    let parts = [
        gadgets::Part { value: 50, colour: 0xC0302A },
        gadgets::Part { value: 25, colour: 0x2E8B3A },
        gadgets::Part { value: 25, colour: 0x3B67A2 },
    ];
    let counts = gadgets::pie(&c, 260, 60, 40, &parts, &LOOK);
    let all: u32 = counts.iter().sum();
    let share = |k: usize| counts[k] * 1000 / all.max(1);
    let pie = (470..=530).contains(&share(0)) && (220..=280).contains(&share(1)) && (220..=280).contains(&share(2));
    ok &= pie;
    println!(
        "  {} {}.{} %, {}.{} %, {}.{} %{}",
        tr("Kružni grafikon (50, 25, 25):", "PieChart (50, 25, 25):"),
        share(0) / 10,
        share(0) % 10,
        share(1) / 10,
        share(1) % 10,
        share(2) / 10,
        share(2) % 10,
        if pie { "" } else { " (WRONG)" }
    );
    // Bars: the tallest fills the height.
    let vals = [
        gadgets::Part { value: 3, colour: 0x0D6F78 },
        gadgets::Part { value: 9, colour: 0xC86F00 },
        gadgets::Part { value: 6, colour: 0x0D6F78 },
    ];
    let tallest = gadgets::bars(&c, (0, 120, 120, 62), &vals, &LOOK);
    let bars = tallest == 60;
    ok &= bars;
    println!(
        "  {} {} px{}",
        tr("Stubičasti grafikon: najviši", "Bar chart: the tallest"),
        tallest,
        if bars { "" } else { " (WRONG)" }
    );
    verdict(ok, "GADGETS");
}

/// The base of every theme file: Neo Silver's colours (as the desk).
pub fn silver() -> theme::Theme {
    let mut t = theme::Theme::new(
        [
            0x5A8086, 0x1C3236, 0xECECEA, 0xFFFFFF, 0x1B2125, 0x56616A, 0x9AA19C, 0x0D6F78, 0xC86F00, 0xF4F6F3,
            0xE4E8E5, 0xECECEA, 0x1B2125,
        ],
        1,
        false,
    );
    t.set_name("Neo Silver");
    t
}

/// THEME [TEST | SHOW | SAVE <file> | LOAD <file>] (step 224).
pub fn theme(shell: &Shell, arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map_or((arg, ""), |(a, b)| (a, b.trim()));
    let is = |w: &str| first.eq_ignore_ascii_case(w);
    let mut text = [0u8; 1024];
    if is("central") || is("centrala") {
        // Theme Central (step 439).
        crate::looks::theme_central(shell, rest);
        return;
    }
    if is("edit") || is("uredi") {
        // Step 1438: the theme editor is Theme Central for the look's
        // colours and ICONS EDIT for its icons.
        crate::looks::theme_central(shell, "");
        println!(
            "{}",
            tr(
                "Ikone menja ICONS EDIT (boje, T uzima ikonu iz drugog seta); THEME RESET vraća fabričko.",
                "ICONS EDIT changes the icons (colours, T takes an icon from another set); THEME RESET goes back to factory."
            )
        );
        return;
    }
    if is("reset") || is("vrati") {
        crate::iconsets::theme_reset(rest);
        return;
    }
    if arg.is_empty() || is("show") || is("pokazi") {
        let n = theme::write(&silver(), &mut text);
        // The owner's S-162 report: with Roots on, this looked like the
        // wrong theme. It is the template; say so, and which look is on.
        let on = crate::var_text("look").unwrap_or("silver");
        println!(
            "{} {}). {}",
            tr(
                "Tema (korak 224), uzorak Neo Srebro kao JSON (sada uključen izgled:",
                "Theme file (step 224), the Neo Silver template as JSON (the look on now:"
            ),
            on.trim(),
            tr("Fajl teme za ostale izglede dolazi kasnije.", "Theme files for the other looks come later.")
        );
        crate::print_text(&text[..n], true);
        println!(
            "{}",
            tr(
                "THEME LOAD <fajl> je primenjuje odmah; THEME SAVE <fajl> piše ovu.",
                "THEME LOAD <file> puts one in use at once; THEME SAVE <file> writes this one."
            )
        );
    } else if is("save") || is("sacuvaj") {
        if rest.is_empty() {
            println!("THEME SAVE <file>");
            return;
        }
        let n = theme::write(&silver(), &mut text);
        if shell.put(rest, &text[..n]) {
            println!("{} {} ({} {})", tr("Tema upisana u", "Theme written to"), rest, n, tr("bajtova", "bytes"));
        }
    } else if is("load") || is("ucitaj") {
        let Some(n) = shell.read_all(rest, &mut text) else {
            crate::no_file(rest);
            return;
        };
        let mut t = silver();
        match theme::read(&text[..n], &mut t) {
            Ok(r) => {
                let mut live = neo_rt::tell_desk(neo_rt::MENU_PREFS, 27, t.fonts);
                for (k, v) in t.colours.iter().enumerate() {
                    live &= neo_rt::tell_desk(neo_rt::THEME_COLOUR, k as u64, *v as u64);
                }
                live &= neo_rt::tell_desk(neo_rt::THEME_APPLY, t.border as u64, t.bevel as u64);
                println!(
                    "{} \"{}\": {} {}, {} {}{}",
                    tr("Tema", "Theme"),
                    t.name(),
                    r.set,
                    tr("ključeva", "keys"),
                    r.unknown,
                    tr("nepoznatih (preskočeni)", "unknown (left out)"),
                    if live {
                        tr("; na radnom stolu odmah.", "; on the desk at once.")
                    } else {
                        tr("; radni sto ne radi.", "; the desk is not running.")
                    }
                );
            }
            Err(theme::Bad(at)) => {
                println!("{} {}", tr("Tema nije dobra, kod bajta", "The theme file is not right at byte"), at)
            }
        }
    } else if is("test") {
        let mut ok = true;
        // Written and read back: the same theme.
        let n = theme::write(&silver(), &mut text);
        let mut back = theme::Theme::new([0; 13], 0, true);
        let r = theme::read(&text[..n], &mut back);
        let same = back == silver() && r == Ok(theme::Read { set: 16, unknown: 0 });
        ok &= same;
        println!(
            "  {} {} {}{}",
            tr("Upisano i pročitano:", "Written and read back:"),
            n,
            tr("bajtova, isto", "bytes, the same"),
            if same { "" } else { " (NOT THE SAME)" }
        );
        // Two lines: the rest stays Neo Silver; an unknown key is left out.
        let short = b"{ \"name\": \"Vojvodina\", \"accent\": \"#C8A020\", \"sparkle\": 3 }";
        let mut t = silver();
        let r = theme::read(short, &mut t);
        let part = r == Ok(theme::Read { set: 2, unknown: 1 })
            && t.colour("accent") == Some(0xC8A020)
            && t.colour("page") == Some(0xFFFFFF);
        ok &= part;
        println!(
            "  {} \"Vojvodina\": accent #C8A020, {}{}",
            tr("Kratka tema", "A short theme"),
            tr("ostalo Neo Srebro", "the rest Neo Silver"),
            if part { "" } else { " (WRONG)" }
        );
        // A mistake is found, with its place.
        let bad = b"{ \"accent\": \"#12345\" }";
        let mut t = silver();
        let r = theme::read(bad, &mut t);
        let caught = matches!(r, Err(theme::Bad(12)));
        ok &= caught;
        println!(
            "  {}{}",
            tr("Loša boja nađena kod bajta 12.", "A bad colour found at byte 12."),
            if caught { "" } else { " (MISSED)" }
        );
        verdict(ok, "THEME");
    } else {
        println!("THEME [SHOW | TEST | SAVE <file> | LOAD <file>]  (the theme file, step 224)");
    }
}

/// ICONS (step 225): every icon at every size, the glow and the
/// high-contrast set, checked.
pub fn icons_cmd() {
    static mut BUF: [u32; 48 * 48] = [0; 48 * 48];
    // Used only here, one command at a time.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BUF) };
    let mut ok = true;
    println!(
        "{}",
        tr(
            "Neo ikone (korak 225): 16 boja, vektorski izvor, četiri veličine.",
            "Neo icons (step 225): 16 colours, a vector source, four sizes."
        )
    );
    let (t0, hz) = ticks();
    let mut made = 0;
    for icon in icons::SET.iter() {
        let mut cover = [0usize; 4];
        for (k, &size) in icons::SIZES.iter().enumerate() {
            cover[k] = icons::render(icon, size, &icons::PALETTE, buf);
            made += 1;
        }
        // The share of the square an icon covers stays about the same at every size.
        let share = |k: usize| cover[k] * 100 / (icons::SIZES[k] * icons::SIZES[k]) as usize;
        let steady = (0..4).all(|k| share(k).abs_diff(share(3)) <= 12) && share(3) >= 20;
        ok &= steady;
        println!(
            "  {:<12} 16:{:>3} 24:{:>3} 32:{:>4} 48:{:>4} px{}",
            if crate::dos_lang() >= 2 { icon.sr } else { icon.en },
            cover[0],
            cover[1],
            cover[2],
            cover[3],
            if steady { "" } else { " (WRONG)" }
        );
    }
    let ms = (ticks().0 - t0) * 1000 / hz;
    println!("  {} {} {} {} ms", made, tr("slika", "pictures"), tr("za", "in"), ms);
    // High contrast: only black, white and yellow.
    icons::render(&icons::SET[4], 48, &icons::HIGH_CONTRAST, buf);
    // Black, white, yellow and the soft edges between them all have red
    // equal to green; any other colour would not.
    let hc = buf.iter().filter(|p| *p >> 24 != 0).all(|p| (p >> 16 & 255) == (p >> 8 & 255));
    ok &= hc;
    println!(
        "  {}{}",
        tr("Visok kontrast: samo crna, bela i žuta.", "High contrast: only black, white and yellow."),
        if hc { "" } else { " (WRONG)" }
    );
    // The glow lights pixels round the icon, not in it.
    let c = canvas();
    c.rect(0, 0, 80, 80, 0x808080);
    icons::render(&icons::SET[0], 32, &icons::PALETTE, buf);
    icons::draw(&c, 10, 10, 32, buf, Some(0x2050A0));
    // Pixels changed where the icon itself has nothing: the glow.
    let mut ring = 0;
    for y in 0..60 {
        for x in 0..60 {
            let (ix, iy) = (x - 10, y - 10);
            let own = (0..32).contains(&ix) && (0..32).contains(&iy) && buf[(iy * 32 + ix) as usize] >> 24 != 0;
            if !own && c.get(x, y) != 0x808080 {
                ring += 1;
            }
        }
    }
    let glow = ring > 20 && c.get(0, 0) == 0x808080;
    ok &= glow;
    println!(
        "  {}{}",
        tr("Sjaj pod mišem: oko ikone.", "Hover glow: round the icon."),
        if glow { "" } else { " (WRONG)" }
    );
    // Step 1437: every look's set.
    ok &= crate::iconsets::check(buf);
    verdict(ok, "ICONS");
}

/// THUMB [file] (step 302): the thumbnail of a QOI picture, kept in the
/// cache in shared memory; the second time it comes from the cache.
pub fn thumb_cmd(shell: &Shell, arg: &str) {
    static mut T: thumb::Thumb = thumb::Thumb { w: 0, h: 0, px: [0; thumb::SIDE * thumb::SIDE] };
    static mut CACHE: usize = 0;
    // One command at a time.
    let t = unsafe { &mut *core::ptr::addr_of_mut!(T) };
    let cache_at = unsafe { &mut *core::ptr::addr_of_mut!(CACHE) };
    if *cache_at == 0 {
        let pages = thumb::BYTES.div_ceil(4096) as u64;
        match neo_rt::share(pages).and_then(neo_rt::map_device) {
            Ok(p) => *cache_at = p as usize,
            Err(_) => {
                println!("THUMB: no memory for the cache");
                return;
            }
        }
    }
    // The shared block stays mapped for as long as Neo DOS runs.
    let mem = unsafe { core::slice::from_raw_parts_mut(*cache_at as *mut u8, thumb::BYTES) };
    let Some(mut cache) = thumb::Cache::new(mem) else { return };
    let name = arg.trim();
    static mut PIC: [u8; 2 << 20] = [0; 2 << 20];
    let pic = unsafe { &mut *core::ptr::addr_of_mut!(PIC) };
    let (n, key, label) = if name.is_empty() {
        // A test picture: 640 x 360, a gradient with long runs.
        let n = test_qoi(pic, 640, 360);
        (n, thumb::key("test", n as u64, 0), "test 640x360")
    } else {
        let Some(n) = shell.read_all(name, pic) else {
            crate::no_file(name);
            return;
        };
        if n == pic.len() {
            println!(
                "THUMB: {} {}",
                name,
                tr("je veća od 2 MiB (za sada najviše).", "is larger than 2 MiB (the most for now).")
            );
            return;
        }
        (n, thumb::key(name, n as u64, 0), name)
    };
    let (t0, hz) = ticks();
    if cache.get(key, t) {
        let us = (ticks().0 - t0) * 1_000_000 / hz;
        println!("THUMB {}: {} x {} {} ({} us)", label, t.w, t.h, tr("iz keša", "from the cache"), us);
        return;
    }
    let made = if pic[..n].starts_with(b"\xFF\xD8") {
        // A JPEG photo (step 739): made straight from its bands.
        crate::jpeg::thumb_from(&pic[..n], t).map_err(|e| {
            let (sr, en) = e.words();
            println!("THUMB {}: {}", label, tr(sr, en));
            None
        })
    } else {
        thumb::from_qoi(&pic[..n], t).map_err(Some)
    };
    match made {
        Ok((w, h)) => {
            let ms = (ticks().0 - t0) * 1000 / hz;
            cache.put(key, t);
            println!(
                "THUMB {}: {} x {} -> {} x {} {} {} ms; {} {} {}",
                label,
                w,
                h,
                t.w,
                t.h,
                tr("za", "in"),
                ms,
                tr("u kešu", "in the cache"),
                cache.count(),
                tr("sličica", "thumbnails")
            );
            if name.is_empty() {
                // The gradient: left dark, right light, in the thumbnail too.
                let ok = t.px[0] & 0xFF < 40 && t.px[t.w - 1] & 0xFF > 200;
                println!(
                    "  {}{}",
                    tr("Prelaz boja ostao u sličici.", "The gradient is kept in the thumbnail."),
                    if ok { "" } else { " (WRONG)" }
                );
            }
        }
        Err(None) => {}
        Err(Some(thumb::Bad::NotQoi)) => println!(
            "THUMB: {} {}",
            label,
            tr("nije QOI ni JPEG slika (GRAB pravi QOI).", "is not a QOI or JPEG picture (GRAB makes QOI).")
        ),
        Err(Some(thumb::Bad::Short)) => {
            println!("THUMB: {} {}", label, tr("je kraća nego što kaže.", "is shorter than it says."))
        }
    }
}

/// A QOI test picture: a grey gradient left to right, the same in every
/// row (runs), with a red line in the middle (full colours).
fn test_qoi(out: &mut [u8], w: u32, h: u32) -> usize {
    let mut n = 0;
    let mut put = |b: u8| {
        if n < out.len() {
            out[n] = b;
        }
        n += 1;
    };
    for b in b"qoif" {
        put(*b);
    }
    for b in w.to_be_bytes().iter().chain(h.to_be_bytes().iter()) {
        put(*b);
    }
    put(3);
    put(0);
    let mut prev = [0u8, 0, 0];
    let mut run = 0u8;
    for y in 0..h {
        for x in 0..w {
            let v = (x * 255 / (w - 1)) as u8;
            let px = if y == h / 2 { [200, 20, 20] } else { [v, v, v] };
            if px == prev {
                run += 1;
                if run == 62 {
                    put(0xC0 | (run - 1));
                    run = 0;
                }
                continue;
            }
            if run > 0 {
                put(0xC0 | (run - 1));
                run = 0;
            }
            put(0xFE);
            put(px[0]);
            put(px[1]);
            put(px[2]);
            prev = px;
        }
    }
    if run > 0 {
        put(0xC0 | (run - 1));
    }
    for b in [0u8, 0, 0, 0, 0, 0, 0, 1] {
        put(b);
    }
    n
}

/// NOTIFY [WARN|DONE] <text> (step 227): a notification on the desk;
/// NOTIFY alone opens the list of the last ones.
pub fn notify(arg: &str) {
    let arg = arg.trim();
    if arg.is_empty() {
        if neo_rt::tell_desk(neo_rt::NOTIFY_SHOW, neo_rt::NOTIFY_LIST, 0) {
            println!("{}", tr("Spisak obaveštenja je na radnom stolu.", "The list of notifications is on the desk."));
        } else {
            println!(
                "{}",
                tr(
                    "NOTIFY traži radnu površinu, a ona nije pokrenuta.",
                    "NOTIFY needs the desk, and the desk is not running."
                )
            );
        }
        return;
    }
    let (first, rest) = arg.split_once(' ').unwrap_or((arg, ""));
    let (kind, text) = if first.eq_ignore_ascii_case("warn") || first.eq_ignore_ascii_case("pazi") {
        (2, rest.trim())
    } else if first.eq_ignore_ascii_case("done") || first.eq_ignore_ascii_case("gotovo") {
        (1, rest.trim())
    } else {
        (0, arg)
    };
    if neo_rt::notify(text, kind) {
        println!("{} {}", tr("Obaveštenje poslato:", "Notification sent:"), text);
    } else {
        println!(
            "{}",
            tr(
                "NOTIFY traži radnu površinu, a ona nije pokrenuta.",
                "NOTIFY needs the desk, and the desk is not running."
            )
        );
    }
}

/// HELP <topic> [DO | OPEN | WATCH] (step 366); HELP TOPICS lists them.
/// Returns false when the word is no topic (HELP then lists commands).
pub fn help_topic(arg: &str) -> Option<&'static str> {
    let arg = arg.trim();
    let (word, how) = arg.rsplit_once(' ').map_or((arg, ""), |(a, b)| (a.trim(), b.trim()));
    let (word, how) = if neo_rt::help::find(word).is_some() && !how.is_empty() { (word, how) } else { (arg, "") };
    let sr = crate::dos_lang() >= 2;
    // Step 369: HELP NOTHELPED <topic>, HELP FEEDBACK, HELP REVIEW.
    if let Some(done) = crate::helpfb::command(arg) {
        return done.then_some("");
    }
    if word.eq_ignore_ascii_case("topics") || word.eq_ignore_ascii_case("teme") {
        println!(
            "{}",
            tr(
                "Pomoć za ceo sistem (korak 366): HELP <tema> [DO | OPEN | WATCH]",
                "Help for the whole system (step 366): HELP <topic> [DO | OPEN | WATCH]"
            )
        );
        for t in neo_rt::help::TOPICS.iter() {
            println!("  {:<10} {}", t.key, if sr { t.name.0 } else { t.name.1 });
        }
        let _ = neo_rt::tell_desk(neo_rt::HELP_TOPICS, 0, 0);
        return Some("");
    }
    let i = neo_rt::help::find(word)?;
    let t = &neo_rt::help::TOPICS[i];
    let pick = |p: (&'static str, &'static str)| if sr { p.0 } else { p.1 };
    if how.eq_ignore_ascii_case("do") || how.eq_ignore_ascii_case("uradi") {
        return Some(t.do_it);
    }
    if how.eq_ignore_ascii_case("open") || how.eq_ignore_ascii_case("otvori") {
        println!("{} {}", tr("Otvori:", "Open it:"), pick(t.open));
        let _ = neo_rt::tell_desk(neo_rt::HELP_TOPICS, i as u64 + 1, 0);
        return Some("");
    }
    if how.eq_ignore_ascii_case("watch") || how.eq_ignore_ascii_case("gledaj") {
        if t.watch == 0 {
            println!(
                "{}",
                tr(
                    "Za ovu temu još nema prikaza; dolazi sa demom.",
                    "No show for this topic yet; it comes with the demo."
                )
            );
        } else if neo_rt::tell_desk(neo_rt::TOUR, t.watch, 0) {
            println!("{} {}", tr("Obilazak, strana", "The tour, page"), t.watch);
        }
        return Some("");
    }
    println!("{}", pick(t.name));
    crate::wrap(pick(t.learn), 78, crate::dos_lang() == 3);
    println!("  {} HELP {} DO   ({})", tr("Uradi:", "Do it:"), t.key, t.do_it.to_ascii_uppercase_str());
    println!("  {} {}", tr("Otvori:", "Open it:"), pick(t.open));
    if t.watch != 0 {
        println!("  {} HELP {} WATCH", tr("Gledaj:", "Watch it:"), t.key);
    }
    Some("")
}

trait Upper {
    fn to_ascii_uppercase_str(&self) -> UpperText;
}

pub struct UpperText([u8; 24], usize);

impl core::fmt::Display for UpperText {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.write_str(core::str::from_utf8(&self.0[..self.1]).unwrap_or("?"))
    }
}

impl Upper for str {
    fn to_ascii_uppercase_str(&self) -> UpperText {
        let mut t = UpperText([0; 24], 0);
        for b in self.bytes().take(24) {
            t.0[t.1] = b.to_ascii_uppercase();
            t.1 += 1;
        }
        t
    }
}

/// TOUR FROM WINDOWS|MAC|AMIGA|LINUX|NONE (step 367): the first-start
/// tutorial's *If you are coming from…*: the keys that differ, kept in
/// ENVARC:from, and the desk's tour page shows the same.
/// The systems a newcomer may come from (steps 367 and 368), with the
/// words that name them.
const FROM: [(&str, u64); 15] = [
    ("none", 0),
    ("windows", 1),
    ("mac", 2),
    ("macos", 2),
    ("amiga", 3),
    ("morphos", 3),
    ("aros", 3),
    ("linux", 4),
    ("ql", 5),
    ("spectrum", 5),
    ("c64", 5),
    ("commodore", 5),
    ("console", 6),
    ("konzola", 6),
    ("rare", 7),
];

fn from_number(word: &str) -> Option<u64> {
    let w = word.trim();
    if w.eq_ignore_ascii_case("atari")
        || w.eq_ignore_ascii_case("riscos")
        || w.eq_ignore_ascii_case("haiku")
        || w.eq_ignore_ascii_case("beos")
        || w.eq_ignore_ascii_case("retko")
    {
        return Some(7);
    }
    FROM.iter().find(|(k, _)| w.eq_ignore_ascii_case(k)).map(|(_, n)| *n)
}

pub fn tour_from(arg: &str) {
    let word = arg.trim();
    let Some(n) = from_number(word) else {
        println!("TOUR FROM WINDOWS | MAC | AMIGA | LINUX | QL | CONSOLE | RARE | NONE");
        return;
    };
    let lines: &[(&str, &str)] = match n {
        1 => &[
            ("Win taster otvara Neo meni, kao Start.", "The Win key opens the Neo menu, as Start does."),
            ("Ctrl+Alt+Del je restart Neo-a.", "Ctrl+Alt+Del restarts Neo."),
            ("Diskovi su DH0:, USB0:, RAM:, ne C: i D:.", "Disks are DH0:, USB0:, RAM:, not C: and D:."),
            ("Windows particija je DH1:, samo za čitanje.", "Your Windows partition is DH1:, read only."),
        ],
        2 => &[
            ("Traka menija je gore, kao na Mac-u.", "The menu bar is at the top, as on the Mac."),
            ("Win taster radi što i Command za Neo meni.", "The Win key does what Command does for the Neo menu."),
            ("Kanta je Dijanina Korpa, dole desno.", "The Trash is Dijana's Bin, bottom right."),
            ("Neo DOS je kao Terminal, sa Amiga komandama.", "Neo DOS is like Terminal, with Amiga commands."),
        ],
        3 => &[
            (
                "Shift+Alt+Alt je topli restart, kao Ctrl+Amiga+Amiga.",
                "Shift+Alt+Alt is the warm restart, as Ctrl+Amiga+Amiga.",
            ),
            ("Desni klik na traku menija, kao na Workbench-u.", "Right-click the menu bar, as on Workbench."),
            ("DH0:, RAM:, RAD:, ENVARC: su tu.", "DH0:, RAM:, RAD:, ENVARC: are there."),
            ("Neo DOS ima DIR, COPY, ASSIGN, SETENV.", "Neo DOS has DIR, COPY, ASSIGN, SETENV."),
        ],
        4 => &[
            (
                "Neo DOS ima i ls, cat, ps (kao DIR, TYPE, PROCS).",
                "Neo DOS takes ls, cat, ps too (as DIR, TYPE, PROCS).",
            ),
            ("Linux particija je DH1: (ext se prepoznaje).", "A Linux partition is DH1: (ext is recognised)."),
            ("Linux programi idu u Linux kutiju (kasnije).", "Linux programs go into the Linux box (later)."),
            ("ENVARC: je kao ~/.config.", "ENVARC: is like ~/.config."),
        ],
        5 => &[
            ("Neo BASIC dolazi (koraci 258 do 269).", "Neo BASIC is coming (steps 258 to 269)."),
            ("ICE izgled je QL: Win+L ili SETENV look ice.", "The ICE look is the QL: Win+L or SETENV look ice."),
            ("CALC 2+2 je kao PRINT 2+2.", "CALC 2+2 is like PRINT 2+2."),
            ("DIR je kao CAT i DIR na QL-u, LOAD je RUN.", "DIR is like CAT and DIR on the QL, LOAD is RUN."),
        ],
        6 => &[
            ("Win taster je dugme Home.", "The Win key is the Home button."),
            ("Arkada i MAME dolaze kasnije (koraci 292 do 297).", "The Arcade Hall comes later (steps 292 to 297)."),
            ("Džojpad dolazi sa korakom 640.", "Game pads come with step 640."),
            ("Esc je Back, Enter je A.", "Esc is Back, Enter is A."),
        ],
        7 => &[
            (
                "Atari ST: desni klik je meni, kao GEM pod MiNT-om.",
                "Atari ST: a right-click is the menu, as GEM under MiNT.",
            ),
            (
                "RISC OS: Bar je kao iconbar, Win taster je meni.",
                "RISC OS: the Bar is like the iconbar, the Win key is the menu.",
            ),
            (
                "BeOS i Haiku: Bar je kao Deskbar, Domar je Team Monitor.",
                "BeOS and Haiku: the Bar is like the Deskbar, the Caretaker is the Team Monitor.",
            ),
            ("KEYS FROM <sistem> daje tabelu tastera.", "KEYS FROM <system> gives the key table."),
        ],
        _ => &[("Bez saveta za prelazak.", "No switching tips.")],
    };
    for (sr, en) in lines {
        println!("  {}", tr(sr, en));
    }
    let mut cmd = [0u8; 32];
    let text = b"save from ";
    cmd[..text.len()].copy_from_slice(text);
    let w = word.as_bytes();
    let k = w.len().min(32 - text.len());
    cmd[text.len()..text.len() + k].copy_from_slice(&w[..k]);
    crate::setenv(core::str::from_utf8(&cmd[..text.len() + k]).unwrap_or("save from none"));
    let _ = neo_rt::tell_desk(neo_rt::COMING_FROM, n, 0);
    if n > 0 {
        println!("  {}{}", tr("Tabela tastera: KEYS FROM ", "The key table: KEYS FROM "), word);
    }
}

/// One row of a key table: what you did there, and here (SR, EN).
type KeyRow = (&'static str, &'static str, &'static str);

/// The key tables of step 368: what a newcomer pressed or typed on the
/// system they come from, and what does it on Neo. Also in
/// docs/COMING-FROM.md.
const KEYS: [&[KeyRow]; 7] = [
    &[
        ("Win (Start)", "Win: Neo meni", "Win: the Neo menu"),
        ("Ctrl+Alt+Del", "restart (Ctrl+Alt+Del)", "restart (Ctrl+Alt+Del)"),
        ("Alt+Tab", "klik na dugme na Baru", "click a button on the Bar"),
        ("Win+D", "Prozor › Na Traku", "Window › To the Bar"),
        ("Task Manager", "Domar: Neo › Domar, TASKS", "the Caretaker: Neo › Caretaker, TASKS"),
        ("C:\\", "DH0:  (ASSIGN)", "DH0:  (ASSIGN)"),
        ("cmd: dir, copy, del, type", "DIR, COPY, DELETE, TYPE", "DIR, COPY, DELETE, TYPE"),
        ("taskkill /PID n", "BREAK n", "BREAK n"),
    ],
    &[
        ("Command+Space", "Win: Neo meni", "Win: the Neo menu"),
        ("Command+Q", "zatvori prozor (X)", "the close box (X)"),
        ("Command+M", "Prozor › Na Traku", "Window › To the Bar"),
        ("Activity Monitor", "Domar, TASKS", "the Caretaker, TASKS"),
        ("Trash", "Dijanina Korpa", "Dijana's Bin"),
        ("Terminal: ls, cat", "Neo DOS: ls, cat (ili DIR, TYPE)", "Neo DOS: ls, cat (or DIR, TYPE)"),
        ("Finder", "DRAWER <disk:>", "DRAWER <volume:>"),
    ],
    &[
        ("Ctrl+Amiga+Amiga", "Shift+Alt+Alt ili Ctrl+Alt+Del", "Shift+Alt+Alt or Ctrl+Alt+Del"),
        ("right button: menus", "desni klik na traku menija", "right-click the menu bar"),
        ("Amiga+M", "Prozor › Na Traku", "Window › To the Bar"),
        ("ASSIGN, C:, S:, LIBS:", "ASSIGN, C:, S:, LIBS: (korak 655)", "ASSIGN, C:, S:, LIBS: (step 655)"),
        ("S:Startup-Sequence", "S:startup-sequence, STARTUP", "S:startup-sequence, STARTUP"),
        ("STATUS, BREAK n", "STATUS, BREAK n", "STATUS, BREAK n"),
        ("Workbench drawer", "DRAWER <disk:>", "DRAWER <volume:>"),
        ("iconify gadget (OS4)", "Prozor › Ikona na radnom stolu", "Window › Iconify to the desk"),
    ],
    &[
        ("Super", "Win: Neo meni", "Win: the Neo menu"),
        ("ls, cat, ps", "ls, cat, ps", "ls, cat, ps"),
        ("kill -9 n", "BREAK n", "BREAK n"),
        ("kill -STOP / -CONT", "PAUSE n, RESUME n", "PAUSE n, RESUME n"),
        ("sensors", "SENSORS", "SENSORS"),
        ("~/.config", "ENVARC:", "ENVARC:"),
        ("/tmp", "TEMP: (T:)", "TEMP: (T:)"),
    ],
    &[
        ("F1 (QL), BREAK", "HELP, Ctrl+C", "HELP, Ctrl+C"),
        ("PRINT 2+2", "CALC 2+2", "CALC 2+2"),
        ("LOAD \"\", RUN", "RUN <program>", "RUN <program>"),
        ("CAT, DIR mdv1_", "DIR DH0:", "DIR DH0:"),
        ("QL look", "SETENV look ice (Win+L)", "SETENV look ice (Win+L)"),
    ],
    &[
        ("Home", "Win taster", "the Win key"),
        ("Start / Options", "Neo meni", "the Neo menu"),
        ("A / B", "Enter / Esc", "Enter / Esc"),
        ("D-pad", "strelice", "the arrows"),
    ],
    &[
        ("Atari: Desk meni", "Neo meni (Win)", "the Neo menu (Win)"),
        ("RISC OS: srednji klik", "desni klik (meni)", "a right-click (menu)"),
        ("RISC OS: iconbar", "Bar", "the Bar"),
        ("BeOS: Deskbar", "Bar, Neo meni", "the Bar, the Neo menu"),
        ("BeOS: Team Monitor", "Domar", "the Caretaker"),
        ("Haiku: Tracker", "DRAWER <disk:>", "DRAWER <volume:>"),
    ],
];

/// KEYS FROM <system> (step 368): the key table for a newcomer.
pub fn keys_from(arg: &str) {
    let word = arg.trim();
    let word = word.strip_prefix("from ").or_else(|| word.strip_prefix("FROM ")).unwrap_or(word);
    let Some(n) = from_number(word).filter(|n| *n > 0) else {
        println!("KEYS FROM WINDOWS | MAC | AMIGA | LINUX | QL | CONSOLE | RARE");
        return;
    };
    println!("{:<24} {}", tr("Tamo", "There").as_str(), tr("Ovde, na Neo-u", "Here, on Neo"));
    for (there, sr, en) in KEYS[n as usize - 1].iter() {
        println!("{:<24} {}", there, tr(sr, en));
    }
}
