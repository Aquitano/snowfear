//! The bodies of people and creatures for whoever sees them with their own eyes, in parts that move. They have the
//! measures and the colours of `assets/figures/paint`, where the flat ones are drawn.
//!
//! Each part is made around the joint at which it hangs, looks along x, and has its right side at +y.

pub mod hats;

mod institute;

mod works;

mod woods;

use super::{
    creatures::{Creature, Guise},
    figures::frosted,
    raster::{Material, Model, Ramp, Texture, cut, plain, textured},
};
use crate::wardrobe::Skin;
use bevy::prelude::Vec2;

// The colours of the sheets, each from dark to light.
const INK: Ramp = [0x0b0b0d, 0x0e0e11, 0x121114, 0x161518, 0x1d1c20];
const DARK: Ramp = [0x1a191d, 0x222125, 0x2b2a2e, 0x36353b, 0x45434a];
const JACKET: Ramp = [0x2b2021, 0x412c26, 0x57392e, 0x673f30, 0x7a5140];
const FUR: Ramp = [0x4a3f39, 0x62534a, 0x7b6c62, 0x8d7c70, 0xa39284];
const SCARF: Ramp = [0x182123, 0x212c2e, 0x2b3a3b, 0x354a4a, 0x45605e];
const SKIN: Ramp = [0x5c3f35, 0x88604e, 0xa37560, 0xb5866f, 0xc99a82];
const PALE: Ramp = [0x5c4236, 0x86654f, 0xa37962, 0xb88d71, 0xcaa184];
const PINK: Ramp = [0x513d37, 0x74564b, 0x8f6c5f, 0xa07e6f, 0xb8968a];
const BALD: Ramp = [0x2a1f1e, 0x41302c, 0x553e37, 0x65493e, 0x7a5749];
const BAND: Ramp = [0x4a4746, 0x5f5d5d, 0x6e6d6d, 0x7f7e7e, 0x989797];
const BAG: Ramp = [0x2a2220, 0x3d332e, 0x4a3f39, 0x584b44, 0x6b5c52];
const OLIVE: Ramp = [0x242321, 0x2f2d29, 0x3d3a33, 0x4f4c42, 0x656152];
const PLAID: Ramp = [0x241d1d, 0x2f2523, 0x3d302b, 0x4c3b33, 0x5c493e];
const GREY: Ramp = [0x201f22, 0x2e2c30, 0x3d3b40, 0x4c4a4e, 0x626064];
const APRON: Ramp = [0x2a2422, 0x342c2a, 0x3c3331, 0x493e39, 0x5c4c42];
const NAVY: Ramp = [0x15161b, 0x1c1d24, 0x22242d, 0x2a2e3a, 0x384050];
const WINE: Ramp = [0x2a1d21, 0x3b282d, 0x4c3239, 0x5e4046, 0x74515a];
const HELMET: Ramp = [0x4b3f38, 0x6b5137, 0x926a37, 0xa87c42, 0xc4964f];
const LENS: Ramp = [0xa38762, 0xc3a67c, 0xdcc096, 0xf0dcb4, 0xfff2d6];
const SHIRT: Ramp = [0x211f21, 0x2a2729, 0x332e2f, 0x3d3535, 0x4d4342];
const TEAL: Ramp = [0x1a1f22, 0x23292d, 0x2b3439, 0x35434a, 0x465a62];
const CANVAS: Ramp = [0x27241f, 0x35312c, 0x443e35, 0x544c3f, 0x6c5f4d];
const RAGS: Ramp = [0x1c1b1e, 0x272528, 0x322f32, 0x3e3a3c, 0x4e4a4d];
const TATTERS: Ramp = [0x2a2322, 0x372e2c, 0x443733, 0x54443a, 0x68564a];
const OILSKIN: Ramp = [0x3f3012, 0x6b521a, 0x95752a, 0xb8943a, 0xd3b35a];
const GINGER: Ramp = [0x3a1c10, 0x5e2d17, 0x733820, 0x84411f, 0xa65b2e];
const DIVING: Ramp = [0x2b2a22, 0x3f3d30, 0x575341, 0x6e6952, 0x878067];
const BRAZEN: Ramp = [0x38200f, 0x633719, 0x8f5426, 0xb5773a, 0xd6a05f];
const SLATE: Ramp = [0x1e2630, 0x2b3643, 0x3a4858, 0x4b5c6d, 0x5f7183];
const LINEN: Ramp = [0x55565a, 0x77787a, 0x989894, 0xb4b3ab, 0xcbc9be];
const BURGUNDY: Ramp = [0x241015, 0x3b1820, 0x55232b, 0x6d3037, 0x844448];
const BRASS: Ramp = [0x4b3c2f, 0x6b573f, 0x8d7552, 0xa88b5f, 0xc4a777];
const DEAD: Ramp = [0x262a33, 0x444a55, 0x646c76, 0x868e92, 0xb3b8b1];
const BONE: Ramp = [0x8d9597, 0xb3b8b1, 0xd3d3c5, 0xe0e0d4, 0xeceadf];
const WRAP: Ramp = [0x3c3432, 0x4f4540, 0x65584f, 0x78695e, 0x8f7f72];
const BANDAGE: Ramp = [0x3c3330, 0x4a403b, 0x594d46, 0x655950, 0x7a6c60];
const STEEL: Ramp = [0x252b30, 0x3a444c, 0x5c676e, 0x737f85, 0x8c979c];
const IRON: Ramp = [0x15191d, 0x252b30, 0x3a4248, 0x566067, 0x7d888c];
const SCALE: Ramp = [0x2c1a14, 0x4d2c1e, 0x74432a, 0x8a5530, 0xa56c40];
const LEATHER: Ramp = [0x1e1210, 0x341c15, 0x4d2c1e, 0x643823, 0x7e4a2c];
const BLOOD: Ramp = [0x1d080b, 0x3a0f11, 0x5a161a, 0x7a2020, 0x9a3129];
const BURNT: Ramp = [0x241210, 0x44201a, 0x64301e, 0x8c4224, 0xb35c30];
const ICICLE: Ramp = [0x4c6072, 0x7690a0, 0xa5bcc6, 0xd5e3e6, 0xeef5f5];
// What glows only uses the upper half.
const FIRE: Ramp = [0x7a1d0f, 0x9c2a12, 0xc03f18, 0xee7a28, 0xffb950];
const DYING_FIRE: Ramp = [0x44120c, 0x5c170d, 0x7a1d0f, 0xb03a16, 0xd85a20];
const WHITE_HEAT: Ramp = [0xee7a28, 0xee7a28, 0xf28c30, 0xffb950, 0xffd98a];

const AHEAD: [f32; 3] = [1.0, 0.0, 0.0];
const BEHIND: [f32; 3] = [-1.0, 0.0, 0.0];
const RIGHT: [f32; 3] = [0.0, 1.0, 0.0];
const LEFT: [f32; 3] = [0.0, -1.0, 0.0];

/// Whose body it is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Whose {
    Person(Skin, Option<Guise>),
    /// Frozen where they stood.
    Iced(Skin),
    Beast(Creature),
}

/// Where the joints are, in pixels of model space.
#[derive(Clone, Copy)]
pub struct Bones {
    /// The hips above the ground, and each of them from the middle.
    pub hip: f32,
    pub hips: f32,
    /// From the hips to the shoulders: ahead, aside and up.
    pub shoulder: [f32; 3],
    pub upper_arm: f32,
    pub forearm: f32,
    /// Where the elbows point: ahead, up and away from the body.
    pub elbow: [f32; 3],
    /// From the hips to the neck, ahead and up.
    pub neck: [f32; 2],
}

/// Everything that a body is made of. Whoever has no legs has none here.
pub struct Limbs<Part = Model> {
    pub bones: Bones,
    pub trunk: Part,
    pub head: Part,
    /// The left one first.
    pub upper_arms: [Part; 2],
    pub forearms: [Part; 2],
    pub legs: [Part; 2],
}

impl<Part> Limbs<Part> {
    pub fn map<Other>(self, mut make: impl FnMut(Part) -> Other) -> Limbs<Other> {
        Limbs {
            bones: self.bones,
            trunk: make(self.trunk),
            head: make(self.head),
            upper_arms: self.upper_arms.map(&mut make),
            forearms: self.forearms.map(&mut make),
            legs: self.legs.map(&mut make),
        }
    }
}

const PERSON: Bones = Bones {
    hip: 13.0,
    hips: 4.6,
    shoulder: [0.0, 8.4, 12.6],
    upper_arm: 7.5,
    forearm: 8.0,
    elbow: [-0.7, -0.6, 0.45],
    neck: [0.8, 16.5],
};

pub fn limbs(whose: Whose) -> Option<Limbs> {
    match whose {
        Whose::Person(skin, guise) => Some(person(skin, guise)),
        Whose::Iced(skin) => {
            Some(person(skin, None).map(|part| part.recoloured(|ramp| ramp.map(frosted))))
        }
        Whose::Beast(who) => beast(who),
    }
}

/// What the letters in the drawings below stand for.
fn ink(letter: char) -> Option<Material> {
    Some(match letter {
        'k' => plain(INK).grimy(0.0),
        // Teeth, and what is left of a face.
        't' => plain(BONE).grimy(0.0),
        's' => dead_skin(),
        'p' => pale_skin(),
        'd' => plain([DEAD[0]; 5]),
        'g' => blood(),
        'h' => textured(DARK, Texture::Shaggy),
        // A fire, from its edge to its middle.
        'b' => plain(BURNT),
        'o' => textured(DYING_FIRE, Texture::Glowing),
        'e' => textured(FIRE, Texture::Glowing),
        'y' => textured(WHITE_HEAT, Texture::Glowing),
        'm' => plain([IRON[1]; 5]),
        'n' => plain([IRON[4]; 5]),
        'l' => plain(SCALE),
        'f' => plain(ICICLE),
        // What people wear, and their brows.
        'q' => plain([0x33241f; 5]),
        'w' => plain(BAND),
        'x' => plain([0x242c3b, 0x242c3b, 0x333c52, 0x46526e, 0x4d6186]),
        'G' => plain(BRASS).grimy(0.0),
        'a' => plain(APRON),
        'c' => plain(CANVAS),
        'u' => plain([0x4e453a; 5]),
        'v' => plain([DARK[4]; 5]),
        'z' => plain([NAVY[4]; 5]),
        // The cross of a nurse.
        'r' => plain([0xb92c31; 5]).grimy(0.0),
        _ => return None,
    })
}

fn dead_skin() -> Material {
    textured(DEAD, Texture::Veined)
}

/// Where it is stretched over the bone.
fn pale_skin() -> Material {
    textured(
        [0x444a55, 0x69717a, 0x868e92, 0xa0a6a4, 0xc3c6bb],
        Texture::Veined,
    )
}

fn blood() -> Material {
    textured(BLOOD, Texture::Shaggy)
}

/// Iron with so much rust on it.
fn iron(rust: f32) -> Material {
    textured(IRON, Texture::Eaten(SCALE, rust))
}

fn stiff(cloth: Ramp) -> Material {
    textured(cloth, Texture::Creased)
}

impl Model {
    /// A ball with few corners.
    fn lump(self, center: [f32; 3], [deep, wide, high]: [f32; 3], material: Material) -> Self {
        let rings = [(-1.0, 0.5), (-0.5, 0.92), (0.35, 0.98), (1.0, 0.52)];
        let rings = rings.map(|(up, full)| [deep * full, wide * full, high * up]);
        self.turned(center, &rings, material)
    }

    /// Something round along the upright line, by its height and how thick it is there, from below.
    fn limb(self, rings: &[(f32, f32)], material: Material) -> Self {
        self.round([0.0; 3], rings, material)
    }

    /// The same around the upright line through another place.
    pub(super) fn round(self, base: [f32; 3], rings: &[(f32, f32)], material: Material) -> Self {
        let rings: Vec<[f32; 3]> = rings
            .iter()
            .map(|&(up, thick)| [thick, thick, up])
            .collect();
        self.turned(base, &rings, material)
    }

    /// Something thin along a bent line.
    pub(super) fn bent(self, line: &[[f32; 3]], thick: f32, material: Material) -> Self {
        line.array_windows::<2>().fold(self, |model, &[from, to]| {
            model.capsule(from, to, thick, material)
        })
    }
}

/// Both feet of somebody are the same. The toes shine where the leather has worn off.
fn boot(leg: Model, ankle: f32, sole: f32, leather: Material) -> Model {
    let foot = [
        [4.7, 3.2, sole + 0.8],
        [5.1, 3.7, sole + 2.0],
        [4.4, 3.4, sole + 3.9],
        [2.6, 2.6, ankle],
    ];
    leg.turned([1.2, 0.0, 0.0], &foot, leather)
        .patched([5.6, 0.0, sole + 3.1], [1.7, 1.9, 0.9], plain(BAND))
        .turned(
            [1.3, 0.0, 0.0],
            &[[5.2, 3.8, sole], [5.2, 3.8, sole + 1.2]],
            plain(INK),
        )
}

fn leg(trousers: Material) -> Model {
    let sole = -PERSON.hip;
    let leg = Model::body().limb(
        &[
            (-9.0, 3.5),
            (-6.6, 4.0),
            (-2.0, 4.1),
            (1.0, 3.6),
            (2.6, 2.0),
        ],
        trousers,
    );
    boot(leg, sole + 5.4, sole, plain(DARK))
}

/// What somebody wears on their arms, and how thick that is.
#[derive(Clone, Copy)]
struct Sleeve {
    cloth: Material,
    thick: f32,
    glove: Material,
}

impl Sleeve {
    fn upper(self) -> Model {
        let thick = self.thick;
        let rings = [
            (-PERSON.upper_arm - 1.6, thick * 0.78),
            (-PERSON.upper_arm + 1.0, thick * 0.98),
            (-2.4, thick),
            (1.0, thick * 0.9),
            (3.0, thick * 0.45),
        ];
        Model::body().limb(&rings, self.cloth)
    }

    /// `side` is where the thumb is not.
    fn lower(self, side: f32) -> Model {
        let (thick, wrist) = (self.thick, -PERSON.forearm + 3.0);
        let rings = [
            (wrist - 0.4, thick * 0.74),
            (wrist + 1.2, thick * 0.88),
            (-0.6, thick * 0.94),
            (2.2, thick * 0.6),
        ];
        Model::body()
            .limb(&rings, self.cloth)
            .lump([0.0, 0.0, wrist - 2.4], [2.7, 2.5, 3.2], self.glove)
            .capsule(
                [1.4, -side * 1.6, wrist - 1.0],
                [2.4, -side * 2.4, wrist - 2.8],
                1.1,
                self.glove,
            )
    }
}

