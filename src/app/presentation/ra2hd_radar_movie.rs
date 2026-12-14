//! RA2 HD fork (tools/ra2hd/README.md, topic 35): a radar transmission's HD
//! picture. The retail clip is painted into the radar housing's own
//! surface at its Bink size; with the HD movie pack's picture, the sidebar
//! draws that picture over the housing at the clip's place instead, at the
//! sidebar surface's pixels (the window's in a zoomed match), so its detail
//! is not lost in the housing's small surface.

use crate::app::presentation::state::MatchPresentationState;
use crate::render::batch::{BatchTexture, SpriteInstance};

/// The HD picture of the transmission playing, while the housing shows it.
pub fn texture(presentation: &MatchPresentationState) -> Option<&BatchTexture> {
    if !presentation
        .radar()
        .radar_anim()
        .is_some_and(|radar| radar.movie_ready_to_draw())
    {
        return None;
    }
    presentation.radar().radar_movies().ra2hd_surface()?.ra2hd_overlay()
}

/// The picture's quad over `housing`, the housing's own quad: the clip's
/// place in the housing (`SidebarChromeLayoutSpec::radar_movie_origin`) at
/// its Bink size.
pub fn instances(
    presentation: &MatchPresentationState,
    housing: &[SpriteInstance],
) -> Vec<SpriteInstance> {
    let (Some(quad), Some(_)) = (housing.first(), texture(presentation)) else {
        return Vec::new();
    };
    let Some(surface) = presentation.radar().radar_movies().ra2hd_surface() else {
        return Vec::new();
    };
    let origin = presentation.sidebar_layout_spec().radar_movie_origin();
    vec![SpriteInstance {
        position: [quad.position[0] + origin[0], quad.position[1] + origin[1]],
        size: [surface.width() as f32, surface.height() as f32],
        uv_origin: [0.0, 0.0],
        uv_size: [1.0, 1.0],
        depth: quad.depth,
        ..*quad
    }]
}
