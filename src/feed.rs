//! Dropping things in, piece by piece: coal into the fire, wood and scrap into what is only drawn so
//! far. A piece counts when it lands.

use bevy::{math::FloatOrd, prelude::*};

use crate::{
    arms::Gun,
    art::{Art, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Effects, Particle, Say, Settles, chunks, flash, ring, spray},
    fire::steam,
    goal::{Page, Wish},
    ground::Side,
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos, by_place},
    loot::{Chance, Trembles, drop_embers, loot_look},
    menu::{Menu, MenuKind},
    player::Player,
    rival::Radio,
    room::Item,
    run::{Loot, Run, Socket},
    sound::{By, Cue, Pace, Stuff, by, work_rate},
    strangers::{Breed, new_stranger, spawn_stranger},
    train::{Compartment, Kind, TRAIN_WIDTH, car_start},
    upgrades::Upgrade,
};

/// Seconds between two pieces while the key stays down, at first and at best.
const SLOWEST: f32 = 0.24;
const FASTEST: f32 = 0.085;
/// The same at a radiator and at the wheels, where the cold counts them.
const AT_A_RADIATOR: f32 = 0.4;

/// At a crewmate's piece a shorter press opens the page of the bench instead.
const TAP: f32 = 0.25;

/// Pieces without a break until everything about it is as strong as it gets.
const HOT_AFTER: f32 = 9.0;

/// Until what has been made is in the hands or has shown what it can do.
const RESTS: f32 = 1.0;

/// Where something stands in the ice of the last car, and seconds for which it still does not move
/// after the bang. Whoever has just filled the radiator has their back to it.
pub const FROZEN_GUEST: Vec2 = Vec2::new(0.9, 33.3);
const BRUTE_STARES: f32 = 3.0;

/// What takes pieces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mouth {
    Fire,
    Socket(Socket),
}

impl Mouth {
    pub fn is_a_crewmates(self, run: &Run) -> bool {
        matches!(self, Mouth::Socket(Socket::Job(who, _)) if who != run.turn())
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lands {
    In(Socket),
    /// What it will give was settled at the throw, even if the player leaves before it lands.
    InTheFire {
        fuel: f32,
    },
    /// What has just been made goes into the hands of whoever made it, wherever they are. What nobody
    /// has made goes to whoever is closest.
    InTheHands,
    /// Out of the bag into the crate at the door.
    InTheStores {
        is_last: bool,
    },
}

/// A piece on its way through the air.
#[derive(Component)]
pub struct Flying {
    pub loot: Loot,
    pub from: Pos,
    pub to: Pos,
    pub at: f32,
    pub seconds: f32,
    pub lands: Lands,
    /// How high the sound of it is.
    pub pitch: f32,
    /// 0 to 1, more with every piece thrown without a break.
    pub heat: f32,
    /// Whose hand it comes out of, or who has made it.
    pub by: Option<usize>,
}

pub fn throw(commands: &mut Commands, art: &Art, flying: Flying) {
    commands.spawn((
        crate::InRun,
        flying.from,
        Layer::Train,
        Nudge(1.4),
        art.sprite(loot_look(flying.loot)),
        flying,
    ));
}

/// Lets something new jump into the hands of whoever has made it, or else of whoever is closest.
fn hand_over(
    commands: &mut Commands,
    art: &Art,
    loot: Loot,
    from: Pos,
    seconds: f32,
    by: Option<usize>,
) {
    let flying = Flying {
        loot,
        from,
        to: from,
        at: 0.0,
        seconds,
        lands: Lands::InTheHands,
        pitch: 1.0,
        heat: 1.0,
        by,
    };
    throw(commands, art, flying);
}

/// What the key has been feeding since it went down.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct Feeding {
    mouth: Option<Mouth>,
    /// What went into the fire first. Nobody means to burn wood after the last coal.
    fuel: Option<Loot>,
    /// Pieces thrown without letting go.
    streak: u32,
    /// The key went down at a crewmate's piece and nothing has been thrown yet.
    is_tap: bool,
    wait: f32,
    /// Seconds for which whoever has clicked once for each piece may click once too often.
    rests: f32,
}

/// Has got its last piece and waits for the bang. Everything holds still, for everybody.
#[derive(Resource, Default)]
pub struct Done(pub Vec<Socket>);

impl Feeding {
    fn let_go(&mut self) {
        *self = Self {
            rests: self.rests,
            ..default()
        };
    }

