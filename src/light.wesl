import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Light {
    // Canvas position, radius, power.
    place: vec4<f32>,
    color: vec4<f32>,
    // Canvas position, radius, power of the lit air around the lamp.
    halo: vec4<f32>,
}

struct Lighting {
    ambient: vec4<f32>,
    // Canvas width and height, cold, fade.
    canvas: vec4<f32>,
    // Number of lights, seconds.
    count: vec4<f32>,
    // Direction towards the second view with y up, half the width of the line, and which view this
    // is: 0 for the only one, else 1 or 2.
    split: vec4<f32>,
    lights: array<Light, 24>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> lighting: Lighting;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var canvas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var canvas_sampler: sampler;
// Red is the cold at which the ice reaches a pixel, green its brightness.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var frost: texture_2d<f32>;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

// Crystals creep over the picture as the cold rises, and thicken in steps behind their tips.
fn ice(color: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let crystal = textureLoad(frost, vec2<i32>(pixel), 0);
    let grown = lighting.canvas.z - crystal.r;
    if grown <= 0.0 {
        return color;
    }
    let thick = min(floor(grown * 12.0) / 6.0, 1.0);
    let cover = 0.12 + 0.4 * crystal.g + 0.35 * thick;
    let tint = mix(vec3<f32>(0.2, 0.31, 0.42), vec3<f32>(0.6, 0.74, 0.84), crystal.g);
    return mix(color, tint, cover);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = lighting.canvas.xy;
    let pixel = floor(mesh.uv * size);
    let split = lighting.split;
    let side = dot((pixel + 0.5 - size / 2.0) * vec2<f32>(1.0, -1.0), split.xy);
    // The second view lies on top of the first one and leaves its side free.
    if split.w > 1.5 && side < 0.0 {
        discard;
    }
    let scene = textureSampleLevel(canvas, canvas_sampler, (pixel + 0.5) / size, 0.0).rgb;

    var light = lighting.ambient.rgb;
    var air = vec3<f32>(0.0);
    let count = i32(lighting.count.x);
    for (var i = 0; i < count; i++) {
        let source = lighting.lights[i];
        // Light pools lie on the ground, so they are twice as wide as high.
        let away = length((pixel - source.place.xy) * vec2<f32>(1.0, 1.7)) / source.place.z;
        let reach = clamp(1.0 - away, 0.0, 1.0);
        light += source.color.rgb * source.place.w * reach * reach * (3.0 - 2.0 * reach);
        let glare = clamp(1.0 - length(pixel - source.halo.xy) / source.halo.z, 0.0, 1.0);
        air += source.color.rgb * source.halo.w * glare * glare * glare;
    }

    // A little grain keeps wide pools of light from banding.
    let grain = hash(pixel + floor(lighting.count.y * 12.0)) - 0.5;
    var color = scene * light * (1.0 + grain * 0.07) + air;
    color = mix(vec3<f32>(dot(color, vec3<f32>(0.3, 0.5, 0.2))), color, 0.9);

    let center = abs(mesh.uv - 0.5) * 2.0;
    color = ice(color, pixel);

    color *= 1.0 - smoothstep(0.6, 1.5, length(center)) * 0.6;
    if split.w > 0.5 && abs(side) < split.z {
        color = vec3<f32>(0.004, 0.006, 0.012);
    }
    return vec4<f32>(color * (1.0 - lighting.canvas.w), 1.0);
}
