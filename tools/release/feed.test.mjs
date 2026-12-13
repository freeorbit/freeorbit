import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { DOWNLOADS, downloads, extras, feed, INSTALLERS, installers, keyProblem, MACOS_RELEASED, released, RELEASES, stage, updateConstant } from "./feed.mjs";
import { changelogSection, NO_UPDATES, notesFooter, notesProblems, releaseNotes, supportedSystems, updateAddressSet } from "./notes.mjs";
import { verifyFile } from "./signature.mjs";
import { signedFolder, testKey, testSignature } from "./test-keys.mjs";

const CHANGELOG = "# Changelog\n\n## Unreleased\n\n- Next.\n\n## 0.2.0 (2026-11-10)\n\n- Faster scan.\n\n## 0.1.0 (2026-11-01)\n\n- First.\n";
const README = "# App\n\n## Supported systems\n\n- Linux.\n- Windows.\n\nA paragraph after the list.\n\n## Develop\n";
const NO_ADDRESS = "const UPDATE_ADDRESS: Option<&str> = None;\n";
const SOURCES = { changelog: CHANGELOG, readme: README, updateSource: NO_ADDRESS };
const withKey = (key) => ({ ...SOURCES, updateSource: `${NO_ADDRESS}const UPDATE_PUBLIC_KEY: Option<&str> = Some("${key.pub}");\n` });
const FOOTER = `## Supported systems\n\n- Linux.\n- Windows.\n\n## Updates\n\n${NO_UPDATES}`;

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
  assert.deepEqual(installers(["a.AppImage", "a.AppImage.sig", "a_x64-setup.exe", "a.app.tar.gz", "a.app.tar.gz.sig"]), [
    { platform: "linux-x86_64", name: "a.AppImage" },
    { platform: "windows-x86_64", name: "a_x64-setup.exe" },
    { platform: "darwin-aarch64", name: "a.app.tar.gz" },
  ]);
  assert.throws(() => installers(["a.AppImage", "a.app.tar.gz"]), /setup\.exe, found 0/);
  assert.throws(() => installers(["a.AppImage", "b.AppImage", "a-setup.exe", "a.app.tar.gz"]), /AppImage, found 2/);
});

test("a release takes the macOS app and its disk image (APP-34.2, D-APP-181)", () => {
  assert.equal(MACOS_RELEASED, true);
  assert.deepEqual(INSTALLERS.map(({ platform }) => platform), ["linux-x86_64", "windows-x86_64", "darwin-aarch64"]);
  assert.deepEqual(DOWNLOADS, [".dmg"]);
  const names = ["a.AppImage", "a_x64-setup.exe", "a_aarch64.app.tar.gz", "a_aarch64.dmg"];
  assert.deepEqual(installers(names)[2], { platform: "darwin-aarch64", name: "a_aarch64.app.tar.gz" });
  assert.throws(() => installers(names.slice(0, 2)), /app\.tar\.gz, found 0/);
  assert.deepEqual(extras(names), ["a_aarch64.dmg"]);
  assert.throws(() => extras(names.slice(0, 3)), /expected one \*\.dmg, found 0/);
  // Switched off, the Mac files are left out, not counted against the others.
  assert.equal(installers(names, released(false)).length, 2);
  assert.deepEqual(downloads(false), []);
});

test("the feed gives each file its full address on the release", () => {
  const signed = [{ platform: "linux-x86_64", name: "a.AppImage", signature: "c2ln" }];
  assert.deepEqual(feed("0.2.0", "- Notes.", "2026-11-10T00:00:00Z", signed), {
    version: "0.2.0",
    notes: "- Notes.",
    pub_date: "2026-11-10T00:00:00Z",
    platforms: { "linux-x86_64": { signature: "c2ln", url: "https://github.com/freeorbit/freeorbit/releases/download/v0.2.0/a.AppImage" } },
  });
});

test("a final version is staged with notes and latest.json", async () => {
  const key = testKey();
  const dir = signedFolder(key);
  const result = await stage(dir, "v0.2.0", key.pub, withKey(key), new Date("2026-11-10T12:00:00.123Z"));
  assert.equal(result.preRelease, false);
  const written = JSON.parse(readFileSync(join(dir, "latest.json"), "utf8"));
  assert.equal(written.pub_date, "2026-11-10T12:00:00Z");
  assert.equal(written.platforms["windows-x86_64"].url, "https://github.com/freeorbit/freeorbit/releases/download/v0.2.0/App_0.2.0_x64-setup.exe");
  assert.equal(written.notes, "- Faster scan.");
  assert.equal(readFileSync(join(dir, "notes.md"), "utf8"), `- Faster scan.\n\n${FOOTER}\n`);
});

