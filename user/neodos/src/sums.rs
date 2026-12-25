//! Step 1423: sums and units in the Do… box. `CALC` (SR `RACUNAJ`) takes
//! decimals, percent and powers; `CONVERT 5 inches TO cm` (SR `PRETVORI`)
//! turns units; `RATE EUR 117.2` (SR `KURS`) keeps a currency's rate in
//! dinars, typed by hand, never fetched. `DO` and `FIND ALL` (Win+Space)
//! answer a sum or a conversion at once, and the answer goes to the
//! clipboard.
//!
//! End user: *15 % of 2400*, *72 F in C*, *10 EUR in RSD*, answered.
//! Power user: fixed point with six decimals (no floating point in Neo
//! DOS), units by kind, rates in ENVARC:rate_<code>.
//!
//! Inspired by: Spotlight's calculator (Apple, 2005), PowerToys Run
//! (Microsoft, 2020), the Amiga's Calculator (Workbench, 1985).

use crate::{setenv, tr, var_value, Txt};
use neo_rt::println;

/// Six decimals: 1.0 is ONE.
const ONE: i128 = 1_000_000;

/// A sum with decimals (dot or comma), + - * / ^, brackets and `%`: `15%`
/// is 0.15, and `x % of y` / `x % od y` is x percent of y.
struct Sum<'a> {
    t: &'a [u8],
    at: usize,
}

impl Sum<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.t.get(self.at) == Some(&b' ') {
            self.at += 1;
        }
        self.t.get(self.at).copied()
    }

    fn word(&mut self, w: &str) -> bool {
        self.peek();
        let rest = &self.t[self.at..];
        if rest.len() >= w.len() && rest[..w.len()].eq_ignore_ascii_case(w.as_bytes()) {
            let after = rest.get(w.len()).copied();
            if after.is_none_or(|c| !c.is_ascii_alphabetic()) {
                self.at += w.len();
                return true;
            }
        }
        false
    }

    fn sum(&mut self) -> Option<i128> {
        let mut v = self.product()?;
        while let Some(op @ (b'+' | b'-')) = self.peek() {
            self.at += 1;
            let r = self.product()?;
            v = if op == b'+' { v.checked_add(r)? } else { v.checked_sub(r)? };
        }
        Some(v)
    }

    fn product(&mut self) -> Option<i128> {
        let mut v = self.power()?;
        loop {
            match self.peek() {
                Some(b'*' | b'x') => {
                    self.at += 1;
                    v = v.checked_mul(self.power()?)? / ONE;
                }
                Some(b'/' | b':') => {
                    self.at += 1;
                    let r = self.power()?;
                    if r == 0 {
                        return None;
                    }
                    v = v.checked_mul(ONE)? / r;
                }
                _ => return Some(v),
            }
        }
    }

    fn power(&mut self) -> Option<i128> {
        let v = self.unary()?;
        if self.peek() == Some(b'^') {
            self.at += 1;
            let e = self.power()?;
            if e % ONE != 0 || !(0..=64 * ONE).contains(&e) {
                return None;
            }
            let mut r = ONE;
            for _ in 0..e / ONE {
                r = r.checked_mul(v)? / ONE;
            }
            return Some(r);
        }
        Some(v)
    }

    fn unary(&mut self) -> Option<i128> {
        if self.peek() == Some(b'-') {
            self.at += 1;
            return self.unary()?.checked_neg();
        }
        let v = self.atom()?;
        if self.peek() == Some(b'%') {
            self.at += 1;
            // x % of y: x percent of y; x % alone: x hundredths.
            if self.word("of") || self.word("od") || self.word("from") {
                let y = self.unary()?;
                return Some(v.checked_mul(y)? / (100 * ONE));
            }
            return Some(v / 100);
        }
        Some(v)
    }

    fn atom(&mut self) -> Option<i128> {
        match self.peek()? {
            b'(' => {
                self.at += 1;
                let v = self.sum()?;
                (self.peek()? == b')').then(|| self.at += 1)?;
                Some(v)
            }
            b'0'..=b'9' | b'.' | b',' => number(self.t, &mut self.at),
            _ => None,
        }
    }
}

