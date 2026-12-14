//! RA2 HD fork, phase 4 (topic 42): a movie's cues in the language in use.
//!
//! When the mod has subtitle files for the language in use
//! ([`crate::i18n::movie_subtitle_files`]), they alone answer a movie's
//! cues, whatever the install's own subtitle files hold: a movie they leave
//! out has none. Without them the game's files answer as before.

use crate::app::movie_subtitles::{Subtitle, movie_subtitles};

/// `Some` when the mod answers `movie`'s cues for the language in use
/// (`Some(None)`: the movie has none in it); `None` leaves them to the game.
pub fn cues(movie: &str) -> Option<Option<Vec<Subtitle>>> {
    let files = crate::i18n::movie_subtitle_files();
    if files.is_empty() {
        return None;
    }
    let cues = cues_in(&files, movie);
    if let Some(cues) = &cues {
        log::info!(
            "movie {movie}: {} subtitle cues in the language in use, first {:?}",
            cues.len(),
            cues.iter().find_map(|cue| cue.text.as_deref())
        );
    }
    Some(cues)
}

fn cues_in(files: &[std::sync::Arc<[u8]>], movie: &str) -> Option<Vec<Subtitle>> {
    files.iter().find_map(|file| movie_subtitles(file, movie))
}

#[cfg(all(test, tests_app_leaf))]
mod ra2hd_movie_subtitles_tests {
    use super::*;
    use std::sync::Arc;

    fn file(text: &str) -> Arc<[u8]> {
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        bytes.into()
    }

    #[test]
    fn the_first_file_with_the_movie_answers() {
        let ra2 = file("BeginMovie A01_F00E\r\n<Time=00:00:01:00, Text=\"Ra2\">\r\nEndMovie\r\n");
        let yr = file(
            "BeginMovie A01_F00E\r\n<Time=00:00:01:00, Text=\"Yr\">\r\nEndMovie\r\nBeginMovie X\r\n<Time=00:00:01:00, Text=\"Only yr\">\r\nEndMovie\r\n",
        );
        let text = |movie| {
            cues_in(&[ra2.clone(), yr.clone()], movie)
                .and_then(|cues| cues[0].text.clone())
        };
        assert_eq!(text("a01_f00e").as_deref(), Some("Ra2"));
        assert_eq!(text("X").as_deref(), Some("Only yr"));
        assert_eq!(text("NONE"), None);
    }
}
