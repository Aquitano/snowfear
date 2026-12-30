use bevy::{math::ops, prelude::*};

use crate::{
    arms::{Held, SWING_SECONDS},
    art::{
        Art, Look,
        figures::{Legs, Pose, Tool},
        models::FLOOR,
    },
    blood::bleed,
    body::{Stance, legs_under, spawn_above, spawn_worn},
    cold::Exposure,
    controls::{Button, Controls},
    effects::{Effects, STRUCK, Say, flash},
    furnish::Placing,
    ground::{Ground, Side},
    interact::Target,
    iso::{Layer, Nudge, Pos, project, screen_to_tile_direction, visible_if},
    lamps::Soft,
    learn::{Perk, Recipe},
    menu::Menu,
    mouse::Aim,
    natives::Harm,
    rival::leap_from,
    run::{Ending, Journey, Run, Toll},
    sound::{By, Cue, by},
    station,
    strangers::{EMBERS, Leap, Stranger},
    traces::Treads,
    train::{CARS, DOOR_HALF, TRAIN_WIDTH, car_at, nearest_door},
    view::{Glow, Mood},
};

#[derive(Component, Clone, Debug)]
pub struct Player {
    /// 0 or 1. Alone it is always the first.
    pub who: usize,
    pub aboard: bool,
    /// Where the upper body is turned.
    pub facing: Vec2,
    /// Where the feet go.
    pub feet: Vec2,
    /// Tiles since they last stood still.
    pub stride: f32,
    /// Counts down through the visible swing, then through the recovery.
    pub swing: f32,
    /// Seconds for which a click on the bar still counts as one that has just come.
    pub clicked: f32,
    /// Knocked off balance.
    pub dazed: f32,
    /// Seconds in which nothing hurts, right after something did. A crowd takes turns.
    pub spared: f32,
    /// Pushed this way, in tiles per second.
    pub shove: Vec2,
    pub dash: Option<Dash>,
    /// Seconds until the next dash.
    pub rests: f32,
    /// Direction at the instant Space went down near the end of recovery.
    pub queued_dash: Option<Vec2>,
    /// On the way from one train to the other.
    pub leap: Option<Leap>,
    pub tram: Option<crate::expedition::Ride>,
    /// The hands have done something in this step already.
    pub busy: bool,
    /// The button went down on something outside, and strikes at it until it comes up.
    pub is_breaking: bool,
    /// Seconds the hands still reach forward, and the gun still jumps.
    pub reach: f32,
    pub recoil: f32,
    /// Seconds in which somebody who has just shot walks slower.
    pub steadies: f32,
    /// What they are about to put down.
    pub placing: Option<Placing>,
    /// Something hunts aboard.
    pub is_threatened: bool,
    /// Has fallen, and opens the eyes on the sickbed.
    pub wakes: bool,
    /// Sits at the route table until the stop comes or something happens.
    pub is_resting: bool,
    /// Seconds until the next drop falls from a wound.
    pub drips_in: f32,
    /// Seconds on the ice of a lake since they last stood on something else.
    pub on_ice: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Dash {
    pub way: Vec2,
    left: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            who: 0,
            aboard: true,
            facing: Vec2::Y,
            feet: Vec2::Y,
            stride: 0.0,
            swing: 0.0,
            clicked: 0.0,
            dazed: 0.0,
            spared: 0.0,
            shove: Vec2::ZERO,
            dash: None,
            rests: 0.0,
            queued_dash: None,
            leap: None,
            tram: None,
            busy: false,
            is_breaking: false,
            reach: 0.0,
            recoil: 0.0,
            steadies: 0.0,
            placing: None,
            is_threatened: false,
            wakes: false,
            is_resting: false,
            drips_in: 0.0,
            on_ice: 0.0,
        }
    }
}

impl Player {
    /// Nothing touches somebody who dashes.
    pub fn is_dashing(&self) -> bool {
        self.dash.is_some()
    }

    /// At the open side an early jump must not turn into a dodge.
    pub fn can_queue_dash(&self, run: &Run, at: Vec2) -> bool {
        self.rests <= DASH_BUFFER && leap_from(run, self.aboard, at).is_none()
    }

