//! The train itself: its cars, and the things standing in them.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    ground::Ground,
    interact::Action,
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    player::Player,
    run::{Disguise, Intruder, Run, Screen},
    stops::Hides,
    strangers::spawn_stranger,
    train::{
        BELONGINGS, BelongingId, CARS, DOOR_Y, FIXTURES, TRAIN_CARS, TRAIN_WIDTH, car_at, car_start,
    },
    view::{Glow, Halo},
};

/// When a part of the train is drawn.
#[derive(Component, Clone, Copy)]
pub struct Shown {
    car: usize,
    when: When,
}

#[derive(Clone, Copy, PartialEq)]
enum When {
    /// Seen from outside, with lit windows once the car is in use.
    ClosedFromOutside {
        lit: bool,
    },
    /// The car is still locked and the player is inside the train.
    LockedFromInside,
    /// The car is open and the player is inside the train.
    Inside,
    /// Walls that would hide the car ahead.
    InsideThisCarOrBehind,
    Plough(bool),
}

/// Stands loose in the car and hops when the train crosses a rail joint.
#[derive(Component)]
pub struct Rattles {
    rest: f32,
}

#[derive(Component, Clone, Copy)]
pub struct Item {
    pub belonging: BelongingId,
    pub fake: bool,
}

const RAIL_LENGTH: f32 = 9.0;
const LAMP_COLOR: Vec3 = Vec3::new(1.0, 0.7, 0.42);
const COLD_LAMP_COLOR: Vec3 = Vec3::new(0.66, 0.88, 1.0);

pub fn spawn_train(commands: &mut Commands, art: &Art) {
    for plough in [false, true] {
        commands.spawn((
            crate::InRun,
            Shown {
                car: 0,
                when: When::Plough(plough),
            },
            Pos::new(0.0, 0.0, 0.0),
            Layer::Train,
            Nudge(-30.0),
            art.sprite(Look::Engine { plough }),
        ));
    }
    for (at, radius, power, halo) in [
        (Pos::new(3.9, -11.25, 39.0), 160.0, 1.5, 40.0),
        (Pos::new(4.2, -4.2, 79.0), 70.0, 0.6, 20.0),
    ] {
        commands.spawn((
            crate::InRun,
            at,
            Visibility::default(),
            Glow {
                color: COLD_LAMP_COLOR,
                radius,
                power,
                flicker: 0.02,
                lift: -14.0,
                in_train: false,
                halo: Some(Halo {
                    radius: halo,
                    power: 0.9,
                    lift: 0.0,
                }),
            },
        ));
    }

    for car in 0..CARS {
        spawn_car(commands, art, car);
    }
    for car in 0..TRAIN_CARS as usize {
        spawn_closed_car(commands, art, car);
    }

    for fixture in FIXTURES {
        let mut entity = commands.spawn((
            crate::InRun,
            Shown {
                car: fixture.car,
                when: When::Inside,
            },
            fixture.at,
            Layer::Train,
            Nudge(fixture.nudge),
            Rattles {
                rest: fixture.at.height,
            },
            art.sprite(fixture.look),
        ));
        match fixture.look {
            Look::Stove => {
                entity.insert((
                    Action::Stove,
                    Glow {
                        color: Vec3::new(1.0, 0.42, 0.16),
                        radius: 120.0,
                        power: 0.7,
                        flicker: 0.3,
                        lift: -10.0,
                        in_train: false,
                        halo: Some(Halo {
                            radius: 34.0,
                            power: 0.22,
                            lift: 14.0,
                        }),
                    },
                ));
            }
            Look::RouteTable => {
                entity.insert(Action::RouteTable);
            }
            Look::Bunk => {
                entity.insert(Action::Bunk);
            }
            Look::Workbench => {
                entity.insert(Action::Workbench);
            }
            Look::PloughLever => {
                entity.insert(Action::PloughLever);
            }
            _ => {}
        }
    }

    commands.spawn((
        crate::InRun,
        Action::StepOut,
        Pos::new(TRAIN_WIDTH - 0.1, DOOR_Y, FLOOR),
    ));
    commands.spawn((
        crate::InRun,
        Action::Board,
        Pos::new(TRAIN_WIDTH + 0.3, DOOR_Y, FLOOR),
    ));
}

