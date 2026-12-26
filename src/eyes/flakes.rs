//! Falling snow all around the eyes. The flakes never move on this side: the shader knows where each of them
//! is after the way that the wind has gone.

use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages, embedded_asset},
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use super::Eyes;
use crate::{
    iso::{unproject, visible_if},
    journey::Motion,
    snow::Snowing,
    train::{CAR_PITCH, CARS, ENGINE_LENGTH, TRAIN_WIDTH},
    view::STAGE,
};

pub struct FlakesPlugin;

impl Plugin for FlakesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "flakes.wesl");
        app.add_plugins(Material2dPlugin::<Flakes>::default())
            .add_systems(Startup, spawn_flakes)
            .add_systems(PostUpdate, blow.before(AssetEventSystems));
    }
}

/// Like `Snow` in `flakes.wesl`.
#[derive(ShaderType, Clone, Copy, Default, Debug)]
struct Snow {
    drift: Vec4,
    streak: Vec4,
    low: Vec4,
    high: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Flakes {
    #[uniform(0)]
    snow: Snow,
}

const SHADER: &str = "embedded://snowfear/eyes/flakes.wesl";

impl Material2d for Flakes {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_1.at_shader_location(2),
        ])?;
        descriptor.vertex.buffers = vec![layout];
        Ok(())
    }
}

const COUNT: u32 = 2400;
/// Tiles a second that a flake falls where nothing blows, and in the storm.
const FALLS: [f32; 2] = [1.5, 3.0];
/// Tiles a second along the way that the storm goes on the flat picture.
const STORM: f32 = 9.0;

fn spawn_flakes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Flakes>>,
) {
    let mut rng = fastrand::Rng::with_seed(7);
    let (mut places, mut corners, mut from) = (Vec::new(), Vec::new(), Vec::new());
    let mut indices = Vec::new();
    for index in 0..COUNT {
        let place = [rng.f32(), rng.f32(), rng.f32()];
        let falls_from = [index as f32 / COUNT as f32, rng.f32()];
        for corner in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
            places.push(place);
            corners.push(corner);
            from.push(falls_from);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| index * 4 + corner));
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, from)
    .with_inserted_indices(Indices::U32(indices));
    commands.spawn((
        Mesh2d(meshes.add(mesh)),
        MeshMaterial2d(materials.add(Flakes {
            snow: Snow::default(),
        })),
        NoFrustumCulling,
        Visibility::Hidden,
        STAGE,
    ));
}

fn blow(
    eyes: Res<Eyes>,
    time: Res<Time>,
    motion: Res<Motion>,
    snowing: Res<Snowing>,
    flakes: Single<(&MeshMaterial2d<Flakes>, &mut Visibility)>,
    mut materials: ResMut<Assets<Flakes>>,
    mut drift: Local<Vec3>,
) {
    let (material, mut visibility) = flakes.into_inner();
    let is_seen = *eyes == Eyes::Own && snowing.0 > 0.01;
    visibility.set_if_neq(visible_if(is_seen));
    if !is_seen {
        return;
    }
    let share = snowing.0.powi(2);
    let storm = unproject(crate::snow::STORM, 0.0).normalize() * STORM * share;
    // The land goes by the other way.
    let wind = Vec3::new(
        storm.x + 0.3,
        -FALLS[0].lerp(FALLS[1], share),
        storm.y + 0.2 + motion.speed,
    );
    *drift += wind * time.delta_secs();
    let Some(mut material) = materials.get_mut(&material.0) else {
        return;
    };
    material.snow = Snow {
        drift: drift.extend(snowing.0.min(1.0)),
        streak: (wind * 0.012).extend(0.045),
        low: Vec4::new(-0.2, 0.4, -ENGINE_LENGTH, 0.0),
        high: Vec4::new(TRAIN_WIDTH + 0.2, 4.4, CARS as f32 * CAR_PITCH, 0.0),
    };
}
