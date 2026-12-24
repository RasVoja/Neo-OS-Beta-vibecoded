//! The looks of round 8 (23 December 2026): `CLASH` for the Spectrum look
//! (step 308) and `ICE STIPPLE` for the ICE Look (step 267, THEMES.md Q3).
//! The looks themselves (Ambient, AmigaOS 4, Workbench, AROS, Gold
//! Cabinet, GEOS, Spectrum, SymbOS, Grey Office 2000) live in
//! neo-look.library and are chosen as every look: View › Choose a look,
//! Win+L, `SETENV SAVE look spectrum`, `LOOKMENU`.
//!
//! Inspired by: the ZX Spectrum's attribute clash and tape loading border
//! (Sinclair Research, 1982 and 1986), QL colour stipples (Sinclair, 1984).

use crate::{setenv, tr, var_value};
use neo_rt::println;

/// CLASH: three seconds of loading stripes on the border, and a few cells
/// of colour clash on the paper. In other looks it says how to see it.
pub fn clash() {
    let look = var_value(b"look").and_then(|t| core::str::from_utf8(t).ok()).map_or(0, crate::look_number);
    neo_rt::tell_desk(neo_rt::LOOK_FX, 1, 0);
    println!("LOAD \"\"");
    if look == neo_look::number("spectrum") {
        println!(
            "{}",
            tr(
                "Program: NEO. Pruge na ivici tri sekunde, i malo sudara boja: dve boje u svakom polju 8 x 8.",
                "Program: NEO. Stripes on the border for three seconds, and some colour clash: two colours to each 8 x 8 cell."
            )
        );
    } else {
        println!(
            "{}",
            tr(
                "CLASH se vidi u izgledu Spectrum: SETENV SAVE look spectrum (ili Win+L).",
                "CLASH shows in the Spectrum look: SETENV SAVE look spectrum (or Win+L)."
            )
        );
    }
}

/// ICE STIPPLE ON|OFF: a fine two-colour pattern on the ICE desk.
pub fn ice(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("stipple") && !what.eq_ignore_ascii_case("sara") {
        let on = var_value(b"icestipple").is_some_and(|t| t.eq_ignore_ascii_case(b"on"));
        println!(
            "{} {}",
            tr("ICE šara na stolu:", "ICE stipple on the desk:"),
            if on { tr("uključena", "on") } else { tr("isključena", "off") }
        );
        println!("ICE STIPPLE ON|OFF");
        return;
    }
    let on = value.eq_ignore_ascii_case("on") || value.eq_ignore_ascii_case("da");
    setenv(if on { "save icestipple on" } else { "save icestipple off" });
    println!(
        "{}",
        if on {
            tr(
                "ICE šara: dve boje u sitnom šahu, kao na QL-u.",
                "ICE stipple: two colours in a fine check, as on the QL.",
            )
        } else {
            tr("ICE šara isključena: miran crni sto.", "ICE stipple off: a calm black desk.")
        }
    );
}

// ---------------------------------------------------------- round 9

/// The look settings of round 9 kept in ENVARC: and sent to the desk at
/// every start (and whenever SETENV sets them): the name, the desk's
/// LOOK_FX number, and how the text turns into its value.
pub fn apply_env(name: &str, text: &str) {
    let t = text.trim();
    let on = t.eq_ignore_ascii_case("on");
    let (fx, value) = match name {
        n if n.eq_ignore_ascii_case("glasssolid") => (3, on as u64),
        n if n.eq_ignore_ascii_case("retromode") => (
            4,
            match t {
                "31" => 0,
                m if m.eq_ignore_ascii_case("me") => 2,
                _ => 1,
            },
        ),
        n if n.eq_ignore_ascii_case("turbomode") => (5, if t == "16" { 16 } else { 8 }),
        n if n.eq_ignore_ascii_case("nightcat") => (6, t.eq_ignore_ascii_case("purple") as u64),
        n if n.eq_ignore_ascii_case("gemdrop") => (7, on as u64),
        n if n.eq_ignore_ascii_case("gramskin") => (8, skin_number(t).unwrap_or(0)),
        _ => return,
    };
    neo_rt::tell_desk(neo_rt::LOOK_FX, fx, value);
}

/// The Gramophone's skins (steps 312, 328, 441).
const SKINS: [(&str, &str, &str); 6] = [
    ("look", "Prati izgled", "Follows the look"),
    ("wood", "Palmino drvo, ploča", "Palm wood, a record"),
    ("platinum", "Platinasti CD plejer", "Platinum CD player"),
    ("cdtv", "Srebrni daljinski (CDTV)", "Silver Remote (CDTV)"),
    ("cd32", "Plavi disk (CD32)", "Blue Disc (CD32)"),
    ("3do", "Zlatne linije (3DO)", "Gold Lines (3DO)"),
];
fn skin_number(word: &str) -> Option<u64> {
    SKINS.iter().position(|s| s.0.eq_ignore_ascii_case(word)).map(|i| i as u64)
}

