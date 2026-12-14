//! RA2 HD fork, phase 3 (W2.3): the campaign mission browser.
//!
//! RA2 HD's campaign page has a Select Mission button that opens a list of
//! every mission (the Electron app's `CampaignMissionList.tsx`): one side's
//! missions at a time, picked by the side tabs in the panel's header; each
//! row the mission's number and its CSF name (`Name:All01`, `Name:All01md`
//! in Yuri's Revenge), marked when it was won at the selected difficulty;
//! beside the list the selected mission's picture (its loading page, from
//! the HD pack's `missions/<map>.png`), its name and its briefing
//! (`Brief:...`), and Play Mission starts it there. Missions stay open
//! whether or not the ones before them were won, as in RA2 HD. New
//! Campaign itself keeps the emblems and starts a side's first mission.
//!
//! VERA's page for this is Ares's campaign list ([`super::ares_list`]),
//! filled with one row per mission: the campaign registry's campaign whose
//! scenario is that map (the side's campaign for its first mission, the
//! `DebugOnly` per-mission campaigns for the rest), in campaign order. A
//! mission counts as won at a difficulty when the player won it there
//! without the trainer changing the game; `[VERA] RA2HDCompleted=` keeps
//! them (`app/persistence/options_profile.rs`). Presentation and shell only.

use std::collections::BTreeMap;

use super::ares_list::ListLayout;
use crate::rules::campaigns::CampaignRegistry;
use crate::ui::shell::geom::RectPx;
use crate::ui::shell::menu_page::MenuPageButtonSpec;
use vera20k_gui::{NodeKind, NodeSpec};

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
    /// The header's tabs, in their order.
    pub const TABS: [Self; 3] = [Self::Allied, Self::Soviet, Self::Training];

    /// The side's tab button.
    pub fn tab(self) -> u16 {
        match self {
            Self::Allied => 0x7A42,
            Self::Soviet => 0x7A43,
            Self::Training => 0x7A44,
        }
    }

    /// The side whose tab is button `id`.
    pub fn from_tab(id: u16) -> Option<Self> {
        Self::TABS.into_iter().find(|side| side.tab() == id)
    }

    /// The side's name, its tab's caption.
    pub fn key(self) -> &'static str {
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

    /// The row's text: number, name, and a check mark when it was won at
    /// `difficulty` (the tab names the side).
    pub fn label(&self, difficulty: i32, text: impl Fn(&str) -> String) -> String {
        let won = self.won_at(difficulty);
        let mark = if won { "  \u{2713}" } else { "" };
        format!("{:02} \u{b7} {}{mark}", self.number, text(&self.name_key()))
    }

    /// The preview picture's name in the HD pack's `missions` folder.
    pub fn preview_name(&self) -> String {
        format!("{}.png", self.map.to_ascii_lowercase())
    }

    pub fn won_at(&self, difficulty: i32) -> bool {
        (0..8).contains(&difficulty) && self.completed & (1 << difficulty) != 0
    }
}

/// The browser's state on Ares's list: the side shown, its rows and where
/// Back goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionBrowser {
    /// Opened from the emblem page's Select Mission: Back returns there.
    pub from_emblems: bool,
    /// The side whose missions the list shows.
    pub side: MissionSide,
    /// The sides with missions, each with its tab.
    pub sides: Vec<MissionSide>,
    /// Each row's mission, in the list's row order.
    pub rows: Vec<MissionRow>,
    /// The row selected as the page opens: the side's first mission not won
    /// at the slider's difficulty, else its first.
    pub first: Option<usize>,
}

impl MissionBrowser {
    /// `side`'s rows of `all` (Allied's, or the first side's, when it has
    /// none) and their registry indices. Test switches, for captures:
    /// `VERA20K_RA2HD_BROWSER_SIDE=allied|soviet|training` picks the side,
    /// `VERA20K_RA2HD_BROWSER_ROW=<row>` the row selected.
    pub fn new(
        all: Vec<(usize, MissionRow)>,
        side: Option<MissionSide>,
        from_emblems: bool,
        difficulty: i32,
    ) -> (Vec<usize>, Self) {
        let sides: Vec<MissionSide> = MissionSide::TABS
            .into_iter()
            .filter(|side| all.iter().any(|(_, row)| row.side == *side))
            .collect();
        let test = std::env::var("VERA20K_RA2HD_BROWSER_SIDE")
            .ok()
            .and_then(|name| {
                let name = name.trim().to_ascii_lowercase();
                [
                    ("all", MissionSide::Allied),
                    ("sov", MissionSide::Soviet),
                    ("tr", MissionSide::Training),
                ]
                .into_iter()
                .find_map(|(prefix, side)| name.starts_with(prefix).then_some(side))
            });
        let wanted = side.or(test).unwrap_or(MissionSide::Allied);
        let side = (sides.iter().copied())
            .find(|side| *side == wanted)
            .or_else(|| sides.first().copied())
            .unwrap_or(wanted);
        let (indices, rows): (Vec<usize>, Vec<MissionRow>) =
            all.into_iter().filter(|(_, row)| row.side == side).unzip();
        let test_row = std::env::var("VERA20K_RA2HD_BROWSER_ROW").ok();
        let test_row = test_row.and_then(|row| row.trim().parse::<usize>().ok());
        let first = (test_row.filter(|row| *row < rows.len()))
            .or_else(|| rows.iter().position(|row| !row.won_at(difficulty)))
            .or_else(|| (!rows.is_empty()).then_some(0));
        let browser = Self {
            from_emblems,
            side,
            sides,
            rows,
            first,
        };
        (indices, browser)
    }

