//! What makes the train itself better. Each of them has a place on the train that takes wood and scrap
//! piece by piece, and when it is full one sees it on the whole train.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look, Planned, RAIL_HEIGHT, TO_RAIL,
        models::FLOOR,
        upgrades::{AROUND, BENDS, TITLE_TURNS, TURNS},
    },
    dread::Face,
    effects::{Effects, flash, spray},
    feed::Unfinished,
    haunt::Disguise,
    interact::Action,
    iso::{Layer, Nudge, Pos, visible_if},
    journey::Motion,
    loot::Trembles,
    room::{Rimes, Shown, When, leans},
    run::{Belonging, Journey, Run, Socket},
    sound::{Cue, CueAt},
    train::{CARS, Cost, Kind, Place, WINDOWS, car_at, car_start},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Upgrade {
    Wheels,
    /// Bars first, then plates.
    Armour,
    Shelves,
}

/// How often each of them can be built.
pub const LEVELS: u8 = 2;

/// What full steam gets faster with each level. The normal notch stays as it is, or the other train would
/// never catch up any more.
const FASTER: f32 = 0.3;
/// Knocks until the glass of a window breaks, and with bars in front of it.
const KNOCKS: u32 = 4;
const KNOCKS_ON_BARS: u32 = 7;
/// Blows that break a machine, and the seconds of fire that one takes out of the stove. Behind plates it
/// is more of the ones and fewer of the others.
const BREAKS_AFTER: [u8; 2] = [3, 5];
const FIRE_LOST: [f32; 2] = [9.0, 5.0];

impl Upgrade {
    pub const ALL: [Self; 3] = [Self::Wheels, Self::Armour, Self::Shelves];

    /// What this level takes.
    fn price(self, level: u8) -> Option<Cost> {
        let (wood, scrap) = match (self, level) {
            (Self::Wheels, 1) => (6, 14),
            (Self::Wheels, 2) => (8, 24),
            (Self::Armour, 1) => (6, 8),
            (Self::Armour, 2) => (4, 16),
            (Self::Shelves, 1) => (8, 2),
            (Self::Shelves, 2) => (12, 4),
            _ => return None,
        };
        Some(Cost { wood, scrap })
    }

    pub fn name(self, level: u8) -> &'static str {
        match (self, level) {
            (Self::Wheels, _) => "wheels",
            (Self::Armour, 1) => "bars",
            (Self::Armour, _) => "plates",
            (Self::Shelves, _) => "shelves",
        }
    }

    /// Where the pieces for this level go: to the wheels on the near side of the engine, or to a window
    /// that no machine hides. The second shelves hang in the second car, as soon as it is won.
    pub fn place(self, level: u8) -> Pos {
        match (self, level) {
            // On the near rail.
            (Self::Wheels, _) => Pos::new(2.0 + TO_RAIL / 16.0, -2.81, RAIL_HEIGHT),
            (Self::Armour, _) => Pos::new(0.0, WINDOWS[2], FLOOR),
            (Self::Shelves, 1) => Pos::new(0.0, WINDOWS[3], FLOOR),
            (Self::Shelves, _) => Pos::new(0.0, car_start(1) + WINDOWS[1], FLOOR),
        }
    }

    /// The wheels stand on the rail under the engine, but only somebody outside gets to them.
    pub fn is_outside(self) -> bool {
        self == Self::Wheels
    }

    /// How high over that place the pieces land.
    pub fn takes_at(self) -> f32 {
        match self {
            Self::Wheels => 10.0,
            Self::Armour => 32.0,
            Self::Shelves => 23.0,
        }
    }
}

impl Run {
    pub fn level_of(&self, upgrade: Upgrade) -> u8 {
        self.upgrade_level[upgrade as usize]
    }

    /// What its place takes now, if there is something left to build.
    pub fn next_level(&self, upgrade: Upgrade) -> Option<Socket> {
        let level = self.level_of(upgrade) + 1;
        let is_there = level <= LEVELS && (upgrade.place(level).tile.y < car_start(self.cars_open));
        is_there.then_some(Socket::Upgrade(upgrade, level))
    }

