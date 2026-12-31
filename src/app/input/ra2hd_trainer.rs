//! RA2 HD fork: the offline trainer's client side (topic 29).
//!
//! The trainer runs on VERA's own debug trainer (`sim::cheats`) and its
//! fork part (`sim::cheats::ra2hd_trainer`). This file admits it, sends its
//! commands the way VERA's skirmish cheats go (recorded in the replay log at
//! the boundary where they change the world), lays its buttons out on the
//! command bar's free tiles, owns the capture cursor mode, and carries its
//! state through saves. The master switch admits VERA's own cheats with it
//! (the Cheat Panel, the chat commands, the RPC), and the panel's RA2 HD tab
//! hands its buttons to this file.
//!
//! This is the client root's part, which takes the whole `AppState`:
//! admission, commands, the pointer's buttons and saves. The state the
//! match's input keeps and the capture cursor are the input layer's
//! (`input::ra2hd_trainer_ui`); the bar's cells, pictures and tips are the
//! presentation layer's (`input::ra2hd_trainer_bar`).
//!
//! It runs for the local player of an offline skirmish or campaign mission
//! only, with the Options page's master switch on. LAN, online games and
//! replay playback refuse it: their session context denies every write, and
//! the bar shows no trainer strip there.

use crate::app::AppState;
use crate::app::input::commands::PickWorld;
use crate::app::input::hotkeys::ra2hd_trainer::TrainerItem;
use crate::app::input::ra2hd_trainer_bar::{self as bar, BarCell, item_label, toggle_on};
use crate::app::input::ra2hd_trainer_ui::{self as ui, BarHit};
use crate::app::match_runtime::sim_host::SimWrite;
use crate::app::match_runtime::state::MatchState;
use crate::app::persistence::options_profile::RetailOptionsProfile;
use crate::i18n::{tr, tr_fill};
use crate::sim::cheats::ra2hd_trainer::{TrainerCommand, TrainerSave, TrainerSettings};
use crate::sim::cheats::{DebugSessionContext, TrainerAction};
use crate::ui::main_menu_dialogs::options::ra2hd_trainer::TrainerAmount;

fn offline(match_state: &MatchState) -> bool {
    ui::offline(
        match_state.session_mode(),
        match_state.live_network.is_some(),
    )
}

/// The rules the match's pages read now.
fn active_rules(state: &AppState) -> Option<&crate::rules::ruleset::RuleSet> {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    crate::app::shell_rules::active_rules(
        rules_source,
        &state.shell_rules,
        state.match_state.sim_runtime.rules(),
    )
}

/// The bar's trainer cells in frame pixels, for the pointer.
fn cells_in_frame(state: &AppState) -> Vec<(BarCell, [i32; 4])> {
    bar::cells_in_frame(
        &state.platform,
        &state.renderer,
        state.frontend.chrome.screen(),
        state.match_state.presentation_view(),
        active_rules(state),
        &state.settings,
    )
}

/// The middle of the bar's `index`th trainer cell in frame pixels, for the
/// test switch's pointer step (`app::ra2hd_trainer_test`).
/// Also returns the cell's tooltip text.
pub fn cell_center(state: &AppState, index: usize) -> Option<(f32, f32, String)> {
    let (cell, [x, y, w, h]) = *cells_in_frame(state).get(index)?;
    Some((
        x as f32 + w as f32 / 2.0,
        y as f32 + h as f32 / 2.0,
        bar::tip_text(cell, &state.settings),
    ))
}

fn cell_under_pointer(state: &AppState) -> Option<BarHit> {
    bar::cell_under_pointer(
        &state.platform,
        &state.renderer,
        state.frontend.chrome.screen(),
        state.match_state.presentation_view(),
        active_rules(state),
        &state.settings,
    )
}

