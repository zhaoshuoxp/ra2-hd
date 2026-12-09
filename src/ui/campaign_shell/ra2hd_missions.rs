//! RA2 HD fork, phase 3 (W2.3): the campaign mission browser.
//!
//! RA2 HD's campaign page has a Select Mission button that opens a list of
//! every mission (the Electron app's `CampaignMissionList.tsx`): each row the
//! side, the mission's number and its CSF name (`Name:All01`, `Name:All01md`
//! in Yuri's Revenge), marked when it was won at the selected difficulty;
//! the selected mission's briefing (`Brief:...`) shows under the slider, and
//! Play Mission starts it there. Missions stay open whether or not the ones
//! before them were won, as in RA2 HD.
//!
//! VERA's page for this is Ares's campaign list ([`super::ares_list`]),
//! filled with one row per mission: the campaign registry's campaign whose
//! scenario is that map (the side's campaign for its first mission, the
//! `DebugOnly` per-mission campaigns for the rest), in campaign order. A
//! mission counts as won at a difficulty when the player won it there
//! without the trainer changing the game; `[VERA] RA2HDCompleted=` keeps
//! them (`app/persistence/options_profile.rs`). Presentation and shell only.

use std::collections::BTreeMap;

use crate::rules::campaigns::CampaignRegistry;
use crate::ui::shell::menu_page::MenuPageButtonSpec;

/// The stock page's Select Mission button.
pub const MISSIONS_BUTTON: u16 = 0x7A40;

/// The stock page's right panel button (the first slot, as Ares's Load).
pub const MISSIONS_BUTTON_SPEC: MenuPageButtonSpec = MenuPageButtonSpec::new(
    MISSIONS_BUTTON,
    122,
    "GUI:SelectMission",
    "GUI:SelectMission",
);

/// The side of a mission, by its map's prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MissionSide {
    Training,
    Allied,
    Soviet,
}

impl MissionSide {
    fn key(self) -> &'static str {
        match self {
            Self::Training => "GUI:TutorialCampaign",
            Self::Allied => "GUI:Allies",
            Self::Soviet => "GUI:Soviets",
        }
    }

    fn stem(self) -> &'static str {
        match self {
            Self::Training => "Trn",
            Self::Allied => "All",
            Self::Soviet => "Sov",
        }
    }
}

/// One mission row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionRow {
    /// The map's name without `.MAP`, upper case (`ALL01UMD`).
    pub map: String,
    pub side: MissionSide,
    pub number: u32,
    /// A Yuri's Revenge map (its name ends in `MD`).
    pub yr: bool,
    /// Bit `1 << difficulty` for each difficulty it was won at.
    pub completed: u8,
}

impl MissionRow {
    /// `ALL01UMD.MAP`, `sov12s.map`, `TRN01T`: the side and number.
    pub fn parse(scenario: &str) -> Option<Self> {
        let map = scenario.trim().to_ascii_uppercase();
        let map = map.strip_suffix(".MAP").unwrap_or(&map).to_owned();
        let side = match map.get(..3)? {
            "TRN" => MissionSide::Training,
            "ALL" => MissionSide::Allied,
            "SOV" => MissionSide::Soviet,
            _ => return None,
        };
        let number = map.get(3..5)?.parse().ok()?;
        let yr = map.ends_with("MD");
        Some(Self {
            map,
            side,
            number,
            yr,
            completed: 0,
        })
    }

    /// The mission's CSF suffix: `All01`, or `All01md` in Yuri's Revenge.
    fn csf_stem(&self) -> String {
        let md = if self.yr { "md" } else { "" };
        format!("{}{:02}{md}", self.side.stem(), self.number)
    }

    /// `Name:All01md`.
    pub fn name_key(&self) -> String {
        format!("Name:{}", self.csf_stem())
    }

    /// `Brief:All01md`.
    pub fn briefing_key(&self) -> String {
        format!("Brief:{}", self.csf_stem())
    }

    /// The row's text: side, number, name, and a check mark when it was won
    /// at `difficulty`.
    pub fn label(&self, difficulty: i32, text: impl Fn(&str) -> String) -> String {
        let won = self.won_at(difficulty);
        let mark = if won { "  \u{2713}" } else { "" };
        format!(
            "{} {:02} \u{b7} {}{mark}",
            text(self.side.key()),
            self.number,
            text(&self.name_key()),
        )
    }

    pub fn won_at(&self, difficulty: i32) -> bool {
        (0..8).contains(&difficulty) && self.completed & (1 << difficulty) != 0
    }
}

