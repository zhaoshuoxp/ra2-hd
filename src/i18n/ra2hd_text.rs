//! RA2 HD fork, phase 2 (W1.5): the game's own text in the language in use.
//!
//! Upstream's language files carry VERA's own text, and the game's text
//! (unit names, menus, briefings) comes from the player's string table, in
//! whatever language their game files are: a Chinese install shows Chinese
//! unit names even with English chosen. RA2 HD ships the original string
//! tables in English, Simplified and Traditional Chinese for both editions;
//! `phase2/tools/convert_text.py` writes them into the mod as
//! `languages/ra2hd.<tag>.<edition>.ini` (`[Strings]` of the game's labels).
//!
//! Whenever the language is put over the loaded table ([`super::apply`]),
//! the mod's file for the language in use and the running edition (`ra2`
//! with RA2 Mode, else `yr`) answers the game's labels, ahead of the table
//! and behind the language file's own overrides of game labels. VERA's own
//! labels (`VERA:`) stay the language file's. Without a mod, or a file for
//! the language, nothing changes. Presentation only: the labels are text,
//! never rules.
//!
//! Since v0.5.0 upstream's Simplified Chinese file also translates the
//! game's own text (PR #5775, machine-translated). That is not an override
//! VERA makes of a game label, so the mod's retail text answers ahead of
//! it: [`apply`] runs after the language file and leaves alone only the
//! labels its caller names (those the English file words too).

use crate::assets::csf_file::CsfFile;

/// The mod's game text for `tag`, put over `csf`, but for the labels
/// `kept` names: the language file's own overrides, already in `csf`.
pub(super) fn apply(tag: &str, csf: &mut CsfFile, kept: impl Fn(&str) -> bool) {
    let Some(dir) = crate::map::source::mod_dir() else {
        return;
    };
    let edition = if crate::util::ra2_launch::enabled() {
        "ra2"
    } else {
        "yr"
    };
    let path = dir
        .join("languages")
        .join(format!("ra2hd.{tag}.{edition}.ini"));
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let mut strings = game_labels(&text);
    strings.retain(|(key, _)| !kept(key.as_str()));
    for (key, text) in &strings {
        csf.set_override(key, text);
    }
    log::info!("{} game labels from {}", strings.len(), path.display());
}

/// The game's labels in a language file's text: its `[Strings]` entries but
/// VERA's own and plural forms.
fn game_labels(text: &str) -> Vec<(String, String)> {
    super::parse(text)
        .entries
        .into_iter()
        .map(|entry| (entry.key(), entry.text))
        .filter(|(key, _)| !key.starts_with("VERA:") && !key.ends_with(']'))
        .collect()
}

#[cfg(all(test, tests_i18n))]
mod ra2hd_text_tests {
    use super::*;

    #[test]
    fn only_the_games_labels_are_taken_with_their_line_breaks() {
        let labels = game_labels(
            "; note\n[Strings]\nname:mtnk=灰熊坦克\nBRIEF:X=One\\nTwo\nVERA:ChooseMap=x\n",
        );
        assert_eq!(
            labels,
            vec![
                ("NAME:MTNK".to_owned(), "灰熊坦克".to_owned()),
                ("BRIEF:X".to_owned(), "One\nTwo".to_owned()),
            ]
        );
    }
}
