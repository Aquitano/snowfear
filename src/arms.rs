//! The bar, the guns, and everything that flies out of them.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    dread::Face,
    effects::{Effects, Particle, Say, flash, speck, spray},
    feed::Feeding,
    ground::{Ground, Side},
    interact::Target,
    iso::{Layer, Nudge, Pos, project},
    learn::{Perk, Recipe},
    loot::{Chance, Rich, strike},
    menu::Menu,
    mouse::Aim,
    player::{Player, direction_index, hurt},
    room::Item,
    run::Run,
    sound::{By, Cue, CueAt, by},
    strangers::{BLACK_BLOOD, Stranger},
    train::Kind,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Gun {
    Nailer,
    Scattergun,
    Longarm,
    Organ,
}

/// A gun and what is loaded.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Held {
    pub gun: Gun,
    pub loaded: u32,
}

struct Shape {
    holds: u32,
    /// Seconds between two shots, and until it is loaded again.
    every: f32,
    loads: f32,
    damage: f32,
    pellets: u32,
    /// Half the angle in which they go, in radians.
    spread: f32,
    /// In tiles.
    reach: f32,
    /// How many bodies one goes through.
    pierces: u32,
    /// Tiles per second it gives whoever it hits.
    shove: f32,
    kick: f32,
}

impl Gun {
    pub const ALL: [Gun; 4] = [Gun::Nailer, Gun::Scattergun, Gun::Longarm, Gun::Organ];

    fn shape(self) -> Shape {
        match self {
            Gun::Nailer => Shape {
                holds: 8,
                every: 0.23,
                loads: 1.0,
                damage: 4.0,
                pellets: 1,
                spread: 0.03,
                reach: 11.0,
                pierces: 1,
                shove: 2.6,
                kick: 3.0,
            },
            Gun::Scattergun => Shape {
                holds: 2,
                every: 0.36,
                loads: 1.25,
                damage: 3.2,
                pellets: 8,
                spread: 0.26,
                reach: 6.5,
                pierces: 2,
                shove: 5.5,
                kick: 8.0,
            },
            Gun::Longarm => Shape {
                holds: 4,
                every: 0.75,
                loads: 1.5,
                damage: 17.0,
                pellets: 1,
                spread: 0.0,
                reach: 18.0,
                pierces: 6,
                shove: 5.0,
                kick: 7.0,
            },
            Gun::Organ => Shape {
                holds: 36,
                every: 0.075,
                loads: 2.0,
                damage: 2.7,
                pellets: 1,
                spread: 0.11,
                reach: 10.0,
                pierces: 1,
                shove: 1.5,
                kick: 2.2,
            },
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Gun::Nailer => "Nailer",
            Gun::Scattergun => "Scattergun",
            Gun::Longarm => "Longarm",
            Gun::Organ => "Organ gun",
        }
    }

    pub fn holds(self, run: &Run) -> u32 {
        self.shape().holds * if run.has_made(Recipe::Drum) { 2 } else { 1 }
    }
}

/// On its way, from the player or from the other side.
#[derive(Component)]
pub struct Bullet {
    velocity: Vec2,
    /// Tiles it still goes.
    left: f32,
    damage: f32,
    pierces: u32,
    shove: f32,
    is_hot: bool,
    is_theirs: bool,
    has_hit: Vec<Entity>,
}

const BULLET_SPEED: f32 = 34.0;
const NAIL_SPEED: f32 = 9.5;
const MUZZLE: f32 = 17.0;

pub fn spawn_nail(commands: &mut Commands, art: &Art, from: Pos, way: Vec2, damage: f32) {
    let bullet = Bullet {
        velocity: way * NAIL_SPEED,
        left: 13.0,
        damage,
        pierces: 1,
        shove: 3.0,
        is_hot: false,
        is_theirs: true,
        has_hit: Vec::new(),
    };
    spawn_bullet(commands, art, from, bullet, Color::srgb(3.0, 0.9, 0.5), 7.0);
}

fn spawn_bullet(
    commands: &mut Commands,
    art: &Art,
    from: Pos,
    bullet: Bullet,
    color: Color,
    length: f32,
) {
    let (mut sprite, _) = art.sprite(Look::Dot);
    sprite.color = color;
    sprite.custom_size = Some(Vec2::new(length, 2.0));
    let way = project(bullet.velocity, 0.0);
    commands.spawn((
        crate::InRun,
        bullet,
        Pos {
            height: from.height + MUZZLE,
            ..from
        },
        Layer::NearSide,
        Nudge(1.0),
        Transform::from_rotation(Quat::from_rotation_z(way.to_angle())),
        sprite,
    ));
}

