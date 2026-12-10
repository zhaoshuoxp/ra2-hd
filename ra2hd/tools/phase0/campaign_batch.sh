#!/bin/bash
# Phase-0: smoke-run every campaign scenario (YR, then RA2 mode).
here="$(cd "$(dirname "$0")" && pwd)"
yr="ALL01UMD ALL02UMD ALL03UMD ALL04DMD ALL05UMD ALL06UMD ALL07SMD SOV01UMD SOV02SMD SOV03UMD SOV04DMD SOV05UMD SOV06UMD SOV07UMD"
ra2="TRN01T TRN02T ALL01T ALL02S ALL03U ALL04U ALL05S ALL06U ALL07T ALL08U ALL09T ALL10S ALL11T ALL12S SOV01T SOV02T SOV03U SOV04S SOV05U SOV06T SOV07S SOV08U SOV09U SOV10T SOV11S SOV12S"
run() { local m=$1 r=$2; local side=0; case $m in SOV*) side=1;; esac
  d=$("$here/run_campaign.sh" "$m.MAP" $side 3000 $r); echo "$m ra2=$r $d"; }
for m in $yr; do run $m 0; done
for m in $ra2; do run $m 1; done