/// Why the trainer cannot take a command now, as a label; None when it can.
fn refusal(match_state: &MatchState, settings: &RetailOptionsProfile) -> Option<&'static str> {
    refusal_of(Gate {
        enabled: settings.ra2hd_trainer(),
        replay: match_state.match_diagnostics.is_replay_playback(),
        offline: offline(match_state),
        held: match_state.control.frame_stopped()
            || match_state.paused()
            || match_state.scenario_outcome.is_some()
            // The match has ended (an abort's EXIT clears the outcome): its
            // log is sealed with nothing after the last frame.
            || match_state.scenario_exit.is_some()
            || match_state.is_input_locked()
            || crate::app::App::house_outcome_wait_pending(&match_state.sim_runtime),
        available: match_state
            .sim_runtime
            .runtime()
            .is_some_and(|runtime| runtime.simulation.trainer_available()),
    })
}

/// The facts [`refusal`] decides on.
#[derive(Debug, Clone, Copy)]
struct Gate {
    /// The Options page's master switch.
    enabled: bool,
    /// The match is a replay playing back.
    replay: bool,
    /// An offline skirmish or campaign mission.
    offline: bool,
    /// The match cannot take input now (stopped, paused, ended, locked).
    held: bool,
    /// The simulation admits trainer commands.
    available: bool,
}

fn refusal_of(gate: Gate) -> Option<&'static str> {
    if !gate.enabled {
        Some("VERA:RA2HDTrainerDisabled")
    } else if gate.replay {
        Some("VERA:RA2HDTrainerReplay")
    } else if !gate.offline {
        Some("VERA:RA2HDTrainerNetwork")
    } else if gate.held || !gate.available {
        Some("VERA:RA2HDTrainerUnavailable")
    } else {
        None
    }
}

/// Runs every frame before tick admission: admits the trainer for an
/// offline match, refuses it in a network one, and ends what the master
/// switch turned off.
pub fn service(state: &mut AppState) {
    admit(state);
    // What the hotkey dispatch handed over (a key, or a layout's button
    // bound to a trainer command): run with the whole state at hand.
    // The Cheat Panel's buttons for these functions come this way too, and
    // its status line says the same.
    for item in state.match_state.input.ra2hd_trainer_mut().take_queued() {
        let message = activate(state, item);
        let panel = state.match_state.cheat_panel_mut();
        if panel.is_open() && !message.is_empty() {
            panel.set_status(message);
        }
    }
}

/// The trainer's say in the debug context, which VERA's Cheat Panel
/// service writes: an offline match keeps `Offline` while the master
/// switch is on, and after it goes off until the recorded Reset has ended
/// what was running.
pub fn keeps_session(settings: &RetailOptionsProfile, match_state: &MatchState) -> bool {
    settings.ra2hd_trainer()
        || match_state
            .sim_runtime
            .runtime()
            .is_some_and(|runtime| runtime.simulation.ra2hd_trainer_engaged())
}

fn admit(state: &mut AppState) {
    let match_state = &mut state.match_state;
    if match_state.match_diagnostics.is_replay_playback() {
        match_state.input.ra2hd_trainer_mut().set_capture(false);
        return;
    }
    let Some(runtime) = match_state.sim_runtime.runtime() else {
        return;
    };
    // The context is VERA's to write (`cheat_panel_runtime::service`, with
    // `keeps_session` as the trainer's say in it): a second writer would
    // drop the trainer's state at every change of hands.
    let sim = &runtime.simulation;
    let settings = sim.ra2hd_trainer_settings();
    let protected = sim.ra2hd_protected_count() != 0;
    if !state.settings.ra2hd_trainer() {
        state.match_state.input.ra2hd_trainer_mut().set_capture(false);
        // The switch went off with effects running, the bar's or the Cheat
        // Panel's: end them through the recorded path, as the Reset button
        // does. The panel's granted powers go with the context's drop.
        if (settings != TrainerSettings::default() || protected) && can_send(state) {
            let _ = send(state, TrainerCommand::Reset);
        }
    } else if state.match_state.input.ra2hd_trainer().capture()
        && refusal(&state.match_state, &state.settings).is_some()
    {
        state.match_state.input.ra2hd_trainer_mut().set_capture(false);
    }
    // A running switch takes an amount changed on the Options page at once,
    // not only when it is next turned on. Only a change is taken: the Cheat
    // Panel sets the credits target and the damage scale as well, and its
    // amounts stay until the page's change.
    if refusal(&state.match_state, &state.settings).is_some() {
        return;
    }
    let options = state.settings.ra2hd_trainer_options();
    let Some(seen) = state
        .match_state
        .input
        .ra2hd_trainer_mut()
        .see_options(options)
    else {
        return;
    };
    let changed = |amount| seen.get(amount) != options.get(amount);
    let Some(current) = state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| runtime.simulation.ra2hd_trainer_settings())
    else {
        return;
    };
    let mut wanted = current;
    if wanted.fast_units_seconds != 0 && changed(TrainerAmount::FastUnits) {
        wanted.fast_units_seconds = options.get(TrainerAmount::FastUnits) as u8;
    }
    if wanted.flags.infinite_money && changed(TrainerAmount::Credits) {
        wanted.flags.money_target = options.get(TrainerAmount::Credits);
    }
    if wanted.flags.damage_scale > 1 && changed(TrainerAmount::Damage) {
        wanted.flags.damage_scale = options.get(TrainerAmount::Damage) as u16;
    }
    if wanted != current {
        let _ = send(state, TrainerCommand::Settings(wanted));
    }
}

