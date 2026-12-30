//! The skills that go on the next train, and what this trip added to them.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, INK, PLAN, TEXT, cap, column, enamel::Plate, ink, lettering, lists::Word,
    pages::Pick, row,
};
use crate::{
    arms::Item,
    art::{Art, icons::Icon, trim::Trim},
    choices::Choice,
    learn::{Card, Perk},
    legacy::{
        Progress,
        rack::{MOST, Rack, words},
    },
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
    let mut summary = format!("{headline}\n{kept}");
    summary.push_str(&format!("\nWeapons: +{} marks", Rack::pay(run)));
    if Rack::hearts_from(run) > 0 {
        summary.push_str(&format!(" and {}", hearts(Rack::hearts_from(run))));
    }
    if book.rack.open() > before.rack.open() {
        summary.push_str(&format!("   Deeper cold {} is open", book.rack.open()));
    }
    if let Some(trim) = Trim::worn(book) {
        let previous = Trim::worn(before).map_or(0, Trim::stripes);
        let name = trim.name();
        match trim.stripes().saturating_sub(previous) {
            0 => {}
            1 => summary.push_str(&format!("\nUnlocked {name} cuffs and dial")),
            count => summary.push_str(&format!("\n{count} trims earned   {name} cuffs and dial")),
        }
    }
    summary
}

fn hearts(count: u8) -> String {
    let noun = if count == 1 { "heart" } else { "hearts" };
    format!("{count} {noun}")
}

fn on_the_rack(item: Item, book: Progress) -> (&'static str, &'static str) {
    let level = usize::from(book.rack.level(item));
    let all = words(item);
    match book.rack.price(item) {
        _ if !book.rack.knows(item) => (all[0], "Make this gun in a round first."),
        None => (all[1], all[2]),
        Some(price) => (
            all[level],
            if price > book.rack.purse() {
                "Not enough marks. Every round earns some."
            } else if !book.rack.can_pay(item) {
                "This one takes the heart of a boss."
            } else {
                "Select to spend the marks. It stays for good."
            },
        ),
    }
}

