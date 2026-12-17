//! RA2 HD fork, phase 3 (W2.2): Yuri's Revenge briefing text around the
//! projection.
//!
//! Retail draws a YR mission's loading briefing in one box capped at 400
//! pixels, over the hologram projection the loading picture shows on its
//! right. RA2 HD (the Electron app, `CampaignBriefingLayout.ts`) narrows the
//! box to 319 pixels and flows the lines around the projection's left edge:
//! the beam from the projector at the top right (x 339) to the frame's left
//! edge and back, with a six-pixel margin. The edge's three numbers per
//! mission are the Electron app's `interface-hd.json` `loading.layout.projection`
//! values; this module keeps them.
//!
//! With the HD menus on, a YR mission's briefing is broken into lines whose
//! widths follow that edge ([`BriefingShape::lines`]); each line draws on its
//! own with a backing strip, the strips tiling the retail backing's area.
//! RA2 missions and the plain game keep the retail box. Presentation only.

use crate::render::bit_font::BitFont;

/// The box's widest line (Electron: the 319-pixel briefing box).
const BOX_WIDTH: i32 = 319;
/// The projector's x on the page: the box's right edge at the top.
const PROJECTOR_X: f32 = 339.0;
/// The beam's top and bottom on the page.
const BEAM_TOP: f32 = 60.0;
const BEAM_TOP_EDGE: f32 = 94.0;
const BEAM_BOTTOM: f32 = 380.0;
/// `shape-margin`.
const MARGIN: f32 = 6.0;

/// Per mission (Electron `projection`): the frame's left edge `left`, where
/// it starts (`upper`) and ends (`lower`), in the 800x520 picture's space.
const PROJECTIONS: [(&str, [i32; 3]); 14] = [
    ("all01", [244, 142, 179]),
    ("all02", [246, 141, 178]),
    ("all03", [232, 103, 140]),
    ("all04", [245, 141, 178]),
    ("all05", [235, 271, 308]),
    ("all06", [241, 100, 137]),
    ("all07", [244, 303, 340]),
    ("sov01", [244, 141, 178]),
    ("sov02", [246, 96, 133]),
    ("sov03", [239, 100, 137]),
    ("sov04", [243, 140, 177]),
    ("sov05", [243, 303, 340]),
    ("sov06", [239, 99, 136]),
    ("sov07", [241, 109, 146]),
];

/// A YR mission's briefing shape, in authored page pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BriefingShape {
    /// The briefing's top left on the authored page.
    origin: [i32; 2],
    /// The projection frame's left edge on the page and its top and bottom.
    edge_x: i32,
    edge_top: i32,
    edge_bottom: i32,
}

/// The shape for a briefing whose CSF key is `briefing_key` (YR keys end in
/// `md`, as `LoadBrief:ALL01md`) at `origin` on an 800-wide authored page,
/// or None for every other briefing.
pub fn shape(briefing_key: &str, origin: [i32; 2], wide_800: bool) -> Option<BriefingShape> {
    let key = briefing_key.to_ascii_lowercase();
    let mission = key.strip_prefix("loadbrief:")?.strip_suffix("md")?;
    let [left, upper, lower] = PROJECTIONS
        .iter()
        .find(|(name, _)| mission.starts_with(name))?
        .1;
    // The picture starts 40 pixels down the page; the Electron path's x is
    // 20 pixels left of the page's (its origin is the briefing's).
    wide_800.then_some(BriefingShape {
        origin,
        edge_x: left - 8,
        edge_top: upper + 40,
        edge_bottom: lower + 40,
    })
}

impl BriefingShape {
    /// The authored top left of the briefing.
    pub fn origin(&self) -> [i32; 2] {
        self.origin
    }

