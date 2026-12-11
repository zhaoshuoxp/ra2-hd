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
//! - A helicopter body whose HVA spins its rotors (topic 48: the Nighthawk
//!   `SHAD`, the Siege Chopper `SCHP`): the airframe draws from its picture
//!   and each rotor section as a voxel image on top
//!   (`render::ra2hd_rotors`), so the rotors still spin.
//!
//! Nothing reaches `sim/`.

use smol_str::SmolStr;

use crate::render::batch::SpriteInstance;
use crate::render::hd_voxel::HdVoxels;
use crate::render::unit_atlas::{UnitSpriteEntry, UnitSpriteKey};
use crate::rules::voxel_frame_catalog::VxlLayer;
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

/// A helicopter airframe's pictures, and its rotor sections (bit `n` for
/// section `n`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RotorBody {
    pub pictures: usize,
    pub sections: u64,
    /// The model has no turret or barrel (the Siege Chopper's `Turret=yes`
    /// draws none in flight), so the airframe's picture stands alone.
    pub gunless: bool,
}

/// The pictures of `voxel`'s airframe, when its HVA spins rotor sections
/// (`render::ra2hd_rotors::rotor_sections`); None for every other body
/// (`hd_units::body_pictures` decides those).
pub(super) fn rotor_body(hd: &HdVoxels, voxel: &LoadedVoxelModel) -> Option<RotorBody> {
    let main = voxel.main()?;
    let sections = crate::render::ra2hd_rotors::rotor_sections(main.vxl(), main.hva())
        .into_iter()
        .fold(0u64, |bits, section| bits | 1 << section);
    if sections == 0 {
        return None;
    }
    let pictures = hd.model([image(main), SmolStr::default()])?;
    let gunless = voxel.auxiliary().is_none() && voxel.barrel().is_none() && voxel.indexed_count() == 0;
    Some(RotorBody {
        pictures,
        sections,
        gunless,
    })
}

/// Draw the rotor sections `sections` of `body`'s type at its facing and HVA
/// frame over its picture: `entry` finds a key's voxel image, `push` draws a
/// sprite from one; `template` is the body sprite's, `center` its draw point.
pub(super) fn push_rotors<S: Copy>(
    sections: u64,
    body: &UnitSpriteKey,
    template: SpriteInstance,
    center: [f32; 2],
    mut entry: impl FnMut(&UnitSpriteKey) -> Option<(UnitSpriteEntry, S)>,
    mut push: impl FnMut(S, SpriteInstance),
) {
    for section in (0..64).filter(|section| sections & 1 << section != 0) {
        let key = UnitSpriteKey {
            turret_index: crate::render::ra2hd_rotors::key_index(section),
            layer: VxlLayer::Composite,
            slope_type: 0,
            barrel_pitch: 0,
            ..body.clone()
        };
        if let Some((rotor, source)) = entry(&key) {
            push(
                source,
                SpriteInstance {
                    position: [center[0] + rotor.offset_x, center[1] + rotor.offset_y],
                    size: rotor.pixel_size,
                    uv_origin: rotor.uv_origin,
                    uv_size: rotor.uv_size,
                    ..template
                },
            );
        }
    }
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
