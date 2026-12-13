#!/usr/bin/env node
// Checks a draft release before it is published (APP-27). The publish workflow
// passes the draft as `gh release view --json` text, and a folder with the
// draft's installers, .sig files, and latest.json as downloaded. The draft
// must hold one AppImage, one Windows setup, one packed Mac app, and one Mac
// disk image, each with a .sig that verifies against the public key, latest.json
// for a final version, with those same signatures, and none for a
// pre-release, and notes that end with the footer the tag's own README and
// update.rs give. Nothing here calls GitHub.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { extras, installers, keyProblem, readSources, releaseUrl } from "./feed.mjs";
import { notesFooter } from "./notes.mjs";
import { verifyFile } from "./signature.mjs";
import { tagVersion } from "./version.mjs";

/** Every reason the draft cannot be published, as sentences. Empty when it can. */
export function problems(release, tag, footer) {
  const version = tagVersion(tag);
  if (version === null) return [`${tag} is not vX.Y.Z or vX.Y.Z-rc.N.`];
  const preRelease = version.includes("-");
  const found = [];
  if (release.tagName !== tag) found.push(`The release is for ${release.tagName}, not ${tag}.`);
  if (!release.isDraft) found.push(`${tag} is already published.`);
  if (release.isPrerelease !== preRelease) found.push(`${tag} should ${preRelease ? "" : "not "}be marked pre-release.`);

  const names = [];
  for (const { name, size, state } of release.assets ?? []) {
    if (state !== "uploaded" || !(size > 0)) found.push(`${name} did not finish uploading.`);
    names.push(name);
  }
  try {
    for (const { name } of installers(names)) {
      if (!names.includes(`${name}.sig`)) found.push(`${name} has no ${name}.sig.`);
    }
  } catch (error) {
    found.push(`The draft has the wrong installers: ${error.message}.`);
  }
  try {
    for (const name of extras(names)) {
      if (!names.includes(`${name}.sig`)) found.push(`${name} has no ${name}.sig.`);
    }
  } catch (error) {
    found.push(`The draft has the wrong downloads: ${error.message}.`);
  }
  const hasFeed = names.includes("latest.json");
  if (preRelease && hasFeed) found.push("A pre-release must not hold latest.json.");
  if (!preRelease && !hasFeed) found.push("The draft has no latest.json.");

  const body = (release.body ?? "").replace(/\r\n/g, "\n").trim();
  if (!body.endsWith(footer)) found.push("The notes do not end with the supported systems and update footer. Sign and stage again.");
  else if (body.length === footer.length) found.push("The notes have no changelog text.");
  return found;
}

/** Every reason the downloaded files fail their signatures (SEC-045), as sentences. Empty when they pass. */
export async function signatureProblems(dir, publicKey, tag) {
  const found = [];
  const names = readdirSync(dir);
  let signed;
  try {
    signed = installers(names);
  } catch (error) {
    return [`The downloaded files have the wrong installers: ${error.message}.`];
  }
  let downloads;
  try {
    downloads = extras(names).map((name) => ({ platform: null, name }));
  } catch (error) {
    return [`The downloaded files have the wrong downloads: ${error.message}.`];
  }
  const signatures = {};
  for (const { platform, name } of [...signed, ...downloads]) {
    if (!names.includes(`${name}.sig`)) {
      found.push(`${name} has no ${name}.sig.`);
      continue;
    }
    const signature = readFileSync(join(dir, `${name}.sig`), "utf8").trim();
    if (platform) signatures[platform] = signature;
    const problem = await verifyFile(join(dir, name), signature, publicKey);
    if (problem) found.push(`The signature of ${name} is bad: ${problem}.`);
  }
  const feedPath = join(dir, "latest.json");
  if (existsSync(feedPath)) {
    const written = JSON.parse(readFileSync(feedPath, "utf8"));
    if (written.version !== tagVersion(tag)) found.push(`latest.json is for ${written.version}, not ${tagVersion(tag)} (SEC-115).`);
    const platforms = written.platforms ?? {};
    for (const { platform, name } of signed) {
      if (platforms[platform]?.url !== releaseUrl(tag, name) || platforms[platform]?.signature !== signatures[platform]) {
        found.push(`latest.json does not name ${name} with its signature for ${platform}.`);
      }
    }
  }
  return found;
}

/** Why the feed would roll freeorbit.org back below the version it serves now (SEC-115), or null. Final versions only:
 *  a version that is not X.Y.Z refuses, so a malformed feed cannot pass the check (SEC-118). */
export function rollbackProblem(next, live) {
  for (const [which, version] of [["The new feed", next], ["freeorbit.org's feed", live]]) {
    if (typeof version !== "string" || !/^\d+\.\d+\.\d+$/.test(version)) {
      return `${which} names version ${JSON.stringify(version)}, not X.Y.Z, so publish cannot tell whether it rolls back.`;
    }
  }
  const parts = (version) => version.split(".").map(Number);
  const [a, b] = [parts(next), parts(live)];
  for (let i = 0; i < 3; i++) {
    if (a[i] !== b[i]) return a[i] < b[i] ? `freeorbit.org serves ${live}, newer than ${next}. Publish will not roll it back.` : null;
  }
  return null;
}

async function main() {
  const options = { release: { type: "string" }, tag: { type: "string" }, dir: { type: "string" }, feed: { type: "string" }, live: { type: "string" } };
  const { values } = parseArgs({ options });
  if (values.feed && values.live) {
    const read = (path) => JSON.parse(readFileSync(path, "utf8")).version;
    const problem = rollbackProblem(read(values.feed), read(values.live));
    console.log(problem ?? "The feed is not older than the one freeorbit.org serves.");
    process.exit(problem ? 1 : 0);
  }
  const publicKey = process.env.UPDATE_PUBLIC_KEY ?? "";
  if (!values.release || !values.tag || !values.dir || !publicKey) {
    console.log("Use: UPDATE_PUBLIC_KEY=<key> publish.mjs --tag <vX.Y.Z> --release <gh release view --json file> --dir <downloaded files>");
    process.exit(1);
  }
  try {
    const { readme, updateSource } = readSources();
    const found = problems(JSON.parse(readFileSync(values.release, "utf8")), values.tag, notesFooter(readme, updateSource));
    found.push(...(await signatureProblems(values.dir, publicKey, values.tag)));
    const keyMismatch = keyProblem(updateSource, publicKey);
    if (keyMismatch) found.push(keyMismatch);
    if (found.length > 0) {
      console.log(`${values.tag} cannot be published:\n${found.map((line) => `- ${line}`).join("\n")}`);
      process.exit(1);
    }
    console.log(`${values.tag} holds every file, its signatures are good, and its notes are in place. Ready to publish.`);
  } catch (error) {
    console.log(error.message);
    process.exit(1);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
