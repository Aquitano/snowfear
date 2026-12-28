//! The page of routes. The model on the table shows the ways themselves (`route_table`). Here is what
//! stands over it: the sign at the marked place, the key that leads to each of the others, and one strip
//! of text that always says the same things at the same spot.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    ACCENT, DIM, Font, INK, PLAN, REFUSED, TEXT, Tight, apart, cap, choice, column,
    enamel::Plate,
    full_screen, ink, lettering,
    pages::{NO_PIP, Pick, Sheet},
    placed, put, row, show as display,
};
use crate::{
    art::{Art, icons::Icon},
    country::degrees,
    journey::hours_to,
    menu::{Menu, ROWS},
    route_table::{self, BACK, FRONT, GAP, Look, RIGHT, ShownTable, Tint, Way, tint_of},
    run::{Fork, Loot, Run},
    stops::{Land, Stop},
    view::zoom,
};

/// How rich a stop can be in something.
const MOST_RICHES: u8 = 4;
const COLORS: [Color; 3] = [
    Color::srgb(0.66, 0.72, 0.76),
    Color::srgb(0.82, 0.63, 0.41),
    Color::srgb(0.88, 0.48, 0.24),
];
/// So much room is left around everything that stands over the table, in pixels of the canvas.
const EDGE: f32 = 6.0;
/// What the mouse meets around a place, from its spot on the line to the left, up, right and down.
const REACH: [f32; 4] = [26.0, 44.0, 30.0, 12.0];

#[derive(Component)]
pub struct Page;

/// What stands over the table, and has to go along with it.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Over {
    /// At the marked place, with the key that goes there.
    Sign,
    /// Asks once more before there is no way back.
    Question,
    Key(Way),
    /// The place of a way, for the mouse.
    Spot(usize),
    /// Only from afar, where one no longer sees what is what.
    Name(Option<Land>),
    Train,
    /// Above the strip, the keys that do something else.
    Hints,
}

#[derive(Component, Clone, Copy)]
pub enum Words {
    Name,
    Leads,
    Prize,
    About,
    Cold,
    Coal,
    Stock,
    /// On the sign.
    Goes,
    /// Beside the key to a place that is out of sight.
    Beyond(Way),
    Zoom,
}

#[derive(Component)]
pub struct Strip;

#[derive(Component)]
pub struct Pip {
    column: usize,
    nth: u8,
}

fn spawn(commands: &mut Commands, font: &Font, art: &Art, one: f32) {
    // The page fills the picture, so there is no place beside it that would close it.
    let page = (
        Page,
        Sheet,
        full_screen(),
        GlobalZIndex(1),
        Visibility::Hidden,
    );
    commands.spawn(page).with_children(|page| {
        for index in 0..ROWS {
            page.spawn((Over::Spot(index), Pick(index), placed(Node::default())));
        }
        for land in Land::ALL.into_iter().map(Some).chain([None]) {
            let name = land.map_or("Last stop", Land::name);
            let color = if land.is_some() { TEXT } else { PLAN };
            page.spawn((Over::Name(land), placed(Node::default())))
                .with_child((lettering(font, name, 1.0, color), one_line()));
        }
        page.spawn((Over::Train, placed(Node::default())))
            .with_child((lettering(font, "You", 1.0, ACCENT), one_line()));
        for (way, name) in Way::ALL.into_iter().zip(["W", "A", "S", "D"]) {
            page.spawn((Over::Key(way), placed(row(3.0))))
                .with_children(|key| {
                    cap(key, font, name);
                    key.spawn((
                        Words::Beyond(way),
                        lettering(font, "", 1.0, TEXT),
                        one_line(),
                    ));
                });
        }
        let sign = Node {
            padding: UiRect::axes(px(3), px(1)),
            ..row(4.0)
        };
        let goes = super::pointer::Presses(Some(KeyCode::KeyE));
        page.spawn((Over::Sign, goes, Plate::Name.node(), placed(sign)))
            .with_children(|sign| {
                let key = Node {
                    padding: UiRect::horizontal(px(4)),
                    margin: UiRect::vertical(px(1)),
                    ..default()
                };
                sign.spawn((BackgroundColor(ACCENT), key))
                    .with_child(ink(font, "E", INK));
                sign.spawn((Words::Goes, ink(font, "", INK), one_line()));
            });
        spawn_question(page, font);
        spawn_strip(page, font, art, one);
    });
}

