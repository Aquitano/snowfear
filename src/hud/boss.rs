//! How much is left of the big one that is fought, along the lower edge. It only reads the world: the
//! fight goes on in the same way whoever looks at it.

use bevy::{ecs::query::Allow, prelude::*};

use super::{Font, TEXT, column, enamel::Plate, lettering, moment::Moment, placed, put, show};
use crate::{
    bodies::{BOSS_EMBERS, BOSS_SCRAP, Body, Falling},
    bosses::{Bout, phases},
    iso::Pos,
    menu::Menu,
    own::Own,
    player::Player,
    run::Run,
    stops::{BossKind, boss_breed},
    strangers::{Breed, Stranger},
    trophies::{PRIZE_ROUNDS, prize},
    turns::Away,
};

/// Tiles from which nobody fights it any more, and the seconds for which the bar still stays then.
const FAR: f32 = 20.0;
const LINGERS: f32 = 2.0;
/// Seconds in which it fills up at first.
const FILLS_IN: f32 = 0.8;
/// What a hit has taken stays pale for so many seconds and then shrinks by this share each second.
const HOLDS: f32 = 0.5;
const FOLLOWS: f32 = 0.35;
/// Fire takes less than this in a picture, and is no hit.
const A_HIT: f32 = 0.004;
/// No big one has more marks than this.
const MOST_PHASES: usize = 2;

const BLOOD: Color = Color::srgb(0.80, 0.17, 0.13);
/// It stands open, and a hit takes more.
const OPEN: Color = Color::srgb(1.0, 0.62, 0.14);
/// Hits do little, or nothing gets to it.
const STEEL: Color = Color::srgb(0.43, 0.52, 0.60);
const LOST: Color = Color::srgb(0.96, 0.90, 0.76);
const MARK: Color = Color::srgb(0.95, 0.92, 0.84);

/// The big one at this stop, as the picture knows it.
#[derive(Resource, Default)]
pub struct Fight(Option<Foe>);

struct Foe {
    entity: Entity,
    breed: Breed,
    name: String,
    share: f32,
    /// Follows it slowly.
    pale: f32,
    /// A phase does not come back when it heals.
    lowest: f32,
    color: Color,
    since_hit: f32,
    shown_for: f32,
    /// Seconds for which the bar still shows.
    left: f32,
    has_fallen: bool,
}

impl Foe {
    fn new(entity: Entity, boss: &Stranger) -> Self {
        let share = boss.health_share();
        Self {
            entity,
            breed: boss.breed,
            name: match kind_of(boss.breed) {
                Some(kind) => kind.title().to_uppercase(),
                None => "THE CUSTODIAN".into(),
            },
            share,
            pale: share,
            lowest: share,
            color: BLOOD,
            since_hit: 0.0,
            shown_for: 0.0,
            left: 0.0,
            has_fallen: false,
        }
    }

    fn take(&mut self, share: f32, dt: f32) {
        self.since_hit = match share < self.share - A_HIT {
            true => 0.0,
            false => self.since_hit + dt,
        };
        self.share = share;
        self.lowest = self.lowest.min(share);
        if self.since_hit > HOLDS {
            self.pale -= FOLLOWS * dt;
        }
        self.pale = self.pale.max(share);
    }
}

fn kind_of(breed: Breed) -> Option<BossKind> {
    let mut kinds = BossKind::ALL.into_iter();
    kinds.find(|kind| boss_breed(*kind) == breed)
}

/// What the player at this computer has got for it.
fn worth(breed: Breed, has_prize: bool, stands: bool) -> String {
    let prize = kind_of(breed).filter(|_| has_prize).map(prize);
    let prize = prize.map(|it| format!("{}   {PRIZE_ROUNDS} rounds", it.name()));
    let embers = stands.then(|| format!("{BOSS_EMBERS} embers"));
    let all = [prize, Some(format!("{BOSS_SCRAP} scrap")), embers];
    all.into_iter().flatten().collect::<Vec<_>>().join("   ")
}

