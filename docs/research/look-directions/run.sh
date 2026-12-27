#!/bin/bash
# Shoots the four key frames in one draft look: run.sh <look|current> <light|dark> [out] [frame.html...]
R=$(git rev-parse --show-toplevel); H="$R/docs/research/look-directions"; F="$R/docs/design/frames"
look=$1; app=$2; out=${3:-$R/.cache/view/looks}; shift 3 2>/dev/null
frames=("$@"); [ ${#frames[@]} -eq 0 ] && frames=("$F/app/catalog/app-catalog.html" "$F/uplink/overview/gm-overview.html" "$F/uplink/move/gm-move.html" "$F/downlink/overview/dr-overview.html")
cd "$R" && node "$H/shoot.mjs" "$out" "$look" "$app" "${frames[@]}"
