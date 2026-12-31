//! The physics of Arena 22 (step 1633): things that fall, bounce, slide,
//! push each other and are thrown by a blast. Whole numbers and a fixed
//! step of 50 a second, so a game plays the same on every PC.
//!
//! Our own small solver for upright round bodies on a floor, not Rapier as
//! first planned: Rapier needs a floating-point unit and a memory
//! allocator, and Neo's programs run without both today.
//!
//! Inspired by: Asteroids' momentum (Atari, 1979), Havok in Half-Life 2
//! (2004), Rapier (Dimforge, 2020).

use neo_3dgui::isqrt;

/// Speeds and places inside a body are 16 times finer than the map's.
pub const FINE: i32 = 4;
/// What gravity takes from the upward speed each tick.
const GRAVITY: i32 = 10;
/// A body this heavy does not move.
pub const FIXED: i32 = 1 << 14;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    q: [i32; 3],
    /// Units / 16 a tick.
    pub v: [i32; 3],
    /// Its radius, how high it stands and how heavy it is.
    pub r: i32,
    pub tall: i32,
    pub mass: i32,
    /// How high the floor is under it (a heap of rubble, step 1641).
    pub ground: i32,
}

impl Body {
    pub const ZERO: Body = Body { q: [0; 3], v: [0; 3], r: 0, tall: 0, mass: 0, ground: 0 };
    pub fn new(x: i32, y: i32, r: i32, tall: i32, mass: i32) -> Body {
        Body { q: [x << FINE, y << FINE, 0], v: [0; 3], r, tall, mass, ground: 0 }
    }
    pub fn x(&self) -> i32 {
        self.q[0] >> FINE
    }
    pub fn y(&self) -> i32 {
        self.q[1] >> FINE
    }
    pub fn z(&self) -> i32 {
        self.q[2] >> FINE
    }
    pub fn at(&self) -> [i32; 3] {
        [self.x(), self.y(), self.z()]
    }
    pub fn lift(&mut self, z: i32) {
        self.q[2] = z << FINE;
    }
    pub fn on_floor(&self) -> bool {
        self.q[2] <= self.ground << FINE && self.v[2] <= 0
    }

    /// Moves by its speed, inside x0 .. x1 and y0 .. y1. Returns how hard
    /// it hit a wall or the floor (0: not at all).
    pub fn go(&mut self, (x0, y0, x1, y1): (i32, i32, i32, i32), bounce: i32) -> i32 {
        let mut hit = 0;
        for (k, (lo, hi)) in [(x0, x1), (y0, y1)].into_iter().enumerate() {
            let (lo, hi) = ((lo + self.r) << FINE, (hi - self.r) << FINE);
            let to = self.q[k] + self.v[k];
            self.q[k] = to.clamp(lo, hi.max(lo));
            if self.q[k] != to {
                hit = hit.max(self.v[k].abs());
                self.v[k] = -self.v[k] * bounce / 16;
            }
        }
        self.q[2] += self.v[2];
        let ground = self.ground << FINE;
        if self.q[2] <= ground {
            self.q[2] = ground;
            if self.v[2] < 0 {
                hit = hit.max(-self.v[2]);
                let up = -self.v[2] * bounce / 16;
                self.v[2] = if up > 2 * GRAVITY { up } else { 0 };
            }
        }
        if self.q[2] > ground || self.v[2] > 0 {
            self.v[2] -= GRAVITY;
        }
        hit
    }

    /// Back inside, when another body pushed it over the edge.
    pub fn keep_in(&mut self, (x0, y0, x1, y1): (i32, i32, i32, i32)) {
        for (q, (lo, hi)) in self.q.iter_mut().zip([(x0, x1), (y0, y1)]) {
            let (lo, hi) = ((lo + self.r) << FINE, (hi - self.r) << FINE);
            *q = (*q).clamp(lo, hi.max(lo));
        }
    }

    /// Sliding on the floor: `keep` sixteenths of the speed stay.
    pub fn rub(&mut self, keep: i32) {
        if self.on_floor() {
            for v in &mut self.v[..2] {
                *v = *v * keep / 16;
            }
        }
    }

    /// Thrown: `push` along (dx, dy), and up; the heavier, the less.
    pub fn throw(&mut self, (dx, dy): (i32, i32), push: i32, up: i32) {
        if self.mass >= FIXED {
            return;
        }
        let d = isqrt((dx * dx + dy * dy).unsigned_abs()).max(1) as i32;
        let m = self.mass.max(1);
        self.v[0] += dx * push / d / m;
        self.v[1] += dy * push / d / m;
        self.v[2] += up / m;
    }
}

