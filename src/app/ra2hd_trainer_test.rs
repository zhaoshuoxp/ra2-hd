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
//! nearest valid cell to the Construction Yard, else to the first
//! structure), `Deploy` (deploy the local house's
//! first MCV), `PlaceFar:<type>` (the same, ten cells or more away),
//! `PlaceAt:<type>/<rx>/<ry>` (the same, nearest that cell), `PointTrainer:<n>`
//! (move the pointer onto the bar's n-th trainer button, for its tooltip),
//! `ClickTrainer:<n>` (the same, then a left click on it),
//! `CheatPanel:<n>` (open VERA's Cheat Panel on its n-th tab, 5 the RA2 HD
//! tab), `PanelItem:<name>` (press that function's button there),
//! `Launch:<super weapon>` (fire it at the first capture target's cell),
//! `Select:<type>[/<n>]` (select the objects of a type the player
//! commands: the local house's and, in a campaign, those of the houses in
//! its control; with `/<n>` only the n-th of them),
//! `Click:<type>[/<n>]` (center the view on the n-th live object of a type,
//! any house's, 0 the first, and left-click it through the match's own mouse
//! path, so the selection takes the order a player's click gives there),
//! `ForceClick:<type>[/<n>]` (the same with Ctrl held: a forced attack),
//! `ClickCell:<rx>/<ry>` (the same on a cell: a move), `Strip` (log each
//! sidebar tab's cameos), `DeployScan` (log
//! the cells near the first MCV where it could deploy), `CommandBar:<n>`
//! (press the bottom bar's n-th native button, as a click on it does: 4
//! deploys or undeploys the selection, 6 guards), `Census:<house>` (log
//! that house's live objects, type, cell and limbo), `Attack:<house>[/<n>]`
//! (`Click:` on that house's n-th live object out of limbo; with
//! `/<type>[/<n>]` instead, its n-th of that type; `/@building`, its live
//! building nearest the first selected object; `/@object`, its live
//! object of any kind nearest it; `/@unit`, its nearest that is no
//! building; `/@ground`, its nearest no building out of the air; each
//! `@` kind with `/<rx>/<ry>` measures from that cell instead;
//! `ForceAttack:` is the same with Ctrl held, for an ally),
//! `MasterSwitch:<0|1>` (untick or tick the Options page's trainer switch),
//! `FoldBar:<0|1>` (open or fold the command bar), `Language:<tag>` (the
//! interface language, as the Options page changes it in a match)
//! and `Probe` (log only).

use std::sync::{Mutex, OnceLock};

