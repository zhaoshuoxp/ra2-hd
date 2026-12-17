//! RA2 HD fork, phase 1: edge smoothing of the battlefield composition.
//!
//! Presentation only (nothing reaches `sim/`, saves, replays or the network).
//! The native blitters keep their binary coverage, so Z, picking, sorting and
//! the packed composition are unchanged; an FXAA pass over the tactical
//! viewport (`edge_smooth.wgsl`) then blends colour across the stair-stepped
//! silhouettes. It runs after the world's bodies and before debug overlays,
//! fog and the UI, so text and the sidebar stay sharp.
//!
//! Off unless `VERA20K_EDGE_SMOOTH=1` (read once); off leaves the frame
//! byte-identical to upstream while the camera sits on whole world pixels.
//!
//! The same pass scrolls by target pixels: the world camera is rounded to
//! whole world pixels (`BatchRenderer::update_cameras`), a step of `zoom`
//! target pixels, so a moving view steps unevenly (at 200% and 165 Hz,
//! 2 and 4 pixels in turn). The pass shifts the finished battlefield by the
//! rounding's remainder in whole target pixels, reading inside the tactical
//! rect (the edge pixels repeat for the remainder's width), with or without
//! the smoothing. RA2 HD fork, phase 2: the shift runs after the objects'
//! Extras (health strips, brackets), which then scroll with their objects;
//! the smoothing stays before them. Later layers (lasers, beacons, the band
//! box, fog, the UI) draw after it, unshifted: the fog edge can sit up to
//! half a world pixel off.

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether edge smoothing is on for this process.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("VERA20K_EDGE_SMOOTH").is_some_and(|value| value == "1");
        if on {
            log::info!("Edge smoothing: on (VERA20K_EDGE_SMOOTH=1)");
        }
        on
    })
}

struct Resources {
    group: wgpu::BindGroup,
    params: wgpu::Buffer,
    pipeline: wgpu::RenderPipeline,
    scratch: wgpu::Texture,
    format: wgpu::TextureFormat,
    extent: wgpu::Extent3d,
}

/// The process's one edge smoothing pass.
#[cfg(not(target_arch = "wasm32"))]
pub fn pass() -> &'static EdgeSmoothPass {
    static PASS: OnceLock<EdgeSmoothPass> = OnceLock::new();
    PASS.get_or_init(|| EdgeSmoothPass {
        resources: Mutex::new(None),
    })
}

/// The edge smoothing pass of the thread that renders. wgpu's objects are
/// neither `Send` nor `Sync` on wasm32, so the pass cannot sit in a shared
/// static there; each thread that asks leaks one of its own (the browser
/// renders on its main thread only).
#[cfg(target_arch = "wasm32")]
pub fn pass() -> &'static EdgeSmoothPass {
    thread_local! {
        static PASS: &'static EdgeSmoothPass = Box::leak(Box::new(EdgeSmoothPass {
            resources: Mutex::new(None),
        }));
    }
    PASS.with(|pass| *pass)
}

pub struct EdgeSmoothPass {
    resources: Mutex<Option<Resources>>,
}

impl EdgeSmoothPass {
    /// Shift `target` (its render view `view`) by `shift` target pixels
    /// inside `rect` (`[x, y, width, height]` in target pixels), smoothing
    /// it when `smooth`. A copy comes first because a pass cannot read the
    /// texture it draws to.
    #[allow(clippy::too_many_arguments)]
    pub fn encode(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::Texture,
        view: &wgpu::TextureView,
        rect: [u32; 4],
        shift: [f32; 2],
        smooth: bool,
    ) {
        let [x, y, width, height] = rect;
        if width == 0 || height == 0 {
            return;
        }
        self.ensure(device, target);
        let guard = lock(&self.resources);
        let Some(resources) = guard.as_ref() else {
            return;
        };
        let extent = resources.extent;
        let x = x.min(extent.width);
        let y = y.min(extent.height);
        let width = width.min(extent.width - x);
        let height = height.min(extent.height - y);
        if width == 0 || height == 0 {
            return;
        }
        let params: [f32; 8] = [
            shift[0],
            shift[1],
            if smooth { 1.0 } else { 0.0 },
            0.0,
            x as f32,
            y as f32,
            (x + width) as f32,
            (y + height) as f32,
        ];
        // The parameters go in through the encoder, not the queue: a queue
        // write lands before the whole submission, so a second pass in the
        // same frame (the shift after the Extras, `draw_passes`) would hand
        // its parameters to the first.
        let staging = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("Edge smoothing parameters (staging)"),
                contents: bytemuck::cast_slice(&params),
                usage: wgpu::BufferUsages::COPY_SRC,
            },
        );
        encoder.copy_buffer_to_buffer(&staging, 0, &resources.params, 0, 32);
        encoder.copy_texture_to_texture(
            target.as_image_copy(),
            resources.scratch.as_image_copy(),
            resources.extent,
        );
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Edge smoothing"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_scissor_rect(x, y, width, height);
        pass.set_pipeline(&resources.pipeline);
        pass.set_bind_group(0, &resources.group, &[]);
        pass.draw(0..3, 0..1);
    }

    fn ensure(&self, device: &wgpu::Device, target: &wgpu::Texture) {
        let format = target.format();
        let extent = target.size();
        let mut cached = lock(&self.resources);
        if cached
            .as_ref()
            .is_some_and(|resources| resources.format == format && resources.extent == extent)
        {
            return;
        }
        let scratch = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Edge smoothing snapshot"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            texture_binding_view_dimension: None,
            view_formats: &[],
        });
        let source_view = scratch.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Edge smoothing"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Edge smoothing"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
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
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Edge smoothing parameters"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Edge smoothing"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&source_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: params.as_entire_binding(),
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Edge smoothing"),
            source: wgpu::ShaderSource::Wgsl(include_str!("edge_smooth.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Edge smoothing"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Edge smoothing"),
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
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        *cached = Some(Resources {
            group,
            params,
            pipeline,
            scratch,
            format,
            extent,
        });
    }
}
