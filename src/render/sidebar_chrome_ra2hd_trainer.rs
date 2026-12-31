//! RA2 HD fork: the offline trainer's command-bar buttons (topic 29).
//!
//! Each icon is a retail-size bar button, 52x32 like `Button00.SHP`, with
//! its two frames (up, held or on) side by side in one PNG of the mod's
//! `hd_art/ui/trainer/<side>/<name>.png`. They join the command bar's atlas,
//! so HD art finds each frame's 4x picture in the sidebar pack by its hash,
//! as it does for the retail buttons. Without the mod or a file the button
//! draws nothing.

use super::*;

/// Every icon, in the order [`super::CommandBarArt::ra2hd_trainer`] holds
/// them: the five group tabs, then the functions, then the Cheat Panel's.
pub const ICONS: [&str; 29] = [
    "group_economy",
    "group_units",
    "group_build",
    "group_powers",
    "group_game",
    "add_credits",
    "set_credits",
    "keep_minimum",
    "full_power",
    "heal_selected",
    "heal_all",
    "protect",
    "unprotect",
    "clear_protection",
    "invincible",
    "damage_boost",
    "veteran_all",
    "capture",
    "instant_build",
    "fast_units",
    "all_tech",
    "tech_boost",
    "build_anywhere",
    "reveal",
    "superweapons_ready",
    "fast_recharge",
    "win",
    "reset",
    "panel",
];

/// The index of `name` in [`ICONS`].
pub fn icon_index(name: &str) -> Option<usize> {
    ICONS.iter().position(|icon| *icon == name)
}

const FRAMES: u32 = 2;

pub(super) fn load(
    route: SidebarSideRoute<'_>,
    theme: SidebarTheme,
) -> Vec<[Option<RenderedChromeEntry>; 2]> {
    let side = match theme {
        SidebarTheme::Allied => "allied",
        SidebarTheme::Soviet => "soviet",
        SidebarTheme::Yuri => "yuri",
    };
    let dir = route
        .asset_manager
        .mod_selected()
        .then(|| route.asset_manager.mod_dir())
        .flatten()
        .map(|dir| dir.join("hd_art/ui/trainer").join(side));
    ICONS
        .iter()
        .map(|name| {
            dir.as_ref()
                .and_then(|dir| {
                    load_icon(&dir.join(format!("{name}.png"))).or_else(|| {
                        // A mod made before the Cheat Panel's button: the
                        // Game tab's picture stands in.
                        (*name == "panel")
                            .then(|| load_icon(&dir.join("group_game.png")))
                            .flatten()
                    })
                })
                .unwrap_or([None, None])
        })
        .collect()
}

fn load_icon(path: &std::path::Path) -> Option<[Option<RenderedChromeEntry>; 2]> {
    let sheet = crate::render::ra2hd_packed_image::open(path).ok()?.into_rgba8();
    let (width, height) = sheet.dimensions();
    if width % FRAMES != 0 || width == 0 || height == 0 {
        log::warn!("Trainer icon {} is not two frames wide", path.display());
        return None;
    }
    let frame_w = width / FRAMES;
    Some(std::array::from_fn(|frame| {
        let picture = image::imageops::crop_imm(&sheet, frame as u32 * frame_w, 0, frame_w, height)
            .to_image();
        Some(RenderedChromeEntry {
            rgba: picture.into_raw(),
            indices: vec![0; (frame_w * height) as usize],
            width: frame_w,
            height,
        })
    }))
}
