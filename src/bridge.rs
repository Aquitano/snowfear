//! The bridge on the way to the plant. It carries the train over, and then nobody any more.

use bevy::prelude::*;

use crate::{
    art::{
        Art, GROUND_CHUNK, Look,
        bridge::{DECK, DEEP, GORGE, HANGS, LIP, Part, WALLS},
        raster::noise,
    },
    effects::{Cloud, Effects, Particle, Say, flash, speck},
    eyes::Eyes,
    iso::{Layer, Nudge, Pos, project, visible_if},
    journey::Motion,
    player::Player,
    sound::{Cue, CueAt},
    train::{CARS, car_start},
    view::{Glow, Outlook},
};

const PIECES: usize = (GORGE / DECK) as usize;
/// Tiles from the last car to each piece at which it is blown up. They come faster and nearer, and the last
/// one goes right behind the train.
const GIVES_WAY_AT: [f32; PIECES] = [7.0, 7.1, 6.9, 6.3, 5.3, 4.0, 2.7, 1.6];
/// Seconds between two of them, however fast the train is. More than three flashes in a second can bring on
/// a seizure.
const CALM: f32 = 0.4;
/// Seconds after which one hears it, for each tile between.
const HEARD_AFTER: f32 = 0.03;
/// So many tiles before that one looks back at it, and so many seconds after the last piece.
const LOOKS_BEFORE: f32 = 5.0;
const LOOKS_AFTER: f32 = 2.6;
/// With a low fire the train is slow and the last piece takes this long. Below this speed it never comes.
const LOOKS_AT_MOST: f32 = 10.0;
const STANDS: f32 = 1.0;
/// Whoever rests gets up this many tiles before it.
const WAKES: f32 = 30.0;
/// Seconds for which a piece only sags, and until it is at the bottom.
const SAGS: f32 = 0.16;
const FALLS: f32 = 1.45;
const GRAVITY: f32 = 2.0 * DEEP / (FALLS * FALLS);
/// Behind this place nobody sees the gorge any more.
const GONE: f32 = 80.0;
const TRACK_MIDDLE: f32 = 2.0;
/// From there to its side.
const SIDE: f32 = -3.5;
const FIRE: Vec3 = Vec3::new(1.0, 0.74, 0.42);
const EMBERS: Vec3 = Vec3::new(1.0, 0.42, 0.14);
/// Brighter than white, because the night dims it.
const BURNS: Color = Color::linear_rgb(2.6, 0.42, 0.07);
const SMOKE: Color = Color::linear_rgb(0.4, 0.34, 0.31);
/// Rust, steel, wood and snow.
const TORN: [Color; 4] = [
    Color::srgb(0.5, 0.27, 0.17),
    Color::srgb(0.32, 0.35, 0.4),
    Color::srgb(0.42, 0.3, 0.2),
    Color::srgb(0.75, 0.82, 0.88),
];

/// Moves along with the land.
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    /// Its near end, which the train reaches first.
    pub y: f32,
    /// Where the odometer stands when that is at the front of the train.
    lies_at: f32,
    /// Seconds since each piece has given way, counted from the end that the train has left first.
    falls: [f32; PIECES],
    /// Seconds for which one has looked back at it, while one does.
    looks: Option<f32>,
}

impl Bridge {
    /// About there. The gorge takes the place of whole chunks of the ground.
    pub fn ahead(y: f32, odometer: f32) -> Self {
        let lies_at = ((odometer - y) / GROUND_CHUNK).ceil() * GROUND_CHUNK;
        Self {
            y: odometer - lies_at,
            lies_at,
            falls: [0.0; PIECES],
            looks: None,
        }
    }

    pub fn far_end(&self) -> f32 {
        self.y - GORGE
    }

    /// From a little before it until all of it is down.
    pub fn keeps_awake(&self) -> bool {
        self.y > -WAKES && self.falls[PIECES - 1] < LOOKS_AFTER
    }

    /// Whether the gorge lies at this place along the line, or close to it.
    pub fn is_at(&self, y: f32) -> bool {
        (self.far_end() - 6.0..self.y + 6.0).contains(&y)
    }

