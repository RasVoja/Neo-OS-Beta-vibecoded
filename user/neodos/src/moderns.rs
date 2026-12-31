//! Round 11 (24 December 2026): small tools from the modern-OS and
//! everyday lists.
//!
//! - `RECIPE SAVE|APPLY|SHOW [<file>]` (SR `RECEPT`, step 358): every
//!   setting of yours in one text file, to carry to another Neo or to keep;
//!   APPLY sets them all again (PRETEND only shows). Inspired by: NixOS
//!   configuration.nix (2003), the Amiga's ENVARC: drawer copied by hand.
//! - `SHELF [ADD <file>|REMOVE <n>|CLEAR|COPY TO <folder/>]` (SR `POLICA`,
//!   step 192): a place to park files while you work, then copy them all
//!   at once. Inspired by: the NeXTSTEP Shelf (1989), RISC OS pinboard.
//! - `GPX <file.gpx>` (step 211, first part): a track from a GPS or a phone
//!   app: points, distance, climb, time and pace. Inspired by: GPX 1.1
//!   (TopoGrafix, 2004), Organic Maps (2020).
//! - `NEWS [<file.xml>]` (SR `VESTI`, step 284, first part): the titles of a
//!   saved RSS or Atom feed; `NEWS SET <file>` keeps it in ENVARC:newsfile.
//!   Inspired by: AmRSS (Amiga, 2000s), Google Reader (2005).
//! - `STREETS <text|file>` (SR `ULICE`, step 212, first part): finds the
//!   street addresses in a text (Serbian and English: ulica, bulevar,
//!   trg, street, road…, with a number) and gives each a map link to
//!   OpenStreetMap. Inspired by: Apple data detectors (Mac OS 8, 1997).
//! - `MODCHECK <file>` (SR `PROVERIMODUL`, step 270, first part): a
//!   program or module's header (ELF, its processor and kind), size and
//!   SHA-256, and whether BOOT:'s list knows it. Inspired by: the OS-9
//!   module header and CRC (Microware, 1979).
//! - `SPEAK <text>` (SR `GOVORI`, step 275, first part): a small robot voice
//!   made here, vowel by vowel, through the sound card; the words also go
//!   to captions. Inspired by: Amiga `SAY` and `SPEAK:` (1985), the
//!   Galaksija's sound tricks (1983).

use crate::{tr, Shell};
use neo_rt::{print, println};

// ------------------------------------------------------------- RECIPE

const RECIPE_FILE: &str = "DH0:neo.recipe";
static mut BUF: [u8; 8192] = [0; 8192];

fn buf() -> &'static mut [u8; 8192] {
    unsafe { &mut *core::ptr::addr_of_mut!(BUF) }
}

