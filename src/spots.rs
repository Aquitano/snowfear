//! What single stops have that no other has, and what one can do with it.

use bevy::{
    math::ops,
    platform::collections::{HashMap, HashSet},
    prelude::*,
    sprite::Anchor,
};

use crate::{
    arms::Bullet,
    art::{Art, Look},
    cold::Warms,
    controls::{Button, Controls},
    effects::{Effects, Say, ring, spray},
    flare::{FEARED, Shunned},
    ground::{Ground, Side, within_reach},
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos, by_place, visible_if},
    journey::Motion,
    lamps::Soft,
    loot::{Rich, Trembles},
    menu::Menu,
    own::Own,
    party::Party,
    player::Player,
    run::{FloodedState, Journey, Loot, Run, SEATS, Toll},
    sky::daylight,
    sound::{By, Cue, CueAt, by},
    stops::{AtStop, BossKind, BossRule, Stop},
    strangers::{Breed, Stranger},
    traces::breathe_out,
    train::{DOOR_Y, Kind, side_door},
    view::Glow,
    visitors::Near,
};

/// The switch of the floodlights, and for how many seconds they still burn.
#[derive(Component, Default)]
pub struct Mains(f32);

#[derive(Component)]
pub struct Floodlight;

#[derive(Component)]
pub struct FloodControl;

/// A visible patch of the flooded station's lower concourse. Its visibility follows the shared
/// pump state, while the map's collision state keeps the route honest.
#[derive(Component)]
pub struct FloodWater;

fn sync_flood_collision(ground: &mut Ground, cells: &HashSet<IVec2>, level: u8) {
    if level == 1 {
        ground.outside_blocked.extend(cells.iter().copied());
        ground.ice.extend(cells.iter().copied());
    } else {
        for cell in cells {
            ground.outside_blocked.remove(cell);
            ground.ice.remove(cell);
        }
    }
}

