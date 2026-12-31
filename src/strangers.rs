//! Everything that comes at the player. All of them warn before they strike, and whoever hits them in
//! that moment throws them off their feet.

use crate::dice::Dice;
use bevy::{ecs::system::EntityCommands, math::ops, prelude::*, sprite::Anchor};

use crate::{
    arms::{Gun, spawn_nail},
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures, Guise},
        custodian::{self, Frame as Rig},
        figures::{Figures, Legs, Pose, TWO_STEPS, Tool},
        models::FLOOR,
    },
    blood::Blood,
    bodies::begin_to_fall,
    body::{Above, Stance, ahead_at, legs_under, muzzle, spawn_above},
    bosses::{self, Bout},
    effects::{Banner, Cloud, Effects, Particle, STRUCK, Say, flash, speck, spray},
    flare::{FEARED, Shunned},
    furnish::walkable_near,
    ground::{Ground, Side, within_reach},
    iso::{Born, Layer, Nudge, Pos, by_place, by_turn, project},
    journey::Motion,
    lamps::Soft,
    loot::{Chance, Trembles},
    natives::{Harm, Hide, stoker},
    own::Own,
    player::{Player, direction_index, hurt},
    rival::{DECK_X, OnRival, Radio},
    run::{Belonging, Journey, Run, SEATS, Toll},
    sound::{By, Cue, CueAt},
    spots::BEAM_CIRCLES,
    stops::{AtStop, BossKind, Land, boss_breed},
    traces::Treads,
    train::{DOOR_Y, FOUND, FURNITURE, Kind, TRAIN_WIDTH, car_at, car_start},
    view::Glow,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Breed {
    #[default]
    Walker,
    /// On all fours. Fast, and jumps.
    Crawler,
    /// Slow until it charges.
    Brute,
    /// Keeps away and fires nails.
    Shooter,
    /// Looks like the player, and only moves while nobody looks.
    Double,
    /// Drives the train behind.
    Driver,
    /// The refuelling crane that guards the core.
    Custodian,
    /// District guards. They stay near their machinery.
    Ballista,
    Skimmer,
    Mender,
    /// In the city. Blind, and goes for noise.
    Listener,
    /// In the ice desert. Comes up under whoever stands still.
    Burrower,
    /// In the institute. What they did to it goes on.
    Subject,
    /// In the woods. Circles behind the trees until one looks away.
    Stalker,
    /// In the works. Carries the fire with it.
    Stoker,
    /// In the waste. Comes with the wind.
    Drifter,
    /// The boss of the foundry.
    Smelter,
    /// The boss of the sawmill.
    Sawyer,
    /// The boss of the observatory.
    Stargazer,
    /// The boss of the breakwater.
    Icebound,
    /// The boss of the flooded station.
    Drowned,
    /// The boss of the city.
    Tenant,
    /// The boss of the ice desert.
    Maw,
    /// The boss of the institute.
    Specimen,
}

struct Traits {
    health: f32,
    /// Tiles per second.
    speed: f32,
    /// Seconds of warning.
    winds: f32,
    /// In tiles.
    reach: f32,
    damage: f32,
    embers: u32,
    /// 1 takes the full push of a blow.
    light: f32,
    /// From its middle to where a blow or a bullet meets it, in tiles.
    girth: f32,
    /// How high the middle of its picture is, in pixels.
    chest: f32,
}

impl Breed {
    fn traits(self) -> Traits {
        match self {
            Breed::Walker => Traits {
                health: 12.0,
                speed: 2.85,
                winds: 0.5,
                reach: 1.1,
                damage: 15.0,
                embers: 2,
                light: 1.0,
                girth: 0.55,
                chest: 24.0,
            },
            Breed::Crawler => Traits {
                health: 6.0,
                speed: 4.1,
                winds: 0.38,
                reach: 2.6,
                damage: 9.0,
                embers: 1,
                light: 1.3,
                girth: 0.55,
                chest: 10.0,
            },
            Breed::Brute => Traits {
                health: 58.0,
                speed: 1.9,
                winds: 0.75,
                reach: 1.5,
                damage: 30.0,
                embers: 7,
                light: 0.25,
                girth: 1.1,
                chest: 32.0,
            },
            Breed::Shooter => Traits {
                health: 11.0,
                speed: 2.5,
                winds: 0.8,
                reach: 9.0,
                damage: 12.0,
                embers: 3,
                light: 1.0,
                girth: 0.55,
                chest: 24.0,
            },
            Breed::Double => Traits {
                health: 26.0,
                speed: 5.2,
                winds: 0.35,
                reach: 1.0,
                damage: 34.0,
                embers: 8,
                light: 0.0,
                girth: 0.5,
                chest: 18.0,
            },
            Breed::Custodian => Traits {
                health: 880.0,
                speed: 2.6,
                winds: 1.0,
                reach: 1.6,
                damage: 16.0,
                embers: 0,
                light: 0.0,
                girth: 1.3,
                chest: 41.0,
            },
            Breed::Ballista => Traits {
                health: 32.,
                speed: 1.65,
                winds: 1.15,
                reach: 10.,
                damage: 15.,
                embers: 3,
                light: 0.1,
                girth: 0.74,
                chest: 18.,
            },
            Breed::Skimmer => Traits {
                health: 15.,
                speed: 4.2,
                winds: 0.9,
                reach: 6.,
                damage: 11.,
                embers: 2,
                light: 0.85,
                girth: 0.48,
                chest: 23.,
            },
            Breed::Mender => Traits {
                health: 21.,
                speed: 2.4,
                winds: 1.45,
                reach: 7.,
                damage: 9.,
                embers: 3,
                light: 0.75,
                girth: 0.58,
                chest: 22.,
            },
            Breed::Driver => Traits {
                health: 210.0,
                speed: 3.1,
                winds: 0.6,
                reach: 9.0,
                damage: 14.0,
                embers: 0,
                light: 0.2,
                girth: 0.55,
                chest: 18.0,
            },
            Breed::Listener => Traits {
                health: 14.0,
                speed: 3.60,
                winds: 0.45,
                reach: 1.2,
                damage: 18.0,
                embers: 3,
                light: 1.00,
                girth: 0.55,
                chest: 24.0,
            },
            Breed::Burrower => Traits {
                health: 9.0,
                speed: 3.40,
                winds: 0.70,
                reach: 1.2,
                damage: 16.0,
                embers: 2,
                light: 0.80,
                girth: 0.55,
                chest: 10.0,
            },
            Breed::Subject => Traits {
                health: 22.0,
                speed: 2.60,
                winds: 0.60,
                reach: 1.3,
                damage: 16.0,
                embers: 3,
                light: 1.00,
                girth: 0.55,
                chest: 24.0,
            },
            Breed::Stalker => Traits {
                health: 10.0,
                speed: 3.80,
                winds: 0.50,
                reach: 2.4,
                damage: 14.0,
                embers: 2,
                light: 1.00,
                girth: 0.55,
                chest: 10.0,
            },
            Breed::Stoker => Traits {
                health: 22.0,
                speed: 2.00,
                winds: 0.70,
                reach: 1.5,
                damage: 18.0,
                embers: 4,
                light: 0.50,
                girth: 0.80,
                chest: 32.0,
            },
            Breed::Drifter => Traits {
                health: 12.0,
                speed: 2.80,
                winds: 0.70,
                reach: 0.0,
                damage: 10.0,
                embers: 3,
                light: 1.00,
                girth: 0.55,
                chest: 24.0,
            },
            Breed::Smelter => Traits {
                health: 640.0,
                speed: 2.00,
                winds: 0.80,
                reach: 0.0,
                damage: 26.0,
                embers: 7,
                light: 0.10,
                girth: 1.10,
                chest: 38.0,
            },
            Breed::Sawyer => Traits {
                health: 580.0,
                speed: 4.00,
                winds: 0.50,
                reach: 2.6,
                damage: 20.0,
                embers: 7,
                light: 0.10,
                girth: 0.90,
                chest: 14.0,
            },
            Breed::Stargazer => Traits {
                health: 640.0,
                speed: 2.40,
                winds: 0.80,
                reach: 0.0,
                damage: 14.0,
                embers: 7,
                light: 0.10,
                girth: 0.70,
                chest: 40.0,
            },
            Breed::Icebound => Traits {
                health: 600.0,
                speed: 1.90,
                winds: 0.80,
                reach: 1.6,
                damage: 28.0,
                embers: 7,
                light: 0.10,
                girth: 1.10,
                chest: 32.0,
            },
            Breed::Drowned => Traits {
                health: 540.0,
                speed: 2.10,
                winds: 0.70,
                reach: 1.6,
                damage: 24.0,
                embers: 7,
                light: 0.10,
                girth: 1.10,
                chest: 32.0,
            },
            Breed::Tenant => Traits {
                health: 640.0,
                speed: 3.00,
                winds: 0.70,
                reach: 10.0,
                damage: 18.0,
                embers: 7,
                light: 0.10,
                girth: 0.90,
                chest: 30.0,
            },
            Breed::Maw => Traits {
                health: 480.0,
                speed: 5.20,
                winds: 0.95,
                reach: 2.0,
                damage: 28.0,
                embers: 7,
                light: 0.00,
                girth: 1.40,
                chest: 34.0,
            },
            Breed::Specimen => Traits {
                health: 700.0,
                speed: 3.20,
                winds: 0.60,
                reach: 1.6,
                damage: 22.0,
                embers: 7,
                light: 0.10,
                girth: 0.90,
                chest: 28.0,
            },
        }
    }

    /// Ice does not carry it for long.
    pub fn is_heavy(self) -> bool {
        matches!(
            self,
            Breed::Brute
                | Breed::Stoker
                | Breed::Smelter
                | Breed::Icebound
                | Breed::Drowned
                | Breed::Custodian
                | Breed::Ballista
        )
    }

    pub fn is_a_boss(self) -> bool {
        BossKind::ALL.iter().any(|kind| boss_breed(*kind) == self)
    }

    pub fn is_mechanical(self) -> bool {
        self == Breed::Custodian || self.machine().is_some()
    }

    pub fn machine(self) -> Option<crate::art::watch::Kind> {
        use crate::art::watch::Kind;
        match self {
            Breed::Ballista => Some(Kind::Ballista),
            Breed::Skimmer => Some(Kind::Skimmer),
            Breed::Mender => Some(Kind::Mender),
            _ => None,
        }
    }

    /// Who lives only in this land.
    pub fn native_to(land: Land) -> Self {
        match land {
            Land::Woods => Breed::Stalker,
            Land::Works => Breed::Stoker,
            Land::Waste => Breed::Drifter,
            Land::City => Breed::Listener,
            Land::Ice => Breed::Burrower,
            Land::Institute => Breed::Subject,
        }
    }

    /// Its pictures, if it has some of its own.
    pub fn creature(self) -> Option<Creature> {
        match self {
            Breed::Walker => Some(Creature::Walker),
            Breed::Crawler => Some(Creature::Crawler),
            Breed::Brute => Some(Creature::Brute),
            Breed::Shooter => Some(Creature::Shooter),
            Breed::Listener => Some(Creature::Listener),
            Breed::Burrower => Some(Creature::Burrower),
            Breed::Subject => Some(Creature::Subject),
            Breed::Stalker => Some(Creature::Stalker),
            Breed::Stoker => Some(Creature::Stoker),
            Breed::Drifter => Some(Creature::Drifter),
            Breed::Smelter => Some(Creature::Smelter),
            Breed::Sawyer => Some(Creature::Sawyer),
            Breed::Stargazer => Some(Creature::Stargazer),
            Breed::Icebound => Some(Creature::Icebound),
            Breed::Drowned => Some(Creature::Drowned),
            Breed::Tenant => Some(Creature::Tenant),
            Breed::Maw => Some(Creature::Maw),
            Breed::Specimen => Some(Creature::Specimen),
            Breed::Double
            | Breed::Driver
            | Breed::Custodian
            | Breed::Ballista
            | Breed::Skimmer
            | Breed::Mender => None,
        }
    }

    /// How many embers fall out of it.
    pub fn embers(self) -> u32 {
        self.traits().embers
    }

