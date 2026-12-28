import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

// The table is painted once, without light. A place on it has a column, a row and a height. On the picture
// it lies so many rows higher.
struct Lamp {
    // Column, row, height, radius.
    place: vec4<f32>,
    // Color, power.
    color: vec4<f32>,
    // Radius and power of the lit air around it, and whether things on the table stand in its way.
    halo: vec4<f32>,
}

struct Sprite {
    // First column and row of the picture, width, height.
    at: vec4<f32>,
    // First column and row on the sheet, how high it is lifted, and whether it is the player.
    cell: vec4<f32>,
}

struct Table {
    // First column and row in sight, pixels of the table for each of the canvas, seconds.
    view: vec4<f32>,
    // Its width and height, how dark the picture is, and how much light comes from the ceiling.
    canvas: vec4<f32>,
    // The lamp over the table: column, row, height, power. Then where it shines, how far around it, and its color.
    lamp: vec4<f32>,
    aim: vec4<f32>,
    tint: vec4<f32>,
    // The shadow on the wall: first column and row, how much larger than the piece, how dark. Then its piece.
    shadow: vec4<f32>,
    shadow_cell: vec4<f32>,
    // How brightly each kind of light shines, and the windows of each land.
    shines: array<vec4<f32>, 2>,
    lands: array<vec4<f32>, 2>,
    // Number of lamps, sprites, things that move, and how far the land behind the windows has gone by.
    count: vec4<f32>,
    // Where the plant begins, and how much of it glows at the right edge while it is out of sight.
    plant: vec4<f32>,
    lamps: array<Lamp, 40>,
    sprites: array<Sprite, 24>,
    // Column, row, radius and top.
    blocks: array<vec4<f32>, 6>,
    // For each track how it is lit, which way the light runs on it, from where, and its color.
    tracks: array<vec4<f32>, 96>,
    // Column and row of the picture where it rises, how high it gets, and how wide it is.
    steam: array<vec4<f32>, 8>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> table: Table;
// Alpha is the height plus 64.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var colors: texture_2d<f32>;
// Alpha is what shines with it, in sixteenths.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var normals: texture_2d<f32>;
// Track, half of how far along it, rail, and what it belongs to with eight times its land.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var marks: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var tops: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var sheet: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var sheet_normals: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var player: texture_2d<f32>;

const WALL_ROWS: f32 = 192.0;
const NOTHING: u32 = 0u;
const TABLE: u32 = 1u;
const WALL: u32 = 2u;
const FRONT: u32 = 3u;
const FLOOR: u32 = 4u;
const WINDOW: u32 = 5u;
const HOMES: u32 = 1u;
const REACTOR: u32 = 3u;
// Nothing on the table stands higher.
const HIGHEST: f32 = 112.0;

fn hash(at: vec2<f32>) -> f32 {
    let p = vec2<u32>(vec2<i32>(floor(at)) + 4096);
    var h = p.x * 374761393u + p.y * 668265263u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    return f32((h ^ (h >> 16u)) & 65535u) / 65536.0;
}

fn smooth_noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    var share = at - cell;
    share = share * share * (3.0 - 2.0 * share);
    let upper = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), share.x);
    let lower = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), share.x);
    return mix(upper, lower, share.y);
}

fn clouds(at: vec2<f32>) -> f32 {
    return smooth_noise(at) * 0.55
        + smooth_noise(at * 2.1 + vec2<f32>(17.0, 5.0)) * 0.3
        + smooth_noise(at * 4.3 + vec2<f32>(41.0, 23.0)) * 0.15;
}

// A little unevenness, so that few tones do not end in hard lines.
fn dots(at: vec2<f32>) -> f32 {
    let p = vec2<i32>(at);
    return (f32((p.x + p.y * 2) & 3) + 0.5) / 4.0 - 0.5;
}

// A place in the axes of the models, x to the lower right and y to the lower left.
fn model(place: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(place.y + place.x * 0.5, place.y - place.x * 0.5, place.z);
}

