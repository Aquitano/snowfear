//! The train itself: its cars, and the things standing in them.

use bevy::prelude::*;

use crate::{
    art::{
        Art, Look,
        models::{FLOOR, HANGING_LAMP},
    },
    ground::Ground,
    interact::Action,
    iso::{Layer, Nudge, Pos},
    lamps::{Soft, ThroughWindows},
    own::Own,
    ride::{Late, Ride},
    run::{Disguise, Intruder, Run},
    stops::Hides,
    strangers::{new_stranger, spawn_stranger, wear_coat},
    traces::Embers,
    train::{
        BELONGINGS, BelongingId, CARS, DOOR_Y, FIXTURES, TRAIN_CARS, TRAIN_WIDTH, car_at, car_start,
    },
    view::{Glow, Halo, Outlook},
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
    /// The car is open, wherever the player is.
    InUse,
    /// Walls that would hide the car ahead.
    InsideThisCarOrBehind,
    Plough(bool),
}

/// Swings from the ceiling around this place while the train moves.
#[derive(Component)]
pub struct Hangs(Vec2);

#[derive(Component, Clone, Copy)]
pub struct Item {
    pub belonging: BelongingId,
    pub fake: bool,
}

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
    let lamp = |radius, power, halo| Glow {
        color: COLD_LAMP_COLOR,
        radius,
        power,
        flicker: 0.02,
        lift: 0.0,
        in_train: false,
        halo: Some(Halo {
            radius: halo,
            power: 0.9,
            lift: 0.0,
        }),
    };
    commands.spawn((
        crate::InRun,
        Pos::new(3.9, -11.25, 39.0),
        Layer::Train,
        Visibility::default(),
        lamp(190.0, 1.5, 40.0),
    ));
    commands.spawn((
        crate::InRun,
        Pos::new(4.2, -4.2, 79.0),
        Layer::Train,
        Visibility::default(),
        Soft,
        lamp(70.0, 0.6, 20.0),
    ));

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
            art.sprite(fixture.look),
        ));
        match fixture.look {
            Look::Stove => {
                entity.insert(Action::Stove);
                // The fire shines from the stove door, so that the stove does not stand in its light.
                commands.spawn((
                    crate::InRun,
                    Shown {
                        car: fixture.car,
                        when: When::Inside,
                    },
                    Pos::new(fixture.at.tile.x, fixture.at.tile.y + 0.6, FLOOR),
                    Layer::Train,
                    Visibility::default(),
                    Embers,
                    Glow {
                        color: Vec3::new(1.0, 0.42, 0.16),
                        radius: 150.0,
                        power: 0.85,
                        flicker: 0.2,
                        lift: 13.0,
                        in_train: false,
                        halo: Some(Halo {
                            radius: 34.0,
                            power: 0.22,
                            lift: 13.0,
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

    // The mouse needs a picture to point at, and the wall that holds the door is cut away.
    let unseen = |look: Look| {
        let (sprite, anchor) = art.sprite(look);
        let color = Color::NONE;
        (Sprite { color, ..sprite }, anchor)
    };
    commands.spawn((
        crate::InRun,
        Action::StepOut,
        Pos::new(TRAIN_WIDTH - 0.1, DOOR_Y, FLOOR),
        Layer::TrainFront,
        unseen(Look::Doorstep),
    ));
    commands.spawn((
        crate::InRun,
        Action::Board,
        Pos::new(TRAIN_WIDTH + 0.3, DOOR_Y, FLOOR),
        Layer::TrainFront,
        Nudge(8.0),
        unseen(Look::SideDoor),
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

    // One lamp to a car, so that everything in it has one clear shadow.
    let rest = Pos::new(2.0, start + 4.6, FLOOR);
    commands.spawn((
        crate::InRun,
        Shown {
            car,
            when: When::Inside,
        },
        Hangs(rest.tile),
        rest,
        Layer::Train,
        Nudge(0.6),
        art.sprite(Look::HangingLamp),
        Glow {
            color: LAMP_COLOR,
            radius: 170.0,
            power: 1.15,
            flicker: 0.03,
            lift: HANGING_LAMP,
            in_train: true,
            halo: Some(Halo {
                radius: 16.0,
                power: 0.35,
                lift: HANGING_LAMP,
            }),
        },
    ));
    commands.spawn((
        crate::InRun,
        Shown {
            car,
            when: When::InUse,
        },
        ThroughWindows,
        rest,
        Layer::Train,
        Visibility::default(),
        Glow {
            color: LAMP_COLOR,
            radius: 230.0,
            power: 1.5,
            flicker: 0.03,
            lift: 88.0,
            in_train: true,
            halo: None,
        },
    ));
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
    // The lamp over the door, and a marker lamp under the hull.
    for (y, radius, power, lift, halo_radius) in [
        (DOOR_Y, 84.0, 0.7, 58.0, 26.0),
        (2.65, 40.0, 0.6, 12.0, 12.0),
    ] {
        commands.spawn((
            crate::InRun,
            Shown {
                car,
                when: When::ClosedFromOutside { lit: true },
            },
            Pos::new(4.6, start + y, 0.0),
            Layer::Train,
            Visibility::default(),
            Soft,
            Glow {
                color: COLD_LAMP_COLOR,
                radius,
                power,
                flicker: 0.03,
                lift,
                in_train: true,
                halo: Some(Halo {
                    radius: halo_radius,
                    power: 0.55,
                    lift,
                }),
            },
        ));
    }
}

pub fn show_parts(
    run: Res<Run>,
    outlook: Res<Outlook>,
    own: Res<Own>,
    mut parts: Query<(&Shown, &mut Visibility)>,
) {
    let inside = own.player.aboard && outlook.0.is_none();
    let car = car_at(own.tile.y);
    for (shown, mut visibility) in &mut parts {
        let open = shown.car < run.cars_open;
        let visible = match shown.when {
            When::ClosedFromOutside { lit } => !inside && lit == open,
            When::LockedFromInside => inside && !open,
            When::Inside => inside && open,
            When::InUse => open,
            When::InsideThisCarOrBehind => inside && open && car >= shown.car,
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
    mut run: ResMut<Run>,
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
    if let (Some(Intruder::Loose { in_a_coat, .. }), Some(tile)) = (run.intruder, hiding_place) {
        let mut stranger = new_stranger(true);
        if in_a_coat {
            let players = run.crew.len();
            let who = run.rng.usize(0..players);
            wear_coat(&mut stranger, who);
        }
        spawn_stranger(&mut commands, &art, tile, stranger);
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
        let place = run.place(id);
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
            if fake {
                entity.insert(Late);
            }
            if belonging.look == Look::Lantern {
                entity.insert(Glow {
                    color: LAMP_COLOR,
                    radius: 110.0,
                    power: 0.55,
                    flicker: if fake { 0.0 } else { 0.15 },
                    lift: 6.0,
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
        Intruder::Loose { in_a_coat, .. } => Intruder::Loose {
            stolen: 0,
            in_a_coat,
        },
        Intruder::Aboard => Intruder::Aboard,
    }
}

/// The lamps swing across the car and a little along it.
pub fn swing_lamps(ride: Res<Ride>, mut lamps: Query<(&Hangs, &mut Pos)>) {
    for (hangs, mut pos) in &mut lamps {
        pos.tile = hangs.0 + Vec2::new(0.42, 0.14) * ride.sway;
    }
}
