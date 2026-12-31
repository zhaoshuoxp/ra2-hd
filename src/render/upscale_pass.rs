//! The match frame in the window.
//!
//! A match lays out its frame (battlefield, sidebar, messages, cursor) in
//! frame pixels: the window size divided by the Options zoom, in the window's
//! shape or the original 4:3 (`ZoomGeometry`). The battlefield and the frame's
//! interface are drawn straight at the window's pixels, into a composition
//! the size of the frame's rect in the window (`ZoomGeometry::frame_size`):
//! the world camera's zoom is the wheel zoom times the Options scale, and the
//! UI camera scales frame pixels by the Options scale
//! (`BatchRenderer::update_match_camera`, `docs/en/zoom-one-pass.md`). This pass
//! holds that composition's depth ([`UpscalePass::depth_view`]) and puts the
//! finished composition in the window, centred between black bars
//! ([`UpscalePass::present`]). With the original 4:3 shape the frame is the
//! largest 4:3 rectangle that fits, so the pass runs even at 100%. The
//! front-end menus never come here: they fit the window on their own.
//!
//! The active-game shells (the pause menu and the like) still paint at frame
//! pixels into the pass's source target, and the pass scales that to the
//! window ([`UpscalePass::draw`]): a whole zoom (200%, 300%) copies each
//! source pixel as a block and stays sharp; a step between (150%) blends the
//! two source pixels a window pixel straddles by how much of it each covers,
//! so only the seams soften. A shell that paints over the retained match
//! composition takes it back at frame pixels ([`UpscalePass::shrink`]).
//!
//! At an Options zoom between whole steps (178%) the world's blits snap to
//! window pixels unevenly: sprites shimmer as the camera scrolls and the
//! seams between ground pieces open into lines. Then the pass can hold a
//! larger composition instead ([`WholeZoom`]): the frame is drawn at a scale
//! that makes the world camera's zoom whole (200%), and
//! [`UpscalePass::resample`] integrates it down to the frame's rect in the
//! window, where `present` puts it.
//!
//! Depends on: `render/gpu.rs` (GpuContext), `render/scaled_copy.rs` (the copy)
//! and the Zoom setting's geometry (`ui::main_menu_dialogs::options::ZoomGeometry`).

use super::gpu::GpuContext;
use super::scaled_copy::{ScaledSurface, create_color_target, create_depth_target};
use crate::ui::main_menu_dialogs::options::ZoomGeometry;

/// A match composition larger than the frame's rect in the window, so the
/// world camera's zoom is whole: `scale` composition pixels per frame pixel,
/// `size` the composition. [`UpscalePass::resample`] takes it to the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WholeZoom {
    pub size: (u32, u32),
    pub scale: f32,
}

/// Composition pixels a whole zoom may add, as a factor of the frame's rect
/// on each axis. Past it the zoom rounds down instead, and the resample
/// enlarges.
const WHOLE_ZOOM_MAX_GROWTH: f32 = 1.5;

/// Zoomed out past this growth of a 1x composition the frame draws at the
/// camera's own zoom: the wheel reaches 1/128, where a 1x composition would
/// be many times the window on each axis.
const WHOLE_ZOOM_MAX_OUT: f32 = 2.0;

/// The largest composition edge a whole zoom draws, within every backend's
/// texture limit.
const WHOLE_ZOOM_MAX_EDGE: u32 = 8192;

impl WholeZoom {
    /// The whole zoom for a frame of `geometry` at `wheel_zoom`, the wheel's
    /// zoom, or `None` when the camera's zoom (the wheel's times the Options
    /// scale) is already whole. The camera zoom rounds up, so the resample
    /// shrinks and keeps the HD art's detail, unless that would grow the
    /// composition past [`WHOLE_ZOOM_MAX_GROWTH`]; then it rounds down.
    pub fn choose(geometry: ZoomGeometry, wheel_zoom: f32) -> Option<Self> {
        let zoom = wheel_zoom * geometry.scale();
        if !zoom.is_finite() || zoom <= 0.0 || (zoom - zoom.round()).abs() < 1e-3 {
            return None;
        }
        let mut whole = zoom.ceil();
        if whole / zoom > WHOLE_ZOOM_MAX_GROWTH {
            whole = zoom.floor().max(1.0);
        }
        if (whole - zoom).abs() < 1e-3 || whole / zoom > WHOLE_ZOOM_MAX_OUT + 1e-3 {
            return None;
        }
        // Composition pixels per frame pixel.
        let scale = whole / wheel_zoom;
        let size = (
            (geometry.src_width as f32 * scale).round().max(1.0) as u32,
            (geometry.src_height as f32 * scale).round().max(1.0) as u32,
        );
        (size.0 <= WHOLE_ZOOM_MAX_EDGE && size.1 <= WHOLE_ZOOM_MAX_EDGE)
            .then_some(Self { size, scale })
    }
}

