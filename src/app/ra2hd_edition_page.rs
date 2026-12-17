//! RA2 HD fork, phase 2 (owner's Q3): the RA2HD app's startup edition page.
//!
//! RA2 HD opens on a page that asks which game to play, Red Alert 2 or
//! Yuri's Revenge (`EditionSelect.tsx`): the two box covers with their names,
//! a language choice and the copyright lines. The RA2HD app's edition picker
//! (`util::ra2hd_app`, a window that skips the intro) shows the same page
//! over the main menu as soon as the menu comes up, and it never closes
//! there: a pick of either edition saves it and starts the game copy in it,
//! as the main menu's edition switch starts the game again
//! (`App::confirm_edition_switch`, docs/en/ra2-mode.md). The game copy
//! never shows the page and has no edition switch; leaving it starts the
//! picker again (owner, 2026-12-05). A language button puts the interface
//! language in use at once, as the Options page's list does, and keeps it.
//!
//! The page is composed on the CPU at the window's size, in RA2 HD's colours
//! and proportions, from the mod's `hd_art/ui/edition` covers and its labels
//! (`HD:ChooseEdition` and the others, RA2 HD's own, which
//! `phase2/tools/convert_text.py` writes into the mod's language files),
//! lettered in the HD text's faces (`render::ra2hd_result_banner`). It draws
//! as one picture over the menu, the hovered or focused card's gold frame
//! over it, and the software cursor on top. Keys: Left and Right move the
//! focus, which starts on the edition in use, Enter or Space picks it, 1 and
//! 2 pick Red Alert 2 or Yuri's Revenge. Outside the RA2HD app nothing
//! changes; `VERA20K_RA2HD_EDITION_PAGE=1` shows the page anyway, for checks.
//! Presentation and the saved edition and language only.

use std::path::PathBuf;

use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::render::batch::{BatchTexture, SpriteInstance};
use crate::render::ra2hd_result_banner::{coverage, face_for, over};

/// What the pointer or the keys can pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// Red Alert 2 (true) or Yuri's Revenge.
    Edition(bool),
    /// A language, by its tag.
    Language(usize),
}

/// A rectangle in window pixels: x, y, width, height.
type Rect = [f32; 4];

fn contains(rect: Rect, [x, y]: [f32; 2]) -> bool {
    x >= rect[0] && y >= rect[1] && x < rect[0] + rect[2] && y < rect[1] + rect[3]
}

/// The page composed for a window size and a language.
struct Composed {
    key: (u32, u32, String),
    texture: BatchTexture,
    targets: Vec<(Target, Rect)>,
    /// The cards' frame width, in window pixels.
    frame: f32,
}

/// The page's state: open from startup until a pick.
#[derive(Default)]
pub struct EditionPage {
    open: bool,
    /// The main menu has drawn the page: it takes the pointer and the keys.
    shown: bool,
    cursor: [f32; 2],
    focus: Option<Target>,
    /// The language tags the buttons offer, in RA2 HD's order.
    languages: Vec<(String, String)>,
    composed: Option<Composed>,
    highlight: Option<BatchTexture>,
    /// A pick whose switch did not go through: the page comes back once the
    /// notice that says so is gone ([`EditionPage::resume`]).
    held: bool,
}

/// RA2 HD's language buttons, in its order.
const LANGUAGE_ORDER: [&str; 3] = ["zh-CN", "zh-TW", "en"];

