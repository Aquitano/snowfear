mod art;
mod cold;
mod effects;
mod frost;
mod gear;
mod goal;
mod ground;
mod guest;
mod hud;
mod interact;
mod intro;
mod iso;
mod journey;
mod lamps;
mod menu;
mod mouse;
mod player;
mod relief;
mod ride;
mod room;
mod run;
mod scenery;
mod sky;
mod snow;
mod sound;
mod stops;
mod strangers;
mod things;
mod traces;
mod train;
mod view;

use bevy::{
    asset::AssetEventSystems, input::InputSystems, prelude::*, ui::UiSystems,
    window::WindowResolution,
};

use art::Art;
use run::{Run, Screen};

/// Everything that belongs to one playthrough and goes away with it.
#[derive(Component)]
pub struct InRun;

#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
struct Playing;

fn main() {
    App::new()
        .add_plugins(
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
        ))
        .init_state::<Screen>()
        .insert_resource(Run::new(1))
        .init_resource::<effects::Effects>()
        .init_resource::<ground::Ground>()
        .init_resource::<hud::Message>()
        .init_resource::<hud::pointer::Pointer>()
        .init_resource::<menu::Menu>()
        .init_resource::<interact::Target>()
        .init_resource::<intro::Opening>()
        .init_resource::<cold::Exposure>()
        .init_resource::<ride::Ride>()
        .init_resource::<journey::Blackout>()
        .init_resource::<journey::Motion>()
        .add_message::<effects::Say>()
        .add_systems(PreStartup, hud::load_font)
        .add_systems(Startup, hud::spawn_hud)
        .add_systems(PreUpdate, hud::pointer::read_pointer.after(InputSystems))
        .add_systems(Update, menu::hold_time.after(Playing))
        .add_systems(
            OnEnter(Screen::Title),
            (
                art::draw_everything.run_if(not(resource_exists::<Art>)),
                journey::reset,
                build_world,
            )
                .chain(),
        )
        .add_systems(Update, start_run.run_if(in_state(Screen::Title)))
        .add_systems(Update, back_to_title.run_if(in_state(Screen::Over)))
        .add_systems(OnEnter(Screen::Opening), intro::rewind)
        .add_systems(OnEnter(Screen::Playing), intro::look_inside)
        .add_systems(
            Update,
            // The scene goes first, so the key that picks the kit does not also skip it.
            (
                intro::play,
                menu::use_menu.run_if(|menu: Res<menu::Menu>| menu.is_open()),
            )
                .chain()
                .before(Playing)
                .run_if(in_state(Screen::Opening)),
        )
        .configure_sets(Update, Playing.run_if(in_state(Screen::Playing)))
        .add_systems(
            Update,
            (
                (
                    // The menu goes first, so the key that opens it does not also confirm a row.
                    interact::pick_target,
                    menu::use_menu,
                    interact::act_on_train,
                    interact::act_outside,
                    interact::act_on_belongings,
                    guest::talk,
                    guest::take_gift,
                )
                    .chain(),
                (
                    player::walk,
                    player::swing,
                    player::use_bag,
                    gear::use_gear,
                    player::burn_flares,
                    gear::burn_cans,
                )
                    .chain(),
                (strangers::burn_stranger, strangers::hunt, gear::ring_bells).chain(),
                (journey::run_blackout, cold::feel_the_cold, journey::finish).chain(),
                guest::move_guest,
            )
                .chain()
                .in_set(Playing),
        )
        .add_systems(
            Update,
            (
                journey::travel.run_if(not(in_state(Screen::Over))),
                ride::feel_the_rails,
                room::arrange_belongings,
                room::swing_lamps,
                room::show_parts,
                player::pose_player,
                player::dim_own_light,
                (strangers::pose_strangers, guest::pose_guest).chain(),
                (
                    traces::breathe,
                    guest::breathe,
                    traces::thaw,
                    traces::leave_prints,
                    traces::fill_prints,
                    traces::throw_sparks,
                )
                    .chain(),
                (effects::move_particles, effects::fade_clouds).chain(),
                (journey::set_mood, frost::creep).chain(),
                scenery::pass_by,
                scenery::repeat_ground,
                scenery::smoke,
                stops::see_through,
                snow::snowfall,
                iso::place_sprites,
                (guest::shiver, traces::shiver).chain(),
            )
                .chain()
                .after(Playing),
        )
        .add_systems(
            Update,
            (
                hud::hear,
                hud::show_panels,
                hud::write_readouts,
                hud::offer_prompts,
                hud::pointer::light_caps,
                hud::count_stock,
                hud::course::draw_course,
                hud::warmth::show_warmth,
                hud::pages::turn_page,
                hud::pages::fill_pages,
                hud::fill_bag,
            )
                .chain()
                .after(Playing),
        )
        .add_systems(
            PostUpdate,
            (
                hud::fit_window.before(UiSystems::Prepare),
                hud::point_out
                    .after(view::aim_camera)
                    .before(UiSystems::Layout),
                hud::enamel::paint_plates
                    .after(UiSystems::Layout)
                    .before(AssetEventSystems),
            ),
        )
        .run();
}

fn build_world(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    leftovers: Query<Entity, With<InRun>>,
    stop_parts: Query<Entity, (With<stops::AtStop>, Without<InRun>)>,
) {
    for entity in leftovers.iter().chain(&stop_parts) {
        commands.entity(entity).despawn();
    }
    *run = Run::new(run.rng.u64(..));
    room::spawn_train(&mut commands, &art);
    player::spawn_player(&mut commands, &art);
    scenery::spawn_scenery(&mut commands, &art, &mut run.rng);
    snow::spawn_snow(&mut commands, &art, &mut run.rng);
}

fn start_run(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut run: ResMut<Run>,
    mut mood: ResMut<view::Mood>,
    mut say: MessageWriter<effects::Say>,
    mut menu: ResMut<menu::Menu>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let seed = time.elapsed().as_nanos() as u64;
    let next = if keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]) {
        *run = Run::new(seed);
        menu.open(menu::MenuKind::Kit);
        Screen::Opening
    } else if keys.just_pressed(KeyCode::Digit2) {
        say.write(effects::Say::new(
            "Two trips done. The workshop is open. Choose the next stop.",
        ));
        *run = Run::new_two_trips_in(seed);
        Screen::Playing
    } else {
        return;
    };
    mood.fade = 1.0;
    screen.set(next);
}

fn back_to_title(keys: Res<ButtonInput<KeyCode>>, mut screen: ResMut<NextState<Screen>>) {
    if keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]) {
        screen.set(Screen::Title);
    }
}
