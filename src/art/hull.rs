//! The train as it looks from outside. x = 69 is the side facing the viewer.

mod coach;
pub(super) mod raiders;

pub(super) use coach::pilot;

use super::{
    RAIL_HEIGHT, TO_RAIL,
    models::{CAR, FLOOR, PUSHED, SILL},
    palette::*,
    raster::{Cut, DIGITS, Material, Model, Texture, cut, plain, textured},
};
use crate::train::CARS;

const NEAR: f32 = 69.0;
const FAR: f32 = -5.0;
const ROOF: f32 = 80.0;

const ARMOUR: Material = textured(HULL, Texture::Plates(36.0, 17.0))
    .grimy(0.8)
    .rusty(0.42)
    .snowed(0.5);
const FRAME: Material = plain(IRON).grimy(0.7).rusty(0.4);
const UNDERSIDE: Material = plain(COAL).snowed(0.25);
const LOUVRES: Material = textured(IRON, Texture::Folds(3.0)).grimy(0.6).rusty(0.3);
const STRIPE: Material = textured(OCHRE, Texture::Flaking(HULL)).grimy(0.9);
const HAZARD: Material = textured(OCHRE, Texture::Flaking(IRON)).grimy(0.7);
const ROOF_GEAR: Material = plain(IRON).grimy(0.7).rusty(0.35).snowed(0.6);
const COLD_LAMP: Material = textured(COLD_LIGHT, Texture::Glowing);

const NEAR_CHAMFER: Cut = cut([1.0, 0.0, 1.0], [NEAR, 0.0, 64.0]);
const FAR_CHAMFER: Cut = cut([-1.0, 0.0, 1.0], [FAR, 0.0, 64.0]);
const TUCK: Cut = cut([1.0, 0.0, -0.5], [NEAR, 0.0, 24.0]);

/// Where the near rail is.
const RAIL: f32 = 32.0 + TO_RAIL;

const WHEELS: f32 = 7.0;
/// Those are higher than the floor of the car, so whoever looks in gets lower ones.
const LOW_WHEELS: f32 = 4.4;

/// `rail` is the middle of its wheels, which is on the rail or a little behind other wheels.
fn bogie(model: Model, y: f32, rail: f32, radius: f32) -> Model {
    let axle = RAIL_HEIGHT + radius;
    let mut model = model.cuboid(
        [rail - 6.0, y - 20.0, axle - 2.0],
        [rail + 3.0, y + 20.0, axle + 3.0],
        FRAME,
    );
    for y in [y - 11.0, y + 11.0] {
        model = model
            .cylinder(
                [rail - 3.0, y, axle],
                0,
                radius,
                6.0,
                plain(IRON).snowed(0.4),
            )
            .cylinder([rail + 3.0, y, axle], 0, 2.5, 1.5, plain(RUST));
    }
    model
}

/// Painted digits, 3 by 5 blocks each, read from left to right by the viewer.
fn stencil(model: Model, digits: &[u8], y: f32, z: f32) -> Model {
    let paint = plain(LINEN).grimy(1.0);
    let size = 2.2;
    let mut model = model;
    for (place, digit) in digits.iter().enumerate() {
        for block in (0..15).filter(|block| DIGITS[*digit as usize] >> (14 - block) & 1 == 1) {
            let left = y - (place as f32 * 4.0 + (block % 3) as f32) * size;
            let top = z - (block / 3) as f32 * size;
            model = model.cuboid(
                [NEAR, left - size, top - size],
                [NEAR + 0.3, left, top],
                paint,
            );
        }
    }
    model
}

/// A whole car. `number` is painted on its side.
pub fn closed_car(number: u8, lit: bool) -> Model {
    let hull = undercarriage().carved(
        [FAR, -2.0, 9.0],
        [NEAR, CAR + 2.0, ROOF],
        &[NEAR_CHAMFER, FAR_CHAMFER, TUCK],
        ARMOUR,
    );
    let model = on_top(near_side(hull, number, lit, false), number, lit, false);
    on_bogies(stencil(model, &[0, number], 145.0, 52.0), WHEELS)
}

