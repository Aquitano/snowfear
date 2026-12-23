//! What the player can do with the thing in front of them.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    effects::{Effects, Particle, Say, spray},
    furnish::why_not,
    gear::Gear,
    ground::Ground,
    haunt::{Disguise, Haunt, Intruder},
    iso::{Layer, Nudge, Pos, by_place},
    journey::{Blackout, Motion},
    menu::{MenuKind, Menus},
    mouse::Mouse,
    player::{Dropped, Mate, Player, Stance, other_than, swing_reaches},
    room::Item,
    run::{Destination, Journey, Loot, NAMES, PER_LOAD, Run},
    sledge::Sledge,
    sound::{By, Cue},
    stops::{Container, ContainerKind, StuckDoor},
    strangers::Stranger,
    train::{DOOR_Y, TRAIN_WIDTH},
};

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Action {
    Stove,
    RouteTable,
    Bunk,
    Workbench,
    PloughLever,
    CarDoor(usize),
    StepOut,
    Board,
    Belonging,
    /// A hollow place in the wall.
    Hollow,
    Search,
    StuckDoor,
    PickUp,
    Smash,
    Guest,
    Gift,
    /// Take or let go of a rope.
    Sledge,
    /// The other player, down in the snow.
    HelpUp,
}

/// What a player is about to use.
#[derive(Component, Default, Clone)]
pub struct Target {
    pub entity: Option<Entity>,
    pub action: Option<Action>,
    /// What lies there, if it can be picked up.
    pub loot: Option<Loot>,
    /// Whose it is, if it is one of the things in the train.
    pub owner: Option<usize>,
    /// Which of them it is.
    pub thing: Option<u32>,
    /// Progress of something that takes a moment, 0 to 1, and the button that does it.
    pub held: f32,
    pub held_by: Option<Button>,
    /// The key went down on this target. Holding on after one thing breaks does not break the next.
    pressed_here: bool,
}

impl Target {
    pub fn new(entity: Entity, action: Action, loot: Option<Loot>) -> Self {
        Self {
            entity: Some(entity),
            action: Some(action),
            loot,
            ..default()
        }
    }
}

pub const REACH: f32 = 1.55;
const SEARCH_SECONDS: f32 = 0.35;
const PRY_SECONDS: f32 = 1.4;
const DESTROY_SECONDS: f32 = 0.8;

pub struct Prompt {
    pub button: Button,
    pub label: String,
    /// The key has to stay down for a moment.
    pub is_held: bool,
    /// Pressing it only gets a refusal for now.
    pub is_refused: bool,
}

impl Prompt {
    fn press(button: Button, label: impl Into<String>) -> Self {
        Self {
            button,
            label: label.into(),
            is_held: false,
            is_refused: false,
        }
    }

    fn hold(button: Button, label: impl Into<String>) -> Self {
        Self {
            is_held: true,
            ..Self::press(button, label)
        }
    }

    fn refused(button: Button, label: impl Into<String>) -> Self {
        Self {
            is_refused: true,
            ..Self::press(button, label)
        }
    }
}

