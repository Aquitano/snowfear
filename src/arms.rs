//! The bar, the guns, and everything that flies out of them.

use bevy::{math::ops, prelude::*};
use serde::Deserialize;

use crate::{
    art::{Art, Look, figures::Figures, models::FLOOR},
    body::{MUZZLE_AHEAD, muzzle, on_screen_by},
    bosses::{HotRod, Tank, crack_tank},
    controls::{Button, Controls},
    country::hardship,
    dread::Face,
    effects::{Effects, Met, Particle, Say, flash, speck, spray},
    fire::steam,
    ground::{Ground, Side},
    iced::{Iced, is_met, shatter},
    interact::{Action, Target},
    iso::{Born, Layer, Nudge, Pos, by_place, by_turn, project},
    learn::{Perk, Recipe},
    legacy::rack::{harm, place},
    loot::{Chance, Rich, drop_loot, strike},
    menu::Menu,
    mouse::Aim,
    natives::Harm,
    player::{Player, direction_index, hurt},
    room::Item as Standing,
    run::{Loot, Run, SEATS, Toll},
    salvage::{PANEL_WOOD, Panel},
    sound::{By, Cue, CueAt, by},
    stops::AtStop,
    strangers::{BLACK_BLOOD, Breed, Stranger},
    train::{Kind, TRAIN_WIDTH},
    view::Glow,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deserialize)]
pub enum Gun {
    Nailer,
    Scattergun,
    Longarm,
    Organ,
    // Only bosses have these. New ones go to the end, because what is remembered counts them.
    Slag,
    Saw,
    Lance,
    Arc,
}

/// What a shot does besides hitting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Trick {
    None,
    /// The ground burns where it ends.
    Burns,
    /// Comes back from so many more walls.
    Bounces(u8),
    /// Whoever it goes through walks slower.
    Chills,
    /// From whoever it hits it goes on to the next one.
    Jumps,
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
    Bar,
    Gun(Gun),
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
    /// Hits with all it has up to the first of these tiles, and with little from the second on.
    fades: Option<[f32; 2]>,
    /// Tiles per second.
    flies: f32,
    trick: Trick,
}

/// What is left of a hit where a shot has faded.
const FADED: f32 = 0.2;

impl Gun {
    pub const ALL: [Gun; 8] = [
        Gun::Nailer,
        Gun::Scattergun,
        Gun::Longarm,
        Gun::Organ,
        Gun::Slag,
        Gun::Saw,
        Gun::Lance,
        Gun::Arc,
    ];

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
                shove: 4.2,
                kick: 4.0,
                fades: None,
                flies: BULLET_SPEED,
                trick: Trick::None,
            },
            Gun::Scattergun => Shape {
                holds: 2,
                every: 0.36,
                loads: 1.9,
                damage: 3.6,
                pellets: 8,
                spread: 0.26,
                reach: 6.5,
                pierces: 2,
                shove: 6.5,
                kick: 10.0,
                fades: Some([2.0, 4.0]),
                flies: BULLET_SPEED,
                trick: Trick::None,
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
                shove: 8.0,
                kick: 9.0,
                fades: None,
                flies: BULLET_SPEED,
                trick: Trick::None,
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
                shove: 2.2,
                kick: 2.6,
                fades: None,
                flies: BULLET_SPEED,
                trick: Trick::None,
            },
            Gun::Slag => Shape {
                holds: 5,
                every: 0.8,
                loads: 2.1,
                damage: 5.0,
                pellets: 1,
                spread: 0.04,
                reach: 7.0,
                pierces: 1,
                shove: 1.5,
                kick: 6.0,
                fades: None,
                flies: 15.0,
                trick: Trick::Burns,
            },
            Gun::Saw => Shape {
                holds: 3,
                every: 0.7,
                loads: 1.8,
                damage: 9.0,
                pellets: 1,
                spread: 0.0,
                reach: 22.0,
                pierces: 8,
                shove: 3.0,
                kick: 7.0,
                fades: None,
                flies: 15.0,
                trick: Trick::Bounces(BOUNCES),
            },
            Gun::Lance => Shape {
                holds: 4,
                every: 0.85,
                loads: 1.6,
                damage: 10.0,
                pellets: 1,
                spread: 0.0,
                reach: 15.0,
                pierces: 5,
                shove: 2.0,
                kick: 6.0,
                fades: None,
                flies: 26.0,
                trick: Trick::Chills,
            },
            Gun::Arc => Shape {
                holds: 6,
                every: 0.5,
                loads: 1.7,
                damage: 7.0,
                pellets: 1,
                spread: 0.02,
                reach: 8.0,
                pierces: 4,
                shove: 1.0,
                kick: 3.0,
                fades: None,
                flies: BULLET_SPEED,
                trick: Trick::Jumps,
            },
        }
    }

    /// How it is made, and what is written about it.
    pub fn recipe(self) -> Recipe {
        match self {
            Gun::Nailer => Recipe::Nailer,
            Gun::Scattergun => Recipe::Scattergun,
            Gun::Longarm => Recipe::Longarm,
            Gun::Organ => Recipe::Organ,
            Gun::Slag => Recipe::Slag,
            Gun::Saw => Recipe::Saw,
            Gun::Lance => Recipe::Lance,
            Gun::Arc => Recipe::Arc,
        }
    }

    /// How its shots look, how long, and how the muzzle lights up.
    pub fn glows(self) -> (Color, f32, Vec3) {
        let warm = Vec3::new(1.0, 0.75, 0.4);
        match self {
            Gun::Slag => (Color::srgb(4.0, 1.3, 0.3), 9.0, Vec3::new(1.0, 0.45, 0.15)),
            Gun::Saw => (Color::srgb(1.3, 1.4, 1.5), 7.0, warm),
            Gun::Lance => (Color::srgb(1.2, 2.6, 3.6), 18.0, Vec3::new(0.5, 0.85, 1.0)),
            Gun::Arc => (Color::srgb(1.6, 2.2, 4.4), 16.0, Vec3::new(0.45, 0.6, 1.0)),
            Gun::Scattergun => (Color::srgb(4.0, 3.0, 1.6), 6.0, warm),
            _ => (Color::srgb(4.0, 3.0, 1.6), 14.0, warm),
        }
    }
}

