// node shoot.mjs <out> <look|current> <dark|light> <frame.html>...
import { mkdirSync, writeFileSync, existsSync } from "node:fs";
import { basename, join, resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { WINDOW, withBrowser } from "../../../tools/design/browser.mjs";
const here = dirname(new URL(import.meta.url).pathname);
const [out, look, appearance, ...frames] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const css = join(here, `${look}.css`);
await withBrowser(async ({ browser, open }) => {
  for (const frame of frames) {
    await open(resolve(frame));
    const height = await browser.evaluate(`(async () => {
      const root = document.documentElement;
      if (${JSON.stringify(look)} !== "current") root.dataset.look = ${JSON.stringify(look)};
      root.dataset.appearance = ${JSON.stringify(appearance)};
      root.dataset.accent = root.dataset.accent || "blue";
      ${existsSync(css) ? `const l = document.createElement("link"); l.rel = "stylesheet"; l.href = ${JSON.stringify(pathToFileURL(css).href + "?" + Date.now())};
      document.head.append(l); await new Promise(r => { l.onload = r; l.onerror = r; });` : ""}
      document.querySelectorAll('[style*="animation"], *').forEach(e => e.getAnimations?.().forEach(a => a.finish()));
      await document.fonts.ready;
      await new Promise(r => setTimeout(r, 400));
      return Math.max(root.scrollHeight, ${WINDOW[1]});
    })()`);
    const { data } = await browser.command("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: WINDOW[0], height, scale: 1 } });
    const name = `${look}-${appearance}-${basename(frame, ".html")}.png`;
    writeFileSync(join(out, name), Buffer.from(data, "base64"));
    console.log(name);
  }
});
