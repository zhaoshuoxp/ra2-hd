//! RA2 HD fork, phase 2 (W1.2): the HUD's display scale and the HD view.
//!
//! RA2 HD lays its battlefield and HUD out on a logical height of 900
//! pixels (`src/gui/Presentation.ts`, `REFERENCE_HEIGHT`): the HUD grows with
//! the display, window height / 900, and the battlefield shows 900 game
//! pixels from top to bottom. With HD art on, this build does the same:
//!
//! - **Frame**: at the Options zoom Auto the match frame is framed 900
//!   pixels high ([`hd_zoom_percent`], hooked into
//!   `App::match_zoom_geometry`): 178% at 2560x1600, 240% at 4K. Everything
//!   the frame lays out (battlefield text, active-game menus, the sidebar)
//!   then scales by `height / 900`, drawn at the window's pixels; the
//!   battlefield's whole zoom keeps the HD art sharp. The two rules below
//!   then give 100 and 1: they do the work at a fixed Options zoom.
//! - **HUD**: the sidebar and the command bar (`ui::sidebar::SidebarFrame`)
//!   take [`sidebar_percent`] in place of the Options Sidebar size's 100,
//!   150 or 200. The Sidebar size's rows become steps on top of it (Normal
//!   1, Large 1.25, Extra Large 1.5), so the player can still change it.
//! - **Battlefield**: a match's first frame eases the wheel zoom to
//!   [`camera_zoom`], which shows 900 game pixels whatever the window and
//!   the Options zoom, in place of `render::hd_switch::DEFAULT_ZOOM`.
//!
//! The percent is frame pixels per 100 sidebar pixels and the frame is the
//! window divided by the Options zoom, so `frame height / 900` is the same
//! HUD size in the window at every Options zoom.
//!
//! With HD art off, or in a capture that does not ask with
//! `VERA20K_HD_ART=1` (`app::state::hd_ui_on`), nothing here applies: the
//! original sizes stay byte for byte. Presentation only: no value here
//! reaches the simulation, a save or the network.

use crate::app::persistence::options_profile::RetailOptionsProfile;
use crate::ui::main_menu_dialogs::options::SidebarSize;

/// RA2 HD's logical height (`Presentation.ts`).
pub(crate) const REFERENCE_HEIGHT: f32 = 900.0;

/// The Sidebar size's rows as steps on the reference scale.
fn step(size: SidebarSize) -> f32 {
    match size {
        SidebarSize::Normal => 1.0,
        SidebarSize::Large => 1.25,
        SidebarSize::ExtraLarge => 1.5,
    }
}

/// The sidebar's percent for a battle frame of `width` x `height` with the
/// Sidebar size `size`: `height / 900` times the size's step, never below
/// the original's 100. A step the frame has no room for (gamemd's smallest
/// mode, 640x480 at that size, as `SidebarSize` asks) gives way to the
/// largest that fits.
pub(crate) fn percent_for(width: u32, height: u32, size: SidebarSize) -> u32 {
    let fits = |percent: u32| width * 100 >= 640 * percent && height * 100 >= 480 * percent;
    [
        SidebarSize::ExtraLarge,
        SidebarSize::Large,
        SidebarSize::Normal,
    ]
    .into_iter()
    .filter(|row| *row <= size)
    .map(|row| ((height as f32 * 100.0 * step(row) / REFERENCE_HEIGHT).round() as u32).max(100))
    .find(|percent| *percent == 100 || fits(*percent))
    .unwrap_or(100)
}

/// [`percent_for`] with the profile's Sidebar size when `applies` (the
/// caller's HD art switch, outside captures); None leaves the original
/// sizes.
pub(crate) fn sidebar_percent(
    settings: &RetailOptionsProfile,
    applies: bool,
    width: u32,
    height: u32,
) -> Option<u32> {
    applies.then(|| percent_for(width, height, settings.sidebar_size(None)))
}

/// The Options zoom, in percent, that makes a `width` x `height` window's
/// match frame [`REFERENCE_HEIGHT`] pixels high: RA2 HD's logical screen.
/// The whole frame (the battlefield, the sidebar, the battlefield's text,
/// the active-game menus) then scales by `height / 900`, as RA2 HD's does,
/// and the battlefield shows 900 game pixels. The window must hold the
/// gamemd's smallest mode, 640x480, at that zoom; never below 100.
pub(crate) fn hd_zoom_percent(width: u32, height: u32) -> u32 {
    let wanted = (height as f32 * 100.0 / REFERENCE_HEIGHT).round() as u32;
    let fits = (width * 100 / 640).min(height * 100 / 480);
    wanted.min(fits).max(100)
}

/// The wheel zoom that shows [`REFERENCE_HEIGHT`] game pixels on a battle
/// frame `frame_height` high, within the wheel's range (`app::input::camera`
/// `MIN_ZOOM`..`MAX_ZOOM`). Below 1 (a frame lower than 900) the original
/// zoom stays: the battlefield never shrinks below the game's pixels.
pub(crate) fn camera_zoom(frame_height: u32) -> f32 {
    (frame_height as f32 / REFERENCE_HEIGHT).clamp(1.0, 4.0)
}

#[cfg(all(test, tests_app))]
mod tests {
    use super::*;

    #[test]
    fn the_hud_follows_the_reference_height() {
        // The Legion's 2560x1600 at the Options zoom 100: RA2 HD's 1.78.
        assert_eq!(percent_for(2560, 1600, SidebarSize::Normal), 178);
        // A 4K display: 2.4.
        assert_eq!(percent_for(3840, 2160, SidebarSize::Normal), 240);
        // The same window at the Options zoom 200 would give 89; the floor
        // keeps the original's 100.
        assert_eq!(percent_for(1280, 800, SidebarSize::Normal), 100);
    }

    #[test]
    fn the_sidebar_rows_are_steps_that_must_fit() {
        assert_eq!(percent_for(3840, 2160, SidebarSize::Large), 300);
        assert_eq!(percent_for(3840, 2160, SidebarSize::ExtraLarge), 360);
        // 1920x1080: Extra Large's 180 needs 1152x864; it fits. A wide but low
        // frame gives way to a step that fits.
        assert_eq!(percent_for(1920, 1080, SidebarSize::ExtraLarge), 180);
        assert_eq!(percent_for(1000, 1080, SidebarSize::ExtraLarge), 150);
    }

    #[test]
    fn a_small_frame_keeps_the_original_sizes() {
        assert_eq!(percent_for(800, 600, SidebarSize::ExtraLarge), 100);
        assert_eq!(percent_for(1280, 720, SidebarSize::Normal), 100);
    }

    #[test]
    fn the_hd_zoom_frames_the_match_900_pixels_high() {
        assert_eq!(hd_zoom_percent(2560, 1600), 178);
        assert_eq!(hd_zoom_percent(3840, 2160), 240);
        assert_eq!(hd_zoom_percent(1920, 1080), 120);
        // A very wide, low window keeps 640 pixels across; a small one 100.
        assert_eq!(hd_zoom_percent(1000, 1600), 156);
        assert_eq!(hd_zoom_percent(1280, 720), 100);
    }

    #[test]
    fn the_camera_shows_900_game_pixels() {
        assert!((camera_zoom(1600) - 1.7778).abs() < 1e-3);
        assert!((camera_zoom(2160) - 2.4).abs() < 1e-3);
        assert_eq!(camera_zoom(800), 1.0);
        assert_eq!(camera_zoom(4000), 4.0);
    }
}
