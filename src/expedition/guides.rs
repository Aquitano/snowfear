//! Open the brass drawer and something small climbs out to show you
//! the way home. These are lamps, never targets or collision bodies.
//! The route follows streets a *player* can walk, even for the flying ones.

use super::*;
use crate::{
    art::guides::REST,
    effects::{Particle, speck},
    lamps::{Soft, Spotlight},
};
use bevy::sprite::Anchor;

const LEAP: f32 = 0.6;
const LEAD: f32 = 4.1;
const DOOR: Vec2 = Vec2::new(5.5, crate::train::DOOR_Y);

#[derive(Component)]
pub(crate) struct Guide {
    who: usize,
    case: Vec2,
    age: f32,
    gait: f32,
    afterglow: f32,
    picture: Look,
    walk: Walk,
}

#[derive(Clone)]
struct Walk {
    stops: Vec<Vec2>,
    desk: Option<usize>,
    next: usize,
    at: Vec2,
    facing: Vec2,
    pause: f32,
    moving: bool,
}

impl Walk {
    fn plan(ground: &Ground, stop: Stop, from: Vec2) -> Option<Self> {
        let origin = from.floor().as_ivec2();
        let safe = |tile| ground.is_open(tile, false) && !ground.ice.contains(&tile);
        // Someone tucked up against a post can be standing on a
        // partially blocked tile. Start in the open beside them.
        let start = if safe(origin) {
            origin.as_vec2() + 0.5
        } else {
            (-1..=1)
                .flat_map(|x| (-1..=1).map(move |y| origin + IVec2::new(x, y)))
                .filter(|&tile| safe(tile))
                .map(|tile| tile.as_vec2() + 0.5)
                .filter(|&at| ground.is_clear(from, at))
                .min_by(|a, b| {
                    a.distance_squared(from)
                        .total_cmp(&b.distance_squared(from))
                })?
        };
        let office = districts::point(stop, b'}')? + Vec2::Y;
        let (stops, desk) = match (ground.trail(start, office), ground.trail(office, DOOR)) {
            (Some(mut out), Some(back)) => {
                let last = out.len() - 1;
                out.extend(back);
                (out, Some(last))
            }
            // Snow or a locked room can change the walk. Never point
            // through a wall just to visit the office.
            _ => (ground.trail(start, DOOR)?, None),
        };
        let facing = (stops[0] - start).normalize_or(Vec2::NEG_X);
        Some(Self {
            stops,
            desk,
            next: 0,
            at: start,
            facing,
            pause: 0.,
            moving: false,
        })
    }

    fn step(&mut self, ground: &Ground, friend: Option<Vec2>, dt: f32) {
        let Some(&next) = self.stops.get(self.next) else {
            self.moving = false;
            self.facing = Vec2::NEG_X;
            return;
        };
        self.pause = (self.pause - dt).max(0.);
        let Some(near) = friend else {
            self.moving = false;
            return;
        };
        let gap = self.at.distance(near);
        let limit = if self.moving { LEAD } else { LEAD - 1.4 };
        let can_see = gap < 1.85 || ground.is_clear(self.at, near);
        let ahead = near.distance(next) < self.at.distance(next) && gap < 7.;
        self.moving = (gap < limit || ahead) && can_see && self.pause == 0.;
        if self.moving {
            self.facing = (next - self.at).normalize_or(self.facing);
            let pace = if ahead {
                7.
            } else {
                ((LEAD - gap) * 3.9).clamp(0.65, 5.2)
            };
            self.at = self.at.move_towards(next, pace * dt);
            if self.at == next {
                if Some(self.next) == self.desk {
                    self.pause = 1.8;
                    self.moving = false;
                }
                self.next += 1;
            }
        } else if self.pause > 0. {
            self.facing = Vec2::NEG_Y;
        } else if gap > 1. {
            self.facing = (near - self.at).normalize_or(self.facing);
        }
    }
}

