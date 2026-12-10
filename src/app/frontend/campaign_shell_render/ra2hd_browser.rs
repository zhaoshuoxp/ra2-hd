//! RA2 HD fork, phase 3 (tools/ra2hd/README.md, topic 34): the mission
//! browser's paint on dialog `0x94` (`ui/campaign_shell/ra2hd_missions.rs`).
//!
//! As the RA2 HD Electron browser draws it: a dark panel (`#080604` at alpha
//! 0xf0, a one-pixel `#862b24` rim) around the page, the side tabs as its
//! buttons (fill `#170b09` at alpha 0xe8, the rim `#862b24`, the selected
//! side's `#ffb137`), the selected mission's picture, its name and its
//! briefing beside the list.

use crate::app::frontend::shell_pass::TexturedDraw;
use crate::app::renderer_state::RendererState;
use crate::app::strings::Strings;
use crate::render::batch::SpriteInstance;
use crate::render::main_menu_shell_chrome::{CampaignShellArt, MainMenuShellChromeEntry};
use crate::render::ra2hd_mission_preview::MissionPreview;
use crate::render::shell_paint::{PARENT_BACKGROUND_DEPTH, PaintLabel, SHELL_TEXT_RGB_ENABLED};
use crate::ui::campaign_shell::ares_list::ListLayout;
use crate::ui::campaign_shell::ra2hd_missions::{MissionBrowser, MissionRow, briefing_text};
use crate::ui::campaign_shell::{CampaignLayout, CampaignMenu, CampaignShellState};
use crate::ui::shell::geom::{RectPx, ShellAlign};

/// The panel's depth, behind the list and the slider.
const PANEL_DEPTH: f32 = PARENT_BACKGROUND_DEPTH - 0.000005;
/// The tabs' and the picture's, on the panel.
const ON_PANEL_DEPTH: f32 = PARENT_BACKGROUND_DEPTH - 0.00001;

/// The browser on `menu`, when the list is it.
fn browser(menu: &CampaignMenu) -> Option<&MissionBrowser> {
    menu.list()?.ra2hd()
}

/// The mission the list has selected.
pub(super) fn selected(campaign: &CampaignShellState) -> Option<&MissionRow> {
    let list = campaign.menu().list()?;
    let index = campaign.listed()?;
    let row = list.campaigns().iter().position(|&i| i == index)?;
    list.ra2hd()?.rows.get(row)
}

/// A one-pixel rim around `rect`, `edge` window pixels thick.
fn push_rim(
    out: &mut Vec<SpriteInstance>,
    texel: MainMenuShellChromeEntry,
    rect: RectPx,
    edge: i32,
    depth: f32,
) {
    for line in [
        RectPx::new(rect.x, rect.y, rect.w, edge),
        RectPx::new(rect.x, rect.y + rect.h - edge, rect.w, edge),
        RectPx::new(rect.x, rect.y, edge, rect.h),
        RectPx::new(rect.x + rect.w - edge, rect.y, edge, rect.h),
    ] {
        crate::render::shell_paint::push_entry(out, texel, line, depth);
    }
}

/// The panel around the page, 18 authored pixels out, and the side tabs on
/// it. Whether it drew.
pub(super) fn panel(
    out: &mut Vec<SpriteInstance>,
    art: &CampaignShellArt,
    layout: &CampaignLayout,
    menu: &CampaignMenu,
) -> bool {
    let Some(((fill, rim), browser)) = art.ra2hd_panel.zip(browser(menu)) else {
        return false;
    };
    let Some(list) = menu.list().map(|list| layout.list(list)) else {
        return false;
    };
    let parts = [list.caption, list.list, list.slider, list.difficulty_label]
        .into_iter()
        .chain(list.summary)
        .chain(list.ra2hd_preview)
        .chain(list.ra2hd_title)
        .chain(list.ra2hd_tabs.iter().map(|(_, rect)| *rect));
    let Some(around) = RectPx::around(parts) else {
        return false;
    };
    let factor = layout.scale.factor();
    let panel = around.outset((18.0 * factor).round() as i32);
    let edge = factor.round().max(1.0) as i32;
    crate::render::shell_paint::push_entry(out, fill, panel, PANEL_DEPTH);
    push_rim(out, rim, panel, edge, PANEL_DEPTH);
    if let Some(preview) = list.ra2hd_preview {
        push_rim(out, rim, preview.outset(edge), edge, ON_PANEL_DEPTH);
    }
    if let Some((button, gold)) = art.ra2hd_tab {
        for (id, rect) in &list.ra2hd_tabs {
            let shown = browser.side.tab() == *id;
            crate::render::shell_paint::push_entry(out, button, *rect, ON_PANEL_DEPTH);
            push_rim(
                out,
                if shown { gold } else { rim },
                *rect,
                edge,
                ON_PANEL_DEPTH,
            );
        }
    }
    true
}

/// The browser's labels: the heading, the tabs' side names, the selected
/// mission's name and briefing, and the difficulty's.
pub(super) fn labels<'a>(
    campaign: &CampaignShellState,
    strings: &'a Strings,
    list: &ListLayout,
    difficulty: [PaintLabel<'a>; 2],
) -> Vec<PaintLabel<'a>> {
    let label = |text: String, rect, align| PaintLabel {
        text: text.into(),
        rect,
        align,
        rgb: SHELL_TEXT_RGB_ENABLED,
        path_a_reveal: None,
    };
    let mut labels = vec![label(
        strings.text("GUI:SelectMission"),
        list.caption,
        ShellAlign::V_CENTER,
    )];
    if let Some(browser) = browser(campaign.menu()) {
        labels.extend(list.ra2hd_tabs.iter().filter_map(|(id, rect)| {
            let side = browser.sides.iter().find(|side| side.tab() == *id)?;
            let align = ShellAlign::H_CENTER | ShellAlign::V_CENTER | ShellAlign::SINGLE_LINE;
            Some(label(strings.text(side.key()), *rect, align))
        }));
    }
    if let Some(row) = selected(campaign) {
        labels.extend(
            list.ra2hd_title
                .map(|rect| label(strings.text(&row.name_key()), rect, ShellAlign::SINGLE_LINE)),
        );
        labels.extend(list.summary.map(|rect| {
            let text = briefing_text(&strings.text(&row.briefing_key()));
            label(text, rect, ShellAlign::NONE)
        }));
    }
    labels.extend(difficulty);
    labels
}

/// Read the selected mission's picture into the page's `art`, before the
/// art is lent to the frame.
pub(super) fn prepare_preview(
    renderer: &RendererState,
    campaign: Option<&CampaignShellState>,
    art: Option<&mut CampaignShellArt>,
) {
    let Some(art) = art else {
        return;
    };
    let name = campaign
        .filter(|campaign| browser(campaign.menu()).is_some())
        .and_then(selected)
        .map(MissionRow::preview_name);
    MissionPreview::prepare(
        &mut art.ra2hd_preview,
        &renderer.gpu,
        &renderer.batch_renderer,
        name,
    );
}

/// The selected mission's picture in its window.
pub(super) fn preview<'a>(
    art: &'a CampaignShellArt,
    layout: &CampaignLayout,
    menu: &CampaignMenu,
) -> Option<TexturedDraw<'a>> {
    let texture = art.ra2hd_preview.as_ref()?.texture()?;
    let window = layout.list(menu.list()?).ra2hd_preview?;
    Some(TexturedDraw {
        texture,
        instances: vec![MissionPreview::quad(window, ON_PANEL_DEPTH)],
    })
}
