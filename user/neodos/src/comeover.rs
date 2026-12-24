//! COMEOVER WINDOWS (SR `PRELAZAK WINDOWS`, step 1353, first part): moving
//! house from a Windows disk.
//!
//! - Finds the Windows disk (DH1:, or a USB stick), and the person's
//!   folder under `Users/` (Public, Default and All Users left out).
//! - Copies Documents, Pictures, Music, Videos and Desktop into
//!   `DH0:work/windows/<folder>/`. It copies, never moves: Windows keeps
//!   everything. A file already there is left alone, so a second run only
//!   brings what is new.
//! - Old `.txt` and `.srt` files in CP1250, CP1251 or YUSCII become UTF-8
//!   (CHARSETCONVERT), so č, ć, š, ž and Cyrillic show right.
//! - Chrome and Edge bookmarks go into BOOKMARKS (BOOKMARKS IMPORT).
//! - At the end: a report (`DH0:work/windows/comeover.txt`) and the INSTEAD
//!   tip for the Windows programs.
//!
//! End user: `COMEOVER WINDOWS` and it is done. Power user: `PRETEND` shows
//! the plan and changes nothing, `USER <name>` picks a folder, `FROM <volume>`
//! picks the disk.
//!
//! Inspired by: Windows Easy Transfer (Microsoft, 2007), Apple Migration
//! Assistant (macOS, 2003), Zorin OS's Windows app support notes (2020s).

use crate::{tr, Shell};
use neo_locale::charset::{self, Charset};
use neo_rt::println;

/// The folders brought over, with their Serbian names for the report.
const FOLDERS: [(&str, &str); 5] = [
    ("Documents", "Dokumenti"),
    ("Pictures", "Slike"),
    ("Music", "Muzika"),
    ("Videos", "Video"),
    ("Desktop", "Radna površina"),
];

/// Not people: the folders every Windows has under `Users/`.
const NOT_PEOPLE: [&str; 5] = ["Public", "Default", "Default User", "All Users", "defaultuser0"];

/// Windows' own small files that mean nothing here.
const SKIP_FILES: [&str; 3] = ["desktop.ini", "Thumbs.db", "ntuser.ini"];

/// Where the browsers keep their bookmarks, under the person's folder.
const BROWSERS: [(&str, &str); 3] = [
    ("Chrome", "AppData/Local/Google/Chrome/User Data/Default/Bookmarks"),
    ("Edge", "AppData/Local/Microsoft/Edge/User Data/Default/Bookmarks"),
    ("Brave", "AppData/Local/BraveSoftware/Brave-Browser/User Data/Default/Bookmarks"),
];

const DEST: &str = "DH0:work/windows";
/// How deep inside one folder the copy goes.
const DEPTH: usize = 6;

const LIST_LEN: usize = 64 * 1024;
const QUEUE_LEN: usize = 32 * 1024;
static mut LIST: [u8; LIST_LEN] = [0; LIST_LEN];
static mut QUEUE: [u8; QUEUE_LEN] = [0; QUEUE_LEN];

/// HW 47: the names in one directory of a mounted volume, in LIST.
fn list_under(vol: &str, dir: &str) -> Option<&'static str> {
    // Safe: LIST is only used here, and a listing is read before the next.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(LIST) };
    let ask = vol.len() + 1 + dir.len();
    if ask + 1 > buf.len() {
        return None;
    }
    buf[..vol.len()].copy_from_slice(vol.as_bytes());
    buf[vol.len()] = b' ';
    buf[vol.len() + 1..ask].copy_from_slice(dir.as_bytes());
    buf[ask] = 0;
    let n = neo_rt::hardware(crate::KEYBOARD, neo_rt::HW_LIST_UNDER, buf).ok()?.min(buf.len());
    let text = core::str::from_utf8(&buf[..n]).ok()?;
    (!text.starts_with("error")).then_some(text)
}