/// [`refusal`] without the master switch, for the switch's own reset.
fn can_send(state: &AppState) -> bool {
    let match_state = &state.match_state;
    !match_state.control.frame_stopped()
        && !match_state.paused()
        && match_state.scenario_outcome.is_none()
        && match_state.scenario_exit.is_none()
        && match_state
            .sim_runtime
            .runtime()
            .is_some_and(|runtime| runtime.simulation.trainer_available())
}

/// Apply `command` and record it in the replay log at this boundary, as
/// VERA's skirmish cheats do.
fn send(state: &mut AppState, command: TrainerCommand) -> Result<(), &'static str> {
    use crate::app::match_runtime::{sim_tick, sim_tick_driver};
    sim_tick_driver::finish_threaded_frame(state);
    let match_state = &mut state.match_state;
    sim_tick::prepare_replay_recording(
        &match_state.sim_runtime,
        &match_state.session,
        &match_state.startup,
        &mut match_state.match_diagnostics,
        match_state.map_meta.source(),
        match_state.map_meta.hash(),
        match_state
            .live_network
            .as_ref()
            .is_some_and(|live| live.dispatches_every_frame()),
        &state.process_assets,
    );
    // The first change of a world no trainer touched: from here the log
    // carries every change, until one of VERA's own cheats, which it does
    // not record, ends it (`MatchDiagnosticsState::ra2hd_cheat_ends_log`).
    if match_state
        .sim_runtime
        .runtime()
        .is_some_and(|runtime| !runtime.simulation.trainer_modified())
    {
        match_state.match_diagnostics.ra2hd_note_trainer_recorded();
    }
    let Some(runtime) = match_state.sim_runtime.write_sim(SimWrite::Command) else {
        return Err("VERA:RA2HDTrainerUnavailable");
    };
    let result = match match_state.match_diagnostics.replay_log_mut() {
        Some(log) => {
            log.apply_ra2hd_trainer(&mut runtime.simulation, &runtime.resources.rules, command)
        }
        None => runtime
            .simulation
            .apply_ra2hd_trainer(&command, &runtime.resources.rules),
    };
    result.map_err(|error| match error {
        crate::sim::cheats::DebugToolsError::Refused => "VERA:RA2HDTrainerRefused",
        _ => "VERA:RA2HDTrainerUnavailable",
    })
}

fn selected(match_state: &MatchState) -> Vec<u64> {
    let Some(runtime) = match_state.sim_runtime.runtime() else {
        return Vec::new();
    };
    super::dispatch::selected_stable_ids_in_order(
        Some(&runtime.simulation),
        Some(&runtime.resources.rules),
        match_state.input.selection_order(),
        match_state.input.selection_order_pending(),
    )
}

