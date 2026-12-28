//! Strike a striped stand with the bar. The drops are the same as the
//! original battery. The part that comes loose has a life of its own.
//! All contacts use fixed steps and real cover, including in co-op.

mod show;

use super::*;
use crate::{
    iso::{Born, by_turn},
    lamps::Soft,
    steps::{PER_SECOND, SECONDS},
};
use bevy::sprite::Anchor;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reaction {
    Warm,
    Blow,
    Roll,
    Arc,
    Burst,
    Snare,
    Lure,
    Freeze,
    Pull,
}

// Put the effect in the prompt so it is possible to plan a swing
// without having seen this piece of machinery before.
fn label(stop: Stop) -> (&'static str, Reaction) {
    use Reaction::*;
    use Stop::*;
    match stop {
        Halt => ("Open the grate for heat", Warm),
        ColdStore => ("Vent a jet of steam", Blow),
        Yard => ("Roll the steel coil", Roll),
        Signals => ("Short the coil to stun", Arc),
        Pit => ("Light the powder fuse", Burst),
        Village => ("Spill sticky sap", Snare),
        Glasshouse => ("Release the warm blooms", Warm),
        Timber => ("Send the logs rolling", Roll),
        Lake => ("Set a fishing net", Snare),
        Camp => ("Fire a decoy flare", Lure),
        Post => ("Blow them back with the fan", Blow),
        Express => ("Fly a decoy kite", Lure),
        Parking => ("Release the wheels", Roll),
        Boulevard => ("Project a decoy", Lure),
        TowerBlock => ("Short the fuses to stun", Arc),
        IceShelf => ("Scatter freezing crystals", Freeze),
        Caravan => ("Spill burning lamp oil", Warm),
        DrillCamp => ("Arm a frost charge", Burst),
        Laboratory => ("Pull them into the lens", Pull),
        Array => ("Shock them with the aerial", Arc),
        Ward => ("Release sleeping gas", Snare),
        _ => unreachable!("only the districts have salvage"),
    }
}

pub fn hint(stop: Stop) -> (&'static str, Color) {
    let (verb, action) = label(stop);
    let rgb = action.colour(stop);
    (verb, Color::srgb(rgb.x, rgb.y, rgb.z))
}

impl Reaction {
    fn colour(self, stop: Stop) -> Vec3 {
        match self {
            Self::Arc => Vec3::new(0.35, 0.94, 1.),
            Self::Blow => Vec3::new(0.74, 0.88, 1.),
            Self::Lure if stop == Stop::Boulevard => Vec3::new(1., 0.26, 0.64),
            Self::Warm if stop != Stop::Glasshouse => Vec3::new(1., 0.44, 0.12),
            Self::Roll => Vec3::new(1., 0.74, 0.27),
            _ => districts::colour(stop.land()),
        }
    }

    fn duration(self) -> u32 {
        match self {
            Self::Warm | Self::Lure => 8 * PER_SECOND,
            Self::Snare => 6 * PER_SECOND,
            Self::Blow | Self::Freeze => PER_SECOND / 2,
            Self::Roll => PER_SECOND,
            Self::Arc => PER_SECOND * 2,
            Self::Burst => FUSE + 1,
            Self::Pull => HOLD + 1,
        }
    }

    fn radius(self) -> f32 {
        match self {
            Self::Warm | Self::Snare => 2.85,
            Self::Blow => 6.,
            Self::Roll => 1.02,
            Self::Arc => 4.5,
            Self::Burst | Self::Freeze | Self::Pull => 5.,
            Self::Lure => 8.,
        }
    }
}

const FUSE: u32 = PER_SECOND * 3 / 2;
const HOLD: u32 = PER_SECOND * 2;

#[derive(Component)]
pub(crate) struct Released {
    stop: Stop,
    what: Reaction,
    owner: usize,
    ticks: u32,
    along: Vec2,
    hit: Vec<Entity>,
    picture: Option<Look>,
}

impl Released {
    fn new(stop: Stop, along: Vec2, owner: usize) -> Self {
        Self {
            stop,
            what: label(stop).1,
            owner,
            ticks: 0,
            along,
            hit: Vec::new(),
            picture: None,
        }
    }

    /// The floor painter needs the same radius and lifetime as contacts.
    pub fn footprint(&self) -> (Stop, f32, f32) {
        (
            self.stop,
            self.what.radius(),
            self.ticks as f32 / self.what.duration() as f32,
        )
    }