    /// The last piece has just been thrown, and the thing has its moment.
    pub fn is_resting(&self) -> bool {
        self.rests > 0.0
    }
}

/// What has already left the bags but has yet to reach the fire or the blueprint.
#[derive(Clone, Copy, Default)]
pub struct Coming {
    fuel: f32,
    wood: u32,
    scrap: u32,
}

fn on_the_way(flying: &Query<&Flying>, mouth: Mouth) -> Coming {
    let mut coming = Coming::default();
    // Add the fuel in the same order on every computer.
    for piece in flying
        .iter()
        .sort_by_key::<&Flying, _>(|piece| (piece.by, piece.loot == Loot::Coal))
    {
        match (mouth, piece.lands) {
            (Mouth::Fire, Lands::InTheFire { fuel }) => coming.fuel += fuel,
            (Mouth::Socket(wanted), Lands::In(socket)) if wanted == socket => match piece.loot {
                Loot::Wood => coming.wood += 1,
                _ => coming.scrap += 1,
            },
            _ => {}
        }
    }
    coming
}

/// The next piece something takes, if there is one in the bag or the stores. The error is what is missing.
pub fn next_piece(run: &Run, mouth: Mouth, coming: Coming) -> Result<Loot, Option<&'static str>> {
    match mouth {
        Mouth::Fire if !run.has_room_for_more(coming.fuel) => Err(None),
        Mouth::Fire if run.holds(Loot::Coal) > 0 => Ok(Loot::Coal),
        Mouth::Fire if run.holds(Loot::Wood) > 0 => Ok(Loot::Wood),
        Mouth::Fire => Err(Some("No coal left.")),
        Mouth::Socket(socket) => {
            let (cost, paid) = run.project(socket).ok_or(None)?;
            let wood = cost.wood.saturating_sub(paid.wood + coming.wood);
            let scrap = cost.scrap.saturating_sub(paid.scrap + coming.scrap);
            match (wood, scrap) {
                (0, 0) => Err(None),
                (1.., _) if run.holds(Loot::Wood) > 0 => Ok(Loot::Wood),
                (_, 1..) if run.holds(Loot::Scrap) > 0 => Ok(Loot::Scrap),
                (1.., 1..) => Err(Some("You need more wood and scrap.")),
                (1.., _) => Err(Some("You need more wood.")),
                _ => Err(Some("You need more scrap.")),
            }
        }
    }
}