    /// What this level costs and what is in it, as long as it is the next one.
    pub fn upgrade_project(&self, upgrade: Upgrade, level: u8) -> Option<(Cost, Cost)> {
        let is_next = level == self.level_of(upgrade) + 1;
        let price = upgrade.price(level).filter(|_| is_next)?;
        Some((price, self.upgrade_paid[upgrade as usize]))
    }

    /// The last piece is in. Says whether that made anything better.
    pub fn win_upgrade(&mut self, upgrade: Upgrade, level: u8) -> bool {
        let is_next = level <= LEVELS && level == self.level_of(upgrade) + 1;
        if is_next {
            self.upgrade_level[upgrade as usize] = level;
            self.upgrade_paid[upgrade as usize] = Cost::default();
        }
        is_next
    }

    /// What the wheels add to full steam.
    pub fn faster(&self) -> f32 {
        FASTER * f32::from(self.level_of(Upgrade::Wheels))
    }

    /// Only while the train stands, and nothing runs beside it.
    pub fn can_reach_the_wheels(&self) -> bool {
        self.is_docked() && self.rival.phase.is_none()
    }

    pub fn has_bars(&self) -> bool {
        self.level_of(Upgrade::Armour) > 0
    }

    pub fn has_plates(&self) -> bool {
        self.level_of(Upgrade::Armour) > 1
    }

    /// Knocks that a window holds.
    pub fn knocks_until_it_breaks(&self) -> u32 {
        if self.has_bars() {
            KNOCKS_ON_BARS
        } else {
            KNOCKS
        }
    }

    pub fn blows_until_it_breaks(&self) -> u8 {
        BREAKS_AFTER[usize::from(self.has_plates())]
    }

    /// Seconds of fire that a blow tears out of the stove.
    pub fn fire_lost_to_a_blow(&self) -> f32 {
        FIRE_LOST[usize::from(self.has_plates())]
    }

    /// Whether boards hang under the windows of this car.
    pub fn has_shelves(&self, car: usize) -> bool {
        let level = self.level_of(Upgrade::Shelves);
        level > 0 && (car == 0 || level > 1 && car < self.cars_open)
    }
}

/// Something that hangs on the train because somebody has built it. What takes its number later takes
/// its place.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mounted {
    upgrade: Upgrade,
    number: usize,
}

/// One of these on its way.
#[derive(Clone, Copy)]
pub struct Mounts {
    mounted: Mounted,
    look: Look,
    at: Pos,
    layer: Layer,
    nudge: f32,
    shown: Shown,
}

/// The drawing of what comes next, and of which level, which takes the pieces.
#[derive(Component)]
pub struct Site(Upgrade, u8);

/// What is there of it already, by its pieces.
#[derive(Component)]
pub struct Filled(Upgrade, u32);

#[derive(Component, Default)]
pub struct Wheels {
    /// 1 to 0, while they turn for the first time.
    tries: f32,
}

#[derive(Component)]
pub struct Bars;

/// Seconds between two pieces that find their place after the bang.
const ONE_AFTER_THE_OTHER: f32 = 0.11;
/// Seconds after it until the next drawing shows.
const NEXT_AFTER: f32 = 4.0;

