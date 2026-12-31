import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Light {
    // Position and radius in model space, where a tile is 16 wide.
    place: vec4<f32>,
    // Color, power.
    color: vec4<f32>,
    // Radius and power of the lit air around the lamp, what the lamp reaches, shadow mode (0 none, 1 scenery, 2 also figures).
    halo: vec4<f32>,
    // From source to focus and the radius there. Zero for an ordinary lamp.
    cone: vec4<f32>,
}

struct Figure {
    // Position in model space, and the light in which it casts a shadow.
    place: vec4<f32>,
    // First column of its picture from above, counted from where it stands. How dark its shadow is, and how
    // far it goes from its place with 128 times its height.
    corner: vec4<f32>,
}

struct Strike {
    // Origin, inner and outer radius (or half-width and length) in tiles.
    shape: vec4<f32>,
    // Direction along a lane, style and elapsed fraction.
    trace: vec4<f32>,
}

struct Warnings {
    counts: vec4<f32>,
    strikes: array<Strike, 16>,
    walls: array<vec4<f32>, 96>,
}

// Two bits per tile. The same floor slides past both cameras.
struct Glaze {
    corner: vec4<f32>,
    rows: array<vec4<u32>, 42>,
}

struct Lighting {
    // Light from the open sky, and what is left of it under a roof. Behind them how far the colours are
    // gone because one lies there, and how much warmth still runs through the picture after that.
    fill: vec4<f32>,
    indoors: vec4<f32>,
    // Sun or moon (w is set if it casts figure shadows), and the direction to it with a length of 1 along the ground.
    beam: vec4<f32>,
    beam_from: vec4<f32>,
    // First column of the relief map, its side and the northern light.
    map: vec4<f32>,
    // Canvas centre, and the way on the screen to where a blow came from. Its length is its force.
    camera: vec4<f32>,
    // Canvas width and height, cold, fade.
    canvas: vec4<f32>,
    // Number of lights, seconds, number of figures, low warmth warning.
    count: vec4<f32>,
    // Where somebody looks from through one's own eyes, in model space. The last part is 1 then, up to 2 for
    // whoever is used to the dark of a house, and 0 from above.
    eye: vec4<f32>,
    // From there to the middle of the picture, and from the middle to its right and its upper edge. Behind
    // them the distances at which the haze begins and swallows everything, and how bright the day is.
    ahead: vec4<f32>,
    aside: vec4<f32>,
    above: vec4<f32>,
    // How far the wind has gone along both axes, how hard it blows at the moment, and the storm.
    wind: vec4<f32>,
    // The gorge under the bridge: where its far and its near edge are along the line, and how deep it is.
    // And how much of the mist outside one sees out of the train.
    gorge: vec4<f32>,
    // The numbers of the lamps whose light can show: outside, under a roof, and those with a halo. Behind them how
    // many of each there are. The fourth count is the number of crew figures.
    shown: array<vec4<f32>, 24>,
    shown_count: vec4<f32>,
    lights: array<Light, 24>,
    figures: array<Figure, 12>,
    warnings: Warnings,
    glaze: Glaze,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> lighting: Lighting;
// Alpha is 1 minus the height of a pixel in 255ths. Through one's own eyes it is how far away it is, below zero
// for people.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var canvas: texture_2d<f32>;
// Bottom and top of up to two solid stretches above each column of ground.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var solids: texture_2d<f32>;
// Red is the cold at which the ice reaches a pixel, green its brightness.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var frost: texture_2d<f32>;
// Contact shade, the height it lies at, roof. Alpha in the first texels of a block is the highest
// top in it, the same with roofs, and the highest and farthest possible beam blockers. The
// row below holds the first two for each patch.
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var floors: texture_2d<f32>;

// For each lamp the distances between which something may stand between a patch and it.
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var ways: texture_2d<f32>;

// The people in sight, side by side, each like a piece of `solids`.
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var figures: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var mountains: texture_2d<f32>;

const COLUMN: f32 = 2.0;
const BLOCK: i32 = 8;
const PATCH: i32 = 4;
const STEPS: i32 = 100;
// The shadow of the sun or moon thins out between these distances. The map ends soon after.
const THINS_FROM: f32 = 120.0;
const BEAM_REACH: f32 = 176.0;
// Farther than any light reaches.
const NEVER: f32 = 10000.0;
// Along each side of a pixel through one's own eyes. `SAMPLES` in src/view.rs.
const SAMPLES: i32 = 2;
// A lamp is this large, so its own housing does not put it out.
const LAMP: f32 = 11.0;
// Nor does the post it stands on.
const POST: f32 = 6.0;
const RIM: f32 = 0.5;
// Half the length, half the thickness and the height of the board on which somebody is painted.
const BOARD: vec3<f32> = vec3<f32>(28.0, 7.0, 95.0);
// The edge of a person towards the strongest lamp, and what is left of it where nothing shines.
const PERSON_RIM: f32 = 0.36;
const PERSON_RIM_IN_THE_DARK: vec3<f32> = vec3<f32>(0.15, 0.19, 0.24);
const PERSON_AT_NIGHT: vec3<f32> = vec3<f32>(0.2, 0.235, 0.29);
// Between these heights everything under a roof is inside the train.
const FLOOR: f32 = 10.0;
const CEILING: f32 = 64.0;
// Half the width of a car. Light on its way out through a window starts there.
const HALF_CAR: f32 = 32.0;
// Lowest and highest place of its windows.
const WINDOWS: vec2<f32> = vec2<f32>(32.0, 58.0);
// The number of the light that stands for the sun or moon.
const BEAM: i32 = 24;
const INDOORS: f32 = 1.0;
// How far a hard blow runs in from the edges, away from where it came from and towards it, in pixels.
const BLEEDS: vec2<f32> = vec2<f32>(4.0, 76.0);
const BLOOD: vec3<f32> = vec3<f32>(0.4, 0.016, 0.012);
const THROUGH_WINDOWS: f32 = 2.0;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

fn column_at(place: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(floor(place / COLUMN) - lighting.map.xy);
}

fn is_mapped(column: vec2<i32>) -> bool {
    return all(column >= vec2<i32>(0)) && all(column < vec2<i32>(i32(lighting.map.z)));
}

// How far it is from a place in a square of columns to its edge.
fn way_out(place: vec2<f32>, square: vec2<i32>, side: i32, way: vec2<f32>) -> f32 {
    let ahead = vec2<f32>(way >= vec2<f32>(0.0));
    let edge = ((vec2<f32>(square) + ahead) * f32(side) + lighting.map.xy) * COLUMN;
    let left = abs(edge - place) / (abs(way) + 0.0001);
    return min(left.x, left.y) + 0.1;
}

// How far a height is above or below what stands in a column, negative inside it.
fn gap_to(solid: vec4<f32>, height: f32) -> f32 {
    if solid.y == 0.0 {
        return 1000.0;
    }
    let low = max(solid.x - height, height - solid.y);
    let high = max(solid.z - height, height - solid.w);
    return select(min(low, high), low, solid.w == 0.0);
}

// Whether nothing stands right behind a pixel in this direction of the screen, 0 to 1.
fn edge_towards(towards: vec2<f32>, pixel: vec2<f32>, height: f32) -> f32 {
    let step = round(normalize(towards));
    let beside = clamp(vec2<i32>(pixel + step), vec2<i32>(0), vec2<i32>(lighting.canvas.xy) - 1);
    let behind = height - (1.0 - textureLoad(canvas, beside, 0).a) * 255.0;
    return smoothstep(8.0, 14.0, behind * 3.0 - step.y * 2.0);
}

// A direction of the model on the screen, y down.
fn on_screen(way: vec3<f32>) -> vec2<f32> {
    return vec2<f32>(way.x - way.y, (way.x + way.y) * 0.5 - way.z);
}

fn toned(open: f32) -> f32 {
    // Few tones, like the rest of the picture.
    return ceil(clamp(open, 0.0, 1.0) * 3.0) / 3.0;
}

// Whether a place, counted from the feet of a figure, is on the board on which the figure is painted.
fn is_on_board(from_feet: vec3<f32>) -> bool {
    return abs(from_feet.x + from_feet.y) < BOARD.y && abs(from_feet.x) < BOARD.x && from_feet.z > 0.5 && from_feet.z < BOARD.z;
}

// Each figure occupies a square. Wide machines need more columns than a person.
fn figure_column(i: i32, cell: vec2<i32>) -> vec4<f32> {
    let side = i32(textureDimensions(figures, 0).y);
    if all(cell >= vec2<i32>(0)) && all(cell < vec2<i32>(side)) {
        return textureLoad(figures, cell + vec2<i32>(i * side, 0), 0);
    }
    return vec4<f32>(0.0);
}

// How much light gets past the people. Nobody casts a shadow on themselves.
fn past_figures(place: vec3<f32>, start: vec3<f32>, way: vec2<f32>, rise: f32, reach: f32, blur: f32, lamp: i32) -> f32 {
    var past = 1.0;
    let count = i32(lighting.count.z);
    for (var i = 0; i < count; i++) {
        let figure = lighting.figures[i];
        // From above it has one shadow, or it would look like two figures.
        let is_among_them = lighting.eye.w > 0.0;
        if i32(figure.place.w) != lamp && !is_among_them {
            continue;
        }
        // Whoever carries a light does not stand in its way.
        if is_among_them
            && lamp != BEAM
            && length(lighting.lights[lamp].place.xy - figure.place.xy) < 12.0
            && lighting.lights[lamp].place.z < figure.place.z + floor(figure.corner.w / 128.0)
        {
            continue;
        }
        let offset = start - figure.place.xyz;
        let along = -dot(offset.xy, way);
        let aside = length(offset.xy + way * along);
        let is_own = is_on_board(place - figure.place.xyz) || (length(place.xy - figure.place.xy) < 15.0 && place.z > figure.place.z + 2.0);
        let extent = i32(figure.corner.w);
        let wide = f32(extent % 128);
        if is_own || aside > wide || along < -wide || along > reach + wide {
            continue;
        }
        var open = 1.0;
        // In the same steps for everybody, only later. Otherwise the shadow would shimmer.
        let span = max(24.0, ceil(wide / 1.5) * 1.5);
        var at = max(along - span, 0.0);
        at += ceil(max(along - wide - at, 0.0) / 1.5) * 1.5;
        let end = min(along + wide, reach);
        // Whatever passes high enough over the head is not in the shadow.
        if offset.z + rise * select(at, end, rise < 0.0) >= f32(extent / 128) + blur * end + 0.8 {
            continue;
        }
        // At most a full diameter in steps of 1.5 model pixels.
        for (var step = 0; step < 170; step++) {
            if at >= end || open <= 0.0 {
                break;
            }
            let cell = vec2<i32>(floor((offset.xy + way * at) / COLUMN) - figure.corner.xy);
            let solid = figure_column(i, cell) * 255.0;
            open = min(open, gap_to(solid, offset.z + rise * at) / (blur * at + 0.8));
            at += 1.5;
        }
        past *= 1.0 - (1.0 - toned(open)) * select(figure.corner.z, 1.0, is_among_them);
    }
    return past;
}

// Walks from a point towards a light, along the ground in the direction `way` and up by `rise` per
// pixel, between two distances. Returns how much of the light gets through. `blur` widens the edge
// with the distance, and from `thins` on what stands in the way counts less and less. `roofs` is 1
// when a roof can be in the way.
fn open_way(start: vec3<f32>, way: vec2<f32>, rise: f32, near: f32, reach: f32, blur: f32, thins: f32, roofs: i32) -> f32 {
    let stride = min(COLUMN, 2.5 / max(abs(rise), 0.01));
    // Always looks at multiples of the stride, however the blocks lie. If not, shadows shimmer while
    // the land moves under the blocks.
    var at = ceil(near / stride) * stride;
    var open = 1.0;
    var block = vec2<i32>(-1);
    var patch_here = vec2<i32>(-1);
    for (var i = 0; i < STEPS; i++) {
        if at >= reach {
            break;
        }
        let place = start.xy + way * at;
        let height = start.z + rise * at;
        let column = column_at(place);
        if !is_mapped(column) {
            break;
        }
        if any(column / BLOCK != block) {
            block = column / BLOCK;
            let highest = textureLoad(floors, block * BLOCK + vec2<i32>(roofs, 0), 0).a * 255.0;
            let through = way_out(place, block, BLOCK, way);
            let edge = blur * (at + through) + 0.8;
            if min(height, height + rise * min(through, reach - at)) >= highest + edge {
                at = ceil((at + through) / stride) * stride;
                continue;
            }
        }
        if any(column / PATCH != patch_here) {
            patch_here = column / PATCH;
            let highest = textureLoad(floors, patch_here * PATCH + vec2<i32>(roofs, 1), 0).a * 255.0;
            let through = way_out(place, patch_here, PATCH, way);
            let edge = blur * (at + through) + 0.8;
            if min(height, height + rise * min(through, reach - at)) >= highest + edge {
                at = ceil((at + through) / stride) * stride;
                continue;
            }
        }
        let solid = textureLoad(solids, column, 0) * 255.0;
        open = min(open, max(gap_to(solid, height) / (blur * at + 0.8), (at - thins) / (BEAM_REACH - THINS_FROM)));
        if open <= 0.0 {
            return 0.0;
        }
        at += stride;
    }
    return toned(open);
}

// How much a side is turned towards a light. Without a normal it always is.
fn turned_to(normal: vec3<f32>, way: vec3<f32>) -> f32 {
    if all(normal == vec3<f32>(0.0)) {
        return 1.0;
    }
    if lighting.eye.w > 0.0 {
        let facing = dot(normal, way / max(length(way), 0.0001));
        return smoothstep(-0.19, 0.25, facing) * (0.32 + 0.74 * max(0.0, facing));
    }
    return smoothstep(-0.12, 0.4, dot(normal, normalize(way)));
}

// What the lamps give to a place, and the brightest of them with the way to it.
struct Shine {
    light: vec3<f32>,
    brightest: vec3<f32>,
    towards: vec3<f32>,
    glint: vec3<f32>,
}

// Distance across a reflected ray, the rise and strength of the reflected
// light. The cuts in the highlight are fixed to the material, so they go
// past the viewer with the paving even while the train is moving.
struct Surface {
    towards: vec2<f32>,
    slope: vec2<f32>,
    split: f32,
    power: f32,
}

fn finish_at(place: vec3<f32>, floor_pixel: bool) -> Surface {
    var surface = Surface(vec2<f32>(0.0), vec2<f32>(0.0), 0.0, 0.0);
    if !floor_pixel || place.z >= FLOOR || lighting.glaze.corner.z == 0.0 {
        return surface;
    }
    let p = place.xy - lighting.glaze.corner.xy;
    let at = vec2<i32>(floor(p / 16.0));
    if any(at < vec2<i32>(0)) || at.x >= 64 || at.y >= 42 {
        return surface;
    }
    let word = lighting.glaze.rows[at.y][at.x / 16];
    let kind = (word >> (2u * (u32(at.x) & 15u))) & 3u;
    if kind == 0u {
        return surface;
    }
    let eye = select(vec3<f32>(1.0), lighting.eye.xyz - place, lighting.eye.w > 0.0);
    let far = max(length(eye.xy), 0.001);
    surface.towards = eye.xy / far;
    surface.slope = normalize(vec2<f32>(far, max(eye.z, 0.0)));
    let grain = vec2<f32>(p.x - p.y, (p.x + p.y) * 0.5);
    let cut = hash(floor(grain / vec2<f32>(8.0, 1.0)));
    let shard = hash(floor(p * 0.5));
    let wet = kind == 3u;
    let ice_sheet = kind == 2u;
    let level = select(select(0.13, 0.25, ice_sheet), 0.42, wet);
    surface.split = (cut - 0.5) * select(7.5, 3.2, wet);
    surface.power = level * (0.32 + cut + shard * 0.31);
    if cut < select(0.37, 0.22, wet) {
        surface.power *= 0.1;
    }
    return surface;
}

// Look toward the image of the lamp under the ground. A rough surface
// stretches the image along the ray while a wet one holds a sharp core.
fn reflected(surface: Surface, to_lamp: vec3<f32>) -> f32 {
    let way = surface.towards;
    let along = -dot(to_lamp.xy, way);
    let across = dot(to_lamp.xy, vec2<f32>(way.y, -way.x)) + surface.split;
    let shift = dot(vec2<f32>(to_lamp.z, -along), surface.slope);
    let width = min(9.0, 2.4 + to_lamp.z * 0.058);
    let height = 11.0 + min(to_lamp.z * 0.61, 58.0);
    let left = vec2<f32>(across, shift) / vec2<f32>(width, height);
    let gloss = max(0.0, 1.0 - dot(left, left));
    let streak = max(0.0, 1.0 - abs(left.x * 2.0)) * max(0.0, 1.0 - abs(left.y * 0.72));
    return (gloss * gloss + streak) * surface.power;
}

// `start` is where the ways to the lamps begin, a little off the place itself.
// The same edge lights a wall, the snow beneath it and the dust between.
// Work in model space so the beam does not turn with the camera.
fn cone_light(cone: vec4<f32>, to_light: vec3<f32>) -> f32 {
    let along = -dot(to_light, cone.xyz) / max(dot(cone.xyz, cone.xyz), 1.0);
    if along <= 0.0 {
        return 0.0;
    }
    let spread = 2.0 + cone.w * along;
    let edge = length(to_light + cone.xyz * along) / spread;
    return 1.0 - smoothstep(0.57, 1.0, edge);
}

fn shine_on(place: vec3<f32>, start: vec3<f32>, normal: vec3<f32>, column: vec2<i32>, is_indoors: bool, floor_pixel: bool) -> Shine {
    var found = Shine(vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0));
    let surface = finish_at(place, floor_pixel);
    // Walls keep light in or out. What falls through the windows is a light of its own.
    let count = i32(select(lighting.shown_count.x, lighting.shown_count.y, is_indoors));
    for (var nth = 0; nth < count; nth++) {
        let i = i32(select(lighting.shown[nth].x, lighting.shown[nth].y, is_indoors));
        let source = lighting.lights[i];
        let to_light = source.place.xyz - start;
        let along = length(to_light.xy);
        if along >= source.place.w {
            continue;
        }
        // Above the lamp its light ends sooner, and so it does in the gorge.
        let up = select(min(to_light.z, 0.0), to_light.z, place.z < -1.0);
        let away = length(vec2<f32>(along, up)) / source.place.w;
        let reach = max(1.0 - away, 0.0);
        var power = source.color.a * reach * reach * (3.0 - 2.0 * reach) * turned_to(normal, to_light);
        if source.cone.w > 0.0 {
            // The unshielded rear of the lamp lights the railing and cabin.
            // This local spill falls off before the cone reaches the ground.
            let spill = 0.65 * (1.0 - smoothstep(25.0, 79.0, length(to_light)));
            power *= max(spill, cone_light(source.cone, to_light));
        }
        if power < 0.02 {
            continue;
        }
        let flat = max(along, 0.01);
        var far = max(length(to_light) - LAMP, 0.0) / length(to_light) * along;
        if !is_indoors {
            far = min(far, along - POST);
        }
        if source.halo.z == THROUGH_WINDOWS {
            let across = abs(to_light.x);
            if across < HALF_CAR + 6.0 {
                continue;
            }
            far = along * (across - HALF_CAR) / across;
            let at_wall = start.z + to_light.z * (across - HALF_CAR) / across;
            if at_wall < WINDOWS.x || at_wall > WINDOWS.y {
                continue;
            }
        }
        var open = 1.0;
        if source.halo.w > 0.0 {
            let way = to_light.xy / flat;
            let rise = to_light.z / flat;
            let blocked = textureLoad(ways, column / PATCH + vec2<i32>(i % 2, i / 2) * (i32(lighting.map.z) / PATCH), 0).rg * 255.0;
            if blocked.y > 0.0 {
                let near = max(max(blocked.x, 1.5), -start.z / max(rise, 0.01));
                open = open_way(start, way, rise, near, min(far, blocked.y), 0.08, NEVER, 0);
            }
            if source.halo.w > 1.0 && open > 0.0 {
                open *= past_figures(place, start, way, rise, far, 0.08, i);
            }
        }
        let shine = source.color.rgb * power * open;
        found.light += shine;
        // A wall that blocks the lamp also blocks its reflection.
        if surface.power > 0.0 && open > 0.0 && to_light.z > 3.0 {
            found.glint += shine * reflected(surface, source.place.xyz - place);
        }
        if shine.g > found.brightest.g {
            found.brightest = shine;
            found.towards = to_light;
        }
    }
    return found;
}

