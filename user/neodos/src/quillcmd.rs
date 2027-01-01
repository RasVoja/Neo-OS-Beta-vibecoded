//! Quill's page work from Neo DOS and in scripts (steps 1602 to 1611):
//! what the strip and the forms do, on a file, without a window.
//!
//! - `QUILL FONTS`, `QUILL FONT <file> "PT Serif" 12`
//! - `QUILL STYLE <file> H1 size=30 color=#2040a0`, `QUILL STYLE <file>
//!   SET BOOK`, `QUILL STYLE DEFAULT <set>`
//! - `QUILL PAGE <file> A4 PORTRAIT MARGINS 2.5 [HEADER "a | b | c"]`
//! - `QUILL TABLE <file> 3x4`, `QUILL COUNT <file>`
//! - `QUILL PRINT <file> [PAGES 1-3] [600] [TO <file.pcl>]`
//! - `QUILL NEW TEMPLATE dopis [file]`, `QUILL TEMPLATES`
//! - `QUILL SAVE <file> AS ODT|DOCX|MD|TEMPLATE [name]`
//!
//! End user: nothing here has to be typed, the window has it all. Power
//! user: many documents at once from a script.
//!
//! Inspired by: ARexx ports of Final Writer (Amiga, 1993), groff (1990).

use crate::quillpaper::Set;
use crate::quillpics::Moment;
use crate::quillstyle::{self, NAMES, SETS};
use crate::{quillfont, tr, Shell, Txt};
use core::fmt::Write;
use neo_page::edit::Text;
use neo_page::rich::{self, Style, STYLES};
use neo_page::Kind;
use neo_rt::println;

/// Room for a document and what is added to it.
pub const ROOM: usize = crate::quillbig::WORK;

/// Words of a line; "..." is one word.
pub struct Words<'a>(pub &'a str);

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let s = self.0.trim_start();
        if s.is_empty() {
            return None;
        }
        let (w, rest) = match s.strip_prefix('"') {
            Some(q) => q.split_once('"').unwrap_or((q, "")),
            None => s.split_once(char::is_whitespace).unwrap_or((s, "")),
        };
        self.0 = rest;
        Some(w)
    }
}

pub fn kind_of(file: &str) -> Kind {
    let html = file.rsplit_once('.').is_some_and(|x| one_of(x.1, &["html", "htm", "xhtml"]));
    if html {
        Kind::Html
    } else {
        Kind::Md
    }
}

fn one_of(w: &str, l: &[&str]) -> bool {
    l.iter().any(|x| w.eq_ignore_ascii_case(x))
}

pub fn folder(file: &str) -> &str {
    file.rfind(['/', ':']).map_or("", |k| &file[..k + 1])
}

/// Reads a document's text; how long it is.
pub fn read(shell: &Shell, file: &str, to: &mut [u8]) -> Option<usize> {
    if crate::office::known(shell, file).is_some() {
        return crate::office::read_md(shell, file, to);
    }
    let n = shell.read_all(file, to);
    if n.is_none() {
        crate::no_file(file);
    }
    n
}

/// Writes a text from `from` (a folder) as `file`, by its ending.
fn write_file(shell: &Shell, file: &str, text: &[u8], from: &str) -> bool {
    if crate::office::kind(file).is_some() {
        crate::office::write_from(shell, file, text, from)
    } else {
        shell.put(file, text)
    }
}

/// Reads, changes and writes a document; says when it could not.
pub fn change(shell: &Shell, file: &str, f: impl FnOnce(&mut Text) -> bool) -> bool {
    if kind_of(file) == Kind::Html {
        println!(
            "{}",
            tr("QUILL: to nije za HTML (sačuvaj kao .odt ili .md).", "QUILL: not for HTML (save as .odt or .md).")
        );
        return false;
    }
    let Some(mut m) = Moment::new(ROOM) else { return false };
    let Some(n) = read(shell, file, &mut m) else { return false };
    if core::str::from_utf8(&m[..n]).is_err() {
        println!("{}: {}", file, tr("nije tekst u UTF-8.", "is not UTF-8 text."));
        return false;
    }
    let mut t = Text { b: &mut m, n, at: 0, kind: Kind::Md };
    if !f(&mut t) {
        return false;
    }
    let n = t.n;
    write_file(shell, file, &m[..n], folder(file))
}

