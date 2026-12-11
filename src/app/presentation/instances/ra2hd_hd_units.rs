//! RA2 HD fork (tools/ra2hd/README.md, topic 47): HD voxel pictures of the
//! units `hd_units` keeps on their voxels.
//!
//! - An offset turret with a barrel (the Flak Track `HTK`,
//!   `TurretOffset=-80`): `hd_units::gun_pictures` leaves it out because a
//!   pitched barrel moves off the offset turret. At rest the barrel keeps
//!   its place, so its picture stands in while the barrel is within one
//!   step of level ([`GunPictures::at_rest_only`]).
//! - A gun whose HVA has more than one frame (the Gattling Tank's spinning
//!   turret `YTNKTUR`): the picture shows one frame, so the spin stops.
//!
//! Nothing reaches `sim/`.

use smol_str::SmolStr;

use crate::render::hd_voxel::HdVoxels;
use crate::rules::voxel_asset_catalog::{LoadedVoxelModel, VoxelPart};

/// A turret's (and its barrel's) pictures, and whether they stand in only
/// while the barrel rests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GunPictures {
    pub pictures: usize,
    pub at_rest_only: bool,
}

/// `part`'s VXL image, whatever its HVA frames.
fn image(part: &VoxelPart) -> SmolStr {
    part.identity().0.into()
}

fn animated(part: Option<&VoxelPart>) -> bool {
    part.and_then(VoxelPart::hva)
        .is_some_and(|hva| hva.frame_count > 1)
}

/// The pictures of the turret and barrel that `hd_units::gun_pictures` turns
/// down: an offset turret with a barrel, or a gun with an animated HVA. None
/// for every other gun (`gun_pictures` decides those).
pub(super) fn gun_pictures(
    hd: &HdVoxels,
    voxel: &LoadedVoxelModel,
    index: Option<i32>,
    turret_offset: [i32; 3],
) -> Option<GunPictures> {
    let (turret, barrel) = match index {
        Some(index) => voxel.indexed_parts(usize::try_from(index).ok()?),
        None => (voxel.auxiliary(), voxel.barrel()),
    };
    let at_rest_only = barrel.is_some() && turret_offset != [0; 3];
    if !at_rest_only && !animated(turret) && !animated(barrel) {
        return None;
    }
    let pictures = hd.model([image(turret?), barrel.map(image).unwrap_or_default()])?;
    Some(GunPictures {
        pictures,
        at_rest_only,
    })
}

/// Whether a barrel at `pitch` (`d32 - 8` of its elevation) rests: Unlimbo
/// pitches it by `FireAngle=` (default 8, one of the 32 steps) and a unit
/// never turns it again.
pub(super) fn barrel_rests(pitch: i8) -> bool {
    pitch.abs() <= 1
}

#[cfg(test)]
mod tests {
    use super::barrel_rests;

    #[test]
    fn a_barrel_rests_within_one_step_of_level() {
        assert!(barrel_rests(0));
        assert!(barrel_rests(-1));
        assert!(barrel_rests(1));
        assert!(!barrel_rests(-2));
        assert!(!barrel_rests(3));
    }
}
