//! The three cards of a new level, side by side. The world stands still behind them. It goes on as soon as
//! one is taken, while the picture still shows which one that was.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, TEXT, backdrop, cap, column,
    enamel::Plate,
    lettering,
    pages::{NO_PIP, Pick, pip_node},
    placed, put, row,
};
use crate::{
    art::{
        Art,
        icons::Icon,
        palette::{EMBER, LAMPLIGHT},
        raster::tone,
    },
    iso::visible_if,
    learn,
    menu::{Menu, MenuKind, TIME_TO_LOOK},
    run::Run,
    sound::{By, Cue, HIGHEST, Pace, by, work_rate},
};

/// All three of them.
#[derive(Component)]
pub struct Hand {
    cards: Vec<learn::Card>,
    /// The one that was taken, and for how many seconds that has been shown.
    taken: Option<(usize, f32)>,
}

/// What moves or lights up.
#[derive(Component, Clone, Copy)]
pub enum Part {
    Title,
    Hint,
    Card(usize),
    /// Lies over a card.
    Shine(usize),
    /// The rank that a card would give.
    NextRank,
    /// An ember that flies up behind the cards.
    Spark(usize),
}

/// The recording for a level is four struck bars. The title comes with the first of them, and each card
/// lands with one of the others.
const LANDS_AT: [f32; 3] = [0.13, 0.23, 0.34];
const DEALT_IN: f32 = 0.13;
const STAMPED_IN: f32 = 0.1;
// Nobody can take a card that has not landed.
const _: () = assert!(LANDS_AT[2] < TIME_TO_LOOK);
/// How far below its place a card comes from, and goes to. Also in a high window nobody sees it there.
const BELOW: f32 = 270.0;
/// Seconds for which the taken one is shown, and when it begins to leave. If there is more to learn, the
/// next page opens just before the end.
const SHOWN_FOR: f32 = 0.95;
const LEAVES_AT: f32 = 0.65;
const LEAVES_IN: f32 = 0.25;
const CARD_WIDTH: f32 = 118.0;
const GAP: f32 = 8.0;
/// What lies over the world behind them, and how thick.
const BEHIND: Color = Color::srgb(0.01, 0.015, 0.03);
const DARK: f32 = 0.62;
const SPARKS: usize = 56;

pub fn show_cards(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    menu: Res<Menu>,
    run: Res<Run>,
    time: Res<Time<Real>>,
    mut cues: MessageWriter<By>,
    mut was_open: Local<bool>,
    hand: Option<Single<(Entity, &mut Hand)>>,
) {
    let is_open = menu.kind == Some(MenuKind::Learn);
    if is_open && !*was_open {
        cues.write(by(Cue::LevelUp));
    }
    *was_open = is_open;
    let Some((entity, mut hand)) = hand.map(Single::into_inner) else {
        if is_open {
            deal(&mut commands, &font, &art, &menu, &run);
        }
        return;
    };
    let is_taken = !menu.is_open() && run.me.last_cards == hand.cards;
    hand.taken = match hand.taken {
        None if is_open && run.me.cards == hand.cards => None,
        None if is_taken => {
            // The bars that came with the cards have climbed, and here they come home.
            cues.write(By(Cue::Part(Pace::Last), work_rate(8, HIGHEST)));
            cues.write(by(Cue::Emptied));
            Some((menu.cursor, 0.0))
        }
        Some((card, age)) if age < SHOWN_FOR && !menu.is_open() => {
            Some((card, age + time.delta_secs()))
        }
        // They are dealt again with the next picture if somebody else has taken one of them away.
        _ => {
            commands.entity(entity).despawn();
            return;
        }
    };
}

