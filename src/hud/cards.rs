//! The three cards of a new level, side by side. The world stands still behind them.

use bevy::prelude::*;

use super::{ACCENT, DIM, Font, TEXT, cap, enamel::Plate, lettering, pages::Pick, placed};
use crate::{
    art::Art,
    learn,
    menu::{Menu, MenuKind},
    run::Run,
};

/// All three of them.
#[derive(Component)]
pub struct Hand(Vec<learn::Card>);

#[derive(Component)]
pub struct Card;

/// Seconds between two cards, and how long each of them slides in.
const DEALT_AFTER: f32 = 0.08;
const DEALT_IN: f32 = 0.3;

pub fn show_cards(
    mut commands: Commands,
    font: Res<Font>,
    art: Res<Art>,
    menu: Res<Menu>,
    run: Res<Run>,
    hand: Option<Single<(Entity, &Hand)>>,
    mut cards: Query<(&Pick, &mut Plate, &mut UiTransform), With<Card>>,
) {
    let is_open = menu.kind == Some(MenuKind::Learn);
    match hand.map(Single::into_inner) {
        // They are dealt again with the next picture if somebody else has taken one of them away.
        Some((hand, shown)) if !is_open || shown.0 != run.me.cards => {
            commands.entity(hand).despawn();
        }
        None if is_open => deal(&mut commands, &font, &art, &menu, &run),
        _ => {}
    }
    for (pick, mut plate, mut transform) in &mut cards {
        let is_chosen = pick.0 == menu.cursor;
        plate.set_if_neq(if is_chosen { Plate::Page } else { Plate::Note });
        let landed: f32 = ((menu.age - pick.0 as f32 * DEALT_AFTER) / DEALT_IN).clamp(0.0, 1.0);
        let below = (1.0 - landed).powi(3) * 170.0;
        let lifted = Val2::px(0.0, below.round() - if is_chosen { 5.0 } else { 0.0 });
        if transform.translation != lifted {
            transform.translation = lifted;
        }
    }
}

fn deal(commands: &mut Commands, font: &Font, art: &Art, menu: &Menu, run: &Run) {
    commands
        .spawn((
            Hand(run.me.cards.clone()),
            placed(Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(9),
                ..default()
            }),
            BackgroundColor(Color::srgba(0.01, 0.015, 0.03, 0.62)),
            GlobalZIndex(1),
        ))
        .with_children(|hand| {
            let title = if run.level == 1 {
                "YOU HAVE BEEN HERE BEFORE".into()
            } else {
                format!("LEVEL {}", run.level)
            };
            hand.spawn(lettering(font, &title, 2.0, ACCENT));
            hand.spawn(Node {
                max_width: percent(98),
                column_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                for (index, card) in menu.rows(run).into_iter().enumerate() {
                    row.spawn((
                        Card,
                        Pick(index),
                        Plate::Note.node(),
                        Node {
                            width: px(118),
                            // Narrower where all three would not fit.
                            min_width: px(0),
                            min_height: px(142),
                            padding: UiRect::all(px(9)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(4),
                            ..default()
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
                        cap(page, font, ["1", "2", "3"][index % 3]);
                    });
                }
            });
            hand.spawn(lettering(font, "Take one.", 1.0, DIM));
        });
}
