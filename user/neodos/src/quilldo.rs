//! What the buttons, lists, forms and the mouse of Quill's page view do to
//! the document (steps 1602 to 1610). The strip, the menu and the keys
//! all end here, so each of them does the same.
//!
//! End user: press, pick, pull. Power user: the same from Neo DOS with
//! `QUILL FONT`, `STYLE`, `PAGE`, `TABLE` and `COUNT` (quill.rs).
//!
//! Inspired by: Word's formatting toolbar and ruler (1989 to 1993).

use crate::quillbig::Near;
use crate::quilldress::{Panel, What, PALETTE, SIZES};
use crate::quillpage::{Ask, Dress, Env, Page};
use crate::quillpaper::{Set, ZOOMS};
use crate::quillstyle::{self, NAMES};
use crate::quillwin::{Doc, Drag};
use crate::Txt;
use neo_page::edit::Text;
use neo_page::rich::{self, Align, Border, Side, Stop, STYLES};
use neo_page::{sheet, Kind, What as Is, COLOR};

pub type Marked = Option<(usize, usize)>;

pub enum Did {
    /// The text changed; what is marked now.
    Text(Marked),
    Ask(Ask),
    /// A new document from row `k` of the templates (Quill's, the owner's
    /// own, then *save this one*).
    New(usize),
    /// Another list, by its key.
    Open(u8),
    /// Pages from, to, and what to make (`quilldress::PRINT`).
    Print(i32, i32, i32),
}

fn set<'a>(page: &Page, doc: &'a Doc<'a>, e: Env<'a>) -> Set<'a> {
    Set::of(doc, page.kind, e.shell, e.folder)
}

/// Keys that change the text at once, without a list.
pub fn silent(c: u8) -> bool {
    matches!(c, b'f' | b'g'..=b'j' | b'u'..=b'x' | b'+' | b'-')
}

/// Attributes on the marked paragraphs, which stay marked.
fn dress_blocks(page: &mut Page, doc: &mut Doc, sel: Marked, f: &dyn Fn(&mut rich::Attrs)) -> Marked {
    // Of what changes only the first paragraph's own line stands before
    // the marked words' start, and nothing after their end.
    let line = |doc: &Doc, at: usize| {
        doc.text()[at..].split_inclusive('\n').next().map_or(0, |l| if rich::is_attrs(l) { l.len() } else { 0 })
    };
    let kept = sel.map(|(s, e)| {
        let b = neo_page::big::begins(doc.text(), page.kind, &doc.big.block(doc.text(), s));
        (b, line(doc, b), doc.n - e)
    });
    page.block_attrs(doc, sel, f);
    let sel = kept.zip(sel).map(|((b, was, tail), (s, _))| {
        let e = doc.n - tail;
        ((s + line(doc, b)).saturating_sub(was).min(e), e)
    });
    if let Some((_, e)) = sel {
        doc.at = e;
    }
    sel
}

pub fn key(page: &mut Page, doc: &mut Doc, e: Env, c: u8, sel: Marked) -> Marked {
    let align = |a: Align| move |x: &mut rich::Attrs| x.align = Some(a);
    let at = sel.map_or(doc.at, |s| s.1);
    let look = neo_page::look_in(doc.text(), page.kind, &doc.big.block(doc.text(), at), at);
    let wait = page.wait.unwrap_or_default();
    let raise = |r: i8| Some(if wait.raise.unwrap_or(look.raise) == r { 0 } else { r });
    match c {
        b'f' => {
            let under = Some(!wait.under.unwrap_or(look.under));
            return page.dress(doc, Dress { under, ..Dress::default() }, false, sel);
        }
        b'+' | b'-' => {
            let half = page.face_at(doc, &set(page, doc, e)).1;
            let next = match c {
                b'+' => SIZES.iter().find(|s| **s * 2 > half),
                _ => SIZES.iter().rfind(|s| **s * 2 < half),
            };
            let Some(size) = next.map(|s| s * 2) else { return sel };
            return page.dress(doc, Dress { size: Some(size), ..Dress::default() }, false, sel).or(sel);
        }
        b'w' => return page.dress(doc, Dress { raise: raise(1), ..Dress::default() }, false, sel),
        b'x' => return page.dress(doc, Dress { raise: raise(-1), ..Dress::default() }, false, sel),
        b'v' => return page.dress(doc, Dress::default(), true, sel),
        b'g' => return dress_blocks(page, doc, sel, &align(Align::Left)),
        b'h' => return dress_blocks(page, doc, sel, &align(Align::Center)),
        b'i' => return dress_blocks(page, doc, sel, &align(Align::Right)),
        b'j' => return dress_blocks(page, doc, sel, &align(Align::Justify)),
        // A new page before this paragraph, or no more.
        b'u' => {
            let now = neo_page::attrs(doc.text(), page.kind, &page.block(doc)).page;
            dress_blocks(page, doc, None, &|x| x.page = !now)
        }
        _ => sel,
    }
}

