// Without this, Windows opens a black console beside the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arms;
mod art;
mod blood;
mod bodies;
mod body;
mod bosses;
mod bridge;
mod brink;
mod choices;
mod cold;
mod controls;
mod country;
mod draught;
mod dread;
mod effects;
mod expedition;
mod eyes;
mod feed;
mod fire;
mod flare;
mod frost;
mod furnish;
mod goal;
mod ground;
mod haunt;
mod hud;
mod iced;
mod interact;
mod intro;
mod iso;
mod journey;
mod lamps;
#[cfg(not(target_arch = "wasm32"))]
mod last_words;
mod learn;
mod legacy;
mod link;
mod loot;
mod lying_fire;
mod mate;
mod menu;
mod mouse;
mod natives;
mod outline;
mod own;
mod party;
mod pit;
mod player;
#[cfg(test)]
mod playthrough;
mod relief;
mod ride;
mod rider;
mod rime;
mod rival;
mod room;
mod route_table;
mod run;
mod salvage;
mod scenery;
mod settings;
mod sickbed;
mod snow;
mod sound;
mod spots;
mod start;
mod station;
mod steady;
mod steps;
mod stops;
mod strangers;
mod things;
mod throat;
mod traces;
mod train;
mod trophies;
mod tryout;
mod turns;
mod update;
mod upgrades;
mod view;
mod visitors;
mod volume;
mod wardrobe;

use bevy::{
    app::PluginGroupBuilder,
    asset::AssetEventSystems,
    ecs::schedule::{ScheduleLabel, SingleThreadedExecutor},
    input::InputSystems,
    prelude::*,
    ui::UiSystems,
    window::WindowResolution,
};
use kit_look::{dice, sky};

use art::{Art, creatures::Creatures, figures::Figures};
use choices::Begin;
use controls::Controls;
use legacy::Legacy;
use menu::{Menu, MenuKind};
use party::Party;
use rival::Rival;
use run::{Run, SEATS, Screen};
use steady::SteadyPlugin;
use steps::{Picture, Step};
use stops::{Land, Stop};
use tryout::Extras;
use turns::{Others, each, sit_down};
use wardrobe::Wardrobe;

/// Everything that belongs to one round and goes away with it.
#[derive(Component)]
pub struct InRun;

#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
struct Playing;

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    if update::say_version(&update::GAME) {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    last_words::keep();
    let mut app = App::new();
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Startup, update::wake_up).add_systems(
        Update,
        (
            update::keep_up.after(steps::run_steps),
            update::tidy_up.run_if(in_state(Screen::Title)),
        ),
    );
    app.add_plugins(engine());
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(PreUpdate, settings::fill_the_screen.after(InputSystems));
    #[cfg(not(target_arch = "wasm32"))]
    app.insert_resource(last_words::when_drawing_fails());
    lay_out_frames(&mut app);
    #[cfg(target_arch = "wasm32")]
    app.add_systems(PostUpdate, ready_in_browser.run_if(run_once));
    app.run();
}

/// The page can lift its curtain once the first world has been built.
#[cfg(target_arch = "wasm32")]
fn ready_in_browser() {
    if let Some(window) = web_sys::window()
        && let Ok(event) = web_sys::Event::new("snowfear-ready")
    {
        let _ = window.dispatch_event(&event);
    }
}

/// The parts of Bevy that the game runs on.
fn engine() -> PluginGroupBuilder {
    let (mode, present_mode) = settings::Settings::load().window();
    DefaultPlugins
        .set(steady::one_thread_for_frames())
        .set(ImagePlugin::default_nearest())
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "Snowfear".into(),
                resolution: WindowResolution::new(1280, 720),
                fit_canvas_to_parent: true,
                mode,
                present_mode,
                ..default()
            }),
            ..default()
        })
}