fn shine(kind: u32) -> f32 {
    return table.shines[kind / 4u][kind % 4u];
}

fn reactor() -> f32 {
    return shine(REACTOR);
}

// How much light gets from a lamp to a place on the table, past whatever stands on it.
fn open_way(place: vec3<f32>, lamp: vec3<f32>, steps: i32, blur: f32, with_blocks: bool) -> f32 {
    let way = lamp - place;
    // Above the highest thing nothing is in the way any more.
    let share = select(1.0, min((min(HIGHEST, lamp.z + 1.0) - place.z) / way.z, 1.0), way.z > 1.0);
    let last = vec2<i32>(textureDimensions(tops)) - 1;
    var open = 1.0;
    for (var i = 0; i < steps; i++) {
        let t = share * (f32(i) + 0.6) / f32(steps);
        let at = place + way * t;
        let gone = t * length(vec2<f32>(way.x, 2.0 * way.y));
        if gone < 1.6 {
            continue;
        }
        let top = textureLoad(tops, clamp(vec2<i32>(at.xy), vec2<i32>(0), last), 0).r * 255.0 - 64.0;
        open = min(open, (at.z - top) / (1.2 + blur * gone) + 0.35);
        if open <= 0.0 {
            return 0.0;
        }
    }
    if with_blocks {
        for (var i = 0; i < i32(table.count.z); i++) {
            let block = table.blocks[i];
            let start = (block.xy - place.xy) * vec2<f32>(1.0, 2.0);
            let along = way.xy * vec2<f32>(1.0, 2.0);
            // Nothing darkens itself.
            if length(start) < block.z * 1.5 && place.z > 6.0 {
                continue;
            }
            let t = clamp(dot(start, along) / max(dot(along, along), 1.0), 0.0, 1.0);
            let beside = length(start - along * t) / block.z - 0.7;
            let above = (place.z + way.z * t - block.w) / 4.0;
            open = min(open, max(beside * 2.0, above));
        }
    }
    return ceil(clamp(open, 0.0, 1.0) * 3.0) / 3.0;
}

// The night that goes by behind the windows.
fn night(at: vec2<f32>) -> vec3<f32> {
    let seconds = table.view.w;
    let gone = table.count.w;
    // It is far away, so it moves less than the table does.
    let x = at.x - table.view.x * 0.82;
    let y = at.y;
    var color = mix(vec3<f32>(0.010, 0.017, 0.036), vec3<f32>(0.050, 0.080, 0.125), smoothstep(-60.0, 64.0, y));
    var cloud = clouds(vec2<f32>((x + gone * 0.06 + seconds * 1.2) / 46.0, y / 13.0));
    cloud = floor(cloud * 7.0 + dots(at) * 0.8) / 7.0;
    color += vec3<f32>(0.030, 0.042, 0.062) * smoothstep(0.42, 0.75, cloud);
    let moon = 1.0 - length((vec2<f32>(x, y) - vec2<f32>(330.0, 26.0)) / vec2<f32>(110.0, 52.0));
    color += vec3<f32>(0.05, 0.065, 0.08) * max(moon, 0.0) * (0.5 + cloud);
    // The plant colours the sky above it.
    let right = table.view.x + table.canvas.x * table.view.z;
    var glow = exp(-max(table.plant.x - 20.0 - at.x, 0.0) / 560.0) * (0.35 + 0.65 * smoothstep(-70.0, 70.0, y));
    let edge = clamp(1.0 - (right - at.x) / 330.0, 0.0, 1.0);
    glow += table.plant.y * edge * edge * (0.6 + 0.65 * smoothstep(-40.0, 70.0, y));
    glow = floor(glow * 12.0 + dots(at) * 0.7) / 12.0;
    color += vec3<f32>(0.018, 0.105, 0.165) * glow * reactor() * 1.5;
    let ridge = 50.0 - clouds(vec2<f32>((x + gone * 0.22) / 38.0, 3.0)) * 24.0;
    if y > ridge {
        color = mix(color, vec3<f32>(0.022, 0.034, 0.055), 0.75);
    }
    let wood = x + gone * 0.6;
    let fir = 62.0 - hash(vec2<f32>(floor(wood / 7.0), 7.0)) * 17.0;
    let from_trunk = abs(fract(wood / 7.0) - 0.5) * 2.0;
    if y > fir + from_trunk * 9.0 || y > 63.0 + hash(vec2<f32>(floor(wood / 3.0), 2.0)) * 3.0 {
        color = vec3<f32>(0.008, 0.013, 0.022);
    }
    for (var i = 0; i < 3; i++) {
        let layer = f32(i);
        let drift = vec2<f32>(gone * (1.3 + layer * 0.9) + seconds * (9.0 + layer * 7.0), -seconds * (13.0 + layer * 9.0));
        let grid = vec2<f32>(x, y) + drift;
        let size = vec2<f32>(17.0 - layer * 3.0, 15.0 - layer * 2.0);
        let cell = floor(grid / size);
        let lot = vec2<f32>(hash(cell + layer * 31.0), hash(cell + layer * 31.0 + 9.0));
        let flake = floor(grid - cell * size - lot * (size - 2.0));
        let long = 1.0 + min(table.plant.z * (0.09 + layer * 0.05), 9.0);
        if hash(cell + 3.0 + layer) > 0.45 && flake.x >= 0.0 && flake.x < long && flake.y == 0.0 {
            color += vec3<f32>(0.13, 0.16, 0.20) * (0.35 + layer * 0.3);
        }
    }
    return color;
}