// How much of the sun or moon gets to a place.
fn beam_on(place: vec3<f32>, start: vec3<f32>, column: vec2<i32>, is_indoors: bool) -> f32 {
    let beam_from = lighting.beam_from.xyz;
    let block = column / BLOCK * BLOCK;
    let highest = textureLoad(floors, block + vec2<i32>(2, 0), 0).a * 255.0;
    let far = textureLoad(floors, block + vec2<i32>(3, 0), 0).a * 255.0 * COLUMN;
    // Once the lower edge of the widening beam clears the tallest possible
    // blocker it stays clear. Round the 0.8 edge allowance up for precision.
    var reach = min(far, BEAM_REACH);
    if beam_from.z > 0.06 {
        reach = min(reach, (highest + 1.0 - start.z) / (beam_from.z - 0.06));
    }
    // Nothing stands below the ground.
    let near = max(-start.z, 0.0) / max(beam_from.z, 0.01);
    var open = open_way(start, beam_from.xy, beam_from.z, near, reach, 0.06, THINS_FROM, 1);
    if lighting.beam.w > 0.0 && open > 0.0 && !is_indoors {
        open *= past_figures(place, start, beam_from.xy, beam_from.z, 200.0, 0.06, BEAM);
    }
    return open;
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

// A dithered band keeps the red distinct from the ice.
fn band(edge: f32, reach: f32, dots: f32) -> f32 {
    let deep = 1.0 - edge / reach;
    return clamp(floor(deep * 3.0 + dots) / 3.0, 0.0, 1.0);
}

// A blow comes in from one side. The warning on all four sides lasts until the player warms up.
fn wound(color: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let blow = lighting.camera.zw;
    let force = length(blow);
    let warning = lighting.count.w;
    if force < 0.02 && warning <= 0.0 {
        return color;
    }
    let size = lighting.canvas.xy;
    let beside = min(pixel, size - 1.0 - pixel);
    let edge = min(beside.x, beside.y);
    let at = vec2<i32>(pixel) % 2;
    let dots = f32((at.x * 2 + at.y * 3) % 4) / 4.0;
    var alpha = 0.0;
    if warning > 0.0 {
        let pulse = 0.82 + 0.18 * sin(lighting.count.y * 7.0);
        alpha = band(edge, 8.0 + warning * 30.0, dots) * sqrt(warning) * 0.76 * pulse;
    }
    if force >= 0.02 && edge < force * BLEEDS.y {
        let side = 0.5 + 0.5 * dot(normalize(pixel + 0.5 - size / 2.0), blow / force);
        let reach = force * mix(BLEEDS.x, BLEEDS.y, side * side);
        alpha = max(alpha, band(edge, reach, dots) * 0.95);
    }
    return mix(color, BLOOD, alpha);
}

// The colours go and the dark closes in with the slow beat of a heart. Whoever gets up sees warmth run
// outwards through the picture.
fn brink(color: vec3<f32>, from_center: f32) -> vec3<f32> {
    let lifeless = lighting.fill.w;
    let revival = lighting.indoors.w;
    var seen = color;
    if lifeless > 0.0 {
        let grey = dot(color, vec3<f32>(0.3, 0.5, 0.2)) * vec3<f32>(0.62, 0.8, 1.0);
        let beat = pow(0.5 + 0.5 * sin(lighting.count.y * 4.0), 6.0);
        let dark = smoothstep(0.3 + 0.08 * beat, 1.15, from_center);
        seen = mix(seen, grey, lifeless * 0.92) * (1.0 - dark * lifeless * 0.8);
    }
    if revival > 0.0 {
        let wave = 1.0 - abs(from_center - (1.0 - revival) * 1.9) / 0.45;
        let warm = vec3<f32>(1.0, 0.52, 0.18) * revival;
        seen = seen * (1.0 + warm * 0.8) + warm * 0.3 * max(floor(wave * 4.0) / 4.0, 0.0);
    }
    return seen;
}

// Cold, pain and the end of a round lie over the picture, whoever looks from where. `pixel` counts in
// pixels of the flat canvas.
fn felt(seen: vec3<f32>, uv: vec2<f32>, pixel: vec2<f32>) -> vec4<f32> {
    let center = abs(uv - 0.5) * 2.0;
    var color = ice(seen, pixel);
    color *= 1.0 - smoothstep(0.6, 1.5, length(center)) * 0.6;
    color = brink(color, length(center));
    color = wound(color, pixel);
    return vec4<f32>(color * (1.0 - lighting.canvas.w), 1.0);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    if lighting.eye.w > 0.0 {
        return all_samples(mesh.uv);
    }
    return from_above(mesh.uv);
}

// The same slabs as Ground::is_clear. Only pixels inside a strike get here.
// A closed door can still cut the projection off after the warning starts.
fn behind_cover(origin: vec2<f32>, ray: vec2<f32>) -> bool {
    let way = select(ray, vec2<f32>(0.000001), abs(ray) < vec2<f32>(0.000001));
    let inverse = vec2<f32>(1.0) / way;
    for (var i = 0; i < i32(lighting.warnings.counts.y); i++) {
        let wall = lighting.warnings.walls[i];
        let first = (wall.xy - origin) * inverse;
        let last = (wall.zw - origin) * inverse;
        let enter = min(first, last);
        let leave = max(first, last);
        if max(0.0, max(enter.x, enter.y)) <= min(1.0, min(leave.x, leave.y)) {
            return true;
        }
    }
    return false;
}

// The colour left in the snow by a broken machine. Friendly effects
// grow out from the centre. Reserve bright, solid borders for danger.
fn residue(kind: i32, delta: vec2<f32>, distance: f32, reach: f32, t: f32) -> vec3<f32> {
    let r = distance / reach;
    let rim = 1.0 - smoothstep(0.94, 1.0, r);
    let fade = (1.0 - smoothstep(0.87, 1.0, t)) * rim;
    let bed = floor(delta * 8.0);
    let grain = hash(bed);
    let angle = atan2(delta.y, delta.x + 0.00001);
    let spread = smoothstep(0.0, 0.16, t * 3.0 - r * 0.14);
    if kind == 6 {
        // Translucent sap. The thin outer meniscus catches the light.
        let lip = r + sin(angle * 5.0 + 1.0) * 0.049 + sin(angle * 9.0) * 0.058 + grain * 0.079;
        let edge = (1.0 - smoothstep(0.009, 0.054, abs(lip - 0.85))) * 0.28;
        let pool = (1.0 - smoothstep(0.84, 0.9, lip)) * (0.057 + 0.085 * grain);
        let fleck = smoothstep(0.974, 1.0, grain) * (0.49 + 0.44 * sin(angle * 5.0 + 42.0 * t));
        return vec3<f32>(0.31, 1.0, 0.41) * fade * spread * (edge + pool + fleck);
    }
    if kind == 7 {
        // Crossed ropes and pale knots. Draw the weave in world space so
        // the diamond openings lie flat in either camera.
        let knot = abs(fract((delta + sin(delta.yx * 1.6) * 0.078) * 1.6 + 0.5) - 0.5);
        let thread = 1.0 - smoothstep(0.014, 0.106, min(knot.x, knot.y));
        let knots = 1.0 - smoothstep(0.05, 0.169, length(knot));
        let edge = 1.0 - smoothstep(0.012, 0.044, abs(0.93 - r));
        return (vec3<f32>(0.74, 0.82, 0.53) * (thread * 0.235 + edge * 0.18)
            + vec3<f32>(0.43, 0.91, 0.82) * knots * 0.36) * fade * spread;
    }
    if kind == 8 {
        // Low clouds caught in the draught under a sickroom door.
        let ripple = sin(delta.x * 2.6 - t * 11.0) + cos(delta.y * 3.1 + t * 7.0);
        let twist = sin(distance * 5.0 + ripple + 9.0 * t);
        return vec3<f32>(0.58, 0.26, 0.98) * fade * spread * (0.08 + 0.18 * smoothstep(0.23, 1.0, twist));
    }
    if kind == 9 {
        let arm = sin(3.0 * angle + 15.0 * r + 19.0 * t);
        let streak = smoothstep(0.78, 1.0, arm);
        return vec3<f32>(0.69, 0.31, 1.0) * rim * (1.0 - 0.72 * r) * (0.053 + 0.39 * streak);
    }
    if kind == 10 {
        // A whorl of leaves, then tiny points of pollen.
        let leaf = abs(sin(5.0 * angle + 2.0 * r));
        let sprout = (1.0 - smoothstep(0.48, 0.6, leaf + 2.2 * abs(r - 0.54))) * 0.16;
        let pollen = smoothstep(0.944, 1.0, grain) * (0.46 + 0.39 * sin(36.0 * t + angle));
        return (vec3<f32>(0.26, 0.91, 0.18) * (0.038 + sprout)
            + vec3<f32>(1.0, 0.86, 0.38) * pollen) * fade * spread;
    }
    if kind == 11 {
        let coal = smoothstep(0.82, 1.0, grain) * (0.32 + 0.29 * sin(51.0 * t + 5.0 * distance));
        return vec3<f32>(1.0, 0.30, 0.04) * (0.14 + coal) * fade * (1.0 - r * 0.71);
    }
    if kind == 12 || kind == 13 {
        let fire = vec3<f32>(1.0, 0.56, 0.073);
        let ice = vec3<f32>(0.23, 0.74, 1.0);
        let dash = smoothstep(0.23, 0.64, sin(32.0 * angle));
        let tick = (1.0 - smoothstep(0.008, 0.038, abs(r - 0.94))) * dash;
        let fuse = 1.0 - smoothstep(0.009, 0.056, abs(r - t));
        return select(fire, ice, kind == 13) * rim * (0.025 + 0.4 * tick + 0.39 * fuse);
    }
    if kind == 14 {
        let spoke = abs(sin(3.0 * angle)) * r;
        let flake = 1.0 - smoothstep(0.009, 0.052, spoke);
        let point = abs(fract((r - spoke * 0.29) * 5.0) - 0.5);
        let tine = (1.0 - smoothstep(0.016, 0.135, point)) * (1.0 - smoothstep(0.0, 0.28, spoke));
        return vec3<f32>(0.42, 0.79, 1.0) * fade * (0.041 + max(flake, tine) * 0.58) * (1.0 - t);
    }
    // A current runs out along the copper traces three times.
    let path = abs(sin(angle * 6.0 + floor(10.0 * r) * 0.38));
    let pulse = 1.0 - smoothstep(0.012, 0.33, abs(fract(t * 3.0) * 1.7 - r));
    let trace = 1.0 - smoothstep(0.033, 0.23, path * r);
    return vec3<f32>(0.16, 0.85, 1.0) * fade * (trace * (0.066 + 0.46 * pulse) + 0.077 * pulse);
}

// A moving line tells how long there is left. The edge stays put on the
// actual reach of the blow. Plungers come from above and ignore cover.
fn warning_light(at: vec2<f32>) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    for (var i = 0; i < i32(lighting.warnings.counts.x); i++) {
        let strike = lighting.warnings.strikes[i];
        let origin = strike.shape.xy;
        let delta = at - origin;
        let way = strike.trace.xy;
        let kind = i32(strike.trace.z);
        let t = strike.trace.w;
        let near = strike.shape.z;
        let far = strike.shape.w;
        let beam = kind == 16;
        let hammer = kind == 17;
        let lane = kind == 1 || kind == 4 || beam;
        let rod = kind == 3 || hammer;
        let ahead = dot(delta, way);
        let side = abs(dot(delta, vec2<f32>(-way.y, way.x)));
        let radius = length(delta);
        var margin = far - radius;
        if lane {
            margin = min(near - side, min(ahead, far - ahead));
        } else if !rod {
            margin = min(margin, radius - near);
        }
        if margin < -0.07 {
            continue;
        }
        if !rod && behind_cover(origin, delta) {
            continue;
        }

        let edge = 1.0 - smoothstep(0.02, 0.115, abs(margin));
        if beam {
            // Dashes while it warns, and then white hot along its middle.
            let burns = step(0.999, t);
            let core = 1.0 - smoothstep(0.0, near, side);
            let dash = step(0.5, fract(ahead * 1.3 - 5.0 * t));
            light = max(light, vec3<f32>(1.0, 0.13, 0.08) * mix(0.55 * dash, 1.5, burns) * smoothstep(-0.02, 0.06, margin)
                + vec3<f32>(1.0, 0.75, 0.6) * core * burns * 1.5);
            continue;
        }
        if kind == 18 {
            // Embers in the floor, up to where it burns.
            let heat = residue(11, delta, radius, far, t) * 1.7;
            let rim = edge * 0.5 * (1.0 - smoothstep(0.87, 1.0, t));
            light = max(light, heat + vec3<f32>(1.0, 0.3, 0.04) * rim);
            continue;
        }
        if kind >= 6 && !hammer {
            light = max(light, residue(kind, delta, radius, far, t));
            continue;
        }
        let urgent = smoothstep(0.68, 0.99, t);
        let inside = smoothstep(-0.06, 0.03, margin);
        var tint = vec3<f32>(1.0, 0.43, 0.045);
        var paint = 0.0;
        var sweep = 0.0;
        if lane {
            // Moving chevrons and a white-hot fuse between two guide rails.
            let notch = abs(fract((ahead + side * 0.86) * 0.82 - 1.7 * t) - 0.5);
            paint = (1.0 - smoothstep(0.025, 0.11, notch)) * 0.32;
            sweep = 1.0 - smoothstep(0.01, 0.38, abs(ahead - t * far));
            if kind == 4 {
                tint = vec3<f32>(1.0, 0.22, 0.04);
            }
        } else if hammer {
            // The shadow of what hangs over it, and a ring that closes until it comes down.
            paint = 0.14 + 0.3 * t * (1.0 - smoothstep(0.0, far, radius));
            sweep = 1.0 - smoothstep(0.02, 0.16, abs(radius - (1.0 - t) * far));
            tint = vec3<f32>(1.0, 0.16, 0.05);
        } else if rod {
            // Four sights close in on the impact point.
            let axis = min(abs(delta.x), abs(delta.y));
            let crosshair = (1.0 - smoothstep(0.03, 0.1, axis)) * smoothstep(0.18, 0.4, radius);
            paint = crosshair * 0.58;
            sweep = 1.0 - smoothstep(0.015, 0.14, abs(radius - (1.0 - t) * far));
            tint = vec3<f32>(1.0, 0.67, 0.06);
        } else {
            // A band of steam spreads outwards. The centre stays clear.
            let arc = abs(radius - mix(near, far, t));
            sweep = 1.0 - smoothstep(0.02, 0.20, arc);
            paint = 0.15 * (1.0 - smoothstep(0.05, 0.14, abs(fract((delta.x - delta.y) * 1.2) - 0.5)));
            tint = select(vec3<f32>(1.0, 0.095, 0.26), vec3<f32>(0.77, 0.12, 1.0), kind == 5);
        }
        let base = (0.058 + 0.082 * urgent + paint) * inside;
        let line = edge * (0.74 + 0.47 * urgent);
        let hot = sweep * inside * 0.72 + urgent * edge * 0.25;
        light = max(light, (base + line) * tint + mix(tint, vec3<f32>(1.0), 0.65) * hot);
    }
    return light;
}

