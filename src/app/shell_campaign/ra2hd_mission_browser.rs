//! RA2 HD fork, phase 3 (W2.3): the campaign mission browser's routes
//! (tools/ra2hd/README.md, topic 34; the list itself is
//! `ui/campaign_shell/ra2hd_missions.rs`).
//!
//! Select Mission on the emblem page reopens dialog `0x94` with the mission
//! list; Back on that list reopens the emblem page; a mission won without
//! the trainer is noted at the difficulty it was played at and saved to
//! `VERA.INI` as the result screen is left.

use super::{App, AppState};
use crate::app::shell_route::ShellRoute;
use crate::ui::campaign_shell::ares_list::AresCampaignList;
use crate::ui::campaign_shell::ra2hd_missions::MissionRow;
use crate::ui::campaign_shell::{CAMPAIGN_DIALOG, CampaignMenu, CampaignShellState};

/// Test switch: `VERA20K_RA2HD_BROWSER_ROW=<row>` selects that row of the
/// mission browser as the page opens, so a capture shows its briefing.
pub(super) fn test_select(campaign: Option<&mut CampaignShellState>) {
    let row = std::env::var("VERA20K_RA2HD_BROWSER_ROW").ok();
    let Some(row) = row.and_then(|row| row.trim().parse::<usize>().ok()) else {
        return;
    };
    if let Some(campaign) =
        campaign.filter(|c| c.menu().list().is_some_and(|l| l.ra2hd().is_some()))
    {
        campaign.list_selected(row);
    }
}

impl App {
    /// Reopen the campaign page with the mission browser (`browser`) or the
    /// page's own menu, keeping the slider's difficulty.
    pub(super) fn ra2hd_show_campaign_menu(state: &mut AppState, browser: bool) {
        let difficulty = (state.frontend.campaign.as_ref())
            .map_or(state.settings.difficulty(), CampaignShellState::difficulty);
        Self::destroy_current_shell_dialog(&mut state.frontend, &mut state.dialogs);
        let menu = if browser {
            CampaignMenu::AresList(AresCampaignList::ra2hd_missions(
                state.process_assets.campaigns(),
                state.settings.ra2hd_completed(),
                true,
            ))
        } else {
            Self::campaign_menu(state.shell_rules.rules(), &state.process_assets)
        };
        state.frontend.campaign = Some(CampaignShellState::open(difficulty, menu));
        Self::show_shell_page(
            &mut state.frontend,
            &mut state.dialogs,
            ShellRoute::Campaign,
            CAMPAIGN_DIALOG,
        );
    }

    /// Whether Back on the page returns to the emblem page: the browser
    /// was opened from it.
    pub(super) fn ra2hd_back_to_emblems(state: &AppState) -> bool {
        (state.frontend.campaign.as_ref())
            .and_then(|campaign| campaign.menu().list()?.ra2hd())
            .is_some_and(|browser| browser.from_emblems)
    }

    /// The campaign mission that just ended was won without the trainer:
    /// note it at its difficulty and save the profile when that is new.
    pub(crate) fn ra2hd_note_mission_won(state: &mut AppState) {
        let Some(campaign) = state.match_state.startup.installed_campaign() else {
            return;
        };
        let (scenario, difficulty) = (campaign.scenario().to_owned(), campaign.difficulty());
        let Some(row) = MissionRow::parse(&scenario) else {
            return;
        };
        let route = crate::app::match_runtime::sim_host::SimWrite::Lifecycle;
        let Some(runtime) = state.match_state.sim_runtime.write_sim(route) else {
            return;
        };
        let sim = &runtime.simulation;
        let Some(owner) = sim.session().current_house() else {
            return;
        };
        let won = sim.ready_outcome_for_owner(owner).is_some_and(|outcome| {
            outcome.kind == crate::sim::house_state::HouseOutcomeKind::Victory
        });
        if !won || sim.ra2hd_trainer_save().modified {
            return;
        }
        if state.settings.note_ra2hd_completed(&row.map, difficulty) {
            log::info!(
                "Campaign mission {} won at difficulty {difficulty}",
                row.map
            );
            crate::app::persistence::options::persist_options_profile(
                &state.config,
                &state.settings,
            );
        }
    }
}
