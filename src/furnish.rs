//! Building things and putting them somewhere. What somebody is about to place is seen before it
//! stands there, and it follows the way they face, so two players need no mouse for it.

use std::collections::VecDeque;

use bevy::{platform::collections::HashSet, prelude::*, sprite::Anchor};

use crate::{
    art::Art,
    controls::Controls,
    effects::{Say, spray},
    ground::Ground,
    haunt::{Disguise, Haunt},
    interact::Target,
    iso::{Layer, Nudge, Pos},
    menu::{MenuKind, Menus},
    mouse::Mouse,
    player::Player,
    room::Item,
    run::{Belonging, Journey, Run},
    sound::{By, Cue},
    strangers::Stranger,
    train::{CAR_LENGTH, CARS, FIXTURES, KEPT_FREE, Kind, Place, TRAIN_WIDTH, car_at, car_start},
};

/// How far away something can be put down, in tiles.
const ARM: f32 = 3.4;
/// Everything has to stay within this of a tile somebody can stand on.
const WITHIN_REACH: f32 = 1.5;
const DOORSTEP: IVec2 = KEPT_FREE[0];
/// Half of the room a person takes.
const BODY: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    New(Kind),
    Unpacked(Kind),
    /// Something that stood in the train already.
    Lifted(u32),
}

/// What a player holds up to see where it could go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placing {
    pub what: What,
    pub turned: bool,
    /// Taken up in this step, so the key that did it does not also put it down.
    is_new: bool,
}

impl Placing {
    pub fn new(what: What) -> Self {
        Self {
            what,
            turned: false,
            is_new: true,
        }
    }

    pub fn kind(self, run: &Run) -> Option<Kind> {
        match self.what {
            What::New(kind) | What::Unpacked(kind) => Some(kind),
            What::Lifted(id) => run.belonging(id).map(|thing| thing.kind),
        }
    }

    /// Where it would stand now.
    pub fn place(self, kind: Kind, player: &Player, tile: Vec2, over: Option<Vec2>) -> Place {
        let make = kind.make();
        if make.on_the_wall {
            return Place::on_the_wall_near(over.unwrap_or(tile).y);
        }
        let turned = self.turned;
        let size = if turned { make.size.yx() } else { make.size }.as_vec2();
        let ahead = player.facing.normalize_or(Vec2::Y);
        let middle = over
            .unwrap_or_else(|| tile + ahead * (0.75 + (ahead.abs() * size).element_sum() / 2.0));
        Place {
            cell: (middle - size / 2.0).round().as_ivec2(),
            turned,
        }
    }
}

/// Whether the tiles or the pillar are free. `moving` is not in its own way. What somebody else
/// carries keeps its place, so that it can always go back.
pub fn fits(run: &Run, kind: Kind, place: Place, moving: Option<u32>) -> bool {
    let others = || {
        run.belongings
            .iter()
            .filter(|thing| Some(thing.id) != moving)
            .map(|thing| (thing.kind, thing.place))
            .chain(copy(run))
    };
    if kind.make().on_the_wall {
        return place.cell.y >= 0
            && place.car(kind) < run.cars_open
            && others().all(|(other, at)| !other.make().on_the_wall || at.cell != place.cell);
    }
    let taken: Vec<IVec2> = others()
        .flat_map(|(other, at)| at.cells(other))
        .chain(
            FIXTURES
                .iter()
                .flat_map(|fixture| fixture.tiles.iter().map(|&(x, y)| IVec2::new(x, y))),
        )
        .chain(KEPT_FREE)
        .chain(match run.haunt() {
            Some(Haunt::Wall { cell }) => Some(cell),
            _ => None,
        })
        .collect();
    place
        .cells(kind)
        .iter()
        .all(|cell| is_in_a_car(run, *cell) && !taken.contains(cell))
}

/// The second one of something, while there is one.
fn copy(run: &Run) -> Option<(Kind, Place)> {
    match run.haunt() {
        Some(Haunt::Copy {
            of,
            disguise: Disguise::Double(place),
        }) => run.belonging(of).map(|thing| (thing.kind, place)),
        _ => None,
    }
}

fn is_in_a_car(run: &Run, cell: IVec2) -> bool {
    let along = cell.y as f32 + 0.5;
    let car = car_at(along);
    (0..TRAIN_WIDTH as i32).contains(&cell.x)
        && cell.y >= 0
        && car < run.cars_open
        && (car_start(car)..car_start(car) + CAR_LENGTH).contains(&along)
}

/// The tiles nobody can walk on, with everything where it stands now.
pub fn blocked_tiles(run: &Run) -> HashSet<IVec2> {
    tiles_under(run, |thing| !thing.is_lifted)
}

