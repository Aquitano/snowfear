//! What flies off when something is hit or fired, for whoever stands right before it. The drops of the flat
//! picture are a few pixels wide and begin in the middle of a body. Here they come out of the place that has
//! been met, large and fast, with a flash that is gone at once. No rule knows about any of it.

use bevy::prelude::*;

use super::{
    Gaze, in_space,
    stage::{Coat, Kind},
};
use crate::{
    effects::{Effects, Met},
    own::Own,
    run::Run,
};

/// So many pieces at the same time. The next one takes the place of the oldest.
const MOST: u8 = 128;
/// Tiles a second that a piece gets faster on its way down, each second.
const FALLS: f32 = 15.0;
/// Around which the own bar goes, seen from the camera.
const HAND: Vec3 = Vec3::new(0.24, -0.34, -0.95);
/// From the middle of a body to its skin, in tiles.
const SKIN: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// Long where it flies.
    Shard,
    /// Has all its points towards the camera.
    Star,
    /// The flash at the end of the gun.
    Flare,
    /// The trace of the own bar, around the eyes.
    Slash,
}

struct Piece {
    slot: u8,
    shape: Shape,
    at: Vec3,
    speed: Vec3,
    /// In tiles, the first of them along its way.
    size: Vec3,
    color: LinearRgba,
    kind: Kind,
    /// How much it falls, as a share, and where it comes to lie.
    falls: f32,
    floor: f32,
    /// Around its way, or around the line of sight.
    turn: f32,
    age: f32,
    lives: f32,
}

/// Hangs in the air for a moment, as bright as it is painted.
const FLASH: Piece = Piece {
    slot: 0,
    shape: Shape::Star,
    at: Vec3::ZERO,
    speed: Vec3::ZERO,
    size: Vec3::ONE,
    color: LinearRgba::WHITE,
    kind: Kind::Glows,
    falls: 0.0,
    floor: f32::MIN,
    turn: 0.0,
    age: 0.0,
    lives: 0.1,
};

#[derive(Resource, Default)]
pub struct Bursts {
    pieces: Vec<Piece>,
    next: u8,
    /// Of the own gun in the last frame, and of the bar.
    recoil: f32,
    swing: f32,
    /// Where that gun ends.
    pub muzzle: Option<Vec3>,
    /// The bar comes from the left this time.
    pub is_back: bool,
}

/// Uneven, but always the same for the same number.
fn loose(index: u32, salt: f32) -> f32 {
    ((index as f32 * 12.9898 + salt * 78.233).sin() * 43_758.547).rem_euclid(1.0)
}

impl Bursts {
    fn throw(&mut self, piece: Piece) {
        let slot = self.next;
        self.next = (slot + 1) % MOST;
        self.pieces.retain(|it| it.slot != slot);
        self.pieces.push(Piece { slot, ..piece });
    }

    fn star(&mut self, at: Vec3, size: f32, color: LinearRgba, lives: f32) {
        self.throw(Piece {
            at,
            size: Vec3::splat(size),
            color,
            turn: f32::from(self.next) * 2.4,
            lives,
            ..FLASH
        });
    }

    /// Something has been met by a blow or a shot.
    fn meet(&mut self, met: &Met, gaze: &Gaze, own: &Own) {
        let way = in_space(met.way, 0.0).normalize_or(Vec3::X);
        let at = place_of(met, gaze, own);
        let away = at.distance(gaze.eyes);
        let force = met.force;
        // Right before the eyes it must not fill the picture.
        let near = (away * 0.5).clamp(0.35, 1.0);
        let hot = match met.is_alive {
            true => LinearRgba::rgb(3.2, 1.7, 0.7),
            false => LinearRgba::rgb(2.4, 1.9, 1.2),
        };
        let size = 0.45 + 0.35 * force;
        let lives = if met.is_over { 0.14 } else { 0.09 };
        // A load of shot is one flash, and the other pellets only let it bleed.
        if force > 0.0 {
            self.star(at - way * 0.12, size * near, hot, lives);
        }

        let up = Vec3::Y;
        let aside = way.cross(up).normalize_or(Vec3::Z);
        let floor = met.at.height / 16.0 + 0.03;
        let first = u32::from(self.next) * 7;
        let sparks = (1.0 + 8.0 * force) as u32;
        for index in first..first + sparks {
            let [a, b, c] = [1.0, 2.0, 3.0].map(|salt| loose(index, salt));
            // Back to where the blow came from, and to all sides.
            let flies = aside * (a - 0.5) * 2.4 + up * (b * 1.6 - 0.35) - way * (0.2 + 0.7 * c);
            self.throw(Piece {
                shape: Shape::Shard,
                at,
                speed: flies * (3.4 + 3.0 * c) * near.max(0.6),
                size: Vec3::new(0.24, 0.026, 0.026) * near,
                color: LinearRgba::rgb(1.4, 0.3 + 0.6 * a, 0.08),
                falls: 0.5,
                floor,
                lives: 0.16 + 0.16 * b,
                ..FLASH
            });
        }
        let count = (3.0 + 13.0 * force) as u32 + if met.is_over { 12 } else { 0 };
        for index in first..first + count {
            let [a, b, c] = [4.0, 5.0, 6.0].map(|salt| loose(index, salt));
            let flies = way * (0.9 * a - 0.35) + aside * (b - 0.5) * 2.2 + up * (0.9 * c - 0.05);
            // Many small ones and a few large ones.
            let large = 0.02 + 0.04 * a * a * b;
            self.throw(Piece {
                shape: Shape::Shard,
                at,
                speed: flies * (2.2 + 2.6 * b) * (0.75 + 0.25 * force),
                size: Vec3::new(large * 2.6, large, large),
                color: (met.color.to_linear() * (0.65 + 0.7 * c)).with_alpha(1.0),
                kind: Kind::Thing,
                falls: 1.0,
                floor,
                turn: a * 6.0,
                lives: 0.35 + 0.4 * c,
                ..FLASH
            });
        }
    }

