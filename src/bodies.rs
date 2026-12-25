//! What happens to whoever is killed: it is hit, staggers, falls and bursts open, and stays there.

use bevy::{math::ops, prelude::*, sprite::Anchor};

use crate::{
    arms::bleed_out,
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        figures::{Legs, Pose},
        raster,
    },
    blood::leave_stain,
    body::Stance,
    effects::{Effects, KILLED, Particle, Say, Settles, flash, ring},
    ground::{Ground, Side},
    haunt::Intruder,
    iso::{Pos, by_place},
    journey::Motion,
    lamps::{Shade, Soft},
    learn::Perk,
    loot::{Chance, drop_loot},
    player::{Player, direction_index},
    rival::OnRival,
    run::{Ending, Loot, Run},
    sound::{Cue, CueAt},
    stops::AtStop,
    strangers::{BLACK_BLOOD, Breed, EMBERS, Stranger},
    traces::Treads,
    view::Glow,
};

/// More than this many are never left lying around.
const MOST_BODIES: usize = 12;
/// How long somebody who looks like a person takes to fall.
const PERSON_FALLS: f32 = 0.55;
/// For how long one sees that the last blow was the last.
const GLOWS: f32 = 0.16;
/// The share of the time after which it lies on the floor.
const LANDS_AT: f32 = 2.0 / 3.0;
/// Whoever has killed something heavy does not wait until it is down for what it was worth.
const SPILLS_AFTER: f32 = 0.2;
/// Of the pieces that fly off, in pixels a second each second.
const GRAVITY: f32 = 330.0;
/// Different pieces that fly off.
const PIECES: u8 = 3;
const SNOWED_IN: f32 = 60.0;
/// Steps in which the snow covers a body.
const COVERS: u8 = 5;

/// On its way to the floor.
#[derive(Component)]
pub struct Falling {
    breed: Breed,
    facing: Vec2,
    side: Side,
    shove: Vec2,
    /// Came aboard with nothing in its pockets.
    is_poor: bool,
    killed_by: Option<usize>,
    since: f32,
    seconds: f32,
    has_spilled: bool,
    has_landed: bool,
}

/// Lies there.
#[derive(Component)]
pub struct Body {
    side: Side,
    lies_for: f32,
    covered: u8,
    /// Its picture without any snow on it.
    bare: Handle<Image>,
}

fn is_big(breed: Breed) -> bool {
    matches!(breed, Breed::Brute | Breed::Driver | Breed::Double)
}

/// The blow that kills it. From here on it is no danger any more.
pub fn begin_to_fall(
    commands: &mut Commands,
    art: &Art,
    creatures: &Creatures,
    run: &mut Run,
    effects: &mut Effects,
    cues: &mut MessageWriter<CueAt>,
    (entity, other, shove): (Entity, &Stranger, Vec2),
    at: Pos,
    side: Side,
) {
    let breed = other.breed;
    let is_big = is_big(breed);
    run.tally.kills += 1;
    if breed == Breed::Driver {
        run.ending.get_or_insert(Ending::TookTheSeat);
    }
    bleed_out(
        commands,
        art,
        at,
        side.layer(),
        if is_big { 24 } else { 14 },
    );
    flash(commands, at, EMBERS, 120.0, 3.6, 0.24);
    effects.jolt(if is_big { 6.0 } else { 4.0 });
    effects.freeze(if is_big { 8 } else { 3 });
    if is_big {
        cues.write(CueAt {
            cue: Cue::Roars,
            tile: at.tile,
        });
    }
    let seconds = match breed.creature() {
        Some(who) => creatures.seconds(who, Act::Die),
        None => PERSON_FALLS,
    };
    commands
        .entity(entity)
        .remove::<(Stranger, Treads, Soft, Glow)>()
        .insert(Falling {
            breed,
            facing: other.facing,
            side,
            shove,
            is_poor: other.is_a_visitor(),
            killed_by: other.struck_by,
            since: 0.0,
            seconds,
            has_spilled: false,
            has_landed: false,
        });
}

