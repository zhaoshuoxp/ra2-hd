//! RA2 HD fork: the offline trainer's buttons on the command bar (topic 29).
//!
//! The presentation layer's part of the trainer's client side: its cells on
//! the bar's free tiles and in the pop-up above them, their pictures and
//! their tips. The state they read is the input layer's
//! (`input::ra2hd_trainer_ui`); what a cell does when pressed is the root's
//! (`input::ra2hd_trainer`).

use crate::app::PlatformState;
use crate::app::input::hotkeys::ra2hd_trainer::{GROUPS, TrainerGroup, TrainerItem};
use crate::app::input::ra2hd_trainer_ui::{BarHit, offline};
use crate::app::persistence::options_profile::RetailOptionsProfile;
use crate::app::presentation::world::{PresentationFrontend, PresentationMatch};
use crate::app::renderer_state::RendererState;
use crate::i18n::{tr, tr_fill};
use crate::render::sidebar_chrome::CommandBarArt;
use crate::sim::cheats::ra2hd_trainer::TrainerSettings;
use crate::ui::game_screen::GameScreen;
use crate::ui::main_menu_dialogs::options::ra2hd_trainer::TrainerAmount;
use crate::ui::sidebar::Rect;
use crate::ui::sidebar::command_bar::CommandBarLayout;

/// The tooltip ids of the bar's trainer buttons.
const TIP_ID_BASE: u32 = 0x7A00;
/// Tabs show when this many tiles are free beside the commands, and one more
/// for the Cheat Panel's button.
const TABS: usize = GROUPS.len();
/// The most buttons in a column of the pop-up; more go to further columns.
const POPUP_ROWS: usize = 5;

/// One trainer cell on the bar, in the bar's layout space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarCell {
    pub hit: BarHit,
    pub rect: Rect,
    /// Its picture in [`CommandBarArt::ra2hd_trainer`].
    pub icon: usize,
    /// Drawn with the button's held frame: a switch that is on, the group
    /// that shows, or a press.
    pub lit: bool,
    /// In the pop-up above the bar, drawn on a tile of its own.
    pub popup: bool,
}

fn item_icon(item: TrainerItem) -> usize {
    crate::render::sidebar_chrome::ra2hd_trainer_icon(item.icon()).unwrap_or(0)
}

fn group_icon(group: TrainerGroup) -> usize {
    crate::render::sidebar_chrome::ra2hd_trainer_icon(group.icon()).unwrap_or(0)
}

/// Whether the strip shows: the master switch is on and the match is one the
/// trainer can run in.
fn strip_shown(match_state: PresentationMatch<'_>, settings: &RetailOptionsProfile) -> bool {
    settings.ra2hd_trainer()
        && offline(
            match_state.session_mode(),
            match_state.live_network.is_some(),
        )
        && !match_state.match_diagnostics.is_replay_playback()
}

