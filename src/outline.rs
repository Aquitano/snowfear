//! The line around the player at this computer. From above everybody is as brown as the train, and one
//! would lose sight of oneself without it.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{SOLID, raster},
    body::Above,
    eyes::Eyes,
    hud::friend::SEAT_COLORS,
    iso::{Layer, Pos, anchor_at, set_place},
    party::Party,
    player::Player,
    run::Screen,
    steps::run_steps,
};

#[derive(Component)]
pub struct Line;

pub struct OutlinePlugin;

impl Plugin for OutlinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_line)
            .add_systems(Update, show.after(run_steps));
    }
}

fn spawn_line(mut commands: Commands) {
    commands.spawn((
        Line,
        Sprite::default(),
        Pos::default(),
        Layer::Train,
        Visibility::Hidden,
    ));
}

/// A picture, and the pixel of the world on which its upper left corner lies, seen from the feet with y down.
pub type Part = (AssetId<Image>, IVec2);

pub fn show(
    (eyes, screen, party): (Res<Eyes>, Res<State<Screen>>, Res<Party>),
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Vec<Part>>,
    players: Query<(Entity, &Player)>,
    above: Query<(Entity, &Above)>,
    parts: Query<(&Sprite, &Anchor, &Transform, &Pos, &Visibility), Without<Line>>,
    line: Single<
        (
            &mut Sprite,
            &mut Anchor,
            &mut Transform,
            &mut Pos,
            &mut Visibility,
            Option<&mut Mesh2d>,
        ),
        With<Line>,
    >,
) {
    let (mut sprite, mut anchor, mut transform, mut pos, mut visibility, mut mesh) =
        line.into_inner();
    let is_shown = *eyes == Eyes::Above && *screen.get() == Screen::Playing;
    let me = players
        .iter()
        .find(|(_, player)| is_shown && player.who == party.me)
        .and_then(|(entity, _)| Some((entity, parts.get(entity).ok()?)))
        .filter(|(_, (.., is_seen))| **is_seen != Visibility::Hidden);
    let Some((me, (_, _, place, at, _))) = me else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let over = above.iter().filter(|(_, part)| part.of == me);
    let whole: Vec<Part> = std::iter::once(me)
        .chain(over.map(|(entity, _)| entity))
        .filter_map(|entity| parts.get(entity).ok())
        .filter(|(.., is_seen)| **is_seen != Visibility::Hidden)
        .filter_map(|(sprite, stands_at, ..)| {
            let size = images.get(&sprite.image)?.size().as_vec2();
            let feet = Vec2::new(0.5 + stands_at.x, 0.5 - stands_at.y) * size;
            Some((sprite.image.id(), -feet.round().as_ivec2()))
        })
        .collect();
    if *drawn != whole {
        // One line around all of it. Each part by itself would have one across the others.
        let Some((figure, feet)) = put_together(&images, &whole) else {
            return;
        };
        *anchor = anchor_at(feet, figure.size().as_vec2());
        *sprite = Sprite {
            image: images.add(raster::outline_of(&figure)),
            color: SEAT_COLORS[party.me],
            alpha_mode: SOLID,
            ..default()
        };
        *drawn = whole;
    }
    *pos = *at;
    set_place(&mut transform, mesh.as_mut(), place.translation);
    visibility.set_if_neq(Visibility::Inherited);
}

/// All parts in one picture with an empty edge around it, and where the feet are on that.
pub fn put_together(images: &Assets<Image>, parts: &[Part]) -> Option<(Image, Vec2)> {
    let parts: Option<Vec<_>> = parts
        .iter()
        .map(|(id, corner)| Some((images.get(*id)?, *corner)))
        .collect();
    let parts = parts?;
    let area = parts
        .iter()
        .map(|(picture, corner)| IRect::from_corners(*corner, corner + picture.size().as_ivec2()))
        .reduce(|area, other| area.union(other))?
        .inflate(1);
    let size = area.size();
    let mut pixels = vec![0; (size.x * size.y * 4) as usize];
    for (picture, corner) in parts {
        let from = picture.data.as_ref()?.as_chunks::<4>().0;
        for (index, texel) in from.iter().enumerate().filter(|(_, texel)| texel[3] > 0) {
            let index = index as u32;
            let at = UVec2::new(index % picture.width(), index / picture.width()).as_ivec2();
            let at = at + corner - area.min;
            let to = ((at.y * size.x + at.x) * 4) as usize;
            pixels[to..to + 4].copy_from_slice(texel);
        }
    }
    let figure = raster::image(size.x as u32, size.y as u32, pixels);
    Some((figure, -area.min.as_vec2()))
}