    /// The own gun has gone off with this much of a kick.
    fn fire(&mut self, at: Vec3, kick: f32, light: Vec3) {
        let tint = light * light * 5.4;
        self.throw(Piece {
            shape: Shape::Flare,
            at,
            size: Vec3::splat(0.18 + 0.019 * kick),
            color: LinearRgba::rgb(tint.x, tint.y, tint.z),
            // Share the depth range of the barrel. The picture itself glows.
            kind: Kind::Hands,
            turn: f32::from(self.next) * 2.4,
            lives: 0.07,
            ..FLASH
        });
    }

    /// The bar goes from the upper right to the left, around the hand.
    fn swing(&mut self) {
        self.throw(Piece {
            shape: Shape::Slash,
            size: Vec3::splat(0.5),
            color: LinearRgba::rgb(0.8, 0.86, 0.9),
            turn: 2.3,
            lives: 0.12,
            ..FLASH
        });
    }

    /// What there is in this frame: which piece, its shape, where it is, and how it looks.
    pub fn shown(&self, camera: &Transform) -> impl Iterator<Item = (u8, Shape, Transform, Coat)> {
        self.pieces.iter().map(|it| {
            let gone = it.age / it.lives;
            if it.shape == Shape::Slash {
                let upright = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
                let turn = it.turn - gone * 0.5;
                let (hand, turn) = match self.is_back {
                    true => (HAND.with_x(-HAND.x), std::f32::consts::PI - turn),
                    false => (HAND, turn),
                };
                let place = *camera
                    * Transform::from_translation(hand)
                        .with_rotation(Quat::from_rotation_z(turn) * upright)
                        .with_scale(it.size);
                let color = it.color.with_alpha(0.8 * (1.0 - gone));
                return (it.slot, it.shape, place, Coat::new(color, it.kind));
            }
            let left = match it.shape {
                Shape::Star | Shape::Flare => 1.0 - 0.6 * gone,
                _ => 1.0 - gone * gone * gone,
            };
            let turn = match it.shape {
                Shape::Star | Shape::Flare => camera.rotation * Quat::from_rotation_z(it.turn),
                _ => {
                    let way = it.speed.normalize_or(Vec3::X);
                    Quat::from_rotation_arc(Vec3::X, way) * Quat::from_rotation_x(it.turn)
                }
            };
            let at = self
                .muzzle
                .filter(|_| it.shape == Shape::Flare)
                .unwrap_or(it.at);
            let place = Transform::from_translation(at)
                .with_rotation(turn)
                .with_scale(it.size * left);
            (it.slot, it.shape, place, Coat::new(it.color, it.kind))
        })
    }
}

/// Whoever strikes or shoots looks at what they hit, so it is met in the middle of the picture. What somebody
/// else hits is met at the chest.
fn place_of(met: &Met, gaze: &Gaze, own: &Own) -> Vec3 {
    let way = in_space(met.way, 0.0).normalize_or_zero();
    let middle = in_space(met.at.tile, met.at.height);
    let skin = middle - way * SKIN;
    let look = gaze.ahead();
    let far = skin.xz().distance(gaze.eyes.xz());
    let seen = gaze.eyes + look * (far / look.xz().length().max(0.35));
    let beside = (seen - skin).with_y(0.0);
    if met.by != Some(own.player.who) || beside.length() > 0.8 {
        return skin + Vec3::Y * met.high * 0.55;
    }
    // Whoever aims a little beside it still hits the body.
    let height = (seen.y - middle.y).clamp(0.25, met.high);
    skin + beside.clamp_length_max(0.26) + Vec3::Y * height
}

pub fn burst(
    time: Res<Time>,
    effects: Res<Effects>,
    own: Res<Own>,
    run: Res<Run>,
    gaze: Res<Gaze>,
    mut met: MessageReader<Met>,
    mut bursts: ResMut<Bursts>,
) {
    let bursts = &mut *bursts;
    let recoil = std::mem::replace(&mut bursts.recoil, own.player.recoil);
    let swing = std::mem::replace(&mut bursts.swing, own.player.swing);
    if !gaze.is_used {
        met.clear();
        bursts.pieces.clear();
        return;
    }
    let passed = time.delta_secs().min(0.05);
    // While the world holds its breath, so does all that flies. The flash of the blow is gone before it ends.
    let dt = if effects.freeze > 0 { 0.0 } else { passed };
    bursts.pieces.retain_mut(|it| {
        it.age += if it.shape == Shape::Shard { dt } else { passed };
        if it.at.y > it.floor || it.speed.y > 0.0 {
            it.speed.y -= FALLS * it.falls * dt;
            it.at += it.speed * dt;
            if it.at.y <= it.floor {
                it.at.y = it.floor;
                it.speed = it.speed.with_y(0.0) * 0.2;
            }
        }
        it.age < it.lives
    });
    for met in met.read() {
        bursts.meet(met, &gaze, &own);
    }
    if own.player.swing > swing {
        bursts.swing();
    }
    if own.player.recoil > recoil
        && let Some(muzzle) = bursts.muzzle
        && let Some(held) = run.me.gun()
    {
        bursts.fire(
            muzzle,
            (own.player.recoil - 0.11) / 0.011,
            held.gun.glows().2,
        );
    }
}
