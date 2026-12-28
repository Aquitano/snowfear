//! What people have earned and wear over their clothes, painted for each of them in `assets/figures/wears`.
//! Only what somebody really wears is cut out of its sheet, once it is first seen.

use bevy::{platform::collections::HashMap, prelude::*};
use serde::Deserialize;

use super::{
    Picture, drawn,
    figures::{Legs, Pose, Stands, cut, decode, layout, name_of, row},
    file,
    raster::{Shell, upright},
};
use crate::{trophies::Wear, wardrobe::Skin};

/// Name and content of everything in `assets/figures/wears`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/wears.rs"));

const DEAD: &str = "dead";

#[derive(Deserialize)]
struct Notes {
    /// The first row of what hangs behind the legs.
    behind: usize,
    /// The names of the columns.
    frames: Frames,
    cloths: HashMap<String, Cloth>,
    /// The file for each wear and person.
    sheets: HashMap<String, HashMap<String, String>>,
}

#[derive(Deserialize)]
struct Frames {
    capes: Vec<String>,
    hats: Vec<String>,
}

/// A cape spread out flat, its outside and beside that its inside.
#[derive(Deserialize, Clone)]
struct Cloth {
    picture: String,
    /// How far it goes round the neck from the middle of the back, in radians, and how much wider it is at
    /// the hem, in pixels.
    round: f32,
    flares: f32,
}

/// Which part of it: what hangs behind the legs, or what lies over the body.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Hangs {
    Behind,
    Over,
}

/// How whoever wears it holds themselves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Held {
    pub pose: Pose,
    pub legs: Legs,
    pub is_dead: bool,
    pub direction: u8,
}

impl Held {
    /// What the frame for it is called. If there is none in which the hem swings, the second will do.
    fn frames(self) -> [String; 2] {
        let pose = match self.pose {
            _ if self.is_dead => return [DEAD.into(), DEAD.into()],
            // The arms are the same, and one breathes nowhere but at rest.
            Pose::Breathing if self.legs != Legs::Stand => Pose::Idle,
            pose => pose,
        };
        let swings = match (pose, self.legs) {
            (_, Legs::Stand) => pose.name().into(),
            (_, Legs::Dash) => format!("{}_dash", pose.name()),
            (Pose::Idle, Legs::Walk(step)) => Pose::Swings(step).name().into(),
            // Every second step is drawn.
            (_, Legs::Walk(step)) => format!("{}_walk_{}", pose.name(), step / 2 * 2 + 1),
        };
        [swings, pose.name().into()]
    }
}

type Seen = (Skin, Wear, Hangs, Held);

/// Pictures of all of it, as far as somebody has needed them.
#[derive(Resource, Default)]
pub struct Closet {
    /// With the size of a cell and where the feet are in it.
    notes: Option<(Notes, [u32; 2], Vec2)>,
    is_read: bool,
    /// Nothing for what cannot be read.
    sheets: HashMap<(Skin, Wear), Option<Image>>,
    /// Nothing where one sees nothing of it.
    pictures: HashMap<Seen, Option<Picture>>,
}

impl Closet {
    pub fn picture(&mut self, seen: Seen, images: &mut Assets<Image>) -> Option<&Picture> {
        if !self.pictures.contains_key(&seen) {
            let picture = self.cut(seen).map(|cut| drawn(cut, images));
            self.pictures.insert(seen, picture);
        }
        self.pictures[&seen].as_ref()
    }

    /// Whoever still wears something keeps the picture of it.
    pub fn empty(&mut self) {
        self.sheets.clear();
        self.pictures.clear();
    }

    fn cut(&mut self, (skin, wear, hangs, held): Seen) -> Option<(Image, Vec2)> {
        if !self.is_read {
            self.is_read = true;
            self.notes = super::notes(FILES, "wears.json")
                .zip(layout())
                .map(|(notes, (cell, feet))| (notes, cell, feet));
        }
        let &(ref notes, cell, feet) = self.notes.as_ref()?;
        let names = held.frames();
        let columns = match wear {
            Wear::Cape(_) => &notes.frames.capes,
            Wear::Hat(_) => &notes.frames.hats,
        };
        let column = names
            .iter()
            .find_map(|name| columns.iter().position(|other| other == name))?;
        let (row, mirrored) = row(held.direction);
        let row = if held.is_dead { 0 } else { row };
        let row = match hangs {
            Hangs::Over => row,
            Hangs::Behind => notes.behind + row,
        };
        let name = notes.sheets.get(wear.key())?.get(&name_of(skin))?;
        let sheet = self.sheets.entry((skin, wear));
        let sheet = sheet.or_insert_with(|| file(FILES, name).and_then(decode));
        let sheet = sheet.as_ref()?;
        // From behind nothing hangs behind the legs, and nothing on a head ever does, so there is no such row.
        if (row as u32 + 1) * cell[1] > sheet.height() {
            return None;
        }
        let stands = match held.is_dead {
            true => Stands::Lies,
            false => Stands::Upright,
        };
        let at = UVec2::new(column as u32, row as u32);
        let (image, origin) = cut(sheet, cell, at, mirrored, feet, stands);
        let is_painted = (image.data.as_ref()?.as_chunks::<4>().0.iter()).any(|it| it[3] > 0);
        is_painted.then_some((image, origin))
    }
}

