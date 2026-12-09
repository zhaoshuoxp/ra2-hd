//! RA2 HD fork: the offline trainer's functions, their groups on the command
//! bar, their labels and icons, and their keyboard commands (topic 29).
//!
//! The list is the union of the RA2 HD Electron trainer and VERA's debug
//! trainer (`sim::cheats`); where both had a function, the one entry runs on
//! VERA's code. The keyboard page lists every function in its own category,
//! and the first ten take the Electron trainer's Ctrl+Shift+1..0 defaults.

use super::catalog::CommandMetadata;
use super::{CTRL_BIT, HotkeyCommand, SHIFT_BIT};

/// One trainer function: a bar button and a keyboard command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum TrainerItem {
    AddCredits,
    SetCredits,
    KeepMinimum,
    FullPower,
    HealSelected,
    HealAll,
    Protect,
    Unprotect,
    ClearProtection,
    Invincible,
    DamageBoost,
    VeteranAll,
    Capture,
    InstantBuild,
    FastUnits,
    AllTech,
    TechBoost,
    BuildAnywhere,
    Reveal,
    SuperweaponsReady,
    FastRecharge,
    Win,
    Reset,
}

/// Every function, in keyboard-page order.
pub(crate) const ITEMS: [TrainerItem; 23] = {
    use TrainerItem::*;
    [
        AddCredits,
        FullPower,
        HealSelected,
        Protect,
        Capture,
        Reveal,
        InstantBuild,
        AllTech,
        BuildAnywhere,
        ClearProtection,
        SetCredits,
        KeepMinimum,
        HealAll,
        Unprotect,
        Invincible,
        DamageBoost,
        VeteranAll,
        FastUnits,
        TechBoost,
        SuperweaponsReady,
        FastRecharge,
        Win,
        Reset,
    ]
};

/// A page of the bar's trainer strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrainerGroup {
    Economy,
    Units,
    Build,
    Powers,
    Game,
}

pub(crate) const GROUPS: [TrainerGroup; 5] = [
    TrainerGroup::Economy,
    TrainerGroup::Units,
    TrainerGroup::Build,
    TrainerGroup::Powers,
    TrainerGroup::Game,
];

impl TrainerGroup {
    pub(crate) const fn items(self) -> &'static [TrainerItem] {
        use TrainerItem::*;
        match self {
            Self::Economy => &[AddCredits, SetCredits, KeepMinimum, FullPower],
            Self::Units => &[
                HealSelected,
                HealAll,
                Protect,
                Unprotect,
                ClearProtection,
                Invincible,
                DamageBoost,
                VeteranAll,
                Capture,
            ],
            Self::Build => &[InstantBuild, FastUnits, AllTech, TechBoost, BuildAnywhere],
            Self::Powers => &[Reveal, SuperweaponsReady, FastRecharge],
            Self::Game => &[Win, Reset],
        }
    }

    /// The group's tab icon (`hd_art/ui/trainer/<side>/<name>.png`).
    pub(crate) const fn icon(self) -> &'static str {
        match self {
            Self::Economy => "group_economy",
            Self::Units => "group_units",
            Self::Build => "group_build",
            Self::Powers => "group_powers",
            Self::Game => "group_game",
        }
    }

    pub(crate) const fn label_key(self) -> &'static str {
        match self {
            Self::Economy => "VERA:RA2HDTrainerGroupEconomy",
            Self::Units => "VERA:RA2HDTrainerGroupUnits",
            Self::Build => "VERA:RA2HDTrainerGroupBuild",
            Self::Powers => "VERA:RA2HDTrainerGroupPowers",
            Self::Game => "VERA:RA2HDTrainerGroupGame",
        }
    }
}

impl TrainerItem {
    /// Whether the function is a switch that stays on: its button shows it.
    pub(crate) const fn is_toggle(self) -> bool {
        use TrainerItem::*;
        matches!(
            self,
            KeepMinimum
                | FullPower
                | Invincible
                | DamageBoost
                | Capture
                | InstantBuild
                | FastUnits
                | AllTech
                | TechBoost
                | BuildAnywhere
                | FastRecharge
        )
    }

