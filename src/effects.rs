//! Short lived things: particles, camera jolts, lines of text, large letters.

use std::collections::VecDeque;

use bevy::{mesh::MeshTag, prelude::*, sprite::Anchor};

use crate::{
    arms::Gun,
    art::{Art, Look, models::FLOOR},
    iso::{Layer, Nudge, Pos},
    lamps::Soft,
    learn::Recipe,
    player::Player,
    relief::shape_haze,
    run::SEATS,
    strangers::Stranger,
    view::Glow,
};

/// Whoever is hit glows for a moment. A picture is multiplied by its color, so it takes this much to get
/// black cloth out of the dark, and a light at the same place, since the night dims it again.
pub const STRUCK: Color = Color::linear_rgb(28.0, 0.9, 0.5);
/// The same for the blow that kills.
pub const KILLED: Color = Color::linear_rgb(70.0, 8.0, 1.2);

/// A line of text.
#[derive(Message, Clone, PartialEq)]
pub struct Say {
    pub line: String,
    /// Shown in front of the line. Without one it is what the player thinks or sees.
    pub speaker: Option<&'static str>,
}

/// Something the hands have just made, shown for a moment where it came from.
#[derive(Message, Clone)]
pub struct Gain {
    pub line: String,
    pub at: Pos,
}

/// A blow or a shot has met something. No rule may listen, this is only for the picture.
#[derive(Message, Clone, Copy, Debug)]
pub struct Met {
    /// Where it stands, and up to how many tiles above that it can be met.
    pub at: Pos,
    pub high: f32,
    pub way: Vec2,
    /// 1 for a common blow of the bar.
    pub force: f32,
    /// Of what flies off.
    pub color: Color,
    pub by: Option<usize>,
    pub is_alive: bool,
    /// Killed or broken by it.
    pub is_over: bool,
}

impl Met {
    pub fn of_a_thing(at: Pos, way: Vec2, color: Color, by: Option<usize>) -> Self {
        Self {
            at,
            high: 2.4,
            way,
            force: 1.0,
            color,
            by,
            is_alive: false,
            is_over: false,
        }
    }
}

impl Say {
    pub fn new(line: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            speaker: None,
        }
    }

    pub fn by(speaker: &'static str, line: impl Into<String>) -> Self {
        Self {
            speaker: Some(speaker),
            ..Self::new(line)
        }
    }
}

#[derive(Resource, Default)]
pub struct Effects {
    /// How much the picture shakes, in pixels. Dies down on its own.
    pub jolt: f32,
    /// The picture is pushed this way, in pixels, and comes back at once.
    pub kick: Vec2,
    /// The side of the screen from which the player at this computer has been hit. The length says how
    /// hard, up to 1, and goes down on its own.
    pub blow: Vec2,
    /// Steps in which the world holds its breath.
    pub freeze: u32,
    /// Seconds for which the lamps aboard still flicker.
    pub flicker: f32,
    /// The player at this computer, who feels what happens to them. Only the picture and the sound may
    /// ask for it.
    pub here: usize,
}

impl Effects {
    pub fn jolt(&mut self, pixels: f32) {
        self.jolt = self.jolt.max(pixels);
    }

    pub fn freeze(&mut self, steps: u32) {
        self.freeze = self.freeze.max(steps);
    }
}

/// Something in large letters over the picture, worth stopping for.
#[derive(Clone, Debug)]
pub struct Notice {
    pub title: String,
    pub line: String,
    pub is_bad: bool,
    /// Says where one is. Smaller, higher up, and gone as soon as something hunts the player.
    pub is_place: bool,
    /// A new weapon has a sign of its own, see `hud::prize`.
    pub gun: Option<Gun>,
    pub left: f32,
    /// Warns this one alone, and leaves a warning for everybody in its place.
    is_own: bool,
    rank: Rank,
}

/// Which of them comes first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Rank {
    Warning,
    /// Somebody has got something.
    Prize,
    Learnt,
    News,
}

/// What each of them reads, one after the other. In a fight everybody gets a weapon and a level at the
/// same time, and nobody should miss theirs because of what somebody else has got.
#[derive(Resource, Default)]
pub struct Banner {
    notices: [VecDeque<Notice>; SEATS],
    /// For how long everything but a warning waits, so that one sees a boss fall first.
    held: f32,
}

