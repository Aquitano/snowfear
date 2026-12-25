mod arms;
mod art;
mod blood;
mod bodies;
mod body;
mod choices;
mod cold;
mod controls;
mod country;
mod draught;
mod dread;
mod effects;
mod feed;
mod fire;
mod flare;
mod frost;
mod furnish;
mod goal;
mod ground;
mod haunt;
mod hud;
mod interact;
mod intro;
mod iso;
mod journey;
mod lamps;
mod learn;
mod legacy;
mod loot;
mod menu;
mod mouse;
mod own;
mod player;
#[cfg(test)]
mod playthrough;
mod relief;
mod ride;
mod rime;
mod rival;
mod room;
mod run;
mod salvage;
mod scenery;
mod sickbed;
mod sky;
mod snow;
mod sound;
mod steps;
mod stops;
mod strangers;
mod things;
mod traces;
mod train;
mod view;
mod visitors;
mod volume;
mod wardrobe;

use bevy::{
    asset::AssetEventSystems, input::InputSystems, prelude::*, ui::UiSystems,
    window::WindowResolution,
};

use art::{Art, creatures::Creatures, figures::Figures};
use choices::Begin;
use controls::Controls;
use legacy::Legacy;
use menu::{Menu, MenuKind};
use rival::Rival;
use run::{Run, Screen};
use steps::Step;
use stops::Stop;
use wardrobe::Wardrobe;

/// Everything that belongs to one round and goes away with it.
#[derive(Component)]
pub struct InRun;

#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
struct Playing;

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Snowfear".into(),
                    resolution: WindowResolution::new(1280, 720),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins((
        relief::ReliefPlugin,
        lamps::LampsPlugin,
        view::ViewPlugin,
        sound::SoundPlugin,
        mouse::MousePlugin,
        rules,
    ))
    .add_systems(PreStartup, hud::load_font)
    .add_systems(Startup, hud::spawn_hud)
    .add_systems(PreUpdate, hud::pointer::read_pointer.after(InputSystems))
    .add_systems(
        Update,
        hud::pointer::point_at_page.before(controls::read_hands),
    )
    // These two count time or compare with the step before.
    .add_systems(
        Step,
        (hud::hear, hud::warmth::show_warmth).after(own::look_after_own),
    )
    .add_systems(
        Update,
        (
            hud::show_panels,
            hud::write_readouts,
            hud::jump,
            hud::offer_prompts,
            hud::pointer::light_caps,
            hud::fill_bars,
            hud::hearth::draw_hearth,
            hud::course::draw_course,
            hud::course::draw_chase,
            hud::pages::turn_page,
            hud::pages::fill_pages,
            hud::pages::draw_route,
            hud::lists::show_lists,
            hud::pack::show_pack,
            hud::craft::show_craft,
            hud::cards::show_cards,
            hud::show_icons,
        )
            .chain()
            .after(steps::run_steps),
    )
    .add_systems(
        PostUpdate,
        (
            hud::fit_window.before(UiSystems::Prepare),
            (hud::point_out, hud::show_gains)
                .after(view::aim_camera)
                .before(UiSystems::Layout),
            hud::enamel::paint_plates
                .after(UiSystems::Layout)
                .before(AssetEventSystems),
        ),
    )
    .run();
}