// How dark the shadow of the marked boss is on the wall.
fn shadow_at(at: vec2<f32>) -> f32 {
    if table.shadow.w <= 0.0 {
        return 0.0;
    }
    let cell = floor((at - table.shadow.xy) / table.shadow.z);
    if any(cell < vec2<f32>(0.0)) || any(cell >= table.shadow_cell.zw) {
        return 0.0;
    }
    return step(0.001, textureLoad(sheet, vec2<i32>(table.shadow_cell.xy + cell), 0).a);
}

// How thick it is, and how much light it catches.
fn puff(at: vec2<f32>, steam: vec4<f32>, number: f32, leans: f32) -> vec2<f32> {
    let up = (steam.y - at.y) / steam.z;
    if up < -0.12 || up > 1.0 {
        return vec2<f32>(0.0);
    }
    let middle = steam.x + leans * pow(max(up, 0.0), 1.4);
    let aside = (at.x - middle) / (steam.w * (1.0 + up * 1.3));
    let seconds = table.view.w;
    let curl = clouds(vec2<f32>((at.x - middle) / (steam.w * 0.62) + number * 7.0, (at.y + seconds * (6.0 + number)) / (steam.w * 0.42)));
    let thick = (1.0 - abs(aside) * 1.05 + (curl - 0.5) * 1.9) * smoothstep(-0.10, 0.06, up) * (1.0 - up * up);
    return vec2<f32>(
        floor(clamp(thick * 1.25 + dots(at) * 0.22, 0.0, 1.0) * 4.0) / 4.0,
        clamp(0.55 - aside * 0.5 + (curl - 0.5) * 1.2, 0.0, 1.0),
    );
}

