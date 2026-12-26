//! What there is to get outside, how it breaks out of the ground, and how it gets into the bag.
//! Everything out there is opened the same way: hit it until it gives.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Effects, Say, chunks, ring, spray},
    feed::{Flying, Lands, throw},
    ground::{Ground, Side},
    interact::{Action, Target},
    iso::{Nudge, Pos, by_place},
    learn::Perk,
    menu::Menu,
    party::Party,
    player::Player,
    rival::OnRival,
    run::{Loot, Run, SEATS},
    sound::{By, Cue, HIGHEST, Stuff, by, note},
    stops::AtStop,
    view::Glow,
};

/// Dice for things that only have to look random.
#[derive(Resource)]
pub struct Chance(pub fastrand::Rng);

impl Default for Chance {
    fn default() -> Self {
        Self(fastrand::Rng::with_seed(9))
    }
}

/// Gives something when it is hit.
#[derive(Component, Clone, Debug)]
pub struct Rich {
    pub kind: RichKind,
    /// Blows it still takes.
    pub left: f32,
    /// Blows it has taken.
    pub taken: f32,
    /// What jumps out along the way, and at the end.
    pub yields: Vec<Loot>,
    /// The tile it keeps blocked, or the middle tile of a truck.
    pub cell: Option<IVec2>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RichKind {
    Coal,
    Scrap,
    Wood,
    Tree,
    Crate,
    Locker,
    Wreck,
    Door,
    Chest,
    /// Holds what only one stop has.
    Prize,
}

impl RichKind {
    fn color(self) -> Color {
        match self {
            RichKind::Coal => Color::srgb(0.08, 0.09, 0.11),
            RichKind::Scrap | RichKind::Wreck => Color::srgb(0.75, 0.5, 0.3),
            RichKind::Wood | RichKind::Tree | RichKind::Crate => Color::srgb_u8(156, 106, 67),
            RichKind::Locker | RichKind::Door | RichKind::Chest | RichKind::Prize => {
                Color::srgb(0.5, 0.58, 0.66)
            }
        }
    }

    /// What somebody does who breaks it open.
    pub fn verb(self) -> &'static str {
        match self {
            RichKind::Coal => "Dig for coal",
            RichKind::Scrap => "Pull out scrap",
            RichKind::Wood => "Break up the wood",
            RichKind::Tree => "Chop the tree",
            RichKind::Crate => "Smash the crate",
            RichKind::Locker => "Search the locker",
            RichKind::Wreck => "Take the truck apart",
            RichKind::Door => "Break the door down",
            RichKind::Chest => "Open the chest",
            RichKind::Prize => "Break it open",
        }
    }

    fn cue(self) -> Cue {
        match self {
            RichKind::Coal => Cue::HitsCoal,
            RichKind::Wood | RichKind::Tree | RichKind::Crate => Cue::HitsWood,
            _ => Cue::HitsIron,
        }
    }

    /// What stays behind.
    fn leaves(self) -> Option<Look> {
        match self {
            RichKind::Coal | RichKind::Scrap | RichKind::Wood => Some(Look::Leavings),
            RichKind::Tree => Some(Look::Stump),
            RichKind::Chest => Some(Look::Chest { open: true }),
            RichKind::Crate
            | RichKind::Locker
            | RichKind::Door
            | RichKind::Wreck
            | RichKind::Prize => None,
        }
    }
}

/// Sinks and leans over with every blow, until it gives.
pub fn batter(mut things: Query<(&Rich, &mut Transform), Changed<Rich>>) {
    for (thing, mut transform) in &mut things {
        if thing.taken == 0.0 {
            continue;
        }
        let share = thing.left / (thing.left + thing.taken);
        let (sinks, leans) = match thing.kind {
            RichKind::Tree => (0.06, 0.24),
            RichKind::Locker | RichKind::Door | RichKind::Chest | RichKind::Prize => (0.12, 0.05),
            _ => (0.5, 0.04),
        };
        let side = if (thing.taken as u32).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        transform.scale = Vec3::new(1.0 + 0.12 * sinks, 1.0 - sinks * (1.0 - share), 1.0);
        transform.rotation = Quat::from_rotation_z(leans * (1.0 - share) * side);
    }
}

