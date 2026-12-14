//! RA2 HD fork, phase 2 (W1.2): smooth HD text.
//!
//! Upstream draws every interface glyph as hard native pixels: GAME.FNT's own
//! squares, and the Noto fonts behind it lit whole pixels on the line's
//! 800x600 grid, then scaled to the window in even blocks ([`super::pixels`]).
//! RA2 HD draws its interface text as smooth type at the display's pixels.
//! With HD text on (the app's HD art switch, `BitFont::set_hd_text`):
//!
//! - GAME.FNT steps aside and every text is shaped from vector fonts, at the
//!   sizes upstream fitted to GAME.FNT ([`super::fonts`]), so the retail
//!   boxes still hold the text. Layout and measuring stay in native pixels.
//!   The owner chose the faces (2026-12-04): Noto Sans (bundled) for Latin,
//!   Greek and Cyrillic, and Hiragino Sans GB W6 for Chinese, Japanese and
//!   Korean ([`hd_cjk`]). Hiragino is Apple's and ships with macOS: it
//!   is read from the system, never bundled. Where it is missing (Windows,
//!   Linux) the fork's bundled Noto Sans CJK SC Medium draws (phase 4, the
//!   owner's pick, `render::ra2hd_cjk_face`).
//! - Each glyph is rasterised at the size it draws in window pixels, with
//!   coverage anti-aliasing: upstream's own smooth raster since v0.5.0
//!   (#5762), which replaced the fork's.
//!
//! Presentation only: nothing here reaches the simulation, a save or the
//! network.

/// The HD CJK face's baseline shift (`fonts::BundledFont::baseline_shift`).
pub(super) const CJK_BASELINE_SHIFT: f32 = crate::render::ra2hd_cjk_face::BASELINE_SHIFT;

/// The weight HD CJK text asks for: Hiragino Sans GB W6's. The bundled Noto
/// Sans CJK SC Medium (500) is the nearest face its family has.
pub(super) const CJK_WEIGHT: f32 = 600.0;

/// The owner's CJK face for HD text: Hiragino Sans GB from the system's
/// fonts, else the fork's bundled Noto Sans CJK SC Medium; `None` in a build
/// that bundles neither.
pub(super) fn hd_cjk() -> Option<parley::fontique::Blob<u8>> {
    use crate::render::ra2hd_cjk_face;
    use std::sync::Arc;
    if let Some(data) = ra2hd_cjk_face::system() {
        log::info!("HD text: Hiragino Sans GB from {}", ra2hd_cjk_face::HIRAGINO_SANS_GB);
        return Some(parley::fontique::Blob::new(Arc::new(data)));
    }
    let data = ra2hd_cjk_face::bundled()?;
    log::info!("HD text: bundled Noto Sans CJK SC Medium");
    Some(parley::fontique::Blob::new(Arc::new(data)))
}

/// The order HD CJK text tries `families`, the faces registered from
/// [`hd_cjk`]: W6 first, the system's hidden interface faces (names
/// starting with a dot) left out.
pub(super) fn cjk_families(mut families: Vec<String>) -> Vec<String> {
    families.retain(|family| !family.starts_with('.'));
    families.sort_by_key(|family| !family.contains("W6"));
    families
}

#[cfg(all(test, tests_render_s_z))]
mod tests {
    use super::super::TextEngine;

    /// The coverage `text` draws at `scale` with its line's left edge at
    /// (2, 0), on a `w` x `h` canvas: the engine's quads filled from its
    /// atlas, as upstream's text engine tests draw.
    fn draw(engine: &mut TextEngine, text: &str, scale: f32, w: usize, h: usize) -> Vec<u8> {
        let shaped = engine.shape(text, 0, super::super::Fit::NONE);
        let mut quads = Vec::new();
        for line in &shaped.lines {
            engine.emit_line(line, [2.0, 0.0], scale, 0.0, |_| Some([1.0; 3]), &mut quads);
        }
        let [atlas_w, atlas_h] = engine.atlas.size().map(|d| d as f32);
        let mut canvas = vec![0u8; w * h];
        for quad in &quads {
            let texel = [
                (quad.uv_origin[0] * atlas_w).round() as u32,
                (quad.uv_origin[1] * atlas_h).round() as u32,
            ];
            for row in 0..quad.size[1] as usize {
                for col in 0..quad.size[0] as usize {
                    let x = quad.position[0] as i64 + col as i64;
                    let y = quad.position[1] as i64 + row as i64;
                    assert!((0..w as i64).contains(&x) && (0..h as i64).contains(&y));
                    let a = engine
                        .atlas
                        .alpha_at(texel[0] + col as u32, texel[1] + row as u32);
                    let dst = &mut canvas[y as usize * w + x as usize];
                    *dst = (u32::from(a) + u32::from(*dst) * (255 - u32::from(a)) / 255) as u8;
                }
            }
        }
        canvas
    }

    #[test]
    fn hd_text_is_smooth_where_the_native_text_is_blocks() {
        // At a whole scale the native text is solid blocks: two coverage
        // levels. HD text shades its edges.
        let mut engine = TextEngine::new(None);
        let native = draw(&mut engine, "Skirmish", 3.0, 300, 60);
        engine.set_hd(true);
        let hd = draw(&mut engine, "Skirmish", 3.0, 300, 60);
        let levels = |coverage: &[u8]| {
            let mut seen = [false; 256];
            coverage.iter().for_each(|&a| seen[usize::from(a)] = true);
            seen.iter().filter(|&&s| s).count()
        };
        assert!(hd.iter().any(|&a| a > 0), "HD text draws");
        assert_eq!(levels(&native), 2, "native text is blocks");
        assert!(
            levels(&hd) > 32,
            "HD text has {} coverage levels",
            levels(&hd)
        );
    }

    #[test]
    fn hd_text_keeps_the_native_layout_width() {
        let mut engine = TextEngine::new(None);
        let fit = super::super::Fit::NONE;
        let native = engine.shape("Single Player", 0, fit).width();
        engine.set_hd(true);
        let hd = engine.shape("Single Player", 0, fit).width();
        // Without GAME.FNT both lay out in Noto Sans: the switch changes how
        // glyphs draw, not where.
        assert!((native - hd).abs() < 0.5, "{native} against {hd}");
    }

    #[test]
    fn the_w6_face_comes_first_and_hidden_faces_stay_out() {
        let families = super::cjk_families(vec![
            "Hiragino Sans GB W3".into(),
            ".Hiragino Sans GB Interface".into(),
            "Hiragino Sans GB W6".into(),
        ]);
        assert_eq!(families, ["Hiragino Sans GB W6", "Hiragino Sans GB W3"]);
    }
}
