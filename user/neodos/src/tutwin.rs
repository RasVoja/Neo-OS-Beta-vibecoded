//! The lessons in a window (step 1434 first part, round 81; the owner,
//! 26 December 2026: *"all Neo DOS tutorials should also exist in a GUI
//! version, say Help menu › Tutorials, with references to them in the
//! help and the user guide"*). `LESSONS` (SR `LEKCIJE`) or Help ›
//! Lessons: a list of the lessons; Enter (or a click) shows one, step by
//! step, with the same words as `LEARN <program>`; P starts the program
//! to try the steps in it; Esc goes back to the list, and closes.
//!
//! End user: every lesson is one click from the Help menu, no command to
//! remember. Power user: the steps are the very same text as `LEARN`, so
//! the window and Neo DOS never differ.
//!
//! Inspired by: the Amiga's *Workbench tutorial* disks (Commodore, 1985),
//! Apple Guide's coach marks (System 7.5, 1994), GNOME Tour (2021).

use crate::ctxrun::{row, Ctx, Row};
use crate::manview::{Chapter, Pair};
use crate::{tr, Txt};
use neo_gfx::{Event, Window};
use neo_rt::println;

const W: i32 = 640;
const H: i32 = 400;
const BACK: u32 = 0xDDE3EA;
const PANEL: u32 = 0xF6F6F2;
const ACCENT: u32 = 0x2F6FB0;
const INK: u32 = 0x202020;
const MUTED: u32 = 0x707070;

