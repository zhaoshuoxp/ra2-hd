//! RA2 HD fork, phase 4 (topic 42): movie subtitles in the language in use.
//!
//! A movie's cues (full-screen movies and the radar transmissions the game
//! posts as messages) come from the game's `subtitle.txt` /
//! `subtitlemd.txt`, in the language of the player's release: a Chinese
//! install showed Chinese subtitles with English chosen, and an English one
//! shows none. The install only proves the player owns the game (owner,
//! 2026-12-10): the HD mod carries the subtitle files of each language and
//! edition, `languages/ra2hd.<tag>.<edition>.subtitle.txt` in the game's
//! format (written by `ra2hd/tools/phase4/convert_movie_text.py`), and
//! [`movie_subtitle_files`] hands them out for the language in use. Without
//! a mod, or files for the language, nothing changes. Presentation only.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// The files last read, by path; `None` where a path has no file.
type Files = Vec<(PathBuf, Option<Arc<[u8]>>)>;

static FILES: Mutex<Files> = Mutex::new(Vec::new());

/// The mod's subtitle files for the language in use, in the order the
/// running edition reads them: with RA2 Mode Red Alert 2's, then Yuri's
/// Revenge's (as the game falls back from `subtitle.txt` to
/// `subtitlemd.txt`); else Yuri's Revenge's. Empty when the mod has none
/// for the language.
pub fn movie_subtitle_files() -> Vec<Arc<[u8]>> {
    let Some(dir) = crate::map::source::mod_dir() else {
        return Vec::new();
    };
    let tag = super::selected_language();
    let editions: &[&str] = if crate::util::ra2_launch::enabled() {
        &["ra2", "yr"]
    } else {
        &["yr"]
    };
    let mut files = FILES.lock().unwrap_or_else(PoisonError::into_inner);
    editions
        .iter()
        .filter_map(|edition| {
            let path = dir
                .join("languages")
                .join(format!("ra2hd.{tag}.{edition}.subtitle.txt"));
            if let Some((_, file)) = files.iter().find(|(read, _)| *read == path) {
                return file.clone();
            }
            let file: Option<Arc<[u8]>> = std::fs::read(&path).ok().map(Into::into);
            if file.is_some() {
                log::info!("movie subtitles from {}", path.display());
            }
            files.push((path, file.clone()));
            file
        })
        .collect()
}
