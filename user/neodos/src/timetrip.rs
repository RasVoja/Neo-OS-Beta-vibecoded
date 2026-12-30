//! Time Traveller, first slices (steps 361 and 362): `BACKUP` and
//! `RESTORE`.
//!
//! `BACKUP <volume:>` puts everything that is yours on DH0: (the settings
//! in `ENVARC:` and their versions, your scripts in `S:`, your documents
//! and files; never `TEMP:`, the warm-restart copy or other backups) into
//! one file, `neo-YYYYMMDD-HHMM.timetrip`. It is a plain tar archive (any
//! system opens it) that starts with `manifest.txt`: the date, the files,
//! their sizes and CRC-32 checksums, so a damaged copy is found before it
//! is used. A USB stick is the usual place (`BACKUP USB0:`).
//!
//! `RESTORE <file>` only shows what would happen: the date of the backup,
//! and every file as *new*, *changed* or *same*. `RESTORE <file> DO
//! <date>` (the date typed is the second yes) first writes a **return
//! ticket**, `DH0:return.timetrip`, with today's copies of every file it
//! will change, then writes the files back and loads the settings again.
//! `RESTORE DH0:return.timetrip DO <its date>` undoes the restore.
//!
//! Compression (zstd), splitting under 4 GB, PAR2 and a picture of the
//! desk are the rest of steps 361 to 365 (docs/BACKUP.md).
//!
//! Inspired by: Time Machine (macOS 10.5, 2007), Amiga Backup (AmigaOS
//! 3.2, 2020s), BackUp by Onyxsoft (AmigaOS 2.04, 1990s), and tar (Unix
//! V7, 1979).

use crate::{close_after, from_unix, tr, Shell, BIG_BUF, BIG_LEN, DH0, VOLUMES};
use neo_rt::println;

const MANIFEST: &str = "manifest.txt";
const SUFFIX: &str = ".timetrip";
/// Kept out of every backup: temporary files, the warm-restart copy, and
/// programs (they come with the system).
const SKIP: [&str; 3] = ["t/", "radkeep/", "bin/"];
/// The return ticket's name on DH0:.
pub const TICKET: &str = "return.timetrip";
const TICKET_LEN: usize = 1 << 20;
static mut TICKET_BUF: [u8; TICKET_LEN + 512] = [0; TICKET_LEN + 512];
/// Most files in one backup.
const MAX_FILES: usize = 256;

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

fn octal(field: &mut [u8], v: u64) {
    let n = field.len() - 1;
    let mut v = v;
    for i in (0..n).rev() {
        field[i] = b'0' + (v & 7) as u8;
        v >>= 3;
    }
    field[n] = 0;
}

fn parse_octal(field: &[u8]) -> u64 {
    field
        .iter()
        .take_while(|&&b| (b'0'..=b'7').contains(&b) || b == b' ')
        .filter(|&&b| b != b' ')
        .fold(0, |a, &b| a * 8 + (b - b'0') as u64)
}

/// A tar (ustar) header for `name` of `size` bytes.
fn header(h: &mut [u8], name: &str, size: usize, mtime: u64) {
    h[..512].fill(0);
    let n = name.len().min(99);
    h[..n].copy_from_slice(&name.as_bytes()[..n]);
    octal(&mut h[100..108], 0o644);
    octal(&mut h[108..116], 0);
    octal(&mut h[116..124], 0);
    octal(&mut h[124..136], size as u64);
    octal(&mut h[136..148], mtime);
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].fill(b' ');
    let sum: u32 = h[..512].iter().map(|&b| b as u32).sum();
    octal(&mut h[148..155], sum as u64);
    h[155] = b' ';
}

/// The files that are yours on DH0:, by their index in its listing.
fn yours(name: &str) -> bool {
    !name.is_empty() && !name.ends_with('/') && !SKIP.iter().any(|s| name.starts_with(s)) && !name.ends_with(SUFFIX)
}

