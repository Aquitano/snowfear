//! Drawn figures from `assets/figures`: legs and upper body apart, five directions, and weapons that
//! sit in the hand. Whoever has no sheet that can be used looks like the lineman.

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    platform::collections::HashMap,
    prelude::*,
};
use serde::Deserialize;

use super::{
    creatures::{self, Guise},
    file,
    palette::DENIM,
    raster::{self, Model, mix, plain, tone},
};
use crate::{arms::Gun, wardrobe::Skin};

/// Name and content of everything in `assets/figures`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/figures.rs"));

/// The directions of the sheets, from the top row down.
pub(super) const ROWS: [&str; 5] = ["down", "down_right", "right", "up_right", "up"];
const FIRST_POSE: u32 = 10;
const DEAD: u32 = 20;
/// Tiles in which both feet take one step each.
pub const TWO_STEPS: f32 = 1.875;

/// What the legs do, by the columns of the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Legs {
    Stand,
    Walk(u8),
    Dash,
}

impl Legs {
    const STEPS: u8 = 8;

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
            Legs::Dash => 1 + u32::from(Self::STEPS),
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
    /// The arms swing along with this frame of the walk. Not every set of sheets has them.
    Swings(u8),
}

/// What somebody can hold.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tool {
    Bar,
    Gun(Gun),
}

impl Tool {
    const ALL: [Tool; 9] = [
        Tool::Bar,
        Tool::Gun(Gun::Nailer),
        Tool::Gun(Gun::Scattergun),
        Tool::Gun(Gun::Longarm),
        Tool::Gun(Gun::Organ),
        Tool::Gun(Gun::Slag),
        Tool::Gun(Gun::Saw),
        Tool::Gun(Gun::Lance),
        Tool::Gun(Gun::Arc),
    ];

    /// Its name in the notes. What bosses leave behind is held like something that has been drawn.
    fn name(self) -> &'static str {
        match self {
            Tool::Bar => "pry_bar",
            Tool::Gun(Gun::Nailer) => "nail_gun",
            Tool::Gun(Gun::Scattergun | Gun::Saw) => "sawn_off",
            Tool::Gun(Gun::Longarm | Gun::Lance) => "rifle",
            Tool::Gun(Gun::Organ | Gun::Slag | Gun::Arc) => "organ_gun",
        }
    }

    /// The light parts of its picture take on this much of red, green and blue.
    fn tint(self) -> Option<[f32; 3]> {
        match self {
            Tool::Gun(Gun::Slag) => Some([1.5, 0.75, 0.45]),
            Tool::Gun(Gun::Saw) => Some([1.35, 1.2, 0.7]),
            Tool::Gun(Gun::Lance) => Some([0.7, 1.25, 1.5]),
            Tool::Gun(Gun::Arc) => Some([0.75, 0.85, 1.6]),
            _ => None,
        }
    }
}

impl Pose {
    /// In the order of the sheet.
    const DRAWN: [Pose; 10] = [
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

    pub fn all() -> impl Iterator<Item = Self> {
        Self::DRAWN
            .into_iter()
            .chain((0..Legs::STEPS).map(Pose::Swings))
    }

    pub(super) fn name(self) -> &'static str {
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
            Pose::Swings(step) => {
                const NAMES: [&str; Legs::STEPS as usize] = [
                    "carry_walk_1",
                    "carry_walk_2",
                    "carry_walk_3",
                    "carry_walk_4",
                    "carry_walk_5",
                    "carry_walk_6",
                    "carry_walk_7",
                    "carry_walk_8",
                ];
                NAMES[usize::from(step % Legs::STEPS)]
            }
        }
    }

    /// How somebody holds this gun.
    pub fn with(gun: Gun) -> Self {
        match gun {
            Gun::Nailer => Pose::Pistol,
            _ => Pose::LongGun,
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
            .chain(Pose::all().map(Half::Body))
            .chain([Half::Dead])
    }

    /// Nothing if the sheets do not have it.
    fn column(self, notes: &Notes) -> Option<u32> {
        match self {
            Half::Legs(legs) => Some(legs.column()),
            Half::Body(Pose::Swings(step)) => {
                let walk = notes.carry_walk.as_ref()?;
                (u32::from(step) < walk.frames).then_some(walk.first_column + u32::from(step))
            }
            Half::Body(pose) => {
                let place = Pose::DRAWN.iter().position(|other| *other == pose)?;
                Some(FIRST_POSE + place as u32)
            }
            Half::Dead => Some(DEAD),
        }
    }
}