fn tiles_under(run: &Run, counts: impl Fn(&Belonging) -> bool) -> HashSet<IVec2> {
    let things = run
        .belongings
        .iter()
        .filter(|thing| counts(thing))
        .map(|thing| (thing.kind, thing.place));
    things
        .chain(copy(run))
        .filter(|(kind, _)| kind.make().in_the_way)
        .flat_map(|(kind, place)| place.cells(kind))
        .chain(
            FIXTURES
                .iter()
                .flat_map(|fixture| fixture.tiles.iter().map(|&(x, y)| IVec2::new(x, y))),
        )
        .collect()
}

/// Why something cannot be put down here.
pub fn refusal(
    run: &Run,
    kind: Kind,
    place: Place,
    moving: Option<u32>,
    people: &[Vec2],
) -> Option<&'static str> {
    if !fits(run, kind, place, moving) {
        return Some("No room");
    }
    let has_stove = run.belongings.iter().any(|thing| {
        thing.kind == Kind::Stove && Some(thing.id) != moving && thing.car() == place.car(kind)
    });
    if kind == Kind::Stove && has_stove {
        return Some("One stove to a car");
    }
    if !kind.make().in_the_way {
        return (!leaves_a_way(run, kind, place, moving)).then_some("Out of reach");
    }
    let cells = place.cells(kind);
    let is_on_somebody = people.iter().any(|at| {
        cells.iter().any(|cell| {
            let away = (*at - (cell.as_vec2() + 0.5)).abs();
            away.max_element() < 0.5 + BODY
        })
    });
    if is_on_somebody {
        return Some("Someone is in the way");
    }
    if !leaves_a_way(run, kind, place, moving) {
        return Some("Blocks the way");
    }
    // Under way nobody can fetch more.
    let is_too_hungry = kind == Kind::Stove
        && moving.is_none()
        && run.journey == Journey::Rolling
        && run.coal <= run.least_coal();
    is_too_hungry.then_some("Too little coal for it")
}

