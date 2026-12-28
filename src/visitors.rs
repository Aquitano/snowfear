//! Whoever stays too long gets visitors. They come in steps that one hears and sees, the better the
//! fire the later, and more of them come until the train rolls.

use crate::dice::Dice;
use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        models::{CEILING, FLOOR},
    },
    dread::{Face, spawn_face},
    effects::{Banner, Effects, Particle, Say, Settles, speck},
    ground::{Ground, within_reach},
    iso::{Born, Layer, Nudge, Pos, by_turn, visible_if},
    journey::Motion,
    loot::Chance,
    own::Own,
    player::Player,
    run::{Belonging, Journey, Run, SEATS},
    sky::daylight,
    sound::{Cue, CueAt},
    station::CORE_DRAWS,
    stops::{AtStop, Stop, bounds},
    strangers::{Breed, OUTSIDE_THE_DOOR, Stranger, Visit, new_stranger, spawn_stranger, spend},
    train::{Kind, WINDOWS, car_start},
    view::is_out_of_the_picture,
};

/// Seconds beside a good fire until the first of them calls, at the first stop, the second and so on.
/// Two trips outside fit into that, a third one is a bet.
const FIRST_CALLS: [f32; 4] = [200.0, 170.0, 145.0, 120.0];
/// The same for a train that stands dead between two stops.
const ON_THE_LINE: f32 = 90.0;
/// Seconds from one step to the next, and later between two waves.
const STEP: f32 = 15.0;
const WAVE: f32 = 16.0;
/// How long before a wave somebody with a radio hears of it.
const RADIO_HEARS: f32 = 8.0;
/// How much faster they come without any fire, beside the weakest and beside the hottest one.
const WITHOUT_A_FIRE: f32 = 3.0;
const BY_A_WEAK_FIRE: f32 = 2.0;
const BY_A_HOT_FIRE: f32 = 0.75;
/// Seconds that one blow against a truck or a jammed door brings them closer.
const NOISE: f32 = 3.0;
const MOST_AT_ONCE: usize = 12;
pub const SOUND_LIMIT: f32 = 8.0;
const SOUND_SETTLES: f32 = 0.8;
/// From here on something as heavy as a brute may be among them.
const BRUTES_FROM: u32 = 5;
/// Tiles from the door at which they stand and look.
const WATCH_FROM: f32 = 7.0;
/// The largest picture there is. No rule may ask how large the window of one player is.
const PICTURE: UVec2 = UVec2::new(1280, 720);

/// How far they have got.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Near {
    #[default]
    Nowhere,
    Calling,
    /// They stand at the edge of the light.
    Watching,
    OnTheRoof,
    AtTheWindows,
    /// They climb in, wave after wave.
    Inside,
}

#[derive(Clone, Debug, Default)]
pub struct Visitors {
    pub near: Near,
    /// Seconds the train has stood here, as they pass beside a good fire. It begins below zero where
    /// they need longer to come.
    clock: f32,
    has_arrived: bool,
    /// Blows that were heard far away since the last step.
    pub noise: u32,
    /// Shots, blows and dashes the whole crew can hear in the Works.
    pub sound: f32,
    /// The loudest thing each of the crew has done outside in this step, for those who hunt by ear.
    pub heard: [f32; SEATS],
    /// Seconds each of them has walked without a pause, and until one sees the next loud step.
    pub paces: [(f32, f32); SEATS],
    /// Somebody has said what the blind ones go by.
    pub has_explained: bool,
    was_loud: bool,
    waves: u32,
    next_wave: f32,
}

impl Visitors {
    /// What comes next, and how long after the first call.
    fn next(&self) -> (Near, f32) {
        match self.near {
            Near::Nowhere => (Near::Calling, 0.0),
            Near::Calling => (Near::Watching, STEP),
            Near::Watching => (Near::OnTheRoof, 2.0 * STEP),
            Near::OnTheRoof => (Near::AtTheWindows, 3.0 * STEP),
            Near::AtTheWindows => (Near::Inside, 4.0 * STEP),
            Near::Inside => (Near::Inside, self.next_wave),
        }
    }
}

impl Run {
    fn first_call(&self) -> f32 {
        let calls = FIRST_CALLS[(self.trips as usize).min(FIRST_CALLS.len() - 1)];
        // Not where it comes from, or they would all be at the windows as soon as it is aboard.
        let draws = self.has_the_core() && self.journey != Journey::Docked(Stop::Station);
        calls * if draws { CORE_DRAWS } else { 1.0 }
    }