/// Everything that hangs on the train at these levels, in the order in which it comes.
fn mounted(levels: [u8; 3], cars_open: usize) -> Vec<Mounts> {
    let [wheels, armour, shelves] = levels;
    let mut all = vec![Mounts {
        mounted: Mounted {
            upgrade: Upgrade::Wheels,
            number: 0,
        },
        look: Look::Wheels {
            level: wheels,
            turn: 0,
        },
        at: Upgrade::Wheels.place(1),
        layer: Layer::Train,
        nudge: 0.0,
        shown: Shown::new(0, When::Always),
    }];
    // The first and the second row of numbers of a kind.
    let windows = |car: usize| WINDOWS.map(|y| Pos::new(0.0, car_start(car) + y, FLOOR));
    let mut add = |upgrade, row: usize, look: Look, nudge: f32, car: usize| {
        for (window, at) in windows(car).into_iter().enumerate() {
            all.push(Mounts {
                mounted: Mounted {
                    upgrade,
                    number: (row * CARS + car) * WINDOWS.len() + window,
                },
                look,
                at,
                layer: Layer::Train,
                nudge,
                shown: Shown::new(car, When::Inside),
            });
        }
    };
    for car in 0..CARS {
        if armour > 0 {
            add(Upgrade::Armour, 0, Look::Bars(0), -14.6, car);
        }
        if armour > 1 {
            add(Upgrade::Armour, 1, Look::Plates, -13.6, car);
        }
        if shelves > 0 && car == 0 || shelves > 1 && car < cars_open {
            add(Upgrade::Shelves, 0, Look::Shelf, -0.9, car);
        }
    }
    for (row, look) in [Look::HullBars, Look::HullPlates].into_iter().enumerate() {
        if armour <= row as u8 {
            continue;
        }
        all.extend((0..CARS).map(|car| Mounts {
            mounted: Mounted {
                upgrade: Upgrade::Armour,
                number: 100 * (row + 1) + car,
            },
            look,
            at: Pos::new(0.0, car_start(car), 0.0),
            layer: Layer::TrainFront,
            nudge: 5.2 - 0.1 * row as f32,
            shown: Shown::new(car, When::FromOutside),
        }));
    }
    all
}

/// Hangs onto the train what has been built, one piece after the other, and draws what comes next.
pub fn mount(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    there: Query<(Entity, &Mounted)>,
    sites: Query<(Entity, &Site)>,
    filled: Query<(Entity, &Filled)>,
    mut known: Local<Option<([u8; 3], usize)>>,
    mut coming: Local<Vec<(f32, Mounts)>>,
    mut waits: Local<[f32; Upgrade::ALL.len()]>,
) {
    let now = (run.upgrade_level, run.cars_open);
    // The world has been built anew.
    let is_new = there.is_empty();
    if is_new || *known != Some(now) {
        let before = known.replace(now).filter(|_| !is_new);
        let old = before.map_or(Vec::new(), |(levels, cars)| mounted(levels, cars));
        let is_old = |new: &Mounts| {
            let mut old = old.iter();
            old.any(|it| (it.mounted, it.look) == (new.mounted, new.look))
        };
        if is_new {
            coming.clear();
        }
        let more = mounted(now.0, now.1).into_iter().filter(|it| !is_old(it));
        coming.extend(more.enumerate().map(|(index, it)| {
            let along = if it.mounted.number >= 100 {
                it.shown.car * WINDOWS.len()
            } else {
                index
            };
            let wait = if is_new { 0.0 } else { ONE_AFTER_THE_OTHER };
            (wait * along as f32, it)
        }));
    }
    let dt = time.delta_secs();
    coming.retain_mut(|(left, it)| {
        *left -= dt;
        if *left > 0.0 {
            return true;
        }
        for (old, _) in there.iter().filter(|(_, old)| **old == it.mounted) {
            commands.entity(old).despawn();
        }
        let mut entity = commands.spawn((
            crate::InRun,
            it.mounted,
            it.at,
            it.layer,
            Nudge(it.nudge),
            art.sprite(it.look),
        ));
        match it.look {
            Look::Wheels { .. } => {
                entity.insert(Wheels {
                    tries: if is_new { 0.0 } else { 1.0 },
                });
            }
            Look::Bars(_) => {
                entity.insert((it.shown, Bars, Rimes::new(it.look, it.shown.car)));
            }
            Look::Plates | Look::Shelf => {
                entity.insert((it.shown, Rimes::new(it.look, it.shown.car)));
            }
            _ => {
                entity.insert(it.shown);
            }
        }
        if is_new || it.shown.when == When::FromOutside {
            return false;
        }
        entity.insert(Trembles(0.34));
        let (cue, color) = match it.look {
            Look::Shelf => (Cue::HitsWood, Color::srgb_u8(196, 146, 97)),
            _ => (Cue::HitsIron, Color::srgb(1.7, 1.2, 0.6)),
        };
        cues.write(cue.at(it.at.tile));
        effects.jolt(2.2);
        let at = Pos::at(
            it.at.tile + Vec2::X * 0.2,
            it.at.height + it.mounted.upgrade.takes_at(),
        );
        spray(&mut commands, &art, at, Layer::Train, color, 9);
        flash(&mut commands, at, Vec3::new(1.0, 0.8, 0.5), 90.0, 1.4, 0.18);
        false
    });
    if is_new {
        *waits = [0.0; Upgrade::ALL.len()];
    }
    for (upgrade, wait) in Upgrade::ALL.into_iter().zip(&mut *waits) {
        let next = match run.next_level(upgrade) {
            Some(Socket::Upgrade(_, level)) => Some(level),
            _ => None,
        };
        let old = sites.iter().filter(|(_, site)| site.0 == upgrade);
        if old.clone().any(|(_, site)| Some(site.1) == next) {
            continue;
        }
        if old.clone().next().is_some() {
            *wait = NEXT_AFTER;
        }
        old.for_each(|(entity, _)| commands.entity(entity).despawn());
        for (entity, _) in filled.iter().filter(|(_, it)| it.0 == upgrade) {
            commands.entity(entity).despawn();
        }
        *wait -= dt;
        let Some(level) = next.filter(|_| *wait <= 0.0) else {
            continue;
        };
        let (mut drawn, anchor) = art.sprite(Look::Plan(Planned::Upgrade(upgrade, level)));
        drawn.color = WAITS;
        commands
            .spawn((
                crate::InRun,
                Site(upgrade, level),
                Action::Upgrade(upgrade),
                upgrade.place(level),
                Layer::Train,
                Nudge(LIES_AT[upgrade as usize]),
                drawn,
                anchor,
            ))
            .insert_if(seen_from_inside(upgrade, level), || {
                upgrade != Upgrade::Wheels
            });
    }
}

