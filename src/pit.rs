//! Pit 4. The cart has one load and two ways out. The points can still be changed
//! until somebody opens the steam valve. Only the drill leaves the stop with the train.

use bevy::{platform::collections::HashSet, prelude::*};

use crate::{
    art::{Art, Frozen, Look},
    controls::{Button, Controls},
    effects::{Banner, Effects, Say, flash, spray},
    fire::{Notch, steam},
    ground::Ground,
    interact::{Action, Prompt, Target},
    iso::{Layer, Pos},
    journey::{Motion, TOP_SPEED},
    lamps::Soft,
    menu::Menu,
    player::Player,
    run::{Journey, Run},
    scenery::Passing,
    sound::{By, Cue, by},
    spots::UnderTheHill,
    stops::{AtStop, Stop},
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
    train::ENGINE_LENGTH,
    view::Glow,
};

// In world tiles, on the narrow rails drawn by stops::rails.
const FACE: Vec2 = Vec2::new(26.5, 1.5);
const FORK: Vec2 = Vec2::new(19.5, 1.5);
const BEND: Vec2 = Vec2::new(13.5, 1.5);
const MOUTH: Vec2 = Vec2::new(13.5, 8.5);
const PLATFORM: Vec2 = Vec2::new(5.5, 8.5);
const BARRIER: Vec2 = Vec2::new(19.5, 3.5);
const DRILL: Vec2 = Vec2::new(19.5, 5.5);
const POINTS: Vec2 = Vec2::new(19.5, 0.5);
// The far side of the line keeps the red wheel clear of the foreground wall.
const VALVE: Vec2 = Vec2::new(22.5, 0.5);
const MINERS: [Vec2; 2] = [Vec2::new(15.5, 1.5), Vec2::new(24.5, 0.5)];
const LOAD: u32 = 8;
const SPEED: f32 = 6.5;
/// Seconds to draw the thawing miners onto the line.
const HISS: f32 = 1.5;
const BLUE: Vec3 = Vec3::new(0.42, 0.8, 1.0);
const AMBER: Vec3 = Vec3::new(1.0, 0.55, 0.18);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Track {
    Home,
    Spur,
}

impl Track {
    /// Position along the rails and whether the cart has reached the end of them.
    fn at(self, mut distance: f32) -> (Vec2, bool) {
        let stops: &[Vec2] = match self {
            Self::Home => &[FORK, BEND, MOUTH, PLATFORM],
            Self::Spur => &[FORK, BARRIER],
        };
        let mut from = FACE;
        for &to in stops {
            let length = from.distance(to);
            if distance < length {
                return (from.lerp(to, distance / length), false);
            }
            distance -= length;
            from = to;
        }
        (from, true)
    }

