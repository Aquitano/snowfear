//! Fights with the ones from the institute, with keys and mouse like everything else here.

use super::*;
use crate::{
    bosses::{Reach, Tank},
    natives::Harm,
};

impl Game {
    /// In the vault with a gun, in front of the one that was kept there.
    fn in_the_vault(gun: Gun) -> Self {
        let mut game = Game::at_a_hard_stop(Stop::Vault);
        let mut run = game.run();
        run.rng = fastrand::Rng::with_seed(5);
        run.take_gun(gun);
        run.me.assign(Item::Gun(gun), 0);
        run.me.hand = 0;
        run.me.rounds = 500;
        run.me.bag.clear();
        game.upgrade_weapons();
        game.put(Vec2::new(12.5, 5.5), 0.0, false);
        game.wait(0.1);
        game
    }

    /// Where the boss is, and what share of its health it has, as long as it stands.
    fn specimen(&mut self) -> Option<(Vec2, f32)> {
        let world = self.0.world_mut();
        let mut all = world.query::<(&Stranger, &Pos)>();
        let boss = all.iter(world).find(|(it, _)| it.is_boss());
        boss.map(|(it, at)| (at.tile, it.health_share()))
    }

    fn tanks(&mut self) -> Vec<Vec2> {
        let world = self.0.world_mut();
        let mut all = world.query_filtered::<&Pos, With<Tank>>();
        all.iter(world).map(|at| at.tile).collect()
    }

    /// Fights like somebody who sees each blow coming a little late. Returns the seconds it took, and how
    /// much warmth the blows cost.
    fn fight_the_specimen(&mut self, keeps: f32) -> (f32, f32) {
        /// Seconds before a blow at which it is noticed, and in which hands do one thing.
        const SEES_AT: f32 = 0.55;
        const THINKS: f32 = 0.05;
        self.run().me.tolls = default();
        let mut seconds = 0.0;
        while let Some((boss, share)) = self.specimen() {
            assert!(seconds < 180.0, "it never falls, and has {share} left");
            // Letting go of the button takes a frame as well.
            seconds += THINKS + FRAME;
            self.run().me.warmth = 90.0;
            let (here, is_aboard) = (self.place(), self.player().aboard);
            let omens = self.omens();
            let is_hit = |at: Vec2| {
                let near = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
                let due = omens.iter().filter(|(it, _)| it.left < SEES_AT);
                due.into_iter()
                    .any(|(it, from)| near.iter().any(|by| it.reach.holds(*from, at + *by * 0.2)))
            };
            let glass = self.tanks().into_iter().find(|at| at.distance(boss) < 0.1);
            let target = glass.unwrap_or(boss);
            let away = target - here;
            let ground = self.0.world().resource::<Ground>();
            // Out of the way first, then to the distance that the gun likes.
            let ways =
                (0..8).map(|turn| Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4));
            let out = ways
                .filter(|way| !is_hit(here + way * 1.6) || !is_hit(here + way * 2.4))
                .filter(|way| ground.slide(here, way * 1.6, false).distance(here) > 1.3)
                .max_by(|a, b| {
                    let good = |way: &Vec2| -((here + way * 1.6).distance(target) - keeps).abs();
                    good(a).total_cmp(&good(b))
                });
            let way = match out {
                // Nothing hurts it from the train.
                _ if is_aboard => Some(Vec2::X),
                Some(out) if is_hit(here) => Some(out),
                _ if away.length() > keeps + 0.8 => ground.way(here, boss, false),
                _ if away.length() < keeps - 0.8 => Some(-away.normalize_or(Vec2::X)),
                _ => None,
            };
            match way {
                Some(way) => self.walk_towards(way),
                None => self.hold_only(&[]),
            }
            let is_late = omens
                .iter()
                .any(|(it, from)| it.left < 0.12 && it.reach.holds(*from, here));
            if is_late {
                self.tap(KeyCode::Space);
            }
            self.aim(target);
            // An empty gun loads itself with the next pull. R again and again would only begin anew.
            self.press(MouseButton::Left, THINKS);
        }
        let cost = self.run().me.tolls[Toll::Strangers as usize];
        (seconds, cost)
    }
}

#[test]
fn the_one_from_the_vault_falls_in_a_minute_or_two_to_either_gun() {
    let fights = [(Gun::Nailer, 5.0), (Gun::Scattergun, 2.6)].map(|(gun, keeps)| {
        std::thread::spawn(move || (gun, Game::in_the_vault(gun).fight_the_specimen(keeps)))
    });
    for fight in fights {
        let (gun, (seconds, cost)) = fight.join().unwrap();
        println!("{gun:?}: {seconds:.0} seconds, {cost:.0} warmth");
        assert!((35.0..120.0).contains(&seconds), "{gun:?}: {seconds}");
    }
}

