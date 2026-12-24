use bevy::{prelude::*, sprite::Anchor};

use crate::{
    arms::{Held, SWING_SECONDS},
    art::{
        Art, Look,
        figures::{Figures, Half, Legs, Pose},
        models::FLOOR,
    },
    blood::bleed,
    cold::Exposure,
    controls::{Button, Controls},
    effects::{Effects, Say},
    furnish::Placing,
    ground::{Ground, Side},
    interact::Target,
    iso::{Layer, Nudge, Pos, screen_to_tile_direction},
    lamps::Soft,
    learn::Perk,
    menu::Menu,
    mouse::Aim,
    run::{Ending, Run},
    sound::{By, Cue, by},
    strangers::{Leap, Stranger},
    traces::Treads,
    train::{CARS, TRAIN_WIDTH, car_at},
    view::{Glow, Mood},
};

#[derive(Component, Clone, Debug)]
pub struct Player {
    pub aboard: bool,
    /// Where the upper body is turned.
    pub facing: Vec2,
    /// Where the feet go.
    pub feet: Vec2,
    pub stride: f32,
    /// Counts down through the visible swing, then through the recovery.
    pub swing: f32,
    /// Knocked off balance.
    pub dazed: f32,
    /// Seconds in which nothing hurts, right after something did. A crowd takes turns.
    pub spared: f32,
    /// Pushed this way, in tiles per second.
    pub shove: Vec2,
    pub dash: Option<Dash>,
    /// Seconds until the next dash.
    pub rests: f32,
    /// On the way from one train to the other.
    pub leap: Option<Leap>,
    /// The hands have done something in this step already.
    pub busy: bool,
    /// The key went down on something outside, and strikes at it until it comes up.
    pub is_breaking: bool,
    /// Seconds the hands still reach forward, and the gun still jumps.
    pub reach: f32,
    pub recoil: f32,
    /// What they are about to put down.
    pub placing: Option<Placing>,
    /// Something hunts aboard.
    pub is_threatened: bool,
    /// Seconds until the next drop falls from a wound.
    pub drips_in: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Dash {
    way: Vec2,
    left: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            aboard: true,
            facing: Vec2::Y,
            feet: Vec2::Y,
            stride: 0.0,
            swing: 0.0,
            dazed: 0.0,
            spared: 0.0,
            shove: Vec2::ZERO,
            dash: None,
            rests: 0.0,
            leap: None,
            busy: false,
            is_breaking: false,
            reach: 0.0,
            recoil: 0.0,
            placing: None,
            is_threatened: false,
            drips_in: 0.0,
        }
    }
}

impl Player {
    /// Nothing touches somebody who dashes.
    pub fn is_dashing(&self) -> bool {
        self.dash.is_some()
    }
}

/// The upper body of the player. It stands where the legs stand and turns by itself.
#[derive(Component)]
pub struct Torso;

const OWN_LIGHT: f32 = 0.42;
const DASH_SECONDS: f32 = 0.17;
const DASH_SPEED: f32 = 13.0;
const DASH_RESTS: f32 = 0.75;
const LEAP_SECONDS: f32 = 0.42;

pub fn spawn_player(commands: &mut Commands, art: &Art, run: &Run) {
    commands.spawn((
        crate::InRun,
        Player::default(),
        Target::default(),
        Exposure::default(),
        Treads::default(),
        Pos::new(1.5, 1.8, FLOOR),
        Layer::Train,
        art.sprite(Look::Survivor {
            skin: run.skins[0],
            direction: 2,
            frame: 0,
            load: 0,
            bar: true,
        }),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.82, 0.58),
            radius: 104.0,
            power: OWN_LIGHT,
            flicker: 0.05,
            lift: 18.0,
            in_train: false,
            halo: None,
        },
    ));
    commands.spawn((
        crate::InRun,
        Torso,
        Pos::new(1.6, 2.2, FLOOR),
        Layer::Train,
        Nudge(0.3),
        art.sprite(Look::Dot),
    ));
}

/// Aboard, the player's own light only shows where the lamps are out.
pub fn dim_own_light(mood: Res<Mood>, player: Single<(&Player, &Pos, &mut Glow)>) {
    let (player, at, mut glow) = player.into_inner();
    let lamps = mood.lamps[car_at(at.tile.y).min(CARS - 1)];
    glow.power = OWN_LIGHT * if player.aboard { 1.0 - lamps } else { 1.0 };
}

