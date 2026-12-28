//! After the Custodian falls, the railway brings the light back to town.
//! This small side view is drawn straight into the results page. It has
//! no simulation state and never delays a replay or a return to the title.

use crate::{
    art::raster,
    run::{Ending, Run, Screen},
};
use bevy::{prelude::*, window::PrimaryWindow};

#[derive(Component)]
pub struct Ticket;
#[derive(Component)]
pub struct Vista;

pub fn vista(parent: &mut ChildSpawnerCommands, images: &mut Assets<Image>) {
    let paper = images.add(raster::image(1, 1, vec![0; 4]));
    parent.spawn((
        Vista,
        ImageNode::new(paper),
        Node {
            display: Display::None,
            left: px(0),
            top: px(0),
            ..super::full_screen()
        },
    ));
}

#[derive(Default)]
pub struct Reel {
    seconds: f32,
    next: f32,
}

pub fn show(
    run: Res<Run>,
    screen: Res<State<Screen>>,
    mut view: Single<&mut Node, With<Vista>>,
    mut paper: Single<&mut Node, (With<Ticket>, Without<Vista>)>,
) {
    let won = *screen.get() == Screen::Over && run.ending == Some(Ending::TookTheCore);
    if won && view.display == Display::None {
        view.display = Display::Flex;
        paper.align_self = AlignSelf::FlexEnd;
        paper.margin.bottom = px(7);
    } else if !won && view.display != Display::None {
        view.display = Display::None;
        paper.align_self = AlignSelf::Auto;
        paper.margin.bottom = px(0);
    }
}

/// Layout has to finish first, even on the first frame. Otherwise the rails
/// move up through the train as soon as the tally takes its place.
pub fn draw(
    time: Res<Time<Real>>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut pictures: ResMut<Assets<Image>>,
    view: Single<(&ImageNode, &Node), With<Vista>>,
    paper: Single<&ComputedNode, With<Ticket>>,
    mut reel: Local<Reel>,
) {
    if view.1.display == Display::None {
        *reel = default();
        return;
    }
    reel.seconds += time.delta_secs().min(0.1);
    if reel.seconds < reel.next {
        return;
    }
    reel.next = (reel.next + 1. / 20.).max(reel.seconds);
    // Reserve room for the player's actual tally and earned skills. Both
    // change the height of the ticket, as does the size of the type.
    let pixel = scale.0 * window.scale_factor();
    let size = (window.physical_size().as_vec2() / pixel)
        .round()
        .as_ivec2()
        .clamp(IVec2::new(280, 180), IVec2::new(960, 500));
    let ticket = (paper.size().y / pixel).ceil() as i32;
    let track = (size.y - ticket - 24).clamp(66, size.y * 52 / 100);
    if let Some(mut texture) = pictures.get_mut(&view.0.image) {
        let scene = landscape(size, track, reel.seconds);
        if texture.size().as_ivec2() == size {
            texture.data = Some(scene.pixels);
        } else {
            *texture = raster::image(size.x as u32, size.y as u32, scene.pixels);
        }
    }
}

struct Scene {
    pixels: Vec<u8>,
    width: i32,
    height: i32,
}

fn mix(a: u32, b: u32, by: f32) -> u32 {
    let t = (by.clamp(0., 1.) * 256.) as u32;
    let r = 256 - t;
    let rb = ((a & 0xff00ff) * r + (b & 0xff00ff) * t) >> 8 & 0xff00ff;
    let g = ((a & 0xff00) * r + (b & 0xff00) * t) >> 8 & 0xff00;
    rb | g
}

fn hash(i: i32) -> i32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    let x = (x ^ (x >> 15)).wrapping_mul(0x21f0aaad);
    ((x ^ (x >> 16)) & 0x7fff_ffff) as i32
}

impl Scene {
    fn new(size: IVec2) -> Self {
        Self {
            pixels: vec![255; 4 * size.element_product() as usize],
            width: size.x,
            height: size.y,
        }
    }

