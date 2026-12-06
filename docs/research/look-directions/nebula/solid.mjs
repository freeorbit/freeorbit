// node solid.mjs <out> <dark|light> <variant|current> <frame.html>...  Nebula as built, with a Solid panels draft
// (solid-<variant>.css beside this file) on top; prints each frame's element count and how many moved against today.
import { mkdirSync, writeFileSync } from "node:fs";
import { basename, join, resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { WINDOW, withBrowser } from "../../../../tools/design/browser.mjs";
const here = dirname(new URL(import.meta.url).pathname);
const [out, appearance, variant, ...frames] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const css = pathToFileURL(join(here, `solid-${variant}.css`)).href;
const setUp = (withCss) => `(async () => {
  const root = document.documentElement;
  root.dataset.appearance = ${JSON.stringify(appearance)}; root.dataset.accent = "amber";
  if (${withCss}) { root.dataset.panels = "solid"; const l = document.createElement("link"); l.rel = "stylesheet"; l.href = ${JSON.stringify(css + "?" + Date.now())};
    document.head.append(l); await new Promise(r => { l.onload = r; l.onerror = r; }); }
  document.getAnimations().forEach(a => { try { a.finish(); } catch { a.cancel(); } });
  await document.fonts.ready; await new Promise(r => setTimeout(r, 400));
  return JSON.stringify({ height: Math.max(root.scrollHeight, ${WINDOW[1]}),
    rects: [...document.querySelectorAll("body *")].map(e => { const b = e.getBoundingClientRect(); return [b.x, b.y, b.width, b.height].map(Math.round).join(); }) });
})()`;
await withBrowser(async ({ browser, open }) => {
  for (const frame of frames) {
    await open(resolve(frame));
    const before = JSON.parse(await browser.evaluate(setUp(false)));
    let shot = before;
    if (variant !== "current") { await open(resolve(frame)); shot = JSON.parse(await browser.evaluate(setUp(true))); }
    const { data } = await browser.command("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: WINDOW[0], height: shot.height, scale: 1 } });
    const name = `${appearance}-${variant}-${basename(frame, ".html")}.png`;
    writeFileSync(join(out, name), Buffer.from(data, "base64"));
    const moved = before.rects.filter((r, i) => r !== shot.rects[i]).length + Math.abs(before.rects.length - shot.rects.length);
    console.log(name, before.rects.length, "elements,", moved, "moved");
  }
});
