// RA2 HD fork, phase 1: edge smoothing for the battlefield composition.
//
// A compact FXAA 3.11 (quality preset 12 style) over the tactical viewport,
// run after the world's bodies and before debug overlays, fog and UI. The
// native blitters keep their binary coverage (Z, picking and the packed
// composition are unchanged); this pass only blends colour across the
// stair-stepped silhouettes they leave.

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;

// Sub-pixel scrolling: `shift` moves the picture by whole target pixels (the
// camera's rounding remainder, `BatchRenderer::camera_remainder_px`), reads
// stay inside the tactical rect (`rect_min`..`rect_max`, target pixels), and
// `fxaa` is 0 when only the shift is wanted.
struct Params {
    shift: vec2f,
    fxaa: f32,
    pad: f32,
    rect_min: vec2f,
    rect_max: vec2f,
};
@group(0) @binding(2) var<uniform> params: Params;

struct VertexOutput {
    @builtin(position) position: vec4f,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32) -> VertexOutput {
    let uv = vec2f(f32((vertex << 1u) & 2u), f32(vertex & 2u));
    var out: VertexOutput;
    out.position = vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    return out;
}

const EDGE_THRESHOLD: f32 = 0.125;
const EDGE_THRESHOLD_MIN: f32 = 0.0312;
const SUBPIXEL_QUALITY: f32 = 0.75;
const SEARCH_STEPS: i32 = 8;
const STEP_SCALE: array<f32, 8> = array<f32, 8>(1.0, 1.0, 1.0, 1.0, 1.5, 2.0, 2.0, 4.0);

// Perceptual luma of a linear colour (the view is sRGB, so samples are linear).
fn luma(rgb: vec3f) -> f32 {
    return sqrt(dot(rgb, vec3f(0.299, 0.587, 0.114)));
}

fn sample_rgb(uv: vec2f) -> vec3f {
    let size = vec2f(textureDimensions(source));
    let at = clamp(uv * size, params.rect_min + vec2f(0.5), params.rect_max - vec2f(0.5));
    return textureSampleLevel(source, linear_sampler, at / size, 0.0).rgb;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(source));
    let texel = 1.0 / size;
    let uv = (input.position.xy + params.shift) * texel;

    let center = sample_rgb(uv);
    if params.fxaa < 0.5 {
        return vec4f(center, 1.0);
    }
    let l_c = luma(center);
    let l_n = luma(sample_rgb(uv + vec2f(0.0, -texel.y)));
    let l_s = luma(sample_rgb(uv + vec2f(0.0, texel.y)));
    let l_w = luma(sample_rgb(uv + vec2f(-texel.x, 0.0)));
    let l_e = luma(sample_rgb(uv + vec2f(texel.x, 0.0)));
    let l_max = max(l_c, max(max(l_n, l_s), max(l_w, l_e)));
    let l_min = min(l_c, min(min(l_n, l_s), min(l_w, l_e)));
    let range = l_max - l_min;
    if range < max(EDGE_THRESHOLD_MIN, l_max * EDGE_THRESHOLD) {
        return vec4f(center, 1.0);
    }

    let l_nw = luma(sample_rgb(uv + vec2f(-texel.x, -texel.y)));
    let l_ne = luma(sample_rgb(uv + vec2f(texel.x, -texel.y)));
    let l_sw = luma(sample_rgb(uv + vec2f(-texel.x, texel.y)));
    let l_se = luma(sample_rgb(uv + vec2f(texel.x, texel.y)));

    let l_ns = l_n + l_s;
    let l_we = l_w + l_e;
    let l_corners_w = l_nw + l_sw;
    let l_corners_e = l_ne + l_se;
    let l_corners_n = l_nw + l_ne;
    let l_corners_s = l_sw + l_se;
    let edge_h = abs(-2.0 * l_w + l_corners_w) + abs(-2.0 * l_c + l_ns) * 2.0 + abs(-2.0 * l_e + l_corners_e);
    let edge_v = abs(-2.0 * l_n + l_corners_n) + abs(-2.0 * l_c + l_we) * 2.0 + abs(-2.0 * l_s + l_corners_s);
    let horizontal = edge_h >= edge_v;

    let l_1 = select(l_w, l_n, horizontal);
    let l_2 = select(l_e, l_s, horizontal);
    let gradient_1 = l_1 - l_c;
    let gradient_2 = l_2 - l_c;
    let steepest_1 = abs(gradient_1) >= abs(gradient_2);
    let gradient_scaled = 0.25 * max(abs(gradient_1), abs(gradient_2));

    var step_length = select(texel.x, texel.y, horizontal);
    var l_local_avg = 0.0;
    if steepest_1 {
        step_length = -step_length;
        l_local_avg = 0.5 * (l_1 + l_c);
    } else {
        l_local_avg = 0.5 * (l_2 + l_c);
    }

    var current = uv;
    if horizontal {
        current.y += step_length * 0.5;
    } else {
        current.x += step_length * 0.5;
    }
    let offset = select(vec2f(0.0, texel.y), vec2f(texel.x, 0.0), horizontal);

    var uv1 = current - offset;
    var uv2 = current + offset;
    var l_end_1 = luma(sample_rgb(uv1)) - l_local_avg;
    var l_end_2 = luma(sample_rgb(uv2)) - l_local_avg;
    var reached_1 = abs(l_end_1) >= gradient_scaled;
    var reached_2 = abs(l_end_2) >= gradient_scaled;
    for (var i = 1; i < SEARCH_STEPS; i++) {
        if reached_1 && reached_2 {
            break;
        }
        if !reached_1 {
            uv1 -= offset * STEP_SCALE[i];
            l_end_1 = luma(sample_rgb(uv1)) - l_local_avg;
            reached_1 = abs(l_end_1) >= gradient_scaled;
        }
        if !reached_2 {
            uv2 += offset * STEP_SCALE[i];
            l_end_2 = luma(sample_rgb(uv2)) - l_local_avg;
            reached_2 = abs(l_end_2) >= gradient_scaled;
        }
    }

    let distance_1 = select(uv.y - uv1.y, uv.x - uv1.x, horizontal);
    let distance_2 = select(uv2.y - uv.y, uv2.x - uv.x, horizontal);
    let closer_1 = distance_1 < distance_2;
    let distance_final = min(distance_1, distance_2);
    let edge_thickness = distance_1 + distance_2;
    let pixel_offset = -distance_final / edge_thickness + 0.5;
    let luma_center_smaller = l_c < l_local_avg;
    let correct_variation = select((l_end_2 < 0.0) != luma_center_smaller,
                                   (l_end_1 < 0.0) != luma_center_smaller, closer_1);
    var final_offset = select(0.0, pixel_offset, correct_variation);

    let l_avg = (1.0 / 12.0) * (2.0 * (l_ns + l_we) + l_corners_w + l_corners_e);
    let sub_1 = clamp(abs(l_avg - l_c) / range, 0.0, 1.0);
    let sub_2 = (-2.0 * sub_1 + 3.0) * sub_1 * sub_1;
    let sub_offset = sub_2 * sub_2 * SUBPIXEL_QUALITY;
    final_offset = max(final_offset, sub_offset);

    var final_uv = uv;
    if horizontal {
        final_uv.y += final_offset * step_length;
    } else {
        final_uv.x += final_offset * step_length;
    }
    return vec4f(sample_rgb(final_uv), 1.0);
}
