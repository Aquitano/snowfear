//! The fire: how long it lasts, how hard it burns, and what happens when that is too much. It gives
//! warmth, light and speed, so everything that needs one of them asks here. Each car behind the first
//! one takes its share, or it freezes.

use crate::dice::Dice;
use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Cloud, Effects, Particle, Say, flash, ring, spray},
    ground::Ground,
    haunt::Haunt,
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos},
    journey::{arrives_in, ride_lasts},
    learn::{Perk, Recipe},
    menu::Menu,
    player::{Player, hurt},
    run::{Fork, Journey, LEG_SECONDS, Loot, Run, Toll},
    sound::{By, Cue, CueAt, by},
    stops::Stop,
    train::{CARS, Compartment, Cost, Kind, car_at},
};

/// How far the regulator is open.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Notch {
    Low,
    #[default]
    Normal,
    Full,
}

impl Notch {
    pub const ALL: [Notch; 3] = [Notch::Low, Notch::Normal, Notch::Full];

    /// One turn of the wheel further.
    pub fn next(self) -> Self {
        match self {
            Notch::Low => Notch::Normal,
            Notch::Normal => Notch::Full,
            Notch::Full => Notch::Low,
        }
    }

    /// What it burns, 1 is a second for each second.
    fn burns(self) -> f32 {
        match self {
            Notch::Low => 0.5,
            Notch::Normal => 1.0,
            Notch::Full => 2.3,
        }
    }

    pub fn pace(self) -> f32 {
        match self {
            Notch::Low => 0.55,
            Notch::Normal => 1.0,
            Notch::Full => 1.9,
        }
    }

    /// How hot the fire looks and sounds, 0 to 1.
    fn glows(self) -> f32 {
        match self {
            Notch::Low => 0.3,
            Notch::Normal => 0.6,
            Notch::Full => 1.0,
        }
    }
}

/// How a car stands with the cold. The switches on the board show it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Heat {
    /// Under the ice, and nobody has won it yet.
    Sealed,
    /// Won, but no heat gets there.
    Frozen,
    Thawing,
    Warm,
}

impl Heat {
    pub const ALL: [Heat; 4] = [Heat::Sealed, Heat::Frozen, Heat::Thawing, Heat::Warm];
}

#[derive(Clone, Debug)]
pub struct Fire {
    /// Seconds it would burn at the normal notch.
    pub fuel: f32,
    pub notch: Notch,
    /// 1 is where the boiler bursts.
    pub pressure: f32,
    /// Seconds the boiler has been under steam. Goes back down once the fire is out.
    pub awake: f32,
}

/// Seconds after the first coal until each of these wakes.
const LAMPS_AFTER: f32 = 1.0;
const WARMTH_AFTER: f32 = 2.2;
const WHEELS_AFTER: f32 = 3.4;
/// It stays under steam for a moment longer than it burns.
const FULLY_AWAKE: f32 = 5.0;
/// Less than a ride takes, so somebody has to see to it under way.
const HOLDS: f32 = 50.0;
const BETTER_HOLDS: f32 = 110.0;
const COAL_GIVES: f32 = 15.0;
const WOOD_GIVES: f32 = 5.0;
/// The train stands and only has to stay warm.
const AT_A_STOP: f32 = 0.3;
/// An open window makes it burn this many times as fast.
const DRAUGHT_BURNS: f32 = 2.0;
/// With this much fuel the stove is as hot as the regulator lets it get.
const HOT_WITH: f32 = 25.0;
/// What each car behind the first one adds with its lamps, and with the better boiler.
const CAR_BURNS: f32 = 0.2;
const CAR_BURNS_BETTER: f32 = 0.1;
/// Seconds in which a car is free of ice, and in which it is full of it again.
const THAWS_IN: f32 = 20.0;
const FREEZES_IN: f32 = 40.0;
/// Seconds one holds the switch of a car to turn it off. It sits right beside the stove, and a car that
/// goes cold by accident is a car that gets lost.
const TURNS_OFF_IN: f32 = 0.8;
const BUILDS_UP_IN: f32 = 26.0;
const CALMS_IN: f32 = 11.0;
pub const TOO_HOT: f32 = 0.55;
pub const ABOUT_TO_BURST: f32 = 0.8;
const VENT_COSTS: f32 = 5.0;
/// Pieces of coal that the lever takes, and the share of their heat that is not blown out of the chimney.
const LEVER_TAKES: u32 = 5;
const LEVER_KEEPS: f32 = 0.5;
/// Where the points lead if nobody sets them. Little to find, and little shelter.
const NOT_CHOSEN: [Stop; 3] = [Stop::Post, Stop::Timber, Stop::Halt];

