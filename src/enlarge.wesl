import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var canvas: texture_2d<f32>;

// Every pixel of the canvas becomes a square on the screen.
@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    return textureLoad(canvas, vec2<i32>(mesh.uv * vec2<f32>(textureDimensions(canvas))), 0);
}
