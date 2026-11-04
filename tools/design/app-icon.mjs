#!/usr/bin/env node
// Make every app icon file from the two drawn sources.
//
//   pnpm design:app-icon
//
// icon.svg is the full icon (concept N). icon-small.svg is its helmet close up,
// which stays clear at 16 to 24 px, where the full icon turns to mush. Both are
// in apps/desktop/src-tauri/icons.
//
// 1. `tauri icon` makes the sizes from icon.svg. The mobile and Windows Store
//    files it also makes are deleted.
// 2. `tauri icon --png` renders icon-small.svg at 16, 20, and 24 px.
// 3. Those replace the same sizes inside icon.ico, and 16x16.png and 24x24.png
//    are written for the Linux icon theme.

import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const APP = join(ROOT, "apps/desktop");
const ICONS = join(APP, "src-tauri/icons");
const SMALL = [16, 20, 24];
const SMALL_PNGS = [16, 24];
const EXTRA = [/^android$/, /^ios$/, /^Square\d+x\d+Logo\.png$/, /^StoreLogo\.png$/];

// An .ico is a 6-byte header, one 16-byte entry per image, then the images.
// Each image here is a PNG. Returns the images by pixel size.
export function readIco(buffer) {
  if (buffer.readUInt16LE(0) !== 0 || buffer.readUInt16LE(2) !== 1) throw new Error("not an .ico file");
  const images = new Map();
  for (let i = 0; i < buffer.readUInt16LE(4); i++) {
    const at = 6 + i * 16;
    const size = buffer[at] || 256;
    const length = buffer.readUInt32LE(at + 8);
    const offset = buffer.readUInt32LE(at + 12);
    images.set(size, buffer.subarray(offset, offset + length));
  }
  return images;
}

// Writes PNG images, keyed by pixel size, as an .ico, smallest first.
export function writeIco(images) {
  const sizes = [...images.keys()].sort((a, b) => a - b);
  const header = Buffer.alloc(6 + sizes.length * 16);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(sizes.length, 4);
  let offset = header.length;
  sizes.forEach((size, i) => {
    const at = 6 + i * 16;
    const png = images.get(size);
    header[at] = size >= 256 ? 0 : size;
    header[at + 1] = size >= 256 ? 0 : size;
    header.writeUInt16LE(1, at + 4);
    header.writeUInt16LE(32, at + 6);
    header.writeUInt32LE(png.length, at + 8);
    header.writeUInt32LE(offset, at + 12);
    offset += png.length;
  });
  return Buffer.concat([header, ...sizes.map((size) => images.get(size))]);
}

function tauri(...args) {
  execFileSync("pnpm", ["-s", "tauri", "icon", ...args], { cwd: APP, stdio: "inherit" });
}

function main() {
  tauri("src-tauri/icons/icon.svg");
  for (const name of readdirSync(ICONS)) {
    if (EXTRA.some((pattern) => pattern.test(name))) rmSync(join(ICONS, name), { recursive: true });
  }

  const out = join(ROOT, ".cache/app-icon");
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  tauri("src-tauri/icons/icon-small.svg", "-o", out, "-p", SMALL.join(","));

  const ico = join(ICONS, "icon.ico");
  const images = readIco(readFileSync(ico));
  for (const size of SMALL) images.set(size, readFileSync(join(out, `${size}x${size}.png`)));
  writeFileSync(ico, writeIco(images));
  for (const size of SMALL_PNGS) copyFileSync(join(out, `${size}x${size}.png`), join(ICONS, `${size}x${size}.png`));

  console.log(`icon.ico holds ${[...images.keys()].sort((a, b) => a - b).join(", ")} px; ${SMALL.join(", ")} px are the helmet.`);
}

if (import.meta.url === `file://${process.argv[1]}`) main();
