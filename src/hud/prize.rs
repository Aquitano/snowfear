//! A new weapon: its picture, what it is called and what is special about it. It jumps in above the belt,
//! where the weapon lies from then on, and neither stops the game nor takes a key.

use bevy::prelude::*;

use super::{
    ACCENT, DIM, Font, High, ICON, TEXT, column, enamel::Plate, lettering, placed, put, row, show,
};
use crate::{
    arms::Item,
    art::Art,
    effects::Banner,
    menu::Menu,
    own::Own,
    run::{Run, Screen},
};

/// Seconds in which it comes, overshoots a little and goes again.
const COMES_IN: f32 = 0.32;
const GOES_IN: f32 = 0.22;
/// How far to the right it starts, and how much larger its picture is when it lands.
const FROM: f32 = 230.0;
const LANDS: f32 = 0.9;

#[derive(Component)]
pub struct Sign;

#[derive(Component)]
pub struct Picture;

#[derive(Component)]
pub enum Word {
    Name,
    About,
    Belt,
}

pub fn spawn_prize(hud: &mut ChildSpawnerCommands, font: &Font) {
    let place = placed(Node {
        display: Display::None,
        right: px(6),
        bottom: px(64),
        column_gap: px(8),
        padding: UiRect::axes(px(9), px(7)),
        align_items: AlignItems::Center,
        ..default()
    });
    hud.spawn((Sign, Plate::Prize.node(), place, UiTransform::default()))
        .with_children(|sign| {
            sign.spawn((
                Picture,
                High(3 * ICON),
                ImageNode::default(),
                UiTransform::default(),
            ));
            sign.spawn(column(3.0)).with_children(|words| {
                words
                    .spawn(row(0.0))
                    .with_child((Word::Name, lettering(font, "", 2.0, ACCENT)));
                let about = Node {
                    max_width: px(150),
                    ..default()
                };
                words.spawn((Word::About, lettering(font, "", 1.0, TEXT), about));
                words.spawn((Word::Belt, lettering(font, "", 1.0, DIM)));
            });
        });
}

/// Where it is on its way in, 0 to 1 and for a moment beyond that.
fn swings_in(share: f32) -> f32 {
    const OVER: f32 = 1.7;
    let left = 1.0 - share.clamp(0.0, 1.0);
    1.0 - left * left * ((OVER + 1.0) * left - OVER)
}

pub fn show_prize(
    screen: Res<State<Screen>>,
    (banner, own, run, menu, art): (Res<Banner>, Res<Own>, Res<Run>, Res<Menu>, Res<Art>),
    mut sign: Single<(&mut Node, &mut UiTransform), With<Sign>>,
    mut picture: Single<(&mut ImageNode, &mut UiTransform), (With<Picture>, Without<Sign>)>,
    mut words: Query<(&Word, &mut Text)>,
) {
    let notice = banner.of(own.player.who).filter(|_| {
        *screen.get() == Screen::Playing && !menu.is_open() && !run.is_gone(own.player.who)
    });
    let new = notice.and_then(|notice| Some((notice, notice.gun?)));
    let (node, place) = &mut *sign;
    show(node, new.is_some());
    let Some((notice, gun)) = new else { return };
    let since = Banner::PRIZE_LASTS - notice.left;
    let comes = swings_in(since / COMES_IN);
    let goes = 1.0 - (notice.left / GOES_IN).clamp(0.0, 1.0);
    place.translation = Val2::px(FROM * (1.0 - comes + goes * goes), 0.0);
    let (image, size) = &mut *picture;
    let icon = art.icon(gun.recipe().icon());
    if image.image != icon {
        image.image = icon;
    }
    let lands = 1.0 - ((since - COMES_IN * 0.5) / COMES_IN).clamp(0.0, 1.0);
    size.scale = Vec2::splat(1.0 + LANDS * lands * lands);
    // It flies from the bench into the hands first, and whoever has no free place finds it in the pack.
    let slot = run
        .me
        .slots
        .iter()
        .position(|it| *it == Some(Item::Gun(gun)));
    let is_there = run.me.guns.iter().any(|held| held.gun == gun);
    let belt = match slot {
        Some(slot) if run.me.hand == slot => format!("In your hand. Key {}.", slot + 1),
        Some(slot) => format!("On your belt. Key {}.", slot + 1),
        None if is_there => "Your belt is full. It is in your pack.".into(),
        None => String::new(),
    };
    for (word, mut text) in &mut words {
        let line = match word {
            Word::Name => notice.title.clone(),
            Word::About => notice.line.clone(),
            Word::Belt => belt.clone(),
        };
        put(&mut text, line);
    }
}
