//! RA2 HD fork, topic 53 (tools/ra2hd/README.md): upstream's wide campaign
//! page and progress bar (`wide_campaign`) at the HD art's density.
//!
//! Upstream composes the page from the mission's 1x pieces, so its hash has
//! no picture in the HD pack and the page would draw at game pixels. This
//! composes the same page once more from the pack's pictures of those pieces
//! (`render/ra2hd_shell_art.rs`): the mission picture, the bar's housing and
//! its fill are the pack's, the frames and the grid are the 1x page's own
//! flat colours. The atlas stores it in the 1x page's place, so the draw plan
//! does not know the difference. Presentation only.

use super::{BAR_ROWS, ChromePiece, W, housing_column, opaque};
use crate::render::ra2hd_shell_art::HdPiece;

/// The densest page composed: its texels a logical pixel on each axis.
const MAX_DENSITY: usize = 4;

/// One piece's best picture, read by the piece's own 1x coordinates.
struct Art<'a> {
    rgba: &'a [u8],
    width: usize,
    height: usize,
    density: usize,
}

impl<'a> Art<'a> {
    fn new(piece: &'a ChromePiece, hd: Option<&'a HdPiece>) -> Self {
        match hd {
            Some(hd) => Self {
                rgba: &hd.rgba,
                width: hd.width as usize,
                height: hd.height as usize,
                density: (hd.width / piece.width.max(1)).max(1) as usize,
            },
            None => Self {
                rgba: &piece.rgba,
                width: piece.width as usize,
                height: piece.height as usize,
                density: 1,
            },
        }
    }

    /// The texel over subpixel `sub` (of `of` to a side) of pixel `at`.
    fn at(&self, at: [usize; 2], sub: [usize; 2], of: usize) -> [u8; 4] {
        let [x, y] = [0, 1].map(|axis| at[axis] * self.density + sub[axis] * self.density / of);
        if x >= self.width || y >= self.height {
            return [0; 4];
        }
        let start = (y * self.width + x) * 4;
        self.rgba
            .get(start..start + 4)
            .and_then(|texel| texel.try_into().ok())
            .unwrap_or_default()
    }
}