use crate::app::AppState;
use crate::app::input::hotkeys::ra2hd_trainer::{ITEMS, TrainerItem};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Item(TrainerItem),
    MasterSwitch(bool),
    FoldBar(bool),
    Language(String),
    SelectAll,
    CaptureFirst,
    Save,
    Load,
    LoadFile(std::path::PathBuf),
    Build(String),
    Place(String),
    PlaceFar(String),
    // RA2 HD fork: place near a named cell (with Build Anywhere, a defence
    // where the route needs it).
    PlaceAt(String, u16, u16),
    PointTrainer(usize),
    ClickTrainer(usize),
    // RA2 HD fork: VERA's Cheat Panel, for captures.
    CheatPanel(usize),
    PanelItem(TrainerItem),
    Launch(String),
    Deploy,
    DeployScan,
    Select(String, Option<usize>),
    Click(String, usize, bool),
    ClickCell(u16, u16),
    CommandBar(usize),
    Census(String),
    Strip,
    // RA2 HD fork: the last field is Ctrl held (`ForceAttack:`), for an
    // ally the scenario turns against the player.
    Attack(String, Option<String>, usize, bool),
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
    if let Some(target) = name.strip_prefix("PlaceAt:") {
        let mut parts = target.split('/');
        let type_id = parts.next()?.to_owned();
        let rx = parts.next()?.parse().ok()?;
        let ry = parts.next()?.parse().ok()?;
        return Some(Step::PlaceAt(type_id, rx, ry));
    }
    if let Some(on) = name.strip_prefix("MasterSwitch:") {
        return Some(Step::MasterSwitch(on == "1"));
    }
    if let Some(folded) = name.strip_prefix("FoldBar:") {
        return Some(Step::FoldBar(folded == "1"));
    }
    if let Some(tag) = name.strip_prefix("Language:") {
        return Some(Step::Language(tag.to_owned()));
    }
    if let Some(index) = name.strip_prefix("CommandBar:") {
        return index.parse().ok().map(Step::CommandBar);
    }
    if let Some(index) = name.strip_prefix("ClickTrainer:") {
        return index.parse().ok().map(Step::ClickTrainer);
    }
    if let Some(index) = name.strip_prefix("PointTrainer:") {
        return index.parse().ok().map(Step::PointTrainer);
    }
    if let Some(index) = name.strip_prefix("CheatPanel:") {
        return index.parse().ok().map(Step::CheatPanel);
    }
    if let Some(item) = name.strip_prefix("PanelItem:") {
        return match parse_step(item) {
            Some(Step::Item(item)) => Some(Step::PanelItem(item)),
            _ => None,
        };
    }
    if let Some(type_id) = name.strip_prefix("Launch:") {
        return Some(Step::Launch(type_id.to_owned()));
    }
    // RA2 HD fork: `ForceAttack:` is `Attack:` with Ctrl held.
    let attack = name
        .strip_prefix("Attack:")
        .map(|target| (target, false))
        .or_else(|| {
            name.strip_prefix("ForceAttack:")
                .map(|target| (target, true))
        });
    if let Some((target, force)) = attack {
        let mut parts = target.split('/');
        let house = parts.next()?.to_owned();
        // RA2 HD fork: `/@<kind>/<rx>/<ry>` measures from that cell
        // instead of the first selected object.
        if let Some(kind) = target
            .split_once('/')
            .map(|(_, rest)| rest)
            .filter(|rest| rest.starts_with('@') && rest.matches('/').count() == 2)
        {
            let mut anchor = kind.split('/').skip(1);
            anchor.next()?.parse::<u16>().ok()?;
            anchor.next()?.parse::<u16>().ok()?;
            return Some(Step::Attack(house, Some(kind.to_owned()), 0, force));
        }
        let (type_id, nth) = match (parts.next(), parts.next()) {
            (None, _) => (None, 0),
            (Some(nth), None) if nth.parse::<usize>().is_ok() => (None, nth.parse().ok()?),
            (Some(type_id), nth) => (Some(type_id.to_owned()), nth.unwrap_or("0").parse().ok()?),
        };
        return Some(Step::Attack(house, type_id, nth, force));
    }
    if name == "Strip" {
        return Some(Step::Strip);
    }
    if let Some(house) = name.strip_prefix("Census:") {
        return Some(Step::Census(house.to_owned()));
    }
    if let Some(type_id) = name.strip_prefix("Select:") {
        return Some(match type_id.split_once('/') {
            Some((type_id, nth)) => Step::Select(type_id.to_owned(), Some(nth.parse().ok()?)),
            None => Step::Select(type_id.to_owned(), None),
        });
    }
    if let Some(cell) = name.strip_prefix("ClickCell:") {
        let (rx, ry) = cell.split_once('/')?;
        return Some(Step::ClickCell(rx.parse().ok()?, ry.parse().ok()?));
    }
    for (prefix, force) in [("Click:", false), ("ForceClick:", true)] {
        if let Some(target) = name.strip_prefix(prefix) {
            let (type_id, nth) = target.split_once('/').unwrap_or((target, "0"));
            return Some(Step::Click(type_id.to_owned(), nth.parse().ok()?, force));
        }
    }
    Some(match name {
        "SelectAll" => Step::SelectAll,
        "CaptureFirst" => Step::CaptureFirst,
        "Save" => Step::Save,
        "Load" => Step::Load,
        "Probe" => Step::Probe,
        "Deploy" => Step::Deploy,
        "DeployScan" => Step::DeployScan,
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
pub fn apply(state: &mut AppState) {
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
            state
                .match_state
                .input
                .replace_selection_order(own.clone(), true);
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
        Step::MasterSwitch(on) => {
            state.settings.tick_box(
                crate::ui::main_menu_dialogs::options::LauncherCheckboxId::Ra2hdTrainer,
                *on,
            );
            format!("trainer switch {on}")
        }
        Step::FoldBar(folded) => {
            state
                .match_state
                .match_presentation
                .sidebar_mut()
                .gadgets_mut()
                .command_bar_closed = *folded;
            format!("command bar folded {folded}")
        }
        Step::Language(tag) => {
            let rules_source = crate::app::shell_rules::RulesSource::of(
                state.frontend.chrome.shell_route(),
                state.frontend.chrome.screen(),
            );
            let applied = crate::app::shell_driver::use_language(
                &mut state.frontend,
                &mut state.maps,
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
                &mut state.strings,
                tag,
            );
            format!("language {tag}: {applied}")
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
            state.frontend.chrome.screen(),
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
            // The plain queue command for the local house, whatever the
            // sidebar's factory scope is.
            use crate::app::match_runtime::sim_host::SimWrite;
            let owner = crate::app::input::commands::preferred_command_owner(
                &state.match_state.sim_runtime,
            );
            let type_ref = state
                .match_state
                .sim_runtime
                .write_sim(SimWrite::Command)
                .map(|runtime| runtime.simulation.intern(type_id));
            if let (Some(owner), Some(type_id)) = (owner, type_ref) {
                schedule(
                    state,
                    &owner,
                    crate::sim::command::Command::QueueProduction { type_id },
                );
            }
            format!("queued {type_id}")
        }
        Step::Place(type_id) | Step::PlaceFar(type_id) | Step::PlaceAt(type_id, _, _) => {
            let (near, anchor) = match step {
                Step::Place(_) => (2, None),
                Step::PlaceAt(_, rx, ry) => (0, Some((i32::from(*rx), i32::from(*ry)))),
                _ => (10, None),
            };
            match place_cell(state, type_id, near, anchor) {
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
                    sim.entities()
                        .get(id)
                        .is_some_and(|entity| is_mcv(sim.interner().resolve(entity.type_ref())))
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
        Step::DeployScan => deploy_scan(state),
        Step::CommandBar(index) => {
            let rules_source = crate::app::shell_rules::RulesSource::of(
                state.frontend.chrome.shell_route(),
                state.frontend.chrome.screen(),
            );
            crate::app::in_game_dispatch::hotkeys::dispatch_command_bar(
                &mut state.platform,
                &state.config,
                &mut state.renderer,
                &state.diag,
                &mut state.shell_art,
                &mut state.frontend,
                &mut state.dialogs,
                &state.shell_layout,
                &mut state.maps,
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
                &state.process_assets,
                &mut state.strings,
                &mut state.audio,
                &state.persistence,
                &mut state.settings,
                *index,
                false,
            );
            format!("pressed command bar button {index}")
        }
        Step::Select(type_id, nth) => {
            let (own, _) = targets(state);
            let mut chosen: Vec<u64> = state
                .match_state
                .sim_runtime
                .runtime()
                .map(|runtime| {
                    let sim = &runtime.simulation;
                    own.iter()
                        .copied()
                        .filter(|&id| {
                            sim.entities().get(id).is_some_and(|entity| {
                                sim.interner().resolve(entity.type_ref()) == type_id.as_str()
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            if let Some(nth) = nth {
                chosen = chosen.into_iter().skip(*nth).take(1).collect();
            }
            let count = chosen.len();
            state
                .match_state
                .input
                .replace_selection_order(chosen.clone(), true);
            if let Some(owner) =
                crate::app::input::commands::preferred_command_owner(&state.match_state.sim_runtime)
            {
                schedule(
                    state,
                    &owner,
                    crate::sim::command::Command::Select {
                        entity_ids: chosen,
                        additive: false,
                    },
                );
            }
            format!("selected {count} {type_id}")
        }
        Step::Click(type_id, nth, force) => {
            let found = state.match_state.sim_runtime.runtime().and_then(|runtime| {
                let sim = &runtime.simulation;
                sim.entities()
                    .keys_sorted()
                    .into_iter()
                    .filter_map(|id| {
                        let entity = sim.entities().get(id)?;
                        (sim.entities().is_object_alive(id)
                            && sim.interner().resolve(entity.type_ref()) == type_id.as_str())
                        .then(|| (id, entity.position.rx(), entity.position.ry()))
                    })
                    .nth(*nth)
            });
            match found {
                Some((id, rx, ry)) => format!(
                    "{} ({}) at {rx},{ry}: {}",
                    id,
                    describe_in(&state.match_state.sim_runtime, id),
                    click_object(state, id, rx, ry, *force)
                ),
                None => format!("no live {type_id} #{nth}"),
            }
        }
        Step::Attack(house, type_id, _, force)
            if type_id.as_deref().is_some_and(|kind| {
                matches!(
                    kind.split('/').next(),
                    Some("@building" | "@object" | "@unit" | "@ground")
                )
            }) =>
        {
            // RA2 HD fork: the house's building (or, for `@object`, any
            // object; for `@unit`, any object but a building) nearest the
            // first selected object, so a route can clear a base, or a
            // house, without listing its types; `@ground` is a `@unit` not
            // in the air (the aircraft tracker holds no flying disc), for a
            // force that cannot fire upwards.
            let mut kind_parts = type_id.as_deref().unwrap_or_default().split('/');
            let kind = kind_parts.next().unwrap_or_default();
            let cell = kind_parts
                .next()
                .zip(kind_parts.next())
                .and_then(|(rx, ry)| Some((rx.parse::<i32>().ok()?, ry.parse::<i32>().ok()?)));
            let anchor = state.match_state.input.selection_order().first().copied();
            let found = state.match_state.sim_runtime.runtime().and_then(|runtime| {
                let sim = &runtime.simulation;
                let (ax, ay) = cell.unwrap_or_else(|| {
                    anchor
                        .and_then(|id| sim.entities().get(id))
                        .map_or((0, 0), |entity| {
                            (
                                i32::from(entity.position.rx()),
                                i32::from(entity.position.ry()),
                            )
                        })
                });
                sim.entities()
                    .keys_sorted()
                    .into_iter()
                    .filter_map(|id| {
                        let entity = sim.entities().get(id)?;
                        (sim.entities().is_object_alive(id)
                            && !sim.entities().in_limbo(id)
                            && match (
                                kind,
                                entity.category()
                                    == crate::map::entities::EntityCategory::Structure,
                            ) {
                                ("@object", _) => true,
                                ("@unit", structure) => !structure,
                                ("@ground", structure) => {
                                    !structure && entity.air_spatial_bucket().is_none()
                                }
                                (_, structure) => structure,
                            }
                            && sim.interner().resolve(entity.owner()) == house.as_str())
                        .then(|| (id, entity.position.rx(), entity.position.ry()))
                    })
                    .min_by_key(|&(_, rx, ry)| {
                        let (dx, dy) = (i32::from(rx) - ax, i32::from(ry) - ay);
                        dx * dx + dy * dy
                    })
            });
            match found {
                Some((id, rx, ry)) => format!(
                    "{} ({}) at {rx},{ry}: {}",
                    id,
                    describe_in(&state.match_state.sim_runtime, id),
                    click_object(state, id, rx, ry, *force)
                ),
                None => format!("no live {} of {house}", &kind[1..]),
            }
        }
        Step::Attack(house, type_id, nth, force) => {
            let found = state.match_state.sim_runtime.runtime().and_then(|runtime| {
                let sim = &runtime.simulation;
                sim.entities()
                    .keys_sorted()
                    .into_iter()
                    .filter_map(|id| {
                        let entity = sim.entities().get(id)?;
                        (sim.entities().is_object_alive(id)
                            && !sim.entities().in_limbo(id)
                            && sim.interner().resolve(entity.owner()) == house.as_str()
                            && type_id.as_deref().is_none_or(|type_id| {
                                sim.interner().resolve(entity.type_ref()) == type_id
                            }))
                        .then(|| (id, entity.position.rx(), entity.position.ry()))
                    })
                    .nth(*nth)
            });
            match found {
                Some((id, rx, ry)) => format!(
                    "{} ({}) at {rx},{ry}: {}",
                    id,
                    describe_in(&state.match_state.sim_runtime, id),
                    click_object(state, id, rx, ry, *force)
                ),
                None => format!(
                    "no live {} of {house} #{nth}",
                    type_id.as_deref().unwrap_or("object")
                ),
            }
        }
        Step::ClickCell(rx, ry) => click_cell(state, *rx, *ry, false),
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
        Step::CheatPanel(index) => {
            let panel = state.match_state.cheat_panel_mut();
            let shown = crate::app::cheat_panel::CheatTab::ALL
                .get(*index)
                .is_some_and(|&tab| panel.ra2hd_show_tab(tab));
            format!("cheat panel shown {shown}")
        }
        Step::PanelItem(item) => {
            // The path a click on the tab's button takes from there on.
            state
                .match_state
                .cheat_panel_mut()
                .queue_action(crate::app::cheat_panel::CheatPanelAction::Ra2hd(*item));
            "queued".to_owned()
        }
        Step::Strip => strip_note(&state.match_state),
        Step::Census(house) => state
            .match_state
            .sim_runtime
            .runtime()
            .map(|runtime| {
                let sim = &runtime.simulation;
                let listed: Vec<String> = sim
                    .entities()
                    .keys_sorted()
                    .into_iter()
                    .filter_map(|id| {
                        let entity = sim.entities().get(id)?;
                        (sim.entities().is_object_alive(id)
                            && sim.interner().resolve(entity.owner()) == house.as_str())
                        .then(|| {
                            format!(
                                "{}@{},{}{}",
                                sim.interner().resolve(entity.type_ref()),
                                entity.position.rx(),
                                entity.position.ry(),
                                if sim.entities().in_limbo(id) {
                                    " limbo"
                                } else {
                                    ""
                                }
                            )
                        })
                    })
                    .collect();
                format!("{house} has {}: {}", listed.len(), listed.join(" "))
            })
            .unwrap_or_default(),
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
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    let mut sounds = crate::app::ui_sound::UiSounds::default();
    let (_, _, mut bus) = state.match_state.input_command_bus(
        &state.platform,
        &state.renderer,
        &state.diag,
        &state.frontend,
        rules_source,
        &state.shell_rules,
        &state.settings,
    );
    bus.schedule(&mut sounds, owner, command);
}

/// The valid cell for `type_id` nearest the local house's first structure,
/// `near` cells away or more.
fn place_cell(
    state: &AppState,
    type_id: &str,
    near: i32,
    anchor: Option<(i32, i32)>,
) -> Option<(String, crate::sim::intern::InternedId, u16, u16)> {
    let owner =
        crate::app::input::commands::preferred_command_owner(&state.match_state.sim_runtime)?;
    let runtime = state.match_state.sim_runtime.runtime()?;
    let sim = &runtime.simulation;
    let rules = &runtime.resources.rules;
    let (own, _) = sim.ra2hd_trainer_test_targets(rules);
    // RA2 HD fork: anchor on the Construction Yard when there is one; a
    // map's first player structure can stand far from the base (the
    // SOV04S lighthouse lamp).
    let structures: Vec<_> = own
        .iter()
        .filter_map(|&id| {
            let entity = sim.entities().get(id)?;
            (entity.category() == crate::map::entities::EntityCategory::Structure).then(|| {
                (
                    sim.interner().resolve(entity.type_ref()).ends_with("CNST"),
                    i32::from(entity.position.rx()),
                    i32::from(entity.position.ry()),
                )
            })
        })
        .collect();
    let base = anchor.or_else(|| {
        structures
            .iter()
            .find(|(yard, _, _)| *yard)
            .or_else(|| structures.first())
            .map(|&(_, rx, ry)| (rx, ry))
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

/// An Allied or Soviet MCV, or Yuri's (`PCV`).
fn is_mcv(name: &str) -> bool {
    name.ends_with("MCV") || name == "PCV"
}

/// The MCV-centred cells within eight of the first MCV where its
/// `DeploysInto=` building fits, as the deploy itself tests them.
fn deploy_scan(state: &AppState) -> String {
    let (own, _) = targets(state);
    let Some(runtime) = state.match_state.sim_runtime.runtime() else {
        return "no match".to_string();
    };
    let sim = &runtime.simulation;
    let Some((id, entity)) = own.iter().find_map(|&id| {
        let entity = sim.entities().get(id)?;
        is_mcv(sim.interner().resolve(entity.type_ref())).then_some((id, entity))
    }) else {
        return "no MCV".to_string();
    };
    let cells: Vec<String> = sim
        .ra2hd_trainer_test_deploy_cells(&runtime.resources.rules, id, 8)
        .into_iter()
        .map(|(x, y)| format!("{x}/{y}"))
        .collect();
    format!(
        "MCV at {},{} deploys at {}",
        entity.position.rx(),
        entity.position.ry(),
        cells.join(" ")
    )
}

fn targets(state: &AppState) -> (Vec<u64>, Option<u64>) {
    state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| {
            let sim = &runtime.simulation;
            let (own, target) = sim.ra2hd_trainer_test_targets(&runtime.resources.rules);
            // RA2 HD fork: leave out objects in limbo, as a player's box
            // cannot take them: a finished unit still held by its factory
            // would otherwise be selected and ordered, and never leave it.
            let own = own
                .into_iter()
                .filter(|&id| {
                    sim.entities().get(id).is_some() && !sim.entities().in_limbo(id)
                })
                .collect();
            (own, target)
        })
        .unwrap_or_default()
}

/// Click object `id`, whose cell is `rx`,`ry`: point at the cells of a 4x4
/// block from that cell until the match's own picker finds `id` under the
/// pointer, and click there. The object's own cell can lie under a wall or
/// a taller neighbour's art, where the click becomes a move order.
fn click_object(state: &mut AppState, id: u64, rx: u16, ry: u16, force: bool) -> String {
    for (dx, dy) in [
        (0, 0),
        (1, 0),
        (0, 1),
        (1, 1),
        (2, 0),
        (0, 2),
        (2, 1),
        (1, 2),
        (2, 2),
    ]
    .into_iter()
    .chain((0..4).flat_map(|d| [(3, d), (d, 3)]))
    {
        let (cx, cy) = (rx.saturating_add(dx), ry.saturating_add(dy));
        point_at_cell(state, cx, cy);
        if object_under_pointer(state) == Some(id) {
            let actions = selected_actions(state, id, force);
            return format!(
                "{} (target under the pointer; {actions})",
                click_cell(state, cx, cy, force)
            );
        }
    }
    format!(
        "{} (target not under the pointer)",
        click_cell(state, rx, ry, force)
    )
}

/// The attack action each selected object would take on `target`, for the
/// log: a click that leaves a unit idle shows which rung refused it.
fn selected_actions(state: &AppState, target: u64, force: bool) -> String {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    let rules = crate::app::shell_rules::active_rules(
        rules_source,
        &state.shell_rules,
        state.match_state.sim_runtime.rules(),
    );
    let (Some(sim), Some(rules)) = (
        state
            .match_state
            .sim_runtime
            .runtime()
            .map(|runtime| &runtime.simulation),
        rules,
    ) else {
        return String::new();
    };
    let target_kind = crate::sim::combat::TargetKind::Entity(target);
    state
        .match_state
        .input
        .selection_order()
        .iter()
        .take(4)
        .filter_map(|&actor| {
            sim.entities().get(actor)?;
            let action = crate::app::input::context_order::attack_action(
                sim,
                rules,
                actor,
                &target_kind,
                force,
                Some(rules.overlay_registry()),
            );
            Some(format!("{action:?} by {}", describe(sim, actor)))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The object the match's picker finds under the pointer.
fn object_under_pointer(state: &AppState) -> Option<u64> {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    let rules = crate::app::shell_rules::active_rules(
        rules_source,
        &state.shell_rules,
        state.match_state.sim_runtime.rules(),
    );
    let sim = &state.match_state.sim_runtime.runtime()?.simulation;
    let owner =
        crate::app::input::commands::preferred_local_owner(&state.match_state.sim_runtime)?;
    let input = &state.match_state.input;
    let world = crate::app::input::camera::screen_point_to_world(
        input,
        input.cursor_x(),
        input.cursor_y(),
    );
    crate::app::input::entity_pick::hover_target_at_point(
        state.match_state.presented_world(&state.config, rules, sim),
        world.0,
        world.1,
        &owner,
        state.match_state.control.sandbox_full_visibility(),
    )
    .map(|hover| hover.stable_id)
}

/// Center the view on cell `rx`,`ry`, move the pointer onto the middle of
/// the tactical view, where the cell now is, and left-click there through
/// the match's own mouse handler, with Ctrl held when `force` is set.
fn click_cell(state: &mut AppState, rx: u16, ry: u16, force: bool) -> String {
    let (x, y, inside) = point_at_cell(state, rx, ry);
    // RA2 HD fork: a cell the view cannot be scrolled onto (past the
    // map's local bounds) puts the pointer outside the tactical view, where
    // a press hits the bars or nothing, and differently at each view size:
    // a player cannot click there, so neither does the route.
    if !inside {
        return format!("skipped cell {rx},{ry} at {x},{y} (in view false)");
    }
    let held = state.match_state.input.hotkey_modifiers();
    if force {
        state
            .match_state
            .input
            .ra2hd_set_hotkey_modifiers(winit::keyboard::ModifiersState::CONTROL);
    }
    let left = winit::event::MouseButton::Left;
    crate::app::input_driver::handle_mouse_input(
        state,
        left,
        winit::event::ElementState::Pressed,
    );
    crate::app::input_driver::handle_mouse_input(
        state,
        left,
        winit::event::ElementState::Released,
    );
    state.match_state.input.ra2hd_set_hotkey_modifiers(held);
    format!("clicked cell {rx},{ry} at {x},{y} (in view {inside})")
}

/// Center the view on cell `rx`,`ry` and move the pointer onto it, as a
/// mouse move there does; returns the pointer's view point and whether it
/// lies inside the tactical view.
fn point_at_cell(state: &mut AppState, rx: u16, ry: u16) -> (f32, f32, bool) {
    {
        let (input, world) = state.match_state.camera_mut();
        crate::app::input::camera::center_camera_on_cell(
            &state.platform,
            &state.renderer,
            state.frontend.chrome.screen(),
            input,
            world,
            &state.settings,
            rx,
            ry,
        );
    }
    let (x, y, w, h) = crate::app::input::camera::tactical_viewport_px(
        &state.platform,
        &state.renderer,
        state.frontend.chrome.screen(),
        state.match_state.match_presentation.sidebar_layout_spec(),
        &state.settings,
    );
    // Where the cell is once the view is clamped to the map: the cell's
    // world point less the camera, at the view's zoom.
    let z = state
        .match_state
        .sim_runtime
        .runtime()
        .and_then(|runtime| runtime.simulation.resolved_terrain())
        .and_then(|terrain| terrain.cell(rx, ry))
        .map_or(0, |cell| cell.level);
    let world = crate::app::input::camera::cell_centre_world_point(rx, ry, z);
    let input = &state.match_state.input;
    let zoom = input.zoom_level();
    let (left, top) = (x as f32, y as f32);
    let (x, y) = (
        left + (world.0 - input.camera_x()) * zoom,
        top + (world.1 - input.camera_y()) * zoom,
    );
    let inside = (left..left + w as f32).contains(&x) && (top..top + h as f32).contains(&y);
    let (wx, wy) = state
        .renderer
        .tactical_zoom(state.frontend.chrome.screen())
        .map_or((x, y), |zoom| zoom.source_to_window(x, y));
    state.platform.pointer.enter_client();
    crate::app::state::set_cursor_from_window(
        &state.platform,
        &state.renderer,
        state.frontend.chrome.screen(),
        &mut state.match_state.input,
        wx,
        wy,
    );
    crate::app::input_driver::handle_cursor_moved_in_game(state);
    (x, y, inside)
}

/// Move the pointer to the middle of the bar's `index`th trainer cell, as a
/// mouse move there does, so its tooltip shows.
fn point_trainer(state: &mut AppState, index: usize) -> String {
    let Some((x, y, tip)) = crate::app::input::ra2hd_trainer::cell_center(state, index) else {
        return format!("no trainer cell {index}");
    };
    let (wx, wy) = state
        .renderer
        .tactical_zoom(state.frontend.chrome.screen())
        .map_or((x, y), |zoom| zoom.source_to_window(x, y));
    state.platform.pointer.enter_client();
    crate::app::state::set_cursor_from_window(
        &state.platform,
        &state.renderer,
        state.frontend.chrome.screen(),
        &mut state.match_state.input,
        wx,
        wy,
    );
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.chrome.shell_route(),
        state.frontend.chrome.screen(),
    );
    let frontend_view = state
        .frontend
        .presentation_view(state.match_state.session_mode());
    crate::app::input::tooltips::on_mouse_move(
        &state.platform,
        &state.config,
        &state.renderer,
        &state.diag,
        frontend_view,
        &mut state.match_state.presentation_mut(),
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
                "{} of {} alive {} mission {:?} target {:?} building up {}",
                sim.interner().resolve(entity.type_ref()),
                sim.interner().resolve(entity.owner()),
                sim.entities().is_object_alive(id),
                sim.entities()
                    .mission(id)
                    .and_then(|mission| mission.effective().known()),
                sim.entities().attack_target_of(id),
                sim.entities()
                    .mission(id)
                    .is_some_and(|mission| entity.building_up(mission))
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
        ms.control.frame_stopped(),
        ms.menus.is_open(),
        ms.local_paused(),
        ms.control.debug_pause(),
        ms.multiplayer_paused(),
        sim.session().input_locked(),
        sim.session().scenario_paused(),
        crate::app::App::house_outcome_wait_pending(&ms.sim_runtime),
        presentation
            .radar()
            .radar_anim()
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
        state.match_state.input.ra2hd_trainer().capture(),
        state.match_state.scenario_outcome,
    );
}

#[cfg(all(test, tests_app))]
mod tests {
    use super::{Step, parse_step};

    #[test]
    fn attack_takes_an_index_or_a_type() {
        let attack = |house: &str, type_id: Option<&str>, nth| {
            Some(Step::Attack(
                house.to_owned(),
                type_id.map(str::to_owned),
                nth,
                false,
            ))
        };
        assert_eq!(
            parse_step("Attack:BadGuy2 House"),
            attack("BadGuy2 House", None, 0)
        );
        assert_eq!(
            parse_step("Attack:BadGuy2 House/3"),
            attack("BadGuy2 House", None, 3)
        );
        assert_eq!(
            parse_step("Attack:BadGuy2 House/NAWEAP"),
            attack("BadGuy2 House", Some("NAWEAP"), 0)
        );
        assert_eq!(
            parse_step("Attack:BadGuy2 House/NAPOWR/2"),
            attack("BadGuy2 House", Some("NAPOWR"), 2)
        );
        assert_eq!(parse_step("Attack:BadGuy2 House/NAPOWR/x"), None);
        assert_eq!(
            parse_step("Attack:YuriCountry/@ground/91/114"),
            attack("YuriCountry", Some("@ground/91/114"), 0)
        );
        assert_eq!(parse_step("Attack:YuriCountry/@ground/91/x"), None);
        assert_eq!(
            parse_step("ForceAttack:Special/YURI"),
            Some(Step::Attack("Special".into(), Some("YURI".into()), 0, true))
        );
    }

    #[test]
    fn select_takes_an_optional_index() {
        assert_eq!(
            parse_step("Select:ENGINEER"),
            Some(Step::Select("ENGINEER".into(), None))
        );
        assert_eq!(
            parse_step("Select:ENGINEER/2"),
            Some(Step::Select("ENGINEER".into(), Some(2)))
        );
        assert_eq!(parse_step("Select:ENGINEER/x"), None);
    }
}

/// The `Strip` step's note: each sidebar tab's cameos, in order, an
/// unavailable one marked `-`.
fn strip_note(match_state: &crate::app::match_runtime::state::MatchState) -> String {
    let model = &match_state.match_presentation.sidebar().projection().model;
    if model.cameos_unseeded() {
        return "no strips yet".to_string();
    }
    let Some(runtime) = match_state.sim_runtime.runtime() else {
        return "no runtime".to_string();
    };
    let interner = runtime.simulation.interner();
    crate::ui::sidebar::SidebarTab::all()
        .into_iter()
        .map(|tab| {
            let items: Vec<String> = model
                .cameo_strips()
                .items(tab)
                .iter()
                .map(|cameo| {
                    let name = match cameo.id {
                        crate::ui::sidebar::cameo_order::CameoId::Object(build) => {
                            interner.resolve(build.id).to_string()
                        }
                        crate::ui::sidebar::cameo_order::CameoId::SuperWeapon(_) => {
                            "SW".to_string()
                        }
                    };
                    if cameo.available {
                        name
                    } else {
                        format!("-{name}")
                    }
                })
                .collect();
            format!("{tab:?} {}: {}", items.len(), items.join(" "))
        })
        .collect::<Vec<_>>()
        .join(" | ")
}
