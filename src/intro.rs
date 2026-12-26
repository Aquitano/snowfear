//! The opening: the night in which the other train takes the fire. It happens in the picture of the
//! game, without a word, and the player can walk around in it.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::Controls,
    draught::Draught,
    effects::{Effects, Particle, speck, spray},
    fire::{Fire, Notch, steam},
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    lamps::Soft,
    rival::Radio,
    run::{Journey, Run},
    sound::{By, Cue, CueAt, by},
    train::{CAR_PITCH, WINDOWS, car_start},
    turns::Others,
    view::{Glow, Halo, Mood, Outlook},
};

/// Seconds until the front of the other train is beside the stove, and how fast it is.
const PASSES_AT: f32 = 5.4;
const SPEED: f32 = 27.0;
pub const CARS: usize = 6;
/// The track on the side of the windows.
const TRACK_X: f32 = -8.5;
/// Its wind has torn the fire out.
const FIRE_GOES: f32 = 6.6;
/// The lamps die one after the other: the one ahead, the one in the engine, the one in the car.
const LAMPS_GO: [f32; 3] = [8.4, 9.2, 10.2];
const ENDS: f32 = 12.2;
/// Where it begins for whoever has seen it.
const AGAIN_FROM: f32 = 11.2;
const HOUR: f32 = 5.6;
/// Hours that pass in a second while the woken train rolls into the first morning.
const MORNING_COMES: f32 = 0.3;
const MORNING: f32 = 9.0;
/// Horns, far away and closer.
const HORNS: [(f32, Cue); 3] = [(1.2, Cue::HornFar), (3.3, Cue::HornNear), (4.7, Cue::Horn)];

#[derive(Resource, Default)]
pub struct Opening {
    /// Seconds since it began, as long as it lasts.
    at: Option<f32>,
    /// Once is enough for as long as the page is open.
    pub seen: bool,
}

impl Opening {
    pub fn is_on(&self) -> bool {
        self.at.is_some()
    }

    pub fn stop(&mut self) {
        self.at = None;
    }

    pub fn begin(&mut self, run: &mut Run, motion: &mut Motion) {
        self.at = Some(if self.seen { AGAIN_FROM } else { 0.0 });
        run.hour = HOUR;
        if self.seen {
            motion.speed = 0.0;
            return;
        }
        run.fire = Fire {
            notch: Notch::Low,
            ..Fire::burning(6.0)
        };
        motion.speed *= Notch::Low.pace();
    }

    /// From the player to the closest part of the train that goes past.
    pub fn passing(&self, from: Vec2) -> Option<Vec2> {
        let front = front(self.at?);
        let near = from.y.clamp(front, front + length());
        (front > -length() - 40.0).then(|| Vec2::new(TRACK_X + 2.0, near) - from)
    }
}

fn length() -> f32 {
    CARS as f32 * CAR_PITCH + 10.0
}

/// Where the first car begins. It comes from behind.
fn front(at: f32) -> f32 {
    (PASSES_AT - at) * SPEED
}

/// Part of the train that goes past, and its place on it.
#[derive(Component)]
pub struct Passing(f32);

/// What the lamp ahead and the windows of the other train throw into the car, through its windows.
#[derive(Component)]
pub struct Sweep;

/// Seconds in which the light of the lamp runs along the car, before the train itself is there.
const SWEEPS_FROM: f32 = 3.7;

/// Where that light is along the car, and how strong.
fn sweep(at: f32) -> (f32, f32) {
    let share = (at - SWEEPS_FROM) / (PASSES_AT - SWEEPS_FROM);
    let is_beside = front(at) + length() > 0.0;
    match share {
        ..0.0 => (9.5, 0.0),
        ..1.0 => (9.5 * (1.0 - share), 1.0 + 5.0 * share * share),
        // One bright car after the other.
        _ if is_beside => {
            let is_window = front(at).rem_euclid(CAR_PITCH) < 0.6 * CAR_PITCH;
            (4.5, if is_window { 3.4 } else { 0.6 })
        }
        _ => (4.5, 0.0),
    }
}

/// A lamp of this train that hangs on the fire, by the order in which they die.
#[derive(Component)]
pub struct EngineLamp {
    pub order: usize,
    pub power: f32,
}

