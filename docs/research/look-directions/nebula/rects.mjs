// Compare every element's box between Deep orbit and Deep orbit + nebula.css, per frame.
import { pathToFileURL } from "node:url";
import { resolve, join, dirname } from "node:path";
import { withBrowser } from "../../../../tools/design/browser.mjs";
const here = dirname(new URL(import.meta.url).pathname);
const css = pathToFileURL(join(here, "nebula.css")).href;
const grab = (withCss) => `(async () => {
  const r = document.documentElement; r.dataset.look = "freeorbit"; r.dataset.accent = "blue";
  if (${withCss}) { r.dataset.variant = "none"; const l = document.createElement("link"); l.rel = "stylesheet"; l.href = ${JSON.stringify(css)}; document.head.append(l); await new Promise(x => l.onload = x); }
  document.getAnimations().forEach(a => { try { a.finish(); } catch { a.cancel(); } }); await document.fonts.ready; await new Promise(x => setTimeout(x, 300));
  return JSON.stringify([...document.querySelectorAll("body *")].map((e, i) => { const b = e.getBoundingClientRect(); return [i, e.className && e.className.baseVal === undefined ? e.className : e.tagName, Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)]; }));
})()`;
await withBrowser(async ({ browser, open }) => {
  for (const f of process.argv.slice(2)) {
    await open(resolve(f)); const a = JSON.parse(await browser.evaluate(grab(false)));
    await open(resolve(f)); const b = JSON.parse(await browser.evaluate(grab(true)));
    const diff = a.filter((x, i) => !b[i] || x.slice(2).join() !== b[i].slice(2).join());
    console.log(f.split("/").pop(), a.length, "elements,", diff.length, "moved or resized");
    for (const d of diff.slice(0, 8)) { const o = b[d[0]]; console.log("   ", d[1], d.slice(2).join(","), "->", o && o.slice(2).join(",")); }
  }
});
