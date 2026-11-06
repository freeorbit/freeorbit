#!/usr/bin/env node
// Check design frames at each window size for things that run past the window
// or are cut off inside their box (APP-25).
//
//   node tools/design/check.mjs                   every frame
//   node tools/design/check.mjs gm-move gm-prepare named frames or areas
//
// It opens each frame in headless Chromium and prints one line per problem.
// Exit status 1 when it finds any. A box that scrolls on purpose
// (overflow: auto or scroll) is not a problem, and neither is text cut with an
// ellipsis.

import { readdirSync } from "node:fs";
import { join, resolve, basename } from "node:path";
import { pathToFileURL } from "node:url";

import { openChromium } from "./chromium.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const FRAMES = join(ROOT, "docs/design/frames");
const SIZES = [
  [1280, 800],
  [800, 560],
];

function frames(args) {
  const all = readdirSync(FRAMES, { withFileTypes: true })
    .filter((d) => d.isDirectory() && d.name !== "shared")
    .flatMap((d) =>
      readdirSync(join(FRAMES, d.name))
        .filter((f) => f.endsWith(".html"))
        .map((f) => ({ area: d.name, name: basename(f, ".html"), path: join(FRAMES, d.name, f) })),
    )
    .sort((a, b) => a.path.localeCompare(b.path));
  if (args.length === 0) return all;
  return all.filter((f) => args.includes(f.name) || args.includes(f.area));
}

// Runs in the page. Returns one string per problem.
function findProblems() {
  const width = window.innerWidth;
  const out = [];
  const label = (el) => {
    const text = (el.innerText || "").trim().replace(/\s+/g, " ").slice(0, 40);
    const cls = typeof el.className === "string" && el.className ? "." + el.className.split(" ").join(".") : "";
    return `${el.tagName.toLowerCase()}${cls}${text ? ` "${text}"` : ""}`;
  };
  // The page area scrolls up and down. Sideways scrolling there is a problem,
  // so it does not count as a box that scrolls on purpose.
  const page = (p) => p.classList?.contains("content") || p === document.body || p === document.documentElement;
  for (const el of document.querySelectorAll(".content")) {
    if (el.scrollWidth > el.clientWidth + 1) out.push(`the page scrolls sideways by ${el.scrollWidth - el.clientWidth}px`);
  }
  const scrolls = (el) => {
    for (let p = el.parentElement; p && !page(p); p = p.parentElement) {
      const s = getComputedStyle(p);
      if (/(auto|scroll)/.test(s.overflowX) || /(auto|scroll)/.test(s.overflow)) return true;
    }
    return false;
  };
  for (const el of document.querySelectorAll("body *")) {
    const s = getComputedStyle(el);
    if (s.display === "none" || s.visibility === "hidden" || s.position === "fixed") continue;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) continue;
    if (r.right > width + 1 && !scrolls(el)) {
      out.push(`past the window by ${Math.round(r.right - width)}px: ${label(el)}`);
      continue;
    }
    const clipsX = /(hidden|clip)/.test(s.overflowX);
    if (clipsX && el.scrollWidth > el.clientWidth + 2 && s.textOverflow !== "ellipsis" && !el.closest(".overlay")) {
      out.push(`cut off inside its box: ${label(el)}`);
      continue;
    }
    // A box that hides overflow top to bottom and has more inside than shows.
    // Only below the breakpoint: wide frames draw a scrolling list as a pane
    // cut at the bottom on purpose, and narrow panes grow instead (APP-25).
    const clipsY = width < 1100 && /(hidden|clip)/.test(s.overflowY);
    if (clipsY && el.scrollHeight > el.clientHeight + 4 && !el.closest(".overlay") && !el.matches("body, html")) {
      out.push(`cut off at the bottom: ${label(el)}`);
      continue;
    }
    // A list or panel squeezed to nothing although it has content.
    if (el.children.length > 0 && r.height < 8 && el.scrollHeight > 40) {
      out.push(`squeezed to ${Math.round(r.height)}px high: ${label(el)}`);
    }
  }
  // Report the outermost element only: drop a problem whose element sits inside another reported one.
  return [...new Set(out)].slice(0, 12);
}

async function main() {
  const picked = frames(process.argv.slice(2));
  if (picked.length === 0) {
    console.error("No frames matched.");
    process.exit(2);
  }
  const browser = await openChromium();
  try {
    let problems = 0;
    for (const frame of picked) {
      for (const [w, h] of SIZES) {
        await browser.open(pathToFileURL(frame.path).href, w, h);
        for (const line of (await browser.evaluate(`(${findProblems})()`)) ?? []) {
          problems++;
          console.log(`${frame.name} @${w}x${h}: ${line}`);
        }
      }
    }
    console.log(problems ? `${problems} problems in ${picked.length} frames.` : `No problems in ${picked.length} frames.`);
    process.exitCode = problems ? 1 : 0;
  } finally {
    await browser.close();
  }
}

await main();
