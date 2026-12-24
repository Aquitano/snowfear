//! What the player can do with the thing in front of them.

use bevy::prelude::*;

use crate::{
    art::{Art, models::FLOOR},
    blood::{StoveWork, stove_work},
    controls::{Button, Controls},
    effects::{Effects, Say, spray},
    feed::{Feeding, Mouth},
    furnish::why_not,
    haunt::Haunt,
    iso::{Layer, Pos, by_place},
    learn::Perk,
    menu::{Menu, MenuKind},
    mouse::Aim,
    player::{Player, hurt, leap},
    rival::leap_over,
    room::Item,
    run::{Journey, Run, Socket},
    sound::{By, Cue, by},
    train::{DOOR_Y, Kind, TRAIN_WIDTH},
};

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Action {
    Stove,
    RouteTable,
    /// The workbench and the gun stand.
    Bench,
    Press,
    CarDoor(usize),
    StepOut,
    Board,
    Belonging,
    /// Something that is only drawn so far.
    Plan,
    /// A hollow place in the wall.
    Hollow,
    /// What holds the last car of the other train.
    Coupling,
    LeapBack,
}

/// What the player is about to use.
#[derive(Component, Default, Clone)]
pub struct Target {
    pub entity: Option<Entity>,
    pub action: Option<Action>,
    /// Which of the things in the train it is.
    pub thing: Option<u32>,
    pub kind: Option<Kind>,
    /// Progress of something that takes a moment, 0 to 1, and the button that does it.
    pub held: f32,
    pub held_by: Option<Button>,
}

pub const REACH: f32 = 1.7;
const BREAK_SECONDS: f32 = 0.8;
/// Rounds stamped out of one piece of scrap.
const ROUNDS_PER_SCRAP: u32 = 6;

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

/// Everything the player can do right now.
pub fn prompts(target: &Target, feeding: &Feeding, run: &Run, player: &Player) -> Vec<Prompt> {
    if player.dazed > 0.0 || player.leap.is_some() {
        return Vec::new();
    }
    let mut prompts = Vec::new();
    match feeding.mouth {
        Some((Mouth::Fire, _)) if !run.can_stoke() => {}
        Some((Mouth::Fire, _)) if run.coal == 0 => {
            prompts.push(Prompt::refused(Button::Fire, "No coal"));
        }
        Some((Mouth::Fire, _)) => prompts.push(Prompt::press(Button::Fire, "Throw coal in")),
        Some((Mouth::Socket(socket), _)) => {
            let name = match socket {
                Socket::Thing(id) => run.belonging(id).map(|thing| thing.kind.make().name),
                Socket::Job(bench) => run.job(bench).map(|job| job.recipe.name()),
                Socket::Door => Some("frozen door"),
            };
            let name = name.unwrap_or("it").to_lowercase();
            let has_piece = run.project(socket).is_some_and(|(cost, paid)| {
                cost.wood > paid.wood && run.wood > 0 || cost.scrap > paid.scrap && run.scrap > 0
            });
            prompts.push(if has_piece {
                Prompt::press(Button::Fire, format!("Drop pieces into the {name}"))
            } else {
                let missing = crate::goal::missing(run, socket).unwrap_or_default();
                Prompt::refused(Button::Fire, format!("{name}: {missing} missing"))
            });
        }
        None => {}
    }
    let use_key = Button::Use;
    let first = target.action.and_then(|action| {
        Some(match action {
            Action::Stove => match stove_work(run, target.thing)? {
                StoveWork::Wound => Prompt::hold(use_key, "Burn the wound shut"),
                StoveWork::Rake => Prompt::hold(use_key, "Rake out the fire"),
            },
            Action::Hollow => Prompt::hold(use_key, "Break the wall open"),
            Action::RouteTable if matches!(run.journey, Journey::Leg { .. }) => {
                Prompt::press(use_key, "Blow the whistle")
            }
            Action::RouteTable => Prompt::press(use_key, "Choose the next stop"),
            Action::Bench => Prompt::press(
                use_key,
                match target.kind {
                    Some(Kind::Stand) => "Better guns",
                    _ => "Make something",
                },
            ),
            Action::Press if run.scrap == 0 => Prompt::refused(use_key, "Stamp rounds. No scrap"),
            Action::Press => Prompt::press(use_key, format!("Stamp {ROUNDS_PER_SCRAP} rounds")),
            Action::CarDoor(_) | Action::Plan => return None,
            Action::StepOut if run.rival.is_beside() => Prompt::press(use_key, "Jump over"),
            Action::StepOut if matches!(run.journey, Journey::Docked(_)) => {
                Prompt::press(use_key, "Step outside")
            }
            Action::StepOut => return None,
            Action::Board => Prompt::press(use_key, "Climb aboard"),
            Action::Belonging => Prompt::press(use_key, "Look at it"),
            Action::Coupling => Prompt::hold(use_key, "Cut the car loose"),
            Action::LeapBack => Prompt::press(use_key, "Jump back"),
        })
    });
    prompts.extend(first);
    let can_furnish = player.aboard && !player.is_threatened;
    if can_furnish {
        prompts.push(match target.thing {
            Some(_) => Prompt::press(Button::Build, "Move"),
            None => Prompt::press(Button::Build, "Build"),
        });
    }
    prompts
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
    let mut prompts = vec![match why_not(run, placing, kind, place, tile) {
        None => Prompt::press(Button::Fire, format!("Put the {} here", kind.make().name)),
        Some(reason) => Prompt::refused(Button::Fire, reason),
    }];
    if !kind.make().on_the_wall {
        prompts.push(Prompt::press(Button::Reload, "Turn"));
    }
    prompts.push(Prompt::press(Button::Drop, "Cancel"));
    prompts
}