impl EditionPage {
    /// The page a launch starts with: open in the RA2HD app's edition
    /// picker (owner, 2026-12-05), but not in a capture unless
    /// `VERA20K_RA2HD_EDITION_PAGE=1`.
    pub fn at_startup(capture: bool) -> Self {
        let forced = std::env::var_os("VERA20K_RA2HD_EDITION_PAGE").is_some_and(|v| v == "1");
        let open = forced || (crate::util::ra2hd_app::picks() && !capture);
        if open {
            log::info!("RA2HD app: the startup edition page");
        }
        Self {
            open,
            ..Default::default()
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}

/// The mod's folder of the page's covers.
fn folder() -> Option<PathBuf> {
    crate::map::source::mod_dir().map(|dir| dir.join("hd_art").join("ui").join("edition"))
}

/// The languages the buttons offer: those the game has and the mod has text
/// for, in RA2 HD's order, as (tag, own name).
fn offered_languages() -> Vec<(String, String)> {
    let choices = crate::i18n::choices();
    let mod_dir = crate::map::source::mod_dir();
    LANGUAGE_ORDER
        .iter()
        .filter_map(|tag| {
            let choice = choices.iter().find(|c| c.tag.eq_ignore_ascii_case(tag))?;
            let has_text = mod_dir.as_ref().is_none_or(|dir| {
                dir.join("languages")
                    .join(format!("ra2hd.{tag}.yr.ini"))
                    .exists()
            });
            has_text.then(|| (choice.tag.clone(), choice.name.clone()))
        })
        .collect()
}

/// An RGBA canvas with the page's drawing helpers.
struct Canvas {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

fn hex(value: u32) -> [u8; 3] {
    [(value >> 16) as u8, (value >> 8) as u8, value as u8]
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgba: vec![255; width * height * 4],
        }
    }

    /// RA2 HD's backdrop: two soft glows over a near-black brown.
    fn backdrop(&mut self) {
        let (w, h) = (self.width as f32, self.height as f32);
        let glows = [
            ([0.25, 0.50], hex(0x52100e), 0.70),
            ([0.78, 0.45], hex(0x4b342a), 0.60),
        ];
        let base = hex(0x110b0a);
        for y in 0..self.height {
            for x in 0..self.width {
                let mut colour = base.map(f32::from);
                for (centre, glow, strength) in glows {
                    // An ellipse fading out at 60% of the farthest corner.
                    let dx = (x as f32 / w - centre[0]) / 0.75;
                    let dy = (y as f32 / h - centre[1]) / 0.5;
                    let t = ((dx * dx + dy * dy).sqrt() / 0.6).min(1.0);
                    let a = strength * (1.0 - t);
                    for (c, g) in colour.iter_mut().zip(glow) {
                        *c = *c * (1.0 - a) + f32::from(g) * a;
                    }
                }
                let at = (y * self.width + x) * 4;
                for (dst, c) in self.rgba[at..at + 3].iter_mut().zip(colour) {
                    *dst = c.round() as u8;
                }
            }
        }
    }

    fn fill(&mut self, rect: Rect, top: [u8; 3], bottom: [u8; 3]) {
        let [x0, y0, x1, y1] = self.clip(rect);
        let span = (y1 - y0).max(1) as f32;
        for y in y0..y1 {
            let t = (y - y0) as f32 / span;
            let colour: [u8; 3] = std::array::from_fn(|i| {
                (f32::from(top[i]) * (1.0 - t) + f32::from(bottom[i]) * t) as u8
            });
            for x in x0..x1 {
                let at = (y * self.width + x) * 4;
                self.rgba[at..at + 3].copy_from_slice(&colour);
            }
        }
    }

    /// A frame `width` wide inside `rect`.
    fn frame(&mut self, rect: Rect, width: f32, colour: [u8; 3]) {
        let [x, y, w, h] = rect;
        self.fill([x, y, w, width], colour, colour);
        self.fill([x, y + h - width, w, width], colour, colour);
        self.fill([x, y, width, h], colour, colour);
        self.fill([x + w - width, y, width, h], colour, colour);
    }

    fn clip(&self, [x, y, w, h]: Rect) -> [usize; 4] {
        let clamp = |v: f32, max: usize| (v.round().max(0.0) as usize).min(max);
        [
            clamp(x, self.width),
            clamp(y, self.height),
            clamp(x + w, self.width),
            clamp(y + h, self.height),
        ]
    }

    /// `picture` fitted inside `rect`, centred, keeping its shape.
    fn picture(&mut self, rect: Rect, picture: &image::RgbaImage) {
        let (pw, ph) = (picture.width() as f32, picture.height() as f32);
        let scale = (rect[2] / pw).min(rect[3] / ph);
        let (w, h) = ((pw * scale).round().max(1.0), (ph * scale).round().max(1.0));
        let x = rect[0] + (rect[2] - w) / 2.0;
        let y = rect[1] + (rect[3] - h) / 2.0;
        let scaled = image::imageops::resize(
            picture,
            w as u32,
            h as u32,
            image::imageops::FilterType::CatmullRom,
        );
        for (px, py, pixel) in scaled.enumerate_pixels() {
            let (tx, ty) = (x as i64 + i64::from(px), y as i64 + i64::from(py));
            if tx < 0 || ty < 0 || tx >= self.width as i64 || ty >= self.height as i64 {
                continue;
            }
            let at = (ty as usize * self.width + tx as usize) * 4;
            over(
                &mut self.rgba[at..at + 4],
                [pixel[0], pixel[1], pixel[2]],
                f32::from(pixel[3]) / 255.0,
            );
        }
    }

    /// `text` centred on `centre`, its baseline at `baseline`, `size` px
    /// high, `spacing` px between letters.
    fn text(
        &mut self,
        text: &str,
        size: f32,
        centre: f32,
        baseline: f32,
        colour: [u8; 3],
        bold: f32,
        spacing: f32,
    ) {
        let Some((data, index)) = face_for(text) else {
            return;
        };
        let Some(font) = swash::FontRef::from_index(&data, index) else {
            return;
        };
        let canvas = [self.width as u32, self.height as u32];
        let mut draw = |piece: &str, centre: f32| {
            let (mask, _) = coverage(font, piece, canvas, size, centre, baseline, bold);
            for (at, &a) in mask.iter().enumerate() {
                if a > 0.0 {
                    over(&mut self.rgba[at * 4..at * 4 + 4], colour, a);
                }
            }
        };
        if spacing <= 0.0 {
            draw(text, centre);
            return;
        }
        let advance = |c: char| {
            let glyph = font.charmap().map(c);
            font.glyph_metrics(&[]).scale(size).advance_width(glyph)
        };
        let total: f32 =
            text.chars().map(advance).sum::<f32>() + spacing * (text.chars().count() as f32 - 1.0);
        let mut pen = centre - total / 2.0;
        for c in text.chars() {
            let a = advance(c);
            draw(&c.to_string(), pen + a / 2.0);
            pen += a + spacing;
        }
    }

    fn text_width(text: &str, size: f32) -> f32 {
        let Some((data, index)) = face_for(text) else {
            return 0.0;
        };
        let Some(font) = swash::FontRef::from_index(&data, index) else {
            return 0.0;
        };
        let metrics = font.glyph_metrics(&[]).scale(size);
        text.chars()
            .map(|c| metrics.advance_width(font.charmap().map(c)))
            .sum()
    }
}

/// The page's labels in the language in use, RA2 HD's English where the
/// table lacks one.
struct Labels {
    heading: String,
    names: [String; 2],
    kinds: [String; 2],
    copyright: String,
}

impl Labels {
    fn read(strings: &crate::app::strings::Strings) -> Self {
        // RA2 HD fork (topic 45): "Red Alert 2 HD 1.0.0 (VERA20K 0.4.7)".
        let version = format!(
            "{} (VERA20K {})",
            crate::util::ra2hd_app::VERSION,
            env!("CARGO_PKG_VERSION")
        );
        Self {
            heading: strings.label("HD:ChooseEdition", "Choose your game"),
            names: [
                strings.label("HD:EditionRA2", "Red Alert 2"),
                strings.label("HD:EditionYR", "Yuri's Revenge"),
            ],
            kinds: [
                strings.label("HD:OriginalGame", "Original game"),
                strings.label("HD:Expansion", "Expansion"),
            ],
            copyright: strings
                .label(
                    "HD:StartupCopyright",
                    "Red Alert 2 HD %s\nOriginal game and trademarks: Electronic Arts Inc.\nOther content: respective rightsholders.",
                )
                .replace("%s", &version),
        }
    }
}

/// Compose the page at `width` x `height`, laid out as RA2 HD's CSS lays
/// it out on a window `height` px high (`EditionSelect.css`).
fn compose(
    width: u32,
    height: u32,
    labels: &Labels,
    languages: &[(String, String)],
    selected_language: &str,
    covers: &[Option<image::RgbaImage>; 2],
) -> (Vec<u8>, Vec<(Target, Rect)>, f32) {
    let (w, h) = (width as f32, height as f32);
    // CSS px: the page reads as RA2 HD's at a 900 px high window, narrowed
    // to fit a tall one.
    let u = (h / 900.0).min(w / 1100.0).max(0.4);
    let mut canvas = Canvas::new(width as usize, height as usize);
    canvas.backdrop();
    let gold = hex(0xe6c778);
    let ink = hex(0xf4ecd7);
    let line = hex(0x806f4b);
    let mut targets = Vec::new();

    // Measure from the top so the whole block sits centred.
    let cover_h = (0.43 * h).min(380.0 * u);
    let card_w = 350.0 * u;
    let gap = 64.0 * u;
    let caption_h = (17.0 + 28.0 + 6.0 + 18.0 + 19.0) * u;
    let card_h = cover_h + caption_h;
    let header_h = (15.0 + 10.0 + 40.0 + 16.0 + 32.0) * u;
    let notice_lines = labels.copyright.lines().count().max(1) as f32;
    let notice_h = (28.0 + 18.0) * u + notice_lines * 13.0 * 1.6 * u;
    let block = header_h + 40.0 * u + card_h + notice_h;
    let mut y = ((h - block) / 2.0).max(16.0 * u);
    let centre = w / 2.0;

    // The header: the gold line, the heading, the languages.
    canvas.text(
        "COMMAND & CONQUER",
        15.0 * u,
        centre,
        y + 13.0 * u,
        gold,
        0.0,
        15.0 * 0.22 * u,
    );
    y += 25.0 * u;
    canvas.text(
        &labels.heading,
        36.0 * u,
        centre,
        y + 34.0 * u,
        ink,
        0.25 * u,
        0.0,
    );
    y += 40.0 * u + 16.0 * u;
    let size = 17.0 * u;
    let pad = 14.0 * u;
    let widths: Vec<f32> = languages
        .iter()
        .map(|(_, name)| Canvas::text_width(name, size) + 2.0 * pad)
        .collect();
    let spacing = 8.0 * u;
    let total = widths.iter().sum::<f32>() + spacing * (widths.len().max(1) - 1) as f32;
    let mut x = centre - total / 2.0;
    for (index, ((tag, name), bw)) in languages.iter().zip(&widths).enumerate() {
        let rect = [x, y, *bw, 32.0 * u];
        let chosen = tag.eq_ignore_ascii_case(selected_language);
        canvas.fill(rect, hex(0x271614), hex(0x271614));
        canvas.frame(rect, u.max(1.0), if chosen { gold } else { line });
        canvas.text(
            name,
            size,
            x + bw / 2.0,
            y + 22.0 * u,
            if chosen { gold } else { ink },
            0.0,
            0.0,
        );
        targets.push((Target::Language(index), rect));
        x += bw + spacing;
    }
    y += 32.0 * u + 40.0 * u;

    // The two cards.
    let frame = (2.0 * u).max(1.0);
    let left = centre - (2.0 * card_w + gap) / 2.0;
    let card_colours = [
        (hex(0x37100c), hex(0x1b0c09), hex(0x4c251f), hex(0x270e0b)),
        (hex(0x332318), hex(0x19100f), hex(0x4e3624), hex(0x281a13)),
    ];
    for (index, ra2) in [true, false].into_iter().enumerate() {
        let x = left + index as f32 * (card_w + gap);
        let rect = [x, y, card_w, card_h];
        let (top, bottom, caption_top, caption_bottom) = card_colours[index];
        canvas.fill(rect, top, bottom);
        let pad = 10.0 * u;
        if let Some(cover) = &covers[index] {
            canvas.picture(
                [x + pad, y + pad, card_w - 2.0 * pad, cover_h - 2.0 * pad],
                cover,
            );
        }
        let caption = [x, y + cover_h, card_w, caption_h];
        canvas.fill(caption, caption_top, caption_bottom);
        canvas.fill(
            [x, y + cover_h, card_w, u.max(1.0)],
            hex(0x826947),
            hex(0x826947),
        );
        let title = 28.0 * u;
        let fit = |text: &str, size: f32| {
            let room = card_w - 20.0 * u;
            let wide = Canvas::text_width(text, size);
            if wide > room {
                size * room / wide
            } else {
                size
            }
        };
        canvas.text(
            &labels.names[index],
            fit(&labels.names[index], title),
            x + card_w / 2.0,
            y + cover_h + (17.0 + 24.0) * u,
            ink,
            0.25 * u,
            0.0,
        );
        canvas.text(
            &labels.kinds[index],
            fit(&labels.kinds[index], 16.0 * u),
            x + card_w / 2.0,
            y + cover_h + (17.0 + 28.0 + 6.0 + 14.0) * u,
            hex(0xcbb99c),
            0.0,
            0.0,
        );
        canvas.frame(rect, frame, line);
        targets.push((Target::Edition(ra2), rect));
    }
    y += card_h + 28.0 * u;

    // The notice: a rule and the copyright lines.
    let notice_w = (2.0 * card_w + gap).max(w.min(960.0 * u));
    canvas.fill(
        [centre - notice_w / 2.0, y, notice_w, u.max(1.0)],
        line,
        line,
    );
    y += 18.0 * u;
    for text in labels.copyright.lines() {
        let size = 13.0 * u;
        canvas.text(text, size, centre, y + size, hex(0xad9b83), 0.0, 0.0);
        y += size * 1.6;
    }
    (canvas.rgba, targets, frame)
}

/// The covers in the mod, RA2 HD's: Red Alert 2's, then Yuri's Revenge's.
fn read_covers() -> [Option<image::RgbaImage>; 2] {
    let dir = folder();
    ["ra2.png", "yr.png"].map(|name| {
        let path = dir.as_ref()?.join(name);
        match crate::render::ra2hd_packed_image::open(&path) {
            Ok(picture) => Some(picture.into_rgba8()),
            Err(error) => {
                log::warn!("RA2HD edition page: {}: {error}", path.display());
                None
            }
        }
    })
}

/// What the page made of a window event.
pub enum PageEvent {
    /// Not the page's: the event goes on to the menu.
    Passed,
    /// The page took it.
    Taken,
    /// The page took it: a pick of this language tag.
    Language(String),
    /// The page took it: a pick of Red Alert 2 (true) or Yuri's Revenge.
    Edition(bool),
}

impl EditionPage {
    /// Ready the open page for a `width` x `height` frame: compose it again
    /// when the size or the language changed. False when there is nothing
    /// to draw.
    pub fn prepare(
        &mut self,
        renderer: &crate::app::renderer_state::RendererState,
        strings: &crate::app::strings::Strings,
        ra2_mode: bool,
    ) -> bool {
        let gpu = &renderer.gpu;
        let (width, height) = (gpu.config().width, gpu.config().height);
        if !self.open || width == 0 || height == 0 {
            return false;
        }
        if self.languages.is_empty() {
            self.languages = offered_languages();
        }
        let language = crate::i18n::selected_language();
        let key = (width, height, language.clone());
        if self
            .composed
            .as_ref()
            .is_none_or(|composed| composed.key != key)
        {
            let labels = Labels::read(strings);
            let covers = read_covers();
            let (rgba, targets, frame) =
                compose(width, height, &labels, &self.languages, &language, &covers);
            let texture = renderer
                .batch_renderer
                .create_texture(gpu, &rgba, width, height);
            self.composed = Some(Composed {
                key,
                texture,
                targets,
                frame,
            });
        }
        if self.highlight.is_none() {
            self.highlight = Some(renderer.batch_renderer.create_texture(
                gpu,
                &[255, 255, 255, 255],
                1,
                1,
            ));
        }
        if self.focus.is_none() {
            self.focus = Some(Target::Edition(ra2_mode));
        }
        self.shown = true;
        true
    }

