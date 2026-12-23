//! The train itself: its cars, and the things standing in them.

use bevy::prelude::*;

use crate::{
    art::{
        Art, Look,
        models::{FLOOR, HANGING_LAMP},
    },
    furnish::{blocked_tiles, dressed},
    ground::Ground,
    haunt::{Disguise, Haunt, Intruder},
    interact::Action,
    iso::{Layer, Nudge, Pos},
    lamps::{Soft, ThroughWindows},
    own::Own,
    ride::{Late, Ride},
    run::{Belonging, Run},
    stops::Hides,
    strangers::{new_stranger, spawn_stranger, wear_coat},
    traces::Embers,
    train::{CARS, DOOR_Y, FIXTURES, Kind, Place, TRAIN_CARS, TRAIN_WIDTH, car_at, car_start},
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
    pub id: u32,
    pub kind: Kind,
    pub fake: bool,
}

/// Goes when the train is furnished anew.
#[derive(Component)]
pub struct Fitted;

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
        commands.spawn((
            crate::InRun,
            Shown {
                car: fixture.car,
                when: When::Inside,
            },
            fixture.at,
            Layer::Train,
            fixture.action,
            art.sprite(fixture.look),
        ));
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

/// Everything that decides what stands where and how it looks.
type Arrangement = (Vec<Belonging>, Option<Haunt>, usize);

/// Puts the things into the train anew whenever something about them has changed.
pub fn arrange_belongings(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    fitted: Query<Entity, With<Fitted>>,
    mut arranged: Local<Option<Arrangement>>,
    mut was_loose: Local<bool>,
) {
    let loose = match run.intruder {
        Some(Intruder::Loose {
            in_a_coat, from, ..
        }) => Some((in_a_coat, from)),
        _ => None,
    };
    if let Some((in_a_coat, from)) = loose.filter(|_| !*was_loose) {
        let mut stranger = new_stranger(true);
        if in_a_coat {
            let players = run.crew.len();
            let who = run.rng.usize(0..players);
            wear_coat(&mut stranger, who);
        }
        spawn_stranger(&mut commands, &art, from.as_vec2() + 0.5, stranger);
    }
    *was_loose = loose.is_some();

    let wanted = (run.belongings.clone(), run.haunt(), run.cars_open);
    if arranged.as_ref() == Some(&wanted) && !fitted.is_empty() {
        return;
    }
    *arranged = Some(wanted);
    for entity in &fitted {
        commands.entity(entity).despawn();
    }
    ground.cars_open = run.cars_open;
    ground.aboard_blocked = blocked_tiles(&run);
    for thing in &run.belongings {
        let disguise = run.copy_of(thing.id);
        if disguise != Some(Disguise::Swap) && !thing.is_lifted {
            stand(&mut commands, &art, &run, thing, thing.place, false);
        }
        let copy = match disguise {
            None => continue,
            Some(Disguise::Double(place)) => place,
            Some(Disguise::Swap) => Place {
                turned: !thing.place.turned,
                ..thing.place
            },
        };
        stand(&mut commands, &art, &run, thing, copy, true);
    }
    if let Some(Haunt::Wall { cell }) = run.haunt() {
        leave_wet_prints(&mut commands, &art, &ground, cell);
    }
}

