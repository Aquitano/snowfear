//! Counts what the game costs. It is the whole game with everything that is drawn, only without a
//! window, played in the same way each time.
//!
//! It counts the processor time of its threads and not the clock on the wall, plays each scene a few
//! times and keeps the smallest number for each frame. So other programs hardly disturb it. No graphics
//! card takes part either: what is drawn is made ready and handed over, and then nothing is done with it.
//!
//!     cargo test --profile measure --features measure costs_of -- --ignored --nocapture
//!
//! `SCENES=ride,fight` takes only those, and `TIMES=1` plays each one once. `SPLIT=1` also says which
//! schedules and systems the time goes to, and `SPLIT=200` names so many of them. That takes time itself,
//! so the totals only count without it.
//!
//! With `CARD=1` the graphics card draws. A driver that draws on the processor instead takes many times as
//! long, so that is an error, unless `SOFTWARE=1` asks for it. Then the last column says what the shaders cost.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashSet},
    fmt::Write as _,
    fs,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Instant,
};

use bevy::{
    camera::RenderTarget,
    ecs::query::Allow,
    input::InputSystems,
    log::LogPlugin,
    render::{
        RenderPlugin,
        render_resource::TextureFormat,
        renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice, RenderInstance, RenderQueue},
        settings::RenderCreation,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    sprite::Anchor,
    tasks::block_on,
    winit::WinitPlugin,
};

mod film;

use super::*;
use crate::{
    art::Look,
    eyes::{Gaze, in_space},
    hud::pointer::read_pointer,
    turns::Away,
    upgrades::Upgrade,
};

/// Processor time of the threads of this process, in microseconds.
#[derive(Clone, Copy, Default, Debug)]
struct Spent {
    /// The thread that plays the steps.
    main: f64,
    /// Everything else of the game: drawing, and the pools of threads.
    others: f64,
    /// The threads that stand in for the graphics card.
    card: f64,
}

impl Spent {
    /// Only Linux says it for each thread.
    fn now() -> Self {
        let mut spent = Self::default();
        if !cfg!(target_os = "linux") {
            return spent;
        }
        let me = fs::read_link("/proc/thread-self").unwrap();
        for task in fs::read_dir("/proc/self/task").unwrap().flatten() {
            let read = |file: &str| fs::read_to_string(task.path().join(file)).unwrap_or_default();
            let nanos = read("schedstat");
            let nanos: f64 = nanos.split(' ').next().unwrap().parse().unwrap_or(0.0);
            let name = read("comm");
            let place = match () {
                () if task.file_name() == me.file_name().unwrap() => &mut spent.main,
                () if name.starts_with("llvmpipe") => &mut spent.card,
                () => &mut spent.others,
            };
            *place += nanos / 1000.0;
        }
        spent
    }

    fn since(self, before: Self) -> Self {
        Self {
            main: self.main - before.main,
            others: self.others - before.others,
            card: self.card - before.card,
        }
    }

    fn game(self) -> f64 {
        self.main + self.others
    }
}

#[derive(Default)]
struct Watch {
    frames: Vec<Spent>,
    walls: Vec<f64>,
    /// What each frame has been spent on, if the spans of Bevy are in.
    splits: Vec<BTreeMap<&'static str, f64>>,
    /// How many materials Bevy has to make for each frame.
    materials: Vec<usize>,
    /// What each material of the last frame looks like.
    looks: HashSet<String>,
    /// What happens from which frame on.
    notes: Vec<(usize, &'static str)>,
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
    /// Each frame waits until it is due, like in front of a screen.
    static PACED: Cell<bool> = const { Cell::new(false) };
    /// What the pictures are called, and the frames that are kept.
    static ALBUM: RefCell<Option<(String, Vec<usize>)>> = const { RefCell::new(None) };
}

/// The picture that stands in for the window.
#[derive(Resource)]
struct Screenful(Handle<Image>);

fn give_it_a_screen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window>,
    mut cameras: Query<(&Camera, &mut RenderTarget)>,
) {
    let size = window.physical_size();
    let screen = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    let screen = images.add(screen);
    for (_, mut target) in cameras.iter_mut().filter(|(camera, _)| camera.order == 0) {
        *target = RenderTarget::Image(screen.clone().into());
    }
    commands.insert_resource(Screenful(screen));
}

fn take_picture(app: &mut App, name: String) {
    let screen = app.world().resource::<Screenful>().0.clone();
    let save = move |shot: On<ScreenshotCaptured>| {
        let (size, pixels) = (shot.image.size(), shot.image.data.as_ref().unwrap());
        let mut file = format!("P6 {} {} 255\n", size.x, size.y).into_bytes();
        let (pixels, _) = pixels.as_chunks::<4>();
        file.extend(
            pixels
                .iter()
                .flat_map(|[red, green, blue, _]| [*red, *green, *blue]),
        );
        let folder = from_env("PICTURES").unwrap();
        fs::write(format!("{folder}/{name}.ppm"), file).unwrap();
        UNSAVED.fetch_sub(1, Ordering::Relaxed);
    };
    UNSAVED.fetch_add(1, Ordering::Relaxed);
    app.world_mut()
        .spawn(Screenshot::image(screen))
        .observe(save);
}

