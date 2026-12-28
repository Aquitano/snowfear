//! Faces towards the platform. Along a wall +X goes to the right,
//! +Y comes towards the viewer. Keep the centre under each lintel free.

use super::*;

mod foundries;
mod offices;
mod polar;
mod ports;
mod rivers;
mod town;

const DARK: Material = plain(COAL);
const SNOWCAP: Material = textured(SNOW, Texture::Snow);
const BLUE: Material = textured(AZURE, Texture::Glowing);
const COLD: Material = textured(COLD_LIGHT, Texture::Glowing);
const PALM: Material = textured(JADE, Texture::Glowing);
const ROSE: Material = textured(FLARE, Texture::Glowing);
const PALE_METAL: Material = textured(PALE, Texture::Flaking(IRON)).snowed(0.65);
const TAR: Material = textured(DARK_WOOD, Texture::Planks(2, 4.)).snowed(0.5);

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    use Stop::*;
    for (stop, model) in [
        (Halt, foundries::drying_room()),
        (ColdStore, foundries::pipes()),
        (Yard, foundries::press()),
        (Signals, foundries::interlock()),
        (Pit, foundries::pit_head()),
        (Village, rivers::porch()),
        (Glasshouse, rivers::arbour()),
        (Timber, rivers::sawloft()),
        (Lake, rivers::tickets()),
        (Camp, ports::stores()),
        (Post, ports::aerial()),
        (Express, ports::sorting()),
        (Parking, town::ramp()),
        (Boulevard, town::cinema()),
        (TowerBlock, town::cafe()),
        (IceShelf, polar::steps()),
        (Caravan, polar::sledge()),
        (DrillCamp, polar::samples()),
        (Laboratory, offices::diagram()),
        (Array, offices::receiver()),
        (Ward, offices::stars()),
    ] {
        models.push((Look::Frontage(stop), model));
    }
}

// A frame, a crosspiece casting its shadow on the glass, a sill and
// the line of snow that builds up on the top rail.
fn panes(mut m: Model, [x, y, z]: [f32; 3], count: i32, height: f32, glass: Material) -> Model {
    let half = count as f32 * 4. + 1.;
    let right = x + half;
    let left = x - half;
    let end = z + height;
    m = m
        .cuboid([left, y - 2., z - 1.], [right, y, end + 1.], DARK)
        .cuboid([left + 1., y, z], [right - 1., y + 0.6, end], glass)
        .cuboid(
            [left, y + 0.6, z + height * 0.63],
            [right, y + 2., z + height * 0.63 + 1.5],
            EDGE,
        )
        .cuboid(
            [left - 1., y - 2., z - 3.],
            [right + 1., y + 3., z],
            PALE_METAL,
        )
        .cuboid(
            [left, y - 2., end + 1.],
            [right - 2., y + 2., end + 3.],
            SNOWCAP,
        );
    for i in 0..=count {
        let start = left + 8. * i as f32;
        m = m.cuboid([start, y, z], [start + 1.6, y + 1.8, end], DARK);
    }
    m
}

// Cut letters, with the same strokes as the enamel platform signs.
pub(in crate::art) fn typeface(
    mut m: Model,
    name: &str,
    [x, y, z]: [f32; 3],
    pitch: f32,
    mat: Material,
) -> Model {
    let start = x - (name.len() * 4 - 1) as f32 * pitch * 0.5;
    for (i, c) in name.bytes().enumerate() {
        let bits = super::platforms::letter(c);
        for col in 0..3 {
            let at = start + (i * 4 + col) as f32 * pitch;
            let mut first = None;
            for row in 0..=5 {
                if row < 5 && bits & (1 << (row * 3 + 2 - col)) != 0 {
                    first.get_or_insert(row);
                } else if let Some(from) = first.take() {
                    m = m.cuboid(
                        [at, y, z + pitch * from as f32],
                        [at + pitch, y + 1.5, z + pitch * row as f32],
                        mat,
                    );
                }
            }
        }
    }
    m
}

fn eave(mut m: Model, [x, y, z]: [f32; 3], half: f32, depth: f32, trim: Material) -> Model {
    m = m
        .cuboid([x - half, y - depth, z], [x + half, y, z + 4.], trim)
        .cuboid(
            [x - half, y - depth, z + 4.],
            [x + half, y, z + 7.5],
            SNOWCAP,
        );
    // Two small groups of uneven icicles, never a regular fringe.
    for (dx, length) in [
        (-0.88, 8.),
        (-0.77, 13.),
        (-0.67, 4.),
        (0.33, 9.),
        (0.43, 5.),
    ] {
        let px = x + half * dx;
        m = m.cylinder([px, y - 1., z + 2. - length], 2, 0.93, length, plain(RIME));
    }
    m
}
