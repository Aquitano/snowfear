//! The train itself: its cars, and the things standing in them.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look, Planned,
        creatures::FROZEN,
        models::{FLOOR, HANGING_LAMP},
    },
    feed::{FROZEN_GUEST, Unfinished},
    furnish::{BLUEPRINT, blocked_tiles, dressed, under_the_ice, walkable_near},
    ground::{Ground, within_reach},
    haunt::{Disguise, Haunt, Intruder},
    interact::Action,
    intro::{EngineLamp, Opening},
    iso::{Layer, Nudge, Pos, visible_if},
    journey::Motion,
    lamps::{Soft, Spotlight, ThroughWindows},
    loot::{Rich, RichKind, loot_look},
    own::Own,
    player::Player,
    ride::{Late, Ride},
    run::{BENCHES, Belonging, Job, Journey, Loot, Run, Socket},
    salvage::Panel,
    scenery::{PipeMouth, STOVE_PIPE},
    strangers::{Breed, new_stranger, spawn_stranger},
    traces::Embers,
    train::{
        CARS, CRATES, Compartment, Cost, DOOR_Y, FIXTURES, Kind, Place, TRAIN_WIDTH, WINDOWS,
        car_at, car_start, doorstep,
    },
    view::{Glow, Outlook},
};

/// When a part of the train is drawn.
#[derive(Component, Clone, Copy)]
pub struct Shown {
    pub car: usize,
    pub when: When,
}

