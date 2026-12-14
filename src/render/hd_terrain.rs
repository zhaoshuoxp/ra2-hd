//! VERA's HD art terrain: 2x upscaled theater tiles, overlays, smudges and
//! terrain objects, sampled by the tile and overlay blitters while the camera
//! is at zoom 1 or in (`hd_art::HD_MIN_ZOOM`).
//!
//! VERA-only presentation extension, part of HD art (`[VERA] HdArt=`,
//! `render::hd_switch`, off by default), experimental
//! (`docs/en/zoom-one-pass.md`, phase 2). The tile atlas and the overlay atlas
//! each keep an [`RgbaTwin`]: a copy of their page at twice the resolution in
//! the same layout, each picture the pack's where it has one and the 1x one
//! doubled where not, with the 1x picture's coverage. While the camera is at
//! 100% or zoomed in with HD art on (`render::hd_art::bind_hd_twins`), the
//! atlas binds the twin in place of its page, and the same draws read it
//! (`zdepth_shader.wgsl`, `sprite_source.wgsl`); light, Z and palette
//! handling stay the draw's own. Nothing reaches `sim/`, a save, a replay or
//! the network.
//!
//! The pictures live in the art pack's `terrain` folder
//! (`hd_art/pack/terrain` beside the executable, or `VERA20K_HD_ART_PACK`):
//! `<hash>.png` per tile, exactly 2x the tile's rectangle, RGB in the
//! theater palette. The hash ([`tile_hash`]) is the FNV-1a of the tile's size
//! and the RGBA the engine colours it with (`TmpFile::tile_to_rgba`), so a
//! tile finds its picture whatever map, set or variant uses it.
//! `VERA20K_HD_DUMP_TERRAIN=<folder>` writes `<hash>.rgba` (u16 width,
//! u16 height, RGBA) for every tile of the loaded theater the pack lacks, for
//! an offline upscaler.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use super::hd_art::{
    TwinSwap, compose_rgba_twin, create_twin_texture, with_half_level, write_twin,
    write_twin_levels,
};
use super::hd_loader::HdLoader;
use super::picture_atlas::{HdSource, PageSprite};
use crate::util::time::{Duration, Instant};

/// RA2 HD fork, phase 1: where an overlay atlas sprite drawn from a declared
/// picture (`Picture=`: trees, ore, gems, walls, low bridges, smudges) finds
/// its art at the picture's own resolution: the picture, the frame, and the
/// sprite's drawn rectangle on the canvas in game pixels. The twin takes that
/// art, with its own coverage, in place of a pack picture
/// ([`RgbaTwin::new`]).
#[derive(Clone)]
pub struct PictureArt {
    pub source: HdSource,
    pub frame: usize,
    pub origin: [u32; 2],
    pub size: [u32; 2],
}

/// One picture file's sprites for the twin: the picture and, per sprite, its
/// index in the twin's pictures, frame, origin and size.
struct PictureJob {
    source: HdSource,
    sprites: Vec<(usize, usize, [u32; 2], [u32; 2])>,
}

/// A sprite's art at the twin's scale: its index in the twin's pictures and,
/// when its picture could be read, its premultiplied RGBA with its level 1
/// after it (`hd_art::with_half_level`) and its index plane.
type PictureCrop = (usize, Option<(Vec<u8>, Vec<u8>)>);

/// Reader threads for the declared pictures' art.
#[cfg(not(target_arch = "wasm32"))]
const PICTURE_WORKERS: usize = 3;

/// Pictures asked of the pack readers (`render::hd_loader`) and not yet
/// back: the whole map's ground arrives over a few frames instead of
/// stalling one. A phone holds fewer read pictures at once.
#[cfg(not(target_os = "android"))]
const MAX_IN_FLIGHT: usize = 512;
#[cfg(target_os = "android")]
const MAX_IN_FLIGHT: usize = 64;

/// RGBA bytes of finished pictures put on the twin in one frame, so a burst
/// of arrivals spreads over a few frames.
const UPLOAD_BYTES_PER_FRAME: usize = 16 << 20;

/// Render-thread time a twin spends putting finished pictures up in one
/// frame: past it the rest wait for the next frame, so the arrivals never
/// stretch a frame (the readers already composed them, `put_prepared`).
const UPLOAD_TIME_PER_FRAME: Duration = Duration::from_millis(3);

/// FNV-1a 64 of a tile: width and height (u16 little-endian), then its RGBA.
pub fn tile_hash(width: u32, height: u32, rgba: &[u8]) -> u64 {
    super::hd_art::frame_hash(width, height, rgba)
}

/// The pack's terrain folder (`hd_art::pack_dir`).
fn pack_dir() -> Option<PathBuf> {
    super::hd_art::pack_subdir("terrain")
}