/// The hull around what is inside of a car, for somebody who looks in. Its side door is pushed open, or all of
/// its near side is gone.
///
/// `has_room` says that the room itself stands in it, for the view from the player's eyes. Then the plates stay
/// under its floor, and the way to the next car is open.
pub fn open_car(number: u8, lit: bool, has_side: bool, has_room: bool) -> Model {
    let (front, back, top) = (-2.0, CAR + 2.0, 66.0);
    let below = if has_room { 9.7 } else { 11.8 };
    let is_passage = has_room && usize::from(number) < CARS;
    let mut hull = vec![
        // Below and above, and around the windows of the far side.
        ([FAR, front, below - 2.8], [NEAR, back, below]),
        ([FAR, front, top], [NEAR, back, ROOF]),
        ([FAR, front, 9.0], [FAR + 1.0, back, 36.0]),
        ([FAR, front, 54.0], [FAR + 1.0, back, top]),
    ];
    // Both ends. The room has its own walls there, which end at the bulkhead in front and leave out the last window.
    if !has_room {
        hull.push(([FAR, front, 9.0], [64.0, 0.0, top]));
        hull.push(([FAR, CAR, 9.0], [64.0, back, top]));
    } else if number == 1 {
        hull.push(([FAR, -6.0, 9.0], [64.0, -4.2, top]));
    } else if usize::from(number) == CARS {
        hull.push(([FAR, CAR, 9.0], [64.0, back, FLOOR + 22.0]));
        hull.push(([FAR, CAR, FLOOR + 42.0], [64.0, back, top]));
    }
    let [start, end] = SILL;
    let side = [
        ([64.0, front, 9.0], [NEAR, start - 3.0, top]),
        ([64.0, end + 3.0, 9.0], [NEAR, back, top]),
        ([64.0, start - 3.0, 57.0], [NEAR, end + 3.0, top]),
    ];
    let side = side.into_iter().filter(|_| has_side);
    let plates = hull.into_iter().chain(side);
    let below = if has_room {
        // The bellows are a passage there.
        Model::new().cuboid([2.0, 2.0, 1.0], [56.0, CAR, 9.0], UNDERSIDE)
    } else {
        undercarriage()
    };
    let model = plates.fold(below, |model, (min, max)| {
        model.carved(min, max, &[NEAR_CHAMFER, FAR_CHAMFER, TUCK], ARMOUR)
    });
    if !has_side {
        return on_bogies(on_top(model, number, lit, is_passage), LOW_WHEELS);
    }
    let model = on_top(near_side(model, number, lit, true), number, lit, is_passage);
    on_bogies(stencil(model, &[0, number], 145.0, 52.0), LOW_WHEELS)
}

/// Through the open door the cutaway view needs a floor and a shadowed interior.
/// In the view from the player's eyes the actual room is already there.
pub fn at_platform(number: u8, lit: bool) -> Model {
    let [start, end] = SILL;
    let light = coach::pilot(number);
    let mut model = coach::vestibule(open_car(number, lit, true, false), number, lit).cuboid(
        [NEAR + 5.0, start, 6.5],
        [NEAR + 10.0, end, 7.5],
        HAZARD,
    );
    for y in [start - 2.5, end + 0.5] {
        model = model
            .cuboid([NEAR + 2.5, y, FLOOR], [NEAR + 3.0, y + 2.0, 50.0], HAZARD)
            .cuboid([NEAR + 2.5, y, 34.0], [NEAR + 3.2, y + 2.0, 48.0], light);
    }
    model
}

