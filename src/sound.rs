//! Everything you can hear. `library` holds the recordings, `mix` decides what plays, and the
//! speaker of `kit_sound` plays it.

mod library;
mod mix;

#[cfg(target_arch = "wasm32")]
use std::time::Duration;

#[cfg(target_arch = "wasm32")]
use bevy::platform::time::Instant;
use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    arms::Gun,
    cold::Warms,
    eyes::{self, EyeCamera, Eyes},
    feed::Done,
    flare::BurningFlare,
    ground::Ground,
    interact::Action,
    intro::Opening,
    iso::{Pos, screen_to_tile_direction},
    journey::Motion,
    own::Own,
    run::{Loot, Run, Screen},
    sky::daylight,
    strangers::Stranger,
    train::TRAIN_WIDTH,
    view::{Focus, Mood, Outlook},
    volume::{self, Dial, Volume},
};
#[cfg(target_arch = "wasm32")]
use kit_sound::Clip;
use kit_sound::{Level, Speaker};
use mix::{Director, Scene, Walker, Work};

/// Where those who never stand open are heard to reach for the player, in tiles.
const ARMS_LENGTH: f32 = 1.05;

/// Something that makes a sound once. What sounds all the time follows the state of the world.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
pub enum Cue {
    MenuOpen,
    MenuMove,
    MenuConfirm,
    MenuRefuse,
    MenuClose,
    /// A plan drawn on the floor.
    Chalk,
    /// A piece that goes into the fire.
    Stoked,
    /// The fire takes the coal.
    FireFlares,
    /// The blow of a piece that lands in something unfinished, and the bang after the last one.
    DroppedIn,
    Boom,
    /// A ratchet speeds up as the work progresses. Then the pressure releases.
    Part(Pace),
    Built,
    /// A piece that goes into the bag, and one from the bag into the crate. Their pace changes with `work_rate`,
    /// like the ones above.
    Bagged(Stuff),
    Stowed(Stuff),
    /// The last piece lands and the wooden lid settles.
    Emptied,
    /// The blow of a piece that lands in a radiator, in place of `DroppedIn`.
    RadiatorFills,
    /// A whole car thaws.
    IceBreaks,
    /// The ice of a lake under somebody.
    IceCracks,
    /// Thin ice cracks under a foot, and then it goes.
    IceGives,
    IceGoes,
    /// A loaded drum hauls a log along the runners.
    Winch,
    /// Sitting down to rest.
    Rests,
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
    ScrapesGlass,
    FrameRattles,
    /// Somebody with a lamp whom the train passes in a tunnel, and the tunnel that lets go of it.
    LampPasses,
    ThroatOpens,
    /// What sits on somebody's back: it breathes, it burns, and it lets go.
    RiderBreathes,
    RiderBurns,
    RiderFalls,
    /// Somebody feels how cold they are, and the fire that only seemed to warm them breaks.
    NeedleFalls,
    ColdFireBreaks,
    /// The warmth gauge, when something aboard takes the warmth.
    Ticks,
    /// Something that counts what nobody sees. The faster, the nearer.
    Counts,
    /// The horn in the station, and the moment before.
    Alarm,
    PowerDies,
    GlassBreaks,
    /// The other train, a long way off, closer, and beside this one.
    HornFar,
    HornNear,
    Horn,
    /// The whistle of this train.
    Whistle,
    Uncoupled,
    RadioSpeaks,
    /// The car lurches over a set of points.
    Lurch,
    Collapse,
}

/// How quickly the pieces come, and the last one of them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
pub enum Pace {
    Calm,
    Quick,
    Hot,
    Last,
}

/// What a piece sounds like, whatever it is for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
pub enum Stuff {
    Coal,
    Wood,
    Iron,
}

impl Stuff {
    pub fn of(loot: Loot) -> Self {
        match loot {
            Loot::Coal => Stuff::Coal,
            Loot::Wood => Stuff::Wood,
            _ => Stuff::Iron,
        }
    }
}

/// A long job is split into shorter runs of the ratchet.
pub const HIGHEST: u32 = 15;

/// Short bits of canvas, wood and steel accelerate as the job nears completion.
pub fn work_rate(piece: u32, of: u32) -> f32 {
    let row = of.max(1).div_ceil(of.max(1).div_ceil(HIGHEST));
    let step = piece.saturating_sub(1) % row;
    0.91 + 0.26 * (step as f32 / (row - 1).max(1) as f32)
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

impl Cue {
    pub fn at(self, tile: Vec2) -> CueAt {
        CueAt { cue: self, tile }
    }
}

/// Peaks of a busy moment just reach the bend of the speaker.
const MASTER: f32 = 1.4;

/// What decoding may take from each frame, except that one recording is always finished.
#[cfg(target_arch = "wasm32")]
const WARM_UP: Duration = Duration::from_millis(4);

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        let speaker = Speaker::open(app, library::FILES);
        app.insert_non_send(speaker)
            .add_systems(Update, volume::mute)
            // The picture of this frame is done by then, and the sound belongs to it.
            .add_systems(PostUpdate, play.after(eyes::follow));
        #[cfg(target_arch = "wasm32")]
        app.add_systems(PostUpdate, warm_up.before(play));
    }
}

