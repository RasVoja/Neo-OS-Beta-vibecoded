//! Gestures and the 100 ms rule (steps 1413 and 1415, first parts).
//!
//! - `GESTURES` / `GESTOVI` (step 1413): one table of the actions Neo
//!   knows (tap, double tap, long press, swipe, pinch, turn, scroll) and
//!   the input that does each on a mouse, the keys and a touch screen,
//!   with what already works. `GESTURES HOLD ON|OFF` switches the long
//!   press on the empty desk (the right-click menu, as on a touch screen).
//! - `SPEED ANSWER` / `BRZINA ODZIV` (step 1415): how fast the desk
//!   answered clicks since the start (average, slowest, how many over
//!   100 ms), as a notification; `CLEAR` / `ISPOCETKA` counts again.
//!
//! Inspired by: iOS and Android gestures (2007, 2008), libinput gestures
//! (Linux, 2015), the OpenXR action system (Khronos, 2019); Jakob
//! Nielsen's response time limits (1993) and the Amiga's instant input
//! (1985).

use crate::tr;
use neo_rt::println;

/// One action: its names (Serbian, English), then the mouse, the keys
/// and touch (Serbian, English each), and whether it works now.
struct Gesture {
    name: (&'static str, &'static str),
    mouse: (&'static str, &'static str),
    keys: (&'static str, &'static str),
    touch: (&'static str, &'static str),
    works: (&'static str, &'static str),
}

const GESTURES: [Gesture; 8] = [
    Gesture {
        name: ("Dodir", "Tap"),
        mouse: ("klik", "click"),
        keys: ("Enter, razmak", "Enter, Space"),
        touch: ("dodir", "tap"),
        works: ("radi", "works"),
    },
    Gesture {
        name: ("Dupli dodir", "Double tap"),
        mouse: ("dupli klik na naslov", "double click on a title"),
        keys: ("Win+gore", "Win+Up"),
        touch: ("dupli dodir", "double tap"),
        works: ("radi (pun prozor)", "works (full size)"),
    },
    Gesture {
        name: ("Dugo držanje", "Long press"),
        mouse: ("drži levo 0,6 s na stolu", "hold left 0.6 s on the desk"),
        keys: ("taster Meni, Shift+F10", "Menu key, Shift+F10"),
        touch: ("dugo držanje", "long press"),
        works: ("radi (meni na desni klik)", "works (right-click menu)"),
    },
    Gesture {
        name: ("Prevuci levo ili desno", "Swipe left or right"),
        mouse: ("prozor do ivice", "a window to the edge"),
        keys: ("Win+levo, Win+desno", "Win+Left, Win+Right"),
        touch: ("prevuci", "swipe"),
        works: ("radi tasterima (Snap)", "works by keys (Snap)"),
    },
    Gesture {
        name: ("Prevuci gore", "Swipe up"),
        mouse: ("meni Prozor › Svi prozori", "Window menu › All windows"),
        keys: ("Win+Tab", "Win+Tab"),
        touch: ("tri prsta gore", "three fingers up"),
        works: ("radi tasterima", "works by keys"),
    },
    Gesture {
        name: ("Pomeraj", "Scroll"),
        mouse: ("točkić", "wheel"),
        keys: ("PgUp, PgDn, strelice", "PgUp, PgDn, arrows"),
        touch: ("dva prsta", "two fingers"),
        works: ("radi", "works"),
    },
    Gesture {
        name: ("Uštipni (uvećaj)", "Pinch (zoom)"),
        mouse: ("LUPA, VELICINA", "ZOOM, SCALE"),
        keys: ("LUPA 2|3", "ZOOM 2|3"),
        touch: ("dva prsta", "two fingers"),
        works: ("naredbom; gest kasnije", "by command; the gesture later"),
    },
    Gesture {
        name: ("Okreni", "Turn"),
        mouse: ("-", "-"),
        keys: ("-", "-"),
        touch: ("dva prsta u krug", "two fingers round"),
        works: ("kasnije (3D u 1.2)", "later (3D in 1.2)"),
    },
];

fn word_is(w: &str, names: &[&str]) -> bool {
    names.iter().any(|n| w.eq_ignore_ascii_case(n))
}

/// GESTURES [HOLD ON|OFF].
pub fn command(arg: &str) {
    let mut w = arg.split_whitespace();
    let first = w.next().unwrap_or("");
    if word_is(first, &["hold", "drzi", "drži", "longpress"]) {
        let on = match w.next() {
            Some(v) if word_is(v, &["on", "da", "ukljuci", "uključi"]) => "on",
            Some(v) if word_is(v, &["off", "ne", "iskljuci", "isključi"]) => "off",
            _ => {
                println!("GESTURES HOLD ON|OFF");
                return;
            }
        };
        let mut line = crate::Txt::new();
        line.push("set hold ");
        line.push(on);
        crate::menus::command(line.as_str());
        return;
    }
    if !first.is_empty() {
        println!("GESTURES [HOLD ON|OFF]");
        return;
    }
    println!(
        "{}",
        tr(
            "Jedan sloj za sve: miš, tasteri i dodir rade iste radnje. Dodir na ekranu čeka svoj drajver.",
            "One layer for all: the mouse, the keys and touch do the same actions. Touch waits for its driver."
        )
    );
    for g in GESTURES.iter() {
        println!(
            "  {:<22} {} | {} | {} | {}",
            tr(g.name.0, g.name.1).as_str(),
            tr(g.mouse.0, g.mouse.1).as_str(),
            tr(g.keys.0, g.keys.1).as_str(),
            tr(g.touch.0, g.touch.1).as_str(),
            tr(g.works.0, g.works.1).as_str()
        );
    }
    println!(
        "{}",
        tr(
            "Dugo držanje: GESTOVI DRZI ON|OFF (Podešavanja › Meniji). Programi traže radnje, nikad sirov ulaz.",
            "Long press: GESTURES HOLD ON|OFF (Prefs › Menus). Programs ask for actions, never for raw input."
        )
    );
}

/// SPEED ANSWER [CLEAR] (step 1415).
pub fn answer(arg: &str) {
    let rest = arg.split_whitespace().nth(1).unwrap_or("");
    let clear = word_is(rest, &["clear", "ispocetka", "ispočetka"]);
    neo_rt::tell_desk(neo_rt::DESK_MORE, 10, clear as u64);
    println!(
        "{}",
        tr(
            "Odziv stola na klikove je obaveštenje na stolu (Neo › Obaveštenja): pravilo je do 100 ms. Sat broji po 10 ms.",
            "The desk's answer to clicks is a notification on the desk (Neo › Notifications): the rule is 100 ms at most. The clock counts in 10 ms."
        )
    );
}
