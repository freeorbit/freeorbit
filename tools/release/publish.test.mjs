import assert from "node:assert/strict";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { problems, signatureProblems } from "./publish.mjs";
import { signedFolder, testKey } from "./test-keys.mjs";

const FOOTER = "## Supported systems\n\n- Linux.";

/** A draft as `gh release view --json` gives it, complete for its tag. */
function draft(tag, changes = {}) {
  const v = tag.slice(1);
  const names = [`App_${v}_amd64.AppImage`, `App_${v}_amd64.AppImage.sig`, `App_${v}_x64-setup.exe`, `App_${v}_x64-setup.exe.sig`];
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

test("a missing installer, signature, or feed, or a pre-release feed, is refused", () => {
  const without = (tag, name) => draft(tag, { assets: draft(tag).assets.filter((a) => a.name !== name) });
  assert.deepEqual(problems(without("v0.2.0", "App_0.2.0_x64-setup.exe"), "v0.2.0", FOOTER), [
    "The draft has the wrong installers: expected one *-setup.exe, found 0.",
  ]);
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
  assert.deepEqual(await signatureProblems(dir, key.pub), []);
  const sig = (name) => readFileSync(join(dir, `${name}.sig`), "utf8").trim();
  const platforms = {
    "linux-x86_64": { url: "App_0.2.0_amd64.AppImage", signature: sig("App_0.2.0_amd64.AppImage") },
    "windows-x86_64": { url: "App_0.2.0_x64-setup.exe", signature: sig("App_0.2.0_x64-setup.exe") },
  };
  writeFileSync(join(dir, "latest.json"), JSON.stringify({ platforms }));
  assert.deepEqual(await signatureProblems(dir, key.pub), []);
});

test("a swapped installer, another key, a missing .sig, or a feed with another signature is refused", async () => {
  const key = testKey();
  const swapped = signedFolder(key);
  writeFileSync(join(swapped, "App_0.2.0_x64-setup.exe"), "swapped after staging");
  assert.deepEqual(await signatureProblems(swapped, key.pub), ["The signature of App_0.2.0_x64-setup.exe is bad: it does not match the file."]);

  const other = testKey(Buffer.from("3333333333333333", "hex"));
  assert.equal((await signatureProblems(signedFolder(key), other.pub)).length, 2);

  const unsigned = signedFolder(key);
  rmSync(join(unsigned, "App_0.2.0_amd64.AppImage.sig"));
  assert.deepEqual(await signatureProblems(unsigned, key.pub), ["App_0.2.0_amd64.AppImage has no App_0.2.0_amd64.AppImage.sig."]);

  const feed = signedFolder(key);
  writeFileSync(join(feed, "latest.json"), JSON.stringify({ platforms: { "linux-x86_64": { url: "App_0.2.0_amd64.AppImage", signature: "c2ln" } } }));
  assert.equal((await signatureProblems(feed, key.pub)).length, 2);
});

test("the workflow asks gh for every field the check reads (MOD-047)", () => {
  const workflow = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../.github/workflows/publish.yml"), "utf8");
  const fields = workflow.match(/gh release view "\$TAG" [^\n]*--json ([\w,]+)/)?.[1].split(",") ?? [];
  for (const field of ["tagName", "isDraft", "isPrerelease", "body", "assets"]) assert.ok(fields.includes(field), `publish.yml does not ask for ${field}`);
});
