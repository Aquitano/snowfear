//! Skills belong to the player across rounds. Only the ranks packed for the next
//! journey count toward its skill limits or change which cards can be dealt.

use super::rack::Rack;
use crate::{
    learn::Perk,
    run::{Ending, Run},
};

const SKILLS: usize = Perk::ALL.len();
const THRESHOLDS: [u8; 5] = [0, 8, 22, 42, 68];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Progress {
    marks: u8,
    learned: [u8; SKILLS],
    equipped: [u8; SKILLS],
    pub rack: Rack,
}

impl Progress {
    const BOOK: usize = 1 + SKILLS * 2;
    pub const LENGTH: usize = Self::BOOK + Rack::LENGTH;

    pub fn marks(self) -> u8 {
        self.marks
    }

    pub fn slots(self) -> usize {
        THRESHOLDS.partition_point(|needed| *needed <= self.marks())
    }

    pub fn next(self) -> Option<u8> {
        THRESHOLDS.get(self.slots()).map(|next| next - self.marks)
    }

    pub fn learned(self, perk: Perk) -> u8 {
        self.learned[perk as usize]
    }

    pub fn equipped(self, perk: Perk) -> u8 {
        self.equipped[perk as usize]
    }

    pub fn used(self) -> usize {
        self.equipped.iter().copied().map(usize::from).sum()
    }

    pub fn starting_skills(self) -> Vec<Perk> {
        Perk::ALL
            .into_iter()
            .flat_map(|perk| std::iter::repeat_n(perk, usize::from(self.equipped(perk))))
            .collect()
    }

    /// Take another rank, or put all ranks of this skill back on the shelf.
    pub fn toggle(&mut self, perk: Perk) -> bool {
        let before = self.equipped(perk);
        let after = if before < self.learned(perk) && self.used() < self.slots() {
            before + 1
        } else {
            0
        };
        self.equipped[perk as usize] = after;
        before != after
    }

    /// A short first outing can still count. The free card on a retry alone
    /// earns nothing, even if the player deliberately lets the fire go out.
    pub fn earned(run: &Run) -> u32 {
        if matches!(run.ending, None | Some(Ending::GaveUp))
            || run.tries.is_used
            || run.tries.started_late
        {
            return 0;
        }
        let levels = run.tally.ember_level.saturating_sub(1);
        let win = u32::from(run.ending == Some(Ending::TookTheCore));
        let marks = run.trips + levels + 3 * run.bosses_beaten.len() as u32 + 5 * win;
        marks.max(u32::from(run.tally.ember_level > 0))
    }

    pub fn after(mut self, run: &Run) -> Self {
        let marks = Self::earned(run);
        if marks == 0 {
            return self;
        }
        self.rack = self.rack.after(run);
        let max = THRESHOLDS[THRESHOLDS.len() - 1];
        self.marks = (u32::from(self.marks) + marks).min(u32::from(max)) as u8;
        // Only the cards taken this round go home with the crew.
        for &perk in &run.tally.learned {
            if usize::from(self.learned(perk)) < perk.most() {
                self.learned[perk as usize] += 1;
                if self.used() < self.slots() {
                    self.equipped[perk as usize] += 1;
                }
            }
        }
        self
    }

    pub fn pack(self) -> [u8; Self::LENGTH] {
        let mut bytes = [self.marks; Self::LENGTH];
        bytes[1..=SKILLS].copy_from_slice(&self.learned);
        bytes[1 + SKILLS..Self::BOOK].copy_from_slice(&self.equipped);
        bytes[Self::BOOK..].copy_from_slice(&self.rack.pack());
        bytes
    }

    pub fn unpack(bytes: &[u8]) -> Option<Self> {
        let (book, rack) = bytes.split_at_checked(Self::BOOK)?;
        let [marks, ranks @ ..] = book else {
            return None;
        };
        let rack = match rack {
            [] => Rack::from_before(*marks),
            rack => Rack::unpack(rack)?,
        };
        if *marks > THRESHOLDS[THRESHOLDS.len() - 1] || ranks.len() != SKILLS * 2 {
            return None;
        }
        let (learned, equipped) = ranks.split_at(SKILLS);
        let book = Self {
            marks: *marks,
            learned: learned.try_into().ok()?,
            equipped: equipped.try_into().ok()?,
            rack,
        };
        for perk in Perk::ALL {
            if usize::from(book.learned(perk)) > perk.most()
                || book.equipped(perk) > book.learned(perk)
            {
                return None;
            }
        }
        (book.used() <= book.slots()).then_some(book)
    }
}
