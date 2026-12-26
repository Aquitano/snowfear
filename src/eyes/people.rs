//! Moves the bodies of people and creatures. The rules say what somebody does and which way they look, and
//! here arms, legs and heads go to where that takes them.

use bevy::{
    ecs::system::SystemParam,
    platform::collections::HashMap,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};

use super::{
    Gaze, in_space,
    stage::{Coat, Copies, Hands, Kind, OnStage, Solid, Workshop},
};
use crate::{
    arms::Gun,
    art::{
        Look,
        arsenal::{HELD, whole_bar},
        bodies::{Bones, Limbs, Whose, limbs, piece},
        creatures::{Act, Creature, Creatures, Guise},
        figures::{Legs, Pose, Tool},
        raster::Shell,
        shells::shell_of,
    },
    bodies::Falling,
    body::Stance,
    effects::{Effects, STRUCK},
    iso::{Layer, Pos},
    own::Own,
    player::Player,
    ride::{Late, Ride},
    strangers::Stranger,
    wardrobe::Skin,
};

/// Pixels of model space to a tile.
const TILE: f32 = 16.0;
/// How far a foot gets ahead of the hips, in pixels. Long legs swing less for that than short ones.
const STRIDE: f32 = 9.4;
/// Tiles in which the feet go once through two steps.
const TWO_STEPS: f32 = 1.875;

/// The parts of somebody, ready to be set up.
type Body = Limbs<Option<Solid>>;

enum Baking {
    /// One body takes longer than a frame may.
    InTheOven(Task<Option<Limbs<Shell>>>),
    /// Nothing for whoever has no body.
    Done(Option<Box<Body>>),
}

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
fn yaw_of(way: Vec2) -> f32 {
    (-way.y).atan2(way.x)
}

fn eighth(direction: u8) -> f32 {
    yaw_of(Vec2::from_angle(
        f32::from(direction) * std::f32::consts::FRAC_PI_4,
    ))
}