impl Fire {
    /// Cold since last night.
    pub fn dead() -> Self {
        Self {
            fuel: 0.0,
            notch: Notch::Normal,
            pressure: 0.0,
            awake: 0.0,
        }
    }

    pub fn burning(seconds: f32) -> Self {
        Self {
            fuel: seconds,
            awake: FULLY_AWAKE,
            ..Self::dead()
        }
    }

    pub fn is_burning(&self) -> bool {
        self.fuel > 0.0
    }

    pub fn lights_lamps(&self) -> bool {
        self.awake > LAMPS_AFTER
    }

    pub fn turns_wheels(&self) -> bool {
        self.awake > WHEELS_AFTER && self.is_burning()
    }

    /// What comes off it. 1 is a good fire at the normal notch, 0 is a dead stove.
    pub fn heat(&self) -> f32 {
        self.notch.glows() / Notch::Normal.glows() * (self.fuel / HOT_WITH).min(1.0)
    }

    /// How hot it looks and sounds, 0 to 1.
    pub fn glow(&self) -> f32 {
        if !self.is_burning() {
            return 0.0;
        }
        let dying = (self.fuel / 9.0).clamp(0.35, 1.0);
        (self.notch.glows() * dying + self.pressure * 0.2).min(1.0)
    }
}

/// What a moment by the fire came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FireNews {
    GoesOut,
    LampsCatch,
    GetsWarm,
    PullsAway,
    TooHot,
    AboutToBurst,
    Bursts,
}

impl Run {
    pub fn is_burning(&self) -> bool {
        self.fire.is_burning()
    }

    pub fn most_fuel(&self) -> f32 {
        if self.has_made(Recipe::Stove) {
            BETTER_HOLDS
        } else {
            HOLDS
        }
    }

    /// Seconds of fuel that go in a second, standing at a stop or under way.
    fn burn_rate(&self, stands: bool) -> f32 {
        let heated = (1..self.cars_open)
            .filter(|car| self.heating[*car] && !self.is_warmed_by_the_core(*car));
        self.burn_rate_with(heated.count(), stands)
    }

    /// The same with so many cars switched on behind the first one.
    fn burn_rate_with(&self, heated: usize, stands: bool) -> f32 {
        let each = if self.has_made(Recipe::Stove) {
            CAR_BURNS_BETTER
        } else {
            CAR_BURNS
        };
        let cars = heated as f32 * each;
        let eaten = match self.haunt() {
            Some(Haunt::Fire { .. }) => 2.0,
            _ => 1.0,
        };
        let stands = if stands { AT_A_STOP } else { 1.0 };
        let wind = if self.is_draughty { DRAUGHT_BURNS } else { 1.0 };
        self.fire.notch.burns() * (1.0 + cars) * eaten * wind * stands
    }

    /// At a stop, and while the other train is alongside, so that the fire outlasts the meeting.
    fn only_stays_warm(&self) -> bool {
        self.is_docked() || self.rival.is_beside()
    }

    /// Until the fire goes out, if nobody touches anything.
    pub fn fire_lasts(&self) -> f32 {
        self.fire.fuel / self.burn_rate(self.only_stays_warm())
    }

