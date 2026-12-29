//! What there is to get outside, how it breaks out of the ground, and how it gets into the bag.
//! Everything out there is opened the same way: hit it until it gives.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Effects, Met, Say, chunks, ring, spray},
    expedition::breakables,
    feed::{Flying, Lands, throw},
    ground::{Ground, Side},
    interact::{Action, Target},
    iso::{Born, Nudge, Pos, by_place, by_turn},
    learn::Perk,
    menu::Menu,
    party::Party,
    player::Player,
    rival::OnRival,
    run::{Loot, Person, Run, SEATS},
    sound::{By, Cue, HIGHEST, Stuff, by, work_rate},
    stops::{AtStop, Stop},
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
    /// The map cell that marks it.
    pub cell: Option<IVec2>,
}

/// The two by four tiles under a truck. The map marks the left tile of the second row.
pub fn truck_tiles(cell: IVec2) -> impl Iterator<Item = IVec2> {
    (0..2).flat_map(move |x| (-1..=2).map(move |y| cell + IVec2::new(x, y)))
}

impl Rich {
    /// Aim for the near side so the rest of the truck doesn't shield it from a blow.
    pub fn nearest(&self, at: Vec2, from: Vec2) -> Vec2 {
        if self.kind == RichKind::Wreck {
            let reach = Vec2::new(0.5, 1.5);
            from.clamp(at - reach, at + reach)
        } else {
            at
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RichKind {
    Coal,
    Scrap,
    Wood,
    Tree,
    Crate,
    Salvage(Stop),
    Locker,
    Wreck,
    Door,
    Chest,
    /// Holds what only one stop has.
    Prize,
}

impl RichKind {
    /// What somebody does who breaks it open, how a blow on it sounds, the colour of its splinters, and
    /// what stays behind.
    fn facts(self) -> (&'static str, Cue, Color, Option<Look>) {
        use Cue::{HitsCoal, HitsIron, HitsWood};
        let (coal, wood) = (Color::srgb(0.08, 0.09, 0.11), Color::srgb_u8(156, 106, 67));
        let (rust, steel) = (Color::srgb(0.75, 0.5, 0.3), Color::srgb(0.5, 0.58, 0.66));
        let (heap, chest) = (Some(Look::Leavings), Some(Look::Chest { open: true }));
        match self {
            RichKind::Coal => ("Dig for coal", HitsCoal, coal, heap),
            RichKind::Scrap => ("Pull out scrap", HitsIron, rust, heap),
            RichKind::Wood => ("Break up the wood", HitsWood, wood, heap),
            RichKind::Tree => ("Chop the tree", HitsWood, wood, Some(Look::Stump)),
            RichKind::Crate => ("Smash the crate", HitsWood, wood, None),
            RichKind::Salvage(stop) => {
                let (verb, colour) = breakables::hint(stop);
                let noise = match stop {
                    Stop::Glasshouse | Stop::Timber | Stop::Village | Stop::Lake => HitsWood,
                    _ => HitsIron,
                };
                (verb, noise, colour, None)
            }
            RichKind::Locker => ("Search the locker", HitsIron, steel, None),
            RichKind::Wreck => ("Take the truck apart", HitsIron, rust, None),
            RichKind::Door => ("Break the door down", HitsIron, steel, None),
            RichKind::Chest => ("Open the chest", HitsIron, steel, chest),
            RichKind::Prize => ("Break it open", HitsIron, steel, None),
        }
    }

    pub fn verb(self) -> &'static str {
        self.facts().0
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

impl Trembles {
    /// To the right on the flat picture, in pixels.
    fn swing(&self) -> f32 {
        (self.0 * 75.0).sin() * self.0 * 14.0
    }

    /// The same for the view through one's own eyes, in tiles.
    pub fn moves(&self) -> Vec3 {
        Vec3::new(1.0, 0.0, -1.0) * self.swing() * 0.03
    }
}

/// Lies around or is on its way down.
#[derive(Component)]
pub struct Drop {
    pub loot: Loot,
    push: Vec2,
    rise: f32,
    side: Side,
    /// Seconds until it can be taken.
    rests: f32,
    /// Whose hand it is flying to.
    follows: Option<usize>,
    shine: f32,
}

impl Drop {
    /// Whose hand it is flying to.
    pub fn flies_to(&self) -> Option<usize> {
        self.follows
    }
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
        Loot::Blueprints(..) => Look::Drawing,
        Loot::Made(recipe) => recipe.look(),
        Loot::Find(kind) => kind.make().look,
    }
}

/// An ember that counts for this player, whoever picks it up. So nobody has to run for what is theirs,
/// and nobody gets ahead with what the others do.
#[derive(Component)]
pub struct EarnedBy(pub usize);

/// Lets something jump out of a place. `ground` says on which side of the wall it lies, without one it
/// is in the train.
pub fn drop_loot<'a>(
    commands: &'a mut Commands,
    art: &Art,
    chance: &mut Chance,
    loot: Loot,
    tile: Vec2,
    side: Option<Side>,
) -> EntityCommands<'a> {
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
            side,
            // Not all at once, so that each one is heard when it arrives.
            rests: 0.3 + 0.45 * rng.f32(),
            follows: None,
            shine: rng.f32() * 6.0,
        },
        Pos::at(tile, floor + 8.0),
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
        Loot::Drawing(_) | Loot::Blueprints(..) | Loot::Find(_) => {
            Some((Vec3::new(0.5, 0.8, 1.0), 54.0, 0.6))
        }
        Loot::Made(_) => Some((Vec3::new(1.0, 0.78, 0.3), 80.0, 1.0)),
        _ => None,
    };
    if let Some((color, radius, power)) = glow {
        drop.insert((
            crate::lamps::Soft,
            Glow::new(color, radius, power).flickers(0.2).lifted(6.0),
        ));
    }
    drop
}

