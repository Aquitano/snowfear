//! What one sees of the table: where the picture looks, the lamp above it, the signals and the train.
//! All of this is only for the eyes. No rule reads it, and it never writes to the world of the rules.

use bevy::{
    asset::{AssetEventSystems, embedded_asset},
    input::mouse::MouseWheel,
    prelude::*,
    sprite_render::Material2dPlugin,
    window::PrimaryWindow,
};

use super::{
    BORDER, at,
    light::{BLOCKS, LAMPS, Lamp, SPRITES, STEAM, Sprite, Table, TableMaterial},
    paint::{self, Atlas, Cell, Painted, Painting, Piece, is_in},
    tracks::{LINE, Node},
    train::Train,
};
use crate::{
    art::{
        Art, Look as Drawn,
        creatures::{Act, Creatures},
        figures::{Half, Legs, Pose},
        raster,
    },
    intro::Opening,
    menu::{Menu, MenuKind},
    run::{Journey, Run, Screen},
    stops::{BossKind, Land, Stop, boss_breed, boss_kind},
    view::{LIGHT_TABLE, canvas_size},
    wardrobe::Skin,
};

/// The seconds of each frame that painting may take while somebody plays, and while they wait for it.
const PAINTS_FOR: [f32; 2] = [0.002, 0.012];
/// Seconds until the picture is there, and until it is gone after a ride.
const COMES_IN: f32 = 0.22;
const GOES_OUT: f32 = 0.28;
/// One only sees the train pull out. The way itself is the ride outside, and no train crosses a country in
/// some seconds.
const PULLS_OUT: f32 = 2.4;
/// How fast the picture goes back to the train, in pixels a second, and from how near it counts as there.
const GLIDES: f32 = 560.0;
const IN_SIGHT: f32 = 70.0;
/// How high the lamp hangs, and how much higher from afar, where it would only be in the way.
const LAMP_UP: [f32; 2] = [140.0, 130.0];
/// The picture may show so much beside the table.
const BESIDE: f32 = 14.0;
/// Before this a key that is still going down does not end the ride on the table.
const KEYS_REST: f32 = 0.35;
/// How long the picture takes to step back or to come closer.
const STEPS_BACK: f32 = 0.35;
/// The lowest row of the table that one has to see: the board at its front.
const LOWEST: f32 = (paint::FRONT + 16) as f32;
/// Room to the left and to the right of a place, and to the right of the plant.
const MARGINS: [f32; 3] = [58.0, 62.0, 112.0];

const WARM: [f32; 3] = [1.0, 0.62, 0.28];
const RED: [f32; 3] = [1.0, 0.13, 0.07];
const BLUE: [f32; 3] = [0.22, 0.62, 1.0];
const WHITE: [f32; 3] = [0.75, 0.9, 1.0];
const AMBER: [f32; 3] = [1.0, 0.66, 0.26];

/// The colour of a way: an ordinary one, one to a boss, and the one to the plant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tint {
    Amber,
    Red,
    Blue,
}

pub fn tint_of(stop: Stop) -> Tint {
    match stop {
        Stop::Station => Tint::Blue,
        stop if stop.is_siding() => Tint::Red,
        _ => Tint::Amber,
    }
}

impl Tint {
    fn light(self) -> [f32; 3] {
        match self {
            Tint::Amber => AMBER,
            Tint::Red => RED,
            Tint::Blue => BLUE,
        }
    }
}

/// Which part of the table the canvas shows.
#[derive(Clone, Copy, Default, Debug)]
pub struct Look {
    /// The first column, and the first row of the picture.
    corner: Vec2,
    /// Pixels of the table for each one of the canvas.
    pub scale: f32,
    pub canvas: Vec2,
}

impl Look {
    /// Where something shows on the canvas that is at this column, and at this row above the ground.
    pub fn on_canvas(&self, at: Vec2) -> Vec2 {
        (at + Vec2::Y * paint::WALL_ROWS as f32 - self.corner) / self.scale
    }

    /// What one sees with these ways ahead, once nothing moves any more.
    #[cfg(test)]
    pub fn at(
        here: Stop,
        offered: &[Stop],
        chosen: Stop,
        back: f32,
        canvas: Vec2,
        strip: f32,
    ) -> Self {
        let middle = framed(here, offered, chosen, canvas.x);
        look_at(middle, back, canvas, strip)
    }
}

/// Painted once, and then kept.
enum Stock {
    Waiting,
    Painting(Box<Painting>),
    Ready(Box<Ready>),
}

struct Ready {
    atlas: Atlas,
    heights: paint::Heights,
}

#[derive(Resource)]
pub struct ShownTable {
    stock: Stock,
    shown: Option<Shown>,
    /// How much of the canvas the words below the table take, in its pixels.
    pub strip: f32,
}

impl Default for ShownTable {
    fn default() -> Self {
        Self {
            stock: Stock::Waiting,
            shown: None,
            strip: 78.0,
        }
    }
}

/// The table while it is in the picture.
struct Shown {
    here: Stop,
    offered: Vec<Stop>,
    chosen: Stop,
    is_asking: bool,
    look: Look,
    /// The middle of the picture, and how far it has stepped back, 0 to 1.
    middle: f32,
    back: f32,
    wants_all: bool,
    seconds: f32,
    /// How much of the picture is there.
    light: f32,
    lamp: f32,
    swings: f32,
    aim: Vec3,
    /// How much of the light a boss takes for itself.
    boss: f32,
    pawn: [Vec2; 2],
    steps: f32,
    train: Train,
    been: Vec<usize>,
    /// Seconds since the train has pulled out.
    leaving: Option<f32>,
    /// Seconds since the way was taken.
    waited: f32,
    /// Whether the picture has come back to the train.
    is_in_sight: bool,
    /// How far the land behind the windows has gone by.
    gone: f32,
}

