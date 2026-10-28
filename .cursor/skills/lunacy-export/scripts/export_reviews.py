#!/usr/bin/env python3
"""Export Lunacy frames to PNG and SVG review copies."""

import base64
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
REVIEW = ROOT / "docs" / "design" / "review"
sys.path.insert(0, str(ROOT / ".cursor" / "skills" / "lunacy" / "scripts"))
import review_status  # noqa: E402


class Mcp:
    def __init__(self):
        self.proc = subprocess.Popen(
            ["/usr/bin/lunacy", "-mcp"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        )
        self.next_id = 1

    def send(self, message):
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()

    def read(self):
        line = self.proc.stdout.readline()
        if not line:
            raise RuntimeError("Lunacy MCP closed the connection")
        return json.loads(line)

    def request(self, method, params=None):
        msg_id = self.next_id
        self.next_id += 1
        message = {"jsonrpc": "2.0", "id": msg_id, "method": method}
        if params is not None:
            message["params"] = params
        self.send(message)
        while True:
            reply = self.read()
            if reply.get("id") == msg_id:
                if "error" in reply:
                    raise RuntimeError(json.dumps(reply["error"]))
                return reply.get("result")

    def notify(self, method):
        self.send({"jsonrpc": "2.0", "method": method})

    def close(self):
        if self.proc.poll() is None:
            self.proc.terminate()


def tool_payload(result):
    if not isinstance(result, dict):
        raise RuntimeError(f"unexpected tool result: {result!r}"[:500])
    if result.get("isError"):
        raise RuntimeError(json.dumps(result)[:500])
    texts = []
    blobs = []
    for item in result.get("content") or []:
        if item.get("type") == "text" and item.get("text"):
            texts.append(item["text"])
        data = item.get("data")
        if data:
            blobs.append(base64.b64decode(data))
        resource = item.get("resource") or {}
        if resource.get("text"):
            texts.append(resource["text"])
        if resource.get("blob"):
            blobs.append(base64.b64decode(resource["blob"]))
    return texts, blobs


def parse_json_text(text):
    start = min((i for i in (text.find("{"), text.find("[")) if i >= 0), default=-1)
    if start < 0:
        raise RuntimeError(f"no JSON in tool text: {text[:300]}")
    return json.loads(text[start:])


def call_tool(mcp, name, arguments):
    return mcp.request("tools/call", {"name": name, "arguments": arguments})


def layers_in_area(mcp, x, y, width, height, max_depth):
    result = call_tool(
        mcp,
        "get_layers_in_area",
        {
            "x": int(x),
            "y": int(y),
            "width": int(width),
            "height": int(height),
            "maxDepth": max_depth,
        },
    )
    texts, _blobs = tool_payload(result)
    if not texts:
        raise RuntimeError("get_layers_in_area returned no text")
    payload = parse_json_text("\n".join(texts))
    if isinstance(payload, dict):
        return [payload]
    return payload


def review_folder(section_name):
    if section_name == "App":
        return "app"
    return section_name


def discover_frames(mcp):
    sections = []
    for layer in layers_in_area(mcp, -8000, -8000, 30000, 30000, 1):
        if layer.get("_t") == "SECTION":
            sections.append(layer)
    frames = []
    for section in sections:
        pos = section.get("pos") or [0, 0]
        size = section.get("size") or [0, 0]
        detailed = layers_in_area(mcp, pos[0], pos[1], size[0], size[1], 2)
        children = []
        for item in detailed:
            if item.get("id") == section.get("id"):
                children = item.get("layers") or []
                break
        folder = review_folder(section.get("name") or "section")
        for child in children:
            if child.get("_t") != "FRAME" or not child.get("name") or not child.get("id"):
                continue
            frames.append((folder, child["id"], child["name"]))
    return frames


def save_export(result, dest: Path):
    _texts, blobs = tool_payload(result)
    if not blobs:
        raise RuntimeError(f"no image data for {dest.name}")
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(blobs[0])
    return dest.stat().st_size


def main():
    wanted = sys.argv[1:]
    mcp = Mcp()
    try:
        mcp.request(
            "initialize",
            {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "lunacy-export", "version": "1"},
            },
        )
        mcp.notify("notifications/initialized")
        frames = discover_frames(mcp)
        if wanted:
            missing = [name for name in wanted if name not in {frame[2] for frame in frames}]
            frames = [frame for frame in frames if frame[2] in wanted]
            if missing:
                raise SystemExit("unknown frame: " + ", ".join(missing))
        if not frames:
            raise SystemExit("no frames to export")
        for folder, layer_id, name in frames:
            out_dir = REVIEW / folder
            for fmt, suffix in (("PNG", ".png"), ("SVG", ".svg")):
                result = call_tool(
                    mcp,
                    "export",
                    {
                        "layerIds": [layer_id],
                        "format": fmt,
                        "scale": 1,
                        "mergeObjects": False,
                    },
                )
                size = save_export(result, out_dir / f"{name}{suffix}")
                print(f"wrote docs/design/review/{folder}/{name}{suffix} {size}", flush=True)
            review_status.record_frame(folder, name)
            print(f"recorded docs/design/review/export.json {name}", flush=True)
    finally:
        mcp.close()


if __name__ == "__main__":
    main()
