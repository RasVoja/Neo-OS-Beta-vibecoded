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

/// The lessons: their chapter, the line in the list and what P starts.
const LESSONS: [(&Chapter, Pair, &str); 7] = [
    (
        &QUILL,
        ("Pero: naslov, lista, istaknuta reč, link", "Quill: a heading, a list, a strong word, a link"),
        "quill open ram:vezba.md",
    ),
    (&FILM, ("NeoFilm: prvi film sa naslovom i muzikom", "NeoFilm: a first film with a title and music"), "film"),
    (
        &GRAM,
        ("Hi Fi Sound Box: zvuci, pesma, pauza, mesto", "Hi Fi Sound Box: sounds, a track, pause, the place"),
        "soundbox",
    ),
    (&MUSIC, ("Produkcija: moj prvi čoček", "Production: my first čoček"), "production demo"),
    (&CATCH, ("Sonic Catcher: moj prvi snimak", "Sonic Catcher: my first recording"), "catch"),
    (
        &ROOM,
        ("Soba 2.5D: predmeti, sveska, nazad na sto", "The 2.5D Room: objects, a notebook, back to the desk"),
        "room",
    ),
    (
        &SOUNDS,
        ("Zvučni font: trenutak, nota, moj zvuk", "Sound font: a moment, a note, my own sound"),
        "soundfont edit",
    ),
];

fn draw_list(win: &Window, sel: usize) {
    let c = &win.canvas;
    c.rect(0, 0, W, H, BACK);
    c.rect(24, 20, W - 48, H - 40, PANEL);
    c.frame(24, 20, W - 48, H - 40, ACCENT);
    c.text(36, 30, tr("Lekcije: izaberi jednu", "Lessons: choose one").as_str(), 1, ACCENT);
    for (k, (_, line, _)) in LESSONS.iter().enumerate() {
        let y = 60 + k as i32 * 28;
        if k == sel {
            c.rect(32, y - 4, W - 64, 24, 0xC8DAEE);
        }
        let mut t = Txt::new();
        let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}. ", k + 1));
        t.push(tr(line.0, line.1).as_str());
        c.text(40, y, t.as_str(), 1, INK);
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
    let top = crate::manview::draw(c, W, H, LESSONS[k].0, top, (BACK, PANEL, ACCENT, INK, MUTED));
    c.rect(36, H - 58, W - 72, 16, PANEL);
    c.text(
        36,
        H - 58,
        tr("P: probaj u programu · Esc: nazad na listu", "P: try it in the program · Esc: back to the list").as_str(),
        1,
        ACCENT,
    );
    let _ = win.drawn();
    top
}

/// LESSONS (LEKCIJE): the window. Returns the program to start when P
/// was pressed, for Neo DOS to run.
pub fn open() -> Option<Txt> {
    crate::drawer::close_window();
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
    draw_list(&win, sel);
    loop {
        let mut redraw = false;
        let mut start = None;
        while let Some(e) = win.poll().ok().flatten() {
            redraw = true;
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
                Event::Key(k @ b'1'..=b'4') if open.is_none() => {
                    sel = (k - b'1') as usize;
                    open = Some(sel);
                    top = 0;
                }
                Event::Key(b' ') if open.is_some() => top += crate::manview::page(H),
                Event::Key(b'p' | b'P') if open.is_some() => start = open,
                Event::Click { x, y, .. } if open.is_none() => {
                    let k = (y - 56).div_euclid(28);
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
            let mut cmd = Txt::new();
            cmd.push(LESSONS[k].2);
            return Some(cmd);
        }
        if redraw {
            match open {
                Some(k) => top = draw_lesson(&win, k, top),
                None => draw_list(&win, sel),
            }
        }
        neo_rt::sleep(1);
    }
}
