//! Quill's manual and lessons, in the same round as the program (the rule
//! at the top of ROADMAP-1.0):
//!
//! - Step 735, Quill part: `MANUAL QUILL` (SR `PRIRUCNIK PERO`) prints the
//!   chapter: the user guide (the tasks) and the reference (every command,
//!   key and mark). The same text is `docs/manual/QUILL.md` and
//!   `QUILL.sr.md`, for HTML and PDF.
//! - Step 737, Quill part: `LEARN QUILL` (SR `UCI PERO`) is a lesson in
//!   four steps on a practice copy (`RAM:vezba.md`, nothing real is
//!   touched). Each step says what to do; `LEARN QUILL CHECK` looks at the
//!   file and says if it is done, then gives the next step. The last card,
//!   *Under the hood*, shows the same from Neo DOS.
//!
//! End user: one lesson, one chapter. Power user: the reference part.
//!
//! Inspired by: Apple Guide coach marks (System 7.5, 1994), AmigaGuide
//! (1992), vimtutor (1991); Serbian angle: the step-by-step pages of
//! *Računari u vašoj kući* (Galaksija, 1984).

use crate::{tr, Shell};
use core::sync::atomic::{AtomicU8, Ordering};
use neo_rt::println;

type Pair = (&'static str, &'static str);

const GUIDE: [Pair; 8] = [
    (
        "Pero je program za pisanje: običan tekst (.txt), Markdown (.md) i HTML (.html). Režim dolazi od imena fajla.",
        "Quill is the writing program: plain text (.txt), Markdown (.md) and HTML (.html). The mode comes from the file's name.",
    ),
    (
        "Nov dokument: Neo meni › Programi › Pero, ili PERO OTVORI DH0:Documents/pismo.md. Fajl koji ne postoji nastaje pri čuvanju.",
        "A new document: Neo menu › Programs › Quill, or QUILL OPEN DH0:Documents/letter.md. A file that does not exist is made when it is saved.",
    ),
    (
        "Pisanje: Markdown i HTML se vide kao odštampani: jako je jako, naslovi su veći, tabele i slike su kao na papiru. Kucaj tu; Enter je nov pasus. Srpska slova rade sa srpskim rasporedom.",
        "Writing: Markdown and HTML look as printed: bold is bold, headings are bigger, tables and pictures are as on paper. Type there; Enter starts a paragraph. Serbian letters work with the Serbian layout.",
    ),
    (
        "Stil: obeleži reči pa klikni B, I, S ili <> na traci; Tekst, H1 do H3, lista, citat i kod menjaju ceo pasus. Tabela, Slika i crta se stavljaju ispod. U tabeli Tab ide u sledeće polje.",
        "Style: mark words, then click B, I, S or <> on the strip; Text, H1 to H3, a list, a quote and code change the whole paragraph. Table, Picture and the line go below. In a table Tab goes to the next cell.",
    ),
    (
        "F5 pokazuje oznake (Markdown ili HTML) i nazad: u svakom redu osim onog sa kursorom oznake se ne vide; naslovi su u boji, stavke imaju tačku, **jako** i [linkovi] su istaknuti.",
        "F5 shows the marks (Markdown or HTML) and back: on every line but the cursor's the marks are hidden; headings are in colour, items have a bullet, **bold** and [links] stand out.",
    ),
    (
        "Čuvanje: Ctrl+S, ili Esc, koji čuva izmene i zatvara prozor. Ništa se ne gubi.",
        "Saving: Ctrl+S, or Esc, which saves the changes and closes the window. Nothing is lost.",
    ),
    (
        "Izvoz: PERO IZVEZI pismo.md PDF (ili HTML, EPUB). PDF je A4, spreman za štampu; EPUB čita svaki čitač knjiga.",
        "Export: QUILL EXPORT letter.md PDF (or HTML, EPUB). The PDF is A4, ready to print; any e-book reader reads the EPUB.",
    ),
    (
        "Brzo pisanje bez imena: PERO PIŠI <tekst> čuva u DH0:Documents/ sa imenom iz prvog reda.",
        "Quick writing without a name: QUILL WRITE <text> keeps it in DH0:Documents/, named from the first line.",
    ),
];

