//! The hands of the player and all that is in them, right before the camera.
//!
//! The rules say when a blow lands, a shot goes off and a gun is loaded. Here all that only gets its way through
//! the air: nothing of it goes back into the game.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    Gaze, eased,
    stage::{Baking, Coat, Copies, Hands, Kind, Solid, Workshop},
};
use crate::{
    arms::{Gun, Held, Item, Part, SWING_SECONDS},
    art::{
        Look,
        arsenal::{
            EXTENSION, HELD, empty_case, gun_frame, gun_slide, gun_works, is_on_the_slide,
            on_the_gun, reach_of, rifle_clip, shotgun_shell, spread_drawing, whole_bar,
        },
        figures::Tool,
        grips::{Grip, hand, sleeve},
        raster::Shell,
        shells::shell_of,
        trim::Trim,
    },
    controls::{Button, Controls},
    effects::Effects,
    feed::next_piece,
    furnish::What,
    interact::{Action, Target},
    learn::Perk,
    loot::loot_look,
    player::Player,
    run::{Loot, Run},
    steps::SECONDS,
    wardrobe::Skin,
};

/// Pixels of model space to a tile.
const TILE: f32 = 16.0;
/// The own hands are drawn this small and so much closer, which looks the same. So they do not reach into
/// a wall.
const CLOSER: f32 = 0.22;

/// Something that is baked once.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Piece {
    Frame(Gun),
    Slide(Gun),
    Works(Gun),
    Fitted(Gun, Part),
    Shell,
    Clip(u8),
    Case,
    Bar,
    Drawing,
    Hand(Skin, bool, Grip),
    Sleeve(Skin, Option<Trim>),
    Thing(Look),
}

impl Piece {
    fn shell(self) -> Option<Shell> {
        Some(match self {
            Piece::Frame(gun) => gun_frame(gun),
            Piece::Slide(gun) => gun_slide(gun),
            Piece::Works(gun) => gun_works(gun),
            Piece::Fitted(gun, part) => on_the_gun(gun, part),
            Piece::Shell => shotgun_shell(),
            Piece::Clip(rounds) => rifle_clip(rounds),
            Piece::Case => empty_case(),
            Piece::Bar => whole_bar(),
            Piece::Drawing => spread_drawing().in_hand(),
            Piece::Hand(skin, is_right, grip) => {
                hand(skin, if is_right { 1.0 } else { -1.0 }, grip).in_hand()
            }
            Piece::Sleeve(skin, trim) => sleeve(skin, trim).in_hand(),
            Piece::Thing(look) => return shell_of(look),
        })
    }
}

/// Everything that has been in the hands so far.
#[derive(Default)]
struct Rack(HashMap<Piece, Baking<Shell, Solid>>);

impl Rack {
    fn take(&mut self, piece: Piece, workshop: &mut Workshop) -> Option<&Solid> {
        let baking = self.0.entry(piece);
        let baking = baking.or_insert_with(|| Baking::begin(move || piece.shell()));
        baking.look(|shell| workshop.build(&shell)).flatten()
    }
}

/// Where something is held: in pixels from the eyes, ahead, up and to the right. It is turned to the left, up,
/// and over to the right, in degrees.
#[derive(Clone, Copy, Debug)]
struct Hold {
    at: Vec3,
    turn: Vec3,
}

const fn hold(at: [f32; 3], turn: [f32; 3]) -> Hold {
    Hold {
        at: Vec3::from_array(at),
        turn: Vec3::from_array(turn),
    }
}

impl Hold {
    fn towards(self, other: Self, share: f32) -> Self {
        Self {
            at: self.at.lerp(other.at, share),
            turn: self.turn.lerp(other.turn, share),
        }
    }

    /// On a bow from here to another place, drawn towards a third one.
    fn along(self, by: Self, to: Self, share: f32) -> Self {
        self.towards(by, share)
            .towards(by.towards(to, share), share)
    }

    fn moved(self, at: Vec3, turn: Vec3) -> Self {
        Self {
            at: self.at + at,
            turn: self.turn + turn,
        }
    }

    fn place(self) -> Transform {
        let [left, up, over] = self.turn.map(f32::to_radians).to_array();
        let turn =
            Quat::from_rotation_y(left) * Quat::from_rotation_z(up) * Quat::from_rotation_x(over);
        Transform::from_translation(self.at / TILE).with_rotation(turn)
    }

    /// The same for something out of the fine models.
    fn fine(self) -> Transform {
        self.place().with_scale(Vec3::splat(HELD))
    }
}

/// A place on a model, which counts ahead, to the right and up.
fn on_model([ahead, aside, up]: [f32; 3]) -> Vec3 {
    Vec3::new(ahead, up, aside) / TILE
}

fn muzzle_of(held: Held) -> Vec3 {
    let mut at = reach_of(held.gun).muzzle;
    if held.has(Part::Barrel) {
        at[0] += EXTENSION;
    }
    on_model(at)
}

/// Turned around something that stays where it is.
fn turned_around(pivot: Vec3, turn: Quat) -> Transform {
    Transform::from_translation(pivot - turn * pivot).with_rotation(turn)
}

/// How far something between two moments has come, 0 to 1, slow at both ends.
fn part(at: f32, from: f32, to: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// There from the second moment to the third, and gone before the first and after the last.
fn between(at: f32, [comes, is_there, leaves, is_gone]: [f32; 4]) -> f32 {
    part(at, comes, is_there) - part(at, leaves, is_gone)
}

/// Something that hangs on a spring.
#[derive(Clone, Copy, Default)]
struct Spring {
    at: Vec3,
    speed: Vec3,
}

impl Spring {
    fn go(&mut self, to: Vec3, stiff: f32, damped: f32, dt: f32) {
        /// Longer steps would throw it off.
        const STEP: f32 = 1.0 / 120.0;
        let steps = (dt / STEP).ceil().max(1.0);
        for _ in 0..steps as u32 {
            self.speed += ((to - self.at) * stiff - self.speed * damped) * (dt / steps);
            self.at += self.speed * (dt / steps);
        }
    }
}

/// Where something is held, and how it is turned.
#[derive(Clone, Copy, Default)]
struct Loose {
    at: Spring,
    turn: Spring,
}

impl Loose {
    fn go(&mut self, at: Vec3, turn: Vec3, stiff: f32, damped: f32, dt: f32) {
        self.at.go(at, stiff, damped, dt);
        self.turn.go(turn, stiff, damped, dt);
    }

    /// It is there at once, and what it has got takes it a little farther.
    fn push(&mut self, at: Vec3, turn: Vec3) {
        const FARTHER: f32 = 6.0;
        self.at.at += at * 0.7;
        self.at.speed += at * FARTHER;
        self.turn.at += turn * 0.7;
        self.turn.speed += turn * FARTHER;
    }
}

/// What is in the hands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Load {
    Bar,
    Gun(Gun),
    /// Takes both hands: the core, or something for the train.
    Thing(Look),
    Drawing,
    Nothing,
}

/// What the right hand does while it cannot hold what it usually holds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Busy {
    /// Throws one piece after the other into something.
    Feeds(Loot),
    ThrowsAFlare,
    Reaches,
}

impl Arc {
    /// Where the bar is thrown to by something that does not give way.
    fn bounces(&self) -> Hold {
        self.meets
            .towards(self.drawn, 0.6)
            .moved(Vec3::new(-2.6, 0.6, 0.0), Vec3::new(0.0, 6.0, 0.0))
    }
}

/// The way of the bar through the air: where it is drawn back to, where it meets something, and where it ends.
struct Arc {
    drawn: Hold,
    meets: Hold,
    ends: Hold,
}

/// From the right to the left, and back.
const ARCS: [Arc; 2] = [
    Arc {
        drawn: hold([12.0, -3.0, 9.6], [-24.0, 74.0, -112.0]),
        meets: hold([17.0, -5.4, 4.0], [9.0, 15.0, -96.0]),
        ends: hold([14.0, -8.6, -8.5], [78.0, -4.0, -78.0]),
    },
    Arc {
        drawn: hold([13.0, -8.0, -7.0], [58.0, 50.0, -96.0]),
        meets: hold([17.0, -5.0, 1.0], [-4.0, 13.0, -88.0]),
        ends: hold([15.0, -7.6, 9.4], [-44.0, 16.0, -104.0]),
    },
];

/// Seconds from the click until the bar is seen where it meets something. The rules count the blow with the
/// click, so there is only time for one or two pictures of the way there.
const MEETS: f32 = 0.035;
/// And from there to the end of the arc.
const THROUGH: f32 = 0.13;
/// Seconds for which the bar stands still before it is thrown back.
const KNOCKS: f32 = 0.03;
/// And back to where the bar rests, unless the button is still down. Then the arm is drawn back on that side.
const RELAXES: f32 = 0.34;
/// Seconds before the end of a swing in which the next one already begins if the button is still down, and how
/// much of the way it does then.
const BEGINS_EARLY: f32 = 0.05;
const EARLY_SHARE: f32 = 0.62;