    /// The same for a ride that begins now, and how many pieces of coal it takes on top of that.
    pub fn fire_for_a_ride(&self) -> (f32, u32) {
        let rate = self.burn_rate(false);
        let lasts = self.fire.fuel / rate;
        let lacks = (self.ride_lasts() - lasts).max(0.0);
        (lasts, (lacks * rate / self.fuel_in_a_coal()).ceil() as u32)
    }

    /// The fuel it takes from here to the next stop, or for a whole ride as long as the train stands
    /// at one.
    pub fn fuel_to_the_next_stop(&self) -> f32 {
        let whole = self.ride_lasts();
        let seconds = match self.journey {
            Journey::Leg { left, .. } => arrives_in(self).unwrap_or(whole * left / LEG_SECONDS),
            _ => whole,
        };
        seconds * self.burn_rate(false)
    }

    /// Pieces of coal that one car eats on a whole ride.
    pub fn coal_for_a_car(&self) -> f32 {
        let more = self.burn_rate_with(1, false) - self.burn_rate_with(0, false);
        more * self.ride_lasts() / self.fuel_in_a_coal()
    }

    /// What one piece of coal gives.
    pub fn fuel_in_a_coal(&self) -> f32 {
        self.fuel_from(Loot::Coal)
    }

    /// How fast the train wants to run, 1 is the normal notch.
    pub fn pace(&self) -> f32 {
        if self.fire.turns_wheels() {
            self.pace_under_steam()
        } else {
            0.0
        }
    }

    /// The same once the wheels turn. Better ones only show at full steam.
    fn pace_under_steam(&self) -> f32 {
        let notch = self.fire.notch;
        let faster = if notch == Notch::Full {
            self.faster()
        } else {
            0.0
        };
        notch.pace() + faster
    }

    /// Seconds that a whole ride takes with the fire like this.
    fn ride_lasts(&self) -> f32 {
        ride_lasts(self.pace_under_steam())
    }

    pub fn can_stoke(&self) -> bool {
        self.has_room_for_more(0.0)
    }

    /// Whether there is still room once all the fuel in the air has landed.
    pub fn has_room_for_more(&self, coming: f32) -> bool {
        self.fire.fuel + coming < self.most_fuel() - COAL_GIVES * 0.5
    }

    /// What a piece will give if the player on turn throws it in.
    pub fn fuel_from(&self, loot: Loot) -> f32 {
        let stoker = 1.0 + 0.4 * self.count(Perk::Stoker) as f32;
        stoker
            * match loot {
                Loot::Coal => COAL_GIVES,
                Loot::Wood => WOOD_GIVES,
                _ => 0.0,
            }
    }

    pub fn stoke(&mut self, loot: Loot, fuel: f32) {
        self.fire.fuel = (self.fire.fuel + fuel).min(self.most_fuel());
        self.tally.coal_burnt += u32::from(loot == Loot::Coal);
        if loot == Loot::Coal {
            self.sift_clinker();
        }
    }

    fn is_switched_on(&self, car: usize) -> bool {
        car < self.cars_open && self.heating[car]
    }

    /// Whether heat comes out of the pipes of a car. It can still be full of ice.
    pub fn is_fed(&self, car: usize) -> bool {
        let is_steamed = self.is_burning() && self.fire.awake > WARMTH_AFTER;
        self.is_warmed_by_the_core(car) || is_steamed && self.is_switched_on(car)
    }

    /// Whether a car is warm, so that people and stations can work in it.
    pub fn is_heated(&self, car: usize) -> bool {
        self.is_fed(car) && self.ice[car] == 0.0
    }

    pub fn is_lit(&self, car: usize) -> bool {
        self.fire.lights_lamps() && self.is_switched_on(car)
    }

