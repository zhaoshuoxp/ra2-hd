//! The menus' side of HD map previews: a shown map's kept picture, and the
//! one hidden run (`--map-picture`) that draws a missing one. Runs go one at
//! a time, only while the menus show with HD Map Previews on; while one
//! runs, the newest map shown waits for the next.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::SystemTime;

#[cfg(not(target_os = "android"))]
use anyhow::{Context, Result};

use super::MapPictureRequest;
use crate::app::scenario_catalog::ScenarioCatalog;
use crate::map::preview::DecodedPreview;
use crate::map::skirmish_scenarios::SkirmishScenarioSource;
use crate::util::time::{Duration, Instant};

/// A run longer than this is stopped; the run itself gives up sooner.
const RUN_TIMEOUT: Duration = Duration::from_secs(180);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// RA2 HD fork: catalog rows looked at per call for a map without a
/// picture ([`MapPictures::want_next_unpictured`]): each one not seen yet
/// reads its map file once for its SHA-256.
#[cfg(not(target_os = "android"))]
const UNPICTURED_ROWS_PER_CALL: usize = 8;
/// How long a quitting game waits for its run to end: on Windows a running
/// copy keeps the executable from being replaced by an update.
#[cfg(not(target_os = "android"))]
const EXIT_WAIT: Duration = Duration::from_secs(1);

/// What the menus know about map pictures during this run of the game.
#[derive(Default)]
pub struct MapPictures {
    /// Each shown map's SHA-256, by its name in lower case.
    identities: HashMap<String, Identity>,
    /// Maps whose picture could not be drawn, by SHA-256: not tried again
    /// until the game restarts.
    failed: HashSet<String>,
    /// The newest map shown without a picture.
    wanted: Option<MapPictureRequest>,
    #[cfg(not(target_os = "android"))]
    running: Option<Running>,
    /// Android: the request handed to the `:mappic` helper and when.
    #[cfg(target_os = "android")]
    pending: Option<(MapPictureRequest, Instant)>,
    /// Android: when the newest request appeared, so a start waits for the
    /// page's own entrance to finish instead of competing with it.
    #[cfg(target_os = "android")]
    wanted_since: Option<Instant>,
    /// The pictures for the game folder (`super::generation_folder`), found on
    /// first use.
    folder: Option<PathBuf>,
    /// The switch that gives a run this game's mod, or none
    /// (`Mods::child_args`), taken with `folder`.
    mod_args: Vec<std::ffi::OsString>,
    /// RA2 HD fork: the next catalog row to look at for a map without a
    /// picture ([`Self::want_next_unpictured`]).
    #[cfg(not(target_os = "android"))]
    next_unpictured: usize,
    /// Whether the active mod or any loaded asset uses encrypted content;
    /// latched only once `process_assets.manager()` is available.
    #[cfg(not(target_os = "android"))]
    mod_encrypted: Option<bool>,
}

struct Identity {
    /// A loose file's path, length and modification time, to notice it being
    /// replaced; None for a map in the game's archives.
    file: Option<(PathBuf, u64, Option<SystemTime>)>,
    sha256: String,
    #[cfg(not(target_os = "android"))]
    encrypted: bool,
}

#[cfg(not(target_os = "android"))]
struct Running {
    sha256: String,
    output: PathBuf,
    child: std::process::Child,
    started: Instant,
}

impl MapPictures {
    /// The kept picture of `catalog`'s map `map_index`, or None while it has
    /// none. A local map without one gets a run that draws it when the screen
    /// showing it draws pictures (`draw`); a library map without a file shows
    /// a picture only when one is kept.
    pub fn picture_for_map(
        &mut self,
        config: &crate::app::config::Config,
        mods: &crate::app::mods::Mods,
        process_assets: &crate::app::process_assets::ProcessAssets,
        catalog: &ScenarioCatalog,
        map_index: usize,
        draw: bool,
    ) -> Option<DecodedPreview> {
        let folder = self.folder(config, mods)?;
        self.note_mod_encrypted(mods, process_assets);
        let record = catalog.records().get(map_index)?;
        let (sha256, map, _map_encrypted) = match &record.source {
            SkirmishScenarioSource::Online(sha256) => (sha256.clone(), None, false),
            // A seed draws a new map each time; it has no fixed picture.
            _ if crate::map::rmg::is_seed_selection(&record.file_name) => return None,
            _ => {
                let map = record.file_name.clone();
                let (sha256, encrypted) = self.map_identity(config, process_assets, &map)?;
                (sha256, Some(map), encrypted)
            }
        };
        let output = super::picture_path(&folder, &sha256);
        if let Some(picture) = super::read_kept_png(&output) {
            return Some(picture);
        }
        if let Some(map) = map.filter(|_| draw) {
            let request = self.menus_request(mods, map, sha256, output, _map_encrypted);
            want(self, request);
        }
        None
    }

