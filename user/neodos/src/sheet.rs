//! `SHEET` (SR `TABLICA`), step 761 first part: a CSV file as a table with
//! formulas, the way the Sheet view of DreamCatcher tables will compute
//! them. A cell that starts with `=` is a formula: numbers, cells (`B2`),
//! `+ - * /`, brackets, `SUM(A1:A5)`, `AVG`, `MIN`, `MAX`, `COUNT` (SR
//! `ZBIR`, `PROSEK`). Amounts keep two decimals (para, cents), so dinars
//! add up to the para. `;` or `,` between cells, found by itself; with
//! `;` a decimal comma is fine (`12,50`), as in Serbian Excel files.
//!
//! `SHEET <file.csv>` shows the table, `SHEET <file.csv> SAVE <out.csv>`
//! writes the computed values, `SHEET <file.csv> CELL B3` one cell.
//!
//! Inspired by: VisiCalc (Dan Bricklin and Bob Frankston, Apple II,
//! 1979), IronCalc (Rust, 2023), the CellBasics part of BasicWorks
//! (MorphOS, 2026).

use crate::{tr, Shell};
use neo_rt::{print, println};

const ROWS: usize = 64;
const COLS: usize = 16;
static mut TEXT: [u8; 8192] = [0; 8192];
static mut OUT: [u8; 8192] = [0; 8192];

struct Sheet<'t> {
    text: &'t str,
    cells: [[(u16, u16); COLS]; ROWS],
    rows: usize,
    cols: usize,
    comma_decimal: bool,
}

/// A value in hundredths, or why not.
type V = Result<i64, &'static str>;

impl<'t> Sheet<'t> {
    fn new(text: &'t str) -> Sheet<'t> {
        let first = text.lines().next().unwrap_or("");
        let sep =
            if first.matches(';').count() >= first.matches(',').count() && first.contains(';') { ';' } else { ',' };
        let mut s = Sheet { text, cells: [[(0, 0); COLS]; ROWS], rows: 0, cols: 0, comma_decimal: sep == ';' };
        let mut at = 0usize;
        for line in text.split_inclusive('\n') {
            if s.rows == ROWS {
                break;
            }
            let body = line.trim_end_matches(['\n', '\r']);
            if !body.is_empty() {
                let mut c = 0;
                let mut start = at;
                let mut quote = false;
                for (i, ch) in body.char_indices() {
                    if ch == '"' {
                        quote = !quote;
                    }
                    if ch == sep && !quote && c < COLS {
                        s.cells[s.rows][c] = (start as u16, (at + i) as u16);
                        c += 1;
                        start = at + i + 1;
                    }
                }
                if c < COLS {
                    s.cells[s.rows][c] = (start as u16, (at + body.len()) as u16);
                    c += 1;
                }
                s.cols = s.cols.max(c);
                s.rows += 1;
            }
            at += line.len();
        }
        s
    }

    fn raw(&self, r: usize, c: usize) -> &'t str {
        if r >= self.rows || c >= COLS {
            return "";
        }
        let (a, b) = self.cells[r][c];
        self.text[a as usize..b as usize].trim().trim_matches('"')
    }

    /// A cell's value: a number, a formula's result, or text (Err "text").
    fn value(&self, r: usize, c: usize, depth: u8) -> V {
        if depth > 16 {
            return Err("loop");
        }
        let raw = self.raw(r, c);
        if let Some(f) = raw.strip_prefix('=') {
            let mut p = Parser { s: f.as_bytes(), at: 0, sheet: self, depth };
            let v = p.sum()?;
            p.ws();
            return if p.at == p.s.len() { Ok(v) } else { Err("formula") };
        }
        number(raw, self.comma_decimal).ok_or("text")
    }
}