/// Pictures that the graphics card has not handed over yet.
static UNSAVED: AtomicUsize = AtomicUsize::new(0);

impl std::ops::Drop for Game {
    /// A picture arrives some frames after it is taken, so the last ones would be lost.
    fn drop(&mut self) {
        // An empty game that only keeps the place of another one has no screen.
        let has_screen = self.0.world().contains_resource::<Screenful>();
        if !has_screen || std::thread::panicking() {
            return;
        }
        let begun = Instant::now();
        while UNSAVED.load(Ordering::Relaxed) > 0 {
            assert!(begun.elapsed().as_secs() < 60, "pictures are missing");
            self.0.update();
        }
    }
}

/// One frame of the game. It counts if somebody is watching.
pub fn update(app: &mut App) {
    let frame = WATCH.with_borrow(|watch| watch.as_ref().map(|watch| watch.frames.len()));
    let Some(frame) = frame else {
        app.update();
        return;
    };
    ALBUM.with_borrow(|album| {
        if let Some((name, _)) = album.as_ref().filter(|(_, at)| at.contains(&frame)) {
            take_picture(app, format!("{name}-{frame}"));
        }
    });
    SPLIT.lock().unwrap().clear();
    let before = Spent::now();
    let begun = Instant::now();
    app.update();
    let wall = begun.elapsed().as_secs_f64() * 1e6;
    if PACED.get() {
        std::thread::sleep(Duration::from_secs_f32(FRAME).saturating_sub(begun.elapsed()));
    }
    let spent = Spent::now().since(before);
    let split = std::mem::take(&mut *SPLIT.lock().unwrap());
    // Bevy makes one for each sprite that differs in any of this, and forgets it when nobody has it.
    let world = app.world_mut();
    let mut sprites = world.query::<(&Sprite, &Anchor)>();
    let looks: HashSet<String> = sprites
        .iter(world)
        .map(|(sprite, anchor)| format!("{sprite:?} {anchor:?}"))
        .collect();
    WATCH.with_borrow_mut(|watch| {
        let watch = watch.as_mut().unwrap();
        watch.materials.push(looks.difference(&watch.looks).count());
        watch.looks = looks;
        watch.frames.push(spent);
        watch.walls.push(wall);
        watch.splits.push(split);
    });
}

static SPLIT: Mutex<BTreeMap<&'static str, f64>> = Mutex::new(BTreeMap::new());

/// Adds up the spans that Bevy opens around each schedule and each system.
struct Spans(Mutex<Vec<&'static str>>);

thread_local! {
    static OPEN: RefCell<Vec<(u64, f64, f64)>> = const { RefCell::new(Vec::new()) };
}

/// Processor time of this thread, in microseconds.
#[cfg(target_os = "linux")]
fn of_this_thread() -> f64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: it only writes to `time`.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut time) };
    time.tv_sec as f64 * 1e6 + time.tv_nsec as f64 / 1000.0
}

#[cfg(not(target_os = "linux"))]
fn of_this_thread() -> f64 {
    0.0
}

impl tracing::Subscriber for Spans {
    fn enabled(&self, about: &tracing::Metadata<'_>) -> bool {
        about.is_span() && ["schedule", "system", "system_commands"].contains(&about.name())
    }

    fn new_span(&self, span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        struct Name(String);
        impl tracing::field::Visit for Name {
            fn record_debug(&mut self, _: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                write!(self.0, "{value:?}").unwrap();
            }
        }
        let mut name = Name(match span.metadata().name() {
            "schedule" => "# ".into(),
            "system" => String::new(),
            _ => "commands of ".into(),
        });
        span.record(&mut name);
        let name = name.0.replace('"', "");
        let mut names = self.0.lock().unwrap();
        let index = names.iter().position(|it| *it == name).unwrap_or_else(|| {
            names.push(name.leak());
            names.len() - 1
        });
        tracing::span::Id::from_u64(index as u64 + 1)
    }

    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}

    fn event(&self, _: &tracing::Event<'_>) {}

    fn enter(&self, span: &tracing::span::Id) {
        OPEN.with_borrow_mut(|open| open.push((span.into_u64(), of_this_thread(), 0.0)));
    }

    fn exit(&self, _: &tracing::span::Id) {
        let Some((id, begun, inside)) = OPEN.with_borrow_mut(Vec::pop) else {
            return;
        };
        let whole = of_this_thread() - begun;
        OPEN.with_borrow_mut(|open| {
            if let Some((.., inside)) = open.last_mut() {
                *inside += whole;
            }
        });
        let name = self.0.lock().unwrap()[id as usize - 1];
        // A schedule counts with everything in it, and a system without what it runs itself.
        let own = if name.starts_with('#') {
            whole
        } else {
            whole - inside
        };
        *SPLIT.lock().unwrap().entry(name).or_default() += own;
    }
}

#[derive(Resource, Default)]
struct Taps(ButtonInput<KeyCode>, ButtonInput<MouseButton>);

/// Bevy forgets at the start of a frame what has just been pressed, but here it comes from the test and
/// not from the window.
fn save_taps(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut taps: ResMut<Taps>,
) {
    *taps = Taps(keys.clone(), buttons.clone());
}

