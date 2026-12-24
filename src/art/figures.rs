//! Drawn figures from `assets/figures`: legs and upper body apart, five directions, and weapons that
//! sit in the hand. Whoever has no sheet yet looks like the lineman.

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    platform::collections::HashMap,
    prelude::*,
};
use serde::Deserialize;

use super::{
    palette::DENIM,
    raster::{self, Model, plain},
};
use crate::{arms::Gun, wardrobe::Skin};

/// Name and content of everything in `assets/figures`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/figures.rs"));

/// The directions of the sheets, from the top row down.
const ROWS: [&str; 5] = ["down", "down_right", "right", "up_right", "up"];
const FIRST_POSE: u32 = 8;
const DEAD: u32 = 18;
/// Tiles in which both feet take one step each.
pub const TWO_STEPS: f32 = 1.25;

/// What the legs do, by the columns of the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Legs {
    Stand,
    Walk(u8),
    Dash,
}

impl Legs {
    const STEPS: u8 = 6;

    /// The frame after so many tiles, so that the feet stay where they are put down.
    pub fn after(tiles: f32, is_backwards: bool) -> Self {
        let frames = f32::from(Self::STEPS);
        let step = ((tiles / TWO_STEPS * frames) as u32 % u32::from(Self::STEPS)) as u8;
        Legs::Walk(if is_backwards {
            Self::STEPS - 1 - step
        } else {
            step
        })
    }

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

/// What somebody can hold.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tool {
    Bar,
    Gun(Gun),
}

impl Tool {
    const ALL: [Tool; 5] = [
        Tool::Bar,
        Tool::Gun(Gun::Nailer),
        Tool::Gun(Gun::Scattergun),
        Tool::Gun(Gun::Longarm),
        Tool::Gun(Gun::Organ),
    ];

    /// Its name in the notes. Nobody has drawn the organ gun yet.
    fn name(self) -> &'static str {
        match self {
            Tool::Bar => "pry_bar",
            Tool::Gun(Gun::Nailer) => "nail_gun",
            Tool::Gun(Gun::Scattergun) => "sawn_off",
            Tool::Gun(Gun::Longarm | Gun::Organ) => "rifle",
        }
    }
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

    fn name(self) -> &'static str {
        match self {
            Pose::Idle => "idle",
            Pose::Breathing => "breathing",
            Pose::Pistol => "pistol",
            Pose::LongGun => "long_gun",
            Pose::Draws => "strike_1",
            Pose::Strikes => "strike_2",
            Pose::Follows => "strike_3",
            Pose::Reaches => "hands_forward",
            Pose::Carries => "carrying",
            Pose::Hurt => "hurt",
        }
    }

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
    /// All of somebody who lies there.
    Dead,
}

impl Half {
    pub fn all() -> impl Iterator<Item = Self> {
        Legs::all()
            .map(Half::Legs)
            .chain(Pose::ALL.map(Half::Body))
            .chain([Half::Dead])
    }