/// The shorter way round from one turn to another.
fn turn_between(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

/// Nearer to a goal by the same share in the same time, whatever the frames are.
fn eased(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

impl Life {
    fn new(wanted: &Wanted, tile: Vec2) -> Self {
        Self {
            posture: wanted.posture,
            yaw: wanted.facing,
            legs_yaw: wanted.legs,
            gait: 0.0,
            strides: 0.0,
            fallen: f32::from(wanted.is_down),
            tile,
            is_seen: true,
            age: 0.0,
            hit: default(),
        }
    }

    fn go_on(&mut self, wanted: &Wanted, tile: Vec2, dt: f32) {
        self.posture = self.posture.towards(wanted.posture, eased(24.0, dt));
        self.yaw += turn_between(self.yaw, wanted.facing) * eased(28.0, dt);
        self.legs_yaw += turn_between(self.legs_yaw, wanted.legs) * eased(14.0, dt);
        let gone = tile.distance(self.tile).min(0.6);
        self.tile = tile;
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
    bodies: HashMap<Whose, Baking>,
    /// Somebody could not be shown yet in this frame.
    is_missing: bool,
    lives: HashMap<Entity, Life>,
    guns: HashMap<Gun, Option<Solid>>,
    bar: Option<Solid>,
    pieces: Vec<Option<Solid>>,
    /// What the own arms do before the camera.
    own: Option<Posture>,
    /// Where the gun in them ends.
    muzzle: Option<Vec3>,
}

/// What the player sees of themselves.
struct View<'a> {
    camera: &'a Transform,
    gaze: &'a Gaze,
    wanted: Posture,
    dt: f32,
}

/// The own hands are drawn this small and so much closer, which looks the same. So they do not reach into
/// a wall.
const CLOSER: f32 = 0.22;
/// The own arms, from the eyes on. They are longer than those of others, to be seen at all.
const OWN_BONES: Bones = Bones {
    hip: 0.0,
    hips: 0.0,
    shoulder: [-1.0, 9.5, -10.0],
    upper_arm: 11.0,
    forearm: 9.5,
    elbow: [-0.7, -0.6, 0.45],
    neck: [0.0, 0.0],
};

#[derive(SystemParam)]
pub struct Crowd<'w, 's> {
    time: Res<'w, Time>,
    own: Res<'w, Own>,
    creatures: Res<'w, Creatures>,
    effects: Res<'w, Effects>,
    gaze: Res<'w, Gaze>,
    workshop: Workshop<'w>,
    all: Local<'s, Bodies>,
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
        ride: &Ride,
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
                let seconds = self.time.elapsed_secs();
                let dt = self.time.delta_secs().min(0.05);
                let view = View {
                    camera,
                    gaze: &self.gaze,
                    wanted: before_the_eyes(stance, seconds),
                    dt,
                };
                bodies.show_own(copies, hands, entity, stance, view, &mut self.workshop);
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
            let life = bodies.live(entity, &wanted, pos.tile, (jerks, heat), dt);
            let pose = Pose3::of(life);
            let at = at + in_space(life.hit.thrown * JERKS_BACK, 0.0);
            let coat = Coat {
                // Those who are no strangers glow as long as the rules say.
                heat: match other.is_some() || falling.is_some() {
                    true => life.hit.heat,
                    false => heat,
                },
                ..Coat::new(color, Kind::Person)
            };
            let Some(body) = bodies.body(whose, &mut self.workshop) else {
                continue;
            };
            let held = pose.set_up(copies, hands, entity, body, at, coat);
            if let Some(tool) = stance.tool.filter(|_| !stance.is_dead)
                && let Some(solid) = bodies.tool(tool, &mut self.workshop)
            {
                let held = held.with_scale(Vec3::splat(HELD));
                copies.show(hands, (entity, TOOL), solid, held, coat);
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
            is_down: who != Creature::Crawler
                && (act == Act::Dead || act == Act::Die && share > 0.3),
        };
        let tile = Vec2::new(at.x, at.z);
        let jerks = jerks_of(other, self.falling.get(entity).ok());
        let dt = seconds_of(&self.time, &self.effects);
        let life = (self.all).live(entity, &wanted, tile, (jerks, coat.heat), dt);
        let pose = Pose3::of(life);
        let at = at + in_space(life.hit.thrown * JERKS_BACK, 0.0);
        // They come from beyond the edge of the flat picture, and here one looks farther than that.
        let mut coat = coat;
        coat.color.alpha *= (life.age / COMES_OUT_OF_THE_HAZE).min(1.0);
        coat.heat = life.hit.heat;
        if let Some(body) = self.all.body(Whose::Beast(who), &mut self.workshop) {
            pose.set_up(copies, hands, entity, body, at, coat);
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
        let tile = Vec2::new(at.x, at.z);
        let dt = seconds_of(&self.time, &self.effects);
        let life = (self.all).live(entity, &wanted, tile, (Vec2::ZERO, 0.0), dt);
        let pose = Pose3::of(life);
        let whose = Whose::Person(skin, guise);
        if let Some(body) = self.all.body(whose, &mut self.workshop) {
            pose.set_up(copies, hands, entity, body, at, coat);
        }
    }

    /// Where the own gun ends, if there is one in the hands.
    pub fn muzzle(&self) -> Option<Vec3> {
        self.all.muzzle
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
        tile: Vec2,
        (jerks, heat): (Vec2, f32),
        dt: f32,
    ) -> &Life {
        let life = self
            .lives
            .entry(entity)
            .or_insert_with(|| Life::new(wanted, tile));
        if life.hit.go_on(jerks, heat, dt) {
            // It stands still in the next moment, and should do that as somebody who has been hit.
            life.posture = life.posture.towards(wanted.posture, 0.85);
        }
        life.go_on(wanted, tile, dt);
        life
    }

    /// The arms of the player and what is in them.
    fn show_own(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        stance: &Stance,
        view: View,
        workshop: &mut Workshop,
    ) {
        if stance.is_dead {
            return;
        }
        let View {
            camera,
            gaze,
            wanted,
            dt,
        } = view;
        let posture = self.own.unwrap_or(wanted).towards(wanted, eased(26.0, dt));
        self.own = Some(posture);
        // Ahead is x here, and away from the back of the camera.
        let ahead = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let eyes = Transform::from_translation(camera.translation)
            .with_rotation(camera.rotation * ahead)
            .with_scale(Vec3::splat(CLOSER));
        let around = gaze.gait * std::f32::consts::TAU;
        let sways = Vec3::new(0.0, -around.sin().abs(), around.sin() * 0.9) * gaze.strides;
        let coat = Coat::new(stance.color.with_alpha(1.0), Kind::Hands);
        let whose = Whose::Person(stance.skin, stance.guise);
        let place = |at: Vec3| Transform::from_translation(at / TILE);
        let mut held = Transform::IDENTITY;
        for (index, side) in [-1.0, 1.0].into_iter().enumerate() {
            let [ahead, aside, up] = OWN_BONES.shoulder;
            let shoulder = Vec3::new(ahead, up, side * aside);
            let goal = posture.hands[index] + sways;
            let elbow = elbow(shoulder, goal, side, &OWN_BONES);
            let way = (goal - elbow).normalize_or(Vec3::X);
            let turn = Quat::from_rotation_arc(Vec3::NEG_Y, way);
            let Some(body) = self.body(whose, workshop) else {
                return;
            };
            if let Some(solid) = &body.forearms[index] {
                let place = eyes * place(elbow).with_rotation(turn);
                copies.show_at_once(hands, (entity, index as u8), solid, place, coat);
            }
            let points = Quat::from_rotation_arc(Vec3::X, posture.tool.normalize_or(Vec3::X));
            let hand = elbow + way * PALM;
            held = eyes * place(hand).with_rotation(points);
        }
        let mut muzzle = None;
        let has_free_hands = matches!(stance.pose, Pose::Carries | Pose::Reaches);
        if let Some(tool) = stance.tool.filter(|_| !has_free_hands)
            && let Some(solid) = self.tool(tool, workshop)
        {
            let held = held.with_scale(held.scale * HELD);
            copies.show_at_once(hands, (entity, TOOL), solid, held, coat);
            let (_, tip) = solid.bounds;
            muzzle =
                matches!(tool, Tool::Gun(_)).then(|| held * Vec3::new(tip.x, tip.y * 0.6, 0.0));
        }
        self.muzzle = muzzle;
    }

    fn body(&mut self, whose: Whose, workshop: &mut Workshop) -> Option<&Body> {
        let baking = self.bodies.entry(whose).or_insert_with(|| {
            let bake = async move { Some(limbs(whose)?.map(|model| model.shell())) };
            Baking::InTheOven(AsyncComputeTaskPool::get().spawn(bake))
        });
        if let Baking::InTheOven(task) = baking
            && let Some(shells) = check_ready(task)
        {
            let body = shells.map(|shells| shells.map(|shell| workshop.build(&shell)));
            *baking = Baking::Done(body.map(Box::new));
        }
        match baking {
            Baking::Done(body) => body.as_deref(),
            Baking::InTheOven(_) => {
                self.is_missing = true;
                None
            }
        }
    }

    fn tool(&mut self, tool: Tool, workshop: &mut Workshop) -> Option<&Solid> {
        match tool {
            Tool::Bar => {
                if self.bar.is_none() {
                    self.bar = workshop.build(&whole_bar().shell());
                }
                self.bar.as_ref()
            }
            Tool::Gun(gun) => {
                let whole = || shell_of(Look::Gun(gun)).and_then(|shell| workshop.build(&shell));
                self.guns.entry(gun).or_insert_with(whole).as_ref()
            }
        }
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

/// From an elbow to the middle of the hand.
const PALM: f32 = 8.0;
/// The part of a body that is what it holds. The others count up from 0.
const TOOL: u8 = 20;

/// Where the joints of a body are, before anybody knows how long its bones are.
struct Pose3 {
    posture: Posture,
    yaw: f32,
    legs_yaw: f32,
    gait: f32,
    strides: f32,
    fallen: f32,
}

impl Pose3 {
    fn of(life: &Life) -> Self {
        Self {
            posture: life.hit.bends(life.posture, life.yaw),
            yaw: life.yaw,
            legs_yaw: life.legs_yaw,
            gait: life.gait * std::f32::consts::TAU,
            strides: life.strides * (1.0 - life.fallen),
            fallen: life.fallen,
        }
    }

    /// Shows all parts, and returns where the right hand holds something.
    fn set_up(
        &self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        body: &Body,
        at: Vec3,
        coat: Coat,
    ) -> Transform {
        let parts = body.parts();
        self.each_part(&body.bones, at, |part, place| {
            if let Some(solid) = parts[part] {
                copies.show(hands, (entity, part as u8), solid, place, coat);
            }
        })
    }

    /// Says where each part goes, in the order of `Body::parts`, and returns where the right hand holds something.
    fn each_part(
        &self,
        bones: &Bones,
        at: Vec3,
        mut show: impl FnMut(usize, Transform),
    ) -> Transform {
        let Posture {
            lean,
            twist,
            sink,
            ahead,
            nod,
            tilt,
            hands: reach,
            tool,
        } = self.posture;
        let place = |at: Vec3| Transform::from_translation(at / TILE);
        // They fall on their backs, and lie as high as they are thick.
        let down = self.fallen * self.fallen;
        let ground = Transform::from_translation(at + Vec3::Y * down * 6.0 / TILE);
        let falls = Quat::from_rotation_z(down * 1.5);
        let root = |yaw: f32| ground.with_rotation(Quat::from_rotation_y(yaw) * falls);

        // The body goes up and down twice in two steps.
        let bob = (self.gait * 2.0).cos().abs() * 1.3 * self.strides;
        let hip = Vec3::new(ahead, bones.hip - sink + bob, 0.0);
        let legs = root(self.legs_yaw);
        for (index, side) in [-1.0, 1.0].into_iter().enumerate() {
            let phase = self.gait
                + if index == 0 {
                    0.0
                } else {
                    std::f32::consts::PI
                };
            let swing = phase.sin() * STRIDE / bones.hip * self.strides;
            let lift = phase.cos().max(0.0) * 2.4 * self.strides;
            // Whoever leans far over puts one foot behind the other.
            let stands = -side * lean.abs().min(1.0) * 0.28 * (1.0 - self.strides);
            let joint = hip + Vec3::new(0.0, lift - bob * 0.5, side * bones.hips);
            let turn = Quat::from_rotation_z(swing + stands);
            show(index, legs * place(joint).with_rotation(turn));
        }

        let stands = root(self.yaw);
        let sways = self.gait.sin() * 0.1 * self.strides;
        let leans = Quat::from_rotation_y(-twist - sways) * Quat::from_rotation_z(-lean);
        let trunk = stands * place(hip).with_rotation(leans);
        show(2, trunk);
        let [ahead, up] = bones.neck;
        // The head looks ahead, whatever the body does.
        let looks = Quat::from_rotation_z(lean * 0.75 - nod)
            * Quat::from_rotation_y(twist * 0.8)
            * Quat::from_rotation_x(tilt);
        let neck = place(Vec3::new(ahead, up, 0.0)).with_rotation(looks);
        show(3, trunk * neck);

        let mut held = Transform::IDENTITY;
        for (index, side) in [-1.0, 1.0].into_iter().enumerate() {
            let [ahead, aside, up] = bones.shoulder;
            let shoulder = Vec3::new(ahead, up, side * aside);
            let shoulder = place(hip).with_rotation(leans) * (shoulder / TILE) * TILE;
            // The arms go against the legs.
            let swing = self.gait.sin() * side * self.strides;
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

/// Where the own hands are, in pixels from the eyes: ahead, up and to the right.
fn before_the_eyes(stance: &Stance, seconds: f32) -> Posture {
    let breath = (seconds * 1.8).sin() * 0.18;
    let away = Vec3::new(8.0, -17.0, -9.0);
    let both = |ahead: f32, up: f32, aside: f32| {
        [Vec3::new(ahead, up, -aside), Vec3::new(ahead, up, aside)]
    };
    let (hands, tool) = match stance.pose {
        Pose::Idle | Pose::Breathing | Pose::Swings(_) => (
            [away, Vec3::new(14.0, -10.0 + breath, 8.6)],
            Vec3::new(0.86, 0.42, -0.16),
        ),
        Pose::Pistol => (
            [Vec3::new(15.6, -10.4, 5.0), Vec3::new(17.0, -9.4, 7.2)],
            Vec3::new(1.0, 0.07, -0.12),
        ),
        Pose::LongGun => (
            [Vec3::new(20.0, -9.0, 4.4), Vec3::new(12.0, -9.4, 7.0)],
            Vec3::new(1.0, 0.08, -0.13),
        ),
        Pose::Draws => ([away, Vec3::new(8.0, 3.0, 11.0)], Vec3::new(-0.1, 1.0, 0.1)),
        Pose::Strikes => (
            [away, Vec3::new(17.0, -3.0, -1.0)],
            Vec3::new(0.7, 0.2, -0.75),
        ),
        Pose::Follows => (
            [away, Vec3::new(12.0, -9.5, -8.0)],
            Vec3::new(0.2, -0.45, -0.9),
        ),
        Pose::Reaches => (both(16.0, -5.6, 4.0), Vec3::new(0.2, -1.0, 0.0)),
        Pose::Carries => (both(12.0, -8.4, 7.6), Vec3::new(0.2, -1.0, 0.0)),
        Pose::Hurt => (both(10.0, -4.0, 8.0), Vec3::new(0.2, 1.0, 0.5)),
    };
    let shift = stance.shift;
    let moved = Vec3::new(
        -shift.length().min(5.0),
        -(shift.y.min(0.0).abs() * 0.4),
        0.0,
    );
    Posture {
        hands: hands.map(|hand| hand + moved),
        tool,
        ..Posture::even(0.0, 0.0, 0.0, 0.0)
    }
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

fn walker(act: Act, share: f32, seconds: f32) -> Posture {
    let idle = Posture {
        nod: 0.05,
        tilt: 0.12,
        hands: holds([3.0, 11.5, -7.6], [3.8, 13.5, 7.6]),
        ..Posture::even(0.2, 0.0, 0.0, 0.0)
    };
    match act {
        Act::Idle | Act::Knock => {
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
