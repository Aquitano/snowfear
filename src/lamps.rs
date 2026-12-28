//! Chooses which lights shine on the canvas and which of them throw shadows. A figure only ever has
//! one shadow, because with two it looks like two figures.

use bevy::{prelude::*, render::render_resource::TextureFormat};

use crate::{
    art::{
        models::{CEILING, FLOOR},
        raster::{COLUMN, Footprint, image_of},
    },
    effects::Fades,
    eyes::Eyes,
    ground::Ground,
    intro::Sweep,
    iso::{Layer, Pos, drawn_tile, project},
    player::Player,
    relief::Footprints,
    ride::{Late, Ride},
    strangers::Stranger,
    train::{CAR_LENGTH, CARS, TRAIN_WIDTH, car_at},
    view::{Glow, Mood, WorldCamera},
};

pub const MAX_LAMPS: usize = 24;
pub const MAX_FIGURES: usize = 12;
/// A pool of light reaches this much farther across the canvas than over the ground.
const CANVAS_PER_PIXEL: f32 = std::f32::consts::SQRT_2;

/// Lights up what is around it without throwing shadows.
#[derive(Component)]
pub struct Soft;

/// Stands for the light of a car that falls out through its windows. It hangs high enough to put
/// the windows on the snow close to the train.
#[derive(Component)]
pub struct ThroughWindows;

#[derive(Clone, Copy, PartialEq)]
pub enum Reach {
    /// Everything that is not in the train.
    Outdoors,
    /// The inside of the train.
    Indoors,
    ThroughWindows,
}

/// Model-space vector from a lamp to its focus, with the spot radius there.
/// A normal bulb is omnidirectional and needs no extra component.
#[derive(Component, Clone, Copy, Default)]
pub struct Spotlight {
    pub axis: Vec3,
    pub radius: f32,
}

impl Spotlight {
    /// The same penumbra as `cone_light` in light.wesl. A beam passing by
    /// should not steal the shadow of a figure standing outside it.
    fn share(self, delta: Vec3) -> f32 {
        if self.radius <= 0. {
            return 1.;
        }
        let along = delta.dot(self.axis) / self.axis.length_squared().max(1.);
        if along <= 0. {
            return 0.;
        }
        let width = 2. + self.radius * along;
        let edge = (delta - self.axis * along).length() / width;
        let t = ((edge - 0.57) / 0.43).clamp(0., 1.);
        1. - t * t * (3. - 2. * t)
    }
}

