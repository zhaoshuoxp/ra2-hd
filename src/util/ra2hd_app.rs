//! RA2 HD fork, phase 2 (W5): the playable `RA2HD.app` for the owner's tests.
//!
//! `tools/ra2hd/build_app.sh` assembles `RA2HD.app` with the program named
//! [`PROGRAM`] and the HD mod in `Contents/Resources/Mods/RA2HD`. Started
//! from that bundle (upstream's app-bundle mode, `app::app_bundle`), the
//! program:
//!
//! - keeps its own data folder, `~/Library/Application Support/RA2HD`, so
//!   its config.toml, VERA.INI, saves and logs never mix with a VERA20K
//!   install's ([`data_folder`], hooked into `config::default_settings_dir`);
//! - on its first launch starts config.toml with the HD mod selected and
//!   the settings beside it, before upstream's game folder question fills in
//!   `ra2_dir` (that question edits an existing config.toml in place), and
//!   VERA.INI with HD art and the Widescreen Menus on and the original
//!   game's AI for computer players ([`FIRST_SETTINGS`]), which upstream
//!   keeps off;
//! - links the data folder's `Mods/RA2HD` to the bundle's copy of the mod on
//!   every launch, so a moved or rebuilt app is still found. A real folder
//!   there is the player's own and is left alone. The public edition's app
//!   carries no mod: the mod volumes, shared with Windows, unpack into
//!   [`BESIDE`] next to the app, which the link then names, and which gets
//!   Red Alert 2 Mode's name of its packed pictures ([`link_ra2_archive`];
//!   phase 4, topic 44).
//!
//! The app runs as one of two copies (owner, 2026-12-05). Opened by hand,
//! it is the edition picker: a window, never full screen, with the startup
//! edition page (`app::ra2hd_edition_page`) and nothing else. A pick saves
//! the edition, leaves a play marker ([`queue_play`]) and starts the app
//! again; that next copy claims the marker ([`plays`]) and is the game,
//! full screen as the settings say, with the EA logo and splash, and no
//! edition switch on the main menu. Leaving the game, any ordinary way,
//! starts the picker again (`entry::finish`); closing the picker quits.
//!
//! On Windows the playable build is a folder `phase2/bench/windows/playable.ps1`
//! assembles: the program named `RA2HD.exe` with config.toml, VERA.INI and
//! the mod link beside it. That program is the app too ([`running`]): its
//! data folder is the program's own folder, where the play marker goes, and
//! it runs as the same two copies. The first settings and the mod link are
//! the script's there ([`prepare_data_folder`] prepares the macOS bundle
//! only).
//!
//! Outside that bundle and that program (cargo runs, the bench, other
//! platforms) nothing here changes anything.

use std::path::{Path, PathBuf};

/// The program's file name inside the bundle; it is what marks the bundle.
pub const PROGRAM: &str = "RA2HD";
/// The mod folder's name, in the bundle and in the data folder's Mods.
pub const MOD: &str = "RA2HD";
/// RA2 HD fork, phase 4 (topic 44): the public edition's version (owner,
/// 2026-12-10), which the release files are named after
/// (`ra2hd/packaging/build_release.sh`).
pub const VERSION: &str = "1.0.0";
/// RA2 HD fork, phase 4 (topic 45): the version line of the main menu, the
/// edition page and the status screen, naming this release and the engine
/// it runs (owner, 2026-12-10). The literal is [`VERSION`]'s.
pub const BUILD_STAMP: &str = concat!("RA2 HD 1.0.0 (VERA20K ", env!("CARGO_PKG_VERSION"), ")");
/// RA2 HD fork, phase 4 (topic 44): the public edition's mod folder beside
/// the app, as the shared mod volumes unpack.
pub const BESIDE: &str = "RA2HD-Mod";

/// The bundle when this process is `<name>.app/Contents/MacOS/RA2HD`.
fn bundle() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    bundle_of(&std::env::current_exe().ok()?)
}

fn bundle_of(executable: &Path) -> Option<PathBuf> {
    if executable.file_name()? != PROGRAM {
        return None;
    }
    let macos = executable.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && app.extension()? == "app")
        .then(|| app.to_path_buf())
}

/// The Windows playable build's folder when this process is its
/// `RA2HD.exe` (module docs).
fn windows_program_folder() -> Option<PathBuf> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    windows_program_folder_of(&std::env::current_exe().ok()?)
}

fn windows_program_folder_of(executable: &Path) -> Option<PathBuf> {
    executable
        .file_stem()?
        .eq_ignore_ascii_case(PROGRAM)
        .then(|| executable.parent().map(Path::to_path_buf))
        .flatten()
}

