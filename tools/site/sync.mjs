#!/usr/bin/env node
// Puts the built site into a checkout of the site repo, freeorbit/freeorbit.github.io
// (D-APP-122). Everything there is replaced by the build, except what the site repo
// owns: CNAME (the custom domain), .nojekyll, README.md, and app/, which holds the
// app's update feed, app/latest.json, written by publish.yml.
//
//   node tools/site/sync.mjs <built site> <site repo checkout>

import { cpSync, existsSync, readdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** The site repo's own entries, which a build never replaces or removes. */
export const KEEP = [".git", "CNAME", ".nojekyll", "README.md", "app"];

/** Replaces `dest`'s contents with `built`'s, keeping KEEP. Throws, changing
 *  nothing, when `dest` is not a site checkout or the build would overwrite a
 *  kept entry. Returns the names it copied. */
export function sync(built, dest) {
  if (!existsSync(join(dest, "CNAME"))) {
    throw new Error(`${dest} has no CNAME: it is not a checkout of the site repo`);
  }
  if (!existsSync(join(built, "index.html"))) {
    throw new Error(`${built} has no index.html: build the site first`);
  }
  const names = readdirSync(built);
  const clash = names.filter((n) => KEEP.includes(n));
  if (clash.length) {
    throw new Error(`the build would replace ${clash.join(", ")}, which the site repo keeps`);
  }
  for (const name of readdirSync(dest)) {
    if (!KEEP.includes(name)) rmSync(join(dest, name), { recursive: true, force: true });
  }
  for (const name of names) cpSync(join(built, name), join(dest, name), { recursive: true });
  return names;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [built, dest] = process.argv.slice(2);
  if (!built || !dest) {
    console.error("usage: node tools/site/sync.mjs <built site> <site repo checkout>");
    process.exit(2);
  }
  try {
    const names = sync(resolve(built), resolve(dest));
    console.log(`Copied ${names.length} entries; kept ${KEEP.filter((k) => existsSync(join(dest, k))).join(", ")}.`);
  } catch (err) {
    console.error(`site sync: ${err.message}`);
    process.exit(1);
  }
}