    /// Whether it lies in this row of the ground, or right before it.
    pub fn takes(&self, row: f32) -> bool {
        (self.far_end()..self.y).contains(&(row + GROUND_CHUNK / 2.0))
    }

    pub fn is_before(&self, row: f32) -> bool {
        self.takes(row - GROUND_CHUNK)
    }

    /// Tiles from the last car to the end of a piece.
    fn is_behind(&self, piece: usize) -> f32 {
        self.y - (piece as f32 + 1.0) * DECK - car_start(CARS)
    }
}

/// Part of it or of the gorge, this many tiles from its near end.
#[derive(Component)]
pub struct OfBridge {
    from_end: f32,
    /// Pixels above the rails.
    height: f32,
    part: Part,
    piece: Option<usize>,
}

impl OfBridge {
    /// How far down it is by now and how far it has leaned over, if one still sees it.
    fn fallen(&self, bridge: &Bridge) -> Option<(f32, f32)> {
        let Some(piece) = self.piece else {
            return Some((0.0, 0.0));
        };
        // One after the other, and each its own way.
        let (late, leans) = match self.part {
            Part::Girder => (0.18, -0.75),
            Part::Pier => (0.35, 0.5),
            Part::Truss => (0.07, 0.35),
            _ => (0.0, 0.5),
        };
        let leans = if piece.is_multiple_of(2) {
            leans
        } else {
            -leans
        };
        let since = (bridge.falls[piece] - late).max(0.0);
        let sags = (since / SAGS).min(1.0);
        let falls = (since - SAGS).max(0.0);
        let turned = leans * (sags * 0.12 + falls * (0.4 + falls));
        let down = match self.part {
            // It stands on the ground and tips over.
            Part::Pier => falls * falls * 60.0,
            _ => sags * 5.0 + GRAVITY * falls * falls / 2.0,
        };
        (falls < FALLS).then_some((down, turned))
    }
}

