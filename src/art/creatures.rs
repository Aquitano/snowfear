//! What comes at the player, from `assets/figures/strangers`: creatures with a sheet each, and people
//! whose sheets have been turned into something that only looks like them.

use bevy::{platform::collections::HashMap, prelude::*};
use serde::Deserialize;

use super::{
    Look,
    figures::{ROWS, Stands, cut, decode, row},
    file,
    raster::{COLUMN, Column, Footprint, Model, add_stretch},
};

/// Name and content of everything in `assets/figures/strangers`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/strangers.rs"));

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Creature {
    Walker,
    Crawler,
    Shooter,
    Brute,
    /// At a window of the train. It has no body.
    Face,
    /// The pieces that fly off, one in each frame.
    Remains,
    /// Alive, in a cage.
    Passenger,
    // The ones that only live in one land.
    Listener,
    Burrower,
    Subject,
    Stalker,
    Stoker,
    Drifter,
    // The bosses.
    Smelter,
    Sawyer,
    Stargazer,
    Icebound,
    Drowned,
    Tenant,
    Maw,
    Specimen,
    /// What splits off it.
    Copied,
}

impl Creature {
    pub fn is_a_boss(self) -> bool {
        use Creature::*;
        matches!(
            self,
            Smelter | Sawyer | Stargazer | Icebound | Drowned | Tenant | Maw | Specimen
        )
    }
}

/// What has taken the place of somebody.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Guise {
    Double,
    Driver,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    #[default]
    Idle,
    Walk,
    Waiting,
    Wind,
    Attack,
    Rush,
    Leap,
    Hit,
    Reel,
    Die,
    Dead,
    Knock,
    /// On the back of somebody, and cut where they are in front of it.
    Cling,
}

#[derive(Deserialize)]
struct Notes {
    creatures: HashMap<Creature, CreatureNotes>,
    guises: HashMap<Guise, GuiseNotes>,
}

/// Everything in pixels of the sheet.
#[derive(Deserialize)]
struct CreatureNotes {
    sheet: String,
    cell: [u32; 2],
    feet: [f32; 2],
    /// Its rows from the top down.
    directions: Vec<String>,
    /// Tiles in which it goes once through all frames of its walk.
    tiles_per_walk: f32,
    frames: HashMap<Act, Frames>,
    #[serde(default)]
    muzzle: HashMap<String, [f32; 2]>,
}

#[derive(Deserialize)]
struct GuiseNotes {
    sheets: HashMap<String, String>,
}

#[derive(Deserialize, Clone, Copy)]
struct Frames {
    first: u8,
    count: u8,
    /// How long each of them is shown.
    #[serde(default)]
    seconds: f32,
    #[serde(default)]
    loops: bool,
}

/// What `strangers.json` says about the frames of each creature.
#[derive(Resource, Default)]
pub struct Creatures {
    acts: HashMap<(Creature, Act), Frames>,
    tiles_per_walk: HashMap<Creature, f32>,
    /// In pixels of the world from the feet, x to the right and y up.
    muzzles: HashMap<(Creature, u8), Vec2>,
}

impl Creatures {
    /// The frame after so many seconds of an act, or after so many tiles of a walk.
    pub fn frame(&self, who: Creature, act: Act, seconds: f32, tiles: f32) -> u8 {
        let acts = [act, Act::Idle].map(|act| self.acts.get(&(who, act)));
        let Some(frames) = acts.into_iter().flatten().next() else {
            return 0;
        };
        let count = f32::from(frames.count);
        let gone = match act {
            Act::Walk => tiles / self.tiles_per_walk[&who] * count,
            _ if frames.seconds > 0.0 => seconds / frames.seconds,
            _ => 0.0,
        };
        let index = if frames.loops {
            gone.rem_euclid(count)
        } else {
            gone
        };
        frames.first + (index as u8).min(frames.count - 1)
    }

    /// The act that a frame belongs to, and how far through it is, 0 to 1.
    pub fn act_of(&self, who: Creature, frame: u8) -> (Act, f32) {
        let mut acts = self.acts.iter().filter(|((it, _), _)| *it == who);
        let found = acts.find(|(_, it)| (it.first..it.first + it.count).contains(&frame));
        found.map_or((Act::Idle, 0.0), |((_, act), it)| {
            (*act, f32::from(frame - it.first) / f32::from(it.count))
        })
    }

