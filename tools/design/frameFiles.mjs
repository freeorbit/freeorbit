// Where each design frame and its picture live. A frame is
// docs/design/frames/<area>/<section>/<frame>.html, and its picture is the
// same path under docs/design/review/ with .png. The section folder is its
// screens.md heading as a slug, so tools find a frame by name and need not
// know its section.

import { readdirSync } from "node:fs";
import { join, resolve } from "node:path";

export const ROOT = resolve(import.meta.dirname, "../..");

/** A section heading as its folder name, such as "Ask and send" to "ask-and-send". */
export function sectionFolder(heading) {
  return heading
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
}

function folders(dir) {
  try {
    return readdirSync(dir, { withFileTypes: true }).filter((entry) => entry.isDirectory());
  } catch {
    return [];
  }
}

/** Every frame, by area then section then name, with its HTML and picture paths. */
export function frameFiles(root = ROOT) {
  const frames = join(root, "docs/design/frames");
  const review = join(root, "docs/design/review");
  const out = [];
  for (const area of folders(frames).filter((entry) => entry.name !== "shared")) {
    for (const section of folders(join(frames, area.name))) {
      for (const file of readdirSync(join(frames, area.name, section.name))) {
        if (!file.endsWith(".html")) continue;
        const name = file.slice(0, -".html".length);
        out.push({
          area: area.name,
          section: section.name,
          name,
          html: join(frames, area.name, section.name, file),
          png: join(review, area.name, section.name, `${name}.png`),
        });
      }
    }
  }
  return out.sort((a, b) => a.html.localeCompare(b.html));
}

/** One frame by name, or null. */
export function findFrame(name, root = ROOT) {
  return frameFiles(root).find((frame) => frame.name === name) ?? null;
}