/// The document laid out on paper, for `f`.
pub fn laid<R>(shell: &Shell, file: &str, f: impl FnOnce(&Set) -> R) -> Option<R> {
    let mut m = Moment::new(ROOM)?;
    let n = read(shell, file, &mut m)?;
    let t = core::str::from_utf8(&m[..n]).ok()?;
    if !quillfont::ready(shell) {
        println!("{}", tr("QUILL: fontova nema na BOOT:.", "QUILL: the fonts are not on BOOT:."));
        return None;
    }
    let r = f(&Set::new(t, kind_of(file), shell, folder(file)));
    crate::quillpics::forget();
    quillfont::closed();
    Some(r)
}

/// `name` with another ending.
pub fn renamed(file: &str, ext: &str) -> Txt {
    let mut t = Txt::new();
    let dot = file.rfind('.').filter(|&d| !file[d..].contains(['/', ':'])).unwrap_or(file.len());
    t.push(&file[..dot]);
    t.push(ext);
    t
}

/// `QUILL FONTS <file>` (step 1688): the fonts it names, and what stands
/// in for those that are not here.
fn fonts_of(shell: &Shell, file: &str) -> bool {
    let done = laid(shell, file, |s| {
        for n in quillfont::named(s.t, &s.sheet) {
            let why = n.why.text();
            let as_ = quillfont::names()[n.family as usize].as_str();
            if n.why == quillfont::Why::Here {
                println!("  {}: {}", n.name.as_str(), tr(why.0, why.1));
            } else {
                println!("  {} -> {}: {}", n.name.as_str(), as_, tr(why.0, why.1));
            }
        }
    });
    done.is_some()
}

/// `QUILL FONTS INSTEAD "Calibri" "Roboto"|OFF`.
fn instead(shell: &Shell, name: Option<&str>, to: Option<&str>) -> bool {
    let (Some(name), Some(to)) = (name, to) else {
        println!("QUILL FONTS INSTEAD \"Calibri\" \"Roboto\"|OFF");
        return true;
    };
    if quillfont::ready(shell) {
        let family = quillfont::names().iter().position(|n| n.as_str().eq_ignore_ascii_case(to));
        if family.is_none() && !one_of(to, &["off", "ne"]) {
            println!("{}: {}", to, tr("tog fonta nema ovde.", "that font is not here."));
            crate::scripts::set_rc(10);
        } else {
            quillfont::instead(name, family);
            match family {
                Some(_) => println!("{} {}: {}", tr("Umesto", "In place of"), name, to),
                None => println!("{}: {}", name, tr("Neo opet bira sam.", "Neo picks by itself again.")),
            }
        }
        quillfont::closed();
    }
    true
}

