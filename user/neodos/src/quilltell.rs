//! Tell Quill what you want (step 1682): Alt+Q, a few words in Serbian or
//! English, and the command, the setting or the place in Prefs is there.
//!
//! End user: Alt+Q, *margine*, Enter. A number goes with it: *font 14*,
//! *zum 150*. What is not a command can be looked for in the text.
//! Power user: `QUILL DO "<words>"` says what Quill would do and with
//! which key, and does a setting at once; with a file after it, the
//! document opens and the command runs. Act *tell* in `QUILL KEYS`.
//!
//! The words are Quill's own actions, their plain synonyms and the rows of
//! Prefs; the rule that compares them is `neo_ui::tell`, for every program.
//!
//! Inspired by: Word 2016's *Tell me*; LibreOffice's command search
//! (FLOSS, 2021); Neo's `DO` and Win+Space.

use crate::quillkeys::{self, Keys};
use crate::quillwin::{h, tr_static as say, w, LH};
use crate::shellbar::{face, tint};
use crate::{tr, Shell, Txt};
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
use neo_gfx::{Canvas, Event};
use neo_rt::println;
use neo_ui::tell;

/// More words for an action than its own two names, and for some that only
/// a later Neo does, why.
const MORE: [(&str, &str); 52] = [
    ("save", "snimi cuvaj keep store"),
    ("open", "fajl dokument ucitaj load file document"),
    ("saveas", "kopija preimenuj docx odt pdf word rename copy"),
    ("start", "novi pocetak skorasnji recent templates"),
    ("new", "sablon pismo dopis seminarski letter template"),
    ("print", "stampaj stampac printer pdf docx odt epub html izvezi"),
    ("quit", "kraj izlaz izadji exit end"),
    ("undo", "vrati nazad opozovi back"),
    ("redo", "ponovi opet again repeat"),
    ("all", "obelezi oznaci mark everything"),
    ("find", "trazi pretraga pronadji search look"),
    ("replace", "zamena promeni change substitute"),
    ("headings", "navigacija poglavlja strane navigation chapters outline pages"),
    ("bold", "masno debelo crno thick strong"),
    ("italics", "koso iskoseno slanted italic"),
    ("underline", "podvuci crta line"),
    ("strike", "precrtaj strikethrough cross"),
    ("super", "eksponent stepen gore power"),
    ("sub", "dole hemija low"),
    ("plain", "ocisti obrisi formatiranje clear remove formatting"),
    ("brush", "kopiraj format izgled painter format paint same"),
    ("font", "slova pismo tip typeface letters"),
    ("fonts", "nedostaje zamena missing"),
    ("size", "velicina fonta point pt tacaka veca manja font"),
    ("smaller", "smanji umanji shrink less"),
    ("larger", "povecaj uvecaj grow bigger more"),
    ("colour", "color crvena plava zelena red blue green"),
    ("marker", "istakni pozadina zuta highlight highlighter yellow"),
    ("style", "stilovi naslov naslovi citat styles heading quote title"),
    ("left", "poravnanje ravnanje align"),
    ("centre", "centriraj poravnanje center middle align"),
    ("right", "poravnanje ravnanje align"),
    ("justify", "poravnanje blok obostrano justify align both"),
    ("paragraph", "prored razmak redova uvlacenje tabulator indent line spacing tabs"),
    ("page", "margina format a4 a5 letter zaglavlje podnozje broj strane numeracija stranica polozeno uspravno portrait landscape orientation margin header footer number numbers numbering"),
    ("newpage", "prelom prekid break"),
    ("bullets", "nabrajanje spisak crtice bullet points"),
    ("numbers", "numeracija nabrajanje spisak numbering"),
    ("table", "tabele redovi kolone celije tables rows columns cells"),
    ("picture", "fotografija crtez umetni image photo insert"),
    ("chart", "dijagram pita stubovi linija graph pie bars"),
    ("link", "veza adresa hyperlink address web"),
    ("symbol", "simbol strelica navodnici crta euro specijalni special arrow quotes dash character"),
    ("footnote", "fusnote napomena endnote note reference"),
    ("contents", "sadrzaja pregled toc table"),
    ("view", "prikaz nacrt strana draft page view"),
    ("words", "broj reci karaktera strana count characters statistics"),
    ("fix", "pravopis greska provera spelling check error"),
    ("synonyms", "druga rec isto znacenje thesaurus meaning"),
    ("writing", "fokus ceo ekran mir focus full screen quiet"),
    ("slides", "prezentacija projektor presentation show powerpoint"),
    ("macro", "snimi ponavljaj automatski automation record"),
];