    pub fn heat(&self, car: usize) -> Heat {
        match self.is_fed(car) {
            _ if car >= self.cars_open => Heat::Sealed,
            false => Heat::Frozen,
            true if self.ice[car] > 0.0 => Heat::Thawing,
            true => Heat::Warm,
        }
    }

    /// Why a station in a car stands still. Nothing if it does not.
    pub fn why_it_stands_still(&self, car: usize) -> Option<String> {
        let name = Compartment::of(car).room().title;
        match self.heat(car) {
            Heat::Warm => None,
            // Hands can work beside a stove that has gone out.
            Heat::Frozen if car == 0 => None,
            Heat::Sealed => Some("Under the ice. Its radiator comes first.".into()),
            Heat::Frozen if !self.is_burning() => Some("No heat. The fire is out.".into()),
            Heat::Frozen => Some(format!(
                "Frozen. The {name} is switched off beside the stove."
            )),
            Heat::Thawing => Some(format!(
                "Not yet. It thaws for {:.0} more seconds.",
                (self.ice[car] * THAWS_IN).ceil()
            )),
        }
    }

    fn thaw_and_freeze(&mut self, dt: f32) {
        for car in 1..CARS {
            let change = if self.is_fed(car) {
                -dt / THAWS_IN
            } else {
                dt / FREEZES_IN
            };
            self.ice[car] = (self.ice[car] + change).clamp(0.0, 1.0);
        }
    }

    /// Lets the fire burn for a moment and tells everything that came of it.
    pub fn burn(&mut self, dt: f32) -> Vec<FireNews> {
        let mut news = Vec::new();
        self.thaw_and_freeze(dt);
        let was_burning = self.is_burning();
        self.fire.fuel = (self.fire.fuel - self.burn_rate(self.only_stays_warm()) * dt).max(0.0);
        if was_burning && !self.is_burning() {
            news.push(FireNews::GoesOut);
        }
        let before = self.fire.awake;
        self.fire.awake = if self.is_burning() {
            (before + dt).min(FULLY_AWAKE)
        } else {
            (before - dt).max(0.0)
        };
        let wakes = |at: f32| before <= at && self.fire.awake > at;
        for (at, what) in [
            (LAMPS_AFTER, FireNews::LampsCatch),
            (WARMTH_AFTER, FireNews::GetsWarm),
            (WHEELS_AFTER, FireNews::PullsAway),
        ] {
            if wakes(at) {
                news.push(what);
            }
        }
        let before = self.fire.pressure;
        let builds_up = self.fire.notch == Notch::Full && self.is_burning();
        self.fire.pressure = if builds_up {
            before + dt / BUILDS_UP_IN
        } else {
            (before - dt / CALMS_IN).max(0.0)
        };
        let passes = |at: f32| before < at && self.fire.pressure >= at;
        if passes(TOO_HOT) {
            news.push(FireNews::TooHot);
        }
        if passes(ABOUT_TO_BURST) {
            news.push(FireNews::AboutToBurst);
        }
        if self.fire.pressure >= 1.0 {
            self.fire.pressure = 0.0;
            self.fire.notch = Notch::Low;
            self.fire.fuel *= 0.5;
            news.push(FireNews::Bursts);
        }
        news
    }

    pub fn vent(&mut self) {
        self.fire.pressure = 0.0;
        // Leave the last second alone, even if only part of it is left.
        if self.fire.fuel > 1.0 {
            self.fire.fuel = (self.fire.fuel - VENT_COSTS).max(1.0);
        }
    }

    /// All there is, if that is less.
    pub fn lever_price(&self) -> u32 {
        self.holds(Loot::Coal).min(LEVER_TAKES)
    }

    pub fn can_drive_off(&self) -> bool {
        let can_burn = self.is_burning() || self.lever_price() > 0;
        let is_held = self.waits_for_cart() || self.is_shut_in();
        self.is_docked() && can_burn && !is_held
    }

