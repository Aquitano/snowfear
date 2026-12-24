use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    cold::{Exposure, Stage},
    controls::{Button, Controls},
    effects::{Effects, Say, spray},
    furnish::{Placing, put_back},
    gear::Gear,
    ground::Ground,
    interact::{Action, Target},
    iso::{Layer, Pos, by_place, screen_to_tile_direction},
    lamps::Soft,
    menu::Menus,
    mouse::Mouse,
    run::{Loot, NAMES, Run},
    sledge,
    sound::{By, Cue},
    stops::Smashable,
    strangers::{BLACK_BLOOD, Blow, Stranger},
    traces::Treads,
    train::TRAIN_WIDTH,
    view::{Glow, Mood},
};

#[derive(Component, Clone, Debug)]
pub struct Player {
    /// Place in the crew. The first player is 0.
    pub who: usize,
    pub aboard: bool,
    pub facing: Vec2,
    pub stride: f32,
    /// Counts down through the visible swing, then through the recovery.
    pub swing: f32,
    /// Knocked off balance.
    pub dazed: f32,
    pub stance: Stance,
    /// A stranger has hold of them.
    pub held: bool,
    /// Seconds in which no other stranger gets hold of them.
    pub slips_for: f32,
    /// The sledge whose rope they have over the shoulder.
    pub rope: Option<Entity>,
    /// Waiting at the bunk for the other one.
    pub resting: bool,
    /// What they are about to put down.
    pub placing: Option<Placing>,
    /// Something hunts aboard.
    pub is_threatened: bool,
    /// Seconds until the next drop falls from a wound.
    pub drips_in: f32,
    /// How many tunnels the train had passed when they were left behind.
    pub left_at: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stance {
    Up,
    /// Fallen from the cold, with seconds left for the other one to come. Only happens to two.
    Down {
        left: f32,
    },
    /// Nobody came. The train may leave.
    Lost,
}

impl Default for Player {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Player {
    fn new(who: usize) -> Self {
        Self {
            who,
            aboard: true,
            facing: Vec2::Y,
            stride: 0.0,
            swing: 0.0,
            dazed: 0.0,
            stance: Stance::Up,
            held: false,
            slips_for: 0.0,
            rope: None,
            resting: false,
            placing: None,
            is_threatened: false,
            drips_in: 0.0,
            left_at: 0,
        }
    }

    pub fn is_up(&self) -> bool {
        self.stance == Stance::Up
    }

    pub fn climb_in(&mut self, pos: &mut Pos, tile: Vec2, facing: Vec2) {
        self.aboard = true;
        self.rope = None;
        self.facing = facing;
        pos.tile = tile;
    }
}

/// What the other player needs to know about someone.
#[derive(Clone, Copy)]
pub struct Mate {
    pub who: usize,
    pub tile: Vec2,
    pub aboard: bool,
    pub stance: Stance,
    pub resting: bool,
}

impl Mate {
    pub fn of(player: &Player, pos: &Pos) -> Self {
        Self {
            who: player.who,
            tile: pos.tile,
            aboard: player.aboard,
            stance: player.stance,
            resting: player.resting,
        }
    }

    pub fn name(&self) -> &'static str {
        NAMES[self.who]
    }

    /// Whether something can go from hand to hand between them and someone here.
    pub fn can_hand_over(&self, aboard: bool, tile: Vec2) -> bool {
        self.aboard == aboard
            && self.stance == Stance::Up
            && self.tile.distance(tile) < HAND_OVER_REACH
    }
}

pub fn other_than(crew: &[Mate], who: usize) -> Option<Mate> {
    crew.iter().find(|mate| mate.who != who).copied()
}

#[derive(Component)]
pub struct BurningFlare {
    pub left: f32,
}

#[derive(Component)]
pub struct Dropped(pub Loot);

pub const SWING_SECONDS: f32 = 0.55;
/// Longer than a stranger needs to grab.
const GLANCED_SECONDS: f32 = 0.85;
const SWING_VISIBLE_UNTIL: f32 = 0.3;
const REACH: f32 = 1.6;
const OWN_LIGHT: f32 = 0.36;
pub const FLARE_SECONDS: f32 = 8.0;

const CRAWLING_SPEED: f32 = 0.6;
/// How long someone lies in the snow before it is too late.
pub const DOWN_SECONDS: f32 = 35.0;
const HELP_SECONDS: f32 = 1.4;
const HELPED_WARMTH: f32 = 30.0;
const HELP_COST: f32 = 12.0;
const HAND_OVER_REACH: f32 = 1.6;

pub fn spawn_player(commands: &mut Commands, art: &Art, run: &Run, who: usize) {
    commands.spawn((
        crate::InRun,
        Player::new(who),
        Controls::default(),
        Target::default(),
        Exposure::default(),
        Treads::default(),
        Pos::new(2.5, 3.4 + who as f32 * 1.4, FLOOR),
        Layer::Train,
        art.sprite(Look::Survivor {
            skin: run.skins[who],
            band: run.band(who),
            direction: 2,
            frame: 0,
            load: 0,
            bar: false,
        }),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.82, 0.58),
            radius: 96.0,
            power: OWN_LIGHT,
            flicker: 0.05,
            lift: 18.0,
            in_train: false,
            halo: None,
        },
    ));
}