/// One of the words above; false: not one of them.
pub fn command(shell: &mut Shell, first: &str, rest: &str) -> bool {
    let is = |a: &str, b: &str| first.eq_ignore_ascii_case(a) || first.eq_ignore_ascii_case(b);
    let mut w = Words(rest);
    if is("show", "slajdovi") || is("slides", "prezentacija") {
        // Step 1690.
        crate::quillshow::command(shell, rest);
    } else if is("nav", "navigacija") {
        // Step 1679.
        crate::quillnav::dos(shell, rest);
    } else if is("preview", "pregled") {
        // Step 1681.
        crate::quillbrush::preview_dos(rest);
    } else if is("do", "uradi") {
        // Step 1682.
        crate::quilltell::dos(shell, rest);
    } else if is("brush", "cetkica") {
        crate::quillbrush::brush_dos(shell, rest);
    } else if is("start", "pocetak") {
        // Step 1680.
        crate::quillstart::dos(shell, rest);
    } else if is("fonts", "fontovi") {
        match w.next() {
            Some(x) if one_of(x, &["instead", "umesto"]) => return instead(shell, w.next(), w.next()),
            Some(file) => return fonts_of(shell, file),
            None => {}
        }
        if quillfont::ready(shell) {
            for r in quillfont::rows() {
                let g = quillfont::GROUPS[(r & 7) as usize % quillfont::GROUPS.len()];
                if r & quillfont::GROUP != 0 {
                    println!("{}:", tr(g.0, g.1));
                } else {
                    println!("  {}", quillfont::names()[*r as usize].as_str());
                }
            }
            println!(
                "  {}",
                tr(
                    "Svoje .ttf fajlove stavi u DH0:Fonts/. Za Calibri, Cambria, Times i Arial stoji sličan font.",
                    "Put your own .ttf files in DH0:Fonts/. A like font stands in for Calibri, Cambria, Times and Arial."
                )
            );
            quillfont::closed();
        }
    } else if is("font", "font") {
        let (Some(file), Some(name)) = (w.next(), w.next()) else {
            println!("QUILL FONT <{}> \"<font>\" [<{}>]", tr("fajl", "file"), tr("veličina", "size"));
            return true;
        };
        let size = w.next().and_then(rich::decimal).map(|v| v / 50);
        let known = quillfont::ready(shell) && quillfont::stand_in(name).is_none();
        let like = quillfont::stand_in(name).unwrap_or("");
        let done = change(shell, file, |t| {
            style(t, Style::Normal, &|a| {
                a.push("font=\"");
                a.push(name);
                a.push("\"");
                if let Some(s) = size {
                    a.push(" size=");
                    rich::hundredths(s as i32 * 50, &mut |x| a.push(x));
                }
            })
        });
        if done {
            println!("{} {}: {}", tr("Font teksta u", "The font of the text in"), file, name);
            if !known {
                println!("  {} {}", tr("Nema ga ovde; prikazuje se kao", "It is not here; shown as"), like);
            }
        }
        quillfont::closed();
    } else if is("style", "stil") {
        style_command(shell, rest);
    } else if is("page", "strana") {
        page(shell, rest);
    } else if is("table", "tabela") {
        let file = w.next().unwrap_or("");
        let size = w.next().and_then(|s| s.split_once(['x', 'X']));
        let size = size.and_then(|(r, c)| Some((r.parse::<usize>().ok()?, c.parse::<usize>().ok()?)));
        match size.filter(|s| (1..=50).contains(&s.0) && (1..=12).contains(&s.1)) {
            Some((r, c)) => {
                if change(shell, file, |t| {
                    t.at = t.n;
                    t.table(r, c)
                }) {
                    println!(
                        "{} {} x {} {} {}",
                        tr("Tabela", "A table of"),
                        r,
                        c,
                        tr("na kraju", "at the end of"),
                        file
                    );
                }
            }
            None => println!("QUILL TABLE <{}> 3x4  ({})", tr("fajl", "file"), tr("redova x kolona", "rows x columns")),
        }
    } else if is("count", "broji") {
        let Some(file) = w.next() else {
            println!("QUILL COUNT <{}>", tr("fajl", "file"));
            return true;
        };
        laid(shell, file, |s| {
            let n = crate::quilldo::count(s.t, true, None);
            let pages = s.pages();
            println!("{} {}", tr("Brojanje:", "Counting:"), file);
            println!("  {} {}", tr("strana", "pages"), pages);
            println!("  {} {}", tr("reči", "words"), n[1]);
            println!("  {} {}", tr("znakova sa razmacima", "characters with spaces"), n[2]);
            println!("  {} {}", tr("znakova bez razmaka", "characters without spaces"), n[3]);
            println!("  {} {}", tr("pasusa", "paragraphs"), n[4]);
        });
    } else if is("stats", "stanje") {
        stats(shell, w.next());
    } else if is("keys", "tasteri") {
        // Step 1662.
        crate::quillkeys::dos(shell, rest);
    } else if is("bar", "traka") {
        // Step 1675.
        crate::quilltabs::dos(rest);
    } else if is("zoom", "velicina") {
        // Step 1678.
        crate::quillsheet::zoom_dos(rest);
    } else if is("paper", "papir") {
        crate::quillsheet::paper_dos(rest);
    } else if is("minibar", "malatraka") {
        // Step 1677.
        crate::quillmini::dos(rest);
    } else if is("panel", "panel") {
        // Step 1676.
        crate::quillside::dos(rest);
    } else if is("fix", "ispravljac") {
        // Step 1663.
        crate::quillfix::dos(shell, rest);
    } else if is("macro", "makro") {
        // Step 1666.
        if let Some(file) = crate::quillmacro::dos(shell, rest) {
            crate::quillwin::open(shell, file, None);
        }
    } else if is("phrase", "fraza") || is("phrases", "fraze") {
        // Step 1664.
        crate::quillphrase::dos(shell, rest);
    } else if is("codes", "oznake") {
        // Step 1661.
        let word = w.next().unwrap_or("");
        if !crate::quillcodes::setting(word) {
            laid(shell, word, |s| crate::quillcodes::print(s.t, s.kind));
        }
    } else if is("print", "stampaj") {
        print(shell, rest);
    } else if is("templates", "sabloni") {
        for t in &crate::quilltemplates::ALL {
            println!("  {:<12} {}", t.word[(crate::dos_lang() < 2) as usize], tr(t.sr, t.en));
        }
        println!("  QUILL NEW TEMPLATE <{}> [<{}>]", tr("ime", "name"), tr("fajl.odt", "file.odt"));
        let (names, n) = mine(shell);
        names[..n].iter().for_each(|f| println!("  {}{}", MINE, f.as_str()));
    } else if let (true, Some(file), Some("as" | "AS" | "As" | "kao" | "KAO")) =
        (is("save", "sacuvaj"), w.next(), w.next())
    {
        let what = w.next().unwrap_or("");
        save_as(shell, file, what, w.next());
    } else if is("new", "nov")
        && Words(rest).next().is_some_and(|t| t.eq_ignore_ascii_case("template") || t.eq_ignore_ascii_case("sablon"))
    {
        let mut w = Words(rest);
        let word = w.nth(1).unwrap_or("");
        from_template(shell, word, w.next());
    } else {
        return false;
    }
    true
}

