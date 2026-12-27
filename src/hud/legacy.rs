//! The skills that go on the next train, and what this trip added to them.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, PLAN, TEXT, cap, column, enamel::Plate, ink, lettering, lists::Word,
    pages::Pick, row,
};
use crate::{
    art::Art,
    choices::Choice,
    learn::{Card, Perk},
    legacy::Progress,
    party::Party,
    run::{Ending, Run},
};

fn next(book: Progress) -> String {
    match book.next() {
        Some(1) => "1 mark to next slot".into(),
        Some(left) => format!("{left} marks to next slot"),
        None => "All slots open".into(),
    }
}

pub fn reward(run: &Run, party: &Party) -> String {
    let Some((before, book)) = party.reward.filter(|_| run.ending.is_some()) else {
        return String::new();
    };
    if run.ending == Some(Ending::GaveUp) {
        return "Giving up earns no marks or skills.".into();
    }
    if run.tries.started_late {
        return "Practice runs earn no marks or skills.".into();
    }
    let marks = Progress::earned(run);
    if marks == 0 {
        return "Earn an ember or leave a stop to keep skills.".into();
    }
    let rank = book.slots();
    let headline = if rank > before.slots() {
        let slots = rank - before.slots();
        let noun = if slots == 1 { "slot" } else { "slots" };
        format!("LEGACY RANK {rank}   +{slots} starting {noun}")
    } else if before.next().is_none() {
        format!("LEGACY RANK {rank}   All slots open")
    } else {
        format!("LEGACY   +{marks}   {}", next(book))
    };
    let gains: Vec<_> = Perk::ALL
        .into_iter()
        .filter(|&perk| book.learned(perk) > before.learned(perk))
        .map(|perk| Card::Perk(perk).facts().0)
        .collect();
    let kept = match gains.as_slice() {
        [] => "Choose starting skills on the title page.".into(),
        [one] => format!("Kept {one}"),
        [one, two] => format!("Kept {one} and {two}"),
        [one, two, more @ ..] => format!("Kept {one}, {two} and {} more", more.len()),
    };
    format!("{headline}\n{kept}")
}

pub fn hint(choice: Choice, book: Progress) -> (&'static str, &'static str) {
    let Choice::Skill(perk) = choice else {
        return (
            "Leaving a stop or gaining a level earns a mark.",
            "A branch boss earns three more.",
        );
    };
    let action = if book.learned(perk) == 0 {
        "Pick this skill in a round to keep it."
    } else if book.equipped(perk) == book.learned(perk)
        || book.equipped(perk) > 0 && book.used() == book.slots()
    {
        "Select to remove all ranks of this skill."
    } else if book.used() == book.slots() {
        "Remove an equipped skill to free a slot."
    } else {
        "Select to start with another rank."
    };
    (Card::Perk(perk).facts().1, action)
}

pub fn spawn_book(
    page: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    book: Progress,
    choices: &[Choice],
) {
    page.spawn(row(8.0)).with_children(|head| {
        head.spawn((
            Plate::Sign.node(),
            Node {
                padding: UiRect::axes(px(6), px(1)),
                ..default()
            },
        ))
        .with_child(ink(font, &format!("LEGACY  {}", book.slots()), INK));
        let slots = format!("{} / {} equipped", book.used(), book.slots());
        head.spawn(lettering(font, &slots, 1.0, ACCENT));
        head.spawn(lettering(font, &next(book), 1.0, PLAN));
    });
    let height = choices.len().div_ceil(2);
    page.spawn(row(6.0)).with_children(|spread| {
        for (side, entries) in choices.chunks(height).enumerate() {
            spread.spawn(column(1.0)).with_children(|list| {
                for (place, &choice) in entries.iter().enumerate() {
                    let index = side * height + place;
                    list.spawn((
                        Pick(index),
                        Plate::Row { lit: false }.node(),
                        Node {
                            width: px(158),
                            height: px(15),
                            padding: UiRect::horizontal(px(6)),
                            ..row(4.0)
                        },
                    ))
                    .with_children(|line| {
                        if let Choice::Skill(perk) = choice {
                            let icon = Card::Perk(perk).facts().2;
                            line.spawn((
                                ImageNode::new(art.icon(icon)),
                                Node {
                                    width: px(14),
                                    height: px(14),
                                    ..default()
                                },
                            ));
                        }
                        line.spawn((
                            Word::Label(index),
                            lettering(font, choice.label(), 1.0, TEXT),
                        ));
                        line.spawn(Node {
                            flex_grow: 1.0,
                            ..default()
                        });
                        if let Choice::Skill(perk) = choice {
                            let active = book.equipped(perk);
                            let learned = book.learned(perk);
                            let (label, color) = match (active, learned) {
                                (_, 0) => ("Locked".into(), DIM),
                                (0, _) => (format!("0 / {learned}"), TEXT),
                                _ => (format!("{active} / {learned}"), ACCENT),
                            };
                            line.spawn(lettering(font, &label, 1.0, color));
                        } else {
                            cap(line, font, "ESC");
                        }
                    });
                }
            });
        }
    });
    page.spawn(column(1.0)).with_children(|notes| {
        notes.spawn((Word::SkillDetail, lettering(font, "", 1.0, TEXT)));
        notes.spawn((Word::SkillAction, lettering(font, "", 1.0, ACCENT)));
    });
}