pub(super) fn send(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    stop: Stop,
    who: usize,
    case: Vec2,
    from: Vec2,
) {
    let Some(walk) = Walk::plan(ground, stop, from) else {
        return;
    };
    let land = stop.land();
    let picture = Look::Guide(land, 0, player::direction_index(walk.facing));
    commands.spawn((
        AtStop,
        Guide {
            who,
            case,
            age: 0.,
            gait: 0.,
            afterglow: 0.,
            picture,
            walk,
        },
        Pos::at(case, 16.),
        Layer::NearSide,
        Nudge(0.35),
        art.sprite(picture),
        Soft,
        Glow::new(light(land), 104., 1.45).halo(14., 0.44, height(land)),
        Spotlight::default(),
    ));
}

fn height(land: Land) -> f32 {
    match land {
        Land::Woods | Land::Works | Land::City => 12.,
        Land::Ice => 17.,
        Land::Waste | Land::Institute => 24.,
    }
}

fn light(land: Land) -> Vec3 {
    match land {
        // Warm light keeps the marten distinct from the glowing moss.
        Land::Woods => Vec3::new(1., 0.55, 0.22),
        Land::City => Vec3::new(1., 0.23, 0.6),
        _ => districts::colour(land),
    }
}

impl Guide {
    pub fn ahead(&self) -> &[Vec2] {
        &self.walk.stops[self.walk.next..]
    }

    fn advance(&mut self, ground: &Ground, land: Land, friend: Option<Vec2>, dt: f32) -> Pos {
        self.age += dt;
        self.afterglow -= dt;
        let mut up = 0.;
        let mut at = self.walk.at;
        if self.age < LEAP {
            let t = self.age / LEAP;
            at = self.case.lerp(at, t);
            up = (1. - t) * (16. + 48. * t);
        } else {
            self.walk.step(ground, friend, dt);
            at = self.walk.at;
        }
        let beats = match land {
            Land::Works => 8.,
            Land::Woods => 10.,
            Land::Waste | Land::Institute => 15.,
            Land::City => 9.,
            Land::Ice => 6.,
        };
        self.gait = (self.gait + beats * dt) % 4.;
        if matches!(land, Land::Ice | Land::Waste | Land::Institute) {
            up += 1.5 + 1.5 * (self.age * 4.).sin();
        }
        Pos::at(at, up)
    }

    fn look(&self, land: Land) -> Look {
        // Keep the propeller and the wings beating while hovering.
        let phase =
            if self.walk.moving || self.age < LEAP || matches!(land, Land::Waste | Land::Institute)
            {
                self.gait as u8
            } else {
                REST
            };
        Look::Guide(land, phase, player::direction_index(self.walk.facing))
    }

    // One beat behind the guide. Keep the particles close so the glow
    // of the route reads differently from fire or incoming shots.
    fn trail(&mut self, commands: &mut Commands, art: &Art, land: Land, pos: Pos) {
        if self.afterglow > 0. || !self.walk.moving {
            return;
        }
        let (delay, back, high, rise, gravity) = match land {
            Land::Works => (0.12, -0.38, 24., 22., 14.),
            Land::Woods => (0.2, 0.7, 4., 9., 29.),
            Land::Waste => (0.1, 0.85, 23., 2., 17.),
            Land::City => (0.075, 0.45, 6., 6., 24.),
            Land::Ice => (0.15, -0.25, 20., 25., 70.),
            Land::Institute => (0.105, 0.9, 22., -7., 8.),
        };
        self.afterglow = delay;
        let dir = self.walk.facing;
        let offset = dir.perp() * (self.age * 19.).sin() * 0.15;
        let tint = light(land).lerp(Vec3::ONE, 0.36);
        commands.spawn((
            speck(art, Color::srgb(tint.x, tint.y, tint.z), 1.7),
            Particle {
                drift: offset - dir * 0.3,
                rise,
                gravity,
                left: 0.42,
            },
            Pos::at(pos.tile - dir * back + offset, pos.height + high),
            Layer::NearSide,
        ));
    }
}