/// Everything the player can do with the target right now. Each key does what it says in the next step.
pub fn prompts(target: &Target, run: &Run, player: &Player, mate: Option<Mate>) -> Vec<Prompt> {
    let can_furnish = player.aboard && player.is_up() && player.dazed == 0.0;
    let Some(action) = target.action else {
        // Something to do with empty hands on the way.
        let is_idle = can_furnish && !player.is_threatened && !player.resting;
        return match is_idle {
            true => vec![Prompt::press(Button::Build, "Build")],
            false => Vec::new(),
        };
    };
    let has_no_hand_free = match action {
        Action::Smash => player.swing > 0.0,
        // A page closes at once in the hands of someone who staggers.
        Action::RouteTable | Action::Workbench => player.dazed > 0.0,
        Action::Hollow => player.is_threatened,
        _ => false,
    };
    if player.held || has_no_hand_free {
        return Vec::new();
    }
    let person = &run.crew[player.who];
    let use_key = Button::Use;
    let mend = |what: &str, cost: u32| {
        if run.scrap >= cost {
            Prompt::press(use_key, format!("Repair {what} ({cost} scrap)"))
        } else {
            let have = run.scrap;
            Prompt::refused(use_key, format!("Repair {what} ({have}/{cost} scrap)"))
        }
    };
    let first = match action {
        Action::Stove => match stove_work(run, player.who, target.thing) {
            Some(StoveWork::Wound) => Prompt::hold(use_key, "Burn the wound shut"),
            Some(StoveWork::Rake) => Prompt::hold(use_key, "Rake out the fire"),
            None => Prompt::press(use_key, "Check stove"),
        },
        Action::Hollow => Prompt::hold(Button::Hit, "Break the wall open"),
        Action::RouteTable if matches!(run.journey, Journey::Leg { .. }) => {
            Prompt::refused(use_key, "Route set")
        }
        Action::RouteTable => Prompt::press(use_key, "Set route"),
        Action::Bunk => match keeps_awake(run) {
            None => match mate {
                Some(mate) if player.resting => {
                    Prompt::refused(use_key, format!("Waiting for {}", mate.name()))
                }
                Some(mate) if mate.resting => {
                    Prompt::press(use_key, format!("Sleep. {} is waiting", mate.name()))
                }
                _ => Prompt::press(use_key, "Sleep"),
            },
            Some(refusal) => Prompt::refused(use_key, format!("Sleep. {}", refusal.short)),
        },
        Action::Workbench => Prompt::press(use_key, "Open workbench"),
        Action::PloughLever if run.plough => Prompt::press(use_key, "Use plough"),
        Action::PloughLever => mend("plough", run.plough_scrap()),
        Action::CarDoor(_) => {
            let left = run.door_still_takes();
            let label = match (left.wood, left.scrap) {
                (wood, 0) => format!("Thaw the door ({wood} wood)"),
                (0, scrap) => format!("Thaw the door ({scrap} scrap)"),
                (wood, scrap) => format!("Thaw the door ({wood} wood, {scrap} scrap)"),
            };
            if left.wood.min(run.wood) + left.scrap.min(run.scrap) > 0 {
                Prompt::press(use_key, label)
            } else {
                Prompt::refused(use_key, label)
            }
        }
        Action::StepOut if matches!(run.journey, Journey::Docked(_)) => {
            Prompt::press(use_key, "Step outside")
        }
        Action::StepOut => Prompt::refused(use_key, "Train is moving"),
        Action::Board if !player.is_up() => Prompt::press(use_key, "Board"),
        Action::Board
            if run.is_stranded(&person.bag)
                && mate.is_none_or(|mate| mate.aboard || mate.stance == Stance::Lost) =>
        {
            Prompt::press(use_key, "Board. Too little coal to leave")
        }
        Action::Board => {
            let go = if person.bag.is_empty() {
                "Board"
            } else {
                "Unload"
            };
            let then = match mate {
                Some(mate) if mate.stance == Stance::Lost => {
                    format!("leave {} behind", mate.name())
                }
                Some(mate) if !mate.aboard => format!("wait for {}", mate.name()),
                _ => "leave".into(),
            };
            Prompt::press(use_key, format!("{go} and {then}"))
        }
        Action::Belonging => Prompt::press(
            use_key,
            match target.owner {
                Some(owner) if run.is_together() && owner != player.who => {
                    format!("Inspect {}'s", NAMES[owner])
                }
                Some(_) if run.is_together() => "Inspect yours".into(),
                _ => "Inspect".into(),
            },
        ),
        Action::Search if person.is_bag_full() => Prompt::press(use_key, "Search. Bag full"),
        Action::Search => Prompt::press(use_key, "Search"),
        Action::StuckDoor if run.has_bar => Prompt::hold(use_key, "Pry open"),
        Action::StuckDoor => Prompt::press(use_key, "Try door"),
        Action::PickUp => {
            let name = target.loot.map_or("it".into(), Loot::name);
            let goes_in_the_bag = target.loot.is_some_and(|loot| loot.gear().is_none());
            if goes_in_the_bag && person.is_bag_full() {
                let key = Button::Drop.name();
                Prompt::refused(use_key, format!("Bag full. {key} drops"))
            } else {
                Prompt::press(use_key, format!("Take {name}"))
            }
        }
        Action::Smash => Prompt::press(Button::Hit, "Smash"),
        Action::Guest => Prompt::press(use_key, "Talk"),
        Action::Gift => Prompt::press(use_key, "Take"),
        Action::Sledge if player.rope.is_some() => Prompt::press(use_key, "Drop rope"),
        Action::Sledge => Prompt::press(use_key, "Take rope"),
        Action::HelpUp => {
            let name = mate.map_or("them", |mate| mate.name());
            Prompt::hold(use_key, format!("Pull up {name}"))
        }
    };
    let mut prompts = vec![first];
    if action == Action::Belonging && run.may_destroy() {
        if person.count(Gear::Flare) > 0 {
            prompts.push(Prompt::hold(Button::Gear(Gear::Flare), "Burn"));
        }
        prompts.push(Prompt::hold(Button::Hit, "Smash"));
    }
    if target.thing.is_some() && can_furnish && !player.is_threatened {
        prompts.push(Prompt::press(Button::Build, "Move"));
    }
    if action == Action::Guest {
        let offer = run.guest_offer();
        prompts.extend(offer.map(|offer| Prompt::hold(use_key, offer)));
    }
    prompts
}

