//! `Breed::Subject`. Whatever hurts it, it gets used to: after a few blows its hide shrugs that kind off
//! for a while, and glows in a colour that says which. The other kinds still hurt it as before, and as
//! soon as one of them gets to it, it forgets the first.

use bevy::prelude::*;

use crate::{
    art::Art,
    effects::{Say, ring},
    iso::{Born, Layer, Pos, by_turn},
    sound::{Cue, CueAt},
    strangers::{BROTH, Breed, Stranger},
    view::Glow,
};

/// How much of one kind it takes until it is used to it, less than half of what it has.
const HARDENS_AFTER: f32 = 8.0;
const STAYS_HARD: f32 = 4.0;
/// The share that still gets through then.
const SHRUGGED: f32 = 0.15;

/// The kinds of hits that it tells apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Harm {
    Bar,
    Bullets,
    Fire,
}

impl Harm {
    /// How it glows once it is used to that, and what one says about it.
    fn looks(self) -> (Vec3, &'static str) {
        match self {
            Harm::Bar => (Vec3::new(1.0, 0.8, 0.12), "It has got used to the bar."),
            Harm::Bullets => (Vec3::new(0.2, 0.45, 1.0), "It has got used to bullets."),
            Harm::Fire => (Vec3::new(1.0, 0.16, 0.05), "It has got used to fire."),
        }
    }
}

/// What it has felt so far, and what it does not feel any more.
#[derive(Default, Debug)]
pub struct Hide {
    felt: [f32; 3],
    against: Option<Harm>,
    left: f32,
    /// The last hit did next to nothing.
    pub has_shrugged: bool,
    has_hardened: bool,
}

impl Hide {
    pub fn lets_through(&mut self, harm: Harm, damage: f32) -> f32 {
        self.has_shrugged = self.against == Some(harm);
        if self.has_shrugged {
            return damage * SHRUGGED;
        }
        self.felt[harm as usize] += damage;
        damage
    }

    /// The colour of all of it while it is hard.
    pub fn tint(&self) -> Option<Color> {
        let glow = self.against?.looks().0 * 1.5 + 0.35;
        Some(Color::srgb(glow.x, glow.y, glow.z))
    }

    /// Returns what it has just got used to. A whole load of shot counts before that.
    fn go_on(&mut self, dt: f32) -> Option<Harm> {
        self.left -= dt;
        if self.left <= 0.0 {
            self.against = None;
            self.has_shrugged = false;
        }
        let kinds = [Harm::Bar, Harm::Bullets, Harm::Fire];
        let harm = kinds
            .into_iter()
            .find(|harm| self.felt[*harm as usize] >= HARDENS_AFTER)?;
        self.felt = [0.0; 3];
        self.against = Some(harm);
        self.left = STAYS_HARD;
        self.has_hardened = true;
        Some(harm)
    }
}

pub(super) fn act(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut strangers: Query<(&mut Stranger, &mut Glow, &Pos, &Born, &Layer)>,
) {
    let dt = time.delta_secs().min(0.05);
    // One line for the first of them is enough. After that the colours say it.
    let mut is_known = strangers.iter().any(|(it, ..)| it.hide.has_hardened);
    let in_order = strangers.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
    for (mut other, mut glow, at, _, layer) in in_order {
        if other.breed != Breed::Subject || !other.can_be_hurt() {
            continue;
        }
        let hardens = other.hide.go_on(dt);
        glow.color = other.hide.against.map_or(BROTH, |harm| harm.looks().0);
        let Some((color, line)) = hardens.map(Harm::looks) else {
            continue;
        };
        let color = Color::srgb(color.x * 2.0, color.y * 2.0, color.z * 2.0);
        ring(&mut commands, &art, *at, *layer, color, 1.3);
        cues.write(Cue::IceCracks.at(at.tile));
        if !std::mem::replace(&mut is_known, true) {
            say.write(Say::new(format!("{line} Hit it with something else.")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_has_hurt_it_stops_hurting_it_until_something_else_does() {
        let mut hide = Hide::default();
        // All of one load of shot gets through.
        assert_eq!(hide.lets_through(Harm::Bullets, 20.0), 20.0);
        assert_eq!(hide.go_on(0.01), Some(Harm::Bullets));
        assert!(hide.lets_through(Harm::Bullets, 4.0) < 1.0 && hide.has_shrugged);
        assert_eq!(hide.lets_through(Harm::Bar, HARDENS_AFTER), HARDENS_AFTER);
        assert_eq!(hide.go_on(0.01), Some(Harm::Bar));
        assert_eq!(hide.lets_through(Harm::Bullets, 4.0), 4.0);
        hide.go_on(STAYS_HARD);
        assert_eq!(hide.lets_through(Harm::Bar, 3.0), 3.0, "it forgets");
    }
}
