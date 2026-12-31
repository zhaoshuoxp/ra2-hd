//! RA2 HD fork (tools/ra2hd/README.md, topic 47): a campaign mission waits
//! for its radar movies.
//!
//! - **A result waits for its last words.** The original game routes a
//!   mission's victory or defeat once the House's SavourDelay and its outcome
//!   voice wait end, and the teardown that follows clears the radar movie
//!   queue and fades the audio: a radar movie or a spoken line still running
//!   is cut (RA2 Allied 3, the President's radar movie). Here the router
//!   leaves the published result alone while a radar movie is queued or
//!   playing, or a voice line (EVA or a character's speech) is playing or
//!   queued, so the mission ends once they are done; [`MAX_RESULT_WAIT_MS`]
//!   bounds the wait. The world stopped on the frame that published the
//!   result, so nothing else happens meanwhile; the score page's clock stops
//!   when the wait opens.
//! - **A pausing clip stops the world from its request.** The original game
//!   takes a pausing radar movie's scenario pause only when the clip starts
//!   to play (`0x00657C24`), once the radar has opened for it; until then
//!   the world runs on, and a trigger timer can end first (YR Allied 1: the
//!   time shift and the new map came before "the time machine has enough
//!   power" played out). Here the world takes no frame while such a clip
//!   heads the queue unstarted, so its pause covers it from the request;
//!   the radar keeps opening, as it does under the scenario pause, and
//!   [`MAX_CLIP_START_MS`] bounds the wait.
//!
//! Skirmish and network matches run as the original does.

use std::sync::Mutex;

use crate::app::AppState;
use crate::app::match_runtime::state::MatchState;

/// The longest a result waits for its movie and lines.
pub const MAX_RESULT_WAIT_MS: u64 = 90_000;

/// The longest the world waits for a pausing clip to start.
pub const MAX_CLIP_START_MS: u64 = 10_000;

/// One published result's wait, by the simulation tick it was published on
/// (the world runs no further tick while it waits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Hold {
    tick: u64,
    since_ms: u64,
    released: bool,
}

#[derive(Debug, Default)]
struct Waits {
    result: Option<Hold>,
    /// Since when the world has waited for a pausing clip to start.
    clip_since_ms: Option<u64>,
    /// The bound ended the current clip wait.
    clip_timed_out: bool,
}

static WAITS: Mutex<Waits> = Mutex::new(Waits {
    result: None,
    clip_since_ms: None,
    clip_timed_out: false,
});

fn waits() -> std::sync::MutexGuard<'static, Waits> {
    WAITS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// What the router does with the result this pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Nothing to wait for: route it now.
    Route,
    /// The wait opens: leave the result alone.
    Open,
    /// The wait goes on.
    Wait,
    /// The movie and lines are done: route it now.
    Done,
    /// [`MAX_RESULT_WAIT_MS`] passed: route it now.
    TimedOut,
}

fn step(hold: &mut Option<Hold>, tick: u64, wall_ms: u64, outstanding: bool) -> Step {
    match hold {
        Some(open) if open.tick == tick => {
            if open.released {
                Step::Route
            } else if wall_ms.saturating_sub(open.since_ms) >= MAX_RESULT_WAIT_MS {
                open.released = true;
                Step::TimedOut
            } else if outstanding {
                Step::Wait
            } else {
                open.released = true;
                Step::Done
            }
        }
        _ => {
            *hold = Some(Hold {
                tick,
                since_ms: wall_ms,
                released: !outstanding,
            });
            if outstanding { Step::Open } else { Step::Route }
        }
    }
}

/// Whether the outcome router must leave the local House's published
/// campaign result alone this pass.
pub fn holds(state: &mut AppState, wall_ms: u64) -> bool {
    // A cooperative campaign's peers leave the world together.
    if state.match_state.live_network.is_some() {
        return false;
    }
    let Some(tick) = state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| &runtime.simulation)
        .filter(|sim| sim.session().uses_campaign_world())
        .map(|sim| sim.session().tick())
    else {
        return false;
    };
    let movie = crate::app::radar_movie::has_pending(&state.match_state.match_presentation);
    let voices = match (
        &mut state.audio.sfx_player,
        state.process_assets.manager(),
        state.process_assets.audio_catalog(),
    ) {
        (Some(sfx), Some(assets), Some(catalog)) => {
            sfx.pump_and_check_voices(catalog.eva(), assets, catalog.index())
        }
        _ => false,
    };
    let step = step(&mut waits().result, tick, wall_ms, movie || voices);
    match step {
        Step::Route => false,
        Step::Open => {
            log::info!(
                "RA2 HD: the mission result waits for its radar movie ({movie}) and voice lines ({voices})"
            );
            state.match_state.scenario_elapsed_clock.pause(wall_ms);
            true
        }
        Step::Wait => true,
        Step::Done => {
            log::info!("RA2 HD: the radar movie and voice lines are done; the mission ends");
            false
        }
        Step::TimedOut => {
            log::warn!(
                "RA2 HD: the radar movie or voice lines still run after {MAX_RESULT_WAIT_MS} ms; the mission ends"
            );
            false
        }
    }
}

