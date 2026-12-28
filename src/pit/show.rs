//! What one sees and hears of the cart. No rule may ask for anything in here: `pit::roll` decides where the
//! cart is and whom it hits, and this follows it with steam, sparks and everything that shakes.

use bevy::{prelude::*, sprite::Anchor};

use super::{AMBER, BARRIER, BLUE, Cart, FACE, HISS, IMPACT, PLATFORM, TURN, Track, VALVE, WRECK};
use crate::{
    art::{
        Art, Look,
        mine::{Mine, SPLINTERS, TUMBLES, TURNS},
    },
    effects::{Cloud, Effects, Particle, Settles, Vanishes, flash, ring, speck},
    ground::Ground,
    iso::{Layer, Nudge, Pos, project},
    lamps::Soft,
    own::Own,
    run::{Journey, Run},
    sound::{Cue, CueAt},
    spots::UnderTheHill,
    stops::{AtStop, Stop},
    view::Glow,
};

// In world tiles, all of them where nobody has to walk.
const HOIST: Vec2 = Vec2::new(12.5, 0.6);
const OLD_WRECK: Vec2 = Vec2::new(12.45, 3.0);
const SPARE_RAILS: Vec2 = Vec2::new(14.6, 5.9);
const TOOL_RACK: Vec2 = Vec2::new(18.35, 0.1);
/// Tiles that the new things take up.
pub const TAKEN: [IVec2; 5] = [
    IVec2::new(12, 0),
    IVec2::new(12, 2),
    IVec2::new(12, 3),
    IVec2::new(14, 5),
    IVec2::new(14, 6),
];
/// The one at the face still burns.
const LANTERNS: [(Vec2, bool); 3] = [
    (Vec2::new(28.8, 1.0), true),
    (Vec2::new(20.0, 0.7), false),
    (Vec2::new(16.0, 0.7), false),
];
/// Where the pipe ends, and which way it blows.
const NOZZLE: Vec2 = Vec2::new(28.05, 0.75);
const BLOWS: Vec2 = Vec2::new(-0.55, 0.85);

const LAMP: Vec3 = Vec3::new(1.0, 0.72, 0.42);
/// Brighter than it is, or one would not see it in the dark.
const STEAM: Color = Color::linear_rgb(1.7, 1.8, 1.9);
const DUST: Color = Color::srgb(0.5, 0.42, 0.34);
const RIME: Color = Color::linear_rgb(0.9, 1.25, 1.5);
const CRUMBS: Color = Color::srgb(0.25, 0.27, 0.32);
/// Seconds until the rails are bare to their end.
const BARES: f32 = 0.95;
/// Seconds from the boards to the wall behind them.
const TUMBLES_FOR: f32 = 0.5;
/// Things fall like this, in pixels a second each second.
const GRAVITY: f32 = 320.0;
/// So far away one feels nothing of it any more, in tiles.
const FELT_WITHIN: f32 = 13.0;

/// The cart, and what the picture has to know about its run.
#[derive(Component, Default)]
pub struct Wagon {
    /// Where it goes, once the valve is open.
    to: Option<Track>,
    gone: f32,
    /// Seconds since it arrived.
    since: f32,
    /// Pieces of the rails that are bare, and how far they reach.
    bare: (usize, f32),
    /// Counts the steps, for whatever has to look random.
    steps: u32,
    is_done: bool,
}

/// Hangs from a beam and swings.
#[derive(Component, Default)]
pub struct Swings {
    out: Vec2,
    speed: Vec2,
}

/// Props that shake when the cart goes by.
#[derive(Component)]
pub struct Beam;

/// Bare steel, from so many tiles along the track on.
#[derive(Component)]
pub struct Gleam {
    from: f32,
    color: Vec3,
    since: f32,
    /// Seconds since the wheels went over it.
    passed: Option<f32>,
}

/// Turns while it flies.
#[derive(Component)]
pub struct Splinter(u8);

pub fn wagon() -> (Wagon, Soft, Glow) {
    // Higher than it hangs, or the cart itself would stay dark.
    let lamp = Glow::new(LAMP, 116.0, 1.25).lifted(34.0);
    (Wagon::default(), Soft, lamp)
}

