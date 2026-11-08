#!/usr/bin/env python3
"""Render design frames to PNG review copies, at 1280 by 800.

    python3 tools/design/render.py                  every frame
    python3 tools/design/render.py app              every frame in one area
    python3 tools/design/render.py gm-accounts ...  named frames

Frames are docs/design/frames/<area>/<section>/<frame>.html.
PNGs go to docs/design/review/<area>/<section>/<frame>.png.
"""

import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FRAMES = ROOT / "docs" / "design" / "frames"
REVIEW = ROOT / "docs" / "design" / "review"
# Chromium needs a writable profile, and the sandbox only allows the workspace.
PROFILES = ROOT / ".cache" / "chromium-design"
WIDTH, HEIGHT = 1280, 800


def all_frames():
    # <area>/<section>/<frame>.html; shared/ holds the styles, not frames.
    return sorted(p for p in FRAMES.glob("*/*/*.html") if p.parts[-3] != "shared")


def area_of(frame):
    return frame.relative_to(FRAMES).parts[0]


def pick(args):
    frames = all_frames()
    if not args:
        return frames
    picked = []
    for arg in args:
        match = [
            p
            for p in frames
            if arg in (p.stem, area_of(p), f"{area_of(p)}/{p.parent.name}")
        ]
        if not match:
            sys.exit(f"No frame or area named {arg!r} under {FRAMES}")
        picked += match
    return picked


def render(frame):
    out = REVIEW / frame.relative_to(FRAMES).with_suffix(".png")
    out.parent.mkdir(parents=True, exist_ok=True)
    profile = PROFILES / frame.stem
    result = subprocess.run(
        [
            "chromium",
            "--headless",
            "--disable-gpu",
            "--no-sandbox",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            f"--user-data-dir={profile}",
            f"--window-size={WIDTH},{HEIGHT}",
            f"--screenshot={out}",
            frame.as_uri(),
        ],
        capture_output=True,
        text=True,
        timeout=60,
    )
    shutil.rmtree(profile, ignore_errors=True)
    if result.returncode != 0 or not out.exists():
        return frame, f"failed: {result.stderr.strip().splitlines()[-1:]}"
    return frame, str(out.relative_to(ROOT))


def main():
    frames = pick(sys.argv[1:])
    failed = False
    with ThreadPoolExecutor(max_workers=4) as pool:
        for frame, message in pool.map(render, frames):
            print(f"{frame.stem}: {message}")
            failed |= message.startswith("failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