/// Write every tile of `images` the pack lacks as `<hash>.rgba` into the
/// `VERA20K_HD_DUMP_TERRAIN` folder. Nothing when it is unset.
pub fn dump_tiles<'a>(images: impl IntoIterator<Item = &'a crate::map::theater::TileImage>) {
    dump_rgba(
        images
            .into_iter()
            .map(|tile| (tile.width, tile.height, tile.rgba.as_slice())),
        "rgba",
    );
}

/// Write each `(width, height, rgba)` picture the pack lacks as
/// `<hash>.<extension>` into the `VERA20K_HD_DUMP_TERRAIN` folder: `rgba` for
/// tiles, which the upscaler pads with copies of themselves, `srgba` for
/// overlay and terrain object sprites, padded with their edge colours.
pub fn dump_rgba<'a>(pictures: impl IntoIterator<Item = (u32, u32, &'a [u8])>, extension: &str) {
    let Some(dump) = std::env::var_os("VERA20K_HD_DUMP_TERRAIN").map(PathBuf::from) else {
        return;
    };
    let pack = pack_dir();
    let _ = std::fs::create_dir_all(&dump);
    let mut written = 0;
    for (width, height, rgba) in pictures {
        if width == 0 || height == 0 || rgba.len() != (width * height * 4) as usize {
            continue;
        }
        let name = format!("{:016x}", tile_hash(width, height, rgba));
        if pack.as_ref().is_some_and(|pack| {
            super::hd_loader::resolve(&pack.join(format!("{name}.png"))).is_some()
        }) {
            continue;
        }
        let path = dump.join(format!("{name}.{extension}"));
        if path.exists() {
            continue;
        }
        let mut bytes = Vec::with_capacity(4 + rgba.len());
        bytes.extend_from_slice(&(width as u16).to_le_bytes());
        bytes.extend_from_slice(&(height as u16).to_le_bytes());
        bytes.extend_from_slice(rgba);
        if std::fs::write(path, bytes).is_ok() {
            written += 1;
        }
    }
    log::info!(
        "HD art terrain dump: {written} new .{extension} in {}",
        dump.display()
    );
}

/// Where a dumped sprite was decoded from: its SHP file, frame index and
/// palette file, as the sprite's renderer read them.
pub struct SpriteSource {
    pub file: String,
    pub frame: usize,
    pub palette: &'static str,
}

/// One dumped sprite and its origin, for [`dump_manifest`].
pub struct ManifestRow<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
    pub source: &'a SpriteSource,
    /// `overlay`, `terrain`, `rubble` or `smudge`.
    pub category: &'a str,
}

/// The manifest's file name in the `VERA20K_HD_DUMP_TERRAIN` folder.
const MANIFEST: &str = "manifest.tsv";

/// The manifest's header line.
const MANIFEST_HEADER: &str = "hash\tfile\tframe\tpalette\tcategory\ttheater";

/// Append a line to `manifest.tsv` in the `VERA20K_HD_DUMP_TERRAIN` folder
/// for each of `rows` whose hash it lacks, whether or not the pack has its
/// picture: the hash of [`dump_rgba`]'s `<hash>.srgba`, then the SHP file,
/// frame, palette, category and `theater`, tab-separated. Nothing when the
/// variable is unset.
pub fn dump_manifest<'a>(theater: &str, rows: impl IntoIterator<Item = ManifestRow<'a>>) {
    let Some(dump) = std::env::var_os("VERA20K_HD_DUMP_TERRAIN").map(PathBuf::from) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dump);
    let path = dump.join(MANIFEST);
    let existing = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            log::warn!("HD art dump: {} not read: {error}", path.display());
            return;
        }
    };
    let mut text = String::new();
    let added = manifest_lines(&existing, theater, rows, &mut text);
    if existing.is_empty() {
        text.insert_str(0, &format!("{MANIFEST_HEADER}\n"));
    } else if text.is_empty() {
        return;
    } else if !existing.ends_with('\n') {
        text.insert(0, '\n');
    }
    use std::io::Write as _;
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut file| file.write_all(text.as_bytes()));
    match written {
        Ok(()) => log::info!(
            "HD art dump: {added} new manifest lines in {}",
            path.display()
        ),
        Err(error) => log::warn!("HD art dump: {} not written: {error}", path.display()),
    }
}

/// The lines [`dump_manifest`] appends to a manifest holding `existing`, into
/// `out`: one per row whose hash neither `existing` nor an earlier row has.
/// Returns how many.
fn manifest_lines<'a>(
    existing: &str,
    theater: &str,
    rows: impl IntoIterator<Item = ManifestRow<'a>>,
    out: &mut String,
) -> usize {
    let mut seen: std::collections::HashSet<String> = existing
        .lines()
        .skip(1)
        .filter_map(|line| line.split('\t').next())
        .map(str::to_owned)
        .collect();
    let mut added = 0;
    for row in rows {
        if row.width == 0
            || row.height == 0
            || row.rgba.len() != (row.width * row.height * 4) as usize
        {
            continue;
        }
        let hash = format!("{:016x}", tile_hash(row.width, row.height, row.rgba));
        if !seen.insert(hash.clone()) {
            continue;
        }
        out.push_str(&format!(
            "{hash}\t{}\t{}\t{}\t{}\t{theater}\n",
            row.source.file, row.source.frame, row.source.palette, row.category
        ));
        added += 1;
    }
    added
}