/// `texel` over black: the page is opaque.
fn flat([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let over = |channel: u8| ((u16::from(channel) * u16::from(a) + 127) / 255) as u8;
    [over(r), over(g), over(b), 255]
}

/// The HD copies of the wide page and of its lit bar, from the pack's
/// pictures `hd` of the mission picture, the housing and the fill (`pieces`,
/// in that order). None without a picture of the mission.
///
/// `page` is the 1x page, `rows` high with the picture `margin` rows below
/// its place on a 600-row page; `coverage` is the share of glass in each
/// pixel of the bar, and `tint` recolours a texel of the light.
pub(super) fn compose(
    pieces: [&ChromePiece; 3],
    hd: [Option<&HdPiece>; 3],
    page: &[u8],
    [rows, margin]: [usize; 2],
    coverage: &[u8],
    tint: impl Fn([u8; 4]) -> [u8; 4],
) -> Option<[HdPiece; 2]> {
    let [body, housing, fill] = [0, 1, 2].map(|index| Art::new(pieces[index], hd[index]));
    let density = body.density.min(MAX_DENSITY);
    if density < 2 {
        return None;
    }
    let width = W * density;
    let mut out = Vec::with_capacity(width * rows * density * 4);
    for row in 0..(rows - BAR_ROWS) * density {
        let (y, sub_y) = (row / density, row % density);
        let inside = (47 + margin..=552 + margin).contains(&y);
        for column in 0..width {
            let (x, sub_x) = (column / density, column % density);
            if inside && (277..=1060).contains(&x) {
                let at = [x - 268, y - margin - 38];
                out.extend_from_slice(&flat(body.at(at, [sub_x, sub_y], density)));
            } else {
                out.extend_from_slice(&page[(y * W + x) * 4..][..4]);
            }
        }
    }
    // The glass's edge between its 1x pixels, so the rim does not step.
    let glass = |column: usize, row: usize| -> u32 {
        let centre = |texel: usize| {
            let at = (texel as f32 + 0.5) / density as f32 - 0.5;
            let low = at.floor();
            (low as isize, at - low)
        };
        let ((x, along), (y, down)) = (centre(column), centre(row));
        let read = |x: isize, y: isize| {
            let x = x.clamp(0, W as isize - 1) as usize;
            let y = y.clamp(0, BAR_ROWS as isize - 1) as usize;
            f32::from(coverage[y * W + x])
        };
        let top = read(x, y) * (1.0 - along) + read(x + 1, y) * along;
        let bottom = read(x, y + 1) * (1.0 - along) + read(x + 1, y + 1) * along;
        (top * (1.0 - down) + bottom * down).round() as u32
    };
    let mut lit = Vec::with_capacity(width * BAR_ROWS * density * 4);
    for row in 0..BAR_ROWS * density {
        let (y, sub_y) = (row / density, row % density);
        for column in 0..width {
            let (x, sub_x) = (column / density, column % density);
            let source = housing_column(x);
            let sub = [sub_x, sub_y];
            let texel = housing.at([source, y], sub, density);
            let mut dark = if housing.density > 1 {
                flat(texel)
            } else {
                opaque(texel)
            };
            if super::is_light(source, y, dark) {
                dark = tint(dark);
            }
            let mut light = dark;
            let cover = glass(column, row);
            if cover > 0 {
                let at = [super::fill_column(source), y.saturating_sub(12)];
                let glow = tint(fill.at(at, sub, density));
                for ((slot, base), lamp) in light.iter_mut().zip(dark).zip(glow).take(3) {
                    *slot = ((u32::from(base) * (255 - cover) + u32::from(lamp) * cover + 127)
                        / 255) as u8;
                }
            }
            out.extend_from_slice(&dark);
            lit.extend_from_slice(&light);
        }
    }
    let piece = |rgba: Vec<u8>, rows: usize| HdPiece {
        width: width as u32,
        height: (rows * density) as u32,
        rgba,
    };
    Some([piece(out, rows), piece(lit, BAR_ROWS)])
}

#[cfg(all(test, tests_render_a_r))]
mod ra2hd_wide_hd_tests {
    use super::super::{prepare, wide_rows};
    use super::*;
    use crate::render::loading_screen_chrome::{
        CAMPAIGN_BACKGROUND_LABEL, CAMPAIGN_BAR_BACKGROUND_LABEL, CAMPAIGN_PROGRESS_LABEL,
    };

    fn pieces() -> [ChromePiece; 3] {
        [
            (CAMPAIGN_BACKGROUND_LABEL, 800, 520, 200u8),
            (CAMPAIGN_BAR_BACKGROUND_LABEL, 800, 40, 90),
            (CAMPAIGN_PROGRESS_LABEL, 456, 25, 220),
        ]
        .map(|(label, width, height, grey)| ChromePiece {
            label: label.into(),
            width,
            height,
            rgba: [grey, grey, grey, 255].repeat((width * height) as usize),
        })
    }

    fn picture(piece: &ChromePiece, density: u32, texel: [u8; 4]) -> Option<HdPiece> {
        Some(HdPiece {
            width: piece.width * density,
            height: piece.height * density,
            rgba: texel.repeat((piece.width * piece.height * density * density) as usize),
        })
    }

    #[test]
    fn a_window_between_3_2_and_16_9_gets_the_rows_of_its_shape() {
        assert_eq!(wide_rows([1920, 1080]), 600);
        assert_eq!(wide_rows([2560, 1600]), 667);
        assert_eq!(wide_rows([3000, 2000]), 711);
        // A little wider than 16:9 is drawn on the 16:9 page.
        assert_eq!(wide_rows([1936, 1080]), 600);
    }

    #[test]
    fn the_hd_page_takes_the_packs_picture_and_keeps_the_1x_frame() {
        let pieces = pieces();
        for rows in [600usize, 667] {
            let hd = [picture(&pieces[0], 2, [10, 250, 30, 255]), None, None];
            let wide = prepare(&pieces, None, Some(rows), &hd).unwrap();
            let [page, meter] = wide.hd.unwrap();
            assert_eq!([page.width, page.height], [2134, rows as u32 * 2]);
            assert_eq!([meter.width, meter.height], [2134, 80]);
            assert_eq!(page.rgba.len(), 2134 * rows * 2 * 4);
            let at = |x: usize, y: usize| &page.rgba[(y * 2134 + x) * 4..][..4];
            let margin = (rows - 600) / 2;
            assert_eq!(at(1300, (300 + margin) * 2 + 1), [10, 250, 30, 255]);
            // The frame line beside it is the 1x page's.
            let line = &wide.pieces[0].rgba[((300 + margin) * 1067 + 276) * 4..][..4];
            assert_eq!(at(276 * 2 + 1, (300 + margin) * 2), line);
            assert_ne!(line, [10, 250, 30, 255]);
        }
    }

    #[test]
    fn without_a_picture_of_the_mission_the_page_stays_1x() {
        let pieces = pieces();
        let hd = [None, picture(&pieces[1], 2, [1, 2, 3, 255]), None];
        assert!(prepare(&pieces, None, Some(600), &hd).unwrap().hd.is_none());
        assert!(prepare(&pieces, None, Some(600), &[]).unwrap().hd.is_none());
    }
}
