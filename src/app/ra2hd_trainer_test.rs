//! RA2 HD fork: the trainer's test switch (topic 29), for hidden `-SPAWN`
//! runs only; nothing here runs without it.
//!
//! `VERA20K_RA2HD_TRAINER_SCRIPT=<frame>:<step>,...` runs each step once the
//! match passes its frame, through the same path a bar button takes, and
//! logs the local house's state after it (`Trainer test:` lines). A step is
//! a trainer function by its name (`AddCredits`, `Win`, ...) or one of:
//! `SelectAll` (select the local house's objects), `CaptureFirst` (arm
//! capture and take the first object it would), `Save` (save the game),
//! `Load` (load that save again), `LoadFile:<path>` (load a save file), `Build:<type>` (queue one of a type, as a
//! sidebar click does), `Place:<type>` (place that finished building on the
//! nearest valid cell to the base), `Deploy` (deploy the local house's
//! first MCV), `PlaceFar:<type>` (the same, ten cells or more away), `PointTrainer:<n>`
//! (move the pointer onto the bar's n-th trainer button, for its tooltip),
//! `ClickTrainer:<n>` (the same, then a left click on it),
//! `Launch:<super weapon>` (fire it at the first capture target's cell) and
//! `Probe` (log only).

use std::sync::{Mutex, OnceLock};

use crate::app::AppState;
use crate::app::input::hotkeys::ra2hd_trainer::{ITEMS, TrainerItem};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Item(TrainerItem),
    SelectAll,
    CaptureFirst,
    Save,
    Load,
    LoadFile(std::path::PathBuf),
    Build(String),
    Place(String),
    PlaceFar(String),
    PointTrainer(usize),
    ClickTrainer(usize),
    Launch(String),
    Deploy,
    Probe,
}

fn parse_step(name: &str) -> Option<Step> {
    if let Some(type_id) = name.strip_prefix("Build:") {
        return Some(Step::Build(type_id.to_owned()));
    }
    if let Some(path) = name.strip_prefix("LoadFile:") {
        return Some(Step::LoadFile(path.into()));
    }
    if let Some(type_id) = name.strip_prefix("Place:") {
        return Some(Step::Place(type_id.to_owned()));
    }
    if let Some(type_id) = name.strip_prefix("PlaceFar:") {
        return Some(Step::PlaceFar(type_id.to_owned()));
    }
    if let Some(index) = name.strip_prefix("ClickTrainer:") {
        return index.parse().ok().map(Step::ClickTrainer);
    }
    if let Some(index) = name.strip_prefix("PointTrainer:") {
        return index.parse().ok().map(Step::PointTrainer);
    }
    if let Some(type_id) = name.strip_prefix("Launch:") {
        return Some(Step::Launch(type_id.to_owned()));
    }
    Some(match name {
        "SelectAll" => Step::SelectAll,
        "CaptureFirst" => Step::CaptureFirst,
        "Save" => Step::Save,
        "Load" => Step::Load,
        "Probe" => Step::Probe,
        "Deploy" => Step::Deploy,
        _ => Step::Item(
            ITEMS
                .iter()
                .copied()
                .find(|item| format!("{item:?}") == name)?,
        ),
    })
}

fn script() -> &'static [(u32, Step)] {
    static SCRIPT: OnceLock<Vec<(u32, Step)>> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        let Ok(value) = std::env::var("VERA20K_RA2HD_TRAINER_SCRIPT") else {
            return Vec::new();
        };
        value
            .split(',')
            .filter_map(|entry| {
                let (frame, step) = entry.trim().split_once(':')?;
                let parsed = frame.parse().ok().zip(parse_step(step.trim()));
                if parsed.is_none() {
                    log::warn!("Trainer test: cannot read step {entry:?}");
                }
                parsed
            })
            .collect()
    })
}

struct Progress {
    next: usize,
    saved: Option<std::path::PathBuf>,
    /// The last capture's target, which later probes describe.
    captured: Option<u64>,
}

fn progress() -> &'static Mutex<Progress> {
    static PROGRESS: Mutex<Progress> = Mutex::new(Progress {
        next: 0,
        saved: None,
        captured: None,
    });
    &PROGRESS
}