/// On its way, from the player or from the other side.
#[derive(Component)]
pub struct Bullet {
    /// Where it hits something.
    at: Vec2,
    /// How far beside it is drawn at first, since a gun is held in one hand.
    beside: Vec2,
    gone: f32,
    velocity: Vec2,
    /// Tiles it still goes.
    left: f32,
    damage: f32,
    pierces: u32,
    shove: f32,
    fades: Option<[f32; 2]>,
    is_hot: bool,
    trick: Trick,
    is_theirs: bool,
    /// Branch bosses cannot answer shots fired from the train.
    from_train: bool,
    /// Which of the players has fired it.
    by: Option<usize>,
    /// Who has earned what it kills. A watchdog shoots for whoever has placed it.
    earner: Option<usize>,
    has_hit: Vec<Entity>,
    /// Fired by a button that has just gone down.
    is_fresh: bool,
    /// Out of which gun of a player, and how often that has been upgraded between the rounds.
    gun: Option<Gun>,
    level: u8,
    /// Has thrown somebody down in the right moment.
    has_thrown: bool,
}

impl Bullet {
    /// Where it is, and how many tiles it has come.
    pub fn flown(&self) -> (Vec2, f32) {
        (self.at, self.gone)
    }

    /// How many bodies it can go through.
    pub fn pierces(&self) -> u32 {
        self.pierces
    }

    pub fn is_by(&self, who: usize) -> bool {
        self.by == Some(who)
    }

    /// Whether it is one of many that a scattergun fires at once.
    pub fn is_shot(&self) -> bool {
        self.fades.is_some()
    }

    /// The colour of the trace that it leaves in the air, seen from close by.
    pub fn trace(&self) -> Vec3 {
        match self.trick {
            _ if self.is_theirs || self.is_hot => Vec3::new(1.0, 0.33, 0.08),
            Trick::Chills => Vec3::new(0.3, 0.75, 1.0),
            Trick::Jumps => Vec3::new(0.35, 0.5, 1.0),
            Trick::Bounces(..) => Vec3::new(0.75, 0.86, 1.0),
            _ => Vec3::new(1.0, 0.58, 0.16),
        }
    }

    /// Which way it flies.
    pub fn way(&self) -> Vec2 {
        self.velocity.normalize_or(Vec2::X)
    }

    /// How much of it is left after the way it has come, 0 to 1.
    fn force(&self) -> f32 {
        self.fades.map_or(1.0, |[full, faded]| {
            let share = ((self.gone - full) / (faded - full)).clamp(0.0, 1.0);
            1.0 + (FADED - 1.0) * share
        })
    }
}

const BULLET_SPEED: f32 = 34.0;
/// How many walls a blade comes back from.
const BOUNCES: u8 = 4;
/// What the upgrades of the rack do, see `legacy::rack::words`.
const HEAVY: f32 = 10.0;
const MORE_WALLS: u8 = 3;
const CUTS_DEEPER: f32 = 1.25;
const JUMPS_FURTHER: f32 = 7.0;
const PINS_FOR: f32 = 2.4;
const GIVES_BACK: u32 = 3;
const BESIDE_THE_BAR: f32 = 1.8;
const POURS_FURTHER: f32 = 1.9;
const CARRIES_FURTHER: f32 = 1.6;
const GOES_THROUGH: u32 = 3;
const GROWS: f32 = 1.25;
const WARMS: f32 = 6.0;
const CHILLS_BESIDE: f32 = 2.2;
/// How far an arc jumps, and how much of its harm is left after that.
const JUMPS: f32 = 4.5;
const JUMP_KEEPS: f32 = 0.8;
const NAIL_SPEED: f32 = 9.5;
const MUZZLE: f32 = 17.0;
/// Tiles after which a bullet is drawn where it flies.
const MEETS_AFTER: f32 = 3.0;

/// Starts at the muzzle, and hits what is in the way of the body that fires it.
pub fn spawn_nail(
    commands: &mut Commands,
    art: &Art,
    from: Vec2,
    muzzle: Pos,
    way: Vec2,
    damage: f32,
) {
    let bullet = Bullet {
        at: from,
        beside: muzzle.tile - from,
        gone: 0.0,
        velocity: way * NAIL_SPEED,
        left: 13.0,
        damage,
        pierces: 1,
        shove: 3.0,
        fades: None,
        is_hot: false,
        trick: Trick::None,
        is_theirs: true,
        from_train: false,
        by: None,
        earner: None,
        has_hit: Vec::new(),
        is_fresh: false,
        gun: None,
        level: 0,
        has_thrown: false,
    };
    let color = Color::srgb(3.0, 0.9, 0.5);
    spawn_bullet(commands, art, muzzle, bullet, color, 7.0);
}

fn at_the_chest(pos: Pos) -> Pos {
    Pos {
        height: pos.height + MUZZLE,
        ..pos
    }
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
        from,
        Layer::NearSide,
        Nudge(1.0),
        Transform::from_rotation(Quat::from_rotation_z(way.to_angle())),
        sprite,
    ));
}

/// Where something hits a wall and nobody.
const SPARKS: Color = Color::srgb(1.0, 0.75, 0.4);
const SPLINTERS: Color = Color::srgb_u8(156, 106, 67);
/// What flies out of a body, for whoever stands right before it.
const RED_BLOOD: Color = Color::srgb(0.47, 0.05, 0.07);

/// How much of `SOUND_LIMIT` a shot is, whoever fires it.
const SHOT_SOUND: f32 = 2.0;

