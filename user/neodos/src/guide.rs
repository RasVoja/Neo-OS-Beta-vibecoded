//! `WIZARD` (SR `VODIC`): Neo's guides on neo-guide.library (steps 852 to
//! 858, docs/WIZARDS.md).
//!
//! - **852** the engine: every guide has the same steps, Back (`<`) and
//!   Next (Enter), checked answers and live Serbian Latin, Cyrillic or
//!   English; *Tools › Guides…* in the menu bar and *Guide me* in Prefs.
//! - **853** three levels of one guide: *Guide me*, *Ask only what
//!   matters*, *Expert* (every question as one form), kept in
//!   `ENVARC:wizlevel`.
//! - **854** the plan in sentences before anything is done, and a dry run
//!   (`PRETEND`, the *Try* answer) that changes nothing.
//!
//! - **855** *Show as Neo DOS* (`SCRIPT`, and with every dry run) and
//!   answers in advance: `SAVE=<file>` keeps the answers, `ANSWERS=<file>`
//!   runs the same guide with no questions (a classroom of 30 PCs).
//!
//! - **856** the invisible wizard: what ENV: or neo-hw.library already
//!   know is not asked but shown greyed (*already known*); `ALL` asks it
//!   anyway.
//! - **857** `WIZARD RESUME` goes on with a stopped guide (its answers are
//!   kept on DH0:, so also after a restart) and `WIZARD UNDO` runs the
//!   last guide's way back.
//! - **858** `WIZARD MAKE FROM=<script|HISTORY> AS=<name>`: a guide from
//!   what was done.
//!
//! Guides come built in (language, look, sound, the Installer's first
//! screens) and as `.guide` files in `DH0:guides/`.
//!
//! Inspired by: the Amiga Installer (Commodore, AmigaOS 2.1, 1992), the
//! Windows 95 wizards (Microsoft, 1995), wizard.library (HAAGE & PARTNER,
//! Amiga, 1996).

use crate::{command, dos_lang, read_line, setenv, tr, var_text, History, Keyboard, Shell, LINE_MAX};
use neo_guide::{Answers, Ask, Decision, Level, Line, Tongue};
use neo_rt::{print, println};

/// The guides Neo brings: (name, Serbian alias, text).
const BUILT_IN: [(&str, &str, &str); 6] = [
    (
        "language",
        "jezik",
        "GUIDE language
TITLE Jezik i tastatura | Language and keyboard
ASK lang | Jezik sistema | The system's language | sr,cyr,en | sr | matters known=lang
ASK kbd | Raspored tastature | Keyboard layout | sr,cyr,us | sr | known=kbd
PLAN Jezik sistema biće {lang}, tastatura {kbd}. | The system's language will be {lang}, the keyboard {kbd}.
DO SETENV SAVE lang {lang}
DO SETENV SAVE kbd {kbd}
UNDO SETENV SAVE lang {was:lang}
UNDO SETENV SAVE kbd {was:kbd}
",
    ),
    (
        "look",
        "izgled",
        "GUIDE look
TITLE Izgled radnog stola | The desk's look
ASK look | Izgled | Look | silver,ice,ice8,roots,office,mate,srbija,contrast | silver | matters known=look
ASK effects | Efekti | Effects | off,calm,full | calm
ASK goodbye | Ekrani za rastanak pri gašenju | Goodbye screens on shutting down | on,off | on
PLAN Izgled biće {look}, efekti {effects}, ekrani za rastanak {goodbye}. | The look will be {look}, effects {effects}, goodbye screens {goodbye}.
DO SETENV SAVE look {look}
DO EFFECTS {effects}
DO GOODBYE {goodbye}
UNDO SETENV SAVE look {was:look}
",
    ),
    (
        "sound",
        "zvuk",
        "GUIDE sound
TITLE Zvuk | Sound
ASK card | Zvučna karta | Sound card | | | hw=sound
ASK profile | Profil zvuka | Sound profile | everyday,studio | everyday | matters
ASK test | Pusti probni zvuk na kraju? | Play a test sound at the end? | yes,no | yes
PLAN Profil zvuka biće {profile}; probni zvuk: {test}. | The sound profile will be {profile}; test sound: {test}.
DO SOUND {profile}
DO [test=yes] SOUND TEST
UNDO SOUND EVERYDAY
",
    ),
    (
        "install",
        "instalacija",
        "GUIDE install
TITLE Instalacija Nea (prvi ekrani) | Installing Neo (the first screens)
ASK how | Kako? | How? | beside,whole | beside | matters
ASK groups | Šta da instaliram? (malo, sve, ili grupe: office,music...) | What to install? (small, all, or groups: office,music...) | | small | matters known=installgroups
ASK disk | Na koji disk? (PART ih pokazuje, prazno = Neo bira) | Which disk? (PART shows them, empty = Neo picks) | |
PLAN Pokazaću plan instalacije ({how}) i ništa neću pisati na disk. | I will show the plan of the installation ({how}) and write nothing to the disk.
PLAN Prava instalacija posle toga: INSTALL DO {disk} (ili INSTALL DO WHOLE {disk}). | The real installation after that: INSTALL DO {disk} (or INSTALL DO WHOLE {disk}).
DO INSTALL GROUPS {groups}
DO INSTALL PLAN
UNDO INSTALL GROUPS {was:installgroups}
",
    ),
    (
        "windows",
        "prelazak",
        "GUIDE windows
TITLE Prelazak sa Windowsa | Coming over from Windows
ASK user | Čiji folder sa Windowsa? (prazno = jedini koji postoji) | Whose folder from Windows? (empty = the only one there) | |
ASK first | Prvo samo pokaži šta bi preneo? | First only show what it would bring? | yes,no | yes | matters
PLAN Dokumenti, Slike, Muzika, Video i Radna površina idu u DH0:work/windows/ (kopija; Windows ostaje kakav je). | Documents, Pictures, Music, Videos and Desktop go into DH0:work/windows/ (a copy; Windows stays as it is).
PLAN Obeleživači iz Chrome-a i Edge-a idu u OBELEZIVACI, stari tekstovi postaju UTF-8. | Bookmarks from Chrome and Edge go into BOOKMARKS, old texts become UTF-8.
DO [first=yes] COMEOVER WINDOWS PRETEND USER {user}
DO [first=no] COMEOVER WINDOWS USER {user}
DO [first=no] KEYMAP FROM WINDOWS USER {user}
DO [first=no] SUITCASE UNPACK
DO [first=no] INSTEAD
",
    ),
    (
        "title",
        "naslov",
        "GUIDE title
TITLE Naslov za film (NeoFilm) | A title for a film (NeoFilm)
ASK kind | Vrsta naslova | Kind of title | slava,vencanje,matura,priredba,dnevnik | slava | matters
ASK text | Tekst naslova (prazno = uobičajen) | The title's text (empty = the usual one) | |
PLAN Naslov {kind} ide u DH0:Videos/titles/ kao .ass fajl za NeoFilm. | The {kind} title goes into DH0:Videos/titles/ as an .ass file for NeoFilm.
DO VIDEO TITLE {kind} {text}
",
    ),
];

