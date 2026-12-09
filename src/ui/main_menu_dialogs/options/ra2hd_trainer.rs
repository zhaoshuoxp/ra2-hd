//! RA2 HD fork: the offline trainer's Options page values (topic 29).
//!
//! The page holds the master switch (a box, [`super::LauncherCheckboxId::Ra2hdTrainer`])
//! and the four amounts the bar's buttons use, each a list of the Electron
//! trainer's steps within its limits. `[VERA]` keeps them as numbers
//! (`RA2HDTrainer=`, `RA2HDTrainerAddCredits=`, `RA2HDTrainerCredits=`,
//! `RA2HDTrainerFastUnits=`, `RA2HDTrainerDamage=`); a number off the steps
//! reads as the nearest step.

use crate::i18n::tr_fill;

/// One of the page's amount lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrainerAmount {
    /// What Add Credits adds.
    AddCredits,
    /// What Set Credits sets and Keep Minimum keeps.
    Credits,
    /// The longest a unit takes with Fast Units, in seconds.
    FastUnits,
    /// The damage multiplier of Damage Boost.
    Damage,
}

pub(crate) const AMOUNTS: [TrainerAmount; 4] = [
    TrainerAmount::AddCredits,
    TrainerAmount::Credits,
    TrainerAmount::FastUnits,
    TrainerAmount::Damage,
];

const ADD_CREDITS: [i32; 6] = [1_000, 5_000, 10_000, 50_000, 100_000, 1_000_000];
const CREDITS: [i32; 6] = [10_000, 50_000, 100_000, 500_000, 1_000_000, 10_000_000];
const FAST_UNITS: [i32; 8] = [1, 2, 3, 5, 10, 30, 60, 120];
const DAMAGE: [i32; 5] = [2, 3, 5, 10, 100];

impl TrainerAmount {
    /// The list's steps.
    pub(crate) const fn steps(self) -> &'static [i32] {
        match self {
            Self::AddCredits => &ADD_CREDITS,
            Self::Credits => &CREDITS,
            Self::FastUnits => &FAST_UNITS,
            Self::Damage => &DAMAGE,
        }
    }

    pub(crate) const fn default_value(self) -> i32 {
        match self {
            Self::AddCredits => 10_000,
            Self::Credits => 100_000,
            Self::FastUnits => 3,
            Self::Damage => 5,
        }
    }

    /// Its `[VERA]` key.
    pub(crate) const fn ini_key(self) -> &'static str {
        match self {
            Self::AddCredits => "RA2HDTrainerAddCredits",
            Self::Credits => "RA2HDTrainerCredits",
            Self::FastUnits => "RA2HDTrainerFastUnits",
            Self::Damage => "RA2HDTrainerDamage",
        }
    }

    /// The step nearest `value`.
    pub(crate) fn snap(self, value: i32) -> i32 {
        self.steps()
            .iter()
            .copied()
            .min_by_key(|step| (i64::from(*step) - i64::from(value)).abs())
            .unwrap_or(self.default_value())
    }

    /// How a step reads in the list.
    pub(crate) fn label(self, value: i32) -> String {
        match self {
            Self::AddCredits | Self::Credits => {
                tr_fill("VERA:RA2HDTrainerCreditsValue", &[("amount", &value)])
            }
            Self::FastUnits => tr_fill("VERA:RA2HDTrainerSecondsValue", &[("count", &value)]),
            Self::Damage => tr_fill("VERA:RA2HDTrainerTimesValue", &[("count", &value)]),
        }
    }

    /// The list's caption and status help.
    pub(crate) const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::AddCredits => (
                "VERA:RA2HDTrainerAddCreditsAmount",
                "VERA:RA2HDTrainerAddCreditsAmountHelp",
            ),
            Self::Credits => (
                "VERA:RA2HDTrainerCreditsAmount",
                "VERA:RA2HDTrainerCreditsAmountHelp",
            ),
            Self::FastUnits => (
                "VERA:RA2HDTrainerFastUnitsAmount",
                "VERA:RA2HDTrainerFastUnitsAmountHelp",
            ),
            Self::Damage => (
                "VERA:RA2HDTrainerDamageAmount",
                "VERA:RA2HDTrainerDamageAmountHelp",
            ),
        }
    }
}

/// The amounts the bar's buttons use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TrainerOptions {
    values: [i32; 4],
}

impl Default for TrainerOptions {
    fn default() -> Self {
        Self {
            values: AMOUNTS.map(TrainerAmount::default_value),
        }
    }
}

impl TrainerOptions {
    pub(crate) fn get(&self, amount: TrainerAmount) -> i32 {
        self.values[amount as usize]
    }

    pub(crate) fn set(&mut self, amount: TrainerAmount, value: i32) {
        self.values[amount as usize] = amount.snap(value);
    }
}

#[cfg(all(test, tests_ui))]
mod tests {
    use super::*;

    #[test]
    fn values_snap_to_the_electron_steps() {
        let mut options = TrainerOptions::default();
        options.set(TrainerAmount::AddCredits, 7_000);
        assert_eq!(options.get(TrainerAmount::AddCredits), 5_000);
        options.set(TrainerAmount::Credits, i32::MAX);
        assert_eq!(options.get(TrainerAmount::Credits), 10_000_000);
        options.set(TrainerAmount::FastUnits, 0);
        assert_eq!(options.get(TrainerAmount::FastUnits), 1);
        for amount in AMOUNTS {
            assert!(amount.steps().contains(&amount.default_value()));
        }
    }
}