pub const SWING_SECONDS: f32 = 0.38;
const SWINGS_UNTIL: f32 = 0.2;
/// How early a click for the next blow or shot can come.
const CLICK_COUNTS: f32 = 0.12;
/// For so long after a shot the feet are slower.
const STEADIES: f32 = 0.4;
/// How many times as much a shot does in the moment before a blow, and to whoever lies there after it. And
/// what every other shot does.
const IN_THE_GAP: f32 = 2.5;
const BESIDE_THE_GAP: f32 = 0.6;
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
    player: Single<(&mut Player, &Pos, &Target)>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
    mut faces: Query<(&mut Face, &Pos)>,
    mut rich: Query<(Entity, &mut Rich, &Pos)>,
    (items, mut panels, mut iced): (
        Query<&Standing>,
        Query<&mut Panel>,
        Query<(Entity, &mut Iced, &Pos)>,
    ),
    (mut cues, mut cues_there, mut met): (
        MessageWriter<By>,
        MessageWriter<CueAt>,
        MessageWriter<Met>,
    ),
) {
    let (mut player, pos, target) = player.into_inner();
    let by_right = controls.of(Button::Hit);
    let by_left = match run.me.item() {
        Some(Item::Bar) => controls.of(Button::Fire),
        _ => default(),
    };
    // A click that comes a little early still counts.
    if (by_right.just || by_left.just) && player.placing.is_none() && !menu.is_open() {
        player.clicked = CLICK_COUNTS;
    }
    let is_able = player.swing == 0.0
        && player.dazed == 0.0
        && !player.is_dashing()
        && player.leap.is_none()
        && player.placing.is_none()
        && !player.busy
        && !menu.is_open();
    if !is_able {
        return;
    }
    let (by_right, by_left) = (by_right.held, by_left.held);
    // The hands break open what is in front of them, wherever the pointer is.
    let work = target
        .entity
        .filter(|_| player.is_breaking && target.action == Some(Action::Rich))
        .and_then(|entity| rich.get(entity).ok())
        .map(|(_, thing, at)| thing.nearest(at.tile, pos.tile));
    if !by_right && !by_left && player.clicked == 0.0 && work.is_none() {
        return;
    }
    let is_fresh = std::mem::take(&mut player.clicked) > 0.0;
    // From the first hard stop on they learn from every blow.
    let they_learn = hardship(run.trips) > 0;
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
    if side != Side::Train {
        run.make_sound(1.0);
    }
    let mut slash = commands.spawn((
        crate::InRun,
        Particle {
            drift: facing * 1.4,
            rise: 0.0,
            gravity: 0.0,
            left: 0.09,
        },
        Pos::at(from + facing * 0.3, pos.height + 14.0),
        side.layer(),
        Nudge(1.2),
        art.sprite(Look::Slash(direction_index(facing))),
    ));
    if side == Side::Deck {
        slash.insert(crate::rival::OnRival);
    }

    // What is outlined is hit, also at the very end of the bar.
    let hits = |at: Vec2| work == Some(at) || swing_reaches(from, facing, at);
    let counters = is_fresh
        && strangers.iter().any(|(other, at)| {
            let meets_at = other.nearest(at.tile, from);
            other.aboard == player.aboard
                && other.is_open()
                && hits(meets_at)
                && ground.wall_between(from, meets_at).is_none()
        });
    let mut has_hit = false;
    let mut thrown_at = Vec::new();
    let mut wall_in_the_way = None;
    for (mut other, at) in &mut strangers {
        let meets_at = other.nearest(at.tile, from);
        if other.aboard != player.aboard || !hits(meets_at) || !other.can_be_hurt() {
            continue;
        }
        if let Some(wall) = ground.wall_between(from, meets_at) {
            wall_in_the_way.get_or_insert(wall);
            continue;
        }
        if other.dodges((at.tile - from).normalize_or(facing), facing) {
            cues.write(by(Cue::Dashes));
            continue;
        }
        has_hit = true;
        let is_open = other.is_countered(is_fresh, counters);
        let damage = run.blow() * if is_open { 2.0 } else { 1.0 };
        let push = (at.tile - from).normalize_or(facing) * if is_open { 9.0 } else { 3.0 };
        let damage = other.takes(Harm::Bar, damage) / run.toughness(&other);
        if is_open {
            thrown_at.push(at.tile);
        }
        other.hurt(damage, push, is_open, Some(run.turn()));
        if !is_open {
            other.takes_a_blow(they_learn);
        }
        let metal = other.breed.is_mechanical();
        fragments(
            &mut commands,
            &art,
            other.breed,
            Pos::at(if metal { meets_at } else { at.tile }, at.height),
            side.layer(),
            if is_open { 26 } else { 11 },
        );
        effects.jolt(if is_open { 5.0 } else { 2.0 });
        let is_the_last = other.health() <= 0.0;
        effects.freeze(match is_the_last {
            true => 8,
            false if is_open => 6,
            false => 3,
        });
        effects.kick =
            project(facing, 0.0).normalize_or_zero() * if is_the_last { 5.0 } else { 2.5 };
        let pitch = match is_the_last {
            true => 0.7,
            false if is_open => 0.8,
            false => 1.05,
        };
        cues.write(By(if metal { Cue::HitsIron } else { Cue::Hit }, pitch));
        met.write(Met {
            at: *at,
            high: other.chest() * HEAD_OVER_CHEST,
            way: push.normalize_or(facing),
            force: if is_open || is_the_last { 1.7 } else { 1.0 },
            color: if metal { SPARKS } else { RED_BLOOD },
            by: Some(run.turn()),
            is_alive: true,
            is_over: is_the_last,
        });
    }
    let level = run.me.forged[0];
    if level > 0 {
        for (mut other, at) in &mut strangers {
            let is_beside = |it: &Vec2| (0.01..BESIDE_THE_BAR).contains(&it.distance(at.tile));
            let is_near = other.aboard == player.aboard && thrown_at.iter().any(is_beside);
            if is_near && other.can_be_hurt() && other.can_be_thrown() && !other.is_thrown() {
                let push = (at.tile - from).normalize_or(facing) * 7.0;
                other.hurt(0.0, push, true, Some(run.turn()));
            }
        }
    }
    if level > 1 && !thrown_at.is_empty() {
        player.rests = 0.0;
    }
    if level > 2 && !thrown_at.is_empty() {
        run.warm(WARMS);
    }
    if let Some(tile) = wall_in_the_way.filter(|_| !has_hit) {
        let height = pos.height + 4.0;
        spray(
            &mut commands,
            &art,
            Pos::at(tile, height),
            side.layer(),
            SPARKS,
            6,
        );
        cues.write(by(Cue::HitsIron));
        met.write(Met {
            force: 0.6,
            ..Met::of_a_thing(Pos { tile, ..*pos }, facing, SPARKS, Some(run.turn()))
        });
    }
    for (mut face, at) in &mut faces {
        // It leans against the glass, and the bar goes through that.
        let glass = Vec2::new(0.1, at.tile.y);
        if player.aboard && hits(at.tile) && ground.is_clear(from, glass) {
            face.is_hit = true;
            has_hit = true;
        }
    }
    // Aboard there are only crates, and nothing on the other side of the wall.
    let on_this_side = |at: Vec2| (at.x < TRAIN_WIDTH) == player.aboard && hits(at);
    has_hit |= strike(
        &mut commands,
        &art,
        &mut run,
        &mut ground,
        &mut chance,
        &mut effects,
        &mut cues,
        &mut met,
        &mut rich,
        side,
        from,
        on_this_side,
    );
    has_hit |= !player.aboard
        && shatter(
            &mut commands,
            &art,
            &mut ground,
            &mut cues_there,
            &mut met,
            &mut iced,
            (from, facing, Some(run.turn())),
            hits,
        );
    // Whoever has no coal breaks up what they have, whoever comes.
    let is_calm = !foe_is_near && run.rival.phase.is_none() && run.may_destroy();
    let may_break = player.aboard
        && by_right
        && !has_hit
        && target.is_pointed_at
        && (is_calm || run.is_out_of_coal);
    let mut pieces = Vec::new();
    let panel = target.entity.filter(|_| may_break);
    if let Some(entity) = panel
        && let Ok(mut panel) = panels.get_mut(entity)
    {
        cues.write(by(Cue::HitsWood));
        effects.jolt(2.0);
        let there = Pos::at(target.at, pos.height);
        met.write(Met::of_a_thing(there, facing, SPLINTERS, Some(run.turn())));
        if panel.strike() {
            commands.entity(entity).despawn();
            run.panels_gone += 1;
            cues.write(by(Cue::Breaks));
            pieces = vec![Loot::Wood; PANEL_WOOD as usize];
        }
    }
    let item = target.entity.and_then(|entity| items.get(entity).ok());
    let is_solid =
        |item: &&Standing| item.fake || run.belonging(item.id).is_some_and(|it| it.is_built());
    let item = item.filter(is_solid);
    if let Some(item) = item.filter(|item| may_break && item.kind != Kind::Stove) {
        cues.write(by(Cue::HitsWood));
        effects.jolt(2.0);
        spray(&mut commands, &art, *pos, Layer::Train, SPLINTERS, 8);
        let there = Pos::at(target.at, pos.height);
        met.write(Met::of_a_thing(there, facing, SPLINTERS, Some(run.turn())));
        if item.fake {
            run.flush_out();
            cues.write(by(Cue::CopyRises));
            say.write(Say::new(format!("The {} moves.", item.kind.make().name)));
        } else {
            let is_haunted = run.is_frozen(item.id) || run.copy_of(item.id).is_some();
            if let Some(good) = run.break_up(item.id) {
                if is_haunted {
                    run.flush_out();
                }
                pieces = good;
                cues.write(by(Cue::LostBelonging));
                say.write(Say::new(format!("It was your {}.", item.kind.make().name)));
            }
        }
    }
    for loot in pieces {
        drop_loot(&mut commands, &art, &mut chance, loot, target.at, None);
    }
}

