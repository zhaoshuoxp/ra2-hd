//! RA2 HD fork, phase 3 (W2.1): the campaign page's HD difficulty slider.
//!
//! With the HD menus on, the campaign selection page (dialog `0x94`) draws
//! RA2 HD's red vector slider in place of the retail TRAKGRIP thumb and grey
//! bevel: a dark red track with a bright red rim and end caps, and a red
//! grip with a horizontal glow and two grooves (the Electron app's
//! `campaignHdSlider()` art, scaled to VERA's 12x22 thumb and the page's
//! own slider rectangle). Only this page's atlas gets the pieces; the
//! skirmish and Options trackbars keep the retail art.
//!
//! The pieces are drawn here at 1x and at [`DENSITY`]; the 1x piece goes
//! into the atlas as any other piece, and [`hd_picture`] hands
//! `render::ra2hd_shell_art::hd_pieces` the dense copy for its hash, so the
//! entry keeps its 1x size and the smooth menu sampler shows the dense
//! texels, as with the pack's pictures. Presentation only.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::render::chrome_atlas::ChromePiece;

/// The density of the generated pictures (a whole multiple 2 to 8).
const DENSITY: u32 = 4;
/// Samples per pixel side when the shapes are rasterized.
const SAMPLES: u32 = 4;
/// VERA's trackbar thumb (`TRAKGRIP.PCX`) size, which its range math uses.
const GRIP: (u32, u32) = (12, 22);
/// The bevel canvas is two pixels larger on every side than the control.
const FRAME_BORDER: u32 = 2;

const TRACK_FILL: [u8; 3] = [0x16, 0x00, 0x00];
const TRACK_RIM: [u8; 3] = [0xe0, 0x00, 0x00];
const GRIP_RIM: [u8; 3] = [0xff, 0x26, 0x26];
const GRIP_EDGE: [u8; 3] = [0x20, 0x00, 0x00];
const GRIP_MIDDLE: [u8; 3] = [0xff, 0x00, 0x00];
const GRIP_GROOVE: [u8; 3] = [0x69, 0x00, 0x00];

/// Dense copies of the generated 1x pieces, by `hd_art::frame_hash`.
static PICTURES: Mutex<Option<HashMap<u64, (u32, u32, Vec<u8>)>>> = Mutex::new(None);

/// The grip piece (labelled as TRAKGRIP's, so the page finds it as its
/// thumb) and the track piece (on the bevel's canvas, labelled as it), for a
/// slider of `slider` pixels. Registers their dense copies.
pub fn pieces(slider: (u32, u32)) -> [ChromePiece; 2] {
    let grip = |scale| grip_rgba(scale);
    let track = |scale| track_rgba(slider, scale);
    [
        piece("trakgrip.pcx", GRIP, &grip),
        piece(
            "slider:frame",
            (slider.0 + 2 * FRAME_BORDER, slider.1 + 2 * FRAME_BORDER),
            &track,
        ),
    ]
}

/// The dense picture registered for a generated piece, if `hash` is one.
pub fn hd_picture(hash: u64) -> Option<(u32, u32, Vec<u8>)> {
    PICTURES.lock().ok()?.as_ref()?.get(&hash).cloned()
}

fn piece(label: &str, size: (u32, u32), draw: &dyn Fn(u32) -> Vec<u8>) -> ChromePiece {
    let rgba = draw(1);
    let hash = crate::render::hd_art::frame_hash(size.0, size.1, &rgba);
    if let Ok(mut pictures) = PICTURES.lock() {
        pictures
            .get_or_insert_with(HashMap::new)
            .insert(hash, (size.0 * DENSITY, size.1 * DENSITY, draw(DENSITY)));
    }
    ChromePiece {
        label: label.into(),
        width: size.0,
        height: size.1,
        rgba,
    }
}

/// A shape in piece pixels: the colour at a point, or None where it is clear.
type Shape<'a> = dyn Fn(f32, f32) -> Option<[u8; 3]> + 'a;

