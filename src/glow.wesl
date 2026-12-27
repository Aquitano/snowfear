import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

// The four-pixel prefiltered lit picture. Its colour already includes the source alpha.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var canvas: texture_2d<f32>;

// How far it goes in prefiltered pixels. Each one stands for four pixels of the lit canvas.
const REACH: i32 = 12;
const APART: i32 = 1;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let last = vec2<i32>(textureDimensions(canvas)) - 1;
    let at = mesh.uv * vec2<f32>(last + 1);
    let first = vec2<i32>(floor(at - 0.5));
    var color = vec3<f32>(0.0);
    var sum = 0.0;
    for (var y = 1 - REACH; y <= REACH; y += APART) {
        for (var x = 1 - REACH; x <= REACH; x += APART) {
            let sample = first + vec2<i32>(x, y);
            let away = length(vec2<f32>(sample) + 0.5 - at) / f32(REACH);
            if away >= 1.0 {
                continue;
            }
            // A bright middle, and a wide faint end.
            let weight = (1.0 - away) * (1.0 - away) * (0.35 + exp(-away * 7.0) * 2.0);
            let texel = textureLoad(canvas, clamp(sample, vec2<i32>(0), last), 0);
            color += texel.rgb * weight;
            sum += weight;
        }
    }
    return vec4<f32>(color / sum * 1.25, 1.0);
}
