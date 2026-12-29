//! Optional excursions at ordinary stops. All decisions about the machinery
//! are made on the fixed clock. Only the lamps and the sparks use picture time.

use bevy::{prelude::*, sprite::Anchor};

pub mod album;
pub mod breakables;
pub mod flocks;
pub mod freight;
pub mod kit;
pub mod lights;
pub mod searchlight;
pub mod shelters;
pub mod traces;
pub mod watch;
pub mod workshop;

use crate::{
    art::{Art, Look},
    controls::{Button, Controls},
    effects::{Banner, Effects, Say, flash, ring, spray},
    ground::{Ground, Side, within_reach},
    interact::{Action, Prompt, Target},
    iso::{Layer, Nudge, Pos},
    loot::lay_down,
    menu::Menu,
    player::{self, Player},
    run::{Journey, Loot, Run, Toll},
    sound::{By, Cue, by},
    stops::{AtStop, Land, Stop, districts},
    strangers::Stranger,
    view::Glow,
};

const CYCLE: f32 = 4.5;
const WARNING: f32 = 1.2;
const HANDCAR_SECONDS: f32 = 1.6;
const CABLE_SECONDS: f32 = 1.;
const LIFT_SECONDS: f32 = 2.4;
const LIFT_HEIGHT: f32 = 84.;

#[derive(Default, Debug)]
pub struct Expedition {
    pub active: bool,
    pub opened: bool,
    pub discovered: bool,
    clock: f32,
    sweep: searchlight::Sweep,
    posts: Vec<watch::Post>,
    pub field: kit::Field,
    pub workshop: workshop::Stock,
    pub freight: freight::Freight,
}

#[derive(Component)]
pub struct Indicator;

#[derive(Component)]
pub struct Brittle;

#[derive(Component)]
pub struct Supply;

#[derive(Component)]
pub struct Carriage {
    rider: usize,
    counterweight: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Device {
    Control,
    Cache,
    Freight,
    Tram { outbound: bool },
}

impl Device {
    pub fn for_symbol(symbol: u8) -> Self {
        match symbol {
            b'!' => Self::Control,
            b'?' => Self::Cache,
            b'}' => Self::Freight,
            b'>' | b'<' => Self::Tram {
                outbound: symbol == b'>',
            },
            _ => unreachable!(),
        }
    }

    pub fn offered(self, run: &Run) -> bool {
        let Journey::Docked(stop) = run.journey else {
            return false;
        };
        match self {
            Self::Control => !run.expedition.active || stop.land() == Land::Institute,
            Self::Cache => !run.expedition.opened,
            Self::Freight => run.expedition.freight.available(run.turn()),
            Self::Tram { .. } => true,
        }
    }

    pub fn prompt(self, run: &Run) -> Prompt {
        let key = Button::Use;
        let Journey::Docked(stop) = run.journey else {
            return Prompt::refused(key, "Wait for the train");
        };
        let label = match self {
            Self::Control if stop.land() == Land::Institute && run.expedition.active => {
                return Prompt::hold(key, "Ride the lift to the platform");
            }
            Self::Control => operation(stop).0,
            Self::Cache if !run.expedition.active => {
                return Prompt::refused(key, format!("{} first", operation(stop).0));
            }
            Self::Cache => "Take the expedition supplies",
            Self::Freight if run.me.bag.is_empty() => {
                return Prompt::refused(key, "One shipment per stop. Bring a load.");
            }
            Self::Freight => {
                let count = run.me.bag.len();
                let unit = if count == 1 { "piece" } else { "pieces" };
                return Prompt::hold(key, format!("Send {count} {unit} to the train"));
            }
            Self::Tram { outbound: true } if run.expedition.active => {
                "Fast handcar to the terminus"
            }
            Self::Tram { outbound: false } if run.expedition.active => {
                "Fast handcar to the platform"
            }
            Self::Tram { outbound: true } => "Ride to the terminus",
            Self::Tram { outbound: false } => "Ride to the platform",
        };
        Prompt::press(key, label)
    }
}

fn district(run: &Run) -> Option<Stop> {
    match run.journey {
        Journey::Docked(stop) if districts::name(stop).is_some() => Some(stop),
        _ => None,
    }
}

/// City cars follow a clear row. Institute cages lift out of the square
/// before crossing above the buildings. Each seat has its own ride.
#[derive(Clone, Copy, Debug)]
pub struct Ride {
    stop: Stop,
    from: Vec2,
    to: Vec2,
    time: f32,
}

impl Ride {
    pub fn is_lift(&self) -> bool {
        self.stop.land() == Land::Institute
    }