/// Something urgent that a stove is good for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoveWork {
    Wound,
    Rake,
}

pub fn stove_work(run: &Run, who: usize, stove: Option<u32>) -> Option<StoveWork> {
    if run.crew[who].is_wounded {
        return Some(StoveWork::Wound);
    }
    stove
        .is_some_and(|stove| run.is_burning_wrong(stove))
        .then_some(StoveWork::Rake)
}

/// What the keys do while somebody holds something up.
pub fn placing_prompts(run: &Run, player: &Player, tile: Vec2, over: Option<Vec2>) -> Vec<Prompt> {
    let Some((placing, kind)) = player
        .placing
        .and_then(|placing| Some((placing, placing.kind(run)?)))
    else {
        return Vec::new();
    };
    let place = placing.place(kind, player, tile, over);
    let mut prompts = vec![match why_not(run, placing, kind, place, tile, &[tile]) {
        None => Prompt::press(Button::Use, format!("Place {}", kind.make().name)),
        Some(reason) => Prompt::refused(Button::Use, reason),
    }];
    if !kind.make().on_the_wall {
        prompts.push(Prompt::press(Button::Turn, "Turn"));
    }
    prompts.push(Prompt::press(Button::Drop, "Cancel"));
    prompts
}

struct Refusal {
    short: &'static str,
    line: &'static str,
}

/// Why the player cannot sleep now.
fn keeps_awake(run: &Run) -> Option<Refusal> {
    let refuse = |short, line| Some(Refusal { short, line });
    match run.journey {
        _ if matches!(run.intruder, Some(Intruder::Loose { .. })) => refuse("not now", "Not now."),
        Journey::Leg {
            to: Destination::Gap,
            ..
        } => refuse("not on this stretch", "Not on this stretch."),
        Journey::Leg { left, .. } if left > 14.0 => None,
        Journey::Leg { .. } => refuse("nearly there", "Nearly there."),
        Journey::Rolling => refuse("set a course first", "Set a route first."),
        Journey::Docked(_) => refuse("not at a stop", "Train is stopped."),
    }
}

/// Whether a thing is on the player's side of the wall and still good for something.
pub fn is_on_offer(action: Action, at: Vec2, aboard: bool, run: &Run, is_fighting: bool) -> bool {
    let is_done = matches!(action, Action::CarDoor(car) if car < run.cars_open);
    let can_wait = matches!(action, Action::Belonging | Action::Guest | Action::Hollow);
    (at.x < TRAIN_WIDTH) == aboard && !is_done && !(is_fighting && can_wait)
}

pub fn reaches(action: Action, from: Vec2, facing: Vec2, at: Vec2) -> bool {
    match action {
        Action::Smash => swing_reaches(from, facing, at),
        _ => from.distance(at) < REACH,
    }
}