// How far right of the middle of the train the near side of the bridge is, which hangs in the gorge.
const BRIDGE_SIDE: f32 = 82.0;

// The picture has the height of the ground where one looks down into the gorge, and one pixel more where the
// bridge hangs in it. How far down it is there follows from where the wall and the bridge stand.
fn down_the_gorge(place: vec2<f32>, height: f32) -> f32 {
    let gorge = lighting.gorge;
    if height > 1.5 || place.y <= gorge.x || place.y >= gorge.y {
        return 0.0;
    }
    let far = select(place.y - gorge.x, place.x - BRIDGE_SIDE, height > 0.5);
    return clamp(far, 0.0, gorge.z);
}

fn from_above(uv: vec2<f32>) -> vec4<f32> {
    let size = lighting.canvas.xy;
    let pixel = floor(uv * size);
    let scene = textureLoad(canvas, vec2<i32>(pixel), 0);

    var height = round((1.0 - scene.a) * 255.0);
    let screen = pixel + 0.5 - size / 2.0 + lighting.camera.xy;
    var place = vec3<f32>(vec2<f32>(0.5, -0.5) * screen.x + screen.y + height, height);
    let is_over_gorge = place.y > lighting.gorge.x && place.y < lighting.gorge.y;
    let sunk = down_the_gorge(place.xy, height);
    height -= sunk;
    place -= sunk;
    // What the viewer sees has free air towards the viewer, so rays start a little closer.
    var start = place + 3.0;
    var is_person = false;
    var coat = 0.0;
    var figure_contact = 1.0;
    var person_light = 0.0;
    // People get the light of the middle of the body, for they are painted on a board whose ends can
    // be in a wall or outside of the train.
    for (var i = 0; i < i32(lighting.count.z); i++) {
        let figure = lighting.figures[i];
        let from_feet = place - figure.place.xyz;
        // The upper half of the crew sprite bobs by -1 to +3 screen
        // pixels on a stride. Height comes from the unshifted texel.
        // Include that motion in the test, or a coat flashes on steps.
        let depth = from_feet.x + from_feet.y;
        let crew_pixel = i < i32(lighting.shown_count.w)
            && depth > -1.5 && depth < 10.5
            && abs(from_feet.x - from_feet.y) < 22.0
            && from_feet.z > 0.5 && from_feet.z < 48.0;
        if crew_pixel || is_on_board(from_feet) {
            // Not the wall right beside them.
            let body = crew_pixel || (abs(depth) < 4.5 && abs(from_feet.x) < 1.0 - figure.corner.x * COLUMN);
            is_person = is_person || body;
            if crew_pixel {
                coat = max(coat, smoothstep(3.0, 27.0, from_feet.z));
            }
            start = vec3<f32>(figure.place.xy + clamp(from_feet.xy, vec2<f32>(-2.0), vec2<f32>(2.0)) + 1.5, start.z);
        }
        // A person's feet darken the floor. The person stays a little lighter than the night.
        if abs(from_feet.z) < 1.5 {
            let away = length(from_feet.xy) / 10.5;
            if away < 1.0 {
                figure_contact = min(figure_contact, select(0.73, 0.49, away < 0.7));
            }
        }
        if height > figure.place.z + 2.0 {
            let cell = vec2<i32>(floor((from_feet.xy - 1.0) / COLUMN) - figure.corner.xy);
            person_light = max(person_light, ceil(figure_column(i, cell).y));
        }
    }

    let column = clamp(column_at(start.xy), vec2<i32>(0), vec2<i32>(i32(lighting.map.z) - 1));
    let floor_here = textureLoad(floors, column, 0);
    // A walker can raise its arms above the cutaway ceiling. Keep the whole figure in the
    // car's light, with the ray starting just below the roof even for a raised hand.
    let is_indoors = floor_here.b > 0.5 && height > FLOOR && (height < CEILING || is_person);
    if is_indoors && is_person {
        start.z = min(start.z, CEILING - 2.0);
    }
    let under = textureLoad(floors, column_at(place.xy), 0);
    let on_floor = abs(height - under.g * 255.0) < 1.5;
    var air = vec3<f32>(0.0);
    var light = select(lighting.fill.rgb * mix(0.42, 0.74, lighting.above.w), lighting.indoors.rgb, is_indoors);
    if lighting.map.w > 0.001 && !is_indoors {
        light += northern_fill(place);
    }
    let contact = min(1.0 - select(0.0, under.r, on_floor), figure_contact);
    if !is_indoors {
        light = max(light, PERSON_AT_NIGHT * min(lighting.fill.b * 14.0, 1.0) * person_light);
    }

    if any(lighting.beam.rgb > vec3<f32>(0.004)) {
        let beam = lighting.beam.rgb * mix(1.75, 1.3, lighting.above.w) * beam_on(place, start, column, is_indoors);
        light += beam;
        // Edges with nothing right behind them catch the light, which picks figures out of the dark.
        air += beam * RIM * edge_towards(on_screen(lighting.beam_from.xyz), pixel, height);
    }
    let count = i32(lighting.count.x);
    for (var i = 0; i < count; i++) {
        let source = lighting.lights[i];
        // The lit air around a lamp hangs in the plane of the lamp, behind whatever is closer.
        let from_lamp = screen - vec2<f32>(source.place.x - source.place.y, (source.place.x + source.place.y) * 0.5 - source.place.z);
        let near_lamp = dot(from_lamp, from_lamp) < source.halo.x * source.halo.x;
        if near_lamp {
            let closer = height - (source.place.z - from_lamp.y * 0.67 + 9.0);
            let glare = 1.0 - length(from_lamp) / source.halo.x;
            air += source.color.rgb * source.halo.y * glare * glare * glare * (1.0 - smoothstep(-5.0, 5.0, closer));
        }
    }
    let shine = shine_on(place, start, vec3<f32>(0.0), column, is_indoors, on_floor && !is_person);
    light += shine.light;
    if is_person {
        // Cold skylight on shoulders and hood, with a warmer bounce from
        // the nearest lamp. Leave the boot contact and the black ink alone.
        if coat > 0.0 {
            let fill = select(vec3<f32>(0.53, 0.64, 0.85), vec3<f32>(0.83, 0.72, 0.61), is_indoors);
            let bounce = min(shine.brightest, vec3<f32>(1.0)) * 0.28;
            light = max(light, (fill + bounce) * coat);
        }
        let dark = 1.0 - min(max(light.r, max(light.g, light.b)), 1.0);
        let faint = PERSON_RIM_IN_THE_DARK * dark;
        var rim = shine.brightest * PERSON_RIM;
        var towards = on_screen(shine.towards);
        if faint.g > rim.g {
            rim = faint;
            towards = vec2<f32>(-1.0, -1.0);
        }
        air += rim * edge_towards(towards, pixel, height);
    }

    // A little grain keeps wide pools of light from banding.
    let grain = hash(pixel + floor(lighting.count.y * 12.0)) - 0.5;
    let day = lighting.above.w;
    var color = (scene.rgb * light * (1.0 + grain * 0.07) + shine.glint) * contact;
    if coat > 0.0 {
        // Restore detail in dark cloth between the bright edge and its
        // folds. Aim the lift at midtones, leaving white snow unchanged.
        let fabric = smoothstep(vec3<f32>(0.003), vec3<f32>(0.023), scene.rgb);
        color += 0.045 * coat * fabric * (1.0 - smoothstep(vec3<f32>(0.04), vec3<f32>(0.42), color));
    }
    if !is_indoors && !is_person {
        if on_floor && place.z < FLOOR {
            color = mix(color, light * vec3<f32>(0.86, 0.93, 1.0), drifting_snow(place.xy) * 0.4);
        }
        // Mist lies on the ground and takes the light of whatever is near.
        let cloud = grain_at((place.xy - lighting.wind.xy * 0.6) / vec2<f32>(54.0, 90.0));
        var mist = exp(-max(height, 0.0) / MIST) * (0.08 + 0.12 * lighting.wind.z + 0.2 * lighting.wind.w) * smoothstep(0.45, 0.9, cloud);
        if is_over_gorge {
            // There it hangs far below.
            mist = 0.25 * smoothstep(0.35, 1.0, sunk / lighting.gorge.z) * smoothstep(0.3, 0.8, cloud);
        }
        color = mix(color, (light + lighting.fill.rgb) * vec3<f32>(0.42, 0.5, 0.62), mist);
    }
    if lighting.warnings.counts.x > 0.0 && on_floor && !is_person && height < FLOOR {
        color += warning_light(place.xy / 16.0);
    }
    color += air;
    // Everything on this way shows on the same pixel, up to the viewer.
    let up = normalize(vec3<f32>(1.0));
    // Not over the gorge, where they would lie over all that is deep.
    if !is_indoors && sunk == 0.0 && any(lighting.beam.rgb > vec3<f32>(0.004)) {
        // Only where mist drifts by. If it hung everywhere there would be no dark between the rays.
        let drift = (place.xy + height - lighting.wind.xy * 0.4) / vec2<f32>(70.0, 110.0);
        let cloud = smoothstep(0.42, 0.85, 0.7 * grain_at(drift) + 0.3 * grain_at(drift * 3.1));
        let strongest = max(lighting.beam.r, max(lighting.beam.g, lighting.beam.b));
        let rays = rays_of_the_sky(place, vec2<i32>(pixel));
        color += lighting.beam.rgb / (strongest + 0.35) * rays * rays * (0.12 + 1.5 * cloud) * mix(1.5, 0.8, day);
    }
    color += lit_air(place + sunk, up, max(LAMPS_END - height - sunk, 0.0) / up.z, vec2<i32>(pixel));
    let bright = max(color.r, max(color.g, color.b));
    let shines = smoothstep(0.62, 1.25, bright) * mix(1.0, 0.25, day);
    let grey = dot(color, vec3<f32>(0.3, 0.5, 0.2));
    color = mix(vec3<f32>(grey), color, 0.96);
    let deep = 1.0 - smoothstep(0.0, 0.32, grey);
    color *= mix(vec3<f32>(1.0), vec3<f32>(0.66, 0.78, 1.0), deep * 0.7);
    return vec4<f32>(felt(color, uv, pixel).rgb, shines);
}

