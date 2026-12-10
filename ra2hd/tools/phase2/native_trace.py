"""RA2 HD's native UI tracer (`src/gui/NativeUiImage.ts`), ported to numpy.

`sample_native_ui` turns a small straight-RGBA image into one four times its
size: the silhouette is traced as pixel-edge loops, smoothed except at real
corners, and filled with 4x4 supersampled coverage; each colour family is
traced the same way and its colours are sampled with a cubic kernel inside
its own region. The native size, the identity of each pixel and the tip of a
cursor stay where they are. Same constants and rules as the TypeScript.
"""

import math

import numpy as np

DENSITY = 4
SAMPLES = 4


def contours(alpha_opaque: np.ndarray):
    """Pixel-edge loops around `alpha_opaque` (h, w bool), each fitted."""
    height, width = alpha_opaque.shape

    def opaque(x, y):
        return 0 <= x < width and 0 <= y < height and alpha_opaque[y, x]

    edges = []  # [ax, ay, bx, by, direction, used]
    starts = {}

    def key(x, y):
        return y * (width + 1) + x

    def add(x, y, xx, yy, direction):
        edge = [x, y, xx, yy, direction, False]
        edges.append(edge)
        starts.setdefault(key(x, y), []).append(edge)

    ys, xs = np.nonzero(alpha_opaque)
    for y, x in sorted(zip(ys.tolist(), xs.tolist())):
        if not opaque(x, y - 1):
            add(x, y, x + 1, y, 0)
        if not opaque(x + 1, y):
            add(x + 1, y, x + 1, y + 1, 1)
        if not opaque(x, y + 1):
            add(x + 1, y + 1, x, y + 1, 2)
        if not opaque(x - 1, y):
            add(x, y + 1, x, y, 3)

    order = [1, 0, 3, 2]
    result = []
    for first in edges:
        if first[5]:
            continue
        loop = []
        edge = first
        first_key = key(first[0], first[1])
        while edge is not None and not edge[5]:
            edge[5] = True
            loop.append((edge[0], edge[1]))
            if key(edge[2], edge[3]) == first_key:
                break
            direction = edge[4]
            options = [e for e in starts.get(key(edge[2], edge[3]), []) if not e[5]]
            options.sort(key=lambda e: order[(e[4] - direction + 4) % 4])
            edge = options[0] if options else None
        n = len(loop)
        if n < 4:
            continue
        lx = [p[0] for p in loop]
        ly = [p[1] for p in loop]
        tiny = max(lx) - min(lx) <= 2 and max(ly) - min(ly) <= 2
        fitted = []
        back = 4 % n
        for i in range(n):
            a = loop[(i + n - back) % n]
            b = loop[i]
            c = loop[(i + 4) % n]
            incoming = math.hypot(b[0] - a[0], b[1] - a[1])
            outgoing = math.hypot(c[0] - b[0], c[1] - b[1])
            dot = (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1])
            turn = math.acos(max(-1.0, min(1.0, dot / (incoming * outgoing or 1))))
            boundary = b[0] in (0, width) and b[1] in (0, height)
            if tiny or boundary or (turn > 1.9 and incoming > 1.5 and outgoing > 1.5):
                fitted.append((float(b[0]), float(b[1])))
                continue
            weight = xx = yy = 0.0
            for offset in range(-4, 5):
                p = loop[(i + n + offset) % n]
                w = math.exp(-offset * offset / (2 * 1.3 * 1.3))
                xx += p[0] * w
                yy += p[1] * w
                weight += w
            fitted.append((xx / weight, yy / weight))
        result.append(fitted)
    return result


def coverage(paths, width: int, height: int) -> np.ndarray:
    """Even-odd coverage of `paths` at 4x, 0..16 per output pixel."""
    stride = width * DENSITY
    sub_w = stride * SAMPLES
    rows = height * DENSITY * SAMPLES
    if not paths:
        return np.zeros((height * DENSITY, stride), dtype=np.uint8)
    a = np.array([p for path in paths for p in path], dtype=np.float64)
    b = np.array([path[(i + 1) % len(path)] for path in paths for i in range(len(path))], dtype=np.float64)
    scan = (np.arange(rows) + 0.5) / (DENSITY * SAMPLES)
    ay, by = a[:, 1][None, :], b[:, 1][None, :]
    crosses = (ay > scan[:, None]) != (by > scan[:, None])
    with np.errstate(divide="ignore", invalid="ignore"):
        x = a[:, 0][None, :] + (scan[:, None] - ay) * (b[:, 0] - a[:, 0])[None, :] / (by - ay)
    position = np.ceil(x * DENSITY * SAMPLES - 0.5)
    position = np.clip(np.nan_to_num(position, nan=sub_w), 0, sub_w).astype(np.int64)
    counts = np.zeros((rows, sub_w + 1), dtype=np.int32)
    row_index = np.broadcast_to(np.arange(rows)[:, None], position.shape)
    np.add.at(counts, (row_index[crosses], position[crosses]), 1)
    inside = (np.cumsum(counts[:, :sub_w], axis=1) & 1).astype(np.uint8)
    return inside.reshape(height * DENSITY, SAMPLES, stride, SAMPLES).sum(axis=(1, 3)).astype(np.uint8)


