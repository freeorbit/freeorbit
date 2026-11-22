#!/usr/bin/env node
// The gallery's picture check (D-DS-110, D-DS-122): one committed hash for
// each piece and state, with a fresh install's settings. A picture that
// changed fails until it is accepted with the decision that allows it.
//
//     pnpm design:snapshots                              compare
//     pnpm design:snapshots --show                       each change, before (main) against after
//     pnpm design:snapshots --accept D-DS-NNN [piece]    keep the new pictures
//
// It shoots the gallery's generated screens, so run pnpm design:pieces first.
// Each screen is one picture, cut by sample. Fonts differ between computers:
// where a fixed test picture differs, the step says so and compares nothing.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { WINDOW, withBrowser } from "./browser.mjs";
import { cut, pixels } from "./png.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const KEPT = join(import.meta.dirname, "snapshots.json");
const SCREENS = "docs/design/frames/app/gallery";
const DECISIONS = "docs/log/decisions/design.md";
const WORK = join(ROOT, ".cache/view/snapshots");

const hash = (bytes) => createHash("sha256").update(bytes).digest("hex").slice(0, 16);

// Text and edges with no token and no sheet, so only the computer can change its picture.
const CALIBRATION = `<!doctype html><meta charset="utf-8"><body style="margin:0;background:#202326;color:#fcfcfc">
<p style="font:14px system-ui,sans-serif">Handgloves 0123 äéø</p><p style="font:600 18px system-ui,sans-serif">Handgloves</p>
<p style="font:12px sans-serif">Handgloves</p><p style="font:13px monospace">Handgloves 0123</p>
<div style="width:101px;height:33px;border:1px solid #3daee9;border-radius:5px"></div>`;

// Run in a screen: lay each sample alone on whole pixels in a layer of its
// own, so where it sits cannot change its picture: a gradient's dither and a
// curve's edge follow the layer they are painted in. Say the box each one
// takes with whatever it draws outside itself, such as a ring or a menu.
const LAY_OUT = `(() => {
  const margin = 12;
  const all = [...document.querySelectorAll("[data-sample]")].map((sample) => {
    const drawn = sample.querySelector("[data-drawn]");
    const own = drawn.getBoundingClientRect();
    let left = own.left, top = own.top, right = own.right, bottom = own.bottom;
    for (const part of drawn.querySelectorAll("*")) {
      const box = part.getBoundingClientRect();
      if (!box.width && !box.height) continue;
      left = Math.min(left, box.left); top = Math.min(top, box.top);
      right = Math.max(right, box.right); bottom = Math.max(bottom, box.bottom);
    }
    return {
      drawn,
      key: sample.closest("[data-piece]").dataset.piece + ": " + sample.dataset.sample,
      before: [Math.ceil(own.left - left), Math.ceil(own.top - top)],
      after: [Math.ceil(right - own.left), Math.ceil(bottom - own.top)],
      size: [Math.ceil(own.width), Math.ceil(own.height)],
    };
  });
  const ground = getComputedStyle(document.body).backgroundColor;
  const host = document.createElement("div");
  for (const each of all) {
    each.layer = document.createElement("div");
    each.layer.append(each.drawn);
    host.append(each.layer);
  }
  document.body.replaceChildren(host);
  for (const root of [document.documentElement, document.body]) Object.assign(root.style, { display: "block", height: "auto", overflow: "visible" });
  let y = 0;
  const boxes = all.map(({ layer, drawn, key, before, after, size }) => {
    const wide = before[0] + after[0] + margin * 2;
    const high = before[1] + after[1] + margin * 2;
    Object.assign(layer.style, { position: "absolute", left: "0", top: y + "px", width: wide + "px", height: high + "px", overflow: "hidden", background: ground, willChange: "transform" });
    Object.assign(drawn.style, { position: "absolute", margin: "0", left: margin + before[0] + "px", top: margin + before[1] + "px", width: size[0] + "px", height: size[1] + "px" });
    const box = [0, y, wide, high];
    y += box[3];
    return { key, box };
  });
  document.body.style.minHeight = y + "px";
  return { boxes, height: Math.max(y, innerHeight) };
})()`;

/** One page as a picture, `height` tall. */
async function shoot(browser, height, box = [0, 0, WINDOW[0], height]) {
  const [x, y, width, high] = box;
  const { data } = await browser.command("Page.captureScreenshot", {
    format: "png",
    optimizeForSpeed: true,
    captureBeyondViewport: true,
    clip: { x, y, width, height: high, scale: 1 },
  });
  return Buffer.from(data, "base64");
}

/**
 * Each sample's hash on the screens under `root`, and this computer's test
 * picture. `keep` names the samples to also write as pictures under `into`.
 */
export async function takePictures({ root = ROOT, keep = new Map(), into = "" } = {}) {
  const samples = new Map();
  mkdirSync(WORK, { recursive: true });
  const calibration = join(WORK, "calibration.html");
  writeFileSync(calibration, CALIBRATION);
  const computer = await withBrowser(async ({ browser, open }) => {
    await open(calibration);
    const own = hash(pixels(await shoot(browser, 300)).bytes);
    const dir = join(root, SCREENS);
    for (const name of existsSync(dir) ? readdirSync(dir).filter((file) => file.endsWith(".html")).sort() : []) {
      await open(join(dir, name));
      const { boxes, height } = await browser.evaluate(LAY_OUT);
      const picture = pixels(await shoot(browser, height));
      for (const { key, box } of boxes) {
        samples.set(key, hash(Buffer.concat([Buffer.from(box.slice(2).join("x")), cut(picture, box)])));
        if (keep.has(key)) writeFileSync(join(into, `${keep.get(key)}.png`), await shoot(browser, height, box));
      }
    }
    return own;
  });
  return { computer, samples };
}

