//! RA2 HD fork, phase 2 (W1.5, owner's Q6): cameo names lettered live.
//!
//! Westwood drew each cameo's name into its picture, in English in most
//! releases, so a cameo keeps its English name whatever the language. RA2 HD
//! letters the name live over its HD cameos instead (`SidebarCard.ts`: the
//! type's `UIName=` text, white, a 0.75 px black outline, 10 px type in the
//! cameo's bottom 12 rows, narrowed to fit), while a cameo it has no picture
//! for keeps its drawn name.
//!
//! Here, when the HD sidebar copy takes an RA2 HD picture for a cameo
//! (`render::sidebar_smoothing`, HD art on), the cameo's name in the string
//! table of the language in use is lettered onto that picture, at the copy's
//! own resolution, narrowed as RA2 HD's `fitText` does (the type shrinks by
//! as much as the name needs, no floor), and the retail name pixels the copy
//! otherwise keeps sharp stay off it. Latin names take a condensed face as
//! RA2 HD's Fira Sans Condensed: the system's Arial Narrow where there is one,
//! else Noto Sans; Chinese ones the HD text's (Hiragino Sans GB W6 or the
//! fork's bundled Noto Sans CJK SC Medium, `render::ra2hd_cjk_face`). Cameos the
//! pack has no picture for, and the sidebar with HD art off, are as before.
//! Names drop their side word to save room ([`short_name`], owner
//! decision), and one too long for a line at a readable size goes on two.
//! Presentation only.

use std::collections::HashMap;

use super::ra2hd_result_banner::{coverage, face_for, over};

/// A cameo's name and where its canvas lies in its atlas piece.
#[derive(Clone, Debug, PartialEq)]
pub struct CameoName {
    pub text: String,
    /// The canvas's top-left in the piece's pixels (minus the crop).
    pub canvas_origin: [f32; 2],
    pub canvas_size: [f32; 2],
}

/// The canvas rows the name sits in: the bottom 12 of 48.
const BAND: [f32; 2] = [36.0, 48.0];
/// RA2 HD's type size.
const SIZE: f32 = 10.0;
/// Room left and right of the name, in canvas pixels.
const MARGIN: f32 = 1.5;
/// RA2 HD's outline width.
const OUTLINE: f32 = 0.75;

/// Each atlas piece's name, from the cameos' entries: `pieces` are the
/// atlas's piece rectangles, `entries` each named cameo's `(type, uv origin,
/// canvas size, crop origin)` with the atlas's size, `name` a type's rank and
/// text. Retail shares one cameo between types (the Aircraft Carrier's with
/// the campaign-only Vladimir's Dreadnought, the Demolition Truck's with the
/// civilian truck), so a piece takes the name of its lowest-ranked claimants
/// (the buildable ones), whatever order the atlas's maps give; when those
/// disagree (the placeholder cameo every unpictured type shows), it takes
/// none.
pub fn piece_names(
    pieces: &[[u32; 4]],
    atlas_size: [u32; 2],
    entries: impl Iterator<Item = (String, [f32; 2], [f32; 2], [f32; 2])>,
    name: impl Fn(&str) -> Option<(u8, String)>,
) -> Vec<Option<CameoName>> {
    struct Held {
        rank: u8,
        type_id: String,
        name: CameoName,
        disputed: bool,
    }
    let index: HashMap<[u32; 2], usize> = pieces
        .iter()
        .enumerate()
        .map(|(i, piece)| ([piece[0], piece[1]], i))
        .collect();
    let mut held: Vec<Option<Held>> = Vec::new();
    held.resize_with(pieces.len(), || None);
    for (type_id, uv_origin, canvas_size, crop_origin) in entries {
        let at = [
            (uv_origin[0] * atlas_size[0] as f32).round() as u32,
            (uv_origin[1] * atlas_size[1] as f32).round() as u32,
        ];
        let Some(&piece) = index.get(&at) else {
            continue;
        };
        let Some((rank, text)) = name(&type_id).map(|(rank, text)| (rank, text.trim().to_owned()))
        else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        let mut disputed = false;
        if let Some(other) = &mut held[piece] {
            if other.rank < rank {
                continue;
            }
            if other.rank == rank {
                disputed = other.disputed || other.name.text != text;
                if other.type_id <= type_id {
                    other.disputed = disputed;
                    continue;
                }
            }
        }
        let name = CameoName {
            text,
            canvas_origin: [-crop_origin[0], -crop_origin[1]],
            canvas_size,
        };
        held[piece] = Some(Held {
            rank,
            type_id,
            name,
            disputed,
        });
    }
    held.into_iter()
        .map(|held| held.filter(|held| !held.disputed).map(|held| held.name))
        .collect()
}

