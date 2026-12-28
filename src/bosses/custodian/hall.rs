//! What the hall does in the last fight: rods that stick in the floor and burn, small ones that climb out
//! of the pools, and in the end the vessel, which blows steam through the hall and turns a beam in it.

use bevy::{math::ops, prelude::*};

use super::{super::Bout, Pressure, RAM, Reach, free_way, rams};
use crate::{
    arms::{SWING_SECONDS, swing_reaches},
    art::{Art, Look, reactor::Unit},
    bosses::{
        Omen,
        moves::Arena,
        signals::{self, Countdown, Signal},
    },
    effects::{Cloud, Effects, Particle, Say, flash, speck, spray},
    ground::{Ground, Side},
    iso::{Layer, Pos, by_place},
    lamps::Soft,
    loot::{Chance, drop_loot},
    player::{Player, hurt},
    run::{Loot, Run, Toll},
    sound::{By, Cue, CueAt},
    station::{BLUE, in_the_hall, vessel_at},
    stops::AtStop,
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
    view::Glow,
};

/// Seconds that a rod burns, by the number of coolant pumps that run, and what it takes until it breaks.
const BURNS_FOR: [f32; 3] = [15.0, 10.0, 6.0];
const HOLDS: f32 = 10.0;
/// How far its heat reaches, and the warmth it takes each second.
const HEAT: f32 = 1.5;
const BURNS: f32 = 7.0;
/// What a rod does to them when it breaks, and how far.
const BREAKS: (f32, f32) = (14.0, 1.9);
const HOT: Vec3 = Vec3::new(1.0, 0.42, 0.1);

/// Seconds from the first bubbles until something is out.
const BUBBLES_FOR: f32 = 1.3;

/// From the middle of the vessel to its outside, where the steam comes from.
const RIM: f32 = 4.0;
/// Seconds of warning, tiles, half its width and damage.
const STEAM: (f32, f32, f32, f32) = (1.35, 11.0, 1.15, 15.0);
/// How many jets there are without a pump. Each pump shuts one.
const JETS: usize = 6;
const BEAM_WARNS: f32 = 1.4;
const BEAM_TURNS_FOR: f32 = 6.0;
/// Radians each second. Somebody who runs along beside the vessel is as fast.
const BEAM_TURNS: f32 = 0.6;
const BEAM: (f32, f32, f32) = (14.0, 0.4, 14.0);
/// Seconds between two of its fits.
const CALMS: f32 = 1.7;

/// A mark that leaves its rod in the floor.
#[derive(Component)]
pub struct Sticks;

/// A fuel rod in the floor. Whoever stands beside it burns, and enough hits break it.
#[derive(Component)]
pub struct HotRod {
    left: f32,
    pub holds: f32,
}

impl HotRod {
    /// So close a bullet meets it.
    pub const GIRTH: f32 = 0.45;

    pub fn new(left: f32) -> Self {
        Self { left, holds: HOLDS }
    }

    /// What one sees of it on the floor.
    pub fn heat() -> impl Bundle {
        let omen = Omen {
            reach: Reach::Circle(HEAT),
            left: 0.7,
            damage: 0.0,
            push: 0.0,
        };
        (omen, Signal::Heat, Countdown(1.0))
    }
}

/// Where something is about to climb out.
#[derive(Component)]
pub struct Hole {
    left: f32,
    count: u32,
}

impl Hole {
    pub fn new(count: u32) -> Self {
        Self {
            left: BUBBLES_FOR,
            count,
        }
    }
}

/// Beside the cradle and the two fuel bays.
pub fn holes() -> [Vec2; 3] {
    [(47.5, 17.6), (42.6, 22.5), (53.5, 6.6)].map(|(x, y)| in_the_hall(Vec2::new(x, y)))
}

/// Has come out of one of them, and has rounds on it.
#[derive(Component)]
pub struct Called;