/// What makes it look like somebody worked here.
pub fn furnish(commands: &mut Commands, art: &Art, offset: f32) {
    let mut put = |piece: Mine, tile: Vec2, nudge: f32| {
        commands
            .spawn((
                AtStop,
                UnderTheHill,
                Pos::at(tile + Vec2::Y * offset, 0.0),
                Layer::NearSide,
                Nudge(nudge),
                art.sprite(Look::Mine(piece)),
            ))
            .id()
    };
    put(Mine::Hoist, HOIST, 0.0);
    put(Mine::SpareRails, SPARE_RAILS, 0.0);
    put(Mine::OldWreck, OLD_WRECK, 0.0);
    put(Mine::ToolRack, TOOL_RACK, 0.0);
    // One piece for each tile, or the wall behind the next one would hide it.
    for along in 0..5 {
        let tile = Vec2::new(VALVE.x + 0.5 + along as f32, 0.02);
        put(Mine::Pipe, tile, 0.3);
    }
    put(Mine::Nozzle, Vec2::new(28.0, 0.02), 0.3);
    let lanterns = LANTERNS.map(|(tile, lit)| (put(Mine::Lantern { lit }, tile, 1.5), lit));
    for (lantern, is_lit) in lanterns {
        commands.entity(lantern).insert(Swings::default());
        if is_lit {
            let light = Glow::new(LAMP, 84.0, 0.8).lifted(36.0);
            commands.entity(lantern).insert((Soft, light));
        }
    }
}

/// Everything small that flies off the cart. In the pit only whoever is in there sees it.
struct Bits<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    art: &'a Art,
    ground: &'a Ground,
    rng: fastrand::Rng,
}

impl Bits<'_, '_, '_> {
    /// Anything between the two.
    fn lot(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.rng.f32()
    }

    fn any_way(&mut self) -> Vec2 {
        Vec2::from_angle(self.lot(0.0, std::f32::consts::TAU))
    }

    fn throw(&mut self, at: Pos, flight: Particle, what: impl Bundle) {
        let is_inside = self.ground.indoors.contains(&at.tile.floor().as_ivec2());
        let mut bit = self
            .commands
            .spawn((AtStop, at, Layer::NearSide, Nudge(1.0), flight, what));
        if is_inside {
            bit.insert(UnderTheHill);
        }
    }

    fn spark(&mut self, at: Pos, way: Vec2) {
        let (drift, rise) = (
            way * self.lot(0.4, 3.2) + self.any_way() * 0.7,
            self.lot(15.0, 85.0),
        );
        let flight = Particle {
            drift,
            rise,
            gravity: GRAVITY,
            left: self.lot(0.18, 0.5),
        };
        let hot = Color::linear_rgb(6.0, self.lot(1.6, 3.6), 0.5);
        let size = if self.rng.u8(0..3) == 0 { 2.0 } else { 1.0 };
        let dot = speck(self.art, hot, size);
        self.throw(at, flight, (dot, Settles(0.0)));
    }

    /// Coal that jumps out, or grit that comes off the roof.
    fn crumb(&mut self, at: Pos, way: Vec2, rise: f32, color: Color, lies_for: f32) {
        let size = 1.0 + f32::from(self.rng.u8(0..3));
        let flight = Particle {
            drift: way,
            rise,
            gravity: GRAVITY,
            left: lies_for,
        };
        let dot = speck(self.art, color, size);
        self.throw(at, flight, (dot, Settles(0.0), Vanishes::after(lies_for)));
    }

    /// Steam or dust, which grows from one size to another.
    fn cloud(&mut self, at: Pos, way: Vec2, rise: f32, color: Color, seconds: f32, size: [f32; 2]) {
        let kind = self.rng.u8(0..3);
        let (mut sprite, anchor) = self.art.sprite(Look::Puff(kind));
        sprite.color = color.with_alpha(0.0);
        let flight = Particle {
            drift: way,
            rise,
            gravity: 0.0,
            left: seconds,
        };
        let cloud = Cloud {
            seconds,
            from: Vec2::new(1.0, 0.75) * size[0],
            to: Vec2::new(1.0, 0.75) * size[1],
            alpha: 0.6,
        };
        self.throw(at, flight, (sprite, anchor, cloud));
    }

    /// A board that turns over in the air and stays where it falls.
    fn splinter(&mut self, at: Pos, way: Vec2) {
        let rise = self.lot(70.0, 175.0);
        let flies_for = 2.0 * rise / GRAVITY;
        // None of them goes through a wall.
        let lands = self.ground.slide(at.tile, way * flies_for, false);
        let lies_for = self.lot(6.0, 9.0);
        let flight = Particle {
            drift: (lands - at.tile) / flies_for,
            rise,
            gravity: GRAVITY,
            left: lies_for,
        };
        let kind = self.rng.u8(0..SPLINTERS);
        let board = self.art.sprite(Look::Mine(Mine::Splinter(kind)));
        let what = (
            board,
            Splinter(kind),
            Settles(0.0),
            Vanishes::after(lies_for),
        );
        self.throw(at, flight, what);
    }
}

