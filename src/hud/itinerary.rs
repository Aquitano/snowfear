//! Looking out along each line from the route page.
//!
//! The industrial skyline, lake, airfield, boulevard, polar sea and array
//! move while the player reads the timetable. The nearest ridge stays put.
//! Never change the stop, time, weather or random stream behind a menu.

use super::landscape::{Scene, dimensions, hash, mix};
use crate::{
    art::raster,
    choices::Choice,
    menu::{Menu, MenuKind},
    stops::Land,
};
use bevy::{prelude::*, window::PrimaryWindow};

#[derive(Component)]
pub struct Horizon;

pub fn spawn(commands: &mut Commands, images: &mut Assets<Image>) {
    let paper = images.add(raster::image(1, 1, vec![0; 4]));
    commands.spawn((
        Horizon,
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
pub struct View {
    land: Option<Land>,
    seconds: f32,
    next: f32,
}

pub fn show(
    menu: Res<Menu>,
    time: Res<Time<Real>>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut pictures: ResMut<Assets<Image>>,
    mut view: Single<(&ImageNode, &mut Node), With<Horizon>>,
    mut reel: Local<View>,
) {
    let visible = menu.kind == Some(MenuKind::Lands);
    super::show(&mut view.1, visible);
    if !visible {
        if reel.land.is_some() {
            *reel = default();
        }
        return;
    }
    // Back keeps the country we just saw. Visiting another row repaints
    // immediately, even when the mouse crosses several names in a frame.
    let land = match MenuKind::Lands.choices().get(menu.cursor) {
        Some(Choice::Land(land)) => *land,
        _ => reel.land.unwrap_or(Land::Works),
    };
    let size = dimensions(&window, &scale);
    reel.seconds += time.delta_secs().min(0.1);
    let Some(texture) = pictures.get(&view.0.image) else {
        return;
    };
    if reel.land == Some(land) && texture.size().as_ivec2() == size && reel.seconds < reel.next {
        return;
    }
    reel.land = Some(land);
    reel.next = (reel.next + 1. / 20.)
        .max(reel.seconds)
        .min(reel.seconds + 1. / 20.);
    if let Some(mut texture) = pictures.get_mut(&view.0.image) {
        itinerary(size, land, reel.seconds).paint(&mut texture);
    }
}

fn itinerary(size: IVec2, land: Land, t: f32) -> Scene {
    let mut scene = Scene::new(size);
    // Keep the focus in the gap beside a 200 pixel timetable, its paper
    // border and the right margin. On a tiny screen the ridge continues
    // under the menu, just as on the journey.
    let x = ((size.x - 238) / 2).max(56);
    let water = size.y * 69 / 100;
    let [top, sky, rim, far, near, bank, glint] = match land {
        Land::Works => [
            0x291e3c, 0xa84b4c, 0xffbc62, 0x904150, 0x482742, 0x150f26, 0xff8836,
        ],
        Land::Woods => [
            0x070e30, 0x226681, 0x91edc6, 0x215075, 0x172b4c, 0x081329, 0x8cecdb,
        ],
        Land::Waste => [
            0x3c3159, 0xc45c52, 0xffd789, 0xa4564c, 0x673a4b, 0x23152e, 0xffb345,
        ],
        Land::City => [
            0x110e31, 0x5a3350, 0xffa24a, 0x4a2f55, 0x2a1f4d, 0x0d1026, 0xffb04a,
        ],
        Land::Ice => [
            0x080e33, 0x1e4478, 0x77ddf8, 0x3461a8, 0x253667, 0x091530, 0x79eeff,
        ],
        Land::Institute => [
            0x110f36, 0x753d9d, 0xff9f9e, 0x67357a, 0x32265c, 0x110e32, 0xc8a5ff,
        ],
    };
    sky_light(&mut scene, water, [top, sky, rim], t, land);
    match land {
        Land::Works => foundry(&mut scene, x, water, t),
        Land::Woods => pine_lake(&mut scene, x, water, t),
        Land::Waste => airfield(&mut scene, x, water, t),
        Land::City => boulevard(&mut scene, x, water, t),
        Land::Ice => shelf(&mut scene, x, water, t),
        Land::Institute => array(&mut scene, x, water, t),
    }
    lagoon(&mut scene, water, t, far, near);
    overlook(&mut scene, x, water, t, bank, glint, land);
    scene
}

impl Scene {
    fn stroke(&mut self, from: [i32; 2], to: [i32; 2], color: u32) {
        let [x, y] = from;
        let (w, h) = (to[0] - x, to[1] - y);
        let n = w.abs().max(h.abs()).max(1);
        for at in 0..=n {
            self.ink(x + w * at / n, y + h * at / n, color);
        }
    }

    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for dy in -h..=h {
            let whole = h * h;
            let r = (((whole - dy * dy) * w * w) as f32 / whole as f32)
                .sqrt()
                .round() as i32;
            self.bar(x - r, y + dy, 2 * r + 1, 1, color);
        }
    }

    fn ray(&mut self, x: i32, y: i32, r: i32, color: u32) {
        self.light(x, y, r, color, 0.64);
        self.bar(x - 1, y, 3, 1, 0xffffde);
        self.ink(x, y - 1, 0xffdaae);
    }

    fn below(&self, x: i32, y: i32) -> u32 {
        let i =
            ((y.clamp(0, self.height - 1) * self.width + x.clamp(0, self.width - 1)) * 4) as usize;
        u32::from_be_bytes([0, self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]])
    }
}

fn sky_light(s: &mut Scene, y: i32, [deep, day, haze]: [u32; 3], t: f32, land: Land) {
    let mid = y * 53 / 100;
    for row in 0..=y {
        let color = if row < mid {
            mix(deep, day, row as f32 / mid as f32)
        } else {
            mix(day, haze, (row - mid) as f32 / (y - mid - 18).max(1) as f32)
        };
        s.bar(0, row, s.width, 1, color);
    }
    if !matches!(land, Land::Waste | Land::Works) {
        for n in 0..s.width * 2 / 3 {
            let x = hash(n * 43 + 11) % s.width;
            let h = hash(n * 31 + 1) % (y * 2 / 3);
            let shine = 0.5 + 0.35 * (n as f32 + t * 1.1).sin();
            s.tint(x, h, 0xf5ffff, shine * (1. - h as f32 / y as f32));
            if n % 23 == 1 {
                for (dx, dy) in [(0, 1), (0, -1), (-1, 0), (1, 0)] {
                    s.tint(x + dx, h + dy, 0xe0f3ff, shine * 0.42);
                }
            }
        }
    }
}

fn clouds(s: &mut Scene, y: i32, t: f32, sky: u32, edge: u32) {
    let span = s.width + 180;
    for i in 0..s.width / 19 + 5 {
        let left =
            (hash(77 * i + 41) % span + (t * (1. + (i % 4) as f32)).round() as i32) % span - 150;
        let h = hash(81 * i + 42) % (y * 2 / 3) + y / 9;
        let w = hash(11 * i + 5) % 75 + 23;
        for l in 0..4 {
            let at = left + hash(59 * i + 11 * l) % 28;
            for x in at..at + w - hash(l * 31) % 16 {
                s.tint(
                    x,
                    h + l,
                    if l == 3 { edge } else { sky },
                    if l == 1 { 0.4 } else { 0.25 },
                );
            }
        }
    }
}

fn mountain(s: &mut Scene, y: i32, peaks: &[(i32, i32)], stone: u32, snow: u32) {
    // Interpolate a sketched skyline. Break the sun-facing slopes into
    // shorter facets as the ice falls away from each summit.
    for pair in peaks.windows(2) {
        let [(a, p), (b, q)] = [pair[0], pair[1]];
        for x in a.max(0)..b.min(s.width) {
            let height = p + (q - p) * (x - a) / (b - a);
            let fissure = hash(x * 17 + y) % 4 + hash((x / 4) * 51 + y) % 5;
            let at = y - height - fissure;
            s.bar(x, at, 1, height + fissure, stone);
            if p > q || fissure < 4 {
                let v = ((height - 12) / 3 - fissure + hash(x + y) % 6).max(1);
                for j in 0..v {
                    if j < 3 || hash(j + x + y) % 9 > 3 {
                        s.ink(x, at + j, mix(snow, stone, j as f32 / v as f32 * 0.85));
                    }
                }
            }
        }
    }
}

fn lagoon(s: &mut Scene, y: i32, t: f32, deep: u32, near: u32) {
    let height = s.height - y;
    for j in 0..height {
        let phase = t * 2. + j as f32 * 1.1;
        let chop = (phase * 0.6).sin() * (1. + j as f32 / 20.);
        let back = y - 1 - j + hash(j * 37) % 3 - 2;
        let mut x = 0;
        while x < s.width {
            let h = hash(x + 311 * j);
            let w = 1 + h % 7;
            let skip = (h % 5 - 2) + chop.round() as i32;
            let tint = mix(deep, near, 0.17 + j as f32 / height as f32);
            let glint = s.below(x + skip, back);
            let alive = 0.70 + (phase + h as f32 % 12.).sin() * 0.16;
            let shade = mix(tint, glint, alive - 0.42 * j as f32 / height as f32);
            s.bar(x, y + j, w, 1, shade);
            x += w;
        }
    }
}

fn overlook(s: &mut Scene, x: i32, y: i32, t: f32, bank: u32, glint: u32, land: Land) {
    let h = s.height;
    let foot = h - (h - y) * 47 / 100;
    let p = x - 29;
    let face = mix(bank, glint, 0.27);
    let rim = mix(0xb9c9e6, glint, 0.29);
    for col in 0..s.width {
        let d = col - p;
        let drift = (d.abs() / 7).min(8);
        let step = hash(col / 4) % 3 + hash(col / 11) % 3;
        let side = if d < 0 {
            (d + 15) / 5
        } else {
            ((d - 12).max(0) * 2 / 3).min((h - foot) * 3 / 4)
        };
        let ground = match land {
            Land::City if d < 14 => foot,
            Land::Ice => foot + side + step * drift / 4 + (col / 27 % 3 - 1) * drift / 3,
            _ => foot + side + step * drift / 5,
        };
        let base = ground.min(h - 3);
        s.bar(col, base, 1, h - base, bank);
        s.bar(col, base, 1, 1 + step / 3, rim);
        s.bar(col, base + 2, 1, step + hash(col / 7) % 6, face);
        if col % 6 == 0 {
            let at = base + 5 + hash(col * 93) % 20;
            s.bar(col - 3, at, 4 + step, 1, face);
        }
    }
    match land {
        Land::Woods => {
            s.pine(3, foot, 68, bank, face);
            s.pine(16, foot + 3, 39, bank, face);
            s.pine(p + 69, h + 10, 29, bank, face);
        }
        Land::Works => {
            s.bar(4, foot - 41, 4, 43, bank);
            s.bar(1, foot - 38, 10, 3, bank);
            s.stroke([5, foot - 41], [-10, foot - 59], bank);
            s.stroke([5, foot - 20], [24, foot], bank);
            s.bar(10, foot - 26, 15, 7, bank);
            for i in [0, 5, 10] {
                s.stroke([12 + i, foot - 21], [15 + i, foot - 25], glint);
            }
        }
        Land::Waste => {
            s.stroke([0, foot - 26], [26, foot], bank);
            for i in 0..15 {
                s.bar(i, foot - 29 + i, 1, 18, bank);
            }
            s.bar(0, foot - 16, 16, 2, face);
            s.ray(4, foot - 27, 7, 0xf9512d);
        }
        Land::City => {
            for u in (-8..p - 15).step_by(12) {
                s.bar(u, foot - 13, 2, 13, bank);
                s.bar(u, foot - 13, 12, 2, bank);
                s.bar(u, foot - 13, 12, 1, face);
                s.bar(u, foot - 6, 12, 1, bank);
            }
            s.bar(0, foot, p + 12, 1, rim);
            s.bar(0, foot + 1, p + 12, 6, face);
            for u in (2..p).step_by(8) {
                s.bar(u, foot + 3, 4, 2, bank);
            }
        }
        Land::Ice => {
            for j in 0..8 {
                let left = (j * 31 + 17) % s.width;
                let top = y + 9 + hash(j + 9) % ((h - y - 18).max(1));
                let w = hash(j * 7) % 21 + 8;
                s.bar(left, top, w, 2, 0x346ab0);
                s.bar(left + 2, top - 1, w - 5, 1, 0x80e9fc);
                s.bar(left + w / 4, top - 2, w / 2, 1, 0x81b3eb);
            }
            for (u, r) in [(0, 18), (11, 11), (p + 48, 12)] {
                let base = if u <= 11 { foot - 3 } else { h - 4 };
                for k in 0..r {
                    s.bar(u + k / 5, base - r + k, k / 2 + 1, 2, bank);
                    s.ink(u + k / 5, base - r + k, rim);
                }
            }
        }
        Land::Institute => {
            let u = 15;
            for dx in [-9, 9] {
                s.stroke([u, foot - 17], [u + dx, foot], bank);
            }
            s.bar(u - 3, foot - 18, 5, 3, bank);
            for i in 0..12 {
                s.bar(u - 5 + i, foot - 18 - i / 2, 1, 5, bank);
                s.ink(u - 5 + i, foot - 18 - i / 2, face);
            }
            s.ink(u + 7, foot - 21, 0xc3b7ff);
        }
    }
    // A surveyor in a heavy coat. A line of light on the cheek, pack
    // and snow places the lantern between the viewer and the water.
    let a = foot - 11;
    s.bar(p - 3, foot - 5, 2, 6, bank);
    s.bar(p + 1, foot - 5, 2, 6, bank);
    s.bar(p - 4, a - 2, 8, 10, bank);
    s.bar(p - 3, a - 6, 6, 5, bank);
    s.bar(p - 2, a - 7, 4, 1, face);
    s.bar(p - 2, a - 5, 6, 2, 0x263552);
    s.bar(p + 2, a - 5, 2, 2, 0xffaa61);
    s.bar(p - 6, a, 3, 7, 0x192138);
    s.bar(p - 6, a - 1, 4, 1, face);
    s.bar(p + 3, a - 1, 1, 7, 0x894435);
    s.bar(p + 4, a + 1, 3, 2, bank);
    s.bar(p + 7, a + 2, 1, 4, bank);
    s.bar(p - 4, a - 2, 8, 2, 0xce3932);
    s.bar(p, a - 2, 4, 1, 0xff8247);
    for i in 0..12 {
        let wind = (i as f32 * 0.5 + t * 4.).sin() * (i as f32 / 7.);
        s.bar(
            p - 4 - i,
            a - 2 - (i / 4) + wind.round() as i32,
            1,
            2,
            0xb52932,
        );
    }
    s.light(p + 7, a + 6, 10, 0xff6929, 0.75);
    s.bar(p + 6, a + 5, 3, 4, 0xff9733);
    s.bar(p + 7, a + 5, 1, 3, 0xffffba);
    s.ink(p + 3, a + 7, 0xff9229);
    s.bar(p + 5, foot - 1, 6, 1, 0xffc06d);
    for i in 0..(s.width * h / 1250) {
        let size = if i % 11 == 2 { 2 } else { 1 };
        let u = (hash(i * 351) % s.width - (t * (size * 9) as f32) as i32).rem_euclid(s.width);
        let v = (hash(i * 337) % h + (t * (size * 13) as f32) as i32) % h;
        s.tint(u, v, 0xecfdff, 0.44);
        if size == 2 {
            s.tint(u + 1, v, 0xe5f2ff, 0.32);
        }
    }
}

fn foundry(s: &mut Scene, x: i32, y: i32, t: f32) {
    let iron = 0x291933;
    let rim = 0xde6943;
    let high = x + 38;
    let sun = y - 84;
    s.light(high, sun, 65, 0xff983a, 0.64);
    s.oval(high, sun, 25, 25, 0xffba57);
    s.oval(high, sun - 2, 24, 23, 0xffeb9c);
    clouds(s, y, t, 0x743446, 0xffcc79);
    for &(dx, dy, w) in &[
        (-138, 44, 3),
        (-20, 53, 4),
        (42, 49, 6),
        (90, 72, 5),
        (100, 63, 5),
    ] {
        let at = x + dx;
        s.bar(at, y - dy, w, dy, 0xb75142);
        s.bar(at - 1, y - dy, w + 2, 2, 0xdf6844);
    }
    for i in 0..s.width / 19 + 1 {
        let h = hash(i + 153) % 24 + 27;
        let at = 19 * i;
        s.bar(at, y - h, 20, h, 0x8e4249);
        s.bar(at + 3, y - h - 5, 10, 5, 0x8e4249);
        for col in 0..6 {
            s.bar(at + 3 * col, y - h + 5, 2, 5, 0xe67b42);
        }
    }
    // A long steam plume turns away from the hillside.
    for (dx, height) in [(-59, 93), (-38, 108), (18, 97)] {
        let at = x + dx;
        let base = y - height;
        for i in (0..20).rev() {
            let a = (t * 7. + i as f32 * 2.7) % 54.;
            let px = at + ((a / 11.).powi(2) * 3.1 + a / 4.).round() as i32;
            let py = base - (a * 0.85).round() as i32;
            let w = (a * 0.17) as i32 + 3;
            let color = mix(0x563145, 0xa54a4d, 0.52 + 0.35 * (a * 0.37).sin());
            for dy in -w..=w {
                let r = (((w * w - dy * dy) * 2) as f32).sqrt().round() as i32;
                for u in -r..=r {
                    s.tint(px + u, py + dy, color, 0.69 * (1. - a / 54.));
                }
            }
        }
        let edge = if dx > 0 { 0x914349 } else { 0x743441 };
        for j in 0..height {
            let width = 3 + j / 31;
            let stripe = j % 21;
            let dark = if stripe < 5 { edge } else { 0x422139 };
            s.bar(at - width, base + j, width * 2, 1, dark);
            s.ink(at + width - 1, base + j, rim);
            if stripe == 5 {
                s.bar(at - width - 2, base + j, 2 * width + 4, 2, iron);
            }
        }
        s.bar(at - 5, base - 1, 10, 3, iron);
        s.bar(at - 4, base - 1, 9, 1, 0xff6934);
        s.light(at, base - 3, 13, 0xff4b14, 0.7);
    }

    // The hoist, its counterweight and two falls of the cable.
    let hook = x + 39;
    let beam = y - 93;
    s.bar(x - 20, beam - 19, 4, 91, iron);
    s.bar(x - 54, beam, 108, 5, iron);
    s.stroke([x - 51, beam], [x - 19, beam - 19], iron);
    s.stroke([x + 47, beam], [x - 19, beam - 19], iron);
    s.stroke([x + 27, beam], [x - 19, beam - 16], iron);
    for i in 0..17 {
        s.bar(x - 51 + i * 6, beam + 1, 4, 2, 0xaf5649);
    }
    s.bar(x - 53, beam + 5, 11, 8, iron);
    let load = beam + 14 + ((t * 0.78).sin() * 7. + 7.) as i32;
    for offset in [-3, 2] {
        s.bar(hook + offset, beam + 5, 1, load - beam, iron);
    }
    s.bar(hook - 6, load, 12, 8, iron);
    s.bar(hook - 5, load + 6, 10, 1, 0xffbe55);
    s.ray(x - 19, beam - 19, 8, 0xff5135);

    let ground = y - 17;
    for i in 0..s.width / 31 + 1 {
        let h = hash(i * 41 + 60) % 17 + 12;
        let at = 31 * i;
        s.bar(at, ground - h, 31, h, 0x482039);
        s.stroke([at, ground - h], [at + 27, ground - h - 7], 0x77354a);
        for a in 0..6 {
            s.bar(at + 2 + a * 5, ground - h + 3, 3, 6, 0xb03d36);
            if hash(a + i) % 5 < 3 {
                s.bar(at + 2 + a * 5, ground - h + 4, 3, 3, 0xff9d39);
            }
        }
    }
    // Pouring house. Wide battens interrupted by a white-hot mouth.
    let roof = ground - 52;
    s.bar(x - 27, roof, 53, 52, iron);
    for i in 0..6 {
        s.bar(x - 24 + i * 8, roof + 4, 6, 16, 0x933239);
        s.bar(x - 24 + i * 8, roof + 5, 5, 12, 0xff7131);
        s.bar(x - 24 + i * 8, roof + 7, 4, 8, 0xffd553);
        s.bar(x - 25 + i * 8, roof + 12, 7, 1, 0x78223c);
    }
    for v in [0, 20] {
        s.bar(x - 31, roof + v, 61, 3, iron);
        s.bar(x - 29, roof + v - 1, 60, 1, 0xf68445);
        for i in 0..10 {
            s.bar(x - 29 + i * 6, roof + v - 5, 1, 5, iron);
        }
        s.bar(x - 29, roof + v - 5, 55, 1, iron);
    }
    s.bar(x - 16, ground - 27, 32, 28, 0x8b2937);
    s.bar(x - 14, ground - 26, 28, 27, 0xfb3b1a);
    s.bar(x - 11, ground - 22, 22, 23, 0xff8c21);
    s.bar(x - 9, ground - 13, 18, 14, 0xffed74);
    s.bar(0, ground, s.width, 17, 0x21162f);
    s.bar(0, ground, s.width, 1, rim);
    for i in 0..s.width / 10 + 1 {
        s.bar(i * 10, ground + 3, 2, 9, 0x5b2641);
    }
    for j in 0..12 {
        let u = x + 6 + j;
        s.bar(u - 8, ground + j, 14, 1, 0xfc3622);
        s.bar(u - 4, ground + j, 8, 1, 0xffad33);
        s.bar(u - 2, ground + j, 4, 1, 0xfffa99);
    }
    s.light(x, ground - 4, 41, 0xff4711, 0.47 + 0.10 * (t * 7.).sin());
    for i in 1..36 {
        let a = (t * 19. + (i * 51) as f32) % 39.;
        let u = x + (hash(i) % 24 - 12) + (a * 0.35 + (a * 0.17 + i as f32).cos() * 3.) as i32;
        let v = ground + 2 - a as i32;
        s.ink(u, v, if i % 3 == 0 { 0xffeca3 } else { 0xff9a32 });
    }
    for offset in [-64, 59] {
        s.ray(x + offset, ground, 9, 0xff892c);
    }
}
fn pine_lake(s: &mut Scene, x: i32, y: i32, t: f32) {
    let moon = x - 32;
    let sky = y - 107;
    s.light(moon, sky, 56, 0x90d3fe, 0.68);
    s.oval(moon, sky, 18, 18, 0xedfff4);
    s.oval(moon - 7, sky + 4, 3, 2, 0xd7f9ed);
    s.oval(moon - 4, sky + 8, 2, 2, 0xd7f9ed);
    s.oval(moon + 8, sky - 6, 5, 3, 0xd7f9ed);
    clouds(s, y, t, 0x396da4, 0x99f3e5);
    mountain(
        s,
        y,
        &[
            (-300, 48),
            (x - 91, 74),
            (x - 67, 53),
            (x - 50, 74),
            (x - 30, 66),
            (x + 5, 95),
            (x + 18, 82),
            (x + 30, 94),
            (x + 40, 114),
            (x + 49, 108),
            (x + 86, 76),
            (x + 127, 104),
            (x + 190, 71),
            (s.width + 250, 95),
        ],
        0x37719b,
        0x93f1ea,
    );
    mountain(
        s,
        y,
        &[
            (-250, 40),
            (x - 70, 73),
            (x - 38, 50),
            (x - 25, 58),
            (x - 10, 46),
            (x + 3, 64),
            (x + 29, 44),
            (x + 66, 73),
            (x + 89, 69),
            (x + 110, 87),
            (x + 140, 51),
            (s.width + 300, 66),
        ],
        0x1e416d,
        0x5092b6,
    );
    for col in (0..s.width + 20).step_by(4) {
        let size = hash(col + 240) % 20 + 25;
        s.pine(
            col,
            y + 5,
            size + ((col - x) / 3).abs().min(22),
            0x112f53,
            0x275785,
        );
    }
    let roof = 0x9cbbe2;
    let wall = 0x1e2039;
    for (offset, size) in [
        (-83, 79),
        (-68, 57),
        (-58, 61),
        (-49, 38),
        (46, 57),
        (60, 86),
        (87, 47),
        (95, 73),
        (123, 74),
    ] {
        let u = x + offset;
        s.pine(u, y + 4, size, 0x0b1c36, 0x446997);
        s.bar(u - 1, y - 17, 2, 19, 0x0b1c36);
    }
    // A timber mill on piles. Cut snow around the warm stack.
    let a = x - 17;
    let deck = y - 11;
    for i in (0..16).rev() {
        let life = (t * 8. + i as f32 * 2.) % 32.;
        let u = a - 6 - (life * 1.35) as i32;
        let v = deck - 43 - (life * 0.65) as i32;
        let r = life as i32 / 4 + 1;
        s.light(u, v, r + 2, 0x87b2dc, (1. - life / 32.) * 0.57);
    }
    s.bar(a - 13, deck - 43, 6, 26, wall);
    s.bar(a - 14, deck - 45, 8, 2, 0x42608a);
    s.bar(a - 21, deck - 23, 42, 23, wall);
    for offset in [-21, -13, -2, 9, 15] {
        s.bar(a + offset, deck, 3, 13, wall);
    }
    for i in 0..21 {
        let w = 24 - i;
        s.bar(a - w, deck - 22 - i, 2 * w, 1, wall);
        s.bar(a - w - 1, deck - 23 - i, 5, 1, roof);
        s.bar(a + w - 3, deck - 23 - i, 7, 1, 0x637fae);
    }
    s.bar(a - 24, deck - 22, 53, 2, 0x526998);
    s.bar(a - 26, deck, 54, 3, 0x0e1831);
    s.bar(a - 25, deck, 54, 1, 0xc17b53);
    for (offset, wide, high) in [(-16, 9, 10), (-1, 4, 11), (-3, 6, 6), (8, 7, 9)] {
        let top = if high == 6 { deck - 33 } else { deck - 16 };
        s.light(a + offset + 3, top + 3, 15, 0xf56326, 0.49);
        s.bar(a + offset, top, wide, high, 0xf7903f);
        s.bar(a + offset + 1, top + 1, wide - 2, high - 3, 0xffe994);
        s.bar(a + offset + wide / 2, top, 1, high, wall);
        s.bar(a + offset, top + 4, wide, 1, wall);
    }
    for offset in [-22, -10, 2, 11] {
        let height = 3 + hash(offset) % 4;
        s.bar(a + offset, deck - 20, 1, height, roof);
    }
    // The wet faces of the paddles catch the light twice per turn.
    let hub = a + 33;
    let h = y - 14;
    s.light(hub, h, 26, 0xffaa50, 0.34);
    for (r, c) in [(16, 0x0e172c), (15, 0x976158), (14, 0x3e3348)] {
        for j in 0..160 {
            let turn = j as f32 * std::f32::consts::TAU / 160.;
            s.ink(
                hub + (turn.cos() * r as f32).round() as i32,
                h + (turn.sin() * r as f32).round() as i32,
                c,
            );
        }
    }
    for i in 0..12 {
        let turn = t * 0.48 + i as f32 * std::f32::consts::TAU / 12.;
        let u = hub + (turn.cos() * 16.).round() as i32;
        let v = h + (turn.sin() * 16.).round() as i32;
        s.stroke([hub, h], [u, v], wall);
        s.bar(u - 1, v - 1, 3, 3, wall);
        s.bar(
            u - 1,
            v - 2,
            2,
            1,
            if u < hub { 0xffb467 } else { 0xb3cce4 },
        );
    }
    s.oval(hub, h, 4, 4, wall);
    s.oval(hub, h, 2, 2, 0xab6252);
    s.bar(hub - 5, y - 3, 11, 3, wall);
    for j in 0..28 {
        let at = (t * 2. + j as f32 * 0.31).fract();
        let k = hub - 13 + hash(j * 24) % 26;
        s.ink(k, y - 1 - (at * (1. - at) * 17.) as i32, 0xc4e4ff);
    }
    for col in [x - 54, x + 47] {
        s.bar(col, y - 8, 1, 8, wall);
        s.bar(col - 2, y - 2, 5, 2, wall);
        s.ray(col, y - 8, 11, 0xfea435);
    }
}
fn airfield(s: &mut Scene, x: i32, y: i32, t: f32) {
    let frame = 0x38223b;
    let sun = x + 19;
    s.light(sun, y - 76, 79, 0xff922c, 0.82);
    s.oval(sun, y - 76, 40, 40, 0xffc054);
    s.oval(sun, y - 76, 38, 38, 0xffffba);
    clouds(s, y, t * 1.7, 0xa44c54, 0xffc372);
    mountain(
        s,
        y,
        &[
            (-100, 46),
            (x - 85, 41),
            (x - 70, 55),
            (x - 45, 24),
            (x - 9, 34),
            (x + 30, 20),
            (x + 40, 30),
            (x + 58, 30),
            (x + 65, 43),
            (x + 92, 43),
            (x + 112, 55),
            (s.width + 250, 37),
        ],
        0xa95a56,
        0xf08a59,
    );
    for col in 0..s.width {
        let drift = (col as f32 * 0.042).cos() * 6. + (col as f32 * 0.095).sin() * 3.;
        let height = drift as i32 + 17 + hash(col / 8) % 4;
        s.bar(col, y - height, 1, height, 0x713b4c);
    }
    for (dx, size) in [(-75, 61), (-35, 35), (46, 34), (68, 47), (120, 60)] {
        let cx = x + dx;
        let h = y - size;
        for side in [-1, 1] {
            s.stroke([cx, h], [cx + side * size / 10, y], frame);
        }
        let blade = 0.85 * t + dx as f32;
        for n in 0..6 {
            let angle = blade + std::f32::consts::TAU * n as f32 / 6.;
            let reach = size / 3;
            let u = cx + (angle.cos() * reach as f32).round() as i32;
            let v = h + (angle.sin() * reach as f32).round() as i32;
            s.stroke([cx, h], [u, v], frame);
            s.stroke([cx + (u - cx) / 3, h + (v - h) / 3], [u + 2, v], frame);
        }
        s.ray(cx, h, 7, 0xff9239);
    }
    let mast = x - 52;
    s.bar(mast - 4, y - 56, 2, 56, frame);
    s.bar(mast + 4, y - 56, 2, 56, frame);
    for r in 0..6 {
        let v = y - 7 - 8 * r;
        s.stroke([mast - 4, v], [mast + 4, v - 8], frame);
        s.stroke([mast + 4, v], [mast - 4, v - 8], frame);
        s.bar(mast - 5, v, 12, 1, frame);
    }
    s.bar(mast - 8, y - 57, 17, 5, frame);
    s.bar(mast - 3, y - 59, 6, 2, 0xffdfa0);
    // Air mail. Four suspension wires, a band of lit windows in the car,
    // a steering fin and a striped, stitched envelope tug at the mast.
    let u = x + 2 + ((t * 0.42).sin() * 3.).round() as i32;
    let v = y - 92 + ((t * 0.73).sin() * 3.).round() as i32;
    s.stroke([mast, y - 57], [u - 38, v + 7], frame);
    for offset in [-1, 1] {
        for j in 0..24 {
            let a = u - 57 + j;
            let r = if j < 5 {
                8 + j * 2
            } else {
                (21 - j / 2).max(5)
            };
            s.bar(a, v + if offset == 1 { 1 } else { -r }, 1, r, frame);
            s.ink(a, v + offset * (r - 1), 0xff9642);
            if j < 9 {
                s.bar(a, v - 3, 1, 6, 0xc44a38);
            }
        }
    }
    for dx in [-31, -14, 12, 29] {
        s.stroke([u + dx, v + 8], [u + dx * 2 / 3, v + 27], frame);
    }
    for dx in -48..=47 {
        let round = (1. - (dx as f32 / 48.).powi(2)).max(0.).sqrt();
        let r = (round * 19.).round() as i32;
        let seam = (dx + 48) % 16;
        let base = if matches!(seam, 0 | 1) {
            0x75404a
        } else {
            0xb95836
        };
        let stripe = if (20..=25).contains(&dx) || (-32..=-27).contains(&dx) {
            0xf6c676
        } else {
            base
        };
        s.bar(u + dx, v - r, 1, 2 * r + 1, frame);
        if r < 2 {
            continue;
        }
        s.bar(u + dx, v - r + 1, 1, r + r / 2, stripe);
        s.bar(
            u + dx,
            v - r + 1,
            1,
            (r / 3).max(1),
            mix(stripe, 0xffc359, 0.6),
        );
        s.ink(u + dx, v - r, 0xffdd94);
        s.bar(
            u + dx,
            v - r / 3,
            1,
            (r / 3).max(1),
            mix(stripe, 0x602942, 0.45),
        );
        s.bar(u + dx, v, 1, r / 3, mix(stripe, 0x46253a, 0.67));
        s.bar(u + dx, v + r / 3, 1, r / 4, mix(stripe, 0x46253a, 0.85));
        s.ink(u + dx, v - r / 3, 0x8e3639);
        if seam == 0 {
            s.bar(u + dx, v - r + 3, 1, 2 * r - 5, 0x59233a);
        }
    }
    s.stroke([u - 47, v], [u + 47, v], 0xe5954f);
    s.bar(u - 22, v + 24, 46, 6, frame);
    s.bar(u - 17, v + 29, 37, 3, frame);
    s.bar(u - 11, v + 21, 13, 4, 0x66253e);
    for i in -5..=5 {
        s.bar(u + i * 4, v + 25, 3, 3, 0xffd871);
        s.ink(u + i * 4 + 1, v + 26, 0xfffbab);
    }
    s.light(u + 2, v + 27, 15, 0xf45c21, 0.29);
    s.ray(u + 47, v, 11, 0xfd8724);
    s.ray(u - 55, v - 14, 6, 0xff5333);
    for dx in [-19, 18] {
        s.bar(u + dx - 2, v + 31, 5, 3, frame);
        let turn = (t * 12.).cos();
        let z = (turn * 4.).round() as i32;
        s.stroke([u + dx - 3, v + 33 - z], [u + dx - 3, v + 33 + z], frame);
    }
    for i in 0..s.width / 41 + 1 {
        s.bar(i * 41, y - 5, 23, 5, frame);
        s.bar(i * 41 + 5, y - 8, 14, 4, frame);
        s.ink(i * 41 + 16, y - 7, 0xffb98a);
    }
    s.bar(0, y - 3, s.width, 3, frame);
    for line in 0..10 {
        let drift = (line * 29 + (t * 14.) as i32) % (s.width + 20);
        for col in 0..20 {
            s.tint(drift - col, y - 4 - hash(line) % 12, 0xffc878, 0.27);
        }
    }
}
fn boulevard(s: &mut Scene, x: i32, y: i32, t: f32) {
    let violet = 0x291946;
    let purple = 0x180f31;
    let inky = 0x0b102c;
    let neon = 0xffa52e;
    let bulb = 0xffd9a0;
    let ice = 0x6cdcfa;
    let hero = x + 14;
    clouds(s, y, t * 0.37, 0x2c2850, 0xb0704a);
    // Two skylines in the haze. A handful of rooms are still heated.
    for pass in 0..2 {
        let w = 12 + 8 * pass;
        for i in 0..s.width / w + 1 {
            let seed = hash(i + 43 * pass);
            let u = i * w;
            let h = seed % 51 + 28;
            let tint = if pass == 0 { 0x45345c } else { 0x33284e };
            s.bar(u, y - h, w - 1, h, tint);
            s.bar(u + 4, y - h - 5, 6, 6, tint);
            s.bar(u + 6, y - h - 11, 1, 7, tint);
            s.ink(u + 6, y - h - 11, 0xffb04a);
            for row in 0..h / 4 {
                for col in 0..w / 4 {
                    let lamp = hash(81 * i + row * 71 + 7 * col) % 11;
                    if lamp > 7 {
                        s.bar(
                            u + 4 * col + 1,
                            y - h + row * 4 + 2,
                            2,
                            2,
                            if lamp == 8 { 0xe0a050 } else { 0x80603f },
                        );
                    }
                }
            }
        }
    }
    // Projectors cross above the boulevard.
    for (offset, phase) in [(-31, 0.), (43, 2.4)] {
        let at = x + offset;
        let base = y - 57;
        let drift = (t * 0.46 + phase).sin() * 0.76;
        for j in 1..=base {
            let beam = at + (j as f32 * drift) as i32;
            let width = j / 12 + 1;
            for k in -width..=width {
                let edge = if k.abs() == width { 0.52 } else { 1. };
                s.tint(
                    beam + k,
                    base - j,
                    0xfff0cf,
                    (1. - j as f32 / base as f32) * 0.46 * edge,
                );
            }
        }
    }
    for (offset, width, height) in [(-68, 21, 75), (54, 26, 93), (-23, 17, 92), (97, 23, 68)] {
        let u = x + offset;
        s.bar(u - width / 2, y - height, width, height, violet);
        s.bar(u - width / 2 + 2, y - height - 6, width - 4, 9, violet);
        s.bar(u - 3, y - height - 11, 6, 7, violet);
        s.bar(u, y - height - 19, 1, 12, violet);
        for i in 0..height / 6 {
            for j in 0..(width / 4 - 1) {
                let on = hash(offset * 11 + 23 * i + 59 * j) % 5;
                let lit = match on {
                    0 => 0xf0ac4a,
                    1 => 0x7a5230,
                    2 => 0x4863a5,
                    _ => 0x40255d,
                };
                s.bar(u - width / 2 + j * 4 + 3, y - height + 6 * i + 1, 2, 4, lit);
            }
        }
        let sign = if offset > 0 { ice } else { neon };
        s.bar(u + width / 2 - 3, y - height - 3, 1, height / 2, sign);
        s.bar(u - 5, y - height - 4, 9, 1, sign);
        s.ray(u, y - height - 19, 6, sign);
    }
    // An enamel tower with three setbacks. A second colour runs up
    // through the middle as the amber light runs down the outside.
    let crown = y - 120;
    s.bar(hero, crown - 22, 1, 31, 0xa5a0bc);
    s.ray(hero, crown - 21, 10, neon);
    for (rise, w) in [(0, 9), (8, 17), (19, 29), (44, 41)] {
        let v = crown + rise;
        let left = hero - w / 2;
        s.bar(left, v, w, y - v, purple);
        s.bar(left + 1, v + 2, w - 2, 2, neon);
        s.bar(left + 2, v + 2, w - 4, 1, 0xffd7b1);
        for j in 0..w / 5 {
            let red = if j % 3 == 1 { 0xffa52e } else { 0x8a4a0e };
            s.bar(left + 2 + 5 * j, v + 5, 2, 32, red);
        }
        for u in [left + 1, left + w - 2] {
            s.bar(u, v + 1, 1, 23, bulb);
            s.light(u, v, 10, neon, 0.68);
        }
    }
    for u in [hero - 2, hero + 1] {
        s.bar(u, crown, 2, 80, 0x4a3f70);
        s.bar(u, crown, 1, 77, 0x9be5ff);
    }
    for i in 0..6 {
        s.bar(hero - 17, crown + 49 + i * 5, 35, 2, purple);
    }
    // The cinema and the letters on its vertical neon sign.
    let front = x - 36;
    s.bar(front - 46, y - 36, 91, 36, purple);
    s.bar(front - 36, y - 43, 70, 10, 0x422156);
    for i in 0..5 {
        s.bar(
            front - 40 + i,
            y - 35 - 2 * i,
            80 - 2 * i,
            1,
            if i % 2 == 0 { neon } else { 0xffd9a0 },
        );
    }
    let bottom = y - 29;
    s.bar(front - 10, bottom - 39, 21, 41, purple);
    s.bar(front - 8, bottom - 39, 17, 40, 0xffa52e);
    s.bar(front - 7, bottom - 38, 15, 37, 0x2a1a3a);
    s.light(front, bottom - 21, 28, neon, 0.43);
    for (row, bits) in [4, 4, 4, 4, 7, 0, 5, 5, 5, 5, 7, 0, 5, 5, 2, 5, 5]
        .into_iter()
        .enumerate()
    {
        for i in 0..3 {
            if bits & (4 >> i) != 0 {
                s.bar(
                    front - 3 + 2 * i,
                    bottom - 36 + 2 * row as i32,
                    2,
                    2,
                    0xffffae,
                );
            }
        }
    }
    for i in [-2, -1, 1, 2] {
        let u = front + i * 14;
        s.bar(u - 4, y - 30, 10, 13, 0x843169);
        s.bar(u - 3, y - 29, 3, 11, 0xff996f);
        s.bar(u + 1, y - 29, 3, 11, 0xffce84);
    }
    for i in 0..s.width / 18 + 1 {
        s.bar(i * 18, y - 7, 4, 7, inky);
    }
    // A passing tram makes a second band of light on the canal.
    let engine = ((t * 18.) as i32 + x + 54).rem_euclid(s.width + 170) - 27;
    for i in 0..4 {
        let u = engine - i * 25;
        s.bar(u - 23, y - 17, 24, 8, inky);
        s.bar(u - 22, y - 18, 22, 1, ice);
        s.bar(u - 23, y - 12, 24, 1, 0x4ca3b8);
        for j in 0..5 {
            s.bar(u - 21 + j * 4, y - 16, 3, 3, 0xffb869);
        }
    }
    s.ray(engine, y - 12, 11, 0x59d9ff);
    s.bar(0, y - 9, s.width, 6, inky);
    s.bar(0, y - 9, s.width, 1, 0x5ca7dc);
    for u in (0..s.width).step_by(35) {
        s.ray(u, y - 5, 6, neon);
    }
}
fn shelf(s: &mut Scene, x: i32, y: i32, t: f32) {
    let high = 0xd4f8ff;
    let snow = 0x9fe0ff;
    // Two curtains at different depths and speeds. The thin green lower
    // edges cast a cold light through the transparent faces of the ice.
    for band in [0, 1] {
        let col = if band == 0 { 0x8e78ff } else { 0x33ffcb };
        for u in 0..s.width {
            let a = (u - x) as f32 / 26. + t * 0.22 + band as f32 * 2.7;
            let contour = (a * 1.52).cos() * 9.
                + (a * 0.7).sin() * 19.
                + (a * 3.1 + t * 0.23).sin() * 4.
                + (a * 5.7).sin() * 1.7;
            let rib = (0.5 + (a * 11. + t * 0.1).cos() * 0.5).powi(3);
            let edge = y * 47 / 100 - band * 21 + contour.round() as i32;
            let h = 40 + (rib * 17.) as i32;
            for k in -7..h {
                let fade = (1. - k.abs() as f32 / if k < 0 { 7. } else { h as f32 }).max(0.);
                let alpha =
                    0.46 + rib * 0.16 + (a * 3.1).cos() * 0.17 + (hash(u) % 8) as f32 * 0.013;
                s.tint(u, edge - k, col, fade * fade * alpha);
            }
            s.tint(u, edge, col, 0.66);
        }
    }
    mountain(
        s,
        y,
        &[
            (-200, 45),
            (x - 93, 64),
            (x - 82, 72),
            (x - 39, 45),
            (x - 20, 61),
            (x - 4, 38),
            (x + 34, 62),
            (x + 41, 49),
            (x + 82, 82),
            (x + 118, 38),
            (s.width + 250, 43),
        ],
        0x30558a,
        0x71b9e8,
    );
    let midnight = 0x0d214d;
    // Upright shards with a steep sunward edge. Each facet cools towards
    // its foot and shows a little of the aurora through its top.
    for (offset, width, height) in [
        (-70, 24, 71),
        (-42, 14, 39),
        (3, 21, 76),
        (22, 18, 98),
        (47, 24, 67),
        (74, 14, 87),
        (110, 15, 37),
    ] {
        let at = x + offset;
        for i in 0..width * 2 {
            let w: i32 = i - width;
            let h = height - w.abs() * height / (width * 2) - if w < 0 { -w / 2 } else { 0 }
                + hash(i / 3 + offset * 7) % 5;
            let edge = if w < 0 { 0x52daed } else { 0x3371b7 };
            let deep = if w < 0 { 0x204c99 } else { 0x1f2e65 };
            let u = at + w;
            let split = hash(i + offset * 2) % 7;
            for j in 0..h {
                let shade = mix(edge, deep, j as f32 * 1.2 / h as f32);
                let top = if j < split + 2 {
                    high
                } else if w % 8 == 0 {
                    mix(shade, 0xacebff, 0.29)
                } else {
                    shade
                };
                let tilt = (h - j) * offset.signum() / 7;
                s.ink(u + tilt, y - h + j, top);
            }
        }
        s.light(
            at + offset.signum() * height / 7,
            y - height + 6,
            21,
            0x83edff,
            0.49,
        );
    }
    let h = y - 14;
    s.bar(0, h, s.width, 14, 0x173961);
    for col in 0..s.width {
        let base = h + hash(col / 9) % 4 + hash(col / 2 + 3) % 3;
        s.bar(col, base, 1, 7, 0x4784ad);
        s.bar(col, base + 1, 1, 2, snow);
        s.ink(col, y - 1, 0x6ab4e4);
    }
    // A cold camp underneath a great rib cage. Each side leans out from
    // a line of vertebrae. The teeth of the jaw run out into the snow.
    let skull = x - 48;
    for i in (0..10).rev() {
        let u = x - 28 + i * 8;
        let size = 37 - (i - 4) * (i - 4) / 2;
        for k in 0..size {
            let at = u + (k * k * 11) / (size * size) - k / 7;
            s.bar(at - 1, h - size + k, 4, 1, 0x275285);
            s.ink(at + 2, h - size + k, 0x87b7df);
        }
    }
    for i in 0..18 {
        let u = x - 41 + 5 * i;
        let top = h - 33 + (i - 8) * (i - 8) / 4;
        s.bar(u - 3, top, 6, 6, 0x4871a6);
        s.bar(u - 2, top - 4, 4, 8, snow);
        s.bar(u - 2, top - 4, 4, 2, high);
        s.ink(u, top - 5, high);
    }
    s.oval(skull, h - 13, 12, 10, 0x6097bd);
    s.oval(skull - 2, h - 15, 11, 8, snow);
    s.oval(skull + 2, h - 15, 4, 3, midnight);
    s.oval(skull - 5, h - 14, 3, 2, 0x4b84b5);
    s.stroke([skull - 11, h - 15], [skull - 6, h - 21], high);
    s.ink(skull + 3, h - 19, high);
    s.stroke([skull + 8, h - 12], [skull + 12, h - 6], snow);
    for i in 0..21 {
        let u = skull - 11 - i;
        let at = h - 15 + i * 2 / 3;
        s.bar(u, at, 1, 7 - i / 5, 0x6097bd);
        s.bar(u, at, 1, 3, snow);
        s.ink(u, at - 1, high);
        s.bar(u, h - 2, 1, 2, snow);
    }
    for i in 0..10 {
        let at = x - 28 + i * 8;
        let size = 36 - (i - 4) * (i - 4) / 2;
        for j in 0..size + 4 {
            let u = at - (j * j * 9) / (size * size) + j / 8;
            s.bar(u - 2, h - size + j, 4, 1, 0x5883ac);
            s.bar(u - 2, h - size + j, 2, 1, snow);
            s.ink(u - 2, h - size + j, high);
        }
    }
    let tent = x + 3;
    for j in 0..13 {
        s.bar(tent - j, h - 9 + j, 2 * j + 1, 1, midnight);
        s.bar(tent - j + 1, h - 9 + j, j, 1, 0xbb5935);
        s.ink(tent - j, h - 9 + j, high);
    }
    s.ray(tent - 3, h, 15, 0xff682a);
    s.ray(tent + 11, h + 2, 9, 0xffac41);
    s.bar(x + 47, h - 36, 1, 38, midnight);
    for i in 0..13 {
        let drift = (t * 4. + i as f32 * 0.66).sin() * 0.13 * i as f32;
        s.bar(
            x + 48 + i,
            h - 36 + drift.round() as i32,
            1,
            6 - i / 3,
            0xfd6036,
        );
    }
}
fn array(s: &mut Scene, x: i32, y: i32, t: f32) {
    let dusk = 0x451e58;
    let purple = 0x2a1549;
    let midnight = 0x130f32;
    let bright = 0xedbfff;
    let sun = x + 41;
    let high = y * 29 / 100;
    s.light(sun, high, 66, 0xdc63af, 0.44);
    // The thin orbits pass behind the planet on their far side.
    for sign in [-1, 1] {
        if sign > 0 {
            let size = 24;
            for dy in -size..=size {
                let r = (((size * size - dy * dy) as f32).sqrt()).round() as i32;
                let drift = hash((dy + 27) / 2) % 8;
                let day = mix(0xffe093, 0x923693, ((dy + 25) + drift) as f32 / 51.);
                for dx in -r..=r {
                    let shade = ((dx + dy / 2 + 5) as f32 / (r + 4) as f32).clamp(0., 1.);
                    let col = mix(day, 0x431d68, shade * 0.84);
                    s.ink(sun + dx, high + dy, if dx == -r { 0xffedb5 } else { col });
                }
            }
        }
        for u in -48..=48 {
            for w in [40, 41, 43, 44, 45, 46, 48] {
                if u * u > w * w {
                    continue;
                }
                let h = (((w * w - u * u) as f32).sqrt() * 0.16).round() as i32;
                let base = high - u / 3 + sign * h;
                let ring = if sign < 0 {
                    0xee85cd
                } else if w % 3 == 0 {
                    0xffebc3
                } else {
                    0xffb3bc
                };
                s.ink(sun + u, base, ring);
            }
        }
    }
    let moon_x = sun - 59;
    s.oval(moon_x, high - 7, 6, 6, 0xffd291);
    s.oval(moon_x + 2, high - 8, 5, 5, 0xa25498);
    clouds(s, y, t * 0.65, 0x40235e, 0xffc7cf);
    mountain(
        s,
        y,
        &[
            (-100, 46),
            (x - 65, 52),
            (x - 48, 31),
            (x - 11, 60),
            (x + 18, 24),
            (x + 50, 43),
            (x + 59, 34),
            (x + 85, 53),
            (s.width + 250, 39),
        ],
        0x613076,
        0xdb91ce,
    );
    let at = y - 18;
    s.bar(0, at, s.width, 18, midnight);
    for i in 0..s.width / 12 + 1 {
        let col = i * 12;
        s.bar(col, y - 25, 10, 7, purple);
        s.bar(col + 2, y - 20, 6, 3, bright);
        s.ink(col + 3, y - 15, 0x68e4ed);
        s.bar(col + 1, y - 14, 10, 10, dusk);
        s.bar(col + 2, y - 13, 8, 7, purple);
        if i % 4 == 0 {
            s.ray(col + 3, y - 12, 7, 0xf276ed);
        }
    }
    for (dx, r, phase) in [
        (114, 22, 3.),
        (-76, 17, 0.),
        (39, 20, 1.),
        (76, 14, 2.),
        (-21, 45, 0.),
    ] {
        let u = x + dx;
        let v = at - r + 3;
        let tilt = 0.41 + 0.12 * (t * 0.7 + phase).sin();
        for side in [-1, 1] {
            let foot = u + side * r / 3;
            s.stroke([u, v], [foot, at], midnight);
            s.stroke([u + 1, v], [foot + 1, at], midnight);
            s.stroke([u - side * r / 9, v + r / 3], [foot, at], purple);
            s.stroke([u, v], [u + side * r / 3, v - r / 3], purple);
            s.stroke([u, v], [u + side * r * 3 / 4, v - r / 2], purple);
        }
        for j in 0..4 {
            let w = r * (j + 1) / 12;
            s.bar(u - w, v + w * 3 - 3, 2 * w, 1, midnight);
        }
        s.bar(u - 3, v - 8, 6, 20, midnight);
        s.bar(u - r / 2, at - 2, r, 3, midnight);
        let head = [u + (tilt * r as f32 * 1.65) as i32, v - r * 5 / 4];
        for i in -r..=r {
            let dx = i as f32 / r as f32;
            let depth = dx * dx * r as f32 * 0.48;
            let px = u + i - (depth * tilt * 0.3) as i32;
            let row = v - (depth + tilt * i as f32) as i32 - 5;
            let h = (r / 7 - (i.abs() / 9)).max(1);
            s.bar(px, row, 2, h + 2, midnight);
            s.ink(px, row, bright);
            s.ink(px, row + 1, 0x9652b2);
            if i.abs() == r || i.abs() == r / 2 {
                s.stroke([px, row], head, purple);
            }
            if i % 6 == 0 {
                s.stroke([u, v + r / 6], [px, row + 2], midnight);
            }
        }
        s.bar(head[0] - 2, head[1] - 1, 5, 4, midnight);
        s.ray(head[0], head[1] - 1, 9, 0x72e8ff);
        s.ray(u, v + 5, 9, 0xff5483);
    }
    for dx in [-55, 65] {
        let col = x + dx;
        s.bar(col, at - 17, 1, 19, midnight);
        s.ray(col, at - 16, 9, 0xc582ff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_timetable_has_its_own_moving_skyline() {
        for size in [
            IVec2::new(280, 180),
            IVec2::new(427, 240),
            IVec2::new(960, 500),
        ] {
            let mut shown = vec![];
            for land in Land::ALL {
                let still = itinerary(size, land, 0.);
                let later = itinerary(size, land, 5.);
                assert_eq!(still.pixels.len(), size.element_product() as usize * 4);
                assert!(
                    still
                        .pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .all(|pixel| pixel[3] == 255)
                );
                assert!(still.pixels != later.pixels, "{land:?} never moves");
                assert!(
                    !shown.contains(&still.pixels),
                    "{land:?} repeats another route"
                );
                shown.push(still.pixels);
            }
        }
    }
}