pub fn recipe(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let file = w.next().filter(|f| !f.eq_ignore_ascii_case("pretend")).unwrap_or(RECIPE_FILE);
    let pretend = arg.split_whitespace().any(|x| x.eq_ignore_ascii_case("pretend"));
    let is = |a: &str, b: &str| what.eq_ignore_ascii_case(a) || what.eq_ignore_ascii_case(b);
    if is("save", "sacuvaj") {
        let table = unsafe { *core::ptr::addr_of!(crate::VAR_TABLE) };
        let b = buf();
        let mut n = 0;
        let mut push = |s: &[u8], n: &mut usize| {
            let k = s.len().min(b.len() - *n);
            b[*n..*n + k].copy_from_slice(&s[..k]);
            *n += k;
        };
        push(b"# Neo recipe: RECIPE APPLY <file> sets these again\n", &mut n);
        let mut count = 0;
        for v in table.iter().filter(|v| v.name_len > 0) {
            push(&v.name[..v.name_len as usize], &mut n);
            push(b" ", &mut n);
            push(&v.text[..v.text_len as usize], &mut n);
            push(b"\n", &mut n);
            count += 1;
        }
        if shell.put(file, &b[..n]) {
            println!("{} {} {} {}", tr("Recept:", "Recipe:"), count, tr("podešavanja u", "settings in"), file);
        }
        return;
    }
    if is("apply", "primeni") || is("show", "pokazi") {
        let b = buf();
        let Some(n) = shell.read_all(file, b) else {
            println!(
                "{}: {}",
                file,
                tr("nema tog fajla (RECIPE SAVE ga pravi)", "no such file (RECIPE SAVE makes one)")
            );
            return;
        };
        let text = core::str::from_utf8(&b[..n]).unwrap_or("");
        let show = is("show", "pokazi") || pretend;
        let mut count = 0;
        let mut changes = 0;
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let Some((name, value)) = line.split_once(' ') else { continue };
            if show {
                // Step 1231: what would change is shown before it changes.
                let now = crate::var_value(name.as_bytes()).and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("");
                if now == value.trim() {
                    println!("  {} = {}  ({})", name, value.trim(), tr("isto", "the same"));
                } else {
                    changes += 1;
                    println!(
                        "* {} = {}  ({} {})",
                        name,
                        value.trim(),
                        tr("sada", "now"),
                        if now.is_empty() { "-" } else { now }
                    );
                }
            } else {
                let mut cmd = neo_rt::lang::Txt::new();
                cmd.push("save ");
                cmd.push(name);
                cmd.push(" ");
                cmd.push(value.trim());
                crate::setenv(cmd.as_str());
            }
            count += 1;
        }
        println!(
            "{} {} {}",
            if show {
                tr("Recept bi postavio", "The recipe would set")
            } else {
                tr("Recept je postavio", "The recipe set")
            },
            count,
            tr("podešavanja.", "settings.")
        );
        if show {
            println!(
                "{} {} {}",
                changes,
                tr(
                    "bi se promenilo (označeno sa *); ostala su ista.",
                    "would change (marked *); the rest are the same."
                ),
                tr("RECIPE APPLY ih menja.", "RECIPE APPLY changes them.")
            );
        }
        return;
    }
    println!("RECIPE SAVE [<file>]  RECIPE SHOW [<file>]  RECIPE APPLY [<file>] [PRETEND]");
    println!(
        "  {}",
        tr("Sva tvoja podešavanja u jednom fajlu (DH0:neo.recipe).", "All your settings in one file (DH0:neo.recipe).")
    );
}

// -------------------------------------------------------------- SHELF

const SHELF_FILE: &str = "DH0:shelf.list";

/// The COPY lines SHELF COPY leaves for Neo DOS to run.
static mut PENDING: [[u8; 160]; 16] = [[0; 160]; 16];
static mut PENDING_LEN: [usize; 16] = [0; 16];

/// One COPY line SHELF COPY left (`k` below the count it gave back).
pub fn pending(k: usize) -> &'static str {
    let (b, n) = unsafe { (&(*core::ptr::addr_of!(PENDING))[k % 16], (*core::ptr::addr_of!(PENDING_LEN))[k % 16]) };
    core::str::from_utf8(&b[..n]).unwrap_or("")
}