/// Still trembles from a blow.
#[derive(Component)]
pub struct Trembles(pub f32);

/// Lies around or is on its way down.
#[derive(Component)]
pub struct Drop {
    pub loot: Loot,
    push: Vec2,
    rise: f32,
    floor: f32,
    /// Seconds until it can be taken.
    rests: f32,
    /// Flies to the player.
    comes: bool,
    shine: f32,
}

pub fn loot_look(loot: Loot) -> Look {
    match loot {
        Loot::Coal => Look::Lump,
        Loot::Scrap => Look::Cog,
        Loot::Wood => Look::Board,
        Loot::Ember => Look::Ember,
        Loot::Rounds => Look::RoundsBox,
        Loot::Flare => Look::FlareStick,
        Loot::Drawing(_) => Look::Drawing,
        Loot::Made(recipe) => recipe.look(),
        Loot::Find(kind) => kind.make().look,
    }
}

/// Lets something jump out of a place. `ground` says on which side of the wall it lies, without one it
/// is in the train.
pub fn drop_loot(
    commands: &mut Commands,
    art: &Art,
    chance: &mut Chance,
    loot: Loot,
    tile: Vec2,
    side: Option<Side>,
) {
    let side = side.unwrap_or(Side::Train);
    let rng = &mut chance.0;
    let push = Vec2::from_angle(rng.f32() * std::f32::consts::TAU) * (0.8 + 1.7 * rng.f32());
    let floor = side.floor();
    let mut drop = commands.spawn((
        crate::InRun,
        Drop {
            loot,
            push,
            rise: 70.0 + 50.0 * rng.f32(),
            floor,
            // Not all at once, so that each one is heard when it arrives.
            rests: 0.3 + 0.45 * rng.f32(),
            comes: false,
            shine: rng.f32() * 6.0,
        },
        Pos {
            tile,
            height: floor + 8.0,
        },
        side.layer(),
        Nudge(0.2),
        art.sprite(loot_look(loot)),
    ));
    match side {
        Side::Snow => drop.insert(AtStop),
        Side::Deck => drop.insert(OnRival),
        Side::Train => &mut drop,
    };
    let glow = match loot {
        Loot::Ember => Some((Vec3::new(1.0, 0.45, 0.15), 44.0, 0.55)),
        Loot::Drawing(_) | Loot::Find(_) => Some((Vec3::new(0.5, 0.8, 1.0), 54.0, 0.6)),
        Loot::Made(_) => Some((Vec3::new(1.0, 0.78, 0.3), 80.0, 1.0)),
        _ => None,
    };
    if let Some((color, radius, power)) = glow {
        drop.insert((
            crate::lamps::Soft,
            Glow {
                color,
                radius,
                power,
                flicker: 0.2,
                lift: 6.0,
                in_train: false,
                halo: None,
            },
        ));
    }
}

/// Puts something on the snow of a stop, where it waits for whoever comes by.
pub fn lay_down(commands: &mut Commands, art: &Art, loot: Loot, tile: Vec2) {
    commands.spawn((
        crate::InRun,
        AtStop,
        Drop {
            loot,
            push: Vec2::ZERO,
            rise: 0.0,
            floor: 0.0,
            rests: 0.0,
            comes: false,
            shine: 0.0,
        },
        Pos { tile, height: 0.0 },
        Side::Snow.layer(),
        Nudge(0.2),
        art.sprite(loot_look(loot)),
    ));
}