    /// The side tabs' buttons.
    pub fn tab_nodes(&self) -> impl Iterator<Item = NodeSpec> + '_ {
        (self.sides.iter()).map(|side| NodeSpec::new(NodeKind::Button).id(side.tab().into()))
    }

    /// The page as RA2 HD lays it out, in the dialog's pixels: the panel
    /// (24..608, 24..550) with 18 pixels of padding, the heading and the
    /// side tabs on its first row, the list, the difficulty and the slider
    /// on the left, the picture, the name and the briefing on the right.
    /// `rows` is the list's height in rows, `visible` the rows it holds.
    pub fn layout(&self, rows: i32, visible: i32) -> ListLayout {
        const LEFT: i32 = 42;
        const TOP: i32 = 42;
        const RIGHT_EDGE: i32 = 590;
        const COLUMN: i32 = 248;
        const GAP: i32 = 18;
        const TAB: [i32; 2] = [88, 24];
        const TAB_GAP: i32 = 8;
        let scrollbar = if visible <= rows { 2 } else { 12 };
        let list_top = TOP + TAB[1] + 12;
        let list_height = 2 + 19 * rows;
        let difficulty_top = list_top + list_height + 12;
        let slider_top = difficulty_top + 24;
        let half = COLUMN / 2;
        let tabs = i32::try_from(self.sides.len()).unwrap_or(0);
        let tabs_left = RIGHT_EDGE - tabs * TAB[0] - (tabs - 1).max(0) * TAB_GAP;
        let right = LEFT + COLUMN + GAP;
        let right_width = RIGHT_EDGE - right;
        let preview_height = right_width * 520 / 800;
        let title_top = list_top + preview_height + 8;
        let briefing_top = title_top + 28;
        ListLayout {
            caption: RectPx::new(LEFT, TOP, tabs_left - LEFT - GAP, TAB[1]),
            list: RectPx::new(LEFT, list_top, COLUMN - scrollbar, list_height),
            slider: RectPx::new(LEFT, slider_top, COLUMN, 22),
            difficulty_label: RectPx::new(LEFT, difficulty_top, half, 20),
            difficulty_value: RectPx::new(LEFT + half, difficulty_top, half, 20),
            summary: Some(RectPx::new(
                right,
                briefing_top,
                right_width,
                550 - 18 - briefing_top,
            )),
            ra2hd_tabs: (self.sides.iter().zip(0..))
                .map(|(side, place)| {
                    let x = tabs_left + place * (TAB[0] + TAB_GAP);
                    (side.tab(), RectPx::new(x, TOP, TAB[0], TAB[1]))
                })
                .collect(),
            ra2hd_preview: Some(RectPx::new(right, list_top, right_width, preview_height)),
            ra2hd_title: Some(RectPx::new(right, title_top, right_width, 22)),
        }
    }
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
/// breaks, each line loses its leading and trailing blanks, and blank lines
/// between paragraphs are dropped so the whole text fits beside the list.
pub fn briefing_text(text: &str) -> String {
    let text = text.replace("\\n", "\n").replace('\r', "");
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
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

#[cfg(all(test, tests_ui))]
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
        assert_eq!(row.label(0, text), "02 \u{b7} Name:All02md");
    }

    fn missions(maps: &[&str]) -> Vec<(usize, MissionRow)> {
        maps.iter()
            .enumerate()
            .map(|(index, map)| (index, MissionRow::parse(map).unwrap()))
            .collect()
    }

    #[test]
    fn the_browser_shows_one_side_from_its_first_mission_not_won() {
        let mut all = missions(&["ALL01T", "ALL02S", "SOV01T", "TRN01T"]);
        all[0].1.completed = 0b010;
        let (indices, browser) = MissionBrowser::new(all.clone(), None, true, 1);
        assert_eq!(indices, [0, 1]);
        assert_eq!(browser.side, MissionSide::Allied);
        assert_eq!(
            browser.sides,
            [
                MissionSide::Allied,
                MissionSide::Soviet,
                MissionSide::Training
            ]
        );
        assert_eq!(browser.first, Some(1));
        let (indices, soviet) = MissionBrowser::new(all, Some(MissionSide::Soviet), true, 1);
        assert_eq!((indices, soviet.first), (vec![2], Some(0)));
        // Yuri's Revenge has no training tab, and a missing side falls back.
        let yr = missions(&["SOV01UMD"]);
        let (_, yr) = MissionBrowser::new(yr, Some(MissionSide::Training), true, 1);
        assert_eq!((yr.side, yr.sides.len()), (MissionSide::Soviet, 1));
        assert_eq!(
            MissionSide::from_tab(MissionSide::Soviet.tab()),
            Some(MissionSide::Soviet)
        );
    }

    #[test]
    fn the_browser_fits_the_ra2hd_panel() {
        let (_, browser) = MissionBrowser::new(missions(&["ALL01T", "SOV01T"]), None, true, 1);
        let layout = browser.layout(16, 2);
        let parts = [
            layout.caption,
            layout.list,
            layout.slider,
            layout.difficulty_value,
        ]
        .into_iter()
        .chain(layout.summary)
        .chain(layout.ra2hd_preview)
        .chain(layout.ra2hd_title)
        .chain(layout.ra2hd_tabs.iter().map(|(_, rect)| *rect));
        let around = RectPx::around(parts).unwrap();
        assert_eq!(around.outset(18), RectPx::new(24, 24, 584, 526));
        assert_eq!(layout.ra2hd_tabs.len(), 2);
        let preview = layout.ra2hd_preview.unwrap();
        assert!(preview.x > layout.list.x + layout.list.w);
        assert_eq!(preview.w * 520 / 800, preview.h);
    }

    #[test]
    fn briefings_drop_blank_lines_and_expand_literal_breaks() {
        assert_eq!(
            briefing_text("One.\n\n Goal 1\\nGoal 2\r\n"),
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