/// SHELF: gives back how many COPY lines `COPY TO` left to run.
pub fn shelf(shell: &Shell, arg: &str) -> usize {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let is = |a: &str, b: &str| what.eq_ignore_ascii_case(a) || what.eq_ignore_ascii_case(b);
    let mut list = [0u8; 2048];
    let n = shell.read_all(SHELF_FILE, &mut list).unwrap_or(0);
    let text = core::str::from_utf8(&list[..n]).unwrap_or("");
    if is("add", "dodaj") {
        let Some(path) = w.next() else {
            println!("SHELF ADD <{}>", tr("fajl", "file"));
            return 0;
        };
        if shell.resolve(path).is_none() {
            println!("{}: {}", path, tr("ne vidim taj fajl", "I can't see that file"));
            return 0;
        }
        let parts: [&[u8]; 3] = [text.as_bytes(), path.as_bytes(), b"\n"];
        if shell.put_parts(SHELF_FILE, &parts) {
            println!(
                "{} {} ({} {})",
                tr("Na polici:", "On the shelf:"),
                path,
                text.lines().count() + 1,
                tr("ukupno", "in all")
            );
        }
        return 0;
    }
    if is("clear", "isprazni") {
        if shell.put(SHELF_FILE, b"") {
            println!("{}", tr("Polica je prazna.", "The shelf is empty."));
        }
        return 0;
    }
    if is("remove", "skini") {
        let k: usize = w.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let mut out = [0u8; 2048];
        let mut m = 0;
        for (i, l) in text.lines().enumerate() {
            if i + 1 != k {
                out[m..m + l.len()].copy_from_slice(l.as_bytes());
                m += l.len();
                out[m] = b'\n';
                m += 1;
            }
        }
        if shell.put(SHELF_FILE, &out[..m]) {
            println!("{} {}", tr("Skinuto sa police:", "Taken off the shelf:"), k);
        }
        return 0;
    }
    if is("copy", "kopiraj") {
        let to = w.find(|x| !x.eq_ignore_ascii_case("to")).unwrap_or("");
        if to.is_empty() {
            println!("SHELF COPY TO <{}>", tr("fascikla/", "folder/"));
            return 0;
        }
        let mut count = 0;
        for path in text.lines().filter(|l| !l.trim().is_empty()).take(16) {
            let parts = ["copy ", path.trim(), " to ", to];
            let (b, n) = unsafe {
                (&mut (*core::ptr::addr_of_mut!(PENDING))[count], &mut (*core::ptr::addr_of_mut!(PENDING_LEN))[count])
            };
            *n = 0;
            for p in parts {
                let k = p.len().min(160 - *n);
                b[*n..*n + k].copy_from_slice(&p.as_bytes()[..k]);
                *n += k;
            }
            count += 1;
        }
        return count;
    }
    if text.trim().is_empty() {
        println!(
            "{}",
            tr(
                "Polica je prazna. SHELF ADD <fajl> stavlja fajl na nju.",
                "The shelf is empty. SHELF ADD <file> puts a file on it."
            )
        );
        return 0;
    }
    println!("{}", tr("Na polici:", "On the shelf:"));
    for (i, l) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        println!("  {}. {}", i + 1, l);
    }
    println!("SHELF ADD <{0}> | REMOVE <n> | CLEAR | COPY TO <{1}>", tr("fajl", "file"), tr("fascikla/", "folder/"));
    0
}

// ---------------------------------------------------------------- GPX

/// Cosine of an angle in radians (enough for latitudes).
fn cos(x: f64) -> f64 {
    let x2 = x * x;
    1.0 - x2 / 2.0 + x2 * x2 / 24.0 - x2 * x2 * x2 / 720.0 + x2 * x2 * x2 * x2 / 40_320.0
}

fn sqrt(v: f64) -> f64 {
    if v <= 0.0 {
        return 0.0;
    }
    let mut g = if v > 1.0 { v / 2.0 } else { 1.0 };
    for _ in 0..30 {
        g = 0.5 * (g + v / g);
    }
    g
}

/// The value of attribute `name` in a tag's text.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(name)?;
    let rest = &tag[at + name.len()..];
    let rest = rest.trim_start().strip_prefix('=')?.trim_start();
    let q = rest.chars().next()?;
    let rest = &rest[1..];
    Some(&rest[..rest.find(q)?])
}

/// The text between `<name>` and `</name>` in `s`.
fn inner<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let open = s.find(name)?;
    let after = &s[open..];
    let start = after.find('>')? + 1;
    let body = &after[start..];
    let end = body.find("</")?;
    Some(body[..end].trim())
}

