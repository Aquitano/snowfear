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
    lights: array<Light, 24>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> lighting: Lighting;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var canvas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var canvas_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

fn smooth_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let ease = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), p - cell);
    let upper = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), ease.x);
    let lower = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), ease.x);
    return mix(upper, lower, ease.y);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let size = lighting.canvas.xy;
    let pixel = floor(mesh.uv * size);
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
    let crystals = smooth_noise(pixel / 13.0) * 0.5 + smooth_noise(pixel / 5.0) * 0.3
        + smooth_noise(pixel / 2.0) * 0.2;
    let rim = max(center.x, center.y) + length(center) * 0.25 + (crystals - 0.5) * 0.5;
    let frost = smoothstep(1.45 - lighting.canvas.z * 0.65, 1.75 - lighting.canvas.z * 0.45, rim);
    color = mix(color, vec3<f32>(0.33, 0.46, 0.58), floor(frost * 6.0) / 6.0 * 0.8);

    color *= 1.0 - smoothstep(0.6, 1.5, length(center)) * 0.6;
    return vec4<f32>(color * (1.0 - lighting.canvas.w), 1.0);
}