/// The whole game: its rules, the lights, the sound and the text on top.
fn lay_out_frames(app: &mut App) {
    app.add_plugins((
        relief::ReliefPlugin,
        lamps::LampsPlugin,
        view::ViewPlugin,
        route_table::TablePlugin,
        eyes::EyesPlugin,
        sound::SoundPlugin,
        mouse::MousePlugin,
        outline::OutlinePlugin,
        rules,
        SteadyPlugin,
    ))
    .init_resource::<art::wears::Closet>()
    .init_resource::<hud::boss::Fight>()
    .init_resource::<hud::moment::Moment>()
    .init_resource::<hud::return_trip::Reel>()
    .add_systems(PreStartup, hud::load_font)
    .add_systems(
        Update,
        body::drape.after(steps::run_steps).before(outline::show),
    )
    .add_systems(Startup, hud::spawn_hud)
    .add_systems(
        PreUpdate,
        (
            (settings::press_with_the_mouse, settings::swap_keys)
                .chain()
                .before(InputSystems),
            hud::pointer::read_pointer.after(InputSystems),
        ),
    )
    .add_systems(
        PostUpdate,
        (
            settings::fit_the_window,
            settings::name_keys.before(UiSystems::Prepare),
        )
            .run_if(resource_changed::<settings::Settings>),
    )
    .add_systems(
        Update,
        (
            hud::pointer::point_at_page,
            hud::pointer::click_bars,
            party::use_telephone,
        )
            .chain()
            .before(party::keep_in_touch),
    )
    // These two count time or compare with the step before.
    .add_systems(Picture, (hud::hear, hud::warmth::show_warmth))
    .add_systems(
        Update,
        (
            route_table::roll_on,
            (hud::boss::watch_the_fight, hud::moment::play_moment).chain(),
            (hud::show_panels, hud::prize::show_prize).chain(),
            (
                hud::write_readouts,
                hud::plant::update,
                hud::chart::update,
                hud::chart::equipment,
                hud::itinerary::show,
                hud::return_trip::show,
            ),
            hud::jump,
            (hud::offer_prompts, hud::toil::show_toil).chain(),
            hud::pointer::light_caps,
            hud::fill_bars,
            hud::hearth::draw_hearth,
            hud::course::draw_course,
            hud::course::draw_chase,
            (hud::pages::turn_page, hud::pages::fill_pages).chain(),
            hud::routes::show,
            (
                hud::lists::show_lists,
                hud::friend::show_places,
                hud::portrait::show_portraits,
            )
                .chain(),
            hud::pack::show_pack,
            hud::craft::show_craft,
            (hud::cards::show_cards, hud::cards::move_cards).chain(),
            hud::show_icons,
            hud::soften,
            (
                hud::friend::show_waiting,
                hud::down::show_down,
                hud::boss::show_boss,
                hud::moment::show_moment,
            )
                .chain(),
        )
            .chain()
            .after(steps::run_steps),
    )
    .add_systems(
        PostUpdate,
        (
            hud::fit_window.before(UiSystems::Prepare),
            (
                hud::point_out,
                hud::show_landing,
                hud::dash::show_recovery,
                hud::friend::point_to_the_friends,
                hud::show_gains,
                hud::hits::show_strokes,
            )
                .after(view::aim_camera)
                .before(UiSystems::Layout),
            (hud::enamel::paint_plates, hud::return_trip::draw)
                .after(UiSystems::Layout)
                .before(AssetEventSystems),
        ),
    );
}

