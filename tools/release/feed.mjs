#!/usr/bin/env node
// Stages a signed release for the draft (APP-35, APP-36). It finds the AppImage,
// the Windows setup, and the Mac's packed app and disk image in a folder, checks each signature against the public
// key, and writes the notes with their footer, after a banner for a
// pre-release. A final version also gets the
// updater's latest.json, whose notes are the changelog text only. A
// pre-release never does, so it can never reach the feed. The feed gives
// each file's full address on the release's GitHub page, wherever the feed
// itself is served from (19j).

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { notesFooter, preReleaseBanner, releaseNotes } from "./notes.mjs";
import { verifyFile } from "./signature.mjs";
import { tagVersion } from "./version.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
export const UPDATE_RS = "apps/desktop/src-tauri/src/commands/update.rs";
/** Where a release's files are downloaded from. */
export const RELEASES = "https://github.com/freeorbit/freeorbit/releases/download";

/** update.rs's string constant `name`, or null when it is missing or None. */
export function updateConstant(source, name) {
  const match = source.match(new RegExp(`^const ${name}: [^=]+=\\s*(?:Some\\()?"([^"]+)"`, "m"));
  return match ? match[1] : null;
}

/** Why update.rs's compiled key differs from the key the release is checked with (MOD-347), or null when they agree. */
export function keyProblem(updateSource, publicKey) {
  const compiled = updateConstant(updateSource, "UPDATE_PUBLIC_KEY");
  if (compiled === null) return "update.rs has no UPDATE_PUBLIC_KEY, so no installed copy could check this release.";
  if (compiled !== publicKey.trim()) return "update.rs's UPDATE_PUBLIC_KEY differs from the UPDATE_PUBLIC_KEY variable, so installed copies would refuse this release.";
  return null;
}

/** A release file's full address, by its tag and its file name. */
export function releaseUrl(tag, name) {
  return `${RELEASES}/${tag}/${encodeURIComponent(name)}`;
}

/**
 * Whether a release takes the macOS app: on from 0.3.1, before a real Mac has
 * checked it (CH-95, D-APP-181). Sign and stage gathers only the endings
 * `INSTALLERS` and `DOWNLOADS` name, so turning it off keeps the Mac files out.
 */
export const MACOS_RELEASED = true;

// The updater platform each installer serves, by how its file name ends. The
// site's download button reads the same platform names (site/src/scripts/feed.ts).
// The macOS entry is the updater's packed app, which Build makes beside the dmg.
export const PLATFORMS = [
  { platform: "linux-x86_64", ending: ".AppImage" },
  { platform: "windows-x86_64", ending: "-setup.exe" },
  { platform: "darwin-aarch64", ending: ".app.tar.gz", macos: true },
];

/** The platforms a release takes, as `MACOS_RELEASED` says. */
export function released(macos = MACOS_RELEASED) {
  return PLATFORMS.filter((entry) => macos || !entry.macos).map(({ platform, ending }) => ({ platform, ending }));
}

export const INSTALLERS = released();

// Files a release offers beside its installers that the feed never names: the
// Mac disk image people download, while the updater takes the packed app.
const EXTRAS = [{ ending: ".dmg", macos: true }];

/** The endings of the extra downloads a release takes, as `MACOS_RELEASED` says. */
export function downloads(macos = MACOS_RELEASED) {
  return EXTRAS.filter((entry) => macos || !entry.macos).map(({ ending }) => ending);
}

export const DOWNLOADS = downloads();

/** The one file for each extra download in a list of file names. Throws when one is missing or doubled. */
export function extras(names, list = DOWNLOADS) {
  return list.map((ending) => {
    const found = names.filter((name) => name.endsWith(ending));
    if (found.length !== 1) throw new Error(`expected one *${ending}, found ${found.length}`);
    return found[0];
  });
}

/** The one installer for each platform in a list of file names. Throws when one is missing or doubled. */
export function installers(names, list = INSTALLERS) {
  return list.map(({ platform, ending }) => {
    const found = names.filter((name) => name.endsWith(ending));
    if (found.length !== 1) throw new Error(`expected one *${ending}, found ${found.length}`);
    return { platform, name: found[0] };
  });
}

/** The updater's static feed, with each file's full address on its release. */
export function feed(version, notes, pubDate, signed) {
  return {
    version,
    notes,
    pub_date: pubDate,
    platforms: Object.fromEntries(signed.map(({ platform, name, signature }) => [platform, { signature, url: releaseUrl(`v${version}`, name) }])),
  };
}

/** The repo texts the notes come from: CHANGELOG.md, README.md, and update.rs. */
export function readSources(root = ROOT) {
  const read = (path) => readFileSync(join(root, path), "utf8");
  return { changelog: read("CHANGELOG.md"), readme: read("README.md"), updateSource: read(UPDATE_RS) };
}

/** Checks, then writes notes.md and, for a final version, latest.json into the folder. */
export async function stage(dir, tag, publicKey, { changelog, readme, updateSource }, now = new Date()) {
  const version = tagVersion(tag);
  if (version === null) throw new Error(`tag ${tag} is not vX.Y.Z or vX.Y.Z-rc.N`);
  const notes = releaseNotes(changelog, version);
  const footer = notesFooter(readme, updateSource);
  const names = readdirSync(dir);
  const signed = [];
  // The extra downloads are signed and checked as the installers are, but the
  // feed names only the installers (SEC-132).
  for (const { platform, name } of [...installers(names), ...extras(names).map((name) => ({ platform: null, name }))]) {
    const signature = readFileSync(join(dir, `${name}.sig`), "utf8").trim();
    const problem = await verifyFile(join(dir, name), signature, publicKey);
    if (problem) throw new Error(`the signature of ${name} is bad: ${problem}`);
    if (platform) signed.push({ platform, name, signature });
  }
  const keyMismatch = keyProblem(updateSource, publicKey);
  if (keyMismatch) throw new Error(keyMismatch);
  const preRelease = version.includes("-");
  const banner = preRelease ? `${preReleaseBanner(version)}\n\n` : "";
  writeFileSync(join(dir, "notes.md"), `${banner}${notes}\n\n${footer}\n`);
  if (!preRelease) {
    const pubDate = now.toISOString().replace(/\.\d{3}Z$/, "Z");
    writeFileSync(join(dir, "latest.json"), `${JSON.stringify(feed(version, notes, pubDate, signed), null, 2)}\n`);
  }
  return { version, preRelease, files: [...signed.map(({ name }) => name), ...extras(names)] };
}

async function main() {
  const { values } = parseArgs({ options: { dir: { type: "string" }, tag: { type: "string" }, endings: { type: "boolean" } } });
  // Sign and stage gathers only these, one ending a line.
  if (values.endings) {
    for (const { ending } of INSTALLERS) console.log(ending);
    for (const ending of DOWNLOADS) console.log(ending);
    return;
  }
  const publicKey = process.env.UPDATE_PUBLIC_KEY ?? "";
  if (!values.dir || !values.tag || !publicKey) {
    console.log("Use: UPDATE_PUBLIC_KEY=<key> feed.mjs --dir <folder> --tag <vX.Y.Z>, or feed.mjs --endings");
    process.exit(1);
  }
  try {
    const { version, preRelease, files } = await stage(values.dir, values.tag, publicKey, readSources());
    console.log(`Staged ${version}: ${files.join(", ")}, signatures good, ${preRelease ? "a pre-release with no feed" : "with latest.json"}.`);
  } catch (error) {
    console.log(error.message);
    process.exit(1);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
