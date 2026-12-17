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
//! Guides come built in (language, look, sound, the Installer's first
//! screens) and as `.guide` files in `DH0:guides/`.
//!
//! Inspired by: the Amiga Installer (Commodore, AmigaOS 2.1, 1992), the
//! Windows 95 wizards (Microsoft, 1995), wizard.library (HAAGE & PARTNER,
//! Amiga, 1996).

use crate::{command, dos_lang, read_line, setenv, tr, var_text, History, Keyboard, Shell, LINE_MAX};
use neo_guide::{Answers, Ask, Decision, Level, Line};
use neo_rt::{print, println};

/// The guides Neo brings: (name, Serbian alias, text).
const BUILT_IN: [(&str, &str, &str); 4] = [
    (
        "language",
        "jezik",
        "GUIDE language
TITLE Jezik i tastatura | Language and keyboard
ASK lang | Jezik sistema | The system's language | sr,cyr,en | sr | matters known=lang
ASK kbd | Raspored tastature | Keyboard layout | sr,cyr,us | sr | known=kbd hw=kbd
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
ASK disk | Na koji disk? (PART ih pokazuje, prazno = Neo bira) | Which disk? (PART shows them, empty = Neo picks) | |
PLAN Pokazaću plan instalacije ({how}) i ništa neću pisati na disk. | I will show the plan of the installation ({how}) and write nothing to the disk.
PLAN Prava instalacija posle toga: INSTALL DO {disk} (ili INSTALL DO WHOLE {disk}). | The real installation after that: INSTALL DO {disk} (or INSTALL DO WHOLE {disk}).
DO INSTALL PLAN
",
    ),
];

/// Where people's own guides live.
const DIR: &str = "guides/";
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
    println!(
        "{}",
        tr(
            "WIZARD <ime> [LEVEL=...] [PRETEND] [SCRIPT] [ANSWERS=<fajl>] [SAVE=<fajl>]; WIZARD ? šablon.",
            "WIZARD <name> [LEVEL=...] [PRETEND] [SCRIPT] [ANSWERS=<file>] [SAVE=<file>]; WIZARD ? the template."
        )
    );
}

/// WIZARD's template (step 859, neo-dos.library; `WIZARD ?` shows it).
pub const TEMPLATE: &str = "NAME,LEVEL/K,PRETEND=PROBA=TRY/S,ANSWERS=ODGOVORI/K,SAVE=SACUVAJ/K,SCRIPT=SKRIPTA/S";

/// The options of one run.
struct Opts<'l> {
    level: Level,
    pretend: bool,
    /// Step 855: answers in advance from a file, and where to save them.
    answers: Option<&'l str>,
    save: Option<&'l str>,
    script: bool,
}

fn options<'l>(args: &neo_dos::Args<'l, '_>) -> Opts<'l> {
    Opts {
        level: args.get("LEVEL").and_then(Level::parse).unwrap_or(saved_level()),
        pretend: args.switch("PRETEND"),
        answers: args.get("ANSWERS"),
        save: args.get("SAVE"),
        script: args.switch("SCRIPT"),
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
    let mut h = History { lines: [[0; LINE_MAX]; crate::HISTORY], lens: [0; crate::HISTORY], count: 0, next: 0 };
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
    println!("{} {} ({})", tr("Vodič:", "Guide:"), tr(sr, en), tr(lsr, len));
    let keys = if opts.answers.is_some() { None } else { keys };
    if !ask_all(text, &opts, keys, &given, &mut answers) {
        println!("{}", tr("Vodič prekinut, ništa nije urađeno.", "Guide stopped, nothing was done."));
        return;
    }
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

/// Asks the questions at the level; false when stopped.
fn ask_all(text: &str, opts: &Opts, mut keys: Option<&mut Keyboard>, given: &Answers, answers: &mut Answers) -> bool {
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
        match neo_guide::decide(&a, opts.level, false) {
            Decision::Default | Decision::Known => {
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