fn put_taps_back(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    taps: Res<Taps>,
) {
    (*keys, *buttons) = (taps.0.clone(), taps.1.clone());
}

/// Takes everything that a usual graphics card takes, and does nothing with it.
fn no_card() -> RenderCreation {
    let features = wgpu::Features::TEXTURE_BINDING_ARRAY
        | wgpu::Features::BUFFER_BINDING_ARRAY
        | wgpu::Features::STORAGE_RESOURCE_BINDING_ARRAY
        | wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING
        | wgpu::Features::PARTIALLY_BOUND_BINDING_ARRAY
        | wgpu::Features::MULTI_DRAW_INDIRECT_COUNT
        | wgpu::Features::INDIRECT_FIRST_INSTANCE
        | wgpu::Features::DEPTH_CLIP_CONTROL
        | wgpu::Features::IMMEDIATES;
    let limits = wgpu::Limits {
        max_bind_groups: 8,
        max_sampled_textures_per_shader_stage: 500_000,
        max_samplers_per_shader_stage: 2048,
        max_storage_buffers_per_shader_stage: 500_000,
        max_storage_textures_per_shader_stage: 500_000,
        max_binding_array_elements_per_shader_stage: 500_000,
        max_binding_array_sampler_elements_per_shader_stage: 2048,
        max_storage_buffer_binding_size: 2 << 30,
        max_buffer_size: 4 << 30,
        max_inter_stage_shader_variables: 31,
        min_storage_buffer_offset_alignment: 32,
        max_immediate_size: 128,
        ..default()
    };
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::NOOP,
        flags: wgpu::InstanceFlags::empty(),
        memory_budget_thresholds: default(),
        display: None,
        backend_options: wgpu::BackendOptions {
            noop: wgpu::NoopBackendOptions {
                enable: true,
                features: Some(features),
                limits: Some(limits),
                device_type: Some(wgpu::DeviceType::DiscreteGpu),
                ..default()
            },
            ..default()
        },
    });
    let options = wgpu::RequestAdapterOptions::default();
    let adapter = block_on(instance.request_adapter(&options)).unwrap();
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: features,
        required_limits: adapter.limits(),
        ..default()
    }))
    .unwrap();
    RenderCreation::manual(
        RenderDevice::from(device),
        RenderQueue::new(queue),
        RenderAdapterInfo::new(adapter.get_info()),
        RenderAdapter::new(adapter),
        RenderInstance::new(instance),
    )
}