pub struct Lamp {
    pub spot: Spotlight,
    entity: Entity,
    /// In pixels of model space, 16 to a tile.
    pub place: Vec3,
    pub radius: f32,
    pub color: Vec3,
    pub power: f32,
    /// The same without flicker.
    steady: f32,
    pub halo_radius: f32,
    pub halo_power: f32,
    pub reach: Reach,
    pub casts: bool,
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct Lamps(Vec<Lamp>);

fn is_in_train(tile: Vec2, height: f32) -> bool {
    (0.0..TRAIN_WIDTH).contains(&tile.x) && tile.y > 0.0 && (FLOOR..CEILING).contains(&height)
}

pub fn gather_lamps(
    mood: Res<Mood>,
    time: Res<Time>,
    ride: Res<Ride>,
    (eyes, ground): (Res<Eyes>, Res<Ground>),
    camera: Single<(&Transform, &Camera), With<WorldCamera>>,
    glows: Query<(
        Entity,
        &Pos,
        &Glow,
        Option<&Spotlight>,
        &InheritedVisibility,
        (Option<&Layer>, Option<&Transform>),
        (
            Has<Late>,
            Has<Soft>,
            Has<Fades>,
            Has<ThroughWindows>,
            Has<Sweep>,
        ),
    )>,
    mut lamps: ResMut<Lamps>,
) {
    let (camera, view) = *camera;
    let half = match *eyes {
        Eyes::Above => view.physical_target_size().unwrap_or_default().as_vec2() / 2.0,
        // Somebody who stands there sees the whole length of the train.
        Eyes::Own => Vec2::new(560.0, 320.0),
    };
    let seconds = time.elapsed_secs();
    let mut found = Vec::new();
    for (
        entity,
        pos,
        glow,
        spot,
        visible,
        (layer, transform),
        (late, soft, is_flash, through_windows, sweeps),
    ) in &glows
    {
        let dimmed = if glow.in_train {
            mood.lamps[car_at(pos.tile.y).min(CARS - 1)]
        } else if sweeps && *eyes == Eyes::Own {
            // There the light of the other train really falls through the windows, see `light_of_the_room`.
            0.3
        } else {
            1.0
        };
        let steady = glow.power * dimmed;
        let floor = pos.height + layer.map_or(0.0, |layer| ride.lift(*layer, late));
        let away = project(pos.tile, floor) - camera.translation.truncate();
        // A lamp high up is off the screen long before the light it throws on the ground.
        let below = Vec2::new(away.x, away.y.min((away.y - floor).max(0.0)));
        let is_far = below.abs().cmpgt(half + glow.radius).any();
        // Somebody outside sees into the train through its open door, and not from above.
        let is_seen = visible.get() || glow.in_train && ground.is_door_open && *eyes == Eyes::Own;
        if !is_seen || steady < 0.01 || is_far {
            continue;
        }
        let height = floor + glow.halo.map_or(glow.lift, |halo| halo.lift);
        let tile = match (layer, transform) {
            (Some(layer), Some(transform)) if !layer.is_train() => drawn_tile(transform, pos, 0.0),
            _ => pos.tile,
        };
        let phase = entity.index_u32() as f32 * 1.7;
        let flicker = ((seconds * 9.0 + phase).sin() + (seconds * 23.0 + phase * 2.0).sin()) * 0.5;
        let reach = match (through_windows, is_in_train(pos.tile, height)) {
            (true, _) => Reach::ThroughWindows,
            (_, true) => Reach::Indoors,
            _ => Reach::Outdoors,
        };
        // From above it would be too many shadows to make sense of. Whoever stands among them does not
        // notice them one by one, and misses them.
        let is_among_them = *eyes == Eyes::Own && (reach != Reach::Indoors || is_flash);
        let lamp = Lamp {
            spot: spot.copied().unwrap_or_default(),
            entity,
            place: (tile * 16.0).extend(height),
            radius: glow.radius / CANVAS_PER_PIXEL,
            color: glow.color,
            power: steady * (1.0 + flicker * glow.flicker),
            steady,
            halo_radius: glow.halo.map_or(1.0, |halo| halo.radius),
            halo_power: glow.halo.map_or(0.0, |halo| halo.power * dimmed),
            reach,
            casts: !soft || is_among_them,
        };
        found.push((away.length() - glow.radius, lamp));
    }
    found.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    found.truncate(MAX_LAMPS);
    lamps.0 = found.into_iter().map(|(_, lamp)| lamp).collect();

    if *eyes == Eyes::Own {
        return;
    }
    // In each car only the strongest lamp throws shadows.
    let indoors: Vec<(Entity, f32, f32)> = lamps
        .iter()
        .filter(|lamp| lamp.reach == Reach::Indoors && lamp.casts)
        .map(|lamp| (lamp.entity, lamp.place.y, lamp.steady))
        .collect();
    for lamp in lamps.iter_mut().filter(|lamp| lamp.reach == Reach::Indoors) {
        lamp.casts &= !indoors.iter().any(|&(other, y, steady)| {
            other != lamp.entity
                && steady > lamp.steady
                && (y - lamp.place.y).abs() < CAR_LENGTH * 16.0
        });
    }
}

/// The one light in which a figure throws a shadow.
#[derive(Component, Default)]
pub struct Shade {
    /// The sun or moon if there is no lamp.
    lamp: Option<Entity>,
    strength: f32,
}

/// Another light has to be this much stronger before the shadow changes over to it.
const CLEARLY_STRONGER: f32 = 1.3;
const FADES_PER_SECOND: f32 = 4.0;

pub fn choose_shades(
    mood: Res<Mood>,
    time: Res<Time>,
    lamps: Res<Lamps>,
    mut figures: Query<(&Pos, &mut Shade)>,
) {
    for (pos, mut shade) in &mut figures {
        let in_train = is_in_train(pos.tile, pos.height + 1.0);
        let place = pos.tile * 16.0;
        let strength = |lamp: &Lamp| {
            let near = 1.0 - (lamp.place.truncate().distance(place) / lamp.radius).min(1.0);
            lamp.steady
                * near
                * near
                * (3.0 - 2.0 * near)
                * lamp.spot.share(place.extend(pos.height + 16.) - lamp.place)
        };
        let beam = (!in_train).then_some((None, mood.sky.beam.max_element()));
        let reach = if in_train {
            Reach::Indoors
        } else {
            Reach::Outdoors
        };
        let from_lamps = lamps
            .iter()
            .filter(|lamp| lamp.casts && lamp.reach == reach)
            .map(|lamp| (Some(lamp.entity), strength(lamp)));
        let lights: Vec<_> = beam.into_iter().chain(from_lamps).collect();
        let Some(&(best, best_strength)) = lights.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
            shade.strength = 0.0;
            continue;
        };
        let now = lights
            .iter()
            .find(|(lamp, _)| *lamp == shade.lamp)
            .map_or(0.0, |(_, strength)| *strength);
        let fade = FADES_PER_SECOND * time.delta_secs();
        if best == shade.lamp || now * CLEARLY_STRONGER > best_strength {
            shade.strength = (shade.strength + fade).min(1.0);
        } else {
            shade.strength -= fade;
            if shade.strength <= 0.0 || now == 0.0 {
                *shade = Shade {
                    lamp: best,
                    strength: 0.0,
                };
            }
        }
    }
}

