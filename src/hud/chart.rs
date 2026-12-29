//! A folded survey of the current stop. This is a local instrument like the
//! compass. Reading it never pauses the clock or changes a crew member's input.

use bevy::prelude::*;

use super::{ACCENT, DIM, Font, Plate, TEXT, column, lettering, padded, placed, row};
use crate::{
    art::{Art, icons::Icon, raster},
    expedition::{Device, kit},
    ground::Ground,
    interact::Action,
    iso::Pos,
    menu::Menu,
    own::Own,
    run::{Journey, Run},
    station::Works,
    stops::{self, Land, MAP_CORNER, PLATFORM, Stop, districts},
    train::{CAR_LENGTH, CARS, Compartment, TRAIN_WIDTH, car_start, doorstep},
};

const SIZE: IVec2 = IVec2::new(248, 124);
const PAPER: u32 = 0x101923;
const YOU: u32 = 0xfff9d4;
const CREW: u32 = 0x74d9ff;
const BRASS: u32 = 0xe7a047;
const GOAL: u32 = 0xffdb51;
const HELP: u32 = 0x49efab;
const SHUT: u32 = 0xff785c;

#[derive(Component)]
pub struct Map;
#[derive(Component)]
pub struct Survey;
#[derive(Component)]
pub struct Title;
#[derive(Component)]
pub struct Badge;
#[derive(Component)]
pub struct Note;
#[derive(Component)]
pub struct Key;
#[derive(Component)]
pub struct Legend(Mark);
#[derive(Component, Clone, Copy)]
pub enum TourHint {
    Page,
    Street,
    Facility,
    Service,
}
#[derive(Component)]
pub enum ToolLabel {
    Short,
    Guide,
}

pub fn hint(left: &mut ChildSpawnerCommands, font: &Font) {
    left.spawn((
        Key,
        Plate::Glass.node(),
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            ..padded(4., 1.)
        },
    ))
    .with_child(lettering(font, "Hold G   Map", 1., ACCENT))
    .with_child((ToolLabel::Short, lettering(font, "", 1., TEXT)));
}