pub fn show(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    (run, own, ground): (Res<Run>, Res<Own>, Res<Ground>),
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<CueAt>,
    mut wagon: Query<(Entity, &mut Wagon, &mut Pos, &mut Sprite, &mut Anchor)>,
    mut lanterns: Query<(&mut Swings, &mut Pos), Without<Wagon>>,
    mut beams: Query<&mut Pos, (With<Beam>, Without<Wagon>, Without<Swings>)>,
    mut gleams: Query<(Entity, &mut Gleam, &mut Sprite), Without<Wagon>>,
    mut splinters: Query<
        (&Splinter, &Particle, &Pos, &mut Sprite, &mut Anchor),
        (
            Without<Wagon>,
            Without<Gleam>,
            Without<Swings>,
            Without<Beam>,
        ),
    >,
) {
    let dt = time.delta_secs();
    // Nothing new comes while the world stands still, or it would pile up.
    if dt == 0.0 || run.journey != Journey::Docked(Stop::Pit) {
        return;
    }
    let Ok((entity, mut wagon, mut at, mut sprite, mut anchor)) = wagon.single_mut() else {
        return;
    };
    wagon.steps += 1;
    let steps = wagon.steps;
    let mut bits = Bits {
        commands: &mut commands,
        art: &art,
        ground: &ground,
        rng: fastrand::Rng::with_seed(u64::from(steps)),
    };
    let nearness = |tile: Vec2| (1.0 - own.tile.distance(tile) / FELT_WITHIN).clamp(0.0, 1.0);
    // What shakes the props now: where it is, which way it goes, and how hard.
    let mut quake = None;
    let mut look = None;
    match run.cart {
        Cart::Rolling { to, seconds, .. } if seconds < 0.0 => {
            let since = HISS + seconds;
            if wagon.to.is_none() {
                wagon.to = Some(to);
                cues.write(Cue::BoilerVents.at(NOZZLE));
                cues.write(Cue::IceBreaks.at(FACE));
            }
            let strains = (since / HISS).clamp(0.0, 1.0);
            let shiver = |often: f32| (since * often).sin();
            at.tile = FACE + Vec2::new(shiver(83.0), 0.0) * 0.05 * strains;
            at.height = (shiver(97.0) * 1.7 * strains).round().max(0.0);
            effects.jolt(1.6 * strains * nearness(FACE));
            if steps.is_multiple_of(2) {
                let way = BLOWS * bits.lot(1.4, 2.6) + bits.any_way() * 0.25;
                let size = [8.0, 30.0 + 18.0 * strains];
                bits.cloud(Pos::at(NOZZLE, 13.0), way, 9.0, STEAM, 0.75, size);
            }
            if steps.is_multiple_of(9) {
                let rolls = Vec2::NEG_X * bits.lot(0.5, 1.6) + bits.any_way() * 0.3;
                let from = Pos::at(FACE + Vec2::new(0.9, 0.2), 2.0);
                bits.cloud(from, rolls, 4.0, STEAM, 1.1, [12.0, 38.0]);
            }
            if steps.is_multiple_of(24) {
                cues.write(Cue::Lurch.at(FACE));
            }
            bare_the_rails(&mut bits, &mut wagon, to, since);
            // The last bit of rime jumps off all along the way.
            let far = bits.lot(0.0, wagon.bare.1);
            shake_off(&mut bits, to, far);
        }
        Cart::Rolling { to, seconds, .. } => {
            let cart = to.ride(seconds);
            let (tile, way) = (cart.tile, cart.way);
            let before = std::mem::replace(&mut wagon.gone, cart.gone);
            if before == 0.0 {
                // The brake lets go, and all the steam behind it.
                cues.write(Cue::Uncoupled.at(FACE));
                effects.kick += project(Vec2::NEG_X, 0.0).normalize() * 5.0 * nearness(FACE);
                for _ in 0..14 {
                    let way = Vec2::X * bits.lot(-0.6, 1.2) + bits.any_way() * 0.8;
                    let from = Pos::at(FACE + Vec2::X * 0.9, 6.0);
                    let rise = bits.lot(6.0, 26.0);
                    bits.cloud(from, way, rise, STEAM, 1.3, [16.0, 54.0]);
                }
            }
            (at.tile, at.height) = (tile, 0.0);
            // Fast over the joints it hops.
            let hops = cart.speed > 3.0 && cart.gone % 1.0 < 0.3;
            at.height = if hops { 1.0 } else { 0.0 };
            let turned = (way.y.max(0.0).asin() / std::f32::consts::FRAC_PI_2).clamp(0.0, 1.0);
            look = Some(Mine::Cart((turned * f32::from(TURNS)).round() as u8));
            let is_bending = turned > 0.03 && turned < 0.97;
            let is_braking = to == Track::Home && cart.speed < 9.0 && cart.gone > 9.0;
            let speed = cart.speed / super::FASTEST;
            effects.jolt((0.6 + 3.0 * speed) * nearness(tile));
            let passed = |every: f32| (cart.gone / every).floor() > (before / every).floor();
            if passed(0.4) {
                let away = -way * bits.lot(0.1, 0.8) + bits.any_way() * 0.25;
                let from = Pos::at(tile - way * 0.95, bits.lot(5.0, 12.0));
                bits.cloud(from, away, 13.0, STEAM, 1.15, [13.0, 40.0]);
            }
            let sparks = match (is_bending || is_braking, passed(0.25)) {
                (true, _) => 5,
                (_, true) if cart.speed > 3.5 => 3,
                _ => 0,
            };
            for index in 0..sparks {
                // On the outer rail in a bend.
                let outer = if is_bending || index % 2 == 0 {
                    0.3
                } else {
                    -0.3
                };
                let wheel = way * bits.lot(-0.6, 0.6) + way.perp() * outer;
                bits.spark(Pos::at(tile + wheel, 2.0), -way + way.perp() * outer * 2.0);
            }
            if is_bending && steps.is_multiple_of(5) {
                flash(bits.commands, Pos::at(tile, 0.0), AMBER, 90.0, 1.5, 0.12);
            }
            if passed(if is_bending { 0.2 } else { 0.55 }) {
                let throw = way * cart.speed * 0.35 + bits.any_way() * 0.9;
                let throw = if is_bending {
                    throw - way.perp()
                } else {
                    throw
                };
                let rise = bits.lot(40.0, 95.0);
                bits.crumb(Pos::at(tile, 26.0), throw, rise, CRUMBS, 4.0);
            }
            if passed(1.7) {
                cues.write(Cue::Lurch.at(tile));
            }
            if is_bending && passed(0.8) {
                cues.write(Cue::ScrapesGlass.at(tile));
            }
            if passed(0.5) && ground.indoors.contains(&tile.floor().as_ivec2()) {
                let from = Pos::at(tile + bits.any_way() * 0.8, 50.0);
                bits.crumb(from, Vec2::ZERO, 0.0, DUST, 1.4);
            }
            quake = Some((tile, way, cart.speed));
            if !ground.indoors.contains(&tile.floor().as_ivec2()) {
                // Out of the hill everybody sees it.
                bits.commands
                    .entity(entity)
                    .remove::<UnderTheHill>()
                    .insert(Visibility::Visible);
            }
        }
        _ => {
            let Some(to) = wagon.to else {
                swing(dt, None, &mut lanterns, &mut beams, steps);
                return;
            };
            let before = wagon.since;
            wagon.since += dt;
            wagon.gone = f32::MAX;
            match to {
                Track::Home if before == 0.0 => {
                    at.tile = PLATFORM;
                    at.height = 0.0;
                    look = Some(Mine::Empty);
                    tip_out(&mut bits);
                    effects.jolt(4.0 * nearness(PLATFORM));
                    cues.write(Cue::DoorGives.at(PLATFORM));
                }
                Track::Home => {}
                Track::Spur => {
                    if before == 0.0 {
                        let near = nearness(BARRIER);
                        burst(&mut bits);
                        effects.kick += project(Vec2::Y, 0.0).normalize() * 12.0 * near;
                        effects.jolt(10.0 * near);
                        for cue in [Cue::Breaks, Cue::Collapse, Cue::Boom] {
                            cues.write(cue.at(BARRIER));
                        }
                        quake = Some((BARRIER, Vec2::Y, 26.0));
                    }
                    if !wagon.is_done {
                        let share = (wagon.since / TUMBLES_FOR).min(1.0);
                        let (tile, height) = falls_over(share);
                        (at.tile, at.height) = (tile, height);
                        let step = (share * f32::from(TUMBLES)) as u8;
                        look = Some(Mine::Tumbling(step.min(TUMBLES - 1)));
                        if steps.is_multiple_of(2) {
                            bits.spark(Pos::at(tile, 4.0), Vec2::NEG_Y);
                            let throw = Vec2::new(0.8, 1.2) + bits.any_way() * 1.4;
                            let rise = bits.lot(40.0, 110.0);
                            bits.crumb(Pos::at(tile, 20.0), throw, rise, CRUMBS, 5.0);
                        }
                        if share == 1.0 {
                            wagon.is_done = true;
                            look = Some(Mine::Wreck);
                            (at.tile, at.height) = (WRECK, 0.0);
                            come_to_rest(&mut bits);
                            // Its lamp still burns, but not well.
                            let lamp = Glow::new(LAMP, 96.0, 0.95).lifted(24.0).flickers(0.25);
                            bits.commands.entity(entity).insert(lamp);
                            effects.jolt(7.0 * nearness(WRECK));
                            cues.write(Cue::HitsIron.at(WRECK));
                            cues.write(Cue::DoorGives.at(WRECK));
                            quake = Some((WRECK, Vec2::NEG_X, 14.0));
                        }
                    } else if wagon.since < 3.2 && steps.is_multiple_of(14) {
                        // Dust still comes down from the roof.
                        let from = bits.any_way() * bits.lot(0.0, 1.3);
                        let from = Pos::at(BARRIER + from, 50.0);
                        bits.crumb(from, Vec2::ZERO, 0.0, DUST, 1.5);
                    }
                }
            }
        }
    }
    if let Some(piece) = look {
        art.repaint(Look::Mine(piece), Color::WHITE, &mut sprite, &mut anchor);
    }
    swing(dt, quake, &mut lanterns, &mut beams, steps);
    cool_rails(&mut commands, dt, wagon.gone, &mut gleams);
    for (splinter, flight, pos, mut sprite, mut anchor) in &mut splinters {
        let is_flying = pos.height > 0.0 || flight.rise > 0.0;
        let turned = if is_flying {
            (flight.left * 14.0) as u8 % 4
        } else {
            splinter.0 % 2 * 2
        };
        let look = Look::Mine(Mine::Splinter(splinter.0 / 4 * 4 + turned));
        // It gets thinner before it is gone.
        let color = sprite.color;
        art.repaint(look, color, &mut sprite, &mut anchor);
    }
}