/// A bar button or a keyboard command: run `item` and say what it did on
/// the message line; that text.
pub fn activate(state: &mut AppState, item: TrainerItem) -> String {
    let message = match run(state, item) {
        Ok(message) => message,
        Err(reason) => tr(reason),
    };
    if !message.is_empty() {
        post(state, &message);
    }
    message
}

fn run(state: &mut AppState, item: TrainerItem) -> Result<String, &'static str> {
    if let Some(reason) = refusal(&state.match_state, &state.settings) {
        return Err(reason);
    }
    let options = state.settings.ra2hd_trainer_options();
    let current = state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| runtime.simulation.ra2hd_trainer_settings())
        .unwrap_or_default();
    let toggled = |mut settings: TrainerSettings| -> TrainerSettings {
        let flags = &mut settings.flags;
        match item {
            TrainerItem::KeepMinimum => {
                flags.infinite_money = !flags.infinite_money;
                flags.money_target = options.get(TrainerAmount::Credits);
            }
            TrainerItem::FullPower => flags.infinite_power = !flags.infinite_power,
            TrainerItem::Invincible => flags.invincible = !flags.invincible,
            TrainerItem::DamageBoost => {
                flags.damage_scale = if flags.damage_scale > 1 {
                    0
                } else {
                    options.get(TrainerAmount::Damage) as u16
                };
            }
            TrainerItem::InstantBuild => flags.instant_build = !flags.instant_build,
            TrainerItem::AllTech => flags.tech_all = !flags.tech_all,
            TrainerItem::TechBoost => flags.tech_boost = !flags.tech_boost,
            TrainerItem::BuildAnywhere => flags.build_anywhere = !flags.build_anywhere,
            TrainerItem::FastUnits => {
                settings.fast_units_seconds = if settings.fast_units_seconds != 0 {
                    0
                } else {
                    options.get(TrainerAmount::FastUnits) as u8
                };
            }
            // One switch with the Cheat Panel's instant recharge. The
            // fork's own flag stays for the saves and replays that hold it.
            TrainerItem::FastRecharge => {
                let on = settings.fast_recharge || flags.instant_superweapons;
                flags.instant_superweapons = !on;
                settings.fast_recharge = false;
            }
            _ => {}
        }
        settings
    };
    let command = match item {
        TrainerItem::AddCredits => {
            TrainerCommand::AddCredits(options.get(TrainerAmount::AddCredits))
        }
        TrainerItem::SetCredits => TrainerCommand::SetCredits(options.get(TrainerAmount::Credits)),
        TrainerItem::HealSelected | TrainerItem::Protect | TrainerItem::Unprotect => {
            let targets = selected(&state.match_state);
            if targets.is_empty() {
                return Err("VERA:RA2HDTrainerNoSelection");
            }
            match item {
                TrainerItem::HealSelected => TrainerCommand::Heal { targets },
                TrainerItem::Protect => TrainerCommand::Protect { targets },
                _ => TrainerCommand::Unprotect { targets },
            }
        }
        TrainerItem::HealAll => TrainerCommand::Action(TrainerAction::HealAll),
        TrainerItem::VeteranAll => TrainerCommand::Action(TrainerAction::VeteranAll),
        TrainerItem::SuperweaponsReady => TrainerCommand::Action(TrainerAction::SuperweaponsReady),
        TrainerItem::ClearProtection => TrainerCommand::ClearProtection,
        TrainerItem::Reveal => TrainerCommand::Reveal,
        TrainerItem::Win => TrainerCommand::Win,
        TrainerItem::Reset => {
            state.match_state.input.ra2hd_trainer_mut().set_capture(false);
            TrainerCommand::Reset
        }
        TrainerItem::Capture => {
            let armed = state.match_state.input.ra2hd_trainer_mut().toggle_capture();
            return Ok(tr(if armed {
                "VERA:RA2HDTrainerCaptureArmed"
            } else {
                "VERA:RA2HDTrainerCaptureCancelled"
            }));
        }
        _ => TrainerCommand::Settings(toggled(current)),
    };
    send(state, command)?;
    Ok(feedback(state, item))
}

