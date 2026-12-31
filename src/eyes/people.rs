//! Moves the bodies of people and creatures. The rules say what somebody does and which way they look, and
//! here arms, legs and heads go to where that takes them.

mod works;

mod woods;

use bevy::{ecs::system::SystemParam, platform::collections::HashMap, prelude::*};

use super::{
    Gaze, eased,
    hands::{OwnHands, Sight},
    in_space,
    stage::{Baking, Coat, Copies, Hands, Kind, OnStage, Solid, Workshop},
};
use crate::{
    art::{
        arsenal::HELD,
        bodies::{Bones, Limbs, Whose, hats::hat, limbs, piece},
        creatures::{Act, Creature, Creatures, Guise},
        figures::{Legs, Pose, TWO_STEPS},
        raster::Shell,
        wears::cape,
    },
    bodies::Falling,
    body::Stance,
    controls::Controls,
    effects::{Effects, Met, STRUCK},
    iso::{Layer, Pos},
    own::Own,
    party::Party,
    player::Player,
    ride::{Late, Ride},
    run::Run,
    strangers::Stranger,
    trophies::{Outfit, Wear},
    wardrobe::Skin,
};

/// Pixels of model space to a tile.
const TILE: f32 = 16.0;
/// How far a foot gets ahead of the hips, in pixels. Long legs swing less for that than short ones.
const STRIDE: f32 = 9.4;
/// The number of what somebody has earned among their parts, behind the last one of the body.
const WORN: usize = 40;

/// The parts of somebody, ready to be set up.
type Body = Limbs<Option<Solid>>;

impl Body {
    /// Legs, trunk, head, and then each arm from the shoulder on.
    fn parts(&self) -> [&Option<Solid>; 8] {
        let [left_leg, right_leg] = &self.legs;
        let [left_upper, right_upper] = &self.upper_arms;
        let [left_fore, right_fore] = &self.forearms;
        [
            left_leg,
            right_leg,
            &self.trunk,
            &self.head,
            left_upper,
            left_fore,
            right_upper,
            right_fore,
        ]
    }
}

/// What the parts of a body do in one moment. Places are in pixels from between the feet: ahead, up and to
/// the right.
#[derive(Clone, Copy, Debug)]
struct Posture {
    /// Forward, to the right, and how far the hips go down.
    lean: f32,
    twist: f32,
    sink: f32,
    /// How far the hips are ahead of the feet.
    ahead: f32,
    /// The head, down, and to its right shoulder.
    nod: f32,
    tilt: f32,
    /// Where the left and the right hand want to be.
    hands: [Vec3; 2],
    /// Where the thing in the right hand points.
    tool: Vec3,
}

impl Posture {
    /// Both hands at the same place on their sides.
    fn even(lean: f32, ahead: f32, up: f32, aside: f32) -> Self {
        Self {
            lean,
            twist: 0.0,
            sink: 0.0,
            ahead: 0.0,
            nod: 0.0,
            tilt: 0.0,
            hands: [Vec3::new(ahead, up, -aside), Vec3::new(ahead, up, aside)],
            tool: Vec3::new(1.0, -0.35, 0.0),
        }
    }

    fn towards(self, other: Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Self {
            lean: mix(self.lean, other.lean),
            twist: mix(self.twist, other.twist),
            sink: mix(self.sink, other.sink),
            ahead: mix(self.ahead, other.ahead),
            nod: mix(self.nod, other.nod),
            tilt: mix(self.tilt, other.tilt),
            hands: [0, 1].map(|hand| self.hands[hand].lerp(other.hands[hand], share)),
            tool: self.tool.lerp(other.tool, share),
        }
    }
}

/// How somebody stands in this frame, on the way to where the rules want them.
#[derive(Clone, Copy)]
struct Life {
    posture: Posture,
    /// Where the body and the legs are turned, around the upright axis.
    yaw: f32,
    legs_yaw: f32,
    /// How far through two steps the feet are, in turns, and how much of a step they take now.
    gait: f32,
    strides: f32,
    /// How far they have fallen over, 0 to 1.
    fallen: f32,
    tile: Vec2,
    is_seen: bool,
    /// Seconds since they came.
    age: f32,
    hit: Hit,
}

/// What the last blow does to a body. The flat picture shows one other frame for it and moves that by a few
/// pixels, which is not enough for a body that is as large as oneself.
#[derive(Clone, Copy, Default)]
struct Hit {
    /// How far it is thrown over, and which way. Goes down on its own.
    thrown: Vec2,
    /// What the rules said about it before.
    jerked: f32,
    /// How much it glows, 0 to 1.
    heat: f32,
}

impl Hit {
    /// For each second.
    const RECOVERS: f32 = 6.5;
    const COOLS: f32 = 7.0;

    /// Says whether it has just been hit.
    fn go_on(&mut self, jerks: Vec2, heat: f32, dt: f32) -> bool {
        let is_new = jerks.length() > self.jerked + 0.01;
        self.jerked = jerks.length();
        self.thrown *= (-Self::RECOVERS * dt).exp();
        self.heat = (self.heat - Self::COOLS * dt).max(0.0);
        if is_new {
            self.thrown = (self.thrown * 0.5 + jerks).clamp_length_max(1.5);
            self.heat = self.heat.max(heat);
        }
        is_new
    }

    /// Whoever is hit bends over the blow: the body goes, and the head follows late.
    fn bends(self, posture: Posture, yaw: f32) -> Posture {
        let (sin, cos) = yaw.sin_cos();
        // The way it looks is x here, and its right side z.
        let back = -(self.thrown.x * cos - self.thrown.y * sin);
        let aside = self.thrown.x * sin + self.thrown.y * cos;
        Posture {
            lean: posture.lean - back * 0.5,
            twist: posture.twist + aside * 0.7,
            sink: posture.sink + self.thrown.length() * 1.6,
            nod: posture.nod - back * 0.45,
            tilt: posture.tilt + aside * 0.6,
            ..posture
        }
    }
}

/// Tiles by which a body jerks back.
const JERKS_BACK: f32 = 0.2;

/// What the rules say about somebody.
struct Wanted {
    posture: Posture,
    facing: f32,
    legs: f32,
    walks: bool,
    is_backwards: bool,
    is_down: bool,
}

/// The turn around the upright axis after which something that looks along x looks this way.
pub(super) fn yaw_of(way: Vec2) -> f32 {
    (-way.y).atan2(way.x)
}

pub(super) fn eighth(direction: u8) -> f32 {
    yaw_of(Vec2::from_angle(
        f32::from(direction) * std::f32::consts::FRAC_PI_4,
    ))
}

