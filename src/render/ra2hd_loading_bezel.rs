//! RA2 HD fork, phase 2: the standard loading art across a wide window.
//!
//! A window wider than 4:3 with the Widescreen Menus on and no picture of the
//! player's own leaves black bars beside the 800x600 loading art. With the HD
//! interface on, the art's metal frame moves out to the window's edges and
//! one plain column next to each side's frame stretches over the gap, so the
//! frame closes around the whole window. The middle of the art stays where the
//! map preview, the copy and the rows are laid out on it.

use crate::render::batch::SpriteInstance;
use crate::render::draw_state::DrawState;
use crate::render::loading_screen_chrome::LoadingScreenEntry;

/// The width the frame was measured on: the standard loading art.
const ART_W: f32 = 800.0;
/// Columns `0..10` hold the left frame and its inner shadow.
const LEFT_FRAME: f32 = 10.0;
/// Columns `790..800` hold the right frame and its inner shadow.
const RIGHT_FRAME: f32 = 790.0;
/// The column next to the left frame that stretches: the top rail and the
/// title strip run on through it.
const LEFT_FILL: f32 = 12.5;
/// The column next to the right frame that stretches: the top rail over the
/// art's dark ground.
const RIGHT_FILL: f32 = 788.5;

/// The five quads that draw `background` at `position` and `size` across a
/// window `window_w` wide, or `None` when the art is not the standard width or
/// leaves no gap to fill.
pub fn bezel_quads(
    background: LoadingScreenEntry,
    position: [f32; 2],
    size: [f32; 2],
    window_w: f32,
    depth: f32,
) -> Option<Vec<SpriteInstance>> {
    if background.pixel_size[0] != ART_W {
        return None;
    }
    let [x, y] = position;
    let [w, h] = size;
    let left_gap = x;
    let right_gap = window_w - (x + w);
    if left_gap < 1.0 && right_gap < 1.0 {
        return None;
    }
    let factor = w / ART_W;
    let uv_per_column = background.uv_size[0] / ART_W;
    let quad = |from: f32, to: f32, left: f32, width: f32| SpriteInstance {
        position: [left, y],
        size: [width, h],
        uv_origin: [
            background.uv_origin[0] + from * uv_per_column,
            background.uv_origin[1],
        ],
        uv_size: [(to - from) * uv_per_column, background.uv_size[1]],
        depth,
        tint: [1.0; 3],
        alpha: 1.0,
        draw_state: DrawState::default(),
        ..Default::default()
    };
    let left_frame = LEFT_FRAME * factor;
    let right_frame = (ART_W - RIGHT_FRAME) * factor;
    Some(vec![
        quad(0.0, LEFT_FRAME, 0.0, left_frame),
        quad(LEFT_FILL, LEFT_FILL, left_frame, x),
        quad(
            LEFT_FRAME,
            RIGHT_FRAME,
            x + left_frame,
            w - left_frame - right_frame,
        ),
        quad(RIGHT_FILL, RIGHT_FILL, x + w - right_frame, right_gap),
        quad(RIGHT_FRAME, ART_W, window_w - right_frame, right_frame),
    ])
}

#[cfg(all(test, tests_render_a_r))]
mod tests {
    use super::*;

    fn art() -> LoadingScreenEntry {
        LoadingScreenEntry {
            uv_origin: [0.25, 0.5],
            uv_size: [0.5, 0.25],
            pixel_size: [800.0, 600.0],
        }
    }

    #[test]
    fn the_frame_closes_around_a_sixteen_by_ten_window() {
        // 2560x1600: the art is 2133 wide at x 213.
        let factor = 1600.0 / 600.0;
        let w = 800.0 * factor;
        let x = ((2560.0 - w) / 2.0f32).floor();
        let quads = bezel_quads(art(), [x, 0.0], [w, 1600.0], 2560.0, 0.9).unwrap();
        assert_eq!(quads.len(), 5);
        // The quads tile the window from edge to edge with no gap or overlap.
        let mut edge = 0.0;
        for quad in &quads {
            assert!((quad.position[0] - edge).abs() < 0.01, "{quad:?}");
            edge = quad.position[0] + quad.size[0];
        }
        assert!((edge - 2560.0).abs() < 0.01);
        // The middle of the art stays where its overlays are laid out.
        let middle = &quads[2];
        assert!((middle.position[0] - (x + 10.0 * factor)).abs() < 0.01);
        assert!((middle.uv_origin[0] - (0.25 + 10.0 * 0.5 / 800.0)).abs() < 1e-6);
        assert!((middle.uv_size[0] - 780.0 * 0.5 / 800.0).abs() < 1e-6);
        // The fills sample one column each.
        assert_eq!(quads[1].uv_size[0], 0.0);
        assert_eq!(quads[3].uv_size[0], 0.0);
    }

    #[test]
    fn a_four_by_three_window_or_other_art_keeps_the_single_quad() {
        assert!(bezel_quads(art(), [0.0, 0.0], [1600.0, 1200.0], 1600.0, 0.9).is_none());
        let wide_art = LoadingScreenEntry {
            pixel_size: [1024.0, 768.0],
            ..art()
        };
        assert!(bezel_quads(wide_art, [100.0, 0.0], [1024.0, 768.0], 1224.0, 0.9).is_none());
    }
}