/// What Quill does not do yet: shown grey, with the reason.
const LATER: [(&str, &str, &str); 4] = [
    ("Dve kolone teksta", "Two columns of text", "kolone stubac novine columns newspaper"),
    ("Cirkularna pisma", "Form letters", "cirkularno adrese lista mail merge letters addresses"),
    ("Praćenje izmena", "Track changes", "izmene prati revizija changes review track"),
    ("Komentari sa strane", "Comments at the side", "komentar primedba comment remark"),
];

/// A choice of Quill's own and the command that makes it.
struct Choice(&'static str, &'static str, &'static str, &'static str);

const CHOICES: [Choice; 27] = [
    Choice("Hartija: bela", "Paper: white", "papir boja strane dan day", "paper white"),
    Choice("Hartija: krem", "Paper: cream", "papir boja strane topla warm", "paper cream"),
    Choice("Hartija: noćna", "Paper: night", "papir tamna mrak dark black", "paper night"),
    Choice("Sto: svetao", "Desk: light", "pozadina background", "paper desk light"),
    Choice("Sto: taman", "Desk: dark", "pozadina mrak background", "paper desk dark"),
    Choice("Strane jedna pored druge", "Pages side by side", "dve strane two", "zoom pair"),
    Choice("Veličina: širina prozora", "Zoom: the window's width", "zum uvecaj", "zoom width"),
    Choice("Veličina: cela strana", "Zoom: the whole page", "zum umanji", "zoom whole"),
    Choice("Veličina: 100 %", "Zoom: 100 %", "zum stvarna actual", "zoom 100"),
    Choice("Kartice sa dugmadima", "Tabs with buttons", "traka meni ribbon toolbar", "bar tabs"),
    Choice("Jedna traka dugmadi", "One strip of buttons", "kartice stara traka old toolbar", "bar strip"),
    Choice("Bez dugmadi", "No buttons", "sakrij traku kartice hide toolbar ribbon", "bar off"),
    Choice("Panel levo", "Panel on the left", "strana bok side", "panel left"),
    Choice("Panel desno", "Panel on the right", "strana bok side", "panel right"),
    Choice("Mala traka nad rečima: da", "Small bar over words: on", "obelezeno minibar", "minibar on"),
    Choice("Mala traka nad rečima: ne", "Small bar over words: off", "obelezeno iskljuci minibar", "minibar off"),
    Choice("Navigacija: naslovi", "Navigation: headings", "pored strane poglavlja", "nav headings"),
    Choice("Navigacija: slike strana", "Navigation: pages", "pored strane slicice thumbnails", "nav pages"),
    Choice("Navigacija: isključi", "Navigation: off", "sakrij hide", "nav off"),
    Choice("Izgled na tekstu pre izbora: da", "Live preview: on", "pregled proba try", "preview on"),
    Choice("Izgled na tekstu pre izbora: ne", "Live preview: off", "pregled iskljuci", "preview off"),
    Choice("Početni ekran: da", "Start screen: on", "sabloni skorasnji", "start on"),
    Choice("Početni ekran: ne", "Start screen: off", "sabloni iskljuci", "start off"),
    Choice("Tasteri kao u Word-u", "Keys as in Word", "precice set shortcuts", "keys word"),
    Choice("Tasteri kao u WordPerfect-u", "Keys as in WordPerfect", "precice set wp shortcuts", "keys wp"),
    Choice("Tasteri kao u QL Quill-u", "Keys as in QL Quill", "precice set shortcuts", "keys ql"),
    Choice("Tasteri Neo", "Keys of Neo", "precice set shortcuts", "keys neo"),
];

/// Shown before anything is typed.
const FIRST: [&str; 7] = ["page", "style", "picture", "chart", "slides", "replace", "print"];
const ROWS: usize = 7;
const ROW: i32 = 24;
const WIDE: i32 = 470;

/// What a number in the list of everything is.
#[derive(Clone, Copy)]
enum Is {
    Act(usize),
    Choice(usize),
    Later(usize),
    Pref(usize),
}

fn all() -> usize {
    quillkeys::count() + CHOICES.len() + LATER.len() + crate::prefs::count()
}

fn of(k: usize) -> Is {
    let (a, b) = (quillkeys::count(), CHOICES.len());
    match k {
        _ if k < a => Is::Act(k),
        _ if k < a + b => Is::Choice(k - a),
        _ if k < a + b + LATER.len() => Is::Later(k - a - b),
        _ => Is::Pref(k - a - b - LATER.len()),
    }
}