/// GPU resources for the zoom pass.
pub struct UpscalePass {
    /// The active-game shells' frame, at frame pixels, scaled into the window.
    surface: ScaledSurface,
    /// The copy that takes a window-pixel composition back to frame pixels.
    /// Its own 1x1 target is never drawn; it copies other textures only.
    shrink: ScaledSurface,
    /// Depth for the match composition, the frame's rect in the window.
    // Kept with its view for GPU resource ownership.
    _composition_depth_texture: wgpu::Texture,
    composition_depth: wgpu::TextureView,
    /// The depth target's size: the composition's.
    composition_depth_size: (u32, u32),
    geometry: ZoomGeometry,
    /// The composition's whole zoom this frame, if any.
    whole: Option<WholeZoom>,
    /// The copy that integrates a whole-zoom composition down to the frame's
    /// rect in the window. Its own 1x1 target is never drawn.
    resample: ScaledSurface,
    /// The resampled frame, the frame's rect in the window, while a whole
    /// zoom draws.
    presented: Option<(wgpu::Texture, wgpu::TextureView)>,
}

impl UpscalePass {
    /// Create a pass for `geometry`'s frame in the window it was computed
    /// for.
    pub fn new(gpu: &GpuContext, geometry: ZoomGeometry) -> Self {
        let surface = ScaledSurface::new(
            gpu.device(),
            "Zoom",
            gpu.surface_format(),
            (geometry.src_width, geometry.src_height),
            None,
        );
        let shrink = ScaledSurface::new(
            gpu.device(),
            "Zoom shrink",
            gpu.surface_format(),
            (1, 1),
            None,
        );
        let resample = ScaledSurface::new(
            gpu.device(),
            "Whole zoom",
            gpu.surface_format(),
            (1, 1),
            None,
        );
        let (_composition_depth_texture, composition_depth) =
            create_depth_target(gpu.device(), "Match composition", geometry.frame_size());
        let pass = Self {
            surface,
            shrink,
            _composition_depth_texture,
            composition_depth,
            composition_depth_size: geometry.frame_size(),
            geometry,
            whole: None,
            resample,
            presented: None,
        };
        pass.place(gpu);
        pass
    }

    pub fn geometry(&self) -> ZoomGeometry {
        self.geometry
    }

    /// Follow a new window size or zoom.
    pub fn set_geometry(&mut self, gpu: &GpuContext, geometry: ZoomGeometry) {
        if geometry == self.geometry {
            return;
        }
        self.surface
            .resize(gpu.device(), (geometry.src_width, geometry.src_height));
        self.geometry = geometry;
        // The next match frame chooses its whole zoom again.
        self.whole = None;
        self.presented = None;
        self.fit_depth(gpu, geometry.frame_size());
        self.place(gpu);
    }

    /// Draw the next match frame at `whole`'s zoom, or straight at the
    /// window's pixels with `None`.
    pub fn set_whole_zoom(&mut self, gpu: &GpuContext, whole: Option<WholeZoom>) {
        if whole == self.whole {
            return;
        }
        let frame = self.geometry.frame_size();
        self.fit_depth(gpu, whole.map_or(frame, |whole| whole.size));
        match whole {
            Some(whole) => {
                if self
                    .presented
                    .as_ref()
                    .is_none_or(|(texture, _)| (texture.width(), texture.height()) != frame)
                {
                    self.presented = Some(create_color_target(
                        gpu.device(),
                        "Whole zoom frame",
                        gpu.surface_format(),
                        frame,
                    ));
                }
                // Composition pixel (0, 0) at the frame's; each covers the
                // window's scale over the composition's.
                self.resample.place(
                    gpu.queue(),
                    (0.0, 0.0),
                    self.geometry.scale() / whole.scale,
                    false,
                );
            }
            None => self.presented = None,
        }
        self.whole = whole;
    }

