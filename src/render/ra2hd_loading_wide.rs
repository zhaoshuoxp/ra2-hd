//! RA2 HD fork, phase 3 (tools/ra2hd/README.md, topic 36): a mission's
//! loading page across a wide window.
//!
//! A campaign loading page is 800x600: the title strip, the 800x520 mission
//! page and the progress bar. In a window wider than 4:3 the original game,
//! and VERA, leave black bars beside it. The RA2 HD Electron build
//! (`CampaignLoadingScreenApi.tsx`, `paintCampaignBackdrop`) paints the
//! mission's world map and grid across the whole width, the page's own art
//! in the middle, and stretches the title strip and the progress housing to
//! the window's edges, the housing keeping its 172-column ends.
//!
//! With the HD menus on, a mission page the HD pack has a wide band for
//! (`hd_art/pack/shell/<hash>.wide.png`, `<hash>` the page's own
//! `hd_art::frame_hash`, as its HD picture is named; made by
//! `phase3/tools/compose_loading_pages.py --wide`: the world and grid
//! alone, 520 logical rows high, the middle 800 columns being the page's)
//! draws that band beside the page in a wide window, and the title strip,
//! the bar and its fill stretch to the window's edges: the ends keep their
//! width ([`TITLE_CAP`], [`BAR_CAP`]), the middle grows, and the fill grows
//! with the middle of the bar it sits in. The text, the briefing and the
//! page stay where they were. A 4:3 window, the HD menus off or a page
//! without a band keep the page as it was. Presentation only.

use crate::render::batch::{BatchRenderer, BatchTexture, SpriteInstance};
use crate::render::gpu::GpuContext;
use crate::ui::shell::geom::RectPx;

/// The page's logical width and the band's logical height.
const PAGE: [f32; 2] = [800.0, 520.0];
/// The columns at each end of the title strip that do not stretch.
const TITLE_CAP: f32 = 16.0;
/// The columns at each end of the progress housing that do not stretch
/// (the Electron housing's `left = 172`).
const BAR_CAP: f32 = 172.0;

/// The wide band of one mission page.
pub(crate) struct WideLoading {
    texture: BatchTexture,
    /// The band's width in the page's logical pixels.
    logical_width: f32,
}

impl WideLoading {
    /// The band for the page piece `width` x `height` (`rgba`, 1x), when the
    /// HD menus are on, the window is wider than 4:3 and the pack has it.
    pub(crate) fn open(
        gpu: &GpuContext,
        batch: &BatchRenderer,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Option<Self> {
        let config = gpu.config();
        if !batch.hd_menus() || u64::from(config.width) * 3 <= u64::from(config.height) * 4 {
            return None;
        }
        let hash = crate::render::hd_art::frame_hash(width, height, rgba);
        let path =
            crate::render::hd_art::pack_subdir("shell")?.join(format!("{hash:016x}.wide.png"));
        if !crate::assets::ra2hd_packed_files::is_file(&path) {
            return None;
        }
        let started = crate::util::time::Instant::now();
        let image = crate::render::ra2hd_packed_image::open(&path).ok()?.into_rgba8();
        let (w, h) = image.dimensions();
        let logical_width = w as f32 * PAGE[1] / h.max(1) as f32;
        let limit = gpu.device().limits().max_texture_dimension_2d;
        if logical_width < PAGE[0] || w.max(h) > limit {
            log::warn!("{} is {w}x{h}; not a wide loading band", path.display());
            return None;
        }
        let (_, texture) = batch.create_updatable_texture(
            gpu.device(),
            gpu.queue(),
            image.as_raw(),
            w,
            h,
            wgpu::FilterMode::Linear,
        );
        log::info!(
            "Wide loading band {}, {w}x{h}, read in {:.0} ms",
            path.display(),
            started.elapsed().as_secs_f64() * 1000.0
        );
        Some(Self {
            texture,
            logical_width,
        })
    }

    /// The band's texture.
    pub(crate) fn texture(&self) -> &BatchTexture {
        &self.texture
    }

    /// The band beside the page drawn at `body` (window pixels), cut to the
    /// `window`'s columns.
    pub(crate) fn quads(&self, body: RectPx, window: RectPx, depth: f32) -> Vec<SpriteInstance> {
        let scale = body.w as f32 / PAGE[0];
        if scale <= 0.0 {
            return Vec::new();
        }
        let width = self.logical_width * scale;
        let left = body.x as f32 - (width - body.w as f32) / 2.0;
        let (from, to) = (
            left.max(window.x as f32),
            (left + width).min((window.x + window.w) as f32),
        );
        if to <= from {
            return Vec::new();
        }
        vec![SpriteInstance {
            position: [from, body.y as f32],
            size: [to - from, body.h as f32],
            uv_origin: [(from - left) / width, 0.0],
            uv_size: [(to - from) / width, 1.0],
            depth,
            tint: [1.0; 3],
            alpha: 1.0,
            ..Default::default()
        }]
    }
}

/// The stretch of one strip of the page: its page columns `page_x` and
/// `page_w` (window pixels), the window's `frame_x` and `frame_w`, and the
/// logical columns `cap` kept at each end.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stretch {
    page_x: f32,
    scale: f32,
    frame_x: f32,
    frame_w: f32,
    cap: f32,
}

impl Stretch {
    fn new(page: RectPx, window: RectPx, cap: f32) -> Option<Self> {
        let scale = page.w as f32 / PAGE[0];
        (scale > 0.0 && window.w > page.w).then_some(Self {
            page_x: page.x as f32,
            scale,
            frame_x: window.x as f32,
            frame_w: window.w as f32,
            cap,
        })
    }