/// Rasterize `shape` over `size` piece pixels at `scale` texels each,
/// averaging `SAMPLES`^2 samples per texel (straight alpha).
fn rasterize(size: (u32, u32), scale: u32, shape: &Shape<'_>) -> Vec<u8> {
    let (w, h) = (size.0 * scale, size.1 * scale);
    let mut out = vec![0u8; (w * h * 4) as usize];
    let step = 1.0 / (scale * SAMPLES) as f32;
    for ty in 0..h {
        for tx in 0..w {
            let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = (tx * SAMPLES + sx) as f32 * step + step / 2.0;
                    let y = (ty * SAMPLES + sy) as f32 * step + step / 2.0;
                    if let Some(c) = shape(x, y) {
                        r += u32::from(c[0]);
                        g += u32::from(c[1]);
                        b += u32::from(c[2]);
                        n += 1;
                    }
                }
            }
            if n > 0 {
                let at = ((ty * w + tx) * 4) as usize;
                out[at] = (r / n) as u8;
                out[at + 1] = (g / n) as u8;
                out[at + 2] = (b / n) as u8;
                out[at + 3] = (n * 255 / (SAMPLES * SAMPLES)) as u8;
            }
        }
    }
    out
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let f = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

/// The Electron grip (14x24: a rim at 0.5, a horizontal glow, grooves at
/// x 4 and 10 from y 2 to 22), stretched to VERA's 12x22 thumb.
fn grip_rgba(scale: u32) -> Vec<u8> {
    let (w, h) = (GRIP.0 as f32, GRIP.1 as f32);
    let (sx, sy) = (w / 14.0, h / 24.0);
    rasterize(GRIP, scale, &|x, y| {
        let (ex, ey) = (x / sx, y / sy);
        let rim = ex < 1.0 || ex > 13.0 || ey < 1.0 || ey > 23.0;
        if rim {
            return Some(GRIP_RIM);
        }
        if (2.0..=22.0).contains(&ey) && ((3.5..4.5).contains(&ex) || (9.5..10.5).contains(&ex)) {
            return Some(GRIP_GROOVE);
        }
        let t = 1.0 - ((ex - 7.0).abs() / 7.0).min(1.0);
        Some(mix(GRIP_EDGE, GRIP_MIDDLE, t))
    })
}

/// The track on the bevel's canvas: the control's rectangle filled dark
/// red with a one-pixel red rim (the Electron caps' end lines and the top
/// and bottom strokes); the border around it stays clear.
fn track_rgba(slider: (u32, u32), scale: u32) -> Vec<u8> {
    let b = FRAME_BORDER as f32;
    let (w, h) = (slider.0 as f32, slider.1 as f32);
    let size = (slider.0 + 2 * FRAME_BORDER, slider.1 + 2 * FRAME_BORDER);
    rasterize(size, scale, &|x, y| {
        let (lx, ly) = (x - b, y - b);
        if lx < 0.0 || ly < 0.0 || lx >= w || ly >= h {
            return None;
        }
        if lx < 1.0 || ly < 1.0 || lx >= w - 1.0 || ly >= h - 1.0 {
            Some(TRACK_RIM)
        } else {
            Some(TRACK_FILL)
        }
    })
}

#[cfg(all(test, tests_render_a_r))]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_keep_the_thumb_and_bevel_sizes_and_register_dense_copies() {
        let [grip, track] = pieces((272, 21));
        assert_eq!((grip.width, grip.height), GRIP);
        assert_eq!((track.width, track.height), (276, 25));
        let hash = crate::render::hd_art::frame_hash(track.width, track.height, &track.rgba);
        let (w, h, rgba) = hd_picture(hash).expect("dense track");
        assert_eq!((w, h), (276 * DENSITY, 25 * DENSITY));
        assert_eq!(rgba.len(), (w * h * 4) as usize);
    }

    #[test]
    fn the_track_border_is_clear_and_its_middle_is_dark_red() {
        let rgba = track_rgba((20, 10), 1);
        let at = |x: u32, y: u32| &rgba[((y * 24 + x) * 4) as usize..][..4];
        assert_eq!(at(0, 0)[3], 0, "the bevel border is clear");
        assert_eq!(at(2, 2), [0xe0, 0, 0, 255], "the rim");
        assert_eq!(at(10, 6), [0x16, 0, 0, 255], "the fill");
    }

    #[test]
    fn the_grip_glows_in_the_middle() {
        let rgba = grip_rgba(1);
        let red = |x: u32| rgba[((11 * GRIP.0 + x) * 4) as usize];
        assert!(red(6) > red(2), "brighter in the middle than near the edge");
        assert_eq!(rgba[3], 255, "opaque");
    }
}
