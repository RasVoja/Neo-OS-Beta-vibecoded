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
        if d.kind == Foe::Hornet {
            d.b.lift(HOVER);
        }
    }
    draw(&g, &mut p);
    p.save("row");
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
    for want in
        [Sfx::Zap, Sfx::Boom, Sfx::Win, Sfx::Award, Sfx::Bee, Sfx::BeeDown, Sfx::RotorDown, Sfx::TracksDown, Sfx::Clang]
    {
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
    assert!(g.props.iter().all(|p| p.look() == Look::Whole));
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
    let mut one = None;
    for d in g.drones.iter_mut() {
        if d.kind == kind && d.alive && one.is_none() {
            one = Some(*d);
        }
        d.alive = false;
    }
    let mut d = one.unwrap();
    d.b = Body::new(x, y, d.b.r, d.b.tall, d.b.mass);
    d.reload = 10_000;
    if kind == Foe::Hornet {
        d.b.lift(HOVER);
    }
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
