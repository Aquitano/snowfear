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
    @location(3) grain: vec4<f32>,
    @location(4) normal: vec3<f32>,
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
    @location(6) grain: vec4<f32>,
    @location(7) normal: vec3<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var grain: texture_2d<f32>;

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
    let tag = get_tag(corner.instance_index);
    var clip = mesh2d_position_world_to_clip(world);
    // Reserve the near end of reversed depth for the hands. A charging enemy
    // can brush the camera without cutting through the receiver of the gun.
    if ((tag >> 28u) & 7u) == HANDS {
        clip.z = 0.74 * clip.w + 0.26 * clip.z;
    }
    return Seen(
        clip,
        world.xyz,
        corner.uv,
        corner.share,
        tag,
        world_from_local[3].xyz,
        vec2<f32>(length(world_from_local[0].xyz), length(world_from_local[1].xyz)) / 2.0,
        corner.grain,
        (world_from_local * vec4<f32>(corner.normal, 0.0)).xyz,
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

// The order of Finish in raster/grain.rs. Cloth, the ground and the fittings reuse
// the four reliefs, with another scale and response to light.
const IRON: i32 = 0;
const TIMBER: i32 = 1;
const STONE: i32 = 2;
const SNOW: i32 = 3;
const CLOTH: i32 = 4;
const GROUND: i32 = 5;
const BRASS: i32 = 6;
const MATT: i32 = 7;
const SPRAY: i32 = 8;
const BRICK: i32 = 9;
const BLUED: i32 = 10;
const VARNISH: i32 = 11;
const LENS: i32 = 12;
const GLACIER: i32 = 13;
const BARK: i32 = 14;
const END_GRAIN: i32 = 15;

struct Coat {
    color: vec3<f32>,
    // Slopes along and across the grain.
    slope: vec2<f32>,
    gloss: f32,
}

fn pattern(at: vec2<f32>, square: i32, level: i32) -> vec4<f32> {
    let side = i32(textureDimensions(grain, level).x) / 2;
    let offset = vec2<i32>(square % 2, square / 2) * side;
    let cell = vec2<i32>(fract(at / 256.0) * f32(side));
    return textureLoad(grain, offset + cell, level);
}

// Mix the coarser pictures in gradually so that the surface stills in the distance.
fn coat_of(paint: vec3<f32>, surface: vec4<f32>, scale: f32, hand: bool) -> Coat {
    let finish = i32(surface.z + 0.5);
    let snowy = finish == SNOW || (finish == GROUND && paint.b > paint.r && paint.b > 0.11);
    let metal = finish == IRON || finish == BRASS || finish == BLUED;
    let wood = finish == TIMBER || finish == VARNISH || finish == BARK || finish == END_GRAIN;
    let cloth = finish == CLOTH;
    let square = select(select(select(STONE, IRON, metal), TIMBER, wood), SNOW, snowy);
    let width = select(5.5, 3.5, snowy) * select(1.0, 1.65, hand);
    let at = floor(surface.xy * width);
    let lod = clamp(log2(max(scale * width, 1.0)) - 0.28, 0.0, 5.0);
    let level = i32(lod);
    let first = pattern(at, square, level);
    let next = pattern(at, square, min(level + 1, 5));
    let relief = mix(first, next, fract(lod));
    let value = relief.r - 0.5;
    var slope = relief.gb - 0.5;
    let mask = relief.a;
    var color = paint;
    var gloss = 0.045;
    var depth = 0.5;
    var contrast = 0.86;
    if finish == LENS {
        return Coat(color, vec2<f32>(0.0), 1.0);
    } else if hand && finish == MATT {
        // Porcelain insulators and the enamel face of the pressure gauge.
        return Coat(color * exp2(value * 0.26), slope * 0.035, 0.1);
    } else if finish == GLACIER {
        // Pale veins below the blue face. A thin shelf of trapped air
        // catches the light on only one side of each fracture.
        let p = surface.xy;
        let deep = pattern(floor(p * vec2<f32>(1.95, 4.0)), STONE, max(0, level - 1));
        let band = p.y * 0.21 + p.x * 0.073 + deep.a * 0.27 + value * 0.06;
        let layer = smoothstep(0.39, 0.51, fract(band)) * (1.0 - smoothstep(0.51, 0.65, fract(band)));
        let fault = abs(deep.a + value * 0.19 - 0.41);
        let ice = (1.0 - smoothstep(0.002, 0.044, fault)) * (1.0 - smoothstep(0.12, 0.65, scale));
        let air = 0.11 * layer * mask + 0.42 * ice * (1.0 - mask);
        color = mix(paint * (0.50 + deep.a * 0.85), vec3<f32>(0.52, 0.86, 0.90), air);
        gloss = 0.75 - 0.36 * layer - air;
        depth = 0.16;
        contrast = 0.69;
    } else if finish == BLUED {
        // Long, fine streaks follow the direction of the lathe.
        let brushed = pattern(floor(surface.xy * vec2<f32>(1.85, 8.5)), TIMBER, level).a;
        color = paint * (0.67 + 0.28 * brushed + 0.16 * mask);
        gloss = 0.53 + value * 0.26 + 0.12 * brushed;
        depth = 0.04;
        contrast = 0.67;
    } else if metal {
        // Paint breaks up from the sides of each patch of rust. The rim is bare metal.
        let rust = smoothstep(0.75, 1.0, mask) * surface.w * select(0.44, 0.03, hand);
        let edge = (1.0 - smoothstep(0.0, 0.038, abs(mask - 0.76))) * surface.w * 0.48;
        let bare = select(vec3<f32>(0.31, 0.34, 0.34), vec3<f32>(0.72, 0.48, 0.21), finish == BRASS);
        let oxide = select(vec3<f32>(0.088, 0.036, 0.015), vec3<f32>(0.022, 0.13, 0.10), finish == BRASS);
        color = mix(mix(paint, oxide, rust * 0.78), bare, edge * 0.11);
        gloss = clamp(0.40 + 0.48 * value + edge - rust + select(0.0, 0.14, hand), 0.05, 1.0);
        depth = select(0.21, 0.07, hand) + rust * 0.54;
        contrast = select(1.13, 0.64, hand);
    } else if finish == BARK {
        let fibre = pattern(floor(surface.xy * vec2<f32>(2.5, 14.0)), TIMBER, min(level + 1, 5));
        color *= vec3<f32>(1.23, 1.08, 0.94) * (0.28 + 0.67 * mask + 1.12 * fibre.a);
        slope = mix(slope, fibre.gb - 0.5, 0.6);
        depth = 0.37;
        contrast = 1.56;
    } else if finish == END_GRAIN {
        // The last coordinate on a cross section is the radius of the log.
        let p = surface.xy;
        let d = length(p * vec2<f32>(0.97, 1.04) + vec2<f32>(0.16, -0.12)) + value * 0.37;
        let edge = smoothstep(0.78, 0.9, d / surface.w);
        let ring = abs(fract(1.95 * d + 0.19 * mask) - 0.5);
        let split = smoothstep(0.25, 0.73, p.x / surface.w) * (1.0 - smoothstep(0.02, 0.08, abs(p.y + 0.21 * value)));
        let line = (0.32 * (1.0 - smoothstep(0.04, 0.2, ring)) + 0.64 * split) * (1.0 - smoothstep(0.06, 0.26, scale));
        color *= mix(vec3<f32>(2.85, 2.27, 1.72) * (1.0 - line), vec3<f32>(0.8), edge);
        depth = 0.17;
    } else if wood {
        color *= mix(vec3<f32>(0.87, 0.79, 0.68), vec3<f32>(1.14, 1.18, 1.24), mask);
        gloss = select(0.065, 0.24, finish == VARNISH) + 0.09 * mask;
        depth = select(0.18, 0.055, finish == VARNISH);
        contrast = select(0.96, 1.34, finish == VARNISH);
    } else if snowy {
        // Powder settles in the troughs. Only a few ice crystals turn towards the sky.
        color *= mix(vec3<f32>(0.84, 0.94, 1.02), vec3<f32>(1.1, 1.06, 1.0), relief.r);
        gloss = 0.05 + 0.46 * mask;
        depth = 0.62;
        contrast = 0.88;
    } else if cloth {
        let weave = select(-1.0, 1.0, fract((at.x + at.y) * 0.5) > 0.25);
        color *= 1.0 + weave * 0.062 * (1.0 - smoothstep(0.45, 1.0, scale * width));
        depth = select(0.35, 0.09, hand);
        contrast = 0.95;
    } else if finish == STONE || finish == GROUND || finish == BRICK {
        color *= mix(vec3<f32>(0.63, 0.78, 0.82), vec3<f32>(1.4, 1.22, 1.10), mask);
        depth = 0.7;
        contrast = 1.85;
        if finish == BRICK {
            // Stagger the joints by half a brick on alternate courses, as in raster::paint.
            // Mortar sits behind the chipped shoulders of the two neighbouring bricks.
            let p = at / width;
            let bed = p + vec2<f32>(4.0 * floor(p.y / 4.0), 0.0) - 0.5;
            let offset = vec2<f32>(8.0, 4.0);
            let side = bed - round(bed / offset) * offset;
            let broken = abs(side) + 0.39 * value - slope * 0.32;
            let distance = min(broken.x, broken.y);
            let close = 1.0 - smoothstep(0.21, 0.95, scale);
            let mortar = (1.0 - smoothstep(0.09, 0.52, distance)) * close;
            let lip = (1.0 - smoothstep(0.0, 0.48, abs(distance - 0.63))) * close;
            let outward = select(vec2<f32>(0.0, sign(side.y)), vec2<f32>(sign(side.x), 0.0), broken.x < broken.y);
            slope -= outward * lip * 0.63;
            color = mix(color, vec3<f32>(0.028, 0.027, 0.025), mortar * 0.68);
            color *= 1.0 + lip * 0.33;
            gloss += (0.28 + 0.13 * lip) * (1.0 - mortar) * (1.0 - mask);
        }
    }
    if finish == GROUND {
        // Runoff freezes in hollows. Keep the amber paint and the route markings clear.
        let damp = pattern(floor(surface.xy * 1.3), STONE, max(0, level - 2));
        let pool = smoothstep(0.49, 0.76, damp.a + 0.38 * value);
        let pale = max(max(paint.r, paint.b), paint.g);
        let tint = min(min(paint.r, paint.b), paint.g);
        let ice = pool * smoothstep(0.09, 0.62, tint / max(pale, 0.001)) * (1.0 - smoothstep(0.25, 0.73, pale));
        gloss = mix(gloss, 0.86, ice);
        slope = mix(slope, (damp.gb - 0.5) * 0.33, ice);
        color = mix(color, color * vec3<f32>(0.44, 0.57, 0.67), ice);
        color *= 1.0 + (damp.r - 0.5) * 0.82;
    }
    // Reserve the highest step for the glass of the telescope and the lance.
    return Coat(color * exp2(value * contrast), slope * depth, min(gloss, 0.99));
}

// One float per colour on the deep canvas. The range below 32 holds the paint (even
// a white pixel times the brightest Coat is below 16 before weathering). Store the
// direction of the surface as two octahedral coordinates and the shine above it.
// This keeps thin things like wires lit without guessing their slope from neighbouring depths.
fn enamel(paint: vec3<f32>, normal: vec3<f32>, gloss: f32) -> vec3<f32> {
    let n = normal / max(dot(abs(normal), vec3<f32>(1.0)), 0.00001);
    let folded = (1.0 - abs(n.yx)) * select(vec2<f32>(-1.0), vec2<f32>(1.0), n.xy >= vec2<f32>(0.0));
    let oct = select(n.xy, folded, n.z < 0.0);
    let extra = round(vec3<f32>(oct * 0.5 + 0.5, gloss) * 255.0);
    return min(paint, vec3<f32>(31.99)) + extra * 32.0;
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
    let dx = dpdx(seen.world);
    let dy = dpdy(seen.world);
    let across_grain = dpdx(seen.grain);
    let down_grain = dpdy(seen.grain);
    let du = across_grain.xy;
    let dv = down_grain.xy;
    let scale = sqrt(max(length(du) * length(dv), 0.000001));
    var side = normalize(cross(dx, dy));
    if dot(seen.normal, seen.normal) > 0.0000001 {
        side = normalize(seen.normal);
    }
    let normal = side * sign(dot(side, view.world_position - seen.world));
    let cell = vec2<u32>(seen.position.xy) % 4u;
    let order = f32((((cell.x ^ cell.y) & 1u) << 3u) | ((cell.y & 1u) << 2u) | ((cell.x ^ cell.y) & 2u) | ((cell.y & 2u) >> 1u));
    let is_cut = shown > 0.0 && seen.share.x > shown;
    let is_wall = (tag >> 31u) == 1u;
    var is_there = solid * 16.0 > order;
    var tone = 1.0;
    if kind == PERSON {
        // Look past a limb crossing the eye, particularly the grab rails of the custodian.
        let close = distance(seen.world, view.world_position);
        is_there = is_there && 16.0 * smoothstep(0.39, 0.83, close) > order;
    } else if kind == PLAN {
        // The second nearest side of the bounding box lies along a rim.
        let local = seen.grain.xyz;
        let width = abs(across_grain) + abs(down_grain);
        let d = min(local, 1.0 - local) / max(width.xyz, vec3<f32>(0.007));
        let rim = min(max(d.x, d.y), max(d.z, min(d.x, d.y)));
        let hatch = abs(fract(seen.grain.w) - 0.5);
        let edge = rim < 1.65;
        let ink = edge || hatch < clamp(width.w * 0.46, 0.022, 0.1);
        tone = select(0.15, 0.33, edge);
        is_there = ink && solid * 32.0 > order;
    } else if kind == HAZE {
        // Thick in the middle, and thin where it frays.
        let puff = cloud(seen, solid);
        is_there = puff.x * 38.0 > order;
        tone = puff.y;
    }
    let leaves = i32(seen.grain.z + 0.5) == SPRAY;
    if leaves && texel.a > 0.35 {
        // The small pictures average in black around the needles. Undo it in
        // linear light. A partly covered pixel here is never a luminous one.
        texel = vec4<f32>(texel.rgb / max(texel.a * texel.a, 0.16), 1.0);
    }
    if texel.a < 0.5 || is_cut || (is_wall && is_in_the_way(seen.world)) || !is_there {
        discard;
    }
    // Break the edges of close paint into smaller steps. Keep holes, signs and fire intact.
    let near = 1.0 - smoothstep(0.12, 0.55, scale);
    if near > 0.0 && !leaves && kind != HAZE && kind != PLAN && seen.share.y > 0.0 && texel.a > 0.9 {
        let bent = pattern(floor(seen.grain.xy * 5.5), STONE, 0).gb - 0.5;
        let other = textureLoad(picture, vec2<i32>(at + bent * (0.8 * near)), 0);
        if other.a > 0.9 {
            texel = mix(texel, other, near * 0.72);
        }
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
        let edge = 1.0 - abs(dot(normal, normalize(view.world_position - seen.world)));
        let ink = part * part;
        let cyan = vec3<f32>(0.082, 0.26, 0.18) * ink.b;
        paint = (ink + cyan) * (tone + 0.08 * edge * edge);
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
        } else {
            // Light through a pane of old glass falls off towards its rolled edges.
            let glass = pattern(floor(seen.grain.xy * vec2<f32>(5.0, 2.0)), IRON, 0);
            let across = abs(dot(normal, normalize(view.world_position - seen.world)));
            paint *= mix(1.0, 0.57 + glass.r * 0.38 + 0.18 * across, near);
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
    if kind != GLOWS && kind != HAZE {
        let coat = coat_of(paint, seen.grain, scale, kind == HANDS);
        let across = dx * dv.y - dy * du.y;
        let along = dy * du.x - dx * dv.x;
        let stretch = max(max(length(across), length(along)), 0.000000001);
        let slope = (across * coat.slope.x + along * coat.slope.y) * sign(du.x * dv.y - du.y * dv.x) / stretch;
        // Keep even the roughest snowfield facing up for ground shadows and warning lights.
        let n = normalize(normal + slope / max(1.0, length(slope) * 1.7));
        // Model space for the lamps has z up.
        // The blue range from 2 up is reserved for the flash of a hit, even on the whitest fur.
        let blue = select(coat.color.b, min(coat.color.b, 1.99), kind == PERSON);
        paint = enamel(select(vec3<f32>(coat.color.rg, blue), paint, heat > 0.0), n.xzy, coat.gloss);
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
