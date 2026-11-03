import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { feed, installers, stage } from "./feed.mjs";
import { changelogSection, releaseNotes } from "./notes.mjs";
import { verifyFile } from "./signature.mjs";

const KEY_ID = Buffer.from("0badc0ffee123456", "hex");

/** A minisign key pair in the base64 text form Tauri writes, made here so no real key is used. */
function testKey(keyId = KEY_ID) {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  const raw = publicKey.export({ format: "der", type: "spki" }).subarray(-32);
  const pub = `untrusted comment: minisign public key\n${Buffer.concat([Buffer.from("Ed"), keyId, raw]).toString("base64")}\n`;
  return { privateKey, keyId, pub: Buffer.from(pub).toString("base64") };
}

/** A prehashed minisign signature of some bytes, as Tauri's `.sig` text. */
function testSignature({ privateKey, keyId }, bytes, comment = "timestamp:1\tfile:x") {
  const signature = sign(null, createHash("blake2b512").update(bytes).digest(), privateKey);
  const global = sign(null, Buffer.concat([signature, Buffer.from(comment)]), privateKey);
  const text = `untrusted comment: signature\n${Buffer.concat([Buffer.from("ED"), keyId, signature]).toString("base64")}\ntrusted comment: ${comment}\n${global.toString("base64")}\n`;
  return Buffer.from(text).toString("base64");
}

/** A folder with an AppImage and a setup, each signed by the key. */
function signedFolder(key, version = "0.2.0") {
  const dir = mkdtempSync(join(tmpdir(), "feed-"));
  for (const name of [`App_${version}_amd64.AppImage`, `App_${version}_x64-setup.exe`]) {
    const bytes = Buffer.from(`installer ${name}`);
    writeFileSync(join(dir, name), bytes);
    writeFileSync(join(dir, `${name}.sig`), testSignature(key, bytes));
  }
  return dir;
}

const CHANGELOG = "# Changelog\n\n## Unreleased\n\n- Next.\n\n## 0.2.0 (2026-11-10)\n\n- Faster scan.\n\n## 0.1.0 (2026-11-01)\n\n- First.\n";

test("a good signature passes, and a changed file, another key, or a changed comment fails", async () => {
  const key = testKey();
  const dir = mkdtempSync(join(tmpdir(), "sig-"));
  writeFileSync(join(dir, "a"), "bytes");
  writeFileSync(join(dir, "b"), "other");
  const sig = testSignature(key, Buffer.from("bytes"));
  assert.equal(await verifyFile(join(dir, "a"), sig, key.pub), null);
  assert.equal(await verifyFile(join(dir, "b"), sig, key.pub), "it does not match the file");
  assert.equal(await verifyFile(join(dir, "a"), sig, testKey(Buffer.from("1111111111111111", "hex")).pub), "it was made with another key");
  const edited = Buffer.from(Buffer.from(sig, "base64").toString().replace("file:x", "file:y")).toString("base64");
  assert.equal(await verifyFile(join(dir, "a"), edited, key.pub), "its trusted comment was changed");
});

test("a final version's notes are its own section, and a pre-release falls back to Unreleased", () => {
  assert.equal(changelogSection(CHANGELOG, "0.2.0"), "- Faster scan.");
  assert.equal(releaseNotes(CHANGELOG, "0.2.0"), "- Faster scan.");
  assert.equal(releaseNotes(CHANGELOG, "0.3.0-rc.1"), "- Next.");
  assert.throws(() => releaseNotes(CHANGELOG, "0.3.0"), /under ## 0.3.0\./);
  assert.throws(() => releaseNotes("## Unreleased\n\n", "0.3.0-rc.1"), /no notes/);
});

test("each platform needs exactly one installer", () => {
  assert.deepEqual(installers(["a.AppImage", "a.AppImage.sig", "a_x64-setup.exe"]), [
    { platform: "linux-x86_64", name: "a.AppImage" },
    { platform: "windows-x86_64", name: "a_x64-setup.exe" },
  ]);
  assert.throws(() => installers(["a.AppImage"]), /setup\.exe, found 0/);
  assert.throws(() => installers(["a.AppImage", "b.AppImage", "a-setup.exe"]), /AppImage, found 2/);
});

test("the feed names each file with no address", () => {
  const signed = [{ platform: "linux-x86_64", name: "a.AppImage", signature: "c2ln" }];
  assert.deepEqual(feed("0.2.0", "- Notes.", "2026-11-10T00:00:00Z", signed), {
    version: "0.2.0",
    notes: "- Notes.",
    pub_date: "2026-11-10T00:00:00Z",
    platforms: { "linux-x86_64": { signature: "c2ln", url: "a.AppImage" } },
  });
});

test("a final version is staged with notes and latest.json", async () => {
  const key = testKey();
  const dir = signedFolder(key);
  const result = await stage(dir, "v0.2.0", key.pub, CHANGELOG, new Date("2026-11-10T12:00:00.123Z"));
  assert.equal(result.preRelease, false);
  const written = JSON.parse(readFileSync(join(dir, "latest.json"), "utf8"));
  assert.equal(written.pub_date, "2026-11-10T12:00:00Z");
  assert.equal(written.platforms["windows-x86_64"].url, "App_0.2.0_x64-setup.exe");
  assert.equal(readFileSync(join(dir, "notes.md"), "utf8"), "- Faster scan.\n");
});

test("a pre-release is staged with notes and never a feed", async () => {
  const key = testKey();
  const dir = signedFolder(key, "0.3.0-rc.1");
  const result = await stage(dir, "v0.3.0-rc.1", key.pub, CHANGELOG);
  assert.equal(result.preRelease, true);
  assert.equal(existsSync(join(dir, "latest.json")), false);
  assert.equal(readFileSync(join(dir, "notes.md"), "utf8"), "- Next.\n");
});

test("a bad signature stages nothing", async () => {
  const dir = signedFolder(testKey());
  await assert.rejects(stage(dir, "v0.2.0", testKey(Buffer.from("2222222222222222", "hex")).pub, CHANGELOG), /made with another key/);
  assert.equal(existsSync(join(dir, "latest.json")), false);
  assert.equal(existsSync(join(dir, "notes.md")), false);
});