/// Comes right after they are dealt, so that nobody sees them in their place before they have flown there.
pub fn move_cards(
    menu: Res<Menu>,
    hand: Single<(&Hand, &mut BackgroundColor), Without<Part>>,
    mut parts: Query<(
        &Part,
        &mut UiTransform,
        &mut BackgroundColor,
        &mut Visibility,
        Option<&mut Plate>,
        Option<&mut Text>,
    )>,
) {
    let (hand, mut behind) = hand.into_inner();
    let taken = hand.taken;
    let chosen = taken.map_or(menu.cursor, |(card, _)| card);
    let since_taken = taken.map_or(0.0, |(_, age)| age);
    let dark = DARK * (1.0 - since_taken / 0.3).max(0.0);
    behind.set_if_neq(BackgroundColor(BEHIND.with_alpha(dark)));
    for (part, mut transform, mut color, mut visibility, plate, text) in &mut parts {
        match *part {
            Part::Title => {
                if let (Some(_), Some(mut text)) = (taken, text) {
                    put(&mut text, hand.cards[chosen].facts().0.to_uppercase());
                }
                let age = taken.map_or(menu.age, |(_, age)| age);
                let large = (1.0 - age / STAMPED_IN).max(0.0);
                transform.set_if_neq(UiTransform::from_scale(Vec2::splat(1.0 + large)));
            }
            Part::Hint => {
                visibility.set_if_neq(visible_if(taken.is_none()));
            }
            Part::Card(index) => {
                let is_chosen = index == chosen;
                if let Some(mut plate) = plate {
                    plate.set_if_neq(match is_chosen {
                        true => Plate::Prize,
                        false => Plate::Note,
                    });
                }
                let down = landing(menu.age, index) + leaving(taken, index);
                let lifted = if is_chosen { 5.0 } else { 0.0 };
                let at = Val2::px(0.0, (down * BELOW - lifted).round());
                transform.set_if_neq(UiTransform::from_translation(at));
            }
            Part::Shine(index) => {
                // Weak while they land, because three strong ones in a row would flicker.
                let light = match (taken, menu.age - LANDS_AT[index]) {
                    (Some((card, age)), _) if card == index => 0.8 - age / 0.3,
                    (None, since @ 0.0..) => 0.08 - since,
                    _ => 0.0,
                };
                let light = of_ramp(LAMPLIGHT[4]).with_alpha(light.max(0.0));
                color.set_if_neq(BackgroundColor(light));
            }
            Part::NextRank => {
                let lit = match taken {
                    Some(_) => 1.0,
                    None => 0.65 + 0.35 * (menu.age * 5.0).sin(),
                };
                color.set_if_neq(BackgroundColor(ACCENT.with_alpha(lit)));
            }
            Part::Spark(nth) => {
                let (from, age) = match taken {
                    Some((card, age)) => ((card as f32 - 1.0) * (CARD_WIDTH + GAP), age),
                    None => (0.0, menu.age),
                };
                let bursts_for = 0.5 + (nth % 7) as f32 * 0.13;
                let (at, spent) = match age < bursts_for {
                    true => (Vec2::X * from + flown(nth, age), age / bursts_for),
                    false => risen(nth, age - bursts_for),
                };
                // Some of them go on rising while somebody reads.
                let is_seen = age < bursts_for || taken.is_none() && nth.is_multiple_of(2);
                visibility.set_if_neq(visible_if(is_seen));
                let at = at.round();
                transform.set_if_neq(UiTransform::from_translation(Val2::px(at.x, at.y)));
                let heat = tone(&EMBER, 4.0 * (1.0 - spent));
                color.set_if_neq(BackgroundColor(of_ramp(heat)));
            }
        }
    }
}

/// How far a card still is below its place, from 1 to 0. It bounces a little.
fn landing(age: f32, index: usize) -> f32 {
    let left = (LANDS_AT[index] - age) / DEALT_IN;
    match left {
        0.0.. => left.min(1.0),
        -1.0..0.0 => -0.02 * (-left * PI).sin(),
        _ => 0.0,
    }
}

/// How far a card has gone below its place again. The one that was taken stays the longest.
fn leaving(taken: Option<(usize, f32)>, index: usize) -> f32 {
    let Some((card, age)) = taken else {
        return 0.0;
    };
    let begins = if card == index { LEAVES_AT } else { 0.0 };
    ((age - begins).max(0.0) / LEAVES_IN).powi(2).min(1.5)
}

/// Where an ember is after so many seconds. The air slows it down, and it rises because it is hot.
fn flown(nth: usize, age: f32) -> Vec2 {
    let way = Vec2::from_angle(nth as f32 * 2.4) * Vec2::new(1.5, 1.0);
    let speed = 260.0 + (nth % 5) as f32 * 110.0;
    way * speed * (1.0 - (-4.0 * age).exp()) / 4.0 + Vec2::NEG_Y * 45.0 * age
}

