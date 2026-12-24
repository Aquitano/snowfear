//! Everything that comes at the player. All of them warn before they strike, and whoever hits them in
//! that moment throws them off their feet.

use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    arms::{Gun, bleed_out, spawn_in_hand, spawn_nail},
    art::{
        Art, Look,
        figures::{Legs, Pose, Tool},
        models::FLOOR,
    },
    blood::{Blood, leave_stain},
    body::{Stance, legs_under, spawn_above},
    effects::{Effects, Particle, Say, Settles, flash},
    flare::BurningFlare,
    ground::{Ground, Side},
    haunt::Intruder,
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    learn::Perk,
    loot::{Chance, drop_loot},
    player::{Player, direction_index, hurt},
    rival::{DECK_X, OnRival, Radio},
    run::{Ending, Journey, Loot, Run, Toll},
    sound::{By, Cue, CueAt},
    stops::AtStop,
    traces::Treads,
    train::{CAR_PITCH, TRAIN_WIDTH, car_start},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Breed {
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
    girth: f32,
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
            },
            Breed::Brute => Traits {
                health: 58.0,
                speed: 1.9,
                winds: 0.75,
                reach: 1.5,
                damage: 30.0,
                embers: 7,
                light: 0.25,
                girth: 0.8,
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
            },
        }
    }

    /// What a wave pays for it.
    pub fn price(self) -> u32 {
        match self {
            Breed::Crawler => 1,
            Breed::Walker => 2,
            Breed::Shooter => 3,
            Breed::Brute => 7,
            Breed::Double | Breed::Driver => 99,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    /// Stands in line until something wakes it.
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

/// From one train to the other.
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
        let up = (self.at * std::f32::consts::PI).sin() * Self::HIGHEST;
        let pos = Pos {
            tile: self.from.lerp(self.to, self.at),
            height: FLOOR + up,
        };
        (pos, self.at >= 1.0)
    }
}

#[derive(Component, Debug)]
pub struct Stranger {
    pub breed: Breed,
    pub aboard: bool,
    pub facing: Vec2,
    /// Seconds for which it still burns.
    pub burns: f32,
    health: f32,
    mood: Mood,
    stride: f32,
    goal: Option<Vec2>,
    think_in: f32,
    shove: Vec2,
    /// Turns white for a moment when it is hit.
    flinch: f32,
    leap: Option<Leap>,
    /// How many times it has fired since it last rushed.
    bursts: u32,
    has_called: bool,
    /// Seconds for which it stands still while somebody looks at it.
    stares: f32,
}

const STRIDE_PER_TILE: f32 = 2.2;
const DRIVERS_GUN: Gun = Gun::Organ;
const SIGHT: f32 = 7.0;
const LOSES_SIGHT: f32 = 14.0;
const FLARE_FEAR: f32 = 4.4;
/// How far away fresh blood draws it.
const SMELLS_BLOOD: f32 = 9.0;
const RUSHES: f32 = 8.0;
const LEAP_SECONDS: f32 = 0.5;
const WRECKS_IN: f32 = 7.0;
/// Seconds of warning at the first stop, and for how long it steps back after it has hit.
const FIRST_WARNS: f32 = 0.7;
const FIRST_STEPS_BACK: f32 = 5.0;
pub const BLACK_BLOOD: Color = Color::srgb(0.13, 0.015, 0.03);

impl Stranger {
    pub fn health_share(&self) -> f32 {
        (self.health / self.breed.traits().health).clamp(0.0, 1.0)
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
        !matches!(self.mood, Mood::Waiting | Mood::Idle(_)) && self.health > 0.0
    }

    pub fn can_be_hurt(&self) -> bool {
        self.health > 0.0
    }

    /// Whether a blow now would throw it off its feet.
    pub fn is_open(&self) -> bool {
        matches!(self.mood, Mood::Winding(_)) && self.breed != Breed::Double
    }

    pub fn girth(&self) -> f32 {
        self.breed.traits().girth
    }

