//! Building things and putting them somewhere. What somebody is about to place is seen before it
//! stands there, and it follows the pointer.

use std::collections::VecDeque;

use bevy::{platform::collections::HashSet, prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look, Planned, models::FLOOR},
    controls::{Button, Controls},
    effects::{Say, speck, spray},
    goal::Wish,
    ground::Ground,
    haunt::{Disguise, Haunt},
    iso::{Layer, Nudge, Pos},
    menu::Menu,
    mouse::Aim,
    own::Own,
    player::Player,
    run::{Belonging, Run},
    sound::{By, Cue, by},
    strangers::Stranger,
    train::{
        CAR_LENGTH, CARS, Compartment, Cost, FIXTURES, KEPT_FREE, Kind, Place, TRAIN_WIDTH, car_at,
        car_start, doorstep,
    },
    turns::Away,
};

/// From how far away pieces can be thrown into a blueprint, in tiles.
pub const ARM: f32 = 3.4;
/// Everything has to stay within this of a tile somebody can stand on.
const WITHIN_REACH: f32 = 1.5;
const DOORSTEP: IVec2 = doorstep(0);
/// What is only drawn so far.
pub const BLUEPRINT: Color = Color::srgb(0.25, 0.8, 2.8);
/// Where something does not fit it goes to the nearest place where it does, if one is this close to
/// the pointer. The pillars are farther apart than the tiles.
const SLIPS: f32 = 1.5;
const SLIPS_ON_THE_WALL: f32 = 2.2;
/// Tiles from the far wall within which the pointer means the boards on it.
const BY_THE_WALL: f32 = 0.35;
/// Half of the room a person takes.
const BODY: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// The outline of something that is not there yet.
    Plan(Kind),
    Unpacked(Kind),
    /// Something that stood in the train already.
    Lifted(u32),
}

/// What a player holds up to see where it could go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placing {
    pub what: What,
    pub turned: bool,
    /// Where it would stand now, and why it cannot.
    pub place: Place,
    pub refused: Option<&'static str>,
}

impl Placing {
    pub fn new(what: What) -> Self {
        Self {
            what,
            turned: false,
            place: Place::new(0, 0),
            refused: Some(NO_ROOM),
        }
    }

    /// Takes something up that stands in the train already.
    pub fn lift(run: &mut Run, id: u32) -> Option<Self> {
        let thing = run.belonging_mut(id).filter(|thing| !thing.is_lifted)?;
        thing.is_lifted = true;
        Some(Self {
            turned: thing.place.turned,
            ..Self::new(What::Lifted(id))
        })
    }

    pub fn kind(self, run: &Run) -> Option<Kind> {
        match self.what {
            What::Plan(kind) => run.drawn(kind).is_none().then_some(kind),
            What::Unpacked(kind) => run.unpacked.contains(&kind).then_some(kind),
            What::Lifted(id) => run
                .belonging(id)
                .filter(|thing| thing.is_lifted)
                .map(|thing| thing.kind),
        }
    }

