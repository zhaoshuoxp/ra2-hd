"""Pack a folder's loose files into one unencrypted RA2 MIX archive.

    python3 pack_mix.py <folder> <archive.mix> [--pattern '*.png'] [--remove]
                        [--base <old.mix>]

The archive holds every file of <folder> (not its subfolders) whose name
matches --pattern, keyed by the Westwood CRC of its upper-cased name, as
VERA20K's `mix_hash` reads it. Put a mod's pictures in an `expandmdNN.mix`
in the mod folder and VERA20K mounts it at startup; put the 4x pictures in a
`.mix` in the mod's `4x` folder and the 4x HD art setting reads it. With
--remove the packed files are deleted after the archive is written and read
back (loose files win over archives, so they must go). With --base the new
archive also keeps every entry of <old.mix> that the folder has no file for:
it adds pictures to a packed mod whose loose files are not at hand (<old.mix>
may be <archive.mix> itself).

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


def read_mix(path):
    """Every entry of an unencrypted MIX, by id."""
    with open(path, 'rb') as mix:
        flags, count, _size = struct.unpack('<IHI', mix.read(10))
        if flags:
            sys.exit(f'{path} is not an unencrypted MIX')
        index = [struct.unpack('<iII', mix.read(12)) for _ in range(count)]
        start = 10 + 12 * count
        entries = {}
        for ident, offset, length in index:
            mix.seek(start + offset)
            entries[ident] = mix.read(length)
            if len(entries[ident]) != length:
                sys.exit(f'{path} is cut short')
        return entries


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('folder')
    parser.add_argument('archive')
    parser.add_argument('--pattern', default='*.png')
    parser.add_argument('--remove', action='store_true')
    parser.add_argument('--base')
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
    kept = read_mix(args.base) if args.base else {}
    kept = {ident: data for ident, data in kept.items() if ident not in entries}

    def contents(ident):
        if ident in kept:
            return kept[ident]
        with open(os.path.join(args.folder, entries[ident]), 'rb') as src:
            return src.read()

    order = sorted([*entries, *kept])
    sizes = [len(kept[i]) if i in kept else os.path.getsize(os.path.join(args.folder, entries[i]))
             for i in order]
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
            out.write(contents(ident))
    os.replace(tmp, args.archive)

    # Read back: every entry where the index says, byte for byte.
    with open(args.archive, 'rb') as mix:
        flags, count, size = struct.unpack('<IHI', mix.read(10))
        index = [struct.unpack('<iII', mix.read(12)) for _ in range(count)]
        start = 10 + 12 * count
        for ident, offset, length in index:
            mix.seek(start + offset)
            if mix.read(length) != contents(ident):
                sys.exit(f'{entries.get(ident, ident)} differs in the archive')
    print(f'{args.archive}: {len(order)} files, {body / 2**20:.0f} MiB'
          + (f' ({len(kept)} kept from {args.base})' if args.base else ''))
    if args.remove:
        for name in names:
            os.remove(os.path.join(args.folder, name))
        print(f'removed {len(names)} loose files')


if __name__ == '__main__':
    main()