/// Seconds from an ISO time "2026-12-24T10:15:30Z" (UTC).
pub fn iso_seconds(t: &str) -> Option<i64> {
    let (d, h) = t.split_once('T')?;
    let mut dp = d.split('-').map(|x| x.parse::<i64>());
    let (y, m, dd) = (dp.next()?.ok()?, dp.next()?.ok()?, dp.next()?.ok()?);
    let mut hp = h.trim_end_matches('Z').split(':').map(|x| x.split('.').next().unwrap_or("0").parse::<i64>());
    let (hh, mm, ss) = (hp.next()?.ok()?, hp.next()?.ok()?, hp.next().and_then(|x| x.ok()).unwrap_or(0));
    let yy = if m <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + dd - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(days * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// Sums of a track: (points, metres, climb in metres, seconds).
pub fn track(text: &str) -> (u32, f64, f64, i64) {
    let mut points = 0;
    let mut metres = 0.0;
    let mut climb = 0.0;
    let mut last: Option<(f64, f64, Option<f64>)> = None;
    let (mut first_t, mut last_t) = (None, None);
    let mut rest = text;
    while let Some(at) = rest.find("<trkpt").or_else(|| rest.find("<rtept")) {
        let chunk = &rest[at..];
        let end = chunk
            .find("</trkpt>")
            .or_else(|| chunk.find("</rtept>"))
            .or_else(|| chunk.find("/>"))
            .unwrap_or(chunk.len());
        let one = &chunk[..end];
        let head = &one[..one.find('>').unwrap_or(one.len())];
        let lat: Option<f64> = attr(head, "lat").and_then(|v| v.parse().ok());
        let lon: Option<f64> = attr(head, "lon").and_then(|v| v.parse().ok());
        if let (Some(lat), Some(lon)) = (lat, lon) {
            let ele: Option<f64> = inner(one, "<ele").and_then(|v| v.parse().ok());
            if let Some(t) = inner(one, "<time").and_then(iso_seconds) {
                first_t.get_or_insert(t);
                last_t = Some(t);
            }
            if let Some((plat, plon, pele)) = last {
                let r = 6_371_000.0;
                let rad = core::f64::consts::PI / 180.0;
                let x = (lon - plon) * rad * cos((lat + plat) / 2.0 * rad);
                let y = (lat - plat) * rad;
                metres += r * sqrt(x * x + y * y);
                if let (Some(a), Some(b)) = (pele, ele) {
                    if b > a {
                        climb += b - a;
                    }
                }
            }
            last = Some((lat, lon, ele));
            points += 1;
        }
        rest = &chunk[end.max(1)..];
    }
    let secs = match (first_t, last_t) {
        (Some(a), Some(b)) if b > a => b - a,
        _ => 0,
    };
    (points, metres, climb, secs)
}

pub fn gpx(shell: &Shell, arg: &str) {
    let file = arg.trim();
    if file.is_empty() {
        println!("GPX <{}>", tr("fajl.gpx", "file.gpx"));
        return;
    }
    let b = buf();
    let Some(n) = shell.read_all(file, b) else {
        println!("{}: {}", file, tr("nema tog fajla", "no such file"));
        return;
    };
    let text = core::str::from_utf8(&b[..n]).unwrap_or("");
    let name = inner(text, "<name").unwrap_or("-");
    let (points, metres, climb, secs) = track(text);
    if points == 0 {
        println!("{}", tr("U fajlu nema tačaka staze (trkpt).", "There are no track points (trkpt) in the file."));
        return;
    }
    println!("{} {}", tr("Staza:", "Track:"), name);
    println!("  {} {}", tr("Tačaka:", "Points:"), points);
    let km = metres / 1000.0;
    println!("  {} {}.{:02} km", tr("Dužina:", "Distance:"), km as u64, ((km - (km as u64) as f64) * 100.0) as u64);
    println!("  {} {} m", tr("Uspon:", "Climb:"), climb as u64);
    if secs > 0 {
        println!("  {} {}:{:02}:{:02}", tr("Vreme:", "Time:"), secs / 3600, secs / 60 % 60, secs % 60);
        if km > 0.01 {
            let pace = (secs as f64 / km) as i64;
            let speed = km / (secs as f64 / 3600.0);
            println!(
                "  {} {}:{:02} min/km, {}.{} km/h",
                tr("Tempo:", "Pace:"),
                pace / 60,
                pace % 60,
                speed as u64,
                ((speed - (speed as u64) as f64) * 10.0) as u64
            );
        }
    }
    if n == b.len() {
        println!(
            "  ({})",
            tr(
                "fajl je veći od 8 KB, pročitan je samo početak",
                "the file is larger than 8 KB, only its start was read"
            )
        );
    }
}

// --------------------------------------------------------------- NEWS

pub fn news(shell: &Shell, arg: &str) {
    let a = arg.trim();
    if let Some(f) = a.strip_prefix("set ").or_else(|| a.strip_prefix("SET ")) {
        let mut cmd = neo_rt::lang::Txt::new();
        cmd.push("save newsfile ");
        cmd.push(f.trim());
        crate::setenv(cmd.as_str());
        return;
    }
    let file = if a.is_empty() { crate::var_text("newsfile").unwrap_or("DH0:news.xml") } else { a };
    let b = buf();
    let Some(n) = shell.read_all(file, b) else {
        println!(
            "{}: {}",
            file,
            tr(
                "nema fajla. Sačuvaj RSS ili Atom fajl (npr. sa telefona na stik), pa NEWS <fajl> ili NEWS SET <fajl>.",
                "no file. Save an RSS or Atom file (say from a phone to a stick), then NEWS <file> or NEWS SET <file>."
            )
        );
        return;
    };
    let text = core::str::from_utf8(&b[..n]).unwrap_or("");
    let feed = inner(text, "<title").unwrap_or("-");
    println!("{} {}", tr("Vesti:", "News:"), clean(feed).as_str());
    let item = if text.contains("<item") { "<item" } else { "<entry" };
    let mut rest = text;
    let mut shown = 0;
    while let Some(at) = rest.find(item) {
        let chunk = &rest[at + item.len()..];
        if let Some(t) = inner(chunk, "<title") {
            shown += 1;
            println!("  {:>2}. {}", shown, clean(t).as_str());
        }
        rest = chunk;
        if shown == 12 {
            break;
        }
    }
    if shown == 0 {
        println!("  {}", tr("(nema vesti u fajlu)", "(no items in the file)"));
    }
}

/// A title without CDATA and the common entities.
fn clean(t: &str) -> neo_rt::lang::Txt {
    let t = t.trim_start_matches("<![CDATA[").trim_end_matches("]]>");
    let mut out = neo_rt::lang::Txt::new();
    let mut rest = t;
    while let Some(i) = rest.find('&') {
        out.push(&rest[..i]);
        let tail = &rest[i..];
        let (rep, len) =
            [("&amp;", "&"), ("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&apos;", "'")]
                .iter()
                .find(|(e, _)| tail.starts_with(e))
                .map(|(e, r)| (*r, e.len()))
                .unwrap_or(("&", 1));
        out.push(rep);
        rest = &tail[len..];
    }
    out.push(rest);
    out
}

// -------------------------------------------------------------- SPEAK

static mut VOICE: [u8; 2 * 24 * 4000] = [0; 2 * 24 * 4000];

/// Two formants (Hz) of a vowel, as a small robot voice says it.
fn formants(c: char) -> Option<(u32, u32)> {
    Some(match c.to_ascii_lowercase() {
        'a' => (730, 1090),
        'e' => (530, 1840),
        'i' => (270, 2290),
        'o' => (570, 840),
        'u' => (300, 870),
        'y' => (300, 2000),
        _ => return None,
    })
}

fn tone(p: u32) -> i32 {
    // A triangle in thousandths of a turn.
    if p < 500 {
        p as i32 * 4 - 1000
    } else {
        3000 - p as i32 * 4
    }
}

pub fn speak(arg: &str) {
    let text = arg.trim();
    if text.is_empty() {
        println!("SPEAK <{0}>, SPEAK VOLUME 0-100", tr("tekst", "text"));
        return;
    }
    // Step 1474: the voice has its own volume.
    let (first, rest) = text.split_once(' ').unwrap_or((text, ""));
    if (first.eq_ignore_ascii_case("volume") || first.eq_ignore_ascii_case("glasnoca"))
        && (rest.is_empty() || rest.trim().trim_end_matches('%').parse::<u32>().is_ok())
    {
        crate::soundfont::volumes("voicevolume", rest);
        return;
    }
    crate::access::caption(text, text);
    println!("{} {}", tr("Govori:", "Says:"), text);
    say(text);
}

/// The small voice alone (`SPEAK`, and the spoken moments of step 1474).
pub fn say(text: &str) {
    let loud = crate::var_text("voicevolume").and_then(|t| t.trim().parse::<i32>().ok()).unwrap_or(100).clamp(0, 100);
    let v = unsafe { &mut *core::ptr::addr_of_mut!(VOICE) };
    let mut at = 0usize;
    let mut seed: u32 = 12_345;
    let room = v.len() / 2;
    for c in text.chars() {
        let (len, kind) = match c {
            ' ' | ',' => (24 * 70, 0),
            '.' | '!' | '?' => (24 * 200, 0),
            c if formants(c).is_some() => (24 * 110, 1),
            c if c.is_alphabetic() => (24 * 45, 2),
            _ => (0, 0),
        };
        let len = len.min(room - at);
        let (f1, f2) = formants(c).unwrap_or((0, 0));
        for k in 0..len {
            let edge = (k.min(len - k) as i32 * 1000 / 96).min(1000);
            let s = match kind {
                1 => {
                    // A buzz at 110 Hz shaped by the two formants.
                    let p1 = ((k as u64 * f1 as u64 * 1000 / 24_000) % 1000) as u32;
                    let p2 = ((k as u64 * f2 as u64 * 1000 / 24_000) % 1000) as u32;
                    let pulse = if (k * 110 / 240) % 100 < 30 { 1000 } else { 400 };
                    (tone(p1) * 2 + tone(p2)) * pulse / 3000
                }
                2 => {
                    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    ((seed >> 16) as i32 % 1000) / 3
                }
                _ => 0,
            };
            let val = ((s * 6 * edge / 1000).clamp(-7000, 7000) * loud / 100) as i16;
            v[2 * (at + k)..2 * (at + k) + 2].copy_from_slice(&val.to_le_bytes());
        }
        at += len;
        if at >= room {
            break;
        }
    }
    let _ = neo_rt::hardware(crate::KEYBOARD, 40, &mut v[..2 * at]);
    print!("");
}

// ------------------------------------------------------------ STREETS

const STREET_WORDS: [&str; 18] = [
    "ulica",
    "ul.",
    "bulevar",
    "bul.",
    "trg",
    "put",
    "sokak",
    "kej",
    "venac",
    "street",
    "st.",
    "road",
    "rd.",
    "avenue",
    "ave.",
    "lane",
    "square",
    "boulevard",
];

/// Calls `found` with every address in `text`: from a street word back to
/// the start of the name and on to the house number.
pub fn addresses(text: &str, found: &mut dyn FnMut(&str)) -> usize {
    let mut count = 0;
    for line in text.lines() {
        let words: [&str; 64] = {
            let mut a = [""; 64];
            for (i, w) in line.split_whitespace().take(64).enumerate() {
                a[i] = w;
            }
            a
        };
        let n = line.split_whitespace().count().min(64);
        let mut i = 0;
        while i < n {
            let w = words[i].trim_matches(|c: char| c == ',' || c == ';');
            if STREET_WORDS.iter().any(|s| w.eq_ignore_ascii_case(s)) {
                // The name: up to three capitalised words before or after.
                let mut start = i;
                while start > 0 && i - start < 3 && words[start - 1].chars().next().is_some_and(|c| c.is_uppercase()) {
                    start -= 1;
                }
                let mut end = i + 1;
                while end < n && end - i <= 4 && !words[end].chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    end += 1;
                }
                if end < n && words[end].chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    let first = words[start].as_ptr() as usize - line.as_ptr() as usize;
                    let last_w = words[end].trim_end_matches(|c: char| c == ',' || c == '.' || c == ';');
                    let last = last_w.as_ptr() as usize - line.as_ptr() as usize + last_w.len();
                    found(&line[first..last]);
                    count += 1;
                    i = end;
                }
            }
            i += 1;
        }
    }
    count
}

