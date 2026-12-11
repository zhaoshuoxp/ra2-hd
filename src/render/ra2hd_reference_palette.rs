//! RA2 HD fork, phase 4 (topic 43): the HD pack's reference palette from
//! the player's game.
//!
//! The HD pack's colours are matched against `hd_art/pack/reference.pal`,
//! which was a byte copy of the game's `unittem.pal`. The public edition
//! ships no retail bytes, so without that file the pack reads the game's
//! own `unittem.pal`, taken at the first art load ([`remember`]) when its
//! bytes are those the pack was made with. Presentation only.

use std::sync::OnceLock;

use crate::assets::asset_manager::AssetManager;

/// SHA-256 of the `unittem.pal` the pack's art was made against.
const REFERENCE_SHA256: &str = "ed785e62eed291480f3198dd44f6b656ebe3a9b75e9f641944d710abc6bde3e3";

static PALETTE: OnceLock<Vec<u8>> = OnceLock::new();

/// Keep the game's `unittem.pal` when it is the pack's reference palette.
pub(crate) fn remember(assets: &AssetManager) {
    if PALETTE.get().is_some() {
        return;
    }
    let found = assets
        .base_asset_candidates("unittem.pal", 4096)
        .find(|(bytes, _)| crate::util::sha256::sha256_hex(bytes) == REFERENCE_SHA256);
    match found {
        Some((bytes, source)) => {
            log::info!("HD art reference palette: unittem.pal from {source}");
            let _ = PALETTE.set(bytes.to_vec());
        }
        None => log::warn!("No unittem.pal matches the HD art's reference palette"),
    }
}

/// The reference palette kept by [`remember`].
pub(crate) fn bytes() -> Option<Vec<u8>> {
    PALETTE.get().cloned()
}
