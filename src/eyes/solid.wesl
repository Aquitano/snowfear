import bevy_sprite_render::mesh2d::{
    functions::{get_tag, get_world_from_local, mesh2d_position_local_to_world, mesh2d_position_world_to_clip},
    view_bindings::view,
};

struct Corner {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    // How far up it is on the whole thing, 0 to 1, and how many smaller pictures there are.
    @location(2) share: vec2<f32>,
}

struct Seen {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) share: vec2<f32>,
    @location(3) @interpolate(flat) tag: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var picture: texture_2d<f32>;

// Pixels of model space to a tile.
const TILE: f32 = 16.0;
// The kinds of `Kind` in `src/eyes/stage.rs`.
// `NEAR` in `src/eyes.rs`.
const NEAR: f32 = 0.05;
const PERSON: u32 = 1u;
const GLOWS: u32 = 2u;
const HAZE: u32 = 3u;
const MARKED: u32 = 4u;
const PLAN: u32 = 5u;
const HANDS: u32 = 6u;
const UNLIT: u32 = 7u;
const EMBER: vec3<f32> = vec3<f32>(0.2, 0.012, 0.006);
const FLAME: vec3<f32> = vec3<f32>(0.92, 0.17, 0.02);
const WHITE_HOT: vec3<f32> = vec3<f32>(1.0, 0.72, 0.36);
const ICE: vec3<f32> = vec3<f32>(0.34, 0.56, 0.6);

@vertex
fn vertex(corner: Corner) -> Seen {
    let world = mesh2d_position_local_to_world(get_world_from_local(corner.instance_index), vec4<f32>(corner.position, 1.0));
    return Seen(
        mesh2d_position_world_to_clip(world),
        world.xyz,
        corner.uv,
        corner.share,
        get_tag(corner.instance_index),
    );
}

// The camera comes from the flat picture into the head, and on its way it looks into the train like there: without
// the roof, and without the walls before the player.
fn is_in_the_way(place: vec3<f32>) -> bool {
    let away = (view.clip_from_view[3][2] - NEAR) * 2.0;
    if away < 1.5 || place.y < 1.2 {
        return false;
    }
    let back = view.world_from_view[2].xyz;
    let apart = place - (view.world_position - back * away);
    // From the middle of the train, which runs along z.
    let aside = place.x - 2.0;
    var before = dot(apart.xz, back.xz);
    if abs(aside) < 1.7 {
        before = apart.z * back.z;
    } else if abs(aside) < 2.4 {
        before = aside * back.x;
    }
    return before > 0.0 || place.y > 3.9;
}

fn hash(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(12.9898, 78.233, 37.719))) * 43758.547);
}

// Everything is either there or not, and what is half gone has holes. So nothing has to be drawn in order,
// and the light pass knows for each pixel how far away it is.
@fragment
fn fragment(seen: Seen) -> @location(0) vec4<f32> {
    // What lies far away or flat has the smaller picture that still has a texel for each pixel.
    let at = seen.uv * vec2<f32>(textureDimensions(picture));
    let steps = length(dpdx(at)) * length(dpdy(at));
    let level = i32(clamp(log2(max(steps, 1.0)) * 0.5 + 0.3, 0.0, seen.share.y));
    let texel = textureLoad(picture, vec2<i32>(at) >> vec2<u32>(u32(level)), level);
    let tag = seen.tag;
    let solid = f32((tag >> 18u) & 15u) / 15.0;
    let rime = f32((tag >> 26u) & 3u) / 3.0;
    var kind = (tag >> 28u) & 7u;
    // Things have a part of them that is there, and people the fire that shows after a blow.
    let share = f32((tag >> 22u) & 15u) / 15.0;
    let shown = select(share, 0.0, kind == PERSON);
    let heat = share - shown;
    let side = normalize(cross(dpdx(seen.world), dpdy(seen.world)));
    let cell = vec2<u32>(seen.position.xy) % 4u;
    let order = f32((((cell.x ^ cell.y) & 1u) << 3u) | ((cell.y & 1u) << 2u) | ((cell.x ^ cell.y) & 2u) | ((cell.y & 2u) >> 1u));
    let is_cut = shown > 0.0 && seen.share.x > shown;
    let is_wall = (tag >> 31u) == 1u;
    if texel.a < 0.5 || is_cut || (is_wall && is_in_the_way(seen.world)) || solid * 16.0 <= order {
        discard;
    }
    let part = vec3<f32>(f32(tag & 63u), f32((tag >> 6u) & 63u), f32((tag >> 12u) & 63u)) / 16.0;
    var paint = texel.rgb * part * part;
    if rime > 0.0 {
        // Ice lies on it in patches, and thickens until only a trace of the paint is left.
        let grain = hash(floor(seen.world * 6.0)) * 0.5 + hash(floor(seen.world * TILE)) * 0.3;
        let veil = clamp(rime * 1.1 - grain, 0.0, 0.8);
        let bright = dot(paint, vec3<f32>(0.33));
        paint = mix(paint, ICE * (0.35 + bright * 2.4), veil);
    }
    if kind == PLAN {
        // Lines of light on dark paper, whatever it is made of.
        let bright = dot(texel.rgb, vec3<f32>(0.33));
        paint = part * part * (0.22 + 1.5 * bright);
        kind = GLOWS;
    } else if texel.a < 0.9 && kind != UNLIT {
        // Fire, lamps and lit windows are painted with this.
        paint *= 0.72;
        kind = GLOWS;
    }
    if heat > 0.0 {
        // Its own fire shows through: white where it is turned up or to the camera, dark red where it turns away,
        // and with the paint still on it. The light pass takes whatever is this bright as it is.
        let to_camera = normalize(view.world_position - seen.world);
        let up = side.y * sign(dot(side, to_camera));
        let turned = abs(dot(side, to_camera));
        let grain = clamp(dot(texel.rgb, vec3<f32>(0.6)), 0.0, 0.5) + select(0.0, 0.3, texel.a < 0.9);
        let hot = heat * clamp(0.3 * turned * turned * turned + 0.34 * (0.5 + 0.5 * up) + 1.1 * grain, 0.0, 1.0) * 1.15;
        let glow = mix(mix(EMBER, FLAME, smoothstep(0.08, 0.5, hot)), WHITE_HOT, smoothstep(0.5, 0.95, hot));
        paint = 2.0 + mix(texel.rgb * 0.4, glow, min(heat * 1.8, 1.0));
        kind = PERSON;
    }
    let far = length(seen.world - view.world_position) * TILE;
    switch kind {
        case PERSON: { return vec4<f32>(paint, -far); }
        case GLOWS: { return vec4<f32>(-paint - 1.0, far); }
        case HAZE: { return vec4<f32>(paint.r, -paint.g - 1.0, paint.b, far); }
        case HANDS: { return vec4<f32>(-paint - 1.0, -far); }
        case MARKED: { return vec4<f32>(paint.rg, -paint.b - 1.0, far); }
        default: { return vec4<f32>(paint, far); }
    }
}
