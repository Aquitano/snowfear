//! Pages with a short list: the title, the pause, and what lies behind them.

use bevy::prelude::*;

use crate::{
    arms::Item,
    controls::Controls,
    hud::pointer::DOUBLE_CLICK,
    learn::{Card, Perk},
    legacy::rack::WEAPONS,
    menu::{Menu, MenuKind},
    party::Party,
    run::Run,
    sound::{By, Cue, by},
    steps,
    stops::{BossKind, Land, Stop},
    trophies::{Achievement, Trophies, Wear},
    tryout::{self, Try},
    update::Updater,
    upgrades::Upgrade,
    volume::{Dial, Volume},
};

/// A row of such a page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Begin,
    /// The land in which the round begins.
    Land(Land),
    Legacy,
    Skill(Perk),
    /// What marks have made of the weapons.
    Weapons,
    Forge(Item),
    /// Only in this prototype.
    /// How deep the cold is in the next round.
    Cold,
    Gift,
    Friend,
    /// Makes a code that the friend needs.
    Invite,
    /// Calls the friend whose code has been copied.
    Join,
    Crew,
    Remember,
    OpenCrew,
    Refresh,
    Manage,
    Contact(usize),
    HangUp,
    /// Loads the newer version.
    Update,
    Settings,
    /// What bosses have left behind in all rounds.
    Trophies,
    StampBook,
    Page(Land),
    /// Puts that on or takes it off. Without anything they are left with what they came in.
    Wear(Option<Wear>),
    Loudness(Dial),
    /// Whether the picture shakes.
    Shake,
    KeepGoing,
    Controls,
    GiveUp,
    Try(Try),
    Back,
}

impl Choice {
    pub fn label(self) -> &'static str {
        match self {
            Choice::Begin => "Begin",
            Choice::Land(land) => land.name(),
            Choice::Legacy => "Legacy",
            Choice::Skill(perk) => Card::Perk(perk).facts().0,
            Choice::Weapons => "Weapons",
            Choice::Forge(Item::Bar) => "Crowbar",
            Choice::Forge(Item::Gun(gun)) => Card::Recipe(gun.recipe()).facts().0,
            Choice::Cold => "Deeper cold",
            Choice::Gift => "Take 40 marks",
            Choice::Friend => "With friends",
            Choice::Invite => "Invite friends",
            Choice::Join => "Join friends",
            Choice::Crew => "Saved crew",
            Choice::Remember => "Remember crew",
            Choice::OpenCrew => "Open to crew",
            Choice::Refresh => "Refresh",
            Choice::Manage => "Forget a friend",
            Choice::Contact(_) => "",
            Choice::HangUp => "Hang up",
            Choice::Update => "Update",
            Choice::Settings => "Settings",
            Choice::Trophies => "Trophies",
            Choice::StampBook => "Stamp book",
            Choice::Page(land) => land.name(),
            Choice::Wear(Some(wear)) => wear.name(),
            Choice::Wear(None) => "Own clothes",
            Choice::Loudness(dial) => dial.label(),
            Choice::Shake => "Screen shake",
            Choice::KeepGoing => "Keep going",
            Choice::Controls => "Controls",
            Choice::GiveUp => "Give up",
            Choice::Try(what) => what.label(),
            Choice::Back => "Back",
        }
    }
}