/// Whether this process is the RA2HD app's program: the macOS bundle's, or
/// the Windows playable build's `RA2HD.exe`.
pub fn running() -> bool {
    bundle().is_some() || windows_program_folder().is_some()
}

/// The marker a pick leaves for the next copy, in the data folder.
const PLAY_NEXT: &str = "play-next";
/// The marker naming the game copy, by its process ID.
const PLAYING: &str = "playing";

/// The data folder; None outside the bundle and the Windows program.
fn data() -> Option<PathBuf> {
    if let Some(folder) = windows_program_folder() {
        return Some(folder);
    }
    bundle()
        .and_then(|_| crate::util::config::default_settings_dir().ok())
}

/// Whether this process is the RA2HD app's game copy: it claimed a pick's
/// play marker as it started.
pub fn plays() -> bool {
    data().is_some_and(|data| holds_play(&data, std::process::id()))
}

/// Whether this process is the RA2HD app's edition picker.
pub fn picks() -> bool {
    running() && !plays()
}

fn holds_play(data: &Path, pid: u32) -> bool {
    std::fs::read_to_string(data.join(PLAYING)).is_ok_and(|held| held.trim() == pid.to_string())
}

/// Leave the play marker for the copy the picker starts next.
pub fn queue_play() -> std::io::Result<()> {
    let Some(data) = data() else {
        return Ok(());
    };
    std::fs::write(data.join(PLAY_NEXT), b"")
}

/// At startup: claim a pick's marker as process `pid`, which makes this
/// copy the game. A copy started by hand finds none and is the picker; the
/// game copy that is gone may still be named, by a process ID no longer
/// running.
fn claim_play(data: &Path, pid: u32) -> std::io::Result<bool> {
    let next = data.join(PLAY_NEXT);
    if !next.exists() {
        return Ok(false);
    }
    std::fs::write(data.join(PLAYING), pid.to_string())?;
    std::fs::remove_file(next)?;
    Ok(true)
}

/// The RA2HD app's data folder below `home`; None outside the bundle.
pub fn data_folder(home: &Path) -> Option<PathBuf> {
    bundle().map(|_| data_folder_below(home))
}

fn data_folder_below(home: &Path) -> PathBuf {
    home.join("Library/Application Support").join(PROGRAM)
}

/// Prepare the data folder, the working directory once upstream's
/// `enter_data_folder` ran: the first config.toml and the mod link. Call it
/// after the logger exists and before anything loads the config.
pub fn prepare_data_folder() {
    if let Some(app) = bundle()
        && let Err(error) = prepare(&app, Path::new("."))
    {
        log::warn!("RA2HD app: could not prepare the data folder: {error:#}");
    }
    let Some(data) = data() else {
        return;
    };
    match claim_play(&data, std::process::id()) {
        Ok(true) => log::info!("RA2HD app: the game copy"),
        Ok(false) => log::info!("RA2HD app: the edition picker"),
        Err(error) => log::warn!("RA2HD app: could not read the play marker: {error}"),
    }
}

/// The VERA.INI a first launch starts from: HD art on at 2x, and VERA's
/// Widescreen Menus on, so the menus fill windows wider than 4:3 (owner
/// decision, phase 2). The Options zoom stays Auto, which with HD art frames
/// the match on RA2 HD's 900-pixel height (`app::display_scale`). Phase 2,
/// W1.4 item 4.4: the radar at the sidebar's whole multiple (RA2 HD's sharp
/// radar), presenting in step with the display, and a save every ten
/// minutes of play. Every other setting keeps its default.
const FIRST_SETTINGS: &str = "\
; RA2 HD fork: the RA2HD app's first settings (src/util/ra2hd_app.rs).
[VERA]
HdArt=yes
HdArtDensity=2
WideMainMenu=yes
HdRadar=yes
VSync=yes
AutosaveMinutes=10
OriginalAI=yes
";

/// The config.toml a first launch starts from: upstream's documented
/// template with the settings beside it and the HD mod selected.
fn first_config() -> String {
    use crate::util::config::set_paths_key;
    const TEMPLATE: &str = include_str!("../../config.toml.example");
    set_paths_key(&set_paths_key(TEMPLATE, "settings_dir", "."), "mod", MOD)
}

