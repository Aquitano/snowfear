//! A tool from each district travels with the train. The crew shares the
//! collection but chooses, deploys and recharges individually.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    controls::{Button, Controls},
    effects::{Say, flash, ring, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos, screen_to_tile_direction},
    menu::Menu,
    mouse::Aim,
    natives::Harm,
    player::Player,
    run::{Run, SEATS},
    sound::{By, Cue, by},
    stops::{AtStop, Land, districts},
    strangers::Stranger,
    view::Glow,
};

const STOVE_RADIUS: f32 = 3.25;
const ICE_RADIUS: f32 = 2.8;
const WINCH_SPEED: f32 = 14.;

#[derive(Default, Debug)]
pub struct Kit {
    collection: Vec<Land>,
    choice: [Option<Land>; SEATS],
}

impl Kit {
    pub fn lands(&self) -> impl Iterator<Item = Land> + '_ {
        self.collection.iter().copied()
    }

    pub fn unlock(&mut self, land: Land, who: usize) -> bool {
        if self.collection.contains(&land) {
            return false;
        }
        self.collection.push(land);
        self.choice[who] = Some(land);
        true
    }

    pub fn chosen(&self, who: usize) -> Option<Land> {
        self.choice[who].or_else(|| self.collection.first().copied())
    }

    pub fn has_choice(&self) -> bool {
        self.collection.len() > 1
    }

    fn cycle(&mut self, who: usize) -> Option<Land> {
        let current = self.chosen(who)?;
        let index = self.collection.iter().position(|&x| x == current)?;
        self.choice[who] = Some(self.collection[(index + 1) % self.collection.len()]);
        self.choice[who]
    }
}

/// The lifetime of everything placed on the ground ends at departure.
#[derive(Default, Debug)]
pub struct Field {
    spent: [bool; SEATS],
    active: [Option<Cast>; SEATS],
}

#[derive(Clone, Copy, Debug)]
struct Cast {
    tool: Land,
    at: Vec2,
    left: f32,
}

impl Field {
    /// A wall charger can replenish a spent tool. A live beacon, fire or
    /// cable must finish first so it never leaves a second copy in play.
    pub(super) fn recharge(&mut self, who: usize) -> bool {
        if self.ready(who) || self.active(who).is_some() {
            return false;
        }
        self.spent[who] = false;
        true
    }

    pub fn ready(&self, who: usize) -> bool {
        !self.spent[who]
    }

    pub fn active(&self, who: usize) -> Option<Land> {
        self.active[who].map(|cast| cast.tool)
    }

    pub fn remaining(&self, who: usize) -> Option<f32> {
        self.active[who]
            .filter(|c| c.tool != Land::Institute)
            .map(|c| c.left)
    }

    pub fn remove(&mut self, who: usize) {
        self.active[who] = None;
    }
}

pub fn name(tool: Land) -> &'static str {
    match tool {
        Land::Works => "Steam ram",
        Land::Woods => "Sap stove",
        Land::Waste => "Grapnel",
        Land::City => "Surge cell",
        Land::Ice => "Frost trap",
        Land::Institute => "Beacon",
    }
}

pub fn guide(tool: Land) -> &'static str {
    match tool {
        Land::Works => "Blast enemies back in a cone.",
        Land::Woods => "Warm nearby crew for 7s.",
        Land::Waste => "Reel yourself toward the pointer.",
        Land::City => "Dash again. Faster recharge for 6s.",
        Land::Ice => "Aim to lay a slowing frost trap.",
        Land::Institute => "Plant a beacon. Press C to return.",
    }
}

/// Test the same swept body as walking, in short steps along the cast. This
/// also clips the cable to the near side of a closed door or a slim post.
fn endpoint(ground: &Ground, from: Vec2, step: Vec2) -> Vec2 {
    let count = (step.length() * 8.).ceil().max(1.);
    let each = step / count;
    let mut at = from;
    for _ in 0..count as usize {
        let next = ground.slide(at, each, false);
        if next.distance_squared(at + each) > 0.000001 {
            break;
        }
        at = next;
    }
    at
}

fn recall(ground: &Ground, from: Vec2, beacon: Vec2) -> bool {
    Ground::body_cells(beacon)
        .into_iter()
        .all(|cell| ground.is_open(cell, false))
        && ground.waypoint(from, beacon, false, None).is_some()
}

