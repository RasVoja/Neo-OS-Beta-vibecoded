//! `CALENDAR` (SR `KALENDAR`), step 578 first part (docs/ADDITIONS-REVIEW.md,
//! row 6): one calendar zoomed from a day to a year, with Serbia's public
//! holidays and the Orthodox Easter worked out for any year from 1900 to
//! 2099, and the working days of every month.
//!
//! `CALENDAR` the month, `CALENDAR DAY|WEEK|MONTH|YEAR` the zoom,
//! `CALENDAR <yyyy-mm>` or `CALENDAR YEAR <yyyy>` another time,
//! `CALENDAR HOLIDAYS [yyyy]` the holidays of a year (SR `PRAZNICI`).
//! A holiday on a Sunday moves to Monday, as the law says (Zakon o
//! državnim i drugim praznicima u Republici Srbiji, 2001), except the
//! religious ones.
//!
//! Inspired by: the BALMUDA Phone Scheduler and its zoom (BALMUDA, 2021),
//! `cal` (Unix V1, 1971), the Amiga Calendar of Digita Organiser (1993).

use crate::{from_unix, tr};
use neo_rt::{print, println};

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
pub(crate) fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Back from days to (year, month, day).
pub(crate) fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}

/// 0 Monday … 6 Sunday.
fn weekday(z: i64) -> i64 {
    (z + 3).rem_euclid(7)
}

fn month_len(y: i64, m: i64) -> i64 {
    days(if m == 12 { y + 1 } else { y }, if m == 12 { 1 } else { m + 1 }, 1) - days(y, m, 1)
}

/// The Orthodox Easter (Meeus' Julian algorithm, 13 days to the
/// Gregorian calendar from 1900 to 2099): days since 1970.
pub fn orthodox_easter(y: i64) -> i64 {
    let (a, b, c) = (y % 4, y % 7, y % 19);
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let m = (d + e + 114) / 31;
    let day = (d + e + 114) % 31 + 1;
    // The Julian date as a Gregorian one, then 13 days on.
    days(y, m, day) + 13
}

const MONTHS: [(&str, &str); 12] = [
    ("januar", "January"),
    ("februar", "February"),
    ("mart", "March"),
    ("april", "April"),
    ("maj", "May"),
    ("jun", "June"),
    ("jul", "July"),
    ("avgust", "August"),
    ("septembar", "September"),
    ("oktobar", "October"),
    ("novembar", "November"),
    ("decembar", "December"),
];
const DAYS: [(&str, &str); 7] = [
    ("ponedeljak", "Monday"),
    ("utorak", "Tuesday"),
    ("sreda", "Wednesday"),
    ("četvrtak", "Thursday"),
    ("petak", "Friday"),
    ("subota", "Saturday"),
    ("nedelja", "Sunday"),
];

/// Serbia's public holidays in a year: (day, Serbian, English, moved).
/// Up to 14 of them.
fn holidays(y: i64, out: &mut [(i64, &'static str, &'static str, bool); 16]) -> usize {
    let mut n = 0;
    let mut add = |z: i64, sr: &'static str, en: &'static str, moved: bool| {
        if n < out.len() {
            out[n] = (z, sr, en, moved);
            n += 1;
        }
    };
    // State holidays, two days each but Armistice Day; a Sunday moves on.
    let state: [(i64, i64, i64, &str, &str); 4] = [
        (1, 1, 2, "Nova godina", "New Year"),
        (2, 15, 2, "Sretenje, Dan državnosti", "Statehood Day (Sretenje)"),
        (5, 1, 2, "Praznik rada", "Labour Day"),
        (11, 11, 1, "Dan primirja u Prvom svetskom ratu", "Armistice Day (World War I)"),
    ];
    let easter = orthodox_easter(y);
    for (m, d, len, sr, en) in state {
        let first = days(y, m, d);
        let mut sunday = false;
        for k in 0..len {
            add(first + k, sr, en, false);
            sunday |= weekday(first + k) == 6;
        }
        // On a Sunday: the first working day after is free (not when
        // Easter Monday already is).
        if sunday {
            let mut z = first + len;
            while weekday(z) >= 5 || z == easter + 1 {
                z += 1;
            }
            add(z, sr, en, true);
        }
    }
    add(days(y, 1, 7), "Božić (pravoslavni)", "Christmas (Orthodox)", false);
    add(easter - 2, "Veliki petak", "Good Friday (Orthodox)", false);
    add(easter, "Vaskrs", "Easter (Orthodox)", false);
    add(easter + 1, "Vaskršnji ponedeljak", "Easter Monday (Orthodox)", false);
    // In order.
    out[..n].sort_unstable_by_key(|h| h.0);
    n
}