/// Opens the list or form of a key, on what the cursor has now.
pub fn open(page: &Page, doc: &Doc, e: Env, c: u8, sel: Marked) -> Option<Panel> {
    let s = set(page, doc, e);
    let under = |k: u8| crate::quillstrip::under(&[0x1B, b'{', k]);
    let (font, half, look) = page.face_at(doc, &s);
    let b = page.block(doc);
    let style = neo_page::style_of(s.t, s.kind, &b);
    let own = neo_page::attrs(s.t, s.kind, &b);
    let shade = |v: u32| PALETTE.iter().position(|p| v & COLOR != 0 && *p == v & 0xFFFFFF).unwrap_or(0);
    let list = |w: What, k: u8, at: usize| Some(Panel::new(w, under(k)).near(crate::quillmini::from()).at(at));
    match c {
        b'a' => list(What::Styles, c, STYLES.iter().position(|x| *x == style).unwrap_or(0)),
        b'b' => {
            let names = crate::quillfont::names();
            let is = |n: &str| names.iter().position(|x| x.as_str().eq_ignore_ascii_case(n));
            let at = is(font.as_str()).or_else(|| crate::quillfont::stand_in(font.as_str()).and_then(is));
            list(What::Fonts, c, crate::quillfont::row_of(at.unwrap_or(0)))
        }
        b'F' => {
            crate::quillfont::named(s.t, &s.sheet);
            list(What::Used, b'b', 0)
        }
        b'c' => list(What::Sizes, c, SIZES.iter().position(|x| *x * 2 >= half).unwrap_or(4)),
        b'd' => list(What::Colour, c, shade(look.color)),
        b'e' => list(What::Marker, c, if look.mark & COLOR != 0 { shade(look.mark) } else { 34 }),
        b'm' if matches!(b.what, Is::Cell { .. }) => list(What::Table, c, 0),
        b'm' => list(What::Grid, c, 0x22),
        b'p' if b.what == Is::Picture => Some(Panel::new(What::Picture, crate::quillstrip::under(b"\x1bOn")).at(0)),
        b'n' => {
            let at = ZOOMS.iter().position(|z| *z == page.place.zoom).unwrap_or(5);
            Some(Panel::new(What::Zoom, 9999).at(at))
        }
        b't' => {
            let mut p = Panel::new(What::Templates, under(c)).at(0);
            (p.mine, p.mine_n) = crate::quillcmd::mine(e.shell);
            Some(p)
        }
        b'k' => {
            let mut p = Panel::new(What::Para, 0);
            let a = s.sheet.get(style).over(&own);
            let tw = |v: Option<i16>| v.unwrap_or(0) as i32;
            let align = match a.align.unwrap_or(Align::Left) {
                Align::Left => 0,
                Align::Center => 1,
                Align::Right => 2,
                Align::Justify => 3,
            };
            let v = [
                align,
                a.line.unwrap_or(115) as i32,
                tw(a.before),
                tw(a.after),
                tw(a.first),
                tw(a.left),
                tw(a.right),
                own.page as i32,
            ];
            v.iter().enumerate().for_each(|(k, v)| p.field[k].v = *v);
            Some(p)
        }
        b'l' => {
            let mut p = Panel::new(What::Paper, 0);
            let q = &s.paper;
            let v = [q.size() as i32, q.landscape() as i32, q.top, q.right, q.bottom, q.left, 0, 0, q.first as i32];
            v.iter().enumerate().for_each(|(k, v)| p.field[k].v = *v);
            p.words[0].push(q.header);
            p.words[1].push(q.footer);
            Some(p)
        }
        b'q' => {
            let mut p = Panel::new(What::Print, 0);
            let pages = s.pages();
            (p.field[0].v, p.field[1].v) = (1, pages);
            Some(p)
        }
        b'o' => {
            let mut p = Panel::new(What::Count, 0);
            p.size = (s.t.len(), doc.big.opened.get());
            p.counted[0] = count(s.t, true, None);
            p.counted[0][0] = if page.fonts { s.pages() as u32 } else { 0 };
            if sel.is_some() {
                p.counted[1] = count(s.t, true, sel);
            }
            Some(p)
        }
        _ => None,
    }
}

