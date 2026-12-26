import bevy_sprite_render::{
    mesh2d::functions::get_tag,
    mesh2d::vertex_output::VertexOutput,
    sprite_mesh::functions::{get_final_color, sample_sprite_texture},
};

struct Drawn {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// The brightest color of a dot, as in `relief.rs`.
const BRIGHTEST: f32 = 8.0;

// The alpha of a solid picture is 1 minus the height of the pixel above its own floor, in 255ths. The
// low byte of the tag is how high that floor is, and bit 8 marks solid things that are see-through. The
// third byte is how much of something see-through is gone, in 255ths. The other 15 bits are the color of a
// dot, or nothing.
@fragment
fn fragment(mesh: VertexOutput) -> Drawn {
    let texel = sample_sprite_texture(mesh.uv, mesh.instance_index);
    let color = get_final_color(texel, mesh.instance_index);
    let tag = get_tag(mesh.instance_index);
    let floor = f32(tag & 255u);
    var height = floor;
    var drawn = color;
@if(MAY_DISCARD) {
    height += (1.0 - texel.a) * 255.0;
    drawn.a = 1.0 - height / 255.0;
}
@else {
    drawn.a *= 1.0 - f32((tag >> 16u) & 255u) / 255.0;
    if (tag & 256u) != 0u {
        height += (1.0 - texel.a) * 255.0;
    }
}
    let color_bits = (((tag >> 9u) & 127u) << 8u) | (tag >> 24u);
    if color_bits != 0u {
        let parts = vec3<f32>(vec3<u32>(color_bits >> 10u, color_bits >> 5u, color_bits) & vec3<u32>(31u)) / 31.0;
        drawn = vec4<f32>(drawn.rgb * parts * parts * BRIGHTEST, drawn.a);
    }
    // Of two things in the same pixel the higher one is closer to the viewer. The draw order only
    // decides between things that touch.
    let order = mesh.world_position.z;
    let depth = select((height + order / 25.0) / 512.0, 1.0, order > 550.0);
    return Drawn(drawn, depth);
}
