//! Finds out what lies in the middle of the picture, and says it in the language of the flat one.

use bevy::prelude::*;

use super::{Eyes, Gaze, in_space, is_out_there, stage::Stage};
use crate::{
    art::models::FLOOR,
    ground::{Ground, Side},
    interact::REACH,
    iso::{Pos, project},
    menu::Menu,
    mouse::{CHEST, Cursor, SHOWS_WITHIN, Things, means, what_is_at},
    own::Own,
    run::Screen,
    strangers::Stranger,
    view::Outlook,
};

/// A line from the camera through the middle of the picture, in tiles with y up.
#[derive(Clone, Copy)]
struct Line {
    from: Vec3,
    way: Vec3,
}

impl Line {
    /// How far along the line it comes closest to a rod, and how far away that still is.
    fn passes(&self, low: Vec3, high: Vec3) -> (f32, f32) {
        let rod = high - low;
        let offset = self.from - low;
        let (a, b, c) = (rod.length_squared(), rod.dot(self.way), offset.dot(rod));
        let d = offset.dot(self.way);
        let on_rod = match a - b * b {
            ..1e-5 => 0.5,
            wide => ((c - b * d) / wide).clamp(0.0, 1.0),
        };
        let along = (on_rod * b - d).max(0.0);
        let gap = (self.from + self.way * along).distance(low + rod * on_rod);
        (along, gap)
    }

    /// How far away a box begins, if the line meets it.
    fn meets(&self, min: Vec3, max: Vec3) -> Option<f32> {
        let to_min = (min - self.from) / self.way;
        let to_max = (max - self.from) / self.way;
        let enters = to_min.min(to_max).max_element();
        let leaves = to_min.max(to_max).min_element();
        (enters <= leaves && leaves > 0.0).then_some(enters.max(0.0))
    }

    /// How far away the line meets a triangle.
    fn pierces(&self, [a, b, c]: [Vec3; 3]) -> Option<f32> {
        let (ab, ac) = (b - a, c - a);
        let across = self.way.cross(ac);
        let size = ab.dot(across);
        if size.abs() < 1e-9 {
            return None;
        }
        let offset = self.from - a;
        let turned = offset.cross(ab);
        let (u, v) = (offset.dot(across) / size, self.way.dot(turned) / size);
        let along = ac.dot(turned) / size;
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && along > 0.0).then_some(along)
    }

    /// How far away a thing is, whether the line meets it or only goes right past it. Says whether it is
    /// only that. Boxes alone would not do, for things that stick out cover what hangs beside them.
    fn finds(
        &self,
        (min, max): (Vec3, Vec3),
        sides: &[[Vec3; 3]],
        at: Vec3,
    ) -> Option<(bool, f32)> {
        let near = self.meets(at + min - BESIDE, at + max + BESIDE)?;
        let from_there = Self {
            from: self.from - at,
            ..*self
        };
        let on_it = sides.iter().filter_map(|side| from_there.pierces(*side));
        let on_it = on_it.min_by(f32::total_cmp);
        Some(on_it.map_or((true, near), |along| (false, along)))
    }

    /// Where it comes down to a height.
    fn lands(&self, height: f32) -> Option<f32> {
        let along = (height - self.from.y) / self.way.y;
        (along > 0.0 && along.is_finite()).then_some(along)
    }
}

/// Shots at nothing go to a place this far away.
const FAR: f32 = 14.0;
/// How far from its middle a line still means a body, for each tile of its girth, and how much more for
/// each tile that it is away.
const MEANS_A_BODY: f32 = 0.62;
const HELPS: f32 = 0.018;
/// Small things are hard to meet otherwise.
const BESIDE: f32 = 0.14;