/// Run the steps whose frame the match has passed.
pub(crate) fn apply(state: &mut AppState) {
    let steps = script();
    if steps.is_empty() {
        return;
    }
    let Some(frame) = state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| u64::from(runtime.simulation.session().binary_frame()))
    else {
        return;
    };
    let Ok(mut progress) = progress().lock() else {
        return;
    };
    while let Some((at, step)) = steps.get(progress.next)
        && u64::from(*at) <= frame
    {
        progress.next += 1;
        let note = run(state, step, &mut progress);
        log_probe(state, frame, step, &note);
    }
}

fn run(state: &mut AppState, step: &Step, progress: &mut Progress) -> String {
    match step {
        Step::Item(item) => crate::app::input::ra2hd_trainer::activate(state, *item),
        Step::SelectAll => {
            // As a box selection commits: the ledger now, the Select command
            // for the simulation's selected bits.
            let (own, _) = targets(state);
            let count = own.len();
            let input = &mut state.match_state.input;
            input.selection_order = own.clone();
            input.selection_order_pending = true;
            if let Some(owner) =
                crate::app::input::commands::preferred_command_owner(&state.match_state.sim_runtime)
            {
                schedule(
                    state,
                    &owner,
                    crate::sim::command::Command::Select {
                        entity_ids: own,
                        additive: false,
                    },
                );
            }
            format!("selected {count}")
        }
        Step::CaptureFirst => {
            let (_, target) = targets(state);
            let armed = crate::app::input::ra2hd_trainer::activate(state, TrainerItem::Capture);
            match target {
                Some(target) => {
                    progress.captured = Some(target);
                    let before = describe_in(&state.match_state.sim_runtime, target);
                    format!(
                        "{armed} capture {target} ({before}): {}",
                        crate::app::input::ra2hd_trainer::capture_now(state, target)
                    )
                }
                None => "no capture target".to_string(),
            }
        }
        Step::Save => match crate::app::persistence::commands::save_game(
            &state.platform,
            &state.renderer,
            &state.frontend.screen,
            &mut state.match_state,
            &state.persistence,
            &state.settings,
            &state.audio,
            &state.diag,
            &state.process_assets,
            "Trainer test",
            None,
        ) {
            Ok(path) => {
                let note = format!("saved {}", path.display());
                progress.saved = Some(path);
                note
            }
            Err(error) => format!("save failed: {error}"),
        },
        Step::LoadFile(path) => {
            crate::app::persistence::commands::request_saved_game_load(
                &state.platform,
                &mut state.persistence,
                path.clone(),
            );
            format!("loading {}", path.display())
        }
        Step::Load => match progress.saved.clone() {
            Some(path) => {
                let note = format!("loading {}", path.display());
                crate::app::persistence::commands::request_saved_game_load(
                    &state.platform,
                    &mut state.persistence,
                    path,
                );
                note
            }
            None => "nothing saved".to_string(),
        },
        Step::Build(type_id) => {
            let rules_source = crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            );
            let mut sounds = crate::app::ui_sound::UiSounds::default();
            crate::app::input::commands::queue_build_by_type(
                &state.platform,
                &state.renderer,
                &state.diag,
                &state.frontend,
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
                &state.strings,
                &mut sounds,
                &state.settings,
                type_id,
                1,
            );
            format!("queued {type_id}")
        }
        Step::Place(type_id) | Step::PlaceFar(type_id) => {
            let near = if matches!(step, Step::Place(_)) {
                2
            } else {
                10
            };
            match place_cell(state, type_id, near) {
                Some((owner, type_ref, rx, ry)) => {
                    schedule(
                        state,
                        &owner,
                        crate::sim::command::Command::PlaceReadyBuilding {
                            type_id: type_ref,
                            rx,
                            ry,
                        },
                    );
                    format!("place {type_id} at {rx},{ry}")
                }
                None => format!("no cell for {type_id}"),
            }
        }
        Step::Launch(type_id) => {
            let owner = crate::app::input::commands::preferred_command_owner(
                &state.match_state.sim_runtime,
            );
            let (_, target) = targets(state);
            let aim = state.match_state.sim_runtime.runtime().and_then(|runtime| {
                let sim = &runtime.simulation;
                let entity = sim.entities().get(target?)?;
                Some((
                    sim.interner().get(type_id)?,
                    entity.position.rx(),
                    entity.position.ry(),
                ))
            });
            match (owner, aim) {
                (Some(owner), Some((sw_type_id, target_rx, target_ry))) => {
                    schedule(
                        state,
                        &owner,
                        crate::sim::command::Command::LaunchSuperWeapon {
                            sw_type_id,
                            target_rx,
                            target_ry,
                        },
                    );
                    format!("launch {type_id} at {target_rx},{target_ry}")
                }
                _ => format!("cannot launch {type_id}"),
            }
        }
        Step::Deploy => {
            let (own, _) = targets(state);
            let mcv = state.match_state.sim_runtime.runtime().and_then(|runtime| {
                let sim = &runtime.simulation;
                own.iter().copied().find(|&id| {
                    sim.entities().get(id).is_some_and(|entity| {
                        sim.interner().resolve(entity.type_ref()).ends_with("MCV")
                    })
                })
            });
            let owner = crate::app::input::commands::preferred_command_owner(
                &state.match_state.sim_runtime,
            );
            match (mcv, owner) {
                (Some(entity_id), Some(owner)) => {
                    schedule(
                        state,
                        &owner,
                        crate::sim::command::Command::DeployMcv { entity_id },
                    );
                    format!("deploy {entity_id}")
                }
                _ => "no MCV".to_string(),
            }
        }
        Step::PointTrainer(index) => point_trainer(state, *index),
        Step::ClickTrainer(index) => {
            // A left press and release over the cell, through the bar's
            // own mouse handler.
            let pointed = point_trainer(state, *index);
            let left = winit::event::MouseButton::Left;
            let down = crate::app::input::ra2hd_trainer::mouse_button(state, left, true);
            let up = crate::app::input::ra2hd_trainer::mouse_button(state, left, false);
            format!("{pointed}, click taken {down}/{up}")
        }
        Step::Probe => progress
            .captured
            .map(|target| {
                format!(
                    "captured {target}: {}",
                    describe_in(&state.match_state.sim_runtime, target)
                )
            })
            .unwrap_or_default(),
    }
}

