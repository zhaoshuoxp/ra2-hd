//! RA2 HD fork: the offline trainer's input state and capture cursor
//! (topic 29).
//!
//! The input layer's part of the trainer's client side: what the match's
//! input state keeps for it ([`TrainerUi`]), what a bar cell does
//! ([`BarHit`]), and the capture mode's pick and cursor. The bar's cells and
//! tips are the presentation layer's (`input::ra2hd_trainer_bar`); admission,
//! commands and saves need the whole client and stay with the root
//! (`input::ra2hd_trainer`).

use crate::app::PlatformState;
use crate::app::input::commands::PickWorld;
use crate::app::input::cursor::CursorPresentationFacts;
use crate::app::input::hotkeys::ra2hd_trainer::{GROUPS, TrainerItem};
use crate::app::input::state::MatchInputState;
use crate::app::match_runtime::session::SessionMode;
use crate::app::persistence::options_profile::RetailOptionsProfile;
use crate::app::renderer_state::RendererState;
use crate::app::types::CursorFeedbackKind;
use crate::ui::game_screen::GameScreen;
use crate::ui::main_menu_dialogs::options::ra2hd_trainer::TrainerOptions;
use crate::ui::sidebar::SidebarChromeLayoutSpec;

/// The trainer's client state in a match.
#[derive(Debug, Clone, Default)]
pub struct TrainerUi {
    /// The group whose tab was picked last.
    page: usize,
    /// Its functions show in the pop-up above the tab.
    open: bool,
    /// Capture waits for a click on an enemy or neutral object.
    capture: bool,
    /// The bar cell a left press went down on.
    pressed: Option<BarHit>,
    /// A right press went down on a cell: its release is the trainer's too,
    /// wherever it lands, and no other right release is.
    right_pressed: bool,
    /// Functions the hotkey dispatch handed over (a key, or a layout's
    /// button bound to a trainer command), for the frame's service, which
    /// has the whole client state they run on.
    queued: Vec<TrainerItem>,
    /// The Options page's amounts at the last look, to tell a change.
    options: Option<TrainerOptions>,
}

impl TrainerUi {
    /// What a new world keeps: nothing.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether the capture cursor mode is on.
    pub fn capture(&self) -> bool {
        self.capture
    }

    pub fn set_capture(&mut self, capture: bool) {
        self.capture = capture;
    }

    /// Turn the capture cursor mode over; whether it is on now.
    pub fn toggle_capture(&mut self) -> bool {
        self.capture = !self.capture;
        self.capture
    }

    /// The group that shows, among [`GROUPS`].
    pub fn page(&self) -> usize {
        self.page % GROUPS.len()
    }

    /// Whether the group's pop-up is open.
    pub fn open(&self) -> bool {
        self.open
    }

    /// The bar cell a left press went down on.
    pub fn pressed(&self) -> Option<BarHit> {
        self.pressed
    }

    pub fn set_pressed(&mut self, pressed: Option<BarHit>) {
        self.pressed = pressed;
    }

    /// A right press on a cell.
    pub fn press_right(&mut self) {
        self.right_pressed = true;
    }

    /// A right release: whether its press began on a cell.
    pub fn release_right(&mut self) -> bool {
        std::mem::take(&mut self.right_pressed)
    }

    /// The match lost the pointer (a menu, the focus): the press is off, and
    /// a later release elsewhere is not its own.
    pub fn cancel_press(&mut self) {
        self.pressed = None;
        self.right_pressed = false;
    }

    /// Hand `item` to the frame's service (`input::ra2hd_trainer::service`).
    pub fn queue(&mut self, item: TrainerItem) {
        self.queued.push(item);
    }

    /// The functions handed over since the last service, in order.
    pub fn take_queued(&mut self) -> Vec<TrainerItem> {
        std::mem::take(&mut self.queued)
    }

    /// Note the Options page's amounts; the ones noted before when they
    /// changed since.
    pub fn see_options(&mut self, options: TrainerOptions) -> Option<TrainerOptions> {
        self.options
            .replace(options)
            .filter(|before| *before != options)
    }

    /// A tab opens its group's pop-up; the open one's tab closes it.
    pub fn click_tab(&mut self, index: usize) {
        self.open = !(self.open && self.page == index);
        self.page = index;
    }

    /// The page button opens and closes its group's pop-up.
    pub fn click_page(&mut self) {
        self.open = !self.open;
    }