pub fn watch_the_fight(
    time: Res<Time<Real>>,
    run: Res<Run>,
    own: Res<Own>,
    mut fight: ResMut<Fight>,
    mut moment: ResMut<Moment>,
    strangers: Query<(Entity, &Stranger, &Pos, Option<&Bout>)>,
    fallen: Query<(), Or<(With<Falling>, With<Body>)>>,
    players: Query<(&Player, &Pos), Allow<Away>>,
    mut deeds: Local<usize>,
) {
    let dt = time.delta_secs();
    let me = run.person(own.player.who);
    let done = me.map_or(0, |it| it.feats.deeds.len());
    let has_prize = done > std::mem::replace(&mut *deeds, done);
    let boss = strangers
        .iter()
        .find(|(_, it, ..)| it.is_boss() || it.is_facility_guardian());
    let Some((entity, boss, at, bout)) = boss else {
        let Some(foe) = &mut fight.0 else { return };
        if !foe.has_fallen {
            // The train may have left it behind instead.
            if !fallen.contains(foe.entity) {
                fight.0 = None;
                return;
            }
            foe.has_fallen = true;
            foe.left = LINGERS;
            // The end of the round has a sign of its own.
            if run.ending.is_none() {
                let stands = me.is_some_and(|it| it.fallen.is_none());
                moment.slain(&foe.name, worth(foe.breed, has_prize, stands));
            }
        }
        foe.take(0.0, dt);
        foe.left -= dt;
        if foe.left <= 0.0 {
            fight.0 = None;
        }
        return;
    };
    let foe = match &mut fight.0 {
        Some(foe) if foe.entity == entity => foe,
        other => other.insert(Foe::new(entity, boss)),
    };
    foe.take(boss.health_share(), dt);
    foe.color = match boss.boss_resistance() {
        _ if boss.is_under() => STEEL,
        more if more > 1.0 => OPEN,
        _ => BLOOD,
    };
    let is_there = players.iter().any(|(player, place)| {
        let stands = run.person(player.who).is_some_and(|it| it.fallen.is_none());
        stands && !player.aboard && place.tile.distance(at.tile) < FAR
    });
    let has_begun = foe.share < 1.0 || bout.map_or(boss.is_hunting(), Bout::has_begun);
    foe.left = match is_there && has_begun {
        true => LINGERS,
        false => (foe.left - dt).max(0.0),
    };
    foe.shown_for = match foe.left > 0.0 {
        true => foe.shown_for + dt,
        false => 0.0,
    };
}

#[derive(Component)]
pub enum BossPart {
    Whole,
    Name,
    Pale,
    Health,
    Mark(usize),
}

pub fn spawn_boss(column_below: &mut ChildSpawnerCommands, font: &Font) {
    let filling = || {
        placed(Node {
            left: px(0),
            width: percent(0),
            height: percent(100),
            ..default()
        })
    };
    let whole = Node {
        display: Display::None,
        width: percent(100),
        max_width: px(240),
        align_items: AlignItems::Center,
        ..column(0.0)
    };
    column_below
        .spawn((BossPart::Whole, whole))
        .with_children(|whole| {
            whole.spawn((BossPart::Name, lettering(font, "", 1.0, TEXT)));
            let groove = Node {
                width: percent(100),
                height: px(8),
                padding: UiRect::all(px(1)),
                ..default()
            };
            whole
                .spawn((Plate::Socket.node(), groove))
                .with_children(|groove| {
                    let inside = Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    };
                    groove.spawn(inside).with_children(|inside| {
                        inside.spawn((BossPart::Pale, BackgroundColor(LOST), filling()));
                        inside.spawn((BossPart::Health, BackgroundColor(BLOOD), filling()));
                        for phase in 0..MOST_PHASES {
                            let mark = Node {
                                width: px(1),
                                ..filling()
                            };
                            inside.spawn((BossPart::Mark(phase), BackgroundColor(MARK), mark));
                        }
                    });
                });
        });
}