/// VERA-only, experimental (`docs/en/zoom-one-pass.md`): an RGBA atlas page's
/// HD twin, the tile atlas's or the overlay atlas's. Made empty the first
/// frame it is asked for; the pack readers (`render::hd_loader`, at most
/// [`MAX_IN_FLIGHT`] at a time) then read every picture's art and compose
/// its texels, which go up when they are back ([`UPLOAD_BYTES_PER_FRAME`]
/// and [`UPLOAD_TIME_PER_FRAME`] a frame); a picture the pack lacks takes
/// its 1x pixels doubled (nearest). The page draws 1x until every picture
/// is on the twin, then swaps to it, so no frame puts the whole page up.
/// A twin the device cannot hold is left out, and the page stays 1x.
///
/// RA2 HD fork: a picture with declared art ([`PictureArt`]) takes it from
/// its picture file, read and composed on reader threads of their own, in
/// place of a pack picture. With HD art on, both kinds of reader start when
/// the twin is built while the match loads ([`Self::new`]), and the loading
/// screen's end makes the twin and waits for them
/// (`hd_art::prepare_hd_twins`), so the match opens on HD ground.
pub struct RgbaTwin {
    /// The pack's terrain folder, when there is one.
    dir: Option<PathBuf>,
    /// The 1x page's encoded RGBA, until every picture's art is back.
    rgba: Vec<u8>,
    size: [u32; 2],
    /// Each picture's 1x origin and size on the page.
    pictures: Vec<([u32; 2], [u32; 2])>,
    label: &'static str,
    /// The debug tint (`hd_art::debug_tint`).
    debug: [u8; 3],
    texture: Option<wgpu::Texture>,
    binding: Option<wgpu::BindGroup>,
    /// Pictures whose art was put on `texture`, which `binding` then shows.
    generation: u64,
    /// Pictures whose art was asked for, in `pictures` order.
    asked: usize,
    /// The pack readers while art is being read; a finished picture's key
    /// is its index in `pictures`.
    loader: Option<HdLoader>,
    /// Too big for the device: no twin.
    left_out: bool,
    /// Every picture is on the twin: the page may draw it.
    complete: bool,
    swap: TwinSwap,
    /// RA2 HD fork, phase 1: the 1x page's index plane, when the page has
    /// one (the overlay atlas). The twin then keeps its own at twice the
    /// resolution (`index_texture`), so a picture's art shows with its own
    /// coverage, not the 1x pixels'.
    indices: Option<Vec<u8>>,
    index_texture: Option<wgpu::Texture>,
    /// Each picture's declared art ([`PictureArt`]), in `pictures` order;
    /// empty for a page without any.
    arts: Vec<Option<PictureArt>>,
    /// The declared pictures' crops as their readers finish them; None
    /// before the readers start and once every crop is on the twin.
    crops: Option<Receiver<PictureCrop>>,
    /// Picture files whose crops are still being read.
    jobs_left: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// RA2 HD fork: the declared pictures' readers have been started
    /// ([`Self::read_picture_art`], or early in [`Self::new`]).
    picture_readers: bool,
    /// RA2 HD fork: the art has been read since [`Self::new`] (HD art was
    /// on while the match loaded), so making the twin waits for the rest
    /// ([`Self::wait_for_art`]).
    early: bool,
}

impl RgbaTwin {
    /// The twin of page `rgba` (`size`, encoded RGBA) holding `pictures`;
    /// None without the pack's terrain folder.
    ///
    /// RA2 HD fork, phase 1: `indices` is the page's index plane, when it
    /// has one, and `arts` each picture's declared art (empty for none): a
    /// page with declared art has a twin without a pack.
    pub fn new(
        label: &'static str,
        rgba: Vec<u8>,
        size: [u32; 2],
        pictures: Vec<([u32; 2], [u32; 2])>,
        debug: [u8; 3],
        indices: Option<Vec<u8>>,
        arts: Vec<Option<PictureArt>>,
    ) -> Option<Self> {
        // RA2 HD fork (topic 50): packed HD art folders.
        let dir = pack_dir().filter(|dir| crate::assets::ra2hd_packed_files::is_dir(dir));
        if dir.is_none() && arts.iter().all(Option::is_none) {
            return None;
        }
        let indices = indices.filter(|plane| plane.len() == (size[0] * size[1]) as usize);
        if rgba.len() != (size[0] * size[1] * 4) as usize {
            return None;
        }
        let mut twin = Self {
            dir,
            rgba,
            size,
            pictures,
            label,
            debug,
            texture: None,
            binding: None,
            generation: 0,
            asked: 0,
            loader: None,
            left_out: false,
            complete: false,
            swap: TwinSwap::default(),
            indices,
            index_texture: None,
            arts,
            crops: None,
            jobs_left: Default::default(),
            picture_readers: false,
            early: false,
        };
        // RA2 HD fork: with HD art on, the art is read from here on, while
        // the match goes on loading; the loading screen's end makes the twin
        // and waits for the rest (`hd_art::prepare_hd_twins`), so the
        // match's first frame shows HD ground at once.
        if cfg!(not(target_arch = "wasm32"))
            && super::hd_art::switch_on()
            && !super::hd_art::read_at_once()
        {
            twin.early = true;
            twin.request_art(usize::MAX);
            twin.start_picture_readers();
        }
        Some(twin)
    }

