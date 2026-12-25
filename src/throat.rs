//! A tunnel that does not end. The same piece of it comes by again and again, and with it somebody who
//! stands there with a lamp, each time a step closer to the side door. The way to the next stop does not
//! get shorter meanwhile, and the fire burns on. It lives on being run away from: the faster the train,
//! the sooner it is aboard. A train that crawls or stands leaves it behind.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, creatures::Guise, figures::Pose, models::FLOOR},
    body::{Stance, spawn_above},
    effects::{Effects, Say},
    fire::Notch,
    haunt::Intruder,
    iso::{Layer, Nudge, Pos},
    journey::{Motion, TUNNEL_LENGTH},
    lamps::Soft,
    loot::{Chance, drop_loot},
    player::{Player, direction_index},
    run::{Journey, Loot, Run},
    sound::{Cue, CueAt},
    strangers::{Breed, INSIDE_THE_DOOR, new_stranger, spawn_stranger},
    view::{Glow, Halo},
};

/// Tiles after which the walls look the same again, and after which it comes by again.
const WALLS_REPEAT: f32 = 16.0;
const COMES_BY_EVERY: f32 = 3.0 * WALLS_REPEAT;
/// Where it stands beside the track, from the wall of the tunnel to the step under the side door.
const STANDS_AT: [f32; 5] = [5.95, 5.6, 5.25, 4.9, 4.55];
/// Steps that it falls behind each time a slow train passes it.
const FALLS_BEHIND: usize = 2;
/// Slower than this a train stands, and after so many seconds that counts like passing it slowly.
const STANDS: f32 = 0.6;
const LETS_GO_AFTER: f32 = 4.0;
const EMBERS: usize = 4;
/// Rides between two of them.
const RESTS_FOR: u32 = 4;
const LAMP: Vec3 = Vec3::new(0.72, 0.95, 0.8);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Throat {
    /// Which of the places it has got to.
    step: usize,
    /// Where it is along the train.
    y: f32,
    has_been_by: bool,
    has_fallen_behind: bool,
    /// Seconds for which the train has stood.
    stood: f32,
}

impl Run {
    /// Whether the tunnel in which the train is now may be one of these.
    pub fn can_be_swallowed(&self) -> bool {
        let has_rested = self
            .swallowed_on
            .is_none_or(|trip| self.trips >= trip + RESTS_FOR);
        let is_fought = matches!(self.intruder, Some(Intruder::Loose { .. }));
        self.trips > 4 && has_rested && !is_fought
    }

    pub fn swallow(&mut self) {
        self.swallowed_on = Some(self.trips);
        self.throat = Some(Throat {
            step: 0,
            // It is seen for the first time when it comes round.
            y: -COMES_BY_EVERY / 2.0,
            has_been_by: false,
            has_fallen_behind: false,
            stood: 0.0,
        });
    }
}

/// What the next round through the same walls does.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Round {
    Closer,
    Behind,
    LetsGo,
    Boards,
}

impl Throat {
    fn pass(&mut self, is_slow: bool) -> Round {
        if is_slow {
            if self.step == 0 {
                return Round::LetsGo;
            }
            self.step = self.step.saturating_sub(FALLS_BEHIND);
            return Round::Behind;
        }
        self.step += 1;
        match self.step < STANDS_AT.len() {
            true => Round::Closer,
            false => Round::Boards,
        }
    }
}

/// The one with the lamp.
#[derive(Component)]
pub struct Lampbearer;