/// One switch of a look (RETRO, TURBO, NIGHTCAT, GEM DROP, GLASS SOLID):
/// keeps it in ENVARC: under `name`, which also tells the desk.
fn keep(name: &str, value: &str) {
    let mut line = neo_rt::lang::Txt::new();
    line.push("save ");
    line.push(name);
    line.push(" ");
    line.push(value);
    setenv(line.as_str());
}

fn now_text(name: &[u8]) -> &'static str {
    var_value(name).and_then(|t| core::str::from_utf8(t).ok()).unwrap_or("")
}

/// RETRO 31|95|ME (step 318): Retro Window's variant.
pub fn retro(arg: &str) {
    let a = arg.trim();
    let v = match a {
        "31" | "3.1" => "31",
        "95" => "95",
        m if m.eq_ignore_ascii_case("me") => "me",
        _ => {
            println!(
                "{} {}",
                tr("Retro prozor, verzija:", "Retro Window, variant:"),
                if now_text(b"retromode").is_empty() { "95" } else { now_text(b"retromode") }
            );
            println!("RETRO 31|95|ME   (SETENV SAVE look retro)");
            return;
        }
    };
    keep("retromode", v);
    println!(
        "{}",
        match v {
            "31" => tr("Retro prozor 3.1: tamnoplav naslov, ravno.", "Retro Window 3.1: a navy title, flat."),
            "me" => tr("Retro prozor ME: naslov u prelivu.", "Retro Window ME: a title with a gradient."),
            _ => tr("Retro prozor 95: siva 3D dugmad.", "Retro Window 95: grey 3D buttons."),
        }
    );
}

/// TURBO 8|16 (step 377): Turbo Black's two modes.
pub fn turbo(arg: &str) {
    let v = match arg.trim() {
        "8" => "8",
        "16" => "16",
        _ => {
            println!("TURBO 8|16   (SETENV SAVE look turbo)");
            return;
        }
    };
    keep("turbomode", v);
    println!(
        "{}",
        if v == "16" {
            tr("Turbo crno, 16 bita: plavo i hromirani naslovi.", "Turbo Black, 16-bit: blue and chrome titles.")
        } else {
            tr("Turbo crno, 8 bita: crvena mreža.", "Turbo Black, 8-bit: a red grid.")
        }
    );
}

/// NIGHTCAT PURPLE|ORANGE (step 378).
pub fn nightcat(arg: &str) {
    let a = arg.trim();
    let purple = a.eq_ignore_ascii_case("purple") || a.eq_ignore_ascii_case("ljubicasta");
    if !purple && !a.eq_ignore_ascii_case("orange") && !a.eq_ignore_ascii_case("narandzasta") {
        println!("NIGHTCAT PURPLE|ORANGE   (SETENV SAVE look nightcat)");
        return;
    }
    keep("nightcat", if purple { "purple" } else { "orange" });
    println!(
        "{}",
        if purple {
            tr("Noćna mačka, ljubičasta.", "Night Cat, purple.")
        } else {
            tr("Noćna mačka, narandžasta.", "Night Cat, orange.")
        }
    );
}

/// GEM DROP ON|OFF (step 322, A3): menus drop when the pointer touches
/// their title.
pub fn gem(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("drop") {
        println!("GEM DROP ON|OFF   (SETENV SAVE look gem)");
        return;
    }
    let on = value.eq_ignore_ascii_case("on");
    keep("gemdrop", if on { "on" } else { "off" });
    println!(
        "{}",
        if on {
            tr(
                "Meniji padaju čim pokazivač dodirne naslov, kao GEM.",
                "Menus drop as soon as the pointer touches the title, as GEM.",
            )
        } else {
            tr("Meniji se otvaraju klikom.", "Menus open with a click.")
        }
    );
}

/// GLASS SOLID ON|OFF (step 317): glass without transparency.
pub fn glass(arg: &str) {
    let mut w = arg.split_whitespace();
    let (what, value) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    if !what.eq_ignore_ascii_case("solid") {
        println!("GLASS SOLID ON|OFF   (SETENV SAVE look glass, frost)");
        return;
    }
    let on = value.eq_ignore_ascii_case("on");
    keep("glasssolid", if on { "on" } else { "off" });
    println!(
        "{}",
        if on {
            tr("Staklo bez providnosti: mirna boja.", "Glass without transparency: one steady tint.")
        } else {
            tr("Staklo: sto se vidi kroz naslove.", "Glass: the desk shows through the titles.")
        }
    );
}