fn one_line() -> TextLayout {
    TextLayout::no_wrap()
}

fn spawn_question(page: &mut ChildSpawnerCommands, font: &Font) {
    let sheet = Node {
        padding: UiRect::axes(px(12), px(7)),
        align_items: AlignItems::Center,
        ..column(4.0)
    };
    page.spawn((Over::Question, Plate::Alarm.node(), placed(sheet)))
        .with_children(|question| {
            question.spawn((
                lettering(font, "There is no way back from here.", 1.0, TEXT),
                one_line(),
            ));
            question.spawn((lettering(font, "Sure?", 2.0, TEXT), one_line()));
            question.spawn(row(14.0)).with_children(|answers| {
                for (key, answer) in [("E", "Go there"), ("ESC", "Stay here")] {
                    choice(answers, font, key, answer, TEXT);
                }
            });
        });
}

/// `one` is a pixel of the canvas in those of the interface. The letters are as large as the pixels of the
/// picture in every window, so the spaces between them are as well.
fn spawn_strip(page: &mut ChildSpawnerCommands, font: &Font, art: &Art, one: f32) {
    let px = |cells: f32| px(cells * one);
    let apart = |cells: f32| apart(cells * one);
    let strip = placed(Node {
        left: px(0.0),
        right: px(0.0),
        bottom: px(0.0),
        padding: UiRect::new(px(21.0), px(21.0), px(5.0), px(6.0)),
        border: UiRect::top(px(1.0)),
        ..column(0.0)
    });
    let line = |words: Words, color: Color| (words, Tight, lettering(font, "", 1.0, color));
    page.spawn((
        Strip,
        BackgroundColor(Color::srgba(0.016, 0.026, 0.043, 0.95)),
        BorderColor::all(Color::srgb(0.23, 0.17, 0.10)),
        strip,
    ))
    .with_children(|strip| {
        let hints = placed(Node {
            right: px(18.0),
            top: Val::Px(-17.0),
            ..apart(15.0)
        });
        strip.spawn((Over::Hints, hints)).with_children(|hints| {
            hints
                .spawn((super::pointer::Presses(Some(KeyCode::Space)), row(3.0)))
                .with_children(|hint| {
                    cap(hint, font, "SPACE");
                    hint.spawn((Words::Zoom, lettering(font, "", 1.0, DIM), one_line()));
                });
            choice(hints, font, "ESC", "Back", DIM);
        });
        strip
            .spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                ..apart(15.0)
            })
            .with_children(|head| {
                head.spawn(line(Words::Name, ACCENT));
                head.spawn(line(Words::Leads, DIM));
                head.spawn(line(Words::Prize, TEXT));
            });
        strip
            .spawn(Node {
                // In a narrow window the numbers go below the words, all of them together.
                flex_wrap: FlexWrap::Wrap,
                ..apart(21.0)
            })
            .with_children(|body| {
                body.spawn((
                    line(Words::About, TEXT),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(250.0),
                        min_height: px(48.0),
                        ..default()
                    },
                ));
                body.spawn(apart(21.0)).with_children(|numbers| {
                    numbers
                        .spawn(column(0.0))
                        .with_children(|finds| spawn_finds(finds, font, art, one));
                    numbers
                        .spawn(Node {
                            min_width: px(111.0),
                            ..column(0.0)
                        })
                        .with_children(|ride| {
                            ride.spawn((Tight, lettering(font, "The ride", 1.0, DIM)));
                            ride.spawn(apart(8.0)).with_children(|takes| {
                                takes.spawn((line(Words::Cold, PLAN), one_line()));
                                takes.spawn((line(Words::Coal, TEXT), one_line()));
                            });
                            ride.spawn((line(Words::Stock, DIM), one_line()));
                        });
                });
            });
    });
}