/// The rings of a coat around the trunk, from its hem to the neck.
fn coat(girth: f32, hem: f32, cloth: Material) -> Model {
    let around = |full: f32, up: f32| [6.3 * girth * full, 7.4 * girth * full, up];
    let mut rings = vec![
        around(0.96, hem),
        around(1.03, 5.6),
        around(0.98, 10.4),
        around(0.78, 13.8),
        around(0.4, 16.2),
    ];
    if hem < -3.0 {
        // Wide enough for the legs in it.
        rings[0] = around(1.24, hem);
        rings.insert(1, around(1.12, 0.6));
    }
    Model::body().turned([0.0; 3], &rings, cloth)
}

/// A belt around such a coat, with a buckle.
fn belted(coat: Model, girth: f32, up: f32, belt: Material) -> Model {
    let (deep, wide) = (6.7 * girth, 7.8 * girth);
    let front = deep + 0.7;
    coat.turned(
        [0.0, 0.0, up],
        &[[deep, wide, 0.0], [deep, wide, 2.2]],
        belt,
    )
    .cuboid(
        [deep - 0.6, -1.5, up - 0.4],
        [front, 1.5, up + 2.6],
        plain(BRASS).grimy(0.0),
    )
    .drawn(AHEAD, (0.0, up + 2.0), "k", ink)
}

/// A bag at the right hip.
fn bag(coat: Model, up: f32, leather: Ramp) -> Model {
    coat.carved([3.0, 3.6, up], [7.6, 8.4, up + 6.0], &[], plain(leather))
        .drawn(AHEAD, (-6.0, up + 4.0), "kkkkk\n..G..", ink)
}

/// Fur that lies around the neck, high behind and open in front.
fn fur_collar(coat: Model, size: f32) -> Model {
    let fur = textured(FUR, Texture::Shaggy);
    coat.lump(
        [-3.4 * size, 0.0, 15.8 + size],
        [4.2 * size, 6.4 * size, 3.7 * size],
        fur,
    )
    .lump(
        [0.8, 5.4 * size, 14.6 + size * 0.6],
        [4.6 * size, 2.7 * size, 3.7 * size],
        fur,
    )
    .lump(
        [0.8, -5.4 * size, 14.6 + size * 0.6],
        [4.6 * size, 2.7 * size, 3.7 * size],
        fur,
    )
    .capsule([4.6, 4.2 * size, 13.6], [6.6 * size, 2.6, 8.0], 1.8, fur)
    .capsule([4.6, -4.2 * size, 13.6], [6.6 * size, -2.6, 8.0], 1.8, fur)
}

const BROWS_AND_EYES: &str = "\
qq..qq
.k..k.";

/// A bare head with a nose, and the brows and eyes of somebody who is cold.
fn head(skin: Ramp) -> Model {
    let skin = plain(skin).grimy(0.1);
    Model::body()
        .turned(
            [0.2, 0.0, 3.0],
            &[
                [2.6, 2.6, -5.2],
                [4.0, 3.8, -3.2],
                [4.5, 4.2, 0.6],
                [3.9, 3.7, 3.8],
                [1.9, 1.8, 5.4],
            ],
            skin,
        )
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink)
        .cuboid([3.8, -0.8, 1.8], [5.5, 0.8, 3.8], skin)
}

/// Hair around the mouth that reaches down so far.
fn beard(head: Model, color: Ramp, long: f32) -> Model {
    let hair = textured(color, Texture::Shaggy);
    // A long one lies on the chest.
    head.turned(
        [0.4 + long * 0.35, 0.0, 0.0],
        &[
            [1.4, 1.6, -long],
            [3.3, 3.4, -long * 0.45],
            [4.0, 4.0, 0.6],
            [3.6, 4.0, 2.0],
        ],
        hair,
    )
}

/// A knitted cap with its edge folded up.
fn cap(head: Model, wool: Ramp) -> Model {
    let ribbed = textured(wool, Texture::Folds(2.0)).grimy(0.1);
    head.turned(
        [0.0, 0.0, 0.0],
        &[
            [5.3, 5.1, 7.4],
            [5.0, 4.8, 9.4],
            [3.4, 3.3, 11.4],
            [1.2, 1.2, 12.0],
        ],
        ribbed,
    )
    .turned([0.0; 3], &[[5.6, 5.4, 4.8], [5.8, 5.6, 8.0]], ribbed)
}

const ZIP: &str = "k\nk\nk\nk\nk\nk\nk\nk\nk\nk\nk\nk\nk\nk\nk";

fn lineman() -> (Model, Model, Sleeve) {
    let quilted = textured(JACKET, Texture::Wound(4.3)).grimy(0.4);
    let coat = coat(1.02, -1.2, quilted).drawn(AHEAD, (0.0, 14.0), ZIP, ink);
    let coat = fur_collar(coat, 1.0).lump(
        [2.6, 0.0, 14.4],
        [3.7, 3.8, 2.6],
        textured(SCARF, Texture::Wound(2.0)),
    );
    let head = cap(beard(head(SKIN), DARK, 2.6), DARK);
    (
        bag(coat, 0.0, BAG),
        head,
        Sleeve {
            cloth: quilted,
            thick: 4.1,
            glove: plain(DARK),
        },
    )
}

const LAPELS: &str = "\
.v......v.
..v....v..
...v..v...
....vv....
.G..k...G.
....k.....
....k.....
....k.....
.G..k...G.
....k.....
....k.....
....k.....
....k.....
....k.....
.G..kk..G.
....kk....
...kkk....
...kkkk...
...kkkk...";
const BACK_SEAM: &str = "v\nv\nv\nv\nv\nv\nv\nv\nk\nk\nk\nk\nk\nk\nk\nk\nk\nk";

fn officer() -> (Model, Model, Sleeve) {
    let cloth = stiff(DARK);
    let gilt = plain([0x3a2f26, 0x4b3c2f, 0x5c4b38, 0x6b573f, 0x8d7552]);
    let coat = coat(0.97, -7.4, cloth)
        .drawn(AHEAD, (0.0, 13.0), LAPELS, ink)
        .drawn(BEHIND, (0.0, 13.0), BACK_SEAM, ink)
        // The collar is up.
        .turned(
            [-0.8, 0.0, 0.0],
            &[[6.0, 6.4, 13.4], [5.8, 6.2, 15.8], [5.2, 5.6, 17.8]],
            cloth,
        )
        .drawn(BEHIND, (0.0, 14.4), "GGGGGGGGGG", ink)
        .carved(
            [-1.9, 6.0, 14.6],
            [1.9, 10.2, 16.0],
            &[cut([0.0, 0.5, 1.0], [0.0, 7.6, 16.0])],
            gilt,
        )
        .carved(
            [-1.9, -10.2, 14.6],
            [1.9, -6.0, 16.0],
            &[cut([0.0, -0.5, 1.0], [0.0, -7.6, 16.0])],
            gilt,
        );
    let head = beard(head(BALD), DARK, 2.0);
    let sleeve = Sleeve {
        cloth,
        thick: 3.8,
        glove: plain(DARK),
    };
    (belted(coat, 0.97, 3.2, plain(INK)), head, sleeve)
}

const TURNED_UP: &str = "\
vvvvvvvv
........
........
........
kkkkkkkk";

fn trapper() -> (Model, Model, Sleeve) {
    let quilted = textured(PLAID, Texture::Wound(4.0)).grimy(0.4);
    let cloth = plain(OLIVE);
    let coat = coat(1.05, -1.2, quilted)
        .drawn(AHEAD, (0.0, 14.0), ZIP, ink)
        // The hood hangs down behind.
        .lump(
            [-5.8, 0.0, 12.4],
            [2.8, 4.8, 4.4],
            textured(OLIVE, Texture::Creased),
        )
        .lump([0.0, 0.0, 15.4], [5.4, 6.2, 2.4], quilted);
    let head = beard(head(SKIN), BAND, 5.2)
        .turned(
            [-0.2, 0.0, 0.0],
            &[[5.4, 5.2, 7.0], [5.2, 5.0, 10.2], [3.6, 3.6, 12.2]],
            cloth,
        )
        // Its edge is turned up, and the flaps hang over the ears.
        .cuboid([3.0, -5.2, 6.2], [6.6, 5.2, 10.8], cloth)
        .drawn(AHEAD, (0.0, 10.8), TURNED_UP, ink)
        .cuboid([-6.0, -5.2, -1.0], [-3.0, 5.2, 10.4], cloth)
        .drawn(BEHIND, (0.0, 6.2), "kkkkkkkkkk", ink)
        .carved(
            [-3.6, 4.2, -2.4],
            [2.6, 6.8, 9.6],
            &[cut([0.0, 1.0, 0.35], [0.0, 6.8, 5.0])],
            cloth,
        )
        .carved(
            [-3.6, -6.8, -2.4],
            [2.6, -4.2, 9.6],
            &[cut([0.0, -1.0, 0.35], [0.0, -6.8, 5.0])],
            cloth,
        );
    (
        coat,
        head,
        Sleeve {
            cloth: quilted,
            thick: 4.2,
            glove: plain(DARK),
        },
    )
}

const APRON_FRONT: &str = "\
.vaaaaaav.
.a......a.
.a.kk...a.
.a.kkk..a.
.a.kkkk.a.
.a..kk..a.
.a......a.
.a......a.
.a......a.
.a......a.
.aaaaaaaa.";
const CROSSED_STRAPS: &str = "\
uu......uu
.uu....uu.
..uu..uu..
...uGGu...
...uGGu...
..uu..uu..
.uu....uu.
uu......uu
uuuuuuuuuu";

fn welder() -> (Model, Model, Sleeve) {
    let cloth = plain(GREY).grimy(0.7);
    let glass = plain([0x242c3b, 0x2c3448, 0x333c52, 0x46526e, 0x6a7ea6]);
    let leather = plain(APRON).grimy(0.5);
    let brass = plain(BRASS).grimy(0.0);
    let coat = coat(0.97, -1.4, cloth)
        .drawn(BEHIND, (0.0, 12.0), CROSSED_STRAPS, ink)
        .carved(
            [2.0, -5.2, -7.4],
            [7.5, 5.2, 10.6],
            &[
                cut([1.0, 0.0, 0.18], [7.5, 0.0, 6.0]),
                cut([1.0, 0.6, 0.0], [7.5, 3.6, 0.0]),
                cut([1.0, -0.6, 0.0], [7.5, -3.6, 0.0]),
            ],
            leather,
        )
        .drawn(AHEAD, (0.0, 10.0), APRON_FRONT, ink)
        .cuboid([5.4, 2.6, 9.4], [7.7, 5.0, 11.8], brass)
        .cuboid([5.4, -5.0, 9.4], [7.7, -2.6, 11.8], brass)
        .drawn(AHEAD, (0.0, 11.0), "k......k", ink)
        .lump([-0.6, 0.0, 15.2], [6.2, 7.2, 2.9], cloth);
    let coat = bag(coat, 0.4, BAG);
    let head = head(SKIN)
        // A hood, open in front.
        .turned(
            [-0.9, 0.0, 0.0],
            &[
                [4.8, 5.2, -2.0],
                [5.2, 5.4, 2.6],
                [5.1, 5.2, 6.6],
                [3.9, 3.9, 10.0],
                [1.4, 1.4, 11.6],
            ],
            cloth,
        )
        .cuboid([3.0, -4.7, 3.8], [4.8, 4.7, 6.0], plain(INK))
        .cylinder([4.0, -2.2, 4.9], 0, 2.0, 1.5, plain(BAND))
        .cylinder([4.0, 2.2, 4.9], 0, 2.0, 1.5, plain(BAND))
        .cylinder([5.3, -2.2, 4.9], 0, 1.4, 0.4, glass)
        .cylinder([5.3, 2.2, 4.9], 0, 1.4, 0.4, glass)
        .patched([4.6, 0.0, 0.6], [2.4, 2.2, 1.6], plain(SKIN).grimy(0.0));
    (
        coat,
        head,
        Sleeve {
            cloth,
            thick: 3.9,
            glove: plain(DARK),
        },
    )
}

const BUTTONED: &str = "\
G.....k.
......k.
......k.
G.....k.
......k.
......k.
G.....k.
......k.
......k.
......k.";
const HALF_BELT: &str = "\
...z...
...z...
...z...
GzzzzzG
...z...
...z...
...k...
...k...";

fn student() -> (Model, Model, Sleeve) {
    let cloth = plain(NAVY).grimy(0.4);
    let wool = textured(WINE, Texture::Wound(2.2));
    let coat = coat(0.92, -4.6, cloth)
        .drawn(AHEAD, (-1.0, 9.4), BUTTONED, ink)
        .drawn(BEHIND, (0.0, 9.4), HALF_BELT, ink)
        .turned(
            [0.2, 0.0, 0.0],
            &[[6.0, 6.0, 12.4], [6.4, 6.2, 14.6], [5.0, 5.0, 17.4]],
            wool,
        )
        .carved(
            [4.4, -0.6, 0.0],
            [7.0, 3.0, 14.0],
            &[cut([1.0, 0.0, 0.1], [7.0, 0.0, 8.0])],
            textured(WINE, Texture::Folds(3.0)),
        );
    let hair = textured(DARK, Texture::Shaggy);
    let head = head(PALE)
        .turned(
            [-0.7, 0.0, 0.0],
            &[
                [4.2, 4.6, 0.4],
                [4.9, 5.0, 4.0],
                [5.4, 5.3, 7.4],
                [4.4, 4.2, 10.2],
                [1.8, 1.6, 11.6],
            ],
            hair,
        )
        .patched([4.4, 0.0, 2.6], [2.4, 3.8, 3.2], plain(PALE).grimy(0.0))
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink)
        // Nobody has combed it for a long time.
        .drawn(AHEAD, (0.0, 7.0), "hhhhhhhh\nhhhhh.hh\nh.hh...h", ink)
        .capsule([2.6, 2.0, 9.4], [6.2, 3.4, 7.4], 1.2, hair)
        .capsule([2.6, -1.6, 9.8], [5.8, -3.0, 8.2], 1.2, hair)
        .capsule([-1.0, 1.4, 11.0], [1.6, 3.4, 12.6], 1.0, hair)
        .capsule([-1.0, -1.2, 11.0], [-3.8, -3.4, 12.2], 1.0, hair);
    (
        coat,
        head,
        Sleeve {
            cloth,
            thick: 3.4,
            glove: plain(NAVY),
        },
    )
}

const SLUNG_LEFT: &str = "\
aa..........
.aaa........
...aaa......
.....aaa....
.......aaa..
.........aaa
..........aa";
const SLUNG_RIGHT: &str = "\
..........aa
.........aaa
.......aaa..
.....aaa....
...aaa......
.aaa........
aa..........";