    fn board(self, commands: &mut Commands, art: &Art, player: &mut Player) {
        player.shove = Vec2::ZERO;
        player.queued_dash = None;
        player.tram = Some(self);
        player.spared = 0.3;
        let mut attach = |look, counterweight, height| {
            commands.spawn((
                AtStop,
                Carriage {
                    rider: player.who,
                    counterweight,
                },
                Pos::at(self.from, height),
                Layer::NearSide,
                Nudge(-0.2),
                art.sprite(look),
            ));
        };
        if self.is_lift() {
            attach(Look::ServiceLift, false, 0.);
            attach(Look::Counterweight, true, 30.);
        } else {
            attach(Look::Handcar, false, 0.);
        }
    }

    pub fn advance(
        mut self,
        player: &mut Player,
        pos: &mut Pos,
        run: &Run,
        dt: f32,
        cues: &mut MessageWriter<By>,
    ) -> bool {
        let lift = self.is_lift();
        if player.aboard || run.journey != Journey::Docked(self.stop) || run.me.fallen.is_some() {
            // A fallen passenger must be reachable by the rest of the crew.
            if lift && !player.aboard && run.journey == Journey::Docked(self.stop) {
                pos.tile = if self.time < 0.5 { self.from } else { self.to };
            }
            pos.height = if player.aboard {
                Side::Train.floor()
            } else {
                0.
            };
            return false;
        }
        let duration = if lift {
            LIFT_SECONDS
        } else if run.expedition.active {
            CABLE_SECONDS
        } else {
            HANDCAR_SECONDS
        };
        self.time = (self.time + dt / duration).min(1.);
        let t = self.time;
        player.facing = (self.to - self.from).normalize_or_zero();
        player.feet = player.facing;
        player.spared = 0.3;
        player.busy = true;
        let ease = |x: f32| x * x * (3. - 2. * x);
        // The first and last fifths are vertical. Stay at the landing
        // until the cable has cleared the roofs.
        let progress = if lift {
            ((t - 0.2) / 0.6).clamp(0., 1.)
        } else {
            t
        };
        pos.tile = self.from.lerp(self.to, ease(progress));
        pos.height = 7.;
        if lift {
            pos.height += LIFT_HEIGHT * ease((t.min(1. - t) * 5.).min(1.));
        }
        if t < 1. {
            player.tram = Some(self);
        } else {
            pos.height = 0.;
            cues.write(by(if lift { Cue::LiftBell } else { Cue::Lands }));
        }
        true
    }
}

pub fn pace(run: &Run, player: &Player, tile: Vec2) -> f32 {
    if player.aboard || run.expedition.active {
        return 1.;
    }
    let Some(stop) = district(run) else {
        return 1.;
    };
    if !districts::marked(stop, tile) {
        return 1.;
    }
    match stop.land() {
        Land::Woods => 0.62,
        Land::Institute => 0.42,
        _ => 1.,
    }
}

fn tint(land: Land) -> Color {
    let c = districts::colour(land);
    Color::srgb(c.x, c.y, c.z)
}

fn signal(commands: &mut Commands, art: &Art, at: Vec2, land: Land) {
    let point = Pos::at(at, 16.);
    flash(commands, point, districts::colour(land), 145., 1.4, 0.46);
    ring(commands, art, point, Layer::NearSide, tint(land), 4.5);
}

pub fn use_device(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    mut say: MessageWriter<Say>,
    player: Single<(&mut Player, &Pos, &mut Target)>,
    mut enemies: Query<(&mut Stranger, &Pos), Without<Player>>,
    brittle: Query<(Entity, &Pos), (With<Brittle>, Without<Player>)>,
) {
    let (mut player, pos, mut target) = player.into_inner();
    if player.tram.is_some() {
        player.busy = true;
        return;
    }
    let Some(Action::Device(device)) = target.action else {
        return;
    };
    let key = controls.of(Button::Use);
    let allowed = !menu.is_open()
        && run.me.fallen.is_none()
        && device.offered(&run)
        && !player.aboard
        && !player.is_dashing();
    if device == Device::Freight && !run.me.bag.is_empty() {
        // A knock can interrupt a load. An instant switch, such as the
        // emergency valve beside the kiln, still responds on the first press.
        let loading = allowed && player.dazed == 0. && key.held && (key.just || target.held > 0.);
        if loading {
            player.busy = true;
            player.reach = 0.2;
        }
        if !target.work(loading, time.delta_secs(), 0.55) {
            return;
        }
    } else if device == Device::Control && run.expedition.active {
        // The same key has just thrown the switch, maybe in the hand of somebody else.
        let calling = allowed && key.held && (key.just || target.held > 0.);
        if !target.work(calling, time.delta_secs(), 0.55) {
            return;
        }
    } else if !allowed || !key.just {
        return;
    }
    let Some(stop) = district(&run) else {
        return;
    };
    let land = stop.land();
    let at = target.at;
    let hint = device.prompt(&run);
    if hint.is_refused {
        cues.write(by(Cue::MenuRefuse));
        say.write(Say::new(hint.label));
        return;
    }
    player.reach = 0.2;
    player.busy = true;
    match device {
        Device::Freight => {
            freight::dispatch(&mut run);
            cues.write(by(Cue::WheelTurns));
            signal(&mut commands, &art, at, land);
        }
        Device::Tram { outbound } => {
            let other = if outbound { b'<' } else { b'>' };
            let Some(end) = districts::point(stop, other) else {
                return;
            };
            let (from, to) = (at + Vec2::Y, end + Vec2::Y);
            Ride {
                stop,
                from,
                to,
                time: 0.,
            }
            .board(&mut commands, &art, &mut player);
            cues.write(by(Cue::WheelTurns));
        }
        Device::Cache => {
            run.expedition.opened = true;
            let new_tool = run.kit.unlock(land, player.who);
            // These are handed over at the player's feet. Scattering the embers
            // like combat drops can send them behind the walls of a small vault.
            for loot in [
                Loot::Ember,
                Loot::Ember,
                Loot::Ember,
                Loot::Rounds,
                Loot::Flare,
                Loot::Coal,
            ] {
                lay_down(&mut commands, &art, loot, pos.tile);
            }
            cues.write(by(Cue::Found));
            signal(&mut commands, &art, at, land);
            say.write(Say::new(if new_tool {
                format!(
                    "C   {}     Q   {}",
                    kit::name(land),
                    crate::train::Kind::Appliance(land).make().title
                )
            } else {
                "Three embers, ammunition, a flare and coal.".into()
            }));
        }
        Device::Control if run.expedition.active => {
            Ride {
                stop,
                from: pos.tile,
                to: Vec2::new(5.5, crate::train::DOOR_Y),
                time: 0.,
            }
            .board(&mut commands, &art, &mut player);
            cues.write(by(Cue::Winch));
        }
        Device::Control => {
            run.expedition.active = true;
            cues.write(by(Cue::Clicks));
            signal(&mut commands, &art, at, land);
            let who = run.turn();
            for (mut other, place) in &mut enemies {
                if other.aboard
                    || !other.can_be_hurt()
                    || other.is_boss()
                    || place.tile.distance(at) > 11.
                {
                    continue;
                }
                let away = (place.tile - at).normalize_or_zero();
                match land {
                    Land::Works => other.hurt(25., away * 15., true, Some(who)),
                    Land::Woods => other.stagger(6.),
                    Land::Waste => other.hurt(0., away * 29., true, Some(who)),
                    Land::City => other.stagger(3.),
                    Land::Ice => other.chill(),
                    Land::Institute => other.stagger(2.),
                }
            }
            let (sound, headline, hint) = match land {
                Land::Works => (
                    Cue::BoilerVents,
                    operation(stop).1,
                    "The grates are cool. Find the gold case.",
                ),
                Land::Woods => {
                    cues.write(by(Cue::HitsIron));
                    (
                        Cue::ValveOpens,
                        operation(stop).1,
                        "Stand on steaming resin to warm up.",
                    )
                }
                Land::Waste => {
                    let free = |cell| ground.is_open(cell, false);
                    let landing = within_reach(pos.tile.floor().as_ivec2(), free)
                        .into_iter()
                        .map(|c| c.as_vec2() + 0.5)
                        .find(|tile| tile.distance(at) > 2. && ground.is_clear(pos.tile, *tile))
                        .unwrap_or(pos.tile);
                    commands.spawn((
                        AtStop,
                        Supply,
                        Pos::at(landing, 128.),
                        Layer::NearSide,
                        art.sprite(Look::Airdrop),
                        Glow::new(districts::colour(land), 87., 1.),
                    ));
                    (
                        Cue::FlareLit,
                        operation(stop).1,
                        "Watch for the parachute. The wind has dropped.",
                    )
                }
                Land::City => (
                    Cue::FrameRattles,
                    operation(stop).1,
                    "The cable pulls the handcar faster now.",
                ),
                Land::Ice => {
                    effects.jolt(5.);
                    for (piece, at) in &brittle {
                        ground.unblock(at.tile.floor().as_ivec2());
                        commands.entity(piece).despawn();
                        spray(&mut commands, &art, *at, Layer::NearSide, tint(land), 7);
                    }
                    (
                        Cue::IceBreaks,
                        operation(stop).1,
                        "The way to the gold case is open.",
                    )
                }
                Land::Institute => (
                    Cue::LampsCatch,
                    operation(stop).1,
                    "Hunters slow. Hold the switch for the lift.",
                ),
            };
            let hint = match stop {
                Stop::Boulevard => {
                    let center = districts::square(stop).unwrap();
                    let beam = searchlight::aimed_at(stop, run.expedition.sweep.seconds()).unwrap();
                    searchlight::start_film(&mut commands, &art, center, beam);
                    "Film draws hunters. The handcar runs faster."
                }
                Stop::Post => "Walk in the moving light to get warm.",
                Stop::Signals => "The green light stuns anything chasing you.",
                Stop::Array => "Light slows hunters. Hold here for the lift.",
                _ => hint,
            };
            cues.write(by(sound));
            banner.show(headline, hint);
        }
    }
}

/// What the player does here and the response they hear from the site.
/// Keep the language local to the machinery in front of them.
fn operation(stop: Stop) -> (&'static str, &'static str) {
    use Stop::*;
    match stop {
        Halt => ("Vent heat to cool the grates", "Furnace quenched"),
        ColdStore => ("Vent tanks to cool the grates", "Tanks vented"),
        Yard => ("Brake rollers to cool the grates", "Mill stopped"),
        Signals => ("Cut steam to cool the grates", "Line isolated"),
        Pit => ("Flood pit to cool the grates", "Shaft cooled"),
        Village => ("Pump sap to warm the resin", "Sap flowing"),
        Glasshouse => ("Mist beds to warm the resin", "Sprinklers on"),
        Timber => ("Start wheel to warm the resin", "Wheel turning"),
        Lake => ("Fire boiler to warm the resin", "Pipes warm"),
        Camp => ("Call airship for supplies", "Airlift inbound"),
        Post => ("Light mast for supply drop", "Cargo released"),
        Express => ("Call plane for supplies", "Last delivery"),
        Parking => ("Power the handcar cable", "Line powered"),
        Boulevard => ("Run projector and fast handcar", "Show time"),
        TowerBlock => ("Power market and fast handcar", "Market lit"),
        IceShelf => ("Drill a path to the case", "The ice splits"),
        Caravan => ("Blast a path to the case", "The ridge opens"),
        DrillCamp => ("Lower auger to clear the way", "Breakthrough"),
        Laboratory => ("Reverse field to slow hunters", "Field reversed"),
        Array => ("Tune dish to slow hunters", "Signal locked"),
        Ward => ("Start engine to slow hunters", "Field reversed"),
        _ => unreachable!("only a district has a control"),
    }
}

pub fn discovery(stop: Stop) -> &'static str {
    match stop {
        Stop::ColdStore => "The white vents scald. Wait for them to cool.",
        Stop::Yard => "A pressure valve still feeds the mill.",
        Stop::Pit => "Douse the shaft to cool the iron grates.",
        Stop::Signals => "Trace the switches back to the pressure valve.",
        Stop::Timber => "Free the wheel to warm the resin.",
        Stop::Glasshouse => "The old sprinklers still carry warm sap.",
        Stop::Lake => "Light the boiler to heat the resin on the dock.",
        Stop::Express => "The mail plane brings supplies through the gale.",
        Stop::Post => "Light the mast to guide the next airlift.",
        Stop::Boulevard => "The cinema and the tram share a power line.",
        Stop::TowerBlock => "Market power drives the handcar cable.",
        Stop::Caravan => "The charges will break the walls of ice.",
        Stop::DrillCamp => "Use the blue auger to cut through the ice.",
        Stop::Array => "Tune the dish to turn the field against them.",
        Stop::Ward => "The engine can turn the field against them.",
        _ => match stop.land() {
            Land::Works => "Cross the grates between blasts. Find the valve.",
            Land::Woods => "The resin holds your feet. Warm it at the pump.",
            Land::Waste => "Dash through the crosswind to reach the signal.",
            Land::City => "The handcar runs faster with power.",
            Land::Ice => "Cross cracks fast. Drill through the blue seams.",
            Land::Institute => "The violet rings slow you until you switch them.",
        },
    }
}