impl Game {
    /// Everything but the window.
    fn whole() -> Self {
        let mut app = App::new();
        let mut engine = crate::engine()
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>();
        let has_a_card = from_env("CARD").is_some();
        if !has_a_card {
            engine = engine.set(RenderPlugin {
                render_creation: no_card(),
                ..default()
            });
        }
        app.add_plugins(engine);
        if let Some(size) = from_env("SIZE") {
            let (width, height) = size.split_once('x').unwrap();
            let mut windows = app.world_mut().query::<&mut Window>();
            let mut window = windows.single_mut(app.world_mut()).unwrap();
            let (width, height) = (width.parse().unwrap(), height.parse().unwrap());
            window.resolution.set(width, height);
        }
        if has_a_card {
            app.add_systems(Startup, give_it_a_screen);
        }
        crate::lay_out_frames(&mut app);
        let frame = Duration::from_secs_f32(FRAME);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(frame))
            .init_resource::<Taps>()
            .add_systems(
                PreUpdate,
                (
                    save_taps.before(InputSystems),
                    put_taps_back.after(InputSystems).before(read_pointer),
                ),
            );
        while app.plugins_state() == bevy::app::PluginsState::Adding {
            bevy::tasks::tick_global_task_pools_on_main_thread();
        }
        app.finish();
        if has_a_card && from_env("SOFTWARE").is_none() {
            let card = app.world().resource::<RenderAdapterInfo>();
            assert!(
                card.device_type != wgpu::DeviceType::Cpu,
                "{} draws on the processor. Find out why the graphics card is not there, or ask for it with SOFTWARE=1. \
                 On a Linux machine without a screen, NVIDIA needs a Vulkan ICD file that names libEGL_nvidia.so.0.",
                card.name
            );
        }
        app.cleanup();
        let mut game = Self::at_the_title_of(app);
        game.run().rng.seed(7);
        game
    }

    /// Late in a round, with every car in use and enough of everything.
    fn whole_and_late(players: usize) -> Self {
        let mut game = Self::whole().and_so_many(players);
        game.run().rng.seed(7);
        game.tap(KeyCode::Digit2);
        game.wait_until(20.0, |game| game.is_in_control());
        let mut run = game.run();
        run.trips = 8;
        run.rival = Rival::new(run.legacy).resting();
        run.for_each(|run| {
            run.me.assign(Item::Gun(Gun::Scattergun), 0);
            run.me.hand = 0;
        });
        game.win_cars(CARS);
        game.0.insert_resource(Chance(fastrand::Rng::with_seed(7)));
        game.keep_going();
        if from_env("EYES").is_some() {
            game.tap(KeyCode::KeyV);
        }
        game
    }

    /// Nobody dies, no card comes up and nothing runs out.
    fn keep_going(&mut self) {
        let mut run = self.run();
        run.fire.fuel = 90.0;
        run.for_each(|run| {
            run.me.rounds = 500;
            run.me.lessons = 0;
            run.me.warmth = run.max_warmth();
        });
    }

    fn go_on(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME) as usize {
            self.keep_going();
            self.frame();
        }
    }

    fn go_on_until(&mut self, seconds: f32, is_so: impl Fn(&mut Self) -> bool) {
        self.wait_until(seconds, |game| {
            game.keep_going();
            is_so(game)
        });
    }

    /// Holds the key on it until it is done.
    fn work_until(&mut self, at: Vec2, seconds: f32, is_so: impl Fn(&mut Self) -> bool) {
        self.aim(at);
        self.frame();
        self.keys().press(KeyCode::KeyE);
        self.go_on_until(seconds, is_so);
        self.keys().release(KeyCode::KeyE);
    }

    fn with_art(&mut self, does: impl FnOnce(&mut Commands, &Art)) {
        let world = self.0.world_mut();
        world.resource_scope(|world, art: Mut<Art>| does(&mut world.commands(), &art));
        world.flush();
    }

    fn drive_to(&mut self, stop: Stop, left: f32) {
        self.run().journey = Journey::Leg { to: stop, left };
    }

    /// Everybody outside at a large stop, with a crowd that does not get smaller.
    fn measure_fight(&mut self, seconds: f32) {
        let world = self.0.world_mut();
        let ground = world.resource::<Ground>();
        let near = |middle: Vec2, from: f32, to: f32| -> Vec<Vec2> {
            let all = (0..40 * 60).map(|at| Vec2::new((at % 40) as f32, (at / 40) as f32 - 20.0));
            let all = all.map(|at| at + 0.5);
            all.filter(|at| (from..to).contains(&at.distance(middle)))
                .filter(|at| ground.is_open(at.floor().as_ivec2(), false))
                .collect()
        };
        let middle = near(Vec2::new(9.0, 6.0), 0.0, 9.0)[0];
        let places = near(middle, 0.0, 3.0);
        let around = near(middle, 3.5, 7.0);
        let mut players = world.query_filtered::<(&mut Player, &mut Pos), Allow<Away>>();
        for (index, (mut player, mut pos)) in players.iter_mut(world).enumerate() {
            player.aboard = false;
            *pos = Pos::at(places[index * 3 % places.len()], 0.0);
        }
        let breeds = [Breed::Walker, Breed::Crawler, Breed::Shooter, Breed::Brute];
        let mut spawned = 0;
        for frame in 0..(seconds / FRAME) as usize {
            self.keep_going();
            let world = self.0.world_mut();
            let mut strangers = world.query::<(&Stranger, &Pos)>();
            let there: Vec<Vec2> = strangers
                .iter(world)
                .filter(|(other, _)| !other.aboard && other.can_be_hurt())
                .map(|(_, at)| at.tile)
                .collect();
            for _ in there.len()..8 {
                let at = around[spawned * 7 % around.len()];
                let other = new_stranger(breeds[spawned % 4], false).hunt_at_once();
                spawned += 1;
                world.resource_scope(|world, art: Mut<Art>| {
                    spawn_stranger(&mut world.commands(), &art, at, 0.0, other);
                });
                world.flush();
            }
            for who in 0..self.run().players() {
                self.sit(who);
                let me = self.place();
                let away = |at: &&Vec2| at.distance(me);
                let nearest = there.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
                self.aim(nearest.copied().unwrap_or(middle));
                match (frame + who * 7) % 30 {
                    0 => self.buttons().press(MouseButton::Left),
                    10 => self.buttons().release(MouseButton::Left),
                    _ => {}
                }
                let way = Vec2::from_angle(frame as f32 / 40.0 + who as f32 * 1.6);
                self.walk_towards(way);
            }
            self.sit(0);
            self.frame();
        }
    }
}

fn watch() {
    WATCH.set(Some(Watch::default()));
}

/// From the next frame on this happens.
fn note(what: &'static str) {
    WATCH.with_borrow_mut(|watch| {
        let watch = watch.as_mut().unwrap();
        watch.notes.push((watch.frames.len(), what));
    });
}

type Play = fn();

fn fight_at(stop: Stop) {
    let mut game = Game::whole_and_late(4);
    game.drive_to(stop, 5.0);
    game.go_on_until(30.0, |game| game.run().is_docked());
    game.go_on(2.0);
    watch();
    note("the first shots and creatures");
    game.measure_fight(1.0);
    note("the fight goes on");
    game.measure_fight(7.0);
}

/// The boss of the foundry loses a part of its health, and falls.
fn boss_falls() {
    let mut game = Game::whole_and_late(1);
    game.drive_to(Stop::Foundry, 3.0);
    game.go_on_until(30.0, |game| game.run().is_docked());
    let boss = |game: &mut Game, does: fn(&mut Stranger)| {
        let world = game.0.world_mut();
        let mut all = world.query::<(&mut Stranger, &Pos)>();
        let (mut boss, at) = all.iter_mut(world).find(|(it, _)| it.is_boss()).unwrap();
        does(&mut boss);
        at.tile
    };
    let at = boss(&mut game, |_| {});
    game.put(at + Vec2::new(-3.0, 2.0), 0.0, false);
    game.aim(at);
    game.go_on(1.5);
    watch();
    boss(&mut game, |it| it.hurt(60.0, Vec2::ZERO, false, Some(0)));
    game.go_on(1.2);
    boss(&mut game, |it| it.hurt(9999.0, Vec2::X, false, Some(0)));
    game.go_on(3.6);
}

