//! RA2 HD fork: the offline trainer's client side (topic 29).
//!
//! The trainer runs on VERA's own debug trainer (`sim::cheats`) and its
//! fork part (`sim::cheats::ra2hd_trainer`). This file admits it, sends its
//! commands the way VERA's skirmish cheats go (recorded in the replay log at
//! the boundary where they change the world), lays its buttons out on the
//! command bar's free tiles, owns the capture cursor mode, and carries its
//! state through saves.
//!
//! It runs for the local player of an offline skirmish or campaign mission
//! only, with the Options page's master switch on. LAN, online games and
//! replay playback refuse it: their session context denies every write, and
//! the bar shows no trainer strip there.

use crate::app::AppState;
use crate::app::input::hotkeys::ra2hd_trainer::{GROUPS, TrainerGroup, TrainerItem};
use crate::app::match_runtime::session::SessionMode;
use crate::app::match_runtime::sim_host::SimWrite;
use crate::app::match_runtime::state::MatchState;
use crate::app::persistence::options_profile::RetailOptionsProfile;
use crate::app::types::CursorFeedbackKind;
use crate::i18n::{tr, tr_fill};
use crate::render::sidebar_chrome::CommandBarArt;
use crate::sim::cheats::ra2hd_trainer::{TrainerCommand, TrainerSave, TrainerSettings};
use crate::sim::cheats::{DebugSessionContext, TrainerAction};
use crate::ui::main_menu_dialogs::options::ra2hd_trainer::TrainerAmount;
use crate::ui::sidebar::Rect;
use crate::ui::sidebar::command_bar::CommandBarLayout;

/// The tooltip ids of the bar's trainer buttons.
const TIP_ID_BASE: u32 = 0x7A00;
/// Tabs show when this many tiles are free beside the commands.
const TABS: usize = GROUPS.len();
/// The most buttons in a column of the pop-up; more go to further columns.
const POPUP_ROWS: usize = 5;

/// The trainer's client state in a match.
#[derive(Debug, Clone, Default)]
pub(crate) struct TrainerUi {
    /// The group whose tab was picked last.
    page: usize,
    /// Its functions show in the pop-up above the tab.
    open: bool,
    /// Capture waits for a click on an enemy or neutral object.
    capture: bool,
    /// The bar cell a left press went down on.
    pressed: Option<BarHit>,
}

impl TrainerUi {
    /// What a new world keeps: nothing.
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether the capture cursor mode is on.
    pub(crate) fn capture(&self) -> bool {
        self.capture
    }
}

/// What a trainer cell on the bar does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarHit {
    /// A group's tab.
    Tab(usize),
    /// The page button where the tabs do not fit, showing its group: the
    /// next page, or with the right button the previous one.
    Page(usize),
    Item(TrainerItem),
}

/// One trainer cell on the bar, in the bar's layout space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BarCell {
    pub(crate) hit: BarHit,
    pub(crate) rect: Rect,
    /// Its picture in [`CommandBarArt::ra2hd_trainer`].
    pub(crate) icon: usize,
    /// Drawn with the button's held frame: a switch that is on, the group
    /// that shows, or a press.
    pub(crate) lit: bool,
    /// In the pop-up above the bar, drawn on a tile of its own.
    pub(crate) popup: bool,
}

fn item_icon(item: TrainerItem) -> usize {
    crate::render::sidebar_chrome::ra2hd_trainer_icon(item.icon()).unwrap_or(0)
}

fn group_icon(group: TrainerGroup) -> usize {
    crate::render::sidebar_chrome::ra2hd_trainer_icon(group.icon()).unwrap_or(0)
}

/// Whether the strip shows: the master switch is on and the match is one the
/// trainer can run in.
fn strip_shown(match_state: &MatchState, settings: &RetailOptionsProfile) -> bool {
    settings.ra2hd_trainer()
        && offline(match_state)
        && !match_state.match_diagnostics.is_replay_playback()
}