/// The vessel, once it has given way.
#[derive(Component, Default)]
pub struct Vessel {
    clock: f32,
    count: u32,
    /// The arms of the beam as long as there is one, and where the first of them points.
    arms: Vec<Entity>,
    turn: f32,
}

impl Vessel {
    /// From its outside as far as steel lets it.
    fn lane(ground: &Ground, turn: f32, far: f32) -> (Vec2, Vec2) {
        let way = Vec2::from_angle(turn);
        let from = vessel_at() + way * RIM;
        (from, way * free_way(ground, from, way, far))
    }

    fn go_on(
        &mut self,
        arena: &mut Arena,
        beams: &mut Query<(&mut Omen, &mut Pos), (With<Beam>, Without<Player>, Without<HotRod>)>,
        dt: f32,
    ) {
        let pumps = arena.run.station.cooling();
        self.clock -= dt;
        if !self.arms.is_empty() {
            let turns = self.clock < BEAM_TURNS_FOR;
            if turns {
                if self.clock + dt >= BEAM_TURNS_FOR {
                    arena.sounds(Cue::FireFlares, vessel_at());
                }
                let way = if self.count.is_multiple_of(4) {
                    1.0
                } else {
                    -1.0
                };
                self.turn += BEAM_TURNS * way * dt;
            }
            let apart = std::f32::consts::TAU / self.arms.len() as f32;
            for (index, arm) in self.arms.iter().enumerate() {
                if let Ok((mut omen, mut at)) = beams.get_mut(*arm) {
                    let turn = self.turn + apart * index as f32;
                    let (from, along) = Self::lane(&arena.ground, turn, BEAM.0);
                    at.tile = from;
                    omen.reach = Reach::Lane {
                        along,
                        half: BEAM.1,
                    };
                    omen.left = (self.clock - BEAM_TURNS_FOR).max(0.0);
                }
            }
            if self.clock <= 0.0 {
                for arm in self.arms.drain(..) {
                    arena.commands.entity(arm).despawn();
                }
                self.clock = CALMS;
            }
            return;
        }
        if self.clock > 0.0 {
            return;
        }
        self.count += 1;
        self.turn = arena.run.rng.f32() * std::f32::consts::TAU;
        if self.count.is_multiple_of(2) {
            let arms = if pumps == PUMPS_ALL { 1 } else { 2 };
            for _ in 0..arms {
                let reach = Reach::Lane {
                    along: Vec2::X,
                    half: BEAM.1,
                };
                let arm = signals::mark(
                    &mut arena.commands,
                    &arena.art,
                    vessel_at(),
                    // It only shows. `harm` says whom it burns.
                    Omen {
                        reach,
                        left: BEAM_WARNS,
                        damage: 0.0,
                        push: 0.0,
                    },
                    Signal::Beam,
                );
                arena.commands.entity(arm).insert(Beam);
                light(&mut arena.commands, &arena.art, arm);
                self.arms.push(arm);
            }
            self.clock = BEAM_WARNS + BEAM_TURNS_FOR;
            arena.sounds(Cue::BoilerWarns, vessel_at());
        } else {
            let (left, far, half, damage) = STEAM;
            let jets = JETS - pumps;
            for jet in 0..jets {
                let turn = self.turn + std::f32::consts::TAU * jet as f32 / jets as f32;
                let (from, along) = Self::lane(&arena.ground, turn, far);
                let blow = Omen {
                    reach: Reach::Lane { along, half },
                    left,
                    damage,
                    push: 9.0,
                };
                let mark =
                    signals::mark(&mut arena.commands, &arena.art, from, blow, Signal::Steam);
                arena.commands.entity(mark).insert(Pressure);
            }
            self.clock = left + CALMS;
            arena.sounds(Cue::ValveOpens, vessel_at());
        }
    }
}

/// One of the sparks in the air over an arm of the beam.
#[derive(Component)]
pub struct BeamLamp {
    of: Entity,
    share: f32,
}

