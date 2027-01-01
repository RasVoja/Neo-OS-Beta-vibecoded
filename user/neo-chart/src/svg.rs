//! The chart as an SVG: shapes and words, sharp at any size.

use crate::{draw, Chart, Pen, Side};

struct Svg<'o> {
    wide: &'o dyn Fn(&str, i32) -> i32,
    out: &'o mut dyn FnMut(&str),
}

impl Svg<'_> {
    fn num(&mut self, v: i32) {
        // 1/16 of a pixel as hundredths.
        crate::say(v as i64 * 100 / 16, '.', false, self.out);
    }
    fn colour(&mut self, c: u32) {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut b = *b"#000000";
        for k in 0..6 {
            b[6 - k] = HEX[(c >> (4 * k) & 15) as usize];
        }
        (self.out)(core::str::from_utf8(&b).unwrap_or("#000000"));
    }
    fn safe(&mut self, t: &str) {
        for c in t.chars().filter(|c| !c.is_control()) {
            match c {
                '<' => (self.out)("&lt;"),
                '>' => (self.out)("&gt;"),
                '&' => (self.out)("&amp;"),
                '"' => (self.out)("&quot;"),
                _ => (self.out)(c.encode_utf8(&mut [0; 4])),
            }
        }
    }
}

impl Pen for Svg<'_> {
    fn area(&mut self, at: &[(i32, i32)], colour: u32) {
        (self.out)("<polygon fill=\"");
        self.colour(colour);
        (self.out)("\" points=\"");
        for (k, p) in at.iter().enumerate() {
            if k > 0 {
                (self.out)(" ");
            }
            self.num(p.0);
            (self.out)(",");
            self.num(p.1);
        }
        (self.out)("\"/>\n");
    }
    fn text(&mut self, t: &str, (x, y): (i32, i32), side: Side, size: i32, bold: bool, colour: u32) {
        (self.out)("<text x=\"");
        self.num(x * 16);
        (self.out)("\" y=\"");
        self.num(y * 16);
        (self.out)("\" font-size=\"");
        self.num(size * 16);
        (self.out)(match side {
            Side::Left => "\"",
            Side::Middle => "\" text-anchor=\"middle\"",
            Side::Right => "\" text-anchor=\"end\"",
        });
        if bold {
            (self.out)(" font-weight=\"bold\"");
        }
        (self.out)(" fill=\"");
        self.colour(colour);
        (self.out)("\">");
        self.safe(t);
        (self.out)("</text>\n");
    }
    fn wide(&self, t: &str, size: i32) -> i32 {
        (self.wide)(t, size)
    }
}

/// The whole file, `w` x `h`; `point` is the decimal sign and `wide` says
/// how wide words are in the font the file names.
pub fn write(
    c: &Chart,
    (w, h): (i32, i32),
    colours: &[u32],
    point: char,
    wide: &dyn Fn(&str, i32) -> i32,
    out: &mut dyn FnMut(&str),
) {
    let mut s = Svg { wide, out };
    (s.out)("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 ");
    s.num(w * 16);
    (s.out)(" ");
    s.num(h * 16);
    (s.out)("\" font-family=\"Noto Sans, Arial, sans-serif\">\n<title>");
    s.safe(c.title);
    (s.out)("</title>\n");
    draw(c, (w, h), colours, point, &mut s);
    (s.out)("</svg>\n");
}