struct Swing {
    /// What the rules counted down from in the last frame.
    left: f32,
    since: f32,
    /// Seconds for which it sticks in what it has met.
    sticks: f32,
    from: Hold,
    is_back: bool,
    /// What it has met does not give way.
    bounces: bool,
    /// How much the arm stays drawn back for another blow, 0 to 1.
    stays: f32,
    /// A gun waits for the hand, so the bar goes where it came from.
    is_short: bool,
}

impl Default for Swing {
    fn default() -> Self {
        Self {
            left: 0.0,
            since: 100.0,
            sticks: 0.0,
            from: RESTS_AT,
            is_back: false,
            bounces: false,
            stays: 0.0,
            is_short: false,
        }
    }
}

/// Where the bar comes from when it was not in the hand, and how it leaves the picture again.
const COMES_FROM: Hold = hold([9.0, -10.0, 16.0], [-40.0, 50.0, -110.0]);
const LEAVES: Vec3 = Vec3::new(-3.0, -15.0, 0.0);
const LEAVES_IN: f32 = 0.12;

/// Where the bar is while nothing happens.
const RESTS_AT: Hold = hold([16.5, -8.7, 12.35], [-9.0, 60.0, -111.0]);

impl Swing {
    fn is_on(&self) -> bool {
        self.since < self.sticks + SWING_SECONDS + RELAXES
    }

    /// Whether the bar would be in the hand if a gun were in it otherwise.
    fn needs_the_bar(&self) -> bool {
        self.since < self.sticks + MEETS + THROUGH + LEAVES_IN
    }

    fn go_on(&mut self, left: f32, freeze: u32, goes_on: bool, is_short: bool, dt: f32) {
        let begins = left > self.left + 0.1;
        self.left = left;
        if begins {
            self.from = match is_short && !self.is_on() {
                true => COMES_FROM,
                false => self.at(),
            };
            // An arm that is still on the left strikes on its way back.
            self.is_back = self.from.at.z < 1.0;
            self.is_short = is_short;
            self.bounces = false;
            self.since = 0.0;
            self.sticks = (freeze as f32 * SECONDS).min(0.15);
        }
        self.since += dt;
        // Somebody may keep the button down where they cannot strike.
        let goes_on = goes_on && self.since < self.sticks + SWING_SECONDS + 0.1;
        self.stays += (f32::from(goes_on) - self.stays) * eased(16.0, dt);
    }

    /// The rules say so in the step of the blow, before the bar is seen to get there.
    fn bounce(&mut self) {
        if self.since < 0.1 && !self.bounces {
            self.bounces = true;
            self.sticks = self.sticks.max(KNOCKS);
        }
    }

    fn at(&self) -> Hold {
        let [there, back] = &ARCS;
        let (arc, next) = if self.is_back {
            (back, there)
        } else {
            (there, back)
        };
        // After a knock the arm is still on the side it came from.
        let (ends, next) = match self.bounces {
            true => (arc.bounces(), arc),
            false => (arc.ends, next),
        };
        if self.since < MEETS {
            // Faster and faster.
            let share = (self.since / MEETS).powf(1.3);
            return self.from.along(arc.drawn, arc.meets, share);
        }
        let mut time = self.since - MEETS;
        if time < self.sticks {
            // It trembles in what it has met.
            let force = (self.sticks / 0.05).min(1.8) * (-time * 26.0).exp();
            let shakes = (time * 150.0).cos() * force;
            let back = if self.is_back { -1.0 } else { 1.0 };
            return arc.meets.moved(
                Vec3::new(
                    -0.7 * force,
                    shakes * 0.25,
                    back * (0.5 * force + shakes * 0.2),
                ),
                Vec3::new(-back * shakes * 3.0, shakes * 2.4, 0.0),
            );
        }
        time -= self.sticks;
        if time < THROUGH {
            let share = 1.0 - (1.0 - time / THROUGH).powf(2.4);
            let rings = match self.bounces {
                true => (time * 170.0).sin() * (-time * 20.0).exp() * 5.0,
                false => 0.0,
            };
            return (arc.meets.towards(ends, share))
                .moved(Vec3::ZERO, Vec3::new(rings, rings, 0.0));
        }
        time -= THROUGH;
        if self.is_short {
            let share = (time / LEAVES_IN).min(1.0);
            return ends.moved(LEAVES * share, Vec3::ZERO);
        }
        let recovers = SWING_SECONDS - MEETS - THROUGH;
        let rests = ends.towards(RESTS_AT, part(time, 0.0, RELAXES));
        let mut ready = ends.towards(next.drawn, part(time, 0.0, recovers * 0.8));
        let begins = recovers - time;
        if begins < BEGINS_EARLY {
            let share = (1.0 - begins / BEGINS_EARLY).min(1.0) * EARLY_SHARE;
            ready = ready.towards(next.meets, share * share);
        }
        rests.towards(ready, self.stays)
    }
}

/// How a gun behaves in the hands.
struct Temper {
    rests: Hold,
    /// How far a shot throws it back, up, and to the side, in pixels and degrees.
    kicks: [f32; 3],
    /// How fast it comes back, and how fast it comes to rest there.
    stiff: f32,
    damped: f32,
    /// How much it lags behind when one turns.
    heavy: f32,
}

fn temper(gun: Gun) -> Temper {
    let (rests, kicks, stiff, damped, heavy) = match gun {
        Gun::Nailer => (
            hold([18.4, -9.9, 6.7], [9.5, 5.0, -3.0]),
            [2.2, 9.0, 2.6],
            330.0,
            25.0,
            0.8,
        ),
        Gun::Scattergun => (
            hold([16.2, -10.0, 6.8], [9.5, 5.5, -4.0]),
            [4.6, 19.0, 5.0],
            120.0,
            15.0,
            1.1,
        ),
        Gun::Longarm => (
            hold([16.5, -10.4, 6.4], [8.0, 5.0, -3.0]),
            [3.8, 10.0, 3.0],
            130.0,
            17.0,
            1.2,
        ),
        Gun::Organ => (
            hold([18.6, -11.6, 7.3], [10.0, 6.0, -4.0]),
            [0.9, 1.5, 1.4],
            260.0,
            22.0,
            1.6,
        ),
        Gun::Slag => (
            hold([18.8, -10.8, 7.1], [10.0, 6.0, -4.0]),
            [3.4, 9.0, 3.0],
            110.0,
            16.0,
            1.6,
        ),
        Gun::Saw => (
            hold([16.6, -8.6, 6.6], [10.0, 4.0, -10.0]),
            [3.0, 6.0, 4.0],
            140.0,
            16.0,
            1.4,
        ),
        Gun::Lance => (
            hold([16.8, -10.1, 6.5], [8.5, 5.0, -3.0]),
            [2.6, 7.0, 2.0],
            140.0,
            18.0,
            1.2,
        ),
        Gun::Arc => (
            hold([18.3, -10.4, 6.8], [9.0, 6.0, -4.0]),
            [0.8, 3.0, 4.0],
            300.0,
            20.0,
            1.2,
        ),
    };
    Temper {
        rests,
        kicks,
        stiff,
        damped,
        heavy,
    }
}

/// In the left hand alone, while the right one has something else to do.
const ASIDE: Hold = hold([13.0, -14.5, -6.5], [4.0, 42.0, -24.0]);
/// How far below the picture something goes when it is put away, and how it is turned then.
const PUT_AWAY: ([f32; 3], [f32; 3]) = ([-2.0, -15.0, 2.0], [-6.0, -42.0, 14.0]);
/// Seconds for that, and until the next thing is up.
const PUTS_AWAY: f32 = 0.07;
const DRAWS: f32 = 0.26;

/// A hand that is about to hold something else glides there in so many seconds.
const GLIDES: f32 = 0.11;

/// What a hand is at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum On {
    Gun,
    Slide,
    Bar,
    Rounds,
    Thing,
    Nothing,
}

#[derive(Clone, Copy)]
struct Grasp {
    /// In tiles from the eyes, in the measure of the fine models.
    place: Transform,
    grip: Grip,
    on: On,
}

/// Where a hand was before it took hold of something else, and how long ago that was.
#[derive(Clone, Copy)]
struct Glide {
    from: Transform,
    last: Transform,
    on: On,
    since: f32,
}

impl Default for Glide {
    fn default() -> Self {
        Self {
            from: Transform::IDENTITY,
            last: Transform::IDENTITY,
            on: On::Nothing,
            since: 100.0,
        }
    }
}