fn light(commands: &mut Commands, art: &Art, of: Entity) {
    const COUNT: usize = 30;
    for index in 0..COUNT {
        let share = index as f32 / (COUNT - 1) as f32;
        let lamp = (BeamLamp { of, share }, Pos::at(vessel_at(), 13.0));
        let looks = speck(art, Color::NONE, 3.0);
        let mut lamp = commands.spawn((AtStop, lamp, looks, Layer::NearSide));
        if index % 10 == 5 {
            lamp.insert((Soft, Glow::new(Vec3::new(1.0, 0.3, 0.2), 80.0, 0.0)));
        }
    }
}

/// Thin and dark red as long as it only warns. Only for the picture.
pub fn show_beam(
    mut commands: Commands,
    beams: Query<(&Omen, &Pos), (With<Beam>, Without<BeamLamp>)>,
    mut lamps: Query<(Entity, &BeamLamp, &mut Pos, &mut Sprite, Option<&mut Glow>)>,
) {
    for (entity, lamp, mut pos, mut sprite, glow) in &mut lamps {
        let Ok((omen, from)) = beams.get(lamp.of) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        let Reach::Lane { along, .. } = omen.reach else {
            continue;
        };
        pos.tile = from.tile + along * lamp.share;
        let burns = omen.left <= 0.0;
        let (color, size) = match burns {
            true => (Color::srgb(4.0, 1.5, 1.1), 5.0),
            false => (Color::srgb(1.3, 0.2, 0.15), 2.0),
        };
        if sprite.color != color {
            (sprite.color, sprite.custom_size) = (color, Some(Vec2::splat(size)));
        }
        if let Some(mut glow) = glow {
            glow.power = if burns { 1.9 } else { 0.4 };
        }
    }
}

/// Steam all along a lane.
fn blow(commands: &mut Commands, art: &Art, from: Vec2, along: Vec2) {
    for index in 0..14 {
        let far = (index as f32 + 0.5) / 14.0;
        let aside = along.normalize_or_zero().perp() * ((index * 5 % 7) as f32 / 3.0 - 1.0);
        let (mut sprite, anchor) = art.sprite(Look::Puff((index % 3) as u8));
        sprite.color = Color::srgb(1.0, 0.72, 0.62);
        commands.spawn((
            crate::InRun,
            AtStop,
            (sprite, anchor),
            Particle {
                drift: along * 0.25 + aside * 0.4,
                rise: 16.0,
                gravity: 0.0,
                left: 0.9,
            },
            Cloud {
                seconds: 0.9,
                from: Vec2::new(14.0, 10.0),
                to: Vec2::new(44.0, 30.0),
                alpha: 0.6,
            },
            Pos::at(from + along * far + aside * 0.5, 8.0),
            Layer::NearSide,
        ));
    }
}

const PUMPS_ALL: usize = 2;

/// One arm of the beam.
#[derive(Component)]
pub struct Beam;

