import bevy_sprite_render::mesh2d::{vertex_output::VertexOutput, view_bindings::view};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var canvas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var glow: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var smooth_sampler: sampler;

// Every pixel of the canvas becomes a square on the screen. Where the edge of one falls inside a pixel
// of the screen, that pixel gets a share of both sides.
@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    // One value for each square, or the glow would be finer than the picture.
    let shines = textureSampleLevel(glow, smooth_sampler, (floor(mesh.uv * size) + 0.5) / size, 0.0).rgb;
    let color = enlarged(mesh).rgb;
    // It never makes white out of what is bright already.
    return vec4<f32>(color + shines * (1.0 - color), 1.0);
}

fn enlarged(mesh: VertexOutput) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    let at = mesh.uv * size;
    // The canvas is even and zoom is integral. Only an odd window dimension
    // shifts the centred canvas by half a pixel and needs a blend.
    if all(vec2<u32>(view.viewport.zw) % 2u == vec2<u32>(0u)) {
        return textureLoad(canvas, vec2<i32>(at), 0);
    }
    let edge = floor(at + 0.5);
    let share = clamp((at - edge) / fwidth(at) + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    let last = vec2<i32>(size) - 1;
    let after = clamp(vec2<i32>(edge), vec2<i32>(0), last);
    let before = clamp(vec2<i32>(edge) - 1, vec2<i32>(0), last);
    let above = mix(textureLoad(canvas, before, 0), textureLoad(canvas, vec2<i32>(after.x, before.y), 0), share.x);
    let below = mix(textureLoad(canvas, vec2<i32>(before.x, after.y), 0), textureLoad(canvas, after, 0), share.x);
    return mix(above, below, share.y);
}
