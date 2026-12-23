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
    interact::Action,
    iso::Pos,
    journey::Motion,
    menu::Menus,
    own::Own,
    player::BurningFlare,
    run::{Run, Screen},
    sky::daylight,
    strangers::Stranger,
    train::TRAIN_WIDTH,
    view::{Focus, Mood, Outlook},
};
use mix::{Director, Scene, Walker, Work};
use speaker::Speaker;
use waves::Sound;

/// Something that makes a sound once. What sounds all the time follows the state of the world.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
    /// The radio in the next car wakes up, says something, and goes back to sleep.
    RadioOpens,
    RadioSpeaks,
    RadioCloses,
    /// The car lurches over a set of points.
    Lurch,
    Collapse,
}

impl Cue {
    /// Only in the ears of the one it belongs to.
    fn is_private(self) -> bool {
        matches!(
            self,
            Cue::MenuOpen
                | Cue::MenuMove
                | Cue::MenuConfirm
                | Cue::MenuRefuse
                | Cue::MenuClose
                | Cue::LookAt
                | Cue::Empty
                | Cue::Lurch
        )
    }
}

/// Something that a player does or that happens to them.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub struct By(pub usize, pub Cue);

/// A cue that comes from somewhere else than a player.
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

fn play(
    mut speaker: NonSendMut<Speaker>,
    mut director: Local<Director>,
    (volume, time): (Res<Volume>, Res<Time<Real>>),
    (screen, own, menus): (Res<State<Screen>>, Res<Own>, Res<Menus>),
    (run, motion, ground): (Res<Run>, Res<Motion>, Res<Ground>),
    (mood, focus, outlook): (Res<Mood>, Res<Focus>, Res<Outlook>),
    (mut cues, mut cues_elsewhere): (MessageReader<By>, MessageReader<CueAt>),
    stove: Query<(&Pos, &Action)>,
    warm: Query<(&Pos, Has<BurningFlare>), With<Warms>>,
    strangers: Query<(Entity, &Stranger, &Pos)>,
) {
    let looks_on = outlook.0.is_some();
    let (at, aboard, stride) = match looks_on {
        false => (own.tile, own.player.aboard, own.player.stride),
        true => (focus.0, false, 0.0),
    };
    let nearest = |places: &mut dyn Iterator<Item = Vec2>| {
        places
            .map(|tile| tile - at)
            .min_by(|a, b| a.length().total_cmp(&b.length()))
    };
    // The hull keeps the sound of a fire on its own side.
    let same_side = |tile: &Vec2| !looks_on && (tile.x < TRAIN_WIDTH) == aboard;
    let stove = stove
        .iter()
        .filter(|(_, action)| **action == Action::Stove)
        .map(|(pos, _)| pos.tile);
    let lit = |flares: bool| {
        warm.iter()
            .filter(move |(_, flare)| *flare == flares)
            .map(|(pos, _)| pos.tile)
    };
    let scene = Scene {
        paused: menus.is_paused(run.crew.len()),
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
        warmth: if looks_on { 100.0 } else { own.person.warmth },
        stride,
        fire: nearest(&mut stove.chain(lit(false)).filter(same_side)),
        flare: nearest(&mut lit(true).filter(same_side)),
        work: match own.target.action {
            Some(Action::Search) if own.target.held > 0.0 => Some(Work::Rummage),
            Some(Action::StuckDoor) if own.target.held > 0.0 => Some(Work::Pry),
            _ => None,
        },
        strangers: strangers
            .iter()
            .filter(|(_, stranger, _)| stranger.aboard == aboard && !looks_on)
            .map(|(who, stranger, pos)| Walker {
                who,
                away: pos.tile - at,
                tile: pos.tile,
                hunting: stranger.is_hunting(),
            })
            .collect(),
    };
    speaker.set_master(if volume.muted { 0.0 } else { MASTER });
    director.step(&scene, time.delta_secs().min(0.1), &mut speaker);
    for By(who, cue) in cues.read() {
        let away = match own.mate {
            _ if *cue == Cue::Lurch => scene.train,
            Some(mate) if mate.who == *who => mate.tile - at,
            _ => Vec2::ZERO,
        };
        if *who == own.player.who || !cue.is_private() {
            director.cue(*cue, away, &mut speaker);
        }
    }
    for CueAt { cue, tile } in cues_elsewhere.read() {
        director.cue(*cue, *tile - at, &mut speaker);
    }
}