    /// Throws the coal in at once and leaves, with a low fire and to wherever the points lead.
    pub fn pull_the_lever(&mut self) -> Stop {
        for _ in 0..self.lever_price() {
            self.use_up(Loot::Coal);
            self.fire.fuel += LEVER_KEEPS * self.fuel_in_a_coal();
            self.tally.coal_burnt += 1;
        }
        self.fire.fuel = self.fire.fuel.min(self.most_fuel());
        self.fire.notch = Notch::Low;
        self.fire.awake = FULLY_AWAKE;
        let here = self.journey;
        let elsewhere = NOT_CHOSEN
            .into_iter()
            .filter(|stop| here != Journey::Docked(*stop));
        let to = self.rng.draw(elsewhere.collect::<Vec<_>>());
        let to = to.unwrap_or(NOT_CHOSEN[0]);
        self.depart(to);
        self.forks = vec![Fork {
            stop: to,
            has_a_queue: false,
            pencil: false,
        }];
        to
    }

    pub fn stove(&self) -> Pos {
        self.belongings
            .iter()
            .find(|thing| thing.kind == Kind::Stove)
            .map_or(Pos::new(1.0, 0.5, FLOOR), |thing| {
                thing.place.pos(thing.kind)
            })
    }

    /// The machine next to the stove that a burst takes apart.
    fn closest_to_the_stove(&self) -> Option<u32> {
        let stove = self.stove().tile;
        self.belongings
            .iter()
            .filter(|thing| thing.is_built() && thing.kind.make().cost != Cost::default())
            .map(|thing| (thing.id, thing.tile().distance(stove)))
            .filter(|(_, away)| *away < 4.5)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}

/// White steam that rolls out of a place.
pub fn steam(
    commands: &mut Commands,
    art: &Art,
    from: Pos,
    layer: Layer,
    way: Vec2,
    count: usize,
    size: f32,
    seconds: f32,
) {
    for index in 0..count {
        let spin = index as f32 * 2.4;
        let push = 0.4 + (index % 5) as f32 * 0.5;
        let (mut sprite, anchor) = art.sprite(Look::Puff((index % 3) as u8));
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
        let lasts = seconds * (0.7 + (index % 4) as f32 * 0.12);
        commands.spawn((
            crate::InRun,
            Particle {
                drift: way * push + Vec2::from_angle(spin) * push * 0.5,
                rise: 14.0 + (index % 4) as f32 * 9.0,
                gravity: 0.0,
                left: lasts,
            },
            Cloud {
                seconds: lasts,
                from: Vec2::new(8.0, 6.0) * size,
                to: Vec2::new(40.0, 30.0) * size,
                alpha: 0.6,
            },
            Pos::at(from.tile + Vec2::from_angle(spin) * 0.15, from.height + 4.0),
            layer,
            Nudge(6.0),
            sprite,
            anchor,
        ));
    }
}

pub fn burn(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut cues_there: MessageWriter<CueAt>,
    mut players: Query<(&mut Player, &Pos)>,
    mut next_puff: Local<f32>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    let stove = run.stove();
    let boiler = Pos {
        height: FLOOR + 24.0,
        ..stove
    };
    for news in run.burn(dt) {
        match news {
            FireNews::GoesOut => {
                cues.write(by(Cue::FireOut));
                banner.warn(
                    "The fire is out",
                    match run.journey {
                        Journey::Leg { .. } if arrives_in(&run).is_none() => {
                            "The train stops. It gets cold and dark."
                        }
                        Journey::Leg { .. } => "The train barely reaches the stop.",
                        _ => "It gets cold and dark in here.",
                    },
                );
            }
            FireNews::LampsCatch => {
                cues.write(by(Cue::LampsCatch));
            }
            FireNews::GetsWarm => {
                cues_there.write(Cue::ValveOpens.at(stove.tile));
            }
            FireNews::PullsAway => {
                if matches!(run.journey, Journey::Leg { .. }) {
                    cues.write(by(Cue::Whistle));
                }
            }
            FireNews::TooHot => {
                cues.write(by(Cue::BoilerWarns));
                say.write(Say::new("The boiler gets too hot. Turn it down."));
            }
            FireNews::AboutToBurst => {
                cues.write(by(Cue::BoilerWarns));
                banner.warn(
                    "The boiler will burst",
                    "Open the red valve or turn it down.",
                );
            }
            FireNews::Bursts => {
                cues.write(by(Cue::Boom));
                cues.write(by(Cue::BoilerBursts));
                effects.jolt(14.0);
                effects.freeze(6);
                banner.warn("The boiler has burst", "Half the fire is gone.");
                steam(
                    &mut commands,
                    &art,
                    boiler,
                    Layer::Train,
                    Vec2::Y,
                    34,
                    1.6,
                    2.6,
                );
                let hot = Color::srgb(1.0, 0.6, 0.25);
                spray(&mut commands, &art, stove, Layer::Train, hot, 60);
                ring(&mut commands, &art, stove, Layer::Train, hot, 3.0);
                flash(
                    &mut commands,
                    stove,
                    Vec3::new(1.0, 0.8, 0.6),
                    300.0,
                    3.4,
                    0.3,
                );
                if let Some(id) = run.closest_to_the_stove() {
                    while !run.crack(id) {}
                }
                let turn = run.turn();
                let in_order = players
                    .iter_mut()
                    .sort_by::<&Player>(|a, b| a.who.cmp(&b.who));
                for (mut player, at) in in_order {
                    run.turn_to(player.who);
                    let away = at.tile.distance(stove.tile);
                    let damage = match away {
                        _ if !player.aboard || !ground.is_clear(stove.tile, at.tile) => 0.0,
                        ..2.6 => 38.0,
                        ..5.5 => 18.0,
                        _ if car_at(at.tile.y) == 0 => 8.0,
                        _ => 0.0,
                    };
                    if damage == 0.0 {
                        continue;
                    }
                    let push = (at.tile - stove.tile).normalize_or(Vec2::Y) * 9.0;
                    hurt(
                        &mut commands,
                        &art,
                        &mut run,
                        &mut player,
                        &mut effects,
                        &mut say,
                        &mut cues,
                        *at,
                        (damage, Toll::Boiler),
                        push,
                    );
                }
                run.turn_to(turn);
            }
        }
    }
    // It hisses out of every joint, more and more.
    let pressure = run.fire.pressure;
    *next_puff -= dt;
    if pressure > 0.3 && *next_puff <= 0.0 {
        *next_puff = 0.5 - 0.42 * pressure;
        let count = if pressure > ABOUT_TO_BURST { 3 } else { 1 };
        steam(
            &mut commands,
            &art,
            boiler,
            Layer::Train,
            Vec2::Y,
            count,
            0.5 + 0.5 * pressure,
            1.0,
        );
    }
    if pressure > TOO_HOT && players.iter().any(|(player, _)| player.aboard) {
        effects.jolt(2.4 * (pressure - 0.4));
    }
}

pub fn turn_off(
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
) {
    let (mut player, mut target) = player.into_inner();
    let Some(Action::Switch(car)) = target.action else {
        return;
    };
    if menu.is_open() || car >= run.cars_open || !run.heating[car] {
        // A friend may have been faster.
        target.held = 0.0;
        return;
    }
    let key = controls.of(Button::Use);
    // Only a press that began on it counts, and not the one that has just turned it on.
    let is_at_it = key.held && (key.just || target.held > 0.0);
    if !player.work(&mut target, is_at_it, time.delta_secs(), TURNS_OFF_IN) {
        return;
    }
    run.heating[car] = false;
    cues.write(by(Cue::WheelTurns));
    effects.jolt(1.5);
    let name = Compartment::of(car).room().title;
    say.write(Say::new(format!("{name}: it freezes from now on.")));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, rival::Phase};