    /// What a wave pays for it.
    pub fn price(self) -> u32 {
        match self {
            Breed::Crawler => 1,
            Breed::Walker => 2,
            Breed::Shooter => 3,
            Breed::Brute => 7,
            Breed::Listener => 3,
            Breed::Burrower => 2,
            Breed::Subject => 3,
            Breed::Stalker => 2,
            Breed::Stoker => 4,
            Breed::Drifter => 3,
            Breed::Double
            | Breed::Driver
            | Breed::Custodian
            | Breed::Ballista
            | Breed::Skimmer
            | Breed::Mender => 99,
            // Nobody pays for a boss.
            Breed::Smelter
            | Breed::Sawyer
            | Breed::Stargazer
            | Breed::Icebound
            | Breed::Drowned
            | Breed::Tenant
            | Breed::Maw
            | Breed::Specimen => 99,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Mood {
    /// Stands in line until something wakes it.
    #[default]
    Waiting,
    Idle(f32),
    Hunting,
    Winding(f32),
    /// Goes straight on, whatever is in the way.
    Rushing(f32, Vec2),
    /// So many nails are still to come.
    Firing(f32, u32),
    /// Steps back after a blow of its own.
    Circling(f32),
    Reeling(f32),
    /// Takes something in the train apart.
    Wrecking(f32),
}

/// Has come because the train has stood for too long.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Visit {
    /// Stands this many tiles from the door and looks at it, until it is called or somebody comes close.
    Watches(f32),
    /// Goes for the train.
    Comes,
}

/// From one train to the other, or from the snow into the train.
#[derive(Clone, Copy, Debug)]
pub struct Leap {
    pub from: Vec2,
    pub to: Vec2,
    /// 0 to 1.
    pub at: f32,
    pub seconds: f32,
    /// On which side it ends.
    pub aboard: bool,
}

impl Leap {
    pub const HIGHEST: f32 = 26.0;

    /// Goes on, and returns where that is and whether it is over.
    pub fn go_on(&mut self, dt: f32) -> (Pos, bool) {
        self.at = (self.at + dt / self.seconds).min(1.0);
        let up = ops::sin(self.at * std::f32::consts::PI) * Self::HIGHEST;
        let pos = Pos::at(self.from.lerp(self.to, self.at), FLOOR + up);
        (pos, self.at >= 1.0)
    }
}

#[derive(Component, Debug, Default)]
pub struct Stranger {
    pub breed: Breed,
    pub aboard: bool,
    is_facility_guardian: bool,
    is_boss: bool,
    boss_resistance: f32,
    boss_max_health: Option<f32>,
    /// Seconds for which a move of its own keeps it from hunting. See `bosses`.
    performs: f32,
    /// What one sees of that move, if it is not the sign before a blow.
    poses: Option<Act>,
    /// Under the ground or the water, where nobody sees it and nothing meets it.
    is_under: bool,
    /// Keeps to the dark, where one hardly sees it.
    is_hidden: bool,
    /// What it has got used to. Only `Breed::Subject` does.
    pub hide: Hide,
    /// What it looks like from now on, once a big one has changed.
    pub tint: Color,
    /// Tiles per second on top of what its kind does.
    pub haste: f32,
    pub facing: Vec2,
    /// Seconds for which it still burns.
    pub burns: f32,
    /// Seconds for which it still walks slower.
    chilled: f32,
    health: f32,
    /// Whose blow or shot was the last one, if it was one of the players.
    pub struck_by: Option<usize>,
    /// Everybody who has hit it so far. All of them have earned something when it falls.
    pub fought_by: [bool; SEATS],
    mood: Mood,
    /// Tiles it has walked, less those it went backwards.
    stride: f32,
    /// Where the stride was in the last picture, and for how many seconds it has been there.
    stood_at: f32,
    stands_for: f32,
    held_up: HeldUp,
    is_in_light: bool,
    /// Seconds for which it still keeps back after a light has driven it off.
    wavers: f32,
    act: Act,
    /// Seconds since that began.
    acts_for: f32,
    /// Seconds for which one still sees the blow it has dealt.
    follows_through: f32,
    /// Which player it was after last step.
    quarry: Option<usize>,
    route: Route,
    goal: Option<Vec2>,
    think_in: f32,
    shove: Vec2,
    /// Counts down while one sees that it has been hit.
    flinch: f32,
    leap: Option<Leap>,
    /// How many times it has fired since it last rushed.
    bursts: u32,
    /// What it winds up for is a charge and not a blow.
    charges: bool,
    /// How much of it one sees, less while it stands between the player and the picture.
    solid: f32,
    has_called: bool,
    /// Seconds for which it stands still, unless somebody hits it.
    stares: f32,
    /// What it wants to take apart in the train, by its number.
    prey: Option<u32>,
    /// A blow has met it too early in its warning, so this one opens no gap.
    is_braced: bool,
    /// A move of its own lands within `OPENS_FOR`. The ordinary hunt counts that by itself.
    pub is_about_to_land: bool,
    /// Its last blow has missed, so the next one goes where they are walking to.
    leads: bool,
    /// Seconds for which it sees the next blow of the bar coming.
    wary: f32,
    /// It has made up its mind about that.
    has_chosen: bool,
    /// Which of five places beside the train it runs to, so that they do not all jump in one.
    lane: u32,
    visit: Option<Visit>,
    /// Where it stands in line, and what it looks at from there. It makes room for a light and comes back.
    stands_at: Option<(Vec2, Vec2)>,
    /// Only noise wakes it, or a blow.
    is_asleep: bool,
    /// Where the log winch draws it, and for how many seconds.
    called: Option<(Vec2, f32)>,
}

/// The player can cross the same tile edge several times before we get around a wall.
/// Remember the destination at the time we chose a side, so small moves add up.
#[derive(Default, Debug)]
struct Route {
    destination: Vec2,
    waypoint: Option<Vec2>,
    check_in: f32,
}

impl Route {
    fn follow(
        &mut self,
        ground: &Ground,
        from: Vec2,
        to: Vec2,
        aboard: bool,
        dt: f32,
    ) -> Option<Vec2> {
        const REPLAN_DISTANCE: f32 = 1.5;
        self.check_in -= dt;
        let direct = self.waypoint == Some(self.destination);
        let arrived = !direct && self.waypoint.is_some_and(|at| from.distance(at) <= 0.1);
        let shift = self.destination.distance(to);
        let moved = shift > REPLAN_DISTANCE;
        if self.check_in <= 0.0 || arrived || moved {
            // Several who turn the same corner keep each other off its middle, so close by is enough.
            let is_near = self.waypoint.is_some_and(|at| from.distance(at) < 0.5);
            let keep = !direct && !is_near && !moved;
            let via = self.waypoint.filter(|_| keep);
            // At a turn, a small sidestep across a tile boundary can make the way back
            // look shorter. Finish routing to the same spot until the player moves on.
            let aim = if !direct && self.waypoint.is_some() && shift < 0.5 {
                self.destination
            } else {
                to
            };
            self.waypoint = ground.waypoint(from, aim, aboard, via);
            if via.is_none() || self.waypoint != via {
                self.destination = aim;
            }
            self.check_in = 0.2;
        }
        // Track the player between searches, but finish the turn if we chose a detour.
        self.waypoint
            .map(|at| if at == self.destination { to } else { at })
    }
}

/// Whether it gets on. Somebody who wants to go where nothing leads is pushed to and fro by the others,
/// and with each of these small steps it would turn around and lift its feet.
#[derive(Default, Debug)]
struct HeldUp {
    is_so: bool,
    /// Seconds since the last look, and how many tiles it has got ahead since then. Somebody who turns
    /// around is soon where they were, and still gets on.
    since: f32,
    got: f32,
}

impl HeldUp {
    /// Seconds from one look to the next, and the share of the way that is enough.
    const EVERY: f32 = 0.3;
    const GETS_ON: f32 = 0.35;

    fn look(&mut self, got: f32, speed: f32, dt: f32) -> bool {
        self.since += dt;
        self.got += got;
        if self.since >= Self::EVERY {
            self.is_so = self.got < speed * self.since * Self::GETS_ON;
            (self.since, self.got) = (0.0, 0.0);
        }
        self.is_so
    }
}

/// In front of the side door, and right behind it.
pub const OUTSIDE_THE_DOOR: Vec2 = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y + 0.5);
pub const INSIDE_THE_DOOR: Vec2 = Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y + 0.5);
/// Closer than this, somebody who only watches comes.
const WATCHES_UNTIL: f32 = 5.0;
/// How fast those in line step out of a light, and how far behind it they come back.
const MAKES_ROOM: f32 = 3.0;
const COMES_BACK_BEHIND: f32 = 0.5;
const STEPS_ASIDE: f32 = 1.5;
/// This close to the edge of a light somebody backs out of it without turning around, and keeps back for
/// so many seconds. Coming back at once would throw it to and fro in front of a light that moves.
const BACKS_OFF: f32 = 0.5;
const WAVERS_FOR: f32 = 0.6;
const DRIVERS_GUN: Gun = Gun::Organ;
const SIGHT: f32 = 7.0;
/// The share of his health below which the driver calls for the others.
const CALLS_BELOW: f32 = 0.55;
/// Closer than this, somebody is worth more than a noisy machine.
const IGNORES_THE_WINCH: f32 = 2.4;
pub const LOSES_SIGHT: f32 = 14.0;
/// How far away fresh blood draws it.
const SMELLS_BLOOD: f32 = 9.0;
const RUSHES: f32 = 8.0;
const LEAP_SECONDS: f32 = 0.5;
const WRECKS_IN: f32 = 7.0;
/// The share of those who jump over that go for the train and not for the player, the seconds between
/// two of their blows.
const RAIDS: f32 = 0.75;
const RAID_BLOW: f32 = 0.7;
/// How much faster they run on their own deck, and what is left of their warning before the jump.
const STORMS: f32 = 1.7;
const JUMPS_AFTER: f32 = 0.5;
/// Seconds between two nails from the other train.
const LOADS_ON_DECK: f32 = 4.7;
const AIMS_AGAIN_IN: f32 = 0.9;
/// A thing is taken apart from this close, in tiles.
const TAKES_APART_FROM: f32 = 1.25;
const BLOW_SECONDS: f32 = 0.24;
/// It only turns to a goal that is at least this far away.
const TURNS_FROM: f32 = 0.25;
/// For how long one sees a hit, and how many pixels it jerks back.
const FLINCHES: f32 = 0.13;
const JERKS_BACK: f32 = 4.0;
/// Whoever has not moved for this long stands.
const STANDS_AFTER: f32 = 0.1;
/// From the middle of the player to where something meets them, in tiles.
const PLAYER_GIRTH: f32 = 0.4;
/// The last seconds of a warning. It no longer turns, and a blow that comes now throws it off its feet.
pub const OPENS_FOR: f32 = 0.3;
/// The cosine of the angle beside its look in which its blow still meets somebody, and closer than this it
/// meets them anyway.
const AHEAD: f32 = 0.85;
const ON_TOP: f32 = 0.5;
/// So many go for one person at the same time. The others circle this far beyond their reach, and slower.
const AT_ONCE: usize = 2;
const WAITS_BEYOND: f32 = 0.4;
const HOLDS_WITHIN: f32 = 0.6;
const CIRCLES_AT: f32 = 0.7;
/// Whoever holds a gun could walk backwards for ever. So the light ones come so many tiles closer with the
/// last of their warning, but no closer than this, and walk to where somebody will be in so many seconds.
const LUNGES: f32 = 1.2;
const LUNGES_UP_TO: f32 = 0.9;
const CUTS_OFF: f32 = 0.4;
/// For how long something small stops the light ones.
const STAGGERS: f32 = 0.16;
/// After a blow it watches the bar for so long, and hops aside from the next one this fast.
const WARY_FOR: f32 = 1.5;
const HOPS: f32 = 10.0;
const HOPS_FOR: f32 = 0.18;
/// Only a little red while it stands open, so that one still sees what its arms do.
const OPEN: Color = Color::linear_rgb(3.4, 1.7, 1.5);
/// Seconds before a charge in which it no longer turns, so that there is a way past it.
const HEADS_DOWN: f32 = 0.45;
/// The share of its width with which it runs somebody over.
const RUNS_OVER: f32 = 0.5;
/// The fire that is in all of them.
pub const EMBERS: Vec3 = Vec3::new(1.0, 0.3, 0.07);
/// The one without a face has something colder in it.
const COLD: Vec3 = Vec3::new(0.6, 0.85, 1.0);
/// What the ones from the institute were kept in.
pub const BROTH: Vec3 = Vec3::new(0.25, 1.0, 0.7);
/// Seconds of warning at the first stop, and for how long it steps back after it has hit.
const FIRST_WARNS: f32 = 0.7;
const FIRST_STEPS_BACK: f32 = 5.0;
pub const BLACK_BLOOD: Color = Color::srgb(0.13, 0.015, 0.03);

impl Stranger {
    /// Prefer someone on the same side. Two people running abreast should not trade
    /// the hunter back and forth every time one of them gains a few inches.
    fn closest(&self, from: Vec2, people: &[(usize, bool, Pos)]) -> Option<usize> {
        let score = |&(who, aboard, at): &(usize, bool, Pos)| {
            let distance = at.tile.distance(from);
            let lead = if self.quarry == Some(who) {
                (distance * 0.15).min(0.6)
            } else {
                0.0
            };
            (aboard != self.aboard, distance - lead)
        };
        people
            .iter()
            .min_by(|a, b| {
                let (side_a, away_a) = score(a);
                let (side_b, away_b) = score(b);
                side_a.cmp(&side_b).then(away_a.total_cmp(&away_b))
            })
            .map(|&(who, ..)| who)
    }

    /// Keep the current picture until the walk is 30 degrees away from its centre.
    /// The eight pictures meet at 22.5 degrees. Aiming and charging use the exact direction.
    fn face_walk(&mut self, way: Vec2) {
        let angle = f32::from(direction_index(self.facing)) * std::f32::consts::FRAC_PI_4;
        if Vec2::from_angle(angle).dot(way.normalize_or_zero()) < 0.866 {
            self.facing = way;
        }
    }

    pub fn health_share(&self) -> f32 {
        let max = self
            .boss_max_health
            .unwrap_or_else(|| self.breed.traits().health);
        (self.health / max).clamp(0.0, 1.0)
    }

    pub fn set_health(&mut self, health: f32) {
        self.health = health;
    }

    pub fn health(&self) -> f32 {
        self.health
    }