    /// The prepared page's draws: the page over the whole screen, then the
    /// gold frame round the card under the pointer (or the focused one).
    pub fn draws(&self) -> Option<[crate::app::frontend::shell_pass::TexturedDraw<'_>; 2]> {
        use crate::app::frontend::shell_pass::TexturedDraw;
        let (Some(composed), Some(highlight)) = (self.composed.as_ref(), self.highlight.as_ref())
        else {
            return None;
        };
        let (width, height) = (composed.key.0, composed.key.1);
        let quad = |rect: Rect, depth: f32, tint: [f32; 3]| SpriteInstance {
            position: [rect[0], rect[1]],
            size: [rect[2], rect[3]],
            uv_origin: [0.0, 0.0],
            uv_size: [1.0, 1.0],
            depth,
            tint,
            alpha: 1.0,
            ..Default::default()
        };
        let mut frames = Vec::new();
        let hovered = self.target_at_cursor();
        for (target, rect) in &composed.targets {
            let lit = matches!(target, Target::Edition(_))
                && (hovered == Some(*target) || (hovered.is_none() && self.focus == Some(*target)));
            if lit {
                let [x, y, w, h] = *rect;
                let f = composed.frame;
                let gold = [
                    0xe6 as f32 / 255.0,
                    0xc7 as f32 / 255.0,
                    0x78 as f32 / 255.0,
                ];
                for side in [
                    [x, y, w, f],
                    [x, y + h - f, w, f],
                    [x, y, f, h],
                    [x + w - f, y, f, h],
                ] {
                    frames.push(quad(side, 0.0004, gold));
                }
            }
        }
        Some([
            TexturedDraw {
                texture: &composed.texture,
                instances: vec![quad(
                    [0.0, 0.0, width as f32, height as f32],
                    0.0005,
                    [1.0; 3],
                )],
            },
            TexturedDraw {
                texture: highlight,
                instances: frames,
            },
        ])
    }