    /// `Target::work` with the hands stretched out to it.
    pub fn work(&mut self, target: &mut Target, is_at_it: bool, dt: f32, seconds: f32) -> bool {
        if is_at_it {
            self.reach = 0.2;
        }
        target.work(is_at_it, dt, seconds)
    }
}

const OWN_LIGHT: f32 = 0.42;
const OWN_RADIUS: f32 = 104.0;
const DASH_SECONDS: f32 = 0.17;
const DASH_SPEED: f32 = 10.0;
pub const DASH_RESTS: f32 = 1.1;
/// The share of the walk that is left right after a shot.
const SHOOTING_PACE: f32 = 0.6;
/// How early a tap for the next dodge can come, in seconds of game time.
pub const DASH_BUFFER: f32 = 0.1;
/// Seconds after a click with the bar in which a dash still waits.
const BLOW_COMMITS: f32 = 0.12;
const LEAP_SECONDS: f32 = 0.42;
/// How much of a blow gets through the padded coat.
const COAT_TAKES: f32 = 0.8;

pub fn spawn_player(commands: &mut Commands, art: &Art, run: &Run) {
    // Two beside each other, and the next two beside them.
    let place = UVec2::new(run.turn() as u32 / 2, run.turn() as u32 % 2).as_vec2();
    let stance = Stance::of(run.skin());
    let player = commands
        .spawn((
            crate::InRun,
            Player {
                who: run.turn(),
                ..default()
            },
            Target::default(),
            Exposure::default(),
            Treads::default(),
            Pos::new(1.5 + place.x, 1.8 + 1.2 * place.y, FLOOR),
            Layer::Train,
            art.sprite(stance.look()),
            stance,
            Soft,
            Glow::new(Vec3::new(1.0, 0.82, 0.58), OWN_RADIUS, OWN_LIGHT)
                .flickers(0.05)
                .lifted(18.0),
        ))
        .id();
    spawn_above(commands, art, player);
    spawn_worn(commands, art, player);
}

/// Aboard, the player's own light only shows where the lamps are out.
pub fn dim_own_light(mood: Res<Mood>, run: Res<Run>, player: Single<(&Player, &Pos, &mut Glow)>) {
    let (player, at, mut glow) = player.into_inner();
    let lamps = mood.lamps[car_at(at.tile.y).min(CARS - 1)];
    let (power, radius) = match (
        run.has_made(Recipe::PitLamp),
        run.has_built(crate::train::Kind::Lantern),
    ) {
        (true, _) => (0.95, 185.0),
        (false, true) => (0.55, 132.0),
        (false, false) => (OWN_LIGHT, OWN_RADIUS),
    };
    glow.radius = radius;
    glow.power = power * if player.aboard { 1.0 - lamps } else { 1.0 };
}

/// Takes the hands off whatever the last step was about.
pub fn free_hands(
    mut controls: ResMut<Controls>,
    mut run: ResMut<Run>,
    menu: Res<Menu>,
    mut player: Single<&mut Player>,
) {
    run.me.is_out = !player.aboard;
    if run.tries.flying && !menu.is_open() {
        let is_paused = controls.pause;
        controls.only_walk();
        controls.pause = is_paused;
    }
    if run.me.fallen.is_some() {
        controls.lie_still();
        // Takes everything out of the hands, and closes what is open.
        player.dazed = 0.2;
    }
    player.busy = run.expedition.field.active(player.who) == Some(crate::stops::Land::Waste);
    player.is_breaking &= controls.of(Button::Use).held;
}