/// The tiles somebody can walk to from the side door.
fn reachable(aboard_blocked: HashSet<IVec2>, cars_open: usize) -> HashSet<IVec2> {
    let ground = Ground {
        aboard_blocked,
        cars_open,
        ..default()
    };
    let mut seen = HashSet::from([DOORSTEP]);
    let mut queue = VecDeque::from([DOORSTEP]);
    while let Some(cell) = queue.pop_front() {
        for side in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let next = cell + side;
            if ground.is_open(next, true) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

/// The nearest tile to a place that somebody can walk to.
pub fn walkable_near(run: &Run, at: Vec2) -> IVec2 {
    let away = |cell: &IVec2| (cell.as_vec2() + 0.5).distance(at);
    reachable(blocked_tiles(run), run.cars_open)
        .into_iter()
        .min_by(|a, b| {
            let by_cell = (a.x, a.y).cmp(&(b.x, b.y));
            away(a).total_cmp(&away(b)).then(by_cell)
        })
        .unwrap_or(DOORSTEP)
}

/// Whether everything can still be reached from the side door, and the next car once it is open.
fn leaves_a_way(run: &Run, kind: Kind, place: Place, moving: Option<u32>) -> bool {
    let cars = (run.cars_open + 1).min(CARS);
    let mut blocked = tiles_under(run, |thing| Some(thing.id) != moving);
    if kind.make().in_the_way {
        blocked.extend(place.cells(kind));
    }
    let prints = match run.haunt() {
        Some(Haunt::Wall { cell }) => Some(cell.as_vec2() + 0.5),
        _ => None,
    };
    let seen = reachable(blocked, cars);
    let is_near = |at: Vec2| {
        seen.iter()
            .any(|cell| (cell.as_vec2() + 0.5).distance(at) < WITHIN_REACH)
    };
    let car_ends = (1..=cars).map(|car| Vec2::new(2.0, car_start(car) - 1.5));
    FIXTURES
        .iter()
        .filter(|fixture| fixture.car < run.cars_open)
        .map(|fixture| fixture.at.tile)
        .chain(
            run.belongings
                .iter()
                .filter(|thing| Some(thing.id) != moving)
                .map(|thing| thing.tile()),
        )
        .chain(copy(run).map(|(kind, place)| place.pos(kind).tile))
        .chain([place.pos(kind).tile])
        .chain(car_ends)
        .chain(prints)
        .all(is_near)
}

/// Taking things up, turning them and putting them down.
pub fn furnish(
    mut commands: Commands,
    art: Res<Art>,
    mouse: Res<Mouse>,
    mut menus: ResMut<Menus>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&mut Player, &Pos, &Controls, &Target)>,
    items: Query<&Item>,
    strangers: Query<&Stranger>,
) {
    let people: Vec<Vec2> = players
        .iter()
        .filter(|(player, ..)| player.aboard)
        .map(|(_, pos, ..)| pos.tile)
        .collect();
    let in_danger = strangers.iter().any(|stranger| stranger.aboard);
    for (mut player, pos, controls, target) in &mut players {
        let who = player.who;
        let is_free = player.aboard
            && player.is_up()
            && player.dazed == 0.0
            && !in_danger
            && !menus.holds(who);
        let Some(mut placing) = player.placing else {
            if menus.0[who].kind == Some(MenuKind::Build) && controls.build.just {
                menus.0[who].kind = None;
                cues.write(By(who, Cue::MenuClose));
                continue;
            }
            if !is_free || !controls.build.just {
                continue;
            }
            let item = target.entity.and_then(|entity| items.get(entity).ok());
            match item {
                Some(item) if item.fake => {
                    run.flush_out();
                    cues.write(By(who, Cue::CopyRises));
                    say.write(Say::new("It holds on to your hands."));
                }
                Some(item) => {
                    if let Some(thing) = run.belonging_mut(item.id) {
                        thing.is_lifted = true;
                        player.placing = Some(Placing {
                            turned: thing.place.turned,
                            ..Placing::new(What::Lifted(item.id))
                        });
                        cues.write(By(who, Cue::PickUp));
                    }
                }
                None => {
                    menus.0[who].open(MenuKind::Build);
                    cues.write(By(who, Cue::MenuOpen));
                }
            }
            continue;
        };
        let kind = placing.kind(&run).filter(|_| is_free);
        let puts_back = !placing.is_new && (controls.drop.just || controls.build.just);
        let Some(kind) = kind.filter(|_| !puts_back) else {
            put_back(&mut run, placing);
            player.placing = None;
            cues.write(By(who, Cue::Drop));
            continue;
        };
        if !placing.is_new && controls.turn.just && !kind.make().on_the_wall {
            placing.turned = !placing.turned;
            cues.write(By(who, Cue::MenuMove));
        }
        let puts_down = controls.grab.just && !placing.is_new;
        placing.is_new = false;
        player.placing = Some(placing);
        if !puts_down {
            continue;
        }
        let place = placing.place(kind, &player, pos.tile, mouse.over);
        if why_not(&run, placing, kind, place, pos.tile, &people).is_some() {
            cues.write(By(who, Cue::MenuRefuse));
            continue;
        }
        player.placing = None;
        let line = put_down(&mut run, placing.what, kind, place, who);
        cues.write(By(
            who,
            match placing.what {
                What::New(_) => Cue::Repair,
                _ => Cue::Drop,
            },
        ));
        if let Some(line) = line {
            say.write(Say::to(who, line));
        }
        let dust = Color::srgb_u8(156, 126, 97);
        spray(&mut commands, &art, place.pos(kind), Layer::Train, dust, 8);
        if run.is_thawing() {
            run.drive_out();
            cues.write(By(who, Cue::CopyBurns));
            say.write(Say::new("The ice runs off it. Something else does too."));
            let water = Color::srgb(0.55, 0.72, 0.85);
            spray(
                &mut commands,
                &art,
                place.pos(kind),
                Layer::Train,
                water,
                40,
            );
        }
    }
}

/// The reason a player reads under the thing they hold up.
pub fn why_not(
    run: &Run,
    placing: Placing,
    kind: Kind,
    place: Place,
    from: Vec2,
    people: &[Vec2],
) -> Option<&'static str> {
    if place.pos(kind).tile.distance(from) > ARM {
        return Some("Too far");
    }
    let moving = match placing.what {
        What::Lifted(id) => Some(id),
        _ => None,
    };
    if matches!(placing.what, What::New(_)) && !run.can_afford(kind.make().cost) {
        return Some("Not enough material");
    }
    refusal(run, kind, place, moving, people)
}

pub fn put_back(run: &mut Run, placing: Placing) {
    if let What::Lifted(id) = placing.what
        && let Some(thing) = run.belonging_mut(id)
    {
        thing.is_lifted = false;
    }
}

/// Returns what its new owner notices about it, to remember.
fn put_down(
    run: &mut Run,
    what: What,
    kind: Kind,
    place: Place,
    who: usize,
) -> Option<&'static str> {
    match what {
        What::Lifted(id) => {
            let thing = run.belonging_mut(id)?;
            thing.place = place;
            thing.is_lifted = false;
            return None;
        }
        What::Unpacked(kind) => {
            // The other one has unpacked it a moment ago.
            let index = run.unpacked.iter().position(|other| *other == kind)?;
            run.unpacked.remove(index);
        }
        What::New(kind) => {
            let cost = kind.make().cost;
            run.wood -= cost.wood;
            run.scrap -= cost.scrap;
        }
    }
    let thing = run.settle(kind, place, who);
    let mark = kind.make().marks.get(thing.mark);
    Some(match kind {
        Kind::Stove => "It draws. The car warms up.",
        Kind::Bunk => "Your own bed.",
        Kind::Workbench => "You can make flares now.",
        _ => mark.map_or("Done.", |(note, _)| note),
    })
}

