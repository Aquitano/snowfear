//! What several of the big ones do: pick somebody, run in a line, and send something along the ground.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{Bout, Omen, Reach, omen};
use crate::{
    art::Art,
    effects::{Effects, Particle, speck},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    player::Player,
    run::Run,
    sound::{Cue, CueAt},
    strangers::Stranger,
};

/// How far away somebody wakes it, and how far away they have to be for it to give up.
const NOTICES: f32 = 10.0;
const GIVES_UP: f32 = 18.0;
/// A lane comes down piece by piece, each of them so long.
const PIECE: f32 = 1.2;

/// What a move needs of the world.
#[derive(SystemParam)]
pub struct Arena<'w, 's> {
    pub commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    pub art: Res<'w, Art>,
    pub ground: ResMut<'w, Ground>,
    pub run: ResMut<'w, Run>,
    pub effects: ResMut<'w, Effects>,
    cues: MessageWriter<'w, CueAt>,
    players: Query<'w, 's, (&'static Player, &'static Pos), Without<Stranger>>,
}

/// Something that goes along the ground, or whoever does.
#[derive(Clone, Copy)]
pub struct Sweep {
    pub from: Vec2,
    pub to: Vec2,
    pub half: f32,
    /// Seconds until it starts, and tiles per second from then on.
    pub starts_in: f32,
    pub speed: f32,
    pub damage: f32,
}

impl Sweep {
    pub fn seconds(&self) -> f32 {
        self.from.distance(self.to) / self.speed
    }
}

impl Bout {
    /// Step zero is the wait before a move. Keep a distant shooter in the
    /// rotation through the wind-up and the move, until the next wait.
    pub(super) fn target(
        &mut self,
        boss: &Stranger,
        people: &[(usize, Vec2)],
        from: Vec2,
        sight: f32,
    ) -> Option<Vec2> {
        let attacking = self.step != 0;
        let shooter = if boss.is_struck_now() {
            boss.struck_by.filter(|who| {
                people
                    .iter()
                    .any(|(seat, at)| seat == who && at.distance(from) >= sight)
            })
        } else {
            self.reply.and_then(|(who, started)| {
                let outside = people.iter().any(|&(seat, _)| seat == who);
                (outside && (!started || attacking)).then_some(who)
            })
        };
        self.reply = shooter.map(|who| (who, attacking));
        pick(people, from, sight, self.count, shooter)
    }
}

/// Everybody in reach in turn, so that nobody has it to themselves.
fn pick(
    people: &[(usize, Vec2)],
    from: Vec2,
    sight: f32,
    turn: u32,
    shooter: Option<usize>,
) -> Option<Vec2> {
    let near = people
        .iter()
        .filter(|(who, at)| at.distance(from) < sight || Some(*who) == shooter);
    let next = turn as usize % near.clone().count().max(1);
    near.map(|(_, at)| *at).nth(next)
}

impl Arena<'_, '_> {
    pub fn dt(&self) -> f32 {
        self.time.delta_secs().min(0.05)
    }

    pub fn sounds(&mut self, cue: Cue, at: Vec2) {
        self.cues.write(cue.at(at));
    }

    pub(super) fn prey(&self, from: Vec2, bout: &mut Bout, boss: &Stranger) -> Option<Vec2> {
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        let sight = if is_fighting { GIVES_UP } else { NOTICES };
        bout.target(boss, &self.people(), from, sight)
    }

    pub fn guard_prey(&self, from: Vec2, turn: u32) -> Option<Vec2> {
        pick(&self.people(), from, GIVES_UP, turn, None)
    }

    /// Everybody who stands outside, by their seats.
    pub fn people(&self) -> Vec<(usize, Vec2)> {
        let mut people: Vec<_> = self
            .players
            .iter()
            .filter(|(player, _)| {
                let person = self.run.person(player.who);
                !player.aboard && person.is_some_and(|it| it.fallen.is_none())
            })
            .map(|(player, at)| (player.who, at.tile))
            .collect();
        people.sort_by_key(|(who, _)| *who);
        people
    }

    pub fn omen(&mut self, at: Vec2, reach: Reach, left: f32, damage: f32) {
        let push = 6.0;
        omen(
            &mut self.commands,
            &self.art,
            at,
            Omen {
                reach,
                left,
                damage,
                push,
            },
        );
    }

    /// Announces the whole lane at once. The blow then goes along it as fast as what is on it.
    pub fn sweep(&mut self, sweep: Sweep) {
        let way = sweep.to - sweep.from;
        let count = (way.length() / PIECE).ceil().max(1.0);
        for index in 0..count as u32 {
            let along = way / count;
            let left = sweep.starts_in + sweep.seconds() * (index as f32 + 0.5) / count;
            let reach = Reach::Lane {
                along,
                half: sweep.half,
            };
            self.omen(sweep.from + along * index as f32, reach, left, sweep.damage);
        }
    }

    /// What one sees fly along a lane: a cross of sparks.
    pub fn hurl(&mut self, sweep: Sweep, color: Color) {
        let way = (sweep.to - sweep.from).normalize_or_zero();
        let arms = [Vec2::ZERO, way, -way, way.perp(), -way.perp()];
        for (index, arm) in arms.into_iter().enumerate() {
            for far in [0.22, 0.42] {
                self.commands.spawn((
                    speck(&self.art, color, if index == 0 { 6.0 } else { 4.0 }),
                    Particle {
                        drift: way * sweep.speed,
                        rise: 0.0,
                        gravity: 0.0,
                        left: sweep.seconds(),
                    },
                    Pos::at(sweep.from + arm * far, 12.0),
                    Layer::NearSide,
                    Nudge(1.0),
                ));
            }
        }
    }
}

/// How far a body gets that runs straight on, and the place in its way that ends the run, if one does.
pub fn run_out(
    ground: &Ground,
    from: Vec2,
    way: Vec2,
    far: f32,
    ends_it: &[Vec2],
) -> (Vec2, Option<Vec2>) {
    const STEP: f32 = 0.2;
    let mut at = from;
    for _ in 0..(far / STEP) as u32 {
        let met = ends_it.iter().find(|place| {
            let away = **place - at;
            (0.0..0.9).contains(&away.dot(way)) && away.perp_dot(way).abs() < 0.85
        });
        if met.is_some() {
            return (at, met.copied());
        }
        let next = ground.slide(at, way * STEP, false);
        if next.distance(at) < STEP * 0.6 {
            break;
        }
        at = next;
    }
    (at, None)
}