    /// RA2 HD fork: ask the pack readers for the next pictures' art, each
    /// composed with its level 1 on its reader (`compose_rgba_twin`,
    /// `with_half_level`), until `limit` are in flight or every picture has
    /// been asked for. A picture with declared art is left to its own
    /// readers, and nothing is asked without a pack ([`Self::bind`] doubles
    /// those pictures when it makes the twin).
    fn request_art(&mut self, limit: usize) {
        if self.dir.is_none() {
            return;
        }
        while self.asked < self.pictures.len()
            && self
                .loader
                .as_ref()
                .is_none_or(|loader| loader.in_flight() < limit)
        {
            let index = self.asked;
            self.asked += 1;
            if self.has_art(index) {
                continue;
            }
            let (path, size, native) = self.art_path(index);
            let (native_size, debug) = (self.pictures[index].1, self.debug);
            self.loader
                .get_or_insert_with(|| HdLoader::new("HD terrain reader"))
                .request_prepared(
                    index as u64,
                    path,
                    size,
                    Box::new(move |art| {
                        with_half_level(
                            compose_rgba_twin(&native, native_size, Some(&art), debug),
                            size,
                        )
                    }),
                );
        }
    }

    /// Whether picture `index` takes its art from its declared picture.
    fn has_art(&self, index: usize) -> bool {
        self.arts.get(index).is_some_and(Option::is_some)
    }

    /// The declared pictures' sprites, grouped by file.
    fn picture_jobs(&self) -> Vec<PictureJob> {
        let mut jobs: Vec<PictureJob> = Vec::new();
        let mut by_file = std::collections::HashMap::new();
        for (index, art) in self.arts.iter().enumerate() {
            let Some(art) = art else {
                continue;
            };
            let file = (
                art.source.bytes.picture.as_ptr() as usize,
                art.source.bytes.picture.len(),
            );
            let at = *by_file.entry(file).or_insert_with(|| {
                jobs.push(PictureJob {
                    source: art.source.clone(),
                    sprites: Vec::new(),
                });
                jobs.len() - 1
            });
            jobs[at]
                .sprites
                .push((index, art.frame, art.origin, art.size));
        }
        jobs
    }

    /// Start reading every declared picture's art: on reader threads, or at
    /// once where there are none or a capture wants it all now.
    fn read_picture_art(&mut self, queue: &wgpu::Queue, texture: &wgpu::Texture) {
        if self.picture_readers {
            return;
        }
        let at_once = super::hd_art::read_at_once() || cfg!(target_arch = "wasm32");
        if !at_once {
            self.start_picture_readers();
            return;
        }
        self.picture_readers = true;
        let jobs = self.picture_jobs();
        if jobs.is_empty() {
            return;
        }
        for job in &jobs {
            for crop in read_picture_job(job, self.debug) {
                self.put_crop(queue, texture, crop);
            }
        }
    }

