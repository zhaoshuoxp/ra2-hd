//! VERA-only (RA2 HD fork, tools/ra2hd/README.md, topic 59): surface lines and points
//! drawn smooth at the zoomed surface's resolution.
use super::*;

const WHITE: u16 = 0xFFFF;

fn line(from: [i32; 2], to: [i32; 2], blend: SurfaceLineBlend) -> SurfaceDraw {
    SurfaceDraw::Line(SurfaceLine {
        from,
        to,
        z_adjust: [0, 0],
        blend,
    })
}

fn viewport(zoom: f32) -> SurfaceLineViewport {
    SurfaceLineViewport {
        camera: [0, 0],
        clip: [0, 0, 16, 10],
        z_origin_y: 0,
        zoom,
    }
}

fn stores(draw: SurfaceDraw, smooth: bool) -> Vec<([i32; 2], Operation)> {
    stores_in(draw, viewport(4.0), smooth)
}

fn stores_in(
    draw: SurfaceDraw,
    viewport: SurfaceLineViewport,
    smooth: bool,
) -> Vec<([i32; 2], Operation)> {
    let mut out = Vec::new();
    raster_draw(draw, viewport, [64, 40], smooth, [0.0; 2], &mut |ops| {
        out.extend_from_slice(ops)
    })
    .unwrap();
    out
}

/// How far, across its major axis, a store's ideal line passes from the
/// centre of its own pixel, in logical pixels.
fn miss(point: [i32; 2], op: &Operation) -> f32 {
    let centre = point.map(|v| v as f32 + 0.5);
    let ([fx, fy], [tx, ty]) = ([op.from_x, op.from_y], [op.to_x, op.to_y]);
    if op.shape == SHAPE_ROW {
        (fy + (centre[0] - fx) * (ty - fy) / (tx - fx) - centre[1]).abs()
    } else {
        (fx + (centre[1] - fy) * (tx - fx) / (ty - fy) - centre[0]).abs()
    }
}

/// Smooth, every store of a line carries the ideal line through its end
/// pixels' centres and its own pixel; off, none does.
#[test]
fn smooth_line_stores_carry_the_ideal_line() {
    let draw = line([1, 1], [13, 7], SurfaceLineBlend::Replace(WHITE));
    let plain = stores(draw, false);
    let smooth = stores(draw, true);
    assert_eq!(
        plain.iter().map(|(p, _)| *p).collect::<Vec<_>>(),
        smooth.iter().map(|(p, _)| *p).collect::<Vec<_>>()
    );
    assert!(plain.iter().all(|(_, op)| op.shape == 0));
    for (point, op) in &smooth {
        assert_eq!(op.shape, SHAPE_ROW);
        assert_eq!([op.owner_x, op.owner_y], *point);
        assert_eq!([op.from_x, op.from_y, op.to_x, op.to_y], [1.5, 1.5, 13.5, 7.5]);
        assert_eq!(op.zoom, 4.0);
    }
    let steep = stores(line([2, 1], [4, 9], SurfaceLineBlend::Replace(WHITE)), true);
    assert!(steep.iter().all(|(_, op)| op.shape == SHAPE_COLUMN));
}