/// What is below a car, and the bellows before it.
fn undercarriage() -> Model {
    Model::new()
        .cuboid([2.0, 2.0, 1.0], [56.0, CAR, 12.0], UNDERSIDE)
        .carved(
            [2.0, -14.0, 10.0],
            [62.0, -2.0, 72.0],
            &[
                cut([1.0, 0.0, 1.0], [62.0, 0.0, 58.0]),
                cut([-1.0, 0.0, 1.0], [2.0, 0.0, 58.0]),
            ],
            textured(RUBBER, Texture::Folds(4.0)).snowed(0.3),
        )
}

fn on_bogies(model: Model, radius: f32) -> Model {
    let model = bogie(model, 24.0, RAIL, radius);
    bogie(model, CAR - 24.0, RAIL, radius)
}

fn glass(number: u8, lit: bool) -> Material {
    if lit {
        coach::glass(number)
    } else {
        plain(GLASS).grimy(0.5).snowed(0.35)
    }
}

/// All that is on the side facing the viewer.
fn near_side(model: Model, number: u8, lit: bool, is_open: bool) -> Model {
    let glass = glass(number, lit);
    let stripe = coach::livery(number);
    let [start, end] = SILL;
    // Nothing runs across an open door.
    let (front, back) = (-2.0, CAR + 2.0);
    let runs: &[[f32; 2]] = match is_open {
        true => &[[front, start - 3.0], [end + 3.0, back]],
        false => &[[front, back]],
    };
    let mut model = model.cuboid(
        [NEAR, front, 60.0],
        [NEAR + 1.5, back, 63.0],
        FRAME.snowed(0.5),
    );
    for &[from, to] in runs {
        model = model.cuboid([NEAR, from, 27.0], [NEAR + 0.4, to, 32.0], stripe);
    }
    for &[from, to] in runs {
        model = model.cylinder([NEAR, from, 20.5], 1, 1.7, to - from, FRAME);
    }
    model = model.cylinder(
        [NEAR - 2.0, -2.0, 15.5],
        1,
        1.5,
        100.0,
        plain(RUST).grimy(0.6),
    );
    for y in [-2.0, 32.0, 65.0, start - 3.0, end, CAR - 1.0] {
        model = model.cuboid([NEAR, y, 24.0], [NEAR + 2.0, y + 3.0, 62.0], FRAME);
    }
    for y in [9.0, 42.0, 74.0] {
        model = model
            .cuboid([NEAR, y - 2.0, 37.0], [NEAR + 1.6, y + 18.0, 54.0], FRAME)
            .cuboid([NEAR + 1.6, y, 39.0], [NEAR + 2.0, y + 16.0, 52.0], glass)
            .cuboid(
                [NEAR + 1.6, y + 7.5, 39.0],
                [NEAR + 2.4, y + 8.5, 52.0],
                FRAME,
            );
    }
    if number == 1 {
        // The pipe of the stove, beside the door, where whoever is outside sees how the fire is doing.
        model = model
            .cylinder([NEAR + 2.4, 95.0, 27.0], 2, 2.2, 47.0, FRAME)
            .cylinder(
                [NEAR + 2.4, 95.0, 74.0],
                2,
                3.6,
                3.0,
                plain(RUST).grimy(0.8),
            );
    }
    model = model
        .cuboid(
            [NEAR - 6.0, 4.0, 11.0],
            [NEAR + 3.0, 28.0, 22.0],
            LOUVRES.snowed(0.4),
        )
        .cuboid(
            [NEAR - 6.0, 66.0, 11.0],
            [NEAR + 3.0, 92.0, 22.0],
            FRAME.snowed(0.45),
        )
        .cuboid(
            [NEAR + 3.0, 78.0, 13.0],
            [NEAR + 3.6, 79.5, 21.0],
            plain(BRASS),
        );
    side_door(model, glass, is_open)
        .cuboid(
            [NEAR, 106.0, 57.0],
            [NEAR + 5.0, 118.0, 59.5],
            coach::pilot(number),
        )
        .cuboid(
            [NEAR - 2.0, start, 4.0],
            [NEAR + 10.0, end, 7.0],
            textured(IRON, Texture::Folds(3.0)).rusty(0.4).snowed(0.4),
        )
        .cuboid(
            [NEAR - 1.0, 40.0, 11.0],
            [NEAR + 1.5, 45.0, 13.5],
            COLD_LAMP,
        )
}