const REFERENCE: [Pair; 31] = [
    ("QUILL OPEN <fajl> [WYSIWYG|MARKS]  prozor za pisanje", "QUILL OPEN <file> [WYSIWYG|MARKS]  the writing window"),
    (
        "QUILL PRINTED <fajl>    šta je na strani, i sivi okviri",
        "QUILL PRINTED <file>    what is on the page, and grey boxes",
    ),
    ("MENU SET QUILLVIEW OFF  Pero otvara sa oznakama", "MENU SET QUILLVIEW OFF  Quill opens with the marks"),
    ("QUILL NEW <fajl>        nov prazan dokument", "QUILL NEW <file>        a new empty document"),
    ("QUILL VIEW <fajl>       Markdown prikazan u Neo DOS-u", "QUILL VIEW <file>       Markdown shown in Neo DOS"),
    (
        "QUILL MODE <fajl> TEXT|MARKDOWN|HTML   u drugi režim",
        "QUILL MODE <file> TEXT|MARKDOWN|HTML   into another mode",
    ),
    ("QUILL EXPORT <fajl> HTML|EPUB|PDF [TO <izlaz>]", "QUILL EXPORT <file> HTML|EPUB|PDF [TO <out>]"),
    (
        "QUILL LETTER, MAIL, MAP, WRITE   dopis, .eml, mapa, brzo pisanje",
        "QUILL LETTER, MAIL, MAP, WRITE   letter, .eml, map, quick writing",
    ),
    ("Strelice, Home, End     kursor", "Arrows, Home, End       the cursor"),
    ("Backspace               briše slovo pre kursora", "Backspace               deletes the letter before the cursor"),
    (
        "Tab                     sledeće polje, dublja stavka, 4 razmaka",
        "Tab                     next cell, deeper item, 4 spaces",
    ),
    (
        "F5, F6                  kao odštampano ili oznake; traka stilova",
        "F5, F6                  as printed or marks; the style strip",
    ),
    (
        "Delete, Page Up, Page Down  briše napred, strana gore, dole",
        "Delete, Page Up, Page Down  deletes ahead, a page up, down",
    ),
    ("Ctrl+S / Esc            čuva / čuva i zatvara", "Ctrl+S / Esc            saves / saves and closes"),
    ("F3, F4                  otvori, sačuvaj kao", "F3, F4                  open, save as"),
    ("Dugmad gore             isto što i tasteri", "Buttons on top          the same as the keys"),
    ("F1                      tasteri u prozoru", "F1                      the keys, in the window"),
    ("Shift+strelice, Ctrl+A  označi, označi sve", "Shift+arrows, Ctrl+A    select, select all"),
    ("Ctrl+C, Ctrl+X, Ctrl+V  kopiraj, iseci, nalepi", "Ctrl+C, Ctrl+X, Ctrl+V  copy, cut, paste"),
    (
        "Ctrl+U, Ctrl+R, Ctrl+F, Ctrl+G  poništi, vrati, traži, sledeće",
        "Ctrl+U, Ctrl+R, Ctrl+F, Ctrl+G  undo, redo, find, next",
    ),
    ("U traženju: Tab zameni sa, Enter zameni, Ctrl+A sve", "In find: Tab replace with, Enter replace, Ctrl+A all"),
    (
        "Ctrl+strelice, klik, Shift+klik  po rečima, kursor, oznaka",
        "Ctrl+arrows, click, Shift+click  by words, cursor, mark",
    ),
    ("Ctrl+E, Ctrl+O          izvoz (P, E, H), naslovi", "Ctrl+E, Ctrl+O          export (P, E, H), headings"),
    ("Ctrl+B, Ctrl+I, Ctrl+K  jako, kurziv, link", "Ctrl+B, Ctrl+I, Ctrl+K  bold, italics, link"),
    (
        "Ctrl+T, Ctrl+N, Ctrl+P  sadržaj, fusnota, znakovi („ ” – …)",
        "Ctrl+T, Ctrl+N, Ctrl+P  contents, footnote, symbols („ ” – …)",
    ),
    ("F7                      ispravi reč sa crvenim tačkama", "F7                      fixes a word with red dots"),
    (
        "F8                      ključne rečenice, rokovi, srodni fajlovi",
        "F8                      key sentences, deadlines, related files",
    ),
    ("Desni klik, Shift+F10   meni za mesto klika", "Right click, Shift+F10  the menu for the place clicked"),
    ("# , ## , ###            naslov, podnaslov", "# , ## , ###            heading, sub-heading"),
    ("- ili *, >              stavka, citat", "- or *, >               item, quote"),
    ("**jako**, [tekst](adr.) jako, link", "**bold**, [text](addr.) bold, link"),
];