fn stand(
    commands: &mut Commands,
    art: &Art,
    run: &Run,
    thing: &Belonging,
    place: Place,
    fake: bool,
) {
    let kind = thing.kind;
    let pos = place.pos(kind);
    let shown = Shown {
        car: place.car(kind),
        when: When::Inside,
    };
    let is_long = place.cells(kind).len() > 1;
    let nudge = match kind {
        _ if kind.make().on_the_wall => 0.4,
        // So that whoever stands beside it is not drawn behind it.
        _ if is_long && kind != Kind::Stove => -0.6,
        _ => 0.0,
    };
    let (mut sprite, anchor) = dressed(art, kind, place.turned);
    let is_frozen = run.is_frozen(thing.id);
    if is_frozen {
        sprite.color = Color::srgb(0.66, 0.95, 1.5);
    }
    let mut entity = commands.spawn((
        crate::InRun,
        Fitted,
        shown,
        Item {
            id: thing.id,
            kind,
            fake,
        },
        // A copy never does what the real one does.
        if fake {
            Action::Belonging
        } else {
            kind.action()
        },
        pos,
        Layer::Train,
        Nudge(nudge),
        sprite,
        anchor,
    ));
    if fake {
        entity.insert(Late);
    }
    if kind == Kind::Lantern {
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
    if is_frozen {
        commands.spawn((
            crate::InRun,
            Fitted,
            shown,
            pos,
            Layer::Train,
            Visibility::default(),
            Soft,
            Glow {
                color: Vec3::new(0.3, 0.7, 1.0),
                radius: 70.0,
                power: 0.7,
                flicker: 0.05,
                lift: 8.0,
                in_train: false,
                halo: None,
            },
        ));
    }
    if kind == Kind::Stove {
        // The fire shines from the stove door, so that the stove does not stand in its light.
        let door = if place.turned { Vec2::X } else { Vec2::Y } * 0.6;
        let is_wrong = run.is_burning_wrong(thing.id);
        commands.spawn((
            crate::InRun,
            Fitted,
            shown,
            Pos {
                tile: pos.tile + door,
                ..pos
            },
            Layer::Train,
            Visibility::default(),
            Embers,
            Glow {
                color: if is_wrong {
                    Vec3::new(0.35, 1.0, 0.55)
                } else {
                    Vec3::new(1.0, 0.42, 0.16)
                },
                radius: 150.0,
                power: 0.85,
                flicker: if is_wrong { 0.7 } else { 0.2 },
                lift: 13.0,
                in_train: false,
                halo: Some(Halo {
                    radius: 34.0,
                    power: if is_wrong { 0.5 } else { 0.22 },
                    lift: 13.0,
                }),
            },
        ));
    }
}

/// From the side door to the place where they stop, and a puddle there.
fn leave_wet_prints(commands: &mut Commands, art: &Art, ground: &Ground, cell: IVec2) {
    let end = cell.as_vec2() + 0.5;
    let shown = Shown {
        car: car_at(end.y),
        when: When::Inside,
    };
    let mut at = Vec2::new(TRAIN_WIDTH - 0.4, DOOR_Y + 0.5);
    let mut left_foot = false;
    for _ in 0..80 {
        let next = ground.next_step(at, end, true).unwrap_or(end);
        let way = (next - at).normalize_or(Vec2::NEG_X);
        for along in [0.0, 0.5] {
            left_foot = !left_foot;
            let side = way.perp() * if left_foot { 0.14 } else { -0.14 };
            let (mut sprite, anchor) = art.sprite(Look::Dot);
            sprite.custom_size = Some(Vec2::new(4.0, 2.0));
            sprite.color = Color::srgba(0.08, 0.14, 0.24, 0.75);
            let tile = at + (next - at) * along + side;
            commands.spawn((
                crate::InRun,
                Fitted,
                Shown {
                    car: car_at(tile.y),
                    ..shown
                },
                Pos {
                    tile,
                    height: FLOOR + 0.5,
                },
                Layer::Train,
                Nudge(-8.0),
                sprite,
                anchor,
            ));
        }
        at = next;
        if at.distance(end) < 0.1 {
            break;
        }
    }
    let (mut puddle, anchor) = art.sprite(Look::Scorch);
    puddle.color = Color::srgb(0.5, 0.75, 1.3);
    commands.spawn((
        crate::InRun,
        Fitted,
        shown,
        Action::Hollow,
        Pos {
            tile: end,
            height: FLOOR + 0.5,
        },
        Layer::Train,
        Nudge(-7.0),
        puddle,
        anchor,
    ));
}

/// The lamps swing across the car and a little along it.
pub fn swing_lamps(ride: Res<Ride>, mut lamps: Query<(&Hangs, &mut Pos)>) {
    for (hangs, mut pos) in &mut lamps {
        pos.tile = hangs.0 + Vec2::new(0.42, 0.14) * ride.sway;
    }
}