/// A blow against everything rich in reach. Says whether it hit something.
pub fn strike(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    ground: &mut Ground,
    chance: &mut Chance,
    effects: &mut Effects,
    cues: &mut MessageWriter<By>,
    rich: &mut Query<(Entity, &mut Rich, &Pos)>,
    side: Side,
    from: Vec2,
    hits: impl Fn(Vec2) -> bool,
) -> bool {
    let mut has_hit = false;
    let reached: Vec<Entity> = rich
        .iter()
        .filter(|(.., at)| hits(at.tile) && !ground.is_walled_off(from, at.tile))
        .map(|(entity, ..)| entity)
        .collect();
    let blow = 1.0 + 0.5 * run.count(Perk::Hands) as f32;
    let in_order = rich.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut thing, at) in in_order.filter(|(it, ..)| reached.contains(it)) {
        has_hit = true;
        let whole = thing.left.max(1.0);
        thing.left -= blow;
        thing.taken += blow;
        let layer = side.layer();
        let is_open = thing.left <= 0.0;
        if matches!(thing.kind, RichKind::Wreck | RichKind::Door) {
            run.visitors.noise += 1;
        }
        cues.write(By(thing.kind.cue(), 1.0 + 0.12 * (3.0 - whole).max(0.0)));
        spray(
            commands,
            art,
            *at,
            layer,
            thing.kind.color(),
            if is_open { 22 } else { 8 },
        );
        let pieces = if is_open { 14 } else { 4 };
        chunks(commands, art, *at, layer, thing.kind.color(), pieces);
        effects.jolt(if is_open { 3.5 } else { 1.5 });
        let falls = if is_open {
            thing.yields.len()
        } else {
            // One piece for a blow, and the rest at the end.
            usize::from(
                thing.yields.len() > 1 && !matches!(thing.kind, RichKind::Locker | RichKind::Prize),
            )
        };
        for loot in thing.yields.drain(..falls) {
            drop_loot(commands, art, chance, loot, at.tile, Some(side));
        }
        if !is_open {
            effects.freeze(2);
            commands.entity(entity).insert(Trembles(0.22));
            continue;
        }
        effects.freeze(5);
        let dust = match side {
            Side::Snow => Color::srgb(0.8, 0.86, 0.92),
            _ => Color::srgb(0.5, 0.46, 0.42),
        };
        ring(commands, art, *at, layer, dust, 1.3);
        cues.write(by(Cue::Breaks));
        if let Some(cell) = thing.cell {
            ground.unblock(cell);
            if thing.kind == RichKind::Wreck {
                ground.unblock(cell - IVec2::Y);
                ground.unblock(cell + IVec2::Y);
            }
            if side == Side::Train {
                run.crates.retain(|other| *other != cell);
            }
        }
        if thing.kind == RichKind::Chest {
            ring(commands, art, *at, layer, Color::srgb(0.6, 0.85, 1.0), 1.6);
        }
        match thing.kind.leaves() {
            Some(look) => {
                commands
                    .entity(entity)
                    .remove::<(Rich, Trembles, crate::stops::Hides)>()
                    .insert((art.sprite(look), Transform::default()));
            }
            None => commands.entity(entity).despawn(),
        }
    }
    has_hit
}

pub fn tremble(
    mut commands: Commands,
    time: Res<Time>,
    mut things: Query<(Entity, &mut Trembles, &mut Transform)>,
) {
    for (entity, mut trembles, mut transform) in &mut things {
        trembles.0 -= time.delta_secs();
        if trembles.0 <= 0.0 {
            commands.entity(entity).remove::<Trembles>();
            continue;
        }
        let swing = (trembles.0 * 75.0).sin() * trembles.0 * 14.0;
        transform.translation.x += swing.round();
    }
}

const GRAVITY: f32 = 380.0;
const PULLS_FROM: f32 = 2.4;
const TAKES_AT: f32 = 0.5;