pub fn feed(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut menu: ResMut<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut feeding: ResMut<Feeding>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos, &Target)>,
    flying: Query<&Flying>,
) {
    let (mut player, pos, target) = player.into_inner();
    let is_able =
        player.leap.is_none() && player.placing.is_none() && player.dazed == 0.0 && !menu.is_open();
    feeding.wait = (feeding.wait - time.delta_secs()).max(0.0);
    feeding.rests = (feeding.rests - time.delta_secs()).max(0.0);
    let key = controls.of(Button::Use);
    // The button may have gone down while it still was too early for the first coal.
    if key.just || run.is_waking() && feeding.mouth.is_none() {
        // At a full stove the key waits until there is room.
        let is_full = target.action == Some(Action::Stove) && !run.can_stoke();
        feeding.let_go();
        feeding.mouth = target.mouth.or(is_full.then_some(Mouth::Fire));
        if feeding
            .mouth
            .is_some_and(|mouth| mouth.is_a_crewmates(&run))
        {
            (feeding.is_tap, feeding.wait) = (true, TAP);
        }
    }
    if !key.held || !is_able {
        let is_tap = feeding.is_tap && is_able && feeding.mouth == target.mouth;
        feeding.let_go();
        if let Some(bench) = target.kind.filter(|_| is_tap) {
            player.reach = 0.3;
            menu.open(MenuKind::Station(bench));
            menu.cursor = run.first_entry(Page::Station(bench));
            cues.write(by(Cue::MenuOpen));
        }
        return;
    }
    // The key stays with what it began with, and does nothing else once that is done.
    let Some(mouth) = feeding.mouth.filter(|mouth| target.mouth == Some(*mouth)) else {
        return;
    };
    player.busy = true;
    player.reach = 0.2;
    if feeding.wait > 0.0 {
        return;
    }
    feeding.is_tap = false;
    let at = target.at;
    let coming = on_the_way(&flying, mouth);
    let loot = match next_piece(&run, mouth, coming) {
        Ok(loot) => loot,
        Err(missing) => {
            if key.just
                && let Some(missing) = missing
            {
                cues.write(by(Cue::MenuRefuse));
                say.write(Say::new(missing));
            }
            return;
        }
    };
    if mouth == Mouth::Fire && *feeding.fuel.get_or_insert(loot) != loot {
        return;
    }
    run.use_up(loot);
    let share = match mouth {
        Mouth::Fire => run.fire.fuel / run.most_fuel(),
        Mouth::Socket(socket) => run.project(socket).map_or(1.0, |(cost, paid)| {
            let whole = (cost.wood + cost.scrap) as f32;
            (paid.wood + paid.scrap + coming.wood + coming.scrap + 1) as f32 / whole
        }),
    };
    if mouth != Mouth::Fire && share >= 1.0 {
        feeding.rests = RESTS;
    }
    let height = match mouth {
        Mouth::Fire => 10.0,
        Mouth::Socket(Socket::Job(..)) => 24.0,
        Mouth::Socket(Socket::Upgrade(upgrade, _)) => upgrade.takes_at(),
        Mouth::Socket(_) => 8.0,
    };
    let is_outside = match mouth {
        Mouth::Socket(Socket::Upgrade(upgrade, _)) => upgrade.is_outside(),
        _ => target.at.x >= TRAIN_WIDTH,
    };
    let floor = if is_outside { 0.0 } else { FLOOR };
    let to = match mouth {
        Mouth::Fire => at + Vec2::new(0.0, 0.5),
        _ => at,
    };
    throw(
        &mut commands,
        &art,
        Flying {
            loot,
            from: Pos::at(pos.tile + player.facing * 0.3, pos.height + 18.0),
            to: Pos::at(to, floor + height),
            at: 0.0,
            seconds: 0.17,
            lands: match mouth {
                Mouth::Fire => Lands::InTheFire {
                    fuel: run.fuel_from(loot),
                },
                Mouth::Socket(socket) => Lands::In(socket),
            },
            pitch: 0.75 + 0.6 * share,
            heat: (feeding.streak as f32 / HOT_AFTER).min(1.0),
            by: Some(run.turn()),
        },
    );
    player.facing = (at - pos.tile).normalize_or(player.facing);
    feeding.streak += 1;
    feeding.wait = match mouth {
        Mouth::Socket(Socket::Radiator | Socket::Upgrade(Upgrade::Wheels, _)) => AT_A_RADIATOR,
        _ => (SLOWEST - feeding.streak as f32 * 0.018).max(FASTEST),
    };
}

/// Something is finished.
#[derive(Message, Clone, Copy)]
pub struct Finished(pub Socket);

/// A piece has landed in something, with so much heat.
#[derive(Message, Clone, Copy)]
pub struct Landed(Socket, f32);

/// The picture of something unfinished.
#[derive(Component, Clone, Copy)]
pub struct Unfinished(pub Socket);

/// Glows from the piece that has just landed in it.
#[derive(Component)]
pub struct Struck(f32);