/// Where one that rises on its own from below is after so many seconds, and how far it has burnt down. Then
/// it begins again.
fn risen(nth: usize, age: f32) -> (Vec2, f32) {
    let lasts = 3.0 + (nth % 5) as f32 * 0.6;
    let turns = age / lasts;
    // Another place each time, all over the width of the picture.
    let place = (nth as f32 * 0.618 + turns.floor() * 0.382).fract() - 0.5;
    let sways = (age * 1.7 + nth as f32).sin() * 5.0;
    let share = turns.fract();
    (
        Vec2::new(place * 420.0 + sways, 130.0 - 230.0 * share),
        share,
    )
}

fn of_ramp(rgb: u32) -> Color {
    let [_, red, green, blue] = rgb.to_be_bytes();
    Color::srgb_u8(red, green, blue)
}

fn deal(commands: &mut Commands, font: &Font, art: &Art, menu: &Menu, run: &Run) {
    commands
        .spawn((
            Hand {
                cards: run.me.cards.clone(),
                taken: None,
            },
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..backdrop()
            },
            BackgroundColor(BEHIND),
            GlobalZIndex(1),
        ))
        .with_children(|hand| {
            hand.spawn(placed(Node {
                left: percent(50),
                top: percent(50),
                ..default()
            }))
            .with_children(|middle| {
                for nth in 0..SPARKS {
                    let size = px(1 + nth % 4);
                    middle.spawn((
                        Part::Spark(nth),
                        placed(Node {
                            width: size,
                            height: size,
                            ..default()
                        }),
                    ));
                }
            });
            let (title, lines_high) = match run.remembers() {
                true => ("YOU HAVE BEEN HERE BEFORE".into(), 2.0),
                false => (format!("LEVEL {}", run.me.level), 3.0),
            };
            hand.spawn((Part::Title, lettering(font, &title, lines_high, ACCENT)));
            hand.spawn(Node {
                max_width: percent(98),
                column_gap: px(GAP),
                ..default()
            })
            .with_children(|row| {
                for (index, card) in menu.rows(run).into_iter().enumerate() {
                    row.spawn((
                        Part::Card(index),
                        Pick(index),
                        Plate::Note.node(),
                        Node {
                            width: px(CARD_WIDTH),
                            // Narrower where all three would not fit.
                            min_width: px(0),
                            min_height: px(142),
                            padding: UiRect::all(px(9)),
                            align_items: AlignItems::Center,
                            ..column(4.0)
                        },
                    ))
                    .with_children(|page| {
                        let kind = card.kind;
                        page.spawn(lettering(font, kind, 1.0, DIM));
                        page.spawn(Node {
                            height: px(28),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|frame| {
                            if let Some(icon) = card.icon {
                                frame.spawn(ImageNode::new(art.icon(icon)));
                            }
                        });
                        page.spawn((
                            lettering(font, &card.label, 1.0, ACCENT),
                            TextLayout::justify(Justify::Center),
                        ));
                        page.spawn((
                            lettering(font, &card.detail, 1.0, TEXT),
                            TextLayout::justify(Justify::Center),
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                        ));
                        rank_or_price(page, font, art, run, run.me.cards[index]);
                        cap(page, font, ["1", "2", "3"][index]);
                        page.spawn((
                            Part::Shine(index),
                            placed(Node {
                                left: px(1),
                                right: px(1),
                                top: px(1),
                                bottom: px(1),
                                ..default()
                            }),
                        ));
                    });
                }
            });
            let next = run.me.perks.len() + 1;
            let hint = if next == Run::MAX_RANKS {
                "Choose your last skill this run.".into()
            } else {
                format!("Take one.   Skill rank {next} / {}", Run::MAX_RANKS)
            };
            hand.spawn((Part::Hint, lettering(font, &hint, 1.0, DIM)));
        });
}

