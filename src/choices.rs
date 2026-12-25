//! Pages with a short list: the title, the pause, and what lies behind them.

use bevy::prelude::*;

use crate::{
    controls::Controls,
    hud::pointer::DOUBLE_CLICK,
    menu::{Menu, MenuKind},
    run::{Ending, Run},
    sound::{By, Cue, by},
    steps,
    volume::{Loudness, Volume},
};

/// A row of such a page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Begin,
    Friend,
    Sound,
    KeepGoing,
    Controls,
    GiveUp,
    Back,
}

impl Choice {
    pub fn label(self) -> &'static str {
        match self {
            Choice::Begin => "Begin",
            Choice::Friend => "With a friend",
            Choice::Sound => "Sound",
            Choice::KeepGoing => "Keep going",
            Choice::Controls => "Controls",
            Choice::GiveUp => "Give up",
            Choice::Back => "Back",
        }
    }
}

impl MenuKind {
    /// The rows of the pages that are nothing but a list.
    pub fn choices(self) -> &'static [Choice] {
        match self {
            MenuKind::Title => &[Choice::Begin, Choice::Friend, Choice::Sound],
            MenuKind::Pause => &[
                Choice::KeepGoing,
                Choice::Controls,
                Choice::Sound,
                Choice::GiveUp,
            ],
            MenuKind::Friend | MenuKind::Controls => &[Choice::Back],
            MenuKind::Routes
            | MenuKind::Learn
            | MenuKind::Pack
            | MenuKind::Build
            | MenuKind::Station(_) => &[],
        }
    }

    /// Where ESC leads.
    fn behind(self) -> Option<MenuKind> {
        match self {
            MenuKind::Title | MenuKind::Friend => Some(MenuKind::Title),
            MenuKind::Controls => Some(MenuKind::Pause),
            _ => None,
        }
    }
}

/// Somebody wants a new round.
#[derive(Resource)]
pub struct Begin;

pub fn use_choices(
    mut commands: Commands,
    mut controls: ResMut<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut volume: ResMut<Volume>,
    mut cues: MessageWriter<By>,
) {
    let Some(kind) = menu.kind else { return };
    let choices = kind.choices();
    if choices.is_empty() {
        return;
    }
    menu.age += steps::SECONDS;
    let mouse = controls.mouse.clone();
    let (confirms, step, turn) = (controls.confirm, controls.step, controls.turn);
    let goes_back = controls.pause || mouse.clicked && mouse.beside;
    if kind != MenuKind::Title {
        // The key that closes a page does nothing else.
        controls.only_walk();
    }
    if goes_back {
        go(&mut menu, kind.behind(), &mut cues);
        return;
    }
    let under_mouse = mouse.row.filter(|row| *row < choices.len());
    let next = (menu.cursor as i32 + step).rem_euclid(choices.len() as i32) as usize;
    let cursor = under_mouse.unwrap_or(next);
    if menu.cursor != cursor {
        menu.cursor = cursor;
        menu.asked_at = None;
        cues.write(by(Cue::MenuMove));
    }
    let choice = choices[cursor];
    if choice == Choice::Sound && turn != 0 {
        let to = volume.now.step(turn);
        volume.set(to);
        cues.write(by(Cue::MenuMove));
    }
    if !confirms && !(mouse.clicked && under_mouse.is_some()) {
        return;
    }
    match choice {
        Choice::Begin => {
            cues.write(by(Cue::MenuConfirm));
            commands.insert_resource(Begin);
        }
        Choice::Friend => go(&mut menu, Some(MenuKind::Friend), &mut cues),
        Choice::Controls => go(&mut menu, Some(MenuKind::Controls), &mut cues),
        Choice::KeepGoing | Choice::Back => go(&mut menu, kind.behind(), &mut cues),
        Choice::Sound => {
            let to: Loudness = volume.now.next();
            volume.set(to);
            cues.write(by(Cue::MenuConfirm));
        }
        Choice::GiveUp => match menu.asked_at {
            None => {
                menu.asked_at = Some(menu.age);
                cues.write(by(Cue::MenuRefuse));
            }
            // The second half of a double click is no answer.
            Some(asked_at) if menu.age - asked_at < DOUBLE_CLICK => {}
            Some(_) => {
                menu.kind = None;
                run.ending = Some(Ending::GaveUp);
                cues.write(by(Cue::FireOut));
            }
        },
    }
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
                Choice::Friend => left == Some(MenuKind::Friend),
                Choice::Controls => left == Some(MenuKind::Controls),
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
