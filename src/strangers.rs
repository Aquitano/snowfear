use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    blood::{Blood, bleed, leave_stain},
    controls::Controls,
    effects::{Effects, Say, spray},
    gear::{BurningCan, Gear},
    ground::Ground,
    haunt::Intruder,
    iso::{Layer, Pos, by_place},
    menu::Menus,
    player::{BurningFlare, Player, direction_index, drop_loot},
    run::{Journey, Loot, NAMES, Run},
    sound::{By, Cue, CueAt},
    traces::Treads,
};

#[derive(Component, Debug)]
pub struct Stranger {
    pub aboard: bool,
    /// The player whose looks it has taken, until something touches it.
    pub coat: Option<usize>,
    health: i32,
    mood: Mood,
    facing: Vec2,
    stride: f32,
    goal: Option<Vec2>,
    think_in: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Idle(f32),
    Hunting,
    Reaching(f32),
    /// Steps back after a blow of its own. It is on its guard.
    Circling(f32),
    /// Has a player by the shoulders, for so many seconds more.
    Holding(f32, usize),
    Stunned(f32),
}

/// What a hit does to a stranger.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blow {
    Throws,
    Lands,
    /// It was on its guard, and grabs before whoever swung is ready again.
    Glances,
}

const SIGHT: f32 = 6.5;
const LOSES_SIGHT: f32 = 11.0;
const FLARE_FEAR: f32 = 4.2;
/// How far away fresh blood draws it.
const SMELLS_BLOOD: f32 = 7.0;
/// How far a fire can is seen, and how close they come to it.
const FIRE_LURE: f32 = 9.0;
const FIRE_CIRCLE: f32 = 2.4;
/// Nearly as fast as somebody with an empty bag, and faster than anybody with three things in it.
pub const HUNTING_SPEED: f32 = 3.15;
const SPEED_ABOARD: f32 = 2.7;
const TRACKING_SPEED: f32 = 2.2;
const GRAB_REACH: f32 = 1.05;
/// It draws back its arm for this long. A blow in that time throws it off, and no other does.
pub const REACH_SECONDS: f32 = 0.5;
const LUNGE_SPEED: f32 = 1.7;
const CIRCLING_SECONDS: f32 = 0.9;
/// Whoever is still hitting it by then has hit it once too often.
const GETTING_UP_SECONDS: f32 = 0.5;
const GRAB_COLD: f32 = 20.0;
const HEALTH: i32 = 14;
/// Left alone with it, being held costs about as much as being grabbed does without a partner.
const HOLD_SECONDS: f32 = 2.4;
const HOLD_COLD_PER_SECOND: f32 = 11.0;
/// After being let go nobody gets hold of the same player for this long. Without it two strangers
/// could pass someone from one to the other until they fall.
const SLIPS_SECONDS: f32 = 1.6;
pub const BLACK_BLOOD: Color = Color::srgb(0.13, 0.015, 0.03);

impl Stranger {
    pub fn take_hit(&mut self, damage: i32) -> Blow {
        self.coat = None;
        let (weight, blow, mood) = match self.mood {
            Mood::Reaching(_) | Mood::Holding(..) => (3, Blow::Throws, Mood::Stunned(1.4)),
            Mood::Stunned(_) => (1, Blow::Lands, self.mood),
            _ => (1, Blow::Glances, Mood::Reaching(REACH_SECONDS)),
        };
        self.health -= damage * weight;
        self.mood = mood;
        blow
    }

    /// Whether a blow now would throw it off.
    #[cfg(test)]
    pub fn is_open_to_a_blow(&self) -> bool {
        matches!(self.mood, Mood::Reaching(_))
    }

    pub fn is_hunting(&self) -> bool {
        matches!(
            self.mood,
            Mood::Hunting | Mood::Reaching(_) | Mood::Holding(..) | Mood::Circling(_)
        )
    }
}