/// "12", "-3.5", "12,50" (with a decimal comma) as hundredths.
fn number(t: &str, comma: bool) -> Option<i64> {
    let t = t.trim();
    if t.is_empty() {
        return None;
    }
    let (neg, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t),
    };
    let dot = if comma { ',' } else { '.' };
    let (whole, frac) = t.split_once(dot).unwrap_or((t, ""));
    if whole.is_empty() && frac.is_empty() {
        return None;
    }
    if !whole.bytes().all(|b| b.is_ascii_digit()) || !frac.bytes().all(|b| b.is_ascii_digit()) || frac.len() > 2 {
        return None;
    }
    let w: i64 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let f: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    let v = w * 100 + f;
    Some(if neg { -v } else { v })
}

struct Parser<'a, 't> {
    s: &'a [u8],
    at: usize,
    sheet: &'a Sheet<'t>,
    depth: u8,
}

impl Parser<'_, '_> {
    fn ws(&mut self) {
        while self.at < self.s.len() && self.s[self.at] == b' ' {
            self.at += 1;
        }
    }
    fn peek(&mut self) -> u8 {
        self.ws();
        self.s.get(self.at).copied().unwrap_or(0)
    }
    fn sum(&mut self) -> V {
        let mut v = self.term()?;
        loop {
            match self.peek() {
                b'+' => {
                    self.at += 1;
                    v += self.term()?;
                }
                b'-' => {
                    self.at += 1;
                    v -= self.term()?;
                }
                _ => return Ok(v),
            }
        }
    }
    fn term(&mut self) -> V {
        let mut v = self.atom()?;
        loop {
            match self.peek() {
                b'*' => {
                    self.at += 1;
                    v = v * self.atom()? / 100;
                }
                b'/' => {
                    self.at += 1;
                    let d = self.atom()?;
                    if d == 0 {
                        return Err("/0");
                    }
                    v = v * 100 / d;
                }
                _ => return Ok(v),
            }
        }
    }
    /// A1 → (row 0, column 0).
    fn cell(&mut self) -> Option<(usize, usize)> {
        let c = self.s.get(self.at)?.to_ascii_uppercase();
        if !c.is_ascii_uppercase() {
            return None;
        }
        let mut e = self.at + 1;
        while e < self.s.len() && self.s[e].is_ascii_digit() {
            e += 1;
        }
        if e == self.at + 1 {
            return None;
        }
        let r: usize = core::str::from_utf8(&self.s[self.at + 1..e]).ok()?.parse().ok()?;
        self.at = e;
        Some((r.max(1) - 1, (c - b'A') as usize))
    }
    fn atom(&mut self) -> V {
        let c = self.peek();
        if c == b'-' {
            self.at += 1;
            return Ok(-self.atom()?);
        }
        if c == b'(' {
            self.at += 1;
            let v = self.sum()?;
            if self.peek() != b')' {
                return Err("formula");
            }
            self.at += 1;
            return Ok(v);
        }
        if c.is_ascii_digit() {
            let mut e = self.at;
            while e < self.s.len() && (self.s[e].is_ascii_digit() || self.s[e] == b'.') {
                e += 1;
            }
            let t = core::str::from_utf8(&self.s[self.at..e]).unwrap_or("");
            self.at = e;
            return number(t, false).ok_or("formula");
        }
        // A function over a range: NAME(A1:B3).
        let mut e = self.at;
        while e < self.s.len() && self.s[e].is_ascii_alphabetic() {
            e += 1;
        }
        if e < self.s.len() && self.s[e] == b'(' && e - self.at >= 3 {
            let name = core::str::from_utf8(&self.s[self.at..e]).unwrap_or("");
            self.at = e + 1;
            self.ws();
            let a = self.cell().ok_or("formula")?;
            let b = if self.peek() == b':' {
                self.at += 1;
                self.ws();
                self.cell().ok_or("formula")?
            } else {
                a
            };
            if self.peek() != b')' {
                return Err("formula");
            }
            self.at += 1;
            let (mut total, mut n, mut lo, mut hi) = (0i64, 0i64, i64::MAX, i64::MIN);
            for r in a.0.min(b.0)..=a.0.max(b.0) {
                for c in a.1.min(b.1)..=a.1.max(b.1) {
                    // Text and empty cells are left out, as in a spreadsheet.
                    if let Ok(v) = self.sheet.value(r, c, self.depth + 1) {
                        total += v;
                        n += 1;
                        lo = lo.min(v);
                        hi = hi.max(v);
                    }
                }
            }
            let is = |names: &[&str]| names.iter().any(|x| name.eq_ignore_ascii_case(x));
            return if is(&["SUM", "ZBIR"]) {
                Ok(total)
            } else if is(&["AVG", "AVERAGE", "PROSEK"]) {
                Ok(if n == 0 { 0 } else { total / n })
            } else if is(&["MIN"]) {
                Ok(if n == 0 { 0 } else { lo })
            } else if is(&["MAX"]) {
                Ok(if n == 0 { 0 } else { hi })
            } else if is(&["COUNT", "BROJ"]) {
                Ok(n * 100)
            } else {
                Err("function")
            };
        }
        if let Some((r, c)) = self.cell() {
            return match self.sheet.value(r, c, self.depth + 1) {
                Err("text") if self.sheet.raw(r, c).is_empty() => Ok(0),
                v => v,
            };
        }
        Err("formula")
    }
}

