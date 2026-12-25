//! What comes in the dark while the train runs. None of it is announced.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        models::FLOOR,
    },
    effects::{Effects, Say, spray},
    iso::{Layer, Nudge, Pos},
    lamps::Soft,
    loot::{Chance, drop_loot},
    run::{Journey, Loot, Run},
    sound::{By, Cue, CueAt, by},
    strangers::{BLACK_BLOOD, Breed, Stranger, new_stranger, spawn_stranger},
    train::{TRAIN_WIDTH, WINDOWS, car_start},
    view::Glow,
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
}

impl Face {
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

const KNOCKS: u32 = 4;
const KNOCKS_EVERY: f32 = 1.35;
/// How long one sees that it has been hit.
const REELS_FOR: f32 = 0.16;
/// Tiles from the wall to where it stands outside. Seen from inside, that moves it along the wall.
const BEHIND: f32 = 0.45;
/// How high over the floor it stands, so that its eyes are under the rail of the windows.
const STANDS_AT: f32 = 13.0;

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
    let Some(y) = run.rng.choice(&free).copied() else {
        return;
    };
    if !dread.has_knocked {
        dread.has_knocked = true;
        say.write(Say::new("Something knocks at the window."));
    }
    let face = Face {
        is_hit: false,
        left: None,
        knocks: 0,
        wait: 0.5,
        since_knock: 0.0,
    };
    let look = face.look(&creatures);
    commands.spawn((
        crate::InRun,
        face,
        Pos::new(-BEHIND, y - BEHIND, FLOOR + STANDS_AT),
        Layer::Train,
        Nudge(-26.0),
        art.sprite(look),
        Soft,
        Glow {
            color: Vec3::new(0.7, 0.85, 1.0),
            radius: 40.0,
            power: 1.6,
            flicker: 0.1,
            lift: 14.0,
            in_train: false,
            halo: None,
        },
    ));
}

pub fn knock(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    mut cues_there: MessageWriter<CueAt>,
    creatures: Res<Creatures>,
    mut faces: Query<(Entity, &mut Face, &mut Pos, &mut Sprite, &mut Anchor)>,
) {
    let is_docked = matches!(run.journey, Journey::Docked(_));
    let dt = time.delta_secs();
    for (entity, mut face, mut pos, mut sprite, mut anchor) in &mut faces {
        face.since_knock += dt;
        let look = face.look(&creatures);
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
        if let Some(left) = &mut face.left {
            *left -= dt;
            if *left <= 0.0 {
                commands.entity(entity).despawn();
            }
            continue;
        }
        let y = pos.tile.y + BEHIND;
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
            for _ in 0..2 {
                drop_loot(
                    &mut commands,
                    &art,
                    &mut chance,
                    Loot::Ember,
                    inside.tile,
                    None,
                );
            }
            continue;
        }
        if is_docked {
            commands.entity(entity).despawn();
            continue;
        }
        face.wait -= dt;
        // It leans against the glass with every knock.
        let leans = (face.wait / KNOCKS_EVERY).clamp(0.0, 1.0);
        pos.tile.x = -BEHIND + 0.2 * leans.powi(6);
        if face.wait > 0.0 {
            continue;
        }
        face.wait = KNOCKS_EVERY - 0.18 * face.knocks as f32;
        face.knocks += 1;
        face.since_knock = 0.0;
        let tile = Vec2::new(0.0, y);
        if face.knocks <= KNOCKS {
            cues_there.write(CueAt {
                cue: Cue::Knocks,
                tile,
            });
            effects.jolt(1.0);
            continue;
        }
        commands.entity(entity).despawn();
        cues_there.write(CueAt {
            cue: Cue::GlassBreaks,
            tile,
        });
        effects.jolt(7.0);
        let glass = Color::srgb(0.7, 0.9, 1.0);
        spray(&mut commands, &art, at_the_window, Layer::Train, glass, 40);
        let tile = inside.tile.min(Vec2::new(TRAIN_WIDTH - 0.6, f32::MAX));
        let breed = if run.trips > 4 {
            Breed::Walker
        } else {
            Breed::Crawler
        };
        spawn_stranger(&mut commands, &art, tile, FLOOR, new_stranger(breed, true));
    }
}