pub fn walk(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    aim: Res<Aim>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Pos), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &Pos), Without<Player>>,
) {
    let dt = time.delta_secs().min(0.05);
    let (mut player, mut pos) = player.into_inner();
    player.swing = (player.swing - dt).max(0.0);
    player.clicked = (player.clicked - dt).max(0.0);
    player.dazed = (player.dazed - dt).max(0.0);
    player.spared = (player.spared - dt).max(0.0);
    player.rests = (player.rests - dt).max(0.0);
    player.reach = (player.reach - dt).max(0.0);
    player.recoil = (player.recoil - dt).max(0.0);
    player.steadies = (player.steadies - dt).max(0.0);
    if run.tries.flying
        && let Journey::Docked(stop) = run.journey
    {
        let way = match menu.is_open() {
            true => Vec2::ZERO,
            false => screen_to_tile_direction(controls.walk),
        };
        crate::tryout::fly(&mut player, &mut pos, stop, way, dt);
        return;
    }
    if let Some(ride) = player.tram.take()
        && ride.advance(&mut player, &mut pos, &run, dt, &mut cues)
    {
        return;
    }

    if let Some(leap) = &mut player.leap {
        let (place, is_over) = leap.go_on(dt);
        let aboard = leap.aboard;
        *pos = place;
        if is_over {
            player.leap = None;
            player.aboard = aboard;
            pos.height = FLOOR;
            effects.jolt(4.0);
            cues.write(by(Cue::Lands));
        }
        return;
    }
    if crate::expedition::kit::tow(
        &mut run.expedition.field,
        &mut player,
        &mut pos,
        &ground,
        dt,
    ) {
        return;
    }
    if player.shove.length() > 0.2 {
        let step = player.shove * dt;
        pos.tile = ground.slide(pos.tile, step, player.aboard);
        player.shove *= ops::exp(-11.0 * dt);
    }

    let wants = screen_to_tile_direction(controls.walk);
    let direction = if menu.is_open() { Vec2::ZERO } else { wants };
    if let Some(dash) = &mut player.dash {
        dash.left -= dt;
        let (way, left) = (dash.way, dash.left);
        // Give a dash the same corner correction as walking. Only a straight dash can
        // take a step onto the train mid-dodge. A diagonal dodge along the hull stays out.
        let step = way * DASH_SPEED * dt;
        if way.x.abs() > 0.9
            && player.may_step(&run)
            && let Some(to) = ground.through_door(pos.tile, player.aboard, step)
        {
            step_across(&mut player, &mut run, &mut pos, to, &mut cues);
        } else {
            pos.tile = ground.walk(pos.tile, step, player.aboard);
        }
        let (sprite, anchor) = art.sprite(Look::Dot);
        let color = Color::srgba(0.86, 0.92, 0.97, 0.8);
        commands.spawn((
            crate::InRun,
            Sprite {
                color,
                custom_size: Some(Vec2::splat(3.0)),
                ..sprite
            },
            anchor,
            crate::effects::Particle {
                drift: -way,
                rise: 20.0,
                gravity: 90.0,
                left: 0.3,
            },
            Pos::at(pos.tile, pos.height + 6.0),
            ground.side(player.aboard).layer(),
            Nudge(-0.5),
        ));
        if run.has(Perk::Slip) {
            for (mut other, at) in &mut strangers {
                let is_met = at.tile.distance(pos.tile) < 0.8 && ground.is_clear(pos.tile, at.tile);
                if other.can_be_hurt() && is_met {
                    let damage = other.takes(Harm::Bar, run.blow() * 0.35);
                    other.hurt(damage, way * 3.0, false, Some(run.turn()));
                }
            }
        }
        if left <= 0.0 {
            player.dash = None;
        }
        return;
    }
    let free = player.dazed == 0.0 && !menu.is_open() && !player.is_resting;
    let jumps = free && controls.of(Button::Dash).just;
    if !free || run.carries_the_core() || jumps {
        player.queued_dash = None;
    }
    // Only a fresh press can take the door or jump between trains.
    let is_hunted = jumps && strangers.iter().any(|(other, _)| other.is_hunting());
    if jumps && let Some(crossing) = player.crossing(&run, &ground, &controls, pos.tile, is_hunted)
    {
        let home = !player.aboard;
        match crossing {
            Crossing::Leap(to) => {
                cues.write(by(Cue::Leaps));
                leap(&mut player, pos.tile, to, home);
            }
            Crossing::Door(to) => {
                step_across(&mut player, &mut run, &mut pos, to, &mut cues);
            }
        }
        return;
    }
    if jumps
        && !run.carries_the_core()
        && (player.rests == 0.0 || player.can_queue_dash(&run, pos.tile))
    {
        player.queued_dash = Some(if direction == Vec2::ZERO {
            player.facing
        } else {
            direction
        });
    }
    // A blow goes on until the bar has met something.
    if player.rests == 0.0
        && player.swing <= SWING_SECONDS - BLOW_COMMITS
        && let Some(way) = player.queued_dash.take()
    {
        let farther = if run.has(Perk::Slip) { 1.45 } else { 1.0 };
        player.dash = Some(Dash {
            way,
            left: DASH_SECONDS * farther,
        });
        player.rests = DASH_RESTS;
        if !player.aboard {
            run.make_sound(1.0);
        }
        cues.write(by(Cue::Dashes));
        return;
    }

    // The eyes follow the pointer, whichever way the feet go.
    let looks_at = aim.at.map(|at| at - pos.tile).and_then(Vec2::try_normalize);
    if player.swing == 0.0 && !menu.is_open() {
        player.facing = looks_at
            .or(direction.try_normalize())
            .unwrap_or(player.facing);
    }
    if direction == Vec2::ZERO || player.dazed > 0.0 {
        player.stride = 0.0;
        return;
    }
    player.feet = direction;
    let slowed = if player.swing > 0.0 { 0.6 } else { 1.0 };
    // Back to full speed over the last moment and not at once.
    let slowed = slowed * 1.0.lerp(SHOOTING_PACE, (player.steadies / 0.15).min(1.0));
    let before = pos.tile;
    let terrain = crate::expedition::pace(&run, &player, before);
    let step = direction * run.walking_speed() * slowed * terrain * dt;
    if free
        && player.may_step(&run)
        && let Some(to) = ground.through_door(before, player.aboard, step)
    {
        step_across(&mut player, &mut run, &mut pos, to, &mut cues);
    } else {
        pos.tile = ground.walk(before, step, player.aboard);
    }
    let moved = pos.tile.distance(before);
    player.stride = if moved > 0.0 {
        player.stride + moved
    } else {
        0.0
    };
}