    /// The projection's left edge at page row `y`, or None where the beam
    /// does not reach.
    fn edge_at(&self, y: f32) -> Option<f32> {
        let (edge_x, top, bottom) = (
            self.edge_x as f32,
            self.edge_top as f32,
            self.edge_bottom as f32,
        );
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t.clamp(0.0, 1.0);
        if !(BEAM_TOP..=BEAM_BOTTOM).contains(&y) {
            None
        } else if y <= BEAM_TOP_EDGE {
            Some(PROJECTOR_X)
        } else if y <= top {
            Some(lerp(
                PROJECTOR_X,
                edge_x,
                (y - BEAM_TOP_EDGE) / (top - BEAM_TOP_EDGE),
            ))
        } else if y <= bottom {
            Some(edge_x)
        } else {
            Some(lerp(
                edge_x,
                PROJECTOR_X,
                (y - bottom) / (BEAM_BOTTOM - bottom),
            ))
        }
    }

    /// The widest a line from page row `top` to `bottom` may be.
    fn width_between(&self, top: f32, bottom: f32) -> u32 {
        let mut width = BOX_WIDTH as f32;
        let steps = 8;
        for step in 0..=steps {
            let y = top + (bottom - top) * step as f32 / steps as f32;
            if let Some(edge) = self.edge_at(y) {
                width = width.min(edge - MARGIN - self.origin[0] as f32);
            }
        }
        width.max(40.0) as u32
    }

    /// `text` broken into lines that fit the shape, each with its measured
    /// width, one `line_height` apart.
    pub fn lines(&self, font: &BitFont, text: &str) -> Vec<(String, u32)> {
        let line_height = font.cell_height().max(1.0);
        let top = self.origin[1] as f32;
        wrap(
            text,
            |index| {
                let y = top + index as f32 * line_height;
                self.width_between(y, y + line_height)
            },
            |line| font.text_width(line),
        )
    }
}

/// Whether a line may break before `ch` (after the previous character).
fn breaks_before(previous: char, ch: char) -> bool {
    let cjk =
        |c: char| ('\u{2e80}'..='\u{9fff}').contains(&c) || ('\u{f900}'..='\u{ffef}').contains(&c);
    // Closing punctuation, the closing quotes, the ellipsis, the dash and
    // the middle dot never start a line (so `……` and `——` stay whole);
    // opening punctuation and the opening quotes never end one.
    let closing = "，。、！？；：．）」』】〉》〕〗〙〛］｝”’…—·・～％‰,.!?;:)]}%";
    let opening = "（「『【〈《〔〖〘〚［｛“‘([{";
    if closing.contains(ch) || opening.contains(previous) {
        return false;
    }
    previous == ' ' || cjk(ch) || cjk(previous)
}

/// Greedy wrap: each paragraph (`\n`, or a literal `\n` sequence) fills its
/// lines up to `width(line index)`, breaking after a space or between CJK
/// characters, and a word wider than its line breaks where it must.
fn wrap(
    text: &str,
    width: impl Fn(usize) -> u32,
    measure: impl Fn(&str) -> u32,
) -> Vec<(String, u32)> {
    let text = text.replace("\\n", "\n").replace('\r', "");
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let chars: Vec<char> = paragraph.chars().collect();
        let mut start = 0;
        if chars.is_empty() {
            lines.push((String::new(), 0));
            continue;
        }
        while start < chars.len() {
            let limit = width(lines.len());
            let mut end = start;
            let mut last_break = None;
            while end < chars.len() {
                let candidate: String = chars[start..=end].iter().collect();
                if measure(candidate.trim_end()) > limit && end > start {
                    break;
                }
                if end + 1 < chars.len() && breaks_before(chars[end], chars[end + 1]) {
                    last_break = Some(end + 1);
                }
                end += 1;
            }
            let cut = if end >= chars.len() {
                chars.len()
            } else {
                last_break.filter(|&at| at > start).unwrap_or(end)
            };
            let line: String = chars[start..cut].iter().collect();
            let line = line.trim_end().to_owned();
            let measured = measure(&line);
            lines.push((line, measured));
            start = cut;
            while start < chars.len() && chars[start] == ' ' {
                start += 1;
            }
        }
    }
    lines
}

#[cfg(all(test, tests_app_frontend_pages))]
mod tests {
    use super::*;