pub fn pick_target(
    menu: Res<Menus>,
    mouse: Res<Mouse>,
    run: Res<Run>,
    mut players: Query<(Entity, &Player, &Pos, &mut Target)>,
    strangers: Query<&Stranger>,
    options: Query<(Entity, &Pos, &Action)>,
    dropped: Query<&Dropped>,
    items: Query<&Item>,
) {
    for (own, player, pos, mut target) in &mut players {
        let fighting = strangers
            .iter()
            .any(|stranger| stranger.aboard && player.aboard);
        let best = options
            .iter()
            .filter(|(entity, at, action)| {
                let able = match player.stance {
                    Stance::Up => player.rope.is_none_or(|sledge| sledge == *entity),
                    Stance::Down { .. } => **action == Action::Board,
                    Stance::Lost => false,
                };
                *entity != own
                    && able
                    && !menu.holds(player.who)
                    && player.placing.is_none()
                    && mouse.pick.is_none_or(|pick| pick == *entity)
                    && is_on_offer(**action, at.tile, player.aboard, &run, fighting)
            })
            .filter_map(|(entity, at, action)| {
                let away = at.tile - pos.tile;
                let ahead = away.normalize_or_zero().dot(player.facing);
                // The player turns to what the mouse picks before anything happens to it.
                let facing = if mouse.pick.is_some() {
                    away.normalize_or(player.facing)
                } else {
                    player.facing
                };
                // The end of the rope is in the hand, however far the sledge is.
                let holds_it = *action == Action::Sledge && player.rope.is_some();
                let in_reach = holds_it || reaches(*action, pos.tile, facing, at.tile);
                let rank = match action {
                    // Someone in the snow comes before everything lying next to them.
                    Action::HelpUp => 0,
                    // The things lying around and the passenger do not take the key from the fixture
                    // or door behind them.
                    Action::Belonging | Action::Guest | Action::Hollow => 2,
                    _ if ahead > 0.5 => 1,
                    _ => 2,
                };
                // A person beside a thing does not take the key from it.
                let steps_back = if *action == Action::Guest { 0.35 } else { 0.0 };
                let score = away.length() - ahead * 0.45 + steps_back;
                let loot = dropped.get(entity).map(|dropped| dropped.0).ok();
                in_reach.then_some((entity, *action, (rank, score), at, loot))
            })
            .min_by(|(_, a, by_a, at_a, loot_a), (_, b, by_b, at_b, loot_b)| {
                (by_a.0.cmp(&by_b.0))
                    .then(by_a.1.total_cmp(&by_b.1))
                    // Several things can lie on the same spot.
                    .then(by_place(at_a, at_b))
                    .then((a, loot_a).cmp(&(b, loot_b)))
            });
        let entity = best.map(|(entity, ..)| entity);
        if entity != target.entity {
            target.held = 0.0;
            target.pressed_here = false;
        }
        target.loot = best.and_then(|(.., loot)| loot);
        let item = entity.and_then(|entity| items.get(entity).ok());
        target.thing = item.map(|item| item.id);
        target.owner = item
            .and_then(|item| run.belonging(item.id))
            .map(|thing| thing.owner);
        target.entity = entity;
        target.action = best.map(|(_, action, ..)| action);
    }
}

