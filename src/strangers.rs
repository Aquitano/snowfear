use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    effects::{Effects, Say, spray},
    gear::BurningCan,
    ground::Ground,
    iso::{Layer, Pos},
    menu::Menu,
    player::{BurningFlare, Player, direction_index, drop_loot},
    run::{Intruder, Journey, Run},
    sound::Cue,
    traces::Treads,
};

#[derive(Component)]
pub struct Stranger {
    pub aboard: bool,
    health: i32,
    mood: Mood,
    facing: Vec2,
    stride: f32,
    goal: Option<Vec2>,
    think_in: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Mood {
    Idle(f32),
    Hunting,
    Reaching(f32),
    Stunned(f32),
}

const SIGHT: f32 = 5.5;
const LOSES_SIGHT: f32 = 9.0;
const FLARE_FEAR: f32 = 4.2;
/// How far a fire can is seen, and how close they come to it.
const FIRE_LURE: f32 = 9.0;
const FIRE_CIRCLE: f32 = 2.4;
pub const HUNTING_SPEED: f32 = 2.85;
const GRAB_REACH: f32 = 1.05;
const REACH_SECONDS: f32 = 0.45;
const GRAB_COLD: f32 = 26.0;

impl Stranger {
    pub fn take_hit(&mut self, damage: i32) {
        self.health -= damage;
        self.mood = Mood::Stunned(if damage > 1 { 1.5 } else { 0.9 });
    }

    pub fn stumble(&mut self) {
        self.mood = Mood::Stunned(1.5);
    }

    pub fn is_hunting(&self) -> bool {
        matches!(self.mood, Mood::Hunting | Mood::Reaching(_))
    }
}

pub fn spawn_stranger(commands: &mut Commands, art: &Art, tile: Vec2, aboard: bool) -> Entity {
    commands
        .spawn((
            crate::InRun,
            Stranger {
                aboard,
                health: if aboard { 5 } else { 4 },
                mood: if aboard {
                    Mood::Stunned(0.9)
                } else {
                    Mood::Idle(1.0)
                },
                facing: Vec2::Y,
                stride: 0.0,
                goal: None,
                think_in: 0.0,
            },
            Treads::default(),
            Pos {
                tile,
                height: if aboard { FLOOR } else { 0.0 },
            },
            if aboard {
                Layer::Train
            } else {
                Layer::NearSide
            },
            art.sprite(Look::Stranger {
                direction: 2,
                frame: 0,
            }),
        ))
        .id()
}

fn nearest<'a>(places: impl Iterator<Item = &'a Pos>, to: Vec2, within: f32) -> Option<Vec2> {
    places
        .map(|place| place.tile)
        .filter(|place| place.distance(to) < within)
        .min_by(|a, b| a.distance(to).total_cmp(&b.distance(to)))
}