impl Glide {
    fn go_on(&mut self, wanted: Grasp, dt: f32) -> Transform {
        if self.on != wanted.on {
            (self.from, self.on, self.since) = (self.last, wanted.on, 0.0);
        }
        self.since += dt;
        let share = part(self.since, 0.0, GLIDES);
        self.last = Transform {
            translation: self.from.translation.lerp(wanted.place.translation, share),
            rotation: self.from.rotation.slerp(wanted.place.rotation, share),
            scale: wanted.place.scale,
        };
        self.last
    }
}

/// What happens to a gun while it is loaded, or gets its next round.
struct Loading {
    tilts: Hold,
    /// Against the rest of the gun.
    slide: Transform,
    /// Out of the picture, or on whatever part it holds.
    left: Option<Grasp>,
    /// Away from the trigger.
    right: Option<Grasp>,
    /// What the left hand brings.
    brings: Option<Transform>,
}

/// What the camera and the rules say in this frame.
pub struct Sight<'a> {
    pub camera: &'a Transform,
    pub gaze: &'a Gaze,
    pub run: &'a Run,
    pub player: &'a Player,
    pub target: &'a Target,
    pub controls: &'a Controls,
    pub effects: &'a Effects,
    /// The bar has just met something that does not give way.
    pub bounces: bool,
    pub skin: Skin,
    pub trim: Option<Trim>,
    pub color: Color,
    pub is_down: bool,
    pub seconds: f32,
    pub dt: f32,
}

#[derive(Default)]
pub struct OwnHands {
    rack: Rack,
    /// What is up now, and how long it has been on its way there. Below zero the last thing goes down.
    load: Option<Load>,
    raised: f32,
    swing: Swing,
    kick: Loose,
    lag: Loose,
    looked: Option<Transform>,
    /// Of the last frame, to notice what has happened since.
    recoil: f32,
    dazed: f32,
    has_leapt: bool,
    /// The time of that frame.
    seen: f32,
    flares: u32,
    fuel: u32,
    loading: f32,
    /// Seconds that the gun takes to be loaded this time.
    loads_for: f32,
    /// How far the gun in the hands is loaded, 0 to 1. One that is put away before that stays as it is.
    loaded_by: Option<f32>,
    /// How far back the bolt of the rifle was when its loading began.
    drawn: f32,
    breech: Breech,
    since_shot: f32,
    fired: Option<Gun>,
    shots: u32,
    since_throw: f32,
    since_flare: f32,
    /// How far a gun has gone into the left hand, and how far it hangs lower because something can be used.
    aside: f32,
    lowered: f32,
    glides: [Glide; 2],
    /// Seconds for which the hands still show that they have been hit.
    stings: f32,
    /// Where the gun in them ends, in the world and right before the camera, like all of it.
    pub muzzle: Option<Vec3>,
}

/// The parts of the player that `Copies` keeps apart.
mod keys {
    pub const SLEEVES: u8 = 0;
    pub const HANDS: u8 = 2;
    pub const FRAME: u8 = 20;
    pub const SLIDE: u8 = 21;
    pub const FITTED: u8 = 22;
    pub const BAR: u8 = 24;
    pub const THING: u8 = 25;
    pub const ROUNDS: u8 = 26;
    pub const SACK: u8 = 28;
    pub const WORKS: u8 = 29;
    pub const CASE: u8 = 30;
}

impl Sight<'_> {
    fn gun(&self) -> Option<Held> {
        self.run.me.gun()
    }

    /// What is fitted to a gun and loaded, also while it is on its way down.
    fn held(&self, gun: Gun) -> Held {
        self.run.me.held(gun).unwrap_or_else(|| Held::full(gun))
    }

    fn load(&self) -> Load {
        if self.run.carries_the_core() {
            return Load::Thing(Look::CoreCase);
        }
        if let Some(placing) = self.player.placing {
            return match placing.what {
                What::Plan(_) => Load::Drawing,
                _ => placing
                    .kind(self.run)
                    .map_or(Load::Nothing, |kind| Load::Thing(kind.make().look)),
            };
        }
        if self.works_with_both() {
            return Load::Nothing;
        }
        match self.run.me.item() {
            Some(Item::Gun(gun)) => Load::Gun(gun),
            _ => Load::Bar,
        }
    }

    /// Whether something takes a while and both hands.
    fn works_with_both(&self) -> bool {
        self.player.reach > 0.0 && self.target.mouth.is_none() && self.target.held > 0.0
    }

    /// What the next piece is that goes into what the player feeds.
    fn feeds(&self) -> Option<Loot> {
        let mouth = self.target.mouth.filter(|_| self.player.reach > 0.0)?;
        next_piece(self.run, mouth, default()).ok()
    }

    /// Whether the player strikes again as soon as they can.
    fn goes_on_striking(&self) -> bool {
        let by_left = self.run.me.item() == Some(Item::Bar);
        self.controls.of(Button::Hit).held
            || by_left && self.controls.of(Button::Fire).held
            || self.player.is_breaking
    }

    /// What a heavy bag looks like in the free hand. The flat figure bends its arms for it from the same load on.
    fn sack(&self) -> Option<Look> {
        let bag = &self.run.me.bag;
        let share = bag.len() as f32 / self.run.bag_size() as f32;
        let most = |loot: Loot| bag.iter().filter(|it| **it == loot).count();
        let kind = [Loot::Coal, Loot::Scrap, Loot::Wood]
            .into_iter()
            .max_by_key(|loot| most(*loot))?;
        (share > 0.6).then_some(match kind {
            Loot::Coal => Look::CoalSack,
            Loot::Scrap => Look::ScrapSack,
            _ => Look::Planks,
        })
    }

    fn fuel(&self) -> u32 {
        [Loot::Coal, Loot::Wood, Loot::Scrap]
            .map(|loot| self.run.holds(loot))
            .iter()
            .sum()
    }
}

impl OwnHands {
    /// The gun may have been reloaded from above while the hands were out of view.
    pub(super) fn watch_scattergun(&mut self, run: &Run) {
        match run.me.held(Gun::Scattergun) {
            Some(gun) => self.breech.see(gun.loaded),
            None => self.breech = Breech::default(),
        }
    }

    /// Whether the bar goes from the left to the right.
    pub fn strikes_back(&self) -> bool {
        self.swing.is_back
    }

    /// What somebody else holds, with all that is fitted to it.
    pub fn show_tool(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        (tool, held, place): (Tool, Option<Held>, Transform),
        coat: Coat,
        workshop: &mut Workshop,
    ) {
        let mut show = |key: u8, piece: Piece| {
            if let Some(solid) = self.rack.take(piece, workshop) {
                copies.show(hands, (entity, key), solid, place, coat);
            }
        };
        let gun = match tool {
            Tool::Bar => return show(keys::BAR, Piece::Bar),
            Tool::Gun(gun) => gun,
        };
        show(keys::FRAME, Piece::Thing(Look::Gun(gun)));
        let held = held.filter(|held| held.gun == gun);
        for (key, part) in (keys::FITTED..).zip(held.into_iter().flat_map(|held| held.parts)) {
            if let Some(part) = part {
                show(key, Piece::Fitted(gun, part));
            }
        }
    }

    /// Shows all of it for this frame.
    pub fn show(
        &mut self,
        copies: &mut Copies,
        hands: &mut Hands,
        entity: Entity,
        sight: &Sight,
        workshop: &mut Workshop,
    ) {
        self.muzzle = None;
        if sight.is_down {
            (self.load, self.raised) = (None, 0.0);
            return;
        }
        self.notice(sight);
        let busy = self.busy(sight);
        let scene = self.arrange(sight, busy);
        // Ahead is x here, and away from the back of the camera.
        let ahead = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let eyes = Transform::from_translation(sight.camera.translation)
            .with_rotation(sight.camera.rotation * ahead)
            .with_scale(Vec3::splat(CLOSER));
        let coat = Coat::new(self.tint(sight.color), Kind::Hands);
        let rack = &mut self.rack;
        for (key, piece, place) in scene.pieces {
            if let Piece::Frame(gun) = piece {
                let end = muzzle_of(sight.held(gun));
                self.muzzle = Some((eyes * place).transform_point(end));
            }
            if let Some(solid) = rack.take(piece, workshop) {
                let place = match piece {
                    Piece::Thing(look) => in_both_hands(look, solid, place),
                    _ => place,
                };
                copies.show_at_once(hands, (entity, key), solid, eyes * place, coat);
            }
        }
        let sleeve = Piece::Sleeve(sight.skin, sight.trim);
        for (index, wanted) in scene.grasps.into_iter().enumerate() {
            let place = self.glides[index].go_on(wanted, sight.dt);
            let is_right = index == 1;
            let piece = Piece::Hand(sight.skin, is_right, wanted.grip);
            if let Some(solid) = rack.take(piece, workshop) {
                let key = (entity, keys::HANDS + index as u8);
                copies.show_at_once(hands, key, solid, eyes * place, coat);
            }
            let side = if is_right { 1.0 } else { -1.0 };
            let [x, y, z] = wanted.grip.wrist();
            let wrist = place.transform_point(on_model([x, y * side, z]));
            let arm = from_the_elbow(wrist, side);
            if let Some(solid) = rack.take(sleeve, workshop) {
                let key = (entity, keys::SLEEVES + index as u8);
                copies.show_at_once(hands, key, solid, eyes * arm, coat);
            }
        }
    }