fn sync_flooded(
    ground: &Ground,
    players: &mut Query<(&mut Player, &mut Pos)>,
    strangers: &mut Query<(&mut Stranger, &mut Pos), Without<Player>>,
    water: &mut Query<&mut Visibility, With<FloodWater>>,
    cells: &HashSet<IVec2>,
    old_level: u8,
    level: u8,
    is_docked: bool,
) {
    for mut visibility in &mut *water {
        *visibility = if level == 1 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if old_level != 0 || level != 1 || !is_docked {
        return;
    }
    // Rising water must never leave anybody standing in a closed tile or in a dry pocket cut off
    // from the train. Choose the nearest tile in the platform-connected dry area, rather than
    // teleporting a boss to the train door from the far side of the station.
    let door = Vec2::new(4.7, DOOR_Y);
    let safe = within_reach(door.floor().as_ivec2(), |cell| ground.is_open(cell, false));
    let nearest_safe = |from: Vec2| {
        safe.iter()
            .map(|cell| cell.as_vec2() + 0.5)
            .min_by(|a, b| {
                a.distance_squared(from)
                    .total_cmp(&b.distance_squared(from))
            })
            .unwrap_or(door)
    };
    for (mut player, mut at) in &mut *players {
        if player.aboard {
            continue;
        }
        let is_cut_off = cells.contains(&at.tile.floor().as_ivec2())
            || !safe.contains(&at.tile.floor().as_ivec2());
        if is_cut_off {
            at.tile = nearest_safe(at.tile);
            player.on_ice = 0.0;
            player.dazed = player.dazed.max(0.35);
        }
    }
    for (other, mut at) in &mut *strangers {
        if other.aboard {
            continue;
        }
        let is_cut_off = cells.contains(&at.tile.floor().as_ivec2())
            || !safe.contains(&at.tile.floor().as_ivec2());
        if is_cut_off {
            at.tile = nearest_safe(at.tile);
        }
    }
}

const SWITCH_SECONDS: f32 = 0.9;
const FLOODS_BURN: f32 = 42.0;
/// They go out one after the other, with so many seconds between two of them.
const NEXT_GOES_AFTER: f32 = 3.5;
/// So many seconds before that, a lamp begins to flicker.
const FLICKERS_FOR: f32 = 3.0;
const FLOOD_REACH: f32 = 7.5;

pub fn mains() -> (Mains, Action) {
    (Mains::default(), Action::Mains)
}

fn flood() -> Glow {
    Glow::new(Vec3::new(0.86, 0.95, 1.0), 250.0, 1.9)
        .flickers(0.03)
        .lifted(60.0)
        .halo(46.0, 0.75, 116.0)
}

pub fn throw_the_switch(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut effects: ResMut<Effects>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
    mut switches: Query<(Entity, &mut Mains, &Pos, Option<&FloodControl>)>,
    mut strangers: Query<&mut Stranger>,
) {
    let (mut player, mut target) = player.into_inner();
    if target.action != Some(Action::Mains) || menu.is_open() {
        return;
    }
    let is_held = controls.of(Button::Use).held;
    if !player.work(&mut target, is_held, time.delta_secs(), SWITCH_SECONDS) {
        return;
    }
    let Some((entity, mut mains, at, flood_control)) =
        target.entity.and_then(|it| switches.get_mut(it).ok())
    else {
        return;
    };
    mains.0 = FLOODS_BURN;
    if flood_control.is_some() {
        run.flooded.active = true;
        run.flooded.powered = !run.flooded.powered;
        // Let the shared cycle apply the transition so the visible water and player evacuation
        // happen in the same deterministic place on every computer.
        run.flooded.timer = 0.0;
        say.write(Say::new(if run.flooded.powered {
            "Power rerouted. The water is falling."
        } else {
            "The pumps lose power. Water is rising."
        }));
    }
    // Until the lamps are out again.
    commands.entity(entity).remove::<Action>();
    effects.jolt(6.0);
    cues.write(by(Cue::HitsIron));
    let sparks = Color::srgb(1.3, 1.6, 2.0);
    spray(&mut commands, &art, *at, Layer::NearSide, sparks, 18);
    say.write(Say::new("Light. It will not last."));
    // Everybody has seen that.
    for mut other in &mut strangers {
        if !other.aboard {
            other.rouse();
        }
    }
}

pub fn burn_floods(
    mut commands: Commands,
    time: Res<Time>,
    mut cues: MessageWriter<CueAt>,
    mut switches: Query<(Entity, &mut Mains)>,
    mut lamps: Query<(Entity, &Pos, Option<&mut Glow>), With<Floodlight>>,
) {
    let Ok((switch, mut mains)) = switches.single_mut() else {
        return;
    };
    if mains.0 <= 0.0 {
        return;
    }
    mains.0 = (mains.0 - time.delta_secs()).max(0.0);
    if mains.0 == 0.0 {
        commands.entity(switch).insert(Action::Mains);
    }
    // The one furthest from the track goes out first, so there is a way home until the end.
    let in_order = lamps.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (index, (lamp, at, glow)) in in_order.enumerate() {
        let left = mains.0 - index as f32 * NEXT_GOES_AFTER;
        let mut sounds = |cue: Cue| {
            cues.write(cue.at(at.tile));
        };
        match glow {
            None if left > 0.0 => {
                commands
                    .entity(lamp)
                    .insert((flood(), Shunned(FLOOD_REACH)));
                sounds(Cue::LampsCatch);
            }
            Some(_) if left <= 0.0 => {
                commands.entity(lamp).remove::<(Glow, Shunned)>();
                sounds(Cue::Clicks);
            }
            Some(mut glow) if left < FLICKERS_FOR && glow.flicker < 0.5 => {
                glow.flicker = 0.85;
                glow.power *= 0.75;
            }
            _ => {}
        }
    }
}

/// The flooded station changes while the crew is inside it. Power buys a clear lane for a while,
/// then the tide climbs back over the lower concourse until somebody throws the switch again.
pub fn flood_cycle(
    time: Res<Time>,
    mut ground: ResMut<Ground>,
    mut run: ResMut<Run>,
    mut players: Query<(&mut Player, &mut Pos)>,
    mut strangers: Query<(&mut Stranger, &mut Pos), Without<Player>>,
    mut water: Query<&mut Visibility, With<FloodWater>>,
    mut say: MessageWriter<Say>,
) {
    if ground.stop != Some(Stop::Flooded) {
        run.flooded = FloodedState::default();
        return;
    }
    let old_level = run.flooded.level;
    if !run.flooded.active {
        run.flooded.active = true;
        // The first thing the crew sees is the problem. The dry lane is earned by throwing the
        // pump switch, so the interaction teaches itself instead of reversing the route rule.
        run.flooded.powered = false;
        run.flooded.level = 1;
        run.flooded.timer = 12.0;
    }
    let cells = crate::stops::ice_of(Stop::Flooded);
    sync_flood_collision(&mut ground, &cells, run.flooded.level);
    sync_flooded(
        &ground,
        &mut players,
        &mut strangers,
        &mut water,
        &cells,
        old_level,
        run.flooded.level,
        run.is_docked(),
    );
    run.flooded.timer -= time.delta_secs();
    if run.flooded.timer > 0.0 {
        return;
    }
    run.flooded.timer = 12.0;
    // Power keeps the station pumped out for one cycle. The pumps then lose pressure and the tide
    // returns, which makes the dry lane a timing decision instead of a permanent unlock.
    let old_level = run.flooded.level;
    if run.flooded.powered && run.flooded.level == 0 {
        run.flooded.powered = false;
    }
    run.flooded.level = if run.flooded.powered { 0 } else { 1 };
    if run.flooded.level != old_level {
        sync_flood_collision(&mut ground, &cells, run.flooded.level);
        sync_flooded(
            &ground,
            &mut players,
            &mut strangers,
            &mut water,
            &cells,
            old_level,
            run.flooded.level,
            run.is_docked(),
        );
        say.write(Say::new(if run.flooded.level == 0 {
            "The water drops. A new platform appears."
        } else {
            "The tide rises. The lower route disappears."
        }));
    }
}

/// A tile of ice that has carried too much.
#[derive(Component)]
pub struct Crack {
    cell: IVec2,
    /// At 1 it breaks.
    strain: f32,
    stage: u8,
    /// Seconds until the frost has closed it again, once nobody stands there any more.
    closes_in: f32,
    is_hole: bool,
}

/// Something that comes down hard on the ice and cracks it around itself, between these two distances.
#[derive(Component)]
pub struct Shock {
    pub reach: [f32; 2],
    pub strain: f32,
}

/// A shock alone breaks nothing. It takes weight on top of it.
const SHOCKS_UP_TO: f32 = 0.95;
/// The one of the breakwater has its own ice to stand on, so the floe carries it for a while.
const ICEBOUND_STRAINS: f32 = 0.3;

/// Ice carries somebody with so many things in the bag.
const ICE_CARRIES: usize = 5;
/// So many seconds on it weigh as much as one thing more.
const ICE_TIRES_IN: f32 = 12.0;
const CLOSES_AFTER: f32 = 26.0;
const HOLE_CLOSES_AFTER: f32 = 18.0;
/// What the water takes, out of the body and out of the bag.
const WATER_TAKES: f32 = 24.0;
const SINKS: usize = 3;
const BRUTE_STRAINS: f32 = 1.3;
const BRUTE_DROWNS: f32 = 20.0;
// The Breakwater brute should pay for standing on a broken floe, then keep fighting so the crew
// can finish the encounter instead of winning from one environmental tick.
const BREAKWATER_BOSS_DROWNS: f32 = 8.0;

fn ice_break_damage(breed: Breed, aboard: bool, boss: Option<BossKind>) -> Option<f32> {
    (!aboard && breed.is_heavy()).then_some(match boss {
        Some(BossKind::Breakwater) => BREAKWATER_BOSS_DROWNS,
        _ => BRUTE_DROWNS,
    })
}

/// What the ice feels of somebody, counted in things.
fn load(bag: usize, on_ice: f32) -> f32 {
    bag as f32 + on_ice / ICE_TIRES_IN
}

/// How near the ice is to giving way under somebody. From 1 on it cracks.
pub fn ice_danger(bag: usize, on_ice: f32) -> f32 {
    load(bag, on_ice) / (ICE_CARRIES + 1) as f32
}

/// How much of what a tile can bear somebody uses up in a second. A full bag gets over a tile once
/// without a stop, and a bag that is a little too heavy a few times.
fn strain(bag: usize, on_ice: f32) -> f32 {
    match (load(bag, on_ice) as usize).saturating_sub(ICE_CARRIES) {
        0 => 0.0,
        over => 0.5 + 0.25 * over as f32,
    }
}

/// The ice of a lake cracks under a heavy bag, under whoever stays on it for too long, and under the
/// heaviest of them too.
pub fn bear_weight(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    party: Res<Party>,
    mut ground: ResMut<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut players: Query<(&mut Player, &mut Pos), Without<Crack>>,
    mut strangers: Query<
        (&mut Stranger, &Pos, Option<&BossRule>),
        (Without<Crack>, Without<Player>),
    >,
    mut cracks: Query<(Entity, &mut Crack, &mut Sprite, &mut Anchor)>,
    shocks: Query<(Entity, &Shock, &Pos), Without<Player>>,
    // Of too long a stay, and of too heavy a bag.
    mut has_warned: Local<[[bool; 2]; SEATS]>,
) {
    let dt = time.delta_secs().min(0.05);
    if ground.ice.is_empty() || !run.is_docked() {
        *has_warned = [[false; 2]; SEATS];
        for (mut player, _) in &mut players {
            player.on_ice = 0.0;
        }
        return;
    }
    let turn = run.turn();
    let mut weights = HashMap::<IVec2, f32>::default();
    let mut press = |cell: IVec2, strain: f32| {
        if strain > 0.0 && ground.ice.contains(&cell) {
            *weights.entry(cell).or_default() += strain * dt;
        }
    };
    let mut people: Vec<_> = players.iter_mut().collect();
    people.sort_by_key(|(player, _)| player.who);
    for (player, at) in &mut people {
        run.turn_to(player.who);
        let cell = cell_of(at);
        if player.aboard || run.me.fallen.is_some() || !ground.ice.contains(&cell) {
            player.on_ice = 0.0;
            continue;
        }
        player.on_ice += dt;
        press(cell, strain(run.me.bag.len(), player.on_ice));
    }
    for (other, at, _) in &strangers {
        if other.breed.is_heavy() && !other.aboard {
            let strains = match other.breed {
                Breed::Icebound => ICEBOUND_STRAINS,
                _ => BRUTE_STRAINS,
            };
            press(cell_of(at), strains);
        }
    }
    let mut shaken = HashMap::<IVec2, f32>::default();
    for (entity, shock, at) in &shocks {
        commands.entity(entity).despawn();
        for cell in &ground.ice {
            if (shock.reach[0]..shock.reach[1]).contains(&middle(*cell).distance(at.tile)) {
                let strain = shaken.entry(*cell).or_default();
                *strain = strain.max(shock.strain);
            }
        }
    }
    let mut broken = Vec::new();
    for (entity, mut crack, mut sprite, mut anchor) in &mut cracks {
        match weights.remove(&crack.cell) {
            Some(weight) if !crack.is_hole => {
                crack.strain += weight;
                crack.closes_in = CLOSES_AFTER;
            }
            _ => crack.closes_in -= dt,
        }
        if let Some(shock) = shaken.remove(&crack.cell).filter(|_| !crack.is_hole) {
            crack.strain = crack.strain.max((crack.strain + shock).min(SHOCKS_UP_TO));
            crack.closes_in = CLOSES_AFTER;
        }
        if crack.closes_in <= 0.0 {
            if crack.is_hole {
                ground.unblock(crack.cell);
            }
            commands.entity(entity).despawn();
            continue;
        }
        if crack.is_hole {
            continue;
        }
        let tile = middle(crack.cell);
        if crack.strain >= 1.0 {
            crack.is_hole = true;
            crack.closes_in = HOLE_CLOSES_AFTER;
            ground.outside_blocked.insert(crack.cell);
            art.repaint(Look::IceHole, Color::WHITE, &mut sprite, &mut anchor);
            broken.push(crack.cell);
            continue;
        }
        let stage = (crack.strain * 3.0) as u8;
        if stage > crack.stage {
            crack.stage = stage;
            art.repaint(
                Look::IceCrack(stage),
                Color::WHITE,
                &mut sprite,
                &mut anchor,
            );
            cues.write(Cue::IceCracks.at(tile));
        }
    }
    for (cell, shock) in shaken {
        *weights.entry(cell).or_default() += shock;
    }
    // In the same order on every computer.
    let mut weights: Vec<_> = weights.into_iter().collect();
    weights.sort_by_key(|(cell, _)| (cell.x, cell.y));
    for (cell, weight) in weights {
        let tile = middle(cell);
        commands.spawn((
            crate::InRun,
            AtStop,
            Crack {
                cell,
                strain: weight,
                stage: 0,
                closes_in: CLOSES_AFTER,
                is_hole: false,
            },
            Pos::at(tile, 0.0),
            Layer::Ground,
            Nudge(32.2),
            art.sprite(Look::IceCrack(0)),
        ));
        cues.write(Cue::IceCracks.at(tile));
    }
    for cell in &broken {
        let at = Pos::at(middle(*cell), 0.0);
        let water = Color::srgb(0.5, 0.72, 0.8);
        spray(&mut commands, &art, at, Side::Snow.layer(), water, 34);
        ring(&mut commands, &art, at, Side::Snow.layer(), water, 1.6);
        cues.write(Cue::IceBreaks.at(at.tile));
        for (mut other, there, boss) in &mut strangers {
            if cell_of(there) == *cell
                && let Some(damage) =
                    ice_break_damage(other.breed, other.aboard, boss.map(|rule| rule.kind))
            {
                other.hurt(damage, Vec2::ZERO, true, None);
            }
        }
    }
    for (player, at) in &mut people {
        run.turn_to(player.who);
        let is_here = run.turn() == party.me;
        let cell = cell_of(at);
        if player.aboard || run.me.fallen.is_some() {
            continue;
        }
        if broken.contains(&cell) {
            // Back onto what they came from.
            let behind = at.tile - player.feet * 0.6;
            let around = crate::ground::within_reach(cell, |other| {
                (other - cell).abs().max_element() <= 2 && ground.is_open(other, false)
            });
            let edge = around.into_iter().skip(1).map(middle).min_by(|a, b| {
                a.distance_squared(behind)
                    .total_cmp(&b.distance_squared(behind))
            });
            at.tile = edge.unwrap_or(at.tile);
            player.dash = None;
            player.dazed = player.dazed.max(0.7);
            player.on_ice = 0.0;
            run.lose(WATER_TAKES, Toll::Cold);
            let stays = run.me.bag.len().saturating_sub(SINKS);
            run.me.bag.truncate(stays);
            if is_here {
                effects.jolt(9.0);
                say.write(Say::new("Black water. A part of your load is gone."));
            }
        } else if ground.ice.contains(&cell) && strain(run.me.bag.len(), player.on_ice) > 0.0 {
            let is_heavy = run.me.bag.len() > ICE_CARRIES;
            let warned = &mut has_warned[player.who][usize::from(is_heavy)];
            if !std::mem::replace(warned, true) && is_here {
                say.write(Say::new(match is_heavy {
                    true => "The ice cracks. Your bag is too heavy for it.",
                    false => "The ice cracks. You have been on it too long.",
                }));
            }
        }
    }
    run.turn_to(turn);
}

fn cell_of(at: &Pos) -> IVec2 {
    at.tile.floor().as_ivec2()
}

fn middle(cell: IVec2) -> Vec2 {
    cell.as_vec2() + 0.5
}

/// The light of the lamp on the tower. It goes round the yard, and nobody steps into it.
#[derive(Component)]
pub struct Beam {
    tower: Vec2,
    /// Seconds since the train stood still.
    since: f32,
}

pub const BEAM_CIRCLES: f32 = 8.0;
const ROUND_IN: f32 = 40.0;
/// So long after the train has arrived it comes by the platform.
const AT_THE_PLATFORM: f32 = 5.0;
const TOWER_LAMP: f32 = 106.0;
/// It hangs at the corner of the cabin that looks at the viewer, or the cabin would hide it.
const LAMP_AT: Vec2 = Vec2::splat(1.2);
const COLD_LAMP: Vec3 = Vec3::new(0.84, 0.94, 1.0);

impl Beam {
    fn away_from_the_tower(&self) -> Vec2 {
        use std::f32::consts::{PI, TAU};
        let turn = PI + (self.since - AT_THE_PLATFORM) / ROUND_IN * TAU;
        Vec2::new(ops::cos(turn), ops::sin(turn)) * BEAM_CIRCLES
    }
}

pub fn light_the_yard(commands: &mut Commands, art: &Art, tower: Vec2, offset: f32) {
    let beam = Beam { tower, since: 0.0 };
    let middle = tower + beam.away_from_the_tower() + Vec2::Y * offset;
    let on_the_ground = |tile: Vec2, height: f32| Pos::at(tile, height);
    commands.spawn((
        crate::InRun,
        AtStop,
        beam,
        Shunned(FEARED),
        on_the_ground(middle, 0.0),
        Layer::Ground,
        Nudge(33.0),
        art.sprite(Look::LightPatch),
        Glow::new(COLD_LAMP, 165.0, 1.9).flickers(0.02).lifted(70.0),
    ));
    commands.spawn((
        crate::InRun,
        AtStop,
        on_the_ground(tower + LAMP_AT + Vec2::Y * offset, 0.0),
        Visibility::default(),
        Glow::new(COLD_LAMP, 60.0, 0.5)
            .flickers(0.03)
            .lifted(TOWER_LAMP)
            .halo(44.0, 1.3, TOWER_LAMP),
        Soft,
    ));
}

/// Counts the seconds itself, so that it is at the same place on every computer.
pub fn turn_the_light(time: Res<Time>, run: Res<Run>, mut beams: Query<(&mut Beam, &mut Pos)>) {
    let Ok((mut beam, mut at)) = beams.single_mut() else {
        return;
    };
    if !run.is_docked() {
        return;
    }
    beam.since += time.delta_secs();
    at.tile = beam.tower + beam.away_from_the_tower();
}

/// In front of the door of the car with the searchlight.
#[derive(Component)]
pub struct DoorLight;

/// They keep this many tiles away from it, until the first of the visitors calls.
const DOOR_LIGHT_REACHES: f32 = 2.6;

/// The searchlight in the train lights up the platform in front of its car at a stop.
pub fn light_the_door(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut lights: Query<(Entity, &mut Pos, &mut Glow, Has<Shunned>), With<DoorLight>>,
) {
    let lamp = run
        .belongings
        .iter()
        .find(|thing| thing.kind == Kind::Searchlight && thing.is_built() && !thing.is_lifted)
        .filter(|_| run.is_docked());
    let there = lamp.map(|lamp| side_door(lamp.tile().y) + Vec2::new(2.0, 0.5));
    match (there, lights.single_mut()) {
        (None, Ok((light, ..))) => commands.entity(light).despawn(),
        (Some(tile), Err(_)) => {
            let (mut sprite, anchor) = art.sprite(Look::LightPatch);
            sprite.custom_size = Some((art.size(Look::LightPatch) * 0.59).round());
            commands.spawn((
                crate::InRun,
                AtStop,
                DoorLight,
                Shunned(DOOR_LIGHT_REACHES),
                Pos::at(tile, 0.0),
                Layer::Ground,
                Nudge(33.0),
                (sprite, anchor),
                Glow::new(COLD_LAMP, 110.0, 1.5).flickers(0.02).lifted(50.0),
            ));
        }
        (Some(tile), Ok((light, mut at, mut glow, is_shunned))) => {
            if at.tile != tile {
                at.tile = tile;
            }
            // Whoever has begun to come does not mind it any more.
            if is_shunned && run.visitors.near > Near::Nowhere {
                glow.flicker = 0.5;
                commands.entity(light).remove::<Shunned>();
            }
        }
        (None, Err(_)) => {}
    }
}

/// A fire basket, and for how many seconds it still burns.
#[derive(Component)]
pub struct Brazier(f32);

const LIGHT_SECONDS: f32 = 0.6;
const BASKET_BURNS: f32 = 50.0;
/// The first one burns when the train arrives, so that one sees what they are for.
const FIRST_BURNS: f32 = 60.0;
/// With less than this left it takes the next piece.
const TAKES_MORE: f32 = 12.0;

pub fn brazier(burns: bool) -> (Brazier, Action) {
    let left = if burns { FIRST_BURNS } else { 0.0 };
    (Brazier(left), Action::Brazier)
}

fn basket_glow() -> Glow {
    Glow::new(Vec3::new(1.0, 0.52, 0.2), 190.0, 1.7)
        .flickers(0.2)
        .lifted(26.0)
        .halo(36.0, 0.55, 22.0)
}

pub fn light_a_basket(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
    mut baskets: Query<(&mut Brazier, &Pos)>,
) {
    let (mut player, mut target) = player.into_inner();
    if target.action != Some(Action::Brazier) || menu.is_open() {
        return;
    }
    let coal = run.me.bag.iter().position(|it| *it == Loot::Coal);
    let is_at_it = coal.is_some() && controls.of(Button::Use).held;
    if !player.work(&mut target, is_at_it, time.delta_secs(), LIGHT_SECONDS) {
        return;
    }
    let Some((mut basket, at)) = target.entity.and_then(|it| baskets.get_mut(it).ok()) else {
        return;
    };
    // Two who hold it at once do not both lose a piece.
    if basket.0 > TAKES_MORE {
        return;
    }
    if let Some(coal) = coal {
        run.me.bag.remove(coal);
    }
    basket.0 += BASKET_BURNS;
    cues.write(by(Cue::FireFlares));
    let sparks = Color::srgb(1.8, 0.9, 0.35);
    spray(&mut commands, &art, *at, Layer::NearSide, sparks, 22);
}

/// They burn down, and whoever stands beside one gets warm.
pub fn burn_baskets(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<Run>,
    mut cues: MessageWriter<CueAt>,
    mut baskets: Query<(Entity, &mut Brazier, &Pos, Option<&mut Glow>, Has<Action>)>,
) {
    if !run.is_docked() {
        return;
    }
    for (entity, mut basket, at, glow, takes) in &mut baskets {
        if basket.0 <= 0.0 && glow.is_none() {
            continue;
        }
        basket.0 = (basket.0 - time.delta_secs()).max(0.0);
        let wants = basket.0 <= TAKES_MORE;
        if wants != takes {
            match wants {
                true => commands.entity(entity).insert(Action::Brazier),
                false => commands.entity(entity).remove::<Action>(),
            };
        }
        match glow {
            None => {
                let warms = Warms {
                    reach: 2.5,
                    per_second: 5.0,
                };
                commands.entity(entity).insert((basket_glow(), warms));
            }
            Some(_) if basket.0 == 0.0 => {
                commands.entity(entity).remove::<(Glow, Warms)>();
                cues.write(Cue::Clicks.at(at.tile));
            }
            Some(mut glow) => {
                // It sinks towards the end, and one sees that it wants something.
                let share = (basket.0 / TAKES_MORE).min(1.0);
                glow.power = 0.5 + 1.2 * share;
                glow.radius = 110.0 + 80.0 * share;
            }
        }
    }
}

/// The snow on the pit as it looks from outside.
#[derive(Component)]
pub struct Hill;

/// What one sees from outside of the fire behind the mouth.
#[derive(Component)]
pub struct Mouth;

pub fn mouth() -> (Mouth, Glow, Visibility) {
    let glow = Glow {
        radius: 120.0,
        power: 0.0,
        lift: 16.0,
        halo: None,
        ..basket_glow()
    };
    (Mouth, glow, Visibility::default())
}

/// What only somebody sees who has gone in.
#[derive(Component)]
pub struct UnderTheHill;

/// Whether the player at this computer is in there, where no day gets in.
pub fn is_in_the_pit(own: &Own, ground: &Ground) -> bool {
    ground.stop == Some(Stop::Pit)
        && !own.player.aboard
        && ground.indoors.contains(&own.tile.floor().as_ivec2())
}

/// Whoever goes in sees the pit cut open, and everybody else the hill. Only the picture asks this.
pub fn cut_the_hill_open(
    time: Res<Time>,
    art: Res<Art>,
    own: Res<Own>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    party: Res<Party>,
    mut hills: Query<&mut Visibility, (With<Hill>, Without<UnderTheHill>)>,
    mut under: Query<
        (
            &Pos,
            &mut Visibility,
            Option<(&Brazier, &mut Sprite, &mut Anchor)>,
        ),
        (With<UnderTheHill>, Without<Stranger>),
    >,
    mut strangers: Query<
        (&Pos, &mut Visibility),
        (
            With<Stranger>,
            With<AtStop>,
            Without<Hill>,
            Without<UnderTheHill>,
        ),
    >,
    mut friends: Query<(&Player, &Pos, &mut Layer)>,
    mut mouths: Query<&mut Glow, With<Mouth>>,
) {
    if ground.stop != Some(Stop::Pit) {
        return;
    }
    let is_in = |tile: Vec2| {
        let there = tile - Vec2::Y * motion.stop_offset;
        ground.indoors.contains(&there.floor().as_ivec2())
    };
    let is_inside = is_in_the_pit(&own, &ground);
    for mut visibility in &mut hills {
        visibility.set_if_neq(visible_if(!is_inside));
    }
    // The basket closest to the mouth, and for how long it burns.
    let mut entrance = (f32::MIN, 0.0);
    for (at, mut visibility, basket) in &mut under {
        visibility.set_if_neq(visible_if(is_inside));
        if let Some((basket, mut sprite, mut anchor)) = basket {
            if at.tile.y > entrance.0 {
                entrance = (at.tile.y, basket.0);
            }
            let flame = ((time.elapsed_secs() * 7.0) as u32 % 3) as u8;
            let look = match basket.0 > 0.0 {
                true => Look::BurningBasket(flame),
                false => Look::FireBasket,
            };
            art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
        }
    }
    for mut glow in &mut mouths {
        let share = if is_inside {
            0.0
        } else {
            (entrance.1 / TAKES_MORE).min(1.0)
        };
        glow.power = 1.5 * share;
    }
    for (at, mut visibility) in &mut strangers {
        visibility.set_if_neq(visible_if(is_inside || !is_in(at.tile)));
    }
    for (player, at, mut layer) in &mut friends {
        if player.who != party.me && !is_inside && !player.aboard && is_in(at.tile) {
            layer.set_if_neq(Layer::FarSide);
        }
    }
}

/// The glass between the viewer and the inside of a house on these tiles, and how much of it is left to
/// see for whoever is in there.
#[derive(Component)]
pub struct Glazing(pub IRect, pub f32);

/// Whoever goes into a house of glass sees it open. Only the picture asks this.
pub fn open_the_glass(
    time: Res<Time>,
    own: Res<Own>,
    ground: Res<Ground>,
    mut glazing: Query<(&Glazing, &mut Sprite)>,
) {
    if ground.stop != Some(Stop::Glasshouse) {
        return;
    }
    let tile = own.tile.floor().as_ivec2();
    let step = time.delta_secs() * 4.0;
    for (Glazing(house, open), mut sprite) in &mut glazing {
        let is_inside = !own.player.aboard && house.contains(tile);
        let goal = if is_inside { *open } else { 1.0 };
        let alpha = sprite.color.alpha();
        if alpha != goal {
            let next = alpha + (goal - alpha).clamp(-step, step);
            sprite.color.set_alpha(next);
        }
    }
}

/// A sleeper that goes by its ears. It runs to the last noise it has heard, takes whoever is right
/// beside its way, and listens there. When it hears nothing more it goes back to sleep on the spot, and
/// the next noise wakes it again. Whoever hits it is hunted by sight, until something else is loud.
///
/// Quiet works stops use one of these to make noise a real stealth tradeoff. It uses the
/// ordinary crawler body and movement, so it remains readable beside the existing enemies.
#[derive(Component)]
pub struct SoundHunter;

/// What the sun gives behind the glass, in warmth a second at noon.
const SUN_WARMS: f32 = 3.0;

/// As long as the sun is up the cold does not get in there.
pub fn warmth_behind_glass(run: &Run, ground: &Ground, tile: Vec2) -> Option<f32> {
    let sun = daylight(run.hour);
    let is_inside = run.journey == Journey::Docked(Stop::Glasshouse)
        && ground.indoors.contains(&tile.floor().as_ivec2());
    (is_inside && sun > 0.0).then_some(SUN_WARMS * sun)
}

/// Sleeps in a seat until there has been too much noise. A hunter keeps this while it is awake.
#[derive(Component, Default)]
pub struct Sleeper {
    /// At 1 it wakes, and a hunter at `HUNTER_WAKES`.
    unrest: f32,
    /// Seconds until it next stirs.
    stirs_in: f32,
    /// Where a hunter that is awake was one step ago.
    was_at: Option<Vec2>,
}

/// How far a noise goes, in tiles, and what is left of it at the end.
const NOISE_REACHES: f32 = 9.0;
const BLOW_IS: f32 = 0.34;
const SHOT_IS: f32 = 1.4;
const DASH_IS: f32 = 1.2;
const SETTLES: f32 = 0.16;
/// From here on one sees that it does not sleep well.
const STIRS_FROM: f32 = 0.4;
const HUNTER_WAKES: f32 = 0.6;
/// The unrest of a hunter that has just heard something. From there it takes about 6 seconds until it
/// sleeps again.
const WIDE_AWAKE: f32 = 1.4;
/// Seconds for which it keeps a noise in mind, more than any way and the listening take.
const REMEMBERS: f32 = 30.0;

/// Whoever walks and works slowly gets through the whole train. Blows one after the other, a dash or
/// a shot wake those who are near, one after the other.
pub fn sleep_lightly(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    blows: Query<(&Rich, &Pos), Changed<Rich>>,
    shots: Query<&Pos, Added<Bullet>>,
    players: Query<(&Player, &Pos)>,
    mut sleepers: Query<(
        Entity,
        &mut Sleeper,
        &mut Stranger,
        Option<&SoundHunter>,
        &Pos,
    )>,
    mut has_warned: Local<bool>,
    mut has_explained: Local<bool>,
) {
    if sleepers.is_empty() {
        *has_warned = false;
        *has_explained = false;
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let mut noises: Vec<(Vec2, f32)> = blows
        .iter()
        .filter(|(rich, _)| rich.taken > 0.0)
        .map(|(_, at)| (at.tile, BLOW_IS))
        .chain(shots.iter().map(|at| (at.tile, SHOT_IS)))
        .collect();
    let dashing = players
        .iter()
        .filter(|(player, _)| player.is_dashing() && !player.aboard);
    noises.extend(dashing.map(|(_, at)| (at.tile, DASH_IS * dt / 0.2)));
    // By how loud they are as well, since a gun with several bullets makes them all in one place.
    noises.sort_by(|(a, one), (b, other)| {
        let by_place = a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y));
        by_place.then(one.total_cmp(other))
    });
    for (entity, mut sleeper, mut other, hunter, at) in &mut sleepers {
        let is_hunter = hunter.is_some();
        let is_awake = !other.is_asleep();
        // Called right here for no time at all, it forgets the noise it was after.
        let nothing = at.tile + other.facing;
        if is_awake && (!is_hunter || other.is_a_visitor()) {
            if is_hunter {
                // Or it would listen instead of going for the train with the others.
                other.call_to(nothing, 0.0);
            }
            commands.entity(entity).remove::<Sleeper>();
            continue;
        }
        let heard: Vec<(Vec2, f32)> = noises
            .iter()
            .map(|(from, noise)| (*from, noise, from.distance(at.tile) / NOISE_REACHES))
            .filter(|(.., share)| *share < 1.0)
            .map(|(from, noise, share)| (from, noise * (1.0 - 0.7 * share)))
            .collect();
        let loudest = heard
            .iter()
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(from, _)| *from);
        if is_awake {
            if let Some(from) = loudest {
                other.call_to(from, REMEMBERS);
            }
            // It only settles while it stands. Whatever else makes it run keeps it awake, like a blow,
            // a whistle or a flare.
            let is_running = sleeper.was_at.replace(at.tile) != Some(at.tile);
            if is_running || loudest.is_some() {
                sleeper.unrest = WIDE_AWAKE;
            } else {
                sleeper.unrest -= SETTLES * dt;
            }
            if sleeper.unrest <= STIRS_FROM {
                sleeper.was_at = None;
                other.call_to(nothing, 0.0);
                *other = std::mem::take(&mut *other).asleep();
                continue;
            }
        } else {
            let heard: f32 = heard.iter().map(|(_, noise)| noise).sum();
            sleeper.unrest = (sleeper.unrest + heard - SETTLES * dt).max(0.0);
            let wakes_at = if is_hunter { HUNTER_WAKES } else { 1.0 };
            if sleeper.unrest >= wakes_at {
                match loudest.filter(|_| is_hunter) {
                    Some(from) => other.call_to(from, REMEMBERS),
                    None => other.rouse(),
                }
                commands.entity(entity).insert(Trembles(0.3));
                cues.write(Cue::Grabbed.at(at.tile));
                if is_hunter && !std::mem::replace(&mut *has_explained, true) {
                    *has_warned = true;
                    say.write(Say::new("It goes where the noise is. Walk away quietly."));
                }
                continue;
            }
        }
        sleeper.stirs_in -= dt;
        if sleeper.unrest > STIRS_FROM && sleeper.stirs_in <= 0.0 {
            // A hunter that listens breathes slower and slower until it sleeps.
            sleeper.stirs_in = (1.3 - sleeper.unrest).max(0.3);
            commands.entity(entity).insert(Trembles(0.2));
            breathe_out(&mut commands, &art, *at, other.facing, Side::Snow.layer());
            if !std::mem::replace(&mut *has_warned, true) {
                say.write(Say::new("Somebody breathes in here. Quiet."));
            }
        }
    }
}