    /// The pictures' folder for the game folder and mod, found on first use.
    fn folder(
        &mut self,
        config: &crate::app::config::Config,
        mods: &crate::app::mods::Mods,
    ) -> Option<PathBuf> {
        if let Some(folder) = &self.folder {
            return Some(folder.clone());
        }
        let paths = &config.game_config()?.paths;
        let mod_folder = mods
            .active()
            .map(|active| paths.mods_dir().join(&active.folder));
        let folder = super::generation_folder(
            &paths.map_pictures_dir(),
            &paths.ra2_dir,
            mod_folder.as_deref(),
        );
        self.mod_args = mods.child_args();
        self.folder = Some(folder.clone());
        Some(folder)
    }

    /// RA2 HD fork: with no run going and none wanted, want the picture of
    /// the next map in `catalog` that has none kept, so every local map gets
    /// its picture while the menus show, not only the maps the player
    /// selects (a selected map's request still goes first: it replaces a
    /// wanted one). Looks at up to [`UNPICTURED_ROWS_PER_CALL`] rows; true
    /// while rows are left to look at.
    #[cfg(not(target_os = "android"))]
    pub fn want_next_unpictured(
        &mut self,
        config: &crate::app::config::Config,
        mods: &crate::app::mods::Mods,
        process_assets: &crate::app::process_assets::ProcessAssets,
        catalog: &ScenarioCatalog,
    ) -> bool {
        let records = catalog.records();
        if self.running.is_some() || self.wanted.is_some() {
            return self.next_unpictured < records.len();
        }
        let Some(folder) = self.folder(config, mods) else {
            return false;
        };
        self.note_mod_encrypted(mods, process_assets);
        for _ in 0..UNPICTURED_ROWS_PER_CALL {
            let Some(record) = records.get(self.next_unpictured) else {
                return false;
            };
            // A row whose picture is asked for stays the next one: a run ended
            // by a match, or replaced by the player's own choice, is asked
            // for again; a drawn or failed one is passed over.
            let row = self.next_unpictured;
            self.next_unpictured += 1;
            if matches!(record.source, SkirmishScenarioSource::Online(_))
                || crate::map::rmg::is_seed_selection(&record.file_name)
            {
                continue;
            }
            let map = record.file_name.clone();
            let Some((sha256, encrypted)) = self.map_identity(config, process_assets, &map) else {
                continue;
            };
            let output = super::picture_path(&folder, &sha256);
            if self.failed.contains(&sha256) || output.exists() {
                continue;
            }
            log::info!("Drawing the picture of {map} ahead of its showing");
            let request = self.menus_request(mods, map, sha256, output, encrypted);
            want(self, request);
            self.next_unpictured = row;
            break;
        }
        self.next_unpictured < records.len()
    }