/// Two bodies that touch are moved apart and trade speed; `bounce`
/// sixteenths of it come back. Returns how hard they met, or None.
pub fn meet(a: &mut Body, b: &mut Body, bounce: i32) -> Option<i32> {
    // One passes over the other.
    if a.z() >= b.z() + b.tall || b.z() >= a.z() + a.tall {
        return None;
    }
    let (dx, dy) = (b.q[0] - a.q[0], b.q[1] - a.q[1]);
    let reach = (a.r + b.r) << FINE;
    if dx.abs() >= reach || dy.abs() >= reach {
        return None;
    }
    let d2 = dx as i64 * dx as i64 + dy as i64 * dy as i64;
    if d2 >= reach as i64 * reach as i64 {
        return None;
    }
    // In 1 / 256: which way b lies from a.
    let (nx, ny, d) = if d2 == 0 {
        (256, 0, 0)
    } else {
        // Both under 2^15 here, so the square fits.
        let d = isqrt(d2.min(u32::MAX as i64) as u32).max(1) as i32;
        (dx * 256 / d, dy * 256 / d, d)
    };
    let (ma, mb) = (a.mass.clamp(1, FIXED) as i64, b.mass.clamp(1, FIXED) as i64);
    if ma == FIXED as i64 && mb == FIXED as i64 {
        return None;
    }
    // A fixed body gives nothing.
    let (sa, sb) = match (ma == FIXED as i64, mb == FIXED as i64) {
        (true, _) => (0, 256),
        (_, true) => (256, 0),
        _ => ((mb * 256 / (ma + mb)) as i32, (ma * 256 / (ma + mb)) as i32),
    };
    let deep = reach - d + 1;
    for (k, n) in [nx, ny].into_iter().enumerate() {
        a.q[k] -= (n * deep / 256) * sa / 256;
        b.q[k] += (n * deep / 256) * sb / 256;
    }
    let near = ((a.v[0] - b.v[0]) * nx + (a.v[1] - b.v[1]) * ny) / 256;
    if near <= 0 {
        return Some(0);
    }
    let j = near * (16 + bounce) / 16;
    for (k, n) in [nx, ny].into_iter().enumerate() {
        a.v[k] -= n * j / 256 * sa / 256;
        b.v[k] += n * j / 256 * sb / 256;
    }
    Some(near)
}

#[cfg(test)]
mod tests {
    use super::*;
    const BIG: (i32, i32, i32, i32) = (0, 0, 7000, 5000);

    #[test]
    fn it_falls_bounces_and_comes_to_rest() {
        let mut b = Body::new(1000, 1000, 10, 20, 1);
        b.lift(300);
        b.v = [40, 0, 0];
        let (mut hits, mut high) = (0, 0);
        for t in 0..400 {
            if b.go(BIG, 9) > 0 {
                hits += 1;
                high = 0;
            }
            high = high.max(b.z());
            b.rub(14);
            assert!(b.z() >= 0 && (t > 0 || b.z() < 300 + 1));
        }
        assert!(hits >= 3, "{hits}");
        assert!(high < 5 && b.on_floor() && b.v == [0, 0, 0], "{b:?}");
        assert!(b.x() > 1000);
    }

    #[test]
    fn a_light_one_is_knocked_aside_and_momentum_is_kept() {
        let mut robot = Body::new(1000, 1000, 80, 150, 40);
        let mut barrier = Body::new(1170, 1000, 100, 90, 10);
        robot.v = [160, 0, 0];
        let before = robot.v[0] * robot.mass + barrier.v[0] * barrier.mass;
        assert!(meet(&mut robot, &mut barrier, 4).is_some_and(|h| h == 160));
        let after = robot.v[0] * robot.mass + barrier.v[0] * barrier.mass;
        assert!((before - after).abs() <= 160, "{before} {after}");
        assert!(barrier.v[0] > robot.v[0] && robot.v[0] > 0);
        // Apart now.
        assert!(barrier.x() - robot.x() >= 179, "{} {}", barrier.x(), robot.x());
        // A fixed one does not move, the robot comes back.
        let mut post = Body::new(1100, 1000, 30, 300, FIXED);
        let mut robot = Body::new(1000, 1000, 80, 150, 40);
        robot.v = [160, 0, 0];
        meet(&mut robot, &mut post, 4);
        assert_eq!((post.x(), post.v), (1100, [0; 3]));
        assert!(robot.v[0] < 0 && robot.x() <= 990);
    }

    #[test]
    fn over_a_barrier_after_a_jump() {
        let mut robot = Body::new(1000, 1000, 80, 150, 40);
        let mut barrier = Body::new(1100, 1000, 100, 90, 10);
        robot.lift(95);
        assert_eq!(meet(&mut robot, &mut barrier, 4), None);
        robot.lift(60);
        assert!(meet(&mut robot, &mut barrier, 4).is_some());
    }

    #[test]
    fn walls_hold_and_a_blast_throws() {
        let mut b = Body::new(6900, 100, 50, 50, 10);
        b.throw((3, 4), 5000, 1500);
        assert_eq!(b.v, [300, 400, 150]);
        for _ in 0..200 {
            b.go(BIG, 8);
            assert!((50..=6950).contains(&b.x()) && (50..=4950).contains(&b.y()));
        }
        let mut f = Body::new(1, 1, 1, 1, FIXED);
        f.throw((1, 0), 5000, 10);
        assert_eq!(f.v, [0; 3]);
    }
}
