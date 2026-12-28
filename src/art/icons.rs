//! The pictures of the pages, the cards, the corner and the slots, from `assets/icons`. They
//! are painted for their size, and only the pixels of those in the corner are finer.

use bevy::{platform::collections::HashMap, prelude::*};
use serde::Deserialize;

use super::{figures::decode, file, notes, raster};
use crate::{arms::Item, stops::Land};

mod routes;
mod stamps;
mod workshop;

/// Name and content of everything in `assets/icons`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// Pixels of one that shows a thing. Weapons are twice as wide.
pub const SIDE: f32 = 24.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    Coal,
    Wood,
    Scrap,
    Rounds,
    Drum,
    Barrel,
    Hot,
    Spike,
    PaddedCoat,
    Boots,
    Tin,
    Flare,
    SharpBar,
    Stove,
    BetterStove,
    Workbench,
    Stool,
    Table,
    Press,
    GunVice,
    Sickbed,
    Forge,
    Watchdog,
    Picture,
    Portrait,
    Radio,
    Cactus,
    Clock,
    Lantern,
    ConductorsCoat,
    Chair,
    Pears,
    Toy,
    Core,
    LemonTree,
    Searchlight,
    PitLamp,
    Counter,
    ThickSkin,
    LongLegs,
    FurLining,
    DeepPockets,
    Stoker,
    HeavyHands,
    Butcher,
    WarmBlood,
    QuickFingers,
    SlipThrough,
    Greed,
    ColdNerves,
    Scavenger,
    Nailer,
    Scattergun,
    Longarm,
    Organ,
    Slag,
    Saw,
    Lance,
    Arc,
    #[serde(skip)]
    District(Land),
    #[serde(skip)]
    Appliance(Land),
    #[serde(skip)]
    Reactor,
    #[serde(skip)]
    Stamp(crate::stops::Stop, bool),
}

impl From<Item> for Icon {
    fn from(item: Item) -> Self {
        match item {
            Item::Gun(gun) => gun.recipe().icon(),
            Item::Bar => Icon::SharpBar,
        }
    }
}

#[derive(Deserialize)]
struct Notes {
    image: String,
    /// Where each of them is on the sheet, and its size.
    icons: HashMap<Icon, [u32; 4]>,
}

/// Every icon that has been painted.
pub fn cut_all() -> Vec<(Icon, Image)> {
    let Some(notes) = notes::<Notes>(FILES, "icons.json") else {
        return Vec::new();
    };
    let Some(sheet) = file(FILES, &notes.image).and_then(decode) else {
        return Vec::new();
    };
    let texels = sheet.data.as_deref().unwrap_or_default();
    let cut = |[left, top, wide, high]: [u32; 4]| {
        let pixels = (top..top + high)
            .flat_map(|y| {
                let from = ((y * sheet.width() + left) * 4) as usize;
                &texels[from..from + wide as usize * 4]
            })
            .copied()
            .collect();
        raster::image(wide, high, pixels)
    };
    let icons = notes.icons.into_iter();
    icons
        .map(|(icon, place)| (icon, cut(place)))
        .chain(routes::badges())
        .chain(workshop::pictures())
        .chain(stamps::pictures())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        arms::{Gun, Part},
        learn::{Card, Perk, Recipe},
        train::{BUILT, FOUND, Kind},
    };

    #[test]
    fn everything_that_is_shown_has_been_painted_in_one_of_the_two_sizes() {
        let painted: HashMap<Icon, Image> = cut_all().into_iter().collect();
        let built = [Kind::Stove].into_iter().chain(BUILT);
        let goods = [Icon::Coal, Icon::Wood, Icon::Scrap, Icon::Rounds];
        let things = goods
            .into_iter()
            .chain(Perk::ALL.map(|perk| Card::Perk(perk).facts().2))
            .chain(Recipe::ALL.map(Recipe::icon))
            .chain(built.chain(FOUND).map(|kind| kind.make().icon))
            .chain(Part::ALL.map(|part| part.recipe().icon()))
            .chain([Item::Bar.into(), Icon::Flare, Icon::Core]);
        let guns: Vec<Icon> = Gun::ALL.map(|gun| gun.recipe().icon()).to_vec();
        for icon in things.chain(guns.iter().copied()) {
            let wide = if guns.contains(&icon) { 2.0 } else { 1.0 };
            let size = painted.get(&icon).map(Image::size_f32);
            assert_eq!(size, Some(Vec2::new(wide * SIDE, SIDE)), "{icon:?}");
        }
    }
}