    /// How long all frames of an act take together.
    pub fn seconds(&self, who: Creature, act: Act) -> f32 {
        let frames = self.acts.get(&(who, act));
        frames.map_or(0.0, |frames| frames.seconds * f32::from(frames.count))
    }

    pub fn muzzle(&self, who: Creature, direction: u8) -> Option<Vec2> {
        self.muzzles.get(&(who, direction)).copied()
    }
}

fn notes() -> Option<Notes> {
    super::notes(FILES, "strangers.json")
}

/// The sheet of what has taken the place of a person, laid out like that of the person.
pub(super) fn sheet_of(guise: Guise, person: &str) -> Option<&'static [u8]> {
    file(FILES, notes()?.guises.get(&guise)?.sheets.get(person)?)
}

pub fn read_creatures() -> Creatures {
    let mut creatures = Creatures::default();
    let Some(notes) = notes() else {
        return creatures;
    };
    for (&who, about) in &notes.creatures {
        creatures.tiles_per_walk.insert(who, about.tiles_per_walk);
        for (&act, &frames) in &about.frames {
            creatures.acts.insert((who, act), frames);
        }
        for direction in 0..8 {
            let (row, is_mirrored) = row(direction);
            if let Some([x, y]) = about.muzzle.get(ROWS[row]) {
                let side = if is_mirrored { -1.0 } else { 1.0 };
                let muzzle = Vec2::new((x - about.feet[0]) * side, about.feet[1] - y);
                creatures.muzzles.insert((who, direction), muzzle);
            }
        }
    }
    creatures
}

/// Who stands in the ice of the last car, turned towards the one who looks.
pub const FROZEN: Look = Look::Creature {
    who: Creature::Brute,
    frame: 0,
    direction: 1,
};

/// One frame in one of the eight directions.
pub struct Cut {
    pub who: Creature,
    pub frame: u8,
    pub direction: u8,
    /// And where it stands, in pixels of the picture.
    pub picture: (Image, Vec2),
    pub footprint: Option<Footprint>,
}

impl Cut {
    pub fn look(&self) -> Look {
        Look::Creature {
            who: self.who,
            frame: self.frame,
            direction: self.direction,
        }
    }
}

/// Every frame of every creature. What has only been drawn from one side has the directions 0 and 2.
pub fn cut_all() -> impl Iterator<Item = Cut> {
    let creatures = notes().into_iter().flat_map(|notes| notes.creatures);
    creatures.flat_map(move |(who, about)| {
        let sheet = file(FILES, &about.sheet).and_then(decode);
        let mut cuts = Vec::new();
        for (&act, frames) in &about.frames {
            for (index, direction) in
                (0..frames.count).flat_map(|index| (0..8).map(move |way| (index, way)))
            {
                let (row, mirrored) = row(direction);
                let row = about.directions.iter().position(|name| name == ROWS[row]);
                let is_flat = act == Act::Dead || act == Act::Die && index + 1 == frames.count;
                let stands = match who {
                    Creature::Face => Stands::AlongTheWall,
                    Creature::Remains => Stands::Lies,
                    _ if is_flat => Stands::Lies,
                    _ => Stands::Upright,
                };
                let (Some(sheet), Some(row)) = (&sheet, row) else {
                    continue;
                };
                let frame = frames.first + index;
                let at = UVec2::new(u32::from(frame), row as u32);
                let feet = about.feet.into();
                let picture = cut(sheet, about.cell, at, mirrored, feet, stands);
                cuts.push(Cut {
                    who,
                    frame,
                    direction,
                    footprint: match (who, stands) {
                        // Too small to throw a shadow.
                        (Creature::Remains, _) => None,
                        (_, Stands::Upright) => Some(outline_from_above(&picture)),
                        _ => Some(lying()),
                    },
                    picture,
                });
            }
        }
        cuts
    })
}

/// The pictures that `cut_all` makes.
pub fn how_many() -> usize {
    let creatures = notes().into_iter().flat_map(|notes| notes.creatures);
    let frames = creatures.flat_map(|(_, about)| about.frames.into_values());
    frames.map(|frames| usize::from(frames.count) * 8).sum()
}

/// Half the thickness of a body, in pixels of model space.
const HALF_THICK: f32 = 4.0;