pub fn cross(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    eyes: Res<Eyes>,
    mut motion: ResMut<Motion>,
    mut effects: ResMut<Effects>,
    mut outlook: ResMut<Outlook>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<&Player>,
) {
    let dt = time.delta_secs();
    // While the game is paused nothing falls, and nothing would take the snow away again.
    if dt == 0.0 {
        return;
    }
    let (odometer, speed) = (motion.odometer, motion.speed);
    let Some(bridge) = &mut motion.bridge else {
        return;
    };
    let before = *bridge;
    bridge.y = odometer - bridge.lies_at;
    for piece in 0..PIECES {
        let is_calm = piece == 0 || bridge.falls[piece - 1] > CALM;
        if bridge.falls[piece] > 0.0 || is_calm && bridge.is_behind(piece) > GIVES_WAY_AT[piece] {
            bridge.falls[piece] += dt;
        }
    }
    let looks_from = GIVES_WAY_AT[0] - LOOKS_BEFORE;
    if before.is_behind(0) <= looks_from && bridge.is_behind(0) > looks_from {
        cues.write(Cue::Lurch.at(Vec2::new(TRACK_MIDDLE, bridge.y)));
        effects.jolt(3.0);
        bridge.looks = Some(0.0);
    }
    if let Some(seconds) = &mut bridge.looks {
        *seconds += dt;
        // Whoever is attacked sees to that first.
        let is_over = *seconds > LOOKS_AT_MOST
            || bridge.falls[PIECES - 1] > LOOKS_AFTER
            || speed < STANDS
            || (players.iter()).any(|player| player.is_threatened || player.dazed > 0.0);
        if is_over {
            bridge.looks = None;
        }
        // It goes along with the blasts, from the first piece to the last.
        let share = (bridge.is_behind(0) - looks_from) / (GORGE - DECK);
        let share = share.clamp(0.0, 1.0);
        let along = 8.0_f32.lerp(24.0, share * share * (3.0 - 2.0 * share));
        let middle = Vec2::new(TRACK_MIDDLE, bridge.y - along);
        let is_seen = !is_over && *eyes == Eyes::Above;
        outlook.set_if_neq(Outlook(is_seen.then_some(middle)));
    }
    let bridge = *bridge;
    if bridge.y > before.y.max(0.0) && bridge.far_end() < car_start(CARS) {
        blow_up(&mut commands, &art, &bridge, odometer);
    }

    // Whatever flies there stays behind with it.
    let land = Vec2::Y * speed;
    for piece in 0..PIECES {
        let passes = |at: f32| before.falls[piece] <= at && bridge.falls[piece] > at;
        let is_last = piece == PIECES - 1;
        let y = bridge.y - (piece as f32 + 0.5) * DECK;
        let at = Pos::new(TRACK_MIDDLE, y, 0.0);
        let force = if is_last {
            1.7
        } else {
            0.8 + 0.05 * piece as f32
        };
        if passes(0.0) {
            if piece == 0 {
                say.write(Say::new("They blew the bridge."));
            }
            // Under the pier, or under the deck where there is none, and at the joint to the piece before it.
            let low = if matches!(piece, 1 | 3 | 5) { 2.0 } else { 0.8 };
            let joint = Pos::new(5.4, y + DECK / 2.0, 6.0);
            blast(&mut commands, &art, joint, land, force, piece as i32);
            let foot = Pos::new(4.0, y, -HANGS * low);
            blast(
                &mut commands,
                &art,
                foot,
                land,
                force * 0.8,
                piece as i32 + 9,
            );
            // The nearer it is, the harder it pushes.
            let push = 14.0 / (GIVES_WAY_AT[piece] + 1.0) + 1.0;
            effects.jolt(push * 2.0);
            effects.kick = project(Vec2::NEG_Y, 0.0).normalize() * push * 1.6;
        }
        if passes(GIVES_WAY_AT[piece] * HEARD_AFTER) {
            cues.write(Cue::Boom.at(at.tile));
            if is_last {
                cues.write(Cue::BoilerBursts.at(at.tile));
            }
        }
        if passes(SAGS) {
            cues.write(Cue::Breaks.at(at.tile));
            snow(&mut commands, &art, at, land, 3, false);
        }
        if passes(SAGS + FALLS) {
            effects.jolt(if is_last { 6.0 } else { 2.0 });
            let ground = Pos {
                height: -DEEP,
                ..at
            };
            let count = if is_last { 16 } else { 8 };
            snow(&mut commands, &art, ground, land, count, true);
            if is_last {
                cues.write(Cue::Boom.at(at.tile));
            }
        }
    }
    // A fast train is that far away before one has seen it all.
    if bridge.far_end() > GONE && bridge.looks.is_none() {
        motion.bridge = None;
    }
}

/// The wind takes snow up out of the gorge, on both sides of the train.
fn blow_up(commands: &mut Commands, art: &Art, bridge: &Bridge, odometer: f32) {
    let lot = |seed: i32| noise((odometer * 64.0) as i32, seed);
    let side = if lot(1) < 0.5 {
        -4.0 - lot(2) * 9.0
    } else {
        7.0 + lot(2) * 9.0
    };
    let from = Pos::new(side, bridge.y - lot(3) * GORGE, -70.0);
    commands.spawn((
        speck(
            art,
            Color::srgb(0.8, 0.88, 0.95),
            1.0 + (lot(4) * 2.0).floor(),
        ),
        Particle {
            drift: Vec2::new(lot(5) - 0.8, lot(6) - 0.2) * 3.0,
            rise: 110.0 + lot(7) * 70.0,
            gravity: 30.0,
            left: 1.0 + lot(8),
        },
        from,
        Layer::NearSide,
    ));
}