    fn column(self) -> u32 {
        match self {
            Half::Legs(legs) => legs.column(),
            Half::Body(pose) => FIRST_POSE + pose as u32,
            Half::Dead => DEAD,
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

type Point = [f32; 2];

fn one() -> f32 {
    1.0
}

#[derive(Deserialize)]
struct Notes {
    /// Pixels of the pictures for each one of the world. All other numbers count in pixels of the
    /// pictures.
    #[serde(default = "one")]
    scale: f32,
    cell: [u32; 2],
    feet: Point,
    hands: HashMap<String, HashMap<String, HandAt>>,
    /// For each direction of the legs how far every one of their columns moves the upper body.
    upper_moves: HashMap<String, Vec<Point>>,
    weapons: Weapons,
}

#[derive(Deserialize)]
struct HandAt {
    at: Point,
}

#[derive(Deserialize)]
struct Weapons {
    cell: [u32; 2],
    pictures: Vec<WeaponNotes>,
}

#[derive(Deserialize)]
struct WeaponNotes {
    column: u32,
    weapon: String,
    /// The poses in which the hands are right for it.
    fits: Vec<String>,
    grip: HashMap<String, Point>,
    tip: HashMap<String, Point>,
}

/// What `figures.json` says, for every direction of the game. All of it is in pixels of the
/// world from the feet, x to the right and y up.
#[derive(Resource, Default)]
pub struct Figures {
    moves: HashMap<(Legs, u8), Vec2>,
    tips: HashMap<(Tool, Pose, u8), Vec2>,
}

impl Figures {
    /// How far the upper body is moved while the legs do this.
    pub fn moves(&self, legs: Legs, direction: u8) -> Vec2 {
        self.moves
            .get(&(legs, direction))
            .copied()
            .unwrap_or_default()
    }

    /// Where the muzzle or the claw is.
    pub fn tip(&self, tool: Tool, pose: Pose, direction: u8) -> Option<Vec2> {
        self.tips.get(&(tool, pose, direction)).copied()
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
    for direction in 0..8 {
        let (row, is_mirrored) = row(direction);
        let side = if is_mirrored { -1.0 } else { 1.0 };
        for legs in Legs::all() {
            let moves = notes.upper_moves.get(ROWS[row]);
            if let Some([x, y]) = moves.and_then(|moves| moves.get(legs.column() as usize)) {
                let moves = Vec2::new(x * side, -y) / notes.scale;
                figures.moves.insert((legs, direction), moves);
            }
        }
        for (tool, pose, held) in notes.held() {
            if let Some((origin, [x, y])) =
                notes.origin(held, pose, row).zip(held.tip.get(ROWS[row]))
            {
                let tip = Vec2::new((x - origin.x) * side, origin.y - y) / notes.scale;
                figures.tips.insert((tool, pose, direction), tip);
            }
        }
    }
    figures
}

impl Notes {
    /// Every way in which something can be held.
    fn held(&self) -> impl Iterator<Item = (Tool, Pose, &WeaponNotes)> {
        self.weapons.pictures.iter().flat_map(|picture| {
            let tools = Tool::ALL
                .into_iter()
                .filter(|tool| tool.name() == picture.weapon);
            tools.flat_map(move |tool| {
                Pose::ALL
                    .into_iter()
                    .filter(|pose| picture.fits.iter().any(|name| name == pose.name()))
                    .map(move |pose| (tool, pose, picture))
            })
        })
    }

    /// Where the feet are in the picture of a weapon, once its grip lies in the hand.
    fn origin(&self, held: &WeaponNotes, pose: Pose, row: usize) -> Option<Vec2> {
        let hand = self.hands.get(pose.name())?.get(ROWS[row])?;
        let grip = held.grip.get(ROWS[row])?;
        Some(Vec2::from(self.feet) + Vec2::from(*grip) - Vec2::from(hand.at))
    }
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

/// Whose sheet somebody uses.
pub fn drawn_as(skin: Skin) -> Skin {
    match file(&sheet_name(skin)) {
        Some(_) => skin,
        None => Skin::Lineman,
    }
}

/// One cell with heights in its alpha, as every solid picture has them, as if it were painted on a
/// board that stands on the line of the feet.
fn cut(
    sheet: &Image,
    [wide, high]: [u32; 2],
    at: UVec2,
    mirrored: bool,
    feet: f32,
    scale: f32,
) -> Image {
    let texels = sheet.data.as_deref().unwrap_or_default();
    let mut pixels = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        let height = ((feet - y as f32).max(0.0) / scale) as u8 + 1;
        for x in 0..wide {
            let x = if mirrored { wide - 1 - x } else { x };
            let from = (((at.y * high + y) * sheet.width() + at.x * wide + x) * 4) as usize;
            match texels.get(from..from + 4) {
                Some(&[red, green, blue, alpha]) if alpha > 0 => {
                    pixels.extend([red, green, blue, 255 - height]);
                }
                _ => pixels.extend([0; 4]),
            }
        }
    }
    raster::image(wide, high, pixels)
}

fn mirror(origin: Vec2, wide: u32, is_mirrored: bool) -> Vec2 {
    if is_mirrored {
        Vec2::new(wide as f32 - origin.x, origin.y)
    } else {
        origin
    }
}

/// A sheet that somebody has drawn, with what the notes say about all of them.
pub struct Sheet {
    picture: Image,
    notes: Notes,
}

impl Sheet {
    pub fn of(skin: Skin) -> Option<Self> {
        let picture = decode(file(&sheet_name(skin))?)?;
        Some(Self {
            picture,
            notes: notes()?,
        })
    }

    pub fn scale(&self) -> f32 {
        self.notes.scale
    }

    /// Half of a figure, and the place in the picture where it stands.
    pub fn half(&self, half: Half, direction: u8) -> (Image, Vec2) {
        let Notes {
            scale, cell, feet, ..
        } = self.notes;
        let (row, mirrored) = row(direction);
        let row = if half == Half::Dead { 0 } else { row };
        let at = UVec2::new(half.column(), row as u32);
        let image = cut(&self.picture, cell, at, mirrored, feet[1], scale);
        (image, mirror(feet.into(), cell[0], mirrored))
    }
}

/// Something held in one pose and direction.
pub struct Carried {
    pub tool: Tool,
    pub pose: Pose,
    pub direction: u8,
    pub image: Image,
    /// Where the feet are, in pixels of the picture.
    pub origin: Vec2,
    pub scale: f32,
}

pub fn weapons() -> Vec<Carried> {
    let sheet = file("weapons.png").and_then(decode);
    let Some((notes, sheet)) = notes().zip(sheet) else {
        return Vec::new();
    };
    let mut drawn = Vec::new();
    for (tool, pose, held) in notes.held() {
        for direction in 0..8 {
            let (row, mirrored) = row(direction);
            let Some(origin) = notes.origin(held, pose, row) else {
                continue;
            };
            let at = UVec2::new(held.column, row as u32);
            let cell = notes.weapons.cell;
            drawn.push(Carried {
                tool,
                pose,
                direction,
                image: cut(&sheet, cell, at, mirrored, origin.y, notes.scale),
                origin: mirror(origin, cell[0], mirrored),
                scale: notes.scale,
            });
        }
    }
    drawn
}

/// What stands in the light in their place. It runs along the board they are painted on, or it would
/// throw a shadow on them.
pub fn stand_in() -> Model {
    let cloth = plain(DENIM);
    let across = |half: f32, up: f32| [Vec3::new(-half, half, up), Vec3::new(half, -half, up)];
    let [left, right] = across(3.0, 3.0);
    let [left_hip, right_hip] = across(2.4, 14.0);
    let [left_hem, right_hem] = across(4.5, 19.0);
    let [left_shoulder, right_shoulder] = across(4.5, 29.0);
    Model::new()
        .capsule(left, left_hip, 3.0, cloth)
        .capsule(right, right_hip, 3.0, cloth)
        .capsule(left_hem, right_hem, 5.0, cloth)
        .capsule(left_shoulder, right_shoulder, 5.0, cloth)
        .ellipsoid([0.0, 0.0, 38.0], [4.5, 4.5, 6.0], cloth)
        .shadow([0.0, 0.0], [10.0, 10.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheets_fit_the_layout() {
        for skin in Skin::ALL {
            let Sheet { picture, notes } = Sheet::of(drawn_as(skin)).unwrap();
            let cells = UVec2::new(19, 5) * UVec2::from(notes.cell);
            assert_eq!(picture.size(), cells, "{skin:?}");
        }
        let figures = read_figures();
        for direction in 0..8 {
            for legs in Legs::all() {
                assert!(figures.moves.contains_key(&(legs, direction)), "{legs:?}");
            }
            for gun in Gun::ALL {
                let tip = figures.tip(Tool::Gun(gun), Pose::with(gun), direction);
                assert!(tip.is_some_and(|tip| tip.y > 5.0), "{gun:?} {direction}");
            }
        }
    }
}