/// The end of the game: somebody walks around the hall and shoots, and neither of the two gives in.
fn custodian() {
    let mut game = Game::whole();
    game.tap(KeyCode::Digit4);
    game.get_to(Stop::Station, 6.);
    for _ in 0..4 {
        game.tap(KeyCode::Digit4);
    }
    game.go_on(1.);
    game.hold(KeyCode::KeyE, 2.8);
    game.press(MouseButton::Right, 0.1);
    if from_env("EYES").is_some() {
        game.tap(KeyCode::KeyV);
    }
    watch();
    // Its three phases, 15 seconds each.
    for (what, share) in [("whole", 0.9), ("half", 0.5), ("last", 0.2)] {
        note(what);
        for frame in 0..900 {
            game.keep_going();
            let world = game.0.world_mut();
            let mut all = world.query::<(&mut Stranger, &Pos)>();
            let boss = all
                .iter_mut(world)
                .find(|(it, _)| it.is_facility_guardian());
            let Some((mut boss, at)) = boss else { return };
            let (whole, at) = (boss.health() / boss.health_share(), at.tile);
            boss.set_health(whole * share);
            game.aim(at);
            match frame % 30 {
                0 => game.buttons().press(MouseButton::Left),
                10 => game.buttons().release(MouseButton::Left),
                _ => {}
            }
            game.walk_towards(Vec2::from_angle(frame as f32 / 70.0));
            game.frame();
        }
    }
}

/// The model on the route table: painted while somebody plays, opened, looked at and left.
fn look_at_the_table(game: &mut Game) {
    watch();
    note("the table is painted beside the play");
    game.go_on(12.0);
    game.drive_to(Stop::Halt, 3.0);
    game.go_on_until(30.0, |game| game.run().is_docked());
    game.go_on(1.0);
    game.run().deal_forks();
    note("it opens");
    let open = |game: &mut Game| {
        game.0
            .world_mut()
            .resource_mut::<Menu>()
            .open(MenuKind::Routes)
    };
    open(game);
    game.go_on(2.0);
    assert_eq!(game.open_page(), Some(MenuKind::Routes));
    note("another way is marked");
    game.tap(KeyCode::KeyD);
    game.tap(KeyCode::KeyA);
    game.go_on(1.0);
    note("all of it");
    game.tap(KeyCode::Space);
    game.go_on(1.0);
    note("the train rolls");
    game.tap(KeyCode::Digit1);
    game.go_on(3.0);
}