impl Banner {
    const LASTS: f32 = 2.8;
    pub const PRIZE_LASTS: f32 = 3.6;

    /// For everybody.
    pub fn show(&mut self, title: impl Into<String>, line: impl Into<String>) {
        self.tell_all(notice(title, line, Rank::News));
    }

    /// For everybody, and before everything else.
    pub fn warn(&mut self, title: impl Into<String>, line: impl Into<String>) {
        self.tell_all(Notice {
            is_bad: true,
            ..notice(title, line, Rank::Warning)
        });
    }

    /// The same for this one alone.
    pub fn warn_one(&mut self, who: usize, title: &str, line: &str) {
        let warning = Notice {
            is_bad: true,
            is_own: true,
            ..notice(title, line, Rank::Warning)
        };
        self.put(who, warning);
    }

    pub fn name_place(&mut self, title: impl Into<String>, line: impl Into<String>) {
        self.tell_all(Notice {
            is_place: true,
            ..notice(title, line, Rank::News)
        });
    }

    pub fn name_place_for(&mut self, who: usize, title: &str, line: &str) {
        let place = Notice {
            is_place: true,
            ..notice(title, line, Rank::News)
        };
        self.put(who, place);
    }

    pub fn tell(&mut self, who: usize, title: impl Into<String>, line: impl Into<String>) {
        self.put(who, notice(title, line, Rank::News));
    }

    pub fn say_learnt(&mut self, who: usize, title: impl Into<String>, line: impl Into<String>) {
        self.put(who, notice(title, line, Rank::Learnt));
    }

    /// Something that only this one has got.
    pub fn hand(&mut self, who: usize, recipe: Recipe) {
        let gun = recipe.gun();
        let left = if gun.is_some() {
            Self::PRIZE_LASTS
        } else {
            Self::LASTS
        };
        self.put(
            who,
            Notice {
                gun,
                left,
                ..notice(recipe.name(), recipe.about(), Rank::Prize)
            },
        );
    }

    pub fn hold(&mut self, seconds: f32) {
        self.held = seconds;
    }

    /// What this one reads now.
    pub fn of(&self, who: usize) -> Option<&Notice> {
        let first = self.notices[who].front();
        first.filter(|it| self.held <= 0.0 || it.rank == Rank::Warning)
    }

    /// Whether there is nothing left to read, now or in a moment.
    pub fn is_empty(&self) -> bool {
        self.notices.iter().all(VecDeque::is_empty)
    }

    fn tell_all(&mut self, notice: Notice) {
        (0..SEATS).for_each(|who| self.put(who, notice.clone()));
    }

    /// News take the place of older news, and warnings that of both. But no news hide a warning, and what
    /// somebody has got or is warned of themselves waits for its turn.
    fn put(&mut self, who: usize, notice: Notice) {
        let queue = &mut self.notices[who];
        let is_news = |rank: Rank| matches!(rank, Rank::Warning | Rank::News);
        queue.retain(|old| match notice.rank {
            Rank::Prize => true,
            Rank::Learnt => old.rank != Rank::Learnt,
            Rank::News => old.rank != Rank::News,
            Rank::Warning if notice.is_own => !old.is_own,
            Rank::Warning => old.is_own || !is_news(old.rank),
        });
        let comes_after = |old: &Notice| (old.rank, old.is_own) > (notice.rank, notice.is_own);
        let at = queue.iter().position(comes_after);
        queue.insert(at.unwrap_or(queue.len()), notice);
    }
}

fn notice(title: impl Into<String>, line: impl Into<String>, rank: Rank) -> Notice {
    Notice {
        title: title.into().to_uppercase(),
        line: line.into(),
        is_bad: false,
        is_place: false,
        gun: None,
        is_own: false,
        left: Banner::LASTS,
        rank,
    }
}

