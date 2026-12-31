//! RA2 HD fork (tools/ra2hd/README.md, topic 35): the RA2 HD Electron
//! build's HD movie pack over the retail Bink movies.
//!
//! The pack is a folder named `RA2HD-Movies` with a `manifest.json`
//! (`hd-movie-pack-v1`) and one H.264 MP4 per movie, found next to the game
//! program (any of its first five parent folders, so beside a macOS app
//! bundle too, also where a link to the program leads), in an app bundle's
//! `Contents/Resources` (the owner's full edition, phase 4, topic 46) or at
//! `VERA20K_RA2HD_MOVIES`. A retail movie plays from
//! the pack when an entry has its Bink stem as `id` and the SHA-256 of the
//! Bink file read from the game's archives as `original.sha256`; anything
//! else keeps the Bink picture.
//!
//! The Bink file still plays underneath: its audio, its clock, its
//! subtitles and its end are retail's. The pack only replaces the picture:
//! a thread decodes the MP4 (`mac.rs`, `win.rs`) ahead of the clock and
//! [`HdMovie::show`] uploads the picture due at the Bink clock's time, so
//! a 60 fps HD movie shows its in-between pictures too. Every pack entry's
//! timeline maps media time 1:1 to the original's.
//!
//! `[VERA] RA2HDMovies=` (Options, default on) switches it off.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::render::batch::{BatchRenderer, BatchTexture};
use crate::render::gpu::GpuContext;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as platform;
#[cfg(target_os = "windows")]
mod win;
#[cfg(target_os = "windows")]
use win as platform;

static ENABLED: AtomicBool = AtomicBool::new(true);

/// `[VERA] RA2HDMovies=`, as the movies that start next read it.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// The folder name next to the game program.
pub const PACK_FOLDER: &str = "RA2HD-Movies";

/// One pack entry, as far as playback needs it.
#[derive(Debug, Clone, PartialEq)]
struct PackEntry {
    id: String,
    original_sha256: String,
    file: PathBuf,
    fps: f64,
}

fn parse_manifest(text: &str, folder: &std::path::Path) -> Vec<PackEntry> {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(entries) = json.get("entries").and_then(|e| e.as_array()) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            // The Bink member's stem; a few entries' ids are not it.
            let member = entry.pointer("/original/member").and_then(|m| m.as_str());
            let id = member
                .and_then(|m| m.rsplit_once('.').map(|(stem, _)| stem))
                .or_else(|| entry.get("id")?.as_str())?
                .to_ascii_lowercase();
            let sha = entry.pointer("/original/sha256")?.as_str()?;
            let file = entry.pointer("/file/path")?.as_str()?;
            let num = entry.pointer("/video/fpsNumerator")?.as_f64()?;
            let den = entry.pointer("/video/fpsDenominator")?.as_f64()?;
            // Only entries whose timeline is the original's clock.
            let timeline = entry.get("timeline")?.as_array()?;
            let identity = timeline.iter().all(|point| {
                let original = point.get("original").and_then(|v| v.as_f64());
                let media = point.get("media").and_then(|v| v.as_f64());
                matches!((original, media), (Some(a), Some(b)) if (a - b).abs() < 1e-6)
            });
            // The file must stay inside the pack's folder.
            let plain = !file.contains("..") && !file.starts_with(['/', '\\']);
            (identity && plain && num > 0.0 && den > 0.0).then(|| PackEntry {
                id,
                original_sha256: sha.to_ascii_lowercase(),
                file: folder.join(file),
                fps: num / den,
            })
        })
        .collect()
}

fn pack_folder() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("VERA20K_RA2HD_MOVIES") {
        return Some(PathBuf::from(path));
    }
    // The program as launched and, through any link to it (an app on the
    // desktop linked to its folder), where it really is.
    let executable = std::env::current_exe().ok()?;
    let real = std::fs::canonicalize(&executable).ok();
    [Some(executable), real]
        .into_iter()
        .flatten()
        .find_map(|program| {
            program
                .ancestors()
                .skip(1)
                .take(5)
                // Phase 4 (topic 46): the owner's full edition carries the
                // pack inside the app, in Contents/Resources.
                .flat_map(|dir| [dir.join(PACK_FOLDER), dir.join("Resources").join(PACK_FOLDER)])
                .find(|dir| dir.join("manifest.json").is_file())
        })
}

fn pack() -> &'static [PackEntry] {
    static PACK: std::sync::OnceLock<Vec<PackEntry>> = std::sync::OnceLock::new();
    PACK.get_or_init(|| {
        let Some(folder) = pack_folder() else {
            log::info!("HD movies: no {PACK_FOLDER} folder");
            return Vec::new();
        };
        let entries = std::fs::read_to_string(folder.join("manifest.json"))
            .map(|text| parse_manifest(&text, &folder))
            .unwrap_or_default();
        log::info!(
            "HD movies: {} entries in {}",
            entries.len(),
            folder.display()
        );
        entries
    })
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
    digest
        .as_ref()
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// One decoded HD picture from the decoder thread.
struct Picture {
    seconds: f64,
    rgba: Vec<u8>,
}