    /// How many times as late as elsewhere the first of them calls here.
    fn is_far_from_them(&self) -> f32 {
        let place = match self.journey {
            Journey::Docked(Stop::Glasshouse) if daylight(self.hour) > 0.0 => 1.5,
            Journey::Docked(Stop::Pit) => 1.5,
            // The train cannot leave them behind there.
            Journey::Docked(Stop::Station) => 2.0,
            _ => 1.0,
        };
        let is_lit = self.has_built(Kind::Searchlight);
        place * if is_lit { 1.3 } else { 1.0 }
    }

    /// Their next step at a stop comes now.
    pub fn call_visitors(&mut self) {
        self.visitors.clock = self.first_call() + self.visitors.next().1;
    }

    /// With hands at the windows nobody has the time to choose a way.
    pub fn is_too_late_to_choose(&self) -> bool {
        self.is_docked() && self.visitors.near >= Near::AtTheWindows
    }

    /// How fast they come, 1 beside a good fire.
    pub fn draws_visitors(&self) -> f32 {
        if self.is_burning() {
            (1.0 / self.fire.heat()).clamp(BY_A_HOT_FIRE, BY_A_WEAK_FIRE)
        } else {
            WITHOUT_A_FIRE
        }
    }

    /// A won car that is cold, the way in that nobody watches. The first car is where everybody is.
    fn cold_car(&mut self) -> Option<usize> {
        let cold: Vec<usize> = (1..self.cars_open)
            .filter(|car| !self.is_heated(*car))
            .collect();
        self.rng.draw(cold)
    }

    /// Spends what the next wave may cost.
    fn next_visitors(&mut self) -> Vec<Breed> {
        let hard = self.trips.min(5);
        let waves = self.visitors.waves;
        let budget = self.for_two(2 + hard + waves * (2 + hard) / 2);
        let kinds = [Breed::Crawler, Breed::Walker, Breed::Brute];
        let open = if waves < BRUTES_FROM { 2 } else { 3 };
        spend(&mut self.rng, budget, &kinds[..open])
    }
}