/// Everything but the window, the lights, the sound and the text on top. The tests play with this
/// alone.
fn rules(app: &mut App) {
    app.init_state::<Screen>()
        .init_schedule(Picture)
        .insert_resource(Run::new(1, Legacy::load()))
        .init_resource::<Party>()
        .init_resource::<Others>()
        .insert_resource(update::Updater::of(&update::GAME))
        .init_resource::<bevy::clipboard::Clipboard>()
        .init_resource::<Wardrobe>()
        .init_resource::<Extras>()
        .init_resource::<Controls>()
        .init_resource::<controls::Fingers>()
        .init_resource::<steps::Clock>()
        .init_resource::<own::Own>()
        .init_resource::<effects::Effects>()
        .init_resource::<effects::Banner>()
        .init_resource::<Figures>()
        .init_resource::<Creatures>()
        .init_resource::<dread::Dread>()
        .init_resource::<feed::Feeding>()
        .init_resource::<feed::Done>()
        .init_resource::<loot::Chance>()
        .init_resource::<ground::Ground>()
        .init_resource::<hud::Message>()
        .init_resource::<hud::pointer::Pointer>()
        .init_resource::<intro::Opening>()
        .init_resource::<Menu>()
        .init_resource::<menu::Mouse>()
        .init_resource::<mouse::Aim>()
        .init_resource::<mouse::Cursor>()
        .init_resource::<mouse::Marked>()
        .init_resource::<snow::Snowing>()
        .init_resource::<ride::Ride>()
        .init_resource::<journey::Motion>()
        .init_resource::<eyes::Heading>()
        .init_resource::<eyes::Eyes>()
        .insert_resource(view::Mood {
            fade: 1.0,
            ..default()
        })
        .init_resource::<view::Focus>()
        .init_resource::<view::Outlook>()
        .insert_resource(volume::Volume::load())
        .insert_resource(settings::Settings::load())
        .insert_resource(trophies::Trophies::load())
        .add_message::<effects::Say>()
        .add_message::<effects::Gain>()
        .add_message::<feed::Finished>()
        .add_message::<feed::Landed>()
        .add_message::<feed::ShowsOff>()
        .add_message::<rival::Radio>()
        .add_message::<tryout::Try>()
        .add_message::<sound::By>()
        .add_message::<effects::Met>()
        .add_message::<sound::CueAt>()
        .add_systems(
            OnEnter(Screen::Title),
            (
                (art::draw_everything, art::take_in_figures)
                    .chain()
                    .run_if(not(resource_exists::<Art>)),
                journey::reset,
                deal_anew,
                art::draw_crew.run_if(resource_exists::<Assets<Image>>),
                build_world,
                // The first picture comes before the first step.
                own::look_after_own,
                room::show_parts,
                journey::set_mood,
                scenery::repeat_ground,
                iso::place_sprites,
            )
                .chain(),
        )
        .add_systems(OnEnter(Screen::Playing), intro::look_inside)
        .add_systems(OnEnter(Screen::Over), remember)
        .add_systems(
            Update,
            (
                party::keep_in_touch,
                trophies::show_off,
                controls::read_hands,
                steps::run_steps,
                trophies::watch,
            )
                .chain(),
        );
    lay_out_steps(app);
    if tryout::IS_IN {
        app.add_systems(
            Update,
            (
                tryout::take_key.run_if(in_state(Screen::Playing)),
                tryout::ask_in.run_if(in_state(Screen::Title)),
            )
                .before(controls::read_hands),
        );
    }
}

