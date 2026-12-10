//! RA2 HD fork, phase 4 (P1, tools/ra2hd/README.md topic 40): the CJK face of
//! HD text, the result banner and the cameo names.
//!
//! The owner's faces (2026-12-04, 2026-12-10): Hiragino Sans GB W6 where the
//! system has it (macOS; Apple's, read from the system and never bundled),
//! else Noto Sans CJK SC Medium, bundled (SIL Open Font License 1.1,
//! `fonts/OFL-CJK.txt`; the file is unmodified from
//! github.com/notofonts/noto-cjk, `fonts/ra2hd/README.md`). Upstream's bundled
//! Noto Sans CJK SC Regular draws a monoline weight fitted to GAME.FNT's
//! 1-pixel hanzi, too light for HD text at window pixels; Medium is the
//! weight the owner picked from a comparison at the game's sizes on Windows
//! (`phase4/work/p1-cjk-face-sheet.png` in the RA2HD workspace). The Simplified
//! Chinese file draws Traditional Chinese text too: its `locl` forms follow
//! the text's locale.
//!
//! Presentation only: nothing here reaches the simulation, a save or the
//! network.

use std::borrow::Cow;

/// Hiragino Sans GB in macOS's own fonts.
pub(crate) const HIRAGINO_SANS_GB: &str = "/System/Library/Fonts/Hiragino Sans GB.ttc";

/// Test switch (RA2 HD fork, phase 4): set, the system's Hiragino is skipped
/// and the bundled face draws, as on Windows, so a Mac can check it.
const BUNDLED_ONLY: &str = "VERA20K_RA2HD_BUNDLED_CJK";

/// Native pixels to move the face's hanzi down from the shared baseline
/// (`fonts::BundledFont::baseline_shift`). GAME.FNT's hanzi centre 4.5 px
/// above its baseline; Hiragino's ideographs span -0.12..0.88 em, at 15 px
/// centred 5.7 px up. Noto Sans CJK SC Medium's ink over the game's
/// strings centres within 0.002 em of Hiragino W6's, so it takes the same.
pub(crate) const BASELINE_SHIFT: f32 = 1.2;

/// The bundled face's bytes; `None` in a browser build or the Android
/// map-picture helper, which bundle no CJK face of ours.
pub(crate) fn bundled() -> Option<&'static [u8]> {
    #[cfg(not(any(
        all(feature = "wasm", target_arch = "wasm32", target_os = "unknown"),
        all(target_os = "android", not(feature = "ui-fonts"))
    )))]
    {
        static DATA: &[u8] = include_bytes!("fonts/ra2hd/NotoSansCJKsc-Medium.otf");
        Some(DATA)
    }
    #[cfg(any(
        all(feature = "wasm", target_arch = "wasm32", target_os = "unknown"),
        all(target_os = "android", not(feature = "ui-fonts"))
    ))]
    None
}

/// Whether the bundled face is asked for in place of the system's.
fn bundled_only() -> bool {
    std::env::var_os(BUNDLED_ONLY).is_some_and(|value| !value.is_empty() && value != "0")
}

/// The system's Hiragino Sans GB collection; `None` where there is none or
/// the test switch skips it.
pub(crate) fn system() -> Option<Vec<u8>> {
    if bundled_only() {
        return None;
    }
    std::fs::read(HIRAGINO_SANS_GB).ok()
}

/// The CJK face's bytes: the system's Hiragino, else the bundled face.
pub(crate) fn face() -> Option<Cow<'static, [u8]>> {
    system()
        .map(Cow::Owned)
        .or_else(|| bundled().map(Cow::Borrowed))
}

/// The face to letter with in `data`: in a collection (Hiragino), the W6
/// face, the system's hidden interface faces (names starting with a dot)
/// left out; else the file's one face.
pub(crate) fn face_index(data: &[u8]) -> Option<usize> {
    let count = swash::FontDataRef::new(data).map_or(0, |fonts| fonts.len());
    let name = |index: usize| {
        swash::FontRef::from_index(data, index)
            .and_then(|font| {
                font.localized_strings()
                    .find(|s| s.id() == swash::StringId::Full)
                    .map(|s| s.to_string())
            })
            .unwrap_or_default()
    };
    let visible = (0..count).filter(|&index| !name(index).starts_with('.'));
    visible
        .clone()
        .find(|&index| name(index).contains("W6"))
        .or_else(|| visible.clone().next())
}

#[cfg(test)]
mod ra2hd_cjk_face_tests {
    use super::*;

    #[test]
    fn the_bundled_face_is_noto_sans_cjk_sc_medium() {
        let data = bundled().expect("a native build bundles the CJK face");
        let font = swash::FontRef::from_index(data, 0).expect("the bundled face parses");
        let full = font
            .localized_strings()
            .find(|s| s.id() == swash::StringId::Full)
            .map(|s| s.to_string());
        assert_eq!(full.as_deref(), Some("Noto Sans CJK SC Medium"));
        assert_eq!(font.attributes().weight().0, 500);
        assert_eq!(face_index(data), Some(0));
        // Simplified and Traditional Chinese, as the game's strings use them.
        for c in "任务完成任務完成游戏结束遊戲結束".chars() {
            assert_ne!(font.charmap().map(c), 0, "{c} has a glyph");
        }
    }

    #[test]
    fn hiragino_letters_in_w6_where_the_system_has_it() {
        let Ok(data) = std::fs::read(HIRAGINO_SANS_GB) else {
            return;
        };
        let index = face_index(&data).expect("a visible face");
        let font = swash::FontRef::from_index(&data, index).unwrap();
        let full = font
            .localized_strings()
            .find(|s| s.id() == swash::StringId::Full)
            .map(|s| s.to_string())
            .unwrap_or_default();
        assert!(full.contains("W6"), "{full}");
    }
}