    fn ink(&mut self, x: i32, y: i32, colour: u32) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        self.pixels[i..i + 3].copy_from_slice(&colour.to_be_bytes()[1..]);
    }

    fn tint(&mut self, x: i32, y: i32, colour: u32, by: f32) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        let old = u32::from_be_bytes([0, self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]]);
        self.ink(x, y, mix(old, colour, by));
    }

    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32) {
        let left = x.max(0);
        let right = (x + w).min(self.width);
        if left >= right {
            return;
        }
        let p = (colour << 8 | 255).to_be_bytes();
        for row in y.max(0)..(y + h).min(self.height) {
            let at = (row * self.width + left) as usize * 4;
            let end = at + (right - left) as usize * 4;
            self.pixels[at..end].as_chunks_mut::<4>().0.fill(p);
        }
    }

    fn light(&mut self, x: i32, y: i32, r: i32, colour: u32, power: f32) {
        for dy in -r..=r {
            for dx in -r..=r {
                let inside = r * r - dx * dx - dy * dy;
                if inside > 0 {
                    let f = inside as f32 / (r * r) as f32;
                    self.tint(x + dx, y + dy, colour, f * f * power);
                }
            }
        }
    }

    fn pine(&mut self, at: i32, base: i32, height: i32, dark: u32, rim: u32) {
        self.bar(at, base - height, 1, height, dark);
        for i in 0..height - 2 {
            // Uneven boughs catch the snow along the outer edges.
            let band_height = (height / 10).clamp(4, 15);
            let band = (i + height / 5) % band_height;
            let inches = hash((i / 3) * 331 + height) % 3;
            let full = (i + 2) * 3 / 13;
            let r = ((full * (band_height * 2 + band)) / (3 * band_height) + inches - 1).max(0);
            self.bar(at - r, base - height + i, 2 * r + 1, 1, dark);
            if band <= 3 && inches != 0 {
                self.bar(
                    at - r,
                    base - height + i,
                    (r / 3 + inches - 1).max(1),
                    1,
                    rim,
                );
            }
        }
    }
}

fn landscape(size: IVec2, y: i32, t: f32) -> Scene {
    let mut scene = Scene::new(size);
    // Ease to a stop beside the last lit house. Three different scroll
    // speeds keep the firs, chimneys and distant ridge apart.
    let f = (t / 9.).clamp(0., 1.);
    let glide = f * (2. - f);
    let engine = ((0.29 + glide * 0.49) * size.x as f32).round() as i32;
    let scroll = (glide * 131.).round() as i32;
    sky(&mut scene, y, t, scroll);
    valley(&mut scene, y, scroll, engine);
    viaduct(&mut scene, y, scroll);
    train(&mut scene, engine, y, t, glide);
    welcome(&mut scene, y, t, scroll);
    winter(&mut scene, y, t, scroll);
    scene
}