/// The shorter way round from one turn to another.
fn turn_between(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

impl Life {
    fn new(wanted: &Wanted, at: Vec3) -> Self {
        Self {
            posture: wanted.posture,
            yaw: wanted.facing,
            legs_yaw: wanted.legs,
            gait: 0.0,
            strides: 0.0,
            fallen: f32::from(wanted.is_down),
            tile: at.xz(),
            is_seen: true,
            age: 0.0,
            hit: default(),
        }
    }

    fn go_on(&mut self, wanted: &Wanted, at: Vec3, dt: f32) {
        self.posture = self.posture.towards(wanted.posture, eased(24.0, dt));
        self.yaw += turn_between(self.yaw, wanted.facing) * eased(28.0, dt);
        self.legs_yaw += turn_between(self.legs_yaw, wanted.legs) * eased(14.0, dt);
        let gone = at.xz().distance(self.tile).min(0.6);
        self.tile = at.xz();
        let back = if wanted.is_backwards { -1.0 } else { 1.0 };
        if wanted.walks {
            self.gait = (self.gait + back * gone / TWO_STEPS).rem_euclid(1.0);
        }
        let strides = f32::from(wanted.walks);
        self.strides += (strides - self.strides) * eased(12.0, dt);
        let falls = if wanted.is_down { 3.4 * dt } else { -3.0 * dt };
        self.fallen = (self.fallen + falls).clamp(0.0, 1.0);
        self.is_seen = true;
        self.age += dt;
    }
}

/// Everybody who is there.
#[derive(Default)]
pub struct Bodies {
    bodies: HashMap<Whose, Baking<Limbs<Shell>, Body>>,
    /// Somebody could not be shown yet in this frame.
    is_missing: bool,
    /// What somebody has earned, made to fit them.
    worn: HashMap<(Skin, Wear), Baking<Shell, Solid>>,
    lives: HashMap<Entity, Life>,
    pieces: Vec<Option<Solid>>,
}

#[derive(SystemParam)]
pub struct Crowd<'w, 's> {
    time: Res<'w, Time>,
    own: Res<'w, Own>,
    party: Res<'w, Party>,
    creatures: Res<'w, Creatures>,
    effects: Res<'w, Effects>,
    met: MessageReader<'w, 's, Met>,
    gaze: Res<'w, Gaze>,
    workshop: Workshop<'w>,
    controls: Res<'w, Controls>,
    all: Local<'s, Bodies>,
    pub own_hands: Local<'s, OwnHands>,
    strangers: Query<'w, 's, &'static Stranger>,
    falling: Query<'w, 's, &'static Falling>,
    people: Query<
        'w,
        's,
        (
            Entity,
            &'static Stance,
            &'static Pos,
            &'static Layer,
            Has<Late>,
            &'static Visibility,
            Option<&'static Player>,
        ),
        Without<OnStage>,
    >,
}

/// Seconds.
const COMES_OUT_OF_THE_HAZE: f32 = 0.8;
/// Tiles from the eyes at which one would look at somebody from inside.
const TOO_CLOSE: f32 = 0.45;

impl Crowd<'_, '_> {
    /// Whoever has a stance, with what they hold.
    pub fn show_people(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        camera: &Transform,
        (run, ride): (&Run, &Ride),
        is_watched: bool,
    ) {
        let bodies = &mut *self.all;
        for (entity, stance, pos, layer, is_late, visibility, player) in &self.people {
            let other = self.strangers.get(entity).ok();
            // From above one does not see into a house, and here its walls are in the way.
            if *visibility == Visibility::Hidden && other.is_none() {
                continue;
            }
            let at = in_space(pos.tile, pos.height + ride.lift(*layer, is_late));
            // The camera is in this head.
            let is_own = player.is_some_and(|player| player.who == self.own.player.who);
            if is_own && !is_watched {
                // Shots meet things as well, but farther away than the bar gets.
                let mine = |met: &&Met| {
                    met.by == Some(self.own.player.who) && met.at.tile.distance(pos.tile) < 2.6
                };
                let gives_way = (self.met.read().filter(mine))
                    .map(|met| met.is_alive || met.is_over)
                    .reduce(|one, other| one || other);
                let sight = Sight {
                    bounces: gives_way == Some(false),
                    camera,
                    gaze: &self.gaze,
                    run,
                    player: &self.own.player,
                    target: &self.own.target,
                    controls: &self.controls,
                    effects: &self.effects,
                    skin: stance.skin,
                    trim: self.own.trim,
                    color: stance.color,
                    is_down: stance.is_dead,
                    seconds: self.time.elapsed_secs(),
                    dt: self.time.delta_secs().min(0.05),
                };
                (self.own_hands).show(copies, hands, entity, &sight, &mut self.workshop);
                continue;
            }
            // In a narrow car people go through each other.
            let is_inside_me = at.xz().distance(self.gaze.eyes.xz()) < TOO_CLOSE;
            if is_inside_me && !is_watched {
                continue;
            }
            let facing = match (player, other) {
                (Some(player), _) => yaw_of(player.facing),
                (_, Some(other)) => yaw_of(other.facing),
                _ => eighth(stance.facing),
            };
            let wanted = Wanted {
                posture: posture_of(stance, self.time.elapsed_secs()),
                facing,
                legs: match (stance.way + 8 - stance.facing) % 8 {
                    // The legs go along with the body, and the eighths are only for the flat picture.
                    0 => facing,
                    _ => eighth(stance.way),
                },
                walks: matches!(stance.legs, Legs::Walk(_)),
                is_backwards: player.is_some_and(|it| it.feet.dot(it.facing) < -0.35),
                is_down: stance.is_dead,
            };
            let (color, heat) = flushed(stance.color.to_linear());
            let whose = Whose::Person(stance.skin, stance.guise);
            let falling = self.falling.get(entity).ok();
            let jerks = jerks_of(other, falling);
            let dt = seconds_of(&self.time, &self.effects);
            let life = bodies.live(entity, &wanted, at, (jerks, heat), dt);
            let coat = Coat {
                // Those who are no strangers glow as long as the rules say.
                heat: match other.is_some() || falling.is_some() {
                    true => life.hit.heat,
                    false => heat,
                },
                ..Coat::new(color, Kind::Person)
            };
            let outfit = player.map_or(Outfit::default(), |it| self.party.wear(it.who));
            let worn = [outfit.cape, outfit.hat]
                .map(|wear| bodies.worn(stance.skin, wear?, &mut self.workshop));
            let Some(body) = bodies.body(whose, &mut self.workshop) else {
                continue;
            };
            let held = life.set_up(copies, hands, entity, body, worn, (at, 1.0), coat);
            if let Some(tool) = stance.tool.filter(|_| !stance.is_dead) {
                let gun = player.and_then(|player| run.person(player.who)?.gun());
                let held = (tool, gun, held.with_scale(Vec3::splat(HELD)));
                (self.own_hands).show_tool(copies, hands, entity, held, coat, &mut self.workshop);
            }
        }
    }

    /// A creature, by the frame that the flat picture shows.
    pub fn show_beast(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        (who, frame, direction): (Creature, u8, u8),
        at: Vec3,
        coat: Coat,
    ) {
        if who == Creature::Remains {
            if let Some(solid) = self.all.piece(frame, &mut self.workshop) {
                let turn = Quat::from_rotation_y(entity.index_u32() as f32);
                let place = Transform::from_translation(at).with_rotation(turn);
                copies.show(hands, (entity, 0), solid, place, coat);
            }
            return;
        }
        let (act, share) = self.creatures.act_of(who, frame);
        let other = self.strangers.get(entity).ok();
        if other.is_some_and(|other| other.is_under()) {
            return;
        }
        let facing = match other {
            Some(other) => yaw_of(other.facing),
            // There is only one picture of a prisoner. Here they look over to the other train.
            None if who == Creature::Passenger => yaw_of(Vec2::NEG_X),
            None => eighth(direction),
        };
        let wanted = Wanted {
            posture: posture_of_beast(who, act, share, self.time.elapsed_secs()),
            facing,
            legs: facing,
            walks: matches!(act, Act::Walk | Act::Rush),
            is_backwards: false,
            // Whoever has no legs cannot fall over.
            is_down: !matches!(who, Creature::Crawler | Creature::Burrower | Creature::Maw)
                && (act == Act::Dead || act == Act::Die && share > 0.3),
        };
        let jerks = jerks_of(other, self.falling.get(entity).ok());
        let dt = seconds_of(&self.time, &self.effects);
        let life = (self.all).live(entity, &wanted, at, (jerks, coat.heat), dt);
        // They come from beyond the edge of the flat picture, and here one looks farther than that.
        let mut coat = coat;
        // Whoever breaks out of the snow is there at once.
        if !other.is_some_and(Stranger::is_performing) {
            coat.color.alpha *= (life.age / COMES_OUT_OF_THE_HAZE).min(1.0);
        }
        // It glows a little while a blow would throw it off its feet.
        let glows = if other.is_some_and(Stranger::is_open) {
            0.45
        } else {
            0.0
        };
        coat.heat = life.hit.heat.max(glows);
        if let Some(body) = self.all.body(Whose::Beast(who), &mut self.workshop) {
            let size = if who.is_a_boss() { 1.0 } else { fits(body) };
            life.set_up(copies, hands, entity, body, [None, None], (at, size), coat);
        }
    }

    /// Somebody who froze in this pose.
    pub fn show_iced(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        (skin, pose, direction): (Skin, Pose, u8),
        at: Vec3,
        coat: Coat,
    ) {
        let facing = eighth(direction);
        let stance = Stance {
            pose,
            ..Stance::of(skin)
        };
        let wanted = Wanted {
            posture: posture_of(&stance, 0.0),
            facing,
            legs: facing,
            walks: false,
            is_backwards: false,
            is_down: false,
        };
        let life = (self.all).live(entity, &wanted, at, (Vec2::ZERO, 0.0), 0.0);
        if let Some(body) = self.all.body(Whose::Iced(skin), &mut self.workshop) {
            life.set_up(copies, hands, entity, body, [None, None], (at, 1.0), coat);
        }
    }

    /// Somebody who lies there and is only a picture to the rules.
    pub fn show_dead(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        (skin, guise, direction): (Skin, Option<Guise>, u8),
        at: Vec3,
        coat: Coat,
    ) {
        let facing = eighth(direction);
        let wanted = Wanted {
            posture: LIES,
            facing,
            legs: facing,
            walks: false,
            is_backwards: false,
            is_down: true,
        };
        let dt = seconds_of(&self.time, &self.effects);
        let life = (self.all).live(entity, &wanted, at, (Vec2::ZERO, 0.0), dt);
        let whose = Whose::Person(skin, guise);
        if let Some(body) = self.all.body(whose, &mut self.workshop) {
            life.set_up(copies, hands, entity, body, [None, None], (at, 1.0), coat);
        }
    }

    /// Forgets whoever was not there in this frame. Says whether all the others could be shown.
    pub fn forget(&mut self) -> bool {
        self.all
            .lives
            .retain(|_, life| std::mem::take(&mut life.is_seen));
        !std::mem::take(&mut self.all.is_missing)
    }
}

impl Bodies {
    fn live(
        &mut self,
        entity: Entity,
        wanted: &Wanted,
        at: Vec3,
        (jerks, heat): (Vec2, f32),
        dt: f32,
    ) -> Life {
        let life = self.lives.entry(entity);
        let life = life.or_insert_with(|| Life::new(wanted, at));
        if life.hit.go_on(jerks, heat, dt) {
            // It stands still in the next moment, and should do that as somebody who has been hit.
            life.posture = life.posture.towards(wanted.posture, 0.85);
        }
        life.go_on(wanted, at, dt);
        *life
    }

    fn body(&mut self, whose: Whose, workshop: &mut Workshop) -> Option<&Body> {
        let bake = move || Some(limbs(whose)?.map(|model| model.shell()));
        let baking = self.bodies.entry(whose);
        let baking = baking.or_insert_with(|| Baking::begin(bake));
        let body = baking.look(|shells| Some(shells.map(|shell| workshop.build(&shell))));
        self.is_missing |= body.is_none();
        body.flatten()
    }

    fn worn(&mut self, skin: Skin, wear: Wear, workshop: &mut Workshop) -> Option<Solid> {
        let baking = self.worn.entry((skin, wear));
        let baking = baking.or_insert_with(|| {
            Baking::begin(move || match wear {
                Wear::Cape(_) => cape(skin, wear),
                Wear::Hat(achievement) => Some(hat(skin, achievement)?.shell()),
            })
        });
        baking.look(|shell| workshop.build(&shell))?.cloned()
    }

    fn piece(&mut self, frame: u8, workshop: &mut Workshop) -> Option<&Solid> {
        if self.pieces.is_empty() {
            self.pieces = (0..3)
                .map(|it| workshop.build(&piece(it).shell()))
                .collect();
        }
        self.pieces.get(usize::from(frame))?.as_ref()
    }
}

/// Whoever is hit glows. The flat picture does that with a colour so bright that it burns out. From close by
/// that would be one red shape, so here the shader gets to know how hot it is instead.
pub fn flushed(color: LinearRgba) -> (LinearRgba, f32) {
    const HOT: f32 = 4.0;
    match color.red {
        ..HOT => (color.with_alpha(1.0), 0.0),
        red if red > LinearRgba::from(STRUCK).red => (LinearRgba::WHITE, 1.0),
        _ => (LinearRgba::WHITE, 0.8),
    }
}

/// The last blow counts for more, since nobody has to get up from it.
fn jerks_of(other: Option<&Stranger>, falling: Option<&Falling>) -> Vec2 {
    let last = falling.map_or(Vec2::ZERO, |body| body.jerks() * 1.5);
    other.map_or(last, Stranger::jerks)
}

/// While a blow holds the world still, the bodies stand still too.
fn seconds_of(time: &Time, effects: &Effects) -> f32 {
    match effects.freeze > 0 {
        true => 0.0,
        false => time.delta_secs().min(0.05),
    }
}

impl Life {
    /// Shows all parts, and returns where the right hand holds something.
    fn set_up(
        &self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        body: &Body,
        worn: [Option<Solid>; 2],
        (at, size): (Vec3, f32),
        coat: Coat,
    ) -> Transform {
        let bones = &body.bones;
        let parts = body.parts();
        let mut show = |part: usize, place: Transform| {
            let solid = match part.checked_sub(WORN) {
                Some(piece) => worn[piece].as_ref(),
                None => parts[part].as_ref(),
            };
            if let Some(solid) = solid {
                copies.show(hands, (entity, part as u8), solid, place, coat);
            }
        };
        let at = at + in_space(self.hit.thrown * JERKS_BACK, 0.0);
        let gait = self.gait * std::f32::consts::TAU;
        let strides = self.strides * (1.0 - self.fallen);
        let Posture {
            lean,
            twist,
            sink,
            ahead,
            nod,
            tilt,
            hands: reach,
            tool,
        } = self.hit.bends(self.posture, self.yaw);
        let place = |at: Vec3| Transform::from_translation(at / TILE);
        // They fall on their backs, and lie as high as they are thick.
        let down = self.fallen * self.fallen;
        let ground = Transform::from_translation(at + Vec3::Y * down * 6.0 / TILE)
            .with_scale(Vec3::splat(size));
        let falls = Quat::from_rotation_z(down * 1.5);
        let root = |yaw: f32| ground.with_rotation(Quat::from_rotation_y(yaw) * falls);

        // The body goes up and down twice in two steps.
        let bob = (gait * 2.0).cos().abs() * 1.3 * strides;
        let hip = Vec3::new(ahead, bones.hip - sink + bob, 0.0);
        let legs = root(self.legs_yaw);
        for (index, side) in [-1.0, 1.0].into_iter().enumerate() {
            let phase = gait + index as f32 * std::f32::consts::PI;
            let swing = phase.sin() * STRIDE / bones.hip * strides;
            let lift = phase.cos().max(0.0) * 2.4 * strides;
            // Whoever leans far over puts one foot behind the other.
            let stands = -side * lean.abs().min(1.0) * 0.28 * (1.0 - strides);
            let joint = hip + Vec3::new(0.0, lift - bob * 0.5, side * bones.hips);
            let turn = Quat::from_rotation_z(swing + stands);
            show(index, legs * place(joint).with_rotation(turn));
        }

        let stands = root(self.yaw);
        let sways = gait.sin() * 0.1 * strides;
        let leans = Quat::from_rotation_y(-twist - sways) * Quat::from_rotation_z(-lean);
        let trunk = stands * place(hip).with_rotation(leans);
        show(2, trunk);
        let [ahead, up] = bones.neck;
        // Tied at the neck. It hangs down even if they bend, and its hem stays behind when they walk.
        let lags = (-0.08 - 0.24 * strides) * (1.0 - self.fallen) + lean.clamp(-0.3, 0.3) * 0.5;
        let hangs =
            Quat::from_rotation_z(lags) * Quat::from_rotation_x(gait.sin() * 0.07 * strides);
        let tied = place(Vec3::new(ahead - 0.8, up - 1.6, 0.0)).with_rotation(hangs);
        show(WORN, trunk * tied);
        // The head looks ahead, whatever the body does.
        let looks = Quat::from_rotation_z(lean * 0.75 - nod)
            * Quat::from_rotation_y(twist * 0.8)
            * Quat::from_rotation_x(tilt);
        let neck = place(Vec3::new(ahead, up, 0.0)).with_rotation(looks);
        show(3, trunk * neck);
        show(WORN + 1, trunk * neck);

        let mut held = Transform::IDENTITY;
        for (index, side) in [-1.0, 1.0].into_iter().enumerate() {
            let [ahead, aside, up] = bones.shoulder;
            let shoulder = Vec3::new(ahead, up, side * aside);
            let shoulder = place(hip).with_rotation(leans) * (shoulder / TILE) * TILE;
            // The arms go against the legs.
            let swing = gait.sin() * side * strides;
            let is_free = index == 0 || tool.x.abs() < 0.99;
            let swing = if is_free { swing * 5.0 } else { 0.0 };
            let goal = reach[index] + Vec3::new(swing, swing.abs() * 0.2 + bob, 0.0);
            let elbow = elbow(shoulder, goal, side, bones);
            let hangs = |from: Vec3, to: Vec3| {
                let way = (to - from).normalize_or(Vec3::NEG_Y);
                stands * place(from).with_rotation(Quat::from_rotation_arc(Vec3::NEG_Y, way))
            };
            show(4 + index * 2, hangs(shoulder, elbow));
            show(5 + index * 2, hangs(elbow, goal));
            let way = (goal - elbow).normalize_or(Vec3::NEG_Y);
            let hand = elbow + way * bones.forearm;
            let points = Quat::from_rotation_arc(Vec3::X, tool.normalize_or(Vec3::X));
            held = stands * place(hand).with_rotation(points);
        }
        held
    }
}

/// The doors are this high, in pixels, and a little is left over the heads.
const DOORS: f32 = 46.0;

/// How much smaller a body has to be to get through them. From above nobody sees that some are taller.
fn fits(body: &Body) -> f32 {
    let top = |part: &Option<Solid>| part.as_ref().map_or(0.0, |part| part.bounds.1.y * TILE);
    let bones = &body.bones;
    let high = bones.hip + top(&body.trunk).max(bones.neck[1] + top(&body.head));
    (DOORS / high).min(1.0)
}

/// Where an arm bends so that its hand gets to a place, or as close as it can.
fn elbow(shoulder: Vec3, hand: Vec3, side: f32, bones: &Bones) -> Vec3 {
    let (upper, lower) = (bones.upper_arm, bones.forearm);
    let long = (upper + lower - 0.1).min(hand.distance(shoulder));
    let long = long.max((upper - lower).abs() + 0.1);
    let way = (hand - shoulder).normalize_or(Vec3::NEG_Y);
    let along = (upper * upper + long * long - lower * lower) / (2.0 * long);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let [ahead, up, away] = bones.elbow;
    let bend = Vec3::new(ahead, up, side * away);
    let bend = (bend - way * bend.dot(way)).normalize_or(Vec3::NEG_X);
    shoulder + way * along + bend * out
}

/// On the back, with the arms out.
const LIES: Posture = Posture {
    lean: 0.0,
    twist: 0.0,
    sink: 0.0,
    ahead: 0.0,
    nod: -0.2,
    tilt: 0.0,
    hands: [Vec3::new(-3.0, 18.0, -16.0), Vec3::new(-2.0, 32.0, 15.0)],
    tool: Vec3::X,
};

fn posture_of(stance: &Stance, seconds: f32) -> Posture {
    if stance.is_dead {
        return LIES;
    }
    let breath = (seconds * 2.2).sin() * 0.35;
    let idle = Posture {
        nod: 0.03,
        ..Posture::even(0.04, 2.6, 13.0 + breath, 10.6)
    };
    let recoil = Vec3::new(-stance.shift.length().min(6.0), 0.0, 0.0);
    let mut posture = match stance.pose {
        Pose::Idle | Pose::Breathing | Pose::Swings(_) => idle,
        Pose::Pistol => Posture {
            twist: -0.12,
            hands: [Vec3::new(12.0, 24.0, 0.6), Vec3::new(13.6, 25.6, 3.4)],
            tool: Vec3::X,
            ..idle
        },
        Pose::LongGun => Posture {
            lean: 0.08,
            twist: 0.35,
            hands: [Vec3::new(14.5, 23.6, 1.2), Vec3::new(6.6, 22.4, 4.6)],
            tool: Vec3::X,
            ..idle
        },
        Pose::Draws => Posture {
            lean: -0.08,
            twist: 0.75,
            hands: [Vec3::new(8.0, 24.0, -7.0), Vec3::new(-3.0, 40.0, 10.0)],
            tool: Vec3::new(-0.5, 0.85, 0.2),
            ..idle
        },
        Pose::Strikes => Posture {
            lean: 0.32,
            twist: -0.55,
            sink: 1.6,
            hands: [Vec3::new(2.0, 17.0, -12.0), Vec3::new(15.0, 23.0, 1.0)],
            tool: Vec3::new(1.0, -0.12, -0.35),
            ..idle
        },
        Pose::Follows => Posture {
            lean: 0.26,
            twist: -0.8,
            sink: 1.0,
            hands: [Vec3::new(0.0, 16.0, -12.0), Vec3::new(9.0, 15.0, -8.0)],
            tool: Vec3::new(0.45, -0.5, -0.8),
            ..idle
        },
        Pose::Reaches => Posture {
            nod: 0.1,
            tool: Vec3::new(0.2, -1.0, 0.0),
            ..Posture::even(0.22, 14.0, 22.0, 4.0)
        },
        Pose::Carries => Posture::even(0.02, 11.0, 19.0, 7.0),
        Pose::Hurt => Posture {
            twist: 0.3,
            sink: 1.5,
            nod: 0.35,
            ..Posture::even(-0.24, 5.0, 24.0, 13.0)
        },
    };
    if stance.legs == Legs::Dash {
        posture = Posture {
            lean: posture.lean + 0.42,
            sink: 3.0,
            ..posture
        };
    }
    for hand in &mut posture.hands {
        *hand += recoil;
    }
    posture
}

/// Both hands where the sheets have them, the left one first.
fn holds(left: [f32; 3], right: [f32; 3]) -> [Vec3; 2] {
    [left, right].map(Vec3::from)
}

/// To and fro between two postures, so many times in seven seconds.
fn sways(from: Posture, to: Posture, seconds: f32, often: f32) -> Posture {
    from.towards(to, 0.5 - 0.5 * (seconds * often).cos())
}

/// The numbers are those of `assets/figures/paint/creatures.py`.
fn posture_of_beast(who: Creature, act: Act, share: f32, seconds: f32) -> Posture {
    match who {
        Creature::Walker => walker(act, share, seconds),
        Creature::Crawler => crawler(act, share, seconds),
        Creature::Shooter => shooter(act, share, seconds),
        Creature::Brute => brute(act, share, seconds),
        Creature::Listener => listener(act, share, seconds),
        Creature::Burrower => burrower(act, share, seconds),
        Creature::Subject => subject(act, share, seconds),
        Creature::Stalker => woods::stalker(act, share, seconds),
        Creature::Stoker => works::stoker(act, share, seconds),
        Creature::Drifter => works::drifter(act, share, seconds),
        Creature::Smelter => works::smelter(act, share, seconds),
        Creature::Sawyer => woods::sawyer(act, share, seconds),
        Creature::Stargazer => works::stargazer(act, share, seconds),
        Creature::Icebound => woods::icebound(act, share, seconds),
        Creature::Drowned => woods::drowned(act, share, seconds),
        Creature::Tenant => tenant(act, share, seconds),
        Creature::Maw => maw(act, share, seconds),
        Creature::Specimen => specimen(act, share, seconds, 1.0),
        Creature::Copied => specimen(act, share, seconds, 0.55),
        // Its hands are on the pane.
        Creature::Face => {
            let knock = if act == Act::Knock { share * 5.0 } else { 0.0 };
            Posture {
                nod: (seconds * 1.7).sin() * 0.05,
                tilt: 0.1 + (seconds * 1.1).sin() * 0.08,
                hands: holds([2.4, 10.0, -11.8], [2.4 - knock, 8.0 + knock, 11.8]),
                ..Posture::even(0.0, 0.0, 0.0, 0.0)
            }
        }
        // One hand is on a bar, and the other one reaches out between them.
        Creature::Passenger => {
            let reach = (seconds * 0.9).sin();
            Posture {
                nod: reach * -0.12,
                tilt: 0.08,
                hands: holds([14.6, 14.0 + reach, -2.6], [7.6, 15.0, 2.6]),
                ..Posture::even(0.0, 0.0, 0.0, 0.0)
            }
        }
        Creature::Remains => LIES,
    }
}

/// What all that stand upright do when they are hurt, with hands that hang this far to the sides.
fn staggers(seconds: f32) -> Posture {
    let back = Posture {
        twist: -0.3,
        sink: 4.0,
        ahead: -2.0,
        nod: -0.5,
        tilt: -0.6,
        hands: holds([-2.4, 20.0, -12.8], [6.0, 31.0, 13.0]),
        ..Posture::even(-0.34, 0.0, 0.0, 0.0)
    };
    let forth = Posture {
        twist: 0.2,
        sink: 4.5,
        ahead: -0.8,
        nod: 0.4,
        tilt: 0.6,
        hands: holds([5.0, 22.0, -12.0], [8.4, 14.0, 10.4]),
        ..Posture::even(0.3, 0.0, 0.0, 0.0)
    };
    sways(back, forth, seconds, 7.0)
}

/// It feels its way, bent over, and stands up to listen with both hands at its horns.
fn listener(act: Act, share: f32, seconds: f32) -> Posture {
    let feels = (seconds * 1.6).sin();
    let idle = Posture {
        sink: 3.0,
        nod: -0.2,
        tilt: feels * 0.45,
        hands: holds([11.0 - feels, 16.0, -7.6], [11.0 + feels, 16.0, 7.6]),
        ..Posture::even(0.42, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Idle | Act::Knock => idle,
        Act::Walk | Act::Rush => Posture {
            lean: 0.62,
            nod: -0.4,
            tilt: 0.0,
            hands: holds([15.0, 21.5, -6.5], [15.5, 22.0, 6.5]),
            ..idle
        },
        Act::Waiting => Posture {
            tilt: (seconds * 2.0).sin() * 0.25,
            ..Posture::even(0.02, 4.5, 48.0, 13.5)
        },
        _ => walker(act, share, seconds),
    }
}

/// Upright like a house, but for the dark, through which it runs bent over.
fn tenant(act: Act, share: f32, seconds: f32) -> Posture {
    let looks = (seconds * 0.8).sin();
    let idle = Posture {
        sink: (seconds * 1.4).sin() * 0.3,
        twist: looks * 0.12,
        nod: 0.22,
        hands: holds([6.0, 23.0, -15.5], [16.0, 42.0, 17.0]),
        ..Posture::even(0.06, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Walk => Posture { lean: 0.14, ..idle },
        Act::Wind => {
            let aims = Posture {
                sink: 1.5,
                ahead: -1.5,
                nod: 0.32,
                twist: 0.0,
                hands: holds([16.0, 46.0, -12.0], [14.0, 48.0, 18.0]),
                ..idle
            };
            let aimed = Posture {
                lean: -0.1,
                sink: 2.5,
                hands: holds([17.5, 48.0, -10.0], [11.0, 53.0, 18.5]),
                ..aims
            };
            aims.towards(aimed, share * 2.0)
        }
        Act::Attack => {
            let swings = Posture {
                lean: 0.34,
                twist: -0.2,
                sink: 2.5,
                ahead: 4.0,
                nod: -0.1,
                hands: holds([4.0, 30.0, -19.0], [22.5, 37.0, 9.0]),
                ..idle
            };
            let through = Posture {
                lean: 0.5,
                twist: -0.3,
                sink: 4.5,
                hands: holds([2.0, 28.0, -20.0], [23.0, 23.0, 4.0]),
                ..swings
            };
            swings.towards(through, share * 2.0)
        }
        Act::Rush | Act::Leap => Posture {
            lean: 0.8,
            sink: 6.0,
            ahead: 2.0,
            nod: -0.3,
            hands: holds([24.0, 20.0, -10.0], [13.0, 25.0, 16.5]),
            ..idle
        },
        Act::Hit => Posture {
            lean: -0.14,
            twist: 0.22,
            nod: -0.25,
            tilt: 0.35,
            hands: holds([7.0, 35.0, -19.0], [7.0, 31.0, 20.5]),
            ..idle
        },
        Act::Reel => {
            let bends = Posture {
                lean: 0.42,
                twist: -0.18,
                sink: 6.5,
                nod: 1.05,
                tilt: -0.35,
                hands: holds([13.0, 11.0, -14.0], [15.0, 23.0, 17.0]),
                ..idle
            };
            let sinks = Posture {
                lean: 0.52,
                twist: 0.1,
                sink: 7.5,
                tilt: 0.3,
                ..bends
            };
            sways(bends, sinks, seconds, 6.0)
        }
        Act::Die | Act::Dead => walker(act, share, seconds),
        _ => idle,
    }
}

fn walker(act: Act, share: f32, seconds: f32) -> Posture {
    let idle = Posture {
        nod: 0.05,
        tilt: 0.12,
        hands: holds([3.0, 11.5, -7.6], [3.8, 13.5, 7.6]),
        ..Posture::even(0.2, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Idle | Act::Knock | Act::Cling => {
            // The head falls to one side, too far, and comes back.
            let falls = ((seconds * 1.3).sin() * 3.0 - 1.6).clamp(0.0, 1.0);
            Posture {
                tilt: 0.12 + falls * 0.75,
                sink: (seconds * 1.7).sin() * 0.3,
                ..idle
            }
        }
        Act::Walk | Act::Rush => Posture {
            lean: 0.34,
            ahead: 0.8,
            nod: -0.1,
            tilt: 0.12 + (seconds * 4.0).sin() * 0.12,
            hands: holds([5.0, 12.5, -7.6], [4.6, 14.5, 7.6]),
            ..idle
        },
        Act::Waiting => Posture {
            nod: 0.4,
            twist: ((seconds * 0.7).sin() * 4.0 - 3.0).max(0.0) * 0.4,
            tilt: 0.0,
            ..Posture::even(0.06, 0.8, 12.0, 7.2)
        },
        Act::Wind => {
            let draws = Posture {
                sink: 1.5,
                ahead: -1.2,
                nod: -0.1,
                ..Posture::even(-0.1, 0.8, 45.0, 14.0)
            };
            let drawn = Posture {
                sink: 2.5,
                ahead: -2.4,
                nod: -0.1,
                ..Posture::even(-0.24, -1.0, 62.0, 11.0)
            };
            draws.towards(drawn, share * 2.0)
        }
        Act::Attack => {
            let strikes = Posture {
                sink: 2.0,
                ahead: 3.8,
                nod: -0.45,
                ..Posture::even(0.52, 21.0, 35.0, 4.0)
            };
            let through = Posture {
                sink: 4.0,
                ahead: 4.6,
                nod: -0.6,
                ..Posture::even(0.78, 19.0, 14.0, 2.4)
            };
            strikes.towards(through, share * 2.0)
        }
        Act::Leap => Posture {
            sink: -3.0,
            ahead: 1.7,
            nod: -0.55,
            ..Posture::even(0.55, 18.0, 43.0, 6.4)
        },
        Act::Hit => Posture {
            twist: 0.35,
            sink: 1.0,
            ahead: -1.7,
            nod: -0.5,
            tilt: 0.35,
            hands: holds([4.2, 30.0, -12.6], [6.8, 26.0, 12.4]),
            ..Posture::even(-0.24, 0.0, 0.0, 0.0)
        },
        Act::Reel => staggers(seconds),
        Act::Die if share < 0.3 => Posture {
            sink: 6.0,
            ahead: -1.2,
            nod: -0.7,
            tilt: 0.2,
            ..Posture::even(-0.38, 2.4, 34.0, 13.6)
        },
        Act::Die | Act::Dead => Posture {
            tilt: 0.5,
            hands: holds([-3.0, 22.0, -13.6], [-3.0, 30.0, 13.4]),
            ..LIES
        },
    }
}

fn crawler(act: Act, share: f32, seconds: f32) -> Posture {
    let idle = Posture {
        ahead: -6.2,
        nod: -0.3,
        tilt: 0.12,
        hands: holds([14.0, 1.8, -8.6], [15.6, 1.8, 8.6]),
        ..Posture::even(1.16, 0.0, 0.0, 0.0)
    };
    let jumps = Posture {
        sink: -11.0,
        ahead: -5.8,
        nod: -0.55,
        tilt: 0.0,
        hands: holds([19.0, 23.0, -6.4], [20.0, 25.0, 6.4]),
        ..Posture::even(1.12, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Walk | Act::Rush => {
            let (up, along) = (seconds * 9.0).sin_cos();
            let paw = |side: f32| {
                let lift = (-up * side).max(0.0) * 6.5;
                Vec3::new(14.4 + along * side * 6.0, 1.8 + lift, side * 8.6)
            };
            Posture {
                twist: along * 0.16,
                sink: -up.abs(),
                tilt: 0.12 + along * 0.2,
                hands: [paw(-1.0), paw(1.0)],
                ..idle
            }
        }
        Act::Wind => {
            let rears = Posture {
                ahead: -5.0,
                nod: -0.1,
                ..Posture::even(0.62, 7.0, 21.0, 15.0)
            };
            let reared = Posture {
                ahead: -5.8,
                nod: -0.1,
                ..Posture::even(0.24, 3.0, 36.0, 14.4)
            };
            rears.towards(reared, share * 2.0)
        }
        Act::Attack => {
            let lands = Posture {
                sink: -3.0,
                ahead: -2.4,
                nod: -0.5,
                ..Posture::even(1.32, 19.0, 6.0, 3.0)
            };
            jumps.towards(lands, share * 2.0)
        }
        Act::Leap => jumps,
        Act::Hit => Posture {
            twist: 0.3,
            ahead: -7.0,
            nod: -0.5,
            tilt: 0.6,
            hands: holds([10.4, 2.6, -12.6], [12.0, 11.0, 13.4]),
            ..Posture::even(0.8, 0.0, 0.0, 0.0)
        },
        Act::Reel => {
            let one = Posture {
                twist: -0.3,
                tilt: 0.9,
                hands: holds([9.4, 1.8, -12.6], [8.6, 17.0, 14.2]),
                ..idle
            };
            let other = Posture {
                twist: 0.25,
                tilt: -0.7,
                hands: holds([7.8, 15.0, -15.0], [11.0, 1.8, 12.6]),
                ..idle
            };
            sways(one, other, seconds, 7.0)
        }
        // Its hips are at the belt of whoever carries it, and its arms reach over their shoulders.
        Act::Cling => Posture {
            sink: -8.5 - (seconds * 2.6).sin() * 0.5,
            ahead: -9.0,
            nod: -0.1,
            tilt: 0.35 + (seconds * 1.3).sin() * 0.3,
            hands: holds([7.0, 22.0, -4.0], [7.0, 21.0, 4.8]),
            ..Posture::even(0.16, 0.0, 0.0, 0.0)
        },
        Act::Die | Act::Dead => Posture {
            sink: 1.6,
            nod: 0.2,
            tilt: 1.1,
            lean: 1.5,
            hands: holds([2.0, 1.4, -17.4], [17.0, 1.4, 10.0]),
            ..idle
        },
        _ => {
            // Its head turns as if it hung on a thread.
            let turns = ((seconds * 1.6).sin() * 4.0).clamp(-1.0, 1.0);
            Posture {
                tilt: turns * 0.5 - 0.15,
                sink: (seconds * 2.0).sin() * 0.3,
                ..idle
            }
        }
    }
}

/// On its belly like the crawler, and upright whenever it comes out of the snow.
fn burrower(act: Act, share: f32, seconds: f32) -> Posture {
    let bursts = Posture {
        sink: -4.0,
        nod: -0.7,
        ..Posture::even(0.1, 5.0, 42.0, 8.0)
    };
    match act {
        Act::Wind => Posture {
            sink: 0.0,
            nod: -0.3,
            ..Posture::even(0.4 - share * 0.3, 6.0, 30.0 + share * 8.0, 12.0)
        },
        Act::Attack => {
            let strikes = Posture {
                nod: -0.1,
                ..Posture::even(0.5, 20.0, 18.0, 6.0)
            };
            bursts.towards(strikes, share * 2.0)
        }
        // Stuck up to its waist, it pushes with one spade after the other.
        Act::Reel | Act::Hit => {
            let one = Posture {
                sink: 2.0,
                twist: -0.25,
                hands: holds([12.0, 2.0, -11.0], [9.0, 16.0, 12.0]),
                ..Posture::even(0.55, 0.0, 0.0, 0.0)
            };
            let other = Posture {
                sink: 2.0,
                twist: 0.25,
                hands: holds([9.0, 16.0, -12.0], [12.0, 2.0, 11.0]),
                ..Posture::even(0.55, 0.0, 0.0, 0.0)
            };
            sways(one, other, seconds, 9.0)
        }
        Act::Leap => Posture {
            sink: 6.0,
            nod: 0.8,
            ..Posture::even(1.5, 14.0, 1.0, 6.0)
        },
        _ => crawler(act, share, seconds),
    }
}

/// It stands in its hole, and only bends. How far it leans over is all that it does.
fn maw(act: Act, share: f32, seconds: f32) -> Posture {
    let bends = |lean: f32, nod: f32, sink: f32| Posture {
        nod,
        sink,
        ..Posture::even(lean, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Wind => bends(-0.2 - share * 0.15, -0.5, 0.0),
        Act::Attack => bends(0.0, -1.4, 0.0).towards(bends(0.9, 0.2, 4.0), share * 1.6),
        Act::Leap => bends(1.2, 1.0, 14.0 + share * 30.0),
        Act::Hit => bends(0.7, -0.6, 8.0),
        Act::Reel => {
            let one = Posture {
                tilt: 0.2,
                ..bends(1.12, 0.05, 12.0)
            };
            let other = Posture {
                tilt: -0.2,
                twist: 0.14,
                ..bends(1.2, -0.2, 14.0)
            };
            sways(one, other, seconds, 6.0)
        }
        Act::Die if share < 0.3 => bends(-0.15, -1.6, 0.0),
        Act::Die | Act::Dead => bends(1.42, 0.2, 18.0),
        _ => bends(0.25 + (seconds * 1.4).sin() * 0.08, 0.0, 0.0),
    }
}

/// The numbers are those of `assets/figures/paint/institute.py`. The left arm is strapped to the chest.
fn subject(act: Act, share: f32, seconds: f32) -> Posture {
    let bound = [5.4, 27.0, -1.6];
    let holds = |right: [f32; 3]| holds(bound, right);
    let idle = Posture {
        nod: 0.0,
        tilt: -0.18,
        sink: (seconds * 1.7).sin() * 0.3,
        hands: holds([6.4, 7.0, 11.4]),
        ..Posture::even(0.3, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Walk | Act::Rush => Posture {
            lean: 0.4,
            hands: holds([5.0 + (seconds * 5.0).sin() * 5.0, 7.4, 11.4]),
            ..idle
        },
        Act::Wind => {
            let draws = Posture {
                lean: 0.02,
                twist: 0.45,
                ahead: -1.2,
                hands: holds([-9.0, 30.0, 15.0]),
                ..idle
            };
            let drawn = Posture {
                lean: -0.1,
                twist: 0.75,
                ahead: -2.6,
                sink: 2.4,
                hands: holds([-15.0, 41.0, 12.0]),
                ..idle
            };
            draws.towards(drawn, share * 2.0)
        }
        Act::Attack | Act::Leap => {
            let strikes = Posture {
                lean: 0.55,
                twist: -0.45,
                ahead: 3.8,
                hands: holds([22.0, 21.0, 2.0]),
                ..idle
            };
            let through = Posture {
                lean: 0.7,
                twist: -0.75,
                ahead: 4.6,
                sink: 3.4,
                hands: holds([17.0, 10.0, -9.0]),
                ..idle
            };
            strikes.towards(through, share * 2.0)
        }
        Act::Hit | Act::Reel | Act::Die | Act::Dead => walker(act, share, seconds),
        _ => idle,
    }
}

/// The large one and, with a smaller `size`, those that split off it.
fn specimen(act: Act, share: f32, seconds: f32, size: f32) -> Posture {
    let idle = Posture {
        sink: (seconds * 1.5).sin() * 0.7,
        tilt: ((seconds * 0.9).sin() * 3.0 - 1.8).max(0.0) * 0.35,
        ..Posture::even(0.3, 11.5, 25.0, 19.0)
    };
    let gathered = Posture {
        sink: 9.5,
        ahead: -4.6,
        nod: -0.65,
        ..Posture::even(0.82, -11.0, 41.0, 21.0)
    };
    let mut posture = match act {
        Act::Walk | Act::Rush => {
            let swing = (seconds * 5.0).sin() * 6.0;
            Posture {
                lean: 0.48,
                hands: holds([13.0 + swing, 22.0, -19.0], [13.0 - swing, 22.0, 19.0]),
                ..idle
            }
        }
        Act::Wind => idle.towards(gathered, share * 2.0),
        Act::Attack => {
            let one = Posture {
                twist: -0.5,
                sink: 3.6,
                hands: holds([-3.0, 28.0, -25.0], [19.0, 27.0, 18.0]),
                ..idle
            };
            let other = Posture {
                twist: 0.5,
                hands: holds([19.0, 27.0, -18.0], [-3.0, 28.0, 25.0]),
                ..one
            };
            one.towards(other, share * 2.0)
        }
        Act::Leap => Posture {
            sink: 3.0,
            ahead: 3.0,
            nod: -0.8,
            ..Posture::even(0.95, 27.0, 31.0, 11.0)
        },
        Act::Waiting => Posture {
            nod: 0.5,
            sink: 2.0 + (seconds * 1.2).sin() * 0.8,
            ..Posture::even(0.2, 7.0, 31.0, 6.0)
        },
        Act::Reel => Posture {
            sink: 7.0,
            nod: 0.35,
            tilt: (seconds * 3.0).sin() * 0.4,
            ..Posture::even(0.5, 10.0, 11.0, 21.0)
        },
        Act::Hit | Act::Die | Act::Dead => return walker(act, share, seconds),
        _ => idle,
    };
    posture.sink *= size;
    posture.ahead *= size;
    posture.hands = posture.hands.map(|hand| hand * size);
    posture
}

fn shooter(act: Act, share: f32, seconds: f32) -> Posture {
    let idle = Posture {
        tilt: -0.16,
        sink: (seconds * 1.7).sin() * 0.3,
        hands: holds([3.6, 17.0, -7.4], [8.4, 21.0, 9.0]),
        ..Posture::even(0.12, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Walk | Act::Rush => Posture { lean: 0.22, ..idle },
        Act::Wind | Act::Attack => {
            let kick = if act == Act::Attack { 1.0 - share } else { 0.0 };
            Posture {
                lean: 0.05 - kick * 0.1,
                twist: 0.3,
                sink: 2.4,
                ahead: -1.2 - kick * 0.8,
                nod: 0.05,
                tilt: 0.25,
                hands: holds(
                    [13.6, 33.0, -2.0],
                    [24.0 - kick * 2.6, 36.4 + kick * 1.6, 4.4],
                ),
                ..idle
            }
        }
        Act::Hit | Act::Leap | Act::Reel | Act::Die | Act::Dead => walker(act, share, seconds),
        _ => Posture {
            nod: ((seconds * 0.8).sin() * 3.0 - 2.0).max(0.0) * 0.2,
            ..idle
        },
    }
}

fn brute(act: Act, share: f32, seconds: f32) -> Posture {
    let idle = Posture {
        sink: 0.4 + (seconds * 1.9).sin() * 0.4,
        nod: 0.2,
        tilt: 0.1 - ((seconds * 0.9).sin() * 3.0 - 1.6).clamp(0.0, 1.0) * 0.4,
        hands: holds([5.4, 15.5, -17.0], [6.8, 17.0, 17.6]),
        ..Posture::even(0.16, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Walk => Posture {
            lean: 0.24,
            tilt: 0.1,
            ..idle
        },
        Act::Wind => {
            let lifts = Posture {
                twist: 0.25,
                sink: 1.5,
                ahead: -1.2,
                hands: holds([9.2, 33.0, -15.0], [-1.6, 52.0, 17.0]),
                ..Posture::even(-0.05, 0.0, 0.0, 0.0)
            };
            let lifted = Posture {
                twist: 0.35,
                sink: 2.5,
                ahead: -2.5,
                nod: -0.1,
                hands: holds([10.8, 39.0, -15.0], [-3.0, 66.0, 11.4]),
                ..Posture::even(-0.2, 0.0, 0.0, 0.0)
            };
            lifts.towards(lifted, share * 2.0)
        }
        Act::Attack => {
            let strikes = Posture {
                twist: -0.25,
                sink: 3.0,
                ahead: 3.8,
                nod: -0.2,
                hands: holds([2.6, 25.0, -18.6], [27.0, 24.0, 8.4]),
                ..Posture::even(0.55, 0.0, 0.0, 0.0)
            };
            let slams = Posture {
                twist: -0.35,
                sink: 5.5,
                ahead: 4.2,
                nod: -0.4,
                hands: holds([0.8, 22.0, -19.4], [26.0, 12.0, 5.0]),
                ..Posture::even(0.8, 0.0, 0.0, 0.0)
            };
            strikes.towards(slams, share * 2.0)
        }
        Act::Rush => Posture {
            twist: -0.32,
            sink: 2.0,
            ahead: 2.5,
            nod: -0.3,
            hands: holds([15.0, 29.0, -11.4], [3.4, 22.0, 19.4]),
            ..Posture::even(0.88, 0.0, 0.0, 0.0)
        },
        Act::Leap => Posture {
            sink: -3.0,
            ahead: 2.4,
            hands: holds([12.6, 40.0, -13.0], [4.2, 60.0, 15.0]),
            ..Posture::even(0.35, 0.0, 0.0, 0.0)
        },
        Act::Hit => Posture {
            twist: 0.22,
            sink: 1.0,
            ahead: -1.2,
            nod: -0.25,
            tilt: 0.3,
            hands: holds([6.8, 24.0, -18.6], [5.0, 21.0, 19.8]),
            ..Posture::even(-0.1, 0.0, 0.0, 0.0)
        },
        Act::Reel => {
            let staggers = staggers(seconds);
            // His arms are longer and his shoulders wider.
            let aside = |hand: Vec3, more: f32| hand + Vec3::new(0.0, -4.0, more);
            let [left, right] = staggers.hands;
            Posture {
                hands: [aside(left, -6.6), aside(right, 7.4)],
                ..staggers
            }
        }
        Act::Die if share < 0.3 => Posture {
            sink: 6.0,
            ahead: -1.6,
            nod: -0.6,
            tilt: 0.3,
            ..Posture::even(-0.3, 1.2, 40.0, 21.0)
        },
        Act::Die | Act::Dead => Posture {
            hands: holds([-3.0, 26.0, -24.0], [-2.0, 40.0, 24.0]),
            tilt: 0.4,
            ..LIES
        },
        _ => idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_gets_to_where_it_can_and_no_bone_changes_its_length() {
        let bones = limbs(Whose::Person(Skin::Lineman, None)).unwrap().bones;
        let shoulder = Vec3::new(0.0, 27.0, 8.0);
        for goal in [
            Vec3::new(13.0, 25.0, 3.0),
            Vec3::new(-3.0, 38.0, 10.0),
            Vec3::new(3.0, 13.0, 10.0),
        ] {
            let elbow = elbow(shoulder, goal, 1.0, &bones);
            assert!(
                (elbow.distance(shoulder) - bones.upper_arm).abs() < 0.05,
                "{goal}"
            );
            let missing = elbow.distance(goal) - bones.forearm;
            let is_too_far = goal.distance(shoulder) > bones.upper_arm + bones.forearm;
            assert!(missing.abs() < 0.2 || is_too_far, "{goal}: {missing}");
        }
    }

    #[test]
    fn everybody_looks_where_the_rules_say() {
        for way in [Vec2::X, Vec2::Y, Vec2::new(-0.6, 0.8)] {
            let seen = Quat::from_rotation_y(yaw_of(way)) * Vec3::X;
            assert!(seen.distance(in_space(way, 0.0)) < 1e-5, "{way}");
        }
        assert!(
            (turn_between(3.0, -3.0) - 0.283).abs() < 0.01,
            "the short way"
        );
    }
}