// The light of the sun or moon that hangs in the air between a place and the viewer above. What stands in its
// way cuts dark rays out of it.
fn rays_of_the_sky(place: vec3<f32>, pixel: vec2<i32>) -> f32 {
    const LOOKS: i32 = 18;
    const HIGHEST: f32 = 80.0;
    let sun = lighting.beam_from.xyz;
    let stride = max(HIGHEST - place.z, 0.0) / f32(LOOKS);
    var open = 0.0;
    for (var i = 0; i < LOOKS; i++) {
        let at = place + 2.0 + vec3<f32>(stride * (f32(i) + dots_at(pixel)));
        // Thicker near the ground.
        open += open_way(at, sun.xy, sun.z, 0.0, 130.0, 0.06, THINS_FROM, 1) * exp(-at.z / 40.0) * dust_at(at * 0.4);
    }
    return open * stride / HIGHEST;
}

// Nothing that shines on the ground hangs higher.
const LAMPS_END: f32 = 155.0;

// ---- Through one's own eyes ----

// What a pixel shows, apart from its paint.
const THING: i32 = 0;
const PERSON: i32 = 1;
// Shines by itself.
const GLOWS: i32 = 2;
// Smoke, snow and splinters. They have no sides.
const HAZE: i32 = 3;
// Would be used by the hands now.
const MARKED: i32 = 4;
// What the player holds before the eyes. It has the light of the place where they stand.
const HANDS: i32 = 5;
// The sun is stronger than from above, where nobody looks into the shade.
const SUN: f32 = 2.42;
const MOON: f32 = 2.7;
const MARK: vec3<f32> = vec3<f32>(1.0, 0.93, 0.74);
const LINE: vec3<f32> = vec3<f32>(0.004, 0.005, 0.009);
// Creatures keep a faint line this far, in pixels of model space, so that they stand out from what is behind them.
// A line is the darker colour of what it lies on, not black.
const LINE_DARK: f32 = 0.9;
const LINE_ENDS: f32 = 420.0;