    /// RA2 HD fork: the catalog was replaced; look at its rows from the first.
    pub fn catalog_replaced(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            self.next_unpictured = 0;
        }
    }

    /// Whether the mod or the loaded assets use encrypted content, latched
    /// once the assets are there (`mod_encrypted`).
    fn note_mod_encrypted(
        &mut self,
        mods: &crate::app::mods::Mods,
        process_assets: &crate::app::process_assets::ProcessAssets,
    ) {
        #[cfg(not(target_os = "android"))]
        if self.mod_encrypted.is_none()
            && let Some(assets) = process_assets.manager()
        {
            self.mod_encrypted = Some(
                crate::util::content_crypt::installed()
                    && (assets.has_encrypted_content()
                        || mods.active().is_some_and(|active| {
                            crate::app::mods::mod_has_encrypted_files(&active.dir)
                        })),
            );
        }
        #[cfg(target_os = "android")]
        let _ = (mods, process_assets);
    }

    /// The menus' request for `map`'s picture, with the active mod's prepared
    /// folder when it has one.
    fn menus_request(
        &self,
        mods: &crate::app::mods::Mods,
        map: String,
        sha256: String,
        output: PathBuf,
        map_encrypted: bool,
    ) -> MapPictureRequest {
        let mut request = MapPictureRequest::for_menus(map, sha256, output);
        request.prepared_mod = mods.active().and_then(|active| {
            active
                .dir
                .is_prepared()
                .then(|| active.dir.path().to_path_buf())
        });
        #[cfg(not(target_os = "android"))]
        {
            request.needs_decoder = map_encrypted || self.mod_encrypted.unwrap_or(false);
        }
        #[cfg(target_os = "android")]
        let _ = map_encrypted;
        request
    }

    /// The SHA-256 and encryption status of the file a game of `map` would
    /// load, read once per file.
    fn map_identity(
        &mut self,
        config: &crate::app::config::Config,
        process_assets: &crate::app::process_assets::ProcessAssets,
        map: &str,
    ) -> Option<(String, bool)> {
        let key = map.to_ascii_lowercase();
        if let Some(identity) = self.identities.get(&key)
            && identity
                .file
                .as_ref()
                .is_none_or(|(path, length, modified)| {
                    file_stamp(path).is_some_and(|stamp| stamp == (*length, *modified))
                })
        {
            #[cfg(not(target_os = "android"))]
            let encrypted = identity.encrypted;
            #[cfg(target_os = "android")]
            let encrypted = false;
            return Some((identity.sha256.clone(), encrypted));
        }
        let ra2_dir = &config.game_config()?.paths.ra2_dir;
        let assets = process_assets.manager()?;
        let source = crate::map::source::map_source_identity(ra2_dir, map, assets)
            .inspect_err(|error| log::debug!("No map file for {map}'s picture: {error:#}"))
            .ok()?;
        let (_, sha256) = source.physical_identity()?;
        let (file, encrypted) = match &source {
            crate::map::source::LoadedMapSource::Loose { path, .. } => {
                let (length, modified) = file_stamp(path)?;
                #[cfg(not(target_os = "android"))]
                let encrypted = crate::util::content_crypt::file_is_encrypted(path);
                #[cfg(target_os = "android")]
                let encrypted = false;
                (Some((path.clone(), length, modified)), encrypted)
            }
            crate::map::source::LoadedMapSource::Mix { logical_name, .. } => {
                #[cfg(not(target_os = "android"))]
                let encrypted = assets.from_encrypted_file(logical_name);
                #[cfg(target_os = "android")]
                let encrypted = {
                    let _ = logical_name;
                    false
                };
                (None, encrypted)
            }
            _ => (None, false),
        };
        let identity = Identity {
            file,
            sha256: sha256.to_owned(),
            #[cfg(not(target_os = "android"))]
            encrypted,
        };
        let result = (identity.sha256.clone(), encrypted);
        self.identities.insert(key, identity);
        Some(result)
    }

    /// Take a finished run and start the next while the menus show
    /// (`menus_shown`). The next poll, and whether a run drew a new picture,
    /// which replaces the black, or the map's own preview, on the screen
    /// showing it.
    #[cfg(not(target_os = "android"))]
    pub fn poll(
        &mut self,
        platform: &crate::app::PlatformState,
        settings: &crate::app::persistence::options_profile::RetailOptionsProfile,
        menus_shown: bool,
    ) -> (Option<Instant>, bool) {
        // A match and its loading get the machine to themselves, and unticking
        // HD Map Previews stops the drawing; a map stopped is drawn when next
        // shown.
        if !settings.shows_hd_map_previews(platform.capture.choices()) || !menus_shown {
            self.wanted = None;
            if let Some(running) = self.running.take() {
                end(running.child);
            }
            return (None, false);
        }
        let Some(running) = self.running.as_mut() else {
            return (None, false);
        };
        let overdue = match running.child.try_wait() {
            Ok(Some(_)) => false,
            Ok(None) if running.started.elapsed() < RUN_TIMEOUT => {
                return (Some(Instant::now() + POLL_INTERVAL), false);
            }
            Ok(None) => true,
            Err(error) => {
                log::warn!("Lost the map picture run: {error}");
                false
            }
        };
        let running = self.running.take().expect("checked above");
        if overdue {
            end(running.child);
        }
        let drawn = self.finish_picture(running.sha256, &running.output);
        start_wanted(self);
        let next = self
            .running
            .is_some()
            .then(|| Instant::now() + POLL_INTERVAL);
        (next, drawn)
    }

    #[cfg(not(target_os = "android"))]
    fn finish_picture(&mut self, sha256: String, output: &std::path::Path) -> bool {
        // A file is not a picture: the corrupt picture a run was to replace
        // stays when it could not be removed (`read_kept_png`), and counting
        // that as drawn would read it, fail to decode it, and start the run
        // again, over and over.
        let drawn = super::read_png(output).is_some();
        if !drawn {
            log::warn!("Could not draw the map picture {sha256} (logs/map-picture.log has why)");
            self.failed.insert(sha256);
        }
        drawn
    }

    /// Android: the menus' side of the `:mappic` helper, while the menus show
    /// (`menus_shown`). The next poll, and whether the helper drew a new
    /// picture.
    ///
    /// A wanted picture is handed to the helper process, which runs the hidden
    /// map-picture run and writes the PNG the menus read. Each call starts at
    /// most one helper and otherwise watches for the file, so the menus stay
    /// responsive. A helper that ends without the file fails its map at the
    /// next call, and one that hangs is timed out like a desktop run.
    #[cfg(target_os = "android")]
    pub fn poll_helper(
        &mut self,
        platform: &crate::app::PlatformState,
        settings: &crate::app::persistence::options_profile::RetailOptionsProfile,
        menus_shown: bool,
    ) -> (Option<Instant>, bool) {
        let wanted = settings.shows_hd_map_previews(platform.capture.choices()) && menus_shown;
        if !wanted {
            // A helper already started finishes in its own process, within its
            // time limit, and the next one waits for its end; its map is asked
            // for again when next shown.
            self.wanted = None;
            self.pending = None;
            return (None, false);
        }
        // A helper already drawing: a PNG where it writes means it drew it, and
        // a helper done with its request and no PNG means it could not.
        if let Some((request, started)) = &self.pending {
            // The end first: a helper that has ended wrote its PNG before.
            let ended = super::helper_done_with_request();
            // Decode it: a corrupt picture that could not be removed
            // (`read_kept_png`) is not a result, and must not keep a map from
            // being drawn again.
            let drawn = super::read_png(&request.output).is_some();
            if !drawn && !ended && started.elapsed() < RUN_TIMEOUT {
                return (Some(Instant::now() + POLL_INTERVAL), false);
            }
            let Some((request, _)) = self.pending.take() else {
                return (None, false);
            };
            if drawn {
                log::info!("The helper drew the picture of {}", request.map);
            } else {
                log::warn!(
                    "The helper did not draw the map picture {} (logs/map-picture.log has why)",
                    request.sha256
                );
                self.failed.insert(request.sha256);
            }
            return (Some(Instant::now() + POLL_INTERVAL), drawn);
        }
        // Let the page's entrance animation finish before spawning a second
        // process and its GPU: starting mid-slide visibly stutters it.
        const START_DELAY: Duration = Duration::from_millis(1500);
        if self
            .wanted_since
            .is_some_and(|since| since.elapsed() < START_DELAY)
        {
            return (Some(Instant::now() + POLL_INTERVAL), false);
        }
        if self.wanted.is_none() {
            return (None, false);
        }
        // The last helper's process must have ended: a start that reached it
        // while it ended would run there and be lost with it.
        if !super::helper_ended() {
            return (Some(Instant::now() + POLL_INTERVAL), false);
        }
        let Some(request) = self.wanted.take() else {
            return (None, false);
        };
        if let Some(parent) = request.output.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match super::start_helper(&request, &self.mod_args) {
            Ok(()) => {
                log::info!("Started the picture helper for {}", request.map);
                self.pending = Some((request, Instant::now()));
                (Some(Instant::now() + POLL_INTERVAL), false)
            }
            Err(error) => {
                log::warn!("Could not start the picture helper: {error:#}");
                self.failed.insert(request.sha256);
                (None, false)
            }
        }
    }
}

