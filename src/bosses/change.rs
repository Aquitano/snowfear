//! What the big ones of the waste, the city, the ice and the institute share: moves that come by lot, those
//! they call, and what goes round them once they have changed.

use bevy::prelude::*;

use crate::{
    art::Art,
    dice::Dice,
    effects::{ring, speck, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    lamps::Soft,
    run::Run,
    stops::AtStop,
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
    view::Glow,
};

/// One of the moves that are possible now, by lot, and never the same twice in a row.
pub(super) fn draw(run: &mut Run, moves: &[(u8, bool)], last: u8) -> Option<u8> {
    let open: Vec<u8> = moves
        .iter()
        .filter(|(kind, is_possible)| *is_possible && *kind != last)
        .map(|(kind, _)| *kind)
        .collect();
    (!open.is_empty()).then(|| open[run.rng.index(open.len())])
}

/// Two of them, or three for a crew of three and more, come out of the snow some steps away.
pub(super) fn call(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    run: &mut Run,
    (breed, prey): (Breed, Vec2),
) {
    const FAR: std::ops::Range<f32> = 6.0..8.5;
    const STANDS_FOR: f32 = 1.2;
    let mut wanted = 2 + usize::from(run.players() > 2);
    for _ in 0..40 {
        let turn = Vec2::from_angle(run.rng.f32() * std::f32::consts::TAU);
        let at = prey + turn * (FAR.start + run.rng.f32() * (FAR.end - FAR.start));
        let is_free = Ground::body_cells(at)
            .iter()
            .all(|cell| ground.is_open(*cell, false) && !ground.indoors.contains(cell));
        if wanted == 0 || !is_free || ground.waypoint(at, prey, false, None).is_none() {
            continue;
        }
        wanted -= 1;
        let snow = Color::srgb(0.8, 0.87, 0.95);
        let there = Pos::at(at, 0.0);
        spray(commands, art, there, Layer::NearSide, snow, 24);
        ring(commands, art, there, Layer::NearSide, snow, 1.4);
        let other = new_stranger(breed, false).hunt_at_once().stare(STANDS_FOR);
        spawn_stranger(commands, art, at, 0.0, other).insert(AtStop);
    }
}

/// One of the lights that go round a big one.
#[derive(Component)]
pub(super) struct Orbits {
    of: Entity,
    turn: f32,
    far: f32,
    height: f32,
}

/// So many of them, this far from its middle and this high.
pub(super) fn surround(
    commands: &mut Commands,
    art: &Art,
    (of, at): (Entity, Pos),
    color: Vec3,
    (count, far, height): (u32, f32, f32),
) {
    for index in 0..count {
        let bright = color * 2.6;
        let mut light = commands.spawn((
            AtStop,
            speck(art, Color::srgb(bright.x, bright.y, bright.z), 4.0),
            Orbits {
                of,
                turn: index as f32 / count as f32 * std::f32::consts::TAU,
                far,
                height: height + (index % 3) as f32 * 5.0,
            },
            at,
            Layer::NearSide,
            Nudge(1.0),
        ));
        if index % 2 == 0 {
            light.insert((Soft, Glow::new(color, 60.0, 1.3).flickers(0.1)));
        }
    }
}

pub(super) fn orbit(
    mut commands: Commands,
    time: Res<Time>,
    bosses: Query<(&Stranger, &Pos), Without<Orbits>>,
    mut lights: Query<(Entity, &mut Orbits, &mut Pos)>,
) {
    const TURNS: f32 = 2.4;
    for (entity, mut light, mut at) in &mut lights {
        let Some((boss, middle)) = bosses.get(light.of).ok().filter(|it| it.0.health() > 0.0)
        else {
            commands.entity(entity).despawn();
            continue;
        };
        light.turn = (light.turn + TURNS * time.delta_secs()) % std::f32::consts::TAU;
        at.tile = middle.tile + Vec2::from_angle(light.turn) * light.far;
        // Through the ice they shine as well.
        at.height = middle.height + if boss.is_under() { 1.0 } else { light.height };
    }
}