/// Reads file `name` of `dir` into `buf`; its length, or None.
fn read_into(dir: neo_rt::Handle, name: &str, buf: &mut [u8]) -> Option<usize> {
    let f = neo_rt::open(dir, name).ok()?;
    let size = neo_rt::file_size(f).unwrap_or(0) as usize;
    if size > buf.len() {
        close_after(f, ());
        return None;
    }
    let mut got = 0;
    while got < size {
        match neo_rt::read(f, &mut buf[got..size], got as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => got += k,
        }
    }
    close_after(f, ());
    Some(got)
}

/// Writes `data` as `name` on `dir`, with `scratch` for the name in front.
fn write_file(dir: neo_rt::Handle, name: &str, data: &[u8], scratch: &mut [u8]) -> bool {
    if name.len() + data.len() > scratch.len() {
        return false;
    }
    scratch[..name.len()].copy_from_slice(name.as_bytes());
    scratch[name.len()..name.len() + data.len()].copy_from_slice(data);
    neo_rt::put(dir, &scratch[..name.len() + data.len()], name.len()).is_ok()
}

fn stamp(t: u64) -> neo_rt::lang::Txt {
    let (y, mo, d, h, mi, _) = from_unix(t);
    let mut s = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut s, format_args!("{:04}-{:02}-{:02} {:02}:{:02} UTC", y, mo, d, h, mi));
    s
}

