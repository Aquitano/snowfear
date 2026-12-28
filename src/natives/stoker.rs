//! `Breed::Stoker`. It carries the fire of the works in a basket on its back. When it falls, the fire
//! gets out: a circle on the ground says how far, and it burns those of its own kind as well. So one
//! shoots it from a distance, or while it walks among the others.

use bevy::prelude::*;

use crate::{
    art::Art,
    bosses::{Omen, Reach, omen},
    effects::spray,
    ground::Ground,
    iso::{Layer, Pos},
    run::Run,
    sound::{Cue, CueAt},
    stops::AtStop,
    strangers::Stranger,
};

/// Seconds from its last breath to the burst, tiles, and what it does to people and to the others.
const WARNS: f32 = 1.0;
const FAR: f32 = 2.2;
const DAMAGE: f32 = 20.0;
const BURNS_OTHERS: f32 = 14.0;
/// For how long they go on burning, in seconds.
const CATCH_FIRE: f32 = 2.0;

/// Bursts when nothing is left, and counts for whoever has killed it.
#[derive(Component)]
pub struct Fuse {
    pub left: f32,
    by: Option<usize>,
}

/// The fire gets out of one that falls. It warns before it bursts.
pub fn spill(
    commands: &mut Commands,
    art: &Art,
    cues: &mut MessageWriter<CueAt>,
    other: &Stranger,
    at: Pos,
) {
    let blow = Omen {
        reach: Reach::Circle(FAR),
        left: WARNS,
        damage: DAMAGE,
        push: 7.0,
    };
    omen(commands, art, at.tile, blow);
    let by = other.struck_by;
    commands.spawn((crate::InRun, AtStop, Fuse { left: WARNS, by }, at));
    cues.write(Cue::BoilerWarns.at(at.tile));
}

pub(super) fn act(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    run: Res<Run>,
    mut cues: MessageWriter<CueAt>,
    mut fuses: Query<(Entity, &mut Fuse, &Pos), Without<Stranger>>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || !run.is_docked() {
        return;
    }
    let mut bursts = Vec::new();
    for (entity, mut fuse, at) in &mut fuses {
        fuse.left -= dt;
        if fuse.left <= 0.0 {
            commands.entity(entity).despawn();
            bursts.push((fuse.by, *at));
        }
    }
    bursts.sort_by(|a, b| crate::iso::by_place(&a.1, &b.1));
    for (by, from) in bursts {
        let sparks = Color::srgb(2.4, 0.9, 0.2);
        spray(&mut commands, &art, from, Layer::NearSide, sparks, 44);
        cues.write(Cue::Boom.at(from.tile));
        for (mut other, at) in &mut strangers {
            let away = at.tile - from.tile;
            let is_met = away.length() < FAR && !other.aboard && other.health() > 0.0;
            if is_met && ground.is_clear(from.tile, at.tile) {
                other.hurt(BURNS_OTHERS, away.normalize_or_zero() * 6.0, false, by);
                other.burns = other.burns.max(CATCH_FIRE);
            }
        }
    }
}