fn side_door(mut model: Model, glass: Material, is_open: bool) -> Model {
    let [start, end] = SILL;
    let out = NEAR + 2.5;
    let frame: &[([f32; 3], [f32; 3])] = match is_open {
        true => &[
            ([64.0, start - 3.0, 10.0], [out, end + 3.0, FLOOR]),
            ([64.0, start - 3.0, FLOOR], [out, start, 57.0]),
            ([64.0, end, FLOOR], [out, end + 3.0, 57.0]),
            ([64.0, start, 54.0], [out, end, 57.0]),
        ],
        false => &[([NEAR, start - 3.0, 10.0], [out, end + 3.0, 57.0])],
    };
    for &(min, max) in frame {
        model = model.cuboid(min, max, FRAME);
    }
    let along = if is_open { PUSHED.y } else { 0.0 };
    model
        .cuboid(
            [NEAR + 2.5, start + along, 12.0],
            [NEAR + 3.0, end + along, 54.0],
            textured(HULL, Texture::Plates(11.0, 40.0))
                .grimy(0.8)
                .rusty(0.4)
                .snowed(0.3),
        )
        .cuboid(
            [NEAR + 3.0, 105.0 + along, 38.0],
            [NEAR + 3.4, 119.0 + along, 49.0],
            glass,
        )
        .cuboid(
            [NEAR + 3.0, start + along, 12.0],
            [NEAR + 3.3, end + along, 16.0],
            HAZARD,
        )
        .cuboid(
            [NEAR + 3.0, 103.0 + along, 24.0],
            [NEAR + 4.5, 105.0 + along, 33.0],
            plain(BRASS),
        )
}

/// What is on the roof, and at the back of the last car.
/// `is_passage` leaves out the door at the back, where one walks on to the next car.
fn on_top(model: Model, number: u8, lit: bool, is_passage: bool) -> Model {
    let glass = glass(number, lit);
    let model = coach::roof(model, number, lit)
        .cylinder([49.0, 0.0, ROOF + 1.5], 1, 2.4, CAR - 2.0, ROOF_GEAR)
        .cylinder([6.0, 0.0, ROOF + 1.0], 1, 2.0, CAR - 2.0, ROOF_GEAR);
    if is_passage {
        return model;
    }
    model
        // Seen from behind on the last car.
        .cuboid([18.0, CAR + 2.0, 12.0], [48.0, CAR + 3.5, 58.0], FRAME)
        .cuboid([21.0, CAR + 3.5, 12.0], [45.0, CAR + 4.0, 55.0], ARMOUR)
        // Whoever stands at it from inside looks out through the same one.
        .cuboid([25.0, CAR + 4.0, 36.0], [41.0, CAR + 4.3, 51.0], glass)
        .cuboid([56.0, CAR + 2.0, 44.0], [62.0, CAR + 4.0, 50.0], plain(RED))
}

const TIP: f32 = -232.0;
/// Behind this the driving wheels show, below the skirt.
const WHEELS_FROM: f32 = -95.0;
const SKIRT: f32 = 25.0;

