#!/usr/bin/env node
// Shoots frames in a built-in look, to compare looks side by side (CH-57).
// Each frame opens at the drawing size with the look, appearance, and accent
// set on its root, as the app sets them, and is written as a PNG under out/.
//
//   node tools/design/look-shots.mjs <out> <look> <appearance> <frame.html> ...

import { mkdirSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

import { WINDOW, withBrowser } from "./browser.mjs";

const [out, look, appearance, ...frames] = process.argv.slice(2);
if (!out || !look || !appearance || !frames.length) {
  console.error("usage: node tools/design/look-shots.mjs <out> <look> <dark|light> <frame.html> ...");
  process.exit(2);
}
mkdirSync(out, { recursive: true });

await withBrowser(async ({ browser, open }) => {
  for (const frame of frames) {
    await open(resolve(frame));
    const height = await browser.evaluate(`(() => {
      const root = document.documentElement.dataset;
      root.look = ${JSON.stringify(look)};
      root.appearance = ${JSON.stringify(appearance)};
      root.accent = root.accent || "blue";
      return Math.max(document.documentElement.scrollHeight, ${WINDOW[1]});
    })()`);
    const { data } = await browser.command("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: true,
      clip: { x: 0, y: 0, width: WINDOW[0], height, scale: 1 },
    });
    const name = `${basename(frame, ".html")}-${look}-${appearance}.png`;
    writeFileSync(join(out, name), Buffer.from(data, "base64"));
    console.log(name);
  }
});
