//! Little working machines for the strips between the windows, viewed
//! from the aisle. X points out from the wall. The hooks start at x = 0.
use super::{
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};
use crate::stops::Land;

const STEEL: Material = plain(HULL).grimy(0.7);
const BLACK: Material = plain(RUBBER);
const COPPER: Material = plain(BRASS).rusty(0.3);
const PINE: Material = plain(WOOD);
const HOT: Material = textured(EMBER, Texture::Glowing);
const WHITE: Material = textured(COLD_LIGHT, Texture::Glowing);
const SIGNAL: Material = textured(FLARE, Texture::Glowing);
const JADE: Material = textured(MAP_LIGHT, Texture::Glowing);

pub(super) fn appliance(land: Land) -> Model {
    let model = match land {
        Land::Works => clinker_press(),
        Land::Woods => drying_rack(),
        Land::Waste => flare_rack(),
        Land::City => launch_coil(),
        Land::Ice => brine_coils(),
        Land::Institute => charger(),
    };
    model.outlined()
}

/// A slotted ash pan, a hot piston and two ways to burn your fingers.
fn clinker_press() -> Model {
    let mut m = Model::new()
        .cuboid([0., -5., 4.], [2., 5., 31.], STEEL)
        .cuboid([0., -8., 26.], [10., 8., 32.], plain(RED))
        .cuboid([0., -8., 31.], [11., 8., 33.], STEEL)
        .cuboid([1., -8., 5.], [11., 8., 9.], STEEL)
        .cuboid([1., -5., 9.], [9., 5., 11.], HOT)
        .cylinder([6., 0., 18.], 2, 2.4, 8., COPPER)
        .cuboid([2., -5., 15.], [10., 5., 19.], STEEL);
    for side in [-1., 1.] {
        let y = side * 6.5;
        m = m
            .cylinder([4., y, 7.], 2, 1.4, 19., plain(LINING))
            .cylinder([5., y, 0.], 2, 1.4, 6., COPPER);
    }
    for y in [-4.5, 0., 4.5] {
        m = m.cuboid([10., y - 1., 28.], [10.5, y + 1., 30.], HOT);
    }
    m.capsule([8., 7., 27.], [11., 10., 17.], 1., BLACK)
        .ellipsoid([11., 10., 17.], [1.8; 3], plain(RED))
}

/// A damp scarf on one peg, two felt mittens on the others, a hot
/// copper line running through the lower row of slats.
fn drying_rack() -> Model {
    let mut m = Model::new()
        .cuboid([0., -11., 23.], [4., 11., 28.], PINE)
        .cuboid([0., -11., 4.], [4., 11., 8.], PINE)
        .cylinder([4., -10., 7.], 1, 1.8, 20., COPPER)
        .cylinder([5., -4., 7.], 1, 1.4, 10., HOT);
    for y in [-8., -3., 2., 7.] {
        m = m
            .cuboid([0., y - 1., 5.], [2., y + 1., 26.], plain(DARK_WOOD))
            .cylinder([4., y, 26.], 0, 1.45, 4., COPPER);
    }
    for (y, high) in [(-8., 14.), (-3., 16.)] {
        m = m
            .capsule([6., y, high], [6., y, 22.], 2.2, plain(TEAL))
            .ellipsoid([7., y + 1.6, high + 3.], [1.7, 1.6, 2.8], plain(TEAL))
            .cylinder([6., y, 21.], 2, 2.5, 2., plain(PAPER));
    }
    m.cuboid([4., 3., 2.], [7., 9., 28.], plain(RED))
        .cuboid([6., 1., 20.], [9., 10., 26.], plain(RED))
        .cuboid([7., 3., 6.], [7.6, 9., 8.], plain(PAPER))
        .cuboid([7., 3., 10.], [7.6, 9., 11.], plain(OCHRE))
}

