//! Everything you can hear. All of it is made in code: `synth` holds the tools, `waves` the recipes,
//! `mix` decides what plays, and a speaker for each platform plays it.

mod mix;
#[cfg_attr(target_arch = "wasm32", path = "sound/web.rs")]
mod speaker;
mod synth;
mod waves;

use bevy::prelude::*;

use crate::{
    arms::Gun,
    cold::Warms,
    flare::BurningFlare,
    ground::Ground,
    interact::Action,
    iso::Pos,
    journey::Motion,
    menu::Menu,
    own::Own,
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
    /// A plan drawn on the floor.
    Chalk,
    /// A piece that is put away, and one that goes into the fire.
    Counted,
    Stoked,
    /// A piece that lands in something unfinished, and the last one of all.
    DroppedIn,
    Boom,
    /// The press.
    Stamps,
    /// Out into the snow, and back in.
    StepOut,
    StepIn,
    DoorGives,
    /// A car of the train that opens.
    CarOpens,
    LookAt,
    Found,
    PickUp,
    Drop,
    Swing,
    /// A swing that lands on somebody.
    Hit,
    HitsCoal,
    HitsWood,
    HitsIron,
    /// Something that has been hit often enough.
    Breaks,
    Taken,
    EmberTaken,
    LevelUp,
    Shot(Gun),
    Loads,
    Loaded,
    /// Nothing left to load.
    Clicks,
    Flesh,
    Dashes,
    Leaps,
    Lands,
    FlareLit,
    FireOut,
    LampsCatch,
    /// The regulator, and a valve that lets steam in.
    WheelTurns,
    ValveOpens,
    /// The whistle of a boiler under too much pressure, and how that ends.
    BoilerWarns,
    BoilerVents,
    BoilerBursts,
    /// Somebody gets hold of the player.
    Grabbed,
    Roars,
    StrangerFalls,
    /// A belonging that was none burns.
    CopyBurns,
    /// A belonging that was none gets up.
    CopyRises,
    LostBelonging,
    Knocks,
    GlassBreaks,
    /// The other train, a long way off and beside this one.
    HornFar,
    Horn,
    /// The whistle of this train.
    Whistle,
    Uncoupled,
    RadioSpeaks,
    /// The car lurches over a set of points.
    Lurch,
    Collapse,
}

/// Something that the player does or that happens to them, and how high it sounds.
#[derive(Message, Clone, Copy, PartialEq, Debug)]
pub struct By(pub Cue, pub f32);

pub fn by(cue: Cue) -> By {
    By(cue, 1.0)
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

fn play(
    mut speaker: NonSendMut<Speaker>,
    mut director: Local<Director>,
    (volume, time): (Res<Volume>, Res<Time<Real>>),
    (screen, own, menu): (Res<State<Screen>>, Res<Own>, Res<Menu>),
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
        paused: menu.stops_the_world(),
        asleep: match screen.get() {
            Screen::Over => 0.7,
            _ => mood.fade,
        },
        aboard,
        speed: motion.speed,
        rail: motion.odometer - at.y,
        tunnel: mood.tunnel,
        train: if aboard || own.on_deck {
            Vec2::ZERO
        } else {
            Vec2::X * (TRAIN_WIDTH - at.x)
        },
        sheltered: !aboard && ground.indoors.contains(&at.floor().as_ivec2()),
        storm: motion.storm,
        daylight: daylight(run.hour),
        warmth: if looks_on {
            100.0
        } else {
            100.0 * run.warmth_share()
        },
        stride,
        fire: nearest(&mut stove.chain(lit(false)).filter(same_side)),
        flare: nearest(&mut lit(true).filter(same_side)),
        work: (own.target.action == Some(Action::Coupling) && own.target.held > 0.0)
            .then_some(Work::Pry),
        heat: run.fire.glow(),
        pressure: run.fire.pressure,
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
    for By(cue, pitch) in cues.read() {
        let away = if *cue == Cue::Lurch {
            scene.train
        } else {
            Vec2::ZERO
        };
        director.cue(*cue, away, *pitch, &mut speaker);
    }
    for CueAt { cue, tile } in cues_elsewhere.read() {
        director.cue(*cue, *tile - at, 1.0, &mut speaker);
    }
}