/// This is a rule, since a lesson waits for the end of the banner.
pub fn pass_banner(
    time: Res<Time>,
    mut banner: ResMut<Banner>,
    players: Query<&Player>,
    strangers: Query<&Stranger>,
) {
    let is_hunted = |player: &Player| {
        let mut hunters = strangers.iter().filter(|other| other.is_hunting());
        hunters.any(|other| other.aboard == player.aboard)
    };
    let is_one_hunted = players.iter().any(is_hunted);
    let Banner { notices, held } = &mut *banner;
    *held = (*held - time.delta_secs()).max(0.0);
    for queue in notices {
        queue.retain(|notice| !(notice.is_place && is_one_hunted));
        let first = queue.front_mut();
        if let Some(first) = first.filter(|it| *held == 0.0 || it.rank == Rank::Warning) {
            first.left -= time.delta_secs();
            if first.left <= 0.0 {
                queue.pop_front();
            }
        }
    }
}

#[derive(Component)]
pub struct Particle {
    pub drift: Vec2,
    pub rise: f32,
    pub gravity: f32,
    pub left: f32,
}

/// Comes to rest at this height instead of falling on.
#[derive(Component)]
pub struct Settles(pub f32);

/// Lies there for so many seconds, gets thinner in the last of them, and is gone.
#[derive(Component)]
pub struct Vanishes {
    left: f32,
    /// How solid it is before that.
    alpha: f32,
}

/// Seconds in which it gets thinner.
const THINS_FOR: f32 = 2.5;
/// And the steps of it.
const THINS_IN: f32 = 10.0;

impl Vanishes {
    pub fn after(seconds: f32) -> Self {
        Self {
            left: seconds,
            alpha: 1.0,
        }
    }

    pub fn from(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }
}

/// Steam or breath: grows and thins out over the life of its particle.
#[derive(Component)]
pub struct Cloud {
    pub seconds: f32,
    pub from: Vec2,
    pub to: Vec2,
    pub alpha: f32,
}

/// The picture of a small particle.
pub fn speck(art: &Art, color: Color, size: f32) -> (crate::InRun, Sprite, Anchor) {
    let (mut sprite, anchor) = art.sprite(Look::Dot);
    sprite.color = color;
    sprite.custom_size = Some(Vec2::splat(size));
    (crate::InRun, sprite, anchor)
}

/// Splinters or snow bursting off something that has been hit.
pub fn spray(
    commands: &mut Commands,
    art: &Art,
    from: Pos,
    layer: Layer,
    color: Color,
    count: usize,
) {
    let ground = if from.height >= FLOOR { FLOOR } else { 0.0 };
    for index in 0..count {
        let spin = index as f32 * 2.4;
        let push = 0.6 + (index % 5) as f32 * 0.55;
        // Uneven in tone, so that the pieces do not melt into one blot.
        let shade = 0.7 + (index % 4) as f32 * 0.16;
        let color = LinearRgba::from(color) * shade;
        commands.spawn((
            speck(art, color.with_alpha(1.0).into(), 1.0 + (index % 3) as f32),
            Particle {
                drift: Vec2::from_angle(spin) * push,
                rise: 30.0 + (index % 7) as f32 * 16.0,
                gravity: 260.0,
                left: 0.7 + (index % 4) as f32 * 0.3,
            },
            Settles(ground),
            Pos::at(from.tile, from.height + 8.0 + (index % 6) as f32 * 4.0),
            layer,
            Nudge(1.0),
        ));
    }
}

/// Pieces large enough to be seen flying, which stay on the ground for a while.
pub fn chunks(
    commands: &mut Commands,
    art: &Art,
    from: Pos,
    layer: Layer,
    color: Color,
    count: usize,
) {
    let ground = if from.height >= FLOOR { FLOOR } else { 0.0 };
    for index in 0..count {
        let spin = index as f32 * 2.4 + from.tile.x;
        let shade = 0.55 + (index % 4) as f32 * 0.2;
        let color = LinearRgba::from(color) * shade;
        let (mut sprite, anchor) = art.sprite(Look::Dot);
        sprite.color = color.with_alpha(1.0).into();
        sprite.custom_size = Some(Vec2::new(
            3.0 + (index % 3) as f32 * 2.0,
            2.0 + (index % 2) as f32,
        ));
        commands.spawn((
            crate::InRun,
            sprite,
            anchor,
            Particle {
                drift: Vec2::from_angle(spin) * (1.2 + (index % 4) as f32 * 0.6),
                rise: 80.0 + (index % 5) as f32 * 22.0,
                gravity: 340.0,
                left: 1.1 + (index % 5) as f32 * 0.3,
            },
            Settles(ground),
            Pos::at(from.tile, from.height + 10.0),
            layer,
            Nudge(1.1),
        ));
    }
}

