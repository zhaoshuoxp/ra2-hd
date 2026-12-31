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
//! A picture in the pack's `objects` folder goes before the one in `terrain`.
//! On the overlay and bridge atlases it cuts itself out by its own alpha
//! (`source_cover` in `sprite_source.wgsl`), so its outline need not be the
//! 1x picture's; and with such a folder the twins also draw zoomed out.
//! `VERA20K_HD_DUMP_TERRAIN=<folder>` writes `<hash>.rgba` (u16 width,
//! u16 height, RGBA) for every tile of the loaded theater the pack lacks, for
//! an offline upscaler.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use super::atlas_mips::SrgbTables;
use super::hd_art::{TwinSwap, compose_rgba_twin};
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
/// when its picture could be read, its premultiplied RGBA level after level
/// ([`chain_levels`]) and its index plane.
type PictureCrop = (usize, Option<(Vec<u8>, Vec<u8>)>);

/// Reader threads for the declared pictures' art.
#[cfg(not(target_arch = "wasm32"))]
const PICTURE_WORKERS: usize = 3;

/// Pictures asked of the pack readers (`render::hd_loader`) and not yet
/// back: the whole map's ground arrives over a few frames instead of
/// stalling one. A phone holds fewer read pictures at once.
#[cfg(not(any(target_os = "android", target_os = "horizon")))]
const MAX_IN_FLIGHT: usize = 512;
#[cfg(any(target_os = "android", target_os = "horizon"))]
const MAX_IN_FLIGHT: usize = 64;

/// RGBA bytes of finished pictures put on the twin in one frame, so a burst
/// of arrivals spreads over a few frames.
const UPLOAD_BYTES_PER_FRAME: usize = 16 << 20;

/// Render-thread time a twin spends putting finished pictures up in one
/// frame: past it the rest wait for the next frame, so the arrivals never
/// stretch a frame (the readers already composed them, `twin_chain`).
const UPLOAD_TIME_PER_FRAME: Duration = Duration::from_millis(3);

/// Levels a twin has at most, 2x, 1x and down to an eighth: as far out as
/// [`FAR_MIN_ZOOM`] reads. Fewer on a page that has fewer itself, as its
/// pictures stand closer.
const MAX_LEVELS: u32 = 5;

/// The camera zoom down to which a page with pictures of the pack's `objects`
/// folder draws its twin, as far as the pack's ground shows
/// (`hd_ground::MIN_ZOOM`); without them only from 100% in.
pub const FAR_MIN_ZOOM: f32 = super::hd_ground::MIN_ZOOM;

/// The size of level `level` of a twin of `size` texels.
fn level_size(size: [u32; 2], level: u32) -> [u32; 2] {
    size.map(|side| side.div_ceil(1 << level))
}

/// Four premultiplied texels averaged as light, as the 1x page's own levels
/// are (`atlas_mips`): averaged as they are encoded, thin bright lines such as
/// road paint would fade zoomed out.
fn average_light(four: [[u8; 4]; 4], srgb: &SrgbTables) -> [u8; 4] {
    let cover: u32 = four.iter().map(|texel| u32::from(texel[3])).sum();
    if cover == 0 {
        return [0; 4];
    }
    let alpha = (cover + 2) / 4;
    let colour = |channel: usize| {
        let shown = four.iter().filter(|texel| texel[3] > 0);
        let light: f32 = shown
            .map(|texel| {
                let whole = u32::from(texel[channel]) * 255 / u32::from(texel[3]);
                srgb.decode[whole.min(255) as usize] * f32::from(texel[3])
            })
            .sum();
        let encoded = u32::from(srgb.encode_u8(light / cover as f32));
        ((encoded * alpha + 127) / 255) as u8
    };
    [colour(0), colour(1), colour(2), alpha as u8]
}