fn seen(pixel: vec2<i32>) -> vec3<f32> {
    let spot = clamp(pixel, vec2<i32>(0), vec2<i32>(textureDimensions(colors)) - 1);
    let painted = textureLoad(colors, spot, 0);
    let mark = vec4<u32>(textureLoad(marks, spot, 0) * 255.0 + 0.5);
    let faces = textureLoad(normals, spot, 0);
    var paint = painted.rgb;
    var height = painted.a * 255.0 - 64.0;
    var normal = faces.rgb;
    var shines = u32(faces.a * 15.9 + 0.05);
    var kind = mark.a & 7u;
    let land = mark.a >> 3u;
    var is_piece = false;
    let ground = height;

    for (var i = 0; i < i32(table.count.y); i++) {
        let sprite = table.sprites[i];
        let step = pixel - vec2<i32>(sprite.at.xy);
        if any(step < vec2<i32>(0)) || any(step >= vec2<i32>(sprite.at.zw)) {
            continue;
        }
        let start = vec2<i32>(sprite.cell.xy) + step;
        let is_player = sprite.cell.w > 0.5;
        var texel = vec4<f32>(0.0);
        if is_player {
            texel = textureLoad(player, start, 0);
        } else {
            texel = textureLoad(sheet, start, 0);
        }
        let up = texel.a * 255.0 - 64.0 + sprite.cell.z;
        if texel.a == 0.0 || up + 1.5 < ground {
            continue;
        }
        paint = texel.rgb;
        height = up;
        kind = TABLE;
        is_piece = true;
        shines = 0u;
        if is_player {
            // It is flat, and gets the light like something round.
            let side = (f32(step.x) + 0.5) / sprite.at.z * 2.0 - 1.0;
            normal = normalize(vec3<f32>(0.45 + side * 0.6, 0.45 - side * 0.6, 0.62)) * 0.5 + 0.5;
        } else {
            let way = textureLoad(sheet_normals, start, 0);
            normal = way.rgb;
            shines = u32(way.a * 15.9 + 0.05);
        }
    }

    let at = vec2<f32>(pixel) + vec2<f32>(0.5, 0.5 - WALL_ROWS);
    let place = vec3<f32>(at.x, at.y + height, height);
    let way = normalize(normal * 2.0 - 1.0);
    let is_wall = kind == WALL || kind == WINDOW;
    let ceiling = table.canvas.w;
    let shadow = shadow_at(at);
    let right = table.view.x + table.canvas.x * table.view.z;
    var color = vec3<f32>(0.0);

    if kind == WINDOW && !is_piece {
        color = night(at) * (1.0 - shadow * table.shadow.w);
    } else if kind == NOTHING || (kind == FLOOR && ceiling < 0.01) {
        color = vec3<f32>(0.0035, 0.005, 0.009);
        let away = length((at - vec2<f32>(table.aim.x, 330.0)) / vec2<f32>(230.0, 70.0));
        color += vec3<f32>(0.012, 0.0085, 0.0055) * max(1.0 - away, 0.0);
    } else {
        var light = vec3<f32>(0.034, 0.044, 0.074);
        let moon = normalize(vec3<f32>(-0.75, -0.75, 0.55));
        let mine = model(place);
        if kind == TABLE {
            // Moonlight falls in through the windows, but not into the gap.
            let deep = select(1.0, max(0.0, 1.0 + height / 18.0), height < -1.0);
            light += vec3<f32>(0.150, 0.225, 0.375) * max(dot(way, moon) + 0.18, 0.0) * deep;
        } else if kind == FRONT {
            let near = 1.0 - clamp(abs(at.x - table.lamp.x) / 230.0, 0.0, 1.0);
            light = vec3<f32>(0.05, 0.062, 0.095)
                + table.tint.rgb * table.lamp.w * 0.36 * near * near * (1.0 - smoothstep(290.0, 312.0, at.y));
        }
        // The plant shines from the right along the whole table.
        let edge = clamp(1.0 - (right - at.x) / 300.0, 0.0, 1.0);
        if is_wall {
            light += vec3<f32>(0.05, 0.24, 0.38)
                * (exp(-max(table.plant.x - at.x, 0.0) / 330.0) + table.plant.y * edge * edge * 1.6)
                * reactor() * 0.30;
        } else {
            let from_there = normalize(vec3<f32>(0.62, -0.42, 0.42));
            var share = exp(-max(table.plant.x - at.x, 0.0) / 700.0) * step(at.x, table.plant.x);
            share += table.plant.y * edge * edge * 1.5;
            light += vec3<f32>(0.05, 0.24, 0.38) * share * reactor() * max(dot(way, from_there) + 0.12, 0.0) * 1.7;
        }
        if ceiling > 0.0 {
            var share = 0.20 + 0.52 * max(dot(way, normalize(vec3<f32>(0.35, 0.5, 1.0))), 0.0);
            share = select(share, 0.24, is_wall);
            share = select(share, 0.40, kind == FRONT);
            share = select(share, 0.13, kind == FLOOR);
            light += ceiling * vec3<f32>(1.0, 0.86, 0.66) * share;
        }
        if table.lamp.w > 0.0 {
            var pool = 0.0;
            if is_wall {
                let away = (at - vec2<f32>(table.lamp.x, 70.0)) / vec2<f32>(150.0, 85.0);
                pool = max(1.0 - length(away), 0.0) * 0.16;
            } else {
                let away = length((place.xy - table.aim.xy) * vec2<f32>(1.0, 2.0));
                pool = 1.0 - smoothstep(table.aim.z * 0.30, table.aim.z, away);
                pool = max(pool, 0.13 * (1.0 - smoothstep(60.0, 420.0, away)) * step(at.x, table.plant.x + 16.0));
            }
            pool *= select(1.0, 0.62, is_piece);
            if pool > 0.004 {
                let to_lamp = normalize(model(table.lamp.xyz) - mine);
                let turned = clamp(dot(way, to_lamp) * 1.25 + 0.12, 0.0, 1.2);
                var open = 1.0;
                if !is_wall {
                    open = open_way(place + vec3<f32>(0.0, 0.0, 1.2), table.lamp.xyz, 26, 0.045, true);
                }
                light += table.tint.rgb * table.lamp.w * pool * turned * (0.10 + 0.90 * open);
            }
        }
        for (var i = 0; i < i32(table.count.x); i++) {
            let lamp = table.lamps[i];
            let to_lamp = model(lamp.place.xyz) - mine;
            let away = length(to_lamp * vec3<f32>(1.0, 1.0, 0.8)) / lamp.place.w;
            if away >= 1.0 {
                continue;
            }
            let reach = 1.0 - away;
            let power = lamp.color.a * reach * reach * (3.0 - 2.0 * reach);
            if power < 0.008 {
                continue;
            }
            let turned = clamp(dot(way, normalize(to_lamp + vec3<f32>(0.0, 0.0, 0.01))) * 1.4 + 0.40, 0.06, 1.2);
            var open = 1.0;
            if lamp.halo.z > 0.5 && !is_wall {
                open = open_way(place + vec3<f32>(0.0, 0.0, 1.0), lamp.place.xyz, 14, 0.06, false);
            }
            light += lamp.color.rgb * power * turned * open;
        }
        if is_wall {
            light *= mix(1.0, 0.55, (1.0 - smoothstep(0.0, 20.0, at.y)) * (1.0 - ceiling));
            light *= 1.0 - shadow * table.shadow.w;
        }
        color = paint * light;
        if shines > 0u {
            var power = shine(shines);
            if shines == HOMES {
                // Here and there one of them goes out for a while.
                let lot = hash(floor(at / 2.0) + 7.0);
                power = table.lands[land / 4u][land % 4u] * (0.75 + 0.25 * step(0.12, fract(lot + table.view.w * 0.03)));
            }
            color = mix(color, paint * 1.45 * power + color * 0.3, min(power * 1.6, 1.0) * 0.5 + 0.5);
        }
        if !is_piece && mark.r > 0u {
            color = lit_track(color, mark);
        }
        if height < 0.0 && kind == TABLE {
            // Mist lies in the gap.
            var mist = clamp(-height / 40.0, 0.0, 1.0);
            let seconds = table.view.w;
            let drift = clouds(vec2<f32>(at.x / 11.0 + seconds * 0.05, abs(at.y) / 5.0 + 90.0 - seconds * 0.11));
            mist *= 0.55 + 0.7 * floor(drift * 5.0) / 5.0;
            let bank = clouds(vec2<f32>(at.x / 17.0 - seconds * 0.07 + 90.0, abs(at.y) / 4.0 + seconds * 0.05));
            let shade = 1.25 - clamp((at.y - 130.0) / 160.0, 0.0, 1.0) * 1.1;
            let glow = vec3<f32>(0.0035, 0.019, 0.031) * (0.3 + reactor() * 1.2) * shade
                * (0.35 + 1.5 * floor(smoothstep(0.35, 0.7, bank) * 4.0) / 4.0);
            color = mix(color, glow, clamp(mist * 1.2, 0.0, 0.94));
        }
    }
    color += lit_air(at, height, is_wall, kind == WINDOW, shadow);
    for (var i = 0; i < 8; i++) {
        let steam = table.steam[i];
        if steam.z <= 0.0 {
            continue;
        }
        let from_plant = i < 2;
        let cloud = puff(at, steam, f32(i) + 1.0, select(-12.0, -26.0, from_plant));
        if cloud.x > 0.0 {
            let up = clamp((steam.y - at.y) / steam.z, 0.0, 1.0);
            let blue = mix(
                vec3<f32>(0.13, 0.50, 0.72) * reactor(),
                vec3<f32>(0.085, 0.115, 0.165) * (0.6 + reactor() * 0.5),
                smoothstep(0.0, 0.62, up),
            ) * (0.55 + cloud.y * 0.9);
            let grey = vec3<f32>(0.055, 0.056, 0.066) * (0.4 + cloud.y);
            color = mix(color, select(grey, blue, from_plant), cloud.x * select(0.5, 0.92, from_plant));
        }
    }
    return color;
}

