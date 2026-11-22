// Draws the gallery (apps/desktop/src/gallery) as plain HTML: builds it with
// the app's own Vite, mounts the real components in headless Chromium, lets
// each sample open what it asks, and reads back what they drew. So a piece
// that starts closed, such as a Select's list, is the piece's own HTML too
// (D-DS-065, D-DS-119).

import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { withBrowser } from "./browser.mjs";
import { scopedName } from "./kit-css.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const APP = join(ROOT, "apps/desktop");
const SHARED = join(ROOT, "docs/design/frames/shared");
const WORK = join(ROOT, ".cache/gallery");

/** The stylesheets a frame links, in a frame's order. */
export const SHEETS_LINKED = ["kit.css", "pages.css", "frame.css"];

/** One script that mounts every sheet, built with the frames' class names. */
async function bundle() {
  const app = createRequire(join(APP, "package.json"));
  rmSync(WORK, { recursive: true, force: true });
  mkdirSync(WORK, { recursive: true });
  const entry = join(WORK, "entry.ts");
  const from = (path) => JSON.stringify(join(APP, "src/gallery", path));
  writeFileSync(
    entry,
    `import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { Gallery } from ${from("Gallery.tsx")};
import { SHEETS } from ${from("sheets.ts")};
createRoot(document.getElementById("root")!).render(createElement(Gallery, { sheets: SHEETS }));
`,
  );
  await app("vite").build({
    configFile: false,
    root: APP,
    publicDir: false,
    logLevel: "error",
    define: { "process.env.NODE_ENV": '"production"', __DEV_CATALOG__: "false" },
    resolve: {
      dedupe: ["react", "react-dom"],
      alias: [
        { find: /^react-dom\/client$/, replacement: app.resolve("react-dom/client") },
        { find: /^react$/, replacement: app.resolve("react") },
      ],
    },
    css: { modules: { generateScopedName: scopedName } },
    build: {
      outDir: join(WORK, "out"),
      emptyOutDir: true,
      minify: false,
      cssMinify: false,
      lib: { entry, formats: ["iife"], name: "FreeorbitGallery", fileName: () => "gallery.js" },
    },
  });
  const script = readdirSync(join(WORK, "out")).find((file) => file.endsWith(".js"));
  if (!script) throw new Error("The gallery build wrote no script.");
  return join(WORK, "out", script);
}

/** The page the components mount on, with the frames' own stylesheets. */
function mountPage(script) {
  const links = SHEETS_LINKED.map((name) => `<link rel="stylesheet" href="${pathToFileURL(join(SHARED, name)).href}">`).join("\n");
  const code = readFileSync(script, "utf8").replaceAll("</script", "<\\/script");
  return `<!doctype html>
<html lang="en"><head><meta charset="utf-8">
${links}
</head>
<body data-shell="none"><div id="root" style="flex: 1; min-width: 0"></div>
<script>window.galleryFaults = []; addEventListener("error", (event) => galleryFaults.push(String(event.error?.stack ?? event.message)));</script>
<script>${code}</script>
</body></html>
`;
}

// Run in the page, once every sample says it is ready. What only the DOM
// holds is written as the attribute a frame uses, and what differs each run
// is made the same.
const READ = `(async () => {
  const waiting = () => [...document.querySelectorAll("[data-sample]")].filter((each) => !each.hasAttribute("data-ready"));
  for (let i = 0; i < 500 && (waiting().length || !document.querySelector("[data-sample]")); i++) await new Promise((done) => setTimeout(done, 10));
  const all = [...document.querySelectorAll("[data-sample]")];
  if (!all.length) return { faults: ["The gallery drew nothing.", ...window.galleryFaults] };
  const faults = all.filter((each) => each.getAttribute("data-ready") !== "yes").map((each) => each.dataset.sample + ": " + (each.getAttribute("data-ready") ?? "never became ready"));
  if (faults.length) return { faults };
  document.activeElement?.blur?.();
  for (const box of document.querySelectorAll('input[type="checkbox"]')) if (box.indeterminate) box.setAttribute("data-mixed", "");
  for (const each of all) each.removeAttribute("data-ready");
  for (const drawn of document.querySelectorAll("[data-drawn]")) {
    // React numbers ids across the page; numbered within a sample, a new sample renames no other's.
    const ids = new Map();
    let html = drawn.innerHTML.replace(/_[rR]_[0-9a-z]+_/g, (id) => { if (!ids.has(id)) ids.set(id, "id" + ids.size); return ids.get(id); });
    drawn.innerHTML = html;
  }
  const main = document.querySelector("main");
  return {
    faults: [],
    mainClass: main.className,
    sheets: [...main.querySelectorAll("[data-sheet]")].map((sheet) => ({
      id: sheet.dataset.sheet,
      html: sheet.outerHTML,
      samples: [...sheet.querySelectorAll("[data-sample]")].map((each) => ({ piece: each.closest("[data-piece]").dataset.piece, title: each.dataset.sample, html: each.querySelector("[data-drawn]").innerHTML })),
    })),
  };
})()`;

/** Each sheet as the components drew it: its HTML, and each sample's. */
export async function drawGallery() {
  const script = await bundle();
  const file = join(WORK, "mount.html");
  writeFileSync(file, mountPage(script));
  const drawn = await withBrowser(async ({ browser, open }) => {
    await open(file);
    return browser.evaluate(READ);
  });
  if (drawn.faults.length) throw new Error(`The gallery could not draw:\n${drawn.faults.join("\n")}`);
  const keys = new Set();
  for (const sheet of drawn.sheets) {
    for (const { piece, title, html } of sheet.samples) {
      const key = `${piece}: ${title}`;
      if (keys.has(key)) throw new Error(`Two gallery samples are named "${key}". Rename one: a snapshot is kept by that name.`);
      keys.add(key);
      if (/class="[^"]*\bundefined\b/.test(html)) throw new Error(`"${key}" draws a class no style defines.`);
    }
  }
  return drawn;
}