/// Everything that happens in a step. Rules that know only one player are `each` one's own part and
/// run once for each of them.
fn lay_out_steps(app: &mut App) {
    let choices = each(app, "choices", || choices::use_choices.into_configs());
    let hands = each(app, "hands", || {
        (
            mouse::point,
            player::free_hands,
            // The page goes first, so the key that opens it does not also confirm a row.
            interact::pick_target,
            menu::use_menu,
            menu::offer_lessons,
            furnish::furnish,
            (fire::turn_off, interact::use_target).chain(),
            journey::rest,
            interact::work_at_the_boiler,
            interact::break_the_wall,
            draught::shut,
            (
                spots::throw_the_switch,
                spots::engage_winch,
                spots::light_a_basket,
                pit::work,
                expedition::use_device,
                expedition::kit::use_tool,
            )
                .chain(),
            blood::work_at_stove,
            sickbed::lie_down,
            station::work,
            rival::cut_loose,
            mate::pull_up,
            feed::feed,
            station::carry,
        )
            .chain()
    });
    let arms = each(app, "arms", || {
        (
            arms::swing,
            rider::strike_off,
            arms::change_hands,
            arms::shoot,
            flare::throw_flare,
            player::walk,
        )
            .chain()
    });
    let bags = each(app, "bags", || loot::unload.into_configs());
    let warmth = each(app, "warmth", || {
        (
            sickbed::wake_up,
            cold::feel_the_cold,
            station::feel,
            rime::tick,
            rider::ride,
            lying_fire::lie,
        )
            .chain()
    });
    let targets = each(app, "targets", || interact::pick_target.into_configs());
    let poses = each(app, "poses", || {
        (player::pose_player, player::dim_own_light).chain()
    });
    let traces = each(app, "traces", || (traces::breathe, traces::thaw).chain());
    let shivers = each(app, "shivers", || traces::shiver.into_configs());
    let mut step = Schedule::new(Step);
    // One rule comes after the other anyway.
    step.set_executor(SingleThreadedExecutor::new());
    app.add_schedule(step)
        .configure_sets(Step, Playing.run_if(in_state(Screen::Playing)))
        .add_systems(
            Step,
            (
                choices.run_if(not(in_state(Screen::Over))),
                art::draw_crew.run_if(
                    in_state(Screen::Title)
                        .and_then(resource_exists::<Assets<Image>>)
                        .and_then(art::needs_crew),
                ),
                start_run.run_if(in_state(Screen::Title)),
                back_to_title.run_if(in_state(Screen::Over)),
            )
                .chain()
                .before(Playing),
        )
        .add_systems(
            Step,
            (
                (intro::play, hands, journey::whistle, journey::agree_to_rest).chain(),
                (feed::fly, feed::finish, feed::show_off, arms).chain(),
                (
                    lying_fire::put_out,
                    flare::burn_flares,
                    (
                        spots::burn_floods,
                        spots::flood_cycle,
                        spots::turn_the_light,
                        spots::light_the_door,
                        spots::burn_baskets,
                        pit::roll,
                    )
                        .chain(),
                    spots::bear_weight.run_if(not(tryout::is_flying)),
                    stops::warn_observatory_gust,
                    stops::announce_bosses,
                    spots::sleep_lightly,
                    spots::wind_logs,
                    arms::keep_watch,
                    arms::fly_bullets,
                    arms::burn_slag,
                    (visitors::come, visitors::tread).chain(),
                    (
                        expedition::live.run_if(not(tryout::is_flying)),
                        expedition::shelters::thaw,
                        expedition::breakables::live,
                        expedition::kit::live,
                        expedition::workshop::service,
                        (
                            expedition::watch::wake,
                            expedition::watch::defend,
                            bosses::fight(),
                            natives::act(),
                            strangers::hunt,
                            bosses::strike,
                        )
                            .chain()
                            .run_if(tryout::in_motion),
                    )
                        .chain(),
                    station::live,
                    bodies::fall,
                    effects::vanish,
                    loot::gather,
                    bags,
                    blood::drip,
                )
                    .chain(),
                (
                    rival::follow,
                    rival::pull_up,
                    rival::tear_up_snow,
                    rival::speak,
                    throat::go_round,
                    dread::haunt_the_ride,
                    dread::knock,
                    draught::throw_open,
                    draught::blow,
                    draught::beat,
                    salvage::run_dry,
                    fire::burn,
                    warmth,
                    (mate::stay_behind, mate::come_back, mate::lie).chain(),
                    rime::grow,
                    intro::bring_the_morning,
                    journey::watch_the_sun,
                    journey::finish,
                )
                    .chain(),
            )
                .chain()
                .in_set(Playing),
        )
        .add_systems(
            Step,
            (
                journey::travel.run_if(not(in_state(Screen::Over))),
                (pit::cut, ride::feel_the_rails, throat::show_the_lamp).chain(),
                (
                    room::arrange_belongings,
                    upgrades::mount,
                    upgrades::fill,
                    upgrades::turn_the_wheels,
                    upgrades::bend_the_bars,
                    upgrades::guard_the_machines,
                    feed::take_the_blow,
                )
                    .chain(),
                room::swing_lamps,
                (
                    room::glow_with_the_fire,
                    room::spill_light,
                    room::set_levers,
                    room::rime_over,
                    salvage::show_what_burns,
                    intro::light_the_engine,
                )
                    .chain(),
                // Once more, so that the prompts show what the keys will find in the next step.
                targets.run_if(in_state(Screen::Playing)),
                own::look_after_own,
                room::show_parts,
                (
                    furnish::show_ghost,
                    furnish::show_sight,
                    station::place_case,
                    station::show,
                    station::run_machines,
                    station::service::show,
                    stops::arenas::show,
                    stops::fronts::show,
                    pit::show::show.run_if(in_state(Screen::Playing)),
                    expedition::workshop::lights,
                    expedition::indicators,
                    expedition::kit::show,
                    expedition::lights::show,
                    expedition::shelters::show,
                    expedition::traces::walk,
                    expedition::flocks::show,
                    expedition::searchlight::project,
                    (bosses::signals::show, bosses::show_beam),
                )
                    .chain(),
                (
                    poses,
                    strangers::pose_strangers,
                    strangers::give_signs,
                    visitors::pose_treader,
                    bodies::pose_falling,
                    rival::pose_prisoners,
                    rival::turn_wheels,
                    lying_fire::look_familiar,
                    (spots::cut_the_hill_open, spots::open_the_glass),
                    body::dress,
                    rider::show,
                )
                    .chain(),
                (
                    traces,
                    rime::stir,
                    traces::leave_prints,
                    traces::fill_prints,
                    traces::throw_sparks,
                )
                    .chain(),
                (
                    snow::plough,
                    effects::move_particles,
                    effects::fade_clouds,
                    effects::fade_lights,
                )
                    .chain(),
                (journey::set_mood, frost::creep, brink::drain_the_picture).chain(),
                (
                    bridge::cross,
                    bridge::show,
                    scenery::pass_by,
                    scenery::wayside::show,
                    scenery::pass_tunnel,
                )
                    .chain(),
                scenery::repeat_ground,
                scenery::smoke,
                stops::see_through,
                snow::snowfall,
                iso::place_sprites,
                (
                    effects::pass_banner,
                    shivers,
                    strangers::jerk,
                    loot::batter,
                    loot::tremble,
                )
                    .chain(),
            )
                .chain()
                .after(Playing),
        );
    // Last, because it has to come after the page on which one chooses.
    if tryout::IS_IN {
        app.add_systems(
            Step,
            tryout::try_out
                .run_if(in_state(Screen::Playing))
                .before(Playing),
        );
    }
}