pub fn show(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<Run>,
    art: Res<Art>,
    ground: Res<Ground>,
    people: Query<(&Player, &Pos), Without<Guide>>,
    mut guides: Query<(
        &mut Guide,
        &mut Pos,
        &mut Sprite,
        &mut Anchor,
        &mut Glow,
        &mut Spotlight,
    )>,
) {
    if guides.is_empty() {
        return;
    }
    let Some(stop) = district(&run) else { return };
    let land = stop.land();
    for (mut guide, mut pos, mut sprite, mut anchor, mut glow, mut beam) in &mut guides {
        let friend = people
            .iter()
            .filter(|(p, _)| {
                !p.aboard
                    && run
                        .person(p.who)
                        .is_some_and(|person| person.fallen.is_none())
            })
            .min_by_key(|(p, _)| (p.who != guide.who, p.who))
            .map(|(_, at)| at.tile);
        *pos = guide.advance(&ground, land, friend, time.delta_secs());
        let next = guide.look(land);
        if guide.picture != next {
            art.repaint(next, Color::WHITE, &mut sprite, &mut anchor);
            guide.picture = next;
        }
        guide.trail(&mut commands, &art, land, *pos);
        let waiting = !guide.walk.moving;
        glow.power = if waiting {
            1.6 + 0.26 * (guide.age * 3.).sin()
        } else {
            1.45
        };
        let ahead = if waiting { 21. } else { 38. };
        beam.axis = (guide.walk.facing * ahead).extend(-height(land) - pos.height);
        beam.radius = 24.;
    }
}

#[cfg(test)]
impl Guide {
    pub(crate) fn check_route(&self, ground: &Ground, stop: Stop) {
        let path = &self.walk;
        let desk = path
            .desk
            .unwrap_or_else(|| panic!("no freight stop in {stop:?}"));
        assert_eq!(
            path.stops[desk],
            districts::point(stop, b'}').unwrap() + Vec2::Y
        );
        assert_eq!(path.stops.last(), Some(&DOOR));
        let reachable = within_reach(DOOR.floor().as_ivec2(), |p| ground.is_open(p, false));
        for x in -1..=1 {
            for y in -1..=1 {
                let by = self.case + Vec2::new(x as f32, y as f32);
                if !reachable.contains(&by.floor().as_ivec2()) {
                    continue;
                }
                let alternative = Walk::plan(ground, stop, by);
                assert!(
                    alternative.is_some_and(|w| w.desk.is_some()),
                    "approach {by:?} at {stop:?}"
                );
            }
        }
        let mut walk = path.clone();
        let mut waited = false;
        // The guide waits if the opener stops to collect the loose supplies.
        for _ in 0..180 {
            walk.step(ground, Some(path.at), 1. / 30.);
        }
        assert!(
            !walk.moving && walk.at.distance(path.at) <= LEAD + 0.2,
            "{stop:?}"
        );
        // Follow at walking pace after the guide has waited, including
        // places where a wall hid the last step around a corner.
        let mut friend = path.at;
        for _ in 0..2400 {
            let at = walk.at;
            walk.step(ground, Some(friend), 1. / 30.);
            if friend.distance(walk.at) > 1.3 {
                let toward = ground.way(friend, walk.at, false).unwrap();
                friend = ground.walk(friend, toward.clamp_length_max(3.65 / 30.), false);
            }
            assert!(
                walk.at.distance(friend) < LEAD + 0.6,
                "lost guide at {at:?} from {friend:?} at {stop:?}"
            );
            assert_eq!(
                ground.walk(at, walk.at - at, false),
                walk.at,
                "corner at {at:?} in {stop:?}"
            );
            if walk.pause > 0. {
                assert_eq!(walk.at, path.stops[desk]);
                waited = true;
            }
            if walk.next == walk.stops.len() {
                break;
            }
        }
        assert!(
            waited,
            "{stop:?} stalled at {:?}, player at {friend:?}",
            walk.at
        );
        assert_eq!(walk.at, DOOR, "{stop:?}");
    }
}

pub fn directions(land: Land) -> &'static str {
    match land {
        Land::Woods => "Follow the marten back to the train.",
        Land::Works => "Follow the little engine to the train.",
        Land::Waste => "Follow the mail plane to the train.",
        Land::City => "Follow the neon hare to the train.",
        Land::Ice => "Follow the whale calf to the train.",
        Land::Institute => "Follow the dragonfly to the train.",
    }
}