    /// Where the tabs do not fit: the next group, opened.
    pub fn next_page(&mut self) {
        self.page = (self.page + 1) % GROUPS.len();
        self.open = true;
    }
}

/// What a trainer cell on the bar does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarHit {
    /// A group's tab.
    Tab(usize),
    /// The page button where the tabs do not fit, showing its group: the
    /// next page, or with the right button the previous one.
    Page(usize),
    Item(TrainerItem),
    /// Opens and closes VERA's Cheat Panel.
    Panel,
}

/// Whether a match is one the trainer can run in: an offline skirmish or
/// campaign mission.
pub fn offline(mode: SessionMode, networked: bool) -> bool {
    matches!(mode, SessionMode::Campaign | SessionMode::Skirmish) && !networked
}

/// The object under the pointer that capture would take.
#[allow(clippy::too_many_arguments, reason = "disjoint narrow borrows for the capture pick")]
pub fn capture_target(
    platform: &PlatformState,
    renderer: &RendererState,
    screen: &GameScreen,
    input: &MatchInputState,
    sidebar_layout_spec: &SidebarChromeLayoutSpec,
    over_chrome: bool,
    pick: PickWorld<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Option<u64> {
    let (x, y) = super::camera::spawn_pointer_world_point(
        platform,
        renderer,
        screen,
        input,
        sidebar_layout_spec,
        settings,
        over_chrome,
        pick.sim_runtime,
    )?;
    let target = super::commands::visible_object_under_point(pick, rules, x, y)?;
    let runtime = pick.sim_runtime.runtime()?;
    runtime
        .simulation
        .ra2hd_capturable(target, &runtime.resources.rules)
        .then_some(target)
}

/// The capture mode's cursor: Enter over a target, No Enter elsewhere on
/// the battlefield.
#[allow(clippy::too_many_arguments, reason = "disjoint narrow borrows for cursor feedback")]
pub fn cursor(
    platform: &PlatformState,
    renderer: &RendererState,
    screen: &GameScreen,
    input: &MatchInputState,
    facts: &CursorPresentationFacts<'_>,
    pick: PickWorld<'_>,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    settings: &RetailOptionsProfile,
) -> Option<CursorFeedbackKind> {
    // Over the pop-up, which stands on the battlefield: the arrow.
    if facts.ra2hd_trainer_over_popup {
        return Some(CursorFeedbackKind::Default);
    }
    if !input.ra2hd_trainer().capture {
        return None;
    }
    let sidebar_layout_spec = facts.camera_world.sidebar_layout_spec;
    super::camera::spawn_pointer_world_point(
        platform,
        renderer,
        screen,
        input,
        sidebar_layout_spec,
        settings,
        facts.pointer_over_chrome,
        pick.sim_runtime,
    )?;
    Some(
        match capture_target(
            platform,
            renderer,
            screen,
            input,
            sidebar_layout_spec,
            facts.pointer_over_chrome,
            pick,
            rules,
            settings,
        ) {
            Some(_) => CursorFeedbackKind::Enter,
            None => CursorFeedbackKind::NoEnter,
        },
    )
}

#[cfg(all(test, tests_app_input_d_z))]
mod tests {
    use super::*;
    use crate::ui::main_menu_dialogs::options::ra2hd_trainer::TrainerAmount;

    /// A right release is the trainer's only when its press was, and a menu
    /// that opens in between drops both presses.
    #[test]
    fn releases_go_to_the_owner_of_their_press() {
        let mut ui = TrainerUi::default();
        assert!(!ui.release_right());
        ui.press_right();
        assert!(ui.release_right());
        assert!(!ui.release_right());
        ui.press_right();
        ui.set_pressed(Some(BarHit::Panel));
        ui.cancel_press();
        assert_eq!(ui.pressed(), None);
        assert!(!ui.release_right());
    }

    /// Only a change on the Options page reaches a running switch, so the
    /// Cheat Panel's amounts are not overwritten.
    #[test]
    fn options_are_reported_only_when_they_change() {
        let mut ui = TrainerUi::default();
        let before = TrainerOptions::default();
        assert_eq!(ui.see_options(before), None);
        assert_eq!(ui.see_options(before), None);
        let mut after = before;
        after.set(TrainerAmount::Credits, i32::MAX);
        assert_eq!(ui.see_options(after), Some(before));
        assert_eq!(ui.see_options(after), None);
    }
}