/// How far it has got from the boards to the wall: first straight on, and then over to the side.
fn falls_over(share: f32) -> (Vec2, f32) {
    let slows = 1.0 - (1.0 - share) * (1.0 - share);
    let aside = ((slows - 0.45) / 0.55).clamp(0.0, 1.0);
    let tile = Vec2::new(
        IMPACT.x.lerp(WRECK.x, aside * aside),
        IMPACT.y.lerp(WRECK.y, slows),
    );
    (tile, (share * (1.0 - share) * 4.0 * 11.0).round())
}

/// The rime comes off the rails to the end that has been chosen, piece by piece from the cart on.
fn bare_the_rails(bits: &mut Bits, wagon: &mut Wagon, to: Track, since: f32) {
    let front = to.length() * (since / BARES).min(1.0);
    let color = if to == Track::Spur { AMBER } else { BLUE };
    while wagon.bare.1 < front {
        let (count, from) = wagon.bare;
        let (tile, way) = to.at(from + 0.01);
        let is_bend = to.at(from + 0.5).1.abs().min_element() > 0.1;
        let (piece, place, long) = match (is_bend, way.x.abs() > 0.5) {
            (true, true) => (2, tile + Vec2::NEG_X * TURN, TURN * super::FRAC_PI_2),
            (true, false) => (3, tile + Vec2::Y * TURN, TURN * super::FRAC_PI_2),
            (false, true) => (0, tile + way * 0.5, 1.0),
            (false, false) => (1, tile + way * 0.5, 1.0),
        };
        let (mut sprite, anchor) = bits.art.sprite(Look::Mine(Mine::Gleam(piece)));
        sprite.color = Color::BLACK;
        let mut gleam = bits.commands.spawn((
            AtStop,
            Pos::at(place, 0.0),
            Layer::Ground,
            Nudge(-20.0),
            Gleam {
                from,
                color,
                since: 0.0,
                passed: None,
            },
            sprite,
            anchor,
        ));
        if bits.ground.indoors.contains(&tile.floor().as_ivec2()) {
            gleam.insert(UnderTheHill);
        }
        for step in 0..6 {
            shake_off(bits, to, from + step as f32 * long / 6.0);
        }
        wagon.bare = (count + 1, from + long);
    }
}