fn hunter() -> (Model, Model, Sleeve) {
    let quilted = textured(OLIVE, Texture::Wound(4.2)).grimy(0.4);
    let leather = plain(PLAID);
    let coat = coat(1.17, -3.8, quilted)
        .drawn(AHEAD, (0.0, 11.0), SLUNG_RIGHT, ink)
        .drawn(BEHIND, (0.0, 11.0), SLUNG_LEFT, ink);
    let coat = fur_collar(belted(coat, 1.17, 1.8, leather), 1.24).lump(
        [2.6, 0.0, 14.2],
        [3.6, 3.8, 2.6],
        plain(DARK),
    );
    let head = beard(head(PINK), DARK, 2.2);
    let sleeve = Sleeve {
        cloth: quilted,
        thick: 4.6,
        glove: leather,
    };
    (bag(coat, -1.4, PLAID), head, sleeve)
}

const BIB: &str = "\
..kkkkkk..
.kvvvvvvk.
.k......k.
.k.kkkk.k.
.k.vvvv.k.
kk.k..k.kk
k..kkkk..k
k........k
k........k
k........k";
const BRACES: &str = "\
w........w
.w......w.
..w....w..
...w..w...
....ww....
....GG....
....ww....
....ww....
....ww....
kkkkkkkkkk
..........
.www..www.";

fn miner() -> (Model, Model, Sleeve) {
    let shirt = textured(SHIRT, Texture::Folds(3.0)).grimy(0.4);
    let brass = plain(BRASS).grimy(0.0);
    let steel = plain(BAND).grimy(0.0);
    let coat = coat(0.98, -2.0, shirt)
        .patched([0.0, 0.0, -1.0], [9.0, 9.0, 6.0], stiff(DARK))
        .patched([6.0, 0.0, 5.0], [3.0, 4.6, 6.0], stiff(DARK))
        .drawn(AHEAD, (0.0, 10.4), BIB, ink)
        .drawn(BEHIND, (0.0, 13.0), BRACES, ink)
        .capsule([5.6, 3.6, 10.8], [3.6, 4.4, 14.6], 1.0, plain(DARK))
        .capsule([5.6, -3.6, 10.8], [3.6, -4.4, 14.6], 1.0, plain(DARK))
        .cuboid([5.4, 2.6, 9.6], [7.3, 4.8, 11.8], brass)
        .cuboid([5.4, -4.8, 9.6], [7.3, -2.6, 11.8], brass)
        .drawn(AHEAD, (0.0, 11.0), "k......k", ink)
        // A wrench hangs at the hip.
        .capsule([6.0, 6.0, -2.4], [7.0, 4.2, 3.0], 0.8, steel)
        .cuboid([5.8, 3.0, 3.0], [7.6, 5.6, 5.4], steel)
        .drawn(AHEAD, (-4.0, 5.4), "k", ink);
    let shell = plain(HELMET).grimy(0.35);
    let head = beard(head(SKIN), BAND, 4.6)
        .turned(
            [-0.8, 0.0, 0.0],
            &[[4.2, 4.8, -1.0], [4.4, 4.9, 6.4]],
            textured(BAND, Texture::Shaggy),
        )
        .patched([4.2, 0.0, 3.2], [2.4, 3.0, 1.9], plain(SKIN).grimy(0.0))
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink)
        .turned(
            [0.2, 0.0, 0.0],
            &[
                [7.0, 6.4, 5.4],
                [6.0, 5.6, 6.6],
                [5.4, 5.0, 9.4],
                [3.4, 3.0, 12.0],
                [1.4, 1.2, 12.8],
            ],
            shell,
        )
        .carved(
            [-5.6, -0.8, 7.6],
            [5.6, 0.8, 13.4],
            &[
                cut([1.0, 0.0, 1.0], [5.6, 0.0, 9.0]),
                cut([-1.0, 0.0, 1.0], [-5.6, 0.0, 9.0]),
            ],
            shell,
        )
        .cylinder([4.0, 0.0, 9.2], 0, 2.3, 2.6, plain(BAND))
        .cylinder(
            [6.5, 0.0, 9.2],
            0,
            1.7,
            0.5,
            textured(LENS, Texture::Glowing),
        );
    let sleeve = Sleeve {
        cloth: shirt,
        thick: 3.9,
        glove: plain(SHIRT),
    };
    (coat, head, sleeve)
}

const PACK_STRAPS: &str = "\
.kk....kk.
.kk....kk.
.kk....kk.
.kk....kk.
kGGkkkkGGk
.kk....kk.
.kk....kk.
..........
.kkkkkkkk.
.k......k.
.k......k.
.k......k.";
const TIED: &str = "\
..kk.......kk..
..kk.......kk..
..kk.......kk..
..kk.......kk..
..kk.......kk..
..kk.......kk..
..kk.......kk..";
const ROLLED_UP: &str = "\
.kkkk.
k....k
k.kk.k
k.k..k
k.kkk.
.k....";

fn hiker() -> (Model, Model, Sleeve) {
    let quilted = textured(TEAL, Texture::Wound(4.2)).grimy(0.4);
    let pack = plain(CANVAS).grimy(0.5);
    let straps = plain(CANVAS);
    let coat = coat(1.0, -1.2, quilted)
        .drawn(AHEAD, (0.0, 14.0), ZIP, ink)
        .turned(
            [-0.4, 0.0, 0.0],
            &[[6.4, 6.6, 13.0], [6.0, 6.2, 15.4], [5.0, 5.2, 17.4]],
            plain(TEAL),
        )
        .capsule([6.2, 4.4, 3.0], [4.2, 5.0, 14.4], 1.0, straps)
        .capsule([6.2, -4.4, 3.0], [4.2, -5.0, 14.4], 1.0, straps)
        .cuboid([5.6, 3.4, 5.0], [7.6, 5.2, 6.6], plain(BRASS))
        .cuboid([5.6, -5.2, 5.0], [7.6, -3.4, 6.6], plain(BRASS))
        .carved(
            [-12.0, -6.0, -0.6],
            [-5.0, 6.0, 13.6],
            &[
                cut([-1.0, 0.0, 0.7], [-12.0, 0.0, 10.4]),
                cut([-1.0, 0.0, -0.8], [-12.0, 0.0, 2.0]),
                cut([-0.7, 1.0, 0.0], [-12.0, 4.4, 0.0]),
                cut([-0.7, -1.0, 0.0], [-12.0, -4.4, 0.0]),
            ],
            pack,
        )
        .drawn(BEHIND, (0.0, 12.0), PACK_STRAPS, ink)
        .cylinder([-7.6, -7.5, 17.0], 1, 3.3, 15.0, plain(CANVAS).grimy(0.4))
        .drawn(BEHIND, (0.0, 20.6), TIED, ink)
        .drawn(RIGHT, (-7.6, 20.0), ROLLED_UP, ink)
        .drawn(LEFT, (7.6, 20.0), ROLLED_UP, ink);
    let locks = textured(DARK, Texture::Folds(1.9)).grimy(0.2);
    let head = beard(head(BALD), DARK, 2.0)
        .turned(
            [-0.6, 0.0, 0.0],
            &[
                [4.4, 4.5, 2.0],
                [5.2, 4.9, 5.8],
                [4.9, 4.6, 9.0],
                [2.8, 2.6, 11.4],
            ],
            locks,
        )
        .patched([4.6, 0.0, 2.8], [2.8, 4.2, 3.2], plain(BALD).grimy(0.0))
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink)
        // Tied into a bunch behind the crown.
        .capsule([-3.4, 0.0, 9.6], [-6.0, 0.6, 12.6], 1.3, locks)
        .capsule([-3.0, 1.0, 9.6], [-4.0, 3.0, 13.0], 1.1, locks)
        .capsule([-3.0, -1.0, 9.6], [-5.4, -2.6, 11.6], 1.1, locks);
    (
        bag(coat, -0.4, CANVAS),
        head,
        Sleeve {
            cloth: quilted,
            thick: 4.0,
            glove: plain(DARK),
        },
    )
}

const ROPE_BEFORE: &str = "\
...........cc
.........cc..
.......cc....
.....cc......
...cc........
.cc..........
c............";
const ROPE_BEHIND: &str = "\
cc...........
..ccc........
.....ccc.....
........ccc..
...........cc";

fn drifter() -> (Model, Model, Sleeve) {
    let cloth = stiff(RAGS);
    let tatters = textured(TATTERS, Texture::Folds(3.4)).grimy(0.5);
    let coat = coat(0.98, -2.0, cloth)
        .turned(
            [0.0; 3],
            &[[7.4, 8.4, -6.4], [6.9, 7.9, 0.0], [6.4, 7.4, 6.0]],
            tatters.torn(4.4),
        )
        .turned(
            [0.0; 3],
            &[
                [7.9, 9.0, 2.6],
                [7.2, 8.2, 9.0],
                [5.8, 6.6, 14.0],
                [3.6, 4.0, 16.6],
            ],
            cloth.torn(4.0).stained_from(3.0),
        )
        .drawn(AHEAD, (0.0, 13.0), ROPE_BEFORE, ink)
        .drawn(BEHIND, (0.0, 13.0), ROPE_BEHIND, ink);
    let head = beard(head(SKIN), FUR, 4.2)
        // A hood that falls in a point behind.
        .turned(
            [-1.0, 0.0, 0.0],
            &[
                [4.8, 5.4, -2.2],
                [5.3, 5.5, 3.0],
                [5.4, 5.3, 7.0],
                [4.2, 3.9, 10.6],
                [1.6, 1.4, 12.6],
            ],
            cloth,
        )
        .patched([4.8, 0.0, 4.0], [2.6, 5.4, 4.8], plain(TATTERS))
        .patched([4.8, 0.0, 3.4], [2.6, 4.4, 3.9], plain(INK))
        .patched([4.8, 0.0, 2.6], [2.8, 3.4, 2.3], plain(SKIN).grimy(0.0))
        .patched(
            [4.8, 0.0, -1.6],
            [2.8, 4.4, 2.8],
            textured(FUR, Texture::Shaggy),
        )
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink)
        .capsule([-4.0, 0.0, 8.0], [-6.6, 0.0, 4.0], 1.9, cloth);
    (
        coat,
        head,
        Sleeve {
            cloth,
            thick: 4.0,
            glove: plain(DARK),
        },
    )
}

const STORM_FLAP: &str = "\
k...k
k.k.k
k...k
k...k
k.k.k
k...k
k...k
k.k.k
k...k
k...k
k.k.k
k...k
k...k
k.k.k
k...k
k...k";

fn fisher() -> (Model, Model, Sleeve) {
    let cloth = stiff(OILSKIN);
    let coat = coat(1.02, -6.4, cloth)
        .drawn(AHEAD, (0.6, 11.6), STORM_FLAP, ink)
        .turned(
            [-0.4, 0.0, 0.0],
            &[[6.2, 6.6, 12.6], [6.0, 6.4, 14.8], [4.8, 5.0, 16.6]],
            cloth,
        );
    let head = beard(head(PINK), GINGER, 5.0)
        .turned(
            [-0.2, 0.0, 0.0],
            &[
                [6.0, 5.9, 6.2],
                [5.8, 5.6, 8.6],
                [3.9, 3.8, 11.2],
                [1.4, 1.4, 12.4],
            ],
            cloth,
        )
        // The brim falls far down the neck, and one looks out below it in front.
        .turned(
            [-2.4, 0.0, 0.0],
            &[[9.4, 8.2, 4.4], [9.0, 7.9, 5.2], [7.6, 6.4, 7.4]],
            cloth,
        )
        .patched([5.0, 0.0, 3.0], [2.6, 3.4, 2.0], plain(PINK).grimy(0.0))
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink);
    let sleeve = Sleeve {
        cloth,
        thick: 4.1,
        glove: plain(DARK),
    };
    (coat, head, sleeve)
}

const LEAD: &str = "\
nnn.nnn.nnn
nmm.nmm.nmm
nmm.nmm.nmm
kkk.kkk.kkk";

fn diver() -> (Model, Model, Sleeve) {
    let suit = textured(DIVING, Texture::Creased).grimy(0.4);
    let metal = plain(BRAZEN).grimy(0.2);
    let glass = plain([0x242c3b, 0x2c3448, 0x333c52, 0x46526e, 0x6a7ea6]).grimy(0.0);
    let coat = belted(coat(1.06, -1.6, suit), 1.06, 1.6, plain(APRON))
        .drawn(LEFT, (0.0, 4.0), LEAD, ink)
        .drawn(RIGHT, (0.0, 4.0), LEAD, ink)
        // The collar to which the helmet is screwed.
        .turned(
            [0.0; 3],
            &[
                [7.4, 9.0, 10.6],
                [7.2, 8.4, 12.8],
                [6.2, 6.6, 15.0],
                [6.0, 6.2, 16.6],
            ],
            plain(STEEL).grimy(0.2),
        )
        // What he breathes, and the hose for it.
        .capsule([-9.4, 0.0, 2.6], [-9.4, 0.0, 10.6], 3.7, plain(TEAL))
        .drawn(
            BEHIND,
            (0.0, 9.6),
            "kkkkkkkk\n........\n........\n........\nkkkkkkkk",
            ink,
        )
        .bent(
            &[[-9.4, 0.0, 14.0], [-10.4, 0.0, 17.0], [-6.8, 0.0, 19.4]],
            1.1,
            textured(APRON, Texture::Folds(1.6)),
        );
    let window = |head: Model, way: [f32; 3], wide: f32| {
        let along = usize::from(way[1] != 0.0);
        let at = |far: f32| [way[0] * far, way[1] * far, 3.0];
        // Something that lies along an axis grows from its lower end.
        let from = |far: f32, long: f32| match way[0] + way[1] > 0.0 {
            true => at(far),
            false => at(far + long),
        };
        head.cylinder(from(6.2, 1.5), along, wide, 1.5, metal)
            .cylinder(from(7.3, 0.7), along, wide - 0.9, 0.7, glass)
    };
    let ball = Model::body().turned(
        [0.0, 0.0, 3.0],
        &[
            [4.4, 4.4, -6.0],
            [6.6, 6.5, -3.8],
            [7.4, 7.3, 0.0],
            [6.5, 6.4, 4.2],
            [4.2, 4.1, 7.0],
            [1.4, 1.4, 8.3],
        ],
        metal,
    );
    let head = [(AHEAD, 3.5), (LEFT, 2.7), (RIGHT, 2.7)]
        .into_iter()
        .fold(ball, |head, (way, wide)| window(head, way, wide));
    let sleeve = Sleeve {
        cloth: suit,
        thick: 4.3,
        glove: plain(APRON),
    };
    (coat, head, sleeve)
}