    /// Finds out what has happened since the last frame, and lets the springs feel it.
    fn notice(&mut self, sight: &Sight) {
        let (dt, player) = (sight.dt, sight.player);
        if self.looked.is_none() {
            // These are the first hands one sees, and they have done nothing yet.
            (self.since_shot, self.since_throw, self.since_flare) =
                (f32::INFINITY, f32::INFINITY, f32::INFINITY);
        }
        // They go on while the player looks from above.
        let passed = dt.max(sight.seconds - self.seen);
        self.seen = sight.seconds;
        for since in [
            &mut self.since_shot,
            &mut self.since_throw,
            &mut self.since_flare,
        ] {
            *since += passed;
        }
        self.stings = (self.stings - dt).max(0.0);
        let gun = sight.gun().map(|held| held.gun);
        // The more play, the faster it runs out, see `steps`.
        let freeze = sight
            .effects
            .freeze
            .div_ceil(sight.run.players().max(1) as u32);
        let goes_on = sight.goes_on_striking();
        (self.swing).go_on(player.swing, freeze, goes_on, gun.is_some(), dt);
        if sight.bounces {
            self.swing.bounce();
        }

        if player.recoil > self.recoil + 0.01
            && let Some(gun) = gun
        {
            self.shots = self.shots.wrapping_add(1);
            self.since_shot = 0.0;
            self.fired = Some(gun);
            let [back, up, aside] = temper(gun).kicks;
            // Never twice to the same side.
            let side = if self.shots.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let uneven = 0.85 + 0.3 * (self.shots as f32 * 2.4).sin().abs();
            self.kick.push(
                Vec3::new(-back, back * 0.12, side * 0.1),
                Vec3::new(side * aside * 0.35, up, side * aside) * uneven,
            );
        }
        self.recoil = player.recoil;

        if player.dazed > self.dazed + 0.05 {
            self.stings = STINGS;
            let from = sight.effects.blow;
            self.kick.push(
                Vec3::new(-1.6, -1.8, -from.x * 1.6),
                Vec3::new(from.x * 7.0, -7.0, from.x * 9.0),
            );
        }
        self.dazed = player.dazed;

        let leaps = player.leap.is_some();
        if self.has_leapt && !leaps {
            self.kick.at.speed += Vec3::new(0.0, -46.0, 0.0);
            self.kick.turn.speed += Vec3::new(0.0, -90.0, 0.0);
        }
        self.has_leapt = leaps;

        let flares = sight.run.me.flares;
        if flares < self.flares && player.reach > 0.0 {
            self.since_flare = 0.0;
        }
        self.flares = flares;
        let fuel = sight.fuel();
        if fuel < self.fuel && sight.target.mouth.is_some() {
            self.since_throw = 0.0;
        }
        self.fuel = fuel;

        let loading = sight.run.me.loading;
        if loading > self.loading {
            self.loads_for = loading;
        }
        if let Some(gun) = gun {
            // What clicks into its place is felt.
            let before = 1.0 - self.loading / self.loads_for.max(0.01);
            let now = 1.0 - loading / self.loads_for.max(0.01);
            let is_going = self.loading > 0.0 && loading <= self.loading;
            for (at, force) in clicks(gun) {
                if is_going && before < at && now >= at {
                    (self.kick).push(Vec3::new(0.0, 0.7, 0.0) * force, Vec3::Y * 2.4 * force);
                }
            }
        }
        self.loading = loading;
        self.follow_the_head(sight);
    }

    /// What is held comes along a little later than the eyes.
    fn follow_the_head(&mut self, sight: &Sight) {
        let dt = sight.dt.max(0.001);
        let camera = *sight.camera;
        let last = self.looked.replace(camera).unwrap_or(camera);
        let (left, up, _) = (last.rotation.inverse() * camera.rotation).to_euler(EulerRot::YXZ);
        let turns = (Vec2::new(left, up) / dt).clamp_length_max(9.0);
        let gone = camera.rotation.inverse() * (camera.translation - last.translation) / dt;
        let gone = gone.clamp_length_max(6.0);
        let heavy = match self.load {
            Some(Load::Gun(gun)) => temper(gun).heavy,
            Some(Load::Thing(_)) => 1.8,
            _ => 1.0,
        };
        let mut at = Vec3::new(gone.z * 0.1, -turns.y * 0.2, turns.x * 0.26) * heavy;
        let mut turn = Vec3::new(-turns.x * 1.7, -turns.y * 1.5, turns.x * 1.3 + gone.x * 1.1);
        turn *= heavy;
        if sight.player.is_dashing() {
            at += Vec3::new(-1.6, -1.2, 0.0);
            turn += Vec3::new(0.0, 9.0, 8.0);
        }
        if sight.player.leap.is_some() {
            at += Vec3::new(-0.6, 1.4, 0.0);
            turn += Vec3::new(0.0, 10.0, -5.0);
        }
        self.lag.go(at, turn, 150.0 / heavy, 19.0, sight.dt);
        let (stiff, damped) = match self.load {
            Some(Load::Gun(gun)) => (temper(gun).stiff, temper(gun).damped),
            _ => (170.0, 17.0),
        };
        (self.kick).go(Vec3::ZERO, Vec3::ZERO, stiff, damped, sight.dt);
    }

    fn busy(&self, sight: &Sight) -> Option<Busy> {
        if self.since_flare < THROWS_FLARE {
            return Some(Busy::ThrowsAFlare);
        }
        if let Some(loot) = sight.feeds() {
            return Some(Busy::Feeds(loot));
        }
        let quick = sight.player.reach > 0.0 && !sight.works_with_both();
        quick.then_some(Busy::Reaches)
    }

    /// One thing goes down before the next one comes up. Whoever uses it does not wait for that.
    fn change_load(&mut self, wanted: Load, sight: &Sight) -> f32 {
        if self.load != Some(wanted) {
            let is_up = self.load.is_some() && self.raised > 0.0;
            self.raised = if is_up { -PUTS_AWAY } else { self.raised };
            if !is_up && self.raised >= 0.0 {
                (self.load, self.raised) = (Some(wanted), 0.0);
            }
        }
        self.raised += sight.dt;
        if self.raised >= 0.0 && self.load != Some(wanted) {
            (self.load, self.raised) = (Some(wanted), 0.001);
        }
        if self.since_shot == 0.0 || self.swing.since <= sight.dt && wanted == Load::Bar {
            (self.load, self.raised) = (Some(wanted), DRAWS);
        }
        if self.raised < 0.0 {
            return 1.0 - self.raised / -PUTS_AWAY;
        }
        // It comes a little too far, and back.
        let share = (self.raised / DRAWS).min(1.0) - 1.0;
        -(share * share * (2.4 * share + 1.4))
    }

    /// What is hit glows on the flat picture. Right before the eyes that would be all one sees, so the hands
    /// only get a little of it.
    fn tint(&self, color: Color) -> LinearRgba {
        let hue = color.to_linear();
        // Somebody who is cold or dashes, and not somebody who has been struck.
        let calm = match hue.red.max(hue.green).max(hue.blue) {
            ..3.0 => LinearRgba::WHITE.mix(&hue, 0.7),
            _ => LinearRgba::WHITE,
        };
        calm.mix(
            &LinearRgba::rgb(1.5, 0.72, 0.66),
            (self.stings / STINGS).powi(2) * 0.8,
        )
        .with_alpha(1.0)
    }

    /// How everything that is held moves together: breath, steps, turns and blows.
    fn sways(&self, sight: &Sight) -> (Vec3, Vec3) {
        let breath = (sight.seconds * 1.8).sin();
        let around = sight.gaze.gait * std::f32::consts::TAU;
        let strides = sight.gaze.strides;
        let mut at = Vec3::new(0.0, breath * 0.16, 0.0)
            + Vec3::new(
                0.0,
                ((around * 2.0).cos() - 1.0) * 0.42,
                around.sin() * 0.85,
            ) * strides;
        let mut turn = Vec3::new(0.0, breath * 0.5, (sight.seconds * 1.1).sin() * 0.7)
            + Vec3::new(
                around.sin() * -1.2,
                (around * 2.0).sin() * 1.1,
                around.sin() * 2.0,
            ) * strides;
        // Cold hands do not keep still.
        let cold = (1.0 - sight.run.warmth_share() / 25.0).clamp(0.0, 1.0);
        let shivers = Vec2::new((sight.seconds * 83.0).sin(), (sight.seconds * 97.0).sin());
        at += Vec3::new(0.0, shivers.x, shivers.y) * 0.13 * cold;
        at += self.lag.at.at + self.kick.at.at;
        turn += self.lag.turn.at + self.kick.turn.at;
        (at, turn)
    }