fn score(asked: &str, k: usize) -> u32 {
    match of(k) {
        Is::Act(k) => {
            let (id, sr, en) = quillkeys::nth(k);
            let more = MORE.iter().find(|m| m.0 == id).map_or("", |m| m.1);
            tell::score(asked, &[sr, en, more]) * 4
        }
        Is::Choice(k) => tell::score(asked, &[CHOICES[k].0, CHOICES[k].1, CHOICES[k].2]) * 3,
        Is::Later(k) => tell::score(asked, &[LATER[k].0, LATER[k].1, LATER[k].2]) * 3,
        // The desk's settings come after Quill's own things.
        Is::Pref(k) => {
            let (sr, en, words) = crate::prefs::nth(k);
            tell::score(asked, &[sr, en, words])
        }
    }
}

/// The words without the number that goes with them, and the number.
fn number(asked: &str) -> (Txt, Option<u32>) {
    let (mut t, mut n) = (Txt::new(), None);
    for w in asked.split_whitespace() {
        match w.trim_end_matches(['%', ',']).parse::<u32>() {
            Ok(v) if n.is_none() => n = Some(v),
            _ => {
                t.push(w);
                t.push(" ");
            }
        }
    }
    (t, n)
}

fn found(asked: &str, to: &mut [usize]) -> usize {
    let n = tell::best(all(), &mut |k| score(asked, k), to);
    let (words, num) = number(asked);
    if n > 0 || num.is_none() {
        return n;
    }
    // "font 14": only what takes a number.
    tell::best(
        all(),
        &mut |k| match of(k) {
            Is::Act(a) if quillkeys::nth(a).0 == "size" => score(words.as_str(), k),
            Is::Choice(c) if CHOICES[c].3 == "zoom 100" => score(words.as_str(), k),
            _ => 0,
        },
        to,
    )
}

/// What came of a key or a click.
pub enum Said {
    Stay,
    Close,
    /// These keys do it.
    Keys([u8; 40], usize),
    /// `QUILL <this>` does it.
    Run(Txt),
}

/// The field and its list.
pub struct Tell {
    text: Txt,
    hit: [usize; ROWS],
    n: usize,
    sel: usize,
    esc: u8,
    lead: u8,
}

fn frame() -> (i32, i32) {
    ((w() - WIDE) / 2, 54)
}

fn keys(parts: &[&[u8]]) -> Said {
    let (mut b, mut n) = ([0u8; 40], 0);
    for p in parts {
        let m = p.len().min(b.len() - n);
        b[n..n + m].copy_from_slice(&p[..m]);
        n += m;
    }
    Said::Keys(b, n)
}

impl Tell {
    pub fn new() -> Tell {
        let mut t = Tell { text: Txt::new(), hit: [0; ROWS], n: 0, sel: 0, esc: 0, lead: 0 };
        t.look();
        t
    }

    fn look(&mut self) {
        self.sel = 0;
        let t = self.text;
        let t = t.as_str().trim();
        if t.is_empty() {
            self.n = FIRST.len();
            for (h, f) in self.hit.iter_mut().zip(FIRST) {
                *h = quillkeys::place(f) as usize;
            }
        } else {
            self.n = found(t, &mut self.hit);
        }
    }

    /// The rows: what was found, then *find it in the text*.
    fn rows(&self) -> usize {
        self.n + !self.text.as_str().trim().is_empty() as usize
    }

    fn take(&mut self, k: usize) -> Said {
        let t = self.text;
        let t = t.as_str().trim();
        if k >= self.n {
            return if t.is_empty() { Said::Close } else { keys(&[b"\x06", &t.as_bytes()[..cut(t, 36)], b"\r"]) };
        }
        let num = number(t).1;
        let mut d = Txt::new();
        match of(self.hit[k]) {
            Is::Act(k) => {
                let (id, _, _) = quillkeys::nth(k);
                if let (Some(v), "size") = (num, id) {
                    let _ = core::fmt::Write::write_fmt(&mut d, format_args!("{v}\r"));
                }
                keys(&[quillkeys::action(id), d.as_str().as_bytes()])
            }
            Is::Choice(k) => {
                match num.filter(|_| CHOICES[k].3 == "zoom 100") {
                    Some(v) => {
                        let _ = core::fmt::Write::write_fmt(&mut d, format_args!("zoom {v}"));
                    }
                    None => d.push(CHOICES[k].3),
                }
                Said::Run(d)
            }
            Is::Later(_) => Said::Stay,
            Is::Pref(k) => {
                neo_rt::tell_desk(neo_rt::MENU_PREFS, 0, crate::prefs::hub_of(k) as u64 + 1);
                Said::Close
            }
        }
    }

