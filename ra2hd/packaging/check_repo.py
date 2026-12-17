"""Refuse files the RA2 HD repository must not carry.

    python3 ra2hd/packaging/check_repo.py [--base REV]

Checks every file the fork adds or changes against the upstream release it
is based on (`git diff --name-only <base>`), plus staged and untracked,
not ignored files. The base is by default the upstream side of the newest
"Merge upstream VERA20K ..." merge on the current branch's first-parent
line (tools/ra2hd/sync_upstream.sh writes that message), so it needs no
upstream tag: a clone of the fork has none of them. `--base` takes any
revision. Upstream's own files (its synthetic test archives under
`.github/release/windows/test-game`, for one) are upstream's, and the
Electron project in `electron/` is published as it was (release 0.5):
neither is checked. Refused:

- any file over 50 MB (GitHub's warning size; the release volumes are
  uploaded as release assets, never committed);
- retail game file names: archives and data (`*.mix`, `*.csf`, `*.bik`,
  `*.shp`, `*.vxl`, `*.hva`, `*.tmp` art, `*.pal`, `*.aud`, `*.wav`), and
  copies of the retail INIs (`rules*.ini`, `art*.ini`, `ai*.ini`, ...);
- images over 1 MB outside the fork's source tree (docs images stay small).

Exit status 1 lists what was refused.
"""
import argparse
import os
import re
import subprocess
import sys

LIMIT = 50 * 1000 * 1000
DOC_IMAGE_LIMIT = 1000 * 1000
RETAIL_EXT = re.compile(r'\.(mix|csf|bik|shp|vxl|hva|pal|aud|wav|tem|sno|urb|ubn|des|lun)$', re.I)
RETAIL_INI = re.compile(
    r'^(rules|rulesmd|art|artmd|ai|aimd|sound|soundmd|eva|evamd|theme|thememd|battle|battlemd|'
    r'mapsel|mapselmd|missions|missionmd|keyboard|keyboardmd|ra2|ra2md|ui|uimd|coop|coopmd|'
    r'mpmodes|mpmodesmd)\.ini$', re.I)
IMAGE = re.compile(r'\.(png|jpe?g|gif|webp|bmp|pcx)$', re.I)


def git(*args):
    return subprocess.run(['git', *args], capture_output=True, text=True, check=True).stdout


def paths(command, *args):
    """The paths a git command lists with -z: unquoted, whatever their
    characters (core.quotePath would quote non-ASCII names)."""
    return set(git(command, '-z', *args).split('\0'))


def resolve(rev):
    """The commit `rev` names, or None."""
    done = subprocess.run(['git', 'rev-parse', '--verify', '--quiet', f'{rev}^{{commit}}'],
                          capture_output=True, text=True)
    return done.stdout.strip() if done.returncode == 0 else None


def find_base(base):
    """The upstream commit to diff against; exits with a hint when none."""
    if base:
        commit = resolve(base)
        if not commit:
            sys.exit(f'check_repo: no revision {base!r} (a fork clone has no upstream tags; '
                     'leave out --base to use the last upstream merge, or fetch upstream\'s tags)')
        return commit
    parents = git('log', '-1', '--first-parent', '--merges', '--format=%P',
                  '--grep=^Merge upstream VERA20K ', 'HEAD').split()
    if len(parents) < 2:
        sys.exit('check_repo: no "Merge upstream VERA20K" merge on this branch; pass --base')
    return parents[1]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--base', default=None,
                    help='the upstream release the fork is based on (default: the last upstream merge)')
    a = ap.parse_args()
    os.chdir(git('rev-parse', '--show-toplevel').strip())
    base = find_base(a.base)
    names = paths('diff', '--name-only', '--diff-filter=AMR', base)
    names |= paths('diff', '--name-only', '--cached', '--diff-filter=AMR')
    names |= paths('ls-files', '--others', '--exclude-standard')
    refused = []
    for name in sorted(n for n in names if n and os.path.isfile(n) and not n.startswith('electron/')):
        size = os.path.getsize(name)
        base = os.path.basename(name)
        if size > LIMIT:
            refused.append(f'{name}: {size / 1e6:.1f} MB, over 50 MB')
        if RETAIL_EXT.search(base) or RETAIL_INI.match(base):
            refused.append(f'{name}: a retail game file name')
        if IMAGE.search(base) and size > DOC_IMAGE_LIMIT and not name.startswith('src/'):
            refused.append(f'{name}: image of {size / 1e6:.1f} MB, over 1 MB')
    for line in refused:
        print('refused', line)
    print(f'{len(names)} files checked, {len(refused)} refused')
    sys.exit(1 if refused else 0)


if __name__ == '__main__':
    main()