/// Every weapon with what has been made of it.
pub fn spawn_rack(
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
        .with_child(ink(font, "WEAPONS", INK));
        let purse = format!(
            "{} marks   {}",
            book.rack.purse(),
            hearts(book.rack.hearts())
        );
        head.spawn(lettering(font, &purse, 1.0, ACCENT));
    });
    let height = choices.len().div_ceil(2);
    page.spawn(row(6.0)).with_children(|spread| {
        for (side, entries) in choices.chunks(height).enumerate() {
            spread.spawn(column(0.0)).with_children(|list| {
                for (place, &choice) in entries.iter().enumerate() {
                    let index = side * height + place;
                    list.spawn((
                        Pick(index),
                        Plate::Row { lit: false }.node(),
                        Node {
                            width: px(158),
                            height: px(18),
                            padding: UiRect::horizontal(px(6)),
                            ..row(4.0)
                        },
                    ))
                    .with_children(|line| {
                        let icon = match choice {
                            Choice::Forge(Item::Bar) => Some(Icon::SharpBar),
                            Choice::Forge(Item::Gun(gun)) => {
                                Some(Card::Recipe(gun.recipe()).facts().2)
                            }
                            _ => None,
                        };
                        if let Some(icon) = icon {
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
                        match choice {
                            Choice::Forge(item) => {
                                let level = book.rack.level(item);
                                let (label, color) = match book.rack.price(item) {
                                    _ if !book.rack.knows(item) => ("Not made yet".into(), DIM),
                                    None => ("Complete".into(), ACCENT),
                                    Some(price) => {
                                        let color = if level > 0 { ACCENT } else { TEXT };
                                        let label = if book.rack.takes_a_heart(item) {
                                            format!("{level} / {MOST}   {price} + heart")
                                        } else {
                                            format!("{level} / {MOST}   {price} marks")
                                        };
                                        (label, color)
                                    }
                                };
                                line.spawn(lettering(font, &label, 1.0, color));
                            }
                            Choice::Cold => {
                                let (cold, open) = (book.rack.cold(), book.rack.open());
                                let label = match open {
                                    0 => "Closed".into(),
                                    _ => format!("{cold} / {open}"),
                                };
                                let color = if cold > 0 { ACCENT } else { DIM };
                                line.spawn(lettering(font, &label, 1.0, color));
                            }
                            Choice::Back => cap(line, font, "ESC"),
                            _ => {}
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

pub fn hint(choice: Choice, book: Progress, is_rack: bool) -> (&'static str, &'static str) {
    match choice {
        Choice::Weapons => return ("Spend marks on your weapons.", "They keep it for good."),
        Choice::Gift => {
            return (
                "Only in this prototype: marks and a heart for nothing,",
                "every gun and every cold.",
            );
        }
        Choice::Forge(item) => return on_the_rack(item, book),
        Choice::Cold if book.rack.open() == 0 => {
            return (
                "Tougher enemies, and half as many marks again.",
                "Beat a boss to open it.",
            );
        }
        Choice::Cold => {
            return (
                "Each step: tougher enemies, half as many marks again.",
                "Beat a boss in the deepest to open the next.",
            );
        }
        Choice::Back if is_rack => {
            return (
                "Every weapon has three upgrades.",
                "Each adds a fifth to its harm.",
            );
        }
        _ => {}
    }
    let Choice::Skill(perk) = choice else {
        return (
            "Leave a stop or gain a level to earn a mark.",
            "A branch boss earns three more marks.",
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

fn sample(line: &mut ChildSpawnerCommands, trim: Trim) {
    line.spawn((
        Plate::Braid(trim).node(),
        Node {
            width: px(25),
            height: px(10),
            ..default()
        },
    ));
}

fn uniform(line: &mut ChildSpawnerCommands, font: &Font, book: Progress) {
    let Some(worn) = Trim::worn(book) else {
        sample(line, Trim::Copper);
        line.spawn(lettering(
            font,
            "1 mark earns Copper cuffs and dial",
            1.0,
            TEXT,
        ));
        return;
    };
    sample(line, worn);
    let current = format!("Your {} cuffs and dial", worn.name());
    line.spawn(lettering(font, &current, 1.0, TEXT));
    if let Some(next) = worn.next() {
        line.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        sample(line, next);
        let unlock = format!("{} at rank {}", next.name(), next.stripes());
        line.spawn(lettering(font, &unlock, 1.0, PLAN));
    }
}

pub fn spawn_book(
    page: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    book: Progress,
    choices: &[Choice],
) {
    page.spawn(column(1.0)).with_children(|header| {
        header.spawn(row(8.0)).with_children(|head| {
            let heading = format!("LEGACY  {}", book.slots());
            let progress = next(book);
            head.spawn((
                Plate::Sign.node(),
                Node {
                    padding: UiRect::axes(px(6), px(1)),
                    ..default()
                },
            ))
            .with_child(ink(font, &heading, INK));
            let slots = format!("{} / {} equipped", book.used(), book.slots());
            head.spawn(lettering(font, &slots, 1.0, ACCENT));
            head.spawn(lettering(font, &progress, 1.0, PLAN));
        });
        header
            .spawn(row(5.0))
            .with_children(|line| uniform(line, font, book));
    });
    let height = choices.len().div_ceil(2);
    page.spawn(row(6.0)).with_children(|spread| {
        for (side, entries) in choices.chunks(height).enumerate() {
            spread.spawn(column(0.0)).with_children(|list| {
                for (place, &choice) in entries.iter().enumerate() {
                    let index = side * height + place;
                    list.spawn((
                        Pick(index),
                        Plate::Row { lit: false }.node(),
                        Node {
                            width: px(144),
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
                        } else if choice == Choice::Back {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legacy::Legacy;

    #[test]
    fn one_line_counts_all_new_trims_and_names_the_one_now_worn() {
        let mut run = Run::new(1, Legacy::default());
        run.ending = Some(Ending::Killed);
        let mut party = Party::default();
        let first = run.legacy.progress;
        run.trips = u32::from(first.next().unwrap());
        let second = first.after(&run);
        run.trips += u32::from(second.next().unwrap());
        let third = first.after(&run);
        party.reward = Some((first, third));
        let summary = reward(&run, &party);
        assert_eq!(summary.lines().count(), 4);
        assert!(summary.ends_with("3 trims earned   Signal cuffs and dial"));

        run.trips = 1;
        let copper = first.after(&run);
        run.trips = u32::from(third.marks() - copper.marks());
        party.reward = Some((copper, copper.after(&run)));
        assert!(reward(&run, &party).ends_with("2 trims earned   Signal cuffs and dial"));
    }

    #[test]
    fn the_first_mark_and_each_new_rank_announce_the_braid_once() {
        let mut saved = Legacy::default();
        let mut party = Party::default();
        assert_eq!(Trim::worn(saved.progress), None);
        for trim in [
            Trim::Copper,
            Trim::Glacier,
            Trim::Signal,
            Trim::Aurora,
            Trim::Sunrise,
        ] {
            let mut run = Run::new(1, saved);
            run.trips = if trim == Trim::Copper {
                1
            } else {
                assert_eq!(Trim::worn(saved.progress).unwrap().next(), Some(trim));
                u32::from(saved.progress.next().unwrap())
            };
            run.ending = Some(Ending::Killed);
            let after = Legacy::after(&run);
            party.reward = Some((saved.progress, after.progress));
            assert!(reward(&run, &party).contains(trim.name()));
            saved = Legacy::unpack(after.pack()).expect("packed legacy is valid");
            assert_eq!(Trim::worn(saved.progress), Some(trim));
            assert_eq!(trim.stripes(), saved.progress.slots());

            run.trips = 1;
            party.reward = Some((saved.progress, saved.progress.after(&run)));
            assert!(!reward(&run, &party).contains(trim.name()));
        }
        assert_eq!(Trim::worn(saved.progress).unwrap().next(), None);
    }
}