pub fn go_round(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<&Pos, With<Player>>,
) {
    let Some(mut throat) = run.throat else {
        return;
    };
    let mouth = motion.tunnel.filter(|_| {
        // Whatever else ends a ride ends this too.
        matches!(run.journey, Journey::Leg { .. }) && run.rival.phase.is_none()
    });
    let (Some(mut mouth), dt) = (mouth, time.delta_secs()) else {
        run.throat = None;
        return;
    };
    if dt == 0.0 {
        return;
    }
    // In the middle of everybody, so that none of them sees an end of it. Three numbers do not always
    // add up to the same in another order.
    let mut along: Vec<f32> = players.iter().map(|at| at.tile.y).collect();
    along.sort_by(f32::total_cmp);
    let here = along.iter().sum::<f32>() / along.len().max(1) as f32;
    while mouth > here + (TUNNEL_LENGTH + WALLS_REPEAT) / 2.0 {
        mouth -= WALLS_REPEAT;
    }
    motion.tunnel = Some(mouth);

    let before = throat.y;
    throat.y += motion.moved;
    let at = |throat: &Throat| Vec2::new(STANDS_AT[throat.step.min(4)], throat.y);
    if before < here && throat.y >= here {
        cues.write(CueAt {
            cue: Cue::LampPasses,
            tile: at(&throat),
        });
        if throat.step + 1 == STANDS_AT.len() {
            // It reaches for the door.
            cues.write(CueAt {
                cue: Cue::Knocks,
                tile: at(&throat),
            });
            effects.jolt(3.0);
        }
        if throat.step == 1 && !throat.has_been_by {
            throat.has_been_by = true;
            say.write(Say::new("That lamp again. You are not getting anywhere."));
        }
    }
    let is_standing = motion.speed < STANDS;
    throat.stood = if is_standing { throat.stood + dt } else { 0.0 };
    let is_round = throat.y > here + COMES_BY_EVERY / 2.0;
    if is_round {
        throat.y -= COMES_BY_EVERY;
    }
    if !is_round && throat.stood < LETS_GO_AFTER {
        run.throat = Some(throat);
        return;
    }
    throat.stood = 0.0;
    let is_slow = is_standing || run.fire.notch == Notch::Low;
    match throat.pass(is_slow) {
        Round::Closer => {}
        Round::Behind if !throat.has_fallen_behind => {
            throat.has_fallen_behind = true;
            say.write(Say::new("Slower. It falls behind."));
        }
        Round::Behind => {}
        Round::LetsGo => {
            run.throat = None;
            effects.flicker = 0.5;
            say.write(Say::new("The tunnel lets go of the train."));
            cues.write(CueAt {
                cue: Cue::ThroatOpens,
                tile: INSIDE_THE_DOOR,
            });
            for _ in 0..EMBERS {
                let to = INSIDE_THE_DOOR;
                drop_loot(&mut commands, &art, &mut chance, Loot::Ember, to, None);
            }
            return;
        }
        Round::Boards => {
            run.throat = None;
            effects.flicker = 1.6;
            effects.jolt(7.0);
            say.write(Say::new("The lamp is out. The side door was open."));
            cues.write(CueAt {
                cue: Cue::DoorGives,
                tile: INSIDE_THE_DOOR,
            });
            let double = new_stranger(Breed::Double, true);
            spawn_stranger(&mut commands, &art, INSIDE_THE_DOOR, FLOOR, double);
            return;
        }
    }
    run.throat = Some(throat);
}

/// It turns its head after the train and holds the lamp out to it.
pub fn show_the_lamp(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut bearers: Query<(Entity, &mut Pos, Option<&mut Stance>), With<Lampbearer>>,
) {
    let Some(throat) = run.throat else {
        for (entity, ..) in &bearers {
            commands.entity(entity).despawn();
        }
        return;
    };
    let tile = Vec2::new(STANDS_AT[throat.step.min(4)], throat.y);
    let looks_at = (Vec2::new(2.0, 7.0) - tile).normalize_or(Vec2::NEG_X);
    let facing = direction_index(looks_at);
    let body = Pos { tile, height: 0.0 };
    let lamp = Pos {
        tile: tile + looks_at * 0.3 + Vec2::Y * 0.35,
        height: 13.0,
    };
    for (_, mut pos, stance) in &mut bearers {
        *pos = if stance.is_some() { body } else { lamp };
        if let Some(mut stance) = stance {
            (stance.way, stance.facing) = (facing, facing);
        }
    }
    if !bearers.is_empty() {
        return;
    }
    let stance = Stance {
        guise: Some(Guise::Double),
        way: facing,
        facing,
        pose: Pose::Reaches,
        ..Stance::of(run.skins[0])
    };
    let bearer = (crate::InRun, Lampbearer, body, Layer::NearSide);
    let bearer = commands.spawn((bearer, stance, art.sprite(Look::Dot))).id();
    spawn_above(&mut commands, &art, bearer);
    commands.spawn((
        crate::InRun,
        Lampbearer,
        lamp,
        Layer::NearSide,
        Nudge(0.8),
        art.sprite(Look::Lantern),
        Soft,
        Glow {
            color: LAMP,
            radius: 110.0,
            power: 1.2,
            flicker: 0.1,
            lift: 6.0,
            in_train: false,
            halo: Some(Halo {
                radius: 13.0,
                power: 0.5,
                lift: 6.0,
            }),
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn throat() -> Throat {
        let mut run = Run::new(1, crate::legacy::Legacy::default());
        run.swallow();
        run.throat.unwrap()
    }

    #[test]
    fn whoever_drives_on_has_it_aboard_and_whoever_slows_down_is_let_go() {
        let mut fast = throat();
        let rounds: Vec<Round> = (0..5).map(|_| fast.pass(false)).collect();
        assert_eq!(rounds[4], Round::Boards);
        assert!(rounds[..4].iter().all(|round| *round == Round::Closer));

        // Even when it stands right in front of the door.
        let mut slow = throat();
        (0..4).for_each(|_| assert_eq!(slow.pass(false), Round::Closer));
        assert_eq!(slow.pass(true), Round::Behind);
        assert_eq!(slow.pass(true), Round::Behind);
        assert_eq!(slow.pass(true), Round::LetsGo);
    }
}