/// The row of one of the eight directions of the game, and whether it is mirrored.
pub(super) fn row(direction: u8) -> (usize, bool) {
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

#[derive(Deserialize)]
struct Notes {
    cell: [u32; 2],
    feet: Point,
    /// The files of everybody who has been drawn, by name.
    people: HashMap<String, String>,
    #[serde(default)]
    carry_walk: Option<CarryWalk>,
    /// The hands of whoever is not in `by_person`.
    #[serde(flatten)]
    hold: Hold,
    #[serde(default)]
    by_person: HashMap<String, Hold>,
    /// For each direction of the legs how far every one of their columns moves the upper body.
    upper_moves: HashMap<String, Vec<Point>>,
}

/// Where the hands are, and the weapons that are cut to fit them.
#[derive(Deserialize)]
struct Hold {
    hands: HashMap<String, HashMap<String, HandAt>>,
    weapons: Weapons,
}

#[derive(Deserialize)]
struct CarryWalk {
    first_column: u32,
    frames: u32,
}

#[derive(Deserialize)]
struct HandAt {
    at: Point,
}

#[derive(Deserialize)]
struct Weapons {
    image: String,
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
    tips: HashMap<(Skin, Tool, Pose, u8), Vec2>,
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
    pub fn tip(&self, skin: Skin, tool: Tool, pose: Pose, direction: u8) -> Option<Vec2> {
        self.tips.get(&(skin, tool, pose, direction)).copied()
    }
}

fn notes() -> Option<Notes> {
    super::notes(FILES, "figures.json")
}

/// The size of a cell in the sheets of people, and where the feet are in it.
pub(super) fn layout() -> Option<([u32; 2], Vec2)> {
    notes().map(|notes| (notes.cell, notes.feet.into()))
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
                let moves = Vec2::new(x * side, -y);
                figures.moves.insert((legs, direction), moves);
            }
        }
        for skin in Skin::ALL {
            let hold = notes.hold(skin);
            for (tool, pose, held) in hold.held() {
                let origin = hold.origin(notes.feet, held, pose, row);
                if let Some((origin, [x, y])) = origin.zip(held.tip.get(ROWS[row])) {
                    let tip = Vec2::new((x - origin.x) * side, origin.y - y);
                    figures.tips.insert((skin, tool, pose, direction), tip);
                }
            }
        }
    }
    figures
}

impl Hold {
    /// Every way in which something can be held.
    fn held(&self) -> impl Iterator<Item = (Tool, Pose, &WeaponNotes)> {
        self.weapons.pictures.iter().flat_map(|picture| {
            let tools = Tool::ALL
                .into_iter()
                .filter(|tool| tool.name() == picture.weapon);
            tools.flat_map(move |tool| {
                Pose::all()
                    .filter(|pose| picture.fits.iter().any(|name| name == pose.name()))
                    .map(move |pose| (tool, pose, picture))
            })
        })
    }

    /// Where the feet are in the picture of a weapon, once its grip lies in the hand.
    fn origin(&self, feet: Point, held: &WeaponNotes, pose: Pose, row: usize) -> Option<Vec2> {
        let hand = self.hands.get(pose.name())?.get(ROWS[row])?;
        let grip = held.grip.get(ROWS[row])?;
        Some(Vec2::from(feet) + Vec2::from(*grip) - Vec2::from(hand.at))
    }
}

pub(super) fn decode(png: &[u8]) -> Option<Image> {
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

pub(super) fn name_of(skin: Skin) -> String {
    format!("{skin:?}").to_lowercase()
}

impl Notes {
    fn sheet_of(&self, skin: Skin) -> Option<&'static [u8]> {
        file(FILES, self.people.get(&name_of(skin))?)
    }

    fn hold(&self, skin: Skin) -> &Hold {
        self.by_person.get(&name_of(skin)).unwrap_or(&self.hold)
    }
}

/// Everybody who has been drawn.
pub fn people() -> Vec<Skin> {
    let notes = notes();
    let is_drawn = |skin: &Skin| {
        notes
            .as_ref()
            .is_some_and(|notes| notes.sheet_of(*skin).is_some())
    };
    Skin::ALL.into_iter().filter(is_drawn).collect()
}

/// Where in the world a flat picture is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stands {
    /// On a board that stands across the view on the line of the feet.
    Upright,
    /// On a board that leans against the far wall of the train.
    AlongTheWall,
    /// On the floor.
    Lies,
}

/// As thick as somebody who lies there, in pixels of the world.
const LIES_HIGH: f32 = 3.0;