/// Fixtures and doors of the train, and the doorstep.
pub fn act_on_train(
    mut menu: ResMut<Menus>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut blackout: ResMut<Blackout>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    ground: Res<Ground>,
    mut players: Query<(&mut Player, &mut Pos, &Controls, &Target)>,
    strangers: Query<(&Stranger, &Pos), Without<Player>>,
) {
    // What the first player does here must already count for the second.
    let mut crew: Vec<Mate> = players
        .iter()
        .map(|(player, pos, ..)| Mate::of(player, pos))
        .collect();
    for (mut player, mut pos, controls, target) in &mut players {
        let who = player.who;
        let busy = menu.holds(who) || blackout.is_running() || player.held;
        if !controls.grab.just || busy || player.placing.is_some() {
            continue;
        }
        let mate = other_than(&crew, who);
        let mut tell = |line: &str| {
            say.write(Say::to(who, line));
        };
        match target.action {
            Some(Action::Stove) => match stove_work(&run, who, target.thing) {
                Some(StoveWork::Rake) => {
                    tell("The flame is the wrong colour. Something is eating.")
                }
                Some(StoveWork::Wound) => {}
                None => tell(&format!("Burning well. {} coal left.", run.coal)),
            },
            Some(Action::RouteTable) => match run.journey {
                Journey::Leg { .. } => tell("Route set. No turning back."),
                _ => {
                    menu.0[who].open(MenuKind::Routes);
                    cues.write(By(who, Cue::MenuOpen));
                }
            },
            Some(Action::Workbench) => {
                menu.0[who].open(MenuKind::Bench);
                cues.write(By(who, Cue::MenuOpen));
            }
            Some(Action::Bunk) => match (
                keeps_awake(&run),
                mate.filter(|mate| mate.stance != Stance::Lost),
            ) {
                (Some(refusal), _) => tell(refusal.line),
                (None, Some(mate)) if !mate.resting => {
                    player.resting = true;
                    tell(&format!("Waiting for {}.", mate.name()));
                    say.write(Say::to(
                        mate.who,
                        format!("{} is waiting at the bunk.", NAMES[who]),
                    ));
                }
                (None, _) => blackout.start(),
            },
            Some(Action::PloughLever) if run.plough => tell("The plough is ready."),
            Some(Action::PloughLever) if run.scrap >= run.plough_scrap() => {
                run.scrap -= run.plough_scrap();
                run.plough = true;
                cues.write(By(who, Cue::Repair));
                say.write(Say::new("The plough drops. The south line is open."));
            }
            Some(Action::PloughLever) => tell("The plough linkage is broken."),
            // The other one opened it a moment ago.
            Some(Action::CarDoor(car)) if car < run.cars_open => {}
            Some(Action::CarDoor(_)) => {
                let brought = run.wood + run.scrap;
                if run.work_on_door() {
                    cues.write(By(who, Cue::CarOpens));
                    say.write(Say::new(if run.cars_open == 2 {
                        "The ice lets go. Freezing in there, and the radio is still on."
                    } else {
                        "The ice lets go. It is colder in there than outside."
                    }));
                } else if run.wood + run.scrap < brought {
                    cues.write(By(who, Cue::Repair));
                    let left = run.door_still_takes();
                    tell(&match (left.wood, left.scrap) {
                        (wood, 0) => format!("The ice cracks. {wood} wood to go."),
                        (0, scrap) => format!("The ice cracks. {scrap} scrap to go."),
                        (wood, scrap) => {
                            format!("The ice cracks. {wood} wood, {scrap} scrap to go.")
                        }
                    });
                } else {
                    tell("Frozen shut. It takes a fire and something to pry with.");
                }
            }
            Some(Action::StepOut) if matches!(run.journey, Journey::Docked(_)) => {
                player.aboard = false;
                cues.write(By(who, Cue::StepOut));
                player.facing = Vec2::X;
                // Two people do not land on the same spot.
                pos.tile = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y + who as f32 * 0.5);
            }
            Some(Action::StepOut) if ground.stop.is_some() => tell("The train is moving."),
            Some(Action::StepOut) => tell("Nothing but snow out there."),
            Some(Action::Board) => {
                motion.followed |= strangers.iter().any(|(stranger, at)| {
                    stranger.is_hunting() && at.tile.distance(pos.tile) < 7.0
                });
                let brought = what_is_in(&run.crew[who].bag);
                let waiting = mate.filter(|mate| !mate.aboard && mate.stance != Stance::Lost);
                tell(&match (brought, waiting) {
                    (None, None) => "Back aboard, empty-handed.".into(),
                    (Some(brought), None) => format!("Back aboard. {brought}."),
                    (None, Some(mate)) => {
                        format!("Waiting for {}.", mate.name())
                    }
                    (Some(brought), Some(mate)) => {
                        format!("{brought}. Waiting for {}.", mate.name())
                    }
                });
                run.unload_bag(who);
                cues.write(By(who, Cue::StepIn));
                let inside = Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y);
                player.climb_in(&mut pos, inside, Vec2::NEG_X);
            }
            _ => {}
        }
        if let Some(own) = crew.iter_mut().find(|mate| mate.who == who) {
            *own = Mate::of(&player, &pos);
        }
    }
}

