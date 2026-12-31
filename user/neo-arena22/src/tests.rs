use super::*;

/// A picture to draw into; `SHOTS=dir` writes them (binary PPM).
struct Pic(Vec<u32>);
impl Pic {
    fn new() -> Pic {
        Pic(vec![0xFF00FF; (W * H) as usize])
    }
    fn save(&self, name: &str) {
        let Ok(dir) = std::env::var("SHOTS") else { return };
        let mut out = format!("P6 {W} {H} 255\n").into_bytes();
        for c in &self.0 {
            out.extend_from_slice(&c.to_be_bytes()[1..]);
        }
        std::fs::write(format!("{dir}/{name}.ppm"), out).unwrap();
    }
}
impl Paint for Pic {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for yy in y.max(0)..(y + h).min(H) {
            for xx in x.max(0)..(x + w).min(W) {
                self.0[(yy * W + xx) as usize] = c;
            }
        }
    }
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        for y in -r..=r {
            let x = isqrt((r * r - y * y) as u32) as i32;
            self.rect(cx - x, cy + y, 2 * x + 1, 1, c);
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, _: i32, c: u32) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for k in 0..=n {
            self.rect(x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n, 1, 1, c);
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, c: u32) -> i32 {
        for (k, ch) in s.chars().enumerate() {
            if ch != ' ' {
                self.rect(x + k as i32 * 8 * scale + 1, y + 5 * scale, 6 * scale, 8 * scale, c);
            }
        }
        s.chars().count() as i32 * 8 * scale
    }
}

#[test]
fn pictures() {
    let mut p = Pic::new();
    let mut g = Game::new(5, true);
    g.step(Input::default());
    draw(&g, &mut p);
    p.save("title");
    // Nothing of the frame is left out.
    assert!(!p.0.contains(&0xFF00FF));
    g.key(Key::Enter);
    g.start_round(3);
    for (k, t) in [(0, 1), (1, 150), (2, 250), (3, 250), (4, 300)] {
        for _ in 0..t {
            let i = g.auto_input();
            g.hp = g.max_hp;
            g.step(i);
        }
        draw(&g, &mut p);
        p.save(&format!("r{k}"));
    }
    // Every droid near, in a row.
    let mut g = Game::new(5, true);
    g.key(Key::Enter);
    g.start_round(3);
    for (k, d) in g.drones.iter_mut().enumerate() {
        d.b = Body::new((12 + k as i32) * T, 14 * T, d.b.r, d.b.tall, d.b.mass);
        d.alive = [1, 2, 5].contains(&k);
        d.heading = 1400;
        d.b.lift(d.kind.hover());
    }
    draw(&g, &mut p);
    p.save("row");
    // The four of step 1639, from their faces and from behind.
    let mut g = Game::new(5, false);
    g.key(Key::Enter);
    g.start_round(3);
    g.props.iter_mut().for_each(|p| p.b = Body::new(T, T, 1, 1, 1));
    for (shot, turn) in [("new", 1024), ("newback", 3300)] {
        for (k, d) in g.drones.iter_mut().enumerate() {
            *d = Drone::default();
            let Some(&(kind, x, y)) = [
                (Foe::Wasp, 11 * T, 15 * T),
                (Foe::Tortoise, 13 * T, 14 * T),
                (Foe::Mole, 15 * T, 14 * T),
                (Foe::Spider, 17 * T, 14 * T),
                (Foe::Mole, 14 * T, 16 * T),
            ]
            .get(k) else {
                continue;
            };
            let (r, tall, mass, hp) = kind.body();
            *d = Drone { kind, b: Body::new(x, y, r, tall, mass), hp, heading: turn, alive: true, ..Drone::default() };
            d.b.lift(kind.hover());
            if k == 4 {
                (d.deep, d.reload) = (foes::UNDER, 12);
            }
        }
        g.bolts[0] = Bolt { at: [15 * T, 16 * T, 8], life: 9, kind: Shot::Trap, ..Bolt::default() };
        g.card = Foe::Tortoise;
        g.card_ticks = 100;
        draw(&g, &mut p);
        p.save(shot);
    }
    // A Spider on the east wall.
    g.me = Body::new(24 * T, 10 * T, 80, 170, 40);
    g.heading = 0;
    g.drones[3].b = Body::new(COLS * T - 70, 10 * T, 70, 80, 8);
    g.drones[3].b.lift(110);
    g.drones[3].heading = 1024;
    draw(&g, &mut p);
    p.save("wall");
}

fn play_round(g: &mut Game) {
    // The demo's driver plays for us.
    for _ in 0..120 * HZ {
        if !matches!(g.phase, Phase::Round(_)) {
            return;
        }
        g.autopilot = true;
        g.step(Input::default());
        for &(s, _, _) in g.take_sounds() {
            HEARD.with(|h| h.borrow_mut().push(s));
        }
    }
}