impl MenuKind {
    /// The rows of the pages that are nothing but a list.
    pub fn choices(self) -> &'static [Choice] {
        match self {
            MenuKind::Title => &[
                Choice::Begin,
                Choice::Friend,
                Choice::Trophies,
                Choice::Settings,
                Choice::Legacy,
            ],
            // The one with Halt 14 comes first, so whoever knows no land yet begins there.
            MenuKind::Lands => &[
                Choice::Land(Land::Works),
                Choice::Land(Land::Woods),
                Choice::Land(Land::Waste),
                Choice::Land(Land::City),
                Choice::Land(Land::Ice),
                Choice::Land(Land::Institute),
                Choice::Back,
            ],
            MenuKind::Trophies => &[
                Choice::Wear(None),
                Choice::Wear(Some(Wear::Cape(BossKind::Foundry))),
                Choice::Wear(Some(Wear::Cape(BossKind::Sawmill))),
                Choice::Wear(Some(Wear::Cape(BossKind::Observatory))),
                Choice::Wear(Some(Wear::Cape(BossKind::Breakwater))),
                Choice::Wear(Some(Wear::Cape(BossKind::Flooded))),
                Choice::Wear(Some(Wear::Cape(BossKind::Skyline))),
                Choice::Wear(Some(Wear::Cape(BossKind::Crevasse))),
                Choice::Wear(Some(Wear::Cape(BossKind::Vault))),
                Choice::Wear(Some(Wear::Hat(Achievement::Three))),
                Choice::Wear(Some(Wear::Hat(Achievement::Quiet))),
                Choice::Wear(Some(Wear::Hat(Achievement::Bar))),
                Choice::Wear(Some(Wear::Hat(Achievement::Freezing))),
                Choice::Wear(Some(Wear::Hat(Achievement::Chain))),
                Choice::Wear(Some(Wear::Hat(Achievement::All))),
                Choice::StampBook,
                Choice::Back,
            ],
            MenuKind::Album(_) => &[
                Choice::Page(Land::Works),
                Choice::Page(Land::Woods),
                Choice::Page(Land::Waste),
                Choice::Page(Land::City),
                Choice::Page(Land::Ice),
                Choice::Page(Land::Institute),
                Choice::Back,
            ],
            MenuKind::Legacy => {
                const BOOK: [Choice; Perk::ALL.len() + 2] = {
                    let mut rows = [Choice::Back; Perk::ALL.len() + 2];
                    rows[Perk::ALL.len()] = Choice::Weapons;
                    let mut i = 0;
                    while i < Perk::ALL.len() {
                        rows[i] = Choice::Skill(Perk::ALL[i]);
                        i += 1;
                    }
                    rows
                };
                &BOOK
            }
            MenuKind::Weapons => {
                const RACK: [Choice; WEAPONS.len() + 3] = {
                    let mut rows = [Choice::Back; WEAPONS.len() + 3];
                    rows[WEAPONS.len()] = Choice::Cold;
                    rows[WEAPONS.len() + 1] = Choice::Gift;
                    let mut i = 0;
                    while i < WEAPONS.len() {
                        rows[i] = Choice::Forge(WEAPONS[i]);
                        i += 1;
                    }
                    rows
                };
                &RACK
            }
            MenuKind::Pause if tryout::IS_IN => &[
                Choice::KeepGoing,
                Choice::Controls,
                Choice::Settings,
                Choice::Try(Try::Page(MenuKind::Try)),
                Choice::GiveUp,
            ],
            MenuKind::Pause => &[
                Choice::KeepGoing,
                Choice::Controls,
                Choice::Settings,
                Choice::GiveUp,
            ],
            MenuKind::Settings { .. } => &[
                Choice::Loudness(Dial::All),
                Choice::Loudness(Dial::Fights),
                Choice::Loudness(Dial::Train),
                Choice::Loudness(Dial::Weather),
                Choice::Loudness(Dial::Small),
                Choice::Shake,
                Choice::Back,
            ],
            MenuKind::Try => &[
                Choice::Try(Try::Supplies),
                Choice::Try(Try::Unhurt),
                Choice::Try(Try::Arms),
                Choice::Try(Try::NextCar),
                Choice::Try(Try::Upgrade(Upgrade::Wheels)),
                Choice::Try(Try::Upgrade(Upgrade::Armour)),
                Choice::Try(Try::Upgrade(Upgrade::Shelves)),
                Choice::Try(Try::Lesson),
                Choice::Try(Try::Night),
                Choice::Try(Try::Scatter),
                Choice::Try(Try::Drop),
                Choice::Try(Try::Page(MenuKind::TryStop)),
                Choice::Try(Try::Page(MenuKind::TryNewStop)),
                Choice::Try(Try::Page(MenuKind::TryEvent)),
                Choice::Back,
            ],
            MenuKind::TryStop => &[
                Choice::Try(Try::Stop(Stop::Halt)),
                Choice::Try(Try::Stop(Stop::Post)),
                Choice::Try(Try::Stop(Stop::ColdStore)),
                Choice::Try(Try::Stop(Stop::Yard)),
                Choice::Try(Try::Stop(Stop::Timber)),
                Choice::Try(Try::Stop(Stop::Signals)),
                Choice::Try(Try::Stop(Stop::Lake)),
                Choice::Try(Try::Stop(Stop::Express)),
                Choice::Try(Try::Stop(Stop::Village)),
                Choice::Try(Try::Stop(Stop::Glasshouse)),
                Choice::Try(Try::Stop(Stop::Camp)),
                Choice::Try(Try::Stop(Stop::Pit)),
                Choice::Try(Try::Stop(Stop::Station)),
                Choice::Try(Try::Stop(Stop::Foundry)),
                Choice::Try(Try::Stop(Stop::Sawmill)),
                Choice::Try(Try::Stop(Stop::Observatory)),
                Choice::Try(Try::Stop(Stop::Breakwater)),
                Choice::Try(Try::Stop(Stop::Flooded)),
                Choice::Try(Try::Further),
                Choice::Back,
            ],
            MenuKind::TryNewStop => &[
                Choice::Try(Try::Stop(Stop::Boulevard)),
                Choice::Try(Try::Stop(Stop::TowerBlock)),
                Choice::Try(Try::Stop(Stop::Parking)),
                Choice::Try(Try::Stop(Stop::Skyline)),
                Choice::Try(Try::Stop(Stop::IceShelf)),
                Choice::Try(Try::Stop(Stop::Caravan)),
                Choice::Try(Try::Stop(Stop::DrillCamp)),
                Choice::Try(Try::Stop(Stop::Crevasse)),
                Choice::Try(Try::Stop(Stop::Laboratory)),
                Choice::Try(Try::Stop(Stop::Array)),
                Choice::Try(Try::Stop(Stop::Ward)),
                Choice::Try(Try::Stop(Stop::Vault)),
                Choice::Try(Try::Beaten),
                Choice::Back,
            ],
            MenuKind::TryEvent => &[
                Choice::Try(Try::Fight),
                Choice::Try(Try::Visitors),
                Choice::Try(Try::Rival),
                Choice::Try(Try::Haunt),
                Choice::Try(Try::Throat),
                Choice::Try(Try::Rider),
                Choice::Try(Try::LyingFire),
                Choice::Try(Try::Window),
                Choice::Try(Try::FireOut),
                Choice::Try(Try::Cold),
                Choice::Try(Try::Fall),
                Choice::Try(Try::Deeper),
                Choice::Back,
            ],
            MenuKind::Friend => &[Choice::Invite, Choice::Join, Choice::Crew, Choice::Back],
            MenuKind::Crew { .. } => &[Choice::Back],
            MenuKind::Call => &[Choice::HangUp],
            MenuKind::Together => &[
                Choice::Back,
                Choice::Invite,
                Choice::HangUp,
                Choice::Remember,
            ],
            MenuKind::Controls | MenuKind::Update => &[Choice::Back],
            MenuKind::Routes
            | MenuKind::Learn
            | MenuKind::Blueprints
            | MenuKind::Pack
            | MenuKind::Build
            | MenuKind::Station(_) => &[],
        }
    }

    /// Where ESC leads.
    fn behind(self) -> Option<MenuKind> {
        match self {
            MenuKind::Title
            | MenuKind::Lands
            | MenuKind::Legacy
            | MenuKind::Friend
            | MenuKind::Together
            | MenuKind::Update
            | MenuKind::Trophies
            | MenuKind::Settings { in_round: false } => Some(MenuKind::Title),
            // Nobody goes on while their friend is on the way.
            MenuKind::Call => Some(MenuKind::Call),
            MenuKind::Crew { forget: false } => Some(MenuKind::Friend),
            MenuKind::Crew { forget: true } => Some(MenuKind::Crew { forget: false }),
            MenuKind::Controls | MenuKind::Try | MenuKind::Settings { in_round: true } => {
                Some(MenuKind::Pause)
            }
            MenuKind::TryStop | MenuKind::TryNewStop | MenuKind::TryEvent => Some(MenuKind::Try),
            MenuKind::Album(_) => Some(MenuKind::Trophies),
            MenuKind::Weapons => Some(MenuKind::Legacy),
            _ => None,
        }
    }
}