/// The engine ahead of the first car. Its plough is half torn off until it is repaired.
pub fn engine(has_plough: bool) -> Model {
    let rake = cut([0.0, -28.0, 104.0], [0.0, -84.0, 90.0]);
    let near_taper = cut([80.0, -14.0, 0.0], [NEAR + 2.0, -112.0, 0.0]);
    let far_taper = cut([-80.0, -14.0, 0.0], [FAR - 2.0, -112.0, 0.0]);
    let near_chamfer = cut([1.0, 0.0, 1.0], [NEAR + 2.0, 0.0, 70.0]);
    let far_chamfer = cut([-1.0, 0.0, 1.0], [FAR - 2.0, 0.0, 70.0]);
    let raised = cut([0.0, -28.0, 104.0], [0.0, -84.0, 91.0]);
    let lip = cut([0.0, -100.0, 60.0], [0.0, -206.0, 57.0]);
    // Open along the driving wheels, or the skirt would hide them.
    let hull = [
        ([FAR - 2.0, TIP, 10.0], [NEAR + 2.0, WHEELS_FROM, SKIRT]),
        ([FAR - 2.0, WHEELS_FROM, 10.0], [56.0, -14.0, SKIRT]),
        ([FAR - 2.0, TIP, SKIRT], [NEAR + 2.0, -14.0, 90.0]),
    ];
    let mut model = Model::new();
    for (min, max) in hull {
        model = model.carved(
            min,
            max,
            &[
                rake,
                lip,
                near_taper,
                far_taper,
                near_chamfer,
                far_chamfer,
                TUCK,
            ],
            ARMOUR,
        );
    }
    let mut model = model
        .cuboid([4.0, TIP + 10.0, 1.0], [56.0, -4.0, 12.0], UNDERSIDE)
        .carved(
            [2.0, -16.0, 10.0],
            [62.0, -1.0, 72.0],
            &[cut([1.0, 0.0, 1.0], [62.0, 0.0, 58.0])],
            textured(RUBBER, Texture::Folds(4.0)).snowed(0.3),
        )
        // Visor and marker strips lie flush on the raked bow.
        .carved(
            [12.0, -128.0, 40.0],
            [52.0, -104.0, 91.0],
            &[raised],
            plain(GLASS).grimy(0.3).snowed(0.2),
        )
        .carved(
            [28.0, -204.0, 30.0],
            [36.0, -134.0, 91.0],
            &[raised],
            HAZARD,
        )
        // Machinery along the back.
        .carved(
            [12.0, -80.0, 90.0],
            [52.0, -22.0, 101.0],
            &[
                cut([1.0, 0.0, 1.0], [52.0, 0.0, 95.0]),
                cut([-1.0, 0.0, 1.0], [12.0, 0.0, 95.0]),
            ],
            textured(HULL, Texture::Plates(18.0, 14.0))
                .grimy(0.8)
                .rusty(0.4)
                .snowed(0.55),
        )
        .cuboid(
            [22.0, -72.0, 101.0],
            [42.0, -54.0, 104.0],
            LOUVRES.snowed(0.2),
        )
        .cuboid(
            [22.0, -46.0, 101.0],
            [42.0, -28.0, 104.0],
            LOUVRES.snowed(0.2),
        )
        // Along the flank.
        .cuboid(
            [NEAR + 2.0, -108.0, 62.0],
            [NEAR + 3.5, -14.0, 65.0],
            FRAME.snowed(0.5),
        )
        .cuboid(
            [NEAR + 2.0, -110.0, 27.0],
            [NEAR + 2.4, -14.0, 32.0],
            STRIPE,
        )
        .cylinder(
            [NEAR + 3.0, -122.0, 19.0],
            1,
            4.0,
            WHEELS_FROM + 120.0,
            FRAME.snowed(0.3),
        )
        .cylinder(
            [NEAR + 2.0, -104.0, 36.5],
            1,
            1.8,
            90.0,
            plain(RUST).grimy(0.6),
        );
    for y in [-106.0, -76.0, -46.0, -17.0] {
        model = model.cuboid([NEAR + 2.0, y, SKIRT], [NEAR + 4.0, y + 3.0, 64.0], FRAME);
        if y < WHEELS_FROM {
            model = model.cuboid(
                [NEAR, y - 1.0, 14.0],
                [NEAR + 8.0, y + 4.0, 24.0],
                FRAME.snowed(0.4),
            );
        }
    }
    for y in [-99.0, -69.0] {
        model = model
            .cuboid(
                [NEAR + 2.0, y - 2.0, 40.0],
                [NEAR + 3.5, y + 20.0, 60.0],
                FRAME,
            )
            .cuboid([NEAR + 3.5, y, 42.0], [NEAR + 4.0, y + 18.0, 58.0], LOUVRES);
    }
    model = model
        .cuboid([NEAR + 2.0, -40.0, 40.0], [NEAR + 3.0, -22.0, 60.0], FRAME)
        .cuboid([NEAR + 3.0, -38.0, SKIRT], [NEAR + 4.5, -36.0, 62.0], FRAME)
        .cuboid([NEAR + 3.0, -26.0, SKIRT], [NEAR + 4.5, -24.0, 62.0], FRAME);
    for rung in 0..6 {
        let z = 29.0 + rung as f32 * 6.0;
        model = model.cuboid([NEAR + 3.5, -37.0, z], [NEAR + 4.5, -25.0, z + 1.2], FRAME);
    }
    // Two lamps set into the lip of the plough. Their beams diverge just beyond the nose.
    for x in [20., 44.] {
        model = model
            .cuboid([x - 7., TIP - 1., 34.], [x + 7., TIP + 18., 47.], FRAME)
            .cuboid([x - 5., TIP - 2., 37.], [x + 5., TIP - 1., 45.], COLD_LAMP)
            .cuboid(
                [x - 7., TIP - 3., 46.],
                [x + 7., TIP + 14., 48.],
                FRAME.snowed(0.7),
            );
    }
    // Headlamps in the taper of the bow.
    model = model
        .cuboid([50.0, -192.0, 32.0], [61.0, -168.0, 46.0], FRAME)
        .cuboid([61.0, -189.0, 35.0], [62.0, -171.0, 43.0], COLD_LAMP)
        .cuboid([58.0, -72.0, 76.0], [66.0, -62.0, 82.0], FRAME)
        .cuboid([66.0, -71.0, 77.0], [66.6, -63.0, 81.0], COLD_LAMP);
    for y in [-34.0, -78.0, -122.0] {
        // The driving wheels stand in front of those at the back.
        let rail = if y > WHEELS_FROM { RAIL - 8.0 } else { RAIL };
        model = bogie(model, y, rail, WHEELS);
    }
    plough(model, has_plough)
}

