#!/usr/bin/env python3
"""Render design frames to PNG review copies, at 1280 by 800 and at the
smallest window, 800 by 560 (APP-25).

    python3 tools/design/render.py                  every frame
    python3 tools/design/render.py app              every frame in one area
    python3 tools/design/render.py gm-accounts ...  named frames

Frames are docs/design/frames/<area>/<frame>.html.
PNGs go to docs/design/review/<area>/<frame>.png, and the small one to
docs/design/review/<area>/narrow/<frame>.png.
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
# (width, height, folder under the area). The wide one is what Ken reviews.
SIZES = [(1280, 800, ""), (800, 560, "narrow")]


def all_frames():
    return sorted(
        p for p in FRAMES.glob("*/*.html") if p.parent.name != "shared"
    )


def pick(args):
    frames = all_frames()
    if not args:
        return frames
    picked = []
    for arg in args:
        match = [p for p in frames if p.stem == arg or p.parent.name == arg]
        if not match:
            sys.exit(f"No frame or area named {arg!r} under {FRAMES}")
        picked += match
    return picked


def render(job):
    frame, (width, height, folder) = job
    out = REVIEW / frame.parent.name / folder / f"{frame.stem}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    profile = PROFILES / f"{frame.stem}-{width}"
    result = subprocess.run(
        [
            "chromium",
            "--headless",
            "--disable-gpu",
            "--no-sandbox",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            f"--user-data-dir={profile}",
            f"--window-size={width},{height}",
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
        jobs = [(frame, size) for frame in frames for size in SIZES]
        for frame, message in pool.map(render, jobs):
            print(f"{frame.stem}: {message}")
            failed |= message.startswith("failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