struct Spot {
    paint: vec3<f32>,
    kind: i32,
    place: vec3<f32>,
    // Zero where there is only the sky.
    far: f32,
}

fn ray_to(pixel: vec2<i32>, size: vec2<f32>) -> vec3<f32> {
    let at = (vec2<f32>(pixel) + 0.5) / size * 2.0 - 1.0;
    return normalize(lighting.ahead.xyz + lighting.aside.xyz * at.x - lighting.above.xyz * at.y);
}

// The paint of each kind but the first is written below zero in another channel.
// The ice sees the same surface even when the crosshair marks it.
fn read_spot(texel: vec4<f32>) -> Spot {
    var spot = Spot(texel.rgb, THING, vec3<f32>(0.0), abs(texel.a));
    if texel.a < 0.0 && texel.r < 0.0 {
        spot.kind = HANDS;
        spot.paint = -texel.rgb - 1.0;
    } else if texel.a < 0.0 {
        spot.kind = PERSON;
    } else if texel.r < 0.0 {
        spot.kind = GLOWS;
        spot.paint = -texel.rgb - 1.0;
    } else if texel.g < 0.0 {
        spot.kind = HAZE;
        spot.paint.g = -texel.g - 1.0;
    } else if texel.b < 0.0 {
        spot.kind = MARKED;
        spot.paint.b = -texel.b - 1.0;
    }
    return spot;
}

fn spot_at(pixel: vec2<i32>, size: vec2<f32>) -> Spot {
    let at = clamp(pixel, vec2<i32>(0), vec2<i32>(size) - 1);
    var spot = read_spot(textureLoad(canvas, at, 0));
    spot.place = lighting.eye.xyz + ray_to(at, size) * spot.far;
    return spot;
}

// The colour of the air far away.
fn air_far_away() -> vec3<f32> {
    return lighting.fill.rgb * vec3<f32>(0.44, 0.73, 0.80) + lighting.beam.rgb * vec3<f32>(0.16, 0.18, 0.14);
}

fn grain_at(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let share = fract(at);
    let ease = share * share * (3.0 - 2.0 * share);
    let low = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), ease.x);
    let high = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + 1.0), ease.x);
    return mix(low, high, ease.y);
}

// A sharp lower edge with a translucent fringe and long vertical rays.
// Integer harmonics about the vertical axis meet behind the viewer. The
// fine folds sample a circle as well, so turning around never cuts the sky.
fn northern_sky(ray: vec3<f32>, turn: f32, up: f32) -> vec3<f32> {
    let time = lighting.count.y;
    let fold = sin(1.5 * turn + 0.116 * time);
    let wave = 0.083 * fold + 0.058 * sin(3.0 * turn - 0.084 * time + fold);
    let ripple = 0.026 * sin(8.0 * turn + 0.23 * time + 2.8 * fold);
    let base = 0.317 + wave + ripple;
    let z = up - base;
    let skyward = 1.0 - smoothstep(0.65, 0.96, up);
    let arc = ray.xy / max(length(ray.xy), 0.001);
    let veil = grain_at(arc * 9.0 + vec2<f32>(0.12, -0.07) * time);
    let rays = grain_at(arc * 64.0 + vec2<f32>(z * 1.7, time * 0.25));
    let edge = smoothstep(-0.027, 0.015, z);
    let silk = (0.25 + 0.75 * rays) * (0.09 + 0.91 * veil);
    let curtain = edge * exp(-max(z, 0.0) * (10.4 - 6.4 * rays)) * silk;
    let trim = exp(-abs(z) * 34.0) * (0.12 + 0.88 * veil);
    let high = exp(-abs(up - 0.48 - wave * 1.4) * 13.0) * silk;
    let green = vec3<f32>(0.028, 0.62, 0.36);
    let violet = vec3<f32>(0.30, 0.105, 0.48);
    return skyward * (green * (curtain + trim * 0.34) + violet * (high + curtain * smoothstep(0.12, 0.26, z)));
}

// A faint moving tint over exposed surfaces in both views. The extra
// light stays well below the moonlight that gives the trees their shadows.
fn northern_fill(place: vec3<f32>) -> vec3<f32> {
    let t = lighting.count.y;
    let fold = sin(dot(place.xy, vec2<f32>(0.012, -0.007)) + 0.13 * t);
    let pool = 0.5 + 0.5 * sin(dot(place.xy, vec2<f32>(0.007, 0.014)) + fold + t * 0.16);
    return lighting.map.w * mix(vec3<f32>(0.012, 0.004, 0.023), vec3<f32>(0.004, 0.057, 0.036), pool);
}

// Look up the side of the pass facing the railway. The two slopes in the
// panorama are in a frame that turns with the horizon.
fn high_country(turn: f32, up: f32, arc: vec2<f32>, sun: vec3<f32>, air: vec3<f32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(mountains));
    let at = vec2<f32>(fract(turn / 12.56637), up * 2.0);
    if at.y >= 1.0 || size.y <= 1 {
        return vec4<f32>(0.0);
    }
    // A turn crosses two rows of the picture. See view/range.rs.
    let p = vec2<i32>(at * vec2<f32>(size) * vec2<f32>(2.0, 0.5));
    let rock = textureLoad(mountains, vec2<i32>(p.x % size.x, p.y * 2 + p.x / size.x), 0);
    let tangent = vec2<f32>(-arc.y, arc.x);
    let along = rock.r * 2.0 - 1.0;
    let rise = rock.g;
    let front = sqrt(max(1.0 - along * along - rise * rise, 0.0));
    let face = vec3<f32>(tangent * along - arc * front, rise);
    let light = max(0.0, dot(face, sun)) * (0.25 + 0.75 * step(0.002, rise));
    let snow = rock.b;
    let ice = lighting.fill.rgb * vec3<f32>(0.8, 0.9, 1.0);
    let crag = (ice * (0.6 + rise * 0.4) + lighting.beam.rgb * light * 1.45) * (0.12 + 0.82 * snow);
    let clear = 1.0 - smoothstep(0.0, 0.95, lighting.wind.w);
    return vec4<f32>(mix(air, crag, rock.a * clear), step(0.002, rock.a) * clear);
}

// A high sheet of cloud, seen on a plane above the player. The wind
// carries wisps over it faster than the large banks behind them.
fn clouds_above(ray: vec3<f32>) -> f32 {
    let at = ray.xy / (0.18 + ray.z);
    let wind = lighting.count.y * vec2<f32>(-0.006, 0.002);
    let bank = grain_at(at * 1.45 + wind);
    let fold = grain_at(at * 3.9 + wind * 2.1 + bank);
    let tuft = grain_at(at * 9.0 + wind * 5.0 + fold);
    let thin = grain_at(at * 29.0 + wind * 19.0 + tuft);
    let torn = grain_at(at * 71.0 + wind * 44.0 + thin);
    return bank * 0.44 + fold * 0.27 + tuft * 0.17 + thin * 0.08 + torn * 0.04;
}

fn sky(ray: vec3<f32>) -> vec3<f32> {
    let air = air_far_away();
    if ray.z < 0.001 {
        return air;
    }
    let turn = atan2(ray.y, ray.x) * 2.0;
    let up = ray.z;
    let arc = ray.xy / max(length(ray.xy), 0.0001);
    let sun = normalize(lighting.beam_from.xyz);
    let towards = max(dot(ray, sun), 0.0);
    let day = lighting.above.w;
    let storm = lighting.wind.w;
    let hills = high_country(turn, up, arc, sun, air);
    let glow = lighting.beam.rgb * (0.21 * pow(towards, 7.0) + 0.74 * pow(towards, 90.0));
    let mist = smoothstep(0.0, 0.054, up);
    if hills.a >= 1.0 {
        return mix(air, hills.rgb + glow * 0.38, mist);
    }
    let cloud = clouds_above(ray);
    let veil = smoothstep(0.46, 0.65, cloud + storm * 0.24);
    let clear = 1.0 - veil;
    let rim = 1.0 - smoothstep(0.0, 0.16, abs(cloud - 0.525));
    let top = vec3<f32>(0.12, 0.28, 0.45) * mix(0.38, 0.9, day);
    var color = air * mix(vec3<f32>(1.16), top, smoothstep(0.02, 0.74, up));
    if day < 0.68 {
        let star = floor(ray.xy / (ray.z + 1.0) * 530.0);
        color += vec3<f32>(0.4, 0.48, 0.63) * step(0.9969, hash(star)) * step(0.19, up) * (0.68 - day);
    }
    if lighting.map.w > 0.001 && up > 0.06 {
        color += northern_sky(ray, turn, up) * lighting.map.w;
    }
    // Light on the lower edges of the cloud, cold in the valleys between.
    let lit = (0.39 + 0.71 * towards) * (0.23 + rim * 0.92);
    let wool = air * (0.44 + 0.74 * rim) + lighting.beam.rgb * lit;
    color = mix(color, wool, veil * 0.86);
    let disk = smoothstep(0.9991, 0.99925, towards);
    color += glow * (0.64 + 0.5 * clear);
    color += lighting.beam.rgb * (disk * mix(8.0, 4.0, day) + 1.36 * pow(towards, 680.0)) * (0.24 + 0.76 * clear);
    color = mix(color, air * (0.84 + 0.36 * cloud), storm);
    return mix(air, mix(color, hills.rgb + glow * 0.38, hills.a), mist);
}