pub fn show_boss(
    fight: Res<Fight>,
    menu: Res<Menu>,
    mut parts: Query<(
        &BossPart,
        &mut Node,
        Option<&mut Text>,
        Option<&mut BackgroundColor>,
    )>,
) {
    let foe = fight.0.as_ref().filter(|foe| foe.left > 0.0);
    let foe = foe.filter(|_| !menu.stops_the_world());
    for (part, mut node, text, color) in &mut parts {
        if let BossPart::Whole = part {
            show(&mut node, foe.is_some());
        }
        let Some(foe) = foe else { continue };
        let fills = (foe.shown_for / FILLS_IN).min(1.0);
        let fills = 1.0 - (1.0 - fills).powi(3);
        let mut reach = |share: f32| {
            let width = percent(share * fills * 100.0);
            if node.width != width {
                node.width = width;
            }
        };
        match part {
            BossPart::Whole => {}
            BossPart::Name => {
                if let Some(mut text) = text {
                    put(&mut text, foe.name.clone());
                }
            }
            BossPart::Pale => reach(foe.pale),
            BossPart::Health => {
                reach(foe.share);
                if let Some(mut color) = color {
                    color.set_if_neq(BackgroundColor(foe.color));
                }
            }
            BossPart::Mark(phase) => {
                let at = phases(foe.breed).get(*phase).copied();
                let at = at.filter(|at| *at <= foe.lowest);
                show(&mut node, at.is_some());
                let left = percent(at.unwrap_or(0.0) * 100.0);
                if node.left != left {
                    node.left = left;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, strangers::new_stranger};
    use std::time::Duration;

    /// Somebody in front of a big one. Returns both of them.
    fn before(boss: Stranger) -> (World, Entity, Entity) {
        let mut world = World::new();
        world.insert_resource(Run::new(1, Legacy::default()));
        world.init_resource::<Time<Real>>();
        world.init_resource::<Own>();
        world.init_resource::<Fight>();
        world.init_resource::<Moment>();
        let at = Pos::at(Vec2::new(12.0, 6.0), 0.0);
        let boss = world.spawn((boss.wait(), at, Bout::default())).id();
        let outside = Player {
            aboard: false,
            ..default()
        };
        let player = world.spawn((outside, at)).id();
        (world, boss, player)
    }

    fn look(world: &mut World, seconds: f32) -> Option<String> {
        for _ in 0..(seconds * 60.0).ceil() as u32 {
            let step = Duration::from_secs(1) / 60;
            world.resource_mut::<Time<Real>>().advance_by(step);
            world.run_system_cached(watch_the_fight).unwrap();
        }
        let foe = world.resource::<Fight>().0.as_ref();
        foe.filter(|it| it.left > 0.0).map(|it| it.name.clone())
    }

    fn all(run: &Run) -> Vec<(Stranger, String)> {
        let of_a_land = |kind: BossKind| {
            let boss = new_stranger(boss_breed(kind), false).branch_boss(run);
            (boss, kind.title().to_uppercase())
        };
        let guardian = new_stranger(Breed::Custodian, false).facility_guardian(run);
        let mut all: Vec<_> = BossKind::ALL.map(of_a_land).into();
        all.push((guardian, "THE CUSTODIAN".into()));
        all
    }

    #[test]
    fn the_bar_of_every_boss_is_there_as_long_as_somebody_fights_it() {
        for (boss, name) in all(&Run::new(1, Legacy::default())) {
            let (mut world, boss, player) = before(boss);
            assert_eq!(look(&mut world, 1.0), None, "nobody has woken {name}");
            let mut it = world.get_mut::<Stranger>(boss).unwrap();
            it.hurt(20.0, Vec2::ZERO, false, Some(0));
            it.dive();
            assert_eq!(look(&mut world, 1.0), Some(name.clone()), "also under ice");
            world.get_mut::<Player>(player).unwrap().aboard = true;
            assert_eq!(
                look(&mut world, LINGERS + 0.1),
                None,
                "{name} is left alone"
            );
            world.get_mut::<Player>(player).unwrap().aboard = false;
            assert_eq!(look(&mut world, 0.1), Some(name));
        }
    }

    #[test]
    fn only_a_boss_that_falls_is_slain() {
        for falls in [true, false] {
            for (boss, name) in all(&Run::new(1, Legacy::default())) {
                let (mut world, boss, _) = before(boss);
                look(&mut world, 0.1);
                if falls {
                    world.entity_mut(boss).remove::<Stranger>().insert(Body);
                } else {
                    world.despawn(boss);
                }
                look(&mut world, 0.1);
                let title = world.resource::<Moment>().title().map(str::to_owned);
                assert_eq!(title, falls.then(|| format!("{name} IS SLAIN")));
            }
        }
    }
}