    pub fn most_health(breed: Breed) -> f32 {
        breed.traits().health
    }

    /// Whether it is after somebody, or would be.
    pub fn is_awake(&self) -> bool {
        self.mood != Mood::Waiting && self.health > 0.0
    }

    pub fn is_hunting(&self) -> bool {
        !matches!(self.mood, Mood::Waiting | Mood::Idle(_)) && self.health > 0.0 && !self.watches()
    }

    /// Whether what stands in front of it turns see-through. One that a light drives back is no secret
    /// either, even though it does not hunt right now.
    pub fn shows_itself(&self) -> bool {
        !self.is_under && (self.is_hunting() || (self.is_in_light && self.is_awake()))
    }

    pub fn watches(&self) -> bool {
        matches!(self.visit, Some(Visit::Watches(_)))
    }

    pub fn is_a_visitor(&self) -> bool {
        self.visit.is_some()
    }

    pub fn visits(mut self, visit: Visit) -> Self {
        self.visit = Some(visit);
        if !self.aboard {
            self.mood = Mood::Hunting;
        }
        self
    }

    /// Whether it could join those who go for the train. A line that waits only wakes by itself, and no
    /// big one fits in there.
    pub fn can_be_called(&self) -> bool {
        let is_big = self.is_boss() || self.is_facility_guardian();
        !is_big && self.is_awake() && self.visit != Some(Visit::Comes)
    }

    pub fn come_in(&mut self) {
        self.visit = Some(Visit::Comes);
        if matches!(self.mood, Mood::Idle(_)) {
            self.mood = Mood::Hunting;
        }
    }

    /// Most of them go for the train and not for the player. In a car that is cold all of them do, and
    /// for what stands there.
    pub fn choose_prey(&mut self, run: &mut Run, cold_car: Option<usize>) {
        self.has_chosen = true;
        if cold_car.is_some() || run.rng.f32() < RAIDS {
            let mut rng = run.rng.fork();
            self.prey = something_to_break(run, &mut rng, cold_car)
                .or_else(|| something_to_break(run, &mut rng, None));
        }
    }

    pub fn can_be_hurt(&self) -> bool {
        self.health > 0.0 && !self.is_under
    }

    /// Whether something else has hit it in this step.
    pub fn is_struck_now(&self) -> bool {
        self.flinch == FLINCHES
    }

    /// Which way it jerks back from a hit: 1 long at first, and then less.
    pub fn jerks(&self) -> Vec2 {
        self.shove.normalize_or_zero() * (self.flinch / FLINCHES)
    }

    /// Whether a blow now would throw it off its feet.
    pub fn is_open(&self) -> bool {
        let is_time = match self.mood {
            _ if self.performs > 0.0 => self.is_about_to_land,
            Mood::Winding(left) => left <= OPENS_FOR,
            // Out of the air.
            Mood::Rushing(..) => matches!(self.breed, Breed::Crawler | Breed::Stalker),
            _ => false,
        };
        is_time && !self.is_braced && self.can_open()
    }

    /// The others never show a gap. The big ones have their own.
    pub fn can_open(&self) -> bool {
        self.breed != Breed::Double && !self.is_boss() && !self.is_facility_guardian()
    }

    /// Whether a shot in the gap throws it off its feet. Those that do everything in moves of their own
    /// hardly ever show one.
    pub fn can_be_thrown(&self) -> bool {
        use Breed::{Ballista, Burrower, Custodian, Drifter, Driver, Skimmer};
        self.can_open()
            && !matches!(
                self.breed,
                Driver | Custodian | Drifter | Burrower | Ballista | Skimmer
            )
    }

    /// Whether it winds up for a blow. The blind one does so in a move of its own.
    fn warns(&self) -> bool {
        match self.performs > 0.0 {
            true => self.breed == Breed::Listener && self.poses == Some(Act::Wind),
            false => matches!(self.mood, Mood::Winding(_)),
        }
    }

    /// Its arm is not all the way up yet.
    fn holds_back(&self) -> bool {
        match self.mood {
            _ if self.performs > 0.0 => self.warns() && !self.is_about_to_land,
            Mood::Winding(left) => left > OPENS_FOR,
            _ => false,
        }
    }

    /// The light that says so, in the step in which the gap opens.
    pub fn shows_the_gap(&self, commands: &mut Commands, at: Pos) {
        if !self.is_braced && self.can_open() {
            let chest = Pos::at(at.tile, at.height + self.chest());
            flash(commands, chest, Vec3::new(1.0, 0.7, 0.55), 70.0, 0.7, 0.1);
        }
    }

    /// The bar meets it. Says whether that throws it off its feet: only a button that has just gone down
    /// does, and only in the right moment. Too early, and it braces for the rest of its warning.
    /// A swing that counters somebody else spoils nothing.
    pub fn is_countered(&mut self, is_fresh: bool, counters_another: bool) -> bool {
        let is_countered = is_fresh && self.is_open();
        self.is_braced |= !is_countered && !counters_another && self.warns();
        is_countered
    }

    /// Has just been hit, and hops past the next blow to the side from which the bar has further to go. Not
    /// in the middle of its own.
    pub fn dodges(&mut self, away: Vec2, facing: Vec2) -> bool {
        let is_able = matches!(self.mood, Mood::Hunting | Mood::Circling(_));
        if self.wary <= 0.0 || !is_able || self.performs > 0.0 || self.leap.is_some() {
            return false;
        }
        self.wary = 0.0;
        let side = if facing.perp_dot(away) < 0.0 {
            -1.0
        } else {
            1.0
        };
        self.shove = away.perp() * side * HOPS;
        self.perform_as(Act::Leap, HOPS_FOR);
        true
    }

    /// A hit beside the gap stops nobody but the drifter, whose aim it spoils.
    pub fn goes_on(&mut self) {
        let staggers = matches!(self.mood, Mood::Reeling(left) if left == STAGGERS);
        if staggers && self.breed != Breed::Drifter {
            self.mood = Mood::Hunting;
        }
    }

    /// From the first hard stop on the light ones learn from an ordinary blow of the bar. The blind one
    /// sees nothing coming.
    pub fn takes_a_blow(&mut self, learns: bool) {
        self.goes_on();
        if learns && self.breed.traits().light >= 1.0 && self.breed != Breed::Listener {
            self.wary = WARY_FOR;
        }
    }

    pub fn girth(&self) -> f32 {
        self.breed.traits().girth
    }

    pub fn chest(&self) -> f32 {
        self.breed.traits().chest
    }

    /// The place on it that a blow from there has to reach. Whoever is no wider than a person is hit
    /// in the middle.
    pub fn nearest(&self, at: Vec2, from: Vec2) -> Vec2 {
        const PERSON: f32 = 0.55;
        at + (from - at).clamp_length_max((self.girth() - PERSON).max(0.0))
    }

    pub fn wait(mut self) -> Self {
        self.mood = Mood::Waiting;
        self
    }

    pub fn stand_in_line(mut self, at: Vec2, looks_at: Vec2) -> Self {
        self.stands_at = Some((at, looks_at));
        self.facing = (looks_at - at).normalize_or(Vec2::Y);
        self.wait()
    }

    pub fn asleep(mut self) -> Self {
        self.is_asleep = true;
        self.wait()
    }

    pub fn is_asleep(&self) -> bool {
        self.is_asleep && self.mood == Mood::Waiting
    }

    pub fn stare(mut self, seconds: f32) -> Self {
        self.stares = seconds;
        self
    }

    pub fn hunt_at_once(mut self) -> Self {
        self.mood = Mood::Hunting;
        self
    }

    /// Each boss already has its own base health and damage thresholds.
    pub fn branch_boss(mut self, run: &Run) -> Self {
        self.is_boss = true;
        self.set_boss_health(self.health * run.boss_scale(0.0));
        self
    }

    pub fn facility_guardian(mut self, run: &Run) -> Self {
        self.is_facility_guardian = true;
        // All of the crew is there for the last one, so it holds more against each of them than others do.
        let crew = 0.65 * run.players().saturating_sub(1) as f32;
        let scale = run.boss_scale(crew + 0.15 * run.top_level().min(6) as f32);
        self.set_boss_health(self.health * scale * run.guardian_share());
        self
    }

    pub fn set_boss_health(&mut self, health: f32) {
        self.health = health;
        self.boss_max_health = Some(health);
    }

    /// Stops hunting for so long, because a move from `bosses` has it. Blows still hurt it.
    pub fn perform(&mut self, seconds: f32) {
        self.performs = seconds;
        self.poses = None;
    }

    /// The same, and it looks like this meanwhile.
    pub fn perform_as(&mut self, act: Act, seconds: f32) {
        self.perform(seconds);
        self.poses = Some(act);
    }

    /// Down into the snow or the water, which puts out whatever burns on it.
    pub fn dive(&mut self) {
        self.is_under = true;
        self.burns = 0.0;
        self.shove = Vec2::ZERO;
    }

    pub fn come_up(&mut self) {
        self.is_under = false;
    }

    /// Whether everybody sees that it is there, and what it is.
    pub fn is_plain(&self) -> bool {
        let is_secret = self.is_under || self.is_hidden || self.is_asleep();
        !is_secret && self.breed != Breed::Double && self.solid > 0.5
    }

    pub fn is_under(&self) -> bool {
        self.is_under
    }

    /// A step of such a move, in a straight line and along whatever is in the way.
    pub fn go(&mut self, ground: &Ground, pos: &mut Pos, step: Vec2) {
        let before = pos.tile;
        pos.tile = ground.slide(before, step, self.aboard);
        self.facing = step.normalize_or(self.facing);
        self.stride += before.distance(pos.tile);
        self.poses = None;
    }

    /// The same, seen as something else, after it has gone so many tiles.
    pub fn perform_over(&mut self, seconds: f32, act: Act, gone: f32) {
        self.performs = seconds;
        self.poses = Some(act);
        self.stride += gone;
    }

    /// Gets back so much of what it had, 0 to 1.
    pub fn heal(&mut self, share: f32) {
        let max = self
            .boss_max_health
            .unwrap_or_else(|| self.breed.traits().health);
        self.health = (self.health + share * max).min(max);
    }

    /// What gets through to it of a hit of this kind.
    pub fn takes(&mut self, harm: Harm, damage: f32) -> f32 {
        match self.breed {
            Breed::Subject => self.hide.lets_through(harm, damage),
            _ => damage,
        }
    }

    /// A step wherever it looks. Returns how many tiles it got ahead.
    pub fn slip(&mut self, ground: &Ground, pos: &mut Pos, step: Vec2) -> f32 {
        let before = pos.tile;
        pos.tile = ground.slide(before, step, self.aboard);
        self.stride += before.distance(pos.tile);
        (pos.tile - before).dot(step.normalize_or_zero())
    }

    /// Whether it lies in wait or hunts and nothing has thrown it off its feet.
    pub fn is_steady(&self) -> bool {
        self.health > 0.0 && matches!(self.mood, Mood::Hunting | Mood::Idle(_))
    }

    /// Whether it is on its way, and neither strikes nor staggers.
    pub fn is_on_its_way(&self) -> bool {
        self.mood == Mood::Hunting && self.leap.is_none()
    }

    pub fn is_performing(&self) -> bool {
        self.performs > 0.0
    }

    /// Stands dazed and open for so long.
    pub fn stagger(&mut self, seconds: f32) {
        self.performs = 0.0;
        self.mood = Mood::Reeling(seconds);
    }

    pub fn is_boss(&self) -> bool {
        self.is_boss
    }

    /// The share of all damage that gets through, 1 for all of it and more for one that stands open.
    pub fn set_boss_resistance(&mut self, resistance: f32) {
        self.boss_resistance = resistance.clamp(0.35, 2.0);
    }

    #[cfg(test)]
    pub fn boss_resistance(&self) -> f32 {
        self.boss_resistance
    }

    pub fn is_facility_guardian(&self) -> bool {
        self.is_facility_guardian
    }

    pub fn wake(&mut self) {
        if self.mood == Mood::Waiting && !self.is_asleep {
            self.mood = Mood::Hunting;
        }
    }

    pub fn stand_guard(&mut self) {
        self.mood = Mood::Idle(1.);
        self.perform_as(Act::Idle, 0.1);
    }

    /// It follows the winch or the moving picture, unless someone stands closer.
    pub fn call_to(&mut self, winch: Vec2, seconds: f32) {
        self.called = Some((winch, seconds));
        self.think_in = 0.0;
        self.rouse();
    }

    /// Something loud or bright has told it that somebody is there.
    pub fn rouse(&mut self) {
        if matches!(self.mood, Mood::Waiting | Mood::Idle(_)) {
            self.mood = Mood::Hunting;
        }
    }

    /// An ice lance has gone through it.
    pub fn chill(&mut self, seconds: f32) {
        self.chilled = seconds;
    }

    pub fn is_chilled(&self) -> bool {
        self.chilled > 0.0
    }

    /// The frost trap and the reversed field slow pursuit. Already marked
    /// dives and strikes keep the timing and range that were promised.
    pub fn walk_speed(&self, normal: f32) -> f32 {
        if self.chilled <= 0. {
            normal
        } else if self.is_boss() || self.is_facility_guardian() {
            normal * 0.75
        } else {
            normal * 0.5
        }
    }