    /// The match composition's size: the frame's rect in the window, or the
    /// whole zoom's.
    pub fn composition_size(&self) -> (u32, u32) {
        self.whole
            .map_or_else(|| self.geometry.frame_size(), |whole| whole.size)
    }

    /// Composition pixels per frame pixel.
    pub fn composition_scale(&self) -> f32 {
        self.whole
            .map_or_else(|| self.geometry.scale(), |whole| whole.scale)
    }

    /// The finished frame at the window's pixels, while a whole zoom draws:
    /// what [`Self::resample`] made.
    pub fn presented_texture(&self) -> Option<&wgpu::Texture> {
        self.presented.as_ref().map(|(texture, _)| texture)
    }

    /// Integrate `source`, the finished whole-zoom composition, down to the
    /// frame's rect in the window ([`Self::presented_texture`]). Nothing
    /// without a whole zoom.
    pub fn resample(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Texture,
    ) {
        let Some((texture, view)) = self.presented.as_ref() else {
            return;
        };
        let bind_group = self.resample.bind_group_for(device, source);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Whole zoom resample"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.resample.draw(
            &mut pass,
            Some(&bind_group),
            [0, 0, texture.width(), texture.height()],
        );
    }

    fn fit_depth(&mut self, gpu: &GpuContext, size: (u32, u32)) {
        if size != self.composition_depth_size {
            (self._composition_depth_texture, self.composition_depth) =
                create_depth_target(gpu.device(), "Match composition", size);
            self.composition_depth_size = size;
        }
    }

    /// The shells' source texture, at frame pixels.
    pub fn color_texture(&self) -> &wgpu::Texture {
        self.surface.color_texture()
    }

    /// Depth for the match composition: the frame's rect in the window.
    pub fn depth_view(&self) -> &wgpu::TextureView {
        &self.composition_depth
    }

    /// Source render width.
    pub fn src_width(&self) -> u32 {
        self.geometry.src_width
    }

    /// Source render height.
    pub fn src_height(&self) -> u32 {
        self.geometry.src_height
    }

    /// Zoom the shells' source texture into `target_view`, a window-sized
    /// target.
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, target_view: &wgpu::TextureView) {
        self.draw_from(encoder, target_view, None);
    }

    /// Zoom a retained frame-pixel `source` (an active-game shell's
    /// cursor-free composition) the same way. Used only for a requested
    /// screenshot or a modal over it; ordinary frames keep the persistent
    /// bind group.
    pub fn draw_texture(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Texture,
        target_view: &wgpu::TextureView,
    ) {
        let bind_group = self.surface.bind_group_for(device, source);
        self.draw_from(encoder, target_view, Some(&bind_group));
    }

    /// Put `source`, a match composition at the window's pixels (the frame's
    /// rect there), into the window-sized `destination` at the frame's
    /// origin, with black outside it. A whole-pixel copy: nothing resamples.
    pub fn present(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Texture,
        destination: &wgpu::Texture,
    ) {
        let view = destination.create_view(&Default::default());
        drop(clear_pass(encoder, &view, "Zoom bars"));
        let (x, y) = self.geometry.origin;
        let width = source.width().min(destination.width().saturating_sub(x));
        let height = source.height().min(destination.height().saturating_sub(y));
        if width == 0 || height == 0 {
            return;
        }
        encoder.copy_texture_to_texture(
            source.as_image_copy(),
            wgpu::TexelCopyTextureInfo {
                origin: wgpu::Origin3d { x, y, z: 0 },
                ..destination.as_image_copy()
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Draw `source`, a match composition at the window's pixels, into the
    /// frame-sized top-left corner of `destination` at frame pixels: the
    /// retained match under a shell that paints over it at frame pixels
    /// (`screenshot::PresentedFrameCache::encode_previous_composition`). The
    /// copy integrates the window pixels each frame pixel covers; the rest of
    /// `destination` is left as it is.
    pub fn shrink(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Texture,
        destination: &wgpu::Texture,
    ) {
        let bind_group = self.shrink.bind_group_for(device, source);
        let view = destination.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Zoom shrink"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let width = self.geometry.src_width.min(destination.width());
        let height = self.geometry.src_height.min(destination.height());
        self.shrink
            .draw(&mut pass, Some(&bind_group), [0, 0, width, height]);
    }

    fn draw_from(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        source: Option<&wgpu::BindGroup>,
    ) {
        // The window outside the frame is black.
        let mut pass = clear_pass(encoder, target_view, "Zoom Pass");
        let (x, y) = self.geometry.origin;
        let (width, height) = self.geometry.frame_size();
        self.surface.draw(&mut pass, source, [x, y, width, height]);
    }

    fn place(&self, gpu: &GpuContext) {
        let geometry = self.geometry;
        self.surface.place(
            gpu.queue(),
            (geometry.origin.0 as f32, geometry.origin.1 as f32),
            geometry.scale(),
            geometry.is_sharp(),
        );
        // At 100% (the 4:3 bars only) the shrink is a whole-pixel copy.
        self.shrink.place(
            gpu.queue(),
            (0.0, 0.0),
            1.0 / geometry.scale(),
            geometry.percent == 100,
        );
    }
}

/// A pass over `view` that clears it to black.
fn clear_pass<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    label: &'static str,
) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// A frame rect at `scale` composition pixels per frame pixel, cut to
/// `target` (the app's `RendererState::frame_to_composition`).
pub fn scale_frame_rect(
    scale: f32,
    (target_width, target_height): (u32, u32),
    (x, y, width, height): (u32, u32, u32, u32),
) -> [u32; 4] {
    let edge = |v: u32, limit: u32| ((v as f32 * scale).round() as u32).min(limit);
    let left = edge(x, target_width);
    let top = edge(y, target_height);
    let right = edge(x.saturating_add(width), target_width);
    let bottom = edge(y.saturating_add(height), target_height);
    [left, top, right - left, bottom - top]
}

#[cfg(all(test, tests_render_s_z))]
mod tests {
    use super::*;
    use crate::ui::main_menu_dialogs::options::FrameShape;

    #[test]
    fn a_whole_zoom_is_left_alone() {
        let geometry = ZoomGeometry::new(2560, 1600, 200, FrameShape::Window);
        assert_eq!(WholeZoom::choose(geometry, 1.0), None);
        let geometry = ZoomGeometry::new(2560, 1600, 100, FrameShape::Window);
        assert_eq!(WholeZoom::choose(geometry, 2.0), None);
        assert_eq!(WholeZoom::choose(geometry, 1.0), None);
    }

    #[test]
    fn a_zoom_between_whole_steps_rounds_up_to_a_larger_composition() {
        // 178% wheel zoom in a 2560x1600 window: the camera draws at 200%.
        let geometry = ZoomGeometry::new(2560, 1600, 100, FrameShape::Window);
        let whole = WholeZoom::choose(geometry, 1.78).unwrap();
        assert!((whole.scale * 1.78 - 2.0).abs() < 1e-4);
        assert_eq!(whole.size, (2876, 1798));
        // 178% Options zoom: the frame's 1438x898 pixels at 2.
        let geometry = ZoomGeometry::new(2560, 1600, 178, FrameShape::Window);
        let whole = WholeZoom::choose(geometry, 1.0).unwrap();
        assert_eq!(whole.scale, 2.0);
        assert_eq!(
            whole.size,
            (geometry.src_width * 2, geometry.src_height * 2)
        );
    }

    #[test]
    fn a_zoom_just_past_a_whole_step_rounds_down() {
        // 110%: 200% would grow the composition 1.8 times on each axis.
        let geometry = ZoomGeometry::new(2560, 1600, 110, FrameShape::Window);
        let whole = WholeZoom::choose(geometry, 1.0).unwrap();
        assert_eq!(whole.scale, 1.0);
        assert_eq!(whole.size, (geometry.src_width, geometry.src_height));
    }

    #[test]
    fn far_out_the_frame_draws_at_the_cameras_zoom() {
        let geometry = ZoomGeometry::new(2560, 1440, 100, FrameShape::Window);
        let half = WholeZoom::choose(geometry, 0.5).unwrap();
        assert_eq!(half.size, (5120, 2880));
        assert_eq!(WholeZoom::choose(geometry, 0.49), None);
        assert_eq!(WholeZoom::choose(geometry, 0.289), None);
        assert_eq!(WholeZoom::choose(geometry, 1.0 / 128.0), None);
    }

    #[test]
    fn an_oversized_composition_is_drawn_straight() {
        let geometry = ZoomGeometry::new(7680, 4320, 100, FrameShape::Window);
        assert_eq!(WholeZoom::choose(geometry, 1.78), None);
    }
}