/// Rime that jumps off both rails there.
fn shake_off(bits: &mut Bits, to: Track, far: f32) {
    let (tile, way) = to.at(far);
    for side in [-0.28, 0.28] {
        let throw = bits.any_way() * 0.35;
        let rise = bits.lot(35.0, 80.0);
        let flight = Particle {
            drift: throw,
            rise,
            gravity: GRAVITY,
            left: 2.0 * rise / GRAVITY + 0.1,
        };
        let size = 1.0 + f32::from(bits.rng.u8(0..2));
        let dot = speck(bits.art, RIME, size);
        bits.throw(Pos::at(tile + way.perp() * side, 1.0), flight, dot);
    }
}

fn cool_rails(
    commands: &mut Commands,
    dt: f32,
    gone: f32,
    gleams: &mut Query<(Entity, &mut Gleam, &mut Sprite), Without<Wagon>>,
) {
    /// Seconds for which the steel is hot behind the wheels.
    const COOLS: f32 = 0.7;
    for (entity, mut gleam, mut sprite) in gleams {
        gleam.since += dt;
        if gleam.passed.is_none() && gone > gleam.from + 0.5 {
            gleam.passed = Some(0.0);
        }
        let (color, power) = match &mut gleam.passed {
            Some(passed) => {
                *passed += dt;
                (AMBER, 1.6 * (1.0 - *passed / COOLS))
            }
            // Bright when the rime comes off, and then just bare.
            None => (gleam.color, 0.55 + 1.1 * (1.0 - gleam.since / 0.3).max(0.0)),
        };
        if power <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // In steps, because each new colour is a new material for the graphics card.
        let power = (power * 6.0).ceil() / 6.0;
        let wanted = Color::from(LinearRgba::from_vec3(color * power));
        if sprite.color != wanted {
            sprite.color = wanted;
        }
    }
}