    fn pose(&self) -> Option<Look> {
        use Stop::*;
        let frame = self.ticks / 4;
        Some(match self.stop {
            Yard | Timber | Parking => {
                let eighth = player::direction_index(self.along);
                let forward = (frame % 4) as u8;
                let spin = if eighth < 4 {
                    forward
                } else {
                    (4 - forward) % 4
                };
                Look::Roller(self.stop.land(), spin, eighth % 4)
            }
            Glasshouse => Look::Bloom((self.ticks / 13).min(3) as u8),
            Boulevard => Look::Skater((frame % 8) as u8, self.along.x > self.along.y),
            Camp | Express | Pit | DrillCamp | Laboratory | Halt | Caravan => {
                Look::Released(self.stop)
            }
            _ => return None,
        })
    }

    fn reaches(&self, ground: &Ground, base: Vec2, to: Vec2) -> bool {
        let v = to - base;
        if v.length_squared() > self.what.radius().powi(2) {
            return false;
        }
        if self.what == Reaction::Blow
            && v.length_squared() > 0.8
            && v.dot(self.along) < v.length() * 0.68
        {
            return false;
        }
        ground.is_clear(base, to)
    }

    // One contact for a rolling load or a trap. The three discharges
    // of a coil, in contrast, can keep a guard interrupted.
    fn pulses(&self) -> bool {
        match self.what {
            Reaction::Warm => false,
            Reaction::Blow | Reaction::Freeze => self.ticks == 0,
            Reaction::Arc => self.ticks.is_multiple_of(40),
            Reaction::Burst => self.ticks == FUSE,
            Reaction::Snare | Reaction::Lure => self.ticks.is_multiple_of(12),
            Reaction::Roll => true,
            Reaction::Pull => self.ticks.is_multiple_of(6),
        }
    }

    fn touch(&mut self, id: Entity, foe: &mut Stranger, at: Vec2, base: Vec2) {
        let delta = at - base;
        let away = delta.normalize_or(self.along);
        let owner = Some(self.owner);
        if matches!(self.what, Reaction::Roll | Reaction::Snare) {
            if self.hit.contains(&id) {
                return;
            }
            self.hit.push(id);
        }
        match self.what {
            Reaction::Roll => foe.hurt(35., self.along * 17., true, owner),
            Reaction::Blow => foe.hurt(12., away * 26., true, owner),
            Reaction::Arc => {
                foe.hurt(7., Vec2::ZERO, false, owner);
                foe.stagger(0.83);
            }
            Reaction::Burst => {
                if self.stop == Stop::DrillCamp {
                    foe.chill();
                    foe.hurt(32., away * 14., true, owner);
                } else {
                    foe.hurt(52., away * 19., true, owner);
                }
            }
            Reaction::Snare => match self.stop {
                Stop::Village => foe.chill(),
                Stop::Lake => foe.stagger(2.6),
                _ => foe.stagger(3.8),
            },
            Reaction::Lure if foe.can_be_called() => foe.call_to(base, 0.62),
            Reaction::Freeze => {
                foe.chill();
                foe.stagger(1.35);
            }
            Reaction::Pull if self.ticks == HOLD => foe.hurt(24., away * 19., true, owner),
            Reaction::Pull => foe.hurt(0., -away * delta.length().min(1.) * 3.6, false, owner),
            Reaction::Lure | Reaction::Warm => {}
        }
    }
}

pub fn release(commands: &mut Commands, art: &Art, stop: Stop, hit: Vec2, way: Vec2, owner: usize) {
    let mut body = Released::new(stop, way, owner);
    let lamp = body.light();
    let picture = body.pose();
    body.picture = picture;
    let mut entity = commands.spawn((
        AtStop,
        body,
        Pos::at(hit, 0.),
        Layer::NearSide,
        Nudge(0.13),
        Soft,
        Visibility::default(),
        lamp,
    ));
    if let Some(look) = picture {
        entity.insert(art.sprite(look));
    }
}