/// Step 1660: how big a document is and how long Quill works on it; with
/// no file, a book of 300 pages made for the measurement.
fn stats(shell: &Shell, file: Option<&str>) {
    use crate::quillbig::MAX;
    let Some(s) = crate::quillbig::stats(shell, file) else {
        println!("{}", tr("QUILL STATS: nije izmereno.", "QUILL STATS: not measured."));
        return;
    };
    println!(
        "{} {}",
        tr("Dokument:", "Document:"),
        file.unwrap_or(tr("probna knjiga", "a book for the test").as_str())
    );
    let row = |sr, en, n: u32| println!("  {} {}", tr(sr, en), n);
    row("strana", "pages", s.pages as u32);
    row("reči", "words", s.n[0]);
    row("znakova sa razmacima", "characters with spaces", s.n[1]);
    row("pasusa", "paragraphs", s.n[3]);
    println!(
        "  {} {} KB {} {} KB ({}: {})",
        tr("tekst", "text"),
        s.text.div_ceil(1024),
        tr("od najviše", "of at most"),
        MAX >> 10,
        tr("delova", "parts"),
        s.parts
    );
    let names = [
        ("čitanje", "reading"),
        ("sečenje na delove", "cutting into parts"),
        ("prva strana", "the first page"),
        ("brojanje reči", "counting words"),
        ("ostale strane, kad ne kucaš", "the other pages, while you do not type"),
    ];
    for ((sr, en), ms) in names.iter().zip(s.ms) {
        println!("  {} {} ms", tr(sr, en), ms);
    }
    let lim = crate::usable::budget("quill_ms").unwrap_or(1000);
    println!(
        "{} {} ms  {} {} ms",
        tr("Otvaranje:", "Opening:"),
        s.open(),
        if s.open() as u64 > lim { tr("PREKO granice", "OVER the limit") } else { tr("u granici", "within") },
        lim
    );
}

