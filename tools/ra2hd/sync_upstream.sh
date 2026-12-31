#!/bin/bash
# RA2 HD fork: merge upstream VERA20K into a sync branch, then check it.
# See tools/ra2hd/README.md, "Syncing with upstream".
#
#   tools/ra2hd/sync_upstream.sh            fetch, report overlaps, merge the newest release
#                                           tag into ra2hd/sync-<date>
#
# The fork takes upstream's release tags only (vX.Y.Z, owner decision
# 2026-12-04), never upstream/main between them. The remote `upstream` is
# VERA20K (github.com/yuriplanet/vera20k); `origin` is the owner's repository.
#   tools/ra2hd/sync_upstream.sh --check    build, fork tests, fidelity, captures
#
# Environment: RA2HD_BENCH (default ~/RA2HD-Phase2-Bench), RA2HD_RUNS (where
# runs and captures go, default ~/RA2HD/phase1/work/runs.noindex/sync).
set -euo pipefail
repo="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$repo"
# The branch to sync: the current one (main on the owner's repository).
fork="${RA2HD_FORK:-$(git rev-parse --abbrev-ref HEAD)}"
# Upstream's READMEs: the fork keeps its own, README.md in Simplified
# Chinese (the repository's front page) and README.en.md in English, and
# drops upstream's translations (owner, 2026-12-10), which are in
# docs/readme/ since v0.5.4 (at the root before it).
own_readmes="README.md README.en.md"
dropped_readmes="docs/readme/README.*.md README.zh-CN.md README.ar.md README.de.md README.es.md README.ko.md
  README.ru.md README.sv.md README.th.md README.tr.md README.vi.md README.zh-TW.md"
bench="${RA2HD_BENCH:-$HOME/RA2HD-Phase2-Bench}"
runs="${RA2HD_RUNS:-$HOME/RA2HD/phase1/work/runs.noindex/sync}"
# Tests of the files the fork changes (tools/ra2hd/README.md, "Topics").
tests="sprite_atlas picture_atlas hd_terrain overlay_atlas bridge_atlas hd_art asset_manager
  options_profile upscale_pass redraw_gate frame_pacer architecture_guards ra2hd_app display_scale
  hd_ui hd_text shell_surface_present text_engine bit_font hd_menu_scene ra2hd sidebar_smoothing
  edge_smooth trainer hd_switch building_voxel main_menu_dialogs::options"

check() {
  local stamp out failed=""
  stamp=$(date +%Y%m%d-%H%M%S)
  out="$runs/check-$stamp"
  mkdir -p "$out"
  echo "== build"
  cargo build --release 2>&1 | tail -2
  echo "== fork tests"
  # A failure here may be upstream's own: run the failing test on a clean
  # `upstream/main` worktree before blaming the fork (README, "Checks").
  # shellcheck disable=SC2086
  # The fork's tests are in many crates since v0.5.0.
  # The remaining steps still run, but the check fails at its end (a test
  # build that does not compile counts too).
  if ! python3 -m tools.cargo_run -- test --workspace --lib --no-fail-fast -- $tests > "$out/tests.log" 2>&1; then
    echo "fork tests: FAILURES, see $out/tests.log" >&2
    failed="fork tests"
  fi
  grep -E '^test result|FAILED$' "$out/tests.log" || true
  echo "== fidelity: dense scene to frame 3100, HD mod and none"
  for tag in hd nohd; do
    local mod="" hd=0
    if [ "$tag" = hd ]; then mod="$bench/common/mods/RA2HD"; hd=1; fi
    (cd "$bench" && HD_MOD="$mod" VERA20K_BIN="$repo/target/release/vera20k" RESULTS_DIR="$out" \
      ZOOM=100 VSYNC=no HIDDEN_SIZE=2560x1600 \
      HD_ENV="VERA20K_PARITY_DIGEST=$out/digest-$tag.jsonl" \
      mac/run_bench.sh common/maps/p1_dense.map fid-$tag 3100 0 $hd 1 10000 > /dev/null)
  done
  if cmp -s "$out/digest-hd.jsonl" "$out/digest-nohd.jsonl" && [ -s "$out/digest-hd.jsonl" ]; then
    echo "fidelity: identical over $(wc -l < "$out/digest-hd.jsonl") ticks"
  else
    echo "fidelity: DIFFERENT (or missing): $out/digest-*.jsonl" >&2
    exit 1
  fi
  echo "== captures: three bases at frames 2262 and 4524, HD and retail, 178%"
  for pan in 209,142 176,170 123,63; do
    for art in hd orig; do
      local mod="" hd=0
      if [ "$art" = hd ]; then mod="$bench/common/mods/RA2HD"; hd=1; fi
      (cd "$bench" && HD_MOD="$mod" VERA20K_BIN="$repo/target/release/vera20k" RESULTS_DIR="$out" \
        PAN=$pan ZOOM=100 COUNTRIES="0 8 0 8 0 8 9 9" VSYNC=no HIDDEN_SIZE=2560x1600 FROM_FRAME=10 \
        HD_ENV="VERA20K_CAMERA_ZOOM=178 VERA20K_EDGE_SMOOTH=1 VERA20K_SPAWN_SHOT_FRAMES=2262,4524" \
        mac/run_bench.sh common/maps/p1_dense.map "cap-$art-${pan/,/x}" 4560 0 $hd 1 10000 > /dev/null)
    done
  done
  python3 - "$out" "$runs" <<'EOF'
import glob, os, sys
from PIL import Image, ImageChops
out, runs = sys.argv[1:]
previous = sorted(d for d in glob.glob(os.path.join(runs, 'check-*')) if d != out)
previous = previous[-1] if previous else None
for run in sorted(glob.glob(os.path.join(out, 'cap-*'))):
    label = os.path.basename(run).rsplit('-', 2)[0]
    for shot in sorted(glob.glob(os.path.join(run, 'SCRN*.pcx'))):
        name = f'{label}-{os.path.basename(shot)[:-4]}.png'
        image = Image.open(shot).convert('RGB')
        image.save(os.path.join(out, name))
        before = previous and os.path.join(previous, name)
        if before and os.path.exists(before):
            diff = ImageChops.difference(image, Image.open(before).convert('RGB')).convert('L')
            changed = sum(diff.point(lambda v: 255 if v > 24 else 0).histogram()[255:])
            print(f'{name}: {100 * changed / (image.width * image.height):.2f}% pixels changed')
        else:
            print(f'{name}: no previous capture')
EOF
  if [ -n "$failed" ]; then
    echo "check FAILED ($failed, see $out/tests.log); captures in $out" >&2
    exit 1
  fi
  echo "check passed; captures in $out"
}