/// The log winch drags a trunk across the sleepers, then cools enough to start again.
#[derive(Component, Default)]
pub struct Winch {
    left: f32,
    next_pull: f32,
}

const START_SECONDS: f32 = 0.8;
const WINCH_RUNS: f32 = 7.0;
const PULL_EVERY: f32 = 1.4;
/// For how long they stand there and wait for more.
const WINCH_DRAWS: f32 = 20.0;

pub fn winch() -> (Winch, Action) {
    (Winch::default(), Action::Winch)
}

pub fn engage_winch(
    mut commands: Commands,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut say: MessageWriter<Say>,
    player: Single<(&mut Player, &mut Target)>,
    mut winches: Query<(Entity, &mut Winch, &Pos)>,
    mut strangers: Query<&mut Stranger>,
) {
    let (mut player, mut target) = player.into_inner();
    if target.action != Some(Action::Winch) || menu.is_open() {
        return;
    }
    let is_held = controls.of(Button::Use).held;
    if !player.work(&mut target, is_held, time.delta_secs(), START_SECONDS) {
        return;
    }
    let Some((entity, mut winch, at)) = target.entity.and_then(|it| winches.get_mut(it).ok())
    else {
        return;
    };
    *winch = Winch {
        left: WINCH_RUNS,
        next_pull: 0.0,
    };
    commands.entity(entity).remove::<Action>();
    say.write(Say::new("The winch will draw them here. Move!"));
    for mut other in &mut strangers {
        if !other.aboard {
            other.call_to(at.tile, WINCH_DRAWS);
        }
    }
}

