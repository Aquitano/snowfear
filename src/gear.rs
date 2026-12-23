//! Finite things the player takes along and puts to use.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    cold::Warms,
    controls::Controls,
    effects::Say,
    ground::Ground,
    interact::{Action, Target},
    iso::{Layer, Pos},
    menu::Menus,
    player::{BurningFlare, FLARE_SECONDS, Mate, Player, other_than},
    run::{NAMES, Person, Run},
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
}

impl Gear {
    pub const ALL: [Gear; 2] = [Gear::Flare, Gear::FireCan];

    pub fn name(self) -> &'static str {
        match self {
            Gear::Flare => "flare",
            Gear::FireCan => "fire can",
        }
    }

    pub fn look(self) -> Look {
        match self {
            Gear::Flare => Look::FlareStick,
            Gear::FireCan => Look::FireCan { lit: false },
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
            Kit::Signalman => "Your first job. 5 flares, which they keep away from.",
            Kit::Stoker => {
                "Your last job. 1 flare and 2 fire cans. A can warms you for half a minute outside. They come to look at it."
            }
            Kit::Trapper => "Your father's. 3 flares, and a fire can they come to look at.",
        }
    }

    /// How many of each kind of gear, in the order of `Gear::ALL`.
    pub fn contents(self) -> [u32; 2] {
        match self {
            Kit::Signalman => [5, 0],
            Kit::Stoker => [1, 2],
            Kit::Trapper => [3, 1],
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
        if player.aboard {
            let is_held_to_something = gear == Gear::Flare
                && (target.action == Some(Action::Belonging)
                    || strangers.iter().any(|stranger| stranger.aboard));
            if !is_held_to_something {
                tell("Not in here. One fire aboard is enough.".into());
            }
            continue;
        }
        *run.crew[who].count_mut(gear) -= 1;
        let mut ahead = ground.slide(pos.tile, player.facing * 0.8, false);
        ahead.x = ahead.x.max(TRAIN_WIDTH + 0.3);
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