/// The painted part of one cell, and where the origin of the cell is in it. The alpha holds heights,
/// as in every solid picture.
pub(super) fn cut(
    sheet: &Image,
    [wide, high]: [u32; 2],
    at: UVec2,
    mirrored: bool,
    origin: Vec2,
    stands: Stands,
) -> (Image, Vec2) {
    let texels = sheet.data.as_deref().unwrap_or_default();
    let texel = |x: u32, y: u32| -> Option<[u8; 3]> {
        let x = if mirrored { wide - 1 - x } else { x };
        let from = (((at.y * high + y) * sheet.width() + at.x * wide + x) * 4) as usize;
        match texels.get(from..from + 4) {
            Some(&[red, green, blue, alpha]) if alpha > 0 => Some([red, green, blue]),
            _ => None,
        }
    };
    let painted = (0..high)
        .flat_map(|y| (0..wide).map(move |x| UVec2::new(x, y)))
        .filter(|at| texel(at.x, at.y).is_some());
    let (min, max) = painted
        .map(|at| (at, at))
        .reduce(|(min, max), (at, _)| (min.min(at), max.max(at)))
        .unwrap_or_default();
    let size = max - min + 1;
    let origin = match mirrored {
        true => Vec2::new(wide as f32 - origin.x, origin.y),
        false => origin,
    };
    let mut pixels = Vec::with_capacity((size.element_product() * 4) as usize);
    for y in min.y..=max.y {
        for x in min.x..=max.x {
            let up = origin.y - y as f32;
            let height = match stands {
                Stands::Upright => up,
                Stands::AlongTheWall => up - (x as f32 - origin.x) / 2.0,
                Stands::Lies => LIES_HIGH,
            };
            let height = height.max(0.0) as u8 + 1;
            match texel(x, y) {
                Some([red, green, blue]) => pixels.extend([red, green, blue, 255 - height]),
                None => pixels.extend([0; 4]),
            }
        }
    }
    (
        raster::image(size.x, size.y, pixels),
        origin - min.as_vec2(),
    )
}

/// A sheet that somebody has drawn, with what the notes say about all of them.
pub struct Sheet {
    picture: Image,
    notes: Notes,
}

impl Sheet {
    /// Nothing if there is none, or if it does not fit the notes.
    pub fn of(skin: Skin, guise: Option<Guise>) -> Option<Self> {
        let notes = notes()?;
        let picture = decode(match guise {
            Some(guise) => creatures::sheet_of(guise, &name_of(skin))?,
            None => notes.sheet_of(skin)?,
        })?;
        let least = UVec2::new(DEAD + 1, ROWS.len() as u32) * UVec2::from(notes.cell);
        if picture.size().cmplt(least).any() {
            warn!("the sheet of {skin:?} is smaller than the notes say");
            return None;
        }
        Some(Self { picture, notes })
    }

    /// Half of a figure, and the place in the picture where it stands.
    pub fn half(&self, half: Half, direction: u8) -> Option<(Image, Vec2)> {
        let Notes { cell, feet, .. } = self.notes;
        let (row, mirrored) = row(direction);
        let (row, stands) = match half {
            Half::Dead => (0, Stands::Lies),
            _ => (row, Stands::Upright),
        };
        let at = UVec2::new(half.column(&self.notes)?, row as u32);
        let origin = feet.into();
        Some(cut(&self.picture, cell, at, mirrored, origin, stands))
    }
}

/// What the cold makes of colours, and what lies on whatever faces the sky.
const FROST: raster::Ramp = [0x24465c, 0x47758f, 0x7aa9bf, 0xb4d6e2, 0xeef9fb];
const HOAR: u32 = 0xe6f4f8;

/// Clothes and faces still show through the ice.
pub(super) fn frosted(color: u32) -> u32 {
    let [_, red, green, blue] = color.to_be_bytes().map(f32::from);
    let light = (red * 0.30 + green * 0.55 + blue * 0.15) / 255.0;
    mix(tone(&FROST, 0.35 + light * 4.6), color, 0.36)
}

