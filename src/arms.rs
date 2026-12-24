//! The bar, the guns, and everything that flies out of them.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look, figures::Figures, models::FLOOR},
    controls::{Button, Controls},
    dread::Face,
    effects::{Effects, Particle, Say, flash, speck, spray},
    ground::{Ground, Side},
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos, project},
    learn::{Perk, Recipe},
    loot::{Chance, Rich, strike},
    menu::Menu,
    mouse::Aim,
    player::{Player, direction_index, hurt, weapon_hand},
    room::Item as Standing,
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

/// Something that fits on a gun.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Part {
    Drum,
    Hot,
    Barrel,
    Spike,
}

impl Part {
    pub const ALL: [Part; 4] = [Part::Drum, Part::Hot, Part::Barrel, Part::Spike];

    /// Which of the two places on a gun it takes, the magazine or the muzzle.
    pub fn place(self) -> usize {
        match self {
            Part::Drum | Part::Hot => 0,
            Part::Barrel | Part::Spike => 1,
        }
    }

    pub fn recipe(self) -> Recipe {
        match self {
            Part::Drum => Recipe::Drum,
            Part::Hot => Recipe::Hot,
            Part::Barrel => Recipe::Barrel,
            Part::Spike => Recipe::Spike,
        }
    }
}

/// Something the left button uses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Gun(Gun),
    Flare,
}

/// A gun, what is loaded, and what is fitted to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Held {
    pub gun: Gun,
    pub loaded: u32,
    pub parts: [Option<Part>; 2],
}

/// What somebody compares two guns by.
pub struct Marks {
    /// Of one shot with all its pellets.
    pub harm: f32,
    /// Shots in a second.
    pub speed: f32,
    /// In tiles.
    pub reach: f32,
    pub holds: u32,
}

impl Held {
    pub fn full(gun: Gun) -> Self {
        Self {
            gun,
            loaded: gun.shape().holds,
            parts: [None; 2],
        }
    }

    pub fn has(&self, part: Part) -> bool {
        self.parts.contains(&Some(part))
    }

    pub fn holds(&self) -> u32 {
        self.gun.shape().holds * if self.has(Part::Drum) { 2 } else { 1 }
    }

    /// What the barrel does to harm and reach.
    fn barrel(&self) -> f32 {
        if self.has(Part::Barrel) { 1.4 } else { 1.0 }
    }