/// Rods, pools and the vessel go on.
pub(in crate::bosses) fn live(
    mut arena: Arena,
    mut chance: ResMut<Chance>,
    marks: Query<(&Omen, &Pos, &Signal, Has<Sticks>), (Without<Beam>, Without<HotRod>)>,
    mut rods: Query<(Entity, &mut HotRod, &Pos, &mut Glow, &mut Omen), Without<Beam>>,
    mut holes: Query<(Entity, &mut Hole, &Pos), (Without<Stranger>, Without<Beam>)>,
    mut beams: Query<(&mut Omen, &mut Pos), (With<Beam>, Without<Player>, Without<HotRod>)>,
    mut vessel: Query<(Entity, &mut Vessel)>,
    mut strangers: Query<(&mut Stranger, &Pos), Without<Beam>>,
    beaten: Query<(Entity, &Pos), (With<Called>, Without<Stranger>, Without<Beam>)>,
) {
    let dt = arena.dt();
    if dt == 0.0 {
        return;
    }
    let mut lands = Vec::new();
    // What comes down in this step.
    for (omen, at, signal, sticks) in marks.iter().filter(|(omen, ..)| omen.left <= dt) {
        if sticks {
            lands.push(*at);
        }
        if let (Signal::Steam, Reach::Lane { along, .. }) = (signal, omen.reach) {
            blow(&mut arena.commands, &arena.art, at.tile, along);
        }
    }
    lands.sort_by(by_place);
    let left = BURNS_FOR[arena.run.station.cooling()];
    for at in lands {
        arena.commands.spawn((
            crate::InRun,
            AtStop,
            HotRod::new(left),
            HotRod::heat(),
            at,
            Layer::NearSide,
            arena.art.sprite(Look::Plant(Unit::HotRod)),
            Soft,
            Glow::new(HOT, 62.0, 1.7).flickers(0.12).lifted(14.0),
        ));
    }
    let mut broken = Vec::new();
    for (entity, mut rod, at, mut glow, mut omen) in &mut rods {
        rod.left -= dt;
        glow.power = 1.7 * (rod.left / 2.0).clamp(0.0, 1.0);
        omen.left = 0.7 * (rod.left / 2.0).clamp(0.0, 1.0);
        if rod.holds <= 0.0 {
            broken.push(*at);
        }
        if rod.holds <= 0.0 || rod.left <= 0.0 {
            arena.commands.entity(entity).despawn();
        }
    }
    broken.sort_by(by_place);
    for at in broken {
        let sparks = Color::srgb(2.8, 1.1, 0.25);
        spray(
            &mut arena.commands,
            &arena.art,
            at,
            Layer::NearSide,
            sparks,
            22,
        );
        arena.sounds(Cue::Breaks, at.tile);
        for (mut other, there) in &mut strangers {
            let is_near = there.tile.distance(at.tile) < BREAKS.1;
            if is_near && other.breed != Breed::Custodian && other.can_be_hurt() {
                let away = (there.tile - at.tile).normalize_or_zero();
                other.hurt(BREAKS.0, away * 6.0, false, None);
            }
        }
    }
    let mut out = Vec::new();
    for (entity, mut hole, at) in &mut holes {
        let puff = |left: f32| (left * 5.0).ceil();
        let before = hole.left;
        hole.left -= dt;
        if puff(before) != puff(hole.left) {
            let water = Color::srgb(0.3, 1.0, 1.8);
            spray(
                &mut arena.commands,
                &arena.art,
                *at,
                Layer::NearSide,
                water,
                7,
            );
            flash(&mut arena.commands, *at, BLUE, 70.0, 1.1, 0.25);
        }
        if hole.left <= 0.0 {
            arena.commands.entity(entity).despawn();
            out.push((*at, hole.count));
        }
    }
    out.sort_by(|a, b| by_place(&a.0, &b.0));
    for (at, count) in out {
        arena.sounds(Cue::Leaps, at.tile);
        for index in 0..count {
            let aside = Vec2::X * (index as f32 - 0.5 * (count - 1) as f32) * 0.7;
            let place = arena.ground.slide(at.tile, aside, false);
            let other = new_stranger(Breed::Crawler, false).hunt_at_once();
            spawn_stranger(&mut arena.commands, &arena.art, place, 0.0, other).insert((
                AtStop,
                Called,
                Glow::new(BLUE, 0.0, 0.0),
            ));
        }
    }
    let mut beaten: Vec<_> = beaten.iter().map(|(entity, at)| (entity, *at)).collect();
    beaten.sort_by(|a, b| by_place(&a.1, &b.1));
    for (entity, at) in beaten {
        arena.commands.entity(entity).remove::<Called>();
        let side = Some(Side::Snow);
        drop_loot(
            &mut arena.commands,
            &arena.art,
            &mut chance,
            Loot::Rounds,
            at.tile,
            side,
        );
    }
    for (entity, mut vessel) in &mut vessel {
        vessel.go_on(&mut arena, &mut beams, dt);
        if arena.run.ending.is_some() {
            for arm in vessel.arms.drain(..) {
                arena.commands.entity(arm).despawn();
            }
            arena.commands.entity(entity).despawn();
        }
    }
}