/// What the message line says after `item` ran.
fn feedback(state: &AppState, item: TrainerItem) -> String {
    let name = item_label(item, &state.settings);
    if !item.is_toggle() {
        return tr_fill("VERA:RA2HDTrainerDone", &[("name", &name)]);
    }
    let settings = state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| runtime.simulation.ra2hd_trainer_settings())
        .unwrap_or_default();
    let on = toggle_on(
        item,
        &settings,
        state.match_state.input.ra2hd_trainer().capture(),
    );
    tr_fill(
        if on {
            "VERA:RA2HDTrainerTurnedOn"
        } else {
            "VERA:RA2HDTrainerTurnedOff"
        },
        &[("name", &name)],
    )
}

fn post(state: &mut AppState, text: &str) {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    let mut ctx = state.match_state.message_ctx(
        &state.platform,
        &state.renderer,
        &state.diag,
        &state.frontend,
        rules_source,
        &state.shell_rules,
        &state.settings,
    );
    super::messages::post_selection_navigation_text(&mut ctx, text);
}

/// The pointer's buttons, before the chrome: a trainer cell on the bar, or a
/// capture target on the battlefield. True when the trainer took the edge.
pub fn mouse_button(
    state: &mut AppState,
    button: winit::event::MouseButton,
    pressed: bool,
) -> bool {
    use winit::event::MouseButton;
    let hit = cell_under_pointer(state);
    let ui_pressed = state.match_state.input.ra2hd_trainer().pressed();
    match (button, pressed, hit) {
        (MouseButton::Left, true, Some(hit)) => {
            state.match_state.input.ra2hd_trainer_mut().set_pressed(Some(hit));
            return true;
        }
        (MouseButton::Left, false, _) if ui_pressed.is_some() => {
            state.match_state.input.ra2hd_trainer_mut().set_pressed(None);
            if hit == ui_pressed {
                match hit {
                    // A tab opens its group's pop-up; the open one's tab
                    // closes it.
                    Some(BarHit::Tab(index)) => {
                        state.match_state.input.ra2hd_trainer_mut().click_tab(index);
                    }
                    Some(BarHit::Page(_)) => {
                        state.match_state.input.ra2hd_trainer_mut().click_page();
                    }
                    Some(BarHit::Item(item)) => {
                        activate(state, item);
                    }
                    Some(BarHit::Panel) => {
                        let screen = state.frontend.chrome.screen();
                        let refused =
                            toggle_panel(&mut state.match_state, screen, &state.settings);
                        if let Some(reason) = refused {
                            post(state, &tr(reason));
                        }
                    }
                    None => {}
                }
            }
            return true;
        }
        // Where the tabs do not fit: the next group, opened.
        (MouseButton::Right, true, Some(BarHit::Page(_))) => {
            state.match_state.input.ra2hd_trainer_mut().next_page();
            return true;
        }
        (MouseButton::Right, _, Some(_)) => return true,
        _ => {}
    }
    if !state.match_state.input.ra2hd_trainer().capture() {
        return false;
    }
    match (button, pressed) {
        (MouseButton::Left, true) => {
            let message = match capture_target(state) {
                Some(target) => capture_now(state, target),
                None => tr("VERA:RA2HDTrainerCaptureTarget"),
            };
            post(state, &message);
            true
        }
        (MouseButton::Right, true) => {
            state.match_state.input.ra2hd_trainer_mut().set_capture(false);
            post(state, &tr("VERA:RA2HDTrainerCaptureCancelled"));
            true
        }
        (MouseButton::Left | MouseButton::Right, false) => true,
        _ => false,
    }
}

/// The bar's Cheat Panel button: what Ctrl+Alt+C does; why not, when it
/// cannot.
fn toggle_panel(
    match_state: &mut MatchState,
    screen: &crate::ui::game_screen::GameScreen,
    settings: &RetailOptionsProfile,
) -> Option<&'static str> {
    let reason = refusal(match_state, settings);
    if reason.is_none() {
        let facts = match_state.cheat_admission_facts();
        let panel = match_state.cheat_panel_mut();
        crate::app::cheat_panel_runtime::toggle_open(screen, facts, panel, settings);
    }
    reason
}