/// The owner's own templates, and the most shown.
pub const MINE: &str = "DH0:Templates/";
pub const OWN: usize = 8;

/// Their file names.
pub fn mine(shell: &Shell) -> ([Txt; OWN], usize) {
    let (mut t, mut n) = ([Txt::new(); OWN], 0);
    crate::bridges::each_file(shell, MINE, &mut |f| {
        if n < OWN && (crate::office::kind(f).is_some() || kind_of(f) == Kind::Md && f.ends_with(".md")) {
            t[n].push(f);
            n += 1;
        }
    });
    (t, n)
}

/// A new document from one of them, in `folder` or as `file`.
pub fn from_mine(shell: &Shell, name: &str, folder: &str, file: Option<&str>) -> Option<Txt> {
    let mut m = Moment::new(ROOM)?;
    let mut path = Txt::new();
    path.push(MINE);
    path.push(name);
    let n = read(shell, path.as_str(), &mut m)?;
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "odt"));
    for i in 1..100 {
        let mut to = Txt::new();
        if let Some(f) = file {
            to.push(f);
        } else {
            to.push(if folder.is_empty() { "DH0:" } else { folder });
            to.push(stem);
            if i > 1 {
                let _ = write!(to, "-{}", i);
            }
            to.push(".");
            to.push(ext);
            if shell.open(to.as_str()).map(|h| crate::close_after(h, ())).is_some() {
                continue;
            }
        }
        return write_file(shell, to.as_str(), &m[..n], MINE).then_some(to);
    }
    None
}

/// The document as a template of the owner's: `name`, or as the file is
/// called. The words about it.
pub fn save_template(shell: &Shell, file: &str, text: &[u8], name: Option<&str>) -> Txt {
    let own = &file[folder(file).len()..];
    let mut to = Txt::new();
    to.push(MINE);
    to.push(name.unwrap_or(own.rsplit_once('.').map_or(own, |x| x.0)));
    to.push(".odt");
    let mut t = Txt::new();
    if write_file(shell, to.as_str(), text, folder(file)) {
        t.push(tr("Šablon: ", "Template: ").as_str());
        t.push(to.as_str());
    } else {
        t.push(tr("Šablon nije sačuvan.", "The template was not saved.").as_str());
    }
    t
}

fn from_template(shell: &mut Shell, word: &str, file: Option<&str>) {
    let made = if let Some(k) = crate::quilltemplates::named(word) {
        match file {
            None => crate::quill::from_template(shell, k, ""),
            Some(f) => {
                let Some(mut m) = Moment::new(ROOM) else { return };
                let n = crate::quilltemplates::write(k, &mut m);
                let mut t = Txt::new();
                t.push(f);
                write_file(shell, f, &m[..n], "").then_some(t)
            }
        }
    } else {
        // One of your own, by its file's name.
        let (names, n) = mine(shell);
        let fits = |f: &&Txt| {
            let f = f.as_str();
            f.rsplit_once('.').map_or(f, |x| x.0).eq_ignore_ascii_case(word) || f.eq_ignore_ascii_case(word)
        };
        let Some(own) = names[..n].iter().find(fits) else {
            println!(
                "{}: {}",
                word,
                tr("nema tog šablona (QUILL TEMPLATES ih nabraja).", "no such template (QUILL TEMPLATES lists them).")
            );
            return;
        };
        from_mine(shell, own.as_str(), "", file)
    };
    if let Some(t) = made {
        println!("{} {}", tr("Nov dokument:", "New document:"), t.as_str());
    }
}