/// Without somebody who has earned them they count for whoever picks them up.
pub fn drop_embers(
    commands: &mut Commands,
    art: &Art,
    chance: &mut Chance,
    count: usize,
    tile: Vec2,
    side: Side,
    by: Option<usize>,
) {
    for _ in 0..count {
        let mut ember = drop_loot(commands, art, chance, Loot::Ember, tile, Some(side));
        if let Some(who) = by {
            ember.insert(EarnedBy(who));
        }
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
            side: Side::Snow,
            rests: 0.0,
            follows: None,
            shine: 0.0,
        },
        Pos::at(tile, 0.0),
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
    met: &mut MessageWriter<Met>,
    rich: &mut Query<(Entity, &mut Rich, &Pos)>,
    side: Side,
    from: Vec2,
    hits: impl Fn(Vec2) -> bool,
) -> bool {
    let mut has_hit = false;
    let reached: Vec<Entity> = rich
        .iter()
        .filter(|(_, thing, at)| {
            let near = thing.nearest(at.tile, from);
            hits(near) && !ground.is_walled_off(from, near)
        })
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
            run.make_sound(1.0);
        }
        let (_, cue, color, leaves) = thing.kind.facts();
        cues.write(By(cue, 1.0 + 0.12 * (3.0 - whole).max(0.0)));
        let (splinters, pieces, jolt) = if is_open { (22, 14, 3.5) } else { (8, 4, 1.5) };
        spray(commands, art, *at, layer, color, splinters);
        chunks(commands, art, *at, layer, color, pieces);
        effects.jolt(jolt);
        let hit = thing.nearest(at.tile, from);
        let way = (hit - from).normalize_or(Vec2::Y);
        met.write(Met {
            is_over: is_open,
            ..Met::of_a_thing(Pos { tile: hit, ..*at }, way, color, Some(run.turn()))
        });
        let falls = if is_open {
            thing.yields.len()
        } else {
            // One piece for a blow, and the rest at the end.
            usize::from(
                thing.yields.len() > 1 && !matches!(thing.kind, RichKind::Locker | RichKind::Prize),
            )
        };
        for loot in thing.yields.drain(..falls) {
            drop_loot(commands, art, chance, loot, hit, Some(side));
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
            if thing.kind == RichKind::Wreck {
                for tile in truck_tiles(cell) {
                    ground.unblock(tile);
                }
            } else {
                ground.unblock(cell);
            }
            if side == Side::Train {
                run.crates.retain(|other| *other != cell);
            }
        }
        if let RichKind::Salvage(stop) = thing.kind {
            breakables::release(commands, art, stop, hit, way, run.turn());
        }
        if thing.kind == RichKind::Chest {
            ring(commands, art, *at, layer, Color::srgb(0.6, 0.85, 1.0), 1.6);
        }
        match leaves {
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
        transform.translation.x += trembles.swing().round();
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
    mut drops: Query<(Entity, &mut Drop, &mut Pos, &Born, Option<&EarnedBy>)>,
    mut streaks: Local<[(u32, f32); SEATS]>,
    mut was_full: Local<[bool; SEATS]>,
) {
    let dt = time.delta_secs().min(0.05);
    let turn = run.turn();
    run.for_each(|run| {
        let is_full = run.is_bag_full();
        let was_full = std::mem::replace(&mut was_full[run.turn()], is_full);
        if is_full && !was_full && run.turn() == party.me {
            let can_ship = matches!(run.journey, crate::run::Journey::Docked(stop)
                if crate::stops::districts::name(stop).is_some())
                && run.expedition.freight.available(run.turn());
            say.write(Say::new(if can_ship {
                "Bag full. Hold G to find the blue freight crate."
            } else {
                "Bag full. You move slower."
            }));
        }
    });
    for streak in &mut *streaks {
        streak.1 -= dt;
        if streak.1 <= 0.0 {
            streak.0 = 0;
        }
    }
    // A rider crossing above the rooftops cannot reach the ground.
    let mut people: Vec<(&Player, &Pos)> = players.iter().collect();
    people.sort_by_key(|(player, _)| player.who);
    people.retain(|(player, _)| {
        run.turn_to(player.who);
        run.me.fallen.is_none() && !player.tram.is_some_and(|ride| ride.is_lift())
    });
    let in_order = drops.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
    for (entity, mut drop, mut pos, _, earned_by) in in_order {
        // What some of them have already stays for the others.
        let loot = drop.loot;
        let is_wanted = |person: &Person| match loot {
            Loot::Made(recipe) if !recipe.is_for_all() => person.can_use(recipe),
            _ => true,
        };
        let is_for_some = run.people().any(is_wanted);
        drop.rests = (drop.rests - dt).max(0.0);
        drop.shine += dt;
        // A closer friend behind a wall or with a full bag must not block pickup.
        let away = |at: &Pos| at.tile.distance(pos.tile);
        let nearest = people
            .iter()
            .filter(|(player, at)| {
                if drop.rests > 0.0 || ground.side(player.aboard) != drop.side {
                    return false;
                }
                run.turn_to(player.who);
                let goes_in = drop.loot.goes_in_the_bag() && !player.aboard;
                if goes_in && run.is_bag_full() || is_for_some && !is_wanted(&run.me) {
                    return false;
                }
                let reach = PULLS_FROM
                    + if run.has(Perk::Magnet) { 2.6 } else { 0.0 }
                    + if goes_in { 0.0 } else { 0.9 };
                (drop.follows == Some(player.who) || away(at) < reach)
                    && (drop.side != Side::Snow || !ground.is_covered(at.tile, pos.tile))
            })
            .min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)));
        if let Some(&(player, at)) = nearest {
            run.turn_to(player.who);
            let streak = &mut streaks[player.who];
            let away = at.tile - pos.tile;
            drop.follows = Some(player.who);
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
                Loot::Coal | Loot::Wood | Loot::Scrap => work_rate(streak.0.min(HIGHEST), HIGHEST),
                _ => 0.9 + 0.07 * streak.0.min(14) as f32,
            };
            take(
                &mut run,
                &mut banner,
                &mut effects,
                &mut cues,
                drop.loot,
                earned_by.map(|it| it.0),
                player.aboard,
                pitch,
            );
            continue;
        }
        drop.follows = None;
        let floor = drop.side.floor();
        if pos.height <= floor && drop.rise <= 0.0 {
            // A little life in what is worth most.
            if drop.loot == Loot::Ember {
                pos.height = floor + (drop.shine * 5.0).sin().max(0.0) * 2.0;
            }
            continue;
        }
        drop.rise -= GRAVITY * dt;
        pos.height += drop.rise * dt;
        pos.tile = match drop.side {
            Side::Snow => ground.slide(pos.tile, drop.push * dt, false),
            _ => pos.tile + drop.push * dt * 0.5,
        };
        if pos.height <= floor {
            pos.height = floor;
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
    earned_by: Option<usize>,
    aboard: bool,
    pitch: f32,
) {
    match loot {
        Loot::Coal | Loot::Wood | Loot::Scrap => {
            cues.write(By(Cue::Bagged(Stuff::of(loot)), pitch));
            match run.stock(loot) {
                Some(stock) if aboard => *stock += 1,
                _ => {
                    run.me.bag.push(loot);
                    if run.earns_by_hauling() {
                        learn_from_it(run, banner, effects, cues, pitch);
                    }
                }
            }
        }
        Loot::Ember => {
            // Personal XP cannot silently jump to the picker after its owner disconnects.
            let who = earned_by.unwrap_or(run.turn());
            if earned_by.is_none() || run.person(who).is_some() {
                run.on_turn_of(who, |run| learn_from_it(run, banner, effects, cues, pitch));
            }
        }
        Loot::Rounds => {
            run.me.rounds += 8;
            cues.write(By(Cue::Taken, 0.8));
        }
        Loot::Flare => {
            if run.me.flares == 0 {
                let how = "F throws it. Nothing comes near its light.";
                banner.tell(run.turn(), "Flare", how);
            }
            run.take_flares(1);
            cues.write(By(Cue::Taken, 1.4));
        }
        Loot::Find(kind) => {
            run.unpacked.push(kind);
            cues.write(by(Cue::Found));
            banner.show(
                kind.make().title,
                "Press Q in the train. It is under Found.",
            );
        }
        Loot::Made(recipe) => {
            run.finish_recipe(recipe);
            cues.write(by(Cue::Found));
            cues.write(by(Cue::Boom));
            effects.jolt(6.0);
            effects.freeze(4);
            match recipe.is_for_all() {
                true => banner.show(recipe.name(), recipe.about()),
                false => banner.hand(run.turn(), recipe),
            }
        }
        Loot::Drawing(recipe) => {
            run.know(recipe);
            cues.write(by(Cue::Found));
            let bench = recipe.bench().make().title.to_lowercase();
            banner.show(recipe.name(), format!("A drawing. Make it at the {bench}."));
        }
        Loot::Blueprints(first, second) => {
            run.blueprint_offer = Some([first, second]);
            cues.write(by(Cue::Found));
            banner.show(
                "Two facility drawings",
                "Choose one. The crew shares the blueprint.",
            );
        }
    }
}