    /// RA2 HD fork: start the declared pictures' reader threads, whose crops
    /// arrive on `crops` ([`Self::read_picture_art`] for the rest).
    fn start_picture_readers(&mut self) {
        self.picture_readers = true;
        let jobs = self.picture_jobs();
        if jobs.is_empty() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        drop(jobs);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (sender, receiver) = std::sync::mpsc::channel();
            use std::sync::atomic::Ordering;
            use std::sync::{Arc, Mutex};
            self.jobs_left.store(jobs.len(), Ordering::Release);
            let queue_of_jobs = Arc::new(Mutex::new(jobs));
            let debug = self.debug;
            for worker in 0..PICTURE_WORKERS {
                let queue_of_jobs = Arc::clone(&queue_of_jobs);
                let sender = sender.clone();
                let left = Arc::clone(&self.jobs_left);
                let _ = std::thread::Builder::new()
                    .name(format!("HD picture reader {worker}"))
                    .spawn(move || {
                        loop {
                            let Some(job) =
                                queue_of_jobs.lock().ok().and_then(|mut jobs| jobs.pop())
                            else {
                                return;
                            };
                            for crop in read_picture_job(&job, debug) {
                                if sender.send(crop).is_err() {
                                    return;
                                }
                            }
                            // After the file's crops are sent: a count of 0
                            // means every crop is in the queue.
                            left.fetch_sub(1, Ordering::Release);
                        }
                    });
            }
            self.crops = Some(receiver);
        }
    }

    /// Whether every declared picture's file has been read, so the crops
    /// still to come are all in the `crops` queue. Read it before the queue.
    fn picture_files_read(&self) -> bool {
        self.jobs_left.load(std::sync::atomic::Ordering::Acquire) == 0
    }

    /// Put a declared picture's crop (composed with its level 1 on its
    /// reader, `read_picture_job`) on the twin and its index plane; without
    /// one, the picture's 1x pixels doubled, as a picture the pack lacks.
    /// Returns the bytes put.
    fn put_crop(
        &mut self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        (index, crop): PictureCrop,
    ) -> usize {
        let Some(&(origin, size)) = self.pictures.get(index) else {
            return 0;
        };
        let (origin, size) = (origin.map(|v| v * 2), size.map(|v| v * 2));
        // Level 0 and its half level, then the index plane.
        let texels = (size[0] * size[1]) as usize;
        let crop =
            crop.filter(|(levels, plane)| levels.len() == texels * 5 && plane.len() == texels);
        let bytes = match crop {
            Some((levels, plane)) => {
                write_twin_levels(queue, texture, origin, size, &levels);
                if let Some(index_texture) = &self.index_texture {
                    super::atlas_growth::write_texels(
                        queue,
                        index_texture,
                        origin,
                        size,
                        1,
                        &plane,
                    );
                }
                levels.len()
            }
            None => {
                self.put_art(queue, texture, index, None);
                0
            }
        };
        self.generation += 1;
        bytes
    }

    /// The picture at `origin`, `size`, of the 1x page.
    fn picture(&self, [x, y]: [u32; 2], [width, height]: [u32; 2]) -> Vec<u8> {
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for row in y..y + height {
            let start = ((row * self.size[0] + x) * 4) as usize;
            rgba.extend_from_slice(&self.rgba[start..start + (width * 4) as usize]);
        }
        rgba
    }

    /// RA2 HD fork: when the twin is made with its art read since
    /// [`Self::new`], wait (up to `picture_stream::OPENING`) for every
    /// picture's art, from the pack readers and the declared pictures'
    /// readers alike, and put it on the twin, so the page draws it from the
    /// next frame. Left to the following frames, the match's first frames
    /// showed the 1x ground and turned HD a moment later, the whole map at
    /// once (seen on Windows and on a busy Mac). With HD art on the twin is
    /// made at the loading screen's end (`hd_art::prepare_hd_twins`), so the
    /// wait falls on the loading screen. A twin made later (HD art turned on
    /// in a match) does not wait: its art arrives over the following frames
    /// ([`Self::bind`]).
    #[cfg(not(target_arch = "wasm32"))]
    fn wait_for_art(&mut self, queue: &wgpu::Queue, texture: &wgpu::Texture) {
        use std::sync::mpsc::RecvTimeoutError;
        let start = std::time::Instant::now();
        let deadline = start + super::picture_stream::OPENING;
        loop {
            self.request_art(MAX_IN_FLIGHT);
            let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) else {
                break;
            };
            if let Some(crops) = self.crops.as_ref() {
                match crops.recv_timeout(left) {
                    Ok(crop) => {
                        self.put_crop(queue, texture, crop);
                    }
                    Err(RecvTimeoutError::Disconnected) => {
                        // Every reader has ended and what it sent is taken.
                        // With a file left unread, the page stays 1x.
                        if !self.picture_files_read() {
                            break;
                        }
                        self.crops = None;
                    }
                    Err(RecvTimeoutError::Timeout) => break,
                }
                continue;
            }
            let Some(loader) = self.loader.as_mut() else {
                break;
            };
            if loader.in_flight() == 0 && self.asked == self.pictures.len() {
                break;
            }
            let Some(loaded) = loader.wait(left) else {
                break;
            };
            match loaded.rgba {
                Some(levels) => self.put_prepared(queue, texture, loaded.key as usize, &levels),
                None => self.put_art(queue, texture, loaded.key as usize, None),
            }
            self.generation += 1;
        }
        let missing = self.loader.as_ref().map_or(0, HdLoader::in_flight)
            + (self.pictures.len() - self.asked);
        log::info!(
            "HD art: {} twin waited {} ms for its art{}",
            self.label,
            start.elapsed().as_millis(),
            match missing {
                0 => String::new(),
                _ => format!(", {missing} pictures still to come"),
            }
        );
    }

    /// Where picture `index`'s art is in the pack, its size there, and the
    /// picture's own 1x RGBA.
    fn art_path(&self, index: usize) -> (PathBuf, [u32; 2], Vec<u8>) {
        let (origin, size) = self.pictures[index];
        let native = self.picture(origin, size);
        let hash = tile_hash(size[0], size[1], &native);
        let name = format!("{hash:016x}.png");
        (
            self.dir
                .as_ref()
                .map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name)),
            size.map(|v| v * 2),
            native,
        )
    }

    /// Put picture `index`'s twin texels, composed and with their level 1 on
    /// a reader (`compose_rgba_twin`, `with_half_level`), on the twin.
    fn put_prepared(
        &self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        index: usize,
        levels: &[u8],
    ) {
        let Some(&(origin, size)) = self.pictures.get(index) else {
            return;
        };
        write_twin_levels(
            queue,
            texture,
            origin.map(|v| v * 2),
            size.map(|v| v * 2),
            levels,
        );
    }

    /// Put `art`, the pack's picture of picture `index`, on the twin; with
    /// None, its 1x pixels doubled.
    fn put_art(
        &self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        index: usize,
        art: Option<&[u8]>,
    ) {
        let Some(&(origin, size)) = self.pictures.get(index) else {
            return;
        };
        let native = self.picture(origin, size);
        let texels = compose_rgba_twin(&native, size, art, self.debug);
        write_twin(
            queue,
            texture,
            origin.map(|v| v * 2),
            size.map(|v| v * 2),
            &texels,
        );
    }

    /// A number that changes whenever the twin's texels change under its
    /// binding. The page binds the twin only once every picture is on it
    /// ([`Self::bind`]), so until then nothing drawn changes: 0.
    pub fn generation(&self) -> u64 {
        if self.complete { self.generation } else { 0 }
    }

    /// Put the twin's binding (`make` makes it from the twin's view) in
    /// `slot` when `on`, making the twin first and reading more of its art;
    /// otherwise the 1x binding back.
    ///
    /// RA2 HD fork, phase 1: `make` also takes the twin's own index plane,
    /// when the page has one.
    pub fn bind(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: &mut wgpu::BindGroup,
        on: bool,
        make: impl FnOnce(&wgpu::TextureView, Option<&wgpu::TextureView>) -> wgpu::BindGroup,
    ) {
        // RA2 HD fork: the twin was made in this call (`wait_for_art`).
        let mut made = false;
        if on && !self.left_out && self.texture.is_none() {
            let size = self.size.map(|side| side * 2);
            let max = device.limits().max_texture_dimension_2d;
            if size[0] > max || size[1] > max {
                log::warn!(
                    "HD art: the {} twin ({}x{}) is past this GPU's {max} px; it stays 1x",
                    self.label,
                    size[0],
                    size[1]
                );
                self.left_out = true;
                self.rgba = Vec::new();
                // RA2 HD fork: nor its index plane, nor readers started early.
                self.indices = None;
                self.loader = None;
                self.crops = None;
            } else {
                made = true;
                let texture = create_twin_texture(device, self.label, size);
                // RA2 HD fork, phase 1: the twin's own index plane, each 1x
                // index doubled until a picture's art brings its own.
                if let Some(plane) = self.indices.take() {
                    let index_texture = create_index_texture(device, self.label, size);
                    let doubled = double_plane(&plane, self.size);
                    super::atlas_growth::write_texels(
                        queue,
                        &index_texture,
                        [0, 0],
                        size,
                        1,
                        &doubled,
                    );
                    self.index_texture = Some(index_texture);
                }
                let index_view = self
                    .index_texture
                    .as_ref()
                    .map(|index_texture| index_texture.create_view(&Default::default()));
                self.binding = Some(make(
                    &texture.create_view(&Default::default()),
                    index_view.as_ref(),
                ));
                if self.dir.is_none() {
                    // RA2 HD fork: no pack, so only the declared pictures'
                    // art comes; the other pictures take their 1x pixels
                    // doubled now.
                    for index in 0..self.pictures.len() {
                        if !self.has_art(index) {
                            self.put_art(queue, &texture, index, None);
                        }
                    }
                    self.asked = self.pictures.len();
                }
                self.read_picture_art(queue, &texture);
                self.texture = Some(texture);
                log::info!(
                    "HD art: {} twin {}x{}, {} pictures, {} from declared pictures",
                    self.label,
                    size[0],
                    size[1],
                    self.pictures.len(),
                    self.arts.iter().filter(|art| art.is_some()).count()
                );
            }
        }
        // RA2 HD fork: its own handle on the texture (`put_crop` counts the
        // generation).
        if let Some(texture) = &self.texture.clone() {
            let (mut uploaded, started) = (0, Instant::now());
            // RA2 HD fork, phase 1: the declared pictures' crops, within the
            // same budget.
            while uploaded < UPLOAD_BYTES_PER_FRAME && started.elapsed() < UPLOAD_TIME_PER_FRAME {
                let Some(crops) = self.crops.as_ref() else {
                    break;
                };
                let read = self.picture_files_read();
                let Ok(crop) = crops.try_recv() else {
                    if read {
                        // Every file is read and what its reader sent is
                        // taken.
                        self.crops = None;
                    }
                    break;
                };
                uploaded += self.put_crop(queue, texture, crop);
            }
            while uploaded < UPLOAD_BYTES_PER_FRAME && started.elapsed() < UPLOAD_TIME_PER_FRAME {
                let Some(loaded) = self.loader.as_mut().and_then(HdLoader::take) else {
                    break;
                };
                match loaded.rgba {
                    Some(levels) => {
                        uploaded += levels.len();
                        self.put_prepared(queue, texture, loaded.key as usize, &levels);
                    }
                    None => self.put_art(queue, texture, loaded.key as usize, None),
                }
                self.generation += 1;
            }
            if on && self.asked < self.pictures.len() {
                if super::hd_art::read_at_once() {
                    for index in self.asked..self.pictures.len() {
                        // RA2 HD fork, phase 1: its declared art is on it.
                        if self.has_art(index) {
                            continue;
                        }
                        let (path, size, _) = self.art_path(index);
                        let art = super::hd_loader::read_picture(&path, size);
                        self.put_art(queue, texture, index, art.as_deref());
                        self.generation += 1;
                    }
                    self.asked = self.pictures.len();
                } else {
                    // RA2 HD fork: the readers' requests (`request_art`).
                    self.request_art(MAX_IN_FLIGHT);
                }
            }
            // RA2 HD fork: a twin whose art was read while the match loaded
            // takes all of it before its first frame (`wait_for_art`).
            if made && self.early && !super::hd_art::read_at_once() {
                #[cfg(not(target_arch = "wasm32"))]
                self.wait_for_art(queue, texture);
            }
            if self.asked == self.pictures.len()
                // RA2 HD fork, phase 1: and every declared picture's crop.
                && self.crops.is_none()
                && self
                    .loader
                    .as_ref()
                    .is_none_or(|loader| loader.in_flight() == 0)
            {
                // Every picture's art is in: the 1x copy and the readers go,
                // and the page draws the twin.
                self.rgba = Vec::new();
                self.loader = None;
                self.complete = true;
            }
        }
        let binding = self.binding.as_ref().filter(|_| self.complete);
        self.swap.set(slot, binding, on);
    }
}