pub fn use_tool(
    controls: Res<Controls>,
    menu: Res<Menu>,
    aim: Res<Aim>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    art: Res<Art>,
    mut commands: Commands,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Pos)>,
    mut enemies: Query<(&mut Stranger, &Pos), Without<Player>>,
) {
    if !controls.next_tool && !controls.use_tool {
        return;
    }
    let (mut player, mut pos) = player.into_inner();
    let who = player.who;
    if menu.is_open() || run.me.fallen.is_some() || !run.is_docked() || run.ending.is_some() {
        return;
    }
    if controls.next_tool
        && run.kit.has_choice()
        && run.expedition.field.ready(who)
        && let Some(tool) = run.kit.cycle(who)
    {
        say.write(Say::new(format!("{}   {}", name(tool), guide(tool))));
    }
    let Some(tool) = run.kit.chosen(who) else {
        return;
    };
    if !controls.use_tool
        || player.busy
        || player.dazed > 0.
        || player.is_resting
        || player.tram.is_some()
        || player.leap.is_some()
        || player.is_dashing()
        || player.placing.is_some()
        || controls.of(Button::Use).held
    {
        return;
    }
    let mut refuse = |why: &'static str| {
        cues.write(by(Cue::MenuRefuse));
        say.write(Say::new(why));
    };
    if player.aboard {
        refuse("Step off the train to use a field tool.");
        return;
    }
    if run.carries_the_core() {
        refuse("The core takes both hands.");
        return;
    }
    let here = pos.tile;
    if let Some(beacon) = run.expedition.field.active[who].filter(|c| c.tool == Land::Institute) {
        if !recall(&ground, here, beacon.at) {
            refuse("The route back to the beacon is sealed.");
            return;
        }
        player.shove = Vec2::ZERO;
        player.queued_dash = None;
        player.spared = player.spared.max(0.5);
        player.busy = true;
        pos.tile = beacon.at;
        run.expedition.field.active[who] = None;
        for at in [here, beacon.at] {
            super::signal(&mut commands, &art, at, Land::Institute);
        }
        cues.write(by(Cue::LampsCatch));
        return;
    }
    if !run.expedition.field.ready(who) {
        refuse("Field tools recharge at the next stop.");
        return;
    }
    let pointer = aim.at.map(|at| at - here);
    let direction = pointer
        .and_then(Vec2::try_normalize)
        .or_else(|| screen_to_tile_direction(controls.walk).try_normalize())
        .unwrap_or(player.facing);
    let colour = districts::colour(tool);
    let tint = super::tint(tool);
    let mut at = here;
    let (cue, seconds) = match tool {
        Land::Works => {
            for (mut other, place) in &mut enemies {
                let v = place.tile - here;
                let along = v.dot(direction);
                if other.aboard
                    || !other.can_be_hurt()
                    || !(0.0..=6.0).contains(&along)
                    || v.perp_dot(direction).abs() > 0.65 + 0.38 * along
                    || !ground.is_clear(here, place.tile)
                {
                    continue;
                }
                let heavy = other.is_facility_guardian() || other.is_boss();
                let damage = other.takes(Harm::Fire, 38. - 2. * along);
                let force = if heavy { Vec2::ZERO } else { direction * 34. };
                other.hurt(damage, force, !heavy, Some(who));
                spray(&mut commands, &art, *place, Layer::NearSide, tint, 9);
            }
            for n in 1..=8 {
                let point = here + direction * (n as f32 * 0.75);
                if !ground.is_clear(here, point) {
                    break;
                }
                let jet = Pos::at(point, 11.);
                spray(&mut commands, &art, jet, Layer::NearSide, tint, 4);
                if n % 2 == 0 {
                    flash(&mut commands, jet, colour, 60., 1.15, 0.28);
                }
            }
            (Cue::BoilerVents, 0.)
        }
        Land::Woods => (Cue::ValveOpens, 7.),
        Land::Waste => {
            at = endpoint(&ground, here, direction * 7.);
            if at.distance_squared(here) < 1. {
                refuse("Point the grapnel along an open lane.");
                return;
            }
            player.shove = Vec2::ZERO;
            player.queued_dash = None;
            (Cue::Winch, at.distance(here) / WINCH_SPEED + 0.1)
        }
        Land::City => {
            player.rests = 0.;
            (Cue::FrameRattles, 6.)
        }
        Land::Ice => {
            at = endpoint(
                &ground,
                here,
                pointer.unwrap_or(direction * 4.).clamp_length_max(5.5),
            );
            (Cue::IceBreaks, 6.)
        }
        Land::Institute => {
            if !recall(&ground, here, here) {
                refuse("Place the beacon on open ground.");
                return;
            }
            (Cue::LampsCatch, 0.)
        }
    };
    player.busy = true;
    player.reach = 0.2;
    run.expedition.field.spent[who] = true;
    if tool != Land::Works {
        run.expedition.field.active[who] = Some(Cast {
            tool,
            at,
            left: seconds,
        });
        deploy(&mut commands, &art, who, tool, at);
    }
    let reach = match tool {
        Land::Woods => STOVE_RADIUS,
        Land::Ice => ICE_RADIUS,
        _ => 1.,
    };
    flash(&mut commands, Pos::at(at, 12.), colour, 105., 1.5, 0.4);
    ring(
        &mut commands,
        &art,
        Pos::at(at, 1.),
        Layer::NearSide,
        tint,
        reach,
    );
    cues.write(by(cue));
}