    /// Where page column `x` (window pixels) lands.
    fn map(&self, x: f32) -> f32 {
        let at = (x - self.page_x) / self.scale;
        let wide = self.frame_w / self.scale;
        let logical = if at <= self.cap {
            at
        } else if at >= PAGE[0] - self.cap {
            wide - (PAGE[0] - at)
        } else {
            self.cap + (at - self.cap) * (wide - 2.0 * self.cap) / (PAGE[0] - 2.0 * self.cap)
        };
        self.frame_x + logical * self.scale
    }

    /// `quad` cut at the stretch's two seams, each piece moved and grown by
    /// [`Self::map`]; its texture columns stay as they were.
    fn apply(&self, quad: &SpriteInstance) -> Vec<SpriteInstance> {
        let [x, w] = [quad.position[0], quad.size[0]];
        if w <= 0.0 {
            return vec![*quad];
        }
        let seams = [
            self.page_x + self.cap * self.scale,
            self.page_x + (PAGE[0] - self.cap) * self.scale,
        ];
        let mut cuts = vec![x];
        cuts.extend(seams.into_iter().filter(|&seam| seam > x && seam < x + w));
        cuts.push(x + w);
        cuts.windows(2)
            .map(|span| {
                let (from, to) = (span[0], span[1]);
                let (left, right) = (self.map(from), self.map(to));
                SpriteInstance {
                    position: [left, quad.position[1]],
                    size: [right - left, quad.size[1]],
                    uv_origin: [
                        quad.uv_origin[0] + quad.uv_size[0] * (from - x) / w,
                        quad.uv_origin[1],
                    ],
                    uv_size: [quad.uv_size[0] * (to - from) / w, quad.uv_size[1]],
                    ..*quad
                }
            })
            .collect()
    }
}

/// Stretch the campaign chrome the loader just pushed from `at`: the title
/// strip, the page and the bar (`push_campaign_loading_chrome`'s order), the
/// title over `title` and the bar over `bar` (window pixels), across
/// `window`.
pub(crate) fn widen_chrome(
    instances: &mut Vec<SpriteInstance>,
    at: usize,
    [title, bar]: [RectPx; 2],
    window: RectPx,
) {
    let Some(pushed) = instances.get(at..at + 3).map(<[SpriteInstance]>::to_vec) else {
        return;
    };
    let (Some(title_stretch), Some(bar_stretch)) = (
        Stretch::new(title, window, TITLE_CAP),
        Stretch::new(bar, window, BAR_CAP),
    ) else {
        return;
    };
    instances.truncate(at);
    instances.extend(title_stretch.apply(&pushed[0]));
    instances.push(pushed[1]);
    instances.extend(bar_stretch.apply(&pushed[2]));
}

/// Stretch the progress quads pushed from `at` with the bar over `bar`.
pub(crate) fn widen_fill(
    instances: &mut Vec<SpriteInstance>,
    at: usize,
    bar: RectPx,
    window: RectPx,
) {
    let Some(stretch) = Stretch::new(bar, window, BAR_CAP) else {
        return;
    };
    let pushed = instances.split_off(at.min(instances.len()));
    instances.extend(pushed.iter().flat_map(|quad| stretch.apply(quad)));
}

#[cfg(test)]
mod ra2hd_loading_wide_tests {
    use super::*;

    fn quad(x: f32, w: f32) -> SpriteInstance {
        SpriteInstance {
            position: [x, 0.0],
            size: [w, 10.0],
            uv_origin: [0.0, 0.0],
            uv_size: [1.0, 1.0],
            ..Default::default()
        }
    }

    #[test]
    fn the_bar_keeps_its_ends_and_stretches_its_middle_to_the_window() {
        // 1920x1080: the page at 1.8 from x 240; the window 1920 wide.
        let bar = RectPx::new(240, 1008, 1440, 72);
        let window = RectPx::new(0, 0, 1920, 1080);
        let stretch = Stretch::new(bar, window, BAR_CAP).unwrap();
        let pieces = stretch.apply(&quad(240.0, 1440.0));
        assert_eq!(pieces.len(), 3);
        assert_eq!(pieces[0].position[0], 0.0);
        assert!((pieces[0].size[0] - 172.0 * 1.8).abs() < 1e-3);
        assert!((pieces[2].position[0] + pieces[2].size[0] - 1920.0).abs() < 1e-3);
        assert!((pieces[2].size[0] - 172.0 * 1.8).abs() < 1e-3);
        let uv: f32 = pieces.iter().map(|piece| piece.uv_size[0]).sum();
        assert!((uv - 1.0).abs() < 1e-5);
        // A fill inside the middle grows with it and starts at the seam.
        let fill = stretch.apply(&quad(240.0 + 172.0 * 1.8, 228.0 * 1.8));
        assert_eq!(fill.len(), 1);
        assert!((fill[0].position[0] - 172.0 * 1.8).abs() < 1e-3);
        let middle = 1920.0 - 2.0 * 172.0 * 1.8;
        assert!((fill[0].size[0] - middle / 2.0).abs() < 1e-2);
    }

    #[test]
    fn a_4_3_window_stretches_nothing() {
        let bar = RectPx::new(0, 560, 800, 40);
        assert_eq!(
            Stretch::new(bar, RectPx::new(0, 0, 800, 600), BAR_CAP),
            None
        );
    }
}
