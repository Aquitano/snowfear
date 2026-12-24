//! Drawn figures from `assets/figures`: legs and upper body apart, five directions, and weapons that
//! sit in the hand. Without a sheet for somebody the painted picture is cut in two instead.

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    platform::collections::HashMap,
    prelude::*,
};
use serde::Deserialize;

use super::raster;
use crate::{arms::Gun, wardrobe::Skin};

/// Name and content of everything in `assets/figures`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/figures.rs"));

const CELL: u32 = 72;
const FEET: Vec2 = Vec2::new(36.0, 60.0);
/// The directions of the sheets, from the top row down.
const ROWS: [&str; 5] = ["down", "down_right", "right", "up_right", "up"];
const FIRST_POSE: u32 = 8;

/// What the legs do, by the columns of the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Legs {
    Stand,
    Walk(u8),
    Dash,
}

impl Legs {
    pub const STEPS: u8 = 6;

    fn all() -> impl Iterator<Item = Self> {
        (0..Self::STEPS)
            .map(Legs::Walk)
            .chain([Legs::Stand, Legs::Dash])
    }

    fn column(self) -> u32 {
        match self {
            Legs::Stand => 0,
            Legs::Walk(step) => 1 + u32::from(step),
            Legs::Dash => 7,
        }
    }
}

/// What the upper body does, in the order of the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    Idle,
    Breathing,
    Pistol,
    LongGun,
    Draws,
    Strikes,
    Follows,
    Reaches,
    Carries,
    Hurt,
}

impl Pose {
    pub const ALL: [Pose; 10] = [
        Pose::Idle,
        Pose::Breathing,
        Pose::Pistol,
        Pose::LongGun,
        Pose::Draws,
        Pose::Strikes,
        Pose::Follows,
        Pose::Reaches,
        Pose::Carries,
        Pose::Hurt,
    ];

