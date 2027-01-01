//! RA2 HD fork, phase 2 (W5): the playable `RA2HD.app` for the owner's tests.
//!
//! `tools/ra2hd/build_app.sh` assembles `RA2HD.app` with the program named
//! [`PROGRAM`] and the HD mod in `Contents/Resources/Mods/RA2HD`. Started
//! from that bundle (upstream's app-bundle mode, `app::app_bundle`), the
//! program:
//!
//! - keeps its own data folder, `~/Library/Application Support/RA2HD`, so
//!   its VERA.INI, saves and logs never mix with a VERA20K install's
//!   ([`data_folder`], hooked into `config::default_settings_dir`);
//! - on its first launch starts VERA.INI with the HD mod selected
//!   (`[Paths] Mod`), before upstream's game folder question fills in
//!   `[Paths] GameDir` (that question edits an existing VERA.INI in place),
//!   and with HD art and the Widescreen Menus on and the original game's AI
//!   for computer players ([`FIRST_SETTINGS`]), which upstream keeps off.
//!   Since upstream v0.5.0 VERA.INI holds the startup paths too; a data
//!   folder from before it still has its config.toml, which upstream's
//!   one-time import reads into VERA.INI;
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
//! assembles: the program named `RA2HD.exe` with VERA.INI and the mod link
//! beside it. That program is the app too ([`running`]): its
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
pub const VERSION: &str = "1.2.1";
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

/// Whether this process is the edition picker: 0 until it is known (before
/// [`prepare_data_folder`]), 1 the picker, 2 not. The event loop asks on
/// every pass, so the markers are read once.
static PICKER: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn settle(picker: bool) {
    PICKER.store(if picker { 1 } else { 2 }, std::sync::atomic::Ordering::Relaxed);
}

/// Whether this process is the RA2HD app's edition picker.
pub fn picks() -> bool {
    match PICKER.load(std::sync::atomic::Ordering::Relaxed) {
        0 => running() && !plays(),
        settled => settled == 1,
    }
}

/// A launch that goes straight to a match or a replay (`-SPAWN`, a replay on
/// the command line) picks no edition.
pub fn starts_playing() {
    settle(false);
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
/// `enter_data_folder` ran: the first VERA.INI and the mod link. Call it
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
    let claimed = claim_play(&data, std::process::id());
    settle(!matches!(claimed, Ok(true)));
    match claimed {
        Ok(true) => log::info!("RA2HD app: the game copy"),
        Ok(false) => log::info!("RA2HD app: the edition picker"),
        Err(error) => log::warn!("RA2HD app: could not read the play marker: {error}"),
    }
}

/// The VERA.INI a first launch starts from: the HD mod selected, HD art on at 2x, and VERA's
/// Widescreen Menus on, so the menus fill windows wider than 4:3 (owner
/// decision, phase 2). The Options zoom stays Auto, which with HD art frames
/// the match on RA2 HD's 900-pixel height (`app::display_scale`). Phase 2,
/// W1.4 item 4.4: the radar at the sidebar's whole multiple (RA2 HD's sharp
/// radar), presenting in step with the display, and a save every ten
/// minutes of play. Ares stays off, as the Windows package sets it: with a
/// mod selected, upstream's `Auto` turns it on for a game folder that holds
/// ares.mix, and the two systems would then play by different rules (owner
/// decision, 1.2.1). Every other setting keeps its default.
const FIRST_SETTINGS: &str = "\
; RA2 HD fork: the RA2HD app's first settings (src/util/ra2hd_app.rs).
[Paths]
Mod=RA2HD

[VERA]
HdArt=yes
HdArtDensity=2
WideMainMenu=yes
HdRadar=yes
VSync=yes
AutosaveMinutes=10
Ares=Off
";

