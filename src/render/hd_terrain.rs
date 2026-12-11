//! VERA's HD art terrain: 2x upscaled theater tiles, overlays, smudges and
//! terrain objects, sampled by the tile and overlay blitters while the camera
//! zooms in.
//!
//! VERA-only presentation extension, part of HD art (`[VERA] HdArt=`,
//! `render::hd_switch`, off by default), experimental
//! (`docs/en/zoom-one-pass.md`, phase 2). The tile atlas and the overlay atlas
//! each keep an [`RgbaTwin`]: a copy of their page at twice the resolution in
//! the same layout, each picture the pack's where it has one and the 1x one
//! doubled where not, with the 1x picture's coverage. While the camera zooms
//! in with HD art on (`render::hd_art::bind_hd_twins`), the atlas binds the
//! twin in place of its page, and the same draws read it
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

use super::hd_art::{TwinSwap, compose_rgba_twin, create_twin_texture, write_twin};
use super::hd_loader::HdLoader;
use super::picture_atlas::{HdSource, PageSprite};

/// RA2 HD fork, phase 1: where an overlay atlas sprite drawn from a declared
/// picture (`Picture=`: trees, ore, gems, walls, low bridges, smudges) finds
/// its art at the picture's own resolution: the picture, the frame, and the
/// sprite's drawn rectangle on the canvas in game pixels. The twin takes that
/// art, with its own coverage, in place of a pack picture
/// ([`RgbaTwin::new`]).
#[derive(Clone)]
pub(crate) struct PictureArt {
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

/// A sprite's art at the twin's scale: its index in the twin's pictures,
/// premultiplied RGBA and index plane.
type PictureCrop = (usize, Vec<u8>, Vec<u8>);

/// Reader threads for the declared pictures' art.
#[cfg(not(target_arch = "wasm32"))]
const PICTURE_WORKERS: usize = 3;

/// Pictures asked of the pack readers (`render::hd_loader`) and not yet
/// back: the whole map's ground arrives over a few frames instead of
/// stalling one.
const MAX_IN_FLIGHT: usize = 512;

/// RGBA bytes of finished pictures put on the twin in one frame, so a burst
/// of arrivals spreads over a few frames.
const UPLOAD_BYTES_PER_FRAME: usize = 16 << 20;

/// FNV-1a 64 of a tile: width and height (u16 little-endian), then its RGBA.
pub(crate) fn tile_hash(width: u32, height: u32, rgba: &[u8]) -> u64 {
    super::hd_art::frame_hash(width, height, rgba)
}

/// The pack's terrain folder (`hd_art::pack_dir`).
fn pack_dir() -> Option<PathBuf> {
    super::hd_art::pack_subdir("terrain")
}

/// Write every tile of `images` the pack lacks as `<hash>.rgba` into the
/// `VERA20K_HD_DUMP_TERRAIN` folder. Nothing when it is unset.
pub(crate) fn dump_tiles<'a>(images: impl IntoIterator<Item = &'a crate::map::theater::TileImage>) {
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
pub(crate) fn dump_rgba<'a>(
    pictures: impl IntoIterator<Item = (u32, u32, &'a [u8])>,
    extension: &str,
) {
    let Some(dump) = std::env::var("VERA20K_HD_DUMP_TERRAIN")
        .ok()
        .map(PathBuf::from)
    else {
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
        if pack
            .as_ref()
            .is_some_and(|pack| pack.join(format!("{name}.png")).exists())
        {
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

/// VERA-only, experimental (`docs/en/zoom-one-pass.md`): an RGBA atlas page's
/// HD twin, the tile atlas's or the overlay atlas's. Made the first frame it
/// is asked for, from the 1x page (each picture doubled, nearest); then the
/// pack readers (`render::hd_loader`, at most [`MAX_IN_FLIGHT`] at a time)
/// read every picture's art, which takes its place on the twin when it is
/// back ([`UPLOAD_BYTES_PER_FRAME`] a frame). A twin the device cannot hold is
/// left out, and the page stays 1x.
pub(crate) struct RgbaTwin {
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
    /// The declared pictures' crops as their readers finish them.
    crops: Option<Receiver<PictureCrop>>,
    /// Picture files whose crops are still being read.
    jobs_left: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// RA2 HD fork: the declared pictures' readers have been started
    /// ([`Self::read_picture_art`], or early in [`Self::new`]).
    picture_readers: bool,
}

impl RgbaTwin {
    /// The twin of page `rgba` (`size`, encoded RGBA) holding `pictures`;
    /// None without the pack's terrain folder.
    ///
    /// RA2 HD fork, phase 1: `indices` is the page's index plane, when it
    /// has one, and `arts` each picture's declared art (empty for none): a
    /// page with declared art has a twin without a pack.
    pub(crate) fn new(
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
            swap: TwinSwap::default(),
            indices,
            index_texture: None,
            arts,
            crops: None,
            jobs_left: Default::default(),
            picture_readers: false,
        };
        // RA2 HD fork: with HD art on, the art is read from here on, while
        // the match goes on loading; the loading screen's end makes the twin
        // and waits for the rest (`hd_art::prepare_hd_twins`), so the
        // match's first frame shows HD ground at once.
        #[cfg(not(target_arch = "wasm32"))]
        if super::hd_art::switch_on() && !super::hd_art::read_at_once() {
            if twin.dir.is_none() {
                twin.asked = twin.pictures.len();
            }
            twin.request_art(usize::MAX);
            twin.start_picture_readers();
        }
        Some(twin)
    }

    /// RA2 HD fork: ask the pack readers for the next pictures' art, until
    /// `limit` are in flight or every picture has been asked for.
    fn request_art(&mut self, limit: usize) {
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
            let (path, size) = self.art_path(index);
            self.loader
                .get_or_insert_with(|| HdLoader::new("HD terrain reader"))
                .request(index as u64, path, size);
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
            for crop in read_picture_job(job) {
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
            self.jobs_left.store(jobs.len(), Ordering::Relaxed);
            let queue_of_jobs = Arc::new(Mutex::new(jobs));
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
                            for crop in read_picture_job(&job) {
                                if sender.send(crop).is_err() {
                                    return;
                                }
                            }
                            left.fetch_sub(1, Ordering::Relaxed);
                        }
                    });
            }
            self.crops = Some(receiver);
        }
    }

    /// Put a declared picture's crop on the twin and its index plane.
    fn put_crop(&mut self, queue: &wgpu::Queue, texture: &wgpu::Texture, crop: PictureCrop) {
        let (index, mut rgba, plane) = crop;
        let Some(&(origin, size)) = self.pictures.get(index) else {
            return;
        };
        let (origin, size) = (origin.map(|v| v * 2), size.map(|v| v * 2));
        if rgba.len() != (size[0] * size[1] * 4) as usize
            || plane.len() != (size[0] * size[1]) as usize
        {
            return;
        }
        for texel in rgba.chunks_exact_mut(4) {
            if texel[3] != 0 {
                let rgb = super::hd_art::debug_tint([texel[0], texel[1], texel[2]], self.debug);
                texel[..3].copy_from_slice(&rgb);
            }
        }
        write_twin(queue, texture, origin, size, &rgba);
        if let Some(index_texture) = &self.index_texture {
            super::atlas_growth::write_texels(queue, index_texture, origin, size, 1, &plane);
        }
        self.generation += 1;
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

    /// RA2 HD fork: when the twin is made, wait (up to
    /// `picture_stream::OPENING`) for every picture's art, from the pack
    /// readers and the declared pictures' readers alike. Read over the
    /// following frames, the match's first frames showed the 1x ground
    /// doubled and turned HD a moment later, the whole map at once (seen on
    /// Windows and on a busy Mac). With HD art on the twin is made at the
    /// loading screen's end (`hd_art::prepare_hd_twins`), its art read since
    /// the atlas was built, so the wait falls on the loading screen; else on
    /// the first frame that zooms in.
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
                    Ok(crop) => self.put_crop(queue, texture, crop),
                    // Every reader is done and what it sent is taken.
                    Err(RecvTimeoutError::Disconnected) => self.crops = None,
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
            if let Some(art) = loaded.rgba {
                self.put_art(queue, texture, loaded.key as usize, &art);
                self.generation += 1;
            }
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

    /// Where picture `index`'s art is in the pack, and its size there.
    fn art_path(&self, index: usize) -> (PathBuf, [u32; 2]) {
        let (origin, size) = self.pictures[index];
        let native = self.picture(origin, size);
        let hash = tile_hash(size[0], size[1], &native);
        let name = format!("{hash:016x}.png");
        (
            self.dir
                .as_ref()
                .map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name)),
            size.map(|v| v * 2),
        )
    }

    /// Put `art`, the pack's picture of picture `index`, on the twin.
    fn put_art(&self, queue: &wgpu::Queue, texture: &wgpu::Texture, index: usize, art: &[u8]) {
        let Some(&(origin, size)) = self.pictures.get(index) else {
            return;
        };
        let native = self.picture(origin, size);
        let texels = compose_rgba_twin(&native, size, Some(art), self.debug);
        write_twin(
            queue,
            texture,
            origin.map(|v| v * 2),
            size.map(|v| v * 2),
            &texels,
        );
    }

    /// A number that changes whenever the twin's texels change under its
    /// binding: the pack's art lands on it a few pictures a frame
    /// ([`Self::bind`]).
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Put the twin's binding (`make` makes it from the twin's view) in
    /// `slot` when `on`, making the twin first and reading more of its art;
    /// otherwise the 1x binding back.
    pub(crate) fn bind(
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
            made = true;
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
                self.indices = None;
            } else {
                let texture = create_twin_texture(device, self.label, size);
                for &(origin, size) in &self.pictures {
                    let native = self.picture(origin, size);
                    let texels = compose_rgba_twin(&native, size, None, self.debug);
                    write_twin(
                        queue,
                        &texture,
                        origin.map(|v| v * 2),
                        size.map(|v| v * 2),
                        &texels,
                    );
                }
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
                self.texture = Some(texture.clone());
                if self.dir.is_none() {
                    // No pack: only the declared pictures' art comes.
                    self.asked = self.pictures.len();
                }
                self.read_picture_art(queue, &texture);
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
        if let Some(texture) = self.texture.clone() {
            let mut uploaded = 0;
            while uploaded < UPLOAD_BYTES_PER_FRAME {
                let Some(crop) = self.crops.as_ref().and_then(|crops| crops.try_recv().ok()) else {
                    break;
                };
                uploaded += crop.1.len();
                self.put_crop(queue, &texture, crop);
            }
            while uploaded < UPLOAD_BYTES_PER_FRAME {
                let Some(loaded) = self.loader.as_mut().and_then(HdLoader::take) else {
                    break;
                };
                if let Some(art) = loaded.rgba {
                    uploaded += art.len();
                    self.put_art(queue, &texture, loaded.key as usize, &art);
                    self.generation += 1;
                }
            }
            if on && self.asked < self.pictures.len() {
                if super::hd_art::read_at_once() {
                    for index in self.asked..self.pictures.len() {
                        if self.has_art(index) {
                            continue;
                        }
                        let (path, size) = self.art_path(index);
                        if let Some(art) = super::hd_loader::read_picture(&path, size) {
                            self.put_art(queue, &texture, index, &art);
                            self.generation += 1;
                        }
                    }
                    self.asked = self.pictures.len();
                } else {
                    self.request_art(MAX_IN_FLIGHT);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if made && self.binding.is_some() && !super::hd_art::read_at_once() {
                self.wait_for_art(queue, &texture);
            }
            let crops_done = self.crops.is_none()
                || self.jobs_left.load(std::sync::atomic::Ordering::Relaxed) == 0;
            if crops_done && let Some(crops) = self.crops.take() {
                // The readers are done: what they sent is all queued.
                while let Ok(crop) = crops.try_recv() {
                    self.put_crop(queue, &texture, crop);
                }
            }
            if self.asked == self.pictures.len()
                && crops_done
                && self
                    .loader
                    .as_ref()
                    .is_none_or(|loader| loader.in_flight() == 0)
            {
                // Every picture's art is in: the 1x copy and the readers go.
                self.rgba = Vec::new();
                self.loader = None;
            }
        }
        self.swap.set(slot, self.binding.as_ref(), on);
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
/// game pixel); none when the file cannot be read again (logged).
fn read_picture_job(job: &PictureJob) -> Vec<PictureCrop> {
    let wanted: Vec<_> = job
        .sprites
        .iter()
        .map(|&(_, frame, origin, size)| (frame, origin, size))
        .collect();
    match super::picture_atlas::hd_frame_crops(&job.source, &wanted) {
        Ok(crops) => job
            .sprites
            .iter()
            .zip(crops)
            .filter_map(|(&(index, ..), crop)| {
                let (rgba, plane) = twin_scale(crop?)?;
                Some((index, rgba, plane))
            })
            .collect(),
        Err(error) => {
            log::warn!("HD art: a declared picture cannot be read again for the twin: {error}");
            Vec::new()
        }
    }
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