fn spawn_finds(finds: &mut ChildSpawnerCommands, font: &Font, art: &Art, one: f32) {
    let px = |cells: f32| px(cells * one);
    finds.spawn((Tight, lettering(font, "You find", 1.0, DIM)));
    finds.spawn(apart(10.0 * one)).with_children(|finds| {
        let icons = [Icon::Coal, Icon::Wood, Icon::Scrap];
        for (column, icon) in icons.into_iter().enumerate() {
            finds.spawn(row(one)).with_children(|cell| {
                cell.spawn((
                    ImageNode::new(art.icon(icon)),
                    Node {
                        height: px(24.0),
                        ..default()
                    },
                ));
                for nth in 0..MOST_RICHES {
                    let node = Node {
                        width: px(3.0),
                        height: px(9.0),
                        margin: UiRect::left(px(1.5)),
                        ..default()
                    };
                    cell.spawn((Pip { column, nth }, BackgroundColor(NO_PIP), node));
                }
            });
        }
    });
}

/// Whether a way stays in the land, leaves it, or ends somewhere else.
fn leads(fork: &Fork, leaves: bool) -> String {
    let land = fork.stop.land().name();
    match fork.stop {
        Stop::Station => "Last stop".into(),
        _ if fork.pencil => format!("{land} boss"),
        _ if leaves => format!("On to: {land}"),
        _ => format!("Still {land}"),
    }
}

/// What people say about a stop, and what to look out for there.
fn about(run: &Run, fork: &Fork) -> String {
    if fork.pencil {
        // Its land has shown the crew its rule already.
        let clue = fork.stop.branch_clue();
        let clue = clue.unwrap_or("The route is marked by hand.");
        return format!("{} {clue}", fork.stop.about());
    }
    let fears = run.guardian_fears().filter(|_| fork.stop == Stop::Station);
    match (fork.stop.rule(), fears) {
        (Some(rule), _) => format!("{} {}", fork.hint(), rule.objective()),
        (_, Some(fears)) => format!("{} {fears}", fork.hint()),
        _ => fork.hint().to_owned(),
    }
}

/// How much coal the ride still takes, and what there is of it.
fn coal(run: &Run) -> (String, String, bool) {
    let (_, needs) = run.fire_for_a_ride();
    let has = run.holds(Loot::Coal);
    match needs {
        0 => ("Fire lasts".into(), String::new(), false),
        _ if has < needs => (
            format!("takes {needs} coal"),
            format!("TOO SHORT: you have {has}"),
            true,
        ),
        _ => (
            format!("takes {needs} coal"),
            format!("You have {has}"),
            false,
        ),
    }
}

/// Turns pixels of the canvas into those of the interface.
struct Grid {
    pixel: f32,
    shift: Vec2,
    canvas: Vec2,
}

fn pixel_of(window: &Window, scale: &UiScale) -> f32 {
    zoom(window.physical_size()) / (scale.0 * window.scale_factor())
}

impl Grid {
    fn new(window: &Window, scale: &UiScale, look: Look) -> Self {
        let physical = window.physical_size();
        let one = scale.0 * window.scale_factor();
        let zoom = zoom(physical);
        Self {
            pixel: pixel_of(window, scale),
            // The canvas can be a little larger than the window, and lies around its middle.
            shift: (physical.as_vec2() - look.canvas * zoom) / 2.0 / one,
            canvas: look.canvas,
        }
    }

    /// How large a node is, in pixels of the canvas.
    fn size(&self, node: &ComputedNode) -> Vec2 {
        node.size() * node.inverse_scale_factor / self.pixel
    }

    fn place(&self, node: &mut Mut<Node>, corner: Vec2) {
        let corner = (corner.round() * self.pixel + self.shift) * 8.0;
        let (left, top) = (px(corner.x.round() / 8.0), px(corner.y.round() / 8.0));
        if (node.left, node.top) != (left, top) {
            (node.left, node.top) = (left, top);
        }
    }