/// The boards give way.
fn burst(bits: &mut Bits) {
    for index in 0..22 {
        // Most of them fly on into the bay, and some come back.
        let ahead = if index % 5 == 0 {
            bits.lot(-3.2, -1.2)
        } else {
            bits.lot(1.5, 5.5)
        };
        let way = Vec2::new(bits.lot(-2.4, 2.4), ahead);
        let from = BARRIER + Vec2::new(bits.lot(-0.3, 0.3), 0.0);
        let height = bits.lot(4.0, 26.0);
        bits.splinter(Pos::at(from, height), way);
    }
    let wood = Color::srgb(0.75, 0.55, 0.32);
    for _ in 0..34 {
        let way = Vec2::Y * bits.lot(-1.0, 3.0) + bits.any_way() * 1.6;
        let from = Pos::at(BARRIER, bits.lot(4.0, 26.0));
        let rise = bits.lot(30.0, 150.0);
        let lies_for = bits.lot(2.6, 5.0);
        bits.crumb(from, way, rise, wood, lies_for);
    }
    for _ in 0..16 {
        let way = Vec2::Y * bits.lot(-0.5, 0.9) + bits.any_way() * bits.lot(0.2, 1.0);
        let from = Pos::at(BARRIER + bits.any_way() * 0.4, bits.lot(0.0, 22.0));
        let (rise, seconds) = (bits.lot(-3.0, 12.0), bits.lot(1.1, 2.8));
        bits.cloud(from, way, rise, DUST, seconds, [18.0, 58.0]);
    }
    for _ in 0..26 {
        let height = bits.lot(4.0, 18.0);
        bits.spark(Pos::at(BARRIER - Vec2::Y * 0.2, height), Vec2::NEG_Y);
    }
    let at = Pos::at(BARRIER, 0.0);
    ring(bits.commands, bits.art, at, Layer::NearSide, DUST, 2.0);
    flash(bits.commands, at, AMBER, 150.0, 2.6, 0.3);
}