    /// A decoy can change a sentry's next target while it is looking.
    pub fn distracted_by(&self, at: Vec2, prey: Vec2) -> Option<Vec2> {
        self.called
            .filter(|_| at.distance(prey) > IGNORES_THE_WINCH)
            .map(|(call, _)| call)
    }

    pub fn hurt(&mut self, damage: f32, push: Vec2, is_thrown: bool, by: Option<usize>) {
        let traits = self.breed.traits();
        self.struck_by = by;
        if let Some(who) = by {
            self.fought_by[who] = true;
        }
        self.health -= damage * self.boss_resistance;
        if self.hide.has_shrugged {
            self.rouse();
            return;
        }
        if self.watches() {
            self.visit = Some(Visit::Comes);
        }
        self.flinch = FLINCHES;
        self.called = None;
        self.shove += push * traits.light;
        // Whoever is hit at it turns to the one who did it. On the way there nothing stops them.
        let was_raiding = self.prey.is_some() && matches!(self.mood, Mood::Wrecking(_));
        if was_raiding {
            self.prey = None;
        }
        if is_thrown && !matches!(self.breed, Breed::Driver | Breed::Custodian) {
            self.mood = Mood::Reeling(1.1);
        } else if was_raiding || matches!(self.mood, Mood::Waiting | Mood::Idle(_)) {
            self.mood = Mood::Hunting;
        } else if traits.light >= 1.0 && matches!(self.mood, Mood::Hunting | Mood::Circling(_)) {
            // The light ones stagger from anything.
            self.mood = Mood::Reeling(STAGGERS);
        }
    }
}

/// What the moves of the city need, see `natives::listener` and `bosses::skyline`.
impl Stranger {
    /// `perform`, and shows this act meanwhile.
    pub fn play(&mut self, seconds: f32, act: Act) {
        self.performs = seconds;
        self.poses = Some(act);
        // Whatever the ordinary hunt was about to do is off.
        if !matches!(self.mood, Mood::Idle(_)) {
            self.mood = Mood::Hunting;
        }
    }

    /// A blow in the right moment has thrown it off its feet, and it is still down.
    pub fn is_thrown(&self) -> bool {
        matches!(self.mood, Mood::Reeling(left) if left > 0.2)
    }

    /// Lets the ordinary hunt go on where a move of its own ends.
    pub fn stop_performing(&mut self) {
        self.performs = 0.0;
    }

    /// Is after nobody any more.
    pub fn calm(&mut self) {
        self.mood = Mood::Idle(1.0);
    }

    pub fn hide(&mut self, is_hidden: bool) {
        self.is_hidden = is_hidden;
    }

    /// Where a whistle has just called it to.
    pub fn take_call(&mut self) -> Option<Vec2> {
        self.called.take().map(|(at, _)| at)
    }

    /// One step of a move of its own towards a place, around walls. Says how far it got.
    pub fn go_to(&mut self, ground: &Ground, at: &mut Pos, to: Vec2, speed: f32, dt: f32) -> f32 {
        self.go_in_the_dark(ground, &[], at, to, speed, dt)
    }

    /// The same for somebody who keeps out of these lights.
    pub fn go_in_the_dark(
        &mut self,
        ground: &Ground,
        lights: &[(Pos, f32)],
        at: &mut Pos,
        to: Vec2,
        speed: f32,
        dt: f32,
    ) -> f32 {
        let before = at.tile;
        if let Some(goal) = self.route.follow(ground, before, to, false, dt) {
            let way = goal - before;
            let step = way.clamp_length_max(self.walk_speed(speed) * dt);
            at.tile = step_in_the_dark(ground, lights, before, step, false);
            if way.length() > TURNS_FROM {
                self.face_walk(way);
            }
        }
        let gone = before.distance(at.tile);
        self.stride += gone;
        gone
    }
}

pub fn new_stranger(breed: Breed, aboard: bool) -> Stranger {
    Stranger {
        breed,
        aboard,
        facing: Vec2::Y,
        health: breed.traits().health,
        boss_resistance: 1.0,
        mood: if aboard {
            Mood::Reeling(0.6)
        } else {
            Mood::Idle(1.0)
        },
        stands_for: STANDS_AFTER,
        solid: 1.0,
        lane: 2,
        ..default()
    }
}

pub fn spawn_stranger<'a>(
    commands: &'a mut Commands,
    art: &Art,
    tile: Vec2,
    height: f32,
    mut stranger: Stranger,
) -> EntityCommands<'a> {
    // Uneven, and the same on every computer.
    stranger.lane = ((tile.x * 37.0 + tile.y * 91.0).abs() as u32) % 5;
    let layer = if stranger.aboard {
        Layer::Train
    } else {
        Layer::NearSide
    };
    let color = match stranger.breed {
        Breed::Double => COLD,
        Breed::Subject | Breed::Specimen => BROTH,
        _ => EMBERS,
    };
    commands.spawn((
        crate::InRun,
        stranger,
        Treads::default(),
        Pos::at(tile, height),
        layer,
        // Until it is posed for the first time.
        art.sprite(Look::Dot),
        Soft,
        Glow::new(color, 0.0, 0.0).flickers(0.12),
    ))
}

/// Spends what a wave may cost on whatever the round has got to.
pub fn choose_wave(rng: &mut fastrand::Rng, budget: u32, rank: u32) -> Vec<Breed> {
    let mut open = vec![Breed::Crawler, Breed::Walker];
    if rank >= 1 {
        open.push(Breed::Shooter);
    }
    if rank >= 2 {
        open.push(Breed::Brute);
    }
    spend(rng, budget, &open)
}

/// As many of these kinds as the price allows.
pub fn spend(rng: &mut fastrand::Rng, mut budget: u32, open: &[Breed]) -> Vec<Breed> {
    let mut wave = Vec::new();
    while budget > 0 {
        let affordable: Vec<Breed> = open
            .iter()
            .copied()
            .filter(|breed| breed.price() <= budget)
            .collect();
        let Some(breed) = rng.draw(&affordable).copied() else {
            break;
        };
        budget -= breed.price();
        wave.push(breed);
    }
    wave
}

/// What somebody goes for who wants to stop this train: the watchdog first, then the stove, then any
/// machine. With a car it is only what stands there.
fn something_to_break(run: &Run, rng: &mut fastrand::Rng, car: Option<usize>) -> Option<u32> {
    let wanted = |thing: &&Belonging| match thing.kind {
        Kind::Watchdog if thing.is_built() => 4,
        Kind::Stove if run.is_burning() => 2,
        Kind::Stove | Kind::Core => 0,
        kind if FOUND.contains(&kind) || FURNITURE.contains(&kind) => 0,
        _ if thing.is_built() => 2,
        _ => 0,
    };
    let things = run
        .belongings
        .iter()
        .filter(|thing| !thing.is_lifted && car.is_none_or(|car| thing.car() == car))
        .flat_map(|thing| std::iter::repeat_n(thing.id, wanted(&thing)));
    rng.draw(things.collect::<Vec<_>>())
}

/// The way out of all light around a place that reaches it, the closest one counting most.
fn away_from_all<'a>(
    lights: impl Iterator<Item = &'a (Pos, f32)>,
    from: Vec2,
    room: f32,
) -> Option<Vec2> {
    lights
        .map(|(light, reach)| (from - light.tile, reach + room))
        .filter(|(away, reach)| away.length() < *reach)
        .map(|(away, reach)| away.normalize_or(Vec2::X) * (reach - away.length()))
        .reduce(|a, b| a + b)
        .map(|away| away.normalize_or(Vec2::X))
}

/// The next step out of a light so wide that there are walls in it. Straight away from it somebody
/// would only run against them.
fn out_of_the_floods(ground: &Ground, lights: &[(Pos, f32)], from: Vec2) -> Option<Vec2> {
    let covers = |light: &(Pos, f32), at: Vec2| light.0.tile.distance(at) < light.1;
    if !lights.iter().any(|it| it.1 > FEARED && covers(it, from)) {
        return None;
    }
    let is_open = |cell: IVec2| ground.is_open(cell, false);
    let out = within_reach(from.floor().as_ivec2(), is_open)
        .into_iter()
        .map(|cell| cell.as_vec2() + 0.5)
        .find(|at| !lights.iter().any(|it| covers(it, *at)))?;
    ground.waypoint(from, out, false, None)
}

/// A step that leads into no light. At the edge of one it goes along it, and stands where that hardly
/// gets it any further. Stepping in and fleeing again would turn it around many times a second.
fn step_in_the_dark(
    ground: &Ground,
    lights: &[(Pos, f32)],
    from: Vec2,
    step: Vec2,
    aboard: bool,
) -> Vec2 {
    let to = ground.slide(from, step, aboard);
    let is_lit = |at: Vec2| !aboard && away_from_all(lights.iter(), at, 0.0).is_some();
    if is_lit(from) || !is_lit(to) {
        return to;
    }
    let mut along = step;
    for (light, _) in lights.iter().filter(|it| it.0.tile.distance(to) < it.1) {
        let out = (from - light.tile).normalize_or_zero();
        along -= out * along.dot(out).min(0.0);
    }
    if along.length() < step.length() * HeldUp::GETS_ON {
        return from;
    }
    let to = ground.slide(from, along, aboard);
    if is_lit(to) { from } else { to }
}

/// One blow against something in the train. A few of them break a machine, and each one against the stove
/// tears a part of the fire out.
fn take_apart(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<CueAt>,
    thing: Belonging,
) {
    let at = thing.place.pos(thing.kind);
    let name = thing.kind.make().name;
    let mut sounds = |cue: Cue| {
        cues.write(cue.at(at.tile));
    };
    effects.jolt(2.5);
    sounds(Cue::HitsIron);
    if thing.kind == Kind::Stove {
        run.fire.fuel = (run.fire.fuel - run.fire_lost_to_a_blow()).max(0.0);
        sounds(Cue::FireFlares);
        spray(
            commands,
            art,
            at,
            Layer::Train,
            Color::srgb(1.6, 0.8, 0.3),
            26,
        );
        say.write(Say::new("They tear the fire out of the stove."));
        return;
    }
    spray(
        commands,
        art,
        at,
        Layer::Train,
        Color::srgb(1.4, 1.0, 0.6),
        16,
    );
    if run.crack(thing.id) {
        sounds(Cue::LostBelonging);
        effects.jolt(5.0);
        say.write(Say::new(format!("They have broken your {name}.")));
    } else if thing.cracks == 0 {
        say.write(Say::new(format!("They break your {name}.")));
    }
}

/// Where somebody on the other train sees a place in this one, close to where they would like to stand.
/// There is a little room on both sides, since nobody stands exactly where they want to.
fn lookout(ground: &Ground, wanted: Vec2, to: Vec2) -> Option<Vec2> {
    const ROOM: f32 = 0.25;
    const APART: f32 = 0.5;
    let cars = ground.deck.as_ref()?.cars;
    let sees = |at: Vec2| {
        ground.is_open(at.floor().as_ivec2(), false)
            && [-ROOM, ROOM]
                .iter()
                .all(|aside| ground.is_clear(at + Vec2::Y * aside, to))
    };
    (0..=(car_start(cars) / APART) as i32)
        .flat_map(|step| [1.0, -1.0].map(|side| wanted + Vec2::Y * side * step as f32 * APART))
        .find(|at| sees(*at))
}

fn is_looked_at(player: &Player, from: Vec2, at: Vec2) -> bool {
    (at - from).normalize_or_zero().dot(player.facing) > 0.25
}

/// Ease apart as the gap closes. Even a crowd directly ahead can slow the walk
/// only so far, and can never send someone back down the path they just took.
fn in_a_crowd(
    ahead: Vec2,
    from: Vec2,
    room: f32,
    born: Born,
    aboard: bool,
    crowd: &[(Entity, Born, bool, Vec2)],
) -> Vec2 {
    let mut apart = Vec2::ZERO;
    for &(_, other, side, at) in crowd {
        let away = from - at;
        if side != aboard || born == other || away.length_squared() >= room * room {
            continue;
        }
        // Two born in exactly the same spot split in a stable order on every computer.
        let aside = if born < other {
            ahead.perp()
        } else {
            -ahead.perp()
        };
        apart += away.normalize_or(aside) * (1.0 - away.length() / room);
    }
    (ahead + apart.clamp_length_max(0.6)).clamp_length_max(1.0)
}

