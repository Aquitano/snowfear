//! Dropping things in, piece by piece: coal into the fire, wood and scrap into what is only drawn so
//! far. A piece counts when it lands.

use bevy::prelude::*;

use crate::{
    art::{Art, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Effects, Say, flash, ring, spray},
    interact::Action,
    iso::{Layer, Nudge, Pos},
    loot::{Chance, drop_loot, loot_look},
    menu::Menu,
    mouse::Aim,
    player::Player,
    rival::Radio,
    run::{Loot, Run, Socket},
    sound::{By, Cue, by},
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
    train::{Cost, Kind, TRAIN_WIDTH, car_start},
};

/// How far a piece can be thrown.
const ARM: f32 = 2.5;
/// Seconds between two pieces while the button stays down, at first and at best.
const SLOWEST: f32 = 0.2;
const FASTEST: f32 = 0.075;
/// The pointer means what is this close to it, whatever else is going on.
const MEANT: f32 = 1.15;

/// What takes pieces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mouth {
    Fire,
    Socket(Socket),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lands {
    In(Mouth),
    /// Into the stores of the train.
    Away,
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

/// What the player could feed now, for the prompt and the outline.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Feeding {
    pub mouth: Option<(Mouth, Vec2)>,
    /// Pieces thrown without letting go.
    streak: u32,
    wait: f32,
}

/// Everything unfinished, and where it is.
fn mouths(run: &Run, fire: Option<Vec2>) -> Vec<(Mouth, Vec2)> {
    let mut mouths: Vec<(Mouth, Vec2)> = fire.map(|at| (Mouth::Fire, at)).into_iter().collect();
    for thing in run.belongings.iter().filter(|thing| !thing.is_lifted) {
        mouths.push((Mouth::Socket(Socket::Thing(thing.id)), thing.tile()));
        if matches!(thing.kind, Kind::Workbench | Kind::Stand) {
            mouths.push((Mouth::Socket(Socket::Job(thing.kind)), thing.tile()));
        }
    }
    let door = Vec2::new(2.0, car_start(run.cars_open) - 1.0);
    mouths.push((Mouth::Socket(Socket::Door), door));
    mouths.retain(|(mouth, _)| match mouth {
        Mouth::Fire => true,
        Mouth::Socket(socket) => run.project(*socket).is_some(),
    });
    mouths
}

fn on_the_way(flying: &Query<&Flying>, mouth: Mouth) -> Cost {
    let mut cost = Cost::default();
    for piece in flying {
        if piece.lands == Lands::In(mouth) {
            match piece.loot {
                Loot::Wood => cost.wood += 1,
                _ => cost.scrap += 1,
            }
        }
    }
    cost
}

