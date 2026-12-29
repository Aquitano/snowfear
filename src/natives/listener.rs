//! `Breed::Listener`. It sees nothing. It goes to where something was loud and strikes at that ground,
//! whoever stands there. So one goes quietly in the city: a few steps, a pause, and a few more. Whoever
//! has to shoot does it, and is somewhere else when it comes.

use bevy::prelude::*;

use crate::{
    art::{Art, creatures::Act},
    bosses::{Omen, Reach, omen},
    effects::{Say, ring},
    flare::BurningFlare,
    ground::Ground,
    iso::{Born, Layer, Pos, by_place, by_turn},
    player::Player,
    run::{Run, SEATS},
    sound::{Cue, CueAt},
    strangers::{Breed, OPENS_FOR, Stranger},
};

/// How far one hears a shot, a blow or a dash, somebody who runs, and a flare that burns, in tiles.
const SHOT_REACHES: f32 = 15.0;
const BLOW_REACHES: f32 = 8.0;
const STEPS_REACH: f32 = 6.0;
const FLARE_REACHES: f32 = 9.0;
/// Seconds of walking without a pause until the steps are loud, and how much faster a pause makes up for it.
const RUNS_AFTER: f32 = 0.9;
const PAUSE_COUNTS: f32 = 2.5;
/// One sees every so often that the steps are loud.
const SHOWS_EVERY: f32 = 0.32;
/// Tiles a second: faster than anybody walks, and slower than a dash.
const CHARGES: f32 = 5.2;
const STROLLS: f32 = 0.9;
/// Closer than this it feels that somebody is there.
const FEELS: f32 = 0.75;
/// Tiles from the noise at which it strikes, what it strikes, and the seconds of warning.
const STRIKES_FROM: f32 = 0.9;
const STRIKES: f32 = 1.45;
const WARNS: f32 = 0.62;
const DAMAGE: f32 = 18.0;
/// Seconds it pricks up its ears, looks for the noise at most, and listens after a blow.
const PRICKS: f32 = 0.4;
const SEARCHES: f32 = 4.5;
const LISTENS: f32 = 2.4;
/// After a blow it hears nothing for so long, which is the time to hit it.
const DEAF: f32 = 0.9;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Doing {
    #[default]
    Stands,
    Strolls,
    Pricks,
    Goes,
    Winds,
    Strikes,
    Listens,
}

/// What a listener is after.
#[derive(Component, Default)]
pub struct Ears {
    doing: Doing,
    /// Seconds until it does something else.
    left: f32,
    /// Where the noise was, or where it strolls to.
    goal: Vec2,
    /// The blow it winds up for.
    blow: Option<Entity>,
}

impl Ears {
    fn begin(&mut self, doing: Doing, left: f32) {
        (self.doing, self.left) = (doing, left);
    }
}

impl Run {
    /// Whether somebody has walked for so long that the steps are loud.
    pub fn is_heard_walking(&self, who: usize) -> bool {
        self.visitors.paces[who].0 > RUNS_AFTER
    }
}