/// Takes the hands off whatever the last step was about.
pub fn free_hands(controls: Res<Controls>, mut player: Single<&mut Player>) {
    player.busy = false;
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
    run: Res<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Pos), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &Pos), Without<Player>>,
) {
    let dt = time.delta_secs().min(0.05);
    let (mut player, mut pos) = player.into_inner();
    player.swing = (player.swing - dt).max(0.0);
    player.dazed = (player.dazed - dt).max(0.0);
    player.spared = (player.spared - dt).max(0.0);
    player.rests = (player.rests - dt).max(0.0);
    player.reach = (player.reach - dt).max(0.0);
    player.recoil = (player.recoil - dt).max(0.0);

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
    if player.shove.length() > 0.2 {
        let step = player.shove * dt;
        pos.tile = ground.slide(pos.tile, step, player.aboard);
        player.shove *= (-11.0 * dt).exp();
    }

    let wants = screen_to_tile_direction(controls.walk);
    let direction = if menu.is_open() { Vec2::ZERO } else { wants };
    if let Some(dash) = &mut player.dash {
        dash.left -= dt;
        let (way, left) = (dash.way, dash.left);
        pos.tile = ground.slide(pos.tile, way * DASH_SPEED * dt, player.aboard);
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
            Pos {
                tile: pos.tile,
                height: pos.height + 6.0,
            },
            ground.side(player.aboard).layer(),
            Nudge(-0.5),
        ));
        if run.has(Perk::Slip) {
            for (mut other, at) in &mut strangers {
                if other.can_be_hurt() && at.tile.distance(pos.tile) < 0.8 {
                    other.hurt(run.blow() * 0.35, way * 3.0, false);
                }
            }
        }
        if left <= 0.0 {
            player.dash = None;
        }
        return;
    }
    let dashes = controls.of(Button::Dash).just && player.rests == 0.0 && player.dazed == 0.0;
    if dashes && !menu.is_open() {
        let farther = if run.has(Perk::Slip) { 1.45 } else { 1.0 };
        let way = if direction == Vec2::ZERO {
            player.facing
        } else {
            direction
        };
        player.dash = Some(Dash {
            way,
            left: DASH_SECONDS * farther,
        });
        player.rests = DASH_RESTS;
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
    let before = pos.tile;
    let step = direction * run.walking_speed() * slowed * dt;
    pos.tile = ground.slide(pos.tile, step, player.aboard);
    let moved = pos.tile.distance(before);
    player.stride = if moved > 0.0 {
        player.stride + moved * 2.6
    } else {
        0.0
    };
}

pub fn leap(player: &mut Player, from: Vec2, to: Vec2, aboard: bool) {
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
    damage: f32,
    push: Vec2,
) -> bool {
    let is_safe = player.is_dashing() || player.leap.is_some() || player.spared > 0.0;
    if is_safe || run.ending.is_some() {
        return false;
    }
    player.spared = 0.55;
    run.me.warmth -= damage;
    player.dazed = player.dazed.max(0.16);
    player.shove += push;
    effects.jolt(4.0 + damage * 0.2);
    effects.freeze(3);
    cues.write(by(Cue::Grabbed));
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
    if run.has(Perk::Heart) && !run.me.got_up {
        run.me.got_up = true;
        run.me.warmth = run.max_warmth() * 0.5;
        run.me.is_wounded = false;
        effects.jolt(9.0);
        say.write(Say::new("Your heart stops. The other one does not."));
        return false;
    }
    run.ending = Some(Ending::Killed);
    cues.write(by(Cue::Collapse));
    true
}

pub fn direction_index(facing: Vec2) -> u8 {
    let eighth = facing.to_angle() / std::f32::consts::FRAC_PI_4;
    (eighth.round() as i32).rem_euclid(8) as u8
}

/// How high above the floor the painted pictures are cut in two.
const WAIST: f32 = 19.0;