/// Aboard, the player's own light only shows once the lamps are out.
pub fn dim_own_light(mood: Res<Mood>, mut players: Query<(&Player, &mut Glow)>) {
    for (player, mut glow) in &mut players {
        glow.power = OWN_LIGHT * if player.aboard { mood.tunnel } else { 1.0 };
    }
}

pub fn walk(
    time: Res<Time>,
    ground: Res<Ground>,
    run: Res<Run>,
    menu: Res<Menus>,
    mouse: Res<Mouse>,
    mut players: Query<(&mut Player, &mut Pos, &Controls)>,
) {
    let dt = time.delta_secs().min(0.05);
    let pulled: Vec<Entity> = players
        .iter()
        .filter(|(.., controls)| controls.walk != Vec2::ZERO)
        .filter_map(|(player, ..)| player.rope)
        .collect();
    for (mut player, mut pos, controls) in &mut players {
        player.swing = (player.swing - dt).max(0.0);
        player.dazed = (player.dazed - dt).max(0.0);
        player.slips_for = (player.slips_for - dt).max(0.0);

        let by_keys = screen_to_tile_direction(controls.walk);
        let direction = if by_keys == Vec2::ZERO {
            mouse.heading.unwrap_or_default()
        } else {
            by_keys
        };
        let stuck = player.dazed > 0.0 || player.stance == Stance::Lost;
        if direction == Vec2::ZERO || menu.holds(player.who) || stuck {
            player.stride = 0.0;
            continue;
        }
        player.facing = mouse.faces.unwrap_or(direction);
        player.resting = false;
        let hands = pulled
            .iter()
            .filter(|rope| player.rope == Some(**rope))
            .count();
        let speed = match (player.stance, hands) {
            (Stance::Down { .. }, _) => CRAWLING_SPEED,
            (_, 0) => run.crew[player.who].walking_speed(),
            (_, hands) => sledge::pace(hands),
        } * if player.swing > SWING_VISIBLE_UNTIL {
            0.4
        } else {
            1.0
        };
        let before = pos.tile;
        pos.tile = ground.slide(pos.tile, direction * speed * dt, player.aboard);
        let moved = pos.tile.distance(before);
        player.stride = if moved > 0.0 {
            player.stride + moved * 2.6
        } else {
            0.0
        };
    }
}

/// Whether a swing from here hits something there.
pub fn swing_reaches(from: Vec2, facing: Vec2, target: Vec2) -> bool {
    let away = target - from;
    away.length() < REACH && away.normalize_or_zero().dot(facing) > 0.2 || away.length() < 0.6
}

