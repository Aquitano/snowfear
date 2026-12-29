//! A single freight line crosses the road above the runners and the handcar.
//! Each seat has one ticket per stop. Everyone loading together shares a car,
//! and a second load can wait while the first is still crossing.

use super::*;
use crate::{
    art::monuments::freight::Part,
    lamps::Soft,
    own::Own,
    run::SEATS,
    stops::{Hides, Landmark},
};
use std::collections::VecDeque;

const RISE: f32 = 0.9;
const CROSS: f32 = 2.8;
const LOWER: f32 = 0.7;
const TRIP: f32 = RISE + CROSS + LOWER;

#[derive(Default, Debug)]
pub struct Freight {
    used: [bool; SEATS],
    loads: VecDeque<Vec<Loot>>,
    elapsed: f32,
    /// Seconds left on the receiving post's lamp.
    receipt: f32,
}

impl Freight {
    pub fn available(&self, who: usize) -> bool {
        !self.used[who]
    }

    pub fn in_transit(&self) -> bool {
        !self.loads.is_empty()
    }

    fn send(&mut self, who: usize, bag: &mut Vec<Loot>) {
        if self.used[who] || bag.is_empty() {
            return;
        }
        self.used[who] = true;
        if self.loads.is_empty() || self.loads.len() == 1 && self.elapsed >= 0.3 {
            self.loads.push_back(std::mem::take(bag));
        } else if let Some(car) = self.loads.back_mut() {
            car.append(bag);
        }
    }

    fn unload(&mut self) -> Option<Vec<Loot>> {
        self.elapsed = 0.;
        self.loads.pop_front()
    }
}

impl Run {
    fn unload_freight(&mut self) -> Option<usize> {
        let load = self.expedition.freight.unload()?;
        let pieces = load.len();
        for piece in load {
            if let Some(quantity) = self.stock(piece) {
                *quantity += 1;
            }
        }
        Some(pieces)
    }

    /// The line runs into the train. Even a hasty departure brings the
    /// accepted cargo aboard, including loads queued by another player.
    pub fn clear_platform(&mut self) {
        while self.unload_freight().is_some() {}
        self.expedition = default();
    }
}

pub(super) fn dispatch(run: &mut Run) {
    let who = run.turn();
    run.expedition.freight.send(who, &mut run.me.bag);
}

pub(super) fn arrive(run: &mut Run, dt: f32) -> Option<usize> {
    let line = &mut run.expedition.freight;
    line.receipt = (line.receipt - dt).max(0.);
    if line.loads.is_empty() {
        return None;
    }
    line.elapsed += dt;
    if line.elapsed < TRIP {
        return None;
    }
    let pieces = run.unload_freight()?;
    run.expedition.freight.receipt = 3.;
    Some(pieces)
}

/// The rail passes above the whole road. The post behind the platform
/// is at column 4 and the loading desk is the far pier of the sign.
#[derive(Component)]
pub struct Carrier {
    desk: Vec2,
    home: Vec2,
}

#[derive(Component)]
pub struct Office(Land);

#[derive(Component)]
pub struct Landing;

const TRACK: f32 = 91.;

pub fn install(commands: &mut Commands, art: &Art, stop: Stop, desk: Vec2, offset: f32) {
    let home = districts::point(stop, b';').expect("each freight office needs a platform post");
    let shift = |at, height| Pos::at(at + Vec2::Y * offset, height);
    let centre = desk - 2. * Vec2::X;
    let land = stop.land();
    let look = Look::Freight(Part::Office(stop));
    commands.spawn((
        AtStop,
        Landmark,
        Hides(art.bounds(look)),
        shift(centre, 0.),
        Layer::NearSide,
        Nudge(3.2),
        art.sprite(look),
    ));
    commands.spawn((
        AtStop,
        Soft,
        Office(land),
        Visibility::default(),
        shift(centre + Vec2::Y, 62.),
        Glow::new(districts::colour(land), 150., 1.).halo(29., 0.34, 0.),
    ));
    for x in 0..(desk.x - home.x) as i32 {
        let over = home + Vec2::new(x as f32 + 0.5, -1.);
        let look = Look::Freight(Part::Track(x % 4 == 2));
        // The cable is thin but spans the traveller's entire silhouette
        // near the second step. Fade only the spans across the crew.
        commands.spawn((
            AtStop,
            Landmark,
            Hides(art.bounds(look).inflate(5.)),
            shift(over, TRACK),
            Layer::NearSide,
            Nudge(6.),
            art.sprite(look),
        ));
    }
    commands.spawn((
        AtStop,
        Carrier { desk, home },
        shift(desk, 0.),
        Layer::NearSide,
        Nudge(0.1),
        Visibility::Hidden,
        art.sprite(Look::Freight(Part::Cargo(land))),
        Soft,
        Glow::new(Vec3::new(1., 0.68, 0.23), 126., 0.)
            .lifted(11.)
            .halo(26., 0., 11.),
    ));
}