fn step_across(
    player: &mut Player,
    run: &mut Run,
    pos: &mut Pos,
    to: Vec2,
    cues: &mut MessageWriter<By>,
) {
    player.aboard = !player.aboard;
    // Somebody else could drive off in this same step.
    run.me.is_out = !player.aboard;
    player.queued_dash = None;
    player.facing = if player.aboard { Vec2::NEG_X } else { Vec2::X };
    pos.tile = to;
    cues.write(by(if player.aboard {
        Cue::StepIn
    } else {
        Cue::StepOut
    }));
}

#[derive(Clone, Copy)]
pub enum Crossing {
    Door(Vec2),
    Leap(Vec2),
}

impl Crossing {
    pub fn landing(self) -> Pos {
        match self {
            Self::Door(to) => Pos::at(to, step_height(to.x)),
            Self::Leap(to) => Pos::at(to, FLOOR),
        }
    }
}

fn step_height(x: f32) -> f32 {
    (FLOOR - (x - TRAIN_WIDTH - 0.4) * 16.0).clamp(0.0, FLOOR)
}

impl Player {
    fn may_step(&self, run: &Run) -> bool {
        run.is_docked()
            && run.rival.phase.is_none()
            && self.placing.is_none()
            && self.dazed == 0.0
            && run.me.fallen.is_none()
    }