/// All computers forget what they have played before and begin in the same world, with what the host
/// remembers. Returns what only this one knows, for the time after it.
fn begin_anew(world: &mut World, seed: u64, legacy: Legacy) -> (Legacy, bool) {
    // Whoever has just wanted a new round gets to see first who has come.
    world.remove_resource::<Begin>();
    let mut run = world.resource_mut::<Run>();
    let legacy = std::mem::replace(&mut run.legacy, legacy);
    run.rng.seed(seed);
    let mut opening = world.resource_mut::<intro::Opening>();
    // Their first round together shows it to all of them, whoever has seen it alone.
    let has_seen_it = std::mem::replace(&mut opening.seen, false);
    // Somebody may have been in the middle of it.
    opening.stop();
    world.insert_resource(Others::default());
    world.insert_resource(Controls::default());
    world.insert_resource(loot::Chance::default());
    // Some rules remember something themselves, so all begin with new ones.
    let mut fresh = App::new();
    lay_out_steps(&mut fresh);
    let mut fresh = fresh.world_mut().resource_mut::<Schedules>();
    let labels: Vec<_> = fresh.iter().map(|(_, schedule)| schedule.label()).collect();
    let mut schedules = world.resource_mut::<Schedules>();
    for label in labels {
        let is_ours = label == Step.intern() || turns::is_a_turn(label);
        if let Some(schedule) = fresh.remove(label).filter(|_| is_ours) {
            schedules.insert(schedule);
        }
    }
    world.run_schedule(OnEnter(Screen::Title));
    (legacy, has_seen_it)
}

/// The others are gone, and this computer goes on where it was before they met.
fn go_on_alone(world: &mut World, (legacy, has_seen_it): (Legacy, bool)) {
    (1..SEATS).for_each(|who| see_off(world, who));
    world.resource_mut::<Run>().legacy = legacy;
    let mut opening = world.resource_mut::<intro::Opening>();
    opening.seen = has_seen_it;
    // The host may have left in the middle of it.
    opening.stop();
}