// Unfold the two coordinates written by enamel in eyes/solid.wesl.
fn face_at(oct: vec2<f32>) -> vec3<f32> {
    let v = oct * (2.0 / 255.0) - 1.0;
    let z = 1.0 - abs(v.x) - abs(v.y);
    let unfolded = v - select(vec2<f32>(-1.0), vec2<f32>(1.0), v >= vec2<f32>(0.0)) * max(-z, 0.0);
    return normalize(vec3<f32>(unfolded, z));
}

// A broad reflection on wet stone and a finer, brighter one on worn metal.
// Both lights arrive with their shadows already taken out.
fn lustre(ray: vec3<f32>, normal: vec3<f32>, toward: vec3<f32>, gloss: f32) -> f32 {
    let difference = toward / max(length(toward), 0.0001) - ray;
    let half_way = difference / max(length(difference), 0.0001);
    let sharp = max(dot(normal, half_way), 0.0);
    let across = 1.0 - max(dot(normal, -ray), 0.0);
    let edge = 0.24 + 0.76 * across * across;
    return gloss * edge * (0.48 * pow(sharp, 10.0) + 2.4 * gloss * pow(sharp, 56.0));
}

// The ice underfoot catches broken images of the world above it. Walk up the
// reflected ray only in glossy patches, until it passes a surface in the picture.
// Keep the sky where the ray leaves the picture or goes behind the player's hand.
fn in_the_ice(here: Spot, ray: vec3<f32>, normal: vec3<f32>, size: vec2<f32>) -> vec3<f32> {
    let up = normalize(mix(vec3<f32>(0.0, 0.0, 1.0), normal, 0.28));
    let bounce = reflect(ray, up);
    let right = lighting.aside.xyz;
    let top = lighting.above.xyz;
    let half = 0.5 * size;
    let lens = half / vec2<f32>(dot(right, right), dot(top, top));
    let sky_tint = air_far_away() * 0.56;
    var paint = sky_tint;
    for (var i = 1; i < 7; i++) {
        let step = f32(i);
        let distance = 3.0 * step * step + 3.0;
        let point = ray * here.far + bounce * distance;
        let ahead = dot(point, lighting.ahead.xyz);
        let at = half + lens * vec2<f32>(dot(point, right), -dot(point, top)) / max(ahead, 0.001);
        if ahead <= 0.0 || any(at < vec2<f32>(0.0)) || any(at >= size) {
            break;
        }
        // Look past the hands and drifting flakes or smoke. A person still
        // reflects in the ice even though their distance is negative too.
        let hit = read_spot(textureLoad(canvas, vec2<i32>(at), 0));
        let behind = length(point) - hit.far;
        if hit.kind == HANDS || hit.kind == HAZE || hit.far == 0.0 || behind < 0.0 || behind > 6.0 * step + 4.0 {
            continue;
        }
        if hit.kind == GLOWS {
            paint = hit.paint * 1.6;
        } else {
            let base = hit.paint - 32.0 * floor(hit.paint / 32.0);
            if hit.kind == PERSON && base.b >= 2.0 {
                // A hit leaves the same flash as in through_own_eyes.
                paint = (base - 2.0) * 1.6;
            } else {
                paint = base * (lighting.fill.rgb + lighting.beam.rgb * 0.62);
            }
        }
        break;
    }
    return paint;
}

// How far it is from the front of one car to that of the next, and the middle between both walls.
const CARS_APART: f32 = 160.0;
const MIDDLE_OF_CAR: f32 = 32.0;
// Four cars end after the last 9-tile body, at 624 pixels along the train.
const TRAIN_END: f32 = CARS_APART * 4.0 - 16.0;

// Whether light gets through the wall of a car there. Both have four windows, see `car_walls`.
fn is_window(at: vec3<f32>, is_door_side: bool) -> bool {
    let along = at.y - floor(at.y / CARS_APART) * CARS_APART;
    if is_door_side {
        let away = abs(vec4<f32>(along) - vec4<f32>(17.0, 50.0, 82.0, 112.0));
        return at.z > 38.0 && at.z < 53.0 && any(away < vec4<f32>(8.0, 8.0, 8.0, 7.0));
    }
    let bay = along - floor(along / 34.0) * 34.0;
    return at.z > 36.0 && at.z < 54.0 && along < 136.0 && bay > 8.0;
}

// A room looks as warm as it is because its walls throw the light back. From above one sees all of it at once
// and does not miss that. And the windows let in the cold light of the sky, and the lamps of whatever goes past.
fn light_of_the_room(place: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    let sky = lighting.fill.rgb * vec3<f32>(1.25, 1.72, 1.6) + lighting.beam.rgb * 0.38;
    for (var side = 0; side < 2; side++) {
        let to_window = vec3<f32>(f32(side) * 2.0 * MIDDLE_OF_CAR - place.x, 0.0, 45.0 - place.z);
        let far = max(length(to_window), 1.0);
        light += sky * max(dot(normal, to_window) / far, 0.0) / (1.0 + far * far / 900.0);
    }
    for (var i = 0; i < i32(lighting.count.x); i++) {
        let source = lighting.lights[i];
        let to_light = source.place.xyz - place;
        if source.halo.z == INDOORS {
            let reach = max(1.0 - length(to_light) / (source.place.w * 1.3), 0.0);
            light += source.color.rgb * source.color.a * reach * (0.35 + reach) * 0.33;
            continue;
        }
        let aside = source.place.x - MIDDLE_OF_CAR;
        if source.halo.z == THROUGH_WINDOWS || abs(aside) < HALF_CAR + 6.0 {
            continue;
        }
        let wall = MIDDLE_OF_CAR * (1.0 + sign(aside));
        let at_wall = place + to_light * (wall - place.x) / to_light.x;
        let reach = max(1.0 - length(to_light) / (source.place.w * 1.7), 0.0);
        if reach > 0.0 && is_window(at_wall, aside > 0.0) {
            light += source.color.rgb * source.color.a * reach * (2.0 - reach) * turned_to(normal, to_light) * 1.7;
        }
    }
    return light;
}

// The light line around what would be used, and a dark one around that, or it would not show on the snow.
fn marks_beside(here: Spot, pixel: vec2<i32>, size: vec2<f32>) -> vec2<f32> {
    if here.kind == MARKED || here.kind == HANDS {
        return vec2<f32>(0.0);
    }
    let last = vec2<i32>(size) - 1;
    for (var away = 1; away <= 3; away++) {
        for (var i = 0; i < 4; i++) {
            let side = select(vec2<i32>(away, 0), vec2<i32>(0, away), i > 1) * select(-1, 1, i % 2 == 1);
            let texel = textureLoad(canvas, clamp(pixel + side * SAMPLES, vec2<i32>(0), last), 0);
            // What hangs flat on a wall is as far away as the wall itself.
            let is_marked = texel.b < 0.0 && texel.r >= 0.0 && texel.a > 0.0;
            // The fire in the stove belongs to it.
            let is_part = here.kind == GLOWS && here.far < texel.a + 8.0;
            if is_marked && !is_part && (here.far == 0.0 || here.far > texel.a - 1.5) {
                return select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), away < 3);
            }
        }
    }
    return vec2<f32>(0.0);
}

// Evenly spread over each square of four by four pixels, 0 to 1.
fn dots_at(pixel: vec2<i32>) -> f32 {
    let at = vec2<u32>(pixel) % 4u;
    let mixed = at.x ^ at.y;
    return f32(((mixed & 1u) << 3u) | ((at.y & 1u) << 2u) | (mixed & 2u) | ((at.y & 2u) >> 1u)) / 16.0;
}

// The fine creases of a glove or a lock need a much smaller radius than the
// junction of floor and wall. A hand and the wall never shade one another.
fn open_around(here: Spot, normal: vec3<f32>, pixel: vec2<i32>, size: vec2<f32>) -> f32 {
    const LOOKS: i32 = 12;
    let close = here.kind == HANDS;
    let crease = select(12.0, 1.65, close);
    let reach = clamp(crease / here.far * size.y * 0.5 / length(lighting.above.xyz), 2.0 * f32(SAMPLES), 52.0 * f32(SAMPLES));
    let turned = dots_at(pixel / SAMPLES) * select(0.13, 0.018, close);
    var shut = 0.0;
    for (var i = 0; i < LOOKS; i++) {
        let share = (f32(i) + 0.72) / f32(LOOKS);
        let turn = f32(i) * 2.4 + turned * 6.2831853;
        let at = pixel + vec2<i32>(round(vec2<f32>(cos(turn), sin(turn)) * share * reach));
        if any(at < vec2<i32>(0)) || any(at >= vec2<i32>(size)) {
            continue;
        }
        let texel = textureLoad(canvas, at, 0);
        let a_hand = texel.a < 0.0 && texel.r < 0.0;
        if texel.a == 0.0 || (texel.a > 0.0 && texel.g < 0.0) || a_hand != close {
            continue;
        }
        let way = lighting.eye.xyz + ray_to(at, size) * abs(texel.a) - here.place;
        let away = length(way);
        shut += max(dot(normal, way) / max(away, 0.01) - 0.14, 0.0) * (1.0 - smoothstep(crease * 0.8, crease * 1.9, away));
    }
    return 1.0 - 0.76 * smoothstep(0.025, 0.34, shut / f32(LOOKS));
}

// How much of the sky is seen from a place. Between houses it is darker, whether the sun shines or not.
fn open_sky(start: vec3<f32>, pixel: vec2<i32>) -> f32 {
    const WAYS: i32 = 6;
    let dots = 0.32 + 0.36 * dots_at(pixel);
    var shut = 0.0;
    for (var i = 0; i < WAYS; i++) {
        let turn = (f32(i) + dots) / f32(WAYS) * 6.2831853;
        for (var far = 0; far < 2; far++) {
            let away = (12.0 + 26.0 * f32(far)) * (0.7 + 0.6 * dots);
            let column = column_at(start.xy + vec2<f32>(cos(turn), sin(turn)) * away);
            if is_mapped(column) {
                let top = textureLoad(floors, column / PATCH * PATCH + vec2<i32>(1, 1), 0).a * 255.0;
                shut += clamp((top - start.z) / away - 0.25, 0.0, 1.5);
            }
        }
    }
    return 1.0 - 0.62 * smoothstep(0.0, 0.75, shut / f32(WAYS * 2));
}

// Snow that creeps over the ground with the wind, 0 to 1. It winds like a snake, tears off and comes in gusts.
fn drifting_snow(place: vec2<f32>) -> f32 {
    let at = floor(place) - lighting.wind.xy;
    let wide = grain_at(at / vec2<f32>(58.0, 96.0));
    let gust = 0.42 + 0.3 * lighting.wind.z + 0.3 * lighting.wind.w;
    let much = smoothstep(1.0 - gust, 1.4 - gust, wide);
    if much <= 0.0 {
        return 0.0;
    }
    let bent = at.x + 15.0 * grain_at(at / vec2<f32>(34.0, 40.0)) + 5.0 * grain_at(at / vec2<f32>(11.0, 17.0));
    let thin = 0.65 * grain_at(vec2<f32>(bent / 4.2, at.y / 27.0)) + 0.35 * grain_at(vec2<f32>(bent / 2.0, at.y / 9.0));
    return smoothstep(0.5, 0.85, thin) * much;
}