const RED_CROSS: &str = "\
.r.
rrr
.r.";
const BOW: &str = "\
LL...LL
LLLkLLL
.LkLkL.
..L.L..
.LL.LL.
.L...L.";

fn nurse() -> (Model, Model, Sleeve) {
    let cloth = textured(SLATE, Texture::Folds(3.2)).grimy(0.3);
    let linen = plain(LINEN).grimy(0.2);
    let bow = |letter: char| match letter {
        'L' => Some(plain(LINEN).grimy(0.0)),
        _ => ink(letter),
    };
    let dress = Model::body()
        .turned(
            [0.0; 3],
            &[
                [9.4, 9.8, -11.0],
                [7.8, 8.3, -5.0],
                [5.5, 6.3, 1.6],
                [5.9, 6.7, 6.0],
                [5.6, 6.4, 10.4],
                [4.5, 5.2, 13.8],
                [2.4, 3.0, 16.2],
            ],
            cloth,
        )
        .carved(
            [2.0, -5.4, -9.6],
            [10.2, 5.4, 11.0],
            &[
                cut([1.0, 0.0, 0.42], [6.6, 0.0, 1.6]),
                cut([1.0, 0.0, 0.0], [9.6, 0.0, 0.0]),
                cut([0.0, 1.0, 0.24], [0.0, 3.6, 2.0]),
                cut([0.0, -1.0, 0.24], [0.0, -3.6, 2.0]),
            ],
            linen,
        )
        .drawn(AHEAD, (0.0, 9.4), RED_CROSS, ink)
        .turned([0.0; 3], &[[5.9, 6.7, 1.4], [5.9, 6.7, 3.0]], linen)
        .drawn(BEHIND, (0.0, 4.0), BOW, bow)
        .turned(
            [0.2, 0.0, 0.0],
            &[[5.6, 6.6, 12.0], [5.0, 5.6, 14.4], [3.6, 3.8, 16.4]],
            linen,
        );
    let head = head(PALE)
        // White cloth over the hair, which falls on the back.
        .turned(
            [-0.6, 0.0, 0.0],
            &[
                [4.4, 4.6, -1.0],
                [5.0, 5.0, 3.0],
                [5.2, 5.1, 6.6],
                [4.2, 4.0, 9.2],
                [1.6, 1.5, 10.8],
            ],
            linen,
        )
        .carved(
            [-6.6, -4.6, -8.0],
            [-3.4, 4.6, 5.0],
            &[cut([-1.0, 0.0, 0.3], [-6.4, 0.0, 0.0])],
            linen,
        )
        .patched([4.6, 0.0, 2.2], [2.4, 3.4, 3.4], plain(PALE).grimy(0.0))
        .drawn(
            AHEAD,
            (0.0, 5.0),
            ".gggg.\n......\n.k..k.\n......\n......\n..gg..",
            ink,
        )
        .drawn(AHEAD, (0.0, 9.2), RED_CROSS, ink);
    let sleeve = Sleeve {
        cloth,
        thick: 3.4,
        glove: linen,
    };
    (dress, head, sleeve)
}

const BADGE: &str = "GG\nGG";

fn conductor() -> (Model, Model, Sleeve) {
    let cloth = stiff(BURGUNDY);
    let coat = belted(coat(1.0, -5.0, cloth), 1.0, 2.6, plain(INK))
        .drawn(AHEAD, (0.0, 12.0), BUTTONED_TWICE, ink)
        .drawn(BEHIND, (0.0, 11.0), SLUNG_LEFT, ink)
        .turned(
            [0.0; 3],
            &[[7.9, 9.3, -5.2], [7.8, 9.2, -4.2]],
            plain(BRASS).grimy(0.2),
        )
        .turned(
            [-0.2, 0.0, 0.0],
            &[[5.6, 6.0, 12.8], [5.2, 5.6, 14.8], [4.4, 4.6, 16.4]],
            cloth,
        );
    let whiskers = textured(LINEN, Texture::Shaggy).grimy(0.0);
    let head = head(SKIN)
        .turned(
            [-1.0, 0.0, 0.0],
            &[[4.0, 4.5, 0.4], [4.2, 4.6, 5.6]],
            whiskers,
        )
        .patched([4.2, 0.0, 2.8], [2.6, 3.6, 3.2], plain(SKIN).grimy(0.0))
        .drawn(AHEAD, (0.0, 5.0), BROWS_AND_EYES, ink)
        .bent(
            &[[3.8, -3.6, -0.2], [4.9, 0.0, 1.2], [3.8, 3.6, -0.2]],
            1.0,
            whiskers,
        )
        .turned(
            [-0.1, 0.0, 0.0],
            &[
                [5.4, 5.3, 6.0],
                [5.6, 5.5, 8.0],
                [6.8, 6.6, 10.6],
                [6.2, 6.0, 11.6],
            ],
            cloth,
        )
        .turned(
            [-0.1, 0.0, 0.0],
            &[[5.7, 5.6, 6.0], [5.8, 5.7, 7.6]],
            plain(INK),
        )
        .cuboid([3.6, -3.8, 5.6], [8.2, 3.8, 6.4], plain(INK))
        .drawn(AHEAD, (0.0, 10.0), BADGE, ink);
    let sleeve = Sleeve {
        cloth,
        thick: 3.9,
        glove: plain(DARK),
    };
    (bag(coat, -0.4, BAG), head, sleeve)
}

const BUTTONED_TWICE: &str = "\
G...k...G
....k....
....k....
G...k...G
....k....
....k....
G...k...G";

/// What somebody wears around the trunk, on the head and on the arms.
fn clothes(skin: Skin) -> (Model, Model, Sleeve) {
    match skin {
        Skin::Lineman => lineman(),
        Skin::Officer => officer(),
        Skin::Trapper => trapper(),
        Skin::Welder => welder(),
        Skin::Student => student(),
        Skin::Hunter => hunter(),
        Skin::Miner => miner(),
        Skin::Hiker => hiker(),
        Skin::Drifter => drifter(),
        Skin::Fisher => fisher(),
        Skin::Diver => diver(),
        Skin::Nurse => nurse(),
        Skin::Conductor => conductor(),
    }
}

/// What the player sees of that on their own arms: the cloth, and the gloves.
pub fn own_sleeve(skin: Skin) -> [Material; 2] {
    let (.., sleeve) = clothes(skin);
    [sleeve.cloth, sleeve.glove]
}

fn person(skin: Skin, guise: Option<Guise>) -> Limbs {
    let (trunk, head, sleeve) = clothes(skin);
    // What is sewn on the right sleeve.
    let badge =
        |arm: Model, color: Ramp| arm.patched([0.0, 0.0, -2.6], [9.0, 9.0, 2.4], plain(color));
    let right = match skin {
        Skin::Lineman => badge(sleeve.upper(), BAND),
        Skin::Nurse => badge(sleeve.upper(), LINEN),
        Skin::Hunter | Skin::Drifter => {
            (sleeve.upper()).patched([1.0, 4.0, -2.0], [2.4, 2.6, 2.6], plain(FUR))
        }
        _ => sleeve.upper(),
    };
    let [ahead, aside, up] = PERSON.shoulder;
    let narrow = match skin {
        Skin::Student | Skin::Nurse => 1.0,
        _ => 0.0,
    };
    let trousers = if skin == Skin::Diver { DIVING } else { DARK };
    let looks = |model: Model| match guise {
        None => model,
        Some(guise) => model.recoloured(|ramp| ghostly(ramp, guise)),
    };
    let head = match guise {
        None => head,
        Some(guise) => unmasked(looks(head), guise),
    };
    Limbs {
        bones: Bones {
            shoulder: [ahead, aside - narrow, up],
            ..PERSON
        },
        trunk: looks(trunk),
        head,
        upper_arms: [sleeve.upper(), right].map(looks),
        forearms: [sleeve.lower(-1.0), sleeve.lower(1.0)].map(looks),
        legs: [(); 2].map(|_| looks(leg(stiff(trousers)))),
    }
}

/// Bare skin is dead or burnt, and everything else has the cold or the soot in it.
fn ghostly(ramp: Ramp, guise: Guise) -> Ramp {
    let is_skin = [SKIN, PALE, PINK, BALD].contains(&ramp);
    // How much of its own colour goes, what comes instead by how light it is, and how much light is left.
    let (skin, share, hue, bright) = match guise {
        Guise::Double => (DEAD, 0.42, [0.80, 0.98, 1.22], 0.97),
        Guise::Driver => (BURNT, 0.50, [1.16, 0.90, 0.78], 0.84),
    };
    if is_skin {
        return skin;
    }
    ramp.map(|color| {
        let [_, red, green, blue] = color.to_be_bytes().map(f32::from);
        let light = red * 0.30 + green * 0.55 + blue * 0.15;
        let [red, green, blue] = [(red, hue[0]), (green, hue[1]), (blue, hue[2])]
            .map(|(part, hue)| ((part * (1.0 - share) + light * hue * share) * bright) as u8);
        u32::from_be_bytes([0, red, green, blue])
    })
}

/// Nobody looks out of these: skin has grown over the face, or there is the open door of a fire.
fn unmasked(head: Model, guise: Guise) -> Model {
    match guise {
        Guise::Double => head
            .lump([2.0, 0.0, 2.6], [4.4, 4.0, 4.8], pale_skin().grimy(0.2))
            .drawn(AHEAD, (0.0, 0.0), "dddd", ink),
        Guise::Driver => head
            .lump([2.0, 0.0, 2.6], [4.4, 4.0, 4.8], plain(BURNT).grimy(0.8))
            .drawn(AHEAD, (0.0, 6.0), FIRE_FOR_A_FACE, ink),
    }
}

const FIRE_FOR_A_FACE: &str = "\
..kkkk..
.kkookk.
kkoeeokk
koeyyeok
koeyyeok
kkoeeokk
.kkookk.
..kkkk..";

/// Iron spikes where the fingers were. `way` is where they reach beyond the wrist, `spread` how far apart.
fn claws(arm: Model, wrist: f32, way: [f32; 3], spread: f32, thick: f32) -> Model {
    let spike = plain(IRON).grimy(0.9);
    let [ahead, _, down] = way;
    [-1.0, 0.0, 1.0].into_iter().fold(arm, |arm, side: f32| {
        let root = [0.0, side * thick * 1.9, wrist];
        let joint = [ahead * 0.55 + 0.7, side * spread * 0.75, wrist + down * 0.5];
        let long = 1.0 - 0.1 * side.abs();
        let tip = [ahead * long - 0.5, side * spread, wrist + down * long];
        arm.capsule(root, joint, thick, spike)
            .capsule(joint, tip, thick * 0.8, spike)
    })
}

/// What hangs down from somebody who has been out here for long.
fn icicle(model: Model, [ahead, aside, up]: [f32; 3], long: f32) -> Model {
    let ice = plain(ICICLE).grimy(0.0);
    model.capsule([ahead, aside, up], [ahead, aside, up - long], 0.45, ice)
}

const HARNESS: &str = "\
l......l
l......l
l......l
l......l
l......l
l......l
l......l
l......l
l......l
l......l
l......l
l......l";
const BURNT_THROUGH: &str = "\
...kkk....
..kkokkk..
.kkoeookk.
.koeyeeok.
kkeyyyeok.
kmmmmmmmkk
koeyyeeok.
kkoeeyok..
.kmmmmkk..
.kkoeokk..
..kkok....
...kk.....";
const BURNING_SPINE: &str = "\
l......l
l..kk..l
.l.ke..l
.l.ke.l.
.l.ey.l.
..lyel..
..lekl..
..key...
..kye...
...ey...
...ek...
...ke...
...kk...";
const STOKER: &str = "\
h.hh.hhh
.h..h..h
.pddddp.
dkkppkkd
dkkppkkd
.ddppdd.
.ppddpp.
gppppppg
gtktktkg
.kkkkkk.
.kkkkkk.";
const HANGING_JAW: &str = "\
pkkkkp
pkkkkp
skkkks
skkkks
stktks
gssssg
g.gg.g";

/// The fire is painted into the coat. The iron that stands in front
/// casts a shadow across it as the body turns.
fn fire_door(mut chest: Model, x: f32, z: f32, r: f32) -> Model {
    let edge = plain(IRON).rusty(0.23);
    let pivot = plain(BRASS).rusty(0.15);
    let at = |i: i32| {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
        [x - 0.8 * s * s, s * r, z + r * c]
    };
    for i in 0..16 {
        chest = chest.capsule(at(i), at(i + 1), r * 0.12, edge);
        if i % 4 == 2 {
            chest = chest.cylinder(at(i), 0, r * 0.079, r * 0.165, pivot);
        }
    }
    for i in [-1., 0., 1.] {
        let half = r * (0.97 - 0.14 * i * i);
        let h = z + r * (i * 0.49 + 0.07);
        chest = chest.bent(
            &[[x - 0.62, -half, h], [x + 0.43, 0., h], [x - 0.62, half, h]],
            r * 0.074,
            edge,
        );
    }
    chest
}

/// Deep-set eyes under a shelved brow. The lower jaw has frozen open,
/// with a few teeth left beside the icicles.
fn hollow(mut head: Model) -> Model {
    let shadow = plain(INK);
    let ember = textured(FIRE, Texture::Glowing);
    head = head
        .ellipsoid([4.75, 0., -2.22], [0.61, 2.4, 2.86], shadow)
        .turned(
            [5.67, 0., 2.8],
            &[[0.58, 0.84, -0.73], [0.79, 0.79, -0.22], [0.22, 0.3, 1.56]],
            dead_skin(),
        )
        .ellipsoid(
            [5.14, 0., -4.92],
            [0.74, 2.13, 0.66],
            dead_skin().frosted(0.14),
        );
    for s in [-1., 1.] {
        let at = |[x, y, z]: [f32; 3]| [x, s * y, z];
        head = head
            .ellipsoid([5.03, s * 1.74, 4.29], [0.68, 1.41, 1.28], shadow)
            .ellipsoid([5.74, s * 1.64, 4.07], [0.2, 0.24, 0.23], ember);
        for (from, to, thick, stuff) in [
            // The brow, the cheekbone, the cheek down to the jaw, a lip and a tooth.
            ([5.48, 0.42, 5.08], [4.43, 2.83, 5.48], 0.57, pale_skin()),
            ([4.1, 2.99, 3.8], [5.01, 2.18, 2.44], 0.67, dead_skin()),
            ([4.14, 3.13, 2.68], [4.94, 2.58, -0.42], 0.41, dead_skin()),
            ([4.94, 2.58, -0.42], [4.8, 2.24, -3.93], 0.41, dead_skin()),
            ([5.1, 1.59, 1.41], [5.36, 1.34, 0.14], 0.49, pale_skin()),
            ([5.11, 1.45, -4.74], [5.52, 1.21, -3.82], 0.3, plain(BONE)),
        ] {
            head = head.capsule(at(from), at(to), thick, stuff);
        }
    }
    for (y, l) in [(-1.51, 0.79), (-0.74, 0.57), (0.52, 0.49), (1.2, 1.08)] {
        head = head.capsule([5.37, y, 0.46], [5.47, y, 0.36 - l], 0.31, plain(BONE));
    }
    head
}