/// Pages (0 here), words, letters with and without spaces, paragraphs: of
/// the text on the page, without its marks.
pub fn count(t: &str, styled: bool, sel: Marked) -> [u32; 5] {
    let mut n = [0u32; 5];
    let within = |at: usize| sel.is_none_or(|(s, e)| at >= s && at < e);
    if styled {
        return count_in(t, Kind::Md, (0, t.len()), sel);
    }
    {
        let mut word = false;
        for (at, ch) in t.char_indices().filter(|c| within(c.0)) {
            let gap = ch.is_whitespace();
            n[1] += (!gap && !word) as u32;
            word = !gap;
            n[2] += (ch != '\n') as u32;
            n[3] += !gap as u32;
            n[4] += (ch == '\n' && at > 0 && !t[..at].ends_with('\n')) as u32;
        }
    }
    n
}

/// The same in one part of a document with styles (step 1660).
pub fn count_in(t: &str, kind: Kind, part: (usize, usize), sel: Marked) -> [u32; 5] {
    let mut n = [0u32; 5];
    let within = |at: usize| sel.is_none_or(|(s, e)| at >= s && at < e);
    neo_page::blocks_in(t, kind, part, &mut |b| {
        if b.what.is_object() {
            return;
        }
        let (mut word, mut some) = (false, false);
        neo_page::letters(t, kind, b, &mut |l| {
            if !within(l.at) {
                word = false;
                return;
            }
            let gap = l.ch.is_whitespace();
            n[1] += (!gap && !word) as u32;
            word = !gap;
            n[2] += (l.ch != '\n') as u32;
            n[3] += !gap as u32;
            some |= !gap;
        });
        n[4] += some as u32;
    });
    n
}