pub fn look_inside(mut outlook: ResMut<Outlook>, mut mood: ResMut<Mood>) {
    outlook.set_if_neq(Outlook(None));
    mood.fade = 1.0;
    // The ice in which the last one died.
    mood.cold = 0.0;
}

pub fn play(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut controls: ResMut<Controls>,
    mut others: ResMut<Others>,
    mut opening: ResMut<Opening>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    mut cues_there: MessageWriter<CueAt>,
    mut radio: MessageWriter<Radio>,
    mut parts: Query<(Entity, &Passing, &mut Pos)>,
    mut sweeps: Query<(Entity, &mut Pos, &mut Glow), (With<Sweep>, Without<Passing>)>,
    draughts: Query<Entity, With<Draught>>,
) {
    let Some(before) = opening.at else { return };
    let is_skipped = controls.pause || others.of(&run).any(|place| place.controls.pause);
    let is_skipped = is_skipped && before < AGAIN_FROM;
    controls.only_walk();
    others.all().for_each(|place| place.controls.only_walk());
    let at = if is_skipped {
        AGAIN_FROM
    } else {
        before + time.delta_secs()
    };
    opening.at = Some(at).filter(|at| *at < ENDS);
    let passes = |moment: f32| before <= moment && at > moment;
    // Nothing counts yet, neither the way nor the cold.
    if let Journey::Leg { left, .. } = &mut run.journey {
        *left = crate::FIRST_RIDE;
    }
    run.for_each(|run| run.me.warmth = run.max_warmth());
    run.fire.fuel = if at < FIRE_GOES {
        3.0 + 3.0 * (FIRE_GOES - at) / FIRE_GOES
    } else {
        0.0
    };
    run.fire.awake = if at < LAMPS_GO[2] {
        Fire::burning(1.0).awake
    } else {
        0.0
    };
    if is_skipped || at >= AGAIN_FROM && !opening.seen {
        opening.seen = true;
        run.fire = Fire::dead();
        let sweeps = sweeps.iter().map(|(entity, ..)| entity);
        let parts = parts.iter().map(|(entity, ..)| entity);
        for entity in parts.chain(sweeps).chain(&draughts) {
            commands.entity(entity).despawn();
        }
        return;
    }
    if !opening.is_on() {
        radio.write(Radio::Begins);
    }
    for (when, horn) in HORNS {
        if passes(when) {
            cues_there.write(CueAt {
                cue: horn,
                tile: Vec2::new(TRACK_X, front(at)),
            });
        }
    }
    if passes(SWEEPS_FROM - 0.2) {
        spawn_passing(&mut commands, &art);
    }
    for (_, part, mut pos) in &mut parts {
        pos.tile.y = front(at) + part.0;
    }
    for (_, mut pos, mut glow) in &mut sweeps {
        (pos.tile.y, glow.power) = sweep(at);
    }
    // As long as it goes past, everything shakes.
    let beside = (at - PASSES_AT + 0.5) / 0.7;
    let gone = (PASSES_AT + length() / SPEED + 0.5 - at) / 0.9;
    let shakes = beside.min(gone).clamp(0.0, 1.0);
    if shakes > 0.0 {
        effects.jolt(5.5 * shakes);
    }
    if passes(PASSES_AT) {
        cues.write(by(Cue::Lurch));
        cues.write(by(Cue::DoorGives));
        effects.flicker = 1.6;
        for along in [WINDOWS[1], WINDOWS[3]] {
            commands.spawn((
                crate::InRun,
                Draught::default(),
                Pos::new(0.1, along, FLOOR + 14.0),
            ));
        }
    }
    if passes(FIRE_GOES) {
        tear_the_fire_out(&mut commands, &art, run.stove());
        cues.write(by(Cue::FireOut));
        effects.jolt(11.0);
    }
    if passes(PASSES_AT + length() / SPEED) {
        for entity in &draughts {
            commands.entity(entity).despawn();
        }
    }
    for when in LAMPS_GO {
        if passes(when - 0.5) {
            effects.flicker = 0.45;
        }
        if passes(when) {
            cues.write(By(Cue::Clicks, 0.7));
        }
    }
}