/// A picture's twin texels, premultiplied, level after level: `art` (2x), by
/// its own alpha when `own`, else by the 1x picture's (`compose_rgba_twin`).
/// Each level averages the one before, a missing row or column as clear: the
/// 1x one plainly, the smaller ones as light ([`average_light`]).
fn twin_chain(
    native: &[u8],
    size: [u32; 2],
    art: Option<&[u8]>,
    own: bool,
    debug: [u8; 3],
    levels: u32,
    srgb: &SrgbTables,
) -> Vec<u8> {
    let full = size.map(|side| side * 2);
    let twin = match art.filter(|art| own && art.len() == (full[0] * full[1] * 4) as usize) {
        Some(art) => art
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|&[r, g, b, alpha]| {
                let lit = |c: u8| ((u32::from(c) * u32::from(alpha) + 127) / 255) as u8;
                let [r, g, b] = super::hd_art::debug_tint([r, g, b], debug).map(lit);
                [r, g, b, alpha]
            })
            .collect(),
        None => compose_rgba_twin(native, size, art, debug),
    };
    chain_levels(twin, full, levels, srgb)
}

/// `chain`, `full` premultiplied texels, with the smaller levels after it up
/// to `levels` in all ([`twin_chain`]).
fn chain_levels(mut chain: Vec<u8>, full: [u32; 2], levels: u32, srgb: &SrgbTables) -> Vec<u8> {
    let mut start = 0;
    for level in 1..levels {
        let [from_w, from_h] = level_size(full, level - 1).map(|side| side as usize);
        let [w, h] = level_size(full, level).map(|side| side as usize);
        let end = chain.len();
        for y in 0..h {
            for x in 0..w {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                    let (x, y) = (2 * x + dx, 2 * y + dy);
                    if x < from_w && y < from_h {
                        let at = start + (y * from_w + x) * 4;
                        [chain[at], chain[at + 1], chain[at + 2], chain[at + 3]]
                    } else {
                        [0; 4]
                    }
                });
                chain.extend(if level == 1 {
                    [0, 1, 2, 3].map(|channel| {
                        let sum: u32 = four.iter().map(|texel| u32::from(texel[channel])).sum();
                        ((sum + 2) / 4) as u8
                    })
                } else {
                    average_light(four, srgb)
                });
            }
        }
        start = end;
    }
    chain
}

/// FNV-1a 64 of a tile: width and height (u16 little-endian), then its RGBA.
pub fn tile_hash(width: u32, height: u32, rgba: &[u8]) -> u64 {
    super::hd_art::frame_hash(width, height, rgba)
}

/// The names in the pack's `objects` folder, read once for a page: whether a
/// picture is there decides how it is cut out, before a reader opens it.
fn object_names(dir: &std::path::Path) -> std::collections::HashSet<u64> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Default::default();
    };
    entries
        .filter_map(|entry| {
            let name = entry.ok()?.file_name();
            u64::from_str_radix(name.to_str()?.split('.').next()?, 16).ok()
        })
        .collect()
}

/// The pack's terrain folder (`hd_art::pack_dir`).
fn pack_dir() -> Option<PathBuf> {
    super::hd_art::pack_subdir("terrain")
}

/// Whether the pack has pictures for a twin: a `terrain` or an `objects`
/// folder.
fn has_pictures() -> bool {
    ["terrain", "objects"]
        .into_iter()
        .filter_map(super::hd_art::pack_subdir)
        // RA2 HD fork (topic 50): packed HD art folders.
        .any(|dir| crate::assets::ra2hd_packed_files::is_dir(&dir))
}