/// Whatever takes a piece gives a jolt and glows for a moment. It has been drawn anew with it.
pub fn take_the_blow(
    mut commands: Commands,
    time: Res<Time>,
    mut landed: MessageReader<Landed>,
    parts: Query<(Entity, &Unfinished)>,
    mut struck: Query<(Entity, &mut Struck, &mut Sprite)>,
) {
    /// Seconds.
    const GLOWS: f32 = 0.18;
    for (entity, mut glow, mut sprite) in &mut struck {
        glow.0 -= time.delta_secs() / GLOWS;
        let share = glow.0.max(0.0);
        sprite.color = Color::srgb(1.0 + 1.6 * share, 1.0 + 1.3 * share, 1.0 + 0.8 * share);
        if share == 0.0 {
            commands.entity(entity).remove::<Struck>();
        }
    }
    for Landed(socket, heat) in landed.read() {
        for (entity, _) in parts.iter().filter(|(_, part)| part.0 == *socket) {
            commands
                .entity(entity)
                .insert((Trembles(0.17 + 0.13 * heat), Struck(1.0)));
        }
    }
}

pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    mut finished: MessageWriter<Finished>,
    mut landed: MessageWriter<Landed>,
    players: Query<(&Player, &Pos), Without<Flying>>,
    fixtures: Query<(Entity, &Action)>,
    mut flying: Query<(Entity, &mut Flying, &mut Pos)>,
) {
    let turn = run.turn();
    // Two can throw from the same place, and the sum of their fuel has to agree to the last bit.
    let in_order = flying
        .iter_mut()
        .sort_by::<(&Pos, &Flying)>(|(a, x), (b, y)| by_place(a, b).then_with(|| x.by.cmp(&y.by)));
    for (entity, mut piece, mut pos) in in_order {
        if piece.lands == Lands::InTheHands
            && let Some((who, hands)) =
                hands_of(piece.by, &players).or_else(|| nearest_of(&run, &players, piece.from.tile))
        {
            run.turn_to(who);
            piece.to = Pos {
                height: hands.height + 18.0,
                ..hands
            };
        }
        piece.at += time.delta_secs() / piece.seconds;
        let share = piece.at.min(1.0);
        let high = match piece.lands {
            Lands::InTheHands => 34.0,
            Lands::In(_) | Lands::InTheFire { .. } => 16.0,
            // Over the edge of the crate, but not past the face of whoever stands behind it.
            Lands::InTheStores { .. } => 9.0,
        };
        let arc = (share * std::f32::consts::PI).sin() * high;
        *pos = Pos::at(
            piece.from.tile.lerp(piece.to.tile, share),
            piece.from.height.lerp(piece.to.height, share) + arc,
        );
        if share < 1.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let at = piece.to;
        match piece.lands {
            Lands::InTheHands => {
                match piece.loot {
                    Loot::Made(recipe) => run.hand_over(recipe, piece.by),
                    Loot::Drawing(recipe) => run.know(recipe),
                    _ => {}
                }
                cues.write(by(Cue::Loaded));
                effects.jolt(3.0);
                let brass = Color::srgb(1.0, 0.8, 0.35);
                spray(&mut commands, &art, at, Layer::Train, brass, 12);
                flash(&mut commands, at, Vec3::new(1.0, 0.8, 0.5), 110.0, 1.4, 0.2);
            }
            Lands::InTheStores { is_last } => {
                if let Some(stock) = run.stock(piece.loot) {
                    *stock += 1;
                }
                cues.write(By(Cue::Stowed(Stuff::of(piece.loot)), piece.pitch));
                effects.jolt(if is_last { 1.6 } else { 0.6 });
                settle(&mut commands, &art, piece.loot, at);
                if is_last {
                    cues.write(by(Cue::Emptied));
                }
                for (entity, _) in fixtures.iter().filter(|(_, it)| **it == Action::Stores) {
                    let trembles = Trembles(if is_last { 0.24 } else { 0.14 });
                    commands.entity(entity).insert(trembles);
                }
            }
            Lands::InTheFire { fuel } => {
                run.stoke(piece.loot, fuel);
                cues.write(By(Cue::Stoked, piece.pitch));
                if piece.loot == Loot::Coal {
                    cues.write(by(Cue::FireFlares));
                }
                effects.jolt(1.0);
                let hot = Color::srgb(1.0, 0.6, 0.2);
                spray(&mut commands, &art, at, Layer::Train, hot, 7);
                // The whole car lights up, brighter with every piece.
                let glow = Vec3::new(1.0, 0.5, 0.2);
                let share = run.fire.fuel / run.most_fuel();
                let (radius, power) = (220.0 + 180.0 * share, 1.2 + 2.2 * share);
                flash(&mut commands, at, glow, radius, power, 0.4);
            }
            Lands::In(socket) => {
                let Some((cost, paid)) = run.project(socket) else {
                    // Somebody has broken it or changed the plan in the meantime.
                    if let Some(stock) = run.stock(piece.loot) {
                        *stock += 1;
                    }
                    continue;
                };
                let is_done = run.pay(socket, piece.loot);
                let pace = match piece.heat {
                    _ if is_done => Pace::Last,
                    0.65.. => Pace::Hot,
                    0.3.. => Pace::Quick,
                    _ => Pace::Calm,
                };
                let height = work_rate(paid.wood + paid.scrap + 1, cost.wood + cost.scrap);
                cues.write(by(match socket {
                    Socket::Radiator | Socket::Upgrade(Upgrade::Wheels | Upgrade::Armour, _) => {
                        Cue::RadiatorFills
                    }
                    _ => Cue::DroppedIn,
                }));
                cues.write(By(Cue::Part(pace), height));
                landed.write(Landed(socket, piece.heat));
                effects.jolt(1.0 + 2.0 * piece.heat);
                let dust = Color::srgb(0.55, 0.85, 1.4);
                let sparks = 4 + (10.0 * piece.heat) as usize;
                spray(&mut commands, &art, at, Layer::Train, dust, sparks);
                let blue = Vec3::new(0.45, 0.75, 1.0);
                let (radius, power) = (70.0 + 110.0 * piece.heat, 0.5 + 1.5 * piece.heat);
                flash(&mut commands, at, blue, radius, power, 0.16);
                if is_done {
                    finished.write(Finished(socket));
                }
            }
        }
    }
    run.turn_to(turn);
}