// Where one can go the rails are lit, and on the marked way the light runs ahead.
fn lit_track(color: vec3<f32>, mark: vec4<u32>) -> vec3<f32> {
    let track = table.tracks[mark.r - 1u];
    if track.x == 0.0 {
        return color;
    }
    let is_rail = mark.b > 0u;
    var tint = vec3<f32>(1.0, 0.62, 0.22);
    if track.w == 1.0 {
        tint = vec3<f32>(1.0, 0.16, 0.10);
    } else if track.w == 2.0 {
        tint = vec3<f32>(0.35, 0.80, 1.0);
    }
    if track.x < 0.0 {
        // The way that lies behind the train.
        let share = select(0.0, 0.16, is_rail) + table.canvas.w * 0.75;
        return mix(color, tint * select(0.5, 0.9, is_rail), clamp(share, 0.0, 0.95));
    }
    if track.x < 0.6 {
        return select(color + tint * 0.035, mix(color, tint * 0.62, 0.85), is_rail);
    }
    let along = track.z + track.y * f32(mark.g) * 2.0;
    let dash = step(0.45, fract((along - table.view.w * 26.0) / 22.0));
    return select(color + tint * 0.10 * dash, mix(color, tint * (0.30 + 1.25 * dash), 0.88), is_rail);
}

