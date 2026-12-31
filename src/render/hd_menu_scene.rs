//! RA2 HD fork, phase 2 (W1.4): the main menu's HD radar scene.
//!
//! VERA's wide main menu keeps the retail movie in its 4:3 shape and fills
//! the space beside it with a blurred copy. RA2 HD draws its main menu as one
//! redrawn radar picture covering the whole space left of the side panel, in
//! any window shape (`HdMenuScene.tsx` in RA2 HD). With the HD interface on
//! and the wide menus laid out, the fork draws that scene there instead of
//! the movie, its blurred copy and the parent background:
//!
//! - the plate, darkened as RA2 HD's sRGB filter darkens it;
//! - the lit plate through a sweep turning once in [`SWEEP_SECONDS`], its
//!   leading edge bright and its tail fading over [`SWEEP_TAIL_DEGREES`];
//! - the edition's logo over both.
//!
//! The three pictures per edition come from the RA2HD mod's
//! `hd_art/ui/menu` (`phase2/tools/convert_menu_scene.py` bakes them from RA2
//! HD's art); without them the menu keeps VERA's wide page. The scene covers
//! its area as RA2 HD's `xMidYMid slice` does: scaled to fill, centred, the
//! longer axis cut. Presentation only.

use std::path::{Path, PathBuf};

use wgpu::util::DeviceExt;

use crate::render::batch::{BatchRenderer, BatchTexture, SpriteInstance};
use crate::render::gpu::GpuContext;
use crate::ui::shell::geom::RectPx;

/// The scene's authored size, RA2 HD's `viewBox`.
const SCENE: (u32, u32) = (1672, 941);
/// One turn of the sweep, RA2 HD's `hd-radar-sweep` animation.
pub const SWEEP_SECONDS: f32 = 14.0;
/// How far behind its leading edge the sweep fades out.
pub const SWEEP_TAIL_DEGREES: f32 = 120.0;

/// Which edition's scene: Red Alert 2's logo on its plate, or Yuri's
/// Revenge's badge on the clean plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edition {
    RedAlert2,
    YurisRevenge,
}

impl Edition {
    fn prefix(self) -> &'static str {
        match self {
            Self::RedAlert2 => "ra2",
            Self::YurisRevenge => "yr",
        }
    }
}

/// The folder of the scene's pictures in the selected mod.
fn folder() -> Option<PathBuf> {
    crate::map::source::mod_dir().map(|dir| dir.join("hd_art").join("ui").join("menu"))
}

struct Target {
    texture: wgpu::Texture,
    batch: BatchTexture,
}

pub struct HdMenuScene {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniforms: wgpu::Buffer,
    target: Option<Target>,
    started: crate::util::time::Instant,
}