/// One shared pulse per stop. Each player receives its effects in seat order
/// even when a crew reaches the same square on the same step.
pub fn live(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    ground: Res<Ground>,
    mut people: Query<(&mut Player, &Pos), Without<Stranger>>,
    mut enemies: Query<(&mut Stranger, &Pos), Without<Player>>,
    mut moving: Query<
        (Entity, &mut Pos, Option<&Carriage>),
        (
            Or<(With<Carriage>, With<Supply>)>,
            Without<Player>,
            Without<Stranger>,
        ),
    >,
) {
    let Some(stop) = district(&run) else {
        return;
    };
    let land = stop.land();
    let dt = time.delta_secs().min(0.05);
    let active = run.expedition.active;
    if let Some(count) = freight::arrive(&mut run, dt) {
        let unit = if count == 1 { "piece" } else { "pieces" };
        say.write(Say::new(format!(
            "Freight arrived. {count} {unit} in the stores."
        )));
        cues.write(by(Cue::Emptied));
    }
    run.expedition.sweep.advance(dt);
    let beam = searchlight::aimed_at(stop, run.expedition.sweep.seconds()).filter(|_| active);
    let before = run.expedition.clock;
    let after = before + dt;
    let beat = after >= CYCLE;
    run.expedition.clock = if beat { after - CYCLE } else { after };
    let warning = before < CYCLE - WARNING && after >= CYCLE - WARNING;
    let center = districts::square(stop).unwrap();
    let mut at_square = false;
    for seat in run.taken() {
        let Some((mut person, at)) = people.iter_mut().find(|(p, _)| p.who == seat) else {
            continue;
        };
        if person.aboard
            || person.tram.is_some()
            || !run.person(seat).is_some_and(|p| p.fallen.is_none())
        {
            continue;
        }
        at_square |= center.distance_squared(at.tile) < 121.;
        if stop == Stop::Post && beam.is_some_and(|beam| beam.reaches(&ground, center, at.tile)) {
            run.on_turn_of(seat, |run| run.warm(12. * dt));
        }
        if !districts::marked(stop, at.tile) || person.is_dashing() {
            continue;
        }
        run.on_turn_of(seat, |run| match land {
            Land::Works if !active && beat => {
                player::hurt(
                    &mut commands,
                    &art,
                    run,
                    &mut person,
                    &mut effects,
                    &mut say,
                    &mut cues,
                    *at,
                    (10., Toll::Boiler),
                    Vec2::Y * 5.,
                );
            }
            Land::Woods if active => {
                run.me.warmth = (run.me.warmth + 6. * dt).min(run.max_warmth());
            }
            Land::Waste if !active => {
                let wind = if after > 2.25 { -4.5 } else { 4.5 };
                person.shove.y = wind;
            }

            Land::Ice if !active && beat => {
                player::hurt(
                    &mut commands,
                    &art,
                    run,
                    &mut person,
                    &mut effects,
                    &mut say,
                    &mut cues,
                    *at,
                    (8., Toll::Cold),
                    Vec2::X * 7.,
                );
            }
            _ => {}
        });
    }
    if at_square && !run.expedition.discovered {
        run.expedition.discovered = true;
        if !run.tries.touring {
            banner.show(districts::name(stop).unwrap(), discovery(stop));
        }
    }
    if at_square && !active && matches!(land, Land::Works | Land::Ice) {
        if warning {
            cues.write(by(if land == Land::Ice {
                Cue::IceCracks
            } else {
                Cue::BoilerWarns
            }));
        } else if beat {
            cues.write(by(if land == Land::Ice {
                Cue::IceBreaks
            } else {
                Cue::BoilerVents
            }));
        }
    }
    if let Some(beam) = beam
        && dt > 0.
        && stop != Stop::Post
        && run.expedition.sweep.pulse()
    {
        for (mut other, at) in &mut enemies {
            beam.catches(stop, &ground, center, at.tile, &mut other);
        }
    }
    if beat || (active && land == Land::Institute) {
        for (mut other, at) in &mut enemies {
            if other.aboard || !other.can_be_hurt() || !districts::marked(stop, at.tile) {
                continue;
            }
            match land {
                Land::Works | Land::Ice if !active => other.hurt(22., Vec2::Y * 9., true, None),
                Land::Woods if active => other.stagger(2.),
                Land::City if active => other.hurt(16., Vec2::ZERO, true, None),
                Land::Institute if active => other.chill(),
                _ => {}
            }
        }
    }
    for (entity, mut at, car) in &mut moving {
        if let Some(car) = car {
            let riding = people
                .iter()
                .find(|(p, _)| p.who == car.rider && p.tram.is_some());
            if let Some((_, rider)) = riding {
                at.tile = rider.tile;
                let rise = (rider.height - 7.).max(0.);
                at.height = if car.counterweight {
                    30. + rise * 0.68
                } else {
                    rise
                };
            } else {
                commands.entity(entity).despawn();
            }
            continue;
        }
        at.height -= 37. * dt;
        if at.height <= 0. {
            for item in [Loot::Rounds, Loot::Flare, Loot::Wood, Loot::Scrap] {
                lay_down(&mut commands, &art, item, at.tile);
            }
            signal(&mut commands, &art, at.tile, land);
            cues.write(by(Cue::DroppedIn));
            commands.entity(entity).despawn();
        }
    }
}