pub fn come(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    creatures: Res<Creatures>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut run: ResMut<Run>,
    mut banner: ResMut<Banner>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<&Pos, With<Player>>,
    mut strangers: Query<(&mut Stranger, &Pos, &Born), Without<Player>>,
    faces: Query<&Pos, With<Face>>,
    roof: Query<Entity, With<Treader>>,
) {
    let is_dead_on_the_line = matches!(run.journey, Journey::Leg { .. })
        && motion.speed < 0.1
        && !run.is_burning()
        && !run.is_waking();
    let is_open = run.rival.phase.is_none() && (run.is_docked() || is_dead_on_the_line);
    if !is_open {
        if run.visitors.near >= Near::OnTheRoof {
            say.write(Say::new("They fall off behind you."));
            cues.write(Cue::StrangerFalls.at(Vec2::new(2.0, car_start(1))));
        }
        for treader in &roof {
            commands.entity(treader).despawn();
        }
        run.visitors = Visitors::default();
        return;
    }
    let noise = std::mem::take(&mut run.visitors.noise);
    if noise > 0 && !run.visitors.was_loud {
        run.visitors.was_loud = true;
        say.write(Say::new("That was loud."));
    }
    // Settled once, or they would all be there at once when the sun goes down.
    if !is_dead_on_the_line && !std::mem::replace(&mut run.visitors.has_arrived, true) {
        run.visitors.clock -= run.first_call() * (run.is_far_from_them() - 1.0);
    }
    let hurry = run.draws_visitors();
    // Test the peak before it fades. Even one frame of decay loses a capped peak.
    if run.sound_matters() && run.visitors.sound >= run.sound_limit() {
        run.visitors.sound = 0.0;
        run.call_visitors();
        say.write(Say::new("The works heard that."));
    } else {
        run.visitors.sound = (run.visitors.sound - SOUND_SETTLES * time.delta_secs()).max(0.0);
    }
    let passes = time.delta_secs() * hurry + NOISE * noise as f32;
    run.visitors.clock += passes;
    let first_call = match is_dead_on_the_line {
        true => ON_THE_LINE,
        false => run.first_call(),
    };
    let since = run.visitors.clock - first_call;
    let (next, after) = run.visitors.next();
    if since < after {
        let hears = after - RADIO_HEARS;
        let is_now = next == Near::Inside && since >= hears && since - passes < hears;
        let is_radio = |it: &&Belonging| it.kind == Kind::Radio && it.is_built();
        if is_now && let Some(radio) = run.belongings.iter().find(is_radio) {
            say.write(Say::new("The radio crackles. More of them are close."));
            cues.write(Cue::RadioSpeaks.at(radio.tile()));
        }
        return;
    }
    run.visitors.near = next;
    let door = OUTSIDE_THE_DOOR;
    // Nobody walks up to a train that has not quite left its stop, they only come to the windows.
    let approaches = match is_dead_on_the_line {
        true => Vec::new(),
        false => ways_to_the_door(&ground),
    };
    let mut hidden = approaches
        .iter()
        .map(|cell| cell.as_vec2() + 0.5)
        .filter(|tile| {
            players
                .iter()
                .all(|at| is_out_of_the_picture(*tile, at.tile, PICTURE))
        })
        .collect();
    match next {
        Near::Nowhere => {}
        Near::Calling => {
            say.write(Say::new(if run.is_burning() {
                "Something calls, far out. The fire holds it off."
            } else {
                "Something calls, far out. There is no fire to hold it off."
            }));
            for aside in [-9.0, 7.0] {
                cues.write(Cue::Roars.at(door + Vec2::new(13.0, aside)));
            }
        }
        Near::Watching => {
            let count = 2 + run.trips.min(4) as usize / 2;
            for index in 0..count {
                let Some(tile) = take_one(&mut run, &mut hidden) else {
                    break;
                };
                let away = WATCH_FROM + index as f32 * 0.8;
                let other = new_stranger(Breed::Walker, false).visits(Visit::Watches(away));
                spawn_stranger(&mut commands, &art, tile, 0.0, other).insert(AtStop);
            }
            if !is_dead_on_the_line {
                say.write(Say::new("They stand at the edge of the light."));
            }
        }
        Near::OnTheRoof => {
            say.write(Say::new("Steps on the roof."));
            commands.spawn((
                crate::InRun,
                Treader::default(),
                Pos::new(2.0, 1.0, CEILING + 16.0),
                Layer::TrainFront,
                Nudge(8.0),
                Visibility::Hidden,
                art.sprite(Look::Dot),
            ));
        }
        Near::AtTheWindows | Near::Inside => {
            let is_first = next == Near::AtTheWindows;
            if is_first {
                let way_out = match is_dead_on_the_line {
                    true => "They do not stop until the train rolls.",
                    false if run.is_shut_in() => "They do not stop, and there is no way back.",
                    false => "They do not stop. The lever drives off at once.",
                };
                banner.warn("Hands at the windows", way_out);
            }
            // Those who stood and watched, and whoever is still around, go for the door. Whoever still
            // watches or lives at the stop takes no place from the others.
            let there = faces.iter().len()
                + strangers
                    .iter()
                    .filter(|(other, ..)| {
                        let is_coming = other.aboard || other.is_a_visitor();
                        is_coming && other.is_awake() && !other.watches()
                    })
                    .count();
            let mut callers: Vec<_> = strangers
                .iter_mut()
                .filter(|(other, at, _)| {
                    !other.aboard
                        && other.can_be_called()
                        // The closest room can be locked. Its residents
                        // can't take a place in a wave at the train.
                        && approaches.contains(&at.tile.floor().as_ivec2())
                })
                .collect();
            callers.sort_by(|(_, a, one), (_, b, other)| {
                let away = |at: &Pos| at.tile.distance(door);
                away(a)
                    .total_cmp(&away(b))
                    .then(by_turn(&(*a, *one), &(*b, *other)))
            });
            let mut callers = callers.into_iter();
            let mut windows: Vec<f32> = WINDOWS
                .into_iter()
                .filter(|y| faces.iter().all(|at| (at.tile.y - y).abs() > 1.0))
                .collect();
            run.rng.mix(&mut windows);
            let cold = run.cold_car();
            let wave = run.next_visitors();
            for (index, breed) in wave
                .into_iter()
                .take(MOST_AT_ONCE.saturating_sub(there))
                .enumerate()
            {
                let to_the_door = !is_first && (index % 2 == 1 || breed == Breed::Brute);
                if to_the_door && let Some((mut other, ..)) = callers.next() {
                    other.come_in();
                } else if let Some(car) = cold {
                    let y = car_start(car) + WINDOWS[index % WINDOWS.len()];
                    spawn_face(&mut commands, &art, &creatures, Face::breaks_in(breed, y));
                } else if !to_the_door && let Some(y) = windows.pop() {
                    spawn_face(
                        &mut commands,
                        &art,
                        &creatures,
                        Face::climbs(breed, y, is_first, run.knocks_until_it_breaks()),
                    );
                } else if let Some(tile) = take_one(&mut run, &mut hidden) {
                    let other = new_stranger(breed, false).visits(Visit::Comes);
                    spawn_stranger(&mut commands, &art, tile, 0.0, other).insert(AtStop);
                }
            }
            run.visitors.waves += 1;
            run.visitors.next_wave = since + if is_first { STEP } else { WAVE };
        }
    }
}