pub fn live(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<Run>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut cues: MessageWriter<By>,
    mut pieces: Query<(
        Entity,
        &Born,
        &mut Released,
        &mut Pos,
        &mut Glow,
        Option<(&mut Sprite, &mut Anchor)>,
    )>,
    people: Query<(&Player, &Pos), Without<Released>>,
    mut enemies: Query<(Entity, &mut Stranger, &Pos), Without<Released>>,
) {
    if pieces.is_empty() || time.delta_secs() <= 0. || !run.is_docked() {
        return;
    }
    // A second machine can change the mood or last attacker set by the
    // first. The same one has to go last on both sides of a co-op game.
    let ordered = pieces.iter_mut().sort_by::<(&Pos, &Born)>(by_turn);
    for (entity, _, mut wave, mut pos, mut lamp, sprite) in ordered {
        if wave.what == Reaction::Roll {
            let next = pos.tile + wave.along * 9. * SECONDS;
            if !ground.is_open(next.floor().as_ivec2(), false) || !ground.is_clear(pos.tile, next) {
                spray(
                    &mut commands,
                    &art,
                    *pos,
                    Layer::NearSide,
                    hint(wave.stop).1,
                    10,
                );
                cues.write(by(Cue::FrameRattles));
                commands.entity(entity).despawn();
                continue;
            }
            pos.tile = next;
        }
        if wave.what == Reaction::Warm {
            for (p, at) in &people {
                if !p.aboard
                    && run.person(p.who).is_some_and(|p| p.fallen.is_none())
                    && wave.reaches(&ground, pos.tile, at.tile)
                {
                    run.on_turn_of(p.who, |run| run.warm(6. * SECONDS));
                }
            }
        } else if wave.pulses() {
            for (id, mut foe, at) in &mut enemies {
                if !foe.aboard
                    && !foe.is_boss()
                    && foe.can_be_hurt()
                    && wave.reaches(&ground, pos.tile, at.tile)
                {
                    wave.touch(id, &mut foe, at.tile, pos.tile);
                    if wave.what == Reaction::Arc {
                        show::arc(&mut commands, &art, pos.tile, at.tile);
                    }
                }
            }
        }
        *lamp = wave.light();
        if let Some((mut picture, mut anchor)) = sprite
            && let Some(look) = wave.pose()
            && wave.picture != Some(look)
        {
            art.repaint(look, Color::WHITE, &mut picture, &mut anchor);
            wave.picture = Some(look);
        }
        wave.show(&mut commands, &art, &ground, &mut cues, &mut pos);
        wave.ticks += 1;
        if wave.ticks >= wave.what.duration() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        expedition::album::STAMPS,
        strangers::{Breed, new_stranger},
    };
    use Stop::*;
    use std::collections::HashSet;

    #[test]
    fn one_prompt_per_machine_and_no_reaction_through_a_wall() {
        let mut words = HashSet::new();
        let base = Vec2::new(15.5, 12.5);
        let mut ground = Ground::default();
        for stamp in STAMPS {
            let stop = stamp.stop;
            let block = IVec2::new(16, 12);
            ground.stop = Some(stop);
            let wave = Released::new(stop, Vec2::X, 0);
            let to = base + Vec2::X;
            assert!(words.insert(label(stop).0), "{stop:?}");
            assert!(wave.reaches(&ground, base, to), "{stop:?}");
            ground.cover.insert(block);
            assert!(!wave.reaches(&ground, base, to), "{stop:?}");
            ground.cover.remove(&block);
            let out = base + Vec2::X * (wave.what.radius() + 0.1);
            assert!(!wave.reaches(&ground, base, out), "{stop:?}");
        }
        let jet = Released::new(Post, Vec2::X, 0);
        assert!(jet.reaches(&ground, base, base + Vec2::X * 5.));
        assert!(!jet.reaches(&ground, base, base - Vec2::X * 2.));
        assert!(!jet.reaches(&ground, base, base + Vec2::Y * 2.));
    }

    fn strike(stop: Stop) -> Stranger {
        let mut foe = new_stranger(Breed::Walker, false).hunt_at_once();
        let mut wave = Released::new(stop, Vec2::X, 0);
        for i in 0..wave.what.duration() {
            wave.ticks = i;
            if wave.pulses() {
                wave.touch(Entity::PLACEHOLDER, &mut foe, Vec2::X, Vec2::ZERO);
            }
        }
        foe
    }

    #[test]
    fn a_rolling_load_hits_once_a_live_coil_three_times_and_the_lens_releases() {
        let full = new_stranger(Breed::Walker, false).health();
        for (stop, damage) in [
            (Yard, 35.),
            (Parking, 35.),
            (Timber, 35.),
            (ColdStore, 12.),
            (Post, 12.),
            (TowerBlock, 21.),
            (Array, 21.),
            (Signals, 21.),
            (Laboratory, 24.),
            (Pit, 52.),
            (DrillCamp, 32.),
        ] {
            assert_eq!(strike(stop).health(), full - damage, "{stop:?}");
        }
        for stop in [Lake, Ward, IceShelf] {
            assert!(strike(stop).is_thrown(), "{stop:?}");
        }
        for stop in [Village, IceShelf, DrillCamp] {
            assert_eq!(strike(stop).walk_speed(1.), 0.5, "{stop:?}");
        }
        for stop in [Camp, Express, Boulevard] {
            assert_eq!(
                strike(stop).distracted_by(Vec2::X, Vec2::X * 10.),
                Some(Vec2::ZERO),
                "{stop:?}"
            );
        }
    }

    #[test]
    fn powder_gives_a_second_and_a_half_of_warning() {
        let mut powder = Released::new(Pit, Vec2::Y, 0);
        let pulses: Vec<_> = (0..powder.what.duration())
            .filter(|&i| {
                powder.ticks = i;
                powder.pulses()
            })
            .collect();
        assert_eq!(pulses, [PER_SECOND * 3 / 2]);
    }
}