/// Things fall, bounce, and come to whoever is close.
pub fn gather(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut banner: ResMut<Banner>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    party: Res<Party>,
    players: Query<(&Player, &Pos), Without<Drop>>,
    mut drops: Query<(Entity, &mut Drop, &mut Pos)>,
    mut streaks: Local<[(u32, f32); SEATS]>,
    mut was_full: Local<[bool; SEATS]>,
) {
    let dt = time.delta_secs().min(0.05);
    let turn = run.turn();
    run.for_each(|run| {
        let is_full = run.is_bag_full();
        let was_full = std::mem::replace(&mut was_full[run.turn()], is_full);
        if is_full && !was_full && run.turn() == party.me {
            say.write(Say::new("Your bag is full and slows you down."));
        }
    });
    for streak in &mut *streaks {
        streak.1 -= dt;
        if streak.1 <= 0.0 {
            streak.0 = 0;
        }
    }
    // Whoever lies there gets nothing.
    let mut people: Vec<(&Player, &Pos)> = players.iter().collect();
    people.sort_by_key(|(player, _)| player.who);
    people.retain(|(player, _)| {
        run.turn_to(player.who);
        run.me.fallen.is_none()
    });
    let in_order = drops.iter_mut().sort_by::<&Pos>(|a, b| by_place(a, b));
    for (entity, mut drop, mut pos) in in_order {
        // It comes to the one who is closer.
        let away = |at: &Pos| at.tile.distance(pos.tile);
        let nearest = people
            .iter()
            .min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)));
        let Some(&(player, at)) = nearest else {
            break;
        };
        run.turn_to(player.who);
        let streak = &mut streaks[player.who];
        let side = ground.side(player.aboard);
        let room = run.bag_size().saturating_sub(run.me.bag.len());
        drop.rests = (drop.rests - dt).max(0.0);
        drop.shine += dt;
        let is_here = (drop.floor > 0.0 || side == Side::Snow)
            && (side == Side::Snow || (pos.tile.x < crate::train::TRAIN_WIDTH) == player.aboard);
        let goes_in = drop.loot.goes_in_the_bag() && !player.aboard;
        let reach = PULLS_FROM
            + if run.has(Perk::Magnet) { 2.6 } else { 0.0 }
            + if goes_in { 0.0 } else { 0.9 };
        let away = at.tile - pos.tile;
        let wants = is_here
            && drop.rests == 0.0
            && away.length() < reach
            && (!goes_in || room > 0)
            && (side != Side::Snow || !ground.is_walled_off(at.tile, pos.tile));
        if wants || drop.comes && is_here && (!goes_in || room > 0) {
            drop.comes = true;
            let step = away.normalize_or_zero() * (5.0 + 9.0 / away.length().max(0.4)) * dt;
            // In a curve, to the side to which it has jumped.
            let side = away.perp_dot(drop.push).signum();
            let bend = away.normalize_or_zero().perp() * side * 2.4 * away.length().min(1.6);
            pos.tile += step.clamp_length_max(away.length()) + bend * dt;
            let hand = at.height + 14.0;
            pos.height += (hand - pos.height) * (10.0 * dt).min(1.0);
            if away.length() > TAKES_AT {
                continue;
            }
            commands.entity(entity).despawn();
            streak.0 += 1;
            streak.1 = 1.2;
            let pitch = match drop.loot {
                Loot::Coal | Loot::Wood | Loot::Scrap => note(streak.0.min(HIGHEST), HIGHEST),
                _ => 0.9 + 0.07 * streak.0.min(14) as f32,
            };
            take(
                &mut run,
                &mut banner,
                &mut effects,
                &mut cues,
                drop.loot,
                player.aboard,
                pitch,
            );
            continue;
        }
        drop.comes = false;
        if pos.height <= drop.floor && drop.rise <= 0.0 {
            // A little life in what is worth most.
            if drop.loot == Loot::Ember {
                pos.height = drop.floor + (drop.shine * 5.0).sin().max(0.0) * 2.0;
            }
            continue;
        }
        drop.rise -= GRAVITY * dt;
        pos.height += drop.rise * dt;
        pos.tile = match side {
            Side::Snow => ground.slide(pos.tile, drop.push * dt, false),
            _ => pos.tile + drop.push * dt * 0.5,
        };
        if pos.height <= drop.floor {
            pos.height = drop.floor;
            drop.rise = if drop.rise < -60.0 {
                -drop.rise * 0.35
            } else {
                0.0
            };
            drop.push *= 0.5;
        }
    }
    run.turn_to(turn);
}