/// New visitors and residents answering the call both need a route to the train.
fn ways_to_the_door(ground: &Ground) -> Vec<IVec2> {
    let Some(stop) = ground.stop.filter(|_| ground.deck.is_none()) else {
        return Vec::new();
    };
    // Visitors come from the stop, never from the bare platform behind it.
    let area = bounds(stop);
    let door = OUTSIDE_THE_DOOR.floor().as_ivec2();
    within_reach(door, |cell| {
        area.contains(cell) && ground.is_open(cell, false)
    })
}

fn take_one(run: &mut Run, places: &mut Vec<Vec2>) -> Option<Vec2> {
    let index = run.rng.draw(0..places.len())?;
    Some(places.swap_remove(index))
}

/// Walks up and down on the roof of the first car.
#[derive(Component, Default)]
pub struct Treader {
    walked: f32,
    /// Seconds until the next step.
    next: f32,
}

/// Tiles between two steps, and seconds. After some of them it stands and listens.
const STRIDE: f32 = 0.7;
const STEP_SECONDS: f32 = 0.42;
const STEPS_AT_A_TIME: u32 = 9;
const LISTENS: f32 = 2.6;

/// Each step is heard inside, and dust falls from the ceiling under it.
pub fn tread(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    mut treaders: Query<(&mut Treader, &mut Pos)>,
) {
    for (mut treader, mut at) in &mut treaders {
        treader.next -= time.delta_secs();
        if treader.next > 0.0 {
            continue;
        }
        treader.walked += STRIDE;
        let steps = (treader.walked / STRIDE).round() as u32;
        let is_done = steps.is_multiple_of(STEPS_AT_A_TIME);
        treader.next = if is_done { LISTENS } else { STEP_SECONDS };
        // There and back again.
        let along = treader.walked.rem_euclid(14.0);
        at.tile.y = 1.0 + along.min(14.0 - along);
        cues.write(Cue::Lands.at(at.tile));
        effects.jolt(1.2);
        for _ in 0..7 {
            let aside = Vec2::new(chance.0.f32() - 0.5, chance.0.f32() - 0.5);
            commands.spawn((
                speck(&art, Color::srgb(0.6, 0.55, 0.5), 1.0),
                Particle {
                    drift: aside * 0.3,
                    rise: 0.0,
                    gravity: 70.0,
                    left: 1.6,
                },
                Settles(FLOOR),
                Pos::at(at.tile + aside, CEILING - 3.0),
                Layer::Train,
                Nudge(1.0),
            ));
        }
    }
}

/// Whoever stands outside sees it up there.
pub fn pose_treader(
    art: Res<Art>,
    creatures: Res<Creatures>,
    own: Res<Own>,
    mut treaders: Query<(&Treader, &mut Visibility, &mut Sprite, &mut Anchor)>,
) {
    for (treader, mut visibility, mut sprite, mut anchor) in &mut treaders {
        visibility.set_if_neq(visible_if(!own.player.aboard));
        let is_going_back = treader.walked.rem_euclid(14.0) > 7.0;
        let act = match treader.next > STEP_SECONDS {
            true => Act::Idle,
            false => Act::Walk,
        };
        let look = Look::Creature {
            who: Creature::Walker,
            frame: creatures.frame(Creature::Walker, act, treader.next, treader.walked),
            direction: if is_going_back { 6 } else { 2 },
        };
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
    }
}