    fn arrange(&mut self, sight: &Sight, busy: Option<Busy>) -> Scene {
        let dt = sight.dt;
        let strikes = self.swing.needs_the_bar();
        let has_gun = matches!(self.load, Some(Load::Gun(_)));
        let goes_aside = has_gun && (strikes || busy.is_some());
        let rate = if goes_aside { 34.0 } else { 15.0 };
        self.aside += (f32::from(goes_aside) - self.aside) * eased(rate, dt);
        let is_loading = sight.run.me.loading > 0.0;
        // What is to be broken open is a reason to have it ready.
        let is_used = (sight.target.action).is_some_and(|action| action != Action::Rich);
        let hangs = is_used && !is_loading && self.since_shot > 0.6 && !self.swing.is_on();
        self.lowered += (f32::from(hangs) - self.lowered) * eased(9.0, dt);

        // The bar goes out of the way of a hand that throws something.
        let wanted = match sight.load() {
            Load::Bar if busy.is_some() && !self.swing.is_on() => Load::Nothing,
            load => load,
        };
        let down = self.change_load(wanted, sight);
        let (at, turn) = self.sways(sight);
        let (away, bent) = PUT_AWAY;
        let sinks =
            |held: Hold| held.moved(at + Vec3::from(away) * down, turn + Vec3::from(bent) * down);
        let mut scene = Scene {
            pieces: Vec::with_capacity(6),
            grasps: [resting(-1.0, at), resting(1.0, at)],
        };
        match self.load.unwrap_or(Load::Nothing) {
            Load::Gun(gun) => self.hold_the_gun(&mut scene, gun, sight, sinks),
            Load::Bar => {
                if let Some(sack) = sight.sack() {
                    let held = hold([14.0, -9.0, -8.6], [24.0, 0.0, 0.0]).moved(at * 1.4, turn);
                    (scene.pieces).push((keys::SACK, Piece::Thing(sack), held.place()));
                    scene.grasps[0] = Grasp {
                        place: held
                            .moved(Vec3::new(-1.6, -4.4, -2.4), Vec3::new(-46.0, 30.0, 20.0))
                            .fine(),
                        grip: Grip::Open,
                        on: On::Thing,
                    };
                }
                // Down beside the hip it hides nothing of what one works on.
                let bar = self.swing.at().moved(
                    Vec3::new(-0.5, -5.4, 2.4) * self.lowered,
                    Vec3::new(-14.0, -20.0, 0.0) * self.lowered,
                );
                let bar = sinks(bar).fine();
                scene.pieces.push((keys::BAR, Piece::Bar, bar));
                scene.grasps[1] = around_the_bar(bar);
            }
            Load::Thing(look) => {
                let thing = sinks(hold([18.0, -5.6, 0.0], [0.0, 0.0, 0.0]));
                scene
                    .pieces
                    .push((keys::THING, Piece::Thing(look), thing.place()));
                scene.grasps = under_a_thing(thing);
            }
            Load::Drawing => {
                let sheet = sinks(hold([17.0, -8.6, -1.0], [8.0, 34.0, 0.0])).fine();
                scene.pieces.push((keys::THING, Piece::Drawing, sheet));
                scene.grasps = [-1.0, 1.0].map(|side| at_the_sheet(sheet, side));
            }
            Load::Nothing if sight.works_with_both() => {
                scene.grasps = at_work(sight, at);
            }
            Load::Nothing => {}
        }
        if self.load != Some(Load::Bar) && strikes {
            let bar = self.swing.at().moved(at * 0.5, turn * 0.5).fine();
            scene.pieces.push((keys::BAR, Piece::Bar, bar));
            scene.grasps[1] = around_the_bar(bar);
        } else if let Some(busy) = busy
            && !matches!(self.load, Some(Load::Thing(_) | Load::Drawing))
        {
            scene.grasps[1] = self.free_hand(busy, sight, at, &mut scene.pieces);
        }
        scene
    }

    fn hold_the_gun(
        &mut self,
        scene: &mut Scene,
        gun: Gun,
        sight: &Sight,
        sinks: impl Fn(Hold) -> Hold,
    ) {
        let temper = temper(gun);
        let lowered = (temper.rests).moved(
            Vec3::new(-0.8, -2.6, 0.8) * self.lowered,
            Vec3::new(2.0, -13.0, 4.0) * self.lowered,
        );
        let weapon = sight.held(gun);
        let rounds = sight.run.me.rounds;
        let quick = 0.75f32.powi(sight.run.count(Perk::Fingers) as i32);
        let cycle = match self.fired == Some(gun) {
            true => self.since_shot * weapon.marks().speed / quick,
            false => f32::INFINITY,
        };
        // The bolt goes back for the next round while the rules let it wait.
        let drawn = match gun {
            Gun::Longarm => between(cycle, [0.24, 0.42, 0.58, 0.8]),
            _ => 0.0,
        };
        // The old gun is still seen while it goes down, but only the new one can be loaded.
        let is_in_use = sight.run.me.item() == Some(Item::Gun(gun));
        if is_in_use {
            let left = sight.run.me.loading;
            let by = (left > 0.0).then(|| 1.0 - left / self.loads_for.max(0.01));
            if self.loaded_by.is_none() {
                self.drawn = drawn;
            }
            self.loaded_by = by;
        }
        let pose = match self.loaded_by {
            Some(share) if gun == Gun::Longarm && share < DRAWN_BY && self.drawn > 0.0 => {
                let pose = loads(gun, share);
                let begun = works_the_bolt(still_drawn(self.drawn, share));
                Loading {
                    tilts: (begun.tilts.towards(pose.tilts, part(share, 0.0, DRAWN_BY))),
                    left: pose.left,
                    ..begun
                }
            }
            Some(share) => loads(gun, share),
            None if gun == Gun::Longarm && (0.2..0.92).contains(&cycle) => works_the_bolt(drawn),
            None => rests(gun),
        };
        let held = lowered.towards(ASIDE, self.aside);
        let frame = sinks(held.moved(pose.tilts.at, pose.tilts.turn)).fine();
        let moving = frame * pose.slide;
        let mut show = |key, piece, place| scene.pieces.push((key, piece, place));
        show(keys::FRAME, Piece::Frame(gun), frame);
        show(keys::SLIDE, Piece::Slide(gun), moving);
        // The new magazine sits in its place before the time is over.
        let fills = self.loaded_by.map_or(0.0, |share| (share - 0.66) / 0.3);
        if let Some(place) = mechanism(weapon, cycle, fills, rounds) {
            show(keys::WORKS, Piece::Works(gun), frame * place);
        }
        for (key, part) in (keys::FITTED..).zip(weapon.parts) {
            if let Some(part) = part {
                let on = match is_on_the_slide(gun, part) {
                    true => moving,
                    false => frame,
                };
                show(key, Piece::Fitted(gun, part), on);
            }
        }
        if gun == Gun::Scattergun
            && let Some(share) = self.loaded_by
        {
            let mut shells = (self.breech).chambers(rounds, share, pose.slide, pose.brings);
            if !is_in_use && share < FRESH {
                // What flies out would stand still in the air.
                shells[..self.breech.missing as usize].fill(None);
            }
            for (key, shell) in (keys::ROUNDS..).zip(shells) {
                if let Some(place) = shell {
                    show(key, Piece::Shell, frame * place);
                }
            }
        }
        if gun == Gun::Longarm {
            if let Some(place) = pose.brings {
                let missing = weapon.holds().saturating_sub(weapon.loaded);
                let clip = Piece::Clip(missing.min(rounds).min(4) as u8);
                show(keys::ROUNDS, clip, frame * place);
            }
            // The last case still comes out when holding fire starts a reload.
            // It can be in flight while the fresh clip is coming into view.
            if (0.36..0.92).contains(&cycle) {
                let t = (cycle - 0.36) / 0.56;
                let at = [7. - 7. * t, -3. - 57. * t, 5. + t * (34. - 59. * t)];
                let turn = Quat::from_rotation_y(6.6 * t) * Quat::from_rotation_z(-4.3 * t);
                let case = Transform::from_translation(on_model(at)).with_rotation(turn);
                show(keys::CASE, Piece::Case, frame * case);
            }
        }
        let left = pose.left.map(|hand| Grasp {
            place: if hand.on == On::Slide { moving } else { frame } * hand.place,
            ..hand
        });
        let right = pose.right.unwrap_or_else(|| at_the_trigger(gun));
        scene.grasps = [
            left.unwrap_or_else(|| resting(-1.0, Vec3::ZERO)),
            Grasp {
                place: frame * right.place,
                ..right
            },
        ];
    }

