//! Without coal everything in the train is fuel: what somebody has put up, and the boards on its walls.
//! The bar breaks it up, and the wood goes into the stove.

use bevy::prelude::*;

use crate::{
    effects::Say,
    room::Item,
    run::{Loot, Run},
    train::{Kind, WINDOWS},
};

/// Wood in the boards under one window, and the blows they take.
pub const PANEL_WOOD: u32 = 2;
const PANEL_BLOWS: u8 = 2;
/// Seconds of fuel below which what burns begins to glow.
const URGENT: f32 = 15.0;

/// The boards under a window, counted from the front of the train.
#[derive(Component)]
pub struct Panel {
    pub index: usize,
    left: u8,
}

impl Panel {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            left: PANEL_BLOWS,
        }
    }

    /// Says whether that was the last blow.
    pub fn strike(&mut self) -> bool {
        self.left = self.left.saturating_sub(1);
        self.left == 0
    }
}

impl Run {
    /// Whether some of what is aboard would burn.
    fn can_burn_the_train(&self) -> bool {
        let is_wood = |kind: Kind| kind.wood() > 0;
        self.panels_gone < self.cars_open * WINDOWS.len()
            || self
                .belongings
                .iter()
                .any(|thing| thing.is_built() && is_wood(thing.kind))
    }

    /// A blow of the player against something of their own. With the last one it is gone, and what is
    /// still good comes out of it.
    pub fn break_up(&mut self, id: u32) -> Option<Vec<Loot>> {
        let thing = self.belonging_mut(id).filter(|thing| thing.is_built())?;
        thing.cracks += 1;
        if thing.cracks < 3 {
            return None;
        }
        let kind = thing.kind;
        self.belongings.retain(|other| other.id != id);
        self.warm(0.0);
        let mut pieces = vec![Loot::Wood; kind.wood() as usize];
        pieces.extend(vec![Loot::Scrap; kind.make().cost.scrap as usize / 2]);
        Some(pieces)
    }
}

/// Notices that the last piece has left the stores, and says so once.
pub fn run_dry(mut run: ResMut<Run>, mut say: MessageWriter<Say>) {
    let (coal, wood) = (run.holds(Loot::Coal), run.holds(Loot::Wood));
    if coal > 0 {
        run.is_out_of_coal = false;
        return;
    }
    if wood > 0 || run.is_out_of_coal || run.is_waking() {
        return;
    }
    run.is_out_of_coal = true;
    if !run.has_run_dry && run.can_burn_the_train() {
        run.has_run_dry = true;
        say.write(Say::new("No coal. Everything in here burns."));
    }
}

/// What would burn glows while the fire dies.
pub fn show_what_burns(
    time: Res<Time>,
    run: Res<Run>,
    mut things: Query<(Option<&Item>, &mut Sprite), Or<(With<Item>, With<Panel>)>>,
    mut was_on: Local<bool>,
) {
    let is_on = run.is_out_of_coal && run.fire.fuel < URGENT;
    if !is_on && !*was_on {
        return;
    }
    *was_on = is_on;
    let pulse = match is_on {
        true => 0.35 + 0.35 * (time.elapsed_secs() * 3.0).sin(),
        false => 0.0,
    };
    let warm = Color::srgb(1.0 + pulse, 1.0 + 0.45 * pulse, 1.0);
    for (item, mut sprite) in &mut things {
        // Whatever shows something else keeps doing so.
        let burns = item.is_none_or(|item| {
            let thing = run.belonging(item.id);
            thing.is_some_and(|thing| thing.is_built() && thing.cracks == 0)
                && item.kind.wood() > 0
                && !run.is_frozen(item.id)
        });
        if burns {
            sprite.color = warm;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, train::Place};

    #[test]
    fn what_is_broken_up_gives_its_wood_and_half_its_scrap() {
        let mut run = Run::new(1, Legacy::default());
        let cost = Kind::Workbench.make().cost;
        let bench = run.settle(Kind::Workbench, Place::new(0, 3), cost);
        assert_eq!(run.break_up(bench.id), None);
        assert_eq!(run.break_up(bench.id), None);
        let pieces = run.break_up(bench.id).unwrap();
        let count = |loot: Loot| pieces.iter().filter(|other| **other == loot).count() as u32;
        assert_eq!(
            (count(Loot::Wood), count(Loot::Scrap)),
            (cost.wood, cost.scrap / 2)
        );
        assert!(run.belonging(bench.id).is_none());
    }
}
