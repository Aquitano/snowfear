//! Finite things the player takes along and puts to use.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look, WireState, models::FLOOR},
    cold::Warms,
    controls::Controls,
    effects::{Effects, Say},
    ground::Ground,
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos, by_place},
    journey::Blackout,
    menu::Menus,
    player::{BurningFlare, Dropped, FLARE_SECONDS, Mate, Player, direction_index, other_than},
    ride::Ride,
    run::{Loot, NAMES, Person, Run},
    sound::{By, Cue, CueAt},
    stops::AtStop,
    strangers::Stranger,
    train::TRAIN_WIDTH,
    view::{Glow, Halo},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gear {
    Flare,
    /// A tin of burning coal. Set it down and it warms whoever stands by it for a while.
    FireCan,
    /// A wire with bells. Set it down and it rings when something passes.
    BellLine,
}

impl Gear {
    pub const ALL: [Gear; 3] = [Gear::Flare, Gear::FireCan, Gear::BellLine];

    pub fn name(self) -> &'static str {
        match self {
            Gear::Flare => "flare",
            Gear::FireCan => "fire can",
            Gear::BellLine => "bell line",
        }
    }

    pub fn key_does(self) -> &'static str {
        match self {
            Gear::Flare | Gear::FireCan => "lights it",
            Gear::BellLine => "sets it",
        }
    }

    pub fn look(self) -> Look {
        match self {
            Gear::Flare => Look::FlareStick,
            Gear::FireCan => Look::FireCan { lit: false },
            Gear::BellLine => Look::BellLine,
        }
    }
}

/// What the player leaves home with. Each is worth five scrap at the workbench.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kit {
    Signalman,
    Stoker,
    Trapper,
}

impl Kit {
    pub const ALL: [Kit; 3] = [Kit::Signalman, Kit::Stoker, Kit::Trapper];

    pub fn name(self) -> &'static str {
        match self {
            Kit::Signalman => "Signalman",
            Kit::Stoker => "Stoker",
            Kit::Trapper => "Trapper",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Kit::Signalman => {
                "Your first job. 3 flares, which they keep away from, and a bell line that rings and trips whatever crosses it."
            }
            Kit::Stoker => {
                "Your last job. 1 flare and 2 fire cans. A can warms you for half a minute outside. They come to look at it."
            }
            Kit::Trapper => {
                "Your father's. 1 flare, a fire can they come to look at, and a bell line to trip them on the way."
            }
        }
    }

    /// How many of each kind of gear, in the order of `Gear::ALL`.
    pub fn contents(self) -> [u32; 3] {
        match self {
            Kit::Signalman => [3, 0, 1],
            Kit::Stoker => [1, 2, 0],
            Kit::Trapper => [1, 1, 1],
        }
    }
}

impl Person {
    pub fn count(&self, gear: Gear) -> u32 {
        self.gear[gear as usize]
    }

    pub fn count_mut(&mut self, gear: Gear) -> &mut u32 {
        &mut self.gear[gear as usize]
    }

    pub fn equip(&mut self, kit: Kit) {
        self.gear = kit.contents();
    }
}

#[derive(Component)]
pub struct BurningCan {
    left: f32,
}

const CAN_SECONDS: f32 = 36.0;
/// How long it takes to die down at the end.
const CAN_FADES: f32 = 9.0;
const CAN_POWER: f32 = 1.3;
const CAN_HALO: f32 = 0.2;

/// A wire between two pegs, across the way its owner was looking.
#[derive(Component)]
pub struct BellWire {
    /// Eighths of a turn, 0 to 3.
    direction: u8,
    aboard: bool,
    /// Seconds the bells still swing.
    swings: f32,
    /// Something has torn it down.
    broken: bool,
}

/// Half the length of a wire, in tiles.
pub const WIRE_HALF: f32 = 0.9;
const WIRE_TRIPS: f32 = 0.3;
const WIRE_HEARS: f32 = 1.5;
/// How often a lurch of the train is enough.
const LURCH_RINGS: f32 = 0.33;
const SWING_SECONDS: f32 = 1.4;