    fn target_at_cursor(&self) -> Option<Target> {
        let composed = self.composed.as_ref()?;
        composed
            .targets
            .iter()
            .find(|(_, rect)| contains(*rect, self.cursor))
            .map(|(target, _)| *target)
    }

    /// Give the open, shown page `event`; `ra2_mode` is the edition in use.
    pub fn window_event(&mut self, event: &WindowEvent, ra2_mode: bool) -> PageEvent {
        if !self.open || !self.shown {
            return PageEvent::Passed;
        }
        let picked = match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x as f32, position.y as f32];
                // The menu's own cursor follows too.
                return PageEvent::Passed;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.target_at_cursor(),
            WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } => None,
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                let focus = self.focus.unwrap_or(Target::Edition(ra2_mode));
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        self.focus = Some(Target::Edition(true));
                        None
                    }
                    PhysicalKey::Code(KeyCode::ArrowRight) => {
                        self.focus = Some(Target::Edition(false));
                        None
                    }
                    PhysicalKey::Code(KeyCode::Digit1 | KeyCode::Numpad1) => {
                        Some(Target::Edition(true))
                    }
                    PhysicalKey::Code(KeyCode::Digit2 | KeyCode::Numpad2) => {
                        Some(Target::Edition(false))
                    }
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space) => {
                        Some(focus)
                    }
                    _ => None,
                }
            }
            WindowEvent::KeyboardInput { .. } => None,
            _ => return PageEvent::Passed,
        };
        match picked {
            Some(Target::Language(index)) => self
                .languages
                .get(index)
                .map_or(PageEvent::Taken, |(tag, _)| {
                    PageEvent::Language(tag.clone())
                }),
            Some(Target::Edition(ra2)) => PageEvent::Edition(ra2),
            None => PageEvent::Taken,
        }
    }

    /// Close the page on a pick of `ra2`. True when the app must start
    /// again in it: always in the RA2HD app's edition picker, else when it
    /// is not the edition in use (`ra2_mode`).
    pub fn close_for_edition(&mut self, ra2: bool, ra2_mode: bool) -> bool {
        self.open = false;
        self.composed = None;
        if ra2 == ra2_mode && !crate::util::ra2hd_app::picks() {
            log::info!("RA2HD edition page: on in the edition in use");
            return false;
        }
        log::info!(
            "RA2HD edition page: starting again in {}",
            if ra2 { "Red Alert 2" } else { "Yuri's Revenge" }
        );
        true
    }

    /// The pick closed the page, but its switch did not go through (the
    /// edition or the play marker could not be written): the page comes back
    /// once its notice is gone, rather than leave a plain main menu.
    pub fn hold(&mut self) {
        self.held = true;
    }

    /// Bring a held page back once no notice (`notice_up`) is over the menu:
    /// the page draws over the menu's boxes and takes the input first, so it
    /// must not come back over its own notice.
    pub fn resume(&mut self, notice_up: bool) {
        if self.held && !notice_up {
            self.held = false;
            self.open = true;
        }
    }
}