/** What differs from the committed pictures: changed, new, and gone, each by name. */
export function differences(kept, samples) {
  const names = [...samples.keys()];
  return {
    changed: names.filter((key) => kept[key] && kept[key].picture !== samples.get(key)).sort(),
    added: names.filter((key) => !kept[key]).sort(),
    gone: Object.keys(kept).filter((key) => !samples.has(key)).sort(),
  };
}

/**
 * The pictures to keep after an accept. A picture that did not change keeps
 * the decision it had. With `piece`, only that piece's samples move.
 */
export function accepted(kept, samples, decision, piece) {
  const mine = (key) => !piece || key.startsWith(`${piece}: `);
  const out = {};
  for (const key of [...new Set([...Object.keys(kept), ...samples.keys()])].sort()) {
    if (!mine(key)) {
      if (kept[key]) out[key] = kept[key];
    } else if (samples.has(key)) {
      out[key] = kept[key]?.picture === samples.get(key) ? kept[key] : { picture: samples.get(key), decision };
    }
  }
  return out;
}

/** Whether `id` is a decision in force in the design decisions. */
export function inForce(decisions, id) {
  return /^D-[A-Z]+-\d+$/.test(id ?? "") && decisions.split("\n").some((line) => line.startsWith(`| ${id} |`) && line.trimEnd().endsWith("| active |"));
}

/**
 * Which changes `--show` pairs: each with the labels of its two pictures, and
 * only where main drew that sample, so a picture an older run left is never
 * shown as a before (ERR-087).
 */
export function pairsToShow(changed, onMain) {
  // A picture's label is up to three letters or digits.
  return changed
    .slice(0, 99)
    .map((key, n) => ({ key, before: `${n + 1}B`, after: `${n + 1}A` }))
    .filter(({ key }) => onMain.has(key));
}

/** Main's screens and their styles, written under the cache so the same code can shoot them. */
function screensOnMain() {
  const root = join(WORK, "main");
  rmSync(root, { recursive: true, force: true });
  const git = (...args) => execFileSync("git", ["-C", ROOT, ...args], { maxBuffer: 64 * 1024 * 1024 });
  const paths = [SCREENS, "docs/design/frames/shared", "packages/ui-kit/src/tokens.css", "packages/ui-kit/src/looks"];
  for (const path of git("ls-tree", "-r", "--name-only", "main", "--", ...paths).toString().split("\n").filter(Boolean)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), git("show", `main:${path}`));
  }
  return root;
}

/** Writes each changed sample before and after, and the spec that shows them as pairs. */
async function show(changed) {
  if (changed.length === 0) return console.log("No picture changed. A new sample has no before: see it on pnpm design:pieces' page.");
  const shown = changed.slice(0, 99);
  const main = await takePictures({ root: screensOnMain(), keep: new Map(shown.map((key, n) => [key, `${n + 1}B`])), into: WORK });
  await takePictures({ keep: new Map(shown.map((key, n) => [key, `${n + 1}A`])), into: WORK });
  const pictures = [];
  const pairs = [];
  const image = (label) => `.cache/view/snapshots/${label}.png`;
  for (const { key, before, after } of pairsToShow(changed, main.samples)) {
    pictures.push({ label: before, name: `${key}, on main`, image: image(before) }, { label: after, name: `${key}, now`, image: image(after) });
    pairs.push([before, after]);
  }
  writeFileSync(join(WORK, "spec.json"), `${JSON.stringify({ out: ".cache/view/snapshots/changes.png", pictures, pairs }, null, 2)}\n`);
  console.log(`${pairs.length} of ${changed.length} changes, before and after: npx wf design annotate .cache/view/snapshots/spec.json --ask`);
}

async function main() {
  const [flag, id, piece] = process.argv.slice(2);
  if (flag && flag !== "--show" && flag !== "--accept") throw new Error("pnpm design:snapshots [--show | --accept <decision ID> [piece]]");
  const { computer, samples } = await takePictures();
  if (samples.size === 0) throw new Error("No gallery screens. Run pnpm design:pieces.");
  const kept = existsSync(KEPT) ? JSON.parse(readFileSync(KEPT, "utf8")) : { computer, samples: {} };
  const sameComputer = kept.computer === computer;

  if (flag === "--accept") {
    if (!inForce(readFileSync(join(ROOT, DECISIONS), "utf8"), id)) throw new Error(`Accepting needs a decision in force in ${DECISIONS}: --accept D-DS-NNN [piece].`);
    if (piece && !sameComputer) throw new Error("This computer draws text differently, so one piece cannot be accepted alone. Accept all.");
    const next = accepted(kept.samples, samples, id, piece);
    writeFileSync(KEPT, `${JSON.stringify({ computer, samples: next }, null, 1)}\n`);
    return console.log(`Kept ${Object.keys(next).length} pictures.`);
  }
  if (!sameComputer) {
    return console.log("Not compared: this computer draws text differently from the one the gallery's pictures were kept on (D-DS-110).");
  }
  const found = differences(kept.samples, samples);
  if (flag === "--show") return show(found.changed);

  const lines = [
    ...found.changed.map((key) => `changed  ${key}`),
    ...found.added.map((key) => `new      ${key}`),
    ...found.gone.map((key) => `gone     ${key}`),
  ];
  if (lines.length === 0) return console.log(`${samples.size} gallery pictures are as accepted.`);
  console.error(lines.join("\n"));
  console.error(`${lines.length} differ. See them with pnpm design:snapshots --show, then --accept <decision ID> once the designer agrees.`);
  process.exit(1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
