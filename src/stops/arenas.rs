//! Machinery behind the branch fights. All moving parts are out of reach, on
//! the far side of the walls or high above the fighting floor. The world still
//! uses the same fixed cover and the same attack timings.

use super::{AtStop, BossKind, BossRule, Hides, Landmark, MAP_CORNER, Stop};
use crate::{
    art::{Art, Look},
    bosses::{Bout, Tank},
    iso::{Layer, Nudge, Pos, unproject},
    lamps::{Soft, Spotlight},
    run::{Journey, Run},
    sky::daylight,
    strangers::Stranger,
    view::Glow,
};
use bevy::prelude::*;

#[derive(Component)]
pub struct Frame(BossKind);

#[derive(Component)]
pub struct Moving {
    /// How far the intake shutter has come down.
    gate: f32,
    /// Keep a continuous clock as the machinery accelerates between phases.
    phase: f32,
}

/// A position in the local grid, a draw order along the wall and the lamp colour.
fn fitting(kind: BossKind) -> (Vec2, f32, Vec3) {
    use BossKind::*;
    let (x, y, front, rgb) = match kind {
        Foundry => (13., 9.5, 2.85, [1., 0.28, 0.055]),
        Sawmill => (20.5, 9.5, 1.4, [1., 0.61, 0.22]),
        Observatory => (13., 6.5, 2.85, [0.26, 0.63, 1.]),
        Breakwater => (8.5, 0.5, 0.2, [1., 0.55, 0.22]),
        Flooded => (12., 6.5, 2.85, [0.10, 0.77, 1.]),
        Skyline => (13., 6.5, 1.5, [1., 0.58, 0.16]),
        Crevasse => (17., 9., 1., [0.20, 0.72, 1.]),
        Vault => (17.5, 1.5, 5., [0.16, 1., 0.65]),
    };
    (
        MAP_CORNER.as_vec2() + Vec2::new(x, y),
        front,
        Vec3::from_array(rgb),
    )
}

/// In the isometric view the shutters stand clear of the masonry so their
/// faces are visible from above. The eye-level model insets them in the wall.
pub const FURNACE_FACE: f32 = 14.;
pub const SLUICE_FACE: f32 = 22.;

impl Moving {
    // Measured in the same pixels as the rigging models.
    fn local(&self, kind: BossKind) -> Vec3 {
        use BossKind::*;
        let swing = self.phase.sin();
        match kind {
            Foundry => Vec3::new(0., FURNACE_FACE, 9. + 10. * (1. + swing)),
            Sawmill => Vec3::new(-83. + 41. * swing, 0., 71.),
            Observatory => Vec3::new(0., 0., 92. + 3. * swing),
            Breakwater => Vec3::new(45., 43., 39. + 6. * swing),
            Flooded => Vec3::new(0., SLUICE_FACE, 44. - self.gate * 41.),
            Skyline => Vec3::new(104., 20., 58. + 50. * (swing * 1.25).clamp(-1., 1.)),
            Crevasse => {
                let x = 53. * swing;
                Vec3::new(x, -12. - x / 11., 66.)
            }
            Vault => Vec3::new(87. * swing, 95., 66.),
        }
    }

    fn set_position(&self, kind: BossKind, root: &Pos, at: &mut Pos, nudge: &mut Nudge) {
        let local = self.local(kind);
        let offset = local.truncate() / 16.;
        at.tile = root.tile + offset;
        at.height = local.z;
        // A part can cross a long wall without disappearing behind the wall's centre.
        nudge.0 = fitting(kind).1 - offset.element_sum() + 0.25;
    }
}