std::thread_local! {
    static HEARD: std::cell::RefCell<Vec<Sfx>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[test]
fn the_demo_fights_and_breaks_things() {
    let r = simulate(22, 120 * HZ as u64);
    assert!(r.drones_down >= 8, "{r:?}");
    assert!(r.props_broken >= 1, "{r:?}");
    assert!(r.most_moving >= 5 && r.most_moving <= 1 + DRONES + BOLTS + DEBRIS, "{r:?}");
    assert!(r.most_drawn >= 40, "{r:?}");
    // The same seed plays the same day on every computer.
    assert_eq!(r, simulate(22, 120 * HZ as u64));
}

#[test]
fn a_whole_day_and_its_awards() {
    let mut g = Game::new(7, false);
    g.key(Key::Num(3)); // the slowest robot
    assert!(g.key(Key::Enter));
    assert_eq!(g.phase, Phase::Round(1));
    assert_eq!(g.robot, Robot::Slow);
    // Make the robot safe enough for the test: lots of armour.
    g.max_hp = 500;
    g.hp = 500;
    let mut rounds = 0;
    while rounds < 10 {
        play_round(&mut g);
        rounds += 1;
        match g.phase {
            Phase::Upgrade(_) => {
                g.wait = 0;
                g.key(Key::Enter);
                g.max_hp = 500;
            }
            Phase::Lost(_) => {
                g.key(Key::Enter);
            }
            _ => break,
        }
    }
    assert_eq!(g.phase, Phase::Story, "{:?}", g.phase);
    assert!(g.stats.day_done);
    let ids: Vec<&str> = g.earned().map(|a| a.id).collect();
    for want in ["a22.usce", "a22.srafovi", "a22.bre", "a22.polako", "a22.dijana"] {
        assert!(ids.contains(&want), "{ids:?}");
    }
    assert!(!ids.contains(&"a22.most"), "not on the hard level");
    // Every kind of moment was heard (`neo-3dsound`, step 797).
    let heard = HEARD.with(|h| h.borrow().clone());
    for want in [
        Sfx::Zap,
        Sfx::Boom,
        Sfx::Win,
        Sfx::Award,
        Sfx::Bee,
        Sfx::BeeDown,
        Sfx::RotorDown,
        Sfx::TracksDown,
        Sfx::Clang,
        Sfx::SwarmDown,
        Sfx::ShellDown,
        Sfx::DigDown,
        Sfx::SkitterDown,
        Sfx::Plink,
        Sfx::Rumble,
        Sfx::Drop,
    ] {
        assert!(heard.contains(&want), "{want:?} not in {heard:?}");
    }
    assert!(!ids.contains(&"a22.daljinski"), "no game pad");
    g.key(Key::Enter);
    assert_eq!(g.phase, Phase::End);
    let mut c = Counter::default();
    draw(&g, &mut c);
    assert!(c.calls > 50);
    assert!(!g.key(Key::Esc), "Esc on the awards leaves");
}

#[test]
fn a_hint_counts_and_third_try() {
    let mut g = Game::new(3, true);
    g.key(Key::Enter);
    g.key(Key::Hint);
    assert_eq!(g.stats.hints, 1);
    assert!(g.hint.is_some());
    // Round 3 won on the third try is Third Time Lucky.
    g.start_round(3);
    g.start_round(3);
    g.start_round(3);
    assert_eq!(g.stats.tries[2], 3);
    for d in g.drones.iter_mut() {
        d.alive = false;
    }
    g.step(Input::default());
    assert_eq!(g.phase, Phase::Story);
    assert!(g.earned().any(|a| a.id == "a22.treca"));
    assert!(!g.earned().any(|a| a.id == "a22.dijana"), "a hint was used");
}

#[test]
fn objects_have_three_looks() {
    let mut g = Game::new(1, true);
    let k = g.props.iter().position(|p| p.kind == PropKind::Container).unwrap();
    assert_eq!(g.props[k].look(), Look::Whole);
    g.hit_prop(k, 1);
    assert_eq!(g.props[k].look(), Look::Damaged);
    g.hit_prop(k, 10);
    assert_eq!(g.props[k].look(), Look::Broken);
    assert_eq!(g.stats.props_broken, 1);
    assert!(g.debris.iter().any(|d| d.life > 0));
    // A new day: whole again.
    g.key(Key::Enter);
    let whole = |p: &&Prop| p.b.r > 0;
    assert!(g.props.iter().filter(whole).all(|p| p.look() == Look::Whole));
}

#[test]
fn pause_and_leave() {
    let mut g = Game::new(5, true);
    g.key(Key::Enter);
    g.key(Key::Esc);
    assert!(g.paused);
    let t = g.drones[0].b;
    g.step(Input::default());
    assert_eq!(g.drones[0].b, t, "nothing moves while paused");
    assert!(g.key(Key::Enter));
    assert!(!g.paused);
    g.key(Key::Esc);
    assert!(!g.key(Key::Esc), "Esc on the pause leaves the day");
}

#[test]
fn title_turns_into_the_demo() {
    let mut g = Game::new(9, true);
    for _ in 0..7 * HZ {
        g.step(Input::default());
    }
    assert_eq!(g.phase, Phase::Attract);
    assert_eq!(g.awards, 0, "the demo earns nothing");
    assert!(g.take_sounds().is_empty(), "the demo is silent");
    g.key(Key::Fire);
    assert_eq!(g.phase, Phase::Title);
}

/// A round with one droid of `kind` at (x, y), and nothing else moving.
fn alone(kind: Foe, x: i32, y: i32) -> Game {
    let mut g = Game::new(5, false);
    g.key(Key::Enter);
    g.start_round(3);
    g.drones = [Drone::default(); DRONES];
    let (r, tall, mass, hp) = kind.body();
    let b = Body::new(x, y, r, tall, mass);
    let mut d = Drone { kind, b, hp, heading: 1024, alive: true, ..Drone::default() };
    if kind == Foe::Mole {
        (d.deep, d.plan) = (foes::UNDER, -1);
    }
    d.plan = if kind == Foe::Wasp { 100 } else { d.plan };
    d.reload = 10_000;
    d.b.lift(kind.hover());
    g.drones[0] = d;
    g
}

#[test]
fn driving_turning_and_strafing() {
    let mut g = alone(Foe::Ironclad, 2 * T, 2 * T);
    let (x, y) = (g.me.x(), g.me.y());
    let go = |g: &mut Game, i: Input| {
        for _ in 0..25 {
            g.step(i);
        }
    };
    // It looks to the river (row 0): ahead is up the map.
    go(&mut g, Input { ahead: 1, ..Input::default() });
    assert!(g.me.y() < y - 200 && (g.me.x() - x).abs() < 5, "{:?}", g.me);
    // To the right is east.
    go(&mut g, Input { side: 1, ..Input::default() });
    assert!(g.me.x() > x + 150);
    // A turn to the right with the key and with the mouse.
    let h = g.heading;
    go(&mut g, Input { turn: 1, ..Input::default() });
    assert!(turn_to(h, g.heading) > 400, "{h} {}", g.heading);
    let h = g.heading;
    g.turning = 0;
    g.step(Input { look: -100, up: 200, ..Input::default() });
    assert_eq!((turn_to(h, g.heading), g.pitch), (-100, 90));
}

#[test]
fn the_gun_helps_heats_and_stops() {
    // A Hornet high up, a few degrees off: the shot finds it.
    let mut g = alone(Foe::Hornet, COLS * T / 2 + 100, 12 * T);
    assert_eq!(g.target(), Some(0));
    g.step(Input { fire: true, ..Input::default() });
    for _ in 0..40 {
        g.step(Input::default());
    }
    assert!(!g.drones[0].alive && g.score >= 250, "{:?}", g.drones[0]);
    // Fired without a stop, it gets too hot, and works again later.
    let mut g = alone(Foe::Ironclad, 2 * T, 2 * T);
    g.arms.swap = false;
    let fire = Input { fire: true, ..Input::default() };
    let mut t = 0;
    while !g.hot {
        g.step(fire);
        t += 1;
        assert!(t < 500);
    }
    assert!(t > 100, "{t}");
    let shots = |g: &Game| g.bolts.iter().filter(|b| b.life > 90).count();
    for _ in 0..12 {
        g.step(fire);
    }
    assert_eq!(shots(&g), 0);
    while g.hot {
        g.step(fire);
    }
    g.step(fire);
    assert!(shots(&g) > 0 || g.cool > 0);
}

#[test]
fn a_rocket_follows_and_can_be_shot() {
    let mut g = alone(Foe::Hornet, COLS * T / 2, 6 * T);
    g.props.iter_mut().for_each(|p| p.hp = 0);
    g.drones[0].reload = 1;
    let hp = g.hp;
    g.step(Input::default());
    assert!(g.bolts.iter().any(|b| b.life > 0 && b.kind == Shot::Rocket));
    // You drive off to the side, it still comes.
    for _ in 0..280 {
        g.step(Input { side: if g.ticks < 60 { 1 } else { 0 }, ..Input::default() });
    }
    assert!(g.hp < hp, "it did not find you");
    // One in the sights bursts.
    let mut g = alone(Foe::Ironclad, 2 * T, 2 * T);
    let at = [g.me.x(), g.me.y() - 4 * T, 125];
    g.shoot(at, [0, 17, 0], Shot::Rocket);
    g.step(Input { fire: true, ..Input::default() });
    for _ in 0..12 {
        g.step(Input::default());
    }
    assert!(g.bolts.iter().all(|b| b.life == 0) && g.score == 50, "{}", g.score);
}

#[test]
fn pads_throw_mend_and_sting() {
    let on = |g: &mut Game, want: PadKind| {
        let p = PADS.iter().find(|p| p.0 == want).unwrap();
        g.me = Body::new(p.1, p.2, 80, 170, 40);
        g.step(Input::default());
    };
    let mut g = alone(Foe::Ironclad, 26 * T, 17 * T);
    on(&mut g, PadKind::Jump);
    let mut high = 0;
    for _ in 0..100 {
        // Off to the side: whoever stays on it is thrown again.
        g.step(Input { side: 1, ..Input::default() });
        high = high.max(g.me.z());
    }
    assert!((250..600).contains(&high) && g.me.on_floor(), "{high}");
    g.hp = 2;
    on(&mut g, PadKind::Shield);
    assert_eq!(g.hp, 5);
    on(&mut g, PadKind::Shield);
    assert_eq!(g.hp, 5, "it needs time");
    on(&mut g, PadKind::Spikes);
    assert_eq!(g.hp, 4);
    // Landing on a droid ends it.
    let mut g = alone(Foe::Bumblebee, 14 * T, 12 * T);
    g.me = Body::new(14 * T, 12 * T, 80, 170, 40);
    g.me.lift(260);
    g.drones[0].stun = 100;
    let hp = g.hp;
    for _ in 0..40 {
        g.step(Input::default());
    }
    assert!(!g.drones[0].alive && g.hp == hp);
}

#[test]
fn full_physics_pushes_and_the_simple_one_does_not() {
    for full in [true, false] {
        let mut g = Game::with(5, false, full);
        g.key(Key::Enter);
        g.drones.iter_mut().for_each(|d| d.reload = 10_000);
        let k = g.props.iter().rposition(|p| p.kind == PropKind::Barrier).unwrap();
        let was = g.props[k].b.at();
        g.me = Body::new(was[0], was[1] + 2 * T, 80, 170, 40);
        for _ in 0..60 {
            g.hp = 99;
            g.step(Input { ahead: 1, ..Input::default() });
        }
        let moved = was[1] - g.props[k].b.y();
        assert!(if full { moved > 100 } else { moved == 0 }, "{full} {moved}");
        // A lamp shot down tips over and lies still, or is rubble at once.
        let l = g.props.iter().position(|p| p.kind == PropKind::Lamp).unwrap();
        g.hit_prop(l, 9);
        for _ in 0..200 {
            g.hp = 99;
            g.step(Input::default());
        }
        assert_eq!(g.props[l].tip, if full { 1000 } else { 0 });
        assert_eq!(g.props[l].tipping, 0);
    }
}

#[test]
fn every_day_ends_and_nothing_leaves_the_square() {
    // Robots, levels and both physics, played by the demo's driver.
    for seed in 1..9 {
        let mut g = Game::with(seed, false, seed % 3 != 0);
        g.key(Key::Num(seed as u8 % 3 + 1));
        g.hard = seed % 2 == 0;
        g.key(Key::Enter);
        g.autopilot = true;
        for _ in 0..200 * HZ {
            g.hp = g.hp.max(5);
            g.step(Input::default());
            if let Phase::Upgrade(_) = g.phase {
                g.wait = 0;
                g.key(Key::Num(2));
                g.key(Key::Enter);
            }
            for b in g.drones.iter().filter(|d| d.alive).map(|d| &d.b).chain([&g.me]) {
                assert!(b.x() >= b.r && b.x() <= COLS * T - b.r && b.y() >= b.r && b.y() <= ROWS * T - b.r);
                assert!(b.z() >= 0 && b.z() < 5000, "{b:?}");
            }
        }
        let left: Vec<_> = g.drones.iter().filter(|d| d.alive).collect();
        assert_eq!(g.phase, Phase::Story, "seed {seed}: {left:?} {:?} {} heat {}", g.me, g.heading, g.heat);
    }
}

/// A game on the upgrade screen after round 1.
fn at_upgrades(offer: u8) -> Game {
    let mut g = Game::new(11, false);
    g.offer = offer;
    g.key(Key::Enter);
    g.drones.iter_mut().for_each(|d| d.alive = false);
    g.step(Input::default());
    assert_eq!(g.phase, Phase::Upgrade(1));
    g
}

#[test]
fn the_upgrade_screen_waits_for_you() {
    let mut g = at_upgrades(0);
    let (x, y, _, _) = boosts::NEXT;
    // The first half second takes nothing, and the fire key never does.
    g.key(Key::Enter);
    g.click(x + 5, y + 5);
    for _ in 0..600 * HZ {
        g.step(Input { fire: true, ..Input::default() });
    }
    g.key(Key::Fire);
    assert_eq!((g.phase, g.stats.upgrades), (Phase::Upgrade(1), 0));
    // A click on a card marks it, twice as well; the button takes it.
    let (cx, cy, _, _) = boosts::card(3, 2);
    g.click(cx + 9, cy + 9);
    g.click(cx + 9, cy + 9);
    assert_eq!((g.pick, g.phase), (2, Phase::Upgrade(1)));
    let k = g.marked();
    g.click(x + 5, y + 5);
    assert_eq!((g.phase, g.level(k), g.stats.upgrades), (Phase::Round(2), 1, 1));
    assert_eq!(g.builds()[Robot::Medium as usize], 1 << k);
}

#[test]
fn cards_are_drawn_once_again_a_day() {
    let mut g = at_upgrades(0);
    g.wait = 0;
    let set = |g: &Game| g.cards[..3].iter().fold(0u32, |a, &c| a | 1 << c);
    let first = set(&g);
    assert_eq!(first.count_ones(), 3);
    g.key(Key::Again);
    let then = set(&g);
    assert_eq!((then.count_ones(), then & first), (3, 0), "three others");
    g.key(Key::Again);
    assert_eq!(set(&g), then, "once a day");
    // Every card comes up some day.
    let mut seen = 0;
    for seed in 0..60 {
        let mut g = Game::new(seed, false);
        g.deal(false);
        seen |= set(&g);
    }
    assert_eq!(seen, (1 << boosts::BOOSTS) - 1);
    // The same three, and all twelve with the arrows.
    let mut g = at_upgrades(1);
    assert_eq!(g.cards[..g.n_cards], [0, 2, 1]);
    g.key(Key::Again);
    assert!(!g.redrawn);
    let mut g = at_upgrades(2);
    assert_eq!(g.n_cards, 12);
    for (k, want) in [(Key::Down, 4), (Key::Left, 3), (Key::Up, 11), (Key::Right, 0), (Key::Num(9), 8)] {
        g.key(k);
        assert_eq!(g.pick, want);
    }
}

#[test]
fn every_upgrade_does_what_its_card_says() {
    for k in 0..boosts::BOOSTS {
        for offer in 0..3 {
            let mut g = at_upgrades(offer);
            g.wait = 0;
            // Every screen can be drawn, in both languages.
            for sr in [false, true] {
                g.sr = sr;
                draw(&g, &mut Counter::default());
            }
        }
        let mut g = at_upgrades(2);
        g.wait = 0;
        g.pick = k;
        let (now, after, _, _) = g.change(k);
        assert!(now != after || k == boosts::WAVE, "{k}: {now} {after}");
        g.key(Key::Enter);
        assert_eq!(g.change(k).0, after, "{k}");
    }
    // A harder shot: an Ironclad after two hits.
    let mut g = alone(Foe::Ironclad, COLS * T / 2, 10 * T);
    g.boosts[boosts::DAMAGE] = 1;
    let v = [0, -96, 0];
    for left in [1, -1] {
        let d = g.drones[0].b;
        g.shoot([d.x(), d.y() + 300, 90], v, Shot::Mine);
        (0..4).for_each(|_| g.move_bolts());
        assert_eq!(g.drones[0].hp, left);
    }
    // The mender: one in twenty seconds.
    let mut g = alone(Foe::Ironclad, 2 * T, 2 * T);
    g.boosts[boosts::MENDER] = 1;
    g.hp = 3;
    (0..20 * HZ).for_each(|_| g.boosts_work());
    assert_eq!(g.hp, 4);
    // The magnet brings a piece in, and it cools the gun.
    let mut g = alone(Foe::Ironclad, 2 * T, 2 * T);
    g.boosts[boosts::MAGNET] = 1;
    g.heat = 100;
    let at = [g.me.x() + 3 * T, g.me.y(), 100];
    g.burst(at, 3, 0xFFFFFF);
    let mut n = 0;
    while g.score < 15 && n < 200 {
        g.step(Input::default());
        n += 1;
    }
    assert!(g.score == 15 && g.heat < 100, "{} {}", g.score, g.heat);
}

#[test]
fn droids_and_things_have_their_own_sound() {
    // A Hornet: its blades, a warning, half a second later the rocket.
    for (kind, engine, warns, fires) in
        [(Foe::Hornet, Sfx::Rotor, Sfx::Lock, Sfx::Launch), (Foe::Ironclad, Sfx::Tracks, Sfx::Charge, Sfx::Cannon)]
    {
        let mut g = alone(kind, COLS * T / 2, 10 * T);
        g.props.iter_mut().for_each(|p| p.hp = 0);
        g.drones[0].reload = 60;
        g.drones[0].heading = 1024;
        let mut log = Vec::new();
        for t in 0..70 {
            g.step(Input::default());
            log.extend(g.take_sounds().iter().map(|&(s, _, _)| (t, s)));
        }
        let when = |s| log.iter().find(|l| l.1 == s).unwrap_or_else(|| panic!("{s:?}: {log:?}")).0;
        assert!(when(engine) < 30 && when(fires) - when(warns) == 24, "{log:?}");
        // On the screen too, one row for each kind.
        assert!(g.shown.iter().any(|s| s.0 == fires && s.3 > 0));
        g.captions = true;
        draw(&g, &mut Counter::default());
    }
    // Glass, stone and metal break each in its own way.
    let mut g = Game::new(1, true);
    g.key(Key::Enter);
    for (kind, want) in [
        (PropKind::Glass, Sfx::Glass),
        (PropKind::Barrier, Sfx::Stone),
        (PropKind::Container, Sfx::Metal),
        (PropKind::Lamp, Sfx::Spark),
    ] {
        g.take_sounds();
        let k = g.props.iter().position(|p| p.kind == kind && p.hp > 0).unwrap();
        g.hit_prop(k, 9);
        assert_eq!(g.take_sounds()[0].0, want);
    }
}

#[test]
fn a_table_says_who_comes() {
    use foes::round;
    assert_eq!(round(1, 1, 0, false), [2, 0, 0, 5, 0, 0, 0]);
    assert_eq!(round(3, 0, 0, false), [1, 1, 1, 0, 1, 1, 1]);
    // Without the Wasps, with more of the rest, on the hard level.
    assert_eq!(round(1, 2, 1 << Foe::Wasp as u32, true), [5, 0, 0, 0, 0, 0, 0]);
    // Somebody always comes, and there is room for everyone.
    for n in 1..=3 {
        for amount in 0..3 {
            for out in 0..127 {
                let all: usize = round(n, amount, out, true).iter().sum();
                assert!((1..=DRONES).contains(&all), "{n} {amount} {out} {all}");
            }
        }
    }
    // Every kind has its card, once.
    let mut g = alone(Foe::Tortoise, 14 * T, 12 * T);
    g.step(Input::default());
    assert_eq!((g.card, g.card_ticks > 0), (Foe::Tortoise, true));
    let met = g.met;
    g.card_ticks = 0;
    g.step(Input::default());
    assert_eq!((g.met, g.card_ticks), (met, 0));
}

#[test]
fn the_tortoise_only_falls_from_behind() {
    // It looks at you, and turns slowly.
    let mut g = alone(Foe::Tortoise, 14 * T, 12 * T);
    g.props.iter_mut().for_each(|p| p.hp = 0);
    let shot = |g: &mut Game, from: i32| {
        let at = [g.drones[0].b.x(), g.drones[0].b.y() + from, 100];
        g.shoot(at, [0, -96 * from.signum(), 0], Shot::Mine);
        for _ in 0..12 {
            g.hp = 9;
            g.step(Input::default());
        }
        g.drones[0].hp
    };
    let whole = g.drones[0].hp;
    assert_eq!(shot(&mut g, 4 * T), whole);
    assert!(g.take_sounds().iter().any(|s| s.0 == Sfx::Plink));
    assert_eq!(shot(&mut g, -4 * T), whole - 1);
    // The wave reaches it from any side.
    g.second = true;
    g.me = Body::new(14 * T, 14 * T, 80, 170, 40);
    g.step(Input { fire2: true, ..Input::default() });
    assert!(!g.drones[0].alive);
}

#[test]
fn the_mole_cracks_the_floor_and_then_comes() {
    let mut g = alone(Foe::Mole, 14 * T, 10 * T);
    g.drones[0].reload = 0;
    assert!(!g.drones[0].here() && g.target().is_none(), "nothing to shoot at");
    let (mut first, mut up) = (0, 0);
    for t in 1..600 {
        g.step(Input::default());
        if g.drones[0].cracks() && first == 0 {
            first = t;
        }
        if g.drones[0].here() {
            up = t;
            break;
        }
    }
    assert!(first > 0 && up - first > 40, "{first} {up}");
    assert!(g.hurt > 0 && !g.me.on_floor(), "whoever stands there is thrown");
    // Up it can be hit, and whoever drives off is not thrown.
    g.hit_drone(0, 9);
    assert!(!g.drones[0].alive);
    let mut g = alone(Foe::Mole, 14 * T, 15 * T);
    g.drones[0].reload = 0;
    let hp = g.hp;
    while !g.drones[0].here() {
        let side = i32::from(g.drones[0].cracks());
        g.step(Input { side, ..Input::default() });
    }
    assert_eq!(g.hp, hp);
}

#[test]
fn the_spider_climbs_and_throws_mines() {
    let mut g = alone(Foe::Spider, 3 * T, 12 * T);
    g.drones[0].reload = 150;
    for _ in 0..150 {
        g.step(Input::default());
    }
    let d = g.drones[0];
    assert!(d.wall().1 < 30 && d.b.z() > 70, "{d:?}");
    for _ in 0..60 {
        g.step(Input::default());
    }
    let mine = *g.bolts.iter().find(|b| b.life > 0 && b.kind == Shot::Trap).unwrap();
    assert_eq!(mine.at[2], 8, "it lies on the floor");
    // A shot over it ends it; driving on it hurts.
    let mut h = Game { drones: g.drones, bolts: g.bolts, ..alone(Foe::Spider, 3 * T, 12 * T) };
    h.shoot([mine.at[0], mine.at[1] + 2 * T, 120], [0, -90, 0], Shot::Mine);
    for _ in 0..10 {
        h.step(Input::default());
    }
    assert!(h.score >= 50 && h.bolts.iter().all(|b| b.kind != Shot::Trap || b.life == 0));
    let hp = g.hp;
    g.me = Body::new(mine.at[0], mine.at[1], 80, 170, 40);
    g.step(Input::default());
    assert_eq!(g.hp, hp - 1);
}

/// How the demo's driver does, for the balance: `cargo test balance -- --ignored --nocapture`.
#[test]
#[ignore]
fn balance() {
    for hard in [false, true] {
        let (mut won, mut time, mut left) = ([0; 3], [0; 3], [0; 3]);
        for seed in 1..=60 {
            for n in 1..=3u8 {
                let mut g = Game::with(seed * 7919, false, true);
                g.hard = hard;
                g.key(Key::Enter);
                g.start_round(n);
                g.autopilot = true;
                let mut t = 0;
                while matches!(g.phase, Phase::Round(_)) && t < 180 * HZ {
                    g.step(Input::default());
                    t += 1;
                }
                let k = n as usize - 1;
                if g.phase != Phase::Lost(n) && t < 180 * HZ {
                    won[k] += 1;
                    time[k] += t / HZ;
                    left[k] += g.hp;
                }
            }
        }
        for k in 0..3 {
            let n = won[k].max(1);
            println!(
                "hard {hard} round {}: won {} of 60, {} s, {} shield left",
                k + 1,
                won[k],
                time[k] / n as u32,
                left[k] / n
            );
        }
    }
}

/// `alone`, and no objects in the way.
fn open_square(kind: Foe, x: i32, y: i32) -> Game {
    let mut g = alone(kind, x, y);
    g.props.iter_mut().for_each(|p| p.hp = 0);
    g
}

#[test]
fn a_new_weapon_each_round_and_the_wheel() {
    use arms::*;
    let mut g = Game::new(5, false);
    g.key(Key::Enter);
    assert_eq!((0..ARMS).filter(|&k| g.has(k)).collect::<Vec<_>>(), [GUN]);
    g.wheel(1);
    g.key(Key::Num(3));
    assert_eq!(g.arms.now, GUN, "nothing else yet");
    g.start_round(2);
    g.key(Key::Num(3));
    assert_eq!(g.arms.now, SCATTER);
    g.start_round(3);
    assert_eq!(g.arms.now, SCATTER, "it stays in your hand");
    g.wheel(1);
    assert_eq!(g.arms.now, ROCKETS);
    g.wheel(-1);
    g.wheel(-1);
    assert_eq!(g.arms.now, GUN, "past the wave you do not have");
    g.second = true;
    g.wheel(1);
    assert_eq!(g.arms.now, WAVE);
    // Near to far: the Scatter is next to the wave.
    g.arms.order = 1;
    g.wheel(1);
    assert_eq!(g.arms.now, SCATTER);
    // Only the wheel, only the keys.
    g.arms.by = 1;
    g.key(Key::Num(5));
    assert_eq!(g.arms.now, SCATTER);
    g.arms.by = 2;
    g.wheel(1);
    assert_eq!(g.arms.now, SCATTER);
}

#[test]
fn the_scatter_fells_wasps_and_loads() {
    let mut g = open_square(Foe::Wasp, 14 * T, 15 * T);
    g.arms.swap = false;
    g.arm(arms::SCATTER);
    g.step(Input { fire: true, ..Input::default() });
    assert_eq!(g.bolts.iter().filter(|b| b.life > 0).count(), 5);
    for _ in 0..12 {
        g.step(Input::default());
    }
    assert!(!g.drones[0].alive);
    let mut g = open_square(Foe::Ironclad, 2 * T, 2 * T);
    g.arms.swap = false;
    g.arm(arms::SCATTER);
    for _ in 0..200 {
        g.step(Input { fire: true, ..Input::default() });
    }
    assert_eq!(g.arms.shells, 0);
    for _ in 0..320 {
        g.step(Input::default());
    }
    assert_eq!(g.arms.shells, arms::SHELLS);
    // Empty, it gives way by itself.
    g.arms.shells = 0;
    g.arms.swap = true;
    g.step(Input { fire: true, ..Input::default() });
    assert_eq!(g.arms.now, arms::GUN);
}

#[test]
fn rockets_mark_and_go_round_the_shield() {
    let mut g = open_square(Foe::Tortoise, 14 * T, 11 * T);
    g.arm(arms::ROCKETS);
    let hold = Input { fire: true, ..Input::default() };
    for _ in 0..30 {
        g.step(hold);
    }
    assert_eq!((g.arms.n_locks, g.arms.rockets), (1, 3));
    g.step(Input::default());
    assert_eq!((g.arms.n_locks, g.arms.rockets), (0, 2));
    let whole = g.drones[0].hp;
    for _ in 0..60 {
        g.hp = 9;
        g.step(Input::default());
    }
    assert_eq!(g.drones[0].hp, whole - 2, "its shield was towards you");
    // One off to the side, under its way: it turns after the mark.
    let mut g = open_square(Foe::Ironclad, 17 * T, 9 * T);
    g.arm(arms::ROCKETS);
    for _ in 0..30 {
        g.step(hold);
    }
    let whole = g.drones[0].hp;
    for _ in 0..90 {
        g.step(Input::default());
    }
    assert_eq!(g.drones[0].hp, whole - 2);
}

#[test]
fn the_beam_goes_through_glass_and_gets_hot() {
    let mut g = open_square(Foe::Ironclad, 14 * T, 9 * T);
    let glass = g.props.iter().position(|p| p.kind == PropKind::Glass).unwrap();
    g.props[glass].hp = 1;
    g.props[glass].b = Body::new(14 * T, 13 * T, 100, 230, 40);
    g.arms.swap = false;
    g.arm(arms::BEAM);
    g.drones[0].hp = 99;
    let whole = g.drones[0].hp;
    let hold = Input { fire: true, ..Input::default() };
    for _ in 0..20 {
        g.step(hold);
    }
    assert!(g.drones[0].hp < whole && g.props[glass].hp == 1 && g.arms.light.is_some());
    let mut t = 20;
    while !g.arms.beam_hot && t < 500 {
        g.step(hold);
        t += 1;
    }
    assert!((50..90).contains(&t), "{t}");
    g.step(hold);
    assert!(g.arms.light.is_none());
}

#[test]
fn a_try_out_changes_nothing() {
    let mut g = at_upgrades(0);
    g.wait = 0;
    let before = (g.score, g.stats.shots, g.hp, g.awards, g.pick, g.cards);
    let whole = g.props.iter().filter(|p| p.hp > 0).count();
    g.key(Key::Try);
    assert_eq!((g.phase, g.arms.now), (Phase::Trial(1), arms::SCATTER));
    let mut t = 0;
    while g.phase == Phase::Trial(1) && t < 1000 {
        g.step(Input { fire: true, ..Input::default() });
        t += 1;
    }
    assert_eq!(t, arms::TRIAL);
    assert_eq!(g.phase, Phase::Upgrade(1));
    assert_eq!((g.score, g.stats.shots, g.hp, g.awards, g.pick, g.cards), before);
    assert_eq!(g.props.iter().filter(|p| p.hp > 0).count(), whole);
    assert_eq!((g.arms.now, g.arms.have), (arms::GUN, 1));
    // After round 2 there are two to try, one after the other; Esc ends.
    g.phase = Phase::Upgrade(2);
    let mut seen = vec![];
    for _ in 0..2 {
        g.wait = 0;
        g.click(boosts::TRY.0 + 5, boosts::TRY.1 + 5);
        seen.push(g.arms.now);
        assert!(g.key(Key::Esc));
    }
    seen.sort();
    assert_eq!(seen, [arms::ROCKETS, arms::BEAM]);
}

/// Round 1 without droids that matter, everything standing.
fn quiet() -> Game {
    let mut g = Game::new(3, false);
    g.key(Key::Enter);
    g.drones = [Drone::default(); DRONES];
    // One far off and asleep, so that the round goes on.
    let b = Body::new(27 * T, 19 * T, 40, 60, FIXED);
    g.drones[0] = Drone { b, hp: 99, alive: true, stun: i32::MAX, ..Drone::default() };
    g
}

#[test]
fn a_wall_cracks_opens_and_lets_you_through() {
    use ruin::{Wall, OUT, TOUGH};
    let mut g = quiet();
    // The left wall's third part, seen from the square.
    let k = ruin::behind([-1, 10 * T, 100]).unwrap().0;
    g.me = Body::new(3 * T, 10 * T, 80, 170, 40);
    g.heading = 2048;
    let mut looks = vec![g.ruins.wall(k)];
    for t in 0..TOUGH * 3 {
        g.heat = 0;
        g.step(Input { fire: t % 3 == 0, ..Input::default() });
        for _ in 0..12 {
            g.step(Input::default());
        }
        if *looks.last().unwrap() != g.ruins.wall(k) {
            looks.push(g.ruins.wall(k));
        }
        if g.ruins.wall(k) == Wall::Hole {
            // Through the hole nothing more is hit: beside it.
            g.me = Body::new(3 * T, 8 * T + 100, 80, 170, 40);
            g.pitch = 0;
        }
    }
    assert_eq!(looks, [Wall::Whole, Wall::Cracked, Wall::Hole, Wall::Gone]);
    // Before it stood in the way, now you are out, and no farther.
    for _ in 0..200 {
        g.step(Input { ahead: 1, ..Input::default() });
    }
    assert!(g.me.x() < 0 && g.me.x() >= 80 - OUT, "{}", g.me.x());
    // Sideways its neighbours stop you.
    for _ in 0..300 {
        g.step(Input { side: 1, ..Input::default() });
    }
    assert!(g.me.x() < 60 && g.me.y() >= 8 * T + 80, "{:?}", g.me.at());
    // The next round has it whole again; without the crew it stays.
    g.start_round(1);
    assert_eq!(g.ruins, Ruins::NONE);
    g.repair = false;
    g.ruins.walls[k] = 0;
    g.start_round(1);
    assert_eq!(g.ruins.wall(k), Wall::Gone);
}

#[test]
fn only_what_is_set_breaks() {
    for breaks in 0..3 {
        let mut g = quiet();
        g.breaks = breaks;
        g.hit_wall(9, 50, [0; 3]);
        let p = ruin::PILLARS;
        g.hit_prop(p, 9);
        let b = Bolt { v: [0, 92, 25], heading: 980, ..Bolt::default() };
        g.hit_tower(&b);
        assert_eq!(g.ruins.wall(9) == ruin::Wall::Gone, breaks == 2);
        assert_eq!((g.props[p].hp == 0, g.ruins.panes != [0; ruin::TOWERS]), (breaks > 0, breaks > 0));
        // The barrels and the kiosks always do.
        let k = g.props.iter().position(|p| p.kind == PropKind::Kiosk).unwrap();
        g.hit_prop(k, 9);
        assert_eq!(g.props[k].hp, 0);
    }
}

#[test]
fn a_shot_over_the_wall_breaks_one_window() {
    let mut g = quiet();
    g.me = Body::new(14 * T, 17 * T, 80, 170, 40);
    // At the highest tower, over the back wall.
    (g.heading, g.pitch) = (1260, 85);
    g.step(Input { fire: true, ..Input::default() });
    for _ in 0..120 {
        g.step(Input::default());
    }
    let broken: u32 = g.ruins.panes.iter().map(|p| p.count_ones()).sum();
    assert_eq!(broken, 1, "{:?}", g.ruins.panes);
    // Low over the ground it is only the wall that takes it.
    assert_eq!(view::pane_at(1260, -4), None);
    assert_eq!(view::pane_at(2700, 10), None);
}

#[test]
fn a_pillar_warns_then_brings_the_roof_down() {
    let mut g = quiet();
    let hp = g.hp;
    let at = g.beam_at(0);
    // You and a droid stand under it.
    g.me = Body::new(at[0] + 100, at[1], 80, 170, 40);
    let mut b = Body::new(at[0] - 120, at[1], 60, 150, FIXED);
    b.v = [0; 3];
    g.drones[1] = Drone { b, hp: 2, alive: true, stun: 500, ..Drone::default() };
    g.hit_prop(ruin::PILLARS, 9);
    let sounds = |g: &mut Game| g.take_sounds().iter().map(|s| s.0).collect::<Vec<_>>();
    assert!(sounds(&mut g).contains(&Sfx::Creak));
    // Half a second of shaking first.
    for _ in 0..28 {
        g.step(Input::default());
    }
    assert_eq!((g.ruins.roof[0].0, g.drones[1].alive), (ruin::ROOF, true));
    for _ in 0..60 {
        g.step(Input::default());
    }
    assert!(g.ruins.roof[0].0 == 0 && g.ruins.roof[1].0 == ruin::ROOF && !g.drones[1].alive);
    assert_eq!(g.hp, hp, "the town never hurts you");
    let heap = g.props.iter().position(|p| p.kind == PropKind::Rubble && p.hp > 0).unwrap();
    // The heap is a ramp: over it you stand higher, and shots stop at it.
    let (x, y) = (g.props[heap].b.x(), g.props[heap].b.y());
    g.me = Body::new(x, y + 3 * T / 2, 80, 170, 40);
    g.heading = 3072;
    let mut top = 0;
    for _ in 0..60 {
        g.step(Input { ahead: 1, ..Input::default() });
        top = top.max(g.me.z());
    }
    assert!(top > 80, "{top}");
    let low = Bolt { at: [x + 20, y, 60], v: [10, 0, 0], life: 9, kind: Shot::Droid, ..Bolt::default() };
    assert!(g.lands(0, &low) && !g.lands(0, &Bolt { at: [x + 20, y, 200], ..low }));
}

#[test]
fn barrels_burn_in_a_chain_and_less_far_off() {
    let mut g = quiet();
    let fuel: Vec<usize> = (0..PROPS).filter(|&k| g.props[k].kind == PropKind::Fuel).collect();
    // Two next to each other, one far; droids near and at the edge.
    g.props[fuel[0]].b = Body::new(10 * T, 13 * T, 55, 125, 26);
    g.props[fuel[1]].b = Body::new(11 * T, 13 * T, 55, 125, 26);
    let stand = |x: i32, y: i32| Drone {
        kind: Foe::Ironclad,
        b: Body::new(x, y, 60, 150, FIXED),
        hp: 9,
        alive: true,
        stun: 9999,
        ..Drone::default()
    };
    g.drones[1] = stand(10 * T, 13 * T + 150);
    g.drones[2] = stand(10 * T - 440, 13 * T);
    g.hit_prop(fuel[0], 1);
    for _ in 0..60 {
        g.step(Input::default());
    }
    assert_eq!((g.props[fuel[1]].hp, g.props[fuel[2]].hp), (0, 1));
    let left = (g.drones[1].hp, g.drones[2].hp);
    assert!(left.0 < left.1 && left.1 < 9, "{left:?}");
}

#[test]
fn heavy_droids_leave_a_cover_and_the_sava_takes_what_falls_in() {
    let mut g = quiet();
    let wrecks = |g: &Game| g.props.iter().filter(|p| p.kind == PropKind::Wreck && p.hp > 0).count();
    let b = Body::new(9 * T, 9 * T, 90, 150, 200);
    let iron = Drone { kind: Foe::Ironclad, b, hp: 1, alive: true, ..Drone::default() };
    g.drones[1] = iron;
    g.hit_drone(1, 1);
    assert_eq!(wrecks(&g), 1);
    g.wrecks = false;
    g.drones[1] = iron;
    g.hit_drone(1, 1);
    assert_eq!(wrecks(&g), 1);
    // Thrown at the river: the wall holds it, then it does not.
    for gone in [false, true] {
        let b = Body::new(14 * T, T / 2 + 60, 70, 90, 30);
        g.drones[1] = Drone { kind: Foe::Wasp, b, hp: 3, alive: true, stun: 80, ..Drone::default() };
        if gone {
            g.ruins.walls[3] = 0;
        }
        g.take_sounds();
        let mut splash = false;
        for _ in 0..70 {
            g.drones[1].b.v[1] = g.drones[1].b.v[1].min(-160);
            g.step(Input::default());
            splash |= g.take_sounds().iter().any(|s| s.0 == Sfx::Splash);
        }
        assert_eq!((g.drones[1].alive, splash), (!gone, gone));
    }
    // You cannot fall in.
    g.me = Body::new(14 * T, T, 80, 170, 40);
    g.heading = 3072;
    for _ in 0..80 {
        g.step(Input { ahead: 1, ..Input::default() });
    }
    assert!(g.me.y() >= 80);
}

#[test]
fn a_fast_turn_slides_when_set() {
    let path = |slide: bool| {
        let mut g = quiet();
        g.slide = slide;
        g.me = Body::new(14 * T, 14 * T, 80, 170, 40);
        g.heading = 0;
        for _ in 0..60 {
            g.step(Input { ahead: 1, ..Input::default() });
        }
        g.heading = 1024;
        let x = g.me.x();
        for _ in 0..40 {
            g.step(Input { ahead: 1, ..Input::default() });
        }
        g.me.x() - x
    };
    let (slides, grips) = (path(true), path(false));
    assert!(slides > grips * 3 / 2 && slides < 3 * T, "{slides} {grips}");
}