fn plough(model: Model, is_whole: bool) -> Model {
    let near = cut([58.0, -40.0, 0.0], [82.0, -204.0, 0.0]);
    let far = cut([-58.0, -40.0, 0.0], [-18.0, -204.0, 0.0]);
    let slope = cut([0.0, -26.0, 76.0], [0.0, -196.0, 40.0]);
    let blade = plain(IRON).grimy(0.8).rusty(0.75).snowed(0.4);
    let broken = model
        .carved(
            [-20.0, -272.0, 0.0],
            [30.0, -196.0, 40.0],
            &[near, far, slope],
            blade,
        )
        .carved(
            [30.0, -222.0, 0.0],
            [60.0, -196.0, 22.0],
            &[near, cut([1.0, 0.0, 1.6], [30.0, 0.0, 22.0])],
            blade,
        );
    if !is_whole {
        return broken
            .capsule([44.0, -218.0, 12.0], [70.0, -224.0, 3.0], 1.6, blade)
            .carved(
                [62.0, -240.0, 0.0],
                [88.0, -220.0, 12.0],
                &[cut([0.6, 0.4, 1.0], [72.0, -230.0, 10.0])],
                blade,
            );
    }
    broken
        .carved(
            [30.0, -272.0, 0.0],
            [82.0, -194.0, 41.0],
            &[near, cut([0.0, -26.0, 76.0], [0.0, -196.0, 41.0])],
            textured(IRON, Texture::Plates(18.0, 14.0))
                .grimy(0.4)
                .snowed(0.25),
        )
        .carved(
            [30.0, -214.0, 0.0],
            [82.0, -206.0, 42.0],
            &[near, cut([0.0, -26.0, 76.0], [0.0, -196.0, 42.0])],
            HAZARD,
        )
}