pub fn wind_logs(
    mut commands: Commands,
    time: Res<Time>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    mut winches: Query<(Entity, &mut Winch, &Pos)>,
) {
    let dt = time.delta_secs();
    for (entity, mut winch, at) in &mut winches {
        if winch.left <= 0.0 {
            continue;
        }
        winch.left -= dt;
        winch.next_pull -= dt;
        if winch.left <= 0.0 {
            commands.entity(entity).insert(Action::Winch);
        } else if winch.next_pull <= 0.0 {
            winch.next_pull = PULL_EVERY;
            effects.jolt(1.1);
            commands.entity(entity).insert(Trembles(0.16));
            crate::effects::flash(
                &mut commands,
                Pos::at(at.tile, 31.),
                Vec3::new(1., 0.58, 0.12),
                72.,
                1.65,
                0.34,
            );
            cues.write(Cue::Winch.at(at.tile));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ground::Ground, legacy::Legacy, run::Run};

    #[test]
    fn the_ice_plate_is_full_exactly_when_the_ice_cracks() {
        for bag in 0..=12 {
            for on_ice in (0..100).map(|it| it as f32) {
                let cracks = strain(bag, on_ice) > 0.0;
                assert_eq!(cracks, ice_danger(bag, on_ice) >= 1.0, "{bag} {on_ice}");
            }
        }
        // Whoever has just stepped onto it is borne by the bag alone.
        assert_eq!([5, 6, 10].map(|bag| strain(bag, 0.0)), [0.0, 0.75, 1.75]);
    }

    #[test]
    fn a_brute_takes_the_lake_damage_but_the_breakwater_boss_takes_less() {
        assert_eq!(
            ice_break_damage(Breed::Brute, false, None),
            Some(BRUTE_DROWNS)
        );
        assert_eq!(
            ice_break_damage(Breed::Brute, false, Some(BossKind::Breakwater)),
            Some(BREAKWATER_BOSS_DROWNS)
        );
        assert_eq!(ice_break_damage(Breed::Crawler, false, None), None);
        assert_eq!(ice_break_damage(Breed::Brute, true, None), None);
    }

    #[test]
    fn flooded_station_power_keeps_the_lower_route_open() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Say>()
            .insert_resource(Ground {
                stop: Some(Stop::Flooded),
                ..default()
            })
            .insert_resource(Run::new(1, Legacy::default()))
            .add_systems(Update, flood_cycle);
        app.update();

        let ice = crate::stops::ice_of(Stop::Flooded);
        assert_eq!(app.world().resource::<Run>().flooded.level, 1);
        assert!(!app.world().resource::<Run>().flooded.powered);
        assert!(ice.iter().all(|cell| {
            app.world()
                .resource::<Ground>()
                .outside_blocked
                .contains(cell)
        }));
        {
            let mut run = app.world_mut().resource_mut::<Run>();
            run.flooded.powered = false;
            run.flooded.timer = 0.0;
        }
        app.update();
        app.update();
        let world = app.world();
        assert_eq!(world.resource::<Run>().flooded.level, 1);
        assert!(
            ice.iter()
                .all(|cell| world.resource::<Ground>().outside_blocked.contains(cell))
        );

        {
            let mut run = app.world_mut().resource_mut::<Run>();
            run.flooded.powered = true;
            run.flooded.timer = 0.0;
        }
        app.update();
        app.update();
        let world = app.world();
        assert_eq!(world.resource::<Run>().flooded.level, 0);
        assert!(
            ice.iter()
                .all(|cell| !world.resource::<Ground>().outside_blocked.contains(cell))
        );

        {
            let mut run = app.world_mut().resource_mut::<Run>();
            run.flooded.timer = 0.0;
        }
        app.update();
        app.update();
        let world = app.world();
        assert_eq!(world.resource::<Run>().flooded.level, 1);
        assert!(!world.resource::<Run>().flooded.powered);
        assert!(
            ice.iter()
                .all(|cell| world.resource::<Ground>().outside_blocked.contains(cell))
        );
    }

    #[test]
    fn rising_water_moves_a_player_to_the_dry_route() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Say>()
            .insert_resource(Ground {
                stop: Some(Stop::Flooded),
                ..default()
            })
            .insert_resource(Run::new(1, Legacy::default()))
            .add_systems(Update, flood_cycle);
        let cell = crate::stops::ice_of(Stop::Flooded)
            .into_iter()
            .next()
            .expect("flooded station has water tiles");
        app.world_mut().spawn((
            Player {
                aboard: false,
                ..default()
            },
            Pos::at(cell.as_vec2() + 0.5, 0.0),
        ));
        {
            let mut run = app.world_mut().resource_mut::<Run>();
            run.journey = Journey::Docked(Stop::Flooded);
            run.flooded.active = true;
            run.flooded.powered = false;
            run.flooded.level = 0;
            run.flooded.timer = 0.0;
        }
        app.update();
        let mut players = app.world_mut().query::<(&Player, &Pos)>();
        let (_, at) = players.single(app.world()).unwrap();
        assert_ne!(at.tile.floor().as_ivec2(), cell);
    }
}