/// The pipe that a boss has along its back, burst over the fire in it, as in `creatures.py`. It is whole at
/// its root and from where it bends away to its open end.
fn burning_pipe(model: Model, line: &[[f32; 3]], thick: f32) -> Model {
    let fire = textured(FIRE, Texture::Glowing);
    let behind = |[x, y, z]: [f32; 3]| [x - thick * 0.85, y, z];
    let burst: Vec<_> = line[1..line.len() - 2]
        .iter()
        .copied()
        .map(behind)
        .collect();
    let end = line[line.len() - 1];
    model
        .bent(line, thick, iron(0.3).frosted(0.16))
        .bent(&burst, thick * 0.42, fire)
        .lump(
            [end[0], end[1], end[2] + thick * 0.8],
            [thick * 0.75, thick * 0.75, thick * 0.4],
            fire,
        )
}

/// A stoker who froze at his work and went on. Too tall, arms down to his shins, spikes for fingers, a jaw that
/// hangs to his chest, and the fire of the boiler where his heart was.
fn walker() -> Limbs {
    let coat = stiff(DARK).frosted(0.36);
    let pipe = iron(0.3).frosted(0.16);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [3.7, 5.0, -1.0],
                [3.4, 4.7, 4.0],
                [4.2, 5.5, 10.0],
                [4.3, 6.4, 16.0],
                [3.4, 4.8, 19.0],
                [2.0, 2.4, 20.8],
            ],
            coat,
        )
        .patched([3.4, 0.0, 12.6], [3.2, 5.6, 6.6], plain(BURNT).grimy(0.7))
        .patched([3.4, 0.0, 5.0], [3.0, 4.4, 4.0], blood())
        .drawn(AHEAD, (0.0, 19.0), HARNESS, ink)
        .drawn(BEHIND, (0.0, 19.0), BURNING_SPINE, ink)
        .drawn(AHEAD, (0.0, 18.4), BURNT_THROUGH, ink)
        .turned(
            [0.0; 3],
            &[[3.9, 5.2, 4.6], [3.9, 5.2, 6.4]],
            plain(SCALE).grimy(0.6),
        )
        .turned(
            [0.0; 3],
            &[[6.3, 6.9, -9.6], [5.5, 6.0, -4.0], [4.0, 5.1, 1.6]],
            stiff(DARK).frosted(0.12).torn(5.0),
        )
        .bent(
            &[
                [-2.4, 2.0, 14.0],
                [-5.8, 2.6, 17.4],
                [-6.2, 3.0, 26.6],
                [-8.4, 3.2, 28.8],
            ],
            1.35,
            pipe,
        )
        .bent(
            &[[-2.4, -2.0, 13.0], [-5.6, -2.5, 15.6], [-6.8, -3.4, 22.8]],
            1.35,
            pipe,
        )
        .lump([-0.2, 6.9, 17.7], [3.7, 3.6, 3.4], iron(0.45).frosted(0.46))
        .lump(
            [-0.2, -6.9, 17.7],
            [3.7, 3.6, 3.4],
            iron(0.45).frosted(0.46),
        )
        .capsule([0.6, 0.0, 19.0], [3.4, 0.0, 22.8], 1.9, blood());
    let mut trunk = fire_door(trunk, 4.86, 12.64, 4.26)
        .cuboid([3.79, -1.61, 4.26], [4.64, 1.61, 6.69], plain(BRASS))
        .cuboid([4.62, -1.16, 4.65], [4.87, 1.16, 6.31], plain(LEATHER));
    for s in [-1., 1.] {
        trunk = trunk
            .bent(
                &[
                    [1.21, s * 4.68, 19.86],
                    [3.32, s * 4.23, 16.91],
                    [3.46, s * 4.58, 10.96],
                    [2.5, s * 3.62, 6.31],
                ],
                0.69,
                plain(LEATHER),
            )
            .turned(
                [0., 6.92 * s, 17.4],
                &[
                    [3.71, 3.62, -1.27],
                    [3.87, 3.78, -0.88],
                    [3.83, 3.77, -0.37],
                ],
                plain(STEEL).rusty(0.22),
            )
            .cylinder([3.6, s * 6.92, 16.72], 0, 0.41, 0.57, plain(BRASS));
    }
    let scalp = textured(DARK, Texture::Shaggy);
    let head = Model::body()
        .turned(
            [1.4, 0.0, 3.4],
            &[
                [2.7, 2.6, -3.6],
                [3.8, 3.4, -2.2],
                [4.2, 3.9, 0.8],
                [3.7, 3.4, 3.4],
                [1.7, 1.6, 5.0],
            ],
            dead_skin().frosted(0.26),
        )
        .patched([-2.2, 0.0, 5.0], [3.8, 4.8, 5.0], scalp.frosted(0.3))
        .drawn(AHEAD, (0.0, 7.6), STOKER, ink)
        .turned(
            [2.0, 0.0, 0.0],
            &[
                [1.6, 1.6, -6.8],
                [2.7, 2.6, -5.4],
                [2.9, 2.9, -1.4],
                [2.6, 2.7, 0.6],
            ],
            dead_skin(),
        )
        .patched([2.0, 0.0, -5.6], [4.0, 4.0, 1.6], blood())
        .drawn(AHEAD, (0.0, 0.4), HANGING_JAW, ink);
    let head = icicle(hollow(head), [4.0, 1.4, -5.6], 2.6);
    let head = icicle(head, [3.8, -1.6, -5.6], 1.8);
    Limbs {
        bones: Bones {
            hip: 23.0,
            hips: 3.1,
            shoulder: [0.0, 6.4, 17.0],
            upper_arm: 14.0,
            forearm: 15.5,
            elbow: [-0.6, -0.1, 0.7],
            neck: [2.4, 21.6],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| thin_arm(14.0, stiff(DARK).frosted(0.26))),
        forearms: [(); 2].map(|_| claws(bare_arm(15.5), -15.5, [0.9, 0.0, -7.6], 2.6, 0.85)),
        legs: [(); 2].map(|_| thin_leg(23.0)),
    }
}

/// A sleeve that has torn off above the elbow, with what is left of the arm in it.
fn thin_arm(long: f32, sleeve: Material) -> Model {
    let rings = [
        (-long - 1.0, 1.5),
        (-long + 1.0, 2.2),
        (-long * 0.5, 2.3),
        (-1.0, 2.7),
        (1.6, 1.8),
    ];
    Model::body().limb(&rings, sleeve).patched(
        [0.0, 0.0, -long],
        [6.0, 6.0, 2.0],
        dead_skin().frosted(0.3),
    )
}

/// Skin to below the elbow, and then what there is without it.
fn bare_arm(long: f32) -> Model {
    let rings = [
        (-long - 0.6, 1.6),
        (-long * 0.8, 1.4),
        (-long * 0.35, 2.0),
        (-0.4, 2.1),
        (1.4, 1.4),
    ];
    Model::body().limb(&rings, dead_skin()).patched(
        [0.0, 0.0, -long * 0.58],
        [6.0, 6.0, long * 0.4],
        blood(),
    )
}

fn thin_leg(hip: f32) -> Model {
    let leg = Model::body().limb(
        &[
            (4.6 - hip, 2.9),
            (8.0 - hip, 2.8),
            (13.0 - hip, 3.0),
            (-6.0, 3.3),
            (1.0, 2.2),
        ],
        stiff(DARK),
    );
    boot(leg, 5.6 - hip, -hip, plain(DARK))
}

const UPSIDE_DOWN: &str = "\
..gggg..
.gkkkkg.
.ktktkk.
.kkkkkk.
.kktktk.
..gkkg..
.kkkkkk.
kyykkyyk
kkekkekk
.kk..kk.
hhhhhhhh
hhhhhhhh";
const SPLIT_BACK: &str = "\
.f..k..f.
..f.kf...
f...k...f
..ffkf...
.f..k.f..
....k..f.
..f.kf...
....k....
.g..k..g.
..g.kg...";

/// The upper half of a passenger. It walks on its arms, elbows above its back like a spider. Its head is on the
/// wrong way up, so the hair hangs down from under the glowing eyes and the mouth is on top.
fn crawler() -> Limbs {
    // It lies on its belly, so the snow is on its back.
    let on_its_back = [-0.5, 0.0, 0.1];
    let coat = stiff(NAVY).frosted_from(on_its_back);
    let rope = |model: Model, line: &[[f32; 3]], thick: f32| model.bent(line, thick, blood());
    let spine = textured(BONE, Texture::Wound(2.6)).grimy(0.6);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [4.2, 5.4, -4.6],
                [3.5, 4.4, 0.0],
                [3.9, 5.1, 5.0],
                [4.2, 6.1, 11.0],
                [3.7, 5.2, 14.6],
                [2.2, 2.6, 17.2],
            ],
            coat.torn(4.0),
        )
        .patched([0.0, 0.0, -2.4], [7.0, 7.0, 4.4], blood())
        .drawn(BEHIND, (0.0, 12.0), SPLIT_BACK, ink)
        .bent(
            &[
                [-1.0, 0.0, 2.0],
                [-1.2, 0.2, -7.0],
                [-2.6, 1.0, -14.0],
                [-3.8, 0.4, -19.0],
            ],
            1.5,
            spine.frosted_from([-0.3, 0.0, 0.0]),
        )
        .capsule([1.0, 0.0, 15.6], [0.0, 0.0, 20.4], 1.9, dead_skin());
    let trunk = rope(
        trunk,
        &[
            [0.4, -1.4, 0.0],
            [0.0, -3.8, -7.0],
            [-1.6, -4.0, -13.0],
            [-2.8, -5.6, -18.0],
        ],
        1.6,
    );
    let trunk = rope(
        trunk,
        &[
            [0.6, 1.4, 0.0],
            [0.2, 3.4, -8.0],
            [-2.2, 3.4, -16.0],
            [-4.0, 4.6, -23.0],
        ],
        1.35,
    );
    let trunk = rope(
        trunk,
        &[[1.2, 2.6, 0.0], [0.6, 5.0, -6.0], [-0.6, 6.8, -13.0]],
        1.6,
    );
    let hair = textured(DARK, Texture::Shaggy);
    let head = Model::body()
        .turned(
            [0.6, 0.0, 1.6],
            &[
                [2.0, 1.9, -4.8],
                [3.9, 3.6, -3.2],
                [4.5, 4.1, 0.0],
                [4.0, 3.7, 3.4],
                [2.2, 2.1, 5.2],
            ],
            dead_skin().frosted(0.3),
        )
        .patched([-2.8, 0.0, 1.6], [3.8, 4.8, 5.6], hair.frosted(0.24))
        .drawn(AHEAD, (0.0, 7.4), UPSIDE_DOWN, ink)
        .turned(
            [-0.6, 0.0, -3.0],
            &[[2.8, 3.2, -6.0], [3.5, 3.7, -2.6], [3.2, 3.4, -0.4]],
            hair.torn(3.6),
        );
    // The hands lie flat on the ground, and the forearms come down to it.
    let paw = |arm: Model| {
        claws(arm, -15.4, [7.4, 0.0, -3.2], 4.4, 0.85).lump(
            [0.8, 0.0, -15.4],
            [1.8, 2.3, 1.6],
            dead_skin(),
        )
    };
    Limbs {
        bones: Bones {
            hip: 6.0,
            hips: 0.0,
            shoulder: [0.0, 5.7, 13.5],
            upper_arm: 12.6,
            forearm: 15.4,
            elbow: [-0.2, 1.0, 0.8],
            neck: [-1.0, 21.4],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| {
            thin_arm(12.6, stiff(NAVY).frosted(0.2)).patched(
                [0.0, 0.0, -12.0],
                [6.0, 6.0, 4.4],
                dead_skin(),
            )
        }),
        forearms: [(); 2].map(|_| paw(bare_arm(15.4))),
        legs: Default::default(),
    }
}

const GRATE: &str = "\
...bbbb...
..bobkbb..
.bbokoobb.
.booooeob.
bbkoeeokob
bbooeyeobb
.bokeeoob.
.bboookob.
..bbokbb..
...bbbb...";
const EMPTIED_INTO_THE_FACE: &str = "\
........
..n..n..
.kk..kk.
.kkg.kk.
n..gg..n
.gggggg.
..gkkgn.
.nggkg..
..g..g..";
const HOSE: &str = "\
..kk..
..ek..
..ke..
..kk..";

