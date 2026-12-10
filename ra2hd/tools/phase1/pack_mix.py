"""Pack a folder's loose files into one unencrypted RA2 MIX archive.

    python3 pack_mix.py <folder> <archive.mix> [--pattern '*.png'] [--remove]

The archive holds every file of <folder> (not its subfolders) whose name
matches --pattern, keyed by the Westwood CRC of its upper-cased name, as
VERA20K's `mix_hash` reads it. Put a mod's pictures in an `expandmdNN.mix`
in the mod folder and VERA20K mounts it at startup; put the 4x pictures in a
`.mix` in the mod's `4x` folder and the 4x HD art setting reads it. With
--remove the packed files are deleted after the archive is written and read
back (loose files win over archives, so they must go).

Format: u32 flags (0), u16 count, u32 body size, then `count` entries of
(i32 id, u32 offset, u32 size) sorted by signed id, then the bodies.
"""
import argparse
import fnmatch
import os
import struct
import sys
import zlib


def mix_id(name):
    """Westwood CRC-32 of the upper-cased name, padded to 4 bytes."""
    data = bytearray(name.upper().encode('ascii'))
    residue = len(data) % 4
    if residue:
        at = len(data) - residue
        data.append(residue)
        data.extend(data[at:at + 1] * (4 - residue - 1))
    value = zlib.crc32(bytes(data)) & 0xFFFFFFFF
    return value - (1 << 32) if value >= 1 << 31 else value


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('folder')
    parser.add_argument('archive')
    parser.add_argument('--pattern', default='*.png')
    parser.add_argument('--remove', action='store_true')
    args = parser.parse_args()

    names = sorted(
        name for name in os.listdir(args.folder)
        if os.path.isfile(os.path.join(args.folder, name))
        and fnmatch.fnmatch(name.lower(), args.pattern.lower())
    )
    entries = {}
    for name in names:
        ident = mix_id(name)
        if ident in entries:
            sys.exit(f'{name} and {entries[ident]} share the id {ident}')
        entries[ident] = name
    order = sorted(entries)
    sizes = [os.path.getsize(os.path.join(args.folder, entries[i])) for i in order]
    body = sum(sizes)
    if body >= 1 << 32 or len(order) >= 1 << 16:
        sys.exit('too large for one MIX: split the files')

    tmp = args.archive + '.tmp'
    with open(tmp, 'wb') as out:
        out.write(struct.pack('<IHI', 0, len(order), body))
        offset = 0
        for ident, size in zip(order, sizes):
            out.write(struct.pack('<iII', ident, offset, size))
            offset += size
        for ident in order:
            with open(os.path.join(args.folder, entries[ident]), 'rb') as src:
                out.write(src.read())
    os.replace(tmp, args.archive)

    # Read back: every entry where the index says, byte for byte.
    with open(args.archive, 'rb') as mix:
        flags, count, size = struct.unpack('<IHI', mix.read(10))
        index = [struct.unpack('<iII', mix.read(12)) for _ in range(count)]
        start = 10 + 12 * count
        for ident, offset, length in index:
            mix.seek(start + offset)
            with open(os.path.join(args.folder, entries[ident]), 'rb') as src:
                if mix.read(length) != src.read():
                    sys.exit(f'{entries[ident]} differs in the archive')
    print(f'{args.archive}: {len(order)} files, {body / 2**20:.0f} MiB')
    if args.remove:
        for name in names:
            os.remove(os.path.join(args.folder, name))
        print(f'removed {len(names)} loose files')


if __name__ == '__main__':
    main()