fn come_to_rest(bits: &mut Bits) {
    for _ in 0..8 {
        let way = bits.any_way() * bits.lot(0.3, 1.0);
        let seconds = bits.lot(1.0, 2.4);
        bits.cloud(Pos::at(WRECK, 4.0), way, 5.0, DUST, seconds, [16.0, 46.0]);
    }
    for _ in 0..16 {
        bits.spark(Pos::at(WRECK + Vec2::X * 0.4, 8.0), Vec2::X);
        let way = Vec2::X * bits.lot(0.2, 2.2) + bits.any_way() * 0.8;
        let rise = bits.lot(20.0, 80.0);
        bits.crumb(Pos::at(WRECK, 14.0), way, rise, CRUMBS, 6.0);
    }
    // These stay.
    for (piece, tile) in [
        (Mine::FallenBoards, BARRIER + Vec2::Y * 0.35),
        (Mine::SpiltCoal, WRECK + Vec2::new(0.95, 0.1)),
    ] {
        let sprite = bits.art.sprite(Look::Mine(piece));
        let at = Pos::at(tile, 0.0);
        bits.commands
            .spawn((AtStop, UnderTheHill, at, Layer::Ground, sprite));
    }
}

/// The coal goes on when the cart stands, over the edge of the platform.
fn tip_out(bits: &mut Bits) {
    for _ in 0..40 {
        let way = Vec2::NEG_X * bits.lot(1.0, 3.4) + bits.any_way() * 0.6;
        let from = Pos::at(PLATFORM + bits.any_way() * 0.4, 24.0);
        let (rise, lies_for) = (bits.lot(30.0, 110.0), bits.lot(1.0, 3.6));
        bits.crumb(from, way, rise, CRUMBS, lies_for);
    }
    for _ in 0..8 {
        let way = Vec2::NEG_X * bits.lot(0.0, 1.0) + bits.any_way() * 0.4;
        let from = Pos::at(PLATFORM, 14.0);
        bits.cloud(from, way, 8.0, DUST, 1.3, [12.0, 36.0]);
    }
}

/// Lanterns and beams feel the cart when it goes by.
fn swing(
    dt: f32,
    quake: Option<(Vec2, Vec2, f32)>,
    lanterns: &mut Query<(&mut Swings, &mut Pos), Without<Wagon>>,
    beams: &mut Query<&mut Pos, (With<Beam>, Without<Wagon>, Without<Swings>)>,
    steps: u32,
) {
    /// How fast it swings back, how soon it hangs still, and how far it can get, in tiles.
    const PULLS_BACK: f32 = 42.0;
    const CALMS: f32 = 1.1;
    const FARTHEST: f32 = 0.34;
    for (mut swings, mut pos) in lanterns {
        if let Some((tile, way, force)) = quake {
            let near = (1.0 - pos.tile.distance(tile) / 2.4).max(0.0);
            swings.speed += way * near * force * 0.05;
        }
        if swings.out == Vec2::ZERO && swings.speed == Vec2::ZERO {
            continue;
        }
        let before = swings.out;
        let pull = -before * PULLS_BACK - swings.speed * CALMS;
        swings.speed += pull * dt;
        swings.out = (before + swings.speed * dt).clamp_length_max(FARTHEST);
        if swings.out.length() < 0.004 && swings.speed.length() < 0.02 {
            (swings.out, swings.speed) = default();
        }
        pos.tile += swings.out - before;
    }
    for mut pos in beams {
        let shakes = quake.is_some_and(|(tile, _, force)| {
            force > 3.0 && pos.tile.distance(tile) < 3.4 && steps % 4 < 2
        });
        let height = if shakes { 1.0 } else { 0.0 };
        if pos.height != height {
            pos.height = height;
        }
    }
}
