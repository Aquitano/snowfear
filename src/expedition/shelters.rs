//! A flare that lands against the iron striker will start the burner. Spend
//! a scarce defence for a lasting stretch of warmth on the walk back.
use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look},
    cold::{Stage, Warms},
    controls::Button,
    effects::{Cloud, Particle, Say, flash, spray},
    flare::BurningFlare,
    ground::Ground,
    interact::Prompt,
    iso::{Layer, Nudge, Pos, by_place},
    lamps::Soft,
    loot::lay_down,
    own::Own,
    run::{Loot, Run},
    sound::{Cue, CueAt},
    stops::{AtStop, districts::Shelter},
    view::Glow,
};

#[derive(Component)]
pub struct Burner {
    pub kind: Shelter,
    pub lit: bool,
}

impl Shelter {
    fn detail(self) -> (&'static str, &'static str) {
        use Shelter::*;
        match self {
            Forge => (
                "Light the forge",
                "Three shoes. The fourth is on the anvil.",
            ),
            Lathe => ("Heat the lathe", "A tiny brass wheel, still in the chuck."),
            ColdRoom => ("Defrost the larder", "Every sack has a family name."),
            Shunter => ("Fire the shunter", "The driver's gloves are on the brake."),
            Kiln => (
                "Fire the charcoal kiln",
                "The last logs came from a fruit tree.",
            ),
            Apiary => ("Warm the hives", "A low hum. The bees made it."),
            TeaHouse => ("Warm the tea room", "Two cups. One still has a sugar cube."),
            Kitchen => ("Light the field stove", "The soup smells of dill."),
            Kiosk => (
                "Thaw the newsstand",
                "Last edition. The bridge was still open.",
            ),
            Baths => ("Heat the spring", "Under the steam, a pair of white tiles."),
            Incubator => ("Thaw the cuttings", "A third leaf opens under the lamp."),
        }
    }
}

const WARM: Vec3 = Vec3::new(1., 0.53, 0.18);

pub fn frozen(kind: Shelter) -> impl Bundle {
    (
        Burner { kind, lit: false },
        Soft,
        Glow::new(Vec3::new(0.73, 0.8, 1.), 88., 0.48).halo(30., 0.2, 20.),
    )
}

/// Nearest cell of the blocked three by three foundation. Allow a flare
/// to bounce off any face, including a corner, without lighting through a wall.
fn close(ground: &Ground, from: Vec2, center: Vec2, reach: f32) -> bool {
    let edge = center + (from - center).clamp(Vec2::splat(-1.), Vec2::ONE);
    from.distance_squared(edge) < reach * reach && !ground.is_covered(from, edge)
}

pub fn prompt(
    run: &Run,
    own: &Own,
    ground: &Ground,
    sites: &Query<(&Burner, &Pos)>,
) -> Option<Prompt> {
    if own.player.aboard
        || own.player.tram.is_some()
        || own.player.dazed > 0.
        || super::district(run).is_none()
    {
        return None;
    }
    let person = run.person(own.player.who)?;
    if person.fallen.is_some() {
        return None;
    }
    let Some((burner, _)) = sites
        .iter()
        .find(|(b, at)| !b.lit && close(ground, own.tile, at.tile, 5.2))
    else {
        return warming_up(person.flares, run.warmth_share(), own.exposure.per_second);
    };
    Some(if person.flares == 0 {
        Prompt::refused(Button::Flare, "A flare would light it")
    } else {
        Prompt::press(
            Button::Flare,
            format!("{} with a flare", burner.kind.detail().0),
        )
    })
}

/// Ordinary flares also stop the cold. Only suggest one while losing
/// heat, and leave the prompt clear once the player is in its light.
fn warming_up(flares: u32, warmth: f32, change: f32) -> Option<Prompt> {
    let cold = matches!(Stage::of(warmth), Stage::Freezing | Stage::Numb);
    (flares > 0 && cold && change < 0.)
        .then(|| Prompt::press(Button::Flare, "Aim close. Stay by the flare to warm up."))
}

#[test]
fn the_flare_hint_leaves_when_the_player_is_warming_up() {
    assert!(warming_up(1, 34., -1.).is_some());
    assert!(warming_up(1, 14., -1.).is_some());
    assert!(warming_up(0, 12., -1.).is_none());
    assert!(warming_up(1, 60., -1.).is_none());
    assert!(warming_up(1, 10., 3.).is_none());
    assert!(warming_up(1, 30., 0.).is_none());
}

/// A building and its moving part cut away together. Place the part at
/// its real hinge, then sort it just in front of the building in the
/// overhead view irrespective of which wall it is mounted on.
#[derive(Component)]
pub(crate) struct Working {
    site: Entity,
    age: f32,
    pose: u8,
}

fn start(commands: &mut Commands, art: &Art, site: Entity, kind: Shelter, at: Pos) {
    let [x, y, z] = kind.hinge();
    let offset = Vec2::new(x, y) / 16.;
    commands.spawn((
        AtStop,
        Working {
            site,
            age: 0.,
            pose: 0,
        },
        Pos::at(at.tile + offset, z),
        Layer::NearSide,
        Nudge(0.16 - offset.element_sum()),
        art.sprite(Look::Working(kind, 0)),
        Soft,
        Glow::new(kind.glow(), 100., 1.43).halo(25., 0.38, 1.),
    ));
}

