//! A two-bit finish for each tile. One row of 64 tiles fits in a single
//! uniform vector. Pack the sheet when a stop arrives and scroll just its
//! origin as the train moves. Both cameras look up the same surface.

use bevy::{prelude::*, render::render_resource::ShaderType};

use super::{Land, MAP_CORNER, Map, Stop, districts};

const ROWS: usize = 42;

#[derive(Clone, Debug, ShaderType)]
pub struct Glaze {
    /// Origin in model pixels, then the current stop (zero on open track).
    corner: Vec4,
    rows: [UVec4; ROWS],
}

impl Default for Glaze {
    fn default() -> Self {
        Self {
            corner: Vec4::ZERO,
            rows: [UVec4::ZERO; ROWS],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
enum Finish {
    Matte,
    Steel,
    Ice,
    Wet,
}

impl Glaze {
    pub fn bring_along(&mut self, stop: Option<Stop>, offset: f32) {
        let Some(stop) = stop else {
            self.corner = Vec4::ZERO;
            return;
        };
        let key = stop as u8 as f32 + 1.;
        let same = key == self.corner.z;
        let origin = (MAP_CORNER.as_vec2() + Vec2::Y * offset) * 16.;
        self.corner = origin.extend(key).extend(0.);
        if same {
            return;
        }
        let map = Map::of(stop);
        self.rows.fill(UVec4::ZERO);
        for (cell, symbol) in map.cells() {
            let [x, y] = cell.as_uvec2().to_array();
            if x < 64 && y < ROWS as u32 {
                let finish = underfoot(stop, map, cell, symbol);
                self.rows[y as usize][x as usize / 16] |= (finish as u32) << ((x % 16) * 2);
            }
        }
    }
}

fn underfoot(stop: Stop, map: &Map, cell: IVec2, symbol: u8) -> Finish {
    use Finish::*;
    use Stop::*;
    let (x, y) = (cell.x, cell.y);
    if x < 2 {
        // The metal strips at the open sills.
        return Steel;
    }
    if map.is_ice(x, y) {
        return Ice;
    }
    if map.is_indoors(x, y) {
        return match stop {
            Station if crate::station::floor::in_hall(cell) => Wet,
            Station | Foundry | Observatory | Yard | Signals | ColdStore => Steel,
            Breakwater | Flooded => Wet,
            TowerBlock if x >= 15 => Matte, // The carpet above the lobby.
            _ => match stop.land() {
                Land::Ice => Ice,
                Land::City | Land::Institute => Wet,
                _ => Matte,
            },
        };
    }
    if let Some(at) = map.square {
        let delta = (MAP_CORNER + cell).as_vec2() + 0.5 - at;
        if symbol != b':' && (y - districts::LINE as i32).abs() <= 1 {
            return Matte;
        }
        if symbol == b':' || districts::paved(stop, delta) {
            return match stop.land() {
                Land::Works if stop == ColdStore => Wet,
                Land::Works => Steel,
                Land::City | Land::Institute => Wet,
                Land::Ice => Ice,
                Land::Woods if symbol == b':' => Wet, // The resin in the ruts.
                Land::Woods | Land::Waste => Matte,
            };
        }
    }
    match (stop, symbol) {
        (Flooded, _) if (8..18).contains(&x) && (7..10).contains(&y) => Wet,
        (_, b',' | b't' | b'U' | b'@') if stop.land() == Land::City => Wet,
        _ => Matte,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_cameras_read_every_surface_from_the_moving_stop() {
        let mut sheet = Glaze::default();
        for stop in Stop::ALL {
            sheet.bring_along(Some(stop), -17.);
            let map = Map::of(stop);
            assert!(map.width() <= 64 && map.rows.len() <= ROWS, "{stop:?}");
            let packed = sheet.rows;
            sheet.bring_along(Some(stop), 0.);
            assert_eq!(packed, sheet.rows);
            assert_eq!(
                sheet.corner.truncate().truncate(),
                MAP_CORNER.as_vec2() * 16.
            );
            for (p, symbol) in map.cells() {
                let word = packed[p.y as usize][p.x as usize / 16];
                let level = (word >> ((p.x % 16) * 2)) & 3;
                assert_eq!(
                    level,
                    underfoot(stop, map, p, symbol) as u32,
                    "{stop:?} {p}"
                );
            }
        }
        sheet.bring_along(None, 0.);
        assert_eq!(sheet.corner.z, 0.);
    }

    #[test]
    fn the_boardwalk_stays_matte_beside_reflective_working_tiles() {
        for (stop, expected) in [
            (Stop::Boulevard, Finish::Wet),
            (Stop::DrillCamp, Finish::Ice),
            (Stop::Yard, Finish::Steel),
        ] {
            let map = Map::of(stop);
            let at = IVec2::new(13, districts::LINE as i32);
            assert_eq!(underfoot(stop, map, at, map.at(at.x, at.y)), Finish::Matte);
            let work = map.cells().find(|(_, symbol)| *symbol == b':').unwrap();
            assert_eq!(underfoot(stop, map, work.0, work.1), expected);
        }
    }
}