impl Shown {
    pub fn new(car: usize, when: When) -> Self {
        Self { car, when }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum When {
    /// Whole blade and running lights on the title, damaged blade during play.
    Engine {
        on_title: bool,
    },
    /// Seen from outside, with lit windows once the car is in use.
    ClosedFromOutside {
        lit: bool,
    },
    /// The solid side pulls back at the platform.
    Hull {
        lit: bool,
        open: bool,
    },
    /// Unfolded, with their own lamps, while the platform is alongside.
    Boarding,
    /// The same without asking for the lamps.
    FromOutside,
    /// The player is inside the train.
    Inside,
    /// The same, as long as nobody has won the car.
    UnderIce,
    /// The car has been won, wherever the player is.
    InUse,
    /// Walls that would hide the car ahead.
    InsideThisCarOrBehind,
    Always,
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

/// Belongs to what somebody has put up in the train, and goes with it.
#[derive(Component)]
pub struct Fitted(Fit);

/// Something that stands in the train, with everything that decides how it looks.
#[derive(Clone, Copy, PartialEq)]
pub enum Fit {
    Thing {
        thing: Belonging,
        place: Place,
        /// A copy, and not the thing itself.
        fake: bool,
        is_frozen: bool,
        is_burning_wrong: bool,
    },
    Job {
        table: Belonging,
        job: Job,
        who: usize,
        /// Tiles along the bench, so that several lie beside each other.
        aside: f32,
    },
    Radiator {
        car: Compartment,
        paid: Cost,
    },
    UnderIce {
        kind: Kind,
        place: Place,
    },
    Crate {
        cell: IVec2,
        yields: &'static [Loot],
    },
    WetPrints {
        cell: IVec2,
    },
}

const LAMP_COLOR: Vec3 = Vec3::new(1.0, 0.7, 0.42);
const COLD_LAMP_COLOR: Vec3 = Vec3::new(0.66, 0.88, 1.0);

pub fn spawn_train(commands: &mut Commands, art: &Art) {
    for plough in [false, true] {
        commands.spawn((
            crate::InRun,
            Shown::new(0, When::Engine { on_title: plough }),
            Pos::new(0.0, 0.0, 0.0),
            Layer::Train,
            Nudge(-30.0),
            art.sprite(Look::Engine { plough }),
        ));
    }
    // Spill from the side lamp catches the crank and connecting rod.
    commands.spawn((
        crate::InRun,
        Shown::new(0, When::Engine { on_title: true }),
        Pos::new(4.6, -2.9, 20.),
        Layer::Train,
        Visibility::default(),
        Soft,
        Glow::new(LAMP_COLOR, 71., 1.35),
    ));
    let lamp = |radius, power, halo| {
        Glow::new(COLD_LAMP_COLOR, radius, power)
            .flickers(0.02)
            .halo(halo, 0.9, 0.0)
    };
    for x in [20., 44.] {
        commands.spawn((
            crate::InRun,
            Pos::new(x / 16., -14.75, 41.),
            Layer::Train,
            Visibility::default(),
            Soft,
            Spotlight {
                axis: Vec3::new((x - 32.) * 1.65, -126., -41.),
                radius: 26.,
            },
            EngineLamp {
                order: 0,
                power: 1.95,
            },
            lamp(285., 1.95, 23.),
        ));
    }
    commands.spawn((
        crate::InRun,
        Pos::new(3.9, -11.25, 39.0),
        Layer::Train,
        Visibility::default(),
        EngineLamp {
            order: 0,
            power: 1.5,
        },
        lamp(190.0, 1.5, 40.0),
    ));
    commands.spawn((
        crate::InRun,
        Pos::new(4.2, -4.2, 79.0),
        Layer::Train,
        Visibility::default(),
        Soft,
        EngineLamp {
            order: 1,
            power: 0.6,
        },
        lamp(70.0, 0.6, 20.0),
    ));

    for car in 0..CARS {
        spawn_car(commands, art, car);
        spawn_spills(commands, car);
        spawn_closed_car(commands, art, car);
        spawn_prize(commands, art, Compartment::of(car));
    }

    for fixture in FIXTURES {
        let mut entity = commands.spawn((
            crate::InRun,
            Shown::new(fixture.car, When::Inside),
            fixture.at,
            Layer::Train,
            // Whoever leans on the wall is in front of what hangs there.
            Nudge(if fixture.tiles.is_empty() { -0.8 } else { 0.0 }),
            art.sprite(fixture.look),
        ));
        if fixture.car > 0 {
            entity.insert(Rimes {
                look: fixture.look,
                car: fixture.car,
            });
        }
        if let Some(action) = fixture.action {
            entity.insert((Lever, action));
        }
    }
}

fn spawn_car(commands: &mut Commands, art: &Art, car: usize) {
    let start = car_start(car);
    // The marker points to the door even when somebody just walks through.
    commands.spawn((
        crate::InRun,
        Action::StepOut,
        Pos::new(TRAIN_WIDTH - 0.1, start + DOOR_Y, FLOOR),
    ));
    commands.spawn((
        crate::InRun,
        Action::Board,
        Pos::new(TRAIN_WIDTH + 0.3, start + DOOR_Y, FLOOR),
    ));
    commands.spawn((
        crate::InRun,
        Shown::new(car, When::Boarding),
        Pos::new(TRAIN_WIDTH, start + DOOR_Y, 0.),
        Layer::Train,
        Nudge(8.),
        art.sprite(Look::BoardingSteps(Compartment::of(car))),
    ));
    commands.spawn((
        crate::InRun,
        Shown::new(car, When::Boarding),
        Pos::new(TRAIN_WIDTH + 0.93, start + DOOR_Y, 0.),
        Visibility::default(),
        Soft,
        Glow::new(Compartment::of(car).step_light(), 75., 1.18)
            .lifted(18.)
            .halo(25., 0.41, 12.),
    ));
    for y in WINDOWS {
        commands.spawn((
            crate::InRun,
            Panel::default(),
            Action::Panelling,
            Shown::new(car, When::Inside),
            Pos::new(0.05, start + y, FLOOR),
            Layer::Train,
            Nudge(-14.0),
            art.sprite(Look::Panelling),
        ));
    }
    let origin = Pos::new(0.0, start, 0.0);
    let last = car + 1 == CARS;
    let rimes = |look: Look| Rimes { look, car };
    let mut part = |when: When, pos: Pos, layer: Layer, nudge: f32, look: Look| {
        commands
            .spawn((
                crate::InRun,
                Shown::new(car, when),
                pos,
                layer,
                Nudge(nudge),
                art.sprite(look),
            ))
            .id()
    };
    let shell = Look::CarShell(Compartment::of(car));
    let shell = (
        part(When::Inside, origin, Layer::Train, -25.0, shell),
        shell,
    );
    let lip = if last { Look::LastCarLip } else { Look::CarLip };
    let lip = (part(When::Inside, origin, Layer::TrainFront, 0.0, lip), lip);
    let mut iced = vec![shell, lip];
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
        let at = Pos::new(x, start, FLOOR);
        iced.push((part(wall, at, Layer::Train, -0.6, look), look));
    }
    if car > 0 {
        let gangway = Pos::new(0.0, start - 1.0, 0.0);
        let look = Look::Gangway;
        iced.push((part(When::Inside, gangway, Layer::Train, -20.0, look), look));
        for (entity, look) in iced {
            commands.entity(entity).insert(rimes(look));
        }
    }

    // One lamp to a car, so that everything in it has one clear shadow. Its color is that of the room.
    let color = LAMP_COLOR.lerp(Compartment::of(car).room().light, 0.55);
    let rest = Pos::new(2.0, start + 4.6, FLOOR);
    commands.spawn((
        crate::InRun,
        Shown::new(car, When::Inside),
        Hangs(rest.tile),
        rest,
        Layer::Train,
        Nudge(0.6),
        art.sprite(Look::HangingLamp),
        Glow::new(color, 170.0, 1.15)
            .flickers(0.03)
            .lifted(HANGING_LAMP)
            .in_train()
            .halo(16.0, 0.35, HANGING_LAMP),
    ));
    commands.spawn((
        crate::InRun,
        Shown::new(car, When::InUse),
        ThroughWindows,
        rest,
        Layer::Train,
        Visibility::default(),
        Glow::new(color, 230.0, 1.5)
            .flickers(0.03)
            .lifted(88.0)
            .in_train(),
    ));
}

/// What falls out of the lit windows onto the walls of a tunnel.
#[derive(Component)]
pub struct Spill(usize);

fn spawn_spills(commands: &mut Commands, car: usize) {
    for (x, y) in [(-1.3, 2.4), (-1.3, 6.6), (5.3, 4.6)] {
        commands.spawn((
            crate::InRun,
            Spill(car),
            Pos::new(x, car_start(car) + y, FLOOR + 22.0),
            Layer::Train,
            Visibility::default(),
            Soft,
            Glow::new(LAMP_COLOR, 118.0, 0.0).flickers(0.04),
        ));
    }
}

pub fn spill_light(run: Res<Run>, motion: Res<Motion>, mut spills: Query<(&Spill, &mut Glow)>) {
    for (Spill(car), mut glow) in &mut spills {
        glow.power = if run.is_lit(*car) {
            0.75 * motion.darkness
        } else {
            0.0
        };
    }
}

/// Something in a car behind the first one, that is covered with as much ice as there is in it.
#[derive(Component, Clone, Copy)]
pub struct Rimes {
    look: Look,
    car: usize,
}

impl Rimes {
    pub fn new(look: Look, car: usize) -> Self {
        Self { look, car }
    }

    pub fn look(&self) -> Look {
        self.look
    }

    /// From here on it is this under the ice.
    pub fn show(&mut self, look: Look) {
        self.look = look;
    }
}

/// How many steps of ice there are. More would not be seen.
pub const RIME: u8 = 3;

fn rime_in(run: &Run, car: usize) -> u8 {
    (run.ice[car] * f32::from(RIME)).ceil() as u8
}

/// The ice comes and goes in steps. Color and side of what it is on stay the same.
pub fn rime_over(
    art: Res<Art>,
    run: Res<Run>,
    mut things: Query<(&Rimes, &mut Sprite, &mut Anchor)>,
) {
    for (rimes, mut sprite, mut anchor) in &mut things {
        let (wanted, at) = art.rimed(rimes.look, rime_in(&run, rimes.car));
        if sprite.image == wanted.image {
            continue;
        }
        sprite.image = wanted.image;
        anchor.0 = at.0;
        if sprite.flip_x {
            anchor.0.x = -at.0.x;
        }
    }
}

/// What waits in the ice of a car, and the light that shows it from the doorway.
fn spawn_prize(commands: &mut Commands, art: &Art, car: Compartment) {
    let Some((loot, at)) = car.room().prize else {
        return;
    };
    let shown = Shown::new(car.car(), When::UnderIce);
    let tint = car.room().light;
    commands.spawn((
        crate::InRun,
        shown,
        at,
        Layer::Train,
        Nudge(0.4),
        art.sprite(loot_look(loot)),
        Glow::new(tint, 96.0, 1.5)
            .flickers(0.06)
            .lifted(16.0)
            .halo(22.0, 0.5, 10.0),
    ));
    // The rest of the car only just shows.
    commands.spawn((
        crate::InRun,
        shown,
        Pos::new(1.6, car_start(car.car()) + 4.4, FLOOR),
        Layer::Train,
        Visibility::default(),
        Soft,
        Glow::new(tint.lerp(COLD_LAMP_COLOR, 0.6), 190.0, 0.75)
            .flickers(0.03)
            .lifted(34.0),
    ));
    if car == Compartment::Foundry {
        let (sprite, anchor) = art.rimed(FROZEN, RIME);
        commands.spawn((
            crate::InRun,
            shown,
            Pos::at(FROZEN_GUEST, FLOOR),
            Layer::Train,
            sprite,
            anchor,
        ));
        commands.spawn((
            crate::InRun,
            shown,
            Pos::at(FROZEN_GUEST + Vec2::splat(0.3), FLOOR),
            Layer::Train,
            Nudge(0.2),
            art.sprite(Look::IceMound),
        ));
    }
}

/// What a car looks like while nobody is in it.
fn spawn_closed_car(commands: &mut Commands, art: &Art, car: usize) {
    let start = car_start(car);
    let origin = Pos::new(0.0, start, 0.0);
    let number = car as u8 + 1;
    for lit in [false, true] {
        for (open, look) in [
            (false, Look::ClosedCar { number, lit }),
            (
                true,
                Look::OpenCar {
                    number,
                    lit,
                    has_side: true,
                },
            ),
        ] {
            commands.spawn((
                crate::InRun,
                Shown::new(car, When::Hull { lit, open }),
                origin,
                Layer::TrainFront,
                Nudge(5.0),
                art.sprite(look),
            ));
        }
    }
    // The lamp over the door, and a marker lamp under the hull.
    let tint = Compartment::of(car).step_light();
    // Battery light on the sign. Small enough to leave the windows
    // dark, even when the last coal burns out in the middle of a storm.
    commands.spawn((
        crate::InRun,
        Shown::new(car, When::ClosedFromOutside { lit: false }),
        Pos::new(4.79, start + DOOR_Y, 0.),
        Layer::Train,
        Visibility::default(),
        Soft,
        Glow::new(tint.lerp(Vec3::ONE, 0.24), 38., 0.92)
            .lifted(75.)
            .halo(16., 0.18, 75.),
    ));
    for (y, radius, power, lift, halo_radius, colour) in [
        (DOOR_Y, 84.0, 0.7, 58.0, 26.0, tint),
        (2.65, 40.0, 0.6, 12.0, 12.0, COLD_LAMP_COLOR),
    ] {
        commands.spawn((
            crate::InRun,
            Shown::new(car, When::ClosedFromOutside { lit: true }),
            Pos::new(4.6, start + y, 0.0),
            Layer::Train,
            Visibility::default(),
            Soft,
            Glow::new(colour, radius, power)
                .flickers(0.03)
                .lifted(lift)
                .in_train()
                .halo(halo_radius, 0.55, lift),
        ));
    }
    if car == 0 {
        let lift = STOVE_PIPE.height;
        commands.spawn((
            crate::InRun,
            PipeMouth,
            Shown::new(car, When::ClosedFromOutside { lit: true }),
            Pos::new(STOVE_PIPE.tile.x, STOVE_PIPE.tile.y, 0.0),
            Layer::Train,
            Visibility::default(),
            Soft,
            Glow::new(Vec3::new(1.0, 0.42, 0.16), 60.0, 0.0)
                .flickers(0.12)
                .lifted(lift)
                .halo(18.0, 0.0, lift),
        ));
    }
}

pub fn show_parts(
    time: Res<Time>,
    run: Res<Run>,
    outlook: Res<Outlook>,
    own: Res<Own>,
    (eyes, gaze): (Res<crate::eyes::Eyes>, Res<crate::eyes::Gaze>),
    mut hull: Local<Option<[f32; CARS]>>,
    mut parts: Query<(&Shown, &mut Visibility, Option<&mut Sprite>)>,
) {
    let is_aboard = match *eyes {
        crate::eyes::Eyes::Above => own.player.aboard,
        crate::eyes::Eyes::Own => gaze.is_aboard(&own),
    };
    let inside = is_aboard && outlook.0.is_none();
    let car = car_at(own.tile.y);
    // Let the roof over the step dissolve first, then the neighbouring
    // carriages. The floor is there throughout, even on an immediate
    // about-turn. Never leave a ghost of the hull in the eye-level view.
    let at_door = run.is_docked()
        && *eyes == crate::eyes::Eyes::Above
        && outlook.0.is_none()
        && own
            .tile
            .distance_squared(crate::train::nearest_door(own.tile.y))
            < 2.5 * 2.5;
    let goal: f32 = if inside { 0. } else { 1. };
    let hull = hull.get_or_insert([goal; CARS]);
    for (i, share) in hull.iter_mut().enumerate() {
        let duration = 0.16 + 0.06 * car.abs_diff(i) as f32;
        let step = if at_door {
            time.delta_secs() / duration
        } else {
            1.
        };
        *share += (goal - *share).clamp(-step, step);
    }
    for (shown, mut visibility, sprite) in &mut parts {
        let is_won = shown.car < run.cars_open;
        let share = hull[shown.car];
        let see_in = share < 1.;
        let visible = match shown.when {
            When::Engine { on_title } => on_title == matches!(run.journey, Journey::Rolling),
            When::Hull { lit, open } => {
                let active = share > 0. && lit == run.is_lit(shown.car) && open == run.is_docked();
                if active && let Some(mut sprite) = sprite {
                    let alpha = share * share * (3. - 2. * share);
                    if sprite.color.alpha() != alpha {
                        sprite.color.set_alpha(alpha);
                    }
                }
                active
            }
            When::Boarding => run.is_docked(),
            When::ClosedFromOutside { lit } => !inside && lit == run.is_lit(shown.car),
            When::FromOutside => !inside,
            When::Inside => see_in,
            When::UnderIce => see_in && !is_won,
            When::InUse => is_won,
            When::InsideThisCarOrBehind => see_in && car >= shown.car,
            When::Always => true,
        };
        visibility.set_if_neq(visible_if(visible));
    }
}

/// Everything that stands in the train now.
fn all_that_fits(run: &Run) -> Vec<Fit> {
    let mut all = Vec::new();
    for thing in &run.belongings {
        let mut stand = |place: Place, fake: bool| {
            all.push(Fit::Thing {
                thing: *thing,
                place,
                fake,
                is_frozen: run.is_frozen(thing.id),
                is_burning_wrong: run.is_burning_wrong(thing.id),
            });
        };
        let disguise = run.copy_of(thing.id);
        if disguise != Some(Disguise::Swap) && !thing.is_lifted {
            stand(thing.place, false);
        }
        match disguise {
            None => {}
            Some(Disguise::Double(place)) => stand(place, true),
            Some(Disguise::Swap) => stand(
                Place {
                    turned: !thing.place.turned,
                    ..thing.place
                },
                true,
            ),
        }
    }
    for bench in BENCHES {
        let mut tables = run.belongings.iter();
        let table = tables.find(|it| it.kind == bench && it.is_built() && !it.is_lifted);
        let Some(table) = table.copied() else {
            continue;
        };
        let job_of = |who| run.person(who).and_then(|it| it.job(bench));
        let jobs: Vec<_> = (run.taken().filter_map(|who| Some((who, job_of(who)?)))).collect();
        for (index, &(who, job)) in jobs.iter().enumerate() {
            let aside = (index as f32 - (jobs.len() - 1) as f32 / 2.0) * BESIDE;
            all.push(Fit::Job {
                table,
                job,
                who,
                aside,
            });
        }
    }
    if let Some(car) = run.next_car() {
        let paid = run.radiator_paid;
        all.push(Fit::Radiator { car, paid });
    }
    all.extend(under_the_ice(run).map(|(kind, place)| Fit::UnderIce { kind, place }));
    let crates = CRATES.iter().filter(|(cell, _)| run.crates.contains(cell));
    all.extend(crates.map(|&(cell, yields)| Fit::Crate { cell, yields }));
    if let Some(Haunt::Wall { cell }) = run.haunt() {
        all.push(Fit::WetPrints { cell });
    }
    all
}

/// Puts into the train what has changed, and leaves the rest as it is. Every piece that lands in a machine
/// changes it, and drawing all of them again takes longer than a frame.
pub fn arrange_belongings(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut ground: ResMut<Ground>,
    fitted: Query<(Entity, &Fitted)>,
    mut players: Query<(&mut Player, &mut Pos)>,
    mut arranged: Local<Vec<Fit>>,
    mut was_loose: Local<bool>,
) {
    let loose = match run.intruder {
        Some(Intruder::Loose { from, .. }) => Some(from),
        _ => None,
    };
    if let Some(from) = loose.filter(|_| !*was_loose) {
        // The longer the round goes on, the larger it has grown in there.
        let breed = if run.trips > 5 {
            Breed::Brute
        } else {
            Breed::Walker
        };
        let tile = from.as_vec2() + 0.5;
        spawn_stranger(&mut commands, &art, tile, FLOOR, new_stranger(breed, true));
    }
    *was_loose = loose.is_some();

    let wanted = all_that_fits(&run);
    if *arranged == wanted && !fitted.is_empty() {
        return;
    }
    // Where they go depends on everything else that stands there.
    let stays = |fit: &Fit| wanted.contains(fit) && !matches!(fit, Fit::WetPrints { .. });
    let mut there = Vec::new();
    for (entity, Fitted(fit)) in &fitted {
        if stays(fit) {
            there.push(*fit);
        } else {
            commands.entity(entity).despawn();
        }
    }
    // Putting furniture back can also close the only way out of a corner.
    let blocked = blocked_tiles(&run);
    let added = !blocked.is_subset(&ground.aboard_blocked);
    ground.aboard_blocked = blocked;
    if added {
        let open = within_reach(doorstep(0), |cell| ground.is_open(cell, true));
        for (mut player, mut pos) in &mut players {
            let aboard = player.aboard;
            let at = match &mut player.leap {
                Some(leap) if leap.aboard => &mut leap.to,
                None if aboard => &mut pos.tile,
                _ => continue,
            };
            if Ground::body_cells(*at)
                .into_iter()
                .any(|cell| !open.contains(&cell))
            {
                *at = walkable_near(&run, *at).as_vec2() + 0.5;
            }
        }
    }
    for fit in wanted.iter().filter(|fit| !there.contains(fit)) {
        put_up(&mut commands, &art, &run, &ground, *fit);
    }
    *arranged = wanted;
}

fn put_up(commands: &mut Commands, art: &Art, run: &Run, ground: &Ground, fit: Fit) {
    match fit {
        Fit::Thing {
            thing, place, fake, ..
        } => stand(commands, art, run, &thing, place, fake, fit),
        Fit::Job {
            table,
            job,
            who,
            aside,
        } => lay_on_the_bench(commands, art, run, &table, (job, who, aside), fit),
        Fit::Radiator { car, .. } => fill_the_radiator(commands, art, run, car, fit),
        Fit::UnderIce { kind, place } => {
            let car = place.car(kind);
            commands.spawn((
                crate::InRun,
                Fitted(fit),
                Shown::new(car, When::Inside),
                Action::UnderIce,
                place.pos(kind),
                Layer::Train,
                Nudge(leans(kind, place)),
                art.sprite(kind.make().look),
                Rimes {
                    look: kind.make().look,
                    car,
                },
            ));
        }
        Fit::Crate { cell, yields } => {
            let car = car_at(cell.y as f32 + 0.5);
            commands.spawn((
                crate::InRun,
                Fitted(fit),
                Shown::new(car, When::Inside),
                Rich {
                    kind: RichKind::Crate,
                    left: 1.0,
                    taken: 0.0,
                    yields: yields.to_vec(),
                    cell: Some(cell),
                },
                Pos::at(cell.as_vec2() + 0.5, FLOOR),
                Layer::Train,
                art.sprite(Look::CoalCrate),
                Rimes {
                    look: Look::CoalCrate,
                    car,
                },
            ));
        }
        Fit::WetPrints { cell } => leave_wet_prints(commands, art, ground, cell, fit),
    }
}

/// Its ribs come out of the ice and glow from the floor up, one piece after the other.
fn fill_the_radiator(commands: &mut Commands, art: &Art, run: &Run, car: Compartment, fit: Fit) {
    let share = share_paid(run, Socket::Radiator);
    if share == 0.0 {
        return;
    }
    let (done, anchor) = art.lower_part(Look::HotRadiator, share);
    commands.spawn((
        crate::InRun,
        Fitted(fit),
        Shown::new(car.car(), When::Inside),
        Unfinished(Socket::Radiator),
        car.radiator(),
        Layer::Train,
        Nudge(-0.5),
        done,
        anchor,
        Soft,
        Glow::new(
            Vec3::new(1.0, 0.45, 0.18),
            70.0 + 50.0 * share,
            0.3 + 1.1 * share,
        )
        .flickers(0.12)
        .lifted(10.0),
    ));
}

/// Tiles between two things that are being made on the same bench.
const BESIDE: f32 = 0.45;

/// What is being made lies on its bench, as far as it is done.
fn lay_on_the_bench(
    commands: &mut Commands,
    art: &Art,
    run: &Run,
    table: &Belonging,
    (job, who, aside): (Job, usize, f32),
    fit: Fit,
) {
    let bench = table.kind;
    let planned = match (job.recipe.gun(), job.recipe.part()) {
        (Some(gun), _) => Planned::Gun(gun),
        (_, Some(part)) => Planned::Fitting(part),
        _ => Planned::Part,
    };
    let look = planned.look();
    let on_it = table.place.pos(bench);
    let along = if table.place.turned { Vec2::X } else { Vec2::Y };
    let pos = Pos::at(on_it.tile + along * aside, FLOOR + 23.0);
    let shown = Shown::new(table.car(), When::Inside);
    let share = share_paid(run, Socket::Job(who, job.recipe));
    let (mut drawn, anchor) = art.sprite(Look::Plan(planned));
    drawn.color = BLUEPRINT;
    commands.spawn((
        crate::InRun,
        Fitted(fit),
        shown,
        pos,
        Layer::Train,
        Nudge(1.0),
        drawn,
        anchor,
    ));
    let part = Unfinished(Socket::Job(who, job.recipe));
    if share > 0.0 {
        let (done, anchor) = art.lower_part(look, share);
        commands.spawn((
            crate::InRun,
            Fitted(fit),
            shown,
            part,
            pos,
            Layer::Train,
            Nudge(1.3),
            done,
            anchor,
        ));
    }
}

/// How much of something unfinished is there, 0 to 1.
fn share_paid(run: &Run, socket: Socket) -> f32 {
    run.project(socket).map_or(1.0, |(cost, paid)| {
        (paid.wood + paid.scrap) as f32 / (cost.wood + cost.scrap).max(1) as f32
    })
}

/// Added to the draw order of a thing.
pub fn leans(kind: Kind, place: Place) -> f32 {
    match kind {
        _ if kind.make().on_the_wall => 0.4,
        // So that whoever stands beside it is not drawn behind it.
        _ if kind.make().size.element_product() == 2 && kind != Kind::Stove => -0.6,
        _ if place.cells(kind).len() > 2 => -0.3,
        _ => 0.0,
    }
}

fn stand(
    commands: &mut Commands,
    art: &Art,
    run: &Run,
    thing: &Belonging,
    place: Place,
    fake: bool,
    fit: Fit,
) {
    let kind = thing.kind;
    let pos = place.pos(kind);
    let shown = Shown::new(place.car(kind), When::Inside);
    let nudge = leans(kind, place);
    if !thing.is_built() {
        let plan = Look::Plan(Planned::Thing(kind));
        let (mut sprite, anchor) = dressed(art, plan, place.turned);
        sprite.color = BLUEPRINT;
        let share = share_paid(run, Socket::Thing(thing.id));
        let common = || (crate::InRun, Fitted(fit), shown, pos, Layer::Train);
        if share > 0.0 {
            let (mut done, mut anchor) = art.lower_part(kind.make().look, share);
            if place.turned {
                done.flip_x = true;
                anchor.0.x = -anchor.0.x;
            }
            let part = Unfinished(Socket::Thing(thing.id));
            commands.spawn((common(), part, Nudge(nudge + 0.4), done, anchor));
        }
        let id = thing.id;
        // One can move it, but not use it.
        commands.spawn((
            common(),
            Nudge(nudge),
            Item { id, kind, fake },
            Action::Plan,
            sprite,
            anchor,
        ));
        return;
    }
    let (mut sprite, anchor) = dressed(art, kind.make().look, place.turned);
    let is_frozen = run.is_frozen(thing.id);
    if is_frozen {
        sprite.color = Color::srgb(0.66, 0.95, 1.5);
    }
    // What has taken a blow shows it.
    if thing.cracks > 0 {
        sprite.color = Color::srgb(0.72, 0.6, 0.56);
    }
    let mut entity = commands.spawn((
        crate::InRun,
        Fitted(fit),
        shown,
        Item {
            id: thing.id,
            kind,
            fake,
        },
        // Nobody can tell from the key that it is a copy.
        kind.action(),
        pos,
        Layer::Train,
        Nudge(nudge),
        sprite,
        anchor,
    ));
    if fake {
        entity.insert(Late);
    }
    if shown.car > 0 {
        entity.insert(Rimes {
            look: kind.make().look,
            car: shown.car,
        });
    }
    if let Kind::Appliance(land) = kind {
        entity.insert((
            Soft,
            crate::expedition::workshop::Pilot(land),
            Glow::new(crate::stops::districts::colour(land), 92., 0.)
                .lifted(18.)
                .in_train(),
        ));
    }
    if kind == Kind::Lantern {
        entity.insert(
            Glow::new(LAMP_COLOR, 110.0, 0.55)
                .flickers(if fake { 0.0 } else { 0.15 })
                .lifted(6.0)
                .in_train(),
        );
    }
    if kind == Kind::Watchdog {
        entity.insert((
            Soft,
            Glow::new(Vec3::new(0.4, 0.9, 1.0), 46.0, 0.6)
                .flickers(0.1)
                .lifted(20.0),
        ));
    }
    if is_frozen {
        commands.spawn((
            crate::InRun,
            Fitted(fit),
            shown,
            pos,
            Layer::Train,
            Visibility::default(),
            Soft,
            Glow::new(Vec3::new(0.3, 0.7, 1.0), 70.0, 0.7)
                .flickers(0.05)
                .lifted(8.0),
        ));
    }
    if kind == Kind::Forge {
        commands.spawn((
            crate::InRun,
            Fitted(fit),
            shown,
            ForgeFire(shown.car),
            Pos {
                tile: pos.tile + Vec2::X * 1.3,
                ..pos
            },
            Layer::Train,
            Visibility::default(),
            Glow::new(Vec3::new(1.0, 0.42, 0.16), 170.0, 0.0)
                .flickers(0.16)
                .lifted(16.0)
                .halo(40.0, 0.2, 16.0),
        ));
    }
    if kind == Kind::Stove {
        // The fire shines from the stove door, so that the stove does not stand in its light.
        let door = place.faces() * 0.6;
        let is_wrong = run.is_burning_wrong(thing.id);
        commands.spawn((
            crate::InRun,
            Fitted(fit),
            shown,
            Pos {
                tile: pos.tile + door,
                ..pos
            },
            Layer::Train,
            Visibility::default(),
            Embers,
            Glow::new(
                if is_wrong {
                    Vec3::new(0.35, 1.0, 0.55)
                } else {
                    Vec3::new(1.0, 0.42, 0.16)
                },
                150.0,
                0.85,
            )
            .flickers(if is_wrong { 0.7 } else { 0.2 })
            .lifted(13.0)
            .halo(34.0, if is_wrong { 0.5 } else { 0.22 }, 13.0),
        ));
    }
}

/// The light of the forge. It burns as long as its car is warm.
#[derive(Component)]
pub struct ForgeFire(usize);

/// From the side door to the place where they stop, and a puddle there.
fn leave_wet_prints(commands: &mut Commands, art: &Art, ground: &Ground, cell: IVec2, fit: Fit) {
    let end = cell.as_vec2() + 0.5;
    let shown = Shown::new(car_at(end.y), When::Inside);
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
                Fitted(fit),
                Shown {
                    car: car_at(tile.y),
                    ..shown
                },
                Pos::at(tile, FLOOR + 0.5),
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
        Fitted(fit),
        shown,
        Action::Hollow,
        Pos::at(end, FLOOR + 0.5),
        Layer::Train,
        Nudge(-7.0),
        puddle,
        anchor,
    ));
}