// The mist gets thinner with the height, by two thirds each time it has risen this far.
const MIST: f32 = 17.0;

// Where a ray comes into the cars, which are one long box, and where it leaves them. The first is negative for
// whoever stands in there, and larger if it does not meet them.
fn through_the_cars(eye: vec3<f32>, ray: vec3<f32>) -> vec2<f32> {
    let safe = select(ray, vec3<f32>(0.0001), abs(ray) < vec3<f32>(0.0001));
    let low = (vec3<f32>(0.0, 0.0, FLOOR) - eye) / safe;
    let high = (vec3<f32>(2.0 * MIDDLE_OF_CAR, TRAIN_END, CEILING) - eye) / safe;
    let enters = min(low, high);
    let leaves = max(low, high);
    return vec2<f32>(max(enters.x, max(enters.y, enters.z)), min(leaves.x, min(leaves.y, leaves.z)));
}

// How much of what is behind it the mist hides. It begins at so much of the way.
fn mist_before(ray: vec3<f32>, depth: f32, begins: f32) -> f32 {
    let eye = lighting.eye.xyz + ray * begins;
    // It lies on the ground, and one looks through it into the gorge.
    let to_ground = select(NEVER, max(eye.z, 0.0) / max(-ray.z, 0.001), ray.z < 0.0);
    let far = min(min(max(depth - begins, 0.0), 700.0), to_ground);
    let falls = ray.z / MIST;
    let climbs = select((1.0 - exp(-falls * far)) / falls, far, abs(falls * far) < 0.001);
    let way = exp(-max(eye.z, 0.0) / MIST) * climbs;
    let middle = eye.xy + ray.xy * min(far, 260.0) * 0.7;
    let cloud = grain_at((middle - lighting.wind.xy * 0.6) / vec2<f32>(54.0, 90.0));
    let thick = (0.0012 + 0.0035 * lighting.wind.z + 0.008 * lighting.wind.w) * (0.3 + 1.4 * cloud);
    return 1.0 - exp(-way * thick);
}

// Where a ray goes through a ball: from there, to there. The first is larger if it does not.
fn through_ball(eye: vec3<f32>, ray: vec3<f32>, middle: vec3<f32>, radius: f32) -> vec2<f32> {
    let to_middle = middle - eye;
    let along = dot(to_middle, ray);
    let beside = dot(to_middle, to_middle) - along * along;
    let half = sqrt(max(radius * radius - beside, 0.0));
    return select(vec2<f32>(along - half, along + half), vec2<f32>(1.0, 0.0), beside >= radius * radius);
}

// Dust and flakes turn in the light.
fn dust_at(at: vec3<f32>) -> f32 {
    return 0.45 + 1.1 * grain_at(at.xy / 5.0 + vec2<f32>(at.z * 0.23, lighting.count.y * 0.5 - at.z * 0.17));
}

// How much of the light of a lamp hangs in the air at a place outside.
fn lit_by(source: Light, at: vec3<f32>) -> f32 {
    let to_lamp = source.place.xyz - at;
    let left = max(1.0 - length(to_lamp) / source.place.w, 0.0);
    if source.halo.z == THROUGH_WINDOWS {
        let across = abs(to_lamp.x);
        let wall = at + to_lamp * (across - HALF_CAR) / max(across, 0.01);
        let is_lit = across > HALF_CAR && wall.z > WINDOWS.x && wall.z < WINDOWS.y && is_window(vec3<f32>(wall.xy, 45.0), to_lamp.x < 0.0);
        return select(0.0, left * 0.55, is_lit);
    }
    if source.cone.w > 0.0 {
        return 0.42 * left * cone_light(source.cone, to_lamp);
    }
    let inside = 1.0 - length(to_lamp.xy) / (max(to_lamp.z, 0.0) * 0.62 + 4.0);
    return max(inside, 0.0) * left * step(0.0, to_lamp.z);
}

// Light that hangs in the air: what falls into a car through its windows, out of it at night, and down from
// high lamps. Looks only where there can be some.
fn lit_air(eye: vec3<f32>, ray: vec3<f32>, depth: f32, pixel: vec2<i32>) -> vec3<f32> {
    // The canvas from above has so few pixels that each can look more often.
    let is_above = lighting.eye.w == 0.0;
    let looks = select(16, 28, is_above);
    let dots = mix(0.5, dots_at(pixel), select(0.58, 1.0, is_above));
    var found = vec3<f32>(0.0);
    let cars = through_the_cars(eye, ray);
    let begins = max(cars.x, 0.0);
    let ends = min(cars.y, min(depth, 220.0));
    let sun = lighting.beam_from.xyz;
    if ends > begins && any(lighting.beam.rgb > vec3<f32>(0.02)) {
        let stride = (ends - begins) / f32(looks);
        let sun_wall = select(0.0, 2.0 * MIDDLE_OF_CAR, sun.x > 0.0);
        for (var i = 0; i < looks; i++) {
            let at = eye + ray * (begins + stride * (f32(i) + dots));
            if is_window(at + sun * (sun_wall - at.x) / sun.x, sun.x > 0.0) {
                found += lighting.beam.rgb * 0.8 * dust_at(at) * stride;
            }
        }
    }
    for (var nth = 0; nth < i32(lighting.shown_count.x); nth++) {
        let source = lighting.lights[i32(lighting.shown[nth].x)];
        let lamp = source.place.xyz;
        var middle = vec3<f32>(lamp.xy, lamp.z * 0.45);
        var radius = lamp.z * 0.62;
        if source.halo.z == THROUGH_WINDOWS {
            let side = sign(eye.x - lamp.x);
            // Hidden from inside, and from above while the wall with the windows is cut away.
            if abs(eye.x - lamp.x) < HALF_CAR || (is_above && lighting.eye.x > 0.0) {
                continue;
            }
            middle = vec3<f32>(lamp.x + side * (HALF_CAR + 26.0), lamp.y, 24.0);
            radius = 66.0;
        } else if source.cone.w > 0.0 {
            middle = lamp + source.cone.xyz * 0.5;
            radius = length(source.cone.xyz) * 0.56 + source.cone.w * 0.6;
        } else if source.halo.y <= 0.0 || lamp.z < HIGH {
            continue;
        }
        var part = through_ball(eye, ray, middle, radius);
        part = vec2<f32>(max(part.x, 0.0), min(part.y, depth));
        if part.y <= part.x {
            continue;
        }
        let stride = (part.y - part.x) / f32(looks);
        for (var i = 0; i < looks; i++) {
            let at = eye + ray * (part.x + stride * (f32(i) + dots));
            let light = lit_by(source, at);
            if light > 0.0 {
                // Thins out where the ball ends, or one would see its edge.
                let away = length(at - middle) / radius;
                found += source.color.rgb * source.color.a * light * dust_at(at) * stride * (1.0 - away * away);
            }
        }
    }
    // By day the air is bright already.
    return found * mix(0.015, 0.008, lighting.above.w) * select(1.0, 1.25, is_above);
}

// Lamps that hang at least this high throw a cone.
const HIGH: f32 = 46.0;

// Expose for the snow. Let hot light keep its colour on the way to white,
// while the dark takes on the blue-green of the carriage windows.
fn winter_light(lit: vec3<f32>) -> vec3<f32> {
    let grey = dot(lit, vec3<f32>(0.28, 0.56, 0.16));
    let dark = 1.0 - smoothstep(0.0, 0.32, grey);
    let tint = mix(vec3<f32>(1.075, 1.025, 0.89), vec3<f32>(0.775, 1.02, 0.945), dark);
    let paint = max(lit * 0.95 + grey * 0.05, vec3<f32>(0.0)) * tint;
    let over = max(paint - 0.52, vec3<f32>(0.0));
    let print = min(paint, vec3<f32>(0.52)) + over / (1.0 + 1.95 * over);
    return print;
}

// Where all samples of a pixel lie on the same side, only their paint differs, so one of them is lit for all. Across an
// edge each of them is.
fn all_samples(uv: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    let first = vec2<i32>(floor(uv * size / f32(SAMPLES))) * SAMPLES;
    let count = SAMPLES * SAMPLES;
    let here = textureLoad(canvas, first, 0);
    let surface = floor(here.rgb / 32.0);
    var paint = vec3<f32>(0.0);
    var is_flat = here.a > 0.0 && all(here.rgb >= vec3<f32>(0.0));
    for (var i = 0; i < count && is_flat; i++) {
        let texel = textureLoad(canvas, first + vec2<i32>(i % SAMPLES, i / SAMPLES), 0);
        let other = floor(texel.rgb / 32.0);
        paint += (texel.rgb - other * 32.0) / f32(count);
        is_flat = texel.a > 0.0 && all(texel.rgb >= vec3<f32>(0.0)) && abs(texel.a - here.a) < 1.0 + here.a * 0.03
            && dot(face_at(other.xy), face_at(surface.xy)) > 0.8;
    }
    // Only one call, since it is large and Windows takes long to prepare each.
    let calls = select(count, 1, is_flat);
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < calls; i++) {
        sum += through_own_eyes(uv, first + vec2<i32>(i % SAMPLES, i / SAMPLES), vec4<f32>(paint, select(0.0, 1.0, is_flat)));
    }
    return sum / f32(calls);
}