/// Hundredths as text: 12 or 12.50 (12,50 with a decimal comma).
fn show(v: i64, comma: bool, buf: &mut [u8; 32]) -> &str {
    let mut t = crate::Txt::new();
    let neg = v < 0;
    let a = v.unsigned_abs();
    if neg {
        t.push("-");
    }
    let mut d = [0u8; 20];
    let mut k = d.len();
    let mut w = a / 100;
    loop {
        k -= 1;
        d[k] = b'0' + (w % 10) as u8;
        w /= 10;
        if w == 0 {
            break;
        }
    }
    t.push(core::str::from_utf8(&d[k..]).unwrap_or("0"));
    if a % 100 != 0 {
        t.push(if comma { "," } else { "." });
        let f = a % 100;
        let two = [b'0' + (f / 10) as u8, b'0' + (f % 10) as u8];
        t.push(core::str::from_utf8(&two).unwrap_or("00"));
    }
    let k = t.as_str().len().min(32);
    buf[..k].copy_from_slice(&t.as_str().as_bytes()[..k]);
    core::str::from_utf8(&buf[..k]).unwrap_or("")
}

fn cell_text<'a>(s: &'a Sheet, r: usize, c: usize, buf: &'a mut [u8; 32]) -> &'a str {
    match s.value(r, c, 0) {
        Ok(v) => show(v, s.comma_decimal, buf),
        Err("text") => s.raw(r, c),
        Err(e) => {
            let k = e.len().min(30);
            buf[0] = b'#';
            buf[1..1 + k].copy_from_slice(&e.as_bytes()[..k]);
            core::str::from_utf8(&buf[..1 + k]).unwrap_or("#")
        }
    }
}

