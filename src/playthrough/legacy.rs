//! Retries through the same title, card and end-of-round systems as a player.

use super::*;
use crate::learn::{Card, Perk};

#[test]
fn the_legacy_page_changes_what_a_retry_starts_with() {
    let mut game = Game::at_the_halt();
    {
        let mut run = game.run();
        run.take_ember();
        run.learn(Card::Perk(Perk::Skin));
        run.learn(Card::Perk(Perk::Hands));
        run.fall(Ending::Killed);
    }
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    let saved = game.run().legacy;
    assert_eq!(saved.progress.starting_skills(), vec![Perk::Skin]);
    assert_eq!(saved.progress.learned(Perk::Hands), 1);
    game.wait(1.0);
    game.tap(KeyCode::Enter);
    game.wait_until(8.0, |game| game.open_page() == Some(MenuKind::Lands));
    game.tap(KeyCode::Enter);
    game.wait_until(8.0, |game| game.is_in_control());
    assert_eq!(game.run().max_warmth(), 125.0);
    assert!(game.run().me.warmth > 124.0);
    assert_eq!(game.run().me.level, 1);
    assert_eq!(game.run().me.perks, vec![Perk::Skin]);

    let mut game = Game::at_the_title();
    game.run().legacy = saved;
    game.tap(KeyCode::KeyW);
    game.tap(KeyCode::Enter);
    assert_eq!(game.open_page(), Some(MenuKind::Legacy));
    game.tap(KeyCode::Enter);
    assert_eq!(game.run().legacy.progress.used(), 0);
    for _ in 0..Perk::Hands as usize {
        game.tap(KeyCode::KeyS);
    }
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::KeyS);
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Enter);
    game.wait_until(8.0, |game| game.is_in_control());
    assert_eq!(game.run().me.perks, vec![Perk::Hands]);
    assert_eq!(game.run().max_warmth(), 100.0);
}

impl Bot {
    pub(super) fn pick_skill(&mut self) {
        // A held digit only counts on its first frame. Read the hand before
        // pressing it, then release between attempts like a real keyboard.
        if self.game.0.world().resource::<Menu>().age < crate::menu::TIME_TO_LOOK {
            return;
        }
        // Prefer warmth and a steady supply of fuel, then take any skill.
        let cards = self.game.run().me.cards.clone();
        let best = cards.iter().enumerate().min_by_key(|(_, card)| match card {
            Card::Perk(Perk::Skin) => 0,
            Card::Perk(Perk::Coat) => 1,
            Card::Perk(Perk::Hoarder) => 2,
            Card::Perk(_) => 3,
            Card::Recipe(_) => 4,
        });
        let index = best.unwrap().0;
        let key = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3][index];
        if !self.game.keys().just_released(key) {
            self.game.keys().press(key);
        }
    }
}

fn play_round(players: usize, seed: u64, saved: Legacy, limit: f32) -> (Band, f32) {
    let mut crew = Band::with_legacy(players, seed, saved);
    for bot in &mut crew.bots {
        bot.takes_cards = true;
    }
    let seconds = crew.play(u32::MAX, limit);
    (crew, seconds)
}

/// A fresh route on each death. At the cutoff the host ends the last round.
fn play_hour(players: usize, seed: u64) {
    const SESSION: f32 = 65.0 * 60.0;
    let mut elapsed = 0.0;
    let mut saved = Legacy::default();
    for attempt in 1.. {
        let route = seed + attempt - 1;
        let remaining = SESSION - elapsed;
        if saved.progress.used() > 0 {
            // Empty slots get the usual free retry card.
            let empty = Legacy {
                progress: default(),
                ..saved
            };
            let (mut control, seconds) = play_round(players, route, empty, remaining);
            let run = control.bots[0].game.run();
            println!(
                "players {players} seed {seed} attempt {attempt} control seconds {seconds:.0} stops {} end {:?}",
                run.trips, run.ending
            );
        }
        let (mut crew, seconds) = play_round(players, route, saved, remaining);
        elapsed += seconds;
        let falls: u32 = crew.bots.iter().map(|bot| bot.falls).sum();
        let hurt = crew.hurt.iter().sum::<f32>() / players as f32;
        let game = &mut crew.bots[0].game;
        if game.run().ending.is_none() {
            let mut run = game.run();
            run.ending = Some(run.pause_ending());
        }
        game.wait_until(10.0, |game| game.screen() == Screen::Over);
        let run = game.run();
        // Simulated extra keyboards deliberately skip saving. Apply the same
        // settlement as a network crew without touching the desktop profile.
        let next = if players > 1 {
            Legacy::after(&run)
        } else {
            run.legacy
        };
        let levels: Vec<_> = run.people().map(|person| person.level).collect();
        println!(
            "players {players} seed {seed} attempt {attempt} elapsed {elapsed:.0} seconds {seconds:.0} stops {} levels {levels:?} falls {falls} hurt {hurt:.1} kills {} marks {} slots {} -> {} equipped {:?} end {:?}",
            run.trips,
            run.tally.kills,
            next.progress.marks(),
            saved.progress.slots(),
            next.progress.slots(),
            saved.progress.starting_skills(),
            run.ending
        );
        if elapsed >= SESSION {
            break;
        }
        saved = next;
    }
}

#[test]
#[ignore = "balance report: cargo test how_retries -- --ignored --nocapture"]
fn how_retries_change_the_distance() {
    for seed in [0, 4] {
        let sessions =
            [1, 2, 3, 4].map(|players| std::thread::spawn(move || play_hour(players, seed)));
        for session in sessions {
            session.join().unwrap();
        }
    }
}

/// Compare a full survival loadout and an empty one on the same route and rival.
#[test]
#[ignore = "balance report: cargo test how_veterans -- --ignored --nocapture"]
fn how_veterans_compare_after_an_hour() {
    let mut previous = Run::new(1, Legacy::default());
    previous.trips = 68;
    previous.ending = Some(Ending::Retired);
    for perk in [Perk::Skin, Perk::Skin, Perk::Coat, Perk::Coat, Perk::Blood] {
        previous.learn(Card::Perk(perk));
    }
    let full = Legacy::after(&previous);
    assert_eq!(full.progress.used(), 5);
    let empty = Legacy {
        progress: default(),
        ..full
    };
    for seed in [0, 4] {
        let sessions = [1, 2, 3, 4].map(|players| std::thread::spawn(move || {
            for saved in [empty, full] {
                let (mut crew, seconds) = play_round(players, seed, saved, 65.0 * 60.0);
                let falls: u32 = crew.bots.iter().map(|bot| bot.falls).sum();
                let run = crew.bots[0].game.run();
                let ranks: Vec<_> = run.people().map(|person| person.perks.len()).collect();
                assert!(ranks.iter().all(|&n| n <= Run::MAX_RANKS));
                println!("players {players} seed {seed} starting {} seconds {seconds:.0} stops {} ranks {ranks:?} falls {falls} bosses {} end {:?}", saved.progress.used(), run.trips, run.bosses_beaten.len(), run.ending);
            }
        }));
        for session in sessions {
            session.join().unwrap();
        }
    }
}