fn spawn_car(commands: &mut Commands, art: &Art, car: usize) {
    let start = car_start(car);
    let origin = Pos::new(0.0, start, 0.0);
    let last = car + 1 == CARS;
    let mut part = |when: When, pos: Pos, layer: Layer, nudge: f32, look: Look| {
        commands
            .spawn((
                crate::InRun,
                Shown { car, when },
                pos,
                layer,
                Nudge(nudge),
                art.sprite(look),
            ))
            .id()
    };
    part(When::Inside, origin, Layer::Train, -25.0, Look::CarShell);
    let lip = if last { Look::LastCarLip } else { Look::CarLip };
    part(When::Inside, origin, Layer::TrainFront, 0.0, lip);
    let wall = if car == 0 {
        When::Inside
    } else {
        When::InsideThisCarOrBehind
    };
    let columns: &[f32] = if car == 0 {
        &[0.5, 1.5, 2.5, 3.5]
    } else {
        &[0.5, 3.5]
    };
    for &x in columns {
        let look = if car == 0 && x > 2.0 {
            Look::BulkheadWindow
        } else {
            Look::Bulkhead
        };
        part(wall, Pos::new(x, start, FLOOR), Layer::Train, -0.6, look);
    }

    if car > 0 {
        let gangway = Pos::new(0.0, start - 1.0, 0.0);
        part(When::Inside, gangway, Layer::Train, -20.0, Look::Gangway);
        let door = part(
            When::LockedFromInside,
            Pos::new(2.0, start - 1.0, FLOOR),
            Layer::TrainFront,
            0.5,
            Look::CarDoor,
        );
        commands
            .entity(door)
            .insert((Action::CarDoor(car), Hides(art.bounds(Look::CarDoor))));
        if car == 1 {
            commands.spawn((
                crate::InRun,
                Shown {
                    car,
                    when: When::LockedFromInside,
                },
                Pos::new(2.0, start - 1.0, FLOOR),
                Layer::TrainFront,
                Nudge(0.6),
                art.sprite(Look::Frost),
                Hides(art.bounds(Look::Frost)),
            ));
        }
    }

    for (y, power) in [(2.4, 1.0), (6.8, 1.0)] {
        commands.spawn((
            crate::InRun,
            Shown {
                car,
                when: When::Inside,
            },
            Pos::new(2.0, start + y, FLOOR),
            Visibility::default(),
            Glow {
                color: LAMP_COLOR,
                radius: 140.0,
                power,
                flicker: 0.03,
                lift: 8.0,
                in_train: true,
                halo: None,
            },
        ));
    }
}

/// What a car looks like while nobody is in it, or while it is still locked.
fn spawn_closed_car(commands: &mut Commands, art: &Art, car: usize) {
    let start = car_start(car);
    let origin = Pos::new(0.0, start, 0.0);
    let number = car as u8 + 1;
    for lit in [false, true] {
        commands.spawn((
            crate::InRun,
            Shown {
                car,
                when: When::ClosedFromOutside { lit },
            },
            origin,
            Layer::TrainFront,
            Nudge(5.0),
            art.sprite(Look::ClosedCar { number, lit }),
        ));
    }
    commands.spawn((
        crate::InRun,
        Shown {
            car,
            when: When::LockedFromInside,
        },
        origin,
        Layer::TrainFront,
        Nudge(1.0),
        art.sprite(Look::LockedCar),
    ));
    // Windows, the lamp over the door, and a marker lamp under the hull.
    for (y, color, radius, power, halo) in [
        (3.4, LAMP_COLOR, 90.0, 0.55, None),
        (DOOR_Y, COLD_LAMP_COLOR, 84.0, 0.8, Some((26.0, 0.55, 58.0))),
        (2.65, COLD_LAMP_COLOR, 40.0, 0.7, Some((12.0, 0.6, 12.0))),
    ] {
        commands.spawn((
            crate::InRun,
            Shown {
                car,
                when: When::ClosedFromOutside { lit: true },
            },
            Pos::new(4.6, start + y, 0.0),
            Visibility::default(),
            Glow {
                color,
                radius,
                power,
                flicker: 0.03,
                lift: 6.0,
                in_train: true,
                halo: halo.map(|(radius, power, lift)| Halo {
                    radius,
                    power,
                    lift,
                }),
            },
        ));
    }
}