/// `QUILL SAVE <file> AS ODT|DOCX|MD [name]`, `… AS TEMPLATE [name]`.
fn save_as(shell: &Shell, file: &str, what: &str, name: Option<&str>) {
    let Some(mut m) = Moment::new(ROOM) else { return };
    let Some(n) = read(shell, file, &mut m) else { return };
    if one_of(what, &["template", "sablon"]) {
        println!("{}", save_template(shell, file, &m[..n], name).as_str());
        return;
    }
    if !one_of(what, &["odt", "docx", "md"]) {
        println!("QUILL SAVE <{}> AS ODT|DOCX|MD|TEMPLATE [<{}>]", tr("fajl", "file"), tr("ime", "name"));
        return;
    }
    let mut ext = Txt::new();
    ext.push(".");
    what.bytes().for_each(|b| ext.push(core::str::from_utf8(&[b.to_ascii_lowercase()]).unwrap_or("")));
    let own = renamed(file, ext.as_str());
    let to = name.unwrap_or(own.as_str());
    if write_file(shell, to, &m[..n], folder(file)) {
        println!("{} {}", tr("Sačuvano kao", "Saved as"), to);
    }
}

/// Puts `more` into the document's own line for a style.
fn style(t: &mut Text, st: Style, more: &dyn Fn(&mut Txt)) -> bool {
    let mut key = Txt::new();
    key.push("style.");
    key.push(st.key());
    let mut add = Txt::new();
    more(&mut add);
    let mut line = Txt::new();
    {
        let old = rich::setting(t.text(), key.as_str()).and_then(rich::Attrs::parse).unwrap_or_default();
        let Some(new) = rich::Attrs::parse(add.as_str()) else { return false };
        old.over(&new).write(&mut |s| line.push(s));
    }
    t.set_setting(key.as_str(), line.as_str())
}

fn style_command(shell: &mut Shell, rest: &str) {
    let mut w = Words(rest);
    let Some(file) = w.next() else {
        println!(
            "QUILL STYLE <{}> TEXT|TITLE|H1|H2|H3|QUOTE|NOTE|CODE size=20 color=#2040a0 .b .center",
            tr("fajl", "file")
        );
        println!(
            "QUILL STYLE <{}> SET <{}>   QUILL STYLE DEFAULT <{}>",
            tr("fajl", "file"),
            tr("skup", "set"),
            tr("skup", "set")
        );
        for (k, s) in SETS.iter().enumerate() {
            println!("  {}. {}{}", k + 1, tr(s.0, s.1), if k == quillstyle::usual() { " *" } else { "" });
        }
        return;
    };
    let which = w.next().unwrap_or("");
    let no_set = || {
        println!(
            "{}: {}",
            which,
            tr("nema tog skupa (QUILL STYLE ih nabraja).", "no such set (QUILL STYLE lists them).")
        )
    };
    if file.eq_ignore_ascii_case("default") || file.eq_ignore_ascii_case("obicno") {
        let Some(k) = quillstyle::set_named(which) else { return no_set() };
        crate::looks::keep("quillset", SETS[k].1);
        println!(
            "{} {}",
            tr("Dokumenti bez svojih stilova:", "Documents without styles of their own:"),
            tr(SETS[k].0, SETS[k].1)
        );
        return;
    }
    if which.eq_ignore_ascii_case("set") || which.eq_ignore_ascii_case("skup") {
        let name = w.next().unwrap_or("");
        let Some(k) = quillstyle::set_named(name) else {
            println!(
                "{}: {}",
                name,
                tr("nema tog skupa (QUILL STYLE ih nabraja).", "no such set (QUILL STYLE lists them).")
            );
            return;
        };
        if change(shell, file, |t| quillstyle::write_set(t, k)) {
            println!("{}: {} {}", file, tr("skup stilova", "the style set"), tr(SETS[k].0, SETS[k].1));
        }
        return;
    }
    let st = Style::from_key(which).or(match which.as_bytes().first() {
        Some(b't' | b'T') if which.len() == 4 || which.eq_ignore_ascii_case("tekst") => Some(Style::Normal),
        _ => None,
    });
    let more = w.0.trim();
    match st {
        Some(st) if rich::Attrs::parse(more).is_some() => {
            if change(shell, file, |t| style(t, st, &|a| a.push(more))) {
                let k = STYLES.iter().position(|s| *s == st).unwrap_or(0);
                println!("{}: {} · {}", file, tr(NAMES[k].0, NAMES[k].1), more);
            }
        }
        _ => println!("QUILL STYLE <{}> H1 font=\"PT Sans\" size=20 color=#2040a0 .b .center", tr("fajl", "file")),
    }
}