    /// The same decision for the next Space press, its prompt and its landing mark.
    pub fn crossing(
        &self,
        run: &Run,
        ground: &Ground,
        controls: &Controls,
        at: Vec2,
        is_hunted: bool,
    ) -> Option<Crossing> {
        if self.dazed > 0.0 || self.dash.is_some() || self.leap.is_some() || run.me.fallen.is_some()
        {
            return None;
        }
        let direction = screen_to_tile_direction(controls.walk);
        if let Some(to) = leap_from(run, self.aboard, at) {
            let across = direction == Vec2::ZERO || direction.x * (to.x - at.x) > 0.0;
            if !across || self.rests > 0.0 || run.carries_the_core() {
                return None;
            }
            return Some(Crossing::Leap(if self.aboard {
                to
            } else {
                ground.landing(to.y)
            }));
        }
        let door = nearest_door(at.y);
        if !self.may_step(run)
            || (at.x - door.x).abs() > 1.55
            || (at.y - door.y).abs() > DOOR_HALF + 0.45
        {
            return None;
        }
        // Point at the door itself, from the step to the lamp, even from the snow below it.
        let pointed = controls.cursor.place().is_some_and(|cursor| {
            let offset = cursor - project(door, FLOOR);
            offset.x.abs() <= 20.0 && (-10.0..=46.0).contains(&(offset.y - offset.x * 0.5))
        });
        let beyond = door + Vec2::X * if self.aboard { 0.7 } else { -0.6 };
        let way = beyond - at;
        // Along the train is a dodge. In a chase only straight at the door leads through it.
        let is_meant = direction == Vec2::ZERO
            || direction.x * way.x > 0.0
                && (direction.x.abs() > 0.9 || (!is_hunted && direction.dot(way) > 0.0));
        if !is_meant && !pointed {
            return None;
        }
        ground.door_landing(at, self.aboard).map(Crossing::Door)
    }
}

fn leap(player: &mut Player, from: Vec2, to: Vec2, aboard: bool) {
    player.dash = None;
    player.facing = (to - from).normalize_or(player.facing);
    player.leap = Some(Leap {
        from,
        to,
        at: 0.0,
        seconds: LEAP_SECONDS,
        aboard,
    });
}

/// Takes warmth out of the player, with all that belongs to it. Says whether it got through.
pub fn hurt(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    player: &mut Player,
    effects: &mut Effects,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
    at: Pos,
    (damage, toll): (f32, Toll),
    push: Vec2,
) -> bool {
    let is_safe = player.is_dashing()
        || player.leap.is_some()
        || player.spared > 0.0
        || run.me.fallen.is_some();
    if is_safe || run.ending.is_some() {
        return false;
    }
    player.spared = 0.55;
    let is_padded = toll == Toll::Strangers && run.has_made(Recipe::Coat);
    let damage = damage * if is_padded { COAT_TAKES } else { 1.0 };
    let is_struck = toll == Toll::Strangers;
    let damage = damage * if is_struck { run.brutality() } else { 1.0 };
    run.lose(damage, toll);
    player.dazed = player.dazed.max(0.16);
    player.shove += push;
    let is_here = run.turn() == effects.here;
    // 1 for the hardest ones.
    let force = (damage / 30.0).clamp(0.3, 1.0);
    if is_here {
        let way = project(push, 0.0).normalize_or_zero();
        effects.jolt(3.0 + 7.0 * force);
        effects.kick = way * (5.0 + 9.0 * force);
        effects.blow = -way * (0.45 + 0.55 * force);
        cues.write(By(Cue::Grabbed, 1.15 - 0.3 * force));
    }
    flash(commands, at, EMBERS, 70.0, 3.0, 0.16);
    effects.freeze(3);
    let side = if player.aboard {
        Side::Train
    } else {
        Side::Snow
    };
    let side = if at.height > 0.0 && !player.aboard {
        Side::Deck
    } else {
        side
    };
    bleed(commands, art, at, side);
    if run.me.warmth > 0.0 {
        return true;
    }
    if run.gets_up_again() {
        run.me.got_up = true;
        run.me.warmth = run.max_warmth() * 0.5;
        run.me.is_wounded = false;
        player.wakes = true;
        if is_here {
            say.write(Say::new("Everything goes white."));
            effects.jolt(9.0);
        }
        return false;
    }
    run.fall(Ending::Killed);
    cues.write(by(Cue::Collapse));
    true
}

pub fn direction_index(facing: Vec2) -> u8 {
    let eighth = facing.to_angle() / std::f32::consts::FRAC_PI_4;
    (eighth.round() as i32).rem_euclid(8) as u8
}