pub fn show_parts(
    run: Res<Run>,
    screen: Res<State<Screen>>,
    player: Query<(&Player, &Pos)>,
    mut parts: Query<(&Shown, &mut Visibility)>,
) {
    let (inside, y) = match player.single() {
        Ok((player, pos)) => (player.aboard && *screen.get() != Screen::Title, pos.tile.y),
        Err(_) => (false, 0.0),
    };
    for (shown, mut visibility) in &mut parts {
        let open = shown.car < run.cars_open;
        let visible = match shown.when {
            When::ClosedFromOutside { lit } => !inside && lit == open,
            When::LockedFromInside => inside && !open,
            When::Inside => inside && open,
            When::InsideThisCarOrBehind => inside && open && car_at(y) >= shown.car,
            When::Plough(plough) => plough == run.plough,
        };
        visibility.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

type Arrangement = (
    Option<Intruder>,
    Vec<BelongingId>,
    Vec<(BelongingId, usize)>,
    usize,
);

/// Rebuilds the loose things whenever what stands where has changed.
pub fn arrange_belongings(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut ground: ResMut<Ground>,
    items: Query<(Entity, &Item, &Pos)>,
    mut arranged: Local<Option<Arrangement>>,
) {
    let wanted = (
        run.intruder.map(without_counters),
        run.lost_belongings.clone(),
        run.shifted.clone(),
        run.cars_open,
    );
    if arranged.as_ref() == Some(&wanted) && !items.is_empty() {
        return;
    }
    *arranged = Some(wanted);

    let hiding_place = items
        .iter()
        .find(|(_, item, _)| item.fake)
        .map(|(.., pos)| pos.tile);
    if let (Some(Intruder::Loose { .. }), Some(tile)) = (run.intruder, hiding_place) {
        spawn_stranger(&mut commands, &art, tile, true);
    }
    for (entity, ..) in &items {
        commands.entity(entity).despawn();
    }

    ground.cars_open = run.cars_open;
    ground.aboard_blocked = FIXTURES
        .iter()
        .flat_map(|fixture| fixture.tiles)
        .map(|&(x, y)| IVec2::new(x, y))
        .collect();

    for id in (0..BELONGINGS.len()).filter(|&id| BELONGINGS[id].car < run.cars_open) {
        let belonging = &BELONGINGS[id];
        let place = match run.shifted.iter().find(|(other, _)| *other == id) {
            Some((_, spot)) => belonging.spots[*spot],
            None => belonging.home,
        };
        let disguise = match run.intruder {
            Some(Intruder::Posing {
                belonging,
                disguise,
                ..
            }) if belonging == id => Some(disguise),
            _ => None,
        };
        let mut put = |pos: Pos, fake: bool| {
            let mut entity = commands.spawn((
                crate::InRun,
                Shown {
                    car: belonging.car,
                    when: When::Inside,
                },
                Item {
                    belonging: id,
                    fake,
                },
                Action::Belonging,
                pos,
                Layer::Train,
                Nudge(if pos.height > FLOOR { 0.4 } else { 0.0 }),
                art.sprite(belonging.look),
            ));
            if !fake {
                entity.insert(Rattles { rest: pos.height });
            }
            if belonging.look == Look::Lantern {
                entity.insert(Glow {
                    color: LAMP_COLOR,
                    radius: 70.0,
                    power: 0.5,
                    flicker: if fake { 0.0 } else { 0.15 },
                    lift: 4.0,
                    in_train: true,
                    halo: None,
                });
            }
            let in_the_way = !matches!(belonging.look, Look::Boots | Look::Lantern);
            if pos.height == FLOOR && in_the_way {
                ground.aboard_blocked.insert(pos.tile.floor().as_ivec2());
            }
            entity.id()
        };
        // A copy stays even after the real thing is gone.
        if run.has(id) && disguise != Some(Disguise::Swap) {
            put(place, false);
        }
        match disguise {
            None => {}
            Some(Disguise::Double(spot)) => {
                put(belonging.spots[spot], true);
            }
            Some(Disguise::Swap) => {
                let copy = put(place, true);
                let (mut sprite, mut anchor) = art.sprite(belonging.look);
                sprite.flip_x = true;
                anchor.0.x = -anchor.0.x;
                commands.entity(copy).insert((sprite, anchor));
            }
        }
    }
}

fn without_counters(intruder: Intruder) -> Intruder {
    match intruder {
        Intruder::Posing {
            belonging,
            disguise,
            ..
        } => Intruder::Posing {
            belonging,
            disguise,
            tunnels: 0,
            stolen: 0,
        },
        Intruder::Loose { .. } => Intruder::Loose { stolen: 0 },
        Intruder::Aboard => Intruder::Aboard,
    }
}

/// The wheels hit each rail joint twice, front of the train first.
pub fn rattle(motion: Res<Motion>, mut things: Query<(&Rattles, &mut Pos)>) {
    for (rattles, mut pos) in &mut things {
        let along = (motion.odometer - pos.tile.y).rem_euclid(RAIL_LENGTH);
        let hit = motion.speed > 1.0 && (along < 0.7 || (1.5..2.2).contains(&along));
        let height = rattles.rest + if hit { 1.0 } else { 0.0 };
        if pos.height != height {
            pos.height = height;
        }
    }
}