/// A movie's HD picture: the decoder thread's pictures and the texture the
/// one due is uploaded to.
pub struct HdMovie {
    pictures: std::sync::mpsc::Receiver<Picture>,
    /// Drawn over the Bink frame's place (a radar clip) rather than in its
    /// texture's place.
    pub overlay: bool,
    /// The next picture, received but not yet due.
    next: Option<Picture>,
    fps: f64,
    size: (u32, u32),
    texture: wgpu::Texture,
    batch_texture: BatchTexture,
    /// For the log line when the movie closes: pictures uploaded, and
    /// pictures received after their time had passed.
    stem: String,
    uploaded: u32,
    late: u32,
    stats_at_ten: bool,
    /// Set by the decoder thread when it stopped before the film's end.
    failed: std::sync::Arc<AtomicBool>,
}

impl Drop for HdMovie {
    fn drop(&mut self) {
        log::info!(
            "HD movies: {} closed: {} pictures shown, {} skipped as late",
            self.stem,
            self.uploaded,
            self.late
        );
    }
}

impl HdMovie {
    /// The pack's picture for the Bink movie `stem` read as `bytes`, when
    /// the switch is on and the pack has it.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "windows")),
        allow(unused_variables)
    )]
    pub fn open(
        gpu: &GpuContext,
        batch: &BatchRenderer,
        stem: &str,
        bytes: &[u8],
    ) -> Option<Self> {
        if !ENABLED.load(Ordering::Relaxed) {
            return None;
        }
        let id = stem.to_ascii_lowercase();
        let candidates: Vec<&PackEntry> = pack().iter().filter(|e| e.id == id).collect();
        if candidates.is_empty() {
            return None;
        }
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        {
            let started = std::time::Instant::now();
            let sha = sha256_hex(bytes);
            let Some(entry) = candidates.iter().find(|e| e.original_sha256 == sha) else {
                log::info!("HD movies: {stem}.BIK differs from the pack's original; Bink kept");
                return None;
            };
            Self::start(gpu, batch, stem, entry, started)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        None
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn start(
        gpu: &GpuContext,
        batch: &BatchRenderer,
        stem: &str,
        entry: &PackEntry,
        started: std::time::Instant,
    ) -> Option<Self> {
        let (sender, pictures) = std::sync::mpsc::sync_channel::<Picture>(2);
        let (opened, first) = std::sync::mpsc::channel::<Result<(u32, u32), String>>();
        let file = entry.file.clone();
        let failed = std::sync::Arc::new(AtomicBool::new(false));
        let (stopped, film) = (failed.clone(), stem.to_owned());
        let spawned = std::thread::Builder::new()
            .name(format!("hd-movie-{stem}"))
            .spawn(move || {
                let mut reader = match platform::FrameReader::open(&file) {
                    Ok(reader) => reader,
                    Err(error) => {
                        let _ = opened.send(Err(error));
                        return;
                    }
                };
                let mut announced = false;
                while let Some(frame) = reader.next_frame() {
                    if !announced {
                        announced = true;
                        let _ = opened.send(Ok((frame.width, frame.height)));
                    }
                    let picture = Picture {
                        seconds: frame.seconds,
                        rgba: frame.rgba,
                    };
                    // The receiver is gone once the movie ends or is skipped.
                    if sender.send(picture).is_err() {
                        return;
                    }
                }
                if !announced {
                    let _ = opened.send(Err("the movie has no pictures".into()));
                } else if let Some(reason) = reader.failure() {
                    log::warn!("HD movies: {film}: {reason}; back to Bink");
                    stopped.store(true, Ordering::Release);
                }
            });
        if let Err(error) = spawned {
            log::warn!("HD movies: {stem}: no decoder thread: {error}");
            return None;
        }
        let size = match first.recv_timeout(std::time::Duration::from_secs(3)) {
            Ok(Ok(size)) => size,
            Ok(Err(error)) => {
                log::warn!("HD movies: {stem}: {error}; Bink kept");
                return None;
            }
            Err(_) => {
                log::warn!("HD movies: {stem}: the decoder did not answer; Bink kept");
                return None;
            }
        };
        let first = pictures
            .recv_timeout(std::time::Duration::from_secs(3))
            .ok()?;
        let (texture, batch_texture) = batch.create_updatable_texture(
            gpu.device(),
            gpu.queue(),
            &first.rgba,
            size.0,
            size.1,
            wgpu::FilterMode::Linear,
        );
        log::info!(
            "HD movies: {stem} plays {} ({}x{}, {} fps; checked and opened in {} ms)",
            entry.file.display(),
            size.0,
            size.1,
            entry.fps,
            started.elapsed().as_millis()
        );
        Some(Self {
            pictures,
            overlay: false,
            next: None,
            fps: entry.fps,
            size,
            texture,
            batch_texture,
            stem: stem.to_owned(),
            uploaded: 1,
            late: 0,
            stats_at_ten: true,
            failed,
        })
    }

    pub fn batch_texture(&self) -> &BatchTexture {
        &self.batch_texture
    }

    /// Upload the last picture due at `seconds` on the original's clock.
    /// A decoder that has not caught up leaves the picture it showed,
    /// unless `wait` (a shell capture pinning a frame) waits for it.
    ///
    /// False once the decoder failed and its last picture has been shown:
    /// the film goes on with Bink's own pictures.
    pub fn show(&mut self, gpu: &GpuContext, seconds: f64, wait: bool) -> bool {
        // A quarter picture early still counts as due: presentation times
        // and the Bink clock round differently.
        let due = seconds + 0.25 / self.fps;
        let mut latest = None;
        // Read before the pictures: whatever a failed decoder sent is there.
        let failed = self.failed.load(Ordering::Acquire);
        loop {
            let picture = match self.next.take() {
                Some(picture) => picture,
                None if wait => {
                    match self
                        .pictures
                        .recv_timeout(std::time::Duration::from_secs(3))
                    {
                        Ok(picture) => picture,
                        Err(_) => break,
                    }
                }
                None => match self.pictures.try_recv() {
                    Ok(picture) => picture,
                    Err(_) => break,
                },
            };
            if picture.seconds > due {
                self.next = Some(picture);
                break;
            }
            if latest.replace(picture).is_some() {
                self.late += 1;
            }
        }
        let Some(picture) = latest else {
            return !failed || self.next.is_some();
        };
        self.uploaded += 1;
        if self.stats_at_ten && picture.seconds >= 10.0 {
            self.stats_at_ten = false;
            log::info!(
                "HD movies: {} first 10 s: {} pictures shown, {} skipped as late",
                self.stem,
                self.uploaded,
                self.late
            );
        }
        let (width, height) = self.size;
        if picture.rgba.len() < (width * height * 4) as usize {
            return true;
        }
        gpu.queue().write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &picture.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        true
    }
}

/// The time on the original's clock a Bink surface is at: the clock's
/// running time, kept inside the shown Bink frame's period so the HD
/// picture never runs ahead of or behind the retail frame.
pub fn clock_seconds(shown_frame: usize, running: f64, fps: f64) -> f64 {
    let start = shown_frame as f64 / fps;
    let end = (shown_frame + 1) as f64 / fps - 1e-6;
    running.clamp(start, end.max(start))
}

#[cfg(all(test, tests_render_a_r))]
mod tests {
    use super::*;

    #[test]
    fn manifest_entries_keep_only_identity_timelines_inside_the_folder() {
        let text = r#"{"entries": [
            {"id": "A01_P01E", "original": {"sha256": "AB"}, "file": {"path": "ra2-a01_p01e.mp4"},
             "video": {"fpsNumerator": 15, "fpsDenominator": 1},
             "timeline": [{"original": 0, "media": 0}, {"original": 5.5, "media": 5.5}]},
            {"id": "a02", "original": {"sha256": "cd"}, "file": {"path": "a02.mp4"},
             "video": {"fpsNumerator": 60, "fpsDenominator": 1},
             "timeline": [{"original": 0, "media": 0}, {"original": 5, "media": 6}]},
            {"id": "a03", "original": {"sha256": "ef"}, "file": {"path": "../a03.mp4"},
             "video": {"fpsNumerator": 60, "fpsDenominator": 1}, "timeline": []},
            {"id": "archive-1", "original": {"sha256": "01", "member": "WestLogo.bik"},
             "file": {"path": "w.mp4"}, "video": {"fpsNumerator": 60, "fpsDenominator": 1},
             "timeline": []}
        ]}"#;
        let entries = parse_manifest(text, std::path::Path::new("/pack"));
        assert_eq!(
            entries,
            vec![
                PackEntry {
                    id: "a01_p01e".into(),
                    original_sha256: "ab".into(),
                    file: PathBuf::from("/pack/ra2-a01_p01e.mp4"),
                    fps: 15.0,
                },
                PackEntry {
                    id: "westlogo".into(),
                    original_sha256: "01".into(),
                    file: PathBuf::from("/pack/w.mp4"),
                    fps: 60.0,
                }
            ]
        );
    }

    #[test]
    fn the_clock_stays_inside_the_shown_bink_frame() {
        assert_eq!(clock_seconds(15, 0.5, 15.0), 1.0);
        assert!((clock_seconds(15, 1.03, 15.0) - 1.03).abs() < 1e-9);
        assert!(clock_seconds(15, 2.0, 15.0) < 16.0 / 15.0);
    }
}