/// How much higher than its chest somebody can be hit.
const HEAD_OVER_CHEST: f32 = 1.7 / 16.0;

/// Strike plate throws short, hot shavings. Use the same effect for a
/// bullet and a blow of the bar, and a larger spray as a machine falls.
pub fn fragments(
    commands: &mut Commands,
    art: &Art,
    breed: Breed,
    at: Pos,
    layer: Layer,
    count: usize,
) {
    if breed.is_mechanical() {
        let height = at.height + if breed == Breed::Custodian { 35. } else { 15. };
        for i in 0..count {
            let drift = Vec2::from_angle(i as f32 * 2.4) * (1.5 + (i % 5) as f32);
            let white = i % 3 == 0;
            let colour = if white {
                Color::srgb(3., 1.85, 0.66)
            } else {
                Color::srgb(2.6, 0.67, 0.14)
            };
            commands.spawn((
                speck(art, colour, if white { 3.5 } else { 2.5 }),
                Particle {
                    drift,
                    rise: 15. + (i % 7) as f32 * 9.,
                    gravity: 410.,
                    left: 0.1 + (i % 6) as f32 * 0.047,
                },
                Pos::at(at.tile, height + (i % 4) as f32),
                layer,
                Nudge(1.),
            ));
        }
        return;
    }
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
    /// Seconds for which a click still counts as one that has just come.
    clicked: f32,
    shots: u32,
    /// Those of them out of the organ, of which some are free.
    pipes: u32,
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
    figures: Res<Figures>,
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
    trigger.clicked = (trigger.clicked - dt).max(0.0);
    let click = controls.of(Button::Fire);
    let is_able = player.dazed == 0.0
        && !player.is_dashing()
        && player.leap.is_none()
        && player.placing.is_none()
        && !player.busy
        && !menu.is_open();
    let Some(held) = run.me.gun() else { return };
    if click.just && player.placing.is_none() && !menu.is_open() {
        trigger.clicked = CLICK_COUNTS;
    }
    let (gun, shape) = (held.gun, held.gun.shape());
    // One shot of the heavy ones is a kill already, so fingers do less for them.
    let each = if shape.damage < HEAVY { 0.75 } else { 0.88 };
    let quick = ops::powf(each, f32::from(run.count(Perk::Fingers) as u8));
    if run.me.loading > 0.0 {
        run.me.loading -= dt;
        if run.me.loading <= 0.0 {
            run.me.loading = 0.0;
            let takes = (held.holds() - held.loaded).min(run.me.rounds);
            run.me.rounds -= takes;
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
        if run.me.rounds > 0 {
            run.me.loading = shape.loads * quick;
            cues.write(by(Cue::Loads));
        } else if click.just || controls.of(Button::Reload).just {
            cues.write(by(Cue::Clicks));
            say.write(Say::new("No rounds left."));
        }
        return;
    }
    // A click between two shots must not get lost, since the moment for it is short.
    let is_wanted = click.held || trigger.clicked > 0.0;
    if !is_wanted || !is_able || trigger.wait > 0.0 || held.loaded == 0 {
        return;
    }
    let is_fresh = std::mem::take(&mut trigger.clicked) > 0.0;
    let level = run.me.forged[place(Item::Gun(gun))];
    if gun != Gun::Organ || level < 1 {
        player.steadies = STEADIES;
    }
    trigger.wait = shape.every * quick;
    trigger.shots += 1;
    run.make_sound(SHOT_SOUND);
    run.note_a_shot();
    trigger.pipes += u32::from(gun == Gun::Organ);
    let is_free = gun == Gun::Organ && level > 2 && trigger.pipes.is_multiple_of(3);
    if let Some(held) = run.me.held_mut(gun).filter(|_| !is_free) {
        held.loaded -= 1;
    }
    player.busy = true;
    player.recoil = 0.11 + 0.011 * shape.kick;
    if let Some(at) = aim.at {
        player.facing = (at - pos.tile).normalize_or(player.facing);
    }
    let is_third = run.has(Perk::Nerves) && trigger.shots.is_multiple_of(3);
    let barrel = held.barrel();
    let carries = match gun {
        Gun::Scattergun if level > 2 => barrel * CARRIES_FURTHER,
        _ => barrel,
    };
    let (color, length, light) = gun.glows();
    let muzzle = muzzle(&figures, run.skin(), gun, *pos, player.facing);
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
            muzzle,
            // It begins at the body, or it would miss whoever stands closer than the muzzle.
            Bullet {
                at: pos.tile,
                beside: muzzle.tile - pos.tile - player.facing * MUZZLE_AHEAD,
                gone: 0.0,
                velocity: way * shape.flies,
                left: shape.reach * carries + MUZZLE_AHEAD,
                damage: shape.damage * barrel * harm(level) * if is_third { 3.0 } else { 1.0 },
                pierces: match gun {
                    Gun::Nailer if level > 2 => GOES_THROUGH,
                    _ => shape.pierces,
                },
                shove: shape.shove,
                fades: shape.fades.map(|tiles| tiles.map(|tile| tile * carries)),
                is_hot: held.has(Part::Hot),
                trick: match shape.trick {
                    Trick::Bounces(walls) if level > 0 => Trick::Bounces(walls + MORE_WALLS),
                    trick => trick,
                },
                is_theirs: false,
                from_train: player.aboard,
                by: Some(run.turn()),
                earner: Some(run.turn()),
                has_hit: Vec::new(),
                is_fresh,
                gun: Some(gun),
                level,
                has_thrown: false,
            },
            if is_third {
                Color::srgb(4.0, 1.2, 0.8)
            } else {
                color
            },
            length,
        );
    }
    flash(
        &mut commands,
        muzzle,
        light,
        // Everything around is seen for a moment, but a fast gun must not flicker.
        170.0 + 20.0 * shape.kick,
        1.0 + 0.28 * shape.kick,
        0.06,
    );
    let ahead = project(player.facing, 0.0).normalize_or(Vec2::X);
    for (far, size) in [(-2.0, 5.0), (2.0, 3.0), (5.0, 2.0)] {
        commands.spawn((
            speck(&art, Color::srgb(1.7, 1.3, 0.6), size),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: 0.05,
            },
            on_screen_by(muzzle, ahead * far),
            Layer::NearSide,
            Nudge(1.1),
        ));
    }
    if shape.kick > 5.0 {
        let smoke = Pos {
            height: muzzle.height - 4.0,
            ..muzzle
        };
        steam(
            &mut commands,
            &art,
            smoke,
            Layer::NearSide,
            player.facing,
            3,
            0.35,
            0.5,
        );
    }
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
        Pos::at(pos.tile, pos.height + MUZZLE),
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
    mut ground: ResMut<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    (mut cues_there, mut met): (MessageWriter<CueAt>, MessageWriter<Met>),
    mut players: Query<(&mut Player, &Pos), Without<Bullet>>,
    mut bullets: Query<(Entity, &mut Bullet, &mut Pos, &Born, &mut Transform), Without<Stranger>>,
    mut strangers: Query<(Entity, &mut Stranger, &Pos, &Born)>,
    mut faces: Query<(&mut Face, &Pos), (Without<Bullet>, Without<Stranger>)>,
    mut tanks: Query<(&mut Tank, &Pos), (Without<Bullet>, Without<Stranger>)>,
    (mut rods, mut iced): (
        Query<(Entity, &mut HotRod, &Pos), (Without<Bullet>, Without<Stranger>)>,
        Query<(Entity, &mut Iced, &Pos), (Without<Bullet>, Without<Stranger>)>,
    ),
    mut quiet: Local<f32>,
) {
    const STRIDE: f32 = 0.22;
    /// Tiles before a wall where a bullet ends.
    const BEFORE: f32 = 0.02;
    /// Seconds between two sounds of a wall, since a load of shot hits it all at once.
    const RINGS_EVERY: f32 = 0.06;
    let dt = time.delta_secs().min(0.05);
    *quiet = (*quiet - dt).max(0.0);
    let turn = run.turn();
    let mut lies = [false; SEATS];
    run.for_each(|run| lies[run.turn()] = run.me.fallen.is_some());
    let in_order = bullets.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
    for (entity, mut bullet, mut pos, _, mut turned) in in_order {
        // The one it can hit is the one closest to it.
        let Some((mut player, at)) = nearest_to(&mut players, lies, bullet.at) else {
            break;
        };
        run.turn_to(player.who);
        let mut goes = (bullet.velocity.length() * dt).min(bullet.left);
        let mut way = bullet.velocity.normalize_or_zero();
        let mut is_spent = false;
        while goes > 0.0 && !is_spent {
            let step = goes.min(STRIDE);
            goes -= step;
            bullet.left -= step;
            bullet.gone += step;
            let next = bullet.at + way * step;
            let wall = ground.wall_between(bullet.at, next);
            bullet.at = wall.map_or(next, |wall| wall - way * BEFORE);
            let beside = bullet.beside * (1.0 - bullet.gone / MEETS_AFTER).max(0.0);
            pos.tile = bullet.at + beside;
            // The ice does not stop it.
            shatter(
                &mut commands,
                &art,
                &mut ground,
                &mut cues_there,
                &mut met,
                &mut iced,
                (bullet.at, way, bullet.by),
                |at| is_met(bullet.at, at),
            );
            if bullet.is_theirs {
                let is_met = bullet.at.distance(at.tile) < 0.45;
                if is_met && !player.is_dashing() && ground.is_clear(bullet.at, at.tile) {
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
                        (bullet.damage, Toll::Strangers),
                        push,
                    );
                }
            } else {
                let (mut jumps_from, mut chills_at) = (None, None);
                let in_order = strangers.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
                for (who, mut other, there, _) in in_order {
                    let is_close = there.tile.distance(bullet.at) < other.girth();
                    if !is_close || !other.can_be_hurt() || bullet.has_hit.contains(&who) {
                        continue;
                    }
                    if bullet.from_train && other.is_boss() {
                        continue;
                    }
                    if !ground.is_clear(bullet.at, other.nearest(there.tile, bullet.at)) {
                        continue;
                    }
                    let is_open = other.is_open();
                    let force = bullet.force();
                    let push = way * bullet.shove * force;
                    // A load of shot is one hit for the ear, and another one if it kills.
                    let is_heard = !other.is_struck_now();
                    // The same gap as for the bar. A watchdog knows nothing of it.
                    let can_throw = bullet.by.is_some() && other.can_be_thrown();
                    let has =
                        |gun: Gun, level: u8| bullet.gun == Some(gun) && bullet.level >= level;
                    let was_down = other.is_thrown();
                    let is_timed = can_throw && other.is_countered(bullet.is_fresh, false);
                    let is_carried_along = has(Gun::Longarm, 1) && bullet.has_thrown
                        || has(Gun::Scattergun, 2) && force == 1.0
                        || has(Gun::Lance, 2) && other.is_chilled();
                    let is_countered = is_timed || can_throw && !was_down && is_carried_along;
                    let (pins, loads_one) = (has(Gun::Nailer, 1), has(Gun::Scattergun, 1));
                    let (loads_more, burns) = (has(Gun::Nailer, 2), has(Gun::Organ, 2));
                    let (gives_back, slows) = (has(Gun::Longarm, 2), has(Gun::Lance, 1));
                    let (sets_fire, has_spread) = (has(Gun::Saw, 3), has(Gun::Lance, 3));
                    let twice = if is_timed && has(Gun::Longarm, 3) {
                        2.0
                    } else {
                        1.0
                    };
                    bullet.has_thrown |= is_timed;
                    let share = twice
                        * match can_throw {
                            true if is_countered || other.is_thrown() => IN_THE_GAP,
                            true => BESIDE_THE_GAP,
                            false => 1.0,
                        };
                    let damage = other.takes(Harm::Bullets, bullet.damage * force * share)
                        / run.toughness(&other);
                    other.hurt(damage, push, is_countered, bullet.earner);
                    if is_countered && pins {
                        other.stagger(PINS_FOR);
                    }
                    if burns && was_down {
                        other.burns = 3.0;
                    }
                    let back = match other.health() <= 0.0 {
                        _ if is_timed && loads_more => GIVES_BACK,
                        _ if is_timed && loads_one => 1,
                        true if gives_back => 1,
                        _ => 0,
                    };
                    if back > 0
                        && let (Some(by), Some(gun)) = (bullet.by, bullet.gun)
                        && run.person(by).is_some()
                    {
                        run.on_turn_of(by, |run| {
                            if let Some(held) = run.me.held_mut(gun) {
                                held.loaded = (held.loaded + back).min(held.holds());
                            }
                        });
                    }
                    if is_countered {
                        effects.freeze(5);
                        if bullet.by == Some(effects.here) {
                            effects.jolt(4.0);
                        }
                    } else if can_throw {
                        other.goes_on();
                    }
                    let metal = other.breed.is_mechanical();
                    let cue = match other.health() <= 0.0 {
                        _ if is_countered => Some(Cue::Hit),
                        true if metal => Some(Cue::FrameRattles),
                        false if metal => is_heard.then_some(Cue::HitsIron),
                        true => Some(Cue::Hit),
                        false => is_heard.then_some(Cue::Flesh),
                    };
                    cues_there.write_batch(cue.map(|cue| cue.at(there.tile)));
                    let is_over = other.health() <= 0.0;
                    let force = (bullet.damage * force / 12.0).clamp(0.3, 1.4);
                    met.write(Met {
                        at: *there,
                        high: other.chest() * HEAD_OVER_CHEST,
                        way,
                        force: if is_heard || is_over { force } else { 0.0 },
                        color: if metal { SPARKS } else { RED_BLOOD },
                        by: bullet.by,
                        is_alive: true,
                        is_over,
                    });
                    if is_over && has_spread {
                        chills_at = Some(there.tile);
                    }
                    if bullet.is_hot || bullet.trick == Trick::Burns || sets_fire {
                        other.burns = 3.0;
                    }
                    if bullet.trick == Trick::Chills {
                        other.chill(if slows { 8.0 } else { 4.0 });
                    }
                    let layer = ground.side(other.aboard).layer();
                    let place = if metal {
                        other.nearest(there.tile, bullet.at)
                    } else {
                        there.tile
                    };
                    fragments(
                        &mut commands,
                        &art,
                        other.breed,
                        Pos::at(place, there.height),
                        layer,
                        match is_open {
                            _ if is_countered => 26,
                            true => 10,
                            false => 6,
                        },
                    );
                    effects.jolt(1.5);
                    bullet.has_hit.push(who);
                    // Whoever has fired it may have left since.
                    if let Some(by) = bullet.by.filter(|by| run.person(*by).is_some()) {
                        let bodies = bullet.has_hit.iter().filter(|it| !rods.contains(**it));
                        let bodies = bodies.count() as u32;
                        run.on_turn_of(by, |run| match bullet.trick {
                            Trick::Jumps => run.note_a_chain(bodies),
                            Trick::Bounces(left) if left < BOUNCES => run.me.feats.banked = true,
                            _ => {}
                        });
                    }
                    if bullet.has_hit.len() as u32 >= bullet.pierces {
                        is_spent = true;
                        break;
                    }
                    if bullet.trick == Trick::Jumps {
                        jumps_from = Some(there.tile);
                        break;
                    }
                }
                if let Some(from) = chills_at {
                    for (_, mut other, there, _) in &mut strangers {
                        if there.tile.distance(from) < CHILLS_BESIDE {
                            other.chill(8.0);
                        }
                    }
                }
                if let Some(from) = jumps_from {
                    let jumps = if bullet.level > 0 {
                        JUMPS_FURTHER
                    } else {
                        JUMPS
                    };
                    let next = strangers
                        .iter()
                        .filter(|(who, other, there, ..)| {
                            other.can_be_hurt()
                                && !(bullet.from_train && other.is_boss())
                                && !bullet.has_hit.contains(who)
                                && there.tile.distance(from) < jumps
                                && ground.is_clear(from, there.tile)
                        })
                        .map(|(_, _, there, ..)| *there)
                        .min_by(|a, b| {
                            let away = |pos: &Pos| pos.tile.distance(from);
                            away(a).total_cmp(&away(b)).then(by_place(a, b))
                        });
                    match next {
                        Some(next) => {
                            way = (next.tile - from).normalize_or(way);
                            bullet.at = from;
                            bullet.beside = Vec2::ZERO;
                            bullet.velocity = way * bullet.velocity.length();
                            bullet.left = next.tile.distance(from) + 1.0;
                            bullet.damage *= match bullet.level {
                                0 | 1 => JUMP_KEEPS,
                                2 => 1.0,
                                _ => GROWS,
                            };
                            turned.rotation =
                                Quat::from_rotation_z(project(bullet.velocity, 0.0).to_angle());
                            cues_there.write(Cue::Clicks.at(from));
                            continue;
                        }
                        None => is_spent = true,
                    }
                }
                for (rod, mut it, there) in &mut rods {
                    let is_met = there.tile.distance(bullet.at) < HotRod::GIRTH;
                    if is_met && !is_spent && !bullet.has_hit.contains(&rod) {
                        it.holds -= bullet.damage * bullet.force();
                        bullet.has_hit.push(rod);
                        is_spent |= bullet.has_hit.len() as u32 >= bullet.pierces;
                        cues_there.write(Cue::HitsIron.at(there.tile));
                        let there = Pos::at(there.tile, 8.0);
                        spray(&mut commands, &art, there, Layer::NearSide, SPARKS, 4);
                    }
                }
                for (mut face, there) in &mut faces {
                    if player.aboard && there.tile.distance(bullet.at) < 0.8 {
                        face.is_hit = true;
                        is_spent = true;
                    }
                }
            }
            if wall.is_some()
                && !is_spent
                && let Trick::Bounces(more) = bullet.trick
                && more > 0
            {
                way = off_the_wall(&ground, bullet.at, way);
                bullet.velocity = way * bullet.velocity.length();
                bullet.trick = Trick::Bounces(more - 1);
                bullet.damage *= if bullet.level > 1 { CUTS_DEEPER } else { 1.0 };
                bullet.beside = Vec2::ZERO;
                bullet.has_hit.clear();
                turned.rotation = Quat::from_rotation_z(project(bullet.velocity, 0.0).to_angle());
                let there = Pos {
                    tile: bullet.at,
                    ..*pos
                };
                spray(&mut commands, &art, there, Layer::NearSide, SPARKS, 5);
                cues_there.write(Cue::HitsIron.at(bullet.at));
                continue;
            }
            if wall.is_some() && !is_spent {
                is_spent = true;
                let there = Pos {
                    tile: bullet.at,
                    ..*pos
                };
                crack_tank(&mut tanks, bullet.at, bullet.damage * bullet.force());
                spray(&mut commands, &art, there, Layer::NearSide, SPARKS, 4);
                let height = there.height - MUZZLE;
                met.write(Met {
                    force: 0.3,
                    ..Met::of_a_thing(Pos { height, ..there }, way, SPARKS, bullet.by)
                });
                if *quiet == 0.0 {
                    *quiet = RINGS_EVERY;
                    cues_there.write(Cue::HitsIron.at(bullet.at));
                }
            }
        }
        if is_spent || bullet.left <= 0.0 {
            if bullet.trick == Trick::Burns {
                pour_slag(&mut commands, &art, &ground, &bullet);
            }
            commands.entity(entity).despawn();
        }
    }
    run.turn_to(turn);
}