/// `BACKUP <volume:>` (step 361).
pub fn backup(shell: &Shell, arg: &str) {
    let target = arg.trim();
    if target.is_empty() {
        println!(
            "{}",
            tr(
                "BACKUP <disk:> (na primer BACKUP USB0:): sve tvoje sa DH0: u jedan .timetrip fajl.",
                "BACKUP <volume:> (for example BACKUP USB0:): everything of yours on DH0: in one .timetrip file."
            )
        );
        return;
    }
    let disk = VOLUMES[DH0].1;
    let now = neo_rt::clock();
    let (y, mo, d, h, mi, _) = from_unix(now);
    let mut name = neo_rt::lang::Txt::new();
    let vol = if target.ends_with(':') { target } else { "" };
    let _ = core::fmt::Write::write_fmt(
        &mut name,
        format_args!(
            "{}{}neo-{:04}{:02}{:02}-{:02}{:02}{}",
            vol,
            if vol.is_empty() { target } else { "" },
            y,
            mo,
            d,
            h,
            mi,
            SUFFIX
        ),
    );
    let Some((v, path)) = shell.resolve(name.as_str()) else {
        println!("{}: {}", target, tr("nema takvog diska", "no such volume"));
        return;
    };
    // Safe: the one big buffer of this program (COPY uses it too, never at
    // the same time): the path, then the archive.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BIG_BUF) };
    let at0 = path.len();
    buf[..at0].copy_from_slice(path.as_bytes());
    // The files first (after room for the manifest), the manifest last.
    let mut list = neo_rt::lang::Txt::new();
    let mut files: [(u32, u32); MAX_FILES] = [(0, 0); MAX_FILES];
    let mut count = 0;
    let man_room = 512 + 8192;
    let mut at = at0 + man_room;
    let mut entry = [0u8; 100];
    let mut index = 0;
    let mut total = 0usize;
    while let Ok(n) = neo_rt::list(disk, index, &mut entry) {
        index += 1;
        let Ok(fname) = core::str::from_utf8(&entry[..n.min(100)]) else { continue };
        if !yours(fname) || count == MAX_FILES {
            continue;
        }
        if at + 512 > BIG_LEN {
            println!(
                "{}",
                tr(
                    "Rezervna kopija je prevelika (4 MiB najviše za sada).",
                    "The backup is too large (4 MiB at most for now)."
                )
            );
            return;
        }
        let (hdr, rest) = buf[at..].split_at_mut(512);
        let Some(size) = read_into(disk, fname, &mut rest[..BIG_LEN - at - 512]) else {
            println!("{}: {}", fname, tr("ne može da se pročita, preskočeno", "cannot be read, left out"));
            continue;
        };
        let crc = crc32(&rest[..size]);
        let t = neo_rt::file_time(disk, fname).unwrap_or(now);
        header(hdr, fname, size, t);
        at += 512 + size.div_ceil(512) * 512;
        files[count] = (size as u32, crc);
        count += 1;
        total += size;
        let _ = core::fmt::Write::write_fmt(&mut list, format_args!("file {} {:08x} {}\n", size, crc, fname));
    }
    // The manifest goes in front (its room was kept).
    let mut man = [0u8; 8192];
    let mut m = 0;
    let head = {
        let mut t = neo_rt::lang::Txt::new();
        let _ = core::fmt::Write::write_fmt(
            &mut t,
            format_args!(
                "NBPOS Time Traveller 1\ndate {}\nwhen {}\nfiles {}\nbytes {}\n",
                now,
                stamp(now).as_str(),
                count,
                total
            ),
        );
        t
    };
    for part in [head.as_str(), list.as_str()] {
        let k = part.len().min(man.len() - m);
        man[m..m + k].copy_from_slice(&part.as_bytes()[..k]);
        m += k;
    }
    // Txt is short: when the list did not fit, say so in the manifest.
    let man_len = m;
    let pad = man_room - 512 - man_len.div_ceil(512) * 512;
    // Shift nothing: the manifest's padding is one more empty file.
    header(&mut buf[at0..at0 + 512], MANIFEST, man_len, now);
    buf[at0 + 512..at0 + 512 + man_len].copy_from_slice(&man[..man_len]);
    buf[at0 + 512 + man_len..at0 + 512 + man_len.div_ceil(512) * 512].fill(0);
    if pad > 0 {
        let p = at0 + 512 + man_len.div_ceil(512) * 512;
        header(&mut buf[p..p + 512], ".pad", pad - 512, now);
        buf[p + 512..p + pad].fill(0);
    }
    // Two empty blocks end a tar archive.
    if at + 1024 > BIG_LEN {
        println!("{}", tr("Rezervna kopija je prevelika.", "The backup is too large."));
        return;
    }
    buf[at..at + 1024].fill(0);
    at += 1024;
    let _ = files;
    match neo_rt::put(VOLUMES[v].1, &buf[..at], at0) {
        // Step 365: the car drives forward across the desk.
        Ok(_) => {
            neo_rt::tell_desk(neo_rt::TIMETRIP_SHOW, 1, 0);
            crate::access::caption("Zvuk: motor automobila", "Sound: a car's engine");
            println!(
                "{} {}:{} ({} {}, {} KiB). {} RESTORE {}:{}",
                tr("Rezervna kopija:", "Backup:"),
                VOLUMES[v].0,
                path,
                count,
                tr("fajlova", "files"),
                (at - at0) / 1024,
                tr("Pregled:", "To look at it:"),
                VOLUMES[v].0,
                path
            );
        }
        Err(_) => println!("{} {}:", tr("Ne mogu da pišem na", "Cannot write to"), VOLUMES[v].0),
    }
}

/// One file in an archive: (name, data start, size).
fn entries(tar: &[u8], mut f: impl FnMut(&str, usize, usize) -> bool) {
    let mut at = 0;
    while at + 512 <= tar.len() {
        let h = &tar[at..at + 512];
        if h[0] == 0 {
            break;
        }
        let end = h[..100].iter().position(|&b| b == 0).unwrap_or(100);
        let name = core::str::from_utf8(&h[..end]).unwrap_or("");
        let size = parse_octal(&h[124..136]) as usize;
        if at + 512 + size > tar.len() {
            break;
        }
        if !f(name, at + 512, size) {
            break;
        }
        at += 512 + size.div_ceil(512) * 512;
    }
}