/// What has landed in the crate hops once and lies there for a moment, until the next ones cover it.
fn settle(commands: &mut Commands, art: &Art, loot: Loot, at: Pos) {
    commands.spawn((
        crate::InRun,
        art.sprite(loot_look(loot)),
        Particle {
            drift: Vec2::ZERO,
            rise: 45.0,
            gravity: 700.0,
            left: 0.34,
        },
        Settles(at.height),
        at,
        Layer::Train,
        Nudge(1.3),
    ));
}

/// Where somebody is, if they still play.
fn hands_of(
    who: Option<usize>,
    players: &Query<(&Player, &Pos), Without<Flying>>,
) -> Option<(usize, Pos)> {
    let mut players = players.iter();
    let (player, at) = players.find(|(player, _)| Some(player.who) == who)?;
    Some((player.who, *at))
}

/// Whoever stands closest to a place. Rather somebody on their feet and aboard, but all of them can have
/// gone outside or fallen while it was in the air.
fn nearest_of(
    run: &Run,
    players: &Query<(&Player, &Pos), Without<Flying>>,
    to: Vec2,
) -> Option<(usize, Pos)> {
    let is_down = |who| run.person(who).is_none_or(|it| it.fallen.is_some());
    players
        .iter()
        .min_by_key(|(player, at)| {
            let away = FloatOrd(at.tile.distance_squared(to));
            (is_down(player.who), !player.aboard, away, player.who)
        })
        .map(|(player, at)| (player.who, *at))
}

/// Steps in which everything holds still after the last piece, before the bang. Any longer looks as if
/// the game got stuck.
const HOLDS_STILL: u32 = 4;
/// Seconds after the bang until a new machine does for the first time what it is there for.
const SHOWS_AFTER: f32 = 0.3;

