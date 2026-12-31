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
//! - `GAMESOUND DROIDS | WEAPONS | WORLD | SIGNS <0-100>` (SR `DROIDI |
//!   ORUZJE | SVET | ZNACI`), `GAMESOUND MODERN | RETRO` (Retro: as from
//!   an old sound chip), `GAMESOUND ONSCREEN ON | OFF | AUTO` (SR
//!   `NAEKRANU DA | NE | AUTO`; Auto follows `ACCESS CAPTIONS`): step
//!   1645, kept in `ENVARC:gamemix`.
//! - `GAMESOUND LIST` (SR `SPISAK`): every sound; `GAMESOUND PLAY <name>`
//!   (SR `PUSTI`) plays one.
//! - `GAMESOUND OPTIONS`: where the same settings are in the GUI.
//!
//! The same from Neo BASIC (`GAMESOUND ...`), in Prefs (User › Games
//! and awards) and in the menu Programs › Games and awards › More
//! options… Arena 22 reads them when it starts (M changes the sound while
//! playing).

use crate::{setenv, tr, var_text, Txt};
use neo_3dsound::{Group, Mixer, Out, Place, Sfx, MAX_FRAMES};
use neo_rt::println;

pub fn out() -> Out {
    var_text("gamesound").and_then(Out::parse).unwrap_or(Out::Speakers)
}

pub fn volume() -> u8 {
    var_text("gamevolume").and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(70).min(100)
}

/// Step 1645: how loud each group is, the Retro sound, sound on screen.
#[derive(Clone, Copy)]
struct Mix {
    groups: [u8; 4],
    retro: bool,
    /// 0 off, 1 on, 2 as `ACCESS CAPTIONS`.
    screen: u8,
}

const SCREEN: [&str; 3] = ["off", "on", "auto"];

impl Mix {
    fn get() -> Mix {
        let mut w = var_text("gamemix").unwrap_or("").split_whitespace();
        let mut groups = [100; 4];
        for g in &mut groups {
            *g = w.next().and_then(|v| v.parse::<u8>().ok()).unwrap_or(100).min(100);
        }
        let retro = w.next() == Some("retro");
        let screen = w.next().and_then(|v| SCREEN.iter().position(|s| *s == v)).unwrap_or(2) as u8;
        Mix { groups, retro, screen }
    }
    fn shown(&self) -> bool {
        self.screen == 1 || self.screen == 2 && crate::access::captions_on()
    }
    /// The words after `gamemix`, or after `mix` for a program.
    fn words(&self, t: &mut Txt, screen: &str) {
        for g in self.groups {
            t.push(num(g as u32, &mut [0u8; 4]));
            t.push(" ");
        }
        t.push(if self.retro { "retro " } else { "modern " });
        t.push(screen);
    }
    fn keep(&self) {
        let mut line = Txt::new();
        line.push("save gamemix ");
        self.words(&mut line, SCREEN[self.screen as usize % 3]);
        setenv(line.as_str());
    }
}

/// C in the game turned sound on screen on or off.
pub fn keep_captions(on: bool) {
    Mix { screen: on as u8, ..Mix::get() }.keep();
}