pub fn swing(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    menu: Res<Menus>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&mut Player, &Pos, &Controls, &Target), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &mut Pos)>,
    smashables: Query<(Entity, &Pos), (With<Smashable>, Without<Stranger>, Without<Player>)>,
    mut ground: ResMut<Ground>,
) {
    let mut swings = Vec::new();
    for (mut player, pos, controls, target) in &mut players {
        let danger_aboard = strangers
            .iter()
            .any(|(stranger, _)| stranger.aboard == player.aboard);
        // Aboard, the swing key only works against someone. Breaking your own things takes a long press.
        let may_swing = !player.aboard || danger_aboard;
        let busy = menu.holds(player.who) || player.swing > 0.0 || !player.is_up();
        if !controls.hit.just || !may_swing || busy || player.held {
            continue;
        }
        player.swing = SWING_SECONDS;
        player.rope = None;
        let aimed_at = target.entity;
        swings.push((player.who, player.aboard, player.facing, pos.tile, aimed_at));
    }

    let mut broken = Vec::new();
    let mut glanced = Vec::new();
    for (who, aboard, facing, from, aimed_at) in swings {
        cues.write(By(who, Cue::Swing));
        let in_reach = |target: Vec2| swing_reaches(from, facing, target);
        for (mut stranger, mut at) in &mut strangers {
            if stranger.aboard == aboard && in_reach(at.tile) {
                let blow = stranger.take_hit(if run.has_bar { 2 } else { 1 });
                let is_thrown = blow == Blow::Throws;
                if blow == Blow::Glances {
                    glanced.push(who);
                    say.write(Say::to(who, "Too soon. Strike when it reaches for you."));
                }
                let push = if is_thrown { 1.0 } else { 0.25 };
                let shove = (at.tile - from).normalize_or_zero() * push;
                at.tile = ground.slide(at.tile, shove, stranger.aboard);
                spray(
                    &mut commands,
                    &art,
                    *at,
                    Layer::NearSide,
                    BLACK_BLOOD,
                    if is_thrown { 30 } else { 9 },
                );
                effects.jolt(who, if is_thrown { 5.0 } else { 1.5 });
                cues.write(By(who, Cue::Hit));
            }
        }
        for (mut other, at, ..) in &mut players {
            let hit = other.who != who && other.aboard == aboard && in_reach(at.tile);
            // Nobody minds a knock while something has hold of them.
            if hit && other.is_up() && !other.held {
                other.dazed = 0.35;
                other.rope = None;
                effects.jolt(who, 1.5);
                effects.jolt(other.who, 1.5);
                cues.write(By(who, Cue::Hit));
                say.write(Say::to(who, format!("You hit {}.", NAMES[other.who])));
            }
        }
        if aboard {
            continue;
        }
        for (entity, at) in smashables.iter().sort_by::<&Pos>(|a, b| by_place(a, b)) {
            // The prompt has promised this one, even if the last step led away from it.
            let is_hit = in_reach(at.tile) || aimed_at == Some(entity);
            if !is_hit || broken.contains(&entity) {
                continue;
            }
            broken.push(entity);
            commands.entity(entity).despawn();
            ground.outside_blocked.remove(&at.tile.floor().as_ivec2());
            spray(
                &mut commands,
                &art,
                *at,
                Layer::NearSide,
                Color::srgb_u8(156, 106, 67),
                14,
            );
            effects.jolt(who, 1.5);
            cues.write(By(who, Cue::Smash));
            let found = match run.rng.u8(0..10) {
                0..=6 => Some(Loot::Wood),
                7 => Some(Loot::Coal),
                8 => Some(Loot::Flare),
                _ => None,
            };
            if let Some(loot) = found {
                drop_loot(&mut commands, &art, loot, at.tile);
            }
        }
    }
    for (mut player, ..) in &mut players {
        if glanced.contains(&player.who) {
            player.swing = GLANCED_SECONDS;
        }
    }
}

pub fn loot_look(loot: Loot) -> Look {
    match loot {
        Loot::Coal => Look::CoalSack,
        Loot::Scrap => Look::ScrapSack,
        Loot::Wood => Look::Planks,
        Loot::Find(kind) => kind.make().look,
        Loot::Flare => Gear::Flare.look(),
        Loot::FireCan => Gear::FireCan.look(),
    }
}

pub fn drop_loot(commands: &mut Commands, art: &Art, loot: Loot, tile: Vec2) {
    commands.spawn((
        crate::InRun,
        crate::stops::AtStop,
        Dropped(loot),
        Action::PickUp,
        Pos::new(tile.x, tile.y, 0.0),
        Layer::NearSide,
        art.sprite(loot_look(loot)),
    ));
}

/// Where something can lie so that nobody loses it under the wheels.
fn beside_the_train(tile: Vec2) -> Vec2 {
    tile.max(Vec2::new(TRAIN_WIDTH + 0.2, f32::MIN))
}

pub fn use_bag(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<By>,
    menu: Res<Menus>,
    mut say: MessageWriter<Say>,
    players: Query<(&Player, &Pos, &Controls)>,
) {
    let crew: Vec<Mate> = players
        .iter()
        .map(|(player, pos, _)| Mate::of(player, pos))
        .collect();
    for (player, pos, controls) in &players {
        let who = player.who;
        if player.aboard || menu.holds(who) || !player.is_up() || !controls.drop.just {
            continue;
        }
        let Some(loot) = run.crew[who].bag.pop() else {
            continue;
        };
        cues.write(By(who, Cue::Drop));
        let taker = other_than(&crew, who).filter(|other| {
            other.can_hand_over(false, pos.tile) && !run.crew[other.who].is_bag_full()
        });
        match taker {
            Some(other) => {
                run.crew[other.who].bag.push(loot);
                let line = format!("{} gives you {}.", NAMES[who], loot.name());
                say.write(Say::to(other.who, line));
                let line = format!("You give {} {}.", other.name(), loot.name());
                say.write(Say::to(who, line));
            }
            None => {
                let behind = pos.tile - player.facing * 0.5;
                drop_loot(&mut commands, &art, loot, beside_the_train(behind));
            }
        }
    }
}