/// Seconds in which what has been made jumps from the bench into the hands.
const JUMPS_FOR: f32 = 0.45;
/// The same for what breaks out of the ice, which everybody should see coming.
const PRIZE_FLIES_FOR: f32 = 0.9;

/// Something new stands in the train, by its number.
#[derive(Message, Clone, Copy)]
pub struct ShowsOff(pub u32);

/// The moment all of it was for.
pub fn finish(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut finished: MessageReader<Finished>,
    mut cues: MessageWriter<By>,
    mut radio: MessageWriter<Radio>,
    mut chance: ResMut<Chance>,
    mut shows: MessageWriter<ShowsOff>,
    mut done: ResMut<Done>,
) {
    for Finished(socket) in finished.read() {
        done.0.push(*socket);
        effects.freeze(HOLDS_STILL);
    }
    if effects.freeze > 0 {
        return;
    }
    for socket in std::mem::take(&mut done.0) {
        let mut embers = 2;
        // Whoever has made something for themselves has earned them alone.
        let mut maker = None;
        let at = match socket {
            Socket::Thing(id) => {
                let Some(thing) = run.belonging(id).copied() else {
                    continue;
                };
                let make = thing.kind.make();
                banner.show(make.title, make.about);
                run.for_each(|run| run.reach_goal(Wish::Build(thing.kind)));
                radio.write(Radio::Built(thing.kind));
                shows.write(ShowsOff(id));
                thing.place.pos(thing.kind)
            }
            Socket::Job(who, recipe) => {
                let bench = recipe.bench();
                let Some(job) = run.finish_job(who, recipe) else {
                    continue;
                };
                maker = Some(who);
                run.on_turn_of(who, |run| run.reach_goal(Wish::Make(job.recipe)));
                match recipe.is_for_all() {
                    true => banner.show(recipe.name(), recipe.about()),
                    false => banner.hand(who, recipe),
                }
                if job.recipe.gun().is_some() {
                    embers = 3;
                    run.on_turn_of(who, |run| run.me.rounds += 24);
                    radio.write(Radio::Armed);
                }
                let table = run.belongings.iter().find(|thing| thing.kind == bench);
                let at = table.map_or(Pos::default(), |thing| thing.place.pos(bench));
                let from = Pos {
                    height: at.height + 24.0,
                    ..at
                };
                let made = Loot::Made(job.recipe);
                hand_over(&mut commands, &art, made, from, JUMPS_FOR, maker);
                at
            }
            Socket::Radiator => {
                let Some(car) = run.win_car() else {
                    continue;
                };
                run.win_lesson();
                run.for_each(|run| run.reach_goal(Wish::Car));
                embers = 4;
                banner.show(car.room().title, car.room().gives);
                cues.write(by(Cue::CarOpens));
                cues.write(by(Cue::IceBreaks));
                break_the_ice(&mut commands, &art, car);
                if let Some((loot, from)) = car.room().prize {
                    hand_over(&mut commands, &art, loot, from, PRIZE_FLIES_FOR, None);
                }
                if car == Compartment::Foundry {
                    let brute = new_stranger(Breed::Brute, true).stare(BRUTE_STARES);
                    spawn_stranger(&mut commands, &art, FROZEN_GUEST, FLOOR, brute);
                    let side = Side::Train;
                    drop_embers(
                        &mut commands,
                        &art,
                        &mut chance,
                        8,
                        FROZEN_GUEST,
                        side,
                        None,
                    );
                    banner.warn(car.room().title, "The ice held something. It is free now.");
                }
                car.radiator()
            }
            Socket::Upgrade(upgrade, level) => {
                if !run.win_upgrade(upgrade, level) {
                    continue;
                }
                cues.write(by(match upgrade {
                    Upgrade::Wheels => Cue::Whistle,
                    Upgrade::Armour => Cue::Uncoupled,
                    Upgrade::Shelves => Cue::CarOpens,
                }));
                let place = upgrade.place(level);
                steam(
                    &mut commands,
                    &art,
                    place,
                    Layer::Train,
                    Vec2::X * 0.4,
                    26,
                    1.4,
                    2.2,
                );
                Pos {
                    height: place.height + upgrade.takes_at(),
                    ..place
                }
            }
        };
        cues.write(by(Cue::Boom));
        cues.write(by(Cue::Built));
        effects.jolt(9.0);
        let warm = Color::srgb(1.0, 0.82, 0.5);
        let dust = Color::srgb(0.55, 0.5, 0.45);
        ring(&mut commands, &art, at, Layer::Train, warm, 2.2);
        ring(&mut commands, &art, at, Layer::Train, dust, 3.4);
        spray(&mut commands, &art, at, Layer::Train, warm, 44);
        flash(&mut commands, at, Vec3::new(1.0, 0.8, 0.5), 380.0, 4.2, 0.7);
        let is_outside = match socket {
            Socket::Upgrade(upgrade, _) => upgrade.is_outside(),
            _ => at.tile.x >= TRAIN_WIDTH,
        };
        let (beside, side) = match is_outside {
            false => (at.tile.x.clamp(0.8, TRAIN_WIDTH - 0.8), Side::Train),
            true => (at.tile.x.max(TRAIN_WIDTH) + 0.8, Side::Snow),
        };
        let beside = Vec2::new(beside, at.tile.y);
        drop_embers(
            &mut commands,
            &art,
            &mut chance,
            embers,
            beside,
            side,
            maker,
        );
    }
}