/// The trainer's cells on `layout`'s free tiles: right of the last command's
/// slot, one tile apart.
pub fn bar_cells(
    match_state: PresentationMatch<'_>,
    settings: &RetailOptionsProfile,
    layout: CommandBarLayout,
    slots: &[Option<usize>],
) -> Vec<BarCell> {
    // VERA's factory queues lie on the same tiles where they show.
    if !strip_shown(match_state, settings)
        || match_state
            .match_presentation
            .sidebar()
            .per_factory_bar()
            .on_command_bar()
    {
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
    let ui = match_state.input.ra2hd_trainer();
    // The tabs, or where they do not fit one button for the group picked.
    let tabs = free > TABS;
    let page = ui.page();
    let group = GROUPS[page];
    let settings_now = running(match_state);
    let mut cells = Vec::new();
    let mut slot = first;
    let mut anchor = None;
    let mut push = |hit, icon, lit, opens: bool| {
        if let Some(rect) = layout.slot(slot) {
            cells.push(BarCell {
                hit,
                rect,
                icon,
                lit: lit || ui.pressed() == Some(hit),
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
            let shown = ui.open() && index == page;
            push(BarHit::Tab(index), group_icon(*tab), shown, index == page);
        }
    } else {
        push(BarHit::Page(page), group_icon(group), ui.open(), true);
    }
    // The open group's functions rise above its tab in columns of up to
    // POPUP_ROWS, read top to bottom, each column standing on the bar.
    if ui.open()
        && let Some(anchor) = anchor
    {
        let items = group.items();
        let rows = items.len().min(POPUP_ROWS);
        for (column, chunk) in items.chunks(POPUP_ROWS).enumerate() {
            let skipped = rows - chunk.len();
            for (row, &item) in chunk.iter().enumerate() {
                let hit = BarHit::Item(item);
                let on = toggle_on(item, &settings_now, ui.capture());
                cells.push(BarCell {
                    hit,
                    rect: Rect {
                        x: anchor.x + column as f32 * anchor.w,
                        y: anchor.y - (rows - skipped - row) as f32 * anchor.h,
                        ..anchor
                    },
                    icon: item_icon(item),
                    lit: on || ui.pressed() == Some(hit),
                    popup: true,
                });
            }
        }
    }
    // The Cheat Panel's switch, the bar's rightmost button, lit while the
    // panel is open (Ctrl+Alt+C works it as well). Last in the list, so the
    // test switch's cell numbers stay.
    if let Some(rect) = layout.slot(slot) {
        cells.push(BarCell {
            hit: BarHit::Panel,
            rect,
            icon: crate::render::sidebar_chrome::ra2hd_trainer_icon("panel").unwrap_or(0),
            lit: match_state.flags.cheat_panel_open || ui.pressed() == Some(BarHit::Panel),
            popup: false,
        });
    }
    cells
}

/// The trainer's settings as the match runs them.
pub fn running(match_state: PresentationMatch<'_>) -> TrainerSettings {
    match_state
        .sim_runtime
        .runtime()
        .map(|runtime| runtime.simulation.ra2hd_trainer_settings())
        .unwrap_or_default()
}

/// Whether the bar has the Cheat Panel's switch, so that the panel needs no
/// button of its own on the battlefield: the switch shows with a picture, or
/// would on a bar the player has folded away.
pub fn has_panel_switch(
    platform: &PlatformState,
    renderer: &RendererState,
    screen: &GameScreen,
    match_state: PresentationMatch<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> bool {
    if !strip_shown(match_state, settings) {
        return false;
    }
    let Some(chrome) =
        crate::app::presentation::sidebar_render::current_sidebar_chrome(match_state, rules)
    else {
        return false;
    };
    let Some((layout, slots)) =
        crate::app::presentation::sidebar_build::command_bar::open_layout_and_slots(
            platform,
            renderer,
            screen,
            match_state,
            rules,
            settings,
        )
    else {
        return false;
    };
    // A defeat folds the bar for good while the match goes on.
    if match_state
        .match_presentation
        .sidebar()
        .gadgets()
        .command_bar_closed
        && match_state
            .sim_runtime
            .runtime()
            .is_some_and(|runtime| runtime.simulation.local_player_defeated())
    {
        return false;
    }
    bar_cells(match_state, settings, layout, &slots)
        .iter()
        .any(|cell| {
            cell.hit == BarHit::Panel && icon_entry(&chrome.command_bar, cell).is_some()
        })
}

/// Whether a switch is on.
pub fn toggle_on(item: TrainerItem, settings: &TrainerSettings, capture: bool) -> bool {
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
        TrainerItem::FastRecharge => settings.fast_recharge || flags.instant_superweapons,
        _ => false,
    }
}

/// The bar's trainer cells in frame pixels, for the pointer.
pub fn cells_in_frame(
    platform: &PlatformState,
    renderer: &RendererState,
    screen: &GameScreen,
    match_state: PresentationMatch<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Vec<(BarCell, [i32; 4])> {
    let Some((layout, slots)) =
        crate::app::presentation::sidebar_build::command_bar::layout_and_slots(
            platform,
            renderer,
            screen,
            match_state,
            rules,
            settings,
        )
    else {
        return Vec::new();
    };
    let frame = crate::app::presentation::sidebar_surface::sidebar_frame(
        platform,
        settings,
        renderer,
        screen,
        match_state.match_presentation.sidebar_layout_spec(),
    );
    bar_cells(match_state, settings, layout, &slots)
        .into_iter()
        .map(|cell| (cell, frame.bar_rect_to_frame_px(cell.rect)))
        .collect()
}

fn holds([cx, cy, w, h]: [i32; 4], (x, y): (i32, i32)) -> bool {
    x >= cx && y >= cy && x < cx + w && y < cy + h
}

/// What the trainer cell under the pointer does.
pub fn cell_under_pointer(
    platform: &PlatformState,
    renderer: &RendererState,
    screen: &GameScreen,
    match_state: PresentationMatch<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Option<BarHit> {
    let pointer = match_state.input.cursor_px();
    cells_in_frame(platform, renderer, screen, match_state, rules, settings)
        .into_iter()
        .find(|(_, rect)| holds(*rect, pointer))
        .map(|(cell, _)| cell.hit)
}

/// Whether the pointer is over the pop-up, which stands on the battlefield:
/// the cursor is the arrow there (`input::ra2hd_trainer_ui::cursor`).
pub fn over_popup(
    platform: &PlatformState,
    renderer: &RendererState,
    screen: &GameScreen,
    match_state: PresentationMatch<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> bool {
    if !match_state.input.ra2hd_trainer().open() {
        return false;
    }
    let pointer = match_state.input.cursor_px();
    cells_in_frame(platform, renderer, screen, match_state, rules, settings)
        .iter()
        .any(|(cell, rect)| cell.popup && holds(*rect, pointer))
}

/// The bar's trainer tips: each button's name, a switch's state; only the
/// pop-up buttons' while `popup` is set, the bar's own otherwise. The
/// pop-up's stand over the tactical view, so they register ahead of its
/// region, which registration order would otherwise let win.
pub fn tooltips(
    platform: &PlatformState,
    renderer: &RendererState,
    frontend: PresentationFrontend<'_>,
    match_state: PresentationMatch<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
    popup: bool,
) -> Vec<crate::ui::tooltips::TipRegion> {
    let running = running(match_state);
    cells_in_frame(
        platform,
        renderer,
        frontend.screen,
        match_state,
        rules,
        settings,
    )
    .into_iter()
    .enumerate()
    .filter(|(_, (cell, _))| cell.popup == popup)
    .map(
        |(index, (cell, [x, y, w, h]))| {
            crate::ui::tooltips::TipRegion::new(
                TIP_ID_BASE + index as u32,
                crate::ui::tooltips::TipRect::new(x, y, w, h),
                tip_text(cell, settings, &running),
            )
        },
    )
    .collect()
}

/// A cell's tip: its name, and a switch's state.
pub fn tip_text(
    cell: BarCell,
    settings: &RetailOptionsProfile,
    running: &TrainerSettings,
) -> String {
    match cell.hit {
        BarHit::Tab(index) => tr(GROUPS[index].label_key()),
        BarHit::Panel => tr("VERA:RA2HDTrainerPanelTip"),
        BarHit::Page(index) => tr_fill(
            "VERA:RA2HDTrainerPageTip",
            &[("group", &tr(GROUPS[index].label_key()))],
        ),
        BarHit::Item(item) => {
            // A pressed button is lit too: whether the switch is on is the
            // match's to say, but for capture, which only the bar knows.
            let on = if item == TrainerItem::Capture {
                cell.lit
            } else {
                toggle_on(item, running, false)
            };
            let name = item_label(item, settings, on.then_some(running));
            if item.is_toggle() {
                let state = tr(if on {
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

/// A function's name with the amount it uses: a switch that is on runs with
/// `running`'s, which the Cheat Panel may have set, the others will use the
/// Options page's.
pub fn item_label(
    item: TrainerItem,
    settings: &RetailOptionsProfile,
    running: Option<&TrainerSettings>,
) -> String {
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
            amount.label(match (item, running) {
                (TrainerItem::KeepMinimum, Some(now)) => now.flags.money_target,
                (TrainerItem::DamageBoost, Some(now)) => i32::from(now.flags.damage_scale),
                (TrainerItem::FastUnits, Some(now)) => i32::from(now.fast_units_seconds),
                _ => options.get(amount),
            })
        ),
        None => tr(item.label_key()),
    }
}

/// The art the strip draws, for the presentation.
pub fn icon_entry<T: Copy>(art: &CommandBarArt<T>, cell: &BarCell) -> Option<T> {
    art.ra2hd_trainer
        .get(cell.icon)
        .and_then(|frames| frames[usize::from(cell.lit)].or(frames[0]))
}