    /// Finds the place under the pointer, or the nearest one beside it where it fits.
    fn look_for_a_place(
        &mut self,
        run: &Run,
        kind: Kind,
        player: &Player,
        at: Vec2,
        aim: &Aim,
        people: &[Vec2],
    ) {
        let make = kind.make();
        let options = if make.on_the_wall {
            // Whoever points at the wall points at a place behind the floor.
            let along = aim.over.map_or(at.y, |over| over.y - over.x);
            pillars_near(kind, along)
        } else {
            let size = if self.turned {
                make.size.yx()
            } else {
                make.size
            };
            let half = size.as_vec2() / 2.0;
            let ahead = player.facing.normalize_or(Vec2::Y);
            let wanted = aim
                .over
                .unwrap_or_else(|| at + ahead * (0.75 + (ahead.abs() * half).element_sum()));
            let end = car_start(CARS - 1) + CAR_LENGTH;
            let within = wanted.clamp(half, Vec2::new(TRAIN_WIDTH, end) - half);
            let floor = tiles_near((within - half).round().as_ivec2(), self.turned, |place| {
                place.pos(kind).tile.distance(within)
            });
            // Whoever points at the far wall means a board there, if there is one.
            let wall = aim
                .over
                .filter(|over| over.x < BY_THE_WALL && make.on_a_shelf);
            let mut shelves = wall.map_or(Vec::new(), |over| {
                shelves_near(run, kind, over.y - over.x.min(0.0), self.turned)
            });
            shelves.extend(floor);
            shelves
        };
        let moving = match self.what {
            What::Lifted(id) => Some(id),
            _ => None,
        };
        let why_not = |place: Place| refusal(run, kind, place, moving, people);
        let Some(&first) = options.first() else {
            return;
        };
        let refused = why_not(first);
        let free = match refused {
            None => Some(first),
            Some(_) => options[1..]
                .iter()
                .copied()
                .find(|place| why_not(*place).is_none()),
        };
        self.place = free.unwrap_or(first);
        self.refused = refused.filter(|_| free.is_none());
    }
}

/// The nearest first.
fn tiles_near(cell: IVec2, turned: bool, away: impl Fn(Place) -> f32) -> Vec<Place> {
    let mut places: Vec<Place> = (-2..=2)
        .flat_map(|x| (-2..=2).map(move |y| cell + IVec2::new(x, y)))
        .map(|cell| Place { cell, turned })
        .filter(|place| place.cell == cell || away(*place) < SLIPS)
        .collect();
    places.sort_by(|a, b| away(*a).total_cmp(&away(*b)));
    places
}

fn pillars_near(kind: Kind, along: f32) -> Vec<Place> {
    let away = |place: &Place| (place.pos(kind).tile.y - along).abs();
    let mut places: Vec<Place> = Place::on_the_walls(CARS).collect();
    places.sort_by(|a, b| away(a).total_cmp(&away(b)));
    let nearest = places.first().map_or(0.0, away);
    places.retain(|place| away(place) <= nearest.max(SLIPS_ON_THE_WALL));
    places
}

/// The boards that hang near this place along the train.
fn shelves_near(run: &Run, kind: Kind, along: f32, turned: bool) -> Vec<Place> {
    let away = |place: &Place| (place.pos(kind).tile.y - along).abs();
    let mut places: Vec<Place> = Place::on_the_shelves(CARS)
        .map(|place| Place { turned, ..place })
        .filter(|place| run.has_shelves(place.car(kind)) && away(place) < SLIPS)
        .collect();
    places.sort_by(|a, b| away(a).total_cmp(&away(b)));
    places
}

const NO_ROOM: &str = "No room here";
pub const TOO_COLD: &str = "Too cold to build";

/// Whether hands can put it up in this car. The core brings its own heat.
fn can_stand_in(run: &Run, kind: Kind, car: usize) -> bool {
    run.can_build_in(car) || kind == Kind::Core && car < run.cars_open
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
            && run.can_build_in(place.car(kind))
            && others().all(|(other, at)| !other.make().on_the_wall || at.cell != place.cell);
    }
    if place.is_on_a_shelf() {
        let car = place.car(kind);
        return kind.make().on_a_shelf
            && run.has_shelves(car)
            && run.can_build_in(car)
            && others().all(|(_, at)| at.cell != place.cell);
    }
    let taken: Vec<IVec2> = others()
        .flat_map(|(other, at)| at.cells(other))
        .chain(under_fixtures(run))
        .chain(KEPT_FREE)
        .chain((0..CARS).map(doorstep))
        .chain(match run.haunt() {
            Some(Haunt::Wall { cell }) => Some(cell),
            _ => None,
        })
        .collect();
    place
        .cells(kind)
        .iter()
        .all(|cell| is_in_a_car(run, kind, *cell) && !taken.contains(cell))
}