/// Somebody has left. Their seat and their figure go at the same time, because every rule expects that
/// there is one for the other. What they had for all of them stays.
fn see_off(world: &mut World, who: usize) {
    sit_down(world, 0);
    let mut players = world.query::<(Entity, &player::Player, &iso::Pos)>();
    let figure = players.iter(world).find(|(_, it, _)| it.who == who);
    let figure = figure.map(|(entity, it, at)| (entity, it.placing, at.tile));
    let mut backs = world.query::<(Entity, &rider::OnBack)>();
    let backs = backs.iter(world).filter(|(_, back)| back.0 == who);
    let backs: Vec<Entity> = backs.map(|(entity, _)| entity).collect();
    let mut run = world.resource_mut::<Run>();
    if let Some((_, placing, tile)) = figure {
        run.turn_to(who);
        run.drop_the_core(tile);
        run.turn_to(0);
        if let Some(placing) = placing {
            furnish::put_back(&mut run, placing);
        }
    }
    run.leave(who);
    for entity in backs.into_iter().chain(figure.map(|(entity, ..)| entity)) {
        world.despawn(entity);
    }
    let mut others = world.resource_mut::<Others>();
    if let Some(place) = others.all().nth(who) {
        *place = default();
    }
    let here = world.resource::<Party>().me;
    sit_down(world, here);
}

/// Who plays this time, and who drives the train behind.
fn deal_anew(
    time: Res<Time<Real>>,
    party: Res<Party>,
    extras: Res<Extras>,
    mut wardrobe: ResMut<Wardrobe>,
    mut run: ResMut<Run>,
) {
    // The time of the frame is still zero on the first title page, so this asks the clock itself.
    let seed = match party.is_together() {
        true => run.rng.u64(..),
        // Tests and measurements have to see the same country each time.
        false if cfg!(any(test, feature = "measure")) => 7,
        false => time.startup().elapsed().as_nanos() as u64,
    };
    let legacy = run.legacy;
    let people = art::figures::people();
    let (crew, driver) = wardrobe.deal(seed, legacy.skin, &people);
    *run = Run::new(seed, legacy);
    run.driver = driver;
    let is_taken = party.seats();
    run.seat(std::array::from_fn(|who| {
        (is_taken[who] || extras.sits(who, &party)).then_some(crew[who])
    }));
    party.equip_guests(&mut run);
}

fn build_world(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    leftovers: Query<Entity, With<InRun>>,
    stop_parts: Query<Entity, (With<stops::AtStop>, Without<InRun>)>,
) {
    for entity in leftovers.iter().chain(&stop_parts) {
        commands.entity(entity).try_despawn();
    }
    room::spawn_train(&mut commands, &art);
    for who in run.taken() {
        run.turn_to(who);
        player::spawn_player(&mut commands, &art, &run);
    }
    run.turn_to(0);
    scenery::spawn_scenery(&mut commands, &art, &mut run.rng);
    snow::spawn_snow(&mut commands, &art, &mut run.rng);
}

/// Seconds of the way to the first stop. With the fire that has to catch and the train that has to pull
/// away it takes about 25.
const FIRST_RIDE: f32 = 19.0;