/// A number at `*at` with a dot or a comma for the decimals.
fn number(t: &[u8], at: &mut usize) -> Option<i128> {
    let mut whole: i128 = 0;
    let mut frac: i128 = 0;
    let mut scale = ONE;
    let mut seen = false;
    let mut dot = false;
    while let Some(&c) = t.get(*at) {
        match c {
            b'0'..=b'9' if !dot => {
                whole = whole.checked_mul(10)?.checked_add((c - b'0') as i128)?;
                seen = true;
            }
            b'0'..=b'9' => {
                if scale > 1 {
                    scale /= 10;
                    frac += (c - b'0') as i128 * scale;
                }
                seen = true;
            }
            b'.' | b',' if !dot && t.get(*at + 1).is_some_and(|d| d.is_ascii_digit()) => dot = true,
            _ => break,
        }
        *at += 1;
    }
    seen.then(|| whole * ONE + frac)
}

/// The value of a sum, or None when it is not one.
pub fn eval(text: &str) -> Option<i128> {
    let mut s = Sum { t: text.as_bytes(), at: 0 };
    let v = s.sum()?;
    (!text.trim().is_empty() && s.peek().is_none()).then_some(v)
}

/// A value as text: whole numbers plain, otherwise up to `places`
/// decimals without trailing zeros; the comma in Serbian.
pub fn shown(v: i128, places: u32) -> Txt {
    let mut t = Txt::new();
    let neg = v < 0;
    let a = v.unsigned_abs();
    let step = 10u128.pow(6 - places.min(6));
    // Rounded to `places`.
    let r = (a + step / 2) / step * step;
    let whole = r / ONE as u128;
    let mut frac = r % ONE as u128;
    if neg && r != 0 {
        t.push("-");
    }
    let _ = core::fmt::Write::write_fmt(&mut t, format_args!("{}", whole));
    if frac != 0 {
        t.push(if crate::dos_lang() >= 2 { "," } else { "." });
        let mut digits = [0u8; 6];
        for d in digits.iter_mut().rev() {
            *d = b'0' + (frac % 10) as u8;
            frac /= 10;
        }
        let mut n = 6;
        while n > 0 && digits[n - 1] == b'0' {
            n -= 1;
        }
        t.push(core::str::from_utf8(&digits[..n]).unwrap_or(""));
    }
    t
}

/// A unit: names, kind, how many base units one is (for temperature the
/// kind does it), shown name.
struct Unit {
    names: &'static [&'static str],
    kind: u8,
    /// One of it in the kind's base unit, times ONE.
    base: i128,
    shown: &'static str,
}

const LENGTH: u8 = 1;
const MASS: u8 = 2;
const TEMP: u8 = 3;
const VOLUME: u8 = 4;
const SPEED: u8 = 5;
const DATA: u8 = 6;
const AREA: u8 = 7;
const TIME: u8 = 8;