/// The cable only moves its owner. Re-check each step, since a door could
/// have closed in the interval between casting and reaching it.
pub fn tow(
    field: &mut Field,
    player: &mut Player,
    pos: &mut Pos,
    ground: &Ground,
    dt: f32,
) -> bool {
    let who = player.who;
    let Some(cast) = field.active[who].filter(|c| c.tool == Land::Waste) else {
        return false;
    };
    if player.aboard || player.dazed > 0. {
        field.active[who] = None;
        return false;
    }
    let step = (cast.at - pos.tile).clamp_length_max(WINCH_SPEED * dt);
    let next = ground.slide(pos.tile, step, false);
    let stopped = next.distance_squared(pos.tile + step) > 0.000001;
    player.feet = step.normalize_or_zero();
    player.stride += next.distance(pos.tile);
    player.shove = Vec2::ZERO;
    pos.tile = next;
    if stopped || next.distance_squared(cast.at) < 0.0001 {
        field.active[who] = None;
    }
    true
}

pub fn live(
    time: Res<Time>,
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    mut players: Query<(&mut Player, &Pos), Without<Stranger>>,
    mut enemies: Query<(&mut Stranger, &Pos), Without<Player>>,
) {
    if !run.is_docked() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    for who in run.taken() {
        let Some(mut cast) = run.expedition.field.active[who] else {
            continue;
        };
        match cast.tool {
            Land::Woods => {
                for seat in run.taken() {
                    let Some((person, at)) = players.iter().find(|(p, _)| p.who == seat) else {
                        continue;
                    };
                    if !person.aboard
                        && at.tile.distance_squared(cast.at) <= STOVE_RADIUS.powi(2)
                        && ground.is_clear(cast.at, at.tile)
                    {
                        run.on_turn_of(seat, |run| run.warm(4. * dt));
                    }
                }
            }
            Land::City => {
                if let Some((mut person, _)) = players.iter_mut().find(|(p, _)| p.who == who) {
                    person.rests = (person.rests - 2. * dt).max(0.);
                }
            }
            Land::Ice => {
                for (mut foe, at) in &mut enemies {
                    if !foe.aboard
                        && foe.can_be_hurt()
                        && at.tile.distance_squared(cast.at) <= ICE_RADIUS.powi(2)
                        && ground.is_clear(cast.at, at.tile)
                    {
                        foe.chill();
                    }
                }
            }
            Land::Institute => continue,
            Land::Works | Land::Waste => {}
        }
        cast.left -= dt;
        run.expedition.field.active[who] = (cast.left > 0.).then_some(cast);
    }
}

#[derive(Component)]
pub struct Deployed {
    owner: usize,
    step: Option<f32>,
}

fn deploy(commands: &mut Commands, art: &Art, owner: usize, tool: Land, at: Vec2) {
    commands.spawn((
        AtStop,
        Deployed { owner, step: None },
        Pos::at(at, 0.),
        Layer::NearSide,
        Nudge(0.15),
        art.sprite(Look::FieldTool(tool)),
        Glow::new(districts::colour(tool), 90., 1.).halo(16., 0.65, 10.),
    ));
    let count = match tool {
        Land::Waste => 25,
        Land::Woods | Land::Ice => 24,
        Land::City => 5,
        _ => 0,
    };
    for n in 0..count {
        let colour = if n % 4 == 0 {
            Color::WHITE
        } else {
            super::tint(tool)
        };
        commands.spawn((
            AtStop,
            Deployed {
                owner,
                step: Some(n as f32 / count as f32),
            },
            crate::effects::speck(art, colour, if n % 4 == 0 { 2.5 } else { 1.5 }),
            Pos::at(at, 1.),
            Layer::NearSide,
            Nudge(0.2),
        ));
    }
}

pub fn show(
    mut commands: Commands,
    run: Res<Run>,
    time: Res<Time>,
    players: Query<(&Player, &Pos)>,
    mut deployed: Query<(Entity, &Deployed, &mut Pos, Option<&mut Glow>), Without<Player>>,
) {
    let t = time.elapsed_secs();
    for (entity, placed, mut pos, light) in &mut deployed {
        let Some(cast) = run.expedition.field.active[placed.owner] else {
            commands.entity(entity).despawn();
            continue;
        };
        let here = || {
            players
                .iter()
                .find(|(p, _)| p.who == placed.owner)
                .map_or(cast.at, |(_, at)| at.tile)
        };
        if let Some(share) = placed.step {
            let path = Vec2::from_angle(share * std::f32::consts::TAU + t * 0.25);
            *pos = match cast.tool {
                Land::Waste => Pos::at(here().lerp(cast.at, share), 13. - 6. * share),
                Land::Woods => Pos::at(cast.at + path * STOVE_RADIUS, 1.),
                Land::Ice => Pos::at(cast.at + path * ICE_RADIUS, 1.),
                Land::City => Pos::at(here() + path * 0.7, 6. + ((t * 2. + share).fract() * 18.)),
                _ => continue,
            };
        } else {
            if cast.tool == Land::City {
                *pos = Pos::at(here(), 34. + 2. * (5. * t).sin());
            }
            if let Some(mut light) = light {
                light.power = 1. + 0.17 * (4. * t).sin();
            }
        }
    }
}
