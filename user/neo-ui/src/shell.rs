//! The frame every native program shares (step 1753, first part): a slim
//! row of tabs and, under it, the open tab's buttons, large ones with the
//! word under the picture and small ones in two rows. Only the places and
//! the state are here; the program's side draws them in the look's colours.
//!
//! End user: click a tab, click a button; the arrow at the right folds the
//! buttons away. Power user: the program's `BAR` command and `ENVARC:`.
//!
//! Inspired by: the Microsoft Office Fluent ribbon (2007), LibreOffice's
//! Notebookbar (FLOSS, 2016), MUI's register groups (Amiga, 1993).

pub type Rect = (i32, i32, i32, i32);

/// The height of the tabs, and of the buttons under them.
pub const TABS: i32 = 24;
pub const ROOM: i32 = 50;
const EDGE: i32 = 6;

/// Where a button stands: over both rows, or in one of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Tall,
    Top,
    Low,
}

/// A button's place. `wide` 0: as wide as its words need. `group`: a new
/// group begins with it, after a thin line.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub row: Row,
    pub wide: i32,
    pub group: bool,
}

/// Calls `f` with every button's rectangle, from the top of the buttons'
/// room, and with the thin lines between groups (`None`). `words` is how
/// wide button `k`'s words are.
pub fn lay(slots: impl Iterator<Item = Slot>, words: &dyn Fn(usize) -> i32, f: &mut dyn FnMut(Option<usize>, Rect)) {
    let (mut top, mut low) = (EDGE, EDGE);
    for (k, s) in slots.enumerate() {
        if s.group && k > 0 {
            let x = top.max(low) + 3;
            f(None, (x, 5, 1, ROOM - 10));
            (top, low) = (x + 5, x + 5);
        }
        let wide = match (s.wide, s.row) {
            (0, Row::Tall) => (words(k) + 10).max(40),
            (0, _) => words(k) + 12,
            (w, _) => w,
        };
        match s.row {
            Row::Tall => {
                let x = top.max(low);
                f(Some(k), (x, 2, wide, ROOM - 4));
                (top, low) = (x + wide + 2, x + wide + 2);
            }
            Row::Top => {
                f(Some(k), (top, 2, wide, 22));
                top += wide + 2;
            }
            Row::Low => {
                f(Some(k), (low, 26, wide, 22));
                low += wide + 2;
            }
        }
    }
}

/// The tabs, `n` of them: each one's place on the row.
pub fn tab_at(k: usize, words: &dyn Fn(usize) -> i32) -> Rect {
    let x: i32 = (0..k).map(|i| words(i) + 18).sum();
    (EDGE + x, 0, words(k) + 18, TABS)
}

pub fn within((x, y, w, h): Rect, px: i32, py: i32) -> bool {
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

/// What the user left open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub tab: usize,
    pub folded: bool,
}

impl State {
    /// A click on tab `k`: opens it; on the open one, folds and unfolds.
    pub fn press(&mut self, k: usize) {
        if self.tab == k {
            self.folded = !self.folded;
        } else {
            *self = State { tab: k, folded: false };
        }
    }

    pub fn high(&self) -> i32 {
        if self.folded {
            TABS
        } else {
            TABS + ROOM
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: [Slot; 5] = [
        Slot { row: Row::Tall, wide: 0, group: false },
        Slot { row: Row::Top, wide: 20, group: true },
        Slot { row: Row::Low, wide: 30, group: false },
        Slot { row: Row::Top, wide: 20, group: false },
        Slot { row: Row::Tall, wide: 0, group: false },
    ];

    #[test]
    fn buttons_never_lie_on_each_other() {
        let mut all = [(0, 0, 0, 0); 5];
        let mut lines = 0;
        lay(S.iter().copied(), &|k| 30 + k as i32 * 10, &mut |k, r| match k {
            Some(k) => all[k] = r,
            None => lines += 1,
        });
        assert_eq!(lines, 1);
        for (i, a) in all.iter().enumerate() {
            assert!(a.1 >= 0 && a.1 + a.3 <= ROOM);
            for b in &all[i + 1..] {
                let apart = a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1;
                assert!(apart, "{a:?} {b:?}");
            }
        }
        // The last stands after both rows before it.
        assert!(all[4].0 >= all[3].0 + all[3].2);
    }

    #[test]
    fn a_tab_opens_folds_and_unfolds() {
        let mut s = State { tab: 0, folded: false };
        s.press(2);
        assert_eq!((s.tab, s.high()), (2, TABS + ROOM));
        s.press(2);
        assert_eq!(s.high(), TABS);
        s.press(1);
        assert!(!s.folded);
        assert_eq!(tab_at(1, &|_| 40), (6 + 58, 0, 58, TABS));
    }
}
