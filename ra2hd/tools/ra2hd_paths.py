"""Where the RA2 HD tools find their inputs and write their outputs.

Every path a tool needs outside this repository comes from here, so the
tools carry no machine's paths. The values come from, in order:

1. an environment variable (`RA2HD_WORK`, `RA2HD_ELECTRON`, ...); a
   relative path is the current directory's;
2. `ra2hd/config.toml` (gitignored; copy `ra2hd/config.example.toml`); a
   relative path is the repository's (`work = "ra2hd/work"`). Python 3.11+
   reads it with tomllib; an older Python (macOS's python3 is 3.9) reads
   the `key = "value"` lines the example shows;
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
import re
import sys

try:
    import tomllib
except ModuleNotFoundError:  # Python before 3.11
    tomllib = None

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..'))
CONFIG = os.path.join(REPO, 'ra2hd', 'config.toml')
KEYS = ('work', 'mod', 'electron', 'resources', 'game', 'bench', 'movies')
_config = None


_SECTION = re.compile(r'\[\s*([A-Za-z0-9_.-]+)\s*\]\s*(?:#.*)?')
_PAIR = re.compile(r'([A-Za-z0-9_-]+)\s*=\s*(?:"([^"\\]*)"|\'([^\']*)\')\s*(?:#.*)?')


def _parse_simple(text):
    """The [paths] table without tomllib: `key = "value"` (or 'value') lines,
    comments and section headers. Exits naming a [paths] line it cannot read."""
    table = {}
    section = None
    for number, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        if not line or line.startswith('#'):
            continue
        header = _SECTION.fullmatch(line)
        if header:
            section = header.group(1)
            continue
        if section != 'paths':
            continue
        pair = _PAIR.fullmatch(line)
        if not pair:
            sys.exit(f'ra2hd_paths: {CONFIG}:{number}: Python {sys.version_info[0]}.{sys.version_info[1]} '
                     'has no tomllib and reads only key = "value" lines (no escapes); '
                     'simplify the line or use Python 3.11+')
        table[pair.group(1)] = pair.group(2) if pair.group(2) is not None else pair.group(3)
    return table


def _load():
    global _config
    if _config is None:
        _config = {}
        if os.path.exists(CONFIG):
            if tomllib is not None:
                with open(CONFIG, 'rb') as f:
                    _config = tomllib.load(f).get('paths', {})
            else:
                with open(CONFIG, encoding='utf-8') as f:
                    _config = _parse_simple(f.read())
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
    value = os.environ.get('RA2HD_' + key.upper())
    if value:
        return os.path.abspath(os.path.expanduser(value))
    value = _load().get(key)
    if value:
        # Relative to the repository, as config.example.toml's `work` is.
        return os.path.abspath(os.path.join(REPO, os.path.expanduser(value)))
    value = _default(key)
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
        _load()  # a config it cannot read stops here, not as a missing key below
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
