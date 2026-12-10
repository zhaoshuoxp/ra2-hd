"""Build the package's packed mod from the loose phase-1 mod.

repack_mod.py <loose mod> <out dir>
Top-level PNGs -> expandmd90.mix; 4x PNGs -> 4x/expandmd90.mix + 4x/expandmd91.mix
(split under the 4 GB MIX cap); everything else cloned; self links skipped.
"""
import os as _os, sys as _sys
_sys.path.insert(0, _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..'))
import ra2hd_paths as P  # noqa: E402  paths from ra2hd/config.toml
import os, subprocess, sys, shutil
src, out = sys.argv[1:]
tools = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'phase1', 'pack_mix.py')
if os.path.exists(out):
    sys.exit(f'{out} exists')
os.makedirs(out)
stage = out + '.stage'
shutil.rmtree(stage, ignore_errors=True)
os.makedirs(stage + '/2x'); os.makedirs(stage + '/4a'); os.makedirs(stage + '/4b')
for name in sorted(os.listdir(src)):
    path = os.path.join(src, name)
    if os.path.islink(path):
        print('skip link', name); continue
    if os.path.isfile(path) and name.lower().endswith('.png'):
        os.link(path, f'{stage}/2x/{name}'); continue
    if name == '4x':
        os.makedirs(f'{out}/4x')
        files = sorted(n for n in os.listdir(path) if n.lower().endswith('.png'))
        others = [n for n in os.listdir(path) if not n.lower().endswith('.png')]
        assert not others, others
        total = sum(os.path.getsize(f'{path}/{n}') for n in files)
        half, acc = total / 2, 0
        for n in files:
            dest = '4a' if acc < half else '4b'
            acc += os.path.getsize(f'{path}/{n}')
            os.link(f'{path}/{n}', f'{stage}/{dest}/{n}')
        continue
    subprocess.run(['cp', '-cR', path, f'{out}/{name}'], check=True)
for folder, archive in [('2x', f'{out}/expandmd90.mix'), ('4a', f'{out}/4x/expandmd90.mix'), ('4b', f'{out}/4x/expandmd91.mix')]:
    subprocess.run(['python3', tools, f'{stage}/{folder}', archive], check=True)
    print(archive, len(os.listdir(f'{stage}/{folder}')), os.path.getsize(archive))
shutil.rmtree(stage)
