//! The row about a newer version on the title page, and the page behind it.

use super::*;
use crate::{
    choices::rows,
    party::Party,
    update::{Updater, keep_up},
};

impl Game {
    fn title_rows(&self) -> &'static [Choice] {
        let world = self.0.world();
        rows(MenuKind::Title, world.resource(), world.resource::<Party>())
    }
}

#[test]
fn a_newer_version_is_loaded_only_when_the_player_wants_it() {
    let mut game = Game::at_the_title();
    game.0.add_systems(Update, keep_up);
    assert!(!game.title_rows().contains(&Choice::Update));
    game.0
        .insert_resource(Updater::offering(&crate::update::GAME, "0.4.1"));
    game.wait(0.2);
    // The first row is still the one under the cursor, and the new one is above it.
    assert_eq!(game.title_rows()[0], Choice::Begin);
    assert_eq!(game.open_page(), Some(MenuKind::Title));
    game.tap(KeyCode::KeyW);
    game.tap(KeyCode::Enter);
    assert_eq!(game.open_page(), Some(MenuKind::Update));
    // Nobody is there who has it.
    let news = |game: &Game| game.0.world().resource::<Updater>().news();
    for _ in 0..500 {
        if news(&game).contains("broke off") {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        game.frame();
    }
    assert!(news(&game).contains("broke off"), "{}", news(&game));
    assert_eq!(
        game.open_page(),
        Some(MenuKind::Update),
        "so one can read it"
    );
    game.tap(KeyCode::Escape);
    assert_eq!(game.open_page(), Some(MenuKind::Title));
    // The game goes on as ever.
    game.set_off();
    game.wait_until(20.0, |game| game.is_in_control());
}