/// Where people's own guides live.
const DIR: &str = "guides/";
/// Where WIZARD CATALOG writes (step 866).
pub const CATALOGS: &str = "catalogs/";
/// A guide file read from DH0:guides/.
static mut FILE: [u8; 4096] = [0; 4096];
/// The text of a line filled with answers.
static mut FILLED: [u8; 256] = [0; 256];

fn serbian() -> bool {
    dos_lang() >= 2
}

/// The level kept in ENVARC:wizlevel (step 853), *Guide me* when none.
fn saved_level() -> Level {
    var_text("wizlevel").and_then(Level::parse).unwrap_or(Level::Guide)
}

/// A guide by name or alias: built in first, then DH0:guides/<name>.guide.
fn find(name: &str) -> Option<&'static str> {
    let n = name.trim().trim_end_matches(".guide");
    if let Some(g) =
        BUILT_IN.iter().find(|g| g.0.eq_ignore_ascii_case(n) || crate::plain_eq(g.1, n) || g.1.eq_ignore_ascii_case(n))
    {
        return Some(g.2);
    }
    let mut p = [0u8; 64];
    let path = path(&mut p, n);
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(FILE) };
    let got = crate::envver::read_small(crate::VOLUMES[crate::DH0].1, path, buf);
    if got == 0 {
        return None;
    }
    core::str::from_utf8(&buf[..got]).ok()
}

fn path<'a>(buf: &'a mut [u8; 64], name: &str) -> &'a str {
    let mut w = neo_guide::Out { out: buf, n: 0 };
    w.push(DIR);
    w.push(&name[..name.len().min(40)]);
    w.push(".guide");
    let n = w.n;
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// `{var}` and `{was:name}` filled in.
fn fill(template: &str, answers: &Answers) -> &'static str {
    let out = unsafe { &mut *core::ptr::addr_of_mut!(FILLED) };
    let n = neo_guide::fill(template, answers, var_text, out);
    core::str::from_utf8(&out[..n]).unwrap_or("")
}