const SCENES: [(&str, Play); 23] = [
    ("boss", boss_falls),
    ("death", || {
        let mut game = Game::whole_and_late(1);
        watch();
        game.run().me.tolls[Toll::Strangers as usize] = 80.0;
        game.run().fall(Ending::Killed);
        game.wait(5.0);
    }),
    ("victory", || {
        let mut game = Game::whole_and_late(1);
        watch();
        game.run().ending = Some(Ending::TookTheCore);
        game.wait(5.0);
    }),
    ("reactor", || {
        let mut game = Game::whole();
        game.tap(KeyCode::Digit4);
        game.get_to(Stop::Station, 6.);
        for _ in 0..4 {
            game.tap(KeyCode::Digit4);
        }
        game.go_on(1.);
        assert!(game.place().distance(game.part(Works::Core)) < 2.);
        watch();
        note("trolley and extraction");
        game.hold(KeyCode::KeyE, 2.8);
        assert!(game.run().carries_the_core());
        note("rail warning and first vent");
        game.go_on(6.);
    }),
    ("custodian", custodian),
    ("bridge", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Station, 32.0);
        let has_eyes = from_env("EYES").is_some();
        let is_at = |game: &Game, y: f32| {
            let bridge = game.0.world().resource::<Motion>().bridge;
            bridge.is_some_and(|bridge| bridge.y > y)
        };
        game.go_on_until(60.0, |game| is_at(game, 0.0));
        watch();
        note("over it, and then it falls");
        game.go_on_until(60.0, |game| {
            if has_eyes {
                // Down into the gorge first, and then back at what falls.
                let (stands, at, height) = match is_at(game, 47.0) {
                    true => (Vec2::new(2.0, 37.4), Vec2::new(2.0, 60.0), 8.0),
                    false => (Vec2::new(3.5, 35.1), Vec2::new(12.0, 30.0), -110.0),
                };
                game.put(stands, FLOOR, true);
                let world = game.0.world_mut();
                let pan = world.resource::<Gaze>().pan_toward(in_space(at, height));
                world.write_message(pan);
            }
            is_at(game, 88.0)
        });
    }),
    ("lux", || {
        let mut game = Game::whole();
        game.tap(KeyCode::Digit8);
        game.get_to(Stop::Parking, 6.);
        game.tap(KeyCode::Digit8);
        game.get_to(Stop::Boulevard, 6.);
        game.run().hour = 23.0;
        game.go_on(1.);
        watch();
        note("start the projector");
        game.tap(KeyCode::KeyE);
        assert!(game.run().expedition.active);
        note("street patrol and moving beam");
        game.go_on(8.);
    }),
    ("particles", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Halt, 3.0);
        game.go_on_until(30.0, |game| game.run().is_docked());
        game.go_on(1.0);
        game.put(Vec2::new(5.5, 6.0), 0.0, false);
        game.go_on(1.0);
        let at = Pos::new(6.5, 6.5, 0.0);
        let near = crate::iso::Layer::NearSide;
        watch();
        for what in ["the first splinters and blood", "the second time"] {
            note(what);
            game.with_art(|commands, art| {
                crate::effects::spray(commands, art, at, near, Color::srgb(0.5, 0.35, 0.2), 30);
                crate::effects::chunks(commands, art, at, near, Color::srgb(0.4, 0.3, 0.2), 20);
                crate::effects::ring(commands, art, at, near, Color::srgb(0.8, 0.85, 0.9), 2.0);
                crate::blood::bleed(commands, art, at, crate::ground::Side::Snow);
            });
            game.go_on(1.5);
        }
        note("forty stains thin out");
        game.with_art(|commands, art| {
            for index in 0..40 {
                let (sprite, anchor) = art.sprite(Look::Dot);
                let aside = Vec2::from_angle(index as f32) * 1.5;
                commands.spawn((
                    crate::InRun,
                    sprite,
                    anchor,
                    crate::effects::Vanishes::after(2.4 + index as f32 * 0.01),
                    Pos::at(at.tile + aside, 0.0),
                    crate::iso::Layer::Ground,
                ));
            }
        });
        game.go_on(2.4);
        note("six fires throw sparks");
        game.with_art(|commands, _| {
            for index in 0..6 {
                let aside = Vec2::from_angle(index as f32) * 2.0;
                let at = Pos::at(at.tile + aside, 0.0);
                commands.spawn((
                    crate::InRun,
                    crate::traces::Embers,
                    at,
                    near,
                    Visibility::default(),
                ));
            }
        });
        game.go_on(3.0);
    }),
    ("title", || {
        let mut game = Game::whole();
        game.wait(1.0);
        watch();
        game.wait(4.0);
    }),
    ("ride", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Yard, 40.0);
        game.go_on(6.0);
        watch();
        game.go_on(8.0);
    }),
    ("fight", || fight_at(Stop::Village)),
    ("camp", || fight_at(Stop::Camp)),
    ("glasshouse", || fight_at(Stop::Glasshouse)),
    ("pit", || fight_at(Stop::Pit)),
    ("beside", || {
        let mut game = Game::whole_and_late(4);
        let mut run = game.run();
        run.rival = Rival::new(run.legacy);
        run.rival.is_called = true;
        game.go_on_until(40.0, |game| game.run().rival.is_beside());
        watch();
        for frame in 0..480 {
            for who in 0..4 {
                game.sit(who);
                if frame % 6 == 0 {
                    game.think();
                }
            }
            game.sit(0);
            game.keep_going();
            game.frame();
        }
    }),
    ("machine", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Halt, 3.0);
        game.wait_until(30.0, |game| game.run().is_docked());
        game.go_on(1.0);
        let cost = Kind::Workbench.make().cost;
        let mut run = game.run();
        (run.wood, run.scrap) = (cost.wood, cost.scrap);
        run.belongings.retain(|it| it.kind != Kind::Workbench);
        let place = Place::new(0, 3);
        run.belongings.retain(|it| it.place != place);
        let bench = run.settle(Kind::Workbench, place, Cost::default());
        game.put(bench.tile() + Vec2::new(1.4, 0.0), FLOOR, true);
        game.wait(0.5);
        watch();
        note("piece by piece");
        game.work_until(bench.tile(), 8.0, |game| {
            game.run().belonging(bench.id).unwrap().is_built()
        });
        note("it is whole");
        game.go_on(1.0);
        note("lifted");
        game.tap(KeyCode::KeyQ);
        game.go_on(1.0);
        note("put back");
        game.press(MouseButton::Right, 0.1);
        game.go_on(0.5);
    }),
    ("upgrade", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Halt, 3.0);
        game.wait_until(30.0, |game| game.run().is_docked());
        // The drawing comes a moment later.
        game.go_on(5.0);
        let mut run = game.run();
        let next = run.next_level(Upgrade::Armour).unwrap();
        let (cost, _) = run.project(next).unwrap();
        (run.wood, run.scrap) = (cost.wood, cost.scrap);
        let at = Upgrade::Armour.place(1).tile;
        game.put(Vec2::new(1.5, at.y), FLOOR, true);
        game.wait(0.5);
        watch();
        note("piece by piece");
        game.work_until(at, 20.0, |game| game.run().level_of(Upgrade::Armour) == 1);
        note("it is done");
        game.go_on(6.0);
    }),
    ("car", || {
        let mut game = Game::whole();
        game.tap(KeyCode::Digit2);
        game.wait_until(20.0, |game| game.is_in_control());
        game.go_on(0.5);
        game.drive_to(Stop::Halt, 3.0);
        game.go_on_until(30.0, |game| game.run().is_docked());
        game.go_on(1.0);
        let car = Compartment::of(game.run().cars_open);
        let price = car.room().price;
        let mut run = game.run();
        (run.wood, run.scrap) = (price.wood, price.scrap);
        let radiator = car.radiator().tile;
        game.put(radiator + Vec2::X * 1.4, FLOOR, true);
        game.wait(0.5);
        watch();
        note("piece by piece");
        game.work_until(radiator, 20.0, |game| game.run().cars_open > car.car());
        note("it is won");
        game.go_on(3.0);
    }),
    ("pages", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Halt, 3.0);
        game.wait_until(30.0, |game| game.run().is_docked());
        game.go_on(1.0);
        game.put(Vec2::new(2.0, 5.5), FLOOR, true);
        game.aim(Vec2::new(20.0, 20.0));
        game.go_on(0.5);
        watch();
        for (key, opens, closes) in [
            (KeyCode::KeyQ, "building opens", "building closes"),
            (KeyCode::Tab, "pack opens", "pack closes"),
            (KeyCode::Escape, "pause opens", "pause closes"),
            (
                KeyCode::KeyQ,
                "building opens again",
                "building closes again",
            ),
        ] {
            note(opens);
            game.tap(key);
            game.go_on(0.4);
            assert!(game.open_page().is_some(), "{opens}");
            note(closes);
            game.tap(KeyCode::Escape);
            game.go_on(0.4);
        }
    }),
    ("routes", || {
        let mut game = Game::whole_and_late(1);
        look_at_the_table(&mut game);
    }),
    ("lesson", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Halt, 60.0);
        game.go_on(1.0);
        game.run().me.lessons = 1;
        game.wait_until(20.0, |game| game.open_page() == Some(MenuKind::Learn));
        watch();
        note("the cards are dealt");
        game.go_on(1.0);
        note("the next one");
        game.tap(KeyCode::KeyD);
        game.go_on(1.0);
        note("one is taken");
        game.run().me.lessons = 1;
        game.tap(KeyCode::Digit2);
        assert_eq!(game.run().me.lessons, 0);
        assert_eq!(game.open_page(), None);
        game.go_on(1.0);
    }),
    ("arrival", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Village, 12.0);
        game.go_on(2.0);
        watch();
        note("on the way");
        for _ in 0..3000 {
            if game.run().is_docked() {
                break;
            }
            game.keep_going();
            game.frame();
        }
        note("it stands there");
        game.go_on(1.0);
    }),
    ("tunnel", || {
        let mut game = Game::whole_and_late(1);
        game.drive_to(Stop::Yard, 60.0);
        game.go_on(2.0);
        watch();
        note("before");
        let world = game.0.world_mut();
        world.resource_mut::<Motion>().meet_a_tunnel();
        game.go_on_until(30.0, |game| {
            game.0.world().resource::<Motion>().darkness == 1.0
        });
        note("inside");
        game.go_on(3.0);
    }),
];