/// Everything but the window, the lights, the sound and the text on top. The tests play with this
/// alone.
fn rules(app: &mut App) {
    app.init_state::<Screen>()
        .init_schedule(Step)
        .insert_resource(Run::new(1, Legacy::load()))
        .init_resource::<Wardrobe>()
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
        .init_resource::<loot::Chance>()
        .init_resource::<ground::Ground>()
        .init_resource::<hud::Message>()
        .init_resource::<hud::pointer::Pointer>()
        .init_resource::<intro::Opening>()
        .init_resource::<Menu>()
        .init_resource::<menu::Mouse>()
        .init_resource::<mouse::Aim>()
        .init_resource::<ride::Ride>()
        .init_resource::<journey::Motion>()
        .init_resource::<view::Mood>()
        .init_resource::<view::Focus>()
        .init_resource::<view::Outlook>()
        .insert_resource(volume::Volume::load())
        .add_message::<effects::Say>()
        .add_message::<effects::Gain>()
        .add_message::<feed::Finished>()
        .add_message::<feed::Landed>()
        .add_message::<feed::ShowsOff>()
        .add_message::<rival::Radio>()
        .add_message::<sound::By>()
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
        .add_systems(Update, (controls::read_hands, steps::run_steps).chain())
        .configure_sets(Step, Playing.run_if(in_state(Screen::Playing)))
        .add_systems(
            Step,
            (
                choices::use_choices.run_if(not(in_state(Screen::Over))),
                start_run.run_if(in_state(Screen::Title)),
                back_to_title.run_if(in_state(Screen::Over)),
            )
                .chain()
                .before(Playing),
        )
        .add_systems(
            Step,
            (
                (
                    intro::play,
                    player::free_hands,
                    // The page goes first, so the key that opens it does not also confirm a row.
                    interact::pick_target,
                    interact::take_hold,
                    menu::use_menu,
                    menu::offer_lessons,
                    furnish::furnish,
                    interact::use_target,
                    journey::rest,
                    interact::work_at_the_boiler,
                    interact::break_the_wall,
                    draught::shut,
                    blood::work_at_stove,
                    sickbed::lie_down,
                    rival::cut_loose,
                )
                    .chain(),
                (
                    feed::feed,
                    feed::fly,
                    feed::finish,
                    feed::show_off,
                    arms::swing,
                    arms::change_hands,
                    arms::shoot,
                    flare::throw_flare,
                )
                    .chain(),
                (
                    player::walk,
                    flare::burn_flares,
                    arms::keep_watch,
                    arms::fly_bullets,
                    (visitors::come, visitors::tread).chain(),
                    strangers::hunt,
                    bodies::fall,
                    bodies::lie,
                    loot::gather,
                    loot::unload,
                    blood::drip,
                )
                    .chain(),
                (
                    rival::follow,
                    rival::pull_up,
                    rival::tear_up_snow,
                    rival::speak,
                    dread::haunt_the_ride,
                    dread::knock,
                    draught::throw_open,
                    draught::blow,
                    draught::beat,
                    salvage::run_dry,
                    fire::burn,
                    sickbed::wake_up,
                    cold::feel_the_cold,
                    rime::grow,
                    rime::tick,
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
                ride::feel_the_rails,
                (room::arrange_belongings, feed::take_the_blow).chain(),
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
                interact::pick_target.run_if(in_state(Screen::Playing)),
                own::look_after_own,
                room::show_parts,
                (furnish::show_ghost, furnish::show_sight).chain(),
                (
                    player::pose_player,
                    player::dim_own_light,
                    strangers::pose_strangers,
                    strangers::give_signs,
                    visitors::pose_treader,
                    bodies::pose_falling,
                    rival::pose_prisoners,
                    body::dress,
                )
                    .chain(),
                (
                    traces::breathe,
                    rime::stir,
                    traces::thaw,
                    traces::leave_prints,
                    traces::fill_prints,
                    traces::throw_sparks,
                )
                    .chain(),
                (
                    effects::move_particles,
                    effects::fade_clouds,
                    effects::fade_lights,
                )
                    .chain(),
                (journey::set_mood, frost::creep).chain(),
                (scenery::pass_by, scenery::pass_tunnel).chain(),
                scenery::repeat_ground,
                scenery::smoke,
                stops::see_through,
                snow::snowfall,
                iso::place_sprites,
                (traces::shiver, loot::batter, loot::tremble).chain(),
            )
                .chain()
                .after(Playing),
        );
}

/// Who plays this time, and who drives the train behind.
fn deal_anew(time: Res<Time<Real>>, mut wardrobe: ResMut<Wardrobe>, mut run: ResMut<Run>) {
    // The time of the frame is still zero on the first title page, so this asks the clock itself.
    let seed = time.startup().elapsed().as_nanos() as u64;
    let legacy = run.legacy;
    let [mine, other] = wardrobe.deal(seed, legacy.skin, &art::figures::people());
    *run = Run::new(seed, legacy);
    run.skins = [mine, other];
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
    player::spawn_player(&mut commands, &art, &run);
    scenery::spawn_scenery(&mut commands, &art, &mut run.rng);
    snow::spawn_snow(&mut commands, &art, &mut run.rng);
}

/// Seconds of the way to the first stop. With the fire that has to catch and the train that has to pull
/// away it takes about 25.
const FIRST_RIDE: f32 = 19.0;

fn start_run(
    mut commands: Commands,
    controls: Res<Controls>,
    mut menu: ResMut<Menu>,
    begin: Option<Res<Begin>>,
    mut run: ResMut<Run>,
    mut motion: ResMut<journey::Motion>,
    mut opening: ResMut<intro::Opening>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let is_new = begin.is_some();
    commands.remove_resource::<Begin>();
    // The two later starts are for testing, and are not written on the page.
    let digit = controls
        .digit
        .filter(|_| menu.kind == Some(MenuKind::Title));
    let begin = match (is_new, digit) {
        (true, _) => Run::new,
        (_, Some(1)) => Run::new_later,
        (_, Some(2)) => Run::new_hunted,
        _ => return,
    };
    // Whoever stood on the title page sets off.
    let (seed, legacy, skins) = (run.rng.u64(..), run.legacy, run.skins);
    *run = begin(seed, legacy);
    run.skins = skins;
    run.depart(if is_new { Stop::Halt } else { Stop::Post });
    if controls.digit == Some(2) {
        run.rival = Rival::new(legacy).close_by(2, 1);
    }
    if is_new {
        opening.begin(&mut run, &mut motion);
    }
    menu.kind = None;
    screen.set(Screen::Playing);
}

/// What this round leaves to the next one.
fn remember(mut run: ResMut<Run>) {
    let legacy = Legacy::after(&run);
    legacy.save();
    run.legacy = legacy;
}

fn back_to_title(
    mut commands: Commands,
    controls: Res<Controls>,
    pointer: Res<hud::pointer::Pointer>,
    mut screen: ResMut<NextState<Screen>>,
    mut shown_for: Local<f32>,
) {
    /// Whoever was still hitting the keys gets to see the page.
    const TIME_TO_LOOK: f32 = 0.6;
    /// Shots come faster than anything else, so a click has to wait a little longer.
    const TIME_TO_LET_GO: f32 = 1.2;
    *shown_for += steps::SECONDS;
    let is_clicked =
        controls.mouse.clicked && !pointer.is_on_a_key() && *shown_for > TIME_TO_LET_GO;
    let is_again = controls.confirm || is_clicked;
    if *shown_for < TIME_TO_LOOK || !is_again && !controls.pause {
        return;
    }
    *shown_for = 0.0;
    // Nobody has to see the title page in between.
    if is_again {
        commands.insert_resource(Begin);
    }
    screen.set(Screen::Title);
}