/// The list of guides: *Tools › Guides…*.
fn list() {
    println!("{}", tr("Vodiči (Alati › Vodiči…):", "Guides (Tools › Guides…):"));
    for (name, alias, text) in BUILT_IN {
        let (sr, en) = neo_guide::title(text);
        println!("  {:<10} {:<12} {}", name, alias, tr(sr, en));
    }
    let disk = crate::VOLUMES[crate::DH0].1;
    let mut buf = [0u8; 100];
    let (mut k, mut first) = (0, true);
    while let Ok(n) = neo_rt::list(disk, k, &mut buf) {
        k += 1;
        let name = core::str::from_utf8(&buf[..n.min(buf.len())]).unwrap_or("");
        if let Some(stem) = name.strip_prefix(DIR).and_then(|r| r.strip_suffix(".guide")) {
            if first {
                println!("{}", tr("  Tvoji (DH0:guides/):", "  Yours (DH0:guides/):"));
                first = false;
            }
            println!("    {}", stem);
        }
    }
    let (sr, en) = saved_level().names();
    println!("{} {} (WIZARD LEVEL GUIDE|ESSENTIAL|EXPERT)", tr("Nivo:", "Level:"), tr(sr, en));
    // Step 857: a stopped guide and the way back.
    let mut b = [0u8; 160];
    let n = crate::envver::read_small(crate::VOLUMES[crate::DH0].1, RESUME, &mut b);
    if let Some(l) =
        core::str::from_utf8(&b[..n]).ok().and_then(|t| t.lines().next()).and_then(|l| l.strip_prefix("# WIZARD "))
    {
        println!("{} {} (WIZARD RESUME)", tr("Prekinut vodič čeka:", "A stopped guide waits:"), l);
    }
    if has_undo() {
        println!("{}", tr("WIZARD UNDO vraća poslednji vodič.", "WIZARD UNDO takes the last guide back."));
    }
    println!(
        "{}",
        tr(
            "WIZARD <ime> [LEVEL=...] [PRETEND] [SCRIPT] [ALL] [ANSWERS=<fajl>] [SAVE=<fajl>]; RESUME, UNDO, MAKE FROM=<skripta|HISTORY> AS=<ime>; WIZARD ? šablon.",
            "WIZARD <name> [LEVEL=...] [PRETEND] [SCRIPT] [ALL] [ANSWERS=<file>] [SAVE=<file>]; RESUME, UNDO, MAKE FROM=<script|HISTORY> AS=<name>; WIZARD ? the template."
        )
    );
}

/// WIZARD's template (step 859, neo-dos.library; `WIZARD ?` shows it).
pub const TEMPLATE: &str =
    "NAME,LEVEL/K,PRETEND=PROBA=TRY/S,ANSWERS=ODGOVORI/K,SAVE=SACUVAJ/K,SCRIPT=SKRIPTA/S,ALL=SVE/S,FROM=OD/K,AS=KAO/K";

/// The options of one run.
struct Opts<'l> {
    level: Level,
    pretend: bool,
    /// Step 855: answers in advance from a file, and where to save them.
    answers: Option<&'l str>,
    save: Option<&'l str>,
    script: bool,
    /// Step 856: ask even what is already known.
    all: bool,
}

fn options<'l>(args: &neo_dos::Args<'l, '_>) -> Opts<'l> {
    Opts {
        level: args.get("LEVEL").and_then(Level::parse).unwrap_or(saved_level()),
        pretend: args.switch("PRETEND"),
        answers: args.get("ANSWERS"),
        save: args.get("SAVE"),
        script: args.switch("SCRIPT"),
        all: args.switch("ALL"),
    }
}

/// One question's line: the question, its choices numbered, the default.
fn show_question(n: usize, ask: &Ask) {
    print!("{}. {}", n, tr(ask.sr, ask.en));
    if !ask.choices.is_empty() {
        print!(" (");
        for (k, c) in ask.choices().enumerate() {
            if k > 0 {
                print!(", ");
            }
            print!("{} {}", k + 1, c);
        }
        print!(")");
    }
    if !ask.default.is_empty() {
        print!(" [{}]", ask.default);
    }
    println!();
}

/// Reads one typed line into `line`; None when the input ended.
fn typed<'l>(keys: &mut Keyboard, line: &'l mut [u8; LINE_MAX]) -> Option<&'l str> {
    let mut h =
        History { lines: [[0; LINE_MAX]; crate::HISTORY], lens: [0; crate::HISTORY], count: 0, next: 0, loaded: 0 };
    print!("> ");
    read_line(keys, line, &mut h)
}

