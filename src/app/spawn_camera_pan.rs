//! Spawn-only measurement switch `VERA20K_SPAWN_CAMERA_PAN=<rx>,<ry>`
//! (phase-0 benchmark, not part of upstream VERA20K): while a `-SPAWN`
//! match is on screen, the view is centred on cell (rx, ry) and then moved by
//! `sin(frame / 180) * 850` world pixels horizontally and
//! `sin(frame / 360) * 450` vertically, the camera path of the RA2 HD M4.1
//! measurement contract. `<rx>,<ry>,still` holds the view on the cell, for
//! captures that compare an object's frames (RA2 HD fork). Nothing here
//! reaches the simulation.

use std::sync::OnceLock;

/// The cell to centre on, and whether the view pans around it.
fn requested() -> Option<((u16, u16), bool)> {
    static CELL: OnceLock<Option<((u16, u16), bool)>> = OnceLock::new();
    *CELL.get_or_init(|| {
        let value = std::env::var("VERA20K_SPAWN_CAMERA_PAN").ok()?;
        let mut parts = value.split(',').map(str::trim);
        let cell = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        let pans = parts.next() != Some("still");
        log::info!("Spawn test switch: camera on cell {cell:?}, panning {pans}");
        Some((cell, pans))
    })
}

fn shot_frames() -> &'static [u32] {
    static FRAMES: OnceLock<Vec<u32>> = OnceLock::new();
    FRAMES.get_or_init(|| {
        std::env::var("VERA20K_SPAWN_SHOT_FRAMES")
            .ok()
            .map(|v| v.split(',').filter_map(|f| f.trim().parse().ok()).collect())
            .unwrap_or_default()
    })
}

/// Move the view for simulation frame `frame`, drawn at `drawn_frame` (the
/// frame plus the drawn pose's progress towards it, for render
/// interpolation); a no-op without the switch. Following the drawn pose
/// keeps the pan smooth when pictures outnumber ticks.
/// `VERA20K_SPAWN_SHOT_FRAMES=a,b,..` also takes the retail screenshot once
/// the match passes each listed frame.
pub(crate) fn apply(state: &mut crate::app::AppState, frame: u32, drawn_frame: f32) {
    static NEXT_SHOT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let shots = shot_frames();
    let next = NEXT_SHOT.load(std::sync::atomic::Ordering::Relaxed);
    if next < shots.len() && frame >= shots[next] {
        NEXT_SHOT.store(next + 1, std::sync::atomic::Ordering::Relaxed);
        state.match_state.input.retail_screenshot_requested = true;
        log::info!("Spawn test switch: screenshot at frame {frame}");
    }
    let Some(((rx, ry), pans)) = requested() else {
        return;
    };
    crate::app::input::camera::center_camera_on_cell(
        &state.platform,
        &state.renderer,
        &state.frontend.screen,
        &mut state.match_state,
        &state.settings,
        rx,
        ry,
    );
    let t = if pans { drawn_frame.max(0.0) } else { 0.0 };
    let input = &mut state.match_state.input;
    let point = (
        input.camera_x + (t / 180.0).sin() * 850.0,
        input.camera_y + (t / 360.0).sin() * 450.0,
    );
    crate::app::input::camera::set_camera_position(input, point);
    let sw = state.renderer.render_width(&state.frontend.screen) as f32;
    let sh = state.renderer.render_height(&state.frontend.screen) as f32;
    crate::app::input::camera::clamp_camera_to_playable_area(
        &state.platform,
        &state.renderer,
        &mut state.match_state,
        &state.settings,
        sw,
        sh,
    );
}