/// Nobody stands inside the machine. Whom it runs over, whom the beam meets, and who stands too close to a rod. The bar does to a
/// rod what bullets do.
pub(in crate::bosses) fn harm(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    (mut cues, mut cues_there): (MessageWriter<By>, MessageWriter<CueAt>),
    bosses: Query<(&Stranger, &Bout, &Pos), Without<Player>>,
    beams: Query<(&Omen, &Pos), (With<Beam>, Without<Player>)>,
    mut rods: Query<(&mut HotRod, &Pos), Without<Player>>,
    mut players: Query<(&mut Player, &mut Pos)>,
) {
    /// Tiles from its middle to its legs.
    const BODY: f32 = 1.25;
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || run.ending.is_some() {
        return;
    }
    let stands = bosses
        .iter()
        .find(|(boss, ..)| boss.breed == Breed::Custodian && boss.can_be_hurt());
    // An arm that still warns has time left.
    let mut arms: Vec<_> = beams.iter().filter(|(it, _)| it.left <= 0.0).collect();
    arms.sort_by(|a, b| by_place(a.1, b.1));
    if stands.is_none() && arms.is_empty() && rods.is_empty() {
        return;
    }
    let turn = run.turn();
    let mut people: Vec<_> = players.iter_mut().collect();
    people.sort_by_key(|(player, _)| player.who);
    for (mut player, mut at) in people {
        if player.aboard {
            continue;
        }
        run.turn_to(player.who);
        let mut blow = None;
        if let Some((boss, bout, from)) = stands {
            let away = at.tile - from.tile;
            let aside = boss.facing.perp();
            let side = if away.dot(aside) < 0.0 { -aside } else { aside };
            let is_met = rams(bout);
            if from.height < 20.0 && away.length() < BODY {
                let out = if is_met {
                    side
                } else {
                    away.normalize_or(side)
                };
                let step = out * (BODY - away.length()).min(0.3);
                at.tile = ground.slide(at.tile, step, false);
            }
            // No further to the side than the mark on the floor.
            let is_before = away.dot(boss.facing) > 0.0 && away.dot(aside).abs() <= RAM.1;
            if is_met && is_before && away.length() < 1.45 {
                blow = Some((24.0, (side + boss.facing * 0.5) * 11.0));
            }
        }
        for (arm, from) in &arms {
            if arm.reach.holds(from.tile, at.tile) && ground.is_clear(from.tile, at.tile) {
                let out = (at.tile - from.tile).normalize_or(Vec2::Y);
                blow = blow.or(Some((BEAM.2, out * 7.0)));
            }
        }
        if let Some((damage, push)) = blow {
            hurt(
                &mut commands,
                &art,
                &mut run,
                &mut player,
                &mut effects,
                &mut say,
                &mut cues,
                *at,
                (damage, Toll::Strangers),
                push,
            );
        }
        let mut heat: f32 = 0.0;
        for (mut rod, there) in &mut rods {
            let far = there.tile.distance(at.tile);
            // Weaker towards the edge, and gone with the rod.
            heat = heat.max(ops::sqrt((1.0 - far / HEAT).max(0.0)) * rod.left.min(1.0));
            if player.swing == SWING_SECONDS && swing_reaches(at.tile, player.facing, there.tile) {
                rod.holds -= run.blow();
                cues_there.write(Cue::HitsIron.at(there.tile));
            }
        }
        if heat > 0.0 && !player.is_dashing() && run.me.fallen.is_none() {
            run.lose(BURNS * heat * dt, Toll::Strangers);
        }
    }
    run.turn_to(turn);
}
