"""Where the RA2 HD tools find their inputs and write their outputs.

Every path a tool needs outside this repository comes from here, so the
tools carry no machine's paths. The values come from, in order:

1. an environment variable (`RA2HD_WORK`, `RA2HD_ELECTRON`, ...);
2. `ra2hd/config.toml` (gitignored; copy `ra2hd/config.example.toml`);
3. the defaults below, which keep everything generated inside the
   repository's gitignored `ra2hd/work`.

Keys:
  work       the work tree: caches, dumps, captures and the phase records'
             data, laid out as `<work>/phase<N>/work/...`
  mod        the loose HD mod (the converters' output, or the downloaded mod
             volumes joined; `<work>/phase1/mod/RA2HD`)
  electron   a checkout of the Electron RA2 HD project (its `public/` and
             `node_modules/`), the source of the screens' art
  resources  that project's GameResources folder (`hd-packs`,
             `environment-packs`, `campaign`, ...), default `<electron>/.local`
  game       a retail game folder holding the RA2 and Yuri's Revenge archives
  bench      the bench package folder (its `common/maps` and test runs)
  movies     the HD movie pack folder `RA2HD-Movies` (KingsZNHONE's share),
             which the packages carry when it exists

Python: `import ra2hd_paths as P; P.get('game')`, `P.work('phase1/work/x')`,
`P.asset()`. Shell: `eval "$(python3 ra2hd/tools/ra2hd_paths.py --shell)"`
exports `RA2HD_<KEY>` for every key, plus `RA2HD_REPO` and `RA2HD_ASSET`.
"""
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..'))
CONFIG = os.path.join(REPO, 'ra2hd', 'config.toml')
KEYS = ('work', 'mod', 'electron', 'resources', 'game', 'bench', 'movies')
_config = None


def _load():
    global _config
    if _config is None:
        _config = {}
        if os.path.exists(CONFIG):
            with open(CONFIG, 'rb') as f:
                _config = tomllib.load(f).get('paths', {})
    return _config


def _default(key):
    if key == 'work':
        return os.path.join(REPO, 'ra2hd', 'work')
    if key == 'mod':
        return os.path.join(get('work'), 'phase1', 'mod', 'RA2HD')
    if key == 'resources':
        return os.path.join(get('electron'), '.local')
    if key == 'bench':
        return os.path.join(get('work'), 'bench')
    if key == 'movies':
        return os.path.join(get('work'), 'RA2HD-Movies')
    return None


def get(key):
    """The path for `key`; exits with a hint when an input has no value."""
    if key not in KEYS:
        raise KeyError(key)
    value = os.environ.get('RA2HD_' + key.upper()) or _load().get(key) or _default(key)
    if not value:
        sys.exit(f'ra2hd_paths: no path for "{key}": set RA2HD_{key.upper()} '
                 f'or [paths] {key} in {CONFIG}')
    return os.path.abspath(os.path.expanduser(value))


def work(*parts):
    """A path inside the work tree."""
    return os.path.join(get('work'), *parts)


def asset():
    """The release build of the engine's `asset` tool."""
    return os.environ.get('RA2HD_ASSET') or os.path.join(REPO, 'target', 'release', 'asset')


def _quote(value):
    return "'" + value.replace("'", "'\\''") + "'"


if __name__ == '__main__':
    if sys.argv[1:] == ['--shell']:
        print(f'export RA2HD_REPO={_quote(REPO)}')
        print(f'export RA2HD_ASSET={_quote(asset())}')
        for key in KEYS:
            try:
                value = get(key)
            except SystemExit:
                continue
            print(f'export RA2HD_{key.upper()}={_quote(value)}')
    elif len(sys.argv) == 2 and sys.argv[1] in KEYS:
        print(get(sys.argv[1]))
    else:
        sys.exit('usage: ra2hd_paths.py --shell | ' + ' | '.join(KEYS))