/// The same, with the row about a newer version. It counts as the last one, so that no other row gets
/// another number under the hand of the player, but it stands on top, which is one step up from the
/// first. Only this computer knows of it, so it is not there while several share a world.
pub fn rows(kind: MenuKind, updater: &Updater, party: &Party) -> &'static [Choice] {
    match kind {
        MenuKind::Crew { forget } => party.crew.rows(forget),
        MenuKind::Together if party.crew.private => &[Choice::Back, Choice::HangUp],
        MenuKind::Title if updater.offer().is_some() && !party.is_together() => &[
            Choice::Begin,
            Choice::Friend,
            Choice::Trophies,
            Choice::Settings,
            Choice::Legacy,
            Choice::Update,
        ],
        _ => kind.choices(),
    }
}

/// Somebody wants a new round. Without a land they are asked for one first.
#[derive(Resource)]
pub struct Begin(pub Option<Land>);

pub fn use_choices(
    mut commands: Commands,
    mut controls: ResMut<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut volume: ResMut<Volume>,
    mut party: ResMut<Party>,
    mut updater: ResMut<Updater>,
    mut trophies: ResMut<Trophies>,
    mut cues: MessageWriter<By>,
    mut tries: MessageWriter<Try>,
) {
    let Some(kind) = menu.kind else { return };
    let choices = rows(kind, &updater, &party);
    if choices.is_empty() {
        return;
    }
    menu.age += steps::SECONDS;
    // The others have their own ears and their own telephones.
    let is_here = run.turn() == party.me;
    let mouse = controls.mouse;
    let (confirms, step, turn) = (controls.confirm, controls.step, controls.turn);
    let goes_back = controls.pause || mouse.clicked && mouse.beside;
    if kind != MenuKind::Title {
        // The key that closes a page does nothing else.
        controls.only_walk();
    }
    if goes_back {
        back(kind, &mut menu, &mut party, &mut cues);
        return;
    }
    // These keys travel with the other controls. All computers try the seats in the same order.
    if turn != 0 && matches!(kind, MenuKind::Title | MenuKind::Together) && run.players() > 1 {
        let changed = run.cycle_skin(turn, &crate::art::figures::people());
        cues.write(by(if changed {
            Cue::MenuMove
        } else {
            Cue::MenuRefuse
        }));
    }
    let under_mouse = mouse.row.filter(|row| *row < choices.len());
    let step = if matches!(kind, MenuKind::Legacy | MenuKind::Weapons) && turn != 0 {
        turn * choices.len().div_ceil(2) as i32
    } else {
        step
    };
    let next = (menu.cursor as i32 + step).rem_euclid(choices.len() as i32) as usize;
    let cursor = under_mouse.unwrap_or(next);
    if menu.cursor != cursor {
        menu.cursor = cursor;
        menu.asked_at = None;
        cues.write(by(Cue::MenuMove));
    }
    let choice = choices[cursor];
    if let Choice::Loudness(dial) = choice
        && turn != 0
        && is_here
    {
        volume.turn(dial, turn);
        cues.write(dial.sample());
    }
    if choice == Choice::Shake && turn != 0 && is_here {
        volume.shake(turn > 0);
        cues.write(by(Cue::MenuConfirm));
    }
    if !confirms && !(mouse.clicked && under_mouse.is_some()) {
        return;
    }
    match choice {
        // The others only see who is here, and nobody is left behind.
        Choice::Begin if run.turn() != 0 => {
            if is_here {
                party.leave_it_to_the_host();
            }
            cues.write(by(Cue::MenuRefuse));
        }
        Choice::Begin => go(&mut menu, Some(MenuKind::Lands), &mut cues),
        Choice::Land(land) => {
            cues.write(by(Cue::MenuConfirm));
            commands.insert_resource(Begin(Some(land)));
        }
        Choice::Legacy => go(&mut menu, Some(MenuKind::Legacy), &mut cues),
        Choice::Skill(perk) => {
            if !party.change(&mut run, |book| book.toggle(perk)) {
                cues.write(by(Cue::MenuRefuse));
                return;
            }
            cues.write(by(Cue::MenuConfirm));
        }
        Choice::Weapons => go(&mut menu, Some(MenuKind::Weapons), &mut cues),
        Choice::Forge(item) => {
            let is_done = party.change(&mut run, |book| book.rack.buy(item));
            cues.write(by(if is_done { Cue::Built } else { Cue::MenuRefuse }));
        }
        Choice::Cold => {
            let is_done = party.change(&mut run, |book| book.rack.deepen());
            cues.write(by(if is_done {
                Cue::MenuConfirm
            } else {
                Cue::MenuRefuse
            }));
        }
        Choice::Gift => {
            party.change(&mut run, |book| book.rack.gift());
            cues.write(by(Cue::MenuConfirm));
        }
        Choice::Friend => {
            let page = match party.is_alone() {
                false => MenuKind::Together,
                true => MenuKind::Friend,
            };
            go(&mut menu, Some(page), &mut cues);
        }
        Choice::Crew => {
            go(&mut menu, Some(MenuKind::Crew { forget: false }), &mut cues);
            if is_here {
                party.wants = Some(Choice::Refresh);
            }
        }
        Choice::Manage => go(&mut menu, Some(MenuKind::Crew { forget: true }), &mut cues),
        Choice::Contact(_)
            if kind == (MenuKind::Crew { forget: true }) && menu.asked_at.is_none() =>
        {
            menu.asked_at = Some(menu.age);
            cues.write(by(Cue::MenuRefuse));
        }
        Choice::Contact(_) if menu.asked_at.is_some_and(|t| menu.age - t < DOUBLE_CLICK) => {}
        Choice::Invite
        | Choice::Join
        | Choice::HangUp
        | Choice::Remember
        | Choice::Refresh
        | Choice::OpenCrew
        | Choice::Contact(_) => {
            if is_here {
                party.wants = Some(choice);
            }
            cues.write(by(Cue::MenuConfirm));
        }
        Choice::Update => {
            updater.start();
            go(&mut menu, Some(MenuKind::Update), &mut cues);
        }
        Choice::Trophies => go(&mut menu, Some(MenuKind::Trophies), &mut cues),
        Choice::StampBook => go(&mut menu, Some(MenuKind::Album(Land::Works)), &mut cues),
        Choice::Page(land) => {
            go(&mut menu, Some(MenuKind::Album(land)), &mut cues);
            menu.cursor = cursor;
        }
        // Only the picture shows it, so the others learn of it beside the keys.
        Choice::Wear(wear) => {
            if is_here {
                cues.write(by(match trophies.wear(wear) {
                    true => Cue::MenuConfirm,
                    false => Cue::MenuRefuse,
                }));
            }
        }
        Choice::Controls => go(&mut menu, Some(MenuKind::Controls), &mut cues),
        // Two would have to agree on it.
        Choice::Try(_) if party.is_together() => {
            cues.write(by(Cue::MenuRefuse));
        }
        Choice::Try(Try::Page(page)) => go(&mut menu, Some(page), &mut cues),
        Choice::Try(what) => {
            tries.write(what);
            cues.write(by(Cue::MenuConfirm));
            // Everything else one wants to see.
            if what != Try::Unhurt {
                menu.kind = None;
            }
        }
        Choice::KeepGoing | Choice::Back => back(kind, &mut menu, &mut party, &mut cues),
        Choice::Settings => {
            let in_round = kind == MenuKind::Pause;
            go(&mut menu, Some(MenuKind::Settings { in_round }), &mut cues);
        }
        Choice::Loudness(dial) => {
            if is_here {
                volume.next(dial);
                cues.write(dial.sample());
            }
        }
        Choice::Shake => {
            if is_here {
                let shakes = !volume.shakes;
                volume.shake(shakes);
                cues.write(by(Cue::MenuConfirm));
            }
        }
        Choice::GiveUp => match menu.asked_at {
            None => {
                menu.asked_at = Some(menu.age);
                cues.write(by(Cue::MenuRefuse));
            }
            // The second half of a double click is no answer.
            Some(asked_at) if menu.age - asked_at < DOUBLE_CLICK => {}
            // Only the host ends it for all. A guest leaves, and the others play on.
            Some(_) if run.players() > 1 && run.turn() != 0 => {
                if is_here {
                    party.wants = Some(Choice::HangUp);
                }
                go(&mut menu, None, &mut cues);
            }
            Some(_) => {
                menu.kind = None;
                run.ending = Some(run.pause_ending());
                cues.write(by(Cue::FireOut));
            }
        },
    }
}