#[cfg(unix)]
fn prepare(app: &Path, data: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    let config = data.join("config.toml");
    if !config.exists() {
        std::fs::write(&config, first_config())
            .with_context(|| format!("writing {}", config.display()))?;
        log::info!("RA2HD app: first config.toml, mod {MOD}");
    }
    use_bundled_game(app, &config)?;
    let settings = data.join("VERA.INI");
    if !settings.exists() {
        std::fs::write(&settings, FIRST_SETTINGS)
            .with_context(|| format!("writing {}", settings.display()))?;
        log::info!("RA2HD app: first VERA.INI, HD art on");
    }
    let Some(source) = mod_source(app) else {
        log::warn!(
            "RA2HD app: no mod in {} or {}",
            app.join("Contents/Resources/Mods").join(MOD).display(),
            app.with_file_name(BESIDE).display()
        );
        return Ok(());
    };
    link_ra2_archive(&source);
    let mods = data.join("Mods");
    std::fs::create_dir_all(&mods)?;
    let link = mods.join(MOD);
    match std::fs::symlink_metadata(&link) {
        Ok(meta) if meta.file_type().is_symlink() => {
            if std::fs::read_link(&link)? != source {
                std::fs::remove_file(&link)?;
                std::os::unix::fs::symlink(&source, &link)?;
                log::info!("RA2HD app: mod link now {}", source.display());
            }
        }
        Ok(_) => log::info!("RA2HD app: {} is a folder; kept", link.display()),
        Err(_) => {
            std::os::unix::fs::symlink(&source, &link)?;
            log::info!("RA2HD app: mod linked to {}", source.display());
        }
    }
    Ok(())
}

/// RA2 HD fork, phase 4 (topic 46): the owner's full edition, never
/// published, carries the game folder inside the app, in
/// `Contents/Resources/Game`. When it holds the Yuri's Revenge archives,
/// config.toml's `ra2_dir` names it on every launch (a moved app too), so
/// upstream's game folder question never comes up.
#[cfg(unix)]
pub const GAME: &str = "Game";

#[cfg(unix)]
fn use_bundled_game(app: &Path, config: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    let game = app.join("Contents/Resources").join(GAME);
    if !game.join("ra2md.mix").is_file() {
        return Ok(());
    }
    let Some(game) = game.to_str() else {
        log::warn!("RA2HD app: the bundled game folder's path is not UTF-8");
        return Ok(());
    };
    let text = std::fs::read_to_string(config)
        .with_context(|| format!("reading {}", config.display()))?;
    let updated = crate::util::config::set_paths_key(&text, "ra2_dir", game);
    if updated != text {
        std::fs::write(config, updated)
            .with_context(|| format!("writing {}", config.display()))?;
        log::info!("RA2HD app: game folder {game} (bundled)");
    }
    Ok(())
}

/// The mod the app plays: the bundle's copy, else the public edition's
/// folder beside the app.
#[cfg(unix)]
fn mod_source(app: &Path) -> Option<PathBuf> {
    [
        app.join("Contents/Resources/Mods").join(MOD),
        app.with_file_name(BESIDE),
    ]
    .into_iter()
    .find(|folder| folder.is_dir())
}

/// Red Alert 2 Mode mounts a mod's numbered archives as `expandNN.mix`,
/// Yuri's Revenge as `expandmdNN.mix`: a packed mod's 2x pictures get the
/// Red Alert 2 name too, a hard link (as `windows\playable.ps1` makes).
#[cfg(unix)]
fn link_ra2_archive(source: &Path) {
    let (yr, ra2) = (source.join("expandmd90.mix"), source.join("expand90.mix"));
    if !yr.is_file() || ra2.exists() {
        return;
    }
    match std::fs::hard_link(&yr, &ra2) {
        Ok(()) => log::info!("RA2HD app: Red Alert 2 Mode archive {}", ra2.display()),
        Err(error) => log::warn!("RA2HD app: no {} ({error})", ra2.display()),
    }
}