/// The side words a cameo name starts with that the cameo leaves out to
/// save room (owner decision): Allied and Soviet in English, Simplified and
/// Traditional Chinese.
const SIDE_WORDS: [&str; 6] = [
    "Allied ",
    "Soviet ",
    // "Allied", Simplified and Traditional Chinese.
    "\u{76df}\u{519b}",
    "\u{76df}\u{8ecd}",
    // "Soviet", Simplified and Traditional Chinese.
    "\u{82cf}\u{8054}",
    "\u{8607}\u{806f}",
];

/// Yuri's word, which only names that are not a person's leave out: "Yuri
/// Prime" and "Yuri Clone" would lose their meaning. Longest first.
const YURI_WORDS: [&str; 4] = [
    "Yuri\u{b4}s ",
    "Yuri's ",
    "Yuri ",
    // "Yuri", Chinese.
    "\u{5c24}\u{91cc}",
];

/// `text` without a leading side word, unless that is all it says; an
/// infantry type's (`person`) keeps Yuri's.
pub fn short_name(text: &str, person: bool) -> &str {
    let yuri: &[&str] = if person { &[] } else { &YURI_WORDS };
    SIDE_WORDS
        .iter()
        .chain(yuri)
        .find_map(|word| text.strip_prefix(word))
        .map(str::trim_start)
        .filter(|rest| !rest.is_empty())
        .unwrap_or(text)
}

/// A one-line name narrower than this share of the type size goes on two
/// lines where it can break, at most [`TWO_LINES`] px.
const WRAP_BELOW: f32 = 0.85;
const TWO_LINES: f32 = 8.5;

/// The size `text` takes to fit `room` (both at `factor`), at most `SIZE`.
fn fitted(font: swash::FontRef<'_>, text: &str, room: f32, factor: f32) -> f32 {
    let wide = advance(font, text, SIZE * factor);
    if wide > room && wide > 0.0 {
        SIZE * room / wide
    } else {
        SIZE
    }
}

/// `text` broken in two where its halves come out most even: at a space,
/// or between any two letters of a Chinese name with none.
fn halves(font: swash::FontRef<'_>, text: &str) -> Option<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let spaced = chars.contains(&' ');
    if !spaced && !super::ra2hd_result_banner::is_han(text) {
        return None;
    }
    (1..chars.len())
        .filter(|&at| !spaced || chars[at] == ' ')
        .map(|at| {
            let first = chars[..at].iter().collect::<String>().trim().to_owned();
            let second = chars[at..].iter().collect::<String>().trim().to_owned();
            let longer = advance(font, &first, SIZE).max(advance(font, &second, SIZE));
            (longer, first, second)
        })
        .filter(|(_, first, second)| !first.is_empty() && !second.is_empty())
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, first, second)| (first, second))
}

