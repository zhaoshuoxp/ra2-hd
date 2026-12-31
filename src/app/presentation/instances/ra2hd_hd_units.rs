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

use crate::render::batch::SpriteInstance;
use crate::render::unit_atlas::{UnitSpriteEntry, UnitSpriteKey};
use crate::rules::voxel_asset_catalog::LoadedVoxelModel;
use crate::rules::voxel_frame_catalog::VxlLayer;

/// The rotor sections of `voxel`'s body (bit `n` for section `n`): those its
/// HVA moves between frames (`render::ra2hd_rotors::rotor_sections`). 0 for
/// every other body.
pub(super) fn rotor_sections(voxel: &LoadedVoxelModel) -> u64 {
    voxel.main().map_or(0, |main| {
        crate::render::ra2hd_rotors::rotor_sections(main.vxl(), main.hva())
            .into_iter()
            .fold(0u64, |bits, section| bits | 1 << section)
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
    // The body's lean (topic 56) is about the draw point; the shader leans a
    // quad about its own corner, so the corner is leaned here.
    let [a, b, c, d] = template.affine;
    for section in (0..64).filter(|section| sections & 1 << section != 0) {
        let key = UnitSpriteKey {
            turret_index: crate::render::ra2hd_rotors::key_index(section),
            layer: VxlLayer::Composite,
            slope_type: 0,
            barrel_pitch: 0,
            ..body.clone()
        };
        if let Some((rotor, source)) = entry(&key) {
            let (x, y) = (rotor.offset_x, rotor.offset_y);
            push(
                source,
                SpriteInstance {
                    position: [
                        center[0] + x + a * x + b * y,
                        center[1] + y + c * x + d * y,
                    ],
                    size: rotor.pixel_size,
                    uv_origin: rotor.uv_origin,
                    uv_size: rotor.uv_size,
                    ..template
                },
            );
        }
    }
}
