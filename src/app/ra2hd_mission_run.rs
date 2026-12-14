//! RA2 HD fork: the campaign mission run's switches (topic 30), for hidden
//! `-SPAWN` runs only; nothing here runs without them.
//!
//! - `VERA20K_RA2HD_TRIGGER_LOG=1|<path>` records VERA's trigger trace
//!   (`Simulation::record_trigger_springs`) from the mission's first frame
//!   and appends it to `trigger_log.jsonl` beside spawn.ini (or `<path>`):
//!   one JSON line per Trigger spring (its frame, TriggerType ID, Tag,
//!   actor, cell and each action with whether it was handled) and per
//!   global or local variable change. A `start` line opens each mission,
//!   also one that follows a win or a loaded save.
//! - `VERA20K_RA2HD_EXIT_AT_OUTCOME=1` ends the launch when the local house
//!   wins or loses, before the movies, the score page and the next mission
//!   or the replay prompt; `spawn_result.json` and the exit code (10 won,
//!   11 lost) carry the result, and the log gets an `outcome` line.
//!
//! The trace only observes the simulation, so a run with these switches
//! plays the same as one without.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::app::AppState;
use crate::app::match_runtime::sim_host::SimWrite;

/// Frames between drains of the trace into the log.
const DRAIN_FRAMES: u32 = 15;

struct TriggerLog {
    file: std::io::BufWriter<std::fs::File>,
    last_drain: u32,
}

fn trigger_log() -> Option<&'static Mutex<TriggerLog>> {
    static LOG: OnceLock<Option<Mutex<TriggerLog>>> = OnceLock::new();
    LOG.get_or_init(|| {
        let value = std::env::var("VERA20K_RA2HD_TRIGGER_LOG").ok()?;
        let value = value.trim();
        if value.is_empty() || value == "0" {
            return None;
        }
        let path = if value == "1" {
            "trigger_log.jsonl"
        } else {
            value
        };
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            Ok(file) => Some(Mutex::new(TriggerLog {
                file: std::io::BufWriter::new(file),
                last_drain: 0,
            })),
            Err(error) => {
                log::error!("Mission run: could not open the trigger log {path}: {error}");
                None
            }
        }
    })
    .as_ref()
}

fn exit_at_outcome() -> bool {
    static EXIT: OnceLock<bool> = OnceLock::new();
    *EXIT.get_or_init(|| {
        std::env::var("VERA20K_RA2HD_EXIT_AT_OUTCOME").is_ok_and(|value| value.trim() == "1")
    })
}

fn write_line(log: &mut TriggerLog, line: &serde_json::Value) {
    if let Err(error) = writeln!(log.file, "{line}") {
        log::error!("Mission run: could not write the trigger log: {error}");
    }
}

/// Arm the trace on each new mission and drain it every [`DRAIN_FRAMES`].
pub fn service(state: &mut AppState) {
    if let Some(log) = trigger_log() {
        drain(state, log, false);
    }
}

fn drain(state: &mut AppState, log: &Mutex<TriggerLog>, force: bool) {
    let Ok(mut log) = log.lock() else {
        return;
    };
    let Some((frame, recording, map)) = state.match_state.sim_runtime.runtime().map(|runtime| {
        let sim = &runtime.simulation;
        (
            sim.session().binary_frame(),
            sim.trigger_trace_recording(),
            sim.session().map_name().to_owned(),
        )
    }) else {
        return;
    };
    if recording && !force && frame < log.last_drain.saturating_add(DRAIN_FRAMES) {
        return;
    }
    let Some(runtime) = state.match_state.sim_runtime.write_sim(SimWrite::Debug) else {
        return;
    };
    let sim = &mut runtime.simulation;
    if !recording {
        sim.record_trigger_springs(true);
        write_line(
            &mut log,
            &serde_json::json!({"type": "start", "map": map, "frame": frame}),
        );
    }
    let (springs, events) = sim.take_trigger_trace();
    for spring in springs {
        let mut line = serde_json::json!(spring);
        line["type"] = "spring".into();
        write_line(&mut log, &line);
    }
    for event in events {
        if let crate::sim::trigger_runtime::TriggerTraceEvent::Variable {
            binary_frame,
            global,
            index,
            set,
            ..
        } = event
        {
            write_line(
                &mut log,
                &serde_json::json!({
                    "type": "variable", "binary_frame": binary_frame,
                    "global": global, "index": index, "set": set,
                }),
            );
        }
    }
    log.last_drain = frame;
    let _ = log.file.flush();
}

/// With `VERA20K_RA2HD_EXIT_AT_OUTCOME=1`, end the launch at the local
/// house's outcome; true while that exit runs, so the score route waits.
pub fn end_at_outcome(state: &mut AppState, victory: bool) -> bool {
    if !exit_at_outcome() || !state.external_launch.is_external() {
        return false;
    }
    // The sim keeps ticking under the quit cascade and reports the outcome
    // again once the cascade has cleared, so the launch ends only once.
    static ENDED: AtomicBool = AtomicBool::new(false);
    if ENDED.swap(true, Ordering::Relaxed) {
        return true;
    }
    let frame = state
        .match_state
        .sim_runtime
        .runtime()
        .map_or(0, |runtime| runtime.simulation.session().binary_frame());
    let result = if victory { "won" } else { "lost" };
    log::info!("Mission run: the mission is {result} at frame {frame}; the launch ends");
    if let Some(log) = trigger_log() {
        drain(state, log, true);
        if let Ok(mut log) = log.lock() {
            write_line(
                &mut log,
                &serde_json::json!({"type": "outcome", "result": result, "frame": frame}),
            );
            let _ = log.file.flush();
        }
    }
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    crate::app::App::start_quit_cascade(
        &state.platform,
        &state.renderer,
        &state.diag,
        &mut state.frontend,
        &mut state.match_state,
        rules_source,
        &state.shell_rules,
        &state.process_assets,
        &state.strings,
        &mut state.audio,
        &state.settings,
    );
    true
}