/// Letter `name` onto `rgba`, a piece scaled to `factor` times its pixels
/// (`width` x `height` there). False when it could not be lettered.
pub fn letter(
    rgba: &mut [u8],
    width: usize,
    height: usize,
    factor: f32,
    name: &CameoName,
    faces: &mut Faces,
) -> bool {
    if rgba.len() != width * height * 4 {
        log::warn!(
            "cameo name {:?}: piece of {} bytes is not {width}x{height}",
            name.text,
            rgba.len()
        );
        return false;
    }
    let Some((data, index)) = faces.get(&name.text) else {
        return false;
    };
    let Some(font) = swash::FontRef::from_index(data, index) else {
        return false;
    };
    let room = (name.canvas_size[0] - 2.0 * MARGIN) * factor;
    let one = fitted(font, &name.text, room, factor);
    let two = (one < WRAP_BELOW * SIZE)
        .then(|| halves(font, &name.text))
        .flatten()
        .map(|(first, second)| {
            let size = fitted(font, &first, room, factor)
                .min(fitted(font, &second, room, factor))
                .min(TWO_LINES);
            (size, first, second)
        })
        .filter(|(size, ..)| *size > one);
    let centre = (name.canvas_origin[0] + name.canvas_size[0] / 2.0) * factor;
    let lines: Vec<(String, f32, f32)> = match two {
        // Two lines: the second's descenders at the canvas's foot, the first
        // a line above it.
        Some((size, first, second)) => {
            let bottom = name.canvas_origin[1] + BAND[1] - size * 0.28 - 0.5;
            vec![
                (first, size, (bottom - size * 1.08) * factor),
                (second, size, bottom * factor),
            ]
        }
        // One line: the band's middle, lifted by half the type's cap height
        // (about 0.7 of its size) so the letters sit centred in it.
        None => {
            let middle = name.canvas_origin[1] + (BAND[0] + BAND[1]) / 2.0;
            vec![(name.text.clone(), one, (middle + one * 0.36) * factor)]
        }
    };
    let canvas = [width as u32, height as u32];
    let masks: Vec<_> = lines
        .iter()
        .map(|(text, size, baseline)| {
            let draw = |embolden| {
                coverage(
                    font,
                    text,
                    canvas,
                    size * factor,
                    centre,
                    *baseline,
                    embolden,
                )
                .0
            };
            (draw(0.0), draw(OUTLINE * factor))
        })
        .collect();
    for (_, outline) in &masks {
        for (at, pixel) in rgba.chunks_exact_mut(4).enumerate() {
            over(pixel, [0, 0, 0], outline[at]);
        }
    }
    for (fill, _) in &masks {
        for (at, pixel) in rgba.chunks_exact_mut(4).enumerate() {
            over(pixel, [255, 255, 255], fill[at]);
        }
    }
    true
}

/// The width of `text` at `size` px.
fn advance(font: swash::FontRef<'_>, text: &str, size: f32) -> f32 {
    let metrics = font.glyph_metrics(&[]).scale(size);
    text.chars()
        .map(|c| font.charmap().map(c))
        .filter(|&glyph| glyph != 0)
        .map(|glyph| metrics.advance_width(glyph))
        .sum()
}

/// The system's condensed Latin face, where it has one.
const NARROW: &str = "/System/Library/Fonts/Supplemental/Arial Narrow.ttf";

/// Rows at the bottom of a 48-row retail cameo that hold its own name.
const RETAIL_NAME_ROWS: usize = 11;

/// Cover the retail name in the bottom rows of a `width` x `height` cameo
/// scaled by `factor` (one with no RA2 HD picture): the rows above are
/// mirrored down over it and darkened towards the bottom edge, so the
/// lettered name reads as on an HD cameo.
pub fn cover_retail_name(rgba: &mut [u8], width: usize, height: usize, factor: usize) {
    let band = RETAIL_NAME_ROWS * factor;
    if rgba.len() != width * height * 4 || height <= 2 * band {
        return;
    }
    let top = height - band;
    let row = width * 4;
    for line in top..height {
        let mirrored = 2 * top - line - 1;
        let shade = 1.0 - 0.45 * (line - top + 1) as f32 / band as f32;
        let (above, below) = rgba.split_at_mut(line * row);
        let source = &above[mirrored * row..][..row];
        for (dst, src) in below[..row].chunks_exact_mut(4).zip(source.chunks_exact(4)) {
            for channel in 0..3 {
                dst[channel] = (f32::from(src[channel]) * shade).round() as u8;
            }
            dst[3] = dst[3].max(src[3]);
        }
    }
}

/// The faces names are lettered in (the narrow Latin one first), each read from disk on its first use
/// and kept for the rest of one lettering pass.
#[derive(Default)]
pub struct Faces {
    narrow: Option<Option<(Vec<u8>, usize)>>,
    latin: Option<Option<(Vec<u8>, usize)>>,
    han: Option<Option<(Vec<u8>, usize)>>,
}

