#!/usr/bin/env bash
# Check free disk space, and clean only leftovers when it is low.
# Usage: check.sh [--dry-run] [minimum-free-gb]    (default 10)
#
# Nothing here needs a download afterward. Each step runs only if the disk is
# still short, cheapest first. Package caches, node_modules, and anything git
# tracks are never touched.
set -euo pipefail

dry=false
if [[ "${1:-}" == "--dry-run" ]]; then
  dry=true
  shift
fi
minimum="${1:-10}"
root="$(git rev-parse --show-toplevel)"
cd "$root"

free_gb() { df -BG --output=avail . | tail -1 | tr -dc '0-9'; }
enough() { (( $(free_gb) >= minimum )); }
report() { echo "$(free_gb) GB free, need $minimum GB."; }

# Remove a path only if it exists and git ignores it.
clear_path() {
  local path="$1"
  [[ -e "$path" ]] || return 0
  git check-ignore -q "$path" || { echo "skip $path: not ignored by git"; return 0; }
  local size
  size="$(du -sh "$path" | cut -f1)"
  if $dry; then
    echo "would remove $path ($size)"
  else
    rm -rf "$path"
    echo "removed $path ($size)"
  fi
}

report
if enough; then
  exit 0
fi

# Step 1: leftovers from testing. Nothing uses these again.
clear_path .cache/view
$dry || mkdir -p .cache/view
clear_path target/testdata
clear_path target/ai-real
clear_path target/tmp
if ! systemctl --user -q is-active dealphabet-agent-app.service 2>/dev/null; then
  if [[ -d /tmp/dealphabet-agent ]]; then
    if $dry; then echo "would remove /tmp/dealphabet-agent"; else rm -rf /tmp/dealphabet-agent; echo "removed /tmp/dealphabet-agent"; fi
  fi
fi
$dry || ! enough || { report; exit 0; }

# The next steps change what a running build needs, so wait for it to finish.
if pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; then
  echo "A build is running, so build output was left alone. Run this again when it ends."
  report
  exit 1
fi

# Step 2: incremental build data. The next build is slower, and nothing downloads.
clear_path target/debug/incremental
clear_path target/release/incremental
$dry || ! enough || { report; exit 0; }

# Step 3: build output untouched for a week, mostly from old dependency versions.
# Cargo rebuilds anything it still needs from sources already on this computer.
if [[ -d target/debug/deps ]]; then
  if $dry; then
    echo "would remove $(find target/debug/deps -type f -mtime +7 | wc -l) stale files from target/debug/deps"
  else
    find target/debug/deps -type f -mtime +7 -delete
    echo "removed stale files from target/debug/deps"
  fi
fi

report
if ! $dry && ! enough; then
  echo "Still short. What is left is in use, so ask Ken. Largest here:"
  du -sh target node_modules .git 2>/dev/null | sort -rh
  exit 1
fi
