#!/usr/bin/env bash
# Write one plugin's synthetic profiles and its committed edge fixtures.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$ROOT"

DEFAULT_PROFILE_OUT="target/testdata"
DEFAULT_FIXTURES_ROOT="tools/testdata/fixtures"
DEFAULT_FORMAT="zip"

plugin=""
profile=""
fixtures=""
profile_out=""
fixtures_out=""
format="$DEFAULT_FORMAT"
seed=""

usage() {
  cat <<EOF
usage: generate.sh <plugin> [profile] [fixtures] [options]

  plugin     A plugin listed by: cargo run -p dealphabet-testdata -- plugins
  profile    all, none, or the selected plugin's comma-separated profile names.
             Omitted means all profiles for that plugin.
  fixtures   all or none. Omitted means all fixtures for that plugin.

options:
  --plugin ID             Same as the plugin argument.
  --profile NAME          Same as the profile argument. Repeating adds names.
  --fixtures all|none     Same as the fixtures argument.
  --profile-out PATH      Directory, or a .zip/.tgz file when one profile is selected.
                          Default: ${DEFAULT_PROFILE_OUT}/<plugin>/<profile>.<format>
  --fixtures-out PATH     Default: ${DEFAULT_FIXTURES_ROOT}/<plugin>
  --format zip|tgz        Default: ${DEFAULT_FORMAT}
  --seed N                Default: the generator's seed (20261028)

Profiles are not committed. Fixtures under ${DEFAULT_FIXTURES_ROOT} are committed.
EOF
}

die() { echo "error: $*" >&2; exit 1; }

contains() {
  local needle="$1"
  shift
  local item
  for item in "$@"; do
    [[ "$item" == "$needle" ]] && return 0
  done
  return 1
}

split_csv() {
  local raw="$1"
  local -n dest="$2"
  local part
  IFS=',' read -ra parts <<<"$raw"
  for part in "${parts[@]}"; do
    [[ -n "$part" ]] || die "empty name in '$raw'"
    dest+=("$part")
  done
}

add_profiles() {
  local name
  for name in "$@"; do
    [[ "$name" == "all" || "$name" == "none" ]] && die "mix specific profiles with $name"
    contains "$name" "${profiles_for_plugin[@]}" || die "profile must be all, none, or one of: ${profiles_for_plugin[*]}"
    contains "$name" "${chosen_profiles[@]}" || chosen_profiles+=("$name")
  done
}

positional=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    -h|--help) usage; exit 0 ;;
    --plugin) [[ $# -ge 2 ]] || die "--plugin needs an id"; plugin="$2"; shift 2 ;;
    --profile) [[ $# -ge 2 ]] || die "--profile needs a value"; profile="${profile:+$profile,}$2"; shift 2 ;;
    --fixtures) [[ $# -ge 2 ]] || die "--fixtures needs all or none"; fixtures="$2"; shift 2 ;;
    --profile-out) [[ $# -ge 2 ]] || die "--profile-out needs a path"; profile_out="$2"; shift 2 ;;
    --fixtures-out) [[ $# -ge 2 ]] || die "--fixtures-out needs a path"; fixtures_out="$2"; shift 2 ;;
    --format) [[ $# -ge 2 ]] || die "--format needs zip or tgz"; format="$2"; shift 2 ;;
    --seed) [[ $# -ge 2 ]] || die "--seed needs a number"; seed="$2"; shift 2 ;;
    --) shift; positional+=("$@"); break ;;
    -*) die "unknown option $1" ;;
    *) positional+=("$1"); shift ;;
  esac
done

[[ "$format" == "zip" || "$format" == "tgz" ]] || die "format must be zip or tgz"
if [[ -n "$seed" && ! "$seed" =~ ^[0-9]+$ ]]; then
  die "seed must be a number"
fi

for value in "${positional[@]}"; do
  if [[ -z "$plugin" ]]; then
    plugin="$value"
  elif [[ -z "$profile" ]]; then
    profile="$value"
  elif [[ -z "$fixtures" ]]; then
    fixtures="$value"
  else
    die "too many arguments; pass paths with --profile-out and --fixtures-out"
  fi
done
[[ -n "$plugin" ]] || die "choose a plugin; list them with: cargo run -p dealphabet-testdata -- plugins"

chosen_profiles=()
skip_profiles=0
skip_fixtures=0
mapfile -t profiles_for_plugin < <(cargo run -q -p dealphabet-testdata -- profiles "$plugin") ||
  die "could not list profiles for plugin '$plugin'"

if [[ -z "$profile" || "$profile" == "all" ]]; then
  chosen_profiles=("${profiles_for_plugin[@]}")
elif [[ "$profile" == "none" ]]; then
  skip_profiles=1
else
  split_csv "$profile" profile_parts
  add_profiles "${profile_parts[@]}"
fi

if [[ -z "$fixtures" || "$fixtures" == "all" ]]; then
  :
elif [[ "$fixtures" == "none" ]]; then
  skip_fixtures=1
else
  die "fixtures must be all or none"
fi

if [[ "$skip_profiles" -eq 1 && "$skip_fixtures" -eq 1 ]]; then
  die "nothing to write; profile and fixtures are both none"
fi

seed_args=()
if [[ -n "$seed" ]]; then
  seed_args=(--seed "$seed")
fi

if [[ "$skip_profiles" -eq 0 ]]; then
  if [[ "$profile_out" == *.zip || "$profile_out" == *.tgz ]]; then
    [[ ${#chosen_profiles[@]} -eq 1 ]] || die "--profile-out file needs exactly one profile"
    [[ "$profile_out" == *."$format" ]] || die "--profile-out extension must match --format $format"
    mkdir -p "$(dirname "$profile_out")"
    cargo run -p dealphabet-testdata -- generate "$plugin" "${chosen_profiles[0]}" --format "$format" --out "$profile_out" "${seed_args[@]}"
  else
    dir="${profile_out:-$DEFAULT_PROFILE_OUT/$plugin}"
    mkdir -p "$dir"
    for name in "${chosen_profiles[@]}"; do
      cargo run -p dealphabet-testdata -- generate "$plugin" "$name" --format "$format" --out "$dir/$name.$format" "${seed_args[@]}"
    done
  fi
fi

if [[ "$skip_fixtures" -eq 0 ]]; then
  out="${fixtures_out:-$DEFAULT_FIXTURES_ROOT/$plugin}"
  cargo run -p dealphabet-testdata -- fixtures "$plugin" --out "$out"
fi
