mod art;
mod blood;
mod cold;
mod controls;
mod effects;
mod frost;
mod furnish;
mod gear;
mod goal;
mod ground;
mod guest;
mod haunt;
mod hud;
mod interact;
mod intro;
mod iso;
mod journey;
mod lamps;
mod link;
mod menu;
mod mouse;
mod own;
mod party;
mod player;
#[cfg(test)]
mod playthrough;
mod relief;
mod ride;
mod room;
mod run;
mod scenery;
mod sky;
mod sledge;
mod snow;
mod sound;
mod steps;
mod stops;
mod strangers;
mod things;
mod traces;
mod train;
mod view;
mod wardrobe;

use bevy::{
    asset::AssetEventSystems, input::InputSystems, prelude::*, ui::UiSystems,
    window::WindowResolution,
};

use art::Art;
use controls::Hands;
use party::Party;
use run::{Run, Screen};
use steps::Step;
use wardrobe::Wardrobe;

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
        (hud::pointer::point_at_page, party::use_telephone)
            .chain()
            .before(controls::read_keyboard),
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
            hud::offer_prompts,
            hud::pointer::light_caps,
            hud::count_stock,
            hud::course::draw_course,
            hud::pages::turn_page,
            hud::pages::fill_pages,
            hud::fill_bag,
        )
            .chain()
            .after(steps::run_steps),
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