pub fn aim(
    eyes: Res<Eyes>,
    (screen, menu, outlook): (Res<State<Screen>>, Res<Menu>, Res<Outlook>),
    own: Res<Own>,
    ground: Res<Ground>,
    stage: Res<Stage>,
    images: Res<Assets<Image>>,
    gaze: Res<Gaze>,
    strangers: Query<(&Stranger, &Pos)>,
    things: Things,
    mut cursor: ResMut<Cursor>,
) {
    if *eyes == Eyes::Above {
        return;
    }
    if !is_out_there(&screen, &menu, &outlook) {
        *cursor = Cursor(None);
        return;
    }
    let line = Line {
        from: gaze.eyes,
        way: gaze.ahead(),
    };
    let floor = match ground.side(own.player.aboard) {
        Side::Snow => 0.0,
        Side::Train | Side::Deck => FLOOR,
    };

    if own.player.placing.is_some() {
        let along = line.lands(floor / 16.0).unwrap_or(FAR);
        let at = line.from + line.way * along.min(6.0);
        *cursor = Cursor::at(project(at.xz(), floor));
        return;
    }

    let body = strangers
        .iter()
        .filter(|(other, _)| other.can_be_hurt())
        .filter_map(|(other, there)| {
            let low = in_space(there.tile, there.height + 4.0);
            let high = in_space(there.tile, there.height + other.chest() * 1.8);
            let (along, gap) = line.passes(low, high);
            let allowed = other.girth() * MEANS_A_BODY + along * HELPS;
            let is_met = gap < allowed && along < FAR * 1.6;
            (is_met && ground.is_clear(own.tile, there.tile)).then_some((along, other, there))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, other, there)) = body {
        *cursor = Cursor::at(project(there.tile, there.height + other.chest()));
        return;
    }

    // Now the crosshair is on nobody. But the pointer also means whoever is close to it on the flat picture,
    // and that can be somebody behind the player.
    let snaps = |at: Vec2| {
        let mut near = strangers
            .iter()
            .filter(|(other, there)| means(at, other, there).is_some());
        near.any(|(_, there)| ground.is_clear(own.tile, there.tile))
    };

    let near = things
        .iter()
        .filter(|(.., pos, action)| {
            // What can only be broken is shown from farther away.
            let within = if action.is_some() {
                REACH + 2.0
            } else {
                SHOWS_WITHIN
            };
            pos.tile.distance(own.tile) < within
        })
        .filter_map(|(entity, sprite, .., pos, _)| {
            let solid = stage.solid_on(sprite)?;
            let (is_beside, along) = line.finds(
                solid.aim_bounds,
                &solid.sides,
                in_space(pos.tile, pos.height),
            )?;
            Some((is_beside, along, entity, pos))
        })
        // The switches hang so close to each other that one of them always is beside the next.
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let open = open_aim(&line, floor);
    if let Some((_, along, entity, pos)) = near
        && along < (open - line.from).length() + 0.6
    {
        // On the flat picture something else may be in front of it, so this looks for a place where it is
        // the first thing under the pointer.
        let mut places = [9.0, 5.0, 14.0, 20.0, 28.0, 38.0]
            .map(|up| project(pos.tile, pos.height + up))
            .to_vec();
        places.retain(|at| what_is_at(&images, &things, *at).first() == Some(&entity));
        let free = places.iter().find(|at| !snaps(**at));
        let place = free.or(places.first()).copied();
        let place = place.unwrap_or(project(pos.tile, pos.height + CHEST * 0.5));
        *cursor = Cursor::at(place);
        return;
    }
    // Farther on in the same direction it is the same shot.
    let ahead = line.way.xz().normalize_or_zero();
    let mut places = (0..=28).map(|step| {
        let at = open.xz() + ahead * step as f32 * 0.5;
        project(at, floor + CHEST * 0.5)
    });
    let nearest = project(open.xz(), floor + CHEST * 0.5);
    *cursor = Cursor::at(places.find(|at| !snaps(*at)).unwrap_or(nearest));
}

/// The place that a shot goes to if nothing is there: on the floor, or far away.
fn open_aim(line: &Line, floor: f32) -> Vec3 {
    let along = line.lands((floor + CHEST * 0.5) / 16.0).unwrap_or(FAR);
    line.from + line.way * along.clamp(0.6, FAR)
}