/// How far one has got with a skill and how far it goes, or what it takes to make what is drawn.
fn rank_or_price(
    page: &mut ChildSpawnerCommands,
    font: &Font,
    art: &Art,
    run: &Run,
    card: learn::Card,
) {
    page.spawn(Node {
        // As high as the pictures without the air around them.
        height: px(18),
        ..row(2.0)
    })
    .with_children(|line| match card {
        learn::Card::Perk(perk) => {
            let has = run.count(perk);
            for rank in 0..perk.most() {
                let mut pip = line.spawn((
                    Node {
                        margin: UiRect::horizontal(px(1)),
                        ..pip_node()
                    },
                    BackgroundColor(if rank < has { TEXT } else { NO_PIP }),
                ));
                if rank == has {
                    pip.insert(Part::NextRank);
                }
            }
        }
        learn::Card::Recipe(recipe) => {
            let cost = recipe.cost();
            line.spawn(lettering(font, "takes", 1.0, DIM));
            for (icon, pieces) in [(Icon::Wood, cost.wood), (Icon::Scrap, cost.scrap)] {
                if pieces > 0 {
                    line.spawn(lettering(font, &pieces.to_string(), 1.0, TEXT));
                    line.spawn(ImageNode::new(art.icon(icon)));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::legacy::Legacy;

    /// How many sounds this page has made.
    #[derive(Resource, Default)]
    struct Heard(usize);

    fn listen(mut cues: MessageReader<By>, mut heard: ResMut<Heard>) {
        heard.0 += cues.read().count();
    }

    /// Only this page, with three cards on it.
    fn dealt() -> App {
        let mut app = App::new();
        let mut run = Run::new(4, Legacy::default());
        run.win_lesson();
        run.deal_cards();
        app.init_resource::<Time<Real>>()
            .init_resource::<Menu>()
            .insert_resource(run)
            .insert_resource(Font(default()))
            .insert_resource(Art::blank())
            .init_resource::<Heard>()
            .add_message::<By>()
            .add_systems(Update, (show_cards, move_cards, listen).chain());
        app.world_mut().resource_mut::<Menu>().open(MenuKind::Learn);
        go_on(&mut app, 1.0 / 60.0);
        app
    }

    fn go_on(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 60.0).round() as usize {
            let mut time = app.world_mut().resource_mut::<Time<Real>>();
            time.advance_by(Duration::from_secs(1) / 60);
            app.update();
        }
    }

    /// What `use_menu` does with a card.
    fn take(app: &mut App, card: usize) -> learn::Card {
        let mut run = app.world_mut().resource_mut::<Run>();
        let taken = run.me.cards[card];
        run.learn(taken);
        let mut menu = app.world_mut().resource_mut::<Menu>();
        (menu.kind, menu.cursor) = (None, card);
        taken
    }

    fn hand(app: &mut App) -> Option<Option<usize>> {
        let world = app.world_mut();
        let mut hands = world.query::<&Hand>();
        let hand = hands.iter(world).next()?;
        Some(hand.taken.map(|(card, _)| card))
    }

    #[test]
    fn nobody_sees_a_card_in_its_place_before_it_has_flown_there() {
        let mut app = dealt();
        let world = app.world_mut();
        let mut cards = world.query_filtered::<&UiTransform, With<Pick>>();
        let is_below = |card: &UiTransform| matches!(card.translation.y, Val::Px(y) if y > 100.0);
        assert_eq!(cards.iter(world).filter(|card| is_below(card)).count(), 3);
    }

    #[test]
    fn the_card_that_was_taken_is_shown_and_then_all_of_them_go() {
        let mut app = dealt();
        assert_eq!(hand(&mut app), Some(None));
        let taken = take(&mut app, 2);
        go_on(&mut app, 0.1);
        assert_eq!(hand(&mut app), Some(Some(2)));
        let world = app.world_mut();
        let mut words = world.query::<(&Part, &Text)>();
        let title = words.iter(world).find(|(it, _)| matches!(it, Part::Title));
        assert_eq!(title.unwrap().1.0, taken.facts().0.to_uppercase());
        go_on(&mut app, SHOWN_FOR);
        assert_eq!(hand(&mut app), None);
    }

    #[test]
    fn a_page_that_is_opened_does_not_wait_for_the_cards_to_go() {
        let mut app = dealt();
        take(&mut app, 0);
        go_on(&mut app, 0.1);
        app.world_mut().resource_mut::<Menu>().open(MenuKind::Pack);
        go_on(&mut app, 0.1);
        assert_eq!(hand(&mut app), None);
    }

    /// Somebody else has learnt what was on one of them.
    #[test]
    fn a_new_card_is_dealt_without_celebrating_the_level_again() {
        let mut app = dealt();
        assert_eq!(app.world().resource::<Heard>().0, 1);
        let mut run = app.world_mut().resource_mut::<Run>();
        let gone = run.me.cards[1];
        run.replace_card(gone);
        go_on(&mut app, 0.1);
        assert_eq!(hand(&mut app), Some(None));
        let world = app.world_mut();
        let shown = world.query::<&Hand>().single(world).unwrap().cards.clone();
        assert_eq!(shown, world.resource::<Run>().me.cards);
        assert_eq!(world.resource::<Heard>().0, 1);
    }
}
