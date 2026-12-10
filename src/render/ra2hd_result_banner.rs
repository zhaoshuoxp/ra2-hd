//! RA2 HD fork, phase 2 (W1.3): RA2 HD's result banner.
//!
//! Upstream ends a match with the retail `GRFXTXT` frame centred in the
//! battlefield, or the result's text in white where that art is missing
//! (`app/presentation/outcome_banner.rs`). RA2 HD draws its own banner in the
//! same place: a 436x112 framed picture (victory: a tank firing; defeat: a
//! burning city) with the result's translated text over it in retail's gold
//! lettering (`LocalizedGameResultBanner.tsx`, `ResultBannerLettering.tsx`).
//!
//! With the HD interface on, a skirmish's banner is that picture: the mod's
//! `hd_art/pack/result/{victory,defeat}.png` (RA2 HD's 2x pictures), with the
//! game's own `TXT_VICTORIOUS` / `TXT_LOST` (in a campaign mission, phase 3:
//! `TXT_SCENARIO_WON` / `TXT_SCENARIO_LOST`) lettered over it when the
//! banner first shows and again whenever the text changes (a new language).
//! The lettering follows RA2 HD's: centred at x 218, baseline 48 (victory)
//! or 94 (defeat), 34 px for Latin text and 46 px for Chinese, a five-stop
//! gold gradient, a thin dark stroke and a soft shadow down and right. The
//! faces are the owner's HD text faces: Noto Sans (bundled) for Latin and
//! Hiragino Sans GB W6, read from macOS's fonts and never bundled, for
//! Chinese (the bundled Noto Sans CJK where it is missing). A country's
//! `[EndGameScreens]` card and a mod without the pictures keep upstream's
//! banner. Presentation only.

use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Vector};

use crate::render::batch::{BatchRenderer, BatchTexture, SpriteInstance};
use crate::render::gpu::GpuContext;

/// The banner's size in the battlefield's pixels (RA2 HD's logical size).
pub(crate) const LOGICAL: [f32; 2] = [436.0, 112.0];

/// Texels per logical pixel: RA2 HD's 2x pictures, sampled linearly.
const DENSITY: f32 = 2.0;

/// The pack folder of the two pictures.
const FOLDER: &str = "result";

/// Hiragino Sans GB in macOS's own fonts (as `text_engine::hd_text`).
const HIRAGINO_SANS_GB: &str = "/System/Library/Fonts/Hiragino Sans GB.ttc";

/// The bundled CJK face, where the system has no Hiragino.
const NOTO_SANS_CJK: &str = "NotoSansCJKsc-Regular.otf";

/// RA2 HD's skirmish gold, top to bottom (`ResultBannerLettering.tsx`).
const GOLD: [[u8; 3]; 5] = [
    [0xfc, 0xec, 0x44],
    [0xfc, 0xd8, 0x24],
    [0xfc, 0xb4, 0x20],
    [0xfc, 0x98, 0x10],
    [0xfc, 0x78, 0x00],
];
const STROKE: [u8; 3] = [0x30, 0x30, 0x24];
const SHADOW: [u8; 3] = [0x48, 0x44, 0x38];

/// The two banners, lettered for the texts they were made with.
#[derive(Default)]
pub(crate) struct ResultBanner {
    texts: Option<[String; 2]>,
    victory: Option<BatchTexture>,
    defeat: Option<BatchTexture>,
}

impl ResultBanner {
    /// Letter the banners for `victory` and `defeat` when the HD interface is
    /// on and they were made for other texts; drop them when it is off.
    pub(crate) fn prepare(
        &mut self,
        gpu: &GpuContext,
        batch: &BatchRenderer,
        victory: &str,
        defeat: &str,
    ) {
        if !batch.hd_menus() {
            *self = Self::default();
            return;
        }
        let texts = [victory.to_owned(), defeat.to_owned()];
        if self.texts.as_ref() == Some(&texts) {
            return;
        }
        let build = |name: &str, text: &str, win: bool| -> Option<BatchTexture> {
            let path = crate::render::hd_art::pack_subdir(FOLDER)?.join(format!("{name}.png"));
            let picture = image::open(&path).ok()?.into_rgba8();
            let [w, h] = LOGICAL.map(|side| (side * DENSITY) as u32);
            let picture = if picture.dimensions() == (w, h) {
                picture
            } else {
                image::imageops::resize(&picture, w, h, image::imageops::FilterType::Lanczos3)
            };
            let rgba = compose(picture.into_raw(), w, h, text, win);
            let (_, texture) = batch.create_updatable_texture(
                gpu.device(),
                gpu.queue(),
                &rgba,
                w,
                h,
                wgpu::FilterMode::Linear,
            );
            Some(texture)
        };
        self.victory = build("victory", victory, true);
        self.defeat = build("defeat", defeat, false);
        if self.victory.is_some() || self.defeat.is_some() {
            log::info!("HD result banner lettered: {victory:?} / {defeat:?}");
        }
        self.texts = Some(texts);
    }

    /// The banner for the result, when it was made.
    pub(crate) fn texture(&self, victory: bool) -> Option<&BatchTexture> {
        if victory {
            self.victory.as_ref()
        } else {
            self.defeat.as_ref()
        }
    }