def _cubic(x: np.ndarray) -> np.ndarray:
    x = np.abs(x)
    near = (7 * x**3 - 12 * x * x + 16 / 3) / 6
    far = (-7 / 3 * x**3 + 12 * x * x - 20 * x + 32 / 3) / 6
    return np.where(x <= 1, near, np.where(x < 2, far, 0.0))


def _families(rgba: np.ndarray) -> np.ndarray:
    r, g, b = (rgba[..., i].astype(np.float64) for i in range(3))
    high = np.maximum(np.maximum(r, g), b)
    low = np.minimum(np.minimum(r, g), b)
    delta = high - low
    with np.errstate(divide="ignore", invalid="ignore"):
        hue = np.where(high == r, (g - b) / delta, np.where(high == g, 2 + (b - r) / delta, 4 + (r - g) / delta))
    hue = np.where(hue < 0, hue + 6, hue)
    grey = 1 + np.minimum(3, np.floor(high / 64))
    colour = 5 + np.floor(np.nan_to_num(hue) + 0.5) % 6
    family = np.where(high < 48, 0, np.where(delta < high * 0.24, grey, colour)).astype(np.int8)
    return np.where(rgba[..., 3] > 0, family, -1)


def sample_native_ui(rgba: np.ndarray) -> np.ndarray:
    """`rgba` (h, w, 4) uint8 to (4h, 4w, 4) uint8."""
    height, width = rgba.shape[:2]
    mask = coverage(contours(rgba[..., 3] >= 128), width, height).astype(np.float64)
    families = _families(rgba)
    out_h, out_w = height * DENSITY, width * DENSITY
    sx = (np.arange(out_w) + 0.5) / DENSITY - 0.5
    sy = (np.arange(out_h) + 0.5) / DENSITY - 0.5
    ix, iy = np.floor(sx).astype(int), np.floor(sy).astype(int)
    alpha = rgba[..., 3].astype(np.float64) / 255
    colours = rgba[..., :3].astype(np.float64)
    mixed = np.zeros((out_h, out_w, 3))
    mixed_weight = np.zeros((out_h, out_w))
    for family in sorted(set(families[families >= 0].tolist())):
        selected = families == family
        region = coverage(contours(selected), width, height).astype(np.float64)
        colour = np.zeros((out_h, out_w, 3))
        weight = np.zeros((out_h, out_w))
        for dy in range(-1, 3):
            yy = np.clip(iy + dy, 0, height - 1)
            wy = _cubic(sy - iy - dy)
            for dx in range(-1, 3):
                xx = np.clip(ix + dx, 0, width - 1)
                wx = _cubic(sx - ix - dx)
                same = selected[yy][:, xx]
                w = wy[:, None] * wx[None, :] * alpha[yy][:, xx] * same
                weight += w
                colour += colours[yy][:, xx] * w[..., None]
        use = (region > 0) & (mask > 0) & (weight > 0)
        mixed[use] += colour[use] / weight[use][:, None] * region[use][:, None]
        mixed_weight[use] += region[use]
    out = np.zeros((out_h, out_w, 4), dtype=np.uint8)
    drawn = mask > 0
    have = drawn & (mixed_weight > 0)
    out[have, :3] = np.clip(np.round(mixed[have] / mixed_weight[have][:, None]), 0, 255)
    # A covered pixel no family reached takes the nearest drawn source pixel.
    for y, x in zip(*np.nonzero(drawn & ~have)):
        px, py = x // DENSITY, y // DENSITY
        best, distance = None, math.inf
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                xx, yy = px + dx, py + dy
                if 0 <= xx < width and 0 <= yy < height and rgba[yy, xx, 3] and dx * dx + dy * dy < distance:
                    best, distance = (yy, xx), dx * dx + dy * dy
        if best is not None:
            out[y, x, :3] = rgba[best[0], best[1], :3]
    out[drawn, 3] = np.round(mask[drawn] / 16 * 255).astype(np.uint8)
    return out
