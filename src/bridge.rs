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
    iso::{Layer, Nudge, Pos, visible_if},
    journey::Motion,
    player::Player,
    sound::{Cue, CueAt},
    things::lonely_light,
    train::{CARS, car_start},
    view::{Glow, Outlook},
};

const PIECES: usize = (GORGE / DECK) as usize;
/// Tiles from the last car to each piece at which it gives way. The first ones take their time, and the last
/// one goes right behind the train.
const GIVES_WAY_AT: [f32; PIECES] = [9.2, 9.7, 9.5, 8.7, 7.3, 5.5, 3.4, 1.0];
/// So many tiles before that one looks back at it, and so many seconds after the last piece.
const LOOKS_BEFORE: f32 = 5.0;
const LOOKS_AFTER: f32 = 2.6;
/// With a low fire the train is slow and the last piece takes this long. Below this speed it never comes.
const LOOKS_AT_MOST: f32 = 9.0;
const STANDS: f32 = 1.0;
/// Seconds for which a piece only sags, and until it is at the bottom.
const SAGS: f32 = 0.3;
const FALLS: f32 = 1.45;
const GRAVITY: f32 = 2.0 * DEEP / (FALLS * FALLS);
/// Behind this place nobody sees the gorge any more.
const GONE: f32 = 80.0;
const TRACK_MIDDLE: f32 = 2.0;
/// From there to its side, and the height of the lamps on it.
const SIDE: f32 = -3.5;
const LAMP: f32 = 84.0;
const SPARK: Vec3 = Vec3::new(1.0, 0.66, 0.3);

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
    let (odometer, moved, speed) = (motion.odometer, motion.moved, motion.speed);
    let Some(bridge) = &mut motion.bridge else {
        return;
    };
    let before = *bridge;
    bridge.y = odometer - bridge.lies_at;
    for piece in 0..PIECES {
        if bridge.falls[piece] > 0.0 || bridge.is_behind(piece) > GIVES_WAY_AT[piece] {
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
        let middle = Vec2::new(TRACK_MIDDLE, bridge.y - GORGE / 2.0);
        let is_seen = !is_over && *eyes == Eyes::Above;
        outlook.set_if_neq(Outlook(is_seen.then_some(middle)));
    }
    let bridge = *bridge;
    if moved > 0.0 && bridge.y > 0.0 && bridge.far_end() < car_start(CARS) {
        blow_up(&mut commands, &art, &bridge, odometer);
    }

    for piece in 0..PIECES {
        let passes = |at: f32| before.falls[piece] <= at && bridge.falls[piece] > at;
        let is_last = piece == PIECES - 1;
        let y = bridge.y - (piece as f32 + 0.5) * DECK;
        let at = Pos::new(TRACK_MIDDLE, y, 0.0);
        if passes(0.0) {
            if piece == 0 {
                say.write(Say::new("The bridge comes down behind you."));
            }
            // It tears off the piece before it.
            for x in [-1.5, 5.4] {
                let joint = Pos::new(x, y + DECK / 2.0, 4.0);
                sparks(&mut commands, &art, joint, piece);
            }
            cues.write(Cue::HitsIron.at(at.tile));
        }
        if passes(SAGS) {
            // It gets harder with each of them.
            effects.jolt(3.0 + piece as f32 * 0.8);
            cues.write(Cue::Breaks.at(at.tile));
            if piece % 2 == 1 {
                cues.write(Cue::Boom.at(at.tile));
            }
            snow(&mut commands, &art, at, 3, false);
            sparks(&mut commands, &art, Pos::new(-1.5, y, 60.0), piece + 3);
            if is_last {
                effects.jolt(12.0);
                effects.flicker = effects.flicker.max(0.9);
                cues.write(Cue::BoilerBursts.at(at.tile));
            }
        }
        if passes(SAGS + FALLS) {
            effects.jolt(if is_last { 8.0 } else { 2.5 });
            snow(
                &mut commands,
                &art,
                Pos {
                    height: -DEEP,
                    ..at
                },
                if is_last { 16 } else { 8 },
                true,
            );
            if piece % 3 == 1 {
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

/// Where steel tears. They fall into the gorge, and a few of them light it up on their way.
fn sparks(commands: &mut Commands, art: &Art, at: Pos, seed: usize) {
    let light = flash(commands, at, SPARK, 150.0, 1.8, 0.35);
    commands
        .entity(light)
        .insert(Glow::new(SPARK, 150.0, 1.8).halo(34.0, 0.9, 6.0));
    for index in 0..22 {
        let lot = |of: i32| noise(index + seed as i32 * 31, of);
        let left = 0.5 + lot(1) * 0.8;
        let mut spark = commands.spawn((
            speck(
                art,
                Color::srgb(1.0, 0.6 + lot(2) * 0.35, 0.25),
                1.0 + (lot(3) * 2.0).round(),
            ),
            Particle {
                drift: Vec2::from_angle(lot(4) * std::f32::consts::TAU) * (0.8 + lot(5) * 3.0),
                rise: 20.0 + lot(6) * 110.0,
                gravity: 320.0,
                left,
            },
            at,
            Layer::NearSide,
            Nudge(1.0),
        ));
        if index % 7 == 0 {
            spark.insert((
                crate::lamps::Soft,
                Glow::new(SPARK, 40.0, 0.7).halo(6.0, 1.0, 0.0),
            ));
        }
    }
}

/// What lay on the bridge comes down with it, and what lies in the gorge comes up.
fn snow(commands: &mut Commands, art: &Art, at: Pos, count: usize, rises: bool) {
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
                drift: Vec2::new(lot(3) - 0.5, lot(4) - 0.5) * 2.6,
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
        commands
            .spawn((crate::InRun, part, place, layer, Nudge(nudge), sprite))
            .id()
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
    let mut lamps = Vec::new();
    for piece in 0..PIECES {
        let at = Vec2::new(TRACK_MIDDLE, (piece as f32 + 0.5) * DECK);
        let which = Some(piece);
        put(Part::Deck, at, 0.0, which, 45.0);
        put(Part::Truss, at, -HANGS, which, LOW);
        if matches!(piece, 1 | 3 | 5) {
            put(Part::Pier, at, -DEEP, which, LOW - 2.0);
        }
        let girder = put(Part::Girder, at + Vec2::X * SIDE, 0.0, which, -4.0);
        if piece % 3 == 1 {
            lamps.push(girder);
        }
    }
    // They go down with it.
    let lamp = Glow::new(Vec3::new(1.0, 0.62, 0.28), 150.0, 0.9)
        .flickers(0.25)
        .halo(26.0, 0.8, LAMP);
    for girder in lamps {
        commands.entity(girder).insert(lamp);
    }
    // Somebody has left a light on down there.
    for (x, from_end) in [(9.0, GORGE - 9.5), (-19.0, GORGE - 8.0)] {
        commands.spawn((
            crate::InRun,
            OfBridge {
                from_end,
                height: -DEEP,
                part: Part::Floor,
                piece: None,
            },
            Pos::new(x, bridge.y - from_end, -DEEP),
            Nudge(0.0),
            Transform::default(),
            Visibility::default(),
            lonely_light(6.0),
        ));
    }
}