test("a pre-release is staged with notes and never a feed", async () => {
  const key = testKey();
  const dir = signedFolder(key, "0.3.0-rc.1");
  const result = await stage(dir, "v0.3.0-rc.1", key.pub, withKey(key));
  assert.equal(result.preRelease, true);
  assert.equal(existsSync(join(dir, "latest.json")), false);
  assert.equal(readFileSync(join(dir, "notes.md"), "utf8"), `> Pre-release for testing. Install it by hand. It may change before 0.3.0.\n\n- Next.\n\n${FOOTER}\n`);
});

test("a bad signature stages nothing", async () => {
  const dir = signedFolder(testKey());
  await assert.rejects(stage(dir, "v0.2.0", testKey(Buffer.from("2222222222222222", "hex")).pub, SOURCES), /made with another key/);
  assert.equal(existsSync(join(dir, "latest.json")), false);
  assert.equal(existsSync(join(dir, "notes.md")), false);
});

test("the footer lists the README's systems, and says no updates until the address is set", () => {
  assert.equal(supportedSystems(README), "- Linux.\n- Windows.");
  assert.throws(() => supportedSystems("# App\n"), /no supported systems/);
  assert.equal(updateAddressSet(NO_ADDRESS), false);
  assert.equal(updateAddressSet('const UPDATE_ADDRESS: Option<&str> = Some("https://example.test/app/");'), true);
  assert.throws(() => updateAddressSet("const OTHER: u8 = 1;"), /no UPDATE_ADDRESS/);
  assert.equal(notesFooter(README, NO_ADDRESS), FOOTER);
  assert.equal(notesFooter(README, 'const UPDATE_ADDRESS: Option<&str> = Some("x");'), "## Supported systems\n\n- Linux.\n- Windows.");
});

test("the repo's own README and update.rs give a footer", async () => {
  const { readSources } = await import("./feed.mjs");
  const { readme, updateSource } = readSources();
  assert.match(notesFooter(readme, updateSource), /glibc 2\.39/);
});

test("notes that follow the template pass", () => {
  const notes = "Faster scans.\n\n### New\n- **Uplink:** Watch a folder.\n  It keeps watching after sleep.\n\n### Fixed\n- The window keeps its size.";
  assert.deepEqual(notesProblems(notes), []);
});

test("notes that break the template say which line", () => {
  const found = (notes) => notesProblems(notes).join("\n");
  assert.match(found("### New\n- A."), /no summary/);
  assert.match(found("Sum.\n\n- Loose.\n\n### New\n- A."), /"- Loose." comes before any heading/);
  assert.match(found("Sum.\n\n## New\n- A."), /"## New" is not a notes heading/);
  assert.match(found("Sum.\n\n### Extras\n- A."), /"### Extras" is not a notes heading/);
  assert.match(found("Sum.\n\n### Fixed\n- A.\n\n### New\n- B."), /"### New" is out of order/);
  assert.match(found("Sum.\n\n### New\n- A.\n\n### Known issues\n"), /### Known issues has no entries/);
  assert.match(found("Sum.\n\n### Known issues\n- A."), /no entry under New, Changed, Fixed/);
  assert.match(found("Sum.\n\n### New\nNot a bullet."), /"Not a bullet." is not an entry/);
  assert.match(found("Sum.\n\n### Fixed\n- E2E-022: a crash."), /without internal IDs/);
  assert.match(found("Sum, from chunk 19j.\n\n### New\n- A."), /without internal IDs/);
  assert.deepEqual(notesProblems("Uses UTF-8 and Windows 10.\n\n### New\n- A."), []);
});

test("update.rs's key must be the key a release is checked with (MOD-347)", async () => {
  const key = testKey();
  assert.equal(keyProblem(withKey(key).updateSource, key.pub), null);
  assert.match(keyProblem(NO_ADDRESS, key.pub), /has no UPDATE_PUBLIC_KEY/);
  assert.match(keyProblem(withKey(key).updateSource, testKey(Buffer.from("2222222222222222", "hex")).pub), /differs/);
  await assert.rejects(stage(signedFolder(key), "v0.2.0", key.pub, SOURCES), /has no UPDATE_PUBLIC_KEY/);
});

test("update.rs's GitHub fallback is the latest release of the repo the feed addresses (MOD-347)", () => {
  const source = readFileSync(new URL("../../apps/desktop/src-tauri/src/commands/update.rs", import.meta.url), "utf8");
  assert.equal(updateConstant(source, "UPDATE_FALLBACK"), RELEASES.replace(/\/download$/, "/latest/download/latest.json"));
  assert.match(updateConstant(source, "UPDATE_ADDRESS"), /^https:\/\/freeorbit\.org\/app\/latest\.json$/);
});

test("a swapped Mac disk image stages nothing (SEC-132)", async () => {
  const key = testKey();
  const dir = signedFolder(key);
  writeFileSync(join(dir, "App_0.2.0_aarch64.dmg"), "swapped after signing");
  await assert.rejects(stage(dir, "v0.2.0", key.pub, withKey(key)), /signature of App_0\.2\.0_aarch64\.dmg is bad/);
  assert.equal(existsSync(join(dir, "latest.json")), false);
});