// Drift the clouds separately from the mountain so the sun appears through
// their gaps. The long ridges are fixed in the landscape, including the snow.
fn sky(scene: &mut Scene, rail: i32, t: f32, scroll: i32) {
    let sun = scene.width * 59 / 100 - scroll / 14;
    let eye = rail * 41 / 100;
    for row in 0..rail {
        let f = row as f32 / rail as f32;
        let hue = if f < 0.32 {
            mix(0x102045, 0x64578e, f / 0.32)
        } else {
            mix(0x64578e, 0xffb77d, (f - 0.32) * 3.7)
        };
        scene.bar(0, row, scene.width, 1, hue);
    }
    for i in 0..scene.width / 6 {
        let x = hash(i + 500) % scene.width;
        let y = hash(i + 600) % eye;
        scene.tint(
            x,
            y,
            0xffefdc,
            (0.68 + (i as f32 * 15. + t * 1.6).cos() * 0.32) * (1. - y as f32 / eye as f32),
        );
    }
    scene.light(sun, eye, rail * 4 / 5, 0xff9269, 0.65);
    scene.light(sun, eye, rail / 3, 0xffcd79, 0.82);
    let r = rail / 12;
    for y in -r..=r {
        let half = ((r * r - y * y) as f32).sqrt().round() as i32;
        scene.bar(sun - half, eye + y, half * 2 + 1, 1, 0xfffce4);
    }
    for i in 0..scene.width / 8 {
        let world = scene.width + 121;
        let start = (hash(i + 2550) % world + (t * 1.4) as i32 - scroll / 7).rem_euclid(world) - 85;
        let y = hash(i + 247) % eye + rail / 8;
        let len = 19 + hash(i + 176) % 64;
        let glow = y > eye * 3 / 4;
        for dx in 0..len {
            let frac = dx as f32 / len as f32;
            let density = 4. * frac * (1. - frac);
            let behind = (sun - (start + dx)).abs() < r && (y - eye).abs() < r;
            scene.tint(
                start + dx,
                y,
                if behind {
                    0xffc072
                } else if glow {
                    0xffd69a
                } else {
                    0xe69aad
                },
                density * 0.68,
            );
            if dx * 2 < len && dx * 9 > len {
                scene.tint(start + dx, y - 1, 0xab6893, density * 0.43);
            }
        }
    }

    for (width, offset, base, relief, ice, rock) in [
        (rail * 7 / 9, scroll / 8, 56, 40, 0xf0af9a, 0x825c80),
        (rail, scroll / 5 + 49, 72, 39, 0xb388a1, 0x453e69),
    ] {
        for x in 0..scene.width {
            let world = x + offset;
            let index = world.div_euclid(width);
            let local = world.rem_euclid(width);
            let peak = width / 3 + hash(index + width) % (width / 3);
            // Keep the pass open under the rising sun.
            let height = relief * (47 + hash(index + width * 3) % 66) / 100;
            let side = if local < peak {
                local * 100 / peak
            } else {
                (width - local) * 100 / (width - peak)
            };
            // A broken secondary ridge on the shadow side of each peak.
            let shoulder = 12 - (local * 5 / 3 - width / 3).abs() * 47 / width;
            let pass = 5 + (hash(index * 67) % 10);
            let summit = pass.max(side * height / 100 + shoulder.max(0));
            let rim = ((sun - x).abs() * 140 / scene.width).min(42);
            let cut = hash(world.div_euclid(5) + width) % 5 + hash(world + width) % 3;
            let top = (base - summit * (33 + rim) / 74 + cut) * rail / 100;
            let depth = (summit - 8 + hash(world / 3 + 33) % 7).max(0);
            let sunny = (x > sun) == (local < peak);
            scene.bar(x, top, 1, rail - top, rock);
            let flank = if sunny { ice } else { mix(ice, rock, 0.61) };
            let high = (depth * if sunny { 6 } else { 3 }) / 10;
            scene.bar(x, top, 1, high, flank);
            if sunny && summit > 11 {
                scene.ink(x, top, 0xffd1ac);
            }
            for d in 1..depth {
                let vein = if sunny { x - d } else { x + d };
                if hash(vein.div_euclid(2) + width) % 7 < 2 {
                    scene.tint(x, top + d, rock, 0.52);
                }
            }
        }
    }
}

fn valley(scene: &mut Scene, rail: i32, scroll: i32, engine: i32) {
    scene.bar(0, rail, scene.width, scene.height - rail, 0x373958);
    for layer in 0..3 {
        let offset = scroll * (layer + 1) / 4;
        let step = 3 + layer * 2;
        let colour = [0x554266, 0x2d3357, 0x192644][layer as usize];
        for i in -3..(scene.width + offset) / step + 4 {
            let x = i * step - offset;
            let slope = (((x + offset) as f32 * 0.021 + layer as f32 * 2.).sin() * 7.) as i32;
            let foot = rail + slope + (layer - 2) * rail / 12 + layer * 7;
            scene.bar(x, foot, step, scene.height - foot, colour);
            let rim = mix(colour, 0xdfaac6, 0.32);
            scene.pine(
                x,
                foot + 3,
                6 + layer * 2 + hash(i + layer * 110) % 9,
                colour,
                rim,
            );
        }
    }
    // Two rows of houses. Their windows wake from the nearest substation
    // outwards as the core car travels down the line.
    for (spacing, scale, high) in [(16, 1, 30), (32, 2, 18)] {
        let offset = scroll * (scale + 1) / 5;
        for i in -1..(scene.width + offset) / spacing + 2 {
            if hash(2900 + i * 19 + scale) % 6 == 0 {
                continue;
            }
            let x = i * spacing + hash(i + 37) % 5 - offset;
            let slope = (x + offset - (scene.width * 4 / 5 + 26 * (scale + 1)))
                .abs()
                .min(120);
            let base = rail - high + hash(i + 128) % 12 + slope / 6;
            // Snow piled up along the track and the slope under the eaves.
            scene.bar(
                x - 1,
                base,
                spacing + 3,
                rail - base + 2,
                if scale == 1 { 0x353351 } else { 0x232844 },
            );
            scene.bar(
                x - 1,
                base,
                spacing + 3,
                1,
                if scale == 1 { 0x695a7d } else { 0x847898 },
            );
            let seed = hash(i + scale * 83);
            let light = ((engine + 64 - x + seed % 14) as f32 / 18.).clamp(0., 1.);
            cottage(scene, x, base, scale, seed, light);
        }
    }
}