/// The lines Arena 22's settings file gets.
pub fn cfg_lines(out_buf: &mut Txt) {
    out_buf.push("sound ");
    out_buf.push(out().word());
    out_buf.push("\nvolume ");
    let mut t = [0u8; 4];
    out_buf.push(num(volume() as u32, &mut t));
    out_buf.push("\nmix ");
    let m = Mix::get();
    m.words(out_buf, if m.shown() { "on" } else { "off" });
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

fn show_mix() {
    let m = Mix::get();
    let mut t = Txt::new();
    for (g, v) in Group::ALL.into_iter().zip(m.groups) {
        t.push(tr(g.name().0, g.name().1).as_str());
        t.push(" ");
        t.push(num(v as u32, &mut [0u8; 4]));
        t.push(" %, ");
    }
    println!(
        "  {}{} {}, {}{}",
        t.as_str(),
        tr("izrada", "made"),
        if m.retro { "Retro" } else { "Modern" },
        if m.shown() {
            tr("vide se i na ekranu", "shown on the screen too")
        } else {
            tr("ne vide se na ekranu", "not shown on the screen")
        },
        if m.screen == 2 { tr(" (kao Titlovi za zvuk)", " (as Captions for sounds)") } else { tr("", "") }
    );
}

/// Every sound, by group.
fn list() {
    for g in Group::ALL {
        println!("{}:", tr(g.name().0, g.name().1));
        for s in Sfx::ALL.into_iter().filter(|s| s.group() == g) {
            println!(
                "  {:<11} {} ({} ms)",
                s.word(),
                tr(s.name().0, s.name().1),
                s.samples() * 1000 / neo_3dsound::RATE as usize
            );
        }
    }
    println!("GAMESOUND PLAY <{}>", tr("ime", "name"));
}

fn play_one(s: Sfx) {
    let m = Mix::get();
    let mut mixer = Mixer::new(if out() == Out::Off { Out::Speakers } else { out() }, volume().max(40));
    mixer.retro = m.retro;
    mixer.play(s, Place::new(0, -100, 0));
    // One thread; the buffer is only used during this call.
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(MIX) };
    let n = mixer.render(buf);
    println!("{}: {}", s.word(), tr(s.name().0, s.name().1));
    if neo_rt::play_mix(crate::KEYBOARD, &mut buf[..2 * n]).is_err() {
        println!("{}", tr("Zvuk: ne može da se pusti.", "Sound: cannot play."));
    }
    neo_rt::sleep(100);
}

/// Tells the desk (from SETENV, so at start too): Prefs shows it.
pub fn apply_env(name: &str, _text: &str) {
    if name.eq_ignore_ascii_case("gamemix") {
        let m = Mix::get();
        let v = m.groups.iter().rev().fold(0, |a, &g| a << 8 | g as u64);
        neo_rt::tell_desk(neo_rt::MENU_PREFS, 25, v | (m.retro as u64) << 32 | (m.screen as u64) << 40);
    }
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
        show_mix();
        return;
    }
    let mut m = Mix::get();
    let group = Group::ALL.into_iter().find(|g| {
        let names = [g.name().1, ["droidi", "oruzje", "svet", "znaci"][*g as usize], g.name().0];
        names.iter().any(|n| first.eq_ignore_ascii_case(n))
    });
    if let Some(g) = group {
        let Ok(v) = rest.trim_end_matches('%').trim().parse::<u32>() else {
            println!("GAMESOUND DROIDS|WEAPONS|WORLD|SIGNS 0-100");
            return;
        };
        m.groups[g as usize] = v.min(100) as u8;
        m.keep();
        show_mix();
        return;
    }
    if is("retro", "retro") || is("modern", "moderno") {
        m.retro = is("retro", "retro");
        m.keep();
        show_mix();
        return;
    }
    if is("onscreen", "naekranu") {
        let one = |a: &str, b: &str| rest.eq_ignore_ascii_case(a) || rest.eq_ignore_ascii_case(b);
        m.screen = if one("on", "da") || rest.is_empty() {
            1
        } else if one("off", "ne") {
            0
        } else if one("auto", "auto") {
            2
        } else {
            println!("GAMESOUND ONSCREEN ON|OFF|AUTO");
            return;
        };
        m.keep();
        show_mix();
        return;
    }
    if is("list", "spisak") {
        list();
        return;
    }
    if is("play", "pusti") {
        match Sfx::parse(rest) {
            Some(s) => play_one(s),
            None => list(),
        }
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
        "GAMESOUND [OFF | SPEAKERS | HEADPHONES | VOLUME 0-100 | DROIDS|WEAPONS|WORLD|SIGNS 0-100 | MODERN|RETRO | ONSCREEN ON|OFF|AUTO | LIST | PLAY <name> | TEST | OPTIONS]  ({}: ZVUKIGRE ISKLJUCENO | ZVUCNICI | SLUSALICE | GLASNOCA | DROIDI|ORUZJE|SVET|ZNACI | NAEKRANU | SPISAK | PUSTI | PROBA)",
        tr("srpski", "Serbian")
    );
}
