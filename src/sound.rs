//! Everything you can hear. All of it is made in code: `synth` holds the tools, `waves` the recipes,
//! `mix` decides what plays, and a speaker for each platform plays it.

mod mix;
#[cfg_attr(target_arch = "wasm32", path = "sound/web.rs")]
mod speaker;
mod synth;
mod waves;

use bevy::prelude::*;

use crate::{
    cold::{STORM_AFTER, Warms},
    ground::Ground,
    interact::{Action, Target},
    iso::{Pos, unproject},
    journey::Motion,
    menu::{Menu, MenuKind},
    player::{BurningFlare, Player, Stance},
    run::{Run, Screen},
    sky::daylight,
    strangers::Stranger,
    train::TRAIN_WIDTH,
    view::{Mood, Views},
};
use mix::{Director, Feet, Scene, Walker, Work};
use speaker::Speaker;
use waves::Sound;

/// Something that makes a sound once. What sounds all the time follows the state of the world.
#[derive(Message, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cue {
    MenuOpen,
    MenuMove,
    MenuConfirm,
    MenuRefuse,
    MenuClose,
    /// Out into the snow, and back in.
    StepOut,
    StepIn,
    DoorStuck,
    /// A jammed door that gives.
    DoorGives,
    /// A car of the train that opens.
    CarOpens,
    /// Steel on steel, for repairs.
    Repair,
    LookAt,
    Found,
    Empty,
    PickUp,
    Drop,
    Swing,
    /// A swing that lands on somebody.
    Hit,
    Smash,
    FlareLit,
    FireLit,
    FireOut,
    BellSet,
    BellRings,
    /// Somebody gets hold of the player.
    Grabbed,
    StrangerFalls,
    /// A belonging that was none burns.
    CopyBurns,
    /// A belonging that was none gets up.
    CopyRises,
    LostBelonging,
    /// The car lurches over a set of points.
    Lurch,
    Collapse,
}

/// A cue that comes from somewhere else than the player.
#[derive(Message, Clone, Copy, Debug)]
pub struct CueAt {
    pub cue: Cue,
    pub tile: Vec2,
}

#[derive(Resource, Default)]
pub struct Volume {
    pub muted: bool,
}

/// How a sound is played.
#[derive(Clone, Copy)]
struct Level {
    gain: f32,
    /// -1 is left, 1 is right.
    pan: f32,
    rate: f32,
}

impl Level {
    fn new(gain: f32, pan: f32, rate: f32) -> Self {
        Self { gain, pan, rate }
    }
}

/// Quieter than this, a sound goes out as it is.
const BENDS_AT: f32 = 0.6;

/// Loud moments bend instead of breaking.
fn limit(x: f32) -> f32 {
    let over = (x.abs() - BENDS_AT).max(0.0) / (0.95 - BENDS_AT);
    (x.abs().min(BENDS_AT) + (0.95 - BENDS_AT) * over.tanh()).copysign(x)
}

/// Peaks of a busy moment just reach the bend of `limit`.
const MASTER: f32 = 1.4;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        let speaker = Speaker::open(app);
        app.insert_non_send(speaker)
            .init_resource::<Volume>()
            .add_systems(Update, mute)
            // The picture of this frame is done by then, and the sound belongs to it.
            .add_systems(PostUpdate, (warm_up, play).chain());
    }
}

fn mute(keys: Res<ButtonInput<KeyCode>>, mut volume: ResMut<Volume>) {
    if keys.just_pressed(KeyCode::KeyM) {
        volume.muted = !volume.muted;
    }
}

/// Makes one sound per frame, so that starting the game does not take longer.
fn warm_up(mut speaker: NonSendMut<Speaker>, mut made: Local<usize>) {
    if let Some(sound) = Sound::of_the_world().nth(*made) {
        speaker.prepare(sound);
        *made += 1;
    }
}