#[cfg(all(test, tests_app_leaf))]
mod ra2hd_edition_page_tests {
    use super::*;

    fn labels() -> Labels {
        Labels {
            heading: "Choose your game".into(),
            names: ["Red Alert 2".into(), "Yuri's Revenge".into()],
            kinds: ["Original game".into(), "Expansion".into()],
            copyright: "Red Alert 2 HD (VERA20K 0)\nOriginal game".into(),
        }
    }

    #[test]
    fn the_cards_sit_side_by_side_with_the_languages_above() {
        let languages = vec![
            ("zh-CN".to_owned(), "A".to_owned()),
            ("en".to_owned(), "B".to_owned()),
        ];
        let (rgba, targets, _) = compose(1440, 900, &labels(), &languages, "en", &[None, None]);
        assert_eq!(rgba.len(), 1440 * 900 * 4);
        let rect = |t: Target| targets.iter().find(|(x, _)| *x == t).unwrap().1;
        let (ra2, yr) = (rect(Target::Edition(true)), rect(Target::Edition(false)));
        assert!(ra2[0] + ra2[2] < yr[0], "Red Alert 2 on the left");
        assert_eq!(ra2[1], yr[1]);
        assert!(rect(Target::Language(1))[1] < ra2[1], "the languages above");
        assert!(ra2[1] + ra2[3] < 900.0 && ra2[1] > 0.0);
        assert!(contains(ra2, [ra2[0] + 1.0, ra2[1] + 1.0]));
    }

    #[test]
    fn a_held_page_comes_back_once_its_notice_is_gone() {
        let mut page = EditionPage {
            open: true,
            shown: true,
            ..Default::default()
        };
        page.close_for_edition(true, false);
        assert!(!page.is_open());
        page.hold();
        page.resume(true);
        assert!(!page.is_open(), "not over its notice");
        page.resume(false);
        assert!(page.is_open());
        page.close_for_edition(true, false);
        page.resume(false);
        assert!(!page.is_open(), "a pick that went through stays closed");
    }

    #[test]
    fn a_small_window_keeps_the_page_inside() {
        let (_, targets, _) = compose(800, 600, &labels(), &[], "en", &[None, None]);
        for (_, [x, y, w, h]) in targets {
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 800.0 && y + h <= 600.0);
        }
    }
}
