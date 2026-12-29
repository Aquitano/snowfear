//! What the big ones do that nobody else does. Each of them has a file with a system of its own, which
//! keeps the place in its fight in a `Bout`. While a move goes on, `Stranger::perform` holds the
//! ordinary hunt back.
//!
//! Every blow is announced by an `Omen` on the ground, so whoever watches can always get out of it.

mod breakwater;
mod change;
mod crevasse;
mod custodian;
mod flooded;
mod foundry;
mod mind;
pub(crate) mod moves;
mod observatory;
mod sawmill;
pub(crate) mod signals;
mod skyline;
mod vault;

#[cfg(test)]
pub use custodian::is_open;
#[cfg(test)]
pub use custodian::rams;
pub use custodian::{
    hall::{HotRod, show_beam},
    hangs, melts, rig,
};
pub(crate) use foundry::free_way;
pub use vault::{Tank, crack_tank, tank};

#[cfg(test)]
pub use foundry::Slag;

use bevy::{ecs::schedule::ScheduleConfigs, ecs::system::ScheduleSystem, prelude::*};

use crate::{
    art::Art,
    effects::{Effects, Particle, Say, flash, ring, speck},
    iso::{Layer, Nudge, Pos, by_place},
    player::{Player, hurt},
    run::{Run, Toll},
    sound::By,
    stops::AtStop,
    strangers::Breed,
};

/// Where a boss is in its fight. What the numbers mean is up to its own file.
#[derive(Component, Debug, Default)]
pub struct Bout {
    /// Rises when it has lost enough health, and changes what it does.
    pub phase: u8,
    /// Which of its moves is on, and how far.
    pub step: u8,
    /// Seconds until the next step.
    pub clock: f32,
    /// Moves so far, to go through them in turn.
    pub count: u32,
    /// What the move is aimed at.
    pub aim: Vec2,
    /// A distant shooter, and whether the answering move has started.
    pub reply: Option<(usize, bool)>,
}

impl Bout {
    /// Whether it has noticed somebody and done anything about it.
    pub fn has_begun(&self) -> bool {
        self.phase > 0 || self.step > 0 || self.count > 0
    }
}

/// The shares of its health at which a big one changes what it does, for the picture.
pub fn phases(breed: Breed) -> &'static [f32] {
    match breed {
        Breed::Smelter => &[foundry::HOT],
        Breed::Sawyer => &[sawmill::RAGES],
        Breed::Stargazer => &[observatory::DESPERATE],
        Breed::Icebound => &[breakwater::SHEDS],
        Breed::Drowned => &[flooded::HURRIES],
        Breed::Tenant => &[skyline::GLASS_BELOW, skyline::DARK_BELOW],
        Breed::Maw => &crevasse::PHASES,
        Breed::Specimen => &vault::PHASES,
        Breed::Custodian => &custodian::PHASES,
        _ => &[],
    }
}

/// The ground that a blow meets, seen from the place of its `Omen`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reach {
    Circle(f32),
    /// Safe inside the first and outside the second.
    Ring(f32, f32),
    /// From the place of the omen this far, and so wide to both sides.
    Lane {
        along: Vec2,
        half: f32,
    },
}

impl Reach {
    pub fn holds(self, from: Vec2, at: Vec2) -> bool {
        let away = at - from;
        match self {
            Reach::Circle(far) => away.length() <= far,
            Reach::Ring(near, far) => (near..=far).contains(&away.length()),
            Reach::Lane { along, half } => {
                // Without a length it would be everywhere.
                let Some(way) = along.try_normalize() else {
                    return false;
                };
                (0.0..=along.length()).contains(&away.dot(way)) && away.perp_dot(way).abs() <= half
            }
        }
    }

    /// Places along its edge, about so many tiles apart.
    fn edge(self, apart: f32) -> Vec<Vec2> {
        let round = |far: f32| {
            let count = (far * std::f32::consts::TAU / apart).ceil().max(6.0) as u32;
            (0..count).map(move |index| {
                let share = index as f32 / count as f32;
                Vec2::from_angle(share * std::f32::consts::TAU) * far
            })
        };
        match self {
            Reach::Circle(far) => round(far).collect(),
            Reach::Ring(near, far) => round(near).chain(round(far)).collect(),
            Reach::Lane { along, half } => {
                let side = along.normalize_or_zero().perp() * half;
                let count = (along.length() / apart).ceil().max(1.0) as u32;
                (0..=count)
                    .map(|index| along * (index as f32 / count as f32))
                    .flat_map(|at| [at - side, at + side])
                    .collect()
            }
        }
    }
}

/// A blow that has been announced. Dashing gets one through it, like through any other.
#[derive(Component, Clone, Copy, Debug)]
pub struct Omen {
    pub reach: Reach,
    /// Seconds until it strikes.
    pub left: f32,
    pub damage: f32,
    /// Tiles per second, away from its place.
    pub push: f32,
}

