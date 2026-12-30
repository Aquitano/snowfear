//! `Breed::Drifter`. The driving snow hides it: one sees its breath and its tracks, and a red glint when
//! it takes aim. Then it fires once and lets the wind carry it off to somewhere else.

use bevy::prelude::*;

use crate::{
    arms::{Gun, spawn_nail},
    art::{
        Art,
        creatures::{Act, Creature, Creatures},
    },
    body::ahead_at,
    effects::{Cloud, Particle, flash, speck},
    ground::Ground,
    iso::{Nudge, Pos, by_place},
    player::{Player, direction_index},
    run::Run,
    sound::{Cue, CueAt},
    strangers::{Breed, Stranger},
};

/// It fires from this close, in tiles, and gets away from whoever comes closer than the second.
const FIRES_FROM: f32 = 7.5;
const TOO_CLOSE: f32 = 3.0;
/// Seconds of warning, on its way with the wind, and until it aims again.
const AIMS: f32 = 0.85;
const LEAVES: f32 = 1.6;
const RESTS: f32 = 1.6;
const DAMAGE: f32 = 10.0;
/// Where the wind of the waste goes, and how fast it carries somebody.
const WIND: Vec2 = Vec2::new(0.45, 0.9);
const CARRIED: f32 = 4.6;
/// The share of that which is enough to go on.
const GETS_ON: f32 = 0.2;
/// Seconds from one breath to the next.
const BREATHES: f32 = 1.1;

#[derive(Default, Clone, Copy, PartialEq)]
enum Step {
    #[default]
    Comes,
    Aims,
    Leaves(Vec2),
}

#[derive(Component, Default)]
pub struct Drift {
    step: Step,
    clock: f32,
    breath: f32,
}

pub(super) fn act(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    creatures: Res<Creatures>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    mut drifters: Query<(Entity, &mut Stranger, &mut Pos, Option<&mut Drift>), Without<Player>>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || !run.is_docked() {
        return;
    }
    let turn = run.turn();
    let mut people = Vec::new();
    for (player, at) in &players {
        run.turn_to(player.who);
        if run.me.fallen.is_none() && player.leap.is_none() {
            people.push((player.who, player.aboard, at.tile));
        }
    }
    run.turn_to(turn);
    people.sort_by_key(|(who, ..)| *who);
    let mut shots = Vec::new();
    for (entity, mut other, mut pos, drift) in &mut drifters {
        if other.breed != Breed::Drifter || other.health() <= 0.0 {
            continue;
        }
        let Some(mut drift) = drift else {
            commands.entity(entity).insert(Drift::default());
            continue;
        };
        drift.breath -= dt;
        if drift.breath <= 0.0 {
            drift.breath = BREATHES;
            breathe(&mut commands, &art, &other, *pos);
        }
        drift.clock -= dt;
        if !other.is_steady() {
            // A hit spoils its aim.
            (drift.step, drift.clock) = (Step::Comes, RESTS * 0.5);
            continue;
        }
        let near = people
            .iter()
            .filter(|(_, aboard, at)| *aboard == other.aboard && ground.is_clear(pos.tile, *at))
            .map(|(.., at)| *at)
            .min_by(|a, b| a.distance(pos.tile).total_cmp(&b.distance(pos.tile)));
        let is_due = drift.clock <= 0.0;
        match drift.step {
            Step::Comes => {
                let Some(at) = near.filter(|at| at.distance(pos.tile) < FIRES_FROM) else {
                    continue;
                };
                other.rouse();
                other.facing = (at - pos.tile).normalize_or(Vec2::Y);
                let way = leaves(other.facing);
                // In a corner it stays and aims, or it would turn around in every step.
                let carried = way * CARRIED * dt;
                let there = ground.slide(pos.tile, carried, other.aboard);
                let is_free = (there - pos.tile).dot(way) >= CARRIED * dt * GETS_ON;
                if at.distance(pos.tile) < TOO_CLOSE && !is_due && is_free {
                    (drift.step, drift.clock) = (Step::Leaves(way), LEAVES * 0.5);
                } else if is_due {
                    (drift.step, drift.clock) = (Step::Aims, AIMS);
                    let glint = Vec3::new(1.0, 0.25, 0.1);
                    let eye = Pos::at(pos.tile, pos.height + 26.0);
                    flash(&mut commands, eye, glint, 60.0, 2.2, AIMS);
                    cues.write(Cue::Loads.at(pos.tile));
                } else {
                    other.perform_as(Act::Idle, 0.1);
                }
            }
            Step::Aims => {
                other.perform_as(Act::Wind, 0.1);
                // In the last moment it no longer turns, so that one can step aside.
                if let Some(at) = near.filter(|_| drift.clock > 0.2) {
                    other.facing = (at - pos.tile).normalize_or(Vec2::Y);
                }
                if is_due {
                    let way = other.facing;
                    if near.is_some() {
                        shots.push((*pos, way));
                    }
                    (drift.step, drift.clock) = (Step::Leaves(leaves(way)), LEAVES);
                }
            }
            Step::Leaves(way) => {
                other.perform_as(Act::Walk, 0.1);
                let got = other.slip(&ground, &mut pos, way * CARRIED * dt);
                if is_due || got < CARRIED * dt * GETS_ON {
                    (drift.step, drift.clock) = (Step::Comes, RESTS);
                } else {
                    other.facing = way;
                }
            }
        }
    }
    shots.sort_by(|a, b| by_place(&a.0, &b.0));
    for (at, way) in shots {
        let muzzle = creatures.muzzle(Creature::Drifter, direction_index(way));
        let muzzle = ahead_at(muzzle, at, way);
        spawn_nail(&mut commands, &art, at.tile, muzzle, way, DAMAGE);
        flash(
            &mut commands,
            muzzle,
            Vec3::new(1.0, 0.4, 0.2),
            110.0,
            1.6,
            0.08,
        );
        cues.write(Cue::Shot(Gun::Longarm).at(at.tile));
    }
}

/// With the wind, and away from whoever it has fired at.
fn leaves(towards: Vec2) -> Vec2 {
    let wind = WIND.normalize();
    // Into the arms of somebody it does not let itself be carried.
    let aside = towards.perp() * towards.perp().dot(wind).signum();
    let way = if wind.dot(towards) > 0.3 { aside } else { wind };
    (way - towards * 0.3).normalize_or(wind)
}

/// The one thing that the snow does not hide.
fn breathe(commands: &mut Commands, art: &Art, other: &Stranger, at: Pos) {
    let seconds = 0.9;
    let ahead = other.facing.normalize_or_zero();
    for puff in 0..3 {
        commands.spawn((
            speck(art, Color::srgb(0.95, 0.98, 1.0), 3.0),
            Particle {
                drift: ahead * (0.5 + puff as f32 * 0.25),
                rise: 10.0,
                gravity: 0.0,
                left: seconds,
            },
            Cloud {
                seconds,
                from: Vec2::splat(3.0),
                to: Vec2::splat(9.0),
                alpha: 0.75,
            },
            Pos::at(at.tile + ahead * 0.35, at.height + 34.0),
            crate::iso::Layer::NearSide,
            Nudge(1.0),
        ));
    }
}