impl Faces {
    /// The first face with every letter of `text`: its bytes and its index
    /// in a collection. None leaves the cameo its retail name.
    fn get(&mut self, text: &str) -> Option<(&[u8], usize)> {
        let whole = |face: &Option<(Vec<u8>, usize)>| {
            face.as_ref().is_some_and(|(data, index)| {
                swash::FontRef::from_index(data, *index)
                    .is_some_and(|font| super::ra2hd_result_banner::has_all_letters(font, text))
            })
        };
        let han = super::ra2hd_result_banner::is_han(text);
        let narrow = !han
            && whole(
                self.narrow
                    .get_or_insert_with(|| std::fs::read(NARROW).ok().map(|data| (data, 0))),
            );
        let cell = if narrow {
            &mut self.narrow
        } else if han {
            &mut self.han
        } else {
            &mut self.latin
        };
        cell.get_or_insert_with(|| {
            face_for(text).map(|(data, index)| (data.into_owned(), index))
        });
        cell.as_ref()?
            .as_ref()
            .filter(|_| narrow || cell.as_ref().is_some_and(&whole))
            .map(|(data, index)| (data.as_slice(), *index))
    }

    /// Whether some face here letters `text` whole.
    pub fn letters(&mut self, text: &str) -> bool {
        self.get(text).is_some()
    }
}

/// RA2 HD fork (tools/ra2hd/README.md, topic 37): the object types whose own
/// cameo does not load, so the sidebar shows the stock placeholder for them
/// (`sidebar_cameo_atlas::render_cameo`'s order: a declared cameo picture,
/// Ares's PCX cameo, then `<Cameo>.SHP`). Civilian buildings and a few
/// unbuildable side types (the construction yards, `NAPSYB`, whose
/// `PSYBICON` no mix holds); the trainer's All Technology leaves them off
/// the strip.
pub fn iconless_types(
    rules: &crate::rules::ruleset::RuleSet,
    assets: &crate::assets::asset_manager::AssetManager,
) -> std::collections::HashSet<String> {
    rules
        .building_ids
        .iter()
        .chain(&rules.infantry_ids)
        .chain(&rules.vehicle_ids)
        .chain(&rules.aircraft_ids)
        .filter(|type_id| {
            let image = rules
                .object(type_id)
                .map_or_else(|| type_id.to_string(), |object| object.image.clone());
            let art = rules.art();
            let own = art.resolve_declared_cameo_pictures(type_id, &image)[0].is_some()
                || rules.ares() && art.resolve_declared_pcx_cameos(type_id, &image)[0].is_some()
                || art
                    .resolve_declared_cameo_id(type_id, &image)
                    .filter(|cameo| !cameo.eq_ignore_ascii_case("XXICON"))
                    .is_some_and(|cameo| assets.get_ref(&format!("{cameo}.SHP")).is_some());
            !own
        })
        .cloned()
        .collect()
}

#[cfg(all(test, tests_render_a_r))]
mod ra2hd_cameo_names_tests {
    use super::*;

    #[test]
    fn a_retail_name_is_covered_by_the_picture_above_it() {
        let (w, h, factor) = (4, 48, 1);
        let mut rgba = vec![0u8; w * h * 4];
        for line in 0..h {
            let value = if line >= h - RETAIL_NAME_ROWS {
                255
            } else {
                100
            };
            for pixel in rgba[line * w * 4..][..w * 4].chunks_exact_mut(4) {
                pixel.copy_from_slice(&[value, value, value, 255]);
            }
        }
        cover_retail_name(&mut rgba, w, h, factor);
        let at = |line: usize| rgba[line * w * 4];
        assert_eq!(at(h - RETAIL_NAME_ROWS - 1), 100);
        assert!(at(h - RETAIL_NAME_ROWS) <= 100);
        assert!(at(h - 1) < at(h - RETAIL_NAME_ROWS));
    }

    #[test]
    fn each_piece_takes_its_cameos_name_once() {
        let pieces = [[0, 0, 60, 48], [60, 0, 60, 48]];
        let entries = vec![
            ("MTNK".to_owned(), [0.0, 0.0], [60.0, 48.0], [0.0, 0.0]),
            ("SHAD".to_owned(), [0.5, 0.0], [60.0, 48.0], [0.0, 2.0]),
            ("NONE".to_owned(), [0.25, 0.0], [60.0, 48.0], [0.0, 0.0]),
        ];
        let names = piece_names(&pieces, [120, 48], entries.into_iter(), |id| {
            Some((0, format!(" {id} name ")))
        });
        assert_eq!(names[0].as_ref().unwrap().text, "MTNK name");
        assert_eq!(names[1].as_ref().unwrap().canvas_origin, [0.0, -2.0]);
    }

