//! What happens to whoever is killed: it is hit, staggers, falls and bursts open, and is soon gone.

use crate::dice::Dice;
use bevy::{math::ops, prelude::*, sprite::Anchor};

use crate::{
    arms::fragments,
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        figures::{Legs, Pose},
    },
    blood::leave_stain,
    body::Stance,
    effects::{Banner, Effects, KILLED, Particle, Say, Settles, Vanishes, flash, ring},
    ground::{Ground, Side},
    haunt::Intruder,
    iso::{Born, Pos, by_turn},
    lamps::{Shade, Soft},
    learn::Perk,
    loot::{Chance, EarnedBy, drop_loot, say_level},
    player::direction_index,
    rival::OnRival,
    run::{Ending, Journey, Loot, Run, SEATS},
    sound::{Cue, CueAt},
    stops::{AtStop, Stop, boss_kind},
    strangers::{BLACK_BLOOD, Breed, EMBERS, Stranger},
    traces::Treads,
    view::Glow,
};

/// Seconds until a body is gone, and a piece of it. A fight must not fill the floor.
const LIES_FOR: f32 = 7.0;
const PIECES_LIE_FOR: f32 = 4.0;
/// How long somebody who looks like a person takes to fall.
const PERSON_FALLS: f32 = 0.55;
/// What a boss of a land is worth: scrap for the train, and embers for each of them who stands.
pub const BOSS_SCRAP: u32 = 3;
pub const BOSS_EMBERS: u32 = 2;
/// Seconds before anything over the picture says what a boss was worth.
const SEES_IT_FALL: f32 = 2.0;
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
    fought_by: [bool; SEATS],
    since: f32,
    seconds: f32,
    has_spilled: bool,
    has_landed: bool,
}

impl Falling {
    /// Which way the last blow throws it: 1 long at first, and then less.
    pub fn jerks(&self) -> Vec2 {
        self.shove.normalize_or_zero() * (1.0 - self.since / GLOWS).max(0.0)
    }
}

/// Thrown through the air, and how fast it goes up, in pixels a second.
#[derive(Component)]
pub struct Flung(pub f32);

/// Lies there.
#[derive(Component)]
pub struct Body;

fn is_big(breed: Breed) -> bool {
    breed.is_heavy() || breed.is_a_boss() || matches!(breed, Breed::Driver | Breed::Double)
}

/// The blow that kills it. From here on it is no danger any more.
pub fn begin_to_fall(
    commands: &mut Commands,
    art: &Art,
    creatures: &Creatures,
    run: &mut Run,
    (effects, banner): (&mut Effects, &mut Banner),
    cues: &mut MessageWriter<CueAt>,
    (entity, other, shove): (Entity, &Stranger, Vec2),
    at: Pos,
    side: Side,
) {
    let breed = other.breed;
    let is_big = is_big(breed);
    run.tally.kills += 1;
    if other.is_facility_guardian() && run.journey == Journey::Docked(Stop::Station) {
        // The facility's guardian leaves the best gun behind for the whole crew.
        run.for_each(|run| run.finish_recipe(crate::learn::Recipe::Organ));
        run.ending.get_or_insert(Ending::TookTheCore);
    }
    if other.is_boss() {
        // Optional branch bosses pay the crew in shared scrap and give every surviving player a
        // personal ember. The facility guardian keeps its separate ending reward above.
        run.scrap += BOSS_SCRAP;
        banner.hold(SEES_IT_FALL);
        if let Journey::Docked(stop) = run.journey
            && let Some(kind) = boss_kind(stop)
            && !run.bosses_beaten.contains(&kind)
        {
            run.bosses_beaten.push(kind);
        }
        run.for_each(|run| {
            if run.me.fallen.is_none() {
                let can_learn = run.can_learn();
                let levels = (0..BOSS_EMBERS).filter(|_| run.take_ember()).count();
                if levels > 0 {
                    say_level(run, banner, can_learn);
                }
            }
        });
        crate::trophies::honour(run, banner, other);
        if !run.tries.is_used && !run.tries.started_late {
            banner.show("A heart", "It goes home with you, for your weapons.");
        }
    }
    fragments(
        commands,
        art,
        breed,
        at,
        side.layer(),
        if is_big { 24 } else { 14 },
    );
    flash(commands, at, EMBERS, 120.0, 3.6, 0.24);
    effects.jolt(if is_big { 6.0 } else { 4.0 });
    effects.freeze(if is_big { 8 } else { 3 });
    if is_big {
        let sound = if breed.is_mechanical() {
            Cue::FrameRattles
        } else {
            Cue::Roars
        };
        cues.write(sound.at(at.tile));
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
            fought_by: other.fought_by,
            since: 0.0,
            seconds,
            has_spilled: false,
            has_landed: false,
        });
    // In the middle of a jump.
    if at.height > side.floor() && (other.is_boss() || other.is_facility_guardian()) {
        commands.entity(entity).insert(Flung(0.0));
    }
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
    mut falling: Query<(Entity, &mut Falling, &mut Pos, &Born, Option<&mut Flung>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let in_order = falling.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
    for (entity, mut body, mut pos, _, flung) in in_order {
        body.since += dt;
        let is_aboard = body.side == Side::Train;
        let mut is_in_the_air = false;
        if let Some(mut flung) = flung {
            flung.0 -= GRAVITY * dt;
            pos.height = (pos.height + flung.0 * dt).max(body.side.floor());
            is_in_the_air = pos.height > body.side.floor();
        }
        if !body.has_landed {
            pos.tile = ground.slide(pos.tile, body.shove * dt, is_aboard);
            body.shove *= ops::exp(if is_in_the_air { -3.0 } else { -5.0 } * dt);
        } else {
            body.shove = Vec2::ZERO;
        }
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
                (body.killed_by, body.fought_by),
            );
        }
        if !body.has_landed && !is_in_the_air && body.since >= lands_at {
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
    (by, fought_by): (Option<usize>, [bool; SEATS]),
) {
    fragments(commands, art, breed, at, side.layer(), 12);
    // More people kill more, but the train burns no more. So of three or four bodies only two have
    // something on them.
    let players = run.players();
    let is_empty = players > 2 && chance.0.index(players) >= 2;
    // Nobody lives on those who come for them.
    let times = match is_poor || is_empty {
        true => 0,
        false if run.count_for(by, Perk::Butcher) > 0 => 2,
        false => 1,
    };
    // The last blow gets the first ember, but not those of the ones who did the rest.
    let helped = (0..SEATS).filter(|who| fought_by[*who] && Some(*who) != by);
    let mut earners = by
        .into_iter()
        .chain(helped)
        .collect::<Vec<_>>()
        .into_iter()
        .cycle();
    for loot in worth(breed, times, &mut chance.0) {
        let mut drop = drop_loot(commands, art, chance, loot, at.tile, Some(side));
        if loot == Loot::Ember
            && let Some(who) = earners.next()
        {
            drop.insert(EarnedBy(who));
        }
    }
    run.for_each(|run| {
        if run.has(Perk::Blood) && by.is_none_or(|who| who == run.turn()) {
            run.warm(6.0);
        }
    });
}

