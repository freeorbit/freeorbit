import assert from "node:assert/strict";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { releaseUrl } from "./feed.mjs";
import { problems, rollbackProblem, signatureProblems } from "./publish.mjs";
import { signedFolder, testKey } from "./test-keys.mjs";

const FOOTER = "## Supported systems\n\n- Linux.";

/** A draft as `gh release view --json` gives it, complete for its tag. */
function draft(tag, changes = {}) {
  const v = tag.slice(1);
  const names = [
    `App_${v}_amd64.AppImage`,
    `App_${v}_amd64.AppImage.sig`,
    `App_${v}_x64-setup.exe`,
    `App_${v}_x64-setup.exe.sig`,
    `App_${v}_aarch64.app.tar.gz`,
    `App_${v}_aarch64.app.tar.gz.sig`,
    `App_${v}_aarch64.dmg`,
    `App_${v}_aarch64.dmg.sig`,
  ];
  if (!tag.includes("-")) names.push("latest.json");
  return {
    tagName: tag,
    isDraft: true,
    isPrerelease: tag.includes("-"),
    body: `- Faster scan.\r\n\r\n${FOOTER.replace(/\n/g, "\r\n")}\r\n`,
    assets: names.map((name) => ({ name, size: 10, state: "uploaded" })),
    ...changes,
  };
}

test("a complete draft of a release or a pre-release can be published", () => {
  assert.deepEqual(problems(draft("v0.2.0"), "v0.2.0", FOOTER), []);
  assert.deepEqual(problems(draft("v0.2.0-rc.1"), "v0.2.0-rc.1", FOOTER), []);
});

test("a published release, a wrong tag, or a wrong pre-release mark is refused", () => {
  assert.deepEqual(problems(draft("v0.2.0", { isDraft: false }), "v0.2.0", FOOTER), ["v0.2.0 is already published."]);
  assert.deepEqual(problems(draft("v0.2.0", { isPrerelease: true }), "v0.2.0", FOOTER), ["v0.2.0 should not be marked pre-release."]);
  assert.deepEqual(problems(draft("v0.2.0-rc.1", { isPrerelease: false }), "v0.2.0-rc.1", FOOTER), ["v0.2.0-rc.1 should be marked pre-release."]);
  assert.deepEqual(problems(draft("v0.2.0"), "v0.3.0", FOOTER).slice(0, 1), ["The release is for v0.2.0, not v0.3.0."]);
  assert.deepEqual(problems(draft("v0.2.0"), "0.2.0", FOOTER), ["0.2.0 is not vX.Y.Z or vX.Y.Z-rc.N."]);
});

// APP-27.1: publishing waits for every installer, its signature, the Mac disk image, and the notes.
test("a missing installer, signature, or feed, or a pre-release feed, is refused", () => {
  const without = (tag, name) => draft(tag, { assets: draft(tag).assets.filter((a) => a.name !== name) });
  assert.deepEqual(problems(without("v0.2.0", "App_0.2.0_x64-setup.exe"), "v0.2.0", FOOTER), [
    "The draft has the wrong installers: expected one *-setup.exe, found 0.",
  ]);
  assert.deepEqual(problems(without("v0.2.0", "App_0.2.0_aarch64.dmg"), "v0.2.0", FOOTER), ["The draft has the wrong downloads: expected one *.dmg, found 0."]);
  assert.deepEqual(problems(without("v0.2.0", "App_0.2.0_amd64.AppImage.sig"), "v0.2.0", FOOTER), [
    "App_0.2.0_amd64.AppImage has no App_0.2.0_amd64.AppImage.sig.",
  ]);
  assert.deepEqual(problems(without("v0.2.0", "latest.json"), "v0.2.0", FOOTER), ["The draft has no latest.json."]);
  const rc = draft("v0.2.0-rc.1");
  rc.assets.push({ name: "latest.json", size: 10, state: "uploaded" });
  assert.deepEqual(problems(rc, "v0.2.0-rc.1", FOOTER), ["A pre-release must not hold latest.json."]);
});

test("an unfinished upload is refused", () => {
  const release = draft("v0.2.0");
  release.assets[0] = { ...release.assets[0], state: "starter" };
  release.assets[1] = { ...release.assets[1], size: 0 };
  assert.equal(problems(release, "v0.2.0", FOOTER).length, 2);
});

test("notes without the footer, or with only the footer, are refused", () => {
  assert.match(problems(draft("v0.2.0", { body: "- Faster scan." }), "v0.2.0", FOOTER)[0], /do not end with/);
  assert.deepEqual(problems(draft("v0.2.0", { body: FOOTER }), "v0.2.0", FOOTER), ["The notes have no changelog text."]);
});

test("downloaded files whose signatures verify, and a feed that matches them, pass", async () => {
  const key = testKey();
  const dir = signedFolder(key);
  assert.deepEqual(await signatureProblems(dir, key.pub, "v0.2.0"), []);
  const sig = (name) => readFileSync(join(dir, `${name}.sig`), "utf8").trim();
  const platforms = {
    "linux-x86_64": { url: releaseUrl("v0.2.0", "App_0.2.0_amd64.AppImage"), signature: sig("App_0.2.0_amd64.AppImage") },
    "windows-x86_64": { url: releaseUrl("v0.2.0", "App_0.2.0_x64-setup.exe"), signature: sig("App_0.2.0_x64-setup.exe") },
    "darwin-aarch64": { url: releaseUrl("v0.2.0", "App_0.2.0_aarch64.app.tar.gz"), signature: sig("App_0.2.0_aarch64.app.tar.gz") },
  };
  writeFileSync(join(dir, "latest.json"), JSON.stringify({ version: "0.2.0", platforms }));
  assert.deepEqual(await signatureProblems(dir, key.pub, "v0.2.0"), []);
});

