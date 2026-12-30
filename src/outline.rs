//! The line around the player at this computer, and the one around whoever they aim at. From above everybody
//! is as brown as the train, and one would lose sight of oneself without it.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    arms::swing_reaches,
    art::{SOLID, raster},
    body::{Above, MUZZLE_AHEAD},
    eyes::Eyes,
    hud::friend::SEAT_COLORS,
    iso::{Layer, Pos, anchor_at, set_place},
    mouse::Aim,
    own::Own,
    party::Party,
    player::Player,
    run::{Run, Screen},
    steps::run_steps,
    strangers::Stranger,
};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Line {
    Own,
    /// Around the body that the pointer means: a little red as soon as a blow or a shot would reach it, and
    /// grey before that. Fainter than one's own, because one should watch how the body moves and not the line.
    Foe,
}

const REACHED: Color = Color::srgb(0.72, 0.44, 0.4);
pub const TOO_FAR: Color = Color::srgb(0.55, 0.57, 0.61);

pub struct OutlinePlugin;

impl Plugin for OutlinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_line)
            .add_systems(Update, show.after(run_steps));
    }
}

fn spawn_line(mut commands: Commands) {
    for line in [Line::Own, Line::Foe] {
        commands.spawn((
            line,
            Sprite::default(),
            Pos::default(),
            Layer::Train,
            Visibility::Hidden,
        ));
    }
}

/// A picture, and the pixel of the world on which its upper left corner lies, seen from the feet with y down.
pub type Part = (AssetId<Image>, IVec2);

pub fn show(
    (eyes, screen, party): (Res<Eyes>, Res<State<Screen>>, Res<Party>),
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<[Vec<Part>; 2]>,
    (own, run, aim): (Res<Own>, Res<Run>, Res<Aim>),
    strangers: Query<(&Stranger, &Pos), Without<Line>>,
    players: Query<(Entity, &Player)>,
    above: Query<(Entity, &Above)>,
    parts: Query<(&Sprite, &Anchor, &Transform, &Pos, &Visibility), Without<Line>>,
    mut lines: Query<
        (
            &Line,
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
    let is_shown = *eyes == Eyes::Above && *screen.get() == Screen::Playing;
    let me = players.iter().find(|(_, player)| player.who == party.me);
    let foe = aim.body.and_then(|body| {
        let (other, at) = strangers.get(body).ok()?;
        let is_reached = is_reached(&own, &run, other, at.tile);
        let color = if is_reached { REACHED } else { TOO_FAR };
        // Nobody finds somebody who hides by moving the pointer around.
        other.is_plain().then_some((body, color))
    });
    for (line, mut sprite, mut anchor, mut transform, mut pos, mut visibility, mut mesh) in
        &mut lines
    {
        let around = match line {
            Line::Own => me.map(|(entity, _)| (entity, SEAT_COLORS[party.me])),
            Line::Foe => foe,
        };
        let around = around
            .filter(|_| is_shown)
            .and_then(|(entity, color)| Some((entity, color, parts.get(entity).ok()?)))
            .filter(|(.., (.., is_seen))| **is_seen != Visibility::Hidden);
        let Some((whom, color, (_, _, place, at, _))) = around else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let over = above.iter().filter(|(_, part)| part.of == whom);
        let whole: Vec<Part> = std::iter::once(whom)
            .chain(over.map(|(entity, _)| entity))
            .filter_map(|entity| parts.get(entity).ok())
            .filter(|(.., is_seen)| **is_seen != Visibility::Hidden)
            .filter_map(|(sprite, stands_at, ..)| {
                let size = images.get(&sprite.image)?.size().as_vec2();
                let feet = Vec2::new(0.5 + stands_at.x, 0.5 - stands_at.y) * size;
                Some((sprite.image.id(), -feet.round().as_ivec2()))
            })
            .collect();
        let drawn = &mut drawn[*line as usize];
        if *drawn != whole {
            // One line around all of it. Each part by itself would have one across the others.
            let Some((figure, feet)) = put_together(&images, &whole) else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            *anchor = anchor_at(feet, figure.size().as_vec2());
            *sprite = Sprite {
                image: images.add(raster::outline_of(&figure)),
                color,
                alpha_mode: SOLID,
                ..default()
            };
            *drawn = whole;
        }
        if sprite.color != color {
            sprite.color = color;
        }
        *pos = *at;
        set_place(&mut transform, mesh.as_mut(), place.translation);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// Whether the bar, or what is loaded, would get that far from here.
fn is_reached(own: &Own, run: &Run, other: &Stranger, at: Vec2) -> bool {
    let is_shot = run.me.gun().is_some_and(|held| {
        held.loaded > 0
            && !(own.player.aboard && other.is_boss())
            && at.distance(own.tile) - other.girth() < held.marks().reach + MUZZLE_AHEAD
    });
    let facing = (at - own.tile).normalize_or(own.player.facing);
    let is_on_this_side = other.aboard == own.player.aboard;
    is_shot || is_on_this_side && swing_reaches(own.tile, facing, other.nearest(at, own.tile))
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
