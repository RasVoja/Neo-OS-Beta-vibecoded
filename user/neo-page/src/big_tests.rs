use crate::big::*;
use crate::edit::Text;
use crate::rich::{self, Style};
use crate::sheet::{self, Dressed, Face, Types};
use crate::{blocks, Block, Kind, Mark, What};

struct Mono;
impl Types for Mono {
    fn font(&self, _: &str) -> u8 {
        0
    }
    fn wide(&self, f: &Face, _: char) -> i32 {
        f.half as i32 * 5
    }
    fn tall(&self, f: &Face) -> (i32, i32) {
        (f.half as i32 * 9, f.half as i32 * 3)
    }
    fn picture(&self, _: &str) -> Option<(i32, i32)> {
        Some((400, 300))
    }
}

struct Dice(u32);
impl Dice {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as usize % n.max(1)
    }
}

const BITS: [&str; 16] = [
    "# Naslov čitav\n\n",
    "Dijana je **šetala** kroz grad i gledala reku dok nije pao mrak nad Savom.\n\n",
    "- jedan\n- dva\n  - tri\n\n",
    "1. prvi\n2. drugi\n\n",
    "```\nkod\n\n# nije naslov\n```\n\n",
    "| a | b |\n|---|---|\n| c d | e |\n| f | g |\n\n",
    "{.right}\nDesno, *koso* i [veza](https://example.org).\n\n",
    "\n\n",
    "![slika](a.png)\n\n",
    "{side=left}\n![slika](b.png)\n\n",
    "---\n\n",
    "> navod\n> još\n\n",
    "<div>\nkutija\n</div>\n\n",
    "Red\nispod reda\n",
    "[veće]{size=20} slovo žuto\n\n",
    "{.page}\nNova strana.\n\n",
];

fn text(d: &mut Dice, long: usize) -> String {
    let mut t = String::new();
    while t.len() < long {
        t.push_str(BITS[d.next(BITS.len())]);
        if d.next(3) == 0 {
            (0..d.next(60)).for_each(|_| t.push_str("reč po reč "));
            t.push_str("\n\n");
        }
    }
    t
}

fn all(t: &str) -> Vec<Block> {
    let mut v = vec![];
    blocks(t, Kind::Md, &mut |b| v.push(*b));
    v
}

fn by_parts(t: &str, p: &Parts) -> Vec<Block> {
    let mut v = vec![];
    for k in 0..p.count() {
        crate::blocks_in(t, Kind::Md, p.get(k), &mut |b| v.push(*b));
    }
    v
}

fn pages(t: &str, p: &Parts, l: &mut Laid<sheet::State>, most: usize) -> bool {
    let (paper, sh) = (rich::paper(t), rich::sheet(&rich::PLAIN));
    let with = Dressed { paper: &paper, sheet: &sh, ty: &Mono };
    l.go(usize::MAX, most, &mut |k, st| {
        let mut c = Counter::new();
        sheet::lay_in(t, Kind::Md, p.get(k), st, &with, &mut |r| {
            r.letters.iter().for_each(|x| c.letter(r.block.outer.0, x.l.ch));
        });
        c.t
    })
}

#[test]
fn parts_and_pages_follow_any_change() {
    let mut d = Dice(7);
    for round in 0..12 {
        let mut t = text(&mut d, 14_000 + round * 1500);
        let mut room = vec![0u32; room(400_000)];
        let mut p = Parts::new(&mut room);
        p.cut(&t, Kind::Md);
        assert!(p.count() > 6);
        let first = sheet::State::new(&rich::paper(&t));
        let mut er = Vec::with_capacity(500);
        er.resize_with(500, core::mem::MaybeUninit::uninit);
        let mut l = Laid::new(&mut er, first);
        l.reset(first, p.count());
        pages(&t, &p, &mut l, usize::MAX);
        for step in 0..60 {
            // Something goes and something comes, anywhere.
            let mut a = d.next(t.len() + 1);
            while !t.is_char_boundary(a) {
                a -= 1;
            }
            let mut e = (a + [0, 0, 1, 40, 3000][d.next(5)]).min(t.len());
            while !t.is_char_boundary(e) {
                e += 1;
            }
            let with = match d.next(5) {
                0 => String::new(),
                1 => "x".into(),
                2 => "\n".into(),
                3 => BITS[d.next(BITS.len())].into(),
                _ => text(&mut d, 2500),
            };
            t.replace_range(a..e, &with);
            let c = p.changed(&t, a, e - a, with.len());
            l.changed(c);
            assert_eq!(by_parts(&t, &p), all(&t), "{round} {step}");
            assert_eq!(l.count(), p.count());
            // Sometimes the next change comes before the pages are done.
            if pages(&t, &p, &mut l, if step % 3 == 0 { usize::MAX } else { 3 }) {
                let (paper, sh) = (rich::paper(&t), rich::sheet(&rich::PLAIN));
                let mut c = Counter::new();
                let whole = sheet::lay(&t, Kind::Md, &paper, &sh, &Mono, &mut |r| {
                    r.letters.iter().for_each(|x| c.letter(r.block.outer.0, x.l.ch));
                });
                assert_eq!(l.at(l.count()).page + 1, whole.pages, "{round} {step}");
                assert_eq!(l.tally(), c.t, "{round} {step}");
            }
            let at = {
                let mut at = d.next(t.len() + 1);
                while !t.is_char_boundary(at) {
                    at -= 1;
                }
                at
            };
            assert_eq!(p.block(&t, at), crate::block_at(&t, Kind::Md, at));
        }
    }
}