/// RA2 HD fork, phase 1: a twin's index plane texture of `size` texels.
fn create_index_texture(device: &wgpu::Device, label: &str, size: [u32; 2]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Uint,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        texture_binding_view_dimension: None,
        view_formats: &[],
    })
}

/// A `size` index plane with every texel doubled on both axes.
fn double_plane(plane: &[u8], [width, height]: [u32; 2]) -> Vec<u8> {
    let (w2, h2) = (width as usize * 2, height as usize * 2);
    let mut doubled = vec![0u8; w2 * h2];
    for y in 0..h2 {
        let row = (y / 2) * width as usize;
        for x in 0..w2 {
            doubled[y * w2 + x] = plane[row + x / 2];
        }
    }
    doubled
}

/// The crops of one picture file's sprites at the twin's scale (2 texels a
/// game pixel), tinted for `debug` and with their level 1, one for each
/// sprite: empty for a sprite that has none, and for all of them when the
/// file cannot be read again (logged).
fn read_picture_job(job: &PictureJob, debug: [u8; 3]) -> Vec<PictureCrop> {
    let wanted: Vec<_> = job
        .sprites
        .iter()
        .map(|&(_, frame, origin, size)| (frame, origin, size))
        .collect();
    let mut crops = match super::picture_atlas::hd_frame_crops(&job.source, &wanted) {
        Ok(crops) => crops,
        Err(error) => {
            log::warn!("HD art: a declared picture cannot be read again for the twin: {error}");
            Vec::new()
        }
    };
    crops.resize_with(job.sprites.len(), || None);
    job.sprites
        .iter()
        .zip(crops)
        .map(|(&(index, _, _, size), crop)| {
            let twin_size = size.map(|side| side * 2);
            let bytes = (twin_size[0] * twin_size[1] * 4) as usize;
            let crop = crop.and_then(twin_scale).filter(|(rgba, _)| rgba.len() == bytes);
            let crop = crop.map(|(mut rgba, plane)| {
                for texel in rgba.chunks_exact_mut(4) {
                    if texel[3] != 0 {
                        let rgb = super::hd_art::debug_tint([texel[0], texel[1], texel[2]], debug);
                        texel[..3].copy_from_slice(&rgb);
                    }
                }
                (with_half_level(rgba, twin_size), plane)
            });
            (index, crop)
        })
        .collect()
}