/// It stands among the players and waits to be counted.
pub fn wear_coat(stranger: &mut Stranger, who: usize) {
    stranger.coat = Some(who);
    stranger.mood = Mood::Stunned(1.8);
}

pub fn new_stranger(aboard: bool) -> Stranger {
    Stranger {
        aboard,
        coat: None,
        health: HEALTH,
        mood: if aboard {
            Mood::Stunned(0.9)
        } else {
            Mood::Idle(1.0)
        },
        facing: Vec2::Y,
        stride: 0.0,
        goal: None,
        think_in: 0.0,
    }
}

pub fn spawn_stranger(
    commands: &mut Commands,
    art: &Art,
    tile: Vec2,
    stranger: Stranger,
) -> Entity {
    let aboard = stranger.aboard;
    commands
        .spawn((
            crate::InRun,
            stranger,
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
    let away = |place: &Pos| place.tile.distance(to);
    places
        .filter(|place| away(place) < within)
        .min_by(|a, b| away(a).total_cmp(&away(b)).then(by_place(a, b)))
        .map(|place| place.tile)
}

pub fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    (mut cues, mut cues_there): (MessageWriter<By>, MessageWriter<CueAt>),
    mut menus: ResMut<Menus>,
    mut players: Query<(&mut Player, &Pos), Without<Stranger>>,
    flares: Query<&Pos, (With<BurningFlare>, Without<Stranger>)>,
    fires: Query<&Pos, (With<BurningCan>, Without<Stranger>)>,
    trail: Query<(&Blood, &Pos), Without<Stranger>>,
    mut strangers: Query<(Entity, &mut Stranger, &mut Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    let together = run.is_together();
    let is_aboard = strangers.iter().any(|(_, stranger, _)| stranger.aboard);
    for (mut player, _) in &mut players {
        player.held = false;
        player.is_threatened = player.aboard && is_aboard;
    }
    let docked = matches!(run.journey, Journey::Docked(_));
    let on_their_feet: Vec<usize> = players
        .iter()
        .filter(|(player, _)| player.is_up())
        .map(|(player, _)| player.who)
        .collect();
    let in_order = strangers.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut stranger, mut pos) in in_order {
        // While the train brakes or pulls away, the stop is not where its map says.
        if !stranger.aboard && !docked {
            continue;
        }
        if stranger.health <= 0 {
            cues_there.write(CueAt {
                cue: Cue::StrangerFalls,
                tile: pos.tile,
            });
            commands.entity(entity).despawn();
            let layer = if stranger.aboard {
                Layer::Train
            } else {
                Layer::NearSide
            };
            spray(&mut commands, &art, *pos, layer, BLACK_BLOOD, 60);
            leave_stain(&mut commands, &art, *pos, layer, BLACK_BLOOD);
            effects.jolt_all(4.0);
            if stranger.aboard {
                if matches!(run.intruder, Some(Intruder::Loose { .. })) {
                    run.drive_out();
                }
                say.write(Say::new("It comes apart. What it ate is still in there."));
            } else {
                for (loot, aside) in [(Loot::Coal, 0.3), (Loot::Scrap, -0.3)] {
                    drop_loot(&mut commands, &art, loot, pos.tile + Vec2::new(aside, 0.1));
                }
            }
            continue;
        }

        // It does not care about those who have fallen already.
        let prey = players
            .iter()
            .filter(|(player, _)| player.aboard == stranger.aboard && player.is_up())
            .map(|(player, at)| (player.who, at.tile, at.tile.distance(pos.tile)))
            .min_by(|(who_a, _, a), (who_b, _, b)| a.total_cmp(b).then(who_a.cmp(who_b)));
        let distance = prey.map_or(f32::INFINITY, |(.., distance)| distance);
        let (flare, fire) = if stranger.aboard {
            (None, None)
        } else {
            (
                nearest(flares.iter(), pos.tile, FLARE_FEAR),
                nearest(fires.iter(), pos.tile, FIRE_LURE),
            )
        };

        // Along the trail towards whoever has left it.
        let scent = trail
            .iter()
            .filter(|(_, at)| (0.5..SMELLS_BLOOD).contains(&at.tile.distance(pos.tile)))
            .max_by(|(a, at_a), (b, at_b)| a.left.total_cmp(&b.left).then(by_place(at_a, at_b)))
            .map(|(_, at)| at.tile);

        stranger.think_in -= dt;
        let mut speed = 0.0;
        stranger.mood = match stranger.mood {
            Mood::Stunned(left) if left > 0.0 => Mood::Stunned(left - dt),
            Mood::Stunned(_) if stranger.aboard || distance < SIGHT => {
                Mood::Circling(GETTING_UP_SECONDS)
            }
            Mood::Stunned(_) => Mood::Idle(0.0),
            Mood::Circling(left) if left > 0.0 => {
                if let Some((_, at, _)) = prey {
                    let away = (pos.tile - at).normalize_or(Vec2::X);
                    let around = (away + away.perp() * 0.8).normalize();
                    pos.tile = ground.slide(pos.tile, around * 1.5 * dt, stranger.aboard);
                    stranger.facing = -away;
                    stranger.stride += dt * 5.0;
                }
                Mood::Circling(left - dt)
            }
            Mood::Circling(_) => Mood::Hunting,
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
            Mood::Reaching(left) if left > 0.0 => {
                if let Some((_, at, _)) = prey.filter(|_| distance > 0.7) {
                    let way = (at - pos.tile).normalize_or_zero();
                    pos.tile = ground.slide(pos.tile, way * LUNGE_SPEED * dt, stranger.aboard);
                    stranger.facing = way;
                }
                Mood::Reaching(left - dt)
            }
            Mood::Reaching(_) => {
                stranger.coat = None;
                let caught = prey.filter(|_| distance < GRAB_REACH + 0.25);
                match caught.and_then(|(who, ..)| find(&mut players, who)) {
                    Some((player, _)) if together && player.slips_for > 0.0 => Mood::Stunned(1.1),
                    Some((mut player, _)) if together => {
                        player.slips_for = SLIPS_SECONDS;
                        cues.write(By(player.who, Cue::Grabbed));
                        effects.jolt(player.who, 5.0);
                        player.rope = None;
                        for helper in on_their_feet.iter().filter(|who| **who != player.who) {
                            menus.0[*helper].look_up();
                            say.write(Say::to(
                                *helper,
                                format!("{} is caught. Strike it.", NAMES[player.who]),
                            ));
                        }
                        Mood::Holding(HOLD_SECONDS, player.who)
                    }
                    Some((mut player, at)) => {
                        run.crew[player.who].warmth -= GRAB_COLD;
                        cues.write(By(player.who, Cue::Grabbed));
                        shake_off(&mut commands, &art, &mut run, &mut player, at);
                        bleed(&mut commands, &art, &mut run, &mut say, player.who, *at);
                        effects.jolt(player.who, 7.0);
                        Mood::Circling(CIRCLING_SECONDS)
                    }
                    // Whoever steps aside in time gets a moment to hit it.
                    None => Mood::Stunned(0.8),
                }
            }
            Mood::Holding(left, who) => match find(&mut players, who) {
                Some((mut player, at)) if player.is_up() && player.aboard == stranger.aboard => {
                    player.held = true;
                    player.slips_for = SLIPS_SECONDS;
                    player.dazed = player.dazed.max(0.1);
                    run.crew[who].warmth -= HOLD_COLD_PER_SECOND * dt;
                    effects.jolt(who, 0.8);
                    if left > 0.0 {
                        Mood::Holding(left - dt, who)
                    } else {
                        shake_off(&mut commands, &art, &mut run, &mut player, at);
                        bleed(&mut commands, &art, &mut run, &mut say, who, *at);
                        Mood::Circling(CIRCLING_SECONDS)
                    }
                }
                _ => Mood::Stunned(1.1),
            },
            Mood::Hunting if distance < GRAB_REACH => Mood::Reaching(REACH_SECONDS),
            Mood::Hunting if prey.is_some() && (stranger.aboard || distance < LOSES_SIGHT) => {
                if stranger.think_in <= 0.0 {
                    stranger.think_in = 0.2;
                    stranger.goal =
                        prey.and_then(|(_, at, _)| ground.next_step(pos.tile, at, stranger.aboard));
                }
                speed = if stranger.aboard {
                    SPEED_ABOARD
                } else {
                    HUNTING_SPEED
                };
                Mood::Hunting
            }
            Mood::Hunting => Mood::Idle(1.0),
            Mood::Idle(_) if distance < SIGHT => Mood::Hunting,
            Mood::Idle(left) if left > 0.0 => Mood::Idle(left - dt),
            Mood::Idle(_) if fire.is_none() && !stranger.aboard && scent.is_some() => {
                if stranger.think_in <= 0.0 {
                    stranger.think_in = 0.3;
                    stranger.goal =
                        scent.and_then(|blood| ground.next_step(pos.tile, blood, false));
                }
                speed = TRACKING_SPEED;
                Mood::Idle(0.0)
            }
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

fn find<'a>(
    players: &'a mut Query<(&mut Player, &Pos), Without<Stranger>>,
    who: usize,
) -> Option<(Mut<'a, Player>, &'a Pos)> {
    players.iter_mut().find(|(player, _)| player.who == who)
}

/// The end of a grab. Outside it costs something from the bag.
fn shake_off(commands: &mut Commands, art: &Art, run: &mut Run, player: &mut Player, at: &Pos) {
    player.dazed = 0.35;
    if !player.aboard
        && let Some(loot) = run.crew[player.who].bag.pop()
    {
        drop_loot(commands, art, loot, at.tile);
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
    run: Res<Run>,
    mut strangers: Query<(&Stranger, &mut Sprite, &mut bevy::sprite::Anchor)>,
) {
    for (stranger, mut sprite, mut anchor) in &mut strangers {
        let frame = match stranger.mood {
            Mood::Reaching(_) | Mood::Holding(..) => 4,
            _ => (stranger.stride as u32 % 4) as u8,
        };
        let direction = direction_index(stranger.facing);
        let color = match stranger.mood {
            Mood::Stunned(_) if stranger.coat.is_none() => Color::srgb(0.7, 0.75, 1.1),
            Mood::Reaching(_) if stranger.coat.is_none() => Color::srgb(1.7, 0.75, 0.6),
            _ => Color::WHITE,
        };
        let look = match stranger.coat {
            Some(who) => Look::Survivor {
                skin: run.skins[who],
                band: Some(who as u8),
                direction,
                frame,
                load: 0,
                bar: run.has_bar,
            },
            None => Look::Stranger { direction, frame },
        };
        art.repaint(look, color, &mut sprite, &mut anchor);
    }
}

/// Aboard, a flare is held against whoever is in reach.
pub fn burn_stranger(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    menu: Res<Menus>,
    players: Query<(&Player, &Pos, &Controls)>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
) {
    for (player, at, controls) in &players {
        let able = player.aboard && player.is_up() && !menu.holds(player.who);
        let person = &mut run.crew[player.who];
        let lights_one = controls.gear[Gear::Flare as usize].just;
        if !able || person.count(Gear::Flare) == 0 || !lights_one {
            continue;
        }
        let in_reach = strangers
            .iter_mut()
            .filter(|(stranger, pos)| {
                stranger.aboard && stranger.health > 0 && pos.tile.distance(at.tile) < 2.6
            })
            .min_by(|(_, a), (_, b)| by_place(a, b));
        if let Some((mut stranger, pos)) = in_reach {
            *person.count_mut(Gear::Flare) -= 1;
            stranger.health = 0;
            spray(
                &mut commands,
                &art,
                *pos,
                Layer::Train,
                Color::srgb_u8(255, 120, 90),
                30,
            );
        }
    }
}