fn holiday_on(z: i64, hs: &[(i64, &'static str, &'static str, bool)]) -> Option<(&'static str, &'static str, bool)> {
    hs.iter().find(|h| h.0 == z).map(|h| (h.1, h.2, h.3))
}

/// Monday to Friday that are not holidays.
fn working_days(y: i64, m: i64, hs: &[(i64, &'static str, &'static str, bool)]) -> i64 {
    let first = days(y, m, 1);
    (first..first + month_len(y, m)).filter(|&z| weekday(z) < 5 && holiday_on(z, hs).is_none()).count() as i64
}

fn name(h: (&'static str, &'static str, bool)) -> crate::Txt {
    let mut t = tr(h.0, h.1);
    if h.2 {
        t.push(tr(" (neradni dan jer je praznik pao u nedelju)", " (day off: the holiday fell on a Sunday)").as_str());
    }
    t
}

fn month(y: i64, m: i64, today: i64, hs: &[(i64, &'static str, &'static str, bool)]) {
    let (sr, en) = MONTHS[m as usize - 1];
    println!("{} {}", tr(sr, en), y);
    println!("{}", tr(" Po  Ut  Sr  Če  Pe  Su  Ne", " Mo  Tu  We  Th  Fr  Sa  Su"));
    let first = days(y, m, 1);
    for _ in 0..weekday(first) {
        print!("    ");
    }
    for d in 1..=month_len(y, m) {
        let z = first + d - 1;
        // [dd] today, dd* a holiday.
        if z == today {
            print!("[{:2}]", d);
        } else if holiday_on(z, hs).is_some() {
            print!(" {:2}*", d);
        } else {
            print!(" {:2} ", d);
        }
        if weekday(z) == 6 {
            println!();
        }
    }
    if weekday(first + month_len(y, m) - 1) != 6 {
        println!();
    }
    for h in hs.iter().filter(|h| civil(h.0).0 == y && civil(h.0).1 == m) {
        println!("  * {}. {}", civil(h.0).2, name((h.1, h.2, h.3)).as_str());
    }
    println!("{}{}", tr("Radnih dana: ", "Working days: "), working_days(y, m, hs));
}

/// The zoom levels from close to far (step 578b), as CALENDAR's words.
const LEVELS: [&str; 4] = ["day", "week", "month", "year"];

/// CALENDAR IN|OUT (SR UVECAJ|UMANJI, step 578b): the time zoom one level
/// closer or farther, from the level kept in ENVARC:calzoom (the month at
/// first); a plain CALENDAR opens at that level. End user: IN and OUT, like
/// pinching a picture; power user: `CALENDAR YEAR 1999` and the rest still
/// go straight to a level and a time.
pub fn command(arg: &str) {
    let first = arg.split_whitespace().next().unwrap_or("");
    let kept =
        crate::var_text("calzoom").map(str::trim).and_then(|k| LEVELS.iter().position(|l| l.eq_ignore_ascii_case(k)));
    let step: Option<i32> = match first {
        w if w.eq_ignore_ascii_case("in") || w.eq_ignore_ascii_case("uvecaj") || w == "+" => Some(-1),
        w if w.eq_ignore_ascii_case("out") || w.eq_ignore_ascii_case("umanji") || w == "-" => Some(1),
        _ => None,
    };
    if let Some(d) = step {
        let now = kept.unwrap_or(2) as i32;
        let to = (now + d).clamp(0, 3) as usize;
        if to as i32 == now {
            println!(
                "{}",
                if d < 0 {
                    tr("Bliže od dana ne ide.", "No closer than a day.")
                } else {
                    tr("Dalje od godine ne ide.", "No farther than a year.")
                }
            );
        }
        let mut line = neo_rt::lang::Txt::new();
        line.push("save calzoom ");
        line.push(LEVELS[to]);
        crate::setenv(line.as_str());
        let mut next = neo_rt::lang::Txt::new();
        next.push(LEVELS[to]);
        next.push(" ");
        next.push(arg.trim_start().get(first.len()..).unwrap_or("").trim());
        return show(next.as_str());
    }
    match (first.is_empty(), kept) {
        (true, Some(k)) => show(LEVELS[k]),
        _ => show(arg),
    }
}