impl ShownTable {
    pub fn is_on(&self) -> bool {
        self.shown.is_some()
    }

    pub fn look(&self) -> Option<Look> {
        self.shown.as_ref().map(|shown| shown.look)
    }

    /// Whether one still chooses, and can see what.
    pub fn is_for_choosing(&self) -> bool {
        let is_open = |shown: &Shown| shown.leaving.is_none() && shown.light > 0.5;
        self.shown.as_ref().is_some_and(is_open)
    }

    /// Whether a way is chosen and the train is on it.
    pub fn is_leaving(&self) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.leaving.is_some())
    }

    /// Where the train stands or has set off, and the way that is marked or taken.
    pub fn way(&self) -> Option<[Stop; 2]> {
        self.shown.as_ref().map(|shown| [shown.here, shown.chosen])
    }

    /// How far the picture has stepped back to show all of the table, 0 to 1.
    pub fn stepped_back(&self) -> f32 {
        self.shown.as_ref().map_or(0.0, |shown| shown.back)
    }

    /// The highest row that the model of a place reaches, and the boss beside it.
    pub fn top_of(&self, stop: Stop) -> f32 {
        let row = at(stop).y as f32;
        match &self.stock {
            Stock::Ready(ready) => ready.heights.top_of(stop),
            _ => row - 40.0,
        }
    }

    /// Where the train is, once it is in the picture.
    pub fn train(&self) -> Option<Vec2> {
        self.shown.as_ref().map(|shown| shown.train.cars()[1].0)
    }
}

pub struct TablePlugin;

impl Plugin for TablePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "table.wesl");
        app.add_plugins(Material2dPlugin::<TableMaterial>::default())
            .init_resource::<ShownTable>()
            .add_systems(Startup, spawn_board)
            .add_systems(PostUpdate, light_up.before(AssetEventSystems));
    }
}

#[derive(Component)]
struct Board;

fn spawn_board(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<TableMaterial>>,
) {
    let blank = images.add(raster::image(1, 1, vec![0; 4]));
    commands.spawn((
        Board,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        // Behind the light of the world it is one pixel that nobody sees, so that its shader is ready.
        Transform::from_xyz(0.0, 0.0, -1.0),
        MeshMaterial2d(materials.add(TableMaterial {
            table: Table::default(),
            colors: blank.clone(),
            normals: blank.clone(),
            marks: blank.clone(),
            tops: blank.clone(),
            sheet: blank.clone(),
            sheet_normals: blank.clone(),
            player: blank,
        })),
        LIGHT_TABLE,
    ));
}

/// The bosses as they stand there, for the figures on the table.
fn bosses(art: &Art, creatures: &Creatures, images: &Assets<Image>) -> Vec<(Image, Vec2)> {
    let picture = |kind: BossKind| {
        let who = boss_breed(kind).creature()?;
        let look = Drawn::Creature {
            who,
            frame: creatures.frame(who, Act::Idle, 0.0, 0.0),
            direction: 1,
        };
        let image = art.has(look).then(|| images.get(&art.image(look)))??;
        Some((image.clone(), art.stands_at(look)))
    };
    let nobody = || (raster::image(1, 1, vec![0; 4]), Vec2::ZERO);
    let all = BossKind::ALL.into_iter();
    all.map(|kind| picture(kind).unwrap_or_else(nobody))
        .collect()
}

/// Paints a little of the table in each frame, long before the first stop.
fn paint_on(
    table: &mut ShownTable,
    is_awaited: bool,
    (art, creatures): (&Art, &Creatures),
    images: &mut Assets<Image>,
    material: Option<&mut TableMaterial>,
) {
    match &mut table.stock {
        Stock::Ready(_) => {}
        Stock::Waiting => {
            let bosses = bosses(art, creatures, images);
            table.stock = Stock::Painting(Box::new(Painting::new(bosses)));
        }
        Stock::Painting(painting) => {
            let is_done = painting.go_on(PAINTS_FOR[usize::from(is_awaited)]);
            let Some(material) = material.filter(|_| is_done) else {
                return;
            };
            let Stock::Painting(painting) = std::mem::replace(&mut table.stock, Stock::Waiting)
            else {
                return;
            };
            let Painted {
                color,
                normal,
                marks,
                tops,
                mut atlas,
                heights,
            } = painting.finish();
            material.colors = images.add(color);
            material.normals = images.add(normal);
            material.marks = images.add(marks);
            material.tops = images.add(tops);
            let [sheet, sheet_normals] = atlas.images();
            material.sheet = images.add(sheet);
            material.sheet_normals = images.add(sheet_normals);
            table.stock = Stock::Ready(Box::new(Ready { atlas, heights }));
        }
    }
}

/// The player as they stand there, small.
fn paint_pawn(skin: Skin, art: &Art, images: &Assets<Image>) -> Option<Image> {
    let half = |half| {
        let look = Drawn::Figure {
            skin,
            guise: None,
            half,
            direction: 1,
        };
        let image = art.has(look).then(|| images.get(&art.image(look)))??;
        Some((image, art.stands_at(look)))
    };
    let legs = half(Half::Legs(Legs::Stand))?;
    Some(paint::pawn([legs, half(Half::Body(Pose::Idle))?]))
}