impl Working {
    fn frame(&self, kind: Shelter) -> u8 {
        use Shelter::*;
        let fps = match kind {
            Forge => 6.,
            Lathe => 9.,
            ColdRoom => 11.,
            Shunter => return ((self.age * 9.).floor() as u8).min(7),
            Kiln => 8.,
            Apiary => 7.,
            TeaHouse => 4.,
            Kitchen => 3.,
            Kiosk => return ((self.age * 6.) as u32 % 21).min(7) as u8,
            Baths => 10.,
            Incubator => 4.,
        };
        ((self.age * fps) as u32 % 8) as u8
    }
}

/// The burner owns the state. If two flares land together, use the same
/// one on every machine to place the single ember.
pub fn thaw(
    mut commands: Commands,
    run: Res<Run>,
    art: Res<Art>,
    ground: Res<Ground>,
    flares: Query<&Pos, (With<BurningFlare>, With<AtStop>)>,
    mut sites: Query<(Entity, &mut Burner, &Pos)>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
) {
    if super::district(&run).is_none() || flares.is_empty() {
        return;
    }
    let mut found = Vec::new();
    for (entity, burner, at) in &sites {
        if !burner.lit
            && let Some(flare) = flares
                .iter()
                .filter(|f| close(&ground, f.tile, at.tile, 1.65))
                .min_by(|a, b| by_place(a, b))
        {
            found.push((entity, *at, flare.tile));
        }
    }
    found.sort_by(|a, b| by_place(&a.1, &b.1));
    for (entity, at, tile) in found {
        let (_, mut burner, _) = sites.get_mut(entity).unwrap();
        burner.lit = true;
        start(&mut commands, &art, entity, burner.kind, at);
        commands.entity(entity).insert((
            Warms {
                reach: 3.9,
                per_second: 2.6,
            },
            Glow::new(WARM.lerp(burner.kind.glow(), 0.55), 148., 1.48)
                .flickers(0.1)
                .halo(42., 0.42, 18.),
        ));
        lay_down(&mut commands, &art, Loot::Ember, tile);
        cues.write(Cue::LampsCatch.at(tile));
        say.write(Say::new(burner.kind.detail().1));
        flash(&mut commands, at, WARM, 117., 1.1, 0.46);
        spray(
            &mut commands,
            &art,
            Pos::at(tile, 18.),
            Layer::NearSide,
            Color::srgb(0.69, 0.87, 1.),
            12,
        );
    }
}

pub fn show(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    mut next: Local<f32>,
    mut sites: Query<(&Burner, &Pos, &mut Sprite, &mut Anchor), Without<Working>>,
    mut parts: Query<(&mut Working, &mut Sprite, &mut Anchor, &mut Glow)>,
) {
    *next -= time.delta_secs();
    let smoke = *next <= 0.;
    if smoke {
        *next = 0.29;
    }
    for (mut part, mut sprite, mut anchor, mut glow) in &mut parts {
        let Ok((burner, centre, site, _)) = sites.get(part.site) else {
            continue;
        };
        let kind = burner.kind;
        part.age += time.delta_secs();
        let frame = part.frame(kind);
        if frame != part.pose || sprite.color != site.color {
            art.repaint(
                Look::Working(kind, frame),
                site.color,
                &mut sprite,
                &mut anchor,
            );
            if kind == Shelter::Forge && frame == 0 && part.pose != 0 {
                let iron = Pos::at(centre.tile + Vec2::new(13., -11.) / 16., 17.);
                spray(
                    &mut commands,
                    &art,
                    iron,
                    Layer::NearSide,
                    Color::srgb(1., 0.59, 0.12),
                    4,
                );
                flash(&mut commands, iron, WARM, 57., 1.1, 0.15);
            }
            part.pose = frame;
        }
        let lit = part.age.min(0.65) / 0.65;
        glow.power = (1.34 + 0.12 * (part.age * 4.5).sin()) * lit;
        if kind == Shelter::Shunter && frame == 7 {
            glow.color = Vec3::new(0.22, 1., 0.54);
        }
    }
    for (burner, at, mut sprite, mut anchor) in &mut sites {
        if !burner.lit {
            continue;
        }
        let hot = Look::Shelter(burner.kind, true);
        if sprite.image != art.image(hot) {
            let colour = sprite.color;
            art.repaint(hot, colour, &mut sprite, &mut anchor);
        }
        if !smoke {
            continue;
        }
        let [x, y, z] = burner.kind.stack();
        let phase = time.elapsed_secs() * 3.2 + at.tile.x;
        let (mut puff, origin) =
            art.sprite(Look::Puff(((time.elapsed_secs() * 3.5) as usize % 3) as u8));
        puff.color = Color::srgb(0.8, 0.86, 0.92);
        commands.spawn((
            crate::InRun,
            AtStop,
            puff,
            origin,
            Pos::at(at.tile + Vec2::new(x, y) / 16., z),
            Layer::NearSide,
            Nudge(6.),
            Particle {
                drift: Vec2::new(-0.3 + phase.sin() * 0.13, 0.42),
                rise: 17.,
                gravity: 2.,
                left: 1.75,
            },
            Cloud {
                seconds: 1.75,
                from: Vec2::new(5., 3.),
                to: Vec2::new(21., 15.),
                alpha: 0.32,
            },
        ));
    }
}