/// Whether a thing is on the player's side of the wall and good for something.
fn is_on_offer(action: Action, at: Vec2, aboard: bool, run: &Run, is_fighting: bool) -> bool {
    let is_done = matches!(action, Action::CarDoor(car) if car < run.cars_open);
    let can_wait = matches!(action, Action::Belonging | Action::Hollow);
    let is_there = match action {
        Action::LeapBack | Action::Coupling => run.rival.is_beside(),
        Action::Board => run.rival.phase.is_none(),
        _ => true,
    };
    (at.x < TRAIN_WIDTH) == aboard && is_there && !is_done && !(is_fighting && can_wait)
}

pub fn pick_target(
    menu: Res<Menu>,
    aim: Res<Aim>,
    run: Res<Run>,
    player: Single<(&Player, &Pos, &mut Target)>,
    options: Query<(Entity, &Pos, &Action)>,
    items: Query<&Item>,
) {
    let (player, pos, mut target) = player.into_inner();
    let is_able = !menu.is_open() && player.placing.is_none() && player.leap.is_none();
    let best = options
        .iter()
        .filter(|_| is_able)
        .filter(|(_, at, action)| {
            is_on_offer(**action, at.tile, player.aboard, &run, player.is_threatened)
        })
        .filter_map(|(entity, at, action)| {
            let away = at.tile - pos.tile;
            let in_reach = away.length() < REACH;
            let from_pointer = aim.at.map_or(2.0, |aim| aim.distance(at.tile)).min(3.0);
            let ahead = away.normalize_or_zero().dot(player.facing);
            // Things that only stand there do not take the key from the others.
            let steps_back = match action {
                Action::Belonging | Action::Hollow => 0.7,
                _ => 0.0,
            };
            let score = away.length() - ahead * 0.4 + from_pointer * 0.35 + steps_back;
            in_reach.then_some((entity, *action, score, at))
        })
        .min_by(|(.., a, at_a), (.., b, at_b)| a.total_cmp(b).then(by_place(at_a, at_b)));
    let entity = best.map(|(entity, ..)| entity);
    if entity != target.entity {
        target.held = 0.0;
    }
    let item = entity.and_then(|entity| items.get(entity).ok());
    target.thing = item.map(|item| item.id);
    target.kind = item.map(|item| item.kind);
    target.entity = entity;
    target.action = best.map(|(_, action, ..)| action);
}

