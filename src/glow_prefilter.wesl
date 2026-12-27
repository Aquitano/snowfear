import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

// Store the emissive colour and alpha together, or a transparent bright pixel would bleed into its neighbours.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var canvas: texture_2d<f32>;

const SCALE: i32 = 4;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(canvas));
    let centre = vec2<i32>(floor(mesh.uv * vec2<f32>(size)));
    let first = centre / SCALE * SCALE;
    var color = vec3<f32>(0.0);
    var count = 0.0;
    for (var y = 0; y < SCALE; y++) {
        for (var x = 0; x < SCALE; x++) {
            let at = first + vec2<i32>(x, y);
            if all(at >= vec2<i32>(0)) && all(at < size) {
                let texel = textureLoad(canvas, at, 0);
                color += texel.rgb * texel.a;
                count += 1.0;
            }
        }
    }
    return vec4<f32>(color / count, 1.0);
}