/// Which way a blade flies on that has come to a wall this way.
fn off_the_wall(ground: &Ground, at: Vec2, way: Vec2) -> Vec2 {
    let is_blocked = |step: Vec2| ground.wall_between(at, at + step * 0.2).is_some();
    let across = is_blocked(Vec2::new(way.x, 0.0));
    let along = is_blocked(Vec2::new(0.0, way.y));
    match (across, along) {
        (true, false) => Vec2::new(-way.x, way.y),
        (false, true) => Vec2::new(way.x, -way.y),
        _ => -way,
    }
}

/// Slag that lies there and burns whoever walks through it, but none of the players.
#[derive(Component)]
pub struct Slag {
    left: f32,
    /// Until it burns them again.
    wait: f32,
    earner: Option<usize>,
    from_train: bool,
    reaches: f32,
    harm: f32,
    /// Whoever stands in it can hardly walk.
    sticks: bool,
}

const SLAG_BURNS_FOR: f32 = 4.0;
const SLAG_REACHES: f32 = 1.2;
const SLAG_EVERY: f32 = 0.4;
const SLAG_HARM: f32 = 2.2;

/// Aboard it goes out at once, or it would burn the floor.
fn pour_slag(commands: &mut Commands, art: &Art, ground: &Ground, bullet: &Bullet) {
    let at = bullet.at;
    let reaches = if bullet.level > 0 {
        POURS_FURTHER
    } else {
        SLAG_REACHES
    };
    let burns_for = SLAG_BURNS_FOR * if bullet.level > 1 { 2.0 } else { 1.0 };
    let side = ground.side(at.x < TRAIN_WIDTH);
    let place = Pos::at(at, side.floor() + 1.0);
    let glowing = Color::srgb(3.2, 1.0, 0.25);
    spray(commands, art, place, side.layer(), glowing, 14);
    if side == Side::Train {
        return;
    }
    for index in 0..16 {
        // Around the middle, as evenly as the seeds of a sunflower.
        let far = reaches * ops::sqrt((index as f32 + 0.5) / 16.0);
        let around = Vec2::from_angle(index as f32 * 2.4) * far;
        commands.spawn((
            speck(art, glowing, if index % 3 == 0 { 3.0 } else { 2.0 }),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: burns_for * (1.0 - 0.03 * index as f32),
            },
            Pos::at(at + around, side.floor() + 1.0),
            side.layer(),
            Nudge(-0.5),
        ));
    }
    let mut slag = commands.spawn((
        crate::InRun,
        Slag {
            left: burns_for,
            wait: 0.0,
            earner: bullet.earner,
            from_train: bullet.from_train,
            reaches,
            harm: SLAG_HARM * harm(bullet.level),
            sticks: bullet.level > 2,
        },
        place,
        Glow::new(Vec3::new(1.0, 0.4, 0.1), 130.0, 1.0)
            .flickers(0.3)
            .lifted(5.0),
    ));
    match side {
        Side::Deck => slag.insert(crate::rival::OnRival),
        _ => slag.insert(AtStop),
    };
}