    /// The right hand while it has put away what it usually holds.
    fn free_hand(
        &self,
        busy: Busy,
        sight: &Sight,
        sways: Vec3,
        pieces: &mut Vec<(u8, Piece, Transform)>,
    ) -> Grasp {
        let open = |held: Hold| Grasp {
            place: held.moved(sways, Vec3::ZERO).fine(),
            grip: Grip::Open,
            on: On::Nothing,
        };
        match busy {
            Busy::Feeds(loot) => {
                // The piece flies by itself once the rules have thrown it.
                let share = (self.since_throw / TOSSES).min(1.0);
                let swings = (share * std::f32::consts::PI).sin();
                let hand = open(
                    hold([13.0, -8.6, 5.4], [14.0, 16.0, 0.0])
                        .towards(hold([20.0, -4.4, 2.6], [16.0, 44.0, 0.0]), swings),
                );
                if share > 0.6 {
                    let grows = part(share, 0.6, 1.0);
                    let lies = Transform::from_translation(on_model([5.0, 0.0, 2.4]))
                        .with_scale(Vec3::splat(1.15 * grows.max(0.05)));
                    pieces.push((
                        keys::THING,
                        Piece::Thing(loot_look(loot)),
                        hand.place * lies,
                    ));
                }
                hand
            }
            Busy::ThrowsAFlare => {
                let share = (self.since_flare / THROWS_FLARE).min(1.0);
                let drawn = hold([7.0, 5.0, 11.0], [-10.0, 96.0, 0.0]);
                let there = hold([20.0, -2.0, 3.4], [14.0, 6.0, 0.0]);
                let after = hold([14.0, -15.0, 1.0], [24.0, -40.0, 0.0]);
                open(match share {
                    ..0.45 => drawn.towards(there, (share / 0.45).powf(1.4)),
                    _ => there.towards(after, part(share, 0.45, 1.0)),
                })
            }
            Busy::Reaches => {
                let share = (sight.player.reach / 0.3).clamp(0.0, 1.0);
                let goes = (share * std::f32::consts::PI).sin();
                let held = hold([12.0, -12.0, 7.0], [10.0, 10.0, 0.0])
                    .towards(hold([21.0, -5.0, 2.6], [10.0, 16.0, -60.0]), goes);
                Grasp {
                    grip: Grip::Fist,
                    ..open(held)
                }
            }
        }
    }
}

/// Seconds for which the hands are a little red.
const STINGS: f32 = 0.22;
/// Seconds in which the hand throws a piece, and a flare.
const TOSSES: f32 = 0.2;
const THROWS_FLARE: f32 = 0.34;

/// Everything of one frame, in tiles from the eyes.
struct Scene {
    pieces: Vec<(u8, Piece, Transform)>,
    /// The left hand first.
    grasps: [Grasp; 2],
}

/// Below the picture.
fn resting(side: f32, sways: Vec3) -> Grasp {
    Grasp {
        place: hold([8.0, -18.0, side * 9.0], [0.0, 20.0, 0.0])
            .moved(sways, Vec3::ZERO)
            .fine(),
        grip: Grip::Fist,
        on: On::Nothing,
    }
}

/// Turns a fist around something upright to something that lies along x, with the palm below it.
fn lengthways() -> Quat {
    Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::X, Vec3::NEG_Z))
}

fn at_the_sheet(sheet: Transform, side: f32) -> Grasp {
    Grasp {
        place: sheet
            * Transform::from_translation(on_model([-5.0, side * 12.0, -5.4]))
                .with_rotation(Quat::from_rotation_y(side * 0.5)),
        grip: Grip::Open,
        on: On::Thing,
    }
}

fn around_the_bar(bar: Transform) -> Grasp {
    Grasp {
        place: bar * Transform::from_rotation(lengthways()),
        grip: Grip::Fist,
        on: On::Bar,
    }
}

fn at_the_trigger(gun: Gun) -> Grasp {
    let reach = reach_of(gun);
    Grasp {
        place: Transform::from_translation(on_model(reach.grip))
            .with_rotation(Quat::from_rotation_z(-reach.leans)),
        grip: Grip::Trigger(gun),
        on: On::Gun,
    }
}

/// How the left hand holds the front of a gun.
fn at_the_front(gun: Gun) -> Grasp {
    let turn = match gun {
        // This one has a handle there.
        Gun::Organ => Quat::IDENTITY,
        // And this one is held by its magazine, which leans ahead.
        Gun::Nailer => Quat::from_rotation_z(0.695) * lengthways(),
        _ => lengthways(),
    };
    Grasp {
        place: Transform::from_translation(on_model(reach_of(gun).fore)).with_rotation(turn),
        grip: Grip::Front(gun),
        on: On::Gun,
    }
}

fn at_the_magazine(gun: Gun) -> Grasp {
    let (place, grip) = match gun {
        Gun::Nailer => (at_the_front(gun).place, Grip::Front(gun)),
        _ => {
            let middle = Transform::from_translation(on_model(reach_of(gun).joint));
            (middle.with_rotation(lengthways()), Grip::Magazine(gun))
        }
    };
    Grasp {
        place,
        grip,
        on: On::Slide,
    }
}

/// Both hands do something that takes a while.
fn at_work(sight: &Sight, sways: Vec3) -> [Grasp; 2] {
    let turns = matches!(
        sight.target.action,
        Some(
            Action::Valve
                | Action::Regulator
                | Action::Lever
                | Action::Coupling
                | Action::Window
                | Action::Mains
                | Action::Pit(_)
                | Action::Winch
                | Action::Switch(_)
                | Action::Works(_)
        )
    );
    let (up, along) = (sight.seconds * 9.0).sin_cos();
    [-1.0, 1.0].map(|side| {
        let at = Vec3::new(
            20.0 + along * side * 1.2,
            -5.6 + up * side * 1.5,
            side * 4.4,
        );
        let held = Hold {
            at: at + sways,
            turn: Vec3::new(side * 12.0, 14.0, if turns { side * -70.0 } else { 0.0 }),
        };
        Grasp {
            place: held.fine(),
            grip: if turns { Grip::Fist } else { Grip::Open },
            on: On::Thing,
        }
    })
}

/// Half of what two hands can hold between them, in tiles, and the most that it may be high.
const ARMFUL: Vec2 = Vec2::new(0.42, 0.62);

/// Whatever it is, it is as large as two hands can hold it, and its top does not hide where one is going.
fn in_both_hands(look: Look, solid: &Solid, place: Transform) -> Transform {
    if !matches!(place.scale, Vec3::ONE) {
        return place;
    }
    let (min, max) = solid.bounds;
    let size = max - min;
    let widest = size.x.max(size.z).max(0.01);
    let small = (ARMFUL.x * 2.0 / widest).min(ARMFUL.y / size.y.max(0.01));
    let small = small.min(1.0);
    let middle = (min + max) / 2.0;
    // The front of the core is where its light is.
    let turned = if look == Look::CoreCase { 0.0 } else { 0.5 };
    place
        * Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI + turned))
            .with_scale(Vec3::splat(small))
        // Of something high the upper part stands out of the hands.
        * Transform::from_translation(-Vec3::new(middle.x, min.y + size.y * 0.7, middle.z))
}

fn under_a_thing(thing: Hold) -> [Grasp; 2] {
    [-1.0, 1.0].map(|side| Grasp {
        place: thing
            .moved(
                Vec3::new(-2.0, -5.6, side * 6.2),
                Vec3::new(side * 26.0, 24.0, side * -38.0),
            )
            .fine(),
        grip: Grip::Open,
        on: On::Thing,
    })
}

/// The arm comes out of the lower corner of the picture, and goes half of the way along with the hand.
fn from_the_elbow(wrist: Vec3, side: f32) -> Transform {
    let at = wrist * TILE;
    let shoulder = Vec3::new(-3.0, -20.0, side * 14.0);
    let elbow = shoulder + (at - Vec3::new(12.0, -12.0, side * 7.0)) * 0.35;
    let way = (at - elbow).normalize_or(Vec3::X);
    Transform::from_translation(wrist)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, way))
        .with_scale(Vec3::splat(HELD))
}