/// `WIZARD …`. `keys` is there when a person typed it (questions can be
/// asked); a script or the menu bar's own run has none, and every
/// question takes its default.
pub fn wizard(shell: &mut Shell, hist: &History, keys: Option<&mut Keyboard>, arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').unwrap_or((arg, ""));
    if first.is_empty() || first.eq_ignore_ascii_case("list") {
        list();
        return;
    }
    if first.eq_ignore_ascii_case("level") || first.eq_ignore_ascii_case("nivo") {
        match Level::parse(rest) {
            Some(l) => {
                let mut b = [0u8; 40];
                let mut w = neo_guide::Out { out: &mut b, n: 0 };
                w.push("SAVE wizlevel ");
                w.push(l.word());
                let n = w.n;
                setenv(core::str::from_utf8(&b[..n]).unwrap_or(""));
                let (sr, en) = l.names();
                println!("{} {}", tr("Nivo vodiča:", "Guide level:"), tr(sr, en));
            }
            None => {
                let (sr, en) = saved_level().names();
                println!("{} {}", tr("Nivo vodiča:", "Guide level:"), tr(sr, en));
                println!("  1 {}", tr("Vodi me: pitanje po pitanje", "Guide me: one question at a time"));
                println!(
                    "  2 {}",
                    tr("Pitaj samo bitno: ostalo podrazumevano", "Ask only what matters: the rest by default")
                );
                println!("  3 {}", tr("Ekspert: sve na jednoj strani", "Expert: everything on one page"));
                println!("WIZARD LEVEL GUIDE|ESSENTIAL|EXPERT");
            }
        }
        return;
    }
    if first == "?" {
        crate::template("WIZARD", TEMPLATE);
        return;
    }
    if first.eq_ignore_ascii_case("undo") || first.eq_ignore_ascii_case("vrati") {
        undo(shell, hist);
        return;
    }
    if first.eq_ignore_ascii_case("make") || first.eq_ignore_ascii_case("napravi") {
        make(hist, rest);
        return;
    }
    if first.eq_ignore_ascii_case("catalog") || first.eq_ignore_ascii_case("katalog") {
        catalogs(rest.trim());
        return;
    }
    // Step 857: a guide that was stopped (or cut by a restart) goes on.
    let resumed = first.eq_ignore_ascii_case("resume") || first.eq_ignore_ascii_case("nastavi");
    let mut kept = [0u8; 1024];
    let mut kept_line = [0u8; 160];
    let (arg, first) = if resumed {
        let n = crate::envver::read_small(crate::VOLUMES[crate::DH0].1, RESUME, &mut kept);
        let t = core::str::from_utf8(&kept[..n]).unwrap_or("");
        let Some(line) = t.lines().next().and_then(|l| l.strip_prefix("# WIZARD ")) else {
            println!("{}", tr("Nema prekinutog vodiča (WIZARD RESUME).", "No stopped guide (WIZARD RESUME)."));
            return;
        };
        let n = line.len().min(kept_line.len());
        kept_line[..n].copy_from_slice(&line.as_bytes()[..n]);
        let line = core::str::from_utf8(&kept_line[..n]).unwrap_or("");
        println!("{} {}", tr("Nastavljam vodič:", "Going on with the guide:"), line);
        (line, line.split(' ').next().unwrap_or(""))
    } else {
        (arg, first)
    };
    let args = match neo_dos::read_args(TEMPLATE, arg) {
        Ok(a) => a,
        Err(e) => {
            crate::fault("WIZARD", e);
            return;
        }
    };
    let Some(text) = find(first) else {
        println!(
            "{}: {} {}",
            tr("VODIČ", "WIZARD"),
            first,
            tr("ne postoji (WIZARD bez reči ih nabraja).", "does not exist (WIZARD alone lists them).")
        );
        return;
    };
    let opts = options(&args);
    let mut answers = Answers::new();
    // Step 855: answers in advance; the guide asks nothing.
    let mut given = Answers::new();
    if resumed {
        let n = kept.iter().position(|&b| b == 0).unwrap_or(kept.len());
        given.parse(core::str::from_utf8(&kept[..n]).unwrap_or(""));
    }
    if let Some(file) = opts.answers {
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(FILE) };
        let Some(t) = read_file(shell, file, buf) else {
            crate::fault("WIZARD", neo_dos::Error { fault: neo_dos::Fault::NotFound, name: "ANSWERS" });
            return;
        };
        let n = given.parse(t);
        println!("{} {} {} {}", tr("Odgovori unapred:", "Answers in advance:"), n, tr("iz", "from"), file);
    }
    let (sr, en) = neo_guide::title(text);
    let (lsr, len) = opts.level.names();
    if crate::modes::onejob_on() {
        // Step 995: One job, one large heading.
        crate::modes::heading(tr(sr, en).as_str());
    } else {
        println!("{} {} ({})", tr("Vodič:", "Guide:"), tr(sr, en), tr(lsr, len));
    }
    let keys = if opts.answers.is_some() { None } else { keys };
    let asked = keys.is_some();
    if !ask_all(text, arg, &opts, keys, &given, &mut answers) {
        println!("{}", tr("Vodič prekinut, ništa nije urađeno.", "Guide stopped, nothing was done."));
        if asked {
            println!(
                "{}",
                tr(
                    "WIZARD RESUME ga nastavlja, i posle restarta.",
                    "WIZARD RESUME goes on with it, also after a restart."
                )
            );
        }
        return;
    }
    forget_resume();
    // Step 854: the plan in sentences first.
    println!("{}", tr("Plan:", "The plan:"));
    for l in neo_guide::lines(text) {
        if let Line::Plan(sr, en) = l {
            let s = fill(if serbian() { sr } else { en }, &answers);
            println!("  - {}", if dos_lang() == 3 { neo_rt::lang::cyr(s) } else { txt(s) });
        }
    }
    // Step 855: what it runs, as a Neo DOS script anyone can keep.
    if opts.script || opts.pretend {
        show_script(text, &answers);
    }
    if let Some(file) = opts.save {
        save_answers(shell, file, neo_guide::name(text), &answers);
    }
    if opts.pretend {
        println!("{}", tr("Proba (PRETEND): ništa nije promenjeno.", "A dry run (PRETEND): nothing was changed."));
        return;
    }
    // Step 857: the way back, written before anything changes ({was:}).
    keep_undo(text, &answers);
    let mut done = 0;
    for l in neo_guide::lines(text) {
        if let Line::Do(cmd) = l {
            let Some(cmd) = when(cmd, &answers) else { continue };
            let cmd = fill(cmd, &answers);
            let mut copy = [0u8; 256];
            copy[..cmd.len()].copy_from_slice(cmd.as_bytes());
            let cmd = core::str::from_utf8(&copy[..cmd.len()]).unwrap_or("");
            println!("{} {}", tr("Radim:", "Doing:"), cmd);
            let _ = command(shell, hist, cmd, 1);
            done += 1;
        }
    }
    println!("{} {} {}", tr("Vodič gotov:", "Guide done:"), done, tr("komandi.", "commands."));
    if has_undo() {
        println!("{}", tr("WIZARD UNDO vraća kako je bilo.", "WIZARD UNDO puts it back as it was."));
    }
}

