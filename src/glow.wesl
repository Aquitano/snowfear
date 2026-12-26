import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

// The lit picture. Alpha says how much of a pixel shines beyond its edges.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var canvas: texture_2d<f32>;

// How far it goes, and how far apart the places are that count, in pixels of the canvas.
const REACH: i32 = 48;
const APART: i32 = 4;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let last = vec2<i32>(textureDimensions(canvas)) - 1;
    let here = vec2<i32>(floor(mesh.position.xy));
    // Neighbours look at other places, or whatever is small would fall between them.
    let shift = vec2<i32>(here.x % 2 * 2 + here.y % 2, here.y % 2 * 2 + here.x % 2);
    let middle = vec2<i32>(mesh.uv * vec2<f32>(last + 1)) + shift;
    var color = vec3<f32>(0.0);
    var sum = 0.0;
    for (var y = -REACH; y <= REACH; y += APART) {
        for (var x = -REACH; x <= REACH; x += APART) {
            let away = length(vec2<f32>(f32(x), f32(y))) / f32(REACH);
            if away >= 1.0 {
                continue;
            }
            // A bright middle, and a wide faint end.
            let weight = (1.0 - away) * (1.0 - away) * (0.35 + exp(-away * 7.0) * 2.0);
            let texel = textureLoad(canvas, clamp(middle + vec2<i32>(x, y), vec2<i32>(0), last), 0);
            color += texel.rgb * texel.a * weight;
            sum += weight;
        }
    }
    return vec4<f32>(color / sum * 1.25, 1.0);
}
