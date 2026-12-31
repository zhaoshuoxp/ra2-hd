// Copyright (c) 2026 Halvor Nikolai Rusten and VERA20K contributors.
// SPDX-License-Identifier: GPL-3.0-only
// Additional GPLv3 Section 7 terms apply where applicable; see LEGAL.md.

// Original4BEAC0/4BDF00/4BFD30/760190/75EDF0: packed operations, strict u16 Z.
// Signed shifts use WGSL arithmetic shift: https://www.w3.org/TR/WGSL/#bit-expr
@group(0) @binding(0) var old_words: texture_2d<u32>;
@group(0) @binding(1) var old_depth: texture_2d<u32>;
// The A address stays in full world pixels even on a large overview.
// VERA-only (RA2 HD fork, tools/ra2hd/README.md, topic 59): `shape` 0 covers the
// operation's whole block; 1 and 2 the ideal line from..to (logical pixel
// centres) over the owner pixel's column (X-major) or row (Y-major), half a
// logical pixel either side across it; 3 a disc at from.
struct Operation {
    z: u32, strength: i32, rgb: u32, a_x: i32, a_y: i32, mode: u32,
    destination_weight: i32, gate_x: i32, gate_y: i32,
    source_x: i32, source_y: i32,
    shape: u32, owner_x: i32, owner_y: i32,
    from_x: f32, from_y: f32, to_x: f32, to_y: f32, zoom: f32,
};
@group(1) @binding(0) var<storage, read> operations: array<Operation>;
// The same plane the sprites read, addressed from logical surface pixels.
@group(2) @binding(0) var surface_a_plane: texture_2d<f32>;
@group(2) @binding(1) var<uniform> surface_a_source: TacticalASource;
fn surface_a(op: Operation) -> u32 {
    if surface_a_source.scale == 0.0 { return 127u; }
    let sample = vec2i(op.a_x, op.a_y);
    let pixel = vec2i(floor((vec2f(sample) + vec2f(0.5)) * surface_a_source.scale));
    if any(pixel < vec2i(0)) || any(pixel >= vec2i(textureDimensions(surface_a_plane))) {
        return 127u;
    }
    let a = u32(round(textureLoad(surface_a_plane, pixel, 0).r * 255.0));
    return fog_lifted_a(a, surface_a_source.fog_strength);
}
// ParticleDraw62D02C: below A127 each signed x87 channel wraps through the
// multiply by A and shifts arithmetically by 7; the RGB565 pack masks each
// channel to 16 bits, so channels may overlap.
fn point_word(rgb: vec3i, a: u32) -> u32 {
    var lit = rgb;
    if a < 127u {
        lit = bitcast<vec3i>(bitcast<vec3u>(rgb) * a) >> vec3u(7u);
    }
    return ((bitcast<u32>(lit.r >> 3u) << 11u) & 65535u)
        | ((bitcast<u32>(lit.g >> 2u) << 5u) & 65535u)
        | (bitcast<u32>(lit.b >> 3u) & 65535u);
}
struct Output {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) span: vec2u,
};
@vertex
fn vs_main(@builtin(vertex_index) vertex: u32, @location(0) rect: vec4f,
           @location(1) span: vec2u) -> Output {
    let corners = array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),
        vec2f(0,1),vec2f(1,0),vec2f(1,1));
    let p = rect.xy + corners[vertex] * rect.zw;
    var out: Output;
    out.position = vec4f(p,0,1);
    out.span = span;
    return out;
}
// VERA-only (RA2 HD fork, tools/ra2hd/README.md, topic 59): the share of target pixel
// `p` the operation covers (`Operation::shape`).
fn coverage(op: Operation, p: vec2i) -> f32 {
    if op.shape == 0u { return 1.0; }
    let c = (vec2f(p) + 0.5) / op.zoom;
    if op.shape == 3u {
        // A disc of one logical pixel's area.
        let d = length(c - vec2f(op.from_x, op.from_y));
        return clamp((0.5642 - d) * op.zoom + 0.5, 0.0, 1.0);
    }
    // (target, line start, line delta) on the major axis, then the minor.
    var major = vec3f(c.x, op.from_x, op.to_x - op.from_x);
    var minor = vec3f(c.y, op.from_y, op.to_y - op.from_y);
    if op.shape == 2u {
        major = vec3f(c.y, op.from_y, op.to_y - op.from_y);
        minor = vec3f(c.x, op.from_x, op.to_x - op.from_x);
    }
    // Only the blocks across the owner's column (row) draw it, so the slab
    // is theirs; the neighbouring columns' stores cover the next.
    let along = minor.y + (major.x - major.y) * minor.z / major.z;
    return clamp((0.5 - abs(minor.x - along)) * op.zoom + 0.5, 0.0, 1.0);
}
fn fields(word: u32) -> vec3f {
    return vec3f(f32((word >> 11u) & 31u), f32((word >> 5u) & 63u), f32(word & 31u));
}
// `after` over `before` (packed words) in proportion `share`, rounded in
// the words' own 5/6/5 fields, or in bytes over a smooth word.
fn mixed_word(before: u32, after: u32, share: f32) -> u32 {
    if ((before | after) & SMOOTH_WORD_BIT) != 0u {
        let under = vec3f(word_to_rgb8_expanded(before));
        let over = vec3f(word_to_rgb8_expanded(after));
        return pack_smooth_word(vec3u(round(mix(under, over, share))));
    }
    let rgb = vec3u(round(mix(fields(before), fields(after), share)));
    return (rgb.r << 11u) | (rgb.g << 5u) | rgb.b;
}
// One operation over the pixel's current `word`: the stored word and 1, or
// `word` and 0 when the operation stores nothing.
fn apply(op: Operation, word: u32, old_z: u32) -> vec2u {
    //Wave0/3: native75EDF0/760190 read displaced packed words. Both admit
    //strictly unsigned candidate<stored, never queries A and never WriteZ.
    //CPU preparation fences each Wave and includes its source footprint.
    if op.mode == 7u || op.mode == 9u {
        if op.z >= old_z { return vec2u(word, 0u); }
        let source = textureLoad(old_words,vec2i(op.source_x,op.source_y),0).r;
        let source_rgb = vec3i(word_to_rgb8(source));
        let red = source_rgb.r;
        let green = source_rgb.g;
        let blue = source_rgb.b;
        if op.mode == 9u {
            //Sonic75EEB2..75EF19 preserves red and brightens G/B.
            let g = min(255,green + ((op.strength * green) >> 8u));
            let b = min(255,blue + ((op.strength * blue) >> 8u));
            return vec2u(u32((red >> 3u) << 11u) | u32((g >> 2u) << 5u) | u32(b >> 3u), 1u);
        }
        let r = min(255,red + (((op.strength / 2) * red) >> 8u));
        let b = min(255,blue + (((op.strength * blue) << 2u) >> 8u));
        return vec2u(u32((r >> 3u) << 11u) | u32((green >> 2u) << 5u) | u32(b >> 3u), 1u);
    }
    //Ares ModifyWaveColor 10055920 (hooks 75EE57/7601FB) for Wave0/3: the
    //same strict Z and displaced read (Draw_Laser 7609E0's source is the
    //pixel itself, hooks 760BC2/760DE2), then each channel becomes
    //ch + added + ((ch * scale) >> 16), clamped to 0..255. The CPU folds
    //the pixel intensity into added (rgb, a_x, gate_y) and scale
    //(strength, destination_weight, gate_x).
    if op.mode == 11u {
        if op.z >= old_z { return vec2u(word, 0u); }
        let source = textureLoad(old_words,vec2i(op.source_x,op.source_y),0).r;
        let channel = vec3i(word_to_rgb8(source));
        let added = vec3i(bitcast<i32>(op.rgb), op.a_x, op.gate_y);
        let scale = vec3i(op.strength, op.destination_weight, op.gate_x);
        let lit = clamp(channel + added + ((channel * scale) >> vec3u(16u)),
            vec3i(0), vec3i(255));
        return vec2u(u32((lit.r >> 3u) << 11u) | u32((lit.g >> 2u) << 5u) | u32(lit.b >> 3u), 1u);
    }
    //Particle62D02C compares a signed candidate with an unsigned stored
    //word. CPU preparation interpolated the channels (carried in
    //strength/destination_weight/source_x); A and the current Z are
    //available only at this retained Display slot.
    if op.mode == 6u {
        let a = surface_a(op);
        if a == 0u || bitcast<i32>(op.z) >= i32(old_z) { return vec2u(word, 0u); }
        return vec2u(point_word(vec3i(op.strength, op.destination_weight, op.source_x), a), 1u);
    }
    //XSurface7BB350 writes opaque words, with no A/Z predicate.
    if op.mode == 4u {
        return vec2u(op.rgb, 1u);
    }
    //Foot4DC340's drained dashes store only where A is nonzero, no Z.
    if op.mode == 10u {
        if surface_a(op) == 0u { return vec2u(word, 0u); }
        return vec2u(op.rgb, 1u);
    }
    var gate_z = old_z;
    if op.mode == 3u || op.mode == 5u {
        gate_z = u32(decoded_native_z_bits(textureLoad(old_depth,vec2i(op.gate_x,op.gate_y),0).r));
    }
    if op.z >= gate_z { return vec2u(word, 0u); }
    //4BBCA0 never reads A; every other store skips a zero A.
    var alpha = 127u;
    if op.mode != 8u {
        alpha = surface_a(op);
        if alpha == 0u { return vec2u(word, 0u); }
    }
    var current = word;
    if op.mode == 5u {
        //The X-major arm reads the other OLD destination before either
        //paired store. CPU dependency chunks guarantee this snapshot
        //contains every preceding write and the pair remains atomic.
        current = textureLoad(old_words,vec2i(op.source_x,op.source_y),0).r;
    }
    let dst = vec3i(word_to_rgb8(current));
    let src = vec3i(i32(op.rgb & 255u),i32((op.rgb >> 8u) & 255u),i32((op.rgb >> 16u) & 255u));
    var lit: vec3i;
    if op.mode == 8u {
        //4BBCA0: per-channel signed multiplication/shift, saturation, repack.
        lit = min(dst + ((dst * op.strength) >> vec3u(8)),vec3i(255));
    } else if op.mode == 0u {
        let mixed = ((dst * (256 - op.strength)) >> vec3u(8))
            + ((src * op.strength) >> vec3u(8));
        lit = (mixed * i32(alpha)) >> vec3u(7);
    } else if op.mode == 1u {
        // DSurface4BDF00 -> RGB4BE9D0: additive saturation distributes
        // excess to channels below255 before the final cap and pack.
        lit = dst + ((src * i32(alpha)) >> vec3u(7));
        let full = lit >= vec3i(255);
        let count = select(0,1,full.r) + select(0,1,full.g) + select(0,1,full.b);
        var excess = max(lit.r-255,0) + max(lit.g-255,0) + max(lit.b-255,0);
        if count == 1 { excess = excess >> 1u; }
        if count > 0 && count < 3 {
            lit += select(vec3i(excess), vec3i(0), full);
        }
        lit = min(lit,vec3i(255));
    } else if op.mode == 3u || op.mode == 5u {
        //4BC750: independently indexed native cubic weights. Both pixel
        //stores were admitted by the primary sample above; no WriteZ.
        lit = min(((dst * op.destination_weight + src * op.strength)
            * i32(alpha)) >> vec3u(15),vec3i(255));
    } else {
        // DSurface4BFD30: alpha127 copies the packed source unchanged.
        if alpha == 127u { return vec2u(op.rgb, 1u); }
        let packed = vec3i(i32((op.rgb >> 11u) & 31u) << 3u,
            i32((op.rgb >> 5u) & 63u) << 2u, i32(op.rgb & 31u) << 3u);
        lit = (packed * i32(alpha)) >> vec3u(7);
    }
    return vec2u(u32(((lit.r >> 3u) << 11u) | ((lit.g >> 2u) << 5u) | (lit.b >> 3u)) & 65535u, 1u);
}
@fragment
fn fs_main(input: Output) -> @location(0) vec4f {
    let p = vec2i(input.position.xy);
    let old_z = u32(decoded_native_z_bits(textureLoad(old_depth,p,0).r));
    var word = textureLoad(old_words,p,0).r;
    var touched = false;
    for(var i = input.span.x; i < input.span.x + input.span.y; i += 1u) {
        let op = operations[i];
        let share = coverage(op, p);
        if share <= 0.0 { continue; }
        let stored = apply(op, word, old_z);
        if stored.y == 0u { continue; }
        // A whole store keeps its exact word: the original's at zoom 1.
        if share >= 1.0 {
            word = stored.x;
        } else {
            word = mixed_word(word, stored.x, share);
        }
        touched = true;
    }
    if !touched { discard; }
    return vec4f(word_linear(word),1);
}