/// Where a stopped guide waits (step 857) and the last guide's way back.
const RESUME: &str = "wizard/resume";
const UNDO: &str = "wizard/undo";

/// Keeps the questions answered so far, so WIZARD RESUME goes on there
/// (DH0: lasts over a restart).
fn keep_resume(line: &str, answers: &Answers) {
    let disk = crate::VOLUMES[crate::DH0].1;
    if !crate::writable(disk) {
        return;
    }
    let mut out = [0u8; 1200];
    let mut w = neo_guide::Out { out: &mut out, n: 0 };
    w.push(RESUME);
    w.push("# WIZARD ");
    w.push(line.trim());
    w.push("\n");
    for (n, v) in answers.iter() {
        w.push(n);
        w.push("=");
        w.push(v);
        w.push("\n");
    }
    let n = w.n;
    let _ = neo_rt::put(disk, &out[..n], RESUME.len());
}

fn forget_resume() {
    let _ = neo_rt::remove(crate::VOLUMES[crate::DH0].1, RESUME);
}

fn has_undo() -> bool {
    let mut b = [0u8; 4];
    crate::envver::read_small(crate::VOLUMES[crate::DH0].1, UNDO, &mut b) > 0
}

/// Writes the guide's UNDO lines, filled with the values of now.
fn keep_undo(text: &str, answers: &Answers) {
    let disk = crate::VOLUMES[crate::DH0].1;
    let _ = neo_rt::remove(disk, UNDO);
    if !crate::writable(disk) {
        return;
    }
    let mut out = [0u8; 1200];
    let mut w = neo_guide::Out { out: &mut out, n: 0 };
    w.push(UNDO);
    w.push("; WIZARD UNDO for guide ");
    w.push(neo_guide::name(text));
    w.push("\n");
    let mut lines = 0;
    for l in neo_guide::lines(text) {
        if let Line::Undo(cmd) = l {
            if neo_guide::undo_complete(cmd, var_text) {
                w.push(fill(cmd, answers));
                w.push("\n");
                lines += 1;
            }
        }
    }
    let n = w.n;
    if lines > 0 {
        let _ = neo_rt::put(disk, &out[..n], UNDO.len());
    }
}

/// WIZARD UNDO (step 857): runs the last guide's way back, newest first.
fn undo(shell: &mut Shell, hist: &History) {
    let mut buf = [0u8; 1200];
    let n = crate::envver::read_small(crate::VOLUMES[crate::DH0].1, UNDO, &mut buf);
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    if text.is_empty() {
        println!(
            "{}",
            tr(
                "Nema šta da se vrati (nijedan vodič nije ništa promenio).",
                "Nothing to undo (no guide has changed anything)."
            )
        );
        return;
    }
    let guide = text.lines().next().and_then(|l| l.strip_prefix("; WIZARD UNDO for guide ")).unwrap_or("?");
    println!("{} {}", tr("Vraćam vodič", "Undoing the guide"), guide);
    let mut count = 0;
    for l in text.lines().rev().filter(|l| !l.starts_with(';') && !l.trim().is_empty()) {
        let mut copy = [0u8; 256];
        let k = l.len().min(256);
        copy[..k].copy_from_slice(&l.as_bytes()[..k]);
        let cmd = core::str::from_utf8(&copy[..k]).unwrap_or("");
        println!("{} {}", tr("Radim:", "Doing:"), cmd);
        let _ = command(shell, hist, cmd, 1);
        count += 1;
    }
    let _ = neo_rt::remove(crate::VOLUMES[crate::DH0].1, UNDO);
    println!("{} {} {}", tr("Vraćeno:", "Undone:"), count, tr("komandi.", "commands."));
}