fn file_stamp(path: &std::path::Path) -> Option<(u64, Option<SystemTime>)> {
    let metadata = std::fs::metadata(path).ok()?;
    Some((metadata.len(), metadata.modified().ok()))
}

fn want(pictures: &mut MapPictures, request: MapPictureRequest) {
    if pictures.failed.contains(&request.sha256) {
        return;
    }
    #[cfg(not(target_os = "android"))]
    if pictures
        .running
        .as_ref()
        .is_some_and(|running| running.sha256 == request.sha256)
    {
        return;
    }
    #[cfg(target_os = "android")]
    if pictures
        .pending
        .as_ref()
        .is_some_and(|(pending, _)| pending.sha256 == request.sha256)
    {
        return;
    }
    pictures.wanted = Some(request);
    #[cfg(target_os = "android")]
    {
        pictures.wanted_since = Some(Instant::now());
    }
    #[cfg(not(target_os = "android"))]
    start_wanted(pictures);
}

#[cfg(not(target_os = "android"))]
fn start_wanted(pictures: &mut MapPictures) {
    if pictures.running.is_some() {
        return;
    }
    let Some(request) = pictures.wanted.take() else {
        return;
    };
    // A failed map must not start again through a request queued before the
    // run it waited for ended.
    if pictures.failed.contains(&request.sha256) {
        return;
    }
    match start(&request, &pictures.mod_args) {
        Ok(child) => {
            log::info!("Drawing the picture of {}", request.map);
            pictures.running = Some(Running {
                sha256: request.sha256,
                output: request.output,
                child,
                started: Instant::now(),
            });
        }
        Err(error) => {
            log::warn!("Could not start the picture of {}: {error:#}", request.map);
            pictures.failed.insert(request.sha256);
        }
    }
}

