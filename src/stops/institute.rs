//! The research facilities. Clean halls, and what was kept in them. The signs are those of the maps in `stops`.

use crate::art::Look;

pub(super) const LABORATORY: &str = super::COLD_STORE;
pub(super) const ARRAY: &str = super::POST;
pub(super) const VAULT: &str = super::sidings::FOUNDRY;

/// What stands beyond the edges of its maps.
pub(super) const BACKDROP: &[(Look, f32, f32)] = &[
    (Look::Drift { large: true }, 31.0, -7.0),
    (Look::Drift { large: true }, 31.0, 20.0),
];