/// Driven by the same clock as the bolt. The empty throwers stay discharged
/// until a new magazine is in its place and `fills` them, from 0 to 1.
fn mechanism(weapon: Held, cycle: f32, fills: f32, rounds: u32) -> Option<Transform> {
    let along = |distance| Transform::from_translation(Vec3::X * (distance / TILE));
    let charge = if weapon.loaded == 0 { fills } else { cycle };
    Some(match weapon.gun {
        Gun::Nailer => along(-3.1 * between(cycle, [0., 0.12, 0.22, 0.87])),
        Gun::Organ => {
            // The six barrels advance one place with every shot.
            let angle = std::f32::consts::FRAC_PI_3 * (part(cycle, 0., 1.) - 1.);
            let middle = on_model(reach_of(weapon.gun).muzzle);
            turned_around(middle, Quat::from_rotation_x(angle))
        }
        Gun::Slag => {
            let falling = 1. - part(cycle, 0., 0.24);
            let fresh = rounds.min(weapon.holds().saturating_sub(weapon.loaded));
            let rising = fresh as f32 * part(fills, 0., 1.);
            let full = (weapon.loaded as f32 + falling + rising) / weapon.holds() as f32;
            let angle = full.min(1.) * 4.38 - 2.19;
            turned_around(on_model([0., 0., 9.]), Quat::from_rotation_x(angle))
        }
        Gun::Saw if charge < 0.11 => return None,
        Gun::Saw => {
            let seats = part(charge, 0.11, 0.43);
            let angle = -4.8 * (1. - part(charge, 0.11, 0.93));
            let blade = turned_around(on_model([27., 0., 6.]), Quat::from_rotation_y(angle));
            Transform::from_translation(Vec3::NEG_Y * (2.1 / TILE) * (1. - seats)) * blade
        }
        Gun::Arc | Gun::Lance => {
            let charged = part(charge, 0.22, 0.85);
            let travel = if weapon.gun == Gun::Lance { 9.6 } else { 1.12 };
            along((charged - 1.) * travel)
        }
        Gun::Scattergun | Gun::Longarm => return None,
    })
}

/// When the empty shells are gone and the new ones come.
const FRESH: f32 = 0.32;

/// The left barrel fires first and the right one fills first. A drum feeds
/// the same two chambers. Extra rounds stay inside it.
#[derive(Default)]
struct Breech {
    /// Barrels without a live round, counted from the left.
    missing: u32,
    /// How many were already empty when the gun last closed.
    empty: u32,
}

impl Breech {
    fn see(&mut self, loaded: u32) {
        let missing = 2_u32.saturating_sub(loaded);
        if missing < self.missing {
            self.empty = missing;
        }
        self.missing = missing;
    }

    /// The extractor pulls spent shells straight back until they clear
    /// the barrels, then they tumble apart.
    fn chambers(
        &self,
        reserve: u32,
        share: f32,
        slide: Transform,
        fresh: Option<Transform>,
    ) -> [Option<Transform>; 2] {
        [0, 1].map(|i| {
            let side = if i == 0 { -2.5 } else { 2.5 };
            let from = slide * Transform::from_translation(on_model([12.58, side, 6.]));
            if i >= self.missing {
                return Some(from);
            }
            if share < FRESH {
                if i < self.empty {
                    return None;
                }
                let t = (share - 0.108 - 0.009 * i as f32).max(0.) * 5.;
                let free = (t - 0.27).max(0.);
                let leaves = Transform::from_translation(on_model([
                    -31. * t,
                    14. * side * free,
                    free * (17. - 16. * free),
                ]))
                .with_rotation(
                    Quat::from_rotation_y(side * free * 2.3) * Quat::from_rotation_z(-5.1 * free),
                );
                return Some(from * leaves);
            }
            fresh
                .filter(|_| self.missing - i <= reserve)
                .map(|at| at * Transform::from_translation(on_model([0., side, 0.])))
        })
    }
}

/// The bolt of the rifle, this far drawn back. Says how far it is turned up as well.
fn bolt(back: f32) -> (Transform, f32) {
    let up = part(back, 0.0, 0.3);
    let slides = part(back, 0.3, 1.0);
    let axis = Vec3::Y * 5.6 / TILE;
    let turn = Quat::from_rotation_x(-0.9 * up);
    let place = Transform::from_translation(axis + Vec3::NEG_X * 9.0 * slides / TILE)
        .with_rotation(turn)
        * Transform::from_translation(-axis);
    (place, up)
}

/// When the bolt is all the way back in loading the rifle.
const DRAWN_BY: f32 = 0.2;

/// How far back it is then.
fn drawn_by(share: f32) -> f32 {
    between(share, [0.05, DRAWN_BY, 0.76, 0.94])
}

/// The same if it was not closed when the loading began.
fn still_drawn(drawn: f32, share: f32) -> f32 {
    match share < DRAWN_BY {
        true => drawn_by(share).max(drawn),
        false => drawn_by(share),
    }
}

fn rests(gun: Gun) -> Loading {
    Loading {
        tilts: hold([0.0; 3], [0.0; 3]),
        slide: Transform::IDENTITY,
        left: Some(at_the_front(gun)),
        right: None,
        brings: None,
    }
}

fn works_the_bolt(back: f32) -> Loading {
    let (slide, turned) = bolt(back);
    Loading {
        tilts: Hold {
            at: Vec3::new(-0.8, -0.4, 0.0) * turned,
            turn: Vec3::new(3.0, 5.0, 11.0) * turned,
        },
        slide,
        right: Some(at_the_bolt(slide)),
        ..rests(Gun::Longarm)
    }
}

fn at_the_bolt(slide: Transform) -> Grasp {
    let knob = on_model(reach_of(Gun::Longarm).joint);
    // The index finger is on the side of the gun, and the back of the hand above.
    let turn = Quat::from_rotation_x(0.5 - std::f32::consts::FRAC_PI_2);
    let out = turn * Vec3::NEG_Y * 2.5 / TILE;
    Grasp {
        place: slide * Transform::from_translation(knob + out).with_rotation(turn),
        grip: Grip::Bolt,
        on: On::Slide,
    }
}

fn with_rounds(palm: Transform) -> Grasp {
    Grasp {
        place: palm,
        grip: Grip::Open,
        on: On::Rounds,
    }
}

/// When something clicks into its place while a gun is loaded, and how hard.
fn clicks(gun: Gun) -> [(f32, f32); 2] {
    match gun {
        Gun::Nailer => [(0.16, 0.7), (0.72, 1.6)],
        Gun::Scattergun => [(0.12, 1.5), (0.55, 0.9)],
        Gun::Longarm => [(0.14, 0.8), (0.56, 1.4)],
        _ => [(0.16, 1.0), (0.66, 2.0)],
    }
}