pub fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    (mut effects, mut banner): (ResMut<Effects>, ResMut<Banner>),
    mut say: MessageWriter<Say>,
    (mut cues, mut cues_there, mut radio): (
        MessageWriter<By>,
        MessageWriter<CueAt>,
        MessageWriter<Radio>,
    ),
    (figures, creatures): (Res<Figures>, Res<Creatures>),
    mut players: Query<(&mut Player, &Pos), Without<Stranger>>,
    flares: Query<(&Pos, &Shunned), Without<Stranger>>,
    trail: Query<(&Blood, &Pos), Without<Stranger>>,
    mut strangers: Query<(Entity, &mut Stranger, &mut Pos, &mut Layer, &Born)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    let turn = run.turn();
    let is_beside = run.rival.is_beside();
    let is_docked = matches!(run.journey, Journey::Docked(_));
    let is_one_aboard = strangers
        .iter()
        .any(|(_, other, ..)| other.aboard && other.is_awake());
    // Nobody goes for somebody who lies there.
    let mut people = Vec::new();
    for (mut player, at) in &mut players {
        player.is_threatened = player.aboard && is_one_aboard;
        run.turn_to(player.who);
        if run.me.fallen.is_none() {
            people.push((player.who, player.aboard, *at));
        }
    }
    people.sort_by_key(|(who, ..)| *who);
    // Use the same turn order for steering around the starting positions and moving.
    let crowd: Vec<_> = strangers
        .iter()
        .sort_by::<(&Pos, &Born)>(by_turn)
        .map(|(entity, other, pos, _, born)| (entity, *born, other.aboard, pos.tile))
        .collect();
    for &(entity, ..) in &crowd {
        let Ok((_, mut other, pos, ..)) = strangers.get_mut(entity) else {
            continue;
        };
        other.quarry = other.closest(pos.tile, &people);
    }
    // How many are about to strike each of the players, or run at them.
    let mut attackers = [0; SEATS];
    for (_, other, ..) in &strangers {
        let strikes = matches!(other.mood, Mood::Winding(_) | Mood::Rushing(..))
            && !matches!(other.breed, Breed::Shooter | Breed::Driver);
        let is_there = |&&(who, aboard, _): &&(usize, bool, Pos)| {
            other.quarry == Some(who) && other.aboard == aboard
        };
        if let Some((who, ..)) = people.iter().find(is_there).filter(|_| strikes) {
            attackers[*who] += 1;
        }
    }
    let mut flares: Vec<(Pos, f32)> = flares.iter().map(|(at, it)| (*at, it.0)).collect();
    flares.sort_by(|a, b| by_place(&a.0, &b.0));
    let mut calls = 0;
    // The very first one gives a newcomer time to see what is coming.
    let is_the_first = is_docked && run.trips == 0;
    for &(entity, born, ..) in &crowd {
        let Ok((_, mut other, mut pos, mut layer, _)) = strangers.get_mut(entity) else {
            continue;
        };
        let who = other.quarry.unwrap_or(turn);
        let prey = players.iter_mut().find(|(player, _)| player.who == who);
        let Some((mut player, at)) = prey else {
            break;
        };
        let at = *at;
        run.turn_to(who);
        let mut traits = other.breed.traits();
        if is_the_first {
            traits.winds = FIRST_WARNS;
        }
        if other.chilled > 0.0 {
            traits.speed = other.walk_speed(traits.speed);
            other.chilled -= dt;
        }
        traits.speed += other.haste;
        let side = ground.side(other.aboard);
        // While a train brakes or pulls up, what is outside is not where the maps say.
        if !other.aboard && !is_docked && !is_beside {
            continue;
        }
        if let Some(leap) = &mut other.leap {
            let (place, is_over) = leap.go_on(dt);
            let aboard = leap.aboard;
            *pos = place;
            layer.set_if_neq(Layer::NearSide);
            if is_over {
                other.leap = None;
                other.aboard = aboard;
                other.mood = Mood::Circling(0.15);
                let side = ground.side(aboard);
                layer.set_if_neq(side.layer());
                pos.height = side.floor();
                commands.entity(entity).remove::<(OnRival, AtStop)>();
                if other.visit.is_some() && !other.has_chosen {
                    other.choose_prey(&mut run, None);
                }
                effects.jolt(2.5);
                cues_there.write(Cue::Lands.at(pos.tile));
            }
            continue;
        }
        if other.burns > 0.0 {
            other.burns -= dt;
            let burnt = other.takes(Harm::Fire, 2.6 * dt);
            other.health -= burnt * other.boss_resistance;
            if chance.0.f32() < dt * 14.0 {
                let around = Vec2::from_angle(chance.0.f32() * 6.3) * 0.25;
                let fire = Pos::at(pos.tile + around, pos.height + 10.0 + chance.0.f32() * 22.0);
                commands.spawn((
                    speck(&art, Color::srgb(1.6, 0.7, 0.2), 2.0),
                    Particle {
                        drift: around,
                        rise: 30.0,
                        gravity: -20.0,
                        left: 0.4,
                    },
                    fire,
                    *layer,
                    Nudge(1.0),
                ));
            }
        }
        if other.health <= 0.0 {
            if other.breed == Breed::Stoker && !other.aboard && is_docked {
                stoker::spill(&mut commands, &art, &mut cues_there, &other, *pos);
            }
            begin_to_fall(
                &mut commands,
                &art,
                &creatures,
                &mut run,
                (&mut effects, &mut banner),
                &mut cues_there,
                (entity, &other, other.shove),
                *pos,
                side,
            );
            continue;
        }
        other.flinch = (other.flinch - dt).max(0.0);
        other.follows_through = (other.follows_through - dt).max(0.0);
        other.wary = (other.wary - dt).max(0.0);
        other.is_braced &= other.warns();
        if other.shove.length() > 0.2 {
            pos.tile = ground.slide(pos.tile, other.shove * dt, other.aboard);
            let slows = ops::exp(-9.0 * dt);
            other.shove *= slows;
        }

        // The lifetime of a lure passes even during a custom attack.
        let call = other.called;
        if let Some((point, left)) = call {
            other.called = (left > dt && !other.aboard).then_some((point, left - dt));
        }
        if other.performs > 0.0 {
            other.performs -= dt;
            continue;
        }

        let sees = player.aboard == other.aboard && player.leap.is_none();
        let away = at.tile - pos.tile;
        let distance = if sees { away.length() } else { f32::INFINITY };
        let across = away.length();
        let towards = away.normalize_or(Vec2::Y);

        if other.breed == Breed::Double {
            // It holds still while somebody looks.
            let is_seen = is_looked_at(&player, at.tile, pos.tile);
            if is_seen && sees {
                other.facing = towards;
                continue;
            }
        }

        if other.flinch > 0.0 {
            other.stares = 0.0;
        }
        if other.stares > 0.0 {
            other.stares -= dt;
            other.facing = towards;
            continue;
        }

        // The driver walks through all of them.
        let shunned: &[(Pos, f32)] = match other.breed {
            Breed::Driver => &[],
            _ => &flares,
        };
        // Once it is in the light, it only stops a little outside.
        let room = if other.is_in_light { BACKS_OFF } else { 0.0 };
        let flare = match other.aboard {
            true => None,
            false => away_from_all(flares.iter(), pos.tile, room),
        };
        other.think_in -= dt;
        // Where it wanted to go before does not count in the light.
        if flare.is_some() != std::mem::replace(&mut other.is_in_light, flare.is_some()) {
            other.think_in = 0.0;
        }
        let mut pursuit = None;
        let mut walk = None;
        let is_ranged = matches!(other.breed, Breed::Shooter | Breed::Driver);
        let reach = traits.reach;
        // Those on the other train want to get over, or fire from where they are.
        let must_cross = side == Side::Deck && player.aboard && is_beside;
        // Nobody aims at somebody behind a wall, or strikes through it.
        let here = pos.tile;
        let is_clear = || ground.is_clear(here, at.tile);
        // Nobody runs at somebody over a thing or into a light that is sure to stop them, again and again.
        let meets_from = traits.girth * RUNS_OVER + PLAYER_GIRTH;
        let is_aboard = other.aboard;
        let gets_there = || {
            let ends = here + towards * (distance - meets_from).max(0.0);
            let is_deep = |it: &(Pos, f32)| it.0.tile.distance(at.tile) < it.1 - meets_from;
            ground.can_walk_to(here, ends, is_aboard) && (is_aboard || !flares.iter().any(is_deep))
        };
        let faces_a_gun = sees
            && side == Side::Snow
            && traits.light >= 1.0
            && !is_ranged
            && run.me.gun().is_some();
        // How far they get in this time if they go on like this.
        let (way, is_walking) = (player.feet * run.walking_speed(), player.stride > 0.0);
        let goes_in = |seconds: f32| {
            if is_walking {
                way * seconds
            } else {
                Vec2::ZERO
            }
        };
        // They do not all stand in the same place.
        let spread = other.lane as f32 - 2.0;
        let shoots_from = || {
            let wanted = Vec2::new(DECK_X + 1.6, ground.along_the_gap(at.tile.y + spread));
            lookout(&ground, wanted, at.tile)
        };
        // Whoever finds no place to shoot from comes over too. The driver never leaves his train.
        let crosses = must_cross
            && match other.breed {
                Breed::Shooter => !is_clear() && shoots_from().is_none(),
                Breed::Driver => false,
                _ => true,
            };
        if other.watches() && distance < WATCHES_UNTIL {
            other.visit = Some(Visit::Comes);
        }
        if let Some((winch, _)) = call {
            let is_free = matches!(other.mood, Mood::Hunting | Mood::Idle(_));
            if is_free && flare.is_none() && distance > IGNORES_THE_WINCH {
                // They stand around it, not on it.
                if pos.tile.distance(winch) < 1.8 + spread.abs() * 0.4 {
                    other.facing = winch - pos.tile;
                    continue;
                }
                if let Some(goal) = other.route.follow(&ground, pos.tile, winch, false, dt) {
                    let way = goal - pos.tile;
                    let step = way.clamp_length_max(traits.speed * dt);
                    let before = pos.tile;
                    pos.tile = step_in_the_dark(&ground, shunned, before, step, false);
                    other.face_walk(way);
                    other.stride += before.distance(pos.tile);
                }
                continue;
            }
        }
        // A visitor goes for whoever is outside, and otherwise for the door.
        let from_the_door = pos.tile.distance(OUTSIDE_THE_DOOR);
        let must_climb = side == Side::Snow
            && other.visit == Some(Visit::Comes)
            && (player.aboard || across > LOSES_SIGHT);
        // At the door it jumps as well.
        let leaps = must_climb || matches!(other.breed, Breed::Crawler | Breed::Stalker);
        other.mood = match other.mood {
            Mood::Waiting => {
                if !other.is_asleep && flare.is_none() && (motion.storm > 0.5 || distance < 1.6) {
                    calls += 1;
                    Mood::Hunting
                } else {
                    if let Some((home, looks_at)) = other.stands_at {
                        let is_lit = |(light, reach): &(Pos, f32)| {
                            light.tile.distance(home) < reach + COMES_BACK_BEHIND
                        };
                        let way = match flare {
                            // Inwards or outwards as well, so that nobody is pushed along in front.
                            Some(out) => {
                                let inwards = (looks_at - pos.tile).normalize_or_zero();
                                let is_inside = home.distance(looks_at) < BEAM_CIRCLES;
                                let aside = if is_inside { inwards } else { -inwards };
                                (out + aside * STEPS_ASIDE).normalize_or(out)
                            }
                            None if flares.iter().any(is_lit) => Vec2::ZERO,
                            None => (home - pos.tile).clamp_length_max(1.0),
                        };
                        if way.length() > 0.05 {
                            let before = pos.tile;
                            pos.tile = ground.slide(pos.tile, way * MAKES_ROOM * dt, false);
                            other.facing = way;
                            other.stride += before.distance(pos.tile);
                        } else {
                            other.facing = (looks_at - pos.tile).normalize_or(Vec2::Y);
                        }
                    }
                    Mood::Waiting
                }
            }
            Mood::Reeling(left) if left > 0.0 => Mood::Reeling(left - dt),
            Mood::Reeling(_) => Mood::Hunting,
            Mood::Circling(left) if left > 0.0 => {
                let around = (-towards + towards.perp() * 0.8).normalize();
                let before = pos.tile;
                pos.tile = ground.slide(before, around * 1.6 * dt, other.aboard);
                other.facing = towards;
                other.stride -= before.distance(pos.tile);
                Mood::Circling(left - dt)
            }
            Mood::Circling(_) => Mood::Hunting,
            _ if flare.is_some() && other.breed != Breed::Driver => {
                let flee = flare.unwrap_or(Vec2::X);
                if other.think_in <= 0.0 {
                    other.think_in = 0.15;
                    other.goal = out_of_the_floods(&ground, &flares, pos.tile);
                }
                let flee = other
                    .goal
                    .and_then(|goal| (goal - pos.tile).try_normalize())
                    .unwrap_or(flee);
                let before = pos.tile;
                pos.tile = ground.slide(before, flee * 3.4 * dt, other.aboard);
                let gone = before.distance(pos.tile);
                let is_deep = |it: &(Pos, f32)| it.0.tile.distance(before) < it.1 - BACKS_OFF;
                if flares.iter().any(is_deep) {
                    other.facing = flee;
                }
                other.stride += gone.copysign(other.facing.dot(flee));
                other.wavers = WAVERS_FOR;
                // In a corner right outside it there is no way further back.
                let is_outside = away_from_all(flares.iter(), pos.tile, 0.0).is_none();
                if is_outside && gone < 3.4 * dt * 0.1 {
                    other.is_in_light = false;
                }
                Mood::Idle(0.6)
            }
            Mood::Idle(_) if other.wavers > 0.0 => {
                other.wavers -= dt;
                if distance < SIGHT {
                    other.face_walk(towards);
                }
                Mood::Idle(0.6)
            }
            Mood::Winding(left) if left > 0.0 => {
                let commits = match other.breed {
                    Breed::Double => 0.0,
                    _ if is_ranged => 0.0,
                    _ if other.charges => HEADS_DOWN,
                    _ => OPENS_FOR,
                };
                if left > commits && (!is_ranged || is_clear()) {
                    let is_led = other.leads && !is_ranged;
                    let ahead = if is_led { goes_in(commits) } else { Vec2::ZERO };
                    other.facing = (away + ahead).normalize_or(towards);
                } else if faces_a_gun && !leaps && distance > LUNGES_UP_TO {
                    let step = other.facing * (LUNGES / OPENS_FOR * dt);
                    pos.tile = step_in_the_dark(&ground, shunned, here, step, false);
                    other.stride += here.distance(pos.tile);
                }
                if left > OPENS_FOR && left - dt <= OPENS_FOR {
                    other.shows_the_gap(&mut commands, *pos);
                }
                Mood::Winding(left - dt)
            }
            Mood::Winding(_) if crosses && (!is_ranged || pos.tile.x < DECK_X + 1.0) => {
                other.leap = Some(Leap {
                    from: pos.tile,
                    to: ground.landing(pos.tile.y),
                    at: 0.0,
                    seconds: LEAP_SECONDS,
                    aboard: true,
                });
                cues_there.write(Cue::Leaps.at(pos.tile));
                Mood::Hunting
            }
            Mood::Winding(_) if must_climb && from_the_door < 1.0 => {
                other.leap = Some(Leap {
                    from: pos.tile,
                    to: INSIDE_THE_DOOR,
                    at: 0.0,
                    seconds: LEAP_SECONDS,
                    aboard: true,
                });
                cues_there.write(Cue::DoorGives.at(pos.tile));
                Mood::Hunting
            }
            Mood::Winding(_) if must_climb => Mood::Hunting,
            Mood::Winding(_) if is_ranged && !is_clear() => {
                // Or it would raise and lower its arms at the edge of a wall.
                other.think_in = AIMS_AGAIN_IN;
                Mood::Hunting
            }
            Mood::Winding(_) => match other.breed {
                Breed::Shooter => Mood::Firing(0.0, 1),
                Breed::Driver if other.bursts >= 2 && sees => {
                    other.bursts = 0;
                    Mood::Rushing(0.5, towards)
                }
                Breed::Driver => {
                    other.bursts += 1;
                    let more = if other.health_share() < 0.5 { 9 } else { 5 };
                    Mood::Firing(0.0, more)
                }
                Breed::Crawler | Breed::Stalker => Mood::Rushing(0.34, other.facing),
                Breed::Brute if other.charges => Mood::Rushing(0.9, other.facing),
                _ if distance < traits.reach + 0.35
                    && (other.breed == Breed::Double
                        || distance < ON_TOP
                        || towards.dot(other.facing.normalize_or_zero()) > AHEAD)
                    && is_clear() =>
                {
                    other.leads = false;
                    other.follows_through = BLOW_SECONDS;
                    strike(
                        &mut commands,
                        &art,
                        &mut run,
                        &mut player,
                        &mut effects,
                        &mut say,
                        &mut cues,
                        at,
                        &traits,
                        towards,
                    );
                    match other.breed {
                        Breed::Double => {
                            // It has got what it came for.
                            other.health = 0.0;
                            effects.jolt(8.0);
                            Mood::Hunting
                        }
                        _ => Mood::Circling(0.8),
                    }
                }
                // Whoever steps aside in time gets a moment to hit it.
                _ => {
                    other.follows_through = BLOW_SECONDS;
                    other.leads = true;
                    Mood::Reeling(0.55)
                }
            },
            Mood::Rushing(left, way) if left > 0.0 => {
                let before = pos.tile;
                let runs = way * RUSHES * dt;
                pos.tile = ground.slide(pos.tile, runs, other.aboard);
                other.facing = way;
                other.stride += RUSHES * dt;
                let is_stopped = before.distance(pos.tile) < runs.length() * 0.35;
                let is_met = distance < meets_from && ground.is_clear(pos.tile, at.tile);
                if is_met && !player.is_dashing() {
                    other.leads = false;
                    other.follows_through = BLOW_SECONDS;
                    strike(
                        &mut commands,
                        &art,
                        &mut run,
                        &mut player,
                        &mut effects,
                        &mut say,
                        &mut cues,
                        at,
                        &traits,
                        way,
                    );
                    Mood::Circling(if is_the_first { FIRST_STEPS_BACK } else { 0.7 })
                } else if is_stopped && other.breed == Breed::Brute {
                    effects.jolt(6.0);
                    cues_there.write(Cue::Lands.at(pos.tile));
                    Mood::Reeling(1.4)
                } else {
                    Mood::Rushing(left - dt, way)
                }
            }
            Mood::Rushing(..) => {
                other.leads = true;
                Mood::Reeling(0.3)
            }
            Mood::Firing(wait, left) if wait > 0.0 => {
                if is_clear() {
                    other.facing = towards;
                }
                Mood::Firing(wait - dt, left)
            }
            Mood::Firing(_, left) if left == 0 || !is_clear() => {
                Mood::Circling(if other.breed == Breed::Driver {
                    0.5
                } else if must_cross {
                    // From over there it is only there to keep the player on their feet.
                    LOADS_ON_DECK
                } else {
                    1.3
                })
            }
            Mood::Firing(_, left) => {
                let loose = if other.breed == Breed::Driver {
                    0.34
                } else {
                    0.08
                };
                let turn = (chance.0.f32() - 0.5) * loose;
                let way = Vec2::from_angle(turn).rotate(towards);
                other.facing = way;
                let muzzle = match other.breed.creature() {
                    Some(who) => ahead_at(creatures.muzzle(who, direction_index(way)), *pos, way),
                    None => muzzle(&figures, run.driver, DRIVERS_GUN, *pos, way),
                };
                spawn_nail(&mut commands, &art, pos.tile, muzzle, way, traits.damage);
                let red = Vec3::new(1.0, 0.4, 0.2);
                flash(&mut commands, muzzle, red, 120.0, 1.5, 0.06);
                cues_there.write(Cue::Shot(Gun::Longarm).at(pos.tile));
                Mood::Firing(0.13, left - 1)
            }
            Mood::Wrecking(left) if other.prey.is_some() => {
                let prey = other.prey.unwrap_or_default();
                let thing = run.belonging(prey).copied();
                let thing = thing.filter(|thing| {
                    let is_there = thing.is_built() && !thing.is_lifted;
                    is_there && (thing.kind != Kind::Stove || run.is_burning())
                });
                match thing {
                    None => {
                        other.prey = None;
                        Mood::Hunting
                    }
                    Some(_) if left > 0.0 => Mood::Wrecking(left - dt),
                    Some(thing) => {
                        take_apart(
                            &mut commands,
                            &art,
                            &mut run,
                            &mut effects,
                            &mut say,
                            &mut cues_there,
                            thing,
                        );
                        other.follows_through = BLOW_SECONDS;
                        Mood::Wrecking(RAID_BLOW)
                    }
                }
            }
            Mood::Hunting if other.aboard && other.prey.is_some() => {
                let thing = run.belonging(other.prey.unwrap_or_default());
                let Some(at_thing) = thing.map(|thing| thing.tile()) else {
                    other.prey = None;
                    continue;
                };
                let beside = walkable_near(&run, at_thing).as_vec2() + 0.5;
                let is_near = pos.tile.distance(at_thing) < TAKES_APART_FROM
                    || pos.tile.distance(beside) < 0.7;
                let is_there = is_near && ground.is_clear(pos.tile, at_thing)
                    || pos.tile.distance(beside) < 0.1;
                if is_there {
                    other.facing = (at_thing - pos.tile).normalize_or(other.facing);
                    Mood::Wrecking(RAID_BLOW * 0.5)
                } else {
                    pursuit = Some((beside, traits.speed));
                    Mood::Hunting
                }
            }
            Mood::Wrecking(left) => {
                let is_alone = other.aboard && !player.aboard;
                if !is_alone {
                    Mood::Hunting
                } else if left > 0.0 {
                    Mood::Wrecking(left - dt)
                } else {
                    let broken = run
                        .belongings
                        .iter()
                        .filter(|thing| {
                            thing.id > 0 && thing.is_built() && thing.kind != Kind::Core
                        })
                        .min_by(|a, b| {
                            let away = |tile: Vec2| tile.distance(pos.tile);
                            away(a.tile()).total_cmp(&away(b.tile()))
                        })
                        .map(|thing| (thing.id, thing.kind));
                    if let Some((id, kind)) = broken {
                        while !run.crack(id) {}
                        effects.jolt(3.0);
                        cues_there.write(Cue::LostBelonging.at(pos.tile));
                        say.write(Say::new(format!(
                            "It has broken your {}.",
                            kind.make().name
                        )));
                    }
                    Mood::Wrecking(WRECKS_IN)
                }
            }
            Mood::Hunting if other.aboard && !player.aboard => Mood::Wrecking(WRECKS_IN),
            Mood::Hunting if must_cross => {
                if !std::mem::replace(&mut other.has_chosen, true)
                    && !is_ranged
                    && chance.0.f32() < RAIDS
                {
                    // Only what stands in the car of the player, since nobody can defend all of them.
                    let car = car_at(at.tile.y);
                    other.prey = something_to_break(&run, &mut chance.0, Some(car));
                }
                // To the edge, beside a car that is open. Whoever wants something jumps right to it.
                let prey = other.prey.and_then(|prey| run.belonging(prey));
                let along = prey.map_or(at.tile.y, |thing| thing.tile().y);
                let along = ground.along_the_gap(along + spread);
                let edge = match crosses {
                    true => Vec2::new(DECK_X + 0.4, along),
                    // Without a place to shoot from, the driver waits as close as he gets.
                    false => shoots_from().unwrap_or(Vec2::new(DECK_X + 1.6, along)),
                };
                if pos.tile.distance(edge) < 0.45 && (crosses || is_clear()) {
                    other.facing = towards;
                    Mood::Winding(traits.winds * if crosses { JUMPS_AFTER } else { 1.0 })
                } else {
                    pursuit = Some((edge, traits.speed * STORMS));
                    Mood::Hunting
                }
            }
            Mood::Hunting if let Some(Visit::Watches(from)) = other.visit => {
                if from_the_door > from {
                    pursuit = Some((OUTSIDE_THE_DOOR, traits.speed * 0.6));
                } else {
                    other.facing = OUTSIDE_THE_DOOR - pos.tile;
                }
                Mood::Hunting
            }
            Mood::Hunting if must_climb => {
                if from_the_door < 0.5 {
                    other.facing = Vec2::NEG_X;
                    other.charges = false;
                    Mood::Winding(traits.winds)
                } else {
                    pursuit = Some((OUTSIDE_THE_DOOR, traits.speed));
                    Mood::Hunting
                }
            }
            Mood::Hunting if is_ranged && across < reach && distance > 2.2 && is_clear() => {
                if other.breed == Breed::Driver && distance > 5.5 {
                    pursuit = Some((at.tile, traits.speed));
                }
                if other.think_in <= 0.0 {
                    other.think_in = 0.5;
                    Mood::Winding(traits.winds)
                } else {
                    Mood::Hunting
                }
            }
            Mood::Hunting if is_ranged && distance <= 2.2 && is_clear() => {
                let step = -towards * traits.speed * dt;
                let before = pos.tile;
                pos.tile = step_in_the_dark(&ground, shunned, before, step, other.aboard);
                other.facing = towards;
                other.stride -= before.distance(pos.tile);
                if other.think_in <= 0.0 {
                    other.think_in = 1.0;
                    Mood::Winding(traits.winds * 0.7)
                } else {
                    Mood::Hunting
                }
            }
            // Its turn has not come. It goes around to the back of whoever is busy with the others.
            Mood::Hunting
                if other.breed != Breed::Double
                    && attackers[who] >= AT_ONCE
                    && distance < reach.max(1.8) + WAITS_BEYOND * 2.0
                    && is_clear() =>
            {
                let (from, back) = (-towards, -player.facing.normalize_or(Vec2::Y));
                let side = if from.perp_dot(back) < 0.0 { -0.6 } else { 0.6 };
                let turn = if from.dot(back) > 0.8 { 0.0 } else { side };
                let far = reach.max(1.8) + WAITS_BEYOND;
                // Whoever has come a little closer stays there, or they would step up and back again
                // with each turn that somebody else takes.
                let far = distance.clamp((far - HOLDS_WITHIN).max(reach), far);
                let way = at.tile + Vec2::from_angle(turn).rotate(from) * far - pos.tile;
                let ahead = way.clamp_length_max(1.0);
                let (room, aboard) = (traits.girth + 0.2, other.aboard);
                let steer = in_a_crowd(ahead, pos.tile, room, born, aboard, &crowd);
                let before = pos.tile;
                let step = steer * traits.speed * CIRCLES_AT * dt;
                let next = step_in_the_dark(&ground, shunned, before, step, aboard);
                // Behind a corner or a thing it would only have to come back, also where one sees over it.
                let is_a_step = before.distance(next) > traits.speed * CIRCLES_AT * dt * 0.1;
                if is_a_step && ground.can_walk_to(next, at.tile, aboard) {
                    pos.tile = next;
                }
                other.face_walk(towards);
                other.stride += before.distance(pos.tile);
                Mood::Hunting
            }
            Mood::Hunting
                if distance < reach
                    && is_clear()
                    && (!matches!(other.breed, Breed::Crawler | Breed::Stalker)
                        || gets_there()) =>
            {
                attackers[who] += 1;
                other.charges = false;
                if other.breed == Breed::Stalker {
                    // Nobody sees this one coming, so they hear it.
                    cues_there.write(Cue::Roars.at(pos.tile));
                }
                Mood::Winding(traits.winds)
            }
            Mood::Hunting
                if other.breed == Breed::Brute
                    && attackers[who] < AT_ONCE
                    && (3.0..5.5).contains(&distance)
                    && is_clear()
                    && gets_there() =>
            {
                attackers[who] += 1;
                cues_there.write(Cue::Roars.at(pos.tile));
                other.charges = true;
                Mood::Winding(traits.winds)
            }
            Mood::Hunting if distance < LOSES_SIGHT || other.aboard || is_beside => {
                let will_be = at.tile + goes_in(CUTS_OFF * (distance / 4.0).min(1.0));
                let cuts_off = faces_a_gun && distance > 1.5 && ground.is_clear(here, will_be);
                let goal = if cuts_off { will_be } else { at.tile };
                pursuit = Some((goal, traits.speed));
                Mood::Hunting
            }
            Mood::Hunting => Mood::Idle(1.0),
            Mood::Idle(_)
                if distance < SIGHT || is_beside || other.aboard || other.visit.is_some() =>
            {
                Mood::Hunting
            }
            Mood::Idle(left) if left > 0.0 => Mood::Idle(left - dt),
            Mood::Idle(_) => {
                if other.think_in <= 0.0 {
                    // Along the trail towards whoever has left it. At its end it does not go back.
                    let scent = trail
                        .iter()
                        .filter(|(_, at)| at.tile.distance(pos.tile) < SMELLS_BLOOD)
                        .max_by(|(a, at_a), (b, at_b)| {
                            a.left.total_cmp(&b.left).then(by_place(at_a, at_b))
                        })
                        .filter(|(_, at)| at.tile.distance(pos.tile) > 0.5)
                        .and_then(|(_, at)| ground.waypoint(pos.tile, at.tile, false, None));
                    other.think_in = if scent.is_some() { 0.3 } else { 1.6 };
                    let turn = Vec2::from_angle(run.rng.f32() * std::f32::consts::TAU);
                    other.goal = scent.or(Some(pos.tile + turn * 2.5));
                }
                walk = other.goal.map(|at| (at, traits.speed * 0.4));
                Mood::Idle(0.0)
            }
        };
        if other.breed == Breed::Driver && other.health_share() < CALLS_BELOW && !other.has_called {
            other.has_called = true;
            effects.jolt(8.0);
            calls += 100;
            radio.write(Radio::Halved);
        }

        let aboard = other.aboard;
        if let Some((destination, speed)) = pursuit {
            walk = other
                .route
                .follow(&ground, pos.tile, destination, aboard, dt)
                .map(|goal| (goal, speed));
            if walk.is_none() && sees {
                // Nothing leads there.
                other.face_walk(towards);
            }
        } else {
            other.route = Route::default();
        }
        if let Some((goal, speed)) = walk {
            let way = goal - pos.tile;
            let distance = way.length();
            if distance > 0.08 {
                let ahead = way.normalize();
                let steer = in_a_crowd(ahead, pos.tile, traits.girth + 0.2, born, aboard, &crowd);
                let length = (speed * dt).min(distance);
                let before = pos.tile;
                let step =
                    |way: Vec2| step_in_the_dark(&ground, shunned, before, way * length, aboard);
                pos.tile = step(steer);
                // Fall in line where there is no room to pass.
                if steer != ahead && (pos.tile - before).dot(ahead) < length * HeldUp::GETS_ON {
                    pos.tile = step(ahead);
                }
                let got = (pos.tile - before).dot(ahead);
                if other.held_up.look(got, speed, dt) {
                    // It stands there and looks at whom it wants.
                    if sees {
                        other.face_walk(towards);
                    }
                } else {
                    // Right in front of its goal the smallest push would turn it around.
                    if distance > TURNS_FROM {
                        other.face_walk(way);
                    }
                    other.stride += before.distance(pos.tile);
                }
            } else {
                other.held_up = HeldUp::default();
            }
        } else {
            // It does not walk, so nothing holds it up.
            other.held_up = HeldUp::default();
        }
    }
    run.turn_to(turn);
    if calls > 0 {
        for (_, mut other, ..) in &mut strangers {
            other.wake();
        }
    }
    if calls >= 100 && ground.deck.is_some() {
        for index in 0..4 {
            let tile = Vec2::new(
                DECK_X + 1.0 + (index % 2) as f32 * 2.0,
                0.8 + index as f32 * 2.0,
            );
            let crawler = new_stranger(Breed::Crawler, false).hunt_at_once();
            spawn_stranger(&mut commands, &art, tile, FLOOR, crawler).insert(OnRival);
        }
    }
}