#[test]
fn whoever_leaves_the_marked_ground_is_not_hit_and_whoever_stays_is() {
    for leaves in [true, false] {
        let mut game = Game::in_the_vault(Gun::Nailer);
        game.run().tries.is_unhurt = false;
        let (boss, _) = game.specimen().unwrap();
        game.put(boss - Vec2::X * 4.5, 0.0, false);
        game.run().me.tolls = default();
        game.wait_until(8.0, |game| !game.omens().is_empty());
        let (omen, from) = game.omens()[0];
        assert!(omen.left > 0.55, "no time to see it");
        let here = game.place();
        assert!(omen.reach.holds(from, here));
        if leaves {
            // Across a lunge, and back from its arms.
            let away = (here - from).normalize();
            game.walk_towards(match omen.reach {
                Reach::Lane { .. } => away.perp(),
                _ => away,
            });
        }
        game.wait(omen.left + 0.2);
        let hurt = game.run().me.tolls[Toll::Strangers as usize];
        assert_eq!(hurt == 0.0, leaves, "lost {hurt}");
    }
}

#[test]
fn whoever_leans_on_a_tank_is_not_safe() {
    let mut game = Game::in_the_vault(Gun::Nailer);
    game.run().tries.is_unhurt = true;
    let (boss, _) = game.specimen().unwrap();
    let away = |at: &Vec2| at.distance(boss);
    let tanks = game.tanks();
    let tank = *tanks
        .iter()
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .unwrap();
    // Right at the glass, on a tile that counts as cover, with the big one beside it.
    let leans_at = tank + Vec2::X * 1.42 * (boss.x - tank.x).signum();
    let world = game.0.world_mut();
    let mut all = world.query::<(&Stranger, &mut Pos)>();
    let (_, mut at) = all.iter_mut(world).find(|(it, _)| it.is_boss()).unwrap();
    at.tile = leans_at + Vec2::Y * 0.6;
    game.wait_until(12.0, |game| {
        game.put(leans_at, 0.0, false);
        !game.omens().is_empty()
    });
}

#[test]
fn it_heals_in_a_tank_until_somebody_breaks_the_glass() {
    let mut game = Game::in_the_vault(Gun::Nailer);
    let world = game.0.world_mut();
    let mut all = world.query::<&mut Stranger>();
    let mut boss = all.iter_mut(world).find(|it| it.is_boss()).unwrap();
    let whole = boss.health();
    boss.set_health(whole * 0.75);
    game.wait_until(25.0, |game| {
        let (at, _) = game.specimen().unwrap();
        game.tanks().contains(&at)
    });
    let (glass, before) = game.specimen().unwrap();
    game.wait(1.5);
    let healed = game.specimen().unwrap().1;
    assert!(healed > before + 0.03, "{before} to {healed}");
    // From the side on which nothing stands.
    let middle = Vec2::new(22.5, 5.5);
    game.put(glass + (middle - glass).normalize() * 3.0, 0.0, false);
    let shots = game.tanks().len();
    for _ in 0..12 {
        if game.tanks().len() < shots {
            break;
        }
        game.shoot(glass);
        game.wait(0.25);
    }
    assert_eq!(game.tanks().len(), shots - 1, "the glass holds");
    game.wait(0.2);
    let (at, after) = game.specimen().unwrap();
    assert!(at != glass);
    game.wait(1.5);
    assert!(
        game.specimen().unwrap().1 <= after,
        "it heals without a tank"
    );
}

#[test]
fn a_subject_falls_sooner_to_two_kinds_of_blows_than_to_one() {
    // One blow of four each quarter of a second, always of the same kind or in turn.
    let fight = |kinds: &[Harm]| {
        let mut game = Game::at_a_hard_stop(Stop::Vault);
        game.clear_the_deck();
        game.put(Vec2::new(2.0, 8.0), FLOOR, true);
        game.send(
            new_stranger(Breed::Subject, false),
            Vec2::new(20.5, 5.5),
            0.0,
        );
        for blow in 0..100 {
            let world = game.0.world_mut();
            let mut all = world.query::<&mut Stranger>();
            let Some(mut other) = all.iter_mut(world).next() else {
                return blow;
            };
            let damage = other.takes(kinds[blow / 2 % kinds.len()], 4.0);
            other.hurt(damage, Vec2::ZERO, false, None);
            game.wait(0.25);
        }
        panic!("it never falls");
    };
    let (one, two) = (fight(&[Harm::Bullets]), fight(&[Harm::Bullets, Harm::Bar]));
    assert!(two <= 7, "{two} blows in turn");
    assert!((two + 4..45).contains(&one), "{one} blows of one kind");
}
