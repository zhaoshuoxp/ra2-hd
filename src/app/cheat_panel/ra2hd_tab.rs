//! RA2 HD fork: the Cheat Panel's RA2 HD tab (tools/ra2hd/README.md, topic
//! 29): the trainer's functions VERA's own tabs lack. A button hands its
//! function to the trainer (`input::ra2hd_trainer`), as the command bar's
//! button does.

use super::PanelRect;
use crate::app::input::hotkeys::ra2hd_trainer::TrainerItem;
use crate::i18n::{tr, tr_fill};
use crate::ui::main_menu_dialogs::options::ra2hd_trainer::TrainerAmount;

/// The tab's buttons, row by row.
pub const ITEMS: [TrainerItem; 8] = [
    TrainerItem::HealSelected,
    TrainerItem::Capture,
    TrainerItem::Protect,
    TrainerItem::Unprotect,
    TrainerItem::ClearProtection,
    TrainerItem::FastUnits,
    TrainerItem::Win,
    TrainerItem::Reset,
];

/// What the tab shows of the trainer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Facts {
    /// The seconds Fast Units holds a unit to; 0 is off.
    pub fast_units_seconds: u8,
    /// The seconds it takes when turned on.
    pub fast_units_amount: i32,
    pub capture: bool,
    /// How many objects are protected.
    pub protected: usize,
}

impl Facts {
    /// Whether `item` is a switch that is on.
    pub fn is_on(&self, item: TrainerItem) -> bool {
        match item {
            TrainerItem::Capture => self.capture,
            TrainerItem::FastUnits => self.fast_units_seconds != 0,
            _ => false,
        }
    }

    /// The button's text: the function's name, with its amount or count.
    pub fn label(&self, item: TrainerItem) -> String {
        let name = tr(item.label_key());
        match item {
            TrainerItem::FastUnits => {
                let seconds = match self.fast_units_seconds {
                    0 => self.fast_units_amount,
                    running => i32::from(running),
                };
                format!("{name}: {}", TrainerAmount::FastUnits.label(seconds))
            }
            TrainerItem::ClearProtection if self.protected != 0 => tr_fill(
                "VERA:RA2HDTrainerCount",
                &[("name", &name), ("count", &self.protected)],
            ),
            _ => name,
        }
    }
}

/// The tab's place in the panel's layout.
#[derive(Debug, Clone, Copy)]
pub struct TabLayout {
    pub group: PanelRect,
    pub header: PanelRect,
    pub buttons: [(TrainerItem, PanelRect); ITEMS.len()],
    pub hint: PanelRect,
}

/// Two columns of buttons in one group, with a line of help below them.
/// `s` is window pixels per logical panel pixel.
pub fn layout(inner_x: f32, body_y: f32, inner_w: f32, s: f32) -> TabLayout {
    let x = inner_x + 8.0 * s;
    let w = inner_w - 16.0 * s;
    let gap = 8.0 * s;
    let button_w = (w - gap) * 0.5;
    let button_h = 38.0 * s;
    let rows = ITEMS.len().div_ceil(2) as f32;
    let top = body_y + 27.0 * s;
    let buttons = std::array::from_fn(|i| {
        (
            ITEMS[i],
            PanelRect::new(
                x + (i % 2) as f32 * (button_w + gap),
                top + (i / 2) as f32 * (button_h + gap),
                button_w,
                button_h,
            ),
        )
    });
    let hint = PanelRect::new(x, top + rows * (button_h + gap), w, 18.0 * s);
    TabLayout {
        group: PanelRect::new(inner_x, body_y, inner_w, hint.bottom() + 5.0 * s - body_y),
        header: PanelRect::new(x, body_y + 5.0 * s, w, 16.0 * s),
        buttons,
        hint,
    }
}

/// How wide each tab is, in logical pixels, and the gap between two: six
/// fit the 420-pixel row that held five, each wide enough for its own label
/// ("Superweapons" and "Unit Spawner" are the long ones).
pub const TAB_WIDTHS: [f32; 6] = [60.0, 60.0, 93.0, 87.0, 50.0, 55.0];
pub const TAB_GAP: f32 = 3.0;

#[cfg(all(test, tests_app_leaf))]
mod tests {
    use super::*;

    #[test]
    fn switches_and_labels_follow_the_facts() {
        let mut facts = Facts {
            fast_units_amount: 5,
            ..Facts::default()
        };
        assert!(ITEMS.iter().all(|&item| !facts.is_on(item)));
        assert!(facts.label(TrainerItem::FastUnits).contains('5'));
        facts.fast_units_seconds = 12;
        facts.capture = true;
        facts.protected = 34;
        assert!(facts.is_on(TrainerItem::FastUnits) && facts.is_on(TrainerItem::Capture));
        assert!(facts.label(TrainerItem::FastUnits).contains("12"));
        assert!(facts.label(TrainerItem::ClearProtection).contains("34"));
    }

    #[test]
    fn the_tabs_fill_their_row() {
        assert_eq!(TAB_WIDTHS.iter().sum::<f32>() + 5.0 * TAB_GAP, 420.0);
    }

    #[test]
    fn buttons_stay_apart_and_inside_the_group() {
        let layout = layout(10.0, 20.0, 420.0, 1.0);
        for (index, (_, rect)) in layout.buttons.iter().enumerate() {
            assert!(rect.x >= layout.group.x && rect.right() <= layout.group.right());
            assert!(rect.y >= layout.header.bottom() && rect.bottom() <= layout.hint.y);
            for (_, other) in &layout.buttons[index + 1..] {
                assert!(
                    rect.right() <= other.x || rect.bottom() <= other.y || other.right() <= rect.x
                );
            }
        }
        // The logical body between the tabs and the footer is 320 high in
        // the shorter panel, the one without the RPC box.
        assert!(layout.group.h <= 290.0);
    }
}
