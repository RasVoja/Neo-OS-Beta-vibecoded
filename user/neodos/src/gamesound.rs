//! `GAMESOUND` / `ZVUKIGRE` (step 797, `neo-3dsound.library`): the sound
//! of Neo games, placed where it happens.
//!
//! - `GAMESOUND`: how it is set now.
//! - `GAMESOUND OFF | SPEAKERS | HEADPHONES` (SR `ISKLJUCENO | ZVUCNICI |
//!   SLUSALICE`): where the sound goes; on headphones the far ear hears a
//!   sound a little later and duller (a simple head model). Kept in
//!   `ENVARC:gamesound`.
//! - `GAMESOUND VOLUME <0-100>` (SR `GLASNOCA`): kept in
//!   `ENVARC:gamevolume`.
//! - `GAMESOUND TEST` (SR `PROBA`): a zap on the left, in front, then on
//!   the right.
//! - `GAMESOUND OPTIONS`: where the same settings are in the GUI.
//!
//! The same from Neo BASIC (`GAMESOUND ...`), in Prefs (User › Games
//! and awards) and in the menu Programs › Games and awards › More
//! options… Arena 22 reads them when it starts (M changes the sound while
//! playing).

use crate::{setenv, tr, var_text, Txt};
use neo_3dsound::{Out, MAX_FRAMES};
use neo_rt::println;

pub fn out() -> Out {
    var_text("gamesound").and_then(Out::parse).unwrap_or(Out::Speakers)
}

pub fn volume() -> u8 {
    var_text("gamevolume").and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(70).min(100)
}

/// The two lines Arena 22's settings file gets.
pub fn cfg_lines(out_buf: &mut Txt) {
    out_buf.push("sound ");
    out_buf.push(out().word());
    out_buf.push("\nvolume ");
    let mut t = [0u8; 4];
    out_buf.push(num(volume() as u32, &mut t));
    out_buf.push("\n");
}

fn num(v: u32, buf: &mut [u8; 4]) -> &str {
    let mut n = v.min(999);
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

fn show() {
    let (sr, en) = out().name();
    println!(
        "{} {}, {} {} %. {}",
        tr("Zvuk igara:", "Game sound:"),
        tr(sr, en),
        tr("glasnoća", "volume"),
        volume(),
        tr(
            "Zvuk je tamo gde se nešto desilo: levo, desno, blizu, daleko (neo-3dsound).",
            "Sound is where things happen: left, right, near, far (neo-3dsound)."
        )
    );
    println!(
        "{}",
        tr(
            "Igra ima prednost: dok svira (i 1,5 s posle), zvuci stola čekaju; na USB zvuku igra odmah smenjuje ono što čeka.",
            "The game comes first: while it plays (and 1.5 s after), desk sounds wait; on USB sound the game at once replaces what waits."
        )
    );
}

/// Tells the desk (from SETENV, so at start too): Prefs shows it.
pub fn apply_env(name: &str, _text: &str) {
    if name.eq_ignore_ascii_case("gamesound") || name.eq_ignore_ascii_case("gamevolume") {
        let o = match out() {
            Out::Off => 0,
            Out::Speakers => 1,
            Out::Headphones => 2,
        };
        neo_rt::tell_desk(neo_rt::GAMESOUND, o, volume() as u64);
    }
}

static mut MIX: [i16; 2 * MAX_FRAMES] = [0; 2 * MAX_FRAMES];

pub fn command(arg: &str) {
    let arg = arg.trim();
    let (first, rest) = arg.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((arg, ""));
    let is = |en: &str, sr: &str| first.eq_ignore_ascii_case(en) || first.eq_ignore_ascii_case(sr);
    if arg.is_empty() {
        show();
        return;
    }
    if let Some(o) = Out::parse(first) {
        let mut line = Txt::new();
        line.push("save gamesound ");
        line.push(o.word());
        setenv(line.as_str());
        show();
        return;
    }
    if is("volume", "glasnoca") || first.eq_ignore_ascii_case("glasnoća") {
        let Ok(v) = rest.parse::<u32>() else {
            println!("GAMESOUND VOLUME 0-100");
            return;
        };
        let mut line = Txt::new();
        line.push("save gamevolume ");
        let mut t = [0u8; 4];
        line.push(num(v.min(100), &mut t));
        setenv(line.as_str());
        show();
        return;
    }
    if is("test", "proba") {
        let o = if out() == Out::Off { Out::Speakers } else { out() };
        // One thread; the buffer is only used during this call.
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(MIX) };
        let n = neo_3dsound::demo(o, volume().max(40), buf);
        let said = match neo_rt::play_mix(crate::KEYBOARD, &mut buf[..2 * n]) {
            Ok(k) => {
                let k = k.min(2 * n * 2);
                let bytes = unsafe { core::slice::from_raw_parts(buf.as_ptr() as *const u8, k) };
                let text = core::str::from_utf8(bytes).unwrap_or("").trim_end();
                let mut t = Txt::new();
                t.push(text);
                t
            }
            Err(_) => {
                let mut t = Txt::new();
                t.push(tr("Zvuk: ne može da se pusti.", "Sound: cannot play.").as_str());
                t
            }
        };
        println!(
            "{} ({})",
            tr(
                "Proba zvuka igara: pucanj levo, ispred, pa desno.",
                "Game sound test: a zap on the left, in front, then on the right."
            ),
            said.as_str()
        );
        // The call returns at once; wait for the test to end and for the
        // game's hold on the sound (1.5 s) before the next sound of Neo DOS.
        neo_rt::sleep(160);
        return;
    }
    if is("options", "opcije") {
        println!(
            "{}",
            tr(
                "Isto u Prefs › Korisnik › Zvuk igara i u meniju Programi › Igre i odličja › Više opcija…",
                "The same in Prefs › User › Game sound and in the menu Programs › Games and awards › More options…"
            )
        );
        return;
    }
    println!(
        "GAMESOUND [OFF | SPEAKERS | HEADPHONES | VOLUME 0-100 | TEST | OPTIONS]  ({}: ZVUKIGRE ISKLJUCENO | ZVUCNICI | SLUSALICE | GLASNOCA | PROBA)",
        tr("srpski", "Serbian")
    );
}