pub fn spawn(hud: &mut ChildSpawnerCommands, font: &Font, images: &mut Assets<Image>) {
    let paper = images.add(super::enamel::draw(SIZE.as_uvec2(), |_| (PAPER, 255)));
    hud.spawn((
        Survey,
        ZIndex(40),
        BackgroundColor(Color::srgba(0.015, 0.035, 0.055, 0.47)),
        placed(Node {
            display: Display::None,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(6),
            ..default()
        }),
    ))
    .with_children(|middle| {
        middle
            .spawn((
                Plate::Page.node(),
                Node {
                    padding: UiRect::all(px(8)),
                    align_items: AlignItems::Center,
                    ..column(3.)
                },
            ))
            .with_children(|page| {
                page.spawn(Node {
                    width: px(SIZE.x),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(2.)
                })
                .with_children(|line| {
                    line.spawn(row(4.)).with_children(|left| {
                        left.spawn((
                            Badge,
                            ImageNode::default(),
                            Node {
                                width: px(14),
                                height: px(14),
                                ..default()
                            },
                        ));
                        left.spawn((Title, lettering(font, "", 1., ACCENT)));
                    });
                    line.spawn(lettering(font, "LIVE   /   G", 1., DIM));
                });
                page.spawn((
                    Map,
                    ImageNode::new(paper),
                    Node {
                        width: px(SIZE.x),
                        height: px(SIZE.y),
                        ..default()
                    },
                ));
                page.spawn(Node {
                    width: px(SIZE.x),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(1.)
                })
                .with_children(|legend| {
                    for (symbol, text) in [
                        (Mark::Here, "You"),
                        (Mark::Friend, "Crew"),
                        (Mark::Train, "Train"),
                        (Mark::Target, "Goal"),
                        (Mark::Option, "Extra"),
                        (Mark::Door, "Shut"),
                        (Mark::Fire, "Heat"),
                        (Mark::Freight, "Ship"),
                    ] {
                        legend
                            .spawn((Legend(symbol), row(2.)))
                            .with_children(|pair| {
                                let glyph = super::enamel::draw(UVec2::splat(9), |at| {
                                    (symbol.pixel(at - 4, false).unwrap_or(PAPER), 255)
                                });
                                pair.spawn(ImageNode::new(images.add(glyph)));
                                pair.spawn(lettering(font, text, 1., TEXT));
                            });
                    }
                });
                page.spawn((Note, lettering(font, "", 1., ACCENT)));
                page.spawn((ToolLabel::Guide, lettering(font, "", 1., TEXT)));
            });
        if crate::tryout::IS_IN {
            middle
                .spawn((
                    TourHint::Page,
                    Plate::Page.node(),
                    Node {
                        display: Display::None,
                        padding: UiRect::all(px(8)),
                        ..column(3.)
                    },
                ))
                .with_children(|guide| {
                    guide.spawn(lettering(font, "SOLO TOUR", 1., ACCENT));
                    use TourHint::*;
                    for (key, label, hint) in [
                        ("4", "Next room", Some(Facility)),
                        ("I", "Gate & turbine", Some(Service)),
                        ("J", "Cooling pumps", Some(Service)),
                        ("I", "Street, case, gear", Some(Street)),
                        ("J", "Shelters", Some(Street)),
                        ("Y", "Freight", Some(Street)),
                        ("U", "Build aboard", Some(Street)),
                        ("L", "Train ride", None),
                        ("B", "Bosses", None),
                        ("K", "All tools", None),
                        ("N", "Time of day", None),
                        ("O", "Hide display", None),
                        ("V", "View", None),
                    ] {
                        let mut line = guide.spawn(row(4.));
                        if let Some(hint) = hint {
                            line.insert(hint);
                        }
                        line.with_children(|line| {
                            super::cap(line, font, key);
                            line.spawn(lettering(font, label, 1., TEXT));
                        });
                    }
                });
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Here,
    Friend,
    Train,
    Target,
    Option,
    Door,
    Fire,
    Freight,
}

impl Mark {
    fn pixel(self, offset: IVec2, pulse: bool) -> Option<u32> {
        let v = offset.abs();
        let diamond = v.element_sum();
        let edge = v.max_element();
        let (light, fill, colour) = match self {
            Self::Here => (diamond <= 4, diamond <= 2 || (pulse && diamond == 4), YOU),
            Self::Friend => (diamond <= 3, diamond == 2, CREW),
            Self::Train => (edge <= 3, edge <= 2, BRASS),
            Self::Target => (edge <= 4, edge == 3 || edge == 0, GOAL),
            Self::Option => (
                edge < 4 && v.min_element() <= 1,
                edge < 3 && v.min_element() == 0,
                HELP,
            ),
            Self::Door => (edge < 3, edge < 2, SHUT),
            Self::Freight => (
                edge <= 4 && v.y < 4,
                v.y <= 2 && v.x <= 3 && (v.x == 3 || v.y == 2 || v.x == 0 || pulse),
                if pulse { 0xffc767 } else { 0x7be6ff },
            ),
            Self::Fire => {
                let width = match offset.y {
                    -3 => 0,
                    -2 | -1 => 1,
                    0..=2 => 2,
                    3 => 1,
                    _ => -1,
                };
                let flame = width >= v.x && (pulse || width == v.x || offset.y == 3);
                (
                    edge < 4 || (v.y == 4 && v.x < 2),
                    flame,
                    if pulse { 0xffdc83 } else { 0xff8a66 },
                )
            }
        };
        light.then_some(if fill { colour } else { PAPER })
    }
}

/// Same orientation as the overhead camera. Adjacent diamonds share an edge
/// and never a pixel, so even a one-tile shortcut reads as an open passage.
fn axes(cell: IVec2) -> IVec2 {
    IVec2::new(cell.x - cell.y, cell.x + cell.y)
}

struct Plan {
    pixels: Vec<u8>,
    origin: IVec2,
    pitch: IVec2,
}

impl Plan {
    fn new(stop: Stop) -> Self {
        let max = stops::bounds(stop).max;
        let left = axes(IVec2::new(0, PLATFORM.max.y)).x;
        let right = axes(IVec2::new(max.x, MAP_CORNER.y)).x;
        let top = axes(MAP_CORNER).y;
        let bottom = axes(max).y.max(axes(PLATFORM.max).y);
        // The small yards have room for a larger diamond. Reserve the same
        // four pixels for the markers and two for the frame at either pitch.
        let large = IVec2::new(3, 2);
        let extent = IVec2::new(right - left, bottom - top);
        let pitch = if (extent * large + 12).cmple(SIZE).all() {
            large
        } else {
            IVec2::new(2, 1)
        };
        let mut plan = Self {
            pixels: vec![0; (SIZE.element_product() * 4) as usize],
            origin: (SIZE - pitch * IVec2::new(left + right, top + bottom)) / 2,
            pitch,
        };
        for y in 0..SIZE.y {
            for x in 0..SIZE.x {
                let edge = x.min(SIZE.x - x - 1).min(y).min(SIZE.y - y - 1);
                let ink = match edge {
                    0 => 0x67583e,
                    1 if x % 8 == 3 || y % 8 == 1 => 0x756142,
                    _ if x % 16 == 3 || y % 16 == 1 => 0x172734,
                    _ => PAPER,
                };
                plan.dot(IVec2::new(x, y), ink);
            }
        }
        plan
    }

    fn dot(&mut self, p: IVec2, ink: u32) {
        if p.min_element() < 0 || p.cmpge(SIZE).any() {
            return;
        }
        let i = ((p.y * SIZE.x + p.x) * 4) as usize;
        let [_, r, g, b] = ink.to_be_bytes();
        self.pixels[i..i + 4].copy_from_slice(&[r, g, b, 255]);
    }

    fn project(&self, cell: IVec2) -> IVec2 {
        self.origin + axes(cell) * self.pitch
    }

    fn tile(&mut self, cell: IVec2, ink: u32) {
        let p = self.project(cell);
        // A wide diamond has twelve pixels and a narrow one has four.
        // Include the bottom point and let the next tile own the top one.
        let rows: &[(i32, i32)] = if self.pitch.y == 2 {
            &[(-1, 1), (0, 2), (1, 1), (2, 0)]
        } else {
            &[(0, 1), (1, 0)]
        };
        for &(y, half) in rows {
            for x in -half..=half {
                self.dot(p + IVec2::new(x, y), ink);
            }
        }
    }

    // Keep the spacing between dashes across bends.
    fn trail(&mut self, at: Vec2, route: &[Vec2], now: f32) {
        let mut start = self.project(at.floor().as_ivec2()).as_vec2();
        let mut off = (now * 6.) % 4.;
        for &there in route {
            let end = self.project(there.floor().as_ivec2()).as_vec2();
            let length = end.distance(start);
            let dir = (end - start).normalize_or_zero();
            while off < length {
                let p = (start + dir * off).round().as_ivec2();
                self.dot(p + IVec2::Y, 0x501d41);
                self.dot(p, 0xffb0df);
                self.dot((start + dir * (off + 1.)).round().as_ivec2(), 0xffecdf);
                off += 4.;
            }
            off -= length;
            start = end;
        }
    }

    fn above_train(&self, car: usize) -> IVec2 {
        self.project(doorstep(car)) - self.pitch * 4 - IVec2::new(1, 6)
    }

    fn carriage(&mut self, car: usize) {
        let centre = self.above_train(car);
        let (rows, colour) = Compartment::of(car).insignia();
        for (y, row) in rows.into_iter().enumerate() {
            for x in 0..7 {
                let p = centre + IVec2::new(x - 3, y as i32 - 3);
                let shade = if (64 >> x) & row != 0 { colour } else { PAPER };
                self.dot(p, shade);
            }
        }
    }

    fn mark(&mut self, cell: IVec2, kind: Mark, pulse: bool) {
        let p = self.project(cell);
        for y in -4..=4 {
            for x in -4..=4 {
                let offset = IVec2::new(x, y);
                if let Some(ink) = kind.pixel(offset, pulse) {
                    self.dot(p + offset, ink);
                }
            }
        }
    }

    fn draw(&mut self, ground: &Ground, stop: Stop, cars: usize) {
        let max = stops::bounds(stop).max;
        for y in MAP_CORNER.y..=PLATFORM.max.y.max(max.y) {
            for x in MAP_CORNER.x..=max.x {
                let at = IVec2::new(x, y);
                if y > max.y && !PLATFORM.contains(at) {
                    continue;
                }
                let ink = if ground.doors.contains_key(&at) {
                    SHUT
                } else if ground.cover.contains(&at) {
                    0x1b2c39
                } else if ground.outside_blocked.contains(&at) {
                    0x344452
                } else if PLATFORM.contains(at) {
                    0xb79461
                } else if ground.ice.contains(&at) {
                    0x538bc0
                } else if ground.indoors.contains(&at) {
                    0x879a9b
                } else if districts::square(stop).is_some()
                    && y == MAP_CORNER.y + districts::LINE as i32
                {
                    0x95c6bd
                } else {
                    0x536e80
                };
                self.tile(at, ink);
            }
        }
        for car in 0..CARS {
            let from = car_start(car) as i32;
            for x in 0..TRAIN_WIDTH as i32 {
                for y in from..from + CAR_LENGTH as i32 {
                    self.tile(
                        IVec2::new(x, y),
                        if car < cars { 0x9b622f } else { 0x403839 },
                    );
                }
            }
            self.carriage(car);
            self.mark(doorstep(car), Mark::Train, false);
        }
    }
}

pub(crate) fn home_route(
    ground: &Ground,
    stop: Stop,
    from: Vec2,
    can_ship: bool,
) -> Option<Vec<Vec2>> {
    const DOOR: Vec2 = Vec2::new(TRAIN_WIDTH + 1.5, crate::train::DOOR_Y);
    let origin = from.floor().as_ivec2();
    let safe = |tile| ground.is_open(tile, false) && !ground.ice.contains(&tile);
    // Someone tucked up against a post can be standing on a
    // partially blocked tile. Start in the open beside them.
    let start = if safe(origin) {
        origin.as_vec2() + 0.5
    } else {
        (-1..=1)
            .flat_map(|x| (-1..=1).map(move |y| origin + IVec2::new(x, y)))
            .filter(|&tile| safe(tile))
            .map(|tile| tile.as_vec2() + 0.5)
            .filter(|&at| ground.is_clear(from, at))
            .min_by(|a, b| {
                a.distance_squared(from)
                    .total_cmp(&b.distance_squared(from))
            })?
    };

    // Don't send somebody who has passed the desk back across the road.
    if can_ship
        && let Some(office) = districts::point(stop, b'}').map(|desk| desk + Vec2::Y)
        && start.x >= office.x
        && let Some(mut route) = ground.trail(start, office)
        && let Some(back) = ground.trail(office, DOOR)
    {
        route.extend(back);
        return Some(route);
    }
    ground.trail(start, DOOR)
}

fn caption(stop: Stop, run: &Run, tile: Vec2) -> &'static str {
    if stop == Stop::Station {
        if let Some(carrier) = run.station.carrier() {
            return if run.turn() == carrier {
                "Right-click to drop the core and fight."
            } else {
                "Your crewmate has the core. Cover them."
            };
        }
        return match run.station.objective() {
            Some(Works::Wheel) => "The south gate has lost its wheel.",
            Some(Works::Door(_)) => "The wheel fits the south gate.",
            Some(Works::Engine) => "The turbine wants coal.",
            Some(Works::Core) => "The core is in the big hall.",
            Some(Works::Case) => "Recover the case or finish the fight.",
            _ => "Kill the Custodian.",
        };
    }
    if let Some(boss) = stops::boss_kind(stop) {
        use stops::BossKind::*;
        return match boss {
            Foundry => "Lure the Smelter into a truck.",
            Sawmill => "Lead the Sawyer into a tree.",
            Observatory => "Get under a roof when the stars fall.",
            Breakwater => "Draw the Icebound onto thin ice.",
            Flooded if run.flooded.powered => "Protect the switch from the Drowned.",
            Flooded => "Throw the switch to drain the water.",
            Skyline => "Hide from the beam or dash through.",
            Crevasse => "Stand on rock. A flare draws the Maw.",
            Vault => "Break the green tanks. Avoid the gas.",
        };
    }
    if run.expedition.opened {
        if !run.me.bag.is_empty()
            && run.expedition.freight.available(run.turn())
            && districts::point(stop, b'}').is_some_and(|desk| desk.distance(tile) < 7.)
        {
            return "Hold E at the blue crate to ship your load.";
        }
        return "Case opened. Bring your haul aboard.";
    }
    if run.expedition.active {
        return "Follow the gold square to the case.";
    }
    crate::expedition::discovery(stop)
}

fn symbol(action: Action, run: &Run) -> Option<Mark> {
    match action {
        Action::Works(work) if Some(work) == run.station.objective() => Some(Mark::Target),
        Action::Works(work @ Works::Pump(_)) if run.offers(work) => Some(Mark::Option),
        Action::Mains if run.journey == Journey::Docked(Stop::Flooded) => Some(Mark::Option),
        Action::Device(Device::Freight) if Device::Freight.offered(run) => Some(Mark::Freight),
        Action::Device(Device::Control) if !run.expedition.active => Some(Mark::Target),
        Action::Device(Device::Cache) if run.expedition.active && !run.expedition.opened => {
            Some(Mark::Target)
        }
        Action::Device(device @ (Device::Tram { .. } | Device::Control)) if device.offered(run) => {
            Some(Mark::Option)
        }
        _ => None,
    }
}

pub fn equipment(
    run: Res<Run>,
    own: Res<Own>,
    mut lines: Query<(&ToolLabel, &mut Node, &mut Text, &mut TextColor)>,
    mut hints: Query<(&TourHint, &mut Node), Without<ToolLabel>>,
) {
    for (hint, mut node) in &mut hints {
        let show = run.tries.touring
            && match hint {
                TourHint::Page => true,
                TourHint::Facility => run.journey == Journey::Docked(Stop::Station),
                TourHint::Service => {
                    run.journey == Journey::Docked(Stop::Station) && run.is_at_the_core()
                }
                TourHint::Street => {
                    matches!(run.journey, Journey::Docked(stop) if districts::name(stop).is_some())
                }
            };
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    let who = own.player.who;
    let field = &run.expedition.field;
    let choice = field.active(who).or_else(|| run.kit.chosen(who));
    for (label, mut node, mut text, mut colour) in &mut lines {
        let visible = choice.is_some() && run.is_docked();
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let Some(tool) = choice.filter(|_| visible) else {
            continue;
        };
        let name = kit::name(tool);
        let ready = field.ready(who);
        let recall = field.active(who) == Some(Land::Institute);
        let busy = field.remaining(who);
        let line = match label {
            ToolLabel::Short if field.hauling(who) => "Reeling in".into(),
            ToolLabel::Short if recall => "C  Reel in".to_string(),
            ToolLabel::Short if busy.is_some() => {
                format!("{name}  {}s", busy.unwrap_or_default().ceil() as i32)
            }
            ToolLabel::Short if !ready => "Tool spent".into(),
            ToolLabel::Short if run.kit.has_choice() => format!("C  {name}  X"),
            ToolLabel::Short => format!("C  {name}"),
            ToolLabel::Guide if field.hauling(who) => "Reeling in the rescue line.".into(),
            ToolLabel::Guide if recall => "C   Reel back to your beacon.".into(),
            ToolLabel::Guide if !ready => match run.charging_car(who) {
                Some(car) => format!("Recharge in car {} after use.", car + 1),
                None => "Field tools recharge at the next stop.".into(),
            },
            ToolLabel::Guide => format!(
                "C   {}{}",
                kit::guide(tool),
                if run.kit.has_choice() {
                    "   X   Swap"
                } else {
                    ""
                }
            ),
        };
        text.set_if_neq(Text::new(line));
        colour.set_if_neq(TextColor(if ready || recall || busy.is_some() {
            TEXT
        } else {
            DIM
        }));
    }
}

pub fn update(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    run: Res<Run>,
    menu: Res<Menu>,
    own: Res<Own>,
    ground: Res<Ground>,
    devices: Query<(&Action, &Pos)>,
    (foes, sites, tanks, freight): (
        Query<(&crate::strangers::Stranger, &Pos)>,
        Query<(&crate::expedition::shelters::Burner, &Pos)>,
        Query<&Pos, With<crate::bosses::Tank>>,
        Query<&Pos, With<crate::expedition::freight::Carrier>>,
    ),
    mut symbols: Query<(&Legend, &mut Node), (Without<Key>, Without<Survey>)>,
    mut sheet: Single<&mut Node, With<Survey>>,
    mut hint: Single<&mut Node, (With<Key>, Without<Survey>)>,
    (art, mut title, mut badge): (
        Res<Art>,
        Single<&mut Text, With<Title>>,
        Single<&mut ImageNode, (With<Badge>, Without<Map>)>,
    ),
    mut note: Single<&mut Text, (With<Note>, Without<Title>)>,
    paper: Single<&ImageNode, With<Map>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<f32>,
) {
    let showing = run.is_docked() && !menu.is_open() && run.ending.is_none();
    let opened = showing && keys.pressed(KeyCode::KeyG);
    let show = |node: &mut Mut<Node>, visible| {
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    };
    show(&mut hint, showing && !opened);
    show(&mut sheet, opened);
    if !opened {
        *last = 0.;
        return;
    }
    let Journey::Docked(stop) = run.journey else {
        return;
    };
    // Eight updates per second keep it legible at a run without uploading
    // an unchanged texture on every video frame.
    let now = time.elapsed_secs();
    if now < *last {
        return;
    }
    *last = now + 0.125;

    let name = districts::name(stop)
        .filter(|_| run.expedition.discovered)
        .unwrap_or_else(|| stop.name());
    let emblem = if stop == Stop::Station {
        Icon::Reactor
    } else {
        Icon::District(stop.land())
    };
    let picture = art.icon(emblem);
    if badge.image != picture {
        badge.image = picture;
    }
    title.set_if_neq(Text::new(name.to_uppercase()));
    let tip = if stops::boss_kind(stop).is_some()
        && !foes.iter().any(|(it, _)| it.is_boss() && it.health() > 0.)
    {
        "Line clear. Take your haul to the train."
    } else {
        caption(stop, &run, own.tile)
    };
    note.set_if_neq(Text::new(tip));

    for (symbol, mut node) in &mut symbols {
        show(
            &mut node,
            match symbol.0 {
                Mark::Door => stop == Stop::Station,
                Mark::Target => !run.expedition.opened,
                Mark::Fire => !sites.is_empty(),
                Mark::Freight => {
                    !freight.is_empty()
                        && (run.expedition.freight.in_transit() || Device::Freight.offered(&run))
                }
                _ => true,
            },
        );
    }
    let mut plan = Plan::new(stop);
    plan.draw(&ground, stop, run.cars_open);
    let cell = |tile: Vec2| tile.floor().as_ivec2();
    if run.expedition.opened
        && !own.player.aboard
        && let Some(route) = home_route(&ground, stop, own.tile, Device::Freight.offered(&run))
    {
        plan.trail(own.tile, &route, now);
    }
    for (site, pos) in &sites {
        plan.mark(cell(pos.tile), Mark::Fire, site.lit);
    }
    for (action, pos) in &devices {
        if let Some(mark) = symbol(*action, &run) {
            plan.mark(cell(pos.tile), mark, false);
        }
    }
    if run.expedition.freight.in_transit() {
        for pos in &freight {
            plan.mark(cell(pos.tile), Mark::Freight, true);
        }
    }
    for pos in &tanks {
        plan.mark(cell(pos.tile), Mark::Option, false);
    }
    for (unit, pos) in &foes {
        if (unit.is_boss() || unit.is_facility_guardian()) && unit.is_hunting() {
            plan.mark(cell(pos.tile), Mark::Target, false);
        }
    }
    for (_, pos) in &own.others {
        plan.mark(cell(pos.tile), Mark::Friend, false);
    }
    plan.mark(cell(own.tile), Mark::Here, now.fract() > 0.5);
    let picture = raster::image(SIZE.x as u32, SIZE.y as u32, plan.pixels);
    let _ = images.insert(paper.image.id(), picture);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spent_ticket_or_a_passed_desk_means_a_direct_walk_home() {
        let stop = Stop::Village;
        let ground = Ground {
            stop: Some(stop),
            ..default()
        };
        let office = districts::point(stop, b'}').unwrap() + Vec2::Y;
        let from = office + Vec2::new(5., -10.);
        let path = home_route(&ground, stop, from, true).unwrap();
        assert!(path.contains(&office));
        let direct = home_route(&ground, stop, from, false).unwrap();
        assert!(!direct.contains(&office));
        assert_eq!(path.last(), direct.last());
        let past = home_route(&ground, stop, office - Vec2::X * 5., true).unwrap();
        assert!(!past.contains(&office));
    }

    #[test]
    fn every_stop_and_car_fits_the_same_sheet_including_the_player_marker() {
        for stop in Stop::ALL {
            let plan = Plan::new(stop);
            let area = stops::bounds(stop);
            for car in 0..CARS {
                let p = plan.above_train(car);
                assert!(
                    (p - 4).min_element() > 0 && (SIZE - p - 5).min_element() > 0,
                    "{stop:?} car {car} at {p}"
                );
            }
            if stops::boss_kind(stop).is_some() {
                assert_eq!(plan.pitch, IVec2::new(3, 2), "small yard {stop:?}");
            }
            for rect in [
                area,
                PLATFORM,
                IRect::from_corners(IVec2::ZERO, PLATFORM.max),
            ] {
                for x in [rect.min.x, rect.max.x] {
                    for y in [rect.min.y, rect.max.y] {
                        let p = plan.project(IVec2::new(x, y));
                        assert!(
                            (p - 4).min_element() > 0 && (SIZE - p - 5).min_element() > 0,
                            "{stop:?} {p}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_survey_reroutes_after_the_switch_and_keeps_the_cache_hidden_until_then() {
        let mut run = Run::new(1, default());
        run.journey = Journey::Docked(Stop::Village);
        let control = Action::Device(Device::Control);
        let cache = Action::Device(Device::Cache);
        let desk = Action::Device(Device::Freight);
        assert!(symbol(desk, &run) == Some(Mark::Freight));
        assert!(symbol(control, &run) == Some(Mark::Target));
        assert!(symbol(cache, &run).is_none());
        run.expedition.active = true;
        assert!(symbol(control, &run).is_none());
        assert!(symbol(cache, &run) == Some(Mark::Target));
        run.expedition.opened = true;
        assert!(symbol(cache, &run).is_none());
    }
}