fn strike(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    player: &mut Player,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
    at: Pos,
    traits: &Traits,
    way: Vec2,
) {
    let push = way * (4.0 + traits.damage * 0.25);
    let damage = (traits.damage, Toll::Strangers);
    if hurt(
        commands, art, run, player, effects, say, cues, at, damage, push,
    ) && traits.damage > 12.0
    {
        run.me.is_wounded = true;
    }
}

impl Stranger {
    fn acting(&self) -> Act {
        match self.mood {
            _ if self.leap.is_some() => Act::Leap,
            _ if self.performs > 0.0 => self.poses.unwrap_or(Act::Wind),
            // Nothing hides the sign that it is about to strike.
            Mood::Winding(_) => Act::Wind,
            Mood::Rushing(..) if self.breed == Breed::Brute => Act::Rush,
            Mood::Rushing(..) | Mood::Firing(..) => Act::Attack,
            _ if self.flinch > 0.0 => Act::Hit,
            _ if self.follows_through > 0.0 => Act::Attack,
            Mood::Reeling(_) => Act::Reel,
            Mood::Waiting => Act::Waiting,
            Mood::Wrecking(left) if left % 0.8 < 0.5 => Act::Wind,
            Mood::Wrecking(_) => Act::Attack,
            _ if self.stands_for < STANDS_AFTER => Act::Walk,
            _ => Act::Idle,
        }
    }

