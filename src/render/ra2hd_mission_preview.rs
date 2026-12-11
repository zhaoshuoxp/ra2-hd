//! RA2 HD fork, phase 3 (tools/ra2hd/README.md, topic 34): the mission
//! browser's picture of the selected mission.
//!
//! The RA2 HD Electron browser (`CampaignMissionList.tsx`) shows the
//! selected mission's loading page beside the list. The HD pack holds one
//! picture per mission, `hd_art/pack/missions/<map>.png` (`all01umd.png`;
//! made by `phase3/tools/make_mission_thumbs.py` from the composed HD
//! loading pages, 800x520 in shape). The page reads the selected mission's
//! as the selection changes and keeps it until the next change; a mission
//! without one shows the panel's dark ground. Presentation only.

use crate::render::batch::{BatchRenderer, BatchTexture, SpriteInstance};
use crate::render::gpu::GpuContext;
use crate::ui::shell::geom::RectPx;

/// The picture of one mission, or that it has none.
pub(crate) struct MissionPreview {
    name: String,
    texture: Option<BatchTexture>,
}

impl MissionPreview {
    /// `slot` holds the picture named `name` (`None`: no mission selected).
    pub(crate) fn prepare(
        slot: &mut Option<Self>,
        gpu: &GpuContext,
        batch: &BatchRenderer,
        name: Option<String>,
    ) {
        let Some(name) = name else {
            *slot = None;
            return;
        };
        if slot.as_ref().is_some_and(|preview| preview.name == name) {
            return;
        }
        let texture = open(gpu, batch, &name);
        *slot = Some(Self { name, texture });
    }

    /// The picture's texture, when the pack has one.
    pub(crate) fn texture(&self) -> Option<&BatchTexture> {
        self.texture.as_ref()
    }

    /// The picture filling `window` (window pixels).
    pub(crate) fn quad(window: RectPx, depth: f32) -> SpriteInstance {
        SpriteInstance {
            position: [window.x as f32, window.y as f32],
            size: [window.w as f32, window.h as f32],
            uv_origin: [0.0, 0.0],
            uv_size: [1.0, 1.0],
            depth,
            tint: [1.0; 3],
            alpha: 1.0,
            ..Default::default()
        }
    }
}

fn open(gpu: &GpuContext, batch: &BatchRenderer, name: &str) -> Option<BatchTexture> {
    let path = crate::render::hd_art::pack_subdir("missions")?.join(name);
    if !crate::assets::ra2hd_packed_files::is_file(&path) {
        return None;
    }
    let image = match crate::render::ra2hd_packed_image::open(&path) {
        Ok(image) => image.into_rgba8(),
        Err(error) => {
            log::warn!("Mission picture {} is unreadable: {error}", path.display());
            return None;
        }
    };
    let (w, h) = image.dimensions();
    if w.max(h) > gpu.device().limits().max_texture_dimension_2d {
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
    Some(texture)
}