/// Along the cloth, from the neck to the hem.
const ALONG: [f32; 5] = [0.0, 0.09, 0.22, 0.5, 1.0];
const ACROSS: usize = 24;

/// The cape for the view through one's own eyes, around the place where it is tied: the middle of the neck.
pub fn cape(skin: Skin, wear: Wear) -> Option<Shell> {
    // How much farther than a coat reaches what they have on their backs.
    let deep = match skin {
        Skin::Hiker => 4.6,
        Skin::Diver => 4.0,
        Skin::Hunter => 1.6,
        Skin::Lineman => 0.8,
        _ => 0.0,
    };
    let notes: Notes = super::notes(FILES, "wears.json")?;
    let cloth = notes.cloths.get(wear.key())?;
    let picture = file(FILES, &cloth.picture).and_then(decode)?;
    let hem = 2.4 - picture.height() as f32 * 0.86;
    let place = |angle: f32, row: usize| {
        let out = cloth.flares * ALONG[row].powi(2);
        let aside = [4.6, 9.4, 12.9, 13.8, 13.8][row] + out;
        let behind = [5.4, 7.8, 9.0, 9.4, 9.6][row] + out + deep * [0.0, 0.7, 1.0, 1.0, 0.9][row];
        let before = [5.2, 7.4, 8.8, 9.4, 9.6][row] + out;
        let at_back = [2.4, 0.8, -4.0, -12.0, hem][row];
        let at_side = [2.6, 2.0, -2.6, -11.0, hem][row];
        let at_front = [-0.6, -1.6, -4.0, -12.0, hem][row];
        let (sin, cos) = angle.sin_cos();
        let (deep, end) = if cos > 0.0 {
            (behind, at_back)
        } else {
            (before, at_front)
        };
        let up = at_side * sin * sin + end * cos * cos;
        upright(Vec3::new(-deep * cos, aside * sin, up))
    };
    Some(Shell::cloth(
        &picture,
        ACROSS,
        ALONG.len() - 1,
        |column, row| {
            let share = column as f32 / ACROSS as f32 * 2.0 - 1.0;
            (place(share * cloth.round, row), ALONG[row])
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{bodies::hats::hat, figures::people};

    #[test]
    fn everybody_has_everything_from_every_side_and_in_every_pose() {
        let mut closet = Closet::default();
        for (skin, wear) in people()
            .into_iter()
            .flat_map(|skin| Wear::all().map(move |wear| (skin, wear)))
        {
            let least = match wear {
                Wear::Cape(_) => 120,
                // An arm before the face hides most of what is on the ears.
                Wear::Hat(_) => 12,
            };
            let from_close_by = match wear {
                Wear::Cape(_) => cape(skin, wear),
                Wear::Hat(achievement) => hat(skin, achievement).map(|it| it.shell()),
            };
            assert!(from_close_by.is_some_and(|it| it.places.len() > 50));
            for (pose, legs) in Pose::all().map(|pose| (pose, Legs::Stand)).chain([
                (Pose::LongGun, Legs::Walk(7)),
                (Pose::Pistol, Legs::Walk(2)),
                (Pose::Idle, Legs::Dash),
            ]) {
                for direction in 0..8 {
                    let held = Held {
                        pose,
                        legs,
                        is_dead: false,
                        direction,
                    };
                    // More than its clasp can be seen, whatever the arms do.
                    let area: usize = [Hangs::Behind, Hangs::Over]
                        .into_iter()
                        .filter_map(|hangs| closet.cut((skin, wear, hangs, held)))
                        .map(|(image, _)| {
                            let pixels = image.data.unwrap();
                            pixels
                                .as_chunks::<4>()
                                .0
                                .iter()
                                .filter(|it| it[3] > 0)
                                .count()
                        })
                        .sum();
                    assert!(area > least, "{skin:?} {wear:?} {held:?}: {area}");
                }
            }
        }
    }
}
