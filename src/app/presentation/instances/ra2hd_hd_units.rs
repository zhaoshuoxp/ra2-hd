//! RA2 HD fork (tools/ra2hd/README.md, topic 48): a helicopter body whose
//! HVA spins its rotors (the Nighthawk `SHAD`, the Siege Chopper `SCHP`)
//! draws its airframe from its HD picture and each rotor section as a
//! voxel image on top (`render::ra2hd_rotors`), so the rotors still spin.
//!
//! Topic 47's gun pictures (the Flak Track `HTK`, the Gattling Tank's
//! `YTNKTUR`) were here until the v0.5.0 sync: upstream's
//! `hd_units::gun_pictures` draws them now.
//!
//! Nothing reaches `sim/`.

use smol_str::SmolStr;

use crate::render::batch::SpriteInstance;
use crate::render::hd_voxel::HdVoxels;
use crate::render::unit_atlas::{UnitSpriteEntry, UnitSpriteKey};
use crate::rules::voxel_frame_catalog::VxlLayer;
use crate::rules::voxel_asset_catalog::{LoadedVoxelModel, VoxelPart};

/// `part`'s VXL image, whatever its HVA frames.
fn image(part: &VoxelPart) -> SmolStr {
    part.identity().0.into()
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