/// Announces a blow, and draws its edge on the ground until it comes.
pub fn omen(commands: &mut Commands, art: &Art, at: Vec2, omen: Omen) -> Entity {
    let red = Color::srgb(2.6, 0.5, 0.25);
    for edge in omen.reach.edge(0.45) {
        commands.spawn((
            speck(art, red, 3.0),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: omen.left,
            },
            Pos::at(at + edge, 1.0),
            Layer::NearSide,
            Nudge(-0.5),
        ));
    }
    commands
        .spawn((crate::InRun, AtStop, omen, Pos::at(at, 0.0)))
        .id()
}

/// All that bosses decide, one after the other.
pub fn fight() -> ScheduleConfigs<ScheduleSystem> {
    (
        (
            custodian::fight,
            custodian::hall::live,
            custodian::hall::harm,
        )
            .chain(),
        mind::arrive,
        foundry::fight(),
        (sawmill::fight, sawmill::topple).chain(),
        observatory::fight,
        breakwater::fight,
        (flooded::fight, flooded::gush).chain(),
        skyline::fight,
        crevasse::fight,
        vault::fight(),
        change::orbit,
    )
        .chain()
}

/// A guard must still be standing at the end of its warning. Static traps
/// and the plant's pressure waves can finish independently of their source.
#[derive(Component)]
pub struct AimedBy(pub Entity);

/// The announced blows come down.
pub fn strike(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    ground: Res<crate::ground::Ground>,
    mut omens: Query<
        (
            Entity,
            &mut Omen,
            &Pos,
            Has<custodian::Pressure>,
            Option<&AimedBy>,
            Option<&signals::Signal>,
        ),
        Without<Player>,
    >,
    enemies: Query<&crate::strangers::Stranger>,
    mut players: Query<(&mut Player, &Pos)>,
) {
    let dt = time.delta_secs();
    let mut due = Vec::new();
    for (entity, mut omen, at, blocked_by_cover, gunner, signal) in &mut omens {
        if let Some(owner) = gunner
            && !enemies.get(owner.0).is_ok_and(|it| it.is_steady())
        {
            commands.entity(entity).despawn();
            continue;
        }
        // It only shows where something burns.
        if signal.is_some_and(|it| matches!(it, signals::Signal::Beam | signals::Signal::Heat)) {
            continue;
        }
        omen.left -= dt;
        if omen.left <= 0.0 {
            due.push((
                entity,
                *omen,
                *at,
                blocked_by_cover || gunner.is_some(),
                signal.copied(),
            ));
        }
    }
    if due.is_empty() {
        return;
    }
    due.sort_by(|a, b| by_place(&a.2, &b.2));
    let turn = run.turn();
    let mut people: Vec<_> = players.iter_mut().collect();
    people.sort_by_key(|(player, _)| player.who);
    for (entity, omen, from, blocked_by_cover, signal) in due {
        commands.entity(entity).despawn();
        // Whoever runs along that lane does the harm.
        if omen.damage == 0.0 {
            continue;
        }
        if let Some(signal) = signal {
            signals::impact(&mut commands, &art, from, omen.reach, signal);
        }
        let size = match omen.reach {
            Reach::Circle(far) | Reach::Ring(_, far) => far,
            Reach::Lane { half, .. } => half,
        };
        // Six jets at once would be six lights in one place.
        if signal != Some(signals::Signal::Steam) {
            let dust = Color::srgb(0.8, 0.85, 0.9);
            ring(&mut commands, &art, from, Layer::NearSide, dust, size);
            let light = Vec3::new(1.0, 0.6, 0.3);
            flash(&mut commands, from, light, 80.0, 2.0, 0.2);
        }
        effects.jolt(3.0);
        for (player, at) in &mut people {
            if player.aboard
                || !omen.reach.holds(from.tile, at.tile)
                || (blocked_by_cover && !ground.is_clear(from.tile, at.tile))
            {
                continue;
            }
            run.turn_to(player.who);
            let push = (at.tile - from.tile).normalize_or(Vec2::Y) * omen.push;
            let damage = (omen.damage, Toll::Strangers);
            hurt(
                &mut commands,
                &art,
                &mut run,
                player,
                &mut effects,
                &mut say,
                &mut cues,
                **at,
                damage,
                push,
            );
        }
    }
    run.turn_to(turn);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_meets_only_the_ground_it_was_announced_on() {
        let from = Vec2::new(3.0, 4.0);
        let holds = |reach: Reach, x: f32, y: f32| reach.holds(from, from + Vec2::new(x, y));
        assert!(holds(Reach::Circle(2.0), 1.9, 0.0) && !holds(Reach::Circle(2.0), 1.6, 1.6));
        assert!(holds(Reach::Ring(1.0, 2.0), 1.5, 0.0) && !holds(Reach::Ring(1.0, 2.0), 0.5, 0.0));
        let lane = Reach::Lane {
            along: Vec2::X * 5.0,
            half: 0.5,
        };
        assert!(holds(lane, 4.0, 0.4));
        assert!(!holds(lane, 4.0, 0.6) && !holds(lane, 5.5, 0.0) && !holds(lane, -0.5, 0.0));
    }
}