/// A platelayer whose right arm has grown together with a nail gun that his own fire drives. Somebody has emptied
/// it into his face.
fn shooter() -> Limbs {
    let coat = stiff(CANVAS).frosted(0.3);
    let plate = iron(0.4).frosted(0.46);
    let hose = textured(IRON, Texture::Wound(1.8)).frosted(0.1);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [3.8, 5.0, -1.0],
                [3.6, 4.9, 4.0],
                [4.4, 5.8, 10.0],
                [4.4, 6.4, 16.0],
                [3.4, 4.8, 19.0],
                [2.0, 2.4, 20.8],
            ],
            coat,
        )
        .patched([3.4, 0.0, 11.4], [3.2, 5.4, 6.4], plain(BURNT).grimy(0.7))
        .drawn(AHEAD, (0.0, 16.4), GRATE, ink)
        .turned(
            [0.0; 3],
            &[[4.1, 5.4, 4.4], [4.1, 5.4, 6.2]],
            plain(SCALE).grimy(0.6),
        )
        .turned(
            [0.0; 3],
            &[[6.5, 7.2, -12.0], [5.7, 6.3, -5.0], [4.2, 5.3, 1.6]],
            stiff(CANVAS).grimy(0.6).torn(4.0),
        )
        .patched([5.4, 0.0, -3.0], [3.0, 3.4, 6.0], blood())
        // What drives the gun is on his back.
        .lump(
            [-4.6, -0.6, 13.0],
            [2.9, 4.4, 4.6],
            iron(0.45).frosted(0.46),
        )
        .drawn(BEHIND, (-0.6, 9.4), HOSE, ink)
        .bent(
            &[
                [-5.0, 2.4, 14.0],
                [-5.6, 6.0, 16.6],
                [-3.4, 9.6, 12.0],
                [-1.0, 9.0, 5.4],
            ],
            1.1,
            hose,
        )
        .lump([-0.2, 6.9, 17.4], [3.8, 3.7, 3.4], plate)
        .lump([-0.2, -6.9, 17.4], [3.8, 3.7, 3.4], plate)
        .capsule([0.6, 0.0, 19.0], [3.0, 0.0, 22.6], 2.0, dead_skin());
    let bandage = textured(BANDAGE, Texture::Wound(2.6)).grimy(0.5);
    let nail = plain(IRON).grimy(0.2);
    let head = Model::body()
        .turned(
            [1.0, 0.0, 3.4],
            &[
                [2.6, 2.6, -5.0],
                [3.9, 3.5, -3.0],
                [4.4, 4.0, 1.0],
                [3.9, 3.5, 4.2],
                [1.8, 1.7, 6.0],
            ],
            bandage,
        )
        .patched([0.4, 0.0, 9.0], [5.4, 5.4, 2.4], stiff(CANVAS).frosted(0.4))
        .patched([4.8, 0.0, 3.6], [1.8, 3.6, 4.4], dead_skin())
        .drawn(AHEAD, (0.0, 7.6), EMPTIED_INTO_THE_FACE, ink);
    // Every nail went in from the front.
    let nails = [
        (-2.6, 6.2),
        (0.4, 6.8),
        (3.0, 4.4),
        (-3.2, 1.6),
        (0.6, 3.4),
        (2.2, 0.4),
        (-0.8, -0.2),
    ];
    let head = nails.into_iter().fold(head, |head, (aside, up)| {
        let long = 6.0 + (aside * 3.0f32).sin() - aside.abs() * 0.35;
        head.cuboid(
            [3.0, aside - 0.35, up - 0.35],
            [long, aside + 0.35, up + 0.35],
            nail,
        )
        .cuboid(
            [long, aside - 0.5, up - 0.5],
            [long + 0.4, aside + 0.5, up + 0.5],
            plain([IRON[3]; 5]),
        )
    });
    Limbs {
        bones: Bones {
            hip: 23.0,
            hips: 3.1,
            shoulder: [0.0, 6.4, 17.0],
            upper_arm: 12.5,
            forearm: 12.0,
            elbow: [-0.4, -0.7, 0.7],
            neck: [2.0, 21.4],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| thin_arm(12.5, stiff(CANVAS).frosted(0.26))),
        forearms: [
            claws(bare_arm(12.0), -12.0, [0.9, 0.0, -6.0], 2.2, 0.85),
            nail_gun(),
        ],
        legs: [(); 2].map(|_| thin_leg(23.0)),
    }
}

/// The hand has gone over into the gun. It points where the forearm does.
fn nail_gun() -> Model {
    let shell = iron(0.36).frosted(0.16);
    let nail = plain([IRON[4]; 5]);
    let gun = bare_arm(9.0)
        .limb(
            &[(-19.0, 2.5), (-17.6, 3.0), (-10.6, 3.0), (-8.6, 2.3)],
            shell,
        )
        .limb(&[(-17.0, 3.2), (-15.8, 3.2)], plain([IRON[1]; 5]))
        .patched([0.0, 0.0, -8.6], [5.0, 5.0, 2.0], blood())
        .limb(
            &[(-25.0, 1.6), (-24.0, 1.7), (-19.0, 1.35)],
            plain(IRON).grimy(0.7),
        )
        .limb(
            &[(-25.2, 1.0), (-24.8, 1.0)],
            textured(FIRE, Texture::Glowing),
        )
        // The nails stand in a row under it.
        .cuboid([-6.0, -1.3, -15.6], [-2.2, 1.3, -12.0], iron(0.6));
    [-18.4, -17.4, -16.4].into_iter().fold(gun, |gun, up| {
        gun.cuboid([-5.4, -0.4, up - 0.3], [-2.0, 0.4, up + 0.3], nail)
    })
}

const FIREBOX: &str = "\
....kkkk....
..kkmnnmkk..
.kmkkkkkkmk.
.mkoeeeeokm.
kmkmmmmmmkmk
knoeeyyeeonk
kmoeyyyyeomk
kmkmmmmmmkmk
knoeeyyeeonk
.mkmmmmmmkm.
.kmkoeeokmk.
..kkmnnmkk..
....kkkk....";
const APRON_STRAPS: &str = "\
ll............ll
.ll..........ll.
.ll..........ll.
..ll........ll..
..ll........ll..
...ll......ll...
...ll......ll...
....ll....ll....
....ll....ll....
.....llllll.....
llllllnnllllllll
llllllnnllllllll
.....ll..ll.....
.....ll..ll.....";
const SEWN_SHUT: &str = "\
......kk....
......k.....
.....kk.....
......k.....
.gg...kk.gg.
.kk...k..kk.
.kk...kk.kk.
..g...k...g.
..g.gggg..g.
...gkkkkg...
..gkkkkkkg..
...gkggkg...
....g..g....";

/// Two men wide. A smith with the door of a boiler in his chest, a steam hammer for a right arm, and a sack that
/// somebody has nailed over his head.
fn brute() -> Limbs {
    let shirt = stiff(WRAP).grimy(0.6).frosted(0.2);
    let leather = plain(LEATHER).grimy(1.0);
    let pipe = iron(0.45).frosted(0.24);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [7.0, 9.0, -2.4],
                [8.6, 10.2, 3.0],
                [10.0, 11.4, 9.0],
                [9.8, 12.0, 16.0],
                [7.6, 10.0, 21.4],
                [3.6, 5.0, 25.0],
            ],
            shirt,
        )
        .patched([-7.0, 1.0, 19.0], [4.0, 8.0, 3.4], blood())
        .patched([-8.0, -5.0, 8.0], [3.0, 3.4, 3.4], blood())
        .drawn(BEHIND, (0.0, 19.0), APRON_STRAPS, ink)
        // The bib of his apron, and what hangs down from it.
        .patched([8.0, 0.0, 11.0], [6.4, 11.4, 13.0], leather)
        .patched([8.6, 0.0, 3.4], [5.0, 7.0, 6.0], blood())
        .patched([9.0, 0.0, 13.0], [4.0, 7.6, 7.6], plain(BURNT).grimy(0.7))
        .drawn(AHEAD, (0.0, 19.4), FIREBOX, ink)
        .carved(
            [1.0, -9.4, -14.0],
            [9.4, 9.4, 2.4],
            &[
                cut([1.0, 0.7, 0.0], [9.4, 4.6, 0.0]),
                cut([1.0, -0.7, 0.0], [9.4, -4.6, 0.0]),
                cut([1.0, 0.0, 0.1], [9.4, 0.0, -4.0]),
            ],
            leather.torn(5.0),
        )
        .patched([8.0, 0.6, -2.0], [5.0, 5.4, 9.0], blood())
        .bent(
            &[[-6.0, -4.6, 17.0], [-10.6, -5.4, 20.4], [-11.6, -5.8, 33.4]],
            2.1,
            pipe,
        )
        .lump([-11.6, -5.8, 33.6], [2.6, 2.6, 1.8], pipe)
        .bent(
            &[[-6.0, 3.8, 17.0], [-10.2, 4.2, 20.0], [-11.0, 4.6, 28.8]],
            2.1,
            pipe,
        )
        .lump([-11.0, 4.6, 29.0], [2.6, 2.6, 1.8], pipe)
        // Iron on one shoulder, and nothing on the other.
        .turned(
            [0.0, 11.4, 22.0],
            &[[5.4, 5.2, -5.2], [6.8, 6.6, -3.4], [6.8, 6.6, -0.6]],
            iron(0.55),
        )
        .turned(
            [0.0, 11.4, 22.0],
            &[[7.2, 7.0, -0.6], [6.4, 6.2, 3.4], [3.0, 3.0, 6.0]],
            iron(0.45).frosted(0.5),
        )
        .lump(
            [0.0, -10.6, 21.4],
            [6.0, 5.6, 5.8],
            dead_skin().frosted(0.4),
        )
        // A rope holds the sack.
        .turned(
            [3.4, 0.0, 22.6],
            &[[5.4, 5.2, 0.0], [5.9, 5.7, 1.2], [5.2, 5.0, 2.6]],
            textured(CANVAS, Texture::Folds(1.8)),
        );
    let mut trunk = fire_door(trunk, 10.63, 12.86, 5.68)
        .turned(
            [0.; 3],
            &[[8.97, 10.62, 1.25], [9.36, 10.68, 3.82]],
            leather,
        )
        .cuboid([9.22, -2.16, 1.06], [10.23, 2.16, 4.09], plain(BRASS))
        .cuboid([10.19, -1.66, 1.72], [10.53, 1.66, 3.52], plain(APRON));
    for s in [-1., 1.] {
        trunk = trunk
            .bent(
                &[
                    [2.16, 8.48 * s, 24.13],
                    [7.38, 7.23 * s, 19.83],
                    [8.46, 7.56 * s, 13.43],
                    [8., 6.44 * s, 5.28],
                    [7.67, 5.89 * s, 2.94],
                ],
                1.18,
                leather,
            )
            .cylinder([8., 7.53 * s, 13.93], 0, 0.61, 1.92, plain(BRASS))
            .cylinder([8., 6.78 * s, 7.3], 0, 0.49, 1.46, plain(BRASS));
    }
    let sack = textured(WRAP, Texture::Creased).grimy(0.6);
    let head = Model::body()
        .turned(
            [1.0, 0.0, 4.6],
            &[
                [4.0, 4.0, -6.4],
                [5.6, 5.2, -4.0],
                [6.2, 5.9, 1.0],
                [5.6, 5.2, 5.0],
                [2.9, 2.7, 7.4],
            ],
            sack.frosted(0.34),
        )
        .drawn(AHEAD, (0.0, 11.0), SEWN_SHUT, ink);
    // They hold it. Two of them are where his eyes are.
    let nails = [
        ([6.8, -2.8, 6.0], AHEAD),
        ([6.8, 2.8, 6.0], AHEAD),
        ([5.0, 0.0, 11.0], AHEAD),
        ([1.6, 5.6, 8.4], RIGHT),
        ([1.6, -5.6, 8.4], LEFT),
        ([-4.4, 2.4, 8.4], BEHIND),
        ([-4.4, -2.6, 7.4], BEHIND),
    ];
    let head = nails
        .into_iter()
        .fold(head, |head, ([ahead, aside, up], [x, y, _])| {
            let to = [ahead + x * 1.1, aside + y * 1.1, up];
            head.capsule([ahead, aside, up], to, 0.95, plain(IRON).grimy(0.1))
        });
    let stitches = [1.32, 2.94, 4.61, 6.29, 8.13, 9.52];
    let head = stitches.into_iter().fold(head, |head, z| {
        let x = 7.21 - 0.047 * (z - 5.3) * (z - 5.3);
        let (from, to) = ([x, -1., z + 0.06], [x + 0.18, 1., z - 0.42]);
        head.capsule(from, to, 0.24, plain(CANVAS))
    });
    Limbs {
        bones: Bones {
            hip: 25.0,
            hips: 5.6,
            shoulder: [0.0, 11.0, 20.6],
            upper_arm: 15.0,
            forearm: 14.4,
            elbow: [-0.6, -0.1, 0.7],
            neck: [6.0, 23.6],
        },
        trunk,
        head,
        upper_arms: [thick_arm(0.5), thick_arm(0.9)],
        forearms: [heavy_hand(), hammer()],
        legs: [(); 2].map(|_| iron_shod(25.0)),
    }
}

/// An arm as thick as a leg. This share of it, from the elbow on, has no skin.
fn thick_arm(raw: f32) -> Model {
    Model::body()
        .limb(
            &[
                (-16.4, 3.4),
                (-13.0, 4.5),
                (-7.0, 5.1),
                (-1.0, 5.4),
                (2.6, 3.4),
            ],
            dead_skin().frosted(0.36),
        )
        .patched([0.0, 0.0, -16.0], [12.0, 12.0, 16.0 * raw], blood())
}

fn heavy_hand() -> Model {
    let arm = Model::body()
        .limb(
            &[
                (-14.6, 3.2),
                (-11.0, 3.9),
                (-4.0, 4.7),
                (0.0, 4.4),
                (2.4, 2.8),
            ],
            blood(),
        )
        .patched([1.0, 2.0, -9.0], [4.0, 4.0, 2.4], dead_skin())
        .lump([0.4, 0.0, -15.4], [3.6, 3.7, 3.4], dead_skin());
    claws(arm, -17.4, [1.6, 0.0, -6.4], 3.4, 1.35)
}

/// A steam hammer, bloody where it hits.
fn hammer() -> Model {
    let block = |deep: f32, wide: f32, up: f32| [deep, wide, up];
    Model::body()
        .limb(
            &[
                (-14.6, 3.4),
                (-10.0, 4.3),
                (-3.0, 4.8),
                (0.0, 4.4),
                (2.4, 2.8),
            ],
            blood(),
        )
        .patched([-2.0, 2.0, -7.0], [3.4, 3.4, 2.4], dead_skin())
        .carved(
            [-7.8, -6.0, -27.0],
            [7.8, 6.0, -14.4],
            &[
                cut([1.0, 1.0, 0.0], block(7.8, 3.8, 0.0)),
                cut([-1.0, 1.0, 0.0], block(-7.8, 3.8, 0.0)),
                cut([1.0, -1.0, 0.0], block(7.8, -3.8, 0.0)),
                cut([-1.0, -1.0, 0.0], block(-7.8, -3.8, 0.0)),
                cut([1.0, 0.0, 1.0], block(7.8, 0.0, -16.6)),
                cut([-1.0, 0.0, 1.0], block(-7.8, 0.0, -16.6)),
                cut([1.0, 0.0, -1.0], block(7.8, 0.0, -25.4)),
                cut([-1.0, 0.0, -1.0], block(-7.8, 0.0, -25.4)),
            ],
            iron(0.42).frosted(0.3),
        )
        .patched([0.0, 0.0, -27.0], [14.0, 14.0, 4.4], blood())
        .carved(
            [-8.3, -6.5, -19.0],
            [8.3, 6.5, -17.2],
            &[
                cut([1.0, 1.0, 0.0], block(8.3, 4.1, 0.0)),
                cut([-1.0, 1.0, 0.0], block(-8.3, 4.1, 0.0)),
                cut([1.0, -1.0, 0.0], block(8.3, -4.1, 0.0)),
                cut([-1.0, -1.0, 0.0], block(-8.3, -4.1, 0.0)),
            ],
            plain(IRON).grimy(0.8),
        )
        .limb(
            &[(-14.65, 5.48), (-12.2, 5.55), (-11.82, 4.67)],
            plain(STEEL).rusty(0.23),
        )
        .limb(&[(-11.85, 4.4), (-10.87, 4.44)], plain(BRASS))
        .cylinder([6.94, 0., -21.7], 0, 2.23, 1.21, plain(INK))
        .cylinder([8.1, 0., -21.7], 0, 1.71, 0.59, plain(BRASS))
        .cuboid([8.42, -1.36, -22.01], [8.82, 1.36, -21.38], plain(INK))
}