/// Everything in a car throws off its ice at once.
fn break_the_ice(commands: &mut Commands, art: &Art, car: Compartment) {
    let shards = [Color::srgb(0.72, 0.93, 1.25), Color::srgb(0.45, 0.66, 0.82)];
    let start = car_start(car.car());
    for step in 0..12 {
        let along = start + 0.6 + step as f32 * 0.72;
        // Along the far wall, across the floor and back again.
        let across = [0.2, 1.6, 3.4, 2.4][step % 4];
        let at = Pos::new(
            across,
            along,
            FLOOR + if step % 4 == 0 { 26.0 } else { 6.0 },
        );
        chunks(commands, art, at, Layer::Train, shards[step % 2], 7);
        spray(commands, art, at, Layer::Train, shards[0], 5);
    }
    let puddle = Pos::new(2.0, start + 4.5, FLOOR);
    steam(
        commands,
        art,
        puddle,
        Layer::Train,
        Vec2::Y * 0.4,
        26,
        1.7,
        2.4,
    );
    flash(commands, puddle, Vec3::new(0.7, 0.92, 1.0), 420.0, 3.4, 0.6);
}

/// A new machine does once what it is there for.
pub fn show_off(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut shows: MessageReader<ShowsOff>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    items: Query<(Entity, &Item)>,
    mut waiting: Local<Vec<(f32, u32)>>,
) {
    waiting.extend(shows.read().map(|ShowsOff(id)| (SHOWS_AFTER, *id)));
    let dt = time.delta_secs();
    waiting.retain_mut(|(left, id)| {
        *left -= dt;
        if *left > 0.0 {
            return true;
        }
        let Some(thing) = run.belonging(*id) else {
            return false;
        };
        let at = thing.place.pos(thing.kind);
        let (cue, color) = match thing.kind {
            Kind::Workbench => (Cue::HitsWood, Color::srgb_u8(156, 106, 67)),
            Kind::Watchdog => (Cue::Shot(Gun::Nailer), Color::srgb(0.8, 1.6, 1.8)),
            _ => return false,
        };
        cues.write(by(cue));
        effects.jolt(3.0);
        spray(&mut commands, &art, at, Layer::Train, color, 14);
        if thing.kind == Kind::Watchdog {
            let light = Vec3::new(0.5, 0.9, 1.0);
            flash(&mut commands, at, light, 160.0, 2.0, 0.08);
        }
        for (entity, item) in &items {
            if item.id == *id {
                commands.entity(entity).insert(Trembles(0.35));
            }
        }
        false
    });
}