struct Text<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Text<N> {
    fn new() -> Self {
        Text { b: [0; N], n: 0 }
    }
    fn add(&mut self, s: &str) -> &mut Self {
        let k = s.len().min(N - self.n);
        self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]);
        self.n += k;
        self
    }
    fn num(&mut self, v: usize) -> &mut Self {
        let mut d = [0u8; 20];
        let mut i = d.len();
        let mut v = v;
        loop {
            i -= 1;
            d[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.add(core::str::from_utf8(&d[i..]).unwrap_or("0"))
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
}

#[derive(Default, Clone, Copy)]
struct Count {
    files: usize,
    copied: usize,
    kept: usize,
    failed: usize,
    converted: usize,
}

fn is_text(name: &str) -> bool {
    let l = name.len();
    l > 4 && (name[l - 4..].eq_ignore_ascii_case(".txt") || name[l - 4..].eq_ignore_ascii_case(".srt"))
}

pub fn comeover(shell: &Shell, arg: &str) {
    let mut words = arg.split_whitespace();
    let what = words.next().unwrap_or("");
    if !what.eq_ignore_ascii_case("windows") {
        println!("COMEOVER WINDOWS [PRETEND] [USER <{}>] [FROM DH1|USB0|USB1]", tr("ime", "name"));
        println!(
            "{}",
            tr(
                "  Prenosi Dokumente, Slike, Muziku, Video i Radnu površinu sa Windows diska u DH0:work/windows/ (kopira, ne briše).",
                "  Brings Documents, Pictures, Music, Videos and Desktop from a Windows disk into DH0:work/windows/ (copies, takes nothing away)."
            )
        );
        return;
    }
    let mut pretend = false;
    let mut user: Option<&str> = None;
    let mut from: Option<&str> = None;
    while let Some(w) = words.next() {
        if w.eq_ignore_ascii_case("pretend") || w.eq_ignore_ascii_case("proba") {
            pretend = true;
        } else if w.eq_ignore_ascii_case("user") || w.eq_ignore_ascii_case("korisnik") {
            user = words.next();
        } else if w.eq_ignore_ascii_case("from") || w.eq_ignore_ascii_case("sa") {
            from = words.next().map(|v| v.trim_end_matches(':'));
        }
    }
    // The disk: the one named, else the first with a Users/ folder.
    let vols: &[&str] = &["DH1", "USB0", "USB1"];
    let vol = match from {
        Some(v) => list_under(v, "Users/").map(|_| v),
        None => vols.iter().copied().find(|v| list_under(v, "Users/").is_some()),
    };
    let Some(vol) = vol else {
        println!(
            "{}",
            tr(
                "Nema Windows diska sa fasciklom Users/. Probaj MOUNT, pa COMEOVER WINDOWS FROM <disk>.",
                "No Windows disk with a Users/ folder. Try MOUNT, then COMEOVER WINDOWS FROM <disk>."
            )
        );
        return;
    };
    // The people: every folder under Users/ but Windows' own.
    let mut people: Text<1024> = Text::new();
    let mut many = 0;
    for line in list_under(vol, "Users/").unwrap_or("").lines() {
        let Some(name) = line.strip_suffix('/') else { continue };
        if NOT_PEOPLE.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            continue;
        }
        if many > 0 {
            people.add("\n");
        }
        people.add(name);
        many += 1;
    }
    let chosen: Text<128> = {
        let mut t = Text::new();
        match user {
            Some(u) => match people.as_str().lines().find(|p| p.eq_ignore_ascii_case(u)) {
                Some(p) => {
                    t.add(p);
                }
                None => {
                    println!("{}: {} {}:Users/", u, tr("nema te fascikle na", "no such folder on"), vol);
                    return;
                }
            },
            None if many == 1 => {
                t.add(people.as_str());
            }
            None => {
                println!(
                    "{} {}:Users/:",
                    tr("Ima više korisnika na", "There is more than one person on"),
                    vol
                );
                for p in people.as_str().lines() {
                    println!("  {}", p);
                }
                if many > 0 {
                    println!("COMEOVER WINDOWS USER <{}>", tr("ime", "name"));
                } else {
                    println!("{}", tr("Nema nijednog korisnika.", "Nobody there."));
                }
                return;
            }
        }
        t
    };
    let who = chosen.as_str();
    println!(
        "{} {}:Users/{}/ -> {}/{}",
        tr("Prelazak sa Windowsa:", "Coming over from Windows:"),
        vol,
        who,
        DEST,
        if pretend { tr(" (PROBA, ništa se ne menja)", " (PRETEND, nothing changes)") } else { tr("", "") }
    );
    let mut total = Count::default();
    let mut report: Text<2048> = Text::new();
    report.add("COMEOVER WINDOWS ").add(vol).add(":Users/").add(who).add("/\n");
    for (folder, sr) in FOLDERS {
        let c = bring(shell, vol, who, folder, pretend);
        let shown = tr(sr, folder);
        if pretend {
            println!("  {:<16} {} {}", shown.as_str(), c.files, tr("fajlova", "files"));
        } else {
            println!(
                "  {:<16} {} {}, {} {}, {} {}",
                shown.as_str(),
                c.copied,
                tr("kopirano", "copied"),
                c.kept,
                tr("već tu", "already there"),
                c.failed,
                tr("nije uspelo", "failed")
            );
        }
        report.add(folder).add(": ").num(c.files).add(" files, ").num(c.copied).add(" copied, ");
        report.num(c.kept).add(" already there, ").num(c.failed).add(" failed\n");
        total.files += c.files;
        total.copied += c.copied;
        total.kept += c.kept;
        total.failed += c.failed;
        total.converted += c.converted;
    }
    // Bookmarks from the browsers that left them.
    for (name, path) in BROWSERS {
        let mut full: Text<192> = Text::new();
        full.add(vol).add(":Users/").add(who).add("/").add(path);
        let Some(f) = shell.open(full.as_str()) else { continue };
        crate::close_after(f, ());
        println!("  {} {}", tr("Obeleživači iz", "Bookmarks from"), name);
        report.add("Bookmarks: ").add(name).add("\n");
        if !pretend {
            let mut a: Text<220> = Text::new();
            a.add("import ").add(full.as_str());
            crate::modes::bookmarks(shell, a.as_str());
        }
    }
    if pretend {
        println!(
            "{} {} {}. {} COMEOVER WINDOWS{}{}",
            tr("Ukupno", "In all"),
            total.files,
            tr("fajlova", "files"),
            tr("Da ih preneseš:", "To bring them:"),
            if user.is_some() { " USER " } else { "" },
            if user.is_some() { who } else { "" }
        );
        return;
    }
    report.add("UTF-8 from old code pages: ").num(total.converted).add("\n");
    let mut rp: Text<64> = Text::new();
    rp.add(DEST).add("/comeover.txt");
    let _ = shell.put_quiet(rp.as_str(), report.as_str().as_bytes());
    println!(
        "{} {} {}, {} {}, {} {} UTF-8. {} {}",
        tr("Gotovo:", "Done:"),
        total.copied,
        tr("kopirano", "copied"),
        total.kept,
        tr("već tu", "already there"),
        total.converted,
        tr("pretvoreno u", "turned into"),
        tr("Izveštaj:", "Report:"),
        rp.as_str()
    );
    println!(
        "{}",
        tr(
            "Windows je ostao kakav je bio. Neo program umesto Windows programa: UMESTO <program> (npr. UMESTO word).",
            "Windows is as it was. The Neo program for a Windows one: INSTEAD <program> (say INSTEAD word)."
        )
    );
}

/// One folder, breadth first through a queue of directories (relative to
/// the folder) kept in QUEUE.
fn bring(shell: &Shell, vol: &str, who: &str, folder: &str, pretend: bool) -> Count {
    let mut c = Count::default();
    // Safe: QUEUE is only used here, one folder at a time.
    let q = unsafe { &mut *core::ptr::addr_of_mut!(QUEUE) };
    let mut end = 0;
    let mut at = 0;
    // The empty name (the folder itself) starts the queue.
    q[0] = b'\n';
    end += 1;
    while at < end {
        let line_end = q[at..end].iter().position(|&b| b == b'\n').map_or(end, |p| at + p);
        let mut rel: Text<256> = Text::new();
        rel.add(core::str::from_utf8(&q[at..line_end]).unwrap_or(""));
        at = line_end + 1;
        let depth = rel.as_str().matches('/').count();
        let mut dir: Text<320> = Text::new();
        dir.add("Users/").add(who).add("/").add(folder).add("/").add(rel.as_str());
        let Some(names) = list_under(vol, dir.as_str()) else { continue };
        for name in names.lines() {
            if let Some(sub) = name.strip_suffix('/') {
                // Windows' links to Music and Pictures inside Documents
                // ("My Music") are junctions; NTFS shows them as folders.
                if depth < DEPTH && !sub.starts_with("My ") && end + rel.n + name.len() + 1 < q.len() {
                    q[end..end + rel.n].copy_from_slice(rel.as_str().as_bytes());
                    end += rel.n;
                    q[end..end + name.len()].copy_from_slice(name.as_bytes());
                    end += name.len();
                    q[end] = b'\n';
                    end += 1;
                }
                continue;
            }
            if SKIP_FILES.iter().any(|s| s.eq_ignore_ascii_case(name)) || name.ends_with(".lnk") {
                continue;
            }
            c.files += 1;
            if pretend {
                continue;
            }
            let mut src: Text<400> = Text::new();
            src.add(vol).add(":").add(dir.as_str()).add(name);
            let mut dst: Text<400> = Text::new();
            dst.add(DEST).add("/").add(folder).add("/").add(rel.as_str()).add(name);
            if let Some(f) = shell.open(dst.as_str()) {
                crate::close_after(f, ());
                c.kept += 1;
                continue;
            }
            if !shell.copy_quiet(src.as_str(), dst.as_str(), true) {
                c.failed += 1;
                continue;
            }
            c.copied += 1;
            if is_text(name) && to_utf8(shell, dst.as_str()) {
                c.converted += 1;
            }
        }
    }
    c
}

const TEXT_LEN: usize = 16 * 1024;
static mut TEXT_IN: [u8; TEXT_LEN] = [0; TEXT_LEN];
static mut TEXT_OUT: [u8; 3 * TEXT_LEN] = [0; 3 * TEXT_LEN];

/// A text file in an old code page (CP1250, CP1251, YUSCII...) is written
/// again as UTF-8, in place; plain ASCII and UTF-8 stay as they are.
fn to_utf8(shell: &Shell, file: &str) -> bool {
    // Safe: these two buffers are used only here.
    let (inb, out) = unsafe { (&mut *core::ptr::addr_of_mut!(TEXT_IN), &mut *core::ptr::addr_of_mut!(TEXT_OUT)) };
    let Some(n) = shell.read_all(file, inb) else { return false };
    if n == inb.len() {
        // Too long to be sure it was read whole: left as it came.
        return false;
    }
    let Some(from) = charset::guess(&inb[..n]).filter(|c| *c != Charset::Utf8) else { return false };
    let d = charset::convert(from, Charset::Utf8, &inb[..n], out);
    d.written > 0 && !d.cut && shell.put_quiet(file, &out[..d.written])
}
