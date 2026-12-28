//! The plans from the field cases fit between train windows. The crew
//! shares the machinery. Supplies and second charges are counted per seat,
//! so moving a rack or rebuilding it cannot fill it a second time.

use crate::{
    effects::Say,
    iso::Pos,
    player::Player,
    run::{Run, SEATS},
    sound::{By, Cue, by},
    stops::Land,
    strangers::Stranger,
    train::{Kind, car_at},
    view::Glow,
};
use bevy::prelude::*;

#[derive(Default, Debug)]
pub struct Stock {
    pressed: bool,
    flare: [bool; SEATS],
    charged: [bool; SEATS],
}

impl Run {
    pub fn charging_car(&self, who: usize) -> Option<usize> {
        self.working_car(Land::Institute)
            .filter(|_| !self.expedition.workshop.charged[who])
    }

    /// A frozen or lifted machine does no work. Find the car by its
    /// actual pillar so moving one carries the effect along with it.
    pub fn working_car(&self, land: Land) -> Option<usize> {
        self.belongings.iter().find_map(|thing| {
            if thing.kind != Kind::Appliance(land) || thing.is_lifted || !thing.is_built() {
                return None;
            }
            let car = thing.car();
            (!self.is_cold_in(car)).then_some(car)
        })
    }

    /// The press screens the ash from the shared boiler. Only a coal
    /// that actually landed counts. A simultaneous second throw gives fuel as usual.
    pub fn sift_clinker(&mut self) {
        if self.is_docked()
            && !self.expedition.workshop.pressed
            && self.working_car(Land::Works).is_some()
        {
            self.expedition.workshop.pressed = true;
            self.scrap += 1;
        }
    }
}

pub fn service(
    mut run: ResMut<Run>,
    players: Query<(&Player, &Pos)>,
    mut others: Query<(&mut Stranger, &Pos)>,
    mut cues: MessageWriter<By>,
    mut say: MessageWriter<Say>,
) {
    if let Some(car) = run.working_car(Land::Ice) {
        for (mut other, pos) in &mut others {
            if other.aboard && car_at(pos.tile.y) == car {
                other.chill();
            }
        }
    }
    if !run.is_docked() || run.ending.is_some() {
        return;
    }
    let flares = run.working_car(Land::Waste);
    let charger = run.working_car(Land::Institute);
    if flares.is_none() && charger.is_none() {
        return;
    }
    let mut supplied = false;
    let mut charged = false;
    for seat in run.taken() {
        let Some((player, pos)) = players.iter().find(|(p, _)| p.who == seat) else {
            continue;
        };
        if !player.aboard
            || player.leap.is_some()
            || !run.person(seat).is_some_and(|p| p.fallen.is_none())
        {
            continue;
        }
        let here = Some(car_at(pos.tile.y));
        if here == flares
            && !run.expedition.workshop.flare[seat]
            && run.person(seat).is_some_and(|p| p.flares == 0)
        {
            run.on_turn_of(seat, |run| run.me.flares = 1);
            run.expedition.workshop.flare[seat] = true;
            supplied = true;
        }
        if here == charger
            && !run.expedition.workshop.charged[seat]
            && run.expedition.field.recharge(seat)
        {
            run.expedition.workshop.charged[seat] = true;
            charged = true;
        }
    }
    if supplied || charged {
        cues.write(by(Cue::Loaded));
        say.write(Say::new(match (supplied, charged) {
            (true, true) => "Spare flare taken. Tool recharged.",
            (true, _) => "Spare flare taken.",
            _ => "Field tool recharged.",
        }));
    }
}

#[derive(Component)]
pub struct Pilot(pub Land);

/// A soft pool on the boards shows which appliances still have heat.
/// If a haunt copies one, its light should not give the trick away.
pub fn lights(run: Res<Run>, time: Res<Time>, mut pilots: Query<(&Pilot, &mut Glow)>) {
    for (&Pilot(land), mut glow) in &mut pilots {
        let lit = run.working_car(land).is_some();
        let phase = time.elapsed_secs() * 2.4 + land as u8 as f32;
        let power = if lit { 0.78 + 0.06 * phase.sin() } else { 0. };
        glow.power += (power - glow.power) * (time.delta_secs() * 8.).min(1.);
    }
}
