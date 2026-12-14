//! RA2 HD fork, phase 1: HD art's pictures of building guns. RA2 HD draws a
//! building's voxel gun (the Patriot's `SAM`, the flak cannon's `FLAKTUR`,
//! the Grand Cannon's `GTGCANTUR` and `GTGCANBARL`, ...) from 8 authored
//! headings, as it draws a voxel unit's turret. The converter bakes them
//! into voxel pictures keyed by the gun's VXL files, as a unit's
//! (`render::hd_voxel`, `phase1/tools/convert_voxels.py`). While the camera
//! zooms in with HD art on, the gun draws its picture in place of its voxel
//! images, from their draw point and with their light and depth
//! (`shp::emit_building_turret_vxl`). Presentation only.
//!
//! ## Dependency rules
//! - Part of the app layer — may depend on everything.

use smol_str::SmolStr;

use crate::render::hd_voxel::HdVoxels;
use crate::render::sprite_atlas::ShpSpriteEntry;
use crate::render::unit_atlas::{UnitAtlas, VxlLayer};
use crate::rules::house_colors::HouseColorIndex;

/// The gun's VXL images from its `TurretAnim=` `image`, as Building45FA90
/// names them (`rules::voxel_frame_catalog::building_voxel_pair_names`, not
/// public outside the engine crate): a `TUR` after the fourth character
/// makes a turret and its `BARL`, else the image is the one, a barrel.
fn gun_images(image: &str) -> (Option<String>, String) {
    let image = image.to_ascii_uppercase();
    match image.get(4..).and_then(|suffix| suffix.find("TUR")) {
        Some(offset) => {
            let barrel = format!("{}BARL", &image[..offset + 4]);
            (Some(image), barrel)
        }
        None => (None, image),
    }
}

/// The picture of building `type_id`'s voxel gun at turret facing `facing`,
/// in `house`'s colour, once it is on an HD page. The gun's VXL images are
/// those the building draw loads (`building_voxel_pair_names`): a `TUR`
/// turret with its barrel when one loaded, else the one image, which the
/// draw holds as a barrel. None without a picture, and for a turret whose
/// barrel `TurretOffset=` (`turret_offset`, any axis) sets apart: pitched, it moves
/// from the turret, which no picture of both shows (`hd_units::gun_pictures`).
pub(super) fn picture(
    hd: Option<&HdVoxels>,
    unit_atlas: &UnitAtlas,
    object: &crate::rules::object_type::ObjectType,
    type_id: &str,
    facing: u16,
    turret_offset: [i32; 3],
    house: HouseColorIndex,
) -> Option<ShpSpriteEntry> {
    let hd = hd?;
    let image = object.turret_anim.as_deref()?.trim();
    let (turret, barrel) = gun_images(image);
    let parts: [SmolStr; 2] = match turret {
        Some(turret) => {
            let barrel = unit_atlas
                .frame_counts
                .contains_key(&(type_id.into(), VxlLayer::Barrel, 0))
                .then_some(barrel);
            if barrel.is_some() && turret_offset != [0; 3] {
                return None;
            }
            [turret.into(), barrel.unwrap_or_default().into()]
        }
        None => [barrel.into(), SmolStr::default()],
    };
    let model = hd.model(parts)?;
    hd.entry(
        model,
        crate::render::vxl_raster::voxel_facing_step_u16(facing),
        // A building's gun has one picture a heading (no HVA animation).
        0,
        house,
    )
}
