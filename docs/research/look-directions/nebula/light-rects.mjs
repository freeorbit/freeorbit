// node light-rects.mjs <variant> <frame.html>...  every element's box in light, today against the draft.
import { pathToFileURL } from "node:url";
import { resolve, join, dirname } from "node:path";
import { withBrowser } from "../../../../tools/design/browser.mjs";
const here = dirname(new URL(import.meta.url).pathname);
const [variant, ...frames] = process.argv.slice(2);
const css = pathToFileURL(join(here, `light-${variant}.css`)).href;
const grab = (withCss) => `(async () => {
  const r = document.documentElement; r.dataset.appearance = "light"; r.dataset.accent = "amber";
  if (${withCss}) { r.dataset.variant = ${JSON.stringify(variant)}; const l = document.createElement("link"); l.rel = "stylesheet"; l.href = ${JSON.stringify(css)}; document.head.append(l); await new Promise(x => l.onload = x); }
  document.getAnimations().forEach(a => { try { a.finish(); } catch { a.cancel(); } }); await document.fonts.ready; await new Promise(x => setTimeout(x, 300));
  return JSON.stringify([...document.querySelectorAll("body *")].map(e => { const b = e.getBoundingClientRect(); return [Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)].join(); }));
})()`;
await withBrowser(async ({ browser, open }) => {
  for (const f of frames) {
    await open(resolve(f)); const a = JSON.parse(await browser.evaluate(grab(false)));
    await open(resolve(f)); const b = JSON.parse(await browser.evaluate(grab(true)));
    console.log(variant, f.split("/").pop(), a.length, "elements,", a.filter((x, i) => x !== b[i]).length, "moved");
  }
});