fn what_is_in(bag: &[Loot]) -> Option<String> {
    let count = |loot: Loot| bag.iter().filter(|other| **other == loot).count();
    let mut lines = Vec::new();
    for (loot, what) in [
        (Loot::Wood, "wood"),
        (Loot::Coal, "coal"),
        (Loot::Scrap, "scrap"),
    ] {
        if count(loot) > 0 {
            lines.push(format!("{} {what}", count(loot) as u32 * PER_LOAD));
        }
    }
    let finds = bag.iter().filter(|loot| matches!(loot, Loot::Find(_)));
    lines.extend(finds.map(|loot| loot.name()));
    (!bag.is_empty()).then(|| lines.join(", "))
}

pub fn act_outside(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menus>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&mut Player, &Controls, &mut Target)>,
    mut containers: Query<(&mut Container, &Pos)>,
    doors: Query<(&StuckDoor, &Pos)>,
    dropped: Query<&Dropped>,
    sledges: Query<&Sledge>,
) {
    // One press is enough for a search, which goes on while the player stays close.
    let goes_on = |target: &Target| target.action == Some(Action::Search) && target.held > 0.0;
    let working: Vec<Entity> = players
        .iter()
        .filter(|(_, controls, target)| controls.grab.held || goes_on(target))
        .filter_map(|(.., target)| target.entity)
        .collect();
    // Things are gone only after this system, and the second player must not get them again.
    let mut used = Vec::new();
    for (mut player, controls, mut target) in &mut players {
        let (Some(entity), Some(action)) = (target.entity, target.action) else {
            continue;
        };
        let who = player.who;
        if menu.holds(who) || player.held || used.contains(&entity) {
            continue;
        }
        let seconds = match action {
            Action::Search => SEARCH_SECONDS,
            Action::StuckDoor if run.has_bar => PRY_SECONDS,
            Action::StuckDoor => {
                if controls.grab.just {
                    cues.write(By(who, Cue::DoorStuck));
                    say.write(Say::to(who, "Jammed. Find a pry bar."));
                }
                continue;
            }
            Action::Sledge => {
                if controls.grab.just {
                    cues.write(By(who, Cue::PickUp));
                    player.rope = match player.rope {
                        Some(_) => None,
                        None => sledges.contains(entity).then_some(entity),
                    };
                }
                continue;
            }
            Action::PickUp => 0.0,
            _ => continue,
        };
        if !controls.grab.held && !goes_on(&target) {
            target.held = 0.0;
            continue;
        }
        if seconds == 0.0 && !controls.grab.just {
            continue;
        }
        // Two people at the same door are twice as fast. Stiff hands are slower.
        let hands = working.iter().filter(|other| **other == entity).count() as f32;
        let clumsy = 1.0 + 0.4 * run.crew[who].stiffness();
        target.held_by = Some(Button::Use);
        target.held += hands * time.delta_secs() / (seconds * clumsy).max(0.001);
        if target.held < 1.0 {
            continue;
        }
        target.held = 0.0;
        match action {
            Action::PickUp => {
                if let Ok(Dropped(loot)) = dropped.get(entity) {
                    if !run.crew[who].take(*loot) {
                        let key = Button::Drop.name();
                        let line = format!("Bag full. {key} drops something.");
                        say.write(Say::to(who, line));
                        continue;
                    }
                    cues.write(By(who, Cue::PickUp));
                    used.push(entity);
                    commands.entity(entity).despawn();
                }
            }
            Action::Search => {
                let Ok((mut container, _)) = containers.get_mut(entity) else {
                    continue;
                };
                if container.kind == ContainerKind::BarLocker && !run.has_bar {
                    run.has_bar = true;
                    cues.write(By(who, Cue::Found));
                    say.write(Say::new(if run.is_together() {
                        "Two pry bars, one each. They open doors and hit hard."
                    } else {
                        "A pry bar. It opens doors and hits hard."
                    }));
                } else if let Some(loot) = container.loot {
                    if !run.crew[who].take(loot) {
                        say.write(Say::to(
                            who,
                            format!("Bag full. You leave {}.", loot.name()),
                        ));
                        continue;
                    }
                    cues.write(By(who, Cue::Found));
                    container.loot = None;
                    let line = match loot.gear() {
                        Some(gear) => format!(
                            "You take {}. {} lights it.",
                            loot.name(),
                            Button::Gear(gear).name()
                        ),
                        None if loot.is_from_last_train(&run) => {
                            run.from_last_train = None;
                            format!("You take {}. You have owned it before.", loot.name())
                        }
                        None => format!("You take {}.", loot.name()),
                    };
                    say.write(Say::to(who, line));
                } else {
                    cues.write(By(who, Cue::Empty));
                    say.write(Say::to(who, "Empty."));
                }
                used.push(entity);
                let emptied = match container.kind {
                    ContainerKind::CoalHeap
                    | ContainerKind::ScrapPile
                    | ContainerKind::WoodPile => Look::Leavings,
                    _ => Look::Locker { open: true },
                };
                commands
                    .entity(entity)
                    .remove::<Action>()
                    .insert(art.sprite(emptied));
            }
            Action::StuckDoor => {
                if let Ok((door, at)) = doors.get(entity) {
                    run.storeroom_open = true;
                    cues.write(By(who, Cue::DoorGives));
                    used.push(entity);
                    ground.outside_blocked.remove(&door.cell);
                    commands.entity(entity).despawn();
                    spray(
                        &mut commands,
                        &art,
                        *at,
                        Layer::NearSide,
                        Color::srgb_u8(143, 42, 47),
                        20,
                    );
                    effects.jolt(who, 4.0);
                    say.write(Say::new("The door gives."));
                }
            }
            _ => {}
        }
    }
}

