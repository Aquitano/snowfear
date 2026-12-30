import bevy_sprite_render::mesh2d::{
    functions::mesh2d_position_world_to_clip,
    view_bindings::{globals, view},
};

struct Snow {
    // How far the wind has carried all flakes so far, in tiles, and how many of them fall, 0 to 1.
    drift: vec4<f32>,
    // How far it carries them while one looks, and how large they are.
    streak: vec4<f32>,
    // Lowest and highest corner of the train, in which none fall.
    low: vec4<f32>,
    high: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> snow: Snow;

struct Corner {
    // Where the flake is in the box, 0 to 1.
    @location(0) place: vec3<f32>,
    // Which corner of the flake this is.
    @location(2) corner: vec2<f32>,
    // From how much snow on it falls, and how large it is. It comes in the place of a colour.
    @location(4) begins: vec4<f32>,
}

struct Seen {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) fleck: vec3<f32>,
}

// The box goes along with the eyes. What leaves it on one side comes back on the other.
const BOX: vec3<f32> = vec3<f32>(20.0, 11.0, 20.0);

@vertex
fn vertex(corner: Corner) -> Seen {
    let eye = view.world_position;
    // Let neighbouring flakes flutter past one another between gusts.
    let phase = corner.place.x * 94.0 + corner.place.z * 57.0;
    let fall = globals.time * (1.3 + corner.begins.y) + phase;
    let sway = vec3<f32>(cos(fall), sin(fall * 1.7) * 0.34, sin(fall)) * 0.18;
    let at = eye + (fract(corner.place + (snow.drift.xyz + sway - eye) / BOX) - 0.5) * BOX;
    let is_in_the_train = all(at > snow.low.xyz) && all(at < snow.high.xyz);
    if corner.begins.x > snow.drift.w || is_in_the_train || length(at - eye) < 0.7 {
        // Behind the camera.
        return Seen(vec4<f32>(0.0, 0.0, 0.0, -1.0), at, vec3<f32>(0.0));
    }
    // A square that faces the eyes, drawn out along its way.
    let away = length(at - eye);
    // Right before the eyes a flake would be as large as a hand.
    let near = min(away * 0.22, 1.0);
    let size = snow.streak.w * (0.32 + 0.88 * corner.begins.y) * near;
    let along = snow.streak.xyz * (corner.corner.y - 0.5) * near;
    let ray = (at - eye) / away;
    let way = normalize(snow.streak.xyz);
    let aside = normalize(cross(way, ray) + vec3<f32>(0.0001));
    let place = at + along + way * (corner.corner.y - 0.5) * size + aside * (corner.corner.x - 0.5) * size;
    let turn = 0.72 + 0.28 * cos(fall * 2.4);
    return Seen(mesh2d_position_world_to_clip(vec4<f32>(place, 1.0)), place, vec3<f32>(corner.corner * 2.0 - 1.0, turn));
}

// As haze, in the way of `solid.wesl`. Flakes under a lamp shine in its light.
@fragment
fn fragment(seen: Seen) -> @location(0) vec4<f32> {
    let radius = dot(seen.fleck.xy, seen.fleck.xy);
    if radius > 1.0 {
        discard;
    }
    let far = length(seen.world - view.world_position) * 16.0;
    let light = (1.0 - 0.59 * radius) * seen.fleck.z;
    return vec4<f32>(0.75 * light, -0.82 * light - 1.0, 0.88 * light, far);
}