/// The tiles of what belongs to the train itself: fixtures, crates, and stations under the ice.
fn under_fixtures(run: &Run) -> impl Iterator<Item = IVec2> {
    let fixtures = FIXTURES.iter().flat_map(|fixture| fixture.tiles);
    fixtures
        .map(|&(x, y)| IVec2::new(x, y))
        .chain(run.crates.iter().copied())
        .chain(
            under_the_ice(run)
                .flat_map(|(kind, place)| place.cells(kind))
                .collect::<Vec<_>>(),
        )
}

/// The stations of the cars that nobody has won yet.
pub fn under_the_ice(run: &Run) -> impl Iterator<Item = (Kind, Place)> {
    Compartment::ALL[run.cars_open..].iter().flat_map(|car| {
        car.room()
            .stations
            .iter()
            .chain(car.room().furniture)
            .copied()
    })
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

fn is_in_a_car(run: &Run, kind: Kind, cell: IVec2) -> bool {
    let along = cell.y as f32 + 0.5;
    let car = car_at(along);
    (0..TRAIN_WIDTH as i32).contains(&cell.x)
        && cell.y >= 0
        && can_stand_in(run, kind, car)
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
        .chain(under_fixtures(run))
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
    if !can_stand_in(run, kind, place.car(kind)) {
        return Some(TOO_COLD);
    }
    if !fits(run, kind, place, moving) {
        return Some(NO_ROOM);
    }
    if !kind.make().in_the_way {
        return (!leaves_a_way(run, kind, place, moving, &[])).then_some("Out of reach");
    }
    let cells = place.cells(kind);
    let is_on_somebody = people.iter().any(|&at| {
        cells.iter().any(|cell| {
            let away = (at - (cell.as_vec2() + 0.5)).abs();
            away.max_element() < 0.5 + BODY
        })
    });
    if is_on_somebody {
        return Some("Someone stands there");
    }
    (!leaves_a_way(run, kind, place, moving, people)).then_some("Blocks the way")
}

/// The tiles somebody can walk to from the side door.
fn reachable(aboard_blocked: HashSet<IVec2>) -> HashSet<IVec2> {
    let ground = Ground {
        aboard_blocked,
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
    reachable(blocked_tiles(run))
        .into_iter()
        .min_by(|a, b| {
            let by_cell = (a.x, a.y).cmp(&(b.x, b.y));
            away(a).total_cmp(&away(b)).then(by_cell)
        })
        .unwrap_or(DOORSTEP)
}

/// Whether everything can still be reached from the side door, through the whole train.
fn leaves_a_way(run: &Run, kind: Kind, place: Place, moving: Option<u32>, people: &[Vec2]) -> bool {
    let mut blocked = tiles_under(run, |thing| Some(thing.id) != moving);
    if kind.make().in_the_way {
        blocked.extend(place.cells(kind));
    }
    let prints = match run.haunt() {
        Some(Haunt::Wall { cell }) => Some(cell.as_vec2() + 0.5),
        _ => None,
    };
    let seen = reachable(blocked);
    if people
        .iter()
        .any(|at| !seen.contains(&at.floor().as_ivec2()))
    {
        return false;
    }
    if !(0..CARS).all(|car| seen.contains(&doorstep(car))) {
        return false;
    }
    let is_near = |at: Vec2| {
        seen.iter()
            .any(|cell| (cell.as_vec2() + 0.5).distance(at) < WITHIN_REACH)
    };
    // The middle of a large machine is farther away than its side.
    let has_a_side = |(kind, place): (Kind, Place)| {
        let mut cells = place.cells(kind).into_iter();
        cells.any(|cell| is_near(cell.as_vec2() + 0.5))
    };
    let car_ends = (1..=CARS).map(|car| Vec2::new(2.0, car_start(car) - 1.5));
    FIXTURES
        .iter()
        .filter(|fixture| fixture.action.is_some())
        .map(|fixture| fixture.at.tile)
        .chain(car_ends)
        .chain(prints)
        .all(is_near)
        && run
            .belongings
            .iter()
            .filter(|thing| Some(thing.id) != moving)
            .map(|thing| (thing.kind, thing.place))
            .chain(copy(run))
            .chain([(kind, place)])
            // What hangs over a machine is seen from in front of it.
            .filter(|(kind, place)| !place.takes_no_floor(*kind))
            .all(has_a_side)
}

/// Turning things and putting them down. The page of things to make gives them into the hands.
pub fn furnish(
    mut commands: Commands,
    art: Res<Art>,
    aim: Res<Aim>,
    mut controls: ResMut<Controls>,
    menu: Res<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos), Without<Away>>,
    friends: Query<(&Player, &Pos), With<Away>>,
    strangers: Query<&Stranger>,
) {
    let (mut player, pos) = player.into_inner();
    let Some(mut placing) = player.placing else {
        return;
    };
    let in_danger = strangers.iter().any(|stranger| stranger.aboard);
    let is_free = player.aboard && player.dazed == 0.0 && !in_danger && !menu.is_open();
    let goes_back = controls.of(Button::Hit).just || controls.pause;
    let Some(kind) = placing.kind(&run) else {
        // A friend used the last one or placed this blueprint first. A click
        // meant for the preview must not fire the gun when the preview goes away.
        player.placing = None;
        controls.spend(Button::Fire);
        controls.spend(Button::Hit);
        controls.spend(Button::Use);
        cues.write(by(Cue::MenuRefuse));
        say.write(Say::new(match placing.what {
            What::Plan(_) | What::Unpacked(_) => "Someone else placed it.",
            What::Lifted(_) => "It is gone.",
        }));
        return;
    };
    if !is_free || goes_back {
        put_back(&mut run, placing);
        player.placing = None;
        // The button that takes it back does not strike at anything as well.
        controls.spend(Button::Hit);
        cues.write(by(Cue::Drop));
        if in_danger {
            say.write(Say::new("Not while something is in here."));
        }
        return;
    }
    if controls.of(Button::Reload).just && !kind.make().on_the_wall {
        placing.turned = !placing.turned;
        cues.write(by(Cue::MenuMove));
    }
    let mut aboard = vec![pos.tile];
    for (friend, at) in &friends {
        match friend.leap {
            Some(leap) if leap.aboard => aboard.push(leap.to),
            None if friend.aboard => aboard.push(at.tile),
            _ => {}
        }
    }
    placing.look_for_a_place(&run, kind, &player, pos.tile, &aim, &aboard);
    player.placing = Some(placing);
    if !controls.of(Button::Fire).just && !controls.of(Button::Use).just {
        return;
    }
    // Neither shoots nor uses what it stands beside.
    controls.spend(Button::Fire);
    controls.spend(Button::Use);
    if placing.refused.is_some() {
        cues.write(by(Cue::MenuRefuse));
        return;
    }
    let place = placing.place;
    player.placing = None;
    let is_plan = matches!(placing.what, What::Plan(_));
    if let Some(line) = put_down(&mut run, placing.what, place) {
        say.write(Say::new(line));
    }
    cues.write(by(if is_plan { Cue::Chalk } else { Cue::Drop }));
    let dust = if is_plan {
        Color::srgb(0.55, 0.85, 1.4)
    } else {
        Color::srgb_u8(156, 126, 97)
    };
    spray(&mut commands, &art, place.pos(kind), Layer::Train, dust, 10);
    if run.is_thawing() {
        run.drive_out();
        cues.write(by(Cue::CopyBurns));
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

pub fn put_back(run: &mut Run, placing: Placing) {
    if let What::Lifted(id) = placing.what
        && let Some(thing) = run.belonging_mut(id)
    {
        thing.is_lifted = false;
    }
}

/// Returns what its owner notices about it, to remember.
fn put_down(run: &mut Run, what: What, place: Place) -> Option<&'static str> {
    match what {
        What::Lifted(id) => {
            let thing = run.belonging_mut(id)?;
            thing.place = place;
            thing.is_lifted = false;
            None
        }
        What::Unpacked(kind) => {
            let index = run.unpacked.iter().position(|other| *other == kind)?;
            run.unpacked.remove(index);
            let thing = run.settle(kind, place, Cost::default());
            kind.make().marks.get(thing.mark).map(|(note, _)| *note)
        }
        What::Plan(kind) => {
            run.settle(kind, place, Cost::default());
            run.goal = Some(Wish::Build(kind));
            None
        }
    }
}

/// Shows where the thing in somebody's hands would stand.
#[derive(Component)]
pub struct Ghost;

pub fn show_ghost(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    own: Res<Own>,
    mut ghosts: Query<(Entity, &mut Pos, &mut Sprite, &mut Anchor), With<Ghost>>,
) {
    let wanted = own.player.placing.and_then(|placing| {
        let kind = placing.kind(&run)?;
        let (place, can_stand) = (placing.place, placing.refused.is_none());
        let look = match placing.what {
            What::Plan(_) => Look::Plan(Planned::Thing(kind)),
            _ => kind.make().look,
        };
        let (sprite, anchor) = dressed(&art, look, place.turned);
        let color = match (can_stand, placing.what) {
            (false, What::Plan(_)) => Color::srgb(4.0, 0.8, 0.6),
            (false, _) => Color::srgba(1.4, 0.45, 0.4, 0.6),
            (true, What::Plan(_)) => BLUEPRINT,
            (true, _) => Color::srgba(0.75, 1.25, 0.9, 0.7),
        };
        Some((place.pos(kind), Sprite { color, ..sprite }, anchor))
    });
    match (ghosts.single_mut(), wanted) {
        (Ok((entity, ..)), None) => commands.entity(entity).despawn(),
        (Ok((_, mut pos, mut sprite, mut anchor)), Some((place, look, at))) => {
            *pos = place;
            *sprite = look;
            *anchor = at;
        }
        (Err(_), Some(ghost)) => {
            commands.spawn((crate::InRun, Ghost, Layer::Train, Nudge(1.5), ghost));
        }
        (Err(_), None) => {}
    }
}

/// A dot on the ground in front of a watchdog that is being placed.
#[derive(Component)]
pub struct Sight;

/// Tiles from the watchdog to each row of dots, and dots in a row.
const SIGHT_ROWS: [f32; 3] = [1.6, 2.6, 3.6];
const SIGHT_DOTS: usize = 9;

/// Shows which half a watchdog would look at.
pub fn show_sight(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    own: Res<Own>,
    dots: Query<Entity, With<Sight>>,
    mut shown: Local<Option<Place>>,
) {
    let wanted = own
        .player
        .placing
        .filter(|placing| placing.kind(&run) == Some(Kind::Watchdog))
        .map(|placing| placing.place);
    if *shown == wanted {
        return;
    }
    *shown = wanted;
    for dot in &dots {
        commands.entity(dot).despawn();
    }
    let Some(place) = wanted else { return };
    let dog = place.pos(Kind::Watchdog);
    for row in SIGHT_ROWS {
        for index in 0..SIGHT_DOTS {
            let turn = (index as f32 + 0.5) / SIGHT_DOTS as f32 - 0.5;
            let way = Vec2::from_angle(turn * std::f32::consts::PI).rotate(place.faces());
            commands.spawn((
                Sight,
                speck(&art, Color::srgb(0.8, 1.4, 2.2), 2.0),
                Pos::at(dog.tile + way * row, FLOOR + 1.0),
                Layer::Train,
                Nudge(1.0),
            ));
        }
    }
}

/// A turned thing is mirrored, which in this view swaps its two sides.
pub fn dressed(art: &Art, look: Look, turned: bool) -> (Sprite, Anchor) {
    let (mut sprite, mut anchor) = art.sprite(look);
    if turned {
        sprite.flip_x = true;
        anchor.0.x = -anchor.0.x;
    }
    (sprite, anchor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legacy::Legacy;

    fn can_stand(run: &Run, kind: Kind, place: Place) -> bool {
        refusal(run, kind, place, None, &[]).is_none()
    }

    #[test]
    fn nothing_can_shut_the_way_through_the_train() {
        let mut run = Run::new(1, Legacy::default());
        let cost = Cost::default();
        assert!(can_stand(&run, Kind::Workbench, Place::new(0, 3)));
        assert!(
            !can_stand(&run, Kind::Workbench, Place::new(3, 6)),
            "the doorstep"
        );
        assert!(
            !can_stand(&run, Kind::Chair, Place::new(0, 0)),
            "in the stove"
        );
        assert!(
            !can_stand(&run, Kind::Chair, Place::new(1, 11)),
            "a frozen car"
        );
        for x in 0..3 {
            assert!(can_stand(&run, Kind::Stool, Place::new(x, 4)));
            run.settle(Kind::Stool, Place::new(x, 4), cost);
        }
        assert!(!can_stand(&run, Kind::Stool, Place::new(3, 4)), "a wall");
        assert!(
            can_stand(&run, Kind::Boots, Place::new(3, 4)),
            "one can step over boots"
        );
    }

    #[test]
    fn a_pillar_holds_one_thing() {
        let mut run = Run::new(1, Legacy::default());
        let place = Place::on_the_wall_near(4.4);
        assert!(can_stand(&run, Kind::Lake, place));
        run.settle(Kind::Lake, place, Cost::default());
        assert!(!can_stand(&run, Kind::Clock, place));
        assert!(can_stand(&run, Kind::Clock, Place::on_the_wall_near(6.6)));
    }

    /// Three machines and a cactus stand in the car, and somebody holds up what they have found.
    #[test]
    fn there_is_a_place_beside_the_pointer_in_a_car_that_is_half_full() {
        let mut run = Run::new(1, Legacy::default());
        for (kind, x, y) in [
            (Kind::Workbench, 0, 3),
            (Kind::Stool, 3, 3),
            (Kind::Table, 0, 6),
            (Kind::Cactus, 3, 5),
        ] {
            run.settle(kind, Place::new(x, y), Cost::default());
        }
        let player = Player::default();
        for kind in [Kind::Chair, Kind::Lantern, Kind::Lake] {
            let mut refused = Vec::new();
            for at in [
                Vec2::new(2.4, 7.4),
                Vec2::new(1.9, 4.5),
                Vec2::new(1.9, 2.0),
            ] {
                for (x, y) in (0..16).flat_map(|x| (0..36).map(move |y| (x, y))) {
                    let over = Vec2::new(x as f32, y as f32) / 4.0 + 0.12;
                    let aim = Aim {
                        over: Some(over),
                        ..default()
                    };
                    let mut placing = Placing::new(What::Unpacked(kind));
                    placing.look_for_a_place(&run, kind, &player, at, &aim, &[at]);
                    refused.extend(placing.refused.map(|why| (over, why)));
                }
            }
            let share = refused.len() as f32 / (3 * 16 * 36) as f32;
            assert!(share < 0.1, "{kind:?} {share} {:?}", refused.first());
        }
    }

    #[test]
    fn a_picture_hangs_over_a_machine() {
        let mut run = Run::new(1, Legacy::default());
        let cost = Cost::default();
        run.settle(Kind::Lake, Place::on_the_wall_near(4.4), cost);
        for y in [3, 5] {
            assert!(can_stand(&run, Kind::Workbench, Place::new(0, y)), "{y}");
            run.settle(Kind::Workbench, Place::new(0, y), cost);
        }
        assert!(can_stand(&run, Kind::Clock, Place::on_the_wall_near(6.6)));
    }
}