/// A board across the view with the outline of the picture, as thick as a body.
fn outline_from_above((image, feet): &(Image, Vec2)) -> Footprint {
    let size = image.size();
    let texels = image.data.as_deref().unwrap_or_default();
    let is_painted = |x: u32, y: u32| texels[((y * size.x + x) * 4 + 3) as usize] > 0;
    // One column of the map is four pixels wide on the screen.
    let half = COLUMN;
    let stretches = |on_screen: f32| {
        let mut solid = [[0; 2]; 2];
        let middle = feet.x + on_screen;
        let from = (middle - half).max(0.0) as u32;
        let to = ((middle + half).max(0.0) as u32).min(size.x);
        for x in from..to {
            let mut y = 0;
            while y < size.y {
                let top = y;
                while y < size.y && is_painted(x, y) {
                    y += 1;
                }
                let up = |y: u32| (feet.y - y as f32).max(0.0) as u8;
                if y > top {
                    add_stretch(&mut solid, [up(y), up(top)]);
                }
                y += 1;
            }
        }
        solid
    };
    let reach = feet.x.max(size.x as f32 - feet.x);
    let side = ((reach / 2.0 + HALF_THICK) / COLUMN).ceil() as i32;
    let along: Vec<_> = (-side * 2..side * 2)
        .map(|step| stretches(step as f32 * COLUMN))
        .collect();
    let columns = (-side..side)
        .flat_map(|y| (-side..side).map(move |x| IVec2::new(x, y)))
        .map(|cell| {
            let middle = cell.as_vec2() * COLUMN + COLUMN / 2.0;
            let is_on_it = middle.element_sum().abs() < HALF_THICK * std::f32::consts::SQRT_2;
            let step = (cell.x - cell.y + side * 2) as usize;
            Column {
                solid: if is_on_it { along[step] } else { default() },
                ..default()
            }
        })
        .collect();
    Footprint {
        corner: IVec2::splat(-side),
        size: IVec2::splat(side * 2),
        columns,
    }
}

/// Only the dark under somebody who lies there.
pub fn lying() -> Footprint {
    Model::new().shadow([0.0, 0.0], [13.0, 13.0]).footprint()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_the_game_shows_of_them_has_been_painted() {
        let creatures = read_creatures();
        let usual = [
            Act::Idle,
            Act::Walk,
            Act::Wind,
            Act::Attack,
            Act::Leap,
            Act::Hit,
            Act::Reel,
            Act::Die,
            Act::Dead,
        ];
        let more = [
            (Creature::Walker, Act::Waiting),
            (Creature::Brute, Act::Rush),
            (Creature::Crawler, Act::Cling),
            (Creature::Smelter, Act::Rush),
            (Creature::Face, Act::Idle),
            (Creature::Face, Act::Knock),
            (Creature::Face, Act::Hit),
            (Creature::Remains, Act::Idle),
            (Creature::Passenger, Act::Idle),
        ];
        use Creature::*;
        let whole = [
            Walker, Crawler, Shooter, Brute, Listener, Burrower, Subject, Stalker, Stoker, Drifter,
            Smelter, Sawyer, Stargazer, Icebound, Drowned, Tenant, Maw, Specimen, Copied,
        ];
        let acts = whole.iter().flat_map(|who| usual.map(|act| (*who, act)));
        for act in acts.chain(more) {
            assert!(creatures.acts.contains_key(&act), "{act:?}");
        }
        for direction in 0..8 {
            assert!(creatures.muzzle(Shooter, direction).is_some());
        }
        let mut frames = 0;
        for cut in cut_all() {
            frames += 1;
            let is_painted = cut.picture.0.size().min_element() > 8;
            let (who, frame) = (cut.who, cut.frame);
            assert!(is_painted, "{who:?} {frame} {}", cut.direction);
            assert_eq!(cut.footprint.is_none(), who == Remains, "{who:?}");
        }
        let of = |who| {
            let acts = creatures
                .acts
                .iter()
                .filter(|((other, _), _)| *other == who);
            acts.map(|(_, frames)| usize::from(frames.count))
                .sum::<usize>()
        };
        let one_sided: usize = [Face, Remains, Passenger].map(of).iter().sum();
        let all = creatures.acts.values().map(|it| usize::from(it.count));
        let whole = all.sum::<usize>() - one_sided;
        assert_eq!(frames, whole * 8 + one_sided * 2);
    }
}
