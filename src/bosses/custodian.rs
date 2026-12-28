//! The crane keeps trying to put the fuel back. It sights along its grab rails,
//! pressurises two concentric cooling mains and drops rods through the service deck.
//! Its sight never follows a player once the marks are down.

use bevy::prelude::*;

use super::{
    Bout, Omen, Reach,
    foundry::free_way,
    moves::Arena,
    signals::{self, Signal},
};
use crate::{
    art::creatures::Act,
    effects::{Say, flash, spray},
    iso::{Layer, Pos},
    sound::Cue,
    strangers::{Breed, Stranger},
};

const START: u8 = 0;
const TRACK: u8 = 1;
const SIGHT: u8 = 2;
const QUENCH: u8 = 3;
const RODS: u8 = 4;
const VENT: u8 = 5;
pub const HOT: f32 = 0.5;

/// Strikes that stop at steel. Steam is blocked by the vessel, exchangers and
/// doors, including one that a second player shut after the warning appeared.
#[derive(Component)]
pub struct Pressure;

/// Drive the machinery and the light from the same wind-up that determines
/// where the strike lands. A hit should never hide the moving parts.
pub fn rig(bout: &Bout) -> Option<crate::art::custodian::Frame> {
    use crate::art::custodian::Frame;
    match bout.step {
        SIGHT => Some(Frame::Brace),
        QUENCH => Some(Frame::Pressure),
        RODS => Some(Frame::Rods),
        VENT => Some(Frame::Vent),
        _ => None,
    }
}

pub fn status(bout: &Bout) -> (&'static str, bool) {
    let label = match bout.step {
        START => "STARTING",
        SIGHT => "RAILS",
        QUENCH => "PRESSURE",
        RODS => "RODS",
        VENT => "VENTING",
        _ if bout.phase > 0 => "OVERHEAT",
        _ => "TRACKING",
    };
    (label, bout.step == VENT)
}

fn warn(arena: &mut Arena, at: Vec2, reach: Reach, left: f32, damage: f32) {
    let hit = Omen {
        reach,
        left,
        damage,
        push: 7.,
    };
    let style = match reach {
        Reach::Lane { .. } => Signal::Rail,
        Reach::Circle(_) => Signal::Plunger,
        Reach::Ring(..) => Signal::Wave,
    };
    let entity = signals::mark(&mut arena.commands, &arena.art, at, hit, style);
    if style != Signal::Plunger {
        arena.commands.entity(entity).insert(Pressure);
    }
}

fn rails(arena: &mut Arena, at: Vec2, target: Vec2, hot: bool) -> f32 {
    let way = (target - at).normalize_or(Vec2::X);
    let time = if hot { 1.0 } else { 1.35 };
    let pattern: &[f32] = if hot { &[-0.52, 0., 0.52] } else { &[0.] };
    for &offset in pattern {
        let angle = (way + way.perp() * offset).normalize_or(way);
        let along = angle * free_way(&arena.ground, at, angle, 13.);
        let half = if hot { 0.52 } else { 0.85 };
        warn(arena, at, Reach::Lane { along, half }, time, 18.);
    }
    time
}

fn pressure(arena: &mut Arena, at: Vec2, hot: bool) -> f32 {
    let first = if hot { 1.0 } else { 1.2 };
    warn(arena, at, Reach::Ring(1.6, 3.8), first, 15.);
    warn(arena, at, Reach::Ring(4.2, 6.6), first + 0.85, 15.);
    if hot && arena.run.station.cooling() < 2 {
        warn(arena, at, Reach::Ring(7.0, 9.0), first + 1.6, 14.);
        first + 1.6
    } else {
        first + 0.85
    }
}

fn drop_rods(arena: &mut Arena, target: Vec2, hot: bool) -> f32 {
    // They drop vertically. The marks are centred where the crew stood and
    // move out along the two axes of the floor, leaving the diagonals clear.
    let first = if hot { 0.9 } else { 1.15 };
    warn(arena, target, Reach::Circle(1.7), first, 16.);
    for side in [-1., 1.] {
        for axis in [Vec2::X, Vec2::Y] {
            let at = target + axis * (3.4 * side);
            if arena.ground.is_open(at.floor().as_ivec2(), false)
                && arena.ground.is_clear(target, at)
            {
                warn(arena, at, Reach::Circle(1.38), first + 0.45, 14.);
            }
        }
    }
    first + 0.45
}