/// The day's line for TODAY (step 1425): date, holiday or working day.
pub fn today_line() {
    show("day");
}

fn show(arg: &str) {
    let now = neo_rt::clock();
    let (ty, tm, td, h, _, _) = from_unix(now);
    let today = days(ty as i64, tm as i64, td as i64);
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    let is = |names: &[&str]| names.iter().any(|n| first.eq_ignore_ascii_case(n));
    // A year or a year-month anywhere in the words.
    let mut y = ty as i64;
    let mut m = tm as i64;
    for word in arg.split_whitespace() {
        let mut parts = word.split('-');
        if let Some(Ok(yy)) = parts.next().map(str::parse::<i64>) {
            if (1900..=2099).contains(&yy) {
                y = yy;
                if let Some(Ok(mm)) = parts.next().map(str::parse::<i64>) {
                    if (1..=12).contains(&mm) {
                        m = mm;
                    }
                }
            }
        }
    }
    let mut hs = [(0, "", "", false); 16];
    let n = holidays(y, &mut hs);
    let hs = &hs[..n];
    if is(&["day", "dan"]) {
        let (sr, en) = DAYS[weekday(today) as usize];
        let (msr, men) = MONTHS[tm as usize - 1];
        println!("{} {}. {} {}.", tr(sr, en), td, tr(msr, men), ty);
        match holiday_on(today, hs) {
            Some(hd) => println!("{}{}", tr("Praznik: ", "Holiday: "), name(hd).as_str()),
            None if weekday(today) >= 5 => println!("{}", tr("Vikend.", "Weekend.")),
            None => println!("{}", tr("Radni dan.", "A working day.")),
        }
        println!("{}{} (UTC)", tr("Sati do kraja dana: ", "Hours left today: "), 24 - h);
        let next = hs.iter().find(|x| x.0 > today);
        if let Some(x) = next {
            let (yy, mm, dd) = civil(x.0);
            println!(
                "{}{}-{:02}-{:02} {} ({} {})",
                tr("Sledeći praznik: ", "Next holiday: "),
                yy,
                mm,
                dd,
                tr(x.1, x.2).as_str(),
                x.0 - today,
                tr("dana", "days")
            );
        }
    } else if is(&["week", "nedelja", "sedmica"]) {
        let monday = today - weekday(today);
        println!("{}", tr("Ova nedelja:", "This week:"));
        for z in monday..monday + 7 {
            let (yy, mm, dd) = civil(z);
            let (sr, en) = DAYS[weekday(z) as usize];
            let mark = if z == today { ">" } else { " " };
            print!("{} {}-{:02}-{:02} {:<11}", mark, yy, mm, dd, tr(sr, en).as_str());
            let mut all = [(0, "", "", false); 16];
            let k = holidays(yy, &mut all);
            match holiday_on(z, &all[..k]) {
                Some(hd) => println!(" * {}", name(hd).as_str()),
                None => println!(),
            }
        }
    } else if is(&["year", "godina"]) {
        println!("{} {}", tr("Godina", "Year"), y);
        let mut total = 0;
        for mm in 1..=12 {
            let (sr, en) = MONTHS[mm as usize - 1];
            let wd = working_days(y, mm, hs);
            total += wd;
            print!("  {:<10} {:2} {}", tr(sr, en).as_str(), wd, tr("radnih", "working"));
            let mut last = 0;
            for x in hs.iter().filter(|x| civil(x.0).1 == mm) {
                // Two holidays on one day (Easter on Labour Day) once.
                if x.0 != last {
                    print!("  {}*", civil(x.0).2);
                }
                last = x.0;
            }
            println!();
        }
        println!("{}{}", tr("Ukupno radnih dana: ", "Working days in all: "), total);
        println!("{}", tr("Zum: KALENDAR DAN | NEDELJA | MESEC | GODINA", "Zoom: CALENDAR DAY | WEEK | MONTH | YEAR"));
    } else if is(&["holidays", "praznici"]) {
        println!("{} {}:", tr("Državni i verski praznici u Srbiji,", "Public holidays in Serbia,"), y);
        for x in hs {
            let (yy, mm, dd) = civil(x.0);
            let (sr, en) = DAYS[weekday(x.0) as usize];
            println!("  {}-{:02}-{:02} {:<11} {}", yy, mm, dd, tr(sr, en).as_str(), name((x.1, x.2, x.3)).as_str());
        }
    } else if first.is_empty() || is(&["month", "mesec"]) || first.as_bytes()[0].is_ascii_digit() {
        month(y, m, today, hs);
    } else {
        println!("CALENDAR [DAY | WEEK | MONTH | YEAR | HOLIDAYS] [yyyy-mm]  (KALENDAR DAN | NEDELJA | MESEC | GODINA | PRAZNICI)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easter() {
        // Orthodox Easter: 2024-05-05, 2025-04-20, 2026-04-12, 2027-05-02.
        assert_eq!(civil(orthodox_easter(2024)), (2024, 5, 5));
        assert_eq!(civil(orthodox_easter(2025)), (2025, 4, 20));
        assert_eq!(civil(orthodox_easter(2026)), (2026, 4, 12));
        assert_eq!(civil(orthodox_easter(2027)), (2027, 5, 2));
    }

    #[test]
    fn sunday_moves() {
        // 2026-11-11 is a Wednesday; 2029-11-11 a Sunday, Monday free.
        let mut hs = [(0, "", "", false); 16];
        let n = holidays(2029, &mut hs);
        assert!(hs[..n].iter().any(|h| civil(h.0) == (2029, 11, 12) && h.3));
        assert_eq!(weekday(days(2026, 12, 18)), 4);
    }
}

// ----------------------------------------------------------------- CAL

/// ISO 8601 week number of day `z` (the week with the year's first
/// Thursday is week 1).
fn iso_week(z: i64) -> i64 {
    let thursday = z - weekday(z) + 3;
    let (y, _, _) = civil(thursday);
    (thursday - days(y, 1, 1)) / 7 + 1
}

/// The slava kept with `CAL SLAVA <dd.mm> <name>`: (month, day, name).
fn slava() -> Option<(i64, i64, &'static str)> {
    let v = crate::var_text("slava")?.trim();
    let (date, name) = v.split_once(' ').unwrap_or((v, ""));
    let (d, m) = date.split_once('.')?;
    let (d, m) = (d.parse::<i64>().ok()?, m.trim_end_matches('.').parse::<i64>().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((m, d, name.trim()))
}

/// One month, small: a week number column, `dd<` today, `dd*` a holiday,
/// `ddS` the slava. Lines go into `out` (seven at most, 31 characters).
fn small_month(y: i64, m: i64, today: i64, hs: &[(i64, &'static str, &'static str, bool)], out: &mut [crate::Txt; 8]) {
    let (sr, en) = MONTHS[m as usize - 1];
    let mut head = tr(sr, en);
    head.push(" ");
    let mut d = [0u8; 20];
    head.push(crate::bridges::num(y as u64, &mut d));
    out[0] = head;
    out[1] = tr("Ned  Po Ut Sr Če Pe Su Ne", "Wk   Mo Tu We Th Fr Sa Su");
    let first = days(y, m, 1);
    let sl = slava();
    let mut row = 2;
    let mut line = crate::Txt::new();
    let mut z = first - weekday(first);
    while z < first + month_len(y, m) && row < 8 {
        let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:2}  ", iso_week(z)));
        for k in 0..7 {
            let day = z + k;
            let (_, dm, dd) = civil(day);
            if day < first || day >= first + month_len(y, m) {
                line.push("   ");
            } else if day == today {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:2}<", dd));
            } else if sl.is_some_and(|(sm, sd, _)| sm == dm && sd == dd) {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:2}S", dd));
            } else if holiday_on(day, hs).is_some() {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:2}*", dd));
            } else {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:2} ", dd));
            }
        }
        out[row] = core::mem::replace(&mut line, crate::Txt::new());
        row += 1;
        z += 7;
    }
}

