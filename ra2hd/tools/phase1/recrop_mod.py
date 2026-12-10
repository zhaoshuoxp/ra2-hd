"""Re-encode every APNG of a converted RA2HD mod folder in place with
`apng_frames.save_apng` (content-rectangle RGBA frames), checking that each
file decodes to the same frames as before.

    python3 recrop_mod.py <mod folder> [workers]
"""
import glob
import os
import sys
from multiprocessing import Pool

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from apng_frames import read_apng, save_apng  # noqa: E402


def same(old, new, mask):
    """Equal as VERA reads them: a picture's covered pixels and coverage, a
    mask's channels."""
    if len(old) != len(new):
        return False
    for a, b in zip(old, new):
        if mask:
            if not np.array_equal(a[..., :3], b[..., :3]):
                return False
        else:
            if not np.array_equal(a[..., 3], b[..., 3]):
                return False
            on = a[..., 3] > 0
            if not np.array_equal(a[on], b[on]):
                return False
    return True


def recrop(path):
    mask = path.endswith('.mask.png')
    before = os.path.getsize(path)
    old = read_apng(path)
    tmp = path + '.tmp'
    save_apng(old, tmp, mask=mask)
    new = read_apng(tmp)
    if not same(old, new, mask):
        os.remove(tmp)
        return path, before, before, False
    os.replace(tmp, path)
    return path, before, os.path.getsize(path), True


def main():
    root = sys.argv[1]
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else os.cpu_count()
    files = sorted(p for p in glob.glob(os.path.join(root, '**', '*.png'), recursive=True)
                   if '/terrain/' not in p)
    # Largest first, so the pool ends together.
    files.sort(key=os.path.getsize, reverse=True)
    total_before = total_after = 0
    failed = []
    with Pool(workers) as pool:
        for n, (path, before, after, ok) in enumerate(pool.imap_unordered(recrop, files), 1):
            total_before += before
            total_after += after
            if not ok:
                failed.append(path)
            if n % 100 == 0:
                print(f'{n}/{len(files)}', flush=True)
    print(f'{len(files)} files, {total_before / 2**20:.0f} MiB -> {total_after / 2**20:.0f} MiB')
    for path in failed:
        print('kept (frames differ):', path)


if __name__ == '__main__':
    main()