pub fn indicators(
    run: Res<Run>,
    art: Res<Art>,
    mut lights: Query<(&Device, &mut Glow, &mut Sprite, &mut Anchor)>,
    mut marks: Query<&mut Sprite, (With<Indicator>, Without<Device>)>,
) {
    let Some(stop) = district(&run) else {
        return;
    };
    let land = stop.land();
    let state = &run.expedition;
    let t = state.clock;
    let pulse = 0.9 + (t * 4.).sin() * 0.22;
    for (device, mut light, mut sprite, mut anchor) in &mut lights {
        let power = match device {
            Device::Cache => {
                let colour = sprite.color;
                art.repaint(
                    Look::Strongbox(stop, state.opened),
                    colour,
                    &mut sprite,
                    &mut anchor,
                );
                if state.opened {
                    // After the drawer slides out, leave a small reading
                    // light on the objects mentioned in the stamp book.
                    light.color = districts::colour(land).lerp(Vec3::ONE, 0.27);
                    light.radius = 54.;
                    light.lift = 35.;
                    light.halo = None;
                    0.66
                } else if state.active {
                    1.34 * pulse
                } else {
                    0.3
                }
            }
            Device::Tram { .. } if state.active => {
                let frame = (t * 16.) as u8 % 8;
                art.repaint(
                    Look::TramStop(frame),
                    sprite.color,
                    &mut sprite,
                    &mut anchor,
                );
                light.color = Vec3::new(1., 0.73, 0.39);
                light.lift = 44.;
                1.25
            }
            Device::Freight if !state.freight.available(run.turn()) => 0.05,
            Device::Control if !device.offered(&run) => 0.22,
            _ => pulse,
        };
        light.power = power;
        if let Some(halo) = &mut light.halo {
            // Light the brass catch, leaving the shelf above it legible.
            if *device == Device::Cache {
                halo.radius = 14.;
                halo.lift = 10.;
                halo.power = 0.37 * power;
            } else {
                halo.power = 0.8 * power;
            }
        }
    }
    let sharp = !state.active && matches!(land, Land::Works | Land::Ice);
    let danger = sharp && t > CYCLE - WARNING;
    let big = sharp && t < 0.35;
    let size = if big {
        Vec2::new(4., (0.35 - t) * 50.)
    } else if danger {
        Vec2::splat(3.2 + (t * 17.).sin() * 1.5)
    } else {
        Vec2::splat(1.7)
    };
    let colour = if danger || big {
        Color::srgb(1., 0.38, 0.12)
    } else if state.active {
        Color::srgb(0.55, 1., 0.79)
    } else {
        tint(land)
    };
    for mut mark in &mut marks {
        if mark.custom_size != Some(size) {
            mark.custom_size = Some(size);
        }
        if mark.color != colour {
            mark.color = colour;
        }
    }
}