/// Columns along one side of the picture of a figure seen from above.
pub struct Figure {
    /// Where it stands, in pixels of model space.
    pub place: Vec3,
    /// From there to its first column, in columns.
    pub corner: IVec2,
    /// Index of the light in which it throws a shadow, `MAX_LAMPS` for the sun or moon.
    pub lamp: usize,
    pub strength: f32,
    /// How far from its feet its shadow is looked for, and how high it goes, in pixels.
    pub reach: f32,
    pub top: u8,
}

/// The people in sight and what they look like from above, side by side in one image.
#[derive(Resource)]
pub struct Figures {
    pub all: Vec<Figure>,
    /// The first few boards are members of the crew.
    pub crew: usize,
    pub columns: Handle<Image>,
}

impl FromWorld for Figures {
    fn from_world(world: &mut World) -> Self {
        Self {
            all: Vec::new(),
            crew: 0,
            columns: world.resource_mut::<Assets<Image>>().add(Image::default()),
        }
    }
}

/// How far the solid columns of somebody go from their feet, and how high, in pixels of model space.
fn extent_of(footprint: &Footprint) -> (f32, u8) {
    let mut most = (0.0_f32, 0);
    for (index, column) in (0..).zip(&footprint.columns) {
        let top = column.solid[0][1].max(column.solid[1][1]);
        if top > 0 {
            let cell = IVec2::new(index % footprint.size.x, index / footprint.size.x);
            let from = (footprint.corner + cell).as_vec2();
            let away = from.abs().max((from + 1.0).abs()).length() * COLUMN;
            most = (most.0.max(away), most.1.max(top));
        }
    }
    // The light pass packs the reach into the low seven bits of the height.
    (most.0.ceil().min(127.), most.1)
}

/// People fit in 32 columns. Reserve wider squares while a large machine
/// is in view, so raising an arm cannot clip its shadow at either edge.
fn figure_sheet(prints: &[&Footprint]) -> (i32, i32, Vec<u8>) {
    let largest = prints
        .iter()
        .map(|fp| fp.size.max_element() as u32)
        .max()
        .unwrap_or(0);
    let side = largest.max(32).next_power_of_two() as i32;
    let width = side * MAX_FIGURES as i32;
    let mut pixels = vec![0; (width * side * 4) as usize];
    for (index, fp) in prints.iter().enumerate() {
        for y in 0..fp.size.y {
            for x in 0..fp.size.x {
                let column = &fp.columns[(y * fp.size.x + x) as usize];
                let texel = (y * width + index as i32 * side + x) as usize * 4;
                pixels[texel..texel + 4].copy_from_slice(column.solid.as_flattened());
            }
        }
    }
    (width, side, pixels)
}