    #[test]
    fn a_shared_cameo_takes_its_buildable_types_name() {
        let pieces = [[0, 0, 60, 48]];
        let entry = |id: &str| (id.to_owned(), [0.0, 0.0], [60.0, 48.0], [0.0, 0.0]);
        let rank = |id: &str| match id {
            "CARRIER" | "DTRUCK" => 0,
            _ => 1,
        };
        for order in [["VLAD", "CARRIER"], ["CARRIER", "VLAD"]] {
            let names = piece_names(&pieces, [60, 48], order.map(entry).into_iter(), |id| {
                Some((rank(id), id.to_owned()))
            });
            assert_eq!(names[0].as_ref().unwrap().text, "CARRIER");
        }
        for order in [["DOG", "YDOG"], ["YDOG", "DOG"]] {
            let names = piece_names(&pieces, [60, 48], order.map(entry).into_iter(), |_| {
                Some((0, "Attack Dog".to_owned()))
            });
            assert_eq!(names[0].as_ref().unwrap().text, "Attack Dog");
        }
        for order in [["TRUCKB", "TRUCKA", "BUS"], ["BUS", "TRUCKA", "TRUCKB"]] {
            let names = piece_names(&pieces, [60, 48], order.map(entry).into_iter(), |id| {
                Some((rank(id), id.to_owned()))
            });
            assert!(names[0].is_none());
        }
    }

    #[test]
    fn side_words_are_left_out_but_by_yuris_people() {
        assert_eq!(short_name("Allied War Factory", false), "War Factory");
        assert_eq!(short_name("Soviet Barracks", false), "Barracks");
        let barracks = "\u{76df}\u{519b}\u{5175}\u{8425}";
        assert_eq!(short_name(barracks, false), "\u{5175}\u{8425}");
        let barracks = "\u{8607}\u{806f}\u{5175}\u{71df}";
        assert_eq!(short_name(barracks, false), "\u{5175}\u{71df}");
        assert_eq!(
            short_name("Yuri\u{b4}s Command Center", false),
            "Command Center"
        );
        assert_eq!(short_name("Yuri Barracks", false), "Barracks");
        let barracks = "\u{5c24}\u{91cc}\u{5175}\u{8425}";
        assert_eq!(short_name(barracks, false), "\u{5175}\u{8425}");
        assert_eq!(short_name("Yuri Prime", true), "Yuri Prime");
        assert_eq!(short_name("Allied", false), "Allied");
        assert_eq!(short_name("Alliedx", false), "Alliedx");
    }

    #[test]
    fn a_long_name_goes_on_two_lines_reaching_higher() {
        let (w, h) = (120, 96);
        let top = |text: &str| {
            let mut rgba = vec![128u8; w * h * 4];
            let name = CameoName {
                text: text.to_owned(),
                canvas_origin: [0.0, 0.0],
                canvas_size: [60.0, 48.0],
            };
            assert!(letter(&mut rgba, w, h, 2.0, &name, &mut Faces::default()));
            (0..h)
                .find(|&y| (0..w).any(|x| rgba[(y * w + x) * 4] != 128))
                .unwrap()
        };
        assert!(top("Air Force Command Headquarters") + 8 < top("Barracks"));
    }

    #[test]
    fn the_name_lands_in_the_bottom_band_in_white_over_black() {
        let (w, h) = (120, 96);
        let mut rgba = vec![128u8; w * h * 4];
        let name = CameoName {
            text: "Grizzly Tank".to_owned(),
            canvas_origin: [0.0, 0.0],
            canvas_size: [60.0, 48.0],
        };
        letter(&mut rgba, w, h, 2.0, &name, &mut Faces::default());
        let changed = |rows: std::ops::Range<usize>| {
            rows.flat_map(|y| (0..w).map(move |x| (y * w + x) * 4))
                .filter(|&at| rgba[at] != 128)
                .count()
        };
        assert_eq!(changed(0..70), 0, "nothing above the band");
        assert!(changed(70..96) > 100, "the name is lettered in the band");
        let white = rgba.chunks_exact(4).filter(|p| p[0] > 240).count();
        let black = rgba.chunks_exact(4).filter(|p| p[0] < 20).count();
        assert!(white > 20 && black > 20);
    }
}