    /// How somebody holds this gun.
    pub fn with(gun: Gun) -> Self {
        match gun {
            Gun::Nailer => Pose::Pistol,
            Gun::Scattergun | Gun::Longarm | Gun::Organ => Pose::LongGun,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Half {
    Legs(Legs),
    Body(Pose),
}

impl Half {
    pub fn all() -> impl Iterator<Item = Self> {
        Legs::all().map(Half::Legs).chain(Pose::ALL.map(Half::Body))
    }

    fn column(self) -> u32 {
        match self {
            Half::Legs(legs) => legs.column(),
            Half::Body(pose) => FIRST_POSE + pose as u32,
        }
    }
}

/// The row of one of the eight directions of the game, and whether it is mirrored.
fn row(direction: u8) -> (usize, bool) {
    match direction {
        0 => (1, false),
        1 => (0, false),
        2 => (1, true),
        3 => (2, true),
        4 => (3, true),
        5 => (4, false),
        6 => (3, false),
        _ => (2, false),
    }
}

#[derive(Deserialize)]
struct Notes {
    upper_body: UpperBody,
    #[serde(default)]
    weapons: HashMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct UpperBody {
    columns: Vec<Column>,
}

#[derive(Deserialize)]
struct Column {
    column: u32,
    weapon_hand: HashMap<String, HandAt>,
    #[serde(default)]
    walking_upper_offset: HashMap<String, Vec<i32>>,
}

#[derive(Deserialize)]
struct HandAt {
    x: f32,
    y: f32,
    weapon_behind: bool,
}

#[derive(Deserialize)]
struct WeaponNotes {
    columns: Vec<u32>,
    grips: HashMap<String, [f32; 2]>,
}

/// Where the hand is that holds something.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hand {
    /// From the feet in pixels, x to the right and y up.
    pub from_feet: Vec2,
    pub is_behind: bool,
}

/// What `figures.json` says, for every direction of the game.
#[derive(Resource, Default)]
pub struct Figures {
    hands: HashMap<(Pose, u8), Hand>,
    /// How far the upper body goes down in each frame of the legs.
    offsets: HashMap<(Pose, u8), Vec<i32>>,
}

impl Figures {
    pub fn hand(&self, pose: Pose, direction: u8) -> Option<Hand> {
        self.hands.get(&(pose, direction)).copied()
    }

    /// Pixels the upper body is lifted by while the legs do this.
    pub fn lift(&self, pose: Pose, direction: u8, legs: Legs) -> f32 {
        let down = self
            .offsets
            .get(&(pose, direction))
            .and_then(|offsets| offsets.get(legs.column() as usize));
        down.map_or(0.0, |down| -*down as f32)
    }
}

fn file(name: &str) -> Option<&'static [u8]> {
    FILES
        .iter()
        .find(|(other, _)| *other == name)
        .map(|(_, bytes)| *bytes)
}

fn notes() -> Option<Notes> {
    let notes = serde_json::from_slice(file("figures.json")?);
    notes
        .inspect_err(|error| warn!("assets/figures/figures.json does not fit: {error}"))
        .ok()
}

pub fn read_figures() -> Figures {
    let mut figures = Figures::default();
    let Some(notes) = notes() else {
        return figures;
    };
    for pose in Pose::ALL {
        let wanted = FIRST_POSE + pose as u32;
        let Some(column) = notes
            .upper_body
            .columns
            .iter()
            .find(|column| column.column == wanted)
        else {
            continue;
        };
        for direction in 0..8 {
            let (row, is_mirrored) = row(direction);
            if let Some(hand) = column.weapon_hand.get(ROWS[row]) {
                let side = if is_mirrored { -1.0 } else { 1.0 };
                let from_feet = Vec2::new((hand.x - FEET.x) * side, FEET.y - hand.y);
                let is_behind = hand.weapon_behind;
                figures.hands.insert(
                    (pose, direction),
                    Hand {
                        from_feet,
                        is_behind,
                    },
                );
            }
            if let Some(offsets) = column.walking_upper_offset.get(ROWS[row]) {
                figures.offsets.insert((pose, direction), offsets.clone());
            }
        }
    }
    figures
}

fn decode(png: &[u8]) -> Option<Image> {
    Image::from_buffer(
        png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .inspect_err(|error| warn!("a sheet in assets/figures cannot be read: {error}"))
    .ok()
}

fn sheet_name(skin: Skin) -> String {
    format!("{skin:?}.png").to_lowercase()
}

/// The sheet of one of them, if somebody has drawn it.
pub fn sheet(skin: Skin) -> Option<Image> {
    decode(file(&sheet_name(skin))?)
}

/// One cell with heights in its alpha, as every solid picture has them. `height` gives them for a
/// row of the cell.
fn cut(sheet: &Image, column: u32, row: u32, mirrored: bool, height: impl Fn(u32) -> u8) -> Image {
    let texels = sheet.data.as_deref().unwrap_or_default();
    let mut pixels = Vec::with_capacity((CELL * CELL * 4) as usize);
    for y in 0..CELL {
        for x in 0..CELL {
            let x = if mirrored { CELL - 1 - x } else { x };
            let at = (((row * CELL + y) * sheet.width() + column * CELL + x) * 4) as usize;
            match texels.get(at..at + 4) {
                Some(&[red, green, blue, alpha]) if alpha > 0 => {
                    pixels.extend([red, green, blue, 255 - height(y)]);
                }
                _ => pixels.extend([0; 4]),
            }
        }
    }
    raster::image(CELL, CELL, pixels)
}

/// Half of a figure, and the place in the picture where it stands.
pub fn half(sheet: &Image, half: Half, direction: u8) -> (Image, Vec2) {
    let (row, mirrored) = row(direction);
    let height = |y: u32| (FEET.y as u32).saturating_sub(y) as u8 + 1;
    let image = cut(sheet, half.column(), row as u32, mirrored, height);
    (image, on_the_ground(mirrored))
}

fn on_the_ground(mirrored: bool) -> Vec2 {
    let x = if mirrored {
        CELL as f32 - FEET.x
    } else {
        FEET.x
    };
    Vec2::new(x, FEET.y)
}

/// The names under which the drawings of a gun may lie in the notes.
fn names(gun: Gun) -> &'static [&'static str] {
    match gun {
        Gun::Nailer => &["nailer", "nail_gun"],
        Gun::Scattergun => &["scattergun", "sawn_off"],
        Gun::Longarm => &["longarm", "long_gun", "rifle"],
        Gun::Organ => &["organ", "organ_gun"],
    }
}

/// Every drawn gun in every direction, with its grip as the origin.
pub fn weapons() -> Vec<(Gun, u8, Image, Vec2)> {
    let sheet = file("weapons.png").and_then(decode);
    let Some((notes, sheet)) = notes().zip(sheet) else {
        return Vec::new();
    };
    let mut drawn = Vec::new();
    for gun in Gun::ALL {
        let of_gun = names(gun).iter().find_map(|name| notes.weapons.get(*name));
        let Some(Ok(weapon)) = of_gun.map(WeaponNotes::deserialize) else {
            continue;
        };
        for direction in 0..8 {
            let (row, mirrored) = row(direction);
            let at = weapon.columns.get(row).zip(weapon.grips.get(ROWS[row]));
            let Some((&column, &[x, y])) = at else {
                continue;
            };
            // As high as the hand that holds it.
            let image = cut(&sheet, column, 0, mirrored, |_| 22);
            let x = if mirrored { CELL as f32 - x } else { x };
            drawn.push((gun, direction, image, Vec2::new(x, y)));
        }
    }
    drawn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_lies_in_the_folder_fits_the_layout() {
        if file("figures.json").is_none() {
            return;
        }
        let figures = read_figures();
        for pose in Pose::ALL {
            for direction in 0..8 {
                assert!(figures.hand(pose, direction).is_some(), "{pose:?}");
            }
        }
        for skin in Skin::ALL {
            if file(&sheet_name(skin)).is_some() {
                let sheet = sheet(skin).unwrap();
                assert_eq!(sheet.size(), UVec2::new(19, 5) * CELL, "{skin:?}");
            }
        }
    }
}