pub fn fall(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut falling: Query<(Entity, &mut Falling, &mut Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    let in_order = falling.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut body, mut pos) in in_order {
        body.since += dt;
        let is_aboard = body.side == Side::Train;
        pos.tile = ground.slide(pos.tile, body.shove * dt, is_aboard);
        body.shove *= ops::exp(-5.0 * dt);
        let lands_at = body.seconds * LANDS_AT;
        if !body.has_spilled && body.since >= lands_at.min(SPILLS_AFTER) {
            body.has_spilled = true;
            spill(
                &mut commands,
                &art,
                &mut run,
                &mut chance,
                (body.breed, *pos, body.side),
                body.is_poor,
                body.killed_by,
            );
        }
        if !body.has_landed && body.since >= lands_at {
            body.has_landed = true;
            // Somebody who lies there throws no shadow.
            commands.entity(entity).remove::<Shade>();
            burst(
                &mut commands,
                &art,
                &ground,
                &mut run,
                &mut chance,
                &mut effects,
                &mut say,
                &mut cues,
                (body.breed, *pos, body.side),
            );
        }
    }
}

/// Everything it was worth jumps out.
fn spill(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    chance: &mut Chance,
    (breed, at, side): (Breed, Pos, Side),
    is_poor: bool,
    by: Option<usize>,
) {
    bleed_out(commands, art, at, side.layer(), 12);
    // Nobody lives on those who come for them.
    let times = match is_poor {
        true => 0,
        false if run.count_for(by, Perk::Butcher) > 0 => 2,
        false => 1,
    };
    for loot in worth(breed, times, &mut chance.0) {
        drop_loot(commands, art, chance, loot, at.tile, Some(side));
    }
    run.for_each(|run| {
        if run.has(Perk::Blood) && by.is_none_or(|who| who == run.turn()) {
            run.warm(6.0);
        }
    });
}

