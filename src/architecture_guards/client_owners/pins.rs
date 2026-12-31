//! The pins of the ratchets in `client_owners.rs` that the client's cleanup
//! lowers often, kept apart from the scans that read them.

/// Each client file's count of functions that take AppState.
#[rustfmt::skip]
pub(super) const APP_STATE_TAKERS: &[(&str, usize)] = &[
    ("app/browser_lifecycle.rs", 2),
    ("app/campaign_defeat.rs", 3),
    ("app/campaign_victory.rs", 1),
    ("app/frame.rs", 6),
    ("app/graphics_lost.rs", 2),
    ("app/graphics_recovery.rs", 7),
    // RA2 HD fork: one more, `battle_draws_uncapped` (topic 6).
    ("app/handler.rs", 21),
    ("app/handler/about_to_wait.rs", 16),
    ("app/handler/routing.rs", 11),
    ("app/handler/screen_keys.rs", 9),
    ("app/handler/screen_wheel.rs", 9),
    ("app/handler/window_events.rs", 23),
    ("app/headless.rs", 1),
    ("app/hidden_run.rs", 6),
    ("app/in_game.rs", 8),
    ("app/initialize.rs", 2),
    ("app/input/ime.rs", 14),
    // RA2 HD fork: the trainer bar and keys run through the same paths as the skirmish cheats (topic 29).
    ("app/input/ra2hd_trainer.rs", 16),
    ("app/input_driver.rs", 15),
    ("app/lan_service_driver/cooperative.rs", 1),
    ("app/lan_service_driver/lobby.rs", 1),
    ("app/lan_service_driver/maps.rs", 3),
    ("app/lan_service_driver/mod.rs", 6),
    ("app/lan_service_driver/options.rs", 5),
    ("app/lan_service_driver/setup_room.rs", 3),
    ("app/loading/pump.rs", 11),
    ("app/loading/transitions.rs", 2),
    ("app/match_hold.rs", 1),
    ("app/match_runtime/narrative_driver.rs", 3),
    ("app/match_runtime/network_match_driver.rs", 1),
    ("app/match_runtime/restore.rs", 1),
    ("app/match_runtime/sim_tick_driver.rs", 15),
    ("app/menus_driver.rs", 2),
    ("app/mod.rs", 6),
    ("app/network_goodbye.rs", 3),
    ("app/online_driver/lan.rs", 6),
    ("app/online_driver/mod.rs", 6),
    ("app/online_driver/setup.rs", 18),
    ("app/online_driver/wol.rs", 2),
    ("app/persistence/commands.rs", 3),
    // RA2 HD fork: the mission run's trigger log and outcome exit, as the
    // trainer's test switch (topic 30).
    ("app/ra2hd_mission_run.rs", 3),
    // RA2 HD fork: a campaign result's wait for its radar movie, at the
    // outcome router (topic 47).
    ("app/ra2hd_movie_waits.rs", 1),
    // RA2 HD fork: the trainer's test switch, as `spawn_camera_pan` (topic 29).
    ("app/ra2hd_trainer_test.rs", 13),
    ("app/shell_capture_driver.rs", 4),
    ("app/shell_driver.rs", 39),
    ("app/shell_driver/exit.rs", 4),
    ("app/shell_wol_driver/live_service.rs", 2),
    ("app/shell_wol_driver/live_service/events.rs", 1),
    ("app/shell_wol_driver/live_service/match_start.rs", 2),
    ("app/shell_wol_driver/live_service/responses.rs", 1),
    ("app/shell_wol_driver/mod.rs", 1),
    ("app/shell_wol_driver/test_service.rs", 2),
    // RA2 HD fork: the bench camera switch (topic 8).
    ("app/spawn_camera_pan.rs", 1),
    ("app/spawn_launch.rs", 8),
    ("app/telemetry_capture.rs", 3),
    ("web.rs", 1),
    ("web/loop_wake.rs", 12),
];

/// Each client file's count of closures and callback types over AppState.
#[rustfmt::skip]
pub(super) const APP_STATE_CLOSURES: &[(&str, usize)] = &[
    ("app/handler/screen_keys.rs", 3),
    ("app/lan_service_driver/mod.rs", 1),
];
