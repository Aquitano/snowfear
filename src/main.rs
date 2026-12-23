mod art;
mod cold;
mod controls;
mod effects;
mod frost;
mod gear;
mod goal;
mod ground;
mod hud;
mod interact;
mod iso;
mod journey;
mod menu;
mod player;
#[cfg(test)]
mod playthrough;
mod ride;
mod room;
mod run;
mod scenery;
mod sky;
mod sledge;
mod snow;
mod sound;
mod stops;
mod strangers;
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
    .add_plugins((view::ViewPlugin, sound::SoundPlugin, rules))
    .init_resource::<hud::Messages>()
    .init_resource::<hud::pages::PageSide>()
    .init_resource::<hud::pointer::Pointer>()
    .add_systems(PreStartup, hud::load_font)
    .add_systems(Startup, hud::spawn_hud)
    .add_systems(PreUpdate, hud::pointer::read_pointer.after(InputSystems))
    .add_systems(Update, hud::pointer::point_at_page.before(Playing))
    .add_systems(
        Update,
        (
            hud::hear,
            hud::show_panels,
            hud::write_readouts,
            hud::name_caps,
            hud::offer_prompts,
            hud::pointer::light_caps,
            hud::count_stock,
            hud::course::draw_course,
            hud::warmth::show_warmth,
            hud::pages::choose_side,
            hud::pages::fill_pages,
            hud::seat_corners,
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

/// Everything but the window, the lights, the sound and the text on top. The tests play with this alone.
fn rules(app: &mut App) {
    app.init_state::<Screen>()
        .insert_resource(Run::new(1, 1))
        .init_resource::<effects::Effects>()
        .init_resource::<ground::Ground>()
        .init_resource::<menu::Menu>()
        .init_resource::<menu::Mouse>()
        .init_resource::<controls::Seats>()
        .init_resource::<ride::Ride>()
        .init_resource::<journey::Blackout>()
        .init_resource::<journey::Motion>()
        .init_resource::<view::Mood>()
        .init_resource::<view::Views>()
        .add_message::<effects::Say>()
        .add_message::<sound::Cue>()
        .add_message::<sound::CueAt>()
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
        .add_systems(Update, controls::read_controls.before(Playing))
        .add_systems(Update, start_run.run_if(in_state(Screen::Title)))
        .add_systems(Update, back_to_title.run_if(in_state(Screen::Over)))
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
                )
                    .chain(),
                (
                    player::help_up,
                    player::walk,
                    sledge::haul,
                    player::swing,
                    player::use_bag,
                    gear::use_gear,
                    player::burn_flares,
                    gear::burn_cans,
                )
                    .chain(),
                (strangers::burn_stranger, strangers::hunt, gear::ring_bells).chain(),
                (
                    journey::set_off,
                    journey::run_blackout,
                    cold::pass_time_outside,
                    cold::feel_the_cold,
                    journey::send_strangers,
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
                ride::feel_the_rails,
                room::arrange_belongings,
                // What is drawn depends on where everybody looks from now, not a frame ago.
                (frost::creep, journey::set_mood).chain(),
                room::show_parts,
                (
                    player::pose_players,
                    sledge::pose_ropes,
                    strangers::pose_strangers,
                )
                    .chain(),
                (
                    traces::breathe,
                    traces::thaw,
                    traces::leave_prints,
                    traces::fill_prints,
                    traces::throw_sparks,
                )
                    .chain(),
                (effects::move_particles, effects::fade_clouds).chain(),
                scenery::pass_by,
                scenery::repeat_ground,
                scenery::smoke,
                stops::see_through,
                snow::snowfall,
                iso::place_sprites,
                traces::shiver,
            )
                .chain()
                .after(Playing),
        );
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
    *run = Run::new(run.rng.u64(..), 1);
    room::spawn_train(&mut commands, &art);
    player::spawn_player(&mut commands, &art, 0);
    scenery::spawn_scenery(&mut commands, &art, &mut run.rng);
    snow::spawn_snow(&mut commands, &art, &mut run.rng, 0);
}

fn start_run(
    mut commands: Commands,
    art: Res<Art>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    time: Res<Time<Real>>,
    mut run: ResMut<Run>,
    mut mood: ResMut<view::Mood>,
    mut say: MessageWriter<effects::Say>,
    mut menu: ResMut<menu::Menu>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let on_pad = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let alone = keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter])
        || on_pad(GamepadButton::South)
        || on_pad(GamepadButton::Start);
    let together = keys.just_pressed(KeyCode::KeyC) || on_pad(GamepadButton::North);
    let (players, later) = if alone {
        (1, false)
    } else if together {
        (2, false)
    } else if keys.just_pressed(KeyCode::Digit2) {
        (1, true)
    } else if keys.just_pressed(KeyCode::Digit3) {
        (2, true)
    } else {
        return;
    };
    let seed = time.elapsed().as_nanos() as u64;
    if later {
        *run = Run::new_two_trips_in(seed, players);
        say.write(effects::Say::new(
            "Two trips done. The workshop is open. Choose the next stop.",
        ));
    } else {
        *run = Run::new(seed, players);
        menu.open(menu::MenuKind::Kit, 0);
    }
    if players > 1 {
        player::spawn_player(&mut commands, &art, 1);
        snow::spawn_snow(&mut commands, &art, &mut run.rng, 1);
        for who in 0..players {
            sledge::spawn_rope(&mut commands, &art, who);
        }
    }
    mood.fade = 1.0;
    screen.set(Screen::Playing);
}

fn back_to_title(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let on_pad = pads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::South));
    if on_pad || keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]) {
        screen.set(Screen::Title);
    }
}