/// The column in the middle of the picture. If the train and all the ways fit in, nothing moves while one
/// chooses. If not, it goes to the marked one and keeps as many of the others in sight as it can.
fn framed(here: Stop, offered: &[Stop], chosen: Stop, wide: f32) -> f32 {
    let span = |stop: Stop| {
        let column = at(stop).x as f32;
        let right = if stop == Stop::Station {
            MARGINS[2]
        } else {
            MARGINS[1]
        };
        (column - MARGINS[0], column + right)
    };
    let all = offered.iter().copied().chain([here]);
    let whole = |stops: &mut dyn Iterator<Item = Stop>| {
        stops
            .map(span)
            .fold((f32::MAX, f32::MIN), |(a, b), (c, d)| (a.min(c), b.max(d)))
    };
    let (from, to) = whole(&mut all.clone());
    if to - from <= wide {
        return (from + to) / 2.0;
    }
    let mut near: Vec<Stop> = all.collect();
    near.sort_by_key(|stop| (at(*stop).x - at(chosen).x).abs());
    let mut shown = span(chosen);
    for stop in near {
        let wider = whole(&mut [stop, chosen].into_iter());
        let wider = (wider.0.min(shown.0), wider.1.max(shown.1));
        if wider.1 - wider.0 <= wide {
            shown = wider;
        }
    }
    (shown.0 + shown.1) / 2.0
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the lamp points for a place.
fn light_on(stop: Stop) -> Vec2 {
    let place = at(stop).as_vec2() - Vec2::Y * 8.0;
    match (stop, paint::boss_at(stop)) {
        (Stop::Station, _) => place + Vec2::new(-26.0, 15.0),
        (_, Some(boss)) => (place + boss) / 2.0,
        _ => place,
    }
}

/// Where the figure of the player stands.
fn stand(stop: Stop) -> Vec2 {
    let aside = match stop {
        Stop::Station => Vec2::new(17.0, 12.0),
        Stop::Flooded => Vec2::new(12.0, 12.0),
        Stop::Breakwater => Vec2::new(8.0, 12.0),
        _ => Vec2::new(13.0, 9.0),
    };
    at(stop).as_vec2() + aside
}

impl Shown {
    fn new(run: &Run, here: Stop, chosen: Stop, canvas: Vec2) -> Self {
        let mut been = Vec::new();
        for pair in run.been.windows(2) {
            let legs = LINE.way(Node::At(pair[0]), Node::At(pair[1]));
            been.extend(legs.into_iter().map(|leg| leg.track));
        }
        let before = run.been.iter().rev().find(|stop| **stop != here);
        let offered: Vec<Stop> = run.forks.iter().map(|fork| fork.stop).collect();
        let light = light_on(chosen);
        Self {
            here,
            middle: framed(here, &offered, chosen, canvas.x),
            offered,
            chosen,
            is_asking: false,
            look: Look::default(),
            back: 0.0,
            wants_all: false,
            seconds: 0.0,
            light: 0.0,
            lamp: light.x,
            swings: 0.0,
            aim: light.extend(90.0),
            boss: 0.0,
            pawn: [stand(chosen); 2],
            steps: 1.0,
            train: Train::at(
                Node::At(here),
                before.map_or(Node::Edge, |stop| Node::At(*stop)),
            ),
            been,
            leaving: None,
            waited: 0.0,
            is_in_sight: false,
            gone: 0.0,
        }
    }

    /// Everything that moves by itself.
    fn go_on(&mut self, dt: f32, canvas: Vec2, strip: f32) {
        self.seconds += dt;
        if self.leaving.is_none() || self.is_in_sight {
            self.train.go_on(dt);
        }
        let towards = |pace: f32| 1.0 - (-dt * pace).exp();
        let aim = match self.leaving {
            Some(_) => self.train.cars()[0].0,
            None => light_on(self.chosen),
        };
        let is_boss = tint_of(self.chosen) == Tint::Red && self.leaving.is_none();
        let reach = match tint_of(self.chosen) {
            _ if self.back > 0.5 => 190.0,
            Tint::Amber => 122.0,
            _ => 96.0,
        };
        self.aim += (aim.extend(reach) - self.aim) * towards(5.5);
        // It hangs on a cable, so it goes a little too far and comes back.
        // Beside a boss, so that one sees the shadow on the wall.
        let aside = match is_boss {
            true if aim.x < 250.0 => 84.0,
            true => -84.0,
            false => 0.0,
        };
        let column = (aim.x + aside).clamp(paint::LEFT as f32 + 40.0, paint::GAP[0] as f32 - 22.0);
        self.swings += ((column - self.lamp) * 26.0 - self.swings * 8.5) * dt.min(0.05);
        self.lamp += self.swings * dt.min(0.05);
        self.boss += (f32::from(u8::from(is_boss)) - self.boss) * towards(4.0);
        self.steps = (self.steps + dt / 0.34).min(1.0);
        self.gone += dt * 3.0;

        let step = dt / STEPS_BACK;
        let wanted = f32::from(u8::from(self.wants_all && self.leaving.is_none()));
        self.back += (wanted - self.back).clamp(-step, step);
        let middle = match self.leaving {
            Some(_) => {
                // The train, and some of the way that lies ahead of it.
                let (train, ahead) = (self.train.cars()[0].0.x, canvas.x / 5.0);
                train + (at(self.chosen).x as f32 - train).clamp(-ahead, ahead)
            }
            None => framed(self.here, &self.offered, self.chosen, canvas.x),
        };
        let glide = (middle - self.middle) * towards(4.5);
        self.middle += match self.leaving {
            Some(_) => glide.clamp(-GLIDES * dt, GLIDES * dt),
            None => glide,
        };
        self.is_in_sight = (self.middle - middle).abs() < IN_SIGHT;
        if (self.middle - middle).abs() < 0.5 {
            self.middle = middle;
        }
        self.look = look_at(self.middle, ease(self.back), canvas, strip);
    }
}

/// The part of the table around a column, from close by up to all of it from afar.
fn look_at(middle: f32, back: f32, canvas: Vec2, strip: f32) -> Look {
    let whole = paint::SIZE.as_vec2();
    // From afar it is exactly half as large, as long as the canvas is wide enough for that.
    let table = (paint::RIGHT - paint::LEFT) as f32 + 24.0;
    let afar = (table / canvas.x)
        .max(2.0)
        .min((whole.x / canvas.x).max(1.0));
    let scale = 1.0_f32.lerp(afar, back);
    let free = canvas.y - strip;
    let bottom = LOWEST + paint::WALL_ROWS as f32;
    let near_row = bottom - free;
    let far_row = bottom - 122.0 - free / 2.0 * afar;
    let far_middle = (paint::LEFT + paint::RIGHT) as f32 / 2.0;
    let half = canvas.x * scale / 2.0;
    let column = middle.lerp(far_middle, back) - half;
    let first = paint::LEFT as f32 - BESIDE;
    let last = paint::RIGHT as f32 + BESIDE - half * 2.0;
    let column = if first < last {
        column.clamp(first, last)
    } else {
        (first + last) / 2.0
    };
    let corner = Vec2::new(column.max(0.0), near_row.lerp(far_row, back).max(0.0));
    Look {
        corner: if back == 0.0 { corner.round() } else { corner },
        scale,
        canvas,
    }
}

/// Follows what the player does on the page of routes, and lets the train roll once a way is chosen.
pub fn roll_on(
    time: Res<Time<Real>>,
    window: Single<&Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    (screen, opening): (Res<State<Screen>>, Res<Opening>),
    (run, menu): (Res<Run>, Res<Menu>),
    (art, creatures): (Option<Res<Art>>, Res<Creatures>),
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<TableMaterial>>,
    mut table: ResMut<ShownTable>,
    mut painted: Local<Option<Skin>>,
) {
    let dt = time.delta_secs().min(0.1);
    let turned: f32 = wheel.read().map(|turn| turn.y).sum();
    let Some(art) = art else { return };
    if *screen.get() != Screen::Playing {
        table.shown = None;
        return;
    }
    let is_open = menu.kind == Some(MenuKind::Routes);
    if is_open || !opening.is_on() {
        let is_ready = matches!(table.stock, Stock::Ready(_));
        if !is_ready {
            let mut material = materials.iter_mut().next();
            let material = material.as_mut().map(|(_, material)| &mut **material);
            paint_on(
                &mut table,
                is_open,
                (&art, &creatures),
                &mut images,
                material,
            );
        }
    }
    let canvas = canvas_size(window.physical_size()).as_vec2();
    let here = match run.journey {
        Journey::Docked(stop) => Some(stop),
        _ => None,
    };
    // Whoever still looks at the ways when somebody else takes one keeps the page for one more step.
    let has_other_page = menu.is_open() && !(is_open && here.is_none());
    let chosen = run.forks.get(menu.cursor).map(|fork| fork.stop);
    let (is_ready, strip) = (matches!(table.stock, Stock::Ready(_)), table.strip);
    if let (true, None, Some(here), Some(chosen)) = (is_open, &table.shown, here, chosen) {
        table.shown = Some(Shown::new(&run, here, chosen, canvas));
        if *painted != Some(run.skin())
            && let Some(pawn) = paint_pawn(run.skin(), &art, &images)
            && let Some((_, material)) = materials.iter_mut().next()
        {
            material.player = images.add(pawn);
            *painted = Some(run.skin());
        }
    }
    let Some(shown) = &mut table.shown else {
        return;
    };

    if let (true, Some(chosen), None) = (is_open && here.is_some(), chosen, shown.leaving) {
        if shown.chosen != chosen {
            let from = shown.pawn_at();
            shown.pawn = [from, stand(chosen)];
            shown.steps = 0.0;
            shown.chosen = chosen;
        }
        shown.is_asking = menu.asked_at.is_some();
        if keys.just_pressed(KeyCode::Space) {
            shown.wants_all = !shown.wants_all;
        } else if turned != 0.0 {
            shown.wants_all = turned < 0.0;
        }
    } else if shown.leaving.is_none() {
        // The page is gone. Either the train has set off, or there is nothing more to see.
        match run.journey {
            Journey::Leg { to, .. } if shown.offered.contains(&to) && !has_other_page => {
                shown.train.depart(Node::At(shown.here), Node::At(to));
                shown.chosen = to;
                shown.is_asking = false;
                shown.offered = vec![to];
                shown.leaving = Some(0.0);
            }
            _ => {
                table.shown = None;
                return;
            }
        }
    }
    let mut is_leaving = false;
    if let Some(seconds) = &mut shown.leaving {
        // It waits until one sees it.
        if shown.is_in_sight {
            *seconds += dt;
        }
        shown.waited += dt;
        let pressed =
            keys.get_just_pressed().next().is_some() || buttons.get_just_pressed().next().is_some();
        if pressed && shown.waited > KEYS_REST {
            *seconds = seconds.max(PULLS_OUT);
        }
        is_leaving = *seconds >= PULLS_OUT;
        if has_other_page || is_leaving && shown.light <= 0.0 {
            table.shown = None;
            return;
        }
    }
    let step = match is_leaving {
        true => -dt / GOES_OUT,
        false if is_ready => dt / COMES_IN,
        false => 0.0,
    };
    shown.light = (shown.light + step).clamp(0.0, 1.0);
    shown.go_on(dt, canvas, strip);
}

/// Shows all of the table, for a picture.
#[cfg(all(test, feature = "measure"))]
pub fn zoom_out(table: &mut ShownTable) {
    if let Some(shown) = &mut table.shown {
        shown.wants_all = true;
    }
}

impl Shown {
    fn pawn_at(&self) -> Vec2 {
        self.pawn[0].lerp(self.pawn[1], ease(self.steps))
    }

    fn table(&self, run: &Run, ready: &Ready) -> Table {
        let mut table = Table::default();
        let t = self.seconds;
        let atlas = &ready.atlas;
        let ceiling = ease(self.back);
        let swing = (t * 0.9).sin() * 1.3 - (self.swings * 0.035).clamp(-9.0, 9.0)
            + if self.train.is_riding() {
                (t * 5.1).sin() * 0.9
            } else {
                0.0
            };
        let Look {
            corner,
            scale,
            canvas,
        } = self.look;
        table.view = corner.extend(scale).extend(t);
        table.canvas = canvas.extend(1.0 - ease(self.light)).extend(ceiling);
        let is_last = self.chosen == Stop::Station;
        let dimmed = 1.0 - self.boss * 0.38 - if is_last { 0.5 } else { 0.0 };
        let flickers = 0.985 + 0.015 * (t * 13.0).sin() * (t * 3.1).sin();
        let from_afar = 1.0 - ceiling * 0.6;
        let power = 1.8 * dimmed.max(0.4) * flickers * from_afar;
        table.lamp = Vec4::new(self.lamp + swing, 190.0, self.lamp_up(), power);
        table.aim = (self.aim + Vec3::X * swing * 1.6).extend(0.0);
        table.tint = Vec4::new(1.0, 0.73, 0.43, 0.0);

        // The plant breathes, and more so while the question stands whether to go there.
        let beats = 0.5 + 0.5 * (t * if self.is_asking { 5.0 } else { 1.7 }).sin();
        let is_ahead = self.offered.contains(&Stop::Station);
        let mut plant = 0.60 + 0.10 * beats;
        plant += if is_ahead { 0.25 } else { 0.0 };
        plant += if is_last { 0.20 } else { 0.0 };
        plant += if self.is_asking { 0.25 * beats } else { 0.0 };
        let right = corner.x + canvas.x * scale;
        let hidden = ((paint::GAP[0] as f32 + 60.0 - right) / 160.0).clamp(0.0, 1.0);
        table.plant = Vec4::new(paint::GAP[0] as f32, hidden, self.train.speed.abs(), 0.0);
        let red = if tint_of(self.chosen) == Tint::Red {
            0.5 + 0.7 * self.boss
        } else {
            0.5
        };
        // In the order of `Shines`.
        table.shines = [
            Vec4::new(0.0, 1.0, red, plant),
            Vec4::new(1.0, 1.05, 1.1, 0.55),
        ];
        let near = |land: Land| {
            let is_near = |stop: &Stop| stop.land() == land && *stop != Stop::Station;
            if is_near(&self.chosen) {
                1.0_f32
            } else if is_near(&self.here) || self.offered.iter().any(is_near) {
                0.7
            } else {
                0.18
            }
        };
        for land in Land::ALL {
            let index = is_in(land);
            table.lands[index / 4][index % 4] = near(land).lerp(0.75, ceiling);
        }
        table.lands[1][2] = 1.0;

        self.set_pieces(&mut table, run, ready, swing);
        self.set_lamps(&mut table, run, ready, plant);
        self.light_tracks(&mut table);
        if let Some(boss) = paint::boss_at(self.chosen).filter(|_| self.boss > 0.01) {
            let index = BossKind::ALL
                .iter()
                .position(|it| Some(*it) == boss_kind(self.chosen));
            let cell = atlas.cell(Piece::Boss(index.unwrap_or_default()));
            let size = Vec2::new(cell.size.x as f32, cell.foot.y as f32 - 3.0);
            let larger = 2.4;
            let corner = Vec2::new(
                boss.x - 8.0 - size.x * larger / 2.0,
                118.0 - size.y * larger,
            );
            table.shadow = corner.extend(larger).extend(self.boss * 0.92);
            table.shadow_cell =
                Vec4::new(cell.corner.x as f32, cell.corner.y as f32, size.x, size.y);
        }
        let gate = at(Stop::Station).as_vec2();
        let mut steam = vec![
            (gate + Vec2::new(44.0, -140.0)).extend(74.0).extend(25.0),
            (gate + Vec2::new(-6.0, -127.0)).extend(74.0).extend(17.0),
        ];
        steam.extend(ready.heights.smokes().map(|at| at.extend(46.0).extend(5.0)));
        steam.truncate(STEAM - 1);
        let (engine, way) = self.train.cars()[0];
        let aside = way.normalize_or(Vec2::X) * 7.0;
        let height = ready.heights.at(engine) + 12.0;
        let (high, wide) = if self.train.is_riding() {
            (34.0, 5.0)
        } else {
            (18.0, 3.0)
        };
        let chimney = engine - Vec2::new(aside.x, aside.y + height);
        steam.push(chimney.extend(high).extend(wide));
        for (to, from) in table.steam.iter_mut().zip(steam) {
            *to = from;
        }
        table.count.w = self.gone;
        table
    }

    fn set_pieces(&self, table: &mut Table, run: &Run, ready: &Ready, swing: f32) {
        let atlas = &ready.atlas;
        let mut pieces: Vec<(Vec2, f32, Cell, bool)> = Vec::new();
        let mut blocks: Vec<Vec4> = Vec::new();
        let rises = ease(self.seconds * 2.4);
        for stop in self.offered.iter().filter(|stop| **stop != Stop::Station) {
            let there = signal_at(*stop);
            let height = ready.heights.at(there) - 14.0 * (1.0 - rises);
            let cell = atlas.cell(Piece::Signal(tint_of(*stop) as usize));
            pieces.push((there, height, cell, false));
        }
        for (index, (there, way)) in self.train.cars().into_iter().enumerate() {
            let is_on_the_table =
                there.x > paint::LEFT as f32 + 8.0 && there.x < at(Stop::Station).x as f32 + 20.0;
            if !is_on_the_table {
                continue;
            }
            let heading = paint::heading_of(way);
            let piece = if index == 0 {
                Piece::Engine(heading)
            } else {
                Piece::Coach(heading)
            };
            let height = self.rails_at(there, ready) + 0.6;
            pieces.push((there, height, atlas.cell(piece), false));
            blocks.push(there.extend(7.0).extend(height + 8.0));
        }
        for (index, kind) in BossKind::ALL.into_iter().enumerate() {
            let Some(there) = den_of(kind).and_then(paint::boss_at) else {
                continue;
            };
            let is_beaten = run.bosses_beaten.contains(&kind);
            let piece = if is_beaten {
                Piece::Fallen(index)
            } else {
                Piece::Boss(index)
            };
            let height = ready.heights.at(there);
            pieces.push((there, height, atlas.cell(piece), false));
        }
        let gate = at(Stop::Station).as_vec2();
        let pose = (self.lowered() * (paint::BRIDGE_POSES - 1) as f32).round() as usize;
        let bridge = atlas.cell(Piece::Bridge(pose));
        pieces.push((gate + Vec2::new(-72.0, -3.5), 5.5, bridge, false));
        if self.leaving.is_none() {
            let there = self.pawn_at();
            let lift = (ease(self.steps) * std::f32::consts::PI).sin() * 26.0;
            let height = ready.heights.at(there) + lift;
            let cell = Cell {
                corner: IVec2::ZERO,
                size: paint::PAWN.as_ivec2(),
                foot: paint::PAWN_FOOT,
            };
            pieces.push((there, height, cell, true));
            blocks.push(there.extend(5.0).extend(height + 20.0));
        }
        pieces.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let lamp = Vec2::new(self.lamp + swing, 190.0);
        pieces.push((lamp, self.lamp_up() + 2.0, atlas.cell(Piece::Lamp), false));
        let Look {
            corner,
            scale,
            canvas,
        } = self.look;
        let in_sight = pieces.into_iter().filter(|(there, _, cell, _)| {
            let size = cell.size.x as f32;
            cell.size.x > 0
                && there.x + size > corner.x
                && there.x - size < corner.x + canvas.x * scale
        });
        let mut count = 0;
        for (sprite, (there, height, cell, is_pawn)) in table.sprites.iter_mut().zip(in_sight) {
            let foot = Vec2::new(there.x, there.y - height + paint::WALL_ROWS as f32);
            let first = (foot.floor() - cell.foot.as_vec2()).extend(cell.size.x as f32);
            *sprite = Sprite {
                at: first.extend(cell.size.y as f32),
                cell: cell
                    .corner
                    .as_vec2()
                    .extend(height)
                    .extend(f32::from(u8::from(is_pawn))),
            };
            count += 1;
        }
        debug_assert!(count < SPRITES, "one more piece would not show");
        table.count.y = count as f32;
        table.count.z = blocks.len().min(BLOCKS) as f32;
        for (to, from) in table.blocks.iter_mut().zip(blocks) {
            *to = from;
        }
    }

    fn lamp_up(&self) -> f32 {
        LAMP_UP[0] + LAMP_UP[1] * ease(self.back)
    }

    /// How high the rails are. Over the gap they lie on the bridge.
    fn rails_at(&self, there: Vec2, ready: &Ready) -> f32 {
        let gap = paint::GAP[0] as f32 - 6.0..paint::GAP[1] as f32 + 8.0;
        match gap.contains(&there.x) {
            true => 7.0,
            false => ready.heights.at(there),
        }
    }

    /// The bridge comes down once the plant lies ahead.
    fn lowered(&self) -> f32 {
        match self.offered.contains(&Stop::Station) {
            true => ease((self.seconds - 0.3) / 1.2),
            false => 0.0,
        }
    }

    fn set_lamps(&self, table: &mut Table, run: &Run, ready: &Ready, plant: f32) {
        let t = self.seconds;
        let height = |there: Vec2| ready.heights.at(there);
        let ceiling = ease(self.back);
        let rises = ease(self.seconds * 2.4);
        let gate = at(Stop::Station).as_vec2();
        let from_gate = |x: f32, y: f32, z: f32| (gate + Vec2::new(x, y)).extend(z);
        let mut lamps = vec![
            Lamp::new(from_gate(-6.0, 12.0, 13.0), BLUE, 100.0, 1.5 * plant)
                .halo(30.0, 0.22 * plant)
                .casts(),
            Lamp::new(from_gate(48.0, -51.0, 104.0), BLUE, 120.0, 1.5 * plant)
                .halo(62.0, 0.42 * plant),
            Lamp::new(from_gate(-5.0, -63.0, 78.0), BLUE, 84.0, 1.2 * plant)
                .halo(44.0, 0.36 * plant),
            Lamp::new(from_gate(52.0, 23.0, 26.0), BLUE, 84.0, 1.1 * plant),
        ];
        if self.chosen == Stop::Station {
            lamps.push(Lamp::new(
                from_gate(2.0, 39.0, 60.0),
                [0.55, 0.78, 1.0],
                150.0,
                0.55,
            ));
        }
        if self.is_asking {
            // Nobody should press again without having seen this.
            let beats = 0.5 + 0.5 * (t * 5.0).sin();
            let red = Lamp::new(from_gate(-14.0, 26.0, 22.0), RED, 150.0, 1.5 + 2.2 * beats);
            lamps.push(red.halo(60.0, 0.35 * beats));
        }
        if self.lowered() < 0.98 {
            lamps.push(Lamp::new(from_gate(-75.0, -11.0, 24.0), RED, 40.0, 0.8).halo(10.0, 0.6));
        }
        for stop in self.offered.iter().filter(|stop| **stop != Stop::Station) {
            let light = tint_of(*stop).light();
            let there = signal_at(*stop);
            let up = height(there);
            lamps.push(
                Lamp::new(there.extend(up + 14.0), light, 13.0, rises).halo(15.0, 0.75 * rises),
            );
            if *stop != self.chosen {
                let there = at(*stop).as_vec2() + Vec2::new(3.0, 5.0);
                lamps.push(Lamp::new(
                    there.extend(up + 30.0),
                    light,
                    74.0,
                    1.75 * rises,
                ));
            }
        }
        for (index, (there, way)) in self.train.cars().into_iter().enumerate() {
            let up = self.rails_at(there, ready);
            let ahead = way.normalize_or(Vec2::X);
            if index == 0 {
                let near = (there + ahead * 15.0).extend(up + 5.0);
                let far = (there + ahead * 36.0).extend(up + 6.0);
                lamps.push(Lamp::new(near, WHITE, 34.0, 2.2).halo(10.0, 0.8));
                lamps.push(Lamp::new(far, WHITE, 42.0, 1.2));
            } else {
                let window = (there + Vec2::Y * 5.0).extend(up + 7.0);
                lamps.push(Lamp::new(window, WARM, 34.0, 1.7));
            }
        }
        if self.leaving.is_none() {
            let there = self.pawn_at();
            let face = (there + Vec2::new(2.0, 9.0)).extend(height(there) + 12.0);
            lamps.push(Lamp::new(face, [1.0, 0.86, 0.5], 26.0, 0.9));
        }
        // Each boss has a soft light on its shape and red at its feet. The marked one has more of both.
        for kind in BossKind::ALL {
            let Some(den) = den_of(kind).filter(|_| !run.bosses_beaten.contains(&kind)) else {
                continue;
            };
            let Some(boss) = paint::boss_at(den) else {
                continue;
            };
            let up = height(boss);
            let place = at(den).as_vec2() + Vec2::new(6.0, -2.0);
            let is_marked = den == self.chosen && self.leaving.is_none();
            let share = if is_marked { self.boss } else { 0.0 };
            let soft = 1.5 * 1.0_f32.lerp(0.8, ceiling) * (1.0 - share);
            let shape = (boss + Vec2::new(8.0, 12.0)).extend(up + 24.0);
            lamps.push(Lamp::new(shape, light_of(kind), 40.0, soft));
            let flickers = 0.9 + 0.1 * (t * 7.0).sin();
            let foot = Lamp::new(
                place.extend(up + 8.0),
                RED,
                34.0_f32.lerp(92.0, share),
                0.7_f32.lerp(3.0 * flickers, share),
            );
            lamps.push(match share > 0.05 {
                true => foot.halo(34.0 * share, 0.5 * share).casts(),
                false => foot,
            });
            if share > 0.05 {
                let shape = (boss + Vec2::new(6.0, 15.0)).extend(up + 26.0);
                lamps.push(Lamp::new(shape, [1.0, 0.56, 0.36], 58.0, 2.6 * share));
            }
        }
        let Look {
            corner,
            scale,
            canvas,
        } = self.look;
        let in_sight = lamps.into_iter().filter(|lamp| {
            let reach = lamp.place.w.max(lamp.halo.x);
            lamp.color.w > 0.01
                && lamp.place.x + reach > corner.x
                && lamp.place.x - reach < corner.x + canvas.x * scale
        });
        let mut count = 0;
        for (to, from) in table.lamps.iter_mut().zip(in_sight) {
            *to = from;
            count += 1;
        }
        debug_assert!(count < LAMPS, "one more lamp would not shine");
        table.count.x = count as f32;
    }

    /// Softly where the train has been, brightly to every way on, and running to the marked one.
    fn light_tracks(&self, table: &mut Table) {
        for track in &self.been {
            table.tracks[*track] = Vec4::new(-1.0, 1.0, 0.0, 0.0);
        }
        let ways = |stop: Stop| LINE.way(Node::At(self.here), Node::At(stop));
        for stop in &self.offered {
            for leg in ways(*stop) {
                let track = &mut table.tracks[leg.track];
                // An ordinary way keeps its colour where the one to a boss goes along with it.
                if track.x <= 0.0 || tint_of(*stop) == Tint::Amber {
                    *track = Vec4::new(0.5, 1.0, 0.0, tint_of(*stop) as u8 as f32);
                }
            }
        }
        let mut gone = 0.0;
        for leg in ways(self.chosen) {
            let long = LINE.tracks[leg.track].length();
            let (way, from) = if leg.forward {
                (1.0, gone)
            } else {
                (-1.0, gone + long)
            };
            table.tracks[leg.track] = Vec4::new(1.0, way, from, tint_of(self.chosen) as u8 as f32);
            gone += long;
        }
    }
}

/// The stop where a boss lives.
fn den_of(kind: BossKind) -> Option<Stop> {
    Stop::ALL
        .into_iter()
        .find(|stop| boss_kind(*stop) == Some(kind))
}

/// What shines on its shape while it is not marked, in a colour of its own.
fn light_of(kind: BossKind) -> [f32; 3] {
    match kind {
        BossKind::Foundry => [1.0, 0.56, 0.30],
        BossKind::Sawmill => [1.0, 0.80, 0.66],
        BossKind::Observatory => [1.0, 0.88, 0.58],
        BossKind::Breakwater => [0.62, 0.86, 1.0],
        BossKind::Flooded => [0.50, 0.92, 0.86],
        BossKind::Skyline => [1.0, 0.84, 0.50],
        BossKind::Crevasse => [0.56, 0.80, 1.0],
        BossKind::Vault => [0.62, 1.0, 0.82],
    }
}

/// Where the signal of a place stands.
pub fn signal_at(stop: Stop) -> Vec2 {
    at(stop).as_vec2() + Vec2::new(-15.0, 4.0)
}

/// The figures that no sign should cover: the player at the marked place, and the bosses.
pub fn figures(look: Look, chosen: Stop) -> Vec<Rect> {
    let bosses = Stop::ALL.into_iter().filter_map(paint::boss_at);
    let sizes = [Vec2::new(18.0, 30.0), Vec2::new(30.0, 48.0)];
    let all = std::iter::once((stand(chosen), sizes[0])).chain(bosses.map(|it| (it, sizes[1])));
    all.map(|(foot, size)| {
        let corner = foot - Vec2::new(size.x / 2.0, size.y);
        Rect::from_corners(look.on_canvas(corner), look.on_canvas(corner + size))
    })
    .collect()
}

fn light_up(
    table: Res<ShownTable>,
    run: Res<Run>,
    mut board: Single<(&mut Transform, &MeshMaterial2d<TableMaterial>), With<Board>>,
    mut materials: ResMut<Assets<TableMaterial>>,
) {
    let (transform, material) = &mut *board;
    let place = match &table.shown {
        Some(shown) => Transform::from_scale(shown.look.canvas.extend(1.0)),
        None => Transform::from_xyz(0.0, 0.0, -1.0),
    };
    transform.set_if_neq(place);
    let Some(shown) = &table.shown else { return };
    let Some(mut material) = materials.get_mut(&material.0) else {
        return;
    };
    material.table = match &table.stock {
        Stock::Ready(ready) => shown.table(&run, ready),
        // It is dark until there is something to see.
        _ => Table::default(),
    };
}

/// Whether a place lies in the front half of the table, where a sign fits better below it.
pub fn is_in_front(stop: Stop) -> bool {
    at(stop).y > BORDER
}

/// Puts the table and its page into a game that has no window, for a test that asks what is on it.
#[cfg(test)]
pub fn set_up(app: &mut App) {
    use bevy::ecs::system::RunSystemOnce;

    app.init_resource::<ShownTable>()
        .init_resource::<UiScale>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<TableMaterial>>()
        .init_resource::<Assets<bevy::text::Font>>()
        .add_message::<MouseWheel>()
        .add_systems(
            Update,
            (roll_on, crate::hud::routes::show)
                .chain()
                .after(crate::steps::run_steps),
        );
    let world = app.world_mut();
    world.spawn((Window::default(), PrimaryWindow));
    world.run_system_once(spawn_board).unwrap();
    world.run_system_once(crate::hud::load_font).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marked_way_is_in_the_picture_however_far_the_ways_lie_apart() {
        for wide in [430.0, 480.0, 576.0, 640.0, 860.0] {
            for here in Stop::ALL.into_iter().filter(|it| *it != Stop::Station) {
                for a in Stop::ALL {
                    for b in [Stop::Timber, Stop::Vault, Stop::Station] {
                        let middle = framed(here, &[a, b], a, wide);
                        let canvas = Vec2::new(wide, 360.0);
                        let look = look_at(middle, 0.0, canvas, 78.0);
                        let place = look.on_canvas(at(a).as_vec2());
                        let is_seen = (30.0..wide - 30.0).contains(&place.x)
                            && (20.0..282.0).contains(&place.y);
                        assert!(is_seen, "{a:?} from {here:?} at {place} of {wide}");
                    }
                }
            }
        }
    }
}