fn spawn_passing(commands: &mut Commands, art: &Art) {
    let red = Vec3::new(1.0, 0.3, 0.16);
    let mut part = |along: f32, look: Look| {
        commands.spawn((
            crate::InRun,
            Passing(along),
            Pos::new(TRACK_X, 200.0, 0.0),
            Layer::FarSide,
            Nudge(6.0),
            art.sprite(look),
        ));
    };
    part(0.0, Look::Engine { plough: true });
    for car in 0..CARS {
        let number = car as u8 + 1;
        part(car_start(car), Look::ClosedCar { number, lit: true });
    }
    let lamp = |radius: f32, power: f32| Glow {
        color: red,
        radius,
        power,
        flicker: 0.05,
        lift: 0.0,
        in_train: false,
        halo: Some(Halo {
            radius: radius * 0.25,
            power: 1.2,
            lift: 0.0,
        }),
    };
    commands.spawn((
        crate::InRun,
        Sweep,
        Soft,
        Pos::new(0.9, 9.5, FLOOR + 30.0),
        Layer::Train,
        Visibility::default(),
        Glow {
            color: Vec3::new(1.0, 0.42, 0.24),
            halo: None,
            ..lamp(190.0, 0.0)
        },
    ));
    // The lamp ahead, and what falls out of the windows of each car.
    let mut lamps = vec![(-11.0, lamp(330.0, 4.0))];
    lamps.extend((0..CARS).map(|car| (car_start(car) + 4.5, lamp(170.0, 1.5))));
    for (along, glow) in lamps {
        commands.spawn((
            crate::InRun,
            Passing(along),
            Pos::new(TRACK_X + 4.4, 200.0, 46.0),
            Layer::FarSide,
            Visibility::default(),
            glow,
        ));
    }
}

/// Sparks and smoke across the car, all of them the way the wind goes.
fn tear_the_fire_out(commands: &mut Commands, art: &Art, stove: Pos) {
    let door = Pos {
        tile: stove.tile + Vec2::new(0.0, 0.6),
        height: FLOOR + 10.0,
    };
    let hot = Color::srgb(1.8, 0.9, 0.3);
    spray(commands, art, door, Layer::Train, hot, 30);
    for index in 0..70 {
        let uneven = |by: f32| (index as f32 * by).fract();
        commands.spawn((
            speck(art, hot, 1.0 + uneven(0.31).round()),
            Particle {
                drift: Vec2::new(2.0 * uneven(0.618) - 0.6, 3.0 + 7.0 * uneven(0.414)),
                rise: 10.0 + 60.0 * uneven(0.732),
                gravity: 70.0,
                left: 0.5 + 1.1 * uneven(0.27),
            },
            door,
            Layer::Train,
            Nudge(1.0),
            Soft,
        ));
    }
    steam(
        commands,
        art,
        door,
        Layer::Train,
        Vec2::Y * 3.0,
        14,
        0.9,
        1.6,
    );
}

/// The lamps of the engine hang on the same boiler as those in the cars.
pub fn light_the_engine(
    time: Res<Time>,
    run: Res<Run>,
    opening: Res<Opening>,
    mut lamps: Query<(&EngineLamp, &mut Glow)>,
) {
    let reaches = 1.0 - (-7.0 * time.delta_secs()).exp();
    for (lamp, mut glow) in &mut lamps {
        let is_lit = match (opening.at, run.journey) {
            (_, Journey::Rolling) => true,
            (Some(at), _) => at < LAMPS_GO[lamp.order],
            _ => run.is_lit(0),
        };
        let aim = if is_lit { lamp.power } else { 0.0 };
        glow.power += (aim - glow.power) * reaches;
        let share = glow.power / lamp.power;
        if let Some(halo) = &mut glow.halo {
            halo.power = 0.9 * share;
        }
    }
}

/// The first ride goes out of the night into the morning.
pub fn bring_the_morning(time: Res<Time>, opening: Res<Opening>, mut run: ResMut<Run>) {
    let is_awake = !opening.is_on() && run.fire.lights_lamps();
    if run.trips == 0 && run.hour < MORNING && is_awake {
        run.hour = (run.hour + MORNING_COMES * time.delta_secs()).min(MORNING);
    }
}