fn page(shell: &mut Shell, rest: &str) {
    let mut w = Words(rest);
    let Some(file) = w.next() else {
        println!(
            "QUILL PAGE <{}> [A4|A5|LETTER] [PORTRAIT|LANDSCAPE] [MARGINS 2.5 [2 2.5 3]] [HEADER \"a | b | c\"] [FOOTER \"…\"] [FIRST CLEAN|SAME]",
            tr("fajl", "file")
        );
        return;
    };
    let mut any = false;
    let done = change(shell, file, |t| {
        let mut ok = true;
        while let Some(x) = w.next() {
            let is = |a: &str, b: &str| x.eq_ignore_ascii_case(a) || x.eq_ignore_ascii_case(b);
            any = true;
            if let Some(s) = rich::SIZES.iter().find(|s| s.0.eq_ignore_ascii_case(x)) {
                ok &= crate::quilldo::set_page(t, Some(s.0), None);
            } else if is("portrait", "uspravno") {
                ok &= crate::quilldo::set_page(t, None, Some(false));
            } else if is("landscape", "polozeno") {
                ok &= crate::quilldo::set_page(t, None, Some(true));
            } else if is("margins", "margine") {
                // One to four lengths, centimetres when not said.
                let mut m = [0i32; 4];
                let mut n = 0;
                loop {
                    let keep = w.0;
                    let v = w.next().filter(|_| n < 4).and_then(|v| {
                        rich::decimal(v).map(|c| (c as i32 * 1440 + 127) / 254).or(rich::length(v).map(|l| l as i32))
                    });
                    match v {
                        Some(v) => {
                            m[n] = v;
                            n += 1;
                        }
                        None => {
                            w.0 = keep;
                            break;
                        }
                    }
                }
                let m = match n {
                    0 => return false,
                    1 => [m[0]; 4],
                    2 => [m[0], m[1], m[0], m[1]],
                    3 => [m[0], m[1], m[2], m[1]],
                    _ => m,
                };
                ok &= quillstyle::margins(t, m);
            } else if is("header", "zaglavlje") {
                ok &= t.set_setting("header", w.next().unwrap_or(""));
            } else if is("footer", "podnozje") {
                ok &= t.set_setting("footer", w.next().unwrap_or(""));
            } else if is("first", "prva") {
                let clean = w.next().is_some_and(|v| one_of(v, &["clean", "cista"]));
                ok &= t.set_setting("first-page", if clean { "clean" } else { "" });
            } else {
                println!("QUILL PAGE: {}?", x);
                return false;
            }
        }
        ok && any
    });
    if done || !any {
        laid(shell, file, |s| {
            let p = &s.paper;
            let cm = |v: i32| {
                let mut t = Txt::new();
                rich::hundredths((v * 254 + 720) / 1440, &mut |x| t.push(x));
                t
            };
            println!(
                "{}: {} {}, {} {} / {} / {} / {} cm, {} {}",
                file,
                rich::SIZES[p.size()].0,
                if p.landscape() { tr("položeno", "landscape") } else { tr("uspravno", "portrait") },
                tr("margine", "margins"),
                cm(p.top),
                cm(p.right),
                cm(p.bottom),
                cm(p.left),
                tr("strana", "pages"),
                s.pages()
            );
            for (n, v) in [(tr("zaglavlje", "header"), p.header), (tr("podnožje", "footer"), p.footer)] {
                if !v.is_empty() {
                    println!("  {}: {}", n, v);
                }
            }
        });
    }
}