/// A ring of dust that runs outwards over the floor.
pub fn ring(commands: &mut Commands, art: &Art, from: Pos, layer: Layer, color: Color, reach: f32) {
    const PUFFS: usize = 22;
    for index in 0..PUFFS {
        let around = Vec2::from_angle(index as f32 / PUFFS as f32 * std::f32::consts::TAU);
        let seconds = 0.45 + (index % 3) as f32 * 0.08;
        commands.spawn((
            speck(art, color, 3.0),
            Particle {
                drift: around * reach / seconds,
                rise: 8.0,
                gravity: 0.0,
                left: seconds,
            },
            Cloud {
                seconds,
                from: Vec2::new(4.0, 3.0),
                to: Vec2::new(9.0, 6.0),
                alpha: 0.8,
            },
            Pos::at(from.tile + around * 0.4, from.height + 2.0),
            layer,
            Nudge(0.4),
        ));
    }
}

/// Light that gets weaker in the second half of the life of its particle.
#[derive(Component)]
pub struct Fades {
    power: f32,
    seconds: f32,
}

pub fn fade_lights(mut lights: Query<(&Fades, &Particle, &mut Glow)>) {
    for (fades, particle, mut glow) in &mut lights {
        glow.power = fades.power * (2.0 * particle.left / fades.seconds).clamp(0.0, 1.0);
    }
}

/// Light that is gone in a moment.
pub fn flash(
    commands: &mut Commands,
    at: Pos,
    color: Vec3,
    radius: f32,
    power: f32,
    seconds: f32,
) -> Entity {
    commands
        .spawn((
            crate::InRun,
            at,
            Visibility::default(),
            Soft,
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: seconds,
            },
            Fades { power, seconds },
            Glow::new(color, radius, power).lifted(14.0),
        ))
        .id()
}

pub fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Pos, Option<&Settles>)>,
) {
    let dt = time.delta_secs();
    for (entity, mut particle, mut pos, settles) in &mut particles {
        particle.left -= dt;
        if particle.left <= 0.0 {
            commands.entity(entity).despawn();
        }
        if settles.is_some_and(|ground| pos.height <= ground.0 && particle.rise <= 0.0) {
            continue;
        }
        pos.tile += particle.drift * dt;
        pos.height += particle.rise * dt;
        particle.rise -= particle.gravity * dt;
        if let Some(ground) = settles {
            pos.height = pos.height.max(ground.0);
        }
    }
}

pub fn vanish(
    mut commands: Commands,
    time: Res<Time>,
    mut fading: Query<(Entity, &mut Vanishes, &mut Sprite)>,
) {
    for (entity, mut fades, mut sprite) in &mut fading {
        fades.left -= time.delta_secs();
        if fades.left <= 0.0 {
            commands.entity(entity).try_despawn();
        } else if fades.left < THINS_FOR {
            // In steps, because each new alpha is a new material for the graphics card. All that lies
            // there then shares a few of them.
            let share = (fades.left / THINS_FOR * THINS_IN).ceil() / THINS_IN;
            let alpha = fades.alpha * share;
            if sprite.color.alpha() != alpha {
                sprite.color.set_alpha(alpha);
            }
        }
    }
}

pub fn fade_clouds(
    mut clouds: Query<(
        &Cloud,
        &Particle,
        &mut Sprite,
        &mut Transform,
        Option<&mut MeshTag>,
    )>,
) {
    for (cloud, particle, mut sprite, mut transform, tag) in &mut clouds {
        let age = 1.0 - (particle.left / cloud.seconds).clamp(0.0, 1.0);
        let size = cloud.from.lerp(cloud.to, age);
        let alpha = cloud.alpha * (1.0 - age);
        shape_haze(&mut sprite, &mut transform, tag, size, alpha);
    }
}