pub fn command(shell: &mut Shell, arg: &str) {
    let mut w = arg.split_whitespace();
    let file = w.next().unwrap_or("");
    if file.is_empty() {
        println!("SHEET <file.csv|file.xlsx> [CELL <A1> | SAVE <out.csv|out.xlsx>]  (TABLICA)");
        return;
    }
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(TEXT) };
    let n = if file.to_ascii_lowercase_ends(".xlsx") {
        // Step 761b: an Excel or LibreOffice .xlsx file, its first sheet
        // made into CSV text here, formulas kept.
        let raw = unsafe { &mut *core::ptr::addr_of_mut!(XLSX) };
        let Some(k) = shell.read_all(file, raw) else {
            crate::no_file(file);
            return;
        };
        match xlsx_to_csv(&raw[..k], buf) {
            Ok(n) => n,
            Err(why) => {
                println!("SHEET: {}", why.as_str());
                return;
            }
        }
    } else {
        let Some(n) = shell.read_all(file, buf) else {
            crate::no_file(file);
            return;
        };
        n
    };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let s = Sheet::new(text);
    let what = w.next().unwrap_or("");
    let mut b = [0u8; 32];
    if what.eq_ignore_ascii_case("cell") || what.eq_ignore_ascii_case("celija") {
        let name = w.next().unwrap_or("A1");
        let mut p = Parser { s: name.as_bytes(), at: 0, sheet: &s, depth: 0 };
        let Some((r, c)) = p.cell() else {
            println!("SHEET: {}", tr("ćelija kao B3", "a cell like B3"));
            return;
        };
        println!("{} = {}   ({})", name, cell_text(&s, r, c, &mut b), s.raw(r, c));
        return;
    }
    if what.eq_ignore_ascii_case("save") || what.eq_ignore_ascii_case("sacuvaj") {
        let to = w.next().unwrap_or("");
        if to.to_ascii_lowercase_ends(".xlsx") {
            // Step 761c: the table as an .xlsx file, formulas kept.
            match csv_to_xlsx(&s) {
                Ok(n) => {
                    let data = unsafe { &(&*core::ptr::addr_of!(XLSX))[..n] };
                    if shell.put(to, data) {
                        println!(
                            "{} {} ({} {}, .xlsx)",
                            tr("Tablica zapisana u", "Sheet written to"),
                            to,
                            s.rows,
                            tr("redova", "rows")
                        );
                    }
                }
                Err(why) => println!("SHEET: {}", why.as_str()),
            }
            return;
        }
        let out = unsafe { &mut *core::ptr::addr_of_mut!(OUT) };
        let mut m = 0;
        let sep = if s.comma_decimal { ";" } else { "," };
        for r in 0..s.rows {
            for c in 0..s.cols {
                let t = cell_text(&s, r, c, &mut b);
                let piece: [&str; 2] = [if c > 0 { sep } else { "" }, t];
                for p in piece {
                    let k = p.len().min(out.len() - m);
                    out[m..m + k].copy_from_slice(&p.as_bytes()[..k]);
                    m += k;
                }
            }
            if m < out.len() {
                out[m] = b'\n';
                m += 1;
            }
        }
        if shell.put(to, &out[..m]) {
            println!(
                "{} {} ({} {})",
                tr("Vrednosti zapisane u", "Values written to"),
                to,
                s.rows,
                tr("redova", "rows")
            );
        }
        return;
    }
    // The table: column widths from the values.
    let mut width = [1usize; COLS];
    for r in 0..s.rows {
        for (c, wd) in width.iter_mut().enumerate().take(s.cols) {
            *wd = (*wd).max(cell_text(&s, r, c, &mut b).chars().count().min(24));
        }
    }
    print!("    ");
    for (c, wd) in width.iter().enumerate().take(s.cols) {
        print!(" {:<w$}", (b'A' + c as u8) as char, w = wd);
    }
    println!();
    for r in 0..s.rows {
        print!("{:>3} ", r + 1);
        for (c, wd) in width.iter().enumerate().take(s.cols) {
            let t = cell_text(&s, r, c, &mut b);
            let numeric = s.value(r, c, 0).is_ok();
            if numeric {
                print!(" {:>w$}", t, w = wd);
            } else {
                print!(" {:<w$}", t, w = wd);
            }
        }
        println!();
    }
}

trait EndsLower {
    fn to_ascii_lowercase_ends(&self, ext: &str) -> bool;
}
impl EndsLower for str {
    fn to_ascii_lowercase_ends(&self, ext: &str) -> bool {
        self.len() >= ext.len() && self[self.len() - ext.len()..].eq_ignore_ascii_case(ext)
    }
}

static mut XLSX: [u8; 65_536] = [0; 65_536];
static mut STRINGS: [u8; 16_384] = [0; 16_384];
static mut SHEET1: [u8; 65_536] = [0; 65_536];

/// The text of one shared string `<si>` (all its `<t>` runs together).
fn shared(xml: &str, index: usize) -> &str {
    let mut rest = xml;
    for _ in 0..index {
        match rest.find("</si>") {
            Some(i) => rest = &rest[i + 5..],
            None => return "",
        }
    }
    let Some(start) = rest.find("<si") else { return "" };
    let si = &rest[start..rest.find("</si>").unwrap_or(rest.len())];
    // The first <t>'s text is enough for a table cell.
    let Some(t) = si.find("<t") else { return "" };
    let body = &si[t..];
    let Some(gt) = body.find('>') else { return "" };
    let body = &body[gt + 1..];
    &body[..body.find("</t>").unwrap_or(body.len())]
}