fn vent(arena: &mut Arena, at: Pos, bout: &mut Bout) {
    bout.step = VENT;
    bout.clock = match arena.run.station.cooling() {
        2 => 3.2,
        1 => 2.15,
        _ => 1.55,
    };
    arena.sounds(Cue::BoilerVents, at.tile);
    let at = Pos::at(at.tile, 40.);
    flash(
        &mut arena.commands,
        at,
        Vec3::new(0.22, 0.75, 1.),
        118.,
        2.8,
        0.6,
    );
    spray(
        &mut arena.commands,
        &arena.art,
        at,
        Layer::NearSide,
        Color::srgb(0.4, 1.4, 2.),
        24,
    );
}

pub(super) fn fight(
    mut arena: Arena,
    mut say: MessageWriter<Say>,
    mut bosses: Query<(&mut Stranger, &mut Pos, &mut Bout)>,
) {
    let Some((mut boss, mut at, mut bout)) = bosses
        .iter_mut()
        .find(|(it, _, _)| it.breed == Breed::Custodian && it.can_be_hurt())
    else {
        return;
    };
    if !arena.run.is_docked() {
        return;
    }
    let dt = arena.dt();
    if dt == 0. {
        return;
    }
    let hot = boss.health_share() <= HOT;
    if hot && bout.phase == 0 {
        bout.phase = 1;
        say.write(Say::new(
            "Overheating. The next rail shot will split in three.",
        ));
        arena.sounds(Cue::BoilerWarns, at.tile);
        arena.effects.jolt(3.);
    }
    bout.clock -= dt;
    let over = bout.clock <= 0.;
    let normal = if hot { 0.95 } else { 1.0 };
    boss.set_boss_resistance(normal);
    match bout.step {
        START => {
            arena.sounds(Cue::FrameRattles, at.tile);
            boss.perform_as(Act::Idle, 0.1);
            // Time to drop the case and take the weapon back in hand.
            bout.step = TRACK;
            bout.clock = 2.25;
        }
        TRACK => {
            let Some(prey) = arena.prey(at.tile, bout.count, true) else {
                boss.perform_as(Act::Idle, 0.1);
                return;
            };
            let away = prey - at.tile;
            let clear = arena.ground.is_clear(at.tile, prey);
            if away.length() > 5.2 || !clear {
                boss.go_to(
                    &arena.ground,
                    &mut at,
                    prey,
                    if hot { 3.8 } else { 2.65 },
                    dt,
                );
                boss.perform_as(Act::Walk, 0.1);
            } else {
                boss.facing = away.normalize_or(Vec2::Y);
                boss.perform_as(Act::Idle, 0.1);
            }
            if !over || !clear || away.length() > 9.5 {
                return;
            }
            bout.aim = prey;
            boss.facing = (prey - at.tile).normalize_or(Vec2::Y);
            boss.perform_as(Act::Wind, 0.1);
            arena.sounds(Cue::WheelTurns, at.tile);
            let (step, time) = match bout.count % 3 {
                0 => (SIGHT, rails(&mut arena, at.tile, prey, hot)),
                1 => (QUENCH, pressure(&mut arena, at.tile, hot)),
                _ => (RODS, drop_rods(&mut arena, prey, hot)),
            };
            bout.count += 1;
            bout.step = step;
            bout.clock = time;
        }
        SIGHT | QUENCH | RODS if over => {
            arena.sounds(
                if bout.step == SIGHT {
                    Cue::Boom
                } else {
                    Cue::HitsIron
                },
                at.tile,
            );
            arena.effects.jolt(4.);
            vent(&mut arena, *at, &mut bout);
            boss.perform_as(Act::Reel, 0.1);
            boss.set_boss_resistance(1.65);
        }
        VENT if over => {
            bout.step = TRACK;
            bout.clock = if hot { 0.85 } else { 1.5 };
            boss.perform_as(Act::Idle, 0.1);
        }
        VENT => {
            boss.set_boss_resistance(1.65);
            boss.perform_as(Act::Reel, 0.1);
        }
        _ => boss.perform_as(Act::Wind, 0.1),
    }
}