pub(super) fn act(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    flares: Query<&Pos, (With<BurningFlare>, Without<Stranger>)>,
    mut strangers: Query<(Entity, &mut Stranger, &mut Pos, &Born, Option<&mut Ears>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let heard = std::mem::take(&mut run.visitors.heard);
    let mut people: Vec<_> = players.iter().collect();
    people.sort_by_key(|(player, _)| player.who);
    let listeners: Vec<Vec2> = strangers
        .iter()
        .filter(|(_, other, ..)| other.breed == Breed::Listener && other.is_awake())
        .map(|(_, _, at, ..)| at.tile)
        .collect();
    let mut noises = Vec::new();
    let mut outside = [None; SEATS];
    for (player, at) in people {
        let who = player.who;
        let (walked, shows_in) = run.visitors.paces[who];
        let is_walking = !player.aboard && player.stride > 0.0;
        let change = if is_walking { dt } else { -PAUSE_COUNTS * dt };
        let walked = (walked + change).clamp(0.0, RUNS_AFTER * 1.4);
        run.visitors.paces[who] = (walked, (shows_in - dt).max(0.0));
        if heard[who] > 0.0 {
            let far = if heard[who] > 1.0 {
                SHOT_REACHES
            } else {
                BLOW_REACHES
            };
            noises.push((at.tile, far));
        }
        if player.aboard {
            continue;
        }
        outside[who] = Some(at.tile);
        if is_walking && walked > RUNS_AFTER {
            noises.push((at.tile, STEPS_REACH));
            let is_near = |it: &Vec2| it.distance(at.tile) < STEPS_REACH * 1.5;
            if shows_in <= dt && listeners.iter().any(is_near) {
                run.visitors.paces[who].1 = SHOWS_EVERY;
                let pale = Color::srgb(0.75, 0.82, 0.9);
                ring(&mut commands, &art, *at, Layer::NearSide, pale, 0.9);
            }
        }
    }
    if listeners.is_empty() {
        return;
    }
    noises.extend(flares.iter().map(|at| (at.tile, FLARE_REACHES)));
    noises.sort_by(|(a, far), (b, other)| {
        by_place(&Pos::at(*a, 0.0), &Pos::at(*b, 0.0)).then(far.total_cmp(other))
    });
    let mut in_order: Vec<_> = strangers
        .iter()
        .filter(|(_, other, ..)| other.breed == Breed::Listener)
        .map(|(entity, _, at, born, _)| (entity, *at, *born))
        .collect();
    in_order.sort_by(|(_, a, one), (_, b, other)| by_turn(&(a, one), &(b, other)));
    for (entity, ..) in in_order {
        let Ok((_, mut other, mut at, _, ears)) = strangers.get_mut(entity) else {
            continue;
        };
        let Some(mut ears) = ears else {
            commands.entity(entity).insert(Ears::default());
            // Or it would look around in its first step.
            other.play(0.2, Act::Idle);
            continue;
        };
        // Whoever goes for the train with the others does what they do.
        let is_free = other.is_awake() && !other.aboard && !other.is_a_visitor();
        if !is_free || !run.is_docked() || other.is_thrown() {
            if let Some(blow) = ears.blow.take() {
                commands.entity(blow).try_despawn();
            }
            ears.begin(Doing::Listens, LISTENS);
            other.stop_performing();
            continue;
        }
        // Who hits it is as loud as can be.
        let struck = other.struck_by.filter(|_| other.is_struck_now());
        let struck = struck.and_then(|who| outside[who]);
        let loudest = noises
            .iter()
            .map(|(from, far)| (*from, from.distance(at.tile) / far))
            .filter(|(_, share)| *share < 1.0)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(from, _)| from);
        let noise = struck.or(other.take_call()).or(loudest);
        let felt = outside
            .iter()
            .flatten()
            .find(|it| it.distance(at.tile) < FEELS && ground.is_clear(at.tile, **it));
        ears.left -= dt;
        let is_over = ears.left <= 0.0;
        match ears.doing {
            Doing::Stands | Doing::Strolls | Doing::Listens => {
                let is_deaf = ears.doing == Doing::Listens && ears.left > LISTENS - DEAF;
                if let Some(goal) = noise.or(felt.copied()).filter(|_| !is_deaf) {
                    ears.goal = goal;
                    ears.begin(Doing::Pricks, PRICKS);
                    other.facing = (goal - at.tile).normalize_or(other.facing);
                    other.rouse();
                    cues.write(Cue::Grabbed.at(at.tile));
                    if !std::mem::replace(&mut run.visitors.has_explained, true) {
                        say.write(Say::new("It is blind."));
                    }
                } else if ears.doing == Doing::Strolls && !is_over {
                    let goal = ears.goal;
                    if other.go_to(&ground, &mut at, goal, STROLLS, dt) == 0.0 {
                        ears.left = 0.0;
                    }
                } else if is_over {
                    let is_rested = ears.doing == Doing::Stands;
                    let lot = run.rng.f32();
                    if is_rested {
                        let turn = Vec2::from_angle(lot * std::f32::consts::TAU);
                        ears.goal = ground.slide(at.tile, turn * 1.8, false);
                        ears.begin(Doing::Strolls, 2.0);
                    } else {
                        other.calm();
                        ears.begin(Doing::Stands, 1.6 + lot * 2.0);
                    }
                }
            }
            Doing::Pricks => {
                ears.goal = noise.unwrap_or(ears.goal);
                other.facing = (ears.goal - at.tile).normalize_or(other.facing);
                if is_over {
                    ears.begin(Doing::Goes, SEARCHES);
                }
            }
            Doing::Goes => {
                // Contact can wake an idle listener. Once it commits to a sound,
                // only a new noise can draw it off course. Otherwise it can
                // silently retarget whoever just dashed past its shoulder.
                ears.goal = noise.unwrap_or(ears.goal);
                let goal = ears.goal;
                let is_there = at.tile.distance(goal) < STRIKES_FROM;
                let gone = match is_there {
                    true => 0.0,
                    false => other.go_to(&ground, &mut at, goal, CHARGES, dt),
                };
                // Also where a wall is in the way and it gets no closer.
                if is_there || is_over || gone < CHARGES * dt * 0.1 {
                    let way = (goal - at.tile).normalize_or(other.facing);
                    other.facing = way;
                    let there = match at.tile.distance(goal) < STRIKES {
                        true => goal,
                        false => at.tile + way * STRIKES_FROM,
                    };
                    let blow = Omen {
                        reach: Reach::Circle(STRIKES),
                        left: WARNS,
                        damage: DAMAGE,
                        push: 6.0,
                    };
                    ears.blow = Some(omen(&mut commands, &art, there, blow));
                    ears.begin(Doing::Winds, WARNS);
                    cues.write(Cue::Roars.at(at.tile));
                }
            }
            Doing::Winds if is_over => {
                ears.blow = None;
                ears.begin(Doing::Strikes, 0.25);
                cues.write(Cue::Lands.at(at.tile));
            }
            Doing::Strikes if is_over => ears.begin(Doing::Listens, LISTENS),
            Doing::Winds | Doing::Strikes => {}
        }
        let act = match ears.doing {
            Doing::Stands => Act::Idle,
            Doing::Strolls | Doing::Goes => Act::Walk,
            Doing::Pricks | Doing::Listens => Act::Waiting,
            Doing::Winds => Act::Wind,
            Doing::Strikes => Act::Attack,
        };
        // A little longer than a step, so that the ordinary hunt never comes in between.
        other.play(0.2, act);
        let was_about_to = other.is_about_to_land;
        other.is_about_to_land = ears.doing == Doing::Winds && ears.left <= OPENS_FOR;
        if other.is_about_to_land && !was_about_to {
            other.shows_the_gap(&mut commands, *at);
        }
    }
}
