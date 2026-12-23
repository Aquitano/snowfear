mod art;
mod effects;
mod ground;
mod hud;
mod interact;
mod iso;
mod journey;
mod player;
mod room;
mod run;
mod scenery;
mod stops;
mod strangers;
mod train;
mod view;

use bevy::{prelude::*, window::WindowResolution};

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
        .add_plugins(view::ViewPlugin)
        .init_state::<Screen>()
        .insert_resource(Run::new(1))
        .init_resource::<effects::Effects>()
        .init_resource::<ground::Ground>()
        .init_resource::<hud::Message>()
        .init_resource::<interact::Menu>()
        .init_resource::<interact::Target>()
        .init_resource::<journey::Blackout>()
        .init_resource::<journey::Motion>()
        .add_message::<effects::Say>()
        .add_systems(PreStartup, hud::load_font)
        .add_systems(Startup, hud::spawn_hud)
        .add_systems(Update, interact::hold_time.after(Playing))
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
        .configure_sets(Update, Playing.run_if(in_state(Screen::Playing)))
        .add_systems(
            Update,
            (
                (
                    // The menu goes first, so the key that opens it does not also confirm a row.
                    interact::pick_target,
                    interact::use_menu,
                    interact::act_on_train,
                    interact::act_outside,
                    interact::act_on_belongings,
                )
                    .chain(),
                (
                    player::walk,
                    player::swing,
                    player::use_bag_and_flares,
                    player::burn_flares,
                )
                    .chain(),
                (strangers::burn_stranger, strangers::hunt).chain(),
                (
                    journey::run_blackout,
                    journey::feel_the_cold,
                    journey::finish,
                )
                    .chain(),
            )
                .chain()
                .in_set(Playing),
        )
        .add_systems(
            Update,
            (
                journey::travel.run_if(not(in_state(Screen::Over))),
                room::arrange_belongings,
                room::rattle,
                room::show_parts,
                player::pose_player,
                strangers::pose_strangers,
                effects::move_particles,
                journey::set_mood,
                scenery::pass_by,
                scenery::repeat_ground,
                scenery::smoke,
                scenery::snowfall,
                stops::see_through,
                iso::place_sprites,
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
                hud::fill_gauges,
                hud::fill_bag,
            )
                .chain()
                .after(Playing),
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
}

fn start_run(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut run: ResMut<Run>,
    mut mood: ResMut<view::Mood>,
    mut say: MessageWriter<effects::Say>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let seed = time.elapsed().as_nanos() as u64;
    *run = if keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]) {
        say.write(effects::Say::new(
            "Home. One car of it, anyway. The rest is still frozen shut.",
        ));
        Run::new(seed)
    } else if keys.just_pressed(KeyCode::Digit2) {
        say.write(effects::Say::new(
            "Two trips done. The workshop is open. Choose the next stop.",
        ));
        Run::new_two_trips_in(seed)
    } else {
        return;
    };
    mood.fade = 1.0;
    screen.set(Screen::Playing);
}

fn back_to_title(keys: Res<ButtonInput<KeyCode>>, mut screen: ResMut<NextState<Screen>>) {
    if keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]) {
        screen.set(Screen::Title);
    }
}