/// Separate caps and pull tabs make each tube legible from the platform.
fn flare_rack() -> Model {
    let mut m = Model::new().cuboid([0., -9., 5.], [3., 9., 26.], plain(LEATHER));
    for (y, top) in [(-6., 28.), (0., 31.), (6., 27.)] {
        m = m
            .cylinder([5., y, 7.], 2, 2.65, top - 7., plain(OCHRE))
            .cylinder([5., y, top - 7.], 2, 2.7, 3., plain(PAPER))
            .cylinder([5., y, top - 4.], 2, 2.85, 4., plain(RED))
            .cylinder([5., y, top], 2, 1., 2., SIGNAL);
    }
    m.cuboid([1., -10., 5.], [9., 10., 10.], STEEL)
        .cuboid([8., -10., 16.], [9., 10., 19.], BLACK)
        .cuboid([9., -2., 13.], [10., 2., 19.], SIGNAL)
}

/// Twin copper windings around a red discharge tube. The contacts at
/// the bottom are insulated with a stack of porcelain washers.
fn launch_coil() -> Model {
    let mut m = Model::new()
        .cuboid([0., -8., 24.], [8., 8., 28.], STEEL)
        .cuboid([0., -8., 7.], [8., 8., 11.], STEEL)
        .cuboid([1., -2., 11.], [5., 2., 24.], SIGNAL);
    for y in [-5., 5.] {
        m = m
            .cylinder([5., y, 4.], 2, 2., 28., BLACK)
            .cylinder([5., y, 28.], 2, 2.6, 4., SIGNAL);
        for z in [11., 14., 17., 20., 23.] {
            m = m.cylinder([5., y, z], 2, 3.55, 1.8, COPPER);
        }
        for z in [1., 4.] {
            m = m.cylinder([5., y, z], 2, 2.9, 2., plain(PALE));
        }
    }
    m.capsule([6., -5., 32.], [6., 5., 32.], 0.9, SIGNAL)
}

/// A loop of frost-covered pipe leading to a blue glass sight tube.
fn brine_coils() -> Model {
    let mut m = Model::new()
        .cuboid([0., -7., 4.], [2., 8., 29.], STEEL)
        .cylinder([5., 6., 4.], 2, 2.9, 24., JADE)
        .cylinder([5., 6., 2.], 2, 3.2, 4., COPPER)
        .cylinder([5., 6., 27.], 2, 3.2, 3., COPPER);
    for (i, z) in [6., 11., 16., 21., 26.].into_iter().enumerate() {
        let y = if i % 2 == 0 { -7. } else { 1. };
        m = m
            .capsule([5., -7., z], [5., 1., z], 1.8, plain(RIME))
            .capsule([5., y, z], [5., y, z + 4.8], 1.7, plain(RIME));
    }
    m.cylinder([5., -3., 0.], 2, 1.25, 6., WHITE)
        .cylinder([5., 0., 2.], 2, 1., 3., plain(ICE))
}

/// An oscillograph with a detachable lead, an ivory key and a violet
/// signal. The lead hangs on the left so it clears a nearby door.
fn charger() -> Model {
    let violet = textured(
        [0x423668, 0x6a499c, 0x986bea, 0xd4aaff, 0xffe6ff],
        Texture::Glowing,
    );
    let mut m = Model::new()
        .cuboid([0., -9., 12.], [8., 9., 29.], plain(LINEN))
        .cuboid([8., -8., 17.], [9., 8., 28.], plain(GLASS))
        .cuboid([2., -8., 9.], [9., 8., 12.], STEEL)
        .cylinder([8., -5., 14.5], 0, 1.8, 2., violet)
        .cuboid([8., 1., 13.], [10., 7., 16.], plain(PAPER));
    let mut last = [9., -7., 22.];
    for (y, z) in [(-3., 22.), (-2., 19.), (1., 26.), (2., 22.), (7., 22.)] {
        m = m.capsule(last, [9., y, z], 0.9, violet);
        last = [9., y, z];
    }
    m.capsule([6., 5., 10.], [6., 3., 3.], 1., BLACK)
        .capsule([6., 3., 3.], [7., -4., 2.], 1., BLACK)
        .capsule([7., -4., 2.], [7., -8., 8.], 1., BLACK)
        .cylinder([7., -8., 6.], 2, 1.8, 4., COPPER)
}