/// `MANUAL QUILL`: the chapter (user guide, then reference).
pub fn manual() {
    println!("{}", tr("Pero · priručnik", "Quill · manual"));
    println!("{}", tr("Vodič za korisnika", "User guide"));
    for (k, p) in GUIDE.iter().enumerate() {
        print_wrapped(k + 1, tr(p.0, p.1).as_str());
    }
    println!("{}", tr("Referenca", "Reference"));
    for p in REFERENCE.iter() {
        println!("  {}", tr(p.0, p.1).as_str());
    }
    println!(
        "{}",
        tr(
            "Lekcija: UCI PERO. Kratka pomoć: F1 u prozoru ili HELP QUILL.",
            "A lesson: LEARN QUILL. Short help: F1 in the window or HELP QUILL."
        )
    );
}

fn print_wrapped(n: usize, text: &str) {
    let mut line = neo_rt::lang::Txt::new();
    let mut first = true;
    let mut used = 0;
    for word in text.split(' ') {
        let wl = word.chars().count();
        if used + wl + 1 > 74 && used > 0 {
            if first {
                head(n, line.as_str());
            } else {
                println!("     {}", line.as_str());
            }
            first = false;
            line = neo_rt::lang::Txt::new();
            used = 0;
        }
        if used > 0 {
            line.push(" ");
            used += 1;
        }
        line.push(word);
        used += wl;
    }
    if first {
        head(n, line.as_str());
    } else {
        println!("     {}", line.as_str());
    }
}

/// The first line of a wrapped paragraph: numbered, or (n = 0) not.
fn head(n: usize, s: &str) {
    if n == 0 {
        println!("  {}", s);
    } else {
        println!("  {}. {}", n, s);
    }
}

/// The chapter for the manual inside Quill's window (F2, round 42).
pub(crate) const CHAPTER: crate::manview::Chapter = crate::manview::Chapter {
    title: ("Pero · priručnik (F2)", "Quill · manual (F2)"),
    sections: &[
        (("Vodič za korisnika", "User guide"), &GUIDE),
        (("Referenca", "Reference"), &REFERENCE),
        (("Lekcija: Pero za pet minuta", "Lesson: Quill in five minutes"), &STEPS),
    ],
};

const PRACTICE: &str = "RAM:vezba.md";

/// Which step of the lesson is next (0 = not started).
static STEP: AtomicU8 = AtomicU8::new(0);