pub fn gather_figures(
    camera: Single<&Transform, With<WorldCamera>>,
    ride: Res<Ride>,
    lamps: Res<Lamps>,
    footprints: Res<Footprints>,
    mut images: ResMut<Assets<Image>>,
    mut figures: ResMut<Figures>,
    people: Query<(
        &Pos,
        &Sprite,
        (&Layer, &Transform),
        &Shade,
        &InheritedVisibility,
        Has<Player>,
    )>,
    mut drawn: Local<Vec<AssetId<Image>>>,
    mut extents: Local<Vec<(f32, u8)>>,
) {
    let center = camera.translation.truncate();
    let away = |pos: &Pos| project(pos.tile, pos.height).distance_squared(center);
    let mut near: Vec<_> = people
        .iter()
        .filter(|(.., visible, _)| visible.get())
        .filter(|(_, sprite, ..)| footprints.contains_key(&sprite.image.id()))
        .collect();
    near.sort_by(|(a, ..), (b, ..)| away(a).total_cmp(&away(b)));
    near.truncate(MAX_FIGURES);
    // Keep the same set of nearby shadow casters. Place the crew first
    // so the light pass can pick out a coat without lighting a hidden foe.
    near.sort_by_key(|(.., crew)| !*crew);
    figures.crew = near.iter().take_while(|(.., crew)| *crew).count();
    let looks: Vec<_> = near
        .iter()
        .map(|(_, sprite, ..)| sprite.image.id())
        .collect();
    if *drawn != looks {
        *extents = looks.iter().map(|id| extent_of(&footprints[id])).collect();
    }
    figures.all = (near.iter().zip(&*extents))
        .map(
            |((pos, sprite, (layer, transform), shade, ..), (reach, top))| Figure {
                place: (drawn_tile(transform, pos, ride.lift(**layer, false)) * 16.0)
                    .extend(pos.height.round()),
                corner: footprints[&sprite.image.id()].corner,
                lamp: shade
                    .lamp
                    .and_then(|entity| lamps.iter().position(|lamp| lamp.entity == entity))
                    .unwrap_or(MAX_LAMPS),
                strength: shade.strength,
                reach: *reach,
                top: *top,
            },
        )
        .collect();
    if *drawn == looks {
        return;
    }
    let prints: Vec<_> = looks.iter().map(|id| &footprints[id]).collect();
    let (width, side, pixels) = figure_sheet(&prints);
    *drawn = looks;
    // The handle is kept alive here, so this cannot fail.
    let _ = images.insert(
        figures.columns.id(),
        image_of(width as u32, side as u32, pixels, TextureFormat::Rgba8Unorm),
    );
}

pub struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lamps>().init_resource::<Figures>();
        app.register_required_components::<Player, Shade>();
        app.register_required_components::<Stranger, Shade>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crane_casts_a_shadow_out_to_the_tips_of_both_arms() {
        let mut widest = 0.;
        let mut extended = false;
        for (look, model) in crate::art::custodian::all() {
            let fp = model.footprint();
            let (width, side, pixels) = figure_sheet(&[&fp, &fp]);
            assert!(
                fp.size.max_element() <= side && side <= 64,
                "{look:?} {:?}",
                fp.size
            );
            let (reach, _) = extent_of(&fp);
            widest = f32::max(widest, reach);
            for (i, column) in fp.columns.iter().enumerate() {
                let (x, y) = (i as i32 % fp.size.x, i as i32 / fp.size.x);
                let texel = (y * width + side + x) as usize * 4;
                assert_eq!(&pixels[texel..texel + 4], column.solid.as_flattened());
                if column.solid[0][1] > 0 {
                    let center = (fp.corner + IVec2::new(x, y)).as_vec2() + 0.5;
                    assert!(center.length() * COLUMN <= reach, "{look:?} {center}");
                    extended |= x >= 32 || y >= 32;
                }
            }
        }
        assert!(extended && widest > 24.);
    }

    #[test]
    fn only_a_figure_in_a_searchlight_takes_its_shadow() {
        let beam = Spotlight {
            axis: Vec3::new(0., 80., -110.),
            radius: 34.,
        };
        for part in [0.25, 0.6, 1.] {
            let at = beam.axis * part;
            let reach = part * beam.radius + 2.;
            assert_eq!(beam.share(at), 1.);
            assert_eq!(beam.share(-at), 0.);
            let half = beam.share(at + Vec3::X * reach * 0.785);
            assert!((half - 0.5).abs() < 0.001);
            assert_eq!(beam.share(at + Vec3::X * (reach + 1.)), 0.);
        }
        assert_eq!(Spotlight::default().share(Vec3::NEG_Y), 1.);
    }
}