    /// The banner centred in a `view` of the battlefield's pixels, at most
    /// 95 % of its width as RA2 HD's; with the lane `camera`.
    pub(crate) fn quad(
        &self,
        victory: bool,
        view: [i32; 2],
        camera: [f32; 2],
    ) -> Option<SpriteInstance> {
        self.texture(victory)?;
        if view[0] <= 0 || view[1] <= 0 {
            return None;
        }
        let scale = (view[0] as f32 * 0.95 / LOGICAL[0]).min(1.0);
        let size = LOGICAL.map(|side| side * scale);
        Some(SpriteInstance {
            position: [
                ((view[0] as f32 - size[0]) / 2.0).round() + camera[0],
                ((view[1] as f32 - size[1]) / 2.0).round() + camera[1],
            ],
            size,
            uv_origin: [0.0, 0.0],
            uv_size: [1.0, 1.0],
            depth: 0.00022,
            tint: [1.0; 3],
            alpha: 1.0,
            ..Default::default()
        })
    }
}

/// Whether RA2 HD letters `text` as Chinese (`\p{Script=Han}`).
pub(super) fn is_han(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(u32::from(c), 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3134F)
    })
}

/// The face `text` is lettered in: its bytes and its index in a collection.
pub(crate) fn face_for(text: &str) -> Option<(std::borrow::Cow<'static, [u8]>, usize)> {
    use std::borrow::Cow;
    if !is_han(text) {
        return Some((
            Cow::Borrowed(crate::render::text_engine::fonts::noto_sans()),
            0,
        ));
    }
    if let Ok(data) = std::fs::read(HIRAGINO_SANS_GB) {
        let count = swash::FontDataRef::new(&data).map_or(0, |fonts| fonts.len());
        let name = |index: usize| {
            swash::FontRef::from_index(&data, index)
                .and_then(|font| {
                    font.localized_strings()
                        .find(|s| s.id() == swash::StringId::Full)
                        .map(|s| s.to_string())
                })
                .unwrap_or_default()
        };
        let visible = (0..count).filter(|&index| !name(index).starts_with('.'));
        let index = visible
            .clone()
            .find(|&index| name(index).contains("W6"))
            .or_else(|| visible.clone().next());
        if let Some(index) = index {
            return Some((Cow::Owned(data), index));
        }
    }
    crate::render::text_engine::fonts::bundled()
        .into_iter()
        .find(|font| font.file == NOTO_SANS_CJK)
        .and_then(|font| font.data)
        .map(|data| (Cow::Borrowed(data), 0))
}

/// The lettering's coverage on a `w` x `h` canvas: `text` at `size` px,
/// centred on `centre`, its baseline at `baseline`, each glyph widened by
/// `embolden` px; with the text box's top and bottom (the gradient's span).
pub(crate) fn coverage(
    font: swash::FontRef<'_>,
    text: &str,
    [w, h]: [u32; 2],
    size: f32,
    centre: f32,
    baseline: f32,
    embolden: f32,
) -> (Vec<f32>, [f32; 2]) {
    let mut mask = vec![0f32; (w * h) as usize];
    let glyphs: Vec<_> = text
        .chars()
        .map(|c| font.charmap().map(c))
        .filter(|&glyph| glyph != 0)
        .collect();
    let metrics = font.glyph_metrics(&[]).scale(size);
    let width: f32 = glyphs
        .iter()
        .map(|&glyph| metrics.advance_width(glyph))
        .sum();
    let line = font.metrics(&[]).scale(size);
    let mut context = ScaleContext::new();
    let mut scaler = context.builder(font).size(size).build();
    let mut pen = centre - width / 2.0;
    let base = baseline.round() as i32;
    for glyph in glyphs {
        let whole = pen.floor();
        let image = Render::new(&[Source::Outline])
            .format(Format::Alpha)
            .embolden(embolden)
            .offset(Vector::new(pen - whole, 0.0))
            .render(&mut scaler, glyph);
        if let Some(image) = image {
            let p = image.placement;
            for row in 0..p.height as i32 {
                for col in 0..p.width as i32 {
                    let x = whole as i32 + p.left + col;
                    let y = base - p.top + row;
                    if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
                        let a =
                            f32::from(image.data[(row * p.width as i32 + col) as usize]) / 255.0;
                        let cell = &mut mask[(y as u32 * w + x as u32) as usize];
                        *cell = cell.max(a);
                    }
                }
            }
        }
        pen += metrics.advance_width(glyph);
    }
    (mask, [baseline - line.ascent, baseline + line.descent])
}

/// A separable Gaussian blur of `mask` with deviation `sigma` px.
fn blur(mask: &mut [f32], w: usize, h: usize, sigma: f32) {
    let radius = (sigma * 3.0).ceil() as i32;
    let kernel: Vec<f32> = (-radius..=radius)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f32 = kernel.iter().sum();
    let pass = |mask: &mut [f32], horizontal: bool| {
        let source = mask.to_vec();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let mut sum = 0.0;
                for (k, weight) in kernel.iter().enumerate() {
                    let offset = k as i32 - radius;
                    let (sx, sy) = if horizontal {
                        (x + offset, y)
                    } else {
                        (x, y + offset)
                    };
                    if (0..w as i32).contains(&sx) && (0..h as i32).contains(&sy) {
                        sum += source[sy as usize * w + sx as usize] * weight;
                    }
                }
                mask[y as usize * w + x as usize] = sum / total;
            }
        }
    };
    pass(mask, true);
    pass(mask, false);
}