fn iron_shod(hip: f32) -> Model {
    let sole = -hip;
    Model::body()
        .limb(
            &[
                (sole + 6.0, 3.8),
                (sole + 11.0, 4.5),
                (-7.0, 5.4),
                (0.0, 5.6),
                (3.0, 3.6),
            ],
            stiff(DARK).frosted(0.1),
        )
        .turned(
            [1.9, 0.0, sole],
            &[[6.2, 4.4, 0.0], [6.6, 4.7, 1.6], [6.6, 4.7, 3.0]],
            iron(0.4),
        )
        .turned(
            [1.9, 0.0, sole],
            &[[7.0, 5.1, 3.0], [6.0, 4.6, 5.6], [3.6, 3.4, 8.0]],
            iron(0.34).frosted(0.4),
        )
}

const PRESSED_TO_THE_GLASS: &str = "\
....hhhhh....
..hhh.hhhhh..
.hh.....h.hh.
.h.........h.
h............
h.......kkk..
.......kkkkk.
.kkk...kkfkk.
kkkkk..kkkkk.
kkfkk...kkk..
kkkkk........
.kkk..kk.....
......k......
..ggggggggg..
.ggtkttkttgg.
.gkkkkkkkkkg.
.gkkkkkkkkkg.
.ggktktktkgg.
..ggggggggg..";

/// Somebody outside a window of a train that is moving, pressed flat against the glass.
fn face() -> Limbs {
    let pale = pale_skin();
    let head = Model::body()
        .turned(
            [0.6, 0.0, 10.0],
            &[
                [1.8, 3.0, -10.4],
                [2.8, 5.0, -7.0],
                [3.4, 6.8, 0.6],
                [3.2, 6.4, 6.0],
                [1.6, 3.6, 10.0],
            ],
            pale,
        )
        .patched(
            [-2.4, 0.0, 12.0],
            [2.4, 8.0, 10.0],
            textured(DARK, Texture::Shaggy),
        )
        .drawn(AHEAD, (0.0, 19.0), PRESSED_TO_THE_GLASS, ink);
    Limbs {
        bones: Bones {
            hip: 4.0,
            hips: 0.0,
            shoulder: [-2.0, 11.8, -9.0],
            upper_arm: 7.0,
            forearm: 8.0,
            // Straight below the hands, or the palms would not lie flat.
            elbow: [-0.6, -0.8, 0.0],
            neck: [0.0, -3.0],
        },
        trunk: Model::default(),
        head,
        upper_arms: Default::default(),
        forearms: [(); 2].map(|_| pressed_hand(pale)),
        legs: Default::default(),
    }
}

fn pressed_hand(pale: Material) -> Model {
    let tip = plain(BONE).grimy(0.2);
    let hand = Model::body()
        .limb(
            &[(-8.6, 1.5), (-5.0, 1.9), (0.0, 1.8), (1.4, 1.2)],
            dead_skin(),
        )
        .patched([0.0, 0.0, -3.0], [4.0, 4.0, 4.0], blood())
        .lump([0.0, 0.0, -10.4], [1.4, 3.3, 3.2], pale);
    let fingers = [
        (-2.7, -3.8, 5.4),
        (-0.9, -1.2, 6.8),
        (0.9, 1.4, 6.4),
        (2.7, 4.0, 4.6),
    ];
    let hand = fingers.into_iter().fold(hand, |hand, (from, to, long)| {
        let knuckle = [0.0, (from + to) / 2.0, -12.2 - long * 0.5];
        hand.capsule([0.0, from, -12.0], knuckle, 0.85, pale)
            .capsule(knuckle, [0.0, to, -12.2 - long], 0.8, tip)
    });
    hand.patched([0.0, 0.0, -14.4], [3.0, 5.6, 1.3], blood())
}

const PRISONER: &str = "\
qq..qq
.k..k.
......
......
..kk..";

/// Somebody who is still alive, in a cage that is too low to stand in, wrapped in a blanket that has frozen.
fn passenger() -> Limbs {
    let bars = iron(0.5).frosted(0.2);
    let blanket = stiff(WRAP).frosted(0.34);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [5.4, 6.0, -2.4],
                [5.0, 5.8, 3.0],
                [4.4, 5.4, 9.0],
                [3.8, 4.6, 13.5],
                [2.4, 2.6, 16.6],
            ],
            blanket.torn(2.4),
        )
        .patched([0.0, 0.0, 4.6], [9.0, 9.0, 1.2], plain(WINE))
        .drawn(
            AHEAD,
            (0.0, 14.0),
            "kk\nkk\nkk\nkk\nkk\nkk\nkk\nkk\nkk\nkk",
            ink,
        );
    // The floor of the cage, its roof, and bars all around. There are fewer in front, where one looks in.
    let (half, high) = (8.0, 28.5);
    let mut trunk = trunk
        .cuboid(
            [-half - 1.0, -half - 1.0, -2.5],
            [half + 1.0, half + 1.0, -0.9],
            bars,
        )
        .cuboid(
            [half - 0.4, 2.6, 12.0],
            [half + 1.4, 6.0, 16.0],
            plain(IRON).grimy(0.4),
        );
    for (index, along) in [-1.0f32, -0.5, 0.0, 0.5, 1.0].into_iter().enumerate() {
        let is_corner = index % 4 == 0;
        let thick = if is_corner { 0.95 } else { 0.5 };
        for side in [-half, half] {
            trunk = trunk.capsule(
                [along * half, side, -1.0],
                [along * half, side, high],
                thick,
                bars,
            );
            if !is_corner && (side < 0.0 || index != 2) {
                trunk = trunk.capsule(
                    [side, along * half, -1.0],
                    [side, along * half, high],
                    thick,
                    bars,
                );
            }
        }
        let (rail, end) = (if is_corner { 1.1 } else { 0.7 }, half + 0.6);
        trunk = trunk.capsule(
            [-end, along * half, high],
            [end, along * half, high],
            rail,
            bars,
        );
        if is_corner {
            trunk = trunk.capsule(
                [along * half, -end, high],
                [along * half, end, high],
                rail,
                bars,
            );
        }
    }
    let hood = textured(WRAP, Texture::Creased).frosted(0.4);
    let head = Model::body()
        .turned(
            [0.4, 0.0, 2.6],
            &[
                [2.4, 2.4, -4.6],
                [3.9, 3.7, -2.0],
                [4.1, 3.9, 1.6],
                [2.4, 2.2, 5.0],
            ],
            plain(SKIN).grimy(0.1),
        )
        .patched(
            [4.0, 0.0, 0.0],
            [2.6, 4.4, 1.7],
            textured(GREY, Texture::Shaggy),
        )
        .turned(
            [-1.2, 0.0, 2.6],
            &[
                [3.9, 4.5, -5.0],
                [4.6, 5.0, -1.0],
                [4.4, 4.7, 3.2],
                [2.0, 2.0, 6.6],
            ],
            hood,
        )
        .patched([3.6, 0.0, 3.2], [2.4, 3.2, 2.2], plain(SKIN).grimy(0.1))
        .patched(
            [3.6, 0.0, 6.4],
            [2.4, 3.4, 1.4],
            textured(DARK, Texture::Shaggy),
        )
        .drawn(AHEAD, (0.0, 4.6), PRISONER, ink);
    let sleeve = stiff(TEAL).frosted(0.2);
    let hand = || {
        let arm = Model::body()
            .limb(&[(-7.4, 1.6), (-3.0, 2.2), (0.4, 2.2), (1.6, 1.4)], sleeve)
            .lump([0.0, 0.0, -8.4], [1.4, 1.8, 1.8], plain(SKIN));
        [-1.2f32, 0.0, 1.2].into_iter().fold(arm, |arm, side| {
            arm.capsule(
                [0.0, side, -9.4],
                [0.6, side * 1.9, -12.4],
                0.55,
                plain(SKIN),
            )
        })
    };
    let sits = || {
        Model::body()
            .capsule([0.0, 0.0, 1.0], [3.4, 0.4, 5.6], 2.5, stiff(NAVY))
            .capsule([3.4, 0.4, 5.6], [4.0, 0.0, 0.4], 2.1, stiff(NAVY))
            .lump([5.0, 0.0, 0.2], [3.0, 2.0, 1.6], plain(RAGS))
    };
    Limbs {
        bones: Bones {
            hip: 2.5,
            hips: 2.8,
            shoulder: [0.6, 4.6, 12.6],
            upper_arm: 7.0,
            forearm: 7.6,
            elbow: [-0.4, -0.9, 0.1],
            neck: [1.6, 17.0],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| {
            Model::body().limb(&[(-8.0, 1.8), (-4.0, 2.5), (0.6, 2.5), (2.0, 1.4)], sleeve)
        }),
        forearms: [hand(), hand()],
        legs: [sits(), sits()],
    }
}

const GLACIER: Ramp = [0x0f3350, 0x1f5f83, 0x3f93b4, 0x86cadd, 0xe2f8fb];
const HIDE: Ramp = [0x111723, 0x1c2738, 0x2d3d55, 0x48607c, 0x6f8aa4];

/// Plates of ice around something dark, from below, each as `[up, thick]`.
fn plated(model: Model, plates: &[[f32; 2]], high: f32) -> Model {
    plates.iter().fold(model, |model, &[up, thick]| {
        model.turned(
            [0.0, 0.0, up],
            &[
                [thick * 0.86, thick * 0.86, 0.0],
                [thick, thick, high * 0.7],
                [thick * 0.9, thick * 0.9, high],
            ],
            plain(GLACIER).frosted(0.25),
        )
    })
}

/// Whoever stood still in the snow for too long: two spades, and a wedge of ice where the face was.
fn burrower() -> Limbs {
    let hide = plain(HIDE);
    let ice = plain(GLACIER).grimy(0.1);
    let trunk = Model::body().turned(
        [0.0; 3],
        &[
            [1.2, 1.2, -18.0],
            [3.4, 3.8, -9.0],
            [4.6, 5.4, 3.0],
            [4.2, 5.2, 13.0],
            [2.4, 2.8, 18.0],
        ],
        hide,
    );
    let plates = [
        [-15.0, 3.0],
        [-9.0, 4.6],
        [-3.0, 5.6],
        [3.0, 6.2],
        [9.0, 6.0],
    ];
    let head = Model::body()
        .lump([1.0, 0.0, -1.6], [5.4, 4.6, 3.4], hide)
        .lump([3.6, 0.0, 1.8], [7.8, 5.2, 2.8], ice.frosted(0.3))
        .drawn(
            AHEAD,
            (0.0, 2.6),
            "k.kkkk.k\neekkkkee\nkkkkkkkk\n.koyyok.\n.tktktk.",
            ink,
        )
        .capsule([-1.0, -3.6, 3.4], [-9.0, -6.0, 6.0], 1.1, ice)
        .capsule([-1.0, 3.6, 3.4], [-9.0, 6.0, 6.0], 1.1, ice);
    let spade = || {
        [-1.0, 0.0, 1.0].into_iter().fold(
            Model::body().limb(&[(-12.4, 1.8), (0.0, 2.0)], hide),
            |arm, side: f32| {
                let long = 7.4 - 1.2 * side.abs();
                arm.capsule(
                    [0.6, side * 1.7, -12.0],
                    [long, side * 3.0, -13.2],
                    1.6,
                    ice,
                )
            },
        )
    };
    Limbs {
        bones: Bones {
            hip: 6.0,
            hips: 0.0,
            shoulder: [0.0, 5.4, 12.0],
            upper_arm: 9.0,
            forearm: 12.0,
            elbow: [-0.2, 1.0, 0.8],
            neck: [0.0, 18.6],
        },
        trunk: plated(trunk, &plates, 4.6),
        head,
        upper_arms: [(); 2].map(|_| Model::body().limb(&[(-9.0, 2.0), (0.0, 2.5)], hide)),
        forearms: [(); 2].map(|_| spade()),
        legs: Default::default(),
    }
}

/// As thick as a boiler and nearly all mouth. What one sees of it stands in the ice it has broken.
fn maw() -> Limbs {
    let ice = plain(GLACIER).grimy(0.1);
    let trunk = Model::body().limb(
        &[(-14.0, 11.6), (10.0, 11.0), (30.0, 10.0), (46.0, 9.4)],
        plain(HIDE),
    );
    let plates: Vec<_> = (0..7)
        .map(|index| [index as f32 * 7.0 - 5.0, 13.0 - index as f32 * 0.4])
        .collect();
    let trunk = (0..6).fold(plated(trunk, &plates, 5.4), |model, index| {
        let up = 8.0 + index as f32 * 6.4;
        [-3.4, 3.4].into_iter().fold(model, |model, side: f32| {
            model.capsule([-10.0, side, up], [-19.0, side * 2.0, up - 4.0], 1.5, ice)
        })
    });
    // Up its back between the spikes, and out beside its neck.
    let trunk = burning_pipe(
        trunk,
        &[
            [-10.0, 0.0, 3.0],
            [-14.6, 0.0, 6.0],
            [-14.0, 0.0, 22.0],
            [-13.0, 0.0, 40.0],
            [-12.0, 15.0, 50.0],
            [-11.0, 20.0, 62.0],
        ],
        3.4,
    );
    let head = Model::body()
        .lump([-1.0, 0.0, 0.0], [10.0, 11.4, 11.4], ice.frosted(0.2))
        .lump([5.4, 0.0, 0.0], [5.0, 8.6, 8.6], blood())
        .lump(
            [8.0, 0.0, 0.0],
            [3.6, 5.0, 5.0],
            textured(FIRE, Texture::Glowing),
        )
        .lump(
            [9.8, 0.0, 0.0],
            [2.6, 3.0, 3.0],
            textured(WHITE_HEAT, Texture::Glowing),
        );
    // Five jaws, open like a flower.
    let head = (0..5).fold(head, |model, jaw| {
        let turn = (jaw as f32 + 0.5) * std::f32::consts::TAU / 5.0;
        let at = |ahead: f32, out: f32| [ahead, turn.sin() * out, turn.cos() * out];
        let model = model
            .capsule(at(3.0, 10.0), at(13.0, 15.4), 4.3, ice)
            .capsule(at(13.0, 15.4), at(21.0, 19.0), 2.8, ice)
            .capsule(at(5.0, 7.8), at(14.4, 12.6), 3.0, blood())
            .capsule(at(14.4, 12.6), at(21.4, 17.0), 1.9, blood());
        (0..4).fold(model, |model, tooth| {
            let share = tooth as f32 / 3.0;
            let (ahead, out) = (8.0 + 11.0 * share, 6.8 + 7.0 * share);
            model.capsule(at(ahead, out), at(ahead + 2.0, out - 3.4), 0.7, plain(BONE))
        })
    });
    let floes = |side: f32| {
        (0..6).fold(Model::body(), |model, index| {
            let turn = (index as f32 + 0.5) * std::f32::consts::PI / 6.0;
            let out = Vec2::new(turn.cos(), turn.sin() * side);
            let high = 10.0 + (index % 3) as f32 * 4.5;
            let from = (out * 15.0).extend(-3.0);
            model.capsule(from, (out * 21.0).extend(high), 3.2, ice.frosted(0.3))
        })
    };
    Limbs {
        bones: Bones {
            hip: 1.0,
            hips: 0.0,
            shoulder: [0.0; 3],
            upper_arm: 1.0,
            forearm: 1.0,
            elbow: [0.0, 1.0, 0.0],
            neck: [0.0, 48.0],
        },
        trunk,
        head,
        upper_arms: Default::default(),
        forearms: Default::default(),
        legs: [floes(-1.0), floes(1.0)],
    }
}