fn cottage(scene: &mut Scene, x: i32, y: i32, s: i32, seed: i32, power: f32) {
    let w = 6 + seed % 5;
    let h = 5 + seed % 4;
    let far = s == 1;
    let wall = if far {
        0x463d5d
    } else {
        [0x303454, 0x5e394f, 0x48324b][(seed % 3) as usize]
    };
    let eaves = y - h * s;
    let roof = if far { 0xae8296 } else { 0xa699be };
    scene.bar(x, eaves, w * s, h * s, wall);
    scene.bar(x + w * s, eaves, 4 * s, h * s, 0x21233d);
    scene.bar(x + 2 * s, eaves - 6 * s, 2 * s, 4 * s, wall);
    scene.bar(x + 2 * s, eaves - 6 * s, 2 * s, 1, 0xffcca8);
    for row in 0..4 {
        scene.bar(
            x + (3 - row) * s,
            eaves + (row - 4) * s,
            (w + 2) * s,
            s,
            roof,
        );
        scene.bar(x + w * s, eaves + (row - 4) * s, (row + 1) * s, s, 0x302a49);
        scene.bar(x + (3 - row) * s, eaves + (row - 4) * s, s, s, 0xffc9ae);
    }
    scene.bar(x - 1, eaves, (w + 5) * s, 1, 0x171933);
    let lit = mix(0x262940, 0xffd477, power);
    for dx in (1..w - 1).step_by(3) {
        let px = x + dx * s;
        scene.light(px, eaves + 3 * s, 4 * s, 0xff8e47, power * 0.49);
        scene.bar(px, eaves + 2 * s, 2 * s, 2 * s, lit);
        if !far {
            scene.bar(px, eaves + 2 * s, 1, 2 * s, mix(wall, 0xffeba6, power));
            scene.bar(px + s, eaves + 2 * s, 1, 2 * s, wall);
        }
    }
    scene.bar(x + (w + 1) * s, eaves + 2 * s, s, 2 * s, lit);
}