pub fn burn_slag(
    mut commands: Commands,
    time: Res<Time>,
    ground: Res<Ground>,
    run: Res<Run>,
    mut slag: Query<(Entity, &mut Slag, &Pos, &Born)>,
    mut strangers: Query<(&mut Stranger, &Pos, &Born), Without<Slag>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut slag, at, _) in slag.iter_mut().sort_by::<(&Pos, &Born)>(by_turn) {
        slag.left -= dt;
        slag.wait -= dt;
        if slag.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if slag.wait > 0.0 {
            continue;
        }
        slag.wait = SLAG_EVERY;
        for (mut other, there, _) in strangers.iter_mut().sort_by::<(&Pos, &Born)>(by_turn) {
            let is_in = !other.aboard && there.tile.distance(at.tile) < slag.reaches;
            if slag.from_train && other.is_boss() {
                continue;
            }
            if is_in && other.can_be_hurt() && ground.is_clear(at.tile, there.tile) {
                let harm = slag.harm / run.toughness(&other);
                other.hurt(harm, Vec2::ZERO, false, slag.earner);
                other.burns = other.burns.max(0.8);
                if slag.sticks {
                    other.chill(1.0);
                }
            }
        }
    }
}

/// Whoever still stands and is closest to a place.
fn nearest_to<'a>(
    players: &'a mut Query<(&mut Player, &Pos), Without<Bullet>>,
    lies: [bool; SEATS],
    to: Vec2,
) -> Option<(Mut<'a, Player>, &'a Pos)> {
    let away = |pos: &Pos| pos.tile.distance(to);
    players
        .iter_mut()
        .filter(|(player, _)| !lies[player.who])
        .min_by(|(a, at_a), (b, at_b)| away(at_a).total_cmp(&away(at_b)).then(a.who.cmp(&b.who)))
}