/// Shows where the thing in somebody's hands would stand.
#[derive(Component)]
pub struct Ghost(usize);

pub fn show_ghosts(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mouse: Res<Mouse>,
    players: Query<(&Player, &Pos), Without<Ghost>>,
    mut ghosts: Query<(Entity, &Ghost, &mut Pos, &mut Sprite, &mut Anchor)>,
) {
    let people: Vec<Vec2> = players
        .iter()
        .filter(|(player, _)| player.aboard)
        .map(|(_, pos)| pos.tile)
        .collect();
    let wanted = |who: usize| {
        let (player, pos) = players.iter().find(|(player, _)| player.who == who)?;
        let placing = player.placing?;
        let kind = placing.kind(&run)?;
        let place = placing.place(kind, player, pos.tile, mouse.over);
        let can_stand = why_not(&run, placing, kind, place, pos.tile, &people).is_none();
        let (sprite, anchor) = dressed(&art, kind, place.turned);
        let color = if can_stand {
            Color::srgba(0.75, 1.25, 0.9, 0.7)
        } else {
            Color::srgba(1.4, 0.45, 0.4, 0.6)
        };
        Some((place.pos(kind), Sprite { color, ..sprite }, anchor))
    };
    let mut shown = [false; 2];
    for (entity, ghost, mut pos, mut sprite, mut anchor) in &mut ghosts {
        let Some((place, look, at)) = wanted(ghost.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        shown[ghost.0] = true;
        *pos = place;
        if sprite.image != look.image || sprite.color != look.color || sprite.flip_x != look.flip_x
        {
            *sprite = look;
            *anchor = at;
        }
    }
    for (who, is_shown) in shown.into_iter().enumerate() {
        if let Some(ghost) = wanted(who).filter(|_| !is_shown) {
            commands.spawn((crate::InRun, Ghost(who), Layer::Train, Nudge(1.5), ghost));
        }
    }
}

/// A turned thing is mirrored, which in this view swaps its two sides.
pub fn dressed(art: &Art, kind: Kind, turned: bool) -> (Sprite, Anchor) {
    let (mut sprite, mut anchor) = art.sprite(kind.make().look);
    if turned {
        sprite.flip_x = true;
        anchor.0.x = -anchor.0.x;
    }
    (sprite, anchor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn can_stand(run: &Run, kind: Kind, place: Place) -> bool {
        refusal(run, kind, place, None, &[]).is_none()
    }

    #[test]
    fn nothing_can_shut_the_way_through_the_train() {
        let mut run = Run::new(1, 1);
        assert!(can_stand(&run, Kind::Bunk, Place::new(0, 3)));
        assert!(
            !can_stand(&run, Kind::Bunk, Place::new(3, 6)),
            "the doorstep"
        );
        assert!(
            !can_stand(&run, Kind::Stool, Place::new(0, 0)),
            "in the stove"
        );
        assert!(
            !can_stand(&run, Kind::Stool, Place::new(1, 11)),
            "a closed car"
        );
        for x in 0..3 {
            assert!(can_stand(&run, Kind::Stool, Place::new(x, 4)));
            run.settle(Kind::Stool, Place::new(x, 4), 0);
        }
        assert!(
            !can_stand(&run, Kind::Stool, Place::new(3, 4)),
            "a wall of stools"
        );
        assert!(
            can_stand(&run, Kind::Boots, Place::new(3, 4)),
            "one can step over boots"
        );
    }

    #[test]
    fn every_car_takes_one_stove() {
        let mut run = Run::new(1, 1);
        assert!(!can_stand(&run, Kind::Stove, Place::new(0, 4)));
        run.cars_open = 2;
        assert!(can_stand(&run, Kind::Stove, Place::new(0, 12)));
    }

    #[test]
    fn a_pillar_holds_one_thing() {
        let mut run = Run::new(1, 1);
        let place = Place::on_the_wall_near(4.4);
        assert!(can_stand(&run, Kind::Lake, place));
        run.settle(Kind::Lake, place, 0);
        assert!(!can_stand(&run, Kind::Clock, place));
        assert!(can_stand(&run, Kind::Clock, Place::on_the_wall_near(6.6)));
    }

    #[test]
    fn a_turned_bunk_lies_across_the_car() {
        let place = Place {
            cell: IVec2::new(1, 3),
            turned: true,
        };
        assert_eq!(
            place.cells(Kind::Bunk),
            [IVec2::new(1, 3), IVec2::new(2, 3)]
        );
    }
}