fn fragment(breed: Breed, piece: u8) -> Look {
    if breed.is_mechanical() {
        Look::Shrapnel(piece % 3)
    } else {
        Look::Creature {
            who: Creature::Remains,
            frame: piece % PIECES,
            // As it is and mirrored.
            direction: piece / PIECES % 2 * 2,
        }
    }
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
    let metal = breed.is_mechanical();
    fragments(
        commands,
        art,
        breed,
        at,
        layer,
        if is_big { 44 } else { 24 },
    );
    let oil = Color::srgb(0.06, 0.08, 0.11);
    leave_stain(
        commands,
        art,
        at,
        side,
        if metal { oil } else { BLACK_BLOOD },
    );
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
    let sound = if metal {
        Cue::HitsIron
    } else {
        Cue::StrangerFalls
    };
    cues.write(sound.at(at.tile));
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
                left: PIECES_LIE_FOR,
            },
            Vanishes::after(PIECES_LIE_FOR),
            Settles(side.floor()),
            Pos {
                height: at.height + 6.0,
                ..at
            },
            layer,
            art.sprite(fragment(breed, piece)),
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
            Breed::Walker => vec![*rng.draw(&[Loot::Coal, Loot::Scrap]).unwrap_or(&Loot::Coal)],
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
            Breed::Stoker => vec![Loot::Coal, Loot::Coal, Loot::Scrap],
            Breed::Drifter => vec![Loot::Rounds, Loot::Scrap],
            Breed::Listener | Breed::Subject => vec![Loot::Scrap],
            Breed::Burrower | Breed::Stalker => vec![Loot::Coal],
            // `begin_to_fall` pays for them.
            _ => Vec::new(),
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
        let is_down = body.has_landed && body.since >= body.seconds;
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
            (None, None) if body.breed == Breed::Custodian => {
                Look::Custodian(crate::art::custodian::Frame::Wreck, 2, direction)
            }
            (None, None) if let Some(machine) = body.breed.machine() => {
                machine.look(direction, Act::Dead, 0.)
            }
            (None, None) => continue,
        };
        art.repaint(look, color, &mut sprite, &mut anchor);
        if is_down {
            commands
                .entity(entity)
                .remove::<(Falling, Stance)>()
                .insert((Body, Vanishes::after(LIES_FOR)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mechanical_enemies_leave_scrap() {
        for breed in [
            Breed::Skimmer,
            Breed::Ballista,
            Breed::Mender,
            Breed::Custodian,
        ] {
            for i in 0..9 {
                let piece = fragment(breed, i);
                assert!(
                    matches!(piece, Look::Shrapnel(0..=2)),
                    "{breed:?} {piece:?}"
                );
            }
        }
        assert!(matches!(
            fragment(Breed::Walker, 1),
            Look::Creature {
                who: Creature::Remains,
                ..
            }
        ));
    }
}
