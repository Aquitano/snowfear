//! What comes in the dark while the train runs. None of it is announced.

use crate::dice::Dice;
use bevy::{math::ops, prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        models::FLOOR,
    },
    effects::{Effects, STRUCK, Say, spray},
    furnish::walkable_near,
    ground::Side,
    iso::{Born, Layer, Nudge, Pos, by_turn},
    lamps::Soft,
    loot::{Chance, drop_embers},
    run::{Journey, Run},
    sound::{By, Cue, CueAt, by},
    strangers::{BLACK_BLOOD, Breed, Stranger, Visit, new_stranger, spawn_stranger},
    train::{WINDOWS, car_at, car_start},
    view::Glow,
    visitors::Near,
};

/// Behind a window of the far wall. It knocks a few times, and then it comes in.
#[derive(Component)]
pub struct Face {
    pub is_hit: bool,
    /// It has been hit and is only seen for so many seconds more.
    left: Option<f32>,
    knocks: u32,
    wait: f32,
    since_knock: f32,
    breed: Breed,
    /// The window it is at, along the train.
    y: f32,
    /// Knocks until the glass breaks, and how many times as long as usual it waits between them.
    patience: u32,
    slow: f32,
    /// Comes because the train stands, and not out of the dark of a ride.
    visits: bool,
}

impl Face {
    /// Breaks the glass with the knock after this many.
    fn at(breed: Breed, y: f32, patience: u32) -> Self {
        Self {
            is_hit: false,
            left: None,
            knocks: 0,
            wait: 0.5,
            since_knock: 0.0,
            breed,
            y,
            patience,
            slow: 1.0,
            visits: false,
        }
    }

    /// One of the visitors at a window behind which somebody lives. The first ones take their time.
    pub fn climbs(breed: Breed, y: f32, is_first: bool, patience: u32) -> Self {
        Self {
            slow: if is_first { 2.6 } else { 1.2 },
            visits: true,
            ..Self::at(breed, y, patience)
        }
    }

    /// One of them at the window of a cold car. Nothing holds it up there.
    pub fn breaks_in(breed: Breed, y: f32) -> Self {
        Self {
            visits: true,
            ..Self::at(breed, y, 1)
        }
    }

    /// The window it is at, along the train.
    pub fn window(&self) -> f32 {
        self.y
    }

    /// How much of what the window holds is gone, 0 to 1.
    pub fn strain(&self) -> f32 {
        self.knocks as f32 / self.patience as f32
    }

    pub fn has_just_knocked(&self) -> bool {
        self.knocks > 0 && self.since_knock == 0.0
    }

    fn look(&self, creatures: &Creatures) -> Look {
        let knocks_for = creatures.seconds(Creature::Face, Act::Knock);
        let act = match self.left {
            Some(_) => Act::Hit,
            None if self.knocks > 0 && self.since_knock < knocks_for => Act::Knock,
            None => Act::Idle,
        };
        Look::Creature {
            who: Creature::Face,
            frame: creatures.frame(Creature::Face, act, self.since_knock, 0.0),
            direction: 0,
        }
    }
}

const KNOCKS_EVERY: f32 = 1.35;
/// Each wait is shorter than the last, but never shorter than this.
const KNOCKS_AT_BEST: f32 = 0.7;
/// How long one sees that it has been hit.
const REELS_FOR: f32 = 0.16;
/// Tiles from the wall to where it stands outside. Seen from inside, that moves it along the wall.
const BEHIND: f32 = 0.45;
/// How high over the floor it stands, so that its eyes are under the rail of the windows.
const STANDS_AT: f32 = 13.0;

/// The luck above which a tunnel does not end.
const SWALLOWED_ABOVE: f32 = 0.6;

/// What is still to come on this ride.
#[derive(Resource, Default, Debug)]
pub struct Dread {
    faces: u32,
    next_face: f32,
    double_in: Option<f32>,
    has_knocked: bool,
}

impl Dread {
    /// Decides in the dark of a tunnel what the rest of the ride is like. Most rides are quiet.
    pub fn pass_tunnel(&mut self, run: &mut Run) {
        let luck = run.rng.f32();
        let is_wanted = std::mem::take(&mut run.tries.wants_throat);
        if is_wanted || run.can_be_swallowed() && luck > SWALLOWED_ABOVE {
            run.swallow();
            return;
        }
        match run.trips {
            0..=2 => {}
            5.. if luck < 0.12 => self.double_in = Some(0.4),
            6.. if luck < 0.3 => self.expect_faces(2),
            _ if luck < 0.35 => self.expect_faces(1),
            _ => {}
        }
    }

    /// Nothing is still to come on this ride.
    pub fn is_quiet(&self) -> bool {
        self.faces == 0 && self.double_in.is_none()
    }

    fn expect_faces(&mut self, faces: u32) {
        self.faces = faces;
        self.next_face = 2.5;
    }
}