/// This executable in the hidden map-picture run, in the same folder and
/// with the same game configuration and mod, silent.
#[cfg(not(target_os = "android"))]
fn start(
    request: &MapPictureRequest,
    mod_args: &[std::ffi::OsString],
) -> Result<std::process::Child> {
    let executable = std::env::current_exe().context("find VERA20k's executable")?;
    let mut command = std::process::Command::new(executable);
    if let Some(profile) = crate::util::config::requested_settings_dir() {
        command.env("VERA20K_SETTINGS_DIR",profile);
    }
    command
        .args(request.run_args(mod_args, crate::util::ra2_launch::enabled()))
        // The developer sandbox would start a different map at start-up.
        .env_remove("RA2_QUICKPLAY")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        // A console build would otherwise open a console window.
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    // Only hand the decoder to the map-picture child when the map or active
    // mod actually needs it.
    let passing = request.needs_decoder && crate::util::content_crypt::pass_to_child(&mut command);
    let mut child = command.spawn()?;
    if passing && let Err(error) = crate::util::content_crypt::finish_pass_to_child(&mut child) {
        log::warn!("Cannot start the map picture decoder handoff: {error}");
        end(child);
        return Err(error).context("start the map picture decoder handoff");
    }
    Ok(child)
}

/// Kill a run and reap it on a thread of its own: a run stuck in a GPU
/// driver call can be slow to die, and the menus must not wait for it.
#[cfg(not(target_os = "android"))]
fn end(mut child: std::process::Child) {
    let _ = child.kill();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// Whether the picture of `file_name` is being drawn, by the helper process on
/// Android or the child run on the desktop, or waits for its turn: the
/// picture of its bytes as [`MapPictures::picture_for_map`] last read them,
/// which a copy under another name shares. Meanwhile the menus' preview box
/// shows the map's own preview, or nothing for a map without one.
pub fn drawing_map(pictures: &MapPictures, file_name: &str) -> bool {
    let Some(identity) = pictures.identities.get(&file_name.to_ascii_lowercase()) else {
        return false;
    };
    let its = |sha256: &str| sha256 == identity.sha256;
    #[cfg(target_os = "android")]
    let drawing = (pictures.pending.as_ref()).is_some_and(|(request, _)| its(&request.sha256));
    #[cfg(not(target_os = "android"))]
    let drawing = (pictures.running.as_ref()).is_some_and(|running| its(&running.sha256));
    drawing || (pictures.wanted.as_ref()).is_some_and(|request| its(&request.sha256))
}

/// Stop the run as the game quits; dropping it would leave it running. An
/// Android helper finishes its picture and ends its own process.
pub fn stop_for_exit(pictures: &mut MapPictures) {
    pictures.wanted = None;
    #[cfg(target_os = "android")]
    {
        pictures.pending = None;
    }
    #[cfg(not(target_os = "android"))]
    {
        let Some(mut running) = pictures.running.take() else {
            return;
        };
        let _ = running.child.kill();
        let deadline = Instant::now() + EXIT_WAIT;
        while Instant::now() < deadline && matches!(running.child.try_wait(), Ok(None)) {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}

#[cfg(all(test, tests_app_leaf))]
mod tests {
    use super::*;

    #[test]
    fn corrupt_output_fails_the_render_and_blocks_another_worker() {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("preview.png");
        std::fs::write(&output, b"\x89PNG\r\n\x1a\n").unwrap();
        let mut pictures = MapPictures::default();
        let sha256 = "a".repeat(64);

        assert!(!pictures.finish_picture(sha256.clone(), &output));
        assert!(pictures.failed.contains(&sha256));
        want(
            &mut pictures,
            MapPictureRequest::for_menus("map.yrm".into(), sha256, output),
        );
        assert!(pictures.wanted.is_none());
        #[cfg(not(target_os = "android"))]
        assert!(pictures.running.is_none());
    }

    #[cfg(not(target_os = "android"))]
    #[test]
    fn a_request_queued_before_a_failure_does_not_start_another_worker() {
        let mut pictures = MapPictures::default();
        let sha256 = "c".repeat(64);
        pictures.failed.insert(sha256.clone());
        pictures.wanted = Some(MapPictureRequest::for_menus(
            "map.yrm".into(),
            sha256,
            PathBuf::from("MapPreviews").join("x.png"),
        ));

        start_wanted(&mut pictures);

        assert!(pictures.wanted.is_none());
        assert!(pictures.running.is_none());
    }

    #[test]
    fn a_complete_png_is_accepted_even_without_a_success_status() {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("preview.png");
        super::super::write_png(&output, 1, 1, &[10, 20, 30]).unwrap();
        let mut pictures = MapPictures::default();
        let sha256 = "b".repeat(64);

        assert!(pictures.finish_picture(sha256.clone(), &output));
        assert!(!pictures.failed.contains(&sha256));
    }

    #[test]
    fn a_map_whose_picture_waits_its_turn_counts_as_drawn_under_every_name_of_its_bytes() {
        let mut pictures = MapPictures::default();
        // The names `picture_for_map` keeps, in lower case, and their bytes.
        for (name, digest) in [
            ("tour of egypt.map", "a"),
            ("egypt copy.map", "a"),
            ("little big lake.map", "b"),
        ] {
            let identity = Identity {
                file: None,
                sha256: digest.repeat(64),
                #[cfg(not(target_os = "android"))]
                encrypted: false,
            };
            pictures.identities.insert(name.into(), identity);
        }
        assert!(!drawing_map(&pictures, "Tour of Egypt.map"));
        pictures.wanted = Some(MapPictureRequest::for_menus(
            "Tour of Egypt.map".into(),
            "a".repeat(64),
            PathBuf::from("MapPreviews").join("x.png"),
        ));
        // The preview box asks by its record's name, in any case; a copy of
        // the same bytes waits for the same picture.
        assert!(drawing_map(&pictures, "TOUR OF EGYPT.MAP"));
        assert!(drawing_map(&pictures, "Egypt Copy.map"));
        assert!(!drawing_map(&pictures, "Little Big Lake.map"));
        assert!(!drawing_map(&pictures, "Never Shown.map"));
        pictures.wanted = None;
        assert!(!drawing_map(&pictures, "Tour of Egypt.map"));
    }
}