pub fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<Cue>,
    player: Single<(&mut Player, &Pos), Without<Stranger>>,
    flares: Query<&Pos, (With<BurningFlare>, Without<Stranger>)>,
    fires: Query<&Pos, (With<BurningCan>, Without<Stranger>)>,
    mut strangers: Query<(Entity, &mut Stranger, &mut Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    let (mut player, prey) = player.into_inner();
    let docked = matches!(run.journey, Journey::Docked(_));
    for (entity, mut stranger, mut pos) in &mut strangers {
        // While the train brakes or pulls away, the stop is not where its map says.
        if !stranger.aboard && !docked {
            continue;
        }
        if stranger.health <= 0 {
            cues.write(Cue::StrangerFalls);
            commands.entity(entity).despawn();
            let layer = if stranger.aboard {
                Layer::Train
            } else {
                Layer::NearSide
            };
            spray(
                &mut commands,
                &art,
                *pos,
                layer,
                Color::srgb_u8(214, 220, 224),
                40,
            );
            effects.jolt = 3.0;
            if stranger.aboard {
                if let Some(Intruder::Loose { stolen }) = run.intruder {
                    run.coal += stolen;
                }
                run.intruder = None;
                say.write(Say::new(
                    "It comes apart like wet snow. There is coal inside it, still black.",
                ));
            }
            continue;
        }

        let same_side = stranger.aboard == player.aboard;
        let distance = pos.tile.distance(prey.tile);
        let (flare, fire) = if stranger.aboard {
            (None, None)
        } else {
            (
                nearest(flares.iter(), pos.tile, FLARE_FEAR),
                nearest(fires.iter(), pos.tile, FIRE_LURE),
            )
        };

        stranger.think_in -= dt;
        let mut speed = 0.0;
        stranger.mood = match stranger.mood {
            Mood::Stunned(left) if left > 0.0 => Mood::Stunned(left - dt),
            Mood::Stunned(_) if stranger.aboard || distance < SIGHT => Mood::Hunting,
            Mood::Stunned(_) => Mood::Idle(0.0),
            _ if flare.is_some() => {
                let away = pos.tile - flare.unwrap_or(pos.tile);
                pos.tile = ground.slide(
                    pos.tile,
                    away.normalize_or(Vec2::X) * 3.2 * dt,
                    stranger.aboard,
                );
                stranger.facing = away;
                stranger.stride += dt * 8.0;
                Mood::Idle(1.5)
            }
            Mood::Reaching(left) if left > 0.0 => Mood::Reaching(left - dt),
            Mood::Reaching(_) => {
                if same_side && distance < GRAB_REACH + 0.25 {
                    run.warmth -= GRAB_COLD;
                    cues.write(Cue::Grabbed);
                    player.dazed = 0.35;
                    effects.jolt = 5.0;
                    if !player.aboard
                        && let Some(loot) = run.bag.pop()
                    {
                        drop_loot(&mut commands, &art, loot, prey.tile);
                    }
                }
                Mood::Stunned(1.1)
            }
            Mood::Hunting if same_side && distance < GRAB_REACH => Mood::Reaching(REACH_SECONDS),
            Mood::Hunting if same_side && (stranger.aboard || distance < LOSES_SIGHT) => {
                if stranger.think_in <= 0.0 {
                    stranger.think_in = 0.2;
                    stranger.goal = ground.next_step(pos.tile, prey.tile, stranger.aboard);
                }
                speed = if stranger.aboard { 2.3 } else { HUNTING_SPEED };
                Mood::Hunting
            }
            Mood::Hunting => Mood::Idle(1.0),
            Mood::Idle(_) if same_side && distance < SIGHT => Mood::Hunting,
            Mood::Idle(left) if left > 0.0 => Mood::Idle(left - dt),
            Mood::Idle(_) => {
                if stranger.think_in <= 0.0 {
                    stranger.think_in = if fire.is_some() { 0.5 } else { 1.6 };
                    let turn = Vec2::from_angle(run.rng.f32() * std::f32::consts::TAU);
                    let wander = pos.tile + turn * 2.5;
                    stranger.goal = fire
                        .and_then(|fire| ground.next_step(pos.tile, fire, false))
                        .or(Some(wander));
                }
                speed = if fire.is_some() { 1.3 } else { 0.9 };
                Mood::Idle(0.0)
            }
        };

        if speed > 0.0
            && let Some(goal) = stranger.goal
        {
            let way = goal - pos.tile;
            if way.length() > 0.08 {
                let step = way.normalize() * (speed * dt).min(way.length());
                let step = fire.map_or(step, |fire| keep_out(pos.tile, step, fire));
                pos.tile = ground.slide(pos.tile, step, stranger.aboard);
                stranger.facing = way;
                stranger.stride = if step.length() > speed * dt * 0.3 {
                    stranger.stride + speed * dt * 2.2
                } else {
                    0.0
                };
            }
        }
    }
}

/// Bends a step around the light of a fire, or back out of it.
fn keep_out(from: Vec2, step: Vec2, fire: Vec2) -> Vec2 {
    let out = (from - fire).normalize_or(Vec2::X);
    let inwards = step.dot(-out);
    match from.distance(fire) {
        near if near < FIRE_CIRCLE - 0.2 => out * step.length(),
        near if near < FIRE_CIRCLE && inwards > 0.0 => step + out * inwards,
        _ => step,
    }
}

pub fn pose_strangers(
    art: Res<Art>,
    mut strangers: Query<(&Stranger, &mut Sprite, &mut bevy::sprite::Anchor)>,
) {
    for (stranger, mut sprite, mut anchor) in &mut strangers {
        let frame = match stranger.mood {
            Mood::Reaching(_) => 4,
            _ => (stranger.stride as u32 % 4) as u8,
        };
        let direction = direction_index(stranger.facing);
        let color = match stranger.mood {
            Mood::Stunned(_) => Color::srgb(0.75, 0.8, 1.2),
            _ => Color::WHITE,
        };
        art.repaint(
            Look::Stranger { direction, frame },
            color,
            &mut sprite,
            &mut anchor,
        );
    }
}

/// Aboard, a flare is held against whoever is in reach.
pub fn burn_stranger(
    mut commands: Commands,
    art: Res<Art>,
    keys: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<Run>,
    menu: Res<Menu>,
    player: Single<(&Player, &Pos)>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
) {
    let (player, at) = *player;
    if !player.aboard || menu.is_open() || run.flares == 0 || !keys.just_pressed(KeyCode::KeyF) {
        return;
    }
    for (mut stranger, pos) in &mut strangers {
        if stranger.aboard && pos.tile.distance(at.tile) < 2.6 {
            run.flares -= 1;
            stranger.health = 0;
            spray(
                &mut commands,
                &art,
                *pos,
                Layer::Train,
                Color::srgb_u8(255, 120, 90),
                30,
            );
            return;
        }
    }
}
