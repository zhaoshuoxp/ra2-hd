//! The local match history. Its files outlive rotation of diagnostic segments.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::sim::replay::ReplayLog;
use crate::sim::scenario_session::ScenarioGameMode;

pub const AVAILABLE: bool = !cfg!(all(target_arch = "wasm32", target_os = "unknown"));
/// How many of the matches the game recorded itself are kept and listed.
pub const KEPT_MATCHES: usize = 20;
const HISTORY: &str = "recent";
const RECORDING: &str = "match.json.gz";
type SortKey = (u64, u64, u64);

#[derive(Default)]
pub struct ReplayPage {
    recent: Vec<RecentReplay>,
    result: Option<PathBuf>,
    playing: bool,
}
impl ReplayPage {
    pub fn entries(&self) -> &[RecentReplay] {
        &self.recent
    }
    pub fn open(&mut self) {
        self.recent = list(Path::new(REPLAYS_DIR));
    }
    pub fn close(&mut self) {
        self.recent.clear();
    }
    pub fn record_result(&mut self, replay: Option<PathBuf>) {
        self.result = replay;
    }
    pub fn result(&self) -> Option<&Path> {
        self.result.as_deref()
    }
    pub fn playing(&self) -> bool {
        self.playing
    }
    pub fn begin_watch(&mut self) {
        self.playing = true;
    }
    pub fn end_watch(&mut self) {
        self.playing = false;
    }
}

pub const REPLAYS_DIR: &str = "replays";

pub struct RecentReplay {
    pub path: PathBuf,
    map: String,
    mode: ScenarioGameMode,
    seconds: u64,
}

impl RecentReplay {
    pub fn label(&self, strings: &crate::app::strings::Strings) -> String {
        let mode = match self.mode {
            ScenarioGameMode::Skirmish => strings.label("GUI:Skirmish", "Skirmish"),
            ScenarioGameMode::Lan => "LAN".to_owned(),
            ScenarioGameMode::Wol => crate::i18n::tr("VERA:ReplayOnline"),
            _ => String::new(),
        };
        let date = crate::util::time::UNIX_EPOCH
            .checked_add(crate::util::time::Duration::from_secs(self.seconds))
            .map(crate::map::rmg::saved_seeds::system_time_to_file_time)
            .and_then(crate::util::native_file_time::format_file_time_parts)
            .map_or_else(String::new, |(date, time)| format!("{date} {time}  "));
        format!("{date}{mode}  {}", self.map)
    }
}

pub fn records_mode(mode: ScenarioGameMode) -> bool {
    matches!(
        mode,
        ScenarioGameMode::Skirmish | ScenarioGameMode::Lan | ScenarioGameMode::Wol
    )
}

/// Whether `path` names a `.vrep` file, which holds a whole match.
pub fn is_packed(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("vrep"))
}

pub fn list(root: &Path) -> Vec<RecentReplay> {
    if !AVAILABLE {
        return Vec::new();
    }
    // A match writes one `.vrep` file. Older builds stored plain and
    // compressed segments, and a history copy that takes precedence over them.
    // A converted recording has any name, so its file time orders it.
    let mut imported: Vec<(SortKey, PathBuf)> = Vec::new();
    let mut candidates: BTreeMap<_, _> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if let Some(key) = segment_age(entry.file_name().to_str()?) {
                let file = entry.file_type().ok()?.is_file();
                return file.then(|| (key, entry.path()));
            }
            if is_packed(&entry.path()) {
                if entry.file_type().ok()?.is_file() {
                    let modified = entry
                        .metadata()
                        .ok()?
                        .modified()
                        .ok()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .ok()?
                        .as_secs();
                    imported.push(((modified, 0, 0), entry.path()));
                }
            }
            None
        })
        .collect();
    candidates.extend(
        archives(&root.join(HISTORY))
            .into_iter()
            .map(|(key, directory)| (key, directory.join(RECORDING))),
    );
    let row = |((seconds, tick, n), path): (SortKey, PathBuf)| {
        let (map, mode) = ReplayLog::inspect(&path).ok()?;
        records_mode(mode).then_some((
            (seconds, tick, n),
            RecentReplay {
                path,
                map,
                mode,
                seconds,
            },
        ))
    };
    imported.sort();
    newest_first(
        candidates.into_iter().rev().filter_map(row),
        imported.into_iter().filter_map(row).collect(),
    )
}

/// The limit belongs to the automatic history, which comes newest first. A
/// packed recording is the player's own file and stays listed however many
/// matches follow it.
fn newest_first<T>(
    automatic: impl Iterator<Item = (SortKey, T)>,
    packed: Vec<(SortKey, T)>,
) -> Vec<T> {
    let mut rows = packed;
    rows.extend(automatic.take(KEPT_MATCHES));
    rows.sort_by_key(|row| std::cmp::Reverse(row.0));
    rows.into_iter().map(|(_, row)| row).collect()
}

fn archives(history: &Path) -> BTreeMap<SortKey, PathBuf> {
    std::fs::read_dir(history)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name();
            let key = segment_age(&format!("{}.json", name.to_str()?))?;
            let path = entry.path();
            (entry.file_type().ok()?.is_dir() && path.join(RECORDING).is_file())
                .then_some((key, path))
        })
        .collect()
}

