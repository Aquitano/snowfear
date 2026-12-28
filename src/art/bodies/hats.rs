//! What one has achieved, on the head of somebody who is seen from close by. It has the shapes and the colours
//! of `assets/figures/paint/wears.py`, around the joint of the neck like any head.

use super::{Material, Model, Ramp, Skin, Texture, plain, textured};
use crate::trophies::Achievement;

const GOLD: Ramp = [0x5e3f12, 0xa87718, 0xc9952a, 0xe4b534, 0xffe58c];
const RED: Ramp = [0x4f1016, 0x6a141b, 0x85191f, 0xb92c31, 0xdc5a50];
const WHITE: Ramp = [0x6f7a84, 0x9aa5ac, 0xb0bac0, 0xc4ccce, 0xeaeee8];
const ANTLER: Ramp = [0x54412f, 0x80664a, 0x94795b, 0xa98c67, 0xcfb893];
const ICE: Ramp = [0x1f5f83, 0x3f93b4, 0x63afc8, 0x86cadd, 0xe2f8fb];
const COPPER: Ramp = [0x3f2012, 0x713a1e, 0x8c4b27, 0xa85c30, 0xd98b52];
const SPARK: Ramp = [0x12707f, 0x27b8c8, 0x55d6dc, 0x8af6f2, 0xd8fffd];
const STEEL: Ramp = [0x3a444c, 0x5c676e, 0x74828a, 0x8c979c, 0xb9c4c6];
const STRAP: Ramp = [0x1f1510, 0x271a12, 0x32221a, 0x3c2920, 0x463126];

/// How wide the head is where a ring would lie on it, with what they came in, and how high it reaches.
fn size_of(skin: Skin) -> (f32, f32) {
    match skin {
        Skin::Lineman => (5.7, 12.0),
        Skin::Officer | Skin::Hunter => (4.6, 8.6),
        Skin::Trapper => (5.8, 12.2),
        Skin::Welder => (5.0, 11.6),
        Skin::Student => (5.2, 11.6),
        Skin::Miner => (6.0, 12.8),
        Skin::Hiker => (5.0, 11.2),
        Skin::Drifter => (5.2, 12.6),
        Skin::Fisher => (5.8, 12.4),
        Skin::Diver => (6.2, 11.4),
        Skin::Nurse => (5.0, 10.6),
        Skin::Conductor => (6.2, 11.6),
    }
}

pub fn hat(skin: Skin, achievement: Achievement) -> Option<Model> {
    let (wide, top) = size_of(skin);
    let bright = |ramp: Ramp| -> Material { plain(ramp).grimy(0.0) };
    let body = Model::body();
    Some(match achievement {
        Achievement::Three => [(-3.0, 8.5, RED), (3.0, 8.5, RED), (0.0, 11.0, WHITE)]
            .into_iter()
            .fold(body, |model, (aside, long, ramp)| {
                let (root, feather) = (-wide * 0.62, textured(ramp, Texture::Shaggy).grimy(0.0));
                let line = [
                    [root, aside * 0.45, top - 2.0],
                    [root - 1.2, aside * 0.9, top + long * 0.42],
                    [root - 2.8, aside * 1.35, top + long * 0.82],
                    [root - 5.8, aside * 1.7, top + long * 0.86],
                ];
                model.bent(&line, 1.6, feather)
            })
            .lump(
                [-wide * 0.62, 0.0, top - 2.0],
                [1.7, 2.7, 1.7],
                bright(GOLD),
            ),
        Achievement::Quiet => {
            let arc: Vec<[f32; 3]> = (0..=8)
                .map(|step| {
                    let turn = (step as f32 / 8.0 - 0.5) * 3.0;
                    [
                        -0.2,
                        (wide + 0.7) * turn.sin(),
                        3.0 + (top - 2.4) * turn.cos(),
                    ]
                })
                .collect();
            let wool = textured(RED, Texture::Shaggy).grimy(0.0);
            body.bent(&arc, 0.8, bright(STEEL))
                .lump([-0.2, wide + 1.2, 3.0], [3.2, 2.2, 3.5], wool)
                .lump([-0.2, -wide - 1.2, 3.0], [3.2, 2.2, 3.5], wool)
        }
        Achievement::Bar => [-1.0, 1.0].into_iter().fold(body, |model, side: f32| {
            let at = |ahead: f32, aside: f32, up: f32| [ahead, side * aside, top + up];
            let horn = plain(ANTLER).grimy(0.2);
            model
                .bent(
                    &[
                        at(-0.5, 2.2, -1.5),
                        at(-1.5, 6.5, 1.5),
                        at(-2.5, 10.5, 5.5),
                        at(-1.5, 10.0, 12.0),
                    ],
                    1.2,
                    horn,
                )
                .bent(&[at(-1.5, 6.2, 1.5), at(1.5, 5.2, 8.5)], 0.9, horn)
                .bent(&[at(-2.5, 10.0, 5.5), at(-4.5, 14.5, 8.5)], 0.9, horn)
                .lump(at(-0.5, 2.2, -1.2), [1.8, 1.8, 1.3], plain(STRAP))
        }),
        Achievement::Freezing => (0..9).fold(body, |model, shard| {
            let turn = (shard as f32 + 0.5) / 9.0 * std::f32::consts::TAU;
            let long = if shard % 2 == 1 { 3.3 } else { 2.2 };
            let far = wide + 2.8;
            let ice = bright(ICE);
            let middle = [far * turn.cos() - 0.5, far * turn.sin(), top + 5.0];
            model.turned(
                middle,
                &[[0.2, 0.2, -long * 0.7], [1.2, 1.2, 0.0], [0.2, 0.2, long]],
                ice,
            )
        }),
        Achievement::Chain => body
            .lump([-0.5, 0.0, top - 0.6], [3.4, 3.4, 1.6], bright(STEEL))
            .cylinder(
                [-0.5, 0.0, top],
                2,
                1.8,
                7.0,
                textured(COPPER, Texture::Folds(1.8)).grimy(0.0),
            )
            .ellipsoid(
                [-0.5, 0.0, top + 9.0],
                [2.6, 2.6, 2.6],
                textured(SPARK, Texture::Glowing),
            ),
        Achievement::All => {
            let (low, gold) = (top - 3.4, bright(GOLD));
            let crown = body
                .turned(
                    [-0.3, 0.0, low],
                    &[[wide + 0.3, wide + 0.3, 0.0], [wide + 0.8, wide + 0.8, 3.4]],
                    gold,
                )
                .lump(
                    [-0.3, 0.0, low + 3.4],
                    [wide * 0.8, wide * 0.8, 2.6],
                    plain(RED),
                );
            (0..6).fold(crown, |model, point| {
                let turn = point as f32 / 6.0 * std::f32::consts::TAU;
                let at = |out: f32, up: f32| [out * turn.cos() - 0.3, out * turn.sin(), low + up];
                model
                    .capsule(at(wide + 0.5, 2.6), at(wide + 0.9, 7.0), 0.9, gold)
                    .lump(at(wide + 0.9, 1.7), [0.7, 0.7, 0.7], bright(RED))
            })
        }
        _ => return None,
    })
}