const QUILL: Chapter = Chapter {
    title: ("Lekcija: Pero za pet minuta", "Lesson: Quill in five minutes"),
    sections: &[
        (("Koraci (vežba je RAM:vezba.md)", "Steps (the practice copy is RAM:vezba.md)"), &crate::quillhelp::STEPS),
        (
            ("Isto u Neo DOS-u", "The same in Neo DOS"),
            &[(
                "UCI PERO, pa UCI PERO PROVERI posle svakog koraka.",
                "LEARN QUILL, then LEARN QUILL CHECK after every step.",
            )],
        ),
    ],
};
const MUSIC: Chapter = Chapter {
    title: ("Lekcija: moj prvi čoček", "Lesson: my first čoček"),
    sections: &[
        (("Koraci", "Steps"), &crate::production::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI PRODUKCIJA.", "LEARN PRODUCTION.")]),
    ],
};
const CATCH: Chapter = Chapter {
    title: ("Lekcija: moj prvi snimak", "Lesson: my first recording"),
    sections: &[
        (("Koraci", "Steps"), &crate::catcher::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI CATCHER.", "LEARN CATCHER.")]),
    ],
};
const SNAPS: Chapter = Chapter {
    title: ("Lekcija: moj prvi crtani", "Lesson: my first cartoon"),
    sections: &[
        (("Koraci", "Steps"), &crate::snapwin::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI SNAPS.", "LEARN SNAPS.")]),
    ],
};
const CASE: Chapter = Chapter {
    title: ("Lekcija: kofer sa starog računara", "Lesson: a suitcase from the old computer"),
    sections: &[
        (("Koraci", "Steps"), &crate::suitcase::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI KOFER.", "LEARN SUITCASE.")]),
    ],
};
const BLUE: Chapter = Chapter {
    title: ("Lekcija: miš i tastatura bez kabla", "Lesson: a mouse and keyboard without a cable"),
    sections: &[
        (("Koraci", "Steps"), &crate::bluetooth::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI BLUETOOTH.", "LEARN BLUETOOTH.")]),
    ],
};
const PHONE: Chapter = Chapter {
    title: ("Lekcija: slika sa telefona", "Lesson: a picture from the phone"),
    sections: &[
        (("Koraci", "Steps"), &crate::bluetooth::PHONE_LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI TELEFON.", "LEARN PHONE.")]),
    ],
};
const OLD: Chapter = Chapter {
    title: ("Lekcija: stari tekst opet čitljiv", "Lesson: an old text readable again"),
    sections: &[
        (("Koraci", "Steps"), &crate::oldtext::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI STARAPISMA.", "LEARN CHARSET.")]),
    ],
};
const FORMATS: Chapter = Chapter {
    title: ("Lekcija: stari dokument u Peru", "Lesson: an old document in Quill"),
    sections: &[
        (("Koraci", "Steps"), &crate::formats::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI FORMATI.", "LEARN FILTERS.")]),
    ],
};
const SLIDES: Chapter = Chapter {
    title: ("Lekcija: prvi slajdovi", "Lesson: first slides"),
    sections: &[
        (("Koraci", "Steps"), &crate::quillshow::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI SLAJDOVI.", "LEARN SLIDES.")]),
    ],
};
const CHARTS: Chapter = Chapter {
    title: ("Lekcija: prvi grafikon", "Lesson: a first chart"),
    sections: &[
        (("Koraci", "Steps"), &crate::quillchart::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI GRAFIKON.", "LEARN CHART.")]),
    ],
};
const FILM: Chapter = Chapter {
    title: ("Lekcija: prvi film za tri minuta", "Lesson: a first film in three minutes"),
    sections: &[
        (("Koraci", "Steps"), &crate::neofilm::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI FILM.", "LEARN FILM.")]),
    ],
};
const GRAM: Chapter = Chapter {
    title: ("Lekcija: Hi Fi Sound Box", "Lesson: Hi Fi Sound Box"),
    sections: &[
        (("Koraci", "Steps"), &crate::gramwin::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI SOUNDBOX.", "LEARN SOUNDBOX.")]),
    ],
};
const ROOM: Chapter = Chapter {
    title: ("Lekcija: Soba za dva minuta", "Lesson: the Room in two minutes"),
    sections: &[
        (("Koraci", "Steps"), &crate::room::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI SOBA.", "LEARN ROOM.")]),
    ],
};
const SOUNDS: Chapter = Chapter {
    title: ("Lekcija: moj prvi zvuk", "Lesson: my first sound"),
    sections: &[
        (("Koraci", "Steps"), &crate::soundedit::LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI ZVUCNIFONT.", "LEARN SOUNDFONT.")]),
    ],
};

const RADIO: Chapter = Chapter {
    title: ("Lekcija: radio", "Lesson: the radio"),
    sections: &[
        (("Koraci", "Steps"), &crate::gramwin::RADIO_LESSON),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("UCI SOUNDBOX.", "LEARN SOUNDBOX.")]),
    ],
};
const FIRST: Chapter = Chapter {
    title: ("Lekcija: prvi koraci", "Lesson: first steps"),
    sections: &[
        (
            ("Koraci", "Steps"),
            &[
                (
                    "1/2: Dijana pokazuje sto na šest strana; Dalje ide na sledeću. Isto: Neo meni › Prvi koraci.",
                    "1/2: Dijana shows the desk in six pages; Next goes on. The same: Neo menu › First steps.",
                ),
                (
                    "2/2: Na poslednjoj strani izaberi odakle dolaziš (Windows, Mac, Linux): tri saveta za tebe.",
                    "2/2: On the last page choose where you come from (Windows, Mac, Linux): three tips for you.",
                ),
            ],
        ),
        (("Isto u Neo DOS-u", "The same in Neo DOS"), &[("TOUR.", "TOUR.")]),
    ],
};

/// How the card sees that a step is done (step 1434).
#[derive(Clone, Copy, PartialEq)]
pub enum Check {
    /// It leaves no file: the person says so.
    See,
    /// Quill's own check of step n (`LEARN QUILL CHECK`).
    Quill(usize),
    /// A file with this ending in this folder, written during the step.
    New(&'static str, &'static str),
    /// A file with this ending in this folder.
    There(&'static str, &'static str),
}

pub struct Lesson {
    /// The word after LEARN (SR UCI), and the tick's name in ENVARC:lessons.
    pub key: Pair,
    pub chapter: &'static Chapter,
    pub line: Pair,
    /// What P and the card's *Open* start.
    pub cmd: &'static str,
    /// One for each step; none is `See`.
    pub checks: &'static [Check],
}

use Check::{New, Quill, See, There};

/// The lessons, in the order of the list.
pub static LESSONS: [Lesson; 17] = [
    Lesson {
        key: ("PRVI", "FIRST"),
        chapter: &FIRST,
        line: ("Prvi koraci: sto, meni, Traka", "First steps: the desk, the menu, the Bar"),
        cmd: "tour",
        checks: &[],
    },
    Lesson {
        key: ("PERO", "QUILL"),
        chapter: &QUILL,
        line: ("Pero: naslov, lista, istaknuta reč, link", "Quill: a heading, a list, a strong word, a link"),
        cmd: "quill open ram:vezba.md",
        checks: &[Quill(0), Quill(1), Quill(2), Quill(3), Quill(4)],
    },
    Lesson {
        key: ("FILM", "FILM"),
        chapter: &FILM,
        line: ("NeoFilm: prvi film sa naslovom i muzikom", "NeoFilm: a first film with a title and music"),
        cmd: "film",
        checks: &[There("DH0:Videos/titles/", ".ass"), See, See, See, New("DH0:Videos/", ".mlt")],
    },
    Lesson {
        key: ("SOUNDBOX", "SOUNDBOX"),
        chapter: &GRAM,
        line: ("Hi Fi Sound Box: zvuci, pesma, pauza, mesto", "Hi Fi Sound Box: sounds, a track, pause, the place"),
        cmd: "soundbox",
        checks: &[There("DH0:Music/", ".wav"), See, See, See],
    },
    Lesson {
        key: ("RADIO", "RADIO"),
        chapter: &RADIO,
        line: ("Radio: stanica, jačina, moje stanice", "Radio: a station, the volume, my stations"),
        cmd: "radio",
        checks: &[],
    },
    Lesson {
        key: ("PRODUKCIJA", "PRODUCTION"),
        chapter: &MUSIC,
        line: ("Produkcija: moj prvi čoček", "Production: my first čoček"),
        cmd: "production demo",
        checks: &[See, See, See, See, New("DH0:Music/", ".mid")],
    },
    Lesson {
        key: ("CATCHER", "CATCHER"),
        chapter: &CATCH,
        line: ("Sonic Catcher: moj prvi snimak", "Sonic Catcher: my first recording"),
        cmd: "catch",
        checks: &[See, See, New("DH0:Music/", ".wav"), New("DH0:Music/", ".wav"), See],
    },
    Lesson {
        key: ("SNAPS", "SNAPS"),
        chapter: &SNAPS,
        line: ("Snaps: moj prvi crtani", "Snaps: my first cartoon"),
        cmd: "snaps",
        checks: &[
            See,
            New("DH0:Documents/Snaps/", ".jpg"),
            See,
            See,
            New("DH0:Documents/Snaps/", ".avi"),
            New("DH0:Documents/Snaps/", ".jpg"),
        ],
    },
    Lesson {
        key: ("KOFER", "SUITCASE"),
        chapter: &CASE,
        line: ("Kofer: navike sa starog računara", "Suitcase: habits from the old computer"),
        cmd: "suitcase",
        checks: &[See, See, See, See],
    },
    Lesson {
        key: ("BLUETOOTH", "BLUETOOTH"),
        chapter: &BLUE,
        line: ("Bluetooth: miš i tastatura bez kabla", "Bluetooth: a mouse and keyboard without a cable"),
        cmd: "bluetooth",
        checks: &[See, See, See, See],
    },
    Lesson {
        key: ("TELEFON", "PHONE"),
        chapter: &PHONE,
        line: ("Telefon: slika preko Bluetooth-a", "Phone: a picture over Bluetooth"),
        cmd: "bluetooth",
        checks: &[See, See, See, See],
    },
    Lesson {
        key: ("STARAPISMA", "CHARSET"),
        chapter: &OLD,
        line: ("Stara pisma: tekst opet čitljiv", "Old letters: a text readable again"),
        cmd: "charset",
        checks: &[See, See, See],
    },
    Lesson {
        key: ("FORMATI", "FILTERS"),
        chapter: &FORMATS,
        line: ("Formati: stari dokument u Peru", "Formats: an old document in Quill"),
        cmd: "filters",
        checks: &[See, See, See],
    },
    Lesson {
        key: ("SLAJDOVI", "SLIDES"),
        chapter: &SLIDES,
        line: ("Slajdovi: dokument pred razredom", "Slides: a document before the class"),
        cmd: "quill",
        checks: &[See, See, See],
    },
    Lesson {
        key: ("GRAFIKON", "CHART"),
        chapter: &CHARTS,
        line: ("Grafikon: pita od tri broja", "Chart: a pie from three numbers"),
        cmd: "chart",
        checks: &[See, See, See],
    },
    Lesson {
        key: ("SOBA", "ROOM"),
        chapter: &ROOM,
        line: ("Soba 2.5D: predmeti, sveska, nazad na sto", "The 2.5D Room: objects, a notebook, back to the desk"),
        cmd: "room",
        checks: &[],
    },
    Lesson {
        key: ("ZVUCNIFONT", "SOUNDFONT"),
        chapter: &SOUNDS,
        line: ("Zvučni font: trenutak, nota, moj zvuk", "Sound font: a moment, a note, my own sound"),
        cmd: "soundfont edit",
        checks: &[See, See, See, New("DH0:sounds/", "font.txt")],
    },
];

/// The lesson of a word after LEARN, in both languages.
pub fn find(word: &str) -> Option<usize> {
    let other = [
        ("neofilm", "FILM"),
        ("gramophone", "SOUNDBOX"),
        ("gramofon", "SOUNDBOX"),
        ("catch", "CATCHER"),
        ("uhvati", "CATCHER"),
        ("plavizub", "BLUETOOTH"),
        ("snimke", "SNAPS"),
        ("snimci", "SNAPS"),
        ("tour", "FIRST"),
    ];
    let w = other.iter().find(|(a, _)| word.eq_ignore_ascii_case(a)).map_or(word, |(_, b)| b);
    LESSONS.iter().position(|l| w.eq_ignore_ascii_case(l.key.0) || w.eq_ignore_ascii_case(l.key.1))
}

/// LEARN with nothing after it: the list, with the finished ones ticked.
pub fn list() {
    println!(
        "{}",
        tr(
            "UCI <program>: lekcija; UCI <program> PROZOR: kartica pored programa; LEKCIJE: spisak u prozoru.",
            "LEARN <program>: a lesson; LEARN <program> WINDOW: a card beside the program; LESSONS: the list in a window."
        )
    );
    for l in &LESSONS {
        let tick = if crate::lessoncard::ticked(l.key.1) { "[x]" } else { "[ ]" };
        println!("  {} {:<11} {}", tick, tr(l.key.0, l.key.1).as_str(), tr(l.line.0, l.line.1).as_str());
    }
}

/// Opens the card for lesson `k`; gives the program to start, for Neo DOS
/// to run. Without a desk it says how to go on.
pub fn with_card(k: usize) -> Option<Txt> {
    if !crate::lessoncard::open(k) {
        println!(
            "{}",
            tr(
                "Kartica lekcije treba radni sto; bez njega: UCI <program>.",
                "The lesson card needs the desk; without it: LEARN <program>."
            )
        );
        return None;
    }
    println!(
        "{}",
        tr(
            "Lekcija je u kartici desno; program se otvara.",
            "The lesson is in the card on the right; the program opens."
        )
    );
    let mut cmd = Txt::new();
    cmd.push(LESSONS[k].cmd);
    Some(cmd)
}

fn draw_list(win: &Window, sel: usize) {
    let c = &win.canvas;
    c.rect(0, 0, W, H, BACK);
    c.rect(24, 20, W - 48, H - 40, PANEL);
    c.frame(24, 20, W - 48, H - 40, ACCENT);
    c.text(36, 30, tr("Lekcije: izaberi jednu", "Lessons: choose one").as_str(), 1, ACCENT);
    for (k, l) in LESSONS.iter().enumerate() {
        let y = 52 + k as i32 * ROW;
        if k == sel {
            c.rect(32, y - 4, W - 64, ROW - 1, 0xC8DAEE);
        }
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}. ", k + 1));
        t.push(tr(l.line.0, l.line.1).as_str());
        c.text(40, y, t.as_str(), 1, INK);
        if crate::lessoncard::ticked(l.key.1) {
            // A tick for a lesson finished once.
            for i in 0..4 {
                c.rect(W - 64 + i, y + 7 + i, 2, 3, 0x1E7A34);
            }
            for i in 0..8 {
                c.rect(W - 60 + i, y + 10 - i, 2, 3, 0x1E7A34);
            }
        }
    }
    c.text(
        36,
        H - 40,
        tr(
            "Strelice i Enter (ili klik) otvaraju lekciju; Esc zatvara.",
            "Arrows and Enter (or a click) open a lesson; Esc closes.",
        )
        .as_str(),
        1,
        MUTED,
    );
    let _ = win.drawn();
}

fn draw_lesson(win: &Window, k: usize, top: usize) -> usize {
    let c = &win.canvas;
    c.rect(0, 0, W, H, BACK);
    let top = crate::manview::draw(c, W, H, LESSONS[k].chapter, top, (BACK, PANEL, ACCENT, INK, MUTED));
    c.rect(36, H - 58, W - 72, 16, PANEL);
    c.text(
        36,
        H - 58,
        tr(
            "P: probaj, kartica stoji pored programa · Esc: nazad na listu",
            "P: try it, a card stands beside the program · Esc: back to the list",
        )
        .as_str(),
        1,
        ACCENT,
    );
    let _ = win.drawn();
    top
}

const LIST_MENU: [Row; 3] = [
    row("Otvori lekciju", "Open the lesson", ("Enter", "Enter"), b"\r"),
    row("Probaj odmah u programu", "Try it in the program", ("P", "P"), b"\rp").under(),
    row("Zatvori", "Close", ("Esc", "Esc"), b"\x1b"),
];
const LESSON_MENU: [Row; 3] = [
    row("Probaj u programu", "Try it in the program", ("P", "P"), b"p"),
    row("Sledeća strana", "Next page", ("Razmak", "Space"), b" ").under(),
    row("Nazad na listu", "Back to the list", ("Esc", "Esc"), b"\x1b"),
];

/// One lesson's line in the list: as many as there are must fit above the
/// last line of the window.
const ROW: i32 = {
    let r = (H - 94) / LESSONS.len() as i32;
    if r < 28 {
        r
    } else {
        28
    }
};
const _: () = assert!(ROW >= 18);

/// `LEARN <program>` for the lessons that are only in the window's list:
/// the steps as text. Whether there is such a lesson.
pub fn say(name: &str) -> bool {
    let Some(l) = LESSONS.iter().find(|l| l.key.0.eq_ignore_ascii_case(name) || l.key.1.eq_ignore_ascii_case(name))
    else {
        return false;
    };
    println!("{}", tr(l.chapter.title.0, l.chapter.title.1));
    if let Some((_, steps)) = l.chapter.sections.first() {
        for (k, s) in steps.iter().enumerate() {
            println!("  {}. {}", k + 1, tr(s.0, s.1));
        }
    }
    true
}

/// LESSONS (LEKCIJE): the window. Returns the program to start when P
/// was pressed, for Neo DOS to run.
pub fn open() -> Option<Txt> {
    crate::drawer::close_window();
    crate::lessoncard::close();
    let name = if crate::dos_lang() >= 2 { "Lekcije" } else { "Lessons" };
    let Ok(win) = Window::open(name, W, H) else {
        println!(
            "{}",
            tr(
                "LEKCIJE trebaju radni sto; u Neo DOS-u: UCI <program>.",
                "LESSONS needs the desk; in Neo DOS: LEARN <program>."
            )
        );
        return None;
    };
    println!(
        "{}",
        tr(
            "Lekcije u prozoru: Enter otvara, P probaj u programu, Esc nazad.",
            "Lessons in a window: Enter opens, P tries it in the program, Esc back."
        )
    );
    let (mut sel, mut open, mut top) = (0usize, None::<usize>, 0usize);
    let mut esc = 0u8;
    let mut ctx = Ctx::with_help("lessons", (W, H));
    draw_list(&win, sel);
    loop {
        let mut redraw = false;
        let mut start = None;
        while let Some(e) = ctx.next(&win) {
            redraw = true;
            let took = ctx.table(&e, (W, H), |_, y| {
                if open.is_some() {
                    return (&LESSON_MENU, !0);
                }
                let k = (y - 48).div_euclid(ROW);
                if (0..LESSONS.len() as i32).contains(&k) {
                    sel = k as usize;
                }
                (&LIST_MENU, !0)
            });
            if took {
                continue;
            }
            match e {
                Event::Quit => {
                    let _ = win.close();
                    return None;
                }
                Event::Key(0x1B) if esc == 0 => esc = 1,
                Event::Key(b'[') if esc == 1 => esc = 2,
                Event::Key(k) if esc == 2 => {
                    esc = 0;
                    match (k, open) {
                        (b'A', None) => {
                            if sel == 0 {
                                crate::soundfont::haptic();
                            }
                            sel = sel.saturating_sub(1)
                        }
                        (b'B', None) => {
                            if sel + 1 == LESSONS.len() {
                                crate::soundfont::haptic();
                            }
                            sel = (sel + 1).min(LESSONS.len() - 1)
                        }
                        (b'A', Some(_)) => top = top.saturating_sub(1),
                        (b'B', Some(_)) => top += 1,
                        _ => {}
                    }
                }
                Event::Key(b'\r' | b'\n') if open.is_none() => {
                    open = Some(sel);
                    top = 0;
                }
                Event::Key(k @ b'1'..=b'9') if open.is_none() => {
                    sel = (k - b'1') as usize;
                    open = Some(sel);
                    top = 0;
                }
                Event::Key(b' ') if open.is_some() => top += crate::manview::page(H),
                Event::Key(b'p' | b'P') if open.is_some() => start = open,
                Event::Click { x, y, .. } if open.is_none() => {
                    let k = (y - 48).div_euclid(ROW);
                    if (0..LESSONS.len() as i32).contains(&k) && (32..W - 32).contains(&x) {
                        if k as usize == sel {
                            open = Some(sel);
                            top = 0;
                        } else {
                            sel = k as usize;
                        }
                    }
                }
                Event::Wheel(n) | Event::WheelLines(n) if open.is_some() => {
                    top = if n > 0 { top.saturating_sub(3) } else { top + 3 };
                }
                _ => esc = 0,
            }
        }
        redraw |= ctx.settle();
        if esc == 1 {
            // A lone Esc: back to the list, or close.
            esc = 0;
            if open.take().is_none() {
                let _ = win.close();
                return None;
            }
        }
        if let Some(k) = start {
            let _ = win.close();
            return with_card(k);
        }
        if redraw {
            match open {
                Some(k) => top = draw_lesson(&win, k, top),
                None => draw_list(&win, sel),
            }
            if ctx.at.is_some() {
                ctx.paint(
                    &win,
                    &neo_gfx::ctxmenu::Colors { page: PANEL, ink: INK, muted: MUTED, accent: ACCENT, line: 0xC4CCD4 },
                );
                let _ = win.drawn();
            }
        }
        neo_rt::sleep(1);
    }
}