    fn monospace(line: &str) -> u32 {
        line.chars().count() as u32 * 10
    }

    #[test]
    fn only_yr_briefings_get_a_shape() {
        assert!(shape("LoadBrief:ALL01md", [20, 60], true).is_some());
        assert!(shape("LoadBrief:SOV06md", [20, 60], true).is_some());
        assert!(shape("LoadBrief:All01", [20, 60], true).is_none(), "RA2");
        assert!(
            shape("LoadBrief:ALL01md", [20, 60], false).is_none(),
            "640 page"
        );
    }

    #[test]
    fn the_lines_narrow_beside_the_projection_frame() {
        let all01 = shape("LoadBrief:ALL01md", [20, 60], true).unwrap();
        // Top of the beam: the projector's x less the margin.
        assert_eq!(all01.width_between(60.0, 75.0), 313);
        // Beside the frame (x 236 on the page from y 182 to 219).
        assert_eq!(all01.width_between(190.0, 205.0), 210);
        // Below the beam the whole box.
        assert_eq!(all01.width_between(400.0, 415.0), BOX_WIDTH as u32);
    }

    #[test]
    fn words_wrap_at_spaces_to_each_lines_width() {
        let lines = wrap(
            "aaa bbb ccc ddd",
            |i| if i == 0 { 75 } else { 200 },
            monospace,
        );
        let texts: Vec<_> = lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(texts, ["aaa bbb", "ccc ddd"]);
        assert_eq!(lines[0].1, 70);
    }

    #[test]
    fn cjk_breaks_between_characters_but_not_before_closing_punctuation() {
        let lines = wrap("盟军指挥官，你好", |_| 50, monospace);
        let texts: Vec<_> = lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(texts, ["盟军指挥", "官，你好"]);
    }

    #[test]
    fn closing_quotes_the_ellipsis_the_dash_and_the_dot_never_start_a_line() {
        for mark in ['”', '’', '…', '—', '·'] {
            let lines = wrap(&format!("盟军指挥{mark}你好"), |_| 40, monospace);
            let texts: Vec<_> = lines.iter().map(|(t, _)| t.clone()).collect();
            assert_eq!(
                texts,
                ["盟军指".to_owned(), format!("挥{mark}你好")],
                "{mark}"
            );
        }
        // A doubled ellipsis or dash stays whole, with the character before it.
        for marks in ["……", "——"] {
            let lines = wrap(&format!("盟军指{marks}好"), |_| 40, monospace);
            let texts: Vec<_> = lines.iter().map(|(t, _)| t.clone()).collect();
            assert_eq!(
                texts,
                ["盟军".to_owned(), format!("指{marks}好")],
                "{marks}"
            );
        }
    }

    #[test]
    fn opening_marks_never_end_a_line() {
        for (open, close) in [
            ('“', '”'),
            ('‘', '’'),
            ('（', '）'),
            ('「', '」'),
            ('《', '》'),
        ] {
            let lines = wrap(&format!("盟军指{open}你好{close}"), |_| 40, monospace);
            let texts: Vec<_> = lines.iter().map(|(t, _)| t.clone()).collect();
            assert_eq!(
                texts,
                ["盟军指".to_owned(), format!("{open}你好{close}")],
                "{open}"
            );
        }
    }

    #[test]
    fn unbreakable_runs_and_narrow_lines_still_make_progress() {
        // No break is allowed inside the run: it is cut where it must be.
        let lines = wrap("…………………", |_| 30, monospace);
        let texts: Vec<_> = lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(texts, ["………", "………", "…"]);
        // A line narrower than one character still takes one.
        let lines = wrap("“盟军”", |_| 5, monospace);
        let texts: Vec<_> = lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(texts, ["“", "盟", "军", "”"]);
    }

    #[test]
    fn paragraphs_and_literal_newlines_start_new_lines() {
        let lines = wrap("one\\ntwo\nthree", |_| 500, monospace);
        let texts: Vec<_> = lines.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(texts, ["one", "two", "three"]);
    }
}