/// WIZARD MAKE FROM=<script|HISTORY> AS=<name> (step 858): a guide from
/// what was done. `SETENV [SAVE] name value` becomes a question with that
/// value as its default; every other line is run as it was. *Watch me*
/// (step 240) records into the same kind of script later.
fn make(hist: &History, rest: &str) {
    let args = match neo_dos::read_args(TEMPLATE, rest) {
        Ok(a) => a,
        Err(e) => {
            crate::fault("WIZARD MAKE", e);
            return;
        }
    };
    let (Some(from), Some(name)) = (args.get("FROM").or(args.get("NAME")), args.get("AS")) else {
        println!("WIZARD MAKE FROM=<{}|HISTORY> AS=<{}>", tr("skripta", "script"), tr("ime", "name"));
        return;
    };
    if name.is_empty() || name.len() > 30 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        println!(
            "WIZARD MAKE: {}",
            tr("ime: slova, brojevi, _ i -, do 30.", "name: letters, digits, _ and -, up to 30.")
        );
        return;
    }
    // The source lines: a script file, or the lines typed (HISTORY).
    let mut src = [0u8; 2048];
    let mut sn = 0;
    if from.eq_ignore_ascii_case("history") || from.eq_ignore_ascii_case("istorija") {
        for back in (2..=hist.session()).rev() {
            let l = hist.get(back);
            if sn + l.len() + 1 < src.len() {
                src[sn..sn + l.len()].copy_from_slice(l);
                src[sn + l.len()] = b'\n';
                sn += l.len() + 1;
            }
        }
    } else {
        let Some((v, path)) = from
            .split_once(':')
            .and_then(|(vol, p)| crate::VOLUMES.iter().position(|(n, _)| n.eq_ignore_ascii_case(vol)).map(|v| (v, p)))
        else {
            crate::fault("WIZARD MAKE", neo_dos::Error { fault: neo_dos::Fault::NotFound, name: "FROM" });
            return;
        };
        sn = crate::envver::read_small(crate::VOLUMES[v].1, path, &mut src);
        if sn == 0 {
            crate::fault("WIZARD MAKE", neo_dos::Error { fault: neo_dos::Fault::NotFound, name: "FROM" });
            return;
        }
    }
    let src = core::str::from_utf8(&src[..sn]).unwrap_or("");
    let mut p = [0u8; 64];
    let path = path(&mut p, name);
    let mut out = [0u8; 4096];
    let mut w = neo_guide::Out { out: &mut out, n: 0 };
    w.push(path);
    let head = w.n;
    w.push("GUIDE ");
    w.push(name);
    w.push("\nTITLE ");
    w.push(name);
    w.push(" (napravljeno od onoga što je urađeno) | ");
    w.push(name);
    w.push(" (made from what was done)\n");
    let (mut asks, mut dos) = (0, 0);
    for l in src.lines() {
        let l = crate::strip_comment(l).trim();
        let (word, after) = l.split_once(' ').unwrap_or((l, ""));
        if l.is_empty() || crate::guide_words(l).is_some() || word.eq_ignore_ascii_case("history") {
            continue;
        }
        if word.eq_ignore_ascii_case("setenv") {
            let after = after.trim();
            let after = after.strip_prefix("SAVE ").or(after.strip_prefix("save ")).unwrap_or(after);
            if let Some((var, value)) = after.split_once(' ') {
                if asks < neo_guide::ANSWERS {
                    for part in [
                        "ASK ",
                        var,
                        " | ",
                        var,
                        " | ",
                        var,
                        " |  | ",
                        value.trim(),
                        " | matters\nDO SETENV SAVE ",
                        var,
                        " {",
                        var,
                        "}\nUNDO SETENV SAVE ",
                        var,
                        " {was:",
                        var,
                        "}\nPLAN ",
                        var,
                        " = {",
                        var,
                        "} | ",
                        var,
                        " = {",
                        var,
                        "}\n",
                    ] {
                        w.push(part);
                    }
                    asks += 1;
                    dos += 1;
                    continue;
                }
            }
        }
        for part in ["PLAN Pokrenuću: ", l, " | I will run: ", l, "\nDO ", l, "\n"] {
            w.push(part);
        }
        dos += 1;
    }
    let n = w.n;
    if dos == 0 {
        println!("WIZARD MAKE: {}", tr("nema komandi u izvoru.", "no commands in the source."));
        return;
    }
    let disk = crate::VOLUMES[crate::DH0].1;
    match neo_rt::put(disk, &out[..n], head) {
        Ok(_) => println!(
            "{} DH0:{} ({} {}, {} {}). WIZARD {} {}",
            tr("Vodič napravljen:", "Guide made:"),
            path,
            asks,
            tr("pitanja", "questions"),
            dos,
            tr("komandi", "commands"),
            name,
            tr("ga pušta.", "runs it.")
        ),
        Err(e) => Shell::say_write_error(path, e),
    }
}