/// Looking at belongings, and getting rid of them.
pub fn act_on_belongings(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menus>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&Player, &Controls, &mut Target)>,
    items: Query<(&Item, &Pos)>,
) {
    let mut used = Vec::new();
    for (player, controls, mut target) in &mut players {
        let who = player.who;
        let Some(entity) = target.entity.filter(|entity| !used.contains(entity)) else {
            continue;
        };
        let Ok((item, pos)) = items.get(entity) else {
            continue;
        };
        if menu.holds(who) {
            continue;
        }
        let Some(&thing) = run.belonging(item.id) else {
            continue;
        };
        let make = item.kind.make();
        let owner = thing.owner;
        let name = make.name;
        if controls.grab.just && item.kind.action() == Action::Belonging {
            let line = if owner != who {
                format!(
                    "{0}'s {name}. Only {0} can tell if it is wrong.",
                    NAMES[owner]
                )
            } else {
                let mark = make.marks.get(thing.mark);
                match mark {
                    _ if run.is_frozen(thing.id) => {
                        "It is colder than the window. The stove might help.".into()
                    }
                    Some((_, wrong)) if item.fake => (*wrong).into(),
                    Some((note, _)) => (*note).into(),
                    None => format!("Your {name}."),
                }
            };
            cues.write(By(who, Cue::LookAt));
            say.write(Say::to(who, line));
        }
        if !run.may_destroy() || item.kind.action() != Action::Belonging {
            continue;
        }
        let flare = controls.gear[Gear::Flare as usize];
        let burning = flare.held && run.crew[who].count(Gear::Flare) > 0;
        target.pressed_here |= flare.just || controls.hit.just;
        if !target.pressed_here || !burning && !controls.hit.held {
            target.held = 0.0;
            continue;
        }
        target.held_by = Some(if burning {
            Button::Gear(Gear::Flare)
        } else {
            Button::Hit
        });
        target.held += time.delta_secs() / DESTROY_SECONDS;
        if target.held < 1.0 {
            continue;
        }
        target.held = 0.0;
        target.pressed_here = false;
        used.push(entity);
        effects.jolt(who, 3.0);
        let color = if burning {
            *run.crew[who].count_mut(Gear::Flare) -= 1;
            Color::srgb_u8(255, 154, 80)
        } else {
            Color::srgb_u8(156, 106, 67)
        };
        spray(&mut commands, &art, *pos, Layer::Train, color, 26);
        let disguise = run.copy_of(thing.id).filter(|_| item.fake);
        let whose = if run.is_together() {
            format!("{}'s", NAMES[owner])
        } else {
            "your".into()
        };
        let line = match (disguise, burning) {
            (Some(disguise), true) => {
                run.drive_out();
                cues.write(By(who, Cue::CopyBurns));
                leave_scorch(&mut commands, &art, *pos);
                let left = match disguise {
                    Disguise::Double(_) => format!("One {name} left."),
                    Disguise::Swap if run.is_together() => {
                        format!("{whose} {name} was behind the stove.")
                    }
                    Disguise::Swap => format!("Your {name} was behind the stove."),
                };
                format!("It screams and runs. {left}")
            }
            (Some(_), false) => {
                run.flush_out();
                cues.write(By(who, Cue::CopyRises));
                format!("The {name} moves.")
            }
            (None, _) => {
                // Whatever sat in it is out now.
                if run.is_frozen(thing.id) || run.copy_of(thing.id).is_some() {
                    run.flush_out();
                }
                run.belongings.retain(|other| other.id != thing.id);
                cues.write(By(who, Cue::LostBelonging));
                for person in 0..run.crew.len() {
                    run.warm(person, 0.0);
                }
                if burning {
                    leave_scorch(&mut commands, &art, *pos);
                }
                format!("It was {whose} {name}. The train is colder now.")
            }
        };
        say.write(Say::new(line));
    }
}