fn schedule(state: &mut AppState, owner: &str, command: crate::sim::command::Command) {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    let mut sounds = crate::app::ui_sound::UiSounds::default();
    crate::app::input::commands::schedule_command(
        &state.platform,
        &state.renderer,
        &state.diag,
        &state.frontend,
        &mut state.match_state,
        rules_source,
        &state.shell_rules,
        &state.strings,
        &mut sounds,
        &state.settings,
        owner,
        command,
    );
}

/// The valid cell for `type_id` nearest the local house's first structure,
/// `near` cells away or more.
fn place_cell(
    state: &AppState,
    type_id: &str,
    near: i32,
) -> Option<(String, crate::sim::intern::InternedId, u16, u16)> {
    let owner =
        crate::app::input::commands::preferred_command_owner(&state.match_state.sim_runtime)?;
    let runtime = state.match_state.sim_runtime.runtime()?;
    let sim = &runtime.simulation;
    let rules = &runtime.resources.rules;
    let (own, _) = sim.ra2hd_trainer_test_targets(rules);
    let base = own.iter().find_map(|&id| {
        let entity = sim.entities().get(id)?;
        (entity.category() == crate::map::entities::EntityCategory::Structure).then(|| {
            (
                i32::from(entity.position.rx()),
                i32::from(entity.position.ry()),
            )
        })
    })?;
    for radius in near..near + 24 {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs() != radius && dy.abs() != radius {
                    continue;
                }
                let (Ok(rx), Ok(ry)) = (u16::try_from(base.0 + dx), u16::try_from(base.1 + dy))
                else {
                    continue;
                };
                let valid = crate::sim::production::placement_preview_for_owner_with_overlays(
                    sim,
                    rules,
                    &owner,
                    type_id,
                    rx,
                    ry,
                    Some(rules.overlay_registry()),
                )
                .is_some_and(|preview| preview.valid);
                if valid {
                    return Some((owner, sim.interner().get(type_id)?, rx, ry));
                }
            }
        }
    }
    None
}