/// What the hands do to a gun once this share of the time to load it is over. At the end it is where it was at
/// the beginning, since then it can shoot again.
fn loads(gun: Gun, share: f32) -> Loading {
    let reach = reach_of(gun);
    let at_the_gun = at_the_front(gun);
    let tilted = between(share, [0.0, 0.14, 0.86, 1.0]);
    let tilts = |at: [f32; 3], turn: [f32; 3]| Hold {
        at: Vec3::from(at) * tilted,
        turn: Vec3::from(turn) * tilted,
    };
    match gun {
        // The old magazine goes down and away with the hand, and a full one comes back with it.
        Gun::Nailer | Gun::Organ | Gun::Slag | Gun::Saw | Gun::Lance | Gun::Arc => {
            let [out, away, back, is_in] = match gun {
                Gun::Nailer => [0.14, 0.32, 0.46, 0.72],
                _ => [0.14, 0.34, 0.42, 0.66],
            };
            let gone = part(share, out, away) - part(share, back, is_in).powi(2);
            let slides = Vec3::new(-6.0, -34.0, -10.0) * gone / TILE;
            let has_it = (out - 0.06..is_in + 0.06).contains(&share);
            Loading {
                tilts: match gun {
                    Gun::Nailer => tilts([0.5, 2.4, -1.4], [4.0, 16.0, 20.0]),
                    _ => tilts([0.0, 2.6, -1.0], [4.0, 12.0, 16.0]),
                },
                slide: Transform::from_translation(slides),
                left: Some(if has_it {
                    at_the_magazine(gun)
                } else {
                    at_the_gun
                }),
                right: None,
                brings: None,
            }
        }
        // It breaks open, the empty chambers are filled, and it snaps shut.
        Gun::Scattergun => {
            let open = part(share, 0.03, 0.14) - part(share, 0.86, 0.99).powi(3);
            let slide = turned_around(on_model(reach.joint), Quat::from_rotation_z(-0.72 * open));
            // Line up with the mouths of the *open* barrels first, then
            // push straight along their axis. Their rims stay until it shuts.
            let reaches = part(share, 0.32, 0.46);
            let pushes = part(share, 0.46, 0.55);
            let aligned =
                slide * Transform::from_translation(on_model([4.1 + 8.48 * pushes, 0., 6.]));
            let rounds = Transform::from_translation(
                on_model([0., -11., 10.]).lerp(aligned.translation, reaches),
            )
            .with_rotation(Quat::from_rotation_y(-0.54).slerp(aligned.rotation, reaches));
            let palm = rounds
                * Transform::from_translation(on_model([-7.0 - 5.0 * pushes, -5.1, -3.2]))
                    .with_rotation(Quat::from_rotation_y(-0.51));
            Loading {
                tilts: tilts([1.0, 2.4, -1.6], [7.0, 13.0, -26.0]),
                slide,
                left: match share {
                    ..0.17 | 0.7.. => Some(Grasp {
                        on: On::Slide,
                        ..at_the_gun
                    }),
                    0.3..0.6 => Some(with_rounds(palm)),
                    _ => None,
                },
                right: None,
                brings: (share >= 0.33).then_some(rounds),
            }
        }
        // The right hand draws the bolt back, the left one presses the rounds into the side gate.
        Gun::Longarm => {
            let (slide, _) = bolt(drawn_by(share));
            let pushes = part(share, 0.4, 0.56);
            let rounds = Transform::from_translation(on_model([5.8, -12.4 + 10.1 * pushes, 4.6]))
                .with_rotation(Quat::from_rotation_y(-0.32 * (1. - pushes)));
            let palm = rounds
                * Transform::from_translation(on_model([-1.3, -4.43, -0.6]))
                    .with_rotation(Quat::from_rotation_x(1.33));
            let has_bolt = (0.04..0.24).contains(&share) || (0.68..0.96).contains(&share);
            Loading {
                tilts: tilts([-0.5, 0.4, -1.0], [5.0, 7.0, 13.0]),
                slide,
                left: match share {
                    ..0.12 | 0.72.. => Some(at_the_gun),
                    0.3..0.62 => Some(with_rounds(palm)),
                    _ => None,
                },
                right: has_bolt.then(|| at_the_bolt(slide)),
                brings: (0.34..0.57).contains(&share).then_some(rounds),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How deep a place is in a shape of closed pieces, in pixels of the fine models.
    fn depth_in(shape: &[[Vec3; 3]], at: Vec3) -> f32 {
        let way = Vec3::new(0.013, 1.0, 0.008).normalize();
        let (mut turns, mut nearest) = (0, f32::MAX);
        for [a, b, c] in shape {
            let Some(out) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            let is_over = |at: Vec3| {
                let mut sides = [(a, b), (b, c), (c, a)].into_iter();
                sides.all(|(from, to)| (to - from).cross(at - from).dot(out) >= 0.0)
            };
            let leaves = way.dot(out);
            let far = (a - at).dot(out) / leaves;
            if far > 0.0 && is_over(at + way * far) {
                turns += leaves.signum() as i32;
            }
            let above = (at - a).dot(out);
            let gap = if is_over(at - out * above) {
                above.abs()
            } else {
                at.distance(*a)
            };
            nearest = nearest.min(gap);
        }
        if turns == 0 { 0.0 } else { nearest * TILE }
    }

    #[test]
    fn no_hand_is_stuck_in_a_gun() {
        std::thread::scope(|all| {
            for gun in Gun::ALL {
                all.spawn(move || is_held_outside(gun));
            }
        });
    }

    fn is_held_outside(gun: Gun) {
        let whole = [gun_frame(gun), gun_slide(gun)];
        let mut shape = Vec::new();
        for shell in &whole {
            let corner = |index: u32| Vec3::from(shell.places[index as usize]);
            let sides = shell.indices.as_chunks::<3>().0.iter();
            shape.extend(sides.map(|side| side.map(corner)));
        }
        let mut hands = vec![(-1.0, at_the_front(gun)), (1.0, at_the_trigger(gun))];
        if !matches!(gun, Gun::Scattergun | Gun::Longarm) {
            hands.push((-1.0, at_the_magazine(gun)));
        }
        for (side, grasp) in hands {
            let mut corners = hand(Skin::Officer, side, grasp.grip).in_hand().places;
            // Several sides meet in each.
            corners.sort_by(|a, b| a.partial_cmp(b).unwrap());
            corners.dedup();
            for corner in corners {
                let deep = depth_in(&shape, grasp.place.transform_point(corner.into()));
                // A glove gives way a little.
                assert!(deep < 1.5, "{gun:?} {:?}: {deep} at {corner:?}", grasp.grip);
            }
        }
    }

    #[test]
    fn the_bolt_stays_back_when_loading_begins_right_after_a_shot() {
        for drawn in [0.1, 0.5, 1.0] {
            let mut last = drawn;
            for step in 0..=30 {
                let back = still_drawn(drawn, step as f32 * 0.01);
                assert!(back >= last, "{drawn}: from {last} to {back}");
                last = back;
            }
            assert_eq!(last, 1.0);
        }
    }

    /// The rules count a blow with the click. A bar that gets there later would hit the air.
    #[test]
    fn the_bar_meets_what_it_hits_within_two_steps_and_is_ready_for_the_next_blow() {
        for freeze in [0, 3, 8] {
            let mut swing = Swing::default();
            let mut left = SWING_SECONDS;
            swing.go_on(left, freeze, true, false, SECONDS);
            for _ in 0..2 {
                swing.go_on(left, freeze, true, false, SECONDS);
            }
            let meets = ARCS[0].meets.at;
            let away = swing.at().at.distance(meets);
            assert!(away < 6.0, "{freeze}: {away} pixels away");
            // The world stands still for so many steps before the time goes on.
            for step in 0.. {
                left = if step < freeze { left } else { left - SECONDS };
                if left <= 0.0 {
                    break;
                }
                swing.go_on(left, freeze, true, false, SECONDS);
            }
            assert!(swing.at().at.z < 1.0, "{freeze}: on the wrong side");
        }
    }

    #[test]
    fn the_bar_does_not_go_through_what_stops_it() {
        let mut swing = Swing::default();
        let mut left = SWING_SECONDS;
        swing.go_on(left, 0, false, false, SECONDS);
        swing.bounce();
        let mut farthest = f32::MAX;
        while left > 0.0 {
            farthest = farthest.min(swing.at().at.z);
            left -= SECONDS;
            swing.go_on(left, 0, false, false, SECONDS);
        }
        let stops_at = ARCS[0].meets.at.z;
        assert!(farthest > stops_at - 1.0, "{farthest} and not {stops_at}");
    }

    #[test]
    fn the_flash_is_at_the_front_of_the_barrel_even_after_an_upgrade() {
        use crate::art::arsenal::whole_gun;
        for gun in Gun::ALL {
            let mut held = Held::full(gun);
            for extended in [false, true] {
                let shape = if extended {
                    held.parts[Part::Barrel.place()] = Some(Part::Barrel);
                    on_the_gun(gun, Part::Barrel)
                } else {
                    whole_gun(gun)
                };
                let end = shape.places.iter().map(|p| p[0]).fold(0., f32::max);
                let flash = muzzle_of(held).x;
                assert!(
                    (flash - end).abs() * TILE < 0.3,
                    "{gun:?} extended={extended}: {flash} vs {end}"
                );
            }
        }
    }

    #[test]
    fn a_single_shell_stays_in_its_barrel_on_the_next_reload() {
        let mut breech = Breech::default();
        let mut open = |loaded, share| {
            breech.see(loaded);
            let pose = loads(Gun::Scattergun, share);
            breech.chambers(1, share, pose.slide, pose.brings)
        };
        let [empty, live] = open(0, 0.62);
        // Found another round without firing. There is nothing to eject.
        let [left, kept] = open(1, 0.2);
        assert!(empty.is_none() && left.is_none());
        let movement = live
            .unwrap()
            .translation
            .distance(kept.unwrap().translation);
        assert!(movement < 1e-5, "the live round moved {movement} tiles");
        let filled = open(1, 0.62);
        assert!(filled[0].is_some());
        assert_eq!(filled[1], kept);
        assert!(open(1, 0.95).iter().all(Option::is_some));
    }

    #[test]
    fn the_drum_feeds_the_barrels_before_the_reload() {
        let mut gun = Held::full(Gun::Scattergun);
        gun.parts[Part::Drum.place()] = Some(Part::Drum);
        let mut breech = Breech::default();
        let pose = loads(gun.gun, 0.32);
        for loaded in (1..=gun.holds()).rev() {
            breech.see(loaded);
            let shells = breech.chambers(1, 0.32, pose.slide, pose.brings);
            assert!(shells[1].is_some());
            assert_eq!(shells[0].is_some(), loaded >= 2);
        }
        let pose = loads(gun.gun, 0.62);
        let filled = breech.chambers(1, 0.62, pose.slide, pose.brings);
        assert!(filled.iter().all(Option::is_some));
    }

    #[test]
    fn what_a_new_magazine_fills_does_not_jump_when_the_loading_is_over() {
        for gun in Gun::ALL {
            let full = Held::full(gun);
            for loaded in 0..full.loaded {
                let last = mechanism(Held { loaded, ..full }, f32::INFINITY, 1.0, 500);
                assert_eq!(last, mechanism(full, f32::INFINITY, 0.0, 500), "{gun:?}");
            }
        }
    }

    #[test]
    fn a_loaded_gun_is_as_it_was_before() {
        for gun in Gun::ALL {
            for share in [0.0, 1.0] {
                let done = loads(gun, share);
                assert!(done.tilts.at.length() < 0.01, "{gun:?} {share}");
                assert!(done.slide.translation.length() < 0.01, "{gun:?} {share}");
            }
        }
    }
}
