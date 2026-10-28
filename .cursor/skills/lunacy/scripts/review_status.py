#!/usr/bin/env python3
"""Check whether review copies still match the saved Lunacy file.

The export script writes docs/design/review/export.json. A frame is in sync
when its PNG and SVG exist and Dealphabet.free still has the hash recorded
at export time. Print one block per frame and exit 1 if any is not in sync.
"""

import hashlib
import json
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SOURCE = ROOT / "docs" / "design" / "Dealphabet.free"
REVIEW = ROOT / "docs" / "design" / "review"
STAMP = REVIEW / "export.json"
SOURCE_REL = "docs/design/Dealphabet.free"


def file_sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def local_time(timestamp: float) -> str:
    return datetime.fromtimestamp(timestamp).astimezone().isoformat(timespec="seconds")


def now_local() -> str:
    return datetime.now().astimezone().isoformat(timespec="seconds")


def load_stamp(path: Path) -> dict:
    if not path.exists():
        return {"source": SOURCE_REL, "frames": {}}
    data = json.loads(path.read_text())
    data.setdefault("source", SOURCE_REL)
    data.setdefault("frames", {})
    return data


def save_stamp(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")


def record_frame(folder: str, name: str) -> None:
    """Call after both the PNG and the SVG for one frame have been written."""
    data = load_stamp(STAMP)
    data["source"] = SOURCE_REL
    data["frames"][name] = {
        "folder": folder,
        "source_sha256": file_sha256(SOURCE),
        "source_updated_at": local_time(SOURCE.stat().st_mtime),
        "exported_at": now_local(),
    }
    save_stamp(STAMP, data)


def frame_state(name: str, entry: dict | None, source_hash: str, source_updated_at: str) -> tuple[str, list[str]]:
    if entry is None:
        return "not exported", [
            f"  design saved: {source_updated_at}",
            "  exported: never",
        ]
    folder = entry.get("folder") or "app"
    lines = [
        f"  design saved: {source_updated_at}",
        f"  exported: {entry.get('exported_at', 'unknown')} from design saved {entry.get('source_updated_at', 'unknown')}",
    ]
    missing = [
        f"docs/design/review/{folder}/{name}{suffix}"
        for suffix in (".png", ".svg")
        if not (REVIEW / folder / f"{name}{suffix}").is_file()
    ]
    if missing:
        lines.extend(f"  missing: {path}" for path in missing)
        return "missing copy", lines
    if entry.get("source_sha256") != source_hash:
        lines.append("  The saved design changed after this export.")
        return "drift", lines
    lines.append(f"  png: docs/design/review/{folder}/{name}.png")
    lines.append(f"  svg: docs/design/review/{folder}/{name}.svg")
    return "in sync", lines


def main(argv: list[str]) -> int:
    if not SOURCE.is_file():
        print(f"missing {SOURCE_REL}", file=sys.stderr)
        return 1
    source_hash = file_sha256(SOURCE)
    source_updated_at = local_time(SOURCE.stat().st_mtime)
    frames = load_stamp(STAMP)["frames"]
    names = argv or sorted(frames)
    if not names:
        print("no exports recorded")
        print(f"  design saved: {source_updated_at}")
        return 1
    failed = False
    for name in names:
        state, lines = frame_state(name, frames.get(name), source_hash, source_updated_at)
        print(f"{name}: {state}")
        print("\n".join(lines))
        if state != "in sync":
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