/// The next piece something takes, if there is one in the stores. The error is what is missing.
fn next_piece(run: &Run, mouth: Mouth, coming: Cost) -> Result<Loot, Option<&'static str>> {
    match mouth {
        Mouth::Fire if !run.can_stoke() => Err(None),
        Mouth::Fire if run.coal > 0 => Ok(Loot::Coal),
        Mouth::Fire => Err(Some("No coal left.")),
        Mouth::Socket(socket) => {
            let (cost, paid) = run.project(socket).ok_or(None)?;
            let wood = cost.wood.saturating_sub(paid.wood + coming.wood);
            let scrap = cost.scrap.saturating_sub(paid.scrap + coming.scrap);
            match (wood, scrap) {
                (0, 0) => Err(None),
                (1.., _) if run.wood > 0 => Ok(Loot::Wood),
                (_, 1..) if run.scrap > 0 => Ok(Loot::Scrap),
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
    aim: Res<Aim>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut feeding: ResMut<Feeding>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos)>,
    fires: Query<(&Pos, &Action)>,
    strangers: Query<(&Stranger, &Pos)>,
    flying: Query<&Flying>,
) {
    let (mut player, pos) = player.into_inner();
    let fire = fires
        .iter()
        .find(|(_, action)| **action == Action::Stove)
        .map(|(at, _)| at.tile);
    let is_able = player.aboard
        && player.placing.is_none()
        && player.leap.is_none()
        && player.dazed == 0.0
        && !menu.is_open();
    let is_in_danger = strangers
        .iter()
        .any(|(other, at)| other.is_awake() && other.aboard && at.tile.distance(pos.tile) < 5.0);
    let mouth = mouths(&run, fire)
        .into_iter()
        .filter(|_| is_able)
        .filter(|(_, at)| at.distance(pos.tile) < ARM)
        .filter_map(|(mouth, at)| {
            let from_pointer = aim.at.map(|aim| aim.distance(at));
            let is_meant = from_pointer.is_some_and(|away| away < MEANT);
            let ahead = (at - pos.tile).normalize_or_zero().dot(player.facing);
            let score = from_pointer.unwrap_or(at.distance(pos.tile) - ahead);
            // In a fight the click is for the fight.
            (is_meant || !is_in_danger && ahead > 0.1).then_some((mouth, at, score))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(mouth, at, _)| (mouth, at));
    feeding.mouth = mouth;
    feeding.wait = (feeding.wait - time.delta_secs()).max(0.0);
    let click = controls.of(Button::Fire);
    if !click.held {
        feeding.streak = 0;
        feeding.wait = 0.0;
        return;
    }
    // A click that began with something else stays with it.
    if player.busy || !click.just && feeding.streak == 0 {
        return;
    }
    player.busy = feeding.streak > 0 || mouth.is_some();
    let Some((mouth, at)) = mouth.filter(|_| feeding.wait == 0.0) else {
        return;
    };
    let coming = on_the_way(&flying, mouth);
    let loot = match next_piece(&run, mouth, coming) {
        Ok(loot) => loot,
        Err(missing) => {
            if click.just
                && let Some(missing) = missing
            {
                cues.write(by(Cue::MenuRefuse));
                say.write(Say::new(missing));
            }
            return;
        }
    };
    if let Some(stock) = run.stock(loot) {
        *stock -= 1;
    }
    let share = match mouth {
        Mouth::Fire => run.heat / 100.0,
        Mouth::Socket(socket) => run.project(socket).map_or(1.0, |(cost, paid)| {
            let whole = (cost.wood + cost.scrap) as f32;
            (paid.wood + paid.scrap + coming.wood + coming.scrap + 1) as f32 / whole
        }),
    };
    let height = match mouth {
        Mouth::Fire => 10.0,
        Mouth::Socket(Socket::Job(_)) => 24.0,
        Mouth::Socket(_) => 8.0,
    };
    let to = match mouth {
        Mouth::Fire => at + Vec2::new(0.0, 0.5),
        _ => at,
    };
    throw(
        &mut commands,
        &art,
        Flying {
            loot,
            from: Pos {
                tile: pos.tile + player.facing * 0.3,
                height: pos.height + 18.0,
            },
            to: Pos {
                tile: to,
                height: FLOOR + height,
            },
            at: 0.0,
            seconds: 0.17,
            lands: Lands::In(mouth),
            pitch: 0.75 + 0.6 * share,
        },
    );
    player.facing = (at - pos.tile).normalize_or(player.facing);
    feeding.streak += 1;
    feeding.wait = (SLOWEST - feeding.streak as f32 * 0.018).max(FASTEST);
}

/// Something is finished.
#[derive(Message, Clone, Copy)]
pub struct Finished(pub Socket);

pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    mut finished: MessageWriter<Finished>,
    mut flying: Query<(Entity, &mut Flying, &mut Pos)>,
) {
    for (entity, mut piece, mut pos) in &mut flying {
        piece.at += time.delta_secs() / piece.seconds;
        let share = piece.at.min(1.0);
        let arc = (share * std::f32::consts::PI).sin() * 16.0;
        *pos = Pos {
            tile: piece.from.tile.lerp(piece.to.tile, share),
            height: piece.from.height.lerp(piece.to.height, share) + arc,
        };
        if share < 1.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let at = piece.to;
        match piece.lands {
            Lands::Away => {
                if let Some(stock) = run.stock(piece.loot) {
                    *stock += 1;
                }
                cues.write(By(Cue::Counted, piece.pitch));
            }
            Lands::In(Mouth::Fire) => {
                run.stoke();
                cues.write(By(Cue::Stoked, piece.pitch));
                effects.jolt(1.0);
                let hot = Color::srgb(1.0, 0.6, 0.2);
                spray(&mut commands, &art, at, Layer::Train, hot, 7);
                let glow = Vec3::new(1.0, 0.5, 0.2);
                flash(&mut commands, at, glow, 130.0, 0.9, 0.12);
            }
            Lands::In(Mouth::Socket(socket)) => {
                if run.project(socket).is_none() {
                    // Somebody has broken it in the meantime.
                    if let Some(stock) = run.stock(piece.loot) {
                        *stock += 1;
                    }
                    continue;
                }
                let is_done = run.pay(socket, piece.loot);
                cues.write(By(Cue::DroppedIn, piece.pitch));
                effects.jolt(1.2);
                let dust = Color::srgb(0.55, 0.85, 1.4);
                spray(&mut commands, &art, at, Layer::Train, dust, 4);
                if is_done {
                    finished.write(Finished(socket));
                }
            }
        }
    }
}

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
) {
    for Finished(socket) in finished.read() {
        let mut embers = 2;
        let at = match *socket {
            Socket::Thing(id) => {
                let Some(thing) = run.belonging(id).copied() else {
                    continue;
                };
                let make = thing.kind.make();
                banner.show(make.title, make.about);
                if thing.kind == Kind::Press && !run.has_made_any_round() {
                    run.rounds += 12;
                }
                if thing.kind == Kind::Press {
                    run.plan(Kind::Stand);
                    run.know_a_part();
                }
                radio.write(Radio::Built(thing.kind));
                thing.place.pos(thing.kind)
            }
            Socket::Job(bench) => {
                let Some(job) = run.job_mut(bench).take() else {
                    continue;
                };
                run.finish_recipe(job.recipe);
                banner.show(job.recipe.name(), job.recipe.about());
                if job.recipe.gun().is_some() {
                    embers = 3;
                    run.rounds += 24;
                    radio.write(Radio::Armed);
                }
                run.belongings
                    .iter()
                    .find(|thing| thing.kind == bench)
                    .map_or(Pos::default(), |thing| thing.place.pos(bench))
            }
            Socket::Door => {
                run.cars_open += 1;
                run.door_paid = Cost::default();
                run.lessons += 1;
                embers = 4;
                cues.write(by(Cue::CarOpens));
                let start = car_start(run.cars_open - 1);
                let inside = Vec2::new(2.0, start + 4.0);
                for loot in [Loot::Scrap, Loot::Scrap, Loot::Coal, Loot::Coal, Loot::Wood] {
                    drop_loot(&mut commands, &art, &mut chance, loot, inside, None);
                }
                if run.cars_open == 2 {
                    banner.show("Car 2", "The last crew left something here.");
                    if run.still_out_there().contains(&Kind::Radio) {
                        run.unpacked.push(Kind::Radio);
                    }
                } else {
                    banner.warn("Car 3", "This door was locked from outside.");
                    for loot in [Loot::Ember; 8] {
                        drop_loot(&mut commands, &art, &mut chance, loot, inside, None);
                    }
                    let tile = Vec2::new(2.0, start + 6.5);
                    let brute = new_stranger(Breed::Brute, true);
                    spawn_stranger(&mut commands, &art, tile, FLOOR, brute);
                }
                Pos::new(2.0, start - 1.0, FLOOR)
            }
        };
        cues.write(by(Cue::Boom));
        effects.jolt(9.0);
        effects.freeze(4);
        let warm = Color::srgb(1.0, 0.82, 0.5);
        ring(&mut commands, &art, at, Layer::Train, warm, 2.2);
        spray(&mut commands, &art, at, Layer::Train, warm, 44);
        flash(
            &mut commands,
            at,
            Vec3::new(1.0, 0.8, 0.5),
            230.0,
            2.6,
            0.22,
        );
        let beside = Vec2::new(at.tile.x.clamp(0.8, TRAIN_WIDTH - 0.8), at.tile.y);
        for _ in 0..embers {
            drop_loot(&mut commands, &art, &mut chance, Loot::Ember, beside, None);
        }
    }
}

impl Run {
    fn has_made_any_round(&self) -> bool {
        self.rounds > 30
    }

    /// With the first press comes the first idea of what to do with a gun.
    fn know_a_part(&mut self) {
        use crate::learn::Recipe;
        for recipe in [Recipe::Drum, Recipe::Barrel] {
            if !self.known.contains(&recipe) {
                self.known.push(recipe);
            }
        }
    }
}