pub(super) fn install(commands: &mut Commands, art: &Art, stop: Stop, kind: BossKind, offset: f32) {
    let (tile, front, colour) = fitting(kind);
    let at = Pos::at(tile + Vec2::Y * offset, 0.);
    let look = Look::Monument(stop);
    commands.spawn((
        AtStop,
        Frame(kind),
        Landmark,
        Hides(art.bounds(look)),
        at,
        Layer::NearSide,
        Nudge(front),
        art.sprite(look),
    ));
    let moving = Moving {
        gate: 0.,
        phase: 0.,
    };
    let mut pos = at;
    let mut nudge = Nudge(0.);
    moving.set_position(kind, &at, &mut pos, &mut nudge);
    let look = Look::Rigging(stop);
    let lift = match kind {
        BossKind::Sawmill => 23.,
        BossKind::Crevasse => 7.,
        BossKind::Observatory => 29.,
        BossKind::Vault => -4.,
        _ => 13.,
    };
    let mut carriage = commands.spawn((
        AtStop,
        moving,
        Landmark,
        Hides(art.bounds(look)),
        pos,
        Layer::NearSide,
        nudge,
        art.sprite(look),
        Soft,
        Glow::new(colour, 172., 1.1)
            .lifted(lift)
            .halo(32., 0.4, lift),
    ));
    if matches!(
        kind,
        BossKind::Vault | BossKind::Crevasse | BossKind::Sawmill
    ) {
        carriage.insert(Spotlight {
            axis: Vec3::new(10., 36., -pos.height - lift),
            radius: 32.,
        });
    }

    // Local fixtures stay in their sockets on the drive in. Their light is
    // separate from the travelling part and leaves a way back when it stops.
    use BossKind::*;
    let sockets = match kind {
        Foundry => [[-16., 28., 12.], [16., 28., 12.]],
        Sawmill => [[28., 27., 77.], [-134., 6., 98.]],
        Observatory => [[-32., 21., 51.], [32., 21., 51.]],
        Breakwater => [[-17., 0., 70.], [74., 6., 27.]],
        Flooded => [[-18., 36., 25.], [18., 36., 25.]],
        Skyline => [[-96., 17., 48.], [80., 17., 84.]],
        Crevasse => [[-88., 26., 28.], [88., 10., 28.]],
        Vault => [[-58., 44., 97.], [58., 44., 97.]],
    };
    for [x, y, z] in sockets {
        commands.spawn((
            AtStop,
            Soft,
            Visibility::default(),
            Pos::at(at.tile + Vec2::new(x, y) / 16., z),
            Glow::new(
                colour.lerp(Vec3::ONE, 0.12),
                150.,
                if kind == Flooded { 0.54 } else { 0.83 },
            )
            .flickers(0.04)
            .halo(25., 0.28, 0.),
        ));
    }
}

pub fn show(
    run: Res<Run>,
    time: Res<Time>,
    room: Query<(&Frame, &Pos), Without<Moving>>,
    bosses: Query<(&BossRule, &Stranger, &Bout)>,
    tanks: Query<(), With<Tank>>,
    mut machines: Query<(&mut Moving, &mut Pos, &mut Nudge, &mut Glow)>,
) {
    let Ok((Frame(kind), root)) = room.single() else {
        return;
    };
    let Ok((mut rig, mut at, mut nudge, mut lamp)) = machines.single_mut() else {
        return;
    };
    let kind = *kind;
    let boss = bosses.iter().find(|(rule, _, _)| rule.kind == kind);
    let running = boss.is_some();
    let escalated = boss.is_some_and(|(_, it, bout)| bout.phase > 0 || it.health_share() < 0.5);
    let speed = match kind {
        BossKind::Foundry => 1.7,
        BossKind::Sawmill => 0.95,
        BossKind::Vault => 0.82,
        BossKind::Skyline => 0.65,
        _ => 0.48,
    };
    let dt = time.delta_secs();
    if running {
        rig.phase += speed * dt * if escalated { 1.34 } else { 1. };
    }
    let goal = f32::from(run.flooded.powered);
    rig.gate += (goal - rig.gate).clamp(-dt, dt);
    rig.set_position(kind, root, &mut at, &mut nudge);
    let (_, _, mut colour) = fitting(kind);
    let mut power = 1.45 + 0.35 * (1. - daylight(run.hour));
    match kind {
        BossKind::Foundry => power *= 1. + 0.44 * rig.phase.sin(),
        BossKind::Sawmill | BossKind::Crevasse => power *= 1.3,
        BossKind::Flooded => {
            colour = colour.lerp(Vec3::new(1., 0.6, 0.12), rig.gate);
            power *= 0.63;
        }
        // The tower has no power any more.
        BossKind::Skyline if boss.is_some_and(|(_, _, bout)| bout.phase == 3) => power *= 0.08,
        BossKind::Vault => {
            let broken = 1. - tanks.iter().count().min(4) as f32 * 0.25;
            colour = colour.lerp(Vec3::new(1., 0.24, 0.15), broken);
            power *= 1.5;
        }
        _ => {}
    }
    if !running {
        power = 0.24;
    }
    lamp.color = lamp.color.lerp(colour, (dt * 4.).min(1.));
    lamp.power = power;
    if let Some(halo) = &mut lamp.halo {
        halo.power = 0.23 * power;
    }
}