/// Breaking open the place where the wet prints end.
pub fn break_the_wall(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menus>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&Player, &Controls, &mut Target)>,
) {
    for (player, controls, mut target) in &mut players {
        let Some(Haunt::Wall { cell }) = run.haunt() else {
            return;
        };
        let who = player.who;
        if target.action != Some(Action::Hollow) || menu.holds(who) {
            continue;
        }
        if controls.grab.just {
            cues.write(By(who, Cue::LookAt));
            say.write(Say::to(who, "Wet prints. They stop at the wall."));
        }
        target.pressed_here |= controls.hit.just;
        if !target.pressed_here || !controls.hit.held {
            target.held = 0.0;
            continue;
        }
        target.held_by = Some(Button::Hit);
        target.held += time.delta_secs() / DESTROY_SECONDS;
        if target.held < 1.0 {
            continue;
        }
        target.held = 0.0;
        target.pressed_here = false;
        run.flush_out();
        effects.jolt(who, 5.0);
        cues.write(By(who, Cue::DoorGives));
        say.write(Say::new("Your wood is in there. So is something else."));
        let at = Pos::new(cell.x as f32 + 0.5, cell.y as f32 + 0.5, FLOOR);
        let splinters = Color::srgb_u8(156, 126, 97);
        spray(&mut commands, &art, at, Layer::Train, splinters, 34);
    }
}

fn leave_scorch(commands: &mut Commands, art: &Art, pos: Pos) {
    let at = Pos {
        height: FLOOR + 0.5,
        ..pos
    };
    commands.spawn((
        crate::InRun,
        at,
        Layer::Train,
        Nudge(-8.0),
        art.sprite(Look::Scorch),
    ));
    commands.spawn((
        crate::InRun,
        pos,
        Visibility::default(),
        Particle {
            drift: Vec2::ZERO,
            rise: 0.0,
            gravity: 0.0,
            left: 1.2,
        },
        crate::view::Glow {
            color: Vec3::new(1.0, 0.35, 0.2),
            radius: 150.0,
            power: 1.8,
            flicker: 0.4,
            lift: 8.0,
            in_train: false,
            halo: None,
        },
    ));
}