    /// How the ones that look like people stand.
    fn stance(&self, before: Stance) -> Stance {
        let facing = direction_index(self.facing);
        let (way, legs) = match self.stands_for < STANDS_AFTER {
            true => legs_under(facing, facing, self.stride.rem_euclid(TWO_STEPS)),
            false => (facing, Legs::Stand),
        };
        let pose = match self.act {
            Act::Reel | Act::Hit => Pose::Hurt,
            Act::Wind if self.breed == Breed::Driver && self.bursts < 2 => Pose::with(DRIVERS_GUN),
            Act::Wind => Pose::Draws,
            _ if matches!(self.mood, Mood::Firing(..)) => Pose::with(DRIVERS_GUN),
            Act::Leap | Act::Attack => Pose::Strikes,
            _ if self.breed == Breed::Driver => Pose::with(DRIVERS_GUN),
            _ => Pose::Idle,
        };
        Stance {
            way,
            legs: match self.act {
                Act::Leap => Legs::Dash,
                _ => legs,
            },
            facing,
            pose,
            tool: Some(match pose {
                Pose::Pistol | Pose::LongGun => Tool::Gun(DRIVERS_GUN),
                _ => Tool::Bar,
            }),
            ..before
        }
    }
}

/// Like the walls that go transparent for whoever is behind them.
const SEEN_THROUGH: f32 = 0.6;
/// What is left to see of whoever hides in the dark.
const IN_THE_DARK: f32 = 0.14;
/// What the driving snow leaves of a drifter that walks in it.
const HARDLY_SEEN: f32 = 0.16;

/// Whether something as wide as the brute stands in the picture before somebody.
fn hides(wide: Pos, behind: Pos) -> bool {
    let away = project(behind.tile, behind.height) - project(wide.tile, wide.height);
    let is_in_front = wide.tile.element_sum() > behind.tile.element_sum();
    is_in_front && away.x.abs() < 34.0 && (-10.0..62.0).contains(&away.y)
}

pub fn pose_strangers(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    creatures: Res<Creatures>,
    run: Res<Run>,
    own: Res<Own>,
    players: Query<(&Player, &Pos)>,
    bouts: Query<&Bout>,
    mut strangers: Query<(
        Entity,
        &mut Stranger,
        &Pos,
        Option<&mut Stance>,
        &mut Sprite,
        &mut Anchor,
    )>,
) {
    let dt = time.delta_secs();
    // Whom the picture follows. For somebody who was left behind that is one of the others.
    let seen = players.iter().find(|(_, at)| at.tile == own.tile);
    let is_hiding = |pos: &Pos| seen.is_some_and(|(_, at)| hides(*pos, *at));
    for (entity, mut other, pos, stance, mut sprite, mut anchor) in &mut strangers {
        let goal = match other.breed {
            _ if other.is_hidden => IN_THE_DARK,
            Breed::Drifter if other.is_in_the_snow() => HARDLY_SEEN,
            Breed::Brute | Breed::Smelter | Breed::Stargazer | Breed::Custodian
                if is_hiding(pos) =>
            {
                SEEN_THROUGH
            }
            _ => 1.0,
        };
        let step = 5.0 * dt;
        other.solid += (goal - other.solid).clamp(-step, step);
        if other.stride == other.stood_at {
            other.stands_for += dt;
        } else {
            other.stood_at = other.stride;
            other.stands_for = 0.0;
        }
        let act = other.acting();
        if act == other.act {
            other.acts_for += dt;
        } else {
            (other.act, other.acts_for) = (act, 0.0);
        }
        let color = match other.mood {
            _ if other.flinch > 0. && other.breed.is_mechanical() => {
                // Heat the metal briefly. Keep the warning colour of the
                // valves and the blue vents readable while taking fire.
                let t = (other.flinch / FLINCHES).min(1.);
                Color::linear_rgb(1. + 2.8 * t, 1. + 0.97 * t, 1. + 0.25 * t)
            }
            _ if other.flinch > 0.0 => STRUCK,
            _ if other.is_open() => OPEN,
            _ if let Some(tint) = other.hide.tint() => tint,
            _ if other.burns > 0.0 => Color::srgb(1.7, 0.95, 0.6),
            _ if other.chilled > 0.0 => Color::srgb(0.6, 0.95, 1.5),
            _ => other.tint,
        };
        if other.is_under {
            // Without a shadow either. A black dot would leave its colour behind, see `relief::tag_dots`.
            let gone = Color::WHITE.with_alpha(0.0);
            art.repaint(Look::Dot, gone, &mut sprite, &mut anchor);
            continue;
        }
        if let Some(machine) = other.breed.machine() {
            let frame = machine.look(direction_index(other.facing), act, other.stride);
            art.repaint(
                frame,
                color.with_alpha(other.solid),
                &mut sprite,
                &mut anchor,
            );
            continue;
        }
        if other.breed == Breed::Custodian {
            let walks = custodian::walk(other.stride, other.stands_for < STANDS_AFTER);
            let bout = bouts.get(entity).ok();
            let (rig, worn) = bout.map_or((walks, 0), |bout| bosses::rig(bout, walks));
            let frame = Look::Custodian(rig, worn, direction_index(other.facing));
            art.repaint(
                frame,
                color.with_alpha(other.solid),
                &mut sprite,
                &mut anchor,
            );
            continue;
        }
        if let Some(who) = other.breed.creature() {
            let look = Look::Creature {
                who,
                // The arm only goes all the way up when the blow is about to come.
                frame: creatures.frame(
                    who,
                    act,
                    match other.holds_back() {
                        true => 0.0,
                        false => other.acts_for,
                    },
                    other.stride,
                ),
                direction: direction_index(other.facing),
            };
            let solid = if other.is_under { 0.0 } else { other.solid };
            let color = color.with_alpha(solid);
            art.repaint(look, color, &mut sprite, &mut anchor);
            continue;
        }
        let Some(mut stance) = stance else {
            let (skin, guise) = match other.breed {
                Breed::Driver => (run.driver, Guise::Driver),
                _ => (run.skin(), Guise::Double),
            };
            commands.entity(entity).insert(Stance {
                guise: Some(guise),
                ..Stance::of(skin)
            });
            spawn_above(&mut commands, &art, entity);
            continue;
        };
        stance.set_if_neq(Stance {
            color,
            ..other.stance(*stance)
        });
    }
}

impl Stranger {
    /// Nobody can tell it from the snow until it aims, or somebody hits it.
    fn is_in_the_snow(&self) -> bool {
        self.flinch <= 0.0 && matches!(self.act, Act::Idle | Act::Walk | Act::Waiting)
    }
}

/// How the fire in it shows: radius, power and height.
struct Fire(f32, f32, f32);

