//! Where things are in space, for the light pass: the height of every pixel on the canvas, and a map
//! of what stands around the camera, seen from above.

use bevy::{mesh::MeshTag, prelude::*};
pub use kit_look::{
    relief::{COLUMNS_PER_TILE, Footprints, MAP_SIDE, ReliefMap},
    sprites::{FLOOR_OF, dot_of, haze_of, shape_haze},
};
use kit_look::{
    relief::{Caster, Sheets, Stamp, corner_for},
    sprites::{SpritesPlugin, keep_ghosts_flat, tag_dot},
};

use crate::{
    art::{Art, Look},
    body::Above,
    effects::Particle,
    feed::Flying,
    iso::{Layer, Pos, drawn_tile},
    lamps::{Lamps, Reach, Shade},
    loot::Drop,
    ride::{Late, Ride},
    rival::OnRival,
    steps::run_steps,
    view::{Focus, Mood},
};

pub struct ReliefPlugin;

impl Plugin for ReliefPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SpritesPlugin)
            .init_resource::<Footprints>()
            .init_resource::<ReliefMap>();
        // Before Bevy looks at the sprites. Otherwise whatever gets a new sprite in every step, like a thing
        // that is carried, is solid in one frame and see-through in the next.
        app.add_systems(
            Update,
            (tag_dots, keep_ghosts_flat).chain().after(run_steps),
        );
    }
}

/// The particles, see `tag_dot`.
fn tag_dots(
    art: Option<Res<Art>>,
    mut sprites: Query<(&mut Sprite, &mut Transform, &mut MeshTag), Changed<Sprite>>,
) {
    let Some(dot) = art.map(|art| art.sprite(Look::Dot).0.image) else {
        return;
    };
    for (mut sprite, mut transform, mut tag) in &mut sprites {
        if sprite.image == dot {
            tag_dot(&mut sprite, &mut transform, &mut tag);
        }
    }
}

/// Small things that fly, hop and bob. The map would be drawn again with every step they take, and that
/// takes too long at the very moment when many of them fly.
type IsFixed = (Without<Drop>, Without<Flying>, Without<Particle>);

/// Draws the map again whenever something on it has moved. People are not on it, they have their own
/// place in `Figures`, and neither is what is loose.
pub fn map_surroundings(
    focus: Res<Focus>,
    ride: Res<Ride>,
    mood: Res<Mood>,
    footprints: Res<Footprints>,
    mut map: ResMut<ReliefMap>,
    mut images: ResMut<Assets<Image>>,
    things: Query<
        (
            &Pos,
            &Transform,
            &Sprite,
            &Layer,
            Has<Late>,
            Has<OnRival>,
            &InheritedVisibility,
        ),
        (Without<Shade>, Without<Above>, IsFixed),
    >,
    // This train, the other one, and the land.
    mut sheets: Local<Sheets<3>>,
) {
    let from = mood.sky.from;
    let corner = corner_for(focus.0, from);
    let mut stamps = [(); 3].map(|_| Vec::new());
    for (pos, transform, sprite, layer, late, on_rival, visible) in &things {
        let look = sprite.image.id();
        let Some(footprint) = footprints.get(&look).filter(|_| visible.get()) else {
            continue;
        };
        let tile = drawn_tile(transform, pos, ride.lift(*layer, late));
        let picture = (look, footprint);
        if let Some(stamp) = Stamp::of(picture, corner, tile, pos.height, sprite.flip_x) {
            let sheet = match () {
                () if layer.is_train() => 0,
                () if on_rival => 1,
                () => 2,
            };
            stamps[sheet].push(stamp);
        }
    }
    sheets.show(&mut map, &mut images, &footprints, (corner, from), stamps);
}

/// Lets the light pass skip most of the floor, where nothing can stand in the light of a lamp.
pub fn look_around_lamps(
    lamps: Res<Lamps>,
    mut map: ResMut<ReliefMap>,
    mut images: ResMut<Assets<Image>>,
) {
    let casting = lamps.iter().map(|lamp| {
        // Only these are on the map, so it stays as it is while a spark or a flash moves.
        lamp.casts.then_some(Caster {
            place: lamp.place,
            radius: lamp.radius,
            is_indoors: lamp.reach == Reach::Indoors,
        })
    });
    map.look_around(&mut images, casting.collect());
}
