#!/usr/bin/env bash
# Opens the built macOS app on GitHub's Mac runner and keeps a screenshot of
# each first screen, as no one has a Mac to try it on (CH-92, CH-93,
# D-APP-177). A fresh data folder shows the privacy promise; each scenario,
# seeded by the test-data tool into the folder the app reads, shows where it
# opens. A launch that is not running after 20 s fails the step.
#
# Use: mac-shots.sh <app bundle> <test-data tool> <out folder>
set -euo pipefail

app=$1
tool=$2
out=$3
data="$HOME/Library/Application Support/org.freeorbit.desktop"
name=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$app/Contents/Info.plist")
mkdir -p "$out"

codesign --verify --verbose=2 "$app"

# shot <picture name> [scenario]: a clean data folder, seeded when a scenario
# is named, then one launch, one picture, and a quit.
shot() {
  rm -rf "$data"
  if [ -n "${2:-}" ]; then
    mkdir -p "$data"
    "$tool" scenario "$2" --data "$data"
  fi
  open -n "$app"
  sleep 20
  if ! pgrep -x "$name" > /dev/null; then
    echo "$name was not running 20 s after it opened on ${2:-a fresh install}."
    exit 1
  fi
  screencapture -x "$out/$1.png" || echo "No screenshot of $1: the runner refused screen capture."
  pkill -x "$name" || true
  # Wait for it to quit, so the next launch is a new one.
  for _ in $(seq 1 20); do pgrep -x "$name" > /dev/null || break; sleep 0.5; done
}

shot macos-first-run
# The resume offer, with Uplink and Downlink paused (APP-11.4).
shot macos-resume-offer app-small
# Uplink's Accounts, reopened at item 0007 (APP-11).
shot macos-uplink-accounts app-paused-resume
# The catalog, the app's home.
shot macos-catalog app-paused-catalog