/// Whether a 2x terrain/overlay HD twin (`RgbaTwin`) can be created and bound
/// on `device`: requires an installed HD pack with pictures for one and a
/// non-WebGL2 device (`hd_art::twins_on` is always false on WebGL2 fallback).
pub fn twin_available(device: &wgpu::Device) -> bool {
    !super::gpu::webgl_fallback(device) && super::hd_art::pack_available() && has_pictures()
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
    let pack = ["terrain", "objects"].map(super::hd_art::pack_subdir);
    let _ = std::fs::create_dir_all(&dump);
    let mut written = 0;
    for (width, height, rgba) in pictures {
        if width == 0 || height == 0 || rgba.len() != (width * height * 4) as usize {
            continue;
        }
        let name = format!("{:016x}", tile_hash(width, height, rgba));
        let in_folder = |folder: &PathBuf| {
            super::hd_loader::resolve(&folder.join(format!("{name}.png"))).is_some()
        };
        if pack.iter().flatten().any(in_folder) {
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
    /// The palette file the sprite was decoded with; a TerrainType ART
    /// `Palette=` supplies a name that is not known at compile time.
    pub palette: String,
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
    /// The pack's `objects` folder and the pictures in it.
    objects: (PathBuf, std::collections::HashSet<u64>),
    /// Whether a picture of that folder cuts itself out by its own alpha.
    own_cover: bool,
    levels: u32,
    srgb: std::sync::Arc<SrgbTables>,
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
    /// None when the pack has none for it. `own_cover`: pictures of the pack's
    /// `objects` folder bring their own outline. `mip_levels`: how many levels
    /// the page's own places are aligned for (`atlas_mips`).
    ///
    /// RA2 HD fork, phase 1: `indices` is the page's index plane, when it
    /// has one, and `arts` each picture's declared art (empty for none): a
    /// page with declared art has a twin without a pack.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        label: &'static str,
        rgba: Vec<u8>,
        size: [u32; 2],
        pictures: Vec<([u32; 2], [u32; 2])>,
        debug: [u8; 3],
        own_cover: bool,
        mip_levels: u32,
        indices: Option<Vec<u8>>,
        arts: Vec<Option<PictureArt>>,
    ) -> Option<Self> {
        let dir = pack_dir().filter(|_| has_pictures());
        if dir.is_none() && arts.iter().all(Option::is_none) {
            return None;
        }
        let objects_dir = super::hd_art::pack_subdir("objects").unwrap_or_default();
        let objects = object_names(&objects_dir);
        let indices = indices.filter(|plane| plane.len() == (size[0] * size[1]) as usize);
        // The page's levels and the 2x one before them; zoomed out, only a
        // page with `objects` pictures draws its twin (`draws`).
        let deepest = if own_cover && !objects.is_empty() { MAX_LEVELS } else { 2 };
        if rgba.len() != (size[0] * size[1] * 4) as usize {
            return None;
        }
        let mut twin = Self {
            dir,
            objects: (objects_dir, objects),
            own_cover,
            levels: (mip_levels + 1).min(deepest),
            srgb: std::sync::Arc::new(SrgbTables::new()),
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
    /// composed with its levels on its reader ([`twin_chain`]), until `limit` are in flight or every picture has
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
            let (path, size, native, own) = self.art_path(index);
            let (native_size, debug, levels) = (self.pictures[index].1, self.debug, self.levels);
            let srgb = std::sync::Arc::clone(&self.srgb);
            self.loader
                .get_or_insert_with(|| HdLoader::new("HD terrain reader"))
                .request_prepared(
                    index as u64,
                    path,
                    size,
                    Box::new(move |art| {
                        let art = Some(art.as_slice());
                        twin_chain(&native, native_size, art, own, debug, levels, &srgb)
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
            for crop in read_picture_job(job, self.debug, self.levels, &self.srgb) {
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
            let (debug, levels) = (self.debug, self.levels);
            for worker in 0..PICTURE_WORKERS {
                let queue_of_jobs = Arc::clone(&queue_of_jobs);
                let sender = sender.clone();
                let left = Arc::clone(&self.jobs_left);
                let srgb = Arc::clone(&self.srgb);
                let _ = std::thread::Builder::new()
                    .name(format!("HD picture reader {worker}"))
                    .spawn(move || {
                        loop {
                            let Some(job) =
                                queue_of_jobs.lock().ok().and_then(|mut jobs| jobs.pop())
                            else {
                                return;
                            };
                            for crop in read_picture_job(&job, debug, levels, &srgb) {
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

    /// Put a declared picture's crop (composed with its levels on its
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
        let texels = (size[0] * size[1]) as usize;
        let crop = crop.filter(|(chain, plane)| chain.len() >= texels * 4 && plane.len() == texels);
        let bytes = match crop {
            Some((chain, plane)) => {
                self.put_chain(queue, texture, index, &chain);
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
                chain.len()
            }
            None => {
                self.put_doubled(queue, texture, index);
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
                Some(chain) => self.put_chain(queue, texture, loaded.key as usize, &chain),
                None => self.put_doubled(queue, texture, loaded.key as usize),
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

    /// Where picture `index`'s art is in the pack, its size there, the
    /// picture's own 1x RGBA, and whether the art cuts itself out.
    fn art_path(&self, index: usize) -> (PathBuf, [u32; 2], Vec<u8>, bool) {
        let (origin, size) = self.pictures[index];
        let native = self.picture(origin, size);
        let hash = tile_hash(size[0], size[1], &native);
        let (objects, names) = &self.objects;
        let object = names.contains(&hash);
        let name = format!("{hash:016x}.png");
        let dir = if object { Some(objects) } else { self.dir.as_ref() };
        (
            dir.map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name)),
            size.map(|v| v * 2),
            native,
            object && self.own_cover,
        )
    }

    /// Put `chain`, picture `index`'s texels (`twin_chain`), on the twin.
    fn put_chain(&self, queue: &wgpu::Queue, texture: &wgpu::Texture, index: usize, chain: &[u8]) {
        let Some(&(origin, size)) = self.pictures.get(index) else {
            return;
        };
        let mut start = 0;
        for level in 0..self.levels {
            // Shadow stencils stand closer than the deeper levels' texels
            // (`atlas_mips::AtlasLayoutOptions::needs_mips`): they read the
            // first two only (`cover_texel` in `sprite_source.wgsl`).
            if origin.iter().any(|at| (at * 2) % (1 << level) != 0) {
                return;
            }
            let [width, height] = level_size(size.map(|side| side * 2), level);
            let end = start + (width * height * 4) as usize;
            let Some(texels) = chain.get(start..end).filter(|texels| !texels.is_empty()) else {
                return;
            };
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: level,
                    origin: wgpu::Origin3d {
                        x: (origin[0] * 2) >> level,
                        y: (origin[1] * 2) >> level,
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                texels,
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
            start = end;
        }
    }

    /// Put picture `index`'s 1x pixels doubled on the twin.
    fn put_doubled(&self, queue: &wgpu::Queue, texture: &wgpu::Texture, index: usize) {
        let (origin, size) = self.pictures[index];
        let native = self.picture(origin, size);
        let (debug, levels, srgb) = (self.debug, self.levels, &self.srgb);
        let chain = twin_chain(&native, size, None, false, debug, levels, srgb);
        self.put_chain(queue, texture, index, &chain);
    }

    /// Whether the twin has pictures that cut themselves out by their own
    /// alpha (`source_cover` in `sprite_source.wgsl`).
    pub fn own_cover(&self) -> bool {
        self.own_cover && !self.objects.1.is_empty()
    }

    /// Whether the page draws its twin: `on` from 100% in, `far` further out
    /// (down to [`FAR_MIN_ZOOM`]) when the pack has an `objects` folder.
    pub fn draws(&self, on: bool, far: bool) -> bool {
        on || (far && !self.objects.1.is_empty())
    }

    /// A number that changes whenever the twin's texels change under its
    /// binding. The page binds the twin only once every picture is on it
    /// ([`Self::bind`]), so until then nothing drawn changes: 0.
    pub fn generation(&self) -> u64 {
        if self.complete { self.generation } else { 0 }
    }

    /// Put the twin's binding (`make` makes it from the twin's view) in
    /// `slot` when `on`, making the twin first and reading more of its art;
    /// otherwise the 1x binding back. Returns whether the twin's is in.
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
    ) -> bool {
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
                // No level's size may pass the page's own: a small page
                // has fewer.
                self.levels = self.levels.min(size[0].min(size[1]).ilog2() + 1);
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    texture_binding_view_dimension: None,
                    label: Some(self.label),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: self.levels,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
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
                            self.put_doubled(queue, &texture, index);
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
                    Some(chain) => {
                        uploaded += chain.len();
                        self.put_chain(queue, texture, loaded.key as usize, &chain);
                    }
                    None => self.put_doubled(queue, texture, loaded.key as usize),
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
                        let (path, size, native, own) = self.art_path(index);
                        let art = super::hd_loader::read_picture(&path, size);
                        let size = self.pictures[index].1;
                        let (debug, levels, srgb) = (self.debug, self.levels, &self.srgb);
                        let art = art.as_deref();
                        let chain = twin_chain(&native, size, art, own, debug, levels, srgb);
                        self.put_chain(queue, texture, index, &chain);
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
        on && binding.is_some()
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
/// game pixel), tinted for `debug` and with their smaller levels, one for each
/// sprite: empty for a sprite that has none, and for all of them when the
/// file cannot be read again (logged).
fn read_picture_job(
    job: &PictureJob,
    debug: [u8; 3],
    levels: u32,
    srgb: &SrgbTables,
) -> Vec<PictureCrop> {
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
                (chain_levels(rgba, twin_size, levels, srgb), plane)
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
            palette: "isolun.pal".to_owned(),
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

    /// A picture that brings its own outline keeps it, whatever the 1x one
    /// covers; every level averages the one before, clear past its edge.
    #[test]
    fn an_object_picture_keeps_its_own_cover() {
        let native = [0u8; 3 * 4];
        let mut art = [[200, 100, 50, 255]; 12].concat();
        art[3] = 0;
        let srgb = SrgbTables::new();
        let chain = twin_chain(&native, [3, 1], Some(&art), true, [255, 0, 255], 3, &srgb);
        assert_eq!(chain.len(), (6 * 2 + 3 + 2) * 4);
        assert_eq!(chain[3], 0);
        assert_eq!(chain[7], 255);
        assert_eq!(chain[12 * 4 + 3], 191);
        assert_eq!(chain[13 * 4 + 3], 255);
        // The last texel of the last level covers one of four texels.
        assert_eq!(chain[16 * 4 + 3], 64);
        let cut = twin_chain(&native, [3, 1], Some(&art), false, [255, 0, 255], 1, &srgb);
        assert!(cut.iter().all(|&byte| byte == 0));
    }

    /// Zoomed out, black and white lines average to half their light, as on
    /// the 1x page, whatever part of them is clear.
    #[test]
    fn the_smaller_levels_average_light() {
        let srgb = SrgbTables::new();
        let line = |x: usize| [[0; 3], [255; 3]][x / 2 % 2];
        let art: Vec<u8> = (0..8 * 4)
            .flat_map(|at| {
                let ([r, g, b], alpha) = (line(at % 8), if at / 8 < 2 { 255 } else { 0 });
                [r, g, b, alpha]
            })
            .collect();
        let chain = twin_chain(&[0; 4 * 2 * 4], [4, 2], Some(&art), true, [0; 3], 3, &srgb);
        let [one, two] = [8 * 4 * 4, (8 * 4 + 4 * 2) * 4];
        assert_eq!(chain[one..one + 8], [0, 0, 0, 255, 255, 255, 255, 255]);
        // Half the light is 188 encoded; half covered, premultiplied, 94.
        assert_eq!(chain[two..two + 4], [94, 94, 94, 128]);
        assert_eq!(chain.len(), two + 2 * 4);
    }

    /// On a twin whose pictures bring their own outline they cut themselves
    /// out by it, also where the 1x page is clear; on any other the 1x page
    /// still cuts them (`BatchRenderer::create_twin_binding`). So do trees,
    /// which a pass of their own draws, and what is drawn behind one later, its
    /// shadow, stays off all of it.
    #[test]
    #[ignore = "requires a GPU adapter"]
    fn gpu_a_twin_cuts_by_its_own_outline_only_where_its_pictures_bring_one() {
        use crate::render::batch::{BatchRenderer, BatchTexture};
        use crate::render::tactical_draw_plan::RenderZPolicy;
        use crate::render::terrain_draw::{
            DestinationEditCommand, TerrainDrawRenderer, TerrainPiece,
        };
        use crate::render::terrain_draw_gpu_tests::{Gpu, camera, clear, extent, sprite};
        use wgpu::util::DeviceExt;

        const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8UnormSrgb;
        const SIDE: u32 = 8;
        let gpu = Gpu::new();
        let batch = BatchRenderer::new_with_device(&gpu.device, &gpu.queue, FORMAT);
        batch.write_camera(&gpu.queue, camera([SIDE; 2]));
        let plane = |side: u32, format, bytes: &[u8]| {
            let descriptor = wgpu::TextureDescriptor {
                texture_binding_view_dimension: None,
                label: Some("Twin outline test plane"),
                size: extent([side; 2]),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            };
            let order = wgpu::util::TextureDataOrder::LayerMajor;
            gpu.device
                .create_texture_with_data(&gpu.queue, &descriptor, order, bytes)
                .create_view(&Default::default())
        };
        // All black: the 1x page covers the left half, the art the upper one.
        let indices: Vec<u8> = (0..SIDE * SIDE)
            .map(|at| u8::from(at % SIDE < SIDE / 2))
            .collect();
        let native: Vec<u8> = indices.iter().flat_map(|i| [0, 0, 0, i * 255]).collect();
        let art: Vec<u8> = (0..4 * SIDE * SIDE)
            .flat_map(|at| [0, 0, 0, if at < 2 * SIDE * SIDE { 255 } else { 0 }])
            .collect();
        let indices = plane(SIDE, wgpu::TextureFormat::R8Uint, &indices);
        let color = gpu.target([SIDE; 2], FORMAT);
        let depth = gpu.target([SIDE; 2], wgpu::TextureFormat::Depth32Float);
        let views = [&color, &depth].map(|target| target.create_view(&Default::default()));
        let mut trees = TerrainDrawRenderer::new(&gpu.device, &gpu.queue, FORMAT, &batch);
        trees.prepare(&gpu.device, &color, &views[1], batch.camera_uniform());
        let instances = [-8.0, -2.0].map(|z| sprite([0.0; 2], [SIDE as f32; 2], z));
        let buffer = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Twin outline test instances"),
                contents: bytemuck::cast_slice(&instances),
                usage: wgpu::BufferUsages::VERTEX,
            });
        for (own, tree) in [(false, false), (true, false), (false, true), (true, true)] {
            let srgb = SrgbTables::new();
            let twin = twin_chain(&native, [SIDE; 2], Some(&art), own, [0; 3], 1, &srgb);
            let picture = plane(2 * SIDE, wgpu::TextureFormat::Rgba8Unorm, &twin);
            let page = BatchTexture {
                bind_group: batch.create_twin_binding(&gpu.device, &picture, &indices, own),
                view: picture.clone(),
                source_indices: indices.clone(),
                width: SIDE,
                height: SIDE,
                own_cover: own,
            };
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            let white = wgpu::LoadOp::Clear(wgpu::Color::WHITE);
            clear(&mut encoder, &views[0], &views[1], 65535, white);
            if tree {
                let piece = |index, piece| DestinationEditCommand {
                    index,
                    piece,
                    render_z: RenderZPolicy::ReadWrite,
                    atlas_slot: 0,
                };
                let commands = [piece(0, TerrainPiece::Body), piece(1, TerrainPiece::Shadow)];
                trees.draw_span(
                    &mut encoder,
                    &views[0],
                    &views[1],
                    &batch,
                    |_| Some(&page),
                    &buffer,
                    &instances,
                    commands,
                    [0, 0, SIDE, SIDE],
                );
            } else {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Twin outline test"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &views[0],
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &views[1],
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                let shape = batch.default_zshape_bind_group();
                batch.draw_zsprite_range(&mut pass, &page, shape, &buffer, 0, 1, true);
            }
            let reads = [gpu.read(&mut encoder, &color)];
            let pixels = gpu.finish(encoder, &reads, [SIDE; 2]).remove(0);
            for (at, pixel) in pixels.chunks_exact(4).enumerate() {
                let (x, y) = (at as u32 % SIDE, at as u32 / SIDE);
                let drawn = if own { y } else { x } < SIDE / 2;
                let expected = if drawn { 0 } else { 255 };
                let what = format!("own outline {own}, tree {tree}, pixel {x},{y}");
                assert_eq!(pixel[..3], [expected; 3], "{what}");
            }
        }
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