    fn resize(&self, node: &mut Mut<Node>, size: Vec2) {
        let (width, height) = (px(size.x * self.pixel), px(size.y * self.pixel));
        if (node.width, node.height) != (width, height) {
            (node.width, node.height) = (width, height);
        }
    }
}

fn meets(a: Rect, b: Rect) -> bool {
    !a.intersect(b.inflate(2.0)).is_empty()
}

/// Finds room for something near where it belongs, without covering what is there already, and if it can
/// be the figures neither.
fn find_room(size: Vec2, wanted: &[Vec2], within: Rect, taken: &[Rect], figures: &[Rect]) -> Rect {
    let inside = |middle: Vec2| {
        let half = size / 2.0;
        let (low, high) = (within.min + half, within.max - half);
        Rect::from_center_size(middle.clamp(low.min(high), high), size)
    };
    let steps = |count: i32| (0..count).flat_map(|step| [step as f32 * 9.0, step as f32 * -9.0]);
    // It rather moves aside than to the other place it could have.
    let near = |rows: i32, columns: i32| {
        wanted.iter().flat_map(move |middle| {
            let moved = steps(rows).flat_map(move |y| steps(columns).map(move |x| Vec2::new(x, y)));
            moved.map(move |step| *middle + step)
        })
    };
    let is_free = |spot: &Rect| taken.iter().all(|other| !meets(*spot, *other));
    let hides_nobody = |spot: &Rect| figures.iter().all(|other| !meets(*spot, *other));
    // A key has to stay with its place, and a wide sign still reaches it from farther away.
    near(1, 4 + (size.x / 18.0) as i32)
        .chain(near(3, 7))
        .map(inside)
        .find(|spot| is_free(spot) && hides_nobody(spot))
        .or_else(|| near(20, 26).map(inside).find(is_free))
        .unwrap_or_else(|| inside(wanted[0]))
}

/// What has to be known to give everything over the table its place. All of it in pixels of the canvas.
struct Scene<'a> {
    look: Look,
    /// Above the strip.
    within: Rect,
    /// The names of the lands and the gauge, which stand still.
    names: Vec<Rect>,
    figures: Vec<Rect>,
    top_of: &'a dyn Fn(Stop) -> f32,
}

impl Scene<'_> {
    fn spot(&self, stop: Stop) -> Vec2 {
        self.look.on_canvas(route_table::at(stop).as_vec2())
    }

    /// Whether one sees the place without looking for it.
    fn shows(&self, stop: Stop) -> bool {
        let x = self.spot(stop).x;
        (self.within.min.x + 12.0..self.within.max.x - 12.0).contains(&x)
    }

    /// Keys first, since they are small and have to stand at their places, and then the sign.
    fn arrange(&self, keys: &[(Stop, Vec2)], sign: (Stop, Vec2)) -> (Vec<Rect>, Rect) {
        let mut taken = self.names.clone();
        let mut placed = Vec::new();
        for (stop, size) in keys {
            let signal = self.look.on_canvas(route_table::signal_at(*stop));
            let up = signal - Vec2::Y * (26.0 / self.look.scale + size.y / 2.0);
            let below = signal + Vec2::Y * (6.0 + size.y / 2.0);
            let spot = find_room(*size, &[up, below], self.within, &taken, &self.figures);
            taken.push(spot);
            placed.push(spot);
        }
        let (stop, size) = sign;
        let place = self.spot(stop);
        let top = self.look.on_canvas(Vec2::new(0.0, (self.top_of)(stop))).y;
        let above = Vec2::new(place.x, top - 5.0 - size.y / 2.0);
        let below = Vec2::new(place.x, place.y + 16.0 / self.look.scale + size.y / 2.0);
        let wanted = match route_table::is_in_front(stop) || stop == Stop::Station {
            true => [below, above],
            false => [above, below],
        };
        let sign = find_room(size, &wanted, self.within, &taken, &self.figures);
        (placed, sign)
    }
}