type Listeners<'w, 's> = Query<'w, 's, (&'static Player, &'static Pos, &'static Target)>;

fn play(
    mut speaker: NonSendMut<Speaker>,
    mut director: Local<Director>,
    (volume, time): (Res<Volume>, Res<Time<Real>>),
    (screen, menu): (Res<State<Screen>>, Res<Menu>),
    (run, motion, ground): (Res<Run>, Res<Motion>, Res<Ground>),
    (mood, views): (Res<Mood>, Res<Views>),
    (mut cues, mut cues_elsewhere): (MessageReader<Cue>, MessageReader<CueAt>),
    players: Listeners,
    stove: Query<(&Pos, &Action)>,
    warm: Query<(&Pos, Has<BurningFlare>), With<Warms>>,
    strangers: Query<(Entity, &Stranger, &Pos)>,
) {
    let title = *screen.get() == Screen::Title;
    let mut crew: Vec<(&Player, Vec2)> = players
        .iter()
        .filter(|_| !title)
        .map(|(player, pos, _)| (player, pos.tile))
        .collect();
    crew.sort_by_key(|(player, _)| player.who);
    // Two people share one pair of speakers. The snow is where they need their ears.
    let listener = crew
        .iter()
        .find(|(player, _)| !player.aboard && player.is_up())
        .or(crew.first());
    let (at, aboard) = match listener {
        Some((player, tile)) => (*tile, player.aboard),
        None => (unproject(views.middle()), false),
    };
    // From the closest pair of ears on the same side. The hull keeps the sound of a fire in.
    let from_ears = |tile: Vec2, inside: bool| {
        crew.iter()
            .filter(|(player, _)| player.aboard == inside && player.stance != Stance::Lost)
            .map(|(_, ears)| tile - *ears)
            .min_by(|a, b| a.length().total_cmp(&b.length()))
    };
    let nearest = |places: &mut dyn Iterator<Item = Vec2>| {
        places
            .filter_map(|tile| from_ears(tile, tile.x < TRAIN_WIDTH))
            .min_by(|a, b| a.length().total_cmp(&b.length()))
    };
    let stove = stove
        .iter()
        .filter(|(_, action)| **action == Action::Stove)
        .map(|(pos, _)| pos.tile);
    let lit = |flares: bool| {
        warm.iter()
            .filter(move |(_, flare)| *flare == flares)
            .map(|(pos, _)| pos.tile)
    };
    let mut feet = [Feet::default(); 2];
    for (player, tile) in &crew {
        feet[player.who] = Feet {
            stride: player.stride,
            away: *tile - at,
            aboard: player.aboard,
            sheltered: !player.aboard && ground.indoors.contains(&tile.floor().as_ivec2()),
        };
    }
    let coldest = run
        .crew
        .iter()
        .map(|person| person.warmth)
        .fold(100.0, f32::min);
    let scene = Scene {
        paused: menu.kind == Some(MenuKind::Pause),
        asleep: match screen.get() {
            Screen::Over => 0.7,
            _ => mood.fade,
        },
        aboard,
        speed: motion.speed,
        rail: motion.odometer - at.y,
        tunnel: mood.tunnel,
        train: if aboard {
            Vec2::ZERO
        } else {
            Vec2::X * (TRAIN_WIDTH - at.x)
        },
        sheltered: !aboard && ground.indoors.contains(&at.floor().as_ivec2()),
        storm: ((motion.outside_for - STORM_AFTER) / 8.0).clamp(0.0, 1.0),
        daylight: daylight(run.hour),
        warmth: if title { 100.0 } else { coldest },
        feet,
        fire: nearest(&mut stove.chain(lit(false))),
        flare: nearest(&mut lit(true)),
        work: players
            .iter()
            .filter(|(.., target)| target.held > 0.0)
            .find_map(|(.., target)| match target.action {
                Some(Action::Search) => Some(Work::Rummage),
                Some(Action::StuckDoor) => Some(Work::Pry),
                _ => None,
            }),
        strangers: strangers
            .iter()
            .filter_map(|(who, stranger, pos)| {
                Some(Walker {
                    who,
                    away: from_ears(pos.tile, stranger.aboard)?,
                    tile: pos.tile,
                    hunting: stranger.is_hunting(),
                    aboard: stranger.aboard,
                })
            })
            .collect(),
    };
    speaker.set_master(if volume.muted { 0.0 } else { MASTER });
    director.step(&scene, time.delta_secs().min(0.1), &mut speaker);
    for cue in cues.read() {
        let away = if *cue == Cue::Lurch {
            scene.train
        } else {
            Vec2::ZERO
        };
        director.cue(*cue, away, &mut speaker);
    }
    for CueAt { cue, tile } in cues_elsewhere.read() {
        director.cue(*cue, *tile - at, &mut speaker);
    }
}