    pub fn marks(&self) -> Marks {
        let shape = self.gun.shape();
        Marks {
            harm: shape.damage * shape.pellets as f32 * self.barrel(),
            speed: 1.0 / shape.every,
            reach: shape.reach * self.barrel(),
            holds: self.holds(),
        }
    }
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
    items: Query<&Standing>,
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
    // The hands break open what is in front of them, wherever the pointer is.
    let work = target
        .entity
        .filter(|_| player.is_breaking && target.action == Some(Action::Rich))
        .and_then(|entity| rich.get(entity).ok())
        .map(|(.., at)| at.tile);
    if !by_bar.held && work.is_none() {
        return;
    }
    let from = pos.tile;
    if let Some(at) = work.or(aim.at) {
        player.facing = (at - from).normalize_or(player.facing);
    }
    let facing = player.facing;
    let foe_is_near = strangers
        .iter()
        .any(|(other, at)| other.is_awake() && at.tile.distance(from) < 10.0);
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

/// The number keys bring something else into the hand.
pub fn change_hands(
    controls: Res<Controls>,
    menu: Res<Menu>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<By>,
) {
    let wanted = controls.digit.filter(|_| !menu.is_open());
    let Some(slot) = wanted.filter(|slot| matches!(run.me.slots.get(*slot), Some(Some(_)))) else {
        return;
    };
    if run.me.hand != slot {
        run.me.hand = slot;
        run.me.loading = 0.0;
        cues.write(by(Cue::Loaded));
    }
}

pub fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    aim: Res<Aim>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos)>,
    mut trigger: Local<Trigger>,
) {
    let (mut player, pos) = player.into_inner();
    let dt = time.delta_secs().min(0.05);
    trigger.wait = (trigger.wait - dt).max(0.0);
    let click = controls.of(Button::Fire);
    let is_able = player.dazed == 0.0
        && player.leap.is_none()
        && player.placing.is_none()
        && !player.busy
        && !menu.is_open();
    if run.me.item().is_none() && click.just && is_able {
        say.write(Say::new(
            "Nothing in this hand yet. The right button strikes with the bar.",
        ));
    }
    let Some(held) = run.me.gun() else { return };
    let (gun, shape) = (held.gun, held.gun.shape());
    let quick = 0.75_f32.powi(run.count(Perk::Fingers) as i32);
    if run.me.loading > 0.0 {
        run.me.loading -= dt;
        if run.me.loading <= 0.0 {
            run.me.loading = 0.0;
            let takes = (held.holds() - held.loaded).min(run.rounds);
            run.rounds -= takes;
            if let Some(held) = run.me.held_mut(gun) {
                held.loaded += takes;
            }
            cues.write(by(Cue::Loaded));
        }
        return;
    }
    let wants_to_load = controls.of(Button::Reload).just && player.placing.is_none()
        || held.loaded == 0 && click.held && is_able;
    if wants_to_load && held.loaded < held.holds() && !menu.is_open() {
        if run.rounds > 0 {
            run.me.loading = shape.loads * quick;
            cues.write(by(Cue::Loads));
        } else if click.just {
            cues.write(by(Cue::Clicks));
            say.write(Say::new("No rounds left."));
        }
        return;
    }
    if !click.held || !is_able || trigger.wait > 0.0 || held.loaded == 0 {
        return;
    }
    trigger.wait = shape.every * quick;
    trigger.shots += 1;
    if let Some(held) = run.me.held_mut(gun) {
        held.loaded -= 1;
    }
    player.busy = true;
    player.recoil = 0.12;
    if let Some(at) = aim.at {
        player.facing = (at - pos.tile).normalize_or(player.facing);
    }
    let is_third = run.has(Perk::Nerves) && trigger.shots.is_multiple_of(3);
    let barrel = held.barrel();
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
                is_hot: held.has(Part::Hot),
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

/// Moves a place by pixels of the screen, x to the right and y up.
fn on_screen_by(pos: Pos, by: Vec2) -> Pos {
    Pos {
        tile: pos.tile + Vec2::new(by.x, -by.x) / 32.0,
        height: pos.height + by.y,
    }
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

/// How somebody holds a gun in this moment.
struct Grip {
    gun: Gun,
    facing: Vec2,
    at: Pos,
    layer: Layer,
    is_shown: bool,
    /// Loading lowers it, in radians.
    dips: f32,
    /// Pixels it jumps back by.
    recoil: f32,
    /// Where the hand is on the screen, and whether that is behind the body.
    hand: Option<(Vec2, bool)>,
}

pub fn pose_guns(
    mut commands: Commands,
    art: Res<Art>,
    figures: Res<Figures>,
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
        let grip = match gun.of {
            None => {
                let (player, at, on) = *player;
                let held = run.me.gun().unwrap_or(Held::full(Gun::Nailer));
                Grip {
                    gun: held.gun,
                    facing: player.facing,
                    at: *at,
                    layer: *on,
                    is_shown: run.me.gun().is_some()
                        && player.swing == 0.0
                        && player.reach == 0.0
                        && player.dazed == 0.0
                        && player.placing.is_none()
                        && player.leap.is_none()
                        && !menu.is_open(),
                    dips: if run.me.loading > 0.0 { 0.6 } else { 0.0 },
                    recoil: player.recoil * 30.0,
                    hand: weapon_hand(&figures, &art, &run, player, held),
                }
            }
            Some(who) => {
                let Ok((other, at, on)) = strangers.get(who) else {
                    commands.entity(entity).despawn();
                    continue;
                };
                Grip {
                    gun: other.gun(),
                    facing: other.facing,
                    at: *at,
                    layer: *on,
                    is_shown: other.shows_gun(),
                    dips: 0.0,
                    recoil: 0.0,
                    hand: None,
                }
            }
        };
        visibility.set_if_neq(if grip.is_shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let on_screen = project(grip.facing, 0.0).normalize_or(Vec2::X);
        let is_left = on_screen.x < 0.0;
        layer.set_if_neq(grip.layer);
        let is_behind = grip.hand.map_or(on_screen.y > 0.35, |(_, behind)| behind);
        nudge.0 = if is_behind { -0.8 } else { 1.2 };
        let drawn = Look::Carried(grip.gun, direction_index(grip.facing));
        if let Some((hand, _)) = grip.hand
            && art.has(drawn)
        {
            *pos = on_screen_by(grip.at, hand - on_screen * grip.recoil);
            let (wanted, wanted_anchor) = art.sprite(drawn);
            if sprite.image != wanted.image {
                *sprite = wanted;
            }
            anchor.set_if_neq(wanted_anchor);
            let dips = if is_left { grip.dips } else { -grip.dips };
            transform.rotation = Quat::from_rotation_z(dips);
            continue;
        }
        // Without a drawing for each direction the same picture turns with the arm.
        let angle = on_screen.to_angle() + if is_left { grip.dips } else { -grip.dips };
        *pos = match grip.hand {
            Some((hand, _)) => on_screen_by(grip.at, hand - on_screen * grip.recoil),
            None => on_screen_by(
                Pos {
                    // Things that are higher are closer to the viewer.
                    tile: grip.at.tile + grip.facing * 0.22,
                    height: grip.at.height + if is_behind { 12.0 } else { 17.0 },
                },
                -on_screen * grip.recoil,
            ),
        };
        let (mut wanted, wanted_anchor) = art.sprite(Look::Gun(grip.gun));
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