const GROWN_SHUT: &str = "\
hhhhhhhh
hppppppph
pppppppp
pddppddp
pppppppp
pgppppgp
ppdkkdpp
.pppppp.";
const PLUG_BOARD: &str = "\
qqqqqqqq
qkqkqyqk
qqqqqqqq
qyqkqkqk
qqqqqqqq
qkqkqyqq
qqqqqqqq";

/// Whoever connected the calls of the city. Skin has closed over the eyes, and where the ears were are the horns of
/// two gramophones.
fn listener() -> Limbs {
    let coat = stiff(WINE).frosted(0.3);
    let brass = plain(BRASS).grimy(0.5);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [3.4, 4.4, -1.0],
                [3.2, 4.2, 4.0],
                [3.9, 4.9, 10.0],
                [4.0, 5.6, 16.0],
                [3.2, 4.3, 19.0],
                [1.9, 2.2, 20.8],
            ],
            coat,
        )
        .drawn(AHEAD, (0.0, 16.0), PLUG_BOARD, ink)
        .turned(
            [0.0; 3],
            &[[6.0, 6.5, -9.6], [5.2, 5.7, -4.0], [3.8, 4.8, 1.6]],
            stiff(WINE).frosted(0.12).torn(5.0),
        )
        .bent(
            &[[3.8, 1.8, 10.6], [6.2, 2.4, 5.0], [5.6, 3.4, -4.6]],
            0.6,
            blood(),
        )
        .bent(
            &[[3.8, -1.6, 10.6], [6.0, -2.6, 5.6], [5.2, -3.0, -7.0]],
            0.6,
            blood(),
        )
        .capsule([0.6, 0.0, 19.0], [3.4, 0.0, 22.8], 1.8, dead_skin());
    let head = Model::body()
        .turned(
            [1.4, 0.0, 3.0],
            &[
                [2.2, 2.0, -4.4],
                [3.5, 3.1, -2.4],
                [4.0, 3.6, 1.0],
                [3.4, 3.1, 3.8],
                [1.5, 1.4, 5.4],
            ],
            pale_skin().frosted(0.2),
        )
        .drawn(AHEAD, (0.0, 7.6), GROWN_SHUT, ink);
    // Ribs around a dark throat, and a rim at their ends, so that one looks into the horns.
    let head = [-1.0, 1.0].into_iter().fold(head, |head, side: f32| {
        let at = |[ahead, aside, up]: [f32; 3]| [ahead, aside * side, up];
        let head = head
            .capsule(at([0.6, 2.8, 3.4]), at([0.8, 8.0, 5.4]), 1.4, brass)
            .capsule(
                at([0.8, 8.0, 5.4]),
                at([2.2, 11.6, 8.0]),
                1.9,
                plain([INK[0]; 5]).grimy(0.0),
            );
        // Across the way that they open: ahead, outwards and up.
        let rim = |turn: f32| {
            let (up, along) = turn.sin_cos();
            at([
                4.2 + along * 5.0 - up * 1.6,
                14.0 - along * 1.6 - up * 3.2,
                10.4 - along * 1.4 + up * 4.4,
            ])
        };
        let step = std::f32::consts::TAU / 14.0;
        (0..14).fold(head, |head, index| {
            let turn = index as f32 * step;
            head.capsule(at([1.0, 8.4, 5.6]), rim(turn), 1.0, brass)
                .capsule(rim(turn), rim(turn + step), 0.7, brass)
        })
    });
    Limbs {
        bones: Bones {
            hip: 23.0,
            hips: 3.1,
            shoulder: [0.0, 5.6, 17.0],
            upper_arm: 12.5,
            forearm: 13.5,
            elbow: [-0.6, -0.1, 0.7],
            neck: [2.4, 21.6],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| thin_arm(12.5, stiff(WINE).frosted(0.26))),
        forearms: [(); 2].map(|_| claws(bare_arm(13.5), -13.5, [0.9, 0.0, -7.6], 2.6, 0.85)),
        legs: [(); 2].map(|_| thin_leg(23.0)),
    }
}

const STOREYS: &str = "\
.................
.yy.kk.yy.kk.ee..
.yy.kk.yy.kk.ee..
.................
.kk.ee.kk.yy.kk..
.kk.ee.kk.yy.kk..
.................
.yy.yy.kk.kk.yy..
.yy.yy.kk.kk.yy..
.................
.kk.yy.ee.kk.kk..
.kk.yy.ee.kk.kk..
.................
.ee.kk.yy.yy.kk..
.ee.kk.yy.yy.kk..
.................
.kk.kk.yy.kk.ee..
.kk.kk.yy.kk.ee..";
const STOREYS_ASIDE: &str = "\
..........
.yy.kk.yy.
.yy.kk.yy.
..........
.kk.yy.kk.
.kk.yy.kk.
..........
.ee.kk.kk.
.ee.kk.kk.
..........
.kk.kk.yy.
.kk.kk.yy.
..........
.yy.ee.kk.
.yy.ee.kk.";
const SEARCHLIGHT: &str = "\
...neeeen...
..eeeeeeee..
.eeyyyyyyee.
nmmmmmmmmmmn
eeyyyyyyyyee
eyyyyyyyyyye
eyyyyyyyyyye
eeyyyyyyyyee
nmmmmmmmmmmn
.eeyyyyyyee.
..eeeeeeee..
...neeeen...";

/// The last one who lives in the tower, and by now most of it: storeys with lit windows, aerials on the roof, a
/// searchlight for a head and a street lamp in the fist.
fn tenant() -> Limbs {
    let concrete = plain(GREY).frosted(0.3);
    let wire = iron(0.3);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[[8.0, 10.5, -13.0], [7.0, 9.8, -5.0], [5.6, 9.0, 2.0]],
            stiff(NAVY).frosted(0.1).torn(5.0),
        )
        .cuboid([-6.0, -10.0, 0.0], [6.0, 10.0, 28.0], concrete)
        .drawn(AHEAD, (0.0, 26.4), STOREYS, ink)
        .drawn(BEHIND, (0.0, 26.4), STOREYS, ink)
        .drawn(RIGHT, (0.0, 26.0), STOREYS_ASIDE, ink)
        .drawn(LEFT, (0.0, 26.0), STOREYS_ASIDE, ink)
        .cuboid(
            [-7.2, -12.6, 28.0],
            [7.2, 12.6, 31.0],
            iron(0.3).frosted(0.6),
        )
        .capsule([-3.0, 8.6, 31.0], [-3.6, 9.2, 43.0], 0.6, wire)
        .capsule([-3.2, 6.6, 38.0], [-3.4, 11.4, 38.0], 0.45, wire)
        .capsule([-3.4, 7.2, 41.0], [-3.6, 11.0, 41.0], 0.45, wire)
        .capsule([-4.0, -9.4, 31.0], [-4.6, -10.0, 40.0], 0.6, wire)
        .capsule([-4.2, -11.6, 37.4], [-4.4, -7.8, 37.4], 0.45, wire)
        .capsule([1.0, 0.0, 30.0], [2.5, 0.0, 37.0], 2.2, iron(0.2));
    let trunk = burning_pipe(
        trunk,
        &[
            [-4.0, 1.0, 0.0],
            [-7.6, 1.0, 2.5],
            [-7.6, 1.0, 14.0],
            [-8.0, 1.0, 27.0],
            [-7.6, 3.0, 32.0],
            [-6.0, 8.6, 36.0],
            [-6.0, 9.0, 42.0],
        ],
        2.2,
    );
    // A drum that lies on its side.
    let drum = iron(0.25).frosted(0.3);
    let head = Model::body()
        .capsule([-3.0, 0.0, 3.0], [1.0, 0.0, 3.0], 5.4, drum)
        .capsule([0.4, 0.0, 3.0], [2.4, 0.0, 3.0], 6.6, drum)
        .drawn(AHEAD, (0.0, 9.0), SEARCHLIGHT, ink);
    let post = iron(0.3).frosted(0.16);
    // The post stands across the fist, and its neck bends outwards.
    let lamp = Model::body()
        .limb(&[(-15.0, 2.2), (-8.0, 2.4), (1.0, 3.0)], stiff(NAVY))
        .lump([0.0, 0.0, -15.0], [2.6, 2.5, 2.6], dead_skin())
        .capsule([-19.0, 0.0, -15.0], [28.0, 0.0, -15.0], 1.1, post)
        .capsule([28.0, 0.0, -15.0], [31.5, 3.6, -15.0], 1.0, post)
        .capsule([31.5, 3.6, -15.0], [31.5, 9.0, -15.0], 1.0, post)
        .lump([30.6, 11.4, -15.0], [2.0, 4.0, 3.2], post)
        .lump(
            [28.8, 11.4, -15.0],
            [1.8, 3.0, 2.4],
            textured(WHITE_HEAT, Texture::Glowing),
        );
    let sleeve = || {
        let rings = [(-15.0, 2.6), (-7.0, 3.0), (-1.0, 3.7), (1.6, 2.4)];
        Model::body().limb(&rings, stiff(NAVY).frosted(0.2))
    };
    Limbs {
        bones: Bones {
            hip: 29.0,
            hips: 4.8,
            shoulder: [0.0, 12.2, 25.5],
            upper_arm: 14.5,
            forearm: 14.5,
            elbow: [-0.5, 0.0, 0.9],
            neck: [2.5, 37.0],
        },
        trunk,
        head,
        upper_arms: [sleeve(), sleeve()],
        forearms: [
            claws(bare_arm(14.5), -14.5, [0.9, 0.0, -8.0], 3.0, 1.0),
            lamp,
        ],
        legs: [(); 2].map(|_| {
            let rings = [(4.6 - 29.0, 3.2), (-14.0, 3.2), (-5.0, 4.0), (1.0, 2.8)];
            let leg = Model::body().limb(&rings, stiff(NAVY));
            boot(leg, 5.6 - 29.0, -29.0, iron(0.3))
        }),
    }
}

fn beast(who: Creature) -> Option<Limbs> {
    Some(match who {
        Creature::Walker => walker(),
        Creature::Crawler => crawler(),
        Creature::Shooter => shooter(),
        Creature::Brute => brute(),
        Creature::Face => face(),
        Creature::Passenger => passenger(),
        Creature::Listener => listener(),
        Creature::Burrower => burrower(),
        Creature::Subject => institute::subject(),
        Creature::Stalker => woods::stalker(),
        Creature::Stoker => works::stoker(),
        Creature::Drifter => works::drifter(),
        Creature::Smelter => works::smelter(),
        Creature::Sawyer => woods::sawyer(),
        Creature::Stargazer => works::stargazer(),
        Creature::Icebound => woods::icebound(),
        Creature::Drowned => woods::drowned(),
        Creature::Tenant => tenant(),
        Creature::Maw => maw(),
        Creature::Specimen => institute::specimen(),
        Creature::Copied => institute::copied(),
        Creature::Remains => return None,
    })
}

const HALF_A_HEAD: &str = "\
kk..kk
kk..kk
......
.kkkk.
.tktk.
.kkkk.";

/// The pieces that fly off, one for each frame: a hand, a shoulder in its rusted plate, and half a head.
pub fn piece(frame: u8) -> Model {
    let bone = plain(BONE).grimy(0.4);
    match frame {
        0 => {
            let spike = plain(IRON).grimy(0.6).frosted(0.25);
            let arm = Model::body()
                .capsule([-5.0, -1.4, 2.4], [-1.0, -0.4, 2.8], 0.9, bone)
                .capsule(
                    [-2.4, -0.6, 2.8],
                    [2.8, 0.8, 2.4],
                    1.9,
                    dead_skin().frosted(0.2),
                )
                .patched([-2.6, -0.6, 2.8], [2.4, 3.0, 3.0], blood());
            [-1.0, 0.0, 1.0].into_iter().fold(arm, |arm, side| {
                let knuckle = [5.4, 1.4 + side * 2.0, 3.2];
                arm.capsule([3.0, 0.8 + side, 2.4], knuckle, 0.8, spike)
                    .capsule(knuckle, [7.8, 2.0 + side * 2.8, 0.8], 0.65, spike)
            })
        }
        1 => {
            let plate = Model::body()
                .lump([-0.6, 0.0, 2.2], [3.4, 3.4, 2.2], blood())
                .turned(
                    [0.4, 0.0, 2.6],
                    &[[4.4, 4.2, -0.4], [4.0, 3.8, 1.8], [2.0, 2.0, 3.4]],
                    iron(0.45).frosted(0.44),
                );
            [-1.7, 0.2, 1.9]
                .into_iter()
                .fold(plate, |plate, side: f32| {
                    let long = 5.0 - side.abs() * 0.6;
                    plate
                        .capsule(
                            [-2.6, side, 2.4],
                            [-2.6 - long * 0.6, side * 1.2, 3.2],
                            0.7,
                            bone,
                        )
                        .capsule(
                            [-2.6 - long * 0.6, side * 1.2, 3.2],
                            [-2.6 - long, side * 1.4, 1.2],
                            0.55,
                            bone,
                        )
                })
        }
        _ => Model::body()
            .turned(
                [0.0, 0.0, 4.0],
                &[
                    [2.6, 2.4, -4.0],
                    [3.8, 3.4, -1.6],
                    [4.0, 3.6, 1.4],
                    [3.0, 2.8, 3.0],
                ],
                dead_skin(),
            )
            .drawn(AHEAD, (0.0, 5.6), HALF_A_HEAD, ink)
            .patched([-0.6, 0.0, 7.4], [4.4, 4.4, 2.2], blood())
            .capsule([1.4, 1.2, 6.4], [1.8, 1.6, 8.0], 0.6, bone)
            .capsule([-1.6, -1.4, 6.4], [-2.0, -1.8, 7.8], 0.6, bone),
    }
}