    /// The button's icon (`hd_art/ui/trainer/<side>/<name>.png`).
    pub(crate) const fn icon(self) -> &'static str {
        use TrainerItem::*;
        match self {
            AddCredits => "add_credits",
            SetCredits => "set_credits",
            KeepMinimum => "keep_minimum",
            FullPower => "full_power",
            HealSelected => "heal_selected",
            HealAll => "heal_all",
            Protect => "protect",
            Unprotect => "unprotect",
            ClearProtection => "clear_protection",
            Invincible => "invincible",
            DamageBoost => "damage_boost",
            VeteranAll => "veteran_all",
            Capture => "capture",
            InstantBuild => "instant_build",
            FastUnits => "fast_units",
            AllTech => "all_tech",
            TechBoost => "tech_boost",
            BuildAnywhere => "build_anywhere",
            Reveal => "reveal",
            SuperweaponsReady => "superweapons_ready",
            FastRecharge => "fast_recharge",
            Win => "win",
            Reset => "reset",
        }
    }

    /// Its name: the bar's tooltip and the keyboard page's command.
    pub(crate) const fn label_key(self) -> &'static str {
        METADATA[self as usize].name_key
    }
}

/// The keyboard command of each item, by `TrainerItem as usize`.
const METADATA: [CommandMetadata; 23] = {
    macro_rules! row {
        ($item:ident, $ini:literal) => {
            CommandMetadata {
                command: HotkeyCommand::Ra2hdTrainer(TrainerItem::$item),
                ini_name: concat!("RA2HDTrainer", $ini),
                name_key: concat!("VERA:RA2HDTrainer", $ini),
                category_key: CATEGORY_KEY,
                description_key: concat!("VERA:RA2HDTrainer", $ini, "Desc"),
                parameter: None,
            }
        };
    }
    [
        row!(AddCredits, "AddCredits"),
        row!(SetCredits, "SetCredits"),
        row!(KeepMinimum, "KeepMinimum"),
        row!(FullPower, "FullPower"),
        row!(HealSelected, "HealSelected"),
        row!(HealAll, "HealAll"),
        row!(Protect, "Protect"),
        row!(Unprotect, "Unprotect"),
        row!(ClearProtection, "ClearProtection"),
        row!(Invincible, "Invincible"),
        row!(DamageBoost, "DamageBoost"),
        row!(VeteranAll, "VeteranAll"),
        row!(Capture, "Capture"),
        row!(InstantBuild, "InstantBuild"),
        row!(FastUnits, "FastUnits"),
        row!(AllTech, "AllTech"),
        row!(TechBoost, "TechBoost"),
        row!(BuildAnywhere, "BuildAnywhere"),
        row!(Reveal, "Reveal"),
        row!(SuperweaponsReady, "SuperweaponsReady"),
        row!(FastRecharge, "FastRecharge"),
        row!(Win, "Win"),
        row!(Reset, "Reset"),
    ]
};

/// The keyboard page's trainer category.
pub(crate) const CATEGORY_KEY: &str = "VERA:RA2HDTrainerCategory";

/// The keyboard commands, in keyboard-page order.
pub(crate) fn commands() -> impl Iterator<Item = CommandMetadata> {
    ITEMS.into_iter().map(|item| METADATA[item as usize])
}

/// The Electron trainer's Ctrl+Shift+1..0 for the first ten functions.
pub(crate) fn default_keys() -> impl Iterator<Item = (HotkeyCommand, u16)> {
    const DIGITS: [u16; 10] = [0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x30];
    ITEMS.into_iter().zip(DIGITS).map(|(item, digit)| {
        (
            HotkeyCommand::Ra2hdTrainer(item),
            CTRL_BIT | SHIFT_BIT | digit,
        )
    })
}

#[cfg(all(test, tests_app_input_d_z))]
mod tests {
    use super::*;

    #[test]
    fn metadata_follows_item_order_and_groups_cover_every_item() {
        for (index, row) in METADATA.iter().enumerate() {
            assert_eq!(
                row.command,
                HotkeyCommand::Ra2hdTrainer(ITEMS_BY_DISCRIMINANT[index])
            );
        }
        let mut grouped: Vec<_> = GROUPS.iter().flat_map(|group| group.items()).collect();
        grouped.sort_by_key(|item| **item as usize);
        grouped.dedup();
        assert_eq!(grouped.len(), ITEMS.len());
    }

    const ITEMS_BY_DISCRIMINANT: [TrainerItem; 23] = {
        use TrainerItem::*;
        [
            AddCredits,
            SetCredits,
            KeepMinimum,
            FullPower,
            HealSelected,
            HealAll,
            Protect,
            Unprotect,
            ClearProtection,
            Invincible,
            DamageBoost,
            VeteranAll,
            Capture,
            InstantBuild,
            FastUnits,
            AllTech,
            TechBoost,
            BuildAnywhere,
            Reveal,
            SuperweaponsReady,
            FastRecharge,
            Win,
            Reset,
        ]
    };
}