/// Step 866: a guide's texts as three catalogs in DH0:catalogs/ (Serbian
/// Latin, Serbian Cyrillic, English), the files a translator edits and
/// `LOCALE CATALOG <guide>.<tongue> <key>` reads.
fn catalogs(name: &str) {
    if name.is_empty() {
        println!("WIZARD CATALOG <{}>", tr("vodič", "guide"));
        return;
    }
    let Some(text) = find(name) else {
        println!("WIZARD CATALOG: {} {}", name, tr("nije vodič.", "is not a guide."));
        return;
    };
    let gname = neo_guide::name(text);
    let gname = if gname.is_empty() { name } else { gname };
    let disk = crate::VOLUMES[crate::DH0].1;
    let mut count = 0;
    for (tongue, ext, cyrillic) in [
        (Tongue::Serbian, ".sr-Latn.catalog", false),
        (Tongue::Serbian, ".sr-Cyrl.catalog", true),
        (Tongue::English, ".en.catalog", false),
    ] {
        let mut out = [0u8; 4096];
        let mut w = neo_guide::Out { out: &mut out, n: 0 };
        w.push(CATALOGS);
        w.push(&gname[..gname.len().min(32)]);
        w.push(ext);
        let head = w.n;
        w.push("# ");
        w.push(gname);
        w.push(ext);
        w.push(if serbian() {
            " (napravio WIZARD CATALOG; menjaj tekst posle =)\n"
        } else {
            " (made by WIZARD CATALOG; change the text after =)\n"
        });
        count = neo_guide::catalog(text, tongue, |k, v| {
            w.push(k);
            w.push(" = ");
            if cyrillic {
                w.push(neo_rt::lang::cyr(v).as_str());
            } else {
                w.push(v);
            }
            w.push("\n");
        });
        let n = w.n;
        let path = core::str::from_utf8(&out[..head]).unwrap_or("");
        match neo_rt::put(disk, &out[..n], head) {
            Ok(_) => println!("  DH0:{}", path),
            Err(e) => {
                Shell::say_write_error(path, e);
                return;
            }
        }
    }
    println!(
        "{} {} ({} {}). LOCALE CATALOG {}.en title",
        tr("Katalozi napravljeni:", "Catalogs made:"),
        3,
        count,
        tr("tekstova u svakom", "texts in each"),
        gname
    );
}

/// Step 855: the guide as Neo DOS commands, with the answers in them.
fn show_script(text: &str, answers: &Answers) {
    println!(
        "{}",
        tr(
            "Kao Neo DOS skripta (EXECUTE ga pušta bez pitanja):",
            "As a Neo DOS script (EXECUTE runs it with no questions):"
        )
    );
    print!("  ; WIZARD {}", neo_guide::name(text));
    for (n, v) in answers.iter() {
        print!(" {}={}", n, v);
    }
    println!();
    for l in neo_guide::lines(text) {
        if let Line::Do(cmd) = l {
            if let Some(cmd) = when(cmd, answers) {
                println!("  {}", fill(cmd, answers));
            }
        }
    }
}

/// Reads a small file by its Neo DOS name (`DH0:school.answers`).
fn read_file<'b>(shell: &Shell, name: &str, buf: &'b mut [u8]) -> Option<&'b str> {
    let (v, path) = shell.resolve(name)?;
    let n = crate::envver::read_small(crate::VOLUMES[v].1, path, buf);
    if n == 0 {
        return None;
    }
    core::str::from_utf8(&buf[..n]).ok()
}

/// Writes the answers file (step 855).
fn save_answers(shell: &Shell, name: &str, guide: &str, answers: &Answers) {
    let Some((v, path)) = shell.resolve(name) else {
        crate::fault("WIZARD", neo_dos::Error { fault: neo_dos::Fault::NotFound, name: "SAVE" });
        return;
    };
    let mut out = [0u8; 1400];
    out[..path.len()].copy_from_slice(path.as_bytes());
    let n = answers.write(guide, &mut out[path.len()..]);
    match neo_rt::put(crate::VOLUMES[v].1, &out[..path.len() + n], path.len()) {
        Ok(_) => println!(
            "{} {} ({} {})",
            tr("Odgovori sačuvani u", "Answers saved to"),
            name,
            answers.len(),
            tr("odgovora", "answers")
        ),
        Err(e) => Shell::say_write_error(name, e),
    }
}

fn txt(s: &str) -> neo_rt::lang::Txt {
    let mut t = neo_rt::lang::Txt::new();
    t.push(s);
    t
}