#[cfg(not(unix))]
fn prepare(_app: &Path, _data: &Path) -> anyhow::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_windows_program_named_ra2hd_counts_whatever_its_case() {
        let folder = Path::new("D:/RA2HD-Phase2-Bench/RA2HD-Play");
        assert_eq!(
            windows_program_folder_of(&folder.join("RA2HD.exe")),
            Some(folder.to_path_buf())
        );
        assert_eq!(
            windows_program_folder_of(&folder.join("ra2hd.EXE")),
            Some(folder.to_path_buf())
        );
        assert_eq!(windows_program_folder_of(&folder.join("vera20k.exe")), None);
    }

    #[test]
    fn only_the_ra2hd_program_in_an_app_bundle_counts() {
        let app = Path::new("/Applications/RA2HD.app");
        assert_eq!(
            bundle_of(&app.join("Contents/MacOS/RA2HD")).as_deref(),
            Some(app)
        );
        assert!(bundle_of(&app.join("Contents/MacOS/VERA20K")).is_none());
        assert!(bundle_of(Path::new("/tmp/target/release/RA2HD")).is_none());
        assert!(bundle_of(Path::new("/tmp/RA2HD.app/MacOS/RA2HD")).is_none());
    }

    #[test]
    fn a_pick_marks_the_next_copy_only() {
        let data = std::env::temp_dir().join(format!("ra2hd_play_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        assert!(!claim_play(&data, 8).unwrap(), "no pick: the picker");
        assert!(!holds_play(&data, 8));
        queue_marker(&data);
        assert!(claim_play(&data, 9).unwrap(), "a pick: the game");
        assert!(holds_play(&data, 9) && !data.join(PLAY_NEXT).exists());
        assert!(
            !claim_play(&data, 10).unwrap(),
            "the next copy by hand picks"
        );
        assert!(!holds_play(&data, 10));
        std::fs::remove_dir_all(&data).unwrap();
    }

    fn queue_marker(data: &Path) {
        std::fs::write(data.join(PLAY_NEXT), b"").unwrap();
    }

    #[test]
    fn the_data_folder_is_apart_from_vera20k() {
        assert_eq!(
            data_folder_below(Path::new("/Users/x")),
            Path::new("/Users/x/Library/Application Support/RA2HD")
        );
    }

    #[test]
    fn the_build_stamp_names_this_release_and_the_engine() {
        assert_eq!(
            BUILD_STAMP,
            format!("RA2 HD {VERSION} (VERA20K {})", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn a_first_config_selects_the_mod_and_keeps_settings_beside_it() {
        let config = first_config();
        let paths: Vec<&str> = config
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with('#'))
            .collect();
        assert!(paths.contains(&r#"mod = "RA2HD""#), "{config}");
        assert!(paths.contains(&r#"settings_dir = ".""#), "{config}");
    }

    #[cfg(unix)]
    #[test]
    fn the_mod_link_follows_the_app_and_spares_a_real_folder() {
        let root = std::env::temp_dir().join(format!("ra2hd_app_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (one, two, data) = (
            root.join("one.app"),
            root.join("two.app"),
            root.join("data"),
        );
        for app in [&one, &two] {
            std::fs::create_dir_all(app.join("Contents/Resources/Mods").join(MOD)).unwrap();
        }
        std::fs::create_dir_all(&data).unwrap();
        prepare(&one, &data).unwrap();
        let link = data.join("Mods").join(MOD);
        assert_eq!(
            std::fs::read_link(&link).unwrap(),
            one.join("Contents/Resources/Mods").join(MOD)
        );
        assert!(data.join("config.toml").is_file());
        let settings = std::fs::read_to_string(data.join("VERA.INI")).unwrap();
        assert!(settings.contains("HdArt=yes") && !settings.contains("Zoom="));
        assert!(settings.contains("WideMainMenu=yes"));
        prepare(&two, &data).unwrap();
        assert_eq!(
            std::fs::read_link(&link).unwrap(),
            two.join("Contents/Resources/Mods").join(MOD)
        );
        std::fs::remove_file(&link).unwrap();
        std::fs::create_dir(&link).unwrap();
        prepare(&one, &data).unwrap();
        assert!(
            !std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_public_app_plays_the_mod_beside_it() {
        let root = std::env::temp_dir().join(format!("ra2hd_app_beside_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (app, beside, data) = (
            root.join("RA2HD.app"),
            root.join(BESIDE),
            root.join("data"),
        );
        std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        std::fs::create_dir_all(&beside).unwrap();
        std::fs::write(beside.join("expandmd90.mix"), b"pictures").unwrap();
        std::fs::create_dir_all(&data).unwrap();
        prepare(&app, &data).unwrap();
        assert_eq!(std::fs::read_link(data.join("Mods").join(MOD)).unwrap(), beside);
        assert_eq!(std::fs::read(beside.join("expand90.mix")).unwrap(), b"pictures");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_full_edition_plays_the_game_inside_it_wherever_it_moves() {
        let root = std::env::temp_dir().join(format!("ra2hd_app_full_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (one, two, data) = (
            root.join("one/RA2HD.app"),
            root.join("two/RA2HD.app"),
            root.join("data"),
        );
        for app in [&one, &two] {
            let game = app.join("Contents/Resources").join(GAME);
            std::fs::create_dir_all(&game).unwrap();
            std::fs::write(game.join("ra2md.mix"), b"archive").unwrap();
            std::fs::create_dir_all(app.join("Contents/Resources/Mods").join(MOD)).unwrap();
        }
        std::fs::create_dir_all(&data).unwrap();
        let ra2_dir = |data: &Path| {
            crate::util::config::GameConfig::load_from(data, &data.join("program"))
                .unwrap()
                .paths
                .ra2_dir
        };
        prepare(&one, &data).unwrap();
        assert_eq!(ra2_dir(&data), one.join("Contents/Resources").join(GAME));
        prepare(&two, &data).unwrap();
        assert_eq!(ra2_dir(&data), two.join("Contents/Resources").join(GAME));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