fn start_run(
    mut commands: Commands,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    mut others: ResMut<Others>,
    mut party: ResMut<Party>,
    mut menu: ResMut<Menu>,
    begin: Option<Res<Begin>>,
    mut run: ResMut<Run>,
    mut motion: ResMut<journey::Motion>,
    mut opening: ResMut<intro::Opening>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let is_new = begin.is_some();
    let land = begin.and_then(|begin| begin.0);
    commands.remove_resource::<Begin>();
    if is_new && land.is_none() {
        menu.open(MenuKind::Lands);
        return;
    }
    // At the start of a shared session every key counts as down, including 1. Give Escape
    // priority here as on the title page, so that those first steps cannot start practice.
    let theirs = others.of(&run).map(|it| (&it.controls, it.menu.kind));
    let digit = [(&*controls, menu.kind)]
        .into_iter()
        .chain(theirs)
        .find_map(|(hands, page)| {
            hands
                .digit
                .filter(|_| page == Some(MenuKind::Title) && !hands.pause)
        });
    let digit = digit.filter(|_| tryout::IS_IN);
    let tour = (tryout::IS_IN && party.is_alone() && menu.kind == Some(MenuKind::Title))
        .then(|| tryout::from_title(&keys))
        .flatten();
    let begin = match (is_new, digit) {
        (false, _) if tour.is_some() => Run::new_later,
        (true, _) => Run::new,
        (_, Some(0)) => Run::new_at_pit,
        (_, Some(1)) => Run::new_later,
        (_, Some(2)) => Run::new_hunted,
        _ => return,
    };
    // Whoever stood on the title page sets off.
    let (seed, legacy) = (run.rng.u64(..), run.legacy);
    let (skins, driver) = (run.skins(), run.driver);
    *run = begin(seed, legacy);
    run.driver = driver;
    run.seat(skins);
    party.equip_guests(&mut run);
    if let Some(land) = land {
        run.begin_in(land);
    }
    if let Some(stop) = tour {
        tryout::visit(&mut run, stop);
        run.tries.flying = keys.just_pressed(KeyCode::KeyF);
    } else if !is_new && digit == Some(0) {
        run.depart(Stop::Pit);
        run.journey = run::Journey::leg(Stop::Pit, journey::ARRIVING);
    } else {
        run.depart(land.map_or(Stop::Post, Land::first_stop));
    }
    if !is_new && digit == Some(2) {
        run.rival = Rival::new(legacy).close_by(2, 1);
    }
    if is_new {
        opening.begin(&mut run, &mut motion);
    }
    menu.kind = None;
    others.all().for_each(|place| place.menu.kind = None);
    party.forget_news();
    screen.set(Screen::Playing);
}

/// What this round leaves to the next one.
fn remember(mut party: ResMut<Party>, extras: Res<Extras>, mut run: ResMut<Run>) {
    party.reward = None;
    // Nobody has earned what they only tried out.
    if run.tries.is_used || extras.are_in(&party) {
        return;
    }
    let legacy = Legacy::after(&run);
    party.reward_guests(&run);
    let together = party.is_together();
    let (before, saved) = if let Some(own) = party.own_legacy() {
        let before = own.progress;
        // Shared rounds advance skills, but each computer keeps its own rival
        // and solo record.
        if together {
            own.progress = before.after(&run);
        } else {
            *own = own.with_round(&run);
        }
        (before, *own)
    } else {
        (run.legacy.progress, legacy)
    };
    saved.save();
    party.reward = Some((before, saved.progress));
    run.legacy = legacy;
}

fn back_to_title(
    mut commands: Commands,
    controls: Res<Controls>,
    others: Res<Others>,
    run: Res<Run>,
    mut screen: ResMut<NextState<Screen>>,
    mut shown_for: Local<f32>,
    reel: Option<ResMut<hud::return_trip::Reel>>,
) {
    /// Whoever was still hitting the keys gets to see the page.
    const TIME_TO_LOOK: f32 = 0.6;
    /// Shots come faster than anything else, so a click has to wait a little longer.
    const TIME_TO_LET_GO: f32 = 1.2;
    *shown_for += steps::SECONDS;
    let theirs = others.of(&run).map(|place| &place.controls);
    let hands: Vec<&Controls> = [&*controls].into_iter().chain(theirs).collect();
    // Only the host begins, here as on the title page.
    let page_comes_at = hud::moment::page_waits(&run);
    // Nobody has to watch the town twice.
    let film = hud::return_trip::FILM;
    let is_film = run.ending == Some(run::Ending::TookTheCore) && *shown_for < film;
    if is_film {
        let has_enough =
            controls.clicks_beside_keys() || hands.iter().any(|it| it.pause || it.confirm);
        if has_enough && *shown_for > TIME_TO_LET_GO {
            *shown_for = film;
            if let Some(mut reel) = reel {
                reel.cut();
            }
        }
        return;
    }
    let is_clicked = controls.clicks_beside_keys() && *shown_for > page_comes_at + TIME_TO_LET_GO;
    let is_again = controls.confirm || is_clicked;
    if *shown_for < page_comes_at + TIME_TO_LOOK || !is_again && !hands.iter().any(|it| it.pause) {
        return;
    }
    *shown_for = 0.0;
    // Nobody has to see the title page in between, if the host wants it.
    let is_wanted = controls.confirm || controls.clicks_beside_keys();
    if is_again && is_wanted {
        commands.insert_resource(Begin(None));
    }
    screen.set(Screen::Title);
}
