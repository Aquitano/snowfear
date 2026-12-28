//! Somebody as they stand in the game, in one picture on a page, with what they have earned and wear.

use bevy::{platform::collections::HashMap, prelude::*};

use super::show;
use crate::{
    art::{
        Art, Look,
        figures::{Half, Legs, Pose},
        wears::{Closet, Hangs, Held},
    },
    choices::Choice,
    menu::{Menu, MenuKind},
    outline::put_together,
    party::Party,
    run::Run,
    trophies::{Outfit, Trophies, Wear},
    wardrobe::Skin,
};

/// Whose picture it is.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Portrait {
    /// Whoever sits on this seat, as they look over to the reader.
    Seat(usize),
    /// The player here in front of a mirror: they turn around in what is marked on the page of the trophies.
    Mirror,
}

impl Portrait {
    /// Where the feet stand in the place for it, and how large it is.
    fn stands(self) -> (Vec2, f32) {
        match self {
            Portrait::Seat(_) => (Vec2::new(17.0, 56.0), 1.0),
            Portrait::Mirror => (MIRROR * Vec2::new(0.5, 0.95), 2.0),
        }
    }
}

/// The size of the mirror.
pub const MIRROR: Vec2 = Vec2::new(86.0, 122.0);
/// Towards whoever looks at the page.
const LOOKS: u8 = 0;
/// Seconds for an eighth of a turn.
const TURNS: f32 = 0.55;

type Dressed = (Skin, Outfit, u8);

/// All that belongs to somebody who stands there, and where the feet are in it.
fn whole(
    (skin, outfit, direction): Dressed,
    art: &Art,
    closet: &mut Closet,
    images: &mut Assets<Image>,
) -> Option<(Image, Vec2)> {
    let half = |half: Half| {
        let look = Look::Figure {
            skin,
            guise: None,
            half,
            direction,
        };
        let is_drawn = art.has(look);
        is_drawn.then(|| (art.image(look).id(), art.stands_at(look)))
    };
    let mut worn = |wear: Option<Wear>, hangs: Hangs| {
        let held = Held {
            pose: Pose::Idle,
            legs: Legs::Stand,
            is_dead: false,
            direction,
        };
        let picture = closet.picture((skin, wear?, hangs, held), images)?;
        Some((picture.image.id(), picture.origin))
    };
    let behind = worn(outfit.cape, Hangs::Behind);
    let over = worn(outfit.cape, Hangs::Over);
    let hat = worn(outfit.hat, Hangs::Over);
    let body = [Half::Legs(Legs::Stand), Half::Body(Pose::Idle)].map(half);
    let [legs, upper] = body;
    let parts: Vec<_> = [behind, Some(legs?), Some(upper?), over, hat]
        .into_iter()
        .flatten()
        .map(|(id, feet)| (id, -feet.round().as_ivec2()))
        .collect();
    let (mut picture, feet) = put_together(images, &parts)?;
    // In the world it holds heights, and on a page one would see through them.
    for texel in picture.data.as_mut()?.as_chunks_mut::<4>().0 {
        texel[3] = if texel[3] > 0 { 255 } else { 0 };
    }
    Some((picture, feet))
}

pub fn show_portraits(
    time: Res<Time<Real>>,
    (run, party, menu, trophies): (Res<Run>, Res<Party>, Res<Menu>, Res<Trophies>),
    art: Res<Art>,
    mut closet: ResMut<Closet>,
    mut images: ResMut<Assets<Image>>,
    mut portraits: Query<(&Portrait, &mut ImageNode, &mut Node)>,
    mut painted: Local<HashMap<Dressed, (Handle<Image>, Vec2, Vec2)>>,
) {
    if portraits.is_empty() {
        // A page shows all there is, and the game only what is worn. That is soon cut again.
        if !painted.is_empty() {
            painted.clear();
            closet.empty();
        }
        return;
    }
    let skins = run.skins();
    for (portrait, mut image, mut node) in &mut portraits {
        let dressed = match *portrait {
            Portrait::Seat(who) => skins[who].map(|skin| (skin, party.wear(who), LOOKS)),
            Portrait::Mirror => skins[party.me].map(|skin| {
                let outfit = match MenuKind::Trophies.choices().get(menu.cursor) {
                    Some(Choice::Wear(Some(wear))) => trophies.worn().with(*wear),
                    Some(Choice::Wear(None)) => Outfit::default(),
                    _ => trophies.worn(),
                };
                let turned = (time.elapsed_secs() / TURNS) as u32 % 8;
                (skin, outfit, turned as u8)
            }),
        };
        let picture = dressed.and_then(|dressed| {
            if !painted.contains_key(&dressed) {
                let (picture, feet) = whole(dressed, &art, &mut closet, &mut images)?;
                let size = picture.size_f32();
                painted.insert(dressed, (images.add(picture), feet, size));
            }
            painted.get(&dressed)
        });
        show(&mut node, picture.is_some());
        let Some((picture, feet, size)) = picture else {
            continue;
        };
        if image.image == *picture {
            continue;
        }
        image.image = picture.clone();
        let (stands, large) = portrait.stands();
        let corner = stands - *feet * large;
        (node.left, node.top) = (px(corner.x.round()), px(corner.y.round()));
        (node.width, node.height) = (px(size.x * large), px(size.y * large));
    }
}