/// Base units: metre, gram, litre, km/h, byte, square metre, second.
const UNITS: [Unit; 34] = [
    Unit {
        names: &["mm", "millimetre", "millimeter", "milimetar", "milimetara"],
        kind: LENGTH,
        base: 1_000,
        shown: "mm",
    },
    Unit {
        names: &["cm", "centimetre", "centimeter", "centimetar", "centimetara"],
        kind: LENGTH,
        base: 10_000,
        shown: "cm",
    },
    Unit {
        names: &["m", "metre", "meter", "metres", "meters", "metar", "metara"],
        kind: LENGTH,
        base: ONE,
        shown: "m",
    },
    Unit {
        names: &["km", "kilometre", "kilometer", "kilometar", "kilometara"],
        kind: LENGTH,
        base: 1_000 * ONE,
        shown: "km",
    },
    Unit {
        names: &["in", "inch", "inches", "inc", "inča", "inca", "col", "cola"],
        kind: LENGTH,
        base: 25_400,
        shown: "in",
    },
    Unit { names: &["ft", "foot", "feet", "stopa", "stopa"], kind: LENGTH, base: 304_800, shown: "ft" },
    Unit { names: &["yd", "yard", "yards", "jard", "jardi"], kind: LENGTH, base: 914_400, shown: "yd" },
    Unit { names: &["mi", "mile", "miles", "milja", "milje"], kind: LENGTH, base: 1_609_344_000, shown: "mi" },
    Unit { names: &["g", "gram", "grams", "grama"], kind: MASS, base: ONE, shown: "g" },
    Unit { names: &["kg", "kilogram", "kilograms", "kila", "kilograma"], kind: MASS, base: 1_000 * ONE, shown: "kg" },
    Unit { names: &["t", "tonne", "ton", "tona"], kind: MASS, base: 1_000_000 * ONE, shown: "t" },
    Unit { names: &["oz", "ounce", "ounces", "unca", "unce"], kind: MASS, base: 28_349_523, shown: "oz" },
    Unit { names: &["lb", "lbs", "pound", "pounds", "funta", "funti"], kind: MASS, base: 453_592_370, shown: "lb" },
    Unit { names: &["c", "°c", "celsius", "celzijus", "celzijusa"], kind: TEMP, base: 0, shown: "°C" },
    Unit { names: &["f", "°f", "fahrenheit", "farenhajt", "farenhajta"], kind: TEMP, base: 1, shown: "°F" },
    Unit { names: &["k", "kelvin", "kelvina"], kind: TEMP, base: 2, shown: "K" },
    Unit { names: &["ml", "millilitre", "milliliter", "mililitar"], kind: VOLUME, base: 1_000, shown: "ml" },
    Unit { names: &["dl", "decilitre", "deciliter", "decilitar"], kind: VOLUME, base: 100_000, shown: "dl" },
    Unit {
        names: &["l", "litre", "liter", "litres", "liters", "litar", "litara"],
        kind: VOLUME,
        base: ONE,
        shown: "l",
    },
    Unit { names: &["gal", "gallon", "gallons", "galon", "galona"], kind: VOLUME, base: 3_785_412, shown: "gal (US)" },
    Unit { names: &["kmh", "km/h", "kph"], kind: SPEED, base: ONE, shown: "km/h" },
    Unit { names: &["mph"], kind: SPEED, base: 1_609_344, shown: "mph" },
    Unit { names: &["m/s", "ms"], kind: SPEED, base: 3_600_000, shown: "m/s" },
    Unit { names: &["kn", "knot", "knots", "cvor", "čvor", "cvorova"], kind: SPEED, base: 1_852_000, shown: "kn" },
    Unit { names: &["b", "byte", "bytes", "bajt", "bajtova"], kind: DATA, base: ONE, shown: "B" },
    Unit { names: &["kb", "kib"], kind: DATA, base: 1_024 * ONE, shown: "KB" },
    Unit { names: &["mb", "mib"], kind: DATA, base: 1_048_576 * ONE, shown: "MB" },
    Unit { names: &["gb", "gib"], kind: DATA, base: 1_073_741_824 * ONE, shown: "GB" },
    Unit { names: &["tb", "tib"], kind: DATA, base: 1_099_511_627_776 * ONE, shown: "TB" },
    Unit { names: &["m2", "m²", "sqm"], kind: AREA, base: ONE, shown: "m²" },
    Unit { names: &["ha", "hectare", "hektar", "hektara"], kind: AREA, base: 10_000 * ONE, shown: "ha" },
    Unit { names: &["ar", "are", "ari"], kind: AREA, base: 100 * ONE, shown: "ar" },
    Unit { names: &["acre", "acres", "jutro", "jutara"], kind: AREA, base: 4_046_856_422, shown: "acre" },
    Unit { names: &["min", "minute", "minutes", "minut", "minuta"], kind: TIME, base: 60 * ONE, shown: "min" },
];

/// Hours and days besides minutes (a second table keeps UNITS short).
const MORE_TIME: [Unit; 3] = [
    Unit { names: &["s", "sec", "second", "seconds", "sekund", "sekundi"], kind: TIME, base: ONE, shown: "s" },
    Unit { names: &["h", "hour", "hours", "sat", "sati", "cas", "časa"], kind: TIME, base: 3_600 * ONE, shown: "h" },
    Unit { names: &["day", "days", "dan", "dana"], kind: TIME, base: 86_400 * ONE, shown: "dan/day" },
];

fn unit(word: &str) -> Option<&'static Unit> {
    UNITS.iter().chain(MORE_TIME.iter()).find(|u| u.names.iter().any(|n| n.eq_ignore_ascii_case(word)))
}

/// A currency code: three letters.
fn currency(word: &str) -> Option<[u8; 3]> {
    let b = word.as_bytes();
    (b.len() == 3 && b.iter().all(|c| c.is_ascii_alphabetic())).then(|| [b[0] & !0x20, b[1] & !0x20, b[2] & !0x20])
}