/// Does what was picked in a list (`Some(row)`) or said in a form.
pub fn panel(page: &mut Page, doc: &mut Doc, e: Env, p: &Panel, pick: Option<u32>, sel: Marked) -> Did {
    let k = pick.unwrap_or(0) as usize;
    match p.what {
        What::Used => {
            // Another one in place of a font that is not here.
            let Some(n) = crate::quillfont::last_named().get(k) else { return Did::Text(sel) };
            if n.why == crate::quillfont::Why::Here {
                return Did::Text(sel);
            }
            crate::quillfont::ask(n.name.as_str());
            return Did::Open(b'b');
        }
        What::Fonts if !crate::quillfont::asked().as_str().is_empty() => {
            crate::quillfont::instead(crate::quillfont::asked().as_str(), Some(k));
            crate::quillfont::ask("");
            return Did::Open(b'F');
        }
        What::Fonts => {
            let mut font = Txt::new();
            font.push(crate::quillfont::names().get(k).map_or("", |n| n.as_str()));
            return Did::Text(page.dress(doc, Dress { font: Some(font), ..Dress::default() }, false, sel).or(sel));
        }
        What::Sizes => {
            let half = if k >= 1000 { (k - 1000) as u16 } else { SIZES[k] * 2 };
            let size = Some(half.clamp(8, 288));
            return Did::Text(page.dress(doc, Dress { size, ..Dress::default() }, false, sel).or(sel));
        }
        What::Colour => {
            let color = pick;
            return Did::Text(page.dress(doc, Dress { color, ..Dress::default() }, false, sel).or(sel));
        }
        What::Marker => {
            return Did::Text(page.dress(doc, Dress { mark: pick, ..Dress::default() }, false, sel).or(sel));
        }
        What::Styles if k < NAMES.len() => {
            let (s, e) = sel.unwrap_or((doc.at, doc.at));
            page.set_style(doc, (s, e), STYLES[k]);
            return Did::Text(None);
        }
        What::Styles => {
            page.settings(doc, |t| quillstyle::write_set(t, k - NAMES.len()));
        }
        What::Zoom => match ZOOMS.get(k) {
            Some(z) => page.place.zoom = *z,
            None if k == ZOOMS.len() => page.place.ruler = !page.place.ruler,
            None => crate::looks::keep("quillunit", if quillstyle::inches() { "cm" } else { "inch" }),
        },
        What::Grid => {
            page.change(doc, |t| t.table(k >> 4, k & 15));
            return Did::Text(None);
        }
        What::Table => table(page, doc, e, k),
        What::Picture if k == 8 => return Did::Ask(Ask::Words),
        What::Picture => {
            let (wide, now) = {
                let s = set(page, doc, e);
                let mut now = 0;
                let at = page.block(doc).outer.0;
                s.near(Near::At(at), &mut |r| {
                    if r.block.outer.0 == at {
                        now = r.around.2;
                    }
                });
                (s.paper.wide(), now)
            };
            page.block_attrs(doc, None, &|a| match k {
                0 | 1 => {
                    let w = if k == 0 { now * 4 / 5 } else { now * 5 / 4 };
                    a.width = Some(w.clamp(300, wide) as i16);
                }
                2 => a.width = Some((wide / 2) as i16),
                3 => a.width = Some(wide as i16),
                4 => a.width = None,
                5 => a.side = None,
                6 => a.side = Some(Side::Left),
                _ => a.side = Some(Side::Right),
            });
        }
        What::Para => {
            let v = |k: usize| p.field[k].v;
            // Only what differs from the style is written.
            let base = {
                let s = set(page, doc, e);
                let b = page.block(doc);
                plain(s.sheet.get(neo_page::style_of(s.t, s.kind, &b)))
            };
            let align = [Align::Left, Align::Center, Align::Right, Align::Justify][(v(0) as usize).min(3)];
            return Did::Text(dress_blocks(page, doc, sel, &|a| {
                a.align = Some(align).filter(|x| *x != base.align.unwrap_or(Align::Left));
                a.line = Some(v(1) as u16).filter(|x| *x != base.line.unwrap_or(115));
                let tw = |k: usize, b: Option<i16>| Some(v(k) as i16).filter(|x| *x != b.unwrap_or(0));
                a.before = tw(2, base.before);
                a.after = tw(3, base.after);
                a.first = tw(4, base.first);
                a.left = tw(5, base.left);
                a.right = tw(6, base.right);
                a.page = v(7) == 1;
            }));
        }
        What::Paper => {
            let v = |k: usize| p.field[k].v;
            page.settings(doc, |t| {
                let size = rich::SIZES[(v(0) as usize).min(2)].0;
                set_page(t, Some(size), Some(v(1) == 1));
                quillstyle::margins(t, [v(2), v(3), v(4), v(5)]);
                t.set_setting("header", p.words[0].as_str().trim());
                t.set_setting("footer", p.words[1].as_str().trim());
                t.set_setting("first-page", if v(8) == 1 { "clean" } else { "" });
            });
        }
        What::Print => return Did::Print(p.field[0].v, p.field[1].v, p.field[2].v),
        What::Templates => return Did::New(k),
        What::Count => {}
    }
    Did::Text(sel.filter(|_| !matches!(p.what, What::Paper | What::Styles)))
}

/// The style's lengths alone: no text of the document is held.
pub fn plain(a: &rich::Attrs) -> rich::Attrs<'static> {
    rich::Attrs {
        align: a.align,
        line: a.line,
        before: a.before,
        after: a.after,
        first: a.first,
        left: a.left,
        right: a.right,
        ..rich::Attrs::default()
    }
}

/// The paper's size and which way it is turned; `None` stays.
pub fn set_page(t: &mut Text, size: Option<&str>, turned: Option<bool>) -> bool {
    let now = rich::paper(t.text());
    let (k, turn) = (now.size(), now.landscape());
    let mut line = Txt::new();
    line.push(size.unwrap_or(rich::SIZES[k].0));
    if turned.unwrap_or(turn) {
        line.push(" landscape");
    }
    t.set_setting("page", line.as_str())
}