fn take(
    run: &mut Run,
    banner: &mut Banner,
    effects: &mut Effects,
    cues: &mut MessageWriter<By>,
    loot: Loot,
    aboard: bool,
    pitch: f32,
) {
    match loot {
        Loot::Coal | Loot::Wood | Loot::Scrap if !aboard => {
            run.me.bag.push(loot);
            cues.write(By(Cue::Bagged(Stuff::of(loot)), pitch));
        }
        Loot::Coal | Loot::Wood | Loot::Scrap => {
            if let Some(stock) = run.stock(loot) {
                *stock += 1;
            }
            cues.write(By(Cue::Bagged(Stuff::of(loot)), pitch));
        }
        Loot::Ember => {
            cues.write(By(Cue::EmberTaken, pitch));
            if run.take_ember() {
                cues.write(by(Cue::LevelUp));
                effects.jolt(3.0);
                banner.show(format!("Level {}", run.level), "You have learnt something.");
            }
        }
        Loot::Rounds => {
            run.rounds += 8;
            if let Some(all) = run.all_of_you().filter(|_| !run.knows_the_box) {
                run.knows_the_box = true;
                banner.show(
                    "One box of rounds",
                    format!("It is for {all}. Every reload takes out of it."),
                );
            }
            cues.write(By(Cue::Taken, 0.8));
        }
        Loot::Flare => {
            if run.me.flares == 0 {
                banner.show("Flare", "F throws it. Nothing comes near its light.");
            }
            run.take_flares(1);
            cues.write(By(Cue::Taken, 1.4));
        }
        Loot::Find(kind) => {
            run.unpacked.push(kind);
            cues.write(by(Cue::Found));
            banner.show(
                kind.make().title,
                "Press Q in the train. It is on top, under Found.",
            );
        }
        Loot::Made(recipe) => {
            run.finish_recipe(recipe);
            cues.write(by(Cue::Found));
            cues.write(by(Cue::Boom));
            effects.jolt(6.0);
            effects.freeze(4);
            banner.show(recipe.name(), recipe.about());
        }
        Loot::Drawing(recipe) => {
            run.know(recipe);
            cues.write(by(Cue::Found));
            let bench = recipe.bench().make().title.to_lowercase();
            banner.show(
                recipe.name(),
                format!("A drawing. It is made at the {bench}."),
            );
        }
    }
}

/// Holding the key on the crate at the door empties the bag into the stores, one piece after
/// another.
pub fn unload(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    player: Single<(&mut Player, &Pos, &Target)>,
    // Seconds until the next piece, and how many there have been.
    mut next: Local<(f32, u32)>,
) {
    const EVERY: f32 = 0.12;
    next.0 = (next.0 - time.delta_secs()).max(0.0);
    let (mut player, pos, target) = player.into_inner();
    let is_at_it = target.action == Some(Action::Stores)
        && controls.of(Button::Use).held
        && player.dazed == 0.0
        && !menu.is_open();
    if !is_at_it {
        next.1 = 0;
        return;
    }
    player.busy = true;
    player.reach = 0.2;
    if next.0 > 0.0 || run.me.bag.is_empty() {
        return;
    }
    // Coal first and scrap last, from the dullest to the brightest sound.
    run.me.bag.sort();
    let loot = run.me.bag.remove(0);
    *next = (EVERY, next.1 + 1);
    // One hand after the other, out of the bag at the hip.
    let hand = if next.1.is_multiple_of(2) {
        0.16
    } else {
        -0.16
    };
    // Each kind has its own place in the crate, and a little room there.
    let across = [-0.17, 0.14, 0.0][next.1 as usize % 3];
    let along = match loot {
        Loot::Coal => -0.22,
        Loot::Wood => 0.06,
        _ => 0.3,
    };
    // The body gives a little with each of them.
    player.recoil = 0.06;
    throw(
        &mut commands,
        &art,
        Flying {
            loot,
            from: Pos {
                tile: pos.tile + player.facing * 0.3 + player.facing.perp() * hand,
                height: pos.height + 11.0,
            },
            to: Pos {
                tile: target.at + Vec2::new(across, along),
                height: FLOOR + 11.0,
            },
            at: 0.0,
            seconds: 0.2,
            lands: Lands::InTheStores {
                is_last: run.me.bag.is_empty(),
            },
            pitch: note(next.1, next.1 + run.me.bag.len() as u32),
            heat: 0.0,
            by: Some(run.turn()),
        },
    );
}