/// Follow a little higher for the first view of the yard. Keep the player
/// close to the middle while moving, especially during the fight.
pub fn look_up(run: &Run, at: Vec2) -> Vec2 {
    let Journey::Docked(stop) = run.journey else {
        return Vec2::ZERO;
    };
    let Some(kind) = super::boss_kind(stop) else {
        return Vec2::ZERO;
    };
    let (anchor, ..) = fitting(kind);
    let ahead = anchor - at;
    let (rise, near) = if crate::tryout::watching_boss(run) {
        (
            if matches!(
                kind,
                BossKind::Skyline | BossKind::Vault | BossKind::Breakwater
            ) {
                94.
            } else {
                73.
            },
            1.,
        )
    } else {
        (34., ((15. - ahead.length()) / 7.).clamp(0., 1.))
    };
    unproject(Vec2::new((ahead.x - ahead.y) * 2.7, rise) * near, 0.)
}

/// The ground on which a specific fight takes place. Keep ink low and
/// discontinuous so an old mark is distinct from a glowing attack warning.
pub(super) fn markings(kind: BossKind, at: Vec2, grit: f32, snow: f32, stains: f32) -> Option<u32> {
    use crate::art::{
        palette::*,
        raster::{DIGITS, tone},
    };
    use BossKind::*;
    let Vec2 { x, y } = at;
    let wear = 0.9 + grit * 0.45 + stains;
    let dash = |along: f32, every: f32| along.rem_euclid(every) < every * 0.45;
    match kind {
        Foundry if (160.0..283.).contains(&y) => {
            // Oxidised rails leading away from the hearth, with stone
            // mould beds on either side. The truck ruts interrupt the bricks.
            let d = (x - 208.).abs();
            if d > 65. || snow + grit * 0.09 + y * 0.002 > 1.14 {
                return None;
            }
            if (d - 15.).abs() < 2.6 {
                return Some(tone(&IRON, if d < 14. { 2.6 } else { wear * 0.5 }));
            }
            if d < 26. && dash(y, 10.) {
                return Some(tone(&DARK_WOOD, wear - 0.25));
            }
            if (d - 32.).abs() < 3. && dash(y + d, 14.) && grit < 0.85 {
                return Some(tone(&OCHRE, wear + 0.5));
            }
            let seam = x.rem_euclid(16.) < 1.1 || y.rem_euclid(9.) < 1.;
            return Some(tone(&BRICK, if seam { 0.15 } else { wear - 0.5 }));
        }
        Sawmill if (117.0..320.).contains(&x) && (134.0..191.).contains(&y) => {
            // The edging table and a scattered trail of sawdust.
            if (y - 152.).abs() < 14. && snow < 0.72 {
                let iron = (y - 152.).abs();
                if (iron - 9.).abs() < 1.5 {
                    return Some(tone(&IRON, wear));
                }
                let ridge = x.rem_euclid(8.);
                return Some(tone(&DARK_WOOD, if ridge < 2. { 0.45 } else { wear }));
            }
            if grit < 0.55 - (y - 157.).abs() * 0.012 {
                return Some(tone(&WOOD, wear + 0.64));
            }
        }
        Observatory => {
            // A surveyor's sun compass. The long needle points towards
            // the two columns which hold up the telescope.
            let p = (at - Vec2::new(208., 208.)).abs();
            if p.max_element() > 71. || snow + grit * 0.13 > 0.8 {
                return None;
            }
            let r = p.length();
            let needle = p.x + 0.18 * p.y < 11. || 0.22 * p.x + p.y < 11.;
            if needle || (p.x - p.y).abs() + r * 0.14 < 6. {
                return Some(tone(if p.y < p.x { &PANEL } else { &BRASS }, wear + 0.27));
            }
            let arc = (r - 44.).abs() < 1.1 || (r - 62.).abs() < 1.4;
            if arc || r > 61. && r < 67. && dash(p.min_element(), 7.) {
                return Some(tone(&BRASS, wear + 0.2));
            }
            if r < 62. {
                return Some(tone(&HULL, wear - 0.17));
            }
        }
        Breakwater if (16.0..318.).contains(&y) => {
            // Alternating long and short links of chain trapped under the floes.
            let d = x - 140. - 0.16 * y;
            if d.abs() < 8. && snow < 0.53 {
                let around = Vec2::new(d / 5., (y.rem_euclid(17.) - 8.5) / 8.5);
                if (around.length() - 0.78).abs() < 0.25 || d.abs() < 1.4 && around.y.abs() > 0.46 {
                    return Some(tone(&ICE, wear * 0.67));
                }
            }
        }
        Flooded if (128.0..288.).contains(&x) && (112.0..160.).contains(&y) => {
            let d = (y - 136.).abs();
            if (d - 15.).abs() < 2.3 && dash(x + d, 9.) && grit < 0.9 {
                return Some(tone(&OCHRE, wear + 0.55));
            }
            if d > 18. {
                return Some(tone(
                    &TEAL,
                    if x.rem_euclid(4.) < 1.6 {
                        wear - 0.8
                    } else {
                        wear
                    },
                ));
            }
        }
        Skyline => {
            // The four crossings are offset so the gap in the middle stays clear.
            let p = (at - Vec2::new(240., 192.)).abs();
            let (along, across) = (p.max_element(), p.min_element());
            if (42.0..68.).contains(&along) && across < 30. && snow < 0.7 && grit < 0.86 {
                if along > 65. || across.rem_euclid(10.) < 5. {
                    return Some(tone(&PANEL, wear + 0.61));
                }
                return Some(tone(&SOOT, wear + 0.32));
            }
        }
        Crevasse if snow < 0.68 => {
            // Glacial pressure marks fan out from the two pylon footings.
            for base in [Vec2::new(184., 152.), Vec2::new(360., 136.)] {
                let p = at - base;
                let within = p.abs().max_element() + p.abs().min_element() * 0.4;
                let edge = within + stains * 6.;
                if (edge - 28.).abs() < 4. || (edge - 42.).abs() < 1.45 {
                    return Some(tone(&ICE, wear + 0.42));
                }
            }
        }
        Vault if (128.0..464.).contains(&x) && (32.0..288.).contains(&y) => {
            // Plumbing carries the culture between the four corner tanks.
            let p = (at - Vec2::new(296., 160.)).abs();
            let shell = (p - Vec2::new(112., 88.)).max_element();
            if shell <= 4. && (shell.abs() < 2.3 || (shell + 6.).abs() < 1.) {
                return Some(tone(&TEAL, wear));
            }
            let cell = ((at - Vec2::new(278., 147.)) / 5.).floor().as_ivec2();
            if (0..7).contains(&cell.x) && cell.x != 3 && (0..5).contains(&cell.y) {
                let digit = if cell.x < 3 { 0 } else { 9 };
                if DIGITS[digit] & (1 << (14 - cell.y * 3 - cell.x % 4)) != 0 && grit < 0.87 {
                    return Some(tone(&TEAL, wear + 0.1));
                }
            }
        }
        _ => {}
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stops::Map;

    #[test]
    fn the_load_bearing_ends_of_each_yard_still_have_their_footings() {
        use Stop::*;
        for (stop, start, end, surface) in [
            (Foundry, (10, 9), (15, 9), b'#'),
            (Sawmill, (20, 9), (24, 9), b'#'),
            (Observatory, (11, 6), (14, 6), b'#'),
            (Breakwater, (8, 0), (8, 0), b'o'),
            (Flooded, (9, 6), (14, 6), b'#'),
            (Skyline, (6, 6), (19, 6), b'I'),
            (Crevasse, (11, 9), (22, 8), b'X'),
            (Vault, (11, 1), (23, 1), b'#'),
        ] {
            let map = Map::of(stop);
            for (x, y) in [start, end] {
                assert_eq!(map.at(x, y), surface, "{stop:?} ({x}, {y})");
            }
        }
    }

    #[test]
    fn rigging_tracks_a_moving_stop_without_changing_draw_order() {
        for kind in BossKind::ALL {
            let (anchor, front, _) = fitting(kind);
            for step in 0..31 {
                let moving = Moving {
                    gate: step as f32 / 30.,
                    phase: step as f32 * 0.21,
                };
                let roof = Pos::at(anchor - Vec2::Y * 55., 0.);
                let mut at = roof;
                let mut nudge = Nudge(0.);
                moving.set_position(kind, &roof, &mut at, &mut nudge);
                let before = at.tile.element_sum() + nudge.0;
                let after = roof.tile.element_sum() + front + 0.25;
                assert!((before - after).abs() < 0.0001, "{kind:?}");
                let landed = Pos::at(anchor, 0.);
                let start = at.tile;
                moving.set_position(kind, &landed, &mut at, &mut nudge);
                assert!(
                    (at.tile - start).distance(Vec2::Y * 55.) < 0.0001,
                    "{kind:?}"
                );
            }
        }
    }
}
