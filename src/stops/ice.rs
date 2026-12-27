//! The ice desert. Flat, white and loud under the boots. The signs are those of the maps in `stops`.

use crate::art::Look;

pub(super) const ICE_SHELF: &str = super::POST;
pub(super) const CARAVAN: &str = super::TIMBER;
pub(super) const CREVASSE: &str = super::sidings::FOUNDRY;

/// What stands beyond the edges of its maps.
pub(super) const BACKDROP: &[(Look, f32, f32)] = &[
    (Look::Drift { large: true }, 31.0, -7.0),
    (Look::Drift { large: true }, 31.0, 20.0),
];