    fn riding(notch: Notch) -> Run {
        let mut run = Run::new(1, Legacy::default());
        run.fire = Fire::burning(100.0);
        run.fire.notch = notch;
        run.depart(Stop::Halt);
        run
    }

    #[test]
    fn a_higher_notch_is_faster_and_burns_out_sooner() {
        let [low, normal, full] = Notch::ALL.map(riding);
        assert!(low.pace() < normal.pace() && normal.pace() < full.pace());
        assert!(low.fire_lasts() > normal.fire_lasts() && normal.fire_lasts() > full.fire_lasts());
    }

    #[test]
    fn the_display_tells_the_truth() {
        let mut run = riding(Notch::Normal);
        run.win_car();
        let promised = run.fire_lasts();
        let mut passed = 0.0;
        while run.is_burning() {
            run.burn(0.05);
            passed += 0.05;
        }
        assert!((passed - promised).abs() < 0.2);
        assert_eq!(run.pace(), 0.0, "the train stands");
    }

    #[test]
    fn the_fire_burns_as_at_a_stop_while_the_other_train_is_alongside() {
        let mut run = riding(Notch::Normal);
        let alone = run.fire_lasts();
        run.rival.phase = Some(Phase::Beside(40.0));
        assert!((run.fire_lasts() * AT_A_STOP - alone).abs() < 0.01);
    }