/// Everything a single press of the key does.
pub fn use_target(
    mut commands: Commands,
    art: Res<Art>,
    controls: Res<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Pos, &Target)>,
    items: Query<&Item>,
) {
    let (mut player, mut pos, target) = player.into_inner();
    let is_able = !menu.is_open()
        && player.placing.is_none()
        && player.leap.is_none()
        && player.dazed == 0.0
        && run.ending.is_none();
    if !controls.of(Button::Use).just || !is_able {
        return;
    }
    let Some(action) = target.action else { return };
    let item = target
        .entity
        .and_then(|entity| items.get(entity).ok())
        .copied();
    if let Some(item) = item.filter(|item| item.fake && item.kind.action() != Action::Belonging) {
        // It only looked like something one can use.
        run.flush_out();
        let push = (pos.tile - run_tile(&run, item.id)).normalize_or(Vec2::X) * 7.0;
        cues.write(by(Cue::CopyRises));
        hurt(
            &mut commands,
            &art,
            &mut run,
            &mut player,
            &mut effects,
            &mut say,
            &mut cues,
            *pos,
            18.0,
            push,
        );
        say.write(Say::new(format!("The {} bites.", item.kind.make().name)));
        return;
    }
    match action {
        Action::RouteTable => {
            menu.open(MenuKind::Routes, &run);
            cues.write(by(Cue::MenuOpen));
        }
        Action::Bench => {
            menu.open(
                MenuKind::Bench(target.kind.unwrap_or(Kind::Workbench)),
                &run,
            );
            cues.write(by(Cue::MenuOpen));
        }
        Action::Press if run.scrap > 0 => {
            run.scrap -= 1;
            let more = if run.has(Perk::Fingers) { 2 } else { 0 };
            run.rounds += ROUNDS_PER_SCRAP + more;
            cues.write(by(Cue::Stamps));
            effects.jolt(3.5);
            let brass = Color::srgb(1.0, 0.8, 0.35);
            let at = Pos {
                tile: run_tile(&run, target.thing.unwrap_or_default()),
                height: FLOOR + 6.0,
            };
            spray(&mut commands, &art, at, Layer::Train, brass, 12);
        }
        Action::Press => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::StepOut if run.rival.is_beside() => {
            if let Some(to) = leap_over(&run, true) {
                cues.write(by(Cue::Leaps));
                let from = pos.tile;
                leap(&mut player, from, to, false);
            }
        }
        Action::LeapBack => {
            if let Some(to) = leap_over(&run, false) {
                cues.write(by(Cue::Leaps));
                let from = pos.tile;
                leap(&mut player, from, to, true);
            }
        }
        Action::StepOut if matches!(run.journey, Journey::Docked(_)) => {
            player.aboard = false;
            player.facing = Vec2::X;
            pos.tile = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y);
            cues.write(by(Cue::StepOut));
        }
        Action::Board => {
            player.aboard = true;
            player.facing = Vec2::NEG_X;
            pos.tile = Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y);
            cues.write(by(Cue::StepIn));
        }
        Action::Belonging => {
            let Some((item, thing)) = item.and_then(|item| Some((item, run.belonging(item.id)?)))
            else {
                return;
            };
            let make = item.kind.make();
            let line = match make.marks.get(thing.mark) {
                _ if run.is_frozen(thing.id) => {
                    "It is colder than the window. The stove might help.".into()
                }
                Some((_, wrong)) if item.fake => (*wrong).into(),
                Some((note, _)) => (*note).into(),
                None => format!("Your {}.", make.name),
            };
            cues.write(by(Cue::LookAt));
            say.write(Say::new(line));
        }
        _ => {}
    }
}

fn run_tile(run: &Run, id: u32) -> Vec2 {
    run.belonging(id)
        .map_or(Vec2::splat(2.0), |thing| thing.tile())
}

/// Breaking open the place where the wet prints end.
pub fn break_the_wall(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut target: Single<&mut Target>,
) {
    let Some(Haunt::Wall { cell }) = run.haunt() else {
        return;
    };
    if target.action != Some(Action::Hollow) || menu.is_open() {
        return;
    }
    let key = controls.of(Button::Use);
    if key.just {
        cues.write(by(Cue::LookAt));
        say.write(Say::new("Wet prints. They stop at the wall."));
    }
    if !key.held {
        target.held = 0.0;
        return;
    }
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / BREAK_SECONDS;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    run.flush_out();
    effects.jolt(7.0);
    cues.write(by(Cue::DoorGives));
    say.write(Say::new("Your wood is in there. So is something else."));
    let at = Pos::new(cell.x as f32 + 0.5, cell.y as f32 + 0.5, FLOOR);
    let splinters = Color::srgb_u8(156, 126, 97);
    spray(&mut commands, &art, at, Layer::Train, splinters, 34);
}