    pub fn event(&mut self, e: &Event) -> Said {
        match *e {
            Event::Key(b) => return self.key(b),
            Event::Move { x, y } => {
                if let Some(k) = self.row(x, y) {
                    self.sel = k;
                }
            }
            Event::Wheel(s) | Event::WheelLines(s) => self.arrow(s < 0),
            Event::Click { x, y, .. } => {
                let (x0, y0) = frame();
                if let Some(k) = self.row(x, y) {
                    return self.take(k);
                }
                if !(x0..x0 + WIDE).contains(&x) || !(y0..y0 + 40).contains(&y) {
                    return Said::Close;
                }
            }
            _ => {}
        }
        Said::Stay
    }

    fn row(&self, x: i32, y: i32) -> Option<usize> {
        let (x0, y0) = frame();
        let k = (y - y0 - 40).div_euclid(ROW);
        ((x0..x0 + WIDE).contains(&x) && k >= 0 && (k as usize) < self.rows()).then_some(k as usize)
    }

    fn arrow(&mut self, down: bool) {
        let n = self.rows().max(1);
        self.sel = (self.sel + if down { 1 } else { n - 1 }) % n;
    }

    fn key(&mut self, b: u8) -> Said {
        match (core::mem::take(&mut self.esc), b) {
            (0, 0x1B) => self.esc = 1,
            (1, b'[' | b'O' | b'{') => self.esc = 2,
            (2, b'A') => self.arrow(false),
            (2, b'B') => self.arrow(true),
            (1.., _) => {}
            (_, b'\r' | b'\n') => return self.take(self.sel),
            (_, b'\t') => self.arrow(true),
            (_, 0x15) => {
                self.text = Txt::new();
                self.look();
            }
            (_, 0x08 | 0x7F) => {
                let t = self.text;
                let mut c = t.as_str().chars();
                c.next_back();
                self.text = Txt::new();
                self.text.push(c.as_str());
                self.look();
            }
            (_, 0xC0..) => self.lead = b,
            (_, 0x20..) => {
                let two = [core::mem::take(&mut self.lead), b];
                let s = if two[0] != 0 { &two[..] } else { &two[1..] };
                if self.text.as_str().len() < 60 {
                    self.text.push(core::str::from_utf8(s).unwrap_or(""));
                }
                self.look();
            }
            _ => {}
        }
        Said::Stay
    }

    /// Esc by itself.
    pub fn escape(&mut self) -> bool {
        core::mem::take(&mut self.esc) == 1
    }

    pub fn draw(&self, c: &Canvas, keys: &Keys) {
        let t = tint();
        let (x0, y0) = frame();
        let tall = 40 + self.rows() as i32 * ROW + 6 + if self.n == 0 { 20 } else { 0 };
        let tall = tall.min(h() - LH - y0);
        c.tint((x0 + 4, y0 + 4, WIDE, tall), (205, 205, 205));
        c.rect(x0, y0, WIDE, tall, 0xFFFFFF);
        c.frame(x0, y0, WIDE, tall, t.accent);
        face(c, "find", (x0 + 8, y0 + 8), &t);
        let words = self.text.as_str();
        if words.is_empty() {
            let s = say(
                "Šta hoćeš da uradiš? margine, font 14, slajdovi…",
                "What do you want to do? margins, font 14, slides…",
            );
            c.label(x0 + 38, y0 + 10, s, t.muted);
            c.rect(x0 + 35, y0 + 8, 2, 20, t.accent);
        } else {
            let x = c.label(x0 + 38, y0 + 10, words, t.ink);
            c.rect(x + 1, y0 + 8, 2, 20, t.accent);
        }
        c.rect(x0 + 8, y0 + 34, WIDE - 16, 1, t.line);
        for k in 0..self.rows() {
            let y = y0 + 40 + k as i32 * ROW;
            if k == self.sel {
                c.rect(x0 + 4, y, WIDE - 8, ROW, 0xDCE8F2);
            }
            let mut left = Txt::new();
            let mut right = Txt::new();
            let (mut ink, mut act) = (t.ink, "");
            let num = number(words).1;
            if k >= self.n {
                left.push(say("Nađi u tekstu: ", "Find in the text: "));
                left.push(words.trim());
                act = "find";
            } else {
                match of(self.hit[k]) {
                    Is::Act(a) => {
                        let (id, sr, en) = quillkeys::nth(a);
                        act = id;
                        left.push(say(sr, en));
                        if let (Some(v), "size") = (num, id) {
                            let _ = core::fmt::Write::write_fmt(&mut left, format_args!(": {v}"));
                        }
                        right = keys.shown(id);
                    }
                    Is::Choice(a) => {
                        match num.filter(|_| CHOICES[a].3 == "zoom 100") {
                            Some(v) => {
                                left.push(say("Veličina: ", "Zoom: "));
                                let _ = core::fmt::Write::write_fmt(&mut left, format_args!("{v} %"));
                            }
                            None => left.push(say(CHOICES[a].0, CHOICES[a].1)),
                        }
                        act = "panel";
                        right.push(say("podešavanje Pera", "a setting of Quill"));
                    }
                    Is::Later(a) => {
                        left.push(say(LATER[a].0, LATER[a].1));
                        right.push(say("stiže u Neo 1.1", "comes in Neo 1.1"));
                        ink = t.muted;
                    }
                    Is::Pref(a) => {
                        let (sr, en, _) = crate::prefs::nth(a);
                        left.push(say(sr, en));
                        act = "keys";
                        right.push(say("Podešavanja", "Prefs"));
                    }
                }
            }
            if !act.is_empty() {
                face(c, act, (x0 + 10, y + 2), &t);
            }
            let rw = neo_gfx::label_width(right.as_str());
            c.set_clip((x0 + 38, y, WIDE - 38 - rw - 24, ROW));
            c.label(x0 + 38, y + 4, left.as_str(), ink);
            c.clear_clip();
            c.label(x0 + WIDE - 12 - rw, y + 4, right.as_str(), t.muted);
        }
        if self.n == 0 {
            let s = say(
                "Nijedna komanda sa tim rečima; F1 je ceo priručnik.",
                "No command with those words; F1 is the whole manual.",
            );
            c.label(x0 + 12, y0 + 40 + self.rows() as i32 * ROW, s, t.muted);
        }
    }
}