// The paint may be given, if its last part is above zero.
fn through_own_eyes(uv: vec2<f32>, pixel: vec2<i32>, paint: vec4<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(canvas));
    let flat_pixel = floor(uv * lighting.canvas.xy);
    let ray = ray_to(pixel, size);
    var here = spot_at(pixel, size);
    var beside = array<Spot, 4>(
        spot_at(pixel - vec2<i32>(1, 0) * SAMPLES, size),
        spot_at(pixel + vec2<i32>(1, 0) * SAMPLES, size),
        spot_at(pixel - vec2<i32>(0, 1) * SAMPLES, size),
        spot_at(pixel + vec2<i32>(0, 1) * SAMPLES, size),
    );
    var normal = vec3<f32>(0.0);
    var gloss = 0.0;
    if here.far > 0.0 && here.kind != HAZE && here.kind != GLOWS {
        let surface = floor(here.paint / 32.0);
        here.paint = select(here.paint - surface * 32.0, paint.rgb, paint.a > 0.0);
        normal = face_at(surface.xy);
        gloss = surface.z / 255.0;
    }

    // Lines are drawn on whatever is behind.
    var line = 0.0;
    for (var i = 0; i < 4; i++) {
        let other = beside[i];
        if other.far == 0.0 || other.kind == HAZE || other.kind == GLOWS || here.kind == HAZE {
            continue;
        }
        let before = select(1000.0, dot(normal, other.place - here.place), here.far > 0.0);
        // The hands are small and close, and drawn in the same way.
        let steps = select(vec2<f32>(1.2, 1.4), vec2<f32>(0.25), other.kind == HANDS);
        let is_nearer = here.far == 0.0 || (other.far < here.far - steps.x && before > steps.y + other.far * 0.012);
        if !is_nearer {
            continue;
        }
        if other.kind == HANDS {
            // What is held is close and well lit, and needs no line.
            continue;
        } else if other.kind == PERSON {
            line = max(line, 0.55 - 0.35 * smoothstep(LINE_ENDS * 0.6, LINE_ENDS, other.far));
        }
    }

    var color = vec3<f32>(0.0);
    var haze = 0.0;
    // How much of a pixel shines beyond its edges.
    var shines = 0.0;
    if here.far == 0.0 {
        color = sky(ray) * (1.0 - line * LINE_DARK);
    } else {
        haze = smoothstep(lighting.ahead.w, lighting.aside.w, here.far);
        let place = select(here.place, lighting.eye.xyz + ray * 4.0, here.kind == HANDS);
        // Sample the shadow on the hands at the eye. Offsetting each
        // sample by the grain would break up a shadow across the dial.
        let start = select(place + normal * 2.4 - ray * 0.6, lighting.eye.xyz, here.kind == HANDS);
        let column = clamp(column_at(start.xy), vec2<i32>(0), vec2<i32>(i32(lighting.map.z) - 1));
        let floor_here = textureLoad(floors, column, 0);
        let is_indoors = floor_here.b > 0.5 && start.z > FLOOR && start.z < CEILING;
        let on_floor = normal.z > 0.7 && abs(place.z - floor_here.g * 255.0) < 1.5;
        var contact = 1.0 - select(0.0, floor_here.r, on_floor);
        // What the sun does not reach is cold and dark, and in a storm there is no sun to make up for it.
        // At night it is dark enough as it is.
        var shade = mix(vec3<f32>(0.48, 0.58, 0.68), vec3<f32>(0.78, 0.82, 0.92), max(lighting.wind.w, 1.0 - lighting.above.w));
        if here.kind == HANDS {
            shade = vec3<f32>(0.92);
        }
        var light = select(lighting.fill.rgb * shade, lighting.indoors.rgb, is_indoors);
        if lighting.map.w > 0.001 && !is_indoors {
            light += northern_fill(place) * (0.51 + 0.49 * normal.z);
        }
        // The sky is above, so whatever looks down gets less of it.
        light *= select(0.74 + 0.26 * normal.z, 1.0, here.kind == HAZE);
        if here.kind != HAZE && here.kind != GLOWS && here.far < 420.0 {
            contact *= open_around(here, normal, pixel, size);
            if floor_here.b < 0.5 && here.kind != HANDS {
                light *= open_sky(start, pixel / SAMPLES);
            }
        }
        var glint = vec3<f32>(0.0);
        if haze < 1.0 && here.kind != GLOWS {
            if any(lighting.beam.rgb > vec3<f32>(0.004)) {
                let turned = turned_to(normal, lighting.beam_from.xyz);
                if turned > 0.0 {
                    let beam = lighting.beam.rgb * mix(MOON, SUN, lighting.above.w) * beam_on(place, start, column, is_indoors);
                    light += beam * turned;
                    glint += beam * turned * lustre(ray, normal, lighting.beam_from.xyz, gloss);
                }
            }
            let shine = shine_on(place, start, normal, column, is_indoors, on_floor && here.kind == THING);
            glint += shine.glint + shine.brightest * lustre(ray, normal, shine.towards, gloss);
            glint *= 1.0 - smoothstep(180.0, 420.0, here.far);
            light += shine.light;
            if is_indoors {
                light += light_of_the_room(place, normal);
            } else {
                // Snow in the sun shines up at whatever stands in the shade.
                light += lighting.beam.rgb * (0.17 - 0.11 * normal.z);
            }
            // Whoever stands in a house sees more of what is in the shade, and nothing more of what is not.
            let used = lighting.eye.w - 1.0;
            let shade = 1.0 - smoothstep(0.5, 1.2, max(light.r, max(light.g, light.b)));
            light += used * shade * (light * 1.5 + vec3<f32>(0.075, 0.078, 0.085));
            if here.kind == HAZE {
                // Right beside a lamp it would only be white.
                light = min(light, vec3<f32>(1.1));
            }
            if here.kind == PERSON || here.kind == HANDS {
                // Nobody comes out of nowhere, and one sees at any hour which way a body is turned.
                light = max(light, PERSON_AT_NIGHT * min(lighting.fill.b * 14.0, 1.0));
                light *= 0.8 + 0.32 * dot(normal, vec3<f32>(0.37, 0.5, 0.78));
            }
            if gloss > 0.0 {
                let edge = 1.0 - max(dot(normal, -ray), 0.0);
                let top = max(reflect(ray, normal).z, 0.0);
                let rim_light = (lighting.fill.rgb + lighting.beam.rgb * 0.25) * select(1.0, 0.48, is_indoors);
                if here.kind == HANDS {
                    // The sky reflected in the steel. A thin bright line grazes
                    // the horizon and a broader streak catches the turning barrel.
                    let reflected = reflect(ray, normal);
                    let stripe = 1.0 - smoothstep(0.012, 0.094, abs(reflected.z - 0.31));
                    let broad = 0.32 * smoothstep(0.01, 0.28, reflected.z) * (1.0 - top);
                    let edge_light = 0.56 * pow(edge, 4.0);
                    let lit = (rim_light + shine.brightest * 0.28) * (0.32 + gloss);
                    let warm = clamp((here.paint.r - here.paint.b) * 5.0, 0.0, 1.0);
                    let metal = mix(vec3<f32>(0.87, 0.98, 1.1), vec3<f32>(1.0, 0.75, 0.42), warm);
                    if gloss == 1.0 && !is_indoors {
                        // Glass catches a small image of the sky behind the player.
                        // Keep the crosshair legible even when facing away from the sun.
                        let mirror = sky(reflected) * smoothstep(-0.15, 0.09, reflected.z);
                        glint += min(mirror, vec3<f32>(0.62)) * vec3<f32>(0.31, 0.46, 0.55);
                    } else {
                        glint = glint * 0.77 + lit * gloss * metal * (edge_light + gloss * (1.21 * stripe + broad));
                    }
                    light *= 0.71 + 0.2 * normal.z;
                    light += (rim_light + vec3<f32>(0.13, 0.11, 0.12)) * 0.19;
                } else {
                    glint += rim_light * gloss * (0.075 * top + 0.52 * edge * edge);
                }
            }
            if here.kind == PERSON {
                // Their edges catch what light there is, so that they do not drown in the dark.
                let edge = 1.0 - max(dot(normal, -ray), 0.0);
                light += (lighting.fill.rgb + shine.brightest * 0.5 + vec3<f32>(0.05, 0.06, 0.08)) * edge * edge * edge * 1.6;
            }
            for (var i = 0; i < i32(lighting.count.z); i++) {
                let figure = lighting.figures[i].place.xyz;
                let away = length(place.xy - figure.xy) / 10.5;
                if on_floor && abs(place.z - figure.z) < 1.5 && away < 1.0 {
                    contact = min(contact, select(0.73, 0.49, away < 0.7));
                }
            }
        }
        color = (here.paint * light + glint) * contact;
        // Less and less light gets down into the gorge.
        color *= 1.0 - 0.75 * smoothstep(0.0, 240.0, -place.z);
        if here.kind == GLOWS {
            color = here.paint;
            // Plans and signs are painted that bright, and no lamps.
            shines = smoothstep(0.42, 0.85, dot(here.paint, vec3<f32>(0.45, 0.45, 0.1)));
        } else if here.kind == PERSON && here.paint.b >= 2.0 {
            // Has just been hit, and glows by itself.
            color = here.paint - 2.0;
        }
        color *= 1.0 - line * LINE_DARK;
        if here.kind == MARKED {
            color += here.paint * 0.12;
        }
        if on_floor && !is_indoors && floor_here.b < 0.5 && here.kind == THING && place.z < FLOOR && here.far < 420.0 {
            if gloss > 0.25 && here.far < 210.0 {
                let edge = 1.0 - clamp(-ray.z, 0.0, 1.0);
                let ice = smoothstep(0.25, 0.85, gloss) * (1.0 - smoothstep(130.0, 210.0, here.far));
                color = mix(color, in_the_ice(here, ray, normal, size) * contact, ice * (0.28 + 0.63 * edge * edge));
            }
            let snow = drifting_snow(place.xy) * (1.0 - smoothstep(180.0, 420.0, here.far));
            color = mix(
                color,
                (light + lighting.fill.rgb * 0.35) * vec3<f32>(0.86, 0.93, 1.0),
                snow * 0.42 * lighting.beam_from.w,
            );
        }
        if lighting.warnings.counts.x > 0.0 && on_floor && here.kind == THING && place.z < FLOOR {
            color += warning_light(place.xy / 16.0);
        }
        // And the gorge gets darker the deeper one looks, but never where it ends and the sky begins.
        let air = air_far_away() * (1.0 - 0.65 * smoothstep(0.0, 200.0, -place.z) * (1.0 - haze * haze));
        // The last windows go out with the skyline. A bright window can
        // pierce the fog, but never hang by itself above the mountains.
        let lost = smoothstep(0.85, 1.1, here.far / lighting.aside.w);
        var beyond = air;
        if lost > 0.0 && ray.z > 0.0 {
            beyond = mix(air, sky(ray), lost);
        }
        color = mix(color, beyond, haze * select(1.0, 0.6 + 0.4 * smoothstep(0.62, 0.98, haze), here.kind == GLOWS));
        shines *= 1.0 - haze;
    }

    // Lit air around the lamps, as far as nothing is in front of it.
    let depth = select(here.far, NEVER, here.far == 0.0);
    if here.kind != HANDS {
        // There is no mist in the cars, but before them and behind them, so that nothing changes on the way through the
        // open door. On the ride the windows stay clear.
        var cars = through_the_cars(lighting.eye.xyz, ray);
        if cars.x >= cars.y || cars.y <= 0.0 {
            cars = vec2<f32>(NEVER);
        }
        let is_in_there = cars.x < 0.0;
        let before = mist_before(ray, min(depth, max(cars.x, 0.0)), 0.0);
        let behind = mist_before(ray, depth, cars.y) * select(1.0, lighting.gorge.w, is_in_there);
        let mist = 1.0 - (1.0 - before) * (1.0 - behind);
        color = mix(color, air_far_away(), mist * select(1.0, 0.5, here.kind == GLOWS) * lighting.beam_from.w);
        color += lit_air(lighting.eye.xyz, ray, depth, pixel / SAMPLES) * vec3<f32>(1.18, 1.16, 1.08);
    }
    for (var nth = 0; nth < i32(lighting.shown_count.z); nth++) {
        let source = lighting.lights[i32(lighting.shown[nth].z)];
        let to_lamp = source.place.xyz - lighting.eye.xyz;
        let ahead = dot(to_lamp, ray);
        // Whoever stands in it does not see all of the picture in its colour.
        let glare = (1.0 - length(to_lamp - ray * clamp(ahead, 0.0, depth)) / source.halo.x) * smoothstep(0.0, source.halo.x, ahead);
        if glare > 0.0 {
            color += source.color.rgb * source.halo.y * glare * glare * glare * 0.8;
        }
    }
    // Bright light washes out a little as well.
    shines = max(shines, smoothstep(0.85, 1.6, max(color.r, max(color.g, color.b))) * 0.5);
    let rim = marks_beside(here, pixel, size);
    color = mix(mix(color, LINE, rim.y * 0.8), MARK, rim.x);
    color = winter_light(color);
    return vec4<f32>(felt(color, uv, flat_pixel).rgb, shines);
}
