import bevy_sprite_render::mesh2d::{
    functions::{get_tag, get_world_from_local, mesh2d_position_local_to_world, mesh2d_position_world_to_clip},
    view_bindings::{globals, view},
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
    // Its middle, and half of its width and its height. Only for clouds, which are round.
    @location(4) @interpolate(flat) middle: vec3<f32>,
    @location(5) @interpolate(flat) half: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var picture: texture_2d<f32>;

// Pixels of model space to a tile.
const TILE: f32 = 16.0;
// `NEAR` in `src/eyes.rs`.
const NEAR: f32 = 0.05;
// The kinds of `Kind` in `src/eyes/stage.rs`.
const THING: u32 = 0u;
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
    let world_from_local = get_world_from_local(corner.instance_index);
    let world = mesh2d_position_local_to_world(world_from_local, vec4<f32>(corner.position, 1.0));
    return Seen(
        mesh2d_position_world_to_clip(world),
        world.xyz,
        corner.uv,
        corner.share,
        get_tag(corner.instance_index),
        world_from_local[3].xyz,
        vec2<f32>(length(world_from_local[0].xyz), length(world_from_local[1].xyz)) / 2.0,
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

// Noise without hard steps.
fn drift(at: vec3<f32>) -> f32 {
    let cell = floor(at);
    let share = fract(at);
    let ease = share * share * (3.0 - 2.0 * share);
    var sum = 0.0;
    for (var i = 0; i < 8; i++) {
        let corner = vec3<f32>(vec3<i32>(i, i >> 1u, i >> 2u) & vec3<i32>(1));
        let part = mix(1.0 - ease, ease, corner);
        sum += hash(cell + corner) * part.x * part.y * part.z;
    }
    return sum;
}

// How much of a cloud there is on the way of a look, below zero where it has a gap, and how light it is there.
// It is made of the same small squares as all paint, and rolls as it goes along.
fn cloud(seen: Seen, left: f32) -> vec2<f32> {
    let half = vec3<f32>(seen.half.x, seen.half.y, seen.half.x);
    let eye = (view.world_position - seen.middle) / half;
    let ray = normalize((seen.world - view.world_position) / half);
    // Where the look comes closest to its middle, across and up.
    let nearest = eye - ray * dot(eye, ray);
    let square = 0.05 / seen.half;
    // Seen from here, and not along the picture, or it would be drawn out at its sides.
    let towards = normalize(eye);
    let right = normalize(vec3<f32>(towards.z, 0.0001, -towards.x));
    let up = cross(towards, right);
    let at = (floor(vec2<f32>(dot(nearest, right), dot(nearest, up)) / square) + 0.5) * square;
    let start = dot(seen.middle, vec3<f32>(3.1, 1.7, 2.3));
    let rolls = drift(vec3<f32>(at * vec2<f32>(1.6, 2.2) + start, globals.time * 0.7)) * 0.62 + drift(vec3<f32>(at * vec2<f32>(4.0, 5.2) - start, globals.time * 1.1)) * 0.38;
    // It would only be in the way right before the eyes.
    let gone = 1.0 - left * smoothstep(1.0, 3.2, length(view.world_position - seen.middle));
    let thick = 1.0 - dot(at, at) + (rolls - 0.5) * 1.7 - gone * 1.3;
    // The ball it is painted on has corners. Nothing may reach as far as them, or one would see them.
    let there = min(thick, (0.74 - dot(nearest, nearest)) * 1.6);
    // Lit from above, in three tones.
    let light = floor((0.5 + at.y * 0.45 + (rolls - 0.5) * 1.1) * 3.0) / 2.0;
    return vec2<f32>(there, 0.66 + 0.4 * clamp(light, 0.0, 1.0));
}

// Everything is either there or not, and what is half gone has holes. So nothing has to be drawn in order,
// and the light pass knows for each pixel how far away it is.
@fragment
fn fragment(seen: Seen) -> @location(0) vec4<f32> {
    // What lies far away or flat has the smaller picture that still has a texel for each pixel.
    let at = seen.uv * vec2<f32>(textureDimensions(picture));
    let steps = length(dpdx(at)) * length(dpdy(at));
    let level = i32(clamp(log2(max(steps, 1.0)) * 0.5 + 0.3, 0.0, seen.share.y));
    var texel = textureLoad(picture, vec2<i32>(at) >> vec2<u32>(u32(level)), level);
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
    var is_there = solid * 16.0 > order;
    var tone = 1.0;
    if kind == HAZE {
        // Thick in the middle, and thin where it frays.
        let puff = cloud(seen, solid);
        is_there = puff.x * 38.0 > order;
        tone = puff.y;
    }
    if texel.a < 0.5 || is_cut || (is_wall && is_in_the_way(seen.world)) || !is_there {
        discard;
    }
    // From close by one texel covers many pixels. Then its edges get steps a third as large, and it gets a grain of
    // its own: strokes up and down, and single chips.
    let near = smoothstep(4.0, 9.0, 1.0 / sqrt(max(steps, 0.0001)));
    if near > 0.0 && (kind == THING || kind == MARKED) {
        let small = floor(at * 3.0);
        let bends = vec2<f32>(drift(vec3<f32>(small * 0.45, 3.0)), drift(vec3<f32>(small * 0.45, 11.0))) - 0.5;
        let other = textureLoad(picture, vec2<i32>((small + 0.5) / 3.0 + clamp(bends * 1.4, vec2<f32>(-0.34), vec2<f32>(0.34)) * near), 0);
        // What glows and what has holes keeps its edges.
        if abs(other.a - texel.a) < 0.05 {
            texel = other;
        }
        let stroke = hash(vec3<f32>(small.x, floor(at.y * 0.6), 5.0));
        let chip = hash(vec3<f32>(small, 2.0));
        tone += ((step(0.72, stroke) - step(stroke, 0.24)) * 0.07 + (step(0.965, chip) - step(chip, 0.035)) * 0.22) * near;
    }
    let part = vec3<f32>(f32(tag & 63u), f32((tag >> 6u) & 63u), f32((tag >> 12u) & 63u)) / 16.0;
    var paint = texel.rgb * part * part * tone;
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
        // Embers, but not the paler light of the lamps. Flames lick up over them.
        if texel.g < texel.r * 0.62 && texel.b < texel.r * 0.4 {
            let small = floor(at * 2.0);
            let flame = drift(vec3<f32>(small.x * 0.42, small.y * 0.24 - globals.time * 3.4, globals.time * 1.3));
            let heat = floor(smoothstep(0.2, 0.85, flame) * 5.0) / 4.0;
            paint *= mix(vec3<f32>(0.62, 0.26, 0.2), vec3<f32>(1.45, 1.5, 1.5), heat);
        }
        kind = GLOWS;
    }
    if heat > 0.0 {
        // Its own fire shows through: white where it is turned up or to the camera, dark red where it turns away,
        // and with the paint still on it. The light pass takes whatever is this bright as it is.
        let to_camera = normalize(view.world_position - seen.world);
        let up = side.y * sign(dot(side, to_camera));
        let turned = abs(dot(side, to_camera));
        let grain = clamp(dot(texel.rgb, vec3<f32>(0.7)), 0.0, 0.5) + select(0.0, 0.45, texel.a < 0.9);
        let hot = heat * (0.42 * turned * turned + 0.42 * (0.5 + 0.5 * up) * (0.5 + 0.5 * up) + 1.3 * grain);
        let glow = mix(mix(EMBER, FLAME, smoothstep(0.05, 0.6, hot)), WHITE_HOT, smoothstep(0.55, 1.05, hot));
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
