// node shoot.mjs <out> <variant> <frame.html>...  (Deep orbit + base.css + <variant>.css)
import { mkdirSync, writeFileSync, existsSync, readFileSync } from "node:fs";
import { basename, join, resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { WINDOW, withBrowser } from "../../../../tools/design/browser.mjs";
const here = dirname(new URL(import.meta.url).pathname);
const [out, variant, ...frames] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const [vname, ...extra] = variant.split("+");
const scripts = extra.map((e) => join(here, `${e}.js`)).filter(existsSync).map((f) => readFileSync(f, "utf8"));
const sheets = variant === "current" ? [] : [...(vname === "none" ? [] : ["base.css", `${vname}.css`]), ...extra.map((e) => `${e}.css`)].map((f) => pathToFileURL(join(here, f)).href + "?" + Date.now());
await withBrowser(async ({ browser, open }) => {
  for (const frame of frames) {
    await open(resolve(frame));
    const height = await browser.evaluate(`(async () => {
      const root = document.documentElement;
      root.dataset.look = "freeorbit"; root.dataset.accent = "blue";
      if (${JSON.stringify(variant)} !== "current") root.dataset.variant = ${JSON.stringify(vname)};
      for (const href of ${JSON.stringify(sheets)}) { const l = document.createElement("link"); l.rel = "stylesheet"; l.href = href; document.head.append(l); await new Promise(r => { l.onload = r; l.onerror = r; }); }
      ${scripts.join("\n")}
      document.getAnimations().forEach(a => { try { a.finish(); } catch { a.cancel(); } });
      await document.fonts.ready; await new Promise(r => setTimeout(r, 400));
      return Math.max(root.scrollHeight, ${WINDOW[1]});
    })()`);
    const { data } = await browser.command("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: WINDOW[0], height, scale: 1 } });
    const name = `${variant}-${basename(frame, ".html")}.png`;
    writeFileSync(join(out, name), Buffer.from(data, "base64"));
    console.log(name);
  }
});