pub(crate) const STEPS: [Pair; 4] = [
    (
        "1/4: Otvori vežbu: PERO OTVORI RAM:vezba.md. Klikni H1 na traci (ili kucaj # i razmak) i napiši naslov. Esc čuva i zatvara.",
        "1/4: Open the practice copy: QUILL OPEN RAM:vezba.md. Click H1 on the strip (or type # and a space) and write a heading. Esc saves and closes.",
    ),
    (
        "2/4: Otvori je opet i dodaj dve stavke: Enter posle naslova, dugme · na traci, pa Enter između stavki. F5 pokazuje oznake u fajlu.",
        "2/4: Open it again and add two items: Enter after the heading, the · button on the strip, then Enter between them. F5 shows the marks in the file.",
    ),
    (
        "3/4: Istakni jednu reč: obeleži je (Shift i strelice) pa klikni B. Sačuvaj sa Ctrl+S pa Esc.",
        "3/4: Make one word stand out: mark it (Shift and the arrows), then click B. Save with Ctrl+S, then Esc.",
    ),
    (
        "4/4: Izvezi u PDF: PERO IZVEZI RAM:vezba.md PDF.",
        "4/4: Export it to PDF: QUILL EXPORT RAM:vezba.md PDF.",
    ),
];

/// Is step `k` (0-based) done, looking at the practice file?
pub(crate) fn done(shell: &Shell, k: usize) -> bool {
    let mut buf = [0u8; 4096];
    if k == 3 {
        return shell.read_all("RAM:vezba.pdf", &mut buf).is_some_and(|n| n > 0);
    }
    let Some(n) = shell.read_all(PRACTICE, &mut buf) else {
        return false;
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    match k {
        0 => text.lines().next().is_some_and(|l| l.trim_start().starts_with("# ")),
        1 => {
            text.lines()
                .filter(|l| {
                    let t = l.trim_start();
                    t.starts_with("- ") || t.starts_with("* ")
                })
                .count()
                >= 2
        }
        _ => text.split("**").count() >= 3,
    }
}

/// `LEARN QUILL [CHECK|AGAIN]` (SR `UCI PERO [PROVERI|PONOVO]`).
pub fn learn(shell: &mut Shell, arg: &str) {
    let w = arg.split_whitespace().next().unwrap_or("");
    let is = |a: &str, b: &str| w.eq_ignore_ascii_case(a) || w.eq_ignore_ascii_case(b);
    if is("again", "ponovo") || STEP.load(Ordering::Relaxed) == 0 {
        STEP.store(1, Ordering::Relaxed);
        println!(
            "{}",
            tr(
                "Lekcija: Pero za pet minuta. Radiš na vežbi RAM:vezba.md; ništa pravo se ne dira.",
                "Lesson: Quill in five minutes. You work on the practice copy RAM:vezba.md; nothing real is touched."
            )
        );
        say_step(0);
        return;
    }
    let k = (STEP.load(Ordering::Relaxed) - 1) as usize;
    if k >= STEPS.len() {
        under_the_hood();
        return;
    }
    if is("check", "proveri") || w.is_empty() {
        if done(shell, k) {
            println!("{}", tr("Odlično, urađeno.", "Well done, that's it."));
            STEP.store(k as u8 + 2, Ordering::Relaxed);
            if k + 1 < STEPS.len() {
                say_step(k + 1);
            } else {
                under_the_hood();
            }
        } else {
            println!("{}", tr("Još nije; evo opet:", "Not yet; here it is again:"));
            say_step(k);
        }
    }
}

fn say_step(k: usize) {
    print_wrapped(0, tr(STEPS[k].0, STEPS[k].1).as_str());
    println!("{}", tr("   Kad uradiš: UCI PERO PROVERI.", "   When it is done: LEARN QUILL CHECK."));
}

fn under_the_hood() {
    println!("{}", tr("Ispod haube:", "Under the hood:"));
    println!(
        "{}",
        tr(
            "  Isto bez prozora: PERO VIEW RAM:vezba.md prikazuje ga; PERO MODE ... HTML pravi HTML; PERO IZVEZI ... EPUB pravi knjigu.",
            "  The same without a window: QUILL VIEW RAM:vezba.md shows it; QUILL MODE ... HTML makes HTML; QUILL EXPORT ... EPUB makes a book."
        )
    );
    println!(
        "{}",
        tr(
            "  Lekcija je gotova. UCI PERO PONOVO kreće iz početka.",
            "  The lesson is done. LEARN QUILL AGAIN starts over."
        )
    );
}