/// It hits the floor.
fn burst(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    run: &mut Run,
    chance: &mut Chance,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<CueAt>,
    (breed, at, side): (Breed, Pos, Side),
) {
    let layer = side.layer();
    let is_big = is_big(breed);
    bleed_out(commands, art, at, layer, if is_big { 44 } else { 24 });
    leave_stain(commands, art, at, side, BLACK_BLOOD);
    let dust = match side {
        Side::Snow => Color::srgb(0.86, 0.92, 0.97),
        Side::Train | Side::Deck => Color::srgb(0.4, 0.36, 0.33),
    };
    ring(
        commands,
        art,
        at,
        layer,
        dust,
        if is_big { 1.9 } else { 1.1 },
    );
    flash(commands, at, EMBERS, 110.0, 1.3, 0.1);
    effects.jolt(if is_big { 9.0 } else { 4.0 });
    effects.freeze(if is_big { 4 } else { 2 });
    cues.write(CueAt {
        cue: Cue::StrangerFalls,
        tile: at.tile,
    });
    for piece in 0..if is_big { 9 } else { 4 } {
        let way = Vec2::from_angle(chance.0.f32() * std::f32::consts::TAU);
        let rise = 70.0 + 80.0 * chance.0.f32();
        let flies_for = 2.0 * rise / GRAVITY;
        let throw = way * (1.0 + 2.0 * chance.0.f32()) * flies_for;
        // None of them goes through a wall or stays in the air beside a car.
        let lands_at = ground.slide(at.tile, throw, side == Side::Train);
        let mut gib = commands.spawn((
            crate::InRun,
            Particle {
                drift: (lands_at - at.tile) / flies_for,
                rise,
                gravity: GRAVITY,
                left: 24.0,
            },
            Settles(side.floor()),
            Pos {
                height: at.height + 6.0,
                ..at
            },
            layer,
            art.sprite(Look::Creature {
                who: Creature::Remains,
                frame: piece % PIECES,
                // As it is and mirrored.
                direction: piece / PIECES % 2 * 2,
            }),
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
    if side == Side::Train && matches!(run.intruder, Some(Intruder::Loose { .. })) {
        run.drive_out();
        say.write(Say::new("It comes apart. What it ate is still in there."));
    }
}

fn worth(breed: Breed, times: u32, rng: &mut fastrand::Rng) -> Vec<Loot> {
    let mut drops = vec![Loot::Ember; breed.embers() as usize];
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
    drops
}

/// Draws it on its way down. Once it lies there, its picture keeps the direction.
pub fn pose_falling(
    mut commands: Commands,
    art: Res<Art>,
    creatures: Res<Creatures>,
    mut falling: Query<(
        Entity,
        &Falling,
        Option<&mut Stance>,
        &mut Sprite,
        &mut Anchor,
    )>,
) {
    for (entity, body, stance, mut sprite, mut anchor) in &mut falling {
        let is_down = body.since >= body.seconds;
        let color = match body.since < GLOWS {
            true => KILLED,
            false => Color::WHITE,
        };
        let direction = direction_index(body.facing);
        let look = match (body.breed.creature(), stance) {
            (Some(who), _) => {
                let act = if is_down { Act::Dead } else { Act::Die };
                Look::Creature {
                    who,
                    frame: creatures.frame(who, act, body.since, 0.0),
                    direction,
                }
            }
            (None, Some(mut stance)) => {
                stance.set_if_neq(Stance {
                    way: direction,
                    facing: direction,
                    legs: Legs::Stand,
                    pose: Pose::Hurt,
                    tool: None,
                    color,
                    is_dead: body.has_landed,
                    ..*stance
                });
                stance.look()
            }
            (None, None) => continue,
        };
        art.repaint(look, color, &mut sprite, &mut anchor);
        if is_down {
            commands
                .entity(entity)
                .remove::<(Falling, Stance)>()
                .insert(Body {
                    side: body.side,
                    lies_for: 0.0,
                    covered: 0,
                    bare: sprite.image.clone(),
                });
        }
    }
}

/// Outside the snow covers them. Those in the train are gone once nobody is aboard.
pub fn lie(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<Run>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut images: Option<ResMut<Assets<Image>>>,
    players: Query<&Player>,
    mut bodies: Query<(Entity, &mut Body, &Pos, &mut Sprite)>,
) {
    let is_out = run.is_docked() && players.iter().all(|player| !player.aboard);
    let speed = if motion.storm > 0.5 { 4.0 } else { 1.0 };
    let mut ages: Vec<_> = bodies
        .iter()
        .map(|(entity, body, ..)| (entity, body.lies_for))
        .collect();
    ages.sort_by(|(_, a), (_, b)| a.total_cmp(b));
    for (oldest, _) in ages.drain(MOST_BODIES.min(ages.len())..) {
        commands.entity(oldest).despawn();
    }
    for (entity, mut body, pos, mut sprite) in &mut bodies {
        body.lies_for += time.delta_secs() * speed;
        let is_covered = match body.side {
            Side::Train if is_out => {
                commands.entity(entity).try_despawn();
                continue;
            }
            Side::Train => true,
            Side::Snow => ground.indoors.contains(&pos.tile.floor().as_ivec2()),
            Side::Deck => false,
        };
        let share = (body.lies_for / SNOWED_IN).min(1.0);
        let wanted = (share * f32::from(COVERS)) as u8;
        if is_covered || wanted <= body.covered {
            continue;
        }
        body.covered = wanted;
        let share = f32::from(wanted) / f32::from(COVERS);
        if let Some(images) = &mut images
            && let Some(bare) = images.get(&body.bare)
        {
            let snowed = raster::snowed(bare, share);
            sprite.image = images.add(snowed);
        }
    }
}
