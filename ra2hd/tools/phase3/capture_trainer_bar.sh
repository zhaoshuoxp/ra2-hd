#!/bin/bash
# Phase-3 trainer bar captures: the Economy pop-up with a tooltip, then the
# Units pop-up (two columns) with capture on, then the bar closed again,
# in HD at 200% and retail at 100% and 200%, in three languages.
set -u
eval "$(python3 "$(dirname "$0")/../ra2hd_paths.py" --shell)"  # RA2HD_* paths (ra2hd/config.toml)
out="$RA2HD_WORK/phase3/work/captures/trainer-popup"
mkdir -p "$out"
S="150:ClickTrainer:0,160:KeepMinimum,200:PointTrainer:7,1600:ClickTrainer:1,1610:Capture,1620:PointTrainer:13,3100:ClickTrainer:1,3150:Probe"
for cfg in "1 200" "0 100" "0 200"; do
  set -- $cfg; hd=$1; z=$2
  for lang in en zh-CN zh-TW; do
    tag=$([ $hd = 1 ] && echo hd || echo retail)-$z-$lang
    d=$(HD=$hd LANG_TAG=$lang ZOOM=$z bash "$(dirname "$0")/run_trainer.sh" popup-$tag "$S" 3300 "1500,3000,3250" 2>/dev/null | tail -1)
    python3 - "$d" "$out" "$tag" <<'PY'
import sys, glob
from PIL import Image
d, out, tag = sys.argv[1:]
shots = sorted(glob.glob(d + '/SCRN*.pcx'))
for name, path in zip(['economy', 'units', 'closed'], shots):
    Image.open(path).convert('RGB').save(f'{out}/{tag}-{name}.png')
print(tag, len(shots), d)
PY
  done
done