fn play(scene: Play) -> Watch {
    scene();
    WATCH.take().unwrap()
}

fn from_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn wanted_scenes() -> impl Iterator<Item = (&'static str, Play)> {
    let wanted = from_env("SCENES");
    let is_wanted = move |name: &str| {
        let wanted = wanted.as_deref();
        wanted.is_none_or(|all| all.split(',').any(|it| it == name))
    };
    SCENES.into_iter().filter(move |(name, _)| is_wanted(name))
}

/// The one below which so many of them are.
fn share_below(all: &[f64], share: f64) -> f64 {
    let mut all = all.to_vec();
    all.sort_by(f64::total_cmp);
    all[((all.len() - 1) as f64 * share).round() as usize]
}

fn mean(all: &[f64]) -> f64 {
    all.iter().sum::<f64>() / all.len() as f64
}

#[test]
#[ignore = "only prints what a frame costs"]
fn costs_of_a_frame() {
    if !cfg!(target_os = "linux") {
        panic!("only Linux counts processor time");
    }
    if from_env("SPLIT").is_some() {
        tracing::subscriber::set_global_default(Spans(Mutex::default())).unwrap();
    }
    let times = from_env("TIMES").map_or(3, |times| times.parse().unwrap());
    println!("processor time in microseconds. The card is what software drawing takes for it.");
    println!("| scene | frames | mean | main thread | 99th | worst | card |");
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut slowest = String::new();
    for (name, scene) in wanted_scenes() {
        let plays: Vec<Watch> = (0..times).map(|_| play(scene)).collect();
        let frames = plays.iter().map(|it| it.frames.len()).min().unwrap();
        let least = |part: fn(Spent) -> f64| -> Vec<f64> {
            let of = |frame: usize| plays.iter().map(move |it| part(it.frames[frame]));
            let frames = 0..frames;
            frames.map(|it| of(it).fold(f64::MAX, f64::min)).collect()
        };
        let game = least(Spent::game);
        println!(
            "| {name} | {frames} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} |",
            mean(&game),
            mean(&least(|it| it.main)),
            share_below(&game, 0.99),
            share_below(&game, 1.0),
            mean(&least(|it| it.card)),
        );
        let first = &plays[0];
        // The same frame in all plays, with the smallest number for each name.
        let split = |frame: usize| -> Vec<(&str, f64)> {
            let least = |name: &str| {
                let of = plays.iter().map(|it| it.splits[frame].get(name).copied());
                of.map(Option::unwrap_or_default).fold(f64::MAX, f64::min)
            };
            let names = first.splits[frame].keys();
            names.map(|name| (*name, least(name))).collect()
        };
        writeln!(slowest, "\n{name}").unwrap();
        // Everything is new in the first frame.
        let made = &first.materials[1..];
        let (sum, most) = (made.iter().sum::<usize>(), made.iter().max().unwrap());
        writeln!(slowest, "  {sum} new materials, at most {most} in a frame").unwrap();
        // What begins can cost most in its first frames.
        for (from, what) in &first.notes {
            let begins = game
                .iter()
                .skip(*from)
                .take(3)
                .fold(0.0, |a, b| f64::max(a, *b));
            let made = first
                .materials
                .iter()
                .skip(*from)
                .take(3)
                .max()
                .unwrap_or(&0);
            writeln!(
                slowest,
                "  {what}: {begins:.0} and {made} new materials at first"
            )
            .unwrap();
        }
        let mut order: Vec<usize> = (0..frames).collect();
        order.sort_by(|a, b| game[*b].total_cmp(&game[*a]));
        for frame in order.into_iter().take(5) {
            let mut before = first.notes.iter().rev();
            let what = before.find(|(from, _)| *from <= frame);
            let what = what.map_or(String::new(), |(from, what)| {
                format!("{what}, {} frames later", frame - from)
            });
            writeln!(slowest, "  frame {frame}: {:.0} {what}", game[frame]).unwrap();
            write_split(&mut slowest, split(frame), 6, 6);
        }
        let mut whole: BTreeMap<&str, f64> = BTreeMap::new();
        for (name, spent) in (0..frames).flat_map(split) {
            *whole.entry(name).or_default() += spent / frames as f64;
        }
        if !whole.is_empty() {
            writeln!(slowest, "  on average").unwrap();
            let systems = from_env("SPLIT").and_then(|it| it.parse().ok());
            let systems = systems.filter(|it| *it > 1).unwrap_or(24);
            write_split(&mut slowest, whole.into_iter().collect(), 14, systems);
        }
    }
    println!("{slowest}");
}