pub fn haunt_the_ride(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    creatures: Res<Creatures>,
    mut run: ResMut<Run>,
    mut dread: ResMut<Dread>,
    mut say: MessageWriter<Say>,
    faces: Query<&Pos, With<Face>>,
    strangers: Query<&Stranger>,
) {
    run.is_lied_to = strangers.iter().any(|other| other.breed == Breed::Double);
    let is_free =
        matches!(run.journey, Journey::Leg { left, .. } if left > 6.0) && run.rival.phase.is_none();
    if !is_free {
        dread.faces = 0;
        dread.double_in = None;
        return;
    }
    let dt = time.delta_secs();
    if let Some(left) = &mut dread.double_in {
        *left -= dt;
        if *left <= 0.0 {
            dread.double_in = None;
            let last = car_start(run.cars_open - 1);
            let tile = Vec2::new(1.5, last + 8.2);
            let double = new_stranger(Breed::Double, true);
            spawn_stranger(&mut commands, &art, tile, FLOOR, double);
        }
    }
    if dread.faces == 0 {
        return;
    }
    dread.next_face -= dt;
    if dread.next_face > 0.0 {
        return;
    }
    dread.faces -= 1;
    dread.next_face = 3.4;
    let free: Vec<f32> = WINDOWS
        .into_iter()
        .filter(|y| faces.iter().all(|at| (at.tile.y - y).abs() > 0.5))
        .collect();
    let Some(y) = run.rng.draw(&free).copied() else {
        return;
    };
    if !dread.has_knocked {
        dread.has_knocked = true;
        say.write(Say::new("Something knocks at the window."));
    }
    let breed = if run.trips > 4 {
        Breed::Walker
    } else {
        Breed::Crawler
    };
    spawn_face(
        &mut commands,
        &art,
        &creatures,
        Face::at(breed, y, run.knocks_until_it_breaks()),
    );
}

pub fn spawn_face(commands: &mut Commands, art: &Art, creatures: &Creatures, face: Face) {
    let look = face.look(creatures);
    let y = face.y;
    commands.spawn((
        crate::InRun,
        face,
        Pos::new(-BEHIND, y - BEHIND, FLOOR + STANDS_AT),
        Layer::Train,
        Nudge(-26.0),
        art.sprite(look),
        Soft,
        Glow::new(Vec3::new(0.7, 0.85, 1.0), 40.0, 1.6)
            .flickers(0.1)
            .lifted(14.0),
    ));
}

pub fn knock(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    mut cues_there: MessageWriter<CueAt>,
    creatures: Res<Creatures>,
    mut faces: Query<(Entity, &mut Face, &mut Pos, &mut Sprite, &mut Anchor, &Born)>,
) {
    let is_docked = matches!(run.journey, Journey::Docked(_));
    let dt = time.delta_secs();
    let in_order = faces.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
    for (entity, mut face, mut pos, mut sprite, mut anchor, _) in in_order {
        face.since_knock += dt;
        let look = face.look(&creatures);
        let color = match face.left {
            Some(_) => STRUCK,
            None => Color::WHITE,
        };
        art.repaint(look, color, &mut sprite, &mut anchor);
        if let Some(left) = &mut face.left {
            *left -= dt;
            if *left <= 0.0 {
                commands.entity(entity).despawn();
            }
            continue;
        }
        let y = face.y;
        let inside = Pos::new(0.7, y, FLOOR);
        let at_the_window = Pos::new(0.1, y, FLOOR + 14.0);
        if face.is_hit {
            face.left = Some(REELS_FOR);
            cues.write(by(Cue::GlassBreaks));
            cues.write(by(Cue::Flesh));
            effects.jolt(5.0);
            effects.freeze(3);
            spray(
                &mut commands,
                &art,
                at_the_window,
                Layer::Train,
                BLACK_BLOOD,
                30,
            );
            let embers = if face.visits { 1 } else { 2 };
            let (tile, side) = (inside.tile, Side::Train);
            drop_embers(&mut commands, &art, &mut chance, embers, tile, side, None);
            continue;
        }
        // Whoever hangs on outside falls off when the train rolls.
        let is_gone = match face.visits {
            true => run.visitors.near < Near::AtTheWindows,
            false => is_docked,
        };
        if is_gone {
            commands.entity(entity).despawn();
            continue;
        }
        let tile = Vec2::new(0.0, y);
        // The first three taps take 0.68 seconds. Drag across the pane as they die away.
        const SCRAPE_AFTER: f32 = 0.78;
        if face.knocks == 1 && (SCRAPE_AFTER..SCRAPE_AFTER + dt).contains(&face.since_knock) {
            cues_there.write(Cue::ScrapesGlass.at(tile));
        }
        face.wait -= dt;
        // It leans against the glass with every knock.
        let leans = (face.wait / (KNOCKS_EVERY * face.slow)).clamp(0.0, 1.0);
        pos.tile.x = -BEHIND + 0.2 * ops::powf(leans, 6.0);
        if face.wait > 0.0 {
            continue;
        }
        face.wait = (KNOCKS_EVERY - 0.18 * face.knocks as f32).max(KNOCKS_AT_BEST) * face.slow;
        face.knocks += 1;
        face.since_knock = 0.0;
        if face.knocks <= face.patience {
            // One short blow leaves a gap before the breach even at the quickest cadence.
            let cue = if face.knocks == face.patience {
                Cue::FrameRattles
            } else {
                Cue::Knocks
            };
            cues_there.write(cue.at(tile));
            if run.has_bars() {
                cues_there.write(Cue::HitsIron.at(tile));
            }
            effects.jolt(1.0);
            continue;
        }
        commands.entity(entity).despawn();
        cues_there.write(Cue::GlassBreaks.at(tile));
        effects.jolt(7.0);
        if run.has_bars() {
            cues_there.write(Cue::DoorGives.at(tile));
            let iron = Color::srgb(1.5, 0.9, 0.4);
            spray(&mut commands, &art, at_the_window, Layer::Train, iron, 24);
        }
        let glass = Color::srgb(0.7, 0.9, 1.0);
        spray(&mut commands, &art, at_the_window, Layer::Train, glass, 40);
        // Furniture can stand under the window.
        let tile = walkable_near(&run, inside.tile).as_vec2() + 0.5;
        let mut other = new_stranger(face.breed, true);
        if face.visits {
            let is_cold = !run.is_heated(car_at(y));
            other = other.visits(Visit::Comes);
            other.choose_prey(&mut run, is_cold.then_some(car_at(y)));
        }
        spawn_stranger(&mut commands, &art, tile, FLOOR, other);
    }
}