fn table(page: &mut Page, doc: &mut Doc, e: Env, k: usize) {
    match k {
        0 => page.change(doc, |t| t.row_add(true)),
        1 => page.change(doc, |t| t.row_add(false)),
        2 => page.change(doc, |t| t.column(true)),
        3 => page.change(doc, |t| t.row_delete()),
        4 => page.change(doc, |t| t.column(false)),
        5 => page.change(doc, |t| t.merge()),
        6 => page.change(doc, |t| t.merge_down()),
        7 | 8 => {
            let Is::Cell { col, .. } = page.block(doc).what else { return };
            widen(page, doc, e, doc.at, col as usize, if k == 7 { 284 } else { -284 })
        }
        9 => page.block_attrs(doc, None, &|a| a.border = Some(Border::Full)),
        10 => page.block_attrs(doc, None, &|a| a.border = Some(Border::Light)),
        11 => page.block_attrs(doc, None, &|a| a.border = Some(Border::None)),
        _ => page.change(doc, |t| t.table_remove()),
    };
}

/// Column `col` of the table around `at` grows by `by` twips; the last
/// ones never go over the margin.
fn widen(page: &mut Page, doc: &mut Doc, e: Env, at: usize, col: usize, by: i32) -> bool {
    let found = {
        let s = set(page, doc, e);
        let (a, z) = doc.big.parts.borrow().near(at);
        sheet::columns(&s.t[a..z], at - a, &s.paper, &s.sheet, &s.ty).map(|c| (c, s.paper.wide()))
    };
    let Some(((mut cols, n), wide)) = found else { return false };
    if col >= n {
        return false;
    }
    let others: i32 = cols[..n].iter().sum::<i32>() - cols[col];
    cols[col] = (cols[col] + by).clamp(400, (wide - others).max(400));
    let keep = doc.at;
    let r = page.block_attrs(doc, Some((at, at)), &|a| {
        for (k, c) in cols[..n].iter().enumerate() {
            a.cols[k] = *c as i16;
        }
        a.ncols = n as u8;
    });
    doc.at = doc.at.max(keep.min(doc.n));
    r
}

/// Over (0) or under (1) the words of a page: the header, the footer.
pub fn margin(page: &Page, doc: &Doc, e: Env, x: i32, y: i32) -> Option<usize> {
    let s = set(page, doc, e);
    let p = &s.paper;
    let (x, y) = page.place.there(p, x, y);
    let y = y.rem_euclid(p.h + sheet::GAP);
    if !(0..p.w).contains(&x) || y >= p.h {
        return None;
    }
    if y < p.top {
        Some(0)
    } else {
        (y > p.h - p.bottom).then_some(1)
    }
}

/// The chart under a place on the page (step 1689): where its picture is
/// in the text.
pub fn chart_under(page: &Page, doc: &Doc, e: Env, x: i32, y: i32) -> Option<usize> {
    let s = set(page, doc, e);
    let (tx, ty) = page.place.there(&s.paper, x, y);
    let (at, (ax, ay, aw, ah)) = crate::quillpaper::picture_at(&s, tx, ty)?;
    if !(ax..ax + aw).contains(&tx) || !(ay..ay + ah).contains(&ty) {
        return None;
    }
    let file = neo_page::picture(s.t, s.kind, &neo_page::block_at(s.t, s.kind, at)).0;
    crate::quillchart::is_chart(e.shell, crate::quillfont::beside(e.folder, file).as_str()).then_some(at)
}