/// Remove `replay` (RA2 HD fork): its history folder, map included, and
/// every diagnostic segment of the same match left loose beside it, which
/// [`list`] would otherwise show in its place.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub fn delete(replay: &RecentReplay) -> std::io::Result<()> {
    delete_in(Path::new(REPLAYS_DIR), &replay.path)
}

/// The browser keeps no replays ([`AVAILABLE`]): nothing to remove.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub fn delete(_replay: &RecentReplay) -> std::io::Result<()> {
    Ok(())
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn delete_in(root: &Path, path: &Path) -> std::io::Result<()> {
    let name = |path: &Path| path.file_name()?.to_str().map(str::to_owned);
    let stem = if path.file_name().is_some_and(|name| name == RECORDING) {
        path.parent().and_then(name).map(|stem| format!("{stem}.json"))
    } else {
        name(path)
    };
    let Some(key) = stem.as_deref().and_then(segment_age) else {
        // A converted recording is one `.vrep` file of any name ([`list`]).
        if is_packed(path) && path.parent() == Some(root) {
            return std::fs::remove_file(path);
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("not a replay: {}", path.display()),
        ));
    };
    let gone = |result: std::io::Result<()>| match result {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    };
    for (archived, folder) in archives(&root.join(HISTORY)) {
        if archived == key {
            gone(std::fs::remove_dir_all(folder))?;
        }
    }
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let same = entry.file_name().to_str().and_then(segment_age) == Some(key);
        if same && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            gone(std::fs::remove_file(entry.path()))?;
        }
    }
    Ok(())
}

/// The history directory an older version of the game kept for a diagnostic
/// segment. It still owns the segment's name.
pub fn archive_directory(diagnostic: &Path) -> Option<PathBuf> {
    Some(
        diagnostic
            .parent()?
            .join(HISTORY)
            .join(diagnostic.file_stem()?),
    )
}

#[cfg(all(test, tests_app_leaf))]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_match_file_is_ordered_by_its_name() {
        assert_eq!(segment_age("replay_tick9_70.vrep"), Some((70, 9, 0)));
        assert_eq!(segment_age("replay_tick9_70_2.vrep"), Some((70, 9, 2)));
        assert_eq!(segment_age("replay_tick9_70.json.gz"), Some((70, 9, 0)));
        assert_eq!(segment_age("my match.vrep"), None);
        assert_eq!(segment_age("replay_tick9_70.map"), None);
    }

    #[test]
    fn packed_recordings_are_listed_beside_the_automatic_ones() {
        let automatic = |seconds| ((seconds, 0, 0), format!("match{seconds}"));
        let packed = |seconds| ((seconds, 0, 0), format!("packed{seconds}"));
        let newest = KEPT_MATCHES as u64 + 1;
        let listed = newest_first(
            (1..=newest).rev().map(automatic),
            vec![packed(0), packed(newest - 5)],
        );
        assert_eq!(listed.len(), KEPT_MATCHES + 2);
        assert_eq!(listed[0], format!("match{newest}"));
        assert_eq!(listed[5], format!("packed{}", newest - 5));
        assert_eq!(listed[6], format!("match{}", newest - 5));
        assert!(!listed.contains(&"match1".to_owned()));
        assert_eq!(listed.last().unwrap(), "packed0");
    }

    #[test]
    fn delete_removes_the_history_copy_and_its_loose_segments() {
        let root = tempfile::tempdir().unwrap();
        let history = root.path().join(HISTORY);
        for stem in ["replay_tick100_5", "replay_tick100_6"] {
            fs::create_dir_all(history.join(stem)).unwrap();
            fs::write(history.join(stem).join(RECORDING), b"x").unwrap();
            fs::write(root.path().join(format!("{stem}.json")), b"x").unwrap();
        }
        fs::write(root.path().join("replay_tick100_5_1.json.gz"), b"x").unwrap();
        delete_in(root.path(), &history.join("replay_tick100_5").join(RECORDING)).unwrap();
        assert!(!history.join("replay_tick100_5").exists());
        assert!(!root.path().join("replay_tick100_5.json").exists());
        assert!(root.path().join("replay_tick100_5_1.json.gz").exists(), "another segment");
        assert!(history.join("replay_tick100_6").join(RECORDING).is_file());
        delete_in(root.path(), &root.path().join("replay_tick100_6.json")).unwrap();
        assert!(!history.join("replay_tick100_6").exists());
        assert!(delete_in(root.path(), Path::new("notes.txt")).is_err());
        for name in ["replay_tick9_70.vrep", "my match.vrep"] {
            fs::write(root.path().join(name), b"x").unwrap();
            delete_in(root.path(), &root.path().join(name)).unwrap();
            assert!(!root.path().join(name).exists());
        }
    }
}

/// The `(unix_secs, tick, n)` order key of a
/// `replay_tick{tick}_{secs}[_{n}]` name, a `.vrep`, `.json` or `.json.gz`
/// file; None for any other file.
pub fn segment_age(name: &str) -> Option<(u64, u64, u64)> {
    let stem = name.strip_prefix("replay_tick")?;
    let stem = [".vrep", ".json.gz", ".json"]
        .iter()
        .find_map(|extension| stem.strip_suffix(extension))?;
    let mut parts = stem.split('_').map(|part| part.parse::<u64>().ok());
    let tick = parts.next()??;
    let secs = parts.next()??;
    let n = parts.next().unwrap_or(Some(0))?;
    parts.next().is_none().then_some((secs, tick, n))
}