/// `RESTORE <file> [DO <date>]` (step 362).
pub fn restore(shell: &Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let Some(file) = w.next() else {
        println!(
            "{}",
            tr(
                "RESTORE <fajl.timetrip> pokazuje šta bi se promenilo; RESTORE <fajl> DO <datum> vraća.",
                "RESTORE <file.timetrip> shows what would change; RESTORE <file> DO <date> brings it back."
            )
        );
        return;
    };
    // ONLY <file|prefix*> and PROGRAM <name> (step 363): a single file or
    // one program's settings and files instead of everything.
    let mut doit = false;
    let mut typed = None;
    let mut only: Option<(&str, bool)> = None;
    while let Some(x) = w.next() {
        let is = |a: &str, b: &str| x.eq_ignore_ascii_case(a) || x.eq_ignore_ascii_case(b);
        if is("do", "uradi") {
            doit = true;
            typed = w.next();
        } else if is("only", "samo") {
            only = w.next().map(|p| (p, false));
        } else if is("program", "program") {
            only = w.next().map(|p| (p, true));
        }
    }
    let picked = |name: &str| -> bool {
        match only {
            None => true,
            Some((p, false)) => match p.strip_suffix('*') {
                Some(pre) => name.len() >= pre.len() && name[..pre.len()].eq_ignore_ascii_case(pre),
                None => name.eq_ignore_ascii_case(p),
            },
            // A program's settings (envarc/<name>...) and its folder (<name>/...).
            Some((p, true)) => {
                let starts =
                    |pre: &str, rest: &str| rest.len() >= pre.len() && rest[..pre.len()].eq_ignore_ascii_case(pre);
                name.strip_prefix("envarc/").is_some_and(|r| starts(p, r))
                    || (starts(p, name) && name.as_bytes().get(p.len()) == Some(&b'/'))
            }
        }
    };
    if let Some((p, prog)) = only {
        println!("{} {}", if prog { tr("Samo program:", "Only the program:") } else { tr("Samo:", "Only:") }, p);
    }
    // RESTORE <volume:> alone: the newest backup there (names sort by date).
    let mut newest = [0u8; 120];
    let file = match file.strip_suffix(':').and_then(|v| VOLUMES.iter().find(|x| x.0.eq_ignore_ascii_case(v))) {
        Some(&(vol, h)) => {
            let mut name = [0u8; 100];
            let mut best = [0u8; 100];
            let mut best_len = 0;
            let mut i = 0;
            while let Ok(n) = neo_rt::list(h, i, &mut name) {
                i += 1;
                let n = n.min(100);
                let ok = core::str::from_utf8(&name[..n]).is_ok_and(|s| s.starts_with("neo-") && s.ends_with(SUFFIX));
                if ok && name[..n] > best[..best_len] {
                    best[..n].copy_from_slice(&name[..n]);
                    best_len = n;
                }
            }
            if best_len == 0 {
                println!("{}: {}", vol, tr("nema rezervne kopije (BACKUP)", "no backup there (BACKUP)"));
                return;
            }
            newest[..vol.len()].copy_from_slice(vol.as_bytes());
            newest[vol.len()] = b':';
            newest[vol.len() + 1..vol.len() + 1 + best_len].copy_from_slice(&best[..best_len]);
            core::str::from_utf8(&newest[..vol.len() + 1 + best_len]).unwrap_or(file)
        }
        None => file,
    };
    let Some(f) = shell.open(file) else {
        println!("{}: {}", file, tr("nema takvog fajla", "no such file"));
        return;
    };
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(BIG_BUF) };
    let size = neo_rt::file_size(f).unwrap_or(0) as usize;
    if size > BIG_LEN {
        close_after(f, ());
        println!("{}", tr("Fajl je prevelik za RESTORE.", "The file is too large for RESTORE."));
        return;
    }
    let mut got = 0;
    while got < size {
        match neo_rt::read(f, &mut buf[got..size], got as u64) {
            Ok(0) | Err(_) => break,
            Ok(k) => got += k,
        }
    }
    close_after(f, ());
    let tar = &mut buf[..got];
    // The manifest first: the date and every file's checksum.
    let mut date = 0u64;
    let mut man: (usize, usize) = (0, 0);
    entries(tar, |name, at, size| {
        if name == MANIFEST {
            man = (at, size);
        }
        false
    });
    let manifest = core::str::from_utf8(&tar[man.0..man.0 + man.1]).unwrap_or("");
    if !manifest.starts_with("NBPOS Time Traveller") {
        println!("{}: {}", file, tr("nije Time Traveller fajl", "not a Time Traveller file"));
        return;
    }
    for l in manifest.lines() {
        if let Some(d) = l.strip_prefix("date ") {
            date = d.parse().unwrap_or(0);
        }
    }
    let crc_of = |name: &str| -> Option<u32> {
        manifest.lines().find_map(|l| {
            let mut p = l.splitn(4, ' ');
            (p.next()? == "file").then_some(())?;
            let _size = p.next()?;
            let crc = u32::from_str_radix(p.next()?, 16).ok()?;
            (p.next()? == name).then_some(crc)
        })
    };
    let (y, mo, d, _, _, _) = from_unix(date);
    let mut day = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(&mut day, format_args!("{:04}-{:02}-{:02}", y, mo, d));
    println!("{} {}", tr("Rezervna kopija od", "Backup of"), stamp(date).as_str());
    // Compare with DH0: today; check every checksum.
    let disk = VOLUMES[DH0].1;
    let ticket = unsafe { &mut *core::ptr::addr_of_mut!(TICKET_BUF) };
    let mut scratch = [0u8; 4096];
    let (mut new, mut changed, mut same, mut bad) = (0, 0, 0, 0);
    entries(tar, |name, at, size| {
        if name == MANIFEST || name == ".pad" || !picked(name) {
            return true;
        }
        let data = &tar[at..at + size];
        if crc_of(name) != Some(crc32(data)) {
            println!("  {}  {}", tr("OŠTEĆEN", "DAMAGED"), name);
            bad += 1;
            return true;
        }
        let now = read_into(disk, name, &mut ticket[..TICKET_LEN]);
        let what = match now {
            None => {
                new += 1;
                tr("novi   ", "new    ")
            }
            Some(n) if &ticket[..n] == data => {
                same += 1;
                return true;
            }
            Some(_) => {
                changed += 1;
                tr("menja se", "changed")
            }
        };
        println!("  {}  {} ({} {})", what.as_str(), name, size, tr("bajtova", "bytes"));
        let _ = &mut scratch;
        true
    });
    println!(
        "{} {}, {} {}, {} {}{}",
        new,
        tr("novih", "new"),
        changed,
        tr("menja se", "changed"),
        same,
        tr("isto", "the same"),
        if bad > 0 {
            tr(", OŠTEĆENIH ima: RESTORE ništa ne vraća", ", some are DAMAGED: RESTORE brings nothing back")
        } else {
            neo_rt::lang::Txt::new()
        }
        .as_str()
    );
    if bad > 0 {
        return;
    }
    let mut part = neo_rt::lang::Txt::new();
    if let Some((p, prog)) = only {
        let _ =
            core::fmt::Write::write_fmt(&mut part, format_args!(" {} {}", if prog { "PROGRAM" } else { "ONLY" }, p));
    }
    if !doit {
        if new + changed > 0 {
            println!(
                "{} RESTORE {}{} DO {}",
                tr(
                    "Ništa nije zapisano. Da vratiš, otkucaj i datum kopije:",
                    "Nothing was written. To bring it back, type the backup's date too:"
                ),
                file,
                part.as_str(),
                day.as_str()
            );
        }
        return;
    }
    if typed != Some(day.as_str()) {
        println!(
            "{} RESTORE {}{} DO {}",
            tr("Datum ne odgovara. Otkucaj:", "The date does not match. Type:"),
            file,
            part.as_str(),
            day.as_str()
        );
        return;
    }
    if new + changed == 0 {
        println!(
            "{}",
            tr("Sve je već isto; ništa nije zapisano.", "Everything is the same already; nothing was written.")
        );
        return;
    }
    // Step 365: the machine travels back across the desk.
    neo_rt::tell_desk(neo_rt::TIMETRIP_SHOW, 2, 0);
    crate::access::caption("Zvuk: vremenska mašina zuji", "Sound: the time machine hums");
    // The return ticket: today's copies of every file that will change.
    let now = neo_rt::clock();
    let mut tat = TICKET.len();
    ticket[..tat].copy_from_slice(TICKET.as_bytes());
    let man_at = tat;
    tat += 512 + 8192;
    let mut tlist = neo_rt::lang::Txt::new();
    let mut tcount = 0;
    let mut ok = true;
    entries(tar, |name, at, size| {
        if name == MANIFEST || name == ".pad" || !picked(name) {
            return true;
        }
        if tat + 512 > TICKET_LEN {
            ok = false;
            return false;
        }
        let (hdr, rest) = ticket[tat..].split_at_mut(512);
        let Some(n) = read_into(disk, name, &mut rest[..TICKET_LEN - tat - 512]) else { return true };
        if rest[..n] == tar[at..at + size] {
            return true;
        }
        let crc = crc32(&rest[..n]);
        header(hdr, name, n, now);
        tat += 512 + n.div_ceil(512) * 512;
        tcount += 1;
        let _ = core::fmt::Write::write_fmt(&mut tlist, format_args!("file {} {:08x} {}\n", n, crc, name));
        true
    });
    if !ok || tat + 1024 > TICKET_LEN {
        println!(
            "{}",
            tr(
                "Povratna karta bi bila prevelika; ništa nije zapisano.",
                "The return ticket would be too large; nothing was written."
            )
        );
        return;
    }
    let mut head = neo_rt::lang::Txt::new();
    let _ = core::fmt::Write::write_fmt(
        &mut head,
        format_args!(
            "NBPOS Time Traveller 1\ndate {}\nwhen {}\nfiles {}\nreturn ticket\n",
            now,
            stamp(now).as_str(),
            tcount
        ),
    );
    let mut man = [0u8; 8192];
    let mut m = 0;
    for part in [head.as_str(), tlist.as_str()] {
        let k = part.len().min(man.len() - m);
        man[m..m + k].copy_from_slice(&part.as_bytes()[..k]);
        m += k;
    }
    header(&mut ticket[man_at..man_at + 512], MANIFEST, m, now);
    ticket[man_at + 512..man_at + 512 + m].copy_from_slice(&man[..m]);
    let p = man_at + 512 + m.div_ceil(512) * 512;
    ticket[man_at + 512 + m..p].fill(0);
    let pad = man_at + 512 + 8192 - p;
    if pad > 0 {
        header(&mut ticket[p..p + 512], ".pad", pad - 512, now);
        ticket[p + 512..p + pad].fill(0);
    }
    ticket[tat..tat + 1024].fill(0);
    tat += 1024;
    if neo_rt::put(disk, &ticket[..tat], TICKET.len()).is_err() {
        println!(
            "{}",
            tr(
                "Povratna karta nije zapisana; ništa nije vraćeno.",
                "The return ticket could not be written; nothing was brought back."
            )
        );
        return;
    }
    // Then the files themselves.
    let mut written = 0;
    let mut failed = 0;
    entries(tar, |name, at, size| {
        if name == MANIFEST || name == ".pad" || !picked(name) {
            return true;
        }
        let ok = if name.len() + size <= scratch.len() {
            write_file(disk, name, &tar[at..at + size], &mut scratch)
        } else {
            write_file(disk, name, &tar[at..at + size], &mut ticket[..])
        };
        if ok {
            written += 1;
        } else {
            failed += 1;
        }
        true
    });
    crate::load_envarc(true);
    println!(
        "{} {} {} {}. {} RESTORE DH0:{} DO {}",
        tr("Vraćeno:", "Brought back:"),
        written,
        tr("fajlova iz", "files from"),
        day.as_str(),
        tr("Povratna karta:", "Return ticket:"),
        TICKET,
        {
            let (y, mo, d, _, _, _) = from_unix(now);
            let mut t = neo_rt::lang::Txt::new();
            let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{:04}-{:02}-{:02}", y, mo, d));
            t
        }
        .as_str()
    );
    if failed > 0 {
        println!("{} {}", failed, tr("fajlova nije moglo da se zapiše.", "files could not be written."));
    }
}
