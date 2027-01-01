//! What the computers of the players say to each other in the words of this game. `kit_link` carries it.

pub use kit_link::{LONGEST_DELAY, TO_THE_HOST, Why};
use kit_link::{Rules, Wire};

use crate::{
    controls::Deeds,
    legacy::{Legacy, Progress},
    run::SEATS,
    update,
    wardrobe::Skin,
};

pub type Link = kit_link::Link<Online>;
pub type News = kit_link::News<Online>;
pub type Note = kit_link::Note<Online>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Online;

impl Rules for Online {
    const SEATS: usize = SEATS;
    type Start = Start;
    type Deeds = Deeds;
    type Progress = Progress;

    fn game() -> &'static kit_update::Game {
        &update::GAME
    }

    fn session(start: &Start) -> u8 {
        start.session
    }
}

/// Friends to play with again.
pub mod crew {
    pub use kit_link::{Card, Edit, LIMIT, crew::Book};

    /// Run on a worker.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn edit(change: Edit, expected: Option<&Book>) -> anyhow::Result<Option<Book>> {
        use anyhow::Context;
        let shelf = kit_link::crew::Shelf {
            folder: crate::volume::folder().context("no settings folder")?,
            name: "Snowfear",
        };
        kit_link::crew::edit(&shelf, change, expected)
    }

    #[cfg(target_arch = "wasm32")]
    pub use kit_link::crew::edit;
}

/// Everybody begins in the same world, on the title page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Start {
    /// The one that ends with it. The new one has the next number.
    pub session: u8,
    pub seed: u64,
    /// Every key counts this many steps after it was pressed.
    pub delay: u32,
    /// Who comes in. For somebody who has not been there that is everybody.
    pub seats: [bool; SEATS],
    /// Appearances of the crew already on the title page when somebody joins.
    pub skins: [Option<Skin>; SEATS],
    /// Where the one sits who gets this.
    pub you: usize,
    /// The shared rival history and the host's own starting skills.
    pub legacy: Legacy,
    pub guests: [Progress; SEATS - 1],
}

fn take<const COUNT: usize>(bytes: &mut &[u8]) -> Option<[u8; COUNT]> {
    let (first, rest) = bytes.split_first_chunk()?;
    *bytes = rest;
    Some(*first)
}

impl Wire for Start {
    const LENGTH: usize = 12 + SEATS + Legacy::LENGTH + (SEATS - 1) * Progress::LENGTH;

    fn write(self, to: &mut Vec<u8>) {
        let small = |number: usize| u8::try_from(number).unwrap_or(u8::MAX);
        let seats = self.seats.iter().rev();
        let seats = seats.fold(0, |all, it| all << 1 | u8::from(*it));
        to.push(self.session);
        to.extend(self.seed.to_le_bytes());
        to.extend([small(self.delay as usize), seats, small(self.you)]);
        to.extend((self.skins).map(|skin| skin.map_or(u8::MAX, |skin| skin as u8)));
        to.extend(self.legacy.pack());
        for guest in self.guests {
            to.extend(guest.pack());
        }
    }

    fn read(mut bytes: &[u8]) -> Option<Self> {
        let bytes = &mut bytes;
        let [session] = take(bytes)?;
        let seed = u64::from_le_bytes(take(bytes)?);
        let [delay, seats, you] = take(bytes)?;
        let skins = take::<SEATS>(bytes)?.map(|id| Skin::ALL.get(usize::from(id)).copied());
        let legacy = Legacy::unpack(take(bytes)?)?;
        let mut guests = [Progress::default(); SEATS - 1];
        for guest in &mut guests {
            *guest = Progress::unpack(&take::<{ Progress::LENGTH }>(bytes)?)?;
        }
        Some(Self {
            session,
            seed,
            delay: u32::from(delay),
            seats: std::array::from_fn(|who| seats >> who & 1 == 1),
            skins,
            you: Some(usize::from(you)).filter(|you| *you < SEATS)?,
            legacy,
            guests,
        })
    }
}

impl Wire for Deeds {
    const LENGTH: usize = Deeds::LENGTH;

    fn write(self, to: &mut Vec<u8>) {
        to.extend(Deeds::write(self));
    }

    fn read(bytes: &[u8]) -> Option<Self> {
        Some(Deeds::read(bytes.try_into().ok()?))
    }
}

impl Wire for Progress {
    const LENGTH: usize = Progress::LENGTH;

    fn write(self, to: &mut Vec<u8>) {
        to.extend(self.pack());
    }

    fn read(bytes: &[u8]) -> Option<Self> {
        Progress::unpack(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arms::Gun;

    fn arrives<T: Wire>(what: T) {
        let mut bytes = Vec::new();
        what.write(&mut bytes);
        assert_eq!(bytes.len(), T::LENGTH, "{what:?}");
        assert_eq!(T::read(&bytes), Some(what));
    }

    #[test]
    fn a_start_and_all_that_somebody_does_arrive_as_they_were() {
        let guest = |who: usize| {
            let mut bytes = [0; Progress::LENGTH];
            bytes[0] = who as u8;
            Progress::unpack(&bytes).unwrap()
        };
        arrives(guest(2));
        arrives(Start {
            session: 255,
            seed: u64::MAX - 7,
            delay: 5,
            seats: [true, false, true, true],
            guests: std::array::from_fn(guest),
            skins: [Some(Skin::Lineman), None, Some(Skin::Drifter), None],
            you: 3,
            legacy: Legacy {
                rounds: 4,
                line: 1,
                skin: Some(Skin::Hunter),
                gun: Some(Gun::Scattergun),
                best_level: 9,
                given_up: 2,
                ..Legacy::default()
            },
        });
        let mut rng = fastrand::Rng::with_seed(3);
        for _ in 0..1000 {
            arrives(Deeds::any(&mut rng));
        }
    }

    #[test]
    fn nonsense_is_no_start_and_no_panic() {
        let mut rng = fastrand::Rng::with_seed(5);
        for _ in 0..20_000 {
            let bytes: Vec<u8> = (0..<Start as Wire>::LENGTH).map(|_| rng.u8(..)).collect();
            assert!(Start::read(&bytes).is_none_or(|start| start.you < SEATS));
            let bytes: Vec<u8> = (0..Deeds::LENGTH).map(|_| rng.u8(..)).collect();
            assert!(<Deeds as Wire>::read(&bytes).is_some());
        }
        assert!(Start::read(&[1]).is_none());
    }
}
