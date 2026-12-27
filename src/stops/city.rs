//! The city. Streets between towers that nobody has entered for years. The signs are those of the maps in `stops`.

use crate::art::Look;

pub(super) const BOULEVARD: &str = super::YARD;
pub(super) const TOWER_BLOCK: &str = super::COLD_STORE;
pub(super) const SKYLINE: &str = super::sidings::FOUNDRY;

/// What stands beyond the edges of its maps.
pub(super) const BACKDROP: &[(Look, f32, f32)] = &[
    (Look::Drift { large: true }, 31.0, -7.0),
    (Look::Drift { large: true }, 31.0, 20.0),
];