/// At most `n` bytes of `t`, whole letters.
fn cut(t: &str, n: usize) -> usize {
    (0..=n.min(t.len())).rev().find(|k| t.is_char_boundary(*k)).unwrap_or(0)
}

/// The action `QUILL DO` left for the window, 255 none.
static LEFT: AtomicU8 = AtomicU8::new(u8::MAX);

/// What the window does when it has opened.
pub fn waits() -> &'static [u8] {
    match LEFT.swap(u8::MAX, Relaxed) {
        u8::MAX => b"",
        k => quillkeys::action(quillkeys::nth(k as usize).0),
    }
}

/// `QUILL DO "<words>" [file]` in Neo DOS.
pub fn dos(shell: &mut Shell, rest: &str) {
    let rest = rest.trim();
    let (asked, file) = match rest.strip_prefix('"').and_then(|r| r.split_once('"')) {
        Some((a, f)) => (a.trim(), f.trim()),
        None => (rest, ""),
    };
    if asked.is_empty() {
        println!("QUILL DO \"{}\" [<{}>]", tr("margine", "margins"), tr("fajl", "file"));
        return crate::scripts::set_rc(10);
    }
    let mut hit = [0; 5];
    let n = found(asked, &mut hit);
    if n == 0 {
        println!(
            "{}: {}",
            asked,
            tr("nijedna komanda Pera (QUILL KEYS ih nabraja).", "no command of Quill (QUILL KEYS lists them).")
        );
        return crate::scripts::set_rc(5);
    }
    if let Is::Choice(k) = of(hit[0]) {
        let cmd = CHOICES[k].3;
        println!("{}: QUILL {}", tr(CHOICES[k].0, CHOICES[k].1), cmd);
        let (a, b) = cmd.split_once(' ').unwrap_or((cmd, ""));
        crate::quillcmd::command(shell, a, b);
        return;
    }
    if let (Is::Act(k), false) = (of(hit[0]), file.is_empty()) {
        LEFT.store(k as u8, Relaxed);
        return crate::quillwin::open(shell, file, None);
    }
    let keys = Keys::new(shell);
    for k in &hit[..n] {
        match of(*k) {
            Is::Act(k) => {
                let (id, sr, en) = quillkeys::nth(k);
                println!("  {:<12} {}  {}", id, tr(sr, en), keys.shown(id).as_str());
            }
            Is::Choice(k) => println!("  {:<12} {}", CHOICES[k].3, tr(CHOICES[k].0, CHOICES[k].1)),
            Is::Later(k) => {
                println!("  {:<12} {} ({})", "-", tr(LATER[k].0, LATER[k].1), tr("stiže u Neo 1.1", "comes in Neo 1.1"))
            }
            Is::Pref(k) => {
                let (sr, en, _) = crate::prefs::nth(k);
                println!("  {:<12} {}", "PREFS", tr(sr, en));
            }
        }
    }
}
