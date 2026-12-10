"""APNG reading and writing for the RA2 HD -> VERA20K picture mod.

`save_apng` writes every frame as its own APNG frame (Pillow merges identical
consecutive frames, which would change the frame count VERA checks against
the SHP). Each frame after the first covers only its content rectangle, is
drawn with APNG_BLEND_OP_SOURCE and disposed of to transparent
(APNG_DISPOSE_OP_BACKGROUND), so every frame composes on a clear canvas as a
full-canvas frame would, while the decoder inflates only the content. VERA's
decoder copies straight RGBA rows of a SOURCE frame (`picture_file.rs`), so
both pictures and masks are written as RGBA: a mask's alpha is 255 where any
of its channels is set (VERA reads only its red, green and blue).

`read_apng` reads the files this module (or the earlier full-canvas writer)
wrote back into full-canvas frames.
"""
import struct
import zlib

import numpy as np

PNG_SIGNATURE = b'\x89PNG\r\n\x1a\n'
DISPOSE_BACKGROUND = 1
BLEND_SOURCE = 0


def _chunk(kind, data):
    return (struct.pack('>I', len(data)) + kind + data
            + struct.pack('>I', zlib.crc32(kind + data) & 0xffffffff))


def _rgba(frame, mask):
    """Frame as an (h, w, 4) uint8 array. A mask's alpha marks set pixels."""
    a = np.asarray(frame)
    if a.ndim == 2:
        a = np.stack([a, a, a], axis=-1)
    if a.shape[2] == 4 and not mask:
        return np.ascontiguousarray(a, dtype=np.uint8)
    rgb = a[..., :3].astype(np.uint8)
    alpha = (rgb.max(axis=2) > 0).astype(np.uint8) * 255
    return np.ascontiguousarray(np.dstack([rgb, alpha]))


def _content_rect(rgba):
    """[x, y, w, h] of the pixels with alpha, or a 1x1 rectangle for none."""
    ys, xs = np.nonzero(rgba[..., 3])
    if len(xs) == 0:
        return [0, 0, 1, 1]
    x0, y0 = int(xs.min()), int(ys.min())
    return [x0, y0, int(xs.max()) - x0 + 1, int(ys.max()) - y0 + 1]


def _idat(region, level):
    h = region.shape[0]
    rows = region.reshape(h, -1)
    raw = np.concatenate([np.zeros((h, 1), np.uint8), rows], axis=1)
    return zlib.compress(raw.tobytes(), level)


def save_apng(frames, path, mask=None, level=6):
    """Write `frames` (PIL images or arrays, one canvas size) as an RGBA
    APNG at `path`. `mask` marks mask files; by default a name ending in
    `.mask.png` is one."""
    if mask is None:
        mask = path.endswith('.mask.png')
    arrays = [_rgba(f, mask) for f in frames]
    h, w = arrays[0].shape[:2]
    out = [PNG_SIGNATURE, _chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0))]
    animated = len(arrays) > 1
    if animated:
        out.append(_chunk(b'acTL', struct.pack('>II', len(arrays), 0)))
    seq = 0
    for i, a in enumerate(arrays):
        # The default image (IDAT) is the first frame: it must cover the canvas.
        x, y, rw, rh = [0, 0, w, h] if i == 0 else _content_rect(a)
        data = _idat(a[y:y + rh, x:x + rw], level)
        if animated:
            out.append(_chunk(b'fcTL', struct.pack('>IIIIIHHBB', seq, rw, rh, x, y, 1, 10,
                                                   DISPOSE_BACKGROUND, BLEND_SOURCE)))
            seq += 1
        if i == 0:
            out.append(_chunk(b'IDAT', data))
        else:
            out.append(_chunk(b'fdAT', struct.pack('>I', seq) + data))
            seq += 1
    out.append(_chunk(b'IEND', b''))
    with open(path, 'wb') as f:
        f.write(b''.join(out))


def _unfilter(raw, h, row_bytes, bpp):
    """PNG scanline unfiltering (all five filter types)."""
    out = np.zeros((h, row_bytes), np.uint8)
    stride = row_bytes + 1
    prev = np.zeros(row_bytes, np.int32)
    for r in range(h):
        kind = raw[r * stride]
        line = np.frombuffer(raw, np.uint8, row_bytes, r * stride + 1).astype(np.int32)
        if kind == 0:
            cur = line
        elif kind == 2:
            cur = (line + prev) & 0xff
        else:
            cur = np.zeros(row_bytes, np.int32)
            for i in range(row_bytes):
                left = cur[i - bpp] if i >= bpp else 0
                up = prev[i]
                ul = prev[i - bpp] if i >= bpp else 0
                if kind == 1:
                    p = left
                elif kind == 3:
                    p = (left + up) >> 1
                else:
                    pa, pb, pc = abs(up - ul), abs(left - ul), abs(left + up - 2 * ul)
                    p = left if pa <= pb and pa <= pc else (up if pb <= pc else ul)
                cur[i] = (line[i] + p) & 0xff
        out[r] = cur
        prev = cur
    return out


def read_apng(path):
    """The full-canvas frames of an 8-bit RGB or RGBA (A)PNG, as (h, w, 4)
    uint8 arrays (RGB gets alpha 255), composed by each frame's fcTL."""
    b = open(path, 'rb').read()
    assert b[:8] == PNG_SIGNATURE, path
    pos, frames, control, data = 8, [], None, []
    w = h = channels = None
    canvas = None
    pending = None

    def finish():
        nonlocal canvas, pending
        if control is None or not data:
            return
        fw, fh, fx, fy, dispose, blend = control
        raw = zlib.decompress(b''.join(data))
        region = _unfilter(raw, fh, fw * channels, channels).reshape(fh, fw, channels)
        if channels == 3:
            region = np.dstack([region, np.full((fh, fw), 255, np.uint8)])
        if pending is not None:
            px, py, pw, ph = pending
            canvas[py:py + ph, px:px + pw] = 0
        target = canvas[fy:fy + fh, fx:fx + fw]
        if blend == BLEND_SOURCE:
            target[...] = region
        else:
            # APNG_BLEND_OP_OVER, enough for the binary alpha these files use.
            over = region[..., 3] > 0
            target[over] = region[over]
        frames.append(canvas.copy())
        pending = [fx, fy, fw, fh] if dispose == DISPOSE_BACKGROUND else None

    while pos < len(b):
        n, = struct.unpack('>I', b[pos:pos + 4])
        kind = b[pos + 4:pos + 8]
        body = b[pos + 8:pos + 8 + n]
        pos += 12 + n
        if kind == b'IHDR':
            w, h, depth, color = struct.unpack('>IIBB', body[:10])
            assert depth == 8 and color in (2, 6), (path, depth, color)
            channels = 3 if color == 2 else 4
            canvas = np.zeros((h, w, 4), np.uint8)
            control = (w, h, 0, 0, 0, BLEND_SOURCE)
        elif kind == b'fcTL':
            finish()
            data = []
            _, fw, fh, fx, fy, _, _, dispose, blend = struct.unpack('>IIIIIHHBB', body)
            control = (fw, fh, fx, fy, dispose, blend)
        elif kind == b'IDAT':
            data.append(body)
        elif kind == b'fdAT':
            data.append(body[4:])
        elif kind == b'IEND':
            finish()
            break
    return frames