/// How far it sees, in tiles.
const WATCHES: f32 = 8.0;

/// Every watchdog looks for something to shoot at, in the half it faces.
pub fn keep_watch(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<CueAt>,
    mut say: MessageWriter<Say>,
    strangers: Query<(&Stranger, &Pos)>,
    mut wait: Local<f32>,
    // By whose rounds are gone.
    mut is_told: Local<[bool; SEATS]>,
) {
    *wait -= time.delta_secs();
    for (who, is_told) in is_told.iter_mut().enumerate() {
        *is_told &= run.person(who).is_none_or(|it| it.rounds == 0);
    }
    let dogs: Vec<_> = run
        .belongings
        .iter()
        .filter(|thing| thing.kind == Kind::Watchdog && thing.is_built() && !thing.is_lifted)
        .filter_map(|thing| {
            let at = thing.place.pos(thing.kind);
            Some((at, thing.place.faces(), thing.builder?))
        })
        .collect();
    if *wait > 0.0 || dogs.is_empty() {
        return;
    }
    let mut has_shot = false;
    for (dog, faces, builder) in dogs {
        if run.person(builder).is_none() {
            continue;
        }
        let prey = strangers
            .iter()
            .filter(|(other, at)| {
                other.is_awake()
                    && other.can_be_hurt()
                    && !other.is_boss()
                    && at.height >= FLOOR
                    && at.tile.distance(dog.tile) < WATCHES
                    && (at.tile - dog.tile).dot(faces) > 0.0
                    && ground.is_clear(dog.tile, at.tile)
            })
            .min_by(|(_, a), (_, b)| {
                let away = |pos: &Pos| pos.tile.distance(dog.tile);
                away(a).total_cmp(&away(b)).then(by_place(a, b))
            });
        let Some((_, at)) = prey else { continue };
        if !run.spend_a_round(builder) {
            if !std::mem::replace(&mut is_told[builder], true) {
                cues.write(Cue::Clicks.at(dog.tile));
                say.write(Say::new("The watchdog has no rounds left."));
            }
            continue;
        }
        has_shot = true;
        run.make_sound(SHOT_SOUND);
        let way = (at.tile - dog.tile).normalize_or(Vec2::Y);
        let bullet = Bullet {
            at: dog.tile,
            beside: Vec2::ZERO,
            gone: 0.0,
            velocity: way * BULLET_SPEED,
            left: 9.0,
            damage: 3.5,
            pierces: 1,
            shove: 2.0,
            fades: None,
            is_hot: false,
            trick: Trick::None,
            is_theirs: false,
            by: None,
            from_train: true,
            earner: Some(builder),
            has_hit: Vec::new(),
            is_fresh: false,
            gun: None,
            level: 0,
            has_thrown: false,
        };
        let color = Color::srgb(1.6, 3.0, 3.4);
        spawn_bullet(&mut commands, &art, at_the_chest(dog), bullet, color, 10.0);
        flash(
            &mut commands,
            dog,
            Vec3::new(0.5, 0.9, 1.0),
            90.0,
            1.2,
            0.05,
        );
        cues.write(Cue::Shot(Gun::Nailer).at(dog.tile));
    }
    *wait = if has_shot { 0.45 } else { 0.15 };
}