/// The drawings on the train are always there, so they shine less than one that somebody has just made.
const WAITS: Color = Color::srgb(0.17, 0.52, 1.7);

/// Where the drawings lie in the order of things: over what they get better, and behind who stands there.
const LIES_AT: [f32; 3] = [0.3, -13.4, -0.8];

fn seen_from_inside(upgrade: Upgrade, level: u8) -> Shown {
    Shown::new(car_at(upgrade.place(level).tile.y), When::Inside)
}

/// The lowest part of these pictures is empty or just a corner, so nobody would see the first pieces.
const CORNER: f32 = 0.24;

/// What has been put in grows over the drawing from below.
pub fn fill(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    sites: Query<&Site>,
    mut filled: Query<(&mut Filled, &mut Sprite, &mut Anchor)>,
) {
    for &Site(upgrade, level) in &sites {
        // With the last piece in, it only waits for the bang.
        let Some((cost, paid)) = run.upgrade_project(upgrade, level) else {
            continue;
        };
        let pieces = paid.wood + paid.scrap;
        let known = filled.iter_mut().find(|(it, ..)| it.0 == upgrade);
        if pieces == 0 || known.as_ref().is_some_and(|(it, ..)| it.1 == pieces) {
            continue;
        }
        let paid = pieces as f32 / (cost.wood + cost.scrap) as f32;
        let share = CORNER + (1.0 - CORNER) * paid;
        let (part, part_anchor) = art.lower_part(Planned::Upgrade(upgrade, level).look(), share);
        if let Some((mut it, mut sprite, mut anchor)) = known {
            it.1 = pieces;
            (sprite.rect, sprite.custom_size) = (part.rect, part.custom_size);
            *anchor = part_anchor;
            continue;
        }
        commands
            .spawn((
                crate::InRun,
                Filled(upgrade, pieces),
                Unfinished(Socket::Upgrade(upgrade, level)),
                upgrade.place(level),
                Layer::Train,
                Nudge(LIES_AT[upgrade as usize] + 0.1),
                part,
                part_anchor,
            ))
            .insert_if(seen_from_inside(upgrade, level), || {
                upgrade != Upgrade::Wheels
            });
    }
}

/// Turns of the new wheels before the train has moved.
const TRIAL_TURNS: f32 = 4.0;
const TRIAL_SECONDS: f32 = 1.8;