/// A chart into the document, or the one at the cursor changed; why it did
/// not work, in words.
pub fn chart(page: &mut Page, doc: &mut Doc, e: Env, win: &neo_gfx::Window, file: &str, sel: Marked) -> &'static str {
    let b = page.block(doc);
    let t = doc.text();
    // A table marked, or the one the cursor is in.
    let (mut from, mut to) = sel.unwrap_or((doc.at, doc.at));
    if sel.is_none() && matches!(b.what, Is::Cell { .. }) {
        let row = |l: &str| l.trim_start_matches(' ').starts_with('|');
        from = t[..from].rfind('\n').map_or(0, |x| x + 1);
        while from > 0 && row(&t[t[..from - 1].rfind('\n').map_or(0, |x| x + 1)..]) {
            from = t[..from - 1].rfind('\n').map_or(0, |x| x + 1);
        }
        to = from + t[from..].split_inclusive('\n').take_while(|l| row(l)).map(str::len).sum::<usize>();
    }
    let (file_now, title_now) = if b.what == Is::Picture { neo_page::picture(t, page.kind, &b) } else { ("", "") };
    let path = crate::quillfont::beside(e.folder, file_now);
    let old = (!file_now.is_empty() && crate::quillchart::is_chart(e.shell, path.as_str())).then_some(file_now);
    let table = if to - from <= 32 << 10 { &t[from..to] } else { "" };
    let (again, title) = (old.is_some(), title_now.len());
    let made = match crate::quillchart::in_quill(e.shell, win, file, table, old) {
        Ok(Some(m)) => m,
        Ok(None) => return "",
        Err(why) => return why,
    };
    doc.step();
    if again {
        // `![words](file)`: the words follow the title.
        let (at, n) = (b.outer.0 + 2, title);
        doc.splice(at, at + n, made.title.as_str().as_bytes());
        doc.at = b.outer.0;
    } else {
        doc.at = to.max(from);
        if doc.at > from && doc.b[doc.at - 1] == b'\n' {
            doc.at -= 1;
        }
        page.change(doc, |t| t.picture(made.file.as_str(), made.title.as_str()));
    }
    page.moved();
    ""
}

/// What a press on the page takes hold of: a picture's corner or the edge
/// of a table's column.
pub fn hold(page: &Page, doc: &Doc, e: Env, x: i32, y: i32) -> Option<Drag> {
    let s = set(page, doc, e);
    let (tx, ty) = page.place.there(&s.paper, x, y);
    let near = page.place.tw(6);
    if let Some((at, (ax, _, aw, _))) = crate::quillpaper::picture_at(&s, tx, ty) {
        // Only a picture that is picked shows its corners.
        let b = page.block(doc);
        if b.outer.0 == at {
            if (tx - ax - aw).abs() < near {
                return Some(Drag::Picture(at, 1, aw, x));
            }
            if (tx - ax).abs() < near {
                return Some(Drag::Picture(at, -1, aw, x));
            }
        }
        return None;
    }
    let mut found = None;
    s.near(Near::Y(ty, ty), &mut |r| {
        let (ax, ay, aw, ah) = r.around;
        if let Is::Cell { col, .. } = r.block.what {
            if (tx - ax - aw).abs() < near && (ay..ay + ah).contains(&ty) {
                let span = neo_page::cell_span(s.t, &r.block).0.max(1) as usize;
                found = Some(Drag::Column(r.block.inner.0, col as usize + span - 1, x));
            }
        }
    });
    found
}

/// The button let go. Some(the marked part's other end) when it changed.
pub fn release(
    page: &mut Page,
    doc: &mut Doc,
    e: Env,
    d: Drag,
    (x, y): (i32, i32),
    _sel: Marked,
) -> Option<Option<usize>> {
    match d {
        Drag::Words(from) => {
            let at = page.hit(doc, e, x, y);
            if at == from || doc.at != from {
                return None;
            }
            doc.at = at;
            page.moved();
            Some(Some(from))
        }
        Drag::Ruler(h, _) => {
            let (tw, paper, ind) = {
                let s = set(page, doc, e);
                let q = s.paper;
                let (_, first, left, _) = quillstyle::indents(&s, doc.at);
                (page.place.there(&q, x, 0).0, (q.w, q.top, q.right, q.bottom, q.left), (first, left))
            };
            // Shift: a stop for numbers at the right, Ctrl one in the middle.
            let m = neo_gfx::modifiers();
            let kind = if m & neo_keys::SHIFT != 0 {
                Stop::Right
            } else if m & neo_keys::CTRL != 0 {
                Stop::Center
            } else {
                Stop::Left
            };
            if matches!(h, quillstyle::Hold::Left | quillstyle::Hold::Right) {
                page.settings(doc, |t| quillstyle::drop(t, h, tw, kind, paper, ind));
            } else {
                page.change(doc, |t| quillstyle::drop(t, h, tw, kind, paper, ind));
            }
            None
        }
        Drag::Picture(at, side, wide, from) => {
            let most = set(page, doc, e).paper.wide();
            let w = (wide + side * page.place.tw(x - from)).clamp(300, most);
            page.block_attrs(doc, Some((at, at)), &|a| a.width = Some(w as i16));
            None
        }
        Drag::Column(at, col, from) => {
            widen(page, doc, e, at, col, page.place.tw(x - from));
            None
        }
    }
}