fn viaduct(scene: &mut Scene, rail: i32, scroll: i32) {
    // The girders sit on top of a row of stone arches. Reflections below
    // are broken up by the frozen river in the distance.
    for y in rail + 24..scene.height {
        let f = (y - rail - 24) as f32 / (scene.height - rail - 24) as f32;
        let colour = mix(0x474674, 0x121c37, f);
        scene.bar(0, y, scene.width, 1, colour);
        for i in 0..scene.width / 28 {
            let streak = hash(y * 1000 + i);
            let x = streak % scene.width;
            scene.bar(x, y, streak % 13, 1, mix(0x94708b, colour, 0.64 + f * 0.4));
        }
    }
    for i in 0..(scene.width + scroll) / 60 + 2 {
        let pier = i * 60 - scroll;
        for dx in -30i32..30 {
            let d = 30 - dx.abs();
            let gap = if d < 24 {
                ((24 * 24 - d * d) as f32).sqrt() as i32
            } else {
                0
            };
            let edge = rail + 39 - gap;
            let x = pier + dx;
            scene.bar(x, rail + 8, 1, edge - rail - 8, 0x211c36);
            if gap > 0 {
                scene.bar(x, edge - 6, 1, 6, 0x101431);
                scene.ink(x, edge - 7, 0x32304e);
            } else {
                scene.bar(x, edge, 1, scene.height, 0x10142b);
            }
        }
        for j in 0..15 {
            let stone = hash(i * 731 + j);
            let x = pier + stone % 46 - 23;
            scene.bar(x, rail + 9 + stone % 5, stone % 6 + 1, 1, 0x39314f);
        }
        scene.bar(pier - 6, rail + 34, 12, scene.height, 0x19203a);
        scene.bar(pier + 3, rail + 34, 4, scene.height, 0x0d152f);
        scene.bar(pier - 9, rail + 33, 18, 3, 0x111931);
        scene.bar(pier - 8, rail + 33, 13, 1, 0x59618d);
        scene.bar(pier - 3, rail + 10, 6, 16, 0x191a35);
        scene.bar(pier - 1, rail + 13, 2, 6, 0xffac55);
        scene.light(pier, rail + 15, 14, 0xff742a, 0.48);
        scene.bar(pier - 1, rail + 14, 2, 3, 0xffefa4);
    }
    scene.bar(0, rail, scene.width, 10, 0x0b1124);
    scene.bar(0, rail + 4, scene.width, 1, 0x534260);
    scene.bar(0, rail + 9, scene.width, 1, 0x634053);
    scene.bar(0, rail + 1, scene.width, 2, 0xbdb6d2);
    for x in 0..scene.width {
        let local = (x + scroll) % 12;
        scene.ink(x, rail + 5 + (local - 6).abs() / 2, 0x443650);
        if local == 0 {
            scene.bar(x, rail + 4, 1, 5, 0x695169);
        }
        let icicle = hash(x + scroll);
        if icicle % 4 == 0 {
            scene.bar(x, rail + 3, 1, icicle % 5, 0x8c86ab);
        }
    }
}