/// One ember more for whoever is on turn.
fn learn_from_it(
    run: &mut Run,
    banner: &mut Banner,
    effects: &mut Effects,
    cues: &mut MessageWriter<By>,
    pitch: f32,
) {
    cues.write(By(Cue::EmberTaken, pitch));
    let can_learn = run.can_learn();
    if run.take_ember() {
        cues.write(by(Cue::LevelUp));
        effects.jolt(3.0);
        say_level(run, banner, can_learn);
    }
}

pub fn say_level(run: &Run, banner: &mut Banner, can_learn: bool) {
    let title = format!("Level {}", run.me.level);
    let message = if can_learn {
        "You have learnt something."
    } else {
        "Skills full. Levels still count toward Legacy."
    };
    banner.say_learnt(run.turn(), title, message);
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
            from: Pos::at(
                pos.tile + player.facing * 0.3 + player.facing.perp() * hand,
                pos.height + 11.0,
            ),
            to: Pos::at(target.at + Vec2::new(across, along), FLOOR + 11.0),
            at: 0.0,
            seconds: 0.2,
            lands: Lands::InTheStores {
                is_last: run.me.bag.is_empty(),
            },
            pitch: work_rate(next.1, next.1 + run.me.bag.len() as u32),
            heat: 0.0,
            by: Some(run.turn()),
        },
    );
}