impl BellWire {
    fn look(&self) -> Look {
        let state = match self.swings {
            left if left > 0.0 && ((left * 9.0) as u32).is_multiple_of(2) => WireState::SwingsBack,
            left if left > 0.0 => WireState::SwingsForth,
            _ if self.broken => WireState::Broken,
            _ => WireState::Set,
        };
        Look::BellWire {
            direction: self.direction,
            state,
        }
    }

    fn distance(&self, middle: Vec2, to: Vec2) -> f32 {
        let along = Vec2::from_angle(self.direction as f32 * std::f32::consts::FRAC_PI_4);
        let away = to - middle;
        let nearest = away.dot(along).clamp(-WIRE_HALF, WIRE_HALF);
        away.distance(along * nearest)
    }
}

pub fn use_gear(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    menu: Res<Menus>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    players: Query<(&Player, &Pos, &Controls, &Target)>,
    strangers: Query<&Stranger>,
) {
    let crew: Vec<Mate> = players
        .iter()
        .map(|(player, pos, ..)| Mate::of(player, pos))
        .collect();
    let wanted = players
        .iter()
        .flat_map(|player| Gear::ALL.map(|gear| (player, gear)))
        .filter(|((.., controls, _), gear)| controls.gear[*gear as usize].just);
    for ((player, pos, _, target), gear) in wanted {
        if menu.holds(player.who) || !player.is_up() {
            continue;
        }
        let who = player.who;
        let mut tell = |line: String| {
            say.write(Say::to(who, line));
        };
        if run.crew[who].count(gear) == 0 {
            let lender = other_than(&crew, who).filter(|other| {
                other.can_hand_over(player.aboard, pos.tile) && run.crew[other.who].count(gear) > 0
            });
            let Some(lender) = lender else {
                tell(format!("No {} left.", gear.name()));
                continue;
            };
            *run.crew[lender.who].count_mut(gear) -= 1;
            *run.crew[who].count_mut(gear) += 1;
            cues.write(By(who, Cue::PickUp));
            tell(format!("{} hands you a {}.", lender.name(), gear.name()));
            say.write(Say::to(
                lender.who,
                format!("{} takes a {} from your belt.", NAMES[who], gear.name()),
            ));
            continue;
        }
        if player.aboard && gear != Gear::BellLine {
            let is_held_to_something = gear == Gear::Flare
                && (target.action == Some(Action::Belonging)
                    || strangers.iter().any(|stranger| stranger.aboard));
            if !is_held_to_something {
                tell("Not in here. One fire aboard is enough.".into());
            }
            continue;
        }
        *run.crew[who].count_mut(gear) -= 1;
        let mut ahead = ground.slide(pos.tile, player.facing * 0.8, player.aboard);
        if !player.aboard {
            ahead.x = ahead.x.max(TRAIN_WIDTH + 0.3);
        }
        match gear {
            Gear::Flare => {
                cues.write(By(who, Cue::FlareLit));
                light_flare(&mut commands, &art, ahead);
            }
            Gear::FireCan => {
                cues.write(By(who, Cue::FireLit));
                tell("The coal catches. It will burn for half a minute.".into());
                light_can(&mut commands, &art, ahead);
            }
            Gear::BellLine => {
                cues.write(By(who, Cue::BellSet));
                set_wire(&mut commands, &art, ahead, player);
            }
        }
    }
}

fn light_flare(commands: &mut Commands, art: &Art, tile: Vec2) {
    commands.spawn((
        crate::InRun,
        AtStop,
        BurningFlare {
            left: FLARE_SECONDS,
        },
        Warms {
            reach: 2.5,
            per_second: 1.0,
        },
        Pos { tile, height: 0.0 },
        Layer::NearSide,
        art.sprite(Look::FlareStick),
        Glow {
            color: Vec3::new(1.0, 0.2, 0.22),
            radius: 170.0,
            power: 1.6,
            flicker: 0.25,
            lift: 6.0,
            in_train: false,
            halo: Some(Halo {
                radius: 60.0,
                power: 0.5,
                lift: 4.0,
            }),
        },
    ));
}