impl Player {
    fn pose(&self, held: Option<Held>, load: f32, seconds: f32) -> Pose {
        let since_swing = SWING_SECONDS - self.swing;
        match held {
            _ if self.dazed > 0.0 => Pose::Hurt,
            _ if self.swing > 0.0 && since_swing < 0.06 => Pose::Draws,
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

    /// The direction the legs are turned to, and what they do. Whoever walks backwards keeps the
    /// feet the way the body looks.
    fn legs(&self) -> (Vec2, Legs) {
        let is_backwards = self.feet.dot(self.facing) < -0.3;
        let way = if is_backwards { -self.feet } else { self.feet };
        if self.is_dashing() || self.leap.is_some() {
            return (self.dash.map_or(self.facing, |dash| dash.way), Legs::Dash);
        }
        if self.stride == 0.0 {
            // Standing legs do not twist farther than a body can.
            let is_twisted = way.dot(self.facing) < 0.6;
            return (if is_twisted { self.facing } else { way }, Legs::Stand);
        }
        let step = (self.stride * 1.4) as u32 as u8 % Legs::STEPS;
        let step = if is_backwards {
            Legs::STEPS - 1 - step
        } else {
            step
        };
        (way, Legs::Walk(step))
    }
}

pub fn pose_player(
    time: Res<Time>,
    art: Res<Art>,
    figures: Res<Figures>,
    run: Res<Run>,
    ground: Res<Ground>,
    player: Single<(&Player, &mut Pos, &mut Layer, &mut Sprite, &mut Anchor), Without<Torso>>,
    torso: Single<(&mut Pos, &mut Layer, &mut Sprite, &mut Anchor), With<Torso>>,
) {
    let (player, mut pos, mut layer, mut sprite, mut anchor) = player.into_inner();
    let side = ground.side(player.aboard);
    if player.leap.is_none() {
        pos.height = match side {
            Side::Train | Side::Deck => FLOOR,
            // Down the step beside the door.
            Side::Snow => (FLOOR - (pos.tile.x - TRAIN_WIDTH - 0.4) * 16.0).clamp(0.0, FLOOR),
        };
    }
    layer.set_if_neq(match player.leap {
        Some(_) => Layer::NearSide,
        None => side.layer(),
    });
    let color = match run.warmth_share() {
        _ if player.dazed > 0.0 => Color::srgb(1.8, 0.7, 0.7),
        _ if player.is_dashing() => Color::srgb(1.3, 1.4, 1.6),
        ..15.0 => Color::srgb(0.76, 0.9, 1.14),
        ..35.0 => Color::srgb(0.86, 0.95, 1.12),
        _ => Color::WHITE,
    };
    let load = run.me.bag.len() as f32 / run.bag_size() as f32;
    let pose = player.pose(run.me.gun(), load, time.elapsed_secs());
    let (way, legs) = player.legs();
    let (turned, facing) = (direction_index(way), direction_index(player.facing));

    let skin = run.skins[0];
    let drawn = |half: Half, direction: u8| Look::Figure {
        skin,
        half,
        direction,
    };
    let below = drawn(Half::Legs(legs), turned);
    let (below, above, lift) = if art.has(below) {
        let lift = figures.lift(pose, facing, legs);
        let above = art.sprite(drawn(Half::Body(pose), facing));
        (art.sprite(below), above, lift)
    } else {
        let painted = |direction: u8, frame: u8| Look::Survivor {
            skin,
            direction,
            frame,
            load: (load * 2.4) as u8,
            bar: true,
        };
        let frame = match legs {
            Legs::Stand => 0,
            Legs::Walk(step) => step % 4,
            Legs::Dash => 4,
        };
        let strikes = matches!(pose, Pose::Strikes | Pose::Draws | Pose::Reaches);
        let above = painted(facing, if strikes { 4 } else { 0 });
        let lift = f32::from(matches!(legs, Legs::Walk(step) if step % 3 == 1));
        (
            art.cut_person(painted(turned, frame), WAIST, false),
            art.cut_person(above, WAIST, true),
            lift,
        )
    };
    let paint = |sprite: &mut Mut<Sprite>, anchor: &mut Mut<Anchor>, wanted: (Sprite, Anchor)| {
        let is_same =
            sprite.image == wanted.0.image && sprite.rect == wanted.0.rect && sprite.color == color;
        if !is_same {
            **sprite = Sprite { color, ..wanted.0 };
        }
        anchor.set_if_neq(wanted.1);
    };
    paint(&mut sprite, &mut anchor, below);
    let (mut torso_pos, mut torso_layer, mut torso_sprite, mut torso_anchor) = torso.into_inner();
    *torso_pos = Pos {
        height: pos.height + lift,
        ..*pos
    };
    torso_layer.set_if_neq(*layer);
    paint(&mut torso_sprite, &mut torso_anchor, above);
}

/// Where the weapon sits, for whoever has been drawn with a hand for it.
pub fn weapon_hand(
    figures: &Figures,
    art: &Art,
    run: &Run,
    player: &Player,
    gun: Held,
) -> Option<(Vec2, bool)> {
    let pose = Pose::with(gun.gun);
    let direction = direction_index(player.facing);
    let is_drawn = art.has(Look::Figure {
        skin: run.skins[0],
        half: Half::Body(pose),
        direction,
    });
    let hand = figures.hand(pose, direction).filter(|_| is_drawn)?;
    let lift = figures.lift(pose, direction, player.legs().1);
    Some((hand.from_feet + Vec2::Y * lift, hand.is_behind))
}