/// An edit in the window `around` gives the same text as in the whole.
#[test]
fn a_window_is_enough_for_an_edit() {
    let mut d = Dice(99);
    let mut seen = 0;
    for _ in 0..500 {
        let t = text(&mut d, 9000);
        let mut room = vec![0u32; room(60_000)];
        let mut p = Parts::new(&mut room);
        p.cut(&t, Kind::Md);
        let mut at = d.next(t.len() + 1);
        while !t.is_char_boundary(at) {
            at -= 1;
        }
        let at = crate::lay::snap(&t, Kind::Md, at);
        let mut e = (at + d.next(700)).min(t.len());
        while !t.is_char_boundary(e) {
            e -= 1;
        }
        let e = crate::lay::snap(&t, Kind::Md, e).max(at);
        let which = d.next(12);
        let run = |t: &str, at: usize, e: usize| {
            let mut b = t.as_bytes().to_vec();
            let n = b.len();
            b.resize(n + 20_000, 0);
            let mut x = Text { b: &mut b, n, at, kind: Kind::Md };
            match which {
                0 => x.letter("š".as_bytes(), &[]),
                1 => x.letter(b"a", &[Mark::Bold]),
                2 => x.enter(),
                3 => x.backspace(),
                4 => x.delete(),
                5 => x.delete_range(at, e),
                6 => x.set_block(What::Head(2)),
                7 => x.tab(false),
                8 => {
                    x.toggle(Mark::Bold, at, e);
                    true
                }
                9 => x.set_attrs(at, e, &|a| a.align = Some(rich::Align::Center)),
                10 => {
                    x.set_style(at, e, Style::Note);
                    true
                }
                _ => x.restyle(at, e, &rich::Attrs { size: Some(30), ..Default::default() }, false).is_some(),
            };
            (x.text().to_string(), x.at)
        };
        let (a, z) = p.around(&t, at, e);
        let whole = run(&t, at, e);
        let (mid, c) = run(&t[a..z], at - a, e - a);
        let small = format!("{}{}{}", &t[..a], mid, &t[z..]);
        assert_eq!((small, c + a), whole, "{which} at {at}..{e} in {a}..{z} of {}", t.len());
        seen += (z - a < t.len()) as usize;
    }
    assert!(seen > 300, "{seen}");
}

#[test]
fn undo_goes_back_and_again() {
    let mut room = vec![0u8; 4000];
    let mut log = Log::new(&mut room);
    let mut d = Dice(5);
    let mut t: Vec<u8> = b"start".to_vec();
    let mut was = vec![];
    for k in 0..400 {
        log.step();
        was.push(t.clone());
        for _ in 0..1 + d.next(4) {
            let a = d.next(t.len() + 1);
            let e = (a + d.next(6)).min(t.len());
            let new: Vec<u8> = (0..d.next(9)).map(|x| b'a' + x as u8).collect();
            let old = t[a..e].to_vec();
            log.add(a, &old, &new, a);
            t.splice(a..e, new);
        }
        // Three back, then sometimes again.
        if k % 7 == 6 {
            let now = t.clone();
            let mut back = 0;
            for _ in 0..3 {
                back += log.back(&mut |s| {
                    t.splice(s.at..s.at + s.was, s.with.iter().copied());
                }) as usize;
            }
            assert_eq!(back, 3);
            assert_eq!(t, was[was.len() - 3]);
            for _ in 0..3 {
                assert!(log.again(&mut |s| {
                    t.splice(s.at..s.at + s.was, s.with.iter().copied());
                }));
            }
            assert_eq!(t, now);
        }
    }
    // Typing is one entry.
    log.clear();
    log.step();
    (0..50).for_each(|k| assert!(log.add(k, b"", b"x", k)));
    assert_eq!(log.used(), 48 + 50);
    let mut n = 0;
    assert!(log.back(&mut |s| {
        n += 1;
        assert_eq!((s.at, s.was, s.with.len(), s.cursor), (0, 50, 0, 0));
    }));
    assert_eq!(n, 1);
}
