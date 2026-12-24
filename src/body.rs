//! Whoever has been drawn as a figure: legs that go one way, an upper body that is turned another way,
//! and what it holds.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    arms::Gun,
    art::{
        Art, Look,
        creatures::Guise,
        figures::{Figures, Half, Legs, Pose, Tool},
    },
    iso::{Layer, Nudge, Pos, project},
    player::direction_index,
    wardrobe::Skin,
};

/// What the body does in this moment. Directions count in eighths of a turn.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Stance {
    pub skin: Skin,
    pub guise: Option<Guise>,
    pub way: u8,
    pub legs: Legs,
    pub facing: u8,
    pub pose: Pose,
    pub tool: Option<Tool>,
    /// Pixels by which a shot or loading moves the gun, y up.
    pub shift: Vec2,
    pub color: Color,
    pub is_dead: bool,
}

impl Stance {
    pub fn of(skin: Skin) -> Self {
        Self {
            skin,
            guise: None,
            way: 1,
            legs: Legs::Stand,
            facing: 1,
            pose: Pose::Idle,
            tool: None,
            shift: Vec2::ZERO,
            color: Color::WHITE,
            is_dead: false,
        }
    }

    pub fn look(&self) -> Look {
        let half = match self.is_dead {
            true => Half::Dead,
            false => Half::Legs(self.legs),
        };
        self.figure(half, self.way)
    }

    fn figure(&self, half: Half, direction: u8) -> Look {
        Look::Figure {
            skin: self.skin,
            guise: self.guise,
            half,
            direction,
        }
    }
}

/// The legs under a body that is turned this way: their direction, and what they do. Nobody looks
/// over their own shoulder, they walk backwards instead.
pub fn legs_under(facing: u8, way: u8, tiles: f32) -> (u8, Legs) {
    let apart = (way + 8 - facing) % 8;
    let is_backwards = (3..=5).contains(&apart);
    let turned = if is_backwards { (way + 4) % 8 } else { way };
    (turned, Legs::after(tiles, is_backwards))
}

/// What is drawn over the legs of somebody.
#[derive(Component)]
pub struct Above {
    pub of: Entity,
    is_tool: bool,
}

pub fn spawn_above(commands: &mut Commands, art: &Art, of: Entity) {
    for (is_tool, nudge) in [(false, 0.3), (true, 0.5)] {
        commands.spawn((
            crate::InRun,
            Above { of, is_tool },
            Pos::default(),
            Layer::Train,
            Nudge(nudge),
            Visibility::Hidden,
            art.sprite(Look::Dot),
        ));
    }
}

/// Moves a place by pixels of the screen, x to the right and y up.
pub fn on_screen_by(pos: Pos, by: Vec2) -> Pos {
    Pos {
        tile: pos.tile + Vec2::new(by.x, -by.x) / 32.0,
        height: pos.height + by.y,
    }
}

/// Tiles from the body to the muzzle.
pub const MUZZLE_AHEAD: f32 = 0.7;

/// Where a shot leaves the gun, in front of the body and as high as it is drawn.
pub fn muzzle(figures: &Figures, skin: Skin, gun: Gun, at: Pos, facing: Vec2) -> Pos {
    let direction = direction_index(facing);
    let tip = figures.tip(skin, Tool::Gun(gun), Pose::with(gun), direction);
    ahead_at(tip, at, facing)
}

/// The place that far in front of a body which is drawn at the tip of its gun.
pub fn ahead_at(tip: Option<Vec2>, at: Pos, facing: Vec2) -> Pos {
    let ahead = Pos {
        tile: at.tile + facing * MUZZLE_AHEAD,
        ..at
    };
    let tip = tip.unwrap_or(project(facing * MUZZLE_AHEAD, 17.0));
    on_screen_by(ahead, tip - project(facing * MUZZLE_AHEAD, 0.0))
}

pub fn dress(
    mut commands: Commands,
    art: Res<Art>,
    figures: Res<Figures>,
    mut people: Query<(&Stance, &Pos, &Layer, &mut Sprite, &mut Anchor), Without<Above>>,
    mut above: Query<(
        Entity,
        &Above,
        &mut Pos,
        &mut Layer,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    for (stance, _, _, mut sprite, mut anchor) in &mut people {
        art.repaint(stance.look(), stance.color, &mut sprite, &mut anchor);
    }
    for (entity, part, mut pos, mut layer, mut sprite, mut anchor, mut visibility) in &mut above {
        let Ok((stance, at, on, ..)) = people.get(part.of) else {
            commands.entity(entity).despawn();
            continue;
        };
        let look = |pose: Pose| match (part.is_tool, stance.tool) {
            _ if stance.is_dead => None,
            (false, _) => Some(stance.figure(Half::Body(pose), stance.facing)),
            (true, tool) => tool.map(|tool| Look::Carried {
                skin: stance.skin,
                tool,
                pose,
                direction: stance.facing,
            }),
        };
        let swinging = match (stance.pose, stance.legs) {
            (Pose::Idle | Pose::Breathing, Legs::Walk(step)) => look(Pose::Swings(step)),
            _ => None,
        };
        let is_drawn = |look: &Look| art.has(*look);
        let look = swinging
            .filter(is_drawn)
            .or_else(|| look(stance.pose).filter(is_drawn));
        let Some(look) = look else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let (wanted, stands_at) = art.sprite(look);
        if sprite.image != wanted.image || sprite.color != stance.color {
            *sprite = Sprite {
                color: stance.color,
                ..wanted
            };
        }
        // All parts stand on the same place, so that they are put on the same pixel.
        let shift = if part.is_tool {
            stance.shift
        } else {
            Vec2::ZERO
        };
        let moves = figures.moves(stance.legs, stance.way) + shift.round();
        anchor.set_if_neq(Anchor(stands_at.0 - moves / art.size(look)));
        *pos = *at;
        layer.set_if_neq(*on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legs_never_turn_farther_than_a_quarter_from_the_body() {
        for facing in 0..8 {
            for way in 0..8 {
                let (turned, _) = legs_under(facing, way, 0.0);
                let apart = (turned + 8 - facing) % 8;
                assert!(apart <= 2 || apart >= 6, "{facing} {way}");
            }
        }
    }
}