/// `sprite` at 2 texels a game pixel: as it is at that scale, averaged in
/// blocks from a higher one (premultiplied colour; a block's index is its
/// most common drawn one, or a hole when less than half covered), each texel
/// repeated from a lower one.
fn twin_scale(sprite: PageSprite) -> Option<(Vec<u8>, Vec<u8>)> {
    const TWIN: u32 = 2;
    let scale = sprite.scale;
    let [w, h] = sprite.texel_size;
    if scale == 0 || [w, h] != sprite.size.map(|side| side * scale) {
        return None;
    }
    if scale == TWIN {
        return Some((sprite.rgba, sprite.indices));
    }
    let out = sprite.size.map(|side| side * TWIN);
    let mut rgba = vec![0u8; (out[0] * out[1] * 4) as usize];
    let mut plane = vec![0u8; (out[0] * out[1]) as usize];
    if scale < TWIN {
        for y in 0..out[1] {
            for x in 0..out[0] {
                let from = ((y * scale / TWIN) * w + x * scale / TWIN) as usize;
                let at = (y * out[0] + x) as usize;
                rgba[at * 4..at * 4 + 4].copy_from_slice(&sprite.rgba[from * 4..from * 4 + 4]);
                plane[at] = sprite.indices[from];
            }
        }
        return Some((rgba, plane));
    }
    if scale % TWIN != 0 {
        return None;
    }
    let block = scale / TWIN;
    let count = block * block;
    for y in 0..out[1] {
        for x in 0..out[0] {
            let mut sum = [0u32; 4];
            let mut votes: [(u8, u32); 4] = [(0, 0); 4];
            for by in 0..block {
                for bx in 0..block {
                    let from = ((y * block + by) * w + x * block + bx) as usize;
                    for c in 0..4 {
                        sum[c] += u32::from(sprite.rgba[from * 4 + c]);
                    }
                    let index = sprite.indices[from];
                    if index != 0 {
                        if let Some(vote) =
                            votes.iter_mut().find(|vote| vote.1 > 0 && vote.0 == index)
                        {
                            vote.1 += 1;
                        } else if let Some(vote) = votes.iter_mut().find(|vote| vote.1 == 0) {
                            *vote = (index, 1);
                        }
                    }
                }
            }
            let at = (y * out[0] + x) as usize;
            for c in 0..4 {
                rgba[at * 4 + c] = ((sum[c] + count / 2) / count) as u8;
            }
            if rgba[at * 4 + 3] >= 128 {
                plane[at] = votes
                    .iter()
                    .max_by_key(|vote| vote.1)
                    .map_or(0, |vote| vote.0);
            } else {
                rgba[at * 4..at * 4 + 4].fill(0);
            }
        }
    }
    Some((rgba, plane))
}