pub const SWING_SECONDS: f32 = 0.38;
const SWINGS_UNTIL: f32 = 0.2;
const REACH: f32 = 1.75;

/// Whether a swing from here hits something there.
pub fn swing_reaches(from: Vec2, facing: Vec2, target: Vec2) -> bool {
    let away = target - from;
    away.length() < REACH && away.normalize_or_zero().dot(facing) > 0.15 || away.length() < 0.7
}

impl Player {
    pub fn is_swinging(&self) -> bool {
        self.swing > SWINGS_UNTIL
    }
}

pub fn swing(
    mut commands: Commands,
    art: Res<Art>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    aim: Res<Aim>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos, &Target)>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
    mut faces: Query<(&mut Face, &Pos)>,
    mut rich: Query<(Entity, &mut Rich, &Pos)>,
    items: Query<&Item>,
) {
    let (mut player, pos, target) = player.into_inner();
    let is_able = player.swing == 0.0
        && player.dazed == 0.0
        && player.leap.is_none()
        && player.placing.is_none()
        && !player.busy
        && !menu.is_open();
    if !is_able {
        return;
    }
    let by_bar = controls.of(Button::Hit);
    let click = controls.of(Button::Fire);
    let from = pos.tile;
    if let Some(at) = aim.at {
        player.facing = (at - from).normalize_or(player.facing);
    }
    let facing = player.facing;
    let foe_is_near = strangers
        .iter()
        .any(|(other, at)| other.is_awake() && at.tile.distance(from) < 10.0);
    let has_work = !player.aboard
        && rich
            .iter()
            .any(|(.., at)| swing_reaches(from, facing, at.tile));
    let can_shoot = run
        .me
        .gun()
        .is_some_and(|held| held.loaded > 0 || run.rounds > 0);
    let click_swings = click.held && (!can_shoot || has_work && !foe_is_near);
    if !by_bar.held && !click_swings {
        return;
    }
    player.busy = true;
    player.swing = SWING_SECONDS;
    cues.write(by(Cue::Swing));
    let side = ground.side(player.aboard);
    let mut slash = commands.spawn((
        crate::InRun,
        Particle {
            drift: facing * 1.4,
            rise: 0.0,
            gravity: 0.0,
            left: 0.09,
        },
        Pos {
            tile: from + facing * 0.3,
            height: pos.height + 14.0,
        },
        side.layer(),
        Nudge(1.2),
        art.sprite(Look::Slash(direction_index(facing))),
    ));
    if side == Side::Deck {
        slash.insert(crate::rival::OnRival);
    }

    let hits = |at: Vec2| swing_reaches(from, facing, at);
    let mut has_hit = false;
    for (mut other, at) in &mut strangers {
        if other.aboard != player.aboard || !hits(at.tile) || !other.can_be_hurt() {
            continue;
        }
        has_hit = true;
        let is_open = other.is_open();
        let damage = run.blow() * if is_open { 2.0 } else { 1.0 };
        let push = (at.tile - from).normalize_or(facing) * if is_open { 9.0 } else { 5.0 };
        other.hurt(damage, push, is_open);
        bleed_out(
            &mut commands,
            &art,
            *at,
            side.layer(),
            if is_open { 26 } else { 11 },
        );
        effects.jolt(if is_open { 6.0 } else { 3.0 });
        effects.freeze(if is_open { 5 } else { 2 });
        cues.write(By(Cue::Hit, if is_open { 0.8 } else { 1.05 }));
    }
    for (mut face, at) in &mut faces {
        if player.aboard && hits(at.tile) {
            face.is_hit = true;
            has_hit = true;
        }
    }
    if !player.aboard {
        has_hit |= strike(
            &mut commands,
            &art,
            &run,
            &mut ground,
            &mut chance,
            &mut effects,
            &mut cues,
            &mut rich,
            side,
            hits,
        );
    }
    let may_break = player.aboard && by_bar.held && !foe_is_near && !has_hit && run.may_destroy();
    let item = target.entity.and_then(|entity| items.get(entity).ok());
    if let Some(item) = item.filter(|item| may_break && item.kind != Kind::Stove) {
        cues.write(by(Cue::HitsWood));
        effects.jolt(2.0);
        let splinters = Color::srgb_u8(156, 106, 67);
        spray(&mut commands, &art, *pos, Layer::Train, splinters, 8);
        if item.fake {
            run.flush_out();
            cues.write(by(Cue::CopyRises));
            say.write(Say::new(format!("The {} moves.", item.kind.make().name)));
        } else if run.crack(item.id) {
            if run.is_frozen(item.id) || run.copy_of(item.id).is_some() {
                run.flush_out();
            }
            cues.write(by(Cue::LostBelonging));
            say.write(Say::new(format!("It was your {}.", item.kind.make().name)));
        }
    }
}