fn offline(match_state: &MatchState) -> bool {
    matches!(
        match_state.session_mode(),
        SessionMode::Campaign | SessionMode::Skirmish
    ) && match_state.live_network.is_none()
}

/// The trainer's cells on `layout`'s free tiles: right of the last command's
/// slot, one tile apart.
pub(crate) fn bar_cells(
    match_state: &MatchState,
    settings: &RetailOptionsProfile,
    layout: CommandBarLayout,
    slots: &[Option<usize>],
) -> Vec<BarCell> {
    if !strip_shown(match_state, settings) {
        return Vec::new();
    }
    let used = slots
        .iter()
        .rposition(|slot| slot.is_some_and(|command| command < 11))
        .map_or(0, |last| last + 1);
    let first = used + 1;
    let free = layout.tile_count.saturating_sub(first);
    if free < 2 {
        return Vec::new();
    }
    let ui = &match_state.input.ra2hd_trainer;
    // The tabs, or where they do not fit one button for the group picked.
    let tabs = free >= TABS;
    let page = ui.page % GROUPS.len();
    let group = GROUPS[page];
    let settings_now = match_state
        .sim_runtime
        .runtime()
        .map(|runtime| runtime.simulation.ra2hd_trainer_settings())
        .unwrap_or_default();
    let mut cells = Vec::new();
    let mut slot = first;
    let mut anchor = None;
    let mut push = |hit, icon, lit, opens: bool| {
        if let Some(rect) = layout.slot(slot) {
            cells.push(BarCell {
                hit,
                rect,
                icon,
                lit: lit || ui.pressed == Some(hit),
                popup: false,
            });
            if opens {
                anchor = Some(rect);
            }
        }
        slot += 1;
    };
    if tabs {
        for (index, tab) in GROUPS.iter().enumerate() {
            let shown = ui.open && index == page;
            push(BarHit::Tab(index), group_icon(*tab), shown, index == page);
        }
    } else {
        push(BarHit::Page(page), group_icon(group), ui.open, true);
    }
    // The open group's functions rise above its tab in columns of up to
    // POPUP_ROWS, read top to bottom, each column standing on the bar.
    if ui.open
        && let Some(anchor) = anchor
    {
        let items = group.items();
        let rows = items.len().min(POPUP_ROWS);
        for (column, chunk) in items.chunks(POPUP_ROWS).enumerate() {
            let skipped = rows - chunk.len();
            for (row, &item) in chunk.iter().enumerate() {
                let hit = BarHit::Item(item);
                let on = toggle_on(item, &settings_now, ui.capture);
                cells.push(BarCell {
                    hit,
                    rect: Rect {
                        x: anchor.x + column as f32 * anchor.w,
                        y: anchor.y - (rows - skipped - row) as f32 * anchor.h,
                        ..anchor
                    },
                    icon: item_icon(item),
                    lit: on || ui.pressed == Some(hit),
                    popup: true,
                });
            }
        }
    }
    cells
}

/// Whether a switch is on.
fn toggle_on(item: TrainerItem, settings: &TrainerSettings, capture: bool) -> bool {
    let flags = settings.flags;
    match item {
        TrainerItem::KeepMinimum => flags.infinite_money,
        TrainerItem::FullPower => flags.infinite_power,
        TrainerItem::Invincible => flags.invincible,
        TrainerItem::DamageBoost => flags.damage_scale > 1,
        TrainerItem::Capture => capture,
        TrainerItem::InstantBuild => flags.instant_build,
        TrainerItem::FastUnits => settings.fast_units_seconds != 0,
        TrainerItem::AllTech => flags.tech_all,
        TrainerItem::TechBoost => flags.tech_boost,
        TrainerItem::BuildAnywhere => flags.build_anywhere,
        TrainerItem::FastRecharge => settings.fast_recharge,
        _ => false,
    }
}