/// The middle of the name of a land. Those behind stand on the wall and the others under the board.
fn name_at(look: Look, land: Option<Land>) -> Vec2 {
    let Some(land) = land else {
        let middle = (GAP[1] + RIGHT) as f32 / 2.0;
        return look.on_canvas(Vec2::new(middle, FRONT as f32 + 30.0));
    };
    let (column, is_in_front) = route_table::spot_of(land);
    let [from, to] = [0, 1].map(|step| route_table::COLUMNS[column + step] as f32);
    let row = match is_in_front {
        true => FRONT as f32 + 30.0,
        false => BACK as f32 - 82.0,
    };
    look.on_canvas(Vec2::new((from + to) / 2.0, row))
}

pub fn show(
    mut commands: Commands,
    font: Res<Font>,
    (art, run, menu): (Option<Res<Art>>, Res<Run>, Res<Menu>),
    mut table: ResMut<ShownTable>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    time: Res<Time<Real>>,
    page: Option<Single<(Entity, &mut Visibility), With<Page>>>,
    mut over: Query<(&Over, &ComputedNode, &mut Node, Option<&mut Plate>), Without<Strip>>,
    strip: Option<Single<&ComputedNode, With<Strip>>>,
    mut words: Query<(&Words, &mut Text, &mut TextColor)>,
    mut pips: Query<(&Pip, &mut BackgroundColor)>,
    gauge: Option<Single<&ComputedNode, With<super::warmth::SameDial>>>,
    (mut measured, mut made_for): (Local<bool>, Local<f32>),
) {
    let pixel = pixel_of(&window, &scale);
    let Some(page) = page else {
        *measured = false;
        if let Some(art) = art.filter(|_| table.is_on()) {
            spawn(&mut commands, &font, &art, pixel);
            *made_for = pixel;
        }
        return;
    };
    let (page, mut visibility) = page.into_inner();
    let (Some(look), Some(strip), true) = (table.look(), strip, *made_for == pixel) else {
        commands.entity(page).despawn();
        return;
    };
    let grid = Grid::new(&window, &scale, look);
    if strip.size().y > 0.0 {
        table.strip = grid.size(&strip).y;
    }
    // The first layout only finds out how large everything is.
    if *measured {
        visibility.set_if_neq(Visibility::Inherited);
    }
    *measured = strip.size().y > 0.0;

    let is_leaving = table.is_leaving();
    if is_leaving {
        for (.., mut place, _) in &mut over {
            display(&mut place, false);
        }
    }
    let taken = table.way().filter(|_| is_leaving);
    let fork = match taken {
        // It can be another one than was marked here, or somebody else has taken it.
        Some([_, to]) => run.forks.iter().find(|fork| fork.stop == to),
        None => run.forks.get(menu.cursor),
    };
    let Some(fork) = fork.copied() else {
        return;
    };
    if is_leaving {
        write_strip(&run, &table, &fork, &time, [""; 4], &mut words, &mut pips);
        return;
    }
    let is_asking = menu.asked_at.is_some();
    let offered: Vec<Stop> = run.forks.iter().map(|fork| fork.stop).collect();
    let is_choosing = table.is_for_choosing() && menu.is_open();
    let leads_to = |way: Way| {
        let next = route_table::next(&offered, menu.cursor, way)?;
        // Where two keys lead to the same place, the one that points there better stands on it.
        let best = Way::ALL
            .into_iter()
            .filter(|other| route_table::next(&offered, menu.cursor, *other) == Some(next))
            .min_by_key(|other| other.strays(fork.stop, offered[next]));
        (best == Some(way)).then_some(offered[next])
    };

    let within = Rect::new(
        EDGE,
        EDGE,
        grid.canvas.x - EDGE,
        grid.canvas.y - table.strip - 14.0 / grid.pixel,
    );
    let top_of = |stop| table.top_of(stop);
    let mut scene = Scene {
        look,
        within,
        names: Vec::new(),
        figures: route_table::figures(look, fork.stop),
        top_of: &top_of,
    };
    if let Some(size) = gauge.map(|gauge| grid.size(&gauge)).filter(|it| it.x > 0.0) {
        scene
            .names
            .push(Rect::from_corners(Vec2::ZERO, size + EDGE));
    }
    let is_afar = table.stepped_back() > 0.9;
    let mut sign = Vec2::ZERO;
    let mut sizes = [Vec2::ZERO; 4];
    for (over, node, ..) in &over {
        let size = grid.size(node);
        match over {
            Over::Sign => sign = size,
            Over::Key(way) => sizes[*way as usize] = size,
            Over::Name(land) if is_afar && size.x > 0.0 => {
                let name = Rect::from_center_size(name_at(look, *land), size);
                scene.names.push(name);
            }
            _ => {}
        }
    }
    let keys: Vec<(Way, Stop, Vec2)> = Way::ALL
        .into_iter()
        .filter_map(|way| Some((way, leads_to(way)?, sizes[way as usize])))
        .collect();
    let sized: Vec<(Stop, Vec2)> = keys.iter().map(|(_, stop, size)| (*stop, *size)).collect();
    let (spots, sign) = scene.arrange(&sized, (fork.stop, sign));

    for (over, node, mut place, plate) in &mut over {
        let size = grid.size(node);
        let visible = match *over {
            Over::Sign => is_choosing && !is_asking,
            Over::Question => is_choosing && is_asking,
            Over::Key(way) => is_choosing && !is_asking && keys.iter().any(|it| it.0 == way),
            // While it asks, nothing else is there to be marked by accident.
            Over::Spot(index) if is_asking => is_choosing && index == menu.cursor,
            Over::Spot(index) => is_choosing && index < offered.len(),
            Over::Name(_) | Over::Train => is_afar && !is_asking,
            Over::Hints => !is_asking,
        };
        display(&mut place, visible);
        match *over {
            Over::Sign => {
                grid.place(&mut place, sign.min);
                if let Some(mut plate) = plate {
                    plate.set_if_neq(match tint_of(fork.stop) {
                        Tint::Red => Plate::Alarm,
                        _ => Plate::Name,
                    });
                }
            }
            Over::Question => {
                let middle = Vec2::new(grid.canvas.x / 2.0, within.max.y * 0.46);
                grid.place(&mut place, middle - size / 2.0);
            }
            Over::Key(way) => {
                if let Some(index) = keys.iter().position(|it| it.0 == way) {
                    grid.place(&mut place, spots[index].min);
                }
            }
            Over::Spot(index) => {
                let Some(stop) = offered.get(index) else {
                    continue;
                };
                let [left, up, right, down] = REACH.map(|reach| reach / look.scale.max(1.0));
                let middle = scene.spot(*stop);
                // The plant and the bosses reach farther than a hut does.
                let (left, up, right) = match tint_of(*stop) {
                    Tint::Amber => (left, up, right),
                    Tint::Red => (left, up, right + 14.0),
                    Tint::Blue => (left, up * 2.0, right * 2.4),
                };
                grid.place(&mut place, middle - Vec2::new(left, up));
                grid.resize(&mut place, Vec2::new(left + right, up + down));
            }
            Over::Hints => {}
            Over::Name(land) => {
                grid.place(&mut place, name_at(look, land) - size / 2.0);
            }
            Over::Train => {
                if let Some(train) = table.train() {
                    let at = look.on_canvas(train) - Vec2::new(size.x / 2.0, size.y + 6.0);
                    grid.place(&mut place, at);
                }
            }
        }
    }
    let beyond = Way::ALL.map(|way| {
        let there = keys.iter().find(|(other, ..)| *other == way);
        let hidden = there.filter(|(_, stop, _)| !scene.shows(*stop));
        hidden.map_or("", |(_, stop, _)| stop.name())
    });
    write_strip(&run, &table, &fork, &time, beyond, &mut words, &mut pips);
}