/// Black and red, as much as there is.
pub fn bleed_out(commands: &mut Commands, art: &Art, at: Pos, layer: Layer, count: usize) {
    spray(commands, art, at, layer, BLACK_BLOOD, count);
    spray(
        commands,
        art,
        at,
        layer,
        Color::srgb(0.45, 0.03, 0.04),
        count / 2,
    );
}

/// Seconds until the next shot, and how many there have been.
#[derive(Default)]
pub struct Trigger {
    wait: f32,
    shots: u32,
}

pub fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    aim: Res<Aim>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    feeding: Res<Feeding>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos)>,
    mut trigger: Local<Trigger>,
) {
    let (mut player, pos) = player.into_inner();
    let dt = time.delta_secs().min(0.05);
    trigger.wait = (trigger.wait - dt).max(0.0);
    let Some(held) = run.me.gun() else { return };
    if controls.of(Button::Swap).just && run.me.guns.len() > 1 && !menu.is_open() {
        run.me.hand = (run.me.hand + 1) % run.me.guns.len();
        run.me.loading = 0.0;
        cues.write(by(Cue::Loaded));
        return;
    }
    let (gun, shape) = (held.gun, held.gun.shape());
    let quick = 0.75_f32.powi(run.count(Perk::Fingers) as i32);
    let hand = run.me.hand;
    if run.me.loading > 0.0 {
        run.me.loading -= dt;
        if run.me.loading <= 0.0 {
            run.me.loading = 0.0;
            let takes = (gun.holds(&run) - held.loaded).min(run.rounds);
            run.rounds -= takes;
            run.me.guns[hand].loaded += takes;
            cues.write(by(Cue::Loaded));
        }
        return;
    }
    let is_able = player.dazed == 0.0
        && player.leap.is_none()
        && player.placing.is_none()
        && !player.busy
        && !menu.is_open();
    let click = controls.of(Button::Fire);
    let wants_to_load = controls.of(Button::Reload).just && player.placing.is_none()
        || held.loaded == 0 && click.held && is_able;
    if wants_to_load && held.loaded < gun.holds(&run) && !menu.is_open() {
        if run.rounds > 0 {
            run.me.loading = shape.loads * quick;
            cues.write(by(Cue::Loads));
        } else if click.just {
            cues.write(by(Cue::Clicks));
        }
        return;
    }
    let is_feeding = feeding.mouth.is_some() && player.busy;
    if !click.held || !is_able || is_feeding || trigger.wait > 0.0 || held.loaded == 0 {
        return;
    }
    trigger.wait = shape.every * quick;
    trigger.shots += 1;
    run.me.guns[hand].loaded -= 1;
    player.busy = true;
    if let Some(at) = aim.at {
        player.facing = (at - pos.tile).normalize_or(player.facing);
    }
    let is_third = run.has(Perk::Nerves) && trigger.shots.is_multiple_of(3);
    let barrel = if run.has_made(Recipe::Barrel) {
        1.4
    } else {
        1.0
    };
    for pellet in 0..shape.pellets {
        let even = match shape.pellets {
            1 => 0.0,
            many => pellet as f32 / (many - 1) as f32 * 2.0 - 1.0,
        };
        let loose = (chance.0.f32() - 0.5) * shape.spread * 0.8;
        let way = Vec2::from_angle(even * shape.spread + loose).rotate(player.facing);
        spawn_bullet(
            &mut commands,
            &art,
            Pos {
                tile: pos.tile + player.facing * 0.7,
                height: pos.height,
            },
            Bullet {
                velocity: way * BULLET_SPEED,
                left: shape.reach * barrel,
                damage: shape.damage * barrel * if is_third { 3.0 } else { 1.0 },
                pierces: shape.pierces,
                shove: shape.shove,
                is_hot: run.has_made(Recipe::Hot),
                is_theirs: false,
                has_hit: Vec::new(),
            },
            if is_third {
                Color::srgb(4.0, 1.2, 0.8)
            } else {
                Color::srgb(4.0, 3.0, 1.6)
            },
            if shape.pellets > 1 { 6.0 } else { 14.0 },
        );
    }
    let muzzle = Pos {
        tile: pos.tile + player.facing * 0.9,
        height: pos.height,
    };
    flash(
        &mut commands,
        muzzle,
        Vec3::new(1.0, 0.75, 0.4),
        150.0 + 8.0 * shape.kick,
        1.9,
        0.05,
    );
    // The empty case.
    let aside = player.facing.perp();
    commands.spawn((
        speck(&art, Color::srgb(0.95, 0.75, 0.35), 2.0),
        Particle {
            drift: aside * 1.6,
            rise: 70.0,
            gravity: 340.0,
            left: 1.6,
        },
        crate::effects::Settles(pos.height),
        Pos {
            tile: pos.tile,
            height: pos.height + MUZZLE,
        },
        Layer::NearSide,
        Nudge(1.0),
    ));
    effects.kick = -project(player.facing, 0.0).normalize_or_zero() * shape.kick;
    effects.jolt(shape.kick * 0.35);
    let back = -player.facing * shape.kick * 0.25;
    player.shove += back;
    let pitch = 0.96 + chance.0.f32() * 0.08;
    cues.write(By(Cue::Shot(gun), pitch));
}