if [ "${1:-}" = --check ]; then
  check
  exit 0
fi

if [ -n "$(git status --porcelain)" ]; then
  echo "the working tree has changes; commit or stash them first" >&2
  exit 1
fi
git config rerere.enabled true
git config rerere.autoupdate true
git fetch --quiet --tags upstream
# The newest release tag on upstream's main: vX.Y.Z, no dev-build suffix.
upstream=$(git tag --merged upstream/main --sort=-v:refname --list 'v*' |
  grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | head -1 || true)
if [ -z "$upstream" ]; then
  echo "no release tag on upstream/main" >&2
  exit 1
fi
if git merge-base --is-ancestor "$upstream" "$fork"; then
  echo "the fork already has $upstream, upstream's newest release: nothing to sync"
  exit 0
fi
echo "== syncing to upstream release $upstream ($(git rev-parse --short "$upstream^{commit}"))"
base=$(git merge-base "$fork" "$upstream")
echo "== upstream since the last sync: $(git rev-list --count --first-parent "$base..$upstream") merges"
fork_files=$(git diff --name-only "$base" "$fork")
echo "== upstream PRs touching fork files, by how many they touch (read these for duplicate fixes)"
for file in $fork_files; do
  git log --first-parent --format='%h %s' "$base..$upstream" -- "$file"
done | sort | uniq -c | sort -rn
branch="ra2hd/sync-$(date +%Y%m%d)"
git switch --quiet -c "$branch" "$fork"
git merge --no-ff --no-commit "$upstream" > /dev/null || true
# Keep the fork's READMEs whatever upstream changed in them.
for file in $own_readmes; do
  git checkout --quiet "$fork" -- "$file"
done
# A name may be a pattern: git matches it against the index (where a dropped
# file upstream changed is a conflict), the shell against the files.
set -f
for file in $dropped_readmes; do
  git rm --quiet --cached --ignore-unmatch -- "$file"
done
set +f
# shellcheck disable=SC2086
rm -f -- $dropped_readmes
message="Merge upstream VERA20K $upstream ($(git rev-parse --short "$upstream^{commit}")) into the RA2 HD fork"
printf '%s\n' "$message" > "$(git rev-parse --git-path MERGE_MSG)"
if [ -z "$(git diff --name-only --diff-filter=U)" ]; then
  git commit --quiet --no-edit -m "$message"
  echo "merged cleanly on $branch; now run: tools/ra2hd/sync_upstream.sh --check"
else
  echo
  echo "conflicts on $branch (tools/ra2hd/README.md, \"Resolving a conflict\"):"
  git diff --name-only --diff-filter=U
  echo "resolve, git add, git commit --no-edit, then: tools/ra2hd/sync_upstream.sh --check"
  exit 2
fi