/// Says everything about one way. Once the train is on it, the fire and the stores are about something
/// else, so what they said stays.
fn write_strip(
    run: &Run,
    table: &ShownTable,
    fork: &Fork,
    time: &Time<Real>,
    beyond: [&str; 4],
    words: &mut Query<(&Words, &mut Text, &mut TextColor)>,
    pips: &mut Query<(&Pip, &mut BackgroundColor)>,
) {
    let is_leaving = table.is_leaving();
    let (takes, stock, is_short) = coal(run);
    let cold = degrees(
        fork.stop,
        // The ride counts from the moment it begins.
        run.trips + u32::from(!is_leaving),
        run.hour + hours_to(fork.stop, run.hour),
    );
    let tint = match tint_of(fork.stop) {
        Tint::Amber => ACCENT,
        Tint::Red => REFUSED,
        Tint::Blue => PLAN,
    };
    // Whoever has too little coal should not find that out on the way.
    let beats = (time.elapsed_secs() * 6.0).sin() > -0.4;
    let leaves = table
        .way()
        .is_some_and(|[here, _]| here.land() != fork.stop.land());
    for (line, mut text, mut color) in words {
        let (said, wanted) = match *line {
            Words::Name => (fork.stop.name().into(), tint),
            Words::Leads => (leads(fork, leaves), DIM),
            Words::Prize if fork.pencil => ("Boss: 3 scrap, 2 embers each.".into(), TEXT),
            Words::Prize => (String::new(), TEXT),
            Words::About => (about(run, fork), TEXT),
            Words::Cold => (format!("{cold}°"), PLAN),
            Words::Coal | Words::Stock if is_leaving => continue,
            Words::Coal => (takes.clone(), if is_short { REFUSED } else { TEXT }),
            Words::Stock => {
                let urgent = if beats { REFUSED } else { TEXT };
                (stock.clone(), if is_short { urgent } else { DIM })
            }
            Words::Goes => {
                let ink = if tint_of(fork.stop) == Tint::Red {
                    TEXT
                } else {
                    INK
                };
                (fork.stop.name().into(), ink)
            }
            Words::Beyond(way) => (beyond[way as usize].into(), TEXT),
            Words::Zoom => {
                let is_back = table.stepped_back() > 0.5;
                let does = if is_back {
                    "Back to the train"
                } else {
                    "Whole table"
                };
                (does.into(), DIM)
            }
        };
        put(&mut text, said);
        color.set_if_neq(TextColor(wanted));
    }
    for (pip, mut color) in pips {
        let is_there = pip.nth < fork.stop.riches()[pip.column];
        let wanted = if is_there { COLORS[pip.column] } else { NO_PIP };
        color.set_if_neq(BackgroundColor(wanted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No letter is wider than this many of its cells, with the gap behind it.
    const WIDEST: f32 = 7.6;

    fn sign(name: &str) -> Vec2 {
        Vec2::new(name.len() as f32 * WIDEST + 34.0, 21.0)
    }

    #[test]
    fn the_sign_and_the_keys_never_lie_on_each_other() {
        let roads = || Stop::ROUTE.into_iter().filter(|it| *it != Stop::Station);
        for canvas in [
            Vec2::new(480.0, 300.0),
            Vec2::new(576.0, 360.0),
            Vec2::new(640.0, 360.0),
            Vec2::new(684.0, 384.0),
            Vec2::new(860.0, 360.0),
        ] {
            for here in Stop::ALL.into_iter().filter(|it| *it != Stop::Station) {
                let boss = Stop::ALL
                    .into_iter()
                    .find(|it| it.is_siding() && it.land() == here.land() && *it != here);
                for (a, b) in roads().zip(roads().cycle().skip(7)) {
                    let mut offered = vec![a, b, Stop::Station];
                    offered.extend(boss);
                    for (cursor, chosen) in offered.iter().enumerate() {
                        for back in [0.0, 1.0] {
                            check(canvas, here, &offered, (cursor, *chosen), back);
                        }
                    }
                }
            }
        }
    }

    fn check(canvas: Vec2, here: Stop, offered: &[Stop], marked: (usize, Stop), back: f32) {
        let (cursor, chosen) = marked;
        let strip = 80.0;
        let look = Look::at(here, offered, chosen, back, canvas, strip);
        let within = Rect::new(EDGE, EDGE, canvas.x - EDGE, canvas.y - strip - 21.0);
        let names = Land::ALL.into_iter().map(Some).chain([None]);
        let names = names.filter(|_| back > 0.9).map(|land| {
            let name = land.map_or("Last stop", Land::name);
            let size = Vec2::new(name.len() as f32 * WIDEST, 20.0);
            Rect::from_center_size(name_at(look, land), size)
        });
        let gauge = Rect::from_corners(Vec2::ZERO, Vec2::splat(43.0 + EDGE));
        let scene = Scene {
            look,
            within,
            names: names.chain([gauge]).collect(),
            figures: route_table::figures(look, chosen),
            top_of: &|stop| route_table::at(stop).y as f32 - 60.0,
        };
        let mut led: Vec<Stop> = Vec::new();
        for way in Way::ALL {
            let next = route_table::next(offered, cursor, way).map(|next| offered[next]);
            led.extend(next.filter(|stop| !led.contains(stop)));
        }
        let keys: Vec<(Stop, Vec2)> = led
            .into_iter()
            .map(|stop| {
                let name = stop.name().len() as f32 * WIDEST + 4.0;
                let beyond = if scene.shows(stop) { 0.0 } else { name };
                (stop, Vec2::new(17.0 + beyond, 21.0))
            })
            .collect();
        let (mut all, sign) = scene.arrange(&keys, (chosen, sign(chosen.name())));
        all.push(sign);
        for (index, spot) in all.iter().enumerate() {
            let room = within.inflate(0.1);
            let is_inside = room.contains(spot.min) && room.contains(spot.max);
            assert!(is_inside, "{spot:?} of {offered:?} at {canvas}");
            let others = all[index + 1..].iter().chain(&scene.names);
            for other in others {
                assert!(
                    spot.intersect(*other).is_empty(),
                    "{spot:?} on {other:?}, {chosen:?} of {offered:?} from {here:?} at {canvas}"
                );
            }
        }
    }

    /// Pixels of the canvas that a word takes in our font.
    fn width(word: &str) -> u32 {
        let letters = word.chars().map(|letter| match letter {
            '!' | '\'' | ',' | '.' | ':' | ';' | 'I' | 'i' | 'l' => 3,
            ' ' | '1' | 'j' => 4,
            '(' | ')' => 5,
            '"' | '/' | 'L' | 'f' | 't' => 6,
            '-' | '0' | '4' | '5' | '7' | '?' | 'E' | 'F' | 'J' | 'K' | 'T' | 'k' | 'r' | 's'
            | 'y' => 7,
            '%' => 12,
            'N' | 'Y' | 'Z' => 9,
            'M' => 10,
            'W' | 'm' | 'w' | '&' => 11,
            _ => 8,
        });
        letters.sum()
    }

    #[test]
    fn what_is_said_about_a_stop_fits_into_three_lines() {
        // What is left beside the numbers on the usual canvas of 640 pixels.
        const LINE: u32 = 280;
        let mut run = Run::new(1, crate::legacy::Legacy::default());
        run.bosses_beaten = crate::stops::BossKind::ALL.to_vec();
        for stop in Stop::ALL {
            let fork = Fork {
                stop,
                has_a_queue: true,
                pencil: stop.is_siding(),
            };
            for fork in [
                Fork {
                    has_a_queue: false,
                    ..fork
                },
                fork,
            ] {
                let said = about(&run, &fork);
                let (mut lines, mut long) = (1, 0);
                for word in said.split(' ') {
                    if long + width(word) > LINE {
                        (lines, long) = (lines + 1, 0);
                    }
                    long += width(word) + width(" ");
                }
                assert!(lines <= 3, "{stop:?}: {said}");
            }
        }
    }
}