fn light_can(commands: &mut Commands, art: &Art, tile: Vec2) {
    commands.spawn((
        crate::InRun,
        AtStop,
        BurningCan { left: CAN_SECONDS },
        Warms {
            reach: 2.0,
            per_second: 1.2,
        },
        Pos { tile, height: 0.0 },
        Layer::NearSide,
        art.sprite(Look::FireCan { lit: true }),
        Glow {
            color: Vec3::new(1.0, 0.5, 0.2),
            radius: 130.0,
            power: CAN_POWER,
            flicker: 0.18,
            lift: 8.0,
            in_train: false,
            halo: Some(Halo {
                radius: 30.0,
                power: CAN_HALO,
                lift: 9.0,
            }),
        },
    ));
}

/// A wire that is up is loot like any other, until something rings it.
fn set_wire(commands: &mut Commands, art: &Art, tile: Vec2, player: &Player) {
    let wire = BellWire {
        direction: (direction_index(player.facing) + 2) % 4,
        aboard: player.aboard,
        swings: 0.0,
        broken: false,
    };
    let sprite = art.sprite(wire.look());
    let (height, layer) = if player.aboard {
        (FLOOR, Layer::Train)
    } else {
        (0.0, Layer::NearSide)
    };
    let mut entity = commands.spawn((
        crate::InRun,
        wire,
        Dropped(Loot::BellLine),
        Action::PickUp,
        Pos { tile, height },
        layer,
        Nudge(-0.2),
        sprite,
    ));
    if !player.aboard {
        entity.insert(AtStop);
    }
}

pub fn burn_cans(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut cues: MessageWriter<CueAt>,
    mut cans: Query<(Entity, &mut BurningCan, &mut Glow, &Pos)>,
) {
    for (entity, mut can, mut glow, pos) in &mut cans {
        can.left -= time.delta_secs().min(0.05);
        if can.left <= 0.0 {
            cues.write(CueAt {
                cue: Cue::FireOut,
                tile: pos.tile,
            });
            commands
                .entity(entity)
                .remove::<(BurningCan, Warms, Glow)>()
                .insert(art.sprite(Look::BurntCan));
            continue;
        }
        let strength = (can.left / CAN_FADES).min(1.0);
        glow.power = CAN_POWER * (0.25 + 0.75 * strength);
        glow.flicker = 0.18 + 0.3 * (1.0 - strength);
        if let Some(halo) = &mut glow.halo {
            halo.power = CAN_HALO * strength;
        }
    }
}

/// A stranger who walks into a wire tears it down, and so does anything that takes a new place near
/// it in a tunnel. A lurch of the train only shakes the bells, and sounds the same.
pub fn ring_bells(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    blackout: Res<Blackout>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    ride: Res<Ride>,
    mut rings: MessageWriter<CueAt>,
    mut wires: Query<(Entity, &mut BellWire, &Pos, &mut Sprite, &mut Anchor)>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
) {
    let stirred = run.stirred.take();
    let shaken = ride.lurched && stirred.is_none() && run.rng.f32() < LURCH_RINGS;
    for (entity, mut wire, pos, mut sprite, mut anchor) in &mut wires {
        if wire.swings > 0.0 {
            wire.swings -= time.delta_secs();
            art.repaint(wire.look(), Color::WHITE, &mut sprite, &mut anchor);
        }
        if wire.broken {
            continue;
        }
        let tripped = strangers
            .iter_mut()
            .filter(|(stranger, at)| {
                stranger.aboard == wire.aboard && wire.distance(pos.tile, at.tile) < WIRE_TRIPS
            })
            .min_by(|(_, a), (_, b)| by_place(a, b));
        let passed =
            wire.aboard && stirred.is_some_and(|at| wire.distance(pos.tile, at) < WIRE_HEARS);
        wire.broken = tripped.is_some() || passed;
        if !wire.broken && !(wire.aboard && shaken) {
            continue;
        }
        if let Some((mut stranger, _)) = tripped {
            stranger.stumble();
            effects.jolt_all(1.0);
        }
        wire.swings = SWING_SECONDS;
        rings.write(CueAt {
            cue: Cue::BellRings,
            tile: pos.tile,
        });
        say.write(Say::new(if blackout.is_running() {
            "The bells rang while you slept."
        } else {
            "The bells ring."
        }));
        if wire.broken {
            commands.entity(entity).remove::<(Dropped, Action)>();
        }
    }
}