    pub fn wait(mut self) -> Self {
        self.mood = Mood::Waiting;
        self
    }

    pub fn stare(mut self, seconds: f32) -> Self {
        self.stares = seconds;
        self
    }

    pub fn hunt_at_once(mut self) -> Self {
        self.mood = Mood::Hunting;
        self
    }

    pub fn wake(&mut self) {
        if self.mood == Mood::Waiting {
            self.mood = Mood::Hunting;
        }
    }

    pub fn hurt(&mut self, damage: f32, push: Vec2, is_thrown: bool) {
        let traits = self.breed.traits();
        self.health -= damage;
        self.flinch = 0.09;
        self.shove += push * traits.light;
        if is_thrown && self.breed != Breed::Driver {
            self.mood = Mood::Reeling(1.1);
        } else if matches!(self.mood, Mood::Waiting | Mood::Idle(_)) {
            self.mood = Mood::Hunting;
        } else if traits.light >= 1.0 && matches!(self.mood, Mood::Hunting | Mood::Circling(_)) {
            // The light ones stagger from anything.
            self.mood = Mood::Reeling(0.16);
        }
    }
}

impl Stranger {
    pub fn is_leaping(&self) -> bool {
        self.leap.is_some()
    }
}

pub fn new_stranger(breed: Breed, aboard: bool) -> Stranger {
    Stranger {
        breed,
        aboard,
        facing: Vec2::Y,
        burns: 0.0,
        health: breed.traits().health,
        mood: if aboard {
            Mood::Reeling(0.6)
        } else {
            Mood::Idle(1.0)
        },
        stride: 0.0,
        goal: None,
        think_in: 0.0,
        shove: Vec2::ZERO,
        flinch: 0.0,
        leap: None,
        bursts: 0,
        has_called: false,
        stares: 0.0,
    }
}

pub fn spawn_stranger(
    commands: &mut Commands,
    art: &Art,
    tile: Vec2,
    height: f32,
    stranger: Stranger,
) -> Entity {
    let layer = if stranger.aboard {
        Layer::Train
    } else {
        Layer::NearSide
    };
    let has_gun = stranger.breed == Breed::Shooter;
    let entity = commands
        .spawn((
            crate::InRun,
            stranger,
            Treads::default(),
            Pos { tile, height },
            layer,
            art.sprite(Look::Stranger {
                direction: 2,
                frame: 0,
            }),
        ))
        .id();
    if has_gun {
        spawn_in_hand(commands, art, entity);
    }
    entity
}

/// Spends what a wave may cost on whatever the round has got to.
pub fn choose_wave(rng: &mut fastrand::Rng, mut budget: u32, rank: u32) -> Vec<Breed> {
    let mut open = vec![Breed::Crawler, Breed::Walker];
    if rank >= 1 {
        open.push(Breed::Shooter);
    }
    if rank >= 2 {
        open.push(Breed::Brute);
    }
    let mut wave = Vec::new();
    while budget > 0 {
        let affordable: Vec<Breed> = open
            .iter()
            .copied()
            .filter(|breed| breed.price() <= budget)
            .collect();
        let Some(breed) = rng.choice(&affordable).copied() else {
            break;
        };
        budget -= breed.price();
        wave.push(breed);
    }
    wave
}

/// The way out of the light of all flares around a place, the closest one counting most.
fn away_from_all<'a>(flares: impl Iterator<Item = &'a Pos>, from: Vec2) -> Option<Vec2> {
    flares
        .map(|flare| from - flare.tile)
        .filter(|away| away.length() < FLARE_FEAR)
        .map(|away| away.normalize_or(Vec2::X) * (FLARE_FEAR - away.length()))
        .reduce(|a, b| a + b)
        .map(|away| away.normalize_or(Vec2::X))
}

fn is_looked_at(player: &Player, from: Vec2, at: Vec2) -> bool {
    (at - from).normalize_or_zero().dot(player.facing) > 0.25
}