fn train(scene: &mut Scene, engine: i32, rail: i32, t: f32, glide: f32) {
    // Hot air blown back along the roof settles into a vertical plume.
    let travel = 1. - glide;
    for n in (0..13).rev() {
        let age = (t * 3. + n as f32).rem_euclid(13.);
        let mid = engine - 15 - (age * (1.9 + travel * 5.2)) as i32;
        let top = rail - 19 - (age * 1.72 + age.sin()) as i32;
        let size = 2 + (age * 0.66) as i32;
        for dy in -size..=size {
            let half = ((size * size - dy * dy) as f32).sqrt() as i32;
            for dx in -half..=half + 1 {
                let colour = if dy <= -size / 2 { 0xf7decd } else { 0xc6abb9 };
                scene.tint(mid + dx, top + dy, colour, 0.47 * (1. - age / 13.));
            }
        }
    }

    let under = 0x090f22;
    for car in 0..=4 {
        let x = engine - 32 - car * 35;
        scene.bar(x, rail - 5, 35, 3, under);
        for axle in [3, 8, 24, 29] {
            scene.bar(x + axle - 2, rail - 4, 5, 3, under);
            scene.bar(x + axle - 1, rail - 4, 3, 4, under);
            scene.ink(x + axle, rail - 2, 0x705669);
        }
        if car == 0 {
            continue;
        }
        scene.bar(x, rail - 16, 33, 12, under);
        scene.bar(x + 1, rail - 17, 31, 1, 0x7d687b);
        scene.bar(x + 2, rail - 18, 29, 1, 0xc0adbc);
        scene.bar(x + 1, rail - 14, 31, 8, 0x283150);
        scene.bar(x + 1, rail - 8, 31, 2, 0x934352);
        for w in 0..6 {
            let pane = x + 2 + w * 5;
            scene.bar(pane, rail - 14, 4, 6, 0x101733);
            if car == 1 {
                // Reflected blue from the core in its shock cage.
                scene.bar(pane, rail - 13, 4, 4, 0x3784a6);
                scene.bar(pane + 2, rail - 13, 1, 4, 0x82f9ed);
            } else if (w + car) % 5 != 1 {
                scene.bar(pane, rail - 13, 3, 4, 0xffaf62);
                scene.bar(pane, rail - 13, 3, 2, 0xffea95);
                scene.light(pane + 1, rail - 11, 6, 0xff832e, 0.2);
                if (car + w) % 4 == 2 {
                    scene.bar(pane, rail - 10, 2, 1, 0x493544);
                }
            }
        }
        if car == 1 {
            let c = x + 16;
            scene.bar(c - 5, rail - 18, 11, 14, 0x10182c);
            scene.bar(c - 4, rail - 19, 9, 16, 0x224660);
            scene.bar(c - 3, rail - 14, 7, 7, 0x228cc4);
            scene.bar(c - 1, rail - 15, 3, 9, 0x7ef6ff);
            scene.light(c, rail - 11, 23, 0x56e9ff, 0.58);
            scene.bar(c - 1, rail - 13, 3, 5, 0xeaffff);
        }
    }

    let x = engine - 32;
    scene.bar(x, rail - 15, 31, 11, under);
    scene.bar(x + 1, rail - 14, 29, 8, 0x324359);
    scene.bar(x, rail - 20, 13, 12, under);
    scene.bar(x - 1, rail - 21, 15, 2, 0x6a728c);
    scene.bar(x + 1, rail - 22, 12, 1, 0xd3c0bd);
    for window in [2, 7] {
        scene.bar(x + window, rail - 18, 4, 5, 0xffb864);
        scene.bar(x + window, rail - 18, 4, 2, 0xffee8e);
    }
    scene.bar(x + 15, rail - 20, 5, 6, under);
    scene.bar(x + 14, rail - 21, 7, 1, 0x753d4c);
    scene.bar(x + 15, rail - 19, 1, 4, 0xa54a4c);
    for dx in 0..6 {
        scene.bar(x + 14 + dx * 2, rail - 13, 1, 4, 0x151932);
    }
    scene.bar(x + 28, rail - 13, 4, 9, 0x501e33);
    scene.bar(x + 1, rail - 8, 31, 2, 0xdf5d38);
    scene.bar(x + 4, rail - 7, 22, 1, 0xffbf54);
    scene.bar(x + 6, rail - 4, 16, 1, 0x705061);
    scene.bar(x + 28, rail - 11, 5, 2, 0xffab5a);
    for dy in 0..4 {
        scene.bar(
            x + 26,
            rail - 5 + dy,
            7 + dy,
            1,
            if dy % 2 == 0 { 0xd35430 } else { 0x522333 },
        );
    }
    let y = rail - 11;
    for dx in 0..74 {
        let extent = 1 + dx / 6;
        for dy in -extent..=extent {
            let a = (1. - (dy as f32 / extent as f32).abs()) * (1. - dx as f32 / 74.);
            scene.tint(engine + dx, y + dx / 8 + dy, 0xffea99, a * 0.85);
        }
    }
    scene.light(engine, y, 16, 0xffb643, 0.59);
    scene.bar(engine - 2, y - 1, 4, 3, 0xfffee7);
}

fn winter(scene: &mut Scene, rail: i32, t: f32, scroll: i32) {
    for i in -3..(scene.width + scroll * 2) / 15 + 4 {
        let trunk = i * 15;
        let x = trunk - scroll * 2 + hash(i + 996) % 9;
        let edge = (x.min(scene.width - x) - scene.width / 5).min(0);
        let ht = ((scene.height - rail) / 3 + hash(trunk) % 33 - edge * 4 / 5)
            .clamp(12, scene.height - rail + 3);
        scene.pine(x, scene.height + 3, ht, 0x0d182e, 0x283654);
    }
    for i in -2..(scene.width + scroll * 3) / 23 + 3 {
        let x = i * 23 - scroll * 3 + hash(i + 75) % 13;
        let ht = ((scene.height - rail) / 5 + hash(i + 471) % 28).max(12);
        scene.pine(x, scene.height + 5, ht, 0x070e1f, 0x15213c);
    }
    for i in 0..(scene.width * scene.height / 590) {
        let parallax = 5 + i % 13;
        let x = (hash(i + 510) % scene.width
            - (t * 0.4 * parallax as f32) as i32
            - scroll * parallax / 10)
            .rem_euclid(scene.width);
        let y = (hash(i + 171) % scene.height + (t * parallax as f32) as i32) % scene.height;
        scene.tint(x, y, 0xfff6ef, 0.26 + parallax as f32 / 42.);
    }
}

