"""Read a map's terrain cells (`[IsoMapPack5]`) for the phase-1 tools.

    from iso_map import map_cells
    for x, y, tile, sub_tile, level in map_cells('map.map'): ...

The section is base64 of LZO1X chunks (u16 compressed size, u16 size, then
the data); the result is 11 bytes a cell: u16 x, u16 y, i32 tile index,
u8 sub-tile, u8 level, u8 unused.
"""
import base64
import re
import struct


def lzo1x_decompress(src):
    """LZO1X-1 decompression of one block (no length checks)."""
    out = bytearray()
    ip = 0

    def take():
        nonlocal ip
        value = src[ip]
        ip += 1
        return value

    def run(n, base):
        nonlocal ip
        while src[ip] == 0:
            n += 255
            ip += 1
        return n + base + take()

    def copy_match(distance, length):
        start = len(out) - distance
        for i in range(length):
            out.append(out[start + i])

    def literals(n):
        nonlocal ip
        out.extend(src[ip:ip + n])
        ip += n

    state = 0
    t = take()
    if t > 17:
        literals(t - 17)
        state = min(t - 17, 4)
        t = take()
    while True:
        if t < 16:
            if state == 0:
                n = t if t else run(0, 15)
                literals(n + 3)
                state = 4
                t = take()
                continue
            if state < 4:
                copy_match(1 + (t >> 2) + (take() << 2), 2)
            else:
                copy_match(2049 + (t >> 2) + (take() << 2), 3)
            tail = t & 3
        elif t >= 64:
            copy_match(1 + ((t >> 2) & 7) + (take() << 3), (t >> 5) + 1)
            tail = t & 3
        elif t >= 32:
            n = t & 31 or run(0, 31)
            b0, b1 = take(), take()
            copy_match(1 + ((b0 | b1 << 8) >> 2), n + 2)
            tail = b0 & 3
        else:
            n = t & 7 or run(0, 7)
            b0, b1 = take(), take()
            distance = ((t & 8) << 11) + ((b0 | b1 << 8) >> 2)
            if distance == 0:
                return bytes(out)
            copy_match(distance + 16384, n + 2)
            tail = b0 & 3
        literals(tail)
        state = tail
        t = take()


def map_cells(path):
    text = open(path, encoding='latin1').read()
    section = re.search(r'^\[IsoMapPack5\]\s*\n((?:\d+=.*\n)+)', text, re.M).group(1)
    data = base64.b64decode(''.join(line.split('=', 1)[1].strip() for line in section.splitlines()))
    raw = bytearray()
    at = 0
    while at < len(data):
        packed, _size = struct.unpack_from('<HH', data, at)
        at += 4
        raw += lzo1x_decompress(data[at:at + packed])
        at += packed
    return [struct.unpack_from('<HHiBB', raw, i) for i in range(0, len(raw) - 10, 11)]