/// Decodes the recordings a few at a time, so that the title page does not wait for them. A browser has
/// no threads that could do it.
#[cfg(target_arch = "wasm32")]
fn warm_up(mut speaker: NonSendMut<Speaker>, mut done: Local<usize>) {
    let begun = Instant::now();
    for clip in Clip::all(library::FILES).skip(*done) {
        speaker.prepare(clip);
        *done += 1;
        if begun.elapsed() > WARM_UP {
            break;
        }
    }
}

/// The head camera also carries the turn between views. Only its horizontal axis matters.
fn right_of_picture(eyes: Eyes, camera: &Transform) -> Vec2 {
    let flat = screen_to_tile_direction(Vec2::X);
    match eyes {
        Eyes::Above => flat,
        Eyes::Own => camera.right().xz().normalize_or(flat),
    }
}

fn play(
    mut speaker: NonSendMut<Speaker>,
    mut director: Local<Director>,
    (volume, time, pictures): (Res<Volume>, Res<Time<Real>>, Res<Time<Virtual>>),
    (screen, own, opening): (Res<State<Screen>>, Res<Own>, Res<Opening>),
    (run, motion, ground): (Res<Run>, Res<Motion>, Res<Ground>),
    (mood, focus, outlook, done): (Res<Mood>, Res<Focus>, Res<Outlook>, Res<Done>),
    eyes: Res<Eyes>,
    camera: Single<&Transform, With<EyeCamera>>,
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
        listener: Some((at, &ground)),
        right: right_of_picture(*eyes, &camera),
        paused: pictures.is_paused(),
        asleep: match screen.get() {
            Screen::Over => 0.7,
            // Even the train is silent before the bang.
            _ if !done.0.is_empty() => 1.0,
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
        beside: run
            .rival
            .place()
            .map(|place| Vec2::new((place.x - at.x).max(0.0), place.y))
            .or_else(|| opening.passing(at)),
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
                reaches: match stranger.can_open() {
                    true => stranger.is_open(),
                    false => stranger.is_hunting() && pos.tile.distance(at) < ARMS_LENGTH,
                },
                at_arms_length: !stranger.can_open()
                    && stranger.is_hunting()
                    && pos.tile.distance(at) < ARMS_LENGTH,
                lurking: !stranger.is_hunting() && stranger.can_be_hurt(),
            })
            .collect(),
    };
    speaker.set_master(MASTER * volume.gain(Dial::All));
    director.gains = Dial::ALL.map(|dial| volume.gain(dial));
    director.step(&scene, time.delta_secs().min(0.1), &mut speaker);
    for By(cue, pitch) in cues.read() {
        let away = if *cue == Cue::Lurch {
            scene.train
        } else {
            Vec2::ZERO
        };
        director.cue(&scene, *cue, away, *pitch, &mut speaker);
    }
    for CueAt { cue, tile } in cues_elsewhere.read() {
        director.cue(&scene, *cue, *tile - at, 1.0, &mut speaker);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_shot_favours_the_correct_ear_and_ones_own_shot_stays_centred() {
        use bevy::audio::Decodable;

        let shot = |away| {
            let mut speaker = Speaker::default();
            speaker.set_master(1.0);
            let mut director = Director::default();
            director.gains.fill(1.0);
            let scene = Scene {
                right: Vec2::NEG_X,
                ..default()
            };
            director.cue(&scene, Cue::Shot(Gun::Longarm), away, 1.0, &mut speaker);
            let mut samples = speaker.decoder();
            let mut energy = Vec2::ZERO;
            for _ in 0..kit_sound::RATE / 2 {
                let frame = Vec2::new(samples.next().unwrap(), samples.next().unwrap());
                energy += frame * frame;
            }
            energy
        };
        let left = shot(Vec2::X);
        let right = shot(Vec2::NEG_X);
        let own = shot(Vec2::ZERO);
        assert!(left.x > left.y && right.y > right.x);
        assert!(own.x > 0.0 && (own.x - own.y).abs() < own.x * 0.001);
    }

    #[test]
    fn the_ratchet_runs_a_little_quicker_with_each_piece() {
        for of in 1..=15 {
            assert!(
                (1..of).all(|piece| work_rate(piece + 1, of) > work_rate(piece, of)),
                "{of}"
            );
        }
        // 28 pieces are two rows of 14.
        let falls = (1..28).filter(|&piece| work_rate(piece + 1, 28) <= work_rate(piece, 28));
        assert_eq!(falls.collect::<Vec<_>>(), [14]);
    }
}
