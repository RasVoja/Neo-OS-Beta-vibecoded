//! The small bar over marked words (step 1677): font, size, bold, colour
//! and a link, right where the eyes are.
//!
//! End user: mark words with the mouse; the bar stands over them and goes
//! as soon as you type. Power user: `QUILL MINIBAR ON|OFF`, or the buttons
//! you want, `QUILL MINIBAR bold,italics,link`; `ENVARC:quillmini`.
//!
//! Inspired by: the mini toolbar of Word 2007, the bar of Google Docs (2006).

use crate::quillkeys;
use crate::quillpage::{Env, Page};
use crate::quillpaper::Set;
use crate::quillwin::{h, Doc, LH};
use crate::shellbar::{face, tint};
use crate::{tr, Txt};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use neo_gfx::Canvas;
use neo_page::COLOR;
use neo_rt::println;

const USUAL: &str = "font,smaller,larger,bold,italics,underline,colour,marker,link";
const MOST: usize = 12;
const HIGH: i32 = 28;

/// Where a list opened from the bar goes, x and y in 16 bits each; 0 none.
static FROM: AtomicU32 = AtomicU32::new(0);

fn set() -> &'static str {
    crate::looks::now_text(b"quillmini").trim()
}

pub fn on() -> bool {
    !set().eq_ignore_ascii_case("off")
}

fn acts() -> impl Iterator<Item = &'static str> {
    let own = set();
    let own = if own.is_empty() || own.eq_ignore_ascii_case("on") { USUAL } else { own };
    own.split(',').filter_map(|w| quillkeys::known(w.trim())).map(|a| a.0).take(MOST)
}

fn wide(act: &str) -> i32 {
    match act {
        "font" => 112,
        _ => 25,
    }
}

/// The place of the bar while it shows.
pub struct Mini {
    at: Option<(i32, i32)>,
    /// A button was pressed: back again after it.
    pub again: bool,
}

impl Mini {
    pub const NEW: Mini = Mini { at: None, again: false };

    /// Over what is marked now, or gone.
    pub fn show(&mut self, page: &Page, doc: &Doc, env: Env, sel: Option<(usize, usize)>) {
        (self.at, self.again) = (None, false);
        let Some((from, to)) = sel.filter(|s| s.0 < s.1) else { return };
        if !on() || !page.paged() || crate::quillwrite::on() || page.kind != neo_page::Kind::Md {
            return;
        }
        let s = Set::of(doc, page.kind, env.shell, env.folder);
        let (x, y, _) = page.place.on_screen(&s, from);
        let (_, y1, tall) = page.place.on_screen(&s, to);
        let (left, seen) = crate::quillside::room();
        let long: i32 = acts().map(wide).sum::<i32>() + 8;
        let (top, low) =
            (crate::quillpaper::top(page.place.ruler) + 4, h() - LH - 12 - HIGH - crate::quillcodes::tall());
        // Over the first line; under the last when there is no room.
        let y = if y - HIGH - 8 >= top { y - HIGH - 8 } else { y1 + tall + 8 };
        self.at = Some((x.min(left + seen - long - 6).max(left + 4), y.clamp(top, low.max(top))));
    }

    pub fn hide(&mut self) -> bool {
        self.at.take().is_some()
    }

    /// A click on the bar: the keys of the button.
    pub fn click(&mut self, x: i32, y: i32) -> Option<&'static [u8]> {
        let (x0, y0) = self.at?;
        let mut at = x0 + 4;
        if !(y0..y0 + HIGH).contains(&y) {
            return None;
        }
        for act in acts() {
            let w = wide(act);
            if (at..at + w).contains(&x) {
                if matches!(act, "font" | "size" | "style" | "colour" | "marker") {
                    FROM.store((at as u32) << 16 | (y0 + HIGH + 2) as u32, Relaxed);
                }
                self.again = true;
                return Some(quillkeys::action(act));
            }
            at += w;
        }
        (x0..at + 4).contains(&x).then_some(b"")
    }

    pub fn draw(&self, c: &Canvas, page: &Page, doc: &Doc, s: &Set) {
        let Some((x0, y0)) = self.at else { return };
        let t = tint();
        let (font, _, look) = page.face_at(doc, s);
        let long = acts().map(wide).sum::<i32>() + 8;
        c.tint((x0 + 3, y0 + 3, long, HIGH), (215, 215, 215));
        c.rect(x0, y0, long, HIGH, 0xFFFFFF);
        c.frame(x0, y0, long, HIGH, t.line);
        let mut x = x0 + 4;
        for act in acts() {
            let w = wide(act);
            match act {
                "font" => {
                    c.set_clip((x, y0, w - 16, HIGH));
                    c.label(x + 4, y0 + 6, font.as_str(), t.ink);
                    c.clear_clip();
                    (0..4).for_each(|r| c.rect(x + w - 14 + r, y0 + 12 + r, 8 - 2 * r, 1, t.muted));
                    c.rect(x + w - 2, y0 + 5, 1, HIGH - 10, t.line);
                }
                _ => {
                    face(c, act, (x + 2, y0 + 3), &t);
                    let shade = match act {
                        "colour" => Some((look.color, 0x1A1A1A)),
                        "marker" => Some((look.mark, 0xFFF59A)),
                        _ => None,
                    };
                    if let Some((v, or)) = shade {
                        c.paint(x + 4, y0 + 21, 16, 3, if v & COLOR != 0 { v & 0xFFFFFF } else { or });
                    }
                }
            }
            x += w;
        }
    }
}

/// Where the next list opens, when the bar asked for it.
pub fn from() -> Option<(i32, i32)> {
    let v = FROM.swap(0, Relaxed);
    (v != 0).then_some(((v >> 16) as i32, (v & 0xFFFF) as i32))
}

/// `QUILL MINIBAR ON|OFF|<action,action…>`.
pub fn dos(rest: &str) {
    let rest = rest.trim();
    let is = |l: &[&str]| l.iter().any(|x| rest.eq_ignore_ascii_case(x));
    if is(&["on", "da"]) {
        crate::looks::keep("quillmini", "on");
    } else if is(&["off", "ne"]) {
        crate::looks::keep("quillmini", "off");
    } else if !rest.is_empty() {
        if rest.len() > 60 || rest.split(',').any(|w| quillkeys::known(w.trim()).is_none()) {
            println!(
                "{}",
                tr(
                    "QUILL MINIBAR ON|OFF|<radnja,radnja>; imena su u QUILL KEYS LIST.",
                    "QUILL MINIBAR ON|OFF|<action,action>; the names are in QUILL KEYS LIST."
                )
            );
            crate::scripts::set_rc(10);
            return;
        }
        crate::looks::keep("quillmini", rest);
    }
    let mut t = Txt::new();
    if on() {
        for (k, a) in acts().enumerate() {
            t.push(if k > 0 { ", " } else { "" });
            t.push(a);
        }
    } else {
        t.push(tr("isključena", "off").as_str());
    }
    println!("{} {}", tr("Mala traka nad obeleženim:", "The small bar over marked words:"), t);
}
