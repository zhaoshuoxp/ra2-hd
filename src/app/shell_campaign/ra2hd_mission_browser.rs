//! RA2 HD fork, phase 3 (W2.3): the campaign mission browser's routes
//! (tools/ra2hd/README.md, topic 34; the list itself is
//! `ui/campaign_shell/ra2hd_missions.rs`).
//!
//! Select Mission on the emblem page reopens dialog `0x94` with the mission
//! list, a side tab reopens it with that side's missions, Back on that list
//! reopens the emblem page; a mission won without
//! the trainer is noted at the difficulty it was played at and saved to
//! `VERA.INI` as the result screen is left.

use super::{App, AppState};
use crate::app::shell_route::ShellRoute;
use crate::ui::campaign_shell::ares_list::AresCampaignList;
use crate::ui::campaign_shell::ra2hd_missions::{MissionRow, MissionSide};
use crate::ui::campaign_shell::{CAMPAIGN_DIALOG, CampaignMenu, CampaignShellState};

/// Test switch: `VERA20K_RA2HD_BROWSER=1` opens the campaign page on the
/// mission browser, for captures (`VERA20K_RA2HD_BROWSER_SIDE` picks the
/// side).
pub(super) fn test_open(
    process_assets: &crate::app::process_assets::ProcessAssets,
    options_profile: &crate::app::persistence::options_profile::RetailOptionsProfile,
    menu: CampaignMenu,
) -> CampaignMenu {
    let on = std::env::var("VERA20K_RA2HD_BROWSER").is_ok_and(|value| value.trim() == "1");
    match process_assets.campaigns() {
        Some(campaigns) if on && process_assets.client_campaigns().is_none() => {
            CampaignMenu::AresList(AresCampaignList::ra2hd_missions(
                Some(campaigns),
                options_profile.ra2hd_completed(),
                None,
                true,
                options_profile.difficulty(),
            ))
        }
        _ => menu,
    }
}

/// The browser opens with its first mission not won selected, as its list
/// node does (`MissionBrowser::first`).
pub(super) fn select_first(campaign: Option<&mut CampaignShellState>) {
    let Some(campaign) = campaign else {
        return;
    };
    let first = campaign.menu().list().and_then(|list| list.ra2hd()?.first);
    if let Some(row) = first {
        campaign.list_selected(row);
    }
}

/// The speed a campaign started from the page plays at: Faster, the notch
/// below 90/s (`ui::shell::game_speed`), where gamemd starts every mission at
/// Fast (2). Restart and the next mission keep the speed played at.
const CAMPAIGN_GAME_SPEED: i32 = 1;

/// RA2 HD fork (topic 39): the launch options a campaign started from the
/// page gets, none in retail.
pub(super) fn campaign_options() -> Option<crate::app::match_bootstrap::CampaignLaunchOptions> {
    Some(crate::app::match_bootstrap::CampaignLaunchOptions {
        game_speed: CAMPAIGN_GAME_SPEED,
        build_off_ally: crate::sim::game_options::GameOptions::default().build_off_ally,
        scenario_directory: None,
    })
}

/// What the campaign page shows when it reopens.
pub(super) enum Ra2hdCampaignPage {
    /// Its own menu (the emblems).
    Emblems,
    /// The mission browser on a side, its default side for `None`.
    Browser(Option<MissionSide>),
}

impl App {
    /// Reopen the campaign page on `page`, keeping the slider's
    /// difficulty.
    pub(super) fn ra2hd_reopen(state: &mut AppState, page: Ra2hdCampaignPage) {
        let difficulty = (state.frontend.campaign.as_ref())
            .map_or(state.settings.difficulty(), CampaignShellState::difficulty);
        Self::destroy_current_shell_dialog(&mut state.frontend, &mut state.dialogs);
        let menu = match page {
            Ra2hdCampaignPage::Browser(side) => {
                CampaignMenu::AresList(AresCampaignList::ra2hd_missions(
                    state.process_assets.campaigns(),
                    state.settings.ra2hd_completed(),
                    side,
                    true,
                    difficulty,
                ))
            }
            Ra2hdCampaignPage::Emblems => {
                Self::campaign_menu(state.shell_rules.rules(), &state.process_assets)
            }
        };
        let mut campaign = CampaignShellState::open(difficulty, menu);
        select_first(Some(&mut campaign));
        state.frontend.campaign = Some(campaign);
        // The slider's art is made for the page's slider, which the browser
        // moves.
        state.frontend.campaign_art = None;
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

#[cfg(all(test, tests_app))]
mod tests {
    use crate::ui::shell::game_speed::SpeedContext;

    #[test]
    fn a_campaign_starts_one_notch_below_ninety() {
        let speed = super::campaign_options().unwrap().game_speed;
        let ninety = SpeedContext::Offline
            .visual_position(i32::from(crate::sim::game_options::GAME_SPEED_90_TPS));
        assert_eq!(SpeedContext::Offline.visual_position(speed), ninety - 1);
    }
}