impl Stranger {
    fn fire(&self) -> Fire {
        let is_big = self.breed.is_heavy() || self.breed == Breed::Specimen;
        match self.act {
            _ if self.is_under => Fire(0.0, 0.0, 0.0),
            _ if self.flinch > 0.0 && !self.breed.is_mechanical() => Fire(60.0, 3.0, self.chest()),
            _ if self.is_hidden => Fire(0.0, 0.0, 0.0),
            _ if self.hide.tint().is_some() => Fire(70.0, 1.9, self.chest()),
            Act::Wind if self.breed == Breed::Double => Fire(60.0, 1.4, 30.0),
            _ if self.breed == Breed::Double => Fire(0.0, 0.0, 0.0),
            Act::Reel if self.breed == Breed::Custodian => Fire(150., 2.5, 47.),
            Act::Wind if self.breed == Breed::Custodian => Fire(122., 2.1, 54.),
            _ if self.breed == Breed::Custodian => Fire(125., 2.1, 50.),
            Act::Reel if self.breed.machine().is_some() => Fire(58., 1.4, 19.),
            Act::Wind if is_big => Fire(100.0, 2.4, 26.0),
            Act::Wind => Fire(72.0, 2.2, 18.0),
            Act::Attack | Act::Rush | Act::Leap if is_big => Fire(90.0, 1.2, 26.0),
            Act::Attack | Act::Rush | Act::Leap => Fire(64.0, 1.0, 18.0),
            // The afterglow of a branch's machinery picks out its keeper,
            // even in the dark. One lamp. A warning still takes precedence.
            _ if self.is_boss() => Fire(80., 1.12, self.chest() + 14.),
            _ if is_big => Fire(56.0, 0.7, 26.0),
            _ if self.breed == Breed::Driver => Fire(44.0, 0.6, 34.0),
            _ => Fire(0.0, 0.0, 0.0),
        }
    }
}

/// Whoever is hit jerks away from it, even if it is too heavy to be pushed. Runs after the sprites have
/// been placed, and only the picture knows about it.
pub fn jerk(
    strangers: Query<&Stranger>,
    mut parts: Query<(Entity, Option<&Above>, &mut Transform), Or<(With<Stranger>, With<Above>)>>,
) {
    for (entity, above, mut transform) in &mut parts {
        let Ok(other) = strangers.get(above.map_or(entity, |above| above.of)) else {
            continue;
        };
        if other.flinch > 0.0 {
            let way = project(other.shove, 0.0).normalize_or_zero();
            let back = way * JERKS_BACK * other.flinch / FLINCHES;
            transform.translation += back.round().extend(0.0);
        }
    }
}

/// Seconds for which the shoulders jerk up before a blow.
const JERKS: f32 = 0.2;

/// Everything about the sign before a blow that is seen from behind too: the fire in it lights up the
/// ground, its shoulders jerk, and steam and sparks shoot out of its back.
pub fn give_signs(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    bouts: Query<&Bout>,
    mut strangers: Query<(Entity, &Stranger, &Pos, &Layer, &mut Glow)>,
) {
    // While everything holds still, a sign that has just begun would begin again in every step.
    if time.delta_secs() == 0.0 {
        return;
    }
    for (entity, other, pos, layer, mut glow) in &mut strangers {
        let Fire(radius, power, lift) = other.fire();
        if other.is_boss() {
            glow.color = match other.breed {
                Breed::Specimen => BROTH,
                _ if other.flinch > 0.
                    || matches!(other.act, Act::Wind | Act::Attack | Act::Rush | Act::Leap) =>
                {
                    EMBERS
                }
                Breed::Sawyer => Vec3::new(1., 0.61, 0.18),
                Breed::Stargazer => Vec3::new(0.25, 0.56, 1.),
                Breed::Icebound | Breed::Maw => COLD,
                Breed::Drowned => Vec3::new(0.27, 0.86, 0.84),
                Breed::Tenant => Vec3::new(1., 0.16, 0.37),
                _ => EMBERS,
            };
        }
        if other.breed == Breed::Custodian {
            let bout = bouts.get(entity).ok();
            glow.color = match bout.map(|bout| bosses::rig(bout, Rig::Idle).0) {
                Some(Rig::Pressure) => Vec3::new(1., 0.13, 0.33),
                Some(Rig::Rods(_)) => Vec3::new(1., 0.68, 0.14),
                Some(Rig::Brace) => Vec3::new(1., 0.47, 0.055),
                Some(Rig::Vent) => Vec3::new(0.23, 0.68, 1.),
                _ => EMBERS,
            };
        }
        if other.breed.machine().is_some() {
            glow.color = if other.act == Act::Reel {
                COLD
            } else {
                Vec3::new(1., 0.24, 0.12)
            };
        }
        if (glow.radius, glow.power, glow.lift) != (radius, power, lift) {
            glow.radius = radius;
            glow.power = power;
            glow.lift = lift;
        }
        let begins = other.act == Act::Wind && other.acts_for == 0.0 && !other.is_under;
        if !begins || other.breed == Breed::Double {
            continue;
        }
        commands.entity(entity).insert(Trembles(JERKS));
        let back = -other.facing.normalize_or(Vec2::Y) * 0.45;
        for index in 0..14 {
            let index = index as f32;
            let aside = Vec2::from_angle(index * 2.4) * 0.3;
            let is_steam = index < 6.0;
            let from = Pos::at(
                pos.tile + back + aside * 0.4,
                pos.height + other.chest() * 1.2,
            );
            let particle = Particle {
                drift: aside + back,
                rise: 46.0 + index % 4.0 * 14.0,
                gravity: if is_steam { 50.0 } else { 90.0 },
                left: 0.5,
            };
            if is_steam {
                let steam = Cloud {
                    seconds: 0.5,
                    from: Vec2::splat(3.0),
                    to: Vec2::new(10.0, 8.0),
                    alpha: 0.5,
                };
                let grey = Color::srgb(0.62, 0.66, 0.72);
                commands.spawn((
                    speck(&art, grey, 3.0),
                    particle,
                    steam,
                    from,
                    *layer,
                    Nudge(0.4),
                ));
            } else {
                let hot = Color::srgb(2.6, 0.75, 0.15);
                commands.spawn((speck(&art, hot, 2.0), particle, from, *layer, Nudge(0.8)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::stops::Stop;

    #[test]
    fn boss_health_scales_with_the_crew_and_levels_off_on_long_routes() {
        use crate::wardrobe::Skin;
        let mut run = Run::new(1, default());
        run.trips = 40;
        let guardian = |run: &Run| new_stranger(Breed::Custodian, false).facility_guardian(run);
        let base = Stranger::most_health(Breed::Custodian);
        for players in 1..=SEATS {
            run.me.level = 6;
            run.seat(std::array::from_fn(|who| {
                (who < players).then_some(Skin::Miner)
            }));
            let extra = 0.35 * (players - 1) as f32;
            for kind in BossKind::ALL {
                let breed = boss_breed(kind);
                let mut crew = new_stranger(breed, false).branch_boss(&run);
                let ratio = crew.health() / Stranger::most_health(breed);
                assert!((ratio - (1.0 + extra)).abs() < 0.001, "{kind:?}");
                crew.set_health(crew.health() / 2.0);
                assert_eq!(crew.health_share(), 0.5);
            }
            let full = guardian(&run).health();
            assert!((full / base - (1.9 + (players - 1) as f32)).abs() < 0.001);
            run.me.level = 30;
            assert_eq!(guardian(&run).health(), full);
            run.bosses_beaten = BossKind::ALL.to_vec();
            assert_eq!(guardian(&run).health(), full * 0.5);
            run.bosses_beaten.clear();
        }
    }

    #[test]
    fn the_guardian_does_not_come_aboard_with_the_visitors() {
        let run = Run::new(1, default());
        let driver = new_stranger(Breed::Driver, false).hunt_at_once();
        assert!(!driver.facility_guardian(&run).can_be_called());
        let walker = new_stranger(Breed::Walker, false).hunt_at_once();
        assert!(walker.can_be_called());
    }

    #[test]
    fn two_runners_have_to_overtake_each_other_to_draw_the_hunter() {
        let mut walker = new_stranger(Breed::Walker, false);
        walker.quarry = Some(1);
        let mut people = [
            (0, false, Pos::new(3.9, 0.0, 0.0)),
            (1, false, Pos::new(-4.0, 0.0, 0.0)),
        ];
        assert_eq!(walker.closest(Vec2::ZERO, &people), Some(1));
        people[0].2.tile.x = 3.0;
        assert_eq!(walker.closest(Vec2::ZERO, &people), Some(0));
        people[0].1 = true;
        assert_eq!(walker.closest(Vec2::ZERO, &people), Some(1));
        assert_eq!(walker.closest(Vec2::ZERO, &people[..1]), Some(0));
    }

    #[test]
    fn walking_along_the_edge_of_two_pictures_does_not_flicker() {
        let mut walker = new_stranger(Breed::Walker, false);
        for (degrees, expected) in [(0.0_f32, 0), (24.0, 0), (32.0, 1), (21.0, 1), (12.0, 0)] {
            walker.face_walk(Vec2::from_angle(degrees.to_radians()));
            assert_eq!(direction_index(walker.facing), expected);
        }
    }

    #[test]
    fn a_sidestep_behind_a_wall_does_not_send_a_hunter_back() {
        let mut ground = Ground {
            stop: Some(Stop::Halt),
            ..default()
        };
        ground
            .outside_blocked
            .extend((7..=9).map(|y| IVec2::new(10, y)));
        let mut route = Route::default();
        let from = Vec2::new(8.5, 8.5);
        let left = Vec2::new(12.5, 7.95);
        let right = Vec2::new(12.5, 8.05);
        let via = route.follow(&ground, from, left, false, 0.2).unwrap();
        assert!(via.y < from.y);
        assert_eq!(route.follow(&ground, from, right, false, 0.2), Some(via));
        // A real change in the player's course warrants turning around.
        let far = Vec2::new(12.5, 10.5);
        assert!(route.follow(&ground, from, far, false, 0.01).unwrap().y > from.y);
    }

    #[test]
    fn a_hunter_comes_up_to_a_shut_door_then_runs_through() {
        let mut ground = Ground {
            stop: Some(Stop::Station),
            ..default()
        };
        let door = IVec2::new(10, 8);
        ground.doors.insert(door, crate::ground::Latch::Shut);
        ground
            .outside_blocked
            .extend((4..=12).map(|y| IVec2::new(10, y)));
        let mut route = Route::default();
        let mut at = Vec2::new(7.5, 8.5);
        let to = Vec2::new(13.5, 8.5);
        for open in [false, true] {
            if open {
                ground.doors.remove(&door);
                ground.unblock(door);
            }
            for _ in 0..120 {
                let goal = route.follow(&ground, at, to, false, 1.0 / 60.0).unwrap();
                at = ground.slide(at, (goal - at).clamp_length_max(0.05), false);
            }
            if open {
                assert_eq!(at, to);
            } else {
                assert!((9.6..9.75).contains(&at.x), "{at}");
            }
        }
    }

    #[test]
    fn a_wave_never_costs_more_than_it_may() {
        let mut rng = fastrand::Rng::with_seed(3);
        for budget in 0..40 {
            for rank in 0..4 {
                let wave = choose_wave(&mut rng, budget, rank);
                let price: u32 = wave.iter().map(|breed| breed.price()).sum();
                assert_eq!(price, budget, "there is always a crawler to fill it up");
                assert!(rank >= 2 || !wave.contains(&Breed::Brute));
            }
        }
    }

    #[test]
    fn between_two_flares_the_way_out_is_to_the_side() {
        let flares = [0.0, 4.0].map(|x| (Pos::new(x, 0.0, 0.0), 4.4));
        let mut at = Vec2::new(2.2, 0.4);
        for _ in 0..100 {
            let Some(way) = away_from_all(flares.iter(), at, 0.0) else {
                return;
            };
            at += way * 0.1;
        }
        panic!("still in the light at {at}");
    }

    #[test]
    fn a_sign_waits_while_time_stands_still() {
        let mut world = World::new();
        world.insert_resource(Art::blank());
        world.init_resource::<Time>();
        let mut other = new_stranger(Breed::Walker, false);
        other.act = Act::Wind;
        let glow = Glow::new(EMBERS, 0.0, 0.0);
        world.spawn((other, Pos::default(), Layer::Train, glow));
        let sparks = |world: &mut World| {
            world.run_system_once(give_signs).unwrap();
            world.query::<&Particle>().iter(world).count()
        };
        assert_eq!(sparks(&mut world), 0);
        let mut time = world.resource_mut::<Time>();
        time.advance_by(std::time::Duration::from_millis(16));
        assert_eq!(sparks(&mut world), 14);
    }

    #[test]
    fn a_blow_in_the_right_moment_throws_it_off() {
        let mut other = new_stranger(Breed::Walker, false).hunt_at_once();
        assert!(!other.is_open());
        other.mood = Mood::Winding(OPENS_FOR + 0.1);
        assert!(!other.is_countered(true, false), "too early");
        other.mood = Mood::Winding(OPENS_FOR);
        assert!(!other.is_countered(true, false), "it has braced");
        other.is_braced = false;
        assert!(
            !other.is_countered(false, false),
            "the button was still down"
        );
        other.is_braced = false;
        assert!(other.is_countered(true, false));
        other.hurt(3.0, Vec2::X, true, None);
        assert!(matches!(other.mood, Mood::Reeling(left) if left > 1.0));
        assert_eq!(other.health(), Stranger::most_health(Breed::Walker) - 3.0);
    }

    #[test]
    fn a_boss_takes_full_damage_when_its_map_rule_is_active() {
        let mut boss = new_stranger(Breed::Brute, false).branch_boss(&Run::new(1, default()));
        let full = boss.health();
        boss.set_boss_resistance(0.55);
        boss.hurt(10.0, Vec2::ZERO, false, None);
        assert_eq!(boss.health(), full - 5.5);
        boss.set_boss_resistance(1.0);
        boss.hurt(10.0, Vec2::ZERO, false, None);
        assert_eq!(boss.health(), full - 15.5);
    }
}
