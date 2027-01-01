//! What a browser shows until the title page is there. It has one thread for the game and the page, so the
//! game draws its pictures before it starts and lets the page have a turn in between. Bevy must not have
//! begun by then: it asks for the graphics card at its first turn, and finds none before it has a window.

use std::time::Duration;

use bevy::{platform::time::Instant, prelude::*};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::js_sys::Promise;

use kit_look::light::WARM_UP;

use crate::art;

/// How long the page waits for its next turn. Shorter ones cost more than they show.
const SLICE: Duration = Duration::from_millis(50);

/// Bytes that the game takes until the title page is there. Asked for one after the other they cost a third
/// of the time of a start.
const ROOM: usize = 600 << 20;

#[wasm_bindgen]
extern "C" {
    /// Moves the bar in web/index.html, and is done once it can be seen.
    fn snowfearLoads(step: &str, share: f32) -> Promise;
}

async fn show(step: &str, share: f32) {
    let _ = JsFuture::from(snowfearLoads(step, share)).await;
}

pub fn run(build: fn() -> App) {
    // The memory of a page never shrinks, so all of it is there for the game afterwards. A device without
    // that much in one piece goes on in small steps.
    let mut room = Vec::<u8>::new();
    let _ = std::hint::black_box(&mut room).try_reserve_exact(ROOM);
    drop(room);
    spawn_local(async move {
        let mut images = Assets::default();
        let mut last = Instant::now();
        let (mut art, mut footprints) = art::draw_in_slices(&mut images, async |share| {
            if last.elapsed() >= SLICE {
                show("draw", share).await;
                last = Instant::now();
            }
        })
        .await;
        show("light", 0.0).await;
        let mut app = build();
        app.add_systems(PostUpdate, lift_the_curtain);
        let world = app.world_mut();
        art.move_to(&mut world.resource_mut(), &mut images, &mut footprints);
        world.insert_resource(art);
        world.insert_resource(footprints);
        world.insert_resource(art::figures::read_figures());
        world.insert_resource(art::creatures::read_creatures());
        app.run();
    });
}

/// The first frames stand still for as long as the graphics driver needs for the light.
fn lift_the_curtain(mut frames: Local<u8>) {
    *frames = frames.saturating_add(1);
    if *frames == WARM_UP - 1 {
        let _ = snowfearLoads("light", 0.6);
    } else if *frames == WARM_UP
        && let Some(window) = web_sys::window()
        && let Ok(event) = web_sys::Event::new("snowfear-ready")
    {
        let _ = window.dispatch_event(&event);
    }
}