/// The driving wheels go round with the way. What is only drawn there shows as long as somebody can reach
/// it.
pub fn turn_the_wheels(
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    motion: Res<Motion>,
    mut wheels: Query<(&mut Wheels, &mut Sprite, &mut Anchor)>,
    mut drawn: Query<(&mut Visibility, Option<&Site>, Option<&Filled>), Without<Shown>>,
) {
    for (mut wheels, mut sprite, mut anchor) in &mut wheels {
        if wheels.tries > 0.0 {
            wheels.tries = (wheels.tries - time.delta_secs() / TRIAL_SECONDS).max(0.0);
        }
        let turns = motion.odometer / AROUND - TRIAL_TURNS * wheels.tries * wheels.tries;
        let look = match run.journey {
            // The coupled wheels have the ten-pixel radius used by AROUND.
            Journey::Rolling => {
                let frame = (turns.rem_euclid(1.0) * f32::from(TITLE_TURNS)).round();
                Look::TitleWheels(frame as u8 % TITLE_TURNS)
            }
            _ => Look::Wheels {
                level: run.level_of(Upgrade::Wheels),
                turn: (turns.rem_euclid(1.0) * f32::from(TURNS)) as u8 % TURNS,
            },
        };
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
    }
    let is_in_reach = run.can_reach_the_wheels();
    for (mut visibility, site, filled) in &mut drawn {
        if site.is_some() || filled.is_some() {
            visibility.set_if_neq(visible_if(is_in_reach));
        }
    }
}

/// The bars show how often somebody has knocked, and ring with it. No drawing lies over a face
/// or takes anything while the wind blows in.
pub fn bend_the_bars(
    mut commands: Commands,
    run: Res<Run>,
    faces: Query<&Face>,
    mut bars: Query<(Entity, &Pos, &mut Rimes), With<Bars>>,
    mut sites: Query<(&Pos, &mut Sprite), With<Site>>,
) {
    let face_at = |at: &Pos| {
        let mut faces = faces.iter();
        faces.find(|face| (face.window() - at.tile.y).abs() < 0.5)
    };
    for (at, mut sprite) in &mut sites {
        let color = match run.is_draughty || face_at(at).is_some() {
            true => Color::NONE,
            false => WAITS,
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
    for (entity, at, mut rimes) in &mut bars {
        let face = face_at(at);
        let bend = face.map_or(0, |face| (face.strain() * f32::from(BENDS)).ceil() as u8);
        let look = Look::Bars(bend.min(BENDS));
        if rimes.look() != look {
            rimes.show(look);
        }
        if face.is_some_and(Face::has_just_knocked) {
            commands.entity(entity).insert(Trembles(0.3));
        }
    }
}

/// Iron around the foot of a machine.
#[derive(Component)]
pub struct Guard;

fn wants_a_guard(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Stove
            | Kind::Workbench
            | Kind::Press
            | Kind::Stand
            | Kind::Sickbed
            | Kind::Forge
            | Kind::Watchdog
    )
}

/// Plates stand around every machine that stands, wherever somebody carries it.
pub fn guard_the_machines(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    guards: Query<Entity, With<Guard>>,
    mut known: Local<Vec<(Kind, Place)>>,
) {
    if !run.has_plates() {
        known.clear();
        return;
    }
    let stands =
        |thing: &&Belonging| wants_a_guard(thing.kind) && thing.is_built() && !thing.is_lifted;
    // One that only looks like it has them too.
    let copies = |thing: &Belonging| match run.copy_of(thing.id) {
        Some(Disguise::Double(place)) => Some((thing.kind, place)),
        _ => None,
    };
    let things = || {
        let things = run.belongings.iter().filter(stands);
        things.flat_map(|it| {
            [Some((it.kind, it.place)), copies(it)]
                .into_iter()
                .flatten()
        })
    };
    if things().eq(known.iter().copied()) && !guards.is_empty() {
        return;
    }
    *known = things().collect();
    for guard in &guards {
        commands.entity(guard).despawn();
    }
    for &(kind, place) in &*known {
        let size = place.size(kind);
        commands.spawn((
            crate::InRun,
            Guard,
            Shown::new(place.car(kind), When::Inside),
            place.pos(kind),
            Layer::Train,
            Nudge(leans(kind, place) + 0.1),
            art.sprite(Look::Guard {
                size: [size.x as u8, size.y as u8],
                is_a_stove: kind == Kind::Stove,
            }),
        ));
    }
}