    fn points(self) -> (Look, Glow) {
        let to_drill = self == Self::Spur;
        let color = if to_drill { AMBER } else { BLUE };
        (
            Look::MinePoints { to_drill },
            Glow::new(color, 80.0, 1.25).lifted(22.0),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Cart {
    #[default]
    Idle,
    Set(Track),
    Rolling {
        to: Track,
        by: usize,
        seconds: f32,
    },
    Breached,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Drill {
    #[default]
    Missing,
    Mounted {
        ready_on: u32,
    },
    IceAhead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Handle {
    Points,
    // A turn of the points changes the action, so a half-open valve must be held anew.
    Steam(Track),
    Drill,
}

impl Handle {
    pub fn available(self, run: &Run) -> bool {
        run.journey == Journey::Docked(Stop::Pit)
            && match self {
                Self::Points => matches!(run.cart, Cart::Set(_)) && run.drill == Drill::Missing,
                Self::Steam(to) => run.cart == Cart::Set(to),
                Self::Drill => run.cart == Cart::Breached && run.drill == Drill::Missing,
            }
    }

    pub fn prompt(self, run: &Run) -> Prompt {
        let key = Button::Use;
        match self {
            Self::Points if run.cart == Cart::Set(Track::Home) => {
                Prompt::press(key, format!("{LOAD} coal selected. Switch to the drill"))
            }
            Self::Points => Prompt::press(key, format!("Drill selected. Switch to {LOAD} coal")),
            Self::Steam(Track::Home) => Prompt::hold(
                key,
                format!("Wake the miners. Send {LOAD} coal to the train"),
            ),
            Self::Steam(Track::Spur) => Prompt::hold(
                key,
                format!("Wake the miners. Ram the boards and lose the cart's {LOAD} coal"),
            ),
            Self::Drill => Prompt::hold(key, "Fit the ice drill to the engine"),
        }
    }
}

#[derive(Component)]
pub struct Wagon;
#[derive(Component)]
pub struct Boards;
#[derive(Component)]
pub struct FrozenMiner;
#[derive(Component)]
pub struct SteamValve;

pub fn set_up(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    offset: f32,
    blocked: &mut HashSet<IVec2>,
    cover: &mut HashSet<IVec2>,
) {
    run.cart = Cart::Set(Track::Home);
    let at = |tile| Pos::at(tile + Vec2::Y * offset, 0.0);
    let part = |tile, look| {
        (
            AtStop,
            UnderTheHill,
            at(tile),
            Layer::NearSide,
            art.sprite(look),
        )
    };
    let (lever, light) = Track::Home.points();
    commands.spawn((
        part(POINTS, lever),
        Soft,
        light,
        Action::Pit(Handle::Points),
    ));
    commands.spawn((
        part(VALVE, Look::SteamValve),
        SteamValve,
        Soft,
        Glow::new(AMBER, 86.0, 1.0).lifted(19.0),
        Action::Pit(Handle::Steam(Track::Home)),
    ));
    commands.spawn((part(FACE, Look::MineCart), Wagon));
    commands.spawn((part(BARRIER, Look::Barricade), Boards));
    for tile in MINERS {
        commands.spawn((
            part(tile, Look::FrozenMiner),
            FrozenMiner,
            Soft,
            Glow::new(BLUE, 70.0, 0.85).lifted(28.0),
        ));
    }
    for tile in [POINTS, VALVE, BARRIER, FACE].into_iter().chain(MINERS) {
        blocked.insert(tile.floor().as_ivec2());
    }
    cover.insert(BARRIER.floor().as_ivec2());
    if run.drill == Drill::Missing {
        commands.spawn((
            part(DRILL, Look::IceDrill),
            Soft,
            Glow::new(AMBER, 78.0, 1.1).lifted(16.0),
            Action::Pit(Handle::Drill),
        ));
    }
}

pub fn work(
    mut commands: Commands,
    time: Res<Time>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
    valve: Query<Entity, With<SteamValve>>,
    miners: Query<Entity, With<FrozenMiner>>,
) {
    let (mut player, mut target) = player.into_inner();
    let (Some(Action::Pit(handle)), Some(entity)) = (target.action, target.entity) else {
        return;
    };
    if menu.is_open() || player.dazed > 0.0 || run.ending.is_some() || !handle.available(&run) {
        return;
    }
    let key = controls.of(Button::Use);
    if handle != Handle::Points && !player.work(&mut target, key.held, time.delta_secs(), 0.8) {
        return;
    }
    match handle {
        Handle::Points => {
            if !key.just {
                return;
            }
            let Ok(valve) = valve.single() else { return };
            let to = match run.cart {
                Cart::Set(Track::Home) => Track::Spur,
                _ => Track::Home,
            };
            run.cart = Cart::Set(to);
            let (lever, light) = to.points();
            commands.entity(entity).insert((art.sprite(lever), light));
            commands
                .entity(valve)
                .insert(Action::Pit(Handle::Steam(to)));
            cues.write(by(Cue::WheelTurns));
            say.write(Say::new(match to {
                Track::Home => "To the train. Open the red valve to send the coal home.",
                Track::Spur => "To the boards. Open the red valve to break through.",
            }));
        }
        Handle::Steam(to) => {
            run.cart = Cart::Rolling {
                to,
                by: run.turn(),
                seconds: -HISS,
            };
            run.make_sound(3.0);
            ground.unblock(FACE.as_ivec2());
            for frozen in &miners {
                commands.entity(frozen).despawn();
            }
            // Spawn in map order, regardless of the order the old figures were drawn in.
            for tile in MINERS {
                ground.unblock(tile.as_ivec2());
                let other = new_stranger(Breed::Walker, false).hunt_at_once();
                spawn_stranger(&mut commands, &art, tile, 0.0, other).insert(AtStop);
                spray(
                    &mut commands,
                    &art,
                    Pos::at(tile, 16.0),
                    Layer::NearSide,
                    Color::srgb(0.6, 0.9, 1.0),
                    16,
                );
            }
            steam(
                &mut commands,
                &art,
                Pos::at(VALVE, 14.0),
                Layer::NearSide,
                Vec2::NEG_X,
                10,
                1.0,
                HISS,
            );
            cues.write(by(Cue::ValveOpens));
            say.write(Say::new("Draw them onto the rails!"));
        }
        Handle::Drill => {
            run.drill = Drill::Mounted {
                ready_on: run.trips + 1,
            };
            commands.entity(entity).despawn();
            commands.spawn((
                crate::InRun,
                Pos::new(2.0, -ENGINE_LENGTH, 10.0),
                Layer::Train,
                art.sprite(Look::IceDrill),
            ));
            cues.write(by(Cue::Built));
            say.write(Say::new(
                "Ice drill fitted. At an ice cut, turn the fire to full.",
            ));
        }
    }
}

pub fn roll(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut wagon: Query<(Entity, &mut Pos, &mut Sprite), With<Wagon>>,
    boards: Query<Entity, With<Boards>>,
    mut strangers: Query<(&mut Stranger, &Pos), Without<Wagon>>,
) {
    let Cart::Rolling {
        to,
        by: who,
        seconds,
    } = run.cart
    else {
        return;
    };
    if run.journey != Journey::Docked(Stop::Pit) {
        run.cart = Cart::Idle;
        return;
    }
    let Ok((entity, mut at, mut sprite)) = wagon.single_mut() else {
        return;
    };
    let now = seconds + time.delta_secs();
    run.cart = Cart::Rolling {
        to,
        by: who,
        seconds: now,
    };
    if now < 0.0 {
        return;
    }
    if seconds < 0.0 {
        cues.write(by(Cue::Uncoupled));
    }
    let (tile, arrived) = to.at(now * SPEED);
    if at.tile.y < 8.0 && tile.y >= 8.0 {
        commands
            .entity(entity)
            .remove::<UnderTheHill>()
            .insert(Visibility::Visible);
    }
    sprite.flip_x = tile.y > at.tile.y;
    at.tile = tile;
    // The wagon hits everyone on the line in the same step. No player can run over a friend.
    let by_seat = run.person(who).map(|_| who);
    for (mut other, there) in &mut strangers {
        if !other.aboard && there.tile.distance(tile) < 0.85 && other.health() > 0.0 {
            let damage = other.health();
            other.hurt(damage, Vec2::ZERO, false, by_seat);
        }
    }
    if !arrived {
        return;
    }
    commands.entity(entity).despawn();
    match to {
        Track::Home => {
            run.cart = Cart::Idle;
            run.coal += LOAD;
            cues.write(by(Cue::Emptied));
            say.write(Say::new(format!("The cart delivered {LOAD} coal.")));
        }
        Track::Spur => {
            run.cart = Cart::Breached;
            ground.unblock(BARRIER.as_ivec2());
            for entity in &boards {
                commands.entity(entity).despawn();
            }
            spray(
                &mut commands,
                &art,
                *at,
                Layer::NearSide,
                Color::srgb(0.9, 0.58, 0.24),
                30,
            );
            flash(&mut commands, *at, AMBER, 120.0, 2.0, 0.3);
            effects.jolt(7.0);
            cues.write(by(Cue::Collapse));
            say.write(Say::new(
                "The coal is gone. Take the drill behind the broken boards.",
            ));
        }
    }
}

/// Distance to the stop in seconds of normal running. Even at full fire the crew gets almost
/// six seconds to decide. The cut ends before the ordinary approach and braking start.
const AT_ICE: f32 = 20.0;
const SAVED: f32 = 8.0;
const SCRAP: u32 = 4;

impl Drill {
    pub fn ready(self, trip: u32) -> bool {
        matches!(self, Self::Mounted { ready_on } if trip >= ready_on)
    }

    pub fn meet_ice(&mut self, banner: &mut Banner) {
        *self = Self::IceAhead;
        banner.show(
            "Ice ahead",
            format!("Full fire at the ridge opens a shortcut worth {SCRAP} scrap."),
        );
    }

    pub fn sign(run: &Run, left: f32, speed: f32) -> String {
        if !run.fire.turns_wheels() {
            return "ICE AHEAD   STOKE THE FIRE".into();
        }
        let seconds = ((left - AT_ICE) * TOP_SPEED / speed.max(1.0)).ceil();
        let action = if run.fire.notch == Notch::Full {
            "DRILL READY"
        } else {
            "GO FULL"
        };
        format!("ICE IN {seconds:.0} S   {action}")
    }
}

#[derive(Component)]
pub struct Ice;

/// The ordinary line goes round the ridge. Keep both the destination and the time already
/// travelled. The reward belongs to the train, independent of who turned the regulator.
pub fn cut(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    motion: Res<Motion>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    mut effects: ResMut<Effects>,
    mut ice: Query<(Entity, &mut Pos), With<Ice>>,
) {
    if run.drill != Drill::IceAhead {
        return;
    }
    // A forced chase or tunnel cancels the offer. A jump to the next stop can skip it entirely.
    let approach = match run.journey {
        Journey::Leg { to, left }
            if !run.rival.is_hunting()
                && motion.tunnel.is_none()
                && left > crate::journey::ARRIVING + SAVED =>
        {
            Some((to, left))
        }
        _ => None,
    };
    if let Some((_, left)) = approach
        && left > AT_ICE
    {
        let y = -ENGINE_LENGTH - (left - AT_ICE) * TOP_SPEED;
        if ice.is_empty() {
            for x in -1..=4 {
                let piece = match x {
                    -1 => Frozen::Spire(0),
                    4 => Frozen::Spire(2),
                    _ => Frozen::Block,
                };
                commands.spawn((
                    crate::InRun,
                    Ice,
                    Pos::new(x as f32 + 0.5, y, 0.0),
                    Layer::FarSide,
                    art.sprite(Look::Frozen(piece)),
                ));
            }
        }
        for (_, mut pos) in &mut ice {
            pos.tile.y = y;
        }
        return;
    }
    let breaks_through =
        approach.is_some() && run.fire.notch == Notch::Full && run.fire.turns_wheels();
    for (entity, pos) in &ice {
        let x = pos.tile.x;
        if breaks_through && !(0.0..4.0).contains(&x) {
            let layer = if x < 0.0 {
                Layer::FarSide
            } else {
                Layer::NearSide
            };
            commands
                .entity(entity)
                .remove::<Ice>()
                .insert((layer, Passing::beside_line(layer)));
        } else {
            commands.entity(entity).despawn();
        }
    }
    // Leave room for regular tunnels and other encounters even if the crew always goes round.
    let wait = match (approach, breaks_through) {
        (None, _) => 1,
        (_, false) => 2,
        (_, true) => 3,
    };
    run.drill = Drill::Mounted {
        ready_on: run.trips + wait,
    };
    let Some((to, left)) = approach else { return };
    if !breaks_through {
        banner.show(
            "Around the ice",
            "The drill will be ready after the next ride.",
        );
        return;
    }
    run.journey = Journey::Leg {
        to,
        left: left - SAVED,
    };
    run.scrap += SCRAP;
    let nose = Pos::new(2.0, -ENGINE_LENGTH, 16.0);
    flash(&mut commands, nose, BLUE, 260.0, 3.0, 0.5);
    spray(
        &mut commands,
        &art,
        nose,
        Layer::TrainFront,
        Color::srgb(0.7, 0.9, 1.0),
        50,
    );
    effects.jolt(9.0);
    cues.write(by(Cue::IceBreaks));
    banner.show(
        "Through the ice",
        format!("Shortcut taken. {SCRAP} scrap in the stores."),
    );
}