/// The browser's state on Ares's list: the rows and where Back goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionBrowser {
    /// Opened from the emblem page's Select Mission: Back returns there.
    pub from_emblems: bool,
    /// Each row's mission, in the list's row order.
    pub rows: Vec<MissionRow>,
}

/// The registry index and mission of each row: one per map, in side and
/// number order, the first campaign naming the map winning. Test switch:
/// `VERA20K_RA2HD_BROWSER_COMPLETED=<RA2HDCompleted value>` stands in for
/// `completed`, for captures, which start from a fresh profile.
pub fn rows(
    campaigns: Option<&CampaignRegistry>,
    completed: &BTreeMap<String, u8>,
) -> Vec<(usize, MissionRow)> {
    let test = std::env::var("VERA20K_RA2HD_BROWSER_COMPLETED")
        .ok()
        .map(|value| parse_completed(&value));
    let completed = test.as_ref().unwrap_or(completed);
    let mut rows: Vec<(usize, MissionRow)> = Vec::new();
    for (index, campaign) in campaigns
        .into_iter()
        .flat_map(CampaignRegistry::iter)
        .enumerate()
    {
        let Some(mut row) = MissionRow::parse(campaign.scenario()) else {
            continue;
        };
        if rows.iter().any(|(_, seen)| seen.map == row.map) {
            continue;
        }
        row.completed = completed.get(&row.map).copied().unwrap_or(0);
        rows.push((index, row));
    }
    rows.sort_by(|(_, a), (_, b)| (a.side, a.number, &a.map).cmp(&(b.side, b.number, &b.map)));
    rows
}

/// A briefing as the browser shows it: literal `\n` sequences are line
/// breaks, and blank lines between paragraphs are dropped so the whole text
/// fits under the slider.
pub fn briefing_text(text: &str) -> String {
    let text = text.replace("\\n", "\n").replace('\r', "");
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines.join("\n")
}

/// `[VERA] RA2HDCompleted=`: `MAP:mask` pairs separated by commas.
pub fn parse_completed(value: &str) -> BTreeMap<String, u8> {
    value
        .split(',')
        .filter_map(|pair| {
            let (map, mask) = pair.split_once(':')?;
            let map = map.trim().to_ascii_uppercase();
            let mask = mask.trim().parse::<u8>().ok()?;
            (!map.is_empty() && mask != 0).then_some((map, mask))
        })
        .collect()
}

pub fn format_completed(completed: &BTreeMap<String, u8>) -> String {
    completed
        .iter()
        .filter(|(_, mask)| **mask != 0)
        .map(|(map, mask)| format!("{map}:{mask}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_parse_to_side_number_and_edition() {
        let row = MissionRow::parse("all01umd.map").unwrap();
        assert_eq!(
            (row.side, row.number, row.yr),
            (MissionSide::Allied, 1, true)
        );
        assert_eq!(row.map, "ALL01UMD");
        assert_eq!(row.name_key(), "Name:All01md");
        let ra2 = MissionRow::parse("SOV12S.MAP").unwrap();
        assert_eq!(
            (ra2.side, ra2.number, ra2.yr),
            (MissionSide::Soviet, 12, false)
        );
        assert_eq!(ra2.briefing_key(), "Brief:Sov12");
        assert_eq!(
            MissionRow::parse("TRN02T").unwrap().name_key(),
            "Name:Trn02"
        );
        assert!(MissionRow::parse("TUT01.MAP").is_none());
    }

    #[test]
    fn rows_are_marked_at_the_selected_difficulty() {
        let mut row = MissionRow::parse("ALL02UMD.MAP").unwrap();
        row.completed = 0b010;
        let text = |key: &str| key.to_owned();
        assert!(row.label(1, text).ends_with("\u{2713}"));
        assert!(!row.label(2, text).ends_with("\u{2713}"));
        assert_eq!(row.label(0, text), "GUI:Allies 02 \u{b7} Name:All02md");
    }

    #[test]
    fn briefings_drop_blank_lines_and_expand_literal_breaks() {
        assert_eq!(
            briefing_text("One.\n\nGoal 1\\nGoal 2\r\n"),
            "One.\nGoal 1\nGoal 2"
        );
    }

    #[test]
    fn completion_round_trips_through_the_ini_value() {
        let completed = parse_completed("ALL01UMD:3, sov02t:4,bad,X:0");
        assert_eq!(completed.get("ALL01UMD"), Some(&3));
        assert_eq!(completed.get("SOV02T"), Some(&4));
        assert_eq!(completed.len(), 2);
        assert_eq!(format_completed(&completed), "ALL01UMD:3,SOV02T:4");
    }
}