pub fn burn_flares(
    mut commands: Commands,
    time: Res<Time>,
    mut flares: Query<(Entity, &mut BurningFlare)>,
) {
    for (entity, mut flare) in &mut flares {
        flare.left -= time.delta_secs().min(0.05);
        if flare.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Goes down from the cold. What was in the bag lies around for the other one to pick up.
pub fn fall(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    entity: Entity,
    player: &mut Player,
    pos: &Pos,
) {
    let person = &mut run.crew[player.who];
    person.warmth = 0.0;
    person.tally.fell += 1;
    if !player.aboard {
        for (index, loot) in std::mem::take(&mut person.bag).into_iter().enumerate() {
            let away = Vec2::from_angle(index as f32 * 2.4) * 0.6;
            drop_loot(commands, art, loot, beside_the_train(pos.tile + away));
        }
    }
    player.stance = Stance::Down { left: DOWN_SECONDS };
    player.rope = None;
    player.resting = false;
    if let Some(placing) = player.placing.take() {
        put_back(run, placing);
    }
    commands.entity(entity).insert(Action::HelpUp);
}

pub fn stand_up(commands: &mut Commands, entity: Entity, player: &mut Player) {
    player.stance = Stance::Up;
    commands.entity(entity).remove::<Action>();
}

pub fn help_up(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<Run>,
    menu: Res<Menus>,
    mut say: MessageWriter<Say>,
    mut players: Query<(Entity, &mut Player, &Controls, &mut Target)>,
) {
    let mut helped = Vec::new();
    for (_, player, controls, mut target) in &mut players {
        if target.action != Some(Action::HelpUp) || !player.is_up() || menu.holds(player.who) {
            continue;
        }
        if !controls.grab.held || player.held {
            target.held = 0.0;
            continue;
        }
        target.held_by = Some(Button::Use);
        target.held += time.delta_secs() / HELP_SECONDS;
        if target.held >= 1.0 {
            target.held = 0.0;
            helped.extend(target.entity.map(|entity| (entity, player.who)));
        }
    }
    for (fallen, by) in helped {
        let Ok((entity, mut player, ..)) = players.get_mut(fallen) else {
            continue;
        };
        stand_up(&mut commands, entity, &mut player);
        run.warm(player.who, HELPED_WARMTH);
        let helper = &mut run.crew[by];
        // Helping never brings the helper down as well.
        helper.warmth = (helper.warmth - HELP_COST).max(helper.warmth.min(5.0));
        helper.tally.helped += 1;
        say.write(Say::to(
            player.who,
            format!("{} pulls you up. You share the warmth.", NAMES[by]),
        ));
    }
}

pub fn direction_index(facing: Vec2) -> u8 {
    let eighth = facing.to_angle() / std::f32::consts::FRAC_PI_4;
    (eighth.round() as i32).rem_euclid(8) as u8
}

pub fn pose_players(
    art: Res<Art>,
    run: Res<Run>,
    mut players: Query<(
        &Player,
        &mut Pos,
        &mut Layer,
        &mut Sprite,
        &mut bevy::sprite::Anchor,
        &mut Visibility,
    )>,
) {
    for (player, mut pos, mut layer, mut sprite, mut anchor, mut visibility) in &mut players {
        // Nobody sees them again before the next tunnel.
        let is_gone = player.aboard && player.stance == Stance::Lost;
        visibility.set_if_neq(match is_gone {
            true => Visibility::Hidden,
            false => Visibility::Inherited,
        });
        pos.height = if player.aboard {
            FLOOR
        } else {
            // Down the step beside the door.
            (FLOOR - (pos.tile.x - TRAIN_WIDTH - 0.4) * 16.0).clamp(0.0, FLOOR)
        };
        layer.set_if_neq(if player.aboard {
            Layer::Train
        } else {
            Layer::NearSide
        });
        let frame = match player.swing {
            left if left > SWING_VISIBLE_UNTIL => 4,
            _ if player.stride > 0.0 => (player.stride as u32 % 4) as u8,
            _ => 0,
        };
        let person = &run.crew[player.who];
        let skin = run.skins[player.who];
        let band = run.band(player.who);
        let direction = direction_index(player.facing);
        let look = if player.is_up() {
            Look::Survivor {
                skin,
                band,
                direction,
                frame,
                load: person.bag.len().div_ceil(2).min(2) as u8,
                bar: run.has_bar,
            }
        } else {
            Look::Fallen {
                skin,
                band,
                direction,
            }
        };
        let color = if player.dazed > 0.0 {
            Color::srgb(1.6, 0.8, 0.8)
        } else {
            match Stage::of(person.warmth) {
                Stage::Warm | Stage::Chilled => Color::WHITE,
                Stage::Freezing => Color::srgb(0.86, 0.95, 1.12),
                Stage::Numb => Color::srgb(0.76, 0.9, 1.14),
            }
        };
        art.repaint(look, color, &mut sprite, &mut anchor);
    }
}