/// Part of the train that shows how somebody has set it.
#[derive(Component)]
pub struct Lever;

/// Wheels and switches look the way they are set.
pub fn set_levers(
    art: Res<Art>,
    run: Res<Run>,
    mut levers: Query<(&Action, &mut Sprite, &mut Anchor, Option<&mut Rimes>), With<Lever>>,
) {
    for (action, mut sprite, mut anchor, rimes) in &mut levers {
        let look = match *action {
            Action::Regulator => Look::Regulator(run.fire.notch),
            Action::Switch(car) => Look::CarSwitch(Compartment::of(car), run.heat(car)),
            Action::Radiator(car) => {
                if let Some(mut rimes) = rimes {
                    rimes.look = match run.is_fed(car) {
                        true => Look::HotRadiator,
                        false => Look::Radiator,
                    };
                }
                continue;
            }
            _ => continue,
        };
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
    }
}

/// The lamps swing across the car and a little along it.
pub fn swing_lamps(ride: Res<Ride>, mut lamps: Query<(&Hangs, &mut Pos)>) {
    for (hangs, mut pos) in &mut lamps {
        pos.tile = hangs.0 + Vec2::new(0.42, 0.14) * ride.sway;
    }
}

/// The light of the fire follows how hot it is.
pub fn glow_with_the_fire(
    time: Res<Time>,
    run: Res<Run>,
    opening: Res<Opening>,
    mut fires: Query<(&mut Glow, &mut Visibility), With<Embers>>,
    mut forges: Query<(&ForgeFire, &mut Glow), Without<Embers>>,
) {
    let eases = (6.0 * time.delta_secs()).min(1.0);
    for (ForgeFire(car), mut glow) in &mut forges {
        let aim = if run.is_heated(*car) { 1.3 } else { 0.0 };
        let power = glow.power + (aim - glow.power) * eases;
        glow.power = power;
        if let Some(halo) = &mut glow.halo {
            halo.power = power * 0.18;
        }
    }
    // A last bit of it is left under the ash, and breathes until the first coal is in.
    let is_calling = run.awaits_first_coal() && !run.is_burning() && !opening.is_on();
    let breath = 0.5 + 0.5 * (time.elapsed_secs() * 3.5).sin();
    let share = run.fire.glow();
    let is_white = share > 0.85;
    let is_wrong = matches!(run.haunt(), Some(Haunt::Fire { .. }));
    for (mut glow, mut visibility) in &mut fires {
        let aim = if run.is_burning() {
            0.3 + 1.0 * share + 0.5 * run.fire.pressure
        } else if is_calling {
            0.8 + 0.7 * breath
        } else {
            0.0
        };
        glow.power += (aim - glow.power) * eases;
        glow.radius = 100.0 + 90.0 * share;
        if !is_wrong {
            glow.color = if is_white {
                Vec3::new(1.0, 0.74, 0.46)
            } else {
                Vec3::new(1.0, 0.42, 0.16)
            };
        }
        if let Some(halo) = &mut glow.halo {
            halo.power = aim * if is_white { 0.7 } else { 0.3 };
        }
        // Without a fire there are no sparks either.
        visibility.set_if_neq(visible_if(run.is_burning() || is_calling));
    }
}