fn targets(state: &AppState) -> (Vec<u64>, Option<u64>) {
    state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| {
            runtime
                .simulation
                .ra2hd_trainer_test_targets(&runtime.resources.rules)
        })
        .unwrap_or_default()
}

/// Move the pointer to the middle of the bar's `index`th trainer cell, as a
/// mouse move there does, so its tooltip shows.
fn point_trainer(state: &mut AppState, index: usize) -> String {
    let Some((x, y, tip)) = crate::app::input::ra2hd_trainer::cell_center(state, index) else {
        return format!("no trainer cell {index}");
    };
    let (wx, wy) = state
        .renderer
        .tactical_zoom(&state.frontend.screen)
        .map_or((x, y), |zoom| zoom.source_to_window(x, y));
    state.platform.pointer.enter_client();
    crate::app::state::set_cursor_from_window(
        &state.platform,
        &state.renderer,
        &state.frontend.screen,
        &mut state.match_state.input,
        wx,
        wy,
    );
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    crate::app::input::tooltips::on_mouse_move(
        &state.platform,
        &state.config,
        &state.renderer,
        &state.diag,
        &state.frontend,
        &mut state.match_state,
        rules_source,
        &state.shell_rules,
        &state.strings,
        &state.settings,
    );
    format!("pointer at {x},{y} on {tip:?}")
}

fn describe_in(host: &crate::app::match_runtime::sim_host::SimHost, id: u64) -> String {
    host.runtime()
        .map(|runtime| describe(&runtime.simulation, id))
        .unwrap_or_default()
}

/// An object's type and owner, for the log.
fn describe(sim: &crate::sim::world::Simulation, id: u64) -> String {
    sim.entities().get(id).map_or_else(
        || "gone".to_string(),
        |entity| {
            format!(
                "{} of {} alive {}",
                sim.interner().resolve(entity.type_ref()),
                sim.interner().resolve(entity.owner()),
                entity.lifecycle.object_alive()
            )
        },
    )
}

fn log_probe(state: &AppState, frame: u64, step: &Step, note: &str) {
    let Some(runtime) = state.match_state.sim_runtime.runtime() else {
        return;
    };
    let sim = &runtime.simulation;
    let rules = &runtime.resources.rules;
    let owner =
        crate::app::input::commands::preferred_command_owner(&state.match_state.sim_runtime)
            .unwrap_or_default();
    let queue: Vec<String> = crate::sim::production::queue_view_for_owner(sim, rules, &owner)
        .iter()
        .map(|item| format!("{}={:?}", sim.interner().resolve(item.type_id), item.state))
        .collect();
    let ready = crate::sim::production::ready_buildings_for_owner(
        sim.interner(),
        sim.production(),
        rules,
        &owner,
    )
    .len();
    let options = crate::sim::production::build_options_for_owner(sim, rules, &owner)
        .iter()
        .filter(|option| option.enabled)
        .count();
    let power = crate::sim::production::power_balance_for_owner(sim, rules, &owner);
    let ms = &state.match_state;
    let presentation = &ms.match_presentation;
    log::info!(
        "Trainer test: frame {frame} queue {queue:?} ready_buildings {ready} \
         buildable {options} power {power:?} held: stopped {} menu {} local_paused {} \
         debug_pause {} multiplayer_pause {} input_locked {} scenario_paused {} \
         outcome_wait {} radar_movie {}",
        ms.frame_stopped,
        presentation.in_game_menu.is_open(),
        ms.local_paused(),
        ms.debug_pause,
        ms.multiplayer_paused(),
        sim.session().input_locked(),
        sim.session().scenario_paused(),
        crate::app::App::house_outcome_wait_pending(&ms.sim_runtime),
        presentation
            .radar_anim
            .as_ref()
            .is_some_and(|radar| radar.movie_pause()),
    );
    log::info!(
        "Trainer test: frame {frame} step {step:?} {note} | probe {:?} settings {:?} protected {} \
         context {:?} available {} capture {} outcome {:?}",
        sim.ra2hd_trainer_probe(),
        sim.ra2hd_trainer_settings(),
        sim.ra2hd_protected_count(),
        sim.ra2hd_trainer_context(),
        sim.trainer_available(),
        state.match_state.input.ra2hd_trainer.capture(),
        state.match_state.scenario_outcome,
    );
}