    #[test]
    fn switching_a_car_off_saves_coal_and_leaves_it_cold_and_dark() {
        let mut run = riding(Notch::Normal);
        run.win_car();
        run.ice[1] = 0.0;
        assert_eq!(run.heat(1), Heat::Warm);
        let before = run.fire_lasts();
        run.heating[1] = false;
        assert!(run.fire_lasts() > before * 1.15);
        assert!(run.is_cold_in(1) && !run.is_cold_in(0));
        assert!(!run.is_lit(1) && run.is_lit(0));
    }

    #[test]
    fn a_car_thaws_in_twenty_seconds_and_freezes_in_forty() {
        let mut run = riding(Notch::Low);
        run.win_car();
        run.ice[1] = 1.0;
        let seconds_until = |run: &mut Run, heat: Heat, ice: f32| {
            let mut passed = 0.0_f32;
            while run.heat(1) != heat || run.ice[1] != ice {
                run.fire.fuel = 50.0;
                run.burn(0.05);
                passed += 0.05;
            }
            passed
        };
        let thaws = seconds_until(&mut run, Heat::Warm, 0.0);
        assert!((thaws - 20.0).abs() < 0.2, "{thaws}");
        run.heating[1] = false;
        assert!(run.is_cold_in(1), "its station stands still at once");
        let freezes = seconds_until(&mut run, Heat::Frozen, 1.0);
        assert!((freezes - 40.0).abs() < 0.2, "{freezes}");
    }

    #[test]
    fn full_for_too_long_bursts_unless_somebody_vents() {
        let burst = |vents: bool| {
            let mut run = riding(Notch::Full);
            run.fire.fuel = 1000.0;
            (0..900).any(|step| {
                if vents && step % 300 == 299 {
                    run.vent();
                }
                run.burn(0.05).contains(&FireNews::Bursts)
            })
        };
        assert!(burst(false) && !burst(true));
    }

    #[test]
    fn a_dead_train_wakes_with_the_first_coal() {
        let mut run = Run::new(1, Legacy::default());
        run.depart(Stop::Halt);
        assert!(!run.is_lit(0) && run.is_cold_in(0) && run.pace() == 0.0);
        run.stoke(Loot::Coal, run.fuel_in_a_coal());
        let news: Vec<FireNews> = (0..80).flat_map(|_| run.burn(0.05)).collect();
        assert_eq!(
            news,
            [
                FireNews::LampsCatch,
                FireNews::GetsWarm,
                FireNews::PullsAway
            ]
        );
        assert!(run.is_lit(0) && !run.is_cold_in(0) && run.pace() == 1.0);
    }
}
