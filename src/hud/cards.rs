//! The three cards of a new level, side by side. The world stands still behind them.

use bevy::prelude::*;

use super::{ACCENT, DIM, Font, TEXT, cap, enamel::Plate, lettering, pages::Pick, placed};
use crate::{
    menu::{Menu, MenuKind},
    run::Run,
};

/// All three of them.
#[derive(Component)]
pub struct Hand;

#[derive(Component)]
pub struct Card;

pub fn show_cards(
    mut commands: Commands,
    font: Res<Font>,
    menu: Res<Menu>,
    run: Res<Run>,
    hand: Option<Single<Entity, With<Hand>>>,
    mut cards: Query<(&Pick, &mut Plate, &mut UiTransform), With<Card>>,
) {
    let is_open = menu.kind == Some(MenuKind::Learn);
    match hand {
        Some(hand) if !is_open => commands.entity(*hand).despawn(),
        None if is_open => deal(&mut commands, &font, &menu, &run),
        _ => {}
    }
    for (pick, mut plate, mut transform) in &mut cards {
        let is_chosen = pick.0 == menu.cursor;
        plate.set_if_neq(if is_chosen { Plate::Page } else { Plate::Note });
        let lifted = Val2::px(0.0, if is_chosen { -5.0 } else { 0.0 });
        if transform.translation != lifted {
            transform.translation = lifted;
        }
    }
}

fn deal(commands: &mut Commands, font: &Font, menu: &Menu, run: &Run) {
    commands
        .spawn((
            Hand,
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
                            width: px(102),
                            height: px(118),
                            padding: UiRect::all(px(9)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(4),
                            ..default()
                        },
                    ))
                    .with_children(|page| {
                        let [kind, ..] = &card.cells;
                        page.spawn(lettering(font, kind, 1.0, DIM));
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