impl Sheet {
    /// All of somebody in one piece, frozen in this pose. There is hoar on their head and shoulders, and
    /// the snow has crept up their boots.
    pub fn iced(&self, pose: Pose, direction: u8) -> Option<(Image, Vec2)> {
        let (row, mirrored) = row(direction);
        let [x, y] = self.notes.upper_moves.get(ROWS[row])?.first().copied()?;
        let moves = Vec2::new(if mirrored { -x } else { x }, y);
        let halves = [
            (self.half(Half::Legs(Legs::Stand), direction)?, Vec2::ZERO),
            (self.half(Half::Body(pose), direction)?, moves),
        ];
        let corner = |((_, origin), moves): &((Image, Vec2), Vec2)| (*moves - *origin).round();
        let min = halves.iter().map(corner).reduce(Vec2::min)?;
        let ends = halves.iter().map(|it| corner(it) + it.0.0.size_f32());
        let size = (ends.reduce(Vec2::max)? - min).as_uvec2();
        let mut whole: Vec<[u8; 4]> = vec![[0; 4]; size.element_product() as usize];
        for half in &halves {
            let from = (corner(half) - min).as_uvec2();
            let (image, wide) = (&half.0.0, half.0.0.width());
            let texels = image.data.as_deref()?.as_chunks::<4>().0;
            for (index, texel) in (0..).zip(texels).filter(|(_, texel)| texel[3] > 0) {
                let at = from + UVec2::new(index % wide, index / wide);
                whole[(at.y * size.x + at.x) as usize] = *texel;
            }
        }
        let is_clear =
            |x: u32, y: Option<u32>| y.is_none_or(|y| whole[(y * size.x + x) as usize][3] == 0);
        let mut pixels = Vec::with_capacity(whole.len() * 4);
        for (index, &[red, green, blue, alpha]) in (0..).zip(&whole) {
            if alpha == 0 {
                pixels.extend([0; 4]);
                continue;
            }
            let (x, y) = (index % size.x, index / size.x);
            let hoar = if is_clear(x, y.checked_sub(1)) {
                0.85
            } else if is_clear(x, y.checked_sub(2)) && (x * 7 + y * 3).is_multiple_of(3) {
                0.45
            } else {
                0.0
            };
            let from_the_ground = -min.y - y as f32;
            let snow = (1.0 - from_the_ground / 7.0).clamp(0.0, 1.0) * 0.6;
            let color = frosted(u32::from_be_bytes([0, red, green, blue]));
            let [_, red, green, blue] = mix(color, HOAR, snow.max(hoar)).to_be_bytes();
            pixels.extend([red, green, blue, alpha]);
        }
        Some((raster::image(size.x, size.y, pixels), -min))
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
}

/// Everything as this one holds it.
pub fn weapons(skin: Skin) -> Vec<Carried> {
    let Some(notes) = notes() else {
        return Vec::new();
    };
    let hold = notes.hold(skin);
    let Some(sheet) = file(FILES, &hold.weapons.image).and_then(decode) else {
        return Vec::new();
    };
    let mut drawn = Vec::new();
    for (tool, pose, held) in hold.held() {
        for direction in 0..8 {
            let (row, mirrored) = row(direction);
            let Some(origin) = hold.origin(notes.feet, held, pose, row) else {
                continue;
            };
            let at = UVec2::new(held.column, row as u32);
            let cell = hold.weapons.cell;
            let (mut image, origin) = cut(&sheet, cell, at, mirrored, origin, Stands::Upright);
            if let (Some(tint), Some(pixels)) = (tool.tint(), &mut image.data) {
                for pixel in pixels.as_chunks_mut::<4>().0 {
                    for (part, by) in pixel.iter_mut().zip(tint) {
                        *part = (f32::from(*part) * by).min(255.0) as u8;
                    }
                }
            }
            drawn.push(Carried {
                tool,
                pose,
                direction,
                image,
                origin,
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
        let people = people();
        assert!(
            people.contains(&Skin::Lineman),
            "everybody falls back on him"
        );
        let guises = [None, Some(Guise::Double), Some(Guise::Driver)];
        for (skin, guise) in people
            .iter()
            .flat_map(|skin| guises.map(|guise| (*skin, guise)))
        {
            let sheet = Sheet::of(skin, guise).unwrap();
            for half in Half::all().filter(|half| *half != Half::Dead) {
                for direction in 0..8 {
                    let (image, _) = sheet.half(half, direction).unwrap();
                    let is_painted = image.size().min_element() > 8;
                    assert!(is_painted, "{skin:?} {guise:?} {half:?} {direction}");
                }
            }
        }
        for skin in people {
            let held = weapons(skin);
            for pose in (0..Legs::STEPS).map(Pose::Swings) {
                let bars = held.iter().filter(|it| it.pose == pose);
                assert_eq!(bars.count(), 8, "{skin:?} swings the bar along");
            }
        }
        let figures = read_figures();
        for direction in 0..8 {
            for legs in Legs::all() {
                assert!(figures.moves.contains_key(&(legs, direction)), "{legs:?}");
            }
            for (skin, gun) in Skin::ALL
                .iter()
                .flat_map(|skin| Gun::ALL.map(|gun| (*skin, gun)))
            {
                let tip = figures.tip(skin, Tool::Gun(gun), Pose::with(gun), direction);
                let is_up = tip.is_some_and(|tip| tip.y > 5.0);
                assert!(is_up, "{skin:?} {gun:?} {direction}");
            }
        }
    }
}