fn print(shell: &mut Shell, rest: &str) {
    let mut w = Words(rest);
    let Some(file) = w.next() else {
        println!("QUILL PRINT <{}> [PAGES 1-3] [600] [TO <{}.pcl>]", tr("fajl", "file"), tr("fajl", "file"));
        return;
    };
    let (mut from, mut to, mut dpi) = (1, 999, 300);
    let mut out = renamed(file, ".pcl");
    while let Some(x) = w.next() {
        let is = |a: &str, b: &str| x.eq_ignore_ascii_case(a) || x.eq_ignore_ascii_case(b);
        if is("pages", "strane") {
            let v = w.next().unwrap_or("1");
            let (a, b) = v.split_once('-').unwrap_or((v, v));
            from = a.parse().unwrap_or(1);
            to = b.parse().unwrap_or(999);
        } else if is("to", "u") {
            out = Txt::new();
            out.push(w.next().unwrap_or("RAM:out.pcl"));
        } else if x == "600" {
            dpi = 600;
        }
    }
    let r = laid(shell, file, |s| crate::quillout::print(s, out.as_str(), from, to, dpi)).flatten();
    println!("{}", said(r, out.as_str(), true).as_str());
}

/// The words about a job or a PDF that was made.
pub fn said(r: Option<(i32, usize)>, out: &str, job: bool) -> Txt {
    let mut t = Txt::new();
    match r {
        Some((pages, n)) => {
            let what = if job { tr("Posao za štampač:", "Printer job:") } else { tr("PDF:", "PDF:") };
            let _ = write!(
                t,
                "{} {} ({} {}, {} KB)",
                what.as_str(),
                out,
                tr("strana", "pages").as_str(),
                pages,
                n.div_ceil(1024)
            );
        }
        None => {
            t.push(tr("Nije napravljeno: ", "Not made: ").as_str());
            t.push(out);
        }
    }
    t
}

/// `QUILL EXPORT … PDF`: the page view's own PDF.
pub fn pdf(shell: &Shell, file: &str, out: &str) -> Option<(i32, usize)> {
    laid(shell, file, |s| crate::quillout::pdf(s, out)).flatten()
}

/// The form *Print* of the window: a PDF, or a job at 300 or 600 dpi.
pub fn from_window(shell: &Shell, file: &str, text: &[u8], (from, to, job): (i32, i32, i32)) -> Txt {
    let Ok(t) = core::str::from_utf8(text) else { return Txt::new() };
    let s = Set::new(t, kind_of(file), shell, folder(file));
    if job == 0 {
        let out = renamed(file, ".pdf");
        said(crate::quillout::pdf(&s, out.as_str()), out.as_str(), false)
    } else {
        let out = renamed(file, ".pcl");
        said(crate::quillout::print(&s, out.as_str(), from, to, if job == 1 { 300 } else { 600 }), out.as_str(), true)
    }
}

/// Whether the text has more than Markdown's own marks: fonts, colours,
/// paragraphs, the page (step 1600).
pub fn formatted(t: &str) -> bool {
    if rich::front(t).1 > 0 {
        return true;
    }
    let mut found = false;
    neo_page::blocks(t, Kind::Md, &mut |b| {
        if found {
            return;
        }
        found = !neo_page::attrs(t, Kind::Md, b).is_empty();
        if !found && !b.what.is_object() {
            neo_page::letters(t, Kind::Md, b, &mut |l| found |= !l.look.rich(t).is_empty());
        }
    });
    found
}