pub fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    (mut cues, mut cues_there, mut radio): (
        MessageWriter<By>,
        MessageWriter<CueAt>,
        MessageWriter<Radio>,
    ),
    player: Single<(&mut Player, &Pos), Without<Stranger>>,
    flares: Query<&Pos, (With<BurningFlare>, Without<Stranger>)>,
    trail: Query<(&Blood, &Pos), Without<Stranger>>,
    mut strangers: Query<(Entity, &mut Stranger, &mut Pos, &mut Layer)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    let (mut player, at) = player.into_inner();
    let at = *at;
    let is_beside = run.rival.is_beside();
    let is_docked = matches!(run.journey, Journey::Docked(_));
    player.is_threatened = player.aboard
        && strangers
            .iter()
            .any(|(_, other, ..)| other.aboard && other.is_awake());
    let crowd: Vec<(Entity, Vec2)> = strangers
        .iter()
        .map(|(entity, _, pos, _)| (entity, pos.tile))
        .collect();
    let mut calls = 0;
    // The very first one gives a newcomer time to see what is coming.
    let is_the_first = is_docked && run.trips == 0;
    for (entity, mut other, mut pos, mut layer) in &mut strangers {
        let mut traits = other.breed.traits();
        if is_the_first {
            traits.winds = FIRST_WARNS;
        }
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
                commands.entity(entity).remove::<OnRival>();
                effects.jolt(2.5);
                cues_there.write(CueAt {
                    cue: Cue::Lands,
                    tile: pos.tile,
                });
            }
            continue;
        }
        if other.burns > 0.0 {
            other.burns -= dt;
            other.health -= 2.6 * dt;
            if chance.0.f32() < dt * 14.0 {
                let around = Vec2::from_angle(chance.0.f32() * 6.3) * 0.25;
                let fire = Pos {
                    tile: pos.tile + around,
                    height: pos.height + 10.0 + chance.0.f32() * 22.0,
                };
                commands.spawn((
                    crate::effects::speck(&art, Color::srgb(1.6, 0.7, 0.2), 2.0),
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
            die(
                &mut commands,
                &art,
                &mut run,
                &mut chance,
                &mut effects,
                &mut say,
                &mut cues_there,
                other.breed,
                *pos,
                side,
            );
            if other.breed == Breed::Driver {
                run.ending = Some(Ending::TookTheSeat);
            }
            commands.entity(entity).despawn();
            continue;
        }
        other.flinch = (other.flinch - dt).max(0.0);
        if other.shove.length() > 0.2 {
            pos.tile = ground.slide(pos.tile, other.shove * dt, other.aboard);
            let slows = (-9.0 * dt).exp();
            other.shove *= slows;
        }

        let sees = player.aboard == other.aboard && player.leap.is_none();
        let away = at.tile - pos.tile;
        let distance = if sees { away.length() } else { f32::INFINITY };
        let across = away.length();
        let towards = away.normalize_or(Vec2::Y);

        if other.breed == Breed::Double {
            // It holds still while somebody looks.
            let is_seen = is_looked_at(&player, at.tile, pos.tile);
            other.facing = towards;
            if is_seen && sees {
                other.stride = 0.0;
                continue;
            }
        }

        if other.flinch > 0.0 {
            other.stares = 0.0;
        }
        if other.stares > 0.0 && sees && is_looked_at(&player, at.tile, pos.tile) {
            other.stares -= dt;
            other.facing = towards;
            continue;
        }

        let flare = match other.aboard {
            true => None,
            false => away_from_all(flares.iter(), pos.tile),
        };
        other.think_in -= dt;
        let mut speed = 0.0;
        let is_ranged = matches!(other.breed, Breed::Shooter | Breed::Driver);
        let reach = traits.reach;
        // Those on the other train want to get over, or fire from where they are.
        let must_cross = side == Side::Deck && player.aboard && is_beside;
        other.mood = match other.mood {
            Mood::Waiting => {
                if motion.storm > 0.5 || distance < 1.6 {
                    calls += 1;
                    Mood::Hunting
                } else {
                    Mood::Waiting
                }
            }
            Mood::Reeling(left) if left > 0.0 => Mood::Reeling(left - dt),
            Mood::Reeling(_) => Mood::Hunting,
            Mood::Circling(left) if left > 0.0 => {
                let around = (-towards + towards.perp() * 0.8).normalize();
                pos.tile = ground.slide(pos.tile, around * 1.6 * dt, other.aboard);
                other.facing = towards;
                other.stride += dt * 5.0;
                Mood::Circling(left - dt)
            }
            Mood::Circling(_) => Mood::Hunting,
            _ if flare.is_some() && other.breed != Breed::Driver => {
                let flee = flare.unwrap_or(Vec2::X);
                let step = flee * 3.4 * dt;
                pos.tile = ground.slide(pos.tile, step, other.aboard);
                other.facing = flee;
                other.stride += dt * 8.0;
                Mood::Idle(0.6)
            }
            Mood::Winding(left) if left > 0.0 => {
                other.facing = towards;
                Mood::Winding(left - dt)
            }
            Mood::Winding(_) if must_cross && !is_ranged => {
                other.leap = Some(Leap {
                    from: pos.tile,
                    to: Vec2::new(TRAIN_WIDTH - 0.7, pos.tile.y),
                    at: 0.0,
                    seconds: LEAP_SECONDS,
                    aboard: true,
                });
                cues_there.write(CueAt {
                    cue: Cue::Leaps,
                    tile: pos.tile,
                });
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
                Breed::Crawler => Mood::Rushing(0.34, towards),
                Breed::Brute if distance > traits.reach => Mood::Rushing(0.9, towards),
                _ if distance < traits.reach + 0.35 => {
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
                _ => Mood::Reeling(0.55),
            },
            Mood::Rushing(left, way) if left > 0.0 => {
                let before = pos.tile;
                let runs = way * RUSHES * dt;
                pos.tile = ground.slide(pos.tile, runs, other.aboard);
                other.facing = way;
                other.stride += dt * 16.0;
                let is_stopped = before.distance(pos.tile) < runs.length() * 0.35;
                if distance < 0.95 && !player.is_dashing() {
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
                    cues_there.write(CueAt {
                        cue: Cue::Lands,
                        tile: pos.tile,
                    });
                    Mood::Reeling(1.4)
                } else {
                    Mood::Rushing(left - dt, way)
                }
            }
            Mood::Rushing(..) => Mood::Reeling(0.3),
            Mood::Firing(wait, left) if wait > 0.0 => {
                other.facing = towards;
                Mood::Firing(wait - dt, left)
            }
            Mood::Firing(_, 0) => Mood::Circling(if other.breed == Breed::Driver {
                0.5
            } else {
                1.3
            }),
            Mood::Firing(_, left) => {
                let loose = if other.breed == Breed::Driver {
                    0.34
                } else {
                    0.08
                };
                let turn = (chance.0.f32() - 0.5) * loose;
                let way = Vec2::from_angle(turn).rotate(towards);
                spawn_nail(&mut commands, &art, *pos, way, traits.damage);
                let muzzle = Pos {
                    tile: pos.tile + way * 0.8,
                    height: pos.height,
                };
                let red = Vec3::new(1.0, 0.4, 0.2);
                flash(&mut commands, muzzle, red, 120.0, 1.5, 0.06);
                cues_there.write(CueAt {
                    cue: Cue::Shot(Gun::Longarm),
                    tile: pos.tile,
                });
                Mood::Firing(0.13, left - 1)
            }
            Mood::Wrecking(left) => {
                let is_alone = other.aboard && !player.aboard;
                if !is_alone {
                    Mood::Hunting
                } else if left > 0.0 {
                    other.stride += dt * 6.0;
                    Mood::Wrecking(left - dt)
                } else {
                    let broken = run
                        .belongings
                        .iter()
                        .filter(|thing| thing.id > 0 && thing.is_built())
                        .min_by(|a, b| {
                            let away = |tile: Vec2| tile.distance(pos.tile);
                            away(a.tile()).total_cmp(&away(b.tile()))
                        })
                        .map(|thing| (thing.id, thing.kind));
                    if let Some((id, kind)) = broken {
                        while !run.crack(id) {}
                        effects.jolt(3.0);
                        cues_there.write(CueAt {
                            cue: Cue::LostBelonging,
                            tile: pos.tile,
                        });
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
                // To the edge, beside a car that is open.
                let last = car_start(run.cars_open - 1) + CAR_PITCH - 1.8;
                let edge = Vec2::new(
                    DECK_X + if is_ranged { 1.6 } else { 0.4 },
                    (at.tile.y + (entity.index_u32() % 5) as f32 - 2.0).clamp(0.6, last),
                );
                if pos.tile.distance(edge) < 0.45 {
                    other.facing = towards;
                    Mood::Winding(traits.winds)
                } else {
                    if other.think_in <= 0.0 {
                        other.think_in = 0.25;
                        other.goal = ground.next_step(pos.tile, edge, false);
                    }
                    speed = traits.speed * 1.15;
                    Mood::Hunting
                }
            }
            Mood::Hunting if is_ranged && across < reach && distance > 2.2 => {
                if other.breed == Breed::Driver && distance > 5.5 {
                    speed = traits.speed;
                    other.goal = ground.next_step(pos.tile, at.tile, other.aboard);
                }
                if other.think_in <= 0.0 {
                    other.think_in = 0.5;
                    Mood::Winding(traits.winds)
                } else {
                    Mood::Hunting
                }
            }
            Mood::Hunting if is_ranged && distance <= 2.2 => {
                let step = -towards * traits.speed * dt;
                pos.tile = ground.slide(pos.tile, step, other.aboard);
                other.facing = towards;
                other.stride += dt * 7.0;
                if other.think_in <= 0.0 {
                    other.think_in = 1.0;
                    Mood::Winding(traits.winds * 0.7)
                } else {
                    Mood::Hunting
                }
            }
            Mood::Hunting if distance < reach => Mood::Winding(traits.winds),
            Mood::Hunting if other.breed == Breed::Brute && (3.0..5.5).contains(&distance) => {
                cues_there.write(CueAt {
                    cue: Cue::Roars,
                    tile: pos.tile,
                });
                Mood::Winding(traits.winds)
            }
            Mood::Hunting if distance < LOSES_SIGHT || other.aboard || is_beside => {
                if other.think_in <= 0.0 {
                    other.think_in = 0.2;
                    other.goal = ground.next_step(pos.tile, at.tile, other.aboard);
                }
                speed = traits.speed;
                Mood::Hunting
            }
            Mood::Hunting => Mood::Idle(1.0),
            Mood::Idle(_) if distance < SIGHT || is_beside || other.aboard => Mood::Hunting,
            Mood::Idle(left) if left > 0.0 => Mood::Idle(left - dt),
            Mood::Idle(_) => {
                if other.think_in <= 0.0 {
                    // Along the trail towards whoever has left it.
                    let scent = trail
                        .iter()
                        .filter(|(_, at)| (0.5..SMELLS_BLOOD).contains(&at.tile.distance(pos.tile)))
                        .max_by(|(a, _), (b, _)| a.left.total_cmp(&b.left))
                        .and_then(|(_, at)| ground.next_step(pos.tile, at.tile, false));
                    other.think_in = if scent.is_some() { 0.3 } else { 1.6 };
                    let turn = Vec2::from_angle(run.rng.f32() * std::f32::consts::TAU);
                    other.goal = scent.or(Some(pos.tile + turn * 2.5));
                }
                speed = traits.speed * 0.4;
                Mood::Idle(0.0)
            }
        };
        if other.breed == Breed::Driver && other.health_share() < 0.55 && !other.has_called {
            other.has_called = true;
            effects.jolt(8.0);
            calls += 100;
            radio.write(Radio::Halved);
        }

        if speed > 0.0
            && let Some(goal) = other.goal
        {
            let way = goal - pos.tile;
            if way.length() > 0.08 {
                // They keep out of each other's way.
                let apart: Vec2 = crowd
                    .iter()
                    .filter(|(who, there)| *who != entity && there.distance(pos.tile) < 0.75)
                    .map(|(_, there)| (pos.tile - *there).normalize_or(Vec2::X) * 0.7)
                    .sum();
                let step =
                    (way.normalize() + apart).normalize_or_zero() * (speed * dt).min(way.length());
                pos.tile = ground.slide(pos.tile, step, other.aboard);
                other.facing = way;
                other.stride += speed * dt * STRIDE_PER_TILE;
            }
        }
    }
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
            let entity = spawn_stranger(&mut commands, &art, tile, FLOOR, crawler);
            commands.entity(entity).insert(OnRival);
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

/// Comes apart, and drops what it was worth.
fn die(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    chance: &mut Chance,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<CueAt>,
    breed: Breed,
    at: Pos,
    side: Side,
) {
    let layer = side.layer();
    run.tally.kills += 1;
    let is_big = matches!(breed, Breed::Brute | Breed::Driver | Breed::Double);
    bleed_out(commands, art, at, layer, if is_big { 60 } else { 34 });
    leave_stain(commands, art, at, side, BLACK_BLOOD);
    effects.jolt(if is_big { 9.0 } else { 4.0 });
    effects.freeze(if is_big { 8 } else { 3 });
    cues.write(CueAt {
        cue: if is_big {
            Cue::Roars
        } else {
            Cue::StrangerFalls
        },
        tile: at.tile,
    });
    for piece in 0..if is_big { 9 } else { 4 } {
        let way = Vec2::from_angle(chance.0.f32() * std::f32::consts::TAU);
        let mut gib = commands.spawn((
            crate::InRun,
            Particle {
                drift: way * (1.0 + 2.0 * chance.0.f32()),
                rise: 70.0 + 80.0 * chance.0.f32(),
                gravity: 330.0,
                left: 24.0,
            },
            Settles(side.floor()),
            Pos {
                height: at.height + 14.0,
                ..at
            },
            layer,
            art.sprite(Look::Gib(piece % 3)),
        ));
        match side {
            Side::Snow => {
                gib.insert(AtStop);
            }
            Side::Deck => {
                gib.insert(OnRival);
            }
            Side::Train => {}
        }
    }
    let rng = &mut chance.0;
    let mut drops = vec![Loot::Ember; breed.traits().embers as usize];
    let times = if run.has(Perk::Butcher) { 2 } else { 1 };
    for _ in 0..times {
        drops.extend(match breed {
            Breed::Walker => vec![
                *rng.choice(&[Loot::Coal, Loot::Scrap])
                    .unwrap_or(&Loot::Coal),
            ],
            Breed::Crawler if rng.bool() => vec![Loot::Coal],
            Breed::Crawler | Breed::Driver => Vec::new(),
            Breed::Shooter => vec![Loot::Rounds, Loot::Scrap],
            Breed::Brute => vec![
                Loot::Scrap,
                Loot::Scrap,
                Loot::Scrap,
                Loot::Coal,
                Loot::Coal,
            ],
            Breed::Double => vec![Loot::Coal; 4],
        });
    }
    for loot in drops {
        drop_loot(commands, art, chance, loot, at.tile, Some(side));
    }
    if run.has(Perk::Blood) {
        run.warm(6.0);
    }
    if side == Side::Train && matches!(run.intruder, Some(Intruder::Loose { .. })) {
        run.drive_out();
        say.write(Say::new("It comes apart. What it ate is still in there."));
    }
}

impl Stranger {
    /// How the ones that look like people stand.
    fn stance(&self, before: Stance, has_moved: bool) -> Stance {
        let facing = direction_index(self.facing);
        let (way, legs) = match has_moved {
            true => legs_under(facing, facing, self.stride / STRIDE_PER_TILE),
            false => (facing, Legs::Stand),
        };
        let pose = match self.mood {
            Mood::Reeling(_) => Pose::Hurt,
            _ if self.leap.is_some() => Pose::Strikes,
            Mood::Winding(_) => Pose::Draws,
            Mood::Rushing(..) => Pose::Strikes,
            _ if self.breed == Breed::Driver => Pose::with(DRIVERS_GUN),
            _ => Pose::Idle,
        };
        Stance {
            way,
            legs: if self.leap.is_some() {
                Legs::Dash
            } else {
                legs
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

pub fn pose_strangers(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut strangers: Query<(
        Entity,
        &Stranger,
        Option<&mut Stance>,
        &mut Sprite,
        &mut bevy::sprite::Anchor,
    )>,
    mut strides: Local<HashMap<Entity, f32>>,
) {
    strides.retain(|entity, _| strangers.contains(*entity));
    for (entity, other, stance, mut sprite, mut anchor) in &mut strangers {
        let frame = match other.mood {
            _ if other.leap.is_some() => 4,
            Mood::Winding(_) | Mood::Rushing(..) if other.breed != Breed::Shooter => 4,
            Mood::Wrecking(_) if (other.stride as u32).is_multiple_of(2) => 4,
            _ => (other.stride as u32 % 4) as u8,
        };
        let direction = direction_index(other.facing);
        let bare = match other.breed {
            // Only if too few have been drawn for him to be somebody else.
            Breed::Driver if run.skins[0] == run.skins[1] => Color::srgb(0.95, 0.55, 0.5),
            Breed::Double => Color::srgb(0.72, 0.8, 0.95),
            Breed::Shooter => Color::srgb(1.0, 0.86, 0.6),
            _ => Color::WHITE,
        };
        let color = match other.mood {
            _ if other.flinch > 0.0 => Color::srgb(3.0, 2.6, 2.4),
            Mood::Reeling(left) if left > 0.2 => Color::srgb(0.7, 0.75, 1.1),
            Mood::Winding(_) if other.breed != Breed::Double => Color::srgb(1.9, 0.75, 0.55),
            _ if other.burns > 0.0 => Color::srgb(1.7, 0.95, 0.6),
            _ => bare,
        };
        let look = match other.breed {
            Breed::Walker | Breed::Shooter => Look::Stranger { direction, frame },
            Breed::Crawler => Look::Crawler { direction, frame },
            Breed::Brute => Look::Brute { direction, frame },
            Breed::Double | Breed::Driver => {
                let Some(mut stance) = stance else {
                    let skin = run.skins[usize::from(other.breed == Breed::Driver)];
                    commands.entity(entity).insert(Stance::of(skin));
                    spawn_above(&mut commands, &art, entity);
                    continue;
                };
                let before = strides.insert(entity, other.stride);
                let has_moved = before.is_some_and(|before| before != other.stride);
                stance.set_if_neq(Stance {
                    color,
                    ..other.stance(*stance, has_moved)
                });
                continue;
            }
        };
        art.repaint(look, color, &mut sprite, &mut anchor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let flares = [Pos::new(0.0, 0.0, 0.0), Pos::new(4.0, 0.0, 0.0)];
        let mut at = Vec2::new(2.2, 0.4);
        for _ in 0..100 {
            let Some(way) = away_from_all(flares.iter(), at) else {
                return;
            };
            at += way * 0.1;
        }
        panic!("still in the light at {at}");
    }

    #[test]
    fn a_blow_in_the_right_moment_throws_it_off() {
        let mut other = new_stranger(Breed::Walker, false).hunt_at_once();
        assert!(!other.is_open());
        other.mood = Mood::Winding(0.3);
        assert!(other.is_open());
        other.hurt(3.0, Vec2::X, true);
        assert!(matches!(other.mood, Mood::Reeling(left) if left > 1.0));
        assert_eq!(other.health(), Stranger::most_health(Breed::Walker) - 3.0);
    }
}