/// A DO line's condition `[var=value]`: the command when it holds.
fn when<'c>(cmd: &'c str, answers: &Answers) -> Option<&'c str> {
    let Some(rest) = cmd.strip_prefix('[') else { return Some(cmd) };
    let (cond, cmd) = rest.split_once(']')?;
    let (var, want) = cond.split_once('=')?;
    if answers.get(var.trim()).is_some_and(|v| v.eq_ignore_ascii_case(want.trim())) {
        Some(cmd.trim())
    } else {
        None
    }
}

/// Step 856: the answer ENV: or neo-hw.library already has, checked.
fn known(a: &Ask) -> Option<&'static str> {
    if !a.known.is_empty() {
        if let Some(v) = var_text(a.known) {
            if a.check(v).is_ok() {
                return Some(v);
            }
        }
    }
    if !a.hw.is_empty() {
        let v = crate::hw::snapshot().known(a.hw)?;
        return a.check(v).ok().map(|_| v);
    }
    None
}

/// Asks the questions at the level; false when stopped.
fn ask_all(
    text: &str,
    run_line: &str,
    opts: &Opts,
    mut keys: Option<&mut Keyboard>,
    given: &Answers,
    answers: &mut Answers,
) -> bool {
    let asks = || neo_guide::asks(text);
    let count = asks().count();
    // Expert (step 853): every question on one page, answered on one line
    // as name=value words; Enter takes every default.
    if opts.level == Level::Expert && given.is_empty() {
        println!(
            "{}",
            tr(
                "Sve na jednoj strani (ime=vrednost, Enter = podrazumevano):",
                "Everything on one page (name=value, Enter = defaults):"
            )
        );
        for (k, a) in asks().enumerate() {
            print!("  {} = ", a.var);
            show_question(k + 1, &a);
        }
        let mut line = [0u8; LINE_MAX];
        let given = match keys.as_deref_mut() {
            Some(k) => match typed(k, &mut line) {
                Some(t) => t,
                None => return false,
            },
            None => "",
        };
        let mut tmp = Answers::new();
        for w in given.split_whitespace() {
            if let Some((n, v)) = w.split_once('=') {
                tmp.set(n, v);
            }
        }
        for a in asks() {
            let raw = tmp.get(a.var).unwrap_or("");
            match a.check(raw) {
                Ok(v) => {
                    answers.set(a.var, v);
                }
                Err(p) => {
                    let (sr, en) = p.text();
                    println!("{}: {}", a.var, tr(sr, en));
                    return false;
                }
            }
        }
        return true;
    }
    let mut i = 0;
    while i < count {
        let Some(a) = asks().nth(i) else { break };
        // Step 855: an answer given in advance is checked, not asked.
        if let Some(v) = given.get(a.var) {
            match a.check(v) {
                Ok(v) => {
                    println!("{}. {} = {}", i + 1, tr(a.sr, a.en), v);
                    answers.set(a.var, v);
                    i += 1;
                    continue;
                }
                Err(p) => {
                    let (sr, en) = p.text();
                    println!("{}: {}", a.var, tr(sr, en));
                    return false;
                }
            }
        }
        // Step 856: what ENV: or neo-hw.library already know is not asked.
        let known = if opts.all { None } else { known(&a) };
        match neo_guide::decide(&a, opts.level, known.is_some()) {
            Decision::Known => {
                let v = known.unwrap_or("");
                println!("({}) {}. {} = {}", tr("već poznato", "already known"), i + 1, tr(a.sr, a.en), v);
                answers.set(a.var, v);
                i += 1;
                continue;
            }
            Decision::Default => {
                let v = a.check("").unwrap_or("");
                answers.set(a.var, v);
                i += 1;
                continue;
            }
            Decision::Ask => {}
        }
        show_question(i + 1, &a);
        let mut line = [0u8; LINE_MAX];
        let reply = match keys.as_deref_mut() {
            Some(k) => match typed(k, &mut line) {
                Some(t) => t,
                None => return false,
            },
            // No one to ask: the default.
            None => "",
        };
        let reply = reply.trim();
        if reply == "<" {
            // Back to the question before that was asked.
            if i > 0 {
                i -= 1;
                if let Some(prev) = asks().nth(i) {
                    answers.forget(prev.var);
                }
            }
            continue;
        }
        if reply.eq_ignore_ascii_case("x") || reply.eq_ignore_ascii_case("stop") {
            return false;
        }
        match a.check(reply) {
            Ok(v) => {
                if !v.is_empty() {
                    println!("   = {}", v);
                }
                answers.set(a.var, v);
                i += 1;
                // Step 857: kept after every answer, for WIZARD RESUME.
                if keys.is_some() {
                    keep_resume(run_line, answers);
                }
            }
            Err(p) => {
                let (sr, en) = p.text();
                println!("   {}", tr(sr, en));
                if keys.is_none() {
                    return false;
                }
            }
        }
    }
    true
}