/// Whether the world waits, from `since_ms`, for a pausing clip to start.
fn clip_wait(since: &mut Option<u64>, waiting: bool, wall_ms: u64) -> bool {
    if !waiting {
        *since = None;
        return false;
    }
    let started = *since.get_or_insert(wall_ms);
    wall_ms.saturating_sub(started) < MAX_CLIP_START_MS
}

/// Whether the world takes no frame this pass: a pausing radar movie heads
/// a campaign mission's queue and has not started yet.
pub fn world_waits_for_clip(match_state: &MatchState, wall_ms: u64) -> bool {
    let campaign = match_state
        .sim_runtime
        .runtime()
        .is_some_and(|runtime| runtime.simulation.session().uses_campaign_world());
    let presentation = &match_state.match_presentation;
    let waiting = campaign
        && match_state.live_network.is_none()
        && presentation.radar().radar_anim().is_some()
        && presentation.radar().radar_movies().ra2hd_pausing_head_waits();
    let mut waits = waits();
    let was_waiting = waits.clip_since_ms.is_some();
    let holds = clip_wait(&mut waits.clip_since_ms, waiting, wall_ms);
    if !waiting {
        waits.clip_timed_out = false;
    } else if !was_waiting {
        log::info!("RA2 HD: the world waits for a pausing radar movie to start");
    } else if !holds && !waits.clip_timed_out {
        waits.clip_timed_out = true;
        log::warn!("RA2 HD: the pausing radar movie did not start in {MAX_CLIP_START_MS} ms");
    }
    holds
}

#[cfg(all(test, tests_app))]
mod tests {
    use super::*;

    #[test]
    fn a_result_with_nothing_playing_routes_at_once() {
        let mut hold = None;
        assert_eq!(step(&mut hold, 7, 1_000, false), Step::Route);
        assert_eq!(step(&mut hold, 7, 1_016, true), Step::Route, "never re-opens");
    }

    #[test]
    fn a_result_waits_until_the_movie_and_lines_end() {
        let mut hold = None;
        assert_eq!(step(&mut hold, 7, 1_000, true), Step::Open);
        assert_eq!(step(&mut hold, 7, 5_000, true), Step::Wait);
        assert_eq!(step(&mut hold, 7, 9_000, false), Step::Done);
        assert_eq!(step(&mut hold, 7, 9_016, true), Step::Route, "never re-opens");
    }

    #[test]
    fn a_result_wait_ends_after_its_bound() {
        let mut hold = None;
        assert_eq!(step(&mut hold, 7, 0, true), Step::Open);
        assert_eq!(step(&mut hold, 7, MAX_RESULT_WAIT_MS - 1, true), Step::Wait);
        assert_eq!(step(&mut hold, 7, MAX_RESULT_WAIT_MS, true), Step::TimedOut);
        assert_eq!(step(&mut hold, 7, MAX_RESULT_WAIT_MS + 16, true), Step::Route);
    }

    #[test]
    fn the_next_result_opens_its_own_wait() {
        let mut hold = None;
        assert_eq!(step(&mut hold, 7, 0, true), Step::Open);
        assert_eq!(step(&mut hold, 7, 10, false), Step::Done);
        assert_eq!(step(&mut hold, 3, 20, true), Step::Open, "another mission");
    }

    #[test]
    fn the_world_waits_for_a_pausing_clip_within_its_bound() {
        let mut since = None;
        assert!(!clip_wait(&mut since, false, 0));
        assert!(clip_wait(&mut since, true, 100));
        assert!(clip_wait(&mut since, true, 100 + MAX_CLIP_START_MS - 1));
        assert!(!clip_wait(&mut since, true, 100 + MAX_CLIP_START_MS));
        assert!(!clip_wait(&mut since, false, 200 + MAX_CLIP_START_MS));
        assert_eq!(since, None, "a started clip clears the wait");
        assert!(clip_wait(&mut since, true, 300 + MAX_CLIP_START_MS), "the next clip waits again");
    }
}