pub fn address(shell: &Shell, arg: &str) {
    let a = arg.trim();
    if a.is_empty() {
        println!("STREETS <{}>|\"<{}>\"", tr("fajl", "file"), tr("tekst", "text"));
        return;
    }
    let b = buf();
    let text = match a.strip_prefix('"') {
        Some(t) => t.trim_end_matches('"'),
        None => match shell.read_all(a, b) {
            Some(n) => core::str::from_utf8(&b[..n]).unwrap_or(""),
            None => a,
        },
    };
    let n = addresses(text, &mut |adr| {
        println!("  {}", adr);
        print!("    https://www.openstreetmap.org/search?query=");
        for c in adr.chars() {
            match c {
                ' ' => print!("+"),
                c if c.is_ascii_alphanumeric() || c == '.' || c == '-' => print!("{}", c),
                c => {
                    let mut e = [0u8; 4];
                    for byte in c.encode_utf8(&mut e).bytes() {
                        print!("%{:02X}", byte);
                    }
                }
            }
        }
        println!();
    });
    if n == 0 {
        println!("{}", tr("Nisam našao adresu (ulica i broj).", "I found no address (street and number)."));
    }
}

// ----------------------------------------------------------- MODCHECK

pub fn modcheck(shell: &Shell, arg: &str) {
    let file = arg.trim();
    if file.is_empty() {
        println!("MODCHECK <{}>", tr("fajl", "file"));
        return;
    }
    let big = crate::disc::big();
    let Some(n) = shell.read_all(file, big) else {
        crate::no_file(file);
        return;
    };
    let data = &crate::disc::big()[..n];
    println!("{} {} ({} {})", tr("Modul:", "Module:"), file, n, tr("bajtova", "bytes"));
    if data.len() >= 20 && data[..4] == *b"\x7fELF" {
        let class = if data[4] == 2 { "64-bit" } else { "32-bit" };
        let kind = match u16::from_le_bytes([data[16], data[17]]) {
            1 => tr("objekat", "object"),
            2 => tr("program", "program"),
            3 => tr("deljena biblioteka ili PIE program", "shared library or PIE program"),
            _ => tr("drugo", "other"),
        };
        let cpu = match u16::from_le_bytes([data[18], data[19]]) {
            0x3E => "x86_64",
            0xB7 => "AArch64 (ARM)",
            0x03 => "x86 (32-bit)",
            0xF3 => "RISC-V",
            _ => "?",
        };
        println!("  {} ELF {}, {}, {}", tr("Zaglavlje:", "Header:"), class, cpu, kind.as_str());
        let here = if cfg!(target_arch = "aarch64") { "AArch64 (ARM)" } else { "x86_64" };
        if cpu != here {
            println!("  {} {}", tr("Pažnja: ovaj računar je", "Note: this computer is"), here);
        }
    } else if data.starts_with(b"PK\x03\x04") {
        println!("  {}", tr("Zaglavlje: zip arhiva (paket)", "Header: zip archive (a package)"));
    } else {
        println!("  {}", tr("Zaglavlje: nije program (nema ELF zaglavlja)", "Header: not a program (no ELF header)"));
    }
    let mut h = neo_disc::sha256::Sha256::new();
    h.update(data);
    let d = neo_disc::sha256::hex(&h.finish());
    let hex = core::str::from_utf8(&d).unwrap_or("?");
    println!("  SHA-256 {}", hex);
    // BOOT:'s list (SYSCHECK) knows the system's own files.
    let list = buf();
    let known = shell
        .read_all("BOOT:SYSTEM.sha256", list)
        .map(|k| core::str::from_utf8(&list[..k]).unwrap_or("").contains(hex))
        .unwrap_or(false);
    println!(
        "  {}",
        if known {
            tr(
                "U spisku sistema (SYSCHECK): da, ovo je Neo-ov fajl.",
                "In the system's list (SYSCHECK): yes, this is Neo's own file.",
            )
        } else {
            tr(
                "U spisku sistema: ne (tvoj ili spoljni fajl; potpisi modula dolaze kasnije).",
                "In the system's list: no (yours or from outside; module signatures come later).",
            )
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gpx_track_sums() {
        let t = r#"<gpx><trk><name>Kalemegdan</name><trkseg>
<trkpt lat="44.8225" lon="20.4500"><ele>100</ele><time>2026-12-24T10:00:00Z</time></trkpt>
<trkpt lat="44.8315" lon="20.4500"><ele>120</ele><time>2026-12-24T10:06:00Z</time></trkpt>
</trkseg></trk></gpx>"#;
        let (p, m, c, s) = track(t);
        assert_eq!(p, 2);
        assert!((m - 1000.0).abs() < 10.0, "{}", m);
        assert_eq!(c as u32, 20);
        assert_eq!(s, 360);
    }

    #[test]
    fn finds_addresses() {
        let mut seen = 0;
        let n = addresses("Dođi u Knez Mihailova ulica 12, posle u Main Street 5.", &mut |_| seen += 1);
        assert_eq!(n, 2);
    }
}
