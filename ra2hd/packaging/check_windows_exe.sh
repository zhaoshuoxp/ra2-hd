#!/bin/bash
# RA2 HD fork (tools/ra2hd/README.md, topic 51): refuse a Windows program
# whose loading page still names VERA20K's source with its commit, and say
# when the program was not built from this checkout's commit. The packaging
# scripts take the program as a file, so an older workflow download would
# otherwise go into a new package unnoticed.
#
#   ra2hd/packaging/check_windows_exe.sh EXE
set -euo pipefail
exe="${1:?usage: check_windows_exe.sh EXE}"
repo="$(cd "$(dirname "$0")/../.." && pwd)"
if LC_ALL=C grep -a -q 'github\.com/YuriPlanet/vera20k/tree/[0-9a-f]' "$exe"; then
  echo "$exe is an old Windows program: its loading page names a VERA20K commit" >&2
  echo "(RA2 HD 1.1.0 or an earlier 1.1.1 build). Use the vera20k.exe of the newest" >&2
  echo "\"RA2 HD Windows program\" workflow run." >&2
  exit 1
fi
head="$(git -C "$repo" rev-parse HEAD)"
if ! LC_ALL=C grep -a -q "$head" "$exe"; then
  echo "note: $exe was not built from this checkout's commit (${head:0:9})" >&2
fi