/// A charge goes off: a hard flash with fire in it, dark smoke, and whatever it tears off. The land carries
/// all of it away from the train. `force` is 1 for a common one.
fn blast(commands: &mut Commands, art: &Art, at: Pos, land: Vec2, force: f32, seed: i32) {
    let seconds = 0.1 + 0.04 * force;
    let mut light = |glow: Glow, left: f32| {
        let light = flash(commands, at, glow.color, glow.radius, glow.power, left);
        let stays = Particle {
            drift: land,
            rise: 0.0,
            gravity: 0.0,
            left,
        };
        commands.entity(light).insert((stays, glow));
    };
    let fire = Glow::new(FIRE, 190.0 * force, 2.6 + 0.8 * force);
    light(fire.halo(30.0 * force, 1.6, 8.0), seconds);
    // What burns after it shows the smoke, and how the piece falls. One does not see a lamp there.
    let embers = Glow::new(EMBERS, 150.0 * force, 1.6);
    light(embers.lifted(8.0), 0.9);
    let lot = |index: i32, of: i32| noise(index + seed * 31, of);
    let mut puff = |index: i32, color: Color, seconds: f32, rise: f32, sizes: [f32; 2]| {
        let (mut sprite, anchor) = art.sprite(Look::Puff(index as u8 % 3));
        sprite.color = color;
        let out = Vec2::new(lot(index, 1) - 0.5, lot(index, 2) - 0.5);
        commands.spawn((
            crate::InRun,
            sprite,
            anchor,
            Particle {
                drift: land + out * 5.0 * force,
                rise: rise * (0.6 + 0.8 * lot(index, 3)),
                gravity: rise * 0.5,
                left: seconds,
            },
            Cloud {
                seconds,
                from: Vec2::new(1.0, 0.75) * sizes[0] * force,
                to: Vec2::new(1.0, 0.75) * sizes[1] * force,
                alpha: 0.9,
            },
            Pos::at(at.tile + out * 2.4 * force, at.height + 6.0),
            Layer::NearSide,
            Nudge(1.0),
        ));
    };
    for index in 0..9 {
        let seconds = 1.3 + lot(index, 4) * 0.7;
        puff(index, SMOKE, seconds, 46.0, [20.0, 100.0]);
    }
    for index in 9..16 {
        puff(index, BURNS, 0.4, 60.0, [10.0, 26.0]);
    }
    for index in 0..(22.0 * force) as i32 {
        let (mut sprite, anchor) = art.sprite(Look::Dot);
        sprite.color = TORN[index as usize % TORN.len()];
        let size = Vec2::new(4.0 + 8.0 * lot(index, 5), 2.0 + 2.0 * lot(index, 6));
        sprite.custom_size = Some(size.round());
        let way = Vec2::from_angle(lot(index, 7) * std::f32::consts::TAU);
        commands.spawn((
            crate::InRun,
            sprite,
            anchor,
            Particle {
                drift: land + way * (2.0 + 6.0 * lot(index, 8)) * force,
                rise: 30.0 + 170.0 * lot(index, 9) * force,
                gravity: 330.0,
                left: 1.0 + 0.6 * lot(index, 10),
            },
            at,
            Layer::NearSide,
            Nudge(1.1),
        ));
    }
}

/// What lay on the bridge comes down with it, and what lies in the gorge comes up.
fn snow(commands: &mut Commands, art: &Art, at: Pos, land: Vec2, count: usize, rises: bool) {
    for index in 0..count {
        let lot = |of: i32| noise(index as i32 * 7 + (at.tile.y * 8.0) as i32, of);
        let seconds = if rises { 2.2 } else { 1.0 } + lot(1) * 0.6;
        // Right behind the train it stays flat and thin, or it looks like balls through the window.
        let (rise, gravity, from, to, alpha) = match rises {
            true => {
                let to = Vec2::new(120.0, 84.0);
                (250.0 + lot(2) * 90.0, 95.0, Vec2::new(26.0, 18.0), to, 0.95)
            }
            false => {
                let to = Vec2::new(84.0, 20.0);
                (10.0, 170.0, Vec2::new(36.0, 8.0), to, 0.35)
            }
        };
        commands.spawn((
            crate::InRun,
            art.sprite(Look::Puff(index as u8 % 3)),
            Particle {
                drift: land + Vec2::new(lot(3) - 0.5, lot(4) - 0.5) * 2.6,
                rise,
                gravity,
                left: seconds,
            },
            Cloud {
                seconds,
                from,
                to,
                alpha,
            },
            Pos::at(
                at.tile + Vec2::new((lot(5) - 0.5) * 7.0, (lot(6) - 0.5) * DECK),
                at.height,
            ),
            Layer::NearSide,
        ));
    }
}