/// CAL [yyyy|yyyy-mm] | CAL SLAVA <dd.mm> <name> (step 1348, first part):
/// a small month with week numbers, the holidays and the slava, or a
/// whole year three months to a row; a click on the Bar's clock opens it.
/// Inspired by: Cally (Sente, Haiku, 2026), the Windows 95 taskbar
/// calendar (1995), `cal` (Unix V1, 1971).
pub fn cal(arg: &str) {
    let a = arg.trim();
    let (w, rest) = a.split_once(' ').map_or((a, ""), |(x, y)| (x, y.trim()));
    if w.eq_ignore_ascii_case("slava") {
        if !rest.is_empty() {
            let mut line = crate::Txt::new();
            line.push("save slava ");
            line.push(rest);
            crate::setenv(line.as_str());
        }
        match slava() {
            Some((m, d, name)) => println!("{} {}.{}. {}", tr("Slava:", "Slava:"), d, m, name),
            None => println!(
                "CAL SLAVA <dd.mm> <{}> ({})",
                tr("ime", "name"),
                tr("npr. 19.12 Sveti Nikola", "e.g. 19.12 Sveti Nikola")
            ),
        }
        return;
    }
    let (ty, tm, td, _, _, _) = from_unix(neo_rt::clock());
    let today = days(ty as i64, tm as i64, td as i64);
    let (mut y, mut m, mut year) = (ty as i64, tm as i64, false);
    if let Some((yy, mm)) = a.split_once('-') {
        if let (Ok(yy), Ok(mm)) = (yy.parse::<i64>(), mm.parse::<i64>()) {
            (y, m) = (yy, mm);
        }
    } else if let Ok(yy) = a.parse::<i64>() {
        (y, year) = (yy, true);
    }
    if !(1900..=2099).contains(&y) || !(1..=12).contains(&m) {
        println!("CAL [{}|{}-{}]", tr("gggg", "yyyy"), tr("gggg", "yyyy"), "mm");
        return;
    }
    let mut hs = [(0, "", "", false); 16];
    let n = holidays(y, &mut hs);
    let hs = &hs[..n];
    let months: &[i64] = if year { &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] } else { core::slice::from_ref(&m) };
    for row in months.chunks(3) {
        let mut cols: [[crate::Txt; 8]; 3] = core::array::from_fn(|_| core::array::from_fn(|_| crate::Txt::new()));
        for (i, &mm) in row.iter().enumerate() {
            small_month(y, mm, today, hs, &mut cols[i]);
        }
        for r in 0..8 {
            if row.iter().enumerate().all(|(i, _)| cols[i][r].as_str().is_empty()) {
                continue;
            }
            let mut line = crate::Txt::new();
            for (i, _) in row.iter().enumerate() {
                let _ = core::fmt::Write::write_fmt(&mut line, format_args!("{:<29}", cols[i][r].as_str()));
            }
            println!("{}", line.as_str().trim_end());
        }
        println!();
    }
    if !year {
        for h in hs.iter().filter(|h| civil(h.0).1 == m) {
            println!("  * {}. {}", civil(h.0).2, name((h.1, h.2, h.3)).as_str());
        }
        if let Some((_, sd, sname)) = slava().filter(|s| s.0 == m) {
            println!("  S {}. {} {}", sd, tr("slava", "slava"), sname);
        }
    }
    println!("{}", tr("< danas, * praznik, S slava", "< today, * holiday, S slava"));
    println!(
        "{}",
        tr(
            "CAL gggg cela godina, CAL SLAVA <dd.mm> <ime> tvoja slava; KALENDAR za dan, nedelju i zum.",
            "CAL yyyy the whole year, CAL SLAVA <dd.mm> <name> your slava; CALENDAR for a day, a week and the zoom."
        )
    );
}