/// The bar's trainer cells in frame pixels, for the pointer.
fn cells_in_frame(state: &AppState) -> Vec<(BarCell, [i32; 4])> {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    let rules = crate::app::shell_rules::active_rules(
        rules_source,
        &state.shell_rules,
        &state.match_state.sim_runtime,
    );
    cells_in_frame_of(
        &state.platform,
        &state.renderer,
        &state.frontend,
        &state.match_state,
        rules,
        &state.settings,
    )
}

fn cells_in_frame_of(
    platform: &crate::app::PlatformState,
    renderer: &crate::app::renderer_state::RendererState,
    frontend: &crate::app::frontend::state::FrontendState,
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Vec<(BarCell, [i32; 4])> {
    let Some((layout, slots)) =
        crate::app::presentation::sidebar_build::command_bar::layout_and_slots(
            platform,
            renderer,
            frontend,
            match_state,
            rules,
            settings,
        )
    else {
        return Vec::new();
    };
    let frame = crate::app::state::sidebar_frame(
        platform,
        settings,
        renderer,
        &frontend.screen,
        &match_state.match_presentation.sidebar_layout_spec,
    );
    bar_cells(match_state, settings, layout, &slots)
        .into_iter()
        .map(|cell| (cell, frame.bar_rect_to_frame_px(cell.rect)))
        .collect()
}

/// The middle of the bar's `index`th trainer cell in frame pixels, for the
/// test switch's pointer step (`app::ra2hd_trainer_test`).
/// Also returns the cell's tooltip text.
pub(crate) fn cell_center(state: &AppState, index: usize) -> Option<(f32, f32, String)> {
    let (cell, [x, y, w, h]) = *cells_in_frame(state).get(index)?;
    Some((
        x as f32 + w as f32 / 2.0,
        y as f32 + h as f32 / 2.0,
        tip_text(cell, &state.settings),
    ))
}

fn cell_under_pointer(state: &AppState) -> Option<BarHit> {
    let (x, y) = state.match_state.input.cursor_px();
    cells_in_frame(state)
        .into_iter()
        .find(|(_, [cx, cy, w, h])| x >= *cx && y >= *cy && x < cx + w && y < cy + h)
        .map(|(cell, _)| cell.hit)
}

/// The bar's trainer tips: each button's name, a switch's state; only the
/// pop-up buttons' while `popup` is set, the bar's own otherwise. The
/// pop-up's stand over the tactical view, so they register ahead of its
/// region, which registration order would otherwise let win.
pub(crate) fn tooltips(
    platform: &crate::app::PlatformState,
    renderer: &crate::app::renderer_state::RendererState,
    frontend: &crate::app::frontend::state::FrontendState,
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
    popup: bool,
) -> Vec<crate::ui::tooltips::TipRegion> {
    cells_in_frame_of(platform, renderer, frontend, match_state, rules, settings)
        .into_iter()
        .enumerate()
        .filter(|(_, (cell, _))| cell.popup == popup)
        .map(
            |(index, (cell, [x, y, w, h]))| crate::ui::tooltips::TipRegion {
                id: TIP_ID_BASE + index as u32,
                rect: crate::ui::tooltips::TipRect::new(x, y, w, h),
                text: tip_text(cell, settings),
            },
        )
        .collect()
}

fn tip_text(cell: BarCell, settings: &RetailOptionsProfile) -> String {
    match cell.hit {
        BarHit::Tab(index) => tr(GROUPS[index].label_key()),
        BarHit::Page(index) => tr_fill(
            "VERA:RA2HDTrainerPageTip",
            &[("group", &tr(GROUPS[index].label_key()))],
        ),
        BarHit::Item(item) => {
            let name = item_label(item, settings);
            if item.is_toggle() {
                let state = tr(if cell.lit {
                    "VERA:RA2HDTrainerOn"
                } else {
                    "VERA:RA2HDTrainerOff"
                });
                format!("{name} ({state})")
            } else {
                name
            }
        }
    }
}

/// A function's name with the amount it uses.
fn item_label(item: TrainerItem, settings: &RetailOptionsProfile) -> String {
    let options = settings.ra2hd_trainer_options();
    let amount = match item {
        TrainerItem::AddCredits => Some(TrainerAmount::AddCredits),
        TrainerItem::SetCredits | TrainerItem::KeepMinimum => Some(TrainerAmount::Credits),
        TrainerItem::FastUnits => Some(TrainerAmount::FastUnits),
        TrainerItem::DamageBoost => Some(TrainerAmount::Damage),
        _ => None,
    };
    match amount {
        Some(amount) => format!(
            "{}: {}",
            tr(item.label_key()),
            amount.label(options.get(amount))
        ),
        None => tr(item.label_key()),
    }
}

/// Why the trainer cannot take a command now, as a label; None when it can.
fn refusal(match_state: &MatchState, settings: &RetailOptionsProfile) -> Option<&'static str> {
    refusal_of(Gate {
        enabled: settings.ra2hd_trainer(),
        replay: match_state.match_diagnostics.is_replay_playback(),
        offline: offline(match_state),
        held: match_state.frame_stopped
            || match_state.paused()
            || match_state.scenario_outcome.is_some()
            || crate::app::input::campaign_input::is_locked(match_state)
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
pub(crate) fn service(state: &mut AppState) {
    let match_state = &mut state.match_state;
    if match_state.match_diagnostics.is_replay_playback() {
        match_state.input.ra2hd_trainer.capture = false;
        return;
    }
    let Some(runtime) = match_state.sim_runtime.runtime() else {
        return;
    };
    let context = if offline(match_state) {
        DebugSessionContext::Offline
    } else {
        DebugSessionContext::Network
    };
    let sim = &runtime.simulation;
    let active = sim.ra2hd_trainer_settings() != TrainerSettings::default()
        || sim.ra2hd_protected_count() != 0;
    if sim.ra2hd_trainer_context() != context
        && let Some(runtime) = match_state.sim_runtime.write_sim(SimWrite::Debug)
    {
        runtime.simulation.set_debug_session_context(context);
    }
    if !state.settings.ra2hd_trainer() {
        state.match_state.input.ra2hd_trainer.capture = false;
        // The switch went off with effects running: end them through the
        // recorded path, as the Reset button does.
        if active && context == DebugSessionContext::Offline && can_send(state) {
            let _ = send(state, TrainerCommand::Reset);
        }
    } else if state.match_state.input.ra2hd_trainer.capture
        && refusal(&state.match_state, &state.settings).is_some()
    {
        state.match_state.input.ra2hd_trainer.capture = false;
    }
    // A running switch takes an amount changed on the Options page at once,
    // not only when it is next turned on.
    let Some(current) = state
        .match_state
        .sim_runtime
        .runtime()
        .map(|runtime| runtime.simulation.ra2hd_trainer_settings())
    else {
        return;
    };
    let options = state.settings.ra2hd_trainer_options();
    let mut wanted = current;
    if wanted.fast_units_seconds != 0 {
        wanted.fast_units_seconds = options.get(TrainerAmount::FastUnits) as u8;
    }
    if wanted.flags.infinite_money {
        wanted.flags.money_target = options.get(TrainerAmount::Credits);
    }
    if wanted.flags.damage_scale > 1 {
        wanted.flags.damage_scale = options.get(TrainerAmount::Damage) as u16;
    }
    if state.settings.ra2hd_trainer()
        && wanted != current
        && refusal(&state.match_state, &state.settings).is_none()
    {
        let _ = send(state, TrainerCommand::Settings(wanted));
    }
}

/// [`refusal`] without the master switch, for the switch's own reset.
fn can_send(state: &AppState) -> bool {
    let match_state = &state.match_state;
    !match_state.frame_stopped
        && !match_state.paused()
        && match_state.scenario_outcome.is_none()
        && match_state
            .sim_runtime
            .runtime()
            .is_some_and(|runtime| runtime.simulation.trainer_available())
}

/// Apply `command` and record it in the replay log at this boundary, as
/// VERA's skirmish cheats do.
fn send(state: &mut AppState, command: TrainerCommand) -> Result<(), &'static str> {
    use crate::app::match_runtime::sim_tick;
    sim_tick::finish_threaded_frame(state);
    let match_state = &mut state.match_state;
    sim_tick::prepare_replay_recording(match_state, &state.process_assets);
    let Some(runtime) = match_state.sim_runtime.write_sim(SimWrite::Command) else {
        return Err("VERA:RA2HDTrainerUnavailable");
    };
    let result = match match_state.match_diagnostics.replay_log.as_mut() {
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
        &match_state.input.selection_order,
        match_state.input.selection_order_pending,
    )
}

/// A bar button or a keyboard command: run `item` and say what it did on
/// the message line; that text.
pub(crate) fn activate(state: &mut AppState, item: TrainerItem) -> String {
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
            TrainerItem::FastRecharge => settings.fast_recharge = !settings.fast_recharge,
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
            state.match_state.input.ra2hd_trainer.capture = false;
            TrainerCommand::Reset
        }
        TrainerItem::Capture => {
            let ui = &mut state.match_state.input.ra2hd_trainer;
            ui.capture = !ui.capture;
            return Ok(tr(if ui.capture {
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
        state.match_state.input.ra2hd_trainer.capture,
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
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    super::messages::post_selection_navigation_text(
        &state.platform,
        &state.renderer,
        &state.diag,
        &state.frontend,
        &mut state.match_state,
        rules_source,
        &state.shell_rules,
        &state.settings,
        text,
    );
}

/// The pointer's buttons, before the chrome: a trainer cell on the bar, or a
/// capture target on the battlefield. True when the trainer took the edge.
pub(crate) fn mouse_button(
    state: &mut AppState,
    button: winit::event::MouseButton,
    pressed: bool,
) -> bool {
    use winit::event::MouseButton;
    let hit = cell_under_pointer(state);
    let ui_pressed = state.match_state.input.ra2hd_trainer.pressed;
    match (button, pressed, hit) {
        (MouseButton::Left, true, Some(hit)) => {
            state.match_state.input.ra2hd_trainer.pressed = Some(hit);
            return true;
        }
        (MouseButton::Left, false, _) if ui_pressed.is_some() => {
            state.match_state.input.ra2hd_trainer.pressed = None;
            if hit == ui_pressed {
                match hit {
                    // A tab opens its group's pop-up; the open one's tab
                    // closes it.
                    Some(BarHit::Tab(index)) => {
                        let ui = &mut state.match_state.input.ra2hd_trainer;
                        ui.open = !(ui.open && ui.page == index);
                        ui.page = index;
                    }
                    Some(BarHit::Page(_)) => {
                        let ui = &mut state.match_state.input.ra2hd_trainer;
                        ui.open = !ui.open;
                    }
                    Some(BarHit::Item(item)) => {
                        activate(state, item);
                    }
                    None => {}
                }
            }
            return true;
        }
        // Where the tabs do not fit: the next group, opened.
        (MouseButton::Right, true, Some(BarHit::Page(_))) => {
            let ui = &mut state.match_state.input.ra2hd_trainer;
            ui.page = (ui.page + 1) % GROUPS.len();
            ui.open = true;
            return true;
        }
        (MouseButton::Right, _, Some(_)) => return true,
        _ => {}
    }
    if !state.match_state.input.ra2hd_trainer.capture {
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
            state.match_state.input.ra2hd_trainer.capture = false;
            post(state, &tr("VERA:RA2HDTrainerCaptureCancelled"));
            true
        }
        (MouseButton::Left | MouseButton::Right, false) => true,
        _ => false,
    }
}

/// Take `target` in capture mode and leave the mode; what the message line
/// says.
pub(crate) fn capture_now(state: &mut AppState, target: u64) -> String {
    state.match_state.input.ra2hd_trainer.capture = false;
    match send(state, TrainerCommand::Capture { target }) {
        Ok(()) => tr("VERA:RA2HDTrainerCaptured"),
        Err(reason) => tr(reason),
    }
}

fn capture_target(state: &AppState) -> Option<u64> {
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    let rules = crate::app::shell_rules::active_rules(
        rules_source,
        &state.shell_rules,
        &state.match_state.sim_runtime,
    );
    capture_target_in(
        &state.platform,
        &state.config,
        &state.renderer,
        &state.frontend,
        &state.match_state,
        rules,
        &state.settings,
    )
}

/// The object under the pointer that capture would take.
fn capture_target_in(
    platform: &crate::app::PlatformState,
    config: &crate::app::config::Config,
    renderer: &crate::app::renderer_state::RendererState,
    frontend: &crate::app::frontend::state::FrontendState,
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Option<u64> {
    let (x, y) = super::camera::spawn_pointer_world_point(
        platform,
        renderer,
        &frontend.screen,
        match_state,
        settings,
    )?;
    let target = super::commands::visible_object_under_point(config, match_state, rules, x, y)?;
    let runtime = match_state.sim_runtime.runtime()?;
    runtime
        .simulation
        .ra2hd_capturable(target, &runtime.resources.rules)
        .then_some(target)
}

/// The capture mode's cursor: Enter over a target, No Enter elsewhere on
/// the battlefield.
pub(crate) fn cursor(
    platform: &crate::app::PlatformState,
    config: &crate::app::config::Config,
    renderer: &crate::app::renderer_state::RendererState,
    frontend: &crate::app::frontend::state::FrontendState,
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Option<CursorFeedbackKind> {
    // Over the pop-up, which stands on the battlefield: the arrow.
    let (x, y) = match_state.input.cursor_px();
    if cells_in_frame_of(platform, renderer, frontend, match_state, rules, settings)
        .iter()
        .any(|(cell, [cx, cy, w, h])| {
            cell.popup && x >= *cx && y >= *cy && x < cx + w && y < cy + h
        })
    {
        return Some(CursorFeedbackKind::Default);
    }
    if !match_state.input.ra2hd_trainer.capture {
        return None;
    }
    super::camera::spawn_pointer_world_point(
        platform,
        renderer,
        &frontend.screen,
        match_state,
        settings,
    )?;
    Some(
        match capture_target_in(
            platform,
            config,
            renderer,
            frontend,
            match_state,
            rules,
            settings,
        ) {
            Some(_) => CursorFeedbackKind::Enter,
            None => CursorFeedbackKind::NoEnter,
        },
    )
}

/// After a save is loaded: put the trainer state its trailer carries back,
/// through the recorded path so the new replay segment starts with it.
pub(crate) fn restore_after_load(state: &mut AppState, path: &std::path::Path) {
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
pub(crate) fn save_state(sim: &crate::sim::world::Simulation) -> Option<TrainerSave> {
    let save = sim.ra2hd_trainer_save();
    (!save.is_empty()).then_some(save)
}

/// A save's description, with the trainer's mark when it changed the game.
pub(crate) fn marked_description(sim: &crate::sim::world::Simulation, name: &str) -> String {
    let mark = tr("VERA:RA2HDTrainerSaveMark");
    if !sim.trainer_modified() || name.ends_with(&mark) {
        return name.to_owned();
    }
    format!("{name} {mark}")
}

/// The art the strip draws, for the presentation.
pub(crate) fn icon_entry<T: Copy>(art: &CommandBarArt<T>, cell: &BarCell) -> Option<T> {
    art.ra2hd_trainer
        .get(cell.icon)
        .and_then(|frames| frames[usize::from(cell.lit)].or(frames[0]))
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