/// Everything but the window, the lights, the sound and the text on top. The tests play with this
/// alone.
fn rules(app: &mut App) {
    app.init_state::<Screen>()
        .init_schedule(Step)
        .insert_resource(Run::new(1, 1))
        .init_resource::<Party>()
        .init_resource::<Wardrobe>()
        .init_resource::<Hands>()
        .init_resource::<controls::Fingers>()
        .init_resource::<controls::NewPage>()
        .init_resource::<steps::Clock>()
        .init_resource::<own::Own>()
        .init_resource::<effects::Effects>()
        .init_resource::<ground::Ground>()
        .init_resource::<hud::Message>()
        .init_resource::<hud::pointer::Pointer>()
        .init_resource::<intro::Opening>()
        .init_resource::<menu::Menus>()
        .init_resource::<menu::Mouse>()
        .init_resource::<mouse::Mouse>()
        .init_resource::<ride::Ride>()
        .init_resource::<journey::Blackout>()
        .init_resource::<journey::Motion>()
        .init_resource::<view::Mood>()
        .init_resource::<view::Focus>()
        .init_resource::<view::Outlook>()
        .add_message::<effects::Say>()
        .add_message::<sound::By>()
        .add_message::<sound::CueAt>()
        .add_systems(
            OnEnter(Screen::Title),
            (
                art::draw_everything.run_if(not(resource_exists::<Art>)),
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
        .add_systems(OnEnter(Screen::Opening), intro::rewind)
        .add_systems(
            OnEnter(Screen::Over),
            |mut page: ResMut<controls::NewPage>| page.show(),
        )
        .add_systems(OnEnter(Screen::Playing), intro::look_inside)
        .add_systems(
            Update,
            (
                controls::read_keyboard,
                party::keep_in_touch,
                steps::run_steps,
            )
                .chain(),
        )
        .configure_sets(Step, Playing.run_if(in_state(Screen::Playing)))
        .add_systems(
            Step,
            (
                controls::look_first,
                controls::hand_out,
                start_run.run_if(in_state(Screen::Title)),
                back_to_title.run_if(in_state(Screen::Over)),
                intro::play.run_if(in_state(Screen::Opening)),
            )
                .chain()
                .before(Playing),
        )
        .add_systems(
            Step,
            (
                (
                    // The menu goes first, so the key that opens it does not also confirm a row.
                    interact::pick_target,
                    menu::use_menu,
                    interact::act_on_train,
                    interact::act_outside,
                    interact::act_on_belongings,
                    interact::break_the_wall,
                    blood::work_at_stove,
                    furnish::furnish,
                    guest::talk,
                    guest::take_gift,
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
                    blood::drip,
                )
                    .chain(),
                (strangers::burn_stranger, strangers::hunt).chain(),
                (
                    journey::set_off,
                    journey::bring_back,
                    haunt::eat_from_the_stove,
                    journey::run_blackout,
                    cold::pass_time_outside,
                    cold::feel_the_cold,
                    journey::send_strangers,
                    journey::finish,
                )
                    .chain(),
                guest::move_guest,
            )
                .chain()
                .in_set(Playing),
        )
        .add_systems(
            Step,
            (
                journey::travel.run_if(not(in_state(Screen::Over))),
                ride::feel_the_rails,
                room::arrange_belongings,
                room::swing_lamps,
                // Once more, so that the prompts show what the keys will find in the next step.
                interact::pick_target.run_if(in_state(Screen::Playing)),
                own::look_after_own,
                room::show_parts,
                furnish::show_ghosts,
                (
                    player::pose_players,
                    player::dim_own_light,
                    sledge::pose_ropes,
                    strangers::pose_strangers,
                    guest::pose_guest,
                )
                    .chain(),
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
        );
}

fn deal_anew(
    party: Res<Party>,
    time: Res<Time<Real>>,
    mut wardrobe: ResMut<Wardrobe>,
    mut run: ResMut<Run>,
) {
    let (seed, players) = (run.rng.u64(..), party.players());
    // The dice fall alike whenever the game opens, but two computers know nothing else in common. The
    // time of the frame is still zero on the first title page, so this asks the clock itself.
    let look = match players {
        1 => time.startup().elapsed().as_nanos() as u64,
        _ => seed,
    };
    // Two see the stores of two on the title page already, or the run would begin with a gain.
    *run = Run {
        skins: wardrobe.deal(look, players),
        ..Run::new(seed, players)
    };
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
    room::spawn_train(&mut commands, &art);
    player::spawn_player(&mut commands, &art, &run, 0);
    scenery::spawn_scenery(&mut commands, &art, &mut run.rng);
    snow::spawn_snow(&mut commands, &art, &mut run.rng);
}

fn start_run(
    mut commands: Commands,
    art: Res<Art>,
    party: Res<Party>,
    hands: Res<Hands>,
    time: Res<Time<Real>>,
    mut run: ResMut<Run>,
    mut mood: ResMut<view::Mood>,
    mut say: MessageWriter<effects::Say>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let players = party.players();
    let begins = hands.0.iter().any(|hand| hand.confirm);
    let later = hands.0.iter().any(|hand| hand.digit == Some(1));
    if party.is_calling() || !begins && !later {
        return;
    }
    // Two computers have to draw the same lots, and only know the same dice.
    let seed = match players {
        1 => time.elapsed().as_nanos() as u64,
        _ => run.rng.u64(..),
    };
    // Whoever stood on the title page sets off.
    let skins = std::mem::take(&mut run.skins);
    if later {
        *run = Run::new_two_trips_in(seed, players);
        say.write(effects::Say::new(
            "Two trips done. The workshop is open. Choose the next stop.",
        ));
    } else {
        let from_last_train = run.from_last_train.filter(|_| players == 1);
        *run = Run::new(seed, players);
        run.from_last_train = from_last_train;
        if players > 1 {
            say.write(effects::Say::new(
                "Home for two. There is not much in it yet.",
            ));
        }
    }
    run.skins = skins;
    if players > 1 {
        player::spawn_player(&mut commands, &art, &run, 1);
        for who in 0..players {
            sledge::spawn_rope(&mut commands, &art, who);
        }
    }
    mood.fade = 1.0;
    // The opening shows one man on his own.
    screen.set(if players == 1 && !later {
        Screen::Opening
    } else {
        Screen::Playing
    });
}

fn back_to_title(hands: Res<Hands>, mut screen: ResMut<NextState<Screen>>) {
    if hands.0.iter().any(|hand| hand.confirm) {
        screen.set(Screen::Title);
    }
}