fn lit_air(at: vec2<f32>, height: f32, is_wall: bool, is_window: bool, shadow: f32) -> vec3<f32> {
    var air = vec3<f32>(0.0);
    if table.shadow.w > 0.0 && is_wall {
        let middle = table.shadow.x + table.shadow_cell.z * table.shadow.z * 0.5;
        var red = max(1.0 - length((at - vec2<f32>(middle, 84.0)) / vec2<f32>(118.0, 92.0)), 0.0);
        red = floor((red + dots(at) * 0.05) * 10.0) / 10.0;
        air += vec3<f32>(0.30, 0.040, 0.022) * red * red * (1.0 - shadow) * table.shadow.w * select(0.45, 1.0, is_window);
    }
    for (var i = 0; i < i32(table.count.x); i++) {
        let lamp = table.lamps[i];
        if lamp.halo.x <= 0.0 {
            continue;
        }
        let away = (at - vec2<f32>(lamp.place.x, lamp.place.y - lamp.place.z)) * vec2<f32>(1.0, 1.15);
        let glare = 1.0 - length(away) / lamp.halo.x;
        if glare > 0.0 {
            let nearer = clamp((height - lamp.place.z - 10.0) / 18.0, 0.0, 1.0);
            air += lamp.color.rgb * lamp.halo.y * glare * glare * glare * (1.0 - nearer * 0.8);
        }
    }
    // The cone under the lamp, and dust in it.
    if table.lamp.w > 0.0 {
        let top = vec2<f32>(table.lamp.x, table.lamp.y - table.lamp.z + 2.0);
        let down = clamp((at.y - top.y) / (table.aim.y - top.y), 0.0, 1.0);
        let aside = abs(at.x - mix(top.x, table.aim.x, down)) / mix(17.0, table.aim.z * 0.62, down);
        var cone = (1.0 - smoothstep(0.25, 1.0, aside)) * step(top.y, at.y) * (1.0 - down) * (1.0 - down * 0.3);
        cone = floor(cone * 9.0 + dots(at) * 1.1) / 9.0;
        air += table.tint.rgb * max(cone, 0.0) * 0.020 * table.lamp.w;
        if aside < 1.0 && at.y > top.y {
            let seconds = table.view.w;
            for (var i = 0; i < 12; i++) {
                let n = f32(i);
                let mote = vec2<f32>(
                    table.lamp.x + sin(n * 2.4 + seconds * 0.13 + n) * 62.0,
                    (n * 37.7 + seconds * (2.0 + n % 3.0)) % 150.0 + 48.0,
                );
                if all(floor(mote) == floor(at)) {
                    air += table.tint.rgb * 0.10 * (0.4 + 0.6 * sin(seconds * 0.7 + n * 1.7));
                }
            }
        }
    }
    return air;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = floor(mesh.uv * table.canvas.xy);
    let scale = table.view.z;
    var color = vec3<f32>(0.0);
    if scale < 1.001 {
        color = seen(vec2<i32>(table.view.xy + pixel));
    } else {
        // From afar each pixel shows a few of the table, the bright ones a little more.
        let start = table.view.xy + pixel * scale;
        let to = start + scale;
        var sum = 0.0;
        for (var y = floor(start.y); y < to.y; y += 1.0) {
            for (var x = floor(start.x); x < to.x; x += 1.0) {
                let corner = vec2<f32>(x, y);
                let covered = min(to, corner + 1.0) - max(start, corner);
                let here = seen(vec2<i32>(corner));
                let weight = covered.x * covered.y * (1.0 + dot(here, vec3<f32>(0.5)));
                color += here * weight;
                sum += weight;
            }
        }
        color /= max(sum, 0.0001);
    }
    let bright = max(color.r, max(color.g, color.b));
    color /= 1.0 + max(bright - 0.75, 0.0) * 0.55;
    // The same hand as in the light of the world: the dark is blue, and the corners are darker.
    let grey = dot(color, vec3<f32>(0.3, 0.5, 0.2));
    color = mix(vec3<f32>(grey), color, 0.96);
    color *= mix(vec3<f32>(1.0), vec3<f32>(0.72, 0.82, 1.0), (1.0 - clamp(grey / 0.32, 0.0, 1.0)) * 0.6);
    let from_middle = length((mesh.uv * 2.0 - 1.0) * vec2<f32>(1.0, 0.9));
    color *= (1.0 - smoothstep(0.62, 1.52, from_middle) * 0.55) * (1.0 - table.canvas.z);
    // What is brighter than this washes out into the pixels around it.
    let glow = clamp((bright - 0.6) / max(bright, 0.001), 0.0, 1.0) * 0.7 * (1.0 - table.canvas.z);
    return vec4<f32>(color, glow);
}