/// GRAMOPHONE SKIN <name> (SR GRAMOFON, steps 312, 328, 441).
pub fn gramophone(arg: &str) {
    let mut w = arg.split_whitespace();
    let what = w.next().unwrap_or("");
    let name = w.next().unwrap_or("");
    if (what.eq_ignore_ascii_case("skin") || what.eq_ignore_ascii_case("koza")) && skin_number(name).is_some() {
        let i = skin_number(name).unwrap_or(0) as usize;
        keep("gramskin", SKINS[i].0);
        println!("{} {}", tr("Gramofon:", "Gramophone:"), tr(SKINS[i].1, SKINS[i].2));
        return;
    }
    println!("{}", tr("Kože Gramofona:", "Gramophone skins:"));
    for (word, sr, en) in SKINS.iter() {
        println!("  {:<10} {}", word, tr(sr, en));
    }
    println!("GRAMOPHONE SKIN <name>");
}

/// ERA [<year>] (SR DOBA, step 440): the look of a year, or the list and
/// the time machine page.
pub fn era(arg: &str) {
    let a = arg.trim();
    let Ok(year) = a.parse::<u16>() else {
        println!("{}", tr("Vremeplov izgleda: godina i izgled.", "Time machine of looks: year and look."));
        for (y, look) in neo_look::ERAS.iter() {
            let l = neo_look::LOOKS.iter().find(|l| l.number == *look);
            println!("  {}  {}", y, l.map_or("?", |l| l.name));
        }
        println!("ERA <{}>", tr("godina", "year"));
        neo_rt::tell_desk(neo_rt::LOOK_FX, 10, 0);
        return;
    };
    let look = neo_look::era(year);
    let Some(l) = neo_look::LOOKS.iter().find(|l| l.number == look) else {
        return;
    };
    println!("{} {}: {}", tr("Godina", "Year"), year, l.name);
    keep("look", l.word);
}

/// THEME CENTRAL [10 colours] (step 439): with no colours it opens Theme
/// Central on the desk; with them (as its Save types) it writes
/// DH0:central.theme, which THEME LOAD puts back.
pub fn theme_central(shell: &crate::Shell, rest: &str) {
    let colours: hexes::Ten = hexes::parse(rest);
    if colours.n == 0 {
        neo_rt::tell_desk(neo_rt::LOOK_FX, 9, 0);
        println!(
            "{}",
            tr(
                "Centrala tema je na stolu: klikni boju, pa Sačuvaj.",
                "Theme Central is on the desk: click a colour, then Save."
            )
        );
        return;
    }
    if colours.n != 10 {
        println!("THEME CENTRAL <10 {}>", tr("boja RRGGBB", "colours RRGGBB"));
        return;
    }
    const KEYS: [&str; 10] =
        ["wall_top", "wall_bottom", "window", "page", "ink", "muted", "line", "accent", "title", "title_ink"];
    let mut buf = [0u8; 512];
    let mut out = Bytes { buf: &mut buf, n: 0 };
    let _ = core::fmt::Write::write_str(&mut out, "{\n  \"name\": \"Theme Central\",\n");
    for (k, key) in KEYS.iter().enumerate() {
        let _ = core::fmt::Write::write_fmt(
            &mut out,
            format_args!("  \"{}\": \"#{:06X}\"{}\n", key, colours.v[k], if k + 1 < KEYS.len() { "," } else { "" }),
        );
    }
    let _ = core::fmt::Write::write_str(&mut out, "}\n");
    let n = out.n;
    if shell.put("DH0:central.theme", &buf[..n]) {
        println!(
            "{} DH0:central.theme. {}",
            tr("Tema upisana u", "Theme written to"),
            tr("THEME LOAD DH0:central.theme je vraća.", "THEME LOAD DH0:central.theme brings it back.")
        );
    }
}

mod hexes {
    pub struct Ten {
        pub v: [u32; 10],
        pub n: usize,
    }
    pub fn parse(s: &str) -> Ten {
        let mut t = Ten { v: [0; 10], n: 0 };
        for w in s.split_whitespace() {
            let w = w.trim_start_matches('#');
            match u32::from_str_radix(w, 16) {
                Ok(v) if w.len() == 6 && t.n < 10 => {
                    t.v[t.n] = v;
                    t.n += 1;
                }
                _ => {
                    t.n = 99;
                    return t;
                }
            }
        }
        t
    }
}

/// Text written into a byte buffer (what does not fit is left out).
struct Bytes<'a> {
    buf: &'a mut [u8],
    n: usize,
}
impl core::fmt::Write for Bytes<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let take = s.len().min(self.buf.len() - self.n);
        self.buf[self.n..self.n + take].copy_from_slice(&s.as_bytes()[..take]);
        self.n += take;
        Ok(())
    }
}