/// Take `target` in capture mode and leave the mode; what the message line
/// says.
pub fn capture_now(state: &mut AppState, target: u64) -> String {
    state.match_state.input.ra2hd_trainer_mut().set_capture(false);
    match send(state, TrainerCommand::Capture { target }) {
        Ok(()) => tr("VERA:RA2HDTrainerCaptured"),
        Err(reason) => tr(reason),
    }
}

/// The object under the pointer that capture would take.
fn capture_target(state: &AppState) -> Option<u64> {
    let match_state = &state.match_state;
    ui::capture_target(
        &state.platform,
        &state.renderer,
        state.frontend.chrome.screen(),
        &match_state.input,
        match_state.match_presentation.sidebar_layout_spec(),
        match_state.pointer_over_chrome(),
        PickWorld {
            config: &state.config,
            sim_runtime: &match_state.sim_runtime,
            painted_anchors: match_state
                .match_presentation
                .effects()
                .unit_motion()
                .painted_anchors(),
            sandbox_full_visibility: match_state.control.sandbox_full_visibility(),
        },
        active_rules(state),
        &state.settings,
    )
}

/// After a save is loaded: put the trainer state its trailer carries back,
/// through the recorded path so the new replay segment starts with it.
pub fn restore_after_load(state: &mut AppState, path: &std::path::Path) {
    let Some(save) = crate::app::persistence::ra2hd_trainer_save::read_trailer(path) else {
        return;
    };
    if save.is_empty() || !offline(&state.match_state) {
        return;
    }
    if let Some(runtime) = state.match_state.sim_runtime.write_sim(SimWrite::Debug) {
        runtime
            .simulation
            .set_debug_session_context(DebugSessionContext::Offline);
    }
    if let Err(reason) = send(state, TrainerCommand::Restore(save)) {
        log::warn!(
            "Trainer state of {} was not restored: {reason}",
            path.display()
        );
    } else {
        log::info!("Trainer state restored from {}", path.display());
    }
}

/// What a save of the running world carries for the trainer.
pub fn save_state(sim: &crate::sim::world::Simulation) -> Option<TrainerSave> {
    let save = sim.ra2hd_trainer_save();
    (!save.is_empty()).then_some(save)
}

/// A save's description, with the trainer's mark when it changed the game.
pub fn marked_description(sim: &crate::sim::world::Simulation, name: &str) -> String {
    let mark = tr("VERA:RA2HDTrainerSaveMark");
    if !sim.trainer_modified() || name.ends_with(&mark) {
        return name.to_owned();
    }
    format!("{name} {mark}")
}

#[cfg(all(test, tests_app_input_d_z))]
mod tests {
    use super::{Gate, refusal_of};

    const OPEN: Gate = Gate {
        enabled: true,
        replay: false,
        offline: true,
        held: false,
        available: true,
    };

    #[test]
    fn replay_playback_and_network_games_refuse_the_trainer() {
        assert_eq!(refusal_of(OPEN), None);
        let replay = Gate {
            replay: true,
            ..OPEN
        };
        assert_eq!(refusal_of(replay), Some("VERA:RA2HDTrainerReplay"));
        // A replay of an offline game is still refused as a replay.
        assert_eq!(
            refusal_of(Gate {
                offline: true,
                ..replay
            }),
            Some("VERA:RA2HDTrainerReplay")
        );
        assert_eq!(
            refusal_of(Gate {
                offline: false,
                ..OPEN
            }),
            Some("VERA:RA2HDTrainerNetwork")
        );
        assert_eq!(
            refusal_of(Gate {
                enabled: false,
                replay: true,
                ..OPEN
            }),
            Some("VERA:RA2HDTrainerDisabled")
        );
        for gate in [
            Gate { held: true, ..OPEN },
            Gate {
                available: false,
                ..OPEN
            },
        ] {
            assert_eq!(refusal_of(gate), Some("VERA:RA2HDTrainerUnavailable"));
        }
    }
}