/// One unit of `code` in dinars, times ONE: RSD is 1, others from
/// ENVARC:rate_<code>.
fn rate(code: [u8; 3]) -> Option<i128> {
    if &code == b"RSD" || &code == b"DIN" {
        return Some(ONE);
    }
    let mut name = *b"rate_xxx";
    for k in 0..3 {
        name[5 + k] = code[k] | 0x20;
    }
    let v = var_value(&name)?;
    eval(core::str::from_utf8(v).ok()?).filter(|&r| r > 0)
}

/// The result of a conversion, or why not.
enum Conv {
    Done(i128, &'static str, &'static str),
    Money(i128, [u8; 3], [u8; 3]),
    NoRate([u8; 3]),
    Kinds,
}

/// `<number> <unit> [to|in|u|na] <unit>`; None when it is not that shape.
fn conversion(text: &str) -> Option<(i128, Conv)> {
    let t = text.trim();
    // The number may be a sum ("2*3 km in m"): up to the first letter.
    let cut = t.find(|c: char| c.is_alphabetic() || c == '°')?;
    let v = eval(t[..cut].trim())?;
    // The first word is the unit it is in (so "5 in to cm" works), then
    // the joining word, then the unit it goes to.
    let mut all = t[cut..].split_whitespace();
    let from = all.next()?;
    let mut w = all.filter(|x| !["to", "in", "into", "u", "na", "="].iter().any(|s| x.eq_ignore_ascii_case(s)));
    let to = w.next()?;
    if w.next().is_some() {
        return None;
    }
    if let (Some(a), Some(b)) = (unit(from), unit(to)) {
        if a.kind != b.kind {
            return Some((v, Conv::Kinds));
        }
        let out = if a.kind == TEMP {
            // To Celsius, then out.
            let c = match a.base {
                0 => v,
                1 => (v - 32 * ONE) * 5 / 9,
                _ => v - 273_150_000,
            };
            match b.base {
                0 => c,
                1 => c * 9 / 5 + 32 * ONE,
                _ => c + 273_150_000,
            }
        } else {
            v.checked_mul(a.base)? / b.base
        };
        return Some((v, Conv::Done(out, a.shown, b.shown)));
    }
    let (a, b) = (currency(from)?, currency(to)?);
    let ra = match rate(a) {
        Some(r) => r,
        None => return Some((v, Conv::NoRate(a))),
    };
    let rb = match rate(b) {
        Some(r) => r,
        None => return Some((v, Conv::NoRate(b))),
    };
    Some((v, Conv::Money(v.checked_mul(ra)? / rb, a, b)))
}

/// Prints the answer to a conversion and puts it on the clipboard; false
/// when `text` is no conversion.
pub fn convert(text: &str) -> bool {
    let Some((v, c)) = conversion(text) else { return false };
    match c {
        Conv::Done(out, a, b) => {
            let o = shown(out, 4);
            println!("{} {} = {} {}", shown(v, 4).as_str(), a, o.as_str(), b);
            clip(o.as_str());
        }
        Conv::Money(out, a, b) => {
            let o = shown(out, 2);
            println!(
                "{} {} = {} {}  ({})",
                shown(v, 2).as_str(),
                core::str::from_utf8(&a).unwrap_or("?"),
                o.as_str(),
                core::str::from_utf8(&b).unwrap_or("?"),
                tr("po kursu koji si upisao; KURS menja", "at the rate you typed; RATE changes it").as_str()
            );
            clip(o.as_str());
        }
        Conv::NoRate(code) => {
            let code = core::str::from_utf8(&code).unwrap_or("?");
            println!(
                "{} {}. {} RATE {} <{}>",
                tr("Nema kursa za", "No rate for").as_str(),
                code,
                tr("Neo ga ne skida sam; upiši ga:", "Neo never fetches one; type it:").as_str(),
                code,
                tr("dinara za 1", "dinars for 1").as_str()
            );
        }
        Conv::Kinds => println!(
            "{}",
            tr(
                "Te jedinice se ne pretvaraju jedna u drugu (na primer metri u kilograme).",
                "Those units do not turn into each other (metres into kilograms, say)."
            )
        ),
    }
    true
}

