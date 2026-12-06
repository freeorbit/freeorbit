// node light.mjs <out> <variant|current> <frame.html>...  Nebula as built, in light, with a light draft on top.
// The draft is light-<variant>.css beside this file; "current" shoots today's light (Deep orbit's values).
import { mkdirSync, writeFileSync, existsSync } from "node:fs";
import { basename, join, resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { WINDOW, withBrowser } from "../../../../tools/design/browser.mjs";
const here = dirname(new URL(import.meta.url).pathname);
const [out, variant, ...frames] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const css = join(here, `light-${variant}.css`);
await withBrowser(async ({ browser, open }) => {
  for (const frame of frames) {
    await open(resolve(frame));
    const height = await browser.evaluate(`(async () => {
      const root = document.documentElement;
      root.dataset.appearance = "light"; root.dataset.accent = "amber"; root.dataset.variant = ${JSON.stringify(variant)};
      ${existsSync(css) ? `const l = document.createElement("link"); l.rel = "stylesheet"; l.href = ${JSON.stringify(pathToFileURL(css).href + "?" + Date.now())};
      document.head.append(l); await new Promise(r => { l.onload = r; l.onerror = r; });` : ""}
      document.getAnimations().forEach(a => { try { a.finish(); } catch { a.cancel(); } });
      await document.fonts.ready; await new Promise(r => setTimeout(r, 400));
      return Math.max(root.scrollHeight, ${WINDOW[1]});
    })()`);
    const { data } = await browser.command("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: WINDOW[0], height, scale: 1 } });
    const name = `light-${variant}-${basename(frame, ".html")}.png`;
    writeFileSync(join(out, name), Buffer.from(data, "base64"));
    console.log(name);
  }
});