/// Puts it there when it comes, moves it along, and lets it fall.
pub fn show(
    mut commands: Commands,
    art: Res<Art>,
    motion: Res<Motion>,
    mut parts: Query<(
        Entity,
        &mut OfBridge,
        &mut Pos,
        &mut Nudge,
        &mut Transform,
        &mut Visibility,
        Option<(&mut Sprite, &mut bevy::sprite::Anchor)>,
    )>,
) {
    let Some(bridge) = motion.bridge else {
        for (entity, ..) in &parts {
            commands.entity(entity).despawn();
        }
        return;
    };
    if parts.is_empty() {
        build(&mut commands, &art, &bridge);
    }
    for (_, mut part, mut pos, mut nudge, mut transform, mut visibility, sprite) in &mut parts {
        pos.tile.y = bridge.y - part.from_end;
        let fallen = part.fallen(&bridge);
        visibility.set_if_neq(visible_if(fallen.is_some()));
        let Some((down, turned)) = fallen.filter(|(down, _)| *down > 0.0) else {
            continue;
        };
        pos.height = part.height - down;
        transform.rotation = Quat::from_rotation_z(turned);
        let falling = match part.part {
            Part::Deck => Part::FallingDeck,
            Part::Girder => Part::FallingGirder,
            _ => continue,
        };
        if down > 5.0
            && let Some((mut sprite, mut anchor)) = sprite
        {
            part.part = falling;
            nudge.0 = LOW;
            art.repaint(
                Look::Bridge(falling),
                Color::WHITE,
                &mut sprite,
                &mut anchor,
            );
        }
    }
}

/// Whatever hangs in the gorge is drawn before the snow on its near side.
const LOW: f32 = -50.0;

fn build(commands: &mut Commands, art: &Art, bridge: &Bridge) {
    let mut put = |part: Part, at: Vec2, height: f32, piece: Option<usize>, nudge: f32| {
        let layer = match part {
            Part::Girder => Layer::FarSide,
            _ => Layer::Ground,
        };
        let part = OfBridge {
            from_end: at.y,
            height,
            part,
            piece,
        };
        let place = Pos::new(at.x, bridge.y - at.y, height);
        let look = Look::Bridge(part.part);
        let sprite = art.sprite(look);
        commands.spawn((crate::InRun, part, place, layer, Nudge(nudge), sprite));
    };
    for column in -3..=3_i32 {
        let x = column as f32 * GROUND_CHUNK;
        // All of them lie as deep as each other, wherever they begin.
        let nudge = column as f32 * 0.5 - x;
        let kind = column.rem_euclid(i32::from(WALLS)) as u8;
        put(Part::Floor, Vec2::new(x, GORGE), -DEEP, None, nudge - 10.0);
        put(
            Part::Wall(kind),
            Vec2::new(x, GORGE),
            -DEEP,
            None,
            nudge + 10.0,
        );
        // It is turned around.
        let end = Vec2::new(x + GROUND_CHUNK, 0.0);
        put(Part::NearWall, end, -DEEP, None, nudge);
        // Two pixels up, and as many away from the viewer.
        put(Part::Lip, Vec2::new(x + 0.125, LIP - 0.125), 2.0, None, 0.0);
    }
    for piece in 0..PIECES {
        let at = Vec2::new(TRACK_MIDDLE, (piece as f32 + 0.5) * DECK);
        let which = Some(piece);
        put(Part::Deck, at, 0.0, which, 45.0);
        put(Part::Truss, at, -HANGS, which, LOW);
        if matches!(piece, 1 | 3 | 5) {
            put(Part::Pier, at, -DEEP, which, LOW - 2.0);
        }
        put(Part::Girder, at + Vec2::X * SIDE, 0.0, which, -4.0);
    }
}