fn back(kind: MenuKind, menu: &mut Menu, party: &mut Party, cues: &mut MessageWriter<By>) {
    if kind == (MenuKind::Crew { forget: false }) {
        party.forget_news();
    }
    go(menu, kind.behind(), cues);
}

fn go(menu: &mut Menu, to: Option<MenuKind>, cues: &mut MessageWriter<By>) {
    if menu.kind == to {
        return;
    }
    // Whoever comes back finds the row they left from.
    let left = menu.kind;
    match to {
        Some(kind) => {
            menu.open(kind);
            let leads_there = |choice: &Choice| match choice {
                Choice::Legacy => left == Some(MenuKind::Legacy),
                Choice::Crew => matches!(left, Some(MenuKind::Crew { .. })),
                Choice::Friend => {
                    matches!(left, Some(MenuKind::Friend | MenuKind::Together))
                }
                Choice::Begin => left == Some(MenuKind::Lands),
                Choice::Trophies => left == Some(MenuKind::Trophies),
                Choice::StampBook => matches!(left, Some(MenuKind::Album(_))),
                Choice::Controls => left == Some(MenuKind::Controls),
                Choice::Settings => matches!(left, Some(MenuKind::Settings { .. })),
                Choice::Try(Try::Page(page)) => left == Some(*page),
                _ => false,
            };
            menu.cursor = kind.choices().iter().position(leads_there).unwrap_or(0);
            cues.write(by(Cue::MenuMove));
        }
        None => {
            menu.kind = None;
            cues.write(by(Cue::MenuClose));
        }
    }
}
