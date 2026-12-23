//! What comes aboard, and what it does until somebody stops it. Each kind leaves a trace, costs
//! something that can be seen, and has its own end.

use bevy::prelude::*;

use crate::{
    furnish::{refusal, walkable_near},
    run::{Journey, PER_LOAD, Run},
    sound::{Cue, CueAt},
    train::{CAR_LENGTH, CAR_PITCH, Kind, Place, TRAIN_WIDTH},
};

/// A thing this close to a burning stove thaws, in tiles between their middles.
const THAWS_WITHIN: f32 = 2.4;
/// Seconds on the way after which the fire has eaten another piece of coal.
const EATS_EVERY: f32 = 13.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disguise {
    /// One more of something, at another place.
    Double(Place),
    /// In place of the real thing, mirrored.
    Swap,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Haunt {
    /// It has taken the shape of something.
    Copy { of: u32, disguise: Disguise },
    /// It sits in a stove and eats what burns there.
    Fire { stove: u32 },
    /// It is in something and draws the warmth out of the car.
    Cold { thing: u32 },
    /// It lives behind the wall and comes out at night.
    Wall { cell: IVec2 },
}

impl Haunt {
    fn is_like(self, other: Self) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// What is missing from the stores because of it.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Stolen {
    pub coal: u32,
    pub wood: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intruder {
    Aboard,
    Posing {
        haunt: Haunt,
        tunnels: u32,
        stolen: Stolen,
    },
    Loose {
        stolen: Stolen,
        /// It has taken the shape of one of two players.
        in_a_coat: bool,
        /// Where it came out.
        from: IVec2,
    },
}

impl Run {
    pub fn haunt(&self) -> Option<Haunt> {
        match self.intruder {
            Some(Intruder::Posing { haunt, .. }) => Some(haunt),
            _ => None,
        }
    }

    /// The copy of a thing, if there is one.
    pub fn copy_of(&self, id: u32) -> Option<Disguise> {
        match self.haunt() {
            Some(Haunt::Copy { of, disguise }) if of == id => Some(disguise),
            _ => None,
        }
    }

    pub fn is_burning_wrong(&self, id: u32) -> bool {
        self.haunt() == Some(Haunt::Fire { stove: id })
    }

    pub fn is_frozen(&self, id: u32) -> bool {
        self.haunt() == Some(Haunt::Cold { thing: id })
    }

    /// Whether people lose warmth in this car.
    pub fn is_cold_in(&self, car: usize) -> bool {
        let is_drained = match self.haunt() {
            Some(Haunt::Cold { thing }) => self
                .belonging(thing)
                .is_some_and(|thing| !thing.is_lifted && thing.car() == car),
            _ => false,
        };
        is_drained || !self.is_heated(car)
    }

    /// What happens in the dark of a tunnel. `is_seen` tells which places somebody would notice.
    pub fn pass_tunnel(&mut self, is_seen: impl Fn(Vec2) -> bool) {
        self.tunnels += 1;
        self.pass_tunnel_with_guest();
        match self.intruder {
            None => self.turn_something(is_seen),
            Some(Intruder::Aboard) => self.settle_in(is_seen),
            Some(Intruder::Posing {
                haunt,
                tunnels: 0,
                stolen,
            }) => {
                let haunt = match haunt {
                    Haunt::Copy { .. } => self.copy_something(&is_seen).unwrap_or(haunt),
                    _ => haunt,
                };
                self.intruder = Some(Intruder::Posing {
                    haunt,
                    tunnels: 1,
                    stolen,
                });
            }
            Some(Intruder::Posing { haunt, stolen, .. }) => {
                self.intruder = Some(Intruder::Loose {
                    stolen,
                    in_a_coat: self.is_together(),
                    from: self.hiding_place(haunt),
                });
            }
            Some(Intruder::Loose { .. }) => {}
        }
    }

    /// The tile on which it would get up, with a way to everybody.
    pub fn hiding_place(&self, haunt: Haunt) -> IVec2 {
        let tile_of = |id: u32| {
            self.belonging(id)
                .map_or(Vec2::new(2.0, 4.0), |it| it.tile())
        };
        let tile = match haunt {
            Haunt::Copy {
                of,
                disguise: Disguise::Double(place),
            } => self
                .belonging(of)
                .map_or(tile_of(of), |it| place.pos(it.kind).tile),
            Haunt::Copy { of, .. } => tile_of(of),
            Haunt::Fire { stove: id } | Haunt::Cold { thing: id } => tile_of(id),
            Haunt::Wall { cell } => return cell,
        };
        walkable_near(self, tile)
    }

    /// Picks what it will be this time. Nobody knows before.
    fn settle_in(&mut self, is_seen: impl Fn(Vec2) -> bool) {
        let copy = self.copy_something(&is_seen);
        let fire =
            self.any_of(|run, thing| thing.kind == Kind::Stove && run.is_heated(thing.car()));
        let cold = self.any_of(|run, thing| {
            thing.kind != Kind::Stove
                && !thing.kind.make().on_the_wall
                && !run.is_by_a_stove(thing.id)
                && run.is_heated(thing.car())
        });
        let walls: Vec<IVec2> = self
            .cells()
            .filter(|cell| cell.x == 0)
            .filter(|cell| {
                let place = Place::new(cell.x, cell.y);
                refusal(self, Kind::Stool, place, None, &[]).is_none()
            })
            .filter(|cell| !is_seen(cell.as_vec2() + 0.5))
            .collect();
        let wall = self.rng.choice(&walls).copied();
        let options: Vec<Haunt> = [
            copy,
            fire.map(|stove| Haunt::Fire { stove }),
            cold.map(|thing| Haunt::Cold { thing }),
            wall.map(|cell| Haunt::Wall { cell }),
        ]
        .into_iter()
        .flatten()
        .collect();
        let is_new = |haunt: &&Haunt| self.last_haunt.is_none_or(|last| !last.is_like(**haunt));
        let mut fresh: Vec<Haunt> = options.iter().filter(is_new).copied().collect();
        if fresh.is_empty() {
            fresh = options;
        }
        let Some(&haunt) = self.rng.choice(&fresh) else {
            return;
        };
        self.last_haunt = Some(haunt);
        self.eats_in = EATS_EVERY / 2.0;
        self.intruder = Some(Intruder::Posing {
            haunt,
            tunnels: 0,
            stolen: Stolen::default(),
        });
    }

    fn any_of(&mut self, holds: impl Fn(&Self, &crate::run::Belonging) -> bool) -> Option<u32> {
        let ids: Vec<u32> = self
            .belongings
            .iter()
            .filter(|thing| !thing.is_lifted && holds(self, thing))
            .map(|thing| thing.id)
            .collect();
        self.rng.choice(&ids).copied()
    }

    /// Every tile of the open cars.
    fn cells(&self) -> impl Iterator<Item = IVec2> + use<> {
        (0..self.cars_open as i32).flat_map(|car| {
            let start = car * CAR_PITCH as i32;
            (start..start + CAR_LENGTH as i32)
                .flat_map(|y| (0..TRAIN_WIDTH as i32).map(move |x| IVec2::new(x, y)))
        })
    }

    fn copy_something(&mut self, is_seen: &impl Fn(Vec2) -> bool) -> Option<Haunt> {
        let mut things: Vec<crate::run::Belonging> = self
            .belongings
            .iter()
            .filter(|thing| thing.can_be_copied() && self.copy_of(thing.id).is_none())
            .copied()
            .collect();
        self.rng.shuffle(&mut things);
        for thing in things {
            let make = thing.kind.make();
            let swaps = self.trips > 2 && make.size == IVec2::ONE && self.rng.f32() < 0.4;
            if swaps && !is_seen(thing.tile()) {
                return Some(Haunt::Copy {
                    of: thing.id,
                    disguise: Disguise::Swap,
                });
            }
            let turned = thing.place.turned;
            let places: Vec<Place> = if make.on_the_wall {
                (0..4)
                    .map(|pillar| Place::new(-1, thing.car() as i32 * 4 + pillar))
                    .collect()
            } else {
                let is_near = |cell: &IVec2| (cell.as_vec2() + 0.5).distance(thing.tile()) < 5.0;
                self.cells()
                    .filter(is_near)
                    .map(|cell| Place { cell, turned })
                    .collect()
            };
            let free: Vec<Place> = places
                .into_iter()
                .filter(|place| place.car(thing.kind) == thing.car())
                .filter(|place| refusal(self, thing.kind, *place, None, &[]).is_none())
                .filter(|place| !is_seen(place.pos(thing.kind).tile))
                .collect();
            if let Some(place) = self.rng.choice(&free) {
                return Some(Haunt::Copy {
                    of: thing.id,
                    disguise: Disguise::Double(*place),
                });
            }
        }
        None
    }

    /// Something of the players' faces the other way after a tunnel. Nothing is wrong with it.
    fn turn_something(&mut self, is_seen: impl Fn(Vec2) -> bool) {
        if self.trips < 3 || self.rng.f32() > 0.3 {
            return;
        }
        let small = self.any_of(|_, thing| {
            thing.kind.make().size == IVec2::ONE
                && !thing.kind.make().on_the_wall
                && !is_seen(thing.tile())
        });
        if let Some(thing) = small.and_then(|id| self.belonging_mut(id)) {
            thing.place.turned = !thing.place.turned;
        }
    }

    fn is_by_a_stove(&self, id: u32) -> bool {
        let Some(tile) = self.belonging(id).map(|thing| thing.tile()) else {
            return false;
        };
        self.belongings.iter().any(|stove| {
            stove.kind == Kind::Stove
                && !stove.is_lifted
                && stove.tile().distance(tile) < THAWS_WITHIN
        })
    }

    /// Whether the thing it hides in now stands where it cannot bear it.
    pub fn is_thawing(&self) -> bool {
        match self.haunt() {
            Some(Haunt::Cold { thing }) => {
                self.belonging(thing).is_some_and(|thing| !thing.is_lifted)
                    && self.is_by_a_stove(thing)
            }
            _ => false,
        }
    }

    /// It is gone, and what it took is back. Finding it is worth something.
    pub fn drive_out(&mut self) {
        let stolen = match self.intruder {
            Some(Intruder::Posing { stolen, .. } | Intruder::Loose { stolen, .. }) => stolen,
            _ => Stolen::default(),
        };
        self.coal += stolen.coal + 1;
        self.wood += stolen.wood;
        self.intruder = None;
    }

    /// It gives up hiding and comes at them.
    pub fn flush_out(&mut self) {
        if let Some(Intruder::Posing { haunt, stolen, .. }) = self.intruder {
            self.intruder = Some(Intruder::Loose {
                stolen,
                in_a_coat: false,
                from: self.hiding_place(haunt),
            });
        }
    }

    /// Takes its share at the end of a ride. Returns what is missing.
    pub fn feed_intruder(&mut self) -> Stolen {
        let share = self.crew.len() as u32;
        let (coal, wood) = (self.coal, self.wood);
        let Some(Intruder::Posing {
            haunt,
            tunnels,
            stolen,
        }) = &mut self.intruder
        else {
            return Stolen::default();
        };
        let hunger = (*tunnels + 1) * share;
        let taken = match haunt {
            Haunt::Copy { .. } => Stolen {
                coal: hunger.min(coal),
                wood: 0,
            },
            Haunt::Wall { .. } => {
                let wood = (hunger * PER_LOAD).min(wood);
                let coal = if wood == 0 { hunger.min(coal) } else { 0 };
                Stolen { coal, wood }
            }
            Haunt::Fire { .. } | Haunt::Cold { .. } => Stolen::default(),
        };
        stolen.coal += taken.coal;
        stolen.wood += taken.wood;
        self.coal -= taken.coal;
        self.wood -= taken.wood;
        taken
    }
}

/// While the train runs, a wrong fire burns through the coal, and everybody can watch the number.
pub fn eat_from_the_stove(time: Res<Time>, mut run: ResMut<Run>, mut cues: MessageWriter<CueAt>) {
    let (Some(Haunt::Fire { stove }), Journey::Leg { .. }) = (run.haunt(), run.journey) else {
        return;
    };
    run.eats_in -= time.delta_secs().min(0.05);
    if run.eats_in > 0.0 || run.coal == 0 {
        return;
    }
    run.coal -= 1;
    let Some(Intruder::Posing {
        stolen, tunnels, ..
    }) = &mut run.intruder
    else {
        return;
    };
    stolen.coal += 1;
    let every = EATS_EVERY / (*tunnels + 1) as f32;
    run.eats_in = every;
    if let Some(stove) = run.belonging(stove) {
        cues.write(CueAt {
            cue: Cue::FireOut,
            tile: stove.tile(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Belonging;

    const NOBODY: fn(Vec2) -> bool = |_| false;

    fn furnished(seed: u64, players: usize) -> Run {
        let mut run = Run::new(seed, players);
        run.trips = 2;
        run.coal = 20;
        run.intruder = Some(Intruder::Aboard);
        for (kind, x, y) in [
            (Kind::Stool, 2, 4),
            (Kind::Cactus, 0, 6),
            (Kind::Bunk, 3, 4),
        ] {
            run.settle(kind, Place::new(x, y), 0);
        }
        run
    }

    #[test]
    fn the_first_one_is_different_from_run_to_run() {
        let mut seen: Vec<Haunt> = Vec::new();
        for seed in 0..60 {
            let mut run = furnished(seed, 1);
            run.pass_tunnel(NOBODY);
            let haunt = run.haunt().expect("something happens");
            if !seen.iter().any(|other| other.is_like(haunt)) {
                seen.push(haunt);
            }
        }
        assert_eq!(seen.len(), 4, "{seen:?}");
    }

    #[test]
    fn the_next_one_does_something_else() {
        for seed in 0..40 {
            let mut run = furnished(seed, 1);
            run.pass_tunnel(NOBODY);
            let first = run.haunt().unwrap();
            run.drive_out();
            run.intruder = Some(Intruder::Aboard);
            run.pass_tunnel(NOBODY);
            assert!(!run.haunt().unwrap().is_like(first));
        }
    }

    #[test]
    fn left_alone_it_comes_out_at_the_third_tunnel() {
        for (players, expected) in [(1, false), (2, true)] {
            let mut run = furnished(3, players);
            for _ in 0..3 {
                assert!(!matches!(run.intruder, Some(Intruder::Loose { .. })));
                run.pass_tunnel(NOBODY);
            }
            assert!(matches!(
                run.intruder,
                Some(Intruder::Loose { in_a_coat, .. }) if in_a_coat == expected
            ));
        }
    }

    #[test]
    fn what_it_took_comes_back() {
        let mut run = furnished(1, 2);
        run.intruder = Some(Intruder::Posing {
            haunt: Haunt::Copy {
                of: 1,
                disguise: Disguise::Swap,
            },
            tunnels: 1,
            stolen: Stolen::default(),
        });
        assert_eq!(run.feed_intruder(), Stolen { coal: 4, wood: 0 });
        assert_eq!(run.coal, 16);
        run.drive_out();
        assert_eq!((run.coal, run.intruder), (21, None));
    }

    #[test]
    fn a_frozen_thing_thaws_beside_the_stove() {
        let mut run = furnished(1, 1);
        run.intruder = Some(Intruder::Posing {
            haunt: Haunt::Cold { thing: 2 },
            tunnels: 0,
            stolen: Stolen::default(),
        });
        assert!(run.is_cold_in(0) && !run.is_thawing());
        run.belonging_mut(2).unwrap().place = Place::new(0, 1);
        assert!(run.is_thawing());
    }

    #[test]
    fn nothing_changes_where_somebody_would_see_it() {
        for seed in 0..20 {
            let mut run = furnished(seed, 1);
            run.pass_tunnel(|_| true);
            assert!(!matches!(
                run.haunt(),
                Some(Haunt::Copy { .. } | Haunt::Wall { .. })
            ));
            run.intruder = None;
            run.trips = 9;
            let before: Vec<Belonging> = run.belongings.clone();
            run.pass_tunnel(|_| true);
            assert_eq!(run.belongings, before);
        }
    }
}