#[cfg(unix)]
fn prepare(app: &Path, data: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    // Upstream v0.5.0 keeps the startup paths in VERA.INI. A data folder
    // from before it has config.toml and VERA.INI: both are left as they
    // are, and upstream's one-time import reads the mod and the game folder
    // out of config.toml.
    let settings = data.join(crate::util::config::FILENAME);
    if !settings.exists() && !data.join("config.toml").exists() {
        std::fs::write(&settings, FIRST_SETTINGS)
            .with_context(|| format!("writing {}", settings.display()))?;
        log::info!("RA2HD app: first VERA.INI, mod {MOD}, HD art on");
    }
    use_bundled_game(app, data)?;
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
/// VERA.INI's `[Paths] GameDir` names it on every launch (a moved app too),
/// so upstream's game folder question never comes up.
#[cfg(unix)]
pub const GAME: &str = "Game";

#[cfg(unix)]
fn use_bundled_game(app: &Path, data: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    let game = app.join("Contents/Resources").join(GAME);
    if !game.join("ra2md.mix").is_file() {
        return Ok(());
    }
    let settings = data.join(crate::util::config::FILENAME);
    let before = std::fs::read(&settings).unwrap_or_default();
    // A data folder from before upstream v0.5.0 keeps the mod and the game
    // folder in config.toml, which upstream imports once, and only into a
    // VERA.INI that names no game folder yet. Naming one here first would
    // lose the import, and the HD mod with it: upstream's own folder choice
    // commits the import and then names the folder.
    if data.join("config.toml").is_file() && !names_game_folder(&before) {
        crate::util::config::select_game_folder(data, &game)?;
        log::info!(
            "RA2HD app: game folder {} (bundled), config.toml imported",
            game.display()
        );
        return Ok(());
    }
    // Upstream's own edit of the profile's game folder: it keeps every other
    // section as written and leaves a profile that names this folder alone.
    let updated = crate::util::config::profile_for_game(data, &game)?;
    if updated != before {
        std::fs::write(&settings, updated)
            .with_context(|| format!("writing {}", settings.display()))?;
        log::info!("RA2HD app: game folder {} (bundled)", game.display());
    }
    Ok(())
}

/// Whether a VERA.INI's `[Paths]` already names a game folder.
#[cfg(unix)]
fn names_game_folder(settings: &[u8]) -> bool {
    let text = String::from_utf8_lossy(settings);
    let mut paths = false;
    text.lines().map(str::trim).any(|line| {
        if line.starts_with('[') {
            paths = line.eq_ignore_ascii_case("[Paths]");
            return false;
        }
        paths
            && line.split_once('=').is_some_and(|(key, value)| {
                key.trim().eq_ignore_ascii_case("GameDir") && !value.trim().is_empty()
            })
    })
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
/// Red Alert 2 name too, a hard link (as `windows\playable.ps1` makes),
/// else, where the file system has none (exFAT, FAT), a symbolic link, else
/// a copy. An `expand90.mix` of another length (another mod's) or a link
/// that leads nowhere is replaced; one of the archive's length is kept.
#[cfg(unix)]
fn link_ra2_archive(source: &Path) {
    let (yr, ra2) = (source.join("expandmd90.mix"), source.join("expand90.mix"));
    let Ok(want) = std::fs::metadata(&yr) else {
        return;
    };
    if !want.is_file() {
        return;
    }
    if std::fs::metadata(&ra2).is_ok_and(|have| have.is_file() && have.len() == want.len()) {
        return;
    }
    // A stale file or a broken link from an earlier run goes first; a folder
    // there is left alone.
    if let Ok(meta) = std::fs::symlink_metadata(&ra2) {
        let removed = if meta.is_dir() {
            Err(std::io::Error::other("a folder"))
        } else {
            std::fs::remove_file(&ra2)
        };
        if let Err(error) = removed {
            log::warn!("RA2HD app: could not replace {} ({error})", ra2.display());
            return;
        }
    }
    let made = std::fs::hard_link(&yr, &ra2)
        .map(|()| "a hard link")
        .or_else(|_| std::os::unix::fs::symlink("expandmd90.mix", &ra2).map(|()| "a symbolic link"))
        .or_else(|_| std::fs::copy(&yr, &ra2).map(|_| "a copy"));
    match made {
        Ok(how) => log::info!(
            "RA2HD app: Red Alert 2 Mode archive {} ({how})",
            ra2.display()
        ),
        Err(error) => log::warn!("RA2HD app: no {} ({error})", ra2.display()),
    }
}

#[cfg(not(unix))]
fn prepare(_app: &Path, _data: &Path) -> anyhow::Result<()> {
    Ok(())
}

#[cfg(all(test, tests_util))]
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
    fn the_first_settings_select_the_mod() {
        let lines: Vec<&str> = FIRST_SETTINGS.lines().map(str::trim).collect();
        let paths = lines.iter().position(|line| *line == "[Paths]").unwrap();
        assert_eq!(lines[paths + 1], format!("Mod={MOD}"), "{FIRST_SETTINGS}");
        // As the Windows package writes it, so that the two play together.
        assert!(lines.contains(&"Ares=Off"), "{FIRST_SETTINGS}");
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
        assert!(!data.join("config.toml").exists());
        let settings = std::fs::read_to_string(data.join("VERA.INI")).unwrap();
        assert!(settings.contains("HdArt=yes") && !settings.contains("Zoom="));
        assert!(settings.contains("WideMainMenu=yes") && settings.contains("Mod=RA2HD"));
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
    fn a_stale_or_broken_ra2_archive_is_replaced() {
        let root = std::env::temp_dir().join(format!("ra2hd_app_ra2mix_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let (yr, ra2) = (root.join("expandmd90.mix"), root.join("expand90.mix"));
        std::fs::write(&yr, b"pictures").unwrap();
        std::fs::write(&ra2, b"older").unwrap();
        link_ra2_archive(&root);
        assert_eq!(std::fs::read(&ra2).unwrap(), b"pictures");
        std::fs::remove_file(&ra2).unwrap();
        std::os::unix::fs::symlink(root.join("gone.mix"), &ra2).unwrap();
        link_ra2_archive(&root);
        assert_eq!(std::fs::read(&ra2).unwrap(), b"pictures");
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

    /// The 1.0.0 full edition's data folder: config.toml with the mod and
    /// the game folder, VERA.INI with the settings only.
    #[cfg(unix)]
    #[test]
    fn the_full_edition_keeps_the_mod_of_a_data_folder_from_before_v0_5_0() {
        let root = std::env::temp_dir().join(format!("ra2hd_app_old_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (old, app, data) = (
            root.join("old/RA2HD.app"),
            root.join("new/RA2HD.app"),
            root.join("data"),
        );
        let game = app.join("Contents/Resources").join(GAME);
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("ra2md.mix"), b"archive").unwrap();
        std::fs::create_dir_all(app.join("Contents/Resources/Mods").join(MOD)).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(
            data.join("config.toml"),
            format!(
                "[paths]\nra2_dir = \"{}\"\nsettings_dir = \".\"\nmod = \"{MOD}\"\n\n\
                 [ini]\nprofile = \"yr\"\n\n[gameplay]\ninput_delay_ticks = 15\n",
                old.join("Contents/Resources").join(GAME).display()
            ),
        )
        .unwrap();
        std::fs::write(
            data.join("VERA.INI"),
            "[VERA]\nHdArt=yes\nHdArtDensity=2\nWideMainMenu=yes\n",
        )
        .unwrap();
        let load = |data: &Path| {
            crate::util::config::GameConfig::load_from(data, &data.join("program")).unwrap()
        };
        for _ in 0..2 {
            prepare(&app, &data).unwrap();
            let config = load(&data);
            assert_eq!(config.paths.ra2_dir, game);
            assert_eq!(config.paths.mod_name(), Some(MOD));
        }
        let settings = std::fs::read_to_string(data.join("VERA.INI")).unwrap();
        assert!(settings.contains("HdArt=yes"), "{settings}");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