fn clip(text: &str) {
    crate::clip::set(text.as_bytes());
}

/// CALC <sum> (SR RACUNAJ): decimals, %, ^ and brackets; also a
/// conversion. The answer goes to the clipboard.
pub fn calc(arg: &str) {
    if let Some(v) = eval(arg) {
        let t = shown(v, 6);
        println!("{}", t.as_str());
        clip(t.as_str());
        return;
    }
    if convert(arg) {
        return;
    }
    println!(
        "CALC <sum>, for example CALC (2+3)*4, CALC 15 % of 2400, CALC 2^10, CALC 72 F in C ({})",
        tr("decimale tačkom ili zarezom", "decimals with a dot or a comma").as_str()
    );
}

/// RATE [<code> <dinars>] (SR KURS): the rates typed by hand.
pub fn rates(arg: &str) {
    let mut w = arg.split_whitespace();
    if let (Some(code), Some(v)) = (w.next().and_then(currency), w.next()) {
        let Some(val) = eval(v).filter(|&r| r > 0) else {
            println!("RATE <EUR|USD|CHF|...> <{}>", tr("dinara za 1", "dinars for 1").as_str());
            return;
        };
        let mut line = Txt::new();
        line.push("save rate_");
        for c in code {
            line.push(core::str::from_utf8(&[c | 0x20]).unwrap_or(""));
        }
        line.push(" ");
        line.push(shown(val, 6).as_str());
        setenv(line.as_str());
        println!(
            "{} 1 {} = {} RSD",
            tr("Kurs sačuvan:", "Rate kept:").as_str(),
            core::str::from_utf8(&code).unwrap_or("?"),
            shown(val, 4).as_str()
        );
        return;
    }
    println!(
        "{}",
        tr(
            "Kursevi koje si upisao (Neo ih nikad ne skida sam): RATE <kod> <dinara za 1>",
            "The rates you typed (Neo never fetches them): RATE <code> <dinars for 1>"
        )
    );
    let mut any = false;
    for code in [b"EUR", b"USD", b"CHF", b"GBP", b"BAM", b"HUF", b"RON", b"BGN", b"MKD", b"CNY", b"JPY", b"RUB"] {
        if let Some(r) = rate(*code) {
            println!("  1 {} = {} RSD", core::str::from_utf8(code).unwrap_or("?"), shown(r, 4).as_str());
            any = true;
        }
    }
    if !any {
        println!(
            "  {}",
            tr("(još nijedan; na primer RATE EUR 117,2)", "(none yet; for example RATE EUR 117.2)").as_str()
        );
    }
}

/// For DO and FIND ALL (Win+Space): answers a sum or a conversion at
/// once; true when it did.
pub fn quick(text: &str) -> bool {
    let t = text.trim();
    // A sum needs an operator or a percent, so a lone number stays a search.
    if t.bytes().any(|c| matches!(c, b'+' | b'-' | b'*' | b'/' | b'^' | b'%')) {
        if let Some(v) = eval(t) {
            let s = shown(v, 6);
            println!("= {}   ({})", s.as_str(), tr("u isečcima", "on the clipboard").as_str());
            clip(s.as_str());
            return true;
        }
    }
    if conversion(t).is_some() {
        return convert(t);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(eval("2+3*4"), Some(14 * ONE));
        assert_eq!(eval("(2+3)*4-6/2"), Some(17 * ONE));
        assert_eq!(eval("7/0"), None);
        assert_eq!(eval("15 % of 2400"), Some(360 * ONE));
        assert_eq!(eval("15% od 2400"), Some(360 * ONE));
        assert_eq!(eval("2^10"), Some(1024 * ONE));
        assert_eq!(eval("1,5*2"), Some(3 * ONE));
        assert_eq!(eval("10/4"), Some(2_500_000));
    }

    #[test]
    fn units() {
        let Some((_, Conv::Done(v, _, _))) = conversion("5 inches in cm") else { panic!() };
        assert_eq!(v, 12_700_000);
        let Some((_, Conv::Done(v, _, _))) = conversion("72 F in C") else { panic!() };
        assert_eq!(v / 10_000, 2222);
        assert!(matches!(conversion("3 kg to m"), Some((_, Conv::Kinds))));
        assert!(conversion("hello world").is_none());
    }
}