// A little receiving platform enters from the right just before the stop.
// The signalkeeper and a child are waiting where the beam comes to rest.
fn welcome(scene: &mut Scene, rail: i32, t: f32, scroll: i32) {
    let edge = scene.width * 78 / 100 + 18 + 131 - scroll;
    if edge > scene.width + 20 {
        return;
    }
    let ink = 0x12162a;
    scene.bar(edge, rail - 2, scene.width, 12, ink);
    scene.bar(edge, rail - 2, scene.width, 1, 0xf5c299);
    scene.bar(edge, rail, scene.width, 2, 0x563444);
    scene.bar(edge, rail + 2, scene.width, 1, 0xb36a48);
    for rung in 0..5 {
        scene.bar(edge + 4 + rung * 6, rail + 4, 4, 1, 0x87554d);
    }
    let post = edge + 29;
    scene.bar(post - 1, rail - 26, 3, 24, ink);
    scene.bar(post - 3, rail - 7, 7, 5, ink);
    scene.bar(post - 11, rail - 26, 14, 2, ink);
    for dx in 0..6 {
        scene.bar(post - 8 + dx, rail - 24 + dx, 2, 1, ink);
    }
    scene.bar(post - 13, rail - 24, 6, 6, ink);
    scene.bar(post - 12, rail - 23, 4, 4, 0xffb467);
    scene.light(post - 10, rail - 21, 17, 0xff7629, 0.52);
    scene.bar(post - 11, rail - 23, 2, 4, 0xfff6a0);
    for (delta, height, cloth) in [(7, 8, 0xeb4c32), (15, 12, 0x334663)] {
        let x = edge + delta;
        let y = rail - height - 2;
        scene.bar(x - 2, y, 4, height, ink);
        scene.bar(x - 3, y + 4, 6, height - 6, ink);
        scene.bar(x - 2, y + 4, 3, height - 6, cloth);
        scene.bar(x - 3, y + 3, 4, 1, 0xffa050);
        scene.bar(x - 2, y - 1, 3, 1, cloth);
        scene.bar(x - 3, y, 5, 1, cloth);
        scene.bar(x - 2, y + 1, 2, 2, 0xffc28c);
        scene.bar(x - 1, rail - 4, 1, 2, 0x705065);
        if delta == 15 {
            // A scarf trailing away and a hand waving to the driver.
            let up = ((t * 5.).sin() * 1.8) as i32;
            scene.bar(x + 1, y + 3, 5, 1, 0xd95638);
            scene.bar(x + 5, y + 3 + up, 4, 1, 0xf67946);
            scene.bar(x - 5, y + 4, 3, 2, ink);
            scene.bar(x - 6, y + 1 + up, 2, 4 - up, ink);
            scene.bar(x - 6, y + 1 + up, 2, 1, 0xf5be7f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_return_trip_fits_the_largest_and_smallest_screens() {
        for (size, rail) in [
            (IVec2::new(280, 180), 66),
            (IVec2::new(427, 240), 102),
            (IVec2::new(960, 500), 260),
        ] {
            let start = landscape(size, rail, 0.);
            let end = landscape(size, rail, 10.);
            assert_eq!(end.pixels.len(), size.element_product() as usize * 4);
            assert!(end.pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
            let figures = &end.pixels
                [(rail - 22) as usize * size.x as usize * 4..(rail * size.x * 4) as usize];
            assert!(
                figures
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[1] > 235 && p[2] > 245),
                "the core is on the bridge"
            );
            assert!(start.pixels != end.pixels);
        }
    }
}