impl Carrier {
    /// Lift against the back pillar, then roll out over the road.
    /// The last turn lowers the box against the receiving post.
    fn pose(&self, t: f32) -> Pos {
        let ease = |step: f32| {
            let f = step.clamp(0., 1.);
            f * f * (3. - 2. * f)
        };
        let up = ease(t / RISE);
        let across = ease((t - RISE) / CROSS);
        let down = ease((t - RISE - CROSS) / LOWER);
        let extend = ease((up - 0.65) / 0.35);
        let retract = ease(down / 0.35);
        let at = self.desk + Vec2::new((self.home.x - self.desk.x) * across, extend + retract);
        Pos::at(at, 13. + (TRACK - 40.) * (up - down))
    }
}

pub fn show(
    run: Res<Run>,
    own: Res<Own>,
    art: Res<Art>,
    mut carriers: Query<(&Carrier, &mut Pos, &mut Nudge, &mut Visibility, &mut Glow)>,
    mut offices: Query<(&Office, &mut Glow), Without<Carrier>>,
    mut posts: Query<
        (&mut Sprite, &mut Anchor, &mut Glow),
        (With<Landing>, Without<Office>, Without<Carrier>),
    >,
) {
    let Some(_) = district(&run) else {
        return;
    };
    let line = &run.expedition.freight;
    let rolling = line.in_transit();
    for (mut sprite, mut anchor, mut light) in &mut posts {
        let signal = line.receipt.min(1.);
        let lit = signal > 0.;
        if lit != (light.power > 0.) {
            let look = Look::Freight(Part::Landing(lit));
            art.repaint(look, sprite.color, &mut sprite, &mut anchor);
        }
        light.power = 2. * signal;
        if let Some(halo) = &mut light.halo {
            halo.power = 0.8 * signal;
        }
    }
    for (carrier, mut pos, mut order, mut visibility, mut light) in &mut carriers {
        *visibility = if rolling {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if rolling {
            *pos = carrier.pose(line.elapsed);
            order.0 = if pos.height > 42. { 6.5 } else { 0.1 };
        }
        light.power = if rolling { 1.65 } else { 0. };
        if let Some(halo) = &mut light.halo {
            halo.power = if rolling { 0.45 } else { 0. };
        }
    }
    for (office, mut light) in &mut offices {
        let available = line.available(own.player.who);
        let night = 1. - crate::sky::daylight(run.hour);
        let signal = if rolling {
            0.85 + 0.15 * (line.elapsed * 6.).sin()
        } else {
            0.
        };
        let tint = districts::colour(office.0);
        light.color = tint.lerp(Vec3::new(1., 0.76, 0.38), signal);
        light.power = if available || rolling {
            1.25 + night * 0.42 + signal * 0.4
        } else {
            0.46
        };
        if let Some(halo) = &mut light.halo {
            halo.power = 0.22 + 0.26 * signal;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_post_lights_for_each_arrival_even_with_another_car_waiting() {
        let mut run = Run::new(1, default());
        run.expedition.freight.send(0, &mut vec![Loot::Coal]);
        assert_eq!(arrive(&mut run, 1.), None);
        run.expedition.freight.send(1, &mut vec![Loot::Wood]);
        assert_eq!(run.expedition.freight.receipt, 0.);
        assert_eq!(arrive(&mut run, TRIP), Some(1));
        assert!(run.expedition.freight.receipt > 0.);
        assert_eq!(arrive(&mut run, 4.), None);
        assert_eq!(run.expedition.freight.receipt, 0.);
        assert_eq!(arrive(&mut run, 1.), Some(1));
        assert!(run.expedition.freight.receipt > 0.);
        assert_eq!(arrive(&mut run, 4.), None);
        assert_eq!(run.expedition.freight.receipt, 0.);
    }

    #[test]
    fn a_box_in_transit_and_a_queued_box_both_board_on_departure() {
        let mut run = Run::new(1, default());
        let coal = run.coal;
        let scrap = run.scrap;
        run.expedition.freight.send(0, &mut vec![Loot::Coal]);
        assert_eq!(arrive(&mut run, 1.), None);
        run.expedition.freight.send(1, &mut vec![Loot::Scrap]);
        run.expedition
            .freight
            .send(2, &mut vec![Loot::Scrap, Loot::Coal]);
        assert_eq!(run.expedition.freight.loads.len(), 2);
        run.depart(Stop::Village);
        assert!(run.expedition.freight.available(0));
        assert_eq!(arrive(&mut run, TRIP), None);
        assert_eq!(run.coal, coal + 2);
        assert_eq!(run.scrap, scrap + 2);
    }

    #[test]
    fn the_crate_is_clear_of_the_handcar_and_riders_before_it_rolls() {
        let line = Carrier {
            desk: Vec2::new(38.5, 21.5),
            home: Vec2::new(8.5, 23.5),
        };
        let before = line.pose(0.);
        let after = line.pose(TRIP);
        assert_eq!(before.tile, line.desk);
        assert_eq!(after.tile, line.home);
        for i in 0..=100 {
            let at = line.pose(RISE + CROSS * i as f32 / 100.);
            assert_eq!(at.tile.y, 22.5);
            assert!((at.height + 27. - TRACK).abs() < 0.01);
            assert!(at.height > 54.);
        }
    }
}