#[cfg(test)]
mod tests {
    use super::super::{
        HEAD,
        stage::{bounds, sides},
    };
    use super::*;
    use crate::{
        art::shells::shell_of,
        interact::Action,
        strangers::{Breed, new_stranger},
        train::FIXTURES,
    };

    /// The regulator beside them sticks out farther, and the route table stands below them.
    #[test]
    fn every_switch_of_the_board_can_be_met() {
        let from = in_space(Vec2::new(2.5, 1.4), FLOOR) + Vec3::Y * HEAD;
        for car in 1..4 {
            let switch = FIXTURES
                .iter()
                .find(|it| it.action == Some(Action::Switch(car)));
            let at = switch.unwrap().at;
            let middle = in_space(at.tile + Vec2::Y * 0.12, at.height + 30.0);
            let line = Line {
                from,
                way: (middle - from).normalize(),
            };
            let near = FIXTURES
                .iter()
                .filter(|it| it.car == 0)
                .filter_map(|it| {
                    let shell = shell_of(it.look)?;
                    let sides = sides(&shell.places, &shell.indices);
                    let at = in_space(it.at.tile, it.at.height);
                    Some((line.finds(bounds(&shell.places), &sides, at)?, it.action))
                })
                .min_by(|a, b| a.0.0.cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)));
            assert_eq!(near.unwrap().1, Some(Action::Switch(car)));
        }
    }

    /// Whether the rules take the pointer for a creature this far ahead of somebody who looks so far up.
    fn means_somebody(ahead: f32, pitch: f32) -> bool {
        let mut app = App::new();
        let tile = Vec2::new(20.0, 20.0);
        let there = Pos::new(tile.x, tile.y - ahead, 0.0);
        app.insert_resource(Eyes::Own)
            .insert_resource(State::new(Screen::Playing))
            .insert_resource(Own { tile, ..default() })
            .insert_resource(Gaze {
                yaw: 0.0,
                pitch,
                eyes: in_space(tile, 0.0) + Vec3::Y * super::super::HEAD,
                ..default()
            })
            .init_resource::<Menu>()
            .init_resource::<Outlook>()
            .init_resource::<Ground>()
            .init_resource::<Stage>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Cursor>()
            .add_systems(Update, aim);
        app.world_mut()
            .spawn((new_stranger(Breed::Walker, false), there));
        app.update();
        let at = app.world().resource::<Cursor>().place().unwrap();
        means(at, &new_stranger(Breed::Walker, false), &there).is_some()
    }

    #[test]
    fn only_somebody_under_the_crosshair_is_meant() {
        assert!(means_somebody(3.0, -0.3), "right ahead");
        for behind in [0.4, 0.7, 1.0, 1.5] {
            for pitch in [-1.4, -1.2, -0.9] {
                assert!(!means_somebody(-behind, pitch), "{behind} behind, {pitch}");
            }
        }
    }

    #[test]
    fn a_line_finds_rods_boxes_and_the_floor() {
        let line = Line {
            from: Vec3::new(0.0, 2.0, 0.0),
            way: Vec3::new(1.0, -0.2, 0.0).normalize(),
        };
        let (along, gap) = line.passes(Vec3::new(5.0, 0.0, 0.5), Vec3::new(5.0, 3.0, 0.5));
        assert!(
            (gap - 0.5).abs() < 0.01 && (along - 5.1).abs() < 0.05,
            "{along} {gap}"
        );
        let hit = line.meets(Vec3::new(4.0, 0.0, -1.0), Vec3::new(6.0, 3.0, 1.0));
        assert!(hit.is_some_and(|along| (along - 4.08).abs() < 0.01));
        assert!(
            line.meets(Vec3::new(4.0, 0.0, 1.0), Vec3::new(6.0, 3.0, 2.0))
                .is_none()
        );
        let along = line.lands(0.0).unwrap();
        assert!((line.from + line.way * along).y.abs() < 1e-4);
        assert!(line.lands(3.0).is_none(), "it goes down");
    }
}
