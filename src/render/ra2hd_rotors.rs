//! RA2 HD fork (tools/ra2hd/README.md, topic 48): the rotors of a
//! helicopter drawn from its HD picture.
//!
//! The Nighthawk `SHAD` and the Siege Chopper `SCHP` spin their rotors
//! through a two-frame HVA, so `hd_units` keeps them on their voxels. Their
//! pack pictures show the airframe without the rotors. A helicopter drawn
//! from its picture draws each rotor section on top as a voxel image of that
//! one section (`VxlRenderParams::section`, as `VoxelAnim` draws one), at the
//! body's HVA frame, so the rotors still spin.
//!
//! A rotor image is a unit atlas key of the type's `Composite` layer whose
//! turret index is [`key_index`] of the section: gun indices are never
//! negative and no other key uses these, so `gun_parts` finds no gun and the
//! atlas draws the body's section alone ([`section_of_key`]).
//!
//! Nothing reaches `sim/`.

use crate::assets::asset_manager::AssetManager;
use crate::assets::hva_file::HvaFile;
use crate::assets::vxl_file::VxlFile;
use crate::rules::ruleset::RuleSet;

/// The turret index of section 0's rotor key; section `n`'s is `n` below.
const KEY_BASE: i32 = -0x5248_0000;

/// Sections a rotor key can name.
const MAX_SECTIONS: usize = 64;

/// The turret index of section `section`'s rotor key.
pub(crate) fn key_index(section: usize) -> i32 {
    KEY_BASE - section as i32
}

/// The section a rotor key's turret index names, else None.
pub(crate) fn section_of_key(turret_index: i32) -> Option<usize> {
    let section = usize::try_from(KEY_BASE.checked_sub(turret_index)?).ok()?;
    (section < MAX_SECTIONS).then_some(section)
}

/// The sections of `vxl` that its HVA moves between frames: the rotors.
/// Empty for a still model.
pub(crate) fn rotor_sections(vxl: &VxlFile, hva: Option<&HvaFile>) -> Vec<usize> {
    let Some(hva) = hva.filter(|hva| hva.frame_count > 1) else {
        return Vec::new();
    };
    (0..vxl.limbs.len().min(MAX_SECTIONS))
        .filter(|&section| !vxl.limbs[section].voxels.is_empty())
        .filter(|&section| {
            let first = hva.get_transform(0, section as u32);
            first.is_some()
                && (1..hva.frame_count).any(|frame| hva.get_transform(frame, section as u32) != first)
        })
        .collect()
}

/// The rotor keys `type_id` draws: each rotor section's turret index, and the
/// body's HVA frame count. Empty for a type without rotors.
pub(crate) fn rotor_keys(
    assets: &AssetManager,
    type_id: &str,
    rules: Option<&RuleSet>,
) -> Vec<(i32, u32)> {
    let Some(model) = crate::rules::voxel_asset_catalog::load_voxel_model(assets, type_id, rules)
    else {
        return Vec::new();
    };
    let Some(main) = model.main() else {
        return Vec::new();
    };
    let frames = main.hva().map_or(1, |hva| hva.frame_count);
    rotor_sections(main.vxl(), main.hva())
        .into_iter()
        .map(|section| (key_index(section), frames))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{key_index, section_of_key};

    #[test]
    fn a_rotor_key_names_its_section_and_no_gun_index_names_one() {
        for section in [0, 1, 2, 63] {
            assert_eq!(section_of_key(key_index(section)), Some(section));
        }
        for gun in [-1, 0, 1, 17, i32::MAX, i32::MIN] {
            assert_eq!(section_of_key(gun), None);
        }
        assert_eq!(section_of_key(key_index(64)), None);
    }
}