/// Column number of a cell name ("C7" is 2).
fn column(r: &str) -> usize {
    r.bytes()
        .take_while(|b| b.is_ascii_alphabetic())
        .fold(0, |a, b| a * 26 + (b.to_ascii_uppercase() - b'A' + 1) as usize)
        .saturating_sub(1)
}

/// The first sheet of an .xlsx as CSV text (`,` between cells) in `out`.
pub fn xlsx_to_csv(raw: &[u8], out: &mut [u8]) -> Result<usize, neo_rt::lang::Txt> {
    let say = |sr: &str, en: &str| tr(sr, en);
    let zip = neo_zip::Archive::open(raw).map_err(|_| {
        say("nije .xlsx (nije zip ili je veći od 64 KB)", "not an .xlsx (not a zip, or larger than 64 KB)")
    })?;
    let ss = unsafe { &mut *core::ptr::addr_of_mut!(STRINGS) };
    let sn = match zip.find("xl/sharedStrings.xml") {
        Some(e) => zip.unpack(&e, ss).unwrap_or(0),
        None => 0,
    };
    let strings = core::str::from_utf8(&ss[..sn]).unwrap_or("");
    let sh = unsafe { &mut *core::ptr::addr_of_mut!(SHEET1) };
    let e = zip
        .find("xl/worksheets/sheet1.xml")
        .ok_or_else(|| say("u fajlu nema prvog lista", "the file has no first sheet"))?;
    let n = zip.unpack(&e, sh).map_err(|_| say("list je prevelik ili oštećen", "the sheet is too large or broken"))?;
    let xml = core::str::from_utf8(&sh[..n]).unwrap_or("");
    let mut m = 0;
    let mut put = |s: &str, m: &mut usize| {
        let k = s.len().min(out.len() - *m);
        out[*m..*m + k].copy_from_slice(&s.as_bytes()[..k]);
        *m += k;
    };
    let mut rest = xml;
    while let Some(r) = rest.find("<row") {
        let row_end = rest[r..].find("</row>").map_or(rest.len(), |i| r + i);
        let mut row = &rest[r..row_end];
        let mut col = 0;
        while let Some(c) = row.find("<c ") {
            let cell = &row[c..];
            let head_end = cell.find('>').unwrap_or(cell.len());
            let head = &cell[..head_end];
            let closed = head.ends_with('/');
            let end = if closed { head_end + 1 } else { cell.find("</c>").map_or(cell.len(), |i| i + 4) };
            let body = &cell[..end];
            let name = head.split("r=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("");
            let want = if name.is_empty() { col } else { column(name) };
            while col < want {
                if col > 0 {
                    put(",", &mut m);
                }
                col += 1;
            }
            if col > 0 {
                put(",", &mut m);
            }
            let kind = head.split("t=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("");
            let between = |tag: &str| -> Option<&str> {
                let a = body.find(tag)?;
                let b = &body[a..];
                let g = b.find('>')? + 1;
                Some(&b[g..b.find("</")?])
            };
            if let Some(f) = between("<f") {
                put("=", &mut m);
                put(f, &mut m);
            } else if let Some(v) = between("<v") {
                if kind == "s" {
                    put(shared(strings, v.trim().parse().unwrap_or(0)), &mut m);
                } else {
                    put(v, &mut m);
                }
            } else if let Some(t) = between("<t") {
                put(t, &mut m);
            }
            col += 1;
            row = &cell[end.min(cell.len())..];
        }
        put("\n", &mut m);
        rest = &rest[row_end..];
        if !rest.starts_with("</row>") {
            break;
        }
        rest = &rest[6..];
    }
    Ok(m)
}

/// The sheet as a small .xlsx in XLSX (step 761c): one sheet, numbers as
/// numbers, words as inline text, formulas with their values. Returns the
/// file's length.
fn csv_to_xlsx(s: &Sheet) -> Result<usize, neo_rt::lang::Txt> {
    let xml = unsafe { &mut *core::ptr::addr_of_mut!(SHEET1) };
    let mut m = 0;
    let mut put = |t: &str, m: &mut usize| {
        let k = t.len().min(xml.len() - *m);
        xml[*m..*m + k].copy_from_slice(&t.as_bytes()[..k]);
        *m += k;
    };
    let esc = |t: &str, put: &mut dyn FnMut(&str)| {
        for c in t.chars() {
            match c {
                '&' => put("&amp;"),
                '<' => put("&lt;"),
                '>' => put("&gt;"),
                '"' => put("&quot;"),
                _ => {
                    let mut b = [0u8; 4];
                    put(c.encode_utf8(&mut b));
                }
            }
        }
    };
    put("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>", &mut m);
    let mut b = [0u8; 32];
    for r in 0..s.rows {
        let mut num = [0u8; 20];
        put("<row r=\"", &mut m);
        put(crate::number_text(r as u64 + 1, &mut num), &mut m);
        put("\">", &mut m);
        for c in 0..s.cols {
            let raw = s.raw(r, c).trim();
            if raw.is_empty() {
                continue;
            }
            let mut name = [0u8; 8];
            name[0] = b'A' + c as u8;
            let nl = crate::number_text(r as u64 + 1, &mut num).len();
            name[1..1 + nl].copy_from_slice(crate::number_text(r as u64 + 1, &mut num).as_bytes());
            let name = core::str::from_utf8(&name[..1 + nl]).unwrap_or("A1");
            let value = cell_text(s, r, c, &mut b);
            let numeric = s.value(r, c, 0).is_ok();
            put("<c r=\"", &mut m);
            put(name, &mut m);
            if let Some(f) = raw.strip_prefix('=') {
                put("\"><f>", &mut m);
                esc(f, &mut |t| put(t, &mut m));
                put("</f><v>", &mut m);
                put(value.replace_comma_dot().as_str(), &mut m);
                put("</v></c>", &mut m);
            } else if numeric {
                put("\"><v>", &mut m);
                put(value.replace_comma_dot().as_str(), &mut m);
                put("</v></c>", &mut m);
            } else {
                put("\" t=\"inlineStr\"><is><t>", &mut m);
                esc(raw, &mut |t| put(t, &mut m));
                put("</t></is></c>", &mut m);
            }
        }
        put("</row>", &mut m);
    }
    put("</sheetData></worksheet>\n", &mut m);
    if m == xml.len() {
        return Err(tr("tablica je prevelika za .xlsx", "the sheet is too large for .xlsx"));
    }
    let sheet = unsafe { &(&*core::ptr::addr_of!(SHEET1))[..m] };
    let out = unsafe { &mut *core::ptr::addr_of_mut!(XLSX) };
    let (date, time) = neo_zip::dos_time(neo_rt::clock());
    let mut z = neo_zip::Writer::new(out);
    let parts: [(&str, &[u8]); 5] = [
        ("[Content_Types].xml", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/></Types>"),
        ("_rels/.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"),
        ("xl/workbook.xml", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets><sheet name=\"Neo\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"),
        ("xl/_rels/workbook.xml.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/></Relationships>"),
        ("xl/worksheets/sheet1.xml", sheet),
    ];
    for (name, data) in parts {
        z.add_packed(name, data, date, time)
            .map_err(|_| tr("tablica je prevelika za .xlsx", "the sheet is too large for .xlsx"))?;
    }
    z.finish().map_err(|_| tr("tablica je prevelika za .xlsx", "the sheet is too large for .xlsx"))
}

trait CommaDot {
    fn replace_comma_dot(&self) -> neo_rt::lang::Txt;
}
impl CommaDot for str {
    fn replace_comma_dot(&self) -> neo_rt::lang::Txt {
        let mut t = neo_rt::lang::Txt::new();
        for ch in self.chars().filter(|c| *c != ' ' && *c != '\u{a0}') {
            let mut b = [0u8; 4];
            t.push(if ch == ',' { "." } else { ch.encode_utf8(&mut b) });
        }
        t
    }
}