impl HdMenuScene {
    /// The scene of `edition` from the selected mod; None where the mod has
    /// no such pictures (or they do not read).
    pub fn load(gpu: &GpuContext, edition: Edition) -> Option<Self> {
        let dir = folder()?;
        let read = |name: &str| read_picture(&dir, &format!("{}-{name}.png", edition.prefix()));
        let (dark, lit, logo) = (read("dark")?, read("lit")?, read("logo")?);
        let device = gpu.device();
        let views = [dark, lit, logo].map(|rgba| {
            device
                .create_texture_with_data(
                    gpu.queue(),
                    &wgpu::TextureDescriptor {
                        label: Some("HD menu scene picture"),
                        size: wgpu::Extent3d {
                            width: SCENE.0,
                            height: SCENE.1,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8UnormSrgb,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING,
                        texture_binding_view_dimension: None,
                        view_formats: &[],
                    },
                    wgpu::util::TextureDataOrder::LayerMajor,
                    &rgba,
                )
                .create_view(&Default::default())
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("HD menu scene sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("HD menu scene uniforms"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("HD menu scene layout"),
            entries: &[
                texture_entry(0),
                texture_entry(1),
                texture_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HD menu scene bind group"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&views[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: uniforms.as_entire_binding(),
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("HD menu scene shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("HD menu scene pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HD menu scene pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        log::info!("HD menu scene: {} from {}", edition.prefix(), dir.display());
        Some(Self {
            pipeline,
            bind_group,
            uniforms,
            target: None,
            started: crate::util::time::Instant::now(),
        })
    }

    /// Draw this frame's scene into a target the size of `area`, which
    /// [`Self::instance`] then puts on the page.
    pub fn encode(
        &mut self,
        gpu: &GpuContext,
        batch: &BatchRenderer,
        encoder: &mut wgpu::CommandEncoder,
        area: RectPx,
    ) {
        let (width, height) = (area.w.max(1) as u32, area.h.max(1) as u32);
        let resized = self.target.as_ref().is_none_or(|target| {
            target.texture.width() != width || target.texture.height() != height
        });
        if resized {
            let texture = gpu.device().create_texture(&wgpu::TextureDescriptor {
                label: Some("HD menu scene target"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                texture_binding_view_dimension: None,
                view_formats: &[],
            });
            let batch = batch.batch_texture_for(gpu.device(), &texture);
            self.target = Some(Target { texture, batch });
        }
        let Some(target) = &self.target else {
            return;
        };
        let turn = (self.started.elapsed().as_secs_f32() / SWEEP_SECONDS).fract();
        let values = [width as f32, height as f32, turn, 0.0];
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        gpu.queue().write_buffer(&self.uniforms, 0, &bytes);
        let view = target.texture.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("HD menu scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// The last encoded scene's texture and its quad over `area` at
    /// `depth`; None before the first [`Self::encode`].
    pub fn instance(
        &self,
        area: RectPx,
        depth: f32,
    ) -> Option<(&BatchTexture, SpriteInstance)> {
        let target = self.target.as_ref()?;
        let instance = SpriteInstance {
            position: [area.x as f32, area.y as f32],
            size: [area.w as f32, area.h as f32],
            uv_origin: [0.0, 0.0],
            uv_size: [1.0, 1.0],
            depth,
            tint: [1.0, 1.0, 1.0],
            alpha: 1.0,
            ..Default::default()
        };
        Some((&target.batch, instance))
    }
}

/// Where the frontend keeps the scene: loaded on the first frame that asks
/// for an edition, again when the edition changes, and not retried for one
/// whose pictures are missing.
#[derive(Default)]
pub struct HdMenuSceneSlot {
    scene: Option<HdMenuScene>,
    tried: Option<Edition>,
}

impl HdMenuSceneSlot {
    /// The scene of `edition`, loading it if this slot has not tried yet.
    pub fn get(&mut self, gpu: &GpuContext, edition: Edition) -> Option<&mut HdMenuScene> {
        if self.tried != Some(edition) {
            self.tried = Some(edition);
            self.scene = HdMenuScene::load(gpu, edition);
        }
        self.scene.as_mut()
    }

    /// The scene already loaded, to put on the page after [`Self::get`].
    pub fn loaded(&self) -> Option<&HdMenuScene> {
        self.scene.as_ref()
    }
}

/// `name` in `dir` as RGBA at [`SCENE`]'s size; None, logged, otherwise.
fn read_picture(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let path = dir.join(name);
    // RA2 HD fork (topic 50): packed HD art folders.
    let image = match crate::render::ra2hd_packed_image::open(&path) {
        Ok(image) => image.into_rgba8(),
        Err(error) => {
            log::warn!("HD menu scene: {}: {error}", path.display());
            return None;
        }
    };
    if image.dimensions() != SCENE {
        log::warn!(
            "HD menu scene: {} is {:?}, not {SCENE:?}",
            path.display(),
            image.dimensions()
        );
        return None;
    }
    Some(image.into_raw())
}

/// The scene's shader: a full-target triangle, each pixel mapped onto the
/// scene as RA2 HD's `xMidYMid slice` maps it.
pub const SHADER: &str = r#"
struct Scene {
    // The target's size in pixels, then the sweep's turn (0..1).
    size: vec2<f32>,
    turn: f32,
    _pad: f32,
};

@group(0) @binding(0) var dark_plate: texture_2d<f32>;
@group(0) @binding(1) var lit_plate: texture_2d<f32>;
@group(0) @binding(2) var logo: texture_2d<f32>;
@group(0) @binding(3) var picture_sampler: sampler;
@group(0) @binding(4) var<uniform> scene: Scene;

const SCENE_SIZE: vec2<f32> = vec2<f32>(1672.0, 941.0);
// The radar's centre in the scene, which the sweep turns about.
const CENTRE: vec2<f32> = vec2<f32>(836.0, 438.0);
// A little above both editions' logos.
const LOGO_TOP: f32 = 145.0;
// The sweep's leading edge at turn 0, in degrees clockwise from +x (y down).
const LEAD_START: f32 = 170.0;
const TAIL: f32 = 120.0;
// How far the leading edge's blur reaches, in degrees.
const EDGE: f32 = 1.5;
// The lit plate's share where the sweep is full.
const LIT: f32 = 0.88;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VertexOut;
    out.position = vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let cover = max(scene.size.x / SCENE_SIZE.x, scene.size.y / SCENE_SIZE.y);
    // Centred, but on a page wider than about 3:1 no lower than the logo.
    let shown = scene.size / cover;
    var corner = (SCENE_SIZE - shown) * 0.5;
    corner.y = min(corner.y, LOGO_TOP);
    let point = in.position.xy / cover + corner;
    let uv = point / SCENE_SIZE;
    let dark = textureSample(dark_plate, picture_sampler, uv).rgb;
    let lit = textureSample(lit_plate, picture_sampler, uv).rgb;
    let mark = textureSample(logo, picture_sampler, uv);
    let offset = point - CENTRE;
    let angle = degrees(atan2(offset.y, offset.x));
    let lead = LEAD_START + scene.turn * 360.0;
    let behind = ((lead - angle) % 360.0 + 360.0) % 360.0;
    let fade = 1.0 - clamp(behind / TAIL, 0.0, 1.0);
    let sweep = fade * fade * smoothstep(0.0, EDGE, behind);
    var colour = mix(dark, lit, LIT * sweep);
    colour = mix(colour, mark.rgb, mark.a);
    return vec4<f32>(colour, 1.0);
}
"#;

#[cfg(all(test, tests_render_a_r))]
mod tests {
    /// The scene's shader parses and validates.
    #[test]
    fn the_menu_scene_shader_validates() {
        let module = naga::front::wgsl::parse_str(super::SHADER).expect("parses");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("validates");
    }
}