test("a swapped installer, another key, a missing .sig, or a feed with another signature is refused", async () => {
  const key = testKey();
  const swapped = signedFolder(key);
  writeFileSync(join(swapped, "App_0.2.0_x64-setup.exe"), "swapped after staging");
  assert.deepEqual(await signatureProblems(swapped, key.pub, "v0.2.0"), ["The signature of App_0.2.0_x64-setup.exe is bad: it does not match the file."]);
  const image = signedFolder(key);
  writeFileSync(join(image, "App_0.2.0_aarch64.dmg"), "swapped after staging");
  assert.deepEqual(await signatureProblems(image, key.pub, "v0.2.0"), ["The signature of App_0.2.0_aarch64.dmg is bad: it does not match the file."]);

  const other = testKey(Buffer.from("3333333333333333", "hex"));
  assert.equal((await signatureProblems(signedFolder(key), other.pub, "v0.2.0")).length, 4);

  const unsigned = signedFolder(key);
  rmSync(join(unsigned, "App_0.2.0_amd64.AppImage.sig"));
  assert.deepEqual(await signatureProblems(unsigned, key.pub, "v0.2.0"), ["App_0.2.0_amd64.AppImage has no App_0.2.0_amd64.AppImage.sig."]);

  const feed = signedFolder(key);
  writeFileSync(join(feed, "latest.json"), JSON.stringify({ version: "0.2.0", platforms: { "linux-x86_64": { url: "App_0.2.0_amd64.AppImage", signature: "c2ln" } } }));
  assert.equal((await signatureProblems(feed, key.pub, "v0.2.0")).length, 3);
});

test("the workflow asks gh for every field the check reads (MOD-047)", () => {
  const workflow = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../.github/workflows/publish.yml"), "utf8");
  const fields = workflow.match(/gh release view "\$TAG" [^\n]*--json ([\w,]+)/)?.[1].split(",") ?? [];
  for (const field of ["tagName", "isDraft", "isPrerelease", "body", "assets"]) assert.ok(fields.includes(field), `publish.yml does not ask for ${field}`);
});

test("a feed for another version than its tag is refused (SEC-115)", async () => {
  const key = testKey();
  const dir = signedFolder(key);
  const sig = (name) => readFileSync(join(dir, `${name}.sig`), "utf8").trim();
  const platforms = Object.fromEntries(
    [
      ["linux-x86_64", "App_0.2.0_amd64.AppImage"],
      ["windows-x86_64", "App_0.2.0_x64-setup.exe"],
      ["darwin-aarch64", "App_0.2.0_aarch64.app.tar.gz"],
    ].map(([platform, name]) => [platform, { url: releaseUrl("v0.2.0", name), signature: sig(name) }]),
  );
  writeFileSync(join(dir, "latest.json"), JSON.stringify({ version: "0.3.0", platforms }));
  assert.deepEqual(await signatureProblems(dir, key.pub, "v0.2.0"), ["latest.json is for 0.3.0, not 0.2.0 (SEC-115)."]);
});

test("the feed never rolls freeorbit.org back to an older version (SEC-115)", () => {
  assert.equal(rollbackProblem("0.3.0", "0.2.9"), null);
  assert.equal(rollbackProblem("0.2.0", "0.2.0"), null);
  assert.equal(rollbackProblem("0.10.0", "0.9.1"), null);
  assert.match(rollbackProblem("0.2.0", "0.3.0"), /serves 0.3.0, newer than 0.2.0/);
});

test("a version that is not X.Y.Z refuses rather than passing the rollback check (SEC-118)", () => {
  assert.match(rollbackProblem("0.2.0", "oops"), /freeorbit.org's feed names version "oops"/);
  assert.match(rollbackProblem("0.2.0", "1.0.0-rc.1"), /not X.Y.Z/);
  assert.match(rollbackProblem("v0.2.0", "0.1.0"), /The new feed/);
  assert.match(rollbackProblem("0.2.0", undefined), /not X.Y.Z/);
});

test("the feed push refuses when freeorbit.org's feed cannot be read, except a missing one (SEC-118)", () => {
  const workflow = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../.github/workflows/publish.yml"), "utf8");
  assert.doesNotMatch(workflow, /if curl -f/, "a failed read must not skip the rollback check");
  assert.match(workflow, /404\)/, "only a missing feed may skip the check");
  assert.match(workflow, /\*\)(\n[^\n]*){1,2}exit 1/, "any other answer refuses");
});

test("both site steps skip a pre-release, and the push is the job's last step (TEST-067, SEC-116)", () => {
  const workflow = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../.github/workflows/publish.yml"), "utf8");
  const steps = workflow.split(/\n      - /).slice(1);
  const named = (name) => steps.find((step) => step.startsWith(`name: ${name}\n`)) ?? "";
  for (const name of ["Check out the site", "Put latest.json on freeorbit.org"]) {
    assert.match(named(name), /\n {8}if: \$\{\{ !contains\(inputs\.tag, '-'\) \}\}\n/, `${name} does not skip a pre-release`);
  }
  assert.ok(steps.at(-1).startsWith("name: Put latest.json on freeorbit.org\n"), "a step runs after the site push, with the deploy key still set");
});