/// With the clip away from the surface's corner (a sidebar on the left, a
/// command bar on top), every store's ideal line still passes through its
/// own pixel, as the walk's pixels lie on it: lines of each walk, steep and
/// flat, the original's antialiased ones included, clipped too.
#[test]
fn smooth_ideal_lines_pass_through_their_stores() {
    let intensity = crate::util::native_x87::NativeF32Bits::from_bits(1.0f32.to_bits());
    let viewport = SurfaceLineViewport {
        clip: [7, 5, 40, 30],
        ..viewport(1.5)
    };
    let mut checked = 0;
    for (from, to) in [
        ([1, 1], [13, 7]),
        ([2, 1], [4, 9]),
        ([-6, 3], [20, 12]),
        ([30, 2], [3, 20]),
        ([0, 0], [9, 9]),
    ] {
        for blend in [
            SurfaceLineBlend::Replace(WHITE),
            SurfaceLineBlend::Mix {
                rgb: [255, 0, 0],
                strength: 16,
            },
            SurfaceLineBlend::Antialiased {
                rgb: [255, 255, 255],
                intensity,
            },
        ] {
            // A clipped walk starts at the clip's rounded crossing, which
            // may lie off the line by up to a pixel (`clip_line`).
            let inside = |p: [i32; 2]| (0..40).contains(&p[0]) && (0..30).contains(&p[1]);
            let reach = if inside(from) && inside(to) { 0.5 } else { 1.0 };
            for (point, op) in stores_in(line(from, to, blend), viewport, true) {
                assert_ne!(op.shape, 0, "{from:?}->{to:?} {blend:?}");
                assert!(
                    miss(point, &op) <= reach + 1e-4,
                    "{from:?}->{to:?} {blend:?} at {point:?}: {}",
                    miss(point, &op)
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "{checked}");
}

/// A line store is drawn by its pixel's block and the two across its major
/// axis, a point by the nine around it, any other store by its own block
/// only, each block in the stores' order; the upload counts each.
#[test]
fn smooth_blocks_take_line_stores_around_their_pixel() {
    let line = Operation {
        shape: SHAPE_ROW,
        z: 1,
        ..Default::default()
    };
    let block = Operation {
        z: 2,
        ..Default::default()
    };
    let dot = Operation {
        shape: SHAPE_DOT,
        z: 3,
        ..Default::default()
    };
    let column = Operation {
        shape: SHAPE_COLUMN,
        z: 4,
        ..Default::default()
    };
    let work = [
        ([5, 5], block),
        ([5, 5], line),
        ([9, 9], dot),
        ([20, 20], column),
    ];
    let (mut operations, mut groups) = (Vec::new(), Vec::new());
    smooth_blocks(&work, &mut operations, &mut groups);
    let zs = |point: [i32; 2]| {
        let (_, range) = groups.iter().find(|(p, _)| *p == point).unwrap();
        operations[range.clone()].iter().map(|op| op.z).collect::<Vec<_>>()
    };
    assert_eq!(groups.len(), 3 + 9 + 3);
    assert_eq!(operations.len(), work.iter().map(|(_, op)| smooth_cost(op)).sum::<usize>());
    assert_eq!(zs([5, 5]), [2, 1]);
    for point in [[5, 4], [5, 6]] {
        assert_eq!(zs(point), [1], "{point:?}");
    }
    for dy in -1..=1 {
        for dx in -1..=1 {
            assert_eq!(zs([9 + dx, 9 + dy]), [3]);
        }
    }
    for point in [[19, 20], [20, 20], [21, 20]] {
        assert_eq!(zs(point), [4], "{point:?}");
    }
    // Row by row, left to right.
    let order: Vec<_> = groups.iter().map(|(p, _)| [p[1], p[0]]).collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted);
}

/// Smooth, an antialiased line stores once a step, the step's pixel nearer
/// the line, at the full-coverage weights, on its own word.
#[test]
fn smooth_antialiased_lines_store_primaries_at_full_weight() {
    let intensity = crate::util::native_x87::NativeF32Bits::from_bits(1.0f32.to_bits());
    let draw = line(
        [2, 2],
        [12, 6],
        SurfaceLineBlend::Antialiased {
            rgb: [255, 255, 255],
            intensity,
        },
    );
    let plain = stores(draw, false);
    let smooth = stores(draw, true);
    assert_eq!(plain.len(), 2 * smooth.len());
    let (source, destination) = crate::render::surface_line::full_intensity_weights(intensity);
    for (point, op) in &smooth {
        assert_eq!(op.mode, 3);
        assert_eq!((op.strength, op.destination_weight), (source, destination));
        assert_eq!(op.shape, SHAPE_ROW);
        assert_eq!([op.owner_x, op.owner_y], *point);
    }
}

/// Drawn at zoom 4 over black, a white line fills whole 4x4 blocks; smooth,
/// it covers the ideal line one game pixel thick: full white on it, black a
/// game pixel off it, partial between, and the same ink as the 12 columns
/// the walk stores (it leaves out its last pixel) of one game pixel each
/// (12 * 16 target pixels).
#[test]
#[ignore = "requires GPU; smooth surface lines at the zoomed surface's resolution"]
fn a_smooth_line_covers_the_ideal_line() {
    use crate::render::batch::BatchRenderer;
    use crate::render::terrain_draw_gpu_tests::{Gpu, camera, clear, encoded};

    let gpu = Gpu::new();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let batch = BatchRenderer::new_with_device(&gpu.device, &gpu.queue, format);
    let mut renderer = TerrainDrawRenderer::new(&gpu.device, &gpu.queue, format, &batch);
    let size = [64u32, 40];
    let draw = |renderer: &mut TerrainDrawRenderer, smooth: bool| -> Vec<u8> {
        batch.write_camera(&gpu.queue, camera(size));
        let color = gpu.target(size, format);
        let color_view = color.create_view(&Default::default());
        let depth = gpu.target(size, wgpu::TextureFormat::Depth32Float);
        let depth_view = depth.create_view(&Default::default());
        renderer.prepare(&gpu.device, &color, &depth_view, batch.camera_uniform());
        renderer.begin_surface_lines();
        renderer.set_smooth_surface_lines(smooth);
        let prepared = renderer.prepare_surface_lines(
            &gpu.device,
            &gpu.queue,
            std::iter::empty(),
            std::iter::once(line([1, 1], [13, 7], SurfaceLineBlend::Replace(WHITE))),
            &[],
            &[],
            &[],
            viewport(4.0),
            |_| true,
        );
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        clear(
            &mut encoder,
            &color_view,
            &depth_view,
            u16::MAX,
            wgpu::LoadOp::Clear(wgpu::Color::BLACK),
        );
        renderer.draw_surface_lines(&mut encoder, &color_view, &[prepared]);
        let reads = [gpu.read(&mut encoder, &color)];
        gpu.finish(encoder, &reads, size).remove(0)
    };
    let white = encoded(WHITE, format)[0];
    let red = |rgba: &[u8], [x, y]: [u32; 2]| rgba[((y * size[0] + x) * 4) as usize];

    let blocky = draw(&mut renderer, false);
    let lit = blocky.chunks_exact(4).filter(|p| p[0] == white).count();
    assert!(blocky.chunks_exact(4).all(|p| p[0] == 0 || p[0] == white));
    assert_eq!(lit, 12 * 16);

    let smooth = draw(&mut renderer, true);
    // Target column 30's centre is 7.625 game pixels along, where the line
    // is 1.5 + 6.125 / 2 = 4.5625 down: row 18 (4.625) lies on it, row 22
    // (5.625) a game pixel off.
    assert_eq!(red(&smooth, [30, 18]), white);
    assert_eq!(red(&smooth, [30, 22]), 0);
    let partial = smooth
        .chunks_exact(4)
        .filter(|p| p[0] != 0 && p[0] != white)
        .count();
    assert!(partial > 0);
    let ink: f32 = smooth
        .chunks_exact(4)
        .map(|p| f32::from(p[0]) / f32::from(white))
        .sum();
    assert!((ink - 192.0).abs() < 19.2, "ink {ink}");
}