/// `colour` at `alpha` over the straight-alpha pixel `dst`.
pub(crate) fn over(dst: &mut [u8], colour: [u8; 3], alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let below = f32::from(dst[3]) / 255.0;
    let out = alpha + below * (1.0 - alpha);
    for channel in 0..3 {
        let mixed =
            f32::from(colour[channel]) * alpha + f32::from(dst[channel]) * below * (1.0 - alpha);
        dst[channel] = (mixed / out).round().clamp(0.0, 255.0) as u8;
    }
    dst[3] = (out * 255.0).round() as u8;
}

/// The gold at `t` (0 top .. 1 bottom of the text box).
fn gold(t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0) * (GOLD.len() - 1) as f32;
    let index = (t.floor() as usize).min(GOLD.len() - 2);
    let f = t - index as f32;
    std::array::from_fn(|c| {
        (f32::from(GOLD[index][c]) * (1.0 - f) + f32::from(GOLD[index + 1][c]) * f).round() as u8
    })
}

/// The `w` x `h` picture `rgba` with `text` lettered over it.
fn compose(mut rgba: Vec<u8>, w: u32, h: u32, text: &str, victory: bool) -> Vec<u8> {
    let text = text.trim();
    let Some((data, index)) = face_for(text).filter(|_| !text.is_empty()) else {
        return rgba;
    };
    let Some(font) = swash::FontRef::from_index(&data, index) else {
        return rgba;
    };
    let size = if is_han(text) { 46.0 } else { 34.0 } * DENSITY;
    let baseline = if victory { 48.0 } else { 94.0 } * DENSITY;
    let centre = 218.0 * DENSITY;
    let letter = |embolden: f32| coverage(font, text, [w, h], size, centre, baseline, embolden);
    // RA2 HD: a 0.65 px stroke under the fill, and the shadow from the
    // stroked text's alpha widened 1.2 px, blurred by 1.4 and moved 1.5 px
    // down and right (in logical pixels).
    let (fill, [top, bottom]) = letter(0.0);
    let (stroke, _) = letter(0.65 * DENSITY);
    let (mut shadow, _) = letter((0.65 + 2.4) * DENSITY);
    blur(&mut shadow, w as usize, h as usize, 1.4 * DENSITY);
    let shift = (1.5 * DENSITY).round() as i64;
    for y in 0..h as i64 {
        let t = (y as f32 + 0.5 - top) / (bottom - top).max(1.0);
        let colour = gold(t);
        for x in 0..w as i64 {
            let at = (y * w as i64 + x) as usize;
            let pixel = &mut rgba[at * 4..at * 4 + 4];
            let (sx, sy) = (x - shift, y - shift);
            if sx >= 0 && sy >= 0 {
                over(pixel, SHADOW, shadow[(sy * w as i64 + sx) as usize]);
            }
            over(pixel, STROKE, stroke[at]);
            over(pixel, colour, fill[at]);
        }
    }
    rgba
}

#[cfg(test)]
mod ra2hd_result_banner_tests {
    use super::*;

    #[test]
    fn chinese_text_takes_the_cjk_face_and_its_size() {
        assert!(is_han("您获胜了！"));
        assert!(is_han("遊戲結束"));
        assert!(!is_han("You Are Victorious!"));
    }

    #[test]
    fn the_lettering_lands_centred_on_its_baseline() {
        let [w, h] = [872u32, 224u32];
        let picture = vec![0u8, 0, 0, 255].repeat((w * h) as usize);
        let out = compose(picture, w, h, "Game Over", false);
        let lit: Vec<(u32, u32)> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| out[((y * w + x) * 4) as usize] > 0x80)
            .collect();
        assert!(!lit.is_empty(), "the text is drawn");
        let (min_x, max_x) = (
            lit.iter().map(|p| p.0).min().unwrap(),
            lit.iter().map(|p| p.0).max().unwrap(),
        );
        let max_y = lit.iter().map(|p| p.1).max().unwrap();
        let centre = (min_x + max_x) as f32 / 2.0;
        assert!((centre - 436.0).abs() < 12.0, "centred: {centre}");
        assert!(
            max_y <= 188 + 24 && max_y >= 170,
            "defeat baseline at 188: {max_y}"
        );
    }

    #[test]
    fn the_gold_runs_top_to_bottom_and_no_picture_draws_nothing() {
        let banner = ResultBanner::default();
        assert!(
            banner.quad(true, [1000, 800], [0.0; 2]).is_none(),
            "no picture, no quad"
        );
        let gold_top = gold(0.0);
        assert_eq!(gold_top, GOLD[0]);
        assert_eq!(gold(1.0), GOLD[4]);
    }
}