pub fn fly_bullets(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut cues_there: MessageWriter<CueAt>,
    player: Single<(&mut Player, &Pos), Without<Bullet>>,
    mut bullets: Query<(Entity, &mut Bullet, &mut Pos), Without<Stranger>>,
    mut strangers: Query<(Entity, &mut Stranger, &Pos)>,
    mut faces: Query<(&mut Face, &Pos), (Without<Bullet>, Without<Stranger>)>,
) {
    const STRIDE: f32 = 0.22;
    let dt = time.delta_secs().min(0.05);
    let (mut player, at) = player.into_inner();
    for (entity, mut bullet, mut pos) in &mut bullets {
        let mut goes = (bullet.velocity.length() * dt).min(bullet.left);
        let way = bullet.velocity.normalize_or_zero();
        let mut is_spent = false;
        while goes > 0.0 && !is_spent {
            let step = goes.min(STRIDE);
            goes -= step;
            bullet.left -= step;
            pos.tile += way * step;
            if bullet.is_theirs {
                if pos.tile.distance(at.tile) < 0.45 && !player.is_dashing() {
                    is_spent = true;
                    let push = way * bullet.shove;
                    hurt(
                        &mut commands,
                        &art,
                        &mut run,
                        &mut player,
                        &mut effects,
                        &mut say,
                        &mut cues,
                        *at,
                        bullet.damage,
                        push,
                    );
                }
            } else {
                for (who, mut other, there) in &mut strangers {
                    let is_close = there.tile.distance(pos.tile) < other.girth();
                    if !is_close || !other.can_be_hurt() || bullet.has_hit.contains(&who) {
                        continue;
                    }
                    let is_open = other.is_open();
                    other.hurt(bullet.damage, way * bullet.shove, false);
                    if bullet.is_hot {
                        other.burns = 3.0;
                    }
                    let layer = ground.side(other.aboard).layer();
                    bleed_out(
                        &mut commands,
                        &art,
                        *there,
                        layer,
                        if is_open { 10 } else { 6 },
                    );
                    cues_there.write(CueAt {
                        cue: Cue::Flesh,
                        tile: there.tile,
                    });
                    effects.jolt(1.5);
                    bullet.has_hit.push(who);
                    if bullet.has_hit.len() as u32 >= bullet.pierces {
                        is_spent = true;
                        break;
                    }
                }
                for (mut face, there) in &mut faces {
                    if player.aboard && there.tile.distance(pos.tile) < 0.8 {
                        face.is_hit = true;
                        is_spent = true;
                    }
                }
            }
            let is_in_the_wall = player.aboard && pos.tile.x < -0.1;
            let cell = pos.tile.floor().as_ivec2();
            if is_in_the_wall || ground.deck.is_none() && ground.cover.contains(&cell) {
                is_spent = true;
                let sparks = Color::srgb(1.0, 0.75, 0.4);
                spray(&mut commands, &art, *pos, Layer::NearSide, sparks, 4);
            }
        }
        if is_spent || bullet.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Every watchdog looks for something to shoot at.
pub fn keep_watch(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<CueAt>,
    strangers: Query<(&Stranger, &Pos)>,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    let dogs: Vec<Pos> = run
        .belongings
        .iter()
        .filter(|thing| thing.kind == Kind::Watchdog && thing.is_built() && !thing.is_lifted)
        .map(|thing| thing.place.pos(thing.kind))
        .collect();
    if *wait > 0.0 || dogs.is_empty() {
        return;
    }
    let mut has_shot = false;
    for dog in dogs {
        let prey = strangers
            .iter()
            .filter(|(other, at)| {
                other.is_awake()
                    && other.can_be_hurt()
                    && at.height >= FLOOR
                    && at.tile.distance(dog.tile) < 8.0
            })
            .min_by(|(_, a), (_, b)| {
                let away = |pos: &Pos| pos.tile.distance(dog.tile);
                away(a).total_cmp(&away(b))
            });
        let Some((_, at)) = prey.filter(|_| run.rounds > 0) else {
            continue;
        };
        has_shot = true;
        run.rounds -= 1;
        let way = (at.tile - dog.tile).normalize_or(Vec2::Y);
        let bullet = Bullet {
            velocity: way * BULLET_SPEED,
            left: 9.0,
            damage: 3.5,
            pierces: 1,
            shove: 2.0,
            is_hot: false,
            is_theirs: false,
            has_hit: Vec::new(),
        };
        let color = Color::srgb(1.6, 3.0, 3.4);
        spawn_bullet(&mut commands, &art, dog, bullet, color, 10.0);
        flash(
            &mut commands,
            dog,
            Vec3::new(0.5, 0.9, 1.0),
            90.0,
            1.2,
            0.05,
        );
        cues.write(CueAt {
            cue: Cue::Shot(Gun::Nailer),
            tile: dog.tile,
        });
    }
    *wait = if has_shot { 0.45 } else { 0.15 };
}

/// The gun in somebody's hands, drawn over them.
#[derive(Component)]
pub struct InHand {
    /// Without one it is the player's.
    pub of: Option<Entity>,
}

pub fn spawn_in_hand(commands: &mut Commands, art: &Art, of: Option<Entity>) {
    commands.spawn((
        crate::InRun,
        InHand { of },
        Pos::default(),
        Layer::Train,
        Nudge(0.5),
        Visibility::Hidden,
        art.sprite(Look::Gun(Gun::Nailer)),
    ));
}

pub fn pose_guns(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    menu: Res<Menu>,
    player: Single<(&Player, &Pos, &Layer), Without<InHand>>,
    strangers: Query<(&Stranger, &Pos, &Layer), Without<InHand>>,
    mut guns: Query<(
        Entity,
        &InHand,
        &mut Pos,
        &mut Layer,
        &mut Nudge,
        &mut Transform,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    for (
        entity,
        gun,
        mut pos,
        mut layer,
        mut nudge,
        mut transform,
        mut sprite,
        mut anchor,
        mut visibility,
    ) in &mut guns
    {
        let (look, facing, at, on, is_shown, dips) = match gun.of {
            None => {
                let (player, at, on) = *player;
                let held = run.me.gun();
                let is_shown = held.is_some()
                    && player.swing == 0.0
                    && player.placing.is_none()
                    && player.leap.is_none()
                    && !menu.is_open();
                let gun = held.map_or(Gun::Nailer, |held| held.gun);
                let dips = if run.me.loading > 0.0 { 0.6 } else { 0.0 };
                (Look::Gun(gun), player.facing, *at, *on, is_shown, dips)
            }
            Some(who) => {
                let Ok((other, at, on)) = strangers.get(who) else {
                    commands.entity(entity).despawn();
                    continue;
                };
                let gun = other.gun();
                (
                    Look::Gun(gun),
                    other.facing,
                    *at,
                    *on,
                    other.shows_gun(),
                    0.0,
                )
            }
        };
        visibility.set_if_neq(if is_shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let on_screen = project(facing, 0.0).normalize_or(Vec2::X);
        let is_left = on_screen.x < 0.0;
        let angle = on_screen.to_angle() + if is_left { dips } else { -dips };
        let is_behind = on_screen.y > 0.35;
        // Things that are higher are closer to the viewer.
        pos.tile = at.tile + facing * 0.22;
        pos.height = at.height + if is_behind { 12.0 } else { 17.0 };
        layer.set_if_neq(on);
        nudge.0 = if is_behind { -0.8 } else { 1.2 };
        let (mut wanted, wanted_anchor) = art.sprite(look);
        wanted.flip_y = is_left;
        if sprite.image != wanted.image || sprite.flip_y != wanted.flip_y {
            *sprite = wanted;
        }
        anchor.0 = if is_left {
            Vec2::new(wanted_anchor.0.x, -wanted_anchor.0.y)
        } else {
            wanted_anchor.0
        };
        transform.rotation = Quat::from_rotation_z(angle);
    }
}
