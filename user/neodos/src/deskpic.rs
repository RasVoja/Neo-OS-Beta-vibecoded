//! DESKPIC (SR `SLIKASTOLA`, step 1563): a picture of your own on the desk.
//!
//! - `DESKPIC <file>`: a JPEG, PNG or QOI picture fills the desk; it is
//!   made at most 1920 dots wide or high and kept in `DH0:deskpic/`, so the
//!   file it came from may go away (a stick, the Windows disk).
//! - `DESKPIC FILL|WHOLE|OFF`: the whole desk (the edges may be cut), the
//!   whole picture, or the look's own background again.
//!
//! End user: Prefs › Look › Picture on the desk; the Drawer's right click.
//! Power user: ENVARC:deskpic is `fill`, `whole` or `off`.
//!
//! Inspired by: WBPattern (AmigaOS 3.0, 1992), wallpaper (Windows 3.0,
//! 1990), Desktop Patterns (Mac System 7.5, 1994).

use crate::production::{write, Big, NAME};
use crate::{quillpics, tr, Shell};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use neo_rt::println;

const KEPT: &str = "DH0:deskpic/picture.jpg";
const SIDE: usize = 1920;

/// 0 none, 1 fill, 2 whole.
fn mode() -> u8 {
    match crate::var_text("deskpic").unwrap_or("").trim() {
        t if t.eq_ignore_ascii_case("fill") => 1,
        t if t.eq_ignore_ascii_case("whole") => 2,
        _ => 0,
    }
}

fn give(p: &quillpics::Sized, whole: bool) -> bool {
    let Ok(desk) = neo_rt::find_port("display") else { return false };
    let size = (p.w as u64) << 16 | p.h as u64 | (whole as u64) << 32;
    let sent = neo_rt::send_handle(desk, neo_rt::DESK_PICTURE, size, p.handle).is_ok();
    let _ = neo_rt::close(desk);
    sent
}

/// The setting is new, or the desk is: before the next prompt.
static WANTED: AtomicBool = AtomicBool::new(false);

pub fn apply_env(name: &str) {
    if name.eq_ignore_ascii_case("deskpic") {
        WANTED.store(true, Relaxed);
    }
}

/// The kept picture goes on the desk, or off it.
pub fn pending(shell: &Shell) {
    if !WANTED.swap(false, Relaxed) {
        return;
    }
    match mode() {
        0 => {
            neo_rt::tell_desk(neo_rt::DESK_PICTURE, 0, 0);
        }
        m => {
            if let Some(p) = quillpics::sized(shell, KEPT, SIDE) {
                give(&p, m == 2);
            }
        }
    }
}

/// Puts `file` on the desk and keeps it.
pub fn set(shell: &Shell, file: &str, whole: bool) -> Result<(), crate::Txt> {
    let p = quillpics::sized(shell, file, SIDE).ok_or_else(|| {
        tr("To nije slika koju Neo čita (JPEG, PNG, QOI).", "It is not a picture Neo reads (JPEG, PNG, QOI).")
    })?;
    // At quality 92 no picture is larger than this.
    let mut out = Big::new(NAME + p.w * p.h * 3 + 4096).ok_or_else(|| tr("Nema memorije.", "Out of memory."))?;
    let px = p.px();
    let kept = neo_jpeg::enc::encode(p.w, p.h, 92, |x, y| px[y * p.w + x], &mut out.0[NAME..])
        .is_some_and(|n| write(shell, KEPT, &mut out, n));
    if !kept {
        // It still shows, until the restart.
        give(&p, whole);
        return Err(tr(
            "Na stolu je, ali nema diska da je čuva.",
            "It is on the desk, but there is no disk to keep it.",
        ));
    }
    crate::looks::keep("deskpic", if whole { "whole" } else { "fill" });
    give(&p, whole);
    WANTED.store(false, Relaxed);
    Ok(())
}

pub fn command(shell: &Shell, arg: &str) {
    let arg = arg.trim().trim_matches('"');
    let is = |a: &str, b: &str| arg.eq_ignore_ascii_case(a) || arg.eq_ignore_ascii_case(b);
    let have = shell.open(KEPT).map(|f| crate::close_after(f, ())).is_some();
    if arg.is_empty() || is("state", "stanje") {
        let now = match mode() {
            1 => tr("puni sto", "fills the desk"),
            2 => tr("cela", "whole"),
            _ => tr("bez nje (izgled crta pozadinu)", "none (the look draws the background)"),
        };
        println!("{} {}", tr("Slika na stolu:", "The picture on the desk:"), now);
        println!("DESKPIC <{}> | FILL | WHOLE | OFF   (SLIKASTOLA)", tr("fajl", "file"));
        return;
    }
    if is("off", "bez") {
        crate::looks::keep("deskpic", "off");
        return println!("{}", tr("Pozadinu opet crta izgled.", "The look draws the background again."));
    }
    let whole = is("whole", "cela");
    if whole || is("fill", "puni") {
        if !have {
            return println!(
                "{}",
                tr("Prvo izaberi sliku: DESKPIC <fajl>.", "Choose a picture first: DESKPIC <file>.")
            );
        }
        return crate::looks::keep("deskpic", if whole { "whole" } else { "fill" });
    }
    match set(shell, arg, mode() == 2) {
        Ok(()) => println!("{} {}", tr("Na stolu je:", "On the desk:"), arg),
        Err(e) => println!("DESKPIC: {}: {}", arg, e.as_str()),
    }
}