impl Player {
    fn pose(&self, held: Option<Held>, load: f32, seconds: f32) -> Pose {
        match held {
            _ if self.dazed > 0.0 => Pose::Hurt,
            // The blow lands with the click, and the picture stands still in that moment.
            _ if self.is_swinging() => Pose::Strikes,
            _ if self.swing > 0.0 => Pose::Follows,
            _ if self.placing.is_some() => Pose::Carries,
            _ if self.reach > 0.0 => Pose::Reaches,
            Some(held) => Pose::with(held.gun),
            None if load > 0.6 => Pose::Carries,
            None if self.stride == 0.0 && seconds % 2.4 > 1.4 => Pose::Breathing,
            None => Pose::Idle,
        }
    }

    /// Where the legs are turned, and what they do.
    fn legs(&self) -> (u8, Legs) {
        let facing = direction_index(self.facing);
        if self.is_dashing() || self.leap.is_some() {
            let way = self.dash.map_or(self.facing, |dash| dash.way);
            return (direction_index(way), Legs::Dash);
        }
        if self.stride == 0.0 {
            return (facing, Legs::Stand);
        }
        legs_under(facing, direction_index(self.feet), self.stride)
    }
}

pub fn pose_player(
    time: Res<Time>,
    run: Res<Run>,
    ground: Res<Ground>,
    player: Single<(
        &Player,
        &Target,
        &mut Pos,
        &mut Layer,
        &mut Stance,
        &mut Visibility,
    )>,
) {
    /// Pixels a gun hangs lower while it is loaded, or while the hands have something else to do.
    const LOADS_LOWER: f32 = 4.0;
    const RESTS_LOWER: f32 = 6.0;
    let (player, target, mut pos, mut layer, mut stance, mut visibility) = player.into_inner();
    visibility.set_if_neq(visible_if(!run.me.is_gone));
    let side = ground.side(player.aboard);
    if player.leap.is_none() && player.tram.is_none() {
        pos.height = match side {
            Side::Train | Side::Deck => FLOOR,
            // Down the step beside the door.
            Side::Snow => step_height(pos.tile.x),
        };
    }
    let behind_roof = match side {
        Side::Snow => station::behind_roof(&run, pos.tile),
        Side::Train => player.leap.is_none() && run.rival.hides(pos.tile),
        Side::Deck => false,
    };
    layer.set_if_neq(match player.leap {
        Some(_) => Layer::NearSide,
        None if behind_roof => Layer::Silhouette,
        None => side.layer(),
    });
    let color = match run.warmth_share() {
        _ if run.me.fallen.is_some() => Color::srgb(0.76, 0.9, 1.14),
        _ if player.dazed > 0.0 => STRUCK,
        _ if player.is_dashing() => Color::srgb(1.3, 1.4, 1.6),
        ..15.0 => Color::srgb(0.76, 0.9, 1.14),
        ..35.0 => Color::srgb(0.86, 0.95, 1.12),
        _ => Color::WHITE,
    };
    let color = if behind_roof {
        color.with_alpha(0.7)
    } else {
        color
    };
    let held = run.me.gun();
    let load = run.me.bag.len() as f32 / run.bag_size() as f32;
    let carrying = run.carries_the_core();
    let pose = if carrying {
        Pose::Carries
    } else {
        player.pose(held, load, time.elapsed_secs())
    };
    let (way, legs) = player.legs();
    let back = -project(player.facing, 0.0).normalize_or_zero() * player.recoil * 30.0;
    let lowered = match target.action {
        Some(_) => RESTS_LOWER,
        None if run.me.loading > 0.0 => LOADS_LOWER,
        None => 0.0,
    };
    let wanted = Stance {
        skin: run.skin(),
        way,
        legs,
        facing: direction_index(player.facing),
        pose,
        tool: match pose {
            _ if carrying => None,
            Pose::Pistol | Pose::LongGun => held.map(|held| Tool::Gun(held.gun)),
            _ => Some(Tool::Bar),
        },
        shift: back - Vec2::Y * lowered,
        color,
        is_dead: run.is_down(),
        ..*stance
    };
    stance.set_if_neq(wanted);
}