fn write_split(to: &mut String, mut split: Vec<(&str, f64)>, schedules: usize, systems: usize) {
    split.sort_by(|a, b| b.1.total_cmp(&a.1));
    let is_schedule = |(name, _): &&(&str, f64)| name.starts_with('#');
    let schedules = split.iter().filter(is_schedule).take(schedules);
    let systems = split.iter().filter(|it| !is_schedule(it)).take(systems);
    for (name, spent) in schedules.chain(systems) {
        writeln!(to, "    {spent:7.0} {name}").unwrap();
    }
}

/// Saves the same moments each time, so that one can see whether a change shows. `PICTURES` is the folder.
/// It needs `CARD=1`. `SIZE=640x360` takes them in the smallest window, and `EYES=1` through one's own eyes.
#[test]
#[ignore = "only saves pictures"]
fn pictures_of_the_scenes() {
    for (name, scene) in wanted_scenes() {
        let at = match name {
            // Over the gorge, and then what falls into it.
            "bridge" => vec![
                40, 120, 200, 280, 360, 400, 430, 455, 480, 505, 530, 555, 580, 605, 640, 665, 700,
            ],
            _ => vec![20, 60, 120, 200, 280],
        };
        ALBUM.set(Some((name.into(), at)));
        play(scene);
    }
}

/// How long the frames take on the clock on the wall, with a pause after each until the next one is due,
/// and how many are not done in time. `LOAD=16` lets so many threads beside it do nothing but count, like
/// other programs that are busy.
#[test]
#[ignore = "only prints how many frames are late"]
fn late_frames() {
    let load: usize = from_env("LOAD").map_or(0, |load| load.parse().unwrap());
    println!(
        "| scene | busy threads | frames | median ms | 99th | worst | over 8 ms | over 16.7 ms |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    PACED.set(true);
    for (name, scene) in wanted_scenes() {
        let is_over = AtomicBool::new(false);
        let watch = std::thread::scope(|scope| {
            for _ in 0..load {
                scope.spawn(|| {
                    let mut count = 0_u64;
                    while !is_over.load(Ordering::Relaxed) {
                        count = std::hint::black_box(count + 1);
                    }
                });
            }
            let played = std::panic::catch_unwind(|| play(scene));
            is_over.store(true, Ordering::Relaxed);
            played.unwrap()
        });
        let walls: Vec<f64> = watch.walls.iter().map(|wall| wall / 1000.0).collect();
        let late = |than: f64| walls.iter().filter(|wall| **wall > than).count();
        println!(
            "| {name} | {load} | {} | {:.1} | {:.1} | {:.1} | {} | {} |",
            walls.len(),
            share_below(&walls, 0.5),
            share_below(&walls, 0.99),
            share_below(&walls, 1.0),
            late(8.0),
            late(16.7),
        );
    }
}