#[cfg(all(test, tests_render_a_r))]
mod tests {
    use super::*;

    /// A manifest line names the `.srgba` hash and the sprite's origin; a hash
    /// already there, or twice in one dump, gets no second line.
    #[test]
    fn manifest_lines_name_each_hash_once() {
        let source = |file: &str| SpriteSource {
            file: file.to_owned(),
            frame: 7,
            palette: "isolun.pal",
        };
        let (a, b) = (source("a.shp"), source("b.shp"));
        let row = |source| ManifestRow {
            width: 1,
            height: 1,
            rgba: &[1, 2, 3, 4],
            source,
            category: "rubble",
        };
        let mut out = String::new();
        let added = manifest_lines("", "LUNAR", [row(&a), row(&b)], &mut out);
        assert_eq!(added, 1);
        assert_eq!(
            out,
            "d7b87d53beb41a45\ta.shp\t7\tisolun.pal\trubble\tLUNAR\n"
        );
        let existing = format!("{MANIFEST_HEADER}\n{out}");
        let mut again = String::new();
        assert_eq!(manifest_lines(&existing, "LUNAR", [row(&a)], &mut again), 0);
        assert!(again.is_empty());
    }

    /// A tile without art doubles into its twin with its own coverage; with
    /// art, the art's colour shows where the tile covers, and nowhere else.
    #[test]
    fn twin_pictures_keep_the_1x_coverage() {
        let native = [10, 20, 30, 255, 0, 0, 0, 0];
        let doubled = compose_rgba_twin(&native, [2, 1], None, [255, 0, 255]);
        assert_eq!(&doubled[..4], &[10, 20, 30, 255]);
        assert_eq!(&doubled[2 * 4..3 * 4], &[0; 4]);
        let art = [[90, 80, 70, 255]; 8].concat();
        let with_art = compose_rgba_twin(&native, [2, 1], Some(&art), [255, 0, 255]);
        if !crate::render::hd_switch::env_override().is_some_and(|(_, debug)| debug) {
            assert_eq!(&with_art[4..8], &[90, 80, 70, 255]);
        }
        assert_eq!(&with_art[3 * 4..4 * 4], &[0; 4]);
    }
}
