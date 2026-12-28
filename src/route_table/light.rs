//! What the shader of the table gets.

use bevy::{
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::Material2d,
};

pub const LAMPS: usize = 40;
pub const SPRITES: usize = 24;
pub const BLOCKS: usize = 6;
pub const TRACKS: usize = 96;
pub const STEAM: usize = 8;

#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct Lamp {
    pub place: Vec4,
    pub color: Vec4,
    pub halo: Vec4,
}

impl Lamp {
    pub fn new(place: Vec3, color: [f32; 3], radius: f32, power: f32) -> Self {
        Self {
            place: place.extend(radius),
            color: Vec3::from(color).extend(power),
            halo: Vec4::ZERO,
        }
    }

    pub fn halo(mut self, radius: f32, power: f32) -> Self {
        (self.halo.x, self.halo.y) = (radius, power);
        self
    }

    pub fn casts(mut self) -> Self {
        self.halo.z = 1.0;
        self
    }
}

#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct Sprite {
    pub at: Vec4,
    pub cell: Vec4,
}

/// See `table.wesl`.
#[derive(ShaderType, Clone, Debug)]
pub struct Table {
    pub view: Vec4,
    pub canvas: Vec4,
    pub lamp: Vec4,
    pub aim: Vec4,
    pub tint: Vec4,
    pub shadow: Vec4,
    pub shadow_cell: Vec4,
    pub shines: [Vec4; 2],
    pub lands: [Vec4; 2],
    pub count: Vec4,
    pub plant: Vec4,
    pub lamps: [Lamp; LAMPS],
    pub sprites: [Sprite; SPRITES],
    pub blocks: [Vec4; BLOCKS],
    pub tracks: [Vec4; TRACKS],
    pub steam: [Vec4; STEAM],
}

impl Default for Table {
    fn default() -> Self {
        Self {
            view: Vec4::Z,
            canvas: Vec4::new(1.0, 1.0, 1.0, 0.0),
            lamp: Vec4::ZERO,
            aim: Vec4::ONE,
            tint: Vec4::ZERO,
            shadow: Vec4::Z,
            shadow_cell: Vec4::ZERO,
            shines: default(),
            lands: default(),
            count: Vec4::ZERO,
            plant: Vec4::ZERO,
            lamps: [default(); LAMPS],
            sprites: [default(); SPRITES],
            blocks: default(),
            tracks: [default(); TRACKS],
            steam: default(),
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct TableMaterial {
    #[uniform(0)]
    pub table: Table,
    #[texture(1)]
    pub colors: Handle<Image>,
    #[texture(2)]
    pub normals: Handle<Image>,
    #[texture(3)]
    pub marks: Handle<Image>,
    #[texture(4)]
    pub tops: Handle<Image>,
    #[texture(5)]
    pub sheet: Handle<Image>,
    #[texture(6)]
    pub sheet_normals: Handle<Image>,
    #[texture(7)]
    pub player: Handle<Image>,
}

impl Material2d for TableMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/route_table/table.wesl".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route_table::tracks::LINE;

    #[test]
    fn the_shader_has_room_for_every_track() {
        let tracks = LINE.tracks.len();
        assert!(
            tracks <= TRACKS,
            "{tracks} tracks, and the light knows {TRACKS}: raise TRACKS here and in table.wesl"
        );
        let shader = include_str!("table.wesl");
        for (what, room) in [
            ("lamps: array<Lamp", LAMPS),
            ("sprites: array<Sprite", SPRITES),
            ("blocks: array<vec4<f32>", BLOCKS),
            ("tracks: array<vec4<f32>", TRACKS),
            ("steam: array<vec4<f32>", STEAM),
        ] {
            let line = format!("{what}, {room}>");
            assert!(shader.contains(&line), "table.wesl does not say {line}");
        }
    }
}
